//! The requests of the sign-in chain: Microsoft token → Xbox Live → XSTS → Minecraft
//! services → entitlement and profile. Endpoints are a value so tests can run the whole
//! chain against a local server.

use chrono::{DateTime, Duration, Utc};
use launcher_contracts::{ErrorCode, LauncherError, LauncherResult};
use serde_json::{json, Value};
use uuid::Uuid;

#[derive(Clone, Debug)]
pub(crate) struct Endpoints {
    pub(crate) authorize: String,
    pub(crate) token: String,
    pub(crate) device_code: String,
    pub(crate) xbl: String,
    pub(crate) xsts: String,
    pub(crate) mc_launcher_login: String,
    pub(crate) mc_xbox_login: String,
    pub(crate) entitlements: String,
    pub(crate) profile: String,
}

impl Default for Endpoints {
    fn default() -> Self {
        const OAUTH: &str = "https://login.microsoftonline.com/consumers/oauth2/v2.0";
        const MC: &str = "https://api.minecraftservices.com";
        Self {
            authorize: format!("{OAUTH}/authorize"),
            token: format!("{OAUTH}/token"),
            device_code: format!("{OAUTH}/devicecode"),
            xbl: "https://user.auth.xboxlive.com/user/authenticate".to_string(),
            xsts: "https://xsts.auth.xboxlive.com/xsts/authorize".to_string(),
            mc_launcher_login: format!("{MC}/launcher/login"),
            mc_xbox_login: format!("{MC}/authentication/login_with_xbox"),
            entitlements: format!("{MC}/entitlements/mcstore"),
            profile: format!("{MC}/minecraft/profile"),
        }
    }
}

pub(crate) fn http_client() -> LauncherResult<reqwest::Client> {
    static SHARED_HTTP_CLIENT: std::sync::OnceLock<reqwest::Client> = std::sync::OnceLock::new();
    if let Some(cli) = SHARED_HTTP_CLIENT.get() {
        return Ok(cli.clone());
    }
    let built = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .pool_max_idle_per_host(4)
        .pool_idle_timeout(std::time::Duration::from_secs(30))
        .user_agent(concat!("IS7MC-Client/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|_| {
            LauncherError::new(ErrorCode::NetworkTimeout, "error.http_client_failed", true)
        })?;
    Ok(SHARED_HTTP_CLIENT.get_or_init(|| built).clone())
}

fn unreachable(key: &str) -> LauncherError {
    LauncherError::new(ErrorCode::ServerUnreachable, key, true)
}

fn denied(key: &str) -> LauncherError {
    LauncherError::new(ErrorCode::AuthDenied, key, true)
}

/// A throttled or failing service says nothing about the account.
fn is_transient(status: u16) -> bool {
    status == 429 || status >= 500
}

pub(crate) struct MsTokens {
    pub(crate) access: String,
    pub(crate) refresh: Option<String>,
}

pub(crate) enum TokenError {
    Unreachable,
    /// The token endpoint answered without tokens; `error` is its OAuth error code.
    Rejected {
        error: String,
        status: u16,
    },
}

impl TokenError {
    pub(crate) fn is_transient(&self) -> bool {
        match self {
            TokenError::Unreachable => true,
            TokenError::Rejected { status, .. } => is_transient(*status),
        }
    }
}

pub(crate) async fn token_request(
    client: &reqwest::Client,
    url: &str,
    form: &[(&str, &str)],
) -> Result<MsTokens, TokenError> {
    let response = client
        .post(url)
        .form(form)
        .send()
        .await
        .map_err(|_| TokenError::Unreachable)?;
    let status = response.status().as_u16();
    let body: Value = response.json().await.unwrap_or(Value::Null);
    match body.get("access_token").and_then(Value::as_str) {
        Some(access) if (200..300).contains(&status) => Ok(MsTokens {
            access: access.to_string(),
            refresh: body
                .get("refresh_token")
                .and_then(Value::as_str)
                .map(str::to_owned),
        }),
        _ => Err(TokenError::Rejected {
            error: body
                .get("error")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
            status,
        }),
    }
}

pub(crate) fn map_xsts_error(code: u64) -> LauncherError {
    let key = match code {
        2148916233 => "error.xsts_no_xbox",
        2148916235 => "error.xsts_region",
        2148916236 | 2148916237 => "error.xsts_adult_verify",
        2148916238 => "error.xsts_child_account",
        _ => "error.xsts_refused",
    };
    denied(key).with_ctx("xerr", code.to_string())
}

/// POSTs JSON and returns `(status, body)`.
async fn post_json(
    client: &reqwest::Client,
    url: &str,
    body: &Value,
    unreachable_key: &str,
) -> LauncherResult<(u16, Value)> {
    let response = client
        .post(url)
        .json(body)
        .send()
        .await
        .map_err(|_| unreachable(unreachable_key))?;
    let status = response.status().as_u16();
    if is_transient(status) {
        return Err(unreachable(unreachable_key));
    }
    Ok((status, response.json().await.unwrap_or(Value::Null)))
}

/// A Minecraft services token response: the token and when it expires.
fn minecraft_token(body: &Value) -> Option<(String, DateTime<Utc>)> {
    let token = body.get("access_token").and_then(Value::as_str)?;
    let lifetime = body
        .get("expires_in")
        .and_then(Value::as_u64)
        .unwrap_or(86_400)
        .min(604_800);
    Some((
        token.to_string(),
        Utc::now() + Duration::seconds(lifetime as i64),
    ))
}

/// Returns the Minecraft access token, its expiry and the Xbox user id.
pub(crate) async fn exchange_xbox_and_minecraft(
    client: &reqwest::Client,
    endpoints: &Endpoints,
    ms_access: &str,
) -> LauncherResult<(String, DateTime<Utc>, Option<String>)> {
    // 1. Xbox Live
    let (status, xbl) = post_json(
        client,
        &endpoints.xbl,
        &json!({
            "Properties": {
                "AuthMethod": "RPS",
                "SiteName": "user.auth.xboxlive.com",
                "RpsTicket": format!("d={ms_access}"),
            },
            "RelyingParty": "http://auth.xboxlive.com",
            "TokenType": "JWT",
        }),
        "error.xbl_unreachable",
    )
    .await?;
    let xbl_token = xbl
        .get("Token")
        .and_then(Value::as_str)
        .filter(|_| status == 200)
        .ok_or_else(|| denied("error.xbl_refused"))?;

    // 2. XSTS
    let (status, xsts) = post_json(
        client,
        &endpoints.xsts,
        &json!({
            "Properties": { "SandboxId": "RETAIL", "UserTokens": [xbl_token] },
            "RelyingParty": "rp://api.minecraftservices.com/",
            "TokenType": "JWT",
        }),
        "error.xsts_unreachable",
    )
    .await?;
    if let Some(code) = xsts.get("XErr").and_then(Value::as_u64) {
        return Err(map_xsts_error(code));
    }
    let xsts_token = xsts
        .get("Token")
        .and_then(Value::as_str)
        .filter(|_| status == 200)
        .ok_or_else(|| denied("error.xsts_refused"))?;
    let claims = xsts.pointer("/DisplayClaims/xui/0");
    let claim = |name: &str| claims.and_then(|c| c.get(name)).and_then(Value::as_str);
    let uhs = claim("uhs").ok_or_else(|| denied("error.xsts_refused"))?;
    let xuid = claim("xid").map(str::to_owned);
    let xtoken = format!("XBL3.0 x={uhs};{xsts_token}");

    // 3. Minecraft services: `launcher/login` first as Horizon upstream does, then
    //    `login_with_xbox`.
    let launcher = post_json(
        client,
        &endpoints.mc_launcher_login,
        &json!({ "xtoken": xtoken, "platform": "PC_LAUNCHER" }),
        "error.mc_auth_unreachable",
    )
    .await;
    if let Ok((200, body)) = launcher {
        if let Some((token, expires_at)) = minecraft_token(&body) {
            return Ok((token, expires_at, xuid));
        }
    }
    let (status, body) = post_json(
        client,
        &endpoints.mc_xbox_login,
        &json!({ "identityToken": xtoken }),
        "error.mc_auth_unreachable",
    )
    .await?;
    if status == 403 {
        return Err(denied("error.ms_app_not_approved"));
    }
    minecraft_token(&body)
        .filter(|_| status == 200)
        .map(|(token, expires_at)| (token, expires_at, xuid))
        .ok_or_else(|| denied("error.mc_auth_refused"))
}

async fn get_authorized(
    client: &reqwest::Client,
    url: &str,
    token: &str,
) -> LauncherResult<(u16, Value)> {
    let response = client
        .get(url)
        .bearer_auth(token)
        .send()
        .await
        .map_err(|_| unreachable("error.mc_auth_unreachable"))?;
    let status = response.status().as_u16();
    if is_transient(status) {
        return Err(unreachable("error.mc_auth_unreachable"));
    }
    Ok((status, response.json().await.unwrap_or(Value::Null)))
}

/// The Java profile's UUID and name, only for an account that owns the game.
pub(crate) async fn check_entitlements_and_profile(
    client: &reqwest::Client,
    endpoints: &Endpoints,
    mc_token: &str,
) -> LauncherResult<(Uuid, String)> {
    let (status, entitlements) = get_authorized(client, &endpoints.entitlements, mc_token).await?;
    if status != 200 {
        return Err(LauncherError::new(
            ErrorCode::EntitlementRequired,
            "error.mc_entitlement_check_failed",
            true,
        ));
    }
    let owns = entitlements
        .get("items")
        .and_then(Value::as_array)
        .is_some_and(|items| {
            items.iter().any(|item| {
                matches!(
                    item.get("name").and_then(Value::as_str),
                    Some("game_minecraft" | "product_minecraft")
                )
            })
        });
    if !owns {
        return Err(LauncherError::new(
            ErrorCode::EntitlementRequired,
            "error.mc_not_owned",
            false,
        ));
    }

    let (status, profile) = get_authorized(client, &endpoints.profile, mc_token).await?;
    if status == 404 {
        return Err(LauncherError::new(
            ErrorCode::EntitlementRequired,
            "error.mc_no_profile",
            true,
        ));
    }
    let field = |name: &str| {
        profile
            .get(name)
            .and_then(Value::as_str)
            .filter(|_| status == 200)
    };
    let uuid = field("id").and_then(|id| Uuid::parse_str(id).ok());
    match (uuid, field("name")) {
        (Some(uuid), Some(name)) => Ok((uuid, name.to_string())),
        _ => Err(denied("error.mc_profile_failed")),
    }
}

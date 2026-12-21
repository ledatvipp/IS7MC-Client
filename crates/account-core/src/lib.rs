//! Typed account model separating Microsoft OAuth (OS secure store with 2000-byte chunking
//! matching Horizon's Windows Credential Manager limit) and explicit local Offline profiles.
//! Never persists tokens/secrets in JSON files or exposes them in `AccountSummary`.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use base64::Engine as _;
use chrono::{DateTime, Duration, Utc};
use launcher_contracts::{
    validate_offline_username, AccountKind, AccountState, AccountSummary, DeviceCodeChallenge,
    ErrorCode, LaunchScope, LauncherError, LauncherResult, MicrosoftBrowserAuthStart,
    MicrosoftPollResult, MicrosoftPollState,
};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::Mutex;
use url::Url;
use uuid::Uuid;

const MS_AUTHORIZE_URL: &str = "https://login.microsoftonline.com/consumers/oauth2/v2.0/authorize";
const MS_TOKEN_URL: &str = "https://login.microsoftonline.com/consumers/oauth2/v2.0/token";
const MS_DEVICECODE_URL: &str =
    "https://login.microsoftonline.com/consumers/oauth2/v2.0/devicecode";
const XBL_AUTH_URL: &str = "https://user.auth.xboxlive.com/user/authenticate";
const XSTS_AUTH_URL: &str = "https://xsts.auth.xboxlive.com/xsts/authorize";
const MC_LAUNCHER_LOGIN_URL: &str = "https://api.minecraftservices.com/launcher/login";
const MC_XBOX_LOGIN_URL: &str = "https://api.minecraftservices.com/authentication/login_with_xbox";
const MC_ENTITLEMENTS_URL: &str = "https://api.minecraftservices.com/entitlements/mcstore";
const MC_PROFILE_URL: &str = "https://api.minecraftservices.com/minecraft/profile";
const MS_SCOPE: &str = "XboxLive.signin offline_access";
/// Windows Credential Manager enforces a 2560-byte per-entry ceiling; split at 2000 bytes.
#[cfg(any(windows, test))]
const CRED_CHUNK_BYTES: usize = 2000;

/// Opaque session handle kept inside core memory only. NEVER serialized to UI or logs.
pub struct SessionHandle {
    pub account_id: Uuid,
    pub kind: AccountKind,
    pub player_name: String,
    pub protocol_uuid: Uuid,
    pub xuid: Option<String>,
    access_token: Option<String>,
    pub expires_at: Option<DateTime<Utc>>,
}

impl SessionHandle {
    pub fn has_online_token(&self) -> bool {
        self.kind == AccountKind::Microsoft && self.access_token.is_some()
    }

    /// Core-internal only; never expose to UI or logs.
    pub fn access_token_for_game_launch(&self) -> Option<&str> {
        self.access_token.as_deref()
    }

    /// Builds the exact Launch API 0.1.1 JSON payload piped to `horizon-client --session-stdin`.
    pub fn to_horizon_session_json(&self) -> Option<String> {
        if self.kind != AccountKind::Microsoft {
            return None;
        }
        let token = self.access_token.as_deref()?;
        let mut obj = json!({
            "name": self.player_name,
            "uuid": self.protocol_uuid.simple().to_string(),
            "access_token": token,
            "user_type": "msa",
        });
        if let Some(ref xuid) = self.xuid {
            obj["xuid"] = json!(xuid);
        }
        serde_json::to_string(&obj).ok()
    }
}

impl std::fmt::Debug for SessionHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SessionHandle")
            .field("account_id", &self.account_id)
            .field("kind", &self.kind)
            .field("has_token", &self.access_token.is_some())
            .finish()
    }
}

pub trait SecretStore: Send + Sync {
    fn set(&self, key: &str, secret: &str) -> LauncherResult<()>;
    fn get(&self, key: &str) -> LauncherResult<Option<String>>;
    fn delete(&self, key: &str) -> LauncherResult<()>;
}

#[derive(Default)]
pub struct InMemorySecretStore {
    inner: std::sync::Mutex<HashMap<String, String>>,
}

impl SecretStore for InMemorySecretStore {
    fn set(&self, key: &str, secret: &str) -> LauncherResult<()> {
        let mut g = self
            .inner
            .lock()
            .map_err(|_| LauncherError::new(ErrorCode::Unknown, "error.lock_poisoned", false))?;
        g.insert(key.to_string(), secret.to_string());
        Ok(())
    }

    fn get(&self, key: &str) -> LauncherResult<Option<String>> {
        let g = self
            .inner
            .lock()
            .map_err(|_| LauncherError::new(ErrorCode::Unknown, "error.lock_poisoned", false))?;
        Ok(g.get(key).cloned())
    }

    fn delete(&self, key: &str) -> LauncherResult<()> {
        let mut g = self
            .inner
            .lock()
            .map_err(|_| LauncherError::new(ErrorCode::Unknown, "error.lock_poisoned", false))?;
        g.remove(key);
        Ok(())
    }
}

/// Splits UTF-8 secret payloads safely into <= `max_bytes` byte slices (never mid-char).
#[cfg(any(windows, test))]
fn split_secret_chunks(secret: &str, max_bytes: usize) -> Vec<String> {
    let bytes = secret.as_bytes();
    if bytes.is_empty() {
        return vec![String::new()];
    }
    let mut chunks = Vec::new();
    let mut start = 0;
    while start < bytes.len() {
        let mut end = (start + max_bytes).min(bytes.len());
        while end > start && !secret.is_char_boundary(end) {
            end -= 1;
        }
        chunks.push(secret[start..end].to_string());
        start = end;
    }
    chunks
}

#[cfg(any(windows, test))]
fn chunk_key(base: &str, idx: usize) -> String {
    if idx == 0 {
        base.to_string()
    } else {
        format!("{base}.{idx}")
    }
}

#[cfg(windows)]
pub struct WindowsCredentialStore;

#[cfg(windows)]
impl WindowsCredentialStore {
    fn target_name(key: &str) -> Vec<u16> {
        let full = format!("IS7MC_Client:{key}");
        full.encode_utf16().chain(std::iter::once(0)).collect()
    }

    #[allow(unsafe_code)]
    fn write_raw(key: &str, secret: &str) -> LauncherResult<()> {
        use windows_sys::Win32::Security::Credentials::{
            CredWriteW, CREDENTIALW, CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC,
        };
        let mut target = Self::target_name(key);
        let mut blob = secret.as_bytes().to_vec();
        let cred = CREDENTIALW {
            Flags: 0,
            Type: CRED_TYPE_GENERIC,
            TargetName: target.as_mut_ptr(),
            Comment: std::ptr::null_mut(),
            LastWritten: unsafe { std::mem::zeroed() },
            CredentialBlobSize: blob.len() as u32,
            CredentialBlob: blob.as_mut_ptr(),
            Persist: CRED_PERSIST_LOCAL_MACHINE,
            AttributeCount: 0,
            Attributes: std::ptr::null_mut(),
            TargetAlias: std::ptr::null_mut(),
            UserName: std::ptr::null_mut(),
        };
        let ok = unsafe { CredWriteW(&cred, 0) };
        if ok == 0 {
            return Err(LauncherError::new(
                ErrorCode::Unknown,
                "error.keychain_write_failed",
                true,
            ));
        }
        Ok(())
    }

    #[allow(unsafe_code)]
    fn read_raw(key: &str) -> LauncherResult<Option<String>> {
        use windows_sys::Win32::Security::Credentials::{CredFree, CredReadW, CRED_TYPE_GENERIC};
        let target = Self::target_name(key);
        let mut cred_ptr = std::ptr::null_mut();
        let ok = unsafe { CredReadW(target.as_ptr(), CRED_TYPE_GENERIC, 0, &mut cred_ptr) };
        if ok == 0 || cred_ptr.is_null() {
            return Ok(None);
        }
        let result = unsafe {
            let cred = &*cred_ptr;
            let bytes =
                std::slice::from_raw_parts(cred.CredentialBlob, cred.CredentialBlobSize as usize);
            String::from_utf8(bytes.to_vec()).map_err(|_| {
                LauncherError::new(ErrorCode::Unknown, "error.keychain_corrupt", false)
            })
        };
        unsafe { CredFree(cred_ptr.cast()) };
        result.map(Some)
    }

    #[allow(unsafe_code)]
    fn delete_raw(key: &str) -> bool {
        use windows_sys::Win32::Security::Credentials::{CredDeleteW, CRED_TYPE_GENERIC};
        let target = Self::target_name(key);
        unsafe { CredDeleteW(target.as_ptr(), CRED_TYPE_GENERIC, 0) != 0 }
    }
}

#[cfg(windows)]
impl SecretStore for WindowsCredentialStore {
    fn set(&self, key: &str, secret: &str) -> LauncherResult<()> {
        let chunks = split_secret_chunks(secret, CRED_CHUNK_BYTES);
        for (idx, chunk) in chunks.iter().enumerate() {
            Self::write_raw(&chunk_key(key, idx), chunk)?;
        }
        // Clean up any stale trailing chunks from a previously longer token.
        let mut extra = chunks.len();
        while extra < 32 {
            if !Self::delete_raw(&chunk_key(key, extra)) {
                break;
            }
            extra += 1;
        }
        Ok(())
    }

    fn get(&self, key: &str) -> LauncherResult<Option<String>> {
        let Some(first) = Self::read_raw(key)? else {
            return Ok(None);
        };
        let mut out = first;
        let mut idx = 1;
        while idx < 32 {
            match Self::read_raw(&chunk_key(key, idx))? {
                Some(part) => {
                    out.push_str(&part);
                    idx += 1;
                }
                None => break,
            }
        }
        Ok(Some(out))
    }

    fn delete(&self, key: &str) -> LauncherResult<()> {
        let _ = Self::delete_raw(key);
        let mut idx = 1;
        while idx < 32 {
            if !Self::delete_raw(&chunk_key(key, idx)) {
                break;
            }
            idx += 1;
        }
        Ok(())
    }
}

pub fn default_secret_store() -> Arc<dyn SecretStore> {
    #[cfg(windows)]
    {
        Arc::new(WindowsCredentialStore)
    }
    #[cfg(not(windows))]
    {
        Arc::new(InMemorySecretStore::default())
    }
}

/// Computes the standard Java offline-mode handshake UUID (`OfflinePlayer:<name>`)
/// ONLY when needed for offline-mode/LAN protocol handshakes — never used as a premium UUID.
pub fn derive_offline_protocol_uuid(player_name: &str) -> Uuid {
    let input = format!("OfflinePlayer:{player_name}");
    Uuid::new_v3(&Uuid::NAMESPACE_DNS, input.as_bytes())
}

fn map_xsts_error(code: u64) -> LauncherError {
    let key = match code {
        2148916233 => "error.xsts_no_xbox",
        2148916235 => "error.xsts_region",
        2148916236 | 2148916237 => "error.xsts_adult_verify",
        2148916238 => "error.xsts_child_account",
        _ => "error.xsts_refused",
    };
    LauncherError::new(ErrorCode::AuthDenied, key, true).with_ctx("xerr", code.to_string())
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct StoredAccountsFile {
    schema: u32,
    accounts: Vec<AccountSummary>,
}

#[derive(Clone, Serialize, Deserialize)]
struct StoredToken {
    access_token: String,
    #[serde(default)]
    refresh_token: Option<String>,
    expires_at: DateTime<Utc>,
    mc_uuid: Uuid,
    #[serde(default)]
    xuid: Option<String>,
}

struct PendingDeviceCode {
    device_code: String,
    client_id: String,
    expires_at: DateTime<Utc>,
    interval_secs: u64,
}

impl std::fmt::Debug for PendingDeviceCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PendingDeviceCode")
            .field("expires_at", &self.expires_at)
            .field("interval_secs", &self.interval_secs)
            .finish_non_exhaustive()
    }
}

const MAX_PENDING_AUTH_ENTRIES: usize = 8;

#[derive(Clone, Debug)]
enum BrowserAuthState {
    Pending { expires_at: DateTime<Utc> },
    Complete(AccountSummary),
    Failed { phase: String, error: LauncherError },
}

fn prune_pending_browser(map: &mut HashMap<Uuid, BrowserAuthState>, now: DateTime<Utc>) {
    map.retain(|_, state| match state {
        BrowserAuthState::Pending { expires_at } => *expires_at > now,
        BrowserAuthState::Complete(_) | BrowserAuthState::Failed { .. } => false,
    });
    while map.len() >= MAX_PENDING_AUTH_ENTRIES {
        if let Some(key) = map.keys().next().copied() {
            map.remove(&key);
        } else {
            break;
        }
    }
}

fn prune_pending_codes(map: &mut HashMap<Uuid, PendingDeviceCode>, now: DateTime<Utc>) {
    map.retain(|_, entry| entry.expires_at > now);
    while map.len() >= MAX_PENDING_AUTH_ENTRIES {
        if let Some(key) = map.keys().next().copied() {
            map.remove(&key);
        } else {
            break;
        }
    }
}

fn generate_pkce_pair() -> (String, String) {
    let mut verifier_bytes = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut verifier_bytes);
    let verifier = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(verifier_bytes);
    let challenge = compute_pkce_s256_challenge(&verifier);
    (verifier, challenge)
}

fn compute_pkce_s256_challenge(verifier: &str) -> String {
    let digest = Sha256::digest(verifier.as_bytes());
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(digest)
}

fn generate_oauth_state() -> String {
    let mut bytes = [0u8; 16];
    rand::rngs::OsRng.fill_bytes(&mut bytes);
    hex::encode(bytes)
}

fn parse_oauth_callback_request(
    request_head: &str,
) -> Option<(Option<String>, Option<String>, Option<String>)> {
    let first_line = request_head.lines().next()?;
    let mut parts = first_line.split_whitespace();
    let method = parts.next()?;
    let target = parts.next()?;
    if method != "GET" || !target.starts_with("/callback") {
        return None;
    }
    let parsed = Url::parse(&format!("http://localhost{target}")).ok()?;
    let mut code = None;
    let mut state = None;
    let mut error = None;
    for (k, v) in parsed.query_pairs() {
        match k.as_ref() {
            "code" => code = Some(v.into_owned()),
            "state" => state = Some(v.into_owned()),
            "error" => error = Some(v.into_owned()),
            _ => {}
        }
    }
    Some((code, state, error))
}

fn build_oauth_html_response(ok: bool, title: &str, subtitle: &str) -> String {
    let accent = if ok { "#F5A524" } else { "#F87171" };
    let badge = if ok {
        "HOÀN TẤT"
    } else {
        "LỖI ĐĂNG NHẬP"
    };
    let body = format!(
        "<!doctype html><html lang=\"vi\"><head><meta charset=\"utf-8\"><title>IS7MC Launcher</title>\
<style>body{{margin:0;background:#08090D;color:#F8FAFC;font-family:'Segoe UI',system-ui,sans-serif;\
display:grid;place-items:center;min-height:100vh}}.card{{max-width:440px;padding:32px;border:1px solid #2A2E39;\
background:#0F1219;border-top:3px solid {accent};text-align:center}}.badge{{display:inline-block;\
font-size:11px;letter-spacing:.14em;font-weight:700;color:{accent};margin-bottom:12px}}h1{{margin:0 0 10px;\
font-size:22px}}p{{margin:0;color:#94A3B8;font-size:14px;line-height:1.6}}</style></head>\
<body><div class=\"card\"><div class=\"badge\">IS7MC LAUNCHER · {badge}</div><h1>{title}</h1>\
<p>{subtitle}</p></div></body></html>"
    );
    format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        body.len(),
        body
    )
}

async fn persist_accounts_file(
    store_path: Option<&PathBuf>,
    accounts: &[AccountSummary],
) -> LauncherResult<()> {
    let Some(path) = store_path else {
        return Ok(());
    };
    if let Some(parent) = path.parent() {
        tokio::fs::create_dir_all(parent).await.map_err(|_| {
            LauncherError::new(ErrorCode::Unknown, "error.accounts_dir_failed", false)
        })?;
    }
    let data = StoredAccountsFile {
        schema: 1,
        accounts: accounts.to_vec(),
    };
    let bytes = serde_json::to_vec_pretty(&data).map_err(|_| {
        LauncherError::new(ErrorCode::Unknown, "error.accounts_serialize_failed", false)
    })?;
    let tmp = path.with_extension("json.tmp");
    tokio::fs::write(&tmp, &bytes).await.map_err(|_| {
        LauncherError::new(ErrorCode::DiskFull, "error.accounts_write_failed", true)
    })?;
    tokio::fs::rename(&tmp, path).await.map_err(|_| {
        LauncherError::new(ErrorCode::Unknown, "error.accounts_rename_failed", true)
    })?;
    Ok(())
}

pub struct AccountBroker {
    store_path: Option<PathBuf>,
    secrets: Arc<dyn SecretStore>,
    refresh_lock: Mutex<()>,
    accounts: Arc<Mutex<Vec<AccountSummary>>>,
    ms_client_id: Mutex<Option<String>>,
    pending_codes: Mutex<HashMap<Uuid, PendingDeviceCode>>,
    pending_browser: Arc<Mutex<HashMap<Uuid, BrowserAuthState>>>,
}

impl AccountBroker {
    pub fn new(
        store_path: Option<PathBuf>,
        secrets: Arc<dyn SecretStore>,
        ms_client_id: Option<String>,
    ) -> LauncherResult<Self> {
        let loaded = if let Some(ref p) = store_path {
            if p.exists() {
                let raw = std::fs::read_to_string(p).map_err(|_| {
                    LauncherError::new(ErrorCode::Unknown, "error.accounts_read_failed", false)
                })?;
                let parsed: StoredAccountsFile = serde_json::from_str(&raw).map_err(|_| {
                    LauncherError::new(ErrorCode::Unknown, "error.accounts_schema_invalid", false)
                })?;
                parsed.accounts
            } else {
                vec![]
            }
        } else {
            vec![]
        };

        let resolved_id = ms_client_id
            .or_else(|| option_env!("IS7MC_MS_CLIENT_ID").map(str::to_owned))
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());

        Ok(Self {
            store_path,
            secrets,
            refresh_lock: Mutex::new(()),
            accounts: Arc::new(Mutex::new(loaded)),
            ms_client_id: Mutex::new(resolved_id),
            pending_codes: Mutex::new(HashMap::new()),
            pending_browser: Arc::new(Mutex::new(HashMap::new())),
        })
    }

    pub async fn set_ms_client_id(&self, client_id: Option<String>) {
        let cleaned = client_id
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        *self.ms_client_id.lock().await = cleaned;
    }

    pub async fn has_ms_client_id(&self) -> bool {
        self.ms_client_id.lock().await.is_some()
    }

    async fn current_client_id(&self) -> Option<String> {
        self.ms_client_id.lock().await.clone()
    }

    fn http_client() -> LauncherResult<reqwest::Client> {
        static SHARED_HTTP_CLIENT: std::sync::OnceLock<reqwest::Client> =
            std::sync::OnceLock::new();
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

    async fn persist(&self, accounts: &[AccountSummary]) -> LauncherResult<()> {
        persist_accounts_file(self.store_path.as_ref(), accounts).await
    }

    pub async fn list_profiles(&self) -> Vec<AccountSummary> {
        self.accounts.lock().await.clone()
    }

    pub async fn create_offline_profile(&self, raw_name: &str) -> LauncherResult<AccountSummary> {
        let name = validate_offline_username(raw_name)?;
        let mut list = self.accounts.lock().await;
        let duplicate = list
            .iter()
            .any(|a| a.display_name.eq_ignore_ascii_case(&name));
        let summary = AccountSummary {
            account_id: Uuid::new_v4(),
            kind: AccountKind::Offline,
            display_name: name,
            state: AccountState::OfflineOnly,
            permitted_scopes: vec![LaunchScope::Local, LaunchScope::OnlineOther],
            duplicate_name_warning: duplicate,
            avatar_ref: None,
        };
        list.push(summary.clone());
        self.persist(&list).await?;
        Ok(summary)
    }

    pub async fn remove_account(&self, account_id: Uuid) -> LauncherResult<()> {
        let mut list = self.accounts.lock().await;
        let before = list.len();
        list.retain(|a| a.account_id != account_id);
        if list.len() == before {
            return Err(LauncherError::new(
                ErrorCode::Unknown,
                "error.account_not_found",
                true,
            ));
        }
        self.secrets.delete(&format!("account:{account_id}"))?;
        self.persist(&list).await?;
        Ok(())
    }

    /// Initiates standard Microsoft OAuth 2.0 Authorization Code + PKCE (RFC 8252)
    /// opening the system browser directly with a temporary loopback listener (`http://localhost:<port>/callback`).
    pub async fn begin_microsoft_browser_login(
        &self,
        operation_id: Uuid,
    ) -> LauncherResult<MicrosoftBrowserAuthStart> {
        let client_id = self.current_client_id().await.ok_or_else(|| {
            LauncherError::new(ErrorCode::AuthRequired, "error.ms_client_id_missing", true)
                .with_hint("configure_ms_client_id")
        })?;

        let listener = TcpListener::bind("127.0.0.1:0").await.map_err(|_| {
            LauncherError::new(ErrorCode::Unknown, "error.ms_oauth_unreachable", true)
        })?;
        let port = listener
            .local_addr()
            .map_err(|_| {
                LauncherError::new(ErrorCode::Unknown, "error.ms_oauth_unreachable", true)
            })?
            .port();
        let redirect_uri = format!("http://localhost:{port}/callback");
        let (code_verifier, code_challenge) = generate_pkce_pair();
        let state_token = generate_oauth_state();

        let mut url = Url::parse(MS_AUTHORIZE_URL).map_err(|_| {
            LauncherError::new(ErrorCode::Unknown, "error.ms_oauth_bad_response", false)
        })?;
        url.query_pairs_mut()
            .append_pair("client_id", &client_id)
            .append_pair("response_type", "code")
            .append_pair("redirect_uri", &redirect_uri)
            .append_pair("response_mode", "query")
            .append_pair("scope", MS_SCOPE)
            .append_pair("code_challenge", &code_challenge)
            .append_pair("code_challenge_method", "S256")
            .append_pair("state", &state_token)
            .append_pair("prompt", "select_account");
        let auth_url = url.to_string();

        let expires_in_secs: u64 = 300;
        let now = Utc::now();
        let expires_at = now + Duration::seconds(expires_in_secs as i64);
        {
            let mut map = self.pending_browser.lock().await;
            prune_pending_browser(&mut map, now);
            map.insert(operation_id, BrowserAuthState::Pending { expires_at });
        }

        let pending_map = Arc::clone(&self.pending_browser);
        let secrets = Arc::clone(&self.secrets);
        let accounts = Arc::clone(&self.accounts);
        let store_path = self.store_path.clone();
        let redirect_uri_task = redirect_uri.clone();

        tokio::spawn(async move {
            let deadline =
                tokio::time::Instant::now() + std::time::Duration::from_secs(expires_in_secs);

            let auth_code: Option<String> = loop {
                let accept = tokio::time::timeout_at(deadline, listener.accept()).await;
                let Ok(Ok((mut stream, _))) = accept else {
                    pending_map.lock().await.insert(
                        operation_id,
                        BrowserAuthState::Failed {
                            phase: "expired".to_string(),
                            error: LauncherError::new(
                                ErrorCode::AuthExpired,
                                "error.ms_code_expired",
                                true,
                            ),
                        },
                    );
                    return;
                };

                let mut buf = [0u8; 4096];
                let Ok(Ok(n)) =
                    tokio::time::timeout(std::time::Duration::from_secs(5), stream.read(&mut buf))
                        .await
                else {
                    continue;
                };
                let head = String::from_utf8_lossy(&buf[..n]);
                let Some((code, state, oauth_err)) = parse_oauth_callback_request(&head) else {
                    let _ = stream
                        .write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
                        .await;
                    continue;
                };

                if state.as_deref() != Some(state_token.as_str()) {
                    let html = build_oauth_html_response(
                        false,
                        "Phiên xác thực không hợp lệ",
                        "Mã bảo vệ CSRF không khớp. Vui lòng thử đăng nhập lại từ IS7MC Launcher.",
                    );
                    let _ = stream.write_all(html.as_bytes()).await;
                    let _ = stream.shutdown().await;
                    continue;
                }

                if oauth_err.is_some() || code.is_none() {
                    let html = build_oauth_html_response(
                        false,
                        "Đăng nhập bị hủy hoặc từ chối",
                        "Bạn có thể đóng tab này và quay lại IS7MC Launcher để thử lại.",
                    );
                    let _ = stream.write_all(html.as_bytes()).await;
                    let _ = stream.shutdown().await;
                    pending_map.lock().await.insert(
                        operation_id,
                        BrowserAuthState::Failed {
                            phase: "declined".to_string(),
                            error: LauncherError::new(
                                ErrorCode::AuthDenied,
                                "error.ms_declined",
                                true,
                            ),
                        },
                    );
                    return;
                }

                let html = build_oauth_html_response(
                    true,
                    "Đăng nhập Microsoft thành công!",
                    "Bạn có thể đóng tab trình duyệt này và quay lại IS7MC Launcher.",
                );
                let _ = stream.write_all(html.as_bytes()).await;
                let _ = stream.shutdown().await;
                break code;
            };

            let Some(code) = auth_code else {
                return;
            };
            drop(listener);

            let client = match Self::http_client() {
                Ok(c) => c,
                Err(e) => {
                    pending_map.lock().await.insert(
                        operation_id,
                        BrowserAuthState::Failed {
                            phase: "oauth".to_string(),
                            error: e,
                        },
                    );
                    return;
                }
            };

            let token_resp = client
                .post(MS_TOKEN_URL)
                .form(&[
                    ("client_id", client_id.as_str()),
                    ("grant_type", "authorization_code"),
                    ("code", code.as_str()),
                    ("redirect_uri", redirect_uri_task.as_str()),
                    ("code_verifier", code_verifier.as_str()),
                    ("scope", MS_SCOPE),
                ])
                .send()
                .await;
            let Ok(resp) = token_resp else {
                pending_map.lock().await.insert(
                    operation_id,
                    BrowserAuthState::Failed {
                        phase: "oauth".to_string(),
                        error: LauncherError::new(
                            ErrorCode::ServerUnreachable,
                            "error.ms_oauth_unreachable",
                            true,
                        ),
                    },
                );
                return;
            };
            let status = resp.status();
            let body: Value = resp.json().await.unwrap_or(Value::Null);
            let Some(ms_access) = body
                .get("access_token")
                .and_then(Value::as_str)
                .filter(|_| status.is_success())
            else {
                pending_map.lock().await.insert(
                    operation_id,
                    BrowserAuthState::Failed {
                        phase: "oauth".to_string(),
                        error: LauncherError::new(
                            ErrorCode::AuthDenied,
                            "error.ms_oauth_bad_response",
                            true,
                        ),
                    },
                );
                return;
            };
            let ms_refresh = body
                .get("refresh_token")
                .and_then(Value::as_str)
                .map(str::to_owned);

            let (mc_token, mc_expires, xuid) =
                match Self::exchange_xbox_and_minecraft(&client, ms_access).await {
                    Ok(v) => v,
                    Err(e) => {
                        pending_map.lock().await.insert(
                            operation_id,
                            BrowserAuthState::Failed {
                                phase: "xbox_minecraft".to_string(),
                                error: e,
                            },
                        );
                        return;
                    }
                };

            let (mc_uuid, player_name) =
                match Self::check_entitlements_and_profile(&client, &mc_token).await {
                    Ok(v) => v,
                    Err(e) => {
                        pending_map.lock().await.insert(
                            operation_id,
                            BrowserAuthState::Failed {
                                phase: "entitlements".to_string(),
                                error: e,
                            },
                        );
                        return;
                    }
                };

            let account_id = mc_uuid;
            let secret_payload = match serde_json::to_string(&StoredToken {
                access_token: mc_token,
                refresh_token: ms_refresh,
                expires_at: mc_expires,
                mc_uuid,
                xuid,
            }) {
                Ok(s) => s,
                Err(_) => {
                    pending_map.lock().await.insert(
                        operation_id,
                        BrowserAuthState::Failed {
                            phase: "persist".to_string(),
                            error: LauncherError::new(
                                ErrorCode::Unknown,
                                "error.token_serialize_failed",
                                false,
                            ),
                        },
                    );
                    return;
                }
            };

            if let Err(e) = secrets.set(&format!("account:{account_id}"), &secret_payload) {
                pending_map.lock().await.insert(
                    operation_id,
                    BrowserAuthState::Failed {
                        phase: "persist".to_string(),
                        error: e,
                    },
                );
                return;
            }

            let summary = AccountSummary {
                account_id,
                kind: AccountKind::Microsoft,
                display_name: player_name,
                state: AccountState::Ready,
                permitted_scopes: vec![
                    LaunchScope::Local,
                    LaunchScope::OnlineIS7MC,
                    LaunchScope::OnlineOther,
                ],
                duplicate_name_warning: false,
                avatar_ref: None,
            };

            let mut list = accounts.lock().await;
            if let Some(existing) = list.iter_mut().find(|a| a.account_id == account_id) {
                *existing = summary.clone();
            } else {
                list.push(summary.clone());
            }
            let _ = persist_accounts_file(store_path.as_ref(), &list).await;
            drop(list);

            pending_map
                .lock()
                .await
                .insert(operation_id, BrowserAuthState::Complete(summary));
        });

        Ok(MicrosoftBrowserAuthStart {
            operation_id,
            auth_url,
            redirect_uri,
            expires_in_secs,
        })
    }

    /// Initiates real Microsoft OAuth 2.0 Device Code flow (RFC 8628).
    /// Returns `AUTH_REQUIRED` if no public-client ID has been configured.
    pub async fn begin_microsoft_device_code(
        &self,
        operation_id: Uuid,
    ) -> LauncherResult<DeviceCodeChallenge> {
        let client_id = self.current_client_id().await.ok_or_else(|| {
            LauncherError::new(ErrorCode::AuthRequired, "error.ms_client_id_missing", true)
                .with_hint("configure_ms_client_id")
        })?;

        let client = Self::http_client()?;
        let resp = client
            .post(MS_DEVICECODE_URL)
            .form(&[("client_id", client_id.as_str()), ("scope", MS_SCOPE)])
            .send()
            .await
            .map_err(|_| {
                LauncherError::new(
                    ErrorCode::ServerUnreachable,
                    "error.ms_oauth_unreachable",
                    true,
                )
            })?;

        if !resp.status().is_success() {
            return Err(LauncherError::new(
                ErrorCode::AuthDenied,
                "error.ms_device_code_rejected",
                true,
            ));
        }

        #[derive(Deserialize)]
        struct DeviceCodeResp {
            device_code: String,
            verification_uri: String,
            user_code: String,
            expires_in: u64,
            interval: u64,
        }

        let body: DeviceCodeResp = resp.json().await.map_err(|_| {
            LauncherError::new(ErrorCode::AuthDenied, "error.ms_oauth_bad_response", true)
        })?;

        let interval = body.interval.clamp(2, 60);
        let expires_in = body.expires_in.min(1800);

        let now = Utc::now();
        let mut codes = self.pending_codes.lock().await;
        prune_pending_codes(&mut codes, now);
        codes.insert(
            operation_id,
            PendingDeviceCode {
                device_code: body.device_code,
                client_id,
                expires_at: now + Duration::seconds(expires_in as i64),
                interval_secs: interval,
            },
        );

        Ok(DeviceCodeChallenge {
            operation_id,
            verification_uri: body.verification_uri,
            user_code: body.user_code,
            expires_in_secs: expires_in,
            interval_secs: interval,
        })
    }

    async fn exchange_xbox_and_minecraft(
        client: &reqwest::Client,
        ms_access: &str,
    ) -> LauncherResult<(String, DateTime<Utc>, Option<String>)> {
        // 1. Xbox Live Authenticate
        let xbl_resp = client
            .post(XBL_AUTH_URL)
            .json(&json!({
                "Properties": {
                    "AuthMethod": "RPS",
                    "SiteName": "user.auth.xboxlive.com",
                    "RpsTicket": format!("d={ms_access}"),
                },
                "RelyingParty": "http://auth.xboxlive.com",
                "TokenType": "JWT",
            }))
            .send()
            .await
            .map_err(|_| {
                LauncherError::new(ErrorCode::ServerUnreachable, "error.xbl_unreachable", true)
            })?;
        let xbl_status = xbl_resp.status();
        let xbl_json: Value = xbl_resp.json().await.unwrap_or(Value::Null);
        let xbl_token = xbl_json
            .get("Token")
            .and_then(Value::as_str)
            .filter(|_| xbl_status.is_success())
            .ok_or_else(|| LauncherError::new(ErrorCode::AuthDenied, "error.xbl_refused", true))?;

        // 2. XSTS Authorize
        let xsts_resp = client
            .post(XSTS_AUTH_URL)
            .json(&json!({
                "Properties": {
                    "SandboxId": "RETAIL",
                    "UserTokens": [xbl_token],
                },
                "RelyingParty": "rp://api.minecraftservices.com/",
                "TokenType": "JWT",
            }))
            .send()
            .await
            .map_err(|_| {
                LauncherError::new(ErrorCode::ServerUnreachable, "error.xsts_unreachable", true)
            })?;
        let xsts_status = xsts_resp.status();
        let xsts_json: Value = xsts_resp.json().await.unwrap_or(Value::Null);
        if let Some(code) = xsts_json.get("XErr").and_then(Value::as_u64) {
            return Err(map_xsts_error(code));
        }
        let xsts_token = xsts_json
            .get("Token")
            .and_then(Value::as_str)
            .filter(|_| xsts_status.is_success())
            .ok_or_else(|| LauncherError::new(ErrorCode::AuthDenied, "error.xsts_refused", true))?;
        let claims = xsts_json.pointer("/DisplayClaims/xui/0");
        let uhs = claims
            .and_then(|c| c.get("uhs"))
            .and_then(Value::as_str)
            .ok_or_else(|| LauncherError::new(ErrorCode::AuthDenied, "error.xsts_refused", true))?;
        let xuid = claims
            .and_then(|c| c.get("xid"))
            .and_then(Value::as_str)
            .map(str::to_owned);

        let xtoken = format!("XBL3.0 x={uhs};{xsts_token}");

        // 3. Minecraft Services Token (`launcher/login` first per Horizon upstream, fallback to `login_with_xbox`).
        if let Ok(resp) = client
            .post(MC_LAUNCHER_LOGIN_URL)
            .json(&json!({ "xtoken": xtoken, "platform": "PC_LAUNCHER" }))
            .send()
            .await
        {
            if resp.status().is_success() {
                if let Ok(v) = resp.json::<Value>().await {
                    if let Some(tok) = v.get("access_token").and_then(Value::as_str) {
                        let exp_secs = v.get("expires_in").and_then(Value::as_u64).unwrap_or(86400);
                        let expires_at =
                            Utc::now() + Duration::seconds(exp_secs.min(604_800) as i64);
                        return Ok((tok.to_string(), expires_at, xuid));
                    }
                }
            }
        }

        let mc_resp = client
            .post(MC_XBOX_LOGIN_URL)
            .json(&json!({ "identityToken": xtoken }))
            .send()
            .await
            .map_err(|_| {
                LauncherError::new(
                    ErrorCode::ServerUnreachable,
                    "error.mc_auth_unreachable",
                    true,
                )
            })?;
        let mc_status = mc_resp.status();
        if mc_status.as_u16() == 403 {
            return Err(LauncherError::new(
                ErrorCode::AuthDenied,
                "error.ms_app_not_approved",
                true,
            ));
        }
        let mc_json: Value = mc_resp.json().await.unwrap_or(Value::Null);
        let mc_token = mc_json
            .get("access_token")
            .and_then(Value::as_str)
            .filter(|_| mc_status.is_success())
            .ok_or_else(|| {
                LauncherError::new(ErrorCode::AuthDenied, "error.mc_auth_refused", true)
            })?;
        let exp_secs = mc_json
            .get("expires_in")
            .and_then(Value::as_u64)
            .unwrap_or(86400);
        let expires_at = Utc::now() + Duration::seconds(exp_secs.min(604_800) as i64);
        Ok((mc_token.to_string(), expires_at, xuid))
    }

    async fn check_entitlements_and_profile(
        client: &reqwest::Client,
        mc_token: &str,
    ) -> LauncherResult<(Uuid, String)> {
        let ent_resp = client
            .get(MC_ENTITLEMENTS_URL)
            .bearer_auth(mc_token)
            .send()
            .await
            .map_err(|_| {
                LauncherError::new(
                    ErrorCode::ServerUnreachable,
                    "error.mc_auth_unreachable",
                    true,
                )
            })?;
        if !ent_resp.status().is_success() {
            return Err(LauncherError::new(
                ErrorCode::EntitlementRequired,
                "error.mc_entitlement_check_failed",
                true,
            ));
        }
        let ent_json: Value = ent_resp.json().await.unwrap_or(Value::Null);
        let owns = ent_json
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

        let prof_resp = client
            .get(MC_PROFILE_URL)
            .bearer_auth(mc_token)
            .send()
            .await
            .map_err(|_| {
                LauncherError::new(
                    ErrorCode::ServerUnreachable,
                    "error.mc_auth_unreachable",
                    true,
                )
            })?;
        if prof_resp.status().as_u16() == 404 {
            return Err(LauncherError::new(
                ErrorCode::EntitlementRequired,
                "error.mc_no_profile",
                true,
            ));
        }
        if !prof_resp.status().is_success() {
            return Err(LauncherError::new(
                ErrorCode::AuthDenied,
                "error.mc_profile_failed",
                true,
            ));
        }
        let prof_json: Value = prof_resp.json().await.unwrap_or(Value::Null);
        let raw_id = prof_json.get("id").and_then(Value::as_str).ok_or_else(|| {
            LauncherError::new(ErrorCode::AuthDenied, "error.mc_profile_failed", true)
        })?;
        let name = prof_json
            .get("name")
            .and_then(Value::as_str)
            .ok_or_else(|| {
                LauncherError::new(ErrorCode::AuthDenied, "error.mc_profile_failed", true)
            })?;
        let mc_uuid = Uuid::parse_str(raw_id).map_err(|_| {
            LauncherError::new(ErrorCode::AuthDenied, "error.mc_profile_failed", true)
        })?;
        Ok((mc_uuid, name.to_string()))
    }

    /// Polls either a browser PKCE login or a previously started Microsoft Device Code challenge.
    pub async fn poll_microsoft_device_code(
        &self,
        operation_id: Uuid,
    ) -> LauncherResult<MicrosoftPollResult> {
        {
            let mut browser_guard = self.pending_browser.lock().await;
            if let Some(state) = browser_guard.get(&operation_id).cloned() {
                return match state {
                    BrowserAuthState::Pending { expires_at } => {
                        if Utc::now() >= expires_at {
                            browser_guard.remove(&operation_id);
                            Ok(MicrosoftPollResult {
                                state: MicrosoftPollState::Expired,
                                phase: "expired".to_string(),
                                account: None,
                                error: Some(LauncherError::new(
                                    ErrorCode::AuthExpired,
                                    "error.ms_code_expired",
                                    true,
                                )),
                            })
                        } else {
                            Ok(MicrosoftPollResult {
                                state: MicrosoftPollState::Pending,
                                phase: "waiting_browser".to_string(),
                                account: None,
                                error: None,
                            })
                        }
                    }
                    BrowserAuthState::Complete(summary) => {
                        browser_guard.remove(&operation_id);
                        Ok(MicrosoftPollResult {
                            state: MicrosoftPollState::Complete,
                            phase: "complete".to_string(),
                            account: Some(summary),
                            error: None,
                        })
                    }
                    BrowserAuthState::Failed { phase, error } => {
                        browser_guard.remove(&operation_id);
                        let state_enum = match error.code {
                            ErrorCode::AuthExpired => MicrosoftPollState::Expired,
                            ErrorCode::AuthDenied if phase == "declined" => {
                                MicrosoftPollState::Declined
                            }
                            _ => MicrosoftPollState::Error,
                        };
                        Ok(MicrosoftPollResult {
                            state: state_enum,
                            phase,
                            account: None,
                            error: Some(error),
                        })
                    }
                };
            }
        }

        let (device_code, client_id, expires_at) = {
            let guard = self.pending_codes.lock().await;
            let Some(pending) = guard.get(&operation_id) else {
                return Ok(MicrosoftPollResult {
                    state: MicrosoftPollState::Expired,
                    phase: "expired".to_string(),
                    account: None,
                    error: Some(LauncherError::new(
                        ErrorCode::AuthExpired,
                        "error.ms_code_expired",
                        true,
                    )),
                });
            };
            (
                pending.device_code.clone(),
                pending.client_id.clone(),
                pending.expires_at,
            )
        };

        if Utc::now() >= expires_at {
            self.pending_codes.lock().await.remove(&operation_id);
            return Ok(MicrosoftPollResult {
                state: MicrosoftPollState::Expired,
                phase: "expired".to_string(),
                account: None,
                error: Some(LauncherError::new(
                    ErrorCode::AuthExpired,
                    "error.ms_code_expired",
                    true,
                )),
            });
        }

        let client = Self::http_client()?;
        let resp = match client
            .post(MS_TOKEN_URL)
            .form(&[
                ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
                ("client_id", client_id.as_str()),
                ("device_code", device_code.as_str()),
            ])
            .send()
            .await
        {
            Ok(r) => r,
            Err(_) => {
                return Ok(MicrosoftPollResult {
                    state: MicrosoftPollState::Pending,
                    phase: "waiting_network".to_string(),
                    account: None,
                    error: None,
                });
            }
        };

        let status = resp.status().as_u16();
        let body: Value = resp.json().await.unwrap_or(Value::Null);

        if let Some(err_code) = body.get("error").and_then(Value::as_str) {
            return match err_code {
                "authorization_pending" => Ok(MicrosoftPollResult {
                    state: MicrosoftPollState::Pending,
                    phase: "waiting_browser".to_string(),
                    account: None,
                    error: None,
                }),
                "slow_down" => Ok(MicrosoftPollResult {
                    state: MicrosoftPollState::SlowDown,
                    phase: "waiting_browser".to_string(),
                    account: None,
                    error: None,
                }),
                "authorization_declined" => {
                    self.pending_codes.lock().await.remove(&operation_id);
                    Ok(MicrosoftPollResult {
                        state: MicrosoftPollState::Declined,
                        phase: "declined".to_string(),
                        account: None,
                        error: Some(LauncherError::new(
                            ErrorCode::AuthDenied,
                            "error.ms_declined",
                            true,
                        )),
                    })
                }
                "expired_token" => {
                    self.pending_codes.lock().await.remove(&operation_id);
                    Ok(MicrosoftPollResult {
                        state: MicrosoftPollState::Expired,
                        phase: "expired".to_string(),
                        account: None,
                        error: Some(LauncherError::new(
                            ErrorCode::AuthExpired,
                            "error.ms_code_expired",
                            true,
                        )),
                    })
                }
                _ if status == 429 || status >= 500 => Ok(MicrosoftPollResult {
                    state: MicrosoftPollState::SlowDown,
                    phase: "waiting_browser".to_string(),
                    account: None,
                    error: None,
                }),
                _ => {
                    self.pending_codes.lock().await.remove(&operation_id);
                    Ok(MicrosoftPollResult {
                        state: MicrosoftPollState::Error,
                        phase: "oauth".to_string(),
                        account: None,
                        error: Some(LauncherError::new(
                            ErrorCode::AuthDenied,
                            "error.ms_oauth_bad_response",
                            true,
                        )),
                    })
                }
            };
        }

        let (Some(ms_access), ms_refresh) = (
            body.get("access_token").and_then(Value::as_str),
            body.get("refresh_token")
                .and_then(Value::as_str)
                .map(str::to_owned),
        ) else {
            if status == 429 || status >= 500 {
                return Ok(MicrosoftPollResult {
                    state: MicrosoftPollState::SlowDown,
                    phase: "waiting_browser".to_string(),
                    account: None,
                    error: None,
                });
            }
            return Ok(MicrosoftPollResult {
                state: MicrosoftPollState::Error,
                phase: "oauth".to_string(),
                account: None,
                error: Some(LauncherError::new(
                    ErrorCode::AuthDenied,
                    "error.ms_oauth_bad_response",
                    true,
                )),
            });
        };

        // Remove pending code now that MS issued tokens.
        self.pending_codes.lock().await.remove(&operation_id);

        let (mc_token, expires_at, xuid) =
            match Self::exchange_xbox_and_minecraft(&client, ms_access).await {
                Ok(res) => res,
                Err(e) => {
                    return Ok(MicrosoftPollResult {
                        state: MicrosoftPollState::Error,
                        phase: "xbox_minecraft".to_string(),
                        account: None,
                        error: Some(e),
                    });
                }
            };

        let (mc_uuid, player_name) =
            match Self::check_entitlements_and_profile(&client, &mc_token).await {
                Ok(res) => res,
                Err(e) => {
                    return Ok(MicrosoftPollResult {
                        state: MicrosoftPollState::Error,
                        phase: "entitlements".to_string(),
                        account: None,
                        error: Some(e),
                    });
                }
            };

        // Upsert account summary (stable account_id per Microsoft UUID).
        let account_id = mc_uuid;
        let secret_payload = serde_json::to_string(&StoredToken {
            access_token: mc_token,
            refresh_token: ms_refresh,
            expires_at,
            mc_uuid,
            xuid,
        })
        .map_err(|_| {
            LauncherError::new(ErrorCode::Unknown, "error.token_serialize_failed", false)
        })?;

        self.secrets
            .set(&format!("account:{account_id}"), &secret_payload)?;

        let summary = AccountSummary {
            account_id,
            kind: AccountKind::Microsoft,
            display_name: player_name,
            state: AccountState::Ready,
            permitted_scopes: vec![
                LaunchScope::Local,
                LaunchScope::OnlineIS7MC,
                LaunchScope::OnlineOther,
            ],
            duplicate_name_warning: false,
            avatar_ref: None,
        };

        let mut list = self.accounts.lock().await;
        if let Some(existing) = list.iter_mut().find(|a| a.account_id == account_id) {
            *existing = summary.clone();
        } else {
            list.push(summary.clone());
        }
        self.persist(&list).await?;

        Ok(MicrosoftPollResult {
            state: MicrosoftPollState::Complete,
            phase: "complete".to_string(),
            account: Some(summary),
            error: None,
        })
    }

    async fn try_refresh_stored_token(
        &self,
        account_id: Uuid,
        old: &StoredToken,
    ) -> LauncherResult<StoredToken> {
        let refresh = old.refresh_token.as_deref().ok_or_else(|| {
            LauncherError::new(ErrorCode::AuthExpired, "error.ms_token_expired", true)
                .with_hint("sign_in_microsoft")
        })?;
        let client_id = self.current_client_id().await.ok_or_else(|| {
            LauncherError::new(ErrorCode::AuthRequired, "error.ms_client_id_missing", true)
        })?;
        let client = Self::http_client()?;
        let resp = client
            .post(MS_TOKEN_URL)
            .form(&[
                ("grant_type", "refresh_token"),
                ("client_id", client_id.as_str()),
                ("refresh_token", refresh),
                ("scope", MS_SCOPE),
            ])
            .send()
            .await
            .map_err(|_| {
                LauncherError::new(
                    ErrorCode::ServerUnreachable,
                    "error.ms_oauth_unreachable",
                    true,
                )
            })?;
        let status = resp.status();
        let body: Value = resp.json().await.unwrap_or(Value::Null);
        let ms_access = body
            .get("access_token")
            .and_then(Value::as_str)
            .filter(|_| status.is_success())
            .ok_or_else(|| {
                LauncherError::new(ErrorCode::AuthExpired, "error.ms_token_expired", true)
                    .with_hint("sign_in_microsoft")
            })?;
        let new_refresh = body
            .get("refresh_token")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .or_else(|| old.refresh_token.clone());

        let (mc_token, expires_at, xuid) =
            Self::exchange_xbox_and_minecraft(&client, ms_access).await?;
        let updated = StoredToken {
            access_token: mc_token,
            refresh_token: new_refresh,
            expires_at,
            mc_uuid: old.mc_uuid,
            xuid,
        };
        let encoded = serde_json::to_string(&updated).map_err(|_| {
            LauncherError::new(ErrorCode::Unknown, "error.token_serialize_failed", false)
        })?;
        self.secrets
            .set(&format!("account:{account_id}"), &encoded)?;
        Ok(updated)
    }

    /// Resolves an opaque session handle for launch, serializing refreshes across concurrent callers.
    pub async fn session_for(
        &self,
        account_id: Uuid,
        scope: LaunchScope,
    ) -> LauncherResult<SessionHandle> {
        let _guard = self.refresh_lock.lock().await;
        let list = self.accounts.lock().await;
        let summary = list
            .iter()
            .find(|a| a.account_id == account_id)
            .cloned()
            .ok_or_else(|| {
                LauncherError::new(ErrorCode::AuthRequired, "error.account_not_found", true)
            })?;
        drop(list);

        if summary.kind == AccountKind::Offline {
            if scope == LaunchScope::OnlineIS7MC
                && !summary.permitted_scopes.contains(&LaunchScope::OnlineIS7MC)
            {
                return Err(LauncherError::new(
                    ErrorCode::OfflineScopeDenied,
                    "error.offline_scope_denied_online",
                    true,
                )
                .with_hint("sign_in_microsoft"));
            }
            return Ok(SessionHandle {
                account_id: summary.account_id,
                kind: AccountKind::Offline,
                player_name: summary.display_name.clone(),
                protocol_uuid: derive_offline_protocol_uuid(&summary.display_name),
                xuid: None,
                access_token: None,
                expires_at: None,
            });
        }

        let secret = self
            .secrets
            .get(&format!("account:{account_id}"))?
            .ok_or_else(|| {
                LauncherError::new(ErrorCode::AuthExpired, "error.ms_token_missing", true)
                    .with_hint("sign_in_microsoft")
            })?;

        let mut parsed: StoredToken = serde_json::from_str(&secret).map_err(|_| {
            LauncherError::new(ErrorCode::AuthExpired, "error.ms_token_corrupt", true)
        })?;

        // Renew automatically when less than 1 hour remains (per Horizon `RENEW_BEFORE`).
        if parsed.expires_at <= Utc::now() + Duration::hours(1) {
            if let Ok(renewed) = self.try_refresh_stored_token(account_id, &parsed).await {
                parsed = renewed;
            } else if parsed.expires_at <= Utc::now() + Duration::seconds(30) {
                return Err(LauncherError::new(
                    ErrorCode::AuthExpired,
                    "error.ms_token_expired",
                    true,
                )
                .with_hint("sign_in_microsoft"));
            }
        }

        Ok(SessionHandle {
            account_id: summary.account_id,
            kind: AccountKind::Microsoft,
            player_name: summary.display_name,
            protocol_uuid: parsed.mc_uuid,
            xuid: parsed.xuid,
            access_token: Some(parsed.access_token),
            expires_at: Some(parsed.expires_at),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn offline_profile_lifecycle_and_scope_separation() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("accounts.json");
        let secrets = Arc::new(InMemorySecretStore::default());
        let broker = AccountBroker::new(Some(path.clone()), secrets, None).unwrap();

        assert!(broker.create_offline_profile("a").await.is_err());
        assert!(broker.create_offline_profile("bad name!").await.is_err());

        let p1 = broker.create_offline_profile("PlayerOne").await.unwrap();
        assert!(!p1.duplicate_name_warning);
        assert_eq!(p1.state, AccountState::OfflineOnly);

        let p2 = broker.create_offline_profile("playerone").await.unwrap();
        assert!(p2.duplicate_name_warning);
        assert_ne!(p1.account_id, p2.account_id);

        let sess = broker
            .session_for(p1.account_id, LaunchScope::Local)
            .await
            .unwrap();
        assert!(!sess.has_online_token());
        assert!(sess.to_horizon_session_json().is_none());

        let err = broker
            .session_for(p1.account_id, LaunchScope::OnlineIS7MC)
            .await
            .unwrap_err();
        assert_eq!(err.code, ErrorCode::OfflineScopeDenied);

        let raw = std::fs::read_to_string(&path).unwrap();
        assert!(!raw.contains("access_token"));
        assert!(!raw.contains("refresh_token"));

        broker.remove_account(p1.account_id).await.unwrap();
        let remaining = broker.list_profiles().await;
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].account_id, p2.account_id);
    }

    #[tokio::test]
    async fn microsoft_without_client_id_fails_closed_and_supports_runtime_config() {
        let secrets = Arc::new(InMemorySecretStore::default());
        let broker = AccountBroker::new(None, secrets, None).unwrap();
        assert!(!broker.has_ms_client_id().await);
        let err = broker
            .begin_microsoft_device_code(Uuid::new_v4())
            .await
            .unwrap_err();
        assert_eq!(err.code, ErrorCode::AuthRequired);

        broker
            .set_ms_client_id(Some("00000000-0000-0000-0000-000000000001".to_string()))
            .await;
        assert!(broker.has_ms_client_id().await);
    }

    #[test]
    fn secret_chunking_round_trips_large_tokens_and_handles_utf8() {
        let long = "tok_".to_string() + &"a1b2c3d4é".repeat(400);
        let chunks = split_secret_chunks(&long, CRED_CHUNK_BYTES);
        assert!(chunks.len() >= 2);
        assert!(chunks.iter().all(|c| c.len() <= CRED_CHUNK_BYTES));
        assert_eq!(chunks.concat(), long);
        assert_eq!(chunk_key("acct", 0), "acct");
        assert_eq!(chunk_key("acct", 2), "acct.2");
    }

    #[test]
    fn xsts_errors_and_pending_debug_redaction() {
        assert_eq!(map_xsts_error(2148916233).message_key, "error.xsts_no_xbox");
        assert_eq!(map_xsts_error(2148916235).message_key, "error.xsts_region");
        assert_eq!(
            map_xsts_error(2148916236).message_key,
            "error.xsts_adult_verify"
        );
        assert_eq!(
            map_xsts_error(2148916238).message_key,
            "error.xsts_child_account"
        );
        let pending = PendingDeviceCode {
            device_code: "SECRET_DEVICE_CODE".to_string(),
            client_id: "cid".to_string(),
            expires_at: Utc::now(),
            interval_secs: 5,
        };
        let dbg = format!("{pending:?}");
        assert!(!dbg.contains("SECRET_DEVICE_CODE"));
    }

    #[test]
    fn pkce_s256_vector_and_callback_parser() {
        // RFC 7636 Appendix B test vector.
        let verifier = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
        assert_eq!(
            compute_pkce_s256_challenge(verifier),
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
        let req = "GET /callback?code=abc123&state=xyz789 HTTP/1.1\r\nHost: localhost\r\n\r\n";
        assert_eq!(
            parse_oauth_callback_request(req),
            Some((Some("abc123".to_string()), Some("xyz789".to_string()), None))
        );
        assert_eq!(
            parse_oauth_callback_request("GET /favicon.ico HTTP/1.1\r\n\r\n"),
            None
        );
        let html = build_oauth_html_response(true, "OK", "Done");
        assert!(html.starts_with("HTTP/1.1 200 OK"));
        assert!(html.contains("IS7MC LAUNCHER"));
    }

    #[test]
    fn prune_stale_pending_entries_bounds_memory() {
        let now = Utc::now();
        let mut browser = HashMap::new();
        // Add expired and completed entries plus more than the cap of active entries.
        browser.insert(
            Uuid::new_v4(),
            BrowserAuthState::Pending {
                expires_at: now - Duration::seconds(10),
            },
        );
        browser.insert(
            Uuid::new_v4(),
            BrowserAuthState::Failed {
                phase: "expired".to_string(),
                error: LauncherError::new(ErrorCode::AuthExpired, "error.ms_code_expired", true),
            },
        );
        for _ in 0..(MAX_PENDING_AUTH_ENTRIES + 4) {
            browser.insert(
                Uuid::new_v4(),
                BrowserAuthState::Pending {
                    expires_at: now + Duration::seconds(120),
                },
            );
        }
        prune_pending_browser(&mut browser, now);
        assert!(browser.len() < MAX_PENDING_AUTH_ENTRIES);

        let mut codes = HashMap::new();
        codes.insert(
            Uuid::new_v4(),
            PendingDeviceCode {
                device_code: "old".to_string(),
                client_id: "cid".to_string(),
                expires_at: now - Duration::seconds(1),
                interval_secs: 5,
            },
        );
        for i in 0..(MAX_PENDING_AUTH_ENTRIES + 3) {
            codes.insert(
                Uuid::new_v4(),
                PendingDeviceCode {
                    device_code: format!("code-{i}"),
                    client_id: "cid".to_string(),
                    expires_at: now + Duration::seconds(120),
                    interval_secs: 5,
                },
            );
        }
        prune_pending_codes(&mut codes, now);
        assert!(codes.len() < MAX_PENDING_AUTH_ENTRIES);
    }
}

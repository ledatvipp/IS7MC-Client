//! Typed account model separating Microsoft OAuth (OS secure store with 2000-byte chunking
//! matching Horizon's Windows Credential Manager limit) and explicit local Offline profiles.
//! Never persists tokens/secrets in JSON files or exposes them in `AccountSummary`.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use chrono::{DateTime, Duration, Utc};
use launcher_contracts::{
    validate_offline_username, AccountKind, AccountState, AccountSummary, DeviceCodeChallenge,
    ErrorCode, LaunchScope, LauncherError, LauncherResult, MicrosoftBrowserAuthStart,
    MicrosoftPollResult, MicrosoftPollState,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tokio::sync::Mutex;
use tokio::task::AbortHandle;
use url::Url;
use uuid::Uuid;

mod callback;
mod chain;

use callback::{Callback, Loopback};
use chain::{Endpoints, MsTokens, TokenError};

const MS_SCOPE: &str = "XboxLive.signin offline_access";
const BROWSER_LOGIN_SECS: u64 = 300;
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
    Pending {
        expires_at: DateTime<Utc>,
        phase: &'static str,
    },
    Complete(AccountSummary),
    Failed {
        phase: String,
        error: LauncherError,
    },
}

fn prune_pending_browser(map: &mut HashMap<Uuid, BrowserAuthState>, now: DateTime<Utc>) {
    map.retain(|_, state| match state {
        BrowserAuthState::Pending { expires_at, .. } => *expires_at > now,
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

/// Where signed-in accounts end up. Cloned into the background browser sign-in.
#[derive(Clone)]
struct AccountVault {
    store_path: Option<PathBuf>,
    secrets: Arc<dyn SecretStore>,
    accounts: Arc<Mutex<Vec<AccountSummary>>>,
}

impl AccountVault {
    /// Runs the rest of the chain for fresh Microsoft tokens and stores the account.
    /// `phase` hears which step is running.
    async fn finish_sign_in(
        &self,
        endpoints: &Endpoints,
        tokens: MsTokens,
        phase: impl Fn(&'static str),
    ) -> Result<AccountSummary, (&'static str, LauncherError)> {
        let client = chain::http_client().map_err(|e| ("oauth", e))?;
        phase("xbox");
        let (mc_token, expires_at, xuid) =
            chain::exchange_xbox_and_minecraft(&client, endpoints, &tokens.access)
                .await
                .map_err(|e| ("xbox_minecraft", e))?;
        phase("profile");
        let (mc_uuid, player_name) =
            chain::check_entitlements_and_profile(&client, endpoints, &mc_token)
                .await
                .map_err(|e| ("entitlements", e))?;

        // Stable account_id per Minecraft UUID, so signing in again updates in place.
        self.store_token(
            mc_uuid,
            &StoredToken {
                access_token: mc_token,
                refresh_token: tokens.refresh,
                expires_at,
                mc_uuid,
                xuid,
            },
        )
        .map_err(|e| ("persist", e))?;

        let summary = AccountSummary {
            account_id: mc_uuid,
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
        match list.iter_mut().find(|a| a.account_id == mc_uuid) {
            Some(existing) => *existing = summary.clone(),
            None => list.push(summary.clone()),
        }
        persist_accounts_file(self.store_path.as_ref(), &list)
            .await
            .map_err(|e| ("persist", e))?;
        Ok(summary)
    }

    fn store_token(&self, account_id: Uuid, token: &StoredToken) -> LauncherResult<()> {
        let encoded = serde_json::to_string(token).map_err(|_| {
            LauncherError::new(ErrorCode::Unknown, "error.token_serialize_failed", false)
        })?;
        self.secrets.set(&format!("account:{account_id}"), &encoded)
    }
}

type PendingBrowser = Arc<std::sync::Mutex<HashMap<Uuid, BrowserAuthState>>>;

/// A poisoned map only holds sign-in progress; keep serving it.
fn lock<T>(mutex: &std::sync::Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// The background half of a browser sign-in: callback, token exchange, account.
struct BrowserLogin {
    operation_id: Uuid,
    listener: Loopback,
    state_token: String,
    code_verifier: String,
    client_id: String,
    redirect_uri: String,
    endpoints: Endpoints,
    vault: AccountVault,
    pending: PendingBrowser,
}

impl BrowserLogin {
    async fn run(self) {
        let outcome = self.sign_in().await;
        let state = match outcome {
            Ok(summary) => BrowserAuthState::Complete(summary),
            Err((phase, error)) => BrowserAuthState::Failed {
                phase: phase.to_string(),
                error,
            },
        };
        lock(&self.pending).insert(self.operation_id, state);
    }

    fn set_phase(&self, next: &'static str) {
        if let Some(BrowserAuthState::Pending { expires_at, phase }) =
            lock(&self.pending).get_mut(&self.operation_id)
        {
            *phase = next;
            // The browser step is over: the remaining requests get their own time.
            *expires_at = Utc::now() + Duration::seconds(90);
        }
    }

    async fn sign_in(&self) -> Result<AccountSummary, (&'static str, LauncherError)> {
        let deadline =
            tokio::time::Instant::now() + std::time::Duration::from_secs(BROWSER_LOGIN_SECS);
        let code = match self
            .listener
            .wait_for_callback(&self.state_token, deadline)
            .await
        {
            Some(Callback::Code(code)) => code,
            Some(Callback::Declined) => {
                return Err((
                    "declined",
                    LauncherError::new(ErrorCode::AuthDenied, "error.ms_declined", true),
                ));
            }
            None => {
                return Err((
                    "expired",
                    LauncherError::new(ErrorCode::AuthExpired, "error.ms_code_expired", true),
                ));
            }
        };

        self.set_phase("token");
        let client = chain::http_client().map_err(|e| ("oauth", e))?;
        let tokens = chain::token_request(
            &client,
            &self.endpoints.token,
            &[
                ("client_id", &self.client_id),
                ("grant_type", "authorization_code"),
                ("code", &code),
                ("redirect_uri", &self.redirect_uri),
                ("code_verifier", &self.code_verifier),
                ("scope", MS_SCOPE),
            ],
        )
        .await
        .map_err(|e| ("oauth", sign_in_token_error(&e)))?;

        self.vault
            .finish_sign_in(&self.endpoints, tokens, |phase| self.set_phase(phase))
            .await
    }
}

fn sign_in_token_error(error: &TokenError) -> LauncherError {
    if error.is_transient() {
        LauncherError::new(
            ErrorCode::ServerUnreachable,
            "error.ms_oauth_unreachable",
            true,
        )
    } else {
        LauncherError::new(ErrorCode::AuthDenied, "error.ms_oauth_bad_response", true)
    }
}

fn poll_result(
    state: MicrosoftPollState,
    phase: &str,
    error: Option<LauncherError>,
) -> MicrosoftPollResult {
    MicrosoftPollResult {
        state,
        phase: phase.to_string(),
        account: None,
        error,
    }
}

fn poll_complete(account: AccountSummary) -> MicrosoftPollResult {
    MicrosoftPollResult {
        state: MicrosoftPollState::Complete,
        phase: "complete".to_string(),
        account: Some(account),
        error: None,
    }
}

fn poll_expired() -> MicrosoftPollResult {
    poll_result(
        MicrosoftPollState::Expired,
        "expired",
        Some(LauncherError::new(
            ErrorCode::AuthExpired,
            "error.ms_code_expired",
            true,
        )),
    )
}

pub struct AccountBroker {
    vault: AccountVault,
    endpoints: Endpoints,
    refresh_lock: Mutex<()>,
    ms_client_id: Mutex<Option<String>>,
    pending_codes: Mutex<HashMap<Uuid, PendingDeviceCode>>,
    pending_browser: PendingBrowser,
    browser_tasks: std::sync::Mutex<HashMap<Uuid, AbortHandle>>,
}

/// The client id compiled into this build, if any.
fn build_time_client_id() -> Option<String> {
    option_env!("IS7MC_MS_CLIENT_ID").map(str::to_owned)
}

fn clean_client_id(client_id: Option<String>) -> Option<String> {
    client_id
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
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

        Ok(Self {
            vault: AccountVault {
                store_path,
                secrets,
                accounts: Arc::new(Mutex::new(loaded)),
            },
            endpoints: Endpoints::default(),
            refresh_lock: Mutex::new(()),
            ms_client_id: Mutex::new(clean_client_id(ms_client_id.or_else(build_time_client_id))),
            pending_codes: Mutex::new(HashMap::new()),
            pending_browser: Arc::default(),
            browser_tasks: std::sync::Mutex::default(),
        })
    }

    /// Sets the Azure application (client) id; `None` returns to the build's own.
    pub async fn set_ms_client_id(&self, client_id: Option<String>) -> LauncherResult<()> {
        let cleaned = clean_client_id(client_id);
        if cleaned
            .as_deref()
            .is_some_and(|id| Uuid::parse_str(id).is_err())
        {
            return Err(LauncherError::new(
                ErrorCode::AuthRequired,
                "error.ms_client_id_invalid",
                true,
            ));
        }
        *self.ms_client_id.lock().await = cleaned.or_else(build_time_client_id);
        Ok(())
    }

    pub async fn has_ms_client_id(&self) -> bool {
        self.ms_client_id.lock().await.is_some()
    }

    async fn current_client_id(&self) -> Option<String> {
        self.ms_client_id.lock().await.clone()
    }

    async fn require_client_id(&self) -> LauncherResult<String> {
        self.current_client_id().await.ok_or_else(|| {
            LauncherError::new(ErrorCode::AuthRequired, "error.ms_client_id_missing", true)
                .with_hint("configure_ms_client_id")
        })
    }

    async fn persist(&self, accounts: &[AccountSummary]) -> LauncherResult<()> {
        persist_accounts_file(self.vault.store_path.as_ref(), accounts).await
    }

    pub async fn list_profiles(&self) -> Vec<AccountSummary> {
        self.vault.accounts.lock().await.clone()
    }

    pub async fn create_offline_profile(&self, raw_name: &str) -> LauncherResult<AccountSummary> {
        let name = validate_offline_username(raw_name)?;
        let mut list = self.vault.accounts.lock().await;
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
        let mut list = self.vault.accounts.lock().await;
        let before = list.len();
        list.retain(|a| a.account_id != account_id);
        if list.len() == before {
            return Err(LauncherError::new(
                ErrorCode::Unknown,
                "error.account_not_found",
                true,
            ));
        }
        self.vault
            .secrets
            .delete(&format!("account:{account_id}"))?;
        self.persist(&list).await?;
        Ok(())
    }

    /// Initiates Microsoft OAuth 2.0 Authorization Code + PKCE (RFC 8252) with a temporary
    /// loopback listener. Any earlier browser sign-in is cancelled.
    pub async fn begin_microsoft_browser_login(
        &self,
        operation_id: Uuid,
    ) -> LauncherResult<MicrosoftBrowserAuthStart> {
        let client_id = self.require_client_id().await?;
        self.cancel_browser_logins();

        let listener = Loopback::bind().await.map_err(|_| {
            LauncherError::new(ErrorCode::Unknown, "error.ms_oauth_unreachable", true)
        })?;
        let redirect_uri = format!("http://localhost:{}/callback", listener.port);
        let (code_verifier, code_challenge) = callback::generate_pkce_pair();
        let state_token = callback::generate_oauth_state();

        let mut url = Url::parse(&self.endpoints.authorize).map_err(|_| {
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

        let now = Utc::now();
        {
            let mut map = lock(&self.pending_browser);
            prune_pending_browser(&mut map, now);
            map.insert(
                operation_id,
                BrowserAuthState::Pending {
                    expires_at: now + Duration::seconds(BROWSER_LOGIN_SECS as i64),
                    phase: "waiting_browser",
                },
            );
        }

        let login = BrowserLogin {
            operation_id,
            listener,
            state_token,
            code_verifier,
            client_id,
            redirect_uri: redirect_uri.clone(),
            endpoints: self.endpoints.clone(),
            vault: self.vault.clone(),
            pending: Arc::clone(&self.pending_browser),
        };
        let task = tokio::spawn(login.run());
        lock(&self.browser_tasks).insert(operation_id, task.abort_handle());

        Ok(MicrosoftBrowserAuthStart {
            operation_id,
            auth_url,
            redirect_uri,
            expires_in_secs: BROWSER_LOGIN_SECS,
        })
    }

    fn cancel_browser_logins(&self) {
        for (_, task) in lock(&self.browser_tasks).drain() {
            task.abort();
        }
        lock(&self.pending_browser).clear();
    }

    /// Stops a pending browser or device-code sign-in; its listener closes at once.
    pub async fn cancel_microsoft_login(&self, operation_id: Uuid) {
        if let Some(task) = lock(&self.browser_tasks).remove(&operation_id) {
            task.abort();
        }
        lock(&self.pending_browser).remove(&operation_id);
        self.pending_codes.lock().await.remove(&operation_id);
    }

    /// Initiates Microsoft OAuth 2.0 Device Code flow (RFC 8628).
    /// Returns `AUTH_REQUIRED` if no public-client ID has been configured.
    pub async fn begin_microsoft_device_code(
        &self,
        operation_id: Uuid,
    ) -> LauncherResult<DeviceCodeChallenge> {
        let client_id = self.require_client_id().await?;
        let client = chain::http_client()?;
        let resp = client
            .post(&self.endpoints.device_code)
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

    /// The state of a browser sign-in, or `None` when `operation_id` is not one.
    fn poll_browser_login(&self, operation_id: Uuid) -> Option<MicrosoftPollResult> {
        let mut map = lock(&self.pending_browser);
        let state = map.get(&operation_id).cloned()?;
        let result = match state {
            BrowserAuthState::Pending { expires_at, phase } if Utc::now() < expires_at => {
                return Some(poll_result(MicrosoftPollState::Pending, phase, None));
            }
            BrowserAuthState::Pending { .. } => poll_expired(),
            BrowserAuthState::Complete(summary) => poll_complete(summary),
            BrowserAuthState::Failed { phase, error } => {
                let state = match error.code {
                    ErrorCode::AuthExpired => MicrosoftPollState::Expired,
                    ErrorCode::AuthDenied if phase == "declined" => MicrosoftPollState::Declined,
                    _ => MicrosoftPollState::Error,
                };
                poll_result(state, &phase, Some(error))
            }
        };
        map.remove(&operation_id);
        drop(map);
        lock(&self.browser_tasks).remove(&operation_id);
        Some(result)
    }

    /// Polls either a browser PKCE login or a previously started Microsoft Device Code challenge.
    pub async fn poll_microsoft_device_code(
        &self,
        operation_id: Uuid,
    ) -> LauncherResult<MicrosoftPollResult> {
        if let Some(result) = self.poll_browser_login(operation_id) {
            return Ok(result);
        }

        let (device_code, client_id, expires_at) = {
            let guard = self.pending_codes.lock().await;
            let Some(pending) = guard.get(&operation_id) else {
                return Ok(poll_expired());
            };
            (
                pending.device_code.clone(),
                pending.client_id.clone(),
                pending.expires_at,
            )
        };
        if Utc::now() >= expires_at {
            self.pending_codes.lock().await.remove(&operation_id);
            return Ok(poll_expired());
        }

        let client = chain::http_client()?;
        let tokens = chain::token_request(
            &client,
            &self.endpoints.token,
            &[
                ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
                ("client_id", &client_id),
                ("device_code", &device_code),
            ],
        )
        .await;

        let tokens = match tokens {
            Ok(tokens) => tokens,
            Err(TokenError::Unreachable) => {
                return Ok(poll_result(
                    MicrosoftPollState::Pending,
                    "waiting_network",
                    None,
                ));
            }
            Err(TokenError::Rejected { error, status }) => {
                let (state, phase, failure) = match error.as_str() {
                    "authorization_pending" => {
                        return Ok(poll_result(
                            MicrosoftPollState::Pending,
                            "waiting_browser",
                            None,
                        ));
                    }
                    "slow_down" => {
                        return Ok(poll_result(
                            MicrosoftPollState::SlowDown,
                            "waiting_browser",
                            None,
                        ));
                    }
                    _ if status == 429 || status >= 500 => {
                        return Ok(poll_result(
                            MicrosoftPollState::SlowDown,
                            "waiting_browser",
                            None,
                        ));
                    }
                    "authorization_declined" => (
                        MicrosoftPollState::Declined,
                        "declined",
                        LauncherError::new(ErrorCode::AuthDenied, "error.ms_declined", true),
                    ),
                    "expired_token" => {
                        self.pending_codes.lock().await.remove(&operation_id);
                        return Ok(poll_expired());
                    }
                    _ => (
                        MicrosoftPollState::Error,
                        "oauth",
                        LauncherError::new(
                            ErrorCode::AuthDenied,
                            "error.ms_oauth_bad_response",
                            true,
                        ),
                    ),
                };
                self.pending_codes.lock().await.remove(&operation_id);
                return Ok(poll_result(state, phase, Some(failure)));
            }
        };

        // Microsoft issued tokens: the code is spent. A cancel before this point wins.
        if self
            .pending_codes
            .lock()
            .await
            .remove(&operation_id)
            .is_none()
        {
            return Ok(poll_expired());
        }
        Ok(
            match self
                .vault
                .finish_sign_in(&self.endpoints, tokens, |_| {})
                .await
            {
                Ok(summary) => poll_complete(summary),
                Err((phase, error)) => poll_result(MicrosoftPollState::Error, phase, Some(error)),
            },
        )
    }

    async fn try_refresh_stored_token(
        &self,
        account_id: Uuid,
        old: &StoredToken,
    ) -> LauncherResult<StoredToken> {
        let sign_in_again = || {
            LauncherError::new(ErrorCode::AuthExpired, "error.ms_token_expired", true)
                .with_hint("sign_in_microsoft")
        };
        let refresh = old.refresh_token.as_deref().ok_or_else(sign_in_again)?;
        let client_id = self.require_client_id().await?;
        let client = chain::http_client()?;
        let tokens = chain::token_request(
            &client,
            &self.endpoints.token,
            &[
                ("grant_type", "refresh_token"),
                ("client_id", &client_id),
                ("refresh_token", refresh),
                ("scope", MS_SCOPE),
            ],
        )
        .await
        .map_err(|e| {
            if e.is_transient() {
                sign_in_token_error(&e)
            } else {
                sign_in_again()
            }
        })?;

        let (mc_token, expires_at, xuid) =
            chain::exchange_xbox_and_minecraft(&client, &self.endpoints, &tokens.access).await?;
        let updated = StoredToken {
            access_token: mc_token,
            refresh_token: tokens.refresh.or_else(|| old.refresh_token.clone()),
            expires_at,
            mc_uuid: old.mc_uuid,
            xuid,
        };
        self.vault.store_token(account_id, &updated)?;
        Ok(updated)
    }

    /// Resolves an opaque session handle for launch, serializing refreshes across concurrent callers.
    pub async fn session_for(
        &self,
        account_id: Uuid,
        scope: LaunchScope,
    ) -> LauncherResult<SessionHandle> {
        let _guard = self.refresh_lock.lock().await;
        let list = self.vault.accounts.lock().await;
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
            .vault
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
            match self.try_refresh_stored_token(account_id, &parsed).await {
                Ok(renewed) => parsed = renewed,
                // Say why: an offline machine is not an expired sign-in.
                Err(error) if parsed.expires_at <= Utc::now() + Duration::seconds(30) => {
                    return Err(error);
                }
                Err(_) => {}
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
mod flow_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use callback::{
        build_oauth_html_response, compute_pkce_s256_challenge, parse_oauth_callback_request,
    };
    use chain::map_xsts_error;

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
            .await
            .unwrap();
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
                phase: "waiting_browser",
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
                    phase: "waiting_browser",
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

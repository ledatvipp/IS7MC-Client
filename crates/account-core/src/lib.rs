//! Typed account model separating Microsoft OAuth (OS secure store) and explicit local Offline profiles.
//! Never persists tokens/secrets in JSON files or exposes them in `AccountSummary`.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use chrono::{DateTime, Duration, Utc};
use launcher_contracts::{
    validate_offline_username, AccountKind, AccountState, AccountSummary, DeviceCodeChallenge,
    ErrorCode, LaunchScope, LauncherError, LauncherResult,
};
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;
use uuid::Uuid;

/// Opaque session handle kept inside core memory only. NEVER serialized to UI or logs.
pub struct SessionHandle {
    pub account_id: Uuid,
    pub kind: AccountKind,
    pub player_name: String,
    pub protocol_uuid: Uuid,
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

#[cfg(windows)]
pub struct WindowsCredentialStore;

#[cfg(windows)]
impl WindowsCredentialStore {
    fn target_name(key: &str) -> Vec<u16> {
        let full = format!("IS7MC_Client:{key}");
        full.encode_utf16().chain(std::iter::once(0)).collect()
    }
}

#[cfg(windows)]
impl SecretStore for WindowsCredentialStore {
    #[allow(unsafe_code)]
    fn set(&self, key: &str, secret: &str) -> LauncherResult<()> {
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
    fn get(&self, key: &str) -> LauncherResult<Option<String>> {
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
    fn delete(&self, key: &str) -> LauncherResult<()> {
        use windows_sys::Win32::Security::Credentials::{CredDeleteW, CRED_TYPE_GENERIC};
        let target = Self::target_name(key);
        // Ignore not-found error on idempotent delete.
        let _ = unsafe { CredDeleteW(target.as_ptr(), CRED_TYPE_GENERIC, 0) };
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

pub struct AccountBroker {
    store_path: Option<PathBuf>,
    secrets: Arc<dyn SecretStore>,
    refresh_lock: Mutex<()>,
    accounts: Mutex<Vec<AccountSummary>>,
    ms_client_id: Option<String>,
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
            store_path,
            secrets,
            refresh_lock: Mutex::new(()),
            accounts: Mutex::new(loaded),
            ms_client_id: ms_client_id.filter(|s| !s.trim().is_empty()),
        })
    }

    async fn persist(&self, accounts: &[AccountSummary]) -> LauncherResult<()> {
        let Some(ref path) = self.store_path else {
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
        // Wipe any associated secure store credential.
        self.secrets.delete(&format!("account:{account_id}"))?;
        self.persist(&list).await?;
        Ok(())
    }

    /// Initiates real Microsoft OAuth 2.0 Device Code flow (RFC 8628).
    /// Returns `AUTH_REQUIRED` if no public-client ID has been configured.
    pub async fn begin_microsoft_device_code(
        &self,
        operation_id: Uuid,
    ) -> LauncherResult<DeviceCodeChallenge> {
        let client_id = self.ms_client_id.as_deref().ok_or_else(|| {
            LauncherError::new(ErrorCode::AuthRequired, "error.ms_client_id_missing", true)
                .with_hint("configure_ms_client_id")
        })?;

        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(10))
            .build()
            .map_err(|_| {
                LauncherError::new(ErrorCode::NetworkTimeout, "error.http_client_failed", true)
            })?;

        let resp = client
            .post("https://login.microsoftonline.com/consumers/oauth2/v2.0/devicecode")
            .form(&[
                ("client_id", client_id),
                ("scope", "XboxLive.signin offline_access"),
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

        if !resp.status().is_success() {
            return Err(LauncherError::new(
                ErrorCode::AuthDenied,
                "error.ms_device_code_rejected",
                true,
            ));
        }

        #[derive(Deserialize)]
        struct DeviceCodeResp {
            verification_uri: String,
            user_code: String,
            expires_in: u64,
            interval: u64,
        }

        let body: DeviceCodeResp = resp.json().await.map_err(|_| {
            LauncherError::new(ErrorCode::AuthDenied, "error.ms_oauth_bad_response", true)
        })?;

        Ok(DeviceCodeChallenge {
            operation_id,
            verification_uri: body.verification_uri,
            user_code: body.user_code,
            expires_in_secs: body.expires_in,
            interval_secs: body.interval,
        })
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
                access_token: None,
                expires_at: None,
            });
        }

        // Microsoft account requires valid stored token; never silently downgrade to offline.
        let secret = self
            .secrets
            .get(&format!("account:{account_id}"))?
            .ok_or_else(|| {
                LauncherError::new(ErrorCode::AuthExpired, "error.ms_token_missing", true)
                    .with_hint("sign_in_microsoft")
            })?;

        #[derive(Deserialize)]
        struct StoredToken {
            access_token: String,
            expires_at: DateTime<Utc>,
            mc_uuid: Uuid,
        }

        let parsed: StoredToken = serde_json::from_str(&secret).map_err(|_| {
            LauncherError::new(ErrorCode::AuthExpired, "error.ms_token_corrupt", true)
        })?;
        if parsed.expires_at <= Utc::now() + Duration::seconds(30) {
            return Err(
                LauncherError::new(ErrorCode::AuthExpired, "error.ms_token_expired", true)
                    .with_hint("sign_in_microsoft"),
            );
        }

        Ok(SessionHandle {
            account_id: summary.account_id,
            kind: AccountKind::Microsoft,
            player_name: summary.display_name,
            protocol_uuid: parsed.mc_uuid,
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

        // Invalid names rejected
        assert!(broker.create_offline_profile("a").await.is_err());
        assert!(broker.create_offline_profile("bad name!").await.is_err());

        let p1 = broker.create_offline_profile("PlayerOne").await.unwrap();
        assert!(!p1.duplicate_name_warning);
        assert_eq!(p1.state, AccountState::OfflineOnly);

        let p2 = broker.create_offline_profile("playerone").await.unwrap();
        assert!(p2.duplicate_name_warning);
        assert_ne!(p1.account_id, p2.account_id);

        // Local scope allowed
        let sess = broker
            .session_for(p1.account_id, LaunchScope::Local)
            .await
            .unwrap();
        assert!(!sess.has_online_token());

        // Online IS7MC denied by default for offline identity
        let err = broker
            .session_for(p1.account_id, LaunchScope::OnlineIS7MC)
            .await
            .unwrap_err();
        assert_eq!(err.code, ErrorCode::OfflineScopeDenied);

        // File must never contain tokens
        let raw = std::fs::read_to_string(&path).unwrap();
        assert!(!raw.contains("access_token"));
        assert!(!raw.contains("refresh_token"));

        // Removal wipes only the selected entry
        broker.remove_account(p1.account_id).await.unwrap();
        let remaining = broker.list_profiles().await;
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].account_id, p2.account_id);
    }

    #[tokio::test]
    async fn microsoft_without_client_id_fails_closed() {
        let secrets = Arc::new(InMemorySecretStore::default());
        let broker = AccountBroker::new(None, secrets, None).unwrap();
        let err = broker
            .begin_microsoft_device_code(Uuid::new_v4())
            .await
            .unwrap_err();
        assert_eq!(err.code, ErrorCode::AuthRequired);
    }
}

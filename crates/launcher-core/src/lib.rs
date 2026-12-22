//! LauncherOrchestrator — authoritative state machine implementing all commands in `docs/CONTRACTS.md`.

pub mod hardware_tuner;
pub mod news_feed;
pub mod status_probe;
pub mod updater;

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use account_core::{default_secret_store, AccountBroker, SecretStore};
use chrono::Utc;
use classic_adapter::{
    build_classic_launch_spec, discover_java_runtimes, discover_official_minecraft_dir,
    fabric_mods::sync_fabric_mods_for_preset,
    installer::{
        apply_classic_pvp_options, ensure_default_options_txt, fetch_mojang_catalog,
        install_mojang_version,
    },
    java_runtime::ensure_java_runtime,
    list_official_installed_versions, preferred_windowless_java, select_java_runtime,
    DiscoveredJava,
};
use content_store::{
    preview_cache_gc, read_and_check_schema, recover_incomplete_transactions, run_cache_gc,
    write_json_atomic, DataLayout, InstanceLock,
};
use diagnostics::export_diagnostics_zip;
use launcher_contracts::{
    apply_profile_patch, default_modules_for_preset, AccountKind, AccountSummary,
    AiTuneRecommendation, CacheCleanupResult, CachePreview, CatalogEntry, ClassicFlavor,
    DeviceCodeChallenge, DiagnosticsExportResult, Engine, EngineCapability, ErrorCode, EventKind,
    HardwareProfile, Language, LaunchScope, LauncherError, LauncherProfile, LauncherResult,
    LauncherSettings, LauncherSnapshot, ManifestPayload, MicrosoftBrowserAuthStart,
    MicrosoftPollResult, MicrosoftPollState, NewsFeed, OperationEvent, OperationState,
    PlatformInfo, PlayPlan, ProfilePatch, SaveProfileResult, ServerOnlineState,
    ServerStatusSnapshot, SupportStatus, UpdateOffer, CONTRACT_SCHEMA_VERSION, DEFAULT_SERVER_HOST,
    DEFAULT_SERVER_PORT,
};
use manifest_core::{
    bundled_fallback_manifest, is_artifact_revoked, resolve_catalog_entry, HORIZON_RESOURCE_BUILD,
};
use serde::{Deserialize, Serialize};
use tokio::sync::{broadcast, Mutex};
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

pub const LAUNCHER_VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Opens `<game_dir>/logs/<filename>` for redirected child stdout/stderr so game logs are kept
/// cleanly without spawning a console window. Falls back to `Stdio::null()` on any I/O error.
fn open_process_log_stdio(
    game_dir: &Path,
    filename: &str,
) -> (std::process::Stdio, std::process::Stdio) {
    let logs_dir = game_dir.join("logs");
    if std::fs::create_dir_all(&logs_dir).is_ok() {
        if let Ok(stdout_file) = std::fs::File::create(logs_dir.join(filename)) {
            if let Ok(stderr_file) = stdout_file.try_clone() {
                return (
                    std::process::Stdio::from(stdout_file),
                    std::process::Stdio::from(stderr_file),
                );
            }
        }
    }
    (std::process::Stdio::null(), std::process::Stdio::null())
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct PersistedState {
    schema: u32,
    settings: LauncherSettings,
    profiles: Vec<LauncherProfile>,
}

struct ActiveOperation {
    event: OperationEvent,
    cancel: CancellationToken,
}

struct InnerState {
    generation: u64,
    settings: LauncherSettings,
    profiles: Vec<LauncherProfile>,
    manifest: ManifestPayload,
    server_status: ServerStatusSnapshot,
    runtimes: Vec<DiscoveredJava>,
    active_op: Option<ActiveOperation>,
    running_session_id: Option<Uuid>,
    last_preview: Option<CachePreview>,
    last_status_probe: Option<std::time::Instant>,
    running_stop_tx: Option<tokio::sync::oneshot::Sender<()>>,
    official_mc_dir: Option<PathBuf>,
    official_versions: Vec<String>,
    cached_hardware: Option<HardwareProfile>,
    live_classic_catalog: Option<Vec<CatalogEntry>>,
    last_catalog_refresh: Option<std::time::Instant>,
}

pub struct LauncherOrchestrator {
    layout: DataLayout,
    accounts: AccountBroker,
    state: Mutex<InnerState>,
    events_tx: broadcast::Sender<OperationEvent>,
    platform: PlatformInfo,
    started_at: std::time::Instant,
    last_progress_ms: std::sync::atomic::AtomicU64,
}

impl LauncherOrchestrator {
    pub fn open_default() -> LauncherResult<Arc<Self>> {
        let layout = DataLayout::from_env_or_default()?;
        let ms_client_id = std::env::var("IS7MC_MS_CLIENT_ID").ok();
        Self::open_with_opts(layout, default_secret_store(), ms_client_id, true)
    }

    /// Opens the launcher immediately without blocking startup on `java.exe -version` subprocess probes.
    /// Pair with `spawn_background_runtime_discovery()` inside the host's async setup hook.
    pub fn open_default_fast() -> LauncherResult<Arc<Self>> {
        let layout = DataLayout::from_env_or_default()?;
        let ms_client_id = std::env::var("IS7MC_MS_CLIENT_ID").ok();
        Self::open_with_opts(layout, default_secret_store(), ms_client_id, false)
    }

    pub fn open_with(
        layout: DataLayout,
        secrets: Arc<dyn SecretStore>,
        ms_client_id: Option<String>,
    ) -> LauncherResult<Arc<Self>> {
        Self::open_with_opts(layout, secrets, ms_client_id, true)
    }

    fn open_with_opts(
        layout: DataLayout,
        secrets: Arc<dyn SecretStore>,
        ms_client_id: Option<String>,
        discover_java_sync: bool,
    ) -> LauncherResult<Arc<Self>> {
        // Recover any incomplete transactions and remove leftover update swap backups.
        updater::cleanup_previous_update_binary();
        let _ = recover_incomplete_transactions(&layout);

        let platform = PlatformInfo::current();
        let manifest = bundled_fallback_manifest(&platform);
        let state_path = layout.root.join("launcher-state.json");

        let (settings, profiles) = if let Some(val) =
            read_and_check_schema(&state_path, CONTRACT_SCHEMA_VERSION, &layout.backups_dir())?
        {
            let persisted: PersistedState = serde_json::from_value(val).map_err(|_| {
                LauncherError::new(ErrorCode::Unknown, "error.state_corrupt", false)
            })?;
            (persisted.settings, persisted.profiles)
        } else {
            let default_profile = LauncherProfile::default();
            if let Ok(default_game_dir) = layout.ensure_instance_dirs(default_profile.game_dir_id) {
                let _ = content_store::servers_dat::ensure_default_server_entry(
                    &default_game_dir,
                    content_store::servers_dat::DEFAULT_IS7MC_SERVER_NAME,
                    DEFAULT_SERVER_HOST,
                );
            }
            let default_settings = LauncherSettings {
                schema: CONTRACT_SCHEMA_VERSION,
                language: Language::Vi,
                minimize_on_launch: true,
                telemetry_consent: false,
                active_profile_id: default_profile.profile_id,
                active_account_id: None,
                update_channel: "stable".to_string(),
                ms_client_id: None,
            };
            let p = PersistedState {
                schema: CONTRACT_SCHEMA_VERSION,
                settings: default_settings.clone(),
                profiles: vec![default_profile.clone()],
            };
            write_json_atomic(&state_path, &p)?;
            (default_settings, vec![default_profile])
        };

        let effective_ms_id = ms_client_id.or_else(|| settings.ms_client_id.clone());
        let accounts = AccountBroker::new(
            Some(layout.root.join("accounts.json")),
            secrets,
            effective_ms_id,
        )?;

        let runtimes = if discover_java_sync {
            discover_java_runtimes(Some(&layout.runtimes_dir()))
        } else {
            Vec::new()
        };
        let official_mc_dir = discover_official_minecraft_dir();
        let official_versions = official_mc_dir
            .as_deref()
            .map(list_official_installed_versions)
            .unwrap_or_default();
        let (events_tx, _) = broadcast::channel(64);

        let initial_status = ServerStatusSnapshot {
            endpoint_id: "is7mc-main".to_string(),
            host: DEFAULT_SERVER_HOST.to_string(),
            port: DEFAULT_SERVER_PORT,
            state: ServerOnlineState::Unknown,
            players_online: None,
            players_max: None,
            latency_ms: None,
            version_label: None,
            checked_at: Utc::now(),
            stale: true,
        };

        Ok(Arc::new(Self {
            layout,
            accounts,
            state: Mutex::new(InnerState {
                generation: 1,
                settings,
                profiles,
                manifest,
                server_status: initial_status,
                runtimes,
                active_op: None,
                running_session_id: None,
                last_preview: None,
                last_status_probe: None,
                running_stop_tx: None,
                official_mc_dir,
                official_versions,
                cached_hardware: None,
                live_classic_catalog: None,
                last_catalog_refresh: None,
            }),
            events_tx,
            platform,
            started_at: std::time::Instant::now(),
            last_progress_ms: std::sync::atomic::AtomicU64::new(0),
        }))
    }

    pub fn subscribe_events(&self) -> broadcast::Receiver<OperationEvent> {
        self.events_tx.subscribe()
    }

    pub fn layout(&self) -> &DataLayout {
        &self.layout
    }

    /// Probes installed Java 17/21/25 runtimes off the UI/startup thread and updates state.
    pub fn spawn_background_runtime_discovery(self: &Arc<Self>) {
        let this = Arc::clone(self);
        let runtimes_dir = self.layout.runtimes_dir();
        tokio::spawn(async move {
            let discovered =
                tokio::task::spawn_blocking(move || discover_java_runtimes(Some(&runtimes_dir)))
                    .await
                    .unwrap_or_default();
            if !discovered.is_empty() {
                let mut st = this.state.lock().await;
                st.runtimes = discovered;
            }
        });
    }

    fn persist_state(&self, st: &InnerState) -> LauncherResult<()> {
        let state_path = self.layout.root.join("launcher-state.json");
        let persisted = PersistedState {
            schema: CONTRACT_SCHEMA_VERSION,
            settings: st.settings.clone(),
            profiles: st.profiles.clone(),
        };
        write_json_atomic(&state_path, &persisted)
    }

    fn capabilities_locked(&self, st: &InnerState) -> Vec<EngineCapability> {
        let classic_avail = !st.runtimes.is_empty();
        let classic_cap = EngineCapability {
            engine: Engine::Classic,
            available: classic_avail,
            reason_code: if classic_avail {
                None
            } else {
                Some("JAVA_RUNTIME_MISSING".to_string())
            },
            engine_build: None,
            resource_build: None,
        };
        let native_cap = native_adapter::probe_capabilities(
            &self.layout.engines_dir(),
            &self.layout.root.join("horizon-resources"),
        );
        vec![native_cap, classic_cap]
    }

    pub async fn get_snapshot(&self) -> LauncherSnapshot {
        let accounts = self.accounts.list_profiles().await;
        let st = self.state.lock().await;
        let capabilities = self.capabilities_locked(&st);
        let detected_runtimes = st.runtimes.iter().map(|r| r.info.clone()).collect();
        LauncherSnapshot {
            schema: CONTRACT_SCHEMA_VERSION,
            generation: st.generation,
            launcher_version: LAUNCHER_VERSION.to_string(),
            data_root_drive: self.layout.drive_label(),
            platform: self.platform.clone(),
            settings: st.settings.clone(),
            profiles: st.profiles.clone(),
            accounts,
            server_status: st.server_status.clone(),
            capabilities,
            detected_runtimes,
            active_operation: st.active_op.as_ref().map(|o| o.event.clone()),
            running_session_id: st.running_session_id,
            manifest_sequence: st.manifest.sequence,
            manifest_channel: st.manifest.channel.clone(),
            official_minecraft_detected: st.official_mc_dir.is_some(),
            official_installed_versions: st.official_versions.clone(),
        }
    }

    pub async fn list_versions(&self, engine: Option<Engine>) -> Vec<CatalogEntry> {
        let st = self.state.lock().await;
        st.manifest
            .entries
            .iter()
            .filter(|e| engine.is_none_or(|eng| e.engine == eng))
            .cloned()
            .collect()
    }

    /// Returns live Mojang Classic versions (including snapshots when requested) with a 10-minute
    /// cache and clean offline fallback to the bundled manifest. Native Horizon stays pinned.
    pub async fn list_versions_live(
        &self,
        engine: Option<Engine>,
        include_snapshots: bool,
        force_refresh: bool,
    ) -> Vec<CatalogEntry> {
        let wants_classic = engine.is_none_or(|eng| eng == Engine::Classic);
        let should_fetch = if wants_classic {
            let st = self.state.lock().await;
            force_refresh
                || st.live_classic_catalog.is_none()
                || st
                    .last_catalog_refresh
                    .is_none_or(|t| t.elapsed() >= std::time::Duration::from_secs(600))
        } else {
            false
        };

        if should_fetch {
            if let Ok(raw) = fetch_mojang_catalog().await {
                if !raw.is_empty() {
                    let mapped: Vec<CatalogEntry> = raw
                        .into_iter()
                        .enumerate()
                        .map(|(idx, v)| {
                            let is_snapshot = v.version_type == "snapshot";
                            let java_major = if v.id.starts_with("26.") || v.id.starts_with("26w") {
                                25
                            } else {
                                21
                            };
                            let is_1214 = v.id == "1.21.4";
                            let status = if is_1214 {
                                SupportStatus::Blocked
                            } else if is_snapshot {
                                SupportStatus::Experimental
                            } else {
                                SupportStatus::PendingTest
                            };
                            let scopes = if is_1214 || is_snapshot {
                                vec![LaunchScope::Local]
                            } else {
                                vec![
                                    LaunchScope::Local,
                                    LaunchScope::OnlineIS7MC,
                                    LaunchScope::OnlineOther,
                                ]
                            };
                            let reason = if is_1214 {
                                Some("VIAVERSION_1_21_4_SECURITY".to_string())
                            } else if is_snapshot {
                                Some("MOJANG_SNAPSHOT".to_string())
                            } else {
                                Some("M0_PENDING_STAGING_QA".to_string())
                            };
                            CatalogEntry {
                                version: v.id,
                                engine: Engine::Classic,
                                platform: self.platform.clone(),
                                release_order: idx as u32,
                                java_major: Some(java_major),
                                engine_build: None,
                                resource_build: None,
                                target_protocol: None,
                                status,
                                scopes,
                                artifact_ids: vec![],
                                certification_id: None,
                                reason_code: reason,
                                is_snapshot,
                            }
                        })
                        .collect();
                    let mut st = self.state.lock().await;
                    st.live_classic_catalog = Some(mapped);
                    st.last_catalog_refresh = Some(std::time::Instant::now());
                }
            }
        }

        let st = self.state.lock().await;
        let mut out = Vec::new();
        if engine.is_none_or(|eng| eng == Engine::Native) {
            out.extend(
                st.manifest
                    .entries
                    .iter()
                    .filter(|e| e.engine == Engine::Native)
                    .cloned(),
            );
        }
        if wants_classic {
            let source = st
                .live_classic_catalog
                .as_deref()
                .unwrap_or(&st.manifest.entries);
            out.extend(
                source
                    .iter()
                    .filter(|e| {
                        e.engine == Engine::Classic && (include_snapshots || !e.is_snapshot)
                    })
                    .cloned(),
            );
        }
        out
    }

    pub async fn save_profile(
        &self,
        profile_id: Uuid,
        patch: ProfilePatch,
        expected_generation: u64,
    ) -> LauncherResult<SaveProfileResult> {
        let mut st = self.state.lock().await;
        if st.generation != expected_generation {
            return Err(LauncherError::new(
                ErrorCode::InstallConflict,
                "error.stale_generation",
                true,
            )
            .with_hint("reload"));
        }
        let idx = st
            .profiles
            .iter()
            .position(|p| p.profile_id == profile_id)
            .ok_or_else(|| {
                LauncherError::new(ErrorCode::Unknown, "error.profile_not_found", false)
            })?;
        let updated = apply_profile_patch(&st.profiles[idx], &patch)?;
        st.profiles[idx] = updated.clone();
        st.generation += 1;
        self.persist_state(&st)?;
        // Immediately sync 1:1 Rust PvP/FPS suite to Horizon instance config when changed.
        if (patch.pvp_preset.is_some() || patch.pvp_modules.is_some())
            && updated.engine == Engine::Native
        {
            let game_dir = self.layout.instance_game_dir(updated.game_dir_id);
            if game_dir.is_dir() {
                let preset = updated.pvp_preset.as_deref().unwrap_or("fps-boost");
                let _ = native_adapter::pvp_suite::apply_horizon_pvp_suite(
                    &game_dir,
                    preset,
                    updated.pvp_modules.as_deref(),
                );
            }
        }
        Ok(SaveProfileResult {
            profile: updated,
            generation: st.generation,
        })
    }

    pub async fn set_language(&self, lang: Language) -> LauncherResult<LauncherSettings> {
        let mut st = self.state.lock().await;
        st.settings.language = lang;
        st.generation += 1;
        self.persist_state(&st)?;
        Ok(st.settings.clone())
    }

    pub async fn create_offline_profile(&self, name: &str) -> LauncherResult<AccountSummary> {
        let summary = self.accounts.create_offline_profile(name).await?;
        let mut st = self.state.lock().await;
        st.settings.active_account_id = Some(summary.account_id);
        st.generation += 1;
        self.persist_state(&st)?;
        Ok(summary)
    }

    pub async fn select_account(&self, account_id: Uuid) -> LauncherResult<LauncherSnapshot> {
        let accounts = self.accounts.list_profiles().await;
        if !accounts.iter().any(|a| a.account_id == account_id) {
            return Err(LauncherError::new(
                ErrorCode::AuthRequired,
                "error.account_not_found",
                true,
            ));
        }
        {
            let mut st = self.state.lock().await;
            st.settings.active_account_id = Some(account_id);
            st.generation += 1;
            self.persist_state(&st)?;
        }
        Ok(self.get_snapshot().await)
    }

    pub async fn remove_account(&self, account_id: Uuid, confirm: bool) -> LauncherResult<()> {
        if !confirm {
            return Err(LauncherError::new(
                ErrorCode::Cancelled,
                "error.confirm_required",
                true,
            ));
        }
        self.accounts.remove_account(account_id).await?;
        let mut st = self.state.lock().await;
        if st.settings.active_account_id == Some(account_id) {
            st.settings.active_account_id = None;
            st.generation += 1;
            self.persist_state(&st)?;
        }
        Ok(())
    }

    pub async fn begin_microsoft_browser_login(&self) -> LauncherResult<MicrosoftBrowserAuthStart> {
        let op_id = Uuid::new_v4();
        self.accounts.begin_microsoft_browser_login(op_id).await
    }

    pub async fn begin_microsoft_login(&self) -> LauncherResult<DeviceCodeChallenge> {
        let op_id = Uuid::new_v4();
        self.accounts.begin_microsoft_device_code(op_id).await
    }

    pub async fn set_ms_client_id(
        &self,
        client_id: Option<String>,
    ) -> LauncherResult<LauncherSettings> {
        let cleaned = client_id
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        self.accounts.set_ms_client_id(cleaned.clone()).await?;
        let mut st = self.state.lock().await;
        st.settings.ms_client_id = cleaned;
        st.generation += 1;
        self.persist_state(&st)?;
        Ok(st.settings.clone())
    }

    pub async fn cancel_microsoft_login(&self, operation_id: Uuid) {
        self.accounts.cancel_microsoft_login(operation_id).await;
    }

    pub async fn poll_microsoft_login(
        &self,
        operation_id: Uuid,
    ) -> LauncherResult<MicrosoftPollResult> {
        let res = self
            .accounts
            .poll_microsoft_device_code(operation_id)
            .await?;
        if res.state == MicrosoftPollState::Complete {
            if let Some(ref acc) = res.account {
                let mut st = self.state.lock().await;
                st.settings.active_account_id = Some(acc.account_id);
                st.generation += 1;
                self.persist_state(&st)?;
            }
        }
        Ok(res)
    }

    pub async fn plan_play(
        &self,
        profile_id: Uuid,
        scope: LaunchScope,
    ) -> LauncherResult<PlayPlan> {
        let accounts = self.accounts.list_profiles().await;
        let st = self.state.lock().await;
        let profile = st
            .profiles
            .iter()
            .find(|p| p.profile_id == profile_id)
            .ok_or_else(|| {
                LauncherError::new(ErrorCode::Unknown, "error.profile_not_found", false)
            })?;

        let entry = resolve_catalog_entry(
            &st.manifest,
            profile.engine,
            &profile.target_version,
            &self.platform,
        )
        .or_else(|| {
            if profile.engine == Engine::Classic {
                st.live_classic_catalog
                    .as_ref()
                    .and_then(|list| list.iter().find(|e| e.version == profile.target_version))
            } else {
                None
            }
        })
        .ok_or_else(|| {
            LauncherError::new(
                ErrorCode::VersionUnsupported,
                "error.version_not_in_catalog",
                false,
            )
        })?;

        let mut blocked_reason = None;
        let mut warnings = Vec::new();
        let mut prerequisites = Vec::new();

        if entry.status == SupportStatus::Blocked {
            blocked_reason = Some(ErrorCode::SecurityBlocked);
            warnings.push("warn.security_blocked_1214".to_string());
        } else if entry.status == SupportStatus::PendingTest {
            warnings.push("warn.pending_qa_certification".to_string());
        }

        let active_account = st
            .settings
            .active_account_id
            .and_then(|id| accounts.iter().find(|a| a.account_id == id));

        let needs_account = active_account.is_none();
        if needs_account {
            prerequisites.push("prereq.select_or_login_account".to_string());
        } else if let Some(acc) = active_account {
            if acc.kind == AccountKind::Offline && scope == LaunchScope::OnlineIS7MC {
                blocked_reason = blocked_reason.or(Some(ErrorCode::OfflineScopeDenied));
                warnings.push("warn.offline_cannot_join_online_mode".to_string());
            }
        }

        let mut needs_resources = false;
        match profile.engine {
            Engine::Classic => {
                let req_java = entry.java_major.unwrap_or(21);
                if select_java_runtime(&st.runtimes, req_java).is_none() {
                    needs_resources = true;
                    prerequisites.push(format!("prereq.java_{req_java}"));
                }
                let game_dir = self.layout.instance_game_dir(profile.game_dir_id);
                let has_local = game_dir.join("version.json").exists()
                    || st.official_versions.contains(&profile.target_version);
                if !has_local {
                    needs_resources = true;
                    prerequisites.push("prereq.official_minecraft_files".to_string());
                }
            }
            Engine::Native => {
                let cap = native_adapter::probe_capabilities(
                    &self.layout.engines_dir(),
                    &self.layout.root.join("horizon-resources"),
                );
                if !cap.available {
                    needs_resources = true;
                    if let Some(code) = cap.reason_code {
                        prerequisites.push(format!("prereq.{code}"));
                    }
                }
            }
        }

        Ok(PlayPlan {
            plan_id: Uuid::new_v4(),
            profile_id: profile.profile_id,
            scope,
            engine: profile.engine,
            target_version: profile.target_version.clone(),
            flavor: if profile.engine == Engine::Native {
                ClassicFlavor::Vanilla
            } else {
                profile.flavor
            },
            account_id: st.settings.active_account_id,
            needs_account,
            needs_resources,
            estimated_download_bytes: 0,
            prerequisites,
            warnings,
            blocked_reason,
        })
    }

    /// Starts a real asynchronous prepare/download/launch pipeline with strict prerequisite checks.
    /// Never fakes launching or in-game success.
    pub async fn begin_play(
        self: &Arc<Self>,
        profile_id: Uuid,
        scope: LaunchScope,
    ) -> LauncherResult<OperationEvent> {
        let plan = self.plan_play(profile_id, scope).await?;

        let (op_id, gen, profile, active_account_id, existing_runtimes, cancel) = {
            let mut st = self.state.lock().await;
            if st.running_session_id.is_some()
                || st.active_op.as_ref().is_some_and(|o| !o.event.terminal)
            {
                return Err(LauncherError::new(
                    ErrorCode::InstallConflict,
                    "error.operation_in_progress",
                    true,
                ));
            }

            let op_id = Uuid::new_v4();
            let gen = st.generation;

            if let Some(reason) = plan.blocked_reason {
                let err =
                    LauncherError::new(reason, format!("error.{reason:?}").to_lowercase(), true)
                        .with_hint(if reason == ErrorCode::OfflineScopeDenied {
                            "sign_in_microsoft"
                        } else {
                            "change_version"
                        });
                let ev = OperationEvent {
                    schema: CONTRACT_SCHEMA_VERSION,
                    operation_id: op_id,
                    generation: gen,
                    sequence: 1,
                    kind: EventKind::Terminal,
                    state: OperationState::Failed,
                    phase: "resolve".to_string(),
                    bytes_received: 0,
                    bytes_verified: 0,
                    bytes_total: 0,
                    message_key: err.message_key.clone(),
                    terminal: true,
                    error: Some(err.clone()),
                };
                let _ = self.events_tx.send(ev);
                return Err(err);
            }

            if plan.needs_account {
                let err =
                    LauncherError::new(ErrorCode::AuthRequired, "error.account_required", true)
                        .with_hint("open_account");
                let ev = OperationEvent {
                    schema: CONTRACT_SCHEMA_VERSION,
                    operation_id: op_id,
                    generation: gen,
                    sequence: 1,
                    kind: EventKind::Terminal,
                    state: OperationState::NeedsAccount,
                    phase: "account".to_string(),
                    bytes_received: 0,
                    bytes_verified: 0,
                    bytes_total: 0,
                    message_key: err.message_key.clone(),
                    terminal: true,
                    error: Some(err.clone()),
                };
                let _ = self.events_tx.send(ev);
                return Err(err);
            }

            // If Native binary itself is missing, report honestly right away.
            if plan.engine == Engine::Native
                && native_adapter::find_horizon_client(&self.layout.engines_dir()).is_none()
            {
                let err = LauncherError::new(
                    ErrorCode::RuntimeUnsupported,
                    "error.native_binary_missing",
                    true,
                )
                .with_hint("switch_classic");
                let ev = OperationEvent {
                    schema: CONTRACT_SCHEMA_VERSION,
                    operation_id: op_id,
                    generation: gen,
                    sequence: 1,
                    kind: EventKind::Terminal,
                    state: OperationState::Failed,
                    phase: "prepare".to_string(),
                    bytes_received: 0,
                    bytes_verified: 0,
                    bytes_total: 0,
                    message_key: err.message_key.clone(),
                    terminal: true,
                    error: Some(err.clone()),
                };
                let _ = self.events_tx.send(ev);
                return Err(err);
            }

            let profile = st
                .profiles
                .iter()
                .find(|p| p.profile_id == profile_id)
                .cloned()
                .ok_or_else(|| {
                    LauncherError::new(ErrorCode::Unknown, "error.profile_not_found", false)
                })?;
            let active_account_id = st.settings.active_account_id.ok_or_else(|| {
                LauncherError::new(ErrorCode::AuthRequired, "error.account_required", true)
            })?;
            let cancel = CancellationToken::new();
            let initial_ev = OperationEvent {
                schema: CONTRACT_SCHEMA_VERSION,
                operation_id: op_id,
                generation: gen,
                sequence: 1,
                kind: EventKind::StateChanged,
                state: OperationState::Preparing,
                phase: "preparing".to_string(),
                bytes_received: 0,
                bytes_verified: 0,
                bytes_total: 100,
                message_key: "state.preparing".to_string(),
                terminal: false,
                error: None,
            };
            st.active_op = Some(ActiveOperation {
                event: initial_ev.clone(),
                cancel: cancel.clone(),
            });
            let _ = self.events_tx.send(initial_ev.clone());
            (
                op_id,
                gen,
                profile,
                active_account_id,
                st.runtimes.clone(),
                cancel,
            )
        };

        let this = Arc::clone(self);
        tokio::spawn(async move {
            let result = this
                .run_play_pipeline(
                    op_id,
                    gen,
                    profile,
                    active_account_id,
                    scope,
                    existing_runtimes,
                    cancel.clone(),
                )
                .await;
            if let Err(err) = result {
                let mut st = this.state.lock().await;
                let term_state = if err.code == ErrorCode::Cancelled {
                    OperationState::Cancelled
                } else {
                    OperationState::Failed
                };
                let ev = OperationEvent {
                    schema: CONTRACT_SCHEMA_VERSION,
                    operation_id: op_id,
                    generation: gen,
                    sequence: 99,
                    kind: EventKind::Terminal,
                    state: term_state,
                    phase: "error".to_string(),
                    bytes_received: 0,
                    bytes_verified: 0,
                    bytes_total: 0,
                    message_key: err.message_key.clone(),
                    terminal: true,
                    error: Some(err),
                };
                st.active_op = None;
                let _ = this.events_tx.send(ev);
            }
        });

        let ev = OperationEvent {
            schema: CONTRACT_SCHEMA_VERSION,
            operation_id: op_id,
            generation: gen,
            sequence: 1,
            kind: EventKind::StateChanged,
            state: OperationState::Preparing,
            phase: "preparing".to_string(),
            bytes_received: 0,
            bytes_verified: 0,
            bytes_total: 100,
            message_key: "state.preparing".to_string(),
            terminal: false,
            error: None,
        };
        Ok(ev)
    }

    /// Throttles high-frequency download callbacks so we avoid spawning thousands of tasks
    /// and flooding WebView IPC while always forwarding `0` and completion (`done >= total`).
    fn should_emit_progress(&self, done: u64, total: u64) -> bool {
        if done == 0 || done >= total {
            let now_ms = self.started_at.elapsed().as_millis() as u64;
            self.last_progress_ms
                .store(now_ms, std::sync::atomic::Ordering::Relaxed);
            return true;
        }
        let now_ms = self.started_at.elapsed().as_millis() as u64;
        let prev = self
            .last_progress_ms
            .load(std::sync::atomic::Ordering::Relaxed);
        if now_ms.saturating_sub(prev) < 80 {
            return false;
        }
        self.last_progress_ms
            .compare_exchange(
                prev,
                now_ms,
                std::sync::atomic::Ordering::Relaxed,
                std::sync::atomic::Ordering::Relaxed,
            )
            .is_ok()
    }

    async fn emit_progress(
        &self,
        op_id: Uuid,
        gen: u64,
        state: OperationState,
        phase: &str,
        done: u64,
        total: u64,
    ) {
        let mut st = self.state.lock().await;
        let seq = st
            .active_op
            .as_ref()
            .map(|o| o.event.sequence + 1)
            .unwrap_or(2);
        let ev = OperationEvent {
            schema: CONTRACT_SCHEMA_VERSION,
            operation_id: op_id,
            generation: gen,
            sequence: seq,
            kind: EventKind::Progress,
            state,
            phase: phase.to_string(),
            bytes_received: done,
            bytes_verified: done,
            bytes_total: total.max(1),
            message_key: format!("phase.{phase}"),
            terminal: false,
            error: None,
        };
        if let Some(ref mut op) = st.active_op {
            op.event = ev.clone();
        }
        let _ = self.events_tx.send(ev);
    }

    #[allow(clippy::too_many_arguments)]
    async fn run_play_pipeline(
        self: &Arc<Self>,
        op_id: Uuid,
        gen: u64,
        profile: LauncherProfile,
        account_id: Uuid,
        scope: LaunchScope,
        existing_runtimes: Vec<DiscoveredJava>,
        cancel: CancellationToken,
    ) -> LauncherResult<()> {
        let session = self.accounts.session_for(account_id, scope).await?;
        let game_dir = self.layout.ensure_instance_dirs(profile.game_dir_id)?;
        // Always ensure play.is7mc.net is present in Multiplayer servers.dat for both engines
        // without touching any user-added servers, icons, or hidden entries.
        let _ = content_store::servers_dat::ensure_default_server_entry(
            &game_dir,
            content_store::servers_dat::DEFAULT_IS7MC_SERVER_NAME,
            DEFAULT_SERVER_HOST,
        );
        // Non-destructive central-directory security audit of local & cached resource packs.
        let pack_report =
            content_store::resource_pack_guard::audit_instance_resource_packs(&game_dir);
        let unsafe_packs = pack_report.unsafe_entries();
        if !unsafe_packs.is_empty() {
            tracing::warn!(
                count = unsafe_packs.len(),
                "Detected unsafe or corrupt resource pack archive(s) in instance directory; refusing launch without deleting user files"
            );
            return Err(LauncherError::new(
                ErrorCode::ArchiveUnsafe,
                "error.unsafe_resource_pack",
                true,
            ));
        }
        let mc_root = self.layout.root.join("minecraft");
        let runtimes_dir = self.layout.runtimes_dir();
        let launched_engine = profile.engine;

        let (child, session_id) = match profile.engine {
            Engine::Classic => {
                // 1. Install / verify Mojang version + libraries + natives + assets + optional Fabric.
                let this_prog = Arc::clone(self);
                let fabric_channel = profile.fabric_channel.as_deref().unwrap_or("stable");
                let installed = install_mojang_version(
                    &mc_root,
                    &profile.target_version,
                    profile.flavor,
                    fabric_channel,
                    false,
                    &cancel,
                    move |phase, cur, total| {
                        if !this_prog.should_emit_progress(cur, total) {
                            return;
                        }
                        let t = Arc::clone(&this_prog);
                        let p = phase.to_string();
                        tokio::spawn(async move {
                            t.emit_progress(
                                op_id,
                                gen,
                                OperationState::Downloading,
                                &p,
                                cur,
                                total,
                            )
                            .await;
                        });
                    },
                )
                .await?;

                // 1b + 2. Sync curated Modrinth optimization mods (when Fabric tối ưu) and ensure
                // exact required Java runtime concurrently to cut first-run download time.
                let req_java = installed.meta.java_version.major_version;
                let this_mods = Arc::clone(self);
                let this_java = Arc::clone(self);
                let flavor = profile.flavor;
                let pvp_preset = profile
                    .pvp_preset
                    .as_deref()
                    .unwrap_or("fps-boost")
                    .to_string();
                let pvp_modules_owned = profile.pvp_modules.clone();
                let target_version_owned = profile.target_version.clone();
                let mc_root_mods = mc_root.clone();
                let game_dir_mods = game_dir.clone();
                let cancel_mods = cancel.clone();
                let mods_fut = async move {
                    if flavor == ClassicFlavor::OptimizedFabric {
                        sync_fabric_mods_for_preset(
                            &mc_root_mods,
                            &game_dir_mods,
                            &target_version_owned,
                            &pvp_preset,
                            pvp_modules_owned.as_deref(),
                            &cancel_mods,
                            move |cur, total| {
                                if !this_mods.should_emit_progress(cur, total) {
                                    return;
                                }
                                let t = Arc::clone(&this_mods);
                                tokio::spawn(async move {
                                    t.emit_progress(
                                        op_id,
                                        gen,
                                        OperationState::Downloading,
                                        "downloading_mods",
                                        cur,
                                        total,
                                    )
                                    .await;
                                });
                            },
                        )
                        .await
                        .map(Some)
                    } else {
                        Ok(None)
                    }
                };
                let runtimes_dir_j = runtimes_dir.clone();
                let existing_j = existing_runtimes.clone();
                let cancel_j = cancel.clone();
                let java_fut = async move {
                    ensure_java_runtime(
                        req_java,
                        &runtimes_dir_j,
                        &existing_j,
                        &cancel_j,
                        move |cur, total, _msg| {
                            if !this_java.should_emit_progress(cur, total) {
                                return;
                            }
                            let t = Arc::clone(&this_java);
                            tokio::spawn(async move {
                                t.emit_progress(
                                    op_id,
                                    gen,
                                    OperationState::Downloading,
                                    "downloading_java",
                                    cur,
                                    total,
                                )
                                .await;
                            });
                        },
                    )
                    .await
                };
                let mods_handle = tokio::spawn(mods_fut);
                let java_handle = tokio::spawn(java_fut);
                let _mods_synced = mods_handle.await.map_err(|_| {
                    LauncherError::new(ErrorCode::Unknown, "error.launch_failed", true)
                })??;
                let java = java_handle.await.map_err(|_| {
                    LauncherError::new(ErrorCode::Unknown, "error.launch_failed", true)
                })??;

                // Refresh detected runtimes list in state.
                {
                    let mut st = self.state.lock().await;
                    if !st.runtimes.iter().any(|r| r.executable == java.executable) {
                        st.runtimes.push(java.clone());
                    }
                }

                // 3. Seed default options.txt only when absent, then sync the PvP QoL options.
                ensure_default_options_txt(
                    &game_dir,
                    profile.render_distance,
                    profile.max_fps,
                    profile.graphics_preset,
                );
                if profile.flavor == ClassicFlavor::OptimizedFabric {
                    let pvp_preset_ref = profile.pvp_preset.as_deref().unwrap_or("fps-boost");
                    let active_mods = profile
                        .pvp_modules
                        .clone()
                        .unwrap_or_else(|| default_modules_for_preset(pvp_preset_ref));
                    let toggle_sprint = active_mods.iter().any(|m| m == "toggle-sprint");
                    let reduced_hurt_cam = active_mods.iter().any(|m| m == "hurt-cam");
                    apply_classic_pvp_options(&game_dir, toggle_sprint, reduced_hurt_cam);
                }

                self.emit_progress(op_id, gen, OperationState::Launching, "launching", 1, 1)
                    .await;

                let sep = if cfg!(windows) { ";" } else { ":" };
                let classpath = installed
                    .classpath
                    .iter()
                    .map(|p| p.to_string_lossy().to_string())
                    .collect::<Vec<_>>()
                    .join(sep);
                let server_host = if scope == LaunchScope::OnlineIS7MC {
                    Some(DEFAULT_SERVER_HOST)
                } else {
                    None
                };
                let token = session.access_token_for_game_launch().unwrap_or("0");
                let spec = build_classic_launch_spec(
                    java.executable.clone(),
                    &installed.meta,
                    game_dir,
                    installed.assets_dir,
                    Some(&installed.natives_dir),
                    Some(&installed.main_class),
                    &classpath,
                    &session.player_name,
                    session.protocol_uuid,
                    token,
                    profile.ram_mib.unwrap_or(4096),
                    profile.jvm_preset.as_deref().unwrap_or("balanced"),
                    profile.flavor,
                    server_host,
                    server_host.map(|_| DEFAULT_SERVER_PORT),
                )?;

                let program = preferred_windowless_java(&spec.program);
                let (stdout_io, stderr_io) =
                    open_process_log_stdio(&spec.working_dir, "is7-classic.log");
                let mut cmd = tokio::process::Command::new(&program);
                cmd.args(&spec.args)
                    .current_dir(&spec.working_dir)
                    .stdin(std::process::Stdio::null())
                    .stdout(stdout_io)
                    .stderr(stderr_io)
                    .kill_on_drop(false);
                #[cfg(windows)]
                {
                    cmd.creation_flags(CREATE_NO_WINDOW);
                }
                let child = cmd.spawn().map_err(|_| {
                    LauncherError::new(ErrorCode::LaunchFailed, "error.launch_failed", true)
                })?;
                (child, Uuid::new_v4())
            }
            Engine::Native => {
                let resources_dir = self.layout.root.join("horizon-resources");
                let res_out_dir = resources_dir.join(HORIZON_RESOURCE_BUILD);

                let maybe_prep_exe =
                    native_adapter::find_horizon_prepare(&self.layout.engines_dir());
                let maybe_horizon_root = native_adapter::find_horizon_checkout_root();
                let resources_valid = match (&maybe_prep_exe, &maybe_horizon_root) {
                    (Some(prep), Some(root)) if res_out_dir.is_dir() => {
                        native_adapter::verify_prepared_resources_cli(prep, root, &res_out_dir)
                    }
                    _ => native_adapter::is_prepared_resources_ready(&resources_dir),
                };

                if !resources_valid {
                    let prep_exe = maybe_prep_exe.ok_or_else(|| {
                        LauncherError::new(
                            ErrorCode::RuntimeUnsupported,
                            "error.native_preparer_missing",
                            true,
                        )
                        .with_hint("switch_classic")
                    })?;
                    let horizon_root = maybe_horizon_root.ok_or_else(|| {
                        LauncherError::new(
                            ErrorCode::RuntimeUnsupported,
                            "error.native_root_missing",
                            true,
                        )
                        .with_hint("switch_classic")
                    })?;

                    // 1 + 2. Ensure Java 25 and download Mojang 26.4.1 concurrently into D:\.
                    let this_j25 = Arc::clone(self);
                    let this_dl = Arc::clone(self);
                    let j25_fut = ensure_java_runtime(
                        25,
                        &runtimes_dir,
                        &existing_runtimes,
                        &cancel,
                        move |cur, total, _| {
                            if !this_j25.should_emit_progress(cur, total) {
                                return;
                            }
                            let t = Arc::clone(&this_j25);
                            tokio::spawn(async move {
                                t.emit_progress(
                                    op_id,
                                    gen,
                                    OperationState::Downloading,
                                    "downloading_java",
                                    cur,
                                    total,
                                )
                                .await;
                            });
                        },
                    );
                    let dl_fut = install_mojang_version(
                        &mc_root,
                        HORIZON_RESOURCE_BUILD,
                        ClassicFlavor::Vanilla,
                        "stable",
                        true,
                        &cancel,
                        move |phase, cur, total| {
                            if !this_dl.should_emit_progress(cur, total) {
                                return;
                            }
                            let t = Arc::clone(&this_dl);
                            let p = phase.to_string();
                            tokio::spawn(async move {
                                t.emit_progress(
                                    op_id,
                                    gen,
                                    OperationState::Downloading,
                                    &p,
                                    cur,
                                    total,
                                )
                                .await;
                            });
                        },
                    );
                    let (jdk25, installed) = tokio::try_join!(j25_fut, dl_fut)?;
                    let java_home = jdk25
                        .executable
                        .parent()
                        .and_then(std::path::Path::parent)
                        .unwrap_or_else(|| std::path::Path::new("."))
                        .to_path_buf();

                    let server_jar = installed.server_jar_path.ok_or_else(|| {
                        LauncherError::new(
                            ErrorCode::RuntimeUnsupported,
                            "error.native_server_jar_missing",
                            true,
                        )
                    })?;

                    // 3. Run `horizon-prepare --prepare ... --complete --progress json`.
                    self.emit_progress(
                        op_id,
                        gen,
                        OperationState::Preparing,
                        "preparing_horizon",
                        0,
                        100,
                    )
                    .await;
                    let prep_args = native_adapter::build_horizon_prepare_args(
                        &horizon_root,
                        &installed.version_json_path,
                        &installed.client_jar_path,
                        &server_jar,
                        &installed.libraries_dir,
                        &installed.assets_dir,
                        &java_home,
                        &res_out_dir,
                    );
                    let mut prep_cmd = tokio::process::Command::new(&prep_exe);
                    prep_cmd
                        .args(&prep_args)
                        .stdin(std::process::Stdio::null())
                        .stdout(std::process::Stdio::piped())
                        .stderr(std::process::Stdio::null());
                    #[cfg(windows)]
                    {
                        prep_cmd.creation_flags(CREATE_NO_WINDOW);
                    }
                    let mut prep_child = prep_cmd.spawn().map_err(|_| {
                        LauncherError::new(ErrorCode::LaunchFailed, "error.launch_failed", true)
                    })?;
                    if let Some(stdout) = prep_child.stdout.take() {
                        use tokio::io::{AsyncBufReadExt, BufReader};
                        let mut lines = BufReader::new(stdout).lines();
                        while let Ok(Some(line)) = lines.next_line().await {
                            if cancel.is_cancelled() {
                                let _ = prep_child.kill().await;
                                return Err(LauncherError::new(
                                    ErrorCode::Cancelled,
                                    "state.cancelled",
                                    true,
                                ));
                            }
                            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&line) {
                                if let Some(frac) = v.get("fraction").and_then(|f| f.as_f64()) {
                                    let pct = (frac.clamp(0.0, 1.0) * 100.0).round() as u64;
                                    self.emit_progress(
                                        op_id,
                                        gen,
                                        OperationState::Preparing,
                                        "preparing_horizon",
                                        pct,
                                        100,
                                    )
                                    .await;
                                }
                            }
                        }
                    }
                    let prep_status = prep_child.wait().await.map_err(|_| {
                        LauncherError::new(
                            ErrorCode::LaunchFailed,
                            "error.native_prepare_failed",
                            true,
                        )
                    })?;
                    if !prep_status.success() {
                        return Err(LauncherError::new(
                            ErrorCode::RuntimeUnsupported,
                            "error.native_prepare_failed",
                            true,
                        )
                        .with_hint("switch_classic"));
                    }
                }

                // Seed default options.txt (only when absent), then apply 1:1 Rust PvP/FPS suite.
                ensure_default_options_txt(
                    &game_dir,
                    profile.render_distance,
                    profile.max_fps,
                    profile.graphics_preset,
                );
                let _ = native_adapter::pvp_suite::apply_horizon_pvp_suite(
                    &game_dir,
                    profile.pvp_preset.as_deref().unwrap_or("fps-boost"),
                    profile.pvp_modules.as_deref(),
                );

                self.emit_progress(op_id, gen, OperationState::Launching, "launching", 1, 1)
                    .await;

                let server_host = if scope == LaunchScope::OnlineIS7MC {
                    Some(DEFAULT_SERVER_HOST)
                } else {
                    None
                };
                let session_json = session.to_horizon_session_json();
                let offline_name = if session_json.is_none() {
                    Some(session.player_name.as_str())
                } else {
                    None
                };
                let window_icon = find_minecraft_window_icon(&self.layout.root.join("minecraft"));
                let effective_gpu_backend = match profile.gpu_backend.as_deref() {
                    None | Some("auto") if cfg!(windows) => {
                        let hw = hardware_tuner::cached_hardware_profile().await;
                        if native_adapter::should_prefer_dx12_for_windows_gpu(&hw.gpu_name) {
                            tracing::info!(
                                gpu = %hw.gpu_name,
                                "Auto-routing Windows Intel iGPU to DirectX 12 to avoid Vulkan TDR device-lost crashes"
                            );
                            Some("dx12")
                        } else {
                            profile.gpu_backend.as_deref()
                        }
                    }
                    other => other,
                };
                let spec = native_adapter::build_native_launch_spec(
                    &self.layout.engines_dir(),
                    &resources_dir,
                    game_dir,
                    &profile.target_version,
                    server_host,
                    server_host.map(|_| DEFAULT_SERVER_PORT),
                    session_json,
                    offline_name,
                    window_icon.as_deref(),
                    effective_gpu_backend,
                )?;

                let (stdout_io, stderr_io) =
                    open_process_log_stdio(&spec.working_dir, "is7-native.log");
                let mut cmd = tokio::process::Command::new(&spec.program);
                cmd.args(&spec.args)
                    .current_dir(&spec.working_dir)
                    .stdin(if spec.stdin_session_json.is_some() {
                        std::process::Stdio::piped()
                    } else {
                        std::process::Stdio::null()
                    })
                    .stdout(stdout_io)
                    .stderr(stderr_io)
                    .kill_on_drop(false);
                #[cfg(windows)]
                {
                    cmd.creation_flags(CREATE_NO_WINDOW);
                }
                for (k, v) in &spec.env_set {
                    cmd.env(k, v);
                }
                for k in &spec.env_remove {
                    cmd.env_remove(k);
                }
                let mut child = cmd.spawn().map_err(|_| {
                    LauncherError::new(ErrorCode::LaunchFailed, "error.launch_failed", true)
                })?;

                // Pipe Horizon Launch API 0.1.1 session JSON over stdin and close immediately.
                if let Some(json) = spec.stdin_session_json {
                    if let Some(mut stdin) = child.stdin.take() {
                        use tokio::io::AsyncWriteExt;
                        let _ = stdin.write_all(json.as_bytes()).await;
                        let _ = stdin.shutdown().await;
                    }
                }
                (child, Uuid::new_v4())
            }
        };

        // Mark Playing and spawn event-driven exit watcher (0% polling CPU, reaps child cleanly).
        let mut child = child;
        let pid = child.id();
        let (stop_tx, stop_rx) = tokio::sync::oneshot::channel::<()>();
        {
            let mut st = self.state.lock().await;
            st.running_session_id = Some(session_id);
            st.running_stop_tx = Some(stop_tx);
            let playing_ev = OperationEvent {
                schema: CONTRACT_SCHEMA_VERSION,
                operation_id: op_id,
                generation: gen,
                sequence: 50,
                kind: EventKind::StateChanged,
                state: OperationState::Playing,
                phase: "playing".to_string(),
                bytes_received: 1,
                bytes_verified: 1,
                bytes_total: 1,
                message_key: "state.playing".to_string(),
                terminal: false,
                error: None,
            };
            st.active_op = Some(ActiveOperation {
                event: playing_ev.clone(),
                cancel,
            });
            let _ = self.events_tx.send(playing_ev);
        }

        let watcher = Arc::clone(self);
        tokio::spawn(async move {
            let outcome = tokio::select! {
                res = child.wait() => match res {
                    Ok(status) => Some((status.success(), status.code())),
                    Err(_) => Some((false, None)),
                },
                _ = stop_rx => {
                    let _ = child.kill().await;
                    let _ = child.wait().await;
                    None
                }
            };
            {
                let mut st = watcher.state.lock().await;
                if st.running_session_id == Some(session_id) {
                    st.running_stop_tx = None;
                    st.running_session_id = None;
                    st.active_op = None;
                }
            }
            if let Some((ok, exit_code)) = outcome {
                let _ = pid;
                let (msg_key, err_code) = if ok {
                    ("state.completed", ErrorCode::Unknown)
                } else if launched_engine == Engine::Native {
                    native_adapter::map_horizon_exit_code(exit_code)
                } else {
                    ("error.engine_crash", ErrorCode::EngineCrash)
                };
                let ev = OperationEvent {
                    schema: CONTRACT_SCHEMA_VERSION,
                    operation_id: op_id,
                    generation: gen,
                    sequence: 100,
                    kind: EventKind::Terminal,
                    state: if ok {
                        OperationState::Completed
                    } else {
                        OperationState::Failed
                    },
                    phase: "exited".to_string(),
                    bytes_received: 0,
                    bytes_verified: 0,
                    bytes_total: 0,
                    message_key: msg_key.to_string(),
                    terminal: true,
                    error: if ok {
                        None
                    } else {
                        Some(LauncherError::new(err_code, msg_key, true))
                    },
                };
                let _ = watcher.events_tx.send(ev);
            }
        });

        Ok(())
    }

    pub async fn cancel_operation(&self, operation_id: Uuid) -> LauncherResult<OperationEvent> {
        let mut st = self.state.lock().await;
        let Some(ref mut op) = st.active_op else {
            return Err(LauncherError::new(
                ErrorCode::Cancelled,
                "error.no_active_operation",
                true,
            ));
        };
        if op.event.operation_id != operation_id {
            return Err(LauncherError::new(
                ErrorCode::InstallConflict,
                "error.operation_id_mismatch",
                true,
            ));
        }
        op.cancel.cancel();
        op.event.sequence += 1;
        op.event.kind = EventKind::Terminal;
        op.event.state = OperationState::Cancelled;
        op.event.terminal = true;
        op.event.message_key = "state.cancelled".to_string();
        let ev = op.event.clone();
        st.active_op = None;
        let _ = self.events_tx.send(ev.clone());
        Ok(ev)
    }

    pub async fn stop_game(&self, _session_id: Uuid, confirm: bool) -> LauncherResult<()> {
        if !confirm {
            return Err(LauncherError::new(
                ErrorCode::Cancelled,
                "error.confirm_required",
                true,
            ));
        }
        let stop_tx = {
            let mut st = self.state.lock().await;
            st.running_session_id = None;
            st.active_op = None;
            st.running_stop_tx.take()
        };
        if let Some(tx) = stop_tx {
            let _ = tx.send(());
        }
        Ok(())
    }

    pub async fn repair_instance(&self, profile_id: Uuid) -> LauncherResult<OperationEvent> {
        let _lock = InstanceLock::try_acquire(&self.layout.locks_dir(), &profile_id.to_string())?;
        let recovered = recover_incomplete_transactions(&self.layout)?;
        let st = self.state.lock().await;
        let profile = st
            .profiles
            .iter()
            .find(|p| p.profile_id == profile_id)
            .ok_or_else(|| {
                LauncherError::new(ErrorCode::Unknown, "error.profile_not_found", false)
            })?;
        let _ = self.layout.ensure_instance_dirs(profile.game_dir_id)?;
        let ev = OperationEvent {
            schema: CONTRACT_SCHEMA_VERSION,
            operation_id: Uuid::new_v4(),
            generation: st.generation,
            sequence: 1,
            kind: EventKind::Terminal,
            state: OperationState::Completed,
            phase: format!("repair_recovered_{recovered}"),
            bytes_received: 0,
            bytes_verified: 0,
            bytes_total: 0,
            message_key: "install.repair_complete".to_string(),
            terminal: true,
            error: None,
        };
        let _ = self.events_tx.send(ev.clone());
        Ok(ev)
    }

    pub async fn cache_preview(&self) -> CachePreview {
        let mut st = self.state.lock().await;
        let pinned: HashSet<String> = st
            .manifest
            .artifacts
            .iter()
            .map(|a| a.sha256.clone())
            .collect();
        let preview = preview_cache_gc(&self.layout, &pinned);
        st.last_preview = Some(preview.clone());
        preview
    }

    pub async fn cache_cleanup(
        &self,
        preview_id: Uuid,
        confirm: bool,
    ) -> LauncherResult<CacheCleanupResult> {
        if !confirm {
            return Err(LauncherError::new(
                ErrorCode::Cancelled,
                "error.confirm_required",
                true,
            ));
        }
        let mut st = self.state.lock().await;
        let valid = st
            .last_preview
            .as_ref()
            .is_some_and(|p| p.preview_id == preview_id);
        if !valid {
            return Err(LauncherError::new(
                ErrorCode::InstallConflict,
                "error.preview_expired",
                true,
            ));
        }
        let pinned: HashSet<String> = st
            .manifest
            .artifacts
            .iter()
            .map(|a| a.sha256.clone())
            .collect();
        st.last_preview = None;
        run_cache_gc(&self.layout, &pinned)
    }

    pub async fn export_diagnostics(
        &self,
        consent: bool,
    ) -> LauncherResult<DiagnosticsExportResult> {
        let accounts = self.accounts.list_profiles().await;
        let known_names: Vec<String> = accounts.into_iter().map(|a| a.display_name).collect();
        export_diagnostics_zip(
            consent,
            &self.layout.exports_dir(),
            &self.layout.logs_dir(),
            LAUNCHER_VERSION,
            &known_names,
        )
    }

    pub async fn check_update(&self) -> UpdateOffer {
        let channel = {
            let st = self.state.lock().await;
            st.settings.update_channel.clone()
        };
        let has_rollback = self
            .layout
            .backups_dir()
            .join("previous-release.json")
            .exists();
        updater::check_github_release(LAUNCHER_VERSION, &channel, has_rollback).await
    }

    pub async fn apply_launcher_update(&self, offer: UpdateOffer) -> LauncherResult<()> {
        updater::apply_github_update(&self.layout, &offer).await
    }

    /// Refuses revoked artifacts and unverified updates (`SEC-10`).
    pub async fn verify_update_not_revoked(&self, artifact_id: &str) -> LauncherResult<()> {
        let st = self.state.lock().await;
        if is_artifact_revoked(&st.manifest, artifact_id) {
            return Err(LauncherError::new(
                ErrorCode::ArtifactRevoked,
                "error.artifact_revoked",
                false,
            ));
        }
        Ok(())
    }

    pub async fn get_server_status(&self, force: bool) -> ServerStatusSnapshot {
        let should_probe = {
            let st = self.state.lock().await;
            force
                || st
                    .last_status_probe
                    .is_none_or(|t| t.elapsed() >= std::time::Duration::from_secs(15))
        };
        if !should_probe {
            return self.state.lock().await.server_status.clone();
        }
        let snap = status_probe::ping_server_status(
            "is7mc-main",
            DEFAULT_SERVER_HOST,
            DEFAULT_SERVER_PORT,
        )
        .await;
        let mut st = self.state.lock().await;
        st.server_status = snap.clone();
        st.last_status_probe = Some(std::time::Instant::now());
        snap
    }

    pub async fn recommend_ai_settings(&self, profile_id: Option<Uuid>) -> AiTuneRecommendation {
        let (cached, engine) = {
            let st = self.state.lock().await;
            let pid = profile_id.unwrap_or(st.settings.active_profile_id);
            let eng = st
                .profiles
                .iter()
                .find(|p| p.profile_id == pid)
                .map(|p| p.engine)
                .unwrap_or(Engine::Classic);
            (st.cached_hardware.clone(), eng)
        };
        let hw = match cached {
            Some(h) => h,
            None => {
                let detected = hardware_tuner::detect_hardware_profile().await;
                let mut st = self.state.lock().await;
                st.cached_hardware = Some(detected.clone());
                detected
            }
        };
        hardware_tuner::compute_generous_recommendation(&hw, engine)
    }

    pub async fn get_news_feed(&self) -> NewsFeed {
        news_feed::fetch_news_feed(Some(&self.layout.manifests_dir())).await
    }

    /// Resolves and ensures the active (or specified) instance game directory inside `layout.root`.
    /// Never accepts an arbitrary filesystem path from the UI.
    pub async fn resolve_instance_game_dir(
        &self,
        profile_id: Option<Uuid>,
    ) -> LauncherResult<PathBuf> {
        let game_dir_id = {
            let st = self.state.lock().await;
            let pid = profile_id.unwrap_or(st.settings.active_profile_id);
            st.profiles
                .iter()
                .find(|p| p.profile_id == pid)
                .or_else(|| st.profiles.first())
                .map(|p| p.game_dir_id)
                .ok_or_else(|| {
                    LauncherError::new(ErrorCode::Unknown, "error.profile_not_found", false)
                })?
        };
        self.layout.ensure_instance_dirs(game_dir_id)
    }

    pub fn data_root(&self) -> PathBuf {
        self.layout.root.clone()
    }
}

fn find_minecraft_window_icon(minecraft_dir: &Path) -> Option<PathBuf> {
    let indexes_dir = minecraft_dir.join("assets").join("indexes");
    let mut index_files: Vec<PathBuf> = std::fs::read_dir(&indexes_dir)
        .ok()?
        .filter_map(|e| e.ok().map(|entry| entry.path()))
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("json"))
        .collect();
    // Prefer newest index name (e.g., 36.json before 29.json).
    index_files.sort_by(|a, b| b.file_name().cmp(&a.file_name()));

    const CANDIDATES: [&str; 4] = [
        "icons/icon_128x128.png",
        "icons/icon_48x48.png",
        "icons/icon_32x32.png",
        "icons/icon_256x256.png",
    ];
    let objects_dir = minecraft_dir.join("assets").join("objects");
    for idx_path in index_files {
        let Ok(raw) = std::fs::read_to_string(&idx_path) else {
            continue;
        };
        let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) else {
            continue;
        };
        let Some(objs) = val.get("objects").and_then(|v| v.as_object()) else {
            continue;
        };
        for key in CANDIDATES {
            let Some(hash) = objs
                .get(key)
                .and_then(|v| v.get("hash"))
                .and_then(|h| h.as_str())
            else {
                continue;
            };
            if hash.len() < 2 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
                continue;
            }
            let obj_path = objects_dir.join(&hash[..2]).join(hash);
            if obj_path.is_file() {
                return Some(obj_path);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use account_core::InMemorySecretStore;

    #[tokio::test]
    async fn full_orchestrator_flow_and_honest_gates() {
        let dir = tempfile::tempdir().unwrap();
        let layout = DataLayout::new(dir.path()).unwrap();
        let secrets = Arc::new(InMemorySecretStore::default());
        let orch = LauncherOrchestrator::open_with(layout, secrets, None).unwrap();

        let snap = orch.get_snapshot().await;
        assert_eq!(snap.profiles.len(), 1);
        let pid = snap.profiles[0].profile_id;

        // Play without account -> NeedsAccount / AuthRequired (never fakes launch).
        let err = orch.begin_play(pid, LaunchScope::Local).await.unwrap_err();
        assert_eq!(err.code, ErrorCode::AuthRequired);

        // Create offline account -> still cannot join OnlineIS7MC.
        let offline = orch.create_offline_profile("Tester01").await.unwrap();
        assert_eq!(offline.display_name, "Tester01");
        let err_online = orch
            .begin_play(pid, LaunchScope::OnlineIS7MC)
            .await
            .unwrap_err();
        assert_eq!(err_online.code, ErrorCode::OfflineScopeDenied);

        // Switch to 1.21.4 -> SECURITY_BLOCKED on OnlineIS7MC.
        let snap2 = orch.get_snapshot().await;
        let saved = orch
            .save_profile(
                pid,
                ProfilePatch {
                    target_version: Some("1.21.4".to_string()),
                    ..Default::default()
                },
                snap2.generation,
            )
            .await
            .unwrap();
        let plan_1214 = orch.plan_play(pid, LaunchScope::OnlineIS7MC).await.unwrap();
        assert_eq!(plan_1214.blocked_reason, Some(ErrorCode::SecurityBlocked));

        // Stale generation write fails closed.
        let stale = orch
            .save_profile(pid, ProfilePatch::default(), saved.generation - 1)
            .await
            .unwrap_err();
        assert_eq!(stale.code, ErrorCode::InstallConflict);

        // Cache preview + cleanup preserves saves.
        let preview = orch.cache_preview().await;
        let cleaned = orch.cache_cleanup(preview.preview_id, true).await.unwrap();
        assert!(cleaned.saves_untouched);

        // Repair completes cleanly.
        let rep = orch.repair_instance(pid).await.unwrap();
        assert_eq!(rep.state, OperationState::Completed);

        // Export diagnostics requires consent.
        assert!(orch.export_diagnostics(false).await.is_err());
        assert!(orch.export_diagnostics(true).await.is_ok());

        // Resolve instance game dir creates folders strictly under layout.root.
        let resolved = orch.resolve_instance_game_dir(None).await.unwrap();
        assert!(resolved.starts_with(dir.path()));
        assert!(resolved.is_dir());
    }

    #[test]
    fn all_windows_command_spawns_suppress_console_window() {
        fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
            if let Ok(entries) = std::fs::read_dir(dir) {
                for entry in entries.flatten() {
                    let p = entry.path();
                    if p.is_dir() {
                        collect_rs_files(&p, out);
                    } else if p.extension().and_then(|e| e.to_str()) == Some("rs") {
                        out.push(p);
                    }
                }
            }
        }

        let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let mut files = Vec::new();
        collect_rs_files(&repo_root.join("crates"), &mut files);
        collect_rs_files(&repo_root.join("apps/desktop/src-tauri/src"), &mut files);

        let mut violations = Vec::new();
        for file in files {
            let Ok(text) = std::fs::read_to_string(&file) else {
                continue;
            };
            let prod = text.split("#[cfg(test)]").next().unwrap_or(&text);
            let lines: Vec<&str> = prod.lines().collect();
            for (idx, line) in lines.iter().enumerate() {
                if line.contains("Command::new(") {
                    let prev_start = idx.saturating_sub(12);
                    let prev_window = lines[prev_start..idx].join("\n");
                    if prev_window.contains("#[cfg(target_os = \"linux\")]")
                        || prev_window.contains("#[cfg(unix)]")
                    {
                        continue;
                    }
                    let end = (idx + 25).min(lines.len());
                    let window = lines[idx..end].join("\n");
                    let suppresses = window.contains("creation_flags(")
                        && (window.contains("CREATE_NO_WINDOW") || window.contains("0x0800_0000"));
                    if !suppresses {
                        violations.push(format!("{}:{}", file.display(), idx + 1));
                    }
                }
            }
        }

        assert!(
            violations.is_empty(),
            "Found Command::new spawns without CREATE_NO_WINDOW: {violations:?}"
        );
    }

    #[test]
    fn resolves_local_minecraft_window_icon_from_asset_index() {
        let tmp = std::env::temp_dir().join(format!("is7mc-mc-icon-test-{}", std::process::id()));
        let indexes = tmp.join("assets/indexes");
        let objects = tmp.join("assets/objects/ab");
        std::fs::create_dir_all(&indexes).unwrap();
        std::fs::create_dir_all(&objects).unwrap();

        let hash = "abcdef0123456789";
        let icon_path = objects.join(hash);
        std::fs::write(&icon_path, b"\x89PNG\r\n\x1a\n").unwrap();
        std::fs::write(
            indexes.join("36.json"),
            format!(r#"{{"objects":{{"icons/icon_128x128.png":{{"hash":"{hash}","size":8}}}}}}"#),
        )
        .unwrap();

        let resolved = find_minecraft_window_icon(&tmp);
        assert_eq!(resolved.as_deref(), Some(icon_path.as_path()));

        let _ = std::fs::remove_dir_all(&tmp);
    }
}

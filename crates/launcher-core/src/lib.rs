//! LauncherOrchestrator — authoritative state machine implementing all commands in `docs/CONTRACTS.md`.

pub mod hardware_tuner;
pub mod news_feed;
pub mod status_probe;

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;

use account_core::{default_secret_store, AccountBroker, SecretStore};
use chrono::Utc;
use classic_adapter::{
    build_classic_launch_spec, discover_java_runtimes, discover_official_minecraft_dir,
    list_official_installed_versions, resolve_libraries, select_java_runtime, DiscoveredJava,
    MojangVersionMeta,
};
use content_store::{
    preview_cache_gc, read_and_check_schema, recover_incomplete_transactions, run_cache_gc,
    write_json_atomic, DataLayout, InstanceLock,
};
use diagnostics::export_diagnostics_zip;
use launcher_contracts::{
    apply_profile_patch, AccountKind, AccountSummary, AiTuneRecommendation, CacheCleanupResult,
    CachePreview, CatalogEntry, ClassicFlavor, DeviceCodeChallenge, DiagnosticsExportResult,
    Engine, EngineCapability, ErrorCode, EventKind, HardwareProfile, Language, LaunchScope,
    LauncherError, LauncherProfile, LauncherResult, LauncherSettings, LauncherSnapshot,
    ManifestPayload, NewsFeed, OperationEvent, OperationState, PlatformInfo, PlayPlan,
    ProfilePatch, SaveProfileResult, ServerOnlineState, ServerStatusSnapshot, SupportStatus,
    UpdateOffer, CONTRACT_SCHEMA_VERSION, DEFAULT_SERVER_HOST, DEFAULT_SERVER_PORT,
};
use manifest_core::{bundled_fallback_manifest, is_artifact_revoked, resolve_catalog_entry};
use serde::{Deserialize, Serialize};
use tokio::sync::{broadcast, Mutex};
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

pub const LAUNCHER_VERSION: &str = env!("CARGO_PKG_VERSION");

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
    running_child: Option<tokio::process::Child>,
    official_mc_dir: Option<PathBuf>,
    official_versions: Vec<String>,
    cached_hardware: Option<HardwareProfile>,
}

pub struct LauncherOrchestrator {
    layout: DataLayout,
    accounts: AccountBroker,
    state: Mutex<InnerState>,
    events_tx: broadcast::Sender<OperationEvent>,
    platform: PlatformInfo,
}

impl LauncherOrchestrator {
    pub fn open_default() -> LauncherResult<Arc<Self>> {
        let layout = DataLayout::from_env_or_default()?;
        let ms_client_id = std::env::var("IS7MC_MS_CLIENT_ID").ok();
        Self::open_with(layout, default_secret_store(), ms_client_id)
    }

    pub fn open_with(
        layout: DataLayout,
        secrets: Arc<dyn SecretStore>,
        ms_client_id: Option<String>,
    ) -> LauncherResult<Arc<Self>> {
        // Recover any incomplete transactions left behind by prior crashes.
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
            let _ = layout.ensure_instance_dirs(default_profile.game_dir_id);
            let default_settings = LauncherSettings {
                schema: CONTRACT_SCHEMA_VERSION,
                language: Language::Vi,
                minimize_on_launch: true,
                telemetry_consent: false,
                active_profile_id: default_profile.profile_id,
                active_account_id: None,
                update_channel: "internal".to_string(),
            };
            let p = PersistedState {
                schema: CONTRACT_SCHEMA_VERSION,
                settings: default_settings.clone(),
                profiles: vec![default_profile.clone()],
            };
            write_json_atomic(&state_path, &p)?;
            (default_settings, vec![default_profile])
        };

        let accounts = AccountBroker::new(
            Some(layout.root.join("accounts.json")),
            secrets,
            ms_client_id,
        )?;

        let runtimes = discover_java_runtimes(Some(&layout.runtimes_dir()));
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
                running_child: None,
                official_mc_dir,
                official_versions,
                cached_hardware: None,
            }),
            events_tx,
            platform,
        }))
    }

    pub fn subscribe_events(&self) -> broadcast::Receiver<OperationEvent> {
        self.events_tx.subscribe()
    }

    pub fn layout(&self) -> &DataLayout {
        &self.layout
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

    pub async fn begin_microsoft_login(&self) -> LauncherResult<DeviceCodeChallenge> {
        let op_id = Uuid::new_v4();
        self.accounts.begin_microsoft_device_code(op_id).await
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

    /// Starts a play attempt with strict prerequisite checks — NEVER fakes launching or in-game success.
    pub async fn begin_play(
        &self,
        profile_id: Uuid,
        scope: LaunchScope,
    ) -> LauncherResult<OperationEvent> {
        let plan = self.plan_play(profile_id, scope).await?;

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
            let err = LauncherError::new(reason, format!("error.{reason:?}").to_lowercase(), true)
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
            let err = LauncherError::new(ErrorCode::AuthRequired, "error.account_required", true)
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

        if plan.needs_resources {
            let hint = if plan.engine == Engine::Native {
                "switch_classic"
            } else {
                "prepare_resources"
            };
            let err = LauncherError::new(
                ErrorCode::RuntimeUnsupported,
                "error.resources_not_ready",
                true,
            )
            .with_hint(hint)
            .with_ctx("prerequisites", plan.prerequisites.join(","));
            let ev = OperationEvent {
                schema: CONTRACT_SCHEMA_VERSION,
                operation_id: op_id,
                generation: gen,
                sequence: 1,
                kind: EventKind::Terminal,
                state: OperationState::NeedsResources,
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

        // Real process spawn when engine binary / official game files & runtime are verified present.
        let profile = st
            .profiles
            .iter()
            .find(|p| p.profile_id == profile_id)
            .cloned()
            .ok_or_else(|| {
                LauncherError::new(ErrorCode::Unknown, "error.profile_not_found", false)
            })?;
        let active_account = st.settings.active_account_id.ok_or_else(|| {
            LauncherError::new(ErrorCode::AuthRequired, "error.account_required", true)
        })?;
        let session = self.accounts.session_for(active_account, scope).await?;
        let game_dir = self.layout.ensure_instance_dirs(profile.game_dir_id)?;

        let mut cmd = match profile.engine {
            Engine::Native => {
                let server_host = if scope == LaunchScope::OnlineIS7MC {
                    Some(DEFAULT_SERVER_HOST)
                } else {
                    None
                };
                let spec = native_adapter::build_native_launch_spec(
                    &self.layout.engines_dir(),
                    &self.layout.root.join("horizon-resources"),
                    game_dir,
                    &profile.target_version,
                    server_host,
                    server_host.map(|_| DEFAULT_SERVER_PORT),
                )?;
                let mut c = tokio::process::Command::new(&spec.program);
                c.args(&spec.args).current_dir(&spec.working_dir);
                for (k, v) in &spec.env_set {
                    c.env(k, v);
                }
                for k in &spec.env_remove {
                    c.env_remove(k);
                }
                c
            }
            Engine::Classic => {
                let mc_dir = st.official_mc_dir.clone().ok_or_else(|| {
                    LauncherError::new(
                        ErrorCode::RuntimeUnsupported,
                        "error.resources_not_ready",
                        true,
                    )
                })?;
                let ver_dir = mc_dir.join("versions").join(&profile.target_version);
                let meta_raw = std::fs::read_to_string(
                    ver_dir.join(format!("{}.json", profile.target_version)),
                )
                .map_err(|_| {
                    LauncherError::new(
                        ErrorCode::RuntimeUnsupported,
                        "error.resources_not_ready",
                        true,
                    )
                })?;
                let meta: MojangVersionMeta = serde_json::from_str(&meta_raw).map_err(|_| {
                    LauncherError::new(
                        ErrorCode::VersionUnsupported,
                        "error.version_meta_bad",
                        false,
                    )
                })?;
                let java = select_java_runtime(&st.runtimes, meta.java_version.major_version)
                    .ok_or_else(|| {
                        LauncherError::new(
                            ErrorCode::RuntimeUnsupported,
                            "error.java_runtime_missing",
                            true,
                        )
                    })?;
                let mut cp_items = Vec::new();
                let libs_dir = mc_dir.join("libraries");
                let os_name = if cfg!(windows) {
                    "windows"
                } else if cfg!(target_os = "macos") {
                    "osx"
                } else {
                    "linux"
                };
                for lib in resolve_libraries(&meta, os_name, std::env::consts::ARCH) {
                    if let Some(ref rel) = lib
                        .downloads
                        .as_ref()
                        .and_then(|d| d.artifact.as_ref())
                        .and_then(|a| a.path.as_ref())
                    {
                        let p = libs_dir.join(rel);
                        if p.exists() {
                            cp_items.push(p.to_string_lossy().to_string());
                        }
                    }
                }
                cp_items.push(
                    ver_dir
                        .join(format!("{}.jar", profile.target_version))
                        .to_string_lossy()
                        .to_string(),
                );
                let sep = if cfg!(windows) { ";" } else { ":" };
                let classpath = cp_items.join(sep);
                let server_host = if scope == LaunchScope::OnlineIS7MC {
                    Some(DEFAULT_SERVER_HOST)
                } else {
                    None
                };
                let token = session.access_token_for_game_launch().unwrap_or("0");
                let spec = build_classic_launch_spec(
                    java.executable.clone(),
                    &meta,
                    game_dir,
                    mc_dir.join("assets"),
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
                let mut c = tokio::process::Command::new(&spec.program);
                c.args(&spec.args).current_dir(&spec.working_dir);
                c
            }
        };

        let child = cmd.spawn().map_err(|_| {
            LauncherError::new(ErrorCode::LaunchFailed, "error.launch_failed", true)
        })?;
        let session_id = Uuid::new_v4();
        st.running_session_id = Some(session_id);
        st.running_child = Some(child);

        let ev = OperationEvent {
            schema: CONTRACT_SCHEMA_VERSION,
            operation_id: op_id,
            generation: gen,
            sequence: 1,
            kind: EventKind::StateChanged,
            state: OperationState::Playing,
            phase: "playing".to_string(),
            bytes_received: 0,
            bytes_verified: 0,
            bytes_total: 0,
            message_key: "state.playing".to_string(),
            terminal: false,
            error: None,
        };
        st.active_op = Some(ActiveOperation {
            event: ev.clone(),
            cancel: CancellationToken::new(),
        });
        let _ = self.events_tx.send(ev.clone());
        Ok(ev)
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
        let mut st = self.state.lock().await;
        if let Some(mut child) = st.running_child.take() {
            let _ = child.kill().await;
        }
        st.running_session_id = None;
        st.active_op = None;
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
        let st = self.state.lock().await;
        let has_rollback = self
            .layout
            .backups_dir()
            .join("previous-release.json")
            .exists();
        UpdateOffer {
            offer_id: format!("check-{}", Utc::now().timestamp()),
            channel: st.settings.update_channel.clone(),
            available: false,
            current_version: LAUNCHER_VERSION.to_string(),
            target_version: None,
            can_rollback: has_rollback,
            note_key: Some("update.up_to_date_or_offline".to_string()),
        }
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
        news_feed::fetch_news_feed().await
    }

    pub fn data_root(&self) -> PathBuf {
        self.layout.root.clone()
    }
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
    }
}

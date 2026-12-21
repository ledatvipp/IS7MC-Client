//! Shared domain contracts for IS7MC Client (LD Client) matching `docs/CONTRACTS.md` v2.

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

pub const CONTRACT_SCHEMA_VERSION: u32 = 1;
pub const DEFAULT_SERVER_HOST: &str = "is7mc.net";
pub const DEFAULT_SERVER_PORT: u16 = 25565;
pub const DEFAULT_TARGET_VERSION: &str = "26.4.1";
pub const MIN_RAM_MIB: u32 = 1024;
pub const MAX_RAM_MIB: u32 = 32768;
pub const MIN_RENDER_DISTANCE: u8 = 4;
pub const MAX_RENDER_DISTANCE: u8 = 32;
pub const MAX_MANIFEST_BYTES: usize = 2 * 1024 * 1024; // 2 MiB hard cap

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Engine {
    Native,
    Classic,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ClassicFlavor {
    Vanilla,
    OptimizedFabric,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SupportStatus {
    PendingTest,
    Experimental,
    Beta,
    Stable,
    Blocked,
    Unsupported,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LaunchScope {
    Local,
    #[serde(rename = "online-is7mc")]
    OnlineIS7MC,
    OnlineOther,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AccountKind {
    Microsoft,
    Offline,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AccountState {
    Ready,
    NeedsLogin,
    OfflineOnly,
    Locked,
    Error,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum GraphicsPreset {
    Auto,
    Low,
    Balanced,
    High,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Language {
    Vi,
    En,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum OperationState {
    Idle,
    Resolving,
    NeedsAccount,
    NeedsResources,
    Downloading,
    Verifying,
    Preparing,
    Ready,
    Launching,
    Connecting,
    Playing,
    Completed,
    Cancelled,
    Failed,
}

impl OperationState {
    pub fn is_terminal(self) -> bool {
        matches!(self, Self::Completed | Self::Cancelled | Self::Failed)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum EventKind {
    StateChanged,
    Progress,
    LogNotice,
    Error,
    Terminal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ErrorCode {
    AuthRequired,
    AuthExpired,
    AuthDenied,
    EntitlementRequired,
    OfflineScopeDenied,
    VersionUnsupported,
    SecurityBlocked,
    PolicyExpired,
    SignatureInvalid,
    ArtifactRevoked,
    NetworkTimeout,
    ServerUnreachable,
    DiskFull,
    ChecksumMismatch,
    ArchiveUnsafe,
    InstallConflict,
    RuntimeUnsupported,
    GpuUnsupported,
    LaunchFailed,
    EngineCrash,
    ProtocolRejected,
    PackRejected,
    Cancelled,
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Error)]
#[error("{code:?}: {message_key}")]
pub struct LauncherError {
    pub code: ErrorCode,
    pub message_key: String,
    pub recoverable: bool,
    #[serde(default)]
    pub retry_hint: Option<String>,
    #[serde(default)]
    pub details_id: Option<String>,
    #[serde(default)]
    pub context: BTreeMap<String, String>,
}

impl LauncherError {
    pub fn new(code: ErrorCode, message_key: impl Into<String>, recoverable: bool) -> Self {
        Self {
            code,
            message_key: message_key.into(),
            recoverable,
            retry_hint: None,
            details_id: None,
            context: BTreeMap::new(),
        }
    }

    pub fn with_hint(mut self, hint: impl Into<String>) -> Self {
        self.retry_hint = Some(hint.into());
        self
    }

    pub fn with_ctx(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.context.insert(key.into(), value.into());
        self
    }
}

pub type LauncherResult<T> = Result<T, LauncherError>;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlatformInfo {
    pub os: String,
    pub arch: String,
    pub driver_class: String,
    #[serde(default)]
    pub runtime_id: Option<String>,
}

impl PlatformInfo {
    pub fn current() -> Self {
        let os = std::env::consts::OS;
        let arch = match std::env::consts::ARCH {
            "x86_64" => "x86_64",
            "aarch64" => "arm64",
            other => other,
        };
        Self {
            os: os.to_string(),
            arch: arch.to_string(),
            driver_class: "unverified".to_string(),
            runtime_id: None,
        }
    }
}

pub const VALID_PVP_PRESETS: &[&str] = &["fps-boost", "pvp-fps", "pvp-pro", "vanilla-clean"];

pub const VALID_PVP_MODULES: &[&str] = &[
    "fps-core",
    "extra-culling",
    "network-krypton",
    "fast-load",
    "hud-suite",
    "custom-crosshair",
    "low-fire",
    "hit-color",
    "toggle-sprint",
    "hurt-cam",
    "fullbright",
    "zoom",
    "chat-qol",
    "totem-kit",
    "dynamic-lights",
    "legacy-18",
    "shaders-iris",
];

pub fn default_modules_for_preset(preset: &str) -> Vec<String> {
    let list: &[&str] = match preset {
        "vanilla-clean" => &["fps-core"],
        "fps-boost" => &["fps-core", "extra-culling", "network-krypton", "fast-load"],
        "pvp-fps" => &[
            "fps-core",
            "extra-culling",
            "network-krypton",
            "fast-load",
            "hud-suite",
            "custom-crosshair",
            "low-fire",
            "hit-color",
            "toggle-sprint",
            "hurt-cam",
            "fullbright",
            "zoom",
            "chat-qol",
        ],
        "pvp-pro" => &[
            "fps-core",
            "extra-culling",
            "network-krypton",
            "fast-load",
            "hud-suite",
            "custom-crosshair",
            "low-fire",
            "hit-color",
            "toggle-sprint",
            "hurt-cam",
            "fullbright",
            "zoom",
            "chat-qol",
            "totem-kit",
            "dynamic-lights",
            "legacy-18",
        ],
        _ => &["fps-core", "extra-culling", "network-krypton", "fast-load"],
    };
    list.iter().map(|s| (*s).to_string()).collect()
}

pub fn validate_pvp_preset(preset: &str) -> LauncherResult<()> {
    if VALID_PVP_PRESETS.contains(&preset) {
        Ok(())
    } else {
        Err(LauncherError::new(
            ErrorCode::Unknown,
            "error.invalid_pvp_preset",
            true,
        ))
    }
}

pub fn validate_pvp_modules(modules: &[String]) -> LauncherResult<()> {
    for m in modules {
        if !VALID_PVP_MODULES.contains(&m.as_str()) {
            return Err(LauncherError::new(
                ErrorCode::Unknown,
                "error.invalid_pvp_module",
                true,
            ));
        }
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LauncherProfile {
    pub schema: u32,
    pub profile_id: Uuid,
    pub engine: Engine,
    pub target_version: String,
    pub flavor: ClassicFlavor,
    #[serde(default)]
    pub account_id: Option<Uuid>,
    pub graphics_preset: GraphicsPreset,
    pub max_fps: u32, // 0 = unlimited
    pub render_distance: u8,
    #[serde(default)]
    pub ram_mib: Option<u32>,
    pub game_dir_id: Uuid,
    #[serde(default)]
    pub modpack_build: Option<String>,
    #[serde(default)]
    pub resolution_scale: Option<u8>,
    #[serde(default)]
    pub jvm_preset: Option<String>,
    #[serde(default)]
    pub gpu_backend: Option<String>,
    #[serde(default)]
    pub fabric_channel: Option<String>,
    #[serde(default)]
    pub pvp_preset: Option<String>,
    #[serde(default)]
    pub pvp_modules: Option<Vec<String>>,
}

impl Default for LauncherProfile {
    fn default() -> Self {
        let id = Uuid::new_v4();
        Self {
            schema: CONTRACT_SCHEMA_VERSION,
            profile_id: id,
            engine: Engine::Classic,
            target_version: DEFAULT_TARGET_VERSION.to_string(),
            flavor: ClassicFlavor::Vanilla,
            account_id: None,
            graphics_preset: GraphicsPreset::High,
            max_fps: 120,
            render_distance: 12,
            ram_mib: None,
            game_dir_id: id,
            modpack_build: None,
            resolution_scale: Some(100),
            jvm_preset: Some("balanced".to_string()),
            gpu_backend: Some("auto".to_string()),
            fabric_channel: Some("stable".to_string()),
            pvp_preset: Some("fps-boost".to_string()),
            pvp_modules: None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfilePatch {
    pub engine: Option<Engine>,
    pub target_version: Option<String>,
    pub flavor: Option<ClassicFlavor>,
    pub account_id: Option<Option<Uuid>>,
    pub graphics_preset: Option<GraphicsPreset>,
    pub max_fps: Option<u32>,
    pub render_distance: Option<u8>,
    pub ram_mib: Option<Option<u32>>,
    pub resolution_scale: Option<u8>,
    pub jvm_preset: Option<String>,
    pub gpu_backend: Option<String>,
    pub fabric_channel: Option<String>,
    pub pvp_preset: Option<String>,
    pub pvp_modules: Option<Option<Vec<String>>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum GpuTier {
    IntegratedLow,
    IntegratedModern,
    DedicatedMid,
    DedicatedHigh,
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HardwareProfile {
    pub cpu_name: String,
    pub cpu_cores: u32,
    pub cpu_logical: u32,
    pub total_ram_mib: u64,
    #[serde(default)]
    pub available_ram_mib: Option<u64>,
    #[serde(default)]
    pub cpu_max_mhz: Option<u32>,
    pub gpu_name: String,
    #[serde(default)]
    pub gpu_vram_mib: Option<u64>,
    #[serde(default)]
    pub gpu_driver_version: Option<String>,
    #[serde(default)]
    pub display_refresh_hz: Option<u32>,
    pub gpu_tier: GpuTier,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiPresetOption {
    pub id: String,
    pub label_vi: String,
    pub label_en: String,
    pub desc_vi: String,
    pub desc_en: String,
    pub patch: ProfilePatch,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiTuneRecommendation {
    pub hardware: HardwareProfile,
    pub recommended: ProfilePatch,
    pub tier_label_vi: String,
    pub tier_label_en: String,
    pub rationale_vi: Vec<String>,
    pub rationale_en: Vec<String>,
    #[serde(default)]
    pub cpu_score: u8,
    #[serde(default)]
    pub gpu_score: u8,
    #[serde(default)]
    pub ram_score: u8,
    #[serde(default)]
    pub bottleneck_vi: String,
    #[serde(default)]
    pub bottleneck_en: String,
    #[serde(default)]
    pub presets: Vec<AiPresetOption>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewsEntry {
    pub id: String,
    pub category: String,
    pub title: String,
    pub author_name: String,
    #[serde(default)]
    pub author_avatar: Option<String>,
    pub date_label: String,
    pub short_date: String,
    pub body_lines: Vec<String>,
    #[serde(default)]
    pub code_chips: Vec<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub url: Option<String>,
    pub source: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewsFeed {
    pub items: Vec<NewsEntry>,
    pub live_synced: bool,
}

/// Public account summary exposed to UI. NEVER contains tokens, passwords, or email.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AccountSummary {
    pub account_id: Uuid,
    pub kind: AccountKind,
    pub display_name: String,
    pub state: AccountState,
    pub permitted_scopes: Vec<LaunchScope>,
    #[serde(default)]
    pub duplicate_name_warning: bool,
    #[serde(default)]
    pub avatar_ref: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArtifactSpec {
    pub artifact_id: String,
    pub kind: String,
    #[serde(default)]
    pub os: Option<String>,
    #[serde(default)]
    pub arch: Option<String>,
    pub download_url: String,
    pub bytes_u64: u64,
    pub sha256: String,
    #[serde(default)]
    pub dependencies: Vec<String>,
    #[serde(default)]
    pub license_ref: Option<String>,
    #[serde(default)]
    pub provenance_ref: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CatalogEntry {
    pub version: String,
    pub engine: Engine,
    pub platform: PlatformInfo,
    #[serde(default)]
    pub release_order: u32,
    #[serde(default)]
    pub java_major: Option<u32>,
    #[serde(default)]
    pub engine_build: Option<String>,
    #[serde(default)]
    pub resource_build: Option<String>,
    #[serde(default)]
    pub target_protocol: Option<i32>,
    pub status: SupportStatus,
    pub scopes: Vec<LaunchScope>,
    #[serde(default)]
    pub artifact_ids: Vec<String>,
    #[serde(default)]
    pub certification_id: Option<String>,
    #[serde(default)]
    pub reason_code: Option<String>,
    #[serde(default)]
    pub is_snapshot: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ManifestPayload {
    pub schema: u32,
    pub sequence: u64,
    pub channel: String,
    pub issuer: String,
    pub issued_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub min_launcher_version: String,
    pub default_target_version: String,
    pub entries: Vec<CatalogEntry>,
    pub artifacts: Vec<ArtifactSpec>,
    #[serde(default)]
    pub revoked_artifact_ids: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignatureEnvelope {
    pub key_id: String,
    pub algorithm: String,
    pub signature_b64: String,
    pub payload_b64: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OperationEvent {
    pub schema: u32,
    pub operation_id: Uuid,
    pub generation: u64,
    pub sequence: u64,
    pub kind: EventKind,
    pub state: OperationState,
    pub phase: String,
    pub bytes_received: u64,
    pub bytes_verified: u64,
    pub bytes_total: u64,
    pub message_key: String,
    pub terminal: bool,
    #[serde(default)]
    pub error: Option<LauncherError>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ServerOnlineState {
    Online,
    Offline,
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServerStatusSnapshot {
    pub endpoint_id: String,
    pub host: String,
    pub port: u16,
    pub state: ServerOnlineState,
    #[serde(default)]
    pub players_online: Option<u32>,
    #[serde(default)]
    pub players_max: Option<u32>,
    #[serde(default)]
    pub latency_ms: Option<u32>,
    #[serde(default)]
    pub version_label: Option<String>,
    pub checked_at: DateTime<Utc>,
    pub stale: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayPlan {
    pub plan_id: Uuid,
    pub profile_id: Uuid,
    pub scope: LaunchScope,
    pub engine: Engine,
    pub target_version: String,
    pub flavor: ClassicFlavor,
    pub account_id: Option<Uuid>,
    pub needs_account: bool,
    pub needs_resources: bool,
    pub estimated_download_bytes: u64,
    pub prerequisites: Vec<String>,
    #[serde(default)]
    pub warnings: Vec<String>,
    #[serde(default)]
    pub blocked_reason: Option<ErrorCode>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceCodeChallenge {
    pub operation_id: Uuid,
    pub verification_uri: String,
    pub user_code: String,
    pub expires_in_secs: u64,
    pub interval_secs: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MicrosoftBrowserAuthStart {
    pub operation_id: Uuid,
    pub auth_url: String,
    pub redirect_uri: String,
    pub expires_in_secs: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MicrosoftPollState {
    Pending,
    SlowDown,
    Complete,
    Expired,
    Declined,
    Error,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MicrosoftPollResult {
    pub state: MicrosoftPollState,
    pub phase: String,
    #[serde(default)]
    pub account: Option<AccountSummary>,
    #[serde(default)]
    pub error: Option<LauncherError>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CachePreview {
    pub preview_id: Uuid,
    pub reclaimable_bytes: u64,
    pub file_count: usize,
    pub excluded_saves_count: usize,
    pub generated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CacheCleanupResult {
    pub removed_files: usize,
    pub freed_bytes: u64,
    pub saves_untouched: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiagnosticsExportResult {
    pub export_id: String,
    pub file_name: String,
    pub bytes_written: u64,
    pub redacted_items: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateOffer {
    pub offer_id: String,
    pub channel: String,
    pub available: bool,
    pub current_version: String,
    #[serde(default)]
    pub target_version: Option<String>,
    #[serde(default)]
    pub can_rollback: bool,
    #[serde(default)]
    pub note_key: Option<String>,
    #[serde(default)]
    pub release_url: Option<String>,
    #[serde(default)]
    pub download_url: Option<String>,
    #[serde(default)]
    pub sha256: Option<String>,
    #[serde(default)]
    pub release_notes: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DetectedRuntime {
    pub id: String,
    pub major_version: u32,
    pub vendor: String,
    pub managed: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EngineCapability {
    pub engine: Engine,
    pub available: bool,
    pub reason_code: Option<String>,
    #[serde(default)]
    pub engine_build: Option<String>,
    #[serde(default)]
    pub resource_build: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LauncherSettings {
    pub schema: u32,
    pub language: Language,
    pub minimize_on_launch: bool,
    pub telemetry_consent: bool,
    pub active_profile_id: Uuid,
    pub active_account_id: Option<Uuid>,
    pub update_channel: String,
    #[serde(default)]
    pub ms_client_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LauncherSnapshot {
    pub schema: u32,
    pub generation: u64,
    pub launcher_version: String,
    pub data_root_drive: String,
    pub platform: PlatformInfo,
    pub settings: LauncherSettings,
    pub profiles: Vec<LauncherProfile>,
    pub accounts: Vec<AccountSummary>,
    pub server_status: ServerStatusSnapshot,
    pub capabilities: Vec<EngineCapability>,
    pub detected_runtimes: Vec<DetectedRuntime>,
    pub active_operation: Option<OperationEvent>,
    pub running_session_id: Option<Uuid>,
    pub manifest_sequence: u64,
    pub manifest_channel: String,
    #[serde(default)]
    pub official_minecraft_detected: bool,
    #[serde(default)]
    pub official_installed_versions: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SaveProfileResult {
    pub profile: LauncherProfile,
    pub generation: u64,
}

pub fn validate_offline_username(name: &str) -> LauncherResult<String> {
    let trimmed = name.trim();
    if trimmed.len() < 3 || trimmed.len() > 16 {
        return Err(
            LauncherError::new(ErrorCode::AuthDenied, "error.offline_name_length", true)
                .with_hint("fix_input"),
        );
    }
    if !trimmed
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        return Err(
            LauncherError::new(ErrorCode::AuthDenied, "error.offline_name_chars", true)
                .with_hint("fix_input"),
        );
    }
    Ok(trimmed.to_string())
}

pub fn validate_safe_id(id: &str) -> LauncherResult<()> {
    if id.is_empty() || id.len() > 128 {
        return Err(LauncherError::new(
            ErrorCode::Unknown,
            "error.invalid_id",
            false,
        ));
    }
    if id.contains('/') || id.contains('\\') || id.contains("..") || id.contains(':') {
        return Err(LauncherError::new(
            ErrorCode::ArchiveUnsafe,
            "error.unsafe_id",
            false,
        ));
    }
    if !id
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
    {
        return Err(LauncherError::new(
            ErrorCode::Unknown,
            "error.invalid_id_chars",
            false,
        ));
    }
    Ok(())
}

pub fn validate_jvm_preset(preset: &str) -> LauncherResult<()> {
    match preset {
        "safe" | "balanced" | "low-memory" | "high-throughput" => Ok(()),
        _ => Err(LauncherError::new(
            ErrorCode::RuntimeUnsupported,
            "error.invalid_jvm_preset",
            true,
        )),
    }
}

pub fn apply_profile_patch(
    profile: &LauncherProfile,
    patch: &ProfilePatch,
) -> LauncherResult<LauncherProfile> {
    let mut next = profile.clone();
    if let Some(engine) = patch.engine {
        next.engine = engine;
    }
    if let Some(ref version) = patch.target_version {
        validate_safe_id(version)?;
        next.target_version = version.clone();
    }
    if let Some(flavor) = patch.flavor {
        next.flavor = flavor;
    }
    if let Some(account_id) = patch.account_id {
        next.account_id = account_id;
    }
    if let Some(graphics) = patch.graphics_preset {
        next.graphics_preset = graphics;
    }
    if let Some(fps) = patch.max_fps {
        if fps != 0 && !(15..=500).contains(&fps) {
            return Err(LauncherError::new(
                ErrorCode::Unknown,
                "error.invalid_fps",
                true,
            ));
        }
        next.max_fps = fps;
    }
    if let Some(rd) = patch.render_distance {
        if !(MIN_RENDER_DISTANCE..=MAX_RENDER_DISTANCE).contains(&rd) {
            return Err(LauncherError::new(
                ErrorCode::Unknown,
                "error.invalid_render_distance",
                true,
            ));
        }
        next.render_distance = rd;
    }
    if let Some(ram) = patch.ram_mib {
        if let Some(mib) = ram {
            if !(MIN_RAM_MIB..=MAX_RAM_MIB).contains(&mib) {
                return Err(LauncherError::new(
                    ErrorCode::Unknown,
                    "error.invalid_ram",
                    true,
                ));
            }
        }
        next.ram_mib = ram;
    }
    if let Some(scale) = patch.resolution_scale {
        if !(50..=200).contains(&scale) {
            return Err(LauncherError::new(
                ErrorCode::Unknown,
                "error.invalid_scale",
                true,
            ));
        }
        next.resolution_scale = Some(scale);
    }
    if let Some(ref preset) = patch.jvm_preset {
        validate_jvm_preset(preset)?;
        next.jvm_preset = Some(preset.clone());
    }
    if let Some(ref backend) = patch.gpu_backend {
        if !matches!(
            backend.as_str(),
            "auto" | "vulkan" | "dx12" | "opengl" | "gles3"
        ) {
            return Err(LauncherError::new(
                ErrorCode::GpuUnsupported,
                "error.invalid_gpu_backend",
                true,
            ));
        }
        next.gpu_backend = Some(backend.clone());
    }
    if let Some(ref channel) = patch.fabric_channel {
        if !matches!(channel.as_str(), "stable" | "latest") {
            return Err(LauncherError::new(
                ErrorCode::Unknown,
                "error.invalid_fabric_channel",
                true,
            ));
        }
        next.fabric_channel = Some(channel.clone());
    }
    if let Some(ref pvp_preset) = patch.pvp_preset {
        validate_pvp_preset(pvp_preset)?;
        next.pvp_preset = Some(pvp_preset.clone());
        if patch.pvp_modules.is_none() {
            next.pvp_modules = None;
        }
    }
    if let Some(ref pvp_modules_opt) = patch.pvp_modules {
        match pvp_modules_opt {
            None => next.pvp_modules = None,
            Some(list) => {
                validate_pvp_modules(list)?;
                let mut dedup = Vec::with_capacity(list.len());
                for m in list {
                    if !dedup.contains(m) {
                        dedup.push(m.clone());
                    }
                }
                next.pvp_modules = Some(dedup);
            }
        }
    }
    // Engine/flavor invariant: Native never runs Fabric Java mods.
    if next.engine == Engine::Native && next.flavor != ClassicFlavor::Vanilla {
        next.flavor = ClassicFlavor::Vanilla;
    }
    Ok(next)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offline_username_validation() {
        assert_eq!(validate_offline_username("Steve_01").unwrap(), "Steve_01");
        assert_eq!(validate_offline_username("  abc ").unwrap(), "abc");
        assert!(validate_offline_username("ab").is_err());
        assert!(validate_offline_username("this_name_is_way_too_long").is_err());
        assert!(validate_offline_username("bad;rm").is_err());
        assert!(validate_offline_username("../etc").is_err());
        assert!(validate_offline_username("TênViệt").is_err());
    }

    #[test]
    fn safe_id_blocks_traversal() {
        assert!(validate_safe_id("1.21.11").is_ok());
        assert!(validate_safe_id("../secret").is_err());
        assert!(validate_safe_id("C:\\Windows").is_err());
        assert!(validate_safe_id("a/b").is_err());
        assert!(validate_safe_id("a;b").is_err());
    }

    #[test]
    fn profile_rejects_unknown_fields() {
        let raw = r#"{
            "schema": 1,
            "profile_id": "7f4210a3-6d9e-4d89-a8e9-4dba884be721",
            "engine": "classic",
            "target_version": "1.21.11",
            "flavor": "vanilla",
            "account_id": null,
            "graphics_preset": "balanced",
            "max_fps": 60,
            "render_distance": 8,
            "ram_mib": null,
            "game_dir_id": "7f4210a3-6d9e-4d89-a8e9-4dba884be721",
            "modpack_build": null,
            "extra_malicious": true
        }"#;
        assert!(serde_json::from_str::<LauncherProfile>(raw).is_err());
    }

    #[test]
    fn apply_patch_enforces_invariants() {
        let base = LauncherProfile::default();
        let patch = ProfilePatch {
            engine: Some(Engine::Native),
            flavor: Some(ClassicFlavor::OptimizedFabric),
            target_version: Some("1.21.11".to_string()),
            ram_mib: Some(Some(4096)),
            ..Default::default()
        };
        let next = apply_profile_patch(&base, &patch).unwrap();
        assert_eq!(next.engine, Engine::Native);
        assert_eq!(next.flavor, ClassicFlavor::Vanilla);

        let bad_ram = ProfilePatch {
            ram_mib: Some(Some(128)),
            ..Default::default()
        };
        assert!(apply_profile_patch(&base, &bad_ram).is_err());

        let bad_jvm = ProfilePatch {
            jvm_preset: Some("-javaagent:evil.jar".to_string()),
            ..Default::default()
        };
        assert!(apply_profile_patch(&base, &bad_jvm).is_err());
    }

    #[test]
    fn account_summary_has_no_token_fields() {
        let acc = AccountSummary {
            account_id: Uuid::new_v4(),
            kind: AccountKind::Offline,
            display_name: "Player01".to_string(),
            state: AccountState::OfflineOnly,
            permitted_scopes: vec![LaunchScope::Local],
            duplicate_name_warning: false,
            avatar_ref: None,
        };
        let json = serde_json::to_string(&acc).unwrap();
        assert!(!json.contains("token"));
        assert!(!json.contains("password"));
        assert!(!json.contains("email"));
    }

    #[test]
    fn default_profile_uses_vanilla_minecraft_defaults() {
        let p = LauncherProfile::default();
        assert_eq!(p.engine, Engine::Classic);
        assert_eq!(p.flavor, ClassicFlavor::Vanilla);
        assert_eq!(p.graphics_preset, GraphicsPreset::High);
        assert_eq!(p.render_distance, 12);
        assert_eq!(p.max_fps, 120);
        assert_eq!(p.ram_mib, None);
        assert_eq!(p.resolution_scale, Some(100));
        assert_eq!(p.jvm_preset.as_deref(), Some("balanced"));
        assert_eq!(p.gpu_backend.as_deref(), Some("auto"));
        assert_eq!(p.pvp_preset.as_deref(), Some("fps-boost"));
        assert_eq!(p.pvp_modules, None);
    }

    #[test]
    fn pvp_presets_and_modules_validate_and_patch() {
        assert!(validate_pvp_preset("pvp-fps").is_ok());
        assert!(validate_pvp_preset("pvp-pro").is_ok());
        assert!(validate_pvp_preset("fps-boost").is_ok());
        assert!(validate_pvp_preset("vanilla-clean").is_ok());
        assert!(validate_pvp_preset("cheat-pack").is_err());

        assert!(default_modules_for_preset("pvp-fps").contains(&"hud-suite".to_string()));
        assert!(default_modules_for_preset("pvp-pro").contains(&"totem-kit".to_string()));
        assert_eq!(
            default_modules_for_preset("vanilla-clean"),
            vec!["fps-core"]
        );

        let base = LauncherProfile::default();
        let bad = ProfilePatch {
            pvp_modules: Some(Some(vec!["killaura".to_string()])),
            ..Default::default()
        };
        assert!(apply_profile_patch(&base, &bad).is_err());

        let custom = ProfilePatch {
            pvp_preset: Some("pvp-pro".to_string()),
            pvp_modules: Some(Some(vec![
                "fps-core".to_string(),
                "hud-suite".to_string(),
                "fps-core".to_string(),
            ])),
            ..Default::default()
        };
        let next = apply_profile_patch(&base, &custom).unwrap();
        assert_eq!(next.pvp_preset.as_deref(), Some("pvp-pro"));
        assert_eq!(
            next.pvp_modules,
            Some(vec!["fps-core".to_string(), "hud-suite".to_string()])
        );

        // Changing preset without specifying modules resets custom override to None.
        let reset = ProfilePatch {
            pvp_preset: Some("fps-boost".to_string()),
            ..Default::default()
        };
        let next2 = apply_profile_patch(&next, &reset).unwrap();
        assert_eq!(next2.pvp_preset.as_deref(), Some("fps-boost"));
        assert_eq!(next2.pvp_modules, None);
    }
}

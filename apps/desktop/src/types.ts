export type Engine = "native" | "classic";
export type ClassicFlavor = "vanilla" | "optimized-fabric";
export type SupportStatus =
  | "pending-test"
  | "experimental"
  | "beta"
  | "stable"
  | "blocked"
  | "unsupported";
export type LaunchScope = "local" | "online-is7mc" | "online-other";
export type AccountKind = "microsoft" | "offline";
export type AccountState =
  | "ready"
  | "needs-login"
  | "offline-only"
  | "locked"
  | "error";
export type GraphicsPreset = "auto" | "low" | "balanced" | "high";
export type PvpPresetId = "fps-boost" | "pvp-fps" | "pvp-pro" | "vanilla-clean";
export type Language = "vi" | "en";

export interface PlatformInfo {
  os: string;
  arch: string;
  driver_class: string;
  runtime_id?: string | null;
}

export interface LauncherProfile {
  schema: number;
  profile_id: string;
  engine: Engine;
  target_version: string;
  flavor: ClassicFlavor;
  account_id: string | null;
  graphics_preset: GraphicsPreset;
  max_fps: number;
  render_distance: number;
  ram_mib: number | null;
  game_dir_id: string;
  modpack_build?: string | null;
  resolution_scale?: number | null;
  jvm_preset?: string | null;
  gpu_backend?: string | null;
  fabric_channel?: "stable" | "latest" | null;
  pvp_preset?: PvpPresetId | null;
  pvp_modules?: string[] | null;
}

export interface ProfilePatch {
  engine?: Engine;
  target_version?: string;
  flavor?: ClassicFlavor;
  account_id?: string | null;
  graphics_preset?: GraphicsPreset;
  max_fps?: number;
  render_distance?: number;
  ram_mib?: number | null;
  resolution_scale?: number;
  jvm_preset?: string;
  gpu_backend?: string;
  fabric_channel?: "stable" | "latest";
  pvp_preset?: PvpPresetId;
  pvp_modules?: string[] | null;
}

export interface AccountSummary {
  account_id: string;
  kind: AccountKind;
  display_name: string;
  state: AccountState;
  permitted_scopes: LaunchScope[];
  duplicate_name_warning: boolean;
  avatar_ref?: string | null;
}

export interface CatalogEntry {
  version: string;
  engine: Engine;
  platform: PlatformInfo;
  release_order: number;
  java_major?: number | null;
  engine_build?: string | null;
  resource_build?: string | null;
  target_protocol?: number | null;
  status: SupportStatus;
  scopes: LaunchScope[];
  artifact_ids: string[];
  certification_id?: string | null;
  reason_code?: string | null;
  is_snapshot?: boolean;
}

export interface LauncherError {
  code: string;
  message_key: string;
  recoverable: boolean;
  retry_hint?: string | null;
  details_id?: string | null;
  context: Record<string, string>;
}

export interface OperationEvent {
  schema: number;
  operation_id: string;
  generation: number;
  sequence: number;
  kind: string;
  state: string;
  phase: string;
  bytes_received: number;
  bytes_verified: number;
  bytes_total: number;
  message_key: string;
  terminal: boolean;
  error?: LauncherError | null;
}

export interface ServerStatusSnapshot {
  endpoint_id: string;
  host: string;
  port: number;
  state: "online" | "offline" | "unknown";
  players_online?: number | null;
  players_max?: number | null;
  latency_ms?: number | null;
  version_label?: string | null;
  checked_at: string;
  stale: boolean;
}

export interface EngineCapability {
  engine: Engine;
  available: boolean;
  reason_code?: string | null;
  engine_build?: string | null;
  resource_build?: string | null;
}

export interface DetectedRuntime {
  id: string;
  major_version: number;
  vendor: string;
  managed: boolean;
}

export interface LauncherSettings {
  schema: number;
  language: Language;
  minimize_on_launch: boolean;
  telemetry_consent: boolean;
  active_profile_id: string;
  active_account_id: string | null;
  update_channel: string;
  ms_client_id?: string | null;
}

export interface LauncherSnapshot {
  schema: number;
  generation: number;
  launcher_version: string;
  data_root_drive: string;
  platform: PlatformInfo;
  settings: LauncherSettings;
  profiles: LauncherProfile[];
  accounts: AccountSummary[];
  server_status: ServerStatusSnapshot;
  capabilities: EngineCapability[];
  detected_runtimes: DetectedRuntime[];
  active_operation?: OperationEvent | null;
  running_session_id?: string | null;
  manifest_sequence: number;
  manifest_channel: string;
  official_minecraft_detected?: boolean;
  official_installed_versions?: string[];
}

export interface CachePreview {
  preview_id: string;
  reclaimable_bytes: number;
  file_count: number;
  excluded_saves_count: number;
  generated_at: string;
}

export interface CacheCleanupResult {
  removed_files: number;
  freed_bytes: number;
  saves_untouched: boolean;
}

export interface DiagnosticsExportResult {
  export_id: string;
  file_name: string;
  bytes_written: number;
  redacted_items: number;
}

export interface UpdateOffer {
  offer_id: string;
  channel: string;
  available: boolean;
  current_version: string;
  target_version?: string | null;
  can_rollback: boolean;
  note_key?: string | null;
  release_url?: string | null;
  download_url?: string | null;
  sha256?: string | null;
  release_notes?: string | null;
}

export interface MicrosoftBrowserAuthStart {
  operation_id: string;
  auth_url: string;
  redirect_uri: string;
  expires_in_secs: number;
}

export interface DeviceCodeChallenge {
  operation_id: string;
  verification_uri: string;
  user_code: string;
  expires_in_secs: number;
  interval_secs: number;
}

export type MicrosoftPollState =
  | "pending"
  | "slow-down"
  | "complete"
  | "expired"
  | "declined"
  | "error";

export interface MicrosoftPollResult {
  state: MicrosoftPollState;
  phase: string;
  account?: AccountSummary | null;
  error?: LauncherError | null;
}

export type GpuTier =
  | "integrated-low"
  | "integrated-modern"
  | "dedicated-mid"
  | "dedicated-high"
  | "unknown";

export interface HardwareProfile {
  cpu_name: string;
  cpu_cores: number;
  cpu_logical: number;
  total_ram_mib: number;
  available_ram_mib?: number | null;
  cpu_max_mhz?: number | null;
  gpu_name: string;
  gpu_vram_mib?: number | null;
  gpu_driver_version?: string | null;
  display_refresh_hz?: number | null;
  gpu_tier: GpuTier;
}

export interface AiPresetOption {
  id: string;
  label_vi: string;
  label_en: string;
  desc_vi: string;
  desc_en: string;
  patch: ProfilePatch;
}

export interface AiTuneRecommendation {
  hardware: HardwareProfile;
  recommended: ProfilePatch;
  tier_label_vi: string;
  tier_label_en: string;
  rationale_vi: string[];
  rationale_en: string[];
  cpu_score?: number;
  gpu_score?: number;
  ram_score?: number;
  bottleneck_vi?: string;
  bottleneck_en?: string;
  presets?: AiPresetOption[];
}

export interface NewsEntry {
  id: string;
  category: string;
  title: string;
  author_name: string;
  author_avatar?: string | null;
  date_label: string;
  short_date: string;
  body_lines: string[];
  code_chips: string[];
  tags: string[];
  url?: string | null;
  source: string;
}

export interface NewsFeed {
  items: NewsEntry[];
  live_synced: boolean;
}

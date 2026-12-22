import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  AccountSummary,
  AiTuneRecommendation,
  CacheCleanupResult,
  CachePreview,
  CatalogEntry,
  DeviceCodeChallenge,
  DiagnosticsExportResult,
  Engine,
  Language,
  LauncherSettings,
  LauncherSnapshot,
  LaunchScope,
  MicrosoftBrowserAuthStart,
  MicrosoftPollResult,
  NewsFeed,
  OperationEvent,
  ProfilePatch,
  ServerStatusSnapshot,
  UpdateOffer,
} from "./types";

export interface SaveProfileResult {
  profile: LauncherSnapshot["profiles"][number];
  generation: number;
}

export const launcherApi = {
  getSnapshot: () => invoke<LauncherSnapshot>("get_snapshot"),
  listVersions: (
    engine?: Engine,
    includeSnapshots?: boolean,
    forceRefresh?: boolean,
  ) =>
    invoke<CatalogEntry[]>("list_versions", {
      engine: engine ?? null,
      includeSnapshots: includeSnapshots ?? false,
      forceRefresh: forceRefresh ?? false,
    }),
  saveProfile: (
    profileId: string,
    patch: ProfilePatch,
    expectedGeneration: number,
  ) =>
    invoke<SaveProfileResult>("save_profile", {
      profileId,
      patch,
      expectedGeneration,
    }),
  setLanguage: (language: Language) =>
    invoke<LauncherSettings>("set_language", { language }),
  createOfflineProfile: (name: string) =>
    invoke<AccountSummary>("create_offline_profile", { name }),
  selectAccount: (accountId: string) =>
    invoke<LauncherSnapshot>("select_account", { accountId }),
  removeAccount: (accountId: string, confirm: boolean) =>
    invoke<void>("remove_account", { accountId, confirm }),
  beginMicrosoftBrowserLogin: () =>
    invoke<MicrosoftBrowserAuthStart>("begin_microsoft_browser_login"),
  beginMicrosoftLogin: () =>
    invoke<DeviceCodeChallenge>("begin_microsoft_login"),
  setMsClientId: (clientId: string | null) =>
    invoke<LauncherSettings>("set_ms_client_id", { clientId }),
  cancelMicrosoftLogin: (operationId: string) =>
    invoke<void>("cancel_microsoft_login", { operationId }),
  pollMicrosoftLogin: (operationId: string) =>
    invoke<MicrosoftPollResult>("poll_microsoft_login", { operationId }),
  stopGame: (sessionId: string, confirm: boolean) =>
    invoke<void>("stop_game", { sessionId, confirm }),
  openExternalUrl: (url: string) =>
    invoke<void>("open_external_url", { url }),
  openInstanceFolder: (profileId?: string) =>
    invoke<string>("open_instance_folder", { profileId: profileId ?? null }),
  beginPlay: (profileId: string, scope: LaunchScope) =>
    invoke<OperationEvent>("begin_play", { profileId, scope }),
  cancelOperation: (operationId: string) =>
    invoke<OperationEvent>("cancel_operation", { operationId }),
  repairInstance: (profileId: string) =>
    invoke<OperationEvent>("repair_instance", { profileId }),
  cachePreview: () => invoke<CachePreview>("cache_preview"),
  cacheCleanup: (previewId: string, confirm: boolean) =>
    invoke<CacheCleanupResult>("cache_cleanup", { previewId, confirm }),
  exportDiagnostics: (consent: boolean) =>
    invoke<DiagnosticsExportResult>("export_diagnostics", { consent }),
  checkUpdate: () => invoke<UpdateOffer>("check_update"),
  applyLauncherUpdate: (offer: UpdateOffer) =>
    invoke<void>("apply_launcher_update", { offer }),
  getServerStatus: (force: boolean) =>
    invoke<ServerStatusSnapshot>("get_server_status", { force }),
  recommendAiSettings: (profileId?: string) =>
    invoke<AiTuneRecommendation>("recommend_ai_settings", {
      profileId: profileId ?? null,
    }),
  getNewsFeed: () => invoke<NewsFeed>("get_news_feed"),
  onEvent: (cb: (event: OperationEvent) => void): Promise<UnlistenFn> =>
    listen<OperationEvent>("launcher://event", (msg) => cb(msg.payload)),
};

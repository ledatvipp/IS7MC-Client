import { useCallback, useEffect, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import heroBg from "./assets/hero-bg.jpg";
import { launcherApi } from "./api";
import { AccountModal } from "./components/AccountModal";
import { ErrorModal } from "./components/ErrorModal";
import { SettingsModal } from "./components/SettingsModal";
import { VersionModal } from "./components/VersionModal";
import { t } from "./i18n";
import type {
  CatalogEntry,
  ClassicFlavor,
  Engine,
  Language,
  LauncherError,
  LauncherSnapshot,
  ProfilePatch,
} from "./types";

export function App() {
  const [snapshot, setSnapshot] = useState<LauncherSnapshot | null>(null);
  const [versions, setVersions] = useState<CatalogEntry[]>([]);
  const [modal, setModal] = useState<"none" | "version" | "settings" | "account">("none");
  const [error, setError] = useState<LauncherError | null>(null);
  const [busyPlay, setBusyPlay] = useState(false);
  const [copiedIp, setCopiedIp] = useState(false);

  const loadAll = useCallback(async () => {
    const [snap, vers] = await Promise.all([
      launcherApi.getSnapshot(),
      launcherApi.listVersions(),
    ]);
    setSnapshot(snap);
    setVersions(vers);
  }, []);

  useEffect(() => {
    void loadAll();
    let unlisten: (() => void) | undefined;
    void launcherApi
      .onEvent((ev) => {
        if (ev.error) setError(ev.error);
        void launcherApi.getSnapshot().then(setSnapshot);
      })
      .then((fn) => {
        unlisten = fn;
      });
    void launcherApi
      .getServerStatus(true)
      .then((status) =>
        setSnapshot((prev) => (prev ? { ...prev, server_status: status } : prev)),
      )
      .catch(() => {});
    return () => {
      if (unlisten) unlisten();
    };
  }, [loadAll]);

  const lang: Language = snapshot?.settings.language ?? "vi";
  const activeProfile =
    snapshot?.profiles.find((p) => p.profile_id === snapshot.settings.active_profile_id) ??
    snapshot?.profiles[0];
  const activeAccount =
    snapshot?.accounts.find((a) => a.account_id === snapshot.settings.active_account_id) ?? null;

  const handleSaveProfile = async (patch: ProfilePatch) => {
    if (!snapshot || !activeProfile) return;
    const res = await launcherApi.saveProfile(
      activeProfile.profile_id,
      patch,
      snapshot.generation,
    );
    setSnapshot((prev) =>
      prev
        ? {
            ...prev,
            generation: res.generation,
            profiles: prev.profiles.map((p) =>
              p.profile_id === res.profile.profile_id ? res.profile : p,
            ),
          }
        : prev,
    );
  };

  const handleApplyVersion = async (
    engine: Engine,
    version: string,
    flavor: ClassicFlavor,
  ) => {
    await handleSaveProfile({ engine, target_version: version, flavor });
  };

  const handlePlay = async () => {
    if (!activeProfile || busyPlay) return;
    setBusyPlay(true);
    setError(null);
    try {
      const scope = activeAccount?.kind === "offline" ? "local" : "online-is7mc";
      await launcherApi.beginPlay(activeProfile.profile_id, scope);
    } catch (err) {
      setError(err as LauncherError);
    } finally {
      setBusyPlay(false);
    }
  };

  const handleRefreshStatus = async () => {
    try {
      const status = await launcherApi.getServerStatus(true);
      setSnapshot((prev) => (prev ? { ...prev, server_status: status } : prev));
    } catch {
      // Keep honest state from backend.
    }
  };

  const handleCopyIp = async () => {
    const host = snapshot?.server_status.host ?? "play.is7mc.net";
    try {
      await navigator.clipboard.writeText(host);
      setCopiedIp(true);
      window.setTimeout(() => setCopiedIp(false), 1500);
    } catch {
      // Clipboard may be restricted in headless test environments.
    }
  };

  const status = snapshot?.server_status;
  const statusState = status?.state ?? "unknown";
  const statusLabel =
    statusState === "online"
      ? t(lang, "statusOnline")
      : statusState === "offline"
        ? t(lang, "statusOffline")
        : t(lang, "statusUnknown");

  const runtimes = snapshot?.detected_runtimes ?? [];
  const runtimeSummary =
    activeProfile?.engine === "native"
      ? lang === "vi"
        ? "Chưa chuẩn bị tài nguyên 26.4.1"
        : "26.4.1 resources not prepared"
      : runtimes.length > 0
        ? `Java ${[...new Set(runtimes.map((r) => r.major_version))].sort((a, b) => a - b).join(" & ")} ${lang === "vi" ? "sẵn sàng" : "ready"}`
        : t(lang, "noneDetected");

  const engineLabel = activeProfile
    ? activeProfile.engine === "native"
      ? `Native · ${activeProfile.target_version}`
      : `Classic · ${activeProfile.target_version} (${activeProfile.flavor === "optimized-fabric" ? "Fabric" : "Vanilla"})`
    : "—";

  const dockProfileLabel = activeProfile
    ? `${activeProfile.engine === "native" ? "Native" : "Classic"} · ${activeProfile.target_version}`
    : "—";

  return (
    <div className="app-shell">
      {/* Slim 48px Studio Title Bar */}
      <header className="topbar">
        <div className="topbar-brand" data-tauri-drag-region>
          <svg width="20" height="20" viewBox="0 0 24 24" aria-hidden="true">
            <polygon points="12,2 21,7 21,17 12,22 3,17 3,7" fill="#d97706" />
            <polygon points="12,2 21,7 12,12 3,7" fill="#fbbf24" />
            <polygon points="12,12 21,7 21,17 12,22" fill="#b45309" />
          </svg>
          <span className="brand-wordmark">IS7MC</span>
          <span className="version-pill">v{snapshot?.launcher_version ?? "0.1.0"}</span>
        </div>

        <div className="topbar-drag" data-tauri-drag-region />

        <div className="topbar-right">
          <div className="topbar-account-wrap">
            <button className="account-btn" onClick={() => setModal("account")}>
              <span className="account-avatar">
                {activeAccount ? activeAccount.display_name[0]?.toUpperCase() : "P"}
              </span>
              <span>{activeAccount ? activeAccount.display_name : t(lang, "noAccount")}</span>
              {activeAccount && (
                <span className={`account-kind-dot ${activeAccount.kind}`} aria-hidden="true" />
              )}
              <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" aria-hidden="true">
                <polyline points="6 9 12 15 18 9" />
              </svg>
            </button>
          </div>

          <div className="win-controls">
            <button
              className="win-btn"
              aria-label="Minimize"
              onClick={() => void getCurrentWindow().minimize()}
            >
              <svg width="11" height="11" viewBox="0 0 12 12" fill="none" stroke="currentColor" strokeWidth="1.2">
                <line x1="1" y1="6" x2="11" y2="6" />
              </svg>
            </button>
            <button
              className="win-btn"
              aria-label="Maximize"
              onClick={() => void getCurrentWindow().toggleMaximize()}
            >
              <svg width="10" height="10" viewBox="0 0 12 12" fill="none" stroke="currentColor" strokeWidth="1.2">
                <rect x="1.5" y="1.5" width="9" height="9" />
              </svg>
            </button>
            <button
              className="win-btn close"
              aria-label="Close"
              onClick={() => void getCurrentWindow().close()}
            >
              <svg width="11" height="11" viewBox="0 0 12 12" fill="none" stroke="currentColor" strokeWidth="1.25">
                <line x1="2" y1="2" x2="10" y2="10" />
                <line x1="10" y1="2" x2="2" y2="10" />
              </svg>
            </button>
          </div>
        </div>
      </header>

      {/* Main Editorial Hero Stage */}
      <main className="hero-stage">
        <div className="hero-art" aria-hidden="true">
          <img src={heroBg} alt="" />
          <div className="hero-art-mask" />
        </div>

        <section className="hero-panel">
          <div className="status-row">
            <span className={`status-dot ${statusState}`} aria-hidden="true" />
            <span className={`status-text ${statusState}`}>
              {statusLabel}
              {statusState === "online" && status?.latency_ms != null
                ? ` · ${status.latency_ms}ms`
                : ""}
              {statusState === "online" && status?.players_online != null
                ? ` · ${status.players_online}${status.players_max != null ? `/${status.players_max}` : ""}`
                : ""}
            </span>
            <button
              className="status-refresh-btn"
              title={t(lang, "refresh")}
              aria-label={t(lang, "refresh")}
              onClick={() => void handleRefreshStatus()}
            >
              <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
                <polyline points="23 4 23 10 17 10" />
                <path d="M20.49 15a9 9 0 1 1-2.12-9.36L23 10" />
              </svg>
            </button>
          </div>

          <div className="eyebrow">IS7MC NETWORK</div>
          <h1 className="hero-heading">IS7MC Client</h1>

          <button className="address-pill" onClick={() => void handleCopyIp()}>
            <span>{status?.host ?? "play.is7mc.net"}</span>
            {copiedIp ? (
              <span className="address-copy-hint">{lang === "vi" ? "Đã chép" : "Copied"}</span>
            ) : (
              <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" aria-hidden="true">
                <rect x="9" y="9" width="13" height="13" rx="2" />
                <path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1" />
              </svg>
            )}
          </button>

          <div className="meta-table">
            <div className="meta-row">
              <span className="meta-label">Engine</span>
              <span className="meta-value">{engineLabel}</span>
              <button className="text-link-btn" onClick={() => setModal("version")}>
                {lang === "vi" ? "Đổi" : "Change"}
              </button>
            </div>
            <div className="meta-row">
              <span className="meta-label">{lang === "vi" ? "Môi trường" : "Runtime"}</span>
              <span className={`meta-value ${activeProfile?.engine === "native" ? "warn" : ""}`}>
                {runtimeSummary}
              </span>
              <span />
            </div>
          </div>
        </section>
      </main>

      {/* Frosted Bottom Action Dock — strictly 1 selector + 3 actions */}
      <footer className="dock">
        <button className="dock-profile-btn" onClick={() => setModal("version")}>
          <span>{dockProfileLabel}</span>
          <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" aria-hidden="true">
            <polyline points="6 9 12 15 18 9" />
          </svg>
        </button>

        <div className="dock-actions">
          <button className="btn-dock-secondary" onClick={() => setModal("version")}>
            <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" aria-hidden="true">
              <path d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z" />
            </svg>
            <span>{t(lang, "version")}</span>
          </button>

          <button className="btn-dock-secondary" onClick={() => setModal("settings")}>
            <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" aria-hidden="true">
              <circle cx="12" cy="12" r="3" />
              <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09a1.65 1.65 0 0 0-1-1.51 1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09a1.65 1.65 0 0 0 1.51-1 1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c0 .66.39 1.26 1 1.51.3.13.63.2.96.2H21a2 2 0 1 1 0 4h-.09c-.66 0-1.26.39-1.51 1z" />
            </svg>
            <span>{t(lang, "settings")}</span>
          </button>

          <button className="btn-dock-play" onClick={() => void handlePlay()} disabled={busyPlay || !activeProfile}>
            <svg width="13" height="13" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
              <polygon points="5 3 19 12 5 21 5 3" />
            </svg>
            <span>{t(lang, "playNow")}</span>
          </button>
        </div>
      </footer>

      {/* Modals */}
      {modal === "version" && activeProfile && (
        <VersionModal
          lang={lang}
          profile={activeProfile}
          versions={versions}
          onApply={handleApplyVersion}
          onClose={() => setModal("none")}
        />
      )}

      {modal === "account" && snapshot && (
        <AccountModal
          lang={lang}
          accounts={snapshot.accounts}
          activeAccountId={snapshot.settings.active_account_id}
          onCreateOffline={async (name) => {
            await launcherApi.createOfflineProfile(name);
            await loadAll();
          }}
          onSelect={async (id) => {
            setSnapshot(await launcherApi.selectAccount(id));
          }}
          onRemove={async (id) => {
            await launcherApi.removeAccount(id, true);
            await loadAll();
          }}
          onStartMicrosoft={() => launcherApi.beginMicrosoftLogin()}
          onClose={() => setModal("none")}
        />
      )}

      {modal === "settings" && snapshot && activeProfile && (
        <SettingsModal
          lang={lang}
          profile={activeProfile}
          dataDrive={snapshot.data_root_drive}
          runtimes={runtimes}
          officialDetected={Boolean(snapshot.official_minecraft_detected)}
          officialVersions={snapshot.official_installed_versions ?? []}
          onSaveProfile={handleSaveProfile}
          onChangeLanguage={async (nextLang) => {
            const s = await launcherApi.setLanguage(nextLang);
            setSnapshot((prev) => (prev ? { ...prev, settings: s } : prev));
          }}
          onOpenAccount={() => setModal("account")}
          onRepair={async () => {
            const ev = await launcherApi.repairInstance(activeProfile.profile_id);
            return `${ev.state} (${ev.phase})`;
          }}
          onCachePreview={() => launcherApi.cachePreview()}
          onCacheClean={(previewId) => launcherApi.cacheCleanup(previewId, true)}
          onExportDiag={(consent) => launcherApi.exportDiagnostics(consent)}
          onCheckUpdate={() => launcherApi.checkUpdate()}
          onClose={() => setModal("none")}
        />
      )}

      {error && (
        <ErrorModal
          lang={lang}
          error={error}
          onRetry={() => {
            setError(null);
            void handlePlay();
          }}
          onOpenAccount={() => {
            setError(null);
            setModal("account");
          }}
          onSwitchClassic={() => {
            setError(null);
            void handleSaveProfile({ engine: "classic", flavor: "vanilla" });
          }}
          onClose={() => setError(null)}
        />
      )}
    </div>
  );
}
export default App;

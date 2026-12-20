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

function PlayerAvatarSvg({ initial }: { initial: string }) {
  return (
    <svg width="26" height="26" viewBox="0 0 16 16" aria-hidden="true">
      <rect width="16" height="16" fill="#4e3422" />
      <rect x="2" y="2" width="12" height="3" fill="#2d1b10" />
      <rect x="2" y="5" width="12" height="9" fill="#d9a57e" />
      <rect x="4" y="8" width="2" height="2" fill="#2b211a" />
      <rect x="10" y="8" width="2" height="2" fill="#2b211a" />
      <rect x="6" y="11" width="4" height="1" fill="#8b5a3c" />
      <title>{initial}</title>
    </svg>
  );
}

export function App() {
  const [snapshot, setSnapshot] = useState<LauncherSnapshot | null>(null);
  const [versions, setVersions] = useState<CatalogEntry[]>([]);
  const [modal, setModal] = useState<"none" | "version" | "settings" | "account">("none");
  const [error, setError] = useState<LauncherError | null>(null);
  const [busyPlay, setBusyPlay] = useState(false);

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
    // Non-blocking real SLP ping after first paint.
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
      // Offline identities use Local scope (singleplayer/LAN/allowed offline-mode);
      // Microsoft identities target OnlineIS7MC. Never silently impersonate online-mode.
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
      // Keep honest unknown/stale state.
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

  return (
    <div className="app-shell">
      {/* Real bundled hero artwork matching IS7MC floating citadel sunset */}
      <div className="hero-backdrop" aria-hidden="true">
        <img src={heroBg} alt="" className="hero-bg-img" />
      </div>
      <div className="hero-scrim" aria-hidden="true" />

      {/* Top Bar */}
      <header className="topbar" data-tauri-drag-region>
        <div className="brand-mark">
          <svg width="26" height="26" viewBox="0 0 28 28" aria-hidden="true">
            <polygon points="14,2 26,8.5 26,19.5 14,26 2,19.5 2,8.5" fill="#ff9e1b" stroke="#ffe066" strokeWidth="1.4" />
            <polygon points="14,2 26,8.5 14,15 2,8.5" fill="#ffd447" />
            <polygon points="14,15 26,8.5 26,19.5 14,26" fill="#d96b00" />
          </svg>
          <span>{t(lang, "brandTitle")}</span>
        </div>

        <div className="topbar-right">
          <button className="account-pill" onClick={() => setModal("account")}>
            <span className="avatar-square">
              <PlayerAvatarSvg initial={activeAccount?.display_name ?? "?"} />
            </span>
            <span>{activeAccount ? activeAccount.display_name : t(lang, "noAccount")}</span>
            <span aria-hidden="true" style={{ opacity: 0.7 }}>▾</span>
          </button>

          <div className="win-controls">
            <button
              className="win-btn"
              aria-label="Minimize"
              onClick={() => void getCurrentWindow().minimize()}
            >
              ─
            </button>
            <button
              className="win-btn"
              aria-label="Maximize"
              onClick={() => void getCurrentWindow().toggleMaximize()}
            >
              □
            </button>
            <button
              className="win-btn close"
              aria-label="Close"
              onClick={() => void getCurrentWindow().close()}
            >
              ✕
            </button>
          </div>
        </div>
      </header>

      {/* Hero Center */}
      <main className="hero-content">
        <h1 className="hero-title">
          IS7MC
          <br />
          CLIENT
        </h1>
        <div className="hero-divider" />
        <div className="server-bar">
          <span className="server-icon" aria-hidden="true">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
              <rect x="3" y="4" width="18" height="6" rx="1.5" />
              <rect x="3" y="14" width="18" height="6" rx="1.5" />
              <circle cx="7" cy="7" r="1" fill="currentColor" />
              <circle cx="7" cy="17" r="1" fill="currentColor" />
            </svg>
          </span>
          <span>{status?.host ?? "play.is7mc.net"}</span>
          <span className="status-sep">|</span>
          <span className={`status-dot ${statusState}`} />
          <span className={`status-label ${statusState}`}>{statusLabel}</span>
          {statusState === "online" && status?.players_online != null && (
            <span className="status-meta">
              ({status.players_online}
              {status.players_max != null ? `/${status.players_max}` : ""})
            </span>
          )}
          <button className="refresh-link" onClick={() => void handleRefreshStatus()}>
            {t(lang, "refresh")}
          </button>
        </div>
      </main>

      {/* Footer — strictly 3 primary action buttons + config summary chip */}
      <footer className="footer-bar">
        <button className="config-chip" onClick={() => setModal("version")}>
          <div>
            <span className="config-chip-main">
              {activeProfile
                ? `${activeProfile.engine === "native" ? "Native" : "Classic"} • ${activeProfile.target_version}`
                : "..."}
            </span>
            <span className="config-chip-sub">
              {activeProfile?.engine === "classic"
                ? activeProfile.flavor === "optimized-fabric"
                  ? "Fabric"
                  : "Vanilla"
                : "Horizon Rust"}
            </span>
          </div>
          <span aria-hidden="true" style={{ opacity: 0.65 }}>▾</span>
        </button>

        <button className="btn-play" onClick={() => void handlePlay()} disabled={busyPlay || !activeProfile}>
          <span aria-hidden="true" style={{ fontSize: 18 }}>▶</span>
          <span>{t(lang, "playNow")}</span>
        </button>

        <button className="btn-secondary" onClick={() => setModal("version")}>
          <svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" aria-hidden="true">
            <polygon points="12 2 2 7 12 12 22 7 12 2" />
            <polyline points="2 12 12 17 22 12" />
            <polyline points="2 17 12 22 22 17" />
          </svg>
          <span>{t(lang, "version")}</span>
        </button>

        <button className="btn-secondary" onClick={() => setModal("settings")}>
          <svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" aria-hidden="true">
            <circle cx="12" cy="12" r="3" />
            <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09a1.65 1.65 0 0 0-1-1.51 1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09a1.65 1.65 0 0 0 1.51-1 1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c0 .66.39 1.26 1 1.51.3.13.63.2.96.2H21a2 2 0 1 1 0 4h-.09c-.66 0-1.26.39-1.51 1z" />
          </svg>
          <span>{t(lang, "settings")}</span>
        </button>
      </footer>

      {/* Popups */}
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
          runtimes={snapshot.detected_runtimes}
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

import { useCallback, useEffect, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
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
      await launcherApi.beginPlay(activeProfile.profile_id, "online-is7mc");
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
      {/* Lightweight atmospheric charcoal/amber skyline SVG (no idle video/gif) */}
      <div className="hero-backdrop" aria-hidden="true">
        <svg viewBox="0 0 1120 680" preserveAspectRatio="xMidYMid slice">
          <defs>
            <radialGradient id="sunGlow" cx="68%" cy="38%" r="36%">
              <stop offset="0%" stopColor="#ffe58f" stopOpacity="0.9" />
              <stop offset="28%" stopColor="#ffaa22" stopOpacity="0.45" />
              <stop offset="100%" stopColor="#08090d" stopOpacity="0" />
            </radialGradient>
            <linearGradient id="sky" x1="0" y1="0" x2="1" y2="1">
              <stop offset="0%" stopColor="#08090d" />
              <stop offset="55%" stopColor="#1e150c" />
              <stop offset="100%" stopColor="#0e0c0a" />
            </linearGradient>
          </defs>
          <rect width="1120" height="680" fill="url(#sky)" />
          <circle cx="760" cy="255" r="240" fill="url(#sunGlow)" />
          <circle cx="760" cy="255" r="46" fill="#ffcf54" opacity="0.88" />
          {/* Stylized voxel floating citadel silhouette */}
          <g fill="#1d1812" stroke="#6c4d1f" strokeWidth="1.2">
            <rect x="640" y="340" width="290" height="44" rx="2" />
            <rect x="680" y="384" width="210" height="36" rx="2" />
            <rect x="720" y="420" width="130" height="28" rx="2" />
            <rect x="760" y="210" width="66" height="130" />
            <rect x="826" y="260" width="52" height="80" />
            <rect x="690" y="275" width="70" height="65" />
            <rect x="490" y="250" width="120" height="28" />
            <rect x="515" y="278" width="70" height="20" />
            <rect x="945" y="290" width="105" height="26" />
          </g>
          {/* Warm lantern windows */}
          <g fill="#ffc324" opacity="0.85">
            <rect x="774" y="248" width="10" height="16" />
            <rect x="802" y="248" width="10" height="16" />
            <rect x="786" y="286" width="14" height="22" />
            <rect x="844" y="290" width="10" height="16" />
            <rect x="714" y="302" width="10" height="14" />
          </g>
        </svg>
      </div>
      <div className="hero-scrim" aria-hidden="true" />

      {/* Top Bar */}
      <header className="topbar" data-tauri-drag-region>
        <div className="brand-mark">
          <svg width="26" height="26" viewBox="0 0 28 28" aria-hidden="true">
            <polygon points="14,2 26,8.5 26,19.5 14,26 2,19.5 2,8.5" fill="#ff9e1b" stroke="#ffd666" strokeWidth="1.5" />
            <polygon points="14,2 26,8.5 14,15 2,8.5" fill="#ffc324" />
            <polygon points="14,15 26,8.5 26,19.5 14,26" fill="#d96b00" />
          </svg>
          <span>{t(lang, "brandTitle")}</span>
        </div>

        <div className="topbar-right">
          <button className="account-pill" onClick={() => setModal("account")}>
            <span className="avatar-square">
              {activeAccount ? activeAccount.display_name[0]?.toUpperCase() : "?"}
            </span>
            <span>{activeAccount ? activeAccount.display_name : t(lang, "noAccount")}</span>
            <span aria-hidden="true">▾</span>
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
          <span>{status?.host ?? "play.is7mc.net"}</span>
          <span>|</span>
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

      {/* Footer — strictly 3 action buttons + config summary chip */}
      <footer className="footer-bar">
        <button className="config-chip" onClick={() => setModal("version")}>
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
        </button>

        <button className="btn-play" onClick={() => void handlePlay()} disabled={busyPlay || !activeProfile}>
          <span aria-hidden="true">▶</span>
          <span>{t(lang, "playNow")}</span>
        </button>

        <button className="btn-secondary" onClick={() => setModal("version")}>
          {t(lang, "version")}
        </button>

        <button className="btn-secondary" onClick={() => setModal("settings")}>
          {t(lang, "settings")}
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

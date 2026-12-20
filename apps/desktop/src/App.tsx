import { useCallback, useEffect, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import backdropTutien from "./assets/backdrop-tutien.png";
import is7mcLogo from "./assets/is7mc-logo.png";
import { launcherApi } from "./api";
import { AccountModal } from "./components/AccountModal";
import { ErrorModal } from "./components/ErrorModal";
import { PlayerHead } from "./components/PlayerHead";
import { SettingsModal } from "./components/SettingsModal";
import { ShowcaseDeck } from "./components/ShowcaseDeck";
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

const HERO_WORDS_VI = ["chinh phục", "sinh tồn", "tu tiên", "đột phá"] as const;
const HERO_WORDS_EN = ["conquer", "survive", "cultivate", "ascend"] as const;

function BlurWord({ word }: { word: string }) {
  return (
    <span className="blur-word">
      {word.split("").map((char, i) => (
        <span
          key={`${word}-${i}`}
          className="blur-letter"
          style={{
            animationDelay: `${i * 36}ms`,
            minWidth: char === " " ? "0.28em" : undefined,
          }}
        >
          {char === " " ? "\u00A0" : char}
        </span>
      ))}
    </span>
  );
}

export function App() {
  const [snapshot, setSnapshot] = useState<LauncherSnapshot | null>(null);
  const [versions, setVersions] = useState<CatalogEntry[]>([]);
  const [modal, setModal] = useState<"none" | "version" | "settings" | "account">("none");
  const [error, setError] = useState<LauncherError | null>(null);
  const [busyPlay, setBusyPlay] = useState(false);
  const [copiedIp, setCopiedIp] = useState(false);
  const [wordIndex, setWordIndex] = useState(0);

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

  useEffect(() => {
    const reduced =
      typeof window !== "undefined" &&
      window.matchMedia?.("(prefers-reduced-motion: reduce)").matches;
    if (reduced) return;

    const timer = window.setInterval(() => {
      setWordIndex((prev) => (prev + 1) % HERO_WORDS_VI.length);
    }, 2800);
    return () => window.clearInterval(timer);
  }, []);

  const lang: Language = snapshot?.settings.language ?? "vi";
  const words = lang === "en" ? HERO_WORDS_EN : HERO_WORDS_VI;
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
      window.setTimeout(() => setCopiedIp(false), 1800);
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
  const runtimeBadge =
    activeProfile?.engine === "native"
      ? "PIN 26.4.1"
      : runtimes.length > 0
        ? `JAVA ${[...new Set(runtimes.map((r) => r.major_version))].sort((a, b) => a - b).join(" & ")}`
        : lang === "vi"
          ? "THIẾU JAVA"
          : "NO JAVA";

  const engineLabel = activeProfile
    ? activeProfile.engine === "native"
      ? `Native · ${activeProfile.target_version}`
      : `Classic · ${activeProfile.target_version}`
    : "—";

  const flavorShort =
    activeProfile?.engine === "native"
      ? "Horizon Rust"
      : activeProfile?.flavor === "optimized-fabric"
        ? "Fabric"
        : "Vanilla";

  return (
    <div className="app-shell">
      {/* ── Architectural Obsidian Backdrop (Website-IS7MC) ── */}
      <div className="backdrop-layers" aria-hidden="true">
        <img src={backdropTutien} alt="" className="backdrop-img" />
        <div className="backdrop-ambient" />
        <div className="backdrop-scrim" />
        <div className="compute-grid">
          {Array.from({ length: 8 }).map((_, i) => (
            <span
              key={`h-${i}`}
              className="grid-line-h"
              style={{ top: `${12.5 * (i + 1)}%` }}
            />
          ))}
          {Array.from({ length: 12 }).map((_, i) => (
            <span
              key={`v-${i}`}
              className="grid-line-v"
              style={{ left: `${8.33 * (i + 1)}%` }}
            />
          ))}
        </div>
      </div>

      {/* ── Slim 46px Frameless Title Bar ── */}
      <header className="topbar">
        <div className="topbar-brand" data-tauri-drag-region>
          <img src={is7mcLogo} alt="IS7MC" className="brand-logo-img" />
          <span className="brand-wordmark">IS7MC</span>
          <span className="version-pill">v{snapshot?.launcher_version ?? "0.1.0"}</span>
        </div>

        <div className="topbar-drag" data-tauri-drag-region />

        <div className="topbar-right">
          <button
            type="button"
            className="account-btn"
            onClick={() => setModal("account")}
            aria-label={activeAccount ? activeAccount.display_name : t(lang, "noAccount")}
          >
            <PlayerHead name={activeAccount?.display_name ?? null} size={24} />
            <span className="account-name">
              {activeAccount ? activeAccount.display_name : t(lang, "noAccount")}
            </span>
            {activeAccount && (
              <span className={`account-kind-dot ${activeAccount.kind}`} aria-hidden="true" />
            )}
            <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.2" aria-hidden="true">
              <polyline points="6 9 12 15 18 9" />
            </svg>
          </button>

          <div className="win-controls">
            <button
              type="button"
              className="win-btn"
              aria-label="Minimize"
              onClick={() => void getCurrentWindow().minimize()}
            >
              <svg width="11" height="11" viewBox="0 0 12 12" fill="none" stroke="currentColor" strokeWidth="1.3">
                <line x1="1.5" y1="6" x2="10.5" y2="6" />
              </svg>
            </button>
            <button
              type="button"
              className="win-btn"
              aria-label="Maximize"
              onClick={() => void getCurrentWindow().toggleMaximize()}
            >
              <svg width="10" height="10" viewBox="0 0 12 12" fill="none" stroke="currentColor" strokeWidth="1.25">
                <rect x="1.5" y="1.5" width="9" height="9" rx="1" />
              </svg>
            </button>
            <button
              type="button"
              className="win-btn close"
              aria-label="Close"
              onClick={() => void getCurrentWindow().close()}
            >
              <svg width="11" height="11" viewBox="0 0 12 12" fill="none" stroke="currentColor" strokeWidth="1.35">
                <line x1="2" y1="2" x2="10" y2="10" />
                <line x1="10" y1="2" x2="2" y2="10" />
              </svg>
            </button>
          </div>
        </div>
      </header>

      {/* ── Main Split Hero (Matching Website-IS7MC) ── */}
      <main className="hero-stage">
        <div className="hero-grid">
          {/* Left Column */}
          <section className="hero-left">
            <div className="eyebrow hero-rise">
              <span className="eyebrow-line" aria-hidden="true" />
              <span>IS7MC NETWORK // JAVA CLIENT 1.21.4+</span>
            </div>

            <div className="hero-rise" style={{ animationDelay: "0.08s" }}>
              <h1 className="hero-heading">IS7MC CLIENT</h1>
            </div>

            <div className="hero-divider hero-line" style={{ animationDelay: "0.18s" }} aria-hidden="true" />

            <div className="hero-rise hero-sub-wrap" style={{ animationDelay: "0.24s" }}>
              <p className="hero-sub">
                {lang === "vi" ? "NƠI ĐỂ " : "BUILT TO "}
                <BlurWord word={words[wordIndex]} />
              </p>
            </div>

            {/* Primary 3-Action Row: iOS Play + Version + Icon-Only Settings */}
            <div className="hero-actions hero-rise" style={{ animationDelay: "0.32s" }}>
              <button
                type="button"
                className="btn-ios-play"
                onClick={() => void handlePlay()}
                disabled={busyPlay || !activeProfile}
              >
                <span className="btn-shimmer" aria-hidden="true" />
                <svg className="btn-ios-play-icon" width="18" height="18" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
                  <path d="M7.5 4.8a1.5 1.5 0 0 1 2.26-1.29l10.2 6.2a1.5 1.5 0 0 1 0 2.58l-10.2 6.2A1.5 1.5 0 0 1 7.5 17.2V4.8Z" />
                </svg>
                <span className="btn-ios-play-label">{t(lang, "playNow")}</span>
              </button>

              <button
                type="button"
                className="btn-ios-version"
                onClick={() => setModal("version")}
                aria-label={t(lang, "version")}
              >
                <svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.9" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
                  <polygon points="12 2 2 7 12 12 22 7 12 2" />
                  <polyline points="2 17 12 22 22 17" />
                  <polyline points="2 12 12 17 22 12" />
                </svg>
                <span className="btn-ios-version-stack">
                  <span className="btn-ios-version-title">{t(lang, "version")}</span>
                  <span className="btn-ios-version-sub">{engineLabel}</span>
                </span>
              </button>

              <button
                type="button"
                className="btn-ios-settings"
                onClick={() => setModal("settings")}
                aria-label={t(lang, "settings")}
                title={t(lang, "settings")}
              >
                <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.85" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
                  <circle cx="12" cy="12" r="3.2" />
                  <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09a1.65 1.65 0 0 0-1-1.51 1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09a1.65 1.65 0 0 0 1.51-1 1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c0 .66.39 1.26 1 1.51.3.13.63.2.96.2H21a2 2 0 1 1 0 4h-.09c-.66 0-1.26.39-1.51 1z" />
                </svg>
              </button>
            </div>

            <div className="hero-micro-meta hero-rise" style={{ animationDelay: "0.4s" }}>
              <span className="micro-ip-pill">
                <span className={`micro-dot ${statusState}`} aria-hidden="true" />
                {status?.host ?? "play.is7mc.net"}
              </span>
              <span>{flavorShort}</span>
              <span className="micro-sep" aria-hidden="true">•</span>
              <span>
                {activeProfile
                  ? `${activeProfile.render_distance} chunks · ${activeProfile.max_fps === 0 ? "∞ FPS" : `${activeProfile.max_fps} FPS`}`
                  : "—"}
              </span>
            </div>
          </section>

          {/* Right Column: Elevated Glass Showcase Deck */}
          <section className="hero-right">
            <ShowcaseDeck serverStatus={status} lang={lang} />
          </section>
        </div>

        {/* ── Bottom 3-Column Telemetry Bar (100% Real Data) ── */}
        <footer className="telemetry-bar hero-rise" style={{ animationDelay: "0.42s" }}>
          {/* 01 // Server Address */}
          <button
            type="button"
            className="telemetry-cell interactive"
            onClick={() => void handleCopyIp()}
            aria-label={lang === "vi" ? "Sao chép IP máy chủ IS7MC" : "Copy IS7MC server IP"}
          >
            <div className="telemetry-left">
              <span className="telemetry-icon amber" aria-hidden="true">
                <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.9">
                  <rect x="2" y="3" width="20" height="7" rx="1.5" />
                  <rect x="2" y="14" width="20" height="7" rx="1.5" />
                  <line x1="6" y1="6.5" x2="6.01" y2="6.5" />
                  <line x1="6" y1="17.5" x2="6.01" y2="17.5" />
                </svg>
              </span>
              <div className="telemetry-copy">
                <span className="telemetry-kicker">
                  01 // {lang === "vi" ? "ĐỊA CHỈ MÁY CHỦ" : "SERVER ADDRESS"}
                </span>
                <span className="telemetry-value amber">{status?.host ?? "play.is7mc.net"}</span>
              </div>
            </div>
            <span className={`telemetry-chip amber ${copiedIp ? "copied" : ""}`}>
              {copiedIp
                ? lang === "vi"
                  ? "ĐÃ CHÉP"
                  : "COPIED"
                : lang === "vi"
                  ? "CHÉP IP"
                  : "COPY IP"}
            </span>
          </button>

          {/* 02 // Active Engine & Version */}
          <div className="telemetry-cell">
            <div className="telemetry-left">
              <span className="telemetry-icon cyan" aria-hidden="true">
                <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.9">
                  <path d="M12 2L2 7l10 5 10-5-10-5z" />
                  <path d="M2 17l10 5 10-5" />
                  <path d="M2 12l10 5 10-5" />
                </svg>
              </span>
              <div className="telemetry-copy">
                <span className="telemetry-kicker">
                  02 // {lang === "vi" ? "ENGINE & PHIÊN BẢN" : "ENGINE & VERSION"}
                </span>
                <span className="telemetry-value">
                  {engineLabel} <small>{flavorShort}</small>
                </span>
              </div>
            </div>
            <button
              type="button"
              className="telemetry-chip cyan action"
              onClick={() => setModal("version")}
            >
              {lang === "vi" ? "ĐỔI" : "CHANGE"}
            </button>
          </div>

          {/* 03 // Live Status & Runtime */}
          <div className="telemetry-cell">
            <div className="telemetry-left">
              <span className={`telemetry-icon status-${statusState}`} aria-hidden="true">
                <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.9">
                  <polyline points="22 12 18 12 15 21 9 3 6 12 2 12" />
                </svg>
              </span>
              <div className="telemetry-copy">
                <span className="telemetry-kicker">
                  03 // {lang === "vi" ? "TRẠNG THÁI" : "STATUS"}
                </span>
                <span className={`telemetry-value status-${statusState}`}>
                  {statusLabel.toUpperCase()}
                  {statusState === "online" && status?.latency_ms != null
                    ? ` · ${status.latency_ms}ms`
                    : ""}
                </span>
              </div>
            </div>
            <div className="telemetry-right-group">
              <span className="telemetry-chip gold">{runtimeBadge}</span>
              <button
                type="button"
                className="telemetry-refresh-btn"
                title={t(lang, "refresh")}
                aria-label={t(lang, "refresh")}
                onClick={() => void handleRefreshStatus()}
              >
                <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.1">
                  <polyline points="23 4 23 10 17 10" />
                  <path d="M20.49 15a9 9 0 1 1-2.12-9.36L23 10" />
                </svg>
              </button>
            </div>
          </div>
        </footer>
      </main>

      {/* ── Modals ── */}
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
          onRecommendAi={() => launcherApi.recommendAiSettings(activeProfile.profile_id)}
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

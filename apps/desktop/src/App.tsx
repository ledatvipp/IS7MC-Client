import { useCallback, useEffect, useRef, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import backdropTutien from "./assets/backdrop-tutien.jpg";
import is7mcLogo from "./assets/is7mc-logo.png";
import { launcherApi } from "./api";
import { AccountModal } from "./components/AccountModal";
import { ErrorModal } from "./components/ErrorModal";
import { NewsOverlay } from "./components/NewsOverlay";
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
  PvpPresetId,
  UpdateOffer,
} from "./types";

const HERO_WORDS_VI = ["sinh tồn", "chơi cùng bạn bè", "xây đảo trời", "so tài PvP"] as const;
const HERO_WORDS_EN = ["survive", "play with friends", "build sky islands", "fight PvP"] as const;

function BlurWord({ word, exiting }: { word: string; exiting: boolean }) {
  return (
    <span className={`blur-word ${exiting ? "exiting" : ""}`}>
      {word.split("").map((char, i) => (
        <span
          key={`${word}-${i}`}
          className="blur-letter"
          style={{
            animationDelay: `${i * 38}ms`,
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
  const [modal, setModal] = useState<"none" | "version" | "settings" | "account" | "news">("none");
  const [error, setError] = useState<LauncherError | null>(null);
  const [busyPlay, setBusyPlay] = useState(false);
  const [copiedIp, setCopiedIp] = useState(false);
  const [wordIndex, setWordIndex] = useState(0);
  const [wordExiting, setWordExiting] = useState(false);
  const [updateOffer, setUpdateOffer] = useState<UpdateOffer | null>(null);
  const [checkingUpdate, setCheckingUpdate] = useState(false);
  const [applyingUpdate, setApplyingUpdate] = useState(false);
  const [updateStatusNote, setUpdateStatusNote] = useState<string | null>(null);
  const [updateIsError, setUpdateIsError] = useState(false);
  const [authShakeKey, setAuthShakeKey] = useState(0);
  const [authShaking, setAuthShaking] = useState(false);
  const [isHidden, setIsHidden] = useState(
    () => typeof document !== "undefined" && document.visibilityState === "hidden",
  );
  const copyIpTimerRef = useRef<number | null>(null);
  const snapshotInFlightRef = useRef(false);

  const loadAll = useCallback(async () => {
    const [snap, vers] = await Promise.all([
      launcherApi.getSnapshot(),
      launcherApi.listVersions(),
    ]);
    setSnapshot(snap);
    setVersions(vers);
  }, []);

  useEffect(() => {
    if (typeof document === "undefined") return;
    const onVisibility = () => setIsHidden(document.visibilityState === "hidden");
    document.addEventListener("visibilitychange", onVisibility);
    return () => {
      document.removeEventListener("visibilitychange", onVisibility);
      if (copyIpTimerRef.current !== null) {
        window.clearTimeout(copyIpTimerRef.current);
        copyIpTimerRef.current = null;
      }
    };
  }, []);

  useEffect(() => {
    const startTs = performance.now();
    let dismissed = false;
    let removeTimer: number | undefined;
    let dismissTimer: number | undefined;
    let step2Timer: number | undefined;
    let step3Timer: number | undefined;
    let readyTimer: number | undefined;
    const reduced =
      typeof window !== "undefined" &&
      window.matchMedia?.("(prefers-reduced-motion: reduce)").matches;

    const setPreloaderProgress = (ratio: number, statusText: string) => {
      const fill = document.getElementById("boot-preloader-fill");
      if (fill) fill.style.transform = `scaleX(${Math.min(1, Math.max(0, ratio))})`;
      const statusEl = document.getElementById("boot-preloader-status");
      if (statusEl) statusEl.textContent = statusText;
    };

    const dismissPreloader = () => {
      if (dismissed) return;
      dismissed = true;
      const el = document.getElementById("boot-preloader");
      if (!el) return;
      el.classList.add("is-ready");
      removeTimer = window.setTimeout(() => {
        el.remove();
      }, reduced ? 0 : 420);
    };

    const scheduleDismiss = () => {
      const elapsed = performance.now() - startTs;
      const readyAt = reduced ? 0 : 1850;
      const minMs = reduced ? 0 : 2450;
      readyTimer = window.setTimeout(() => {
        setPreloaderProgress(1, "IS7MC NETWORK // SẴN SÀNG");
      }, Math.max(0, readyAt - elapsed));
      dismissTimer = window.setTimeout(dismissPreloader, Math.max(0, minMs - elapsed));
    };

    step2Timer = window.setTimeout(() => {
      setPreloaderProgress(0.56, "IS7MC NETWORK // ĐANG TẢI CẤU HÌNH...");
    }, reduced ? 0 : 580);
    step3Timer = window.setTimeout(() => {
      setPreloaderProgress(0.82, "IS7MC NETWORK // ĐANG ĐỒNG BỘ TÀI NGUYÊN...");
    }, reduced ? 0 : 1250);
    const safetyTimer = window.setTimeout(dismissPreloader, 4500);

    void loadAll().finally(scheduleDismiss);

    let disposed = false;
    let unlisten: (() => void) | undefined;
    void launcherApi
      .onEvent((ev) => {
        if (disposed) return;
        if (ev.error) setError(ev.error);
        if (!ev.terminal && ev.state !== "playing") {
          setSnapshot((prev) =>
            prev ? { ...prev, active_operation: ev } : prev,
          );
          return;
        }
        if (snapshotInFlightRef.current) return;
        snapshotInFlightRef.current = true;
        void launcherApi
          .getSnapshot()
          .then((fresh) => {
            if (!disposed) setSnapshot(fresh);
          })
          .finally(() => {
            snapshotInFlightRef.current = false;
          });
      })
      .then((fn) => {
        if (disposed) {
          fn();
        } else {
          unlisten = fn;
        }
      });
    void launcherApi
      .getServerStatus(true)
      .then((status) => {
        if (!disposed) {
          setSnapshot((prev) => (prev ? { ...prev, server_status: status } : prev));
        }
      })
      .catch(() => {});
    // Defer background GitHub update check so initial startup render stays instant.
    const updateTimer = window.setTimeout(() => {
      void launcherApi
        .checkUpdate()
        .then((offer) => {
          if (!disposed) setUpdateOffer(offer);
        })
        .catch(() => {});
    }, 1200);

    return () => {
      disposed = true;
      if (unlisten) unlisten();
      window.clearTimeout(safetyTimer);
      window.clearTimeout(updateTimer);
      if (step2Timer !== undefined) window.clearTimeout(step2Timer);
      if (step3Timer !== undefined) window.clearTimeout(step3Timer);
      if (readyTimer !== undefined) window.clearTimeout(readyTimer);
      if (dismissTimer !== undefined) window.clearTimeout(dismissTimer);
      if (removeTimer !== undefined) window.clearTimeout(removeTimer);
    };
  }, [loadAll]);

  useEffect(() => {
    if (!authShaking) return;
    const timer = window.setTimeout(() => setAuthShaking(false), 1200);
    return () => window.clearTimeout(timer);
  }, [authShaking, authShakeKey]);

  const uiPaused = isHidden || Boolean(snapshot?.running_session_id);

  useEffect(() => {
    if (modal !== "none" || uiPaused) return;
    const reduced =
      typeof window !== "undefined" &&
      window.matchMedia?.("(prefers-reduced-motion: reduce)").matches;
    if (reduced) return;

    let fadeTimer: number | undefined;
    const interval = window.setInterval(() => {
      setWordExiting(true);
      fadeTimer = window.setTimeout(() => {
        setWordIndex((prev) => (prev + 1) % HERO_WORDS_VI.length);
        setWordExiting(false);
      }, 240);
    }, 2800);
    return () => {
      window.clearInterval(interval);
      if (fadeTimer !== undefined) window.clearTimeout(fadeTimer);
    };
  }, [modal, uiPaused]);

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
    fabricChannel: "stable" | "latest",
    pvpPreset: PvpPresetId,
  ) => {
    await handleSaveProfile({
      engine,
      target_version: version,
      flavor,
      fabric_channel: fabricChannel,
      pvp_preset: pvpPreset,
    });
  };

  const handleRefreshVersions = async (includeSnapshots: boolean, forceRefresh: boolean) => {
    const fresh = await launcherApi.listVersions(undefined, includeSnapshots, forceRefresh);
    setVersions(fresh);
    return fresh;
  };

  const handlePlay = async () => {
    if (!activeProfile || busyPlay) return;
    if (!activeAccount) {
      setAuthShakeKey((k) => k + 1);
      setAuthShaking(true);
      return;
    }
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

  const handleCopyIp = async () => {
    const host = snapshot?.server_status.host ?? "is7mc.net";
    try {
      await navigator.clipboard.writeText(host);
      setCopiedIp(true);
      if (copyIpTimerRef.current !== null) {
        window.clearTimeout(copyIpTimerRef.current);
      }
      copyIpTimerRef.current = window.setTimeout(() => {
        setCopiedIp(false);
        copyIpTimerRef.current = null;
      }, 1800);
    } catch {
      // Clipboard may be restricted in headless test environments.
    }
  };

  const currentVersion = snapshot?.launcher_version ?? "0.10.1";
  const hasUpdate = Boolean(updateOffer?.available && updateOffer.target_version);

  const handleCheckUpdate = useCallback(
    async (silent = false): Promise<UpdateOffer> => {
      if (!silent) {
        setCheckingUpdate(true);
        setUpdateIsError(false);
      }
      try {
        const offer = await launcherApi.checkUpdate();
        setUpdateOffer(offer);
        if (!silent) {
          setUpdateStatusNote(
            offer.available && offer.target_version
              ? lang === "vi"
                ? `Có bản mới từ GitHub: v${offer.target_version} (${offer.channel})`
                : `GitHub update available: v${offer.target_version} (${offer.channel})`
              : lang === "vi"
                ? `Đang dùng bản mới nhất v${offer.current_version} (${offer.channel})`
                : `Up to date: v${offer.current_version} (${offer.channel})`,
          );
        }
        return offer;
      } catch (err) {
        if (!silent) {
          setUpdateIsError(true);
          setUpdateStatusNote(
            lang === "vi"
              ? "Không thể kết nối GitHub Releases để kiểm tra cập nhật."
              : "Could not reach GitHub Releases to check for updates.",
          );
        }
        throw err;
      } finally {
        if (!silent) setCheckingUpdate(false);
      }
    },
    [lang],
  );

  const handleApplyUpdate = useCallback(
    async (offer: UpdateOffer): Promise<void> => {
      setApplyingUpdate(true);
      setUpdateIsError(false);
      setUpdateStatusNote(null);
      try {
        await launcherApi.applyLauncherUpdate(offer);
        setUpdateStatusNote(
          lang === "vi"
            ? "Đã tải, xác thực SHA-256 và đang khởi động lại launcher..."
            : "Verified SHA-256 and restarting updated launcher...",
        );
      } catch (err) {
        setUpdateIsError(true);
        setUpdateStatusNote(
          lang === "vi"
            ? "Cập nhật tự động thất bại — hãy kiểm tra SHA-256 hoặc tải từ GitHub."
            : "Auto-update failed — please verify SHA-256 or download from GitHub.",
        );
        throw err;
      } finally {
        setApplyingUpdate(false);
      }
    },
    [lang],
  );

  const handleSpotlight = (e: React.MouseEvent<HTMLElement>) => {
    const rect = e.currentTarget.getBoundingClientRect();
    e.currentTarget.style.setProperty("--mx", `${e.clientX - rect.left}px`);
    e.currentTarget.style.setProperty("--my", `${e.clientY - rect.top}px`);
  };

  const status = snapshot?.server_status;
  const runtimes = snapshot?.detected_runtimes ?? [];

  const engineLabel = activeProfile
    ? activeProfile.engine === "native"
      ? `Native · ${activeProfile.target_version}`
      : `Classic · ${activeProfile.target_version}`
    : "—";

  const flavorShort =
    activeProfile?.engine === "native"
      ? "IS7 Horizon"
      : activeProfile?.flavor === "optimized-fabric"
        ? "Fabric"
        : "Vanilla";

  return (
    <div className={`app-shell ${uiPaused ? "app-paused" : ""}`}>
      {/* ── Architectural Obsidian Backdrop (Website-IS7MC) ── */}
      <div className="backdrop-layers" aria-hidden="true">
        <img src={backdropTutien} alt="" className="backdrop-img" decoding="async" />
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

      {/* ── Slim 50px Frameless Title Bar with Centered Dynamic Island IGN ── */}
      <header className="topbar">
        <div className="topbar-brand" data-tauri-drag-region>
          <img src={is7mcLogo} alt="IS7MC" className="brand-logo-img" decoding="async" />
          <span className="brand-wordmark">IS7MC</span>
          <button
            type="button"
            className={`version-pill-btn ${hasUpdate ? "is-update-ready" : ""}`}
            onClick={() => setModal("news")}
            title={
              hasUpdate
                ? lang === "vi"
                  ? `Có bản cập nhật mới v${updateOffer?.target_version} — nhấn để xem & cập nhật`
                  : `Update v${updateOffer?.target_version} available — click to view & update`
                : lang === "vi"
                  ? "Xem tin tức & changelog"
                  : "View news & changelog"
            }
            aria-label={
              hasUpdate
                ? `v${currentVersion} → v${updateOffer?.target_version} — ${lang === "vi" ? "Cập nhật mới" : "Update available"}`
                : `v${currentVersion} — ${lang === "vi" ? "Tin tức & Changelog" : "News & Changelog"}`
            }
          >
            {hasUpdate ? (
              <>
                <span className="version-pill-sheen" aria-hidden="true" />
                <span className="version-pill-icon" aria-hidden="true">
                  <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.6" strokeLinecap="round" strokeLinejoin="round">
                    <path d="M12 3v12" />
                    <path d="m7 10 5 5 5-5" />
                    <path d="M5 20h14" />
                  </svg>
                </span>
                <span className="version-pill-copy">
                  <span className="version-pill-title">{lang === "vi" ? "CẬP NHẬT" : "UPDATE"}</span>
                  <span className="version-pill-delta">
                    {`v${currentVersion} → v${updateOffer?.target_version}`}
                  </span>
                </span>
              </>
            ) : (
              <>
                <span className="version-pill-dot" aria-hidden="true" />
                <span>{`v${currentVersion}`}</span>
                <span className="version-pill-tag">{lang === "vi" ? "TIN TỨC" : "NEWS"}</span>
              </>
            )}
          </button>
        </div>

        <div className="topbar-drag" data-tauri-drag-region />

        {/* Centered iPhone Dynamic Island Player Pill */}
        <div className="dynamic-island-wrap">
          <button
            key={authShakeKey > 0 ? `island-${authShakeKey}` : "island"}
            type="button"
            className={`dynamic-island ${activeAccount ? activeAccount.kind : "guest"} ${authShaking ? "shake-alert" : ""}`}
            onClick={() => {
              setAuthShaking(false);
              setModal("account");
            }}
            aria-label={activeAccount ? activeAccount.display_name : t(lang, "noAccount")}
          >
            <span className="di-avatar-wrap">
              <span className="di-avatar-ring">
                <PlayerHead name={activeAccount?.display_name ?? null} size={32} />
              </span>
              <span
                className={`di-live-pip ${activeAccount ? activeAccount.kind : authShaking ? "alert" : "guest"}`}
                aria-hidden="true"
              />
            </span>
            <span className="di-meta">
              <span className="di-eyebrow">
                {activeAccount
                  ? lang === "vi"
                    ? "NGƯỜI CHƠI"
                    : "PLAYER"
                  : authShaking
                    ? lang === "vi"
                      ? "CẦN ĐĂNG NHẬP"
                      : "SIGN IN REQUIRED"
                    : lang === "vi"
                      ? "TÀI KHOẢN"
                      : "ACCOUNT"}
              </span>
              <span className="di-name">
                {activeAccount
                  ? activeAccount.display_name
                  : authShaking
                    ? lang === "vi"
                      ? "Chọn tài khoản!"
                      : "Pick an account!"
                    : t(lang, "noAccount")}
              </span>
            </span>
            <span className="di-trail">
              <span
                className={`di-badge ${activeAccount ? activeAccount.kind : authShaking ? "alert" : "guest"}`}
              >
                {activeAccount
                  ? activeAccount.kind === "microsoft"
                    ? "MS"
                    : "OFFLINE"
                  : lang === "vi"
                    ? "ĐĂNG NHẬP"
                    : "SIGN IN"}
              </span>
              <span className="di-chevron-pill" aria-hidden="true">
                <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.4">
                  <polyline points="6 9 12 15 18 9" />
                </svg>
              </span>
            </span>
          </button>
        </div>

        <div className="topbar-right">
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
              <span>IS7MC NETWORK // LAUNCHER</span>
            </div>

            <div className="hero-rise" style={{ animationDelay: "0.07s" }}>
              <h1 className="hero-heading">IS7MC LAUNCHER</h1>
            </div>

            <div className="hero-divider hero-line" style={{ animationDelay: "0.16s" }} aria-hidden="true" />

            <div className="hero-rise hero-sub-wrap" style={{ animationDelay: "0.22s" }}>
              <p className="hero-sub">
                {lang === "vi" ? "NƠI ĐỂ " : "BUILT TO "}
                <BlurWord word={words[wordIndex]} exiting={wordExiting} />
              </p>
            </div>

            {/* Primary Actions: Play + Version (Settings & Folder moved to bottom-right dock) */}
            <div className="hero-actions hero-rise" style={{ animationDelay: "0.3s" }}>
              <button
                key={authShakeKey > 0 ? `play-${authShakeKey}` : "play"}
                type="button"
                className={`btn-ios-play ${snapshot?.running_session_id ? "playing" : ""} ${authShaking ? "shake-alert" : ""}`}
                onClick={() =>
                  snapshot?.running_session_id
                    ? void launcherApi.stopGame(snapshot.running_session_id, true).then(loadAll)
                    : void handlePlay()
                }
                disabled={busyPlay || !activeProfile}
              >
                <span className="btn-shimmer" aria-hidden="true" />
                {snapshot?.running_session_id ? (
                  <>
                    <svg className="btn-ios-play-icon" width="18" height="18" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
                      <rect x="6" y="6" width="12" height="12" rx="2" />
                    </svg>
                    <span className="btn-ios-play-label">{t(lang, "stopGame")}</span>
                  </>
                ) : (
                  <>
                    <svg className="btn-ios-play-icon" width="20" height="20" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
                      <path d="M7.5 4.8a1.5 1.5 0 0 1 2.26-1.29l10.2 6.2a1.5 1.5 0 0 1 0 2.58l-10.2 6.2A1.5 1.5 0 0 1 7.5 17.2V4.8Z" />
                    </svg>
                    <span className="btn-ios-play-label">{t(lang, "playNow")}</span>
                  </>
                )}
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
            </div>

            {/* Upgraded 4-Stage Smooth Launch Progress Dock */}
            {snapshot?.active_operation &&
              !snapshot.active_operation.terminal &&
              snapshot.active_operation.state !== "playing" &&
              (() => {
                const op = snapshot.active_operation;
                const isNative = activeProfile?.engine === "native";
                const stages = isNative
                  ? [
                      { id: "java", label: "Java 25" },
                      { id: "files", label: "26.4.1" },
                      { id: "prep", label: t(lang, "stageHorizon") },
                      { id: "launch", label: t(lang, "stageLaunch") },
                    ]
                  : [
                      { id: "files", label: t(lang, "stageFiles") },
                      { id: "mods", label: t(lang, "stageMods") },
                      { id: "java", label: t(lang, "stageJava") },
                      { id: "launch", label: t(lang, "stageLaunch") },
                    ];
                const stageIndex = isNative
                  ? op.phase === "downloading_java"
                    ? 0
                    : op.phase === "downloading_client" ||
                        op.phase === "downloading_server" ||
                        op.phase === "downloading_libraries" ||
                        op.phase === "downloading_assets"
                      ? 1
                      : op.phase === "preparing_horizon"
                        ? 2
                        : op.phase === "launching"
                          ? 3
                          : 0
                  : op.phase === "downloading_mods"
                    ? 1
                    : op.phase === "downloading_java"
                      ? 2
                      : op.phase === "launching"
                        ? 3
                        : 0;
                const indeterminate =
                  op.phase === "preparing" ||
                  op.phase === "downloading_manifest" ||
                  op.phase === "resolving_fabric" ||
                  op.phase === "launching";
                const total = Math.max(1, op.bytes_total);
                const frac = Math.min(1, Math.max(0, op.bytes_received / total));
                const pct = Math.round(frac * 100);
                return (
                  <div className="op-progress-wrap" role="status" aria-live="polite">
                    <div className="op-progress-top">
                      <div className="op-progress-status">
                        <span className="op-pulse-dot" aria-hidden="true" />
                        <span className="op-progress-label">{t(lang, op.message_key)}</span>
                      </div>
                      <div className="op-progress-right">
                        {!indeterminate && (
                          <span className="op-progress-metric">
                            {pct}%
                            {op.bytes_total > 1 ? ` · ${op.bytes_received}/${op.bytes_total}` : ""}
                          </span>
                        )}
                        <button
                          type="button"
                          className="op-cancel-btn"
                          onClick={() => void launcherApi.cancelOperation(op.operation_id)}
                        >
                          {t(lang, "cancel")}
                        </button>
                      </div>
                    </div>
                    <div className="op-progress-track">
                      <div
                        className={`op-progress-fill ${indeterminate ? "indeterminate" : ""}`}
                        style={
                          indeterminate
                            ? undefined
                            : { transform: `scaleX(${Math.max(0.03, frac)})` }
                        }
                      />
                    </div>
                    <div className="op-stages" aria-hidden="true">
                      {stages.map((st, idx) => (
                        <span
                          key={st.id}
                          className={`op-stage ${
                            idx < stageIndex ? "done" : idx === stageIndex ? "active" : ""
                          }`}
                        >
                          <span className="op-stage-dot" />
                          {st.label}
                        </span>
                      ))}
                    </div>
                  </div>
                );
              })()}
          </section>

          {/* Right Column: Collapsible IS7MC Server Promo Banner */}
          <section className="hero-right">
            <ShowcaseDeck
              serverStatus={status}
              lang={lang}
              pausedExternally={modal !== "none" || uiPaused}
              onCopyIp={() => void handleCopyIp()}
              onOpenExternal={(url) => void launcherApi.openExternalUrl(url)}
            />
          </section>
        </div>

        {/* ── Bottom Dock: Compact 01/02 Telemetry Bar + Settings & Folder Utilities ── */}
        <footer className="bottom-dock hero-rise" style={{ animationDelay: "0.38s" }}>
          <div className="telemetry-bar">
            {/* 01 // Server Address */}
            <button
              type="button"
              className="telemetry-cell solar-spotlight-card interactive"
              onClick={() => void handleCopyIp()}
              onMouseMove={handleSpotlight}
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
                  <span className="telemetry-value amber">{status?.host ?? "is7mc.net"}</span>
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
            <div className="telemetry-cell solar-spotlight-card" onMouseMove={handleSpotlight}>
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
          </div>

          <div className="bottom-utility-actions">
            <button
              type="button"
              className="bottom-util-btn"
              onClick={() => setModal("settings")}
              aria-label={t(lang, "settings")}
              title={t(lang, "settings")}
            >
              <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.85" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
                <circle cx="12" cy="12" r="3.2" />
                <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09a1.65 1.65 0 0 0-1-1.51 1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09a1.65 1.65 0 0 0 1.51-1 1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c0 .66.39 1.26 1 1.51.3.13.63.2.96.2H21a2 2 0 1 1 0 4h-.09c-.66 0-1.26.39-1.51 1z" />
              </svg>
            </button>

            <button
              type="button"
              className="bottom-util-btn folder"
              onClick={() => void launcherApi.openInstanceFolder(activeProfile?.profile_id)}
              aria-label={t(lang, "openFolder")}
              title={t(lang, "openFolder")}
            >
              <svg width="21" height="21" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.85" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
                <path d="M3 7.5a2 2 0 0 1 2-2h4.2l2 2.2H19a2 2 0 0 1 2 2v7.8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7.5Z" />
              </svg>
            </button>
          </div>
        </footer>
      </main>

      {/* ── Modals & News Overlay ── */}
      {modal === "news" && (
        <NewsOverlay
          lang={lang}
          currentVersion={currentVersion}
          updateOffer={updateOffer}
          checkingUpdate={checkingUpdate}
          applyingUpdate={applyingUpdate}
          updateStatusNote={updateStatusNote}
          updateIsError={updateIsError}
          onFetchFeed={() => launcherApi.getNewsFeed()}
          onCheckUpdate={() => handleCheckUpdate(false)}
          onApplyUpdate={(offer) => handleApplyUpdate(offer)}
          onOpenExternal={(url) => launcherApi.openExternalUrl(url)}
          onClose={() => setModal("none")}
        />
      )}

      {modal === "version" && activeProfile && (
        <VersionModal
          lang={lang}
          profile={activeProfile}
          versions={versions}
          onRefreshVersions={handleRefreshVersions}
          onApply={handleApplyVersion}
          onClose={() => setModal("none")}
        />
      )}

      {modal === "account" && snapshot && (
        <AccountModal
          lang={lang}
          accounts={snapshot.accounts}
          activeAccountId={snapshot.settings.active_account_id}
          msClientId={snapshot.settings.ms_client_id}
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
          onStartMicrosoftBrowser={() => launcherApi.beginMicrosoftBrowserLogin()}
          onStartMicrosoftDevice={() => launcherApi.beginMicrosoftLogin()}
          onPollMicrosoft={(opId) => launcherApi.pollMicrosoftLogin(opId)}
          onCancelMicrosoft={(opId) => launcherApi.cancelMicrosoftLogin(opId)}
          onSaveMsClientId={async (cid) => {
            const s = await launcherApi.setMsClientId(cid);
            setSnapshot((prev) => (prev ? { ...prev, settings: s } : prev));
          }}
          onOpenExternal={(url) => launcherApi.openExternalUrl(url)}
          onMicrosoftComplete={loadAll}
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
          currentVersion={currentVersion}
          updateOffer={updateOffer}
          checkingUpdate={checkingUpdate}
          applyingUpdate={applyingUpdate}
          updateStatusNote={updateStatusNote}
          updateIsError={updateIsError}
          onCheckUpdate={() => handleCheckUpdate(false)}
          onApplyUpdate={(offer) => handleApplyUpdate(offer)}
          onOpenExternal={(url) => launcherApi.openExternalUrl(url)}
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
          onOpenExternal={(url) => launcherApi.openExternalUrl(url)}
          onClose={() => setError(null)}
        />
      )}
    </div>
  );
}

export default App;

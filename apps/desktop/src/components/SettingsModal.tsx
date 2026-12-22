import { useEffect, useState } from "react";
import { t } from "../i18n";
import { PVP_MODULES, PVP_PRESETS, defaultModulesForPreset } from "../pvpCatalog";
import type {
  AiPresetOption,
  AiTuneRecommendation,
  CacheCleanupResult,
  CachePreview,
  DetectedRuntime,
  DiagnosticsExportResult,
  GraphicsPreset,
  Language,
  LauncherProfile,
  ProfilePatch,
  PvpPresetId,
  UpdateOffer,
} from "../types";
import { UpdateActionButton } from "./UpdateActionButton";

interface SettingsModalProps {
  lang: Language;
  profile: LauncherProfile;
  dataDrive: string;
  runtimes: DetectedRuntime[];
  officialDetected: boolean;
  officialVersions: string[];
  onSaveProfile: (patch: ProfilePatch) => Promise<void>;
  onRecommendAi: () => Promise<AiTuneRecommendation>;
  onChangeLanguage: (lang: Language) => Promise<void>;
  onOpenAccount: () => void;
  onRepair: () => Promise<string>;
  onCachePreview: () => Promise<CachePreview>;
  onCacheClean: (previewId: string) => Promise<CacheCleanupResult>;
  onExportDiag: (consent: boolean) => Promise<DiagnosticsExportResult>;
  currentVersion?: string;
  updateOffer?: UpdateOffer | null;
  checkingUpdate?: boolean;
  applyingUpdate?: boolean;
  updateStatusNote?: string | null;
  updateIsError?: boolean;
  onCheckUpdate: () => Promise<UpdateOffer>;
  onApplyUpdate?: (offer: UpdateOffer) => Promise<void>;
  onOpenExternal?: (url: string) => Promise<void>;
  onClose: () => void;
}

function fmtGfx(lang: Language, g?: GraphicsPreset): string {
  if (!g) return "—";
  if (g === "high") return t(lang, "gfxHigh");
  if (g === "balanced") return t(lang, "gfxBalanced");
  if (g === "low") return t(lang, "gfxLow");
  return t(lang, "gfxAuto");
}

function fmtFps(fps?: number): string {
  if (fps === undefined) return "—";
  return fps === 0 ? "∞ FPS" : `${fps} FPS`;
}

function fmtRam(ram?: number | null): string {
  if (ram == null) return "Auto";
  return `${Math.round(ram / 1024)} GB`;
}

function fmtJvm(preset?: string): string {
  if (!preset) return "—";
  if (preset === "high-throughput") return "Fast GC";
  if (preset === "low-memory") return "Low RAM";
  if (preset === "safe") return "Safe";
  return "Balanced";
}

function computeHardwareGrade(cpu?: number, gpu?: number, ram?: number): { grade: string; cls: string } {
  const vals = [cpu, gpu, ram].filter((v): v is number => typeof v === "number");
  if (vals.length === 0) return { grade: "B", cls: "tier-b" };
  const avg = vals.reduce((a, b) => a + b, 0) / vals.length;
  if (avg >= 82) return { grade: "S", cls: "tier-s" };
  if (avg >= 66) return { grade: "A", cls: "tier-a" };
  if (avg >= 48) return { grade: "B", cls: "tier-b" };
  return { grade: "C", cls: "tier-c" };
}

function presetCategoryTag(lang: Language, id: string): string {
  if (id === "max-quality") return lang === "vi" ? "ĐỒ HỌA" : "VISUALS";
  if (id === "pvp-fps") return "PVP · FPS";
  return lang === "vi" ? "CÂN BẰNG" : "BALANCED";
}

export function SettingsModal({
  lang,
  profile,
  dataDrive,
  runtimes,
  officialDetected,
  officialVersions,
  onSaveProfile,
  onRecommendAi,
  onChangeLanguage,
  onOpenAccount,
  onRepair,
  onCachePreview,
  onCacheClean,
  onExportDiag,
  currentVersion = "0.10.1",
  updateOffer: controlledOffer,
  checkingUpdate: controlledChecking,
  applyingUpdate: controlledApplying,
  updateStatusNote: controlledNote,
  updateIsError: controlledError,
  onCheckUpdate,
  onApplyUpdate,
  onOpenExternal,
  onClose,
}: SettingsModalProps) {
  const [tab, setTab] = useState<"basic" | "pvp" | "advanced">("basic");
  const [graphics, setGraphics] = useState<GraphicsPreset>(profile.graphics_preset);
  const [maxFps, setMaxFps] = useState<number>(profile.max_fps);
  const [renderDist, setRenderDist] = useState<number>(profile.render_distance);
  const [ramMib, setRamMib] = useState<number | null>(profile.ram_mib);
  const [gpuBackend, setGpuBackend] = useState<string>(profile.gpu_backend ?? "auto");
  const [jvmPreset, setJvmPreset] = useState<string>(profile.jvm_preset ?? "balanced");
  const [pvpPreset, setPvpPreset] = useState<PvpPresetId>(
    (profile.pvp_preset as PvpPresetId) ?? "fps-boost",
  );
  const [pvpModules, setPvpModules] = useState<string[]>(() =>
    profile.pvp_modules && profile.pvp_modules.length > 0
      ? profile.pvp_modules
      : defaultModulesForPreset((profile.pvp_preset as PvpPresetId) ?? "fps-boost"),
  );
  const [consent, setConsent] = useState(false);
  const [preview, setPreview] = useState<CachePreview | null>(null);
  const [statusNote, setStatusNote] = useState<string | null>(null);
  const [localOffer, setLocalOffer] = useState<UpdateOffer | null>(null);
  const [localChecking, setLocalChecking] = useState(false);
  const [localApplying, setLocalApplying] = useState(false);
  const [localUpdateNote, setLocalUpdateNote] = useState<string | null>(null);
  const [localUpdateError, setLocalUpdateError] = useState(false);

  const isUpdateControlled = controlledOffer !== undefined;
  const effectiveOffer = isUpdateControlled ? controlledOffer : localOffer;
  const effectiveChecking = controlledChecking ?? localChecking;
  const effectiveApplying = controlledApplying ?? localApplying;
  const effectiveUpdateNote = controlledNote !== undefined ? controlledNote : localUpdateNote;
  const effectiveUpdateError = controlledError ?? localUpdateError;

  const [aiBusy, setAiBusy] = useState(false);
  const [aiRec, setAiRec] = useState<AiTuneRecommendation | null>(null);
  const [selectedPresetId, setSelectedPresetId] = useState<string>("balanced-generous");
  const [aiNotice, setAiNotice] = useState<string | null>(null);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onClose]);

  const handleSave = async () => {
    await onSaveProfile({
      graphics_preset: graphics,
      max_fps: maxFps,
      render_distance: renderDist,
      ram_mib: ramMib,
      gpu_backend: gpuBackend,
      jvm_preset: jvmPreset,
      pvp_preset: pvpPreset,
      pvp_modules: pvpModules,
    });
    onClose();
  };

  const handlePickPvpPreset = (nextPreset: PvpPresetId) => {
    setPvpPreset(nextPreset);
    setPvpModules(defaultModulesForPreset(nextPreset));
  };

  const handleTogglePvpModule = (moduleId: string) => {
    setPvpModules((prev) =>
      prev.includes(moduleId) ? prev.filter((id) => id !== moduleId) : [...prev, moduleId],
    );
  };

  const handleRunAiTune = async () => {
    setAiBusy(true);
    setAiNotice(null);
    try {
      const rec = await onRecommendAi();
      setAiRec(rec);
      setSelectedPresetId(rec.presets?.[0]?.id ?? "balanced-generous");
    } catch {
      setAiNotice(
        lang === "vi"
          ? "Không thể đọc thông số phần cứng lúc này."
          : "Could not inspect hardware specifications.",
      );
    } finally {
      setAiBusy(false);
    }
  };

  const activePresetPatch: ProfilePatch | null = (() => {
    if (!aiRec) return null;
    const found: AiPresetOption | undefined = aiRec.presets?.find(
      (p) => p.id === selectedPresetId,
    );
    return found?.patch ?? aiRec.recommended;
  })();

  const aiGrade = aiRec
    ? computeHardwareGrade(aiRec.cpu_score, aiRec.gpu_score, aiRec.ram_score)
    : null;

  const bottleneckKey: "cpu" | "gpu" | "ram" | null = (() => {
    if (!aiRec) return null;
    const c = aiRec.cpu_score;
    const g = aiRec.gpu_score;
    const r = aiRec.ram_score;
    if (c == null || g == null || r == null) return null;
    if (g <= c && g <= r) return "gpu";
    if (r <= c) return "ram";
    return "cpu";
  })();

  const matchesCurrentPreset = (() => {
    if (!activePresetPatch) return false;
    const gfxSame =
      !activePresetPatch.graphics_preset || activePresetPatch.graphics_preset === graphics;
    const rdSame =
      activePresetPatch.render_distance === undefined ||
      activePresetPatch.render_distance === renderDist;
    const fpsSame =
      activePresetPatch.max_fps === undefined || activePresetPatch.max_fps === maxFps;
    const ramSame =
      activePresetPatch.ram_mib === undefined || activePresetPatch.ram_mib === ramMib;
    const jvmSame =
      profile.engine !== "classic" ||
      !activePresetPatch.jvm_preset ||
      activePresetPatch.jvm_preset === jvmPreset;
    return gfxSame && rdSame && fpsSame && ramSame && jvmSame;
  })();

  const applyPatchToForm = (patch: ProfilePatch) => {
    if (patch.graphics_preset) setGraphics(patch.graphics_preset);
    if (patch.max_fps !== undefined) setMaxFps(patch.max_fps);
    if (patch.render_distance !== undefined) setRenderDist(patch.render_distance);
    if (patch.ram_mib !== undefined) setRamMib(patch.ram_mib);
    if (patch.gpu_backend) setGpuBackend(patch.gpu_backend);
    if (patch.jvm_preset) setJvmPreset(patch.jvm_preset);
  };

  const handleApplyAi = () => {
    if (!activePresetPatch) return;
    applyPatchToForm(activePresetPatch);
    setAiNotice(t(lang, "aiTuneApplied"));
  };

  const handleApplyAndSaveAi = async () => {
    if (!activePresetPatch) return;
    applyPatchToForm(activePresetPatch);
    await onSaveProfile({
      graphics_preset: activePresetPatch.graphics_preset ?? graphics,
      max_fps: activePresetPatch.max_fps ?? maxFps,
      render_distance: activePresetPatch.render_distance ?? renderDist,
      ram_mib:
        activePresetPatch.ram_mib !== undefined ? activePresetPatch.ram_mib : ramMib,
      gpu_backend: activePresetPatch.gpu_backend ?? gpuBackend,
      jvm_preset: activePresetPatch.jvm_preset ?? jvmPreset,
    });
    setAiNotice(t(lang, "aiTuneSaved"));
  };

  const handleResetVanilla = () => {
    setGraphics("high");
    setMaxFps(120);
    setRenderDist(12);
    setRamMib(null);
    setGpuBackend("auto");
    setJvmPreset("balanced");
    setAiNotice(t(lang, "aiTuneResetDone"));
  };

  return (
    <div
      className="modal-backdrop"
      role="dialog"
      aria-modal="true"
      aria-label={t(lang, "settings")}
      onClick={onClose}
    >
      <div className="modal-card wide" onClick={(e) => e.stopPropagation()}>
        <div className="modal-top-accent" aria-hidden="true" />
        <div className="modal-header">
          <div>
            <span className="modal-kicker">01 // LAUNCHER CONFIG</span>
            <h2 className="modal-title">{t(lang, "settings")}</h2>
            <p className="modal-subtitle">
              {lang === "vi"
                ? "Mặc định giữ nguyên chuẩn Minecraft. Dùng AI Điều chỉnh để phân tích CPU/GPU/RAM."
                : "Keeps standard Minecraft defaults. Use AI Auto-Tune to inspect CPU/GPU/RAM."}
            </p>
          </div>
          <button type="button" className="modal-close" onClick={onClose} aria-label={t(lang, "close")}>
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.1">
              <line x1="18" y1="6" x2="6" y2="18" />
              <line x1="6" y1="6" x2="18" y2="18" />
            </svg>
          </button>
        </div>

        <div className="modal-tabs" role="tablist">
          <button
            type="button"
            role="tab"
            aria-selected={tab === "basic"}
            className={`tab-btn ${tab === "basic" ? "active" : ""}`}
            onClick={() => setTab("basic")}
          >
            {t(lang, "tabBasic")}
          </button>
          <button
            type="button"
            role="tab"
            aria-selected={tab === "pvp"}
            className={`tab-btn ${tab === "pvp" ? "active" : ""}`}
            onClick={() => setTab("pvp")}
          >
            {t(lang, "tabPvp")}
          </button>
          <button
            type="button"
            role="tab"
            aria-selected={tab === "advanced"}
            className={`tab-btn ${tab === "advanced" ? "active" : ""}`}
            onClick={() => setTab("advanced")}
          >
            {t(lang, "tabAdvanced")}
          </button>
        </div>

        <div className="modal-body" style={{ paddingTop: 12, paddingBottom: 12 }}>
          {tab === "basic" ? (
            <div>
              {/* ── AI Hardware Tuner v3 Card ── */}
              <div className={`ai-tuner-card ${aiBusy ? "scanning" : ""} ${aiRec ? "has-result" : ""}`}>
                <div className="ai-tuner-accent" aria-hidden="true" />
                <div className="ai-tuner-head">
                  <div className="ai-tuner-info">
                    <span className={`ai-tuner-icon ${aiBusy ? "spin-pulse" : ""}`} aria-hidden="true">
                      <svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
                        <rect x="4" y="4" width="16" height="16" rx="3" />
                        <rect x="9" y="9" width="6" height="6" rx="1" />
                        <line x1="9" y1="1" x2="9" y2="4" />
                        <line x1="15" y1="1" x2="15" y2="4" />
                        <line x1="9" y1="20" x2="9" y2="23" />
                        <line x1="15" y1="20" x2="15" y2="23" />
                        <line x1="20" y1="9" x2="23" y2="9" />
                        <line x1="20" y1="15" x2="23" y2="15" />
                        <line x1="1" y1="9" x2="4" y2="9" />
                        <line x1="1" y1="15" x2="4" y2="15" />
                      </svg>
                    </span>
                    <div className="ai-tuner-title-wrap">
                      <div className="ai-tuner-title-row">
                        <span className="ai-tuner-title">{t(lang, "aiTuneTitle")}</span>
                        {aiRec && aiGrade && (
                          <span className={`ai-tier-pill ${aiGrade.cls}`}>
                            <span className="ai-grade-badge">{aiGrade.grade}</span>
                            <span>{lang === "vi" ? aiRec.tier_label_vi : aiRec.tier_label_en}</span>
                          </span>
                        )}
                      </div>
                      <div className="ai-tuner-desc">{t(lang, "aiTuneDesc")}</div>
                    </div>
                  </div>

                  <button
                    type="button"
                    className={`btn-ai-tune ${aiRec ? "is-rescan" : ""}`}
                    onClick={() => void handleRunAiTune()}
                    disabled={aiBusy}
                  >
                    <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.2" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
                      <path d="M21 12a9 9 0 1 1-2.64-6.36" />
                      <polyline points="21 3 21 9 15 9" />
                    </svg>
                    <span>
                      {aiBusy
                        ? t(lang, "aiTuneLoading")
                        : aiRec
                          ? lang === "vi"
                            ? "Quét lại"
                            : "Rescan"
                          : t(lang, "aiTuneTitle")}
                    </span>
                  </button>
                </div>

                {aiRec && (
                  <div className="ai-tuner-result">
                    {/* Unified Hardware Telemetry Cards + Inline Score Bars */}
                    <div className="ai-hw-grid">
                      {(
                        [
                          {
                            key: "cpu" as const,
                            label: "CPU",
                            color: "amber",
                            value: aiRec.hardware.cpu_name,
                            sub: `${aiRec.hardware.cpu_cores}C / ${aiRec.hardware.cpu_logical}T${
                              aiRec.hardware.cpu_max_mhz
                                ? ` · ${(aiRec.hardware.cpu_max_mhz / 1000).toFixed(1)}GHz`
                                : ""
                            }`,
                            score: aiRec.cpu_score,
                            icon: (
                              <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
                                <rect x="6" y="6" width="12" height="12" rx="1.5" />
                                <line x1="9" y1="2" x2="9" y2="6" />
                                <line x1="15" y1="2" x2="15" y2="6" />
                                <line x1="9" y1="18" x2="9" y2="22" />
                                <line x1="15" y1="18" x2="15" y2="22" />
                              </svg>
                            ),
                          },
                          {
                            key: "gpu" as const,
                            label: "GPU",
                            color: "cyan",
                            value: aiRec.hardware.gpu_name,
                            sub: `${
                              aiRec.hardware.gpu_vram_mib
                                ? `${(aiRec.hardware.gpu_vram_mib / 1024).toFixed(1)} GB VRAM`
                                : "Shared"
                            }${
                              aiRec.hardware.display_refresh_hz
                                ? ` · ${aiRec.hardware.display_refresh_hz}Hz`
                                : ""
                            }`,
                            score: aiRec.gpu_score,
                            icon: (
                              <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
                                <rect x="2" y="5" width="20" height="13" rx="2" />
                                <circle cx="9" cy="11.5" r="2.5" />
                                <circle cx="16" cy="11.5" r="2.5" />
                              </svg>
                            ),
                          },
                          {
                            key: "ram" as const,
                            label: "RAM",
                            color: "emerald",
                            value: `${Math.round(aiRec.hardware.total_ram_mib / 1024)} GiB`,
                            sub:
                              aiRec.hardware.available_ram_mib != null
                                ? lang === "vi"
                                  ? `Trống ~${Math.round(aiRec.hardware.available_ram_mib / 1024)} GiB`
                                  : `Free ~${Math.round(aiRec.hardware.available_ram_mib / 1024)} GiB`
                                : lang === "vi"
                                  ? "Bộ nhớ vật lý"
                                  : "Physical memory",
                            score: aiRec.ram_score,
                            icon: (
                              <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
                                <rect x="2" y="7" width="20" height="9" rx="1.5" />
                                <line x1="6" y1="16" x2="6" y2="19" />
                                <line x1="10" y1="16" x2="10" y2="19" />
                                <line x1="14" y1="16" x2="14" y2="19" />
                                <line x1="18" y1="16" x2="18" y2="19" />
                              </svg>
                            ),
                          },
                        ] as const
                      ).map((hw) => {
                        const isLimiter = bottleneckKey === hw.key;
                        return (
                          <div
                            key={hw.key}
                            className={`ai-hw-card ${hw.color} ${isLimiter ? "is-bottleneck" : ""}`}
                          >
                            <div className="ai-hw-top">
                              <span className={`ai-hw-k ${hw.color}`}>
                                {hw.icon}
                                {hw.label}
                              </span>
                              <div className="ai-hw-badges">
                                {isLimiter && (
                                  <span className="ai-limit-badge">
                                    {lang === "vi" ? "Giới hạn" : "Limiter"}
                                  </span>
                                )}
                                {hw.score != null && (
                                  <span className="ai-hw-score">
                                    {hw.score}
                                    <small>/100</small>
                                  </span>
                                )}
                              </div>
                            </div>
                            <span className="ai-hw-v" title={hw.value}>
                              {hw.value}
                            </span>
                            <span className="ai-hw-sub">{hw.sub}</span>
                            {hw.score != null && (
                              <div className="ai-hw-bar">
                                <div
                                  className={`ai-score-fill ${hw.color}`}
                                  style={{ width: `${Math.min(100, Math.max(0, hw.score))}%` }}
                                />
                              </div>
                            )}
                          </div>
                        );
                      })}
                    </div>

                    {/* Diagnosis Callout */}
                    {(aiRec.bottleneck_vi || aiRec.bottleneck_en) && (
                      <div className="ai-diag-banner">
                        <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.1" aria-hidden="true">
                          <circle cx="12" cy="12" r="9" />
                          <line x1="12" y1="8" x2="12" y2="12" />
                          <circle cx="12" cy="16" r="0.8" fill="currentColor" />
                        </svg>
                        <span>
                          {lang === "vi" ? aiRec.bottleneck_vi : aiRec.bottleneck_en}
                        </span>
                      </div>
                    )}

                    {/* 3 Tailored Presets */}
                    {aiRec.presets && aiRec.presets.length > 0 && (
                      <div className="ai-presets-grid" role="tablist" aria-label="AI Presets">
                        {aiRec.presets.map((preset) => {
                          const active = preset.id === selectedPresetId;
                          const rd = preset.patch.render_distance ?? renderDist;
                          const fps = fmtFps(preset.patch.max_fps ?? maxFps).replace(" FPS", "");
                          const ram = fmtRam(
                            preset.patch.ram_mib !== undefined ? preset.patch.ram_mib : ramMib,
                          );
                          return (
                            <button
                              key={preset.id}
                              type="button"
                              role="tab"
                              aria-selected={active}
                              className={`ai-preset-card ${active ? "active" : ""}`}
                              onClick={() => setSelectedPresetId(preset.id)}
                            >
                              <div className="ai-preset-top">
                                <span className={`ai-preset-tag tag-${preset.id}`}>
                                  {presetCategoryTag(lang, preset.id)}
                                </span>
                                <span className={`ai-preset-dot ${active ? "on" : ""}`} aria-hidden="true" />
                              </div>
                              <span className="ai-preset-name">
                                {lang === "vi" ? preset.label_vi : preset.label_en}
                              </span>
                              <span className="ai-preset-desc">
                                {lang === "vi" ? preset.desc_vi : preset.desc_en}
                              </span>
                              <span className="ai-preset-specs">
                                {rd}c · {fps} FPS · {ram}
                              </span>
                            </button>
                          );
                        })}
                      </div>
                    )}

                    {/* Side-by-side Before -> After Diff Grid */}
                    {activePresetPatch && (
                      <div
                        className={`ai-diff-grid ${profile.engine === "classic" && activePresetPatch.jvm_preset ? "cols-5" : "cols-4"}`}
                      >
                        {(
                          [
                            {
                              label: lang === "vi" ? "Đồ họa" : "Graphics",
                              before: fmtGfx(lang, graphics),
                              after: fmtGfx(lang, activePresetPatch.graphics_preset),
                              changed:
                                Boolean(activePresetPatch.graphics_preset) &&
                                activePresetPatch.graphics_preset !== graphics,
                            },
                            {
                              label: lang === "vi" ? "Tầm nhìn" : "Chunks",
                              before: `${renderDist}c`,
                              after: `${activePresetPatch.render_distance ?? renderDist}c`,
                              changed:
                                activePresetPatch.render_distance !== undefined &&
                                activePresetPatch.render_distance !== renderDist,
                            },
                            {
                              label: "FPS",
                              before: fmtFps(maxFps).replace(" FPS", ""),
                              after: fmtFps(activePresetPatch.max_fps ?? maxFps).replace(" FPS", ""),
                              changed:
                                activePresetPatch.max_fps !== undefined &&
                                activePresetPatch.max_fps !== maxFps,
                            },
                            {
                              label: "RAM",
                              before: fmtRam(ramMib),
                              after: fmtRam(
                                activePresetPatch.ram_mib !== undefined
                                  ? activePresetPatch.ram_mib
                                  : ramMib,
                              ),
                              changed:
                                activePresetPatch.ram_mib !== undefined &&
                                activePresetPatch.ram_mib !== ramMib,
                            },
                            ...(profile.engine === "classic" && activePresetPatch.jvm_preset
                              ? [
                                  {
                                    label: "JVM GC",
                                    before: fmtJvm(jvmPreset),
                                    after: fmtJvm(activePresetPatch.jvm_preset),
                                    changed: activePresetPatch.jvm_preset !== jvmPreset,
                                  },
                                ]
                              : []),
                          ] as const
                        ).map((m) => (
                          <div key={m.label} className={`ai-diff-cell ${m.changed ? "changed" : ""}`}>
                            <span className="ai-diff-label">{m.label}</span>
                            <span className="ai-diff-values">
                              {m.changed ? (
                                <>
                                  <s className="ai-diff-old">{m.before}</s>
                                  <span className="ai-diff-arrow" aria-hidden="true">→</span>
                                  <em className="ai-diff-new">{m.after}</em>
                                </>
                              ) : (
                                <em className="ai-diff-same">{m.after}</em>
                              )}
                            </span>
                          </div>
                        ))}
                      </div>
                    )}

                    <div className="ai-tuner-actions">
                      <span className={`ai-match-tag ${matchesCurrentPreset ? "matched" : ""}`}>
                        {matchesCurrentPreset
                          ? lang === "vi"
                            ? "✓ Đã khớp cấu hình hiện tại"
                            : "✓ Matches current config"
                          : lang === "vi"
                            ? "Xem trước thay đổi trước khi lưu"
                            : "Preview changes before saving"}
                      </span>
                      <div className="ai-tuner-action-btns">
                        <button type="button" className="btn-ghost" onClick={handleApplyAi}>
                          {t(lang, "aiTuneApply")}
                        </button>
                        <button
                          type="button"
                          className="btn-primary sm"
                          onClick={() => void handleApplyAndSaveAi()}
                        >
                          {t(lang, "aiTuneApplySave")}
                        </button>
                      </div>
                    </div>
                  </div>
                )}

                {aiNotice && <div className="inline-note success ai-notice">{aiNotice}</div>}
              </div>

              <div className="setting-row">
                <span className="setting-index">01</span>
                <div>
                  <div className="setting-label">{t(lang, "graphics")}</div>
                </div>
                <div className="pill-group">
                  {(
                    [
                      ["auto", t(lang, "gfxAuto")],
                      ["low", t(lang, "gfxLow")],
                      ["balanced", t(lang, "gfxBalanced")],
                      ["high", t(lang, "gfxHigh")],
                    ] as const
                  ).map(([val, label]) => (
                    <button
                      type="button"
                      key={val}
                      className={`pill-btn ${graphics === val ? "active" : ""}`}
                      onClick={() => setGraphics(val)}
                    >
                      {label}
                    </button>
                  ))}
                </div>
              </div>

              <div className="setting-row">
                <span className="setting-index">02</span>
                <div>
                  <div className="setting-label">{t(lang, "maxFps")}</div>
                </div>
                <div className="pill-group">
                  {[
                    [30, "30"],
                    [60, "60"],
                    [120, "120"],
                    [144, "144"],
                    [0, "∞"],
                  ].map(([val, label]) => (
                    <button
                      type="button"
                      key={String(val)}
                      className={`pill-btn ${maxFps === val ? "active" : ""}`}
                      onClick={() => setMaxFps(Number(val))}
                    >
                      {label}
                    </button>
                  ))}
                </div>
              </div>

              <div className="setting-row">
                <span className="setting-index">03</span>
                <div>
                  <div className="setting-label">{t(lang, "ram")}</div>
                </div>
                <div className="pill-group">
                  {(
                    [
                      [null, t(lang, "ramAuto")],
                      [2048, "2 GB"],
                      [4096, "4 GB"],
                      [6144, "6 GB"],
                      [8192, "8 GB"],
                    ] as const
                  ).map(([val, label]) => (
                    <button
                      type="button"
                      key={String(val)}
                      className={`pill-btn ${ramMib === val ? "active" : ""}`}
                      onClick={() => setRamMib(val)}
                    >
                      {label}
                    </button>
                  ))}
                </div>
              </div>

              <div className="setting-row">
                <span className="setting-index">04</span>
                <div>
                  <div className="setting-label">{t(lang, "renderDistance")}</div>
                </div>
                <div className="range-wrap">
                  <input
                    className="range-input"
                    type="range"
                    min={4}
                    max={32}
                    value={renderDist}
                    onChange={(e) => setRenderDist(Number(e.target.value))}
                  />
                  <span className="range-value">{renderDist} chunks</span>
                </div>
              </div>

              <div className="setting-row">
                <span className="setting-index">05</span>
                <div>
                  <div className="setting-label">{t(lang, "language")}</div>
                </div>
                <div className="pill-group">
                  <button
                    type="button"
                    className={`pill-btn ${lang === "vi" ? "active" : ""}`}
                    onClick={() => void onChangeLanguage("vi")}
                  >
                    Tiếng Việt
                  </button>
                  <button
                    type="button"
                    className={`pill-btn ${lang === "en" ? "active" : ""}`}
                    onClick={() => void onChangeLanguage("en")}
                  >
                    English
                  </button>
                </div>
              </div>

              <div className="setting-row">
                <span className="setting-index">06</span>
                <div>
                  <div className="setting-label">{t(lang, "account")}</div>
                  <div className="setting-desc">Microsoft OAuth &amp; Offline profiles</div>
                </div>
                <button
                  type="button"
                  className="btn-ghost"
                  onClick={() => {
                    onClose();
                    onOpenAccount();
                  }}
                >
                  {lang === "vi" ? "Quản lý" : "Manage"}
                </button>
              </div>
            </div>
          ) : tab === "pvp" ? (
            <div className="pvp-tab-wrap">
              <div className="pvp-banner">
                <div className="pvp-banner-copy">
                  <div className="pvp-banner-title-row">
                    <span className="pvp-banner-title">
                      {profile.engine === "native"
                        ? lang === "vi"
                          ? "IS7 Horizon · Port 1:1 Rust Native"
                          : "IS7 Horizon · 1:1 Rust Native Port"
                        : lang === "vi"
                          ? "Java Fabric · Tự động đồng bộ Modrinth (SHA-1)"
                          : "Java Fabric · Auto-synced Modrinth Stack (SHA-1)"}
                    </span>
                    <span className="pvp-safe-badge">
                      {lang === "vi" ? "Sạch Anti-Cheat (GrimAC Safe)" : "Anti-Cheat Safe"}
                    </span>
                  </div>
                  <div className="pvp-banner-sub">
                    {profile.engine === "native"
                      ? lang === "vi"
                        ? `Đang bật ${pvpModules.length}/${PVP_MODULES.length} module · Phím tắt: R-Shift (Sửa HUD) · C (Zoom) · G (Fullbright)`
                        : `${pvpModules.length}/${PVP_MODULES.length} modules enabled · Hotkeys: R-Shift (HUD Editor) · C (Zoom) · G (Fullbright)`
                      : lang === "vi"
                        ? `Đang bật ${pvpModules.length}/${PVP_MODULES.length} module · Lưu vào hồ sơ & tự cài khi chọn loader Fabric tối ưu`
                        : `${pvpModules.length}/${PVP_MODULES.length} modules enabled · Auto-installed on Optimized Fabric`}
                  </div>
                </div>
              </div>

              <div className="pvp-presets-row" role="tablist" aria-label="PvP Presets">
                {PVP_PRESETS.map((preset) => {
                  const active = pvpPreset === preset.id;
                  return (
                    <button
                      key={preset.id}
                      type="button"
                      role="tab"
                      aria-selected={active}
                      className={`pvp-preset-card ${active ? "active" : ""}`}
                      onClick={() => handlePickPvpPreset(preset.id)}
                    >
                      <div className="pvp-preset-top">
                        <span className="pvp-preset-tag">
                          {lang === "vi" ? preset.tagVi : preset.tagEn}
                        </span>
                        <span className="pvp-preset-count">
                          {profile.engine === "native"
                            ? `${preset.modules.length}`
                            : preset.fabricCount}
                        </span>
                      </div>
                      <span className="pvp-preset-name">
                        {lang === "vi" ? preset.labelVi : preset.labelEn}
                      </span>
                      <span className="pvp-preset-desc">
                        {lang === "vi" ? preset.descVi : preset.descEn}
                      </span>
                    </button>
                  );
                })}
              </div>

              {(
                [
                  ["fps", lang === "vi" ? "01 // BOOST FPS & HIỆU NĂNG" : "01 // FPS & PERFORMANCE"],
                  ["pvp", lang === "vi" ? "02 // PVP HUD & CHIẾN ĐẤU" : "02 // PVP HUD & COMBAT"],
                  ["qol", lang === "vi" ? "03 // TIỆN ÍCH & HÌNH ẢNH" : "03 // UTILITIES & VISUALS"],
                ] as const
              ).map(([groupKey, groupTitle]) => (
                <div key={groupKey} className="pvp-group">
                  <div className="pvp-group-label">{groupTitle}</div>
                  <div className="pvp-modules-grid">
                    {PVP_MODULES.filter((m) => m.group === groupKey).map((mod) => {
                      const on = pvpModules.includes(mod.id);
                      const native = profile.engine === "native" ? mod.native : undefined;
                      const mappedLabel =
                        profile.engine === "native" ? mod.rustLabel : mod.fabricLabel;
                      return (
                        <button
                          key={mod.id}
                          type="button"
                          role="switch"
                          aria-checked={on}
                          className={`pvp-mod-card ${on ? "on" : ""}`}
                          onClick={() => handleTogglePvpModule(mod.id)}
                        >
                          <div className="pvp-mod-head">
                            <span className="pvp-mod-name">
                              {lang === "vi" ? (native?.nameVi ?? mod.nameVi) : (native?.nameEn ?? mod.nameEn)}
                              {mod.keybindHint && (
                                <kbd className="pvp-kbd">{mod.keybindHint}</kbd>
                              )}
                            </span>
                            <span className={`pvp-switch-pill ${on ? "on" : ""}`} aria-hidden="true">
                              <span className="pvp-switch-knob" />
                            </span>
                          </div>
                          <span className="pvp-mod-desc">
                            {lang === "vi" ? (native?.descVi ?? mod.descVi) : (native?.descEn ?? mod.descEn)}
                          </span>
                          <span className="pvp-mod-origin">{mappedLabel}</span>
                        </button>
                      );
                    })}
                  </div>
                </div>
              ))}
            </div>
          ) : (
            <div>
              <div className="setting-row">
                <span className="setting-index">01</span>
                <div>
                  <div className="setting-label">{t(lang, "gpuBackend")}</div>
                </div>
                <div className="pill-group">
                  {["auto", "vulkan", "dx12", "opengl"].map((val) => (
                    <button
                      type="button"
                      key={val}
                      className={`pill-btn ${gpuBackend === val ? "active" : ""}`}
                      onClick={() => setGpuBackend(val)}
                    >
                      {val.toUpperCase()}
                    </button>
                  ))}
                </div>
              </div>

              {profile.engine === "classic" && (
                <div className="setting-row">
                  <span className="setting-index">02</span>
                  <div>
                    <div className="setting-label">{t(lang, "jvmPreset")}</div>
                  </div>
                  <div className="pill-group">
                    {[
                      ["safe", "Safe"],
                      ["balanced", "Balanced"],
                      ["low-memory", "Low RAM"],
                      ["high-throughput", "Fast GC"],
                    ].map(([val, label]) => (
                      <button
                        type="button"
                        key={val}
                        className={`pill-btn ${jvmPreset === val ? "active" : ""}`}
                        onClick={() => setJvmPreset(val)}
                      >
                        {label}
                      </button>
                    ))}
                  </div>
                </div>
              )}

              <div className="setting-row">
                <span className="setting-index">03</span>
                <div>
                  <div className="setting-label">{lang === "vi" ? "Hệ thống & Runtime" : "System & Runtime"}</div>
                  <div className="setting-desc">
                    {t(lang, "dataDriveNote")}: {dataDrive} · {t(lang, "javaDetected")}:{" "}
                    {runtimes.length > 0
                      ? runtimes.map((r) => `Java ${r.major_version}`).join(", ")
                      : t(lang, "noneDetected")}
                    {" · "}.minecraft:{" "}
                    {officialDetected ? `${officialVersions.length} version` : t(lang, "noneDetected")}
                  </div>
                </div>
                <span />
              </div>

              <div className="setting-row">
                <span className="setting-index">04</span>
                <div>
                  <div className="setting-label">
                    {lang === "vi" ? "Cập nhật Launcher" : "Launcher Update"}
                  </div>
                </div>
                <div className="setting-update-slot">
                  <UpdateActionButton
                    variant="settings"
                    lang={lang}
                    currentVersion={currentVersion}
                    offer={effectiveOffer}
                    checking={effectiveChecking}
                    applying={effectiveApplying}
                    statusNote={effectiveUpdateNote}
                    isError={effectiveUpdateError}
                    onCheck={() => {
                      if (isUpdateControlled) {
                        void onCheckUpdate().catch(() => {});
                        return;
                      }
                      setLocalChecking(true);
                      setLocalUpdateError(false);
                      void onCheckUpdate()
                        .then((u) => {
                          setLocalOffer(u);
                          setLocalUpdateNote(
                            u.available && u.target_version
                              ? lang === "vi"
                                ? `Có bản mới từ GitHub: v${u.target_version} (${u.channel})`
                                : `GitHub update available: v${u.target_version} (${u.channel})`
                              : lang === "vi"
                                ? `Đang dùng bản mới nhất v${u.current_version} (${u.channel})`
                                : `Up to date: v${u.current_version} (${u.channel})`,
                          );
                        })
                        .catch(() => {
                          setLocalUpdateError(true);
                          setLocalUpdateNote(
                            lang === "vi"
                              ? "Không thể kết nối GitHub Releases để kiểm tra cập nhật."
                              : "Could not reach GitHub Releases to check for updates.",
                          );
                        })
                        .finally(() => setLocalChecking(false));
                    }}
                    onApply={() => {
                      if (!effectiveOffer || !onApplyUpdate) return;
                      if (isUpdateControlled) {
                        void onApplyUpdate(effectiveOffer).catch(() => {});
                        return;
                      }
                      setLocalApplying(true);
                      setLocalUpdateError(false);
                      void onApplyUpdate(effectiveOffer)
                        .then(() => {
                          setLocalUpdateNote(
                            lang === "vi"
                              ? "Đã xác thực SHA-256, đang khởi động lại launcher..."
                              : "Verified SHA-256, restarting updated launcher...",
                          );
                        })
                        .catch(() => {
                          setLocalUpdateError(true);
                          setLocalUpdateNote(
                            lang === "vi"
                              ? "Cập nhật tự động thất bại — hãy thử tải từ GitHub."
                              : "Auto-update failed — please download from GitHub.",
                          );
                        })
                        .finally(() => setLocalApplying(false));
                    }}
                    onOpenExternal={onOpenExternal}
                  />
                </div>
              </div>

              <div className="setting-row">
                <span className="setting-index">05</span>
                <div>
                  <div className="setting-label">{lang === "vi" ? "Bảo trì" : "Maintenance"}</div>
                </div>
                <div className="action-wrap">
                  <button
                    type="button"
                    className="btn-ghost"
                    onClick={async () => setStatusNote(await onRepair())}
                  >
                    {t(lang, "repairGame")}
                  </button>
                  <button
                    type="button"
                    className="btn-ghost"
                    onClick={async () => {
                      const p = await onCachePreview();
                      setPreview(p);
                      setStatusNote(
                        `${p.file_count} files · ${p.reclaimable_bytes} B (saves kept: ${p.excluded_saves_count})`,
                      );
                    }}
                  >
                    {t(lang, "cachePreview")}
                  </button>
                  {preview && (
                    <button
                      type="button"
                      className="btn-ghost"
                      onClick={async () => {
                        const r = await onCacheClean(preview.preview_id);
                        setPreview(null);
                        setStatusNote(`Cleaned ${r.removed_files} files (${r.freed_bytes} B)`);
                      }}
                    >
                      {t(lang, "cacheClean")}
                    </button>
                  )}
                  {onOpenExternal && (
                    <>
                      <button
                        type="button"
                        className="btn-ghost"
                        onClick={() =>
                          void onOpenExternal("https://github.com/ledatvipp/IS7MC-Client")
                        }
                      >
                        GitHub Repo
                      </button>
                      <button
                        type="button"
                        className="btn-ghost"
                        onClick={() =>
                          void onOpenExternal(
                            "https://github.com/ledatvipp/IS7MC-Client/issues/new/choose",
                          )
                        }
                      >
                        {lang === "vi" ? "Báo lỗi" : "Report issue"}
                      </button>
                    </>
                  )}
                </div>
              </div>

              <div className="setting-row" style={{ gridTemplateColumns: "28px 1fr" }}>
                <span className="setting-index">05</span>
                <div className="field-group">
                  <label className="consent-row">
                    <input
                      type="checkbox"
                      checked={consent}
                      onChange={(e) => setConsent(e.target.checked)}
                    />
                    <span>{t(lang, "diagConsent")}</span>
                  </label>
                  <div>
                    <button
                      type="button"
                      className="btn-ghost"
                      disabled={!consent}
                      onClick={async () => {
                        const res = await onExportDiag(consent);
                        setStatusNote(
                          `${res.file_name} (${res.bytes_written} B, redacted=${res.redacted_items})`,
                        );
                      }}
                    >
                      {t(lang, "diagnostics")}
                    </button>
                  </div>
                </div>
              </div>

              {statusNote && (
                <div className="diag-box" style={{ marginTop: 10 }}>
                  {statusNote}
                </div>
              )}
            </div>
          )}
        </div>

        <div className="modal-footer spread">
          <button type="button" className="btn-ghost subtle" onClick={handleResetVanilla}>
            {t(lang, "aiTuneResetVanilla")}
          </button>
          <div className="modal-footer-right">
            <button type="button" className="btn-ghost" onClick={onClose}>
              {t(lang, "cancel")}
            </button>
            <button type="button" className="btn-primary" onClick={() => void handleSave()}>
              {t(lang, "save")}
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}

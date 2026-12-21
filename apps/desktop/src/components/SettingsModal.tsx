import { useEffect, useState } from "react";
import { t } from "../i18n";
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
  UpdateOffer,
} from "../types";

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
  onCheckUpdate,
  onApplyUpdate,
  onOpenExternal,
  onClose,
}: SettingsModalProps) {
  const [tab, setTab] = useState<"basic" | "advanced">("basic");
  const [graphics, setGraphics] = useState<GraphicsPreset>(profile.graphics_preset);
  const [maxFps, setMaxFps] = useState<number>(profile.max_fps);
  const [renderDist, setRenderDist] = useState<number>(profile.render_distance);
  const [ramMib, setRamMib] = useState<number | null>(profile.ram_mib);
  const [gpuBackend, setGpuBackend] = useState<string>(profile.gpu_backend ?? "auto");
  const [jvmPreset, setJvmPreset] = useState<string>(profile.jvm_preset ?? "balanced");
  const [consent, setConsent] = useState(false);
  const [preview, setPreview] = useState<CachePreview | null>(null);
  const [statusNote, setStatusNote] = useState<string | null>(null);
  const [updateOffer, setUpdateOffer] = useState<UpdateOffer | null>(null);
  const [applyingUpdate, setApplyingUpdate] = useState(false);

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
    });
    onClose();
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
              {/* ── AI Hardware Tuner v2 Card ── */}
              <div className="ai-tuner-card">
                <div className="ai-tuner-head">
                  <div className="ai-tuner-info">
                    <span className="ai-tuner-icon" aria-hidden="true">
                      <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
                        <rect x="4" y="4" width="16" height="16" rx="2" />
                        <rect x="9" y="9" width="6" height="6" />
                        <line x1="9" y1="1" x2="9" y2="4" />
                        <line x1="15" y1="1" x2="15" y2="4" />
                        <line x1="9" y1="20" x2="9" y2="23" />
                        <line x1="15" y1="20" x2="15" y2="23" />
                      </svg>
                    </span>
                    <div>
                      <div className="ai-tuner-title">{t(lang, "aiTuneTitle")}</div>
                      <div className="ai-tuner-desc">{t(lang, "aiTuneDesc")}</div>
                    </div>
                  </div>

                  <button
                    type="button"
                    className="btn-ai-tune"
                    onClick={() => void handleRunAiTune()}
                    disabled={aiBusy}
                  >
                    <span>{aiBusy ? t(lang, "aiTuneLoading") : t(lang, "aiTuneTitle")}</span>
                  </button>
                </div>

                {aiRec && (
                  <div className="ai-tuner-result">
                    {/* Hardware Chips */}
                    <div className="ai-hw-grid">
                      <div className="ai-hw-chip">
                        <span className="ai-hw-k">CPU</span>
                        <span className="ai-hw-v" title={aiRec.hardware.cpu_name}>
                          {aiRec.hardware.cpu_name}
                        </span>
                        <span className="ai-hw-sub">
                          {aiRec.hardware.cpu_cores}C / {aiRec.hardware.cpu_logical}T
                          {aiRec.hardware.cpu_max_mhz
                            ? ` · ${(aiRec.hardware.cpu_max_mhz / 1000).toFixed(1)}GHz`
                            : ""}
                        </span>
                      </div>
                      <div className="ai-hw-chip">
                        <span className="ai-hw-k">GPU</span>
                        <span className="ai-hw-v" title={aiRec.hardware.gpu_name}>
                          {aiRec.hardware.gpu_name}
                        </span>
                        <span className="ai-hw-sub">
                          {aiRec.hardware.gpu_vram_mib
                            ? `${(aiRec.hardware.gpu_vram_mib / 1024).toFixed(1)} GB VRAM`
                            : "Shared"}
                          {aiRec.hardware.display_refresh_hz
                            ? ` · ${aiRec.hardware.display_refresh_hz}Hz`
                            : ""}
                        </span>
                      </div>
                      <div className="ai-hw-chip">
                        <span className="ai-hw-k">RAM</span>
                        <span className="ai-hw-v">
                          {Math.round(aiRec.hardware.total_ram_mib / 1024)} GiB
                        </span>
                        <span className="ai-hw-sub">
                          {aiRec.hardware.available_ram_mib != null
                            ? lang === "vi"
                              ? `Trống ~${Math.round(aiRec.hardware.available_ram_mib / 1024)} GiB`
                              : `Free ~${Math.round(aiRec.hardware.available_ram_mib / 1024)} GiB`
                            : lang === "vi"
                              ? "Bộ nhớ vật lý"
                              : "Physical memory"}
                        </span>
                      </div>
                    </div>

                    {/* Score Bars */}
                    {(aiRec.cpu_score != null || aiRec.gpu_score != null || aiRec.ram_score != null) && (
                      <div className="ai-scores">
                        {[
                          ["CPU", aiRec.cpu_score ?? 0, "amber"],
                          ["GPU", aiRec.gpu_score ?? 0, "cyan"],
                          ["RAM", aiRec.ram_score ?? 0, "emerald"],
                        ].map(([label, score, color]) => (
                          <div key={String(label)} className="ai-score-row">
                            <span className="ai-score-label">{label}</span>
                            <div className="ai-score-track">
                              <div
                                className={`ai-score-fill ${color}`}
                                style={{ width: `${Number(score)}%` }}
                              />
                            </div>
                            <span className="ai-score-num">{score}</span>
                          </div>
                        ))}
                      </div>
                    )}

                    {(aiRec.bottleneck_vi || aiRec.bottleneck_en) && (
                      <p className="ai-bottleneck">
                        {lang === "vi" ? aiRec.bottleneck_vi : aiRec.bottleneck_en}
                      </p>
                    )}

                    {/* 3 Tailored Presets */}
                    {aiRec.presets && aiRec.presets.length > 0 && (
                      <div className="ai-presets-grid" role="tablist" aria-label="AI Presets">
                        {aiRec.presets.map((preset) => {
                          const active = preset.id === selectedPresetId;
                          return (
                            <button
                              key={preset.id}
                              type="button"
                              role="tab"
                              aria-selected={active}
                              className={`ai-preset-card ${active ? "active" : ""}`}
                              onClick={() => setSelectedPresetId(preset.id)}
                            >
                              <span className="ai-preset-name">
                                {lang === "vi" ? preset.label_vi : preset.label_en}
                              </span>
                              <span className="ai-preset-desc">
                                {lang === "vi" ? preset.desc_vi : preset.desc_en}
                              </span>
                            </button>
                          );
                        })}
                      </div>
                    )}

                    {/* Exact Before -> After Diff Chips */}
                    {activePresetPatch && (
                      <div className="ai-diff-row">
                        <span className="ai-diff-chip">
                          <b>{lang === "vi" ? "Đồ họa" : "Gfx"}:</b> {fmtGfx(lang, graphics)} →{" "}
                          <em>{fmtGfx(lang, activePresetPatch.graphics_preset)}</em>
                        </span>
                        <span className="ai-diff-chip">
                          <b>Chunks:</b> {renderDist} →{" "}
                          <em>{activePresetPatch.render_distance ?? renderDist}</em>
                        </span>
                        <span className="ai-diff-chip">
                          <b>FPS:</b> {fmtFps(maxFps)} →{" "}
                          <em>{fmtFps(activePresetPatch.max_fps ?? maxFps)}</em>
                        </span>
                        <span className="ai-diff-chip">
                          <b>RAM:</b> {fmtRam(ramMib)} →{" "}
                          <em>
                            {fmtRam(
                              activePresetPatch.ram_mib !== undefined
                                ? activePresetPatch.ram_mib
                                : ramMib,
                            )}
                          </em>
                        </span>
                      </div>
                    )}

                    <div className="ai-tuner-actions">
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
                  <button
                    type="button"
                    className="btn-ghost"
                    onClick={async () => {
                      const u = await onCheckUpdate();
                      setUpdateOffer(u.available ? u : null);
                      setStatusNote(
                        u.available && u.target_version
                          ? lang === "vi"
                            ? `Có bản mới từ GitHub: v${u.target_version} (${u.channel})`
                            : `GitHub update available: v${u.target_version} (${u.channel})`
                          : `v${u.current_version} (${u.channel}) · available=${u.available}`,
                      );
                    }}
                  >
                    {t(lang, "checkUpdate")}
                  </button>
                  {updateOffer?.available && updateOffer.download_url && onApplyUpdate && (
                    <button
                      type="button"
                      className="btn-primary sm"
                      disabled={applyingUpdate}
                      onClick={async () => {
                        setApplyingUpdate(true);
                        try {
                          await onApplyUpdate(updateOffer);
                          setStatusNote(
                            lang === "vi"
                              ? "Đã xác thực SHA-256, đang khởi động lại launcher..."
                              : "Verified SHA-256, restarting updated launcher...",
                          );
                        } catch {
                          setStatusNote(
                            lang === "vi"
                              ? "Cập nhật tự động thất bại — hãy thử tải từ GitHub."
                              : "Auto-update failed — please download from GitHub.",
                          );
                        } finally {
                          setApplyingUpdate(false);
                        }
                      }}
                    >
                      {lang === "vi" ? "Cập nhật ngay" : "Update now"}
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

import { useEffect, useState } from "react";
import { t } from "../i18n";
import type {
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
  onClose: () => void;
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

  const [aiBusy, setAiBusy] = useState(false);
  const [aiRec, setAiRec] = useState<AiTuneRecommendation | null>(null);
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

  const handleApplyAi = () => {
    if (!aiRec) return;
    const rec = aiRec.recommended;
    if (rec.graphics_preset) setGraphics(rec.graphics_preset);
    if (rec.max_fps !== undefined) setMaxFps(rec.max_fps);
    if (rec.render_distance !== undefined) setRenderDist(rec.render_distance);
    if (rec.ram_mib !== undefined) setRamMib(rec.ram_mib);
    if (rec.gpu_backend) setGpuBackend(rec.gpu_backend);
    if (rec.jvm_preset) setJvmPreset(rec.jvm_preset);
    setAiNotice(t(lang, "aiTuneApplied"));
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
              {/* ── AI Hardware Tuner Card ── */}
              <div className="ai-tuner-card">
                <div className="ai-tuner-head">
                  <div className="ai-tuner-info">
                    <span className="ai-tuner-icon" aria-hidden="true">
                      <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
                        <path d="M12 2l2.2 6.2L20 10.5l-5.8 2.3L12 19l-2.2-6.2L4 10.5l5.8-2.3L12 2z" />
                        <path d="M19 3v4" />
                        <path d="M21 5h-4" />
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
                    <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.1" aria-hidden="true">
                      <rect x="4" y="4" width="16" height="16" rx="2" />
                      <rect x="9" y="9" width="6" height="6" />
                      <line x1="9" y1="1" x2="9" y2="4" />
                      <line x1="15" y1="1" x2="15" y2="4" />
                      <line x1="9" y1="20" x2="9" y2="23" />
                      <line x1="15" y1="20" x2="15" y2="23" />
                    </svg>
                    <span>{aiBusy ? t(lang, "aiTuneLoading") : t(lang, "aiTuneTitle")}</span>
                  </button>
                </div>

                {aiRec && (
                  <div className="ai-tuner-result">
                    <div className="ai-hw-grid">
                      <div className="ai-hw-chip">
                        <span className="ai-hw-k">CPU</span>
                        <span className="ai-hw-v">
                          {aiRec.hardware.cpu_name} ({aiRec.hardware.cpu_cores}C/{aiRec.hardware.cpu_logical}T)
                        </span>
                      </div>
                      <div className="ai-hw-chip">
                        <span className="ai-hw-k">GPU</span>
                        <span className="ai-hw-v">{aiRec.hardware.gpu_name}</span>
                      </div>
                      <div className="ai-hw-chip">
                        <span className="ai-hw-k">RAM</span>
                        <span className="ai-hw-v">
                          {Math.round(aiRec.hardware.total_ram_mib / 1024)} GiB
                        </span>
                      </div>
                    </div>

                    <div className="ai-rationale-list">
                      <div className="ai-tier-badge">
                        {lang === "vi" ? aiRec.tier_label_vi : aiRec.tier_label_en}
                      </div>
                      {(lang === "vi" ? aiRec.rationale_vi : aiRec.rationale_en).map(
                        (line, idx) => (
                          <p key={idx} className="ai-rationale-item">
                            {line}
                          </p>
                        ),
                      )}
                    </div>

                    <div className="ai-tuner-actions">
                      <button type="button" className="btn-primary sm" onClick={handleApplyAi}>
                        {t(lang, "aiTuneApply")}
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
                      setStatusNote(`v${u.current_version} (${u.channel}) · available=${u.available}`);
                    }}
                  >
                    {t(lang, "checkUpdate")}
                  </button>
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

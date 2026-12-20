import { useEffect, useState } from "react";
import { t } from "../i18n";
import type {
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

  return (
    <div className="modal-backdrop" role="dialog" aria-modal="true" aria-label={t(lang, "settings")}>
      <div className="modal-card wide">
        <div className="modal-header">
          <div>
            <h2 className="modal-title">{t(lang, "settings")}</h2>
            <p className="modal-subtitle">
              {lang === "vi"
                ? "Đồ họa, bộ nhớ, tài khoản và công cụ bảo trì launcher."
                : "Graphics, memory, accounts, and launcher maintenance."}
            </p>
          </div>
          <button className="modal-close" onClick={onClose} aria-label={t(lang, "close")}>
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
              <line x1="18" y1="6" x2="6" y2="18" />
              <line x1="6" y1="6" x2="18" y2="18" />
            </svg>
          </button>
        </div>

        <div className="modal-tabs" role="tablist">
          <button
            role="tab"
            aria-selected={tab === "basic"}
            className={`tab-btn ${tab === "basic" ? "active" : ""}`}
            onClick={() => setTab("basic")}
          >
            {t(lang, "tabBasic")}
          </button>
          <button
            role="tab"
            aria-selected={tab === "advanced"}
            className={`tab-btn ${tab === "advanced" ? "active" : ""}`}
            onClick={() => setTab("advanced")}
          >
            {t(lang, "tabAdvanced")}
          </button>
        </div>

        <div className="modal-body" style={{ paddingTop: 6, paddingBottom: 10 }}>
          {tab === "basic" ? (
            <div>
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
                    className={`pill-btn ${lang === "vi" ? "active" : ""}`}
                    onClick={() => void onChangeLanguage("vi")}
                  >
                    Tiếng Việt
                  </button>
                  <button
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
                    className="btn-ghost"
                    onClick={async () => setStatusNote(await onRepair())}
                  >
                    {t(lang, "repairGame")}
                  </button>
                  <button
                    className="btn-ghost"
                    onClick={async () => {
                      const p = await onCachePreview();
                      setPreview(p);
                      setStatusNote(`${p.file_count} files · ${p.reclaimable_bytes} B (saves kept: ${p.excluded_saves_count})`);
                    }}
                  >
                    {t(lang, "cachePreview")}
                  </button>
                  {preview && (
                    <button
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
                      className="btn-ghost"
                      disabled={!consent}
                      onClick={async () => {
                        const res = await onExportDiag(consent);
                        setStatusNote(`${res.file_name} (${res.bytes_written} B, redacted=${res.redacted_items})`);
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

        <div className="modal-footer">
          <button className="btn-ghost" onClick={onClose}>
            {t(lang, "cancel")}
          </button>
          <button className="btn-primary" onClick={handleSave}>
            {t(lang, "save")}
          </button>
        </div>
      </div>
    </div>
  );
}

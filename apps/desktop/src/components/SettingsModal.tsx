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
  const [ramMib, setRamMib] = useState<string>(profile.ram_mib ? String(profile.ram_mib) : "auto");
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
      ram_mib: ramMib === "auto" ? null : Number(ramMib),
      gpu_backend: gpuBackend,
      jvm_preset: jvmPreset,
    });
    onClose();
  };

  return (
    <div className="modal-backdrop" role="dialog" aria-modal="true" aria-label={t(lang, "settings")}>
      <div className="modal-card">
        <div className="modal-header">
          <h2 className="modal-title">{t(lang, "settings")}</h2>
          <button className="modal-close" onClick={onClose} aria-label={t(lang, "close")}>
            ✕
          </button>
        </div>

        <div className="segmented" role="tablist">
          <button
            role="tab"
            aria-selected={tab === "basic"}
            className={`seg-btn ${tab === "basic" ? "active" : ""}`}
            onClick={() => setTab("basic")}
          >
            {t(lang, "tabBasic")}
          </button>
          <button
            role="tab"
            aria-selected={tab === "advanced"}
            className={`seg-btn ${tab === "advanced" ? "active" : ""}`}
            onClick={() => setTab("advanced")}
          >
            {t(lang, "tabAdvanced")}
          </button>
        </div>

        {tab === "basic" ? (
          <>
            <div className="field-group">
              <label className="field-label" htmlFor="gfx-select">{t(lang, "graphics")}</label>
              <select
                id="gfx-select"
                className="select-ctrl"
                value={graphics}
                onChange={(e) => setGraphics(e.target.value as GraphicsPreset)}
              >
                <option value="auto">{t(lang, "gfxAuto")}</option>
                <option value="low">{t(lang, "gfxLow")}</option>
                <option value="balanced">{t(lang, "gfxBalanced")}</option>
                <option value="high">{t(lang, "gfxHigh")}</option>
              </select>
            </div>

            <div className="field-row">
              <div className="field-group" style={{ flex: 1 }}>
                <label className="field-label" htmlFor="fps-select">{t(lang, "maxFps")}</label>
                <select
                  id="fps-select"
                  className="select-ctrl"
                  value={maxFps}
                  onChange={(e) => setMaxFps(Number(e.target.value))}
                >
                  <option value={30}>30 FPS</option>
                  <option value={60}>60 FPS</option>
                  <option value={120}>120 FPS</option>
                  <option value={144}>144 FPS</option>
                  <option value={0}>{t(lang, "fpsUnlimited")}</option>
                </select>
              </div>

              <div className="field-group" style={{ flex: 1 }}>
                <label className="field-label" htmlFor="ram-select">{t(lang, "ram")}</label>
                <select
                  id="ram-select"
                  className="select-ctrl"
                  value={ramMib}
                  onChange={(e) => setRamMib(e.target.value)}
                >
                  <option value="auto">{t(lang, "ramAuto")}</option>
                  <option value="2048">2 GB</option>
                  <option value="4096">4 GB</option>
                  <option value="6144">6 GB</option>
                  <option value="8192">8 GB</option>
                </select>
              </div>
            </div>

            <div className="field-group">
              <label className="field-label" htmlFor="rd-range">
                {t(lang, "renderDistance")}: {renderDist}
              </label>
              <input
                id="rd-range"
                type="range"
                min={4}
                max={32}
                value={renderDist}
                onChange={(e) => setRenderDist(Number(e.target.value))}
              />
            </div>

            <div className="field-row">
              <div className="field-group" style={{ flex: 1 }}>
                <label className="field-label" htmlFor="lang-select">{t(lang, "language")}</label>
                <select
                  id="lang-select"
                  className="select-ctrl"
                  value={lang}
                  onChange={(e) => onChangeLanguage(e.target.value as Language)}
                >
                  <option value="vi">Tiếng Việt</option>
                  <option value="en">English</option>
                </select>
              </div>
              <button
                className="btn-ghost"
                style={{ marginTop: 20 }}
                onClick={() => {
                  onClose();
                  onOpenAccount();
                }}
              >
                {t(lang, "account")}
              </button>
            </div>
          </>
        ) : (
          <>
            <div className="notice-box">
              {t(lang, "dataDriveNote")}: <code>{dataDrive}</code>
              <br />
              {t(lang, "javaDetected")}:{" "}
              {runtimes.length > 0
                ? runtimes.map((r) => `Java ${r.major_version} (${r.vendor})`).join(", ")
                : t(lang, "noneDetected")}
              <br />
              .minecraft:{" "}
              {officialDetected
                ? officialVersions.length > 0
                  ? officialVersions.join(", ")
                  : "OK (0 versions)"
                : t(lang, "noneDetected")}
            </div>

            <div className="field-row">
              <div className="field-group" style={{ flex: 1 }}>
                <label className="field-label" htmlFor="gpu-select">{t(lang, "gpuBackend")}</label>
                <select
                  id="gpu-select"
                  className="select-ctrl"
                  value={gpuBackend}
                  onChange={(e) => setGpuBackend(e.target.value)}
                >
                  <option value="auto">Auto</option>
                  <option value="vulkan">Vulkan</option>
                  <option value="dx12">DirectX 12</option>
                  <option value="opengl">OpenGL</option>
                </select>
              </div>
              {profile.engine === "classic" && (
                <div className="field-group" style={{ flex: 1 }}>
                  <label className="field-label" htmlFor="jvm-select">{t(lang, "jvmPreset")}</label>
                  <select
                    id="jvm-select"
                    className="select-ctrl"
                    value={jvmPreset}
                    onChange={(e) => setJvmPreset(e.target.value)}
                  >
                    <option value="safe">Safe</option>
                    <option value="balanced">Balanced</option>
                    <option value="low-memory">Low Memory</option>
                    <option value="high-throughput">High Throughput</option>
                  </select>
                </div>
              )}
            </div>

            <div className="field-row" style={{ flexWrap: "wrap" }}>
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
                  setStatusNote(`${p.file_count} files • ${p.reclaimable_bytes} B (saves kept: ${p.excluded_saves_count})`);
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
                  setStatusNote(`v${u.current_version} (${u.channel}) • available=${u.available}`);
                }}
              >
                {t(lang, "checkUpdate")}
              </button>
            </div>

            <label style={{ display: "flex", gap: 8, alignItems: "center", fontSize: 12.5 }}>
              <input
                type="checkbox"
                checked={consent}
                onChange={(e) => setConsent(e.target.checked)}
              />
              {t(lang, "diagConsent")}
            </label>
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

            {statusNote && <div className="diag-details">{statusNote}</div>}
          </>
        )}

        <button className="btn-primary-full" onClick={handleSave}>
          {t(lang, "save")}
        </button>
      </div>
    </div>
  );
}

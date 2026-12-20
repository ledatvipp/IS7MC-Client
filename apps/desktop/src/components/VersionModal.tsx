import { useEffect, useState } from "react";
import { t } from "../i18n";
import type {
  CatalogEntry,
  ClassicFlavor,
  Engine,
  Language,
  LauncherProfile,
} from "../types";

interface VersionModalProps {
  lang: Language;
  profile: LauncherProfile;
  versions: CatalogEntry[];
  onApply: (engine: Engine, version: string, flavor: ClassicFlavor) => Promise<void>;
  onClose: () => void;
}

export function VersionModal({
  lang,
  profile,
  versions,
  onApply,
  onClose,
}: VersionModalProps) {
  const [engine, setEngine] = useState<Engine>(profile.engine);
  const [version, setVersion] = useState<string>(profile.target_version);
  const [flavor, setFlavor] = useState<ClassicFlavor>(profile.flavor);
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onClose]);

  const filtered = versions.filter((v) => v.engine === engine);
  const selectedEntry = filtered.find((v) => v.version === version) ?? filtered[0];

  const handleApply = async () => {
    setSaving(true);
    try {
      await onApply(
        engine,
        selectedEntry?.version ?? version,
        engine === "native" ? "vanilla" : flavor,
      );
      onClose();
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="modal-backdrop" role="dialog" aria-modal="true" aria-label={t(lang, "version")}>
      <div className="modal-card">
        <div className="modal-header">
          <h2 className="modal-title">{t(lang, "version")}</h2>
          <button className="modal-close" onClick={onClose} aria-label={t(lang, "close")}>
            ✕
          </button>
        </div>

        <div className="segmented" role="tablist">
          <button
            role="tab"
            aria-selected={engine === "native"}
            className={`seg-btn ${engine === "native" ? "active" : ""}`}
            onClick={() => setEngine("native")}
          >
            Native
          </button>
          <button
            role="tab"
            aria-selected={engine === "classic"}
            className={`seg-btn ${engine === "classic" ? "active" : ""}`}
            onClick={() => setEngine("classic")}
          >
            Classic
          </button>
        </div>

        <div className="notice-box">
          {engine === "native" ? t(lang, "nativeDesc") : t(lang, "classicDesc")}
        </div>

        <div className="field-group">
          <label className="field-label" htmlFor="version-select">
            {t(lang, "version")}
          </label>
          <select
            id="version-select"
            className="select-ctrl"
            value={selectedEntry?.version ?? version}
            onChange={(e) => setVersion(e.target.value)}
          >
            {filtered.map((item) => (
              <option key={`${item.engine}-${item.version}`} value={item.version}>
                {item.version} [{item.status}]
                {item.java_major ? ` • Java ${item.java_major}` : ""}
              </option>
            ))}
          </select>
        </div>

        {selectedEntry && (
          <div className="field-row">
            <span className={`badge ${selectedEntry.status}`}>
              {selectedEntry.status.toUpperCase()}
            </span>
            <span className="status-meta">
              {selectedEntry.target_protocol ? `protocol ${selectedEntry.target_protocol}` : ""}
            </span>
          </div>
        )}

        {engine === "native" && (
          <div className="notice-box">{t(lang, "enginePinNote")}</div>
        )}

        {selectedEntry?.status === "blocked" && (
          <div className="notice-box warn">{t(lang, "securityBlocked1214")}</div>
        )}

        {engine === "classic" && (
          <div className="field-group">
            <label className="field-label" htmlFor="flavor-select">
              Profile
            </label>
            <select
              id="flavor-select"
              className="select-ctrl"
              value={flavor}
              onChange={(e) => setFlavor(e.target.value as ClassicFlavor)}
            >
              <option value="vanilla">{t(lang, "flavorVanilla")}</option>
              <option value="optimized-fabric">{t(lang, "flavorFabric")}</option>
            </select>
          </div>
        )}

        <button className="btn-primary-full" onClick={handleApply} disabled={saving}>
          {t(lang, "apply")}
        </button>
      </div>
    </div>
  );
}

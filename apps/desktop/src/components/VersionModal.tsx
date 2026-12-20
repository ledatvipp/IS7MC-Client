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
    <div
      className="modal-backdrop"
      role="dialog"
      aria-modal="true"
      aria-label={t(lang, "version")}
      onClick={onClose}
    >
      <div className="modal-card wide" onClick={(e) => e.stopPropagation()}>
        <div className="modal-top-accent" aria-hidden="true" />
        <div className="modal-header">
          <div>
            <span className="modal-kicker">01 // ENGINE &amp; RELEASE</span>
            <h2 className="modal-title">{t(lang, "version")}</h2>
            <p className="modal-subtitle">
              {engine === "native" ? t(lang, "nativeDesc") : t(lang, "classicDesc")}
            </p>
          </div>
          <button type="button" className="modal-close" onClick={onClose} aria-label={t(lang, "close")}>
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.1">
              <line x1="18" y1="6" x2="6" y2="18" />
              <line x1="6" y1="6" x2="18" y2="18" />
            </svg>
          </button>
        </div>

        <div className="modal-body">
          <div className="segmented" role="tablist" aria-label="Engine">
            <button
              type="button"
              role="tab"
              aria-selected={engine === "native"}
              className={`seg-btn ${engine === "native" ? "active" : ""}`}
              onClick={() => setEngine("native")}
            >
              Native · Horizon Rust
            </button>
            <button
              type="button"
              role="tab"
              aria-selected={engine === "classic"}
              className={`seg-btn ${engine === "classic" ? "active" : ""}`}
              onClick={() => setEngine("classic")}
            >
              Classic · Minecraft Java
            </button>
          </div>

          {engine === "native" && (
            <div className="inline-note">{t(lang, "enginePinNote")}</div>
          )}

          <div className="version-list" role="listbox" aria-label={t(lang, "version")}>
            {filtered.map((item) => {
              const isSelected = (selectedEntry?.version ?? version) === item.version;
              const isRecommended = item.version === "1.21.11";
              return (
                <button
                  type="button"
                  key={`${item.engine}-${item.version}`}
                  role="option"
                  aria-selected={isSelected}
                  className={`version-item ${isSelected ? "selected" : ""}`}
                  onClick={() => setVersion(item.version)}
                >
                  <div className="version-item-main">
                    <span className="version-id">{item.version}</span>
                    <span className="version-meta">
                      {item.java_major
                        ? `Java ${item.java_major}`
                        : `Pin ${item.resource_build ?? "26.4.1"}`}
                      {item.target_protocol ? ` · proto ${item.target_protocol}` : ""}
                    </span>
                  </div>
                  <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
                    {isRecommended && (
                      <span className="status-badge recommended">
                        {lang === "vi" ? "Khuyên dùng" : "Recommended"}
                      </span>
                    )}
                    <span className={`status-badge ${item.status}`}>
                      {item.status === "blocked"
                        ? lang === "vi"
                          ? "Khóa bảo mật"
                          : "Blocked"
                        : item.status === "pending-test"
                          ? lang === "vi"
                            ? "Chờ QA"
                            : "Pending QA"
                          : item.status}
                    </span>
                  </div>
                </button>
              );
            })}
          </div>

          {selectedEntry?.status === "blocked" && (
            <div className="inline-note warn">{t(lang, "securityBlocked1214")}</div>
          )}

          {engine === "classic" && (
            <div className="field-group">
              <span className="field-label">02 // PROFILE</span>
              <div className="segmented" role="tablist">
                <button
                  type="button"
                  role="tab"
                  aria-selected={flavor === "vanilla"}
                  className={`seg-btn ${flavor === "vanilla" ? "active" : ""}`}
                  onClick={() => setFlavor("vanilla")}
                >
                  Vanilla
                </button>
                <button
                  type="button"
                  role="tab"
                  aria-selected={flavor === "optimized-fabric"}
                  className={`seg-btn ${flavor === "optimized-fabric" ? "active" : ""}`}
                  onClick={() => setFlavor("optimized-fabric")}
                >
                  Fabric tối ưu
                </button>
              </div>
              {flavor === "optimized-fabric" && (
                <div className="inline-note">{t(lang, "flavorFabricAutoNote")}</div>
              )}
            </div>
          )}
        </div>

        <div className="modal-footer">
          <button type="button" className="btn-ghost" onClick={onClose}>
            {t(lang, "cancel")}
          </button>
          <button type="button" className="btn-primary" onClick={() => void handleApply()} disabled={saving}>
            {t(lang, "apply")}
          </button>
        </div>
      </div>
    </div>
  );
}

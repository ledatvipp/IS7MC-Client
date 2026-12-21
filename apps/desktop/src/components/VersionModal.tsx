import { useEffect, useMemo, useRef, useState } from "react";
import is7mcLogo from "../assets/is7mc-logo.png";
import { t } from "../i18n";
import { PVP_PRESETS, pvpPresetLabel } from "../pvpCatalog";
import type {
  CatalogEntry,
  ClassicFlavor,
  Engine,
  Language,
  LauncherProfile,
  PvpPresetId,
} from "../types";

type FabricChannel = "stable" | "latest";

interface VersionModalProps {
  lang: Language;
  profile: LauncherProfile;
  versions: CatalogEntry[];
  onRefreshVersions?: (includeSnapshots: boolean, forceRefresh: boolean) => Promise<CatalogEntry[]>;
  onApply: (
    engine: Engine,
    version: string,
    flavor: ClassicFlavor,
    fabricChannel: FabricChannel,
    pvpPreset: PvpPresetId,
  ) => Promise<void>;
  onClose: () => void;
}

function formatBadge(item: CatalogEntry, lang: Language): { label: string; cls: string } {
  if (item.status === "blocked") {
    return { label: lang === "vi" ? "Khóa bảo mật" : "Blocked", cls: "blocked" };
  }
  if (item.is_snapshot) {
    return { label: "Snapshot", cls: "snapshot" };
  }
  return { label: lang === "vi" ? "Ổn định" : "Release", cls: "release" };
}

function pickLatestVersion(list: CatalogEntry[], allowSnapshots: boolean): string | null {
  const candidates = allowSnapshots ? list : list.filter((v) => !v.is_snapshot);
  const pool = candidates.length > 0 ? candidates : list;
  const latestUnblockedRelease = pool.find((v) => v.status !== "blocked" && !v.is_snapshot);
  if (latestUnblockedRelease) return latestUnblockedRelease.version;
  const latestUnblocked = pool.find((v) => v.status !== "blocked");
  if (latestUnblocked) return latestUnblocked.version;
  return pool[0]?.version ?? null;
}

export function VersionModal({
  lang,
  profile,
  versions,
  onRefreshVersions,
  onApply,
  onClose,
}: VersionModalProps) {
  const [engine, setEngine] = useState<Engine>(profile.engine);
  const [flavor, setFlavor] = useState<ClassicFlavor>(profile.flavor);
  const [fabricChannel, setFabricChannel] = useState<FabricChannel>(
    profile.fabric_channel === "latest" ? "latest" : "stable",
  );
  const [pvpPreset, setPvpPreset] = useState<PvpPresetId>(
    (profile.pvp_preset as PvpPresetId) ?? "fps-boost",
  );
  const [showSnapshots, setShowSnapshots] = useState<boolean>(false);
  const [dropdownOpen, setDropdownOpen] = useState<boolean>(false);
  const [search, setSearch] = useState<string>("");
  const [refreshing, setRefreshing] = useState<boolean>(false);
  const [saving, setSaving] = useState<boolean>(false);
  const [localVersions, setLocalVersions] = useState<CatalogEntry[]>(versions);
  const [version, setVersion] = useState<string>(() => {
    const forEngine = versions.filter((v) => v.engine === profile.engine && !v.is_snapshot);
    return (
      pickLatestVersion(forEngine, false) ??
      profile.target_version
    );
  });
  const dropdownRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    setLocalVersions(versions);
  }, [versions]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        if (dropdownOpen) {
          setDropdownOpen(false);
        } else {
          onClose();
        }
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [dropdownOpen, onClose]);

  useEffect(() => {
    if (!dropdownOpen) return;
    const onOutside = (e: MouseEvent) => {
      if (dropdownRef.current && !dropdownRef.current.contains(e.target as Node)) {
        setDropdownOpen(false);
      }
    };
    window.addEventListener("mousedown", onOutside);
    return () => window.removeEventListener("mousedown", onOutside);
  }, [dropdownOpen]);

  const handleRefresh = async (nextSnapshots: boolean, force: boolean) => {
    if (!onRefreshVersions) return;
    setRefreshing(true);
    try {
      const fresh = await onRefreshVersions(nextSnapshots, force);
      setLocalVersions(fresh);
    } finally {
      setRefreshing(false);
    }
  };

  const handleToggleSnapshots = (checked: boolean) => {
    setShowSnapshots(checked);
    void handleRefresh(checked, false);
  };

  const filteredByEngine = useMemo(() => {
    return localVersions.filter(
      (v) =>
        v.engine === engine &&
        (engine === "native" || showSnapshots || !v.is_snapshot),
    );
  }, [localVersions, engine, showSnapshots]);

  const selectedEntry =
    filteredByEngine.find((v) => v.version === version) ?? filteredByEngine[0];

  const searchedVersions = useMemo(() => {
    const q = search.trim().toLowerCase();
    if (!q) return filteredByEngine;
    return filteredByEngine.filter((v) => v.version.toLowerCase().includes(q));
  }, [filteredByEngine, search]);

  const handleSwitchEngine = (nextEngine: Engine) => {
    setEngine(nextEngine);
    setDropdownOpen(false);
    const nextList = localVersions.filter(
      (v) =>
        v.engine === nextEngine &&
        (nextEngine === "native" || showSnapshots || !v.is_snapshot),
    );
    const latest = pickLatestVersion(nextList, showSnapshots);
    if (latest) {
      setVersion(latest);
    }
  };

  const previewTitle =
    engine === "native"
      ? `IS7 Horizon · ${selectedEntry?.version ?? version}`
      : `${flavor === "optimized-fabric" ? "Fabric" : "Vanilla"} ${selectedEntry?.version ?? version}`;

  const previewSub =
    engine === "native"
      ? `${t(lang, "nativeDesc")} · ${pvpPresetLabel(lang, pvpPreset)}`
      : flavor === "optimized-fabric"
        ? lang === "vi"
          ? `Java Classic · Fabric (${fabricChannel === "latest" ? "Mới nhất" : "Ổn định"}) · ${pvpPresetLabel(lang, pvpPreset)}`
          : `Java Classic · Fabric (${fabricChannel}) · ${pvpPresetLabel(lang, pvpPreset)}`
        : t(lang, "classicDesc");

  const handleApply = async () => {
    setSaving(true);
    try {
      await onApply(
        engine,
        selectedEntry?.version ?? version,
        engine === "native" ? "vanilla" : flavor,
        fabricChannel,
        pvpPreset,
      );
      onClose();
    } finally {
      setSaving(false);
    }
  };

  const versionStepLabel =
    engine === "classic"
      ? `03 // ${lang === "vi" ? "PHIÊN BẢN GAME" : "GAME VERSION"}`
      : `02 // ${lang === "vi" ? "PHIÊN BẢN GAME" : "GAME VERSION"}`;

  return (
    <div
      className="modal-backdrop"
      role="dialog"
      aria-modal="true"
      aria-label={t(lang, "version")}
      onClick={onClose}
    >
      <div className="modal-card vm-card" onClick={(e) => e.stopPropagation()}>
        <div className="modal-top-accent" aria-hidden="true" />
        <div className="modal-header">
          <div>
            <span className="modal-kicker">IS7MC // {lang === "vi" ? "CHỌN PHIÊN BẢN" : "SELECT VERSION"}</span>
            <h2 className="modal-title">{t(lang, "version")}</h2>
          </div>
          <button
            type="button"
            className="modal-close"
            onClick={onClose}
            aria-label={t(lang, "close")}
          >
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.1">
              <line x1="18" y1="6" x2="6" y2="18" />
              <line x1="6" y1="6" x2="18" y2="18" />
            </svg>
          </button>
        </div>

        <div className="modal-body vm-body">
          {/* Identity Preview Row */}
          <div className="vm-identity">
            <div className={`vm-emblem ${engine}`}>
              <img src={is7mcLogo} alt="IS7MC" className="vm-emblem-img" />
            </div>
            <div className="vm-identity-copy">
              <div className="vm-identity-title">{previewTitle}</div>
              <div className="vm-identity-sub">{previewSub}</div>
            </div>
          </div>

          {/* 01 // Engine Switch (IS7 Horizon vs Java Classic) */}
          <div className="field-group">
            <span className="field-label">01 // {lang === "vi" ? "ĐỘNG CƠ" : "ENGINE"}</span>
            <div className="segmented vm-seg" role="tablist" aria-label="Engine">
              <button
                type="button"
                role="tab"
                aria-selected={engine === "native"}
                className={`seg-btn ${engine === "native" ? "active" : ""}`}
                onClick={() => handleSwitchEngine("native")}
              >
                <span className="vm-tab-main">IS7 Horizon</span>
                <span className="vm-tab-sub">{lang === "vi" ? "Nhanh & Nhẹ" : "Fast & Light"}</span>
              </button>
              <button
                type="button"
                role="tab"
                aria-selected={engine === "classic"}
                className={`seg-btn ${engine === "classic" ? "active" : ""}`}
                onClick={() => handleSwitchEngine("classic")}
              >
                <span className="vm-tab-main">Java Classic</span>
                <span className="vm-tab-sub">{lang === "vi" ? "Chuẩn & Mod" : "Exact & Mods"}</span>
              </button>
            </div>
            {engine === "native" && (
              <div className="inline-note">{t(lang, "enginePinNote")}</div>
            )}
          </div>

          {/* 02 // Loader (Java Classic only — placed ABOVE Game Version) */}
          {engine === "classic" && (
            <div className="field-group">
              <span className="field-label">02 // LOADER</span>
              <div className="segmented" role="tablist" aria-label="Loader">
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
                <div className="vm-sub-section">
                  <span className="field-label">{t(lang, "fabricChannelLabel")}</span>
                  <div className="segmented" role="tablist" aria-label="Fabric channel">
                    <button
                      type="button"
                      role="tab"
                      aria-selected={fabricChannel === "stable"}
                      className={`seg-btn ${fabricChannel === "stable" ? "active" : ""}`}
                      onClick={() => setFabricChannel("stable")}
                    >
                      {t(lang, "fabricStable")}
                    </button>
                    <button
                      type="button"
                      role="tab"
                      aria-selected={fabricChannel === "latest"}
                      className={`seg-btn ${fabricChannel === "latest" ? "active" : ""}`}
                      onClick={() => setFabricChannel("latest")}
                    >
                      {t(lang, "fabricLatest")}
                    </button>
                  </div>
                  <div className="inline-note">{t(lang, "fabricModSummary")}</div>
                </div>
              )}
            </div>
          )}

          {/* PvP & Boost FPS Pack Selector (for Fabric tối ưu and IS7 Horizon 1:1 port) */}
          {(engine === "native" || flavor === "optimized-fabric") && (
            <div className="field-group vm-pvp-section">
              <div className="vm-label-row">
                <span className="field-label">
                  {lang === "vi" ? "GÓI PVP & BOOST FPS" : "PVP & FPS BOOST PACK"}
                </span>
                <span className="pvp-safe-badge">
                  {lang === "vi" ? "100% Sạch Anti-Cheat" : "Anti-Cheat Safe"}
                </span>
              </div>
              <div className="vm-pvp-grid" role="tablist" aria-label="PvP Preset">
                {PVP_PRESETS.map((preset) => {
                  const active = pvpPreset === preset.id;
                  return (
                    <button
                      key={preset.id}
                      type="button"
                      role="tab"
                      aria-selected={active}
                      className={`vm-pvp-pill ${active ? "active" : ""}`}
                      onClick={() => setPvpPreset(preset.id)}
                    >
                      <span className="vm-pvp-pill-name">
                        {lang === "vi" ? preset.labelVi : preset.labelEn}
                      </span>
                      <span className="vm-pvp-pill-meta">
                        {engine === "native"
                          ? lang === "vi"
                            ? `${preset.modules.length} tính năng`
                            : `${preset.modules.length} features`
                          : preset.fabricCount}
                      </span>
                    </button>
                  );
                })}
              </div>
              <div className="inline-note">
                {lang === "vi"
                  ? PVP_PRESETS.find((p) => p.id === pvpPreset)?.descVi
                  : PVP_PRESETS.find((p) => p.id === pvpPreset)?.descEn}
              </div>
            </div>
          )}

          {/* 03 // Game Version Dropdown (defaults to latest release) */}
          <div className="field-group" ref={dropdownRef}>
            <div className="vm-label-row">
              <span className="field-label">{versionStepLabel}</span>
              {engine === "classic" && (
                <div className="vm-label-tools">
                  <label className="vm-check">
                    <input
                      type="checkbox"
                      checked={showSnapshots}
                      onChange={(e) => handleToggleSnapshots(e.target.checked)}
                    />
                    <span>{t(lang, "showSnapshots")}</span>
                  </label>
                  <button
                    type="button"
                    className="vm-refresh-btn"
                    onClick={() => void handleRefresh(showSnapshots, true)}
                    disabled={refreshing}
                    title={t(lang, "refreshVersions")}
                    aria-label={t(lang, "refreshVersions")}
                  >
                    <svg
                      className={refreshing ? "vm-spin" : undefined}
                      width="13"
                      height="13"
                      viewBox="0 0 24 24"
                      fill="none"
                      stroke="currentColor"
                      strokeWidth="2.1"
                    >
                      <path d="M21 12a9 9 0 1 1-2.64-6.36" />
                      <polyline points="21 3 21 9 15 9" />
                    </svg>
                  </button>
                </div>
              )}
            </div>

            <div className="vm-dropdown-anchor">
              <button
                type="button"
                className={`vm-dropdown-btn ${dropdownOpen ? "open" : ""}`}
                aria-haspopup="listbox"
                aria-expanded={dropdownOpen}
                onClick={() => setDropdownOpen((o) => !o)}
              >
                <span className="vm-dropdown-left">
                  <span className="vm-dropdown-ver">{selectedEntry?.version ?? version}</span>
                  {selectedEntry && (
                    <span className={`status-badge ${formatBadge(selectedEntry, lang).cls}`}>
                      {formatBadge(selectedEntry, lang).label}
                    </span>
                  )}
                </span>
                <svg
                  className={`vm-chevron ${dropdownOpen ? "rot" : ""}`}
                  width="15"
                  height="15"
                  viewBox="0 0 24 24"
                  fill="none"
                  stroke="currentColor"
                  strokeWidth="2.2"
                >
                  <polyline points="6 9 12 15 18 9" />
                </svg>
              </button>

              {dropdownOpen && (
                <div className="vm-popover">
                  <input
                    type="text"
                    className="vm-search"
                    value={search}
                    onChange={(e) => setSearch(e.target.value)}
                    placeholder={t(lang, "versionSearchPlaceholder")}
                    autoFocus
                  />
                  <div className="version-list vm-list" role="listbox" aria-label={t(lang, "version")}>
                    {searchedVersions.map((item) => {
                      const isSelected = (selectedEntry?.version ?? version) === item.version;
                      const badge = formatBadge(item, lang);
                      return (
                        <button
                          type="button"
                          key={`${item.engine}-${item.version}`}
                          role="option"
                          aria-selected={isSelected}
                          className={`version-item ${isSelected ? "selected" : ""}`}
                          onClick={() => {
                            setVersion(item.version);
                            setDropdownOpen(false);
                          }}
                        >
                          <div className="version-item-main">
                            <span className="version-id">{item.version}</span>
                            {item.java_major && (
                              <span className="version-meta">Java {item.java_major}</span>
                            )}
                          </div>
                          <span className={`status-badge ${badge.cls}`}>{badge.label}</span>
                        </button>
                      );
                    })}
                    {searchedVersions.length === 0 && (
                      <div className="vm-empty">
                        {lang === "vi" ? "Không tìm thấy phiên bản phù hợp." : "No matching version."}
                      </div>
                    )}
                  </div>
                </div>
              )}
            </div>

            {selectedEntry?.status === "blocked" && (
              <div className="inline-note warn">{t(lang, "securityBlocked1214")}</div>
            )}
          </div>
        </div>

        <div className="modal-footer vm-footer-single">
          <button
            type="button"
            className="btn-primary"
            style={{ width: "100%" }}
            onClick={() => void handleApply()}
            disabled={saving}
          >
            {t(lang, "apply")}
          </button>
        </div>
      </div>
    </div>
  );
}

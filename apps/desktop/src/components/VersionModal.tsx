import { useEffect, useMemo, useState } from "react";
import { t } from "../i18n";
import { PVP_PRESETS } from "../pvpCatalog";
import type {
  CatalogEntry,
  ClassicFlavor,
  Engine,
  Language,
  LauncherError,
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

/** Ordinary releases carry no badge; only rows that need a second look do. */
function rowBadge(item: CatalogEntry, lang: Language): { label: string; cls: string } | null {
  if (item.status === "blocked") {
    return { label: lang === "vi" ? "Khóa" : "Locked", cls: "blocked" };
  }
  if (item.is_snapshot) {
    return { label: "Snapshot", cls: "snapshot" };
  }
  return null;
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
  const vi = lang === "vi";
  const [engine, setEngine] = useState<Engine>(profile.engine);
  const [flavor, setFlavor] = useState<ClassicFlavor>(profile.flavor);
  const [fabricChannel, setFabricChannel] = useState<FabricChannel>(
    profile.fabric_channel === "latest" ? "latest" : "stable",
  );
  const [pvpPreset, setPvpPreset] = useState<PvpPresetId>(
    (profile.pvp_preset as PvpPresetId) ?? "fps-boost",
  );
  const [showSnapshots, setShowSnapshots] = useState(false);
  const [search, setSearch] = useState("");
  const [refreshing, setRefreshing] = useState(false);
  const [saving, setSaving] = useState(false);
  const [errorKey, setErrorKey] = useState<string | null>(null);
  const [localVersions, setLocalVersions] = useState<CatalogEntry[]>(versions);
  const [version, setVersion] = useState<string>(() => {
    const forEngine = versions.filter((v) => v.engine === profile.engine && !v.is_snapshot);
    return pickLatestVersion(forEngine, false) ?? profile.target_version;
  });

  useEffect(() => {
    setLocalVersions(versions);
  }, [versions]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onClose]);

  const handleRefresh = async (nextSnapshots: boolean, force: boolean) => {
    if (!onRefreshVersions) return;
    setRefreshing(true);
    setErrorKey(null);
    try {
      setLocalVersions(await onRefreshVersions(nextSnapshots, force));
    } catch (err) {
      setErrorKey((err as LauncherError)?.message_key ?? "error.catalog_refresh_failed");
    } finally {
      setRefreshing(false);
    }
  };

  const handleToggleSnapshots = (checked: boolean) => {
    setShowSnapshots(checked);
    void handleRefresh(checked, false);
  };

  const listFor = (target: Engine) =>
    localVersions.filter(
      (v) => v.engine === target && (target === "native" || showSnapshots || !v.is_snapshot),
    );

  const filteredByEngine = useMemo(
    () => listFor(engine),
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [localVersions, engine, showSnapshots],
  );

  const selectedEntry =
    filteredByEngine.find((v) => v.version === version) ?? filteredByEngine[0];
  const selectedVersion = selectedEntry?.version ?? version;

  const searchedVersions = useMemo(() => {
    const q = search.trim().toLowerCase();
    if (!q) return filteredByEngine;
    return filteredByEngine.filter((v) => v.version.toLowerCase().includes(q));
  }, [filteredByEngine, search]);

  const handleSwitchEngine = (nextEngine: Engine) => {
    setEngine(nextEngine);
    const latest = pickLatestVersion(listFor(nextEngine), showSnapshots);
    if (latest) setVersion(latest);
  };

  const handleApply = async () => {
    setSaving(true);
    setErrorKey(null);
    try {
      await onApply(
        engine,
        selectedVersion,
        engine === "native" ? "vanilla" : flavor,
        fabricChannel,
        pvpPreset,
      );
      onClose();
    } catch (err) {
      setErrorKey((err as LauncherError)?.message_key ?? "error.save_failed");
    } finally {
      setSaving(false);
    }
  };

  const engines: { id: Engine; name: string; hint: string }[] = [
    { id: "native", name: "IS7 Horizon", hint: vi ? "Rust · nhẹ, mở nhanh" : "Rust · light and fast" },
    { id: "classic", name: "Java Classic", hint: vi ? "Bản gốc · dùng được mod" : "Official · mod support" },
  ];
  const showPvp = engine === "native" || flavor === "optimized-fabric";

  return (
    <div
      className="modal-backdrop"
      role="dialog"
      aria-modal="true"
      aria-label={t(lang, "version")}
      onClick={onClose}
    >
      <div className="vx-card" onClick={(e) => e.stopPropagation()}>
        <header className="vx-header">
          <div>
            <span className="news-eyebrow">
              <span className="eyebrow-line" aria-hidden="true" />
              02 //
            </span>
            <h2 className="news-title vx-title">
              <span>{vi ? "CHỌN " : "PICK "}</span>
              <span className="text-stroke-amber">{vi ? "PHIÊN BẢN." : "VERSION."}</span>
            </h2>
          </div>
          <button
            type="button"
            className="news-close-btn"
            onClick={onClose}
            aria-label={t(lang, "close")}
          >
            <span>ESC</span>
            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.2">
              <line x1="18" y1="6" x2="6" y2="18" />
              <line x1="6" y1="6" x2="18" y2="18" />
            </svg>
          </button>
        </header>

        <div className="vx-deck">
          {/* Left: how to play */}
          <div className="vx-config">
            <div className="vx-engines" role="tablist" aria-label="Engine">
              {engines.map((item, index) => (
                <button
                  key={item.id}
                  type="button"
                  role="tab"
                  aria-selected={engine === item.id}
                  className={`vx-engine ${engine === item.id ? "active" : ""}`}
                  onClick={() => handleSwitchEngine(item.id)}
                >
                  <span className="news-item-num">{String(index + 1).padStart(2, "0")} //</span>
                  <span className="vx-engine-name">{item.name}</span>
                  <span className="vx-engine-hint">{item.hint}</span>
                </button>
              ))}
            </div>

            {engine === "classic" && (
              <div className="vx-block">
                <span className="vx-label">Loader</span>
                <div className="vx-toggle" role="tablist" aria-label="Loader">
                  <button
                    type="button"
                    role="tab"
                    aria-selected={flavor === "vanilla"}
                    className={flavor === "vanilla" ? "active" : ""}
                    onClick={() => setFlavor("vanilla")}
                  >
                    Vanilla
                  </button>
                  <button
                    type="button"
                    role="tab"
                    aria-selected={flavor === "optimized-fabric"}
                    className={flavor === "optimized-fabric" ? "active" : ""}
                    onClick={() => setFlavor("optimized-fabric")}
                  >
                    Fabric tối ưu
                  </button>
                </div>
              </div>
            )}

            {engine === "classic" && flavor === "optimized-fabric" && (
              <div className="vx-block">
                <span className="vx-label">Fabric Loader</span>
                <div className="vx-toggle" role="tablist" aria-label="Fabric channel">
                  {(["stable", "latest"] as const).map((channel) => (
                    <button
                      key={channel}
                      type="button"
                      role="tab"
                      aria-selected={fabricChannel === channel}
                      className={fabricChannel === channel ? "active" : ""}
                      onClick={() => setFabricChannel(channel)}
                    >
                      {t(lang, channel === "stable" ? "fabricStable" : "fabricLatest")}
                    </button>
                  ))}
                </div>
              </div>
            )}

            {showPvp && (
              <div className="vx-block">
                <span className="vx-label">{vi ? "Gói PvP & FPS" : "PvP & FPS pack"}</span>
                <div className="vx-toggle vx-toggle-4" role="tablist" aria-label="PvP Preset">
                  {PVP_PRESETS.map((preset) => (
                    <button
                      key={preset.id}
                      type="button"
                      role="tab"
                      aria-selected={pvpPreset === preset.id}
                      className={pvpPreset === preset.id ? "active" : ""}
                      title={vi ? preset.descVi : preset.descEn}
                      onClick={() => setPvpPreset(preset.id)}
                    >
                      {vi ? preset.labelVi : preset.labelEn}
                    </button>
                  ))}
                </div>
              </div>
            )}
          </div>

          {/* Right: which version, styled as the news list */}
          <aside className="vx-versions">
            <div className="news-sidebar-head">
              <span className="news-sidebar-title">{vi ? "PHIÊN BẢN GAME" : "GAME VERSION"}</span>
              {engine === "classic" && (
                <div className="vx-tools">
                  <label className="vx-check">
                    <input
                      type="checkbox"
                      checked={showSnapshots}
                      onChange={(e) => handleToggleSnapshots(e.target.checked)}
                    />
                    <span>Snapshot</span>
                  </label>
                  <button
                    type="button"
                    className="vx-refresh"
                    onClick={() => void handleRefresh(showSnapshots, true)}
                    disabled={refreshing}
                    title={t(lang, "refreshVersions")}
                    aria-label={t(lang, "refreshVersions")}
                  >
                    <svg
                      className={refreshing ? "vx-spin" : undefined}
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

            {filteredByEngine.length > 6 && (
              <input
                type="text"
                className="vx-search"
                value={search}
                onChange={(e) => setSearch(e.target.value)}
                placeholder={vi ? "Tìm phiên bản…" : "Search…"}
                aria-label={t(lang, "versionSearchPlaceholder")}
              />
            )}

            <div className="vx-list" role="listbox" aria-label={t(lang, "version")}>
              {searchedVersions.map((item) => {
                const selected = selectedVersion === item.version;
                const badge = rowBadge(item, lang);
                return (
                  <button
                    type="button"
                    key={`${item.engine}-${item.version}`}
                    role="option"
                    aria-selected={selected}
                    className={`vx-row ${selected ? "active" : ""}`}
                    onClick={() => setVersion(item.version)}
                  >
                    {selected && <span className="news-active-bar" aria-hidden="true" />}
                    <span className="vx-row-id">{item.version}</span>
                    <span className="vx-row-end">
                      {badge && <span className={`status-badge ${badge.cls}`}>{badge.label}</span>}
                      {item.java_major && <span className="vx-row-meta">Java {item.java_major}</span>}
                    </span>
                  </button>
                );
              })}
              {searchedVersions.length === 0 && (
                <div className="vx-empty">{vi ? "Không có phiên bản phù hợp." : "No matching version."}</div>
              )}
            </div>

            <div className="vx-footer">
              {selectedEntry?.status === "blocked" && (
                <div className="inline-note warn">{t(lang, "securityBlocked1214")}</div>
              )}
              {errorKey && <div className="inline-note error">{t(lang, errorKey)}</div>}
              <button
                type="button"
                className="btn-primary vx-apply"
                onClick={() => void handleApply()}
                disabled={saving}
              >
                {t(lang, "apply")} · {selectedVersion}
              </button>
            </div>
          </aside>
        </div>
      </div>
    </div>
  );
}

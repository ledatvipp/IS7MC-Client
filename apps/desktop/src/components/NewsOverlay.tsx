import { useCallback, useEffect, useState } from "react";
import is7mcLogo from "../assets/is7mc-logo.png";
import { t } from "../i18n";
import type { Language, NewsEntry, NewsFeed, UpdateOffer } from "../types";

interface NewsOverlayProps {
  lang: Language;
  onFetchFeed: () => Promise<NewsFeed>;
  onCheckUpdate: () => Promise<UpdateOffer>;
  onApplyUpdate?: (offer: UpdateOffer) => Promise<void>;
  onOpenExternal?: (url: string) => Promise<void>;
  onClose: () => void;
}

const AUTOPLAY_MS = 14_000;

function categoryClass(cat: string): string {
  const lower = cat.toLowerCase();
  if (lower.includes("cập nhật") || lower.includes("update")) return "cat-update";
  if (lower.includes("sự kiện") || lower.includes("event")) return "cat-event";
  if (lower.includes("ưu đãi") || lower.includes("sale")) return "cat-event";
  return "cat-notice";
}

function AuthorAvatar({ src, name }: { src?: string | null; name: string }) {
  const [failed, setFailed] = useState(false);
  if (src && !failed) {
    return (
      <img
        src={src}
        alt={name}
        className="news-author-avatar"
        referrerPolicy="no-referrer"
        onError={() => setFailed(true)}
      />
    );
  }
  return <img src={is7mcLogo} alt={name} className="news-author-avatar fallback" />;
}

export function NewsOverlay({
  lang,
  onFetchFeed,
  onCheckUpdate,
  onApplyUpdate,
  onOpenExternal,
  onClose,
}: NewsOverlayProps) {
  const [feed, setFeed] = useState<NewsFeed | null>(null);
  const [loading, setLoading] = useState(true);
  const [activeIndex, setActiveIndex] = useState(0);
  const [paused, setPaused] = useState(false);
  const [updateMsg, setUpdateMsg] = useState<string | null>(null);
  const [checkingUpdate, setCheckingUpdate] = useState(false);
  const [pendingOffer, setPendingOffer] = useState<UpdateOffer | null>(null);
  const [applyingUpdate, setApplyingUpdate] = useState(false);

  const load = useCallback(async () => {
    setLoading(true);
    try {
      const data = await onFetchFeed();
      setFeed(data);
      setActiveIndex(0);
    } finally {
      setLoading(false);
    }
  }, [onFetchFeed]);

  useEffect(() => {
    void load();
    // Silently pre-check GitHub Releases so the update button is ready immediately.
    void onCheckUpdate()
      .then((offer) => {
        if (offer.available) {
          setPendingOffer(offer);
        }
      })
      .catch(() => {});
  }, [load, onCheckUpdate]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onClose]);

  const items: NewsEntry[] = feed?.items ?? [];
  const count = items.length;
  const goTo = useCallback(
    (idx: number) => {
      if (count === 0) return;
      setActiveIndex(((idx % count) + count) % count);
    },
    [count],
  );

  useEffect(() => {
    if (paused || count <= 1) return;
    const reduced =
      typeof window !== "undefined" &&
      window.matchMedia?.("(prefers-reduced-motion: reduce)").matches;
    if (reduced) return;

    const timer = window.setTimeout(() => goTo(activeIndex + 1), AUTOPLAY_MS);
    return () => window.clearTimeout(timer);
  }, [paused, count, activeIndex, goTo]);

  const handleCheckUpdate = async () => {
    setCheckingUpdate(true);
    try {
      const offer = await onCheckUpdate();
      setPendingOffer(offer.available ? offer : null);
      setUpdateMsg(
        offer.available && offer.target_version
          ? lang === "vi"
            ? `Có bản mới từ GitHub: v${offer.target_version} (${offer.channel})`
            : `GitHub update available: v${offer.target_version} (${offer.channel})`
          : lang === "vi"
            ? `Đang dùng bản mới nhất v${offer.current_version} (${offer.channel})`
            : `Up to date: v${offer.current_version} (${offer.channel})`,
      );
    } finally {
      setCheckingUpdate(false);
    }
  };

  const handleApplyUpdate = async () => {
    if (!pendingOffer || !onApplyUpdate) return;
    setApplyingUpdate(true);
    try {
      await onApplyUpdate(pendingOffer);
      setUpdateMsg(
        lang === "vi"
          ? "Đã tải, xác thực SHA-256 và đang khởi động lại launcher..."
          : "Verified SHA-256 and restarting updated launcher...",
      );
    } catch {
      setUpdateMsg(
        lang === "vi"
          ? "Cập nhật tự động thất bại — hãy kiểm tra SHA-256 hoặc tải từ GitHub."
          : "Auto-update failed — please verify SHA-256 or download from GitHub.",
      );
    } finally {
      setApplyingUpdate(false);
    }
  };

  const active = items[activeIndex] ?? items[0];

  return (
    <div
      className="news-overlay"
      role="dialog"
      aria-modal="true"
      aria-label={lang === "vi" ? "Tin tức mới nhất" : "Latest News"}
    >
      <div className="news-overlay-inner">
        {/* ── Exact Website-IS7MC Header ── */}
        <header className="news-header">
          <div>
            <span className="news-eyebrow">
              <span className="eyebrow-line" aria-hidden="true" />
              01 //
            </span>
            <h2 className="news-title">
              <span>{t(lang, "newsTitleSolid")} </span>
              <span className="text-stroke-amber">{t(lang, "newsTitleOutline")}</span>
            </h2>
          </div>

          <div className="news-header-right">
            <p className="news-subtitle">{t(lang, "newsSubtitle")}</p>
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
          </div>
        </header>

        {/* ── Main 2-Column Sharp Obsidian News Deck ── */}
        <div
          className="news-deck"
          onMouseEnter={() => setPaused(true)}
          onMouseLeave={() => setPaused(false)}
        >
          {/* Left Pane (64%): Article Reader */}
          <div className="news-reader">
            <div className="news-channel-bar">
              <div className="news-channel-left">
                <span className="news-hash" aria-hidden="true">#</span>
                <span className="news-channel-name">
                  {active?.category ?? (lang === "vi" ? "Thông Báo" : "Notices")}
                </span>
                {feed && (
                  <span className={`news-sync-pill ${feed.live_synced ? "live" : "local"}`}>
                    {feed.live_synced
                      ? lang === "vi"
                        ? "TRỰC TIẾP"
                        : "LIVE"
                      : lang === "vi"
                        ? "CHANGELOG"
                        : "CHANGELOG"}
                  </span>
                )}
              </div>

              <div className="news-channel-nav">
                {active?.url &&
                  (onOpenExternal ? (
                    <button
                      type="button"
                      className="news-discord-link"
                      onClick={() => void onOpenExternal(active.url!)}
                    >
                      <span>
                        {active.source === "is7mc-discord"
                          ? lang === "vi"
                            ? "Mở trên Discord"
                            : "Open Discord"
                          : active.source === "github-release" ||
                              active.source === "github-changelog"
                            ? lang === "vi"
                              ? "Mở trên GitHub"
                              : "Open GitHub"
                            : lang === "vi"
                              ? "Mở trang tin"
                              : "Open Web"}
                      </span>
                      <svg width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.2">
                        <path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6" />
                        <polyline points="15 3 21 3 21 9" />
                        <line x1="10" y1="14" x2="21" y2="3" />
                      </svg>
                    </button>
                  ) : (
                    <a
                      href={active.url}
                      target="_blank"
                      rel="noopener noreferrer"
                      className="news-discord-link"
                    >
                      <span>
                        {active.source === "is7mc-discord"
                          ? lang === "vi"
                            ? "Mở trên Discord"
                            : "Open Discord"
                          : active.source === "github-release" ||
                              active.source === "github-changelog"
                            ? lang === "vi"
                              ? "Mở trên GitHub"
                              : "Open GitHub"
                            : lang === "vi"
                              ? "Mở trang tin"
                              : "Open Web"}
                      </span>
                      <svg width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.2">
                        <path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6" />
                        <polyline points="15 3 21 3 21 9" />
                        <line x1="10" y1="14" x2="21" y2="3" />
                      </svg>
                    </a>
                  ))}
                {onOpenExternal && (
                  <button
                    type="button"
                    className="news-discord-link"
                    onClick={() =>
                      void onOpenExternal("https://github.com/ledatvipp/IS7MC-Client/releases")
                    }
                  >
                    <span>GitHub</span>
                  </button>
                )}
                <button
                  type="button"
                  className="news-nav-btn"
                  aria-label={lang === "vi" ? "Tin trước" : "Previous"}
                  onClick={() => goTo(activeIndex - 1)}
                  disabled={count <= 1}
                >
                  <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.2">
                    <polyline points="15 18 9 12 15 6" />
                  </svg>
                </button>
                <span className="news-counter">
                  {count > 0 ? `${activeIndex + 1}/${count}` : "0/0"}
                </span>
                <button
                  type="button"
                  className="news-nav-btn"
                  aria-label={lang === "vi" ? "Tin kế tiếp" : "Next"}
                  onClick={() => goTo(activeIndex + 1)}
                  disabled={count <= 1}
                >
                  <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.2">
                    <polyline points="9 18 15 12 9 6" />
                  </svg>
                </button>
              </div>
            </div>

            <div className="news-article-scroll">
              {loading ? (
                <div className="news-empty">
                  {lang === "vi"
                    ? "Đang đồng bộ tin tức & nhật ký cập nhật..."
                    : "Syncing news & changelogs..."}
                </div>
              ) : active ? (
                <article key={active.id} className="news-article">
                  <AuthorAvatar src={active.author_avatar} name={active.author_name} />
                  <div className="news-article-body">
                    <div className="news-author-row">
                      <span className="news-author-name">{active.author_name}</span>
                      <span className="news-date">{active.date_label}</span>
                    </div>

                    <h3 className="news-article-title">{active.title}</h3>

                    <div className="news-paragraphs">
                      {active.body_lines.map((line, i) => (
                        <p key={i}>{line}</p>
                      ))}
                    </div>

                    {active.code_chips.length > 0 && (
                      <div className="news-codes">
                        {active.code_chips.map((code, i) => (
                          <code key={i} className="news-code-chip">
                            {code}
                          </code>
                        ))}
                      </div>
                    )}

                    {active.tags.length > 0 && (
                      <div className="news-tags">
                        {active.tags.map((tag, i) => (
                          <span key={i} className="news-tag-pill">
                            {tag}
                          </span>
                        ))}
                      </div>
                    )}
                  </div>
                </article>
              ) : (
                <div className="news-empty">
                  {lang === "vi" ? "Chưa có bản tin mới." : "No updates available."}
                </div>
              )}
            </div>

            <div className="news-progress-track" aria-hidden="true">
              {!paused && count > 1 && active && (
                <div key={active.id} className="news-progress-bar" />
              )}
            </div>
          </div>

          {/* Right Pane (36%): News List */}
          <aside className="news-sidebar">
            <div className="news-sidebar-head">
              <span className="news-sidebar-title">{t(lang, "newsListHeader")}</span>
              <span className="news-sidebar-count">{count} TIN</span>
            </div>

            <div className="news-list-scroll">
              {items.map((item, idx) => {
                const isActive = idx === activeIndex;
                return (
                  <button
                    key={item.id}
                    type="button"
                    className={`news-list-item ${isActive ? "active" : ""}`}
                    onClick={() => setActiveIndex(idx)}
                  >
                    {isActive && <span className="news-active-bar" aria-hidden="true" />}
                    <div className="news-item-top">
                      <div className="news-item-meta">
                        <span className="news-item-num">
                          {String(idx + 1).padStart(2, "0")} //
                        </span>
                        <span className={`news-cat-badge ${categoryClass(item.category)}`}>
                          {item.category}
                        </span>
                      </div>
                      <span className="news-item-date">{item.short_date}</span>
                    </div>
                    <h4 className="news-item-title">{item.title}</h4>
                  </button>
                );
              })}
            </div>

            <div className="news-sidebar-footer">
              {updateMsg && <p className="news-update-note">{updateMsg}</p>}
              {pendingOffer?.available && pendingOffer.download_url && pendingOffer.sha256 && onApplyUpdate && (
                <button
                  type="button"
                  className="btn-primary sm"
                  style={{ width: "100%", marginBottom: 6 }}
                  onClick={() => void handleApplyUpdate()}
                  disabled={applyingUpdate}
                >
                  {applyingUpdate
                    ? lang === "vi"
                      ? "Đang tải & xác thực..."
                      : "Downloading & verifying..."
                    : lang === "vi"
                      ? `Tải & Cập nhật v${pendingOffer.target_version ?? ""}`
                      : `Update to v${pendingOffer.target_version ?? ""}`}
                </button>
              )}
              {pendingOffer?.release_url && onOpenExternal && (
                <button
                  type="button"
                  className="btn-ghost subtle"
                  style={{ width: "100%", marginBottom: 6, height: 28, fontSize: 11 }}
                  onClick={() => void onOpenExternal(pendingOffer.release_url!)}
                >
                  {lang === "vi" ? "Xem trên GitHub" : "View on GitHub"}
                </button>
              )}
              <button
                type="button"
                className="news-footer-btn"
                onClick={() => void handleCheckUpdate()}
                disabled={checkingUpdate}
              >
                <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.4">
                  <line x1="12" y1="5" x2="12" y2="19" />
                  <line x1="5" y1="12" x2="19" y2="12" />
                </svg>
                <span>
                  {checkingUpdate
                    ? lang === "vi"
                      ? "ĐANG KIỂM TRA..."
                      : "CHECKING..."
                    : t(lang, "newsCheckUpdate")}
                </span>
              </button>
            </div>
          </aside>
        </div>
      </div>
    </div>
  );
}

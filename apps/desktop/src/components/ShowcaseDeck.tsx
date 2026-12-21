import { useState } from "react";
import { PROMO_BANNER } from "../promoConfig";
import type { Language, ServerStatusSnapshot } from "../types";

interface ShowcaseDeckProps {
  serverStatus?: ServerStatusSnapshot;
  lang: Language;
  pausedExternally?: boolean;
  onCopyIp?: () => void;
  onOpenExternal?: (url: string) => void;
}

export function ShowcaseDeck({
  serverStatus,
  lang,
  onCopyIp,
  onOpenExternal,
}: ShowcaseDeckProps) {
  const [collapsed, setCollapsed] = useState(false);

  const state = serverStatus?.state ?? "unknown";
  const badgeText =
    state === "online" ? "ONLINE" : state === "offline" ? "OFFLINE" : "CHECKING";

  const hudText = (() => {
    if (state === "online") {
      const parts: string[] = ["ONLINE"];
      if (serverStatus?.latency_ms != null) {
        parts.push(`PING ${serverStatus.latency_ms}ms`);
      }
      if (serverStatus?.players_online != null) {
        const cap =
          serverStatus.players_max != null
            ? `${serverStatus.players_online}/${serverStatus.players_max}`
            : `${serverStatus.players_online}`;
        parts.push(cap);
      }
      return parts.join(" · ");
    }
    if (state === "offline") {
      return lang === "vi" ? "MÁY CHỦ NGOẠI TUYẾN" : "SERVER OFFLINE";
    }
    return lang === "vi" ? "ĐANG KIỂM TRA" : "CHECKING STATUS";
  })();

  const toggleTitle = collapsed
    ? lang === "vi"
      ? "Mở rộng bảng quảng cáo"
      : "Expand server banner"
    : lang === "vi"
      ? "Thu nhỏ bảng quảng cáo"
      : "Collapse server banner";

  return (
    <div className={`showcase-wrap hero-rise-panel ${collapsed ? "is-collapsed" : ""}`}>
      <div className="showcase-halo" aria-hidden="true" />
      <div className={`showcase-deck ${collapsed ? "collapsed" : ""}`}>
        {/* Window Header — Red / Amber / Green dots all toggle collapse */}
        <div className="showcase-header">
          <div className="showcase-dots">
            <button
              type="button"
              className="dot-btn rose"
              onClick={() => setCollapsed((c) => !c)}
              aria-expanded={!collapsed}
              aria-label={toggleTitle}
              title={toggleTitle}
            />
            <button
              type="button"
              className="dot-btn amber"
              onClick={() => setCollapsed((c) => !c)}
              aria-expanded={!collapsed}
              aria-label={toggleTitle}
              title={toggleTitle}
            />
            <button
              type="button"
              className="dot-btn emerald"
              onClick={() => setCollapsed((c) => !c)}
              aria-expanded={!collapsed}
              aria-label={toggleTitle}
              title={toggleTitle}
            />
          </div>

          <button
            type="button"
            className="showcase-pill-center interactive"
            onClick={() => setCollapsed((c) => !c)}
            aria-expanded={!collapsed}
            title={toggleTitle}
          >
            <svg width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.2" aria-hidden="true">
              <polygon points="12 2 22 8.5 22 15.5 12 22 2 15.5 2 8.5 12 2" />
            </svg>
            <span>IS7MC // 1.21.X+</span>
          </button>

          <span className={`showcase-live-badge ${state}`}>
            <span className="live-dot-wrap" aria-hidden="true">
              {state === "online" && <span className="live-ping" />}
              <span className="live-dot" />
            </span>
            {badgeText}
          </span>
        </div>

        {/* Collapsible IS7MC Server Promo Banner */}
        <div className={`showcase-collapsible ${collapsed ? "collapsed" : ""}`}>
          <div className="showcase-collapsible-inner">
            <div className="showcase-media promo-media">
              <img
                src={PROMO_BANNER.image}
                alt={lang === "vi" ? PROMO_BANNER.titleVi : PROMO_BANNER.titleEn}
                className="showcase-img active"
                draggable={false}
              />
              <div className="showcase-scrim promo-scrim" aria-hidden="true" />
              <div className="promo-grid-overlay" aria-hidden="true" />

              {/* Strictly real SLP telemetry pill */}
              <span className={`showcase-hud-pill ${state}`}>
                <span className="hud-dot" aria-hidden="true" />
                {hudText}
              </span>

              <div className="showcase-caption promo-caption">
                <div className="promo-copy">
                  <span className="showcase-mode-chip">
                    {lang === "vi" ? PROMO_BANNER.badgeVi : PROMO_BANNER.badgeEn}
                  </span>
                  <p className="promo-title">
                    {lang === "vi" ? PROMO_BANNER.titleVi : PROMO_BANNER.titleEn}
                  </p>
                  <p className="promo-subtitle">
                    {lang === "vi" ? PROMO_BANNER.subtitleVi : PROMO_BANNER.subtitleEn}
                  </p>
                </div>
              </div>
            </div>

            {/* Compact Server Promo Action Bar */}
            <div className="promo-footer">
              <button
                type="button"
                className="promo-action-btn primary"
                onClick={() => onCopyIp?.()}
              >
                <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.1" aria-hidden="true">
                  <rect x="9" y="9" width="13" height="13" rx="2" />
                  <path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1" />
                </svg>
                <span>{PROMO_BANNER.serverIp}</span>
              </button>
              <button
                type="button"
                className="promo-action-btn"
                onClick={() => onOpenExternal?.(PROMO_BANNER.websiteUrl)}
              >
                {lang === "vi" ? "Trang chủ" : "Website"}
              </button>
              <button
                type="button"
                className="promo-action-btn"
                onClick={() => onOpenExternal?.(PROMO_BANNER.discordUrl)}
              >
                Discord
              </button>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}

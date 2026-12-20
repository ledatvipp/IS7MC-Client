import { useEffect, useState } from "react";
import modeGlobal from "../assets/mode-global.png";
import modeSkyblock from "../assets/mode-skyblock.png";
import modeSurvival from "../assets/mode-survival.png";
import modeTutien from "../assets/mode-tutien.webp";
import type { Language, ServerStatusSnapshot } from "../types";

interface ShowcaseDeckProps {
  serverStatus?: ServerStatusSnapshot;
  lang: Language;
  pausedExternally?: boolean;
}

const SLIDES = [
  {
    id: "global",
    src: modeGlobal,
    tabVi: "01. SẢNH CHÍNH",
    tabEn: "01. MAIN LOBBY",
    altVi: "IS7MC — Sảnh chính & Cổng chào Máy Chủ",
    altEn: "IS7MC — Main Lobby & Server Hub",
  },
  {
    id: "skyblock",
    src: modeSkyblock,
    tabVi: "02. SKYBLOCK",
    tabEn: "02. SKYBLOCK",
    altVi: "IS7MC — Cụm SkyBlock Đảo Bay Trên Không",
    altEn: "IS7MC — SkyBlock Floating Islands",
  },
  {
    id: "survival",
    src: modeSurvival,
    tabVi: "03. SURVIVAL",
    tabEn: "03. SURVIVAL",
    altVi: "IS7MC — Cụm Survival Sinh Tồn Thế Giới Mở",
    altEn: "IS7MC — Open-World Survival SMP",
  },
  {
    id: "tutien",
    src: modeTutien,
    tabVi: "04. TU TIÊN",
    tabEn: "04. CULTIVATION",
    altVi: "IS7MC — Cụm Tu Tiên Đột Phá Cảnh Giới",
    altEn: "IS7MC — Cultivation Realm Progression",
  },
] as const;

export function ShowcaseDeck({
  serverStatus,
  lang,
  pausedExternally = false,
}: ShowcaseDeckProps) {
  const [index, setIndex] = useState(0);
  const [paused, setPaused] = useState(false);

  useEffect(() => {
    if (paused || pausedExternally) return;
    const reduced =
      typeof window !== "undefined" &&
      window.matchMedia?.("(prefers-reduced-motion: reduce)").matches;
    if (reduced) return;

    const timer = window.setInterval(() => {
      setIndex((prev) => (prev + 1) % SLIDES.length);
    }, 5000);
    return () => window.clearInterval(timer);
  }, [paused, pausedExternally]);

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

  const activeSlide = SLIDES[index];

  return (
    <div
      className="showcase-wrap hero-rise-panel"
      onMouseEnter={() => setPaused(true)}
      onMouseLeave={() => setPaused(false)}
    >
      <div className="showcase-halo" aria-hidden="true" />
      <div className="showcase-deck">
        {/* Elevated macOS-style Glass Header */}
        <div className="showcase-header">
          <div className="showcase-dots" aria-hidden="true">
            <span className="dot rose" />
            <span className="dot amber" />
            <span className="dot emerald" />
          </div>

          <div className="showcase-pill-center">
            <svg width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.2" aria-hidden="true">
              <polygon points="12 2 22 8.5 22 15.5 12 22 2 15.5 2 8.5 12 2" />
            </svg>
            <span>IS7MC // 1.21.X+</span>
          </div>

          <span className={`showcase-live-badge ${state}`}>
            <span className="live-dot-wrap" aria-hidden="true">
              {state === "online" && <span className="live-ping" />}
              <span className="live-dot" />
            </span>
            {badgeText}
          </span>
        </div>

        {/* 16:9 Real IS7MC Screenshot Gallery */}
        <div className="showcase-media">
          {SLIDES.map((slide, i) => (
            <img
              key={slide.id}
              src={slide.src}
              alt={lang === "vi" ? slide.altVi : slide.altEn}
              className={`showcase-img ${i === index ? "active" : ""}`}
              draggable={false}
            />
          ))}
          <div className="showcase-scrim" aria-hidden="true" />

          {/* Strictly real SLP telemetry pill */}
          <span className={`showcase-hud-pill ${state}`}>
            <span className="hud-dot" aria-hidden="true" />
            {hudText}
          </span>

          <div className="showcase-caption">
            <div>
              <span className="showcase-mode-chip">
                {lang === "vi" ? activeSlide.tabVi : activeSlide.tabEn}
              </span>
              <p className="showcase-mode-title">
                {lang === "vi" ? activeSlide.altVi : activeSlide.altEn}
              </p>
            </div>
            <span className="showcase-counter">
              {index + 1} / {SLIDES.length}
            </span>
          </div>
        </div>

        {/* 4 Switcher Tabs */}
        <div className="showcase-tabs" role="tablist" aria-label={lang === "vi" ? "Cụm chơi IS7MC" : "IS7MC Game Modes"}>
          {SLIDES.map((slide, i) => {
            const active = i === index;
            return (
              <button
                key={slide.id}
                type="button"
                role="tab"
                aria-selected={active}
                className={`showcase-tab ${active ? "active" : ""}`}
                onClick={() => setIndex(i)}
              >
                {lang === "vi" ? slide.tabVi : slide.tabEn}
                {active && <span className="showcase-tab-bar" aria-hidden="true" />}
              </button>
            );
          })}
        </div>
      </div>
    </div>
  );
}

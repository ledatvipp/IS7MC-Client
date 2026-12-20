import { useState } from "react";

interface PlayerHeadProps {
  name: string | null;
  size?: number;
  className?: string;
}

const VALID_MC_NAME = /^[A-Za-z0-9_]{3,16}$/;

/** Crisp 8x8 pixel-art Steve head fallback when offline or no player is selected. */
function SteveHeadSvg({ size }: { size: number }) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 8 8"
      shapeRendering="crispEdges"
      aria-hidden="true"
      className="player-head-svg"
    >
      {/* Base skin */}
      <rect width="8" height="8" fill="#b78a6a" />
      {/* Hair */}
      <rect x="0" y="0" width="8" height="2" fill="#4a3121" />
      <rect x="0" y="2" width="1" height="1" fill="#4a3121" />
      <rect x="7" y="2" width="1" height="1" fill="#4a3121" />
      {/* Shade around hair */}
      <rect x="1" y="2" width="6" height="1" fill="#c69878" />
      {/* Eyes */}
      <rect x="1" y="4" width="1" height="1" fill="#f1f5f9" />
      <rect x="2" y="4" width="1" height="1" fill="#4f46e5" />
      <rect x="5" y="4" width="1" height="1" fill="#4f46e5" />
      <rect x="6" y="4" width="1" height="1" fill="#f1f5f9" />
      {/* Nose */}
      <rect x="3" y="5" width="2" height="1" fill="#9a6b4f" />
      {/* Beard / Smile */}
      <rect x="2" y="6" width="1" height="1" fill="#6b442a" />
      <rect x="5" y="6" width="1" height="1" fill="#6b442a" />
      <rect x="2" y="7" width="4" height="1" fill="#6b442a" />
      <rect x="3" y="6" width="2" height="1" fill="#8b5d40" />
    </svg>
  );
}

export function PlayerHead({ name, size = 24, className = "" }: PlayerHeadProps) {
  const [failedName, setFailedName] = useState<string | null>(null);
  const cleanName = name?.trim() ?? "";
  const canFetch = cleanName.length > 0 && VALID_MC_NAME.test(cleanName) && failedName !== cleanName;
  const radius = Math.max(4, Math.round(size * 0.24));

  return (
    <span
      className={`player-head-frame ${className}`.trim()}
      style={{ width: size, height: size, borderRadius: radius }}
      aria-hidden="true"
    >
      {canFetch ? (
        <img
          src={`https://mc-heads.net/avatar/${encodeURIComponent(cleanName)}/${size * 2}`}
          alt=""
          width={size}
          height={size}
          loading="eager"
          decoding="async"
          referrerPolicy="no-referrer"
          className="player-head-img"
          onError={() => setFailedName(cleanName)}
        />
      ) : (
        <SteveHeadSvg size={size} />
      )}
    </span>
  );
}

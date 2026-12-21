import type { Language, UpdateOffer } from "../types";

export interface UpdateActionButtonProps {
  variant: "sidebar" | "settings";
  lang: Language;
  currentVersion: string;
  offer: UpdateOffer | null;
  checking: boolean;
  applying: boolean;
  statusNote: string | null;
  isError?: boolean;
  onCheck: () => void;
  onApply: () => void;
  onOpenExternal?: (url: string) => Promise<void>;
}

function OrbitSyncIcon({ spinning }: { spinning: boolean }) {
  return (
    <svg
      className={`is7-orbit-icon ${spinning ? "spinning" : ""}`}
      width="15"
      height="15"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2.1"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <path d="M21 12a9 9 0 0 0-9-9 9.75 9.75 0 0 0-6.74 2.74L3 8" />
      <path d="M3 3v5h5" />
      <path d="M3 12a9 9 0 0 0 9 9 9.75 9.75 0 0 0 6.74-2.74L21 16" />
      <path d="M16 16h5v5" />
    </svg>
  );
}

function DownloadSparkIcon() {
  return (
    <svg
      className="is7-spark-icon"
      width="15"
      height="15"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2.3"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <path d="M12 3v12" />
      <path d="m7 10 5 5 5-5" />
      <path d="M5 20h14" />
    </svg>
  );
}

export function UpdateActionButton({
  variant,
  lang,
  currentVersion,
  offer,
  checking,
  applying,
  statusNote,
  isError = false,
  onCheck,
  onApply,
  onOpenExternal,
}: UpdateActionButtonProps) {
  const hasOffer = Boolean(offer?.available && offer.target_version);
  const canAutoApply = Boolean(hasOffer && offer?.download_url && offer?.sha256);
  const checkedUpToDate = Boolean(offer && !offer.available && !checking);
  const effectiveCurrent = offer?.current_version || currentVersion;

  return (
    <div
      className={`is7-update-card ${variant} ${hasOffer ? "has-offer" : ""} ${
        checking ? "is-checking" : ""
      } ${applying ? "is-applying" : ""}`}
    >
      <span className="is7-corner tl" aria-hidden="true" />
      <span className="is7-corner tr" aria-hidden="true" />
      <span className="is7-corner bl" aria-hidden="true" />
      <span className="is7-corner br" aria-hidden="true" />

      {hasOffer && offer ? (
        <>
          <div className="is7-update-head">
            <span className="is7-update-delta">
              <span className="is7-live-dot amber" aria-hidden="true" />
              <span>
                v{effectiveCurrent} <span aria-hidden="true">→</span> v{offer.target_version}
              </span>
            </span>
            {offer.sha256 ? (
              <span className="is7-sha-badge" title="Verified SHA-256 checksum available">
                <svg width="10" height="10" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.6" aria-hidden="true">
                  <path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z" />
                  <path d="m9 12 2 2 4-4" />
                </svg>
                SHA-256
              </span>
            ) : (
              <span className="is7-sha-badge warn">
                {lang === "vi" ? "THỦ CÔNG" : "MANUAL"}
              </span>
            )}
          </div>

          {applying ? (
            <div className="is7-update-progress-wrap" role="status" aria-live="polite">
              <div className="is7-update-progress-track">
                <span className="is7-update-progress-bar" />
              </div>
              <span className="is7-update-progress-text">
                {lang === "vi"
                  ? "Đang tải, xác thực SHA-256 & khởi động lại..."
                  : "Downloading, verifying SHA-256 & restarting..."}
              </span>
            </div>
          ) : canAutoApply ? (
            <button
              type="button"
              className="is7-update-cta"
              onClick={onApply}
              disabled={checking || applying}
            >
              <span className="is7-cta-sheen" aria-hidden="true" />
              <DownloadSparkIcon />
              <span>
                {lang === "vi"
                  ? `Tải & Cập nhật v${offer.target_version}`
                  : `Update to v${offer.target_version}`}
              </span>
            </button>
          ) : (
            offer.release_url &&
            onOpenExternal && (
              <button
                type="button"
                className="is7-update-cta"
                onClick={() => void onOpenExternal(offer.release_url!)}
              >
                <span className="is7-cta-sheen" aria-hidden="true" />
                <DownloadSparkIcon />
                <span>
                  {lang === "vi"
                    ? `Tải v${offer.target_version} từ GitHub`
                    : `Get v${offer.target_version} on GitHub`}
                </span>
              </button>
            )
          )}

          <div className="is7-update-subrow">
            {offer.release_url && onOpenExternal ? (
              <button
                type="button"
                className="is7-update-link-btn"
                onClick={() => void onOpenExternal(offer.release_url!)}
              >
                <svg width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.2" aria-hidden="true">
                  <path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6" />
                  <polyline points="15 3 21 3 21 9" />
                  <line x1="10" y1="14" x2="21" y2="3" />
                </svg>
                GitHub
              </button>
            ) : (
              <span className="is7-update-channel">{offer.channel}</span>
            )}
            <button
              type="button"
              className="is7-update-recheck-btn"
              onClick={onCheck}
              disabled={checking || applying}
              aria-label={lang === "vi" ? "Kiểm tra lại cập nhật" : "Recheck for updates"}
              title={lang === "vi" ? "Kiểm tra lại" : "Recheck"}
            >
              <OrbitSyncIcon spinning={checking} />
            </button>
          </div>
        </>
      ) : (
        <button
          type="button"
          className={`is7-update-check-btn ${checkedUpToDate ? "up-to-date" : ""}`}
          onClick={onCheck}
          disabled={checking || applying}
        >
          {checking && <span className="is7-check-scan" aria-hidden="true" />}
          <OrbitSyncIcon spinning={checking} />
          <span className="is7-update-check-label">
            {checking
              ? lang === "vi"
                ? "Đang đối chiếu GitHub Releases..."
                : "Checking GitHub Releases..."
              : lang === "vi"
                ? "KIỂM TRA CẬP NHẬT"
                : "CHECK UPDATES"}
          </span>
          <span className={`is7-ver-chip ${checkedUpToDate ? "ok" : ""}`}>
            <span
              className={`is7-live-dot ${checkedUpToDate ? "emerald" : checking ? "cyan" : "dim"}`}
              aria-hidden="true"
            />
            {checkedUpToDate
              ? lang === "vi"
                ? `v${effectiveCurrent} · Mới nhất`
                : `v${effectiveCurrent} · Up to date`
              : `v${effectiveCurrent}`}
          </span>
        </button>
      )}

      {statusNote && (
        <p className={`is7-update-note ${isError ? "is-error" : ""}`} role="status">
          {statusNote}
        </p>
      )}
    </div>
  );
}

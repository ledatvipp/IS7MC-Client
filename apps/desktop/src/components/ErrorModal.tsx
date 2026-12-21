import { useState } from "react";
import { t } from "../i18n";
import type { Language, LauncherError } from "../types";

interface ErrorModalProps {
  lang: Language;
  error: LauncherError;
  onRetry?: () => void;
  onOpenAccount?: () => void;
  onSwitchClassic?: () => void;
  onOpenExternal?: (url: string) => Promise<void>;
  onClose: () => void;
}

export function ErrorModal({
  lang,
  error,
  onRetry,
  onOpenAccount,
  onSwitchClassic,
  onOpenExternal,
  onClose,
}: ErrorModalProps) {
  const [showDetails, setShowDetails] = useState(false);

  return (
    <div
      className="modal-backdrop"
      role="alertdialog"
      aria-modal="true"
      aria-label={error.code}
      onClick={onClose}
    >
      <div className="modal-card compact" onClick={(e) => e.stopPropagation()}>
        <div className="modal-top-accent error" aria-hidden="true" />
        <div className="modal-header">
          <div style={{ display: "flex", alignItems: "center", gap: 12 }}>
            <span className="error-icon-box" aria-hidden="true">
              <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.1">
                <circle cx="12" cy="12" r="10" />
                <line x1="12" y1="8" x2="12" y2="12" />
                <line x1="12" y1="16" x2="12.01" y2="16" />
              </svg>
            </span>
            <div>
              <span className="modal-kicker error">SYSTEM // NOTICE</span>
              <h2 className="modal-title" style={{ fontSize: 17 }}>
                {error.code}
              </h2>
            </div>
          </div>
          <button type="button" className="modal-close" onClick={onClose} aria-label={t(lang, "close")}>
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.1">
              <line x1="18" y1="6" x2="6" y2="18" />
              <line x1="6" y1="6" x2="18" y2="18" />
            </svg>
          </button>
        </div>

        <div className="modal-body">
          <div className="inline-note error">{t(lang, error.message_key)}</div>

          <div className="action-wrap">
            {error.retry_hint === "open_account" && onOpenAccount && (
              <button type="button" className="btn-primary" onClick={onOpenAccount}>
                {t(lang, "account")}
              </button>
            )}
            {error.retry_hint === "switch_classic" && onSwitchClassic && (
              <button type="button" className="btn-ghost" onClick={onSwitchClassic}>
                {t(lang, "switchClassic")}
              </button>
            )}
            {onRetry && (
              <button type="button" className="btn-ghost" onClick={onRetry}>
                {t(lang, "retry")}
              </button>
            )}
            {onOpenExternal && (
              <button
                type="button"
                className="btn-ghost"
                onClick={() =>
                  void onOpenExternal(
                    `https://github.com/ledatvipp/IS7MC-Client/issues/new?template=bug_report.yml&title=${encodeURIComponent(`[Bug] ${error.code}`)}`,
                  )
                }
              >
                {lang === "vi" ? "Báo lỗi GitHub" : "Report on GitHub"}
              </button>
            )}
            <button type="button" className="btn-ghost" onClick={() => setShowDetails((s) => !s)}>
              {t(lang, "details")}
            </button>
          </div>

          {showDetails && (
            <div className="diag-box">
              {JSON.stringify(
                { code: error.code, key: error.message_key, context: error.context },
                null,
                2,
              )}
            </div>
          )}
        </div>

        <div className="modal-footer">
          <button type="button" className="btn-ghost" onClick={onClose}>
            {t(lang, "close")}
          </button>
        </div>
      </div>
    </div>
  );
}

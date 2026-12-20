import { useState } from "react";
import { t } from "../i18n";
import type { Language, LauncherError } from "../types";

interface ErrorModalProps {
  lang: Language;
  error: LauncherError;
  onRetry?: () => void;
  onOpenAccount?: () => void;
  onSwitchClassic?: () => void;
  onClose: () => void;
}

export function ErrorModal({
  lang,
  error,
  onRetry,
  onOpenAccount,
  onSwitchClassic,
  onClose,
}: ErrorModalProps) {
  const [showDetails, setShowDetails] = useState(false);

  return (
    <div className="modal-backdrop" role="alertdialog" aria-modal="true" aria-label={error.code}>
      <div className="modal-card">
        <div className="modal-header">
          <h2 className="modal-title" style={{ color: "var(--error)" }}>
            {error.code}
          </h2>
          <button className="modal-close" onClick={onClose} aria-label={t(lang, "close")}>
            ✕
          </button>
        </div>

        <div className="notice-box error">{t(lang, error.message_key)}</div>

        <div className="field-row" style={{ flexWrap: "wrap" }}>
          {error.retry_hint === "open_account" && onOpenAccount && (
            <button className="btn-primary-full" onClick={onOpenAccount}>
              {t(lang, "account")}
            </button>
          )}
          {error.retry_hint === "switch_classic" && onSwitchClassic && (
            <button className="btn-ghost" onClick={onSwitchClassic}>
              {t(lang, "switchClassic")}
            </button>
          )}
          {onRetry && (
            <button className="btn-ghost" onClick={onRetry}>
              {t(lang, "retry")}
            </button>
          )}
          <button className="btn-ghost" onClick={() => setShowDetails((s) => !s)}>
            {t(lang, "details")}
          </button>
        </div>

        {showDetails && (
          <div className="diag-details">
            {JSON.stringify(
              { code: error.code, key: error.message_key, context: error.context },
              null,
              2,
            )}
          </div>
        )}
      </div>
    </div>
  );
}

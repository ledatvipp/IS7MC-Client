import { useEffect, useState } from "react";
import { t } from "../i18n";
import type {
  AccountKind,
  AccountSummary,
  DeviceCodeChallenge,
  Language,
  LauncherError,
} from "../types";

interface AccountModalProps {
  lang: Language;
  accounts: AccountSummary[];
  activeAccountId: string | null;
  onCreateOffline: (name: string) => Promise<void>;
  onSelect: (id: string) => Promise<void>;
  onRemove: (id: string) => Promise<void>;
  onStartMicrosoft: () => Promise<DeviceCodeChallenge>;
  onClose: () => void;
}

/**
 * Corrected per plan section II / AGENTS.md:
 * Offline username input field is ONLY rendered when the Offline tab is selected.
 * Microsoft tab only triggers official OAuth Device Code flow (never password fields).
 */
export function AccountModal({
  lang,
  accounts,
  activeAccountId,
  onCreateOffline,
  onSelect,
  onRemove,
  onStartMicrosoft,
  onClose,
}: AccountModalProps) {
  const [tab, setTab] = useState<AccountKind>("microsoft");
  const [offlineName, setOfflineName] = useState("");
  const [busy, setBusy] = useState(false);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);
  const [challenge, setChallenge] = useState<DeviceCodeChallenge | null>(null);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onClose]);

  const handleCreateOffline = async () => {
    setErrorMsg(null);
    setBusy(true);
    try {
      await onCreateOffline(offlineName);
      setOfflineName("");
    } catch (err) {
      const e = err as LauncherError;
      setErrorMsg(t(lang, e?.message_key ?? "error.offline_name_chars"));
    } finally {
      setBusy(false);
    }
  };

  const handleMicrosoft = async () => {
    setErrorMsg(null);
    setBusy(true);
    try {
      const ch = await onStartMicrosoft();
      setChallenge(ch);
    } catch (err) {
      const e = err as LauncherError;
      setErrorMsg(t(lang, e?.message_key ?? "error.ms_client_id_missing"));
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="modal-backdrop" role="dialog" aria-modal="true" aria-label={t(lang, "account")}>
      <div className="modal-card">
        <div className="modal-header">
          <h2 className="modal-title">{t(lang, "account")}</h2>
          <button className="modal-close" onClick={onClose} aria-label={t(lang, "close")}>
            ✕
          </button>
        </div>

        <div className="segmented" role="tablist">
          <button
            role="tab"
            aria-selected={tab === "microsoft"}
            className={`seg-btn ${tab === "microsoft" ? "active" : ""}`}
            onClick={() => {
              setTab("microsoft");
              setErrorMsg(null);
            }}
          >
            <svg width="14" height="14" viewBox="0 0 16 16" fill="currentColor" aria-hidden="true">
              <rect x="1" y="1" width="6.2" height="6.2" />
              <rect x="8.8" y="1" width="6.2" height="6.2" />
              <rect x="1" y="8.8" width="6.2" height="6.2" />
              <rect x="8.8" y="8.8" width="6.2" height="6.2" />
            </svg>
            <span>Microsoft</span>
          </button>
          <button
            role="tab"
            aria-selected={tab === "offline"}
            className={`seg-btn ${tab === "offline" ? "active" : ""}`}
            onClick={() => {
              setTab("offline");
              setErrorMsg(null);
            }}
          >
            <svg width="14" height="14" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
              <circle cx="12" cy="8" r="4.5" />
              <path d="M4 20c0-4 3.6-7 8-7s8 3 8 7" />
            </svg>
            <span>Offline</span>
          </button>
        </div>

        {tab === "microsoft" ? (
          <div className="field-group">
            <div className="notice-box">
              <strong>{t(lang, "msTitle")}</strong>
              <br />
              {t(lang, "msDesc")}
            </div>
            {challenge && (
              <div className="notice-box success">
                {challenge.verification_uri} — <strong>{challenge.user_code}</strong>
              </div>
            )}
            <button className="btn-primary-full" onClick={handleMicrosoft} disabled={busy}>
              {t(lang, "msStart")}
            </button>
          </div>
        ) : (
          <div className="field-group">
            <div className="notice-box warn">
              <strong>{t(lang, "offlineTitle")}</strong>
              <br />
              {t(lang, "offlineWarn")}
            </div>
            <label className="field-label" htmlFor="offline-name-input">
              {t(lang, "offlinePlaceholder")}
            </label>
            <input
              id="offline-name-input"
              className="input-ctrl"
              type="text"
              maxLength={16}
              placeholder={t(lang, "offlinePlaceholder")}
              value={offlineName}
              onChange={(e) => setOfflineName(e.target.value)}
            />
            <button className="btn-primary-full" onClick={handleCreateOffline} disabled={busy}>
              {t(lang, "offlineCreate")}
            </button>
          </div>
        )}

        {errorMsg && <div className="notice-box error">{errorMsg}</div>}

        {accounts.length > 0 && (
          <div className="field-group">
            <span className="field-label">{t(lang, "savedAccounts")}</span>
            <div className="account-list">
              {accounts.map((acc) => {
                const isSelected = acc.account_id === activeAccountId;
                return (
                  <div
                    key={acc.account_id}
                    className={`account-item ${isSelected ? "selected" : ""}`}
                  >
                    <div>
                      <strong>{acc.display_name}</strong>{" "}
                      <span className="badge pending-test">{acc.kind}</span>
                    </div>
                    <div style={{ display: "flex", gap: 6 }}>
                      {isSelected ? (
                        <span className="badge stable">{t(lang, "active")}</span>
                      ) : (
                        <button className="btn-ghost" onClick={() => onSelect(acc.account_id)}>
                          {t(lang, "select")}
                        </button>
                      )}
                      <button className="btn-ghost" onClick={() => onRemove(acc.account_id)}>
                        {t(lang, "remove")}
                      </button>
                    </div>
                  </div>
                );
              })}
            </div>
          </div>
        )}
      </div>
    </div>
  );
}

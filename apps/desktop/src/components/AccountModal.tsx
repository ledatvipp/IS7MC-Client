import { useEffect, useState } from "react";
import { t } from "../i18n";
import { PlayerHead } from "./PlayerHead";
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
    <div
      className="modal-backdrop"
      role="dialog"
      aria-modal="true"
      aria-label={t(lang, "account")}
      onClick={onClose}
    >
      <div className="modal-card compact" onClick={(e) => e.stopPropagation()}>
        <div className="modal-top-accent" aria-hidden="true" />
        <div className="modal-header">
          <div>
            <span className="modal-kicker">01 // PLAYER IDENTITY</span>
            <h2 className="modal-title">{t(lang, "account")}</h2>
            <p className="modal-subtitle">
              {lang === "vi"
                ? "Tách biệt xác thực Microsoft OAuth và hồ sơ Offline cục bộ."
                : "Separated Microsoft OAuth and local Offline profiles."}
            </p>
          </div>
          <button type="button" className="modal-close" onClick={onClose} aria-label={t(lang, "close")}>
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.1">
              <line x1="18" y1="6" x2="6" y2="18" />
              <line x1="6" y1="6" x2="18" y2="18" />
            </svg>
          </button>
        </div>

        <div className="modal-body">
          <div className="segmented" role="tablist">
            <button
              type="button"
              role="tab"
              aria-selected={tab === "microsoft"}
              className={`seg-btn ${tab === "microsoft" ? "active" : ""}`}
              onClick={() => {
                setTab("microsoft");
                setErrorMsg(null);
              }}
            >
              <svg width="13" height="13" viewBox="0 0 16 16" fill="currentColor" aria-hidden="true">
                <rect x="1" y="1" width="6.2" height="6.2" />
                <rect x="8.8" y="1" width="6.2" height="6.2" />
                <rect x="1" y="8.8" width="6.2" height="6.2" />
                <rect x="8.8" y="8.8" width="6.2" height="6.2" />
              </svg>
              <span>Microsoft</span>
            </button>
            <button
              type="button"
              role="tab"
              aria-selected={tab === "offline"}
              className={`seg-btn ${tab === "offline" ? "active" : ""}`}
              onClick={() => {
                setTab("offline");
                setErrorMsg(null);
              }}
            >
              <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" aria-hidden="true">
                <circle cx="12" cy="8" r="4" />
                <path d="M4 20c0-4 3.6-7 8-7s8 3 8 7" />
              </svg>
              <span>Offline</span>
            </button>
          </div>

          {tab === "microsoft" ? (
            <div className="field-group">
              <div className="inline-note">
                <strong style={{ color: "var(--text-primary)" }}>{t(lang, "msTitle")}</strong>
                <br />
                {t(lang, "msDesc")}
              </div>
              {challenge && (
                <div className="inline-note success">
                  {challenge.verification_uri} — <strong>{challenge.user_code}</strong>
                </div>
              )}
              <button
                type="button"
                className="btn-primary"
                style={{ width: "100%" }}
                onClick={() => void handleMicrosoft()}
                disabled={busy}
              >
                {t(lang, "msStart")}
              </button>
            </div>
          ) : (
            <div className="field-group">
              <div className="inline-note warn">{t(lang, "offlineWarn")}</div>
              <label className="field-label" htmlFor="offline-name-input">
                {t(lang, "offlinePlaceholder")}
              </label>
              <div className="offline-input-row">
                <PlayerHead name={offlineName.trim() || null} size={36} />
                <input
                  id="offline-name-input"
                  className="input-ctrl"
                  type="text"
                  maxLength={16}
                  placeholder={t(lang, "offlinePlaceholder")}
                  value={offlineName}
                  onChange={(e) => setOfflineName(e.target.value)}
                />
              </div>
              <button
                type="button"
                className="btn-primary"
                style={{ width: "100%" }}
                onClick={() => void handleCreateOffline()}
                disabled={busy}
              >
                {t(lang, "offlineCreate")}
              </button>
            </div>
          )}

          {errorMsg && <div className="inline-note error">{errorMsg}</div>}

          {accounts.length > 0 && (
            <div className="field-group">
              <span className="field-label">02 // {t(lang, "savedAccounts").toUpperCase()}</span>
              <div className="account-list">
                {accounts.map((acc) => {
                  const isSelected = acc.account_id === activeAccountId;
                  return (
                    <div key={acc.account_id} className={`account-item ${isSelected ? "selected" : ""}`}>
                      <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
                        <PlayerHead name={acc.display_name} size={30} />
                        <div style={{ display: "flex", flexDirection: "column", gap: 2 }}>
                          <strong style={{ fontSize: 13 }}>{acc.display_name}</strong>
                          <span className="account-kind-label">{acc.kind.toUpperCase()}</span>
                        </div>
                      </div>
                      <div style={{ display: "flex", alignItems: "center", gap: 6 }}>
                        {isSelected ? (
                          <span className="status-badge stable">{t(lang, "active")}</span>
                        ) : (
                          <button type="button" className="btn-ghost" onClick={() => void onSelect(acc.account_id)}>
                            {t(lang, "select")}
                          </button>
                        )}
                        <button type="button" className="btn-ghost" onClick={() => void onRemove(acc.account_id)}>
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

        <div className="modal-footer">
          <button type="button" className="btn-ghost" onClick={onClose}>
            {t(lang, "close")}
          </button>
        </div>
      </div>
    </div>
  );
}

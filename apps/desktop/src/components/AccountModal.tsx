import { useEffect, useRef, useState } from "react";
import { t } from "../i18n";
import { PlayerHead } from "./PlayerHead";
import type {
  AccountKind,
  AccountSummary,
  DeviceCodeChallenge,
  Language,
  LauncherError,
  MicrosoftPollResult,
} from "../types";

interface AccountModalProps {
  lang: Language;
  accounts: AccountSummary[];
  activeAccountId: string | null;
  msClientId?: string | null;
  onCreateOffline: (name: string) => Promise<void>;
  onSelect: (id: string) => Promise<void>;
  onRemove: (id: string) => Promise<void>;
  onStartMicrosoft: () => Promise<DeviceCodeChallenge>;
  onPollMicrosoft: (operationId: string) => Promise<MicrosoftPollResult>;
  onSaveMsClientId: (clientId: string | null) => Promise<void>;
  onOpenExternal: (url: string) => Promise<void>;
  onMicrosoftComplete: () => Promise<void>;
  onClose: () => void;
}

export function AccountModal({
  lang,
  accounts,
  activeAccountId,
  msClientId,
  onCreateOffline,
  onSelect,
  onRemove,
  onStartMicrosoft,
  onPollMicrosoft,
  onSaveMsClientId,
  onOpenExternal,
  onMicrosoftComplete,
  onClose,
}: AccountModalProps) {
  const [tab, setTab] = useState<AccountKind>("microsoft");
  const [offlineName, setOfflineName] = useState("");
  const [busy, setBusy] = useState(false);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);
  const [challenge, setChallenge] = useState<DeviceCodeChallenge | null>(null);
  const [copiedCode, setCopiedCode] = useState(false);
  const [pollStatus, setPollStatus] = useState<string | null>(null);
  const [showClientIdConfig, setShowClientIdConfig] = useState(false);
  const [clientIdInput, setClientIdInput] = useState(msClientId ?? "");
  const pollTimerRef = useRef<number | null>(null);

  const stopPolling = () => {
    if (pollTimerRef.current !== null) {
      window.clearTimeout(pollTimerRef.current);
      pollTimerRef.current = null;
    }
  };

  useEffect(() => {
    return () => stopPolling();
  }, []);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        stopPolling();
        onClose();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onClose]);

  const schedulePoll = (opId: string, delaySecs: number) => {
    stopPolling();
    pollTimerRef.current = window.setTimeout(async () => {
      try {
        const res = await onPollMicrosoft(opId);
        if (res.state === "pending") {
          setPollStatus(
            lang === "vi"
              ? "Đang chờ bạn xác nhận đăng nhập trên trình duyệt..."
              : "Waiting for browser confirmation...",
          );
          schedulePoll(opId, delaySecs);
        } else if (res.state === "slow-down") {
          schedulePoll(opId, Math.min(delaySecs + 5, 30));
        } else if (res.state === "complete") {
          setChallenge(null);
          setPollStatus(
            lang === "vi"
              ? `Đăng nhập thành công: ${res.account?.display_name ?? ""}`
              : `Signed in as ${res.account?.display_name ?? ""}`,
          );
          await onMicrosoftComplete();
        } else {
          setChallenge(null);
          setPollStatus(null);
          setErrorMsg(
            t(lang, res.error?.message_key ?? "error.ms_oauth_bad_response"),
          );
        }
      } catch {
        setChallenge(null);
        setPollStatus(null);
        setErrorMsg(t(lang, "error.ms_oauth_unreachable"));
      }
    }, Math.max(2, delaySecs) * 1000);
  };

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
    setPollStatus(null);
    setBusy(true);
    try {
      const ch = await onStartMicrosoft();
      setChallenge(ch);
      setPollStatus(
        lang === "vi"
          ? "Mở liên kết và nhập mã bên trên, launcher đang tự kiểm tra..."
          : "Open the link and enter the code above; waiting for approval...",
      );
      schedulePoll(ch.operation_id, ch.interval_secs);
    } catch (err) {
      const e = err as LauncherError;
      setErrorMsg(t(lang, e?.message_key ?? "error.ms_client_id_missing"));
      if (e?.message_key === "error.ms_client_id_missing") {
        setShowClientIdConfig(true);
      }
    } finally {
      setBusy(false);
    }
  };

  const handleSaveClientId = async () => {
    setErrorMsg(null);
    setBusy(true);
    try {
      await onSaveMsClientId(clientIdInput.trim() || null);
      setShowClientIdConfig(false);
      setPollStatus(
        lang === "vi"
          ? "Đã lưu Azure Client ID. Giờ bạn có thể bấm Mở đăng nhập Microsoft."
          : "Azure Client ID saved. You can now start Microsoft sign-in.",
      );
    } finally {
      setBusy(false);
    }
  };

  const handleCopyCode = async () => {
    if (!challenge) return;
    try {
      await navigator.clipboard.writeText(challenge.user_code);
      setCopiedCode(true);
      window.setTimeout(() => setCopiedCode(false), 1500);
    } catch {
      // Ignore clipboard failures in restricted test environments.
    }
  };

  return (
    <div
      className="modal-backdrop"
      role="dialog"
      aria-modal="true"
      aria-label={t(lang, "account")}
      onClick={() => {
        stopPolling();
        onClose();
      }}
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
          <button
            type="button"
            className="modal-close"
            onClick={() => {
              stopPolling();
              onClose();
            }}
            aria-label={t(lang, "close")}
          >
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
                <div className="ms-code-card">
                  <span className="ms-code-label">
                    {lang === "vi" ? "MÃ XÁC NHẬN THIẾT BỊ" : "DEVICE CODE"}
                  </span>
                  <div className="ms-code-value">{challenge.user_code}</div>
                  <div className="ms-code-actions">
                    <button type="button" className="btn-ghost" onClick={() => void handleCopyCode()}>
                      {copiedCode
                        ? lang === "vi"
                          ? "Đã chép mã"
                          : "Copied"
                        : lang === "vi"
                          ? "Chép mã"
                          : "Copy code"}
                    </button>
                    <button
                      type="button"
                      className="btn-primary sm"
                      onClick={() => void onOpenExternal(challenge.verification_uri)}
                    >
                      {lang === "vi" ? "Mở microsoft.com/link" : "Open microsoft.com/link"}
                    </button>
                  </div>
                </div>
              )}

              {pollStatus && <div className="inline-note success">{pollStatus}</div>}

              <button
                type="button"
                className="btn-primary"
                style={{ width: "100%" }}
                onClick={() => void handleMicrosoft()}
                disabled={busy}
              >
                {t(lang, "msStart")}
              </button>

              <button
                type="button"
                className="btn-ghost subtle"
                style={{ width: "100%", height: 30, fontSize: 11 }}
                onClick={() => setShowClientIdConfig((v) => !v)}
              >
                {lang === "vi"
                  ? "Cấu hình Azure Client ID (IS7MC_MS_CLIENT_ID)"
                  : "Configure Azure Client ID (IS7MC_MS_CLIENT_ID)"}
              </button>

              {showClientIdConfig && (
                <div className="ms-clientid-box">
                  <p className="setting-desc" style={{ margin: 0 }}>
                    {lang === "vi"
                      ? "Tạo App Registration tại portal.azure.com (Personal MS accounts, bật Allow public client flows), sau đó xin duyệt tại aka.ms/mce-reviewappid."
                      : "Register a Personal MS public-client app at portal.azure.com and submit Minecraft API review at aka.ms/mce-reviewappid."}
                  </p>
                  <input
                    className="input-ctrl"
                    type="text"
                    placeholder="xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx"
                    value={clientIdInput}
                    onChange={(e) => setClientIdInput(e.target.value)}
                  />
                  <div style={{ display: "flex", gap: 6, justifyContent: "space-between" }}>
                    <button
                      type="button"
                      className="btn-ghost subtle"
                      onClick={() => void onOpenExternal("https://portal.azure.com/")}
                    >
                      Azure Portal
                    </button>
                    <button
                      type="button"
                      className="btn-primary sm"
                      onClick={() => void handleSaveClientId()}
                      disabled={busy}
                    >
                      {t(lang, "save")}
                    </button>
                  </div>
                </div>
              )}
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
          <button
            type="button"
            className="btn-ghost"
            onClick={() => {
              stopPolling();
              onClose();
            }}
          >
            {t(lang, "close")}
          </button>
        </div>
      </div>
    </div>
  );
}

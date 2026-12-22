import { useEffect, useRef, useState } from "react";
import { t } from "../i18n";
import { PlayerHead } from "./PlayerHead";
import type {
  AccountKind,
  AccountSummary,
  DeviceCodeChallenge,
  Language,
  LauncherError,
  MicrosoftBrowserAuthStart,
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
  onStartMicrosoftBrowser: () => Promise<MicrosoftBrowserAuthStart>;
  onStartMicrosoftDevice: () => Promise<DeviceCodeChallenge>;
  onPollMicrosoft: (operationId: string) => Promise<MicrosoftPollResult>;
  onCancelMicrosoft: (operationId: string) => Promise<void>;
  onSaveMsClientId: (clientId: string | null) => Promise<void>;
  onOpenExternal: (url: string) => Promise<void>;
  onMicrosoftComplete: () => Promise<void>;
  onClose: () => void;
}

type SignIn =
  | { method: "browser"; operationId: string; url: string }
  | { method: "code"; operationId: string; url: string; code: string };

const BROWSER_POLL_MS = 1000;
const STEPS = ["msStepBrowser", "msStepXbox", "msStepProfile"] as const;

/** Which of the three steps a backend phase belongs to. */
function stepOfPhase(phase: string): number {
  if (phase === "profile") return 2;
  if (phase === "token" || phase === "xbox") return 1;
  return 0;
}

export function AccountModal({
  lang,
  accounts,
  activeAccountId,
  msClientId,
  onCreateOffline,
  onSelect,
  onRemove,
  onStartMicrosoftBrowser,
  onStartMicrosoftDevice,
  onPollMicrosoft,
  onCancelMicrosoft,
  onSaveMsClientId,
  onOpenExternal,
  onMicrosoftComplete,
  onClose,
}: AccountModalProps) {
  const [tab, setTab] = useState<AccountKind>("microsoft");
  const [offlineName, setOfflineName] = useState("");
  const [busy, setBusy] = useState(false);
  const [errorKey, setErrorKey] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [signIn, setSignIn] = useState<SignIn | null>(null);
  const [step, setStep] = useState(0);
  const [showClientId, setShowClientId] = useState(false);
  const [clientIdInput, setClientIdInput] = useState(msClientId ?? "");
  const timerRef = useRef<number | null>(null);
  const pendingRef = useRef<string | null>(null);
  const mountedRef = useRef(true);
  const cancelRef = useRef(onCancelMicrosoft);
  cancelRef.current = onCancelMicrosoft;

  /** Stops polling and, if a sign-in is still open, closes it in the backend too. */
  const abandonSignIn = () => {
    if (timerRef.current !== null) window.clearTimeout(timerRef.current);
    timerRef.current = null;
    const operationId = pendingRef.current;
    pendingRef.current = null;
    if (operationId) void cancelRef.current(operationId)?.catch(() => {});
  };

  useEffect(() => {
    mountedRef.current = true;
    return () => {
      mountedRef.current = false;
      abandonSignIn();
    };
  }, []);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onClose]);

  const fail = (err: unknown, fallback: string) => {
    const key = (err as LauncherError | undefined)?.message_key ?? fallback;
    setErrorKey(key);
    if (key.startsWith("error.ms_client_id")) setShowClientId(true);
  };

  const finish = () => {
    pendingRef.current = null;
    setSignIn(null);
  };

  const schedulePoll = (operationId: string, delayMs: number) => {
    timerRef.current = window.setTimeout(async () => {
      try {
        const res = await onPollMicrosoft(operationId);
        if (!mountedRef.current || pendingRef.current !== operationId) return;
        if (res.state === "pending" || res.state === "slow-down") {
          setStep(stepOfPhase(res.phase));
          schedulePoll(operationId, res.state === "slow-down" ? delayMs + 5000 : delayMs);
          return;
        }
        finish();
        if (res.state === "complete") {
          setNotice(`${t(lang, "msSignedIn")} ${res.account?.display_name ?? ""}`);
          await onMicrosoftComplete();
        } else {
          setErrorKey(res.error?.message_key ?? "error.ms_oauth_bad_response");
        }
      } catch (err) {
        if (!mountedRef.current || pendingRef.current !== operationId) return;
        finish();
        fail(err, "error.ms_oauth_unreachable");
      }
    }, delayMs);
  };

  const startSignIn = async (method: SignIn["method"]) => {
    abandonSignIn();
    setSignIn(null);
    setErrorKey(null);
    setNotice(null);
    setStep(0);
    setBusy(true);
    try {
      let next: SignIn;
      let delayMs = BROWSER_POLL_MS;
      if (method === "browser") {
        const session = await onStartMicrosoftBrowser();
        next = { method, operationId: session.operation_id, url: session.auth_url };
      } else {
        const challenge = await onStartMicrosoftDevice();
        delayMs = challenge.interval_secs * 1000;
        next = {
          method,
          operationId: challenge.operation_id,
          url: challenge.verification_uri,
          code: challenge.user_code,
        };
      }
      pendingRef.current = next.operationId;
      if (!mountedRef.current) {
        abandonSignIn();
        return;
      }
      setSignIn(next);
      schedulePoll(next.operationId, delayMs);
      // The address stays on screen's "reopen" button if the system browser refuses.
      await onOpenExternal(next.url).catch(() => setErrorKey("error.open_browser_failed"));
    } catch (err) {
      fail(err, "error.ms_oauth_unreachable");
    } finally {
      setBusy(false);
    }
  };

  const handleCancel = () => {
    abandonSignIn();
    setSignIn(null);
  };

  const run = async (action: () => Promise<void>, fallback: string) => {
    setErrorKey(null);
    setBusy(true);
    try {
      await action();
    } catch (err) {
      fail(err, fallback);
    } finally {
      setBusy(false);
    }
  };

  // "TÀI KHOẢN": the first word solid, the rest outlined, as the other popups do.
  const words = t(lang, "account").toUpperCase().split(" ");
  const titleLead = words.length > 1 ? words[0] : "";
  const titleRest = words.slice(1);

  const selectTab = (next: AccountKind) => {
    setTab(next);
    setErrorKey(null);
    setNotice(null);
  };

  return (
    <div
      className="modal-backdrop"
      role="dialog"
      aria-modal="true"
      aria-label={t(lang, "account")}
      // A stray click must not throw away a sign-in that is waiting on the browser.
      onClick={() => {
        if (!signIn) onClose();
      }}
    >
      <div className="ax-card" onClick={(e) => e.stopPropagation()}>
        <header className="vx-header">
          <div>
            <span className="news-eyebrow">01 // IS7MC</span>
            <h2 className="news-title vx-title">
              {titleLead && `${titleLead} `}
              <span className="text-stroke-amber">{titleRest.join(" ") || words[0]}.</span>
            </h2>
          </div>
          <button type="button" className="modal-close" onClick={onClose} aria-label={t(lang, "close")}>
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.1">
              <line x1="18" y1="6" x2="6" y2="18" />
              <line x1="6" y1="6" x2="18" y2="18" />
            </svg>
          </button>
        </header>

        <div className="ax-body">
          <div className="vx-toggle" role="tablist">
            {(["microsoft", "offline"] as const).map((kind) => (
              <button
                key={kind}
                type="button"
                role="tab"
                aria-selected={tab === kind}
                className={tab === kind ? "active" : ""}
                onClick={() => selectTab(kind)}
              >
                {kind === "microsoft" ? "Microsoft" : "Offline"}
              </button>
            ))}
          </div>

          {tab === "microsoft" ? (
            <div className="field-group">
              {signIn ? (
                <div className="ax-wait" aria-live="polite">
                  <ol className="ax-steps">
                    {STEPS.map((key, index) => (
                      <li
                        key={key}
                        className={index < step ? "done" : index === step ? "current" : ""}
                        aria-current={index === step ? "step" : undefined}
                      >
                        {t(lang, key)}
                      </li>
                    ))}
                  </ol>
                  {signIn.method === "code" && (
                    <button
                      type="button"
                      className="ax-code"
                      title={t(lang, "msCopyCode")}
                      onClick={() => {
                        void navigator.clipboard
                          ?.writeText(signIn.code)
                          .then(() => setNotice(t(lang, "msCopied")));
                      }}
                    >
                      {signIn.code}
                    </button>
                  )}
                  <div className="ax-actions">
                    <button type="button" className="btn-primary sm" onClick={() => void onOpenExternal(signIn.url)}>
                      {t(lang, signIn.method === "code" ? "msOpenLink" : "msReopen")}
                    </button>
                    <button type="button" className="btn-ghost" onClick={handleCancel}>
                      {t(lang, "cancel")}
                    </button>
                  </div>
                </div>
              ) : (
                <>
                  <button
                    type="button"
                    className="btn-primary ax-wide"
                    onClick={() => void startSignIn("browser")}
                    disabled={busy}
                  >
                    {t(lang, "msStart")}
                  </button>
                  <div className="ax-links">
                    <button type="button" onClick={() => void startSignIn("code")} disabled={busy}>
                      {t(lang, "msUseCode")}
                    </button>
                    {(showClientId || Boolean(msClientId)) && (
                      <button type="button" onClick={() => setShowClientId((v) => !v)}>
                        Client ID
                      </button>
                    )}
                  </div>
                </>
              )}

              {showClientId && !signIn && (
                <div className="ms-clientid-box">
                  <p className="setting-desc">{t(lang, "msClientIdHelp")}</p>
                  <input
                    className="input-ctrl"
                    type="text"
                    aria-label="Azure Client ID"
                    placeholder="xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx"
                    value={clientIdInput}
                    onChange={(e) => setClientIdInput(e.target.value)}
                  />
                  <div className="ax-actions between">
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
                      disabled={busy}
                      onClick={() =>
                        void run(async () => {
                          await onSaveMsClientId(clientIdInput.trim() || null);
                          setShowClientId(false);
                          setNotice(t(lang, "msClientIdSaved"));
                        }, "error.save_failed")
                      }
                    >
                      {t(lang, "save")}
                    </button>
                  </div>
                </div>
              )}
            </div>
          ) : (
            <form
              className="field-group"
              onSubmit={(e) => {
                e.preventDefault();
                void run(async () => {
                  await onCreateOffline(offlineName);
                  setOfflineName("");
                }, "error.offline_name_chars");
              }}
            >
              <div className="offline-input-row">
                <PlayerHead name={offlineName.trim() || null} size={38} />
                <input
                  className="input-ctrl"
                  type="text"
                  maxLength={16}
                  aria-label={t(lang, "offlinePlaceholder")}
                  placeholder={t(lang, "offlinePlaceholder")}
                  value={offlineName}
                  onChange={(e) => setOfflineName(e.target.value)}
                />
              </div>
              <button type="submit" className="btn-primary ax-wide" disabled={busy}>
                {t(lang, "offlineCreate")}
              </button>
            </form>
          )}

          {notice && <div className="inline-note success">{notice}</div>}
          {errorKey && (
            <div className="inline-note error" role="alert">
              {t(lang, errorKey)}
            </div>
          )}

          {accounts.length > 0 && (
            <div className="field-group">
              <span className="field-label">{t(lang, "savedAccounts")}</span>
              <div className="account-list">
                {accounts.map((acc) => {
                  const isSelected = acc.account_id === activeAccountId;
                  return (
                    <div key={acc.account_id} className={`account-item ${isSelected ? "selected" : ""}`}>
                      <div className="ax-who">
                        <PlayerHead name={acc.display_name} size={30} />
                        <div>
                          <strong>{acc.display_name}</strong>
                          <span className="account-kind-label">{acc.kind.toUpperCase()}</span>
                        </div>
                      </div>
                      <div className="ax-actions">
                        {isSelected ? (
                          <span className="status-badge stable">{t(lang, "active")}</span>
                        ) : (
                          <button
                            type="button"
                            className="btn-ghost"
                            onClick={() => void run(() => onSelect(acc.account_id), "error.save_failed")}
                          >
                            {t(lang, "select")}
                          </button>
                        )}
                        <button
                          type="button"
                          className="btn-ghost"
                          onClick={() => void run(() => onRemove(acc.account_id), "error.save_failed")}
                        >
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
    </div>
  );
}

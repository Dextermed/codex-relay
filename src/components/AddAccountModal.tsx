import { useEffect, useRef, useState } from "react";
import {
  ArrowRight,
  CheckCircle2,
  ExternalLink,
  Globe,
  ShieldCheck,
  XCircle,
} from "lucide-react";
import { useRelay, useNow } from "../lib/store";
import { Modal, Spinner } from "./ui";

type Phase = "idle" | "running" | "done" | "error" | "cancelled";

export function AddAccountModal() {
  const { addAccount, cancelLogin, closeAdd, login, openExternal } = useRelay();
  const [phase, setPhase] = useState<Phase>("idle");
  const [error, setError] = useState("");
  const [elapsed, setElapsed] = useState(0);
  const started = useRef<number | null>(null);
  const now = useNow();
  const cancelled = useRef(false);

  useEffect(() => {
    if (login?.startedAt) {
      started.current = login.startedAt;
    }
  }, [login?.startedAt]);

  useEffect(() => {
    if (phase !== "running") return;
    const t = setInterval(() => {
      if (started.current) setElapsed(now - started.current);
      else setElapsed((e) => e + 1);
    }, 1000);
    return () => clearInterval(t);
  }, [phase, now]);

  const start = async () => {
    setError("");
    cancelled.current = false;
    setElapsed(0);
    started.current = Math.floor(Date.now() / 1000);
    setPhase("running");
    try {
      await addAccount();
      setPhase("done");
    } catch (e) {
      if (cancelled.current) return;
      setError(String(e));
      setPhase("error");
    }
  };

  const onCancel = async () => {
    cancelled.current = true;
    await cancelLogin();
    setPhase("cancelled");
    setError("");
  };

  const running = phase === "running";
  const message =
    login?.message && login.message.length > 0
      ? login.message
      : "Starting the Codex sign-in…";

  return (
    <Modal
      title="Add a ChatGPT account"
      subtitle="Relay uses the official Codex sign-in. Google and email both work."
      onClose={closeAdd}
      closable={!running}
      width={500}
      footer={
        running ? (
          <button className="btn btn-ghost" onClick={onCancel}>
            Cancel sign-in
          </button>
        ) : phase === "done" ? (
          <>
            <button className="btn" onClick={closeAdd}>
              Close
            </button>
            <button
              className="btn btn-primary"
              onClick={() => {
                setPhase("idle");
                setError("");
              }}
            >
              Add another
            </button>
          </>
        ) : (
          <>
            <button className="btn btn-ghost" onClick={closeAdd}>
              Cancel
            </button>
            <button className="btn btn-primary" onClick={start}>
              <Globe size={14} />
              {phase === "error" || phase === "cancelled" ? "Try again" : "Open sign-in"}
            </button>
          </>
        )
      }
    >
      {phase === "idle" && (
        <div className="space-y-3">
          <div className="rounded-xl border border-[var(--color-line)] bg-[#0a0c10] p-3.5 space-y-2.5">
            {[
              {
                n: "1",
                t: "A browser window opens",
                d: "Codex starts a local sign-in page and opens your default browser.",
              },
              {
                n: "2",
                t: "Sign in with Google or your OpenAI email",
                d: "Use an account you own. Repeat this for every account you want in Relay.",
              },
              {
                n: "3",
                t: "Relay keeps the login encrypted",
                d: "Tokens are protected with Windows DPAPI and never leave this PC.",
              },
            ].map((s) => (
              <div key={s.n} className="flex gap-3">
                <div className="w-[22px] h-[22px] rounded-full bg-[rgba(91,231,169,0.1)] border border-[rgba(91,231,169,0.24)] text-[10.5px] text-[#8df3c7] grid place-items-center shrink-0 num">
                  {s.n}
                </div>
                <div>
                  <div className="text-[12.3px] font-medium">{s.t}</div>
                  <div className="text-[11.5px] text-[var(--color-muted)] leading-relaxed">
                    {s.d}
                  </div>
                </div>
              </div>
            ))}
          </div>
          <div className="flex items-start gap-2 text-[11.5px] text-[var(--color-muted)]">
            <ShieldCheck size={14} className="mt-0.5 text-[var(--color-mint)] shrink-0" />
            <span>
              Use only accounts you own. Relay never sends your tokens anywhere
              except to ChatGPT for usage checks.
            </span>
          </div>
        </div>
      )}

      {running && (
        <div className="py-3 text-center">
          <div className="mx-auto w-12 h-12 rounded-full grid place-items-center border border-[rgba(91,231,169,0.3)] bg-[rgba(91,231,169,0.08)] text-[var(--color-mint)]">
            <Spinner size={22} />
          </div>
          <div className="mt-3.5 text-[13px] font-medium">{message}</div>
          <div className="text-[11.5px] text-[var(--color-muted)] mt-1">
            {elapsed > 0
              ? `${Math.floor(elapsed / 60)}m ${elapsed % 60}s`
              : "Just started"}
            {" · "}Finish in the browser, then come back here.
          </div>
          {login?.url && (
            <button
              className="btn btn-sm mt-4"
              onClick={() => openExternal(login.url!)}
            >
              <ExternalLink size={13} />
              Open sign-in page again
            </button>
          )}
          <div className="text-[11px] text-[var(--color-faint)] mt-4">
            Never share your password with Relay. The sign-in happens on
            auth.openai.com in your browser.
          </div>
        </div>
      )}

      {phase === "done" && (
        <div className="py-4 text-center">
          <div className="mx-auto w-12 h-12 rounded-full grid place-items-center bg-[rgba(91,231,169,0.12)] border border-[rgba(91,231,169,0.35)] text-[var(--color-mint)]">
            <CheckCircle2 size={26} />
          </div>
          <div className="mt-3 text-[14px] font-semibold">Account added</div>
          <p className="text-[12px] text-[var(--color-muted)] mt-1 max-w-[330px] mx-auto">
            Relay is reading its usage. It is ready to use — click it on the
            dashboard when you want Codex to switch.
          </p>
        </div>
      )}

      {(phase === "error" || phase === "cancelled") && (
        <div className="py-3 text-center">
          <div className="mx-auto w-12 h-12 rounded-full grid place-items-center bg-[rgba(255,107,107,0.1)] border border-[rgba(255,107,107,0.3)] text-[var(--color-red)]">
            <XCircle size={24} />
          </div>
          <div className="mt-3 text-[13.5px] font-semibold">
            {phase === "cancelled" ? "Sign-in cancelled" : "Sign-in did not finish"}
          </div>
          {error && (
            <pre className="text-[11.5px] text-[var(--color-muted)] mt-2 max-w-[380px] mx-auto whitespace-pre-wrap break-words text-left bg-[#0a0c10] border border-[var(--color-line)] rounded-lg p-2.5 max-h-[170px] overflow-auto select-text">
              {error}
            </pre>
          )}
          <div className="text-[11.5px] text-[var(--color-faint)] mt-2">
            Try again. If the browser did not open, check that Codex is
            installed and signed in.
          </div>
        </div>
      )}

      {phase === "idle" && (
        <div className="mt-3 flex items-center justify-between text-[11px] text-[var(--color-faint)]">
          <span>Already added? Signing in again refreshes it.</span>
          <ArrowRight size={13} />
        </div>
      )}
    </Modal>
  );
}

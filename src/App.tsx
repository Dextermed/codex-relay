import { useEffect, useMemo, useState, type ReactNode } from "react";
import {
  ArrowRightLeft,
  Info,
  RotateCcw,
  TriangleAlert,
  UserPlus,
  X,
} from "lucide-react";
import { Sidebar } from "./components/Sidebar";
import { AddAccountModal } from "./components/AddAccountModal";
import { LogoMark, Spinner, Toasts } from "./components/ui";
import { Dashboard } from "./pages/Dashboard";
import { Accounts } from "./pages/Accounts";
import { Tasks } from "./pages/Tasks";
import { Activity as ActivityPage } from "./pages/Activity";
import { Settings } from "./pages/Settings";
import { useRelay } from "./lib/store";

export type Page = "dashboard" | "accounts" | "tasks" | "activity" | "settings";

function Splash() {
  return (
    <div className="app">
      <div className="flex-1 grid place-items-center">
        <div className="text-center">
          <div className="logo-mark mx-auto" style={{ width: 46, height: 46, borderRadius: 13 }}>
            <LogoMark size={28} />
          </div>
          <div className="mt-3 text-[14px] font-semibold">Codex Relay</div>
          <div className="mt-1 text-[11.5px] text-[var(--color-faint)]">
            Reading your accounts…
          </div>
          <div className="mt-4 flex justify-center text-[var(--color-muted)]">
            <Spinner size={18} />
          </div>
        </div>
      </div>
    </div>
  );
}

function BootError({ message }: { message: string }) {
  return (
    <div className="app">
      <div className="flex-1 grid place-items-center p-8">
        <div className="card card-pad max-w-[460px] text-center">
          <TriangleAlert className="mx-auto text-[var(--color-amber)]" size={22} />
          <div className="mt-2 font-semibold text-[14px]">Relay could not start</div>
          <div className="text-[12px] text-[var(--color-muted)] mt-1.5 whitespace-pre-wrap break-words">
            {message}
          </div>
          <button
            className="btn btn-primary mt-4"
            onClick={() => window.location.reload()}
          >
            Try again
          </button>
        </div>
      </div>
    </div>
  );
}

function Banner({
  tone,
  icon,
  title,
  body,
  actions,
}: {
  tone: "amber" | "red" | "blue";
  icon: ReactNode;
  title: string;
  body: string;
  actions?: ReactNode;
}) {
  const styles = {
    amber: {
      background: "rgba(255,179,92,0.07)",
      borderColor: "rgba(255,179,92,0.24)",
      color: "#ffc98f",
    },
    red: {
      background: "rgba(255,107,107,0.07)",
      borderColor: "rgba(255,107,107,0.24)",
      color: "#ffb4b4",
    },
    blue: {
      background: "rgba(122,167,255,0.07)",
      borderColor: "rgba(122,167,255,0.24)",
      color: "#b9d0ff",
    },
  }[tone];
  return (
    <div
      className="rounded-xl border px-3.5 py-2.5 flex items-center gap-3 mb-3.5 fade-in"
      style={{ background: styles.background, borderColor: styles.borderColor }}
    >
      <div style={{ color: styles.color }} className="shrink-0">
        {icon}
      </div>
      <div className="min-w-0 flex-1">
        <div className="text-[12.3px] font-medium" style={{ color: styles.color }}>
          {title}
        </div>
        <div className="text-[11.5px] text-[var(--color-muted)] mt-0.5">{body}</div>
      </div>
      {actions && <div className="flex items-center gap-2 shrink-0">{actions}</div>}
    </div>
  );
}

function Banners() {
  const {
    snap,
    switchTo,
    switchPreferred,
    dismissPending,
    importCurrent,
  } = useRelay();
  if (!snap) return null;
  const active = snap.accounts.find((a) => a.isActive);
  const pref = snap.preferredId
    ? snap.accounts.find((a) => a.id === snap.preferredId)
    : null;

  if (snap.pendingSwitch) {
    return (
      <Banner
        tone="amber"
        icon={<ArrowRightLeft size={16} />}
        title={`${active?.email ?? "The active account"} reached its limit`}
        body={`Relay can move Codex to ${
          snap.pendingSwitch.email ?? "the next account"
        } now. Codex will restart once.`}
        actions={
          <>
            <button className="btn btn-sm btn-ghost" onClick={() => dismissPending()}>
              Later
            </button>
            <button
              className="btn btn-sm btn-primary"
              onClick={() => switchTo(snap.pendingSwitch!.accountId)}
            >
              Switch now
            </button>
          </>
        }
      />
    );
  }

  if (snap.pendingReturn) {
    return (
      <Banner
        tone="blue"
        icon={<RotateCcw size={16} />}
        title="Your preferred account is free again"
        body={`${pref?.email ?? "The first account"} has room now. Switch back when Codex is at a good stopping point.`}
        actions={
          <>
            <button className="btn btn-sm btn-ghost" onClick={() => dismissPending()}>
              Stay here
            </button>
            <button className="btn btn-sm" onClick={() => switchPreferred()}>
              Switch back
            </button>
          </>
        }
      />
    );
  }

  if (snap.allBlocked) {
    return (
      <Banner
        tone="red"
        icon={<TriangleAlert size={16} />}
        title="All accounts are at their limit"
        body="Relay is watching for a reset. Codex will continue when one account is free."
      />
    );
  }

  if (snap.unmanagedLogin && snap.accounts.length > 0) {
    return (
      <Banner
        tone="blue"
        icon={<Info size={16} />}
        title="Codex is using a login outside Relay"
        body={`Codex is signed in as ${
          snap.codexEmail ?? "another account"
        }. Import it so Relay can track and switch it.`}
        actions={
          <button className="btn btn-sm" onClick={() => importCurrent()}>
            <UserPlus size={13} />
            Import
          </button>
        }
      />
    );
  }

  return null;
}

export default function App() {
  const relay = useRelay();
  const { snap, loading, bootError, addOpen, openAdd, refresh, switchTo } = relay;
  const [page, setPage] = useState<Page>("dashboard");

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const el = e.target as HTMLElement | null;
      if (
        el &&
        (el.tagName === "INPUT" ||
          el.tagName === "TEXTAREA" ||
          el.tagName === "SELECT" ||
          el.isContentEditable)
      ) {
        return;
      }
      if (!e.ctrlKey) return;
      const key = e.key.toLowerCase();
      if (key === "n") {
        e.preventDefault();
        openAdd();
      } else if (key === "r") {
        e.preventDefault();
        void refresh();
      } else if (/^[1-9]$/.test(key) && snap) {
        const acc = snap.accounts[Number(key) - 1];
        if (acc) {
          e.preventDefault();
          void switchTo(acc.id);
        }
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [openAdd, refresh, snap, switchTo]);

  const content = useMemo(() => {
    switch (page) {
      case "accounts":
        return <Accounts />;
      case "tasks":
        return <Tasks />;
      case "activity":
        return <ActivityPage />;
      case "settings":
        return <Settings />;
      default:
        return <Dashboard onNavigate={setPage} />;
    }
  }, [page]);

  if (loading) return <Splash />;
  if (bootError) return <BootError message={bootError} />;

  return (
    <div className="app">
      <TitleBarWrapper />
      <div className="shell">
        <Sidebar page={page} onNavigate={setPage} />
        <div className="main">
          <div className="content">
            <div className="content-inner">
              <Banners />
              {content}
            </div>
          </div>
        </div>
      </div>
      <Toasts />
      {addOpen && <AddAccountModal />}
    </div>
  );
}

import { TitleBar } from "./components/ui";

function TitleBarWrapper() {
  return <TitleBar />;
}

export function DismissIcon({ onClick }: { onClick: () => void }) {
  return (
    <button className="btn btn-ghost btn-icon" onClick={onClick} title="Close">
      <X size={14} />
    </button>
  );
}

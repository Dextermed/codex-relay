import {
  Activity,
  ExternalLink,
  LayoutDashboard,
  ListChecks,
  Settings as SettingsIcon,
  Users,
} from "lucide-react";
import { useRelay, useNow } from "../lib/store";
import { pct, relative } from "../lib/format";
import { Avatar, LogoMark } from "./ui";
import type { Page } from "../App";

const items: { id: Page; label: string; icon: typeof Users }[] = [
  { id: "dashboard", label: "Dashboard", icon: LayoutDashboard },
  { id: "accounts", label: "Accounts", icon: Users },
  { id: "tasks", label: "Tasks", icon: ListChecks },
  { id: "activity", label: "Activity", icon: Activity },
  { id: "settings", label: "Settings", icon: SettingsIcon },
];

export function Sidebar({
  page,
  onNavigate,
}: {
  page: Page;
  onNavigate: (p: Page) => void;
}) {
  const { snap, setPaused, openCodex } = useRelay();
  const now = useNow();
  if (!snap) return null;

  const active = snap.accounts.find((a) => a.isActive);
  const paused = snap.paused;
  const autoOff = !snap.settings.autoSwitch;
  const running = snap.runningJobId;

  return (
    <aside className="sidebar">
      <div className="px-3.5 pt-3.5 pb-1 flex items-center gap-2.5">
        <div className="logo-mark">
          <LogoMark size={17} />
        </div>
        <div>
          <div className="logo-text">Codex Relay</div>
          <div className="text-[10px] text-[var(--color-faint)] tracking-wide">
            {snap.accounts.length} account{snap.accounts.length === 1 ? "" : "s"}
          </div>
        </div>
      </div>

      <nav className="nav">
        <div className="nav-label">Workspace</div>
        {items.map((it) => {
          const Icon = it.icon;
          const selected = page === it.id;
          return (
            <button
              key={it.id}
              className={`nav-item ${selected ? "active" : ""}`}
              onClick={() => onNavigate(it.id)}
            >
              <Icon size={16} strokeWidth={1.9} />
              <span>{it.label}</span>
              {it.id === "accounts" && snap.accounts.length > 0 && (
                <span className="nav-count">{snap.accounts.length}</span>
              )}
              {it.id === "tasks" && running && (
                <span className="ml-auto dot pulse" style={{ background: "#5be7a9" }} />
              )}
              {it.id === "activity" && snap.activities.length > 0 && (
                <span className="nav-count">
                  {Math.min(snap.activities.length, 99)}
                </span>
              )}
            </button>
          );
        })}
      </nav>

      <div className="px-4 pb-1 text-[10.5px] text-[var(--color-faint)] leading-relaxed">
        Ctrl + 1…9 switches account.
      </div>

      <div className="sidebar-foot">
        <div className="watch-card">
          <div className="flex items-center justify-between gap-2">
            <div className="flex items-center gap-2 min-w-0">
              <span
                className={`dot ${!paused && !autoOff ? "pulse" : ""}`}
                style={{
                  background: autoOff
                    ? "#5f6676"
                    : paused
                      ? "#ffb35c"
                      : "#5be7a9",
                }}
              />
              <span className="text-[11.5px] font-medium truncate">
                {autoOff
                  ? "Auto-switch off"
                  : paused
                    ? "Auto-switch paused"
                    : "Watching limits"}
              </span>
            </div>
            <button
              className={`switch ${!paused && !autoOff ? "on" : ""}`}
              aria-label="Pause auto-switch"
              onClick={() => setPaused(!paused)}
            />
          </div>
          <div className="text-[10.5px] text-[var(--color-faint)] mt-1">
            {snap.lastCheckAt
              ? `Checked ${relative(snap.lastCheckAt, now)} · every ${snap.settings.pollSeconds}s`
              : "First check is starting…"}
          </div>
          {active ? (
            <div className="flex items-center gap-2 mt-2.5 pt-2.5 border-t border-[var(--color-line)]">
              <Avatar label={active.email ?? active.label} index={active.position} size={20} />
              <div className="min-w-0 flex-1">
                <div className="text-[10.8px] truncate">{active.email ?? active.label}</div>
              </div>
              <div className="num text-[10.5px] text-[var(--color-muted)]">
                {active.usage ? pct(Math.max(active.usage.primary?.usedPercent ?? 0, active.usage.secondary?.usedPercent ?? 0)) : "—"}
              </div>
            </div>
          ) : (
            <div className="text-[10.5px] text-[var(--color-faint)] mt-2.5 pt-2.5 border-t border-[var(--color-line)]">
              No managed account is active.
            </div>
          )}
          <button className="btn btn-sm w-full mt-2.5" onClick={() => openCodex()}>
            <ExternalLink size={13} />
            Open Codex
          </button>
        </div>
        <div className="flex items-center justify-between mt-2.5 px-1 text-[10.5px] text-[var(--color-faint)]">
          <span>v{snap.version}</span>
          <span>{snap.codexRunning ? "Codex is open" : "Codex is closed"}</span>
        </div>
      </div>
    </aside>
  );
}

import {
  ArrowRight,
  ArrowRightLeft,
  Check,
  ChevronRight,
  Clock3,
  Download,
  ExternalLink,
  Gauge,
  LogIn,
  Plus,
  RefreshCw,
  ShieldCheck,
  Sparkles,
  UserPlus,
  Users,
  Zap,
} from "lucide-react";
import { useRelay, useNow } from "../lib/store";
import {
  Avatar,
  Bar,
  Chip,
  Empty,
  LogoMark,
  SectionTitle,
  Spinner,
  Toggle,
  UsageMeter,
  UsageRing,
  UsageRows,
} from "../components/ui";
import {
  clock,
  pct,
  planLabel,
  relative,
  resetIn,
  statusLabel,
  windowLabel,
} from "../lib/format";
import type { Account } from "../types";
import type { Page } from "../App";

function maxPct(a: Account): number {
  if (!a.usage) return 0;
  return Math.max(
    a.usage.primary?.usedPercent ?? 0,
    a.usage.secondary?.usedPercent ?? 0,
  );
}

function Onboarding({ onNavigate }: { onNavigate: (p: Page) => void }) {
  const { snap, importCurrent, openAdd, openCodex } = useRelay();
  const hasCodex = !!snap?.codexEmail;
  return (
    <div className="card overflow-hidden fade-in">
      <div className="grid grid-cols-[1.15fr_0.85fr] min-h-[400px]">
        <div className="p-8 flex flex-col justify-center">
          <div className="flex items-center gap-2 text-[10.5px] tracking-[1.2px] text-[var(--color-mint)] font-semibold">
            <Sparkles size={12} />
            START HERE
          </div>
          <h1 className="text-[27px] leading-[1.15] font-semibold tracking-[-0.5px] mt-2.5 mb-0 max-w-[420px]">
            Every Codex account.
            <br />
            One smooth hand-off.
          </h1>
          <p className="text-[12.8px] text-[var(--color-muted)] leading-relaxed mt-3 max-w-[420px]">
            Relay watches the usage of all your ChatGPT accounts. When one hits
            its Codex limit, it moves Codex to the next account that has room.
          </p>

          <div className="mt-5 space-y-2.5 max-w-[420px]">
            {[
              {
                n: "1",
                t: "Import the account Codex uses now",
                d: "Read-only. Relay keeps a backup of your current login.",
              },
              {
                n: "2",
                t: "Add your other accounts",
                d: "Google or email sign-in, one browser step per account.",
              },
              {
                n: "3",
                t: "Let Relay handle the limits",
                d: "Automatic switch on a limit, and a return to your first account.",
              },
            ].map((s) => (
              <div key={s.n} className="flex gap-3">
                <div className="num w-[21px] h-[21px] rounded-full border border-[rgba(91,231,169,0.25)] bg-[rgba(91,231,169,0.08)] text-[10.5px] text-[#8df3c7] grid place-items-center shrink-0 mt-0.5">
                  {s.n}
                </div>
                <div>
                  <div className="text-[12.3px] font-medium">{s.t}</div>
                  <div className="text-[11.5px] text-[var(--color-muted)]">
                    {s.d}
                  </div>
                </div>
              </div>
            ))}
          </div>

          <div className="flex items-center gap-2 mt-6">
            <button
              className="btn btn-primary"
              onClick={() => importCurrent()}
              disabled={!hasCodex}
              title={hasCodex ? undefined : "Sign in to the Codex app first"}
            >
              <Download size={14} />
              Import current account
            </button>
            <button className="btn" onClick={openAdd}>
              <UserPlus size={14} />
              Add account
            </button>
          </div>
          {!hasCodex && (
            <div className="text-[11.5px] text-[var(--color-faint)] mt-2.5">
              Codex is not signed in yet.{" "}
              <button className="link" onClick={() => openCodex()}>
                Open Codex
              </button>{" "}
              and sign in, then import.
            </div>
          )}
          {hasCodex && (
            <div className="text-[11px] text-[var(--color-faint)] mt-2.5">
              Codex is signed in as{" "}
              <span className="text-[var(--color-muted)]">{snap?.codexEmail}</span>
            </div>
          )}
          <button
            className="link text-[11.5px] mt-4 self-start inline-flex items-center gap-1"
            onClick={() => onNavigate("settings")}
          >
            <ShieldCheck size={12} />
            Tokens stay on this PC, encrypted with Windows DPAPI
          </button>
        </div>

        <div className="relative border-l border-[var(--color-line)] bg-[#0a0c10] p-6 flex items-center">
          <div
            className="absolute inset-0 pointer-events-none"
            style={{
              background:
                "radial-gradient(420px 260px at 70% 20%, rgba(91,231,169,0.08), transparent 70%)",
            }}
          />
          <div className="relative w-full space-y-2.5">
            {[
              { email: "you@example.com", pct: 96, active: true, label: "At limit" },
              { email: "studio@example.com", pct: 42, active: false, label: "Ready" },
              { email: "backup@example.com", pct: 18, active: false, label: "Ready" },
            ].map((row, i) => (
              <div
                key={row.email}
                className="rounded-xl border p-3 flex items-center gap-3"
                style={{
                  borderColor: row.active ? "rgba(255,179,92,0.3)" : "var(--color-line)",
                  background: row.active ? "rgba(255,179,92,0.05)" : "#0e1015",
                }}
              >
                <Avatar label={row.email} index={i} size={30} />
                <div className="flex-1 min-w-0">
                  <div className="text-[11.5px] truncate">{row.email}</div>
                  <div className="mt-1.5">
                    <Bar value={row.pct} />
                  </div>
                </div>
                <div className="text-right">
                  <div className="num text-[11px]">{row.pct}%</div>
                  <div
                    className="text-[9.5px] uppercase tracking-wide mt-0.5"
                    style={{
                      color: row.active ? "#ffc98f" : "#6fcf9e",
                    }}
                  >
                    {row.label}
                  </div>
                </div>
              </div>
            ))}
            <div className="flex justify-center pt-1 text-[var(--color-faint)]">
              <ArrowRightLeft size={15} />
            </div>
            <div className="rounded-xl border border-[rgba(91,231,169,0.25)] bg-[rgba(91,231,169,0.05)] p-3 flex items-center gap-2.5">
              <LogoMark size={16} />
              <div className="text-[11.5px] text-[#a9f4d3]">
                Relay moves Codex on its own.
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}

function Hero() {
  const { snap, switchTo, openCodex, refresh } = useRelay();
  const now = useNow();
  if (!snap) return null;
  const active = snap.accounts.find((a) => a.isActive);
  const unmanaged = !active && snap.unmanagedLogin;
  if (!active) {
    return (
      <div className="card card-pad flex items-center justify-between gap-4">
        <div className="flex items-center gap-3">
          <div className="w-10 h-10 rounded-full border border-[var(--color-line-2)] bg-[#0c0e13] grid place-items-center text-[var(--color-faint)]">
            <LogIn size={17} />
          </div>
          <div>
            <div className="text-[13px] font-medium">
              {unmanaged ? "Codex is using a login outside Relay" : "Codex is not signed in"}
            </div>
            <div className="text-[11.5px] text-[var(--color-muted)]">
              {unmanaged
                ? `${snap.codexEmail ?? "Unknown account"} is not tracked yet.`
                : "Open Codex and sign in, or add an account here."}
            </div>
          </div>
        </div>
        <button className="btn" onClick={() => openCodex()}>
          <ExternalLink size={13} /> Open Codex
        </button>
      </div>
    );
  }
  const top = maxPct(active);
  const status = statusLabel(active, now);
  const next = snap.accounts.find((a) => a.id === snap.nextId);
  const session = active.usage?.primary;
  return (
    <div className="hero p-5">
      <div className="relative flex items-start justify-between gap-5">
        <div className="min-w-0 flex-1">
          <div className="flex items-center gap-3.5">
            <Avatar
              label={active.email ?? active.label}
              index={active.position}
              size={52}
              ring
            />
            <div className="min-w-0">
              <div className="flex items-center gap-2 flex-wrap">
                <h2 className="text-[17px] font-semibold m-0 truncate max-w-[220px]">
                  {active.label}
                </h2>
                <Chip tone="mint">Active in Codex</Chip>
              </div>
              <div className="text-[11.8px] text-[var(--color-muted)] truncate">
                {active.email}
              </div>
              <div className="flex items-center gap-2 mt-1.5">
                <Chip tone="plain">{planLabel(active.plan)}</Chip>
                <span className="text-[10.5px] text-[var(--color-faint)]">
                  {snap.codexRunning ? "Codex is open" : "Codex is closed"}
                </span>
              </div>
            </div>
          </div>
          <div className="flex items-center gap-2 mt-4">
            <button className="btn btn-sm" onClick={() => openCodex()}>
              <ExternalLink size={12} /> Open Codex
            </button>
            <button className="btn btn-sm btn-ghost" onClick={() => refresh()}>
              <RefreshCw size={12} /> Refresh
            </button>
            <span className="text-[10.5px] text-[var(--color-faint)] ml-1">
              {snap.lastCheckAt ? `checked ${relative(snap.lastCheckAt, now)}` : ""}
            </span>
          </div>
        </div>

        <div className="flex flex-col items-center gap-2 shrink-0">
          <UsageRing value={top} size={96} stroke={8}>
            <div className="text-center">
              <div className="num text-[21px] font-semibold leading-none">
                {Math.round(top)}
                <span className="text-[11px] text-[var(--color-faint)]">%</span>
              </div>
              <div className="text-[9px] uppercase tracking-[0.8px] text-[var(--color-faint)] mt-1">
                used
              </div>
            </div>
          </UsageRing>
          <Chip tone={status.tone === "muted" ? "plain" : status.tone}>
            {status.label}
          </Chip>
        </div>
      </div>

      <div className="relative mt-4 grid grid-cols-2 gap-3">
        {[active.usage?.primary, active.usage?.secondary]
          .filter(Boolean)
          .map((w, i) => (
            <div
              key={i}
              className="rounded-lg border border-[rgba(255,255,255,0.05)] bg-[rgba(0,0,0,0.18)] px-3 py-2.5"
            >
              <UsageMeter
                label={windowLabel(w!.windowSeconds)}
                usedPercent={w!.usedPercent}
                resetAt={w!.resetAt}
                now={now}
                compact
              />
            </div>
          ))}
        {!active.usage?.primary && !active.usage?.secondary && (
          <div className="col-span-2 text-[11px] text-[var(--color-faint)]">
            No active usage window yet.
          </div>
        )}
      </div>

      <div className="relative mt-4 pt-3 border-t border-[rgba(255,255,255,0.05)] flex items-center justify-between text-[10.8px] text-[var(--color-faint)]">
        <div className="flex items-center gap-2">
          <span
            className={`dot ${snap.paused ? "" : "pulse"}`}
            style={{
              background: snap.paused
                ? "#ffb35c"
                : snap.settings.autoSwitch
                  ? "#5be7a9"
                  : "#5f6676",
            }}
          />
          {snap.paused
            ? "Auto-switch is paused"
            : snap.settings.autoSwitch
              ? "Auto-switch is on"
              : "Auto-switch is off"}
          {next && <span className="text-[var(--color-muted)]">· up next {next.email}</span>}
        </div>
        <div className="flex items-center gap-2">
          {session ? (
            <span className="inline-flex items-center gap-1">
              <Clock3 size={10} /> {windowLabel(session.windowSeconds)} resets in {resetIn(session.resetAt, now)}
            </span>
          ) : (
            <span>Checked every {snap.settings.pollSeconds}s</span>
          )}
          <span className="text-[var(--color-line-2)]">·</span>
          <span>
            {active.lastUsedAt
              ? `Switched ${relative(active.lastUsedAt, now)}`
              : "Not switched yet"}
          </span>
          {next && (
            <button
              className="link inline-flex items-center gap-1"
              onClick={() => switchTo(next.id)}
            >
              Use {next.email?.split("@")[0]} <ChevronRight size={11} />
            </button>
          )}
        </div>
      </div>
    </div>
  );
}

function AccountCard({ account }: { account: Account }) {
  const { snap, switchTo, openAdd } = useRelay();
  const now = useNow();
  if (!snap) return null;
  const status = statusLabel(account, now);
  const isNext = snap.nextId === account.id;
  return (
    <div
      className={`card card-pad card-hover relative ${
        account.isActive ? "border-[rgba(91,231,169,0.3)]" : ""
      }`}
    >
      <div className="flex items-start justify-between gap-2">
        <div className="flex items-center gap-2.5 min-w-0">
          <Avatar label={account.email ?? account.label} index={account.position} size={34} />
          <div className="min-w-0">
            <div className="text-[12.3px] font-medium truncate">
              {account.label}
            </div>
            <div className="text-[10.7px] text-[var(--color-muted)] truncate">
              {account.email}
            </div>
          </div>
        </div>
        <div className="flex flex-col items-end gap-1 shrink-0">
          <Chip tone="plain">{planLabel(account.plan)}</Chip>
          {account.isPreferred && (
            <span className="text-[9.5px] text-[var(--color-faint)] uppercase tracking-wide">
              Preferred
            </span>
          )}
        </div>
      </div>

      <div className="mt-3.5">
        <UsageRows usage={account.usage} now={now} compact />
      </div>

      {account.needsLogin ? (
        <div className="mt-3 text-[11px] text-[#ffb4b4] flex items-center gap-1.5">
          Sign in again to use this account.
        </div>
      ) : account.authError ? (
        <div className="mt-3 text-[11px] text-[var(--color-faint)] truncate" title={account.authError}>
          {account.authError}
        </div>
      ) : null}

      <div className="mt-3.5 flex items-center justify-between gap-2">
        <div className="flex items-center gap-1.5">
          <span
            className="dot"
            style={{
              background:
                status.tone === "red"
                  ? "#ff6b6b"
                  : status.tone === "amber"
                    ? "#ffb35c"
                    : status.tone === "mint"
                      ? "#5be7a9"
                      : "#5f6676",
            }}
          />
          <span className="text-[10.8px] text-[var(--color-muted)]">{status.label}</span>
          {isNext && !account.isActive && (
            <span className="ml-1 text-[9.5px] uppercase tracking-wide text-[var(--color-mint)]">
              Up next
            </span>
          )}
        </div>
        {account.isActive ? (
          <span className="chip chip-mint">
            <Check size={11} /> Active
          </span>
        ) : account.needsLogin ? (
          <button className="btn btn-sm" onClick={openAdd}>
            <LogIn size={12} /> Sign in
          </button>
        ) : (
          <button className="btn btn-sm" onClick={() => switchTo(account.id)}>
            Use
          </button>
        )}
      </div>
    </div>
  );
}

function Rail() {
  const { snap, saveSettings, openAdd } = useRelay();
  const now = useNow();
  if (!snap) return null;
  const next = snap.accounts.find((a) => a.id === snap.nextId);
  const active = snap.accounts.find((a) => a.isActive);
  const pref = snap.accounts.find((a) => a.isPreferred);
  return (
    <div className="space-y-3.5">
      <div className="card card-pad">
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-2">
            <Zap size={14} className="text-[var(--color-mint)]" />
            <span className="text-[12.3px] font-medium">Auto-switch</span>
          </div>
          <Toggle
            on={snap.settings.autoSwitch}
            onChange={(v) => saveSettings({ ...snap.settings, autoSwitch: v })}
            label="Auto-switch"
          />
        </div>
        <p className="text-[11.3px] text-[var(--color-muted)] leading-relaxed mt-2 mb-0">
          When the active account hits its limit, Relay moves Codex to the
          account with the most room.
        </p>
        <div className="divider my-3" />
        <div className="flex items-center justify-between">
          <div>
            <div className="text-[11.8px]">Return to preferred</div>
            <div className="text-[10.5px] text-[var(--color-faint)] mt-0.5">
              {pref?.email ?? "First account"}
            </div>
          </div>
          <Toggle
            on={snap.settings.returnToPreferred}
            onChange={(v) =>
              saveSettings({ ...snap.settings, returnToPreferred: v })
            }
            label="Return to preferred"
          />
        </div>
        <div className="divider my-3" />
        <div className="flex items-center justify-between text-[10.8px] text-[var(--color-faint)]">
          <span className="flex items-center gap-1.5">
            <Gauge size={12} /> Every {snap.settings.pollSeconds}s
          </span>
          <span>
            {snap.paused
              ? "Paused"
              : snap.settings.autoSwitch
                ? "Watching"
                : "Off"}
          </span>
        </div>
      </div>

      <div className="card card-pad">
        <SectionTitle title="Up next" hint="The hand-off target" />
        {next ? (
          <div>
            <div className="flex items-center gap-2.5">
              <Avatar
                label={next.email ?? next.label}
                index={next.position}
                size={30}
              />
              <div className="min-w-0">
                <div className="text-[11.8px] truncate">{next.email}</div>
                <div className="text-[10.5px] text-[var(--color-faint)]">
                  {next.usage
                    ? `${Math.round(100 - maxPct(next))}% room · resets ${resetIn(
                        next.usage.primary?.resetAt ?? 0,
                        now,
                      )}`
                    : "Waiting for usage"}
                </div>
              </div>
            </div>
            <div className="mt-2.5">
              <Bar value={maxPct(next)} />
            </div>
            <div className="text-[10.5px] text-[var(--color-faint)] mt-2">
              Relay uses this account only when the active one is limited.
            </div>
          </div>
        ) : (
          <div className="text-[11.3px] text-[var(--color-muted)]">
            {snap.accounts.length > 1
              ? "No other account has room right now."
              : "Add a second account to give Relay somewhere to move."}
          </div>
        )}
        {snap.accounts.length === 1 && (
          <button className="btn btn-sm w-full mt-3" onClick={openAdd}>
            <Plus size={12} /> Add account
          </button>
        )}
      </div>

      <div className="card card-pad">
        <SectionTitle
          title="Recent activity"
          right={
            <span className="text-[10px] text-[var(--color-faint)]">
              {active ? `on ${clock(now)}` : ""}
            </span>
          }
        />
        {snap.activities.length === 0 ? (
          <div className="text-[11.3px] text-[var(--color-faint)]">
            Switches and sign-ins will show here.
          </div>
        ) : (
          <div className="space-y-2.5">
            {snap.activities.slice(0, 5).map((a) => (
              <div key={a.id} className="flex gap-2.5">
                <span
                  className="dot mt-1.5"
                  style={{
                    background:
                      a.kind === "switch"
                        ? "#5be7a9"
                        : a.kind === "limit"
                          ? "#ffb35c"
                          : a.kind === "error"
                            ? "#ff6b6b"
                            : "#7aa7ff",
                  }}
                />
                <div className="min-w-0">
                  <div className="text-[11.3px] leading-snug">{a.title}</div>
                  <div className="text-[10.5px] text-[var(--color-faint)]">
                    {relative(a.ts, now)}
                  </div>
                </div>
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}

export function Dashboard({ onNavigate }: { onNavigate: (p: Page) => void }) {
  const { snap, refresh, openAdd, importCurrent } = useRelay();
  const now = useNow();
  if (!snap) return null;

  return (
    <div className="fade-in">
      <div className="page-head">
        <div>
          <h1 className="page-title">Dashboard</h1>
          <p className="page-sub">
            {snap.accounts.length === 0
              ? "Connect your ChatGPT accounts to Codex Relay."
              : `${snap.accounts.length} ${
                  snap.accounts.length === 1 ? "account" : "accounts"
                } · ${snap.codexRunning ? "Codex is open" : "Codex is closed"} · ${snap.paused ? "auto-switch paused" : "watching limits"}`}
          </p>
        </div>
        <div className="flex items-center gap-2">
          {snap.accounts.length > 0 && (
            <>
              <button className="btn btn-ghost" onClick={() => refresh()}>
                <RefreshCw size={13} />
                Check now
              </button>
              <button className="btn" onClick={openAdd}>
                <Plus size={14} />
                Add account
              </button>
            </>
          )}
        </div>
      </div>

      {snap.accounts.length === 0 ? (
        <Onboarding onNavigate={onNavigate} />
      ) : (
        <div className="two-col">
          <div className="space-y-4 min-w-0">
            <Hero />
            <div>
              <SectionTitle
                title="Accounts"
                hint="Click Use to move Codex to that account. Codex restarts once."
                right={
                  <button
                    className="link text-[11.5px] inline-flex items-center gap-1"
                    onClick={() => onNavigate("accounts")}
                  >
                    Manage <ChevronRight size={12} />
                  </button>
                }
              />
              <div className="grid-accounts">
                {snap.accounts.map((a) => (
                  <AccountCard key={a.id} account={a} />
                ))}
              </div>
            </div>
          </div>
          <Rail />
        </div>
      )}

      {snap.accounts.length > 0 && !snap.unmanagedLogin && (
        <div className="mt-4 flex items-center gap-2 text-[10.5px] text-[var(--color-faint)]">
          <ArrowRightLeft size={11} />
          A switch closes and reopens Codex once, so it can read the new login.
          <span className="text-[var(--color-line-2)]">·</span>
          <button className="link" onClick={() => importCurrent()}>
            Re-import current login
          </button>
          <span className="text-[var(--color-line-2)]">·</span>
          <span>Last check {relative(snap.lastCheckAt, now)}</span>
        </div>
      )}
    </div>
  );
}

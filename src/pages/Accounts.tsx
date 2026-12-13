import { useState } from "react";
import {
  GripVertical,
  LogIn,
  Pencil,
  Plus,
  Star,
  Trash2,
  Users,
} from "lucide-react";
import { useRelay, useNow } from "../lib/store";
import { Avatar, Bar, Chip, Empty, Modal } from "../components/ui";
import {
  pct,
  planLabel,
  relative,
  resetIn,
  statusLabel,
  toneFor,
  windowLabel,
} from "../lib/format";
import type { Account } from "../types";

function UsageCell({ account, now }: { account: Account; now: number }) {
  const u = account.usage;
  if (!u) {
    return (
      <div className="text-[10.8px] text-[var(--color-faint)]">Waiting for usage…</div>
    );
  }
  const rows = [
    u.primary
      ? {
          label: windowLabel(u.primary.windowSeconds),
          p: u.primary.usedPercent,
          reset: u.primary.resetAt,
        }
      : null,
    u.secondary
      ? {
          label: windowLabel(u.secondary.windowSeconds),
          p: u.secondary.usedPercent,
          reset: u.secondary.resetAt,
        }
      : null,
  ].filter(Boolean) as { label: string; p: number; reset: number }[];
  if (!rows.length) {
    return <div className="text-[10.8px] text-[var(--color-faint)]">No window</div>;
  }
  return (
    <div className="space-y-1.5 w-[168px]">
      {rows.map((r) => (
        <div key={r.label}>
          <div className="flex items-center justify-between text-[10px] mb-0.5">
            <span className="text-[var(--color-faint)]">{r.label}</span>
            <span className="num text-[var(--color-muted)]">
              {pct(r.p)}
              <span className="text-[var(--color-faint)]">
                {" "}
                · {r.reset > now ? resetIn(r.reset, now) : "reset"}
              </span>
            </span>
          </div>
          <Bar value={r.p} className="!h-[4px]" />
        </div>
      ))}
    </div>
  );
}

export function Accounts() {
  const {
    snap,
    openAdd,
    switchTo,
    removeAccount,
    renameAccount,
    reorder,
  } = useRelay();
  const now = useNow();
  const [dragId, setDragId] = useState<string | null>(null);
  const [overId, setOverId] = useState<string | null>(null);
  const [renaming, setRenaming] = useState<Account | null>(null);
  const [name, setName] = useState("");
  const [removing, setRemoving] = useState<Account | null>(null);

  if (!snap) return null;

  const move = (from: string, to: string) => {
    if (from === to) return;
    const ids = snap.accounts.map((a) => a.id);
    const i = ids.indexOf(from);
    const j = ids.indexOf(to);
    if (i < 0 || j < 0) return;
    ids.splice(i, 1);
    ids.splice(j, 0, from);
    void reorder(ids);
  };

  return (
    <div className="fade-in">
      <div className="page-head">
        <div>
          <h1 className="page-title">Accounts</h1>
          <p className="page-sub">
            The first account is preferred. Relay returns to it when its limit
            resets.
          </p>
        </div>
        <button className="btn btn-primary" onClick={openAdd}>
          <Plus size={14} /> Add account
        </button>
      </div>

      {snap.accounts.length === 0 ? (
        <Empty
          icon={<Users size={22} />}
          title="No accounts yet"
          body="Import the account Codex uses now, or add another ChatGPT account with Google or email."
          action={
            <button className="btn btn-primary" onClick={openAdd}>
              <Plus size={14} /> Add account
            </button>
          }
        />
      ) : (
        <div className="card overflow-hidden">
          <div
            className="grid items-center gap-3 px-3.5 py-2 border-b border-[var(--color-line)] text-[10px] uppercase tracking-[0.8px] text-[var(--color-faint)]"
            style={{
              gridTemplateColumns:
                "18px minmax(150px,1.5fr) 80px minmax(160px,1fr) 82px 176px",
            }}
          >
            <span />
            <span>Account</span>
            <span>Plan</span>
            <span>Usage</span>
            <span>Status</span>
            <span className="text-right">Actions</span>
          </div>
          <div>
            {snap.accounts.map((a) => {
              const status = statusLabel(a, now);
              const top = Math.max(
                a.usage?.primary?.usedPercent ?? 0,
                a.usage?.secondary?.usedPercent ?? 0,
              );
              return (
                <div
                  key={a.id}
                  draggable
                  onDragStart={() => setDragId(a.id)}
                  onDragEnd={() => {
                    setDragId(null);
                    setOverId(null);
                  }}
                  onDragOver={(e) => {
                    e.preventDefault();
                    setOverId(a.id);
                  }}
                  onDrop={(e) => {
                    e.preventDefault();
                    if (dragId) move(dragId, a.id);
                    setDragId(null);
                    setOverId(null);
                  }}
                  className={`grid items-center gap-3 px-3.5 py-2.5 border-b border-[var(--color-line)] last:border-0 hover-row ${
                    dragId === a.id ? "opacity-50" : ""
                  } ${overId === a.id && dragId !== a.id ? "bg-[#12161c]" : ""}`}
                  style={{
                    gridTemplateColumns:
                      "18px minmax(150px,1.5fr) 80px minmax(160px,1fr) 82px 176px",
                  }}
                >
                  <div className="text-[var(--color-faint)] cursor-grab active:cursor-grabbing">
                    <GripVertical size={14} />
                  </div>
                  <div className="flex items-center gap-2.5 min-w-0">
                    <Avatar
                      label={a.email ?? a.label}
                      index={a.position}
                      size={31}
                      ring={a.isActive}
                    />
                    <div className="min-w-0">
                      <div className="flex items-center gap-1.5">
                        <span className="text-[12px] font-medium truncate">
                          {a.label}
                        </span>
                        {a.isPreferred && (
                          <Star
                            size={11}
                            className="text-[var(--color-amber)] shrink-0"
                            fill="currentColor"
                          />
                        )}
                        {a.isActive && (
                          <span className="chip chip-mint !h-[17px] !text-[9px]">
                            active
                          </span>
                        )}
                      </div>
                      <div className="text-[10.6px] text-[var(--color-muted)] truncate">
                        {a.email}
                      </div>
                    </div>
                  </div>
                  <div>
                    <Chip tone="plain">{planLabel(a.plan)}</Chip>
                  </div>
                  <UsageCell account={a} now={now} />
                  <div>
                    <span
                      className={`chip ${
                        status.tone === "red"
                          ? "chip-red"
                          : status.tone === "amber"
                            ? "chip-amber"
                            : status.tone === "mint"
                              ? "chip-mint"
                              : "chip-plain"
                      } !h-[19px] !text-[10px]`}
                    >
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
                      {status.label}
                    </span>
                  </div>
                  <div className="flex items-center justify-end gap-1.5">
                    {a.isActive ? (
                      <span className="text-[10.5px] text-[var(--color-mint)] mr-1">
                        In Codex
                      </span>
                    ) : a.needsLogin ? (
                      <button className="btn btn-sm" onClick={openAdd}>
                        <LogIn size={12} /> Sign in
                      </button>
                    ) : (
                      <button
                        className="btn btn-sm"
                        onClick={() => switchTo(a.id)}
                        title={`Use ${a.email ?? a.label} in Codex`}
                      >
                        Use
                      </button>
                    )}
                    <button
                      className="btn btn-ghost btn-icon btn-sm"
                      title="Sign in again"
                      onClick={openAdd}
                    >
                      <LogIn size={13} />
                    </button>
                    <button
                      className="btn btn-ghost btn-icon btn-sm"
                      title="Rename"
                      onClick={() => {
                        setRenaming(a);
                        setName(a.label);
                      }}
                    >
                      <Pencil size={13} />
                    </button>
                    <button
                      className="btn btn-ghost btn-icon btn-sm"
                      title={a.isActive ? "Switch away before removing" : "Remove"}
                      onClick={() => setRemoving(a)}
                      disabled={a.isActive}
                    >
                      <Trash2 size={13} />
                    </button>
                  </div>
                </div>
              );
            })}
          </div>
          <div className="px-4 py-2.5 bg-[#0a0c10] text-[10.5px] text-[var(--color-faint)] flex items-center justify-between">
            <span>
              Drag rows to change the order. The first row is your preferred
              account.
            </span>
            <span className="num">
              {snap.accounts.length} / unlimited
            </span>
          </div>
        </div>
      )}

      <div className="mt-4 grid grid-cols-3 gap-3">
        {[
          {
            t: "Preferred first",
            d: "Relay always returns to the first account when its window resets.",
            tone: "mint",
          },
          {
            t: "One switch, one restart",
            d: "Codex reads the login on start, so Relay restarts it once per switch.",
            tone: "blue",
          },
          {
            t: "Tokens encrypted",
            d: "Each login is sealed with Windows DPAPI for your user only.",
            tone: "amber",
          },
        ].map((x) => (
          <div key={x.t} className="card card-pad">
            <div className="flex items-center gap-1.5">
              <span
                className="dot"
                style={{
                  background:
                    x.tone === "mint"
                      ? "#5be7a9"
                      : x.tone === "blue"
                        ? "#7aa7ff"
                        : "#ffb35c",
                }}
              />
              <span className="text-[11.5px] font-medium">{x.t}</span>
            </div>
            <p className="text-[11px] text-[var(--color-muted)] mt-1.5 mb-0 leading-relaxed">
              {x.d}
            </p>
          </div>
        ))}
      </div>

      {renaming && (
        <Modal
          title="Rename account"
          subtitle="Only the label changes. The email and login stay the same."
          onClose={() => setRenaming(null)}
          footer={
            <>
              <button className="btn btn-ghost" onClick={() => setRenaming(null)}>
                Cancel
              </button>
              <button
                className="btn btn-primary"
                disabled={!name.trim()}
                onClick={async () => {
                  await renameAccount(renaming.id, name.trim());
                  setRenaming(null);
                }}
              >
                Save
              </button>
            </>
          }
        >
          <label className="field-label">Label</label>
          <input
            className="input"
            value={name}
            maxLength={40}
            autoFocus
            onChange={(e) => setName(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === "Enter" && name.trim()) {
                void renameAccount(renaming.id, name.trim());
                setRenaming(null);
              }
            }}
          />
        </Modal>
      )}

      {removing && (
        <Modal
          title="Remove this account?"
          subtitle="The saved login is deleted from Relay. Your Codex files are not touched."
          onClose={() => setRemoving(null)}
          footer={
            <>
              <button className="btn btn-ghost" onClick={() => setRemoving(null)}>
                Cancel
              </button>
              <button
                className="btn btn-danger"
                onClick={async () => {
                  await removeAccount(removing.id);
                  setRemoving(null);
                }}
              >
                <Trash2 size={13} /> Remove
              </button>
            </>
          }
        >
          <div className="flex items-center gap-2.5 rounded-lg border border-[var(--color-line)] bg-[#0a0c10] p-2.5">
            <Avatar label={removing.email ?? removing.label} index={removing.position} size={30} />
            <div className="min-w-0">
              <div className="text-[12px]">{removing.label}</div>
              <div className="text-[10.8px] text-[var(--color-muted)]">
                {removing.email} · {pct(Math.max(removing.usage?.primary?.usedPercent ?? 0, removing.usage?.secondary?.usedPercent ?? 0))} used
              </div>
            </div>
          </div>
        </Modal>
      )}
    </div>
  );
}

import { useCallback, useEffect, useState, type ReactNode } from "react";
import {
  Bell,
  Check,
  Code2,
  Cpu,
  ExternalLink,
  FolderOpen,
  HardDrive,
  Info,
  Power,
  RefreshCcw,
  RotateCcw,
  ShieldCheck,
  Zap,
} from "lucide-react";
import { useRelay } from "../lib/store";
import { api } from "../api";
import { Chip, Spinner, Toggle } from "../components/ui";
import { shortPath } from "../lib/format";
import type { ModelCatalog } from "../types";

function Row({
  icon,
  title,
  desc,
  children,
}: {
  icon?: ReactNode;
  title: string;
  desc: string;
  children: ReactNode;
}) {
  return (
    <div className="flex items-start justify-between gap-5 py-3.5 border-b border-[var(--color-line)] last:border-0">
      <div className="flex gap-2.5 min-w-0">
        {icon && (
          <div className="mt-0.5 text-[var(--color-faint)] shrink-0">{icon}</div>
        )}
        <div className="min-w-0">
          <div className="text-[12.3px] font-medium">{title}</div>
          <div className="text-[11.3px] text-[var(--color-muted)] mt-0.5 leading-relaxed">
            {desc}
          </div>
        </div>
      </div>
      <div className="shrink-0 pt-0.5">{children}</div>
    </div>
  );
}

function Card({
  title,
  hint,
  icon,
  children,
}: {
  title: string;
  hint?: string;
  icon?: ReactNode;
  children: ReactNode;
}) {
  return (
    <div className="card card-pad">
      <div className="flex items-center gap-2 mb-1">
        {icon && <span className="text-[var(--color-mint)]">{icon}</span>}
        <h2 className="text-[12.5px] font-semibold m-0">{title}</h2>
      </div>
      {hint && (
        <p className="text-[11px] text-[var(--color-faint)] mt-0 mb-1.5">{hint}</p>
      )}
      {children}
    </div>
  );
}

function ModelCard() {
  const { snap, applyModel } = useRelay();
  const accounts = snap?.accounts ?? [];
  const activeId = accounts.find((a) => a.isActive)?.id ?? null;
  const [accountId, setAccountId] = useState<string | null>(null);
  const [catalog, setCatalog] = useState<ModelCatalog | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState("");
  const [selected, setSelected] = useState("");
  const [effort, setEffort] = useState("");
  const [saving, setSaving] = useState(false);
  const chosenId = accountId ?? activeId;
  const active = chosenId != null && chosenId === activeId;

  const load = useCallback(
    async (refresh: boolean) => {
      if (!chosenId) return;
      setLoading(true);
      setError("");
      try {
        const cat = await api.listModels(chosenId, refresh);
        setCatalog(cat);
        const pick =
          cat.models.find((m) => m.id === snap?.settings.model) ?? cat.models[0];
        setSelected(pick?.id ?? "");
        const savedEffort = snap?.settings.modelEffort ?? "";
        setEffort(
          pick?.efforts.some((e) => e.id === savedEffort)
            ? savedEffort
            : pick?.defaultEffort ?? "",
        );
      } catch (e) {
        setError(String(e));
        setCatalog(null);
      } finally {
        setLoading(false);
      }
    },
    [chosenId, snap?.settings.model, snap?.settings.modelEffort],
  );

  useEffect(() => {
    void load(false);
  }, [chosenId]); // eslint-disable-line react-hooks/exhaustive-deps

  const model = catalog?.models.find((m) => m.id === selected) ?? null;
  const plan = catalog?.plan ?? accounts.find((a) => a.id === chosenId)?.plan;

  const save = async () => {
    if (!chosenId || !selected) return;
    setSaving(true);
    try {
      await applyModel(chosenId, selected, effort, active);
    } finally {
      setSaving(false);
    }
  };

  if (accounts.length === 0) {
    return (
      <Card
        title="Model"
        hint="Choose the model for the Codex app and for tasks."
        icon={<Cpu size={14} />}
      >
        <div className="text-[11.5px] text-[var(--color-muted)]">
          Add a ChatGPT account first. Relay reads the model list from the
          account.
        </div>
      </Card>
    );
  }

  return (
    <Card
      title="Model"
      hint="Each account has its own list. Relay shows only the models that account can use."
      icon={<Cpu size={14} />}
    >
      <div className="flex items-center gap-2 mb-3">
        <select
          className="input"
          value={chosenId ?? ""}
          onChange={(e) => setAccountId(e.target.value)}
        >
          {accounts.map((a) => (
            <option key={a.id} value={a.id}>
              {a.email ?? a.label}
              {a.isActive ? " (active in Codex)" : ""}
            </option>
          ))}
        </select>
        <button
          className="btn btn-ghost btn-icon"
          title="Refresh the model list"
          onClick={() => void load(true)}
          disabled={loading}
        >
          <RefreshCcw size={13} />
        </button>
      </div>

      {loading ? (
        <div className="flex items-center gap-2 text-[11.2px] text-[var(--color-muted)] py-3">
          <Spinner size={14} /> Reading models for this account…
        </div>
      ) : error ? (
        <div className="rounded-lg border border-[rgba(255,107,107,0.25)] bg-[rgba(255,107,107,0.06)] p-3">
          <div className="text-[11.2px] text-[#ffb4b4] whitespace-pre-wrap">{error}</div>
          <button className="btn btn-sm mt-2" onClick={() => void load(true)}>
            Try again
          </button>
        </div>
      ) : catalog && catalog.models.length > 0 ? (
        <>
          <div className="flex items-center gap-2 mb-2 text-[10.5px] text-[var(--color-faint)]">
            <span>
              {catalog.models.length} model{catalog.models.length === 1 ? "" : "s"} available
              {plan ? ` on ${plan}` : ""}
            </span>
            {active && <Chip tone="mint">active account</Chip>}
          </div>
          <div className="grid gap-2">
            {catalog.models.map((m) => (
              <button
                key={m.id}
                type="button"
                onClick={() => {
                  setSelected(m.id);
                  setEffort(m.defaultEffort);
                }}
                className={`text-left rounded-lg border p-2.5 transition-colors ${
                  selected === m.id
                    ? "border-[rgba(91,231,169,0.4)] bg-[rgba(91,231,169,0.06)]"
                    : "border-[var(--color-line)] bg-[#0a0c10] hover:border-[var(--color-line-2)]"
                }`}
              >
                <div className="flex items-center gap-2">
                  <span className="text-[11.8px] font-medium">{m.name}</span>
                  {snap?.settings.model === m.id && <Chip tone="mint">saved</Chip>}
                  {selected === m.id && (
                    <Check size={13} className="ml-auto text-[var(--color-mint)]" />
                  )}
                </div>
                <div className="text-[10.6px] text-[var(--color-muted)] mt-0.5">
                  {m.description}
                </div>
              </button>
            ))}
          </div>

          {model && model.efforts.length > 0 && (
            <div className="mt-3">
              <label className="field-label">Reasoning effort</label>
              <select
                className="input"
                value={effort}
                onChange={(e) => setEffort(e.target.value)}
              >
                {model.efforts.map((e) => (
                  <option key={e.id} value={e.id}>
                    {e.id}
                    {e.description ? ` — ${e.description}` : ""}
                  </option>
                ))}
              </select>
            </div>
          )}

          <div className="flex items-start justify-between gap-3 mt-3">
            <div className="text-[10.5px] text-[var(--color-faint)] leading-relaxed max-w-[430px]">
              {active
                ? "Codex reads this when a new thread starts. Restart Codex to be sure."
                : "This is not the active account. Relay saves the model for tasks and for when you switch."}
            </div>
            <button
              className="btn btn-primary btn-sm shrink-0"
              onClick={() => void save()}
              disabled={saving || !selected}
            >
              {saving ? <Spinner size={12} /> : <Check size={12} />}
              {active ? "Use in Codex" : "Save model"}
            </button>
          </div>
        </>
      ) : (
        <div className="text-[11.2px] text-[var(--color-muted)]">
          This account lists no models right now. Try again after a moment.
        </div>
      )}
    </Card>
  );
}

export function Settings() {
  const { snap, saveSettings, setPaused, openCodex, openDataDir, quit } =
    useRelay();
  const [path, setPath] = useState("");
  useEffect(() => {
    setPath(snap?.settings.codexPath ?? "");
  }, [snap?.settings.codexPath]);
  if (!snap) return null;
  const s = snap.settings;

  return (
    <div className="fade-in max-w-[820px]">
      <div className="page-head">
        <div>
          <h1 className="page-title">Settings</h1>
          <p className="page-sub">Models, automatic switching, Codex and local data.</p>
        </div>
      </div>

      <div className="space-y-3.5">
        <ModelCard />

        <Card
          title="Automatic switching"
          hint="Relay checks the usage of every account on a timer."
          icon={<Zap size={14} />}
        >
          <Row
            title="Switch on a limit"
            desc="When the active account is out, move Codex to the account with the most room."
          >
            <Toggle
              on={s.autoSwitch}
              onChange={(v) => saveSettings({ ...s, autoSwitch: v })}
              label="Switch on a limit"
            />
          </Row>
          <Row
            title="Return to the preferred account"
            desc="When the first account resets, Relay offers to move back. If Codex is open, it asks first."
          >
            <Toggle
              on={s.returnToPreferred}
              onChange={(v) => saveSettings({ ...s, returnToPreferred: v })}
              label="Return to preferred"
            />
          </Row>
          <Row
            title="Restart Codex after a switch"
            desc="Required to apply a new login. If off, Relay asks before it closes Codex."
            icon={<RotateCcw size={14} />}
          >
            <Toggle
              on={s.autoRestartCodex}
              onChange={(v) => saveSettings({ ...s, autoRestartCodex: v })}
              label="Restart Codex"
            />
          </Row>
          <Row
            title="Windows notifications"
            desc="Tell me when Relay switches accounts or every account is at its limit."
            icon={<Bell size={14} />}
          >
            <Toggle
              on={s.notifications}
              onChange={(v) => saveSettings({ ...s, notifications: v })}
              label="Notifications"
            />
          </Row>
          <Row
            title="Pause everything"
            desc="Usage still updates, but Relay will not switch an account."
          >
            <Toggle
              on={snap.paused}
              onChange={(v) => setPaused(v)}
              label="Pause"
            />
          </Row>
          <div className="flex items-center justify-between pt-3.5">
            <div>
              <div className="text-[12.3px] font-medium">Check every</div>
              <div className="text-[11.3px] text-[var(--color-muted)] mt-0.5">
                Faster checks react sooner and use a few more requests.
              </div>
            </div>
            <div className="seg">
              {[15, 30, 60, 120].map((n) => (
                <button
                  key={n}
                  className={s.pollSeconds === n ? "on" : ""}
                  onClick={() => saveSettings({ ...s, pollSeconds: n })}
                >
                  {n}s
                </button>
              ))}
            </div>
          </div>
        </Card>

        <Card
          title="Codex"
          hint="Relay uses the Codex app that is installed on this PC."
          icon={<Code2 size={14} />}
        >
          <div className="rounded-lg border border-[var(--color-line)] bg-[#0a0c10] p-2.5 mb-3">
            <div className="text-[9.5px] uppercase tracking-[0.8px] text-[var(--color-faint)]">
              Detected
            </div>
            <div className="text-[11px] font-mono mt-0.5 break-all text-[var(--color-muted)] select-text">
              {snap.codexCli ?? "Codex was not found"}
            </div>
          </div>
          <label className="field-label">Custom Codex path (optional)</label>
          <div className="flex gap-2">
            <input
              className="input"
              placeholder="C:\Program Files\WindowsApps\...\codex.exe"
              value={path}
              onChange={(e) => setPath(e.target.value)}
            />
            <button
              className="btn"
              onClick={() =>
                saveSettings({
                  ...s,
                  codexPath: path.trim() ? path.trim() : null,
                })
              }
            >
              Save
            </button>
            <button
              className="btn btn-ghost"
              onClick={() => {
                setPath("");
                saveSettings({ ...s, codexPath: null });
              }}
              title="Use the detected Codex"
            >
              <RefreshCcw size={13} />
            </button>
          </div>
          <div className="flex gap-2 mt-3">
            <button className="btn btn-sm" onClick={() => openCodex()}>
              <ExternalLink size={12} /> Open Codex
            </button>
            <span className="text-[10.8px] text-[var(--color-faint)] self-center">
              {snap.codexRunning ? "Codex is running" : "Codex is closed"}
            </span>
          </div>
        </Card>

        <Card
          title="Data and privacy"
          hint="Everything stays on this PC. Relay has no server."
          icon={<ShieldCheck size={14} />}
        >
          <div className="rounded-lg border border-[var(--color-line)] bg-[#0a0c10] p-2.5">
            <div className="text-[9.5px] uppercase tracking-[0.8px] text-[var(--color-faint)]">
              Relay folder
            </div>
            <div className="text-[11px] font-mono mt-0.5 break-all text-[var(--color-muted)] select-text">
              {snap.dataDir}
            </div>
          </div>
          <div className="flex items-center gap-2 mt-3">
            <button className="btn btn-sm" onClick={() => openDataDir()}>
              <FolderOpen size={12} /> Open folder
            </button>
            <span className="text-[10.8px] text-[var(--color-faint)]">
              Backups of each replaced Codex login are in{" "}
              <span className="font-mono">backups/</span>.
            </span>
          </div>
          <div className="mt-3 grid grid-cols-2 gap-2">
            <div className="rounded-lg border border-[var(--color-line)] p-2.5">
              <div className="flex items-center gap-1.5 text-[11px]">
                <HardDrive size={12} className="text-[var(--color-mint)]" />
                Encryption
              </div>
              <div className="text-[10.7px] text-[var(--color-faint)] mt-1">
                Windows DPAPI, tied to your Windows user.
              </div>
            </div>
            <div className="rounded-lg border border-[var(--color-line)] p-2.5">
              <div className="flex items-center gap-1.5 text-[11px]">
                <Info size={12} className="text-[var(--color-blue)]" />
                Network
              </div>
              <div className="text-[10.7px] text-[var(--color-faint)] mt-1">
                Only to chatgpt.com and auth.openai.com.
              </div>
            </div>
          </div>
        </Card>

        <Card title="About" icon={<Info size={14} />}>
          <div className="flex items-center justify-between py-1">
            <div>
              <div className="text-[12px]">
                Codex Relay <span className="text-[var(--color-faint)]">v{snap.version}</span>
              </div>
              <div className="text-[10.8px] text-[var(--color-faint)] mt-0.5">
                Built with Rust and Tauri. Use only accounts you own.
              </div>
            </div>
            <button className="btn btn-danger btn-sm" onClick={() => quit()}>
              <Power size={12} /> Quit Relay
            </button>
          </div>
        </Card>

        <div className="text-[10.5px] text-[var(--color-faint)] px-1 flex items-center gap-2">
          <HardDrive size={11} />
          Relay data folder: {shortPath(snap.dataDir, 60)}
        </div>
      </div>
    </div>
  );
}

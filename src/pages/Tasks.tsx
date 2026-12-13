import { useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";
import {
  ArrowRightLeft,
  CheckCircle2,
  ChevronRight,
  CircleSlash,
  FileCode2,
  FolderOpen,
  ListChecks,
  Loader2,
  Play,
  Plus,
  RefreshCw,
  Square,
  Terminal,
  Trash2,
  TriangleAlert,
  UserPlus,
} from "lucide-react";
import { api } from "../api";
import { useRelay, useNow } from "../lib/store";
import { Avatar, Chip, Empty, Spinner } from "../components/ui";
import { relative, shortPath } from "../lib/format";
import type { Job, JobEvent, JobStatus, JobSummary, ModelInfo, TaskInput } from "../types";

const statusMeta: Record<
  JobStatus,
  { label: string; color: string; bg: string; border: string }
> = {
  queued: { label: "Queued", color: "#a9b4c6", bg: "#141820", border: "#2a303b" },
  running: { label: "Running", color: "#5be7a9", bg: "rgba(91,231,169,0.08)", border: "rgba(91,231,169,0.25)" },
  waiting: { label: "Waiting for reset", color: "#ffc98f", bg: "rgba(255,179,92,0.08)", border: "rgba(255,179,92,0.25)" },
  done: { label: "Done", color: "#9fc0ff", bg: "rgba(122,167,255,0.08)", border: "rgba(122,167,255,0.25)" },
  failed: { label: "Failed", color: "#ffaaaa", bg: "rgba(255,107,107,0.08)", border: "rgba(255,107,107,0.25)" },
  cancelled: { label: "Cancelled", color: "#8b93a5", bg: "#141820", border: "#2a303b" },
};

function StatusPill({ status }: { status: JobStatus }) {
  const m = statusMeta[status] ?? statusMeta.queued;
  return (
    <span
      className="chip"
      style={{ color: m.color, background: m.bg, borderColor: m.border }}
    >
      <span
        className={`dot ${status === "running" ? "pulse" : ""}`}
        style={{ background: m.color }}
      />
      {m.label}
    </span>
  );
}

function JobRow({
  job,
  selected,
  onClick,
}: {
  job: JobSummary;
  selected: boolean;
  onClick: () => void;
}) {
  const now = useNow(5000);
  const m = statusMeta[job.status] ?? statusMeta.queued;
  return (
    <button
      onClick={onClick}
      className={`w-full text-left px-3 py-2.5 border-b border-[var(--color-line)] last:border-0 transition-colors ${
        selected ? "bg-[#12161c]" : "hover:bg-[#101319]"
      }`}
    >
      <div className="flex items-start gap-2">
        <span
          className={`dot mt-1.5 ${job.status === "running" ? "pulse" : ""}`}
          style={{ background: m.color }}
        />
        <div className="min-w-0 flex-1">
          <div className="text-[11.9px] font-medium leading-snug line-clamp-2">
            {job.title}
          </div>
          <div className="text-[10.5px] text-[var(--color-faint)] mt-0.5 truncate">
            {job.accountEmail ?? "No account"} · {relative(job.updatedAt, now)}
          </div>
          {job.switches > 0 && (
            <div className="text-[10px] text-[var(--color-mint)] mt-1 flex items-center gap-1">
              <ArrowRightLeft size={9} /> {job.switches} switch
              {job.switches === 1 ? "" : "es"}
            </div>
          )}
        </div>
        {job.status === "running" && (
          <Loader2 size={12} className="spin text-[var(--color-mint)] mt-0.5" />
        )}
      </div>
    </button>
  );
}

function EventView({ ev }: { ev: JobEvent }) {
  if (ev.kind === "agent") {
    return (
      <div className="rounded-xl border border-[var(--color-line)] bg-[#0f1218] p-3">
        <div className="flex items-center gap-1.5 text-[10px] uppercase tracking-[0.8px] text-[var(--color-faint)] mb-1.5">
          <span className="w-[14px] h-[14px] rounded-full bg-[rgba(91,231,169,0.12)] grid place-items-center">
            <span className="w-[5px] h-[5px] rounded-full bg-[var(--color-mint)]" />
          </span>
          Codex
        </div>
        <div className="text-[12.1px] leading-relaxed whitespace-pre-wrap break-words select-text">
          {ev.detail}
        </div>
      </div>
    );
  }
  if (ev.kind === "command") {
    return (
      <div className="rounded-xl border border-[var(--color-line)] bg-[#08090c] overflow-hidden">
        <div className="flex items-center gap-2 px-2.5 py-1.5 border-b border-[var(--color-line)] text-[10.5px] text-[var(--color-muted)]">
          <Terminal size={11} className="text-[var(--color-mint)]" />
          <span className="font-mono truncate">{ev.title}</span>
        </div>
        {ev.detail && (
          <pre className="px-2.5 py-2 text-[10.8px] leading-relaxed font-mono text-[#aeb6c6] whitespace-pre-wrap break-words max-h-[260px] overflow-auto select-text m-0">
            {ev.detail}
          </pre>
        )}
      </div>
    );
  }
  if (ev.kind === "switch") {
    return (
      <div className="flex items-center gap-2 py-1">
        <div className="h-px flex-1 bg-[rgba(91,231,169,0.2)]" />
        <div className="flex items-center gap-1.5 text-[10.8px] text-[var(--color-mint)]">
          <ArrowRightLeft size={11} />
          <span>{ev.title}</span>
        </div>
        <div className="h-px flex-1 bg-[rgba(91,231,169,0.2)]" />
      </div>
    );
  }
  if (ev.kind === "error") {
    return (
      <div className="rounded-xl border border-[rgba(255,107,107,0.28)] bg-[rgba(255,107,107,0.06)] p-2.5">
        <div className="flex items-center gap-1.5 text-[11px] font-medium text-[#ffb4b4]">
          <TriangleAlert size={12} /> {ev.title}
        </div>
        {ev.detail && (
          <div className="text-[11px] text-[#e2b6b6] mt-1 whitespace-pre-wrap break-words select-text">
            {ev.detail}
          </div>
        )}
      </div>
    );
  }
  if (ev.kind === "success") {
    return (
      <div className="rounded-xl border border-[rgba(91,231,169,0.25)] bg-[rgba(91,231,169,0.05)] p-2.5 flex items-start gap-2">
        <CheckCircle2 size={14} className="text-[var(--color-mint)] mt-0.5 shrink-0" />
        <div>
          <div className="text-[11.2px] text-[#a9f4d3]">{ev.title}</div>
          {ev.detail && (
            <div className="text-[10.8px] text-[var(--color-muted)] mt-0.5">
              {ev.detail}
            </div>
          )}
        </div>
      </div>
    );
  }
  if (ev.kind === "file") {
    return (
      <div className="rounded-xl border border-[var(--color-line)] bg-[#0d1015] p-2.5">
        <div className="flex items-center gap-1.5 text-[10.8px] text-[var(--color-muted)]">
          <FileCode2 size={11} /> {ev.title}
        </div>
        <div className="text-[10.6px] font-mono text-[var(--color-faint)] mt-1 whitespace-pre-wrap break-words">
          {ev.detail}
        </div>
      </div>
    );
  }
  return (
    <div className="text-[11px] text-[var(--color-faint)] px-1">
      {ev.title}
      {ev.detail ? ` · ${ev.detail}` : ""}
    </div>
  );
}

function Composer({
  onStarted,
  disabled,
  running,
}: {
  onStarted: () => void;
  disabled: boolean;
  running: boolean;
}) {
  const { startTask, toast, openAdd, snap } = useRelay();
  const [folder, setFolder] = useState("");
  const [prompt, setPrompt] = useState("");
  const [sandbox, setSandbox] = useState<TaskInput["sandbox"]>("workspace_write");
  const [models, setModels] = useState<ModelInfo[]>([]);
  const [model, setModel] = useState("");
  const [effort, setEffort] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");

  useEffect(() => {
    let alive = true;
    void api
      .listModels(null, false)
      .then((cat) => {
        if (alive) setModels(cat.models);
      })
      .catch(() => undefined);
    return () => {
      alive = false;
    };
  }, []);

  const pick = async () => {
    try {
      const dir = await open({
        directory: true,
        multiple: false,
        title: "Choose the folder for this task",
      });
      if (typeof dir === "string") setFolder(dir);
    } catch (e) {
      toast("error", String(e));
    }
  };

  const start = async () => {
    setError("");
    if (!folder.trim()) {
      setError("Choose a folder first.");
      return;
    }
    if (!prompt.trim()) {
      setError("Write what Codex should do.");
      return;
    }
    setBusy(true);
    try {
      await startTask({
        folder: folder.trim(),
        prompt: prompt.trim(),
        sandbox,
        model: model || null,
        effort: effort || null,
      });
      setPrompt("");
      onStarted();
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  if (!snap || snap.accounts.length === 0) {
    return (
      <div className="card h-full grid place-items-center p-6">
        <Empty
          icon={<ListChecks size={22} />}
          title="Add an account first"
          body="Relay runs tasks on your accounts. Add at least one ChatGPT account before you start a long task."
          action={
            <button className="btn btn-primary" onClick={openAdd}>
              <UserPlus size={14} /> Add account
            </button>
          }
        />
      </div>
    );
  }

  const shownModel =
    models.find((m) => m.id === model) ??
    models.find((m) => m.id === snap.settings.model) ??
    null;
  const effortChoices = shownModel?.efforts ?? [];
  const autoModel =
    models.find((m) => m.id === snap.settings.model)?.name ??
    snap.settings.model ??
    "account default";

  return (
    <div className="card h-full flex flex-col overflow-hidden">
      <div className="px-4 py-3 border-b border-[var(--color-line)] flex items-center justify-between">
        <div>
          <div className="text-[13px] font-semibold">New long task</div>
          <div className="text-[10.8px] text-[var(--color-faint)] mt-0.5">
            Relay continues it on another account when one hits its limit.
          </div>
        </div>
        <Chip tone="mint">
          <RefreshCw size={10} /> auto-resume
        </Chip>
      </div>
      <div className="p-4 overflow-y-auto flex-1">
        <label className="field-label">Folder</label>
        <div className="flex gap-2">
          <input
            className="input font-mono !text-[11px]"
            placeholder="Choose the project folder…"
            value={folder}
            onChange={(e) => setFolder(e.target.value)}
            spellCheck={false}
          />
          <button className="btn shrink-0" onClick={pick}>
            <FolderOpen size={13} /> Browse
          </button>
        </div>

        <label className="field-label mt-4">What should Codex do?</label>
        <textarea
          className="textarea"
          rows={7}
          placeholder="Example: Refactor the settings page, run the tests, and fix what fails. Keep the UI style."
          value={prompt}
          onChange={(e) => setPrompt(e.target.value)}
          onKeyDown={(e) => {
            if (e.ctrlKey && e.key === "Enter") void start();
          }}
        />

        <div className="grid grid-cols-2 gap-2 mt-4">
          <div>
            <label className="field-label">Model</label>
            <select
              className="input"
              value={model}
              onChange={(e) => {
                const id = e.target.value;
                setModel(id);
                const pick = models.find((m) => m.id === id);
                setEffort(pick?.defaultEffort ?? "");
              }}
            >
              <option value="">Auto — {autoModel}</option>
              {models.map((m) => (
                <option key={m.id} value={m.id}>
                  {m.name}
                </option>
              ))}
            </select>
          </div>
          <div>
            <label className="field-label">Reasoning effort</label>
            <select
              className="input"
              value={effort}
              onChange={(e) => setEffort(e.target.value)}
              disabled={effortChoices.length === 0}
            >
              <option value="">Auto</option>
              {effortChoices.map((e) => (
                <option key={e.id} value={e.id}>
                  {e.id}
                </option>
              ))}
            </select>
          </div>
        </div>
        <div className="mt-1.5 text-[10.4px] text-[var(--color-faint)] leading-relaxed">
          Models come from the active account. Relay checks the account that runs
          the task and uses that account's default if the model is not available.
        </div>

        <label className="field-label mt-4">Access</label>
        <div className="grid grid-cols-3 gap-2">
          {[
            {
              id: "read_only" as const,
              t: "Read only",
              d: "No writes",
            },
            {
              id: "workspace_write" as const,
              t: "Workspace",
              d: "Writes in the folder",
            },
            {
              id: "full" as const,
              t: "Full access",
              d: "No sandbox",
            },
          ].map((s) => (
            <button
              key={s.id}
              onClick={() => setSandbox(s.id)}
              className={`text-left rounded-lg border p-2.5 transition-colors ${
                sandbox === s.id
                  ? "border-[rgba(91,231,169,0.4)] bg-[rgba(91,231,169,0.06)]"
                  : "border-[var(--color-line)] bg-[#0a0c10] hover:border-[var(--color-line-2)]"
              }`}
            >
              <div className="text-[11.3px] font-medium">{s.t}</div>
              <div className="text-[10.2px] text-[var(--color-faint)] mt-0.5">
                {s.d}
              </div>
            </button>
          ))}
        </div>

        <div className="mt-3 text-[10.8px] text-[var(--color-faint)] leading-relaxed">
          Relay uses a clean Codex home with the model you choose and picks an
          account that is not in use by the Codex app when possible. The task
          keeps its thread across switches.
        </div>

        {error && (
          <div className="mt-3 text-[11.3px] text-[#ffb4b4] whitespace-pre-wrap">
            {error}
          </div>
        )}

        {running && (
          <div className="mt-3 text-[11.2px] text-[#ffc98f] flex items-center gap-1.5">
            <TriangleAlert size={12} /> A task is already running. Cancel it or
            wait.
          </div>
        )}
      </div>
      <div className="px-4 py-3 border-t border-[var(--color-line)] bg-[#0a0c10] flex items-center justify-between">
        <div className="text-[10.3px] text-[var(--color-faint)]">
          Ctrl + Enter to start · runs one task at a time
        </div>
        <button
          className="btn btn-primary"
          onClick={start}
          disabled={busy || disabled || running}
        >
          {busy ? <Spinner size={14} /> : <Play size={14} />}
          Start task
        </button>
      </div>
    </div>
  );
}

function JobDetail({
  job,
  onNew,
  onCancel,
}: {
  job: Job;
  onNew: () => void;
  onCancel: () => void;
}) {
  const now = useNow(5000);
  const ref = useRef<HTMLDivElement>(null);
  const active = job.status === "running" || job.status === "waiting";
  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    const near =
      el.scrollHeight - el.scrollTop - el.clientHeight < 220;
    if (near || job.status === "running") el.scrollTop = el.scrollHeight;
  }, [job.events.length, job.status]);

  return (
    <div className="card h-full flex flex-col overflow-hidden">
      <div className="px-4 py-3 border-b border-[var(--color-line)]">
        <div className="flex items-start justify-between gap-3">
          <div className="min-w-0">
            <div className="flex items-center gap-2">
              <StatusPill status={job.status} />
              <span className="text-[10.5px] text-[var(--color-faint)]">
                {relative(job.updatedAt, now)}
              </span>
            </div>
            <h2 className="text-[14px] font-semibold mt-1.5 mb-0 leading-snug">
              {job.title}
            </h2>
            <div className="flex items-center gap-2 mt-1 text-[10.6px] text-[var(--color-muted)] flex-wrap">
              <span className="font-mono truncate max-w-[280px]" title={job.folder}>
                {shortPath(job.folder, 48)}
              </span>
              <span className="text-[var(--color-line-2)]">·</span>
              <span className="flex items-center gap-1">
                <Avatar label={job.accountEmail} index={1} size={14} />
                {job.accountEmail ?? "No account"}
              </span>
              {job.model && (
                <>
                  <span className="text-[var(--color-line-2)]">·</span>
                  <span className="font-mono">{job.model}</span>
                </>
              )}
              {job.switches > 0 && (
                <>
                  <span className="text-[var(--color-line-2)]">·</span>
                  <span className="text-[var(--color-mint)]">
                    {job.switches} switch{job.switches === 1 ? "" : "es"}
                  </span>
                </>
              )}
            </div>
          </div>
          <div className="flex gap-2 shrink-0">
            <button className="btn btn-sm btn-ghost" onClick={onNew}>
              <Plus size={12} /> New task
            </button>
            {active && (
              <button className="btn btn-sm btn-danger" onClick={onCancel}>
                <Square size={11} /> Cancel
              </button>
            )}
          </div>
        </div>
        {job.status === "waiting" && (
          <div className="mt-2 rounded-lg border border-[rgba(255,179,92,0.24)] bg-[rgba(255,179,92,0.06)] px-2.5 py-1.5 text-[10.8px] text-[#ffc98f]">
            All accounts are limited. This task resumes by itself when one
            resets.
          </div>
        )}
        {job.status === "failed" && job.error && (
          <div className="mt-2 rounded-lg border border-[rgba(255,107,107,0.24)] bg-[rgba(255,107,107,0.06)] px-2.5 py-1.5 text-[10.8px] text-[#ffb4b4] whitespace-pre-wrap break-words">
            {job.error}
          </div>
        )}
      </div>

      <div ref={ref} className="flex-1 overflow-y-auto p-3.5 space-y-2.5 scroll">
        {job.events.map((ev, i) => (
          <EventView key={`${ev.ts}-${i}`} ev={ev} />
        ))}
        {job.events.length === 0 && (
          <div className="text-[11.5px] text-[var(--color-faint)] text-center py-8">
            Waiting for Codex…
          </div>
        )}
      </div>

      <div className="px-4 py-2.5 border-t border-[var(--color-line)] bg-[#0a0c10] flex items-center justify-between text-[10.4px] text-[var(--color-faint)]">
        <span className="flex items-center gap-1.5">
          {active ? (
            <>
              <Loader2 size={11} className="spin text-[var(--color-mint)]" />
              {job.status === "waiting" ? "Waiting for a reset" : "Codex is working"}
            </>
          ) : job.status === "done" ? (
            <>
              <CheckCircle2 size={11} className="text-[var(--color-mint)]" />
              Task complete
            </>
          ) : job.status === "cancelled" ? (
            <>
              <CircleSlash size={11} /> Task cancelled
            </>
          ) : (
            <>
              <TriangleAlert size={11} /> Task stopped
            </>
          )}
        </span>
        <span className="num">{job.events.length} events</span>
      </div>
    </div>
  );
}

export function Tasks() {
  const {
    snap,
    startTask,
    cancelTask,
    clearJobs,
    openAdd,
    toast,
  } = useRelay();
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [composing, setComposing] = useState(false);
  const [job, setJob] = useState<Job | null>(null);
  const pendingNew = useRef(false);
  const initialized = useRef(false);

  useEffect(() => {
    if (!snap || initialized.current) return;
    initialized.current = true;
    if (snap.jobs.length > 0) {
      setSelectedId(snap.jobs[0].id);
    } else {
      setComposing(true);
    }
  }, [snap]);

  useEffect(() => {
    if (pendingNew.current && snap?.runningJobId) {
      pendingNew.current = false;
      setSelectedId(snap.runningJobId);
      setComposing(false);
    }
  }, [snap?.runningJobId]);

  useEffect(() => {
    if (!selectedId) {
      setJob(null);
      return;
    }
    let alive = true;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const load = async () => {
      try {
        const j = await api.getJob(selectedId);
        if (alive) setJob(j);
      } catch {
        /* the job was cleared */
      }
    };
    void load();
    const refresh = () => {
      clearTimeout(timer);
      timer = setTimeout(load, 220);
    };
    const un1 = listen<{ jobId: string }>("job://event", (e) => {
      if (e.payload.jobId === selectedId) refresh();
    });
    const un2 = listen<JobSummary>("job://summary", (e) => {
      if (e.payload.id === selectedId) refresh();
    });
    return () => {
      alive = false;
      clearTimeout(timer);
      un1.then((f) => f());
      un2.then((f) => f());
    };
  }, [selectedId]);

  if (!snap) return null;
  const running = !!snap.runningJobId;
  const selectedSummary = snap.jobs.find((j) => j.id === selectedId);

  return (
    <div className="fade-in">
      <div className="page-head">
        <div>
          <h1 className="page-title">Tasks</h1>
          <p className="page-sub">
            Long jobs such as refactors or test fixes. Relay resumes them on the
            next account when a limit hits.
          </p>
        </div>
        <div className="flex gap-2">
          {snap.jobs.length > 0 && (
            <button
              className="btn btn-ghost"
              onClick={() => clearJobs()}
              disabled={running}
            >
              <Trash2 size={13} /> Clear finished
            </button>
          )}
          <button
            className="btn btn-primary"
            onClick={() => {
              setSelectedId(null);
              setComposing(true);
            }}
          >
            <Plus size={14} /> New task
          </button>
        </div>
      </div>

      <div className="grid grid-cols-[286px_minmax(0,1fr)] gap-3.5 h-[calc(100vh-178px)] min-h-[470px]">
        <div className="card flex flex-col overflow-hidden">
          <div className="px-3.5 py-2.5 border-b border-[var(--color-line)] flex items-center justify-between">
            <div className="text-[11.5px] font-medium">All tasks</div>
            <span className="text-[10px] text-[var(--color-faint)] num">
              {snap.jobs.length}
            </span>
          </div>
          <div className="flex-1 overflow-y-auto scroll">
            {snap.jobs.length === 0 ? (
              <div className="p-4 text-[11.2px] text-[var(--color-faint)] text-center">
                No tasks yet. Start one on the right.
              </div>
            ) : (
              snap.jobs.map((j) => (
                <JobRow
                  key={j.id}
                  job={j}
                  selected={j.id === selectedId}
                  onClick={() => {
                    setSelectedId(j.id);
                    setComposing(false);
                  }}
                />
              ))
            )}
          </div>
          <div className="px-3.5 py-2.5 border-t border-[var(--color-line)] bg-[#0a0c10] text-[10.2px] text-[var(--color-faint)]">
            {running ? (
              <span className="flex items-center gap-1.5 text-[var(--color-mint)]">
                <span className="dot pulse bg-[var(--color-mint)]" /> One task is
                running
              </span>
            ) : (
              "One task at a time."
            )}
          </div>
        </div>

        {composing || !selectedSummary ? (
          <Composer
            disabled={!running && false}
            running={running}
            onStarted={() => {
              pendingNew.current = true;
              setComposing(false);
            }}
          />
        ) : job && job.id === selectedId ? (
          <JobDetail
            job={job}
            onNew={() => {
              setSelectedId(null);
              setComposing(true);
            }}
            onCancel={() => cancelTask()}
          />
        ) : (
          <div className="card h-full grid place-items-center">
            <Spinner size={18} />
          </div>
        )}
      </div>
    </div>
  );
}

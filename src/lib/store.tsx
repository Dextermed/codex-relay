import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useRef,
  useState,
  type ReactNode,
} from "react";
import { listen } from "@tauri-apps/api/event";
import { api } from "../api";
import type { JobSummary, Snapshot, Settings, TaskInput, LoginUi } from "../types";

export type ToastKind = "success" | "error" | "info";

export type Toast = {
  id: number;
  kind: ToastKind;
  title: string;
  detail?: string;
};

type RelayContextValue = {
  snap: Snapshot | null;
  loading: boolean;
  bootError: string | null;
  toasts: Toast[];
  toast: (kind: ToastKind, title: string, detail?: string) => void;
  dismissToast: (id: number) => void;
  addOpen: boolean;
  openAdd: () => void;
  closeAdd: () => void;
  login: LoginUi | null;
  refresh: () => Promise<void>;
  importCurrent: () => Promise<void>;
  addAccount: () => Promise<void>;
  cancelLogin: () => Promise<void>;
  switchTo: (id: string) => Promise<void>;
  removeAccount: (id: string) => Promise<void>;
  renameAccount: (id: string, label: string) => Promise<void>;
  reorder: (ids: string[]) => Promise<void>;
  saveSettings: (s: Settings) => Promise<void>;
  applyModel: (
    accountId: string | null,
    model: string,
    effort: string,
    applyToCodex: boolean,
  ) => Promise<void>;
  setPaused: (p: boolean) => Promise<void>;
  switchPreferred: () => Promise<void>;
  dismissPending: () => Promise<void>;
  openCodex: () => Promise<void>;
  openExternal: (url: string) => Promise<void>;
  openDataDir: () => Promise<void>;
  startTask: (input: TaskInput) => Promise<void>;
  cancelTask: () => Promise<void>;
  clearJobs: () => Promise<void>;
  quit: () => Promise<void>;
  setJob: (s: JobSummary) => void;
};

const RelayContext = createContext<RelayContextValue | null>(null);

let toastId = 1;

export function RelayProvider({ children }: { children: ReactNode }) {
  const [snap, setSnap] = useState<Snapshot | null>(null);
  const [loading, setLoading] = useState(true);
  const [bootError, setBootError] = useState<string | null>(null);
  const [toasts, setToasts] = useState<Toast[]>([]);
  const [addOpen, setAddOpen] = useState(false);
  const [login, setLogin] = useState<LoginUi | null>(null);
  const timers = useRef<Record<number, ReturnType<typeof setTimeout>>>({});

  const dismissToast = useCallback((id: number) => {
    setToasts((t) => t.filter((x) => x.id !== id));
    const timer = timers.current[id];
    if (timer) clearTimeout(timer);
    delete timers.current[id];
  }, []);

  const toast = useCallback(
    (kind: ToastKind, title: string, detail?: string) => {
      const id = toastId++;
      setToasts((t) => [...t.slice(-3), { id, kind, title, detail }]);
      timers.current[id] = setTimeout(() => {
        setToasts((t) => t.filter((x) => x.id !== id));
        delete timers.current[id];
      }, kind === "error" ? 8000 : 5000);
    },
    [],
  );

  useEffect(() => {
    let alive = true;
    api
      .snapshot()
      .then((s) => {
        if (alive) setSnap(s);
      })
      .catch((e) => {
        if (alive) setBootError(String(e));
      })
      .finally(() => {
        if (alive) setLoading(false);
      });
    const unlisten = listen<Snapshot>("state://changed", (event) => {
      setSnap(event.payload);
    });
    const unLogin = listen<LoginUi>("login://status", (event) => {
      setLogin(event.payload.active ? event.payload : null);
      if (!event.payload.active && event.payload.message) {
        // Keep the final message briefly in the modal; it clears on close.
      }
    });
    const unJob = listen<JobSummary>("job://summary", (event) => {
      setSnap((prev) => {
        if (!prev) return prev;
        const jobs = prev.jobs.map((j) =>
          j.id === event.payload.id ? event.payload : j,
        );
        if (!jobs.some((j) => j.id === event.payload.id)) {
          jobs.unshift(event.payload);
        }
        return { ...prev, jobs };
      });
    });
    return () => {
      alive = false;
      unlisten.then((f) => f());
      unLogin.then((f) => f());
      unJob.then((f) => f());
    };
  }, []);

  const run = useCallback(
    async <T,>(
      fn: () => Promise<T>,
      ok?: string,
      apply?: (value: T) => void,
    ): Promise<T | undefined> => {
      try {
        const value = await fn();
        if (apply) apply(value);
        if (ok) toast("success", ok);
        return value;
      } catch (e) {
        toast("error", String(e));
        return undefined;
      }
    },
    [toast],
  );

  const refresh = useCallback(async () => {
    await run(api.refresh, undefined, (s: Snapshot) => setSnap(s));
  }, [run]);

  const importCurrent = useCallback(async () => {
    await run(
      api.importCurrent,
      "Current Codex account imported.",
      (s: Snapshot) => setSnap(s),
    );
  }, [run]);

  const openAdd = useCallback(() => {
    setLogin(null);
    setAddOpen(true);
  }, []);

  const closeAdd = useCallback(() => {
    setAddOpen(false);
    setLogin(null);
  }, []);

  const addAccount = useCallback(async () => {
    const s = await api.addAccount();
    setSnap(s);
    setLogin(null);
    toast("success", "Account added.");
  }, [toast]);

  const cancelLogin = useCallback(async () => {
    await api.cancelLogin().catch(() => undefined);
    setLogin(null);
    setAddOpen(false);
  }, []);

  const switchTo = useCallback(
    async (id: string) => {
      const name =
        snap?.accounts.find((a) => a.id === id)?.email ??
        snap?.accounts.find((a) => a.id === id)?.label;
      await run(
        () => api.switchAccount(id),
        name ? `Codex now uses ${name}.` : "Account switched.",
        (s: Snapshot) => setSnap(s),
      );
    },
    [run, snap],
  );

  const removeAccount = useCallback(
    async (id: string) => {
      await run(
        () => api.removeAccount(id),
        "Account removed.",
        (s: Snapshot) => setSnap(s),
      );
    },
    [run],
  );

  const renameAccount = useCallback(
    async (id: string, label: string) => {
      await run(
        () => api.renameAccount(id, label),
        undefined,
        (s: Snapshot) => setSnap(s),
      );
    },
    [run],
  );

  const reorder = useCallback(
    async (ids: string[]) => {
      setSnap((prev) => {
        if (!prev) return prev;
        const lookup = new Map(prev.accounts.map((a) => [a.id, a]));
        const next = ids
          .map((id) => lookup.get(id))
          .filter((a): a is NonNullable<typeof a> => !!a);
        for (const a of prev.accounts) {
          if (!next.some((x) => x.id === a.id)) next.push(a);
        }
        return { ...prev, accounts: next };
      });
      await run(() => api.reorder(ids), undefined, (s: Snapshot) => setSnap(s));
    },
    [run],
  );

  const saveSettings = useCallback(
    async (s: Settings) => {
      setSnap((prev) => (prev ? { ...prev, settings: s } : prev));
      await run(() => api.saveSettings(s), undefined, (v: Snapshot) =>
        setSnap(v),
      );
    },
    [run],
  );

  const applyModel = useCallback(
    async (
      accountId: string | null,
      model: string,
      effort: string,
      applyToCodex: boolean,
    ) => {
      await run(
        () => api.applyModel(accountId, model, effort, applyToCodex),
        "Model saved.",
        (s: Snapshot) => setSnap(s),
      );
    },
    [run],
  );

  const setPaused = useCallback(
    async (p: boolean) => {
      await run(() => api.setPaused(p), undefined, (s: Snapshot) => setSnap(s));
    },
    [run],
  );

  const switchPreferred = useCallback(async () => {
    await run(
      api.switchPreferred,
      "Back on your preferred account.",
      (s: Snapshot) => setSnap(s),
    );
  }, [run]);

  const dismissPending = useCallback(async () => {
    await run(api.dismissPending, undefined, (s: Snapshot) => setSnap(s));
  }, [run]);

  const openCodex = useCallback(async () => {
    await run(api.openCodex);
  }, [run]);

  const openExternal = useCallback(async (url: string) => {
    await api.openExternal(url).catch((e) => toast("error", String(e)));
  }, [toast]);

  const openDataDir = useCallback(async () => {
    await api.openDataDir().catch((e) => toast("error", String(e)));
  }, [toast]);

  const startTask = useCallback(
    async (input: TaskInput) => {
      const s = await api.startTask(input);
      setSnap(s);
      toast("success", "Task started.");
    },
    [toast],
  );

  const cancelTask = useCallback(async () => {
    await api.cancelTask().catch((e) => toast("error", String(e)));
  }, [toast]);

  const clearJobs = useCallback(async () => {
    await run(api.clearJobs, undefined, (s: Snapshot) => setSnap(s));
  }, [run]);

  const quit = useCallback(async () => {
    await api.quit().catch(() => undefined);
  }, []);

  const setJob = useCallback((summary: JobSummary) => {
    setSnap((prev) => {
      if (!prev) return prev;
      return {
        ...prev,
        jobs: prev.jobs.map((j) => (j.id === summary.id ? summary : j)),
      };
    });
  }, []);

  const value = useMemo<RelayContextValue>(
    () => ({
      snap,
      loading,
      bootError,
      toasts,
      toast,
      dismissToast,
      addOpen,
      openAdd,
      closeAdd,
      login,
      refresh,
      importCurrent,
      addAccount,
      cancelLogin,
      switchTo,
      removeAccount,
      renameAccount,
      reorder,
      saveSettings,
      applyModel,
      setPaused,
      switchPreferred,
      dismissPending,
      openCodex,
      openExternal,
      openDataDir,
      startTask,
      cancelTask,
      clearJobs,
      quit,
      setJob,
    }),
    [
      snap,
      loading,
      bootError,
      toasts,
      toast,
      dismissToast,
      addOpen,
      openAdd,
      closeAdd,
      login,
      refresh,
      importCurrent,
      addAccount,
      cancelLogin,
      switchTo,
      removeAccount,
      renameAccount,
      reorder,
      saveSettings,
      applyModel,
      setPaused,
      switchPreferred,
      dismissPending,
      openCodex,
      openExternal,
      openDataDir,
      startTask,
      cancelTask,
      clearJobs,
      quit,
      setJob,
    ],
  );

  return <RelayContext.Provider value={value}>{children}</RelayContext.Provider>;
}

export function useRelay(): RelayContextValue {
  const ctx = useContext(RelayContext);
  if (!ctx) throw new Error("useRelay must be used inside RelayProvider");
  return ctx;
}

export function useNow(step = 1000): number {
  const [now, setNow] = useState(() => Math.floor(Date.now() / 1000));
  useEffect(() => {
    const t = setInterval(() => setNow(Math.floor(Date.now() / 1000)), step);
    return () => clearInterval(t);
  }, [step]);
  return now;
}

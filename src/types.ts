export type WindowUsage = {
  usedPercent: number;
  windowSeconds: number;
  resetAt: number;
};

export type Usage = {
  plan: string;
  email?: string | null;
  primary: WindowUsage | null;
  secondary: WindowUsage | null;
  limitReached: boolean;
  allowed: boolean;
  creditsBalance: number | null;
  resetCredits: number;
  checkedAt: number;
  error: string | null;
};

export type Account = {
  id: string;
  label: string;
  email: string | null;
  plan: string | null;
  addedAt: number;
  lastUsedAt: number | null;
  usage: Usage | null;
  needsLogin: boolean;
  authError: string | null;
  isActive: boolean;
  isPreferred: boolean;
  position: number;
};

export type Settings = {
  autoSwitch: boolean;
  returnToPreferred: boolean;
  pollSeconds: number;
  autoRestartCodex: boolean;
  notifications: boolean;
  codexPath: string | null;
  model: string | null;
  modelEffort: string | null;
};

export type ModelEffort = {
  id: string;
  description: string;
};

export type ModelInfo = {
  id: string;
  name: string;
  description: string;
  defaultEffort: string;
  efforts: ModelEffort[];
};

export type ModelCatalog = {
  accountId: string;
  email: string | null;
  plan: string | null;
  models: ModelInfo[];
  fetchedAt: number;
};

export type Activity = {
  id: string;
  ts: number;
  kind: "switch" | "limit" | "login" | "error" | "info" | string;
  title: string;
  detail: string;
};

export type JobEvent = {
  ts: number;
  kind: "info" | "agent" | "command" | "file" | "error" | "switch" | "success" | "thinking" | string;
  title: string;
  detail: string;
};

export type JobStatus = "queued" | "running" | "waiting" | "done" | "failed" | "cancelled";

export type JobSummary = {
  id: string;
  title: string;
  folder: string;
  model: string | null;
  status: JobStatus;
  accountId: string | null;
  accountEmail: string | null;
  switches: number;
  createdAt: number;
  updatedAt: number;
  lastMessage: string | null;
  error: string | null;
};

export type Job = JobSummary & {
  prompt: string;
  sandbox: "read_only" | "workspace_write" | "full";
  effort: string | null;
  threadId: string | null;
  events: JobEvent[];
};

export type LoginUi = {
  active: boolean;
  url: string | null;
  message: string;
  startedAt: number;
};

export type PendingSwitch = {
  accountId: string;
  email: string | null;
  reason: string;
};

export type Snapshot = {
  accounts: Account[];
  activeId: string | null;
  preferredId: string | null;
  nextId: string | null;
  codexRunning: boolean;
  codexEmail: string | null;
  unmanagedLogin: boolean;
  paused: boolean;
  pendingReturn: boolean;
  pendingSwitch: PendingSwitch | null;
  allBlocked: boolean;
  settings: Settings;
  activities: Activity[];
  jobs: JobSummary[];
  login: LoginUi | null;
  version: string;
  codexCli: string | null;
  dataDir: string;
  lastCheckAt: number;
  runningJobId: string | null;
};

export type TaskInput = {
  folder: string;
  prompt: string;
  sandbox: "read_only" | "workspace_write" | "full";
  model?: string | null;
  effort?: string | null;
};

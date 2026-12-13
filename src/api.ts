import { invoke } from "@tauri-apps/api/core";
import type { Snapshot, Settings, TaskInput, Job, ModelCatalog } from "./types";

export const api = {
  snapshot: () => invoke<Snapshot>("get_snapshot"),
  refresh: () => invoke<Snapshot>("refresh_now"),
  importCurrent: () => invoke<Snapshot>("import_current_account"),
  addAccount: () => invoke<Snapshot>("add_account"),
  cancelLogin: () => invoke<void>("cancel_login"),
  switchAccount: (id: string) => invoke<Snapshot>("switch_account", { id }),
  removeAccount: (id: string) => invoke<Snapshot>("remove_account", { id }),
  renameAccount: (id: string, label: string) => invoke<Snapshot>("rename_account", { id, label }),
  reorder: (ids: string[]) => invoke<Snapshot>("reorder_accounts", { ids }),
  saveSettings: (settings: Settings) => invoke<Snapshot>("save_settings", { settings }),
  listModels: (accountId: string | null, refresh = false) =>
    invoke<ModelCatalog>("list_models", { accountId, refresh }),
  applyModel: (accountId: string | null, model: string, effort: string, applyToCodex: boolean) =>
    invoke<Snapshot>("apply_model", { accountId, model, effort, applyToCodex }),
  setPaused: (paused: boolean) => invoke<Snapshot>("set_paused", { paused }),
  switchPreferred: () => invoke<Snapshot>("switch_to_preferred"),
  dismissPending: () => invoke<Snapshot>("dismiss_pending"),
  openCodex: () => invoke<void>("open_codex"),
  openExternal: (url: string) => invoke<void>("open_external", { url }),
  openDataDir: () => invoke<void>("open_data_dir"),
  startTask: (input: TaskInput) => invoke<Snapshot>("start_task", { input }),
  cancelTask: () => invoke<void>("cancel_task"),
  getJob: (jobId: string) => invoke<Job>("get_job", { jobId }),
  clearJobs: () => invoke<Snapshot>("clear_jobs"),
  quit: () => invoke<void>("quit_app"),
};

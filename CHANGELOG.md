# Changelog

## 0.2.0 — 2026-12-13

### Added

- Model picker in Settings. Relay reads the model list for each ChatGPT
  account and shows only the models that account can use.
- Reasoning effort choice for each model.
- **Use in Codex** writes the model and effort to `~/.codex/config.toml` after
  a backup of the file.
- New tasks can pick a model and effort. Relay checks the account that runs the
  task and falls back to that account's default if the model is missing.
- The task header shows the model that runs the task.
- A test for the model catalog parser.

## 0.1.0 — 2026-12-13

First public preview for Windows.

### Added

- Account vault with DPAPI-encrypted logins.
- Import of the current Codex account (read-only).
- Browser sign-in for more accounts (Google or email).
- Live usage dashboard with session, weekly and monthly windows, credits and
  reset times.
- One-click account switch with a graceful Codex restart and login backup.
- Auto-switch on a limit, preferred account return, cooldown and history.
- Tray menu with quick switch, pause, open and quit.
- Windows notifications for limits and all-blocked states.
- Long-task runner with live output and resume on the next account.
- NSIS installer for the current user and a portable exe.
- Unit tests for usage parsing, account choice, limits and DPAPI.

### Known limits

- Windows only.
- The app is not code signed.
- A switch restarts the Codex app.
- The read-only task preset can block shell commands on Windows.

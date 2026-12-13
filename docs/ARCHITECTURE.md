# Architecture

Codex Relay is a Tauri 2 app. The UI is React and TypeScript. The core is Rust.
The app runs as a normal Windows desktop program and keeps all data on the PC.

```
React UI (src/)
    │  invoke commands / listen to events
    ▼
Tauri shell (src-tauri/src/lib.rs)
    ├── relay.rs   vault, login, usage, switch, auto-switch, tray
    ├── runner.rs  long tasks and resume
    ├── model.rs   data types, usage parsing, account choice
    └── crypto.rs  Windows DPAPI
```

## Modules

### `model.rs`

- `AuthFile` parses `auth.json` and keeps unknown fields. This keeps the file
  compatible with Codex after a round trip.
- `Usage` and `UsageWindow` model the usage answer.
- `parse_usage` reads both `reset_at` and `reset_after_seconds`.
- `pick_best` and `pick_job_account` choose accounts.
- Unit tests cover parsing, limits, account choice and the task picker.

### `crypto.rs`

Calls `CryptProtectData` and `CryptUnprotectData` from Windows DPAPI. The
ciphertext is tied to the current Windows user. The app stores base64 blobs in
`relay.json`.

### `relay.rs`

- **Vault:** `%APPDATA%\CodexRelay\relay.json` with accounts, settings,
  activities and jobs.
- **Login:** starts `codex login` with a temporary `CODEX_HOME`, reads the
  browser URL from the output, then waits for `auth.json`.
- **Usage:** `GET https://chatgpt.com/backend-api/wham/usage` with the access
  token and account id.
- **Refresh:** `POST https://auth.openai.com/oauth/token` with the refresh
  token.
- **Switch:** sync, close, back up, atomic write, relaunch.
- **Auto-switch:** evaluates after each poll.
- **Tray and events:** updates the tray menu and sends `state://changed` to the
  UI.

### `runner.rs`

- Creates `%APPDATA%\CodexRelay\jobs\<id>\home`.
- Writes a small `config.toml` with the user's model settings.
- Decrypts the chosen account into the job home.
- Runs `codex exec --json` with the chosen sandbox.
- Parses JSONL events into a job feed.
- On a usage limit, marks the account, picks another, updates the job home,
  and runs `codex exec resume <thread-id>`.
- Removes the plaintext job auth when the run ends.

## Data model

`relay.json` holds:

- `accounts`: id, label, email, plan, encrypted auth, last usage, flags.
- `activeId`: the account that Codex uses.
- `settings`: poll interval, auto-switch, return to preferred, notifications,
  startup, Codex path.
- `activities`: switch, limit, login and error history.
- `jobs`: prompt, folder, sandbox, status, thread id, account and events.

The file is written through a temporary file and a rename, so a crash does not
leave a half-written vault.

## Auth refresh rules

The active account is special. Codex may refresh its token while it runs. To
avoid two processes using the same refresh token:

- On each poll, Relay reads `~/.codex/auth.json` first and uses that token.
- Relay does not refresh the active token while the Codex app is running.
- It refreshes the active token only when Codex is closed, then writes the new
  login back to Codex.
- Idle accounts are refreshed in the vault only.
- Import is read-only. If the token is expired, the next poll handles it.

## Switch sequence

```
user click / auto-switch
    │
    ├─ 1. read ~/.codex/auth.json and save it to the vault
    ├─ 2. close Codex: WM_CLOSE, wait, then taskkill if needed
    ├─ 3. copy the old auth to backups/auth-<time>.json
    ├─ 4. write the target auth to a temp file, rename over auth.json
    │      (retry if Windows holds the file)
    └─ 5. start Codex with the AppsFolder AUMID, or `codex app`
```

If step 2 fails, Relay stops and writes nothing. If step 4 fails, the old file
is still in place and the backup exists.

## Auto-switch rules

A poll runs every 30 seconds. It runs every 15 seconds when the active account
is at 80% or more, or when a switch is pending.

- `paused` or `auto_switch = false` stops all automatic moves.
- A limit means `used_percent >= 99.5`, `limit_reached` with a live window, or a
  recent limit mark.
- A 20-second cooldown stops switch loops.
- "Later" snoozes automatic moves for 15 minutes.
- If Codex is open and `auto_restart_codex` is false, Relay shows a pending
  switch banner instead of closing Codex.
- When the preferred account is free again, Relay returns to it. If Codex is
  open, it shows a banner.

## Long-task flow

```
start_task
  ├─ choose an account (not the app account when possible)
  ├─ create a private Codex home
  ├─ copy model settings
  ├─ decrypt the account into <home>/auth.json
  ├─ spawn `codex exec --json ...`
  ├─ parse events -> job feed -> UI
  └─ on limit:
       ├─ sync the job auth back to the vault
       ├─ mark the account
       ├─ pick the next usable account
       ├─ write the new auth into the job home
       ├─ run `codex exec resume <thread> "Continue..."`
       └─ repeat
```

The runner supports one job at a time. A job keeps its thread id, so a resume
continues the same conversation.

## UI

- `src/lib/store.tsx` loads the snapshot and listens to events.
- `src/pages/Dashboard.tsx` — active account, usage ring, next account, history.
- `src/pages/Accounts.tsx` — table, drag to reorder, rename, remove, sign in.
- `src/pages/Tasks.tsx` — composer and live job console.
- `src/pages/Activity.tsx` — switch and limit history.
- `src/pages/Settings.tsx` — polling, auto-switch, notifications, Codex path,
  data folder, quit.
- `src/components/` — title bar, sidebar, modal and UI primitives.

## Constraints

- The Codex app reads the login only at start, so a switch restarts it.
- Codex keeps two saved accounts. Relay keeps its own vault for more.
- The usage API is private to the ChatGPT web app and can change.
- The app is Windows-only because it uses DPAPI, the AppsFolder launcher and
  the Windows Codex package.

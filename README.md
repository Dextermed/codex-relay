<p align="center">
  <img src="src-tauri/icons/128x128.png" width="88" alt="Codex Relay icon" />
</p>

<h1 align="center">Codex Relay</h1>

<p align="center">Use several ChatGPT accounts with the Codex app.</p>

Codex Relay is a Windows app for people who use more than one ChatGPT account
with Codex. It keeps the accounts in one place, shows live usage, and moves the
Codex app to another account when a limit hits. Long tasks can continue after
the switch.

> **Early preview (v0.2.0).** Test it with accounts you own. The installer is
> not signed, and every switch restarts the Codex app. Keep a backup of your
> Codex login before you change accounts.

## Features

- **Account vault:** import the login that Codex uses now, then add more
  accounts with Google or email. Five or more accounts are supported.
- **Live usage:** plan, session and weekly usage, credits, reset countdown and
  a status dot. Relay checks every 30 seconds (15 seconds near a limit).
- **One-click switch:** Relay closes Codex, replaces the login, and starts
  Codex again on the new account. `Ctrl+1..9` switches to a row.
- **Auto-switch:** on a limit, Relay picks the usable account with the most
  room. The first account is preferred.
- **Return to preferred:** when the first account resets, Relay returns to it.
  If Codex is open, Relay shows a banner instead of restarting under your hands.
- **Model picker:** each account has its own model list. Pick a model and
  reasoning effort in Settings. **Use in Codex** writes them to
  `~/.codex/config.toml` after a backup. New tasks can pick their own model.
- **Long tasks:** run `codex exec` in a folder. When a limit hits, Relay
  switches the account and resumes the same thread.
- **Local only:** tokens are sealed with Windows DPAPI. No server and no
  telemetry.
- **Tray menu:** quick switch, pause, open and quit.

## Requirements

- Windows 10 or 11 (x64).
- The **Codex Windows app** installed and signed in with an account you own.
- Internet access.
- WebView2. Windows 10/11 usually has it. The installer downloads it if it is
  missing.

## Install

1. Download **`Codex-Relay_0.2.0_x64-setup.exe`** from the
   [Releases](../../releases) page, or from the [`release/`](release/) folder
   in this repository.
2. Run the file. It installs for your Windows user and does not need admin
   rights.
3. Start **Codex Relay** from the Start menu.

Windows may show **"Windows protected your PC"** because the file is not code
signed. Click **More info** → **Run anyway**.

A portable file is also in [`release/`](release/):
`Codex-Relay_0.2.0_x64-portable.exe`. It runs without installing.

## First run

1. Relay shows the account that the Codex app uses now. Click **Import current
   account**. Relay reads the login and keeps a backup. It does not change the
   login.
2. Click **Add account** to sign in to another account. Google and email both
   work. Finish the sign-in in the browser, then return to Relay.
3. The first account in the list is the **preferred** account. Drag rows to
   change the order.

Relay keeps its own vault because Codex saves only two accounts. A third login
is rejected by Codex.

## How a switch works

The Codex app reads its login only when it starts. A switch therefore:

1. saves the current login to the vault,
2. closes the Codex app,
3. writes the chosen login to `~/.codex/auth.json` (with a backup in
   `%APPDATA%\CodexRelay\backups`),
4. starts Codex again on the new account.

Replies in progress stop. This is expected: they already stopped at the limit.
If Codex cannot close, Relay does not change the login and shows an error.

## Auto-switch and preferred return

- When the active account reaches a limit, Relay marks it and picks the usable
  account with the most room.
- When the preferred (first) account is free again, Relay returns to it.
- If Codex is open at that moment, Relay shows a **"Preferred account is free"**
  banner. You choose when to restart.
- Pause auto-switch at any time in **Settings** or the tray.
- Windows notifications are optional.

## Long tasks

Open **Tasks**, pick a folder, write a prompt, and choose an access level:

- **Read only** — no writes.
- **Workspace** — writes inside the folder.
- **Full access** — no sandbox.

Relay runs Codex in a private Codex home and shows the live output. When an
account hits its limit, Relay switches to another account and resumes the same
thread with `codex exec resume`. One task runs at a time.

Pick a **model** and **reasoning effort** for a task, or leave **Auto** to use
the saved model. Relay asks the account that runs the task for its model list
and uses that account's default if the model is not available.

## Models

Open **Settings → Model**. Choose an account, then a model. Relay reads the
list from that account, so it shows only the models the account can use. The
reasoning effort follows the model.

- **Use in Codex** (active account) sets `model` and
  `model_reasoning_effort` in `~/.codex/config.toml`. Relay copies the old file
  to `%APPDATA%\CodexRelay\backups` first. Restart Codex after a change.
- For an account that is not active, Relay saves the model for tasks and for
  when you switch to that account.
- A task remembers the model it was started with. If a later account lacks it,
  Relay logs this and uses that account's first model.

Use **Workspace** for tasks that need shell commands. The read-only preset can
block shell access on Windows, so the agent may not be able to read files.

The task uses a different account than the Codex app when one is free.

## Privacy and security

- Tokens are encrypted with **Windows DPAPI**, tied to your Windows user.
- Relay has no server, no analytics and no telemetry.
- Network requests go only to `chatgpt.com` and `auth.openai.com`.
- Relay writes `~/.codex/config.toml` only when you click **Use in Codex**.
- Data folder: `%APPDATA%\CodexRelay`
  - `relay.json` — accounts (encrypted tokens), settings, history.
  - `backups/` — a copy of each login before Relay replaces it.
  - `jobs/` — task history and private Codex homes.
- Remove an account in the app. Delete the folder to remove all Relay data.
- Use only accounts you own.

Read [docs/SECURITY.md](docs/SECURITY.md) for the full security notes.

## Build from source

Read [docs/BUILDING.md](docs/BUILDING.md). Short version:

```powershell
npm install
npm run tauri build
```

Outputs:

- `src-tauri/target/release/codex-relay.exe` — portable app.
- `src-tauri/target/release/bundle/nsis/Codex Relay_0.2.0_x64-setup.exe` —
  installer.

## Project layout

```
src/                    React UI (dashboard, accounts, tasks, activity, settings)
src-tauri/src/model.rs  Data types, usage parsing, account choice
src-tauri/src/crypto.rs Windows DPAPI encryption
src-tauri/src/relay.rs  Vault, login, usage, switch, auto-switch, tray
src-tauri/src/runner.rs Task runner and resume loop
src-tauri/icons/        App and installer icons
docs/                   Architecture, build, security and FAQ
release/                Prebuilt installer and portable exe
```

## Documentation

- [Building from source](docs/BUILDING.md)
- [Architecture](docs/ARCHITECTURE.md)
- [Security and privacy](docs/SECURITY.md)
- [FAQ](docs/FAQ.md)
- [Changelog](CHANGELOG.md)
- [Contributing](CONTRIBUTING.md)

## Known limits

- Windows only.
- The Codex app must be installed.
- The installer and app are not code signed.
- A switch restarts Codex.
- Codex saves only two accounts. Relay keeps its own vault.
- The model list comes from the ChatGPT backend. It can change between
  versions of Codex. Relay asks the installed Codex for its version.
- This project is not affiliated with OpenAI. Codex and ChatGPT are trademarks
  of OpenAI.

## License

[MIT](LICENSE)

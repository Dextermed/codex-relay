# Security and privacy

## What Relay stores

Data folder: `%APPDATA%\CodexRelay`

| File | Content | Protection |
| --- | --- | --- |
| `relay.json` | accounts, encrypted tokens, settings, history, jobs | Windows DPAPI for tokens |
| `backups/auth-*.json` | a copy of `auth.json` before a switch | Windows user profile permissions only |
| `jobs/<id>/home/auth.json` | a login for the running task | removed at the end; cleaned at startup |
| `logins/<id>/auth.json` | a login during browser sign-in | removed after sign-in; cleaned at startup |

The tokens in `relay.json` are encrypted with **Windows DPAPI**
(`CryptProtectData`). Only the same Windows user on the same PC can decrypt
them.

**Backups are not encrypted.** They are plain copies of the Codex login, kept
so you can recover from a failed switch. They are protected by your Windows
account, like any file in your profile. Delete old files in `backups/` if you do
not need them.

The running task needs a plain `auth.json` in its private Codex home. Relay
removes it when the task ends. If Relay crashes, the file can stay until the
next start, when Relay removes it.

## Network

Relay connects only to:

- `https://chatgpt.com/backend-api/wham/usage` — usage data.
- `https://auth.openai.com/oauth/token` — token refresh.
- The Codex sign-in page that `codex login` opens in your browser.

There is no Relay server, no analytics, no telemetry and no account sharing.
Relay sends the access token and ChatGPT account id to the usage endpoint. It
sends the refresh token to the token endpoint. It does not send them anywhere
else.

## Token handling

- Import reads `~/.codex/auth.json` and copies it into the encrypted vault. It
  does not change the file.
- The active account's token is read from `~/.codex/auth.json` on each poll.
- Relay does not refresh the active token while Codex is running, to avoid two
  processes using the same refresh token.
- Idle accounts refresh in the vault. The new refresh token replaces the old
  one in the vault.
- A task uses its own copy of the login. Its refresh can rotate the token. When
  the attempt ends, Relay copies the new login back to the vault.
- A switch writes the selected login to `~/.codex/auth.json`. The old file is
  copied to `backups/` first.

## Threat model

Relay protects tokens from other Windows users and from offline disk access,
through DPAPI and the user profile. It does **not** protect against:

- malware that runs as your Windows user,
- a person who can sign in to your Windows account,
- a compromised browser during the Codex sign-in,
- a modified copy of Relay that you build or download from an untrusted source.

Use a trusted build, keep Windows updated, and use accounts you own.

## Permissions

- The installer is per-user. It does not need admin rights.
- Relay reads and writes only its data folder and `~/.codex`.
- It starts the Codex app and reads the process list to know if Codex is open.
- It uses the Windows notification system and the tray.

## Removing data

1. Remove each account in the app, or quit Relay and delete
   `%APPDATA%\CodexRelay`.
2. Uninstall Relay from Windows Settings.
3. If you want to remove the Codex login that Relay last wrote, sign in again in
   the Codex app, or restore a file from `backups/`.

Uninstalling Relay does not delete your data folder.

## Reporting a problem

Do not open a public issue for a security problem. Contact the repository owner
through a private channel and include the version, the steps and the impact.

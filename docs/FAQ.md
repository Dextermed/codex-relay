# FAQ

## Does Relay work without the Codex app?

No. Relay uses the Codex app for the browser sign-in and for the `codex exec`
task runner. Install the Codex Windows app first.

## Why does a switch restart Codex?

The Codex app reads `auth.json` only when it starts. There is no supported way
to change the login in a running app. Relay closes Codex, replaces the login,
and starts it again. Replies in progress stop.

## Can I use more than two accounts?

Yes. Codex itself saves only two accounts and rejects a third. Relay keeps its
own vault, so you can add five or more. Only the account in the vault is written
to Codex.

## Does Relay share my accounts?

No. There is no server and no sharing feature. Use only accounts you own.

## Is my data uploaded?

No. Relay talks to `chatgpt.com` and `auth.openai.com` for usage and token
refresh. Nothing else leaves the PC.

## Why does the sign-in need Google or email?

The official Codex sign-in supports both. Relay opens the same page. Finish the
sign-in in the browser, then return to Relay. The account appears after Codex
writes `auth.json`.

## Why do I see "Sign in again"?

The saved refresh token is no longer valid. This can happen after a password
change, a revoked session, or a long time offline. Click **Sign in** on the
account and complete the browser sign-in.

## The task says shell access is blocked

The **Read only** preset can block shell commands on Windows. Choose
**Workspace** for tasks that need to read files or run commands. Workspace can
write inside the chosen folder.

## Can I close the window?

Yes. The close button hides Relay to the tray. Use **Quit** in the tray or in
**Settings** to stop it. Auto-switch stops when Relay is not running.

## Does it work on macOS or Linux?

No. Relay uses Windows DPAPI, the Windows Codex package and the Windows Apps
folder launcher. A port would need a different token store and app launcher.

## Windows says "Windows protected your PC"

The installer is not code signed. Click **More info** → **Run anyway**. Build
the app yourself from source if you prefer.

## Does my antivirus flag the app?

Some tools flag small unsigned apps that read a login file and start another
app. The source is in this repository. Build it yourself and compare. Do not
download a build from an unknown site.

## How do I remove all data?

Quit Relay and delete `%APPDATA%\CodexRelay`. Then uninstall the app from
Windows Settings. Uninstalling does not remove your data folder.

## Can two Windows users share one vault?

No. Each Windows user has a separate `%APPDATA%` folder, and DPAPI ties the
tokens to that user. This is intentional.

## Why is the first account special?

The first account is the **preferred** account. Relay uses it first and returns
to it when its limit resets. Drag rows in **Accounts** to change the order.

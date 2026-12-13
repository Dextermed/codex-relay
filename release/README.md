# Prebuilt Windows files

These files are the v0.1.0 preview build for Windows 10/11 (x64).

| File | Use |
| --- | --- |
| `Codex-Relay_0.1.0_x64-setup.exe` | Installer. Installs for the current Windows user. No admin rights. |
| `Codex-Relay_0.1.0_x64-portable.exe` | Portable app. Run it from any folder. |

The installer adds a Start menu shortcut and an uninstall entry. It does not
remove your data when you uninstall.

## Download and run

1. Download the setup file.
2. Run it. Windows may show a SmartScreen warning because the file is not code
   signed. Click **More info** → **Run anyway**.
3. Start **Codex Relay** from the Start menu.

Requirements: Windows 10/11 x64, WebView2 (usually present), and the Codex
Windows app installed.

The portable file needs WebView2. Windows 10/11 usually has it. If the app does
not start, install WebView2 or use the installer.

## Verify a download

Compare the SHA-256 hash with the value in `SHA256SUMS.txt`:

```powershell
Get-FileHash .\Codex-Relay_0.1.0_x64-setup.exe -Algorithm SHA256
```

These binaries match the `v0.1.0` source in this repository. Build from source
with `npm run tauri build` if you want to verify the code yourself.

## Data

Relay stores data in `%APPDATA%\CodexRelay`. Uninstalling the app does not
remove this folder. Delete it to remove all accounts and history.

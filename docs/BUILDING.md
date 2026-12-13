# Building from source

## Requirements

- Windows 10 or 11 (x64).
- [Rust](https://rustup.rs/) stable (1.77 or newer).
- **Visual Studio Build Tools 2022** with the "Desktop development with C++"
  workload. Rust needs the MSVC linker.
- Node.js 20 or newer.
- WebView2. Windows 10/11 usually has it.
- The Codex Windows app, to test sign-in and switching.

## Install dependencies

```powershell
npm install
```

The first Rust build downloads and compiles the Tauri dependencies. It can take
several minutes.

## Run in development

```powershell
npm run tauri dev
```

This starts Vite and the desktop app. The app loads the UI from
`http://127.0.0.1:1420`.

## Type check and frontend build

```powershell
npm run build
```

This runs `tsc --noEmit` and builds the UI into `dist/`.

## Tests

```powershell
cd src-tauri
cargo test --lib
```

The tests cover usage parsing, limit detection, account choice, the task
account picker, and the DPAPI round trip. The DPAPI test runs only on Windows.

## Build the installer

```powershell
npm run tauri build
```

Outputs:

- `src-tauri/target/release/codex-relay.exe` — portable app.
- `src-tauri/target/release/bundle/nsis/Codex Relay_0.1.0_x64-setup.exe` —
  installer for the current Windows user.

The build runs `npm run build` first. It does not need admin rights.

## Silent install (for testing)

```powershell
"src-tauri\target\release\bundle\nsis\Codex Relay_0.1.0_x64-setup.exe" /S
```

The current-user install goes to `%LOCALAPPDATA%`. The uninstaller is in the
same folder as the installed app. Run it with `/S` to remove the app. User data
in `%APPDATA%\CodexRelay` is not removed.

## Local data

Relay stores data in `%APPDATA%\CodexRelay`:

- `relay.json` — vault, settings, history and jobs.
- `backups/` — copies of `auth.json` before a switch.
- `jobs/` — task history and private Codex homes.

To start fresh, quit Relay and delete this folder. This removes the encrypted
accounts too. Keep a copy if you need it.

## Common problems

### `link.exe not found`

Install Visual Studio Build Tools 2022 and select the C++ desktop workload.

### `cargo tauri` is not found

Use the npm script:

```powershell
npm run tauri build
```

### The app opens a blank window in a debug build

A debug build loads the Vite dev server. Run `npm run tauri dev`, or build the
release app with `npm run tauri build`.

### The installer build fails at NSIS

Make sure `src-tauri/tauri.conf.json` is valid JSON and the icon files exist in
`src-tauri/icons/`. Read the full error in the terminal.

### Codex is not found

Install the Codex Windows app, or set a custom Codex path in **Settings**. Relay
looks for `codex.exe` in the installed Codex package and for `codex.cmd` in
`%APPDATA%\npm`.

## Code signing

The build is not signed. Windows SmartScreen may warn users. To sign it, add a
code-signing certificate and the Tauri `bundle.windows.certificate*` settings.
Do not commit a certificate or its password.

## Releases

The GitHub workflow `.github/workflows/release.yml` builds the installer when
you push a tag such as `v0.1.0`. It creates a draft GitHub Release with the
installer attached.

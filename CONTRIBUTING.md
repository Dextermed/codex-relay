# Contributing

Thanks for your interest in Codex Relay.

## Before you start

- Open an issue for a bug or a feature idea.
- Keep changes small and focused.
- Use accounts you own for testing.

## Build and test

Read [docs/BUILDING.md](docs/BUILDING.md).

```powershell
npm install
npm run build
cd src-tauri
cargo test --lib
```

## Pull requests

- Explain what changed and why.
- Include the checks you ran.
- Do not commit tokens, `auth.json`, logs, `node_modules` or build output.
- Do not commit personal data from screenshots.
- Keep the Rust and TypeScript code formatted.

## Code style

- Rust: `cargo fmt`, then `cargo clippy` if available.
- TypeScript: the existing style; `npm run build` runs the type check.
- Use clear names and short comments for non-obvious behavior.

## Security

Do not open a public issue for a security problem. Read
[docs/SECURITY.md](docs/SECURITY.md).

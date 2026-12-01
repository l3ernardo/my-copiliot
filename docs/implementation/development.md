# Local Development

This repository is a minimal, non-functional Tauri 2 + React/TypeScript shell. It does not capture audio, call AI providers, persist sessions, or retrieve knowledge.

## Windows prerequisites

- Windows 10/11 x64.
- Node.js `22.13.0` and npm `10` or newer; `.nvmrc` pins the Node version.
- Rust `1.100.1` with `rustfmt`, `clippy`, and target `x86_64-pc-windows-msvc`; `src-tauri/rust-toolchain.toml` pins it.
- Visual Studio 2022 C++ Build Tools with the MSVC toolchain and Windows SDK.
- Microsoft Edge WebView2 Runtime for launching the desktop shell.

The Rust target uses MSVC. If Cargo selects a different `link.exe` (for example, Git's linker), run from a Visual Studio Developer PowerShell/Command Prompt or configure the MSVC linker explicitly. Do not work around native build errors by changing the target to GNU.

## Install and run

From the repository root:

```powershell
npm ci
npm run tauri:dev
```

`npm ci` installs the exact dependency tree from `package-lock.json`. The Vite development server binds only to `127.0.0.1:1420`. `npm run tauri:dev` launches the native shell and its local frontend.

To create a production frontend bundle and compile the Windows desktop executable without creating an installer:

```powershell
npm run tauri:build
```

This is a native build, not a release/package validation.

## Quality checks

Run all frontend checks in sequence:

```powershell
npm run quality
```

It runs TypeScript checking, ESLint, Prettier verification, Vitest, and the Vite production build. Individual scripts are available as `npm run check:types`, `npm run lint`, `npm run format:check`, `npm run test:run`, and `npm run build`.

Run Rust checks from `src-tauri`:

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all
cargo check --all-targets
```

The `CI` workflow runs these checks on `windows-latest` and also compiles the Tauri app with `--no-bundle`. GitHub Actions results are only available after a workflow run; local checks are not a substitute for reporting CI status.

## Dependencies and configuration

- Keep frontend dependencies in `package.json` and commit the generated `package-lock.json`; use `npm ci` for reproducible installs.
- Keep native dependencies in `src-tauri/Cargo.toml` and `Cargo.lock`.
- Pin Node and Rust toolchains as above. Update toolchain pins deliberately and verify all native checks.
- The shell does not require environment variables or `.env` files. `.env` files are ignored except the optional example-file convention.
- `VITE_*` values are compiled into frontend assets and are public. Never put API credentials or other secrets in frontend configuration.
- The typed provider-selection model defaults both providers to Disabled. It is not loaded, saved, or connected to runtime behavior.
- Future secrets require an approved design using a secure operating-system credential store. Do not store credentials in source, logs, the frontend, or ordinary configuration files.

## Logging and errors

No runtime logging dependency or product error workflow is installed in the shell. When a runtime operation is added, use structured Rust logging and typed errors, preserve error causes internally, and show concise actionable messages at the UI boundary. Never log audio, transcripts, prompts, model outputs, or credentials. Do not silently return empty/success-shaped results after failures.

## Local versus CI checks

The frontend checks and Rust checks are runnable locally. The Tauri native build requires the Windows MSVC toolchain and WebView2 prerequisites. CI currently targets Windows because native desktop compilation is platform-specific; it does not validate runtime behavior on other platforms, device capture, AI inference, packaging, or release signing.

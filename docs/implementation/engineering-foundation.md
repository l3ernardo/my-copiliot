# Engineering Foundation Report

**Status:** Implemented and pushed for human review; no issue closure

**Date:** 2026-12-01

**Scope:** Minimal development foundation only

## Outcome

The repository now has a fresh Tauri 2 + React/TypeScript + Rust shell, focused frontend/native tests, Windows development instructions, root agent governance, and a Windows CI workflow. No product capability was implemented.

The shell does not capture audio, orchestrate transcription, call Ollama or cloud providers, classify questions, generate answers, retrieve knowledge, or persist sessions. The existing audio POC and discovery evidence remain separate and available.

All technology ADRs, including new ADRs 0004 and 0005, remain **Proposed**. The project owner's acceptance of the initial engineering plan did not accept those architecture decisions.

## Files and responsibilities

- `AGENTS.md`: repository context, scope boundaries, required approval workflow, implementation conventions, and evidence expectations.
- `README.md`: preserved existing content and appended links to setup, architecture, and this report.
- `package.json` / `package-lock.json`: exact npm dependency tree and frontend quality scripts.
- `.nvmrc`, `src-tauri/rust-toolchain.toml`, `.editorconfig`, `.gitattributes`, `.prettierrc.json`, `.prettierignore`, `.gitignore`: toolchain, line-ending, formatting, and generated-file conventions.
- `src/`: minimal React shell and one rendering test.
- `src-tauri/`: minimal Tauri host, disabled-by-default provider-selection value types with an independence test, and shell-only icons. No audio POC code was copied.
- `.github/workflows/ci.yml`: Windows frontend/Rust quality gates and no-bundle native build.
- `docs/implementation/development.md`: Windows prerequisites, setup, commands, secrets, logging/error conventions, and local-versus-CI limitations.
- `docs/architecture/system-overview.md`: proposed modular-monolith boundaries and runtime/data-flow direction.
- `docs/architecture/decisions/0001–0005`: proposed desktop, transcription, Ollama, modular-monolith, and local-data decisions.
- `docs/architecture/accepted-risks.md`: the five risks explicitly accepted for this initial foundation.

No empty domain, audio, transcription, intelligence, knowledge, or persistence packages were created.

## Repository and architecture direction

The initial structure is intentionally small:

```text
src/                         React shell and focused UI test
src-tauri/                   Rust/Tauri shell and provider-selection model
docs/
  architecture/              Proposed overview, ADRs, and accepted risks
  discovery/                 Existing evidence; preserved
  implementation/            Setup guidance and this report
experiments/
  tauri-audio-poc/            Existing isolated POC; preserved
.github/workflows/ci.yml      Windows CI quality gates
```

The proposed direction is a local modular monolith with typed internal boundaries and separately configured transcription and reasoning providers. SQLite for metadata/session information and Markdown for professional knowledge remain proposals; no database, retention policy, or retrieval workflow was added. Raw audio/transcript retention and cloud data flow remain open product decisions.

## Development setup

Follow [Local Development](development.md). The repository pins Node `22.13.0` and Rust `1.100.1` with the MSVC Windows target. Windows development requires the Visual Studio C++ Build Tools, Windows SDK, and WebView2 Runtime.

The provider-selection model defaults both providers to Disabled. It is an inert type model: it is not loaded, stored, or connected to runtime behavior. `VITE_*` variables are documented as public frontend configuration and must never carry credentials. Future secrets require a reviewed OS credential-store design.

## Quality gates and CI

### Frontend

`npm run quality` runs TypeScript checking, ESLint, Prettier verification, Vitest, and a Vite production build. Dependencies are locked and CI uses `npm ci`.

### Rust and desktop host

From `src-tauri/`, CI and local guidance provide `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all`, and `cargo check --all-targets`. CI additionally runs `npm run tauri:build`, which compiles the Windows executable with `--no-bundle`.

The workflow targets `windows-latest` because the native host is MSVC/Windows-specific. It does not claim to validate other platforms, runtime audio, inference, packaging, signing, or release behavior.

## Validation evidence

**Environment:** Windows 11 Pro x64; npm `10.9.0`; MSVC Build Tools 2022. The system Node installation was `22.12.0`; validation used an isolated Node `22.13.0` executable to match `.nvmrc` and the selected ESLint toolchain. Rust `1.100.1` for `x86_64-pc-windows-msvc` was installed from the repository toolchain pin.

| Check                                                      | Result                                                                                                                                                                                                                                                                                                                                                     |
| ---------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `npm ci`                                                   | Passed; installed from lockfile and reported 0 vulnerabilities.                                                                                                                                                                                                                                                                                            |
| `npm run quality`                                          | Passed: TypeScript, ESLint, Prettier, 1 Vitest test, and Vite production build.                                                                                                                                                                                                                                                                            |
| `cargo fmt --all -- --check`                               | Passed.                                                                                                                                                                                                                                                                                                                                                    |
| `cargo clippy --all-targets --all-features -- -D warnings` | Passed.                                                                                                                                                                                                                                                                                                                                                    |
| `cargo test --all`                                         | Passed: 1 provider-selection unit test; 0 failures.                                                                                                                                                                                                                                                                                                        |
| `cargo check --all-targets`                                | Passed.                                                                                                                                                                                                                                                                                                                                                    |
| `npm run tauri:build`                                      | Passed: Vite production assets and `src-tauri/target/release/interview-copilot.exe` compiled with `--no-bundle`.                                                                                                                                                                                                                                           |
| `git diff --check`                                         | Passed for the tracked README diff.                                                                                                                                                                                                                                                                                                                        |
| GitHub Actions workflow                                    | [Run 1](https://github.com/l3ernardo/my-copiliot/actions/runs/46723408484) failed during setup because the Rust action reference was invalid. [Run 2](https://github.com/l3ernardo/my-copiliot/actions/runs/46723684574) passed setup and `npm ci` but failed Prettier checks on Windows line endings. `.gitattributes` now pins LF; the rerun is pending. |

During the initial dependency/toolchain setup, the first format check correctly failed because new files had not yet been formatted; `npm run format:write` was run and the complete frontend quality chain then passed. The first pushed CI run exposed an invalid Rust setup-action reference; the follow-up fixed that and successfully installed dependencies, then exposed Windows checkout line endings conflicting with Prettier. The new `.gitattributes` makes Git check out text files as LF; the local full quality chain passes with this change. An initial native compile also identified Tauri's required Windows resource icon; a new shell SVG and Tauri-generated desktop icon set resolved it without copying the POC asset.

MSVC emitted a linker metadata warning while building the Rust test target and executable (`Creating library ... .lib and ... .exp`). The commands completed successfully; Clippy with warnings denied passed. The executable was compiled but not launched or manually exercised, and no installer/bundle was produced.

## Accepted risks and limitations

The accepted risks are recorded in [accepted-risks.md](../architecture/accepted-risks.md): real-world transcription accuracy, concurrent Whisper/Ollama GPU contention, audio hot-plug/error recovery, provisional `gemma3:1b`, and future architecture revision. They remain unvalidated or unresolved as described in that record; acceptance does not imply production readiness.

Additional validation limits:

- The frontend and Rust unit tests cover only shell rendering and independent provider selection.
- CI has not yet run on GitHub.
- The desktop executable has not been launched or visually reviewed.
- Audio capture, transcription, Ollama, cloud providers, persistence, packaging, and release behavior were not tested by this foundation work.
- The global Node installation remains `22.12.0`; local development should use the pinned `22.13.0` version.

## Deviations from the approved plan

1. The Node baseline was raised from the available `22.12.0` to `22.13.0`. The initial latest TypeScript ESLint dependency tree selected a transitive package requiring `22.13.0` and an older lint-tool combination surfaced seven moderate development-dependency advisories. The final pinned dependency tree uses supported ESLint/TypeScript ESLint versions and `npm ci` reported zero vulnerabilities.
2. A minimal SVG and generated desktop icon set were added because Tauri's Windows resource build requires `src-tauri/icons/icon.ico`, even with bundling disabled.
3. Rust's first validation invocation auto-installed the exact `1.100.1` toolchain declared in `src-tauri/rust-toolchain.toml`; subsequent checks used that pin.
4. `.gitattributes` was added after the GitHub Windows runner exposed a CRLF/LF mismatch that did not appear in the initial local frontend checks.

No other scope expansion was made. The foundation and CI correction are pushed to `main`; no merge, issue closure, or POC migration was performed.

## Recommended next milestone

Human-review the proposed ADRs and risk register. After decisions are explicitly accepted or revised, create a separately scoped first-capability issue with measurable requirements and tests. Audio device recovery, representative transcription quality, and concurrent GPU resource behavior should remain explicit validation gates rather than assumed capabilities.

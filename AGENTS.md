# Repository Instructions

## Product and architecture context

Interview Copilot is a proposed Windows-first desktop interview assistant. The current repository contains discovery evidence, an isolated audio POC, and a minimal engineering shell. The shell does not implement product capabilities.

The proposed direction is Tauri 2, React/TypeScript, and Rust as a modular monolith. Proposed future boundaries include desktop, domain, application/use cases, audio, transcription, interview intelligence, AI providers, knowledge base, and persistence. Do not create empty packages: introduce a boundary when an approved use case needs it.

Transcription and reasoning providers must be independently configurable. The foundation's typed provider selection is not connected to runtime behavior and defaults to Disabled. Do not assume a proposed ADR is accepted.

## Repository map

- `src/`: React/TypeScript desktop shell and its focused tests.
- `src-tauri/`: minimal Rust/Tauri host and provider-selection value types.
- `docs/discovery/`: feasibility, validation, benchmark, and POC evidence.
- `docs/architecture/`: proposed system overview, ADRs, and accepted-risk record.
- `docs/implementation/`: foundation report and local development instructions.
- `experiments/tauri-audio-poc/`: isolated evidence POC; preserve until a separate cleanup/migration issue is approved.

Do not migrate POC code into `src-tauri/` as part of routine foundation work.

## Required workflow

Follow this sequence for each issue:

**Issue → Repository discovery → Agent plan → Human approval → Implementation → Automated validation → Evidence → Human review → Commit/close**

1. Read this file, relevant documentation, and `git status` before proposing edits.
2. Identify existing files and uncommitted changes. Create a file-by-file plan with scope, dependencies, tests, and risks.
3. Stop for explicit human approval before implementation. Approval of a plan does not accept a Proposed ADR or authorize work outside the plan.
4. Implement only the approved scope. Keep changes surgical; do not overwrite or revert unrelated work.
5. Run the smallest relevant automated checks and record exact commands/results. Never claim an unexecuted check passed.
6. Document evidence, failures, limitations, and deviations. Stop for human review.
7. Do not commit, merge, or close an issue without explicit authorization.

## Change planning and scope boundaries

- State which files will be created, modified, and preserved before implementation.
- Do not implement audio capture, transcription orchestration, interview question detection/classification, retrieval, answer generation, cloud AI, production database workflows, packaging, or release automation without a separate approved issue.
- Do not add product dependencies, credentials, model downloads, background services, or external infrastructure without an approved plan.
- Keep the POC and its evidence available. Preserve existing README content and unrelated work.
- Use `npm ci` for locked frontend dependencies. Update `package-lock.json` together with intentional manifest changes.
- Add modules and abstractions only when they have an immediate approved use.
- Keep all architecture decisions in ADRs. New or revised ADRs remain Proposed until the project owner explicitly accepts them.

## Architecture and privacy

- Use the modular-monolith direction; do not introduce microservices, message brokers, containers, or distributed infrastructure without new evidence and approval.
- Keep transcription and reasoning provider selection/configuration independent.
- Treat faster-whisper CPU/CUDA, Ollama, and `gemma3:1b` evidence as limited to the documented tests. Do not claim production quality, concurrency, device recovery, or supported hardware beyond that evidence.
- Follow `docs/architecture/accepted-risks.md`; accepted risks are not proof of readiness or permission to store/send interview data.
- Do not persist raw audio or transcript content or send it to cloud providers without explicit product approval, user consent, and a reviewed retention/data-flow design.
- Never put secrets in frontend code, `VITE_*` variables, source files, fixtures, logs, or committed `.env` files. Use an OS credential store only after its design is approved.

## Implementation conventions

- TypeScript: strict mode, no implicit unused values, React components in `.tsx`, and typed boundaries. Keep frontend state and errors explicit.
- Rust: format with `rustfmt`, use idiomatic `Result` propagation, and avoid broad catches or silent fallbacks.
- Surface actionable errors at UI/native boundaries without exposing credentials, transcript content, or other sensitive material.
- When runtime logging is introduced, use structured fields and avoid logging audio, transcripts, prompts, model output, or secrets. Do not add a logging dependency without a use case.
- Configuration must have explicit defaults and validation. The shell's provider selection is inert and disabled by default.
- Add focused tests for behavior introduced or fixed; avoid tests that only restate constants or language/framework behavior.
- Keep comments limited to non-obvious decisions.

## Quality and evidence

- Frontend: `npm run check:types`, `npm run lint`, `npm run format:check`, `npm run test:run`, and `npm run build`; `npm run quality` runs these in sequence.
- Rust (from `src-tauri/`): `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all`, and `cargo check --all-targets`.
- Windows desktop build: `npm run tauri:build`; requires the documented MSVC/WebView2 environment.
- CI is Windows-only and runs the frontend gates, Rust gates, and a no-bundle Tauri build. Local success does not imply GitHub Actions passed; report CI as unavailable until a workflow run exists.
- Separate verified facts, assumptions, and open questions. Cite evidence for technical claims. Record exact commands and actual output/status in implementation reports.
- Do not mark an acceptance criterion satisfied based only on source inspection when it requires execution or human review.

## Documentation and review

- Update directly related documentation when behavior, architecture, setup, or risks change.
- Include alternatives, rationale, and trade-offs for architecture recommendations. Keep human decisions and open questions visible.
- Record deviations from the approved plan and unresolved validation failures.
- Do not create planning notes or duplicate existing discovery documents.

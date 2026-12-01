# my-copiliot work

Discovery? Issue #1 — Technical Discovery

My first prompt

- # Task: Investigate Technical Feasibility for Interview Copilot

## Objective

Investigate the technical feasibility of building a Windows-first desktop interview assistant.

This is a discovery-only task.

Do not implement application functionality, install dependencies, modify project configuration or generate application scaffolding.

## Required investigation

1. Compare Electron and Tauri for Windows desktop development.
2. Investigate system audio loopback and microphone capture.
3. Investigate faster-whisper compatibility with Windows and NVIDIA GPUs.
4. Investigate integration with an existing Ollama installation.
5. Compare local and cloud transcription options.
6. Identify security and privacy considerations.
7. Identify performance risks and architectural constraints.

## Deliverables

Create:

- `docs/discovery/technical-feasibility.md`
- `docs/discovery/technology-comparison.md`
- `docs/architecture/system-overview.md`
- `docs/architecture/decisions/` containing proposed ADRs for significant technology choices.

## Governance requirements

- Read repository instructions before starting.
- Separate verified facts from assumptions.
- Provide evidence and links for external technical claims.
- Document alternatives and trade-offs.
- Do not make implementation decisions without explaining their rationale.
- Do not modify files outside the approved documentation scope.

## Completion criteria

- All investigation areas are addressed.
- Major risks are documented.
- Architecture recommendations are justified.
- Open questions are identified.
- A human reviewer can approve or reject the proposed direction.

Stop after producing the discovery artifacts and a summary of recommendations.

## Engineering foundation

The approved engineering foundation is a minimal Tauri 2 + React/TypeScript shell with a Rust host. It does not implement audio capture, transcription, reasoning, knowledge retrieval, or persistence workflows. Proposed architecture choices remain subject to human ADR review.

See [local development](docs/implementation/development.md), [system overview](docs/architecture/system-overview.md), and [engineering foundation report](docs/implementation/engineering-foundation.md).
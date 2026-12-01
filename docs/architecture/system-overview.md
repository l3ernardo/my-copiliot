# System Overview

**Status:** Proposed architecture; subject to ADR review  
**Date:** 2026-12-01

## Purpose and constraints

This is the initial architecture direction for a Windows-first Interview Copilot. It reflects the approved engineering-foundation plan, not an accepted production design. The existing Tauri/WASAPI experiment remains isolated in `experiments/tauri-audio-poc/` and is not production code.

The initial implementation should be a **modular monolith**: a React/TypeScript WebView frontend and a Rust/Tauri host, with internal modules and typed boundaries. Ollama is an external local application accessed through its HTTP API. The execution/packaging boundary for faster-whisper remains a separate decision; if a sidecar process is needed, it is an adapter owned by the desktop application, not a microservice platform.

No product feature behavior is authorized by this overview. Audio capture, transcription orchestration, question classification, retrieval, answer generation, database workflows, and cloud integrations need separate issues and review.

## Proposed technology direction

| Concern                | Proposed direction                                      | Status                                              |
| ---------------------- | ------------------------------------------------------- | --------------------------------------------------- |
| Desktop host           | Tauri 2 + Rust                                          | Proposed; host-specific capture POC exists          |
| Frontend               | React + TypeScript in WebView2                          | Proposed; foundation shell only                     |
| Architecture           | Modular monolith with typed module boundaries           | Proposed                                            |
| Audio                  | Windows WASAPI microphone and system loopback           | POC evidence only; reliability risks remain         |
| Transcription          | faster-whisper with CPU and optional CUDA execution     | Proposed; real-world accuracy remains unvalidated   |
| Reasoning              | Local Ollama; `gemma3:1b` is provisional                | Proposed; answer quality not approved               |
| Persistence            | SQLite for application metadata and session information | Proposed; no database workflow in foundation        |
| Professional knowledge | Markdown initially                                      | Proposed; no retrieval implementation in foundation |
| Cloud providers        | Optional future adapters, explicit user opt-in          | Not part of initial foundation                      |

Relevant proposals: [ADR 0001](decisions/0001-desktop-framework.md), [ADR 0002](decisions/0002-local-transcription.md), [ADR 0003](decisions/0003-ollama-integration.md), [ADR 0004](decisions/0004-modular-monolith.md), and [ADR 0005](decisions/0005-local-data.md). All remain **Proposed** pending explicit human review.

## Logical boundaries

These are responsibilities, not a mandate to create empty packages. Add a module only when an approved use case gives it meaningful code and tests.

| Boundary               | Responsibility                                                        | Foundation scope                               |
| ---------------------- | --------------------------------------------------------------------- | ---------------------------------------------- |
| Desktop application    | Tauri lifecycle, WebView bootstrap, narrow commands/events            | Minimal shell only                             |
| Domain                 | Stable types and policies independent of frameworks                   | No feature domain yet                          |
| Application/use cases  | Coordinate domain operations and provider ports                       | No product use cases yet                       |
| Audio                  | WASAPI device and stream operations                                   | Not migrated from the POC                      |
| Transcription          | Transcript contracts and transcription-provider boundary              | No orchestration or Python runtime             |
| Interview intelligence | Interview-specific interpretation and policies                        | No classification or answer logic              |
| AI providers           | Separate transcription and reasoning provider contracts/configuration | Typed independent provider selections only     |
| Knowledge base         | Markdown content and future access boundary                           | No retrieval or indexing                       |
| Persistence            | SQLite adapter for metadata/session information                       | No schema, migrations, or production workflows |
| Testing                | Focused unit tests beside the code they protect                       | Shell and provider-selection tests only        |

## Runtime shape

```text
React + TypeScript WebView
          |
  Tauri commands/events
          |
  Rust modular monolith
    |       |        |
  Audio  Application  Persistence (future SQLite)
            |         Knowledge base (future Markdown)
    Transcription port       Reasoning port
          |                        |
  faster-whisper adapter      Ollama local HTTP API
   (execution boundary         (external local app)
    still to be decided)

Future cloud providers are separate opt-in adapters, not automatic fallback routes.
```

Internal modules should communicate through typed Rust APIs and narrow Tauri commands/events. Do not introduce internal HTTP services, a message broker, containers, or independent deployment units. An external model runtime or a Python process may be required by a provider adapter; that implementation detail needs a separate design decision.

Transcription and reasoning are configured independently. A transcription-provider setting must not select or implicitly change the reasoning provider, and vice versa. Provider selection does not itself implement or activate a provider.

## Data and privacy boundaries

- SQLite is proposed for application metadata and session records.
- Professional knowledge content is Markdown initially.
- Raw audio is not persisted by the current POC. Audio/transcript retention remains an explicit open decision; do not infer consent to store either from choosing SQLite.
- Do not log audio, transcript text, prompts, model output, or credentials by default.
- A cloud adapter must be separately configured and explicitly enabled by the user. No automatic cloud fallback may transmit interview content.
- API credentials must not be stored in frontend environment variables or committed files. A secure operating-system credential-store approach requires its own implementation decision.

## Health, errors, and resource constraints

Expose meaningful status for capture, transcription, local reasoning, and resource pressure as each capability is implemented. Propagate failures; do not substitute empty or success-shaped results. Keep model work off the UI thread and make long-running operations cancellable.

The host has a 2 GB NVIDIA GPU. Whisper/Ollama concurrent GPU contention is untested. Do not assume both can run concurrently without a measured scheduling/fallback policy. See the [accepted-risk record](accepted-risks.md) and [technical validation summary](../discovery/technical-validation-summary.md).

## Open decisions

1. What device classes, hot-plug behavior, and permission-denial recovery must audio support?
2. Is faster-whisper hosted in-process, through a child process, or as a packaged sidecar?
3. What transcription accuracy and end-to-end latency thresholds are acceptable on representative speech?
4. How should GPU work be scheduled when transcription and reasoning overlap?
5. What session metadata and transcript persistence is allowed, and for how long?
6. Which Ollama model passes a human-reviewed quality set? `gemma3:1b` remains provisional.
7. Which operating-system credential store and cloud-consent UX are acceptable if cloud providers are later approved?

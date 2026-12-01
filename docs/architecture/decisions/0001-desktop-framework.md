# ADR 0001: Desktop Framework

- **Status:** Proposed
- **Date:** 2026-12-01
- **Deciders:** Project owner and technical reviewer

## Context

The product direction is a Windows-first desktop application with a React/TypeScript WebView, native Rust host, and WASAPI audio integration. The repository has an isolated Tauri 2 + WASAPI proof of concept. It demonstrated endpoint enumeration, simultaneous microphone/loopback workers, status updates, selection, and stop/restart on one Windows 11 host; device-failure behavior, packaging, sustained capture, and end-to-end latency remain unvalidated.

The POC must remain isolated until a separate migration review.

## Proposed decision

Use Tauri 2 with React/TypeScript for the proposed desktop shell and Rust for the native host. This proposal is **not accepted** until the project owner explicitly reviews and accepts this ADR.

## Rationale

- Tauri provides a Rust native boundary and WebView2 frontend appropriate to the Windows-first target.
- The integrated POC reduces the risk that WASAPI capture cannot be connected to a Tauri host on the investigated machine.
- React and TypeScript provide the requested frontend stack; the foundation will establish only a placeholder shell.
- The implementation avoids shipping an application-owned Chromium runtime.

## Alternatives

### Electron

**Benefits:** Mature JavaScript ecosystem, familiar desktop APIs, lower friction for a JavaScript-only prototype.

**Costs:** Larger runtime footprint and a broader privileged integration surface requiring strict isolation.

**Evidence:** [Electron process model](https://www.electronjs.org/docs/latest/tutorial/process-model), [Electron desktopCapturer](https://www.electronjs.org/docs/latest/api/desktop-capturer), [Electron security](https://www.electronjs.org/docs/latest/tutorial/security).

### Tauri 2

**Benefits:** Rust backend, WebView2, native command surface, and host-specific WASAPI POC evidence.

**Costs:** Rust/MSVC build requirements and untested device failures, packaging, and production runtime behavior.

**Evidence:** [Tauri architecture](https://v2.tauri.app/concept/architecture/), [Tauri Windows prerequisites](https://v2.tauri.app/start/prerequisites/), [audio validation](../../discovery/audio-validation.md).

## Consequences

- Production work must be a fresh minimal Tauri shell; do not copy the experimental audio implementation without a separate review.
- Rust, MSVC Build Tools, and WebView2 are Windows development prerequisites.
- Build and memory costs still require measurement before release decisions.
- Electron remains a fallback if reliability, packaging, footprint, or engineering-cost tests reject Tauri.

## Validation and revision criteria

Revise or reject this proposal if:

- Representative Windows device tests show unreliable WASAPI behavior or inadequate recovery.
- The packaged/runtime footprint or end-to-end latency exceeds human-approved budgets.
- Native Rust integration creates unacceptable maintenance or development risk.
- An evaluated alternative provides lower total risk while meeting privacy and footprint requirements.

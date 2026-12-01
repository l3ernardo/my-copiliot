# Technology Comparison

**Status:** Discovery proposal
**Date:** 2026-12-01

## Electron vs Tauri

| Criterion | Electron | Tauri 2 |
|---|---|---|
| Windows runtime | Full Chromium + Node.js | OS WebView2 + Rust host |
| Renderer | Chromium | WebView2 |
| Native backend | JavaScript/Node.js | Rust, TypeScript/JavaScript command bridge |
| Desktop capture | Mature `desktopCapturer`; `getDisplayMedia` integration | WebView APIs plus native/Rust integration, requiring selection of Windows-native tooling |
| Binary footprint | Generally larger | Generally smaller |
| Memory baseline | Generally higher because Chromium and Node processes run | Generally lower, but native dependencies and WebView costs remain |
| Developer familiarity | High for JavaScript/Node teams | Rust has a steeper learning curve |
| Ecosystem and examples | Very mature | Mature and growing |
| Security model | Powerful Node integration; requires strict isolation and dependency review | Smaller default attack surface, but native commands and CSP/configuration still require design |
| Packaging | Mature Windows installer/auto-update ecosystem | Windows MSI/NSIS-style bundling supported; installer/update tooling needs evaluation |

### Evidence

- Electron process model: https://www.electronjs.org/docs/latest/tutorial/process-model
- Electron desktop capture: https://www.electronjs.org/docs/latest/api/desktop-capturer
- Electron security guide: https://www.electronjs.org/docs/latest/tutorial/security
- Tauri architecture: https://v2.tauri.app/concept/architecture/
- Tauri Windows prerequisites: https://v2.tauri.app/start/prerequisites/

### Recommendation

**Tauri 2 as the proposed production candidate; Electron as the low-friction prototype alternative.**

Issue #3's integrated POC has since built and run Tauri 2 with native WASAPI microphone and system-loopback capture on the investigated Windows 11 host. It demonstrated simultaneous streams, endpoint selection, status events, stop, and restart. This reduces the native-capture feasibility risk, but does not establish production reliability, device coverage, packaged footprint, or end-to-end latency. See [`audio-validation.md`](audio-validation.md).

Rationale:

1. Tauri has a smaller runtime and isolates native capabilities behind a Rust backend.
2. A Windows-first assistant is expected to hold long audio/model sessions, making runtime footprint relevant.
3. Electron has fewer native-prototype unknowns and is safer when time-to-audio-demo is the dominant constraint.

The remaining framework comparison should measure sustained device reliability, packaged size and memory, and end-to-end latency. Electron remains a fallback if Tauri fails those production-oriented tests or its native integration cost is unacceptable.

## Audio capture approaches

| Approach | Advantages | Trade-offs | Recommendation |
|---|---|---|---|
| WASAPI native loopback + WASAPI mic | Direct Windows control, no virtual-device setup, clear PCM pipeline | Native implementation, Windows-only, hardware-specific behavior | Preferred |
| Electron `desktopCapturer` loopback | Existing browser APIs and fast prototype | Screen-picker UX, Chromium process overhead, platform behavior varies | Prototype fallback |
| WebView `getDisplayMedia` | Browser-standard permission and source selection | Capture support varies and may require video surface | Only if the shell cannot use native WASAPI cleanly |
| Virtual audio device | Easy in some apps and controllable routing | Extra setup, licensing/support issues, user confusion | Not in initial MVP |

Evidence:

- WASAPI loopback: https://learn.microsoft.com/en-us/windows/win32/coreaudio/loopback-recording
- Microphone capture: https://developer.mozilla.org/en-US/docs/Web/API/MediaDevices/getUserMedia
- Display/audio source selection: https://developer.mozilla.org/en-US/docs/Web/API/MediaDevices/getDisplayMedia

## Transcription options

| Criterion | faster-whisper local | whisper.cpp/local alternative | Cloud realtime ASR | Cloud file ASR |
|---|---|---|---|---|
| Privacy | Best | Best | Requires consent and vendor review | Requires consent and vendor review |
| Offline operation | Yes | Yes | No | No |
| First-run setup | Python + native CUDA/CPU dependencies | Native binary/build complexity | API credential/network setup | API credential/network setup |
| Streaming | Requires custom chunking and VAD | Requires custom integration | Provider-managed streaming | Not continuous |
| GPU risk | CUDA/cuDNN packaging and VRAM | Hardware backend differences | None on client | None on client |
| Cost | Local electricity/hardware | Local electricity/hardware | Usage-based | Usage-based |

### faster-whisper evidence

- faster-whisper: https://github.com/SYSTRAN/faster-whisper
- CTranslate2: https://github.com/OpenNMT/CTranslate2
- NVIDIA GPU requirements and benchmark context are documented in the upstream faster-whisper README: https://raw.githubusercontent.com/SYSTRAN/faster-whisper/master/README.md

### Cloud evidence

- OpenAI file/realtime speech-to-text: https://developers.openai.com/api/docs/guides/speech-to-text
- Provider terms, regions, retention, and diarization must be verified before selection.

### Recommendation

Use faster-whisper as the privacy-first local baseline. Keep a provider adapter boundary so a cloud realtime provider can be added without changing UI or capture code.

Do not recommend Whisper.cpp or a cloud provider as final choices until real benchmark and accuracy criteria are established.

## Ollama integration alternatives

| Approach | Advantages | Risks | Status |
|---|---|---|---|
| Existing local Ollama service | No model-serving process in app; existing installation and API; local default | External process, model availability, resource contention | Proposed baseline |
| Ollama cloud | Faster on weak hardware | Account/API setup and cloud privacy | Explicit opt-in |
| Embedded model runtime | Single application lifecycle | Larger package, packaging/licensing complexity, GPU/runtime duplication | Out of scope for discovery |
| Direct OpenAI-compatible provider | Simple API integration | Data leaves device; credentials and billing | Optional adapter |

Evidence:

- Ollama API introduction: https://docs.ollama.com/api/introduction.md
- Ollama chat API: https://docs.ollama.com/api/chat
- Ollama hardware support: https://docs.ollama.com/gpu

### Local observation

Ollama is running locally and reports version 0.18.2. The machine has:

- NVIDIA GeForce MX570 A
- 2 GB VRAM
- Installed models including gemma3:1b and 4.7 GB model entries

This favors small-context, small-model testing rather than an assumption that the largest installed model is usable.

## Decision summary

| Decision | Proposed direction | Confidence | Reject if |
|---|---|---|---|
| Desktop shell | Tauri 2 | Medium | Native capture or model IPC cannot meet latency/package constraints |
| Loopback | WASAPI native | High | Driver testing shows insufficient coverage |
| Microphone | WASAPI or getUserMedia | Medium | Permissions/package behavior fail in Windows testing |
| Transcription | faster-whisper local | Medium | Accuracy or latency fails threshold |
| Language model | Existing Ollama local service | High | Models or hardware cannot answer within agreed latency |
| Cloud mode | Optional, explicit opt-in | Medium | Privacy or cost requirements prohibit external processing |

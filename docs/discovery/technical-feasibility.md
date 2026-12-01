# Technical Feasibility: Windows Interview Copilot

**Status:** Discovery proposal
**Date:** 2026-12-01
**Repository:** my-copiliot

## Executive conclusion

A Windows-first interview assistant is technically feasible, but it should be built as a desktop shell around independent capture, transcription, and language-model services rather than as a monolithic application.

The recommended discovery baseline is:

- **Desktop shell:** Tauri 2 for a small native wrapper and constrained backend surface.
- **Audio:** WASAPI loopback for system audio plus `getUserMedia()` or WASAPI capture for the microphone.
- **Transcription:** local faster-whisper as the privacy-preserving baseline, with a cloud realtime transcription provider as an optional quality/fallback path.
- **Interview assistance:** use an existing Ollama installation through `http://localhost:11434`, with a local-only default and an explicit cloud opt-in if needed.

Issue #3's integrated POC subsequently built and ran Tauri 2 with WASAPI microphone and system-loopback capture on the investigated Windows host. Tauri is now a demonstrated candidate for this narrow scenario; device reliability, production packaging, and end-to-end performance remain open. See [`integrated-poc-report.md`](integrated-poc-report.md).

This direction is feasible on the investigated machine, but performance is a key risk: its NVIDIA GPU has only 2 GB of VRAM, and the currently listed Ollama models are primarily 4.7 GB or larger. The first prototype should use CPU or small quantized models and must measure latency before adding live prompt generation.

## Scope and evidence policy

- **Verified fact:** confirmed by primary documentation or a local runtime check.
- **Repository fact:** confirmed in this repository.
- **Assumption:** a proposed interpretation that has not been validated in a prototype.

## 1. Electron and Tauri

### Verified facts

- Electron uses a multi-process Chromium architecture with a Node.js-capable main process and renderer processes. [Electron process model](https://www.electronjs.org/docs/latest/tutorial/process-model)
- Electron provides `desktopCapturer` and screen-share media handlers for desktop audio/video capture. [Electron desktopCapturer](https://www.electronjs.org/docs/latest/api/desktop-capturer)
- Electron explicitly warns that desktop-level JavaScript capabilities require secure coding and dependency management. [Electron security](https://www.electronjs.org/docs/latest/tutorial/security)
- Tauri uses a Rust host/backend and OS webview, communicating with frontend code by message passing. It can produce smaller applications without shipping a Chromium runtime. [Tauri architecture](https://v2.tauri.app/concept/architecture/)
- Tauri on Windows requires Microsoft C++ Build Tools and WebView2. [Tauri Windows prerequisites](https://v2.tauri.app/start/prerequisites/)

### Assessment

Electron is the lower-risk choice for a rapid JavaScript-only prototype because it has direct desktop APIs, mature Node integration, and a mature ecosystem. Tauri is a stronger production direction for a Windows-first application when binary size, attack surface, and native backend isolation matter. Tauri's Rust requirement adds implementation and build complexity.

### Open points

- The integrated Tauri/WASAPI POC demonstrated simultaneous microphone and loopback capture on this host. Still test device removal, privacy denial, supported device classes, sustained capture, packaging, and failure recovery before production selection.
- Benchmark startup memory and runtime memory for realistic Windows builds.
- Decide whether cross-platform packaging is a near-term requirement.

## 2. System loopback and microphone capture

### Verified facts

- WASAPI loopback capture obtains the stream rendered by a Windows audio endpoint. It requires opening a shared-mode render endpoint in loopback mode and reading it through `IAudioCaptureClient`. Windows 10 1703 and later support event-driven loopback clients. [Microsoft WASAPI loopback recording](https://learn.microsoft.com/en-us/windows/win32/coreaudio/loopback-recording)
- Loopback behavior can depend on endpoint and hardware capabilities; drivers that expose hardware loopback devices or WASAPI copying through the audio engine may differ.
- Browser-style `getUserMedia()` requests microphone permission and returns a media stream. [MDN getUserMedia](https://developer.mozilla.org/en-US/docs/Web/API/MediaDevices/getUserMedia)
- `getDisplayMedia()` requests user selection of a display/window/tab and can request an audio track if supported. [MDN getDisplayMedia](https://developer.mozilla.org/en-US/docs/Web/API/MediaDevices/getDisplayMedia)

### Proposed capture model

Use two independent sources:

1. Microphone: capture through a native WASAPI input capture path or `getUserMedia()` when the desktop shell exposes permission.
2. Remote participant/system output: capture through WASAPI loopback or the selected desktop/audio source.

Mixing or resampling should occur in an audio service outside the UI. Raw audio should not be sent to a model until source selection and consent are complete.

### Risks

- Screen capture APIs can expose a video requirement and are not always equivalent to audio-only loopback.
- System audio and microphone can arrive in different formats and clock domains.
- Echo, playout, and remote-app routing can make single-source loopback incomplete.
- Windows privacy settings and per-device microphone consent can block capture.
- Selecting a loopback implementation should be preceded by testing on built-in speakers, Bluetooth, USB headsets, and virtual audio routes.

### Alternatives

- WASAPI native capture: best control and Windows-specific reliability.
- Electron `desktopCapturer`: fastest prototype path but inherits Chromium/Electron footprint.
- User-configured virtual audio cable: predictable routing but poor first-run UX.

## 3. faster-whisper on Windows and NVIDIA GPUs

### Verified facts

- faster-whisper is a CTranslate2-based Whisper reimplementation and exposes Python CPU/GPU APIs. [faster-whisper repository](https://github.com/SYSTRAN/faster-whisper)
- Its upstream README requires Python 3.9+, and FFmpeg is not separately required because PyAV bundles decoding libraries.
- GPU operation requires compatible cuBLAS and cuDNN libraries. The upstream README documents CUDA 12/cuDNN 9 for current CTranslate2 releases and notes older CUDA compatibility fallbacks.
- The README reports large-v2 benchmarks on an RTX 3070 Ti 8 GB using CUDA 12.4. It reports INT8 and FP16 variants and memory trade-offs, but these results are not guarantees for this machine.
- CTranslate2 is the underlying inference engine and is MIT licensed. [CTranslate2 repository](https://github.com/OpenNMT/CTranslate2)

### Local machine observation

The investigated machine has:

- NVIDIA GeForce MX570 A
- NVIDIA driver 610.60
- 2,048 MiB reported GPU memory

This is likely sufficient only for small, quantized faster-whisper models or CPU fallback. It is not evidence of a successful CUDA 12/cuDNN 9 setup; a prototype must verify import and actual CUDA execution.

### Feasibility and risks

- The native NVIDIA library and Windows Python environment are the main installation risk.
- GPU memory may be shared or unavailable to the process.
- Model download size, cold-load latency, and first-run setup need packaging decisions.
- Streaming should use bounded chunks and a VAD strategy rather than resending a continuously growing audio file.
- Accuracy can vary materially for accents, technical vocabulary, cross-talk, and poor acoustic conditions.

## 4. Existing Ollama integration

### Verified facts

- Ollama was found running on this machine at `http://127.0.0.1:11434`, with API version 0.18.2.
- The Ollama API exposes `/api/chat`, `/api/generate`, model listing, streaming, and structured output. [Ollama API](https://docs.ollama.com/api)
- Ollama documents local server calls without an API key and cloud calls through `https://ollama.com/api` with an API key. [Ollama API introduction](https://docs.ollama.com/api/introduction.md)
- Ollama supports NVIDIA GPUs and may use CPU or CPU/GPU split depending on model and available memory. [Ollama hardware support](https://docs.ollama.com/gpu)
- The local machine has 5 installed model entries, including gemma3:1b and several 4.7 GB models. Availability is not evidence that the models fit entirely in 2 GB of VRAM.

### Integration recommendation

The desktop application should treat Ollama as an optional local inference dependency:

- Probe `/api/version` and `/api/tags` without triggering downloads.
- Display model availability and loading status.
- Default to a local Ollama endpoint.
- Support cloud inference only behind explicit user configuration and consent.
- Use streaming chat responses for low perceived latency.
- Send a bounded prompt containing transcript text and session instructions, not raw audio.
- Add a request timeout and cancellation so slow model generation cannot freeze the UI.

### Risks

- Ollama may not be running, may be bound to a different host, or may have no suitable model.
- Ollama process upgrades can change runtime behavior.
- If the local model is small or CPU-bound, answer quality and latency may be unacceptable.
- The desktop application cannot assume all locally reported models are compatible with its target context length.

## 5. Local and cloud transcription

| Option | Privacy | Latency | Cost | Windows risk | Strength |
|---|---|---:|---|---|---|
| faster-whisper local | Strongest: audio stays local | Medium/variable; hardware dependent | Upfront compute and model storage | CUDA/library packaging | Offline operation and full control |
| Whisper.cpp or compatible local alternative | Strong: audio stays local | Variable; CPU-friendly designs possible | Compute/storage | Native binary/toolchain | Lower Python dependency risk |
| OpenAI realtime transcription | Cloud processing required | Low for a streaming API | Usage-based | API/network/API key handling | Streaming and hosted operation |
| OpenAI file transcription | Cloud processing required | Poll/round-trip dependent | Usage-based | Upload limits and network | Simpler implementation for bounded recordings |
| Other cloud ASR | Cloud processing required | Provider dependent | Usage/provider dependent | Vendor SDK and region constraints | Domain features, diarization, languages |

Cloud transcription claims must be validated against the selected provider's current service terms. OpenAI documents realtime/file workflows and 25 MB file upload limits for file transcription. [OpenAI speech-to-text](https://developers.openai.com/api/docs/guides/speech-to-text)

### Recommendation

Use local faster-whisper for the default feasibility path and cloud transcription only as an explicit fallback or quality mode. If live captioning is required, a provider with a realtime streaming API is preferable to repeatedly uploading short files.

## 6. Security and privacy

### Required controls

- Make capture consent explicit and surface active recording state continuously.
- Keep audio and transcript storage disabled by default or define a short, visible retention period.
- Separate raw audio, transcript, model prompt, and settings into distinct data classes.
- Encrypt or avoid storing cloud/API credentials; never embed provider keys in the frontend bundle.
- Do not log raw transcript text or API bodies in normal diagnostic logs.
- Use loopback only for consented meeting applications; do not attempt covert capture or hidden monitoring.
- Do not transmit audio or transcript data to cloud services unless the user chooses that mode.
- Add network controls such as a cloud-offline mode and endpoint allowlisting.
- Include deletion controls for temporary audio and session transcripts.
- Package signed Windows builds and sign update channels.

### Supply-chain controls

- Pin desktop framework, Python, model, and native library versions.
- Check origin and signature of model downloads if downloads are automated.
- Use lockfiles and verify native package compatibility.
- Keep Electron/Tauri webviews free of remote code and disable unnecessary JavaScript/native privileges.

## 7. Performance risks and architectural constraints

| Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|
| CUDA setup incompatibility | High | High | CPU and small-model fallback; exact runtime validation |
| 2 GB GPU memory pressure | Confirmed | High | INT8/small models; GPU VRAM measurement; CPU fallback |
| Ollama resource contention with transcription | Medium | High | Separate process priority, serialized inference, warm-load policy |
| Audio latency and lost chunks | Medium | Medium | Bounded ring buffer, timestamping, backpressure |
| Slow time-to-first-answer | Medium | High | Stream partial text, cache context, benchmark end-to-end |
| Acoustic echo/cross-talk | Medium | High | Source separation, VAD, echo testing |
| Native dependency size/updates | Medium | Medium | Pin dependencies and define installer packaging |
| Privacy incident via cloud upload | Medium | Critical | Local default, explicit opt-in, redaction controls |

Architectural constraints:

- The desktop UI must not perform model inference synchronously on the renderer thread.
- Capture, transcription, and language-model work should be isolated as processes or strongly separated backend components.
- Transcript state and audio state must be retained independently to allow deletion.
- Model behavior and latency are hardware dependent; no target should be defined without benchmark evidence.
- A 2 GB GPU cannot be assumed to run 4.7 GB Ollama models in GPU-only mode.

## Proposed implementation sequence

1. Validate native WASAPI loopback and microphone capture on representative Windows devices.
2. Build a transcription-only local benchmark using faster-whisper CPU and a small quantized model.
3. If hardware permits, test CUDA and compare small/large chunk settings.
4. Verify Ollama chat streaming and model loading on the existing installation.
5. Prototype end-to-end latency with the selected desktop shell.
6. Add cloud transcription only if the local quality or latency threshold is missed.

**Stop condition:** Do not select the final desktop shell or cloud provider without actual Windows audio and end-to-end latency measurements.

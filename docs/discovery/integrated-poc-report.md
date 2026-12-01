# Issue #3 — Integrated Desktop Audio POC

**Status:** Experiments completed; production choices require human review  
**Date:** 2026-12-01

## Executive result

The actual Windows technology combination was exercised: a Tauri 2 shell with native WASAPI capture, faster-whisper local transcription, and an existing local Ollama service. Tauri and WASAPI built and ran together; simultaneous microphone and loopback workers, endpoint selection, status events, stop, and restart were demonstrated. `base` and `small` transcription runs and three schema-constrained Ollama model comparisons were measured.

This is a technical validation spike, not a production application. The audio POC discards samples; transcription benchmarks use one synthetic clip; Ollama prompt quality was not human-rated; and resource contention between live Whisper and Ollama was not measured.

## Scope and isolation

- The Tauri POC is isolated in [`experiments/tauri-audio-poc/`](../../experiments/tauri-audio-poc/).
- Benchmark Python environments, scripts, and WAV fixtures stayed in temporary session validation storage.
- No benchmark dependencies were added to the application or project dependency manifests.
- Audio is discarded by the POC; benchmark fixtures do not contain real interview recordings.
- Existing proposed ADRs were not changed or accepted.

## A. Tauri 2 + WASAPI

### Method

Built an isolated Tauri 2 application using Rust `wasapi` 0.28. It enumerates capture and render endpoints, starts separate microphone and render-loopback workers, emits per-source status events, counts and discards frames, and joins workers on stop. Device selection is available for each source.

### Results

- `cargo check` and `cargo build` succeeded on the host after explicitly selecting the Visual Studio MSVC linker.
- Tauri UI enumerated two microphones and one render endpoint.
- Default Realtek microphone and Realtek render loopback reported running concurrently. The microphone counter advanced; loopback reached **277,920 frames** during a run with system output activity.
- After stop, both sources reported stopped and the Start control was re-enabled.
- Selected the alternate `Microfone (2K Camera)` microphone and started a new session. Its counter reached **566,400 frames**; loopback remained at zero while no playback was confirmed.
- `event.listen not allowed` was resolved by adding `core:event:allow-listen` to the POC capability and rebuilding.
- Status updates now replace one row per source, preventing unbounded log growth.

### Limits

The frame counter proves that WASAPI delivered packets, not that samples were non-silent or intelligible. A local WAV was opened as a playback stimulus, but playback was not independently confirmed; no controlled signal-quality conclusion is claimed. Device removal, privacy denial, permission revocation, stale IDs, and prolonged capture remain untested.

Build and host details: [`audio-validation.md`](audio-validation.md).

## B. Transcription quality and performance

### Method

Compared faster-whisper `base` and `small` on CPU INT8 and CUDA FP16 using one **25.352-second** synthetic Windows speech fixture and its known reference. All runs used English, beam size 1, and VAD. WER is normalized word-level edit distance.

### Results

| Device / compute | Model | Load | Transcription | Total | Process RSS | WER |
|---|---|---:|---:|---:|---:|---:|
| CPU / INT8 | base | 17.695 s | 2.554 s | 20.248 s | 257.4 MB | 0.400 |
| CPU / INT8 | small | 46.894 s | 6.387 s | 53.281 s | 460.8 MB | 0.175 |
| CUDA / FP16 | base | 1.134 s | 1.076 s | 2.210 s | 742.8 MB | 0.525 |
| CUDA / FP16 | small | 1.504 s | 1.528 s | 3.032 s | 747.8 MB | 0.225 |

CPU fallback worked. CUDA worked after temporarily supplying the required cuBLAS/cuDNN libraries; this is a substantial packaging consideration on a 2 GB GPU. `small` improved WER over `base` on this fixture, while CUDA was faster than CPU but had higher WER in the individual runs.

One generated fixture is insufficient to select a production model. No real-time chunking, speaker/accent/noise coverage, or simultaneous Ollama load was evaluated.

Full results and reproduction notes: [`transcription-benchmark.md`](transcription-benchmark.md).

## C. Ollama reasoning and latency

### Method

Sent the same realistic interview-answer request to the existing Ollama service with streaming enabled, a JSON schema (`answer`, `evidence`, `follow_up`), temperature 0.1, and a 192-token generation limit. First-request and follow-up requests were timed; process and GPU resources were sampled.

### Results

| Model | First request TTFC / total | Follow-up TTFC / total | JSON/schema valid |
|---|---:|---:|---|
| `gemma3:1b` | 6.506 / 8.427 s | 1.065 / 3.219 s | Yes |
| `llama3:latest` | 13.193 / 79.570 s | 0.818 / 60.001 s | Yes |
| `qwen2.5-coder:7b` | 7.225 / 70.751 s | 0.698 / 51.011 s | Yes |

`gemma3:1b` was the only tested model meeting the proposed warm target of **TTFC ≤2 s and total ≤8 s** for this concise prompt. The larger models streamed their first content quickly once loaded but took 51–60 seconds to complete. Structured parsing passed, but answer quality and usefulness were not human-rated.

The harness did not explicitly unload models before first requests; its “cold” label is therefore not a guaranteed cold-start measurement. Larger models used roughly 5.6–5.9 GB of Ollama working set and split CPU/GPU execution. Simultaneous Whisper/Ollama contention was not tested.

Full measurements and caveats: [`ollama-benchmark.md`](ollama-benchmark.md).

## Reproducible validation commands

### Native POC

From the repository root in a Visual Studio Developer Command Prompt with Rust installed:

```powershell
cargo check --manifest-path experiments\tauri-audio-poc\Cargo.toml
cargo build --manifest-path experiments\tauri-audio-poc\Cargo.toml
experiments\tauri-audio-poc\target\debug\tauri-audio-poc.exe
```

The host build required selecting the Visual Studio MSVC linker explicitly; details are recorded in [`audio-validation.md`](audio-validation.md).

### faster-whisper

The scripts and fixture were kept outside the repository. With the temporary Python 3.12 environment and CUDA libraries prepared:

```powershell
<validation-venv>\Scripts\python.exe model_size_benchmark.py cpu int8
<validation-venv>\Scripts\python.exe model_size_benchmark.py cuda float16
```

The harness outputs load/transcription/total timing, RSS, WER, recognized text, and GPU samples.

### Ollama

With the existing local service running:

```powershell
<validation-venv>\Scripts\python.exe ollama_stream_benchmark.py
ollama ps
nvidia-smi --query-gpu=memory.used,memory.total,utilization.gpu --format=csv,noheader
```

The Ollama benchmark harness records streamed TTFC, total wall time, token counts, JSON/schema validity, and sampled resources. The first request is not guaranteed to start from an unloaded model.

## Performance and architecture implications

1. **Tauri 2 is now a demonstrated candidate**, not merely an untested proposal. Keep ADR 0001 proposed until failure-path and sustained-device testing pass.
2. **Native audio capture is feasible**, but sample conversion, ring-buffer design, backpressure, transcription integration, and measured end-to-end latency still need design and tests.
3. **Local transcription is feasible** on CPU fallback and CUDA. `small` is promising on this single fixture; GPU DLL packaging and 2 GB VRAM pressure remain material risks.
4. **Ollama is integrable over localhost HTTP**, but response latency varies greatly by model. Apply schema validation, bounded output, error reporting, and a model-quality gate.
5. **Do not assume concurrent GPU work is safe.** The 2 GB GPU and multi-gigabyte CPU working sets motivate a scheduler and measured fallback strategy before enabling simultaneous inference.
6. **Keep privacy choices open.** The POC stores no audio. Any raw-audio/transcript retention or cloud fallback requires explicit human approval.

## Open decisions for review

- Approve or reject Tauri 2 as the production shell.
- Define supported Windows device classes and minimum hardware.
- Approve representative WER, real-time latency, and Ollama response-quality criteria.
- Select the Ollama model and approve the proposed warm TTFC/total targets.
- Choose GPU scheduling and CPU fallback behavior.
- Decide whether any audio/transcript retention or cloud service is permitted.
- Require controlled loopback signal, hot-plug, permission-denial, and sustained-capture tests before production.

Related summary: [`technical-validation-summary.md`](technical-validation-summary.md).

## External technical references

- Tauri 2 architecture: https://v2.tauri.app/concept/architecture/
- WASAPI crate documentation: https://docs.rs/wasapi/latest/wasapi/
- faster-whisper project: https://github.com/SYSTRAN/faster-whisper
- Ollama chat API and structured output: https://docs.ollama.com/api/chat

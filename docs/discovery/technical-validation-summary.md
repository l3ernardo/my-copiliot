# Technical Validation Summary

**Status:** Integrated POC and local AI benchmark completed; production decisions remain open  
**Date:** 2026-12-01

## Decision summary

| Area | Evidence-based result | Confidence / caveat | Recommendation |
|---|---|---|---|
| Tauri 2 + WASAPI | Compiled and ran on Windows 11; endpoint selection, simultaneous workers, live status, stop/restart demonstrated | High for this host and narrow POC; no hot-plug or permission-denial tests | Keep Tauri 2 as the leading shell candidate; retain ADR 0001 as proposed |
| Microphone and loopback | Two microphones and one render endpoint enumerated; counters advanced during capture; loopback delivered nonzero frames during a run with system output activity | Frame count only; no PCM quality/silent-sample validation | Proceed to sustained capture and controlled-signal tests |
| Faster-whisper | `base` and `small` ran on CPU INT8 and CUDA FP16; `small` WER 0.175 CPU / 0.225 CUDA on one 25.352 s synthetic fixture | One generated fixture; not production accuracy evidence | Keep local transcription; require representative quality and live-latency evaluation |
| Ollama | Local schema-constrained streaming calls passed JSON parsing with three models | Prompt quality not human-rated; first request did not enforce guaranteed unload | Keep existing HTTP integration viable; no production model selected |
| Performance | `small` CUDA transcribed fixture audio in 1.528 s; warm Gemma response was 1.065 s TTFC / 3.219 s total | Batch and short-prompt tests, not end-to-end concurrent use | Propose warm Ollama TTFC ≤2 s and total ≤8 s for ≤192 tokens |
| Resource limits | Host has 2 GB GPU; larger Ollama models split CPU/GPU and used roughly 5.6–5.9 GB working set | Measurements are machine/model-version-specific | Add workload scheduling and CPU fallback before production |

## Experiment A — Integrated audio POC

Verified:

- Tauri 2 + Rust `wasapi` 0.28 built with `cargo check` and `cargo build`.
- The UI enumerated two microphones and one render endpoint.
- Microphone and system-loopback workers ran simultaneously.
- The microphone frame counter advanced; the loopback counter reached 277,920 frames during a run with system output activity.
- Selecting `Microfone (2K Camera)` changed the endpoint used by a subsequent capture session; that stream reached 566,400 frames.
- Both streams reported `stopped` after Stop, and a subsequent session started successfully.
- Adding `core:event:allow-listen` fixed the UI event-subscription denial.
- Per-source UI rows now update in place rather than appending on each counter update.

Limitations:

- A controlled audio stimulus was not confirmed end-to-end; the POC counts frames but discards PCM.
- Invalid-device, hot-plug, microphone privacy denial, permission revocation, overflow, and sustained multi-hour capture were not tested.
- Captured audio was not saved or transcribed.

Details: [`audio-validation.md`](audio-validation.md)

## Experiment B — Transcription

| Device / compute | Model | Transcription | Total incl. load | RSS | WER |
|---|---|---:|---:|---:|---:|
| CPU / INT8 | base | 2.554 s | 20.248 s | 257.4 MB | 0.400 |
| CPU / INT8 | small | 6.387 s | 53.281 s | 460.8 MB | 0.175 |
| CUDA / FP16 | base | 1.076 s | 2.210 s | 742.8 MB | 0.525 |
| CUDA / FP16 | small | 1.528 s | 3.032 s | 747.8 MB | 0.225 |

The 25.352-second generated fixture was transcribed faster than real time in all configurations. The CUDA path required temporary cuBLAS/cuDNN libraries; CPU INT8 worked as fallback. Model-load time was much larger for the CPU benchmark. These results do not set a quality floor or establish streaming latency.

Details: [`transcription-benchmark.md`](transcription-benchmark.md)

## Experiment C — Ollama

| Model | First request TTFC / total | Follow-up TTFC / total | Structured JSON |
|---|---:|---:|---|
| `gemma3:1b` | 6.506 / 8.427 s | 1.065 / 3.219 s | Valid |
| `llama3:latest` | 13.193 / 79.570 s | 0.818 / 60.001 s | Valid |
| `qwen2.5-coder:7b` | 7.225 / 70.751 s | 0.698 / 51.011 s | Valid |

The two larger models had high total response latency; all three models passed schema parsing for the tested prompt. The benchmark did not explicitly unload models, so first-request timings are not guaranteed cold starts. Larger models reached approximately 5.6–5.9 GB Ollama working set and used CPU/GPU splits.

Details: [`ollama-benchmark.md`](ollama-benchmark.md)

## Architecture recommendations

1. Keep Tauri 2 + native WASAPI as the leading architecture candidate. The integrated POC now supports this choice, but ADR 0001 remains **proposed** until failure, packaging, device-compatibility, and sustained-capture testing pass.
2. Keep faster-whisper as the local transcription candidate. Use CPU fallback; evaluate `small` on representative recordings before selecting a default model.
3. Keep Ollama integration over its existing local HTTP API, with schema validation and explicit error reporting.
4. Propose warm response targets of TTFC ≤2 s and total ≤8 s for concise answers capped at 192 tokens; obtain human approval and measure on the target workload.
5. Add a GPU scheduler or safe fallback policy. Do not run Whisper and a large Ollama model concurrently on this 2 GB GPU without measuring contention.
6. Preserve the current privacy posture in the POC: discard audio immediately. Raw-audio retention, transcript retention, and any cloud fallback still require explicit approval.

## Open risks and human decisions

- Which Windows device classes and minimum CPU/GPU/RAM are in scope?
- What WER and live partial/final latency are acceptable on real interview speech?
- Should Whisper and Ollama be serialized on GPU, or should one default to CPU?
- Which Ollama model passes a human-reviewed response-quality set?
- Is raw audio or transcript persistence allowed, and for how long?
- Is any cloud transcription or reasoning fallback permitted?
- What device-removal, permission-denial, and recovery behavior is required?
- Should Tauri ADR 0001 be accepted after the next reliability test gate?

## Human approval checklist

- [ ] Approve or reject Tauri 2 as the production shell.
- [ ] Approve target Windows device and resource envelope.
- [ ] Approve transcription quality and latency thresholds.
- [ ] Approve Ollama response-quality and latency criteria.
- [ ] Approve GPU contention/fallback policy.
- [ ] Approve data-retention and cloud-use policy.
- [ ] Review device-error and sustained-capture test results.

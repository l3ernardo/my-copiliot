# ADR 0002: Local-First Transcription

- **Status:** Proposed
- **Date:** 2026-12-01
- **Deciders:** Project owner and technical reviewer

## Context

The assistant may need speech-to-text from microphone and system audio. Audio is sensitive, so local processing is preferred. The Windows benchmark demonstrated faster-whisper `base` and `small` on CPU INT8 and CUDA FP16 using one synthetic clip. Real-world transcription accuracy, streaming latency, and concurrent Ollama/GPU behavior remain unvalidated.

The tested `small` model improved WER over `base` on that fixture, but neither result establishes a production quality threshold.

## Proposed decision

Use faster-whisper as the proposed local transcription provider behind an independently configurable provider boundary. Support CPU execution and optional CUDA execution when validated by the runtime. Keep cloud transcription as a future, explicit opt-in provider; do not implement it in the foundation.

This proposal is **not accepted** until the project owner explicitly reviews and accepts this ADR.

## Rationale

- Local inference can keep audio on-device and operate without a network connection.
- CPU fallback was demonstrated; CUDA acceleration was demonstrated after temporary cuBLAS/cuDNN setup.
- A provider boundary permits later provider replacement without coupling selection to reasoning.
- The evidence supports continued evaluation, not a production model or accuracy claim.

## Alternatives

### faster-whisper

**Benefits:** Local CPU/GPU inference, CTranslate2, VAD and timestamp support.

**Costs:** Python/native-library packaging, CUDA DLL size, resource contention, and model-dependent quality.

**Evidence:** [faster-whisper](https://github.com/SYSTRAN/faster-whisper), [CTranslate2](https://github.com/OpenNMT/CTranslate2), [transcription benchmark](../../discovery/transcription-benchmark.md).

### Whisper.cpp or another local engine

**Benefits:** Potentially simpler native packaging and CPU-focused operation.

**Costs:** Separate accuracy, streaming, and hardware evaluation required.

### Cloud real-time ASR

**Benefits:** Hosted capacity and potential latency/quality advantages.

**Costs:** Sends sensitive audio to a provider, requires explicit consent, credentials, network access, and cost controls.

## Consequences

- No Python runtime, model download, CUDA library, or transcription orchestration is added in the engineering foundation.
- CPU fallback remains a requirement for later implementation.
- Real-world accuracy, streaming latency, model size, and packaged runtime need a representative benchmark before model selection.
- Transcription provider configuration remains independent of reasoning-provider configuration.

## Accepted risk

Real-world transcription accuracy is insufficiently validated for product use. See [accepted risks](../accepted-risks.md); do not claim that the benchmark proves production accuracy.

## Validation and revision criteria

Revise this proposal if a representative held-out speech set fails an approved WER/latency threshold, CUDA packaging is unacceptable, or another provider better satisfies privacy and reliability requirements.

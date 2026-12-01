# ADR 0003: Local Reasoning Provider

- **Status:** Proposed
- **Date:** 2026-12-01
- **Deciders:** Project owner and technical reviewer

## Context

The target Windows environment has an existing Ollama installation. Local API connectivity and schema-constrained streaming requests were demonstrated. `gemma3:1b` had the best measured warm response time among the tested models, but model answers were not human-rated for interview quality. Larger tested models had high total latency and use more system resources.

## Proposed decision

Use the existing local Ollama HTTP API as the proposed initial reasoning provider. Keep reasoning-provider configuration independent from transcription-provider configuration. Treat `gemma3:1b` as **provisional**, not an approved product model. Cloud reasoning providers are optional future integrations and must require explicit user opt-in.

This proposal is **not accepted** until the project owner explicitly reviews and accepts this ADR.

## Rationale

- Reuses the existing local inference service without embedding another model server.
- Local requests can keep transcript context on the device.
- Streaming and structured-output API support were demonstrated, but response quality still requires human review.
- Provider and model selection must remain revisable as MVP evidence is gathered.

## Alternatives

### Existing Ollama service

**Benefits:** Local API, reuses installed runtime and models, streaming and schema support.

**Costs:** External process dependency, model availability/quality variance, slow larger-model completion, and CPU/GPU contention.

**Evidence:** [Ollama chat API](https://docs.ollama.com/api/chat), [Ollama benchmark](../../discovery/ollama-benchmark.md).

### Future cloud reasoning provider

**Benefits:** May provide additional model capacity.

**Costs:** Sends transcript context off-device, with credential, privacy, cost, network, and consent obligations. Not part of this foundation.

### Embedded model runtime

**Benefits:** Application-owned model lifecycle.

**Costs:** Package size, GPU/runtime duplication, and model update complexity.

## Consequences

- The foundation adds no Ollama client, prompt generation, model downloads, or cloud credentials.
- Later work must validate outputs and surface malformed responses and provider errors explicitly.
- No automatic cloud fallback may transmit interview information.
- GPU scheduling with transcription is not proven.

## Accepted risks

`gemma3:1b` is provisional; answer quality is not approved. Concurrent Whisper/Ollama resource contention is untested. See [accepted risks](../accepted-risks.md).

## Validation and revision criteria

Revisit this proposal if Ollama reliability, human-rated response quality, or agreed latency targets fail, or if privacy requirements reject local transcript prompting.

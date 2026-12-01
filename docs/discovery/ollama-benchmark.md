# Ollama Integration and Reasoning Benchmark

**Status:** Local API and streaming benchmark demonstrated  
**Date:** 2026-12-01

## Result

The existing local Ollama service accepted streaming chat requests with a JSON schema, returned responses that parsed as schema-valid JSON for all three tested models, and exposed timing/resource behavior under the host's constrained GPU.

Only `gemma3:1b` met the proposed warm response target of 2 seconds to first content and 8 seconds total for this short, at-most-192-token answer. `llama3:latest` and `qwen2.5-coder:7b` had high total latency despite sub-second warm first-content latency. None of these measurements establishes reasoning quality or production suitability.

## Environment and prompt

- Ollama 0.18.2 at `http://127.0.0.1:11434`
- NVIDIA GeForce MX570 A, 2,048 MiB reported VRAM
- Existing models: `gemma3:1b`, `llama3:latest`, `qwen2.5-coder:7b`, `qwen2.5-coder-32k:latest`, and `nomic-embed-text:latest`
- Structured output schema required `answer`, `evidence`, and `follow_up`
- Prompt asked for a concise, evidence-based interview answer about improving an 800 ms p95 search endpoint to 250 ms with a cache, without inventing details
- Temperature 0.1; `num_predict` 192; API streaming enabled

## Streaming measurements

Time-to-first-content (TTFC) measures the first non-empty streamed content, not request dispatch or model load completion.

| Model | First request TTFC | First request total | Follow-up TTFC | Follow-up total | JSON/schema valid |
|---|---:|---:|---:|---:|---|
| `gemma3:1b` | 6.506 s | 8.427 s | 1.065 s | 3.219 s | Yes |
| `llama3:latest` | 13.193 s | 79.570 s | 0.818 s | 60.001 s | Yes |
| `qwen2.5-coder:7b` | 7.225 s | 70.751 s | 0.698 s | 51.011 s | Yes |

The benchmark labels these sequential requests “cold” and “warm”, but it did not explicitly unload each model before the first request. The first-request timings must therefore not be treated as guaranteed cold-start measurements.

## Resource observations

- `gemma3:1b` ran entirely on GPU in the observed `ollama ps` snapshot.
- The larger models were split between CPU and GPU; the earlier `llama3:latest` observation showed an 81% CPU / 19% GPU split.
- Larger-model Ollama working sets peaked around 5.6–5.9 GB in the streaming benchmark.
- Reported GPU memory was around 1,265 MB during larger-model runs; total GPU readings include other clients and are not precise per-model VRAM.
- Whisper and Ollama can contend for the same 2 GB GPU. Simultaneous inference was not measured in this benchmark.

## Structured output and quality

Schema-constrained API requests returned JSON that parsed and included the required keys for these test runs. This validates the API mechanism, not the truthfulness, helpfulness, or consistency of the content. The earlier unconstrained `gemma3:1b` smoke test returned Markdown-fenced JSON, illustrating why callers must validate output even when prompts request JSON.

Production integration should validate keys and types, bound context and response length, and surface parse/model errors rather than silently accepting malformed content. Model choice needs a human-reviewed prompt-quality test set.

## Reproduction

The local temporary benchmark harness sends the three models the same schema-constrained streaming request and samples Ollama process memory and NVIDIA utilization/memory:

```powershell
<validation-venv>\Scripts\python.exe ollama_stream_benchmark.py
ollama ps
nvidia-smi --query-gpu=memory.used,memory.total,utilization.gpu --format=csv,noheader
```

The harness records TTFC, total response wall time, token counts, JSON/schema validity, and sampled resources. Requests are served locally; no cloud API is used.

## Latency target proposal

For a concise answer capped at 192 generated tokens, propose for human approval:

- Warm TTFC: **at most 2 seconds**
- Warm total response: **at most 8 seconds**
- Cold/first-use TTFC: **at most 8 seconds** (candidate only; cold state needs a deterministic test)

The Gemma measurements meet the warm target in this prompt; the two larger models do not meet the total-response objective. This is a proposed user-experience target, not an accepted product requirement.

## Architecture impact

Using the existing Ollama HTTP API remains feasible. Keep model selection configurable for experiments, validate response schema, and do not assume installed models are production-suitable. A default model, privacy policy, and GPU contention policy require human approval.

Reference: https://docs.ollama.com/api/chat

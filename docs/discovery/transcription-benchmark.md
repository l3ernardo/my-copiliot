# Faster-Whisper Transcription Benchmark

**Status:** Experimental result; not a production-quality acceptance test  
**Date:** 2026-12-01

## Result

The `base` and `small` faster-whisper models both ran on the Windows host using CPU fallback and NVIDIA CUDA. On the single synthetic fixture, `small` reduced word error rate (WER) compared with `base`; GPU transcription was faster, while CPU transcription had slightly lower measured WER in this one sample.

`small` on CUDA transcribed a 25.352-second fixture in 1.528 seconds (0.060 real-time factor, excluding model load) with 0.225 WER. This is promising for local processing but is not evidence of production accuracy: only one generated fixture was evaluated.

## Environment and fixture

- Windows 11 Pro, AMD64
- Python 3.12
- faster-whisper 1.2.1; CTranslate2 4.9.1; PyAV 15.1.0
- CPU INT8 and CUDA FP16
- NVIDIA GeForce MX570 A, 2,048 MiB reported VRAM; NVIDIA driver 610.60
- 31.7 GB system RAM
- One 25.352-second synthetic Windows speech WAV with a known reference transcript
- Beam size 1, English language, VAD enabled

The fixture is a generated interview-related passage, not a real interview recording. WER uses a simple lowercase alphanumeric word tokenizer and standard Levenshtein edits.

## Measurements

| Device / compute | Model | Model load | Transcription | Total | Process RSS | WER | Real-time factor |
|---|---|---:|---:|---:|---:|---:|---:|
| CPU / INT8 | base | 17.695 s | 2.554 s | 20.248 s | 257.4 MB | 0.400 | 0.101 |
| CPU / INT8 | small | 46.894 s | 6.387 s | 53.281 s | 460.8 MB | 0.175 | 0.252 |
| CUDA / FP16 | base | 1.134 s | 1.076 s | 2.210 s | 742.8 MB | 0.525 | 0.042 |
| CUDA / FP16 | small | 1.504 s | 1.528 s | 3.032 s | 747.8 MB | 0.225 | 0.060 |

The total includes loading and transcription. Process RSS is not GPU VRAM. GPU utilization and total device memory were sampled using `nvidia-smi`; those system-wide readings can include other GPU clients and are not attributable solely to Whisper.

## Quality interpretation

- `small` improved WER over `base` on CPU (0.175 vs. 0.400) and CUDA (0.225 vs. 0.525).
- CUDA reduced transcription time substantially on this fixture, but did not improve WER in these individual runs.
- Technical words, numbers, and phrase endings remain error-prone; no model is approved for production.
- One synthetic reference and one decode per configuration are not representative of speaker variation, accents, noise, overlap, or real interview speech.
- These are batch results, not streaming partial-result latency or end-to-end delay from WASAPI capture.

## CPU fallback and GPU setup

CPU INT8 succeeded without CUDA and is the portability fallback. CUDA FP16 worked after the temporary benchmark environment supplied cuBLAS and cuDNN libraries. The initial CUDA attempt failed because `cublas64_12.dll` was unavailable. The temporary NVIDIA package setup downloaded approximately 1.3 GB of wheel content, which is a packaging and update risk.

On the 2 GB GPU, Whisper must share a constrained device with Ollama. A GPU scheduling policy or CPU fallback is needed when both are active. The reported process RSS does not estimate GPU memory use.

## Reproduction

The benchmark harness and fixture were kept in the session's temporary validation area, not added as application dependencies:

```powershell
<validation-venv>\Scripts\python.exe model_size_benchmark.py cpu int8
<validation-venv>\Scripts\python.exe model_size_benchmark.py cuda float16
```

The harness loads `base` and `small` in sequence and emits JSON containing load/transcription/total time, RSS, WER, detected language, GPU samples, and recognized text. The CUDA run requires the temporary CTranslate2-compatible CUDA libraries described above.

## Architecture impact

Local faster-whisper remains feasible, with CPU fallback and CUDA acceleration both demonstrated. `small` is a better quality candidate than `base` for this fixture; approval still requires a representative held-out speech set, measurable WER/latency thresholds, streaming tests, and concurrent Ollama load. No production model or GPU policy is selected by this benchmark.

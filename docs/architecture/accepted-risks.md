# Accepted Technical Risks

**Status:** Accepted for the initial engineering foundation by the project owner  
**Date:** 2026-12-01

These risks are explicitly accepted to proceed with a minimal engineering foundation. Acceptance is not evidence that a capability is production-ready, and it does not waive the validation gates below.

| Risk                                                                                      | Current evidence                                                                                                                                                                                                                     | Handling and review gate                                                                                                                  |
| ----------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------- |
| Real-world transcription accuracy has not been sufficiently validated.                    | `base` and `small` were benchmarked on one synthetic fixture only; see [transcription benchmark](../discovery/transcription-benchmark.md).                                                                                           | Do not claim production accuracy or approve a default model until a representative, held-out speech set meets a human-approved threshold. |
| Concurrent Whisper and Ollama GPU resource contention remains untested.                   | Both workloads were measured separately on a host with 2 GB VRAM; see [technical validation summary](../discovery/technical-validation-summary.md).                                                                                  | Do not assume safe concurrency. Measure simultaneous use and define GPU scheduling/CPU fallback before enabling it.                       |
| Audio device hot-plug and error handling require additional validation.                   | The Tauri POC demonstrated endpoint enumeration, simultaneous capture, selection, stop, and restart on this host; hot-plug and permission-denial behavior were not tested. See [audio validation](../discovery/audio-validation.md). | Validate unplug/replug, stale devices, permission denial/revocation, and recovery across supported Windows device classes.                |
| `gemma3:1b` is a provisional local reasoning model.                                       | Local schema-constrained API calls and latency were measured; answer quality was not human-rated. See [Ollama benchmark](../discovery/ollama-benchmark.md).                                                                          | Keep the model choice provisional until a human-reviewed quality set and approved latency target pass.                                    |
| Architecture decisions may need revision as MVP implementation produces further evidence. | ADRs 0001–0005 remain Proposed; the evidence is limited to discovery and an isolated POC.                                                                                                                                            | Revisit relevant ADRs when evidence or requirements change. Do not treat this register as blanket acceptance of any ADR.                  |

## Out of scope / not accepted by this register

- Permission to store raw audio or transcripts.
- Permission to send interview data to cloud providers.
- Approval of production model quality, latency, or supported hardware.
- Acceptance of any proposed ADR.
- Waiver of security, privacy, or human-consent requirements.

# Windows Audio Capture Validation

**Status:** Integrated Tauri/WASAPI proof of concept demonstrated  
**Date:** 2026-12-01

## Result

**Feasibility:** Microphone input and Windows system-audio loopback were both captured through WASAPI in an isolated Tauri 2 application on this Windows 11 host. The POC starts both streams concurrently, reports status in the UI, supports selecting endpoints, and stops and restarts the workers.

This validates the technology combination on this host. It does not validate production reliability, persistence, transcription integration, audio quality, or other Windows device classes. The POC discards captured PCM immediately.

## Verified host and endpoints

- Windows 11 Pro, AMD64
- Microphones: `Microfone (Realtek(R) Audio)` and `Microfone (2K Camera)`
- Render endpoint: `Altofalantes (Realtek(R) Audio)`
- The Tauri UI enumerated 3 capture-capable endpoints: 2 microphones and 1 render endpoint.

## Experiments and results

| Test | Result | Evidence |
|---|---|---|
| Rust/WASAPI build | Passed | `cargo check` and `cargo build` completed for the isolated Tauri 2 POC |
| Device enumeration | Passed | UI listed both microphones and the Realtek render endpoint |
| Default microphone + loopback | Passed | Both workers reported `running`; microphone counter advanced; loopback counter reached 277,920 frames during a run with system output activity |
| Alternate microphone selection | Passed | Selected `Microfone (2K Camera)`; its worker reported `running` and reached 566,400 frames |
| Idle loopback | Expected idle observation | With no confirmed playback stimulus, loopback remained at 0 frames |
| Stop lifecycle | Passed | Both workers reported `stopped`; Start was re-enabled |
| Restart after selection change | Passed | Both workers started again with the selected camera microphone and Realtek loopback endpoint |
| Tauri event updates | Passed after permission fix | UI received live status updates without the earlier `event.listen not allowed` error |

The loopback counter demonstrates that the stream delivered frames while system output was active. A short local WAV was opened during the test, but its playback state was not independently confirmed; do not treat it as a controlled audio-quality measurement. The POC only counts frames and does not inspect or store their sample values.

## Implementation and reproduction

The isolated implementation is in [`experiments/tauri-audio-poc/`](../../experiments/tauri-audio-poc/). It uses Tauri 2, the `wasapi` Rust crate, one worker per source, and a shared stop signal. Each worker initializes COM as MTA, opens its selected endpoint, initializes a shared-mode capture stream, and discards PCM packets after counting frames.

Build prerequisites on this host were Rust 1.100.1, Visual Studio Build Tools 2022 17.14.45, and WebView2. Cargo initially selected Git's `link.exe`; the build succeeded after the Visual Studio environment was initialized and the MSVC linker was set explicitly.

Reproduction from the repository root in a Visual Studio Developer Command Prompt:

```powershell
cargo check --manifest-path experiments\tauri-audio-poc\Cargo.toml
cargo build --manifest-path experiments\tauri-audio-poc\Cargo.toml
experiments\tauri-audio-poc\target\debug\tauri-audio-poc.exe
```

The capability file grants `core:event:allow-listen`, which is required for the UI's status subscription. Status rows are updated in place rather than appended for every frame-count change.

The earlier isolated SoundCard probe also confirmed host-level endpoint access independently of Tauri:

| Test | Result |
|---|---|
| Default microphone, 1 second | 48,000 x 2 samples |
| Default speaker loopback, 1 second | 48,000 x 2 samples |
| Simultaneous capture, 0.5 seconds | 24,000 x 2 samples per source |

Temporary probes and their environment remained outside the application tree.

## Error handling and lifecycle

The POC surfaces endpoint enumeration, open, initialization, packet-read, and stream-start errors as per-source `error` statuses. Worker termination is joined on stop and application shutdown. The implementation also detects missing selections and refuses to start without both endpoint IDs.

**Not forced during this experiment:** invalid/stale endpoint IDs, device removal during capture, microphone privacy denial, permission revocation, buffer overflow, and worker panic. Device-error handling is implemented as an observable status path, but those failure cases still require targeted tests.

## Verified facts versus assumptions

### Verified

- Tauri 2 and Rust `wasapi` 0.28 compiled and ran on this Windows 11 machine.
- Microphone and render-loopback streams can run concurrently in this POC.
- Endpoint selection changes the microphone used by a subsequent session.
- Stop and restart work in the tested lifecycle.

### Assumptions / unverified

- Other Windows builds, Bluetooth, USB, virtual, and enterprise-managed devices will behave similarly.
- Production audio can be resampled, framed, and delivered to a transcription engine without loss or unacceptable latency.
- Device hot-plug and privacy-permission transitions will recover cleanly.
- The frame-count observations establish stream activity only; they do not prove non-silent samples, intelligibility, or quality.

## Architecture impact

Tauri 2 + native WASAPI is now **validated for a narrow host-specific capture POC**, replacing the previous “not compiled or proven” status. It is a justified candidate for the desktop shell, but ADR 0001 remains proposed until device-failure testing, sustained capture, transcription integration, packaging, and privacy review are complete.

References:

- Tauri Windows architecture: https://v2.tauri.app/concept/architecture/
- `wasapi` crate: https://crates.io/crates/wasapi
- WASAPI loopback capture guidance in the crate: https://docs.rs/wasapi/latest/wasapi/

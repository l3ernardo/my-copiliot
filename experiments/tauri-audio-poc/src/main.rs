use serde::Serialize;
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};
use tauri::{Emitter, State};
use wasapi::{
    DeviceEnumerator, Direction, StreamMode, initialize_mta,
};

#[derive(Clone, Serialize)]
struct AudioDevice {
    id: String,
    name: String,
    kind: String,
}

#[derive(Clone, Serialize)]
struct CaptureStatus {
    source: String,
    state: String,
    message: Option<String>,
    frames: Option<u64>,
}

struct CaptureSession {
    stop: Arc<AtomicBool>,
    workers: Vec<JoinHandle<()>>,
}

impl Drop for CaptureSession {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        for worker in self.workers.drain(..) {
            if worker.join().is_err() {
                eprintln!("A capture worker panicked during shutdown.");
            }
        }
    }
}

#[derive(Default)]
struct AppState {
    session: Mutex<Option<CaptureSession>>,
    statuses: Arc<Mutex<Vec<CaptureStatus>>>,
}

fn emit_status(
    app: &tauri::AppHandle,
    statuses: &Arc<Mutex<Vec<CaptureStatus>>>,
    source: &str,
    state: &str,
    message: Option<String>,
    frames: Option<u64>,
) {
    let status = CaptureStatus {
        source: source.to_string(),
        state: state.to_string(),
        message,
        frames,
    };
    match statuses.lock() {
        Ok(mut entries) => {
            if let Some(existing) = entries.iter_mut().find(|entry| entry.source == source) {
                *existing = status.clone();
            } else {
                entries.push(status.clone());
            }
        }
        Err(error) => eprintln!("Could not update {source} capture status: {error}"),
    }

    if let Err(error) = app.emit("capture-status", status) {
        eprintln!("Could not publish {source} capture status: {error}");
    }
}

#[tauri::command]
fn list_audio_devices() -> Result<Vec<AudioDevice>, String> {
    thread::Builder::new()
        .name("wasapi-device-enumeration".to_string())
        .spawn(enumerate_audio_devices)
        .map_err(|error| error.to_string())?
        .join()
        .map_err(|_| "The audio device enumeration worker panicked.".to_string())?
}

fn enumerate_audio_devices() -> Result<Vec<AudioDevice>, String> {
    initialize_mta()
        .ok()
        .map_err(|error| error.to_string())?;
    let enumerator = DeviceEnumerator::new().map_err(|error| error.to_string())?;
    let mut devices = Vec::new();

    for (direction, kind) in [
        (Direction::Capture, "microphone"),
        (Direction::Render, "loopback"),
    ] {
        let collection = enumerator
            .get_device_collection(direction)
            .map_err(|error| error.to_string())?;
        let count = collection
            .get_nbr_devices()
            .map_err(|error| error.to_string())?;
        for index in 0..count {
            let device = collection
                .get_device_at_index(index)
                .map_err(|error| error.to_string())?;
            devices.push(AudioDevice {
                id: device.get_id().map_err(|error| error.to_string())?,
                name: device
                    .get_friendlyname()
                    .map_err(|error| error.to_string())?,
                kind: kind.to_string(),
            });
        }
    }

    Ok(devices)
}

fn capture_worker(
    app: tauri::AppHandle,
    stop: Arc<AtomicBool>,
    statuses: Arc<Mutex<Vec<CaptureStatus>>>,
    source: &'static str,
    device_id: String,
    loopback: bool,
) {
    let result = capture_stream(&app, &stop, &statuses, source, &device_id, loopback);
    match result {
        Ok(()) => emit_status(&app, &statuses, source, "stopped", None, None),
        Err(error) => emit_status(&app, &statuses, source, "error", Some(error), None),
    }
}

fn capture_stream(
    app: &tauri::AppHandle,
    stop: &AtomicBool,
    statuses: &Arc<Mutex<Vec<CaptureStatus>>>,
    source: &str,
    device_id: &str,
    loopback: bool,
) -> Result<(), String> {
    emit_status(
        app,
        statuses,
        source,
        "initializing",
        Some("Initializing WASAPI worker.".to_string()),
        None,
    );
    initialize_mta()
        .ok()
        .map_err(|error| error.to_string())?;
    let enumerator = DeviceEnumerator::new().map_err(|error| error.to_string())?;
    let device = enumerator
        .get_device(device_id)
        .map_err(|error| error.to_string())?;
    emit_status(
        app,
        statuses,
        source,
        "initializing",
        Some("Audio endpoint opened.".to_string()),
        None,
    );
    let mut audio_client = device
        .get_iaudioclient()
        .map_err(|error| error.to_string())?;
    let format = audio_client
        .get_mixformat()
        .map_err(|error| error.to_string())?;
    let block_align = format.get_blockalign() as usize;
    let (_, minimum_period) = audio_client
        .get_device_period()
        .map_err(|error| error.to_string())?;
    let stream_direction = Direction::Capture;
    let mode = StreamMode::PollingShared {
        autoconvert: true,
        buffer_duration_hns: minimum_period,
    };

    audio_client
        .initialize_client(&format, stream_direction, mode, None)
        .map_err(|error| error.to_string())?;
    let capture = audio_client
        .get_audiocaptureclient()
        .map_err(|error| error.to_string())?;
    audio_client
        .start_stream()
        .map_err(|error| error.to_string())?;
    emit_status(
        app,
        statuses,
        source,
        "running",
        Some(if loopback {
            "Capturing rendered system audio; PCM is discarded.".to_string()
        } else {
            "Capturing microphone audio; PCM is discarded.".to_string()
        }),
        Some(0),
    );

    let mut frames_total = 0u64;
    let mut last_update = Instant::now();
    while !stop.load(Ordering::Relaxed) {
        match capture
            .get_next_packet_size()
            .map_err(|error| error.to_string())?
        {
            Some(frames) => {
                let mut packet = vec![0u8; frames as usize * block_align];
                capture
                    .read_from_device(&mut packet)
                    .map_err(|error| error.to_string())?;
                frames_total += frames as u64;
            }
            None => thread::sleep(Duration::from_millis(8)),
        }

        if last_update.elapsed() >= Duration::from_secs(1) {
            emit_status(app, statuses, source, "running", None, Some(frames_total));
            last_update = Instant::now();
        }
    }

    audio_client
        .stop_stream()
        .map_err(|error| error.to_string())?;
    Ok(())
}

#[tauri::command]
fn start_capture(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    microphone_id: String,
    loopback_id: String,
) -> Result<(), String> {
    if microphone_id.is_empty() || loopback_id.is_empty() {
        return Err("Select both a microphone and a system audio output.".to_string());
    }
    let mut session = state
        .session
        .lock()
        .map_err(|_| "Capture session state is unavailable.".to_string())?;
    if session.is_some() {
        return Err("Capture is already active.".to_string());
    }

    let stop = Arc::new(AtomicBool::new(false));
    {
        let mut statuses = state
            .statuses
            .lock()
            .map_err(|_| "Capture status state is unavailable.".to_string())?;
        statuses.clear();
        statuses.push(CaptureStatus {
            source: "microphone".to_string(),
            state: "starting".to_string(),
            message: None,
            frames: None,
        });
        statuses.push(CaptureStatus {
            source: "loopback".to_string(),
            state: "starting".to_string(),
            message: None,
            frames: None,
        });
    }

    let mic_stop = Arc::clone(&stop);
    let mic_statuses = Arc::clone(&state.statuses);
    let mic_app = app.clone();
    let mic_worker = thread::Builder::new()
        .name("wasapi-microphone".to_string())
        .spawn(move || {
            capture_worker(
                mic_app,
                mic_stop,
                mic_statuses,
                "microphone",
                microphone_id,
                false,
            );
        })
        .map_err(|error| error.to_string())?;

    let loop_stop = Arc::clone(&stop);
    let loop_statuses = Arc::clone(&state.statuses);
    let loop_app = app.clone();
    let loop_worker = match thread::Builder::new()
        .name("wasapi-loopback".to_string())
        .spawn(move || {
            capture_worker(
                loop_app,
                loop_stop,
                loop_statuses,
                "loopback",
                loopback_id,
                true,
            );
        }) {
        Ok(worker) => worker,
        Err(error) => {
            stop.store(true, Ordering::Relaxed);
            let _ = mic_worker.join();
            return Err(error.to_string());
        }
    };

    *session = Some(CaptureSession {
        stop,
        workers: vec![mic_worker, loop_worker],
    });
    Ok(())
}

#[tauri::command]
fn get_capture_status(state: State<'_, AppState>) -> Result<Vec<CaptureStatus>, String> {
    state
        .statuses
        .lock()
        .map(|statuses| statuses.clone())
        .map_err(|_| "Capture status state is unavailable.".to_string())
}

#[tauri::command]
fn stop_capture(state: State<'_, AppState>) -> Result<(), String> {
    let session = state
        .session
        .lock()
        .map_err(|_| "Capture session state is unavailable.".to_string())?
        .take();
    if let Some(mut session) = session {
        session.stop.store(true, Ordering::Relaxed);
        let mut panicked = false;
        for worker in session.workers.drain(..) {
            if worker.join().is_err() {
                panicked = true;
            }
        }
        if panicked {
            return Err("A capture worker terminated unexpectedly.".to_string());
        }
    }
    Ok(())
}

fn main() {
    tauri::Builder::default()
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            list_audio_devices,
            start_capture,
            get_capture_status,
            stop_capture
        ])
        .run(tauri::generate_context!())
        .expect("Tauri application failed");
}

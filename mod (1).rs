use rodio::{Decoder, OutputStream, Sink};
use serde::Serialize;
use std::fs::{self, File};
use std::io::{BufReader, Cursor};
use std::path::PathBuf;
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::State;

enum AudioCmd {
    PlayFile { path: PathBuf, generation: u64 },
    PlayBytes { bytes: Vec<u8>, generation: u64 },
    Pause,
    Resume,
    Stop,
    SetVolume(f32),
    SeekMs(u64),
}

#[derive(Clone, Serialize, Default)]
pub struct AudioStatus {
    pub is_playing: bool,
    pub position_ms: u64,
    pub has_track: bool,
    pub track_ended: bool,
    pub generation: u64,
}

#[derive(Serialize)]
pub struct LocalTrackDto {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub duration_ms: u64,
    pub local_path: String,
}

pub struct AudioEngine {
    tx: Sender<AudioCmd>,
    status: Arc<Mutex<AudioStatus>>,
}

impl AudioEngine {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel::<AudioCmd>();
        let status = Arc::new(Mutex::new(AudioStatus::default()));
        let status_bg = Arc::clone(&status);

        std::thread::Builder::new()
            .name("soundlite-audio".to_string())
            .spawn(move || {
                let Ok((_stream, stream_handle)) = OutputStream::try_default() else {
                    tracing::error!("Failed to open default audio output device");
                    return;
                };
                let mut current_sink: Option<Sink> = None;
                let mut current_volume: f32 = 0.8;
                let mut active_gen: u64 = 0;

                loop {
                    let is_actively_playing = current_sink
                        .as_ref()
                        .map(|s| !s.is_paused() && !s.empty())
                        .unwrap_or(false);

                    let cmd = if is_actively_playing {
                        if let Some(sink) = current_sink.as_ref() {
                            if let Ok(mut st) = status_bg.lock() {
                                st.position_ms = sink.get_pos().as_millis() as u64;
                                st.is_playing = true;
                                st.has_track = true;
                                st.track_ended = false;
                                st.generation = active_gen;
                            }
                        }
                        rx.recv_timeout(Duration::from_millis(250)).ok()
                    } else {
                        if let Some(sink) = current_sink.as_ref() {
                            let ended = sink.empty();
                            if let Ok(mut st) = status_bg.lock() {
                                if ended && st.has_track && st.is_playing {
                                    st.is_playing = false;
                                    st.track_ended = true;
                                } else if sink.is_paused() {
                                    st.is_playing = false;
                                }
                                st.generation = active_gen;
                            }
                        }
                        rx.recv().ok()
                    };

                    let Some(cmd) = cmd else {
                        continue;
                    };

                    match cmd {
                        AudioCmd::PlayFile { path, generation } => {
                            if let Some(old) = current_sink.take() {
                                old.stop();
                            }
                            active_gen = generation;
                            if let Ok(file) = File::open(&path) {
                                if let Ok(source) = Decoder::new(BufReader::new(file)) {
                                    if let Ok(sink) = Sink::try_new(&stream_handle) {
                                        sink.set_volume(current_volume);
                                        sink.append(source);
                                        sink.play();
                                        current_sink = Some(sink);
                                        if let Ok(mut st) = status_bg.lock() {
                                            st.is_playing = true;
                                            st.has_track = true;
                                            st.track_ended = false;
                                            st.position_ms = 0;
                                            st.generation = active_gen;
                                        }
                                    }
                                }
                            }
                        }
                        AudioCmd::PlayBytes { bytes, generation } => {
                            if let Some(old) = current_sink.take() {
                                old.stop();
                            }
                            active_gen = generation;
                            let cursor = Cursor::new(bytes);
                            if let Ok(source) = Decoder::new(cursor) {
                                if let Ok(sink) = Sink::try_new(&stream_handle) {
                                    sink.set_volume(current_volume);
                                    sink.append(source);
                                    sink.play();
                                    current_sink = Some(sink);
                                    if let Ok(mut st) = status_bg.lock() {
                                        st.is_playing = true;
                                        st.has_track = true;
                                        st.track_ended = false;
                                        st.position_ms = 0;
                                        st.generation = active_gen;
                                    }
                                }
                            }
                        }
                        AudioCmd::Pause => {
                            if let Some(sink) = current_sink.as_ref() {
                                sink.pause();
                                if let Ok(mut st) = status_bg.lock() {
                                    st.is_playing = false;
                                    st.track_ended = false;
                                }
                            }
                        }
                        AudioCmd::Resume => {
                            if let Some(sink) = current_sink.as_ref() {
                                sink.play();
                                if let Ok(mut st) = status_bg.lock() {
                                    st.is_playing = true;
                                    st.track_ended = false;
                                }
                            }
                        }
                        AudioCmd::Stop => {
                            if let Some(sink) = current_sink.take() {
                                sink.stop();
                            }
                            if let Ok(mut st) = status_bg.lock() {
                                st.is_playing = false;
                                st.has_track = false;
                                st.track_ended = false;
                                st.position_ms = 0;
                            }
                        }
                        AudioCmd::SetVolume(vol) => {
                            current_volume = vol.clamp(0.0, 1.0);
                            if let Some(sink) = current_sink.as_ref() {
                                sink.set_volume(current_volume);
                            }
                        }
                        AudioCmd::SeekMs(ms) => {
                            if let Some(sink) = current_sink.as_ref() {
                                let _ = sink.try_seek(Duration::from_millis(ms));
                                if let Ok(mut st) = status_bg.lock() {
                                    st.position_ms = ms;
                                    st.track_ended = false;
                                }
                            }
                        }
                    }
                }
            })
            .expect("Failed to spawn audio thread");

        Self { tx, status }
    }

    pub fn play_bytes(&self, bytes: Vec<u8>, generation: u64) -> Result<(), String> {
        self.tx
            .send(AudioCmd::PlayBytes { bytes, generation })
            .map_err(|e| e.to_string())
    }

    pub fn stop_immediately(&self) {
        let _ = self.tx.send(AudioCmd::Stop);
    }
}

#[tauri::command]
pub fn audio_play_local(
    engine: State<'_, AudioEngine>,
    path: String,
    generation: u64,
) -> Result<(), String> {
    engine
        .tx
        .send(AudioCmd::PlayFile {
            path: PathBuf::from(path),
            generation,
        })
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn audio_pause(engine: State<'_, AudioEngine>) -> Result<(), String> {
    engine.tx.send(AudioCmd::Pause).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn audio_resume(engine: State<'_, AudioEngine>) -> Result<(), String> {
    engine.tx.send(AudioCmd::Resume).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn audio_stop(engine: State<'_, AudioEngine>) -> Result<(), String> {
    engine.tx.send(AudioCmd::Stop).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn audio_set_volume(engine: State<'_, AudioEngine>, volume: f32) -> Result<(), String> {
    engine
        .tx
        .send(AudioCmd::SetVolume(volume))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn audio_seek(engine: State<'_, AudioEngine>, position_ms: u64) -> Result<(), String> {
    engine
        .tx
        .send(AudioCmd::SeekMs(position_ms))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn audio_get_status(engine: State<'_, AudioEngine>) -> Result<AudioStatus, String> {
    let st = engine.status.lock().map_err(|e| e.to_string())?;
    Ok(st.clone())
}

#[tauri::command]
pub fn scan_local_audio_dir(dir_path: String) -> Result<Vec<LocalTrackDto>, String> {
    let path = PathBuf::from(&dir_path);
    if !path.is_dir() {
        return Err("Указанный путь не является папкой".to_string());
    }
    let mut tracks = Vec::new();
    let entries = fs::read_dir(&path).map_err(|e| e.to_string())?;
    for entry in entries.flatten() {
        let p = entry.path();
        if !p.is_file() {
            continue;
        }
        let ext = p
            .extension()
            .and_then(|s| s.to_str())
            .map(|s| s.to_ascii_lowercase())
            .unwrap_or_default();
        if matches!(ext.as_str(), "mp3" | "flac" | "wav" | "ogg" | "m4a") {
            let file_name = p
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Unknown Track")
                .to_string();
            let full = p.to_string_lossy().to_string();
            tracks.push(LocalTrackDto {
                id: format!("local:{}", full),
                title: file_name,
                artist: "Локальный файл".to_string(),
                duration_ms: 0,
                local_path: full,
            });
        }
    }
    Ok(tracks)
}

//! Windows media overlay (SMTC) and keyboard media keys.
//!
//! Windows sends the play/pause, next and previous keys to the active SMTC
//! session, so registering one is enough for the keyboard to drive Ecco.
//! Button presses are forwarded to the frontend (`media://control`), which owns
//! the queue logic; the frontend sends back the title, cover and play state.

// Outside Windows these fields aren't used yet.
#![cfg_attr(not(windows), allow(dead_code))]

use serde::Deserialize;

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct NowPlaying {
    pub title: String,
    pub artist: String,
    pub album: String,
    /// Cover key when called, absolute path once resolved.
    pub cover: Option<String>,
    pub duration: f64,
}

pub enum Msg {
    Track(NowPlaying),
    State { playing: bool, position: f64 },
    Clear,
}

pub struct Media {
    tx: Option<std::sync::mpsc::Sender<Msg>>,
}

impl Media {
    pub fn send(&self, m: Msg) {
        if let Some(tx) = &self.tx {
            let _ = tx.send(m);
        }
    }
}

#[cfg(windows)]
pub fn spawn(app: &tauri::AppHandle) -> Media {
    use std::time::Duration;
    use souvlaki::{MediaControlEvent, MediaControls, MediaMetadata, MediaPlayback, MediaPosition, PlatformConfig, SeekDirection};
    use tauri::{Emitter, Manager};

    let Some(hwnd) = app
        .get_webview_window("main")
        .and_then(|w| w.hwnd().ok())
        .map(|h| h.0 as usize)
    else {
        return Media { tx: None };
    };

    let (tx, rx) = std::sync::mpsc::channel::<Msg>();
    let app = app.clone();
    std::thread::Builder::new()
        .name("media".into())
        .spawn(move || {
            let config = PlatformConfig {
                display_name: "Ecco",
                dbus_name: "ecco",
                hwnd: Some(hwnd as *mut std::ffi::c_void),
            };
            let mut controls = match MediaControls::new(config) {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("SMTC indisponible : {e}");
                    return;
                }
            };
            let emitter = app.clone();
            let attached = controls.attach(move |ev| {
                let (action, value) = match ev {
                    MediaControlEvent::Play => ("play", 0.0),
                    MediaControlEvent::Pause => ("pause", 0.0),
                    MediaControlEvent::Toggle => ("toggle", 0.0),
                    MediaControlEvent::Next => ("next", 0.0),
                    MediaControlEvent::Previous => ("previous", 0.0),
                    MediaControlEvent::Stop => ("stop", 0.0),
                    MediaControlEvent::Seek(SeekDirection::Forward) => ("seekBy", 10.0),
                    MediaControlEvent::Seek(SeekDirection::Backward) => ("seekBy", -10.0),
                    MediaControlEvent::SeekBy(SeekDirection::Forward, d) => ("seekBy", d.as_secs_f64()),
                    MediaControlEvent::SeekBy(SeekDirection::Backward, d) => ("seekBy", -d.as_secs_f64()),
                    MediaControlEvent::SetPosition(MediaPosition(p)) => ("seek", p.as_secs_f64()),
                    _ => return,
                };
                let _ = emitter.emit("media://control", serde_json::json!({ "action": action, "value": value }));
            });
            if let Err(e) = attached {
                eprintln!("SMTC indisponible : {e}");
                return;
            }

            let mut has_track = false;
            for msg in rx {
                let res = match msg {
                    Msg::Track(t) => {
                        has_track = true;
                        let cover = t
                            .cover
                            .map(std::path::PathBuf::from)
                            .filter(|p| p.exists())
                            .map(|p| format!("file://{}", p.display()));
                        controls.set_metadata(MediaMetadata {
                            title: Some(&t.title),
                            artist: Some(&t.artist),
                            album: Some(&t.album),
                            cover_url: cover.as_deref(),
                            duration: (t.duration > 0.0).then(|| Duration::from_secs_f64(t.duration)),
                        })
                    }
                    Msg::State { playing, position } if has_track => {
                        let progress = Some(MediaPosition(Duration::from_secs_f64(position.max(0.0))));
                        controls.set_playback(if playing {
                            MediaPlayback::Playing { progress }
                        } else {
                            MediaPlayback::Paused { progress }
                        })
                    }
                    Msg::State { .. } => Ok(()),
                    Msg::Clear => {
                        has_track = false;
                        controls.set_playback(MediaPlayback::Stopped)
                    }
                };
                if let Err(e) = res {
                    eprintln!("SMTC : {e}");
                }
            }
        })
        .ok();
    Media { tx: Some(tx) }
}

/// Nothing to hook up outside Windows for now.
#[cfg(not(windows))]
pub fn spawn(_app: &tauri::AppHandle) -> Media {
    Media { tx: None }
}

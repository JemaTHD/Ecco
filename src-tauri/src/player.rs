//! Audio engine.
//!
//! A single long-lived `Engine` source sits in the rodio mixer and owns the decoders.
//! Every track is converted to the output format up front, so the engine can jump from
//! one track to the next on the very next sample: that's what makes playback gapless.
//! The control thread opens files and talks to the UI; the engine only ever does DSP.

use std::fs::File;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::time::Duration;

use rodio::source::UniformSourceIterator;
use rodio::{ChannelCount, Decoder, OutputStreamBuilder, SampleRate, Source};
use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::eq::{EqSettings, Equalizer};

/// How long before the end of a track the next one gets opened.
const PRELOAD_SECS: f64 = 12.0;
/// Pause/resume fade, in seconds. Short enough to feel instant, long enough not to click.
const FADE_SECS: f32 = 0.008;
/// The engine checks its inbox every this many frames (~5 ms at 48 kHz).
const POLL_FRAMES: u32 = 256;

pub enum Cmd {
    Load { path: PathBuf, id: i64, autoplay: bool, start: f64, next: Option<(PathBuf, i64)> },
    /// The track to chain after the current one (`None` = stop at the end).
    Next(Option<(PathBuf, i64)>),
    Play,
    Pause,
    Toggle,
    Seek(f64),
    Volume(f32),
    Eq(EqSettings),
    Stop,
}

enum Msg {
    Cmd(Cmd),
    /// The engine moved on to the preloaded track without a gap.
    Advanced(i64),
    /// The track ended and nothing was queued after it.
    Ended(i64),
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct Status {
    id: Option<i64>,
    playing: bool,
    position: f64,
    duration: f64,
}

pub struct Player {
    tx: Sender<Msg>,
}

impl Player {
    pub fn send(&self, c: Cmd) {
        let _ = self.tx.send(Msg::Cmd(c));
    }
}

type Stream = UniformSourceIterator<Decoder<std::io::BufReader<File>>>;

struct Track {
    id: i64,
    duration: f64,
    src: Stream,
}

/// Opens and probes a file on the control thread, so the audio thread never waits on the disk
/// for it. Returns the track and the position it actually starts from.
fn open(path: &PathBuf, id: i64, start: f64, channels: ChannelCount, rate: SampleRate) -> Result<(Track, f64), String> {
    let file = File::open(path).map_err(|e| e.to_string())?;
    let dec = Decoder::try_from(file).map_err(|e| e.to_string())?;
    let duration = dec.total_duration().map(|d| d.as_secs_f64()).unwrap_or(0.0);
    let mut src = UniformSourceIterator::new(dec, channels, rate);
    let start = if start > 0.0 && src.try_seek(Duration::from_secs_f64(start)).is_ok() { start } else { 0.0 };
    Ok((Track { id, duration, src }, start))
}

enum ToEngine {
    Load { track: Track, start: f64, play: bool },
    Next(Option<Track>),
    Play,
    Pause,
    Seek(f64),
    Volume(f32),
    Eq(EqSettings),
    Stop,
}

/// What the engine publishes for the control thread. Written every poll, read every tick.
#[derive(Default)]
struct Shared {
    id: AtomicI64,
    playing: AtomicBool,
    position: AtomicU64,
    duration: AtomicU64,
}

impl Shared {
    fn current(&self) -> Option<i64> {
        Some(self.id.load(Ordering::Relaxed)).filter(|&id| id >= 0)
    }
    fn position(&self) -> f64 {
        f64::from_bits(self.position.load(Ordering::Relaxed))
    }
    fn duration(&self) -> f64 {
        f64::from_bits(self.duration.load(Ordering::Relaxed))
    }
}

struct Engine {
    inbox: Receiver<ToEngine>,
    events: Sender<Msg>,
    shared: Arc<Shared>,
    channels: usize,
    rate: f64,

    current: Option<Track>,
    next: Option<Track>,
    /// Seconds into the track where `frames` started counting (after a load or a seek).
    base: f64,
    frames: u64,

    want_play: bool,
    fade: f32,
    fade_step: f32,
    volume: f32,
    eq: Equalizer,

    channel: usize,
    until_poll: u32,
}

impl Engine {
    fn new(inbox: Receiver<ToEngine>, events: Sender<Msg>, shared: Arc<Shared>, channels: ChannelCount, rate: SampleRate) -> Self {
        shared.id.store(-1, Ordering::Relaxed);
        Self {
            inbox,
            events,
            shared,
            channels: channels.max(1) as usize,
            rate: rate as f64,
            current: None,
            next: None,
            base: 0.0,
            frames: 0,
            want_play: false,
            fade: 0.0,
            fade_step: 1.0 / (FADE_SECS * rate as f32).max(1.0),
            volume: 0.8,
            eq: Equalizer::new(rate, channels),
            channel: 0,
            until_poll: 0,
        }
    }

    fn poll(&mut self) {
        while let Ok(msg) = self.inbox.try_recv() {
            match msg {
                ToEngine::Load { track, start, play } => {
                    self.start(track, start);
                    self.next = None;
                    self.want_play = play;
                    // A fresh track starts at full level instead of fading in from the last one.
                    if !play {
                        self.fade = 0.0;
                    }
                }
                ToEngine::Next(t) => self.next = t,
                ToEngine::Play => self.want_play = self.current.is_some(),
                ToEngine::Pause => self.want_play = false,
                ToEngine::Seek(t) => {
                    if let Some(cur) = self.current.as_mut() {
                        let t = t.max(0.0);
                        if cur.src.try_seek(Duration::from_secs_f64(t)).is_ok() {
                            self.base = t;
                            self.frames = 0;
                            self.eq.reset();
                        }
                    }
                }
                ToEngine::Volume(v) => self.volume = v.clamp(0.0, 1.0),
                ToEngine::Eq(s) => self.eq.set(&s),
                ToEngine::Stop => {
                    self.current = None;
                    self.next = None;
                    self.want_play = false;
                    self.fade = 0.0;
                }
            }
        }
        self.publish();
    }

    fn start(&mut self, track: Track, base: f64) {
        self.base = base;
        self.frames = 0;
        self.eq.reset();
        self.current = Some(track);
    }

    fn publish(&self) {
        let s = &self.shared;
        let (id, dur) = self.current.as_ref().map(|t| (t.id, t.duration)).unwrap_or((-1, 0.0));
        let pos = self.base + self.frames as f64 / self.rate;
        s.id.store(id, Ordering::Relaxed);
        s.duration.store(dur.to_bits(), Ordering::Relaxed);
        s.position.store(pos.to_bits(), Ordering::Relaxed);
        s.playing.store(self.want_play && self.current.is_some(), Ordering::Relaxed);
    }

    /// Pulls one sample from the current track, rolling over to the next one when it runs out.
    fn pull(&mut self) -> f32 {
        loop {
            let Some(cur) = self.current.as_mut() else { return 0.0 };
            if let Some(x) = cur.src.next() {
                return x;
            }
            let finished = cur.id;
            // A track that ends mid-frame would shift the channels of the next one: pad it.
            if self.channel != 0 {
                return 0.0;
            }
            match self.next.take() {
                Some(next) => {
                    self.start(next, 0.0);
                    let id = self.current.as_ref().map(|t| t.id).unwrap_or(finished);
                    let _ = self.events.send(Msg::Advanced(id));
                }
                None => {
                    self.current = None;
                    self.want_play = false;
                    self.fade = 0.0;
                    let _ = self.events.send(Msg::Ended(finished));
                    self.publish();
                    return 0.0;
                }
            }
        }
    }
}

impl Iterator for Engine {
    type Item = f32;

    #[inline]
    fn next(&mut self) -> Option<f32> {
        if self.channel == 0 {
            if self.until_poll == 0 {
                self.until_poll = POLL_FRAMES;
                self.poll();
            }
            self.until_poll -= 1;
            let target = if self.want_play { 1.0 } else { 0.0 };
            if self.fade < target {
                self.fade = (self.fade + self.fade_step).min(1.0);
            } else if self.fade > target {
                self.fade = (self.fade - self.fade_step).max(0.0);
            }
        }

        let ch = self.channel;
        self.channel += 1;
        if self.channel == self.channels {
            self.channel = 0;
        }

        // Fully paused: hold the decoder where it is and output silence.
        if self.fade == 0.0 && !self.want_play {
            return Some(0.0);
        }
        let x = self.pull();
        if ch == self.channels - 1 && self.current.is_some() {
            self.frames += 1;
        }
        let y = self.eq.process(x, ch) * self.volume * self.fade;
        Some(y.clamp(-1.0, 1.0))
    }
}

impl Source for Engine {
    fn current_span_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> ChannelCount {
        self.channels as ChannelCount
    }
    fn sample_rate(&self) -> SampleRate {
        self.rate as SampleRate
    }
    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

pub fn spawn(app: AppHandle) -> Player {
    let (tx, rx) = channel::<Msg>();
    let events = tx.clone();
    std::thread::Builder::new()
        .name("audio".into())
        .spawn(move || {
            let Ok(mut stream) = OutputStreamBuilder::open_default_stream() else {
                let _ = app.emit("player://error", crate::i18n::t("no_output", &[]));
                return;
            };
            stream.log_on_drop(false);
            let channels = stream.config().channel_count();
            let rate = stream.config().sample_rate();

            let shared = Arc::new(Shared::default());
            let (to_engine, inbox) = channel::<ToEngine>();
            stream.mixer().add(Engine::new(inbox, events, shared.clone(), channels, rate));
            let send = |m: ToEngine| {
                let _ = to_engine.send(m);
            };

            // The track the UI wants after the current one, and the one actually handed to the engine.
            let mut wanted: Option<(PathBuf, i64)> = None;
            let mut handed: Option<i64> = None;
            let mut paused = true;

            loop {
                let playing = shared.playing.load(Ordering::Relaxed);
                // Only wake up every 250 ms while something is playing.
                let wait = if playing { Duration::from_millis(250) } else { Duration::from_secs(3600) };
                match rx.recv_timeout(wait) {
                    Ok(Msg::Cmd(cmd)) => match cmd {
                        Cmd::Load { path, id, autoplay, start, next } => {
                            wanted = next;
                            handed = None;
                            paused = !autoplay;
                            match open(&path, id, start, channels, rate) {
                                Ok((track, start)) => send(ToEngine::Load { track, start, play: autoplay }),
                                Err(e) => {
                                    send(ToEngine::Stop);
                                    let _ = app.emit("player://error", crate::i18n::t("cant_play", &[("e", &e.to_string())]));
                                    // Skip it so the queue keeps going.
                                    let _ = app.emit("player://ended", id);
                                }
                            }
                        }
                        Cmd::Next(next) => {
                            let id = next.as_ref().map(|n| n.1);
                            if handed.is_some() && handed != id {
                                send(ToEngine::Next(None));
                                handed = None;
                            }
                            wanted = next;
                        }
                        Cmd::Play => {
                            paused = false;
                            send(ToEngine::Play);
                        }
                        Cmd::Pause => {
                            paused = true;
                            send(ToEngine::Pause);
                        }
                        Cmd::Toggle => {
                            paused = !paused;
                            send(if paused { ToEngine::Pause } else { ToEngine::Play });
                        }
                        Cmd::Seek(t) => send(ToEngine::Seek(t)),
                        Cmd::Volume(v) => send(ToEngine::Volume(v)),
                        Cmd::Eq(s) => send(ToEngine::Eq(s)),
                        Cmd::Stop => {
                            wanted = None;
                            handed = None;
                            paused = true;
                            send(ToEngine::Stop);
                        }
                    },
                    Ok(Msg::Advanced(id)) => {
                        wanted = None;
                        handed = None;
                        let _ = app.emit("player://advanced", id);
                    }
                    Ok(Msg::Ended(id)) => {
                        paused = true;
                        let _ = app.emit("player://ended", id);
                    }
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => break,
                }

                // Give the engine a short moment to apply the command before reporting.
                std::thread::sleep(Duration::from_millis(10));
                let id = shared.current();
                let (pos, dur) = (shared.position(), shared.duration());

                // Open the next track a few seconds before it's needed.
                if let (Some((path, next_id)), Some(_)) = (&wanted, id) {
                    let near_end = dur <= 0.0 || dur - pos < PRELOAD_SECS;
                    if handed != Some(*next_id) && near_end {
                        handed = Some(*next_id);
                        if let Ok((track, _)) = open(path, *next_id, 0.0, channels, rate) {
                            send(ToEngine::Next(Some(track)));
                        }
                    }
                }

                let _ = app.emit(
                    "player://status",
                    Status { id, playing: shared.playing.load(Ordering::Relaxed), position: pos, duration: dur },
                );
            }
        })
        .expect("audio thread");
    Player { tx }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 44100;

    /// Writes a mono 16-bit WAV holding `frames` copies of `value`.
    fn wav(name: &str, value: i16, frames: u32) -> PathBuf {
        let path = std::env::temp_dir().join(format!("ecco-test-{}-{name}.wav", std::process::id()));
        let data = frames * 2;
        let mut b = Vec::with_capacity(44 + data as usize);
        b.extend_from_slice(b"RIFF");
        b.extend_from_slice(&(36 + data).to_le_bytes());
        b.extend_from_slice(b"WAVEfmt ");
        b.extend_from_slice(&16u32.to_le_bytes());
        b.extend_from_slice(&1u16.to_le_bytes()); // PCM
        b.extend_from_slice(&1u16.to_le_bytes()); // mono
        b.extend_from_slice(&RATE.to_le_bytes());
        b.extend_from_slice(&(RATE * 2).to_le_bytes());
        b.extend_from_slice(&2u16.to_le_bytes());
        b.extend_from_slice(&16u16.to_le_bytes());
        b.extend_from_slice(b"data");
        b.extend_from_slice(&data.to_le_bytes());
        for _ in 0..frames {
            b.extend_from_slice(&value.to_le_bytes());
        }
        std::fs::write(&path, b).unwrap();
        path
    }

    fn engine() -> (Engine, Sender<ToEngine>, Receiver<Msg>) {
        let (to_engine, inbox) = channel();
        let (events, from_engine) = channel();
        let mut e = Engine::new(inbox, events, Arc::new(Shared::default()), 1, RATE);
        e.volume = 1.0;
        (e, to_engine, from_engine)
    }

    #[test]
    fn chains_tracks_without_a_gap() {
        let (a, b) = (wav("a", 16000, 4410), wav("b", -16000, 4410));
        let (mut e, tx, events) = engine();
        let (ta, _) = open(&a, 1, 0.0, 1, RATE).unwrap();
        let (tb, _) = open(&b, 2, 0.0, 1, RATE).unwrap();
        tx.send(ToEngine::Load { track: ta, start: 0.0, play: true }).unwrap();
        tx.send(ToEngine::Next(Some(tb))).unwrap();

        let out: Vec<f32> = e.by_ref().take(8820).collect();
        let fade = (FADE_SECS * RATE as f32) as usize + 2;
        assert!(out[fade..].iter().all(|x| x.abs() > 0.4), "silence between tracks");
        assert!(out[4409] > 0.0 && out[4410] < 0.0, "B must start right after A");
        assert!(matches!(events.try_recv(), Ok(Msg::Advanced(2))));

        // B runs out with nothing after it: the engine reports the end and goes quiet.
        let tail: Vec<f32> = e.by_ref().take(300).collect();
        assert!(tail.iter().all(|&x| x == 0.0));
        assert!(matches!(events.try_recv(), Ok(Msg::Ended(2))));
        let _ = (std::fs::remove_file(a), std::fs::remove_file(b));
    }

    #[test]
    fn pause_holds_position() {
        let a = wav("p", 16000, 44100);
        let (mut e, tx, _events) = engine();
        let (ta, _) = open(&a, 7, 0.0, 1, RATE).unwrap();
        tx.send(ToEngine::Load { track: ta, start: 0.0, play: true }).unwrap();
        e.by_ref().take(4410).for_each(drop);
        tx.send(ToEngine::Pause).unwrap();
        e.by_ref().take(4410).for_each(drop);
        let paused_at = e.base + e.frames as f64 / e.rate;
        e.by_ref().take(4410).for_each(drop);
        assert_eq!(paused_at, e.base + e.frames as f64 / e.rate);
        assert!(e.by_ref().take(100).all(|x| x == 0.0));
        assert!((paused_at - 0.1).abs() < 0.02, "{paused_at}");
        let _ = std::fs::remove_file(a);
    }

    #[test]
    fn seek_on_open() {
        let a = wav("s", 1000, 44100);
        let (_, start) = open(&a, 1, 0.5, 1, RATE).unwrap();
        assert_eq!(start, 0.5);
        let _ = std::fs::remove_file(a);
    }
}

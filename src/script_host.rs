//! The visualizer script runs on a thread of its own, so a slow or stuck
//! script never freezes the window. The app sends it messages (a new
//! source, a setting, a frame to draw) through [`ScriptHost`], and reads
//! back finished frames and a [`ScriptStatus`] snapshot (error, settings,
//! controls, log, ...) the script thread publishes after each one. While a
//! frame takes long, the app keeps showing the last one, says the script
//! is busy, and can stop it ([`ScriptHost::stop`]).
//!
//! A Lua state can't move between threads, so the `LuaVisualizer` is
//! created on the script thread and stays there. Headless runs
//! (`headless.rs`) don't need any of this and use it directly.

use std::panic::{self, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use eframe::egui;

use crate::engine::EngineView;
use crate::live::LiveCommand;
use crate::lua_visualizer::{
    self, Action, Binding, DebugSnapshot, LogEntry, LuaVisualizer, OPAQUE_BLACK, PerfSummary,
    PlaybackRequest, RecordingTake, ScriptOptions, SongTags, StateRequest, StateSnapshot, SettingDescriptor, SettingValue, SettingsPreset, Transport,
};
use crate::midi_notes::NoteList;
use crate::visualizer::{CursorRequest, NotesSnapshot, StereoFrame, Visualizer, VisualizerInput};

/// How long the watchdog lets a script's code run in the app: longer than
/// in headless runs, as the app stays responsive meanwhile and the busy
/// notice offers to stop it sooner.
pub const APP_WATCHDOG_LIMIT: Duration = Duration::from_secs(10);

/// How long a script can be busy before the app says so. A script busy
/// this long is also stopped first by anything that replaces it (another
/// script, an edit, a restart).
pub const BUSY_NOTICE_AFTER: Duration = Duration::from_secs(1);

/// How often the script's variables are read while the Debug window shows
/// them, at most.
const STATE_EVERY: Duration = Duration::from_millis(250);

/// One frame for the script to draw.
pub struct FrameRequest {
    pub width: usize,
    pub height: usize,
    /// A buffer to draw into (an old frame's), to save allocating one.
    pub pixels: Vec<u32>,
    pub samples: Vec<StereoFrame>,
    pub notes: NotesSnapshot,
    pub playback: EngineView,
    pub input: VisualizerInput,
    pub transport: Transport,
    /// Seconds per frame for DT and TIME instead of the wall clock
    /// (recording).
    pub timestep: Option<f64>,
    /// Wake the app when it's drawn (it's to be shown, not just streamed).
    pub wake: bool,
}

/// A frame the script drew.
pub struct FrameDone {
    pub width: usize,
    pub height: usize,
    /// `0xAARRGGBB`, not premultiplied: opaque unless the script's frames
    /// are see-through (`script_options`).
    pub pixels: Vec<u32>,
    /// The same, ready for a texture: converted here, on the script
    /// thread, not on the app's.
    pub image: egui::ColorImage,
    /// The audio it was given, handed back (for recording).
    pub samples: Vec<StereoFrame>,
    pub effects: Effects,
}

impl FrameDone {
    fn new(width: usize, height: usize, pixels: Vec<u32>, samples: Vec<StereoFrame>, effects: Effects) -> Self {
        let colors = pixels
            .iter()
            .map(|&p| egui::Color32::from_rgba_unmultiplied((p >> 16) as u8, (p >> 8) as u8, p as u8, (p >> 24) as u8))
            .collect();
        let image = egui::ColorImage::new([width, height], colors);
        Self { width, height, pixels, image, samples, effects }
    }
}

/// What the script asked the app to do while drawing a frame.
#[derive(Default)]
pub struct Effects {
    pub channel_requests: Vec<(u8, bool)>,
    pub live_commands: Vec<LiveCommand>,
    pub playback_requests: Vec<PlaybackRequest>,
}

/// What the app shows of the running script, as of the last thing it did.
#[derive(Clone, Default)]
pub struct ScriptStatus {
    pub running: bool,
    pub error: Option<String>,
    pub settings: Vec<SettingDescriptor>,
    pub presets: Vec<SettingsPreset>,
    pub actions: Vec<Action>,
    pub perf: PerfSummary,
    pub debug: Option<DebugSnapshot>,
    pub log: Vec<LogEntry>,
    pub options: ScriptOptions,
    pub cursor: CursorRequest,
    pub channel_colors: crate::lua_visualizer::ChannelColors,
}

enum Message {
    Load { path: Option<PathBuf>, source: String },
    SetSource { source: String, save_error: Option<String> },
    Restart,
    Rename { new_name: String, reply: Sender<Result<PathBuf, String>> },
    SetSong { path: PathBuf, id: String, notes: Arc<NoteList>, tags: SongTags },
    SetArt { path: PathBuf, art: Option<Arc<crate::album_art::ScriptArt>> },
    SetAppLog(bool),
    SetRecording(bool, Option<RecordingTake>),
    SetStreaming(bool),
    SetTheme(Box<crate::theme::Theme>),
    SetSongDetails(Option<crate::script_song::SongDetails>),
    SetLyrics(crate::script_lyrics::ScriptLyrics),
    SetUpNext(Vec<crate::script_queue::UpNextSong>),
    /// Read the script's variables now and then, as far as the request
    /// opens them (the Debug window shows them), or stop (`None`).
    WatchState(Option<StateRequest>),
    SetSetting { key: String, value: SettingValue },
    SetActionBindings { index: usize, bindings: Vec<Binding> },
    ClearLog,
    Frame(Box<FrameRequest>),
}

/// Between the threads: the status, and how long the script's been busy.
#[derive(Default)]
struct Shared {
    status: ScriptStatus,
    /// When the script thread started what it's doing now (drawing a
    /// frame, loading a script); `None` while it waits for the next thing.
    busy_since: Option<Instant>,
    /// The script's variables, while they're watched.
    state: Option<StateSnapshot>,
    /// Setting and binding edits sent but not handled yet. Until they are,
    /// the script thread's snapshots predate them, so publishing keeps the
    /// app's copy of settings and actions (which already shows them):
    /// otherwise a frame drawn in between puts the old value back, and a
    /// text setting loses the letters typed meanwhile (#427).
    edits_in_flight: usize,
}

/// The way to the script thread, shared by the app's side and the frame
/// pipe; emptied on shutdown, which is what ends the thread.
type Messages = Arc<Mutex<Option<Sender<Message>>>>;

/// The app's side: owns the script thread and controls it (loading,
/// settings, what it reads back). Its frames go through a [`FramePipe`],
/// handed to whatever draws the visualizer.
pub struct ScriptHost {
    messages: Messages,
    shared: Arc<Mutex<Shared>>,
    /// Stops the script's code running now (`LuaVisualizer::stop_flag`).
    stop: Arc<AtomicBool>,
    /// Set on the way out: the script thread skips whatever's still queued.
    quit: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
    /// The running script's file. The app is the one that sets it, so its
    /// copy is always current.
    path: Option<PathBuf>,
    /// The frame side, until it's taken (`take_pipe`).
    pipe: Option<FramePipe>,
    /// The "copy script logs to the app log" preference, as last sent.
    app_log: bool,
    /// Whether a recording is running, and the take, as last sent.
    recording: (bool, Option<RecordingTake>),
    streaming: bool,
    /// The app's theme, as last sent.
    theme: Option<crate::theme::Theme>,
    /// What the library knows of the song, as last sent.
    song_details: Option<crate::script_song::SongDetails>,
    /// What of the script's variables is being watched, as last sent.
    watching_state: Option<StateRequest>,
}

fn lock(shared: &Mutex<Shared>) -> MutexGuard<'_, Shared> {
    shared.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

impl ScriptHost {
    /// Start the script thread, running `source` (from `path`).
    pub fn spawn(source: String, path: Option<PathBuf>, sample_rate: u32) -> Self {
        Self::spawn_with_watchdog(source, path, sample_rate, APP_WATCHDOG_LIMIT)
    }

    fn spawn_with_watchdog(source: String, path: Option<PathBuf>, sample_rate: u32, limit: Duration) -> Self {
        let (message_tx, message_rx) = mpsc::channel();
        let (frame_tx, frame_rx) = mpsc::channel();
        let (stop_tx, stop_rx) = mpsc::channel();
        let shared: Arc<Mutex<Shared>> = Arc::default();
        let quit: Arc<AtomicBool> = Arc::default();
        let repaint: Arc<OnceLock<egui::Context>> = Arc::default();
        let worker = Worker {
            messages: message_rx,
            frames: frame_tx,
            shared: Arc::clone(&shared),
            quit: Arc::clone(&quit),
            repaint: Arc::clone(&repaint),
            log_seen: None,
            watch_state: None,
            state_taken: None,
        };
        let first_path = path.clone();
        // A big stack: deeply recursive script code (and the Rust it calls
        // into) runs here now, not on the main thread.
        let thread = std::thread::Builder::new()
            .name("script".into())
            .stack_size(16 << 20)
            .spawn(move || {
                lock(&worker.shared).busy_since = Some(Instant::now());
                let visualizer = LuaVisualizer::with_watchdog(source, first_path, sample_rate, limit);
                let _ = stop_tx.send(visualizer.stop_flag());
                worker.run(visualizer);
            })
            .expect("couldn't start the script thread");
        // The stop flag is the visualizer's own, handed over as soon as
        // it's made (before its script's top level runs).
        let stop = stop_rx.recv().unwrap_or_default();
        let messages: Messages = Arc::new(Mutex::new(Some(message_tx)));
        let pipe = FramePipe {
            messages: Arc::clone(&messages),
            frames: frame_rx,
            shared: Arc::clone(&shared),
            repaint: Arc::clone(&repaint),
            in_flight: false,
        };
        Self {
            messages,
            shared,
            stop,
            quit,
            thread: Some(thread),
            path,
            pipe: Some(pipe),
            app_log: false,
            recording: (false, None),
            streaming: false,
            theme: None,
            song_details: None,
            watching_state: None,
        }
    }

    fn send(&self, message: Message) {
        send(&self.messages, message);
    }

    /// The frame side, for whatever draws the visualizer. Once.
    pub fn take_pipe(&mut self) -> FramePipe {
        self.pipe.take().expect("the frame pipe was taken already")
    }

    /// Something is about to replace the running script: stop it first if
    /// it's been busy for a while, rather than wait for it.
    fn stop_if_stuck(&self) {
        if self.busy_for().is_some_and(|busy| busy >= BUSY_NOTICE_AFTER) {
            self.stop();
        }
    }

    // --- what the app reads -----------------------------------------------

    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    fn status(&self) -> MutexGuard<'_, Shared> {
        lock(&self.shared)
    }

    pub fn is_running(&self) -> bool {
        self.status().status.running
    }

    pub fn error(&self) -> Option<String> {
        self.status().status.error.clone()
    }

    pub fn settings(&self) -> Vec<SettingDescriptor> {
        self.status().status.settings.clone()
    }

    /// The presets the script offers (`settings_preset`).
    pub fn presets(&self) -> Vec<SettingsPreset> {
        self.status().status.presets.clone()
    }

    pub fn actions(&self) -> Vec<Action> {
        self.status().status.actions.clone()
    }

    pub fn perf_summary(&self) -> PerfSummary {
        self.status().status.perf
    }

    pub fn debug_snapshot(&self) -> Option<DebugSnapshot> {
        self.status().status.debug.clone()
    }

    /// Have the script thread read the script's variables a few times a
    /// second, as far as `request` opens them (`state_snapshot`), or stop
    /// (`None`). Sent on a change.
    pub fn watch_state(&mut self, request: Option<&StateRequest>) {
        if request != self.watching_state.as_ref() {
            self.watching_state = request.cloned();
            self.send(Message::WatchState(request.cloned()));
        }
    }

    /// The script's variables as last read, while watched.
    pub fn state_snapshot(&self) -> Option<StateSnapshot> {
        self.status().state.clone()
    }

    pub fn log_entries(&self) -> Vec<LogEntry> {
        self.status().status.log.clone()
    }

    pub fn options(&self) -> ScriptOptions {
        self.status().status.options
    }

    pub fn channel_colors(&self) -> crate::lua_visualizer::ChannelColors {
        self.status().status.channel_colors
    }

    /// How long the script has been busy with what it's doing now, if it
    /// is (a frame, or loading).
    pub fn busy_for(&self) -> Option<Duration> {
        self.status().busy_since.map(|since| since.elapsed())
    }

    // --- what the app asks for ----------------------------------------------

    /// Stop the script's code running now, as the watchdog would: it stays
    /// stopped until it's changed or restarted.
    pub fn stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }

    /// Run another script (`source`, from `path`).
    pub fn load(&mut self, path: Option<PathBuf>, source: String) {
        self.stop_if_stuck();
        self.path = path.clone();
        self.send(Message::Load { path, source });
    }

    /// Apply new source for the running script, already written to its
    /// file (`save_error`: how that went).
    pub fn set_source(&mut self, source: String, save_error: Option<String>) {
        self.stop_if_stuck();
        self.send(Message::SetSource { source, save_error });
    }

    /// Start the running script over. False if nothing is running.
    pub fn restart(&mut self) -> bool {
        if !self.is_running() {
            return false;
        }
        self.stop_if_stuck();
        self.send(Message::Restart);
        true
    }

    /// Rename the running script's file (and its sidecars), once its
    /// unsaved data is written out. The answer arrives on the receiver;
    /// call `renamed` with the new path when it's a success.
    pub fn rename(&self, new_name: String) -> Receiver<Result<PathBuf, String>> {
        let (reply, answer) = mpsc::channel();
        self.send(Message::Rename { new_name, reply });
        answer
    }

    /// The running script's file is now `path` (`rename` succeeded).
    pub fn renamed(&mut self, path: PathBuf) {
        self.path = Some(path);
    }

    /// The song now playing: its file, id, notes and tags.
    pub fn set_song(&self, path: PathBuf, id: String, notes: Arc<NoteList>, tags: SongTags) {
        self.send(Message::SetSong { path, id, notes, tags });
    }

    /// The art of the song at `path`, once read (`album_art()`).
    pub fn set_art(&self, path: PathBuf, art: Option<Arc<crate::album_art::ScriptArt>>) {
        self.send(Message::SetArt { path, art });
    }

    /// The "copy script logs to the app log" preference (sent on a change).
    pub fn set_app_log(&mut self, on: bool) {
        if on != self.app_log {
            self.app_log = on;
            self.send(Message::SetAppLog(on));
        }
    }

    /// Whether the visualizer is being recorded, and the recording it's
    /// part of (sent on a change).
    pub fn set_recording(&mut self, recording: bool, take: Option<RecordingTake>) {
        if (recording, take) != self.recording {
            self.recording = (recording, take);
            self.send(Message::SetRecording(recording, take));
        }
    }

    /// Whether the visualizer's pictures are going out through the local API
    /// (sent on a change).
    pub fn set_streaming(&mut self, streaming: bool) {
        if streaming != self.streaming {
            self.streaming = streaming;
            self.send(Message::SetStreaming(streaming));
        }
    }

    /// What the library knows of the playing song, for `song_details()`
    /// (sent on a change).
    pub fn set_song_details(&mut self, details: Option<crate::script_song::SongDetails>) {
        if details != self.song_details {
            self.song_details = details.clone();
            self.send(Message::SetSongDetails(details));
        }
    }

    /// The playing song's lyrics and their offset, for `lyrics()` (the
    /// app sends them when they change).
    pub fn set_lyrics(&self, lyrics: crate::script_lyrics::ScriptLyrics) {
        self.send(Message::SetLyrics(lyrics));
    }

    /// What plays after the song playing, for `up_next()` (the app
    /// sends it when it changes).
    pub fn set_up_next(&self, songs: Vec<crate::script_queue::UpNextSong>) {
        self.send(Message::SetUpNext(songs));
    }

    /// The app's theme, for `theme()` (sent on a change).
    pub fn set_theme(&mut self, theme: crate::theme::Theme) {
        if self.theme.as_ref() != Some(&theme) {
            self.theme = Some(theme.clone());
            self.send(Message::SetTheme(Box::new(theme)));
        }
    }

    /// A value changed in the Settings window (saved to the script's sidecar).
    pub fn set_setting(&self, key: String, value: SettingValue) {
        // Shown right away, not a frame later, so the widget doesn't jump.
        {
            let mut shared = self.status();
            shared.edits_in_flight += 1;
            if let Some(d) = shared.status.settings.iter_mut().find(|d| d.key == key) {
                d.value = value.clone();
            }
        }
        self.send(Message::SetSetting { key, value });
    }

    /// Rebind action `index` (from `actions()`), and save it.
    pub fn set_action_bindings(&self, index: usize, bindings: Vec<Binding>) {
        {
            let mut shared = self.status();
            shared.edits_in_flight += 1;
            if let Some(action) = shared.status.actions.get_mut(index) {
                action.bindings = bindings.clone();
            }
        }
        self.send(Message::SetActionBindings { index, bindings });
    }

    pub fn clear_log(&self) {
        self.status().status.log.clear();
        self.send(Message::ClearLog);
    }

    /// Stop the script thread, saving the script's data, and wait for it.
    pub fn shutdown(&mut self) {
        self.quit.store(true, Ordering::Relaxed);
        self.stop();
        if let Ok(mut messages) = self.messages.lock() {
            *messages = None;
        }
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn send(messages: &Messages, message: Message) {
    if let Ok(messages) = messages.lock()
        && let Some(messages) = messages.as_ref()
    {
        let _ = messages.send(message);
    }
}

/// The frame side of the script thread: asks it for frames and takes them
/// back. Whatever draws the visualizer holds it, apart from the control
/// side the app keeps ([`ScriptHost`]).
pub struct FramePipe {
    messages: Messages,
    frames: Receiver<FrameDone>,
    shared: Arc<Mutex<Shared>>,
    repaint: Arc<OnceLock<egui::Context>>,
    /// A frame was asked for and hasn't come back yet.
    in_flight: bool,
}

impl FramePipe {
    /// Wake the app (this context) when a frame finishes.
    pub fn set_repaint_context(&self, ctx: &egui::Context) {
        let _ = self.repaint.set(ctx.clone());
    }

    /// Whether a frame can be asked for now: none is being drawn.
    pub fn ready_for_frame(&self) -> bool {
        !self.in_flight
    }

    pub fn request_frame(&mut self, request: FrameRequest) {
        self.in_flight = true;
        send(&self.messages, Message::Frame(Box::new(request)));
    }

    /// The frame asked for, if it's done, waiting up to `wait` for it.
    pub fn take_frame(&mut self, wait: Duration) -> Option<FrameDone> {
        if !self.in_flight {
            return None;
        }
        let done = if wait.is_zero() { self.frames.try_recv().ok() } else { self.frames.recv_timeout(wait).ok() };
        if done.is_some() {
            self.in_flight = false;
        }
        done
    }

    /// The cursor the script asked for.
    pub fn cursor(&self) -> CursorRequest {
        lock(&self.shared).status.cursor
    }
}

impl Drop for ScriptHost {
    fn drop(&mut self) {
        self.shutdown();
    }
}

/// The script thread's side.
struct Worker {
    messages: Receiver<Message>,
    frames: Sender<FrameDone>,
    shared: Arc<Mutex<Shared>>,
    quit: Arc<AtomicBool>,
    repaint: Arc<OnceLock<egui::Context>>,
    /// The log revision last published (the log is only copied when it
    /// changes).
    log_seen: Option<(u64, u64)>,
    /// The script's variables are wanted (`Message::WatchState`), and when
    /// they were last read.
    watch_state: Option<StateRequest>,
    state_taken: Option<Instant>,
}

impl Worker {
    fn run(mut self, mut visualizer: LuaVisualizer) {
        let stop = visualizer.stop_flag();
        self.publish(&visualizer);
        while let Ok(message) = self.messages.recv() {
            if self.quit.load(Ordering::Relaxed) {
                break;
            }
            if let Message::WatchState(request) = message {
                let on = request.is_some();
                self.watch_state = request;
                self.state_taken = None;
                if on {
                    self.publish(&visualizer);
                } else {
                    lock(&self.shared).state = None;
                }
                continue;
            }
            // A stop is for whatever was running when it was asked for.
            stop.store(false, Ordering::Relaxed);
            lock(&self.shared).busy_since = Some(Instant::now());
            let (frame_size, wake) = match &message {
                Message::Frame(request) => (Some((request.width, request.height)), request.wake),
                _ => (None, true),
            };
            let edit = matches!(message, Message::SetSetting { .. } | Message::SetActionBindings { .. });
            let outcome = panic::catch_unwind(AssertUnwindSafe(|| handle(&mut visualizer, message)));
            let done = match outcome {
                Ok(done) => done,
                // A bug on synththing's side, not the script's: say so, and
                // keep going (a frame still comes back, blank).
                Err(cause) => {
                    let what = cause
                        .downcast_ref::<&str>()
                        .map(|s| s.to_string())
                        .or_else(|| cause.downcast_ref::<String>().cloned())
                        .unwrap_or_default();
                    log::error!(target: "synththing::script", "the script thread hit a bug: {what}");
                    frame_size.map(|(width, height)| {
                        FrameDone::new(width, height, vec![OPAQUE_BLACK; width * height], Vec::new(), Effects::default())
                    })
                }
            };
            if edit {
                let mut shared = lock(&self.shared);
                shared.edits_in_flight = shared.edits_in_flight.saturating_sub(1);
            }
            self.publish(&visualizer);
            if let Some(done) = done {
                let _ = self.frames.send(done);
            }
            if wake && let Some(ctx) = self.repaint.get() {
                ctx.request_repaint();
            }
        }
        // The visualizer drops here, on its own thread, saving its store.
    }

    /// Copy what the app shows into the shared status, and mark the
    /// script idle.
    fn publish(&mut self, visualizer: &LuaVisualizer) {
        let revision = visualizer.log_revision();
        let log = (self.log_seen != Some(revision)).then(|| visualizer.log_entries());
        self.log_seen = Some(revision);
        let status = ScriptStatus {
            running: visualizer.is_running(),
            error: visualizer.error().map(str::to_string),
            settings: visualizer.settings(),
            presets: visualizer.presets(),
            actions: visualizer.actions(),
            perf: visualizer.perf_summary(),
            debug: visualizer.debug_snapshot(),
            log: Vec::new(),
            options: visualizer.options(),
            cursor: visualizer.cursor_request(),
            channel_colors: visualizer.channel_colors(),
        };
        let state = match &self.watch_state {
            Some(request) if self.state_taken.is_none_or(|t| t.elapsed() >= STATE_EVERY) => {
                self.state_taken = Some(Instant::now());
                Some(visualizer.state_snapshot(request).unwrap_or_default())
            }
            _ => None,
        };
        let mut shared = lock(&self.shared);
        let log = log.unwrap_or_else(|| std::mem::take(&mut shared.status.log));
        let mut status = ScriptStatus { log, ..status };
        if shared.edits_in_flight > 0 {
            status.settings = std::mem::take(&mut shared.status.settings);
            status.actions = std::mem::take(&mut shared.status.actions);
        }
        shared.status = status;
        shared.busy_since = None;
        if state.is_some() {
            shared.state = state;
        }
    }
}

/// Carry out one message; a frame comes back drawn.
fn handle(visualizer: &mut LuaVisualizer, message: Message) -> Option<FrameDone> {
    match message {
        Message::Load { path, source } => {
            visualizer.set_path(path);
            visualizer.set_source(source);
        }
        Message::SetSource { source, save_error } => visualizer.set_source_after_save(source, save_error),
        Message::Restart => {
            visualizer.restart();
        }
        Message::Rename { new_name, reply } => {
            let result = match visualizer.path().map(Path::to_path_buf) {
                None => Err("the script has no file to rename".to_string()),
                Some(path) => {
                    // Unsaved script data goes to the old name first, then moves along.
                    visualizer.flush_store();
                    match lua_visualizer::rename_script(&path, &new_name) {
                        Ok(new_path) => {
                            visualizer.renamed_to(new_path.clone());
                            Ok(new_path)
                        }
                        Err(e) => Err(format!("{e:#}")),
                    }
                }
            };
            let _ = reply.send(result);
        }
        Message::SetSong { path, id, notes, tags } => {
            visualizer.set_note_list(notes);
            visualizer.set_song(Some(&path), Some(id), tags);
        }
        Message::SetArt { path, art } => visualizer.set_art(&path, art),
        Message::SetAppLog(on) => visualizer.set_app_log(on),
        Message::SetRecording(on, take) => visualizer.set_recording(on, take),
        Message::SetStreaming(on) => visualizer.set_streaming(on),
        Message::SetTheme(theme) => visualizer.set_theme(*theme),
        Message::SetSongDetails(details) => visualizer.set_song_details(details),
        Message::SetLyrics(lyrics) => visualizer.set_lyrics(lyrics),
        Message::SetUpNext(songs) => visualizer.set_up_next(songs),
        Message::WatchState(_) => {} // (handled by the worker)
        Message::SetSetting { key, value } => visualizer.set_setting(&key, value),
        Message::SetActionBindings { index, bindings } => visualizer.set_action_bindings(index, bindings),
        Message::ClearLog => visualizer.clear_log(),
        Message::Frame(request) => {
            let FrameRequest { width, height, mut pixels, samples, notes, playback, input, transport, timestep, .. } =
                *request;
            visualizer.set_transport(transport);
            visualizer.set_fixed_timestep(timestep);
            pixels.resize(width * height, 0);
            visualizer.render(&mut pixels, width, height, &samples, &notes, &playback, &input);
            let effects = Effects {
                channel_requests: visualizer.take_channel_requests(),
                live_commands: visualizer.take_live_commands(),
                playback_requests: visualizer.take_playback_requests(),
            };
            return Some(FrameDone::new(width, height, pixels, samples, effects));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(width: usize, height: usize) -> FrameRequest {
        FrameRequest {
            width,
            height,
            pixels: Vec::new(),
            samples: Vec::new(),
            notes: NotesSnapshot::default(),
            playback: EngineView::default(),
            input: VisualizerInput::default(),
            transport: Transport::default(),
            timestep: None,
            wake: true,
        }
    }

    fn draw(pipe: &mut FramePipe) -> FrameDone {
        pipe.request_frame(request(4, 3));
        pipe.take_frame(Duration::from_secs(5)).expect("a frame")
    }

    #[test]
    fn frames_and_status_come_back() {
        let script = "local n = setting_int('n', 3, 1, 9)\nfunction render(w, h) log('frame ' .. FRAME) \
                      clear({r = 0x11, g = 0x22, b = 0x33}) pixel(0, 0, {r = 255, g = 255, b = 255}) set_channel_enabled(2, false) end";
        let mut host = ScriptHost::spawn(script.to_string(), None, 44_100);
        let mut pipe = host.take_pipe();
        assert!(pipe.ready_for_frame());
        let done = draw(&mut pipe);
        assert!(pipe.ready_for_frame());
        assert_eq!((done.width, done.height, done.pixels.len()), (4, 3, 12));
        assert_eq!(done.pixels[0], 0xFFFF_FFFF, "{:x?} {:?}", done.pixels, host.error());
        assert_eq!(done.pixels[1], 0xFF11_2233);
        assert_eq!(done.effects.channel_requests, [(2, false)]);
        assert!(host.is_running());
        assert_eq!(host.error(), None);
        assert_eq!(host.settings().len(), 1);
        assert_eq!(host.log_entries().last().map(|e| e.message.clone()).as_deref(), Some("frame 1"));
        // Settings show the change at once.
        host.set_setting("n".into(), SettingValue::Int(7));
        assert!(matches!(host.settings()[0].value, SettingValue::Int(7)));
        // Messages stay in order with frames.
        host.set_source("function render() log('new') end".into(), None);
        draw(&mut pipe);
        assert_eq!(host.log_entries().last().map(|e| e.message.clone()).as_deref(), Some("new"));
        host.set_source("function render(".into(), None);
        draw(&mut pipe);
        assert!(host.error().is_some_and(|e| e.contains("compile") || e.contains("expected")), "{:?}", host.error());
    }

    /// A frame drawn between an edit and its handling doesn't put the old
    /// value back (#427: typing in a text setting lost letters).
    #[test]
    fn frames_in_between_keep_unhandled_edits() {
        let script = "local s = setting_string('s', '')\nfunction render() local n = 0 for i = 1, 20000000 do n = n + i end end";
        let mut host = ScriptHost::spawn(script.to_string(), None, 44_100);
        let mut pipe = host.take_pipe();
        draw(&mut pipe);
        // Typed while two frames are queued: the first one's snapshot comes
        // out while the second draws, before the edit is handled.
        pipe.request_frame(request(4, 3));
        pipe.request_frame(request(4, 3));
        host.set_setting("s".into(), SettingValue::String("a".into()));
        pipe.take_frame(Duration::from_secs(5)).expect("a frame");
        assert!(matches!(&host.settings()[0].value, SettingValue::String(v) if v == "a"), "{:?}", host.settings()[0].value);
        // Once handled, the script thread's own value shows.
        draw(&mut pipe); // (the second frame's)
        draw(&mut pipe);
        assert!(matches!(&host.settings()[0].value, SettingValue::String(v) if v == "a"));
        assert_eq!(lock(&host.shared).edits_in_flight, 0);
    }

    #[test]
    fn a_busy_script_can_be_stopped_and_replaced() {
        let script = "function render() if FRAME == 2 then while true do end end end";
        let mut host = ScriptHost::spawn(script.to_string(), None, 44_100);
        let mut pipe = host.take_pipe();
        draw(&mut pipe);
        assert_eq!(host.busy_for(), None);
        pipe.request_frame(request(4, 3));
        assert!(pipe.take_frame(Duration::from_millis(100)).is_none(), "still busy");
        assert!(host.busy_for().is_some());
        assert!(!pipe.ready_for_frame());
        host.stop();
        let done = pipe.take_frame(Duration::from_secs(3)).expect("stopped long before the watchdog");
        assert_eq!(done.pixels.len(), 12);
        assert!(host.error().is_some_and(|e| e.contains("Stop")), "{:?}", host.error());
        assert_eq!(host.busy_for(), None);

        // Busy past the notice: loading another script stops it first.
        host.restart();
        draw(&mut pipe);
        pipe.request_frame(request(4, 3));
        std::thread::sleep(BUSY_NOTICE_AFTER + Duration::from_millis(100));
        host.load(None, "function render() log('replaced') end".into());
        assert!(pipe.take_frame(Duration::from_secs(3)).is_some());
        draw(&mut pipe);
        assert_eq!(host.error(), None);
        assert_eq!(host.log_entries().last().map(|e| e.message.clone()).as_deref(), Some("replaced"));
    }

    #[test]
    fn the_watchdog_still_applies() {
        let script = "while true do end function render() end";
        let mut host = ScriptHost::spawn_with_watchdog(script.to_string(), None, 44_100, Duration::from_millis(300));
        let _pipe = host.take_pipe(); // (kept: its channel stays open)
        let started = Instant::now();
        while host.error().is_none() && started.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(host.error().is_some_and(|e| e.contains("watchdog")), "{:?}", host.error());
        assert!(!host.is_running());
    }

    #[test]
    fn shutting_down_saves_and_renames_work() {
        let dir = std::env::temp_dir().join(format!("synththing_host_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("saver.lua");
        let script = "function render() store_set('frames', FRAME) end";
        std::fs::write(&path, script).unwrap();
        let mut host = ScriptHost::spawn(script.to_string(), Some(path.clone()), 44_100);
        let mut pipe = host.take_pipe();
        draw(&mut pipe);
        let answer = host.rename("kept".into());
        let renamed = answer.recv_timeout(Duration::from_secs(5)).unwrap().unwrap();
        host.renamed(renamed.clone());
        assert_eq!(host.path(), Some(renamed.as_path()));
        assert!(renamed.exists() && !path.exists());
        draw(&mut pipe);
        // Even stuck in a loop, quitting stops it and saves.
        host.set_source("function render() store_set('frames', 99) while true do end end".into(), None);
        pipe.request_frame(request(4, 3));
        std::thread::sleep(Duration::from_millis(100));
        drop(host);
        let store = std::fs::read_to_string(dir.join("kept.lua.store.json")).unwrap();
        assert!(store.contains("99"), "{store}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

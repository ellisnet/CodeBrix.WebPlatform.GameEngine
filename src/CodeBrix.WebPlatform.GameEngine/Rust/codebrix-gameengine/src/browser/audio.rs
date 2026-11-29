//! The sound bridge: [`AudioBridge`] is the engine's sound seam ([`SoundOutput`]) over the audio
//! crate's ONE `AudioEngine` of the page - the same output for the sound facade and the music
//! director (hand [`AudioBridge::shared_output`] to both), mixing groups as the engine's buses,
//! and [`SoundOutput::position`] reporting a stream's own seconds. And the STREAM HELPER: the
//! engine never fetches, so a streamed track (music) is REGISTERED by name with the game's two
//! closures - a ranged read and a download from an offset, written with the game's generated
//! client - and [`run_stream_requests`] answers the stream's requests with them
//! ([`crate::audio::stream::StreamRequestRunner`] keeps the bookkeeping).
//!
//! PAUSE: [`SoundOutput::pause_instance`] / [`SoundOutput::resume_instance`] pause ONE stream
//! (`OggStream::pause` / `resume`: its buffers, read position and download are kept, its position
//! stands still, and it goes on from the very sample) or ONE loaded sound's copy
//! (`AudioEngine::pause_sound` / `resume_sound`), so the music director's pause holds the music
//! instead of stopping it and opening it again.
//!
//! A STREAM THAT KEEPS FAILING (its server refuses, the network is gone) is not opened again at
//! once: [`crate::browser_support::sounds::StreamBackoff`] - 1 s after the first failure, then 2,
//! 4, ... at most 30 s; it is reset when the stream plays.

use std::cell::RefCell;
use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;

use codebrix_audio::browser::{AudioEngine, OggStream, PlayOptions, SoundId, StreamFile as AudioStreamFile, StreamOptions, StreamRequest as AudioRequest};
use codebrix_audio::effects::ParamChange;
use codebrix_audio::playback::SoundLoop;
use codebrix_audio::seek::ByteRange;
use codebrix_audio::track::{TrackLoop, TrackOptions, TrackStart, TrackState};

use crate::audio::output::{SoundOutput, SoundPlayRequest};
use crate::audio::stream::{fit_range_reply, RangeReply, StreamByteRange, StreamFile, StreamRequest, StreamRequestRunner, StreamTask};
use crate::audio::SharedSoundOutput;
use crate::browser_support::sounds::{span_to_range, volume_change, Instance, InstanceTable, StreamBackoff, VolumeChange};
use crate::ids::SoundInstanceId;
use crate::logging;

/// A future of the game's (a generated client call, awaited on the page's event loop).
pub type LocalFuture<T> = Pin<Box<dyn Future<Output = T>>>;

/// The next piece of a download's body (`None`: the body ended; `Err`: it broke off).
pub type NextChunk = Box<dyn FnMut() -> LocalFuture<Option<Result<Vec<u8>, String>>>>;

/// A download the game started for a stream (the generated client's `ByteStream`): its ETag,
/// and the next piece of its body each time it is asked (`None` at the end).
pub struct StreamDownload {
    /// The answer's ETag, when the server sent one.
    pub etag: Option<String>,
    /// The next piece of the body (`None`: the body ended; `Err`: it broke off).
    pub next_chunk: NextChunk,
}

/// The game's ranged read: a range of the file (`<name>_range` with the generated client).
pub type RangeReader = Rc<dyn Fn(StreamByteRange) -> LocalFuture<Result<RangeReply, String>>>;

/// The game's download from an offset (`<name>_stream_from`, or `<name>_stream` for offset 0).
pub type DownloadStarter = Rc<dyn Fn(u64) -> LocalFuture<Result<StreamDownload, String>>>;

/// How a streamed file is served and the game's two closures that read it.
#[derive(Clone)]
pub struct StreamSource {
    /// How the file is served (`Seekable { size }` for a `[WireFile(CanSeek = true)]` action).
    pub file: StreamFile,
    /// The ranged read (used only for a seekable file).
    pub range: RangeReader,
    /// The download from an offset.
    pub download: DownloadStarter,
}

impl StreamSource {
    /// A source from two plain async closures.
    pub fn new<FR, RF, FD, DF>(file: StreamFile, range: FR, download: FD) -> StreamSource
    where
        FR: Fn(StreamByteRange) -> RF + 'static,
        RF: Future<Output = Result<RangeReply, String>> + 'static,
        FD: Fn(u64) -> DF + 'static,
        DF: Future<Output = Result<StreamDownload, String>> + 'static,
    {
        StreamSource { file, range: Rc::new(move |r| Box::pin(range(r))), download: Rc::new(move |o| Box::pin(download(o))) }
    }
}

struct BridgeState {
    engine: AudioEngine,
    instances: InstanceTable<SoundId, OggStream>,
    sources: HashMap<String, StreamSource>,
    plays: u64,
    /// The registered name of each stream instance (for the back-off).
    stream_names: HashMap<SoundInstanceId, String>,
    backoff: StreamBackoff,
}

/// Seconds on a steady clock that runs while the audio is paused too (the back-off's).
fn wall_seconds() -> f64 {
    js_sys::Date::now() / 1000.0
}

impl BridgeState {
    /// Notes what became of a stream instance: a failure starts (or lengthens) its name's
    /// back-off, a stream that plays ends it. Each instance's failure is counted once.
    fn note_stream(&mut self, instance: SoundInstanceId, stream: &OggStream) {
        match stream.state() {
            TrackState::Failed => {
                if let Some(name) = self.stream_names.remove(&instance) {
                    let wait = self.backoff.failed(&name, wall_seconds());
                    logging::warn(&format!("the stream \"{name}\" failed: it is not opened again for {wait:.0} s"));
                }
            }
            TrackState::Playing => {
                if let Some(name) = self.stream_names.get(&instance) {
                    self.backoff.played(name);
                }
            }
            _ => {}
        }
    }
}

/// The sound bridge (see the module documentation): a shared handle - clones are the same
/// bridge.
#[derive(Clone)]
pub struct AudioBridge {
    inner: Rc<RefCell<BridgeState>>,
}

impl AudioBridge {
    /// A bridge over the page's audio engine.
    pub fn new(engine: AudioEngine) -> AudioBridge {
        AudioBridge { inner: Rc::new(RefCell::new(BridgeState { engine, instances: InstanceTable::new(), sources: HashMap::new(), plays: 0, stream_names: HashMap::new(), backoff: StreamBackoff::new() })) }
    }

    /// The audio engine (load sounds with `load_sound(name, &bytes, options).await`; the engine's
    /// sound facade plays them by the same names).
    pub fn engine(&self) -> AudioEngine {
        self.inner.borrow().engine.clone()
    }

    /// The ONE output to hand to both `managers.audio.set_output(..)` and
    /// `managers.music.set_output(..)`.
    pub fn shared_output(&self) -> SharedSoundOutput {
        SharedSoundOutput::new(self.clone())
    }

    /// Registers a streamed file by name: `play_stream(name, ..)` (the music director's tracks)
    /// opens it and runs its request loop with the source's closures.
    pub fn register_stream(&self, name: &str, source: StreamSource) {
        self.inner.borrow_mut().sources.insert(name.to_string(), source);
    }

    /// Forgets a registered stream (what plays goes on).
    pub fn unregister_stream(&self, name: &str) -> bool {
        self.inner.borrow_mut().sources.remove(name).is_some()
    }

    /// The stream an instance plays, when it is a stream (to seek it, change its loop, read its
    /// events).
    pub fn stream_of(&self, instance: SoundInstanceId) -> Option<OggStream> {
        match self.inner.borrow().instances.get(instance) {
            Some(Instance::Stream(s)) => Some(s.clone()),
            _ => None,
        }
    }

    /// Stops every sound and stream this bridge started (each faded over `fade_seconds`) and
    /// forgets them; the game host does it when it is dropped. Returns how many were stopped.
    pub fn stop_all(&self, fade_seconds: f64) -> usize {
        let ids = self.inner.borrow().instances.ids();
        let mut output = self.clone();
        for &id in &ids {
            SoundOutput::stop(&mut output, id, None, fade_seconds);
        }
        ids.len()
    }

    /// How many instances the bridge is keeping track of.
    pub fn instance_count(&self) -> usize {
        self.inner.borrow().instances.len()
    }

    /// How many failures in a row a registered stream has had (0 once it played).
    pub fn stream_failures(&self, name: &str) -> u32 {
        self.inner.borrow().backoff.failures(name)
    }

    /// Whether an instance (a stream or a loaded sound's copy) is paused where it stood
    /// ([`SoundOutput::pause_instance`]).
    pub fn is_paused(&self, instance: SoundInstanceId) -> bool {
        let s = self.inner.borrow();
        match s.instances.get(instance) {
            Some(Instance::Sound(id)) => s.engine.is_sound_paused(*id),
            Some(Instance::Stream(stream)) => stream.is_paused(),
            None => false,
        }
    }

    fn sweep(state: &mut BridgeState) {
        state.plays += 1;
        if !state.plays.is_multiple_of(64) {
            return;
        }
        let engine = state.engine.clone();
        let streams: Vec<(SoundInstanceId, OggStream)> = state.instances.ids().into_iter().filter_map(|id| match state.instances.get(id) {
            Some(Instance::Stream(s)) => Some((id, s.clone())),
            _ => None,
        }).collect();
        for (id, stream) in &streams {
            state.note_stream(*id, stream);
        }
        state.instances.retain(|i| match i {
            Instance::Sound(id) => engine.is_playing(*id),
            Instance::Stream(s) => stream_alive(s),
        });
        let alive: std::collections::HashSet<SoundInstanceId> = state.instances.ids().into_iter().collect();
        state.stream_names.retain(|id, _| alive.contains(id));
    }
}

fn stream_alive(stream: &OggStream) -> bool {
    !matches!(stream.state(), TrackState::Ended | TrackState::Failed)
}

fn change(volume: f32, ramp: f64) -> ParamChange {
    match volume_change(volume, ramp) {
        VolumeChange::Set(v) => ParamChange::Set(v),
        VolumeChange::Ramp { to, duration } => ParamChange::Ramp { to, duration },
    }
}

fn warn_on<E: std::fmt::Display>(what: &str, result: Result<(), E>) {
    if let Err(e) = result {
        logging::warn(&format!("{what}: {e}"));
    }
}

impl SoundOutput for AudioBridge {
    fn now(&self) -> f64 {
        self.inner.borrow().engine.now()
    }

    fn is_started(&self) -> bool {
        self.inner.borrow().engine.audio_started()
    }

    fn play(&mut self, sound: &str, request: &SoundPlayRequest) -> Option<SoundInstanceId> {
        let mut s = self.inner.borrow_mut();
        AudioBridge::sweep(&mut s);
        s.engine.sound_info(sound)?;
        let at = request.at.unwrap_or_else(|| s.engine.now());
        let offset = request.offset_seconds.max(0.0);
        let options = PlayOptions {
            volume: Some(request.volume),
            pan: Some(request.pan),
            group: request.group.clone(),
            looping: Some(if request.looping { SoundLoop::Whole } else { SoundLoop::Off }),
            offset: (offset > 0.0).then_some(offset),
            fade_in: (request.fade_in_seconds > 0.0).then_some(request.fade_in_seconds),
            ..PlayOptions::default()
        };
        match s.engine.play_with(sound, at, options) {
            Ok(id) => Some(s.instances.insert(Instance::Sound(id))),
            Err(e) => {
                logging::warn(&format!("the sound \"{sound}\" could not be played: {e}"));
                None
            }
        }
    }

    fn play_stream(&mut self, stream: &str, request: &SoundPlayRequest) -> Option<SoundInstanceId> {
        let mut s = self.inner.borrow_mut();
        AudioBridge::sweep(&mut s);
        let Some(source) = s.sources.get(stream).cloned() else {
            logging::warn_once(&format!("stream-unknown-{stream}"), &format!("the stream \"{stream}\" was never registered (AudioBridge::register_stream): it does not play"));
            return None;
        };
        if let Some(wait) = s.backoff.wait_left(stream, wall_seconds()) {
            logging::log(logging::LogLevel::Debug, &format!("the stream \"{stream}\" failed a moment ago: not opened again for {wait:.1} s"));
            return None;
        }
        let file = match source.file {
            StreamFile::Seekable { size } => AudioStreamFile::Seekable { size: Some(size) },
            StreamFile::StartToEnd => AudioStreamFile::StartToEnd,
        };
        let fade_in = request.fade_in_seconds.max(0.0);
        let options = StreamOptions {
            track: TrackOptions { looping: if request.looping { TrackLoop::WholeTrack } else { TrackLoop::Off }, ..TrackOptions::default() },
            start_at: request.offset_seconds.max(0.0),
            start: request.at.map(TrackStart::At).unwrap_or(TrackStart::WhenReady),
            group: request.group.clone(),
            volume: request.volume,
            pan: request.pan,
            ..StreamOptions::default()
        };
        let opened = match s.engine.open_stream(stream, file, options) {
            Ok(o) => o,
            Err(e) => {
                logging::warn(&format!("the stream \"{stream}\" could not be opened: {e}"));
                return None;
            }
        };
        // The fade-in starts when the stream's first sound is HEARD (its first ranged reads may
        // take a while), not when it was asked for.
        if fade_in > 0.0 && !opened.fade_in_at_start(fade_in) {
            logging::warn(&format!("the stream \"{stream}\" began before its fade-in could be set"));
        }
        wasm_bindgen_futures::spawn_local(run_stream_requests(opened.clone(), source));
        let id = s.instances.insert(Instance::Stream(opened));
        s.stream_names.insert(id, stream.to_string());
        Some(id)
    }

    fn stop(&mut self, instance: SoundInstanceId, at: Option<f64>, fade_seconds: f64) {
        let mut s = self.inner.borrow_mut();
        let at = at.unwrap_or_else(|| s.engine.now());
        let fade = if fade_seconds.is_finite() { fade_seconds.max(0.0) } else { 0.0 };
        match s.instances.remove(instance) {
            Some(Instance::Sound(id)) => {
                if fade > 0.0 {
                    s.engine.stop_with_fade(id, at, fade);
                } else {
                    s.engine.stop(id, at);
                }
            }
            Some(Instance::Stream(stream)) => {
                s.stream_names.remove(&instance);
                if fade > 0.0 {
                    warn_on("a stream's fade-out", stream.set_volume(ParamChange::Ramp { to: 0.0, duration: fade }, at));
                }
                stream.stop(at + fade);
            }
            None => {}
        }
    }

    fn is_playing(&self, instance: SoundInstanceId) -> bool {
        let mut s = self.inner.borrow_mut();
        match s.instances.get(instance).cloned() {
            Some(Instance::Sound(id)) => s.engine.is_playing(id),
            Some(Instance::Stream(stream)) => {
                s.note_stream(instance, &stream);
                stream_alive(&stream)
            }
            None => false,
        }
    }

    fn pause_instance(&mut self, instance: SoundInstanceId) -> bool {
        let s = self.inner.borrow();
        let now = s.engine.now();
        match s.instances.get(instance) {
            Some(Instance::Sound(id)) => s.engine.pause_sound(*id, now),
            Some(Instance::Stream(stream)) => stream.pause(now),
            None => false,
        }
    }

    fn resume_instance(&mut self, instance: SoundInstanceId) -> bool {
        let s = self.inner.borrow();
        let now = s.engine.now();
        match s.instances.get(instance) {
            Some(Instance::Sound(id)) => s.engine.resume_sound(*id, now),
            Some(Instance::Stream(stream)) => stream.resume(now),
            None => false,
        }
    }

    fn position(&self, instance: SoundInstanceId) -> Option<f64> {
        let s = self.inner.borrow();
        match s.instances.get(instance)? {
            Instance::Sound(id) => s.engine.sound_position(*id),
            Instance::Stream(stream) => stream.position(),
        }
    }

    fn set_volume(&mut self, instance: SoundInstanceId, volume: f32, ramp_seconds: f64, at: Option<f64>) {
        let s = self.inner.borrow();
        let at = at.unwrap_or_else(|| s.engine.now());
        match s.instances.get(instance) {
            Some(Instance::Sound(id)) => warn_on("a sound's volume", s.engine.set_sound_volume(*id, change(volume, ramp_seconds), at)),
            Some(Instance::Stream(stream)) => warn_on("a stream's volume", stream.set_volume(change(volume, ramp_seconds), at)),
            None => {}
        }
    }

    fn set_group_volume(&mut self, group: &str, volume: f32, ramp_seconds: f64, at: Option<f64>) {
        let s = self.inner.borrow();
        let at = at.unwrap_or_else(|| s.engine.now());
        warn_on("a group's volume", s.engine.set_group_volume(group, change(volume, ramp_seconds), at));
    }

    fn set_group_muted(&mut self, group: &str, muted: bool) {
        let s = self.inner.borrow();
        let now = s.engine.now();
        warn_on("a group's mute", s.engine.set_group_muted(group, muted, now));
    }

    fn set_master_volume(&mut self, volume: f32, ramp_seconds: f64) {
        let s = self.inner.borrow();
        let now = s.engine.now();
        warn_on("the master volume", s.engine.set_master_volume(change(volume, ramp_seconds), now));
    }
}

/// The audio crate's request in the engine's words; `None` for an empty span (failed at once).
fn engine_request(request: &AudioRequest) -> Option<StreamRequest> {
    Some(match *request {
        AudioRequest::FetchRange { id, range } => StreamRequest::FetchRange {
            id,
            range: match range {
                ByteRange::From { start } => StreamByteRange::From { start },
                ByteRange::Span { start, length } => span_to_range(start, length)?,
                ByteRange::Last { length } => StreamByteRange::Last { length },
            },
        },
        AudioRequest::StreamFrom { id, offset } => StreamRequest::StreamFrom { id, offset },
        AudioRequest::Cancel { id } => StreamRequest::Cancel { id },
    })
}

/// THE STREAM HELPER: runs one stream's request loop until the stream is stopped or closed,
/// answering every request with the source's closures (each in a task of its own). Spawn it on
/// the page's event loop (`wasm_bindgen_futures::spawn_local`); [`AudioBridge::play_stream`]
/// does that for registered streams. A game that opens an `OggStream` itself may run it too.
pub async fn run_stream_requests(stream: OggStream, source: StreamSource) {
    let range = source.range.clone();
    let download = source.download.clone();
    let declared_size = match source.file {
        StreamFile::Seekable { size } => Some(size),
        StreamFile::StartToEnd => None,
    };
    let runner = Rc::new(RefCell::new(StreamRequestRunner::new(source.file, move |r| range(r), move |o| download(o))));
    while let Some(requests) = stream.next_requests().await {
        let mut engine_requests = Vec::new();
        for request in &requests {
            match engine_request(request) {
                Some(r) => engine_requests.push(r),
                None => {
                    if let AudioRequest::FetchRange { id, .. } = request {
                        stream.range_failed(*id, "an empty byte range was asked for");
                    }
                }
            }
        }
        let tasks = runner.borrow_mut().dispatch(engine_requests);
        for task in tasks {
            match task {
                StreamTask::Range { id, request, answer } => {
                    let (stream, runner) = (stream.clone(), runner.clone());
                    wasm_bindgen_futures::spawn_local(async move {
                        let reply = answer.await;
                        if !runner.borrow_mut().complete(id) {
                            return;
                        }
                        // A missing size is the registered one; a whole-file answer is cut to the range.
                        match reply.and_then(|r| fit_range_reply(&request, r, declared_size)) {
                            Ok(r) => {
                                let total = r.total_size.unwrap_or(r.start + r.bytes.len() as u64);
                                stream.provide_range(id, r.start, &r.bytes, total, r.etag.as_deref());
                            }
                            Err(e) => stream.range_failed(id, &e),
                        }
                    });
                }
                StreamTask::From { id, answer, .. } => {
                    let (stream, runner) = (stream.clone(), runner.clone());
                    wasm_bindgen_futures::spawn_local(async move {
                        let started = answer.await;
                        if !runner.borrow_mut().complete(id) {
                            return;
                        }
                        match started {
                            Ok(mut body) => {
                                if !stream.stream_answered(id, body.etag.as_deref()) {
                                    return;
                                }
                                let next = &mut body.next_chunk;
                                if let Err(e) = stream.pump(id, async || next().await).await {
                                    logging::warn(&format!("a stream's download broke off: {e}"));
                                }
                            }
                            Err(e) => {
                                logging::warn(&format!("a stream's download could not start: {e}"));
                                stream.end_of_bytes(id);
                            }
                        }
                    });
                }
                StreamTask::Cancelled { .. } => {}
                StreamTask::Refused { id, reason } => stream.range_failed(id, &reason),
            }
        }
    }
}

//! The demo's files, fetched with the GENERATED CLIENT of the backend's one file source
//! (`[assembly: WireFileSource(typeof(GameEngineDemoFileSource), ..)]`: `generated::file_sources::game_engine_demo`),
//! by their names in the source. The engine never fetches: these helpers hand it bytes, and give the music tracks
//! the two closures of the engine's STREAM HELPER (a ranged read and a download from an offset), written with the
//! same generated functions.

use std::cell::RefCell;
use std::rc::Rc;

use codebrix_gameengine::audio::stream::{RangeReply, StreamByteRange, StreamFile};
use codebrix_gameengine::browser::{StreamDownload, StreamSource};
use codebrix_webplatform::api::client::{ByteRange, ByteStream};

use crate::generated::file_sources::{game_engine_demo, FileSourceEntry};

thread_local! {
    static TRAFFIC: RefCell<std::collections::HashMap<&'static str, Traffic>> = RefCell::new(std::collections::HashMap::new());
}

/// What the stream helper asked of a music file through the two closures, and what arrived.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Traffic {
    /// Ranged reads asked for.
    pub ranges: u64,
    /// Downloads from an offset asked for (each open-ended: to the file's end).
    pub downloads: u64,
    /// The bytes ASKED FOR: each range's length, and for a download the rest of the file from its offset.
    pub requested: u64,
    /// The bytes handed to the audio crate.
    pub received: u64,
}

/// The traffic of a music file so far.
pub fn traffic(name: &str) -> Traffic {
    TRAFFIC.with(|t| t.borrow().get(name).copied().unwrap_or_default())
}

fn note(name: &'static str, f: impl FnOnce(&mut Traffic)) {
    TRAFFIC.with(|t| f(t.borrow_mut().entry(name).or_default()));
}

/// The file names the pages use (paths in the backend's file source).
pub mod names {
    /// Kenney's space sprite sheet (CC0).
    pub const SHEET_PNG: &str = "Kenney/space-shooter-remastered/Spritesheet/sheet.png";
    /// Its texture atlas (the Kenney XML form).
    pub const SHEET_XML: &str = "Kenney/space-shooter-remastered/Spritesheet/sheet.xml";
    /// A short sound (CC0).
    pub const ZAP_OGG: &str = "Kenney/space-shooter-remastered/Bonus/sfx_zap.ogg";
    /// Another short sound (CC0).
    pub const SHIELD_UP_OGG: &str = "Kenney/space-shooter-remastered/Bonus/sfx_shieldUp.ogg";
    /// Another short sound (CC0).
    pub const SHIELD_DOWN_OGG: &str = "Kenney/space-shooter-remastered/Bonus/sfx_shieldDown.ogg";
    /// The demo's font (Roboto, SIL Open Font License; its licence file is beside it in the source).
    pub const ROBOTO_TTF: &str = "Fonts/Roboto/Roboto-Regular.ttf";
    /// A music track (the repository's own work, streamed).
    pub const MUSIC_A_OGG: &str = "Music/a-signal-from-the-helicopter.ogg";
    /// A second music track (the repository's own work, streamed).
    pub const MUSIC_B_OGG: &str = "Music/out-of-the-flood.ogg";
}

/// A file's bytes, or the error's message.
pub async fn bytes(name: &str) -> Result<Vec<u8>, String> {
    game_engine_demo::bytes(name).await.map_err(|e| format!("{name}: {}", e.message()))
}

/// The source's list of files (names, sizes, ETags).
pub async fn list() -> Result<Vec<FileSourceEntry>, String> {
    game_engine_demo::list().await.map_err(|e| format!("the file list: {}", e.message()))
}

/// The engine's inclusive byte range as the client's.
fn client_range(range: StreamByteRange) -> ByteRange {
    match range {
        StreamByteRange::From { start } => ByteRange::From { start },
        StreamByteRange::FromTo { start, end } => ByteRange::Span { start, length: end.saturating_sub(start) + 1 },
        StreamByteRange::Last { length } => ByteRange::Last { length },
    }
}

/// A download as the engine's stream helper reads it: its ETag and the next piece each time it is asked.
fn download(name: &'static str, stream: ByteStream) -> StreamDownload {
    let etag = stream.etag().map(str::to_string);
    let body = Rc::new(RefCell::new(Some(stream)));
    StreamDownload {
        etag,
        next_chunk: Box::new(move || {
            let body = body.clone();
            Box::pin(async move {
                let taken = body.borrow_mut().take();
                let mut stream = taken?;
                let piece = stream.next().await;
                *body.borrow_mut() = Some(stream);
                if let Some(Ok(bytes)) = &piece {
                    note(name, |t| t.received += bytes.len() as u64);
                }
                piece.map(|p| p.map_err(|e| e.message()))
            })
        }),
    }
}

/// The STREAM SOURCE of a music file of the file source: seekable (every file of a source answers ranges), of the
/// size the source's list gives, read with the generated `range` and `stream_from` functions.
pub fn music_source(name: &'static str, size: u64) -> StreamSource {
    StreamSource::new(
        StreamFile::Seekable { size },
        move |range| async move {
            let asked = match range {
                StreamByteRange::From { start } => size.saturating_sub(start),
                StreamByteRange::FromTo { start, end } => end.saturating_sub(start) + 1,
                StreamByteRange::Last { length } => length.min(size),
            };
            note(name, |t| {
                t.ranges += 1;
                t.requested += asked;
            });
            let part = game_engine_demo::range(name, client_range(range)).await.map_err(|e| e.message())?;
            note(name, |t| t.received += part.bytes.len() as u64);
            Ok(RangeReply { start: part.start, bytes: part.bytes, total_size: Some(part.total_size), etag: part.etag })
        },
        move |offset| async move {
            note(name, |t| {
                t.downloads += 1;
                t.requested += size.saturating_sub(offset);
            });
            let stream = if offset == 0 { game_engine_demo::stream(name).await } else { game_engine_demo::stream_from(name, offset).await };
            stream.map(|s| download(name, s)).map_err(|e| e.message())
        },
    )
}

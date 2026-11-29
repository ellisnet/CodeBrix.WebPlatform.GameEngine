//! The game's files, fetched with the GENERATED CLIENT of the backend's one file source
//! (`[assembly: WireFileSource(typeof(BrixInvadersFileSource), ..)]`: `generated::file_sources::brix_invaders`), by
//! their paths in the game's asset manifest (`brixinvaders_game::assets::manifest`). The engine never fetches: these
//! helpers hand it bytes, and give each music track the two closures of the engine's STREAM HELPER (a ranged read
//! and a download from an offset), written with the same generated functions - a track is never downloaded whole up
//! front; the audio engine asks for what it is about to play.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use codebrix_gameengine::audio::stream::{RangeReply, StreamByteRange, StreamFile};
use codebrix_gameengine::browser::{StreamDownload, StreamSource};
use codebrix_webplatform::api::client::{ByteRange, ByteStream};

use crate::generated::file_sources::brix_invaders;

/// A file's bytes, or the error's message.
pub async fn bytes(path: &str) -> Result<Vec<u8>, String> {
    brix_invaders::bytes(path).await.map_err(|e| format!("{path}: {}", e.message()))
}

/// The sizes of the source's files, by path (from the source's list).
pub async fn sizes() -> Result<HashMap<String, u64>, String> {
    let list = brix_invaders::list().await.map_err(|e| format!("the list of the game's files: {}", e.message()))?;
    Ok(list.into_iter().map(|f| (f.name, f.length)).collect())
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
fn download(stream: ByteStream) -> StreamDownload {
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
                piece.map(|p| p.map_err(|e| e.message()))
            })
        }),
    }
}

/// The STREAM SOURCE of a music file of the file source: seekable (every file of a source answers ranges), of the
/// size the source's list gives, read with the generated `range` and `stream_from` functions.
pub fn music_source(path: &'static str, size: u64) -> StreamSource {
    StreamSource::new(
        StreamFile::Seekable { size },
        move |range| async move {
            let part = brix_invaders::range(path, client_range(range)).await.map_err(|e| e.message())?;
            Ok(RangeReply { start: part.start, bytes: part.bytes, total_size: Some(part.total_size), etag: part.etag })
        },
        move |offset| async move {
            let stream = if offset == 0 { brix_invaders::stream(path).await } else { brix_invaders::stream_from(path, offset).await };
            stream.map(download).map_err(|e| e.message())
        },
    )
}

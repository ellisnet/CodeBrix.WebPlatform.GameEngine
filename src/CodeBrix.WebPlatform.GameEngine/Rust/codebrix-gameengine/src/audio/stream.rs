//! The request loop of a streamed track, as data and bookkeeping - what the browser module's
//! STREAM HELPER runs over the audio crate's `OggStream` with TWO closures the GAME supplies.
//!
//! The engine never fetches (plan 5.7). A streamed track (background music, say) asks for its
//! bytes in requests: a ranged read of a seekable file (`FetchRange`), a download from an
//! offset (`StreamFrom`), or a cancellation (`Cancel`). The game answers them with its generated
//! client functions (`<name>_range` / `<name>_stream`). This module is the browser-free half of
//! that loop:
//!
//! - [`StreamRequest`], [`StreamByteRange`] and [`StreamFile`]: the requests in the engine's own
//!   words (the browser module converts the audio crate's request with a three-arm match);
//! - [`StreamRequestRunner`]: holds the game's two closures, turns each request into a
//!   [`StreamTask`] (the closure's result, which in the browser is a future the helper awaits),
//!   keeps the outstanding requests, and says which answers are still wanted (an answer to a
//!   cancelled request is dropped);
//! - [`check_range_reply`]: whether a ranged answer fits its request, before the helper hands it
//!   to the stream.
//!
//! On the host the closures can return plain values, which is how the loop is tested:
//!
//! ```
//! use codebrix_gameengine::audio::stream::*;
//!
//! let file = vec![7u8; 100];
//! let mut runner = StreamRequestRunner::new(
//!     StreamFile::Seekable { size: 100 },
//!     |range: StreamByteRange| -> Result<RangeReply, String> {
//!         let (start, end) = range.resolve(100).ok_or("outside the file")?;
//!         Ok(RangeReply { start, bytes: file[start as usize..end as usize].to_vec(), total_size: Some(100), etag: None })
//!     },
//!     |offset: u64| offset,
//! );
//! let tasks = runner.dispatch(vec![StreamRequest::FetchRange { id: 1, range: StreamByteRange::FromTo { start: 0, end: 9 } }]);
//! let StreamTask::Range { id, request, answer } = &tasks[0] else { unreachable!() };
//! let reply = answer.as_ref().unwrap();
//! assert!(check_range_reply(request, reply).is_ok());
//! assert!(runner.complete(*id));
//! ```

use std::collections::BTreeMap;

/// A byte range of a ranged read - the three shapes of the platform's generated client.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StreamByteRange {
    /// From `start` to the end of the file.
    From {
        /// The first byte.
        start: u64,
    },
    /// From `start` to `end`, both included (as an HTTP range).
    FromTo {
        /// The first byte.
        start: u64,
        /// The last byte (included).
        end: u64,
    },
    /// The last `length` bytes of the file.
    Last {
        /// How many bytes.
        length: u64,
    },
}

impl StreamByteRange {
    /// The half-open byte span `[start, end)` this range covers in a file of `size` bytes
    /// (an end past the file is cut to it); `None` when it covers nothing (a start at or past
    /// the end, an end before the start, a length of 0).
    pub fn resolve(self, size: u64) -> Option<(u64, u64)> {
        let (start, end) = match self {
            StreamByteRange::From { start } => (start, size),
            StreamByteRange::FromTo { start, end } => {
                if end < start {
                    return None;
                }
                (start, end.saturating_add(1).min(size))
            }
            StreamByteRange::Last { length } => (size.saturating_sub(length), size),
        };
        (start < end && start < size).then_some((start, end))
    }

    /// The first byte asked for, when the range names one (`Last` does not without the size).
    pub fn start(self) -> Option<u64> {
        match self {
            StreamByteRange::From { start } | StreamByteRange::FromTo { start, .. } => Some(start),
            StreamByteRange::Last { .. } => None,
        }
    }
}

/// How the file of a stream is served.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StreamFile {
    /// Served with ranges (`[WireFile(CanSeek = true)]`), of a known size.
    Seekable {
        /// The file's size in bytes.
        size: u64,
    },
    /// Served from its start only (a plain `[WireFile]`): only `StreamFrom { offset: 0 }` can be
    /// answered.
    StartToEnd,
}

/// One request of a stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StreamRequest {
    /// Read one byte range (answered with the game's RANGE closure).
    FetchRange {
        /// The request's id (answers name it).
        id: u64,
        /// The range.
        range: StreamByteRange,
    },
    /// Download from a byte offset to the end (answered with the game's STREAM-FROM closure).
    StreamFrom {
        /// The request's id.
        id: u64,
        /// The first byte.
        offset: u64,
    },
    /// An earlier request is no longer wanted.
    Cancel {
        /// The cancelled request's id.
        id: u64,
    },
}

impl StreamRequest {
    /// The id the request names.
    pub fn id(&self) -> u64 {
        match *self {
            StreamRequest::FetchRange { id, .. } | StreamRequest::StreamFrom { id, .. } | StreamRequest::Cancel { id } => id,
        }
    }
}

/// The answer to a ranged read, as the generated client gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RangeReply {
    /// The first byte of `bytes` in the file.
    pub start: u64,
    /// The bytes.
    pub bytes: Vec<u8>,
    /// The file's size, when the server said.
    pub total_size: Option<u64>,
    /// The file's ETag, when the server sent one (a change between answers fails the stream).
    pub etag: Option<String>,
}

/// What [`StreamRequestRunner::dispatch`] made of one request: the closure's result for the
/// helper to await and hand to the stream, a cancellation, or a request that cannot be answered.
#[derive(Debug)]
pub enum StreamTask<R, S> {
    /// A ranged read: the RANGE closure's result.
    Range {
        /// The request's id.
        id: u64,
        /// The range asked for.
        request: StreamByteRange,
        /// The closure's result.
        answer: R,
    },
    /// A download: the STREAM-FROM closure's result.
    From {
        /// The request's id.
        id: u64,
        /// The offset asked for.
        offset: u64,
        /// The closure's result.
        answer: S,
    },
    /// A request was cancelled: an answer still on its way is dropped (`complete` says false).
    Cancelled {
        /// The cancelled id.
        id: u64,
    },
    /// A request this file cannot answer (a range of a start-to-end file, a download from past
    /// the start of one); the helper reports it to the stream as failed.
    Refused {
        /// The request's id.
        id: u64,
        /// Why, in plain words.
        reason: String,
    },
}

/// The kind of an outstanding request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutstandingKind {
    /// A ranged read.
    Range,
    /// A download.
    From,
}

/// Counts of what a runner has done.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StreamRunnerStats {
    /// Ranged reads handed to the closure.
    pub ranges: u64,
    /// Downloads handed to the closure.
    pub downloads: u64,
    /// Requests cancelled while outstanding.
    pub cancelled: u64,
    /// Requests refused.
    pub refused: u64,
    /// Answers completed while still wanted.
    pub completed: u64,
}

/// Runs a stream's requests with the game's two closures (see the module documentation).
pub struct StreamRequestRunner<FR, FS> {
    file: StreamFile,
    range: FR,
    stream_from: FS,
    outstanding: BTreeMap<u64, OutstandingKind>,
    stats: StreamRunnerStats,
}

impl<FR, FS, R, S> StreamRequestRunner<FR, FS>
where
    FR: FnMut(StreamByteRange) -> R,
    FS: FnMut(u64) -> S,
{
    /// A runner for a file with the game's RANGE closure (a ranged read with its generated
    /// client) and STREAM-FROM closure (a download from an offset).
    pub fn new(file: StreamFile, range: FR, stream_from: FS) -> Self {
        StreamRequestRunner { file, range, stream_from, outstanding: BTreeMap::new(), stats: StreamRunnerStats::default() }
    }

    /// Turns one batch of requests into tasks, in order.
    pub fn dispatch(&mut self, requests: Vec<StreamRequest>) -> Vec<StreamTask<R, S>> {
        requests.into_iter().map(|r| self.dispatch_one(r)).collect()
    }

    /// Turns one request into a task.
    pub fn dispatch_one(&mut self, request: StreamRequest) -> StreamTask<R, S> {
        match request {
            StreamRequest::FetchRange { id, range } => {
                if let StreamFile::Seekable { size } = self.file {
                    if range.resolve(size).is_none() {
                        self.stats.refused += 1;
                        return StreamTask::Refused { id, reason: format!("the range {range:?} lies outside the file of {size} bytes") };
                    }
                    self.outstanding.insert(id, OutstandingKind::Range);
                    self.stats.ranges += 1;
                    StreamTask::Range { id, request: range, answer: (self.range)(range) }
                } else {
                    self.stats.refused += 1;
                    StreamTask::Refused { id, reason: "the file is served from its start only; it cannot be read in ranges".to_string() }
                }
            }
            StreamRequest::StreamFrom { id, offset } => {
                let refusal = match self.file {
                    StreamFile::StartToEnd if offset != 0 => {
                        Some(format!("the file is served from its start only; a download from byte {offset} cannot be made"))
                    }
                    StreamFile::Seekable { size } if offset >= size && size > 0 => {
                        Some(format!("a download from byte {offset} lies past the end of the file of {size} bytes"))
                    }
                    _ => None,
                };
                if let Some(reason) = refusal {
                    self.stats.refused += 1;
                    return StreamTask::Refused { id, reason };
                }
                self.outstanding.insert(id, OutstandingKind::From);
                self.stats.downloads += 1;
                StreamTask::From { id, offset, answer: (self.stream_from)(offset) }
            }
            StreamRequest::Cancel { id } => {
                if self.outstanding.remove(&id).is_some() {
                    self.stats.cancelled += 1;
                }
                StreamTask::Cancelled { id }
            }
        }
    }

    /// Marks a request answered; `true` when its answer is still wanted (hand it to the
    /// stream), `false` when it was cancelled or never asked for (drop it).
    pub fn complete(&mut self, id: u64) -> bool {
        let wanted = self.outstanding.remove(&id).is_some();
        if wanted {
            self.stats.completed += 1;
        }
        wanted
    }

    /// Whether a request is still waiting for its answer.
    pub fn is_outstanding(&self, id: u64) -> bool {
        self.outstanding.contains_key(&id)
    }

    /// The requests waiting for their answers, by id.
    pub fn outstanding(&self) -> Vec<(u64, OutstandingKind)> {
        self.outstanding.iter().map(|(id, kind)| (*id, *kind)).collect()
    }

    /// The file this runner serves.
    pub fn file(&self) -> StreamFile {
        self.file
    }

    /// Changes what is known of the file (its size once known, say).
    pub fn set_file(&mut self, file: StreamFile) {
        self.file = file;
    }

    /// What the runner has done.
    pub fn stats(&self) -> StreamRunnerStats {
        self.stats
    }
}

/// Whether a ranged answer fits the range asked for: it must start where the range starts (for
/// `Last`, where the range starts in a file of the answer's `total_size`), carry bytes, not run
/// past the range's end, and not contradict the file's size. The message says what is wrong.
pub fn check_range_reply(request: &StreamByteRange, reply: &RangeReply) -> Result<(), String> {
    if reply.bytes.is_empty() {
        return Err("the answer carries no bytes".to_string());
    }
    let reply_end = reply.start + reply.bytes.len() as u64;
    if let Some(total) = reply.total_size {
        if reply_end > total {
            return Err(format!("the answer runs to byte {reply_end}, past the file's size of {total} bytes"));
        }
    }
    let expected_start = match (request.start(), reply.total_size) {
        (Some(start), _) => start,
        (None, Some(total)) => match request.resolve(total) {
            Some((start, _)) => start,
            None => return Err("the range covers nothing of the file".to_string()),
        },
        (None, None) => reply.start,
    };
    if reply.start != expected_start {
        return Err(format!("the answer starts at byte {}, the range at byte {expected_start}", reply.start));
    }
    if let StreamByteRange::FromTo { end, .. } = request {
        if reply_end > end + 1 {
            return Err(format!("the answer runs to byte {}, past the range's last byte {end}", reply_end - 1));
        }
    }
    Ok(())
}

/// A ranged answer made to fit the range asked for, then checked ([`check_range_reply`]) - what
/// the stream helper hands the audio crate:
/// - an answer without the file's size takes the size the stream was registered with
///   (`declared_size`: `StreamFile::Seekable { size }`), so the stream never takes the end of
///   one answer for the end of the file;
/// - a server that IGNORES the range and answers the whole file (an HTTP 200, `start` 0) - or any
///   answer that starts before the range and reaches into it - is cut to the bytes asked for.
pub fn fit_range_reply(request: &StreamByteRange, mut reply: RangeReply, declared_size: Option<u64>) -> Result<RangeReply, String> {
    if reply.total_size.is_none() {
        reply.total_size = declared_size;
    }
    let reply_end = reply.start + reply.bytes.len() as u64;
    let wanted = match (request.start(), reply.total_size) {
        (Some(start), total) => {
            let end = match *request {
                StreamByteRange::FromTo { end, .. } => end.saturating_add(1),
                _ => u64::MAX,
            };
            let end = total.map_or(end, |t| end.min(t));
            Some((start, end))
        }
        (None, Some(total)) => request.resolve(total),
        (None, None) => None,
    };
    if let Some((start, end)) = wanted {
        if reply.start <= start && reply_end > start && (reply.start < start || reply_end > end) {
            let from = (start - reply.start) as usize;
            let to = (end.min(reply_end) - reply.start) as usize;
            reply.bytes = reply.bytes[from..to].to_vec();
            reply.start = start;
        }
    }
    check_range_reply(request, &reply)?;
    Ok(reply)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reply(start: u64, bytes: std::ops::Range<u8>, total: Option<u64>) -> RangeReply {
        RangeReply { start, bytes: bytes.collect(), total_size: total, etag: None }
    }

    #[test]
    fn an_answer_without_the_size_takes_the_registered_size() {
        let r = fit_range_reply(&StreamByteRange::FromTo { start: 10, end: 19 }, reply(10, 10..20, None), Some(100)).unwrap();
        assert_eq!((r.start, r.bytes.len(), r.total_size), (10, 10, Some(100)), "not 20: the file does not end at this chunk");
        let r = fit_range_reply(&StreamByteRange::FromTo { start: 10, end: 19 }, reply(10, 10..20, Some(90)), Some(100)).unwrap();
        assert_eq!(r.total_size, Some(90), "the server's own size wins");
    }

    #[test]
    fn a_whole_file_answer_to_a_range_is_cut_to_the_range() {
        // A server that ignores Range: 200 with all 100 bytes.
        let r = fit_range_reply(&StreamByteRange::FromTo { start: 40, end: 49 }, reply(0, 0..100, None), Some(100)).unwrap();
        assert_eq!((r.start, r.bytes.clone()), (40, (40..50).collect::<Vec<u8>>()));
        let r = fit_range_reply(&StreamByteRange::From { start: 95 }, reply(0, 0..100, Some(100)), None).unwrap();
        assert_eq!((r.start, r.bytes.clone()), (95, (95..100).collect::<Vec<u8>>()));
        let r = fit_range_reply(&StreamByteRange::Last { length: 3 }, reply(0, 0..100, None), Some(100)).unwrap();
        assert_eq!((r.start, r.bytes.clone()), (97, vec![97, 98, 99]));
        // The same answer checked as it came: refused.
        assert!(check_range_reply(&StreamByteRange::FromTo { start: 40, end: 49 }, &reply(0, 0..100, None)).is_err());
        // An answer that misses the range is still refused.
        assert!(fit_range_reply(&StreamByteRange::FromTo { start: 40, end: 49 }, reply(0, 0..30, None), Some(100)).is_err());
        assert!(fit_range_reply(&StreamByteRange::FromTo { start: 40, end: 49 }, reply(45, 45..50, None), Some(100)).is_err());
    }

    type Runner = StreamRequestRunner<Box<dyn FnMut(StreamByteRange) -> Result<RangeReply, String>>, Box<dyn FnMut(u64) -> u64>>;

    fn runner(file: StreamFile, data: Vec<u8>) -> Runner {
        let size = data.len() as u64;
        StreamRequestRunner::new(
            file,
            Box::new(move |range: StreamByteRange| {
                let (s, e) = range.resolve(size).ok_or_else(|| "outside".to_string())?;
                Ok(RangeReply { start: s, bytes: data[s as usize..e as usize].to_vec(), total_size: Some(size), etag: Some("v1".into()) })
            }),
            Box::new(|offset| offset),
        )
    }

    #[test]
    fn ranges_resolve_like_http() {
        assert_eq!(StreamByteRange::From { start: 10 }.resolve(100), Some((10, 100)));
        assert_eq!(StreamByteRange::FromTo { start: 10, end: 19 }.resolve(100), Some((10, 20)));
        assert_eq!(StreamByteRange::FromTo { start: 90, end: 500 }.resolve(100), Some((90, 100)));
        assert_eq!(StreamByteRange::Last { length: 30 }.resolve(100), Some((70, 100)));
        assert_eq!(StreamByteRange::Last { length: 300 }.resolve(100), Some((0, 100)));
        assert_eq!(StreamByteRange::Last { length: 0 }.resolve(100), None);
        assert_eq!(StreamByteRange::From { start: 100 }.resolve(100), None);
        assert_eq!(StreamByteRange::FromTo { start: 20, end: 10 }.resolve(100), None);
        assert_eq!(StreamByteRange::FromTo { start: 0, end: u64::MAX }.resolve(5), Some((0, 5)));
        assert_eq!(StreamByteRange::Last { length: 3 }.start(), None);
    }

    #[test]
    fn a_seekable_file_answers_ranges_and_downloads() {
        let mut r = runner(StreamFile::Seekable { size: 50 }, (0..50).collect());
        let tasks = r.dispatch(vec![
            StreamRequest::FetchRange { id: 1, range: StreamByteRange::Last { length: 10 } },
            StreamRequest::StreamFrom { id: 2, offset: 20 },
        ]);
        match &tasks[0] {
            StreamTask::Range { id: 1, request, answer: Ok(reply) } => {
                assert_eq!(reply.start, 40);
                assert_eq!(reply.bytes[0], 40);
                assert!(check_range_reply(request, reply).is_ok());
            }
            other => panic!("{other:?}"),
        }
        assert!(matches!(tasks[1], StreamTask::From { id: 2, offset: 20, answer: 20 }));
        assert_eq!(r.outstanding(), vec![(1, OutstandingKind::Range), (2, OutstandingKind::From)]);
        assert!(r.complete(1));
        assert!(!r.complete(1), "a second answer is not wanted");
        assert!(r.is_outstanding(2));
        assert_eq!(r.stats(), StreamRunnerStats { ranges: 1, downloads: 1, completed: 1, ..Default::default() });
    }

    #[test]
    fn a_cancelled_request_drops_its_answer() {
        let mut r = runner(StreamFile::Seekable { size: 10 }, vec![0; 10]);
        r.dispatch(vec![StreamRequest::StreamFrom { id: 5, offset: 0 }]);
        let t = r.dispatch_one(StreamRequest::Cancel { id: 5 });
        assert!(matches!(t, StreamTask::Cancelled { id: 5 }));
        assert!(!r.complete(5));
        r.dispatch_one(StreamRequest::Cancel { id: 77 });
        assert_eq!(r.stats().cancelled, 1);
        assert_eq!(StreamRequest::Cancel { id: 3 }.id(), 3);
    }

    #[test]
    fn a_start_to_end_file_answers_only_a_download_from_the_start() {
        let mut r = runner(StreamFile::StartToEnd, vec![1; 10]);
        let tasks = r.dispatch(vec![
            StreamRequest::StreamFrom { id: 1, offset: 0 },
            StreamRequest::StreamFrom { id: 2, offset: 4 },
            StreamRequest::FetchRange { id: 3, range: StreamByteRange::From { start: 0 } },
        ]);
        assert!(matches!(tasks[0], StreamTask::From { id: 1, .. }));
        assert!(matches!(&tasks[1], StreamTask::Refused { id: 2, .. }));
        assert!(matches!(&tasks[2], StreamTask::Refused { id: 3, .. }));
        assert_eq!(r.stats().refused, 2);
        r.set_file(StreamFile::Seekable { size: 10 });
        assert_eq!(r.file(), StreamFile::Seekable { size: 10 });
    }

    #[test]
    fn requests_outside_a_seekable_file_are_refused() {
        let mut r = runner(StreamFile::Seekable { size: 10 }, vec![1; 10]);
        assert!(matches!(r.dispatch_one(StreamRequest::FetchRange { id: 1, range: StreamByteRange::From { start: 10 } }), StreamTask::Refused { .. }));
        assert!(matches!(r.dispatch_one(StreamRequest::StreamFrom { id: 2, offset: 10 }), StreamTask::Refused { .. }));
        assert!(r.outstanding().is_empty());
    }

    #[test]
    fn range_replies_are_checked() {
        let reply = |start: u64, n: usize, total: Option<u64>| RangeReply { start, bytes: vec![0; n], total_size: total, etag: None };
        let ft = StreamByteRange::FromTo { start: 10, end: 19 };
        assert!(check_range_reply(&ft, &reply(10, 10, Some(100))).is_ok());
        assert!(check_range_reply(&ft, &reply(10, 5, Some(100))).is_ok(), "a short answer is fine");
        assert!(check_range_reply(&ft, &reply(11, 5, Some(100))).is_err());
        assert!(check_range_reply(&ft, &reply(10, 11, Some(100))).is_err());
        assert!(check_range_reply(&ft, &reply(10, 0, Some(100))).is_err());
        assert!(check_range_reply(&ft, &reply(10, 10, Some(15))).is_err());
        let last = StreamByteRange::Last { length: 10 };
        assert!(check_range_reply(&last, &reply(90, 10, Some(100))).is_ok());
        assert!(check_range_reply(&last, &reply(80, 10, Some(100))).is_err());
        assert!(check_range_reply(&last, &reply(80, 10, None)).is_ok(), "no size: the answer's start is taken");
        assert!(check_range_reply(&StreamByteRange::Last { length: 0 }, &reply(0, 1, Some(100))).is_err());
    }
}

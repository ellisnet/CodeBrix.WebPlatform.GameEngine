//! Logging with levels: [`LogLevel`], the [`LogSink`] seam and [`EngineLogger`].
//!
//! The engine logs through ONE logger per thread (the browser has one main thread). The browser
//! module gives it a console sink; on the host the default sink keeps the most recent records in
//! memory ([`MemorySink`]), which is what tests read. [`warn_once`] logs a message once per key
//! (a missing picture, a missing glyph), however many frames ask.

use std::cell::RefCell;
use std::collections::{HashSet, VecDeque};

/// How important a log record is (the .NET LogLevel names).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LogLevel {
    /// The most detailed records.
    Trace,
    /// Records for debugging.
    Debug,
    /// The engine's ordinary progress.
    Information,
    /// Something is wrong but the engine carries on.
    Warning,
    /// Something failed.
    Error,
    /// Nothing is logged (as a level filter only).
    None,
}

impl LogLevel {
    /// The level's name.
    pub fn name(self) -> &'static str {
        match self {
            LogLevel::Trace => "Trace",
            LogLevel::Debug => "Debug",
            LogLevel::Information => "Information",
            LogLevel::Warning => "Warning",
            LogLevel::Error => "Error",
            LogLevel::None => "None",
        }
    }
}

/// Where log records go (the browser module writes them to the console).
pub trait LogSink {
    /// Writes one record.
    fn write(&mut self, level: LogLevel, message: &str);
}

/// One record kept by a [`MemorySink`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogRecord {
    /// The level.
    pub level: LogLevel,
    /// The message.
    pub message: String,
}

/// A sink that keeps the most recent records in memory (the default; tests read it).
#[derive(Debug)]
pub struct MemorySink {
    records: VecDeque<LogRecord>,
    capacity: usize,
}

impl MemorySink {
    /// The number of records kept by default.
    pub const DEFAULT_CAPACITY: usize = 256;

    /// A sink that keeps up to `capacity` records (the oldest are forgotten).
    pub fn new(capacity: usize) -> MemorySink {
        MemorySink { records: VecDeque::new(), capacity: capacity.max(1) }
    }
}

impl LogSink for MemorySink {
    fn write(&mut self, level: LogLevel, message: &str) {
        if self.records.len() == self.capacity {
            self.records.pop_front();
        }
        self.records.push_back(LogRecord { level, message: message.to_string() });
    }
}

/// The engine's logger: a level filter, a sink, and the keys already warned about.
pub struct EngineLogger {
    level: LogLevel,
    sink: Box<dyn LogSink>,
    memory: Option<MemorySink>,
    warned: HashSet<String>,
}

impl Default for EngineLogger {
    fn default() -> Self {
        EngineLogger {
            level: LogLevel::Warning,
            sink: Box::new(NullSink),
            memory: Some(MemorySink::new(MemorySink::DEFAULT_CAPACITY)),
            warned: HashSet::new(),
        }
    }
}

struct NullSink;

impl LogSink for NullSink {
    fn write(&mut self, _level: LogLevel, _message: &str) {}
}

impl EngineLogger {
    /// The lowest level that is logged (default Warning).
    pub fn level(&self) -> LogLevel {
        self.level
    }

    /// Sets the lowest level that is logged.
    pub fn set_level(&mut self, level: LogLevel) {
        self.level = level;
    }

    /// Sends records to a sink of the application's (the in-memory records stop).
    pub fn set_sink(&mut self, sink: Box<dyn LogSink>) {
        self.sink = sink;
        self.memory = None;
    }

    /// Goes back to the in-memory sink (empty).
    pub fn use_memory_sink(&mut self) {
        self.sink = Box::new(NullSink);
        self.memory = Some(MemorySink::new(MemorySink::DEFAULT_CAPACITY));
    }

    /// Whether a record of this level would be logged.
    pub fn is_enabled(&self, level: LogLevel) -> bool {
        level != LogLevel::None && level >= self.level && self.level != LogLevel::None
    }

    /// Logs a record.
    pub fn log(&mut self, level: LogLevel, message: &str) {
        if !self.is_enabled(level) {
            return;
        }
        match &mut self.memory {
            Some(memory) => memory.write(level, message),
            None => self.sink.write(level, message),
        }
    }

    /// Logs a warning once per key; returns whether it was logged now.
    pub fn warn_once(&mut self, key: &str, message: &str) -> bool {
        if !self.warned.insert(key.to_string()) {
            return false;
        }
        self.log(LogLevel::Warning, message);
        true
    }

    /// Forgets the keys warned about, so each warns once more.
    pub fn reset_warn_once(&mut self) {
        self.warned.clear();
    }

    /// Takes the records the in-memory sink holds (empty when a sink of the application's is set).
    pub fn take_records(&mut self) -> Vec<LogRecord> {
        match &mut self.memory {
            Some(memory) => memory.records.drain(..).collect(),
            None => Vec::new(),
        }
    }
}

thread_local! {
    static LOGGER: RefCell<EngineLogger> = RefCell::new(EngineLogger::default());
}

/// Runs `f` with this thread's logger (do not log from inside `f`'s sink).
pub fn with_logger<R>(f: impl FnOnce(&mut EngineLogger) -> R) -> R {
    LOGGER.with(|logger| f(&mut logger.borrow_mut()))
}

/// Logs a record through this thread's logger.
pub fn log(level: LogLevel, message: &str) {
    with_logger(|logger| logger.log(level, message));
}

/// Logs a warning through this thread's logger.
pub fn warn(message: &str) {
    log(LogLevel::Warning, message);
}

/// Logs a warning once per key through this thread's logger; returns whether it was logged now.
pub fn warn_once(key: &str, message: &str) -> bool {
    with_logger(|logger| logger.warn_once(key, message))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::Rc;

    struct SharedSink(Rc<RefCell<Vec<String>>>);

    impl LogSink for SharedSink {
        fn write(&mut self, level: LogLevel, message: &str) {
            self.0.borrow_mut().push(format!("{}: {}", level.name(), message));
        }
    }

    #[test]
    fn level_filter_and_memory_records() {
        let mut logger = EngineLogger::default();
        logger.log(LogLevel::Information, "hidden");
        logger.log(LogLevel::Warning, "shown");
        logger.log(LogLevel::None, "never");
        let records = logger.take_records();
        assert_eq!(records, vec![LogRecord { level: LogLevel::Warning, message: "shown".into() }]);
        logger.set_level(LogLevel::None);
        logger.log(LogLevel::Error, "nothing");
        assert!(logger.take_records().is_empty());
        logger.set_level(LogLevel::Trace);
        assert!(logger.is_enabled(LogLevel::Trace));
        assert_eq!(logger.level(), LogLevel::Trace);
    }

    #[test]
    fn warn_once_logs_each_key_once() {
        let mut logger = EngineLogger::default();
        assert!(logger.warn_once("k", "first"));
        assert!(!logger.warn_once("k", "again"));
        assert_eq!(logger.take_records().len(), 1);
        logger.reset_warn_once();
        assert!(logger.warn_once("k", "third"));
    }

    #[test]
    fn a_sink_of_the_application_receives_records() {
        let seen = Rc::new(RefCell::new(Vec::new()));
        let mut logger = EngineLogger::default();
        logger.set_sink(Box::new(SharedSink(seen.clone())));
        logger.log(LogLevel::Error, "boom");
        assert_eq!(seen.borrow().as_slice(), ["Error: boom"]);
        assert!(logger.take_records().is_empty());
        logger.use_memory_sink();
        logger.log(LogLevel::Error, "kept");
        assert_eq!(logger.take_records().len(), 1);
    }

    #[test]
    fn memory_sink_is_bounded() {
        let mut sink = MemorySink::new(2);
        sink.write(LogLevel::Warning, "a");
        sink.write(LogLevel::Warning, "b");
        sink.write(LogLevel::Warning, "c");
        assert_eq!(sink.records.len(), 2);
        assert_eq!(sink.records[0].message, "b");
    }

    #[test]
    fn thread_logger_helpers() {
        with_logger(|l| {
            l.take_records();
        });
        warn("plain");
        assert!(warn_once("helper-key", "once"));
        assert!(!warn_once("helper-key", "twice"));
        let records = with_logger(|l| l.take_records());
        assert_eq!(records.len(), 2);
    }
}

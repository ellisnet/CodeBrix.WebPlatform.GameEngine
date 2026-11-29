//! The game's log: one line per thing worth knowing ("screen: Title -> ShipSelect"), prefixed
//! `[BrixInvaders]`, sent to the engine's logger (the browser console once the frontend sets a
//! console sink) and kept, the last [`GameLog::CAPACITY`] lines, for tests and a self-test.

use std::collections::VecDeque;

use codebrix_gameengine::logging::{self, LogLevel};

/// The prefix of every line.
pub const PREFIX: &str = "[BrixInvaders] ";

/// The game's log (see the module documentation).
#[derive(Clone, Debug, Default)]
pub struct GameLog {
    lines: VecDeque<String>,
    total: u64,
}

impl GameLog {
    /// How many lines are kept.
    pub const CAPACITY: usize = 512;

    /// An empty log.
    pub fn new() -> GameLog {
        GameLog::default()
    }

    /// Writes a line (the prefix is added).
    pub fn write(&mut self, text: impl AsRef<str>) {
        let line = format!("{PREFIX}{}", text.as_ref());
        logging::log(LogLevel::Information, &line);
        if self.lines.len() >= Self::CAPACITY {
            self.lines.pop_front();
        }
        self.lines.push_back(line);
        self.total += 1;
    }

    /// The kept lines, oldest first.
    pub fn lines(&self) -> impl Iterator<Item = &str> {
        self.lines.iter().map(String::as_str)
    }

    /// Whether a kept line equals `line` (prefix included).
    pub fn contains(&self, line: &str) -> bool {
        self.lines.iter().any(|l| l == line)
    }

    /// Whether a kept line contains `text`.
    pub fn any_containing(&self, text: &str) -> bool {
        self.lines.iter().any(|l| l.contains(text))
    }

    /// How many lines were ever written.
    pub fn total(&self) -> u64 {
        self.total
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_are_prefixed_and_bounded() {
        let mut log = GameLog::new();
        for i in 0..(GameLog::CAPACITY + 10) {
            log.write(format!("line {i}"));
        }
        assert_eq!(log.lines().count(), GameLog::CAPACITY);
        assert_eq!(log.total(), (GameLog::CAPACITY + 10) as u64);
        assert!(log.contains("[BrixInvaders] line 10"));
        assert!(!log.contains("[BrixInvaders] line 9"));
        assert!(log.any_containing("line 521"));
    }
}

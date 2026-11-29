//! The pause system: [`PauseReasons`]. The engine is paused while ANY reason is set; each reason
//! is lifted only by what set it, so a hidden page's pause ends when the page is shown and the
//! game's own pause stays until the game resumes (the .NET window lifecycle's "resume only the
//! pause this helper made").

/// Why the engine is paused (bit flags).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct PauseReasons(u8);

impl PauseReasons {
    /// Not paused.
    pub const NONE: PauseReasons = PauseReasons(0);
    /// The game paused (`engine.pause()`).
    pub const GAME: PauseReasons = PauseReasons(1);
    /// The page is hidden (with `pause_when_hidden`).
    pub const PAGE_HIDDEN: PauseReasons = PauseReasons(2);
    /// The canvas lost the focus (with `pause_when_focus_lost`).
    pub const FOCUS_LOST: PauseReasons = PauseReasons(4);

    /// Whether every reason of `other` is set.
    pub fn contains(self, other: PauseReasons) -> bool {
        self.0 & other.0 == other.0
    }

    /// Whether no reason is set.
    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Sets a reason.
    pub fn insert(&mut self, other: PauseReasons) {
        self.0 |= other.0;
    }

    /// Clears a reason.
    pub fn remove(&mut self, other: PauseReasons) {
        self.0 &= !other.0;
    }

    /// The raw bits.
    pub fn bits(self) -> u8 {
        self.0
    }

    /// The names of the reasons set ("Game", "PageHidden", "FocusLost").
    pub fn names(self) -> Vec<&'static str> {
        let mut names = Vec::new();
        if self.contains(PauseReasons::GAME) {
            names.push("Game");
        }
        if self.contains(PauseReasons::PAGE_HIDDEN) {
            names.push("PageHidden");
        }
        if self.contains(PauseReasons::FOCUS_LOST) {
            names.push("FocusLost");
        }
        names
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reasons_combine_and_clear_separately() {
        let mut r = PauseReasons::NONE;
        assert!(r.is_empty());
        r.insert(PauseReasons::GAME);
        r.insert(PauseReasons::PAGE_HIDDEN);
        assert_eq!(r.names(), ["Game", "PageHidden"]);
        r.remove(PauseReasons::GAME);
        assert!(!r.is_empty());
        assert!(r.contains(PauseReasons::PAGE_HIDDEN));
        r.remove(PauseReasons::PAGE_HIDDEN);
        assert!(r.is_empty());
        r.insert(PauseReasons::FOCUS_LOST);
        assert_eq!(r.bits(), 4);
        assert_eq!(r.names(), ["FocusLost"]);
    }
}

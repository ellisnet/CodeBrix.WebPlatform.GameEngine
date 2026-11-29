//! The page's decisions, without a browser: whether a request that needs a USER ACTIVATION
//! (fullscreen, pointer lock) is made at all, and the screen wake lock's state across its
//! asynchronous answers.
//!
//! USER ACTIVATION. A browser grants fullscreen and pointer lock only inside a user's click, tap or
//! key press (and for a few seconds after one, until something uses it up). A gamepad button is
//! NOT a user activation, so a "Fullscreen" menu item chosen with the pad is refused - and the
//! browser answers with a rejected promise the page cannot catch through the released bindings,
//! which reaches the console as an error. The browser module therefore asks the browser itself
//! (`navigator.userActivation.isActive`) before every such request: when the page has no user
//! activation it does not ask, and tells the game (`Game::on_page_request_refused`) so the game
//! can show "press a key or click". A browser without `navigator.userActivation` is asked only
//! from inside a user action's own event handler.
//!
//! THE WAKE LOCK. `navigator.wakeLock.request` answers later; the page may ask again, or let go,
//! before it answers. [`WakeLockState`] makes sure exactly one lock is held while one is wanted:
//! a request is not repeated while one is pending, and a lock granted when none is wanted any more
//! (or one is held already) is released at once.

/// Whether a request that needs a user activation is made: the browser's own answer when it gives
/// one (`navigator.userActivation.isActive`: `Some`), else whether the request comes from inside a
/// user action's event handler.
pub fn may_ask_for_user_action(user_activation: Option<bool>, in_user_event: bool) -> bool {
    user_activation.unwrap_or(in_user_event)
}

/// What the page must do next for the wake lock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WakeLockStep {
    /// Nothing.
    Nothing,
    /// Ask the browser for a lock (`navigator.wakeLock.request("screen")`).
    Request,
    /// Release the lock held.
    Release,
}

/// The screen wake lock's state: wanted or not, a request pending, a lock held.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WakeLockState {
    wanted: bool,
    pending: bool,
    held: bool,
}

impl WakeLockState {
    /// Nothing wanted, nothing held.
    pub fn new() -> WakeLockState {
        WakeLockState::default()
    }

    /// The game wants the screen kept awake (true) or not.
    pub fn set_wanted(&mut self, on: bool) -> WakeLockStep {
        self.wanted = on;
        if on {
            self.request_if_needed()
        } else if self.held {
            self.held = false;
            WakeLockStep::Release
        } else {
            // A pending request is released when it is granted (`granted` answers false).
            WakeLockStep::Nothing
        }
    }

    /// The browser granted a lock: true to keep it, false to release it at once (none is wanted
    /// any more, or one is held already).
    pub fn granted(&mut self) -> bool {
        self.pending = false;
        if self.wanted && !self.held {
            self.held = true;
            true
        } else {
            false
        }
    }

    /// The browser refused the request (a hidden page, a setting).
    pub fn refused(&mut self) {
        self.pending = false;
    }

    /// The browser released the lock by itself (the page was hidden).
    pub fn released_by_browser(&mut self) {
        self.held = false;
    }

    /// The page is visible again: ask again when one is wanted and none is held or pending.
    pub fn shown(&mut self) -> WakeLockStep {
        if self.wanted {
            self.request_if_needed()
        } else {
            WakeLockStep::Nothing
        }
    }

    fn request_if_needed(&mut self) -> WakeLockStep {
        if self.held || self.pending {
            WakeLockStep::Nothing
        } else {
            self.pending = true;
            WakeLockStep::Request
        }
    }

    /// Whether the game wants the screen kept awake.
    pub fn is_wanted(&self) -> bool {
        self.wanted
    }

    /// Whether a request is waiting for the browser's answer.
    pub fn is_pending(&self) -> bool {
        self.pending
    }

    /// Whether a lock is held.
    pub fn is_held(&self) -> bool {
        self.held
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_needing_a_user_action_follows_the_browsers_own_answer() {
        assert!(may_ask_for_user_action(Some(true), false), "a key a moment ago: still active");
        assert!(!may_ask_for_user_action(Some(false), true), "the browser says no activation: never ask");
        assert!(!may_ask_for_user_action(Some(false), false), "a gamepad press is no user activation");
        assert!(may_ask_for_user_action(None, true), "no userActivation in this browser: inside a user event only");
        assert!(!may_ask_for_user_action(None, false));
    }

    #[test]
    fn two_requests_before_the_first_answer_hold_one_lock() {
        let mut w = WakeLockState::new();
        assert_eq!(w.set_wanted(true), WakeLockStep::Request);
        assert_eq!(w.set_wanted(true), WakeLockStep::Nothing, "still pending: not asked twice");
        assert!(w.granted());
        assert!(w.is_held() && !w.is_pending());
        // A second grant (two requests made anyway) is released at once.
        assert!(!w.granted());
        assert_eq!(w.set_wanted(false), WakeLockStep::Release);
        assert!(!w.is_held());
    }

    #[test]
    fn letting_go_while_a_request_is_pending_releases_the_lock_when_it_comes() {
        let mut w = WakeLockState::new();
        assert_eq!(w.set_wanted(true), WakeLockStep::Request);
        assert_eq!(w.set_wanted(false), WakeLockStep::Nothing);
        assert!(!w.granted(), "granted after the game let go: released at once");
        assert!(!w.is_held() && !w.is_pending());
    }

    #[test]
    fn a_lock_the_browser_released_is_taken_again_when_the_page_is_shown() {
        let mut w = WakeLockState::new();
        w.set_wanted(true);
        assert!(w.granted());
        w.released_by_browser();
        assert_eq!(w.shown(), WakeLockStep::Request);
        assert_eq!(w.shown(), WakeLockStep::Nothing, "pending");
        w.refused();
        assert_eq!(w.shown(), WakeLockStep::Request, "refused: asked again at the next showing");
        w.set_wanted(false);
        assert_eq!(w.shown(), WakeLockStep::Nothing);
    }
}

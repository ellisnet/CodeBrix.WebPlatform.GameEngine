//! The page around the game: fullscreen, pointer lock (of the CANVAS: the canvas host then hands
//! its layers the browser's own movement), cursor hiding, the screen wake lock (web-sys's released
//! `WakeLock` declarations), page visibility and focus, the canvas losing the keyboard focus,
//! external links (a new tab whose page has no opener, http and https only, answering whether the
//! browser opened it) and the console log sink. Everything is web-sys; there is no JavaScript of
//! the crate's own.
//!
//! Fullscreen and pointer lock need a USER ACTIVATION: before asking, the page asks the browser
//! whether it has one (`navigator.userActivation.isActive`, a released web-sys binding); without
//! one nothing is asked (the browser would refuse with a rejected promise that reaches the console
//! as an error) and the caller tells the game ([`PageRequestOutcome::NeedsUserAction`]). See
//! [`crate::browser_support::page`].

use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Element, EventTarget, HtmlElement, VisibilityState, WakeLockSentinel, WakeLockType};

use crate::browser_support::links::{openable_link, LinkOutcome, LINK_TARGET};
use crate::browser_support::page::{may_ask_for_user_action, WakeLockState, WakeLockStep};
use crate::logging::{LogLevel, LogSink};

/// A [`LogSink`] that writes to the browser's console (`console.debug` / `log` / `warn` /
/// `error` by level).
#[derive(Clone, Copy, Debug, Default)]
pub struct ConsoleLogSink;

impl LogSink for ConsoleLogSink {
    fn write(&mut self, level: LogLevel, message: &str) {
        let text = JsValue::from_str(&format!("[game engine] {message}"));
        match level {
            LogLevel::Trace | LogLevel::Debug => web_sys::console::debug_1(&text),
            LogLevel::Information => web_sys::console::log_1(&text),
            LogLevel::Warning => web_sys::console::warn_1(&text),
            LogLevel::Error => web_sys::console::error_1(&text),
            _ => {}
        }
    }
}

/// Sends the engine's log to the browser's console (the game host does it when it is made).
pub fn use_console_log() {
    crate::logging::with_logger(|l| l.set_sink(Box::new(ConsoleLogSink)));
}

/// One event listener the page services added, removed when they are dropped.
struct Listener {
    target: EventTarget,
    kind: &'static str,
    callback: Closure<dyn FnMut(web_sys::Event)>,
}

impl Drop for Listener {
    fn drop(&mut self) {
        let _ = self.target.remove_event_listener_with_callback(self.kind, self.callback.as_ref().unchecked_ref());
    }
}

/// Something the page reports to the engine.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PageSignal {
    /// The page was hidden (another tab, the window minimised).
    Hidden,
    /// The page is visible again.
    Shown,
    /// The page's window lost the focus.
    FocusLost,
    /// The page's window has the focus again.
    FocusGained,
    /// The CANVAS lost the keyboard focus to something else on the page (a pane's button, Tab):
    /// a key held now is released elsewhere - the engine lets go of what is held, without a pause.
    CanvasFocusLeft,
}

/// What became of a request that needs a user activation (fullscreen or pointer lock on).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageRequestOutcome {
    /// Asked of the browser (it may still refuse - a setting, an iframe without permission - and
    /// says so on the console).
    Asked,
    /// Not asked: the page has no user activation (the request came from a gamepad button, a
    /// timer, a frame), and the browser would refuse it. Tell the game.
    NeedsUserAction,
    /// Nothing to do (no element yet, already in that state, or the request lets go).
    Nothing,
}

/// Where the screen wake lock stands (for a statistics line or a self-test).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WakeLockStatus {
    /// The game wants the screen kept awake.
    pub wanted: bool,
    /// A request waits for the browser's answer.
    pub pending: bool,
    /// A lock is held.
    pub held: bool,
    /// Locks granted by the browser since the page services were made.
    pub granted: u64,
    /// Locks released (by the page, or at once because one was not wanted any more).
    pub released: u64,
}

#[derive(Default)]
struct WakeLock {
    state: WakeLockState,
    sentinel: Option<WakeLockSentinel>,
    granted: u64,
    released: u64,
}

/// The page services of one game canvas (see the module documentation).
#[derive(Default)]
pub struct PageServices {
    listeners: Vec<Listener>,
    canvas_id: String,
    container: Option<Element>,
    wake: Rc<RefCell<WakeLock>>,
}

impl PageServices {
    /// Nothing attached yet.
    pub fn new() -> PageServices {
        PageServices::default()
    }

    /// The id of the canvas element (pointer lock and the cursor) and the element around it
    /// (fullscreen).
    pub fn set_elements(&mut self, canvas_id: &str, container: Option<Element>) {
        self.canvas_id = canvas_id.to_string();
        if container.is_some() {
            self.container = container;
        }
    }

    /// The canvas element (looked up by its id), once it is in the page.
    pub fn canvas(&self) -> Option<Element> {
        canvas_by_id(&self.canvas_id)
    }

    /// Attaches the page listeners (visibility, window focus, and the canvas losing the keyboard
    /// focus - `focusout` on the element around it); `signal` receives what they report (never
    /// during this call). A second call replaces the listeners. Answers whether the page is
    /// hidden NOW (the listeners report only changes).
    pub fn attach(&mut self, signal: Rc<dyn Fn(PageSignal)>) -> bool {
        self.listeners.clear();
        let Some(window) = web_sys::window() else { return false };
        let Some(document) = window.document() else { return false };
        let wake = self.wake.clone();
        {
            let signal = signal.clone();
            let document2 = document.clone();
            self.listen(document.clone().into(), "visibilitychange", move |_| {
                if document2.visibility_state() == VisibilityState::Hidden {
                    signal(PageSignal::Hidden);
                } else {
                    signal(PageSignal::Shown);
                    // A wake lock is released by the browser while the page is hidden: take it again.
                    wake_shown(&wake);
                }
            });
        }
        // The canvas losing the focus to another element of the page (focusout bubbles from the
        // canvas to the element around it; a window blur is reported as FocusLost already).
        if let Some(around) = self.container.clone().or_else(|| self.canvas()) {
            let signal = signal.clone();
            self.listen(around.into(), "focusout", move |_| signal(PageSignal::CanvasFocusLeft));
        }
        {
            let signal = signal.clone();
            self.listen(window.clone().into(), "blur", move |_| signal(PageSignal::FocusLost));
        }
        {
            let signal = signal.clone();
            self.listen(window.clone().into(), "focus", move |_| signal(PageSignal::FocusGained));
        }
        document.visibility_state() == VisibilityState::Hidden
    }

    /// Removes the page listeners (the canvas went away; [`attach`](Self::attach) adds them again).
    pub fn detach(&mut self) {
        self.listeners.clear();
    }

    fn listen(&mut self, target: EventTarget, kind: &'static str, f: impl FnMut(web_sys::Event) + 'static) {
        let callback = Closure::<dyn FnMut(web_sys::Event)>::new(f);
        if target.add_event_listener_with_callback(kind, callback.as_ref().unchecked_ref()).is_ok() {
            self.listeners.push(Listener { target, kind, callback });
        }
    }

    /// The element taken fullscreen: the one around the canvas (or the canvas).
    fn fullscreen_target(&self) -> Option<Element> {
        self.container.clone().or_else(|| self.canvas())
    }

    /// Fullscreen on (the element around the canvas; needs a user activation, see the module
    /// documentation) or off (only when it is THIS game's element that is fullscreen: another
    /// part of the page's fullscreen is left alone). `in_user_event`: the request comes from inside
    /// a user action's own event handler (used only where the browser has no
    /// `navigator.userActivation`).
    pub fn set_fullscreen(&self, on: bool, in_user_event: bool) -> PageRequestOutcome {
        let Some(document) = web_sys::window().and_then(|w| w.document()) else { return PageRequestOutcome::Nothing };
        if on {
            let Some(element) = self.fullscreen_target() else { return PageRequestOutcome::Nothing };
            if document.fullscreen_element().is_some_and(|e| e == element) {
                return PageRequestOutcome::Nothing;
            }
            if !may_ask_for_user_action(user_activation(), in_user_event) {
                return PageRequestOutcome::NeedsUserAction;
            }
            if element.request_fullscreen().is_err() {
                crate::logging::warn("the browser refused fullscreen");
            }
            PageRequestOutcome::Asked
        } else {
            if self.is_fullscreen() {
                document.exit_fullscreen();
            }
            PageRequestOutcome::Nothing
        }
    }

    /// Whether THIS game's element (the one around its canvas) is shown fullscreen.
    pub fn is_fullscreen(&self) -> bool {
        let shown = web_sys::window().and_then(|w| w.document()).and_then(|d| d.fullscreen_element());
        match (shown, self.fullscreen_target()) {
            (Some(shown), Some(ours)) => shown == ours || self.canvas().is_some_and(|c| c == shown),
            _ => false,
        }
    }

    /// Locks the pointer to the canvas (relative mouse; needs a user activation, as
    /// [`set_fullscreen`](Self::set_fullscreen)) or releases it (only when it is locked to this
    /// canvas).
    pub fn set_pointer_lock(&self, on: bool, in_user_event: bool) -> PageRequestOutcome {
        let Some(document) = web_sys::window().and_then(|w| w.document()) else { return PageRequestOutcome::Nothing };
        if on {
            let Some(canvas) = self.canvas() else { return PageRequestOutcome::Nothing };
            if self.is_pointer_locked() {
                return PageRequestOutcome::Nothing;
            }
            if !may_ask_for_user_action(user_activation(), in_user_event) {
                return PageRequestOutcome::NeedsUserAction;
            }
            canvas.request_pointer_lock();
            PageRequestOutcome::Asked
        } else {
            if self.is_pointer_locked() {
                document.exit_pointer_lock();
            }
            PageRequestOutcome::Nothing
        }
    }

    /// Whether the pointer is locked to the canvas.
    pub fn is_pointer_locked(&self) -> bool {
        let locked = web_sys::window().and_then(|w| w.document()).and_then(|d| d.pointer_lock_element());
        matches!((locked, self.canvas()), (Some(l), Some(c)) if l == c)
    }

    /// Hides (true) or shows the cursor over the canvas.
    pub fn set_cursor_hidden(&self, hidden: bool) {
        let Some(canvas) = self.canvas().and_then(|c| c.dyn_into::<HtmlElement>().ok()) else { return };
        let style = canvas.style();
        let _ = if hidden { style.set_property("cursor", "none") } else { style.remove_property("cursor").map(|_| ()) };
    }

    /// Keeps the screen awake (true) or lets it sleep. Exactly one lock is held while one is
    /// wanted, whatever the order of the browser's answers (see
    /// [`crate::browser_support::page::WakeLockState`]). Where the browser has no screen wake lock
    /// it does nothing and says so once.
    pub fn set_wake_lock(&self, on: bool) {
        let step = self.wake.borrow_mut().state.set_wanted(on);
        wake_step(&self.wake, step);
    }

    /// Where the screen wake lock stands.
    pub fn wake_lock_status(&self) -> WakeLockStatus {
        let w = self.wake.borrow();
        WakeLockStatus { wanted: w.state.is_wanted(), pending: w.state.is_pending(), held: w.state.is_held(), granted: w.granted, released: w.released }
    }

    /// Opens an external web page in a new tab, and cuts the new page's `opener` (it cannot reach
    /// back to the game's page). Only an absolute http or https address is opened
    /// ([`LinkOutcome::NotAWebPage`] otherwise); [`LinkOutcome::Blocked`] when the browser refused
    /// the tab (a request made outside a click, tap or key press). It opens WITHOUT the window
    /// feature `noopener`: with it `window.open` answers no window even when the tab opened, so a
    /// refusal could not be told; the referrer (the game's own address) is therefore sent.
    pub fn open_link(&self, url: &str) -> LinkOutcome {
        let Some(url) = openable_link(url) else {
            crate::logging::warn(&format!("\"{url}\" is not an http or https address: not opened"));
            return LinkOutcome::NotAWebPage;
        };
        let Some(window) = web_sys::window() else { return LinkOutcome::Blocked };
        match window.open_with_url_and_target(url, LINK_TARGET) {
            Ok(Some(opened)) => {
                // The new page must not reach back: no opener (what `noopener` would have done).
                let _ = opened.set_opener(&JsValue::NULL);
                LinkOutcome::of_window_open(true)
            }
            _ => {
                // An outcome the game is told of (Game::on_link_refused), not a fault: logged as information.
                crate::logging::log(crate::logging::LogLevel::Information, &format!("the browser did not open \"{url}\" (a new tab needs a click, tap or key press); the game is told"));
                LinkOutcome::of_window_open(false)
            }
        }
    }
}

fn canvas_by_id(id: &str) -> Option<Element> {
    if id.is_empty() {
        return None;
    }
    web_sys::window()?.document()?.get_element_by_id(id)
}

/// The browser's answer to "has the page a user activation now?" (`navigator.userActivation
/// .isActive`), or `None` where the browser has no `navigator.userActivation`.
fn user_activation() -> Option<bool> {
    let activation = web_sys::window()?.navigator().user_activation();
    let value: &JsValue = activation.as_ref();
    if value.is_undefined() || value.is_null() {
        return None;
    }
    Some(activation.is_active())
}

/// The page is shown again: a lock the browser let go of while it was hidden is taken again.
fn wake_shown(wake: &Rc<RefCell<WakeLock>>) {
    let step = {
        let mut w = wake.borrow_mut();
        if w.sentinel.as_ref().is_some_and(|s| s.released()) {
            w.sentinel = None;
            w.state.released_by_browser();
        }
        w.state.shown()
    };
    wake_step(wake, step);
}

fn release_sentinel(sentinel: WakeLockSentinel) {
    let promise = sentinel.release();
    wasm_bindgen_futures::spawn_local(async move {
        let _ = promise.await;
    });
}

fn wake_step(wake: &Rc<RefCell<WakeLock>>, step: WakeLockStep) {
    match step {
        WakeLockStep::Nothing => {}
        WakeLockStep::Release => {
            let sentinel = {
                let mut w = wake.borrow_mut();
                w.released += 1;
                w.sentinel.take()
            };
            if let Some(s) = sentinel {
                release_sentinel(s);
            }
        }
        WakeLockStep::Request => {
            let wake_lock = web_sys::window().map(|w| w.navigator().wake_lock());
            let supported = wake_lock.as_ref().is_some_and(|l| {
                let value: &JsValue = l.as_ref();
                !(value.is_undefined() || value.is_null())
            });
            let Some(wake_lock) = wake_lock.filter(|_| supported) else {
                wake.borrow_mut().state.refused();
                crate::logging::warn_once("wake-lock-unsupported", "this browser has no screen wake lock: the screen may sleep");
                return;
            };
            let promise = wake_lock.request(WakeLockType::Screen);
            let wake = wake.clone();
            wasm_bindgen_futures::spawn_local(async move {
                match promise.await {
                    Ok(sentinel) => {
                        let mut w = wake.borrow_mut();
                        w.granted += 1;
                        if w.state.granted() {
                            w.sentinel = Some(sentinel);
                        } else {
                            // Not wanted any more, or one is held already: let go of it at once.
                            w.released += 1;
                            drop(w);
                            release_sentinel(sentinel);
                        }
                    }
                    Err(_) => {
                        wake.borrow_mut().state.refused();
                        crate::logging::warn_once("wake-lock-refused", "the browser refused the screen wake lock (a hidden page, or a setting)");
                    }
                }
            });
        }
    }
}

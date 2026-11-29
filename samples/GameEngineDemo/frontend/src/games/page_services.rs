//! THE PAGE AROUND THE GAME: fullscreen (the element around the canvas), pointer lock (of the canvas: the mouse's
//! relative movement), the cursor hidden, the screen wake lock, and EXTERNAL LINKS - opened in a new tab whose page
//! has no opener; a link the browser refuses (asked for outside a click, tap or key press) is reported back to the
//! game (`Game::on_link_refused`). Fullscreen and pointer lock asked for with NO user activation (a gamepad menu
//! item: a pad press is none) are not asked of the browser at all; the game is told (`Game::on_page_request_refused`)
//! and shows "press a key or click". Keys: L opens the link, F fullscreen, P pointer lock, C the cursor, W the wake
//! lock.

use codebrix_gameengine::draw::DrawList;
use codebrix_gameengine::input::actions::{InputActionMap, InputBinding, InputBindingProfile};
use codebrix_gameengine::input::keyboard::KeyCode;
use codebrix_gameengine::math::{Color, Vector2};
use codebrix_gameengine::presentation::RenderResolution;
use codebrix_gameengine::engine::PageRequest;
use codebrix_gameengine::{Engine, EngineConfiguration, FixedUpdateStep, FrameTime, Game};

use super::hud;

/// The address the L key opens (the demo's own site: no network needed).
pub const LINK: &str = "http://localhost:5270/";

/// The engine's configuration: 320 x 180; a click or key starts it.
pub fn configuration() -> EngineConfiguration {
    EngineConfiguration { render_resolution: RenderResolution::Fixed { width: 320, height: 180 }, clear_color: Color::rgb(18, 26, 22), ..EngineConfiguration::default() }
}

/// The game.
pub struct PageGame {
    hud: DrawList,
    map: InputActionMap,
    /// Links asked for.
    pub links_asked: u32,
    /// Links the engine reported refused, in order.
    pub refused: Vec<String>,
    /// Whether the game asked for fullscreen, pointer lock, a hidden cursor, the wake lock.
    pub fullscreen: bool,
    /// Pointer lock asked for.
    pub pointer_lock: bool,
    /// Cursor hidden asked for.
    pub cursor_hidden: bool,
    /// Wake lock asked for.
    pub wake_lock: bool,
    /// The mouse's relative movement summed (pointer lock).
    pub relative: Vector2,
    /// Page requests the engine did not make for want of a user activation, in order.
    pub refused_requests: Vec<PageRequest>,
}

impl Default for PageGame {
    fn default() -> Self {
        let profile = InputBindingProfile::new("Page")
            .bind("Link", [InputBinding::key(KeyCode::KeyL)])
            .bind("Fullscreen", [InputBinding::key(KeyCode::KeyF)])
            .bind("Lock", [InputBinding::key(KeyCode::KeyP)])
            .bind("Cursor", [InputBinding::key(KeyCode::KeyC)])
            .bind("Wake", [InputBinding::key(KeyCode::KeyW)]);
        PageGame { hud: DrawList::new(), map: InputActionMap::new(profile), links_asked: 0, refused: Vec::new(), fullscreen: false, pointer_lock: false, cursor_hidden: false, wake_lock: false, relative: Vector2::ZERO, refused_requests: Vec::new() }
    }
}

impl PageGame {
    /// Asks for the link (from a key press, or - the self-test's refusal - from no user action at all).
    pub fn open_link(&mut self, engine: &mut Engine) {
        self.links_asked += 1;
        let _ = engine.open_link(LINK);
    }
}

impl Game for PageGame {
    fn on_fixed_update(&mut self, engine: &mut Engine, step: FixedUpdateStep) {
        self.map.update(&mut engine.input, step.delta_seconds);
        if self.map.was_pressed("Link") {
            self.open_link(engine);
        }
        if self.map.was_pressed("Fullscreen") {
            self.fullscreen = !self.fullscreen;
            engine.request_fullscreen(self.fullscreen);
        }
        if self.map.was_pressed("Lock") {
            self.pointer_lock = !self.pointer_lock;
            engine.request_pointer_lock(self.pointer_lock);
        }
        if self.map.was_pressed("Cursor") {
            self.cursor_hidden = !self.cursor_hidden;
            engine.set_cursor_hidden(self.cursor_hidden);
        }
        if self.map.was_pressed("Wake") {
            self.wake_lock = !self.wake_lock;
            engine.set_wake_lock(self.wake_lock);
        }
        self.relative += engine.input.mouse.relative_delta();
    }

    fn on_link_refused(&mut self, _engine: &mut Engine, url: &str) {
        self.refused.push(url.to_string());
    }

    fn on_page_request_refused(&mut self, _engine: &mut Engine, request: PageRequest) {
        // Not granted: what the game asked for did not happen (a menu would say "press a key or click").
        match request {
            PageRequest::Fullscreen => self.fullscreen = false,
            PageRequest::PointerLock => self.pointer_lock = false,
            _ => {}
        }
        self.refused_requests.push(request);
    }

    fn on_render(&mut self, engine: &mut Engine, _frame: &FrameTime) {
        let l = &mut self.hud;
        l.clear();
        if engine.is_waiting_for_start() {
            hud::line(l, "Click or press a key to begin", 90.0, 90.0, 11.0, Color::WHITE);
        }
        hud::lines(l, &[
            "L link   F fullscreen   P pointer lock   C cursor   W wake lock".to_string(),
            format!("links asked {}   refused {}", self.links_asked, self.refused.len()),
            format!("last refused: {}", self.refused.last().map(String::as_str).unwrap_or("-")),
            format!("asked: fullscreen {}  pointer lock {}  cursor hidden {}  wake lock {}", self.fullscreen, self.pointer_lock, self.cursor_hidden, self.wake_lock),
            format!("relative mouse {:.0}, {:.0}", self.relative.x, self.relative.y),
            match self.refused_requests.last() {
                Some(r) => format!("{r:?} needs a click or a key press: press F (a gamepad button cannot ask for it)"),
                None => String::new(),
            },
        ]);
        let snapshot = l.publish();
        engine.submit(10, snapshot);
    }
}

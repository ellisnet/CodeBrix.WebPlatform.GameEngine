//! THE SLIDER PUZZLE (a sample game): fifteen numbered tiles and a gap on a 4 x 4 board, drawn with the draw list's
//! shapes and text, each tile a HIT REGION. Click a tile next to the gap (or press an arrow key) to slide it; put
//! them in order. "Shuffle" makes a random but solvable board (random legal moves from the solved one, a seeded
//! generator of the game's own).

use codebrix_gameengine::draw::{DrawList, RectangleOptions, TextOptions};
use codebrix_gameengine::input::keyboard::KeyCode;
use codebrix_gameengine::input::mouse::{MouseButton, MouseEventKind};
use codebrix_gameengine::math::Color;
use codebrix_gameengine::presentation::RenderResolution;
use codebrix_gameengine::{Engine, EngineConfiguration, FixedUpdateStep, FrameTime, Game};

use super::hud;

/// The board's side.
pub const SIDE: usize = 4;
/// A tile's size on the playfield.
pub const CELL: f32 = 38.0;
/// The board's top-left corner.
pub const ORIGIN: (f32, f32) = (84.0, 14.0);

/// The engine's configuration: 320 x 180; starts at once.
pub fn configuration() -> EngineConfiguration {
    EngineConfiguration { render_resolution: RenderResolution::Fixed { width: 320, height: 180 }, wait_for_start_action: false, clear_color: Color::rgb(30, 26, 22), ..EngineConfiguration::default() }
}

/// The game.
pub struct Slider {
    hud: DrawList,
    /// The board, row by row; 0 is the gap.
    pub board: [u8; SIDE * SIDE],
    /// Moves made.
    pub moves: u32,
    seed: u32,
}

impl Default for Slider {
    fn default() -> Self {
        let mut board = [0u8; SIDE * SIDE];
        for (i, b) in board.iter_mut().enumerate() {
            *b = ((i + 1) % (SIDE * SIDE)) as u8;
        }
        Slider { hud: DrawList::new(), board, moves: 0, seed: 12345 }
    }
}

impl Slider {
    /// The centre of a cell on the playfield.
    pub fn cell_centre(index: usize) -> (f32, f32) {
        let (c, r) = ((index % SIDE) as f32, (index / SIDE) as f32);
        (ORIGIN.0 + c * CELL + CELL / 2.0, ORIGIN.1 + r * CELL + CELL / 2.0)
    }

    fn gap(&self) -> usize {
        self.board.iter().position(|&b| b == 0).unwrap_or(0)
    }

    /// Whether the tiles are in order.
    pub fn is_solved(&self) -> bool {
        self.board.iter().enumerate().all(|(i, &b)| b as usize == (i + 1) % (SIDE * SIDE))
    }

    /// Slides the tile at `index` into the gap when it is next to it; whether it moved.
    pub fn slide(&mut self, index: usize) -> bool {
        let gap = self.gap();
        let (gc, gr, c, r) = (gap % SIDE, gap / SIDE, index % SIDE, index / SIDE);
        if gc.abs_diff(c) + gr.abs_diff(r) != 1 {
            return false;
        }
        self.board.swap(gap, index);
        self.moves += 1;
        true
    }

    /// The cell that slides INTO the gap for an arrow (the tile on the opposite side moves).
    fn neighbour_for(&self, key: KeyCode) -> Option<usize> {
        let gap = self.gap();
        let (c, r) = ((gap % SIDE) as i32, (gap / SIDE) as i32);
        let (dc, dr) = match key {
            KeyCode::ArrowLeft => (1, 0),
            KeyCode::ArrowRight => (-1, 0),
            KeyCode::ArrowUp => (0, 1),
            KeyCode::ArrowDown => (0, -1),
            _ => return None,
        };
        let (nc, nr) = (c + dc, r + dr);
        (0..SIDE as i32).contains(&nc).then_some(())?;
        (0..SIDE as i32).contains(&nr).then_some(())?;
        Some(nr as usize * SIDE + nc as usize)
    }

    /// Shuffles with `n` random legal moves (always solvable).
    pub fn shuffle(&mut self, n: u32) {
        for _ in 0..n {
            self.seed = self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let gap = self.gap();
            let options: Vec<usize> = (0..SIDE * SIDE).filter(|&i| (i % SIDE).abs_diff(gap % SIDE) + (i / SIDE).abs_diff(gap / SIDE) == 1).collect();
            let pick = options[(self.seed >> 16) as usize % options.len()];
            self.board.swap(gap, pick);
        }
        self.moves = 0;
    }
}

impl Game for Slider {
    fn on_fixed_update(&mut self, engine: &mut Engine, _step: FixedUpdateStep) {
        for event in engine.input.mouse.events().to_vec() {
            if event.kind == MouseEventKind::ButtonPressed(MouseButton::Left) {
                if let Some(region) = engine.frame_output().hit_test(event.position.x, event.position.y) {
                    if let Some(i) = region.id.strip_prefix("cell-").and_then(|n| n.parse::<usize>().ok()) {
                        self.slide(i);
                    }
                }
            }
        }
        for key in [KeyCode::ArrowLeft, KeyCode::ArrowRight, KeyCode::ArrowUp, KeyCode::ArrowDown] {
            if engine.input.keyboard.was_pressed_this_frame(key) {
                if let Some(i) = self.neighbour_for(key) {
                    self.slide(i);
                }
            }
        }
    }

    fn on_render(&mut self, engine: &mut Engine, _frame: &FrameTime) {
        let solved = self.is_solved();
        let l = &mut self.hud;
        l.clear();
        let ui = hud::ui();
        l.rectangle(ORIGIN.0 + CELL * 2.0, ORIGIN.1 + CELL * 2.0, CELL * 4.0 + 6.0, CELL * 4.0 + 6.0, Color::rgb(70, 50, 35), RectangleOptions { corner_radius: 6.0, ..RectangleOptions::default() });
        for (i, &b) in self.board.iter().enumerate() {
            if b == 0 {
                continue;
            }
            let (x, y) = Slider::cell_centre(i);
            let home = b as usize == i + 1;
            l.rectangle(x, y, CELL - 4.0, CELL - 4.0, if home { Color::rgb(230, 190, 110) } else { Color::rgb(200, 150, 90) }, RectangleOptions { stroke: Color::rgb(90, 60, 30), stroke_width: 1.5, corner_radius: 5.0, ..RectangleOptions::default() });
            l.text(&b.to_string(), x, y, &ui, 16.0, Color::rgb(60, 35, 15), TextOptions::default());
            l.hit_region(x, y, CELL - 4.0, CELL - 4.0, &format!("cell-{i}"));
        }
        hud::line(l, &format!("moves {}", self.moves), 6.0, 10.0, 10.0, Color::WHITE);
        if solved {
            hud::line(l, "In order!", 6.0, 24.0, 12.0, Color::YELLOW);
        }
        let snapshot = l.publish();
        engine.submit(10, snapshot);
    }
}

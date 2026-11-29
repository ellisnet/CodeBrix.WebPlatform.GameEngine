//! THE COORDINATE-SYSTEM TEST (a sample game in the spirit of the .NET repository's): a 5 x 5 layer in each of the
//! seven coordinate systems - orthogonal, isometric rhombic and axial, hexagonal axial flat-top and pointed-top,
//! oblique right and left - one shown at a time (keys 1 to 7, or Tab for the next); a click picks the cell under the
//! pointer (the view's screen-to-cell mapping) and lights it; the cell's neighbours are tinted.

use codebrix_gameengine::draw::DrawList;
use codebrix_gameengine::ids::LayerId;
use codebrix_gameengine::input::keyboard::KeyCode;
use codebrix_gameengine::input::mouse::{MouseButton, MouseEventKind};
use codebrix_gameengine::math::{Color, Point, Size, Vector2};
use codebrix_gameengine::presentation::RenderResolution;
use codebrix_gameengine::scene::CoordinateSystemType;
use codebrix_gameengine::{Engine, EngineConfiguration, FixedUpdateStep, FrameTime, Game};

use super::{art, hud};

/// The cells a side.
pub const SIDE: i32 = 5;

/// The engine's configuration: 320 x 180; starts at once (no sound here).
pub fn configuration() -> EngineConfiguration {
    EngineConfiguration { render_resolution: RenderResolution::Fixed { width: 320, height: 180 }, wait_for_start_action: false, clear_color: Color::rgb(20, 20, 28), ..EngineConfiguration::default() }
}

/// The game.
#[derive(Default)]
pub struct CoordinatesGame {
    hud: DrawList,
    /// One layer per system, in `CoordinateSystemType::ALL` order.
    pub layers: Vec<(CoordinateSystemType, LayerId)>,
    /// The system shown.
    pub shown: usize,
    /// The last cell picked, and the system it was picked in.
    pub picked: Option<(CoordinateSystemType, Point)>,
}

impl CoordinatesGame {
    /// Makes the shapes sheet and the seven layers.
    pub fn build(&mut self, engine: &mut Engine) {
        let m = &mut engine.managers;
        let Ok(texture) = m.textures.register_rgba("shapes", art::SHAPES_W, art::SHAPES_H, art::shapes_sheet()) else { return };
        let sheet = m.tilesheets.add("shapes", texture, Size::new(art::SHAPES_W as i32, art::SHAPES_H as i32));
        if let Some(s) = m.tilesheets.get_mut(sheet) {
            s.default_region_mut().tile_size = Size::new(32, 32);
        }
        let Some(s) = m.tilesheets.get(sheet) else { return };
        let frames: Vec<_> = (0..5).map(|i| s.frame(i, 0)).collect();
        let scene = m.scenes.create_scene();
        for kind in CoordinateSystemType::ALL {
            let shape = match kind {
                CoordinateSystemType::Orthogonal => 0,
                CoordinateSystemType::IsometricRhombic | CoordinateSystemType::IsometricAxial => 1,
                CoordinateSystemType::HexAxialFlatTop => 2,
                CoordinateSystemType::HexAxialPointedTop => 3,
                _ => 4,
            };
            let (tw, th) = match kind {
                CoordinateSystemType::IsometricRhombic | CoordinateSystemType::IsometricAxial => (32.0, 16.0),
                _ => (24.0, 24.0),
            };
            let Some(sc) = m.scenes.scene_mut(scene) else { return };
            let id = sc.add_layer(SIDE as u32, SIDE as u32, tw, th, 0, 1.0, kind);
            if let Some(layer) = m.scenes.layer_mut(id) {
                for c in 0..SIDE {
                    for r in 0..SIDE {
                        if let Some(t) = layer.tile_mut(c, r) {
                            t.frame = Some(frames[shape]);
                            t.tint = Color::rgb(70 + 30 * c as u8, 90, 120 + 25 * r as u8);
                        }
                    }
                }
                layer.set_visible(false);
            }
            self.layers.push((kind, id));
        }
        self.show(engine, 0);
    }

    /// Shows one system's layer and centres the camera on it.
    pub fn show(&mut self, engine: &mut Engine, index: usize) {
        self.shown = index % self.layers.len().max(1);
        for (i, (_, id)) in self.layers.iter().enumerate() {
            if let Some(l) = engine.managers.scenes.layer_mut(*id) {
                l.set_visible(i == self.shown);
            }
        }
        let Some(&(_, id)) = self.layers.get(self.shown) else { return };
        let centre = engine.managers.scenes.layer(id).map(|l| l.layer_bounds_world_px().center()).unwrap_or_default();
        if let Some(view) = engine.managers.views.first_view() {
            if let Some(v) = engine.managers.views.view_mut(view) {
                v.camera_mut().center_on(centre);
                v.viewport_mut().snap_zoom(1.4);
            }
        }
    }

    /// The cell of the shown layer under a playfield point.
    pub fn cell_at(&self, engine: &Engine, at: Vector2) -> Option<Point> {
        let &(_, id) = self.layers.get(self.shown)?;
        let layer = engine.managers.scenes.layer(id)?;
        let view = engine.managers.views.view_at_screen_px(at)?;
        engine.managers.views.view(view)?.screen_px_to_tile_cell(layer, at)
    }

    /// The playfield point where a cell of the shown layer is drawn (its centre).
    pub fn cell_on_screen(&self, engine: &Engine, cell: Point) -> Option<Vector2> {
        let &(_, id) = self.layers.get(self.shown)?;
        let layer = engine.managers.scenes.layer(id)?;
        let view = engine.managers.views.first_view()?;
        let v = engine.managers.views.view(view)?;
        Some(v.world_px_to_screen_px(layer, layer.cell_bounds_world_px(cell).center()))
    }
}

impl Game for CoordinatesGame {
    fn on_fixed_update(&mut self, engine: &mut Engine, _step: FixedUpdateStep) {
        if self.layers.is_empty() {
            self.build(engine);
        }
        let keys = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4, KeyCode::Digit5, KeyCode::Digit6, KeyCode::Digit7];
        let pressed: Vec<usize> = keys.iter().enumerate().filter(|(_, k)| engine.input.keyboard.was_pressed_this_frame(**k)).map(|(i, _)| i).collect();
        if let Some(&i) = pressed.first() {
            self.show(engine, i);
        }
        if engine.input.keyboard.was_pressed_this_frame(KeyCode::Tab) {
            self.show(engine, self.shown + 1);
        }
        for event in engine.input.mouse.events().to_vec() {
            if event.kind == MouseEventKind::ButtonPressed(MouseButton::Left) {
                let kind = self.layers[self.shown].0;
                if let Some(cell) = self.cell_at(engine, event.position) {
                    self.picked = Some((kind, cell));
                    if let Some(l) = engine.managers.scenes.layer_mut(self.layers[self.shown].1) {
                        for c in 0..SIDE {
                            for r in 0..SIDE {
                                if let Some(t) = l.tile_mut(c, r) {
                                    t.tint = if (c, r) == (cell.x, cell.y) { Color::YELLOW } else { Color::rgb(70 + 30 * c as u8, 90, 120 + 25 * r as u8) };
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    fn on_render(&mut self, engine: &mut Engine, _frame: &FrameTime) {
        let l = &mut self.hud;
        l.clear();
        let name = self.layers.get(self.shown).map(|(k, _)| k.name()).unwrap_or("-");
        let picked = self.picked.map(|(k, p)| format!("{} cell {},{}", k.name(), p.x, p.y)).unwrap_or_else(|| "-".to_string());
        hud::lines(l, &[format!("{} ({} of 7): keys 1-7 or Tab", name, self.shown + 1), format!("picked: {picked}")]);
        let snapshot = l.publish();
        engine.submit(10, snapshot);
    }
}

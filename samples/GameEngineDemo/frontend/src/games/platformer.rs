//! THE PLATFORMER LEVEL (a sample game) on a TILED MAP of the sample's own (`Maps/meadow.tmx` with the external tile
//! set `meadow.tsx` and its picture), loaded by the engine's ASSET LOADER with a LOADING SCREEN (its progress drawn
//! by the game), imported into a scene (one layer per tile layer, collisions from the tiles' "collision"
//! properties, the object layer handed back as data: the player's spawn point and the goal). The runner (the scene
//! sheet's) collects coins (trigger tiles: each one taken off the map) and reaches the goal.

use codebrix_gameengine::animation::{Animator, Cycle, CycleType, FrameSequence};
use codebrix_gameengine::collision::{ColliderOwner, ContactKind, TileCollisionType};
use codebrix_gameengine::draw::{DrawList, RectangleOptions};
use codebrix_gameengine::engine::StartAction;
use codebrix_gameengine::ids::{LayerId, SpriteId};
use codebrix_gameengine::input::actions::InputActionMap;
use codebrix_gameengine::input::gamepad::GamepadStick;
use codebrix_gameengine::math::{Color, RectangleF, Size, Vector2};
use codebrix_gameengine::tiled::{TiledMap, TiledMapImport, TiledMapImportOptions};
use codebrix_gameengine::view::FollowTarget;
use codebrix_gameengine::{Engine, EngineConfiguration, EngineError, FixedUpdateStep, FrameTime, Game};

use super::{hud, scenes};

/// The map's files (paths in the backend's file source).
pub mod files {
    /// The map.
    pub const TMX: &str = "Maps/meadow.tmx";
    /// Its external tile set.
    pub const TSX: &str = "Maps/meadow.tsx";
    /// The tile set's picture.
    pub const PNG: &str = "Maps/maptiles.png";
}

/// The engine's configuration (the scenes': 320 x 180, pixel art, a click or key starts it).
pub fn configuration() -> EngineConfiguration {
    scenes::configuration()
}

/// The game.
#[derive(Default)]
pub struct Platformer {
    hud: DrawList,
    map: Option<InputActionMap>,
    /// The loading progress (0..1) and what is loading, while the assets load.
    pub progress: f64,
    /// Files loaded of all.
    pub loaded_files: (usize, usize),
    /// The import, once done.
    pub import: Option<TiledMapImport>,
    /// The ground and decor layers.
    pub layers: Vec<LayerId>,
    /// The runner.
    pub runner: Option<SpriteId>,
    /// Where it started (grid).
    pub spawn: Vector2,
    /// The goal (world px).
    pub goal: Option<RectangleF>,
    /// Coins collected.
    pub coins: u32,
    /// Coins on the map at the start.
    pub coins_total: u32,
    /// Whether the goal was reached.
    pub won: bool,
    /// The start action.
    pub started: Option<StartAction>,
    /// The import's error, if any.
    pub error: Option<String>,
}

impl Platformer {
    /// Imports the map (bytes the page loaded) with the tile set's texture, and places the runner at the map's
    /// "player" spawn object.
    pub fn import(&mut self, engine: &mut Engine, tmx: &[u8], tsx: &[u8], texture: codebrix_gameengine::ids::TextureId, texture_size: Size) -> Result<(), EngineError> {
        let tsx = tsx.to_vec();
        let map = TiledMap::from_bytes(tmx, &mut |source: &str| if source == "meadow.tsx" { Ok(tsx.clone()) } else { Err(EngineError::not_found(format!("the tile set {source}"))) })?;
        let frames = scenes::load_sheet(engine).ok_or_else(|| EngineError::invalid("the scene sheet"))?;
        let scene = engine.managers.scenes.create_scene();
        let import = map.import_into_managers("meadow", &mut engine.managers, scene, &mut |_set| Ok((texture, texture_size)), &TiledMapImportOptions::default())?;
        self.layers = import.layers.clone();
        let ground = *import.layers.first().ok_or_else(|| EngineError::invalid("the map has no layer"))?;

        // The spawn point and the goal are DATA of the object layer.
        for group in &import.object_groups {
            for o in &group.objects {
                match o.name.as_str() {
                    "player" => self.spawn = Vector2::new(o.bounds.x / 16.0, o.bounds.y / 16.0 - 1.0),
                    "goal" => self.goal = Some(o.bounds),
                    _ => {}
                }
            }
        }
        if let Some(l) = engine.managers.scenes.layer(ground) {
            self.coins_total = (0..24).flat_map(|c| (0..12).map(move |r| (c, r))).filter(|&(c, r)| l.tile(c, r).is_some_and(|t| t.frame.is_some_and(|f| (f.x, f.y) == (2, 1)))).count() as u32;
        }
        let m = &mut engine.managers;
        let runner = m.sprites.create_sprite(ground, frames.run[0], Some("runner"), None)?;
        if let Some(p) = m.sprites.get_mut(runner) {
            p.set_position(self.spawn)?;
            p.set_collision_type(TileCollisionType::Blocking);
            p.movement.set_acceleration(Vector2::new(0.0, 30.0));
            let mut animator = Animator::with_cycle(Cycle::new(FrameSequence::from_frames(frames.run, CycleType::Repeating), 0.12, "run"));
            animator.start_animation();
            p.animator = Some(animator);
        }
        if let Some(v) = m.views.first_view().and_then(|v| m.views.view_mut(v)) {
            v.camera_mut().set_world_bounds_px(Some(RectangleF::new(0.0, 0.0, import.map_size_px.width, import.map_size_px.height)));
            v.camera_mut().follow_centered(FollowTarget::Sprite(runner), None, true);
        }
        self.runner = Some(runner);
        self.import = Some(import);
        self.map = Some(InputActionMap::new(scenes::profile()));
        Ok(())
    }
}

impl Game for Platformer {
    fn on_started(&mut self, _engine: &mut Engine, action: StartAction) {
        self.started = Some(action);
    }

    fn on_fixed_update(&mut self, engine: &mut Engine, step: FixedUpdateStep) {
        let (Some(map), Some(runner)) = (self.map.as_mut(), self.runner) else { return };
        map.update(&mut engine.input, step.delta_seconds);
        let run = map.get_axis("Left", "Right", Some(GamepadStick::Left), false);
        let jump = map.was_pressed("Jump");
        if let Some(s) = engine.managers.sprites.get_mut(runner) {
            let v = s.movement.velocity();
            // A jump only from the ground (standing: no vertical speed).
            let grounded = v.y.abs() < 0.01;
            s.movement.set_velocity(Vector2::new(run * 6.0, if jump && grounded { -11.0 } else { v.y }));
            // The map's edges hold the runner in.
            let p = s.position();
            if p.x < 0.0 || p.x > 23.0 {
                let _ = s.set_position(Vector2::new(p.x.clamp(0.0, 23.0), p.y));
            }
        }
        // Coins: a trigger contact with a coin tile takes it off the map (water is a trigger too: it does nothing).
        for contact in engine.managers.collisions.take_contacts() {
            if contact.kind != ContactKind::Trigger {
                continue;
            }
            if let ColliderOwner::Tile(tile) = contact.second {
                let coin = engine.managers.scenes.layer(tile.layer).and_then(|l| l.tile(tile.column, tile.row)).is_some_and(|t| t.frame.is_some_and(|f| (f.x, f.y) == (2, 1)));
                if !coin {
                    continue;
                }
                if let Some(t) = engine.managers.scenes.layer_mut(tile.layer).and_then(|l| l.tile_mut(tile.column, tile.row)) {
                    if t.frame.is_some() {
                        t.frame = None;
                        t.collision_type = TileCollisionType::None;
                        self.coins += 1;
                    }
                }
            }
        }
        if let (Some(goal), Some(s)) = (self.goal, engine.managers.sprites.get(runner)) {
            let p = s.position() * 16.0 + Vector2::new(8.0, 8.0);
            if goal.contains(p) {
                self.won = true;
            }
        }
    }

    fn on_render(&mut self, engine: &mut Engine, _frame: &FrameTime) {
        let l = &mut self.hud;
        l.clear();
        if self.import.is_none() {
            // THE LOADING SCREEN: the asset loader's progress, drawn by the game.
            l.rectangle(160.0, 90.0, 320.0, 180.0, Color::rgb(20, 24, 40), RectangleOptions::default());
            hud::line(l, &format!("Loading the level... {} of {} files", self.loaded_files.0, self.loaded_files.1), 70.0, 80.0, 10.0, Color::WHITE);
            l.rectangle(160.0, 100.0, 182.0, 12.0, Color::rgb(60, 60, 80), RectangleOptions { corner_radius: 3.0, ..RectangleOptions::default() });
            let w = 180.0 * self.progress.clamp(0.0, 1.0) as f32;
            l.rectangle(70.0 + w / 2.0, 100.0, w, 10.0, Color::rgb(90, 200, 120), RectangleOptions { corner_radius: 3.0, ..RectangleOptions::default() });
        } else {
            if engine.is_waiting_for_start() {
                hud::line(l, "Click or press a key to begin", 90.0, 60.0, 11.0, Color::WHITE);
            }
            let status = if self.won { "LEVEL COMPLETE".to_string() } else { "reach the sign at the far right".to_string() };
            hud::lines(l, &[format!("coins {} of {}   {status}", self.coins, self.coins_total)]);
        }
        if let Some(e) = &self.error {
            hud::line(l, e, 6.0, 170.0, 8.0, Color::rgb(255, 120, 120));
        }
        let snapshot = l.publish();
        engine.submit(10, snapshot);
    }
}

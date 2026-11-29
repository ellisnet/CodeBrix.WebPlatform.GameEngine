//! SAVE AND RESTORE WITH THE PUBLIC API ONLY. The engine has no save or load (storage is the
//! developer's); this proves nothing stands in a developer's way. The Scenes world runs; "Save" reads its state
//! through public getters and fields into a plain struct of the PAGE's own (the tiles of both layers, the runner's
//! position, velocity, acceleration, frame and animation, the camera, the zoom, a timer, a value in the engine's
//! value bag, the game's own counters); "Restore" makes a FRESH engine and game (a new host) and puts that state
//! back through public setters only. Where a developer keeps the struct (local storage, a backend) is theirs.

use codebrix_gameengine::collision::TileCollisionType;
use codebrix_gameengine::ids::FrameRef;
use codebrix_gameengine::math::Vector2;
use codebrix_gameengine::timers::{TimerCycles, TimerType};
use codebrix_gameengine::value_bag::ValueKey;
use codebrix_gameengine::Engine;

use super::scenes::{self, ScenesGame, World};

/// The value-bag entry the demo keeps (a "best distance" a game might store).
pub fn best_key() -> ValueKey<f32> {
    ValueKey::new("best-distance")
}

/// One saved tile.
#[derive(Clone, Debug, PartialEq)]
pub struct SavedTile {
    /// Column.
    pub column: i32,
    /// Row.
    pub row: i32,
    /// Its picture.
    pub frame: Option<FrameRef>,
    /// Its collision type.
    pub collision: TileCollisionType,
}

/// The whole save (plain data of the page's own).
#[derive(Clone, Debug, PartialEq)]
pub struct SavedWorld {
    /// The ground layer's tiles that hold something.
    pub ground: Vec<SavedTile>,
    /// The runner's grid position.
    pub position: Vector2,
    /// Its velocity.
    pub velocity: Vector2,
    /// Its acceleration (gravity).
    pub acceleration: Vector2,
    /// Its frame.
    pub frame: FrameRef,
    /// Its animation's frame index and time in that frame.
    pub animation: (usize, f64),
    /// The camera's position (world px) and the view's zoom.
    pub camera: (Vector2, f32),
    /// Whether the collision boxes show.
    pub boxes: bool,
    /// The "drain" timer's elapsed seconds and ticks.
    pub timer: Option<(f64, u64)>,
    /// The value-bag entry.
    pub best: f32,
    /// The game's own counters (jumps, coins).
    pub counters: (u32, u32),
    /// The engine's time.
    pub time: f64,
}

/// Adds the demo's timer and value (what a game would have in its engine).
pub fn add_extras(engine: &mut Engine) {
    let _ = engine.managers.timers.add(Some("drain"), TimerType::PreCycle, TimerCycles::Repeating, 0.5);
    engine.managers.values.set(&best_key(), 0.0);
}

/// Reads the state (public getters and fields only).
pub fn save(game: &ScenesGame, engine: &Engine) -> Option<SavedWorld> {
    let world = game.world?;
    let m = &engine.managers;
    let layer = m.scenes.layer(world.ground)?;
    let mut ground = Vec::new();
    for c in 0..scenes::COLUMNS {
        for r in 0..scenes::ROWS {
            if let Some(t) = layer.tile(c, r) {
                if t.frame.is_some() || t.collision_type != TileCollisionType::None {
                    ground.push(SavedTile { column: c, row: r, frame: t.frame, collision: t.collision_type });
                }
            }
        }
    }
    let s = m.sprites.get(world.runner)?;
    let animation = s.animator.as_ref().map(|a| (a.frame_index(), a.elapsed_in_frame())).unwrap_or_default();
    let v = m.views.view(world.view)?;
    let timer = m.timers.find("drain").and_then(|id| m.timers.timer(id)).map(|t| (t.elapsed_seconds, t.tick_count));
    Some(SavedWorld {
        ground,
        position: s.position(),
        velocity: s.movement.velocity(),
        acceleration: s.movement.acceleration(),
        frame: s.frame(),
        animation,
        camera: (v.camera().position_px(), v.viewport().zoom()),
        boxes: layer.show_collision_boxes(),
        timer,
        best: m.values.get(&best_key(), 0.0),
        counters: (game.jumps, game.coins),
        time: engine.time(),
    })
}

/// Makes a FRESH game over a fresh engine and puts the saved state back (public setters only). The world is built
/// the same way as at first (the assets are not part of a save: the game loads them again), then every saved value
/// is set.
pub fn restore(engine: &mut Engine, saved: &SavedWorld) -> ScenesGame {
    let mut game = ScenesGame::default();
    let Some(frames) = scenes::load_sheet(engine) else { return game };
    let Some(world) = scenes::build_world(engine, frames) else { return game };
    add_extras(engine);
    apply(engine, world, saved);
    game.world = Some(world);
    game.jumps = saved.counters.0;
    game.coins = saved.counters.1;
    game
}

fn apply(engine: &mut Engine, world: World, saved: &SavedWorld) {
    let m = &mut engine.managers;
    if let Some(layer) = m.scenes.layer_mut(world.ground) {
        // Every cell from the save (a cell the save does not hold is empty).
        for c in 0..scenes::COLUMNS {
            for r in 0..scenes::ROWS {
                if let Some(t) = layer.tile_mut(c, r) {
                    t.frame = None;
                    t.collision_type = TileCollisionType::None;
                }
            }
        }
        for t in &saved.ground {
            if let Some(tile) = layer.tile_mut(t.column, t.row) {
                tile.frame = t.frame;
                tile.collision_type = t.collision;
            }
        }
        layer.set_show_collision_boxes(saved.boxes);
    }
    if let Some(s) = m.sprites.get_mut(world.runner) {
        let _ = s.set_position(saved.position);
        s.movement.set_velocity(saved.velocity);
        s.movement.set_acceleration(saved.acceleration);
        s.set_frame(saved.frame);
        if let Some(a) = s.animator.as_mut() {
            a.set_frame_index(saved.animation.0);
            a.set_elapsed_in_frame(saved.animation.1);
        }
    }
    m.collisions.forget_motion(codebrix_gameengine::collision::ColliderOwner::Sprite(world.runner));
    if let Some(v) = m.views.view_mut(world.view) {
        v.camera_mut().set_position_px(saved.camera.0);
        v.viewport_mut().snap_zoom(saved.camera.1);
    }
    if let (Some((elapsed, ticks)), Some(id)) = (saved.timer, m.timers.find("drain")) {
        if let Some(t) = m.timers.timer_mut(id) {
            t.elapsed_seconds = elapsed;
            t.tick_count = ticks;
        }
    }
    m.values.set(&best_key(), saved.best);
    engine.set_time(saved.time);
}

/// What differs between two saves (an empty list: the same), for the page and the self-test.
pub fn differences(a: &SavedWorld, b: &SavedWorld) -> Vec<String> {
    let mut out = Vec::new();
    if a.ground != b.ground {
        out.push(format!("tiles ({} and {})", a.ground.len(), b.ground.len()));
    }
    for (name, x, y) in [("position", a.position, b.position), ("velocity", a.velocity, b.velocity), ("acceleration", a.acceleration, b.acceleration), ("camera", a.camera.0, b.camera.0)] {
        if (x - y).length() > 1e-4 {
            out.push(format!("{name} {x:?} / {y:?}"));
        }
    }
    if a.frame != b.frame || a.animation.0 != b.animation.0 || (a.animation.1 - b.animation.1).abs() > 1e-9 {
        out.push(format!("animation {:?} {:?} / {:?} {:?}", a.frame, a.animation, b.frame, b.animation));
    }
    if (a.camera.1 - b.camera.1).abs() > 1e-6 || a.boxes != b.boxes || a.timer != b.timer || a.best != b.best || a.counters != b.counters || (a.time - b.time).abs() > 1e-9 {
        out.push(format!("zoom/boxes/timer/value/counters/time {:?} / {:?}", (a.camera.1, a.boxes, a.timer, a.best, a.counters, a.time), (b.camera.1, b.boxes, b.timer, b.best, b.counters, b.time)));
    }
    out
}

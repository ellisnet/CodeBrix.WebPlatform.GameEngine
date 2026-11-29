//! SCENES: a scene of tile layers drawn by the engine itself (Mode A) - a far background layer with PARALLAX 0.5
//! that WRAPS horizontally, the ground layer with blocking tiles and a trigger coin, an ANIMATED runner sprite that
//! MOVES with velocity and gravity and COLLIDES with the blocks (collision boxes drawn for debugging), a CAMERA
//! that follows it, ZOOM, and SPLIT VIEWS (two cameras side by side). Arrows / A-D run, Space jumps, Z and X zoom,
//! B shows the collision boxes, V splits the view.

use codebrix_gameengine::animation::{Animator, Cycle, CycleType, FrameSequence};
use codebrix_gameengine::collision::{ContactKind, TileCollisionType};
use codebrix_gameengine::draw::DrawList;
use codebrix_gameengine::engine::StartAction;
use codebrix_gameengine::ids::{FrameRef, LayerId, SpriteId, ViewId};
use codebrix_gameengine::input::actions::{InputActionMap, InputBinding, InputBindingProfile};
use codebrix_gameengine::input::gamepad::{GamepadButton, GamepadStick, StickDirection};
use codebrix_gameengine::input::keyboard::KeyCode;
use codebrix_gameengine::math::{Color, RectangleF, Size, Vector2};
use codebrix_gameengine::presentation::{RenderResolution, RenderScalingFilter};
use codebrix_gameengine::scene::CoordinateSystemType;
use codebrix_gameengine::view::FollowTarget;
use codebrix_gameengine::{Engine, EngineConfiguration, FixedUpdateStep, FrameTime, Game};

use super::{art, hud};

/// The ground layer's size in cells.
pub const COLUMNS: i32 = 60;
/// Its rows.
pub const ROWS: i32 = 12;
/// The column of the block that stops the runner.
pub const BLOCK_COLUMN: i32 = 14;
/// Where the runner starts (grid).
pub const START: (f32, f32) = (5.0, 5.0);

/// The engine's configuration: 320 x 180, NearestNeighbor (pixel art), a click or key starts it.
pub fn configuration() -> EngineConfiguration {
    EngineConfiguration { render_resolution: RenderResolution::Fixed { width: 320, height: 180 }, scaling_filter: RenderScalingFilter::NearestNeighbor, clear_color: Color::rgb(90, 150, 220), ..EngineConfiguration::default() }
}

/// The world's ids.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct World {
    /// The far layer (parallax 0.5, wrapping).
    pub back: LayerId,
    /// The ground layer.
    pub ground: LayerId,
    /// The runner.
    pub runner: SpriteId,
    /// The first view.
    pub view: ViewId,
}

/// The frames of the scene sheet.
#[derive(Clone, Copy, Debug)]
pub struct Frames {
    /// The runner's three frames.
    pub run: [FrameRef; 3],
    /// A coin.
    pub coin: FrameRef,
    /// Ground.
    pub ground: FrameRef,
    /// A block.
    pub block: FrameRef,
    /// A background brick.
    pub brick: FrameRef,
    /// A cloud.
    pub cloud: FrameRef,
}

/// Registers the scene sheet (made in code) as a texture and a 16 px tilesheet; its frames.
pub fn load_sheet(engine: &mut Engine) -> Option<Frames> {
    let m = &mut engine.managers;
    let texture = m.textures.register_rgba("scene-sheet", art::SHEET_W, art::SHEET_H, art::scene_sheet()).ok()?;
    let sheet = m.tilesheets.add("scene-sheet", texture, Size::new(art::SHEET_W as i32, art::SHEET_H as i32));
    let s = m.tilesheets.get_mut(sheet)?;
    s.default_region_mut().tile_size = Size::new(art::TILE as i32, art::TILE as i32);
    let s = m.tilesheets.get(sheet)?;
    Some(Frames { run: [s.frame(0, 0), s.frame(1, 0), s.frame(2, 0)], coin: s.frame(3, 0), ground: s.frame(0, 1), block: s.frame(1, 1), brick: s.frame(2, 1), cloud: s.frame(3, 1) })
}

/// Builds the world: the two layers, the runner with its animation and gravity, the camera following it.
pub fn build_world(engine: &mut Engine, f: Frames) -> Option<World> {
    let m = &mut engine.managers;
    let scene = m.scenes.create_scene();
    let s = m.scenes.scene_mut(scene)?;
    let back = s.add_layer(20, ROWS as u32, 16.0, 16.0, -1, 0.5, CoordinateSystemType::Orthogonal);
    let ground = s.add_layer(COLUMNS as u32, ROWS as u32, 16.0, 16.0, 0, 1.0, CoordinateSystemType::Orthogonal);
    {
        let layer = m.scenes.layer_mut(back)?;
        layer.set_wrap_horizontally(true);
        for c in 0..20 {
            for r in 6..ROWS {
                layer.tile_mut(c, r)?.frame = Some(f.brick);
            }
            if c % 5 == 1 {
                layer.tile_mut(c, 2)?.frame = Some(f.cloud);
            }
        }
    }
    {
        let layer = m.scenes.layer_mut(ground)?;
        for c in 0..COLUMNS {
            for r in 10..ROWS {
                let t = layer.tile_mut(c, r)?;
                t.frame = Some(f.ground);
                t.collision_type = TileCollisionType::Blocking;
            }
        }
        for (c, r) in [(BLOCK_COLUMN, 9), (BLOCK_COLUMN, 8), (22, 9), (30, 7), (31, 7), (32, 7)] {
            let t = layer.tile_mut(c, r)?;
            t.frame = Some(f.block);
            t.collision_type = TileCollisionType::Blocking;
        }
        let coin = layer.tile_mut(9, 9)?;
        coin.frame = Some(f.coin);
        coin.collision_type = TileCollisionType::Trigger;
    }
    let runner = m.sprites.create_sprite(ground, f.run[0], Some("runner"), None).ok()?;
    {
        let p = m.sprites.get_mut(runner)?;
        p.set_position(Vector2::new(START.0, START.1)).ok()?;
        p.set_collision_type(TileCollisionType::Blocking);
        p.movement.set_acceleration(Vector2::new(0.0, 30.0));
        let sequence = FrameSequence::from_frames(f.run, CycleType::Repeating);
        let mut animator = Animator::with_cycle(Cycle::new(sequence, 0.12, "run"));
        animator.start_animation();
        p.animator = Some(animator);
    }
    let view = m.views.first_view()?;
    let camera = m.views.view_mut(view)?.camera_mut();
    camera.set_world_bounds_px(Some(RectangleF::new(0.0, 0.0, COLUMNS as f32 * 16.0, ROWS as f32 * 16.0)));
    camera.follow_centered(FollowTarget::Sprite(runner), None, true);
    Some(World { back, ground, runner, view })
}

/// The controls.
pub fn profile() -> InputBindingProfile {
    InputBindingProfile::new("Scenes")
        .bind("Left", [InputBinding::key(KeyCode::ArrowLeft), InputBinding::key(KeyCode::KeyA), InputBinding::dpad(StickDirection::LEFT), InputBinding::stick_push(GamepadStick::Left, StickDirection::LEFT)])
        .bind("Right", [InputBinding::key(KeyCode::ArrowRight), InputBinding::key(KeyCode::KeyD), InputBinding::dpad(StickDirection::RIGHT), InputBinding::stick_push(GamepadStick::Left, StickDirection::RIGHT)])
        .bind("Jump", [InputBinding::key(KeyCode::Space), InputBinding::key(KeyCode::ArrowUp), InputBinding::gamepad_button(GamepadButton::A)])
        .bind("ZoomIn", [InputBinding::key(KeyCode::KeyZ), InputBinding::gamepad_button(GamepadButton::RightShoulder)])
        .bind("ZoomOut", [InputBinding::key(KeyCode::KeyX), InputBinding::gamepad_button(GamepadButton::LeftShoulder)])
        .bind("Boxes", [InputBinding::key(KeyCode::KeyB)])
        .bind("Split", [InputBinding::key(KeyCode::KeyV)])
}

/// The game.
pub struct ScenesGame {
    hud: DrawList,
    map: InputActionMap,
    /// The world, once built.
    pub world: Option<World>,
    /// Coins touched (trigger contacts).
    pub coins: u32,
    /// Jumps.
    pub jumps: u32,
    /// The split views, while split.
    pub split: Option<(ViewId, ViewId)>,
    /// The start action.
    pub started: Option<StartAction>,
}

impl Default for ScenesGame {
    fn default() -> Self {
        ScenesGame { hud: DrawList::new(), map: InputActionMap::new(profile()), world: None, coins: 0, jumps: 0, split: None, started: None }
    }
}

impl ScenesGame {
    /// Toggles the collision boxes of the ground layer.
    pub fn toggle_boxes(&mut self, engine: &mut Engine) {
        if let Some(l) = self.world.and_then(|w| engine.managers.scenes.layer_mut(w.ground)) {
            let on = l.show_collision_boxes();
            l.set_show_collision_boxes(!on);
        }
    }

    /// Splits the view in two (the left follows the runner, the right looks at the world's start zoomed 2x), or
    /// joins it again.
    pub fn toggle_split(&mut self, engine: &mut Engine) {
        let Some(world) = self.world else { return };
        let views = &mut engine.managers.views;
        if self.split.take().is_some() {
            let view = views.configure_single_full_view(1.0, 0);
            if let Some(v) = views.view_mut(view) {
                v.camera_mut().follow_centered(FollowTarget::Sprite(world.runner), None, true);
            }
            self.world = Some(World { view, ..world });
        } else {
            let (left, right) = views.configure_vertical_split(1.0, 2.0);
            if let Some(v) = views.view_mut(left) {
                v.camera_mut().follow_centered(FollowTarget::Sprite(world.runner), None, true);
            }
            if let Some(v) = views.view_mut(right) {
                v.camera_mut().snap_to(Vector2::ZERO);
            }
            self.split = Some((left, right));
            self.world = Some(World { view: left, ..world });
        }
    }
}

impl Game for ScenesGame {
    fn on_started(&mut self, _engine: &mut Engine, action: StartAction) {
        self.started = Some(action);
    }

    fn on_fixed_update(&mut self, engine: &mut Engine, step: FixedUpdateStep) {
        self.map.update(&mut engine.input, step.delta_seconds);
        let Some(world) = self.world else { return };
        let run = self.map.get_axis("Left", "Right", Some(GamepadStick::Left), false);
        let jump = self.map.was_pressed("Jump");
        if let Some(s) = engine.managers.sprites.get_mut(world.runner) {
            let v = s.movement.velocity();
            // A jump only from the ground (standing: no vertical speed).
            let vy = if jump && v.y.abs() < 0.01 { -11.0 } else { v.y };
            s.movement.set_velocity(Vector2::new(run * 6.0, vy));
        }
        if jump {
            self.jumps += 1;
        }
        let dt = step.delta_seconds as f32;
        if let Some(v) = engine.managers.views.view_mut(world.view) {
            let zoom = v.viewport().zoom();
            if self.map.is_held("ZoomIn") {
                v.viewport_mut().snap_zoom((zoom * (1.0 + dt)).min(4.0));
            }
            if self.map.is_held("ZoomOut") {
                v.viewport_mut().snap_zoom((zoom / (1.0 + dt)).max(0.5));
            }
        }
        if self.map.was_pressed("Boxes") {
            self.toggle_boxes(engine);
        }
        if self.map.was_pressed("Split") {
            self.toggle_split(engine);
        }
        for contact in engine.managers.collisions.take_contacts() {
            if contact.kind == ContactKind::Trigger {
                self.coins += 1;
            }
        }
    }

    fn on_render(&mut self, engine: &mut Engine, _frame: &FrameTime) {
        let l = &mut self.hud;
        l.clear();
        if engine.is_waiting_for_start() {
            hud::line(l, "Click or press a key to begin", 90.0, 90.0, 11.0, Color::WHITE);
        }
        if let Some(world) = self.world {
            let m = &engine.managers;
            let p = m.sprites.get(world.runner).map(|s| s.position()).unwrap_or_default();
            let zoom = m.views.view(world.view).map(|v| v.viewport().zoom()).unwrap_or(1.0);
            hud::lines(l, &[format!("runner {:.1}, {:.1}  jumps {}  coin contacts {}", p.x, p.y, self.jumps, self.coins), format!("zoom {zoom:.2}  views {}  boxes {}", m.views.views().len(), m.scenes.layer(world.ground).map(|g| g.show_collision_boxes()).unwrap_or(false))]);
        }
        let snapshot = l.publish();
        engine.submit(10, snapshot);
    }
}

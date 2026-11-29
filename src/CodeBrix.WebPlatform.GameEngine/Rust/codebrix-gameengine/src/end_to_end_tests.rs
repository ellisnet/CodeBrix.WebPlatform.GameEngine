//! END-TO-END tests: a game driven through the [`Engine`] exactly as the browser module and a game
//! would drive it, through the PUBLIC API ONLY (every path below goes through
//! `codebrix_gameengine::`, the crate's public face; nothing private is touched). The test plays
//! the browser too: it hands the engine animation frames and input events, carries out the
//! platform requests (starting the recorded sound output on `StartAudio`), and reads the draw
//! lists the renderer would draw.

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

use codebrix_gameengine::audio::{RecordingSoundOutput, SharedSoundOutput, SoundCall};
use codebrix_gameengine::collision::TileCollisionType;
use codebrix_gameengine::draw::{
    BlendMode, DrawCommand, DrawList, ImageCommand, ImageRegion, ImageSource, RectangleOptions, TextOptions,
};
use codebrix_gameengine::effects::{DisplayEffect, EffectTarget};
use codebrix_gameengine::engine::{EngineEvent, PauseReasons, PlatformRequest, StartAction, StartGateOptions};
use codebrix_gameengine::ids::{FontKey, LayerId, SpriteId, TextureId, ViewId};
use codebrix_gameengine::input::actions::{InputActionMap, InputBinding, InputBindingProfile};
use codebrix_gameengine::input::gamepad::{GamepadButton, GamepadStick, RumbleOutcome, SimulatedGamepadSource, StickDirection};
use codebrix_gameengine::input::gamepad_mapping::RawGamepadSnapshot;
use codebrix_gameengine::input::keyboard::KeyCode;
use codebrix_gameengine::input::{InputEvent, PointerKind};
use codebrix_gameengine::lighting::TrackOptions;
use codebrix_gameengine::math::{Color, Rectangle, RectangleF, Size, Vector2};
use codebrix_gameengine::music::MusicTransitionQuantize;
use codebrix_gameengine::music::MusicTrack;
use codebrix_gameengine::particles::{ParticleEmitter, ParticleSurfaceMode, SeededRandom};
use codebrix_gameengine::presentation::RenderResolution;
use codebrix_gameengine::scene::CoordinateSystemType;
use codebrix_gameengine::tilesheet::RegionOptions;
use codebrix_gameengine::timers::{TimerCycles, TimerType};
use codebrix_gameengine::view::FollowTarget;
use codebrix_gameengine::{Engine, EngineConfiguration, FixedUpdateStep, FrameTime, Game};

const W: u32 = 320;
const H: u32 = 180;
const DT: f64 = 1.0 / 60.0;

fn config() -> EngineConfiguration {
    EngineConfiguration {
        render_resolution: RenderResolution::Fixed { width: W, height: H },
        start_gate: StartGateOptions { hit_region: Some("continue".to_string()), ..StartGateOptions::default() },
        ..EngineConfiguration::default()
    }
}

/// The game's assets, loaded the same way into every engine (a save never holds assets).
#[derive(Clone, Copy, Debug)]
struct Assets {
    #[allow(dead_code)]
    sheet_texture: TextureId,
}

fn load_assets(engine: &mut Engine) -> Assets {
    let m = &mut engine.managers;
    let sheet_texture = m.textures.register_rgba("sheet", 64, 32, vec![255; 64 * 32 * 4]).unwrap();
    let sheet = m.tilesheets.add("sheet", sheet_texture, Size::new(64, 32));
    m.tilesheets.get_mut(sheet).unwrap().add_region("tiles", Rectangle::new(0, 0, 64, 32), Size::new(16, 16), RegionOptions::default()).unwrap();
    m.images.add_image("hud", None, ImageRegion::new(sheet_texture, RectangleF::new(0.0, 0.0, 16.0, 16.0)));
    m.audio.register_sound("blip", "blip.ogg");
    Assets { sheet_texture }
}

fn controls() -> InputBindingProfile {
    InputBindingProfile::new("Classic")
        .bind("Left", [InputBinding::key(KeyCode::ArrowLeft), InputBinding::dpad(StickDirection::LEFT), InputBinding::stick_push(GamepadStick::Left, StickDirection::LEFT)])
        .bind("Right", [InputBinding::key(KeyCode::ArrowRight), InputBinding::dpad(StickDirection::RIGHT), InputBinding::stick_push(GamepadStick::Left, StickDirection::RIGHT)])
        .bind("Jump", [InputBinding::key(KeyCode::Space), InputBinding::gamepad_button(GamepadButton::A)])
}

/// The ids of the world the test builds (the same in a restored engine: it is rebuilt in the same
/// order).
#[derive(Clone, Copy, Debug, PartialEq)]
struct World {
    ground: LayerId,
    back: LayerId,
    player: SpriteId,
    view: ViewId,
}

/// A small platform game: a tile floor, a background layer, an animated player that runs and
/// jumps (keys or a pad), a camera that follows it, sparks, a torch light with darkness, a fade-in,
/// a repeating timer that plays a sound, music, and a HUD with a "Continue" button before the start.
struct Arena {
    map: InputActionMap,
    world: Option<World>,
    hud: DrawList,
    font: FontKey,
    started: Option<StartAction>,
    waiting_frames: u32,
    paused_frames: u32,
    running_frames: u32,
    fixed_steps: u64,
    blips: u32,
    jumps: u32,
    music_started: bool,
    events: Vec<EngineEvent>,
}

impl Arena {
    fn new() -> Arena {
        Arena {
            map: InputActionMap::new(controls()),
            world: None,
            hud: DrawList::new(),
            font: FontKey::new("ui"),
            started: None,
            waiting_frames: 0,
            paused_frames: 0,
            running_frames: 0,
            fixed_steps: 0,
            blips: 0,
            jumps: 0,
            music_started: false,
            events: Vec::new(),
        }
    }
}

impl Game for Arena {
    fn on_started(&mut self, engine: &mut Engine, action: StartAction) {
        self.started = Some(action);
        // A restored game was started before: its music comes back from the save.
        if !self.music_started {
            self.music_started = true;
            let _ = engine.managers.music.play(MusicTrack::stream("theme", "theme.ogg").with_looping(true), 0.0, MusicTransitionQuantize::Immediate);
        }
    }

    fn on_fixed_update(&mut self, engine: &mut Engine, step: FixedUpdateStep) {
        self.fixed_steps += 1;
        self.map.update(&mut engine.input, step.delta_seconds);
        let Some(world) = self.world else { return };
        let run = self.map.get_axis("Left", "Right", Some(GamepadStick::Left), false);
        let jump = self.map.was_pressed("Jump");
        if let Some(s) = engine.managers.sprites.get_mut(world.player) {
            let v = s.movement.velocity();
            let vy = if jump { -10.0 } else { v.y };
            s.movement.set_velocity(Vector2::new(run * 6.0, vy));
        }
        if jump {
            self.jumps += 1;
            let _ = engine.rumble(0, 0.5, 0.2, 0.1);
        }
        for _tick in engine.managers.timers.take_ticks() {
            if engine.managers.audio.try_play_sfx("blip", 0.8, 0.0, 0) {
                self.blips += 1;
            }
        }
    }

    fn on_frame(&mut self, _engine: &mut Engine, _frame: &FrameTime) {
        self.running_frames += 1;
    }

    fn on_paused_frame(&mut self, _engine: &mut Engine, _frame: &FrameTime) {
        self.paused_frames += 1;
    }

    fn on_waiting_frame(&mut self, _engine: &mut Engine, _frame: &FrameTime) {
        self.waiting_frames += 1;
    }

    fn on_paused(&mut self, _engine: &mut Engine, reasons: PauseReasons) {
        self.events.push(EngineEvent::Paused(reasons));
    }

    fn on_resumed(&mut self, _engine: &mut Engine) {
        self.events.push(EngineEvent::Resumed);
    }

    fn on_page_hidden(&mut self, _engine: &mut Engine) {
        self.events.push(EngineEvent::PageHidden);
    }

    fn on_page_shown(&mut self, _engine: &mut Engine) {
        self.events.push(EngineEvent::PageShown);
    }

    fn on_render(&mut self, engine: &mut Engine, _frame: &FrameTime) {
        self.hud.clear();
        if engine.is_waiting_for_start() {
            self.hud.rectangle(160.0, 120.0, 100.0, 30.0, Color::from_argb(0xC0101830), RectangleOptions::default());
            self.hud.text("Continue", 160.0, 120.0, &self.font, 14.0, Color::WHITE, TextOptions::default());
            self.hud.hit_region(160.0, 120.0, 100.0, 30.0, "continue");
        } else {
            self.hud.text(&format!("JUMPS {}", self.jumps), 40.0, 10.0, &self.font, 10.0, Color::WHITE, TextOptions::default());
        }
        let snapshot = self.hud.publish();
        engine.submit(10, snapshot);
    }
}

/// Builds the world (the same calls in every engine, so the ids come out the same).
fn build_world(engine: &mut Engine, assets: Assets) -> World {
    let _ = assets;
    let m = &mut engine.managers;
    let sheet = m.tilesheets.try_get("sheet").unwrap();
    let frame = |x: u32, y: u32| m_frame(m.tilesheets.get(sheet).unwrap(), x, y);
    let (floor, block, run0, run1, run2) = (frame(0, 1), frame(1, 1), frame(0, 0), frame(1, 0), frame(2, 0));
    let scene = m.scenes.create_scene();
    let s = m.scenes.scene_mut(scene).unwrap();
    let back = s.add_layer(40, 12, 16.0, 16.0, -1, 0.5, CoordinateSystemType::Orthogonal);
    let ground = s.add_layer(40, 12, 16.0, 16.0, 0, 1.0, CoordinateSystemType::Orthogonal);
    {
        let layer = m.scenes.layer_mut(back).unwrap();
        for c in 0..40 {
            layer.tile_mut(c, 2).unwrap().frame = Some(block);
        }
    }
    {
        let layer = m.scenes.layer_mut(ground).unwrap();
        for c in 0..40 {
            for r in 10..12 {
                let t = layer.tile_mut(c, r).unwrap();
                t.frame = Some(floor);
                t.collision_type = TileCollisionType::Blocking;
            }
        }
        layer.tile_mut(12, 9).unwrap().frame = Some(block);
        layer.tile_mut(12, 9).unwrap().collision_type = TileCollisionType::Blocking;
    }
    // The player: animated, falling under gravity onto the floor.
    let player = m.sprites.create_sprite(ground, run0, Some("player"), None).unwrap();
    {
        let p = m.sprites.get_mut(player).unwrap();
        p.set_position(Vector2::new(5.0, 6.0)).unwrap();
        p.set_collision_type(TileCollisionType::Blocking);
        p.movement.set_acceleration(Vector2::new(0.0, 30.0));
        let mut sequence = codebrix_gameengine::animation::FrameSequence::from_frames([run0, run1, run2], codebrix_gameengine::animation::CycleType::Repeating);
        sequence.add_frame(run1);
        let mut animator = codebrix_gameengine::animation::Animator::with_cycle(codebrix_gameengine::animation::Cycle::new(sequence, 0.1, "run"));
        animator.start_animation();
        p.animator = Some(animator);
    }
    // The camera follows the player.
    let view = m.views.first_view().unwrap();
    m.views.view_mut(view).unwrap().camera_mut().follow_centered(FollowTarget::Sprite(player), None, true);
    // Sparks on the ground layer.
    let sparks = m.particles.create_surface(ParticleSurfaceMode::Layer(ground), RectangleF::new(0.0, 0.0, 640.0, 192.0), Some("sparks"), 200);
    {
        let surface = m.particles.surface_mut(sparks).unwrap();
        surface.random = SeededRandom::new(7);
        surface.add_emitter(ParticleEmitter {
            position: Vector2::new(200.0, 150.0),
            emit_rate: 30.0,
            life_range: (0.4, 0.8),
            velocity_range_x: (-20.0, 20.0),
            velocity_range_y: (-60.0, -30.0),
            size_range: (2.0, 4.0),
            gravity_y: 50.0,
            color: Color::YELLOW,
            ..ParticleEmitter::default()
        });
    }
    // A torch and darkness over the view that the torch reveals.
    let torch = m.lighting.add_radial_light(Color::rgb(255, 190, 120), ground, Vector2::new(240.0, 120.0), 60.0, Some("torch"));
    m.lighting.light_mut(torch).unwrap().flicker_enabled = true;
    let dark = m.lighting.add_view_darkness(view, ground, Some("night"));
    m.lighting.track_light(dark, torch, TrackOptions::default()).unwrap();
    // A fade-in, a repeating timer, the sound output.
    m.effects.run(EffectTarget::View(view), DisplayEffect::fade_in(0.5)).unwrap();
    m.timers.add(Some("blip"), TimerType::PreCycle, TimerCycles::Repeating, 0.25).unwrap();
    World { ground, back, player, view }
}

fn m_frame(sheet: &codebrix_gameengine::tilesheet::Tilesheet, x: u32, y: u32) -> codebrix_gameengine::ids::FrameRef {
    sheet.frame_in("tiles", x, y).unwrap()
}

fn standard_pad() -> RawGamepadSnapshot {
    RawGamepadSnapshot::standard(0, "Xbox Wireless Controller (STANDARD GAMEPAD)")
}

/// The test's browser: frames, input, platform requests, the sound output and the pads.
struct Host {
    engine: Engine,
    game: Arena,
    sound: RecordingSoundOutput,
    pads: Rc<RefCell<SimulatedGamepadSource>>,
    frame: u64,
    time: f64,
    requests: Vec<PlatformRequest>,
}

impl Host {
    fn new() -> Host {
        let mut engine = Engine::new(config());
        engine.set_canvas_size(W as f32, H as f32, 1.0);
        let assets = load_assets(&mut engine);
        let mut game = Arena::new();
        game.world = Some(build_world(&mut engine, assets));
        let sound = RecordingSoundOutput::new();
        // The browser's audio is not running until the start action.
        sound.set_started(false);
        sound.add_sound("blip.ogg", Some(0.2));
        sound.add_stream("theme.ogg", Some(30.0));
        let shared = SharedSoundOutput::new(sound.clone());
        engine.managers.audio.set_output(shared.clone());
        engine.managers.music.set_output(shared);
        let pads = Rc::new(RefCell::new(SimulatedGamepadSource { rumble_supported: true, ..SimulatedGamepadSource::default() }));
        engine.set_gamepad_source(Box::new(pads.clone()));
        Host { engine, game, sound, pads, frame: 0, time: 0.0, requests: Vec::new() }
    }

    fn carry_out_requests(&mut self) {
        for r in self.engine.take_platform_requests() {
            if r == PlatformRequest::StartAudio {
                self.sound.set_started(true);
            }
            self.requests.push(r);
        }
    }

    fn input(&mut self, event: InputEvent) -> codebrix_gameengine::engine::InputOutcome {
        let outcome = self.engine.handle_input(event);
        // The browser carries the requests out INSIDE the event handler.
        self.carry_out_requests();
        outcome
    }

    fn frame(&mut self) {
        let delta = if self.frame == 0 { 0.0 } else { DT };
        self.frame += 1;
        self.time += delta;
        if self.sound_started() {
            self.sound.advance(delta);
        }
        self.engine.run_frame(&mut self.game, FrameTime::new(self.frame, self.time, delta));
        self.carry_out_requests();
    }

    fn frames(&mut self, n: u32) {
        for _ in 0..n {
            self.frame();
        }
    }

    fn sound_started(&self) -> bool {
        self.requests.contains(&PlatformRequest::StartAudio)
    }

    fn world(&self) -> World {
        self.game.world.unwrap()
    }

    /// The commands of the list submitted at a z order this frame.
    fn list_at(&self, z: i32) -> Vec<DrawCommand> {
        self.engine.frame_output().lists.iter().filter(|l| l.z_order == z).flat_map(|l| l.snapshot.commands().to_vec()).collect()
    }

    fn click(&mut self, x: f32, y: f32) -> codebrix_gameengine::engine::InputOutcome {
        let outcome = self.input(InputEvent::pointer_down(1, PointerKind::Mouse, x, y));
        self.input(InputEvent::pointer_up(1, PointerKind::Mouse, x, y));
        outcome
    }

    fn player_position(&self) -> Vector2 {
        self.engine.managers.sprites.get(self.world().player).unwrap().position()
    }
}

fn images(commands: &[DrawCommand]) -> Vec<ImageCommand> {
    commands
        .iter()
        .filter_map(|c| match c {
            DrawCommand::Image(i) => Some(i.clone()),
            _ => None,
        })
        .collect()
}

fn sprite_images(commands: &[DrawCommand]) -> Vec<ImageCommand> {
    images(commands).into_iter().filter(|i| matches!(i.source, ImageSource::Frame(_))).collect()
}

// ---- the start action ---------------------------------------------------------------------------

#[test]
fn nothing_is_heard_or_read_from_a_pad_before_the_continue_click() {
    let mut host = Host::new();
    let mut pressed = standard_pad();
    pressed.buttons[0].pressed = true;
    pressed.buttons[0].value = 1.0;
    host.pads.borrow_mut().pads.push(pressed);
    host.frames(10);
    assert!(host.engine.is_waiting_for_start());
    assert_eq!(host.game.waiting_frames, 10);
    assert!(host.engine.time() > 0.0, "the world runs on the opening screen");
    assert_eq!(host.game.fixed_steps, 0, "no game simulation before the start");
    assert_eq!(host.engine.input.gamepads.count(), 0, "pads are not read before the start");
    assert_eq!(host.engine.rumble(0, 1.0, 1.0, 0.5), RumbleOutcome::NotStarted);
    assert!(!host.engine.managers.audio.try_play_sfx("blip", 1.0, 0.0, 0), "no sound effect before the start");
    // The mixer's settings may reach the output early (they make no sound); nothing PLAYS.
    assert!(
        !host.sound.calls().iter().any(|c| matches!(c, SoundCall::Play { .. } | SoundCall::PlayStream { .. })),
        "nothing played before the start: {:?}",
        host.sound.calls()
    );
    // The world RUNS on the opening screen (run_world_while_waiting): the view's fade-in has
    // advanced from alpha 0, so the world behind the opening screen is already being drawn.
    assert!(!host.list_at(0).is_empty(), "the fade-in runs while waiting for the start");
    host.engine.managers.effects.cancel_all();
    host.frame();
    assert!(!sprite_images(&host.list_at(0)).is_empty(), "{:?} {:?}", host.list_at(0).len(), host.engine.managers.sprites.draw_location_world(host.world().player));
    // The HUD with its button at z 10.
    assert!(host.list_at(10).iter().any(|c| matches!(c, DrawCommand::Text(t) if t.text == "Continue")));
    // A click beside the button, a key the gate does not take, a touch going DOWN: no start.
    assert!(host.click(20.0, 20.0).started.is_none());
    assert!(host.input(InputEvent::key_down(KeyCode::Escape)).started.is_none());
    assert!(host.input(InputEvent::pointer_down(5, PointerKind::Touch, 160.0, 120.0)).started.is_none());
    host.input(InputEvent::PointerCancel { pointer_id: 5, kind: PointerKind::Touch });
    host.frame();
    assert!(host.engine.is_waiting_for_start());
    assert!(host.requests.is_empty());
    // The click on "Continue": audio and pads start INSIDE the handler.
    let outcome = host.click(160.0, 120.0);
    assert_eq!(outcome.started, Some(StartAction::Click));
    assert!(outcome.requests_pending);
    assert_eq!(host.requests[..2], [PlatformRequest::StartAudio, PlatformRequest::StartGamepads]);
    assert!(host.sound_started());
    host.frame();
    assert_eq!(host.game.started, Some(StartAction::Click));
    assert_eq!(host.engine.input.gamepads.count(), 1, "the pad is read from the first frame after the start");
    assert!(host.engine.input.gamepads.pad(0).unwrap().is_down(GamepadButton::A));
    // The music asked for in on_started reached the output; the HUD changed.
    assert!(host.sound.calls().iter().any(|c| matches!(c, SoundCall::PlayStream { stream, .. } if stream == "theme.ogg")));
    assert!(host.list_at(10).iter().any(|c| matches!(c, DrawCommand::Text(t) if t.text.starts_with("JUMPS"))));
}

#[test]
fn a_tap_on_the_button_starts_at_its_end() {
    let mut host = Host::new();
    host.frame();
    assert!(host.input(InputEvent::pointer_down(3, PointerKind::Touch, 160.0, 120.0)).started.is_none());
    assert_eq!(host.input(InputEvent::pointer_up(3, PointerKind::Touch, 160.0, 120.0)).started, Some(StartAction::Tap));
    assert!(host.engine.is_running());
}

// ---- a whole game, several frames ----------------------------------------------------------------

#[test]
fn a_game_runs_with_keys_a_pad_and_every_subsystem() {
    let mut host = Host::new();
    host.pads.borrow_mut().pads.push(standard_pad());
    host.frame();
    host.click(160.0, 120.0);
    // Fall onto the floor.
    host.frames(60);
    let landed = host.player_position();
    assert!(landed.y > 6.0, "gravity pulled the player down: {landed:?}");
    let floor_y = landed.y;
    host.frames(10);
    assert!((host.player_position().y - floor_y).abs() < 1e-3, "the floor holds the player");
    // Run right with the keyboard.
    host.input(InputEvent::key_down(KeyCode::ArrowRight));
    host.frames(30);
    host.input(InputEvent::key_up(KeyCode::ArrowRight));
    let after_run = host.player_position();
    assert!(after_run.x > 5.0 + 2.0, "ran right: {after_run:?}");
    assert!(after_run.x < 12.0, "the block at column 12 stops the player");
    // Jump with the pad's A button (pressed for two frames, then released).
    host.pads.borrow_mut().pads[0].buttons[0].pressed = true;
    host.frames(2);
    host.pads.borrow_mut().pads[0].buttons[0].pressed = false;
    host.frames(5);
    assert_eq!(host.game.jumps, 1);
    assert!(host.player_position().y < floor_y, "in the air");
    assert_eq!(host.pads.borrow().rumble_log.len(), 1, "the jump asked for a rumble");
    // Run left with the stick (+x right, y up), past the press threshold.
    host.frames(40);
    host.pads.borrow_mut().pads[0].axes[0] = -0.9;
    host.frames(20);
    host.pads.borrow_mut().pads[0].axes[0] = 0.0;
    assert!(host.player_position().x < after_run.x, "the stick ran the player left");

    // What the renderer gets: the world at z 0.
    host.frame();
    let world = host.list_at(0);
    assert!(matches!(world.first(), Some(DrawCommand::PushClip(r)) if *r == RectangleF::new(0.0, 0.0, W as f32, H as f32)));
    // The player sprite is drawn where the camera centres it (the camera follows it hard).
    let sprites = sprite_images(&world);
    assert_eq!(sprites.len(), 1);
    let player = sprites[0].clone();
    assert!((player.center.x - W as f32 / 2.0).abs() < 1.0 && (player.center.y - H as f32 / 2.0).abs() < 1.0, "centred: {:?}", player.center);
    // The animation moved the frame on.
    let sprite = host.engine.managers.sprites.get(host.world().player).unwrap();
    assert!(sprite.animator.as_ref().unwrap().frame_index() > 0 || sprite.animator.as_ref().unwrap().elapsed_in_frame() > 0.0);
    // Tiles of both layers, the background layer first (parallax 0.5).
    let tiles: Vec<ImageCommand> = images(&world).into_iter().filter(|i| matches!(i.source, ImageSource::Region(r) if r.texture == host_texture(&host))).collect();
    assert!(tiles.len() > 20);
    // Sparks (circles), the torch (additive), the darkness (a render target multiplied over).
    assert!(world.iter().any(|c| matches!(c, DrawCommand::Circle(_))), "particles");
    assert!(world.contains(&DrawCommand::SetBlend(BlendMode::Additive)), "the torch");
    assert!(world.iter().any(|c| matches!(c, DrawCommand::BeginTarget { .. })), "the light map");
    assert!(world.contains(&DrawCommand::SetBlend(BlendMode::Multiply)), "the darkness");
    // The fade-in is over: full alpha.
    assert_eq!(player.alpha, 1.0);
    // The HUD at z 10, drawn after the world.
    let order: Vec<i32> = host.engine.frame_output().in_draw_order().iter().map(|l| l.z_order).collect();
    assert_eq!(order, vec![0, 10]);
    // Sounds: the timer's blips through the effects group, the music looping in its group.
    assert!(host.game.blips >= 4, "blips {}", host.game.blips);
    let calls = host.sound.calls();
    let blip_plays = calls.iter().filter(|c| matches!(c, SoundCall::Play { sound, .. } if sound == "blip.ogg")).count();
    assert_eq!(blip_plays as u32, host.game.blips);
    let music = host.sound.playing().into_iter().find(|i| i.name == "theme.ogg").expect("the music plays");
    assert!(music.request.looping);
    assert_eq!(music.request.group.as_deref(), Some("music"));
}

fn host_texture(host: &Host) -> TextureId {
    host.engine.managers.textures.get("sheet").unwrap()
}

#[test]
fn the_fade_in_raises_the_alpha_over_half_a_second() {
    let mut host = Host::new();
    host.frame();
    host.click(160.0, 120.0);
    host.frames(10);
    let early = sprite_images(&host.list_at(0))[0].alpha;
    host.frames(40);
    let late = sprite_images(&host.list_at(0))[0].alpha;
    assert!(early > 0.0 && early < 0.6, "early {early}");
    assert_eq!(late, 1.0);
}

// ---- pause, hidden page --------------------------------------------------------------------------

#[test]
fn a_pause_stops_the_world_but_still_draws_it() {
    let mut host = Host::new();
    host.frame();
    host.click(160.0, 120.0);
    host.frames(30);
    let time = host.engine.time();
    let position = host.player_position();
    let blips = host.game.blips;
    let particles = host.engine.managers.particles.active_particle_count();
    host.engine.pause();
    host.frames(30);
    assert!(host.engine.is_paused());
    assert_eq!(host.game.paused_frames, 30);
    assert_eq!(host.engine.time(), time, "engine time stands still");
    assert_eq!(host.player_position(), position);
    assert_eq!(host.game.blips, blips, "timers stand still");
    assert_eq!(host.engine.managers.particles.active_particle_count(), particles, "particles freeze");
    assert!(!sprite_images(&host.list_at(0)).is_empty(), "the frame is still drawn");
    assert_eq!(host.game.events, vec![EngineEvent::Paused(PauseReasons::GAME)]);
    // Input keeps working while paused (the pause menu runs on it).
    host.input(InputEvent::key_down(KeyCode::Space));
    assert!(host.engine.input.keyboard.is_down(KeyCode::Space));
    host.input(InputEvent::key_up(KeyCode::Space));
    host.engine.resume();
    let steps_before = host.game.fixed_steps;
    host.frames(2);
    assert!(host.engine.time() > time);
    assert!(host.game.fixed_steps - steps_before <= 2, "the paused half second is never replayed");
}

#[test]
fn a_hidden_page_pauses_until_it_is_shown_again() {
    let mut host = Host::new();
    host.frame();
    host.click(160.0, 120.0);
    host.frames(10);
    host.engine.pause();
    host.input(InputEvent::PageHidden);
    let mut both = PauseReasons::GAME;
    both.insert(PauseReasons::PAGE_HIDDEN);
    assert_eq!(host.engine.pause_reasons(), both);
    host.engine.resume();
    assert!(host.engine.is_paused(), "the game's resume does not lift the hidden page's pause");
    // A long gap while hidden: the browser stops sending frames, then sends one with a large delta.
    host.input(InputEvent::PageShown);
    assert!(!host.engine.is_paused());
    let steps = host.game.fixed_steps;
    host.time += 5.0;
    host.frame();
    let ran = host.game.fixed_steps - steps;
    assert!(ran <= 1, "no catch-up burst after the page is shown ({ran} steps)");
    assert_eq!(
        host.game.events,
        vec![EngineEvent::Paused(PauseReasons::GAME), EngineEvent::PageHidden, EngineEvent::PageShown, EngineEvent::Resumed]
    );
}

// ---- split views ---------------------------------------------------------------------------------

#[test]
fn split_views_each_draw_the_world_through_their_own_camera() {
    let mut host = Host::new();
    host.frame();
    host.click(160.0, 120.0);
    host.frames(5);
    let (left, right) = host.engine.managers.views.configure_vertical_split(1.0, 2.0);
    let player = host.world().player;
    host.engine.managers.views.view_mut(left).unwrap().camera_mut().follow_centered(FollowTarget::Sprite(player), None, true);
    host.engine.managers.views.view_mut(right).unwrap().camera_mut().snap_to(Vector2::ZERO);
    host.frames(3);
    let world = host.list_at(0);
    let clips: Vec<RectangleF> = world
        .iter()
        .filter_map(|c| match c {
            DrawCommand::PushClip(r) => Some(*r),
            _ => None,
        })
        .collect();
    assert_eq!(clips, vec![RectangleF::new(0.0, 0.0, 160.0, 180.0), RectangleF::new(160.0, 0.0, 160.0, 180.0)]);
    // The left view centres the player in its half; the right view, zoomed 2x from the world's
    // corner, draws 32 px tiles from x 160.
    let sprites = sprite_images(&world);
    assert!(sprites.iter().any(|s| (s.center.x - 80.0).abs() < 1.0));
    let right_tiles: Vec<ImageCommand> = images(&world).into_iter().filter(|i| i.center.x >= 160.0 && (i.width - 32.0).abs() < 1e-3).collect();
    assert!(!right_tiles.is_empty());
    // Pointer picking agrees: the view under a point, and its world position.
    let views = &host.engine.managers.views;
    assert_eq!(views.view_at_screen_px(Vector2::new(200.0, 50.0)), Some(right));
    let ground = host.engine.managers.scenes.layer(host.world().ground).unwrap();
    let world_px = views.view(right).unwrap().screen_px_to_world_px(ground, Vector2::new(200.0, 50.0));
    assert_eq!(world_px, Vector2::new(20.0, 25.0));
    let _ = host.world().back;
}

// ---- the seven coordinate systems ----------------------------------------------------------------

#[test]
fn each_of_the_seven_coordinate_systems_renders_where_it_picks() {
    for kind in CoordinateSystemType::ALL {
        let mut engine = Engine::new(EngineConfiguration { wait_for_start_action: false, render_resolution: RenderResolution::Fixed { width: W, height: H }, ..EngineConfiguration::default() });
        let texture = engine.managers.textures.register_rgba("t", 32, 32, vec![255; 32 * 32 * 4]).unwrap();
        let sheet = engine.managers.tilesheets.add("t", texture, Size::new(32, 32));
        let frame = engine.managers.tilesheets.get(sheet).unwrap().frame(0, 0);
        let scene = engine.managers.scenes.create_scene();
        let layer_id = engine.managers.scenes.scene_mut(scene).unwrap().add_layer(3, 3, 32.0, 32.0, 0, 1.0, kind);
        {
            let layer = engine.managers.scenes.layer_mut(layer_id).unwrap();
            for (_, t) in layer.tiles_mut() {
                t.frame = Some(frame);
            }
            layer.tile_mut(1, 1).unwrap().fog = true;
        }
        let centre = engine.managers.scenes.layer(layer_id).unwrap().layer_bounds_world_px().center();
        let view = engine.managers.views.first_view().unwrap();
        engine.managers.views.view_mut(view).unwrap().camera_mut().center_on(centre);
        engine.run_frame(&mut codebrix_gameengine::engine::NoGame, FrameTime::new(1, 0.0, 0.0));
        let world: Vec<DrawCommand> = engine.frame_output().lists.iter().filter(|l| l.z_order == 0).flat_map(|l| l.snapshot.commands().to_vec()).collect();
        let drawn: Vec<Vector2> = images(&world).iter().map(|i| i.center).collect();
        assert_eq!(drawn.len(), 9, "{kind:?}: every cell is drawn");
        let layer = engine.managers.scenes.layer(layer_id).unwrap();
        let v = engine.managers.views.view(view).unwrap();
        let mut expected = HashSet::new();
        for c in 0..3 {
            for r in 0..3 {
                let cell = codebrix_gameengine::math::Point::new(c, r);
                let at = v.world_px_to_screen_px(layer, layer.cell_bounds_world_px(cell).center());
                assert!(drawn.iter().any(|d| (*d - at).length() < 1e-3), "{kind:?}: cell {c},{r} drawn at {at:?}");
                // Picking the drawn centre finds the same cell.
                assert_eq!(v.screen_px_to_tile_cell(layer, at), Some(cell), "{kind:?}: picking cell {c},{r}");
                expected.insert((at.x.to_bits(), at.y.to_bits()));
            }
        }
        assert_eq!(expected.len(), 9, "{kind:?}: nine distinct places");
        // Fog on the middle cell: a rectangle on orthogonal layers, the exact footprint elsewhere.
        let fog: Vec<&DrawCommand> = world.iter().filter(|c| matches!(c, DrawCommand::Rectangle(_) | DrawCommand::Polygon(_))).collect();
        assert_eq!(fog.len(), 1, "{kind:?}");
        match (kind, fog[0]) {
            (CoordinateSystemType::Orthogonal, DrawCommand::Rectangle(_)) => {}
            (_, DrawCommand::Polygon(p)) => {
                let footprint: Vec<Vector2> = layer.cell_footprint_world_px(codebrix_gameengine::math::Point::new(1, 1)).into_iter().map(|q| v.world_px_to_screen_px(layer, q)).collect();
                assert_eq!(p.points.len(), footprint.len(), "{kind:?}");
                for (a, b) in p.points.iter().zip(&footprint) {
                    assert!((*a - *b).length() < 1e-3, "{kind:?}");
                }
            }
            (k, other) => panic!("{k:?}: unexpected fog {other:?}"),
        }
    }
}

// ---- the save-game proof ------------------------------------------------------------------------
//
// The engine has no save or load. This proves nothing stands in a developer's way: the running
// game is SAVED into plain structures of the test's own (values read through public getters and
// pub fields only), RESTORED into a fresh engine through public setters only, and then both
// engines are stepped with the same input and must produce IDENTICAL draw lists and sounds.
// Assets are not part of a save: both engines load them the same way.

use codebrix_gameengine::animation::Cycle;
use codebrix_gameengine::collision::CollisionAdjust;
use codebrix_gameengine::effects::{ActiveEffect, EffectChannelValues};
use codebrix_gameengine::ids::{EffectId, EmitterId, FrameRef, LightId, TimerId};
use codebrix_gameengine::lighting::{DarknessMode, DarknessOverlay, RadialLight, RevealSource};
use codebrix_gameengine::lighting::{DarknessOverlayId, LightLayerId, RevealSourceId};
use codebrix_gameengine::math::{Point, SizeF};
use codebrix_gameengine::movement::{Follow, MovementSpace, ScriptedMovement};
use codebrix_gameengine::particles::{Particle, ParticleSurfaceId};
use codebrix_gameengine::scene::{LayerOptions, SceneLayer, SceneLayerTile};
use codebrix_gameengine::sprite::{HorizontalAlignment, JiggleState, ResizeState, VerticalAlignment};
use codebrix_gameengine::timers::Timer;
use codebrix_gameengine::view::{Camera, CameraFollow, CameraMotion, View, ViewLayout, Viewport, ZoomAnchor, ZoomAnimation};
use codebrix_gameengine::scene::WrapPeriods;
use codebrix_gameengine::input::InputDeviceKind;

#[derive(Clone, Debug)]
struct SavedLayer {
    id: LayerId,
    columns: u32,
    rows: u32,
    tile_size: SizeF,
    z_order: i32,
    parallax: f32,
    coordinate_system: CoordinateSystemType,
    visible: bool,
    wrap: (bool, bool),
    origin_px: Vector2,
    debug: (bool, bool),
    tiles: Vec<(Point, SceneLayerTile)>,
}

#[derive(Clone, Debug)]
struct SavedMovement {
    space: MovementSpace,
    velocity: Vector2,
    acceleration: Vector2,
    max_speed: f32,
    damping: f32,
    follow: Option<Follow>,
    script: Option<ScriptedMovement>,
    next_move_id: u64,
    wrap: (bool, bool),
}

#[derive(Clone, Debug)]
struct SavedAnimator {
    cycle: Option<Cycle>,
    running: bool,
    frame_index: usize,
    reversed: bool,
    elapsed_in_frame: f64,
    hidden: bool,
}

#[derive(Clone, Debug)]
struct SavedSprite {
    id: SpriteId,
    name: Option<String>,
    layer: LayerId,
    profile: String,
    position: Vector2,
    visible: bool,
    frame: FrameRef,
    render_size: SizeF,
    rotation: f32,
    align: (HorizontalAlignment, VerticalAlignment),
    nudge: (f32, f32),
    z_order: i32,
    alpha: f32,
    tint: Color,
    collision: (CollisionAdjust, TileCollisionType, bool, bool, bool, bool, bool),
    resize: Option<ResizeState>,
    jiggle: Option<JiggleState>,
    movement: SavedMovement,
    animator: Option<SavedAnimator>,
}

#[derive(Clone, Debug)]
struct SavedCamera {
    position: Vector2,
    world_bounds: Option<RectangleF>,
    motion: CameraMotion,
    follow: Option<CameraFollow>,
    follow_lerp: f32,
    dead_zone: Option<Rectangle>,
    metrics: (SizeF, SizeF),
    wrap: WrapPeriods,
}

#[derive(Clone, Debug)]
struct SavedView {
    id: ViewId,
    rect: Rectangle,
    zoom: f32,
    zoom_limits: (f32, f32),
    zoom_animation: ZoomAnimation,
    screen_offset: Vector2,
    z_order: i32,
    layout: ViewLayout,
    zoom_anchor: Option<ZoomAnchor>,
    name: Option<String>,
    camera: SavedCamera,
}

#[derive(Debug)]
struct SavedSurface {
    id: ParticleSurfaceId,
    mode: ParticleSurfaceMode,
    bounds: RectangleF,
    name: Option<String>,
    max_particles: usize,
    gravity: (f32, f32),
    emit_scale: f32,
    margins: (f32, f32),
    visible: bool,
    active: bool,
    z_order: i32,
    random_state: u64,
    dropped: u64,
    emitters: Vec<(EmitterId, ParticleEmitter)>,
    particles: Vec<Particle>,
}

#[derive(Clone, Debug)]
struct SavedOverlay {
    id: DarknessOverlayId,
    mode: DarknessMode,
    name: Option<String>,
    color: Color,
    opacity: u8,
    ratios: (f32, f32, f32),
    visible: bool,
    light_map_size: Size,
    z_order: i32,
    sources: Vec<(RevealSourceId, RevealSource)>,
    tracked_layers: Vec<(LightLayerId, TrackOptions)>,
}

#[derive(Clone, Debug)]
struct SavedTimer {
    id: TimerId,
    name: Option<String>,
    timer_type: TimerType,
    cycles: TimerCycles,
    length: f64,
    elapsed: f64,
    paused: bool,
    tick_count: u64,
}

/// A sound effect still playing: replayed from where it is.
#[derive(Clone, Debug)]
struct SavedVoice {
    key: String,
    options: codebrix_gameengine::audio::SfxPlayOptions,
    played_seconds: f64,
}

#[derive(Clone, Debug)]
struct SavedMusic {
    track: MusicTrack,
    position: f64,
    clock: f64,
}

/// The developer's own save: plain values, no engine object.
#[derive(Debug)]
struct SavedGame {
    browser_frame: u64,
    browser_time: f64,
    sound_now: f64,
    engine_time: f64,
    accumulator: f64,
    total_steps: u64,
    views_time: f64,
    last_device: InputDeviceKind,
    game: (u32, u32, u64, bool, World),
    layers: Vec<SavedLayer>,
    sprites: Vec<SavedSprite>,
    views: Vec<SavedView>,
    surfaces: Vec<SavedSurface>,
    lights: Vec<(LightId, RadialLight)>,
    overlays: Vec<SavedOverlay>,
    effects: Vec<(EffectId, ActiveEffect)>,
    effect_values: Vec<(EffectTarget, EffectChannelValues)>,
    effects_random: u64,
    timers: Vec<SavedTimer>,
    music: Option<SavedMusic>,
    voices: Vec<SavedVoice>,
}

fn save(host: &Host) -> SavedGame {
    let e = &host.engine;
    let m = &e.managers;
    let scene = m.scenes.active().unwrap();
    let layers = scene
        .layers()
        .iter()
        .map(|l| SavedLayer {
            id: l.id(),
            columns: l.columns(),
            rows: l.rows(),
            tile_size: l.tile_size(),
            z_order: l.z_order(),
            parallax: l.parallax(),
            coordinate_system: l.coordinate_system(),
            visible: l.visible(),
            wrap: (l.wrap_horizontally(), l.wrap_vertically()),
            origin_px: l.origin_px(),
            debug: (l.show_grid_lines(), l.show_collision_boxes()),
            tiles: l.tiles().map(|(p, t)| (p, t.clone())).collect(),
        })
        .collect();
    let sprites = m
        .sprites
        .iter()
        .map(|(id, s)| SavedSprite {
            id,
            name: s.name().map(str::to_string),
            layer: s.layer(),
            profile: s.collision_profile().to_string(),
            position: s.position(),
            visible: s.visible,
            frame: s.frame(),
            render_size: s.render_size(),
            rotation: s.rotation(),
            align: (s.horiz_align, s.vert_align),
            nudge: (s.nudge_x, s.nudge_y),
            z_order: s.z_order,
            alpha: s.alpha,
            tint: s.tint,
            collision: (
                s.collision_adjust(),
                s.collision_type(),
                s.is_collision_adjust_seeded(),
                s.is_collision_type_seeded(),
                s.adjust_collision_area_by_frame,
                s.collision_type_by_frame,
                s.collisions_enabled(),
            ),
            resize: s.resize_state(),
            jiggle: s.jiggle_state(),
            movement: SavedMovement {
                space: s.movement.movement_space(),
                velocity: s.movement.velocity(),
                acceleration: s.movement.acceleration(),
                max_speed: s.movement.max_speed(),
                damping: s.movement.linear_damping(),
                follow: s.movement.follow(),
                script: s.movement.script(),
                next_move_id: s.movement.next_move_id(),
                wrap: (s.movement.wrap_x, s.movement.wrap_y),
            },
            animator: s.animator.as_ref().map(|a| SavedAnimator {
                cycle: a.current_cycle().cloned(),
                running: a.is_running(),
                frame_index: a.frame_index(),
                reversed: a.is_reversed(),
                elapsed_in_frame: a.elapsed_in_frame(),
                hidden: a.is_hidden(),
            }),
        })
        .collect();
    let views = m
        .views
        .views()
        .into_iter()
        .map(|(id, v)| {
            let c = v.camera();
            let p = v.viewport();
            SavedView {
                id,
                rect: p.target_rect_px(),
                zoom: p.zoom(),
                zoom_limits: (p.min_zoom(), p.max_zoom()),
                zoom_animation: p.zoom_animation(),
                screen_offset: p.screen_offset_px(),
                z_order: v.z_order(),
                layout: v.layout(),
                zoom_anchor: v.zoom_anchor(),
                name: v.name().map(str::to_string),
                camera: SavedCamera {
                    position: c.position_px(),
                    world_bounds: c.world_bounds_px(),
                    motion: c.motion(),
                    follow: c.follow(),
                    follow_lerp: c.follow_lerp_per_second(),
                    dead_zone: c.dead_zone_px(),
                    metrics: (c.view_size_px(), c.visible_size_px()),
                    wrap: c.wrap_periods(),
                },
            }
        })
        .collect();
    let surfaces = m
        .particles
        .surface_ids()
        .into_iter()
        .map(|id| {
            let s = m.particles.surface(id).unwrap();
            SavedSurface {
                id,
                mode: s.mode,
                bounds: s.bounds,
                name: s.name.clone(),
                max_particles: s.max_particles,
                gravity: (s.gravity_x, s.gravity_y),
                emit_scale: s.global_emit_scale,
                margins: (s.culling_margin_x, s.culling_margin_y),
                visible: s.visible,
                active: s.active,
                z_order: s.z_order,
                random_state: s.random.state(),
                dropped: s.dropped_count,
                emitters: s.emitter_ids().into_iter().map(|e| (e, s.emitter(e).unwrap().clone_settings())).collect(),
                particles: s.particles().to_vec(),
            }
        })
        .collect();
    let lights = m.lighting.light_ids().into_iter().map(|id| (id, m.lighting.light(id).unwrap().clone())).collect();
    let overlays = m
        .lighting
        .darkness_ids()
        .into_iter()
        .map(|id| {
            let o = m.lighting.darkness(id).unwrap();
            SavedOverlay {
                id,
                mode: o.mode,
                name: o.name.clone(),
                color: o.darkness_color,
                opacity: o.darkness_opacity,
                ratios: (o.inner_clear_radius_ratio, o.midpoint_radius_ratio, o.midpoint_strength),
                visible: o.visible,
                light_map_size: o.light_map_size,
                z_order: o.z_order,
                sources: o.reveal_source_ids().into_iter().map(|s| (s, o.reveal_source(s).unwrap().clone())).collect(),
                tracked_layers: o.tracked_light_layers().to_vec(),
            }
        })
        .collect();
    let effects = m.effects.active_effects().into_iter().map(|(id, a)| (id, a.clone())).collect();
    let effect_values = m.effects.targets_with_values().into_iter().map(|t| (t, m.effects.channel_values(t))).collect();
    let timers = m
        .timers
        .ids()
        .into_iter()
        .map(|id| {
            let t = m.timers.timer(id).unwrap();
            SavedTimer {
                id,
                name: t.name.clone(),
                timer_type: t.timer_type,
                cycles: t.cycles,
                length: t.length_seconds(),
                elapsed: t.elapsed_seconds,
                paused: t.paused,
                tick_count: t.tick_count,
            }
        })
        .collect();
    let music = m.music.now_playing().map(|t| SavedMusic { track: t.clone(), position: m.music.position().unwrap(), clock: m.music.clock() });
    let g = &host.game;
    SavedGame {
        browser_frame: host.frame,
        browser_time: host.time,
        sound_now: host_sound_now(host),
        engine_time: e.time(),
        accumulator: e.step_clock().accumulator(),
        total_steps: e.step_clock().total_steps(),
        views_time: m.views.time(),
        last_device: e.input.last_device_used(),
        game: (g.jumps, g.blips, g.fixed_steps, g.music_started, g.world.unwrap()),
        layers,
        sprites,
        views,
        surfaces,
        lights,
        overlays,
        effects,
        effect_values,
        effects_random: m.effects.random().state(),
        timers,
        music,
        voices: m
            .audio
            .active_voices()
            .iter()
            .map(|v| SavedVoice { key: v.key.clone(), options: v.options.clone(), played_seconds: host_sound_now(host) - v.started_at })
            .collect(),
    }
}

fn host_sound_now(host: &Host) -> f64 {
    use codebrix_gameengine::audio::output::SoundOutput;
    host.sound.now()
}

/// A fresh engine and game, with the save put back through public setters only.
fn restore(saved: &SavedGame) -> Host {
    let mut engine = Engine::new(config());
    engine.set_canvas_size(W as f32, H as f32, 1.0);
    load_assets(&mut engine);
    let sound = RecordingSoundOutput::new();
    sound.set_started(false);
    sound.add_sound("blip.ogg", Some(0.2));
    sound.add_stream("theme.ogg", Some(30.0));
    sound.set_now(saved.sound_now);
    let shared = SharedSoundOutput::new(sound.clone());
    engine.managers.audio.set_output(shared.clone());
    engine.managers.music.set_output(shared);
    let pads = Rc::new(RefCell::new(SimulatedGamepadSource { rumble_supported: true, ..SimulatedGamepadSource::default() }));
    engine.set_gamepad_source(Box::new(pads.clone()));
    let mut game = Arena::new();
    let (jumps, blips, fixed_steps, music_started, world) = saved.game;
    game.jumps = jumps;
    game.blips = blips;
    game.fixed_steps = fixed_steps;
    game.music_started = music_started;
    game.world = Some(world);
    let mut host = Host { engine, game, sound, pads, frame: saved.browser_frame, time: saved.browser_time, requests: Vec::new() };
    // The page already had its start action: start without one (the requests follow as usual).
    host.engine.start_now();
    host.carry_out_requests();
    let e = &mut host.engine;
    e.set_time(saved.engine_time);
    e.step_clock_mut().set_accumulator(saved.accumulator);
    e.step_clock_mut().set_total_steps(saved.total_steps);
    e.input.set_last_device_used(saved.last_device);
    let m = &mut e.managers;
    // Scene and layers, under their saved ids.
    let scene = m.scenes.create_scene();
    for l in &saved.layers {
        let mut layer = SceneLayer::new(
            l.columns,
            l.rows,
            LayerOptions { tile_width: l.tile_size.width, tile_height: l.tile_size.height, z_order: l.z_order, parallax: l.parallax, coordinate_system: l.coordinate_system },
        );
        layer.set_id(l.id);
        layer.set_visible(l.visible);
        layer.set_wrap_horizontally(l.wrap.0);
        layer.set_wrap_vertically(l.wrap.1);
        layer.set_origin_px(l.origin_px);
        layer.set_show_grid_lines(l.debug.0);
        layer.set_show_collision_boxes(l.debug.1);
        for (p, t) in &l.tiles {
            layer.set_tile(p.x, p.y, t.clone());
        }
        m.scenes.scene_mut(scene).unwrap().insert_layer(layer).unwrap();
    }
    // Sprites, in their saved order (a save in id order comes back under the same ids).
    for s in &saved.sprites {
        let id = m.sprites.create_sprite(s.layer, s.frame, s.name.as_deref(), Some(&s.profile)).unwrap();
        assert_eq!(id, s.id, "made in the same order, a sprite gets its saved id back");
        let p = m.sprites.get_mut(id).unwrap();
        p.set_position(s.position).unwrap();
        p.visible = s.visible;
        p.set_render_size(s.render_size).unwrap();
        p.set_rotation(s.rotation).unwrap();
        (p.horiz_align, p.vert_align) = s.align;
        (p.nudge_x, p.nudge_y) = s.nudge;
        p.z_order = s.z_order;
        p.alpha = s.alpha;
        p.tint = s.tint;
        let (adjust, kind, adjust_seeded, type_seeded, by_frame_adjust, by_frame_type, enabled) = s.collision;
        p.adjust_collision_area_by_frame = by_frame_adjust;
        p.collision_type_by_frame = by_frame_type;
        p.restore_collision(adjust, kind, adjust_seeded, type_seeded);
        p.set_collisions_enabled(enabled);
        p.set_resize_state(s.resize);
        p.set_jiggle_state(s.jiggle);
        let mv = &s.movement;
        p.movement.set_movement_space(mv.space);
        p.movement.restore_velocity(mv.velocity, mv.acceleration);
        p.movement.set_max_speed(mv.max_speed);
        p.movement.set_linear_damping(mv.damping);
        p.movement.set_follow(mv.follow);
        p.movement.set_script(mv.script);
        p.movement.set_next_move_id(mv.next_move_id);
        (p.movement.wrap_x, p.movement.wrap_y) = mv.wrap;
        p.animator = s.animator.as_ref().map(|a| {
            let mut animator = codebrix_gameengine::animation::Animator::new();
            animator.set_current_cycle(a.cycle.clone());
            animator.set_running(a.running);
            animator.set_frame_index(a.frame_index);
            animator.set_reversed(a.reversed);
            animator.set_elapsed_in_frame(a.elapsed_in_frame);
            animator.set_hidden(a.hidden);
            animator
        });
    }
    // Views and cameras.
    m.views.clear_views();
    for v in &saved.views {
        let mut viewport = Viewport::new(v.rect, v.zoom);
        viewport.set_zoom_limits(v.zoom_limits.0, v.zoom_limits.1);
        viewport.snap_zoom(v.zoom);
        viewport.set_zoom_animation(v.zoom_animation);
        viewport.set_screen_offset_px(v.screen_offset);
        let mut camera = Camera::new();
        camera.set_view_metrics(v.camera.metrics.0, v.camera.metrics.1);
        camera.set_world_bounds_px(v.camera.world_bounds);
        camera.set_wrap_periods(v.camera.wrap);
        camera.set_follow_lerp_per_second(v.camera.follow_lerp);
        camera.set_dead_zone_px(v.camera.dead_zone);
        camera.set_position_px(v.camera.position);
        camera.set_motion(v.camera.motion);
        camera.set_follow(v.camera.follow);
        let mut view = View::new(v.rect, v.zoom, v.z_order);
        view.set_viewport(viewport);
        view.set_camera(camera);
        view.set_layout(v.layout);
        view.set_zoom_anchor(v.zoom_anchor);
        view.set_name(v.name.as_deref());
        m.views.insert_view_at(v.id, view);
    }
    m.views.set_time(saved.views_time);
    // Particles.
    for s in &saved.surfaces {
        let id = m.particles.create_surface(s.mode, s.bounds, s.name.as_deref(), s.max_particles);
        assert_eq!(id, s.id);
        let surface = m.particles.surface_mut(id).unwrap();
        (surface.gravity_x, surface.gravity_y) = s.gravity;
        surface.global_emit_scale = s.emit_scale;
        (surface.culling_margin_x, surface.culling_margin_y) = s.margins;
        surface.visible = s.visible;
        surface.active = s.active;
        surface.z_order = s.z_order;
        surface.random.set_state(s.random_state);
        surface.dropped_count = s.dropped;
        for (eid, emitter) in &s.emitters {
            surface.insert_emitter_at(*eid, emitter.clone_settings());
        }
        *surface.particles_mut() = s.particles.clone();
    }
    // Lights and darkness.
    for (id, light) in &saved.lights {
        m.lighting.insert_light_at(*id, light.clone());
    }
    for o in &saved.overlays {
        let mut overlay = DarknessOverlay::new(o.mode, o.name.as_deref());
        overlay.darkness_color = o.color;
        overlay.darkness_opacity = o.opacity;
        (overlay.inner_clear_radius_ratio, overlay.midpoint_radius_ratio, overlay.midpoint_strength) = o.ratios;
        overlay.visible = o.visible;
        overlay.light_map_size = o.light_map_size;
        overlay.z_order = o.z_order;
        for (sid, source) in &o.sources {
            overlay.insert_reveal_source_at(*sid, source.clone());
        }
        overlay.set_tracked_light_layers(o.tracked_layers.clone());
        m.lighting.insert_darkness_at(o.id, overlay);
    }
    // Display effects, timers, music.
    for (id, effect) in &saved.effects {
        m.effects.restore_effect(*id, effect.clone()).unwrap();
    }
    for (target, values) in &saved.effect_values {
        m.effects.set_channel_values(*target, *values);
    }
    m.effects.set_random(SeededRandom::new(saved.effects_random));
    for t in &saved.timers {
        let mut timer = Timer::new(t.name.as_deref(), t.timer_type, t.cycles, t.length).unwrap();
        timer.elapsed_seconds = t.elapsed;
        timer.paused = t.paused;
        timer.tick_count = t.tick_count;
        m.timers.insert_at(t.id, timer).unwrap();
    }
    if let Some(music) = &saved.music {
        m.music.set_clock(music.clock);
        m.music.play(music.track.clone(), 0.0, MusicTransitionQuantize::Immediate).unwrap();
        assert!(m.music.seek(music.position));
    }
    for v in &saved.voices {
        let options = codebrix_gameengine::audio::SfxPlayOptions { at: None, offset_seconds: v.options.offset_seconds + v.played_seconds, ..v.options.clone() };
        assert!(m.audio.play_sfx(&v.key, &options).is_some());
    }
    host
}

/// The draw lists of a frame (z order, commands) and what is playing (name, looping, position in
/// milliseconds).
type FrameRecord = (Vec<(i32, Vec<DrawCommand>)>, Vec<(String, bool, u32)>);

/// What the renderer and the speakers get in one frame, for comparing two engines.
fn frame_record(host: &Host) -> FrameRecord {
    let lists = host.engine.frame_output().in_draw_order().iter().map(|l| (l.z_order, l.snapshot.commands().to_vec())).collect();
    use codebrix_gameengine::audio::output::SoundOutput;
    let sounds = host
        .sound
        .playing()
        .into_iter()
        .map(|i| (i.name.clone(), i.request.looping, (host.sound.position(i.id).unwrap_or(-1.0) * 1000.0).round() as u32))
        .collect();
    (lists, sounds)
}

#[test]
fn a_running_game_saved_with_the_public_api_restores_into_a_fresh_engine_exactly() {
    let mut original = Host::new();
    original.pads.borrow_mut().pads.push(standard_pad());
    original.frame();
    original.click(160.0, 120.0);
    // Play a while: run, jump, let the sparks and the flicker and the fade go on.
    original.frames(5);
    original.input(InputEvent::key_down(KeyCode::ArrowRight));
    original.frames(12);
    original.input(InputEvent::key_up(KeyCode::ArrowRight));
    original.pads.borrow_mut().pads[0].buttons[0].pressed = true;
    original.frames(2);
    original.pads.borrow_mut().pads[0].buttons[0].pressed = false;
    original.frames(3);
    // Mid-jump, mid-fade, particles alive, the timer part-way: SAVE (nothing is held).
    let effect_running = !original.engine.managers.effects.active_effects().is_empty();
    assert!(effect_running, "saved while the fade-in still runs");
    assert!(original.engine.managers.particles.active_particle_count() > 0);
    let saved = save(&original);
    let mut restored = restore(&saved);
    restored.pads.borrow_mut().pads.push(standard_pad());

    // Both engines, the same input, frame after frame.
    let script: Vec<(u32, Option<InputEvent>, Option<bool>)> = vec![
        (0, None, None),
        (5, Some(InputEvent::key_down(KeyCode::ArrowLeft)), None),
        (25, Some(InputEvent::key_up(KeyCode::ArrowLeft)), None),
        (30, None, Some(true)),
        (32, None, Some(false)),
    ];
    for frame in 0..90u32 {
        for (at, event, pad_a) in &script {
            if *at != frame {
                continue;
            }
            for host in [&mut original, &mut restored] {
                if let Some(e) = event {
                    host.input(e.clone());
                }
                if let Some(down) = pad_a {
                    host.pads.borrow_mut().pads[0].buttons[0].pressed = *down;
                }
            }
        }
        original.frame();
        restored.frame();
        let (a_lists, a_sounds) = frame_record(&original);
        let (b_lists, b_sounds) = frame_record(&restored);
        assert_eq!(a_lists.len(), b_lists.len(), "frame {frame}: list count");
        for ((za, la), (zb, lb)) in a_lists.iter().zip(&b_lists) {
            assert_eq!(za, zb, "frame {frame}");
            assert_eq!(la.len(), lb.len(), "frame {frame}: z {za}: command count");
            for (i, (ca, cb)) in la.iter().zip(lb).enumerate() {
                assert_eq!(ca, cb, "frame {frame}: z {za}: command {i}");
            }
        }
        assert_eq!(a_sounds, b_sounds, "frame {frame}: what is playing");
    }
    // The game went on the same way in both.
    assert_eq!(original.game.jumps, restored.game.jumps);
    assert_eq!(original.game.blips, restored.game.blips);
    assert_eq!(original.player_position(), restored.player_position());
    assert!(original.game.jumps >= 2);
}

// ---- input from a hostile page never panics ------------------------------------------------------

#[test]
fn garbage_input_sizes_and_pads_never_panic() {
    let mut host = Host::new();
    host.frame();
    host.click(160.0, 120.0);
    let bad = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -1e30, 1e30, 0.0, -0.0];
    let mut pads = Vec::new();
    for i in 0..9u32 {
        let mut p = standard_pad();
        p.index = i;
        p.id = format!("pad {i}");
        p.buttons.truncate((i * 3) as usize % 18);
        p.axes = vec![f64::NAN, f64::INFINITY, -7.0, 1e300].into_iter().take(i as usize % 5).collect();
        p.connected = i % 4 != 3;
        p.mapping = if i % 2 == 0 { codebrix_gameengine::input::gamepad_mapping::RawMapping::Standard } else { codebrix_gameengine::input::gamepad_mapping::RawMapping::Unknown };
        pads.push(p);
    }
    host.pads.borrow_mut().pads = pads;
    for (n, x) in bad.iter().enumerate() {
        let y = bad[(n + 3) % bad.len()];
        for kind in [PointerKind::Mouse, PointerKind::Touch, PointerKind::Pen] {
            host.input(InputEvent::pointer_down(n as i64, kind, *x, y));
            host.input(InputEvent::pointer_move(n as i64, kind, y, *x, true));
            host.input(InputEvent::pointer_up(n as i64, kind, *x, *x));
        }
        host.input(InputEvent::Wheel { delta_x: *x, delta_y: y });
        host.input(InputEvent::RelativeMouseMove { dx: *x, dy: y });
        host.input(InputEvent::KeyDown { code: "NotAKey".into(), key: "\u{0}".into(), repeat: n % 2 == 0, modifiers: codebrix_gameengine::input::Modifiers::NONE });
        host.input(InputEvent::KeyUp { code: String::new(), key: String::new(), modifiers: codebrix_gameengine::input::Modifiers::NONE });
        host.engine.set_canvas_size(*x, y, bad[(n + 1) % bad.len()]);
        host.engine.rumble(n, *x, y, f64::NAN);
        let _ = host.engine.open_link("javascript:alert(1)");
        host.frame();
        host.engine.run_frame(&mut codebrix_gameengine::engine::NoGame, FrameTime::new(9999, f64::NAN, f64::INFINITY));
    }
    host.input(InputEvent::FocusLost);
    host.input(InputEvent::PageHidden);
    host.input(InputEvent::PageShown);
    host.input(InputEvent::FocusGained);
    host.engine.set_canvas_size(W as f32, H as f32, 1.0);
    host.frames(5);
    assert!(host.engine.is_running());
    assert!(host.engine.input.gamepads.count() <= 4, "at most four pads");
}

// ---- the pad numbers the .NET samples show -------------------------------------------------------
//
// From the BrixInvaders desktop sample's own tests (GameControlsTests, FakeDevices): a stick's
// y is positive UP; with the dead zone 0.15 a stick x of 0.1 moves nothing, 0.5 moves at 0.5 (not
// rescaled) and -1 at -1; a stick pushed up past 0.5 is a menu Up; released below 0.3.

#[test]
fn the_stick_numbers_match_the_desktop_samples() {
    let mut host = Host::new();
    host.pads.borrow_mut().pads.push(standard_pad());
    host.frame();
    host.click(160.0, 120.0);
    host.frame();
    let profile = InputBindingProfile::new("Menu")
        .bind("MoveLeft", [InputBinding::key(KeyCode::ArrowLeft), InputBinding::dpad(StickDirection::LEFT)])
        .bind("MoveRight", [InputBinding::key(KeyCode::ArrowRight), InputBinding::dpad(StickDirection::RIGHT)])
        .bind("MenuUp", [InputBinding::key(KeyCode::ArrowUp), InputBinding::stick_push(GamepadStick::Left, StickDirection::UP)])
        .bind("MenuDown", [InputBinding::key(KeyCode::ArrowDown), InputBinding::stick_push(GamepadStick::Left, StickDirection::DOWN)]);
    let mut map = InputActionMap::new(profile);
    map.stick_dead_zone = 0.15;
    map.update(&mut host.engine.input, DT);
    for (x, expected) in [(0.1, 0.0), (0.5, 0.5), (-1.0, -1.0)] {
        host.pads.borrow_mut().pads[0].axes[0] = x;
        host.frame();
        map.update(&mut host.engine.input, DT);
        let axis = map.get_axis("MoveLeft", "MoveRight", Some(GamepadStick::Left), false);
        assert!((axis - expected as f32).abs() < 1e-6, "stick x {x}: axis {axis}");
    }
    host.pads.borrow_mut().pads[0].axes[0] = 0.0;
    // The browser reports a stick pushed UP as a NEGATIVE axis 1; the engine's y is positive up.
    host.pads.borrow_mut().pads[0].axes[1] = -0.6;
    host.frame();
    map.update(&mut host.engine.input, DT);
    assert!(host.engine.input.gamepads.pad(0).unwrap().stick(GamepadStick::Left).y > 0.5);
    assert!(map.was_pressed("MenuUp"), "pushed up past 0.5");
    assert!(!map.was_pressed("MenuDown"));
    host.pads.borrow_mut().pads[0].axes[1] = -0.4;
    host.frame();
    map.update(&mut host.engine.input, DT);
    assert!(map.is_held("MenuUp"), "still on above the release threshold");
    host.pads.borrow_mut().pads[0].axes[1] = -0.2;
    host.frame();
    map.update(&mut host.engine.input, DT);
    assert!(!map.is_held("MenuUp"), "released below 0.3");
    // get_axis with vertical = true reads the stick in SCREEN direction (down positive).
    host.pads.borrow_mut().pads[0].axes[1] = 0.8;
    host.frame();
    map.update(&mut host.engine.input, DT);
    assert!(map.get_axis("MenuUp", "MenuDown", Some(GamepadStick::Left), true) > 0.5);
}

use super::*;
use crate::animation::{Animator, AnimatorEvent, Cycle, CycleLibrary, CycleType, FrameSequence};
use crate::collision::{CollisionAdjust, CollisionMasks, CollisionResponseType, ContactKind, TileCollisionType};
use crate::draw::{DrawCommand, ImageSource};
use crate::engine::{CycleContext, Managers};
use crate::handle::Handle;
use crate::ids::{TextureId, TilesheetId};
use crate::math::{Color, Size};
use crate::movement::easing::EasingKind;
use crate::movement::MovementEvent;
use crate::tilesheet::RegionOptions;

fn layer(i: u32) -> LayerId {
    Handle::from_parts(i, 0)
}

/// A registry with a 64 x 32 sheet cut into two 32 x 32 frames: frame 0 Blocking with a 4 px top
/// inset, frame 1 None.
fn sheet() -> (TilesheetRegistry, TilesheetId) {
    let mut reg = TilesheetRegistry::new();
    let id = reg.add("hero", TextureId(1), Size::new(64, 32));
    let s = reg.get_mut(id).unwrap();
    let r = s.default_region_mut();
    r.tile_size = Size::new(32, 32);
    r.collision_type = TileCollisionType::Blocking;
    r.collision_adjust = CollisionAdjust::new(4, 0, 0, 0);
    r.set_frame_collision_type(1, 0, TileCollisionType::None);
    r.set_frame_collision_adjust(1, 0, CollisionAdjust::new(0, 0, 8, 8));
    (reg, id)
}

fn frame(reg: &TilesheetRegistry, id: TilesheetId, x: u32) -> FrameRef {
    reg.get(id).unwrap().frame(x, 0)
}

fn manager_with_grid() -> SpriteManager {
    let mut m = SpriteManager::new();
    m.set_layer_grid(layer(1), LayerGrid::orthogonal(SizeF::new(32.0, 32.0), Vector2::ZERO, 10, 10));
    m
}

#[test]
fn new_sprites_take_the_layer_tile_size_and_the_actor_profile() {
    let (reg, id) = sheet();
    let mut m = manager_with_grid();
    let s = m.create_sprite(layer(1), frame(&reg, id, 0), Some("hero"), None).unwrap();
    let sprite = m.get(s).unwrap();
    assert_eq!(sprite.render_size(), SizeF::new(32.0, 32.0));
    assert_eq!(sprite.collision_profile(), "Actor");
    assert_eq!(sprite.name(), Some("hero"));
    assert_eq!(sprite.layer(), layer(1));
    assert!(sprite.visible);
    assert_eq!(m.sprite_by_name("hero"), Some(s));
    assert!(m.create_sprite(layer(1), frame(&reg, id, 0), Some("hero"), None).is_err(), "names are unique");
    assert!(m.create_sprite(layer(1), frame(&reg, id, 0), Some(" "), None).is_err());
    let p = m.create_sprite(layer(1), frame(&reg, id, 0), None, Some("Projectile")).unwrap();
    assert_eq!(m.get(p).unwrap().collision_profile(), "Projectile");
    assert_eq!(m.len(), 2);
    m.set_sprite_name(p, Some("bolt")).unwrap();
    assert!(m.set_sprite_name(p, Some("hero")).is_err());
    m.set_sprite_name(p, None).unwrap();
    assert_eq!(m.sprite_by_name("bolt"), None);
}

#[test]
fn sprites_stand_on_the_bottom_centre_of_their_cell() {
    let (reg, id) = sheet();
    let mut m = manager_with_grid();
    let s = m.create_sprite(layer(1), frame(&reg, id, 0), None, None).unwrap();
    let sprite = m.get_mut(s).unwrap();
    sprite.set_position(Vector2::new(2.0, 1.0)).unwrap();
    sprite.set_render_size(SizeF::new(16.0, 24.0)).unwrap();
    assert_eq!(m.draw_location_world(s), Some(RectangleF::new(72.0, 40.0, 16.0, 24.0)));
    let sprite = m.get_mut(s).unwrap();
    sprite.horiz_align = HorizontalAlignment::Left;
    sprite.vert_align = VerticalAlignment::Top;
    sprite.nudge_x = 1.0;
    sprite.nudge_y = -2.0;
    assert_eq!(m.draw_location_world(s), Some(RectangleF::new(65.0, 30.0, 16.0, 24.0)));
    let sprite = m.get_mut(s).unwrap();
    sprite.horiz_align = HorizontalAlignment::Right;
    sprite.vert_align = VerticalAlignment::Center;
    assert_eq!(m.draw_location_world(s), Some(RectangleF::new(81.0, 34.0, 16.0, 24.0)));
    assert_eq!(m.world_position(s), Some(Vector2::new(64.0, 32.0)));
    assert!(m.get_mut(s).unwrap().set_position(Vector2::new(f32::NAN, 0.0)).is_err());
    assert!(m.get_mut(s).unwrap().set_render_size(SizeF::new(f32::INFINITY, 1.0)).is_err());
    m.get_mut(s).unwrap().set_render_size(SizeF::new(-4.0, 3.0)).unwrap();
    assert_eq!(m.get(s).unwrap().render_size(), SizeF::new(0.0, 3.0));
}

#[test]
fn the_first_frame_seeds_collision_values_unless_set_first() {
    let (reg, id) = sheet();
    let mut m = manager_with_grid();
    let a = m.create_sprite(layer(1), frame(&reg, id, 0), None, None).unwrap();
    let b = m.create_sprite(layer(1), frame(&reg, id, 0), None, None).unwrap();
    m.get_mut(b).unwrap().set_collision_type(TileCollisionType::Trigger);
    m.refresh_frame_metadata(&reg);
    assert_eq!(m.get(a).unwrap().collision_type(), TileCollisionType::Blocking);
    assert_eq!(m.get(a).unwrap().collision_adjust(), CollisionAdjust::new(4, 0, 0, 0));
    assert_eq!(m.get(b).unwrap().collision_type(), TileCollisionType::Trigger, "set first, so not seeded");
    assert_eq!(m.get(b).unwrap().collision_adjust(), CollisionAdjust::new(4, 0, 0, 0), "the inset was still seeded");
    assert_eq!(m.collision_area_world(a), Some(RectangleF::new(0.0, 4.0, 32.0, 28.0)));
    // A later frame changes nothing without the by-frame flags...
    m.get_mut(a).unwrap().set_frame(frame(&reg, id, 1));
    m.refresh_frame_metadata(&reg);
    assert_eq!(m.get(a).unwrap().collision_type(), TileCollisionType::Blocking);
    // ...and moves them with the flags.
    let s = m.get_mut(a).unwrap();
    s.adjust_collision_area_by_frame = true;
    s.collision_type_by_frame = true;
    s.set_frame(frame(&reg, id, 0));
    s.set_frame(frame(&reg, id, 1));
    m.refresh_frame_metadata(&reg);
    assert_eq!(m.get(a).unwrap().collision_type(), TileCollisionType::None);
    assert_eq!(m.get(a).unwrap().collision_adjust(), CollisionAdjust::new(0, 0, 8, 8));
    assert!(m.get(a).unwrap().is_collision_adjust_seeded());
    // An unknown frame seeds nothing and waits.
    let c = m.create_sprite(layer(1), FrameRef { tilesheet: Handle::from_parts(9, 9), region: 0, x: 0, y: 0 }, None, None).unwrap();
    m.refresh_frame_metadata(&reg);
    assert!(!m.get(c).unwrap().is_collision_type_seeded());
}

#[test]
fn collisions_enabled_is_a_projection_of_the_type() {
    let (reg, id) = sheet();
    let mut m = manager_with_grid();
    let s = m.create_sprite(layer(1), frame(&reg, id, 1), None, None).unwrap();
    let sprite = m.get_mut(s).unwrap();
    assert!(!sprite.collisions_enabled());
    sprite.set_collisions_enabled(true);
    assert_eq!(sprite.collision_type(), TileCollisionType::Blocking);
    sprite.set_collision_type(TileCollisionType::Trigger);
    sprite.set_collisions_enabled(true);
    assert_eq!(sprite.collision_type(), TileCollisionType::Trigger, "an enabled type stays");
    sprite.set_collisions_enabled(false);
    assert_eq!(sprite.collision_type(), TileCollisionType::None);
}

#[test]
fn native_size_when_not_sized_to_the_layer() {
    let (reg, id) = sheet();
    let mut m = manager_with_grid();
    m.size_new_sprites_to_scene_layer = false;
    let s = m.create_sprite(layer(1), frame(&reg, id, 0), None, None).unwrap();
    assert!(m.get(s).unwrap().is_size_from_frame());
    // Drawn at the frame's size even before a step.
    let mut out = DrawList::new();
    m.draw_layer(&ctx(layer(1), Transform2D::IDENTITY, RectangleF::new(0.0, 0.0, 320.0, 320.0)), &reg, &mut out);
    let DrawCommand::Image(img) = &out.commands()[0] else { panic!() };
    assert_eq!((img.width, img.height), (32.0, 32.0));
    m.refresh_frame_metadata(&reg);
    assert_eq!(m.get(s).unwrap().render_size(), SizeF::new(32.0, 32.0));
    assert!(!m.get(s).unwrap().is_size_from_frame());
}

#[test]
fn rotation_is_normalised_and_encloses_the_visual_bounds() {
    let (reg, id) = sheet();
    let mut m = manager_with_grid();
    let s = m.create_sprite(layer(1), frame(&reg, id, 0), None, None).unwrap();
    let sprite = m.get_mut(s).unwrap();
    sprite.set_render_size(SizeF::new(32.0, 16.0)).unwrap();
    sprite.set_rotation(-90.0).unwrap();
    assert_eq!(sprite.rotation(), 270.0);
    sprite.set_rotation(720.0).unwrap();
    assert_eq!(sprite.rotation(), 0.0);
    assert!(sprite.set_rotation(f32::NAN).is_err());
    sprite.set_rotation(90.0).unwrap();
    let vb = m.visual_bounds_world(s).unwrap();
    assert!((vb.width - 16.0).abs() < 1e-3 && (vb.height - 32.0).abs() < 1e-3, "{vb:?}");
    assert_eq!(m.collision_area_world(s).unwrap().width, 32.0, "the collision box stays axis-aligned");
}

#[test]
fn resize_pulse_and_their_events() {
    let (reg, id) = sheet();
    let mut m = manager_with_grid();
    let s = m.create_sprite(layer(1), frame(&reg, id, 0), None, None).unwrap();
    m.get_mut(s).unwrap().resize_to(SizeF::new(64.0, 64.0), 1.0).unwrap();
    m.step_movement(0.5);
    assert_eq!(m.get(s).unwrap().render_size(), SizeF::new(48.0, 48.0));
    m.step_movement(0.5);
    assert_eq!(m.get(s).unwrap().render_size(), SizeF::new(64.0, 64.0));
    assert!(m.get(s).unwrap().resize_state().is_none());
    let events = m.take_events();
    assert_eq!(events, vec![SpriteEvent { sprite: s, kind: SpriteEventKind::ResizeComplete }]);

    let sprite = m.get_mut(s).unwrap();
    sprite.scale_by(0.5, 0.0).unwrap();
    assert_eq!(sprite.render_size(), SizeF::new(32.0, 32.0), "0 seconds resizes at once");
    sprite.pulse_by(2.0, 0.5, 0.25, false).unwrap();
    m.step_movement(0.5);
    assert_eq!(m.get(s).unwrap().render_size(), SizeF::new(64.0, 64.0));
    m.step_movement(0.25);
    assert_eq!(m.get(s).unwrap().render_size(), SizeF::new(32.0, 32.0));
    assert!(m.get(s).unwrap().resize_state().is_none(), "a pulse without looping ends");
    assert_eq!(m.take_events().len(), 3, "the 0-second resize and both legs");

    let sprite = m.get_mut(s).unwrap();
    sprite.pulse_to(SizeF::new(40.0, 40.0), 0.5, 0.5, true).unwrap();
    for _ in 0..5 {
        m.step_movement(0.5);
    }
    assert!(m.get(s).unwrap().resize_state().is_some(), "a looping pulse goes on");
    m.get_mut(s).unwrap().stop_pulse(true);
    assert_eq!(m.get(s).unwrap().render_size(), SizeF::new(32.0, 32.0), "snapped back");
    m.get_mut(s).unwrap().pulse_by(2.0, 1.0, 1.0, true).unwrap();
    m.step_movement(0.5);
    m.get_mut(s).unwrap().stop_pulse(false);
    assert_eq!(m.get(s).unwrap().render_size(), SizeF::new(48.0, 48.0), "kept where it was");
    m.get_mut(s).unwrap().resize_to(SizeF::new(10.0, 10.0), 1.0).unwrap();
    m.get_mut(s).unwrap().cancel_resize();
    m.get_mut(s).unwrap().cancel_resize();
    let kinds: Vec<SpriteEventKind> = m.take_events().into_iter().map(|e| e.kind).collect();
    assert_eq!(kinds.iter().filter(|k| **k == SpriteEventKind::ResizeComplete).count(), 5 + 1 + 1 + 1);
    assert!(m.get_mut(s).unwrap().resize_to(SizeF::new(f32::NAN, 1.0), 1.0).is_err());
    assert!(m.get_mut(s).unwrap().pulse_to(SizeF::new(f32::NAN, 1.0), 1.0, 1.0, false).is_err());
}

#[test]
fn jiggle_is_visual_only_and_ends() {
    let (reg, id) = sheet();
    let mut m = manager_with_grid();
    let s = m.create_sprite(layer(1), frame(&reg, id, 0), None, None).unwrap();
    m.get_mut(s).unwrap().set_collisions_enabled(true);
    let before = (m.draw_location_world(s), m.collision_area_world(s), m.get(s).unwrap().render_size());
    m.get_mut(s).unwrap().jiggle_once(3.0, 2.0, 7.0, 0.2);
    m.step_movement(0.03);
    let o = m.get(s).unwrap().jiggle_offset();
    assert!(o != Vector2::ZERO && o.x.abs() <= 3.0 && o.y.abs() <= 2.0, "{o:?}");
    assert_eq!((m.draw_location_world(s), m.collision_area_world(s), m.get(s).unwrap().render_size()), before);
    m.step_movement(0.2);
    assert!(m.get(s).unwrap().jiggle_state().is_none());
    assert_eq!(m.get(s).unwrap().jiggle_offset(), Vector2::ZERO);
    m.get_mut(s).unwrap().start_jiggle(JiggleOptions { looping: true, ..JiggleOptions::default() });
    m.step_movement(10.0);
    assert!(m.get(s).unwrap().jiggle_state().is_some());
    m.get_mut(s).unwrap().stop_jiggle();
    assert!(m.get(s).unwrap().jiggle_state().is_none());
    m.get_mut(s).unwrap().start_jiggle(JiggleOptions { duration_seconds: 0.0, ..JiggleOptions::default() });
    assert!(m.get(s).unwrap().jiggle_state().is_none(), "a zero-length jiggle does nothing");
    let state = JiggleState { options: JiggleOptions { fade_out: true, duration_seconds: 1.0, ..JiggleOptions::default() }, elapsed_seconds: 1.0 };
    assert_eq!(state.offset(), Vector2::ZERO, "faded out at the end");
}

#[test]
fn movement_step_moves_follows_and_wraps() {
    let (reg, id) = sheet();
    let mut m = manager_with_grid();
    m.set_layer_grid(layer(2), LayerGrid::orthogonal(SizeF::new(16.0, 16.0), Vector2::ZERO, 0, 0));
    let a = m.create_sprite(layer(1), frame(&reg, id, 0), None, None).unwrap();
    let b = m.create_sprite(layer(2), frame(&reg, id, 0), None, None).unwrap();
    let sa = m.get_mut(a).unwrap();
    sa.set_position(Vector2::new(9.0, 0.0)).unwrap();
    sa.movement.wrap_x = true;
    sa.movement.set_velocity(Vector2::new(2.0, 1.0));
    m.get_mut(b).unwrap().movement.follow_sprite_hard(a, Vector2::ZERO);
    m.step_movement(1.0);
    assert_eq!(m.get(a).unwrap().position(), Vector2::new(1.0, 1.0), "wrapped at the layer's 10 columns");
    assert_eq!(m.get(b).unwrap().position(), Vector2::new(18.0, 0.0), "a's start (9, 0) = world (288, 0) = b's (18, 0)");
    // b is on a 16 px grid: a's (1, 1) on the 32 px grid is world (32, 32) = b's (2, 2), one step late.
    m.step_movement(1.0);
    assert_eq!(m.get(b).unwrap().position(), Vector2::new(2.0, 2.0));
    let id_move = m.get_mut(a).unwrap().movement.move_to(Vector2::new(5.0, 5.0), 0.0, EasingKind::Linear).unwrap();
    m.step_movement(0.1);
    assert_eq!(m.get(a).unwrap().position(), Vector2::new(5.0, 5.0));
    let events = m.take_events();
    assert!(events.contains(&SpriteEvent { sprite: a, kind: SpriteEventKind::Movement(MovementEvent::ScriptCompleted(id_move)) }));
    m.step_movement(0.0);
    m.step_movement(f64::NAN);
    assert_eq!(m.get(a).unwrap().position(), Vector2::new(5.0, 5.0));
}

#[test]
fn animators_set_the_frame_and_can_hide_the_sprite() {
    let (reg, id) = sheet();
    let mut lib = CycleLibrary::new();
    let mut m = manager_with_grid();
    let s = m.create_sprite(layer(1), frame(&reg, id, 0), None, None).unwrap();
    let mut cycle = Cycle::new(FrameSequence::from_frames([frame(&reg, id, 0), frame(&reg, id, 1)], CycleType::Simple), 0.5, "blink");
    cycle.hide_tile_on_cycle_end = true;
    let mut animator = Animator::with_cycle(cycle);
    animator.start_animation();
    m.get_mut(s).unwrap().animator = Some(animator);
    m.step_animations(0.25, &reg, &lib);
    assert_eq!(m.get(s).unwrap().frame(), frame(&reg, id, 0));
    m.step_animations(0.25, &reg, &lib);
    assert_eq!(m.get(s).unwrap().frame(), frame(&reg, id, 1));
    assert!(m.get(s).unwrap().is_hidden_by_animator());
    assert!(m.sprites_at_world_point(None, Vector2::new(16.0, 16.0)).is_empty(), "a hidden sprite is not picked");
    let mut out = DrawList::new();
    m.draw_layer(&ctx(layer(1), Transform2D::IDENTITY, RectangleF::new(0.0, 0.0, 320.0, 320.0)), &reg, &mut out);
    assert_eq!(out.count(), 0, "nor drawn");
    let kinds: Vec<SpriteEventKind> = m.take_events().into_iter().map(|e| e.kind).collect();
    assert!(kinds.contains(&SpriteEventKind::Animator(AnimatorEvent::Hidden)));
    // Library cycles by key.
    lib.register(Cycle::new(FrameSequence::from_frames([frame(&reg, id, 1)], CycleType::Repeating), 1.0, "idle"));
    assert!(m.get_mut(s).unwrap().animator.as_mut().unwrap().start_animation_key(&lib, "idle"));
}

fn ctx(layer: LayerId, world_to_screen: Transform2D, visible_world: RectangleF) -> LayerDrawContext<'static> {
    LayerDrawContext {
        scene: Handle::from_parts(0, 0),
        layer,
        view: Handle::from_parts(0, 0),
        world_to_screen,
        visible_world,
        zoom: 1.0,
        time: 0.0,
        image_index: 0,
        image_offsets: &[Vector2::ZERO],
    }
}

#[test]
fn draw_layer_emits_screen_space_frame_images_in_order() {
    let (reg, id) = sheet();
    let mut m = manager_with_grid();
    let back = m.create_sprite(layer(1), frame(&reg, id, 0), None, None).unwrap();
    let front = m.create_sprite(layer(1), frame(&reg, id, 1), None, None).unwrap();
    let far = m.create_sprite(layer(1), frame(&reg, id, 0), None, None).unwrap();
    let other_layer = m.create_sprite(layer(2), frame(&reg, id, 0), None, None).unwrap();
    let hidden = m.create_sprite(layer(1), frame(&reg, id, 0), None, None).unwrap();
    m.get_mut(back).unwrap().z_order = 0;
    m.get_mut(front).unwrap().z_order = 5;
    m.get_mut(front).unwrap().set_rotation(45.0).unwrap();
    m.get_mut(front).unwrap().alpha = 0.5;
    m.get_mut(front).unwrap().tint = Color::RED;
    m.get_mut(far).unwrap().set_position(Vector2::new(9.0, 9.0)).unwrap();
    m.get_mut(hidden).unwrap().visible = false;
    let _ = other_layer;
    // Camera at world (0, 0), zoom 2.
    let t = Transform2D::scale(Vector2::new(2.0, 2.0)).then(Transform2D::translation(Vector2::new(10.0, 0.0)));
    let mut out = DrawList::new();
    m.draw_layer(&ctx(layer(1), t, RectangleF::new(0.0, 0.0, 100.0, 100.0)), &reg, &mut out);
    let images: Vec<_> = out
        .commands()
        .iter()
        .filter_map(|c| match c {
            DrawCommand::Image(i) => Some(i.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(images.len(), 2, "the far sprite is culled, hidden and other-layer ones are left out");
    assert_eq!(images[0].source, ImageSource::Frame(frame(&reg, id, 0)));
    assert_eq!(images[1].source, ImageSource::Frame(frame(&reg, id, 1)), "higher z order drawn later");
    assert_eq!(images[0].center, Vector2::new(10.0 + 32.0, 32.0));
    assert_eq!((images[0].width, images[0].height), (64.0, 64.0));
    assert_eq!(images[1].rotation, 45.0);
    assert_eq!(images[1].alpha, 0.5);
    assert_eq!(images[1].tint, Color::RED);
    assert_eq!(m.sprites_on_layer(layer(1)), vec![back, far, hidden, front]);
}

#[test]
fn wrapping_layers_draw_the_image_scene_rendering_asks_for() {
    let (reg, id) = sheet();
    let mut m = SpriteManager::new();
    let mut grid = LayerGrid::orthogonal(SizeF::new(32.0, 32.0), Vector2::ZERO, 10, 10);
    grid.wrap_columns = true;
    m.set_layer_grid(layer(1), grid);
    let s = m.create_sprite(layer(1), frame(&reg, id, 0), None, None).unwrap();
    m.get_mut(s).unwrap().set_position(Vector2::new(9.5, 0.0)).unwrap();
    // Scene rendering calls the contributor once per image of the layer; the view straddles the
    // seam at world x = 0: the canonical image (offset 0) shows nothing of the sprite at x 304..336,
    // the image one period to the left (offset -320) shows it at x -16..16.
    let view = RectangleF::new(-20.0, 0.0, 40.0, 40.0);
    let mut out = DrawList::new();
    m.draw_layer(&ctx(layer(1), Transform2D::IDENTITY, view), &reg, &mut out);
    assert_eq!(out.count(), 0);
    let offset = Vector2::new(-320.0, 0.0);
    m.draw_layer(&ctx(layer(1), Transform2D::translation(offset), view.offset(-offset)), &reg, &mut out);
    assert_eq!(out.count(), 1);
    let DrawCommand::Image(img) = &out.commands()[0] else { panic!() };
    assert_eq!(img.center.x, 0.0, "the sprite straddles x = 320, so its image straddles x = 0");
    assert!(!m.layer_grid(layer(1)).wrap_periods().is_none());
}

#[test]
fn picking_finds_the_topmost_first() {
    let (reg, id) = sheet();
    let mut m = manager_with_grid();
    let low = m.create_sprite(layer(1), frame(&reg, id, 0), None, None).unwrap();
    let high = m.create_sprite(layer(1), frame(&reg, id, 0), None, None).unwrap();
    let elsewhere = m.create_sprite(layer(2), frame(&reg, id, 0), None, None).unwrap();
    let p = Vector2::new(10.0, 10.0);
    assert_eq!(m.sprites_at_world_point(Some(layer(1)), p), vec![high, low]);
    m.get_mut(low).unwrap().z_order = 9;
    assert_eq!(m.sprites_at_world_point(Some(layer(1)), p), vec![low, high]);
    assert_eq!(m.sprites_at_world_point(None, p).len(), 3);
    assert_eq!(m.sprites_in_world_rect(Some(layer(2)), RectangleF::new(0.0, 0.0, 5.0, 5.0)), vec![elsewhere]);
    assert!(m.sprites_in_world_rect(None, RectangleF::new(100.0, 100.0, 5.0, 5.0)).is_empty());
    let t = Transform2D::translation(Vector2::new(100.0, 0.0));
    assert_eq!(m.sprites_at_screen_px(layer(1), t, Vector2::new(110.0, 10.0)), vec![low, high]);
    assert!(m.sprites_at_screen_px(layer(1), Transform2D::scale(Vector2::ZERO), Vector2::ZERO).is_empty());
}

#[test]
fn clones_copy_settings_but_not_the_name() {
    let (reg, id) = sheet();
    let mut m = manager_with_grid();
    let s = m.create_sprite(layer(1), frame(&reg, id, 0), Some("hero"), None).unwrap();
    let sprite = m.get_mut(s).unwrap();
    sprite.set_position(Vector2::new(3.0, 3.0)).unwrap();
    sprite.set_collision_adjust(CollisionAdjust::new(1, 2, 3, 4));
    sprite.set_rotation(30.0).unwrap();
    sprite.movement.set_velocity(Vector2::ONE);
    let c = m.clone_sprite(s).unwrap();
    let (a, b) = (m.get(s).unwrap(), m.get(c).unwrap());
    assert_eq!(b.name(), None);
    assert!(b.sequence() > a.sequence());
    assert_eq!((b.position(), b.collision_adjust(), b.rotation(), b.movement.velocity()), (a.position(), a.collision_adjust(), a.rotation(), a.movement.velocity()));
    let d = m.clone_sprite_to_layer(s, layer(7)).unwrap();
    assert_eq!(m.get(d).unwrap().layer(), layer(7));
    assert!(m.clone_sprite(Handle::from_parts(99, 0)).is_none());
    assert!(m.remove(c).is_some());
    assert!(m.get(c).is_none());
    m.clear();
    assert!(m.is_empty());
}

/// A manager whose layer 1 has a static "World" floor at world y 64..96 across x 0..320.
fn with_floor() -> (SpriteManager, CollisionManager, TilesheetRegistry, TilesheetId) {
    let (reg, id) = sheet();
    let m = manager_with_grid();
    let mut col = CollisionManager::new();
    let (g, w) = col.resolve_profile("World").unwrap();
    col.layer_mut(layer(1)).register(Collider::new(
        ColliderOwner::Custom(1),
        Aabb::new(0.0, 64.0, 320.0, 96.0),
        g,
        w,
        CollisionResponseType::Solid,
        true,
    ));
    (m, col, reg, id)
}

#[test]
fn a_falling_sprite_lands_on_a_solid_and_stops_falling() {
    let (mut m, mut col, reg, id) = with_floor();
    let s = m.create_sprite(layer(1), frame(&reg, id, 1), None, None).unwrap();
    let sprite = m.get_mut(s).unwrap();
    sprite.set_collisions_enabled(true);
    sprite.set_position(Vector2::new(1.0, 0.0)).unwrap();
    sprite.movement.set_velocity(Vector2::new(0.0, 0.25));
    m.refresh_frame_metadata(&reg);
    // Put it 6.4 px into the floor (its box bottom at 70.4).
    m.get_mut(s).unwrap().set_position(Vector2::new(1.0, 1.2)).unwrap();
    m.resolve_collisions(&reg, &mut col);
    let sprite = m.get(s).unwrap();
    assert!((sprite.position().y - 1.0).abs() < 1e-5, "pushed up to stand on the floor: {:?}", sprite.position());
    assert_eq!(sprite.movement.velocity().y, 0.0, "vertical velocity cancelled");
    let contacts = col.take_contacts();
    assert_eq!(contacts.len(), 1);
    assert_eq!(contacts[0].first, ColliderOwner::Sprite(s));
    assert_eq!(contacts[0].second, ColliderOwner::Custom(1));
    assert_eq!(contacts[0].kind, ContactKind::Solid);
    assert_eq!(m.collider_of(s).map(|(l, _)| l), Some(layer(1)));
    // Collisions off: the collider goes.
    m.get_mut(s).unwrap().set_collisions_enabled(false);
    m.resolve_collisions(&reg, &mut col);
    assert!(m.collider_of(s).is_none());
    assert_eq!(col.layer(layer(1)).unwrap().len(), 1);
}

#[test]
fn triggers_report_and_unknown_profiles_do_not_collide() {
    let (mut m, mut col, reg, id) = with_floor();
    let t = m.create_sprite(layer(1), frame(&reg, id, 1), None, Some("Sensor")).unwrap();
    let a = m.create_sprite(layer(1), frame(&reg, id, 1), None, None).unwrap();
    let ghost = m.create_sprite(layer(1), frame(&reg, id, 1), None, Some("NoSuchProfile")).unwrap();
    m.get_mut(t).unwrap().set_collision_type(TileCollisionType::Trigger);
    m.get_mut(a).unwrap().set_collisions_enabled(true);
    m.get_mut(ghost).unwrap().set_collisions_enabled(true);
    m.get_mut(ghost).unwrap().set_position(Vector2::new(5.0, 1.5)).unwrap();
    m.resolve_collisions(&reg, &mut col);
    let contacts = col.take_contacts();
    assert_eq!(contacts.len(), 1, "{contacts:?}");
    assert_eq!(contacts[0].kind, ContactKind::Trigger);
    assert_eq!(m.get(ghost).unwrap().position(), Vector2::new(5.0, 1.5), "an undefined profile never collides");
    assert!(m.collider_of(ghost).is_none());
    // Switched off, nothing is resolved.
    col.enabled = false;
    m.get_mut(a).unwrap().set_position(Vector2::new(1.0, 1.5)).unwrap();
    m.resolve_collisions(&reg, &mut col);
    assert_eq!(m.get(a).unwrap().position(), Vector2::new(1.0, 1.5));
    let ids = col.query_aabb(layer(1), &Aabb::new(0.0, 0.0, 320.0, 320.0), CollisionMasks::ALL, CollisionMasks::ALL, None);
    assert_eq!(ids.len(), 3, "floor, trigger and actor are still registered");
}

#[test]
fn removing_a_sprite_removes_its_collider_at_the_next_collision_step() {
    let (mut m, mut col, reg, id) = with_floor();
    let s = m.create_sprite(layer(1), frame(&reg, id, 1), None, None).unwrap();
    let t = m.create_sprite(layer(1), frame(&reg, id, 1), None, None).unwrap();
    m.get_mut(s).unwrap().set_collisions_enabled(true);
    m.get_mut(t).unwrap().set_collisions_enabled(true);
    m.resolve_collisions(&reg, &mut col);
    assert_eq!(col.layer(layer(1)).unwrap().len(), 3);
    m.remove(s);
    m.clear();
    assert!(m.collider_of(t).is_none());
    m.resolve_collisions(&reg, &mut col);
    assert_eq!(col.layer(layer(1)).unwrap().len(), 1, "only the floor is left");
}

#[test]
fn the_engine_steps_run_through_managers() {
    let mut managers = Managers::default();
    let (reg, id) = sheet();
    managers.tilesheets = reg;
    let f = managers.tilesheets.get(id).unwrap().frame(1, 0);
    managers.sprites.set_layer_grid(layer(1), LayerGrid::orthogonal(SizeF::new(32.0, 32.0), Vector2::ZERO, 10, 10));
    let (g, w) = managers.collisions.resolve_profile("World").unwrap();
    managers.collisions.layer_mut(layer(1)).register(Collider::new(ColliderOwner::Custom(1), Aabb::new(0.0, 64.0, 320.0, 96.0), g, w, CollisionResponseType::Solid, true));
    let s = managers.sprites.create_sprite(layer(1), f, Some("faller"), None).unwrap();
    let sprite = managers.sprites.get_mut(s).unwrap();
    sprite.set_collisions_enabled(true);
    sprite.movement.set_acceleration(Vector2::new(0.0, 10.0));
    let mut time = 0.0;
    for frame_number in 1..=120 {
        time += 1.0 / 60.0;
        managers.step(&CycleContext { delta_seconds: 1.0 / 60.0, time, frame_number, step: None });
    }
    let sprite = managers.sprites.get(s).unwrap();
    assert!((sprite.position().y - 1.0).abs() < 1e-4, "it fell and stands on the floor: {:?}", sprite.position());
    assert!(managers.collisions.take_contacts().iter().all(|c| c.first == ColliderOwner::Sprite(s)));
}

#[test]
fn sprite_manager_round_trips_through_the_public_api() {
    let (reg, id) = sheet();
    let mut m = manager_with_grid();
    m.size_new_sprites_to_scene_layer = false;
    m.default_collision_profile = "Projectile".into();
    let s = m.create_sprite(layer(1), frame(&reg, id, 0), Some("hero"), None).unwrap();
    let gone = m.create_sprite(layer(1), frame(&reg, id, 0), None, None).unwrap();
    m.remove(gone);
    {
        let sp = m.get_mut(s).unwrap();
        sp.set_position(Vector2::new(1.5, 2.5)).unwrap();
        sp.set_render_size(SizeF::new(20.0, 30.0)).unwrap();
        sp.set_rotation(12.0).unwrap();
        sp.horiz_align = HorizontalAlignment::Left;
        sp.nudge_y = 3.0;
        sp.z_order = 4;
        sp.alpha = 0.75;
        sp.set_collision_adjust(CollisionAdjust::new(1, 1, 2, 2));
        sp.set_collision_type(TileCollisionType::Trigger);
        sp.collision_type_by_frame = true;
        sp.movement.move_by(Vector2::ONE, 2.0, EasingKind::SmoothStep).unwrap();
        sp.pulse_by(1.5, 1.0, 1.0, true).unwrap();
        sp.start_jiggle(JiggleOptions { looping: true, ..JiggleOptions::default() });
        sp.animator = Some(Animator::with_cycle(Cycle::new(FrameSequence::from_frames([frame(&reg, id, 0)], CycleType::Repeating), 1.0, "a")));
    }
    m.step_movement(0.5);
    m.take_events();

    // Read everything, build a fresh manager, set everything.
    let mut copy = SpriteManager::new();
    copy.size_new_sprites_to_scene_layer = m.size_new_sprites_to_scene_layer;
    copy.default_collision_profile = m.default_collision_profile.clone();
    for (l, g) in m.layer_grids() {
        copy.set_layer_grid(l, g);
    }
    for (sid, sp) in m.iter() {
        let src = sp;
        // A sprite is rebuilt from its parts through the public API.
        let tmp = copy.create_sprite(src.layer(), src.frame(), None, Some(src.collision_profile())).unwrap();
        let mut rebuilt = copy.remove(tmp).unwrap();
        rebuilt.set_position(src.position()).unwrap();
        rebuilt.set_render_size(src.render_size()).unwrap();
        rebuilt.set_rotation(src.rotation()).unwrap();
        rebuilt.visible = src.visible;
        rebuilt.horiz_align = src.horiz_align;
        rebuilt.vert_align = src.vert_align;
        rebuilt.nudge_x = src.nudge_x;
        rebuilt.nudge_y = src.nudge_y;
        rebuilt.z_order = src.z_order;
        rebuilt.alpha = src.alpha;
        rebuilt.tint = src.tint;
        rebuilt.restore_collision(src.collision_adjust(), src.collision_type(), src.is_collision_adjust_seeded(), src.is_collision_type_seeded());
        rebuilt.adjust_collision_area_by_frame = src.adjust_collision_area_by_frame;
        rebuilt.collision_type_by_frame = src.collision_type_by_frame;
        rebuilt.movement = src.movement.clone();
        rebuilt.animator = src.animator.clone();
        rebuilt.set_resize_state(src.resize_state());
        rebuilt.set_jiggle_state(src.jiggle_state());
        copy.insert_at(sid, rebuilt).unwrap();
        copy.set_sprite_name(sid, src.name()).unwrap();
    }
    let (a, b) = (m.get(s).unwrap(), copy.get(s).unwrap());
    assert_eq!(b.name(), Some("hero"));
    assert_eq!(copy.draw_location_world(s), m.draw_location_world(s));
    assert_eq!(copy.collision_area_world(s), m.collision_area_world(s));
    assert_eq!(copy.visual_bounds_world(s), m.visual_bounds_world(s));
    assert_eq!((b.collision_type(), b.collision_adjust(), b.collision_profile()), (a.collision_type(), a.collision_adjust(), a.collision_profile()));
    assert_eq!(b.movement, a.movement);
    assert_eq!(b.animator, a.animator);
    assert_eq!(b.resize_state(), a.resize_state());
    // Both carry on identically.
    m.step_movement(0.25);
    copy.step_movement(0.25);
    let (a, b) = (m.get(s).unwrap(), copy.get(s).unwrap());
    assert_eq!((a.position(), a.render_size(), a.jiggle_offset()), (b.position(), b.render_size(), b.jiggle_offset()));
    assert!(copy.get(gone).is_none());
    assert!(copy.insert_at(gone, copy.get(s).unwrap().clone()).is_err(), "the name belongs to another sprite");
}

#[test]
fn layer_grids_sync_from_a_geometry() {
    let mut m = SpriteManager::new();
    let (reg, id) = sheet();
    m.create_sprite(layer(3), frame(&reg, id, 0), None, None).unwrap();
    let mut geometry: HashMap<LayerId, LayerGrid> = HashMap::new();
    geometry.insert(layer(3), LayerGrid::orthogonal(SizeF::new(8.0, 8.0), Vector2::new(5.0, 5.0), 4, 4));
    assert!(!m.has_layer_grid(layer(3)));
    m.sync_layer_grids(&geometry);
    assert_eq!(m.layer_grid(layer(3)).tile_size, SizeF::new(8.0, 8.0));
    assert_eq!(m.layer_grid(layer(4)), LayerGrid::default());
    assert!(m.remove_layer_grid(layer(3)).is_some());
    let _ = RegionOptions::default();
}

// ---- with the scene (the scene's own types) --------------------------------------------------------

use crate::scene::{CoordinateSystemType, SceneLayerTile};
use crate::view::FollowTargetSource;

/// Managers with an active scene: a 10 x 4 orthogonal layer of 32 px tiles whose bottom row
/// (row 3) is Blocking, and the test sheet.
fn managers_with_scene() -> (Managers, LayerId, TilesheetId) {
    let mut m = Managers::default();
    let (reg, sheet_id) = sheet();
    m.tilesheets = reg;
    let scene = m.scenes.create_scene();
    let layer = m.scenes.scene_mut(scene).unwrap().add_layer(10, 4, 32.0, 32.0, 0, 1.0, CoordinateSystemType::Orthogonal);
    let floor = m.tilesheets.get(sheet_id).unwrap().frame(1, 0);
    let l = m.scenes.layer_mut(layer).unwrap();
    for c in 0..10 {
        let t = l.tile_mut(c, 3).unwrap();
        *t = SceneLayerTile { collision_type: TileCollisionType::Blocking, ..SceneLayerTile::with_frame(floor) };
    }
    (m, layer, sheet_id)
}

fn run(m: &mut Managers, steps: u64) {
    for n in 1..=steps {
        m.step(&CycleContext { delta_seconds: 1.0 / 60.0, time: n as f64 / 60.0, frame_number: n, step: None });
    }
}

#[test]
fn sprites_land_on_scene_tiles() {
    let (mut m, layer, sheet_id) = managers_with_scene();
    let f = m.tilesheets.get(sheet_id).unwrap().frame(1, 0);
    let s = m.sprites.create_sprite(layer, f, None, None).unwrap();
    let sprite = m.sprites.get_mut(s).unwrap();
    sprite.set_collisions_enabled(true);
    sprite.set_position(Vector2::new(4.0, 0.0)).unwrap();
    sprite.movement.set_acceleration(Vector2::new(0.0, 10.0));
    run(&mut m, 180);
    let p = m.sprites.get(s).unwrap().position();
    assert!((p.y - 2.0).abs() < 1e-3, "stands on row 3: {p:?}");
    assert_eq!(m.sprites.layer_grid(layer).columns, 10, "the grid came from the scene");
    let contacts = m.collisions.take_contacts();
    assert!(contacts.iter().any(|c| matches!(c.second, ColliderOwner::Tile(t) if t.row == 3)));
    let floor_tile = crate::ids::TileRef { layer, column: 4, row: 3 };
    let cid = m.collisions.tile_collider(floor_tile).unwrap();
    let c = m.collisions.layer(layer).unwrap().get(cid).unwrap();
    assert_eq!(c.bounds_world_px, Aabb::new(128.0, 96.0, 160.0, 128.0));
    assert!(c.is_static);
    // A tile switched off loses its collider at the next step; another active scene drops them all.
    m.scenes.layer_mut(layer).unwrap().tile_mut(4, 3).unwrap().collisions_enabled = false;
    run(&mut m, 1);
    assert!(m.collisions.tile_collider(floor_tile).is_none());
    let other = m.scenes.create_scene();
    m.scenes.set_active_scene(Some(other)).unwrap();
    run(&mut m, 1);
    assert!(m.collisions.tile_collider(crate::ids::TileRef { layer, column: 0, row: 3 }).is_none());
}

#[test]
fn tile_collision_values_can_come_from_the_frame() {
    let (mut m, layer, sheet_id) = managers_with_scene();
    // Frame 0 of the sheet is Blocking with a 4 px top inset; the tile's own type is None.
    let f0 = m.tilesheets.get(sheet_id).unwrap().frame(0, 0);
    let t = m.scenes.layer_mut(layer).unwrap().tile_mut(0, 0).unwrap();
    *t = SceneLayerTile { collision_type_by_frame: true, collision_adjust_by_frame: true, ..SceneLayerTile::with_frame(f0) };
    let t2 = m.scenes.layer_mut(layer).unwrap().tile_mut(1, 0).unwrap();
    *t2 = SceneLayerTile { collision_type: TileCollisionType::Trigger, collision_profile_name: Some("NoSuchProfile".into()), ..SceneLayerTile::new() };
    m.collisions.sync_scene_tiles(&m.scenes, &m.tilesheets);
    let cid = m.collisions.tile_collider(crate::ids::TileRef { layer, column: 0, row: 0 }).unwrap();
    let c = *m.collisions.layer(layer).unwrap().get(cid).unwrap();
    assert_eq!(c.bounds_world_px, Aabb::new(0.0, 4.0, 32.0, 32.0));
    assert_eq!(c.response_type, CollisionResponseType::Solid);
    assert_eq!(m.collisions.resolve_profile("World"), Some((c.collision_group, c.collides_with)), "the layer's default profile");
    assert!(m.collisions.tile_collider(crate::ids::TileRef { layer, column: 1, row: 0 }).is_none(), "an undefined profile does not collide");
    assert!(m.collisions.tile_collider(crate::ids::TileRef { layer, column: 2, row: 0 }).is_none(), "type None does not collide");
}

#[test]
fn tile_animators_write_their_frame_into_the_tile() {
    let (mut m, layer, sheet_id) = managers_with_scene();
    let sheet = m.tilesheets.get(sheet_id).unwrap();
    let (f0, f1) = (sheet.frame(0, 0), sheet.frame(1, 0));
    let tile = crate::ids::TileRef { layer, column: 2, row: 1 };
    let mut a = Animator::with_cycle(Cycle::new(FrameSequence::from_frames([f0, f1], CycleType::Repeating), 0.5, "water"));
    a.start_animation();
    let id = m.animations.create_animator(a, Some(tile));
    m.scenes.layer_mut(layer).unwrap().tile_mut(2, 1).unwrap().animator = Some(id);
    // 31 steps: thirty sixtieths of a second add up to a hair under 0.5 s.
    run(&mut m, 31);
    assert_eq!(m.scenes.layer(layer).unwrap().tile(2, 1).unwrap().frame, Some(f1));
    run(&mut m, 30);
    assert_eq!(m.scenes.layer(layer).unwrap().tile(2, 1).unwrap().frame, Some(f0));
    // An animator naming a tile that does not exist keeps its change waiting.
    let mut b = Animator::with_cycle(Cycle::new(FrameSequence::from_frames([f0, f1], CycleType::Repeating), 0.5, "lost"));
    b.start_animation();
    m.animations.create_animator(b, Some(crate::ids::TileRef { layer, column: 99, row: 99 }));
    run(&mut m, 31);
    assert_eq!(m.animations.take_tile_frame_changes().len(), 1);
}

#[test]
fn scene_layer_grids_are_exact_for_every_coordinate_system() {
    let mut m = Managers::default();
    let scene = m.scenes.create_scene();
    for kind in [
        CoordinateSystemType::Orthogonal,
        CoordinateSystemType::IsometricRhombic,
        CoordinateSystemType::IsometricAxial,
        CoordinateSystemType::ObliqueRight,
        CoordinateSystemType::ObliqueLeft,
        CoordinateSystemType::HexAxialFlatTop,
        CoordinateSystemType::HexAxialPointedTop,
    ] {
        let id = m.scenes.scene_mut(scene).unwrap().add_layer(8, 8, 64.0, 32.0, 0, 1.0, kind);
        let layer = m.scenes.layer(id).unwrap();
        let grid = LayerGrid::from_scene_layer(layer);
        for g in [Vector2::new(0.0, 0.0), Vector2::new(2.0, 4.0), Vector2::new(6.0, 2.0), Vector2::new(1.5, 2.5), Vector2::new(3.0, 5.0)] {
            let exact = layer.grid_to_world_px(g);
            let ours = grid.grid_to_world_px(g);
            assert!((exact - ours).length() < 1e-3, "{kind:?} {g:?}: {exact:?} vs {ours:?}");
            let back = grid.world_px_to_grid(ours).unwrap();
            assert!((back - layer.world_px_to_grid(exact)).length() < 1e-3, "{kind:?} {g:?}");
        }
    }
}

#[test]
fn cameras_and_health_bars_can_find_sprites() {
    let (mut m, layer, sheet_id) = managers_with_scene();
    let f = m.tilesheets.get(sheet_id).unwrap().frame(0, 0);
    let s = m.sprites.create_sprite(layer, f, None, None).unwrap();
    m.sprites.get_mut(s).unwrap().set_position(Vector2::new(2.0, 1.0)).unwrap();
    m.sprites.get_mut(s).unwrap().jiggle_once(5.0, 5.0, 3.0, 1.0);
    m.sprites.step_movement(0.1);
    let p = m.sprites.follow_target_position(s, &m.scenes).unwrap();
    assert_eq!(p, crate::view::FollowTargetPosition { layer: Some(layer), world_px: Vector2::new(80.0, 48.0) });
    let gone = m.sprites.clone_sprite(s).unwrap();
    m.sprites.remove(gone);
    assert!(m.sprites.follow_target_position(gone, &m.scenes).is_none());
    let resolver: crate::components::SpriteBoundsResolver = SpriteManager::visual_bounds_world;
    assert!(resolver(&m.sprites, s).is_some());
    assert!(resolver(&m.sprites, gone).is_none());
}

#[test]
fn a_fast_sprite_stops_at_a_wall_it_would_have_jumped_over() {
    let mut managers = Managers::default();
    let (reg, id) = sheet();
    managers.tilesheets = reg;
    let f = managers.tilesheets.get(id).unwrap().frame(1, 0);
    managers.sprites.set_layer_grid(layer(1), LayerGrid::orthogonal(SizeF::new(32.0, 32.0), Vector2::ZERO, 20, 10));
    let (g, w) = managers.collisions.resolve_profile("World").unwrap();
    managers.collisions.layer_mut(layer(1)).register(Collider::new(ColliderOwner::Custom(1), Aabb::new(160.0, -100.0, 192.0, 100.0), g, w, CollisionResponseType::Solid, true));
    let s = managers.sprites.create_sprite(layer(1), f, Some("dash"), None).unwrap();
    let sprite = managers.sprites.get_mut(s).unwrap();
    sprite.set_collisions_enabled(true);
    sprite.set_position(Vector2::new(1.0, 0.0)).unwrap();
    let ctx = |n: u64| CycleContext { delta_seconds: 1.0 / 60.0, time: n as f64 / 60.0, frame_number: n, step: None };
    managers.step(&ctx(1));
    // 360 cells a second: 6 cells (192 px) in one step - it would land past the wall.
    managers.sprites.get_mut(s).unwrap().movement.set_velocity(Vector2::new(360.0, 0.0));
    managers.step(&ctx(2));
    let sprite = managers.sprites.get(s).unwrap();
    // Its collision box is inset 8 px each side (frame 1): the box's right edge meets x 160.
    assert!((sprite.position().x - 4.25).abs() < 1e-3, "stopped against the wall's face: {:?}", sprite.position());
    assert_eq!(sprite.movement.velocity().x, 0.0, "its velocity on that axis is cancelled");
    // Placed beyond the wall on purpose: forget_motion makes it a teleport.
    managers.sprites.get_mut(s).unwrap().set_position(Vector2::new(8.0, 0.0)).unwrap();
    assert!(managers.collisions.forget_motion(ColliderOwner::Sprite(s)));
    managers.step(&ctx(3));
    assert!((managers.sprites.get(s).unwrap().position().x - 8.0).abs() < 1e-3);
}

#[test]
fn a_sprite_moves_to_another_layer_in_place_and_its_draw_order_is_settable() {
    let (reg, id) = sheet();
    let mut m = manager_with_grid();
    m.set_layer_grid(layer(2), LayerGrid::orthogonal(SizeF::new(16.0, 16.0), Vector2::ZERO, 10, 10));
    let a = m.create_sprite(layer(1), frame(&reg, id, 0), Some("a"), None).unwrap();
    let b = m.create_sprite(layer(1), frame(&reg, id, 0), Some("b"), None).unwrap();
    assert!(m.move_to_layer(a, layer(2)));
    assert_eq!(m.get(a).unwrap().layer(), layer(2));
    assert_eq!(m.sprites_on_layer(layer(1)), vec![b]);
    assert!(!m.move_to_layer(Handle::from_parts(99, 0), layer(1)));
    // Draw order among equal z orders: b before a once a's number is set below b's.
    assert!(m.move_to_layer(a, layer(1)));
    assert_eq!(m.sprites_on_layer(layer(1)), vec![a, b]);
    assert!(m.set_sequence(a, 100));
    assert_eq!(m.sprites_on_layer(layer(1)), vec![b, a]);
    assert!(m.last_sequence() >= 100);
    let c = m.create_sprite(layer(1), frame(&reg, id, 0), None, None).unwrap();
    assert!(m.get(c).unwrap().sequence() > 100, "later sprites still come later");
    let sp = m.get_mut(c).unwrap();
    sp.set_size_waits(true, false);
    assert!(sp.is_size_from_frame() && !sp.is_size_from_layer());
}

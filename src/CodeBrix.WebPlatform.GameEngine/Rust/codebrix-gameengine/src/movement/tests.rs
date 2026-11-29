use super::*;
use crate::handle::Handle;

fn close(a: Vector2, b: Vector2) -> bool {
    (a - b).length() < 1e-4
}

#[test]
fn tween_arrives_exactly_after_its_duration() {
    let mut m = MovementController::new();
    let id = m.move_to(Vector2::new(10.0, 0.0), 1.0, EasingKind::Linear).unwrap();
    assert_eq!(m.take_events(), vec![MovementEvent::ScriptStarted(id)]);
    let mut p = Vector2::ZERO;
    for _ in 0..3 {
        p = m.step(p, 0.25, None, None);
    }
    assert!(close(p, Vector2::new(7.5, 0.0)));
    assert!(m.is_scripted());
    p = m.step(p, 0.25, None, None);
    assert_eq!(p, Vector2::new(10.0, 0.0));
    assert!(!m.is_scripted());
    assert_eq!(m.take_events(), vec![MovementEvent::ScriptCompleted(id)]);
    assert_eq!(m.step(p, 0.25, None, None), p, "nothing moves afterwards");
}

#[test]
fn tween_uses_its_easing() {
    let mut m = MovementController::new();
    m.move_to(Vector2::new(100.0, 0.0), 1.0, EasingKind::EaseInQuad).unwrap();
    let p = m.step(Vector2::ZERO, 0.5, None, None);
    assert!(close(p, Vector2::new(25.0, 0.0)), "{p:?}");
}

#[test]
fn move_by_starts_from_the_first_step_position() {
    let mut m = MovementController::new();
    m.move_by(Vector2::new(2.0, 3.0), 0.5, EasingKind::SmootherStep).unwrap();
    let mut p = Vector2::new(5.0, 5.0);
    p = m.step(p, 0.5, None, None);
    assert_eq!(p, Vector2::new(7.0, 8.0));
    let s = MovementController::new().script();
    assert!(s.is_none());
}

#[test]
fn zero_or_bad_durations_arrive_at_the_next_step() {
    for d in [0.0, -1.0, f64::NAN] {
        let mut m = MovementController::new();
        m.move_to(Vector2::new(3.0, 4.0), d, EasingKind::Linear).unwrap();
        assert_eq!(m.step(Vector2::ZERO, 0.01, None, None), Vector2::new(3.0, 4.0));
        assert!(!m.is_scripted());
    }
    let mut m = MovementController::new();
    assert!(m.move_to(Vector2::new(f32::NAN, 0.0), 1.0, EasingKind::Linear).is_err());
    assert!(m.move_by(Vector2::new(0.0, f32::INFINITY), 1.0, EasingKind::Linear).is_err());
    assert!(m.move_toward(Vector2::new(f32::NAN, 0.0), 1.0).is_err());
    assert!(m.move_by_speed(Vector2::new(f32::NAN, 0.0), 1.0).is_err());
    assert!(m.take_events().is_empty(), "a refused move starts nothing");
}

#[test]
fn toward_moves_at_constant_speed_and_snaps() {
    let mut m = MovementController::new();
    let id = m.move_toward(Vector2::new(10.0, 0.0), 4.0).unwrap();
    let mut p = Vector2::ZERO;
    p = m.step(p, 1.0, None, None);
    assert!(close(p, Vector2::new(4.0, 0.0)));
    p = m.step(p, 1.0, None, None);
    p = m.step(p, 1.0, None, None);
    assert_eq!(p, Vector2::new(10.0, 0.0), "never overshoots the target");
    assert!(m.take_events().contains(&MovementEvent::ScriptCompleted(id)));
    let mut z = MovementController::new();
    z.move_by_speed(Vector2::new(1.0, 1.0), 0.0).unwrap();
    assert_eq!(z.step(Vector2::ZERO, 0.1, None, None), Vector2::new(1.0, 1.0), "no speed arrives at once");
}

#[test]
fn scripts_and_physics_cancel_each_other() {
    let mut m = MovementController::new();
    m.set_velocity(Vector2::new(1.0, 0.0));
    m.set_acceleration(Vector2::new(0.0, 1.0));
    let id = m.move_to(Vector2::new(5.0, 5.0), 1.0, EasingKind::Linear).unwrap();
    assert_eq!(m.velocity(), Vector2::ZERO, "starting a script zeroes velocity");
    assert_eq!(m.acceleration(), Vector2::ZERO);
    m.set_velocity(Vector2::new(2.0, 0.0));
    assert!(!m.is_scripted(), "setting velocity cancels the script");
    assert!(m.take_events().contains(&MovementEvent::ScriptCancelled(id)));
    let a = m.move_to(Vector2::ONE, 1.0, EasingKind::Linear).unwrap();
    let b = m.move_to(Vector2::ONE, 1.0, EasingKind::Linear).unwrap();
    assert_ne!(a, b);
    assert!(m.take_events().contains(&MovementEvent::ScriptCancelled(a)), "a new move replaces the old");
    m.set_acceleration(Vector2::new(1.0, 1.0));
    assert!(!m.cancel_script());
}

#[test]
fn integration_with_damping_and_speed_limit() {
    let mut m = MovementController::new();
    m.set_velocity(Vector2::new(10.0, 0.0));
    let p = m.step(Vector2::ZERO, 0.5, None, None);
    assert_eq!(p, Vector2::new(5.0, 0.0));
    assert!(m.is_integrated_active());
    m.set_acceleration(Vector2::new(0.0, 100.0));
    m.set_max_speed(20.0);
    m.step(p, 1.0, None, None);
    assert!((m.velocity().length() - 20.0).abs() < 1e-3, "capped");
    let mut d = MovementController::new();
    d.set_velocity(Vector2::new(10.0, 0.0));
    d.set_linear_damping(std::f32::consts::LN_2);
    d.step(Vector2::ZERO, 1.0, None, None);
    assert!((d.velocity().x - 5.0).abs() < 1e-3, "halved over one second");
    d.set_linear_damping(-3.0);
    d.set_max_speed(f32::NAN);
    assert_eq!((d.linear_damping(), d.max_speed()), (0.0, 0.0));
    d.set_velocity(Vector2::new(f32::NAN, 0.0));
    assert_eq!(d.velocity(), Vector2::ZERO);
    d.set_velocity(Vector2::new(3.0, 4.0));
    d.cancel_velocity_component(true, false);
    assert_eq!(d.velocity(), Vector2::new(0.0, 4.0));
    let s = d.movement_state();
    assert!(s.has_motion);
    assert_eq!(s.movement_space, MovementSpace::Grid);
}

#[test]
fn follow_wins_over_everything() {
    let mut m = MovementController::new();
    m.set_velocity(Vector2::new(100.0, 0.0));
    m.follow_point_hard(Vector2::new(3.0, 3.0), Vector2::new(1.0, 0.0));
    assert_eq!(m.step(Vector2::ZERO, 0.1, None, None), Vector2::new(4.0, 3.0));
    m.set_follow_point(Vector2::new(10.0, 0.0));
    m.follow_point_soft(Vector2::new(10.0, 0.0), 2.0, Vector2::ZERO);
    let p = m.step(Vector2::ZERO, 1.0, None, None);
    assert!(close(p, Vector2::new(2.0, 0.0)));
    m.set_follow_point(Vector2::new(2.5, 0.0));
    assert_eq!(m.step(p, 1.0, None, None), Vector2::new(2.5, 0.0), "arrives without going past");
    let s: SpriteId = Handle::from_parts(4, 0);
    m.follow_sprite_hard(s, Vector2::new(0.0, -1.0));
    assert_eq!(m.step(Vector2::ZERO, 0.1, Some(Vector2::new(5.0, 5.0)), None), Vector2::new(5.0, 4.0));
    assert_eq!(m.step(Vector2::new(1.0, 1.0), 0.1, None, None), Vector2::new(1.0, 1.0), "a lost sprite leaves the mover");
    m.follow_sprite_soft(s, 0.0, Vector2::ZERO);
    assert_eq!(m.step(Vector2::ZERO, 0.1, Some(Vector2::new(9.0, 9.0)), None), Vector2::new(9.0, 9.0), "no speed = hard");
    assert!(m.is_following());
    m.stop_all_movement();
    assert!(!m.is_following());
    assert_eq!(m.velocity(), Vector2::ZERO);
}

#[test]
fn wrapping_keeps_the_mover_in_range() {
    let mut m = MovementController::new();
    m.wrap_x = true;
    m.set_velocity(Vector2::new(3.0, 3.0));
    let range = WrapRange { min: Vector2::ZERO, max: Vector2::new(10.0, 10.0) };
    let p = m.step(Vector2::new(9.0, 9.0), 1.0, None, Some(range));
    assert_eq!(p, Vector2::new(2.0, 12.0), "only the wrapping axis wraps");
    m.wrap_y = true;
    m.set_velocity(Vector2::new(-3.0, 0.0));
    assert_eq!(m.step(Vector2::new(1.0, 12.0), 1.0, None, Some(range)), Vector2::new(8.0, 2.0));
    let empty = WrapRange { min: Vector2::ZERO, max: Vector2::ZERO };
    assert_eq!(m.step(Vector2::new(1.0, 1.0), 1.0, None, Some(empty)), Vector2::new(-2.0, 1.0), "an empty range does not wrap");
    assert_eq!(wrap_value(10.0, 0.0, 10.0), 0.0);
    assert_eq!(wrap_value(-0.5, 0.0, 10.0), 9.5);
    assert!(wrap_value(f32::NAN, 0.0, 10.0).is_nan());
}

#[test]
fn bad_steps_move_nothing() {
    let mut m = MovementController::new();
    m.set_velocity(Vector2::new(1.0, 0.0));
    for d in [0.0, -0.1, f64::NAN, f64::INFINITY] {
        assert_eq!(m.step(Vector2::ONE, d, None, None), Vector2::ONE);
    }
    assert_eq!(m.step(Vector2::new(f32::NAN, 0.0), 0.1, None, None).y, 0.0);
}

#[test]
fn controller_round_trips_through_the_public_api() {
    let mut m = MovementController::with_space(MovementSpace::Pixel);
    m.wrap_x = true;
    m.set_max_speed(9.0);
    m.set_linear_damping(0.5);
    m.move_to(Vector2::new(8.0, 8.0), 2.0, EasingKind::EaseOutCubic).unwrap();
    m.step(Vector2::ZERO, 0.5, None, None);
    m.follow_point_soft(Vector2::new(1.0, 2.0), 3.0, Vector2::ONE);
    m.take_events();

    let mut copy = MovementController::new();
    copy.set_movement_space(m.movement_space());
    copy.wrap_x = m.wrap_x;
    copy.wrap_y = m.wrap_y;
    copy.set_max_speed(m.max_speed());
    copy.set_linear_damping(m.linear_damping());
    copy.restore_velocity(m.velocity(), m.acceleration());
    copy.set_script(m.script());
    copy.set_follow(m.follow());
    copy.set_next_move_id(m.next_move_id());
    assert_eq!(copy, m);
    copy.unfollow();
    m.unfollow();
    let (a, b) = (m.step(Vector2::new(2.0, 2.0), 0.5, None, None), copy.step(Vector2::new(2.0, 2.0), 0.5, None, None));
    assert_eq!(a, b, "both carry on identically");
    let s = copy.script().unwrap();
    assert_eq!(s.script_type, MovementScriptType::TweenTo);
    assert_eq!(s.origin, Some(Vector2::ZERO));
    assert_eq!(s.target, MoveTarget::To(Vector2::new(8.0, 8.0)));
    assert_eq!(s.snap_epsilon, ScriptedMovement::DEFAULT_SNAP_EPSILON);
    assert_eq!(copy.pending_events().len(), m.pending_events().len());
}

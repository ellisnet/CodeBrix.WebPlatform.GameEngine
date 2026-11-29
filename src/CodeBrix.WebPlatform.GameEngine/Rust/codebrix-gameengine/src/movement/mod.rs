//! Movement: [`MovementController`] - scripted moves with easing, integrated velocity,
//! acceleration, maximum speed and damping, following a point or a sprite, and wrap-around. The
//! easing functions ([`easing`]) are shared with the display effects.
//!
//! As the .NET engine: every sprite has a controller (`sprite.movement`) whose units are the
//! mover's space - GRID cells for sprites ([`MovementSpace::Grid`]), pixels for anything of the
//! game's own ([`MovementSpace::Pixel`]); all durations are seconds. Each step one kind of motion
//! wins: FOLLOW, else the SCRIPTED move, else INTEGRATED physics. Starting a script zeroes velocity
//! and acceleration; setting velocity or acceleration cancels a script;
//! [`stop_all_movement`](MovementController::stop_all_movement) also stops following.
//!
//! Differences from .NET, on purpose:
//! - Per-move callbacks (`OnBeginning` / `OnComplete`) become a [`MoveId`] returned by every
//!   `move_*` call and [`MovementEvent`]s in a queue ([`MovementController::take_events`]): the
//!   started event is queued at once, completed or cancelled when it happens.
//! - `MoveBy` with a speed is [`move_by_speed`](MovementController::move_by_speed), so the
//!   duration / speed pitfall of the .NET overloads cannot happen.
//! - A move made before the first step starts from wherever the mover is at that step (the
//!   controller learns its position when it is stepped).
//! - Follow targets are a point the game updates or a sprite, not a closure.
//!
//! Sprites are moved by the engine (in its fixed step); a controller of the game's own is moved
//! with [`MovementController::step`]. The engine calls [`cycle_step`].

pub mod easing;

use self::easing::EasingKind;
use crate::engine::{CycleContext, Managers};
use crate::error::EngineError;
use crate::ids::SpriteId;
use crate::math::Vector2;

pub use crate::engine::MAX_PENDING_EVENTS;

use crate::engine::push_bounded;

/// The units a controller moves in (the .NET `MovementSpace`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MovementSpace {
    /// Grid cells of the mover's layer (sprites).
    #[default]
    Grid,
    /// Pixels (the game's own movers).
    Pixel,
}

/// The id of one scripted move, to recognise its events.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MoveId(pub u64);

/// The kind of a scripted move (the .NET `MovementScriptType`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MovementScriptType {
    /// No move.
    #[default]
    None,
    /// To a target over a duration, eased.
    TweenTo,
    /// Toward a target at a constant speed.
    Toward,
}

/// Where a scripted move goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MoveTarget {
    /// To a position.
    To(Vector2),
    /// By an offset from where the mover is when the move starts (becomes `To` at the first step).
    By(Vector2),
}

/// The active scripted move (the .NET `ScriptedMovement`): every field is readable and settable.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScriptedMovement {
    /// The move's id.
    pub id: MoveId,
    /// Tween or constant speed.
    pub script_type: MovementScriptType,
    /// Where it started (`None` until its first step).
    pub origin: Option<Vector2>,
    /// Where it goes.
    pub target: MoveTarget,
    /// A tween's length.
    pub duration_seconds: f64,
    /// A tween's time so far.
    pub elapsed_seconds: f64,
    /// A constant-speed move's speed, in units per second.
    pub speed_per_second: f32,
    /// How close counts as arrived for a constant-speed move.
    pub snap_epsilon: f32,
    /// A tween's easing.
    pub easing: EasingKind,
}

impl ScriptedMovement {
    /// The default arrival distance of a constant-speed move.
    pub const DEFAULT_SNAP_EPSILON: f32 = 1e-4;
}

/// What a follow follows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FollowTarget {
    /// A point in the mover's space, which the game updates
    /// ([`MovementController::set_follow_point`]).
    Point(Vector2),
    /// A sprite (its position is read every step; a removed sprite leaves the mover where it is).
    Sprite(SpriteId),
}

/// A follow (the .NET `FollowPixelSoft/Hard`, `FollowTileSoft/Hard`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Follow {
    /// What is followed.
    pub target: FollowTarget,
    /// Added to the target's position.
    pub offset: Vector2,
    /// Hard: on the target every step. Soft: toward it at `speed`.
    pub hard: bool,
    /// A soft follow's speed, units per second (0 or below behaves as hard).
    pub speed: f32,
}

/// The integrated-motion state at a glance (the .NET `MovementState`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MovementState {
    /// Velocity, units per second.
    pub velocity: Vector2,
    /// Acceleration, units per second squared.
    pub acceleration: Vector2,
    /// The speed limit (0 = none).
    pub max_speed: f32,
    /// Damping per second (velocity falls by `e^(-damping * seconds)`).
    pub linear_damping: f32,
    /// Whether velocity or acceleration is not zero.
    pub has_motion: bool,
    /// The units.
    pub movement_space: MovementSpace,
}

/// What a controller reports.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MovementEvent {
    /// A scripted move began (queued at once; .NET `OnBeginning`).
    ScriptStarted(MoveId),
    /// A scripted move arrived (.NET `OnComplete`).
    ScriptCompleted(MoveId),
    /// A scripted move was cancelled or replaced.
    ScriptCancelled(MoveId),
}

/// The bounds a wrapping mover's position is kept inside: `[min, max)` on each axis that wraps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WrapRange {
    /// The low end.
    pub min: Vector2,
    /// The high end (excluded).
    pub max: Vector2,
}

fn wrap_value(v: f32, min: f32, max: f32) -> f32 {
    let span = max - min;
    if !(span.is_finite() && span > 0.0) || !v.is_finite() {
        return v;
    }
    let w = (v - min).rem_euclid(span) + min;
    if w >= max {
        min
    } else {
        w
    }
}

/// Moves one mover (the .NET `MovementController`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MovementController {
    space: MovementSpace,
    velocity: Vector2,
    acceleration: Vector2,
    max_speed: f32,
    linear_damping: f32,
    /// Keep the position inside the wrap range horizontally (.NET `WrapX`).
    pub wrap_x: bool,
    /// Keep the position inside the wrap range vertically (.NET `WrapY`).
    pub wrap_y: bool,
    script: Option<ScriptedMovement>,
    follow: Option<Follow>,
    next_move_id: u64,
    events: Vec<MovementEvent>,
}

fn finite(v: Vector2, what: &str) -> Result<Vector2, EngineError> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(EngineError::invalid(format!("The {what} of a move must be finite.")))
    }
}

impl MovementController {
    /// A still controller in grid units.
    pub fn new() -> MovementController {
        MovementController::default()
    }

    /// A still controller in the given units.
    pub fn with_space(space: MovementSpace) -> MovementController {
        MovementController { space, ..MovementController::default() }
    }

    /// The units.
    pub fn movement_space(&self) -> MovementSpace {
        self.space
    }

    /// Sets the units.
    pub fn set_movement_space(&mut self, space: MovementSpace) {
        self.space = space;
    }

    fn begin_script(&mut self, script_type: MovementScriptType, target: MoveTarget, duration_seconds: f64, speed: f32, easing: EasingKind) -> MoveId {
        self.cancel_script();
        self.velocity = Vector2::ZERO;
        self.acceleration = Vector2::ZERO;
        self.next_move_id += 1;
        let id = MoveId(self.next_move_id);
        self.script = Some(ScriptedMovement {
            id,
            script_type,
            origin: None,
            target,
            duration_seconds,
            elapsed_seconds: 0.0,
            speed_per_second: speed,
            snap_epsilon: ScriptedMovement::DEFAULT_SNAP_EPSILON,
            easing,
        });
        push_bounded(&mut self.events, MovementEvent::ScriptStarted(id));
        id
    }

    /// Moves to `target` over `seconds`, eased (0 or below arrives at the next step).
    pub fn move_to(&mut self, target: Vector2, seconds: f64, easing: EasingKind) -> Result<MoveId, EngineError> {
        let target = finite(target, "target")?;
        Ok(self.begin_script(MovementScriptType::TweenTo, MoveTarget::To(target), if seconds.is_finite() { seconds } else { 0.0 }, 0.0, easing))
    }

    /// Moves by `delta` over `seconds`, eased.
    pub fn move_by(&mut self, delta: Vector2, seconds: f64, easing: EasingKind) -> Result<MoveId, EngineError> {
        let delta = finite(delta, "offset")?;
        Ok(self.begin_script(MovementScriptType::TweenTo, MoveTarget::By(delta), if seconds.is_finite() { seconds } else { 0.0 }, 0.0, easing))
    }

    /// Moves by `delta` at a constant `speed` (units per second; 0 or below arrives at the next
    /// step) - the .NET `MoveBy(delta, speed)`.
    pub fn move_by_speed(&mut self, delta: Vector2, speed: f32) -> Result<MoveId, EngineError> {
        let delta = finite(delta, "offset")?;
        Ok(self.begin_script(MovementScriptType::Toward, MoveTarget::By(delta), 0.0, speed, EasingKind::Linear))
    }

    /// Moves toward `target` at a constant `speed` (units per second).
    pub fn move_toward(&mut self, target: Vector2, speed: f32) -> Result<MoveId, EngineError> {
        let target = finite(target, "target")?;
        Ok(self.begin_script(MovementScriptType::Toward, MoveTarget::To(target), 0.0, speed, EasingKind::Linear))
    }

    /// Cancels the scripted move (queuing its cancelled event); returns whether there was one.
    pub fn cancel_script(&mut self) -> bool {
        match self.script.take() {
            Some(s) => {
                push_bounded(&mut self.events, MovementEvent::ScriptCancelled(s.id));
                true
            }
            None => false,
        }
    }

    /// Stops everything: the script, velocity, acceleration and following.
    pub fn stop_all_movement(&mut self) {
        self.cancel_script();
        self.velocity = Vector2::ZERO;
        self.acceleration = Vector2::ZERO;
        self.follow = None;
    }

    /// The velocity.
    pub fn velocity(&self) -> Vector2 {
        self.velocity
    }

    /// Sets the velocity (cancels a scripted move; a value that is not finite is zero).
    pub fn set_velocity(&mut self, velocity: Vector2) {
        self.cancel_script();
        self.velocity = if velocity.is_finite() { velocity } else { Vector2::ZERO };
    }

    /// The acceleration.
    pub fn acceleration(&self) -> Vector2 {
        self.acceleration
    }

    /// Sets the acceleration (cancels a scripted move; a value that is not finite is zero).
    pub fn set_acceleration(&mut self, acceleration: Vector2) {
        self.cancel_script();
        self.acceleration = if acceleration.is_finite() { acceleration } else { Vector2::ZERO };
    }

    /// The speed limit (0 = none).
    pub fn max_speed(&self) -> f32 {
        self.max_speed
    }

    /// Sets the speed limit (0, below 0 or not finite = none).
    pub fn set_max_speed(&mut self, max_speed: f32) {
        self.max_speed = if max_speed.is_finite() && max_speed > 0.0 { max_speed } else { 0.0 };
    }

    /// The damping per second.
    pub fn linear_damping(&self) -> f32 {
        self.linear_damping
    }

    /// Sets the damping per second (below 0 or not finite = none).
    pub fn set_linear_damping(&mut self, damping: f32) {
        self.linear_damping = if damping.is_finite() && damping > 0.0 { damping } else { 0.0 };
    }

    /// Cancels the velocity on one or both axes (what a solid collision does on the axis it
    /// pushed).
    pub fn cancel_velocity_component(&mut self, cancel_x: bool, cancel_y: bool) {
        if cancel_x {
            self.velocity.x = 0.0;
        }
        if cancel_y {
            self.velocity.y = 0.0;
        }
    }

    /// Sets velocity without cancelling a script (to restore a developer's own save).
    pub fn restore_velocity(&mut self, velocity: Vector2, acceleration: Vector2) {
        self.velocity = velocity;
        self.acceleration = acceleration;
    }

    /// Follows a point softly, at `speed` units per second, with an offset (.NET
    /// `FollowPixelSoft`).
    pub fn follow_point_soft(&mut self, point: Vector2, speed: f32, offset: Vector2) {
        self.follow = Some(Follow { target: FollowTarget::Point(point), offset, hard: false, speed });
    }

    /// Follows a point exactly, with an offset (.NET `FollowPixelHard`).
    pub fn follow_point_hard(&mut self, point: Vector2, offset: Vector2) {
        self.follow = Some(Follow { target: FollowTarget::Point(point), offset, hard: true, speed: 0.0 });
    }

    /// Follows a sprite softly (.NET `FollowTileSoft`).
    pub fn follow_sprite_soft(&mut self, sprite: SpriteId, speed: f32, offset: Vector2) {
        self.follow = Some(Follow { target: FollowTarget::Sprite(sprite), offset, hard: false, speed });
    }

    /// Follows a sprite exactly (.NET `FollowTileHard`).
    pub fn follow_sprite_hard(&mut self, sprite: SpriteId, offset: Vector2) {
        self.follow = Some(Follow { target: FollowTarget::Sprite(sprite), offset, hard: true, speed: 0.0 });
    }

    /// Moves the point a point-follow follows (nothing for a sprite follow or none).
    pub fn set_follow_point(&mut self, point: Vector2) {
        if let Some(Follow { target: FollowTarget::Point(p), .. }) = &mut self.follow {
            *p = point;
        }
    }

    /// Stops following.
    pub fn unfollow(&mut self) {
        self.follow = None;
    }

    /// The follow, if any.
    pub fn follow(&self) -> Option<Follow> {
        self.follow
    }

    /// Sets the follow directly.
    pub fn set_follow(&mut self, follow: Option<Follow>) {
        self.follow = follow;
    }

    /// The scripted move, if any.
    pub fn script(&self) -> Option<ScriptedMovement> {
        self.script
    }

    /// Sets the scripted move directly (no event; to restore a developer's own save).
    pub fn set_script(&mut self, script: Option<ScriptedMovement>) {
        self.script = script;
    }

    /// The number the next move id is made from.
    pub fn next_move_id(&self) -> u64 {
        self.next_move_id
    }

    /// Sets the number the next move id is made from (to restore a developer's own save).
    pub fn set_next_move_id(&mut self, value: u64) {
        self.next_move_id = value;
    }

    /// The integrated-motion state (.NET `MovementState`).
    pub fn movement_state(&self) -> MovementState {
        MovementState {
            velocity: self.velocity,
            acceleration: self.acceleration,
            max_speed: self.max_speed,
            linear_damping: self.linear_damping,
            has_motion: self.velocity != Vector2::ZERO || self.acceleration != Vector2::ZERO,
            movement_space: self.space,
        }
    }

    /// Whether a scripted move is active.
    pub fn is_scripted(&self) -> bool {
        self.script.is_some()
    }

    /// Whether integrated motion is active (velocity or acceleration not zero, no script, no
    /// follow).
    pub fn is_integrated_active(&self) -> bool {
        self.script.is_none() && self.follow.is_none() && self.movement_state().has_motion
    }

    /// Whether it follows something.
    pub fn is_following(&self) -> bool {
        self.follow.is_some()
    }

    /// Every event since the last call, oldest first.
    pub fn take_events(&mut self) -> Vec<MovementEvent> {
        std::mem::take(&mut self.events)
    }

    /// The events waiting (nothing is taken).
    pub fn pending_events(&self) -> &[MovementEvent] {
        &self.events
    }

    /// Moves a mover at `position` by one step of `delta_seconds` and returns its new position.
    /// `sprite_target` is the position of the followed sprite in this mover's units (`None` when
    /// it is not following a sprite, or the sprite is gone); `wrap` is the range kept with
    /// `wrap_x` / `wrap_y`. A delta that is not finite or not positive moves nothing.
    pub fn step(&mut self, position: Vector2, delta_seconds: f64, sprite_target: Option<Vector2>, wrap: Option<WrapRange>) -> Vector2 {
        if !(delta_seconds.is_finite() && delta_seconds > 0.0) || !position.is_finite() {
            return position;
        }
        let dt = delta_seconds as f32;
        let mut p = position;
        if let Some(f) = self.follow {
            let target = match f.target {
                FollowTarget::Point(point) => Some(point),
                FollowTarget::Sprite(_) => sprite_target,
            };
            if let Some(t) = target.map(|t| t + f.offset).filter(|t| t.is_finite()) {
                if f.hard || !(f.speed.is_finite() && f.speed > 0.0) {
                    p = t;
                } else {
                    let d = t - p;
                    let reach = f.speed * dt;
                    p = if d.length() <= reach { t } else { p + d.normalized() * reach };
                }
            }
        } else if let Some(mut s) = self.script {
            let origin = *s.origin.get_or_insert(p);
            if let MoveTarget::By(delta) = s.target {
                s.target = MoveTarget::To(origin + delta);
            }
            let MoveTarget::To(target) = s.target else { unreachable!("made absolute above") };
            let done = match s.script_type {
                MovementScriptType::TweenTo => {
                    s.elapsed_seconds += delta_seconds;
                    let t = if s.duration_seconds > 0.0 { (s.elapsed_seconds / s.duration_seconds).min(1.0) } else { 1.0 };
                    if t >= 1.0 {
                        p = target;
                        true
                    } else {
                        let e = s.easing.ease(t) as f32;
                        p = origin + (target - origin) * e;
                        false
                    }
                }
                MovementScriptType::Toward => {
                    let d = target - p;
                    let reach = s.speed_per_second * dt;
                    if !(s.speed_per_second.is_finite() && s.speed_per_second > 0.0) || d.length() <= reach + s.snap_epsilon {
                        p = target;
                        true
                    } else {
                        p += d.normalized() * reach;
                        false
                    }
                }
                MovementScriptType::None => true,
            };
            if done {
                self.script = None;
                push_bounded(&mut self.events, MovementEvent::ScriptCompleted(s.id));
            } else {
                self.script = Some(s);
            }
        } else if self.velocity != Vector2::ZERO || self.acceleration != Vector2::ZERO {
            let mut v = self.velocity + self.acceleration * dt;
            if self.linear_damping > 0.0 {
                v *= (-self.linear_damping * dt).exp();
            }
            if self.max_speed > 0.0 && v.length() > self.max_speed {
                v = v.normalized() * self.max_speed;
            }
            if !v.is_finite() {
                v = Vector2::ZERO;
            }
            self.velocity = v;
            p += v * dt;
        }
        if let Some(w) = wrap {
            if self.wrap_x {
                p.x = wrap_value(p.x, w.min.x, w.max.x);
            }
            if self.wrap_y {
                p.y = wrap_value(p.y, w.min.y, w.max.y);
            }
        }
        p
    }
}

/// Moves every mover by one step (the engine calls it once per fixed step,
/// after animators): every sprite's movement controller (follow, script or physics, then wrap),
/// and its resize, pulse and jiggle.
pub fn cycle_step(m: &mut Managers, ctx: &CycleContext) {
    m.sprites.sync_layer_grids(&m.scenes);
    m.sprites.step_movement(ctx.delta_seconds);
}

#[cfg(test)]
mod tests;

//! Display effects: [`EffectsManager`] and [`DisplayEffect`] (the .NET `EffectsManager` and its
//! effect types) - fades, slides, fills / erases, zooms and the earthquake on a view or a layer,
//! as curves over time.
//!
//! Effects change PRESENTATION only: they never move world objects or collision geometry. Scene
//! rendering reads [`EffectsManager::view_effect_state`] and
//! [`EffectsManager::layer_effect_state`] and applies the [`EffectState`] it gets.
//!
//! RULES, as .NET's:
//! - ONE EFFECT PER TARGET PER CHANNEL. The channels ([`EffectChannel`]) are Transform (slides,
//!   earthquake), Opacity (fades), Reveal (fills / erases) and Zoom. Running a second effect on the
//!   same target and channel REPLACES the first WITHOUT restoring: the new one continues from the
//!   value the old one had reached. [`EffectsManager::cancel`] and
//!   [`EffectsManager::cancel_all`] DO restore the channel (to the identity).
//! - What a completed effect leaves stays: after a fade-out the target stays transparent, after an
//!   erase it stays hidden, after a zoom it stays zoomed - until another effect, a cancel, or
//!   [`EffectsManager::reset_target`].
//! - Zooms and the earthquake are for VIEWS only; running one on a layer is refused.
//! - Effects advance on the frame (`frame_step`), which does not run while the engine is paused:
//!   a pause freezes an effect mid-way and nothing bursts to completion on resume.
//! - Completion and cancellation are EVENTS ([`EffectsManager::take_events`]), not closures.
//!
//! DIFFERENCES FROM .NET, by design: an effect is a plain value ([`DisplayEffect`]) and the
//! running instance is reached by its [`EffectId`]; the zoom effects animate a zoom FACTOR on top
//! of the view's own zoom (the view's viewport is not changed); slides and wipes need the
//! target's rectangle in screen pixels. THE ENGINE KEEPS THE RECTANGLES: every view's is its
//! viewport's target rectangle ([`EffectsManager::sync_view_rects`], called when the render size
//! is set, every step and every render); a LAYER's is the first view's unless the game sets one
//! with [`EffectsManager::set_target_rect`] (a layer seen through a second view). A slide can also
//! carry its own distance. A diagonal wipe grows or shrinks a rectangle from the corner (the clip
//! is a rectangle).
//!
//! SAVING (the engine keeps no save of its own): every running effect and every target's channel values are readable and settable.

use std::collections::BTreeMap;

use crate::engine::{CycleContext, Managers};
use crate::error::EngineError;
use crate::handle::HandleArena;
use crate::ids::{EffectId, EffectMarker, LayerId, ViewId};
use crate::math::{RectangleF, Vector2};
use crate::movement::easing::{ease, EasingKind};
use crate::particles::SeededRandom;

/// What the display effects running on a view or layer do to it right now (scene rendering
/// applies it). The identity changes nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EffectState {
    /// 0..1, multiplied into everything drawn.
    pub opacity: f32,
    /// A move in screen pixels (slides).
    pub offset_px: Vector2,
    /// A zoom factor on top of the view's own (1 = none).
    pub zoom: f32,
    /// Only this part (screen pixels) is drawn (fills and erases), or everything.
    pub clip: Option<RectangleF>,
    /// A shake in screen pixels (the earthquake).
    pub shake_px: Vector2,
}

impl EffectState {
    /// The state that changes nothing.
    pub const IDENTITY: EffectState =
        EffectState { opacity: 1.0, offset_px: Vector2::ZERO, zoom: 1.0, clip: None, shake_px: Vector2::ZERO };
}

impl Default for EffectState {
    fn default() -> Self {
        EffectState::IDENTITY
    }
}

/// What an effect runs on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum EffectTarget {
    /// A whole view.
    View(ViewId),
    /// A whole scene layer.
    Layer(LayerId),
}

/// The direction of a slide or a wipe (the .NET `EffectDirection`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum EffectDirection {
    /// No direction: a slide does not move; a wipe grows from (fill) or shrinks to (erase) the
    /// centre.
    #[default]
    None,
    /// Left to right.
    FromLeftToRight,
    /// Right to left.
    FromRightToLeft,
    /// Top to bottom.
    FromTopToBottom,
    /// Bottom to top.
    FromBottomToTop,
    /// Top-left to bottom-right.
    FromTopLeftToBottomRight,
    /// Top-right to bottom-left.
    FromTopRightToBottomLeft,
    /// Bottom-left to top-right.
    FromBottomLeftToTopRight,
    /// Bottom-right to top-left.
    FromBottomRightToTopLeft,
}

impl EffectDirection {
    /// The direction of travel as a vector of -1, 0 and 1 (y down).
    pub fn vector(self) -> Vector2 {
        match self {
            EffectDirection::None => Vector2::ZERO,
            EffectDirection::FromLeftToRight => Vector2::new(1.0, 0.0),
            EffectDirection::FromRightToLeft => Vector2::new(-1.0, 0.0),
            EffectDirection::FromTopToBottom => Vector2::new(0.0, 1.0),
            EffectDirection::FromBottomToTop => Vector2::new(0.0, -1.0),
            EffectDirection::FromTopLeftToBottomRight => Vector2::new(1.0, 1.0),
            EffectDirection::FromTopRightToBottomLeft => Vector2::new(-1.0, 1.0),
            EffectDirection::FromBottomLeftToTopRight => Vector2::new(1.0, -1.0),
            EffectDirection::FromBottomRightToTopLeft => Vector2::new(-1.0, -1.0),
        }
    }
}

/// The four channels; one effect per target per channel.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum EffectChannel {
    /// Slides and the earthquake.
    Transform,
    /// Fades.
    Opacity,
    /// Fills and erases.
    Reveal,
    /// Zooms.
    Zoom,
}

/// Where an effect is in its life (the .NET `EffectStatus`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum EffectStatus {
    /// Run, not advanced yet.
    #[default]
    Pending,
    /// Advancing.
    Running,
    /// Reached its end.
    Completed,
    /// Cancelled (or replaced by another effect on its channel).
    Cancelled,
}

/// The settings of a fade (the .NET `FadeEffect`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FadeEffect {
    /// Seconds (0 = at once).
    pub duration_seconds: f64,
    /// The curve.
    pub easing: EasingKind,
}

/// The settings of a slide (the .NET `SlideEffect`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SlideEffect {
    /// The direction of travel.
    pub direction: EffectDirection,
    /// Seconds.
    pub duration_seconds: f64,
    /// The curve.
    pub easing: EasingKind,
    /// The distance in screen pixels on each moving axis, or `None` for the target's own width /
    /// height (from [`EffectsManager::set_target_rect`]). Not in .NET.
    pub distance_px: Option<f32>,
}

/// The settings of a fill or erase (the .NET `WipeEffect`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WipeEffect {
    /// The direction the edge travels.
    pub direction: EffectDirection,
    /// Seconds.
    pub duration_seconds: f64,
    /// The curve.
    pub easing: EasingKind,
}

/// The settings of a zoom (the .NET `ZoomEffect`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ZoomEffect {
    /// The zoom factor to reach (> 1 zooms in), on top of the view's own zoom.
    pub target_zoom: f32,
    /// Seconds.
    pub duration_seconds: f64,
    /// The curve (Linear by default).
    pub easing: EasingKind,
}

/// The settings of an earthquake (the .NET `EarthquakeEffect`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EarthquakeEffect {
    /// Seconds.
    pub duration_seconds: f64,
    /// The largest shake in screen pixels (8 by default).
    pub intensity_px: f32,
    /// Whether the shake dies away over the duration (true by default).
    pub decay: bool,
    /// A seed for a reproducible shake, or `None` for the manager's own generator.
    pub random_seed: Option<i32>,
}

/// One display effect (the .NET effect types, a closed set). Build one with the constructors,
/// which carry the .NET defaults, or set the fields directly.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DisplayEffect {
    /// Opacity 0 -> 1 (view or layer; Linear by default).
    FadeIn(FadeEffect),
    /// Opacity 1 -> 0 (view or layer; Linear by default).
    FadeOut(FadeEffect),
    /// In from off-target to its place (view or layer; EaseOutCubic by default).
    SlideIn(SlideEffect),
    /// From its place to off-target (view or layer; EaseInCubic by default).
    SlideOut(SlideEffect),
    /// Revealed by an edge travelling in the direction (view or layer; Linear by default).
    Fill(WipeEffect),
    /// Hidden by an edge travelling in the direction (view or layer; Linear by default).
    Erase(WipeEffect),
    /// Zoom factor to a target (VIEW only).
    ZoomIn(ZoomEffect),
    /// Zoom factor to a target (VIEW only).
    ZoomOut(ZoomEffect),
    /// A shake (VIEW only).
    Earthquake(EarthquakeEffect),
}

impl DisplayEffect {
    /// A fade-in (the .NET `FadeInEffect(seconds)`).
    pub fn fade_in(duration_seconds: f64) -> DisplayEffect {
        DisplayEffect::fade_in_with(duration_seconds, EasingKind::Linear)
    }

    /// A fade-in with a curve.
    pub fn fade_in_with(duration_seconds: f64, easing: EasingKind) -> DisplayEffect {
        DisplayEffect::FadeIn(FadeEffect { duration_seconds, easing })
    }

    /// A fade-out (the .NET `FadeOutEffect(seconds)`).
    pub fn fade_out(duration_seconds: f64) -> DisplayEffect {
        DisplayEffect::fade_out_with(duration_seconds, EasingKind::Linear)
    }

    /// A fade-out with a curve.
    pub fn fade_out_with(duration_seconds: f64, easing: EasingKind) -> DisplayEffect {
        DisplayEffect::FadeOut(FadeEffect { duration_seconds, easing })
    }

    /// A slide in (the .NET `SlideInEffect(direction, seconds)`, EaseOutCubic).
    pub fn slide_in(direction: EffectDirection, duration_seconds: f64) -> DisplayEffect {
        DisplayEffect::slide_in_with(direction, duration_seconds, EasingKind::EaseOutCubic)
    }

    /// A slide in with a curve.
    pub fn slide_in_with(direction: EffectDirection, duration_seconds: f64, easing: EasingKind) -> DisplayEffect {
        DisplayEffect::SlideIn(SlideEffect { direction, duration_seconds, easing, distance_px: None })
    }

    /// A slide out (the .NET `SlideOutEffect(direction, seconds)`, EaseInCubic).
    pub fn slide_out(direction: EffectDirection, duration_seconds: f64) -> DisplayEffect {
        DisplayEffect::slide_out_with(direction, duration_seconds, EasingKind::EaseInCubic)
    }

    /// A slide out with a curve.
    pub fn slide_out_with(direction: EffectDirection, duration_seconds: f64, easing: EasingKind) -> DisplayEffect {
        DisplayEffect::SlideOut(SlideEffect { direction, duration_seconds, easing, distance_px: None })
    }

    /// A fill (the .NET `FillEffect(direction, seconds)`, Linear).
    pub fn fill(direction: EffectDirection, duration_seconds: f64) -> DisplayEffect {
        DisplayEffect::fill_with(direction, duration_seconds, EasingKind::Linear)
    }

    /// A fill with a curve.
    pub fn fill_with(direction: EffectDirection, duration_seconds: f64, easing: EasingKind) -> DisplayEffect {
        DisplayEffect::Fill(WipeEffect { direction, duration_seconds, easing })
    }

    /// An erase (the .NET `EraseEffect(direction, seconds)`, Linear).
    pub fn erase(direction: EffectDirection, duration_seconds: f64) -> DisplayEffect {
        DisplayEffect::erase_with(direction, duration_seconds, EasingKind::Linear)
    }

    /// An erase with a curve.
    pub fn erase_with(direction: EffectDirection, duration_seconds: f64, easing: EasingKind) -> DisplayEffect {
        DisplayEffect::Erase(WipeEffect { direction, duration_seconds, easing })
    }

    /// A zoom in (the .NET `ZoomInEffect(targetZoom, seconds)`).
    pub fn zoom_in(target_zoom: f32, duration_seconds: f64) -> DisplayEffect {
        DisplayEffect::ZoomIn(ZoomEffect { target_zoom, duration_seconds, easing: EasingKind::Linear })
    }

    /// A zoom out (the .NET `ZoomOutEffect(targetZoom, seconds)`).
    pub fn zoom_out(target_zoom: f32, duration_seconds: f64) -> DisplayEffect {
        DisplayEffect::ZoomOut(ZoomEffect { target_zoom, duration_seconds, easing: EasingKind::Linear })
    }

    /// An earthquake with the .NET defaults (8 px, decaying, the manager's generator).
    pub fn earthquake(duration_seconds: f64) -> DisplayEffect {
        DisplayEffect::earthquake_with(duration_seconds, 8.0, true, None)
    }

    /// An earthquake with every setting (the .NET `EarthquakeEffect(seconds, intensityPx, decay,
    /// randomSeed)`).
    pub fn earthquake_with(duration_seconds: f64, intensity_px: f32, decay: bool, random_seed: Option<i32>) -> DisplayEffect {
        DisplayEffect::Earthquake(EarthquakeEffect { duration_seconds, intensity_px, decay, random_seed })
    }

    /// The duration in seconds.
    pub fn duration_seconds(&self) -> f64 {
        match self {
            DisplayEffect::FadeIn(e) | DisplayEffect::FadeOut(e) => e.duration_seconds,
            DisplayEffect::SlideIn(e) | DisplayEffect::SlideOut(e) => e.duration_seconds,
            DisplayEffect::Fill(e) | DisplayEffect::Erase(e) => e.duration_seconds,
            DisplayEffect::ZoomIn(e) | DisplayEffect::ZoomOut(e) => e.duration_seconds,
            DisplayEffect::Earthquake(e) => e.duration_seconds,
        }
    }

    /// The curve (Linear for the earthquake, whose decay is linear).
    pub fn easing(&self) -> EasingKind {
        match self {
            DisplayEffect::FadeIn(e) | DisplayEffect::FadeOut(e) => e.easing,
            DisplayEffect::SlideIn(e) | DisplayEffect::SlideOut(e) => e.easing,
            DisplayEffect::Fill(e) | DisplayEffect::Erase(e) => e.easing,
            DisplayEffect::ZoomIn(e) | DisplayEffect::ZoomOut(e) => e.easing,
            DisplayEffect::Earthquake(_) => EasingKind::Linear,
        }
    }

    /// The channel it uses.
    pub fn channel(&self) -> EffectChannel {
        match self {
            DisplayEffect::FadeIn(_) | DisplayEffect::FadeOut(_) => EffectChannel::Opacity,
            DisplayEffect::SlideIn(_) | DisplayEffect::SlideOut(_) | DisplayEffect::Earthquake(_) => EffectChannel::Transform,
            DisplayEffect::Fill(_) | DisplayEffect::Erase(_) => EffectChannel::Reveal,
            DisplayEffect::ZoomIn(_) | DisplayEffect::ZoomOut(_) => EffectChannel::Zoom,
        }
    }

    /// Whether it runs on views only.
    pub fn is_view_only(&self) -> bool {
        matches!(self, DisplayEffect::ZoomIn(_) | DisplayEffect::ZoomOut(_) | DisplayEffect::Earthquake(_))
    }

    /// Checks the settings: a finite duration of at least 0, a finite target zoom above 0, a
    /// finite intensity of at least 0, a finite slide distance.
    pub fn validate(&self) -> Result<(), EngineError> {
        let d = self.duration_seconds();
        if !d.is_finite() || d < 0.0 {
            return Err(EngineError::invalid(format!("An effect's duration must be a finite number of seconds, 0 or more, not {d}.")));
        }
        match self {
            DisplayEffect::ZoomIn(z) | DisplayEffect::ZoomOut(z) if !(z.target_zoom.is_finite() && z.target_zoom > 0.0) => {
                Err(EngineError::invalid(format!("A zoom effect's target zoom must be finite and above 0, not {}.", z.target_zoom)))
            }
            DisplayEffect::Earthquake(e) if !(e.intensity_px.is_finite() && e.intensity_px >= 0.0) => {
                Err(EngineError::invalid(format!("An earthquake's intensity must be finite and 0 or more, not {}.", e.intensity_px)))
            }
            DisplayEffect::SlideIn(s) | DisplayEffect::SlideOut(s) if s.distance_px.is_some_and(|v| !v.is_finite()) => {
                Err(EngineError::invalid("A slide's distance must be finite."))
            }
            _ => Ok(()),
        }
    }
}

/// The value of every channel of one target (what the effects have left on it). The identity is
/// the default. Readable and settable ([`EffectsManager::set_channel_values`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EffectChannelValues {
    /// Opacity, 0..1.
    pub opacity: f32,
    /// The slide offset in screen pixels.
    pub slide_offset_px: Vector2,
    /// The shown part of the target as fractions of its rectangle (0..1 on each axis; the
    /// identity is the whole, 0, 0, 1, 1).
    pub reveal: RectangleF,
    /// The zoom factor.
    pub zoom: f32,
    /// The earthquake's shake in screen pixels.
    pub shake_px: Vector2,
}

impl EffectChannelValues {
    /// Nothing changed.
    pub const IDENTITY: EffectChannelValues = EffectChannelValues {
        opacity: 1.0,
        slide_offset_px: Vector2::ZERO,
        reveal: RectangleF { x: 0.0, y: 0.0, width: 1.0, height: 1.0 },
        zoom: 1.0,
        shake_px: Vector2::ZERO,
    };

    fn reset_channel(&mut self, channel: EffectChannel) {
        let id = EffectChannelValues::IDENTITY;
        match channel {
            EffectChannel::Opacity => self.opacity = id.opacity,
            EffectChannel::Transform => {
                self.slide_offset_px = id.slide_offset_px;
                self.shake_px = id.shake_px;
            }
            EffectChannel::Reveal => self.reveal = id.reveal,
            EffectChannel::Zoom => self.zoom = id.zoom,
        }
    }

    /// The state rendering applies, for a target whose rectangle (screen pixels) is `rect`. The
    /// clip is `None` while the whole is shown, or when the rectangle is unknown.
    pub fn to_state(&self, rect: Option<RectangleF>) -> EffectState {
        let whole = self.reveal == EffectChannelValues::IDENTITY.reveal;
        let clip = match (whole, rect) {
            (false, Some(r)) => Some(RectangleF::new(
                r.x + self.reveal.x * r.width,
                r.y + self.reveal.y * r.height,
                self.reveal.width * r.width,
                self.reveal.height * r.height,
            )),
            _ => None,
        };
        EffectState { opacity: self.opacity, offset_px: self.slide_offset_px, zoom: self.zoom, clip, shake_px: self.shake_px }
    }
}

impl Default for EffectChannelValues {
    fn default() -> Self {
        EffectChannelValues::IDENTITY
    }
}

/// Where an effect's channel value travels: from the value it started at (the identity's
/// opposite, or what a replaced effect had reached) to its end value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EffectStart {
    /// An opacity.
    Opacity {
        /// At progress 0.
        from: f32,
        /// At progress 1.
        to: f32,
    },
    /// A slide offset in screen pixels.
    Offset {
        /// At progress 0.
        from: Vector2,
        /// At progress 1.
        to: Vector2,
    },
    /// A shown part (fractions of the target's rectangle).
    Reveal {
        /// At progress 0.
        from: RectangleF,
        /// At progress 1.
        to: RectangleF,
    },
    /// A zoom factor.
    Zoom {
        /// At progress 0.
        from: f32,
        /// At progress 1.
        to: f32,
    },
    /// The earthquake's shake (random each frame; nothing to travel).
    Shake,
}

/// A running effect. Every field is readable and settable (a developer's own restore puts one
/// back with [`EffectsManager::restore_effect`]).
#[derive(Clone, Debug, PartialEq)]
pub struct ActiveEffect {
    /// What it runs on.
    pub target: EffectTarget,
    /// Its settings.
    pub effect: DisplayEffect,
    /// Pending or Running (finished effects leave the manager).
    pub status: EffectStatus,
    /// Seconds advanced so far.
    pub elapsed_seconds: f64,
    /// Where its value started (the identity's opposite, or what a replaced effect reached).
    pub start: EffectStart,
    /// Its random generator (the earthquake).
    pub random: SeededRandom,
    /// The order it was run in.
    pub sequence: u64,
}

impl ActiveEffect {
    /// 0..1: elapsed over duration (1 for a zero duration).
    pub fn progress(&self) -> f64 {
        let d = self.effect.duration_seconds();
        if d <= 0.0 {
            1.0
        } else {
            (self.elapsed_seconds / d).clamp(0.0, 1.0)
        }
    }
}

/// What happened to an effect.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EffectEventKind {
    /// It reached its end (the .NET `Completed` event).
    Completed,
    /// It was cancelled; its channel was restored (the .NET `Cancelled` event).
    Cancelled,
    /// Another effect on its channel replaced it; nothing was restored.
    Replaced,
}

/// One effect event, drained with [`EffectsManager::take_events`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EffectEvent {
    /// The effect.
    pub id: EffectId,
    /// Its target.
    pub target: EffectTarget,
    /// Its settings.
    pub effect: DisplayEffect,
    /// What happened.
    pub kind: EffectEventKind,
}

/// The running display effects (`Managers::effects`; the .NET `host.Effects`).
#[derive(Debug, Default)]
pub struct EffectsManager {
    effects: HandleArena<ActiveEffect, EffectMarker>,
    values: BTreeMap<EffectTarget, EffectChannelValues>,
    rects: BTreeMap<EffectTarget, RectangleF>,
    default_layer_rect: Option<RectangleF>,
    events: Vec<EffectEvent>,
    next_sequence: u64,
    random: SeededRandom,
}

impl EffectsManager {
    /// No effects.
    pub fn new() -> EffectsManager {
        EffectsManager::default()
    }

    /// Runs an effect on a target (the .NET `Run`). A running effect on the same target and
    /// channel is REPLACED (an event of kind `Replaced`) and the new one continues from the value
    /// it had reached. Fails, changing nothing, for settings that are not valid or a view-only
    /// effect on a layer.
    pub fn run(&mut self, target: EffectTarget, effect: DisplayEffect) -> Result<EffectId, EngineError> {
        effect.validate()?;
        if effect.is_view_only() && matches!(target, EffectTarget::Layer(_)) {
            return Err(EngineError::invalid("Zoom and earthquake effects run on views only, not on layers."));
        }
        let channel = effect.channel();
        let replaced = self.find(target, channel);
        let current = self.channel_values(target);
        if let Some(old) = replaced {
            if let Some(a) = self.effects.remove(old) {
                crate::engine::push_bounded(&mut self.events, EffectEvent { id: old, target, effect: a.effect, kind: EffectEventKind::Replaced });
            }
        }
        let start = effect_start(&effect, &current, replaced.is_some(), self.slide_distance(target, &effect));
        let random = match effect {
            DisplayEffect::Earthquake(EarthquakeEffect { random_seed: Some(seed), .. }) => SeededRandom::from_i32(seed),
            _ => SeededRandom::new(self.random.next_u64()),
        };
        let active = ActiveEffect { target, effect, status: EffectStatus::Pending, elapsed_seconds: 0.0, start, random, sequence: self.next_sequence };
        self.next_sequence += 1;
        let id = self.effects.insert(active);
        self.apply(id);
        Ok(id)
    }

    /// Cancels an effect and restores its channel on its target (the .NET `Cancel`); false when it
    /// is not running.
    pub fn cancel(&mut self, id: EffectId) -> bool {
        let Some(a) = self.effects.remove(id) else { return false };
        if let Some(v) = self.values.get_mut(&a.target) {
            v.reset_channel(a.effect.channel());
        }
        crate::engine::push_bounded(&mut self.events, EffectEvent { id, target: a.target, effect: a.effect, kind: EffectEventKind::Cancelled });
        true
    }

    /// Cancels every effect and restores every channel they ran on (the .NET `CancelAll`).
    pub fn cancel_all(&mut self) {
        for id in self.ids() {
            self.cancel(id);
        }
    }

    /// Clears what effects have left on a target (all channels back to the identity), cancelling
    /// any running there. Not in .NET.
    pub fn reset_target(&mut self, target: EffectTarget) {
        for id in self.ids() {
            if self.effects.get(id).is_some_and(|a| a.target == target) {
                self.cancel(id);
            }
        }
        self.values.remove(&target);
    }

    /// Drops everything about a target silently - its effects (no events), its values and its
    /// rectangle - for a view or layer that no longer exists (.NET drops such effects silently).
    pub fn forget_target(&mut self, target: EffectTarget) {
        for id in self.ids() {
            if self.effects.get(id).is_some_and(|a| a.target == target) {
                self.effects.remove(id);
            }
        }
        self.values.remove(&target);
        self.rects.remove(&target);
    }

    /// The running effects, in the order run (the .NET `ActiveEffects`).
    pub fn active_effects(&self) -> Vec<(EffectId, &ActiveEffect)> {
        self.ids().into_iter().filter_map(|id| self.effects.get(id).map(|a| (id, a))).collect()
    }

    /// The ids of the running effects, in the order run.
    pub fn ids(&self) -> Vec<EffectId> {
        let mut ids: Vec<(u64, EffectId)> = self.effects.iter().map(|(id, a)| (a.sequence, id)).collect();
        ids.sort();
        ids.into_iter().map(|(_, id)| id).collect()
    }

    /// A running effect.
    pub fn active_effect(&self, id: EffectId) -> Option<&ActiveEffect> {
        self.effects.get(id)
    }

    /// The status of a RUNNING effect (Pending or Running); `None` once it has finished - its
    /// end comes as an event.
    pub fn status(&self, id: EffectId) -> Option<EffectStatus> {
        self.effects.get(id).map(|a| a.status)
    }

    /// The progress of a running effect, 0..1.
    pub fn progress(&self, id: EffectId) -> Option<f64> {
        self.effects.get(id).map(ActiveEffect::progress)
    }

    /// The running effect on a target's channel.
    pub fn find(&self, target: EffectTarget, channel: EffectChannel) -> Option<EffectId> {
        self.effects.iter().find(|(_, a)| a.target == target && a.effect.channel() == channel).map(|(id, _)| id)
    }

    /// Puts a running effect back under a known id (a developer's own restore). Its channel value
    /// is applied at once from its progress.
    pub fn restore_effect(&mut self, id: EffectId, effect: ActiveEffect) -> Result<(), EngineError> {
        effect.effect.validate()?;
        self.next_sequence = self.next_sequence.max(effect.sequence + 1);
        self.effects.insert_at(id, effect);
        self.apply(id);
        Ok(())
    }

    /// Takes the effect events since the last call, in order.
    pub fn take_events(&mut self) -> Vec<EffectEvent> {
        std::mem::take(&mut self.events)
    }

    /// The channel values of a target (the identity when nothing has run on it).
    pub fn channel_values(&self, target: EffectTarget) -> EffectChannelValues {
        self.values.get(&target).copied().unwrap_or_default()
    }

    /// Sets a target's channel values (a developer's own restore). The identity forgets them.
    pub fn set_channel_values(&mut self, target: EffectTarget, values: EffectChannelValues) {
        if values == EffectChannelValues::IDENTITY {
            self.values.remove(&target);
        } else {
            self.values.insert(target, values);
        }
    }

    /// Every target with values other than the identity.
    pub fn targets_with_values(&self) -> Vec<EffectTarget> {
        self.values.keys().copied().collect()
    }

    /// Tells the manager a target's rectangle in screen pixels: what a slide's default distance
    /// and a wipe's clip are measured on (scene rendering keeps it up to date for its views;
    /// for a layer it is usually the rectangle of the view the layer is seen through).
    pub fn set_target_rect(&mut self, target: EffectTarget, rect: RectangleF) {
        self.rects.insert(target, rect);
    }

    /// A target's rectangle, if known: the one set (or synced from its view), else, for a layer,
    /// the default layer rectangle (the first view's).
    pub fn target_rect(&self, target: EffectTarget) -> Option<RectangleF> {
        match self.rects.get(&target) {
            Some(r) => Some(*r),
            None if matches!(target, EffectTarget::Layer(_)) => self.default_layer_rect,
            None => None,
        }
    }

    /// The rectangle a layer target uses when none was set for it (the first view's; kept by
    /// [`sync_view_rects`](Self::sync_view_rects)).
    pub fn default_layer_rect(&self) -> Option<RectangleF> {
        self.default_layer_rect
    }

    /// Sets the rectangle layer targets use when none was set for them (the next
    /// [`sync_view_rects`](Self::sync_view_rects) replaces it with the first view's).
    pub fn set_default_layer_rect(&mut self, rect: Option<RectangleF>) {
        self.default_layer_rect = rect;
    }

    /// Takes every view's rectangle from its viewport (screen pixels) and the first view's as the
    /// default layer rectangle; forgets the rectangles of views that no longer exist. The engine
    /// calls it when the render size is set, in every step and before every render.
    pub fn sync_view_rects(&mut self, views: &crate::view::ViewManager) {
        let live: Vec<ViewId> = views.view_ids();
        self.rects.retain(|t, _| match t {
            EffectTarget::View(v) => live.contains(v),
            EffectTarget::Layer(_) => true,
        });
        for (id, view) in views.views() {
            self.rects.insert(EffectTarget::View(id), view.viewport().target_rect_px().to_rectangle_f());
        }
        self.default_layer_rect = views.first_view().and_then(|id| views.view(id)).map(|v| v.viewport().target_rect_px().to_rectangle_f());
    }

    /// The manager's own generator (earthquakes without a seed draw their seeds from it).
    pub fn random(&self) -> SeededRandom {
        self.random
    }

    /// Sets the manager's own generator.
    pub fn set_random(&mut self, random: SeededRandom) {
        self.random = random;
    }

    /// What the effects on a target do now.
    pub fn target_effect_state(&self, target: EffectTarget) -> EffectState {
        match self.values.get(&target) {
            None => EffectState::IDENTITY,
            Some(v) => v.to_state(self.target_rect(target)),
        }
    }

    /// What the effects on a view do now (scene rendering reads it).
    pub fn view_effect_state(&self, view: ViewId) -> EffectState {
        self.target_effect_state(EffectTarget::View(view))
    }

    /// What the effects on a layer do now (scene rendering reads it).
    pub fn layer_effect_state(&self, layer: LayerId) -> EffectState {
        self.target_effect_state(EffectTarget::Layer(layer))
    }

    /// Advances every running effect by `delta_seconds` (NaN, infinite or negative count as 0),
    /// applies the values and finishes the effects that reached their end.
    pub fn advance(&mut self, delta_seconds: f64) {
        let delta = if delta_seconds.is_finite() && delta_seconds > 0.0 { delta_seconds } else { 0.0 };
        for id in self.ids() {
            let Some(a) = self.effects.get_mut(id) else { continue };
            a.status = EffectStatus::Running;
            a.elapsed_seconds += delta;
            let done = a.progress() >= 1.0;
            self.apply(id);
            if done {
                if let Some(a) = self.effects.remove(id) {
                    if let (DisplayEffect::Earthquake(_), Some(v)) = (a.effect, self.values.get_mut(&a.target)) {
                        v.shake_px = Vector2::ZERO;
                    }
                    crate::engine::push_bounded(&mut self.events, EffectEvent { id, target: a.target, effect: a.effect, kind: EffectEventKind::Completed });
                }
            }
        }
        self.values.retain(|_, v| *v != EffectChannelValues::IDENTITY);
    }

    fn slide_distance(&self, target: EffectTarget, effect: &DisplayEffect) -> Vector2 {
        if let DisplayEffect::SlideIn(s) | DisplayEffect::SlideOut(s) = effect {
            if let Some(d) = s.distance_px {
                return Vector2::new(d, d);
            }
            match self.target_rect(target) {
                Some(r) => return Vector2::new(r.width, r.height),
                None => {
                    crate::logging::warn_once(
                        "effects-slide-without-rect",
                        "A slide effect ran on a target whose rectangle is not known and that has no distance: it does not move. Call EffectsManager::set_target_rect or give the slide a distance.",
                    );
                }
            }
        }
        Vector2::ZERO
    }

    /// Writes an effect's value at its current progress into its target's channel.
    fn apply(&mut self, id: EffectId) {
        let Some(a) = self.effects.get_mut(id) else { return };
        let progress = a.progress() as f32;
        let t = ease(a.effect.easing(), a.progress()) as f32;
        let values = self.values.entry(a.target).or_default();
        match a.start {
            EffectStart::Opacity { from, to } => values.opacity = lerp(from, to, t).clamp(0.0, 1.0),
            EffectStart::Offset { from, to } => {
                values.slide_offset_px = from.lerp(to, t);
                values.shake_px = Vector2::ZERO;
            }
            EffectStart::Reveal { from, to } => values.reveal = lerp_rect(from, to, t),
            EffectStart::Zoom { from, to } => values.zoom = lerp(from, to, t),
            EffectStart::Shake => {
                if let DisplayEffect::Earthquake(e) = a.effect {
                    let magnitude = if e.decay { e.intensity_px * (1.0 - progress) } else { e.intensity_px };
                    values.shake_px = if magnitude > 0.0 && progress < 1.0 {
                        Vector2::new(a.random.range(-magnitude, magnitude), a.random.range(-magnitude, magnitude))
                    } else {
                        Vector2::ZERO
                    };
                }
            }
        }
    }
}

/// Exact at both ends (`a + (b - a) * 1` is not always `b` in floating point): an effect that
/// finished leaves exactly its end value.
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    if t >= 1.0 {
        b
    } else if t <= 0.0 {
        a
    } else {
        a + (b - a) * t
    }
}

fn lerp_rect(a: RectangleF, b: RectangleF, t: f32) -> RectangleF {
    let l = lerp(a.left(), b.left(), t);
    let top = lerp(a.top(), b.top(), t);
    let r = lerp(a.right(), b.right(), t);
    let bottom = lerp(a.bottom(), b.bottom(), t);
    RectangleF::from_ltrb(l, top, r.max(l), bottom.max(top))
}

/// A zero-size strip at the edge of the unit square where a direction STARTS (`at_end` false) or
/// ENDS (`at_end` true); the centre point for `None`; a corner point for the diagonals.
fn empty_edge(direction: EffectDirection, at_end: bool) -> RectangleF {
    let v = if at_end { direction.vector() } else { -direction.vector() };
    let coordinate = |c: f32| if c > 0.0 { 1.0 } else if c < 0.0 { 0.0 } else { 0.5 };
    let (x, y) = (coordinate(v.x), coordinate(v.y));
    match direction {
        EffectDirection::FromLeftToRight | EffectDirection::FromRightToLeft => RectangleF::new(x, 0.0, 0.0, 1.0),
        EffectDirection::FromTopToBottom | EffectDirection::FromBottomToTop => RectangleF::new(0.0, y, 1.0, 0.0),
        _ => RectangleF::new(x, y, 0.0, 0.0),
    }
}

/// Where a new effect travels: from the value a replaced effect reached (`replacing`), else
/// from the identity's opposite (a fade-in from 0, a slide-in from off-target, a fill from
/// nothing); zooms always start from the current factor.
fn effect_start(effect: &DisplayEffect, current: &EffectChannelValues, replacing: bool, slide_distance: Vector2) -> EffectStart {
    let whole = EffectChannelValues::IDENTITY.reveal;
    match effect {
        DisplayEffect::FadeIn(_) => EffectStart::Opacity { from: if replacing { current.opacity } else { 0.0 }, to: 1.0 },
        DisplayEffect::FadeOut(_) => EffectStart::Opacity { from: if replacing { current.opacity } else { 1.0 }, to: 0.0 },
        DisplayEffect::SlideIn(s) => EffectStart::Offset {
            from: if replacing { current.slide_offset_px } else { -(s.direction.vector() * slide_distance) },
            to: Vector2::ZERO,
        },
        DisplayEffect::SlideOut(s) => EffectStart::Offset {
            from: if replacing { current.slide_offset_px } else { Vector2::ZERO },
            to: s.direction.vector() * slide_distance,
        },
        DisplayEffect::Fill(w) => EffectStart::Reveal { from: if replacing { current.reveal } else { empty_edge(w.direction, false) }, to: whole },
        DisplayEffect::Erase(w) => EffectStart::Reveal { from: if replacing { current.reveal } else { whole }, to: empty_edge(w.direction, true) },
        DisplayEffect::ZoomIn(z) | DisplayEffect::ZoomOut(z) => EffectStart::Zoom { from: current.zoom, to: z.target_zoom },
        DisplayEffect::Earthquake(_) => EffectStart::Shake,
    }
}

/// Advances every running effect by one frame (the engine calls it).
pub fn frame_step(m: &mut Managers, ctx: &CycleContext) {
    m.effects.advance(ctx.delta_seconds);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::handle::Handle;

    fn view(i: u32) -> EffectTarget {
        EffectTarget::View(Handle::from_parts(i, 0))
    }

    fn layer(i: u32) -> EffectTarget {
        EffectTarget::Layer(Handle::from_parts(i, 0))
    }

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn nothing_running_is_the_identity() {
        let m = EffectsManager::new();
        assert_eq!(m.view_effect_state(Handle::from_parts(0, 0)), EffectState::IDENTITY);
        assert_eq!(m.layer_effect_state(Handle::from_parts(0, 0)), EffectState::default());
        assert!(m.active_effects().is_empty());
    }

    #[test]
    fn defaults_match_dotnet() {
        assert_eq!(DisplayEffect::fade_in(0.4).easing(), EasingKind::Linear);
        assert_eq!(DisplayEffect::slide_in(EffectDirection::FromLeftToRight, 1.0).easing(), EasingKind::EaseOutCubic);
        assert_eq!(DisplayEffect::slide_out(EffectDirection::FromLeftToRight, 1.0).easing(), EasingKind::EaseInCubic);
        assert_eq!(DisplayEffect::fill(EffectDirection::None, 1.0).easing(), EasingKind::Linear);
        match DisplayEffect::earthquake(1.0) {
            DisplayEffect::Earthquake(e) => assert_eq!((e.intensity_px, e.decay, e.random_seed), (8.0, true, None)),
            _ => unreachable!(),
        }
        assert_eq!(DisplayEffect::erase(EffectDirection::None, 1.0).channel(), EffectChannel::Reveal);
        assert_eq!(DisplayEffect::earthquake(1.0).channel(), EffectChannel::Transform);
        assert_eq!(DisplayEffect::zoom_in(2.0, 1.0).channel(), EffectChannel::Zoom);
    }

    #[test]
    fn fade_in_runs_from_zero_to_one_and_completes() {
        let mut m = EffectsManager::new();
        let id = m.run(view(0), DisplayEffect::fade_in(1.0)).unwrap();
        assert_eq!(m.status(id), Some(EffectStatus::Pending));
        assert_eq!(m.target_effect_state(view(0)).opacity, 0.0, "the start value shows at once");
        m.advance(0.25);
        assert_eq!(m.status(id), Some(EffectStatus::Running));
        assert!(close(m.target_effect_state(view(0)).opacity, 0.25));
        assert!(close(m.progress(id).unwrap() as f32, 0.25));
        m.advance(1.0);
        assert_eq!(m.status(id), None);
        assert_eq!(m.target_effect_state(view(0)), EffectState::IDENTITY);
        let events = m.take_events();
        assert_eq!(events.len(), 1);
        assert_eq!((events[0].id, events[0].kind), (id, EffectEventKind::Completed));
    }

    #[test]
    fn a_completed_fade_out_leaves_the_target_transparent() {
        let mut m = EffectsManager::new();
        m.run(layer(3), DisplayEffect::fade_out_with(0.5, EasingKind::EaseInQuad)).unwrap();
        m.advance(0.25);
        assert!(close(m.target_effect_state(layer(3)).opacity, 0.75));
        m.advance(0.25);
        assert_eq!(m.target_effect_state(layer(3)).opacity, 0.0);
        assert!(m.active_effects().is_empty());
        m.reset_target(layer(3));
        assert_eq!(m.target_effect_state(layer(3)), EffectState::IDENTITY);
    }

    #[test]
    fn a_second_effect_on_the_channel_replaces_without_restoring() {
        let mut m = EffectsManager::new();
        let out = m.run(view(1), DisplayEffect::fade_out(1.0)).unwrap();
        m.advance(0.5);
        let back = m.run(view(1), DisplayEffect::fade_in(1.0)).unwrap();
        assert!(m.status(out).is_none());
        assert!(close(m.target_effect_state(view(1)).opacity, 0.5), "continues from the reached value");
        m.advance(0.5);
        assert!(close(m.target_effect_state(view(1)).opacity, 0.75));
        let kinds: Vec<_> = m.take_events().iter().map(|e| (e.id, e.kind)).collect();
        assert_eq!(kinds, [(out, EffectEventKind::Replaced)]);
        assert_eq!(m.status(back), Some(EffectStatus::Running));
    }

    #[test]
    fn different_channels_run_together() {
        let mut m = EffectsManager::new();
        m.set_target_rect(view(0), RectangleF::new(0.0, 0.0, 100.0, 50.0));
        m.run(view(0), DisplayEffect::fade_in(1.0)).unwrap();
        m.run(view(0), DisplayEffect::fill(EffectDirection::FromLeftToRight, 1.0)).unwrap();
        m.run(view(0), DisplayEffect::zoom_in(2.0, 1.0)).unwrap();
        assert_eq!(m.active_effects().len(), 3);
        m.advance(0.5);
        let s = m.view_effect_state(Handle::from_parts(0, 0));
        assert!(close(s.opacity, 0.5));
        assert!(close(s.zoom, 1.5));
        let clip = s.clip.unwrap();
        assert!(close(clip.x, 0.0) && close(clip.width, 50.0) && close(clip.height, 50.0));
    }

    #[test]
    fn cancel_restores_the_channel() {
        let mut m = EffectsManager::new();
        m.run(view(0), DisplayEffect::fade_in(1.0)).unwrap();
        let zoom = m.run(view(0), DisplayEffect::zoom_out(0.5, 1.0)).unwrap();
        m.advance(0.5);
        assert!(m.cancel(zoom));
        assert!(!m.cancel(zoom));
        let s = m.target_effect_state(view(0));
        assert_eq!(s.zoom, 1.0);
        assert!(close(s.opacity, 0.5), "other channels keep going");
        m.cancel_all();
        assert_eq!(m.target_effect_state(view(0)), EffectState::IDENTITY);
        let kinds: Vec<_> = m.take_events().iter().map(|e| e.kind).collect();
        assert_eq!(kinds, [EffectEventKind::Cancelled, EffectEventKind::Cancelled]);
    }

    #[test]
    fn view_only_effects_are_refused_on_layers_and_bad_settings_fail() {
        let mut m = EffectsManager::new();
        assert!(m.run(layer(0), DisplayEffect::zoom_in(2.0, 1.0)).is_err());
        assert!(m.run(layer(0), DisplayEffect::earthquake(1.0)).is_err());
        assert!(m.run(view(0), DisplayEffect::fade_in(-1.0)).is_err());
        assert!(m.run(view(0), DisplayEffect::fade_in(f64::NAN)).is_err());
        assert!(m.run(view(0), DisplayEffect::zoom_in(0.0, 1.0)).is_err());
        assert!(m.run(view(0), DisplayEffect::zoom_in(f32::INFINITY, 1.0)).is_err());
        assert!(m.run(view(0), DisplayEffect::earthquake_with(1.0, -1.0, true, None)).is_err());
        let mut slide = DisplayEffect::slide_in(EffectDirection::FromLeftToRight, 1.0);
        if let DisplayEffect::SlideIn(s) = &mut slide {
            s.distance_px = Some(f32::NAN);
        }
        assert!(m.run(view(0), slide).is_err());
        assert!(m.active_effects().is_empty());
        assert!(m.take_events().is_empty());
    }

    #[test]
    fn a_zero_duration_effect_completes_on_the_next_frame_at_its_end_value() {
        let mut m = EffectsManager::new();
        m.run(view(0), DisplayEffect::fade_out(0.0)).unwrap();
        assert_eq!(m.target_effect_state(view(0)).opacity, 0.0);
        m.advance(0.0);
        assert!(m.active_effects().is_empty());
        assert_eq!(m.take_events()[0].kind, EffectEventKind::Completed);
    }

    #[test]
    fn bad_deltas_do_not_advance() {
        let mut m = EffectsManager::new();
        let id = m.run(view(0), DisplayEffect::fade_in(1.0)).unwrap();
        for d in [f64::NAN, f64::INFINITY, -1.0] {
            m.advance(d);
        }
        assert_eq!(m.progress(id), Some(0.0));
    }

    #[test]
    fn slides_travel_the_target_size_or_their_own_distance() {
        let mut m = EffectsManager::new();
        m.set_target_rect(view(0), RectangleF::new(0.0, 0.0, 200.0, 100.0));
        m.run(view(0), DisplayEffect::slide_in_with(EffectDirection::FromLeftToRight, 1.0, EasingKind::Linear)).unwrap();
        assert_eq!(m.target_effect_state(view(0)).offset_px, Vector2::new(-200.0, 0.0));
        m.advance(0.5);
        assert_eq!(m.target_effect_state(view(0)).offset_px, Vector2::new(-100.0, 0.0));
        m.advance(0.5);
        assert_eq!(m.target_effect_state(view(0)).offset_px, Vector2::ZERO);

        let mut out = DisplayEffect::slide_out_with(EffectDirection::FromBottomRightToTopLeft, 1.0, EasingKind::Linear);
        if let DisplayEffect::SlideOut(s) = &mut out {
            s.distance_px = Some(30.0);
        }
        m.run(layer(1), out).unwrap();
        m.advance(1.0);
        assert_eq!(m.target_effect_state(layer(1)).offset_px, Vector2::new(-30.0, -30.0), "stays slid out");

        // Without a rectangle or a distance a slide does not move.
        m.run(view(9), DisplayEffect::slide_in(EffectDirection::FromTopToBottom, 1.0)).unwrap();
        assert_eq!(m.target_effect_state(view(9)).offset_px, Vector2::ZERO);
    }

    #[test]
    fn wipes_clip_from_their_edge() {
        let rect = RectangleF::new(10.0, 20.0, 100.0, 100.0);
        let cases = [
            (DisplayEffect::fill(EffectDirection::FromRightToLeft, 1.0), RectangleF::new(85.0, 20.0, 25.0, 100.0)),
            (DisplayEffect::fill(EffectDirection::FromTopToBottom, 1.0), RectangleF::new(10.0, 20.0, 100.0, 25.0)),
            (DisplayEffect::erase(EffectDirection::FromLeftToRight, 1.0), RectangleF::new(35.0, 20.0, 75.0, 100.0)),
            (DisplayEffect::erase(EffectDirection::FromBottomToTop, 1.0), RectangleF::new(10.0, 20.0, 100.0, 75.0)),
            (DisplayEffect::fill(EffectDirection::FromTopLeftToBottomRight, 1.0), RectangleF::new(10.0, 20.0, 25.0, 25.0)),
            (DisplayEffect::fill(EffectDirection::None, 1.0), RectangleF::new(47.5, 57.5, 25.0, 25.0)),
            (DisplayEffect::erase(EffectDirection::None, 1.0), RectangleF::new(22.5, 32.5, 75.0, 75.0)),
        ];
        for (effect, expected) in cases {
            let mut m = EffectsManager::new();
            m.set_target_rect(view(0), rect);
            m.run(view(0), effect).unwrap();
            m.advance(0.25);
            let clip = m.target_effect_state(view(0)).clip.unwrap();
            assert!(
                close(clip.x, expected.x) && close(clip.y, expected.y) && close(clip.width, expected.width) && close(clip.height, expected.height),
                "{effect:?}: {clip:?}"
            );
        }
        // A finished erase leaves an empty clip; a finished fill leaves none.
        let mut m = EffectsManager::new();
        m.set_target_rect(view(0), rect);
        m.run(view(0), DisplayEffect::erase(EffectDirection::FromLeftToRight, 1.0)).unwrap();
        m.advance(1.0);
        assert!(m.target_effect_state(view(0)).clip.unwrap().is_empty());
        m.run(view(0), DisplayEffect::fill(EffectDirection::FromLeftToRight, 1.0)).unwrap();
        m.advance(1.0);
        assert!(m.target_effect_state(view(0)).clip.is_none());
        // An unknown rectangle gives no clip.
        let mut m = EffectsManager::new();
        m.run(layer(0), DisplayEffect::erase(EffectDirection::FromLeftToRight, 1.0)).unwrap();
        m.advance(0.5);
        assert!(m.target_effect_state(layer(0)).clip.is_none());
        assert!(close(m.channel_values(layer(0)).reveal.x, 0.5));
    }

    #[test]
    fn earthquake_shakes_within_its_intensity_decays_and_ends_still() {
        let mut m = EffectsManager::new();
        m.run(view(0), DisplayEffect::earthquake_with(1.0, 10.0, true, Some(4))).unwrap();
        let mut seen_motion = false;
        for i in 1..10 {
            m.advance(0.1);
            let s = m.target_effect_state(view(0)).shake_px;
            let limit = 10.0 * (1.0 - i as f32 * 0.1) + 1e-3;
            assert!(s.x.abs() <= limit && s.y.abs() <= limit, "{i}: {s:?}");
            seen_motion |= s != Vector2::ZERO;
        }
        assert!(seen_motion);
        m.advance(0.2);
        assert_eq!(m.target_effect_state(view(0)).shake_px, Vector2::ZERO);
        assert_eq!(m.take_events().last().unwrap().kind, EffectEventKind::Completed);
    }

    #[test]
    fn a_seeded_earthquake_repeats_exactly() {
        let run = || {
            let mut m = EffectsManager::new();
            m.run(view(0), DisplayEffect::earthquake_with(1.0, 8.0, false, Some(77))).unwrap();
            (0..5).map(|_| {
                m.advance(0.1);
                m.target_effect_state(view(0)).shake_px
            }).collect::<Vec<_>>()
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn an_earthquake_replacing_a_slide_keeps_the_offset_reached() {
        let mut m = EffectsManager::new();
        m.set_target_rect(view(0), RectangleF::new(0.0, 0.0, 100.0, 100.0));
        m.run(view(0), DisplayEffect::slide_in_with(EffectDirection::FromLeftToRight, 1.0, EasingKind::Linear)).unwrap();
        m.advance(0.5);
        m.run(view(0), DisplayEffect::earthquake(0.5)).unwrap();
        m.advance(0.1);
        assert_eq!(m.target_effect_state(view(0)).offset_px, Vector2::new(-50.0, 0.0));
    }

    #[test]
    fn forget_target_drops_silently() {
        let mut m = EffectsManager::new();
        m.set_target_rect(view(2), RectangleF::new(0.0, 0.0, 1.0, 1.0));
        m.run(view(2), DisplayEffect::fade_out(1.0)).unwrap();
        m.forget_target(view(2));
        assert!(m.active_effects().is_empty());
        assert!(m.take_events().is_empty());
        assert!(m.target_rect(view(2)).is_none());
        assert_eq!(m.target_effect_state(view(2)), EffectState::IDENTITY);
    }

    #[test]
    fn frame_step_advances_by_the_frame_delta() {
        let mut managers = Managers::default();
        let v: ViewId = Handle::from_parts(0, 0);
        managers.effects.run(EffectTarget::View(v), DisplayEffect::fade_in(1.0)).unwrap();
        frame_step(&mut managers, &CycleContext { delta_seconds: 0.5, time: 0.5, frame_number: 1, step: None });
        assert!(close(managers.effects.view_effect_state(v).opacity, 0.5));
    }

    #[test]
    fn public_api_round_trip_restores_effects_and_values() {
        let mut m = EffectsManager::new();
        m.set_target_rect(view(0), RectangleF::new(0.0, 0.0, 640.0, 360.0));
        m.run(view(0), DisplayEffect::fade_out(2.0)).unwrap();
        m.run(view(0), DisplayEffect::erase(EffectDirection::FromTopToBottom, 1.0)).unwrap();
        m.run(view(0), DisplayEffect::earthquake(3.0)).unwrap();
        m.run(layer(5), DisplayEffect::fade_out(0.1)).unwrap();
        m.advance(0.5);
        m.take_events();
        // Read everything ...
        let effects: Vec<(EffectId, ActiveEffect)> = m.active_effects().into_iter().map(|(id, a)| (id, a.clone())).collect();
        let values: Vec<(EffectTarget, EffectChannelValues)> = m.targets_with_values().into_iter().map(|t| (t, m.channel_values(t))).collect();
        let rect = m.target_rect(view(0)).unwrap();
        // ... and set it on a fresh manager.
        let mut r = EffectsManager::new();
        r.set_random(m.random());
        r.set_target_rect(view(0), rect);
        for (t, v) in &values {
            r.set_channel_values(*t, *v);
        }
        for (id, a) in &effects {
            r.restore_effect(*id, a.clone()).unwrap();
        }
        // The earthquake's shake is re-drawn on restore; compare what does not depend on it.
        for (id, _) in &effects {
            assert_eq!(r.active_effect(*id), m.active_effect(*id).map(|a| {
                let mut b = a.clone();
                b.random = r.active_effect(*id).unwrap().random;
                b
            }).as_ref());
        }
        m.advance(0.25);
        r.advance(0.25);
        assert_eq!(r.target_effect_state(layer(5)), m.target_effect_state(layer(5)));
        let (a, b) = (m.target_effect_state(view(0)), r.target_effect_state(view(0)));
        assert_eq!((a.opacity, a.clip, a.zoom, a.offset_px), (b.opacity, b.clip, b.zoom, b.offset_px));
        assert_eq!(m.ids(), r.ids());
        r.set_channel_values(view(7), EffectChannelValues::IDENTITY);
        assert!(!r.targets_with_values().contains(&view(7)));
    }

    #[test]
    fn interpolation_lands_exactly_on_its_end_values() {
        // In f32, -731.2715 + (0.6948675 - -731.2715) * 1.0 is 0.69488525, not 0.6948675.
        let (from, to) = (-731.271_5_f32, 0.694_867_5_f32);
        assert_ne!(from + (to - from) * 1.0, to, "the plain form misses");
        assert_eq!(lerp(from, to, 1.0), to);
        assert_eq!(lerp(from, to, 0.0), from);
        let (a, b) = (Vector2::new(from, 1e7), Vector2::new(to, -3.3));
        assert_eq!(a.lerp(b, 1.0), b);
        assert_eq!(a.lerp(b, 0.0), a);
    }
}

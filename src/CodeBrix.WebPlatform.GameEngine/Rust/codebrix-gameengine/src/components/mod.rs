//! Splash and HUD components: [`SplashOverlay`] and [`HealthBar`] (the .NET components of the
//! same names) - common game furniture so that it is not rebuilt per game.
//!
//! - A [`SplashOverlay`] covers a view with a picture (fitted, aspect kept) that FADES IN, HOLDS
//!   and FADES OUT (0.45 s, 3 s, 0.45 s by default), then leaves the manager. Its moments are
//!   EVENTS ([`ComponentEvent::SplashHolding`] - the place to load content behind it - and
//!   [`ComponentEvent::SplashCompleted`] - the place to start music and show the title). With
//!   `wait_for_hold_work`, the hold also waits for [`SplashOverlay::complete_hold_work`]: THE
//!   HOLD ENDS WHEN THE HOLD TIME AND THAT WORK ARE BOTH FINISHED, whichever is later.
//! - A [`HealthBar`] is a world-space bar on a layer - a track and a fill - centred above a
//!   sprite, a fixed world point, or a point a closure gives once per frame, sitting
//!   [`HealthBar::DEFAULT_GAP_PX`] above it. Threshold colours are opt-in.
//!
//! The components advance on the frame ([`frame_step`]), which does not run while the engine is
//! paused, so a splash's hold is pause-safe. Splashes are drawn by [`ComponentManager::draw_view`]
//! (scene rendering calls it after a view's layers; a game without scenes calls it with its own
//! rectangle); bars by scene rendering through [`LayerDrawContributor`], or by
//! [`ComponentManager::draw_health_bar`].
//!
//! SPRITE ANCHORS: a bar on a sprite is positioned from the sprite's world bounds, given by a
//! resolver - by default [`SpriteManager::visual_bounds_world`], read every frame by
//! [`frame_step`]; a game may set its own with [`ComponentManager::set_sprite_bounds_resolver`],
//! or set none and place bars itself with [`HealthBar::set_sprite_bounds`]. When the resolver
//! reports the sprite gone, the bar removes itself (as .NET's disposes itself with its sprite).
//!
//! NOT CHECKED against the .NET engine: the health bar's default size
//! and colours.
//!
//! SAVING (the engine keeps no save of its own): every component's state is readable and settable.

use std::fmt;

use crate::draw::{DrawImageFit, DrawImageLibrary, DrawList, FrameResolver, ImageOptions, ImageRegion, LayerDrawContext, LayerDrawContributor, RectangleOptions};
use crate::engine::{CycleContext, Managers};
use crate::error::EngineError;
use crate::handle::HandleArena;
use crate::ids::{ComponentId, ComponentMarker, FrameRef, LayerId, RenderTargetId, SpriteId, ViewId};
use crate::math::{Color, Point, RectangleF, Size, Transform2D, Vector2};
use crate::sprite::SpriteManager;

/// Where a splash is in its life (the .NET `SplashPhase`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SplashPhase {
    /// Made, not advanced yet.
    #[default]
    Hidden,
    /// Fading in.
    FadingIn,
    /// Fully shown.
    Holding,
    /// Fading out.
    FadingOut,
    /// Done (it leaves the manager).
    Completed,
}

/// A splash's picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SplashImage {
    /// A picture the game resolved (an image-library entry).
    Region(ImageRegion),
    /// A tilesheet frame.
    Frame(FrameRef),
    /// A render target's picture.
    Target(RenderTargetId),
}

/// The settings of a splash (the .NET `TryCreate` defaults).
#[derive(Clone, Debug, PartialEq)]
pub struct SplashOptions {
    /// Seconds of fading in (0.45).
    pub fade_in_seconds: f64,
    /// Seconds of holding (3).
    pub hold_seconds: f64,
    /// Seconds of fading out (0.45).
    pub fade_out_seconds: f64,
    /// Whether the hold also waits for [`SplashOverlay::complete_hold_work`] (the .NET
    /// `onHoldingAsync` work).
    pub wait_for_hold_work: bool,
    /// A colour behind the picture over the whole view (transparent). Not in .NET.
    pub background: Color,
    /// The game's name for it (the .NET nickname).
    pub name: Option<String>,
}

impl Default for SplashOptions {
    fn default() -> Self {
        SplashOptions { fade_in_seconds: 0.45, hold_seconds: 3.0, fade_out_seconds: 0.45, wait_for_hold_work: false, background: Color::TRANSPARENT, name: None }
    }
}

fn validate_duration(what: &str, seconds: f64) -> Result<(), EngineError> {
    if seconds.is_finite() && seconds >= 0.0 {
        Ok(())
    } else {
        Err(EngineError::invalid(format!("A splash's {what} must be a finite number of seconds, 0 or more, not {seconds}.")))
    }
}

/// A view-sized splash (the .NET `SplashOverlay`).
#[derive(Clone, Debug, PartialEq)]
pub struct SplashOverlay {
    /// The view it covers.
    pub view: ViewId,
    /// The picture.
    pub image: SplashImage,
    /// The picture's size to fit by, or `None` to let the renderer fit the picture's own size.
    pub image_size: Option<crate::math::SizeF>,
    /// A colour behind the picture.
    pub background: Color,
    /// The game's name for it.
    pub name: Option<String>,
    /// Whether the hold waits for the game's work.
    pub wait_for_hold_work: bool,
    /// Whether that work is still running (set when the hold starts with `wait_for_hold_work`).
    pub hold_work_pending: bool,
    /// The phase.
    pub phase: SplashPhase,
    /// Seconds spent in the phase.
    pub phase_elapsed_seconds: f64,
    fade_in_seconds: f64,
    hold_seconds: f64,
    fade_out_seconds: f64,
}

impl SplashOverlay {
    /// A splash; fails for a duration that is negative or not finite (the .NET
    /// `ArgumentOutOfRangeException`).
    pub fn new(view: ViewId, image: SplashImage, options: SplashOptions) -> Result<SplashOverlay, EngineError> {
        validate_duration("fade-in", options.fade_in_seconds)?;
        validate_duration("hold", options.hold_seconds)?;
        validate_duration("fade-out", options.fade_out_seconds)?;
        Ok(SplashOverlay {
            view,
            image,
            image_size: None,
            background: options.background,
            name: options.name,
            wait_for_hold_work: options.wait_for_hold_work,
            hold_work_pending: false,
            phase: SplashPhase::Hidden,
            phase_elapsed_seconds: 0.0,
            fade_in_seconds: options.fade_in_seconds,
            hold_seconds: options.hold_seconds,
            fade_out_seconds: options.fade_out_seconds,
        })
    }

    /// Seconds of fading in.
    pub fn fade_in_seconds(&self) -> f64 {
        self.fade_in_seconds
    }

    /// Seconds of holding.
    pub fn hold_seconds(&self) -> f64 {
        self.hold_seconds
    }

    /// Seconds of fading out.
    pub fn fade_out_seconds(&self) -> f64 {
        self.fade_out_seconds
    }

    /// Sets the three durations (validated).
    pub fn set_durations(&mut self, fade_in_seconds: f64, hold_seconds: f64, fade_out_seconds: f64) -> Result<(), EngineError> {
        validate_duration("fade-in", fade_in_seconds)?;
        validate_duration("hold", hold_seconds)?;
        validate_duration("fade-out", fade_out_seconds)?;
        self.fade_in_seconds = fade_in_seconds;
        self.hold_seconds = hold_seconds;
        self.fade_out_seconds = fade_out_seconds;
        Ok(())
    }

    /// Tells the splash the game's hold work is done.
    pub fn complete_hold_work(&mut self) {
        self.hold_work_pending = false;
    }

    /// Its opacity now, 0..1.
    pub fn alpha(&self) -> f32 {
        let fraction = |elapsed: f64, total: f64| if total <= 0.0 { 1.0 } else { (elapsed / total).clamp(0.0, 1.0) as f32 };
        match self.phase {
            SplashPhase::Hidden | SplashPhase::Completed => 0.0,
            SplashPhase::FadingIn => fraction(self.phase_elapsed_seconds, self.fade_in_seconds),
            SplashPhase::Holding => 1.0,
            SplashPhase::FadingOut => 1.0 - fraction(self.phase_elapsed_seconds, self.fade_out_seconds),
        }
    }

    /// Advances by `delta_seconds` (NaN, infinite or negative count as 0) and returns the phases
    /// entered, in order. Zero-length phases pass in the same call.
    pub fn update(&mut self, delta_seconds: f64) -> Vec<SplashPhase> {
        let mut left = if delta_seconds.is_finite() && delta_seconds > 0.0 { delta_seconds } else { 0.0 };
        let mut entered = Vec::new();
        loop {
            let (length, next) = match self.phase {
                SplashPhase::Hidden => {
                    self.enter(SplashPhase::FadingIn, &mut entered);
                    continue;
                }
                SplashPhase::FadingIn => (self.fade_in_seconds, SplashPhase::Holding),
                SplashPhase::Holding => (self.hold_seconds, SplashPhase::FadingOut),
                SplashPhase::FadingOut => (self.fade_out_seconds, SplashPhase::Completed),
                SplashPhase::Completed => return entered,
            };
            let needed = (length - self.phase_elapsed_seconds).max(0.0);
            if left < needed {
                self.phase_elapsed_seconds += left;
                return entered;
            }
            if self.phase == SplashPhase::Holding && self.hold_work_pending {
                self.phase_elapsed_seconds = length;
                return entered;
            }
            left -= needed;
            self.enter(next, &mut entered);
        }
    }

    fn enter(&mut self, phase: SplashPhase, entered: &mut Vec<SplashPhase>) {
        self.phase = phase;
        self.phase_elapsed_seconds = 0.0;
        if phase == SplashPhase::Holding && self.wait_for_hold_work {
            self.hold_work_pending = true;
        }
        entered.push(phase);
    }

    /// Draws it over a rectangle (the view's, in screen pixels): the background, then the
    /// picture fitted inside, at its alpha.
    pub fn draw(&self, rect: RectangleF, out: &mut DrawList) {
        let alpha = self.alpha();
        if alpha <= 0.0 || rect.is_empty() {
            return;
        }
        if self.background.a > 0 {
            out.rectangle_rect(rect, self.background, RectangleOptions { alpha, ..RectangleOptions::default() });
        }
        // Fitted by the renderer (Contain keeps the picture's aspect), unless the game gave the
        // size to fit by.
        let c = rect.center();
        let (w, h, fit) = match self.image_size {
            Some(size) => {
                let f = crate::draw::fitted_size(DrawImageFit::Contain, rect.width, rect.height, size);
                (f.width, f.height, DrawImageFit::Stretch)
            }
            None => (rect.width, rect.height, DrawImageFit::Contain),
        };
        let options = ImageOptions { alpha, fit, ..ImageOptions::default() };
        match self.image {
            SplashImage::Region(r) => out.image_region(r, c.x, c.y, w, h, options),
            SplashImage::Frame(f) => out.image_frame(f, c.x, c.y, w, h, options),
            SplashImage::Target(t) => out.image_target(t, c.x, c.y, w, h, options),
        };
    }
}

/// The closure a health bar reads its anchor from, once per frame.
pub type AnchorProvider = Box<dyn FnMut() -> Vector2>;

/// What a health bar is anchored to.
pub enum HealthBarAnchor {
    /// A sprite: the bar sits above its world bounds (the .NET sprite constructors).
    Sprite(SpriteId),
    /// A fixed world-pixel point: the top-centre of what the bar labels.
    Point(Vector2),
    /// A closure giving that point, read once per frame (keep it cheap).
    Provider(AnchorProvider),
}

impl fmt::Debug for HealthBarAnchor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HealthBarAnchor::Sprite(s) => f.debug_tuple("Sprite").field(s).finish(),
            HealthBarAnchor::Point(p) => f.debug_tuple("Point").field(p).finish(),
            HealthBarAnchor::Provider(_) => f.write_str("Provider(..)"),
        }
    }
}

/// A world-space bar (the .NET `HealthBar`): a track and a fill, centred above its anchor.
#[derive(Debug)]
pub struct HealthBar {
    /// The layer it is drawn on (world pixels of that layer).
    pub layer: LayerId,
    anchor: HealthBarAnchor,
    /// The resolved anchor point in world pixels (the top-centre of what it labels; the .NET
    /// `AnchorPx`).
    pub anchor_px: Vector2,
    value: f32,
    max_value: f32,
    bar_size: Size,
    /// A move of the bar in pixels from its place (the .NET `OffsetPx`).
    pub offset_px: Point,
    /// The fill colour.
    pub fill_color: Color,
    /// The track's background colour.
    pub track_background_color: Color,
    /// The track's border colour.
    pub track_border_color: Color,
    /// The track border's width in pixels (inside the track).
    pub border_width: f32,
    /// The fill colour at or below the warning fraction (with threshold colours on).
    pub warning_color: Color,
    /// The fill colour at or below the critical fraction (with threshold colours on).
    pub critical_color: Color,
    warning_fraction: f32,
    critical_fraction: f32,
    /// Whether the fill takes the warning / critical colours (off by default).
    pub use_threshold_colors: bool,
    /// Whether it is drawn.
    pub visible: bool,
    /// The game's name for it.
    pub name: Option<String>,
}

impl HealthBar {
    /// The gap between the bar and the top of what it labels (the .NET `DefaultGapPx`).
    pub const DEFAULT_GAP_PX: f32 = 6.0;
    /// The default size. Not taken from .NET.
    pub const DEFAULT_SIZE: Size = Size::new(48, 6);

    /// A bar on a layer with an anchor (the .NET constructors: a sprite, a point, a provider).
    /// Fails when `max_value` is not finite and above zero, or the size is smaller than 3 x 3.
    /// A provider is read once here.
    pub fn new(layer: LayerId, anchor: HealthBarAnchor, max_value: f32, size: Option<Size>, offset_px: Option<Point>) -> Result<HealthBar, EngineError> {
        validate_max(max_value)?;
        let size = size.unwrap_or(Self::DEFAULT_SIZE);
        validate_size(size)?;
        let mut bar = HealthBar {
            layer,
            anchor,
            anchor_px: Vector2::ZERO,
            value: max_value,
            max_value,
            bar_size: size,
            offset_px: offset_px.unwrap_or_default(),
            fill_color: Color::rgb(76, 217, 100),
            track_background_color: Color::from_argb(0xC020_2020),
            track_border_color: Color::rgb(230, 230, 230),
            border_width: 1.0,
            warning_color: Color::rgb(255, 204, 0),
            critical_color: Color::rgb(255, 59, 48),
            warning_fraction: 0.5,
            critical_fraction: 0.25,
            use_threshold_colors: false,
            visible: true,
            name: None,
        };
        if let HealthBarAnchor::Point(p) = bar.anchor {
            bar.anchor_px = p;
        }
        bar.refresh_position();
        Ok(bar)
    }

    /// The anchor.
    pub fn anchor(&self) -> &HealthBarAnchor {
        &self.anchor
    }

    /// The sprite it follows (`None` for an anchored bar; the .NET `Target`).
    pub fn target(&self) -> Option<SpriteId> {
        match self.anchor {
            HealthBarAnchor::Sprite(s) => Some(s),
            _ => None,
        }
    }

    /// Whether a closure gives its anchor (the .NET `HasAnchorProvider`).
    pub fn has_anchor_provider(&self) -> bool {
        matches!(self.anchor, HealthBarAnchor::Provider(_))
    }

    /// Moves a point-anchored bar (the .NET `SetAnchor`); drops a provider. Fails on a sprite bar.
    pub fn set_anchor(&mut self, point: Vector2) -> Result<&mut HealthBar, EngineError> {
        if self.target().is_some() {
            return Err(EngineError::InvalidState("A health bar on a sprite follows the sprite; it cannot be given an anchor point.".to_string()));
        }
        self.anchor = HealthBarAnchor::Point(point);
        self.anchor_px = point;
        Ok(self)
    }

    /// Changes what the bar is anchored to (any kind). Not in .NET.
    pub fn set_anchor_kind(&mut self, anchor: HealthBarAnchor) {
        if let HealthBarAnchor::Point(p) = anchor {
            self.anchor_px = p;
        }
        self.anchor = anchor;
        self.refresh_position();
    }

    /// Places a sprite bar from the sprite's world bounds: the anchor is their top-centre.
    pub fn set_sprite_bounds(&mut self, bounds_world: RectangleF) {
        self.anchor_px = Vector2::new(bounds_world.center().x, bounds_world.top());
    }

    /// Reads the provider again (the .NET `RefreshPosition`); nothing for other anchors.
    pub fn refresh_position(&mut self) {
        if let HealthBarAnchor::Provider(p) = &mut self.anchor {
            let point = p();
            if point.is_finite() {
                self.anchor_px = point;
            }
        }
    }

    /// The value, 0 ..= max.
    pub fn value(&self) -> f32 {
        self.value
    }

    /// Sets the value, clamped to 0 ..= max (NaN as 0) (the .NET `SetValue`).
    pub fn set_value(&mut self, value: f32) -> &mut HealthBar {
        self.value = if value.is_nan() { 0.0 } else { value.clamp(0.0, self.max_value) };
        self
    }

    /// The largest value.
    pub fn max_value(&self) -> f32 {
        self.max_value
    }

    /// Sets the largest value (finite, above zero); the value is clamped to it.
    pub fn set_max_value(&mut self, max_value: f32) -> Result<(), EngineError> {
        validate_max(max_value)?;
        self.max_value = max_value;
        self.value = self.value.min(max_value);
        Ok(())
    }

    /// value / max, 0..1 (the .NET `Fraction`).
    pub fn fraction(&self) -> f32 {
        (self.value / self.max_value).clamp(0.0, 1.0)
    }

    /// The bar's size (the .NET `BarSize`).
    pub fn bar_size(&self) -> Size {
        self.bar_size
    }

    /// Sets the bar's size (at least 3 x 3).
    pub fn set_bar_size(&mut self, size: Size) -> Result<(), EngineError> {
        validate_size(size)?;
        self.bar_size = size;
        Ok(())
    }

    /// Sets the fill colour (the .NET `SetFillColor`).
    pub fn set_fill_color(&mut self, color: Color) -> &mut HealthBar {
        self.fill_color = color;
        self
    }

    /// Sets the track colours (the .NET `SetTrackColors`).
    pub fn set_track_colors(&mut self, background: Color, border: Color) -> &mut HealthBar {
        self.track_background_color = background;
        self.track_border_color = border;
        self
    }

    /// Sets the threshold colours AND turns them on (the .NET `SetThresholdColors`).
    pub fn set_threshold_colors(&mut self, warning: Color, critical: Color) -> &mut HealthBar {
        self.warning_color = warning;
        self.critical_color = critical;
        self.use_threshold_colors = true;
        self
    }

    /// The warning fraction (0.5).
    pub fn warning_fraction(&self) -> f32 {
        self.warning_fraction
    }

    /// The critical fraction (0.25).
    pub fn critical_fraction(&self) -> f32 {
        self.critical_fraction
    }

    /// Sets the thresholds (the .NET `SetThresholds`): each 0..1, critical not above warning.
    pub fn set_thresholds(&mut self, warning_fraction: f32, critical_fraction: f32) -> Result<&mut HealthBar, EngineError> {
        let ok = |v: f32| v.is_finite() && (0.0..=1.0).contains(&v);
        if !ok(warning_fraction) || !ok(critical_fraction) || critical_fraction > warning_fraction {
            return Err(EngineError::invalid(format!(
                "Health-bar thresholds must be 0..1 with critical ({critical_fraction}) not above warning ({warning_fraction})."
            )));
        }
        self.warning_fraction = warning_fraction;
        self.critical_fraction = critical_fraction;
        Ok(self)
    }

    /// Shows it (the .NET `Show`).
    pub fn show(&mut self) -> &mut HealthBar {
        self.visible = true;
        self
    }

    /// Hides it (the .NET `Hide`).
    pub fn hide(&mut self) -> &mut HealthBar {
        self.visible = false;
        self
    }

    /// The fill colour now (the threshold colour when those are on and the fraction is low).
    pub fn current_fill_color(&self) -> Color {
        let f = self.fraction();
        if self.use_threshold_colors && f <= self.critical_fraction {
            self.critical_color
        } else if self.use_threshold_colors && f <= self.warning_fraction {
            self.warning_color
        } else {
            self.fill_color
        }
    }

    /// The track's rectangle in world pixels (the .NET `TrackBoundsWorld`): centred on the
    /// anchor, its bottom the gap above it, moved by the offset.
    pub fn track_bounds_world(&self) -> RectangleF {
        let (w, h) = (self.bar_size.width as f32, self.bar_size.height as f32);
        RectangleF::new(
            self.anchor_px.x - w / 2.0 + self.offset_px.x as f32,
            self.anchor_px.y - Self::DEFAULT_GAP_PX - h + self.offset_px.y as f32,
            w,
            h,
        )
    }

    /// The fill's rectangle in world pixels (the .NET `FillBoundsWorld`): inside the border,
    /// from the left, `fraction` of the width.
    pub fn fill_bounds_world(&self) -> RectangleF {
        let track = self.track_bounds_world();
        let inset = self.border_width.clamp(0.0, (track.height / 2.0 - 0.5).max(0.0));
        let inner = track.inflate(-inset, -inset);
        RectangleF::new(inner.x, inner.y, inner.width * self.fraction(), inner.height)
    }

    /// Draws it into a list in world pixels (push the layer's transform first, or use
    /// [`ComponentManager::draw_health_bar`]).
    pub fn draw(&self, out: &mut DrawList) {
        if !self.visible {
            return;
        }
        let border = self.border_width.max(0.0);
        out.rectangle_rect(
            self.track_bounds_world(),
            self.track_background_color,
            RectangleOptions { stroke: self.track_border_color, stroke_width: border, ..RectangleOptions::default() },
        );
        let fill = self.fill_bounds_world();
        if fill.width > 0.0 {
            out.rectangle_rect(fill, self.current_fill_color(), RectangleOptions::default());
        }
    }
}

fn validate_max(max_value: f32) -> Result<(), EngineError> {
    if max_value.is_finite() && max_value > 0.0 {
        Ok(())
    } else {
        Err(EngineError::invalid(format!("A health bar's max value must be finite and above zero, not {max_value}.")))
    }
}

fn validate_size(size: Size) -> Result<(), EngineError> {
    if size.width >= 3 && size.height >= 3 {
        Ok(())
    } else {
        Err(EngineError::invalid(format!("A health bar must be at least 3 x 3 pixels to draw, not {} x {}.", size.width, size.height)))
    }
}

/// One component, as the manager holds it.
#[derive(Debug)]
pub enum Component {
    /// A splash.
    Splash(SplashOverlay),
    /// A health bar.
    HealthBar(HealthBar),
}

/// A component event, drained with [`ComponentManager::take_events`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComponentEvent {
    /// A splash started holding (the .NET `onHolding`): load content behind it now.
    SplashHolding(ComponentId),
    /// A splash finished and left the manager (the .NET `onSplashCompleted`).
    SplashCompleted(ComponentId),
    /// A sprite bar's sprite is gone and the bar removed itself.
    HealthBarRemoved(ComponentId),
}

/// Gives the world bounds of a sprite (`None` when it no longer exists).
pub type SpriteBoundsResolver = fn(&SpriteManager, SpriteId) -> Option<RectangleF>;

/// The splash overlays and health bars of the engine (`Managers::components`).
#[derive(Debug)]
pub struct ComponentManager {
    components: HandleArena<Component, ComponentMarker>,
    order: Vec<ComponentId>,
    events: Vec<ComponentEvent>,
    sprite_bounds: Option<SpriteBoundsResolver>,
}

impl Default for ComponentManager {
    fn default() -> Self {
        ComponentManager {
            components: HandleArena::default(),
            order: Vec::new(),
            events: Vec::new(),
            sprite_bounds: Some(SpriteManager::visual_bounds_world),
        }
    }
}

impl ComponentManager {
    /// No components; sprite bars are placed through [`SpriteManager::visual_bounds_world`].
    pub fn new() -> ComponentManager {
        ComponentManager::default()
    }

    /// Adds a splash.
    pub fn add_splash(&mut self, splash: SplashOverlay) -> ComponentId {
        self.push(Component::Splash(splash))
    }

    /// Makes a splash from an image-library picture (the .NET `SplashOverlay.TryCreate`): `None`,
    /// with a warning logged, when the library has no such picture - so a game can start without
    /// a splash. Fails for a bad duration.
    pub fn try_create_splash(&mut self, images: &DrawImageLibrary, asset_key: &str, frame_name: Option<&str>, view: ViewId, options: SplashOptions) -> Result<Option<ComponentId>, EngineError> {
        let Some(region) = images.get(asset_key, frame_name) else {
            crate::logging::warn(&format!("The splash picture \"{asset_key}\" is not in the image library; the game starts without a splash."));
            return Ok(None);
        };
        let splash = SplashOverlay::new(view, SplashImage::Region(region), options)?;
        Ok(Some(self.add_splash(splash)))
    }

    /// Adds a health bar.
    pub fn add_health_bar(&mut self, bar: HealthBar) -> ComponentId {
        self.push(Component::HealthBar(bar))
    }

    fn push(&mut self, component: Component) -> ComponentId {
        let id = self.components.insert(component);
        self.order.push(id);
        id
    }

    /// Puts a component back under a known id (a developer's own restore); it is ordered last.
    pub fn insert_at(&mut self, id: ComponentId, component: Component) {
        self.components.insert_at(id, component);
        self.order.retain(|c| *c != id);
        self.order.push(id);
    }

    /// Removes a component.
    pub fn remove(&mut self, id: ComponentId) -> Option<Component> {
        self.order.retain(|c| *c != id);
        self.components.remove(id)
    }

    /// A component.
    pub fn component(&self, id: ComponentId) -> Option<&Component> {
        self.components.get(id)
    }

    /// Every component, in the order added.
    pub fn ids(&self) -> Vec<ComponentId> {
        self.order.clone()
    }

    /// A splash.
    pub fn splash(&self, id: ComponentId) -> Option<&SplashOverlay> {
        match self.components.get(id) {
            Some(Component::Splash(s)) => Some(s),
            _ => None,
        }
    }

    /// A splash, for changing.
    pub fn splash_mut(&mut self, id: ComponentId) -> Option<&mut SplashOverlay> {
        match self.components.get_mut(id) {
            Some(Component::Splash(s)) => Some(s),
            _ => None,
        }
    }

    /// A health bar.
    pub fn health_bar(&self, id: ComponentId) -> Option<&HealthBar> {
        match self.components.get(id) {
            Some(Component::HealthBar(b)) => Some(b),
            _ => None,
        }
    }

    /// A health bar, for changing.
    pub fn health_bar_mut(&mut self, id: ComponentId) -> Option<&mut HealthBar> {
        match self.components.get_mut(id) {
            Some(Component::HealthBar(b)) => Some(b),
            _ => None,
        }
    }

    /// Sets how sprite bars find their sprites' world bounds (the default is
    /// [`SpriteManager::visual_bounds_world`]; `None`: the game places them with
    /// [`HealthBar::set_sprite_bounds`]).
    pub fn set_sprite_bounds_resolver(&mut self, resolver: Option<SpriteBoundsResolver>) {
        self.sprite_bounds = resolver;
    }

    /// The sprite-bounds resolver.
    pub fn sprite_bounds_resolver(&self) -> Option<SpriteBoundsResolver> {
        self.sprite_bounds
    }

    /// Takes the component events since the last call.
    pub fn take_events(&mut self) -> Vec<ComponentEvent> {
        std::mem::take(&mut self.events)
    }

    /// Advances splashes by `delta_seconds` (finished ones leave) and reads bar providers.
    pub fn update(&mut self, delta_seconds: f64) {
        for id in self.order.clone() {
            match self.components.get_mut(id) {
                Some(Component::Splash(s)) => {
                    for phase in s.update(delta_seconds) {
                        match phase {
                            SplashPhase::Holding => crate::engine::push_bounded(&mut self.events, ComponentEvent::SplashHolding(id)),
                            SplashPhase::Completed => {
                                self.remove(id);
                                crate::engine::push_bounded(&mut self.events, ComponentEvent::SplashCompleted(id));
                            }
                            _ => {}
                        }
                    }
                }
                Some(Component::HealthBar(b)) => b.refresh_position(),
                None => {}
            }
        }
    }

    /// Places sprite bars through the resolver; a bar whose sprite is gone removes itself. Does
    /// nothing without a resolver.
    pub fn update_sprite_anchors(&mut self, sprites: &SpriteManager) {
        let Some(resolve) = self.sprite_bounds else { return };
        for id in self.order.clone() {
            let Some(Component::HealthBar(b)) = self.components.get_mut(id) else { continue };
            let Some(sprite) = b.target() else { continue };
            match resolve(sprites, sprite) {
                Some(bounds) => b.set_sprite_bounds(bounds),
                None => {
                    self.remove(id);
                    crate::engine::push_bounded(&mut self.events, ComponentEvent::HealthBarRemoved(id));
                }
            }
        }
    }

    /// Draws the splashes of a view over its rectangle (screen pixels), in the order added.
    pub fn draw_view(&self, view: ViewId, view_rect: RectangleF, out: &mut DrawList) {
        for id in &self.order {
            if let Some(Component::Splash(s)) = self.components.get(*id) {
                if s.view == view {
                    s.draw(view_rect, out);
                }
            }
        }
    }

    /// Draws one health bar through a transform (world pixels to the list's).
    pub fn draw_health_bar(&self, id: ComponentId, world_to_screen: Transform2D, out: &mut DrawList) {
        if let Some(b) = self.health_bar(id) {
            out.push_transform(world_to_screen);
            b.draw(out);
            out.pop_transform();
        }
    }
}

impl LayerDrawContributor for ComponentManager {
    fn draw_layer(&self, ctx: &LayerDrawContext, frames: &dyn FrameResolver, out: &mut DrawList) {
        let _ = frames;
        let bars: Vec<&HealthBar> = self
            .order
            .iter()
            .filter_map(|id| match self.components.get(*id) {
                Some(Component::HealthBar(b)) if b.layer == ctx.layer && b.visible && b.track_bounds_world().intersects(ctx.visible_world) => Some(b),
                _ => None,
            })
            .collect();
        if bars.is_empty() {
            return;
        }
        out.push_transform(ctx.world_to_screen);
        for b in bars {
            b.draw(out);
        }
        out.pop_transform();
    }
}

/// Advances splashes and places bars, once per frame (the engine calls it).
pub fn frame_step(m: &mut Managers, ctx: &CycleContext) {
    m.components.update(ctx.delta_seconds);
    m.components.update_sprite_anchors(&m.sprites);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::draw::{DrawCommand, NoFrames};
    use crate::handle::Handle;
    use crate::ids::{SceneId, TextureId};

    fn view() -> ViewId {
        Handle::from_parts(0, 0)
    }

    fn layer() -> LayerId {
        Handle::from_parts(1, 0)
    }

    fn picture() -> SplashImage {
        SplashImage::Region(ImageRegion::new(TextureId(1), RectangleF::new(0.0, 0.0, 200.0, 100.0)))
    }

    #[test]
    fn splash_fades_in_holds_fades_out_and_leaves() {
        let mut m = ComponentManager::new();
        let id = m.add_splash(SplashOverlay::new(view(), picture(), SplashOptions::default()).unwrap());
        assert_eq!(m.splash(id).unwrap().phase, SplashPhase::Hidden);
        assert_eq!(m.splash(id).unwrap().alpha(), 0.0);
        m.update(0.225);
        let s = m.splash(id).unwrap();
        assert_eq!(s.phase, SplashPhase::FadingIn);
        assert!((s.alpha() - 0.5).abs() < 1e-5);
        m.update(0.3);
        assert_eq!(m.splash(id).unwrap().phase, SplashPhase::Holding);
        assert_eq!(m.take_events(), [ComponentEvent::SplashHolding(id)]);
        m.update(3.0);
        assert_eq!(m.splash(id).unwrap().phase, SplashPhase::FadingOut);
        m.update(0.5);
        assert!(m.splash(id).is_none());
        assert_eq!(m.take_events(), [ComponentEvent::SplashCompleted(id)]);
    }

    #[test]
    fn the_hold_waits_for_the_work_and_the_time() {
        let options = SplashOptions { fade_in_seconds: 0.0, hold_seconds: 1.0, fade_out_seconds: 0.0, wait_for_hold_work: true, ..SplashOptions::default() };
        let mut s = SplashOverlay::new(view(), picture(), options).unwrap();
        assert_eq!(s.update(0.1), [SplashPhase::FadingIn, SplashPhase::Holding]);
        assert!(s.hold_work_pending);
        s.update(5.0);
        assert_eq!(s.phase, SplashPhase::Holding, "the work is not done");
        s.complete_hold_work();
        assert_eq!(s.update(0.0), [SplashPhase::FadingOut, SplashPhase::Completed]);
        // Work done early: the hold time still counts.
        let mut early = SplashOverlay::new(view(), picture(), SplashOptions { wait_for_hold_work: true, ..SplashOptions::default() }).unwrap();
        early.update(0.5);
        early.complete_hold_work();
        early.update(1.0);
        assert_eq!(early.phase, SplashPhase::Holding);
    }

    #[test]
    fn zero_durations_pass_in_one_update_and_bad_ones_fail() {
        let options = SplashOptions { fade_in_seconds: 0.0, hold_seconds: 0.0, fade_out_seconds: 0.0, ..SplashOptions::default() };
        let mut s = SplashOverlay::new(view(), picture(), options).unwrap();
        assert_eq!(s.update(f64::NAN), [SplashPhase::FadingIn, SplashPhase::Holding, SplashPhase::FadingOut, SplashPhase::Completed]);
        assert!(s.update(1.0).is_empty());
        for bad in [-1.0, f64::NAN, f64::INFINITY] {
            assert!(SplashOverlay::new(view(), picture(), SplashOptions { hold_seconds: bad, ..SplashOptions::default() }).is_err());
            assert!(s.set_durations(0.1, 0.1, bad).is_err());
        }
        s.set_durations(1.0, 2.0, 3.0).unwrap();
        assert_eq!((s.fade_in_seconds(), s.hold_seconds(), s.fade_out_seconds()), (1.0, 2.0, 3.0));
    }

    #[test]
    fn try_create_splash_needs_the_picture() {
        let mut m = ComponentManager::new();
        let mut images = DrawImageLibrary::new();
        assert_eq!(m.try_create_splash(&images, "logo", None, view(), SplashOptions::default()).unwrap(), None);
        images.add_image("logo", None, ImageRegion::new(TextureId(4), RectangleF::new(0.0, 0.0, 64.0, 64.0)));
        let id = m.try_create_splash(&images, "logo", None, view(), SplashOptions::default()).unwrap().unwrap();
        assert!(m.splash(id).is_some());
        assert!(m.try_create_splash(&images, "logo", None, view(), SplashOptions { fade_in_seconds: -1.0, ..SplashOptions::default() }).is_err());
    }

    #[test]
    fn splashes_draw_over_their_view_only() {
        let mut m = ComponentManager::new();
        let s = SplashOverlay::new(view(), picture(), SplashOptions { background: Color::BLACK, ..SplashOptions::default() }).unwrap();
        m.add_splash(s);
        let mut hidden = DrawList::new();
        m.draw_view(view(), RectangleF::new(0.0, 0.0, 640.0, 360.0), &mut hidden);
        assert_eq!(hidden.count(), 0, "not shown before it starts");
        m.update(1.0);
        let mut out = DrawList::new();
        m.draw_view(view(), RectangleF::new(0.0, 0.0, 640.0, 360.0), &mut out);
        assert_eq!(out.count(), 2);
        let DrawCommand::Image(img) = &out.commands()[1] else { panic!() };
        assert_eq!((img.center, img.width, img.height, img.fit), (Vector2::new(320.0, 180.0), 640.0, 360.0, DrawImageFit::Contain));
        let mut other = DrawList::new();
        m.draw_view(Handle::from_parts(5, 0), RectangleF::new(0.0, 0.0, 10.0, 10.0), &mut other);
        assert_eq!(other.count(), 0);
        let mut sized = SplashOverlay::new(view(), picture(), SplashOptions::default()).unwrap();
        sized.image_size = Some(crate::math::SizeF::new(200.0, 100.0));
        sized.update(1.0);
        let mut fitted = DrawList::new();
        sized.draw(RectangleF::new(0.0, 0.0, 640.0, 360.0), &mut fitted);
        let DrawCommand::Image(img) = &fitted.commands()[0] else { panic!() };
        assert_eq!((img.width, img.height), (640.0, 320.0));
    }

    #[test]
    fn health_bar_geometry_value_and_thresholds() {
        let mut bar = HealthBar::new(layer(), HealthBarAnchor::Point(Vector2::new(100.0, 50.0)), 10.0, Some(Size::new(40, 6)), None).unwrap();
        assert_eq!(bar.track_bounds_world(), RectangleF::new(80.0, 38.0, 40.0, 6.0));
        assert_eq!(bar.fraction(), 1.0);
        bar.set_value(2.5);
        assert_eq!(bar.fill_bounds_world(), RectangleF::new(81.0, 39.0, 9.5, 4.0));
        bar.set_value(99.0);
        assert_eq!(bar.value(), 10.0);
        bar.set_value(f32::NAN);
        assert_eq!(bar.value(), 0.0);
        bar.set_value(4.0);
        assert_eq!(bar.current_fill_color(), bar.fill_color, "threshold colours are opt-in");
        bar.set_threshold_colors(Color::YELLOW, Color::RED);
        assert_eq!(bar.current_fill_color(), Color::YELLOW);
        bar.set_value(2.0);
        assert_eq!(bar.current_fill_color(), Color::RED);
        assert!(bar.set_thresholds(0.2, 0.5).is_err());
        assert!(bar.set_thresholds(1.5, 0.1).is_err());
        bar.set_thresholds(0.6, 0.1).unwrap();
        assert_eq!(bar.current_fill_color(), Color::YELLOW);
        bar.offset_px = Point::new(0, -10);
        assert_eq!(bar.track_bounds_world().y, 28.0);
        bar.set_max_value(1.0).unwrap();
        assert_eq!(bar.value(), 1.0);
        assert!(bar.set_max_value(0.0).is_err());
        assert!(bar.set_bar_size(Size::new(2, 9)).is_err());
    }

    #[test]
    fn health_bar_validation() {
        for bad in [0.0, -1.0, f32::NAN, f32::INFINITY] {
            assert!(HealthBar::new(layer(), HealthBarAnchor::Point(Vector2::ZERO), bad, None, None).is_err());
        }
        assert!(HealthBar::new(layer(), HealthBarAnchor::Point(Vector2::ZERO), 1.0, Some(Size::new(2, 2)), None).is_err());
        let bar = HealthBar::new(layer(), HealthBarAnchor::Point(Vector2::ZERO), 1.0, None, None).unwrap();
        assert_eq!(bar.bar_size(), HealthBar::DEFAULT_SIZE);
    }

    #[test]
    fn anchors_point_provider_and_sprite() {
        let mut point = HealthBar::new(layer(), HealthBarAnchor::Point(Vector2::new(1.0, 2.0)), 1.0, None, None).unwrap();
        point.set_anchor(Vector2::new(9.0, 9.0)).unwrap();
        assert_eq!(point.anchor_px, Vector2::new(9.0, 9.0));
        let mut y = 0.0;
        let provider = HealthBar::new(
            layer(),
            HealthBarAnchor::Provider(Box::new(move || {
                y += 10.0;
                Vector2::new(5.0, y)
            })),
            1.0,
            None,
            None,
        )
        .unwrap();
        assert_eq!(provider.anchor_px, Vector2::new(5.0, 10.0), "read once at construction");
        assert!(provider.has_anchor_provider());
        let mut m = ComponentManager::new();
        let pid = m.add_health_bar(provider);
        m.update(0.016);
        assert_eq!(m.health_bar(pid).unwrap().anchor_px.y, 20.0, "and once per frame");
        m.health_bar_mut(pid).unwrap().set_anchor(Vector2::ZERO).unwrap();
        assert!(!m.health_bar(pid).unwrap().has_anchor_provider(), "set_anchor drops the provider");
        let sprite: SpriteId = Handle::from_parts(3, 0);
        let mut on_sprite = HealthBar::new(layer(), HealthBarAnchor::Sprite(sprite), 1.0, None, None).unwrap();
        assert_eq!(on_sprite.target(), Some(sprite));
        assert!(on_sprite.set_anchor(Vector2::ZERO).is_err());
        on_sprite.set_sprite_bounds(RectangleF::new(10.0, 20.0, 30.0, 40.0));
        assert_eq!(on_sprite.anchor_px, Vector2::new(25.0, 20.0));
        on_sprite.set_anchor_kind(HealthBarAnchor::Point(Vector2::new(1.0, 1.0)));
        assert_eq!(on_sprite.target(), None);
        assert!(format!("{:?}", HealthBarAnchor::Provider(Box::new(|| Vector2::ZERO))).contains("Provider"));
    }

    fn resolver_none(_: &SpriteManager, _: SpriteId) -> Option<RectangleF> {
        None
    }

    fn resolver_fixed(_: &SpriteManager, _: SpriteId) -> Option<RectangleF> {
        Some(RectangleF::new(0.0, 100.0, 20.0, 20.0))
    }

    #[test]
    fn sprite_bars_follow_the_resolver_and_leave_with_their_sprite() {
        let mut m = ComponentManager::new();
        let sprite: SpriteId = Handle::from_parts(3, 0);
        let id = m.add_health_bar(HealthBar::new(layer(), HealthBarAnchor::Sprite(sprite), 5.0, None, None).unwrap());
        let sprites = SpriteManager::default();
        assert!(m.sprite_bounds_resolver().is_some(), "the sprite manager's visual bounds by default");
        m.set_sprite_bounds_resolver(None);
        m.update_sprite_anchors(&sprites);
        assert!(m.health_bar(id).is_some(), "no resolver: nothing happens");
        m.set_sprite_bounds_resolver(Some(resolver_fixed));
        assert!(m.sprite_bounds_resolver().is_some());
        m.update_sprite_anchors(&sprites);
        assert_eq!(m.health_bar(id).unwrap().anchor_px, Vector2::new(10.0, 100.0));
        m.set_sprite_bounds_resolver(Some(resolver_none));
        m.update_sprite_anchors(&sprites);
        assert!(m.health_bar(id).is_none());
        assert_eq!(m.take_events(), [ComponentEvent::HealthBarRemoved(id)]);
    }

    #[test]
    fn bars_draw_on_their_layer_through_its_transform() {
        let mut m = ComponentManager::new();
        let mut bar = HealthBar::new(layer(), HealthBarAnchor::Point(Vector2::new(100.0, 50.0)), 10.0, None, None).unwrap();
        bar.set_value(5.0);
        let id = m.add_health_bar(bar);
        m.add_splash(SplashOverlay::new(view(), picture(), SplashOptions::default()).unwrap());
        let ctx = |l: LayerId, visible: RectangleF| LayerDrawContext {
            scene: SceneId::from_parts(0, 0),
            layer: l,
            view: view(),
            world_to_screen: Transform2D::IDENTITY,
            visible_world: visible,
            zoom: 1.0,
            time: 0.0,
            image_index: 0,
            image_offsets: &[Vector2::ZERO],
        };
        let mut out = DrawList::new();
        m.draw_layer(&ctx(layer(), RectangleF::new(0.0, 0.0, 640.0, 360.0)), &NoFrames, &mut out);
        assert_eq!(out.count(), 4, "push, track, fill, pop");
        let mut culled = DrawList::new();
        m.draw_layer(&ctx(layer(), RectangleF::new(1000.0, 1000.0, 10.0, 10.0)), &NoFrames, &mut culled);
        assert_eq!(culled.count(), 0);
        let mut other = DrawList::new();
        m.draw_layer(&ctx(Handle::from_parts(8, 0), RectangleF::new(0.0, 0.0, 640.0, 360.0)), &NoFrames, &mut other);
        assert_eq!(other.count(), 0);
        m.health_bar_mut(id).unwrap().set_value(0.0);
        let mut empty = DrawList::new();
        m.draw_health_bar(id, Transform2D::IDENTITY, &mut empty);
        assert_eq!(empty.count(), 3, "an empty bar draws its track only");
        m.health_bar_mut(id).unwrap().hide();
        let mut hidden = DrawList::new();
        m.draw_layer(&ctx(layer(), RectangleF::new(0.0, 0.0, 640.0, 360.0)), &NoFrames, &mut hidden);
        assert_eq!(hidden.count(), 0);
        assert!(m.splash(id).is_none() && m.health_bar(m.ids()[1]).is_none());
    }

    #[test]
    fn frame_step_advances_components() {
        let mut managers = Managers::default();
        let id = managers.components.add_splash(SplashOverlay::new(view(), picture(), SplashOptions::default()).unwrap());
        frame_step(&mut managers, &CycleContext { delta_seconds: 1.0, time: 1.0, frame_number: 1, step: None });
        assert_eq!(managers.components.splash(id).unwrap().phase, SplashPhase::Holding);
    }

    #[test]
    fn public_api_round_trip_rebuilds_components() {
        let mut m = ComponentManager::new();
        let s = m.add_splash(SplashOverlay::new(view(), picture(), SplashOptions { name: Some("intro".into()), ..SplashOptions::default() }).unwrap());
        let mut bar = HealthBar::new(layer(), HealthBarAnchor::Point(Vector2::new(3.0, 4.0)), 8.0, Some(Size::new(30, 5)), Some(Point::new(1, 2))).unwrap();
        bar.set_value(6.0).set_track_colors(Color::BLACK, Color::WHITE).set_fill_color(Color::GREEN);
        bar.set_thresholds(0.4, 0.2).unwrap();
        bar.name = Some("boss".into());
        let b = m.add_health_bar(bar);
        m.update(1.2);
        m.take_events();
        // Read everything ...
        let splash = m.splash(s).unwrap().clone();
        let src = m.health_bar(b).unwrap();
        let mut copy = HealthBar::new(src.layer, HealthBarAnchor::Point(src.anchor_px), src.max_value(), Some(src.bar_size()), Some(src.offset_px)).unwrap();
        copy.set_value(src.value());
        copy.fill_color = src.fill_color;
        copy.track_background_color = src.track_background_color;
        copy.track_border_color = src.track_border_color;
        copy.border_width = src.border_width;
        copy.warning_color = src.warning_color;
        copy.critical_color = src.critical_color;
        copy.set_thresholds(src.warning_fraction(), src.critical_fraction()).unwrap();
        copy.use_threshold_colors = src.use_threshold_colors;
        copy.visible = src.visible;
        copy.name = src.name.clone();
        // ... and set it into a fresh manager.
        let mut r = ComponentManager::new();
        r.insert_at(s, Component::Splash(splash));
        r.insert_at(b, Component::HealthBar(copy));
        assert_eq!(r.ids(), m.ids());
        assert_eq!(r.splash(s), m.splash(s));
        let (x, y) = (r.health_bar(b).unwrap(), m.health_bar(b).unwrap());
        assert_eq!((x.track_bounds_world(), x.fill_bounds_world(), x.current_fill_color(), x.name.clone()), (y.track_bounds_world(), y.fill_bounds_world(), y.current_fill_color(), y.name.clone()));
        m.update(3.0);
        r.update(3.0);
        assert_eq!(r.splash(s), m.splash(s));
        assert_eq!(r.take_events(), m.take_events());
    }
}

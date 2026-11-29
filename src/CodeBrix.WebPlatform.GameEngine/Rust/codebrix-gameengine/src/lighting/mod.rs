//! Lighting and darkness (the .NET `DirectRadialLight`, `DirectLightLayer`,
//! `DirectDarknessOverlay` and `DirectSceneLayerDarknessOverlay`): two halves, usable together or
//! alone - LIGHTS that ADD glow, and DARKNESS OVERLAYS that take light away and are punched
//! through by REVEAL SOURCES.
//!
//! - A [`RadialLight`] sits on a scene layer at a world-pixel point with a radius, a colour, an
//!   intensity, a soft falloff (hotspot, midpoint) and an optional pause-safe flicker. A
//!   [`LightLayer`] groups the lights of one layer (torches) and reports lights added and removed.
//! - A [`DarknessOverlay`] is either VIEW mode (over a whole view, projected through a layer:
//!   player vision, fog of war) or SCENE-LAYER mode (a world-bounded region that scrolls with its
//!   layer: a dark room, swamp fog). Its reveal sources are plain points, or TRACK a light (or
//!   every light of a light layer, present and future), so the glow and the hole move together.
//!
//! HOW IT IS DRAWN (scene rendering calls [`LightingManager`] as a [`LayerDrawContributor`] after
//! the layer's tiles, sprites and particles, so lights draw over them and darkness over the
//! lights, as .NET's z orders 10,000 and 20,000 give):
//! - Each light is the falloff picture (a white disc with soft alpha, made once per falloff shape
//!   and registered in the texture registry) tinted with the light's colour, drawn with the
//!   light's blend (Additive by default; .NET's torch uses Screen).
//! - Each overlay is composited through a RENDER TARGET (a light map at
//!   `light_map_size`, low resolution, stretched over the overlay's area): the target is cleared
//!   to the darkness level (white mixed toward `darkness_color` by `darkness_opacity`), every
//!   reveal source ADDS a white falloff (fully clear inside `inner_clear_radius_ratio`,
//!   `midpoint_strength` at `midpoint_radius_ratio`, nothing at the radius), and the target is
//!   drawn over the area with the MULTIPLY blend. Until the target exists (before the first
//!   frame step) the overlay draws as a plain dark rectangle.
//! - Commands between `BeginTarget` and `EndTarget` are in the TARGET's pixels: this module
//!   pushes its own transform there and assumes the renderer starts a target with empty transform
//!   and clip stacks (the renderer contract of `crate::draw`, section 5).
//!
//! The textures and targets are made in [`frame_step`] ([`LightingManager::prepare`]), which has
//! the texture registry.
//!
//! NOT CHECKED against the .NET engine: the default values of the
//! falloff ratios, the flicker, the torch colour and the darkness; the look is judged by eye.
//!
//! SAVING (the engine keeps no save of its own): every light, light layer, overlay and reveal source is readable and settable.

use std::collections::BTreeMap;

use crate::draw::{BlendMode, DrawImageFit, DrawList, FrameResolver, ImageOptions, ImageRegion, LayerDrawContext, LayerDrawContributor, RectangleOptions, TextureRegistry};
use crate::engine::{CycleContext, Managers};
use crate::error::EngineError;
use crate::handle::{Handle, HandleArena};
use crate::ids::{LayerId, LightId, LightMarker, RenderTargetId, TextureId, ViewId};
use crate::math::{Color, RectangleF, Size, Transform2D, Vector2};
use crate::particles::SeededRandom;

/// The marker of [`LightLayerId`].
#[derive(Debug)]
pub enum LightLayerMarker {}
/// A light layer of the [`LightingManager`].
pub type LightLayerId = Handle<LightLayerMarker>;

/// The marker of [`DarknessOverlayId`].
#[derive(Debug)]
pub enum DarknessOverlayMarker {}
/// A darkness overlay of the [`LightingManager`].
pub type DarknessOverlayId = Handle<DarknessOverlayMarker>;

/// The marker of [`RevealSourceId`].
#[derive(Debug)]
pub enum RevealSourceMarker {}
/// A reveal source of one darkness overlay.
pub type RevealSourceId = Handle<RevealSourceMarker>;

/// The side, in texels, of a falloff picture.
pub const FALLOFF_TEXTURE_SIZE: u32 = 64;

/// The shape of a soft disc: 1 inside `inner`, `mid_strength` at `mid`, 0 at the edge, with
/// smooth steps between (distances as fractions of the radius).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FalloffProfile {
    /// Fully lit (or fully clear) inside this fraction of the radius.
    pub inner: f32,
    /// The fraction of the radius where the value is `mid_strength`.
    pub mid: f32,
    /// The value at `mid`, 0..1.
    pub mid_strength: f32,
}

impl FalloffProfile {
    /// The value at a distance given as a fraction of the radius (0 at and past 1).
    pub fn value(&self, d: f32) -> f32 {
        let inner = clamp01_or(self.inner, 0.0);
        let mid = clamp01_or(self.mid, 0.5).max(inner);
        let ms = clamp01_or(self.mid_strength, 0.5);
        if !d.is_finite() || d >= 1.0 {
            return 0.0;
        }
        if d <= inner {
            return 1.0;
        }
        if d <= mid {
            let t = if mid > inner { (d - inner) / (mid - inner) } else { 1.0 };
            return lerp(1.0, ms, smooth(t));
        }
        let t = if mid < 1.0 { (d - mid) / (1.0 - mid) } else { 1.0 };
        lerp(ms, 0.0, smooth(t))
    }

    /// The profile rounded to 1/64 steps (falloff pictures are shared between equal keys).
    pub fn key(&self) -> (u8, u8, u8) {
        let q = |v: f32| (clamp01_or(v, 0.0) * 64.0).round() as u8;
        (q(self.inner), q(self.mid), q(self.mid_strength))
    }

    /// The falloff picture: white, with the value as alpha (straight), `size` x `size` RGBA
    /// (`size` cut to 1 ..= [`crate::draw::MAX_TEXTURE_DIMENSION`]).
    pub fn to_rgba(&self, size: u32) -> Vec<u8> {
        let size = size.clamp(1, crate::draw::MAX_TEXTURE_DIMENSION);
        let mut out = Vec::with_capacity(size as usize * size as usize * 4);
        let c = size as f32 / 2.0;
        for y in 0..size {
            for x in 0..size {
                let dx = (x as f32 + 0.5 - c) / c;
                let dy = (y as f32 + 0.5 - c) / c;
                let v = self.value((dx * dx + dy * dy).sqrt());
                out.extend_from_slice(&[255, 255, 255, (v * 255.0).round() as u8]);
            }
        }
        out
    }
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn clamp01_or(v: f32, fallback: f32) -> f32 {
    if v.is_finite() {
        v.clamp(0.0, 1.0)
    } else {
        fallback
    }
}

fn finite_nonneg(v: f32) -> f32 {
    if v.is_finite() {
        v.max(0.0)
    } else {
        0.0
    }
}

/// A radial light (the .NET `DirectRadialLight`). Plain settings are public fields; the fluent
/// setters return the light for chaining.
#[derive(Clone, Debug, PartialEq)]
pub struct RadialLight {
    /// The layer it lights (world pixels of that layer).
    pub layer: LayerId,
    /// Its centre in world pixels.
    pub center_world_px: Vector2,
    /// Its radius in world pixels.
    pub radius_world_px: f32,
    /// Its colour (the alpha scales the intensity).
    pub light_color: Color,
    /// 0..1.
    pub intensity: f32,
    /// How it blends with what is under it (Additive).
    pub blend_mode: BlendMode,
    /// Full brightness inside this fraction of the radius.
    pub hotspot_radius_ratio: f32,
    /// The fraction of the radius where the brightness is `midpoint_intensity_ratio`.
    pub midpoint_radius_ratio: f32,
    /// The brightness at the midpoint, 0..1.
    pub midpoint_intensity_ratio: f32,
    /// Whether it flickers.
    pub flicker_enabled: bool,
    /// How deep the flicker dips, 0..1 (0.2: down to 80 %).
    pub flicker_amount: f32,
    /// How often the flicker picks a new level, per second.
    pub flicker_refresh_hz: f32,
    /// Whether it is drawn (a hidden light still reveals through tracking).
    pub visible: bool,
    /// The light layer it belongs to, if any.
    pub light_layer: Option<LightLayerId>,
    /// The game's name for it (the .NET nickname).
    pub name: Option<String>,
    /// The flicker level the current interval starts from.
    pub flicker_from: f32,
    /// The flicker level the current interval ends at.
    pub flicker_to: f32,
    /// Progress through the current flicker interval, 0..1.
    pub flicker_phase: f32,
    /// Its flicker generator.
    pub random: SeededRandom,
}

impl RadialLight {
    /// A light with the defaults (the .NET constructor `(lightColor, host, sceneLayer,
    /// centerWorldPx, radiusWorldPx, nickname)`).
    pub fn new(light_color: Color, layer: LayerId, center_world_px: Vector2, radius_world_px: f32, name: Option<&str>) -> RadialLight {
        RadialLight {
            layer,
            center_world_px,
            radius_world_px,
            light_color,
            intensity: 1.0,
            blend_mode: BlendMode::Additive,
            hotspot_radius_ratio: 0.15,
            midpoint_radius_ratio: 0.5,
            midpoint_intensity_ratio: 0.45,
            flicker_enabled: false,
            flicker_amount: 0.2,
            flicker_refresh_hz: 10.0,
            visible: true,
            light_layer: None,
            name: name.map(str::to_string),
            flicker_from: 1.0,
            flicker_to: 1.0,
            flicker_phase: 0.0,
            random: SeededRandom::default(),
        }
    }

    /// Moves it (the .NET `MoveTo`).
    pub fn move_to(&mut self, center_world_px: Vector2) -> &mut RadialLight {
        self.center_world_px = center_world_px;
        self
    }

    /// Sets its radius (the .NET `SetRadius`).
    pub fn set_radius(&mut self, radius_world_px: f32) -> &mut RadialLight {
        self.radius_world_px = radius_world_px;
        self
    }

    /// Sets its intensity (the .NET `SetIntensity`).
    pub fn set_intensity(&mut self, intensity: f32) -> &mut RadialLight {
        self.intensity = intensity;
        self
    }

    /// The flicker's level now (1 without flicker).
    pub fn flicker_factor(&self) -> f32 {
        if self.flicker_enabled {
            lerp(self.flicker_from, self.flicker_to, self.flicker_phase.clamp(0.0, 1.0)).clamp(0.0, 1.0)
        } else {
            1.0
        }
    }

    /// The intensity with the flicker applied, 0..1 (the .NET `EffectiveIntensity`).
    pub fn effective_intensity(&self) -> f32 {
        clamp01_or(self.intensity, 0.0) * self.flicker_factor()
    }

    /// Its falloff shape.
    pub fn profile(&self) -> FalloffProfile {
        FalloffProfile { inner: self.hotspot_radius_ratio, mid: self.midpoint_radius_ratio, mid_strength: self.midpoint_intensity_ratio }
    }

    /// Advances the flicker by `delta_seconds`.
    pub fn update(&mut self, delta_seconds: f64) {
        if !self.flicker_enabled {
            return;
        }
        let hz = finite_nonneg(self.flicker_refresh_hz);
        let dt = if delta_seconds.is_finite() && delta_seconds > 0.0 { delta_seconds as f32 } else { 0.0 };
        if hz <= 0.0 || dt <= 0.0 {
            return;
        }
        self.flicker_phase += dt * hz;
        if self.flicker_phase >= 1.0 {
            // A long frame jumps to a fresh interval instead of churning through the missed ones.
            self.flicker_phase = self.flicker_phase.fract();
            let amount = clamp01_or(self.flicker_amount, 0.0);
            self.flicker_from = self.flicker_to;
            self.flicker_to = 1.0 - amount * self.random.next_f32();
        }
    }
}

/// A group of lights on one layer (the .NET `DirectLightLayer`).
#[derive(Clone, Debug, PartialEq)]
pub struct LightLayer {
    /// The layer.
    pub layer: LayerId,
    /// The game's name for it.
    pub name: Option<String>,
    lights: Vec<LightId>,
}

impl LightLayer {
    /// Its lights, in the order added (the .NET `Lights`).
    pub fn lights(&self) -> &[LightId] {
        &self.lights
    }
}

/// How a tracked light carves its hole (the .NET `TrackLight` arguments).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrackOptions {
    /// The hole's radius as a multiple of the light's (1).
    pub radius_scale: f32,
    /// The hole's strength as a multiple of the light's intensity (1).
    pub intensity_scale: f32,
    /// Whether the hole follows the light's (flickering) intensity (true), or stays at
    /// `intensity_scale`.
    pub track_intensity: bool,
}

impl Default for TrackOptions {
    fn default() -> Self {
        TrackOptions { radius_scale: 1.0, intensity_scale: 1.0, track_intensity: true }
    }
}

/// A light a reveal source follows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrackedLight {
    /// The light.
    pub light: LightId,
    /// How it carves.
    pub options: TrackOptions,
    /// Whether it was added by tracking a whole light layer.
    pub from_light_layer: bool,
}

/// A hole in a darkness overlay (the .NET `RevealSource`).
#[derive(Clone, Debug, PartialEq)]
pub struct RevealSource {
    /// Its centre in world pixels (kept in step with a tracked light).
    pub center_world_px: Vector2,
    /// Its radius in world pixels (kept in step with a tracked light).
    pub radius_world_px: f32,
    /// How clear it makes the darkness, 0..1 (kept in step with a tracked light).
    pub strength: f32,
    /// The game's name for it.
    pub name: Option<String>,
    /// The light it follows, if any.
    pub tracked: Option<TrackedLight>,
}

/// Where a darkness overlay lies.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DarknessMode {
    /// Over a whole view, projected through a layer (the .NET `DirectDarknessOverlay`).
    View {
        /// The view.
        view: ViewId,
        /// The layer whose world pixels the reveal sources are in; the overlay draws with it.
        projection_layer: LayerId,
    },
    /// A world-bounded region of a layer (the .NET `DirectSceneLayerDarknessOverlay`).
    SceneLayer {
        /// The layer.
        layer: LayerId,
        /// The dark region in world pixels (the .NET `DarknessWorldBounds`).
        world_bounds: RectangleF,
    },
}

/// A darkness overlay. Plain settings are public fields.
#[derive(Clone, Debug, PartialEq)]
pub struct DarknessOverlay {
    /// Where it lies.
    pub mode: DarknessMode,
    /// The colour of the dark (black).
    pub darkness_color: Color,
    /// How dark, 0 (none) .. 255 (fully the darkness colour) - the .NET byte form.
    pub darkness_opacity: u8,
    /// Holes are fully clear inside this fraction of their radius.
    pub inner_clear_radius_ratio: f32,
    /// The fraction of the radius where a hole's clearness is `midpoint_strength`.
    pub midpoint_radius_ratio: f32,
    /// A hole's clearness at the midpoint, 0..1.
    pub midpoint_strength: f32,
    /// Whether it is drawn.
    pub visible: bool,
    /// The light map's size in texels (low is fine: it is soft). Not in .NET.
    pub light_map_size: Size,
    /// Orders overlays drawn at the same place (lower first).
    pub z_order: i32,
    /// The game's name for it.
    pub name: Option<String>,
    /// The order it was made in (kept by the manager).
    pub sequence: u64,
    sources: HandleArena<RevealSource, RevealSourceMarker>,
    source_order: Vec<RevealSourceId>,
    tracked_light_layers: Vec<(LightLayerId, TrackOptions)>,
    render_target: Option<RenderTargetId>,
    render_target_size: Size,
}

impl DarknessOverlay {
    /// The default light-map size.
    pub const DEFAULT_LIGHT_MAP_SIZE: Size = Size::new(320, 180);

    /// An overlay with the defaults.
    pub fn new(mode: DarknessMode, name: Option<&str>) -> DarknessOverlay {
        DarknessOverlay {
            mode,
            darkness_color: Color::BLACK,
            darkness_opacity: 220,
            inner_clear_radius_ratio: 0.25,
            midpoint_radius_ratio: 0.6,
            midpoint_strength: 0.5,
            visible: true,
            light_map_size: Self::DEFAULT_LIGHT_MAP_SIZE,
            z_order: 0,
            name: name.map(str::to_string),
            sequence: 0,
            sources: HandleArena::new(),
            source_order: Vec::new(),
            tracked_light_layers: Vec::new(),
            render_target: None,
            render_target_size: Size::new(0, 0),
        }
    }

    /// Sets the darkness colour (the .NET `SetDarknessColor`).
    pub fn set_darkness_color(&mut self, color: Color) -> &mut DarknessOverlay {
        self.darkness_color = color;
        self
    }

    /// Sets the darkness (the .NET `SetDarknessOpacity`, 0..255).
    pub fn set_darkness_opacity(&mut self, opacity: u8) -> &mut DarknessOverlay {
        self.darkness_opacity = opacity;
        self
    }

    /// Sets the inner clear ratio (the .NET `SetInnerClearRadiusRatio`).
    pub fn set_inner_clear_radius_ratio(&mut self, ratio: f32) -> &mut DarknessOverlay {
        self.inner_clear_radius_ratio = ratio;
        self
    }

    /// Sets the midpoint ratio (the .NET `SetMidpointRadiusRatio`).
    pub fn set_midpoint_radius_ratio(&mut self, ratio: f32) -> &mut DarknessOverlay {
        self.midpoint_radius_ratio = ratio;
        self
    }

    /// Sets the midpoint strength (the .NET `SetMidpointStrength`).
    pub fn set_midpoint_strength(&mut self, strength: f32) -> &mut DarknessOverlay {
        self.midpoint_strength = strength;
        self
    }

    /// Sets the dark region of a scene-layer overlay (the .NET `SetDarknessWorldBounds`); fails on
    /// a view overlay.
    pub fn set_darkness_world_bounds(&mut self, bounds: RectangleF) -> Result<&mut DarknessOverlay, EngineError> {
        match &mut self.mode {
            DarknessMode::SceneLayer { world_bounds, .. } => {
                *world_bounds = bounds;
                Ok(self)
            }
            DarknessMode::View { .. } => Err(EngineError::InvalidState("A view darkness overlay has no world bounds.".to_string())),
        }
    }

    /// The layer the overlay belongs to (the projection layer of a view overlay).
    pub fn layer(&self) -> LayerId {
        match self.mode {
            DarknessMode::View { projection_layer, .. } => projection_layer,
            DarknessMode::SceneLayer { layer, .. } => layer,
        }
    }

    /// The falloff of its holes.
    pub fn profile(&self) -> FalloffProfile {
        FalloffProfile { inner: self.inner_clear_radius_ratio, mid: self.midpoint_radius_ratio, mid_strength: self.midpoint_strength }
    }

    /// The colour the light map is cleared to: white moved toward the darkness colour by the
    /// opacity (opaque).
    pub fn base_color(&self) -> Color {
        Color::WHITE.lerp(self.darkness_color.with_alpha(255), self.darkness_opacity as f32 / 255.0)
    }

    /// Adds a plain hole (the .NET `AddRevealSource`).
    pub fn add_reveal_source(&mut self, center_world_px: Vector2, radius_world_px: f32, name: Option<&str>) -> RevealSourceId {
        self.push_source(RevealSource { center_world_px, radius_world_px, strength: 1.0, name: name.map(str::to_string), tracked: None })
    }

    fn push_source(&mut self, source: RevealSource) -> RevealSourceId {
        let id = self.sources.insert(source);
        self.source_order.push(id);
        id
    }

    /// Puts a source back under a known id (a developer's own restore); it is ordered last.
    pub fn insert_reveal_source_at(&mut self, id: RevealSourceId, source: RevealSource) {
        self.sources.insert_at(id, source);
        self.source_order.retain(|s| *s != id);
        self.source_order.push(id);
    }

    /// Removes a hole (the .NET `RemoveRevealSource`); true when it existed.
    pub fn remove_reveal_source(&mut self, id: RevealSourceId) -> bool {
        self.source_order.retain(|s| *s != id);
        self.sources.remove(id).is_some()
    }

    /// Removes every hole and stops tracking every light layer (the .NET `ClearRevealSources`).
    pub fn clear_reveal_sources(&mut self) {
        self.sources.clear();
        self.source_order.clear();
        self.tracked_light_layers.clear();
    }

    /// A hole.
    pub fn reveal_source(&self, id: RevealSourceId) -> Option<&RevealSource> {
        self.sources.get(id)
    }

    /// A hole, for changing (move a plain one).
    pub fn reveal_source_mut(&mut self, id: RevealSourceId) -> Option<&mut RevealSource> {
        self.sources.get_mut(id)
    }

    /// The holes, in the order added (the .NET `RevealSources`).
    pub fn reveal_source_ids(&self) -> Vec<RevealSourceId> {
        self.source_order.clone()
    }

    /// The hole that tracks a light.
    pub fn source_tracking(&self, light: LightId) -> Option<RevealSourceId> {
        self.source_order.iter().copied().find(|id| self.sources.get(*id).and_then(|s| s.tracked).is_some_and(|t| t.light == light))
    }

    /// The light layers whose lights are all tracked, with their options.
    pub fn tracked_light_layers(&self) -> &[(LightLayerId, TrackOptions)] {
        &self.tracked_light_layers
    }

    /// Sets the tracked light layers (a developer's own restore; their lights get holes at the
    /// next frame step).
    pub fn set_tracked_light_layers(&mut self, layers: Vec<(LightLayerId, TrackOptions)>) {
        self.tracked_light_layers = layers;
    }

    /// The light map, once the frame step has made it.
    pub fn render_target(&self) -> Option<RenderTargetId> {
        self.render_target
    }
}

/// A lighting event, drained with [`LightingManager::take_events`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LightingEvent {
    /// A light was added to a light layer (the .NET `LightAdded`).
    LightAdded {
        /// The light layer.
        light_layer: LightLayerId,
        /// The light.
        light: LightId,
    },
    /// A light of a light layer is being removed (the .NET `LightRemoving`).
    LightRemoving {
        /// The light layer.
        light_layer: LightLayerId,
        /// The light.
        light: LightId,
    },
}

/// The lights and darkness overlays of the engine (`Managers::lighting`).
#[derive(Debug, Default)]
pub struct LightingManager {
    lights: HandleArena<RadialLight, LightMarker>,
    light_order: Vec<LightId>,
    light_layers: HandleArena<LightLayer, LightLayerMarker>,
    overlays: HandleArena<DarknessOverlay, DarknessOverlayMarker>,
    falloff_textures: BTreeMap<(u8, u8, u8), TextureId>,
    targets_to_release: Vec<RenderTargetId>,
    events: Vec<LightingEvent>,
    next_seed: u64,
    next_sequence: u64,
}

impl LightingManager {
    /// The default torch colour (warm). Not taken from .NET.
    pub const DEFAULT_TORCH_COLOR: Color = Color::rgb(255, 190, 120);

    /// No lights.
    pub fn new() -> LightingManager {
        LightingManager::default()
    }

    // ----- lights -----

    /// Adds a light (the .NET `new DirectRadialLight(color, host, layer, center, radius, nickname)`).
    pub fn add_radial_light(&mut self, color: Color, layer: LayerId, center_world_px: Vector2, radius_world_px: f32, name: Option<&str>) -> LightId {
        let light = RadialLight::new(color, layer, center_world_px, radius_world_px, name);
        self.insert_light(light)
    }

    /// Adds a light built by the caller (its flicker generator gets a fresh seed). A light whose
    /// `light_layer` names a light layer joins it (and the event is raised).
    pub fn insert_light(&mut self, mut light: RadialLight) -> LightId {
        self.next_seed += 1;
        light.random = SeededRandom::new(0x11_6470_0000 + self.next_seed);
        let light_layer = light.light_layer;
        let id = self.lights.insert(light);
        self.light_order.push(id);
        self.join_light_layer(id, light_layer);
        id
    }

    /// Puts a light back under a known id (a developer's own restore); it joins its light layer.
    pub fn insert_light_at(&mut self, id: LightId, light: RadialLight) {
        let light_layer = light.light_layer;
        self.lights.insert_at(id, light);
        self.light_order.retain(|l| *l != id);
        self.light_order.push(id);
        self.join_light_layer(id, light_layer);
    }

    fn join_light_layer(&mut self, id: LightId, light_layer: Option<LightLayerId>) {
        if let Some(ll) = light_layer {
            match self.light_layers.get_mut(ll) {
                Some(group) => {
                    if !group.lights.contains(&id) {
                        group.lights.push(id);
                        crate::engine::push_bounded(&mut self.events, LightingEvent::LightAdded { light_layer: ll, light: id });
                    }
                }
                None => {
                    if let Some(l) = self.lights.get_mut(id) {
                        l.light_layer = None;
                    }
                }
            }
        }
    }

    /// Removes a light (the .NET `Remove(light)` / `Dispose`); holes tracking it go at the next
    /// frame step and stop drawing at once.
    pub fn remove_light(&mut self, id: LightId) -> Option<RadialLight> {
        let light = self.lights.remove(id)?;
        self.light_order.retain(|l| *l != id);
        if let Some(ll) = light.light_layer {
            if let Some(group) = self.light_layers.get_mut(ll) {
                group.lights.retain(|l| *l != id);
            }
            crate::engine::push_bounded(&mut self.events, LightingEvent::LightRemoving { light_layer: ll, light: id });
        }
        Some(light)
    }

    /// A light.
    pub fn light(&self, id: LightId) -> Option<&RadialLight> {
        self.lights.get(id)
    }

    /// A light, for changing (move it, flicker it).
    pub fn light_mut(&mut self, id: LightId) -> Option<&mut RadialLight> {
        self.lights.get_mut(id)
    }

    /// Every light, in the order added.
    pub fn light_ids(&self) -> Vec<LightId> {
        self.light_order.clone()
    }

    /// The light with a name.
    pub fn find_light(&self, name: &str) -> Option<LightId> {
        self.light_order.iter().copied().find(|id| self.lights.get(*id).is_some_and(|l| l.name.as_deref() == Some(name)))
    }

    // ----- light layers -----

    /// Makes a light layer on a scene layer (the .NET `new DirectLightLayer(host, sceneLayer)`).
    pub fn add_light_layer(&mut self, layer: LayerId, name: Option<&str>) -> LightLayerId {
        self.light_layers.insert(LightLayer { layer, name: name.map(str::to_string), lights: Vec::new() })
    }

    /// Adds a torch to a light layer (the .NET `AddTorchLight(center, radius, color, nickname)`):
    /// a flickering light in the torch colour unless one is given.
    pub fn add_torch_light(&mut self, light_layer: LightLayerId, center_world_px: Vector2, radius_world_px: f32, color: Option<Color>, name: Option<&str>) -> Result<LightId, EngineError> {
        let group = self.light_layers.get(light_layer).ok_or_else(|| EngineError::not_found("There is no such light layer."))?;
        let mut light = RadialLight::new(color.unwrap_or(Self::DEFAULT_TORCH_COLOR), group.layer, center_world_px, radius_world_px, name);
        light.flicker_enabled = true;
        light.light_layer = Some(light_layer);
        Ok(self.insert_light(light))
    }

    /// A light layer.
    pub fn light_layer(&self, id: LightLayerId) -> Option<&LightLayer> {
        self.light_layers.get(id)
    }

    /// Every light layer id.
    pub fn light_layer_ids(&self) -> Vec<LightLayerId> {
        self.light_layers.handles()
    }

    /// Removes every light of a light layer (the .NET `Clear`).
    pub fn clear_light_layer(&mut self, id: LightLayerId) {
        let lights = self.light_layers.get(id).map(|g| g.lights.clone()).unwrap_or_default();
        for light in lights {
            self.remove_light(light);
        }
    }

    /// Removes a light layer and its lights (the .NET `Dispose`); overlays stop tracking it.
    pub fn remove_light_layer(&mut self, id: LightLayerId) -> bool {
        self.clear_light_layer(id);
        for (_, o) in self.overlays.iter_mut() {
            o.tracked_light_layers.retain(|(ll, _)| *ll != id);
        }
        self.light_layers.remove(id).is_some()
    }

    /// Puts a light layer back under a known id (a developer's own restore; its lights join it
    /// when they are restored).
    pub fn insert_light_layer_at(&mut self, id: LightLayerId, layer: LayerId, name: Option<&str>) {
        self.light_layers.insert_at(id, LightLayer { layer, name: name.map(str::to_string), lights: Vec::new() });
    }

    // ----- darkness overlays -----

    /// Makes a view darkness overlay (the .NET `new DirectDarknessOverlay(host, view,
    /// projectionLayer, nickname)`).
    pub fn add_view_darkness(&mut self, view: ViewId, projection_layer: LayerId, name: Option<&str>) -> DarknessOverlayId {
        self.insert_darkness(DarknessOverlay::new(DarknessMode::View { view, projection_layer }, name))
    }

    /// Makes a scene-layer darkness overlay (the .NET `new DirectSceneLayerDarknessOverlay(host,
    /// sceneLayer, worldBounds, nickname)`).
    pub fn add_layer_darkness(&mut self, layer: LayerId, world_bounds: RectangleF, name: Option<&str>) -> DarknessOverlayId {
        self.insert_darkness(DarknessOverlay::new(DarknessMode::SceneLayer { layer, world_bounds }, name))
    }

    /// Adds an overlay built by the caller (its sequence is set by the manager).
    pub fn insert_darkness(&mut self, mut overlay: DarknessOverlay) -> DarknessOverlayId {
        overlay.sequence = self.next_sequence;
        overlay.render_target = None;
        self.next_sequence += 1;
        self.overlays.insert(overlay)
    }

    /// Puts an overlay back under a known id (a developer's own restore; its light map is made
    /// again).
    pub fn insert_darkness_at(&mut self, id: DarknessOverlayId, mut overlay: DarknessOverlay) {
        overlay.render_target = None;
        self.next_sequence = self.next_sequence.max(overlay.sequence + 1);
        if let Some(old) = self.overlays.insert_at(id, overlay) {
            self.targets_to_release.extend(old.render_target);
        }
    }

    /// Removes an overlay (its light map is released at the next frame step).
    pub fn remove_darkness(&mut self, id: DarknessOverlayId) -> Option<DarknessOverlay> {
        let overlay = self.overlays.remove(id)?;
        self.targets_to_release.extend(overlay.render_target);
        Some(overlay)
    }

    /// An overlay.
    pub fn darkness(&self, id: DarknessOverlayId) -> Option<&DarknessOverlay> {
        self.overlays.get(id)
    }

    /// An overlay, for changing.
    pub fn darkness_mut(&mut self, id: DarknessOverlayId) -> Option<&mut DarknessOverlay> {
        self.overlays.get_mut(id)
    }

    /// Every overlay, in drawing order (z order, then creation order).
    pub fn darkness_ids(&self) -> Vec<DarknessOverlayId> {
        let mut ids: Vec<(i32, u64, DarknessOverlayId)> = self.overlays.iter().map(|(id, o)| (o.z_order, o.sequence, id)).collect();
        ids.sort();
        ids.into_iter().map(|(_, _, id)| id).collect()
    }

    /// Adds a plain hole to an overlay (the .NET `AddRevealSource`).
    pub fn add_reveal_source(&mut self, overlay: DarknessOverlayId, center_world_px: Vector2, radius_world_px: f32, name: Option<&str>) -> Result<RevealSourceId, EngineError> {
        let o = self.overlays.get_mut(overlay).ok_or_else(|| EngineError::not_found("There is no such darkness overlay."))?;
        Ok(o.add_reveal_source(center_world_px, radius_world_px, name))
    }

    /// Makes a hole follow a light (the .NET `TrackLight`). IDEMPOTENT: a light already tracked
    /// keeps its hole and options (untrack first to change them). A scene-layer overlay refuses a
    /// light of another layer.
    pub fn track_light(&mut self, overlay: DarknessOverlayId, light: LightId, options: TrackOptions) -> Result<RevealSourceId, EngineError> {
        self.track(overlay, light, options, false)
    }

    fn track(&mut self, overlay: DarknessOverlayId, light: LightId, options: TrackOptions, from_light_layer: bool) -> Result<RevealSourceId, EngineError> {
        let l = self.lights.get(light).ok_or_else(|| EngineError::not_found("There is no such light."))?;
        let o = self.overlays.get_mut(overlay).ok_or_else(|| EngineError::not_found("There is no such darkness overlay."))?;
        if let DarknessMode::SceneLayer { layer, .. } = o.mode {
            if l.layer != layer {
                return Err(EngineError::invalid("A scene-layer darkness overlay refuses a light of another layer."));
            }
        }
        if let Some(existing) = o.source_tracking(light) {
            return Ok(existing);
        }
        let (center, radius, strength) = tracked_values(l, &options);
        Ok(o.push_source(RevealSource {
            center_world_px: center,
            radius_world_px: radius,
            strength,
            name: l.name.clone(),
            tracked: Some(TrackedLight { light, options, from_light_layer }),
        }))
    }

    /// Makes every present and future light of a light layer carve a hole (the .NET
    /// `TrackLightLayer`); idempotent.
    pub fn track_light_layer(&mut self, overlay: DarknessOverlayId, light_layer: LightLayerId, options: TrackOptions) -> Result<(), EngineError> {
        let group = self.light_layers.get(light_layer).ok_or_else(|| EngineError::not_found("There is no such light layer."))?.clone();
        let o = self.overlays.get_mut(overlay).ok_or_else(|| EngineError::not_found("There is no such darkness overlay."))?;
        if let DarknessMode::SceneLayer { layer, .. } = o.mode {
            if group.layer != layer {
                return Err(EngineError::invalid("A scene-layer darkness overlay refuses a light layer of another layer."));
            }
        }
        if !o.tracked_light_layers.iter().any(|(ll, _)| *ll == light_layer) {
            o.tracked_light_layers.push((light_layer, options));
        }
        for light in group.lights {
            self.track(overlay, light, options, true)?;
        }
        Ok(())
    }

    /// Stops a hole following a light and removes it (the .NET `UntrackLight`); true when one
    /// was tracking it.
    pub fn untrack_light(&mut self, overlay: DarknessOverlayId, light: LightId) -> bool {
        let Some(o) = self.overlays.get_mut(overlay) else { return false };
        match o.source_tracking(light) {
            Some(id) => o.remove_reveal_source(id),
            None => false,
        }
    }

    // ----- events, upkeep -----

    /// Takes the lighting events since the last call.
    pub fn take_events(&mut self) -> Vec<LightingEvent> {
        std::mem::take(&mut self.events)
    }

    /// The falloff picture of a profile, once [`prepare`](Self::prepare) has made it.
    pub fn falloff_texture(&self, profile: FalloffProfile) -> Option<TextureId> {
        self.falloff_textures.get(&profile.key()).copied()
    }

    /// Makes the falloff pictures and light maps that are missing, resizes light maps whose size
    /// changed, and releases those of removed overlays. [`frame_step`] calls it; a game drawing
    /// without the engine loop calls it itself.
    pub fn prepare(&mut self, textures: &mut TextureRegistry) {
        for target in self.targets_to_release.drain(..) {
            textures.remove_render_target(target);
        }
        let mut profiles: Vec<FalloffProfile> = self.lights.iter().map(|(_, l)| l.profile()).collect();
        profiles.extend(self.overlays.iter().map(|(_, o)| o.profile()));
        for profile in profiles {
            let key = profile.key();
            if self.falloff_textures.contains_key(&key) {
                continue;
            }
            let canonical = FalloffProfile { inner: key.0 as f32 / 64.0, mid: key.1 as f32 / 64.0, mid_strength: key.2 as f32 / 64.0 };
            let name = format!("codebrix-gameengine/light-falloff/{}-{}-{}", key.0, key.1, key.2);
            match textures.register_rgba(&name, FALLOFF_TEXTURE_SIZE, FALLOFF_TEXTURE_SIZE, canonical.to_rgba(FALLOFF_TEXTURE_SIZE)) {
                Ok(id) => {
                    self.falloff_textures.insert(key, id);
                }
                Err(e) => {
                    crate::logging::warn_once("lighting-falloff-texture", &format!("A light falloff picture could not be made: {e}"));
                }
            }
        }
        for (_, o) in self.overlays.iter_mut() {
            let want = Size::new(o.light_map_size.width.clamp(1, 4096), o.light_map_size.height.clamp(1, 4096));
            match o.render_target {
                Some(t) if o.render_target_size != want => {
                    if textures.resize_render_target(t, want.width as u32, want.height as u32).is_ok() {
                        o.render_target_size = want;
                    }
                }
                Some(_) => {}
                None => match textures.create_render_target(want.width as u32, want.height as u32) {
                    Ok(t) => {
                        o.render_target = Some(t);
                        o.render_target_size = want;
                    }
                    Err(e) => {
                        crate::logging::warn_once("lighting-light-map", &format!("A darkness light map could not be made: {e}"));
                    }
                },
            }
        }
    }

    /// Releases every texture and light map this manager made (before dropping it).
    pub fn release_resources(&mut self, textures: &mut TextureRegistry) {
        for target in self.targets_to_release.drain(..) {
            textures.remove_render_target(target);
        }
        for (_, o) in self.overlays.iter_mut() {
            if let Some(t) = o.render_target.take() {
                textures.remove_render_target(t);
            }
        }
        for (_, id) in std::mem::take(&mut self.falloff_textures) {
            textures.remove(id);
        }
    }

    /// Advances flicker by `delta_seconds`, keeps tracked holes in step with their lights, adds
    /// holes for new lights of tracked light layers and drops holes whose light is gone.
    pub fn update(&mut self, delta_seconds: f64) {
        for (_, l) in self.lights.iter_mut() {
            l.update(delta_seconds);
        }
        let overlay_ids = self.overlays.handles();
        for oid in overlay_ids {
            let layers = self.overlays.get(oid).map(|o| o.tracked_light_layers.clone()).unwrap_or_default();
            for (ll, options) in layers {
                let lights = self.light_layers.get(ll).map(|g| g.lights.clone()).unwrap_or_default();
                for light in lights {
                    let _ = self.track(oid, light, options, true);
                }
            }
            let Some(o) = self.overlays.get_mut(oid) else { continue };
            for sid in o.source_order.clone() {
                let Some(source) = o.sources.get_mut(sid) else { continue };
                let Some(t) = source.tracked else { continue };
                match self.lights.get(t.light) {
                    Some(l) => {
                        let (c, r, s) = tracked_values(l, &t.options);
                        source.center_world_px = c;
                        source.radius_world_px = r;
                        source.strength = s;
                    }
                    None => {
                        o.remove_reveal_source(sid);
                    }
                }
            }
        }
    }

    fn draw_lights(&self, layer: LayerId, visible: RectangleF, out: &mut DrawList) {
        let mut blend = BlendMode::Alpha;
        for id in &self.light_order {
            let Some(l) = self.lights.get(*id) else { continue };
            let r = finite_nonneg(l.radius_world_px);
            if l.layer != layer || !l.visible || r <= 0.0 || !l.center_world_px.is_finite() {
                continue;
            }
            if !RectangleF::from_center(l.center_world_px, 2.0 * r, 2.0 * r).intersects(visible) {
                continue;
            }
            if l.blend_mode != blend {
                blend = l.blend_mode;
                out.set_blend(blend);
            }
            let alpha = l.effective_intensity() * l.light_color.a as f32 / 255.0;
            let c = l.center_world_px;
            match self.falloff_texture(l.profile()) {
                Some(texture) => {
                    let region = ImageRegion::new(texture, RectangleF::new(0.0, 0.0, FALLOFF_TEXTURE_SIZE as f32, FALLOFF_TEXTURE_SIZE as f32));
                    out.image_region(region, c.x, c.y, 2.0 * r, 2.0 * r, ImageOptions { rotation: 0.0, alpha, fit: DrawImageFit::Stretch, tint: l.light_color.with_alpha(255) });
                }
                None => {
                    out.circle(c.x, c.y, r, l.light_color.with_alpha(255), crate::draw::CircleOptions { alpha: alpha * 0.35, ..Default::default() });
                }
            }
        }
        if blend != BlendMode::Alpha {
            out.set_blend(BlendMode::Alpha);
        }
    }

    /// Draws one overlay over `area` (world pixels). `shifts` are the translations at which the
    /// reveal sources are also placed (the other images of a wrapping layer, relative to this
    /// one; just zero otherwise).
    fn draw_overlay(&self, o: &DarknessOverlay, area: RectangleF, world_to_screen: Transform2D, shifts: &[Vector2], out: &mut DrawList) {
        if !o.visible || area.width <= 0.0 || area.height <= 0.0 || o.darkness_opacity == 0 {
            return;
        }
        let texture = self.falloff_texture(o.profile());
        let target = o.render_target.filter(|_| o.render_target_size.width > 0 && o.render_target_size.height > 0);
        let (Some(target), Some(texture)) = (target, texture) else {
            // Before the first frame step: plain darkness, no holes.
            out.push_transform(world_to_screen);
            out.rectangle_rect(area, o.darkness_color.with_alpha(o.darkness_opacity), RectangleOptions::default());
            out.pop_transform();
            return;
        };
        let size = o.render_target_size;
        // 1. The light map, in its own texels.
        out.begin_target(target, Some(o.base_color()));
        let to_target = Transform2D::translation(-area.location()).then(Transform2D::scale(Vector2::new(size.width as f32 / area.width, size.height as f32 / area.height)));
        out.push_transform(to_target);
        out.set_blend(BlendMode::Additive);
        let region = ImageRegion::new(texture, RectangleF::new(0.0, 0.0, FALLOFF_TEXTURE_SIZE as f32, FALLOFF_TEXTURE_SIZE as f32));
        for sid in &o.source_order {
            let Some(s) = o.sources.get(*sid) else { continue };
            let (center, radius, strength) = match s.tracked {
                Some(t) => match self.lights.get(t.light) {
                    Some(l) => tracked_values(l, &t.options),
                    None => continue,
                },
                None => (s.center_world_px, finite_nonneg(s.radius_world_px), clamp01_or(s.strength, 0.0)),
            };
            if radius <= 0.0 || strength <= 0.0 || !center.is_finite() {
                continue;
            }
            for shift in shifts {
                let center = center + *shift;
                if !RectangleF::from_center(center, 2.0 * radius, 2.0 * radius).intersects(area) {
                    continue;
                }
                out.image_region(region, center.x, center.y, 2.0 * radius, 2.0 * radius, ImageOptions { rotation: 0.0, alpha: strength, fit: DrawImageFit::Stretch, tint: Color::WHITE });
            }
        }
        out.set_blend(BlendMode::Alpha);
        out.pop_transform();
        out.end_target();
        // 2. The light map multiplied over the area.
        out.push_transform(world_to_screen);
        out.set_blend(BlendMode::Multiply);
        let c = area.center();
        out.image_target(target, c.x, c.y, area.width, area.height, ImageOptions { fit: DrawImageFit::Stretch, ..ImageOptions::default() });
        out.set_blend(BlendMode::Alpha);
        out.pop_transform();
    }
}

fn tracked_values(l: &RadialLight, options: &TrackOptions) -> (Vector2, f32, f32) {
    let radius = finite_nonneg(l.radius_world_px) * finite_nonneg(options.radius_scale);
    let scale = finite_nonneg(options.intensity_scale);
    let strength = if options.track_intensity { l.effective_intensity() * scale } else { scale };
    (l.center_world_px, radius, strength.clamp(0.0, 1.0))
}

impl LayerDrawContributor for LightingManager {
    fn draw_layer(&self, ctx: &LayerDrawContext, frames: &dyn FrameResolver, out: &mut DrawList) {
        let _ = frames;
        let has_lights = self.light_order.iter().any(|id| self.lights.get(*id).is_some_and(|l| l.layer == ctx.layer));
        if has_lights {
            out.push_transform(ctx.world_to_screen);
            self.draw_lights(ctx.layer, ctx.visible_world, out);
            out.pop_transform();
        }
        // A view's darkness covers the view ONCE, however many images of a wrapping layer it
        // sees: it is drawn with image 0, with the holes of lights in the other images moved by
        // the differences of the image offsets.
        let base = ctx.image_offset();
        let view_shifts: Vec<Vector2> = if ctx.image_offsets.is_empty() { vec![Vector2::ZERO] } else { ctx.image_offsets.iter().map(|o| *o - base).collect() };
        for oid in self.darkness_ids() {
            let Some(o) = self.overlays.get(oid) else { continue };
            match o.mode {
                DarknessMode::SceneLayer { layer, world_bounds } if layer == ctx.layer => {
                    self.draw_overlay(o, world_bounds, ctx.world_to_screen, &[Vector2::ZERO], out)
                }
                DarknessMode::View { view, projection_layer } if view == ctx.view && projection_layer == ctx.layer && ctx.image_index == 0 => {
                    self.draw_overlay(o, ctx.visible_world, ctx.world_to_screen, &view_shifts, out)
                }
                _ => {}
            }
        }
    }
}

/// Makes missing lighting textures, advances flicker and keeps tracked holes in step, once per
/// frame (the engine calls it).
pub fn frame_step(m: &mut Managers, ctx: &CycleContext) {
    m.lighting.update(ctx.delta_seconds);
    m.lighting.prepare(&mut m.textures);
}

/// Makes the missing lighting textures and light maps without advancing anything: for the render
/// path, which also runs while paused and while waiting for the start action (when
/// [`frame_step`] does not run), so lights and darkness made then draw properly at once. Cheap
/// when nothing is missing.
pub fn render_prepare(m: &mut Managers) {
    m.lighting.prepare(&mut m.textures);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::draw::{DrawCommand, ImageSource, NoFrames};
    use crate::ids::SceneId;

    fn layer(i: u32) -> LayerId {
        Handle::from_parts(i, 0)
    }

    fn view(i: u32) -> ViewId {
        Handle::from_parts(i, 0)
    }

    fn ctx(l: LayerId, v: ViewId) -> LayerDrawContext<'static> {
        LayerDrawContext {
            scene: SceneId::from_parts(0, 0),
            layer: l,
            view: v,
            world_to_screen: Transform2D::translation(Vector2::new(-100.0, 0.0)),
            visible_world: RectangleF::new(100.0, 0.0, 640.0, 360.0),
            zoom: 1.0,
            time: 0.0,
            image_index: 0,
            image_offsets: &[Vector2::ZERO],
        }
    }

    fn kinds(out: &DrawList) -> Vec<&'static str> {
        out.commands()
            .iter()
            .map(|c| match c {
                DrawCommand::PushTransform(_) => "push",
                DrawCommand::PopTransform => "pop",
                DrawCommand::SetBlend(BlendMode::Additive) => "add",
                DrawCommand::SetBlend(BlendMode::Multiply) => "mul",
                DrawCommand::SetBlend(BlendMode::Alpha) => "alpha",
                DrawCommand::BeginTarget { .. } => "begin",
                DrawCommand::EndTarget => "end",
                DrawCommand::Image(i) => match i.source {
                    ImageSource::Target(_) => "map",
                    _ => "image",
                },
                DrawCommand::Rectangle(_) => "rect",
                DrawCommand::Circle(_) => "circle",
                _ => "other",
            })
            .collect()
    }

    #[test]
    fn falloff_profile_is_one_inside_and_zero_at_the_edge() {
        let p = FalloffProfile { inner: 0.25, mid: 0.6, mid_strength: 0.5 };
        assert_eq!(p.value(0.0), 1.0);
        assert_eq!(p.value(0.25), 1.0);
        assert!((p.value(0.6) - 0.5).abs() < 1e-6);
        assert_eq!(p.value(1.0), 0.0);
        assert_eq!(p.value(f32::NAN), 0.0);
        let mut last = 1.0;
        for i in 0..=100 {
            let v = p.value(i as f32 / 100.0);
            assert!(v <= last + 1e-6, "falls off monotonically");
            last = v;
        }
        // Odd ratios are tamed: mid below inner, out of range, NaN.
        let odd = FalloffProfile { inner: 0.8, mid: 0.2, mid_strength: f32::NAN };
        assert_eq!(odd.value(0.5), 1.0);
        assert!(odd.value(0.9) > 0.0 && odd.value(0.9) < 0.5);
        let rgba = p.to_rgba(8);
        assert_eq!(rgba.len(), 8 * 8 * 4);
        assert_eq!(&rgba[0..3], &[255, 255, 255]);
        assert_eq!(rgba[3], 0, "the corner is outside the disc");
        let centre = (4 * 8 + 4) * 4;
        assert_eq!(rgba[centre + 3], 255);
        assert_eq!(p.key(), (16, 38, 32));
    }

    #[test]
    fn flicker_is_bounded_and_off_by_default() {
        let mut m = LightingManager::new();
        let id = m.add_radial_light(Color::WHITE, layer(0), Vector2::ZERO, 50.0, Some("lamp"));
        m.update(1.0);
        assert_eq!(m.light(id).unwrap().effective_intensity(), 1.0);
        let l = m.light_mut(id).unwrap();
        l.flicker_enabled = true;
        l.flicker_amount = 0.3;
        l.set_intensity(0.8);
        let mut changed = false;
        for _ in 0..200 {
            m.update(1.0 / 60.0);
            let e = m.light(id).unwrap().effective_intensity();
            assert!((0.8 * 0.7 - 1e-5..=0.8 + 1e-5).contains(&e), "{e}");
            changed |= (e - 0.8).abs() > 1e-3;
        }
        assert!(changed);
        assert_eq!(m.find_light("lamp"), Some(id));
        // A long frame does not churn.
        m.update(1e6);
        assert!(m.light(id).unwrap().flicker_phase < 1.0);
    }

    #[test]
    fn torches_join_their_light_layer_with_events() {
        let mut m = LightingManager::new();
        let ll = m.add_light_layer(layer(2), Some("dungeon"));
        let a = m.add_torch_light(ll, Vector2::new(520.0, 320.0), 110.0, None, Some("torch-01")).unwrap();
        let b = m.add_torch_light(ll, Vector2::ZERO, 10.0, Some(Color::BLUE), None).unwrap();
        assert_eq!(m.light_layer(ll).unwrap().lights(), &[a, b]);
        let torch = m.light(a).unwrap();
        assert!(torch.flicker_enabled);
        assert_eq!(torch.light_color, LightingManager::DEFAULT_TORCH_COLOR);
        assert_eq!(torch.layer, layer(2));
        assert_eq!(m.light(b).unwrap().light_color, Color::BLUE);
        assert!(m.remove_light(a).is_some());
        assert!(m.remove_light(a).is_none());
        assert_eq!(
            m.take_events(),
            [
                LightingEvent::LightAdded { light_layer: ll, light: a },
                LightingEvent::LightAdded { light_layer: ll, light: b },
                LightingEvent::LightRemoving { light_layer: ll, light: a }
            ]
        );
        m.clear_light_layer(ll);
        assert!(m.light_ids().is_empty());
        assert!(m.remove_light_layer(ll));
        assert!(m.add_torch_light(ll, Vector2::ZERO, 1.0, None, None).is_err());
    }

    #[test]
    fn tracking_is_idempotent_and_follows_the_light() {
        let mut m = LightingManager::new();
        let light = m.add_radial_light(Color::WHITE, layer(1), Vector2::new(10.0, 10.0), 40.0, Some("player"));
        let o = m.add_view_darkness(view(0), layer(1), Some("vision"));
        let s1 = m.track_light(o, light, TrackOptions { radius_scale: 1.5, ..TrackOptions::default() }).unwrap();
        let s2 = m.track_light(o, light, TrackOptions::default()).unwrap();
        assert_eq!(s1, s2);
        assert_eq!(m.darkness(o).unwrap().reveal_source_ids().len(), 1);
        m.light_mut(light).unwrap().move_to(Vector2::new(99.0, 5.0));
        m.update(0.0);
        let s = m.darkness(o).unwrap().reveal_source(s1).unwrap();
        assert_eq!(s.center_world_px, Vector2::new(99.0, 5.0));
        assert_eq!(s.radius_world_px, 60.0);
        assert_eq!(s.name.as_deref(), Some("player"));
        assert!(m.untrack_light(o, light));
        assert!(!m.untrack_light(o, light));
        // A removed light drops its hole.
        m.track_light(o, light, TrackOptions::default()).unwrap();
        m.remove_light(light);
        m.update(0.0);
        assert!(m.darkness(o).unwrap().reveal_source_ids().is_empty());
    }

    #[test]
    fn a_scene_layer_overlay_refuses_other_layers_lights() {
        let mut m = LightingManager::new();
        let o = m.add_layer_darkness(layer(1), RectangleF::new(0.0, 0.0, 100.0, 100.0), None);
        let other = m.add_radial_light(Color::WHITE, layer(2), Vector2::ZERO, 10.0, None);
        assert!(m.track_light(o, other, TrackOptions::default()).is_err());
        let ll = m.add_light_layer(layer(2), None);
        assert!(m.track_light_layer(o, ll, TrackOptions::default()).is_err());
        let gone: DarknessOverlayId = Handle::from_parts(9, 0);
        assert!(m.track_light(gone, other, TrackOptions::default()).is_err());
        assert!(m.add_reveal_source(gone, Vector2::ZERO, 1.0, None).is_err());
        assert!(m.darkness_mut(o).unwrap().set_darkness_world_bounds(RectangleF::new(0.0, 0.0, 5.0, 5.0)).is_ok());
        let v = m.add_view_darkness(view(0), layer(1), None);
        assert!(m.darkness_mut(v).unwrap().set_darkness_world_bounds(RectangleF::EMPTY).is_err());
    }

    #[test]
    fn tracking_a_light_layer_covers_present_and_future_lights() {
        let mut m = LightingManager::new();
        let ll = m.add_light_layer(layer(0), None);
        m.add_torch_light(ll, Vector2::new(1.0, 1.0), 10.0, None, None).unwrap();
        let o = m.add_view_darkness(view(0), layer(0), None);
        m.track_light_layer(o, ll, TrackOptions::default()).unwrap();
        m.track_light_layer(o, ll, TrackOptions::default()).unwrap();
        assert_eq!(m.darkness(o).unwrap().reveal_source_ids().len(), 1);
        assert_eq!(m.darkness(o).unwrap().tracked_light_layers().len(), 1);
        let later = m.add_torch_light(ll, Vector2::new(5.0, 5.0), 10.0, None, None).unwrap();
        m.update(0.0);
        assert!(m.darkness(o).unwrap().source_tracking(later).is_some());
        assert!(m.darkness(o).unwrap().reveal_source(m.darkness(o).unwrap().source_tracking(later).unwrap()).unwrap().tracked.unwrap().from_light_layer);
        m.remove_light_layer(ll);
        m.update(0.0);
        assert!(m.darkness(o).unwrap().reveal_source_ids().is_empty());
        assert!(m.darkness(o).unwrap().tracked_light_layers().is_empty());
    }

    #[test]
    fn a_view_darkness_on_a_wrapping_layer_is_drawn_once_with_every_images_holes() {
        let mut m = LightingManager::new();
        let mut textures = TextureRegistry::new();
        let o = m.add_view_darkness(view(0), layer(0), None);
        m.add_reveal_source(o, Vector2::new(300.0, 100.0), 20.0, None).unwrap();
        m.prepare(&mut textures);
        let offsets = [Vector2::ZERO, Vector2::new(400.0, 0.0)];
        let count = |index: usize| {
            let c = LayerDrawContext { image_index: index, image_offsets: &offsets, ..ctx(layer(0), view(0)) };
            let mut out = DrawList::new();
            m.draw_layer(&c, &NoFrames, &mut out);
            let targets = out.commands().iter().filter(|c| matches!(c, DrawCommand::BeginTarget { .. })).count();
            let holes = out.commands().iter().filter(|c| matches!(c, DrawCommand::Image(i) if matches!(i.source, ImageSource::Region(_)))).count();
            (targets, holes)
        };
        // Image 0 draws the overlay; the hole at x 300 is seen in image 0 and, at x 700, in image 1
        // (both inside the visible 100..740).
        assert_eq!(count(0), (1, 2));
        assert_eq!(count(1), (0, 0), "the second image does not darken the view again");
    }

    #[test]
    fn prepare_makes_textures_and_light_maps_once_and_releases_them() {
        let mut m = LightingManager::new();
        let mut textures = TextureRegistry::new();
        m.add_radial_light(Color::WHITE, layer(0), Vector2::ZERO, 10.0, None);
        m.add_radial_light(Color::RED, layer(0), Vector2::ZERO, 10.0, None);
        let o = m.add_view_darkness(view(0), layer(0), None);
        m.prepare(&mut textures);
        assert_eq!(textures.take_uploads().len(), 2, "one picture for the lights' shape, one for the overlay's");
        let target = m.darkness(o).unwrap().render_target().unwrap();
        assert_eq!(textures.render_target_size(target), Some(DarknessOverlay::DEFAULT_LIGHT_MAP_SIZE));
        m.prepare(&mut textures);
        assert!(textures.take_uploads().is_empty());
        m.darkness_mut(o).unwrap().light_map_size = Size::new(64, 32);
        m.prepare(&mut textures);
        assert_eq!(textures.render_target_size(target), Some(Size::new(64, 32)));
        m.remove_darkness(o);
        m.prepare(&mut textures);
        assert!(textures.render_target_size(target).is_none());
        m.release_resources(&mut textures);
        assert!(m.falloff_texture(FalloffProfile { inner: 0.15, mid: 0.5, mid_strength: 0.45 }).is_none());
    }

    #[test]
    fn lights_draw_tinted_falloffs_through_the_layer_transform() {
        let mut m = LightingManager::new();
        let mut textures = TextureRegistry::new();
        m.add_radial_light(Color::from_rgba(255, 0, 0, 128), layer(0), Vector2::new(200.0, 100.0), 50.0, None);
        m.add_radial_light(Color::WHITE, layer(0), Vector2::new(5000.0, 100.0), 50.0, None);
        m.add_radial_light(Color::WHITE, layer(1), Vector2::new(200.0, 100.0), 50.0, None);
        let mut before = DrawList::new();
        m.draw_layer(&ctx(layer(0), view(0)), &NoFrames, &mut before);
        assert_eq!(kinds(&before), ["push", "add", "circle", "alpha", "pop"], "a circle until the picture exists");
        m.prepare(&mut textures);
        let mut out = DrawList::new();
        m.draw_layer(&ctx(layer(0), view(0)), &NoFrames, &mut out);
        assert_eq!(kinds(&out), ["push", "add", "image", "alpha", "pop"]);
        let DrawCommand::Image(img) = &out.commands()[2] else { unreachable!() };
        assert_eq!((img.width, img.height), (100.0, 100.0));
        assert!((img.alpha - 128.0 / 255.0).abs() < 1e-6);
        assert_eq!(img.tint, Color::RED);
        let mut none = DrawList::new();
        m.draw_layer(&ctx(layer(7), view(0)), &NoFrames, &mut none);
        assert_eq!(none.count(), 0);
    }

    #[test]
    fn overlays_composite_a_light_map_with_multiply() {
        let mut m = LightingManager::new();
        let mut textures = TextureRegistry::new();
        let o = m.add_view_darkness(view(0), layer(0), Some("fog"));
        m.darkness_mut(o).unwrap().set_darkness_opacity(190).set_darkness_color(Color::BLACK);
        m.add_reveal_source(o, Vector2::new(300.0, 100.0), 60.0, Some("hole")).unwrap();
        m.add_reveal_source(o, Vector2::new(-9000.0, 100.0), 60.0, None).unwrap();
        let mut early = DrawList::new();
        m.draw_layer(&ctx(layer(0), view(0)), &NoFrames, &mut early);
        assert_eq!(kinds(&early), ["push", "rect", "pop"], "plain darkness before the first frame step");
        m.prepare(&mut textures);
        let mut out = DrawList::new();
        m.draw_layer(&ctx(layer(0), view(0)), &NoFrames, &mut out);
        assert_eq!(kinds(&out), ["begin", "push", "add", "image", "alpha", "pop", "end", "push", "mul", "map", "alpha", "pop"]);
        let DrawCommand::BeginTarget { clear, .. } = &out.commands()[0] else { unreachable!() };
        assert_eq!(*clear, Some(Color::rgb(65, 65, 65)));
        let DrawCommand::PushTransform(to_target) = &out.commands()[1] else { unreachable!() };
        // World (100, 0) .. (740, 360) maps onto the 320 x 180 light map.
        assert_eq!(to_target.transform_point(Vector2::new(100.0, 0.0)), Vector2::ZERO);
        assert_eq!(to_target.transform_point(Vector2::new(740.0, 360.0)), Vector2::new(320.0, 180.0));
        let DrawCommand::Image(map) = &out.commands()[9] else { unreachable!() };
        assert_eq!((map.center, map.width, map.height), (Vector2::new(420.0, 180.0), 640.0, 360.0));
        // Another view, or a hidden overlay, draws nothing.
        let mut other = DrawList::new();
        m.draw_layer(&ctx(layer(0), view(1)), &NoFrames, &mut other);
        assert_eq!(other.count(), 0);
        m.darkness_mut(o).unwrap().visible = false;
        let mut hidden = DrawList::new();
        m.draw_layer(&ctx(layer(0), view(0)), &NoFrames, &mut hidden);
        assert_eq!(hidden.count(), 0);
    }

    #[test]
    fn scene_layer_overlays_cover_their_world_bounds_in_every_view() {
        let mut m = LightingManager::new();
        let mut textures = TextureRegistry::new();
        m.add_layer_darkness(layer(0), RectangleF::new(0.0, 0.0, 50.0, 50.0), Some("room"));
        m.prepare(&mut textures);
        for v in [view(0), view(1)] {
            let mut out = DrawList::new();
            m.draw_layer(&ctx(layer(0), v), &NoFrames, &mut out);
            let map = out.commands().iter().find_map(|c| match c {
                DrawCommand::Image(i) if matches!(i.source, ImageSource::Target(_)) => Some(i.clone()),
                _ => None,
            });
            let map = map.unwrap();
            assert_eq!((map.center, map.width), (Vector2::new(25.0, 25.0), 50.0));
        }
    }

    #[test]
    fn frame_step_prepares_and_updates() {
        let mut managers = Managers::default();
        let o = managers.lighting.add_view_darkness(view(0), layer(0), None);
        frame_step(&mut managers, &CycleContext { delta_seconds: 0.1, time: 0.1, frame_number: 1, step: None });
        assert!(managers.lighting.darkness(o).unwrap().render_target().is_some());
        assert_eq!(managers.textures.take_uploads().len(), 1);
    }

    #[test]
    fn render_prepare_makes_the_light_map_without_advancing() {
        let mut managers = Managers::default();
        let light = managers.lighting.add_radial_light(Color::WHITE, layer(0), Vector2::ZERO, 5.0, None);
        managers.lighting.light_mut(light).unwrap().flicker_enabled = true;
        let o = managers.lighting.add_layer_darkness(layer(0), RectangleF::new(0.0, 0.0, 10.0, 10.0), None);
        render_prepare(&mut managers);
        assert!(managers.lighting.darkness(o).unwrap().render_target().is_some());
        assert_eq!(managers.lighting.light(light).unwrap().flicker_phase, 0.0);
    }

    #[test]
    fn public_api_round_trip_rebuilds_lighting() {
        let mut m = LightingManager::new();
        let ll = m.add_light_layer(layer(0), Some("torches"));
        let t = m.add_torch_light(ll, Vector2::new(10.0, 20.0), 30.0, None, Some("t1")).unwrap();
        let lamp = m.add_radial_light(Color::YELLOW, layer(0), Vector2::new(1.0, 2.0), 5.0, None);
        let o = m.add_view_darkness(view(0), layer(0), Some("fog"));
        m.track_light_layer(o, ll, TrackOptions { intensity_scale: 0.5, ..TrackOptions::default() }).unwrap();
        m.track_light(o, lamp, TrackOptions::default()).unwrap();
        m.add_reveal_source(o, Vector2::new(7.0, 7.0), 3.0, Some("plain")).unwrap();
        m.darkness_mut(o).unwrap().set_midpoint_strength(0.3).z_order = 2;
        m.update(0.3);
        m.take_events();
        // Read everything ...
        let layers: Vec<(LightLayerId, LayerId, Option<String>)> =
            m.light_layer_ids().into_iter().map(|id| (id, m.light_layer(id).unwrap().layer, m.light_layer(id).unwrap().name.clone())).collect();
        let lights: Vec<(LightId, RadialLight)> = m.light_ids().into_iter().map(|id| (id, m.light(id).unwrap().clone())).collect();
        let overlays: Vec<(DarknessOverlayId, DarknessOverlay)> = m.darkness_ids().into_iter().map(|id| (id, m.darkness(id).unwrap().clone())).collect();
        // ... and set it into a fresh manager.
        let mut r = LightingManager::new();
        for (id, l, name) in &layers {
            r.insert_light_layer_at(*id, *l, name.as_deref());
        }
        for (id, light) in &lights {
            r.insert_light_at(*id, light.clone());
        }
        for (id, overlay) in &overlays {
            let mut copy = DarknessOverlay::new(overlay.mode, overlay.name.as_deref());
            copy.darkness_color = overlay.darkness_color;
            copy.darkness_opacity = overlay.darkness_opacity;
            copy.inner_clear_radius_ratio = overlay.inner_clear_radius_ratio;
            copy.midpoint_radius_ratio = overlay.midpoint_radius_ratio;
            copy.midpoint_strength = overlay.midpoint_strength;
            copy.visible = overlay.visible;
            copy.light_map_size = overlay.light_map_size;
            copy.z_order = overlay.z_order;
            copy.sequence = overlay.sequence;
            copy.set_tracked_light_layers(overlay.tracked_light_layers().to_vec());
            for sid in overlay.reveal_source_ids() {
                copy.insert_reveal_source_at(sid, overlay.reveal_source(sid).unwrap().clone());
            }
            r.insert_darkness_at(*id, copy);
        }
        assert_eq!(r.light_layer(ll).unwrap().lights(), m.light_layer(ll).unwrap().lights());
        assert_eq!(r.light(t), m.light(t));
        assert_eq!(r.darkness(o), m.darkness(o));
        m.update(0.25);
        r.update(0.25);
        assert_eq!(r.light(t), m.light(t), "flicker continues identically");
        assert_eq!(r.darkness(o), m.darkness(o));
    }
}

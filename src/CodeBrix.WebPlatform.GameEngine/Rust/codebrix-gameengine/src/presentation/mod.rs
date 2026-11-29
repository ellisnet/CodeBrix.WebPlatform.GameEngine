//! The resolution a game renders at, and the size it is shown at: [`RenderResolution`],
//! [`RenderScalingFilter`], [`PresentationTransform`] (letterboxing) and [`Presentation`].
//!
//! As in the .NET engine, the two are DIFFERENT THINGS. The game draws in PLAYFIELD pixels (the
//! render resolution: "screen px" everywhere in the engine); the finished picture is fitted into
//! the canvas, centred, keeping its aspect, and the bars left over are cleared with the
//! configuration's clear colour (letterbox / pillarbox). Pointer positions are mapped back
//! through the SAME transform (the CSS fit is the device fit divided by the pixel ratio), so what
//! is drawn and what is clicked can never disagree.

use crate::math::{RectangleF, Size, Vector2};

/// How the render resolution is chosen (pick one per engine).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RenderResolution {
    /// Established ONCE from the first non-zero canvas size (CSS pixels times the pixel ratio,
    /// times `scale`), then fixed: later resizes change the presentation only (the .NET default,
    /// with `RenderScale`).
    FromFirstSize {
        /// The factor on the canvas's device size (1 = one playfield pixel per device pixel;
        /// greater than 1 supersamples).
        scale: f32,
    },
    /// An exact size (the .NET `SetRenderResolution`).
    Fixed {
        /// The width in playfield pixels.
        width: u32,
        /// The height in playfield pixels.
        height: u32,
    },
    /// Follows the canvas: a bigger canvas shows MORE of the world (the .NET `TrackWindowSize`).
    TrackCanvas {
        /// The factor on the canvas's device size.
        scale: f32,
    },
}

impl Default for RenderResolution {
    fn default() -> Self {
        RenderResolution::FromFirstSize { scale: 1.0 }
    }
}

/// How the finished picture is filtered when it is scaled onto the canvas (presentation only).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RenderScalingFilter {
    /// Smooth scaling (the default).
    #[default]
    Linear,
    /// Hard pixel edges, for pixel art.
    NearestNeighbor,
}

/// The aspect-fit of a buffer (the playfield) into a surface (the canvas, in CSS or device
/// pixels): the scale and the destination rectangle, with the mapping both ways.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PresentationTransform {
    /// Surface units per playfield pixel.
    pub scale: f32,
    /// Where the picture lands on the surface (centred).
    pub destination: RectangleF,
    /// The playfield's width.
    pub buffer_width: u32,
    /// The playfield's height.
    pub buffer_height: u32,
    /// The surface's width.
    pub surface_width: f32,
    /// The surface's height.
    pub surface_height: f32,
}

impl PresentationTransform {
    /// Fits a `buffer_width` x `buffer_height` playfield into a surface, keeping its aspect and
    /// centring it. An empty buffer or surface gives scale 0 and an empty destination (nothing is
    /// shown; every surface point maps to the playfield origin).
    pub fn fit(buffer_width: u32, buffer_height: u32, surface_width: f32, surface_height: f32) -> PresentationTransform {
        Self::fit_with(buffer_width, buffer_height, surface_width, surface_height, false)
    }

    /// As [`fit`](Self::fit), with the scale rounded DOWN to a whole number (at least 1 while the
    /// surface is not empty), for pixel art that must not shimmer. Not in .NET.
    pub fn fit_integer(buffer_width: u32, buffer_height: u32, surface_width: f32, surface_height: f32) -> PresentationTransform {
        Self::fit_with(buffer_width, buffer_height, surface_width, surface_height, true)
    }

    fn fit_with(buffer_width: u32, buffer_height: u32, surface_width: f32, surface_height: f32, integer: bool) -> PresentationTransform {
        let sw = if surface_width.is_finite() { surface_width.max(0.0) } else { 0.0 };
        let sh = if surface_height.is_finite() { surface_height.max(0.0) } else { 0.0 };
        if buffer_width == 0 || buffer_height == 0 || sw <= 0.0 || sh <= 0.0 {
            return PresentationTransform {
                scale: 0.0,
                destination: RectangleF::EMPTY,
                buffer_width,
                buffer_height,
                surface_width: sw,
                surface_height: sh,
            };
        }
        let mut scale = (sw / buffer_width as f32).min(sh / buffer_height as f32);
        if integer && scale >= 1.0 {
            scale = scale.floor();
        }
        let width = buffer_width as f32 * scale;
        let height = buffer_height as f32 * scale;
        PresentationTransform {
            scale,
            destination: RectangleF::new((sw - width) / 2.0, (sh - height) / 2.0, width, height),
            buffer_width,
            buffer_height,
            surface_width: sw,
            surface_height: sh,
        }
    }

    /// The same fit with the destination's corner moved to a WHOLE surface pixel (down and to the
    /// left by less than one), so that playfield pixel edges land on surface pixel edges - with a
    /// whole-number scale every texel is then exactly `scale` pixels wide, never split across a
    /// pixel centre. The scale and the size are kept.
    pub fn snapped_to_pixels(self) -> PresentationTransform {
        if self.destination.is_empty() {
            return self;
        }
        let d = self.destination;
        // A hair of tolerance: 0.99999 (a centred offset of rounding noise) is the pixel edge 1.
        let snap = |v: f32| (v + 1e-3).floor();
        PresentationTransform { destination: RectangleF::new(snap(d.x), snap(d.y), d.width, d.height), ..self }
    }

    /// A surface point in playfield pixels. NOT clamped: a pointer over the bars keeps its
    /// outside coordinates (negative, or past the playfield's size), so drags still work.
    pub fn surface_to_buffer(&self, point: Vector2) -> Vector2 {
        if self.scale <= 0.0 {
            return Vector2::ZERO;
        }
        (point - self.destination.location()) / self.scale
    }

    /// A surface point in playfield pixels, or `None` when it is over the bars (outside the
    /// picture).
    pub fn try_surface_to_buffer(&self, point: Vector2) -> Option<Vector2> {
        if self.destination.contains(point) {
            Some(self.surface_to_buffer(point))
        } else {
            None
        }
    }

    /// A playfield point on the surface.
    pub fn buffer_to_surface(&self, point: Vector2) -> Vector2 {
        self.destination.location() + point * self.scale
    }

    /// A playfield rectangle on the surface.
    pub fn buffer_rect_to_surface(&self, rect: RectangleF) -> RectangleF {
        let origin = self.buffer_to_surface(rect.location());
        RectangleF::new(origin.x, origin.y, rect.width * self.scale, rect.height * self.scale)
    }

    /// The bars around the picture, for clearing with the clear colour: none when the picture
    /// fills the surface, two (left and right, or top and bottom) for a letterbox or pillarbox,
    /// FOUR when a whole-number scale leaves room on every side (left and right full height, top
    /// and bottom between them; they never overlap).
    pub fn bars(&self) -> Vec<RectangleF> {
        let d = self.destination;
        let mut bars = Vec::new();
        if d.is_empty() {
            if self.surface_width > 0.0 && self.surface_height > 0.0 {
                bars.push(RectangleF::new(0.0, 0.0, self.surface_width, self.surface_height));
            }
            return bars;
        }
        let epsilon = 0.01;
        let sides = d.x > epsilon;
        if sides {
            bars.push(RectangleF::new(0.0, 0.0, d.x, self.surface_height));
            bars.push(RectangleF::new(d.right(), 0.0, self.surface_width - d.right(), self.surface_height));
        }
        if d.y > epsilon {
            let (x, width) = if sides { (d.x, d.width) } else { (0.0, self.surface_width) };
            bars.push(RectangleF::new(x, 0.0, width, d.y));
            bars.push(RectangleF::new(x, d.bottom(), width, self.surface_height - d.bottom()));
        }
        bars
    }
}

/// The engine's presentation state: the resolution choice, the canvas's CSS size and pixel
/// ratio, and the render size that follows from them.
#[derive(Clone, Debug, PartialEq)]
pub struct Presentation {
    resolution: RenderResolution,
    integer_scaling: bool,
    css_width: f32,
    css_height: f32,
    pixel_ratio: f32,
    render_size: Option<Size>,
}

impl Presentation {
    /// A presentation with no canvas size yet.
    pub fn new(resolution: RenderResolution) -> Presentation {
        let mut presentation = Presentation {
            resolution,
            integer_scaling: false,
            css_width: 0.0,
            css_height: 0.0,
            pixel_ratio: 1.0,
            render_size: None,
        };
        if let RenderResolution::Fixed { width, height } = resolution {
            presentation.render_size = fixed_size(width, height);
        }
        presentation
    }

    /// The resolution choice.
    pub fn resolution(&self) -> RenderResolution {
        self.resolution
    }

    /// Changes the resolution choice; returns the new render size when it changed. A
    /// `FromFirstSize` choice is re-established from the CURRENT canvas size.
    pub fn set_resolution(&mut self, resolution: RenderResolution) -> Option<Size> {
        self.resolution = resolution;
        let before = self.render_size;
        self.render_size = match resolution {
            RenderResolution::Fixed { width, height } => fixed_size(width, height),
            RenderResolution::FromFirstSize { scale } | RenderResolution::TrackCanvas { scale } => self.derived_size(scale),
        };
        if self.render_size != before {
            self.render_size
        } else {
            None
        }
    }

    /// Whether the fit uses whole-number scales (pixel art; not in .NET).
    pub fn integer_scaling(&self) -> bool {
        self.integer_scaling
    }

    /// Turns whole-number scaling on or off.
    pub fn set_integer_scaling(&mut self, on: bool) {
        self.integer_scaling = on;
    }

    /// Tells the presentation the canvas's displayed size (CSS pixels) and the device pixel ratio;
    /// returns the new render size when it changed (the game's `on_render_resized`).
    pub fn update_canvas(&mut self, css_width: f32, css_height: f32, pixel_ratio: f32) -> Option<Size> {
        self.css_width = if css_width.is_finite() { css_width.max(0.0) } else { 0.0 };
        self.css_height = if css_height.is_finite() { css_height.max(0.0) } else { 0.0 };
        self.pixel_ratio = if pixel_ratio.is_finite() && pixel_ratio > 0.0 { pixel_ratio } else { 1.0 };
        let before = self.render_size;
        match self.resolution {
            RenderResolution::Fixed { .. } => {}
            RenderResolution::FromFirstSize { scale } => {
                if self.render_size.is_none() {
                    self.render_size = self.derived_size(scale);
                }
            }
            RenderResolution::TrackCanvas { scale } => {
                if let Some(size) = self.derived_size(scale) {
                    self.render_size = Some(size);
                }
            }
        }
        if self.render_size != before {
            self.render_size
        } else {
            None
        }
    }

    fn derived_size(&self, scale: f32) -> Option<Size> {
        let scale = if scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
        let width = (self.css_width * self.pixel_ratio * scale).round();
        let height = (self.css_height * self.pixel_ratio * scale).round();
        if width >= 1.0 && height >= 1.0 {
            Some(Size::new(width as i32, height as i32))
        } else {
            None
        }
    }

    /// The render size (playfield pixels), or `None` before it is known.
    pub fn render_size(&self) -> Option<Size> {
        self.render_size
    }

    /// The canvas's CSS size.
    pub fn css_size(&self) -> (f32, f32) {
        (self.css_width, self.css_height)
    }

    /// The device pixel ratio.
    pub fn pixel_ratio(&self) -> f32 {
        self.pixel_ratio
    }

    /// The fit in CSS pixels: pointer positions go through it. It is the device fit divided by
    /// the pixel ratio, so the clicked picture is exactly the drawn one (with whole-number scaling
    /// the whole number is chosen ONCE, in device pixels).
    pub fn css_transform(&self) -> PresentationTransform {
        let device = self.device_transform();
        let r = self.pixel_ratio;
        let d = device.destination;
        PresentationTransform {
            scale: device.scale / r,
            destination: if d.is_empty() { d } else { RectangleF::new(d.x / r, d.y / r, d.width / r, d.height / r) },
            buffer_width: device.buffer_width,
            buffer_height: device.buffer_height,
            surface_width: self.css_width,
            surface_height: self.css_height,
        }
    }

    /// The fit in device pixels: the renderer draws through it. Its destination's corner is on a
    /// whole device pixel ([`PresentationTransform::snapped_to_pixels`]), and the CSS fit is
    /// derived from it, so pointer mapping agrees with what is drawn.
    pub fn device_transform(&self) -> PresentationTransform {
        let (bw, bh) = self.render_size.map(|s| (s.width as u32, s.height as u32)).unwrap_or((0, 0));
        let (width, height) = (self.css_width * self.pixel_ratio, self.css_height * self.pixel_ratio);
        let fit = if self.integer_scaling {
            PresentationTransform::fit_integer(bw, bh, width, height)
        } else {
            PresentationTransform::fit(bw, bh, width, height)
        };
        fit.snapped_to_pixels()
    }

    /// A pointer position (CSS pixels on the canvas) in playfield pixels, not clamped.
    pub fn css_to_playfield(&self, x: f32, y: f32) -> Vector2 {
        self.css_transform().surface_to_buffer(Vector2::new(x, y))
    }
}

fn fixed_size(width: u32, height: u32) -> Option<Size> {
    if width == 0 || height == 0 {
        None
    } else {
        Some(Size::new(width.min(i32::MAX as u32) as i32, height.min(i32::MAX as u32) as i32))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_device_fit_starts_on_a_whole_pixel_so_integer_scaling_has_even_pixels() {
        // 200 x 100 at a whole-number scale of 2 in a 401 x 301 canvas: centred, the picture would
        // start at (0.5, 50.5) and every texel edge would fall on a pixel centre.
        let mut p = Presentation::new(RenderResolution::Fixed { width: 200, height: 100 });
        p.set_integer_scaling(true);
        p.update_canvas(401.0, 301.0, 1.0);
        let d = p.device_transform();
        assert_eq!(d.scale, 2.0);
        assert_eq!(d.destination, RectangleF::new(0.0, 50.0, 400.0, 200.0));
        let edge = d.buffer_to_surface(Vector2::new(37.0, 11.0));
        assert_eq!((edge.x, edge.y), (74.0, 72.0), "every texel edge on a pixel edge");
        // Pointers map through the same (snapped) fit: CSS = device / ratio.
        p.update_canvas(200.5, 150.5, 2.0);
        let device = p.device_transform();
        assert_eq!(device.destination.x.fract(), 0.0);
        assert_eq!(device.destination.y.fract(), 0.0);
        let back = p.css_to_playfield(device.destination.x / 2.0, device.destination.y / 2.0);
        assert!(back.x.abs() < 1e-4 && back.y.abs() < 1e-4, "{back:?}");
        // Not whole-number: the corner is whole, the scale kept.
        let mut q = Presentation::new(RenderResolution::Fixed { width: 200, height: 100 });
        q.update_canvas(401.0, 300.0, 1.0);
        let t = q.device_transform();
        assert_eq!((t.destination.x, t.destination.y), (0.0, 49.0));
        assert!((t.scale - 2.005).abs() < 1e-4);
    }

    #[test]
    fn a_wide_surface_gets_pillarbox_bars() {
        let t = PresentationTransform::fit(1280, 720, 1920.0, 720.0);
        assert_eq!(t.scale, 1.0);
        assert_eq!(t.destination, RectangleF::new(320.0, 0.0, 1280.0, 720.0));
        let bars = t.bars();
        assert_eq!(bars, vec![RectangleF::new(0.0, 0.0, 320.0, 720.0), RectangleF::new(1600.0, 0.0, 320.0, 720.0)]);
    }

    #[test]
    fn a_tall_surface_gets_letterbox_bars() {
        let t = PresentationTransform::fit(1280, 720, 640.0, 720.0);
        assert_eq!(t.scale, 0.5);
        assert_eq!(t.destination, RectangleF::new(0.0, 180.0, 640.0, 360.0));
        assert_eq!(t.bars().len(), 2);
        assert_eq!(PresentationTransform::fit(100, 100, 200.0, 200.0).bars(), vec![]);
    }

    #[test]
    fn pointer_mapping_round_trips_and_is_not_clamped() {
        let t = PresentationTransform::fit(1280, 720, 640.0, 720.0);
        let p = t.surface_to_buffer(Vector2::new(320.0, 360.0));
        assert_eq!(p, Vector2::new(640.0, 360.0));
        assert_eq!(t.buffer_to_surface(p), Vector2::new(320.0, 360.0));
        let over_bar = t.surface_to_buffer(Vector2::new(10.0, 10.0));
        assert!(over_bar.y < 0.0);
        assert_eq!(t.try_surface_to_buffer(Vector2::new(10.0, 10.0)), None);
        assert!(t.try_surface_to_buffer(Vector2::new(10.0, 200.0)).is_some());
        assert_eq!(t.buffer_rect_to_surface(RectangleF::new(0.0, 0.0, 1280.0, 720.0)), t.destination);
    }

    #[test]
    fn empty_sizes_show_nothing() {
        let t = PresentationTransform::fit(0, 720, 640.0, 480.0);
        assert_eq!(t.scale, 0.0);
        assert_eq!(t.surface_to_buffer(Vector2::new(5.0, 5.0)), Vector2::ZERO);
        assert_eq!(t.bars(), vec![RectangleF::new(0.0, 0.0, 640.0, 480.0)]);
        let n = PresentationTransform::fit(10, 10, f32::NAN, 10.0);
        assert_eq!(n.scale, 0.0);
        assert!(n.bars().is_empty());
    }

    #[test]
    fn integer_fit_rounds_down() {
        let t = PresentationTransform::fit_integer(320, 180, 1000.0, 600.0);
        assert_eq!(t.scale, 3.0);
        assert_eq!(t.destination, RectangleF::new(20.0, 30.0, 960.0, 540.0));
        let small = PresentationTransform::fit_integer(320, 180, 160.0, 90.0);
        assert_eq!(small.scale, 0.5);
    }

    #[test]
    fn from_first_size_is_established_once() {
        let mut p = Presentation::new(RenderResolution::default());
        assert_eq!(p.render_size(), None);
        assert_eq!(p.update_canvas(0.0, 0.0, 2.0), None);
        assert_eq!(p.update_canvas(640.0, 360.0, 2.0), Some(Size::new(1280, 720)));
        assert_eq!(p.update_canvas(1000.0, 1000.0, 1.0), None);
        assert_eq!(p.render_size(), Some(Size::new(1280, 720)));
        assert_eq!(p.css_transform().scale, 1000.0 / 1280.0);
        assert_eq!(p.device_transform().surface_width, 1000.0);
        assert_eq!(p.set_resolution(RenderResolution::FromFirstSize { scale: 0.5 }), Some(Size::new(500, 500)));
    }

    #[test]
    fn fixed_and_tracking_resolutions() {
        let mut fixed = Presentation::new(RenderResolution::Fixed { width: 320, height: 200 });
        assert_eq!(fixed.render_size(), Some(Size::new(320, 200)));
        assert_eq!(fixed.update_canvas(640.0, 400.0, 1.0), None);
        assert_eq!(fixed.css_to_playfield(320.0, 200.0), Vector2::new(160.0, 100.0));
        let mut track = Presentation::new(RenderResolution::TrackCanvas { scale: 1.0 });
        assert_eq!(track.update_canvas(300.0, 200.0, 1.0), Some(Size::new(300, 200)));
        assert_eq!(track.update_canvas(400.0, 200.0, 1.0), Some(Size::new(400, 200)));
        assert_eq!(track.update_canvas(400.0, 200.0, f32::NAN), None);
        assert_eq!(track.pixel_ratio(), 1.0);
        assert_eq!(track.css_size(), (400.0, 200.0));
        assert_eq!(Presentation::new(RenderResolution::Fixed { width: 0, height: 5 }).render_size(), None);
        track.set_integer_scaling(true);
        assert!(track.integer_scaling());
        assert_eq!(track.resolution(), RenderResolution::TrackCanvas { scale: 1.0 });
        assert_eq!(track.set_resolution(RenderResolution::Fixed { width: 400, height: 200 }), None);
    }

    #[test]
    fn with_integer_scaling_the_clicked_picture_is_the_drawn_picture() {
        for (css_w, css_h, ratio) in [(1000.0, 700.0, 1.5), (999.0, 333.0, 1.25), (640.0, 360.0, 3.0), (1280.0, 720.0, 1.0), (300.0, 100.0, 0.75)] {
            let mut p = Presentation::new(RenderResolution::Fixed { width: 320, height: 180 });
            p.set_integer_scaling(true);
            p.update_canvas(css_w, css_h, ratio);
            let css = p.css_transform();
            let dev = p.device_transform();
            for (c, d) in [(css.destination.x, dev.destination.x), (css.destination.y, dev.destination.y), (css.destination.width, dev.destination.width), (css.destination.height, dev.destination.height)] {
                assert!((c * ratio - d).abs() < 1e-3, "{css_w}x{css_h}@{ratio}: css {:?} x ratio vs device {:?}", css.destination, dev.destination);
            }
            if dev.scale >= 1.0 {
                assert_eq!(dev.scale.fract(), 0.0, "a whole number of device pixels per playfield pixel");
            }
            // A click on the picture's bottom-right device pixel lands on the last playfield pixel.
            let q = dev.scale * 0.25;
            let at = Vector2::new(dev.destination.right() - q, dev.destination.bottom() - q) / ratio;
            let hit = p.css_to_playfield(at.x, at.y);
            assert!((hit.x - 319.75).abs() < 0.01 && (hit.y - 179.75).abs() < 0.01, "{hit:?}");
        }
    }

    #[test]
    fn whole_number_scaling_can_leave_bars_on_all_four_sides() {
        let t = PresentationTransform::fit_integer(320, 180, 1000.0, 700.0);
        assert_eq!(t.scale, 3.0);
        let bars = t.bars();
        assert_eq!(bars.len(), 4, "{bars:?}");
        let area: f32 = bars.iter().map(|b| b.width * b.height).sum::<f32>() + t.destination.width * t.destination.height;
        assert!((area - 1000.0 * 700.0).abs() < 1.0, "the bars and the picture cover the surface once");
    }
}

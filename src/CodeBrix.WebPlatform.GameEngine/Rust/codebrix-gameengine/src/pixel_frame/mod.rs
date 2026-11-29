//! Mode B, the pixel-frame model (the .NET `PixelFramePresenter` and `FixedRateGameLoop`): the
//! game renders whole frames itself at a fixed tic rate and hands each one over; the engine
//! converts it to RGBA and the browser module uploads it to a texture and letterboxes it.
//!
//! - [`PixelFramePresenter`]: `configure(width, height, format, orientation, scale_mode, filter)`,
//!   then `present_frame(bytes)` once per tic. LATEST FRAME WINS: the browser takes the newest
//!   frame with [`PixelFramePresenter::take_frame`] once per animation frame; frames presented in
//!   between are counted as superseded, never queued.
//! - [`PixelFrameLayout`]: where the frame lands on the canvas for each [`PixelFrameScaleMode`],
//!   and pointer mapping across the letterbox (`window_to_buffer` / `buffer_to_window`).
//! - [`FixedRateGameLoop`]: the tic arithmetic over [`FixedStepClock`] - non-drifting, at most
//!   `max_catch_up_tics` in one animation frame (the rest is DROPPED and counted, never
//!   replayed), pause and resume without a burst. There is no thread: the browser module calls
//!   [`FixedRateGameLoop::advance`] once per animation frame and runs that many tics.
//!
//! The pixel contract of the output: tightly packed 8-bit RGBA, straight alpha, rows top to
//! bottom - what `TextureRegistry::register_rgba` and the canvas crate take.

use crate::draw::MAX_TEXTURE_DIMENSION;
use crate::error::EngineError;
use crate::math::{Color, RectangleF, Vector2};
use crate::presentation::RenderScalingFilter;
use crate::time::FixedStepClock;

/// The byte layout of the frames a game hands over (the .NET `PixelBufferFormat`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PixelFrameFormat {
    /// Four bytes per pixel: red, green, blue, alpha.
    #[default]
    Rgba8888,
    /// Four bytes per pixel: blue, green, red, alpha.
    Bgra8888,
    /// One byte per pixel: an index into the presenter's 256-colour palette. Not in .NET.
    Indexed8,
}

impl PixelFrameFormat {
    /// Bytes per pixel.
    pub fn bytes_per_pixel(self) -> usize {
        match self {
            PixelFrameFormat::Rgba8888 | PixelFrameFormat::Bgra8888 => 4,
            PixelFrameFormat::Indexed8 => 1,
        }
    }
}

/// How the frame's bytes are ordered (the .NET `FrameOrientation`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FrameOrientation {
    /// Row-major, top row first.
    #[default]
    Identity,
    /// Column-major (each column top to bottom, left column first), for column-major
    /// renderers. .NET shows it without a CPU transpose; here the conversion to RGBA transposes.
    Rotate90,
    /// Row-major, BOTTOM row first (the order of many retro and GL renderers). Not in .NET.
    BottomUp,
}

/// How the frame is fitted into the canvas (the .NET `PixelFrameScaleMode`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PixelFrameScaleMode {
    /// As large as fits, keeping the aspect, centred (letterboxed).
    #[default]
    Fit,
    /// Fills the canvas, aspect not kept.
    Stretch,
    /// The largest WHOLE-NUMBER scale that fits (at least 1), centred.
    PixelPerfect,
    /// Native size (scale 1), centred; clipped when larger than the canvas.
    Center,
}

/// The presenter's set-up (what `configure` was given).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PixelFrameConfiguration {
    /// The frame's width in pixels.
    pub width: u32,
    /// The frame's height in pixels.
    pub height: u32,
    /// The byte layout.
    pub format: PixelFrameFormat,
    /// The byte order.
    pub orientation: FrameOrientation,
    /// The fit into the canvas.
    pub scale_mode: PixelFrameScaleMode,
    /// Linear or nearest-neighbour scaling (the .NET `ImageFilterQuality`).
    pub filter: RenderScalingFilter,
}

impl PixelFrameConfiguration {
    /// The exact byte count of one frame.
    pub fn frame_byte_count(&self) -> usize {
        (self.width as usize).saturating_mul(self.height as usize).saturating_mul(self.format.bytes_per_pixel())
    }

    /// Checks the sizes.
    pub fn validate(&self) -> Result<(), EngineError> {
        if self.width == 0 || self.height == 0 {
            return Err(EngineError::invalid(format!("A pixel frame must be at least 1 x 1, not {} x {}.", self.width, self.height)));
        }
        if self.width > MAX_TEXTURE_DIMENSION || self.height > MAX_TEXTURE_DIMENSION {
            return Err(EngineError::invalid(format!(
                "A pixel frame may be at most {MAX_TEXTURE_DIMENSION} pixels on a side, not {} x {}.",
                self.width, self.height
            )));
        }
        Ok(())
    }

    /// Converts one frame of this configuration to RGBA (row-major, top row first). Fails when
    /// the byte count is not exactly [`frame_byte_count`](Self::frame_byte_count).
    pub fn convert_to_rgba(&self, frame: &[u8], palette: &[Color; 256]) -> Result<Vec<u8>, EngineError> {
        // The sizes first (the fields are public): never a huge allocation or an overflow.
        self.validate()?;
        let expected = self.frame_byte_count();
        if frame.len() != expected {
            return Err(EngineError::invalid(format!(
                "A {} x {} {:?} frame is exactly {expected} bytes, not {}.",
                self.width,
                self.height,
                self.format,
                frame.len()
            )));
        }
        let (w, h) = (self.width as usize, self.height as usize);
        let bpp = self.format.bytes_per_pixel();
        let mut out = vec![0u8; w * h * 4];
        for y in 0..h {
            for x in 0..w {
                let source = match self.orientation {
                    FrameOrientation::Identity => y * w + x,
                    FrameOrientation::Rotate90 => x * h + y,
                    FrameOrientation::BottomUp => (h - 1 - y) * w + x,
                } * bpp;
                let target = (y * w + x) * 4;
                let pixel = match self.format {
                    PixelFrameFormat::Rgba8888 => [frame[source], frame[source + 1], frame[source + 2], frame[source + 3]],
                    PixelFrameFormat::Bgra8888 => [frame[source + 2], frame[source + 1], frame[source], frame[source + 3]],
                    PixelFrameFormat::Indexed8 => {
                        let c = palette[frame[source] as usize];
                        [c.r, c.g, c.b, c.a]
                    }
                };
                out[target..target + 4].copy_from_slice(&pixel);
            }
        }
        Ok(out)
    }

    /// The frame's place on a canvas of a size (see [`PixelFrameLayout`]).
    pub fn layout(&self, canvas_width: f32, canvas_height: f32) -> PixelFrameLayout {
        PixelFrameLayout::new(self.width, self.height, self.scale_mode, canvas_width, canvas_height)
    }
}

/// One converted frame, ready to upload.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PresentedFrame {
    /// Counts presented frames from 1.
    pub number: u64,
    /// The width.
    pub width: u32,
    /// The height.
    pub height: u32,
    /// RGBA, row-major, top row first, `width * height * 4` bytes.
    pub rgba: Vec<u8>,
}

/// Where a frame lands on a canvas, and the pointer mapping across the letterbox.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PixelFrameLayout {
    /// The destination on the canvas (canvas units; may extend past the canvas in `Center`).
    pub destination: RectangleF,
    /// Canvas units per frame pixel, horizontally.
    pub scale_x: f32,
    /// Canvas units per frame pixel, vertically.
    pub scale_y: f32,
    /// The frame's width.
    pub frame_width: u32,
    /// The frame's height.
    pub frame_height: u32,
}

impl PixelFrameLayout {
    /// The layout of a `frame_width` x `frame_height` frame on a canvas. An empty canvas gives an
    /// empty destination and scale 0.
    pub fn new(frame_width: u32, frame_height: u32, mode: PixelFrameScaleMode, canvas_width: f32, canvas_height: f32) -> PixelFrameLayout {
        let cw = if canvas_width.is_finite() { canvas_width.max(0.0) } else { 0.0 };
        let ch = if canvas_height.is_finite() { canvas_height.max(0.0) } else { 0.0 };
        let (fw, fh) = (frame_width as f32, frame_height as f32);
        if frame_width == 0 || frame_height == 0 || cw <= 0.0 || ch <= 0.0 {
            return PixelFrameLayout { destination: RectangleF::EMPTY, scale_x: 0.0, scale_y: 0.0, frame_width, frame_height };
        }
        let (sx, sy) = match mode {
            PixelFrameScaleMode::Stretch => (cw / fw, ch / fh),
            PixelFrameScaleMode::Fit => {
                let s = (cw / fw).min(ch / fh);
                (s, s)
            }
            PixelFrameScaleMode::PixelPerfect => {
                let s = (cw / fw).min(ch / fh).floor().max(1.0);
                (s, s)
            }
            PixelFrameScaleMode::Center => (1.0, 1.0),
        };
        let (w, h) = (fw * sx, fh * sy);
        PixelFrameLayout {
            destination: RectangleF::new((cw - w) / 2.0, (ch - h) / 2.0, w, h),
            scale_x: sx,
            scale_y: sy,
            frame_width,
            frame_height,
        }
    }

    /// A canvas point in frame pixels, or `None` outside the picture (the .NET `WindowToBuffer`).
    pub fn window_to_buffer(&self, point: Vector2) -> Option<Vector2> {
        if self.scale_x <= 0.0 || !self.destination.contains(point) {
            return None;
        }
        Some(Vector2::new((point.x - self.destination.x) / self.scale_x, (point.y - self.destination.y) / self.scale_y))
    }

    /// A frame point on the canvas, or `None` outside the frame (the .NET `BufferToWindow`).
    pub fn buffer_to_window(&self, point: Vector2) -> Option<Vector2> {
        let inside = point.x >= 0.0 && point.y >= 0.0 && point.x <= self.frame_width as f32 && point.y <= self.frame_height as f32;
        if self.scale_x <= 0.0 || !inside {
            return None;
        }
        Some(Vector2::new(self.destination.x + point.x * self.scale_x, self.destination.y + point.y * self.scale_y))
    }

    /// The bars around the picture on a canvas of this size (for clearing): up to four
    /// rectangles; none when the picture covers the canvas.
    pub fn bars(&self, canvas_width: f32, canvas_height: f32) -> Vec<RectangleF> {
        let d = self.destination;
        let canvas = RectangleF::new(0.0, 0.0, canvas_width.max(0.0), canvas_height.max(0.0));
        if d.is_empty() {
            return if canvas.is_empty() { Vec::new() } else { vec![canvas] };
        }
        let pieces = [
            RectangleF::from_ltrb(0.0, 0.0, canvas.width, d.top()),
            RectangleF::from_ltrb(0.0, d.bottom(), canvas.width, canvas.height),
            RectangleF::from_ltrb(0.0, d.top().max(0.0), d.left(), d.bottom().min(canvas.height)),
            RectangleF::from_ltrb(d.right(), d.top().max(0.0), canvas.width, d.bottom().min(canvas.height)),
        ];
        pieces.into_iter().filter(|r| r.width > 0.01 && r.height > 0.01).collect()
    }
}

/// The Mode B presenter (the .NET `PixelFramePresenter`), without the GPU: it validates and
/// converts frames and keeps the latest for the browser to upload.
#[derive(Clone, Debug)]
pub struct PixelFramePresenter {
    configuration: Option<PixelFrameConfiguration>,
    palette: Box<[Color; 256]>,
    latest: Option<PresentedFrame>,
    latest_taken: bool,
    presented_count: u64,
    superseded_count: u64,
    last_frame_before_pause: Option<PresentedFrame>,
}

impl Default for PixelFramePresenter {
    fn default() -> Self {
        PixelFramePresenter {
            configuration: None,
            palette: Box::new(grey_palette()),
            latest: None,
            latest_taken: false,
            presented_count: 0,
            superseded_count: 0,
            last_frame_before_pause: None,
        }
    }
}

fn grey_palette() -> [Color; 256] {
    let mut palette = [Color::BLACK; 256];
    for (i, c) in palette.iter_mut().enumerate() {
        *c = Color::rgb(i as u8, i as u8, i as u8);
    }
    palette
}

impl PixelFramePresenter {
    /// A presenter that is not configured yet.
    pub fn new() -> PixelFramePresenter {
        PixelFramePresenter::default()
    }

    /// Sets the frame's size and layout (the .NET `Configure`); allowed at any time (320 x 200 <->
    /// 640 x 400). The latest frame is dropped when the size or format changes.
    pub fn configure(
        &mut self,
        width: u32,
        height: u32,
        format: PixelFrameFormat,
        orientation: FrameOrientation,
        scale_mode: PixelFrameScaleMode,
        filter: RenderScalingFilter,
    ) -> Result<(), EngineError> {
        self.set_configuration(PixelFrameConfiguration { width, height, format, orientation, scale_mode, filter })
    }

    /// Sets the whole configuration at once (validated).
    pub fn set_configuration(&mut self, configuration: PixelFrameConfiguration) -> Result<(), EngineError> {
        configuration.validate()?;
        let same_frames = self
            .configuration
            .map(|c| c.width == configuration.width && c.height == configuration.height && c.format == configuration.format)
            .unwrap_or(false);
        if !same_frames {
            self.latest = None;
        }
        self.configuration = Some(configuration);
        Ok(())
    }

    /// Whether `configure` has been called (the .NET `IsConfigured`).
    pub fn is_configured(&self) -> bool {
        self.configuration.is_some()
    }

    /// The configuration.
    pub fn configuration(&self) -> Option<PixelFrameConfiguration> {
        self.configuration
    }

    /// The frame width (0 before `configure`).
    pub fn frame_width(&self) -> u32 {
        self.configuration.map_or(0, |c| c.width)
    }

    /// The frame height (0 before `configure`).
    pub fn frame_height(&self) -> u32 {
        self.configuration.map_or(0, |c| c.height)
    }

    /// The palette of `Indexed8` frames (a grey ramp until set).
    pub fn palette(&self) -> &[Color; 256] {
        &self.palette
    }

    /// Sets the palette of `Indexed8` frames; affects frames presented from now on. Not in .NET.
    pub fn set_palette(&mut self, palette: [Color; 256]) {
        *self.palette = palette;
    }

    /// Sets the palette from up to 256 colours (the rest stay as they are).
    pub fn set_palette_entries(&mut self, first_index: u8, colors: &[Color]) {
        for (i, c) in colors.iter().enumerate() {
            let index = first_index as usize + i;
            if index < 256 {
                self.palette[index] = *c;
            }
        }
    }

    /// Hands over one frame (the .NET `PresentFrame`): exactly the configured byte count. It
    /// becomes the latest frame; an earlier one not yet taken is superseded.
    pub fn present_frame(&mut self, frame: &[u8]) -> Result<u64, EngineError> {
        let configuration = self
            .configuration
            .ok_or_else(|| EngineError::InvalidState("The pixel-frame presenter is not configured: call configure first.".to_string()))?;
        let rgba = configuration.convert_to_rgba(frame, &self.palette)?;
        if self.latest.is_some() && !self.latest_taken {
            self.superseded_count += 1;
        }
        self.presented_count += 1;
        self.latest = Some(PresentedFrame { number: self.presented_count, width: configuration.width, height: configuration.height, rgba });
        self.latest_taken = false;
        Ok(self.presented_count)
    }

    /// Hands over one frame as 32-bit words (the .NET `uint[]` form): each word holds one pixel's
    /// four bytes in LITTLE-ENDIAN memory order of the configured four-byte format.
    pub fn present_frame_u32(&mut self, frame: &[u32]) -> Result<u64, EngineError> {
        let bytes: Vec<u8> = frame.iter().flat_map(|w| w.to_le_bytes()).collect();
        self.present_frame(&bytes)
    }

    /// The newest frame, if it has not been taken yet (the browser calls it once per animation
    /// frame and uploads what it gets). The frame stays readable through
    /// [`latest_frame`](Self::latest_frame).
    pub fn take_frame(&mut self) -> Option<&PresentedFrame> {
        if self.latest_taken {
            return None;
        }
        self.latest_taken = true;
        self.latest.as_ref()
    }

    /// The newest frame (taken or not).
    pub fn latest_frame(&self) -> Option<&PresentedFrame> {
        self.latest.as_ref()
    }

    /// Frames presented so far.
    pub fn presented_count(&self) -> u64 {
        self.presented_count
    }

    /// Frames replaced before the browser took them (latest frame wins).
    pub fn superseded_count(&self) -> u64 {
        self.superseded_count
    }

    /// Copies the latest frame as the pause snapshot (the engine's pause handling, or the game,
    /// calls it when a pause begins).
    pub fn capture_pause_snapshot(&mut self) {
        self.last_frame_before_pause = self.latest.clone();
    }

    /// The pause snapshot (the .NET `LastFrameBeforePause`): what was on screen when the last
    /// pause began, until the next pause replaces it.
    pub fn last_frame_before_pause(&self) -> Option<&PresentedFrame> {
        self.last_frame_before_pause.as_ref()
    }

    /// The pause snapshot as RGBA bytes with its size (the .NET `LastFrameBeforePauseAsRgba`);
    /// a fresh copy on every call.
    pub fn last_frame_before_pause_as_rgba(&self) -> Option<(Vec<u8>, u32, u32)> {
        self.last_frame_before_pause.as_ref().map(|f| (f.rgba.clone(), f.width, f.height))
    }

    /// Sets the pause snapshot (a developer's own restore).
    pub fn set_last_frame_before_pause(&mut self, frame: Option<PresentedFrame>) {
        self.last_frame_before_pause = frame;
    }

    /// The layout on a canvas (`None` before `configure`).
    pub fn layout(&self, canvas_width: f32, canvas_height: f32) -> Option<PixelFrameLayout> {
        self.configuration.map(|c| c.layout(canvas_width, canvas_height))
    }

    /// A canvas point in frame pixels (the .NET `WindowToBuffer`).
    pub fn window_to_buffer(&self, point: Vector2, canvas_width: f32, canvas_height: f32) -> Option<Vector2> {
        self.layout(canvas_width, canvas_height)?.window_to_buffer(point)
    }

    /// A frame point on the canvas (the .NET `BufferToWindow`).
    pub fn buffer_to_window(&self, point: Vector2, canvas_width: f32, canvas_height: f32) -> Option<Vector2> {
        self.layout(canvas_width, canvas_height)?.buffer_to_window(point)
    }
}

/// The fixed tic rate of a Mode B game (the .NET `FixedRateGameLoop`) without a thread: the
/// browser module calls [`advance`](Self::advance) once per animation frame and runs that many
/// tics (input, `on_tic`, render, present).
#[derive(Clone, Debug, PartialEq)]
pub struct FixedRateGameLoop {
    clock: FixedStepClock,
    running: bool,
    paused: bool,
    tic_count: u64,
    dropped_tics: u64,
    rate_window_seconds: f64,
    rate_window_tics: u64,
    actual_tics_per_second: f64,
}

impl FixedRateGameLoop {
    /// The .NET default most tics in one catch-up.
    pub const DEFAULT_MAX_CATCH_UP_TICS: u32 = 5;

    /// A loop at a tic rate (35, 70, ...), stopped. Fails for a rate that is not finite and > 0.
    pub fn new(tics_per_second: f64) -> Result<FixedRateGameLoop, EngineError> {
        validate_rate(tics_per_second)?;
        Ok(FixedRateGameLoop {
            clock: FixedStepClock::new(tics_per_second, Self::DEFAULT_MAX_CATCH_UP_TICS),
            running: false,
            paused: false,
            tic_count: 0,
            dropped_tics: 0,
            rate_window_seconds: 0.0,
            rate_window_tics: 0,
            actual_tics_per_second: 0.0,
        })
    }

    /// Starts counting tics (the .NET `Start`).
    pub fn start(&mut self) {
        if !self.running {
            self.running = true;
            self.clock.reset();
        }
    }

    /// Stops (the .NET `Stop`); `advance` gives no tics until started again.
    pub fn stop(&mut self) {
        self.running = false;
        self.clock.reset();
    }

    /// Pauses (the .NET `Pause`): no tics until resumed.
    pub fn pause(&mut self) {
        self.paused = true;
    }

    /// Resumes with a fresh schedule (the .NET `Resume`): the paused interval is never replayed
    /// and nothing counts as dropped.
    pub fn resume(&mut self) {
        if self.paused {
            self.paused = false;
            self.clock.reset();
        }
    }

    /// Whether it was started and not stopped (the .NET `IsRunning`).
    pub fn is_running(&self) -> bool {
        self.running
    }

    /// Whether it is paused (the .NET `IsPaused`).
    pub fn is_paused(&self) -> bool {
        self.paused
    }

    /// The tic rate (the .NET `TargetTicsPerSecond`).
    pub fn target_tics_per_second(&self) -> f64 {
        self.clock.rate()
    }

    /// Changes the tic rate; the schedule restarts (no backlog).
    pub fn set_target_tics_per_second(&mut self, tics_per_second: f64) -> Result<(), EngineError> {
        validate_rate(tics_per_second)?;
        self.clock.set_rate(tics_per_second);
        Ok(())
    }

    /// The most tics run in one animation frame (the .NET `MaxCatchUpTics`, default 5).
    pub fn max_catch_up_tics(&self) -> u32 {
        self.clock.max_steps()
    }

    /// Sets the catch-up cap (at least 1).
    pub fn set_max_catch_up_tics(&mut self, max: u32) {
        self.clock.set_max_steps(max.max(1));
    }

    /// Tics given so far (the .NET `TicCount`).
    pub fn tic_count(&self) -> u64 {
        self.tic_count
    }

    /// Tics thrown away by the catch-up cap (the .NET `DroppedTics`).
    pub fn dropped_tics(&self) -> u64 {
        self.dropped_tics
    }

    /// Tics per second measured over the last second or so of running (the .NET
    /// `ActualTicsPerSecond`; 0 until a second has passed).
    pub fn actual_tics_per_second(&self) -> f64 {
        self.actual_tics_per_second
    }

    /// Seconds carried toward the next tic.
    pub fn accumulator(&self) -> f64 {
        self.clock.accumulator()
    }

    /// Sets the carried seconds (a developer's own restore).
    pub fn set_accumulator(&mut self, seconds: f64) {
        self.clock.set_accumulator(seconds);
    }

    /// Sets the counters (a developer's own restore).
    pub fn set_counts(&mut self, tic_count: u64, dropped_tics: u64) {
        self.tic_count = tic_count;
        self.dropped_tics = dropped_tics;
    }

    /// Adds an animation frame's delta and returns how many tics to run now (0 while stopped or
    /// paused). NaN, infinite or negative deltas count as 0.
    pub fn advance(&mut self, delta_seconds: f64) -> u32 {
        if !self.running || self.paused {
            return 0;
        }
        let plan = self.clock.advance(delta_seconds);
        let step = self.clock.step_seconds();
        if step > 0.0 {
            self.dropped_tics += ((plan.discarded_seconds / step) + 1e-9).floor() as u64;
        }
        self.tic_count += plan.steps as u64;
        let delta = crate::math::finite_or_zero(delta_seconds).max(0.0);
        self.rate_window_seconds += delta;
        self.rate_window_tics += plan.steps as u64;
        if self.rate_window_seconds >= 1.0 {
            self.actual_tics_per_second = self.rate_window_tics as f64 / self.rate_window_seconds;
            self.rate_window_seconds = 0.0;
            self.rate_window_tics = 0;
        }
        plan.steps
    }
}

fn validate_rate(tics_per_second: f64) -> Result<(), EngineError> {
    if tics_per_second.is_finite() && tics_per_second > 0.0 {
        Ok(())
    } else {
        Err(EngineError::invalid(format!("A tic rate must be a finite number greater than zero, not {tics_per_second}.")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rgba_presenter(w: u32, h: u32, orientation: FrameOrientation) -> PixelFramePresenter {
        let mut p = PixelFramePresenter::new();
        p.configure(w, h, PixelFrameFormat::Rgba8888, orientation, PixelFrameScaleMode::Fit, RenderScalingFilter::NearestNeighbor).unwrap();
        p
    }

    #[test]
    fn configure_validates_sizes() {
        let mut p = PixelFramePresenter::new();
        assert!(!p.is_configured());
        assert_eq!(p.frame_width(), 0);
        for (w, h) in [(0, 10), (10, 0), (MAX_TEXTURE_DIMENSION + 1, 1)] {
            assert!(p.configure(w, h, PixelFrameFormat::Rgba8888, FrameOrientation::Identity, PixelFrameScaleMode::Fit, RenderScalingFilter::Linear).is_err());
        }
        assert!(!p.is_configured());
        p.configure(320, 200, PixelFrameFormat::Rgba8888, FrameOrientation::Identity, PixelFrameScaleMode::Fit, RenderScalingFilter::Linear).unwrap();
        assert_eq!((p.frame_width(), p.frame_height()), (320, 200));
        assert_eq!(p.configuration().unwrap().frame_byte_count(), 320 * 200 * 4);
    }

    #[test]
    fn present_before_configure_and_wrong_sizes_fail() {
        let mut p = PixelFramePresenter::new();
        assert!(matches!(p.present_frame(&[0; 4]), Err(EngineError::InvalidState(_))));
        let mut p = rgba_presenter(2, 2, FrameOrientation::Identity);
        assert!(p.present_frame(&[0; 15]).is_err());
        assert!(p.present_frame(&[0; 17]).is_err());
        assert!(p.present_frame(&[]).is_err());
        assert_eq!(p.presented_count(), 0);
    }

    #[test]
    fn formats_convert_to_rgba() {
        let mut p = PixelFramePresenter::new();
        p.configure(1, 1, PixelFrameFormat::Bgra8888, FrameOrientation::Identity, PixelFrameScaleMode::Fit, RenderScalingFilter::Linear).unwrap();
        p.present_frame(&[1, 2, 3, 4]).unwrap();
        assert_eq!(p.latest_frame().unwrap().rgba, [3, 2, 1, 4]);
        p.configure(1, 1, PixelFrameFormat::Rgba8888, FrameOrientation::Identity, PixelFrameScaleMode::Fit, RenderScalingFilter::Linear).unwrap();
        assert!(p.latest_frame().is_none(), "a format change drops the latest frame");
        p.present_frame_u32(&[0x0403_0201]).unwrap();
        assert_eq!(p.latest_frame().unwrap().rgba, [1, 2, 3, 4]);
    }

    #[test]
    fn indexed_frames_use_the_palette() {
        let mut p = PixelFramePresenter::new();
        p.configure(2, 1, PixelFrameFormat::Indexed8, FrameOrientation::Identity, PixelFrameScaleMode::Fit, RenderScalingFilter::Linear).unwrap();
        p.present_frame(&[7, 255]).unwrap();
        assert_eq!(p.latest_frame().unwrap().rgba, [7, 7, 7, 255, 255, 255, 255, 255]);
        p.set_palette_entries(255, &[Color::RED, Color::BLUE]);
        p.present_frame(&[7, 255]).unwrap();
        assert_eq!(&p.latest_frame().unwrap().rgba[4..], [255, 0, 0, 255]);
        let mut palette = [Color::TRANSPARENT; 256];
        palette[7] = Color::GREEN;
        p.set_palette(palette);
        p.present_frame(&[7, 0]).unwrap();
        assert_eq!(p.latest_frame().unwrap().rgba, [0, 255, 0, 255, 0, 0, 0, 0]);
        assert_eq!(p.palette()[7], Color::GREEN);
    }

    #[test]
    fn orientations_reorder_pixels() {
        // A 2 x 3 frame whose pixels carry their row-major index in the red byte.
        let row_major: Vec<u8> = (0..6u8).flat_map(|i| [i, 0, 0, 255]).collect();
        let reds = |p: &PixelFramePresenter| p.latest_frame().unwrap().rgba.chunks(4).map(|c| c[0]).collect::<Vec<u8>>();
        let mut p = rgba_presenter(2, 3, FrameOrientation::Identity);
        p.present_frame(&row_major).unwrap();
        assert_eq!(reds(&p), [0, 1, 2, 3, 4, 5]);
        // Column-major source: column 0 is (0,0),(0,1),(0,2) = indices 0,2,4.
        let column_major: Vec<u8> = [0u8, 2, 4, 1, 3, 5].iter().flat_map(|&i| [i, 0, 0, 255]).collect();
        let mut p = rgba_presenter(2, 3, FrameOrientation::Rotate90);
        p.present_frame(&column_major).unwrap();
        assert_eq!(reds(&p), [0, 1, 2, 3, 4, 5]);
        let bottom_up: Vec<u8> = [4u8, 5, 2, 3, 0, 1].iter().flat_map(|&i| [i, 0, 0, 255]).collect();
        let mut p = rgba_presenter(2, 3, FrameOrientation::BottomUp);
        p.present_frame(&bottom_up).unwrap();
        assert_eq!(reds(&p), [0, 1, 2, 3, 4, 5]);
    }

    #[test]
    fn latest_frame_wins() {
        let mut p = rgba_presenter(1, 1, FrameOrientation::Identity);
        assert!(p.take_frame().is_none());
        p.present_frame(&[1, 0, 0, 255]).unwrap();
        p.present_frame(&[2, 0, 0, 255]).unwrap();
        assert_eq!(p.superseded_count(), 1);
        let taken = p.take_frame().unwrap().clone();
        assert_eq!((taken.number, taken.rgba[0]), (2, 2));
        assert!(p.take_frame().is_none(), "a frame is taken once");
        p.present_frame(&[3, 0, 0, 255]).unwrap();
        assert_eq!(p.superseded_count(), 1, "a taken frame is not superseded");
        assert_eq!(p.presented_count(), 3);
    }

    #[test]
    fn the_pause_snapshot_is_a_copy() {
        let mut p = rgba_presenter(1, 1, FrameOrientation::Identity);
        assert!(p.last_frame_before_pause_as_rgba().is_none());
        p.present_frame(&[9, 8, 7, 6]).unwrap();
        p.capture_pause_snapshot();
        p.present_frame(&[1, 1, 1, 1]).unwrap();
        assert_eq!(p.last_frame_before_pause_as_rgba(), Some((vec![9, 8, 7, 6], 1, 1)));
        p.set_last_frame_before_pause(None);
        assert!(p.last_frame_before_pause().is_none());
    }

    #[test]
    fn layouts_for_each_scale_mode() {
        let fit = PixelFrameLayout::new(320, 200, PixelFrameScaleMode::Fit, 1280.0, 1000.0);
        assert_eq!(fit.destination, RectangleF::new(0.0, 100.0, 1280.0, 800.0));
        assert_eq!(fit.bars(1280.0, 1000.0).len(), 2);
        let stretch = PixelFrameLayout::new(320, 200, PixelFrameScaleMode::Stretch, 1280.0, 1000.0);
        assert_eq!((stretch.scale_x, stretch.scale_y), (4.0, 5.0));
        assert!(stretch.bars(1280.0, 1000.0).is_empty());
        let perfect = PixelFrameLayout::new(320, 200, PixelFrameScaleMode::PixelPerfect, 1000.0, 1000.0);
        assert_eq!(perfect.scale_x, 3.0);
        assert_eq!(perfect.destination, RectangleF::new(20.0, 200.0, 960.0, 600.0));
        assert_eq!(perfect.bars(1000.0, 1000.0).len(), 4);
        let tiny = PixelFrameLayout::new(320, 200, PixelFrameScaleMode::PixelPerfect, 100.0, 100.0);
        assert_eq!(tiny.scale_x, 1.0, "never below native size");
        let center = PixelFrameLayout::new(320, 200, PixelFrameScaleMode::Center, 640.0, 400.0);
        assert_eq!(center.destination, RectangleF::new(160.0, 100.0, 320.0, 200.0));
        let empty = PixelFrameLayout::new(320, 200, PixelFrameScaleMode::Fit, 0.0, f32::NAN);
        assert!(empty.destination.is_empty());
        assert!(empty.window_to_buffer(Vector2::ZERO).is_none());
        assert!(empty.bars(0.0, 0.0).is_empty());
    }

    #[test]
    fn pointer_mapping_across_the_letterbox() {
        let p = rgba_presenter(320, 200, FrameOrientation::Identity);
        let inside = p.window_to_buffer(Vector2::new(640.0, 500.0), 1280.0, 1000.0).unwrap();
        assert_eq!(inside, Vector2::new(160.0, 100.0));
        assert!(p.window_to_buffer(Vector2::new(640.0, 50.0), 1280.0, 1000.0).is_none(), "over the bar");
        assert_eq!(p.buffer_to_window(Vector2::new(160.0, 100.0), 1280.0, 1000.0), Some(Vector2::new(640.0, 500.0)));
        assert!(p.buffer_to_window(Vector2::new(-1.0, 0.0), 1280.0, 1000.0).is_none());
        assert!(PixelFramePresenter::new().layout(10.0, 10.0).is_none());
    }

    #[test]
    fn game_loop_ticks_at_its_rate_and_caps_catch_up() {
        assert!(FixedRateGameLoop::new(0.0).is_err());
        assert!(FixedRateGameLoop::new(f64::NAN).is_err());
        let mut lp = FixedRateGameLoop::new(70.0).unwrap();
        assert_eq!(lp.advance(1.0), 0, "stopped");
        lp.start();
        let mut tics = 0;
        for _ in 0..120 {
            tics += lp.advance(1.0 / 60.0);
        }
        assert!((139..=140).contains(&tics), "{tics}");
        assert_eq!(lp.tic_count(), tics as u64);
        assert!((lp.actual_tics_per_second() - 70.0).abs() < 2.0);
        let n = lp.advance(1.0);
        assert_eq!(n, 5);
        assert_eq!(lp.dropped_tics(), 65);
        assert_eq!(lp.tic_count(), tics as u64 + 5);
        assert_eq!(lp.advance(f64::NAN), 0);
    }

    #[test]
    fn game_loop_pause_and_resume_do_not_burst() {
        let mut lp = FixedRateGameLoop::new(35.0).unwrap();
        lp.start();
        lp.advance(0.02);
        lp.pause();
        assert!(lp.is_paused());
        assert_eq!(lp.advance(10.0), 0);
        lp.resume();
        assert_eq!(lp.accumulator(), 0.0);
        assert_eq!(lp.advance(1.0 / 35.0), 1);
        assert_eq!(lp.dropped_tics(), 0);
        lp.stop();
        assert!(!lp.is_running());
        lp.set_max_catch_up_tics(0);
        assert_eq!(lp.max_catch_up_tics(), 1);
        assert!(lp.set_target_tics_per_second(-1.0).is_err());
        lp.set_target_tics_per_second(70.0).unwrap();
        assert_eq!(lp.target_tics_per_second(), 70.0);
    }

    #[test]
    fn public_api_round_trip_restores_presenter_and_loop() {
        let mut p = PixelFramePresenter::new();
        p.configure(2, 1, PixelFrameFormat::Indexed8, FrameOrientation::BottomUp, PixelFrameScaleMode::PixelPerfect, RenderScalingFilter::NearestNeighbor).unwrap();
        p.set_palette_entries(1, &[Color::CYAN]);
        p.present_frame(&[1, 0]).unwrap();
        p.capture_pause_snapshot();
        let mut q = PixelFramePresenter::new();
        q.set_configuration(p.configuration().unwrap()).unwrap();
        q.set_palette(*p.palette());
        q.set_last_frame_before_pause(p.last_frame_before_pause().cloned());
        assert_eq!(q.configuration(), p.configuration());
        assert_eq!(q.palette(), p.palette());
        assert_eq!(q.last_frame_before_pause(), p.last_frame_before_pause());
        q.present_frame(&[1, 0]).unwrap();
        assert_eq!(q.latest_frame().unwrap().rgba, p.latest_frame().unwrap().rgba);

        let mut lp = FixedRateGameLoop::new(70.0).unwrap();
        lp.start();
        lp.advance(0.5);
        let mut lq = FixedRateGameLoop::new(lp.target_tics_per_second()).unwrap();
        lq.set_max_catch_up_tics(lp.max_catch_up_tics());
        lq.start();
        lq.set_accumulator(lp.accumulator());
        lq.set_counts(lp.tic_count(), lp.dropped_tics());
        assert_eq!(lq.advance(0.1), lp.advance(0.1));
        assert_eq!((lq.tic_count(), lq.dropped_tics()), (lp.tic_count(), lp.dropped_tics()));
    }
}

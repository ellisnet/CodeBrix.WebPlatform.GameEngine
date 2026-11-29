//! The animation frame as the engine wants it: the canvas host's frame numbers into a
//! [`FrameTime`], the frame's CSS size and surface ratio into the CSS size and pixel ratio the
//! engine's presentation takes ([`CanvasGeometry`]), and the one audio tick per animation frame
//! for every audio engine of the page ([`AudioTicks`]).

use crate::time::FrameTime;

/// A frame time from the canvas host's frame (`frame.info.number`, `time`, `delta`): a time or
/// delta that is not a number reads 0, a negative delta 0.
pub fn frame_time(number: u64, time: f64, delta: f64) -> FrameTime {
    let time = if time.is_finite() { time } else { 0.0 };
    let delta = if delta.is_finite() { delta.max(0.0) } else { 0.0 };
    FrameTime::new(number, time, delta)
}

/// The canvas's CSS size and pixel ratio from its size in device pixels and the ratio (a ratio
/// that is not a positive number reads 1).
pub fn css_size(device_width: u32, device_height: u32, pixel_ratio: f64) -> (f32, f32, f32) {
    let ratio = if pixel_ratio.is_finite() && pixel_ratio > 0.0 { pixel_ratio as f32 } else { 1.0 };
    (device_width as f32 / ratio, device_height as f32 / ratio, ratio)
}

/// The canvas as the engine takes it: its CSS size and the pixel ratio the presentation works in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CanvasGeometry {
    /// The canvas's displayed width in CSS pixels.
    pub css_width: f32,
    /// Its displayed height in CSS pixels.
    pub css_height: f32,
    /// Presentation (surface) pixels per CSS pixel - the same on both axes.
    pub pixel_ratio: f32,
}

/// The canvas's geometry from the canvas host's frame: its surface size in pixels, its displayed
/// size in CSS pixels (`frame.info.css_width`, `css_height`) and its surface pixels per CSS pixel
/// (`frame.info.surface_ratio()`: the browser's pixel ratio, made smaller by the host's one factor
/// when the surface would be larger than the device's largest texture - the host keeps the aspect,
/// so one ratio holds for both axes). A CSS size or ratio that is not a positive number (a frame
/// the host never draws) falls back to the surface size and a ratio of 1.
pub fn canvas_geometry(device_width: u32, device_height: u32, css_width: f64, css_height: f64, surface_ratio: f64) -> CanvasGeometry {
    let positive = |v: f64| v.is_finite() && v > 0.0;
    if !(positive(css_width) && positive(css_height) && positive(surface_ratio)) {
        let (w, h, ratio) = css_size(device_width, device_height, if positive(surface_ratio) { surface_ratio } else { 1.0 });
        return CanvasGeometry { css_width: w, css_height: h, pixel_ratio: ratio };
    }
    CanvasGeometry { css_width: css_width as f32, css_height: css_height as f32, pixel_ratio: surface_ratio as f32 }
}

/// Whether the page's ONE audio engine is to be ticked for an animation frame of this timestamp
/// (milliseconds, `requestAnimationFrame`'s argument): once per frame, however many game canvases
/// share the engine - `last` is the timestamp it was last ticked for. A timestamp that is not a
/// number is never ticked for.
pub fn audio_tick_due(last: Option<f64>, timestamp_ms: f64) -> bool {
    timestamp_ms.is_finite() && last != Some(timestamp_ms)
}

/// The animation frame each of the page's audio engines was last ticked for, by the engine's
/// identity `K` (its audio context): ONE tick per frame per engine, however many game canvases
/// share it - and every engine ticked, when two hosts each made one. At most
/// [`AudioTicks::MAX_ENGINES`] are remembered (the oldest is forgotten first).
#[derive(Clone, Debug)]
pub struct AudioTicks<K> {
    last: Vec<(K, f64)>,
}

impl<K> Default for AudioTicks<K> {
    fn default() -> Self {
        AudioTicks { last: Vec::new() }
    }
}

impl<K: PartialEq> AudioTicks<K> {
    /// The most engines remembered.
    pub const MAX_ENGINES: usize = 16;

    /// Nothing ticked yet.
    pub fn new() -> AudioTicks<K> {
        AudioTicks { last: Vec::new() }
    }

    /// Whether the engine `key` is due a tick for the frame of `timestamp_ms` ([`audio_tick_due`]).
    pub fn due(&self, key: &K, timestamp_ms: f64) -> bool {
        audio_tick_due(self.last.iter().find(|(k, _)| k == key).map(|(_, t)| *t), timestamp_ms)
    }

    /// The engine `key` was ticked for the frame of `timestamp_ms`.
    pub fn ticked(&mut self, key: K, timestamp_ms: f64) {
        if let Some(i) = self.last.iter().position(|(k, _)| *k == key) {
            self.last.remove(i);
        } else if self.last.len() >= Self::MAX_ENGINES {
            self.last.remove(0);
        }
        self.last.push((key, timestamp_ms));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_audio_engine_of_the_page_is_ticked_once_per_frame() {
        let mut ticks = AudioTicks::new();
        assert!(ticks.due(&"a", 16.7) && ticks.due(&"b", 16.7));
        ticks.ticked("a", 16.7);
        assert!(!ticks.due(&"a", 16.7), "a second canvas sharing engine a");
        assert!(ticks.due(&"b", 16.7), "another host's own engine is ticked too");
        ticks.ticked("b", 16.7);
        assert!(!ticks.due(&"b", 16.7));
        assert!(ticks.due(&"a", 33.4) && ticks.due(&"b", 33.4));
        for i in 0..40 {
            ticks.ticked(format!("{i}").leak() as &str, 1.0);
        }
        assert!(ticks.last.len() <= AudioTicks::<&str>::MAX_ENGINES);
    }

    #[test]
    fn the_geometry_is_the_frames_css_size_and_surface_ratio() {
        // A plain canvas: 800 x 450 CSS pixels at ratio 2, a 1600 x 900 surface.
        assert_eq!(canvas_geometry(1600, 900, 800.0, 450.0, 2.0), CanvasGeometry { css_width: 800.0, css_height: 450.0, pixel_ratio: 2.0 });
        // 5120 x 2880 CSS pixels at ratio 2: the host made the surface 8192 x 4608 (one factor, 0.8,
        // on both sides), so the frame's surface ratio is 1.6 - the real CSS size, one ratio.
        let g = canvas_geometry(8192, 4608, 5120.0, 2880.0, 1.6);
        assert_eq!((g.css_width, g.css_height, g.pixel_ratio), (5120.0, 2880.0, 1.6));
        assert!((g.css_width * g.pixel_ratio - 8192.0).abs() < 0.01 && (g.css_height * g.pixel_ratio - 4608.0).abs() < 0.01, "the presentation fits the surface on both axes");
        // A frame without a CSS size or ratio: the surface size over the ratio.
        assert_eq!(canvas_geometry(1600, 900, 0.0, f64::NAN, 2.0), CanvasGeometry { css_width: 800.0, css_height: 450.0, pixel_ratio: 2.0 });
        assert_eq!(canvas_geometry(640, 360, 640.0, 360.0, 0.0).pixel_ratio, 1.0);
    }

    #[test]
    fn frames_and_sizes_are_made_safe() {
        assert_eq!(frame_time(3, 1.5, 0.016), FrameTime::new(3, 1.5, 0.016));
        assert_eq!(frame_time(1, f64::NAN, -1.0), FrameTime::new(1, 0.0, 0.0));
        assert_eq!(css_size(1600, 900, 2.0), (800.0, 450.0, 2.0));
        assert_eq!(css_size(640, 360, 0.0), (640.0, 360.0, 1.0));
    }

    #[test]
    fn the_audio_is_ticked_once_per_animation_frame() {
        assert!(audio_tick_due(None, 16.7));
        assert!(!audio_tick_due(Some(16.7), 16.7), "a second canvas in the same frame");
        assert!(audio_tick_due(Some(16.7), 33.4));
        assert!(!audio_tick_due(None, f64::NAN));
    }
}

//! MODE B, THE PIXEL-FRAME PRESENTER: the game draws its own picture into a byte buffer - here a 160 x 100 "plasma"
//! in the 256-colour INDEXED format, its palette cycling - and hands a frame over at a fixed tic rate (35 a second,
//! as many retro engines) through the engine's presenter; the browser module uploads it into one texture and the
//! engine letterboxes it (NearestNeighbor: every pixel a sharp square). Keys: P switches the palette, F the format
//! (indexed or RGBA).

use codebrix_gameengine::browser_support::pixel_frames::PixelFrameHost;
use codebrix_gameengine::draw::DrawList;
use codebrix_gameengine::input::keyboard::KeyCode;
use codebrix_gameengine::math::Color;
use codebrix_gameengine::pixel_frame::{FrameOrientation, PixelFrameFormat, PixelFramePresenter, PixelFrameScaleMode};
use codebrix_gameengine::presentation::{RenderResolution, RenderScalingFilter};
use codebrix_gameengine::{Engine, EngineConfiguration, FixedUpdateStep, FrameTime, Game};

use super::hud;

/// The frame's size.
pub const FRAME_W: u32 = 160;
/// Its height.
pub const FRAME_H: u32 = 100;
/// Frames a second the game hands over.
pub const TIC_RATE: f64 = 35.0;

/// The engine's configuration: the render resolution IS the frame's size; the fixed step at the tic rate.
pub fn configuration() -> EngineConfiguration {
    EngineConfiguration { render_resolution: RenderResolution::Fixed { width: FRAME_W, height: FRAME_H }, scaling_filter: RenderScalingFilter::NearestNeighbor, fixed_update_rate: TIC_RATE, wait_for_start_action: false, clear_color: Color::BLACK, ..EngineConfiguration::default() }
}

/// The game.
pub struct PixelGame {
    presenter: PixelFramePresenter,
    host: PixelFrameHost,
    hud: DrawList,
    tic: u64,
    /// Frames handed over.
    pub frames_presented: u64,
    /// Frame uploads the browser module made.
    pub uploads: u64,
    /// Whether frames are RGBA (else indexed).
    pub rgba: bool,
    /// Which palette.
    pub warm: bool,
}

impl Default for PixelGame {
    fn default() -> Self {
        let mut g = PixelGame { presenter: PixelFramePresenter::new(), host: PixelFrameHost::new(), hud: DrawList::new(), tic: 0, frames_presented: 0, uploads: 0, rgba: false, warm: true };
        g.configure();
        g
    }
}

impl PixelGame {
    fn configure(&mut self) {
        let format = if self.rgba { PixelFrameFormat::Rgba8888 } else { PixelFrameFormat::Indexed8 };
        let _ = self.presenter.configure(FRAME_W, FRAME_H, format, FrameOrientation::Identity, PixelFrameScaleMode::Fit, RenderScalingFilter::NearestNeighbor);
        self.palette();
    }

    fn palette(&mut self) {
        let mut p = [Color::BLACK; 256];
        for (i, c) in p.iter_mut().enumerate() {
            let t = i as f32 / 255.0 * std::f32::consts::TAU;
            let (r, g, b) = if self.warm { (0.5 + 0.5 * t.sin(), 0.5 + 0.5 * (t + 2.0).sin() * 0.6, 0.3 + 0.3 * (t + 4.0).sin()) } else { (0.2 + 0.2 * t.sin(), 0.5 + 0.5 * (t + 1.0).sin(), 0.6 + 0.4 * (t + 3.0).sin()) };
            *c = Color::rgb((r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8);
        }
        self.presenter.set_palette(p);
    }

    fn plasma(&self, x: u32, y: u32) -> u8 {
        let t = self.tic as f32 / TIC_RATE as f32;
        let (fx, fy) = (x as f32 / 16.0, y as f32 / 12.0);
        let v = (fx + t).sin() + (fy * 1.3 - t * 0.7).sin() + ((fx + fy + t * 0.5).sin()) + ((fx * fx + fy * fy).sqrt() * 1.2 - t).sin();
        ((v + 4.0) / 8.0 * 255.0) as u8
    }
}

impl Game for PixelGame {
    fn on_fixed_update(&mut self, engine: &mut Engine, _step: FixedUpdateStep) {
        if engine.input.keyboard.was_pressed_this_frame(KeyCode::KeyP) {
            self.warm = !self.warm;
            self.palette();
        }
        if engine.input.keyboard.was_pressed_this_frame(KeyCode::KeyF) {
            self.rgba = !self.rgba;
            self.configure();
        }
        // One frame per tic (the fixed step runs at the tic rate).
        self.tic += 1;
        let mut frame = Vec::with_capacity((FRAME_W * FRAME_H * if self.rgba { 4 } else { 1 }) as usize);
        for y in 0..FRAME_H {
            for x in 0..FRAME_W {
                let i = self.plasma(x, y).wrapping_add((self.tic * 2) as u8);
                if self.rgba {
                    let c = self.presenter.palette()[i as usize];
                    frame.extend_from_slice(&[c.r, c.g, c.b, 255]);
                } else {
                    frame.push(i);
                }
            }
        }
        if self.presenter.present_frame(&frame).is_ok() {
            self.frames_presented += 1;
        }
    }

    fn on_render(&mut self, engine: &mut Engine, _frame: &FrameTime) {
        if let Ok(true) = self.host.update(&mut self.presenter, &mut engine.managers.textures) {
            self.uploads = self.host.uploads();
        }
        if let Some(snapshot) = self.host.draw(engine.render_size()) {
            engine.submit(self.host.z_order, snapshot);
        }
        let l = &mut self.hud;
        l.clear();
        hud::line(l, &format!("{} {}  frames {}", if self.rgba { "RGBA" } else { "indexed" }, if self.warm { "warm" } else { "cool" }, self.frames_presented), 3.0, 5.0, 6.0, Color::WHITE);
        let snapshot = l.publish();
        engine.submit(self.host.z_order + 1, snapshot);
    }
}

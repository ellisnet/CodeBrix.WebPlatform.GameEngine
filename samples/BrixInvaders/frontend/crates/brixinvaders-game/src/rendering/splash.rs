//! The game's own splash, composed from the Kenney content as DRAW COMMANDS (the desktop game
//! composes a picture once; here the same composition is drawn each frame): a sky, a planet
//! rising from the bottom, the invasion fleet as a silhouette against it, and the title in the
//! Kenney future font. It fades in for 0.6 s, holds for 2.6 s and fades out for 0.6 s, then the
//! session goes on to the title.

use brixinvaders_rules::{EnemyColour, EnemyRole, GameRandom, RandomSource};
use codebrix_gameengine::draw::TextAlign;

use super::frame::{Face, FrameLists, Layer};
use super::sprite_catalog;
use crate::credits::CREDIT_LINE;

/// The fade-in.
pub const FADE_IN_SECONDS: f64 = 0.6;
/// The hold.
pub const HOLD_SECONDS: f64 = 2.6;
/// The fade-out.
pub const FADE_OUT_SECONDS: f64 = 0.6;
/// The whole splash.
pub const TOTAL_SECONDS: f64 = FADE_IN_SECONDS + HOLD_SECONDS + FADE_OUT_SECONDS;

/// The title text, on the splash and the title screen.
pub const GAME_TITLE: &str = "BRIXINVADERS";

const WIDTH: f64 = 1280.0;
const HEIGHT: f64 = 720.0;

/// The splash's opacity `seconds` after it began (0 before and after).
pub fn alpha_at(seconds: f64) -> f64 {
    if !(0.0..TOTAL_SECONDS).contains(&seconds) {
        0.0
    } else if seconds < FADE_IN_SECONDS {
        seconds / FADE_IN_SECONDS
    } else if seconds < FADE_IN_SECONDS + HOLD_SECONDS {
        1.0
    } else {
        (TOTAL_SECONDS - seconds) / FADE_OUT_SECONDS
    }
}

/// Whether the splash is over `seconds` after it began.
pub fn is_complete(seconds: f64) -> bool {
    seconds >= TOTAL_SECONDS
}

fn lerp(a: u8, b: u8, t: f64) -> u32 {
    (f64::from(a) + (f64::from(b) - f64::from(a)) * t).round() as u32
}

fn rgba(r: u32, g: u32, b: u32, a: u32) -> u32 {
    (a << 24) | (r << 16) | (g << 8) | b
}

/// Draws the splash into the overlay at `alpha`.
pub fn paint(frame: &mut FrameLists, alpha: f64) {
    if alpha <= 0.0 {
        return;
    }
    // The sky: a three-stop gradient as bands.
    let bands = 24;
    for i in 0..bands {
        let t = f64::from(i) / f64::from(bands - 1);
        let (from, to, u) = if t < 0.5 { ([4u8, 6, 20], [18u8, 10, 44], t * 2.0) } else { ([18, 10, 44], [40, 16, 60], (t - 0.5) * 2.0) };
        let colour = rgba(lerp(from[0], to[0], u), lerp(from[1], to[1], u), lerp(from[2], to[2], u), 255);
        let band = HEIGHT / f64::from(bands);
        frame.rectangle(Layer::Overlay, WIDTH / 2.0, band * (f64::from(i) + 0.5), WIDTH, band + 1.0, colour, 0, 0.0, 0.0, alpha);
    }
    let mut random = GameRandom::new(4242);
    for _ in 0..260 {
        let a = 60 + random.next_int(170) as u32;
        let (x, y, r) = (random.next_double() * WIDTH, random.next_double() * HEIGHT, 0.5 + random.next_double() * 1.4);
        frame.circle(Layer::Overlay, x, y, r, rgba(220, 230, 255, a), alpha);
    }
    // The planet, with a glow behind it.
    frame.circle(Layer::Overlay, WIDTH / 2.0, 1150.0, 760.0, rgba(120, 180, 255, 40), alpha);
    frame.image(Layer::Overlay, sprite_catalog::planet(7), WIDTH / 2.0, 1160.0, 1240.0, 1240.0, 0.0, alpha);
    // The fleet, as a silhouette with a cyan rim.
    for row in 0..4 {
        let columns = 11 - row;
        let size = 50.0 + f64::from(row) * 6.0;
        for column in 0..columns {
            let role = EnemyRole::ALL[((row + column) % 5) as usize];
            let colour = EnemyColour::ALL[(row % 4) as usize];
            let key = sprite_catalog::enemy(role, colour);
            let x = (WIDTH / 2.0) + ((f64::from(column) - (f64::from(columns - 1) / 2.0)) * (size + 26.0));
            let y = 330.0 + f64::from(row) * (size + 12.0);
            frame.image_tinted(Layer::Overlay, &key, x, y - 2.0, size, size, rgba(92, 225, 255, 255), alpha * 110.0 / 255.0);
            frame.image_tinted(Layer::Overlay, &key, x, y, size, size, rgba(10, 8, 24, 255), alpha * 235.0 / 255.0);
        }
    }
    // The title.
    frame.text(GAME_TITLE, (WIDTH / 2.0) + 5.0, 180.0, Face::Future, 112.0, rgba(0, 0, 0, 170), TextAlign::Center, alpha);
    frame.text(GAME_TITLE, WIDTH / 2.0, 175.0, Face::Future, 116.0, rgba(92, 225, 255, 90), TextAlign::Center, alpha);
    frame.text(GAME_TITLE, WIDTH / 2.0, 175.0, Face::Future, 112.0, rgba(236, 246, 255, 255), TextAlign::Center, alpha);
    frame.text(CREDIT_LINE, WIDTH / 2.0, 255.0, Face::Thin, 22.0, rgba(180, 200, 230, 255), TextAlign::Center, alpha);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{has_text, TestImages};

    #[test]
    fn the_splash_fades_in_holds_and_fades_out() {
        assert_eq!(alpha_at(-1.0), 0.0);
        assert!((alpha_at(0.3) - 0.5).abs() < 1e-9);
        assert_eq!(alpha_at(2.0), 1.0);
        assert!((alpha_at(3.5) - 0.5).abs() < 1e-9);
        assert_eq!(alpha_at(TOTAL_SECONDS), 0.0);
        assert!(!is_complete(3.7) && is_complete(3.81));
    }

    #[test]
    fn the_splash_draws_the_planet_the_fleet_and_the_title() {
        let images = TestImages::new();
        let mut frame = FrameLists::new(TestImages::new().images);
        paint(&mut frame, 1.0);
        let keys = images.image_keys(&frame.overlay);
        assert!(keys.contains(&sprite_catalog::planet(7).to_string()));
        assert_eq!(keys.iter().filter(|k| k.contains("#enemy")).count(), 2 * (11 + 10 + 9 + 8));
        assert!(has_text(&frame.overlay, GAME_TITLE));
        assert!(frame.images.missing().is_empty());
        let mut none = FrameLists::new(TestImages::new().images);
        paint(&mut none, 0.0);
        assert_eq!(none.overlay.count(), 0);
    }
}

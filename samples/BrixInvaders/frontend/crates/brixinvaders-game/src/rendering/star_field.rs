//! Three parallax star layers scrolling down the playfield: far dots, middle dots and a few near
//! Kenney star sprites. Every position is a pure function of time, so the field never needs
//! updating, only drawing.

use brixinvaders_rules::{playfield, GameRandom, RandomSource};

use super::frame::{FrameLists, Layer};
use super::sprite_catalog;

/// The far layer's star count.
pub const FAR_COUNT: usize = 110;

/// The middle layer's star count.
pub const MIDDLE_COUNT: usize = 55;

/// The near layer's star count.
pub const NEAR_COUNT: usize = 14;

/// The scroll speeds of the three layers, playfield pixels per second at a speed factor of 1.
pub const LAYER_SPEEDS: [f64; 3] = [14.0, 38.0, 90.0];

/// The default layout seed.
pub const DEFAULT_SEED: i32 = 1977;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Star {
    x: f64,
    y: f64,
    layer: usize,
    phase: f64,
    kind: i32,
}

/// The star field (see the module documentation).
#[derive(Clone, Debug, PartialEq)]
pub struct StarField {
    stars: Vec<Star>,
}

impl Default for StarField {
    fn default() -> Self {
        StarField::new(DEFAULT_SEED)
    }
}

impl StarField {
    /// A field laid out from a seed.
    pub fn new(seed: i32) -> StarField {
        let mut random = GameRandom::new(seed);
        let total = FAR_COUNT + MIDDLE_COUNT + NEAR_COUNT;
        let stars = (0..total)
            .map(|i| {
                let layer = if i < FAR_COUNT {
                    0
                } else if i < FAR_COUNT + MIDDLE_COUNT {
                    1
                } else {
                    2
                };
                Star {
                    x: random.next_double() * playfield::WIDTH,
                    y: random.next_double() * playfield::HEIGHT,
                    layer,
                    phase: random.next_double(),
                    kind: random.next_int(3),
                }
            })
            .collect();
        StarField { stars }
    }

    /// The number of stars.
    pub fn len(&self) -> usize {
        self.stars.len()
    }

    /// Whether the field has no stars.
    pub fn is_empty(&self) -> bool {
        self.stars.is_empty()
    }

    /// Adds the stars to the world list for `time` seconds of scrolling.
    pub fn paint(&self, frame: &mut FrameLists, time: f64, speed_factor: f64) {
        for star in &self.stars {
            let y = wrap(star.y + (time * LAYER_SPEEDS[star.layer] * speed_factor), playfield::HEIGHT + 20.0) - 10.0;
            let twinkle = 0.65 + (0.35 * ((time * (1.5 + (star.phase * 2.0))) + (star.phase * 10.0)).sin());
            match star.layer {
                0 => frame.circle(Layer::World, star.x, y, 1.0, 0xFF9D_B4D8, 0.55 * twinkle),
                1 => frame.circle(Layer::World, star.x, y, 1.6, 0xFFE6_EEFF, 0.8 * twinkle),
                _ => frame.image(Layer::World, &sprite_catalog::star(star.kind), star.x, y, 16.0, 16.0, time * 20.0 * (star.phase - 0.5), twinkle),
            }
        }
    }
}

fn wrap(value: f64, period: f64) -> f64 {
    ((value % period) + period) % period
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::TestImages;

    #[test]
    fn the_field_has_three_layers_and_stays_on_the_playfield() {
        let field = StarField::default();
        assert_eq!(field.len(), FAR_COUNT + MIDDLE_COUNT + NEAR_COUNT);
        let images = TestImages::new();
        let mut frame = FrameLists::new(images.images);
        field.paint(&mut frame, 123.4, 1.0);
        assert_eq!(frame.world.count(), field.len());
        assert!(frame.images.missing().is_empty());
        for command in frame.world.commands() {
            if let codebrix_gameengine::draw::DrawCommand::Circle(c) = command {
                assert!(c.center.y >= -10.0 && c.center.y <= playfield::HEIGHT as f32 + 10.0);
            }
        }
    }

    #[test]
    fn the_field_is_a_pure_function_of_time() {
        let mut a = FrameLists::default();
        let mut b = FrameLists::default();
        StarField::new(5).paint(&mut a, 7.0, 0.5);
        StarField::new(5).paint(&mut b, 7.0, 0.5);
        assert_eq!(a.world.commands(), b.world.commands());
    }
}

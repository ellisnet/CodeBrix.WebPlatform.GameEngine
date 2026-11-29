//! The engine's own small maths types: [`Vector2`], [`Point`], [`Size`], [`SizeF`],
//! [`Rectangle`], [`RectangleF`], [`Color`] and [`Transform2D`], with angle helpers.
//!
//! They carry the .NET names (System.Numerics and System.Drawing), so a file that also imports
//! the canvas crate's glam-based `math` never sees two `Vec2`s. They are plain `Copy` values with
//! `pub` fields: every one is readable and settable.
//!
//! Screen and world positions are pixels with y pointing DOWN. Angles are DEGREES, CLOCKWISE
//! (y down), wherever the .NET engine uses degrees.

mod color;
mod rect;
mod transform;
mod vector;

pub use color::Color;
pub use rect::{Rectangle, RectangleF};
pub use transform::Transform2D;
pub use vector::{Point, Size, SizeF, Vector2};

/// Degrees to radians.
pub fn degrees_to_radians(degrees: f32) -> f32 {
    degrees * (std::f32::consts::PI / 180.0)
}

/// Radians to degrees.
pub fn radians_to_degrees(radians: f32) -> f32 {
    radians * (180.0 / std::f32::consts::PI)
}

/// Whether two numbers differ by no more than `epsilon` (NaN is never equal).
pub fn approx_eq(a: f32, b: f32, epsilon: f32) -> bool {
    (a - b).abs() <= epsilon
}

/// A finite number, or 0 for NaN and the infinities (how the engine treats a bad input number).
pub fn finite_or_zero(value: f64) -> f64 {
    if value.is_finite() {
        value
    } else {
        0.0
    }
}

/// `value` clamped to `0.0..=1.0`; NaN becomes 0.
pub fn clamp01(value: f32) -> f32 {
    if value.is_nan() {
        0.0
    } else {
        value.clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn degrees_and_radians_round_trip() {
        assert!(approx_eq(degrees_to_radians(180.0), std::f32::consts::PI, 1e-6));
        assert!(approx_eq(radians_to_degrees(std::f32::consts::FRAC_PI_2), 90.0, 1e-4));
    }

    #[test]
    fn approx_eq_never_matches_nan() {
        assert!(!approx_eq(f32::NAN, f32::NAN, 1.0));
        assert!(approx_eq(1.0, 1.05, 0.1));
    }

    #[test]
    fn finite_or_zero_replaces_bad_numbers() {
        assert_eq!(finite_or_zero(f64::NAN), 0.0);
        assert_eq!(finite_or_zero(f64::INFINITY), 0.0);
        assert_eq!(finite_or_zero(f64::NEG_INFINITY), 0.0);
        assert_eq!(finite_or_zero(-2.5), -2.5);
    }

    #[test]
    fn clamp01_handles_nan_and_range() {
        assert_eq!(clamp01(f32::NAN), 0.0);
        assert_eq!(clamp01(-1.0), 0.0);
        assert_eq!(clamp01(2.0), 1.0);
        assert_eq!(clamp01(0.25), 0.25);
    }
}

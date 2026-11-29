//! The maths types the crate uses: the game engine's own [`Vector2`], [`SizeF`], [`RectangleF`] and
//! [`Color`] (`codebrix_gameengine::math`), re-exported, so that a table's positions and colours are
//! the engine's values with no conversion. Positions are table units (the engine's playfield pixels
//! when the table is drawn 1:1); angles are DEGREES, CLOCKWISE (y points down), as the engine's draw
//! lists use.
//!
//! The few helpers the table needs beyond the engine's methods are here: [`GOLD`] (the .NET
//! add-on's highlight colour) and the small extension traits the crate uses internally.

pub use codebrix_gameengine::math::{Color, RectangleF, SizeF, Vector2};

/// The gold of the .NET add-on's highlights (selection, drop target, held dice).
pub const GOLD: Color = Color::from_rgba(255, 215, 0, 255);

/// What the crate needs of a rectangle beyond the engine's methods.
pub(crate) trait RectangleExt {
    /// The smallest rectangle holding this one and the point.
    fn union_point(&self, point: Vector2) -> RectangleF;
    /// Whether every part is finite and the width and height are greater than zero (what an
    /// area's bounds must be).
    fn is_valid_area(&self) -> bool;
}

impl RectangleExt for RectangleF {
    fn union_point(&self, point: Vector2) -> RectangleF {
        RectangleF::from_ltrb(
            self.left().min(point.x),
            self.top().min(point.y),
            self.right().max(point.x),
            self.bottom().max(point.y),
        )
    }

    fn is_valid_area(&self) -> bool {
        self.x.is_finite()
            && self.y.is_finite()
            && self.right().is_finite()
            && self.bottom().is_finite()
            && self.width > 0.0
            && self.height > 0.0
    }
}

/// What the crate needs of a size beyond the engine's methods.
pub(crate) trait SizeExt {
    /// Whether both sides are finite and greater than zero.
    fn is_positive(&self) -> bool;
}

impl SizeExt for SizeF {
    fn is_positive(&self) -> bool {
        self.width.is_finite() && self.height.is_finite() && self.width > 0.0 && self.height > 0.0
    }
}

/// What the crate needs of a vector beyond the engine's methods.
pub(crate) trait VectorExt {
    /// The squared distance to another point.
    fn distance_squared(&self, other: Vector2) -> f32;
}

impl VectorExt for Vector2 {
    fn distance_squared(&self, other: Vector2) -> f32 {
        (*self - other).length_squared()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_engine_s_types_behave_as_the_table_expects() {
        let a = Vector2::new(1.0, 2.0);
        let b = Vector2::new(4.0, 6.0);
        assert_eq!(a.distance(b), 5.0);
        assert_eq!(a.distance_squared(b), 25.0);
        let r = RectangleF::from_ltrb(10.0, 20.0, 30.0, 60.0);
        assert_eq!(r, RectangleF::new(10.0, 20.0, 20.0, 40.0));
        assert!(r.contains(Vector2::new(10.0, 20.0)));
        assert!(!r.contains(Vector2::new(30.0, 30.0)));
        assert!(!r.contains(Vector2::new(15.0, 60.0)));
        assert_eq!(r.center(), Vector2::new(20.0, 40.0));
    }

    #[test]
    fn union_point_and_validity() {
        assert_eq!(
            RectangleF::new(-4.0, -4.0, 2.0, 2.0).union_point(Vector2::ZERO),
            RectangleF::from_ltrb(-4.0, -4.0, 0.0, 0.0)
        );
        assert!(RectangleF::new(0.0, 0.0, 10.0, 10.0).is_valid_area());
        assert!(!RectangleF::new(0.0, 0.0, 0.0, 10.0).is_valid_area());
        assert!(!RectangleF::new(0.0, 0.0, -1.0, 10.0).is_valid_area());
        assert!(!RectangleF::new(f32::INFINITY, 0.0, 1.0, 10.0).is_valid_area());
        assert!(SizeF::new(1.0, 2.0).is_positive());
        assert!(!SizeF::new(1.0, f32::NAN).is_positive());
        assert_eq!(GOLD, Color::from_rgba(255, 215, 0, 255));
    }
}

//! [`Vector2`], [`Point`], [`Size`] and [`SizeF`].

use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

/// A two-dimensional vector of `f32` (System.Numerics' Vector2): a position in pixels or grid
/// cells, a velocity, an offset.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vector2 {
    /// The horizontal component (right is positive).
    pub x: f32,
    /// The vertical component (down is positive in screen and world pixels).
    pub y: f32,
}

impl Vector2 {
    /// (0, 0).
    pub const ZERO: Vector2 = Vector2 { x: 0.0, y: 0.0 };
    /// (1, 1).
    pub const ONE: Vector2 = Vector2 { x: 1.0, y: 1.0 };
    /// (1, 0).
    pub const UNIT_X: Vector2 = Vector2 { x: 1.0, y: 0.0 };
    /// (0, 1).
    pub const UNIT_Y: Vector2 = Vector2 { x: 0.0, y: 1.0 };

    /// A vector from its components.
    pub const fn new(x: f32, y: f32) -> Vector2 {
        Vector2 { x, y }
    }

    /// Both components the same.
    pub const fn splat(value: f32) -> Vector2 {
        Vector2 { x: value, y: value }
    }

    /// The length.
    pub fn length(self) -> f32 {
        self.length_squared().sqrt()
    }

    /// The squared length (no square root).
    pub fn length_squared(self) -> f32 {
        self.x * self.x + self.y * self.y
    }

    /// This vector scaled to length 1; the zero vector (or one too short to scale) stays zero.
    pub fn normalized(self) -> Vector2 {
        let length = self.length();
        if length > f32::EPSILON && length.is_finite() {
            self / length
        } else {
            Vector2::ZERO
        }
    }

    /// The dot product.
    pub fn dot(self, other: Vector2) -> f32 {
        self.x * other.x + self.y * other.y
    }

    /// The distance to another point.
    pub fn distance(self, other: Vector2) -> f32 {
        (other - self).length()
    }

    /// The point `t` of the way from this one to `other` (not clamped).
    pub fn lerp(self, other: Vector2, t: f32) -> Vector2 {
        // Exact at both ends (`a + (b - a) * 1` is not always `b` in floating point).
        if t == 1.0 {
            other
        } else if t == 0.0 {
            self
        } else {
            self + (other - self) * t
        }
    }

    /// This vector rotated by `degrees` CLOCKWISE (y points down).
    pub fn rotated_degrees(self, degrees: f32) -> Vector2 {
        let radians = super::degrees_to_radians(degrees);
        let (sin, cos) = radians.sin_cos();
        Vector2::new(self.x * cos - self.y * sin, self.x * sin + self.y * cos)
    }

    /// Both components made non-negative.
    pub fn abs(self) -> Vector2 {
        Vector2::new(self.x.abs(), self.y.abs())
    }

    /// The smaller of each component.
    pub fn min(self, other: Vector2) -> Vector2 {
        Vector2::new(self.x.min(other.x), self.y.min(other.y))
    }

    /// The larger of each component.
    pub fn max(self, other: Vector2) -> Vector2 {
        Vector2::new(self.x.max(other.x), self.y.max(other.y))
    }

    /// Whether both components are finite numbers.
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }
}

impl Add for Vector2 {
    type Output = Vector2;
    fn add(self, other: Vector2) -> Vector2 {
        Vector2::new(self.x + other.x, self.y + other.y)
    }
}

impl AddAssign for Vector2 {
    fn add_assign(&mut self, other: Vector2) {
        *self = *self + other;
    }
}

impl Sub for Vector2 {
    type Output = Vector2;
    fn sub(self, other: Vector2) -> Vector2 {
        Vector2::new(self.x - other.x, self.y - other.y)
    }
}

impl SubAssign for Vector2 {
    fn sub_assign(&mut self, other: Vector2) {
        *self = *self - other;
    }
}

impl Mul<f32> for Vector2 {
    type Output = Vector2;
    fn mul(self, factor: f32) -> Vector2 {
        Vector2::new(self.x * factor, self.y * factor)
    }
}

impl Mul<Vector2> for Vector2 {
    type Output = Vector2;
    fn mul(self, other: Vector2) -> Vector2 {
        Vector2::new(self.x * other.x, self.y * other.y)
    }
}

impl MulAssign<f32> for Vector2 {
    fn mul_assign(&mut self, factor: f32) {
        *self = *self * factor;
    }
}

impl Div<f32> for Vector2 {
    type Output = Vector2;
    fn div(self, divisor: f32) -> Vector2 {
        Vector2::new(self.x / divisor, self.y / divisor)
    }
}

impl DivAssign<f32> for Vector2 {
    fn div_assign(&mut self, divisor: f32) {
        *self = *self / divisor;
    }
}

impl Neg for Vector2 {
    type Output = Vector2;
    fn neg(self) -> Vector2 {
        Vector2::new(-self.x, -self.y)
    }
}

impl From<(f32, f32)> for Vector2 {
    fn from((x, y): (f32, f32)) -> Vector2 {
        Vector2::new(x, y)
    }
}

/// A point of whole numbers (System.Drawing's Point): a pixel, or a grid cell (column, row).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Point {
    /// The horizontal coordinate (a column for a grid cell).
    pub x: i32,
    /// The vertical coordinate (a row for a grid cell).
    pub y: i32,
}

impl Point {
    /// A point from its coordinates.
    pub const fn new(x: i32, y: i32) -> Point {
        Point { x, y }
    }

    /// The same point as a [`Vector2`].
    pub fn to_vector2(self) -> Vector2 {
        Vector2::new(self.x as f32, self.y as f32)
    }
}

/// A size of whole numbers (System.Drawing's Size).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Size {
    /// The width.
    pub width: i32,
    /// The height.
    pub height: i32,
}

impl Size {
    /// A size from its width and height.
    pub const fn new(width: i32, height: i32) -> Size {
        Size { width, height }
    }

    /// Whether the width or the height is zero or less.
    pub fn is_empty(self) -> bool {
        self.width <= 0 || self.height <= 0
    }

    /// The same size as a [`SizeF`].
    pub fn to_size_f(self) -> SizeF {
        SizeF::new(self.width as f32, self.height as f32)
    }
}

/// A size of `f32` (System.Drawing's SizeF).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SizeF {
    /// The width.
    pub width: f32,
    /// The height.
    pub height: f32,
}

impl SizeF {
    /// A size from its width and height.
    pub const fn new(width: f32, height: f32) -> SizeF {
        SizeF { width, height }
    }

    /// Whether the width or the height is zero or less (or not a number).
    pub fn is_empty(self) -> bool {
        !(self.width > 0.0 && self.height > 0.0)
    }

    /// The size as a vector (width, height).
    pub fn to_vector2(self) -> Vector2 {
        Vector2::new(self.width, self.height)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::approx_eq;

    #[test]
    fn arithmetic_works_component_wise() {
        let a = Vector2::new(1.0, 2.0);
        let b = Vector2::new(3.0, -4.0);
        assert_eq!(a + b, Vector2::new(4.0, -2.0));
        assert_eq!(a - b, Vector2::new(-2.0, 6.0));
        assert_eq!(a * 2.0, Vector2::new(2.0, 4.0));
        assert_eq!(a * b, Vector2::new(3.0, -8.0));
        assert_eq!(b / 2.0, Vector2::new(1.5, -2.0));
        assert_eq!(-a, Vector2::new(-1.0, -2.0));
        let mut c = a;
        c += b;
        c -= a;
        c *= 2.0;
        c /= 4.0;
        assert_eq!(c, Vector2::new(1.5, -2.0));
    }

    #[test]
    fn length_and_normalize() {
        let v = Vector2::new(3.0, 4.0);
        assert_eq!(v.length(), 5.0);
        assert_eq!(v.length_squared(), 25.0);
        assert!(approx_eq(v.normalized().length(), 1.0, 1e-6));
        assert_eq!(Vector2::ZERO.normalized(), Vector2::ZERO);
        assert_eq!(Vector2::new(f32::NAN, 0.0).normalized(), Vector2::ZERO);
    }

    #[test]
    fn rotation_is_clockwise_with_y_down() {
        let r = Vector2::UNIT_X.rotated_degrees(90.0);
        assert!(approx_eq(r.x, 0.0, 1e-6) && approx_eq(r.y, 1.0, 1e-6));
    }

    #[test]
    fn lerp_dot_distance_min_max() {
        let a = Vector2::new(0.0, 0.0);
        let b = Vector2::new(10.0, 20.0);
        assert_eq!(a.lerp(b, 0.5), Vector2::new(5.0, 10.0));
        assert_eq!(Vector2::new(1.0, 2.0).dot(Vector2::new(3.0, 4.0)), 11.0);
        assert_eq!(Vector2::new(0.0, 0.0).distance(Vector2::new(3.0, 4.0)), 5.0);
        assert_eq!(Vector2::new(1.0, 5.0).min(Vector2::new(2.0, 3.0)), Vector2::new(1.0, 3.0));
        assert_eq!(Vector2::new(1.0, 5.0).max(Vector2::new(2.0, 3.0)), Vector2::new(2.0, 5.0));
        assert_eq!(Vector2::new(-1.0, -2.0).abs(), Vector2::new(1.0, 2.0));
        assert!(!Vector2::new(f32::INFINITY, 0.0).is_finite());
        assert_eq!(Vector2::from((1.0, 2.0)), Vector2::new(1.0, 2.0));
        assert_eq!(Vector2::splat(2.0), Vector2::new(2.0, 2.0));
    }

    #[test]
    fn sizes_report_emptiness() {
        assert!(Size::new(0, 5).is_empty());
        assert!(!Size::new(1, 1).is_empty());
        assert!(SizeF::new(f32::NAN, 1.0).is_empty());
        assert!(!SizeF::new(0.5, 1.0).is_empty());
        assert_eq!(Size::new(2, 3).to_size_f(), SizeF::new(2.0, 3.0));
        assert_eq!(Point::new(2, 3).to_vector2(), Vector2::new(2.0, 3.0));
        assert_eq!(SizeF::new(2.0, 3.0).to_vector2(), Vector2::new(2.0, 3.0));
    }
}

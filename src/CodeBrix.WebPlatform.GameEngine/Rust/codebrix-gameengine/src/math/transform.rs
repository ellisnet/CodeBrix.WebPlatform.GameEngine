//! [`Transform2D`]: a 2D affine transform in System.Numerics' Matrix3x2 layout and order.

use super::{degrees_to_radians, RectangleF, Vector2};

/// A 2D affine transform with the field layout of System.Numerics' Matrix3x2 and its ROW-vector
/// order: a point is transformed as `(x, y, 1) * M`, and `a.then(b)` applies `a` FIRST, then `b`
/// (C#'s `a * b`). The graphics crate's glam `Affine2` composes the other way round; the browser
/// module converts once, at the seam.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform2D {
    /// Row 1, column 1 (x scale / rotation).
    pub m11: f32,
    /// Row 1, column 2.
    pub m12: f32,
    /// Row 2, column 1.
    pub m21: f32,
    /// Row 2, column 2 (y scale / rotation).
    pub m22: f32,
    /// The x translation.
    pub dx: f32,
    /// The y translation.
    pub dy: f32,
}

impl Default for Transform2D {
    fn default() -> Self {
        Transform2D::IDENTITY
    }
}

impl Transform2D {
    /// The transform that changes nothing.
    pub const IDENTITY: Transform2D = Transform2D { m11: 1.0, m12: 0.0, m21: 0.0, m22: 1.0, dx: 0.0, dy: 0.0 };

    /// A move by an offset.
    pub fn translation(offset: Vector2) -> Transform2D {
        Transform2D { dx: offset.x, dy: offset.y, ..Transform2D::IDENTITY }
    }

    /// A scale about the origin.
    pub fn scale(scale: Vector2) -> Transform2D {
        Transform2D { m11: scale.x, m22: scale.y, ..Transform2D::IDENTITY }
    }

    /// A rotation about the origin by `degrees`, CLOCKWISE (y points down).
    pub fn rotation_degrees(degrees: f32) -> Transform2D {
        let (sin, cos) = degrees_to_radians(degrees).sin_cos();
        Transform2D { m11: cos, m12: sin, m21: -sin, m22: cos, dx: 0.0, dy: 0.0 }
    }

    /// A rotation by `degrees` clockwise about a point.
    pub fn rotation_degrees_about(degrees: f32, center: Vector2) -> Transform2D {
        Transform2D::translation(-center)
            .then(Transform2D::rotation_degrees(degrees))
            .then(Transform2D::translation(center))
    }

    /// This transform followed by `next` (C#'s `this * next`).
    pub fn then(self, next: Transform2D) -> Transform2D {
        Transform2D {
            m11: self.m11 * next.m11 + self.m12 * next.m21,
            m12: self.m11 * next.m12 + self.m12 * next.m22,
            m21: self.m21 * next.m11 + self.m22 * next.m21,
            m22: self.m21 * next.m12 + self.m22 * next.m22,
            dx: self.dx * next.m11 + self.dy * next.m21 + next.dx,
            dy: self.dx * next.m12 + self.dy * next.m22 + next.dy,
        }
    }

    /// A point through the transform (translation applied).
    pub fn transform_point(self, point: Vector2) -> Vector2 {
        Vector2::new(
            point.x * self.m11 + point.y * self.m21 + self.dx,
            point.x * self.m12 + point.y * self.m22 + self.dy,
        )
    }

    /// A direction through the transform (no translation).
    pub fn transform_vector(self, vector: Vector2) -> Vector2 {
        Vector2::new(vector.x * self.m11 + vector.y * self.m21, vector.x * self.m12 + vector.y * self.m22)
    }

    /// The determinant of the 2x2 part.
    pub fn determinant(self) -> f32 {
        self.m11 * self.m22 - self.m12 * self.m21
    }

    /// The inverse, or `None` when the transform cannot be undone (a zero scale).
    pub fn inverse(self) -> Option<Transform2D> {
        let det = self.determinant();
        if det.abs() <= f32::EPSILON * 16.0 || !det.is_finite() {
            return None;
        }
        let inv = 1.0 / det;
        let m11 = self.m22 * inv;
        let m12 = -self.m12 * inv;
        let m21 = -self.m21 * inv;
        let m22 = self.m11 * inv;
        Some(Transform2D {
            m11,
            m12,
            m21,
            m22,
            dx: -(self.dx * m11 + self.dy * m21),
            dy: -(self.dx * m12 + self.dy * m22),
        })
    }

    /// Whether this is the identity.
    pub fn is_identity(self) -> bool {
        self == Transform2D::IDENTITY
    }

    /// The axis-aligned box around a transformed rectangle (exact for translations and scales).
    pub fn transform_rect_bounds(self, rect: RectangleF) -> RectangleF {
        let corners = [
            self.transform_point(Vector2::new(rect.left(), rect.top())),
            self.transform_point(Vector2::new(rect.right(), rect.top())),
            self.transform_point(Vector2::new(rect.left(), rect.bottom())),
            self.transform_point(Vector2::new(rect.right(), rect.bottom())),
        ];
        let min = corners.iter().fold(corners[0], |a, b| a.min(*b));
        let max = corners.iter().fold(corners[0], |a, b| a.max(*b));
        RectangleF::from_ltrb(min.x, min.y, max.x, max.y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: Vector2, b: Vector2) -> bool {
        (a.x - b.x).abs() < 1e-4 && (a.y - b.y).abs() < 1e-4
    }

    #[test]
    fn then_applies_the_first_transform_first() {
        let t = Transform2D::scale(Vector2::new(2.0, 2.0)).then(Transform2D::translation(Vector2::new(10.0, 0.0)));
        assert!(close(t.transform_point(Vector2::new(1.0, 1.0)), Vector2::new(12.0, 2.0)));
        let u = Transform2D::translation(Vector2::new(10.0, 0.0)).then(Transform2D::scale(Vector2::new(2.0, 2.0)));
        assert!(close(u.transform_point(Vector2::new(1.0, 1.0)), Vector2::new(22.0, 2.0)));
    }

    #[test]
    fn rotation_is_clockwise() {
        let r = Transform2D::rotation_degrees(90.0);
        assert!(close(r.transform_point(Vector2::UNIT_X), Vector2::new(0.0, 1.0)));
        let about = Transform2D::rotation_degrees_about(180.0, Vector2::new(5.0, 5.0));
        assert!(close(about.transform_point(Vector2::new(6.0, 5.0)), Vector2::new(4.0, 5.0)));
        assert!(close(r.transform_vector(Vector2::UNIT_Y), Vector2::new(-1.0, 0.0)));
    }

    #[test]
    fn inverse_undoes_and_zero_scale_has_none() {
        let t = Transform2D::scale(Vector2::new(2.0, 3.0))
            .then(Transform2D::rotation_degrees(30.0))
            .then(Transform2D::translation(Vector2::new(4.0, -7.0)));
        let p = Vector2::new(3.0, 9.0);
        let back = t.inverse().unwrap().transform_point(t.transform_point(p));
        assert!(close(back, p));
        assert!(Transform2D::scale(Vector2::new(0.0, 1.0)).inverse().is_none());
        assert!(Transform2D::default().is_identity());
        assert_eq!(Transform2D::IDENTITY.determinant(), 1.0);
    }
}

//! Axis-aligned rectangles in world units.

use std::fmt;

/// An axis-aligned rectangle in world units, described by its centre and half extents (the
/// design's `Box`; named `HitBox` here because `Box` is the standard library's heap pointer).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct HitBox {
    /// Centre x.
    pub center_x: f64,
    /// Centre y.
    pub center_y: f64,
    /// Half of the width (zero or positive).
    pub half_width: f64,
    /// Half of the height (zero or positive).
    pub half_height: f64,
}

impl HitBox {
    /// Creates a box from its centre and half extents.
    pub const fn new(center_x: f64, center_y: f64, half_width: f64, half_height: f64) -> Self {
        Self { center_x, center_y, half_width, half_height }
    }

    /// Creates a box from its centre and full size.
    pub fn from_center(center_x: f64, center_y: f64, width: f64, height: f64) -> Self {
        Self::new(center_x, center_y, width / 2.0, height / 2.0)
    }

    /// Left edge.
    pub fn left(&self) -> f64 {
        self.center_x - self.half_width
    }

    /// Right edge.
    pub fn right(&self) -> f64 {
        self.center_x + self.half_width
    }

    /// Top edge.
    pub fn top(&self) -> f64 {
        self.center_y - self.half_height
    }

    /// Bottom edge.
    pub fn bottom(&self) -> f64 {
        self.center_y + self.half_height
    }

    /// Full width.
    pub fn width(&self) -> f64 {
        self.half_width * 2.0
    }

    /// Full height.
    pub fn height(&self) -> f64 {
        self.half_height * 2.0
    }

    /// True when the two boxes overlap with a positive area. Boxes that only touch along an edge
    /// do not intersect.
    pub fn intersects(&self, other: HitBox) -> bool {
        self.left() < other.right()
            && other.left() < self.right()
            && self.top() < other.bottom()
            && other.top() < self.bottom()
    }

    /// True when this box lies completely inside `outer` (edges may touch).
    pub fn is_inside(&self, outer: HitBox) -> bool {
        self.left() >= outer.left()
            && self.right() <= outer.right()
            && self.top() >= outer.top()
            && self.bottom() <= outer.bottom()
    }
}

impl fmt::Display for HitBox {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "HitBox(cx={}, cy={}, w={}, h={})",
            self.center_x,
            self.center_y,
            self.width(),
            self.height()
        )
    }
}

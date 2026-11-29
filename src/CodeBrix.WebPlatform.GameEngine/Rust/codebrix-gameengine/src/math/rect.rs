//! [`Rectangle`] and [`RectangleF`] (System.Drawing's shapes: x, y is the top-left corner).

use super::{Point, Size, SizeF, Vector2};

/// A rectangle of whole numbers: x, y is the top-left corner.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Rectangle {
    /// The left edge.
    pub x: i32,
    /// The top edge.
    pub y: i32,
    /// The width.
    pub width: i32,
    /// The height.
    pub height: i32,
}

impl Rectangle {
    /// A rectangle from its top-left corner and its size.
    pub const fn new(x: i32, y: i32, width: i32, height: i32) -> Rectangle {
        Rectangle { x, y, width, height }
    }

    /// The right edge (x + width, excluded).
    pub fn right(self) -> i32 {
        self.x + self.width
    }

    /// The bottom edge (y + height, excluded).
    pub fn bottom(self) -> i32 {
        self.y + self.height
    }

    /// The top-left corner.
    pub fn location(self) -> Point {
        Point::new(self.x, self.y)
    }

    /// The size.
    pub fn size(self) -> Size {
        Size::new(self.width, self.height)
    }

    /// Whether the width or height is zero or less.
    pub fn is_empty(self) -> bool {
        self.width <= 0 || self.height <= 0
    }

    /// Whether the point lies inside (the right and bottom edges are outside).
    pub fn contains(self, point: Point) -> bool {
        point.x >= self.x && point.y >= self.y && point.x < self.right() && point.y < self.bottom()
    }

    /// The same rectangle in `f32`.
    pub fn to_rectangle_f(self) -> RectangleF {
        RectangleF::new(self.x as f32, self.y as f32, self.width as f32, self.height as f32)
    }
}

/// A rectangle of `f32`: x, y is the top-left corner (the same field shape as the graphics
/// crate's `RectangleF`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RectangleF {
    /// The left edge.
    pub x: f32,
    /// The top edge.
    pub y: f32,
    /// The width.
    pub width: f32,
    /// The height.
    pub height: f32,
}

impl RectangleF {
    /// The empty rectangle at the origin.
    pub const EMPTY: RectangleF = RectangleF { x: 0.0, y: 0.0, width: 0.0, height: 0.0 };

    /// A rectangle from its top-left corner and its size.
    pub const fn new(x: f32, y: f32, width: f32, height: f32) -> RectangleF {
        RectangleF { x, y, width, height }
    }

    /// A rectangle from its left, top, right and bottom edges.
    pub fn from_ltrb(left: f32, top: f32, right: f32, bottom: f32) -> RectangleF {
        RectangleF::new(left, top, right - left, bottom - top)
    }

    /// A rectangle of the given size centred on a point.
    pub fn from_center(center: Vector2, width: f32, height: f32) -> RectangleF {
        RectangleF::new(center.x - width / 2.0, center.y - height / 2.0, width, height)
    }

    /// The left edge.
    pub fn left(self) -> f32 {
        self.x
    }

    /// The top edge.
    pub fn top(self) -> f32 {
        self.y
    }

    /// The right edge (x + width).
    pub fn right(self) -> f32 {
        self.x + self.width
    }

    /// The bottom edge (y + height).
    pub fn bottom(self) -> f32 {
        self.y + self.height
    }

    /// The centre.
    pub fn center(self) -> Vector2 {
        Vector2::new(self.x + self.width / 2.0, self.y + self.height / 2.0)
    }

    /// The top-left corner.
    pub fn location(self) -> Vector2 {
        Vector2::new(self.x, self.y)
    }

    /// The size.
    pub fn size(self) -> SizeF {
        SizeF::new(self.width, self.height)
    }

    /// Whether the width or height is zero or less (or not a number).
    pub fn is_empty(self) -> bool {
        !(self.width > 0.0 && self.height > 0.0)
    }

    /// Whether the point lies inside: the left and top edges are inside, the right and bottom
    /// edges outside (so two touching rectangles never both contain a point).
    pub fn contains(self, point: Vector2) -> bool {
        point.x >= self.x && point.y >= self.y && point.x < self.right() && point.y < self.bottom()
    }

    /// Whether the two rectangles overlap (touching edges do not count; empty ones never do).
    pub fn intersects(self, other: RectangleF) -> bool {
        !self.is_empty()
            && !other.is_empty()
            && self.x < other.right()
            && other.x < self.right()
            && self.y < other.bottom()
            && other.y < self.bottom()
    }

    /// The overlap of the two rectangles, or `None` when they do not overlap.
    pub fn intersection(self, other: RectangleF) -> Option<RectangleF> {
        if !self.intersects(other) {
            return None;
        }
        Some(RectangleF::from_ltrb(
            self.x.max(other.x),
            self.y.max(other.y),
            self.right().min(other.right()),
            self.bottom().min(other.bottom()),
        ))
    }

    /// The smallest rectangle holding both (an empty one adds nothing).
    pub fn union(self, other: RectangleF) -> RectangleF {
        if self.is_empty() {
            return other;
        }
        if other.is_empty() {
            return self;
        }
        RectangleF::from_ltrb(
            self.x.min(other.x),
            self.y.min(other.y),
            self.right().max(other.right()),
            self.bottom().max(other.bottom()),
        )
    }

    /// Grown by `dx` on the left and right and `dy` on the top and bottom (negative shrinks).
    pub fn inflate(self, dx: f32, dy: f32) -> RectangleF {
        RectangleF::new(self.x - dx, self.y - dy, self.width + 2.0 * dx, self.height + 2.0 * dy)
    }

    /// Moved by an offset.
    pub fn offset(self, by: Vector2) -> RectangleF {
        RectangleF::new(self.x + by.x, self.y + by.y, self.width, self.height)
    }

    /// The same rectangle rounded outwards to whole pixels.
    pub fn to_rectangle_outer(self) -> Rectangle {
        let left = self.x.floor() as i32;
        let top = self.y.floor() as i32;
        let right = self.right().ceil() as i32;
        let bottom = self.bottom().ceil() as i32;
        Rectangle::new(left, top, right - left, bottom - top)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rectangle_edges_and_contains() {
        let r = Rectangle::new(1, 2, 3, 4);
        assert_eq!((r.right(), r.bottom()), (4, 6));
        assert!(r.contains(Point::new(1, 2)));
        assert!(!r.contains(Point::new(4, 2)));
        assert!(!r.contains(Point::new(1, 6)));
        assert!(Rectangle::new(0, 0, 0, 5).is_empty());
        assert_eq!(r.location(), Point::new(1, 2));
        assert_eq!(r.size(), Size::new(3, 4));
        assert_eq!(r.to_rectangle_f(), RectangleF::new(1.0, 2.0, 3.0, 4.0));
    }

    #[test]
    fn contains_is_half_open() {
        let r = RectangleF::new(0.0, 0.0, 10.0, 10.0);
        assert!(r.contains(Vector2::new(0.0, 0.0)));
        assert!(r.contains(Vector2::new(9.99, 9.99)));
        assert!(!r.contains(Vector2::new(10.0, 5.0)));
        assert!(!r.contains(Vector2::new(5.0, 10.0)));
        assert!(!r.contains(Vector2::new(-0.01, 5.0)));
    }

    #[test]
    fn intersection_and_union() {
        let a = RectangleF::new(0.0, 0.0, 10.0, 10.0);
        let b = RectangleF::new(5.0, 5.0, 10.0, 10.0);
        assert!(a.intersects(b));
        assert_eq!(a.intersection(b), Some(RectangleF::new(5.0, 5.0, 5.0, 5.0)));
        let touching = RectangleF::new(10.0, 0.0, 5.0, 5.0);
        assert!(!a.intersects(touching));
        assert_eq!(a.intersection(touching), None);
        assert_eq!(a.union(b), RectangleF::new(0.0, 0.0, 15.0, 15.0));
        assert_eq!(RectangleF::EMPTY.union(b), b);
        assert_eq!(a.union(RectangleF::EMPTY), a);
        assert!(!RectangleF::EMPTY.intersects(a));
    }

    #[test]
    fn construction_helpers() {
        let r = RectangleF::from_center(Vector2::new(10.0, 10.0), 4.0, 2.0);
        assert_eq!(r, RectangleF::new(8.0, 9.0, 4.0, 2.0));
        assert_eq!(r.center(), Vector2::new(10.0, 10.0));
        assert_eq!(RectangleF::from_ltrb(1.0, 2.0, 4.0, 6.0), RectangleF::new(1.0, 2.0, 3.0, 4.0));
        assert_eq!(r.inflate(1.0, 1.0), RectangleF::new(7.0, 8.0, 6.0, 4.0));
        assert_eq!(r.offset(Vector2::new(1.0, -1.0)), RectangleF::new(9.0, 8.0, 4.0, 2.0));
        assert_eq!(RectangleF::new(0.5, 0.5, 1.0, 1.0).to_rectangle_outer(), Rectangle::new(0, 0, 2, 2));
        assert_eq!((r.left(), r.top()), (8.0, 9.0));
        assert_eq!(r.location(), Vector2::new(8.0, 9.0));
        assert_eq!(r.size(), SizeF::new(4.0, 2.0));
        assert!(RectangleF::new(0.0, 0.0, f32::NAN, 1.0).is_empty());
    }
}

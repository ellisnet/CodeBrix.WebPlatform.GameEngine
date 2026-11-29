//! The seven coordinate systems of a scene layer: [`CoordinateSystemType`] (Orthogonal,
//! IsometricRhombic, IsometricAxial, HexAxialFlatTop, HexAxialPointedTop, ObliqueRight,
//! ObliqueLeft, with the .NET numbers), grid to world pixels and back, the cell under a world
//! point, tile footprints, layer bounds, neighbours ([`CardinalDirection`]) and the range of cells
//! a world rectangle can touch (for culling).
//!
//! THE ANCHOR. [`grid_to_world_px`] gives the TOP-LEFT corner of a tile's bounding box (a box the
//! size of the layer's tile, `W x H`); tile art is drawn into that box. On orthogonal layers this
//! is the cell's corner, as the .NET engine's `OriginPx` ("world origin of tile (0,0)") implies.
//! The functions here are relative to the layer's origin; [`crate::scene::SceneLayer`] adds it.
//!
//! THE SYSTEMS, for a tile of `W x H` pixels (grid `(gx, gy)` = column, row; fractions allowed):
//!
//! | System | Anchor (world pixels) | Tile footprint |
//! | --- | --- | --- |
//! | Orthogonal | `(gx*W, gy*H)` | the box |
//! | IsometricRhombic | `((gx-gy)*W/2, (gx+gy)*H/2)` (a diamond-shaped map) | a diamond in the box |
//! | IsometricAxial | `(gx*W + gy*W/2, gy*H/2)` (the .NET affine basis) | a diamond in the box |
//! | HexAxialFlatTop | `(gx*3W/4, gy*H + s(gx)*H/2)` (odd columns half a tile lower) | a flat-topped hexagon |
//! | HexAxialPointedTop | `(gx*W + s(gy)*W/2, gy*3H/4)` (odd rows half a tile right) | a pointed hexagon |
//! | ObliqueRight | `(gx*W/2 + gy*W/2, gy*H)` (rows step down and right) | a parallelogram |
//! | ObliqueLeft | `(gx*W/2 - gy*W/2, gy*H)` (rows step down and left) | a parallelogram |
//!
//! `s(x)` is the hex STAGGER: 0 on even, 1 on odd columns (rows), and linear in between, so a
//! FRACTIONAL hex position gives an interpolated anchor (a sprite tweening across a hex layer
//! moves smoothly), as the .NET engine documents. Integer positions sit exactly on the cells.
//!
//! The oblique footprint is a parallelogram whose top edge is half the tile width and whose rows
//! shear by half the tile width, so it fills the tile's bounding box with transparent corners
//! (DESIGN: the .NET documents say "a sheared square lattice whose art fits the footprint with
//! transparent bounding-box corners" without giving the shear; this one is UNVERIFIED against the
//! .NET engine's numbers - check before sharing oblique maps between the engines). The isometric
//! and hex formulas are the documented ones. No system rounds to whole pixels: every conversion
//! here is exact and [`world_px_to_grid`] is the exact inverse of [`grid_to_world_px`].

use crate::math::{Point, RectangleF, SizeF, Vector2};

/// The coordinate system of a scene layer (the .NET `CoordinateSystemTypes`, with its numbers).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CoordinateSystemType {
    /// A plain grid of boxes.
    #[default]
    Orthogonal = 0,
    /// Classic diamond isometric: columns run down-right, rows down-left; the map is a diamond.
    IsometricRhombic = 1,
    /// Isometric with an affine basis: columns run right, rows down-right by half a tile.
    IsometricAxial = 2,
    /// Hexagons with flat tops; odd columns sit half a tile lower.
    HexAxialFlatTop = 3,
    /// Hexagons with pointed tops; odd rows sit half a tile to the right.
    HexAxialPointedTop = 4,
    /// A sheared lattice: columns stay horizontal, rows step down and to the right.
    ObliqueRight = 5,
    /// A sheared lattice: columns stay horizontal, rows step down and to the left.
    ObliqueLeft = 6,
}

impl CoordinateSystemType {
    /// Every system, in number order.
    pub const ALL: [CoordinateSystemType; 7] = [
        CoordinateSystemType::Orthogonal,
        CoordinateSystemType::IsometricRhombic,
        CoordinateSystemType::IsometricAxial,
        CoordinateSystemType::HexAxialFlatTop,
        CoordinateSystemType::HexAxialPointedTop,
        CoordinateSystemType::ObliqueRight,
        CoordinateSystemType::ObliqueLeft,
    ];

    /// The .NET number (0..6).
    pub fn number(self) -> i32 {
        self as i32
    }

    /// The system with a .NET number.
    pub fn from_number(number: i32) -> Option<CoordinateSystemType> {
        CoordinateSystemType::ALL.iter().copied().find(|k| k.number() == number)
    }

    /// The .NET name ("Orthogonal", "IsometricRhombic", ...).
    pub fn name(self) -> &'static str {
        match self {
            CoordinateSystemType::Orthogonal => "Orthogonal",
            CoordinateSystemType::IsometricRhombic => "IsometricRhombic",
            CoordinateSystemType::IsometricAxial => "IsometricAxial",
            CoordinateSystemType::HexAxialFlatTop => "HexAxialFlatTop",
            CoordinateSystemType::HexAxialPointedTop => "HexAxialPointedTop",
            CoordinateSystemType::ObliqueRight => "ObliqueRight",
            CoordinateSystemType::ObliqueLeft => "ObliqueLeft",
        }
    }

    /// The system with a .NET name. The old .NET name "Oblique" reads as `ObliqueRight`, as the
    /// .NET engine's naming note says.
    pub fn from_name(name: &str) -> Option<CoordinateSystemType> {
        if name == "Oblique" {
            return Some(CoordinateSystemType::ObliqueRight);
        }
        CoordinateSystemType::ALL.iter().copied().find(|k| k.name() == name)
    }

    /// Whether this is one of the two hex systems (whose anchors are not a linear lattice).
    pub fn is_hex(self) -> bool {
        matches!(self, CoordinateSystemType::HexAxialFlatTop | CoordinateSystemType::HexAxialPointedTop)
    }
}

/// A neighbour direction for [`adjacent_cell`] (the .NET `CardinalDirections`).
///
/// On the five LATTICE systems (orthogonal, both isometric, both oblique) the directions are in
/// GRID terms: North is the previous row, East the next column, and the diagonals combine them,
/// whatever the projection does on screen. On the two hex systems they are the six hexagon
/// neighbours as seen on screen; a flat-top hexagon has no East or West neighbour and a
/// pointed-top hexagon no North or South neighbour (those give `None`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CardinalDirection {
    /// Up (previous row).
    North,
    /// Up and right.
    NorthEast,
    /// Right (next column).
    East,
    /// Down and right.
    SouthEast,
    /// Down (next row).
    South,
    /// Down and left.
    SouthWest,
    /// Left (previous column).
    West,
    /// Up and left.
    NorthWest,
}

impl CardinalDirection {
    /// Every direction, clockwise from North.
    pub const ALL: [CardinalDirection; 8] = [
        CardinalDirection::North,
        CardinalDirection::NorthEast,
        CardinalDirection::East,
        CardinalDirection::SouthEast,
        CardinalDirection::South,
        CardinalDirection::SouthWest,
        CardinalDirection::West,
        CardinalDirection::NorthWest,
    ];

    /// The name ("North", "NorthEast", ...).
    pub fn name(self) -> &'static str {
        match self {
            CardinalDirection::North => "North",
            CardinalDirection::NorthEast => "NorthEast",
            CardinalDirection::East => "East",
            CardinalDirection::SouthEast => "SouthEast",
            CardinalDirection::South => "South",
            CardinalDirection::SouthWest => "SouthWest",
            CardinalDirection::West => "West",
            CardinalDirection::NorthWest => "NorthWest",
        }
    }

    /// The direction with a name.
    pub fn from_name(name: &str) -> Option<CardinalDirection> {
        CardinalDirection::ALL.iter().copied().find(|d| d.name() == name)
    }

    /// The opposite direction.
    pub fn opposite(self) -> CardinalDirection {
        let i = CardinalDirection::ALL.iter().position(|d| *d == self).unwrap_or(0);
        CardinalDirection::ALL[(i + 4) % 8]
    }
}

/// An inclusive range of cells (columns `min_column..=max_column`, rows `min_row..=max_row`).
/// Ranges from [`cell_range_for_world_rect`] are NOT clamped to a layer: clamp with
/// [`CellRange::clamped_to`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct CellRange {
    /// The first column.
    pub min_column: i32,
    /// The first row.
    pub min_row: i32,
    /// The last column (inclusive).
    pub max_column: i32,
    /// The last row (inclusive).
    pub max_row: i32,
}

impl CellRange {
    /// A range from its corners (inclusive).
    pub const fn new(min_column: i32, min_row: i32, max_column: i32, max_row: i32) -> CellRange {
        CellRange { min_column, min_row, max_column, max_row }
    }

    /// Whether the range holds no cell.
    pub fn is_empty(&self) -> bool {
        self.max_column < self.min_column || self.max_row < self.min_row
    }

    /// The number of cells in the range.
    pub fn cell_count(&self) -> u64 {
        if self.is_empty() {
            return 0;
        }
        let columns = (self.max_column as i64 - self.min_column as i64 + 1) as u64;
        let rows = (self.max_row as i64 - self.min_row as i64 + 1) as u64;
        columns.saturating_mul(rows)
    }

    /// Whether a cell is in the range.
    pub fn contains(&self, cell: Point) -> bool {
        cell.x >= self.min_column && cell.x <= self.max_column && cell.y >= self.min_row && cell.y <= self.max_row
    }

    /// The part of the range inside a layer of `columns x rows` cells, or `None` when nothing is.
    pub fn clamped_to(&self, columns: u32, rows: u32) -> Option<CellRange> {
        if columns == 0 || rows == 0 || self.is_empty() {
            return None;
        }
        let max_c = (columns - 1).min(i32::MAX as u32) as i32;
        let max_r = (rows - 1).min(i32::MAX as u32) as i32;
        let r = CellRange::new(self.min_column.max(0), self.min_row.max(0), self.max_column.min(max_c), self.max_row.min(max_r));
        if r.is_empty() {
            None
        } else {
            Some(r)
        }
    }

    /// Every cell of the range, row by row (row-major).
    pub fn cells(&self) -> impl Iterator<Item = Point> + '_ {
        let r = *self;
        let (first, last) = if r.is_empty() { (1, 0) } else { (r.min_row, r.max_row) };
        (first..=last).flat_map(move |row| (r.min_column..=r.max_column).map(move |column| Point::new(column, row)))
    }
}

/// The hex stagger: 0 at even values, 1 at odd ones, linear in between (a triangle wave).
pub fn hex_stagger(value: f32) -> f32 {
    let m = value.rem_euclid(2.0);
    if m <= 1.0 {
        m
    } else {
        2.0 - m
    }
}

/// The two basis vectors (one column step, one row step) of a lattice system, or `None` for the
/// two hex systems (whose anchors are not linear in the grid).
pub fn lattice_basis(kind: CoordinateSystemType, tile: SizeF) -> Option<(Vector2, Vector2)> {
    let (w, h) = (tile.width, tile.height);
    match kind {
        CoordinateSystemType::Orthogonal => Some((Vector2::new(w, 0.0), Vector2::new(0.0, h))),
        CoordinateSystemType::IsometricRhombic => Some((Vector2::new(w / 2.0, h / 2.0), Vector2::new(-w / 2.0, h / 2.0))),
        CoordinateSystemType::IsometricAxial => Some((Vector2::new(w, 0.0), Vector2::new(w / 2.0, h / 2.0))),
        CoordinateSystemType::ObliqueRight => Some((Vector2::new(w / 2.0, 0.0), Vector2::new(w / 2.0, h))),
        CoordinateSystemType::ObliqueLeft => Some((Vector2::new(w / 2.0, 0.0), Vector2::new(-w / 2.0, h))),
        CoordinateSystemType::HexAxialFlatTop | CoordinateSystemType::HexAxialPointedTop => None,
    }
}

/// `point` in the coordinates of the basis `(u, v)` (the `(a, b)` with `a*u + b*v = point`), or
/// zero when the basis is degenerate.
pub fn solve_basis(point: Vector2, u: Vector2, v: Vector2) -> Vector2 {
    let det = u.x as f64 * v.y as f64 - u.y as f64 * v.x as f64;
    if det == 0.0 || !det.is_finite() {
        return Vector2::ZERO;
    }
    let (px, py) = (point.x as f64, point.y as f64);
    let a = (px * v.y as f64 - py * v.x as f64) / det;
    let b = (py * u.x as f64 - px * u.y as f64) / det;
    Vector2::new(a as f32, b as f32)
}

/// The anchor (top-left of the tile's bounding box) of a grid position, relative to the layer's
/// origin. Fractional positions are allowed.
pub fn grid_to_world_px(kind: CoordinateSystemType, grid: Vector2, tile: SizeF) -> Vector2 {
    let (w, h) = (tile.width, tile.height);
    match kind {
        CoordinateSystemType::HexAxialFlatTop => Vector2::new(grid.x * 0.75 * w, grid.y * h + hex_stagger(grid.x) * h / 2.0),
        CoordinateSystemType::HexAxialPointedTop => Vector2::new(grid.x * w + hex_stagger(grid.y) * w / 2.0, grid.y * 0.75 * h),
        _ => match lattice_basis(kind, tile) {
            Some((u, v)) => u * grid.x + v * grid.y,
            None => Vector2::ZERO,
        },
    }
}

/// The grid position whose anchor is `world` (the exact inverse of [`grid_to_world_px`]),
/// relative to the layer's origin. Use [`world_px_to_cell`] for the cell a point lies IN.
/// A tile size of zero gives zero.
pub fn world_px_to_grid(kind: CoordinateSystemType, world: Vector2, tile: SizeF) -> Vector2 {
    let (w, h) = (tile.width, tile.height);
    if !(w > 0.0 && h > 0.0) {
        return Vector2::ZERO;
    }
    match kind {
        CoordinateSystemType::HexAxialFlatTop => {
            let gx = world.x / (0.75 * w);
            Vector2::new(gx, (world.y - hex_stagger(gx) * h / 2.0) / h)
        }
        CoordinateSystemType::HexAxialPointedTop => {
            let gy = world.y / (0.75 * h);
            Vector2::new((world.x - hex_stagger(gy) * w / 2.0) / w, gy)
        }
        _ => match lattice_basis(kind, tile) {
            Some((u, v)) => solve_basis(world, u, v),
            None => Vector2::ZERO,
        },
    }
}

/// The corners of a cell's FOOTPRINT (the shape its art covers), clockwise from the top-left,
/// relative to the cell's anchor.
pub fn footprint_relative(kind: CoordinateSystemType, tile: SizeF) -> Vec<Vector2> {
    let (w, h) = (tile.width, tile.height);
    let p = Vector2::new;
    match kind {
        CoordinateSystemType::Orthogonal => vec![p(0.0, 0.0), p(w, 0.0), p(w, h), p(0.0, h)],
        CoordinateSystemType::IsometricRhombic | CoordinateSystemType::IsometricAxial => {
            vec![p(w / 2.0, 0.0), p(w, h / 2.0), p(w / 2.0, h), p(0.0, h / 2.0)]
        }
        CoordinateSystemType::ObliqueRight => vec![p(0.0, 0.0), p(w / 2.0, 0.0), p(w, h), p(w / 2.0, h)],
        CoordinateSystemType::ObliqueLeft => vec![p(w / 2.0, 0.0), p(w, 0.0), p(w / 2.0, h), p(0.0, h)],
        CoordinateSystemType::HexAxialFlatTop => vec![
            p(w / 4.0, 0.0),
            p(0.75 * w, 0.0),
            p(w, h / 2.0),
            p(0.75 * w, h),
            p(w / 4.0, h),
            p(0.0, h / 2.0),
        ],
        CoordinateSystemType::HexAxialPointedTop => vec![
            p(w / 2.0, 0.0),
            p(w, h / 4.0),
            p(w, 0.75 * h),
            p(w / 2.0, h),
            p(0.0, 0.75 * h),
            p(0.0, h / 4.0),
        ],
    }
}

/// The corners of a cell's footprint in world pixels (relative to the layer's origin).
pub fn cell_footprint(kind: CoordinateSystemType, cell: Point, tile: SizeF) -> Vec<Vector2> {
    let anchor = grid_to_world_px(kind, cell.to_vector2(), tile);
    footprint_relative(kind, tile).into_iter().map(|c| c + anchor).collect()
}

/// A cell's bounding box (the tile-sized box its art is drawn into), relative to the origin.
pub fn cell_bounds(kind: CoordinateSystemType, cell: Point, tile: SizeF) -> RectangleF {
    let anchor = grid_to_world_px(kind, cell.to_vector2(), tile);
    RectangleF::new(anchor.x, anchor.y, tile.width, tile.height)
}

/// The centre of a cell's bounding box (which is also the centre of its footprint).
pub fn cell_center(kind: CoordinateSystemType, cell: Point, tile: SizeF) -> Vector2 {
    cell_bounds(kind, cell, tile).center()
}

fn floor_point(v: Vector2) -> Point {
    Point::new(v.x.floor() as i32, v.y.floor() as i32)
}

/// The cell whose FOOTPRINT contains a world point (relative to the layer's origin): the cell a
/// pointer picks. Every point of the plane belongs to exactly one cell (footprints tile the
/// plane; a point exactly on a shared edge goes to one of the two). Not bounds-checked.
pub fn world_px_to_cell(kind: CoordinateSystemType, world: Vector2, tile: SizeF) -> Point {
    let (w, h) = (tile.width, tile.height);
    if !(w > 0.0 && h > 0.0) || !world.is_finite() {
        return Point::new(0, 0);
    }
    match kind {
        CoordinateSystemType::Orthogonal => floor_point(Vector2::new(world.x / w, world.y / h)),
        CoordinateSystemType::IsometricRhombic => {
            let (u, v) = lattice_basis(kind, tile).unwrap_or((Vector2::UNIT_X, Vector2::UNIT_Y));
            floor_point(solve_basis(world - Vector2::new(w / 2.0, 0.0), u, v))
        }
        CoordinateSystemType::IsometricAxial => {
            // Diamond edges from the top corner of cell (0, 0): e1 down-right, e2 down-left.
            let e1 = Vector2::new(w / 2.0, h / 2.0);
            let e2 = Vector2::new(-w / 2.0, h / 2.0);
            let ab = solve_basis(world - Vector2::new(w / 2.0, 0.0), e1, e2);
            let column = -(ab.y.floor() as i32);
            let row = ab.x.floor() as i32 - column;
            Point::new(column, row)
        }
        CoordinateSystemType::ObliqueRight => {
            let (u, v) = lattice_basis(kind, tile).unwrap_or((Vector2::UNIT_X, Vector2::UNIT_Y));
            floor_point(solve_basis(world, u, v))
        }
        CoordinateSystemType::ObliqueLeft => {
            let (u, v) = lattice_basis(kind, tile).unwrap_or((Vector2::UNIT_X, Vector2::UNIT_Y));
            floor_point(solve_basis(world - Vector2::new(w / 2.0, 0.0), u, v))
        }
        CoordinateSystemType::HexAxialFlatTop | CoordinateSystemType::HexAxialPointedTop => nearest_hex(kind, world, tile),
    }
}

/// The hexagon whose centre is nearest in the metric that makes the hexagons regular (a regular
/// hexagon tiling's cells are exactly the nearest-centre regions).
fn nearest_hex(kind: CoordinateSystemType, world: Vector2, tile: SizeF) -> Point {
    let (w, h) = (tile.width, tile.height);
    let sqrt3 = 3f32.sqrt();
    let flat = kind == CoordinateSystemType::HexAxialFlatTop;
    let (sx, sy) = if flat { (2.0 / w, sqrt3 / h) } else { (sqrt3 / w, 2.0 / h) };
    let mut best = Point::new(0, 0);
    let mut best_d = f32::INFINITY;
    let major = if flat { (world.x / (0.75 * w)).floor() } else { (world.y / (0.75 * h)).floor() };
    for dm in -1..=1 {
        let m = major + dm as f32;
        let minor = if flat {
            ((world.y - h / 2.0 - hex_stagger(m) * h / 2.0) / h).round()
        } else {
            ((world.x - w / 2.0 - hex_stagger(m) * w / 2.0) / w).round()
        };
        for dn in -1..=1 {
            let n = minor + dn as f32;
            let cell = if flat { Point::new(m as i32, n as i32) } else { Point::new(n as i32, m as i32) };
            let c = cell_center(kind, cell, tile);
            let dx = (world.x - c.x) * sx;
            let dy = (world.y - c.y) * sy;
            let d = dx * dx + dy * dy;
            if d < best_d {
                best_d = d;
                best = cell;
            }
        }
    }
    best
}

/// The neighbour of a cell in a direction, before bounds and wrapping (see
/// [`CardinalDirection`] for what the directions mean per system). `None` where the system has
/// no neighbour that way (East / West on a flat-top hex layer, North / South on a pointed-top
/// one).
pub fn adjacent_cell(kind: CoordinateSystemType, cell: Point, direction: CardinalDirection) -> Option<Point> {
    use CardinalDirection as D;
    let (c, r) = (cell.x, cell.y);
    let offset = |dc: i32, dr: i32| Some(Point::new(c.wrapping_add(dc), r.wrapping_add(dr)));
    match kind {
        CoordinateSystemType::HexAxialFlatTop => {
            let odd = c.rem_euclid(2) == 1;
            match direction {
                D::North => offset(0, -1),
                D::South => offset(0, 1),
                D::NorthEast => offset(1, if odd { 0 } else { -1 }),
                D::SouthEast => offset(1, if odd { 1 } else { 0 }),
                D::SouthWest => offset(-1, if odd { 1 } else { 0 }),
                D::NorthWest => offset(-1, if odd { 0 } else { -1 }),
                D::East | D::West => None,
            }
        }
        CoordinateSystemType::HexAxialPointedTop => {
            let odd = r.rem_euclid(2) == 1;
            match direction {
                D::East => offset(1, 0),
                D::West => offset(-1, 0),
                D::NorthEast => offset(if odd { 1 } else { 0 }, -1),
                D::NorthWest => offset(if odd { 0 } else { -1 }, -1),
                D::SouthEast => offset(if odd { 1 } else { 0 }, 1),
                D::SouthWest => offset(if odd { 0 } else { -1 }, 1),
                D::North | D::South => None,
            }
        }
        _ => match direction {
            D::North => offset(0, -1),
            D::NorthEast => offset(1, -1),
            D::East => offset(1, 0),
            D::SouthEast => offset(1, 1),
            D::South => offset(0, 1),
            D::SouthWest => offset(-1, 1),
            D::West => offset(-1, 0),
            D::NorthWest => offset(-1, -1),
        },
    }
}

/// Every neighbour a cell has in its system (eight on the lattice systems, six on hex), before
/// bounds and wrapping, clockwise from North.
pub fn neighbours(kind: CoordinateSystemType, cell: Point) -> Vec<Point> {
    CardinalDirection::ALL.iter().filter_map(|d| adjacent_cell(kind, cell, *d)).collect()
}

/// The world bounds of a whole layer of `columns x rows` cells (the union of the cells'
/// bounding boxes), relative to the layer's origin. Empty (zero size at the origin) when the
/// layer has no cells.
pub fn layer_bounds(kind: CoordinateSystemType, columns: u32, rows: u32, tile: SizeF) -> RectangleF {
    if columns == 0 || rows == 0 {
        return RectangleF::default();
    }
    let last_c = (columns - 1).min(i32::MAX as u32) as i32;
    let last_r = (rows - 1).min(i32::MAX as u32) as i32;
    let picks = |last: i32| {
        let mut v = vec![0, 1, last - 1, last];
        v.retain(|x| *x >= 0 && *x <= last);
        v.sort_unstable();
        v.dedup();
        v
    };
    let mut bounds = RectangleF::default();
    let mut first = true;
    for c in picks(last_c) {
        for r in picks(last_r) {
            let b = cell_bounds(kind, Point::new(c, r), tile);
            bounds = if first {
                b
            } else {
                RectangleF::from_ltrb(
                    bounds.left().min(b.left()),
                    bounds.top().min(b.top()),
                    bounds.right().max(b.right()),
                    bounds.bottom().max(b.bottom()),
                )
            };
            first = false;
        }
    }
    bounds
}

/// The range of cells whose bounding boxes may intersect a world rectangle (relative to the
/// layer's origin) - every cell that does is inside it; a few that do not may be too. `None` for
/// an empty or non-finite rectangle or a zero tile. Not clamped to a layer.
pub fn cell_range_for_world_rect(kind: CoordinateSystemType, rect: RectangleF, tile: SizeF) -> Option<CellRange> {
    let (w, h) = (tile.width, tile.height);
    if rect.is_empty() || !(w > 0.0 && h > 0.0) || ![rect.x, rect.y, rect.width, rect.height].iter().all(|v| v.is_finite()) {
        return None;
    }
    // A cell's box meets the rectangle only if its anchor lies in this region.
    let region = RectangleF::from_ltrb(rect.left() - w, rect.top() - h, rect.right(), rect.bottom());
    let corners = [
        Vector2::new(region.left(), region.top()),
        Vector2::new(region.right(), region.top()),
        Vector2::new(region.left(), region.bottom()),
        Vector2::new(region.right(), region.bottom()),
    ];
    let mut min = Vector2::splat(f32::INFINITY);
    let mut max = Vector2::splat(f32::NEG_INFINITY);
    for corner in corners {
        let g = world_px_to_grid(kind, corner, tile);
        min = min.min(g);
        max = max.max(g);
    }
    // The hex stagger shifts the minor axis by up to half a cell: widen by one.
    let (mx, my) = match kind {
        CoordinateSystemType::HexAxialFlatTop => (0.0, 1.0),
        CoordinateSystemType::HexAxialPointedTop => (1.0, 0.0),
        _ => (0.0, 0.0),
    };
    // Whole-number cells inside the anchor region's grid bounds (a hair of slack for rounding).
    let to_i = |v: f32| -> i32 { v as i32 };
    let slack = 1e-4;
    Some(CellRange::new(
        to_i((min.x - mx - slack).ceil()),
        to_i((min.y - my - slack).ceil()),
        to_i((max.x + mx + slack).floor()),
        to_i((max.y + my + slack).floor()),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::approx_eq;

    const TILE: SizeF = SizeF::new(64.0, 32.0);

    fn close(a: Vector2, b: Vector2) -> bool {
        approx_eq(a.x, b.x, 1e-3) && approx_eq(a.y, b.y, 1e-3)
    }

    #[test]
    fn numbers_and_names_round_trip() {
        for (i, k) in CoordinateSystemType::ALL.iter().enumerate() {
            assert_eq!(k.number(), i as i32);
            assert_eq!(CoordinateSystemType::from_number(i as i32), Some(*k));
            assert_eq!(CoordinateSystemType::from_name(k.name()), Some(*k));
        }
        assert_eq!(CoordinateSystemType::from_number(7), None);
        assert_eq!(CoordinateSystemType::from_number(-1), None);
        assert_eq!(CoordinateSystemType::from_name("Oblique"), Some(CoordinateSystemType::ObliqueRight));
        assert_eq!(CoordinateSystemType::from_name("Hex"), None);
        assert_eq!(CoordinateSystemType::default(), CoordinateSystemType::Orthogonal);
        for d in CardinalDirection::ALL {
            assert_eq!(CardinalDirection::from_name(d.name()), Some(d));
            assert_eq!(d.opposite().opposite(), d);
        }
        assert_eq!(CardinalDirection::North.opposite(), CardinalDirection::South);
        assert_eq!(CardinalDirection::NorthEast.opposite(), CardinalDirection::SouthWest);
    }

    #[test]
    fn documented_anchors() {
        let w = 64.0;
        let h = 32.0;
        let g = Vector2::new(3.0, 2.0);
        assert_eq!(grid_to_world_px(CoordinateSystemType::Orthogonal, g, TILE), Vector2::new(3.0 * w, 2.0 * h));
        assert_eq!(grid_to_world_px(CoordinateSystemType::IsometricRhombic, g, TILE), Vector2::new(w / 2.0, 5.0 * h / 2.0));
        // The .NET IsometricAxial basis: px = gx*W + gy*W/2, py = gy*H/2.
        assert_eq!(grid_to_world_px(CoordinateSystemType::IsometricAxial, g, TILE), Vector2::new(3.0 * w + w, h));
        assert_eq!(grid_to_world_px(CoordinateSystemType::HexAxialFlatTop, g, TILE), Vector2::new(3.0 * 0.75 * w, 2.0 * h + h / 2.0));
        assert_eq!(grid_to_world_px(CoordinateSystemType::HexAxialFlatTop, Vector2::new(2.0, 2.0), TILE), Vector2::new(1.5 * w, 2.0 * h));
        assert_eq!(grid_to_world_px(CoordinateSystemType::HexAxialPointedTop, Vector2::new(2.0, 3.0), TILE), Vector2::new(2.0 * w + w / 2.0, 3.0 * 0.75 * h));
        assert_eq!(grid_to_world_px(CoordinateSystemType::ObliqueRight, g, TILE), Vector2::new(1.5 * w + w, 2.0 * h));
        assert_eq!(grid_to_world_px(CoordinateSystemType::ObliqueLeft, g, TILE), Vector2::new(1.5 * w - w, 2.0 * h));
    }

    #[test]
    fn every_system_round_trips_exactly() {
        let samples = [
            Vector2::new(0.0, 0.0),
            Vector2::new(1.0, 0.0),
            Vector2::new(0.0, 1.0),
            Vector2::new(7.0, 3.0),
            Vector2::new(-4.0, -9.0),
            Vector2::new(2.5, 1.25),
            Vector2::new(-0.75, 3.5),
            Vector2::new(1001.0, -333.0),
        ];
        for kind in CoordinateSystemType::ALL {
            for tile in [TILE, SizeF::new(32.0, 32.0), SizeF::new(17.0, 11.0)] {
                for g in samples {
                    let w = grid_to_world_px(kind, g, tile);
                    let back = world_px_to_grid(kind, w, tile);
                    assert!(close(back, g), "{kind:?} {tile:?} {g:?} -> {w:?} -> {back:?}");
                }
            }
        }
    }

    #[test]
    fn hex_fractional_positions_interpolate_the_stagger() {
        let k = CoordinateSystemType::HexAxialFlatTop;
        let even = grid_to_world_px(k, Vector2::new(2.0, 0.0), TILE);
        let odd = grid_to_world_px(k, Vector2::new(3.0, 0.0), TILE);
        let half = grid_to_world_px(k, Vector2::new(2.5, 0.0), TILE);
        assert!(close(half, (even + odd) / 2.0));
        assert_eq!(hex_stagger(0.0), 0.0);
        assert_eq!(hex_stagger(1.0), 1.0);
        assert_eq!(hex_stagger(-1.0), 1.0);
        assert_eq!(hex_stagger(-2.0), 0.0);
        assert_eq!(hex_stagger(0.25), 0.25);
        assert_eq!(hex_stagger(1.75), 0.25);
    }

    #[test]
    fn cell_under_each_cells_centre_is_that_cell() {
        for kind in CoordinateSystemType::ALL {
            for tile in [TILE, SizeF::new(40.0, 40.0)] {
                for c in -5..6 {
                    for r in -5..6 {
                        let cell = Point::new(c, r);
                        let centre = cell_center(kind, cell, tile);
                        assert_eq!(world_px_to_cell(kind, centre, tile), cell, "{kind:?} {cell:?}");
                        // Points just inside each footprint corner, pulled towards the centre.
                        for corner in cell_footprint(kind, cell, tile) {
                            let p = corner + (centre - corner) * 0.05;
                            assert_eq!(world_px_to_cell(kind, p, tile), cell, "{kind:?} {cell:?} near {corner:?}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn footprints_tile_the_plane() {
        // Each footprint has the area of one lattice cell (no gaps, no overlaps, given the pick test).
        fn area(poly: &[Vector2]) -> f32 {
            let mut a = 0.0;
            for i in 0..poly.len() {
                let p = poly[i];
                let q = poly[(i + 1) % poly.len()];
                a += p.x * q.y - q.x * p.y;
            }
            (a / 2.0).abs()
        }
        let (w, h) = (TILE.width, TILE.height);
        for kind in CoordinateSystemType::ALL {
            let fp = footprint_relative(kind, TILE);
            let expected = match lattice_basis(kind, TILE) {
                Some((u, v)) => (u.x * v.y - u.y * v.x).abs(),
                None => 0.75 * w * h,
            };
            assert!(approx_eq(area(&fp), expected, 1e-2), "{kind:?}");
        }
    }

    #[test]
    fn picking_a_dense_sample_agrees_with_footprints() {
        // Every sample point lies in the footprint of the cell it picks.
        fn inside(poly: &[Vector2], p: Vector2) -> bool {
            let mut sign = 0.0f32;
            for i in 0..poly.len() {
                let a = poly[i];
                let b = poly[(i + 1) % poly.len()];
                let cross = (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x);
                if cross.abs() < 1e-2 {
                    continue;
                }
                if sign == 0.0 {
                    sign = cross.signum();
                } else if cross.signum() != sign {
                    return false;
                }
            }
            true
        }
        for kind in CoordinateSystemType::ALL {
            for i in 0..40 {
                for j in 0..40 {
                    let p = Vector2::new(-300.0 + i as f32 * 17.3, -200.0 + j as f32 * 11.7);
                    let cell = world_px_to_cell(kind, p, TILE);
                    assert!(inside(&cell_footprint(kind, cell, TILE), p), "{kind:?} {p:?} -> {cell:?}");
                }
            }
        }
    }

    #[test]
    fn zero_tile_and_bad_points_are_harmless() {
        for kind in CoordinateSystemType::ALL {
            assert_eq!(world_px_to_grid(kind, Vector2::new(5.0, 5.0), SizeF::new(0.0, 32.0)), Vector2::ZERO);
            assert_eq!(world_px_to_cell(kind, Vector2::new(f32::NAN, 0.0), TILE), Point::new(0, 0));
            assert_eq!(world_px_to_cell(kind, Vector2::new(1.0, 1.0), SizeF::new(-1.0, 1.0)), Point::new(0, 0));
            assert!(cell_range_for_world_rect(kind, RectangleF::new(0.0, 0.0, 0.0, 10.0), TILE).is_none());
            assert!(cell_range_for_world_rect(kind, RectangleF::new(f32::NAN, 0.0, 10.0, 10.0), TILE).is_none());
            assert!(cell_range_for_world_rect(kind, RectangleF::new(0.0, 0.0, 10.0, 10.0), SizeF::new(0.0, 0.0)).is_none());
        }
        assert_eq!(solve_basis(Vector2::ONE, Vector2::UNIT_X, Vector2::UNIT_X), Vector2::ZERO);
    }

    #[test]
    fn neighbours_per_system() {
        let k = CoordinateSystemType::Orthogonal;
        assert_eq!(adjacent_cell(k, Point::new(2, 2), CardinalDirection::North), Some(Point::new(2, 1)));
        assert_eq!(adjacent_cell(k, Point::new(2, 2), CardinalDirection::SouthWest), Some(Point::new(1, 3)));
        assert_eq!(neighbours(k, Point::new(0, 0)).len(), 8);
        let flat = CoordinateSystemType::HexAxialFlatTop;
        assert_eq!(neighbours(flat, Point::new(2, 2)).len(), 6);
        assert_eq!(adjacent_cell(flat, Point::new(2, 2), CardinalDirection::East), None);
        assert_eq!(adjacent_cell(flat, Point::new(2, 2), CardinalDirection::NorthEast), Some(Point::new(3, 1)));
        assert_eq!(adjacent_cell(flat, Point::new(3, 2), CardinalDirection::NorthEast), Some(Point::new(4, 2)));
        assert_eq!(adjacent_cell(flat, Point::new(-1, 0), CardinalDirection::SouthEast), Some(Point::new(0, 1)));
        let pointed = CoordinateSystemType::HexAxialPointedTop;
        assert_eq!(adjacent_cell(pointed, Point::new(2, 2), CardinalDirection::North), None);
        assert_eq!(adjacent_cell(pointed, Point::new(2, 2), CardinalDirection::NorthEast), Some(Point::new(2, 1)));
        assert_eq!(adjacent_cell(pointed, Point::new(2, 3), CardinalDirection::NorthEast), Some(Point::new(3, 2)));
        // Hex neighbours really touch: their centres are one hexagon apart in the regular metric.
        for kind in [flat, pointed] {
            let tile = if kind == flat { SizeF::new(2.0, 3f32.sqrt()) } else { SizeF::new(3f32.sqrt(), 2.0) };
            for cell in [Point::new(0, 0), Point::new(1, 0), Point::new(4, 3), Point::new(-3, -2)] {
                let c = cell_center(kind, cell, tile);
                for n in neighbours(kind, cell) {
                    let d = cell_center(kind, n, tile).distance(c);
                    assert!(approx_eq(d, 3f32.sqrt(), 1e-3), "{kind:?} {cell:?} -> {n:?}: {d}");
                }
            }
        }
        // Every neighbour relation is symmetric.
        for kind in CoordinateSystemType::ALL {
            for cell in [Point::new(0, 0), Point::new(3, 1), Point::new(-2, 5)] {
                for d in CardinalDirection::ALL {
                    if let Some(n) = adjacent_cell(kind, cell, d) {
                        assert_eq!(adjacent_cell(kind, n, d.opposite()), Some(cell), "{kind:?} {cell:?} {d:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn layer_bounds_hold_every_cell() {
        for kind in CoordinateSystemType::ALL {
            for (cols, rows) in [(1u32, 1u32), (2, 3), (7, 5), (10, 1)] {
                let b = layer_bounds(kind, cols, rows, TILE);
                for c in 0..cols as i32 {
                    for r in 0..rows as i32 {
                        let cb = cell_bounds(kind, Point::new(c, r), TILE);
                        assert!(cb.left() >= b.left() - 1e-3 && cb.right() <= b.right() + 1e-3, "{kind:?} {cols}x{rows}");
                        assert!(cb.top() >= b.top() - 1e-3 && cb.bottom() <= b.bottom() + 1e-3, "{kind:?} {cols}x{rows}");
                    }
                }
            }
            assert!(layer_bounds(kind, 0, 5, TILE).is_empty());
        }
        let ortho = layer_bounds(CoordinateSystemType::Orthogonal, 10, 5, TILE);
        assert_eq!(ortho, RectangleF::new(0.0, 0.0, 640.0, 160.0));
        let flat = layer_bounds(CoordinateSystemType::HexAxialFlatTop, 4, 2, TILE);
        assert_eq!(flat, RectangleF::new(0.0, 0.0, 3.0 * 48.0 + 64.0, 2.0 * 32.0 + 16.0));
    }

    #[test]
    fn cell_ranges_cover_every_intersecting_cell() {
        let rects = [
            RectangleF::new(0.0, 0.0, 100.0, 80.0),
            RectangleF::new(-130.0, 45.0, 260.0, 33.0),
            RectangleF::new(500.0, -400.0, 10.0, 10.0),
        ];
        for kind in CoordinateSystemType::ALL {
            for rect in rects {
                let range = cell_range_for_world_rect(kind, rect, TILE).unwrap();
                for c in -40..40 {
                    for r in -40..40 {
                        let cell = Point::new(c, r);
                        if cell_bounds(kind, cell, TILE).intersects(rect) {
                            assert!(range.contains(cell), "{kind:?} {rect:?} misses {cell:?} in {range:?}");
                        }
                    }
                }
                assert!(range.cell_count() < 2000, "{kind:?} range too wide: {range:?}");
            }
        }
    }

    #[test]
    fn cell_range_helpers() {
        let r = CellRange::new(-2, -1, 3, 1);
        assert_eq!(r.cell_count(), 18);
        assert_eq!(r.cells().count(), 18);
        assert_eq!(r.cells().next(), Some(Point::new(-2, -1)));
        assert_eq!(r.clamped_to(2, 10), Some(CellRange::new(0, 0, 1, 1)));
        assert_eq!(r.clamped_to(0, 10), None);
        assert_eq!(CellRange::new(5, 5, 6, 6).clamped_to(3, 3), None);
        let empty = CellRange::new(1, 1, 0, 0);
        assert!(empty.is_empty());
        assert_eq!(empty.cell_count(), 0);
        assert_eq!(empty.cells().count(), 0);
        assert_eq!(CellRange::new(i32::MIN, 0, i32::MAX, 0).cell_count(), 1u64 << 32);
    }
}

//! Layer wrapping (periodic layers) and parallax arithmetic.
//!
//! WRAPPING, as the .NET engine documents it. `wrap_horizontally` repeats the COLUMN axis and
//! `wrap_vertically` the ROW axis; on a projected layer those axes need not be horizontal or
//! vertical on screen (an isometric or oblique layer repeats along DIAGONAL period vectors).
//! Nothing is cloned: a layer owns one canonical tile per cell and the engine draws, picks and
//! follows TRANSLATED IMAGES of it, one per period translation ([`wrapped_offsets`]).
//!
//! PERIOD RULES ([`wrap_periods`]). One world-space period vector per wrapped grid axis, derived
//! from the layer's coordinate system and its own size; a whole period moves every cell by the
//! same world displacement, including negative positions and both hex stagger parities. HEX
//! PARITY: a flat-top hex layer needs an EVEN column count to wrap its columns and a pointed-top
//! hex layer an EVEN row count to wrap its rows. The periods must be non-zero and, when both
//! axes wrap, independent. Validation happens at the first operational use (not in a setter),
//! with an [`EngineError::InvalidState`] naming the problem. No rounding to whole pixels happens
//! (every projection here is exact), so the .NET engine's "consistent integral period" rule for
//! pixel-rounded projections does not arise.
//!
//! COST. Translations are capped at [`MAX_WRAPPED_INSTANCES`]; a query that would produce more
//! is refused with an error instead of generating unbounded work, as .NET.
//!
//! PARALLAX. A layer with parallax `p` sees the camera at `camera * p`: 1 moves with the camera,
//! less than 1 is a background that moves slower, more than 1 a foreground that moves faster.

use super::coordinates::{grid_to_world_px, lattice_basis, solve_basis, CoordinateSystemType};
use crate::error::EngineError;
use crate::math::{RectangleF, SizeF, Transform2D, Vector2};

/// The most period translations one wrapping query may produce (as .NET's one-million cap).
pub const MAX_WRAPPED_INSTANCES: u64 = 1_000_000;

/// The world-space period vectors of a layer's WRAPPED axes (`None` for an axis that does not
/// wrap).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WrapPeriods {
    /// The period of the column axis (one whole layer width along the columns), when it wraps.
    pub column: Option<Vector2>,
    /// The period of the row axis, when it wraps.
    pub row: Option<Vector2>,
}

impl WrapPeriods {
    /// No axis wraps.
    pub const NONE: WrapPeriods = WrapPeriods { column: None, row: None };

    /// Whether either axis wraps.
    pub fn is_wrapping(&self) -> bool {
        self.column.is_some() || self.row.is_some()
    }

    /// The image of `point` (the point moved by whole periods) nearest to `reference`. With no
    /// wrapped axis, `point` itself. The camera follows a target through this, so a sprite moved
    /// across a seam does not scroll the camera back through the map.
    pub fn nearest_image(&self, point: Vector2, reference: Vector2) -> Vector2 {
        let d = reference - point;
        let candidates: Vec<Vector2> = match (self.column, self.row) {
            (None, None) => return point,
            (Some(v), None) | (None, Some(v)) => {
                let len2 = v.length_squared();
                if len2 == 0.0 || !len2.is_finite() {
                    return point;
                }
                let k = (d.dot(v) / len2).round();
                (-1..=1).map(|i| point + v * (k + i as f32)).collect()
            }
            (Some(u), Some(v)) => {
                let ab = solve_basis(d, u, v);
                let (a, b) = (ab.x.round(), ab.y.round());
                let mut c = Vec::with_capacity(9);
                for i in -1..=1 {
                    for j in -1..=1 {
                        c.push(point + u * (a + i as f32) + v * (b + j as f32));
                    }
                }
                c
            }
        };
        candidates
            .into_iter()
            .filter(|c| c.is_finite())
            .min_by(|x, y| x.distance(reference).total_cmp(&y.distance(reference)))
            .unwrap_or(point)
    }
}

/// The world displacement of one whole period along the column axis (`columns` columns), for any
/// column count (the hex parity rule is checked by [`wrap_periods`], not here).
pub fn column_period_px(kind: CoordinateSystemType, columns: u32, tile: SizeF) -> Vector2 {
    let n = columns as f32;
    match kind {
        CoordinateSystemType::HexAxialFlatTop => Vector2::new(n * 0.75 * tile.width, 0.0),
        CoordinateSystemType::HexAxialPointedTop => Vector2::new(n * tile.width, 0.0),
        _ => match lattice_basis(kind, tile) {
            Some((u, _)) => u * n,
            None => grid_to_world_px(kind, Vector2::new(n, 0.0), tile),
        },
    }
}

/// The world displacement of one whole period along the row axis (`rows` rows).
pub fn row_period_px(kind: CoordinateSystemType, rows: u32, tile: SizeF) -> Vector2 {
    let n = rows as f32;
    match kind {
        CoordinateSystemType::HexAxialFlatTop => Vector2::new(0.0, n * tile.height),
        CoordinateSystemType::HexAxialPointedTop => Vector2::new(0.0, n * 0.75 * tile.height),
        _ => match lattice_basis(kind, tile) {
            Some((_, v)) => v * n,
            None => grid_to_world_px(kind, Vector2::new(0.0, n), tile),
        },
    }
}

/// The validated period vectors of a layer's wrapped axes (see the module's PERIOD RULES).
/// With neither axis wrapping, [`WrapPeriods::NONE`] and never an error.
pub fn wrap_periods(
    kind: CoordinateSystemType,
    columns: u32,
    rows: u32,
    tile: SizeF,
    wrap_columns: bool,
    wrap_rows: bool,
) -> Result<WrapPeriods, EngineError> {
    if !wrap_columns && !wrap_rows {
        return Ok(WrapPeriods::NONE);
    }
    if !(tile.width > 0.0 && tile.height > 0.0 && tile.width.is_finite() && tile.height.is_finite()) {
        return Err(EngineError::InvalidState(format!(
            "A wrapping layer needs a tile size above zero; it has {} x {}.",
            tile.width, tile.height
        )));
    }
    let mut periods = WrapPeriods::NONE;
    if wrap_columns {
        if columns == 0 {
            return Err(EngineError::InvalidState("A layer with no columns cannot wrap its columns.".into()));
        }
        if kind == CoordinateSystemType::HexAxialFlatTop && !columns.is_multiple_of(2) {
            return Err(EngineError::InvalidState(format!(
                "A flat-top hex layer needs an EVEN column count to wrap its columns; it has {columns}."
            )));
        }
        periods.column = Some(column_period_px(kind, columns, tile));
    }
    if wrap_rows {
        if rows == 0 {
            return Err(EngineError::InvalidState("A layer with no rows cannot wrap its rows.".into()));
        }
        if kind == CoordinateSystemType::HexAxialPointedTop && !rows.is_multiple_of(2) {
            return Err(EngineError::InvalidState(format!(
                "A pointed-top hex layer needs an EVEN row count to wrap its rows; it has {rows}."
            )));
        }
        periods.row = Some(row_period_px(kind, rows, tile));
    }
    for p in [periods.column, periods.row].into_iter().flatten() {
        if !p.is_finite() || p.length_squared() == 0.0 {
            return Err(EngineError::InvalidState(format!("A wrap period vector must be finite and non-zero; it is {p:?}.")));
        }
    }
    if let (Some(u), Some(v)) = (periods.column, periods.row) {
        let det = u.x as f64 * v.y as f64 - u.y as f64 * v.x as f64;
        if det.abs() <= 1e-6 * (u.length() as f64 * v.length() as f64) {
            return Err(EngineError::InvalidState("The two wrap period vectors are not independent.".into()));
        }
    }
    Ok(periods)
}

/// `value` floor-modded into `0..period` (a negative value wraps to the end). A period of zero
/// or less gives `value` unchanged.
pub fn floor_mod_f32(value: f32, period: f32) -> f32 {
    if period.is_nan() || period <= 0.0 {
        return value;
    }
    let m = value.rem_euclid(period);
    // rem_euclid can return `period` itself for tiny negative values in f32.
    if m >= period {
        0.0
    } else {
        m
    }
}

/// `value` floor-modded into `0..period` for whole numbers (a period of zero gives `value`).
pub fn floor_mod_i32(value: i32, period: u32) -> i32 {
    if period == 0 {
        return value;
    }
    (value as i64).rem_euclid(period as i64) as i32
}

fn too_many(count: f64) -> EngineError {
    EngineError::InvalidState(format!(
        "A wrapped query would produce about {count:.0} copies, more than the cap of {MAX_WRAPPED_INSTANCES}; zoom in or make the query smaller."
    ))
}

/// The world-space translations (whole periods) whose copies of `content` intersect `query`
/// (the .NET `GetWrappedOffsets`). With no wrapped axis: `[ZERO]` when the two intersect, else
/// nothing. Touching edges do not count; empty rectangles never intersect. Refused with an error
/// above [`MAX_WRAPPED_INSTANCES`] candidates.
pub fn wrapped_offsets(periods: &WrapPeriods, content: RectangleF, query: RectangleF) -> Result<Vec<Vector2>, EngineError> {
    if content.is_empty() || query.is_empty() {
        return Ok(Vec::new());
    }
    // A translation t makes the copy meet the query only inside this (open) box.
    let lo = Vector2::new(query.left() - content.right(), query.top() - content.bottom());
    let hi = Vector2::new(query.right() - content.left(), query.bottom() - content.top());
    let hits = |t: Vector2| content.offset(t).intersects(query);
    let mut out = Vec::new();
    match (periods.column, periods.row) {
        (None, None) => {
            if hits(Vector2::ZERO) {
                out.push(Vector2::ZERO);
            }
        }
        (Some(v), None) | (None, Some(v)) => {
            let mut k_min = f64::NEG_INFINITY;
            let mut k_max = f64::INFINITY;
            for (vc, l, h) in [(v.x as f64, lo.x as f64, hi.x as f64), (v.y as f64, lo.y as f64, hi.y as f64)] {
                if vc == 0.0 {
                    if !(l < 0.0 && 0.0 < h) {
                        return Ok(out);
                    }
                } else {
                    let (a, b) = (l / vc, h / vc);
                    k_min = k_min.max(a.min(b));
                    k_max = k_max.min(a.max(b));
                }
            }
            if !(k_min.is_finite() && k_max.is_finite()) || k_max < k_min {
                return Ok(out);
            }
            let (k0, k1) = (k_min.floor(), k_max.ceil());
            let count = k1 - k0 + 1.0;
            if count > MAX_WRAPPED_INSTANCES as f64 {
                return Err(too_many(count));
            }
            let mut k = k0;
            while k <= k1 {
                let t = v * k as f32;
                if hits(t) {
                    out.push(t);
                }
                k += 1.0;
            }
        }
        (Some(u), Some(v)) => {
            let corners = [Vector2::new(lo.x, lo.y), Vector2::new(hi.x, lo.y), Vector2::new(lo.x, hi.y), Vector2::new(hi.x, hi.y)];
            let mut min = Vector2::splat(f32::INFINITY);
            let mut max = Vector2::splat(f32::NEG_INFINITY);
            for c in corners {
                let ab = solve_basis(c, u, v);
                min = min.min(ab);
                max = max.max(ab);
            }
            if !(min.is_finite() && max.is_finite()) {
                return Ok(out);
            }
            let (a0, a1) = (min.x.floor() as f64, max.x.ceil() as f64);
            let (b0, b1) = (min.y.floor() as f64, max.y.ceil() as f64);
            let count = (a1 - a0 + 1.0) * (b1 - b0 + 1.0);
            if count > MAX_WRAPPED_INSTANCES as f64 {
                return Err(too_many(count));
            }
            let mut b = b0;
            while b <= b1 {
                let mut a = a0;
                while a <= a1 {
                    let t = u * a as f32 + v * b as f32;
                    if hits(t) {
                        out.push(t);
                    }
                    a += 1.0;
                }
                b += 1.0;
            }
        }
    }
    Ok(out)
}

/// Where a layer with this parallax sees the camera: `camera_position * parallax`.
pub fn parallax_camera_position(camera_position: Vector2, parallax: f32) -> Vector2 {
    camera_position * parallax
}

/// World pixels of a layer to VIEW-LOCAL pixels (0, 0 = the view's top-left): move by the
/// parallax camera position, then scale by the zoom.
pub fn layer_world_to_view(camera_position: Vector2, parallax: f32, zoom: f32) -> Transform2D {
    Transform2D::translation(-parallax_camera_position(camera_position, parallax)).then(Transform2D::scale(Vector2::splat(zoom)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::Point;
    use crate::scene::coordinates::{cell_bounds, world_px_to_cell};

    const TILE: SizeF = SizeF::new(64.0, 32.0);

    #[test]
    fn periods_move_every_cell_by_the_same_displacement() {
        for kind in CoordinateSystemType::ALL {
            let (cols, rows) = (6u32, 4u32);
            let p = wrap_periods(kind, cols, rows, TILE, true, true).unwrap();
            let (u, v) = (p.column.unwrap(), p.row.unwrap());
            for c in -7..7 {
                for r in -5..5 {
                    let a = cell_bounds(kind, Point::new(c, r), TILE).location();
                    let bc = cell_bounds(kind, Point::new(c + cols as i32, r), TILE).location();
                    let br = cell_bounds(kind, Point::new(c, r + rows as i32), TILE).location();
                    assert!((bc - a - u).length() < 1e-3, "{kind:?} column period at {c},{r}");
                    assert!((br - a - v).length() < 1e-3, "{kind:?} row period at {c},{r}");
                }
            }
        }
    }

    #[test]
    fn hex_parity_and_bad_layers_are_refused() {
        let flat = CoordinateSystemType::HexAxialFlatTop;
        let pointed = CoordinateSystemType::HexAxialPointedTop;
        assert!(matches!(wrap_periods(flat, 5, 4, TILE, true, false), Err(EngineError::InvalidState(_))));
        assert!(wrap_periods(flat, 5, 5, TILE, false, true).is_ok());
        assert!(wrap_periods(flat, 6, 5, TILE, true, true).is_ok());
        assert!(wrap_periods(pointed, 5, 5, TILE, false, true).is_err());
        assert!(wrap_periods(pointed, 5, 6, TILE, true, true).is_ok());
        assert!(wrap_periods(CoordinateSystemType::Orthogonal, 0, 3, TILE, true, false).is_err());
        assert!(wrap_periods(CoordinateSystemType::Orthogonal, 3, 0, TILE, false, true).is_err());
        assert!(wrap_periods(CoordinateSystemType::Orthogonal, 3, 3, SizeF::new(0.0, 1.0), true, false).is_err());
        assert!(wrap_periods(CoordinateSystemType::Orthogonal, 3, 3, SizeF::new(f32::NAN, 1.0), false, true).is_err());
        // Nothing wraps: never an error, whatever the layer.
        assert_eq!(wrap_periods(flat, 5, 5, SizeF::new(0.0, 0.0), false, false), Ok(WrapPeriods::NONE));
        assert!(!WrapPeriods::NONE.is_wrapping());
    }

    #[test]
    fn floor_mods() {
        assert_eq!(floor_mod_f32(-1.0, 100.0), 99.0);
        assert_eq!(floor_mod_f32(101.5, 100.0), 1.5);
        assert_eq!(floor_mod_f32(5.0, 0.0), 5.0);
        assert!(floor_mod_f32(-1e-9, 100.0) < 100.0);
        assert_eq!(floor_mod_i32(-1, 100), 99);
        assert_eq!(floor_mod_i32(80, 80), 0);
        assert_eq!(floor_mod_i32(i32::MIN, 7), (i32::MIN as i64).rem_euclid(7) as i32);
        assert_eq!(floor_mod_i32(-3, 0), -3);
    }

    #[test]
    fn offsets_without_wrapping() {
        let a = RectangleF::new(0.0, 0.0, 10.0, 10.0);
        assert_eq!(wrapped_offsets(&WrapPeriods::NONE, a, RectangleF::new(5.0, 5.0, 10.0, 10.0)).unwrap(), vec![Vector2::ZERO]);
        assert!(wrapped_offsets(&WrapPeriods::NONE, a, RectangleF::new(10.0, 0.0, 10.0, 10.0)).unwrap().is_empty());
        assert!(wrapped_offsets(&WrapPeriods::NONE, RectangleF::default(), a).unwrap().is_empty());
    }

    #[test]
    fn offsets_along_one_axis() {
        let periods = WrapPeriods { column: Some(Vector2::new(100.0, 0.0)), row: None };
        let content = RectangleF::new(0.0, 0.0, 100.0, 50.0);
        let offsets = wrapped_offsets(&periods, content, RectangleF::new(-150.0, 10.0, 400.0, 10.0)).unwrap();
        assert_eq!(offsets, vec![Vector2::new(-200.0, 0.0), Vector2::new(-100.0, 0.0), Vector2::ZERO, Vector2::new(100.0, 0.0), Vector2::new(200.0, 0.0)]);
        // The row axis does not wrap: a query below the content gets nothing.
        assert!(wrapped_offsets(&periods, content, RectangleF::new(0.0, 60.0, 400.0, 10.0)).unwrap().is_empty());
        // A diagonal period (isometric columns).
        let diag = WrapPeriods { column: Some(Vector2::new(100.0, 50.0)), row: None };
        let offs = wrapped_offsets(&diag, RectangleF::new(0.0, 0.0, 10.0, 10.0), RectangleF::new(195.0, 95.0, 20.0, 20.0)).unwrap();
        assert_eq!(offs, vec![Vector2::new(200.0, 100.0)]);
    }

    #[test]
    fn offsets_along_both_axes_find_every_copy_and_corner() {
        let periods = WrapPeriods { column: Some(Vector2::new(100.0, 0.0)), row: Some(Vector2::new(0.0, 80.0)) };
        let content = RectangleF::new(0.0, 0.0, 100.0, 80.0);
        let query = RectangleF::new(-10.0, -10.0, 120.0, 100.0);
        let offsets = wrapped_offsets(&periods, content, query).unwrap();
        assert_eq!(offsets.len(), 9);
        for o in &offsets {
            assert!(content.offset(*o).intersects(query));
        }
        // Isometric (diagonal) periods: brute force agrees.
        let iso = wrap_periods(CoordinateSystemType::IsometricRhombic, 4, 3, TILE, true, true).unwrap();
        let content = crate::scene::coordinates::layer_bounds(CoordinateSystemType::IsometricRhombic, 4, 3, TILE);
        let query = RectangleF::new(-300.0, -100.0, 700.0, 400.0);
        let found = wrapped_offsets(&iso, content, query).unwrap();
        let (u, v) = (iso.column.unwrap(), iso.row.unwrap());
        let mut brute = Vec::new();
        for b in -20..20 {
            for a in -20..20 {
                let t = u * a as f32 + v * b as f32;
                if content.offset(t).intersects(query) {
                    brute.push(t);
                }
            }
        }
        assert_eq!(found.len(), brute.len());
        for t in brute {
            assert!(found.iter().any(|f| (*f - t).length() < 1e-3));
        }
    }

    #[test]
    fn offsets_are_capped() {
        let periods = WrapPeriods { column: Some(Vector2::new(1.0, 0.0)), row: Some(Vector2::new(0.0, 1.0)) };
        let r = wrapped_offsets(&periods, RectangleF::new(0.0, 0.0, 1.0, 1.0), RectangleF::new(0.0, 0.0, 5000.0, 5000.0));
        assert!(matches!(r, Err(EngineError::InvalidState(_))));
        let one = WrapPeriods { column: Some(Vector2::new(0.001, 0.0)), row: None };
        assert!(wrapped_offsets(&one, RectangleF::new(0.0, 0.0, 1.0, 1.0), RectangleF::new(0.0, 0.0, 5000.0, 1.0)).is_err());
    }

    #[test]
    fn nearest_image_picks_the_closest_copy() {
        let p = WrapPeriods { column: Some(Vector2::new(100.0, 0.0)), row: None };
        assert_eq!(p.nearest_image(Vector2::new(5.0, 7.0), Vector2::new(95.0, 0.0)), Vector2::new(105.0, 7.0));
        assert_eq!(p.nearest_image(Vector2::new(5.0, 7.0), Vector2::new(-370.0, 0.0)), Vector2::new(-395.0, 7.0));
        assert_eq!(WrapPeriods::NONE.nearest_image(Vector2::new(5.0, 7.0), Vector2::new(1e6, 0.0)), Vector2::new(5.0, 7.0));
        let both = WrapPeriods { column: Some(Vector2::new(100.0, 50.0)), row: Some(Vector2::new(-100.0, 50.0)) };
        let img = both.nearest_image(Vector2::new(0.0, 0.0), Vector2::new(0.0, 98.0));
        assert_eq!(img, Vector2::new(0.0, 100.0));
        let zero = WrapPeriods { column: Some(Vector2::ZERO), row: None };
        assert_eq!(zero.nearest_image(Vector2::ONE, Vector2::ZERO), Vector2::ONE);
    }

    #[test]
    fn parallax_transform() {
        let t = layer_world_to_view(Vector2::new(100.0, 40.0), 0.5, 2.0);
        assert_eq!(t.transform_point(Vector2::new(50.0, 20.0)), Vector2::ZERO);
        assert_eq!(t.transform_point(Vector2::new(60.0, 20.0)), Vector2::new(20.0, 0.0));
        assert_eq!(parallax_camera_position(Vector2::new(10.0, 10.0), 0.0), Vector2::ZERO);
        // A cell found through the period lands back on the canonical cell.
        let kind = CoordinateSystemType::IsometricAxial;
        let periods = wrap_periods(kind, 4, 6, TILE, true, true).unwrap();
        let centre = crate::scene::coordinates::cell_center(kind, Point::new(1, 2), TILE);
        let moved = centre + periods.column.unwrap() + periods.row.unwrap();
        assert_eq!(world_px_to_cell(kind, moved, TILE), Point::new(5, 8));
    }
}

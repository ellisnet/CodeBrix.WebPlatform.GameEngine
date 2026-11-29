//! [`LayerGrid`]: how grid positions on a layer become world pixels, and the [`LayerGeometry`]
//! seam the scene answers it through.

use std::collections::HashMap;

use crate::collision::WrapPeriods;
use crate::ids::LayerId;
use crate::math::{RectangleF, SizeF, Vector2};
use crate::movement::WrapRange;
use crate::scene::{coordinates, CoordinateSystemType, SceneLayer, SceneManager};

/// The grid of one layer, as sprites need it: the tile size, the world position of cell (0, 0)
/// and the world-pixel step of one column and of one row - an AFFINE grid, which is exact for the
/// orthogonal, both isometric and both oblique coordinate systems - plus the layer's size in cells,
/// whether it wraps, and, for a scene layer, its coordinate system (on the two STAGGERED hex
/// systems positions then go through the scene's own exact projection, and the axes are only the
/// average step). Not in .NET as a type: the .NET sprite asks its layer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayerGrid {
    /// The size of one cell's box in world pixels (sprites align inside it).
    pub tile_size: SizeF,
    /// The world pixel of the top-left of cell (0, 0)'s box.
    pub origin_px: Vector2,
    /// The world-pixel step from one column to the next.
    pub column_axis: Vector2,
    /// The world-pixel step from one row to the next.
    pub row_axis: Vector2,
    /// The number of columns (0 = unknown; no column wrap range).
    pub columns: i32,
    /// The number of rows (0 = unknown; no row wrap range).
    pub rows: i32,
    /// Whether the layer repeats along its columns (periodic layer).
    pub wrap_columns: bool,
    /// Whether the layer repeats along its rows.
    pub wrap_rows: bool,
    /// The scene layer's coordinate system (`None`: the plain affine grid above). Only the hex
    /// systems change anything: their positions use the scene's staggered projection.
    pub coordinate_system: Option<CoordinateSystemType>,
}

impl Default for LayerGrid {
    /// An orthogonal grid of 32 x 32 cells at the world origin (the .NET `AddLayer` default tile
    /// size), of unknown size, not wrapping.
    fn default() -> Self {
        LayerGrid::orthogonal(SizeF::new(32.0, 32.0), Vector2::ZERO, 0, 0)
    }
}

impl LayerGrid {
    /// An orthogonal grid.
    pub fn orthogonal(tile_size: SizeF, origin_px: Vector2, columns: i32, rows: i32) -> LayerGrid {
        LayerGrid {
            tile_size,
            origin_px,
            column_axis: Vector2::new(tile_size.width, 0.0),
            row_axis: Vector2::new(0.0, tile_size.height),
            columns,
            rows,
            wrap_columns: false,
            wrap_rows: false,
            coordinate_system: None,
        }
    }

    /// A grid where one grid unit is one world pixel (a pixel layer for sprites placed by pixel;
    /// cells are 1 x 1). Not in .NET.
    pub fn pixels(width: i32, height: i32) -> LayerGrid {
        LayerGrid::orthogonal(SizeF::new(1.0, 1.0), Vector2::ZERO, width, height)
    }

    fn hex(&self) -> Option<CoordinateSystemType> {
        self.coordinate_system.filter(|k| k.is_hex())
    }

    /// The world pixel of the top-left of a (possibly fractional) cell's box.
    pub fn grid_to_world_px(&self, grid: Vector2) -> Vector2 {
        if let Some(kind) = self.hex() {
            return coordinates::grid_to_world_px(kind, grid, self.tile_size) + self.origin_px;
        }
        self.origin_px + self.column_axis * grid.x + self.row_axis * grid.y
    }

    /// A grid offset as a world-pixel offset (on a hex layer, the average step).
    pub fn grid_delta_to_world(&self, delta: Vector2) -> Vector2 {
        self.column_axis * delta.x + self.row_axis * delta.y
    }

    /// A grid offset for a world-pixel offset (`None` when the axes are not independent).
    pub fn world_delta_to_grid(&self, delta: Vector2) -> Option<Vector2> {
        let (a, b) = (self.column_axis, self.row_axis);
        let det = a.x * b.y - a.y * b.x;
        if !(det.is_finite() && det.abs() > f32::EPSILON) {
            return None;
        }
        Some(Vector2::new((delta.x * b.y - delta.y * b.x) / det, (a.x * delta.y - a.y * delta.x) / det))
    }

    /// The grid position whose box's top-left is at a world pixel (`None` when the axes are not
    /// independent).
    pub fn world_px_to_grid(&self, world: Vector2) -> Option<Vector2> {
        if let Some(kind) = self.hex() {
            return Some(coordinates::world_px_to_grid(kind, world - self.origin_px, self.tile_size));
        }
        self.world_delta_to_grid(world - self.origin_px)
    }

    /// The box of a cell (top-left from [`grid_to_world_px`](Self::grid_to_world_px), the tile
    /// size).
    pub fn cell_box(&self, grid: Vector2) -> RectangleF {
        let p = self.grid_to_world_px(grid);
        RectangleF::new(p.x, p.y, self.tile_size.width, self.tile_size.height)
    }

    /// The range a wrapping mover is kept in: columns `0..columns`, rows `0..rows` (an axis of
    /// unknown size does not wrap).
    pub fn wrap_range(&self) -> WrapRange {
        WrapRange { min: Vector2::ZERO, max: Vector2::new(self.columns.max(0) as f32, self.rows.max(0) as f32) }
    }

    /// The world-pixel periods of a wrapping layer (for collisions and drawing every image).
    pub fn wrap_periods(&self) -> WrapPeriods {
        WrapPeriods {
            column: (self.wrap_columns && self.columns > 0).then(|| self.column_axis * self.columns as f32),
            row: (self.wrap_rows && self.rows > 0).then(|| self.row_axis * self.rows as f32),
        }
    }
}

/// Where sprites learn their layers' grids: the scene manager answers it, and a plain map of
/// grids does for a game without scenes and for tests.
pub trait LayerGeometry {
    /// The grid of a layer, or `None` when the layer is not known.
    fn layer_grid(&self, layer: LayerId) -> Option<LayerGrid>;
}

impl LayerGrid {
    /// The grid of a scene layer: its tile size, size in cells, wrapping flags and coordinate
    /// system, and its axes sampled from the layer's own `grid_to_world_px` two cells out and
    /// halved (exact for the lattice systems; the average step of the hex systems, whose positions
    /// use the exact projection).
    pub fn from_scene_layer(layer: &SceneLayer) -> LayerGrid {
        let origin = layer.grid_to_world_px(Vector2::ZERO);
        let column_axis = (layer.grid_to_world_px(Vector2::new(2.0, 0.0)) - origin) * 0.5;
        let row_axis = (layer.grid_to_world_px(Vector2::new(0.0, 2.0)) - origin) * 0.5;
        LayerGrid {
            tile_size: layer.tile_size(),
            origin_px: origin,
            column_axis,
            row_axis,
            columns: layer.columns().min(i32::MAX as u32) as i32,
            rows: layer.rows().min(i32::MAX as u32) as i32,
            wrap_columns: layer.wrap_horizontally(),
            wrap_rows: layer.wrap_vertically(),
            coordinate_system: Some(layer.coordinate_system()),
        }
    }
}

impl LayerGeometry for SceneManager {
    fn layer_grid(&self, layer: LayerId) -> Option<LayerGrid> {
        self.layer(layer).map(LayerGrid::from_scene_layer)
    }
}

impl LayerGeometry for HashMap<LayerId, LayerGrid> {
    fn layer_grid(&self, layer: LayerId) -> Option<LayerGrid> {
        self.get(&layer).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::handle::Handle;

    #[test]
    fn orthogonal_round_trip() {
        let g = LayerGrid::orthogonal(SizeF::new(16.0, 8.0), Vector2::new(100.0, 50.0), 10, 5);
        let w = g.grid_to_world_px(Vector2::new(2.5, 3.0));
        assert_eq!(w, Vector2::new(140.0, 74.0));
        assert_eq!(g.world_px_to_grid(w), Some(Vector2::new(2.5, 3.0)));
        assert_eq!(g.cell_box(Vector2::new(1.0, 1.0)), RectangleF::new(116.0, 58.0, 16.0, 8.0));
        assert_eq!(g.wrap_range().max, Vector2::new(10.0, 5.0));
        assert!(g.wrap_periods().is_none());
    }

    #[test]
    fn isometric_affine_round_trip_and_periods() {
        // Rhombic isometric: one column steps (W/2, H/2), one row (-W/2, H/2).
        let mut g = LayerGrid {
            tile_size: SizeF::new(64.0, 32.0),
            origin_px: Vector2::ZERO,
            column_axis: Vector2::new(32.0, 16.0),
            row_axis: Vector2::new(-32.0, 16.0),
            columns: 8,
            rows: 8,
            wrap_columns: true,
            wrap_rows: false,
            coordinate_system: None,
        };
        let grid = Vector2::new(3.0, 2.0);
        let back = g.world_px_to_grid(g.grid_to_world_px(grid)).unwrap();
        assert!((back - grid).length() < 1e-4);
        assert_eq!(g.wrap_periods().column, Some(Vector2::new(256.0, 128.0)));
        assert_eq!(g.wrap_periods().row, None);
        g.row_axis = g.column_axis;
        assert_eq!(g.world_px_to_grid(Vector2::ZERO), None, "dependent axes cannot be inverted");
    }

    #[test]
    fn defaults_and_map_geometry() {
        let g = LayerGrid::default();
        assert_eq!(g.tile_size, SizeF::new(32.0, 32.0));
        assert_eq!(LayerGrid::pixels(320, 200).grid_to_world_px(Vector2::new(5.0, 6.0)), Vector2::new(5.0, 6.0));
        let mut map: HashMap<LayerId, LayerGrid> = HashMap::new();
        let l: LayerId = Handle::from_parts(1, 0);
        map.insert(l, g);
        assert_eq!(map.layer_grid(l), Some(g));
        assert_eq!(map.layer_grid(Handle::from_parts(2, 0)), None);
    }
}

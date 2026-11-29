//! [`Spacing`] and [`TilesheetRegion`]: one grid of frames in a tilesheet's image, with its
//! collision defaults and per-frame collision overrides.

use std::collections::BTreeMap;

use crate::collision::{CollisionAdjust, TileCollisionType};
use crate::math::{Rectangle, Size};

/// Pixels on each side of something (the .NET `Spacing(Left, Top, Right, Bottom)`): tile padding,
/// region margins and overhang.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Spacing {
    /// The left side.
    pub left: i32,
    /// The top side.
    pub top: i32,
    /// The right side.
    pub right: i32,
    /// The bottom side.
    pub bottom: i32,
}

impl Spacing {
    /// Nothing on any side.
    pub const NONE: Spacing = Spacing { left: 0, top: 0, right: 0, bottom: 0 };

    /// Spacing in the .NET argument order (left, top, right, bottom).
    pub const fn new(left: i32, top: i32, right: i32, bottom: i32) -> Spacing {
        Spacing { left, top, right, bottom }
    }

    /// The same on every side.
    pub const fn uniform(value: i32) -> Spacing {
        Spacing { left: value, top: value, right: value, bottom: value }
    }

    /// Whether any side is below zero.
    pub fn has_negative(self) -> bool {
        self.left < 0 || self.top < 0 || self.right < 0 || self.bottom < 0
    }

    /// Left plus right.
    pub fn horizontal(self) -> i32 {
        self.left.saturating_add(self.right)
    }

    /// Top plus bottom.
    pub fn vertical(self) -> i32 {
        self.top.saturating_add(self.bottom)
    }
}

fn clamp_i32(v: i64) -> i32 {
    v.clamp(i32::MIN as i64, i32::MAX as i64) as i32
}

/// The name of every tilesheet's first region (the .NET `TilesheetRegion.DefaultRegionName`).
pub const DEFAULT_REGION_NAME: &str = "default";

/// The frame grid of a region: `(columns, rows)`, as the .NET `GridSize` works it out - the region
/// margin is taken off the area first, then every frame takes its tile size plus its padding on
/// both sides; leftover pixels that do not make a whole frame are ignored. Zero when the pitch is
/// not positive.
pub fn grid_size_of(area: Rectangle, tile_size: Size, tile_padding: Spacing, region_margin: Spacing) -> (i64, i64) {
    let pitch_x = tile_padding.left as i64 + tile_size.width as i64 + tile_padding.right as i64;
    let pitch_y = tile_padding.top as i64 + tile_size.height as i64 + tile_padding.bottom as i64;
    let usable_w = area.width as i64 - region_margin.left as i64 - region_margin.right as i64;
    let usable_h = area.height as i64 - region_margin.top as i64 - region_margin.bottom as i64;
    let columns = if pitch_x > 0 && tile_size.width > 0 && usable_w > 0 { usable_w / pitch_x } else { 0 };
    let rows = if pitch_y > 0 && tile_size.height > 0 && usable_h > 0 { usable_h / pitch_y } else { 0 };
    (columns, rows)
}

/// Optional settings of a new region (the .NET `AddRegion` defaulted arguments, plus the
/// overhang).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RegionOptions {
    /// Pixels reserved around every frame (changes the pitch, not the frame size).
    pub tile_padding: Spacing,
    /// Pixels reserved once around the outside of the grid.
    pub region_margin: Spacing,
    /// How far a frame is DRAWN beyond its logical cell on each side (signed; rendering only).
    pub overhang: Spacing,
    /// The region's default collision inset.
    pub collision_adjust: CollisionAdjust,
    /// The region's default collision type.
    pub collision_type: TileCollisionType,
}

/// One grid of frames in a tilesheet image (the .NET `TilesheetRegion`). Geometry and collision
/// defaults are plain `pub` fields; per-frame collision overrides are kept by methods.
///
/// COLLISION METADATA, as .NET: every frame inherits the region's `collision_adjust` and
/// `collision_type` unless it has its own override. Setting a frame value ALWAYS records an
/// override, even when it equals the region default, so changing the region default later moves
/// only the frames that have none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TilesheetRegion {
    /// The region's name (unique in its tilesheet).
    pub name: String,
    /// The part of the image the region covers, in texels.
    pub area: Rectangle,
    /// The size of every frame.
    pub tile_size: Size,
    /// Pixels reserved around every frame.
    pub tile_padding: Spacing,
    /// Pixels reserved once around the outside of the grid.
    pub region_margin: Spacing,
    /// How far a frame is drawn beyond its cell on each side.
    pub overhang: Spacing,
    /// The default collision inset of every frame.
    pub collision_adjust: CollisionAdjust,
    /// The default collision type of every frame.
    pub collision_type: TileCollisionType,
    adjust_overrides: BTreeMap<(u32, u32), CollisionAdjust>,
    type_overrides: BTreeMap<(u32, u32), TileCollisionType>,
}

impl TilesheetRegion {
    /// A region with no padding, margin, overhang or collision defaults.
    pub fn new(name: &str, area: Rectangle, tile_size: Size) -> TilesheetRegion {
        TilesheetRegion::with_options(name, area, tile_size, RegionOptions::default())
    }

    /// A region with options.
    pub fn with_options(name: &str, area: Rectangle, tile_size: Size, options: RegionOptions) -> TilesheetRegion {
        TilesheetRegion {
            name: name.to_string(),
            area,
            tile_size,
            tile_padding: options.tile_padding,
            region_margin: options.region_margin,
            overhang: options.overhang,
            collision_adjust: options.collision_adjust,
            collision_type: options.collision_type,
            adjust_overrides: BTreeMap::new(),
            type_overrides: BTreeMap::new(),
        }
    }

    /// The distance from one frame's origin to the next (tile size plus padding on both sides;
    /// worked out in 64 bits and held to the `i32` range: the values may come from a file).
    pub fn pitch(&self) -> Size {
        Size::new(
            clamp_i32(self.tile_padding.left as i64 + self.tile_size.width as i64 + self.tile_padding.right as i64),
            clamp_i32(self.tile_padding.top as i64 + self.tile_size.height as i64 + self.tile_padding.bottom as i64),
        )
    }

    /// The frame grid, `(columns, rows)` (see [`grid_size_of`]).
    pub fn grid_size(&self) -> (i64, i64) {
        grid_size_of(self.area, self.tile_size, self.tile_padding, self.region_margin)
    }

    /// How many whole frames fit across.
    pub fn columns(&self) -> u32 {
        self.grid_size().0.clamp(0, u32::MAX as i64) as u32
    }

    /// How many whole frames fit down.
    pub fn rows(&self) -> u32 {
        self.grid_size().1.clamp(0, u32::MAX as i64) as u32
    }

    /// The number of frames.
    pub fn frame_count(&self) -> u64 {
        self.columns() as u64 * self.rows() as u64
    }

    /// Whether (x, y) is a frame of the grid.
    pub fn contains_frame(&self, x: u32, y: u32) -> bool {
        x < self.columns() && y < self.rows()
    }

    /// The texels of a frame (`None` outside the grid).
    pub fn frame_source_rect(&self, x: u32, y: u32) -> Option<Rectangle> {
        if !self.contains_frame(x, y) {
            return None;
        }
        let pitch = self.pitch();
        Some(Rectangle::new(
            clamp_i32(self.area.x as i64 + self.region_margin.left as i64 + x as i64 * pitch.width as i64 + self.tile_padding.left as i64),
            clamp_i32(self.area.y as i64 + self.region_margin.top as i64 + y as i64 * pitch.height as i64 + self.tile_padding.top as i64),
            self.tile_size.width,
            self.tile_size.height,
        ))
    }

    /// The texels a frame is DRAWN from: its source rectangle grown by the overhang (`None`
    /// outside the grid). Not in .NET as one call.
    pub fn frame_draw_source_rect(&self, x: u32, y: u32) -> Option<Rectangle> {
        let r = self.frame_source_rect(x, y)?;
        let o = self.overhang;
        Some(Rectangle::new(
            clamp_i32(r.x as i64 - o.left as i64),
            clamp_i32(r.y as i64 - o.top as i64),
            clamp_i32(r.width as i64 + o.left as i64 + o.right as i64),
            clamp_i32(r.height as i64 + o.top as i64 + o.bottom as i64),
        ))
    }

    /// The region's default collision area: the default inset applied to one cell at (0, 0).
    pub fn collision_area(&self) -> Rectangle {
        self.collision_adjust.apply_to(Rectangle::new(0, 0, self.tile_size.width, self.tile_size.height))
    }

    /// A frame's collision inset: its override, else the region default.
    pub fn get_frame_collision_adjust(&self, x: u32, y: u32) -> CollisionAdjust {
        self.adjust_overrides.get(&(x, y)).copied().unwrap_or(self.collision_adjust)
    }

    /// A frame's own collision-inset override, if it has one.
    pub fn try_get_frame_collision_adjust_override(&self, x: u32, y: u32) -> Option<CollisionAdjust> {
        self.adjust_overrides.get(&(x, y)).copied()
    }

    /// Records a frame's collision-inset override (always an override, even when it equals the
    /// region default).
    pub fn set_frame_collision_adjust(&mut self, x: u32, y: u32, value: CollisionAdjust) {
        self.adjust_overrides.insert((x, y), value);
    }

    /// Removes a frame's collision-inset override; returns whether it had one.
    pub fn clear_frame_collision_adjust_override(&mut self, x: u32, y: u32) -> bool {
        self.adjust_overrides.remove(&(x, y)).is_some()
    }

    /// A frame's collision area: its inset applied to one cell at (0, 0).
    pub fn get_frame_collision_area(&self, x: u32, y: u32) -> Rectangle {
        self.get_frame_collision_adjust(x, y).apply_to(Rectangle::new(0, 0, self.tile_size.width, self.tile_size.height))
    }

    /// A frame's collision type: its override, else the region default.
    pub fn get_frame_collision_type(&self, x: u32, y: u32) -> TileCollisionType {
        self.type_overrides.get(&(x, y)).copied().unwrap_or(self.collision_type)
    }

    /// A frame's own collision-type override, if it has one.
    pub fn try_get_frame_collision_type_override(&self, x: u32, y: u32) -> Option<TileCollisionType> {
        self.type_overrides.get(&(x, y)).copied()
    }

    /// Records a frame's collision-type override.
    pub fn set_frame_collision_type(&mut self, x: u32, y: u32, value: TileCollisionType) {
        self.type_overrides.insert((x, y), value);
    }

    /// Removes a frame's collision-type override; returns whether it had one.
    pub fn clear_frame_collision_type_override(&mut self, x: u32, y: u32) -> bool {
        self.type_overrides.remove(&(x, y)).is_some()
    }

    /// Every collision-inset override, by (x, y), in order.
    pub fn frame_collision_adjust_overrides(&self) -> impl Iterator<Item = ((u32, u32), CollisionAdjust)> + '_ {
        self.adjust_overrides.iter().map(|(k, v)| (*k, *v))
    }

    /// Every collision-type override, by (x, y), in order.
    pub fn frame_collision_type_overrides(&self) -> impl Iterator<Item = ((u32, u32), TileCollisionType)> + '_ {
        self.type_overrides.iter().map(|(k, v)| (*k, *v))
    }

    /// Removes every per-frame override. Not in .NET.
    pub fn clear_frame_overrides(&mut self) {
        self.adjust_overrides.clear();
        self.type_overrides.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_counts_whole_frames_with_padding_and_margin() {
        // Three 16-px tiles, 1 px padding on every side (pitch 18), 2 px margin on every side.
        let r = TilesheetRegion::with_options(
            "r",
            Rectangle::new(10, 20, 2 + 3 * 18 + 2 + 5, 2 + 18 + 2),
            Size::new(16, 16),
            RegionOptions { tile_padding: Spacing::uniform(1), region_margin: Spacing::uniform(2), ..RegionOptions::default() },
        );
        assert_eq!(r.pitch(), Size::new(18, 18));
        assert_eq!(r.grid_size(), (3, 1), "leftover pixels are ignored");
        assert_eq!(r.frame_count(), 3);
        assert_eq!(r.frame_source_rect(0, 0), Some(Rectangle::new(13, 23, 16, 16)));
        assert_eq!(r.frame_source_rect(2, 0), Some(Rectangle::new(13 + 36, 23, 16, 16)));
        assert_eq!(r.frame_source_rect(3, 0), None);
        assert_eq!(r.frame_source_rect(0, 1), None);
    }

    #[test]
    fn degenerate_geometry_gives_no_frames() {
        assert_eq!(grid_size_of(Rectangle::new(0, 0, 32, 32), Size::new(0, 16), Spacing::NONE, Spacing::NONE), (0, 2));
        assert_eq!(grid_size_of(Rectangle::new(0, 0, 32, 32), Size::new(16, 16), Spacing::NONE, Spacing::uniform(20)), (0, 0));
        assert_eq!(grid_size_of(Rectangle::new(0, 0, -5, 32), Size::new(16, 16), Spacing::NONE, Spacing::NONE), (0, 2));
        assert_eq!(grid_size_of(Rectangle::new(0, 0, 32, 32), Size::new(-16, 16), Spacing::uniform(10), Spacing::NONE), (0, 0));
        assert_eq!(grid_size_of(Rectangle::new(0, 0, 32, 32), Size::new(48, 16), Spacing::NONE, Spacing::NONE), (0, 2));
    }

    #[test]
    fn overhang_grows_the_drawn_source() {
        let r = TilesheetRegion::with_options(
            "r",
            Rectangle::new(0, 0, 64, 64),
            Size::new(32, 32),
            RegionOptions { overhang: Spacing::new(1, 8, 2, 0), ..RegionOptions::default() },
        );
        assert_eq!(r.frame_draw_source_rect(1, 1), Some(Rectangle::new(31, 24, 35, 40)));
        assert_eq!(r.frame_draw_source_rect(2, 0), None);
    }

    #[test]
    fn frame_overrides_survive_a_change_of_the_region_default() {
        let mut r = TilesheetRegion::new("r", Rectangle::new(0, 0, 64, 32), Size::new(32, 32));
        r.collision_adjust = CollisionAdjust::new(1, 1, 1, 1);
        r.set_frame_collision_adjust(1, 0, CollisionAdjust::new(1, 1, 1, 1));
        r.collision_adjust = CollisionAdjust::new(4, 0, 2, 2);
        assert_eq!(r.get_frame_collision_adjust(0, 0), CollisionAdjust::new(4, 0, 2, 2));
        assert_eq!(r.get_frame_collision_adjust(1, 0), CollisionAdjust::new(1, 1, 1, 1), "an override equal to the old default stays");
        assert_eq!(r.collision_area(), Rectangle::new(2, 4, 28, 28));
        assert_eq!(r.get_frame_collision_area(1, 0), Rectangle::new(1, 1, 30, 30));
        assert!(r.clear_frame_collision_adjust_override(1, 0));
        assert!(!r.clear_frame_collision_adjust_override(1, 0));
        assert_eq!(r.try_get_frame_collision_adjust_override(1, 0), None);

        r.collision_type = TileCollisionType::Blocking;
        r.set_frame_collision_type(0, 0, TileCollisionType::None);
        assert_eq!(r.get_frame_collision_type(0, 0), TileCollisionType::None);
        assert_eq!(r.get_frame_collision_type(1, 0), TileCollisionType::Blocking);
        assert_eq!(r.try_get_frame_collision_type_override(0, 0), Some(TileCollisionType::None));
        assert!(r.clear_frame_collision_type_override(0, 0));
        assert_eq!(r.get_frame_collision_type(0, 0), TileCollisionType::Blocking);
    }

    #[test]
    fn region_round_trips_through_the_public_api() {
        let mut r = TilesheetRegion::with_options(
            "walls",
            Rectangle::new(8, 8, 96, 64),
            Size::new(16, 16),
            RegionOptions {
                tile_padding: Spacing::new(0, 0, 2, 2),
                region_margin: Spacing::uniform(1),
                overhang: Spacing::new(0, 4, 0, 0),
                collision_adjust: CollisionAdjust::new(2, 0, 1, 1),
                collision_type: TileCollisionType::Blocking,
            },
        );
        r.set_frame_collision_adjust(1, 2, CollisionAdjust::new(-1, -1, -1, -1));
        r.set_frame_collision_type(3, 0, TileCollisionType::Trigger);

        let mut copy = TilesheetRegion::new(&r.name, r.area, r.tile_size);
        copy.tile_padding = r.tile_padding;
        copy.region_margin = r.region_margin;
        copy.overhang = r.overhang;
        copy.collision_adjust = r.collision_adjust;
        copy.collision_type = r.collision_type;
        for ((x, y), v) in r.frame_collision_adjust_overrides() {
            copy.set_frame_collision_adjust(x, y, v);
        }
        for ((x, y), v) in r.frame_collision_type_overrides() {
            copy.set_frame_collision_type(x, y, v);
        }
        assert_eq!(copy, r);
        copy.clear_frame_overrides();
        assert_eq!(copy.frame_collision_adjust_overrides().count(), 0);
        assert!(Spacing::new(0, -1, 0, 0).has_negative());
        assert_eq!((Spacing::new(1, 2, 3, 4).horizontal(), Spacing::new(1, 2, 3, 4).vertical()), (4, 6));
    }

    #[test]
    fn extreme_numbers_from_a_file_neither_overflow_nor_panic() {
        let mut r = TilesheetRegion::new("x", Rectangle::new(i32::MAX - 10, i32::MAX - 10, i32::MAX, i32::MAX), Size::new(1, 1));
        r.tile_padding = Spacing::new(i32::MAX, i32::MAX, i32::MAX, i32::MAX);
        r.overhang = Spacing::new(i32::MIN, i32::MIN, i32::MAX, i32::MAX);
        r.collision_adjust = CollisionAdjust::new(i32::MAX, i32::MIN, i32::MAX, i32::MIN);
        std::panic::catch_unwind(|| {
            let _ = r.pitch();
            let _ = r.tile_padding.horizontal();
            let _ = r.tile_padding.vertical();
            let _ = r.collision_area();
            let _ = r.frame_source_rect(0, 0);
            let _ = r.frame_draw_source_rect(0, 0);
        })
        .expect("no overflow");
        r.tile_padding = Spacing::NONE;
        let f = r.frame_source_rect(0, 0).unwrap();
        assert_eq!(f.x, i32::MAX - 10);
        let d = r.frame_draw_source_rect(0, 0).unwrap();
        assert_eq!(d.x, i32::MAX, "held to the i32 range");
    }
}

//! The demo's own pictures, made in code (no file needed): a 16 px tile sheet for the scenes and the platformer
//! (the runner's three frames, a coin, ground, a block, a background brick, a cloud), a 32 px sheet of cell shapes
//! for the coordinate-system test (a square, a diamond, a flat-top and a pointed-top hexagon, a slanted cell), and
//! the slider puzzle's numbered tiles are drawn with shapes and text. Straight-alpha sRGB RGBA8, as the engine takes.

/// The scene sheet's size: 4 x 2 tiles of 16 px.
pub const SHEET_W: u32 = 64;
/// Its height.
pub const SHEET_H: u32 = 32;
/// The tile size.
pub const TILE: u32 = 16;

fn put(px: &mut [u8], w: u32, x: u32, y: u32, c: [u8; 4]) {
    let i = ((y * w + x) * 4) as usize;
    px[i..i + 4].copy_from_slice(&c);
}

/// The scene sheet. Row 0: runner frames 0-2, a coin. Row 1: ground, a block, a background brick, a cloud.
pub fn scene_sheet() -> Vec<u8> {
    let mut px = vec![0u8; (SHEET_W * SHEET_H * 4) as usize];
    for ty in 0..2 {
        for tx in 0..4 {
            for y in 0..TILE {
                for x in 0..TILE {
                    let c = tile_pixel(tx, ty, x as i32, y as i32);
                    put(&mut px, SHEET_W, tx * TILE + x, ty * TILE + y, c);
                }
            }
        }
    }
    px
}

fn tile_pixel(tx: u32, ty: u32, x: i32, y: i32) -> [u8; 4] {
    const NONE: [u8; 4] = [0, 0, 0, 0];
    match (tx, ty) {
        // The runner: a head, a body, legs that change with the frame.
        (f @ 0..=2, 0) => {
            let head = (x - 8).pow(2) + (y - 4).pow(2) <= 9;
            let body = (5..=10).contains(&x) && (7..=11).contains(&y);
            let stride = [0, 2, -2][f as usize];
            let leg_a = y >= 12 && (x - (6 + stride)).abs() <= 1;
            let leg_b = y >= 12 && (x - (10 - stride)).abs() <= 1;
            if head {
                [250, 220, 180, 255]
            } else if body {
                [40, 170, 90, 255]
            } else if leg_a || leg_b {
                [30, 60, 140, 255]
            } else {
                NONE
            }
        }
        (3, 0) => {
            let d = (x - 8).pow(2) + (y - 8).pow(2);
            if d <= 20 {
                [255, 215, 40, 255]
            } else if d <= 30 {
                [190, 140, 20, 255]
            } else {
                NONE
            }
        }
        (0, 1) => {
            if y < 3 {
                [70, 180, 60, 255]
            } else {
                let speck = (x * 7 + y * 13) % 11 == 0;
                if speck { [120, 80, 50, 255] } else { [150, 100, 60, 255] }
            }
        }
        (1, 1) => {
            let edge = x == 0 || y == 0 || x == 15 || y == 15;
            if edge { [90, 90, 100, 255] } else { [150, 150, 165, 255] }
        }
        (2, 1) => {
            let mortar = y % 8 == 0 || (x + if (y / 8) % 2 == 0 { 0 } else { 8 }) % 16 == 0;
            if mortar { [30, 34, 70, 255] } else { [50, 58, 110, 255] }
        }
        (3, 1) => {
            let a = (x - 6).pow(2) + (y - 9).pow(2) <= 16;
            let b = (x - 10).pow(2) + (y - 8).pow(2) <= 20;
            if a || b { [235, 240, 255, 230] } else { NONE }
        }
        _ => NONE,
    }
}

/// The shapes sheet's size: 5 cells of 32 px in a row.
pub const SHAPES_W: u32 = 160;
/// Its height.
pub const SHAPES_H: u32 = 32;

/// The shapes sheet: a square, a diamond (isometric), a flat-top hexagon, a pointed-top hexagon, a slanted cell
/// (oblique), each white with a darker rim (the tiles tint them).
pub fn shapes_sheet() -> Vec<u8> {
    let mut px = vec![0u8; (SHAPES_W * SHAPES_H * 4) as usize];
    for shape in 0..5u32 {
        for y in 0..32 {
            for x in 0..32 {
                let (fx, fy) = (x as f32 + 0.5 - 16.0, y as f32 + 0.5 - 16.0);
                let inside = |shrink: f32| match shape {
                    0 => fx.abs() <= 16.0 - shrink && fy.abs() <= 16.0 - shrink,
                    1 => fx.abs() / 16.0 + fy.abs() / 16.0 <= 1.0 - shrink / 16.0,
                    2 => fy.abs() <= 13.86 - shrink && fx.abs() * 0.866 + fy.abs() * 0.5 <= 13.86 - shrink,
                    3 => fx.abs() <= 13.86 - shrink && fy.abs() * 0.866 + fx.abs() * 0.5 <= 13.86 - shrink,
                    _ => fy.abs() <= 16.0 - shrink && (fx - fy * 0.5).abs() <= 8.0 - shrink * 0.5,
                };
                let c = if inside(2.0) { [255, 255, 255, 255] } else if inside(0.0) { [120, 120, 120, 255] } else { [0, 0, 0, 0] };
                put(&mut px, SHAPES_W, shape * 32 + x, y, c);
            }
        }
    }
    px
}

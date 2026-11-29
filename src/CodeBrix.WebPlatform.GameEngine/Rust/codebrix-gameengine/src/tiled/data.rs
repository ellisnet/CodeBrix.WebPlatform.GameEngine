//! Tile-layer data: global tile ids with their flip bits ([`TiledCell`]), and the CSV and
//! base64 encodings Tiled writes - base64 uncompressed or compressed with zlib, gzip or zstd
//! (the decompression, bounded by the layer's cell count, is [`super::compressed`]).

use super::compressed::{decompress_layer_data, LayerCompression};
use crate::error::EngineError;

/// The flip bit for a horizontal flip.
pub const FLIPPED_HORIZONTALLY: u32 = 0x8000_0000;
/// The flip bit for a vertical flip.
pub const FLIPPED_VERTICALLY: u32 = 0x4000_0000;
/// The flip bit for an anti-diagonal flip (x and y swapped).
pub const FLIPPED_DIAGONALLY: u32 = 0x2000_0000;
/// The bit for a 120-degree rotation of a hexagonal tile.
pub const ROTATED_HEXAGONAL_120: u32 = 0x1000_0000;
/// Every flag bit.
pub const FLAG_BITS: u32 = FLIPPED_HORIZONTALLY | FLIPPED_VERTICALLY | FLIPPED_DIAGONALLY | ROTATED_HEXAGONAL_120;

/// One non-empty cell of a tile layer: its global tile id with the flag bits taken off, and the
/// flags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct TiledCell {
    /// The global tile id (never 0: 0 is an empty cell).
    pub gid: u32,
    /// Flipped left to right.
    pub flip_horizontal: bool,
    /// Flipped top to bottom.
    pub flip_vertical: bool,
    /// Flipped across the anti-diagonal (x and y swapped).
    pub flip_diagonal: bool,
    /// Rotated by 120 degrees (hexagonal maps only).
    pub rotated_hex_120: bool,
}

impl TiledCell {
    /// The cell of a raw value as Tiled writes it (`None` for an empty cell).
    pub fn from_raw(raw: u32) -> Option<TiledCell> {
        let gid = raw & !FLAG_BITS;
        (gid != 0).then_some(TiledCell {
            gid,
            flip_horizontal: raw & FLIPPED_HORIZONTALLY != 0,
            flip_vertical: raw & FLIPPED_VERTICALLY != 0,
            flip_diagonal: raw & FLIPPED_DIAGONALLY != 0,
            rotated_hex_120: raw & ROTATED_HEXAGONAL_120 != 0,
        })
    }

    /// The raw value with the flags put back.
    pub fn to_raw(self) -> u32 {
        let mut raw = self.gid & !FLAG_BITS;
        if self.flip_horizontal {
            raw |= FLIPPED_HORIZONTALLY;
        }
        if self.flip_vertical {
            raw |= FLIPPED_VERTICALLY;
        }
        if self.flip_diagonal {
            raw |= FLIPPED_DIAGONALLY;
        }
        if self.rotated_hex_120 {
            raw |= ROTATED_HEXAGONAL_120;
        }
        raw
    }

    /// Whether the cell is flipped in any way.
    pub fn is_flipped(self) -> bool {
        self.flip_horizontal || self.flip_vertical || self.flip_diagonal
    }

    /// The clockwise rotation in degrees the flips amount to, when they are a pure rotation
    /// (none: 0; horizontal + vertical: 180; diagonal + horizontal: 90; diagonal + vertical: 270);
    /// `None` when they mirror the tile (one flip alone, or all three).
    pub fn rotation_degrees(self) -> Option<f32> {
        match (self.flip_horizontal, self.flip_vertical, self.flip_diagonal) {
            (false, false, false) => Some(0.0),
            (true, true, false) => Some(180.0),
            (true, false, true) => Some(90.0),
            (false, true, true) => Some(270.0),
            _ => None,
        }
    }
}

/// Reads CSV layer data: `count` raw values (whitespace and line breaks ignored).
pub fn decode_csv(text: &str, count: usize) -> Result<Vec<u32>, EngineError> {
    // Never more room than the text can fill (a value and its comma take two characters at
    // least): a count from a hostile header does not allocate by itself.
    let mut out = Vec::with_capacity(count.min(text.len() / 2 + 1));
    for (i, item) in text.split(',').enumerate() {
        let item = item.trim();
        if item.is_empty() {
            if i == 0 && count == 0 {
                continue;
            }
            return Err(EngineError::format("Tiled map", format!("the CSV layer data has an empty value at position {}", i + 1)));
        }
        let v: u32 = item
            .parse()
            .map_err(|_| EngineError::format("Tiled map", format!("the CSV layer data has \"{item}\" at position {}, which is not a tile id", i + 1)))?;
        if out.len() == count {
            return Err(EngineError::format("Tiled map", format!("the CSV layer data holds more than the layer's {count} cells")));
        }
        out.push(v);
    }
    check_count(out, count, "CSV")
}

fn check_count(values: Vec<u32>, count: usize, what: &str) -> Result<Vec<u32>, EngineError> {
    if values.len() != count {
        return Err(EngineError::format("Tiled map", format!("the {what} layer data holds {} tiles; the layer has {count} cells", values.len())));
    }
    Ok(values)
}

/// Reads base64 layer data: `count` little-endian 32-bit raw values. `compression` is the
/// `compression` attribute: none / empty (uncompressed), `zlib`, `gzip` or `zstd` (decompressed
/// to exactly `4 * count` bytes, never more - see [`decompress_layer_data`]); any other name is
/// refused with [`EngineError::Unsupported`].
pub fn decode_base64(text: &str, compression: Option<&str>, count: usize) -> Result<Vec<u32>, EngineError> {
    let compression = match compression.map(str::trim).filter(|c| !c.is_empty()) {
        None => None,
        Some(name) => Some(
            LayerCompression::from_name(name)
                .ok_or_else(|| EngineError::Unsupported(format!("Tiled layer data compression \"{name}\" is not known (zlib, gzip and zstd are read)")))?,
        ),
    };
    let mut bytes = base64_decode(text)?;
    if let Some(c) = compression {
        let expected = count
            .checked_mul(4)
            .ok_or_else(|| EngineError::format("Tiled map", format!("a layer of {count} cells is more than the engine reads")))?;
        bytes = decompress_layer_data(c, &bytes, expected)?;
    }
    if bytes.len() % 4 != 0 {
        return Err(EngineError::format("Tiled map", format!("the base64 layer data is {} bytes, not a whole number of 4-byte tile ids", bytes.len())));
    }
    let values = bytes.as_chunks::<4>().0.iter().map(|c| u32::from_le_bytes(*c)).collect();
    check_count(values, count, "base64")
}

/// Decodes standard base64 (RFC 4648 alphabet, `=` padding optional, whitespace ignored).
pub fn base64_decode(text: &str) -> Result<Vec<u8>, EngineError> {
    fn value(c: u8) -> Option<u32> {
        match c {
            b'A'..=b'Z' => Some((c - b'A') as u32),
            b'a'..=b'z' => Some((c - b'a') as u32 + 26),
            b'0'..=b'9' => Some((c - b'0') as u32 + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    let mut acc = 0u32;
    let mut bits = 0u32;
    let mut padding = 0usize;
    for (i, c) in text.bytes().enumerate() {
        if c.is_ascii_whitespace() {
            continue;
        }
        if c == b'=' {
            padding += 1;
            continue;
        }
        if padding > 0 {
            return Err(EngineError::format("Tiled map", format!("the base64 layer data goes on after its padding (at character {})", i + 1)));
        }
        let v = value(c).ok_or_else(|| EngineError::format("Tiled map", format!("the base64 layer data holds '{}' at character {}", c as char, i + 1)))?;
        acc = (acc << 6) | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    if bits >= 6 || padding > 2 {
        return Err(EngineError::format("Tiled map", "the base64 layer data is cut short"));
    }
    Ok(out)
}

#[cfg(test)]
pub(crate) fn base64_encode(bytes: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = (b[0] as u32) << 16 | (b[1] as u32) << 8 | b[2] as u32;
        out.push(A[(n >> 18) as usize & 63] as char);
        out.push(A[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { A[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { A[n as usize & 63] as char } else { '=' });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_come_off_and_go_back() {
        assert_eq!(TiledCell::from_raw(0), None);
        assert_eq!(TiledCell::from_raw(FLIPPED_HORIZONTALLY), None, "flags on an empty cell");
        let c = TiledCell::from_raw(5 | FLIPPED_HORIZONTALLY | FLIPPED_DIAGONALLY).unwrap();
        assert_eq!(c.gid, 5);
        assert!(c.flip_horizontal && c.flip_diagonal && !c.flip_vertical && !c.rotated_hex_120);
        assert_eq!(c.to_raw(), 5 | FLIPPED_HORIZONTALLY | FLIPPED_DIAGONALLY);
        assert!(c.is_flipped());
        assert!(TiledCell::from_raw(7 | ROTATED_HEXAGONAL_120).unwrap().rotated_hex_120);
        assert_eq!(TiledCell::from_raw(7 | ROTATED_HEXAGONAL_120).unwrap().to_raw(), 7 | ROTATED_HEXAGONAL_120);
    }

    #[test]
    fn flips_that_are_rotations() {
        let r = |h, v, d| TiledCell { gid: 1, flip_horizontal: h, flip_vertical: v, flip_diagonal: d, rotated_hex_120: false }.rotation_degrees();
        assert_eq!(r(false, false, false), Some(0.0));
        assert_eq!(r(true, true, false), Some(180.0));
        assert_eq!(r(true, false, true), Some(90.0));
        assert_eq!(r(false, true, true), Some(270.0));
        assert_eq!(r(true, false, false), None);
        assert_eq!(r(false, true, false), None);
        assert_eq!(r(false, false, true), None);
        assert_eq!(r(true, true, true), None);
    }

    #[test]
    fn csv() {
        assert_eq!(decode_csv("\n1,2,\n0,2147483649\n", 4).unwrap(), vec![1, 2, 0, 2_147_483_649]);
        assert!(decode_csv("1,2", 3).is_err());
        assert!(decode_csv("1,,2", 3).is_err());
        assert!(decode_csv("1,x", 2).is_err());
        assert!(decode_csv("1,-2", 2).is_err());
        assert_eq!(decode_csv("  ", 0).unwrap(), Vec::<u32>::new());
    }

    #[test]
    fn base64_round_trips() {
        for n in 0..10usize {
            let bytes: Vec<u8> = (0..n as u8).map(|b| b.wrapping_mul(37)).collect();
            assert_eq!(base64_decode(&base64_encode(&bytes)).unwrap(), bytes);
        }
        assert_eq!(base64_decode("TWFu").unwrap(), b"Man");
        assert_eq!(base64_decode(" TW\nE= ").unwrap(), b"Ma");
        assert_eq!(base64_decode("TQ").unwrap(), b"M", "padding is optional");
        assert!(base64_decode("TW*u").is_err());
        assert!(base64_decode("TQ==TQ").is_err());
        assert!(base64_decode("T").is_err());
    }

    #[test]
    fn base64_layer_data() {
        let raw: Vec<u8> = [1u32, 0, 3 | FLIPPED_VERTICALLY].iter().flat_map(|v| v.to_le_bytes()).collect();
        let text = base64_encode(&raw);
        assert_eq!(decode_base64(&text, None, 3).unwrap(), vec![1, 0, 3 | FLIPPED_VERTICALLY]);
        assert_eq!(decode_base64(&text, Some(""), 3).unwrap().len(), 3);
        assert!(decode_base64(&text, None, 4).is_err());
        assert!(decode_base64(&base64_encode(&[1, 2, 3]), None, 1).is_err());
        for c in ["zlib", "gzip", "zstd"] {
            // Uncompressed bytes under a compression name: not a stream of that kind.
            let e = decode_base64(&text, Some(c), 3).unwrap_err();
            assert!(matches!(e, EngineError::Format { .. }), "{c}: {e}");
            assert!(e.to_string().contains(c), "{e}");
        }
        let e = decode_base64(&text, Some("lz4"), 3).unwrap_err();
        assert!(matches!(e, EngineError::Unsupported(_)) && e.to_string().contains("lz4"), "{e}");
    }
}

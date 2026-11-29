//! Compressed tile-layer data: the zlib, gzip and Zstandard streams Tiled writes inside base64
//! layer data (`<data encoding="base64" compression="zlib|gzip|zstd">`).
//!
//! EVERY SIZE IS BOUNDED BY THE LAYER, never by the stream: a layer of `n` cells holds exactly
//! `4 * n` bytes, and that number (itself capped by the engine's cell limits before any data is
//! read) is the most the decompressor is ever allowed to produce. The output is STREAMED into a
//! buffer that starts small and grows only as real bytes arrive, with a hard cap of that size
//! plus one byte: a stream that would give more (a "decompression bomb" claiming a small layer)
//! is refused as soon as it passes the cap, whatever the stream says about itself; one that gives
//! less is refused too. Nothing is allocated from a length read out of the stream - with one
//! bounded exception, a Zstandard frame's window, which the decoder reserves up front and which
//! is refused above [`MAX_ZSTD_WINDOW_ALLOWANCE`] or the layer's size, whichever is larger.
//!
//! A corrupt stream, a failed checksum (zlib's Adler-32, gzip's CRC-32 and length, a Zstandard
//! frame's content checksum when the frame carries one), a stream cut short and bytes after the
//! end of the stream are all [`EngineError::Format`] errors - never a panic.

use std::io::Read;

use crate::error::EngineError;

/// The largest Zstandard window (the history a frame's decoder keeps, reserved up front) the
/// engine accepts for a layer smaller than it: 8 MiB, which covers what the zstd command line and
/// library write at every standard level. A frame that declares a larger window than both this
/// and the layer's own size is refused before anything is decoded.
pub const MAX_ZSTD_WINDOW_ALLOWANCE: usize = 8 << 20;

/// The compression of a tile layer's base64 data (the `compression` attribute).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LayerCompression {
    /// zlib (RFC 1950: a DEFLATE stream with an Adler-32 checksum).
    Zlib,
    /// gzip (RFC 1952: a DEFLATE stream with a CRC-32 and the length).
    Gzip,
    /// Zstandard (RFC 8878), one frame.
    Zstd,
}

impl LayerCompression {
    /// The compression an attribute value names (`zlib`, `gzip`, `zstd`), `None` for any other.
    pub fn from_name(name: &str) -> Option<LayerCompression> {
        match name.trim() {
            "zlib" => Some(LayerCompression::Zlib),
            "gzip" => Some(LayerCompression::Gzip),
            "zstd" => Some(LayerCompression::Zstd),
            _ => None,
        }
    }

    /// The attribute value Tiled writes for it.
    pub fn name(self) -> &'static str {
        match self {
            LayerCompression::Zlib => "zlib",
            LayerCompression::Gzip => "gzip",
            LayerCompression::Zstd => "zstd",
        }
    }
}

fn bad(compression: LayerCompression, message: impl std::fmt::Display) -> EngineError {
    EngineError::format("Tiled map", format!("the {} layer data {message}", compression.name()))
}

/// Decompresses one layer's data, which must come to exactly `expected_len` bytes (4 bytes a
/// cell). The output never grows past `expected_len + 1` bytes, whatever the stream claims:
/// longer, shorter, corrupt, cut short, a wrong checksum or bytes after the end of the stream
/// are format errors.
pub fn decompress_layer_data(compression: LayerCompression, bytes: &[u8], expected_len: usize) -> Result<Vec<u8>, EngineError> {
    match compression {
        LayerCompression::Zlib => {
            let mut decoder = flate2::bufread::ZlibDecoder::new(bytes);
            let out = read_capped(&mut decoder, compression, expected_len)?;
            no_trailing_bytes(compression, decoder.into_inner())?;
            Ok(out)
        }
        LayerCompression::Gzip => {
            let mut decoder = flate2::bufread::GzDecoder::new(bytes);
            let out = read_capped(&mut decoder, compression, expected_len)?;
            no_trailing_bytes(compression, decoder.into_inner())?;
            Ok(out)
        }
        LayerCompression::Zstd => decompress_zstd(bytes, expected_len),
    }
}

/// Reads the whole stream with a hard cap of `expected_len + 1` bytes; exactly `expected_len`
/// is required.
fn read_capped(reader: &mut impl Read, compression: LayerCompression, expected_len: usize) -> Result<Vec<u8>, EngineError> {
    const START: usize = 64 * 1024;
    let mut out = Vec::with_capacity(expected_len.saturating_add(1).min(START));
    let cap = expected_len as u64 + 1;
    reader
        .take(cap)
        .read_to_end(&mut out)
        .map_err(|e| bad(compression, format_args!("is not a valid {} stream ({e})", compression.name())))?;
    check_len(compression, out.len(), expected_len)?;
    Ok(out)
}

fn check_len(compression: LayerCompression, got: usize, expected_len: usize) -> Result<(), EngineError> {
    if got > expected_len {
        return Err(bad(
            compression,
            format_args!("decompresses to more than the layer's {expected_len} bytes ({} cells); it was stopped there", expected_len / 4),
        ));
    }
    if got != expected_len {
        return Err(bad(compression, format_args!("decompresses to {got} bytes; the layer has {expected_len} ({} cells)", expected_len / 4)));
    }
    Ok(())
}

fn no_trailing_bytes(compression: LayerCompression, rest: &[u8]) -> Result<(), EngineError> {
    if rest.is_empty() {
        Ok(())
    } else {
        Err(bad(compression, format_args!("has {} bytes after the end of its {} stream", rest.len(), compression.name())))
    }
}

/// What the engine needs from a Zstandard frame header, read by the engine itself so that the
/// frame's claims are checked before the decoder reserves anything.
struct ZstdHeader {
    window: u64,
    content_size: Option<u64>,
    dictionary: bool,
}

fn read_zstd_header(bytes: &[u8]) -> Result<ZstdHeader, EngineError> {
    const C: LayerCompression = LayerCompression::Zstd;
    let short = || bad(C, "is cut short inside its frame header");
    if bytes.len() < 4 {
        return Err(short());
    }
    let magic = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
    if magic & 0xFFFF_FFF0 == 0x184D_2A50 {
        return Err(bad(C, "starts with a skippable frame, not a Zstandard frame"));
    }
    if magic != 0xFD2F_B528 {
        return Err(bad(C, "does not start with a Zstandard frame"));
    }
    let descriptor = *bytes.get(4).ok_or_else(short)?;
    if descriptor & 0x08 != 0 {
        return Err(bad(C, "has a frame header with its reserved bit set"));
    }
    let single_segment = descriptor & 0x20 != 0;
    let dictionary_field = match descriptor & 0x03 {
        0 => 0,
        1 => 1,
        2 => 2,
        _ => 4,
    };
    let content_field = match descriptor >> 6 {
        0 => usize::from(single_segment),
        1 => 2,
        2 => 4,
        _ => 8,
    };
    let mut at = 5;
    let window_descriptor = if single_segment {
        None
    } else {
        let b = *bytes.get(at).ok_or_else(short)?;
        at += 1;
        Some(b)
    };
    let dictionary = if dictionary_field > 0 {
        let field = bytes.get(at..at + dictionary_field).ok_or_else(short)?;
        at += dictionary_field;
        field.iter().any(|b| *b != 0)
    } else {
        false
    };
    let content_size = if content_field > 0 {
        let field = bytes.get(at..at + content_field).ok_or_else(short)?;
        let mut v = [0u8; 8];
        v[..content_field].copy_from_slice(field);
        let raw = u64::from_le_bytes(v);
        // A two-byte field holds the size minus 256 (RFC 8878, Frame_Content_Size).
        Some(if content_field == 2 { raw + 256 } else { raw })
    } else {
        None
    };
    let window = match window_descriptor {
        Some(w) => {
            let base = 1u64 << (10 + u64::from(w >> 3));
            base + base / 8 * u64::from(w & 7)
        }
        // A single-segment frame's window is its content (always present then).
        None => content_size.unwrap_or(0),
    };
    Ok(ZstdHeader { window, content_size, dictionary })
}

fn decompress_zstd(bytes: &[u8], expected_len: usize) -> Result<Vec<u8>, EngineError> {
    const C: LayerCompression = LayerCompression::Zstd;
    let header = read_zstd_header(bytes)?;
    if header.dictionary {
        return Err(bad(C, "needs a dictionary, which a Tiled map cannot supply"));
    }
    if let Some(size) = header.content_size {
        if size != expected_len as u64 {
            return Err(bad(C, format_args!("says it holds {size} bytes; the layer has {expected_len} ({} cells)", expected_len / 4)));
        }
    }
    let max_window = expected_len.max(MAX_ZSTD_WINDOW_ALLOWANCE) as u64;
    if header.window > max_window {
        return Err(bad(
            C,
            format_args!("asks for a {} byte window, more than the {max_window} bytes the engine allows for this layer", header.window),
        ));
    }

    let mut source: &[u8] = bytes;
    let mut frame = ruzstd::decoding::FrameDecoder::new();
    frame.set_max_window_size(max_window);
    // Reads the frame header again (the decoder's own check of it, the window limit included).
    let out = {
        let mut stream = ruzstd::decoding::StreamingDecoder::new_with_decoder(&mut source, &mut frame)
            .map_err(|e| bad(C, format_args!("has a frame header that cannot be read ({e})")))?;
        read_capped(&mut stream, C, expected_len)?
    };
    if !frame.is_finished() {
        return Err(bad(C, "is cut short: its last block is missing"));
    }
    if let Some(stored) = frame.get_checksum_from_data() {
        let computed = frame.get_calculated_checksum();
        if computed != Some(stored) {
            return Err(bad(C, "fails its content checksum (the frame is damaged)"));
        }
    }
    no_trailing_bytes(C, source)?;
    Ok(out)
}

#[cfg(test)]
mod tests;

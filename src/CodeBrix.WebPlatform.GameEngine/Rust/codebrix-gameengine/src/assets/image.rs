//! The image seam: [`ImageDecoder`] (bytes in, pixels out; the browser module passes the canvas
//! crate's PNG / JPEG decoder) and [`DecodedPixels`] in the pixel contract the renderer takes.
//!
//! THE PIXEL CONTRACT (the canvas crate's, the same as [`crate::draw::TextureUpload`]): tightly
//! packed 8-bit RGBA, straight (not premultiplied) alpha, rows from top to bottom, sRGB-encoded
//! colour.

use crate::draw::{TextureRegistry, MAX_TEXTURE_DIMENSION};
use crate::error::EngineError;
use crate::ids::TextureId;
use crate::math::Color;

/// Decoded pixels in the pixel contract (see the module documentation).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecodedPixels {
    /// The width in pixels.
    pub width: u32,
    /// The height in pixels.
    pub height: u32,
    /// The pixels, `width * height * 4` bytes.
    pub rgba: Vec<u8>,
}

impl DecodedPixels {
    /// Pixels, checked: each side 1 to [`MAX_TEXTURE_DIMENSION`](crate::draw::MAX_TEXTURE_DIMENSION), and exactly
    /// `width * height * 4` bytes.
    pub fn new(width: u32, height: u32, rgba: Vec<u8>) -> Result<DecodedPixels, EngineError> {
        if width == 0 || height == 0 || width > MAX_TEXTURE_DIMENSION || height > MAX_TEXTURE_DIMENSION {
            return Err(EngineError::invalid(format!("an image of {width} x {height}; each side must be 1 to {MAX_TEXTURE_DIMENSION}")));
        }
        let expected = width as usize * height as usize * 4;
        if rgba.len() != expected {
            return Err(EngineError::invalid(format!("an image of {width} x {height} needs {expected} bytes of RGBA, not {}", rgba.len())));
        }
        Ok(DecodedPixels { width, height, rgba })
    }

    /// One pixel's colour (`None` outside the image).
    pub fn pixel(&self, x: u32, y: u32) -> Option<Color> {
        if x >= self.width || y >= self.height {
            return None;
        }
        // (the fields are public: a value built by hand may hold fewer bytes than its size says)
        let i = (y as usize).checked_mul(self.width as usize)?.checked_add(x as usize)?.checked_mul(4)?;
        let p = self.rgba.get(i..i.checked_add(4)?)?;
        Some(Color { r: p[0], g: p[1], b: p[2], a: p[3] })
    }

    /// Makes every pixel of the mask colour (red, green and blue equal; alpha ignored) fully
    /// transparent, as the .NET tilesheet mask does; how many pixels were changed. Their colour
    /// is set to black as well, so that filtering at the edges of the cut-out does not bleed the
    /// mask colour in.
    pub fn apply_mask(&mut self, mask: Color) -> usize {
        let mut n = 0;
        for p in self.rgba.as_chunks_mut::<4>().0 {
            if p[0] == mask.r && p[1] == mask.g && p[2] == mask.b && p[3] != 0 {
                *p = [0, 0, 0, 0];
                n += 1;
            }
        }
        n
    }
}

/// What turns image bytes into pixels. The browser module passes the canvas crate's decoder; a
/// closure `FnMut(&[u8]) -> Result<DecodedPixels, EngineError>` is a decoder too.
pub trait ImageDecoder {
    /// Decodes one image file's bytes.
    fn decode(&mut self, bytes: &[u8]) -> Result<DecodedPixels, EngineError>;
}

impl<F> ImageDecoder for F
where
    F: FnMut(&[u8]) -> Result<DecodedPixels, EngineError>,
{
    fn decode(&mut self, bytes: &[u8]) -> Result<DecodedPixels, EngineError> {
        self(bytes)
    }
}

/// Decodes image bytes, applies an optional mask colour, and registers the pixels as a texture
/// under a name (replacing a texture of that name). The texture's id, or the decoder's or the
/// registry's error.
pub fn decode_texture(
    decoder: &mut dyn ImageDecoder,
    textures: &mut TextureRegistry,
    name: &str,
    bytes: &[u8],
    mask: Option<Color>,
) -> Result<TextureId, EngineError> {
    if bytes.is_empty() {
        return Err(EngineError::invalid(format!("the image \"{name}\" has no bytes")));
    }
    let mut pixels = decoder.decode(bytes)?;
    if let Some(mask) = mask {
        pixels.apply_mask(mask);
    }
    textures.register_rgba(name, pixels.width, pixels.height, pixels.rgba)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A test decoder: byte 0 = width, byte 1 = height, then the RGBA.
    fn tiny(bytes: &[u8]) -> Result<DecodedPixels, EngineError> {
        if bytes.len() < 2 {
            return Err(EngineError::format("tiny image", "too short"));
        }
        DecodedPixels::new(bytes[0] as u32, bytes[1] as u32, bytes[2..].to_vec())
    }

    #[test]
    fn pixels_are_checked() {
        assert!(DecodedPixels::new(1, 1, vec![0; 4]).is_ok());
        assert!(DecodedPixels::new(0, 1, vec![]).is_err());
        assert!(DecodedPixels::new(2, 1, vec![0; 4]).is_err());
        assert!(DecodedPixels::new(MAX_TEXTURE_DIMENSION + 1, 1, vec![]).is_err());
    }

    #[test]
    fn a_mask_colour_becomes_transparent() {
        let mut p = DecodedPixels::new(3, 1, vec![255, 0, 255, 255, 1, 2, 3, 255, 255, 0, 255, 0]).unwrap();
        assert_eq!(p.apply_mask(Color { r: 255, g: 0, b: 255, a: 255 }), 1, "an already transparent pixel is not counted");
        assert_eq!(p.pixel(0, 0), Some(Color { r: 0, g: 0, b: 0, a: 0 }));
        assert_eq!(p.pixel(1, 0), Some(Color { r: 1, g: 2, b: 3, a: 255 }));
        assert_eq!(p.pixel(3, 0), None);
        assert_eq!(p.pixel(0, 1), None);
    }

    #[test]
    fn decode_texture_registers_the_pixels() {
        let mut textures = TextureRegistry::new();
        let mut decoder = tiny;
        let bytes = [1u8, 1, 9, 9, 9, 255];
        let id = decode_texture(&mut decoder, &mut textures, "dot", &bytes, Some(Color { r: 9, g: 9, b: 9, a: 255 })).unwrap();
        assert_eq!(textures.get("dot"), Some(id));
        let up = textures.take_uploads();
        assert_eq!(up[0].rgba, vec![0, 0, 0, 0]);
        assert!(decode_texture(&mut decoder, &mut textures, "bad", &[1], None).is_err());
        assert!(decode_texture(&mut decoder, &mut textures, "empty", &[], None).is_err());
        let mut counted = 0;
        let mut closure = |b: &[u8]| {
            counted += 1;
            tiny(b)
        };
        decode_texture(&mut closure, &mut textures, "dot2", &bytes, None).unwrap();
        assert_eq!(counted, 1);
    }
}

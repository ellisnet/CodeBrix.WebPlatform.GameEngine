//! [`Color`]: 8-bit sRGB colour with straight alpha (the .NET SKColor form).

/// A colour: 8-bit sRGB-encoded red, green and blue with STRAIGHT (not premultiplied) alpha, as
/// the .NET engine's SKColor. The renderer converts it to the canvas convention (linear,
/// premultiplied) with [`Color::to_linear_premultiplied`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Color {
    /// Red, 0..255 (sRGB-encoded).
    pub r: u8,
    /// Green, 0..255 (sRGB-encoded).
    pub g: u8,
    /// Blue, 0..255 (sRGB-encoded).
    pub b: u8,
    /// Alpha, 0 (transparent) .. 255 (opaque).
    pub a: u8,
}

impl Color {
    /// Fully transparent black.
    pub const TRANSPARENT: Color = Color::from_rgba(0, 0, 0, 0);
    /// Opaque white.
    pub const WHITE: Color = Color::rgb(255, 255, 255);
    /// Opaque black.
    pub const BLACK: Color = Color::rgb(0, 0, 0);
    /// Opaque red.
    pub const RED: Color = Color::rgb(255, 0, 0);
    /// Opaque green (#00FF00).
    pub const GREEN: Color = Color::rgb(0, 255, 0);
    /// Opaque blue.
    pub const BLUE: Color = Color::rgb(0, 0, 255);
    /// Opaque yellow.
    pub const YELLOW: Color = Color::rgb(255, 255, 0);
    /// Opaque cyan.
    pub const CYAN: Color = Color::rgb(0, 255, 255);
    /// Opaque magenta.
    pub const MAGENTA: Color = Color::rgb(255, 0, 255);
    /// Opaque grey (#808080).
    pub const GRAY: Color = Color::rgb(128, 128, 128);
    /// Opaque cornflower blue (#6495ED).
    pub const CORNFLOWER_BLUE: Color = Color::rgb(100, 149, 237);

    /// A colour from its four components.
    pub const fn from_rgba(r: u8, g: u8, b: u8, a: u8) -> Color {
        Color { r, g, b, a }
    }

    /// An opaque colour.
    pub const fn rgb(r: u8, g: u8, b: u8) -> Color {
        Color::from_rgba(r, g, b, 255)
    }

    /// A colour from the 0xAARRGGBB form the .NET engine accepts (`0xC0101830`).
    pub const fn from_argb(argb: u32) -> Color {
        Color::from_rgba((argb >> 16) as u8, (argb >> 8) as u8, argb as u8, (argb >> 24) as u8)
    }

    /// The 0xAARRGGBB form.
    pub const fn to_argb(self) -> u32 {
        ((self.a as u32) << 24) | ((self.r as u32) << 16) | ((self.g as u32) << 8) | self.b as u32
    }

    /// The same colour with another alpha.
    pub const fn with_alpha(self, a: u8) -> Color {
        Color::from_rgba(self.r, self.g, self.b, a)
    }

    /// The same colour with its alpha multiplied by `factor` (0..1; clamped, NaN as 0).
    pub fn with_alpha_f32(self, factor: f32) -> Color {
        let factor = super::clamp01(factor);
        self.with_alpha((self.a as f32 * factor).round() as u8)
    }

    /// Linear interpolation of the encoded components (`t` clamped to 0..1).
    pub fn lerp(self, other: Color, t: f32) -> Color {
        let t = super::clamp01(t);
        let mix = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
        Color::from_rgba(mix(self.r, other.r), mix(self.g, other.g), mix(self.b, other.b), mix(self.a, other.a))
    }

    /// The colour as LINEAR, PREMULTIPLIED floats `[r, g, b, a]` - the canvas convention a
    /// renderer writes (the sRGB view encodes on write).
    pub fn to_linear_premultiplied(self) -> [f32; 4] {
        let a = self.a as f32 / 255.0;
        [srgb_to_linear(self.r) * a, srgb_to_linear(self.g) * a, srgb_to_linear(self.b) * a, a]
    }

    /// The colour as LINEAR floats `[r, g, b, a]` with STRAIGHT alpha - what the graphics crate's
    /// `Color4` (a linear colour) and its sprite batch's `AlphaBlend` take (the renderer
    /// contract, `crate::draw`).
    pub fn to_linear_straight(self) -> [f32; 4] {
        [srgb_to_linear(self.r), srgb_to_linear(self.g), srgb_to_linear(self.b), self.a as f32 / 255.0]
    }

    /// The colour as STRAIGHT floats `[r, g, b, a]` of the ENCODED values (0..1, still sRGB) -
    /// not what a linear sprite batch takes (use [`to_linear_straight`](Self::to_linear_straight)).
    pub fn to_f32_straight(self) -> [f32; 4] {
        [self.r as f32 / 255.0, self.g as f32 / 255.0, self.b as f32 / 255.0, self.a as f32 / 255.0]
    }
}

/// One sRGB-encoded component to linear light (the standard sRGB curve).
pub(crate) fn srgb_to_linear(component: u8) -> f32 {
    let c = component as f32 / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn argb_round_trips() {
        let c = Color::from_argb(0xC0101830);
        assert_eq!(c, Color::from_rgba(0x10, 0x18, 0x30, 0xC0));
        assert_eq!(c.to_argb(), 0xC0101830);
    }

    #[test]
    fn premultiplied_linear_conversion() {
        assert_eq!(Color::WHITE.to_linear_premultiplied(), [1.0, 1.0, 1.0, 1.0]);
        assert_eq!(Color::TRANSPARENT.to_linear_premultiplied(), [0.0, 0.0, 0.0, 0.0]);
        let half = Color::WHITE.with_alpha(51).to_linear_premultiplied();
        assert!((half[0] - 0.2).abs() < 1e-6 && (half[3] - 0.2).abs() < 1e-6);
        let mid = Color::GRAY.to_linear_premultiplied();
        assert!((mid[0] - 0.2158605).abs() < 1e-4);
    }

    #[test]
    fn alpha_helpers_and_lerp() {
        assert_eq!(Color::WHITE.with_alpha_f32(0.5).a, 128);
        assert_eq!(Color::WHITE.with_alpha_f32(f32::NAN).a, 0);
        assert_eq!(Color::WHITE.with_alpha_f32(3.0).a, 255);
        assert_eq!(Color::BLACK.lerp(Color::WHITE, 0.5), Color::rgb(128, 128, 128));
        assert_eq!(Color::BLACK.lerp(Color::WHITE, 5.0), Color::WHITE);
        assert_eq!(Color::WHITE.to_f32_straight(), [1.0, 1.0, 1.0, 1.0]);
        let g = Color::GRAY.with_alpha(51).to_linear_straight();
        assert!((g[0] - 0.2158605).abs() < 1e-4 && (g[3] - 0.2).abs() < 1e-6);
    }
}

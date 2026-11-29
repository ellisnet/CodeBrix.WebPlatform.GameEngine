//! Fade arithmetic: [`MusicFade`] (one gain moving from a value to a value over a time span) and
//! [`MusicFadeCurve`] (the cross-fade law).
//!
//! A CROSS-FADE USES ONE PROGRESS FOR BOTH SIDES (as .NET): the incoming and outgoing gains are
//! computed from the same start and length, so they are complementary at every moment and
//! cannot drift apart into a hole or a bump.

/// The cross-fade law (.NET `MusicFadeCurve`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MusicFadeCurve {
    /// Equal power (default): sine in, cosine out - no dip in the middle for unrelated material.
    #[default]
    EqualPower,
    /// Linear: the right law for CORRELATED material (a stem swap, a loop splice).
    Linear,
}

/// How a fade's progress maps onto its value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FadeShape {
    /// A straight line.
    #[default]
    Linear,
    /// The rising half of equal power: sin(p * pi / 2).
    EqualPowerIn,
    /// The falling half of equal power: from 1 - cos(p * pi / 2), so a fade from a gain to 0 is
    /// that gain x cos(p * pi / 2).
    EqualPowerOut,
}

impl FadeShape {
    /// The shape at progress `p` (0..1, clamped).
    pub fn at(self, p: f64) -> f64 {
        let p = if p.is_nan() { 1.0 } else { p.clamp(0.0, 1.0) };
        if p >= 1.0 {
            return 1.0;
        }
        if p <= 0.0 {
            return 0.0;
        }
        match self {
            FadeShape::Linear => p,
            FadeShape::EqualPowerIn => (p * std::f64::consts::FRAC_PI_2).sin(),
            FadeShape::EqualPowerOut => 1.0 - (p * std::f64::consts::FRAC_PI_2).cos(),
        }
    }

    /// The incoming and outgoing shapes of a cross-fade with a curve.
    pub fn crossfade(curve: MusicFadeCurve) -> (FadeShape, FadeShape) {
        match curve {
            MusicFadeCurve::EqualPower => (FadeShape::EqualPowerIn, FadeShape::EqualPowerOut),
            MusicFadeCurve::Linear => (FadeShape::Linear, FadeShape::Linear),
        }
    }
}

/// One gain moving from `from` to `to` over `duration` seconds from `start` (seconds of the
/// music director's clock). Before the start it is `from`; after the end, and for a length of 0,
/// it is `to`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MusicFade {
    /// The value at the start.
    pub from: f32,
    /// The value at the end.
    pub to: f32,
    /// The start, in director seconds.
    pub start: f64,
    /// The length in seconds.
    pub duration: f64,
    /// The shape.
    pub shape: FadeShape,
}

impl MusicFade {
    /// A value that does not move.
    pub fn constant(value: f32) -> MusicFade {
        MusicFade { from: value, to: value, start: 0.0, duration: 0.0, shape: FadeShape::Linear }
    }

    /// A fade from a value to a value.
    pub fn new(from: f32, to: f32, start: f64, duration: f64, shape: FadeShape) -> MusicFade {
        let duration = if duration.is_finite() && duration > 0.0 { duration } else { 0.0 };
        MusicFade { from, to, start, duration, shape }
    }

    /// The progress 0..1 at time `t`.
    pub fn progress(&self, t: f64) -> f64 {
        if self.duration <= 0.0 || t >= self.start + self.duration {
            1.0
        } else if t <= self.start {
            0.0
        } else {
            (t - self.start) / self.duration
        }
    }

    /// The value at time `t`.
    pub fn value_at(&self, t: f64) -> f32 {
        let p = self.progress(t);
        if p >= 1.0 {
            return self.to;
        }
        self.from + (self.to - self.from) * self.shape.at(p) as f32
    }

    /// Whether the fade has reached its end at time `t`.
    pub fn is_done(&self, t: f64) -> bool {
        self.progress(t) >= 1.0
    }

    /// The time the fade ends.
    pub fn end(&self) -> f64 {
        self.start + self.duration
    }

    /// A new fade from wherever this one is at `t` to `to`.
    pub fn retarget(&self, t: f64, to: f32, duration: f64, shape: FadeShape) -> MusicFade {
        MusicFade::new(self.value_at(t), to, t, duration, shape)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_linear_fade() {
        let f = MusicFade::new(0.0, 1.0, 10.0, 2.0, FadeShape::Linear);
        assert_eq!(f.value_at(9.0), 0.0);
        assert_eq!(f.value_at(11.0), 0.5);
        assert_eq!(f.value_at(12.0), 1.0);
        assert!(!f.is_done(11.9));
        assert!(f.is_done(12.0));
        assert_eq!(f.end(), 12.0);
    }

    #[test]
    fn zero_and_bad_lengths_jump_to_the_end() {
        for d in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            let f = MusicFade::new(0.2, 0.8, 1.0, d, FadeShape::Linear);
            assert_eq!(f.value_at(0.0), 0.8);
        }
        assert_eq!(MusicFade::constant(0.3).value_at(-5.0), 0.3);
    }

    #[test]
    fn equal_power_sides_keep_their_power() {
        let (i, o) = FadeShape::crossfade(MusicFadeCurve::EqualPower);
        let fin = MusicFade::new(0.0, 1.0, 0.0, 1.0, i);
        let fout = MusicFade::new(1.0, 0.0, 0.0, 1.0, o);
        for k in 0..=10 {
            let t = k as f64 / 10.0;
            let (a, b) = (fin.value_at(t), fout.value_at(t));
            assert!((a * a + b * b - 1.0).abs() < 1e-5, "power at {t}");
        }
        assert!((fin.value_at(0.5) - 0.70710677).abs() < 1e-5);
    }

    #[test]
    fn linear_sides_sum_to_one() {
        let (i, o) = FadeShape::crossfade(MusicFadeCurve::Linear);
        let fin = MusicFade::new(0.0, 1.0, 0.0, 1.0, i);
        let fout = MusicFade::new(1.0, 0.0, 0.0, 1.0, o);
        for k in 0..=10 {
            let t = k as f64 / 10.0;
            assert!((fin.value_at(t) + fout.value_at(t) - 1.0).abs() < 1e-6);
        }
    }

    #[test]
    fn a_retarget_goes_on_from_where_the_fade_is() {
        let f = MusicFade::new(1.0, 0.0, 0.0, 2.0, FadeShape::Linear);
        let g = f.retarget(1.0, 1.0, 1.0, FadeShape::Linear);
        assert_eq!(g.value_at(1.0), 0.5);
        assert_eq!(g.value_at(1.5), 0.75);
        assert_eq!(FadeShape::Linear.at(f64::NAN), 1.0);
        assert_eq!(FadeShape::EqualPowerOut.at(2.0), 1.0);
    }
}

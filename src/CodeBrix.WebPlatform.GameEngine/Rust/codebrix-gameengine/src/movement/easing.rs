//! Easing: [`EasingKind`] (the .NET names) and [`ease`]. Shared by movement and the display
//! effects.

/// An easing curve from 0 to 1 (the .NET `EasingKind` names).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum EasingKind {
    /// Constant speed.
    #[default]
    Linear,
    /// Quadratic, starting slow.
    EaseInQuad,
    /// Quadratic, ending slow.
    EaseOutQuad,
    /// Quadratic, slow at both ends.
    EaseInOutQuad,
    /// Cubic, starting slow.
    EaseInCubic,
    /// Cubic, ending slow.
    EaseOutCubic,
    /// Cubic, slow at both ends.
    EaseInOutCubic,
    /// Quartic, starting slow.
    EaseInQuart,
    /// Quartic, ending slow.
    EaseOutQuart,
    /// Quartic, slow at both ends.
    EaseInOutQuart,
    /// Quintic, starting slow.
    EaseInQuint,
    /// Quintic, ending slow.
    EaseOutQuint,
    /// Quintic, slow at both ends.
    EaseInOutQuint,
    /// 3t² - 2t³.
    SmoothStep,
    /// 6t⁵ - 15t⁴ + 10t³.
    SmootherStep,
}

impl EasingKind {
    /// Every kind, in declaration order.
    pub const ALL: [EasingKind; 15] = [
        EasingKind::Linear,
        EasingKind::EaseInQuad,
        EasingKind::EaseOutQuad,
        EasingKind::EaseInOutQuad,
        EasingKind::EaseInCubic,
        EasingKind::EaseOutCubic,
        EasingKind::EaseInOutCubic,
        EasingKind::EaseInQuart,
        EasingKind::EaseOutQuart,
        EasingKind::EaseInOutQuart,
        EasingKind::EaseInQuint,
        EasingKind::EaseOutQuint,
        EasingKind::EaseInOutQuint,
        EasingKind::SmoothStep,
        EasingKind::SmootherStep,
    ];

    /// The kind's name, as .NET spells it.
    pub fn name(self) -> &'static str {
        match self {
            EasingKind::Linear => "Linear",
            EasingKind::EaseInQuad => "EaseInQuad",
            EasingKind::EaseOutQuad => "EaseOutQuad",
            EasingKind::EaseInOutQuad => "EaseInOutQuad",
            EasingKind::EaseInCubic => "EaseInCubic",
            EasingKind::EaseOutCubic => "EaseOutCubic",
            EasingKind::EaseInOutCubic => "EaseInOutCubic",
            EasingKind::EaseInQuart => "EaseInQuart",
            EasingKind::EaseOutQuart => "EaseOutQuart",
            EasingKind::EaseInOutQuart => "EaseInOutQuart",
            EasingKind::EaseInQuint => "EaseInQuint",
            EasingKind::EaseOutQuint => "EaseOutQuint",
            EasingKind::EaseInOutQuint => "EaseInOutQuint",
            EasingKind::SmoothStep => "SmoothStep",
            EasingKind::SmootherStep => "SmootherStep",
        }
    }

    /// The kind of a name (exact spelling).
    pub fn from_name(name: &str) -> Option<EasingKind> {
        EasingKind::ALL.iter().copied().find(|k| k.name() == name)
    }

    /// The curve's value at `t` (see [`ease`]).
    pub fn ease(self, t: f64) -> f64 {
        ease(self, t)
    }
}

fn ease_in(t: f64, power: i32) -> f64 {
    t.powi(power)
}

fn ease_out(t: f64, power: i32) -> f64 {
    1.0 - (1.0 - t).powi(power)
}

fn ease_in_out(t: f64, power: i32) -> f64 {
    if t < 0.5 {
        0.5 * (2.0 * t).powi(power)
    } else {
        1.0 - 0.5 * (2.0 - 2.0 * t).powi(power)
    }
}

/// The curve's value at `t`, with `t` clamped to 0..1 (NaN as 0): 0 at 0, 1 at 1.
pub fn ease(kind: EasingKind, t: f64) -> f64 {
    let t = if t.is_nan() { 0.0 } else { t.clamp(0.0, 1.0) };
    match kind {
        EasingKind::Linear => t,
        EasingKind::EaseInQuad => ease_in(t, 2),
        EasingKind::EaseOutQuad => ease_out(t, 2),
        EasingKind::EaseInOutQuad => ease_in_out(t, 2),
        EasingKind::EaseInCubic => ease_in(t, 3),
        EasingKind::EaseOutCubic => ease_out(t, 3),
        EasingKind::EaseInOutCubic => ease_in_out(t, 3),
        EasingKind::EaseInQuart => ease_in(t, 4),
        EasingKind::EaseOutQuart => ease_out(t, 4),
        EasingKind::EaseInOutQuart => ease_in_out(t, 4),
        EasingKind::EaseInQuint => ease_in(t, 5),
        EasingKind::EaseOutQuint => ease_out(t, 5),
        EasingKind::EaseInOutQuint => ease_in_out(t, 5),
        EasingKind::SmoothStep => t * t * (3.0 - 2.0 * t),
        EasingKind::SmootherStep => t * t * t * (t * (6.0 * t - 15.0) + 10.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_curve_runs_from_zero_to_one_and_never_backwards() {
        for kind in EasingKind::ALL {
            assert!(ease(kind, 0.0).abs() < 1e-12, "{kind:?}");
            assert!((ease(kind, 1.0) - 1.0).abs() < 1e-12, "{kind:?}");
            let mut last = 0.0;
            for i in 0..=100 {
                let v = ease(kind, i as f64 / 100.0);
                assert!(v + 1e-12 >= last, "{kind:?} went back at {i}");
                last = v;
            }
            assert_eq!(EasingKind::from_name(kind.name()), Some(kind));
        }
    }

    #[test]
    fn known_values_and_clamping() {
        assert_eq!(ease(EasingKind::EaseInQuad, 0.5), 0.25);
        assert_eq!(ease(EasingKind::EaseOutQuad, 0.5), 0.75);
        assert_eq!(ease(EasingKind::EaseInOutCubic, 0.5), 0.5);
        assert_eq!(ease(EasingKind::SmoothStep, 0.5), 0.5);
        assert_eq!(ease(EasingKind::SmootherStep, 0.5), 0.5);
        assert_eq!(ease(EasingKind::Linear, -1.0), 0.0);
        assert_eq!(ease(EasingKind::Linear, 2.0), 1.0);
        assert_eq!(ease(EasingKind::Linear, f64::NAN), 0.0);
        assert_eq!(EasingKind::EaseInCubic.ease(0.5), 0.125);
        assert_eq!(EasingKind::from_name("Bounce"), None);
        assert_eq!(EasingKind::default(), EasingKind::Linear);
    }
}

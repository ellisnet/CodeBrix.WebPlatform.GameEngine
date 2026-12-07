//! The nine depth tiers of the Site deck: the deeper the layer, the higher its Dig Number and the
//! more points its discovery is worth: Dig Numbers 3 to 11, points 1 to 6. A single die reaches
//! tiers 1 to 3 on its own; both dice together reach tier 7 (a sum of 9 or more) a little more than
//! one roll in four, and Workers, Tablets and Specialists bring tiers 8 and 9 within reach.

/// The shallowest tier (Seleucid, Parthian, the surface).
pub const SHALLOWEST: i32 = 1;

/// The deepest tier (the deep sounding below Level V, down to the seabed).
pub const DEEPEST: i32 = 9;

const DIG_NUMBERS: [i32; 10] = [0, 3, 4, 5, 6, 7, 8, 9, 10, 11];
const POINT_VALUES: [i32; 10] = [0, 1, 1, 2, 2, 3, 3, 4, 5, 6];
const NAMES: [&str; 10] = [
    "",
    "Seleucid and Parthian surface",
    "Neo-Babylonian and Achaemenid",
    "Kassite and Old Babylonian",
    "Third Dynasty of Ur",
    "Early Dynastic and Akkadian",
    "Jemdet Nasr, Level III",
    "Uruk IV",
    "Uruk V",
    "The deep sounding",
];

const SHORT_NAMES: [&str; 10] = [
    "",
    "SELEUCID / PARTHIAN",
    "NEO-BABYLONIAN",
    "KASSITE / OLD BAB.",
    "UR III",
    "EARLY DYNASTIC",
    "JEMDET NASR",
    "URUK IV",
    "URUK V",
    "DEEP SOUNDING",
];

/// The Dig Number a die, a sum or a modified total must reach to excavate a site of this tier.
///
/// # Panics
///
/// When `tier` is outside [`SHALLOWEST`] to [`DEEPEST`].
pub fn dig_number(tier: i32) -> i32 {
    DIG_NUMBERS[check(tier)]
}

/// The points a discovery of this tier is worth.
///
/// # Panics
///
/// When `tier` is outside [`SHALLOWEST`] to [`DEEPEST`].
pub fn points(tier: i32) -> i32 {
    POINT_VALUES[check(tier)]
}

/// The name of the layers a tier stands for.
///
/// # Panics
///
/// When `tier` is outside [`SHALLOWEST`] to [`DEEPEST`].
pub fn name(tier: i32) -> &'static str {
    NAMES[check(tier)]
}

/// A short capitalized name of the layers a tier stands for, for labels too narrow for [`name`],
/// such as "KASSITE / OLD BAB." (the full name stays in the inspector and the journal).
///
/// # Panics
///
/// When `tier` is outside [`SHALLOWEST`] to [`DEEPEST`].
pub fn short_name(tier: i32) -> &'static str {
    SHORT_NAMES[check(tier)]
}

/// True when `tier` is one of the nine tiers.
pub fn is_tier(tier: i32) -> bool {
    (SHALLOWEST..=DEEPEST).contains(&tier)
}

fn check(tier: i32) -> usize {
    assert!(is_tier(tier), "Tiers run from 1 to 9 (got {tier}).");
    tier as usize
}

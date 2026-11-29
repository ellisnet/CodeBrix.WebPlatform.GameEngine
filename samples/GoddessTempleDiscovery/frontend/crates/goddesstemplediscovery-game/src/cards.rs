//! The palette and the short labels the faces, the HUD and the inspector share (the desktop game's `CardPalette` and
//! `CardText`). The text helpers the Field Journal needs as well (first sentence, short title, effect line,
//! dateline) live in the rules crate's `editions` module and are used from there.

use goddesstemplediscovery_rules::cards::{depth_tiers, DiscoveryCard, Period, SpecialistRole, TabletKind};
use goddesstemplediscovery_rules::content;
use goddesstemplediscovery_rules::editions;
use goddesstemplediscovery_rules::engine::{DiceChoice, GameEngine};
use goddesstemplediscovery_rules::cards::SeasonCard;

/// The art bible's palette, and the frame-band colour of every kind of card.
pub mod palette {
    use goddesstemplediscovery_rules::cards::{DiscoveryCard, TabletKind};

    /// INK: every outline and the text on light plates.
    pub const INK: &str = "#1E1A17";
    /// CLAY: mudbrick, the band of a discovery.
    pub const CLAY: &str = "#C8955A";
    /// CLAY_SHADE.
    pub const CLAY_SHADE: &str = "#9C6B3C";
    /// LIMESTONE: the plates and the newspaper paper.
    pub const LIMESTONE: &str = "#EDE6D6";
    /// MOSAIC_RED: the band of a season.
    pub const MOSAIC_RED: &str = "#B8322A";
    /// LAPIS: the band of a specialist.
    pub const LAPIS: &str = "#2A4B8D";
    /// LAPIS_LIGHT.
    pub const LAPIS_LIGHT: &str = "#5B7BC4";
    /// GOLD: the band of a favor and of a starred discovery.
    pub const GOLD: &str = "#D9A441";
    /// GOLD_DEEP.
    pub const GOLD_DEEP: &str = "#A8761F";
    /// REED.
    pub const REED: &str = "#7A8A3A";
    /// SKY: the ground of the art window.
    pub const SKY: &str = "#EFE3C8";
    /// NIGHT: the Deco grounds.
    pub const NIGHT: &str = "#16213A";

    /// The band colour of a discovery: GOLD for Her stars, CLAY otherwise.
    pub fn band_of_discovery(card: &DiscoveryCard) -> &'static str {
        if card.is_starred {
            GOLD
        } else {
            CLAY
        }
    }

    /// The band colour of a tablet kind.
    pub fn band_of_tablet(kind: TabletKind) -> &'static str {
        match kind {
            TabletKind::Goddess => LAPIS_LIGHT,
            TabletKind::Pantheon => GOLD_DEEP,
            TabletKind::Culture => REED,
            TabletKind::Timeline => CLAY_SHADE,
        }
    }

    /// The red, green and blue of a "#RRGGBB" colour.
    pub fn rgb(colour: &str) -> Option<(u8, u8, u8)> {
        let hex = colour.strip_prefix('#')?;
        if hex.len() != 6 || !hex.is_ascii() {
            return None;
        }
        let part = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).ok();
        Some((part(0)?, part(2)?, part(4)?))
    }

    /// The text colour that reads on a band: INK on light bands, LIMESTONE on dark ones.
    pub fn on_band(band: &str) -> &'static str {
        match rgb(band) {
            Some((r, g, b)) => {
                let luma = 0.299 * r as f64 + 0.587 * g as f64 + 0.114 * b as f64;
                if luma > 150.0 {
                    INK
                } else {
                    LIMESTONE
                }
            }
            None => INK,
        }
    }
}

/// A number as invariant text.
pub fn n(value: i32) -> String {
    value.to_string()
}

/// The display name of a period (from the catalog's timeline, else the enum name spaced out).
pub fn period_name(period: Period) -> String {
    if let Some(info) = content::periods().iter().find(|p| p.period == period && !p.name.trim().is_empty()) {
        return info.name.clone();
    }
    let name = period.name();
    let mut spaced = String::new();
    let chars: Vec<char> = name.chars().collect();
    for (i, c) in chars.iter().enumerate() {
        if i > 0 && c.is_uppercase() && !chars[i - 1].is_uppercase() {
            spaced.push(' ');
        }
        spaced.push(*c);
    }
    spaced
}

/// A short display name of a period for narrow labels (the Site Row slots).
pub fn period_short_name(period: Period) -> String {
    match period {
        Period::Ubaid => "Ubaid",
        Period::UbaidTransition => "Ubaid transition",
        Period::EarlyUruk => "Early Uruk",
        Period::MiddleUruk => "Middle Uruk",
        Period::LateUruk => "Late Uruk",
        Period::JemdetNasr => "Jemdet Nasr",
        Period::EarlyDynastic => "Early Dynastic",
        Period::Akkadian => "Akkadian",
        Period::UrIII => "Ur III",
        Period::OldBabylonian => "Old Babylonian",
        Period::Kassite => "Kassite",
        Period::IsinIIAndAssyria => "Isin II and Assyria",
        Period::NeoBabylonian => "Neo-Babylonian",
        Period::Achaemenid => "Achaemenid",
        Period::Seleucid => "Seleucid",
        Period::Parthian => "Parthian",
        Period::Sassanian => "Sassanian",
        Period::ArabConquest => "Arab conquest",
        Period::EuphratesShifts => "The river moves west",
    }
    .to_string()
}

/// The kind of a tablet as the band prints it, such as "Goddess".
pub fn tablet_kind_name(kind: TabletKind) -> &'static str {
    match kind {
        TabletKind::Goddess => "Goddess",
        TabletKind::Pantheon => "Pantheon",
        TabletKind::Culture => "Culture",
        TabletKind::Timeline => "Timeline",
    }
}

/// The title of a specialist role, such as "Small-Finds Keeper".
pub fn role_name(role: SpecialistRole) -> &'static str {
    match role {
        SpecialistRole::SmallFindsKeeper => "Small-Finds Keeper",
        other => other.name(),
    }
}

/// The kebab-case form of a role, for keys, such as "small-finds-keeper".
pub fn role_key(role: SpecialistRole) -> String {
    role_name(role).to_lowercase().replace(' ', "-")
}

/// The season banner line of the edition a game prints, such as "1930/31: THE DEEP TRENCH GOES DOWN".
pub fn banner_line(season: &SeasonCard, seed: i32) -> String {
    format!("{}: {}", season.year, editions::for_season(seed, season).headline)
}

/// The label drawn under one Site Row slot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlotLabel {
    /// The layer name of the tier.
    pub layer: String,
    /// The period name.
    pub period: String,
    /// The Dig Number to reach.
    pub dig_number: i32,
    /// The points it is worth.
    pub points: i32,
    /// True for one of Her stars.
    pub is_starred: bool,
    /// The tier's short name for the slot, such as "KASSITE / OLD BAB.".
    pub short_layer: String,
    /// The period's short name for the slot, such as "Kassite".
    pub short_period: String,
}

/// The slot label lines under a Site Row card: layer, period, Dig Number, points, Her star.
pub fn slot_label_for(card: &DiscoveryCard, dig_number: i32) -> SlotLabel {
    SlotLabel {
        layer: depth_tiers::name(card.tier).to_string(),
        period: period_name(card.period),
        dig_number,
        points: card.points(),
        is_starred: card.is_starred,
        short_layer: depth_tiers::short_name(card.tier).to_string(),
        short_period: period_short_name(card.period),
    }
}

/// The Dig Number of a Site Row slot for the current team, difficulty and season, as the engine's preview reports it
/// (the presentation never works a rule out itself).
pub fn slot_dig_number(engine: &GameEngine, slot: usize) -> i32 {
    engine.preview_dig(slot, DiceChoice::DieA, 0, None).needed
}

/// The year of a "found" line such as "1930/31, Jordan": the first word of seven characters or more that starts with
/// a digit and holds a "/" (the desktop `CardViews.Year`).
pub fn year_of(season_found: &str) -> String {
    for word in season_found.split(' ').filter(|w| !w.is_empty()) {
        if word.chars().count() >= 7 && word.starts_with(|c: char| c.is_ascii_digit()) && word.contains('/') {
            return word.trim_end_matches([',', '.', ';']).to_string();
        }
    }
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;
    use goddesstemplediscovery_rules::cards::Period;

    #[test]
    fn the_band_text_reads_on_its_band() {
        assert_eq!(palette::on_band(palette::GOLD), palette::INK);
        assert_eq!(palette::on_band(palette::LAPIS), palette::LIMESTONE);
        assert_eq!(palette::on_band("nonsense"), palette::INK);
    }

    #[test]
    fn roles_have_their_titles_and_keys() {
        assert_eq!(role_name(SpecialistRole::SmallFindsKeeper), "Small-Finds Keeper");
        assert_eq!(role_key(SpecialistRole::SmallFindsKeeper), "small-finds-keeper");
        assert_eq!(role_key(SpecialistRole::Architect), "architect");
    }

    #[test]
    fn every_period_has_a_name_and_a_short_name() {
        for period in Period::ALL {
            assert!(!period_name(*period).is_empty());
            assert!(!period_short_name(*period).is_empty());
        }
        assert_eq!(period_short_name(Period::UrIII), "Ur III");
    }

    #[test]
    fn the_year_of_a_found_line_is_its_season() {
        assert_eq!(year_of("1930/31, the Eanna"), "1930/31");
        assert_eq!(year_of("later"), "");
    }
}

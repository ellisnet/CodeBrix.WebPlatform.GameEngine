use super::depth_tiers;
use super::Period;

named_enum! {
    /// What kind of thing a discovery is.
    pub enum DiscoveryKind {
        /// A building or part of one.
        Building,
        /// A deposit: a buried group of objects, a foundation deposit, a sealed room.
        Deposit,
        /// A single object.
        Object,
        /// A stratum: a layer, a floor, a level of the deep sounding.
        Stratum,
        /// An inscription: a stamped brick, a tablet, a sealing.
        Inscription,
    }
}

/// One real discovery of the Uruk excavations: a card of the Site deck. Face-down it is a trench;
/// face-up it is the find. Every text on it is documented; [`sources`](Self::sources) says where.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveryCard {
    /// A stable kebab-case identifier, unique across the deck.
    pub id: String,
    /// The English name, with the German name in parentheses on first use where one exists.
    pub title: String,
    /// What kind of thing it is.
    pub kind: DiscoveryKind,
    /// The period it belongs to.
    pub period: Period,
    /// The Eanna level or horizon, such as "Uruk IVa" or "Neo-Babylonian".
    pub level: String,
    /// A plain date range, such as "about 3500 to 3300 BCE".
    pub approximate_date: String,
    /// The depth tier, 1 (surface) to 9 (the deep sounding); see [`depth_tiers`].
    pub tier: i32,
    /// True when the discovery is one of Holy Inanna's own: Her temples, Her vase, Her mask.
    pub is_starred: bool,
    /// The key of the vector art drawn on the card face.
    pub art_key: String,
    /// A short cuneiform line shown on the face (may be empty).
    pub cuneiform: String,
    /// The transliteration and meaning of [`cuneiform`](Self::cuneiform) (may be empty).
    pub cuneiform_reading: String,
    /// Two to four plain sentences read on the card.
    pub card_text: String,
    /// The fuller account shown in the inspector and the Field Journal.
    pub long_text: String,
    /// Who brought it to light.
    pub excavated_by: String,
    /// The campaign season, such as "winter 1930/31", or "season not recorded".
    pub season_found: String,
    /// Where the find is today, with any caveat.
    pub where_now: String,
    /// The sources the texts rest on.
    pub sources: String,
    /// The newspaper banner headline the discovery is announced with, in capitals, such as
    /// "LIMESTONE TEMPLE RISES FROM THE MUD"; empty unless the card carries its own (the headlines
    /// normally come from [`crate::content::headline_for`], which falls back to one made from the
    /// title).
    pub headline: String,
    /// The sub-head under the banner, one sentence; empty unless the card carries its own.
    pub sub_head: String,
}

impl DiscoveryCard {
    /// The Dig Number of the card's tier.
    ///
    /// # Panics
    ///
    /// When the card's tier is outside 1 to 9.
    pub fn dig_number(&self) -> i32 {
        depth_tiers::dig_number(self.tier)
    }

    /// The points the card scores when published (half, rounded down over the whole hand, when
    /// left unpublished).
    ///
    /// # Panics
    ///
    /// When the card's tier is outside 1 to 9.
    pub fn points(&self) -> i32 {
        depth_tiers::points(self.tier)
    }
}

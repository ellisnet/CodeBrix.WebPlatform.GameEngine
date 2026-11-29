//! The cards of the game and the nine depth tiers (the desktop `GoddessTempleDiscovery.Rules.Cards`).
//!
//! Every card is plain data with public fields. The game's own cards are in [`crate::content`];
//! a test or a variant of the game may make its own.

pub mod depth_tiers;
mod discovery_card;
mod favor_card;
mod glossary_entry;
mod period;
mod period_info;
mod person_card;
mod quotation;
mod season_card;
mod specialist_card;
mod tablet_card;
mod team_profile;

pub use discovery_card::{DiscoveryCard, DiscoveryKind};
pub use favor_card::{FavorCard, FavorEffect};
pub use glossary_entry::GlossaryEntry;
pub use period::Period;
pub use period_info::PeriodInfo;
pub use person_card::PersonCard;
pub use quotation::Quotation;
pub use season_card::{SeasonCard, SeasonEffect};
pub use specialist_card::{SpecialistCard, SpecialistRole};
pub use tablet_card::{TabletCard, TabletKind};
pub use team_profile::TeamProfile;

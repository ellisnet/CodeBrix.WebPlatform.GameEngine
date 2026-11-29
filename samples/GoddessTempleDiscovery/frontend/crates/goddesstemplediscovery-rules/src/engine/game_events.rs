use super::{DigPreview, Report};
use crate::cards::{DiscoveryCard, FavorCard, SeasonCard, SpecialistCard, TabletCard};
use crate::journal::JournalEntry;
use crate::scoring::FinalScore;

/// Something that happened on the table, for the presentation to animate. Every event carries the
/// cards it is about by value, so that the presentation needs nothing else to show it.
#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::large_enum_variant)] // A few events an action, each read once: boxing would only add noise for the reader.
pub enum GameEvent {
    /// A Season card flipped.
    SeasonStarted {
        /// The season.
        season: SeasonCard,
    },
    /// A team's turn began.
    TurnStarted {
        /// The team.
        team_name: String,
    },
    /// The dice were rolled.
    DiceRolled {
        /// The team.
        team_name: String,
        /// The values, two or three.
        values: Vec<i32>,
    },
    /// One die was re-rolled.
    DieRerolled {
        /// The team.
        team_name: String,
        /// The die's index in [`super::GameState::dice`].
        index: usize,
        /// The new value.
        value: i32,
    },
    /// A site was excavated: the card flips and goes to the team's hand.
    SiteExcavated {
        /// The team.
        team_name: String,
        /// The Site Row slot.
        slot: usize,
        /// The discovery.
        card: DiscoveryCard,
        /// The arithmetic of the dig.
        preview: DigPreview,
    },
    /// A Site Row slot was dealt a new face-down card.
    SiteRefilled {
        /// The team whose action caused it, or `None` (the final season's Mask).
        team_name: Option<String>,
        /// The slot.
        slot: usize,
        /// The new card, or `None` when the Site deck is empty.
        card: Option<DiscoveryCard>,
    },
    /// A Specialist joined a team.
    SpecialistRecruited {
        /// The team.
        team_name: String,
        /// The Expedition Row slot.
        slot: usize,
        /// The Specialist.
        card: SpecialistCard,
    },
    /// An Expedition Row slot was refilled.
    ExpeditionRefilled {
        /// The team whose action caused it.
        team_name: String,
        /// The slot.
        slot: usize,
        /// The new Specialist, or `None` when the Expedition deck is empty.
        card: Option<SpecialistCard>,
    },
    /// A team drew a Tablet.
    TabletDrawn {
        /// The team.
        team_name: String,
        /// The Tablet.
        card: TabletCard,
    },
    /// A team spent a Tablet for +2 on a dig.
    TabletSpent {
        /// The team.
        team_name: String,
        /// The Tablet.
        card: TabletCard,
    },
    /// A Site Row card went to the bottom of the deck and a new one was dealt.
    Surveyed {
        /// The team.
        team_name: String,
        /// The slot.
        slot: usize,
        /// The card sent back.
        removed: DiscoveryCard,
        /// The card dealt.
        added: DiscoveryCard,
    },
    /// A report was published.
    ReportPublished {
        /// The team.
        team_name: String,
        /// The report.
        report: Report,
    },
    /// A team drew a Favor card on doubles.
    FavorDrawn {
        /// The team.
        team_name: String,
        /// The Favor.
        card: FavorCard,
    },
    /// A team gained Workers.
    WorkerGained {
        /// The team.
        team_name: String,
        /// How many.
        count: i32,
    },
    /// A team spent Workers on a dig.
    WorkersSpent {
        /// The team.
        team_name: String,
        /// How many.
        count: i32,
    },
    /// A team discarded a card at the hand limit.
    HandLimitDiscard {
        /// The team.
        team_name: String,
        /// The card's id.
        card_id: String,
    },
    /// A team's turn ended.
    TurnEnded {
        /// The team.
        team_name: String,
    },
    /// The last season ended: the final scores.
    GameEnded {
        /// The scores, in seat order.
        scores: Vec<FinalScore>,
    },
    /// An entry was written to the Field Journal.
    JournalEntryAdded {
        /// The entry.
        entry: JournalEntry,
    },
}

impl GameEvent {
    /// The team it happened to, or `None` for the whole table.
    pub fn team_name(&self) -> Option<&str> {
        match self {
            GameEvent::SeasonStarted { .. } | GameEvent::GameEnded { .. } => None,
            GameEvent::SiteRefilled { team_name, .. } => team_name.as_deref(),
            GameEvent::JournalEntryAdded { entry } => entry.team_name.as_deref(),
            GameEvent::TurnStarted { team_name }
            | GameEvent::DiceRolled { team_name, .. }
            | GameEvent::DieRerolled { team_name, .. }
            | GameEvent::SiteExcavated { team_name, .. }
            | GameEvent::SpecialistRecruited { team_name, .. }
            | GameEvent::ExpeditionRefilled { team_name, .. }
            | GameEvent::TabletDrawn { team_name, .. }
            | GameEvent::TabletSpent { team_name, .. }
            | GameEvent::Surveyed { team_name, .. }
            | GameEvent::ReportPublished { team_name, .. }
            | GameEvent::FavorDrawn { team_name, .. }
            | GameEvent::WorkerGained { team_name, .. }
            | GameEvent::WorkersSpent { team_name, .. }
            | GameEvent::HandLimitDiscard { team_name, .. }
            | GameEvent::TurnEnded { team_name } => Some(team_name),
        }
    }
}

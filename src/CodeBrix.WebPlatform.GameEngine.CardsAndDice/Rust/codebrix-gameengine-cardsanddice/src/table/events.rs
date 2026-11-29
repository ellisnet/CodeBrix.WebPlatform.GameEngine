//! What the table reports: [`TableEvent`]s the game drains, and [`SoundRequest`]s the audio bridge
//! drains (.NET events `CardClicked`, `DieClicked`, `InspectRequested`, `CardDropped`, `CardDealt`,
//! `AnimationsCompleted`, `DiceRolled`, and its sound playback).

use super::area::{AreaId, DieId};
use super::deal::DealSequenceId;
use crate::cards::CardId;

/// Something that happened on the table, in the order it happened. Drain them with
/// [`crate::CardsAndDiceTable::take_events`] (an event QUEUE, never a callback).
#[derive(Debug, Clone, PartialEq)]
pub enum TableEvent {
    /// A card was clicked (pressed and released without dragging). With a selection mode, the
    /// card's selection was already toggled.
    CardClicked(CardId),
    /// A settled die was clicked; its hold flag was already toggled.
    DieClicked(DieId),
    /// Inspection was asked for a card (the .NET right click). The game shows its own inspector.
    InspectRequested(CardId),
    /// A dragged card was dropped into another area and moved there.
    CardDropped {
        /// The card.
        card: CardId,
        /// The area it was dropped into.
        area: AreaId,
    },
    /// A queued deal's card landed (and, face up, finished its reveal).
    CardDealt {
        /// The card.
        card: CardId,
        /// The area it was dealt to.
        area: AreaId,
        /// The deal it belongs to.
        sequence: DealSequenceId,
    },
    /// Dice were rolled; the faces are already decided.
    DiceRolled(Vec<DieRollResult>),
    /// Everything that was moving has settled (once per busy spell; not per card).
    AnimationsCompleted,
    /// A [`crate::table::QueuedStep::Marker`] was reached in the queue of steps. Not in .NET.
    StepReached(u32),
}

/// One die's outcome in a roll.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DieRollResult {
    /// The die.
    pub die: DieId,
    /// The face it will land on.
    pub face_index: usize,
    /// That face's value.
    pub value: i32,
}

/// The table's sound effects, named after the bundled sounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TableSound {
    /// A shuffle (`sounds/card-shuffle.ogg`), as long as the shuffle animation.
    CardShuffle,
    /// A card sliding off the deck (`sounds/card-slide-1.ogg`).
    CardSlide,
    /// A card placed or flipped (`sounds/card-place-1.ogg`).
    CardPlace,
    /// Dice shaken (`sounds/dice-shake-1.ogg`).
    DiceShake,
    /// A die landing (`sounds/die-throw-1.ogg`).
    DieThrow,
}

impl TableSound {
    /// Every sound.
    pub const ALL: [TableSound; 5] = [
        TableSound::CardShuffle,
        TableSound::CardSlide,
        TableSound::CardPlace,
        TableSound::DiceShake,
        TableSound::DieThrow,
    ];

    /// The catalog key of the sound's file.
    pub fn asset_key(self) -> &'static str {
        match self {
            TableSound::CardShuffle => "sounds/card-shuffle.ogg",
            TableSound::CardSlide => "sounds/card-slide-1.ogg",
            TableSound::CardPlace => "sounds/card-place-1.ogg",
            TableSound::DiceShake => "sounds/dice-shake-1.ogg",
            TableSound::DieThrow => "sounds/die-throw-1.ogg",
        }
    }
}

/// A sound the table wants played (only while its `sound_enabled` is on). Drain them with
/// [`crate::CardsAndDiceTable::take_sound_requests`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SoundRequest {
    /// The sound.
    pub sound: TableSound,
    /// Its volume, 0 to 1 (0.5, as the .NET add-on plays them).
    pub volume: f32,
}

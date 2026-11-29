//! Queued deals: [`DealStyle`], [`DealAnimation`], [`DealSequence`] and their options (.NET
//! `DealStyle`, `DealAnimation`, `DealSequence`).

use crate::cards::CardId;
use crate::error::{CardsError, CardsResult};
use crate::layout::CardPose;

/// How a dealt card travels (.NET `DealStyle`). Motion never draws a random number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum DealStyle {
    /// Straight to the destination.
    Slide,
    /// Lifted along an arc, settling at the destination. The default.
    #[default]
    Arc,
    /// An arc with one full turn before landing.
    Toss,
}

/// Timing and travel of a queued deal (.NET `DealAnimation`). Durations are before the table's
/// speed applies.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DealAnimation {
    /// Travel style. Default [`DealStyle::Arc`].
    pub style: DealStyle,
    /// Travel seconds per card. Default 0.45.
    pub duration_seconds: f64,
    /// Pause before the next card, in seconds. Default 0.08.
    pub interval_seconds: f64,
    /// The highest lift of an arc, in table units. Default 60.
    pub arc_height: f32,
}

impl Default for DealAnimation {
    fn default() -> DealAnimation {
        DealAnimation {
            style: DealStyle::Arc,
            duration_seconds: 0.45,
            interval_seconds: 0.08,
            arc_height: 60.0,
        }
    }
}

impl DealAnimation {
    /// Refused unless the duration is finite and positive, the interval finite and not negative,
    /// and the arc height finite and not negative.
    pub fn validate(&self) -> CardsResult<()> {
        if !self.duration_seconds.is_finite()
            || self.duration_seconds <= 0.0
            || !self.interval_seconds.is_finite()
            || self.interval_seconds < 0.0
            || !self.arc_height.is_finite()
            || self.arc_height < 0.0
        {
            return Err(CardsError::invalid(
                "a deal animation needs a positive duration and a non-negative interval and arc height",
            ));
        }

        Ok(())
    }
}

/// Options of [`crate::CardsAndDiceTable::deal_to`] (.NET `DealTo` arguments).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DealToOptions {
    /// An exact landing pose; needs a [`crate::CardLayout::Manual`] area. Default `None` (the
    /// area's layout places it).
    pub pose: Option<CardPose>,
    /// Whether the card is revealed after landing. Default true.
    pub face_up: bool,
    /// Timing and travel.
    pub animation: DealAnimation,
}

impl Default for DealToOptions {
    fn default() -> DealToOptions {
        DealToOptions {
            pose: None,
            face_up: true,
            animation: DealAnimation::default(),
        }
    }
}

/// Options of [`crate::CardsAndDiceTable::deal_round_robin`] (.NET `DealRoundRobin` arguments).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DealOptions {
    /// Whether the cards are revealed after landing. Default true.
    pub face_up: bool,
    /// Timing and travel.
    pub animation: DealAnimation,
}

impl Default for DealOptions {
    fn default() -> DealOptions {
        DealOptions {
            face_up: true,
            animation: DealAnimation::default(),
        }
    }
}

/// A queued deal's identity on its table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DealSequenceId(pub u32);

/// A queued deal's progress (.NET `DealSequence`). Cards are recorded in the order they actually
/// left the deck (each is the deck's top card at its moment of departure).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DealSequence {
    pub(crate) id: DealSequenceId,
    pub(crate) requested: usize,
    pub(crate) remaining: usize,
    pub(crate) cards: Vec<CardId>,
    pub(crate) canceled: bool,
}

impl DealSequence {
    /// A deal's progress from its parts (for a developer's own restore with
    /// [`crate::CardsAndDiceTable::set_deal_sequences`]): `remaining` is the number of its cards not
    /// yet landed (queued or in flight).
    pub fn from_parts(
        id: DealSequenceId,
        requested: usize,
        remaining: usize,
        cards: Vec<CardId>,
        canceled: bool,
    ) -> DealSequence {
        DealSequence {
            id,
            requested,
            remaining,
            cards,
            canceled,
        }
    }

    /// The number of its cards not yet landed (queued or in flight); 0 once complete.
    pub fn remaining(&self) -> usize {
        self.remaining
    }

    /// Its identity.
    pub fn id(&self) -> DealSequenceId {
        self.id
    }

    /// The number of cards asked for.
    pub fn requested(&self) -> usize {
        self.requested
    }

    /// The cards that have left the deck so far (an exhausted deck gives fewer than asked).
    pub fn cards(&self) -> &[CardId] {
        &self.cards
    }

    /// True once every requested card has landed, the deck ran out, or it was cancelled.
    pub fn is_complete(&self) -> bool {
        self.remaining == 0
    }

    /// True when it was cancelled (or cleared) before completing.
    pub fn is_canceled(&self) -> bool {
        self.canceled
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_the_dotnet_numbers_and_bad_values_are_refused() {
        let a = DealAnimation::default();
        assert_eq!(a.style, DealStyle::Arc);
        assert_eq!(a.duration_seconds, 0.45);
        assert_eq!(a.interval_seconds, 0.08);
        assert_eq!(a.arc_height, 60.0);
        assert!(a.validate().is_ok());
        for bad in [
            DealAnimation {
                duration_seconds: 0.0,
                ..a
            },
            DealAnimation {
                duration_seconds: f64::NAN,
                ..a
            },
            DealAnimation {
                interval_seconds: -0.1,
                ..a
            },
            DealAnimation {
                arc_height: -1.0,
                ..a
            },
            DealAnimation {
                arc_height: f32::INFINITY,
                ..a
            },
        ] {
            assert!(bad.validate().is_err());
        }

        assert!(DealAnimation {
            interval_seconds: 0.0,
            arc_height: 0.0,
            ..a
        }
        .validate()
        .is_ok());
        assert!(DealToOptions::default().face_up && DealOptions::default().face_up);
    }
}

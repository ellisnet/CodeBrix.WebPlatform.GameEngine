//! [`TableArea`] and [`TableDie`]: where piles and dice are on the table.

use crate::cards::{CardId, CardWorld, PileId};
use crate::dice::Die;
use crate::error::{CardsError, CardsResult};
use crate::geometry::{RectangleExt, RectangleF, SizeExt, SizeF, Vector2};
use crate::layout::{CardLayout, CardPose, OccupiedDropRule, DEFAULT_CARD_SIZE};
use std::collections::HashMap;
use std::fmt;

/// A game rule about one card, asked with the table's cards (so it needs no borrow of the game):
/// "may this card be selected / dragged / dropped here?".
pub type CardPredicate = Box<dyn Fn(&CardWorld, CardId) -> bool>;

/// An area's identity on its table. Given out in order from 0 and never reused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AreaId(pub u32);

/// A die's identity on its table. Given out in order from 0 and never reused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DieId(pub u32);

/// A region of the table showing one pile (.NET `TableArea`). Coordinates are table units.
pub struct TableArea {
    pub(crate) id: AreaId,
    pub(crate) pile: PileId,
    pub(crate) bounds: RectangleF,
    pub(crate) card_size: SizeF,
    pub(crate) can_drop: Option<CardPredicate>,
    pub(crate) shuffle_left: f64,
    /// How the pile's cards are arranged.
    pub layout: CardLayout,
    /// Whether dragged cards may be dropped here. Default true.
    pub accepts_drops: bool,
    /// Whether this is a single-card slot (see [`occupied_rule`](TableArea::occupied_rule)).
    /// Default false.
    pub single_card: bool,
    /// What a drop into an occupied single-card slot does. Default [`OccupiedDropRule::Reject`].
    pub occupied_rule: OccupiedDropRule,
    /// Where [`OccupiedDropRule::Displace`] sends the occupant.
    pub displacement_pile: Option<PileId>,
    /// Explicit poses for [`CardLayout::Manual`] (cards without one are placed as in a row).
    /// A drop into a manual area records the released pose here.
    pub manual_poses: HashMap<CardId, CardPose>,
}

impl TableArea {
    pub(crate) fn new(
        id: AreaId,
        pile: PileId,
        bounds: RectangleF,
        layout: CardLayout,
    ) -> TableArea {
        TableArea {
            id,
            pile,
            bounds,
            card_size: DEFAULT_CARD_SIZE,
            can_drop: None,
            shuffle_left: 0.0,
            layout,
            accepts_drops: true,
            single_card: false,
            occupied_rule: OccupiedDropRule::Reject,
            displacement_pile: None,
            manual_poses: HashMap::new(),
        }
    }

    /// The area's identity.
    pub fn id(&self) -> AreaId {
        self.id
    }

    /// The pile it shows.
    pub fn pile(&self) -> PileId {
        self.pile
    }

    /// The layout and drop-target rectangle.
    pub fn bounds(&self) -> RectangleF {
        self.bounds
    }

    /// Sets the layout and drop-target rectangle. Refused unless finite with a positive size.
    pub fn set_bounds(&mut self, bounds: RectangleF) -> CardsResult<()> {
        if !bounds.is_valid_area() {
            return Err(CardsError::invalid(
                "area bounds must be finite with a positive width and height",
            ));
        }

        self.bounds = bounds;
        Ok(())
    }

    /// The size cards are shown at. Default 110 x 168.
    pub fn card_size(&self) -> SizeF {
        self.card_size
    }

    /// Sets the size cards are shown at. Refused unless finite and positive.
    pub fn set_card_size(&mut self, size: SizeF) -> CardsResult<()> {
        if !size.is_positive() {
            return Err(CardsError::invalid(
                "the card size must be finite and positive",
            ));
        }

        self.card_size = size;
        Ok(())
    }

    /// Sets (or with `None` clears) the game's rule for drops, asked before anything moves.
    pub fn set_can_drop(&mut self, rule: Option<CardPredicate>) {
        self.can_drop = rule;
    }

    /// Whether a drop rule is set.
    pub fn has_can_drop(&self) -> bool {
        self.can_drop.is_some()
    }

    /// Whether the game's drop rule (if any) allows this card.
    pub fn allows(&self, cards: &CardWorld, card: CardId) -> bool {
        self.can_drop.as_ref().is_none_or(|rule| rule(cards, card))
    }

    /// The real seconds left of this pile's shuffle animation (0 when not shuffling; always 0 under
    /// reduced motion).
    pub fn shuffle_seconds_left(&self) -> f64 {
        self.shuffle_left
    }

    /// Sets the seconds left of the shuffle animation (for a developer's own restore; negative or
    /// not-finite values count as 0).
    pub fn set_shuffle_seconds_left(&mut self, seconds: f64) {
        self.shuffle_left = if seconds.is_finite() {
            seconds.max(0.0)
        } else {
            0.0
        };
    }

    /// Whether the shuffle animation (the riffle) is running: the area's cards are drawn as the
    /// riffle and are not hit, and the queue of steps waits for it.
    pub fn is_shuffling(&self) -> bool {
        self.shuffle_left > 0.0
    }
}

impl fmt::Debug for TableArea {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TableArea")
            .field("id", &self.id)
            .field("pile", &self.pile)
            .field("bounds", &self.bounds)
            .field("card_size", &self.card_size)
            .field("layout", &self.layout)
            .field("accepts_drops", &self.accepts_drops)
            .field("single_card", &self.single_card)
            .field("occupied_rule", &self.occupied_rule)
            .field("displacement_pile", &self.displacement_pile)
            .field("manual_poses", &self.manual_poses.len())
            .field("can_drop", &self.can_drop.is_some())
            .field("shuffle_left", &self.shuffle_left)
            .finish()
    }
}

/// A die on the table (.NET `TableDie`): the logical die and where it is drawn.
#[derive(Debug, Clone, PartialEq)]
pub struct TableDie {
    pub(crate) id: DieId,
    pub(crate) size: f32,
    pub(crate) roll_left: f64,
    /// The logical die (its faces, result and hold flag).
    pub die: Die,
    /// The die's centre in table units.
    pub center: Vector2,
}

impl TableDie {
    /// The die's identity on the table.
    pub fn id(&self) -> DieId {
        self.id
    }

    /// The drawing size in table units. Default 100.
    pub fn size(&self) -> f32 {
        self.size
    }

    /// Sets the drawing size. Refused unless finite and positive.
    pub fn set_size(&mut self, size: f32) -> CardsResult<()> {
        if !size.is_finite() || size <= 0.0 {
            return Err(CardsError::invalid(
                "a die's size must be finite and positive",
            ));
        }

        self.size = size;
        Ok(())
    }

    /// The seconds left of its tumble, before the table's speed applies (0 when settled).
    pub fn roll_seconds_left(&self) -> f64 {
        self.roll_left
    }

    /// Sets the seconds left of its tumble (for a developer's own restore; negative or
    /// not-finite values count as 0).
    pub fn set_roll_seconds_left(&mut self, seconds: f64) {
        self.roll_left = if seconds.is_finite() {
            seconds.max(0.0)
        } else {
            0.0
        };
    }

    /// Whether it is tumbling.
    pub fn is_rolling(&self) -> bool {
        self.roll_left > 0.0
    }
}

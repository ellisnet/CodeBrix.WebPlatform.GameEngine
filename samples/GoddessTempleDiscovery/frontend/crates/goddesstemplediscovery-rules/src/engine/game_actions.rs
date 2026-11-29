use super::DiceChoice;

/// Something the current team does. [`super::GameEngine::legal_actions`] lists the ones open now.
///
/// Two publish actions are equal when they name the same ids in the same order.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GameAction {
    /// Roll the dice (two, or three when a Favor gave an extra die; the best two are kept).
    Roll,
    /// Re-roll one unspent kept die (the RerollOnce season, once per team per season).
    Reroll {
        /// The index of the die in [`super::GameState::dice`].
        die_index: usize,
    },
    /// Excavate a site of the Site Row.
    Dig {
        /// The Site Row slot, 0 to 4.
        slot: usize,
        /// The die, or both dice, spent.
        dice: DiceChoice,
        /// The Workers added (+1 each).
        workers: i32,
        /// The id of a Tablet in the hand spent for +2, or `None`.
        tablet_id: Option<String>,
    },
    /// Recruit a Specialist from the Expedition Row.
    Recruit {
        /// The Expedition Row slot, 0 to 3.
        slot: usize,
        /// The die, or both dice, spent.
        dice: DiceChoice,
    },
    /// Spend a die to draw Tablets.
    Study {
        /// The die, or both dice, spent.
        dice: DiceChoice,
    },
    /// Send a Site Row card to the bottom of the Site deck and deal a new one.
    Survey {
        /// The Site Row slot, 0 to 4.
        slot: usize,
        /// The die spent, or `None` to use a free survey.
        dice: Option<DiceChoice>,
    },
    /// Lay Discoveries from the hand down as a Preliminary Report.
    Publish {
        /// The ids of the Discoveries, three or more.
        card_ids: Vec<String>,
    },
    /// Discard one card (a Discovery or a Tablet) to get down to the hand limit.
    Discard {
        /// The id of the card.
        card_id: String,
    },
    /// End the turn (unspent dice are lost).
    EndTurn,
}

impl GameAction {
    /// A [`GameAction::Reroll`].
    pub fn reroll(die_index: usize) -> GameAction {
        GameAction::Reroll { die_index }
    }

    /// A [`GameAction::Dig`]; `tablet_id` is the Tablet to spend, or `None`.
    pub fn dig(slot: usize, dice: DiceChoice, workers: i32, tablet_id: Option<&str>) -> GameAction {
        GameAction::Dig {
            slot,
            dice,
            workers,
            tablet_id: tablet_id.map(str::to_owned),
        }
    }

    /// A [`GameAction::Recruit`].
    pub fn recruit(slot: usize, dice: DiceChoice) -> GameAction {
        GameAction::Recruit { slot, dice }
    }

    /// A [`GameAction::Study`].
    pub fn study(dice: DiceChoice) -> GameAction {
        GameAction::Study { dice }
    }

    /// A [`GameAction::Survey`]; `dice` is `None` for a free survey.
    pub fn survey(slot: usize, dice: Option<DiceChoice>) -> GameAction {
        GameAction::Survey { slot, dice }
    }

    /// A [`GameAction::Publish`] of the given ids, in order.
    pub fn publish<S: AsRef<str>>(card_ids: &[S]) -> GameAction {
        GameAction::Publish {
            card_ids: card_ids.iter().map(|id| id.as_ref().to_owned()).collect(),
        }
    }

    /// A [`GameAction::Discard`].
    pub fn discard(card_id: &str) -> GameAction {
        GameAction::Discard {
            card_id: card_id.to_owned(),
        }
    }
}

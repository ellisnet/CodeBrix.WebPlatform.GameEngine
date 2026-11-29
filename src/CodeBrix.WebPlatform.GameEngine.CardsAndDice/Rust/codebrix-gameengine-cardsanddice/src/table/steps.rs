//! The queue of steps: sequential deals (.NET `DealTo`, `DealRoundRobin`) and, not in .NET, any
//! other table action queued to run after the ones before it.
//!
//! Steps run in order. A deal step waits for every running shuffle (including one started
//! outside the queue), flies the deck's top card AT THAT MOMENT to its area, reveals it, queues
//! [`TableEvent::CardDealt`], then pauses for its interval before the next step. A queued shuffle,
//! flip, roll or gather holds the queue until it has finished; a wait holds it for its seconds; a
//! marker queues [`TableEvent::StepReached`] so the game can follow the queue. Durations are at the
//! table's speed (shuffles in real seconds). Reduced motion runs the whole queue at once.
//!
//! THE EVENT HOLD (on by default, [`CardsAndDiceTable::hold_steps_until_events_taken`]): after a
//! step that queued an event, the queue stands still until the game takes the events, so a game's
//! reaction to an event lands at the same point of the queue at any frame step, speed or with
//! reduced motion. Drain the events every update.
//!
//! Everything the queue holds is readable and settable for a developer's own save
//! ([`CardsAndDiceTable::set_queued_steps`], [`CardsAndDiceTable::set_in_flight`],
//! [`CardsAndDiceTable::set_step_wait`], [`CardsAndDiceTable::set_step_pause_seconds`],
//! [`CardsAndDiceTable::set_deal_sequences`], ...).

use super::deal::{
    DealAnimation, DealOptions, DealSequence, DealSequenceId, DealStyle, DealToOptions,
};
use super::events::{TableEvent, TableSound};
use super::{AreaId, CardsAndDiceTable, DieId, FLIP_SECONDS};
use crate::cards::{CardId, DeckId, PileId};
use crate::error::{CardsError, CardsResult};
use crate::geometry::Vector2;
use crate::layout::{CardLayout, CardPose};
use crate::random::CardsRandom;

/// One queued step. Read the queue with [`CardsAndDiceTable::queued_steps`].
#[derive(Debug, Clone, PartialEq)]
pub enum QueuedStep {
    /// Deal the deck's top card (at the moment of departure) to an area.
    Deal {
        /// The deck.
        deck: DeckId,
        /// The area that receives the card.
        destination: AreaId,
        /// An exact landing pose (a manual area only).
        pose: Option<CardPose>,
        /// Whether the card is revealed after landing.
        face_up: bool,
        /// Timing and travel.
        animation: DealAnimation,
        /// The deal this card belongs to.
        sequence: DealSequenceId,
    },
    /// Hold the queue for some seconds (at the table's speed).
    Wait {
        /// Seconds.
        seconds: f64,
    },
    /// Shuffle a pile with the table's generator and hold the queue until the riffle ends.
    Shuffle {
        /// The pile.
        pile: PileId,
    },
    /// Show a shuffle whose order was decided elsewhere (see
    /// [`CardsAndDiceTable::shuffle_to_order`]) and hold the queue until the riffle ends.
    ShuffleToOrder {
        /// The pile.
        pile: PileId,
        /// Entry `k` is the index of the card that goes to position `k`.
        order: Vec<usize>,
    },
    /// Flip a card (to `face_up`, or over) and hold the queue until the flip ends.
    Flip {
        /// The card.
        card: CardId,
        /// The side to show, or `None` to turn it over.
        face_up: Option<bool>,
    },
    /// Rotate a card and hold the queue until it has turned.
    Rotate {
        /// The card.
        card: CardId,
        /// Degrees, clockwise.
        degrees: f32,
    },
    /// Roll every unheld die with the table's generator and hold the queue until they settle.
    Roll,
    /// Show a roll decided elsewhere (die and face index) and hold the queue until they settle.
    RollTo {
        /// Each die and the face it lands on.
        results: Vec<(DieId, usize)>,
    },
    /// Gather piles into an area and hold the queue until the cards are in place.
    Gather {
        /// The area that receives the cards.
        target: AreaId,
        /// The piles emptied into it.
        sources: Vec<PileId>,
        /// The side the gathered cards turn to, if any.
        face_up: Option<bool>,
    },
    /// Gather a deck's cards home and hold the queue until they are in place.
    GatherDeck {
        /// The deck.
        deck: DeckId,
    },
    /// Queue [`TableEvent::StepReached`] with this number.
    Marker {
        /// The game's own number.
        id: u32,
    },
}

/// The card in flight in a queued deal, as [`CardsAndDiceTable::in_flight`] reports it and
/// [`CardsAndDiceTable::set_in_flight`] restores it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlightInfo {
    /// The card.
    pub card: CardId,
    /// The area it is flying to.
    pub destination: AreaId,
    /// The deal it belongs to.
    pub sequence: DealSequenceId,
    /// Seconds of travel and reveal so far (at the table's speed).
    pub elapsed_seconds: f64,
    /// Whether it is revealed after landing.
    pub face_up: bool,
    /// Its timing and travel.
    pub animation: DealAnimation,
    /// Where it left from (its centre, table units).
    pub from: Vector2,
    /// The rotation it left with, degrees clockwise.
    pub from_angle: f32,
}

/// The finished deals [`CardsAndDiceTable::deal_sequence`] still answers for: beyond this many,
/// the oldest FINISHED deal is forgotten (a deal still running is never forgotten).
pub const MAX_FINISHED_DEAL_SEQUENCES: usize = 64;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Flight {
    pub(crate) card: CardId,
    pub(crate) destination: AreaId,
    pub(crate) face_up: bool,
    pub(crate) animation: DealAnimation,
    pub(crate) sequence: DealSequenceId,
    pub(crate) from: Vector2,
    pub(crate) from_angle: f32,
    pub(crate) elapsed: f64,
}

/// What the step that runs now is waiting for before the next step starts, as
/// [`CardsAndDiceTable::step_wait`] reports it.
#[derive(Debug, Clone, PartialEq)]
pub enum StepWait {
    /// A queued wait: the seconds left (at the table's speed).
    Seconds(f64),
    /// A queued shuffle: every shown riffle to end.
    Shuffles,
    /// A queued flip: that card's flip to end.
    Flip(CardId),
    /// A queued roll: every die to settle.
    Rolls,
    /// A queued rotation or gather: these cards to settle.
    Settle(Vec<CardId>),
}

enum FlightProgress {
    Running,
    Landed,
    Canceled,
}

impl CardsAndDiceTable {
    /// Queues one card from the deck's top to an area (.NET `DealTo`). With `options.pose` the
    /// area must be [`CardLayout::Manual`] and the card lands exactly there. Refused (nothing
    /// queued) unless the deck's draw pile and the destination both have areas on this table and
    /// differ, and the animation and pose are valid. Scripted deals skip drop rules.
    pub fn deal_to(
        &mut self,
        deck: DeckId,
        destination: AreaId,
        options: DealToOptions,
    ) -> CardsResult<DealSequenceId> {
        self.validate_deal(deck, destination, options.pose, &options.animation)?;
        let draw = self.cards.deck_ref(deck)?.draw_pile();
        let cards = self.cards.pile_ref(draw)?.cards().to_vec();
        self.request_card_artwork(&cards);
        let sequence = self.new_sequence(1, 1);
        self.steps.push_back(QueuedStep::Deal {
            deck,
            destination,
            pose: options.pose,
            face_up: options.face_up,
            animation: options.animation,
            sequence,
        });
        self.was_busy = true;
        Ok(sequence)
    }

    /// Queues one card per player area in order, `cards_per_player` rounds (.NET
    /// `DealRoundRobin`). No card is reserved: each departure takes the deck's top card at that
    /// moment, and an exhausted deck ends the deal early without recycling discards. At most as
    /// many cards as the draw pile holds NOW are queued (a larger count, "deal everything", queues
    /// the pile's count; the sequence still reports the count asked for as `requested`). Refused
    /// (nothing queued) for an empty player list or any invalid area.
    pub fn deal_round_robin(
        &mut self,
        deck: DeckId,
        players: &[AreaId],
        cards_per_player: usize,
        options: DealOptions,
    ) -> CardsResult<DealSequenceId> {
        if players.is_empty() {
            return Err(CardsError::invalid("at least one player area is required"));
        }

        for &area in players {
            self.validate_deal(deck, area, None, &options.animation)?;
        }

        let requested = players.len().saturating_mul(cards_per_player);
        let draw = self.cards.deck_ref(deck)?.draw_pile();
        let available = self.cards.pile_ref(draw)?.count();
        let count = requested.min(available);
        if count > 0 {
            let cards = self.cards.pile_ref(draw)?.cards().to_vec();
            self.request_card_artwork(&cards);
        }

        let sequence = self.new_sequence(requested, count);
        for &destination in players.iter().cycle().take(count) {
            self.steps.push_back(QueuedStep::Deal {
                deck,
                destination,
                pose: None,
                face_up: options.face_up,
                animation: options.animation,
                sequence,
            });
        }

        self.was_busy |= count > 0;
        Ok(sequence)
    }

    /// Queues any step but a deal (deals go through [`deal_to`](CardsAndDiceTable::deal_to) and
    /// [`deal_round_robin`](CardsAndDiceTable::deal_round_robin), which keep their
    /// [`DealSequence`]). Refused when the step names something unknown, or for a wait that is not
    /// finite and positive. Not in .NET.
    pub fn queue_step(&mut self, step: QueuedStep) -> CardsResult<()> {
        if matches!(step, QueuedStep::Deal { .. }) {
            return Err(CardsError::invalid(
                "queue deals with deal_to or deal_round_robin",
            ));
        }

        self.validate_step(&step)?;
        self.steps.push_back(step);
        self.was_busy = true;
        Ok(())
    }

    /// Replaces the whole queue of steps not yet started (for a developer's own restore): deals
    /// included, each naming a deal this table knows ([`set_deal_sequences`](CardsAndDiceTable::set_deal_sequences)
    /// first). Refused, with nothing changed, when any step is invalid as
    /// [`queue_step`](CardsAndDiceTable::queue_step) (or, for a deal, [`deal_to`](CardsAndDiceTable::deal_to))
    /// would refuse it. Not in .NET.
    pub fn set_queued_steps(&mut self, steps: Vec<QueuedStep>) -> CardsResult<()> {
        for step in &steps {
            self.validate_step(step)?;
        }

        self.steps = steps.into();
        self.was_busy |= !self.steps.is_empty();
        Ok(())
    }

    fn validate_step(&self, step: &QueuedStep) -> CardsResult<()> {
        match step {
            QueuedStep::Deal {
                deck,
                destination,
                pose,
                animation,
                sequence,
                ..
            } => {
                self.validate_deal(*deck, *destination, *pose, animation)?;
                if self.deal_sequence(*sequence).is_none() {
                    return Err(CardsError::not_found(format!("deal {}", sequence.0)));
                }
            }
            QueuedStep::Wait { seconds } => {
                if !seconds.is_finite() || *seconds < 0.0 {
                    return Err(CardsError::invalid(
                        "a wait must be finite and not negative",
                    ));
                }
            }
            QueuedStep::Shuffle { pile } => {
                self.cards.pile_ref(*pile)?;
            }
            QueuedStep::ShuffleToOrder { pile, order } => {
                let len = self.cards.pile_ref(*pile)?.count();
                if !crate::random::is_permutation(order, len) {
                    return Err(CardsError::invalid(format!(
                        "the order is not a permutation of 0..{len}"
                    )));
                }
            }
            QueuedStep::Flip { card, .. } => {
                self.cards.card_ref(*card)?;
            }
            QueuedStep::Rotate { card, degrees } => {
                self.cards.card_ref(*card)?;
                if !degrees.is_finite() {
                    return Err(CardsError::invalid("degrees must be finite"));
                }
            }
            QueuedStep::Roll | QueuedStep::Marker { .. } => {}
            QueuedStep::RollTo { results } => {
                for &(die, face) in results {
                    let d = &self.dice[self.die_index(die)?];
                    if face >= d.die.face_count() {
                        return Err(CardsError::invalid(format!(
                            "face {face} of a die with {} faces",
                            d.die.face_count()
                        )));
                    }
                }
            }
            QueuedStep::Gather {
                target, sources, ..
            } => {
                self.area_index(*target)?;
                for &s in sources {
                    self.cards.pile_ref(s)?;
                }
            }
            QueuedStep::GatherDeck { deck } => {
                self.cards.deck_ref(*deck)?;
            }
        }

        Ok(())
    }

    /// Queues a wait of `seconds` (at the table's speed). Not in .NET.
    pub fn queue_wait(&mut self, seconds: f64) -> CardsResult<()> {
        self.queue_step(QueuedStep::Wait { seconds })
    }

    /// Queues a shuffle of a pile. Not in .NET.
    pub fn queue_shuffle(&mut self, pile: PileId) -> CardsResult<()> {
        self.queue_step(QueuedStep::Shuffle { pile })
    }

    /// Queues a flip of a card. Not in .NET.
    pub fn queue_flip(&mut self, card: CardId, face_up: Option<bool>) -> CardsResult<()> {
        self.queue_step(QueuedStep::Flip { card, face_up })
    }

    /// Queues a roll of every unheld die. Not in .NET.
    pub fn queue_roll(&mut self) -> CardsResult<()> {
        self.queue_step(QueuedStep::Roll)
    }

    /// Queues a marker: [`TableEvent::StepReached`] with `id` when the queue gets there. Not in
    /// .NET.
    pub fn queue_marker(&mut self, id: u32) -> CardsResult<()> {
        self.queue_step(QueuedStep::Marker { id })
    }

    /// The steps not yet started, in order.
    pub fn queued_steps(&self) -> impl Iterator<Item = &QueuedStep> {
        self.steps.iter()
    }

    /// The card in flight in a queued deal, if any.
    pub fn in_flight(&self) -> Option<FlightInfo> {
        self.flight.as_ref().map(|f| FlightInfo {
            card: f.card,
            destination: f.destination,
            sequence: f.sequence,
            elapsed_seconds: f.elapsed,
            face_up: f.face_up,
            animation: f.animation,
            from: f.from,
            from_angle: f.from_angle,
        })
    }

    /// Sets (or with `None` clears) the card in flight (for a developer's own restore; its
    /// visual is the card's [`card_visual`](CardsAndDiceTable::card_visual), set separately). The
    /// card must already be in the destination area's pile, the deal known, the animation valid
    /// and the numbers finite; refused, with nothing changed, otherwise.
    pub fn set_in_flight(&mut self, flight: Option<FlightInfo>) -> CardsResult<()> {
        let Some(f) = flight else {
            self.flight = None;
            return Ok(());
        };

        f.animation.validate()?;
        let area = self
            .area(f.destination)
            .ok_or_else(|| CardsError::not_found(format!("area {}", f.destination.0)))?;
        if self.cards.card_ref(f.card)?.pile() != Some(area.pile) {
            return Err(CardsError::state(
                "the card in flight must already be in its destination's pile",
            ));
        }

        if self.deal_sequence(f.sequence).is_none() {
            return Err(CardsError::not_found(format!("deal {}", f.sequence.0)));
        }

        if !f.elapsed_seconds.is_finite()
            || f.elapsed_seconds < 0.0
            || !f.from.is_finite()
            || !f.from_angle.is_finite()
        {
            return Err(CardsError::invalid(
                "a flight needs finite, non-negative numbers",
            ));
        }

        self.synchronize(false);
        self.flight = Some(Flight {
            card: f.card,
            destination: f.destination,
            face_up: f.face_up,
            animation: f.animation,
            sequence: f.sequence,
            from: f.from,
            from_angle: f.from_angle,
            elapsed: f.elapsed_seconds,
        });
        self.was_busy = true;
        Ok(())
    }

    /// What the running step waits for before the next starts (`None`: nothing).
    pub fn step_wait(&self) -> Option<&StepWait> {
        self.step_wait.as_ref()
    }

    /// Sets what the running step waits for (for a developer's own restore). Refused for a wait of
    /// seconds that is not finite and non-negative.
    pub fn set_step_wait(&mut self, wait: Option<StepWait>) -> CardsResult<()> {
        if let Some(StepWait::Seconds(s)) = &wait {
            if !s.is_finite() || *s < 0.0 {
                return Err(CardsError::invalid(
                    "a wait must be finite and not negative",
                ));
            }
        }

        self.was_busy |= wait.is_some();
        self.step_wait = wait;
        Ok(())
    }

    /// The pause left before the next step, after a dealt card's landing (its deal's interval,
    /// at the table's speed).
    pub fn step_pause_seconds(&self) -> f64 {
        self.step_pause
    }

    /// Sets the pause left before the next step (for a developer's own restore; negative or
    /// not-finite values count as 0).
    pub fn set_step_pause_seconds(&mut self, seconds: f64) {
        self.step_pause = if seconds.is_finite() {
            seconds.max(0.0)
        } else {
            0.0
        };
    }

    /// Whether a queued deal has a card in flight or cards still to send (.NET `IsDealing`).
    pub fn is_dealing(&self) -> bool {
        self.flight.is_some()
            || self
                .steps
                .iter()
                .any(|s| matches!(s, QueuedStep::Deal { .. }))
    }

    /// A queued deal's progress (`None` for an unknown deal, or a finished one forgotten: the
    /// table keeps the last [`MAX_FINISHED_DEAL_SEQUENCES`] finished deals).
    pub fn deal_sequence(&self, id: DealSequenceId) -> Option<&DealSequence> {
        self.sequence_index(id).map(|i| &self.sequences[i])
    }

    /// The deals the table knows, oldest first: every unfinished one and the last
    /// [`MAX_FINISHED_DEAL_SEQUENCES`] finished ones.
    pub fn deal_sequences(&self) -> &[DealSequence] {
        &self.sequences
    }

    /// Replaces the deals the table knows (for a developer's own restore, before
    /// [`set_queued_steps`](CardsAndDiceTable::set_queued_steps) and
    /// [`set_in_flight`](CardsAndDiceTable::set_in_flight)). Refused, with nothing changed, unless
    /// the ids are in increasing order and below [`next_deal_sequence_id`](CardsAndDiceTable::next_deal_sequence_id)
    /// (set that first).
    pub fn set_deal_sequences(&mut self, sequences: Vec<DealSequence>) -> CardsResult<()> {
        let increasing = sequences.windows(2).all(|w| w[0].id < w[1].id);
        let below = sequences.iter().all(|s| s.id.0 < self.next_sequence);
        if !increasing || !below {
            return Err(CardsError::invalid(
                "deal ids must increase and be below the next deal id",
            ));
        }

        self.sequences = sequences;
        Ok(())
    }

    /// The id the next queued deal gets.
    pub fn next_deal_sequence_id(&self) -> DealSequenceId {
        DealSequenceId(self.next_sequence)
    }

    /// Sets the id the next queued deal gets (for a developer's own restore). Refused when a deal
    /// the table knows has that id or a higher one (ids are never reused).
    pub fn set_next_deal_sequence_id(&mut self, id: DealSequenceId) -> CardsResult<()> {
        if self.sequences.iter().any(|s| s.id >= id) {
            return Err(CardsError::invalid(
                "a known deal has this id or a higher one",
            ));
        }

        self.next_sequence = id.0;
        Ok(())
    }

    fn sequence_index(&self, id: DealSequenceId) -> Option<usize> {
        self.sequences.binary_search_by_key(&id, |s| s.id).ok()
    }

    /// Forgets the oldest finished deals beyond [`MAX_FINISHED_DEAL_SEQUENCES`].
    pub(crate) fn forget_old_sequences(&mut self) {
        let mut finished = self.sequences.iter().filter(|s| s.is_complete()).count();
        while finished > MAX_FINISHED_DEAL_SEQUENCES {
            let oldest = self
                .sequences
                .iter()
                .position(|s| s.is_complete())
                .expect("counted above");
            self.sequences.remove(oldest);
            finished -= 1;
        }
    }

    /// Cancels the queued deals (.NET `CancelDeals`): a card in flight lands in its destination at
    /// once, with its final facing; cards not yet sent stay in the deck; every deal involved ends
    /// cancelled. Other queued steps stay.
    pub fn cancel_deals(&mut self) {
        let mut ids: Vec<DealSequenceId> = self
            .steps
            .iter()
            .filter_map(|s| match s {
                QueuedStep::Deal { sequence, .. } => Some(*sequence),
                _ => None,
            })
            .collect();
        if let Some(f) = &self.flight {
            ids.push(f.sequence);
        }

        for id in ids {
            if let Some(i) = self.sequence_index(id) {
                let s = &mut self.sequences[i];
                if s.remaining > 0 {
                    s.canceled = true;
                    s.remaining = 0;
                }
            }
        }

        if let Some(f) = self.flight.take() {
            // The card lands with its final facing - unless the game already took it somewhere
            // else (or took its area away): then the game's change wins and nothing is touched.
            let dest_pile = self.area(f.destination).map(|a| a.pile);
            let card_pile = self.cards.card(f.card).and_then(|c| c.pile());
            if dest_pile.is_some() && card_pile == dest_pile {
                if let Some(card) = self.cards.card_mut(f.card) {
                    card.face_up = f.face_up;
                }

                if let Some(v) = self.visuals.get_mut(&f.card) {
                    v.face_shown = f.face_up;
                    v.flip_left = 0.0;
                    v.position = v.target;
                    v.angle = v.target_angle;
                }
            }
        }

        self.steps.retain(|s| !matches!(s, QueuedStep::Deal { .. }));
        self.step_pause = 0.0;
        self.forget_old_sequences();
    }

    /// Whether the card in flight is no longer where its flight goes: the game moved it, or its
    /// area (or its visual) is gone.
    pub(crate) fn flight_is_stale(&self) -> bool {
        let Some(f) = &self.flight else {
            return false;
        };

        let dest_pile = self.area(f.destination).map(|a| a.pile);
        let card_pile = self.cards.card(f.card).and_then(|c| c.pile());
        dest_pile.is_none() || card_pile != dest_pile || !self.visuals.contains_key(&f.card)
    }

    /// Cancels every queued step, deals included (a running shuffle, flip or roll finishes on its
    /// own). Not in .NET.
    pub fn cancel_steps(&mut self) {
        self.cancel_deals();
        self.steps.clear();
        self.step_wait = None;
        self.step_pause = 0.0;
    }

    fn new_sequence(&mut self, requested: usize, queued: usize) -> DealSequenceId {
        let id = DealSequenceId(self.next_sequence);
        self.next_sequence += 1;
        self.sequences.push(DealSequence {
            id,
            requested,
            remaining: queued,
            cards: Vec::new(),
            canceled: false,
        });
        self.forget_old_sequences();
        id
    }

    fn validate_deal(
        &self,
        deck: DeckId,
        destination: AreaId,
        pose: Option<CardPose>,
        animation: &DealAnimation,
    ) -> CardsResult<()> {
        animation.validate()?;
        let draw = self.cards.deck_ref(deck)?.draw_pile();
        let area = self.area(destination).ok_or_else(|| {
            CardsError::invalid("register distinct source and destination areas before dealing")
        })?;
        if self.area_for_pile(draw).is_none() || area.pile == draw {
            return Err(CardsError::invalid(
                "register distinct source and destination areas before dealing",
            ));
        }

        if let Some(p) = pose {
            if area.layout != CardLayout::Manual || !p.is_finite() {
                return Err(CardsError::invalid(
                    "an explicit pose needs a Manual area and finite coordinates",
                ));
            }
        }

        Ok(())
    }

    pub(crate) fn advance_steps(&mut self, seconds: f64) {
        if self.events_hold {
            return;
        }

        let reduced = self.reduced_motion;
        let mut budget = if reduced { f64::INFINITY } else { seconds };
        loop {
            if self.flight.is_some() {
                let before = self.event_serial;
                match self.advance_flight(&mut budget) {
                    FlightProgress::Running | FlightProgress::Canceled => return,
                    FlightProgress::Landed => {
                        if self.hold_for(before) {
                            return;
                        }

                        continue;
                    }
                }
            }

            if let Some(wait) = self.step_wait.take() {
                if !reduced {
                    let holding = match &wait {
                        StepWait::Seconds(s) => {
                            if *s > budget {
                                self.step_wait = Some(StepWait::Seconds(s - budget));
                                return;
                            }

                            budget -= s;
                            false
                        }
                        StepWait::Shuffles => self.areas.iter().any(|a| a.is_shuffling()),
                        StepWait::Flip(card) => {
                            self.visuals.get(card).is_some_and(|v| v.flip_left > 0.0)
                        }
                        StepWait::Rolls => self.dice.iter().any(|d| d.is_rolling()),
                        StepWait::Settle(cards) => cards
                            .iter()
                            .any(|c| self.visuals.get(c).is_some_and(|v| !v.is_settled())),
                    };
                    if holding {
                        self.step_wait = Some(wait);
                        return;
                    }
                }
            }

            if self.steps.is_empty() {
                self.step_pause = 0.0;
                return;
            }

            if self.step_pause > 0.0 {
                if self.step_pause > budget {
                    self.step_pause -= budget;
                    return;
                }

                budget -= self.step_pause;
                self.step_pause = 0.0;
            }

            let step = self.steps.pop_front().expect("not empty");
            let before = self.event_serial;
            self.start_step(step);
            if self.hold_for(before) {
                return;
            }
        }
    }

    /// THE EVENT HOLD: whether the step just run queued an event and the queue now stands still
    /// until the game takes the events.
    fn hold_for(&mut self, serial_before: u64) -> bool {
        if self.hold_steps_until_events_taken && self.event_serial != serial_before {
            self.events_hold = true;
        }

        self.events_hold
    }

    fn start_step(&mut self, step: QueuedStep) {
        match step {
            QueuedStep::Deal {
                deck,
                destination,
                pose,
                face_up,
                animation,
                sequence,
            } => self.launch(deck, destination, pose, face_up, animation, sequence),
            QueuedStep::Wait { seconds } => self.step_wait = Some(StepWait::Seconds(seconds)),
            // A queued shuffle is never refused by the shuffle lock: with normal motion the queue
            // only runs once every shown riffle has ended, and under reduced motion it must draw
            // exactly the same numbers.
            QueuedStep::Shuffle { pile } => {
                if let Ok(len) = self.cards.pile_ref(pile).map(|p| p.count()) {
                    let order = self.random.shuffle_order(len);
                    if self.apply_shuffle(pile, order).is_ok() {
                        self.step_wait = Some(StepWait::Shuffles);
                    }
                }
            }
            QueuedStep::ShuffleToOrder { pile, order } => {
                // The pile may have changed since the step was queued: a stale order is skipped.
                if self.apply_shuffle(pile, order).is_ok() {
                    self.step_wait = Some(StepWait::Shuffles);
                }
            }
            QueuedStep::Flip { card, face_up } => {
                if self.flip(card, face_up).is_ok() {
                    self.step_wait = Some(StepWait::Flip(card));
                }
            }
            QueuedStep::Rotate { card, degrees } => {
                if self.rotate(card, degrees).is_ok() {
                    self.step_wait = Some(StepWait::Settle(vec![card]));
                }
            }
            QueuedStep::Roll => {
                self.roll();
                self.step_wait = Some(StepWait::Rolls);
            }
            QueuedStep::RollTo { results } => {
                if self.roll_to(&results).is_ok() {
                    self.step_wait = Some(StepWait::Rolls);
                }
            }
            QueuedStep::Gather {
                target,
                sources,
                face_up,
            } => {
                if let Ok(cards) = self.gather(target, &sources, face_up) {
                    self.step_wait = Some(StepWait::Settle(cards));
                }
            }
            QueuedStep::GatherDeck { deck } => {
                if let Ok(cards) = self.gather_deck(deck) {
                    self.step_wait = Some(StepWait::Settle(cards));
                }
            }
            QueuedStep::Marker { id } => self.push_event(TableEvent::StepReached(id)),
        }
    }

    fn end_sequence_card(&mut self, sequence: DealSequenceId, canceled: bool) {
        if let Some(i) = self.sequence_index(sequence) {
            let s = &mut self.sequences[i];
            s.remaining = s.remaining.saturating_sub(1);
            if canceled {
                s.canceled = true;
            }
        }

        self.forget_old_sequences();
    }

    fn launch(
        &mut self,
        deck: DeckId,
        destination: AreaId,
        pose: Option<CardPose>,
        face_up: bool,
        animation: DealAnimation,
        sequence: DealSequenceId,
    ) {
        if self
            .deal_sequence(sequence)
            .is_none_or(|s| s.remaining == 0)
        {
            return;
        }

        let (Some(draw), Some(dest_pile)) = (
            self.cards.deck(deck).map(|d| d.draw_pile()),
            self.area(destination).map(|a| a.pile),
        ) else {
            self.end_sequence_card(sequence, true);
            return;
        };

        let Some(card) = self.cards.pile(draw).and_then(|p| p.peek()) else {
            // The deck ran out: the request ends without a card.
            self.end_sequence_card(sequence, false);
            return;
        };

        // The deal takes the deck's top card even from the player's hand: a drag of it ends (the
        // card is never both in flight and dragged, nor drawn twice).
        if self.dragged_card() == Some(card) {
            self.cancel_drag();
        }

        self.synchronize(false);
        let Some(v) = self.visuals.get_mut(&card) else {
            // The source is no longer shown.
            self.end_sequence_card(sequence, true);
            return;
        };

        // Every departure starts at the source top, even while the layout is still settling.
        v.position = v.target;
        v.angle = v.target_angle;
        v.flip_left = 0.0;
        let (from, from_angle) = (v.position, v.angle);
        if self
            .cards
            .draw_from_deck(deck, Some(dest_pile), false)
            .is_err()
        {
            self.end_sequence_card(sequence, true);
            return;
        }

        if let Some(c) = self.cards.card_mut(card) {
            c.selected = false;
        }

        if let Some(v) = self.visuals.get_mut(&card) {
            v.face_shown = false;
        }

        if let Some(pose) = pose {
            if let Some(area) = self.area_mut(destination) {
                area.manual_poses.insert(card, pose);
            }
        }

        if let Some(i) = self.sequence_index(sequence) {
            self.sequences[i].cards.push(card);
        }

        self.flight = Some(Flight {
            card,
            destination,
            face_up,
            animation,
            sequence,
            from,
            from_angle,
            elapsed: 0.0,
        });
        self.synchronize(false);
        self.play(TableSound::CardSlide);
    }

    fn advance_flight(&mut self, budget: &mut f64) -> FlightProgress {
        let f = self.flight.clone().expect("a flight");
        if self.flight_is_stale() {
            // The game moved the card (or removed the area) mid-flight.
            self.cancel_deals();
            return FlightProgress::Canceled;
        }

        let duration = f.animation.duration_seconds;
        let total = duration + if f.face_up { FLIP_SECONDS } else { 0.0 };
        let step = budget.min((total - f.elapsed).max(0.0));
        let elapsed = f.elapsed + step;
        *budget -= step;
        if let Some(flight) = self.flight.as_mut() {
            flight.elapsed = elapsed;
        }

        let t = (elapsed / duration).clamp(0.0, 1.0);
        let eased = super::smoothstep(t);
        let t = t as f32;
        let v = self.visuals.get_mut(&f.card).expect("checked");
        v.position = f.from.lerp(v.target, eased);
        if f.animation.style != DealStyle::Slide {
            v.position.y -= (t * std::f32::consts::PI).sin() * f.animation.arc_height;
        }

        let toss = if f.animation.style == DealStyle::Toss {
            360.0 * eased
        } else {
            0.0
        };
        v.angle = f.from_angle + (v.target_angle - f.from_angle) * eased + toss;
        if t < 1.0 {
            return FlightProgress::Running;
        }

        v.position = v.target;
        v.angle = v.target_angle;
        v.flip_left = if f.face_up {
            (total - elapsed).max(0.0)
        } else {
            0.0
        };
        v.face_shown = f.face_up && v.flip_left <= super::FLIP_FACE_SWITCH_SECONDS;
        if let Some(card) = self.cards.card_mut(f.card) {
            card.face_up = f.face_up;
        }

        if elapsed < total {
            return FlightProgress::Running;
        }

        self.end_sequence_card(f.sequence, false);
        self.flight = None;
        self.step_pause = f.animation.interval_seconds;
        self.push_event(TableEvent::CardDealt {
            card: f.card,
            area: f.destination,
            sequence: f.sequence,
        });
        FlightProgress::Landed
    }
}

//! The tabletop model: [`CardsAndDiceTable`] (.NET `CardsAndDiceTable`), browser-free.
//!
//! The table shows piles in AREAS ([`TableArea`]) and dice ([`TableDie`]), and animates what the
//! logic does: shuffles (split, riffle, square), sequential deals that fly cards one by one, flips,
//! rotations, rolls that tumble and settle on the face already decided, gathers, selection, drag
//! and drop, and free placement in [`crate::CardLayout::Manual`] areas. Every outcome is decided
//! ONCE, at the logical action, by a generator; animation consumes no random numbers, so the speed,
//! reduced motion and the frame rate never change a result.
//!
//! The table is time-stepped: the game (or the engine-backed part, later) calls
//! [`update`](CardsAndDiceTable::update) with the seconds since the last frame (pause-safe engine
//! time), then [`frame`](CardsAndDiceTable::frame), which yields plain draw items
//! ([`TableFrame`]) for a renderer. What happened is drained from QUEUES:
//! [`take_events`](CardsAndDiceTable::take_events), [`take_sound_requests`](CardsAndDiceTable::take_sound_requests)
//! and [`take_artwork_requests`](CardsAndDiceTable::take_artwork_requests). Pointer input arrives in
//! table units through [`pointer`](CardsAndDiceTable::pointer).
//!
//! DRAIN THE EVENTS EVERY UPDATE. By default the queue of steps HOLDS after any step that queued
//! an event until the game has taken them ([`CardsAndDiceTable::hold_steps_until_events_taken`]),
//! so a game that reacts to an event acts at the same point in the queue at any frame step, speed
//! or with reduced motion. A table nobody drains stalls after its first dealt card.
//!
//! Everything is readable and settable through the public API (the cards, the areas and their ids,
//! the dice and theirs, each card's visual, the generator, the settings, the queue of steps, the
//! card in flight, the running wait, the deals, the drag), so nothing stands in the way of a
//! developer's own save - mid-deal and mid-roll included. There is no save or load here.
//!
//! ```
//! use codebrix_gameengine_cardsanddice::cards::{BuiltInDecks, PlayingCardsOptions};
//! use codebrix_gameengine_cardsanddice::table::{DealOptions, TableEvent};
//! use codebrix_gameengine_cardsanddice::{CardLayout, CardsAndDiceTable, Die, RectangleF, Vector2};
//!
//! let mut table = CardsAndDiceTable::new(Some(7));
//! let deck = BuiltInDecks::playing_cards(&mut table.cards, PlayingCardsOptions::default()).unwrap();
//! let draw = table.cards.deck(deck).unwrap().draw_pile();
//! let hand = table.cards.create_pile("Hand").unwrap();
//! table.add_area(draw, RectangleF::from_ltrb(30.0, 200.0, 230.0, 530.0), CardLayout::Stack).unwrap();
//! let hand_area = table.add_area(hand, RectangleF::from_ltrb(270.0, 200.0, 1100.0, 530.0), CardLayout::Fan).unwrap();
//! table.add_die(Die::new(20).unwrap(), Vector2::new(650.0, 650.0), None).unwrap();
//! table.shuffle(draw).unwrap();
//! let deal = table.deal_round_robin(deck, &[hand_area], 5, DealOptions::default()).unwrap();
//! table.roll();
//! let mut events = Vec::new();
//! for _ in 0..600 {
//!     table.update(1.0 / 60.0).unwrap();
//!     // Drain the events EVERY update: the queue of steps holds after each event until they
//!     // are taken (the event hold), so that the game's reactions land at fixed points.
//!     events.extend(table.take_events());
//!     let _items = table.frame();
//! }
//! assert!(table.deal_sequence(deal).unwrap().is_complete());
//! assert_eq!(table.cards.pile(hand).unwrap().count(), 5);
//! assert!(events.contains(&TableEvent::AnimationsCompleted));
//! ```

mod area;
mod deal;
mod events;
mod frame;
mod input;
mod steps;

#[cfg(test)]
mod hardening_tests;
#[cfg(test)]
mod tests;

pub use area::{AreaId, CardPredicate, DieId, TableArea, TableDie};
pub use deal::{
    DealAnimation, DealOptions, DealSequence, DealSequenceId, DealStyle, DealToOptions,
};
pub use events::{DieRollResult, SoundRequest, TableEvent, TableSound};
pub use frame::{
    ArtworkFitMode, DrawContent, DrawRole, DrawSource, TableDrawItem, TableFrame, TableStyle,
};
pub use input::{CardSelectionMode, DragInfo, PointerOptions};
pub use steps::{FlightInfo, QueuedStep, StepWait, MAX_FINISHED_DEAL_SEQUENCES};

use crate::cards::{CardId, CardWorld, DeckId, PileId};
use crate::catalog::die_shape_key;
use crate::dice::Die;
use crate::error::{CardsError, CardsResult};
use crate::geometry::{RectangleExt, RectangleF, SizeF, Vector2, VectorExt};
use crate::layout::{arrange, CardLayout, CardPose, OccupiedDropRule};
use crate::random::{CardsRandom, SeededRandom};
use std::collections::{BTreeMap, BTreeSet, HashSet, VecDeque};

/// The length of the shuffle animation in REAL seconds: the measured length of the bundled
/// shuffle sound (.NET `ShuffleDurationSeconds`). The table's speed does not change it, so sound
/// and motion end together.
pub const SHUFFLE_DURATION_SECONDS: f64 = 3.063492;
/// The length of a flip, in seconds before the table's speed applies (.NET .3).
pub const FLIP_SECONDS: f64 = 0.3;
/// The seconds left of a flip when the other side starts to show (half way, .NET .15).
pub const FLIP_FACE_SWITCH_SECONDS: f64 = 0.15;
/// The length of a die's tumble, in seconds before the table's speed applies (.NET 1.0).
pub const ROLL_SECONDS: f64 = 1.0;
/// How fast cards ease towards their places: the fraction left after `t` seconds is
/// `exp(-14 t)` (.NET 14).
pub const SMOOTHING_RATE: f64 = 14.0;
/// How far a selected card is drawn above its place, in table units (.NET 14).
pub const SELECTED_LIFT: f32 = 14.0;
/// How far the pointer must move from the press, in table units, before a press becomes a drag
/// (.NET 4).
pub const DRAG_THRESHOLD: f32 = 4.0;
/// The default drawing size of a die, in table units (.NET 100).
pub const DEFAULT_DIE_SIZE: f32 = 100.0;
/// The most cards a shuffle animation shows (.NET 16).
pub const SHUFFLE_SHOWN_CARDS: usize = 16;
/// The volume of the table's sounds (.NET .5).
pub const SOUND_VOLUME: f32 = 0.5;

/// The most events kept waiting for [`CardsAndDiceTable::take_events`]: beyond it the OLDEST are
/// dropped (counted by [`CardsAndDiceTable::events_dropped`]). A game drains them every update.
pub const MAX_PENDING_EVENTS: usize = 4096;
/// The most sound requests kept waiting for [`CardsAndDiceTable::take_sound_requests`] (the oldest
/// are dropped beyond it).
pub const MAX_PENDING_SOUNDS: usize = 256;
/// The most artwork requests kept waiting for [`CardsAndDiceTable::take_artwork_requests`] (the
/// oldest are dropped beyond it; a renderer that never takes them misses nothing it needs: the
/// frame names every key it draws).
pub const MAX_PENDING_ARTWORK_REQUESTS: usize = 4096;

const SETTLED_DISTANCE_SQUARED: f32 = 0.25;
const SETTLED_ANGLE: f32 = 0.1;

/// Where one card is drawn now and where it is going (.NET's private `Visual`, made readable and
/// settable).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CardVisual {
    /// Where it is drawn now (its centre).
    pub position: Vector2,
    /// Where its layout puts it.
    pub target: Vector2,
    /// The size it is drawn at.
    pub size: SizeF,
    /// The rotation it is drawn at, degrees clockwise.
    pub angle: f32,
    /// The rotation its layout and the card's own rotation give.
    pub target_angle: f32,
    /// Whether the face (true) or the back is drawn now (it changes half way through a flip).
    pub face_shown: bool,
    /// The seconds left of a flip (0 when not flipping).
    pub flip_left: f64,
}

impl CardVisual {
    /// Whether it has reached its place and rotation and is not flipping.
    pub fn is_settled(&self) -> bool {
        self.flip_left <= 0.0
            && self.position.distance_squared(self.target) <= SETTLED_DISTANCE_SQUARED
            && (self.angle - self.target_angle).abs() <= SETTLED_ANGLE
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct DragState {
    pub(crate) card: CardId,
    pub(crate) grab: Vector2,
    pub(crate) press: Vector2,
    pub(crate) moved: bool,
}

/// Animated cards and dice: browser-free state and a time-stepped animation model. See the
/// [module documentation](self).
pub struct CardsAndDiceTable {
    /// Every card, pile and deck on (and off) the table. Change piles freely between frames: the
    /// table follows (cards that changed area glide to their new places).
    pub cards: CardWorld,
    /// The generator for dice and for [`shuffle`](CardsAndDiceTable::shuffle) (.NET
    /// `Random`). Readable and settable. Animation never draws from it.
    pub random: SeededRandom,
    /// Completes every motion at once, without changing any result (.NET `ReducedMotion`).
    pub reduced_motion: bool,
    /// Whether the table asks for sounds ([`take_sound_requests`](CardsAndDiceTable::take_sound_requests)).
    /// Default false (opt-in, as .NET).
    pub sound_enabled: bool,
    /// Whether cards can be dragged; clicks and inspection still work. Default true.
    pub drag_enabled: bool,
    /// The built-in click selection. Default [`CardSelectionMode::None`].
    pub selection_mode: CardSelectionMode,
    /// Colours and sizes of the table's own drawing (area frames, shadows, highlights, dice
    /// labels). Not in .NET (fixed there).
    pub style: TableStyle,
    /// The font the renderer draws dice labels with (a font key of the game's; the web engine
    /// has no system font). `None` leaves labels to the renderer's choice. Not in .NET.
    pub label_font: Option<String>,
    /// THE EVENT HOLD (default true): after any queued step that queued an event
    /// ([`TableEvent::CardDealt`], [`TableEvent::StepReached`], the [`TableEvent::DiceRolled`] of a
    /// queued roll), the queue of steps STANDS STILL until the game has taken the events
    /// ([`take_events`](CardsAndDiceTable::take_events)). So a game that REACTS to an event (rolls,
    /// deals, shuffles in answer to it) always acts at the same point in the queue - at any frame
    /// step, any speed and with reduced motion - and a seeded game replays identically. A game
    /// that never drains its events stalls the queue: DRAIN THE EVENTS EVERY UPDATE. Set it false
    /// for a game that only watches the events (then the queue runs on without waiting). Not in
    /// .NET (its events are callbacks that run inside the update).
    pub hold_steps_until_events_taken: bool,
    pub(crate) animation_speed: f32,
    pub(crate) input_enabled: bool,
    pub(crate) areas: Vec<TableArea>,
    pub(crate) next_area: u32,
    pub(crate) dice: Vec<TableDie>,
    pub(crate) next_die: u32,
    pub(crate) visuals: BTreeMap<CardId, CardVisual>,
    pub(crate) can_select: Option<CardPredicate>,
    pub(crate) can_drag: Option<CardPredicate>,
    pub(crate) events: Vec<TableEvent>,
    pub(crate) event_serial: u64,
    pub(crate) events_dropped: u64,
    pub(crate) events_hold: bool,
    pub(crate) sounds: Vec<SoundRequest>,
    pub(crate) artwork_requests: Vec<String>,
    pub(crate) artwork_requested: HashSet<String>,
    pub(crate) steps: VecDeque<QueuedStep>,
    pub(crate) flight: Option<steps::Flight>,
    pub(crate) step_pause: f64,
    pub(crate) step_wait: Option<steps::StepWait>,
    pub(crate) sequences: Vec<DealSequence>,
    pub(crate) next_sequence: u32,
    pub(crate) drag: Option<DragState>,
    pub(crate) pointer: Option<Vector2>,
    pub(crate) drop_highlight: Option<AreaId>,
    pub(crate) was_busy: bool,
}

impl std::fmt::Debug for CardsAndDiceTable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CardsAndDiceTable")
            .field("areas", &self.areas)
            .field("dice", &self.dice)
            .field("visuals", &self.visuals.len())
            .field("steps", &self.steps)
            .field("animation_speed", &self.animation_speed)
            .field("reduced_motion", &self.reduced_motion)
            .finish()
    }
}

impl Default for CardsAndDiceTable {
    fn default() -> CardsAndDiceTable {
        CardsAndDiceTable::new(None)
    }
}

impl CardsAndDiceTable {
    /// An empty table with its own empty [`CardWorld`]; `seed` seeds its generator (`None`
    /// makes one up: the game then does not replay).
    pub fn new(seed: Option<u64>) -> CardsAndDiceTable {
        CardsAndDiceTable::with_cards(CardWorld::new(), seed)
    }

    /// An empty table over an existing world of cards.
    pub fn with_cards(cards: CardWorld, seed: Option<u64>) -> CardsAndDiceTable {
        CardsAndDiceTable {
            cards,
            random: SeededRandom::from_seed(seed),
            reduced_motion: false,
            sound_enabled: false,
            drag_enabled: true,
            selection_mode: CardSelectionMode::None,
            style: TableStyle::default(),
            label_font: None,
            hold_steps_until_events_taken: true,
            animation_speed: 1.0,
            input_enabled: true,
            areas: Vec::new(),
            next_area: 0,
            dice: Vec::new(),
            next_die: 0,
            visuals: BTreeMap::new(),
            can_select: None,
            can_drag: None,
            events: Vec::new(),
            event_serial: 0,
            events_dropped: 0,
            events_hold: false,
            sounds: Vec::new(),
            artwork_requests: Vec::new(),
            artwork_requested: HashSet::new(),
            steps: VecDeque::new(),
            flight: None,
            step_pause: 0.0,
            step_wait: None,
            sequences: Vec::new(),
            next_sequence: 0,
            drag: None,
            pointer: None,
            drop_highlight: None,
            was_busy: false,
        }
    }

    // ----- settings -----

    /// The table's pace: a positive multiplier of every motion except the shuffle (which keeps
    /// to its sound). Default 1 (.NET `AnimationSpeed`).
    pub fn animation_speed(&self) -> f32 {
        self.animation_speed
    }

    /// Sets the pace. Refused unless finite and positive.
    pub fn set_animation_speed(&mut self, speed: f32) -> CardsResult<()> {
        if !speed.is_finite() || speed <= 0.0 {
            return Err(CardsError::invalid(
                "the animation speed must be finite and positive",
            ));
        }

        self.animation_speed = speed;
        Ok(())
    }

    /// Whether pointer input is handled. Default true (.NET `InputEnabled`).
    pub fn input_enabled(&self) -> bool {
        self.input_enabled
    }

    /// Turns pointer input on or off (off for a modal inspector, say). Turning it off cancels a
    /// drag.
    pub fn set_input_enabled(&mut self, enabled: bool) {
        self.input_enabled = enabled;
        if !enabled {
            self.cancel_drag();
        }
    }

    /// Sets (or clears) the game's rule for which cards the built-in selection may select
    /// (.NET `CanSelect`).
    pub fn set_can_select(&mut self, rule: Option<CardPredicate>) {
        self.can_select = rule;
    }

    /// Sets (or clears) the game's rule for which cards may be dragged (.NET `CanDrag`;
    /// `drag_enabled` is the master switch).
    pub fn set_can_drag(&mut self, rule: Option<CardPredicate>) {
        self.can_drag = rule;
    }

    // ----- areas and dice -----

    /// Shows a pile in an area; every card snaps to its place (.NET `AddArea`). Refused when the
    /// pile is unknown or already has an area, or the bounds are not finite and positive.
    pub fn add_area(
        &mut self,
        pile: PileId,
        bounds: RectangleF,
        layout: CardLayout,
    ) -> CardsResult<AreaId> {
        self.cards.pile_ref(pile)?;
        if !bounds.is_valid_area() {
            return Err(CardsError::invalid(
                "area bounds must be finite with a positive width and height",
            ));
        }

        if self.areas.iter().any(|a| a.pile == pile) {
            return Err(CardsError::state("this pile already has an area"));
        }

        let id = AreaId(self.next_area);
        self.next_area += 1;
        self.areas.push(TableArea::new(id, pile, bounds, layout));
        self.synchronize(true);
        Ok(id)
    }

    /// Stops showing an area (its pile and cards are unchanged; pending deals to it are
    /// cancelled). Not in .NET.
    pub fn remove_area(&mut self, area: AreaId) -> CardsResult<()> {
        let index = self.area_index(area)?;
        let involved = self.flight.as_ref().is_some_and(|f| f.destination == area)
            || self
                .steps
                .iter()
                .any(|s| matches!(s, QueuedStep::Deal { destination, .. } if *destination == area));
        if involved {
            self.cancel_deals();
        }

        if self.drop_highlight == Some(area) {
            self.drop_highlight = None;
        }

        self.areas.remove(index);
        self.synchronize(false);
        if let Some(drag) = self.drag {
            if !self.visuals.contains_key(&drag.card) {
                self.cancel_drag();
            }
        }

        Ok(())
    }

    /// An area.
    pub fn area(&self, area: AreaId) -> Option<&TableArea> {
        self.areas.iter().find(|a| a.id == area)
    }

    /// An area, to change its layout, size, rules or manual poses.
    pub fn area_mut(&mut self, area: AreaId) -> Option<&mut TableArea> {
        self.areas.iter_mut().find(|a| a.id == area)
    }

    /// Every area, in the order added (also the drawing order).
    pub fn areas(&self) -> &[TableArea] {
        &self.areas
    }

    /// The area showing a pile.
    pub fn area_for_pile(&self, pile: PileId) -> Option<&TableArea> {
        self.areas.iter().find(|a| a.pile == pile)
    }

    /// Puts a die on the table at a centre, `size` table units across (`None` = 100) (.NET
    /// `AddDie`). Refused for a size or centre that is not finite, or a size not positive.
    pub fn add_die(&mut self, die: Die, center: Vector2, size: Option<f32>) -> CardsResult<DieId> {
        let size = size.unwrap_or(DEFAULT_DIE_SIZE);
        if !size.is_finite() || size <= 0.0 || !center.is_finite() {
            return Err(CardsError::invalid(
                "a die needs a finite centre and a positive size",
            ));
        }

        let id = DieId(self.next_die);
        self.next_die += 1;
        self.request_die_artwork(&die);
        self.dice.push(TableDie {
            id,
            size,
            roll_left: 0.0,
            die,
            center,
        });
        Ok(id)
    }

    /// Takes a die off the table and returns it. Not in .NET.
    pub fn remove_die(&mut self, die: DieId) -> CardsResult<Die> {
        let index = self.die_index(die)?;
        Ok(self.dice.remove(index).die)
    }

    /// A die on the table.
    pub fn die(&self, die: DieId) -> Option<&TableDie> {
        self.dice.iter().find(|d| d.id == die)
    }

    /// A die on the table, to move it, resize it, hold it or set its result.
    pub fn die_mut(&mut self, die: DieId) -> Option<&mut TableDie> {
        self.dice.iter_mut().find(|d| d.id == die)
    }

    /// Every die, in the order added.
    pub fn dice(&self) -> &[TableDie] {
        &self.dice
    }

    /// A card's visual (only cards in an area have one).
    pub fn card_visual(&self, card: CardId) -> Option<&CardVisual> {
        self.visuals.get(&card)
    }

    /// A card's visual, to move it or set its flip (the table keeps easing it to its place).
    pub fn card_visual_mut(&mut self, card: CardId) -> Option<&mut CardVisual> {
        self.visuals.get_mut(&card)
    }

    /// Clears every area, die, visual, queued step and drag; the cards and piles stay as they are
    /// (.NET `Clear`). Pending deals end cancelled.
    pub fn clear(&mut self) {
        self.cancel_steps();
        self.cancel_drag();
        self.areas.clear();
        self.dice.clear();
        self.visuals.clear();
        self.was_busy = false;
        self.events_hold = false;
    }

    /// The id the next area gets.
    pub fn next_area_id(&self) -> AreaId {
        AreaId(self.next_area)
    }

    /// Sets the id the next area gets (for a developer's own restore: set it before each
    /// [`add_area`](CardsAndDiceTable::add_area) to give areas their saved ids). Refused when an
    /// area has that id or a higher one (ids are never reused).
    pub fn set_next_area_id(&mut self, id: AreaId) -> CardsResult<()> {
        if self.areas.iter().any(|a| a.id >= id) {
            return Err(CardsError::invalid("an area has this id or a higher one"));
        }

        self.next_area = id.0;
        Ok(())
    }

    /// The id the next die gets.
    pub fn next_die_id(&self) -> DieId {
        DieId(self.next_die)
    }

    /// Sets the id the next die gets (for a developer's own restore, as
    /// [`set_next_area_id`](CardsAndDiceTable::set_next_area_id)). Refused when a die has that id
    /// or a higher one.
    pub fn set_next_die_id(&mut self, id: DieId) -> CardsResult<()> {
        if self.dice.iter().any(|d| d.id >= id) {
            return Err(CardsError::invalid("a die has this id or a higher one"));
        }

        self.next_die = id.0;
        Ok(())
    }

    /// Whether a [`TableEvent::AnimationsCompleted`] is due when everything settles (a busy spell
    /// is under way).
    pub fn is_completion_pending(&self) -> bool {
        self.was_busy
    }

    /// Sets whether a [`TableEvent::AnimationsCompleted`] is due when everything settles (for a
    /// developer's own restore).
    pub fn set_completion_pending(&mut self, pending: bool) {
        self.was_busy = pending;
    }

    // ----- logical actions, animated -----

    /// Shuffles a pile with the table's generator, then animates a riffle when the pile has an
    /// area and more than one card (.NET `Shuffle`). Returns the order applied (always `Some`).
    ///
    /// A shuffle is NEVER refused, not even while that pile's riffle still runs (.NET ignores
    /// that call): the pile is shuffled again at once and the running riffle carries on to its end
    /// (it shows the pile's real cards, so it finishes on the new top card). So what the generator
    /// draws depends only on the calls made - never on the time between them, the frame step or
    /// reduced motion - and a seeded game replays identically.
    pub fn shuffle(&mut self, pile: PileId) -> CardsResult<Option<Vec<usize>>> {
        let len = self.cards.pile_ref(pile)?.count();
        let order = self.random.shuffle_order(len);
        self.apply_shuffle(pile, order).map(Some)
    }

    /// [`shuffle`](CardsAndDiceTable::shuffle) with another generator.
    pub fn shuffle_with(
        &mut self,
        pile: PileId,
        random: &mut dyn CardsRandom,
    ) -> CardsResult<Option<Vec<usize>>> {
        let len = self.cards.pile_ref(pile)?.count();
        let order = random.shuffle_order(len);
        self.apply_shuffle(pile, order).map(Some)
    }

    /// Shows a shuffle whose order was decided elsewhere (a rules engine's): the pile takes
    /// `order` (entry `k` = the index of the card that goes to position `k`) and the riffle plays
    /// (a running riffle carries on, as for [`shuffle`](CardsAndDiceTable::shuffle)). Returns true.
    /// Refused when `order` is not a permutation of the pile. Not in .NET.
    pub fn shuffle_to_order(&mut self, pile: PileId, order: &[usize]) -> CardsResult<bool> {
        self.cards.pile_ref(pile)?;
        self.apply_shuffle(pile, order.to_vec())?;
        Ok(true)
    }

    pub(crate) fn apply_shuffle(
        &mut self,
        pile: PileId,
        order: Vec<usize>,
    ) -> CardsResult<Vec<usize>> {
        self.cards.apply_pile_order(pile, &order)?;
        let cards = self.cards.pile_ref(pile)?.cards().to_vec();
        self.request_card_artwork(&cards);
        let reduced = self.reduced_motion;
        let already = self.areas.iter().any(TableArea::is_shuffling);
        if let Some(area) = self.areas.iter_mut().find(|a| a.pile == pile) {
            if cards.len() > 1 {
                // A riffle already running carries on (it stays with its sound); a new one starts.
                if reduced {
                    area.shuffle_left = 0.0;
                } else if area.shuffle_left <= 0.0 {
                    area.shuffle_left = SHUFFLE_DURATION_SECONDS;
                }

                self.cancel_drag();
                self.was_busy |= !reduced;
                if !reduced && !already {
                    self.play(TableSound::CardShuffle);
                }
            }
        }

        Ok(order)
    }

    /// Deals up to `count` cards from a deck into a pile at once: they all fly together and
    /// flip face up on arrival when `face_up` (.NET `Deal`). For a dealer's one-by-one cadence,
    /// use [`deal_to`](CardsAndDiceTable::deal_to) / [`deal_round_robin`](CardsAndDiceTable::deal_round_robin).
    pub fn deal(
        &mut self,
        deck: DeckId,
        hand: PileId,
        count: usize,
        face_up: bool,
    ) -> CardsResult<Vec<CardId>> {
        let draw = self.cards.deck_ref(deck)?.draw_pile();
        let upcoming = self.cards.pile_ref(draw)?.peek_many(count).to_vec();
        self.request_card_artwork(&upcoming);
        self.synchronize(false);
        let dealt = self.cards.deal_from_deck(deck, count, hand, false)?;
        self.synchronize(false);
        if face_up {
            for &card in &dealt {
                self.flip(card, Some(true))?;
            }
        }

        if !dealt.is_empty() {
            self.play(TableSound::CardSlide);
        }

        self.note_busy();
        Ok(dealt)
    }

    /// Turns a card over (to `face_up`, or to the other side with `None`) with a centred flip,
    /// independent of its rotation (.NET `Flip`). The logical facing changes at once; the drawn
    /// side changes half way.
    pub fn flip(&mut self, card: CardId, face_up: Option<bool>) -> CardsResult<()> {
        let c = self.cards.card_ref(card)?;
        let target = face_up.unwrap_or(!c.face_up);
        if target == c.face_up {
            return Ok(());
        }

        let key = if target {
            c.definition().face.clone()
        } else {
            c.definition().back.clone()
        };
        self.request_artwork(key);
        self.cards.card_mut(card).expect("checked").face_up = target;
        let reduced = self.reduced_motion;
        if let Some(v) = self.visuals.get_mut(&card) {
            v.flip_left = if reduced { 0.0 } else { FLIP_SECONDS };
            if reduced {
                v.face_shown = target;
            }
        }

        self.note_busy();
        self.play(TableSound::CardPlace);
        Ok(())
    }

    /// Turns a card by `degrees` clockwise, keeping its face (.NET `Rotate`, 180 there by
    /// default). The rotation is kept within (-360, 360).
    pub fn rotate(&mut self, card: CardId, degrees: f32) -> CardsResult<()> {
        if !degrees.is_finite() {
            return Err(CardsError::invalid("degrees must be finite"));
        }

        let c = self
            .cards
            .card_mut(card)
            .ok_or_else(|| CardsError::not_found(format!("card {}", card.0)))?;
        c.rotation = (c.rotation + degrees) % 360.0;
        self.synchronize(false);
        self.note_busy();
        Ok(())
    }

    /// Rolls every die on the table that is not held, with the table's generator, and starts
    /// their tumble (.NET `Roll`). The faces are decided now; a [`TableEvent::DiceRolled`] is
    /// queued with them.
    pub fn roll(&mut self) -> Vec<DieRollResult> {
        let reduced = self.reduced_motion;
        let mut results = Vec::new();
        for d in self.dice.iter_mut().filter(|d| !d.die.held) {
            let face_index = d.die.roll(&mut self.random);
            d.roll_left = if reduced { 0.0 } else { ROLL_SECONDS };
            results.push(DieRollResult {
                die: d.id,
                face_index,
                value: d.die.faces()[face_index].value,
            });
        }

        self.finish_roll(results)
    }

    /// Rolls one die - even when held - with the table's generator, and starts its tumble. Not in
    /// .NET.
    pub fn roll_die(&mut self, die: DieId) -> CardsResult<DieRollResult> {
        let index = self.die_index(die)?;
        let reduced = self.reduced_motion;
        let d = &mut self.dice[index];
        let face_index = d.die.roll(&mut self.random);
        d.roll_left = if reduced { 0.0 } else { ROLL_SECONDS };
        let result = DieRollResult {
            die,
            face_index,
            value: d.die.faces()[face_index].value,
        };
        self.finish_roll(vec![result]);
        Ok(result)
    }

    /// Shows a roll decided elsewhere: each listed die tumbles and lands on the given face index
    /// (held or not: the caller decides), and no random number is drawn ("force a face", as the
    /// desktop game makes its dice land on the rules engine's values). Refused, with nothing
    /// changed, when a die is unknown or a face index is out of range. Not in .NET.
    pub fn roll_to(&mut self, results: &[(DieId, usize)]) -> CardsResult<Vec<DieRollResult>> {
        for &(die, face) in results {
            let d = &self.dice[self.die_index(die)?];
            if face >= d.die.face_count() {
                return Err(CardsError::invalid(format!(
                    "face {face} of a die with {} faces",
                    d.die.face_count()
                )));
            }
        }

        let reduced = self.reduced_motion;
        let mut out = Vec::new();
        for &(die, face) in results {
            let index = self.die_index(die)?;
            let d = &mut self.dice[index];
            d.die.set_result_index(Some(face))?;
            d.roll_left = if reduced { 0.0 } else { ROLL_SECONDS };
            out.push(DieRollResult {
                die,
                face_index: face,
                value: d.die.faces()[face].value,
            });
        }

        Ok(self.finish_roll(out))
    }

    fn finish_roll(&mut self, results: Vec<DieRollResult>) -> Vec<DieRollResult> {
        self.note_busy();
        if !results.is_empty() {
            self.play(TableSound::DiceShake);
        }

        self.push_event(TableEvent::DiceRolled(results.clone()));
        results
    }

    /// Moves every card of the `sources` piles to the bottom of an area's pile (keeping their
    /// order); they glide there, and turn to `face_up` when it is given. Returns the cards moved.
    /// Refused, with nothing moved, when the area or a pile is unknown. Not in .NET (its
    /// `Collect`, animated).
    pub fn gather(
        &mut self,
        target: AreaId,
        sources: &[PileId],
        face_up: Option<bool>,
    ) -> CardsResult<Vec<CardId>> {
        let target_pile = self
            .area(target)
            .ok_or_else(|| CardsError::not_found(format!("area {}", target.0)))?
            .pile;
        for &s in sources {
            self.cards.pile_ref(s)?;
        }

        let mut moved = Vec::new();
        for &s in sources {
            if s != target_pile {
                moved.extend(self.cards.collect(target_pile, s)?);
            }
        }

        self.synchronize(false);
        if let Some(face_up) = face_up {
            for &card in &moved {
                self.flip(card, Some(face_up))?;
            }
        }

        if !moved.is_empty() {
            self.play(TableSound::CardSlide);
        }

        self.note_busy();
        Ok(moved)
    }

    /// Returns all of a deck's cards to its draw pile, face down, unselected and unrotated
    /// ([`CardWorld::reset_deck`] without the shuffle), animated: they glide home and face-up cards
    /// flip over. Returns the deck's cards. Not in .NET.
    pub fn gather_deck(&mut self, deck: DeckId) -> CardsResult<Vec<CardId>> {
        let cards = self.cards.deck_ref(deck)?.cards().to_vec();
        let was_up: Vec<CardId> = cards
            .iter()
            .copied()
            .filter(|&c| self.cards.card(c).is_some_and(|c| c.face_up))
            .collect();
        self.cards.reset_deck(deck, false)?;
        self.synchronize(false);
        let reduced = self.reduced_motion;
        for card in was_up {
            if let Some(v) = self.visuals.get_mut(&card) {
                v.flip_left = if reduced { 0.0 } else { FLIP_SECONDS };
                if reduced {
                    v.face_shown = false;
                }
            }
        }

        self.play(TableSound::CardSlide);
        self.note_busy();
        Ok(cards)
    }

    /// Puts a card into an area's pile at once, bypassing drop rules (a scripted move), and - in a
    /// [`CardLayout::Manual`] area - at `pose` when one is given; the card glides there from where
    /// it was drawn (free placement). Refused for a pose in any other layout or a pose that is not
    /// finite. Not in .NET (there a drop or `DealTo` places a card).
    pub fn place_card(
        &mut self,
        card: CardId,
        area: AreaId,
        pose: Option<CardPose>,
    ) -> CardsResult<()> {
        self.cards.card_ref(card)?;
        let index = self.area_index(area)?;
        if let Some(p) = pose {
            if self.areas[index].layout != CardLayout::Manual || !p.is_finite() {
                return Err(CardsError::invalid(
                    "an explicit pose needs a Manual area and finite coordinates",
                ));
            }
        }

        let a = &self.areas[index];
        let (pile, on_top) = (a.pile, a.layout == CardLayout::Stack);
        if self.cards.card_ref(card)?.pile() != Some(pile) {
            self.cards.add_to_pile(card, pile, on_top)?;
        }

        if let Some(p) = pose {
            self.areas[index].manual_poses.insert(card, p);
        }

        self.synchronize(false);
        self.note_busy();
        Ok(())
    }

    /// Tries to drop a card into an area, applying every acceptance rule before anything moves
    /// (.NET `TryDrop`): the area must accept drops and its rule allow the card; dropping into the
    /// card's own pile succeeds without a move; an occupied single-card area follows its
    /// [`OccupiedDropRule`]. A stack takes the card on top, other layouts at the end. Queues
    /// [`TableEvent::CardDropped`] on a move.
    pub fn try_drop(&mut self, card: CardId, target: AreaId) -> CardsResult<bool> {
        let card_pile = self.cards.card_ref(card)?.pile();
        let index = self.area_index(target)?;
        let area = &self.areas[index];
        if !area.accepts_drops || !area.allows(&self.cards, card) {
            return Ok(false);
        }

        if card_pile == Some(area.pile) {
            return Ok(true);
        }

        let occupant = if area.single_card {
            self.cards.pile_ref(area.pile)?.peek()
        } else {
            None
        };
        if let Some(occupant) = occupant {
            match area.occupied_rule {
                OccupiedDropRule::Reject => return Ok(false),
                OccupiedDropRule::Swap => {
                    let Some(source_pile) = card_pile else {
                        return Ok(false);
                    };

                    if let Some(source) = self.area_for_pile(source_pile) {
                        if !source.accepts_drops || !source.allows(&self.cards, occupant) {
                            return Ok(false);
                        }
                    }

                    self.cards.add_to_pile(occupant, source_pile, false)?;
                }
                OccupiedDropRule::Displace => {
                    let Some(displacement) = area.displacement_pile else {
                        return Ok(false);
                    };

                    if displacement == area.pile || self.cards.pile(displacement).is_none() {
                        return Ok(false);
                    }

                    self.cards.add_to_pile(occupant, displacement, false)?;
                }
                OccupiedDropRule::Stack => {}
            }
        }

        let area = &self.areas[index];
        let (pile, on_top) = (area.pile, area.layout == CardLayout::Stack);
        self.cards.add_to_pile(card, pile, on_top)?;
        self.push_event(TableEvent::CardDropped { card, area: target });
        self.play(TableSound::CardPlace);
        self.synchronize(false);
        Ok(true)
    }

    // ----- time -----

    /// Advances the table by `seconds` of pause-safe time (.NET `Update`): shuffles in real
    /// seconds, everything else at the table's speed; the queue of steps runs; cards ease to their
    /// places. Queues [`TableEvent::AnimationsCompleted`] when everything settles. Refused for a
    /// negative or not-finite time.
    pub fn update(&mut self, seconds: f64) -> CardsResult<()> {
        if !seconds.is_finite() || seconds < 0.0 {
            return Err(CardsError::invalid(
                "update seconds must be finite and not negative",
            ));
        }

        self.synchronize(false);
        // A flight whose card the game moved (or whose area went) ends now, whatever else runs.
        if self.flight_is_stale() {
            self.cancel_deals();
        }

        let reduced = self.reduced_motion;
        let speed = self.animation_speed as f64;
        let dt = seconds * speed;
        let shuffle_wait = self
            .areas
            .iter()
            .map(|a| a.shuffle_left)
            .fold(0.0, f64::max);
        for a in &mut self.areas {
            a.shuffle_left = if reduced {
                0.0
            } else {
                (a.shuffle_left - seconds).max(0.0)
            };
        }

        let mut landed = 0;
        for d in &mut self.dice {
            let rolling = d.roll_left > 0.0;
            d.roll_left = if reduced {
                0.0
            } else {
                (d.roll_left - dt).max(0.0)
            };
            if rolling && d.roll_left == 0.0 {
                landed += 1;
            }
        }

        for _ in 0..landed {
            self.play(TableSound::DieThrow);
        }

        if reduced || !self.areas.iter().any(TableArea::is_shuffling) {
            self.advance_steps((seconds - shuffle_wait).max(0.0) * speed);
        }

        let flight_card = self.flight.as_ref().map(|f| f.card);
        let drag_card = self.drag.map(|d| d.card);
        let k = (1.0 - (-dt * SMOOTHING_RATE).exp()) as f32;
        for (&id, v) in self.visuals.iter_mut() {
            if Some(id) == flight_card {
                continue;
            }

            if Some(id) != drag_card {
                v.position = if reduced {
                    v.target
                } else {
                    v.position.lerp(v.target, k)
                };
                if v.position.distance_squared(v.target) < SETTLED_DISTANCE_SQUARED {
                    v.position = v.target;
                }
            }

            v.angle = if reduced {
                v.target_angle
            } else {
                v.angle + (v.target_angle - v.angle) * k
            };
            v.flip_left = if reduced {
                0.0
            } else {
                (v.flip_left - dt).max(0.0)
            };
            if v.flip_left <= FLIP_FACE_SWITCH_SECONDS {
                if let Some(card) = self.cards.card(id) {
                    v.face_shown = card.face_up;
                }
            }
        }

        let busy = self.is_animating();
        if self.was_busy && !busy {
            self.was_busy = false;
            self.push_event(TableEvent::AnimationsCompleted);
        } else {
            self.was_busy = busy;
        }

        Ok(())
    }

    /// Completes every motion and every queued step at once, without changing any result (.NET
    /// `CompleteAnimations`). It runs THROUGH the
    /// event hold ([`hold_steps_until_events_taken`](CardsAndDiceTable::hold_steps_until_events_taken)):
    /// the events of every step pile up, in order, for [`take_events`](CardsAndDiceTable::take_events),
    /// and the game cannot react between them.
    pub fn complete_animations(&mut self) {
        let reduced = self.reduced_motion;
        self.reduced_motion = true;
        loop {
            self.update(0.0).expect("zero seconds is valid");
            if !self.events_hold {
                break;
            }

            self.events_hold = false;
        }

        self.reduced_motion = reduced;
    }

    /// Whether anything moves, flips, shuffles, rolls or waits in the queue (.NET `IsAnimating`).
    pub fn is_animating(&self) -> bool {
        self.flight.is_some()
            || !self.steps.is_empty()
            || self.step_wait.is_some()
            || self.areas.iter().any(TableArea::is_shuffling)
            || self.dice.iter().any(TableDie::is_rolling)
            || self.visuals.values().any(|v| {
                v.flip_left > 0.0
                    || v.position.distance_squared(v.target) > SETTLED_DISTANCE_SQUARED
                    || (v.angle - v.target_angle).abs() > SETTLED_ANGLE
            })
    }

    // ----- queues -----

    /// Takes the events queued since the last call, oldest first, and lets the queue of steps go
    /// on if it was holding for them (THE EVENT HOLD, see
    /// [`hold_steps_until_events_taken`](CardsAndDiceTable::hold_steps_until_events_taken)). Call it
    /// every update. At most [`MAX_PENDING_EVENTS`] wait; beyond that the oldest are dropped.
    pub fn take_events(&mut self) -> Vec<TableEvent> {
        self.events_hold = false;
        std::mem::take(&mut self.events)
    }

    /// The events waiting for [`take_events`](CardsAndDiceTable::take_events), without taking
    /// them (the hold stays).
    pub fn pending_events(&self) -> &[TableEvent] {
        &self.events
    }

    /// How many events were dropped because more than [`MAX_PENDING_EVENTS`] waited.
    pub fn events_dropped(&self) -> u64 {
        self.events_dropped
    }

    /// Whether the queue of steps is holding until the game takes the events.
    pub fn is_holding_for_events(&self) -> bool {
        self.events_hold
    }

    /// Sets whether the queue of steps is holding for the events (for a developer's own restore).
    pub fn set_holding_for_events(&mut self, holding: bool) {
        self.events_hold = holding;
    }

    /// Takes the sounds asked for since the last call (only while `sound_enabled`; at most
    /// [`MAX_PENDING_SOUNDS`] wait).
    pub fn take_sound_requests(&mut self) -> Vec<SoundRequest> {
        std::mem::take(&mut self.sounds)
    }

    /// Takes the artwork keys the table is about to show (both sides of cards about to be
    /// shuffled or dealt, a flip's new side, a new die's faces), without repeats, so the renderer
    /// can draw them before they are needed (.NET prepares them inside those calls). Not in .NET.
    pub fn take_artwork_requests(&mut self) -> Vec<String> {
        self.artwork_requested.clear();
        std::mem::take(&mut self.artwork_requests)
    }

    /// Both artwork keys of each card (back, then face), without repeats - for
    /// [`crate::artwork::ArtworkCache::prepare`] (.NET `BeginPrepareCards` takes cards).
    pub fn artwork_keys_for_cards(&self, cards: &[CardId]) -> Vec<String> {
        let mut keys: Vec<String> = Vec::new();
        for &c in cards {
            if let Some(card) = self.cards.card(c) {
                for key in [&card.definition().back, &card.definition().face] {
                    if !keys.contains(key) {
                        keys.push(key.clone());
                    }
                }
            }
        }

        keys
    }

    // ----- inner helpers -----

    pub(crate) fn area_index(&self, area: AreaId) -> CardsResult<usize> {
        self.areas
            .iter()
            .position(|a| a.id == area)
            .ok_or_else(|| CardsError::not_found(format!("area {}", area.0)))
    }

    pub(crate) fn die_index(&self, die: DieId) -> CardsResult<usize> {
        self.dice
            .iter()
            .position(|d| d.id == die)
            .ok_or_else(|| CardsError::not_found(format!("die {}", die.0)))
    }

    pub(crate) fn note_busy(&mut self) {
        self.was_busy |= self.is_animating();
    }

    pub(crate) fn play(&mut self, sound: TableSound) {
        if self.sound_enabled {
            if self.sounds.len() >= MAX_PENDING_SOUNDS {
                self.sounds.remove(0);
            }

            self.sounds.push(SoundRequest {
                sound,
                volume: SOUND_VOLUME,
            });
        }
    }

    /// Queues an event (the oldest goes when [`MAX_PENDING_EVENTS`] wait) and counts it, so that
    /// the queue of steps can see that a step queued one.
    pub(crate) fn push_event(&mut self, event: TableEvent) {
        if self.events.len() >= MAX_PENDING_EVENTS {
            self.events.remove(0);
            self.events_dropped += 1;
        }

        self.events.push(event);
        self.event_serial += 1;
    }

    pub(crate) fn request_artwork(&mut self, key: String) {
        if self.artwork_requested.contains(&key) {
            return;
        }

        if self.artwork_requests.len() >= MAX_PENDING_ARTWORK_REQUESTS {
            let oldest = self.artwork_requests.remove(0);
            self.artwork_requested.remove(&oldest);
        }

        self.artwork_requested.insert(key.clone());
        self.artwork_requests.push(key);
    }

    pub(crate) fn request_card_artwork(&mut self, cards: &[CardId]) {
        for key in self.artwork_keys_for_cards(cards) {
            self.request_artwork(key);
        }
    }

    fn request_die_artwork(&mut self, die: &Die) {
        if !die.has_pips() {
            self.request_artwork(die_shape_key(die.face_count()));
        }

        for face in die.faces() {
            if let Some(art) = &face.artwork {
                self.request_artwork(art.clone());
            }
        }
    }

    /// Brings every visual in line with the piles: new visuals for cards that arrived in an area
    /// (at their place), new targets for all, and none for cards in no area.
    pub(crate) fn synchronize(&mut self, snap: bool) {
        let mut present = BTreeSet::new();
        for area in &self.areas {
            let Some(pile) = self.cards.pile(area.pile) else {
                continue;
            };

            let poses =
                arrange(area.layout, pile.count(), area.bounds, area.card_size).unwrap_or_default();
            for (i, &card_id) in pile.cards().iter().enumerate() {
                let Some(card) = self.cards.card(card_id) else {
                    continue;
                };

                present.insert(card_id);
                let mut pose = poses.get(i).copied().unwrap_or_default();
                if area.layout == CardLayout::Manual {
                    if let Some(manual) = area.manual_poses.get(&card_id) {
                        pose = *manual;
                    }
                }

                let target_angle = pose.rotation + card.rotation;
                let v = self.visuals.entry(card_id).or_insert(CardVisual {
                    position: pose.center,
                    target: pose.center,
                    size: area.card_size,
                    angle: target_angle,
                    target_angle,
                    face_shown: card.face_up,
                    flip_left: 0.0,
                });
                v.target = pose.center;
                v.size = area.card_size;
                v.target_angle = target_angle;
                if snap {
                    v.position = v.target;
                }
            }
        }

        self.visuals.retain(|id, _| present.contains(id));
    }

    /// The pose a card has in its area's layout now (its target), if it is in an area.
    pub fn card_target_pose(&self, card: CardId) -> Option<CardPose> {
        self.visuals
            .get(&card)
            .map(|v| CardPose::new(v.target, v.target_angle))
    }
}

pub(crate) fn smoothstep(value: f64) -> f32 {
    let t = value.clamp(0.0, 1.0) as f32;
    t * t * (3.0 - 2.0 * t)
}

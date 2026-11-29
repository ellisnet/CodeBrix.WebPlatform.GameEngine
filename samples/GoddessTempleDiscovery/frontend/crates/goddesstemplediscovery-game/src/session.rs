//! One game on the table (the desktop game's `TableSession`): owns the rules engine and lays its state out on the
//! CardsAndDice table. Every rules card is one table card of a deck per rules deck (the rules card is the card's
//! data); every engine event becomes a queued table step (a deal, a flip, a roll, a gather), drained one step at a
//! time. The session never decides a rule: actions go through [`TableSession::apply`] to the engine, and only the
//! events that come back move cards.
//!
//! DICE: the engine rolls. The table's three traditional dice then tumble to the engine's values through the table's
//! `roll_to` (a roll decided elsewhere: no random number drawn) - the desktop forces each die's face with a random
//! source that can only answer that face (`FixedFaceRandom`, kept here as [`FixedFaceRandom`] for the same use).
//!
//! HANDS: only the current team's hand and specialist shelf are on the table (a Fan and a Row); the other teams'
//! cards wait in piles with no area and change places when a turn starts.
//!
//! The table itself is not owned here: in the browser the CardsAndDice attachment owns it (it draws it and feeds it
//! the pointer), so every call takes it.

use std::collections::{BTreeSet, HashMap};

use codebrix_gameengine_cardsanddice::cards::DeckOptions;
use codebrix_gameengine_cardsanddice::random::CardsRandom;
use codebrix_gameengine_cardsanddice::table::{AreaId, DealAnimation, DealStyle, DealToOptions, DieId, TableEvent};
use codebrix_gameengine_cardsanddice::{CardDefinition, CardId, CardLayout, CardsAndDiceTable, DeckId, Die, PileId, SizeF};
use goddesstemplediscovery_rules::cards::{DiscoveryCard, FavorCard, SeasonCard, SpecialistCard, TabletCard};
use goddesstemplediscovery_rules::engine::{game_rules, ApplyResult, CardCatalog, CatalogSnapshot, GameAction, GameEngine, GameEvent, IllegalAction, Report};

use crate::cards::{role_key, slot_dig_number, slot_label_for, SlotLabel};
use crate::composer::{face_key, favor_face_key, specialist_face_key};
use crate::layout::{self, TableLayout};
use crate::queue::{PresentationQueue, STEPS_PER_UPDATE};

/// The card back of every deck: the CardsAndDice celestial back.
pub const CELESTIAL_BACK: &str = "backs/celestial.svg";

/// The rules card behind a table card (its data).
#[derive(Debug, Clone, PartialEq)]
pub enum RulesCard {
    /// A discovery of the Site deck.
    Discovery(DiscoveryCard),
    /// A tablet.
    Tablet(TabletCard),
    /// A specialist of the Expedition deck.
    Specialist(SpecialistCard),
    /// A favor of the Goddess.
    Favor(FavorCard),
}

/// A random source that always answers one face index (the desktop's `FixedFaceRandom`): a die rolled with it lands
/// on that face. The table's own `roll_to` does the same without a source; this is kept for a die rolled by hand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FixedFaceRandom {
    index: usize,
}

impl FixedFaceRandom {
    /// The source of one face index.
    pub fn new(index: usize) -> FixedFaceRandom {
        FixedFaceRandom { index }
    }

    /// What a draw below `max` answers: the index, or the last value below `max`.
    pub fn next_below(&self, max: usize) -> usize {
        if max == 0 {
            0
        } else {
            self.index.min(max - 1)
        }
    }
}

impl CardsRandom for FixedFaceRandom {
    fn next_u64(&mut self) -> u64 {
        self.index as u64
    }

    fn next_below(&mut self, bound: usize) -> usize {
        FixedFaceRandom::next_below(self, bound)
    }
}

/// The name of an event's kind, as the desktop names its event types.
pub fn event_kind(event: &GameEvent) -> &'static str {
    match event {
        GameEvent::SeasonStarted { .. } => "SeasonStarted",
        GameEvent::TurnStarted { .. } => "TurnStarted",
        GameEvent::DiceRolled { .. } => "DiceRolled",
        GameEvent::DieRerolled { .. } => "DieRerolled",
        GameEvent::SiteExcavated { .. } => "SiteExcavated",
        GameEvent::SiteRefilled { .. } => "SiteRefilled",
        GameEvent::SpecialistRecruited { .. } => "SpecialistRecruited",
        GameEvent::ExpeditionRefilled { .. } => "ExpeditionRefilled",
        GameEvent::TabletDrawn { .. } => "TabletDrawn",
        GameEvent::TabletSpent { .. } => "TabletSpent",
        GameEvent::Surveyed { .. } => "Surveyed",
        GameEvent::ReportPublished { .. } => "ReportPublished",
        GameEvent::FavorDrawn { .. } => "FavorDrawn",
        GameEvent::WorkerGained { .. } => "WorkerGained",
        GameEvent::WorkersSpent { .. } => "WorkersSpent",
        GameEvent::HandLimitDiscard { .. } => "HandLimitDiscard",
        GameEvent::TurnEnded { .. } => "TurnEnded",
        GameEvent::GameEnded { .. } => "GameEnded",
        GameEvent::JournalEntryAdded { .. } => "JournalEntryAdded",
    }
}

/// One table step.
#[derive(Debug, Clone, PartialEq)]
enum Move {
    DealSite { slot: usize, id: String },
    DealSpecialist { slot: usize, card: SpecialistCard },
    Season(SeasonCard),
    Turn(String),
    Roll(Vec<i32>),
    Reroll { index: usize, value: i32 },
    Flip { slot: usize, id: String },
    ToHand { team: String, id: String },
    RefillSite { slot: usize, id: Option<String> },
    Recruit { team: String, slot: usize, card: SpecialistCard },
    RefillExpedition { slot: usize, card: Option<SpecialistCard> },
    Tablet { team: String, id: String },
    SortHand,
    SpendTablet { id: String },
    Survey { removed: String },
    SurveyDeal { slot: usize, added: String },
    Report { team: String, report: Report },
    Favor { id: String },
    FavorAway { id: String },
    Discard { id: String },
    TurnEnded,
    Nothing,
}

#[derive(Debug, Clone, PartialEq)]
struct Step {
    action: Move,
    event: Option<GameEvent>,
}

/// One game on the table.
pub struct TableSession {
    engine: GameEngine,
    queue: PresentationQueue<Step>,
    layout: TableLayout,
    site_deck: DeckId,
    tablet_deck: DeckId,
    expedition_deck: DeckId,
    favor_deck: DeckId,
    cards_by_id: HashMap<String, CardId>,
    specialist_cards: Vec<CardId>,
    hand_stash: HashMap<String, PileId>,
    shelf_stash: HashMap<String, PileId>,
    reports: HashMap<String, AreaId>,
    out: PileId,
    site_slots: Vec<AreaId>,
    expedition_slots: Vec<AreaId>,
    dice: Vec<DieId>,
    tell: AreaId,
    tablet_area: AreaId,
    expedition_deck_area: AreaId,
    favor_deck_area: AreaId,
    favor_show: AreaId,
    favor_discard: AreaId,
    hand: AreaId,
    shelf: AreaId,
    translated: BTreeSet<&'static str>,
    banner_season: Option<SeasonCard>,
    displayed_team: Option<String>,
    dice_in_play: usize,
    presented: Vec<GameEvent>,
    table_events: Vec<TableEvent>,
    started: bool,
}

impl std::fmt::Debug for TableSession {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TableSession").field("displayed_team", &self.displayed_team).field("pending", &self.queue.pending()).finish_non_exhaustive()
    }
}

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

impl TableSession {
    /// The session of a freshly created game on a table: builds the decks, the areas and the dice (the table is
    /// cleared first). `catalog` is the content the engine was dealt from (`None`: the game's own). Call
    /// [`start`](Self::start) next.
    pub fn new(engine: GameEngine, table: &mut CardsAndDiceTable, catalog: Option<&dyn CardCatalog>, width: f32) -> Result<TableSession, String> {
        let own;
        let catalog: &dyn CardCatalog = match catalog {
            Some(c) => c,
            None => {
                own = CatalogSnapshot::from_catalog();
                &own
            }
        };
        table.clear();
        table.set_input_enabled(true);
        table.drag_enabled = false;
        table.selection_mode = codebrix_gameengine_cardsanddice::table::CardSelectionMode::None;

        let state = engine.state();
        // The decks: every card of the catalog the engine was dealt from (the cards already on the table are added in
        // case a caller passed a narrower catalog).
        let mut discoveries: Vec<DiscoveryCard> = Vec::new();
        for c in state.site_row().iter().flatten().chain(state.teams().iter().flat_map(|t| t.hand().iter())).chain(catalog.discoveries().iter()) {
            if !discoveries.iter().any(|d| d.id == c.id) {
                discoveries.push(c.clone());
            }
        }
        let mut tablets: Vec<TabletCard> = Vec::new();
        for c in state.teams().iter().flat_map(|t| t.tablets().iter()).chain(catalog.tablets().iter()) {
            if !tablets.iter().any(|d| d.id == c.id) {
                tablets.push(c.clone());
            }
        }
        let specialists: Vec<SpecialistCard> = catalog.specialists().to_vec();
        let mut favors: Vec<FavorCard> = Vec::new();
        for c in catalog.favors() {
            if !favors.iter().any(|d| d.id == c.id) {
                favors.push(c.clone());
            }
        }

        let world = &mut table.cards;
        let deck = |world: &mut codebrix_gameengine_cardsanddice::CardWorld, name: &str, defs: Vec<CardDefinition>| {
            world.create_deck(defs, DeckOptions { name: name.to_string(), copies: 1, seed: Some(1) }).map_err(err)
        };
        let def = |key: String, name: &str, face: String, data: RulesCard| -> Result<CardDefinition, String> {
            Ok(CardDefinition::new(key, name, face).map_err(err)?.with_back(CELESTIAL_BACK).with_data(data))
        };
        let site_deck = deck(world, "Site deck", discoveries.iter().map(|d| def(d.id.clone(), &d.title, face_key(&d.id), RulesCard::Discovery(d.clone()))).collect::<Result<_, _>>()?)?;
        let tablet_deck = deck(world, "Tablet deck", tablets.iter().map(|t| def(t.id.clone(), &t.title, face_key(&t.id), RulesCard::Tablet(t.clone()))).collect::<Result<_, _>>()?)?;
        let expedition_deck = deck(
            world,
            "Expedition deck",
            specialists.iter().map(|s| def(format!("specialist-{}", role_key(s.role)), &s.title, specialist_face_key(s.role), RulesCard::Specialist(s.clone()))).collect::<Result<_, _>>()?,
        )?;
        let favor_deck = deck(world, "Favor deck", favors.iter().map(|f| def(f.id.clone(), &f.title, favor_face_key(f), RulesCard::Favor(f.clone()))).collect::<Result<_, _>>()?)?;

        let mut cards_by_id = HashMap::new();
        for d in [site_deck, tablet_deck, favor_deck] {
            for &c in world.deck(d).map(|d| d.cards()).unwrap_or(&[]) {
                if let Some(card) = world.card(c) {
                    cards_by_id.insert(card.definition().key.clone(), c);
                }
            }
        }
        let specialist_cards = world.deck(expedition_deck).map(|d| d.cards().to_vec()).unwrap_or_default();
        let out = world.create_pile("Out of the game").map_err(err)?;

        let draw = |table: &CardsAndDiceTable, d: DeckId| table.cards.deck(d).map(|d| d.draw_pile()).ok_or_else(|| "no deck".to_string());
        let discard = |table: &CardsAndDiceTable, d: DeckId| table.cards.deck(d).map(|d| d.discard_pile()).ok_or_else(|| "no deck".to_string());
        fn add(table: &mut CardsAndDiceTable, pile: PileId, layout: CardLayout, size: SizeF) -> Result<AreaId, String> {
            let area = table.add_area(pile, TableLayout::point(codebrix_gameengine_cardsanddice::Vector2::new(0.0, 0.0)), layout).map_err(err)?;
            let a = table.area_mut(area).ok_or("no area")?;
            a.set_card_size(size).map_err(err)?;
            a.accepts_drops = false;
            Ok(area)
        }
        let site_draw = draw(table, site_deck)?;
        let tell = add(table, site_draw, CardLayout::Stack, layout::SITE_CARD)?;
        let tablet_draw = draw(table, tablet_deck)?;
        let tablet_area = add(table, tablet_draw, CardLayout::Stack, layout::TABLET_DECK_CARD)?;
        let expedition_draw = draw(table, expedition_deck)?;
        let expedition_deck_area = add(table, expedition_draw, CardLayout::Stack, layout::EXPEDITION_CARD)?;
        let favor_draw = draw(table, favor_deck)?;
        let favor_deck_area = add(table, favor_draw, CardLayout::Stack, layout::SMALL_CARD)?;
        let show_pile = table.cards.create_pile("Favor shown").map_err(err)?;
        let favor_show = add(table, show_pile, CardLayout::Stack, layout::SHOWCASE_CARD)?;
        let favor_discard_pile = discard(table, favor_deck)?;
        let favor_discard = add(table, favor_discard_pile, CardLayout::Stack, layout::SMALL_CARD)?;
        let mut site_slots = Vec::new();
        for slot in 0..game_rules::SITE_ROW_SIZE {
            let pile = table.cards.create_pile(format!("Site {}", slot + 1)).map_err(err)?;
            let area = add(table, pile, CardLayout::Stack, layout::SITE_CARD)?;
            table.area_mut(area).ok_or("no area")?.single_card = true;
            site_slots.push(area);
        }
        let mut expedition_slots = Vec::new();
        for slot in 0..game_rules::EXPEDITION_ROW_SIZE {
            let pile = table.cards.create_pile(format!("Expedition {}", slot + 1)).map_err(err)?;
            let area = add(table, pile, CardLayout::Stack, layout::EXPEDITION_CARD)?;
            table.area_mut(area).ok_or("no area")?.single_card = true;
            expedition_slots.push(area);
        }
        let hand_pile = table.cards.create_pile("Hand").map_err(err)?;
        let hand = add(table, hand_pile, CardLayout::Fan, layout::HAND_CARD)?;
        let shelf_pile = table.cards.create_pile("Specialists").map_err(err)?;
        let shelf = add(table, shelf_pile, CardLayout::Row, layout::SMALL_CARD)?;
        let mut reports = HashMap::new();
        let mut hand_stash = HashMap::new();
        let mut shelf_stash = HashMap::new();
        for team in state.teams() {
            let pile = table.cards.create_pile(format!("{} reports", team.name())).map_err(err)?;
            reports.insert(team.name().to_string(), add(table, pile, CardLayout::Stack, layout::SMALL_CARD)?);
            hand_stash.insert(team.name().to_string(), table.cards.create_pile(format!("{} hand", team.name())).map_err(err)?);
            shelf_stash.insert(team.name().to_string(), table.cards.create_pile(format!("{} specialists", team.name())).map_err(err)?);
        }
        let mut dice = Vec::new();
        for _ in 0..3 {
            dice.push(table.add_die(Die::traditional(), layout::DIE_PARKED, Some(layout::DIE_SIZE)).map_err(err)?);
        }

        let session = TableSession {
            engine,
            queue: PresentationQueue::new(),
            layout: TableLayout::new(width),
            site_deck,
            tablet_deck,
            expedition_deck,
            favor_deck,
            cards_by_id,
            specialist_cards,
            hand_stash,
            shelf_stash,
            reports,
            out,
            site_slots,
            expedition_slots,
            dice,
            tell,
            tablet_area,
            expedition_deck_area,
            favor_deck_area,
            favor_show,
            favor_discard,
            hand,
            shelf,
            translated: BTreeSet::new(),
            banner_season: None,
            displayed_team: None,
            dice_in_play: 0,
            presented: Vec::new(),
            table_events: Vec::new(),
            started: false,
        };
        session.place_areas(table);
        session.place_dice(table, 0);
        Ok(session)
    }

    /// The game.
    pub fn engine(&self) -> &GameEngine {
        &self.engine
    }

    /// Where everything sits.
    pub fn layout(&self) -> TableLayout {
        self.layout
    }

    /// The season shown on the banner (it changes when the SeasonStarted step plays).
    pub fn banner_season(&self) -> Option<&SeasonCard> {
        self.banner_season.as_ref()
    }

    /// The team whose hand and shelf are on the table.
    pub fn displayed_team(&self) -> Option<&str> {
        self.displayed_team.as_deref()
    }

    /// How many dice are on the table (0 before a roll, 2, or 3 with a Favor's extra die).
    pub fn dice_in_play(&self) -> usize {
        self.dice_in_play
    }

    /// The table's three dice (the third is parked off the table unless a Favor gave an extra die).
    pub fn dice(&self) -> &[DieId] {
        &self.dice
    }

    /// The Site Row slot areas.
    pub fn site_slots(&self) -> &[AreaId] {
        &self.site_slots
    }

    /// The Expedition Row slot areas.
    pub fn expedition_slots(&self) -> &[AreaId] {
        &self.expedition_slots
    }

    /// The current team's hand area (a Fan).
    pub fn hand_area(&self) -> AreaId {
        self.hand
    }

    /// The current team's specialist shelf area (a Row).
    pub fn shelf_area(&self) -> AreaId {
        self.shelf
    }

    /// The Tell's area.
    pub fn tell_area(&self) -> AreaId {
        self.tell
    }

    /// The report stack area of a team.
    pub fn report_area(&self, team: &str) -> Option<AreaId> {
        self.reports.get(team).copied()
    }

    /// The names of every engine event kind this session has translated into table steps.
    pub fn translated_event_kinds(&self) -> &BTreeSet<&'static str> {
        &self.translated
    }

    /// True while presentation steps are waiting or the table is animating.
    pub fn is_busy(&self, table: &CardsAndDiceTable) -> bool {
        !self.queue.is_idle() || table.is_animating()
    }

    /// The pending presentation steps.
    pub fn pending_steps(&self) -> usize {
        self.queue.pending()
    }

    /// The events whose presentation step has started since the last call, in order.
    pub fn take_presented(&mut self) -> Vec<GameEvent> {
        std::mem::take(&mut self.presented)
    }

    /// The table's own events the session took while it drained the table (clicks, inspections), for the game.
    pub fn take_table_events(&mut self) -> Vec<TableEvent> {
        std::mem::take(&mut self.table_events)
    }

    /// The label under each Site Row slot, from the engine's Site Row (`None` for an empty slot).
    pub fn slot_labels(&self) -> Vec<Option<SlotLabel>> {
        (0..game_rules::SITE_ROW_SIZE).map(|slot| self.engine.state().site_row()[slot].as_ref().map(|c| slot_label_for(c, slot_dig_number(&self.engine, slot)))).collect()
    }

    /// The rules card behind a table card.
    pub fn rules_card(table: &CardsAndDiceTable, card: CardId) -> Option<RulesCard> {
        table.cards.card(card)?.definition().data_as::<RulesCard>().cloned()
    }

    fn pile_of(table: &CardsAndDiceTable, area: AreaId) -> Option<PileId> {
        table.area(area).map(|a| a.pile())
    }

    /// The Site Row slot a table card lies in.
    pub fn site_slot_of(&self, table: &CardsAndDiceTable, card: CardId) -> Option<usize> {
        let pile = table.cards.card(card)?.pile()?;
        self.site_slots.iter().position(|a| Self::pile_of(table, *a) == Some(pile))
    }

    /// The Expedition Row slot a table card lies in.
    pub fn expedition_slot_of(&self, table: &CardsAndDiceTable, card: CardId) -> Option<usize> {
        let pile = table.cards.card(card)?.pile()?;
        self.expedition_slots.iter().position(|a| Self::pile_of(table, *a) == Some(pile))
    }

    /// Whether a table card is in the shown hand.
    pub fn is_in_hand(&self, table: &CardsAndDiceTable, card: CardId) -> bool {
        table.cards.card(card).and_then(|c| c.pile()) == Self::pile_of(table, self.hand)
    }

    /// The table card of a discovery, tablet or favor id.
    pub fn card_of(&self, id: &str) -> Option<CardId> {
        self.cards_by_id.get(id).copied()
    }

    /// The index of a table die in the engine's dice, when it is in play.
    pub fn die_index_of(&self, die: DieId) -> Option<usize> {
        self.dice.iter().position(|d| *d == die).filter(|i| *i < self.dice_in_play)
    }

    /// Lays the start of the game out: the starting Tablets into the teams' hands, the Site Row dealt face-down from
    /// the Tell, the Expedition Row dealt face-up, then the events the engine raised while it set up (the first
    /// Season card, the first turn).
    pub fn start(&mut self, table: &mut CardsAndDiceTable) -> Result<(), String> {
        if self.started {
            return Err("The session has already started.".to_string());
        }
        self.started = true;
        let teams: Vec<(String, Vec<String>)> = self.engine.state().teams().iter().map(|t| (t.name().to_string(), t.tablets().iter().map(|c| c.id.clone()).collect())).collect();
        for (team, tablets) in teams {
            for id in tablets {
                if let Some(card) = self.card_of(&id) {
                    if let Some(c) = table.cards.card_mut(card) {
                        c.face_up = true;
                    }
                    let stash = self.stash(table, &team);
                    let _ = table.cards.add_to_pile(card, stash, false);
                }
            }
        }
        let site: Vec<(usize, String)> = self.engine.state().site_row().iter().enumerate().filter_map(|(i, c)| c.as_ref().map(|c| (i, c.id.clone()))).collect();
        for (slot, id) in site {
            self.queue.enqueue(format!("deal site {slot}"), Step { action: Move::DealSite { slot, id }, event: None }, 0.0);
        }
        let row: Vec<(usize, SpecialistCard)> = self.engine.state().expedition_row().iter().enumerate().filter_map(|(i, c)| c.as_ref().map(|c| (i, c.clone()))).collect();
        for (slot, card) in row {
            self.queue.enqueue(format!("deal specialist {slot}"), Step { action: Move::DealSpecialist { slot, card }, event: None }, 0.0);
        }
        let initial: Vec<GameEvent> = self.engine.state().events().to_vec();
        self.engine.clear_events();
        let initial: Vec<GameEvent> = initial.into_iter().filter(|e| !matches!(e, GameEvent::TabletDrawn { .. })).collect();
        self.translate(table, &initial);
        Ok(())
    }

    /// Applies one action to the engine and queues the table animation of every event it raised.
    pub fn apply(&mut self, table: &CardsAndDiceTable, action: GameAction) -> Result<ApplyResult, IllegalAction> {
        let result = self.engine.apply(action)?;
        self.engine.clear_events();
        self.translate(table, &result.events);
        Ok(result)
    }

    /// Advances the presentation queue by `seconds` (call it after the table's own update, once a frame). The table's
    /// events are drained here every update (the table holds its queue of steps until they are taken) and kept for
    /// the game ([`take_table_events`](Self::take_table_events)).
    pub fn update_queue(&mut self, table: &mut CardsAndDiceTable, seconds: f64) {
        self.table_events.extend(table.take_events());
        self.queue.tick(seconds.max(0.0));
        for _ in 0..STEPS_PER_UPDATE {
            let busy = table.is_animating();
            match self.queue.next_ready(busy) {
                Some(step) => self.begin(table, step),
                None => break,
            }
            self.table_events.extend(table.take_events());
        }
    }

    /// Advances the table and the queue by `seconds` (headless use: in the browser the attachment updates the table).
    pub fn update(&mut self, table: &mut CardsAndDiceTable, seconds: f64) {
        self.table_events.extend(table.take_events());
        let _ = table.update(seconds.max(0.0));
        self.update_queue(table, seconds);
    }

    /// Plays every queued step to the end at once (tests, and reduced motion), within `max_seconds` of table time.
    pub fn settle(&mut self, table: &mut CardsAndDiceTable, max_seconds: f64) {
        let mut t = 0.0;
        while t < max_seconds && self.is_busy(table) {
            table.complete_animations();
            self.update(table, 0.05);
            t += 0.05;
        }
    }

    /// Moves every area to a new table width.
    pub fn relayout(&mut self, table: &mut CardsAndDiceTable, width: f32) {
        self.layout = TableLayout::new(width);
        self.place_areas(table);
        self.place_dice(table, self.dice_in_play);
    }

    fn set_bounds(table: &mut CardsAndDiceTable, area: AreaId, bounds: codebrix_gameengine_cardsanddice::RectangleF) {
        if let Some(a) = table.area_mut(area) {
            let _ = a.set_bounds(bounds);
        }
    }

    fn place_areas(&self, table: &mut CardsAndDiceTable) {
        let l = self.layout;
        Self::set_bounds(table, self.tell, TableLayout::point(l.tell_centre()));
        Self::set_bounds(table, self.tablet_area, TableLayout::point(l.tablet_deck_centre()));
        Self::set_bounds(table, self.expedition_deck_area, TableLayout::point(codebrix_gameengine_cardsanddice::Vector2::new(l.width + 160.0, l.expedition_centre(3).y)));
        Self::set_bounds(table, self.favor_deck_area, TableLayout::point(l.favor_deck_centre()));
        Self::set_bounds(table, self.favor_discard, TableLayout::point(l.favor_discard_centre()));
        Self::set_bounds(table, self.favor_show, TableLayout::point(l.showcase_centre()));
        for (slot, a) in self.site_slots.iter().enumerate() {
            Self::set_bounds(table, *a, TableLayout::point(l.site_slot_centre(slot)));
        }
        for (slot, a) in self.expedition_slots.iter().enumerate() {
            Self::set_bounds(table, *a, TableLayout::point(l.expedition_centre(slot)));
        }
        Self::set_bounds(table, self.hand, l.hand_bounds().to_rectangle());
        Self::set_bounds(table, self.shelf, l.shelf_bounds().to_rectangle());
        let teams = self.engine.state().teams();
        for (i, t) in teams.iter().enumerate() {
            if let Some(a) = self.reports.get(t.name()) {
                Self::set_bounds(table, *a, TableLayout::point(l.report_centre(i, teams.len())));
            }
        }
    }

    fn place_dice(&self, table: &mut CardsAndDiceTable, count: usize) {
        for (i, d) in self.dice.iter().enumerate() {
            if let Some(die) = table.die_mut(*d) {
                die.center = if i < count { self.layout.die_centre(i, count) } else { layout::DIE_PARKED };
            }
        }
    }

    fn stash(&mut self, table: &mut CardsAndDiceTable, team: &str) -> PileId {
        if let Some(p) = self.hand_stash.get(team) {
            return *p;
        }
        let p = table.cards.create_pile(format!("{team} hand")).unwrap_or(self.out);
        self.hand_stash.insert(team.to_string(), p);
        p
    }

    fn shelf_stash(&mut self, table: &mut CardsAndDiceTable, team: &str) -> PileId {
        if let Some(p) = self.shelf_stash.get(team) {
            return *p;
        }
        let p = table.cards.create_pile(format!("{team} specialists")).unwrap_or(self.out);
        self.shelf_stash.insert(team.to_string(), p);
        p
    }

    fn hand_pile_of(&mut self, table: &mut CardsAndDiceTable, team: &str) -> PileId {
        if self.displayed_team.as_deref() == Some(team) {
            Self::pile_of(table, self.hand).unwrap_or(self.out)
        } else {
            self.stash(table, team)
        }
    }

    fn shelf_pile_of(&mut self, table: &mut CardsAndDiceTable, team: &str) -> PileId {
        if self.displayed_team.as_deref() == Some(team) {
            Self::pile_of(table, self.shelf).unwrap_or(self.out)
        } else {
            self.shelf_stash(table, team)
        }
    }

    fn draw_pile(table: &CardsAndDiceTable, deck: DeckId) -> Option<PileId> {
        table.cards.deck(deck).map(|d| d.draw_pile())
    }

    /// A copy of a specialist that is in one of `piles` (equal copies are interchangeable), else any copy.
    fn find_specialist(&self, table: &CardsAndDiceTable, card: &SpecialistCard, piles: &[Option<PileId>]) -> Option<CardId> {
        let is = |c: &CardId| matches!(Self::rules_card(table, *c), Some(RulesCard::Specialist(s)) if &s == card);
        for pile in piles.iter().flatten() {
            if let Some(found) = table.cards.pile(*pile).and_then(|p| p.cards().iter().copied().find(|c| is(c))) {
                return Some(found);
            }
        }
        self.specialist_cards.iter().copied().find(|c| is(c))
    }

    /// Deals one particular card: it is brought to the top of its deck's draw pile first, because the table deals the
    /// top.
    fn deal_from(table: &mut CardsAndDiceTable, deck: DeckId, card: CardId, destination: AreaId, face_up: bool, animation: Option<DealAnimation>) {
        let Some(draw) = Self::draw_pile(table, deck) else { return };
        if table.cards.card(card).and_then(|c| c.pile()) != Some(draw) {
            if let Some(c) = table.cards.card_mut(card) {
                c.face_up = false;
            }
        }
        let _ = table.cards.add_to_pile(card, draw, true);
        let _ = table.deal_to(deck, destination, DealToOptions { pose: None, face_up, animation: animation.unwrap_or_default() });
    }

    fn hold(table: &CardsAndDiceTable, seconds: f64) -> f64 {
        if table.reduced_motion {
            0.0
        } else {
            seconds / (table.animation_speed() as f64).max(0.25)
        }
    }

    fn push(&mut self, name: String, action: Move, event: Option<GameEvent>, hold: f64) {
        self.queue.enqueue(name, Step { action, event }, hold);
    }

    fn translate(&mut self, table: &CardsAndDiceTable, events: &[GameEvent]) {
        for e in events {
            self.translated.insert(event_kind(e));
            let ev = Some(e.clone());
            match e {
                GameEvent::SeasonStarted { season } => self.push(format!("season {}", season.year), Move::Season(season.clone()), ev, Self::hold(table, 0.6)),
                GameEvent::TurnStarted { team_name } => self.push(format!("turn {team_name}"), Move::Turn(team_name.clone()), ev, 0.0),
                GameEvent::DiceRolled { values, .. } => self.push("roll".into(), Move::Roll(values.clone()), ev, Self::hold(table, 0.2)),
                GameEvent::DieRerolled { index, value, .. } => self.push("reroll".into(), Move::Reroll { index: *index, value: *value }, ev, Self::hold(table, 0.2)),
                GameEvent::SiteExcavated { team_name, slot, card, .. } => {
                    self.push(format!("flip {}", card.id), Move::Flip { slot: *slot, id: card.id.clone() }, ev, Self::hold(table, 0.5));
                    self.push(format!("to hand {}", card.id), Move::ToHand { team: team_name.clone(), id: card.id.clone() }, None, 0.0);
                }
                GameEvent::SiteRefilled { slot, card, .. } => self.push(format!("refill site {slot}"), Move::RefillSite { slot: *slot, id: card.as_ref().map(|c| c.id.clone()) }, ev, 0.0),
                GameEvent::SpecialistRecruited { team_name, slot, card } => {
                    self.push(format!("recruit {}", card.title), Move::Recruit { team: team_name.clone(), slot: *slot, card: card.clone() }, ev, 0.0)
                }
                GameEvent::ExpeditionRefilled { slot, card, .. } => self.push(format!("refill expedition {slot}"), Move::RefillExpedition { slot: *slot, card: card.clone() }, ev, 0.0),
                GameEvent::TabletDrawn { team_name, card } => {
                    self.push(format!("tablet {}", card.id), Move::Tablet { team: team_name.clone(), id: card.id.clone() }, ev, 0.0);
                    self.push("sort hand".into(), Move::SortHand, None, 0.0);
                }
                GameEvent::TabletSpent { card, .. } => self.push(format!("spend tablet {}", card.id), Move::SpendTablet { id: card.id.clone() }, ev, 0.0),
                GameEvent::Surveyed { slot, removed, added, .. } => {
                    self.push(format!("survey {slot}"), Move::Survey { removed: removed.id.clone() }, ev, Self::hold(table, 0.2));
                    self.push(format!("survey deal {slot}"), Move::SurveyDeal { slot: *slot, added: added.id.clone() }, None, 0.0);
                }
                GameEvent::ReportPublished { team_name, report } => self.push(format!("report {}", report.title()), Move::Report { team: team_name.clone(), report: report.clone() }, ev, Self::hold(table, 0.4)),
                GameEvent::FavorDrawn { card, .. } => {
                    self.push(format!("favor {}", card.id), Move::Favor { id: card.id.clone() }, ev, Self::hold(table, 1.4));
                    self.push(format!("favor away {}", card.id), Move::FavorAway { id: card.id.clone() }, None, 0.0);
                }
                GameEvent::HandLimitDiscard { card_id, .. } => self.push(format!("discard {card_id}"), Move::Discard { id: card_id.clone() }, ev, 0.0),
                GameEvent::TurnEnded { .. } => self.push("turn ended".into(), Move::TurnEnded, ev, 0.0),
                // WorkerGained, WorkersSpent, JournalEntryAdded and GameEnded move no card: the HUD and the panes show
                // them when their step comes up.
                other => self.push(event_kind(other).to_string(), Move::Nothing, ev, 0.0),
            }
        }
    }

    fn begin(&mut self, table: &mut CardsAndDiceTable, step: Step) {
        match step.action {
            Move::DealSite { slot, id } => {
                if let Some(card) = self.card_of(&id) {
                    Self::deal_from(table, self.site_deck, card, self.site_slots[slot], false, None);
                }
            }
            Move::DealSpecialist { slot, card } => {
                let draw = Self::draw_pile(table, self.expedition_deck);
                if let Some(c) = self.find_specialist(table, &card, &[draw]) {
                    Self::deal_from(table, self.expedition_deck, c, self.expedition_slots[slot], true, None);
                }
            }
            Move::Season(season) => self.banner_season = Some(season),
            Move::Turn(team) => {
                self.show_team(table, &team);
                self.dice_in_play = 0;
                self.place_dice(table, 0);
            }
            Move::Roll(values) => self.roll_to(table, &values, None),
            Move::Reroll { index, value } => {
                let mut values = self.engine.state().dice().to_vec();
                if index < values.len() {
                    values[index] = value;
                }
                self.roll_to(table, &values, Some(index));
            }
            Move::Flip { slot, id } => {
                if let Some(card) = self.card_of(&id) {
                    if let Some(slot_pile) = Self::pile_of(table, self.site_slots[slot]) {
                        if table.cards.card(card).and_then(|c| c.pile()) != Some(slot_pile) {
                            let _ = table.cards.add_to_pile(card, slot_pile, true);
                        }
                    }
                    let _ = table.flip(card, Some(true));
                }
            }
            Move::ToHand { team, id } => {
                if let Some(card) = self.card_of(&id) {
                    let pile = self.hand_pile_of(table, &team);
                    let _ = table.cards.add_to_pile(card, pile, false);
                    self.sort_hand(table);
                }
            }
            Move::RefillSite { slot, id } => {
                let tell = Self::pile_of(table, self.tell);
                if let (Some(slot_pile), Some(tell)) = (Self::pile_of(table, self.site_slots[slot]), tell) {
                    let occupants = table.cards.pile(slot_pile).map(|p| p.cards().to_vec()).unwrap_or_default();
                    for occupant in occupants {
                        // The last season's Mask takes the place of a card that goes to the bottom of the Tell.
                        if let Some(c) = table.cards.card_mut(occupant) {
                            c.face_up = false;
                        }
                        let _ = table.cards.add_to_pile(occupant, tell, false);
                    }
                }
                if let Some(card) = id.and_then(|id| self.card_of(&id)) {
                    Self::deal_from(table, self.site_deck, card, self.site_slots[slot], false, None);
                }
            }
            Move::Recruit { team, slot, card } => {
                let piles = [Self::pile_of(table, self.expedition_slots[slot]), Self::draw_pile(table, self.expedition_deck)];
                if let Some(c) = self.find_specialist(table, &card, &piles) {
                    let shelf = self.shelf_pile_of(table, &team);
                    let _ = table.cards.add_to_pile(c, shelf, false);
                }
            }
            Move::RefillExpedition { slot, card } => {
                if let Some(card) = card {
                    let draw = Self::draw_pile(table, self.expedition_deck);
                    if let Some(c) = self.find_specialist(table, &card, &[draw]) {
                        Self::deal_from(table, self.expedition_deck, c, self.expedition_slots[slot], true, None);
                    }
                }
            }
            Move::Tablet { team, id } => {
                if let Some(card) = self.card_of(&id) {
                    if self.displayed_team.as_deref() == Some(team.as_str()) {
                        Self::deal_from(table, self.tablet_deck, card, self.hand, true, None);
                    } else {
                        if let Some(c) = table.cards.card_mut(card) {
                            c.face_up = true;
                        }
                        let stash = self.stash(table, &team);
                        let _ = table.cards.add_to_pile(card, stash, false);
                    }
                }
            }
            Move::SortHand => self.sort_hand(table),
            Move::SpendTablet { id } => {
                if let (Some(card), Some(pile)) = (self.card_of(&id), Self::draw_pile(table, self.tablet_deck)) {
                    let _ = table.flip(card, Some(false));
                    let _ = table.cards.add_to_pile(card, pile, false);
                }
            }
            Move::Survey { removed } => {
                if let (Some(card), Some(tell)) = (self.card_of(&removed), Self::pile_of(table, self.tell)) {
                    if let Some(c) = table.cards.card_mut(card) {
                        c.face_up = false;
                    }
                    let _ = table.cards.add_to_pile(card, tell, false);
                }
            }
            Move::SurveyDeal { slot, added } => {
                if let Some(card) = self.card_of(&added) {
                    Self::deal_from(table, self.site_deck, card, self.site_slots[slot], false, None);
                }
            }
            Move::Report { team, report } => {
                let stack = self.reports.get(&team).and_then(|a| Self::pile_of(table, *a)).unwrap_or(self.out);
                for d in &report.cards {
                    if let Some(card) = self.card_of(&d.id) {
                        if let Some(c) = table.cards.card_mut(card) {
                            c.face_up = true;
                        }
                        let _ = table.cards.add_to_pile(card, stack, true);
                    }
                }
                self.sort_hand(table);
            }
            Move::Favor { id } => {
                if let Some(card) = self.card_of(&id) {
                    let toss = DealAnimation { style: DealStyle::Toss, duration_seconds: 0.6, ..DealAnimation::default() };
                    Self::deal_from(table, self.favor_deck, card, self.favor_show, true, Some(toss));
                }
            }
            Move::FavorAway { id } => {
                if let (Some(card), Some(discard)) = (self.card_of(&id), Self::pile_of(table, self.favor_discard)) {
                    let _ = table.cards.add_to_pile(card, discard, true);
                }
            }
            Move::Discard { id } => {
                if let Some(card) = self.card_of(&id) {
                    if matches!(Self::rules_card(table, card), Some(RulesCard::Tablet(_))) {
                        let _ = table.flip(card, Some(false));
                        if let Some(pile) = Self::draw_pile(table, self.tablet_deck) {
                            let _ = table.cards.add_to_pile(card, pile, false);
                        }
                    } else {
                        let _ = table.cards.add_to_pile(card, self.out, false);
                    }
                }
                self.sort_hand(table);
            }
            Move::TurnEnded => {
                if let Some(hand) = Self::pile_of(table, self.hand) {
                    for c in table.cards.pile(hand).map(|p| p.cards().to_vec()).unwrap_or_default() {
                        if let Some(card) = table.cards.card_mut(c) {
                            card.selected = false;
                        }
                    }
                }
            }
            Move::Nothing => {}
        }
        if let Some(e) = step.event {
            self.presented.push(e);
        }
    }

    fn show_team(&mut self, table: &mut CardsAndDiceTable, team: &str) {
        if self.displayed_team.as_deref() == Some(team) {
            return;
        }
        let (Some(hand), Some(shelf)) = (Self::pile_of(table, self.hand), Self::pile_of(table, self.shelf)) else { return };
        if let Some(shown) = self.displayed_team.clone() {
            let stash = self.stash(table, &shown);
            let shelf_stash = self.shelf_stash(table, &shown);
            let _ = table.cards.collect(stash, hand);
            let _ = table.cards.collect(shelf_stash, shelf);
        }
        self.displayed_team = Some(team.to_string());
        let stash = self.stash(table, team);
        let shelf_stash = self.shelf_stash(table, team);
        let _ = table.cards.collect(hand, stash);
        let _ = table.cards.collect(shelf, shelf_stash);
        self.sort_hand(table);
    }

    /// Discoveries first, in the order they were excavated, then Tablets; cards the engine no longer has in the hand
    /// are left at the end (a step on its way will move them).
    fn sort_hand(&self, table: &mut CardsAndDiceTable) {
        let Some(team) = self.engine.state().teams().iter().find(|t| Some(t.name()) == self.displayed_team.as_deref()) else { return };
        let order: Vec<String> = team.hand().iter().map(|d| d.id.clone()).chain(team.tablets().iter().map(|t| t.id.clone())).collect();
        let Some(hand) = Self::pile_of(table, self.hand) else { return };
        let mut cards: Vec<CardId> = table.cards.pile(hand).map(|p| p.cards().to_vec()).unwrap_or_default();
        cards.sort_by_key(|c| {
            let key = table.cards.card(*c).map(|c| c.definition().key.clone()).unwrap_or_default();
            order.iter().position(|o| *o == key).unwrap_or(usize::MAX)
        });
        let _ = table.cards.set_pile_order(hand, &cards);
    }

    fn roll_to(&mut self, table: &mut CardsAndDiceTable, values: &[i32], only: Option<usize>) {
        let count = values.len().min(self.dice.len());
        self.dice_in_play = count;
        self.place_dice(table, count);
        let mut results = Vec::new();
        for (i, value) in values.iter().enumerate().take(count) {
            if only.is_none_or(|o| o == i) {
                if let Some(face) = table.die(self.dice[i]).and_then(|d| d.die.face_index_of_value(*value)) {
                    results.push((self.dice[i], face));
                }
            }
        }
        let _ = table.roll_to(&results);
        for d in &self.dice {
            if let Some(die) = table.die_mut(*d) {
                die.die.held = false;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use goddesstemplediscovery_rules::brains::ComputerBrain;
    use goddesstemplediscovery_rules::engine::{GameSetup, SeatKind, SeatSetup, Temperament};
    use goddesstemplediscovery_rules::random::SubtractiveRandom;
    use std::collections::HashSet;

    pub(crate) fn new_engine(seed: i32) -> GameEngine {
        let seats = vec![
            SeatSetup::new("Alpha", None, SeatKind::Computer, Temperament::Surveyor),
            SeatSetup::new("Beta", None, SeatKind::Computer, Temperament::DeepDigger),
            SeatSetup::new("Gamma", None, SeatKind::Computer, Temperament::Scholar),
            SeatSetup::new("Delta", None, SeatKind::Computer, Temperament::Surveyor),
        ];
        GameEngine::new(GameSetup { seats, turns_per_season: 1, difficulty: Default::default(), seed: Some(seed) }, None).unwrap()
    }

    fn started(seed: i32) -> (TableSession, CardsAndDiceTable) {
        let mut table = CardsAndDiceTable::new(Some(7));
        let mut session = TableSession::new(new_engine(seed), &mut table, None, layout::BASE_WIDTH).unwrap();
        session.start(&mut table).unwrap();
        session.settle(&mut table, 600.0);
        (session, table)
    }

    fn play_one_season(session: &mut TableSession, table: &mut CardsAndDiceTable, random: &mut SubtractiveRandom) -> HashSet<&'static str> {
        let mut raised = HashSet::new();
        let start = session.engine().state().season_index();
        for _ in 0..400 {
            if session.engine().state().is_game_over() || session.engine().state().season_index() != start {
                break;
            }
            let action = ComputerBrain::choose_for_current_team(session.engine(), random).unwrap();
            for e in session.apply(table, action).unwrap().events {
                raised.insert(event_kind(&e));
            }
            session.settle(table, 600.0);
        }
        raised
    }

    fn pile_ids(table: &CardsAndDiceTable, area: AreaId) -> Vec<String> {
        let pile = table.area(area).unwrap().pile();
        table.cards.pile(pile).unwrap().cards().iter().map(|c| table.cards.card(*c).unwrap().definition().key.clone()).collect()
    }

    #[test]
    fn starting_the_session_deals_the_site_row_and_the_expedition_row() {
        let (session, table) = started(2718);

        for slot in 0..game_rules::SITE_ROW_SIZE {
            let pile = table.area(session.site_slots()[slot]).unwrap().pile();
            let cards = table.cards.pile(pile).unwrap().cards().to_vec();
            assert_eq!(cards.len(), 1);
            assert_eq!(TableSession::rules_card(&table, cards[0]), session.engine().state().site_row()[slot].clone().map(RulesCard::Discovery));
            assert!(!table.cards.card(cards[0]).unwrap().face_up);
        }
        for slot in 0..game_rules::EXPEDITION_ROW_SIZE {
            let pile = table.area(session.expedition_slots()[slot]).unwrap().pile();
            let cards = table.cards.pile(pile).unwrap().cards().to_vec();
            assert_eq!(cards.len(), 1);
            assert_eq!(TableSession::rules_card(&table, cards[0]), session.engine().state().expedition_row()[slot].clone().map(RulesCard::Specialist));
            assert!(table.cards.card(cards[0]).unwrap().face_up);
        }
        assert_eq!(session.banner_season(), session.engine().state().seasons().first());
        assert_eq!(session.displayed_team(), Some(session.engine().state().current_team().name()));
    }

    #[test]
    fn a_full_season_drives_the_table_headless_and_keeps_it_in_step_with_the_engine() {
        let (mut session, mut table) = started(2718);

        let raised = play_one_season(&mut session, &mut table, &mut SubtractiveRandom::new(5));
        let frame = table.frame();

        assert_eq!(session.engine().state().season_index(), 1);
        assert!(frame.items.len() > 10);
        for slot in 0..game_rules::SITE_ROW_SIZE {
            let ids = pile_ids(&table, session.site_slots()[slot]);
            match &session.engine().state().site_row()[slot] {
                None => assert!(ids.is_empty()),
                Some(card) => assert_eq!(ids, vec![card.id.clone()]),
            }
        }
        let team = session.engine().state().current_team();
        assert_eq!(session.displayed_team(), Some(team.name()));
        let expected: Vec<String> = team.hand().iter().map(|c| c.id.clone()).chain(team.tablets().iter().map(|t| t.id.clone())).collect();
        assert_eq!(pile_ids(&table, session.hand_area()), expected);
        assert!(raised.iter().all(|k| session.translated_event_kinds().contains(k)));
    }

    #[test]
    fn the_slot_labels_match_the_engine_site_row() {
        let (session, _table) = started(99);

        let labels = session.slot_labels();

        for (slot, label) in labels.iter().enumerate() {
            let card = session.engine().state().site_row()[slot].clone().unwrap();
            let label = label.clone().unwrap();
            assert_eq!(label.layer, goddesstemplediscovery_rules::cards::depth_tiers::name(card.tier));
            assert_eq!(label.period, crate::cards::period_name(card.period));
            assert_eq!(label.dig_number, session.engine().preview_dig(slot, goddesstemplediscovery_rules::engine::DiceChoice::DieA, 0, None).needed);
            assert_eq!(label.points, card.points());
            assert_eq!(label.is_starred, card.is_starred);
        }
    }

    #[test]
    fn the_table_dice_show_the_engine_values_after_a_roll() {
        let (mut session, mut table) = started(31);

        session.apply(&table, GameAction::Roll).unwrap();
        session.settle(&mut table, 600.0);

        let values = session.engine().state().dice().to_vec();
        assert_eq!(session.dice_in_play(), values.len());
        for (i, v) in values.iter().enumerate() {
            assert_eq!(table.die(session.dice()[i]).unwrap().die.result().unwrap().value, *v);
        }
    }

    #[test]
    fn every_event_kind_of_the_engine_is_translated_over_a_whole_game() {
        let (mut session, mut table) = started(4242);
        let mut random = SubtractiveRandom::new(11);
        let mut raised = HashSet::new();

        while !session.engine().state().is_game_over() {
            raised.extend(play_one_season(&mut session, &mut table, &mut random));
        }

        assert!(raised.iter().all(|k| session.translated_event_kinds().contains(k)));
        for kind in ["SeasonStarted", "TurnStarted", "DiceRolled", "SiteExcavated", "SiteRefilled", "TurnEnded", "GameEnded", "ReportPublished", "WorkerGained", "JournalEntryAdded"] {
            assert!(session.translated_event_kinds().contains(kind), "{kind}");
        }
        assert!(!session.is_busy(&table));
    }

    #[test]
    fn the_fixed_face_random_always_answers_its_face() {
        let r = FixedFaceRandom::new(4);
        assert_eq!(r.next_below(6), 4);
        assert_eq!(r.next_below(3), 2);
    }
}

#[cfg(test)]
pub(crate) mod tests_support {
    //! A started session with a human first seat, for the other modules' tests.
    use super::*;
    use goddesstemplediscovery_rules::engine::{GameSetup, SeatKind, SeatSetup, Temperament};

    /// A human seat and a computer seat, started and settled.
    pub(crate) fn started_human(seed: i32) -> (TableSession, CardsAndDiceTable) {
        let seats = vec![SeatSetup::new("Ishtar's Own", None, SeatKind::Human, Temperament::Surveyor), SeatSetup::new("Beta", None, SeatKind::Computer, Temperament::Scholar)];
        let engine = GameEngine::new(GameSetup { seed: Some(seed), ..GameSetup::new(seats) }, None).unwrap();
        let mut table = CardsAndDiceTable::new(Some(7));
        let mut session = TableSession::new(engine, &mut table, None, layout::BASE_WIDTH).unwrap();
        session.start(&mut table).unwrap();
        session.settle(&mut table, 600.0);
        (session, table)
    }
}

//! The human player's choices in progress (the desktop game's `PlayerControls`) and the wire-service lines of the
//! ticker (its `Narrator`). The controls turn a choice into an engine action and ask the engine whether it is legal;
//! they never decide a rule themselves.

use std::collections::BTreeSet;

use goddesstemplediscovery_rules::engine::{ApplyResult, DiceChoice, GameAction, GameEngine, GameEvent, GamePhase, GameState};
use goddesstemplediscovery_rules::editions::short_title;

use crate::cards::period_name;

/// What the human player is choosing on the table this turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ControlMode {
    /// Spending dice: click a die, then a site or a specialist.
    #[default]
    Normal,
    /// Survey: the next click on a site surveys it.
    Survey,
    /// Publish: clicks in the hand pick the Discoveries of a report.
    Publish,
}

/// The human player's choices: the dice selected, the Workers and the Tablet to add to a dig, the modes.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlayerControls {
    selected_dice: BTreeSet<usize>,
    publish: Vec<String>,
    /// The mode.
    pub mode: ControlMode,
    /// The Workers to add to the next dig.
    pub workers: i32,
    /// The id of the Tablet to spend on the next dig.
    pub tablet_id: Option<String>,
    /// The Site Row slot under the pointer.
    pub hover_slot: Option<usize>,
}

fn die_value(state: &GameState, choice: DiceChoice) -> i32 {
    match choice {
        DiceChoice::DieA => state.die_a(),
        DiceChoice::DieB => state.die_b(),
        DiceChoice::Both => state.die_a() + state.die_b(),
    }
}

impl PlayerControls {
    /// No choices.
    pub fn new() -> PlayerControls {
        PlayerControls::default()
    }

    /// The engine indices of the selected dice.
    pub fn selected_dice(&self) -> &BTreeSet<usize> {
        &self.selected_dice
    }

    /// The ids of the Discoveries picked for a report, in the order picked.
    pub fn publish_selection(&self) -> &[String] {
        &self.publish
    }

    /// Clears every choice (a new turn).
    pub fn reset(&mut self) {
        *self = PlayerControls::default();
    }

    /// Selects or deselects a kept, unspent die; true when the selection changed.
    pub fn toggle_die(&mut self, engine: &GameEngine, die_index: usize) -> bool {
        if Self::choice_of(engine, die_index).is_none() {
            return false;
        }
        if !self.selected_dice.remove(&die_index) {
            self.selected_dice.insert(die_index);
        }
        true
    }

    /// Drops what the engine has spent from the choices.
    pub fn prune(&mut self, engine: &GameEngine) {
        self.selected_dice.retain(|i| Self::choice_of(engine, *i).is_some());
        let team = engine.state().current_team();
        if self.tablet_id.as_ref().is_some_and(|id| team.tablets().iter().all(|t| &t.id != id)) {
            self.tablet_id = None;
        }
        self.workers = self.workers.clamp(0, team.workers());
        self.publish.retain(|id| team.hand().iter().any(|c| &c.id == id));
    }

    /// The dice choice of the selection: Die A, Die B, both, or `None`.
    pub fn choice(&self, engine: &GameEngine) -> Option<DiceChoice> {
        let mut choices: Vec<DiceChoice> = self.selected_dice.iter().filter_map(|i| Self::choice_of(engine, *i)).collect();
        choices.dedup();
        match choices.len() {
            1 => Some(choices[0]),
            2 => Some(DiceChoice::Both),
            _ => None,
        }
    }

    /// The value the selection spends (a die, or the sum), or 0.
    pub fn choice_value(&self, engine: &GameEngine) -> i32 {
        self.choice(engine).map_or(0, |c| die_value(engine.state(), c))
    }

    /// The kept, unspent die an engine die index stands for.
    pub fn choice_of(engine: &GameEngine, die_index: usize) -> Option<DiceChoice> {
        let state = engine.state();
        if state.phase() != GamePhase::Spend || state.chosen_dice().len() != 2 {
            return None;
        }
        if state.chosen_dice()[0] == die_index && !state.die_a_used() {
            return Some(DiceChoice::DieA);
        }
        if state.chosen_dice()[1] == die_index && !state.die_b_used() {
            return Some(DiceChoice::DieB);
        }
        None
    }

    /// Toggles a Discovery in the report being picked.
    pub fn toggle_publish(&mut self, id: &str) {
        if let Some(i) = self.publish.iter().position(|p| p == id) {
            self.publish.remove(i);
        } else {
            self.publish.push(id.to_string());
        }
    }

    /// The dig of a slot: the player's own choice when it is legal, otherwise the legal dig of that slot that spends
    /// least (the selected dice when some are selected; no Tablet before a Tablet; fewer Workers; one die before both;
    /// the lower die).
    pub fn best_dig(&self, engine: &GameEngine, slot: usize) -> Option<GameAction> {
        let choice = self.choice(engine);
        if let Some(c) = choice {
            let mine = GameAction::dig(slot, c, self.workers, self.tablet_id.as_deref());
            if engine.is_legal(&mine) {
                return Some(mine);
            }
        }
        let state = engine.state();
        let mut digs: Vec<GameAction> = engine
            .legal_actions()
            .into_iter()
            .filter(|a| matches!(a, GameAction::Dig { slot: s, dice, .. } if *s == slot && choice.is_none_or(|c| c == *dice)))
            .collect();
        digs.sort_by_key(|a| match a {
            GameAction::Dig { dice, workers, tablet_id, .. } => (tablet_id.is_some() as i32, *workers, (*dice == DiceChoice::Both) as i32, die_value(state, *dice)),
            _ => (0, 0, 0, 0),
        });
        digs.into_iter().next()
    }

    /// The recruit of a slot with the selected dice, or the cheapest legal one.
    pub fn best_recruit(&self, engine: &GameEngine, slot: usize) -> Option<GameAction> {
        let choice = self.choice(engine);
        let state = engine.state();
        let mut recruits: Vec<GameAction> = engine
            .legal_actions()
            .into_iter()
            .filter(|a| matches!(a, GameAction::Recruit { slot: s, dice } if *s == slot && choice.is_none_or(|c| c == *dice)))
            .collect();
        recruits.sort_by_key(|a| match a {
            GameAction::Recruit { dice, .. } => ((*dice == DiceChoice::Both) as i32, if *dice == DiceChoice::DieA { state.die_a() } else { state.die_b() }),
            _ => (0, 0),
        });
        recruits.into_iter().next()
    }

    /// A study with the selected die, or with the lower single die.
    pub fn best_study(&self, engine: &GameEngine) -> Option<GameAction> {
        let choice = self.choice(engine);
        let state = engine.state();
        let mut studies: Vec<GameAction> = engine
            .legal_actions()
            .into_iter()
            .filter(|a| matches!(a, GameAction::Study { dice } if match choice { None => *dice != DiceChoice::Both, Some(c) => *dice == c }))
            .collect();
        studies.sort_by_key(|a| match a {
            GameAction::Study { dice } => if *dice == DiceChoice::DieA { state.die_a() } else { state.die_b() },
            _ => 0,
        });
        studies.into_iter().next()
    }

    /// A survey of a slot: free when a free survey is open, otherwise with the selected or the lower die.
    pub fn best_survey(&self, engine: &GameEngine, slot: usize) -> Option<GameAction> {
        let choice = self.choice(engine);
        let state = engine.state();
        let surveys: Vec<GameAction> = engine.legal_actions().into_iter().filter(|a| matches!(a, GameAction::Survey { slot: s, .. } if *s == slot)).collect();
        if let Some(free) = surveys.iter().find(|a| matches!(a, GameAction::Survey { dice: None, .. })) {
            return Some(free.clone());
        }
        let mut paid: Vec<GameAction> = surveys
            .into_iter()
            .filter(|a| matches!(a, GameAction::Survey { dice: Some(d), .. } if match choice { None => *d != DiceChoice::Both, Some(c) => *d == c }))
            .collect();
        paid.sort_by_key(|a| match a {
            GameAction::Survey { dice: Some(d), .. } => if *d == DiceChoice::DieA { state.die_a() } else { state.die_b() },
            _ => 0,
        });
        paid.into_iter().next()
    }

    /// A re-roll of the selected die, or of the lower unspent kept die.
    pub fn best_reroll(&self, engine: &GameEngine) -> Option<GameAction> {
        let state = engine.state();
        let mut rerolls: Vec<GameAction> = engine.legal_actions().into_iter().filter(|a| matches!(a, GameAction::Reroll { .. })).collect();
        if let Some(r) = rerolls.iter().find(|a| matches!(a, GameAction::Reroll { die_index } if self.selected_dice.contains(die_index))) {
            return Some(r.clone());
        }
        rerolls.sort_by_key(|a| match a {
            GameAction::Reroll { die_index } => state.dice()[*die_index],
            _ => 0,
        });
        rerolls.into_iter().next()
    }
}

/// The ticker's dateline prefix.
pub const DATELINE: &str = "WARKA — ";

const NUMBERS: [&str; 11] = ["no", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten"];

fn count(count: usize, noun: &str) -> String {
    let word = NUMBERS.get(count).map(|s| s.to_string()).unwrap_or_else(|| count.to_string());
    format!("{word} {noun}{}", if count == 1 { "" } else { "s" })
}

fn favor(result: &ApplyResult) -> String {
    result
        .events
        .iter()
        .find_map(|e| match e {
            GameEvent::FavorDrawn { card, .. } => Some(format!("; the Goddess favors it: {}", card.title)),
            _ => None,
        })
        .unwrap_or_default()
}

fn dice_words(state: &GameState, choice: DiceChoice) -> String {
    match choice {
        DiceChoice::DieA => format!("a {}", state.die_a()),
        DiceChoice::DieB => format!("a {}", state.die_b()),
        DiceChoice::Both => format!("a {} and a {}", state.die_a(), state.die_b()),
    }
}

/// Describes an action that has just been applied, as a wire-service line without the dateline:
/// "The Lapis Road Society digs the Kassite layer with a 6 and two Workers".
pub fn describe(engine: &GameEngine, team_name: Option<&str>, result: &ApplyResult) -> String {
    let who = team_name.unwrap_or("A team");
    let state = engine.state();
    match &result.action {
        GameAction::Roll => match result.events.iter().find_map(|e| if let GameEvent::DiceRolled { values, .. } = e { Some(values) } else { None }) {
            None => format!("{who} rolls"),
            Some(values) => format!(
                "{who} rolls {}{}",
                values.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(" and "),
                if values.len() > 2 { " (the Goddess's extra die; the best two are kept)" } else { "" }
            ),
        },
        GameAction::Reroll { .. } => {
            let value = result.events.iter().find_map(|e| if let GameEvent::DieRerolled { value, .. } = e { Some(*value) } else { None });
            format!("{who} re-rolls a die{}", value.map(|v| format!(" and gets a {v}")).unwrap_or_default())
        }
        GameAction::Dig { dice, workers, tablet_id, .. } => {
            let excavated = result.events.iter().find_map(|e| if let GameEvent::SiteExcavated { card, .. } = e { Some(card) } else { None });
            let layer = excavated.map_or("a site".to_string(), |c| format!("the {} layer", period_name(c.period)));
            let mut line = format!("{who} digs {layer} with {}", dice_words(state, *dice));
            if *workers > 0 {
                line += &format!(" and {}", count(*workers as usize, "Worker"));
            }
            if tablet_id.is_some() {
                line += " and a Tablet";
            }
            if let Some(c) = excavated {
                line += &format!(": {}{}", short_title(&c.title), if c.is_starred { ", one of Her stars" } else { "" });
            }
            line + &favor(result)
        }
        GameAction::Recruit { .. } => {
            let recruited = result.events.iter().find_map(|e| if let GameEvent::SpecialistRecruited { card, .. } = e { Some(card.title.clone()) } else { None });
            format!("{who} recruits {}{}", recruited.map_or("a Specialist".to_string(), |t| format!("the {t}")), favor(result))
        }
        GameAction::Study { .. } => {
            let tablets = result.events.iter().filter(|e| matches!(e, GameEvent::TabletDrawn { team_name: t, .. } if Some(t.as_str()) == team_name)).count();
            format!("{who} studies and draws {}{}", count(tablets, "Tablet"), favor(result))
        }
        GameAction::Survey { slot, dice } => format!("{who} surveys trench {}{}{}", slot + 1, if dice.is_none() { ", free" } else { "" }, favor(result)),
        GameAction::Publish { .. } => match result.events.iter().find_map(|e| if let GameEvent::ReportPublished { report, .. } = e { Some(report) } else { None }) {
            None => format!("{who} publishes"),
            Some(r) => format!("{who} publishes its {} ({}, {} points)", r.title(), r.kind.name(), r.points),
        },
        GameAction::Discard { .. } => format!("{who} sets a card aside at the hand limit"),
        GameAction::EndTurn => format!("{who} ends its turn{}", favor(result)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use goddesstemplediscovery_rules::engine::{game_rules, GameSetup, SeatKind, SeatSetup, Temperament};

    fn rolled(seed: i32) -> GameEngine {
        let seats = vec![
            SeatSetup::new("The Lapis Road Society", None, SeatKind::Human, Temperament::Surveyor),
            SeatSetup::new("Beta", None, SeatKind::Computer, Temperament::Scholar),
        ];
        let mut engine = GameEngine::new(GameSetup { seed: Some(seed), ..GameSetup::new(seats) }, None).unwrap();
        engine.apply(GameAction::Roll).unwrap();
        engine
    }

    #[test]
    fn a_dig_is_narrated_as_a_wire_line() {
        let mut engine = rolled(77);
        let dig = engine.legal_actions().into_iter().find(|a| matches!(a, GameAction::Dig { .. })).unwrap();
        let team = engine.state().current_team().name().to_string();

        let result = engine.apply(dig).unwrap();
        let line = describe(&engine, Some(&team), &result);

        assert!(line.starts_with(&format!("{team} digs the ")), "{line}");
        assert!(line.contains(" layer with a "), "{line}");
    }

    #[test]
    fn the_best_dig_of_a_slot_is_legal_and_spends_least() {
        for seed in 1..40 {
            let engine = rolled(seed);
            let controls = PlayerControls::new();
            for slot in 0..game_rules::SITE_ROW_SIZE {
                match controls.best_dig(&engine, slot) {
                    Some(best) => {
                        assert!(engine.is_legal(&best));
                        if engine.legal_actions().iter().any(|a| matches!(a, GameAction::Dig { slot: s, tablet_id: None, .. } if *s == slot)) {
                            assert!(matches!(best, GameAction::Dig { tablet_id: None, .. }), "a dig that reaches without a Tablet is preferred");
                        }
                    }
                    None => assert!(!engine.legal_actions().iter().any(|a| matches!(a, GameAction::Dig { slot: s, .. } if *s == slot))),
                }
            }
        }
    }

    #[test]
    fn selecting_both_dice_chooses_their_sum() {
        let engine = rolled(5);
        let mut controls = PlayerControls::new();

        controls.toggle_die(&engine, engine.state().chosen_dice()[0]);
        controls.toggle_die(&engine, engine.state().chosen_dice()[1]);

        assert_eq!(controls.choice(&engine), Some(DiceChoice::Both));
        assert_eq!(controls.choice_value(&engine), engine.state().die_a() + engine.state().die_b());
    }
}

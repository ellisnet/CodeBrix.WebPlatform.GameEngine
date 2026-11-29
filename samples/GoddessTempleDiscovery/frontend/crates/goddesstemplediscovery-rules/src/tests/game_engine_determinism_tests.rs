use std::collections::HashSet;

use super::support::fixtures::{self, EngineOptions, SetupOptions};
use super::support::harness::{self, act};
use crate::brains::ComputerBrain;
use crate::engine::{GameEngine, GameEvent, Temperament};
use crate::journal::{JournalEntry, JournalEntryKind};
use crate::random::SubtractiveRandom;

/// The pinned outcomes of the golden-seed games, the desktop game's own values (its
/// `GoldenValues`). Re-pin only when a rule change is intended, on both sides.
mod golden {
    pub(super) const ACTIONS_2718: usize = 273;
    pub(super) const SCORES_2718: &str =
        "Boat of Heaven Expedition=39#3;Star of Evening Expedition=47#1;Reed Gate Expedition=40#2;Lion Expedition=32#4";
    pub(super) const HASH_2718: &str = "bd8da63ec490bec0";

    pub(super) const ACTIONS_1913: usize = 283;
    pub(super) const SCORES_1913: &str =
        "Boat of Heaven Expedition=45#1;Lion Expedition=27#4;Star of Evening Expedition=34#3;Reed Gate Expedition=43#2";
    pub(super) const HASH_1913: &str = "efcc6daec50d36a2";
}

const MIXED: [Temperament; 4] = [
    Temperament::Surveyor,
    Temperament::DeepDigger,
    Temperament::Scholar,
    Temperament::DeepDigger,
];

fn mixed_setup(seats: usize, seed: i32) -> crate::engine::GameSetup {
    fixtures::setup_with(&SetupOptions {
        seats,
        seed,
        temperaments: Some(MIXED.to_vec()),
        ..SetupOptions::default()
    })
}

fn golden_game(seed: i32) -> (GameEngine, usize) {
    let mut engine = GameEngine::new(mixed_setup(4, seed), Some(&fixtures::catalog())).unwrap();
    let actions = harness::play_out(&mut engine, &mut SubtractiveRandom::new(seed), 20_000);
    (engine, actions)
}

fn scores(engine: &GameEngine) -> String {
    engine
        .final_scores()
        .iter()
        .map(|s| format!("{}={}#{}", s.team_name, s.total, s.rank))
        .collect::<Vec<_>>()
        .join(";")
}

#[test]
fn golden_seed_2718_full_game() {
    let (engine, actions) = golden_game(2718);

    assert!(engine.state().is_game_over());
    // One assertion over all three pinned values, so a rule change shows every new value at once.
    assert_eq!(
        format!("{actions}|{}|{}", scores(&engine), engine.state_hash()),
        format!(
            "{}|{}|{}",
            golden::ACTIONS_2718,
            golden::SCORES_2718,
            golden::HASH_2718
        )
    );
}

#[test]
fn golden_seed_1913_full_game() {
    let (engine, actions) = golden_game(1913);

    assert!(engine.state().is_game_over());
    // One assertion over all three pinned values, so a rule change shows every new value at once.
    assert_eq!(
        format!("{actions}|{}|{}", scores(&engine), engine.state_hash()),
        format!(
            "{}|{}|{}",
            golden::ACTIONS_1913,
            golden::SCORES_1913,
            golden::HASH_1913
        )
    );
}

#[test]
fn two_engines_with_one_seed_and_one_action_sequence_stay_identical() {
    let setup = fixtures::setup_with(&SetupOptions {
        seats: 3,
        seed: 555,
        ..SetupOptions::default()
    });
    let mut a = GameEngine::new(setup.clone(), Some(&fixtures::catalog())).unwrap();
    let mut b = GameEngine::new(setup, Some(&fixtures::catalog())).unwrap();
    let mut random = SubtractiveRandom::new(9);

    while !a.state().is_game_over() {
        let action = ComputerBrain::choose_for_current_team(&a, &mut random).unwrap();
        act(&mut a, action.clone());
        act(&mut b, action);
        assert_eq!(b.state_hash(), a.state_hash());
    }

    assert!(b.state().is_game_over());
    assert_eq!(b.state().journal().len(), a.state().journal().len());
}

#[test]
fn different_seeds_deal_different_games() {
    let one = fixtures::engine_with(EngineOptions {
        seed: 1,
        ..EngineOptions::default()
    });
    let two = fixtures::engine_with(EngineOptions {
        seed: 2,
        ..EngineOptions::default()
    });

    assert_ne!(one.state_hash(), two.state_hash());
}

#[test]
fn the_hash_changes_with_every_action() {
    let setup = fixtures::setup_with(&SetupOptions {
        seats: 2,
        seed: 31,
        ..SetupOptions::default()
    });
    let mut engine = GameEngine::new(setup, Some(&fixtures::catalog())).unwrap();
    let mut random = SubtractiveRandom::new(31);
    let mut seen = HashSet::from([engine.state_hash()]);

    while !engine.state().is_game_over() {
        let action = ComputerBrain::choose_for_current_team(&engine, &mut random).unwrap();
        act(&mut engine, action);
        assert!(seen.insert(engine.state_hash()));
    }

    assert_eq!(seen.len(), engine.state().action_count() + 1);
}

#[test]
fn the_journal_records_every_season_discovery_tablet_favor_specialist_and_report_in_order() {
    let mut engine = GameEngine::new(mixed_setup(4, 2718), Some(&fixtures::catalog())).unwrap();
    let mut random = SubtractiveRandom::new(2718);
    let mut expected: Vec<JournalEntry> = Vec::new();
    let mut seen_once: HashSet<String> = HashSet::new();

    let entries = |events: &[GameEvent]| -> Vec<JournalEntry> {
        events
            .iter()
            .filter_map(|e| {
                if let GameEvent::JournalEntryAdded { entry } = e {
                    Some(entry.clone())
                } else {
                    None
                }
            })
            .collect()
    };
    expected.extend(entries(engine.state().events()));
    for e in engine.state().events() {
        if let GameEvent::TabletDrawn { card, .. } = e {
            seen_once.insert(format!("t:{}", card.id));
        }
    }

    engine.clear_events();
    let mut excavated = 0;
    let mut reports = 0;
    while !engine.state().is_game_over() {
        let action = ComputerBrain::choose_for_current_team(&engine, &mut random).unwrap();
        let events = act(&mut engine, action);
        for e in &events {
            match e {
                GameEvent::SiteExcavated { .. } => excavated += 1,
                GameEvent::ReportPublished { .. } => reports += 1,
                GameEvent::TabletDrawn { card, .. } => {
                    seen_once.insert(format!("t:{}", card.id));
                }
                GameEvent::FavorDrawn { card, .. } => {
                    seen_once.insert(format!("f:{}", card.id));
                }
                GameEvent::SpecialistRecruited { card, .. } => {
                    seen_once.insert(format!("s:{}", card.role));
                }
                _ => {}
            }
        }

        expected.extend(entries(&events));
    }

    let journal = engine.state().journal();
    assert_eq!(journal, expected.as_slice());
    let of = |kind: JournalEntryKind| journal.iter().filter(|j| j.kind == kind).count();
    assert_eq!(of(JournalEntryKind::Season), 12);
    assert_eq!(of(JournalEntryKind::Discovery), excavated);
    assert_eq!(of(JournalEntryKind::Report), reports);
    assert_eq!(
        of(JournalEntryKind::Tablet)
            + of(JournalEntryKind::Favor)
            + of(JournalEntryKind::Specialist),
        seen_once.len()
    );
    assert!(journal
        .iter()
        .filter(|j| j.kind != JournalEntryKind::Report)
        .all(|j| !j.sources.is_empty() && !j.text.is_empty()));
    let mut years: Vec<&str> = Vec::new();
    for j in journal {
        if !years.contains(&j.season_year.as_str()) {
            years.push(&j.season_year);
        }
    }

    assert_eq!(years, fixtures::YEARS);
    assert!(excavated > 0);
    assert!(reports > 0);
}

#[test]
fn the_journal_record_carries_the_journal_the_teams_and_the_final_scores() {
    let (engine, _) = golden_game(2718);

    let record = engine.journal_record("2026-11-28");

    assert_eq!(
        record.entries().cloned().collect::<Vec<_>>(),
        engine.state().journal()
    );
    for page in &record.pages {
        match page.entry.kind {
            JournalEntryKind::Season => {
                let season = page.season.as_ref().unwrap();
                assert_eq!(season.year, page.entry.season_year);
                assert_eq!(
                    page.headline.as_ref(),
                    Some(&crate::editions::for_season(2718, season))
                );
                assert!(page.discovery.is_none());
            }
            JournalEntryKind::Discovery => {
                let card = page.discovery.as_ref().unwrap();
                assert_eq!(card.title, page.entry.title);
                assert!(!page
                    .headline
                    .as_ref()
                    .unwrap()
                    .byline
                    .as_deref()
                    .unwrap()
                    .is_empty());
                assert!(page.season.is_none());
            }
            _ => assert!(
                page.headline.is_none() && page.discovery.is_none() && page.season.is_none()
            ),
        }
    }

    assert_eq!(
        record.team_names,
        engine
            .state()
            .teams()
            .iter()
            .map(|t| t.name().to_owned())
            .collect::<Vec<_>>()
    );
    assert_eq!(record.scores, engine.final_scores());
    assert_eq!(record.seed, 2718);
    assert_eq!(
        record.suggested_file_name(),
        "Goddess Temple Discovery - Field Journal 2026-11-28.pdf"
    );
    assert!(fixtures::engine().journal_record("x").scores.is_empty());
}

#[test]
fn a_seeded_game_replays_from_its_setup_and_its_list_of_actions() {
    let (engine, _) = golden_game(1913);
    let mut replay = GameEngine::new(mixed_setup(4, 1913), Some(&fixtures::catalog())).unwrap();
    let mut original = GameEngine::new(mixed_setup(4, 1913), Some(&fixtures::catalog())).unwrap();
    let mut random = SubtractiveRandom::new(1913);
    let mut actions = Vec::new();
    while !original.state().is_game_over() {
        let action = ComputerBrain::choose_for_current_team(&original, &mut random).unwrap();
        act(&mut original, action.clone());
        actions.push(action);
    }

    for action in actions {
        act(&mut replay, action);
    }

    assert_eq!(replay.state_hash(), engine.state_hash());
}

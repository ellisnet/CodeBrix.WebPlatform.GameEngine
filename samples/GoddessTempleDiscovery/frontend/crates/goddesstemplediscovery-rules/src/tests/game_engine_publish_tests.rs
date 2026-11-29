use super::support::fixtures::{self, discovery, discovery_in};
use super::support::harness::{self, act};
use crate::cards::{DiscoveryCard, Period, SeasonEffect, SpecialistRole};
use crate::engine::{DiceChoice, GameAction, GameEngine, GameEvent, ReportKind};
use crate::journal::JournalEntryKind;

fn with_hand(effect: SeasonEffect, cards: Vec<DiscoveryCard>) -> GameEngine {
    let mut engine = fixtures::engine_in(effect);
    harness::roll(&mut engine, 1, 2);
    for card in cards {
        harness::give_discovery(&mut engine, card);
    }

    engine
}

fn ids(engine: &GameEngine) -> Vec<String> {
    engine
        .state()
        .current_team()
        .hand()
        .iter()
        .map(|c| c.id.clone())
        .collect()
}

#[test]
fn a_report_needs_three_cards_from_the_hand() {
    let engine = with_hand(
        SeasonEffect::None,
        vec![discovery("a", 1), discovery("b", 2)],
    );

    assert!(!engine.is_legal(&GameAction::publish(&["a", "b"])));
    assert!(!engine.is_legal(&GameAction::publish(&["a", "b", "zzz"])));
    assert!(!engine.is_legal(&GameAction::publish(&["a", "b", "a"])));
    assert!(!engine.is_legal(&GameAction::Publish {
        card_ids: Vec::new()
    }));
}

#[test]
fn a_plain_report_scores_the_printed_points() {
    let mut engine = with_hand(
        SeasonEffect::None,
        vec![
            discovery_in("a", 1, Period::Seleucid),
            discovery_in("b", 4, Period::UrIII),
            discovery_in("c", 9, Period::Ubaid),
        ],
    );

    let events = {
        let publish = GameAction::publish(&ids(&engine));
        act(&mut engine, publish)
    };

    let reports: Vec<_> = events
        .iter()
        .filter_map(|e| {
            if let GameEvent::ReportPublished { report, .. } = e {
                Some(report)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(reports.len(), 1);
    assert_eq!(reports[0].kind, ReportKind::Plain);
    assert_eq!(reports[0].points, 1 + 2 + 6);
    assert!(engine.state().current_team().hand().is_empty());
    assert_eq!(engine.state().current_team().published_points(), 9);
}

#[test]
fn a_stratigraphy_report_adds_one_per_card() {
    let mut engine = with_hand(
        SeasonEffect::None,
        ["a", "b", "c", "d"]
            .iter()
            .map(|id| discovery_in(id, 1, Period::Seleucid))
            .collect(),
    );

    {
        let publish = GameAction::publish(&ids(&engine));
        act(&mut engine, publish)
    };

    let reports = engine.state().current_team().reports();
    assert_eq!(reports.len(), 1);
    assert_eq!(reports[0].kind, ReportKind::Stratigraphy);
    assert_eq!(reports[0].points, 4 + 4);
}

#[test]
fn a_sequence_report_adds_two_per_card() {
    let mut engine = with_hand(
        SeasonEffect::None,
        vec![
            discovery_in("a", 7, Period::LateUruk),
            discovery_in("b", 6, Period::JemdetNasr),
            discovery_in("c", 5, Period::EarlyDynastic),
        ],
    );

    {
        let publish = GameAction::publish(&ids(&engine));
        act(&mut engine, publish)
    };

    let reports = engine.state().current_team().reports();
    assert_eq!(reports.len(), 1);
    assert_eq!(reports[0].kind, ReportKind::Sequence);
    assert_eq!(reports[0].points, 4 + 3 + 3 + 6);
}

fn three_mixed() -> Vec<DiscoveryCard> {
    vec![
        discovery_in("a", 1, Period::Seleucid),
        discovery_in("b", 2, Period::Achaemenid),
        discovery_in("c", 9, Period::Ubaid),
    ]
}

#[test]
fn the_photographer_adds_one_to_every_report() {
    let mut engine = with_hand(SeasonEffect::None, three_mixed());
    harness::give(&mut engine, SpecialistRole::Photographer);

    {
        let publish = GameAction::publish(&ids(&engine));
        act(&mut engine, publish)
    };

    assert_eq!(
        engine.state().current_team().reports()[0].points,
        1 + 1 + 6 + 1
    );
}

#[test]
fn the_publish_bonus_season_adds_one_to_every_report() {
    let mut engine = with_hand(SeasonEffect::PublishBonus, three_mixed());
    harness::give(&mut engine, SpecialistRole::Photographer);

    {
        let publish = GameAction::publish(&ids(&engine));
        act(&mut engine, publish)
    };

    assert_eq!(
        engine.state().current_team().reports()[0].points,
        1 + 1 + 6 + 1 + 1
    );
}

#[test]
fn reports_are_numbered_per_team_and_journaled() {
    let mut engine = with_hand(
        SeasonEffect::None,
        vec![
            discovery("a", 1),
            discovery("b", 1),
            discovery("c", 1),
            discovery("d", 2),
            discovery("e", 2),
            discovery("f", 2),
        ],
    );

    act(&mut engine, GameAction::publish(&["a", "b", "c"]));
    act(&mut engine, GameAction::publish(&["d", "e", "f"]));

    let s = engine.state();
    let reports = s.current_team().reports();
    assert_eq!(reports.iter().map(|r| r.number).collect::<Vec<_>>(), [1, 2]);
    assert_eq!(reports[0].title(), "First Preliminary Report");
    assert_eq!(reports[1].title(), "Second Preliminary Report");
    assert_eq!(reports[0].season_year, "1912/13");
    assert_eq!(
        s.journal()
            .iter()
            .filter(|j| j.kind == JournalEntryKind::Report)
            .count(),
        2
    );
    let current = s.current_team_index();
    assert!(s
        .teams()
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != current)
        .all(|(_, t)| t.reports().is_empty()));
}

#[test]
fn publish_is_open_after_both_dice_are_spent_but_not_before_the_roll() {
    let mut engine = fixtures::engine();
    harness::give_discovery(&mut engine, discovery("a", 1));
    harness::give_discovery(&mut engine, discovery("b", 1));
    harness::give_discovery(&mut engine, discovery("c", 1));
    let publish = GameAction::publish(&["a", "b", "c"]);

    let before_roll = engine.is_legal(&publish);
    harness::roll(&mut engine, 1, 2);
    act(&mut engine, GameAction::study(DiceChoice::Both));

    assert!(!before_roll);
    assert!(engine.is_legal(&publish));
    assert_eq!(engine.preview_report(&["a", "b", "c"]).points, 6);
}

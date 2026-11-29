use super::support::fixtures::{self, EngineOptions, SetupOptions};
use crate::engine::{
    CatalogSnapshot, GameEngine, GameEvent, GamePhase, GameSetup, SeatKind, SeatSetup, Temperament,
};

#[test]
fn constructor_rejects_a_seat_count_outside_two_to_four() {
    for seats in [0, 1, 5] {
        let setup = GameSetup::new(
            (0..seats)
                .map(|i| {
                    SeatSetup::new(format!("T{i}"), None, SeatKind::Human, Temperament::Scholar)
                })
                .collect(),
        );

        let result = GameEngine::new(setup, Some(&fixtures::catalog()));

        assert!(result.is_err(), "{seats} seats");
    }
}

#[test]
fn constructor_rejects_turns_per_season_outside_one_to_three() {
    for turns in [0, 4] {
        let setup = fixtures::setup_with(&SetupOptions {
            turns_per_season: turns,
            ..SetupOptions::default()
        });

        let result = GameEngine::new(setup, Some(&fixtures::catalog()));

        assert!(result.is_err(), "{turns} turns");
    }
}

#[test]
fn constructor_rejects_a_catalog_without_seasons() {
    let catalog = CatalogSnapshot::new(
        fixtures::discoveries(),
        fixtures::tablets(),
        fixtures::specialists(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        None,
    );

    let result = GameEngine::new(fixtures::setup(), Some(&catalog));

    assert_eq!(
        result.err().map(|e| e.message),
        Some("The catalog holds no seasons.")
    );
}

#[test]
fn setup_deals_five_sites_and_four_specialists() {
    let engine = fixtures::engine();

    let s = engine.state();
    assert_eq!(s.site_row().len(), 5);
    assert!(s.site_row().iter().all(Option::is_some));
    assert_eq!(s.expedition_row().len(), 4);
    assert!(s.expedition_row().iter().all(Option::is_some));
    assert_eq!(s.site_deck_count(), 36 - 5);
    assert_eq!(s.expedition_deck_count(), 6 - 4);
}

#[test]
fn the_row_starts_shallow() {
    let engine = fixtures::engine_with(EngineOptions {
        seed: 99,
        ..EngineOptions::default()
    });

    let deepest = engine
        .state()
        .site_row()
        .iter()
        .flatten()
        .map(|c| c.tier)
        .max()
        .unwrap();
    assert!(deepest <= 4);
}

#[test]
fn every_team_starts_with_two_workers_and_one_tablet() {
    let engine = fixtures::engine_with(EngineOptions {
        seats: 4,
        ..EngineOptions::default()
    });

    let s = engine.state();
    assert_eq!(s.teams().len(), 4);
    assert!(s.teams().iter().all(|t| t.workers() == 2
        && t.tablets().len() == 1
        && t.hand().is_empty()
        && t.specialists().is_empty()));
    assert_eq!(s.tablet_deck_count(), 12 - 4);
}

#[test]
fn seat_order_is_shuffled_and_keeps_every_seat() {
    let orders: Vec<Vec<usize>> = (1..=12)
        .map(|seed| {
            let engine = fixtures::engine_with(EngineOptions {
                seats: 4,
                seed,
                ..EngineOptions::default()
            });
            engine
                .state()
                .teams()
                .iter()
                .map(|t| t.setup_index())
                .collect()
        })
        .collect();

    assert!(orders.iter().all(|o| {
        let mut sorted = o.clone();
        sorted.sort_unstable();
        sorted == [0, 1, 2, 3]
    }));
    let mut distinct = orders.clone();
    distinct.sort();
    distinct.dedup();
    assert!(distinct.len() > 1);
}

#[test]
fn team_takes_its_profile_and_an_empty_name_takes_the_profile_name() {
    let engine = fixtures::engine();

    for (i, team) in engine.state().teams().iter().enumerate() {
        assert_eq!(team.name(), team.profile().name);
        assert_eq!(team.index(), i);
    }
}

#[test]
fn unknown_profiles_get_a_plain_profile_and_repeated_names_are_made_unique() {
    let mut setup = GameSetup::new(vec![
        SeatSetup::new(
            "Uruk Team",
            Some("no-such-profile".to_owned()),
            SeatKind::Human,
            Temperament::Surveyor,
        ),
        SeatSetup::new("Uruk Team", None, SeatKind::Computer, Temperament::Scholar),
    ]);
    setup.seed = Some(3);

    let engine = GameEngine::new(setup, Some(&fixtures::catalog())).unwrap();

    let mut names: Vec<&str> = engine.state().teams().iter().map(|t| t.name()).collect();
    names.sort_unstable();
    assert_eq!(names, ["Uruk Team", "Uruk Team 2"]);
    assert!(engine
        .state()
        .teams()
        .iter()
        .all(|t| !t.profile().colour.is_empty()));
}

#[test]
fn game_opens_on_the_first_season_awaiting_the_first_roll() {
    let engine = fixtures::engine();

    let s = engine.state();
    assert_eq!(s.phase(), GamePhase::SeasonStart);
    assert_eq!(s.season_index(), 0);
    assert_eq!(s.season().unwrap().year, "1912/13");
    assert_eq!(s.current_team_index(), 0);
    assert!(s.dice().is_empty());
    assert_eq!(
        s.events()
            .iter()
            .filter(|e| matches!(e, GameEvent::SeasonStarted { .. }))
            .count(),
        1
    );
    assert_eq!(
        s.events()
            .iter()
            .filter(|e| matches!(e, GameEvent::TabletDrawn { .. }))
            .count(),
        2
    );
}

#[test]
fn without_a_seed_the_engine_picks_one_and_reports_it() {
    let mut setup = fixtures::setup();
    setup.seed = None;

    let engine = GameEngine::new(setup.clone(), Some(&fixtures::catalog())).unwrap();
    setup.seed = Some(engine.state().seed());
    let replay = GameEngine::new(setup, Some(&fixtures::catalog())).unwrap();

    assert_eq!(replay.state_hash(), engine.state_hash());
}

#[test]
fn the_games_own_content_sets_up_a_game() {
    let profiles = crate::content::teams();
    let mut setup = GameSetup::new(
        profiles[..4]
            .iter()
            .map(|p| {
                SeatSetup::new(
                    "",
                    Some(p.id.clone()),
                    SeatKind::Computer,
                    Temperament::Scholar,
                )
            })
            .collect(),
    );
    setup.seed = Some(1913);

    let engine = GameEngine::new(setup, None).unwrap();

    let s = engine.state();
    assert_eq!(s.season_count(), 12);
    assert_eq!(s.season().unwrap().title, "The Ottoman Permit");
    assert_eq!(s.site_deck_count(), crate::content::discoveries().len() - 5);
    assert!(s.site_row().iter().flatten().all(|c| c.tier <= 4));
    assert!(s
        .teams()
        .iter()
        .all(|t| profiles.contains(t.profile()) && t.name() == t.profile().name));
}

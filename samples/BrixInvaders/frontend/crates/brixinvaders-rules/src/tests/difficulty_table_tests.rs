//! The desktop `DifficultyTableTests`.

use crate::{difficulty_table, Difficulty};

#[test]
fn levels_are_ordered_easiest_first() {
    assert_eq!(difficulty_table::LEVELS, [Difficulty::Cadet, Difficulty::Pilot, Difficulty::Ace, Difficulty::Legend]);
}

#[test]
fn for_pins_score_multiplier_and_lives() {
    for (level, percent, lives) in
        [(Difficulty::Cadet, 100, 5), (Difficulty::Pilot, 150, 3), (Difficulty::Ace, 200, 3), (Difficulty::Legend, 300, 2)]
    {
        let settings = difficulty_table::for_level(level);
        assert_eq!(settings.level, level);
        assert_eq!(settings.score_multiplier_percent, percent);
        assert_eq!(settings.lives, lives);
    }
}

#[test]
fn multiplier_text_matches_the_percent() {
    for (level, text) in
        [(Difficulty::Cadet, "x1"), (Difficulty::Pilot, "x1.5"), (Difficulty::Ace, "x2"), (Difficulty::Legend, "x3")]
    {
        assert_eq!(difficulty_table::multiplier_text(level), text);
    }
}

#[test]
fn every_level_is_harder_than_the_one_before() {
    let settings: Vec<_> = difficulty_table::LEVELS.iter().map(|level| difficulty_table::for_level(*level)).collect();
    for pair in settings.windows(2) {
        let (easier, harder) = (pair[0], pair[1]);
        assert!(harder.column_fire_interval < easier.column_fire_interval);
        assert!(harder.shooter_interval < easier.shooter_interval);
        assert!(harder.max_enemy_bolts > easier.max_enemy_bolts);
        assert!(harder.enemy_bolt_speed > easier.enemy_bolt_speed);
        assert!(harder.drop_height > easier.drop_height);
        assert!(harder.formation_base_interval < easier.formation_base_interval);
        assert!(harder.dive_interval < easier.dive_interval);
        assert!(harder.max_divers > easier.max_divers);
        assert!(harder.missile_interval < easier.missile_interval);
        assert!(harder.missile_cap > easier.missile_cap);
        assert!(harder.boss_health_percent > easier.boss_health_percent);
        assert!(harder.boss_fire_scale < easier.boss_fire_scale);
        assert!(harder.power_up_drop_percent < easier.power_up_drop_percent);
        assert!(harder.score_multiplier_percent > easier.score_multiplier_percent);
        assert!(harder.lives <= easier.lives);
        assert!(harder.starting_bombs <= easier.starting_bombs);
    }
}

/// The desktop test passes an undefined enum value; in Rust a `Difficulty` is always defined, so
/// the counterpart is the lookup by index.
#[test]
fn for_rejects_an_undefined_level() {
    assert_eq!(Difficulty::from_index(42), None);
    assert_eq!(Difficulty::from_index(-1), None);
}

#[test]
fn name_of_is_the_level_name() {
    assert_eq!(difficulty_table::name_of(Difficulty::Legend), "Legend");
}

// Added.

#[test]
fn the_table_pins_every_design_number() {
    let rows: Vec<_> = difficulty_table::LEVELS
        .iter()
        .map(|level| {
            let s = difficulty_table::for_level(*level);
            (
                s.lives,
                s.starting_bombs,
                s.column_fire_interval,
                s.shooter_interval,
                s.max_enemy_bolts,
                s.enemy_bolt_speed,
                s.drop_height,
                s.formation_base_interval,
            )
        })
        .collect();
    assert_eq!(
        rows,
        vec![
            (5, 2, 1.4, 4.0, 4, 260.0, 16, 0.60),
            (3, 1, 1.0, 3.2, 6, 300.0, 20, 0.50),
            (3, 1, 0.75, 2.6, 8, 340.0, 24, 0.42),
            (2, 0, 0.55, 2.0, 10, 380.0, 28, 0.35),
        ]
    );
    let rest: Vec<_> = difficulty_table::LEVELS
        .iter()
        .map(|level| {
            let s = difficulty_table::for_level(*level);
            (
                s.dive_interval,
                s.max_divers,
                s.missile_interval,
                s.missile_cap,
                s.boss_health_percent,
                s.boss_fire_scale,
                s.power_up_drop_percent,
            )
        })
        .collect();
    assert_eq!(
        rest,
        vec![
            (3.5, 1, 5.0, 1, 75, 1.25, 12.0),
            (3.0, 2, 4.2, 2, 100, 1.0, 9.0),
            (2.5, 3, 3.5, 3, 130, 0.85, 7.0),
            (2.0, 4, 2.8, 4, 170, 0.7, 5.0),
        ]
    );
}

#[test]
fn names_parse_back_and_levels_wrap() {
    for level in Difficulty::ALL {
        assert_eq!(Difficulty::parse(level.name()), Some(level));
        assert_eq!(Difficulty::parse_ignore_case(&level.name().to_uppercase()), Some(level));
        assert_eq!(Difficulty::from_index(level.index() as i32), Some(level));
    }
    assert_eq!(Difficulty::parse("pilot"), None);
    assert_eq!(Difficulty::parse(" Ace "), Some(Difficulty::Ace));
    assert_eq!(Difficulty::parse("2"), Some(Difficulty::Ace));
    assert_eq!(Difficulty::parse("Expert"), None);
    assert_eq!(Difficulty::Legend.wrapped(1), Difficulty::Cadet);
    assert_eq!(Difficulty::Cadet.wrapped(-1), Difficulty::Legend);
    assert_eq!(Difficulty::default(), Difficulty::Pilot);
}

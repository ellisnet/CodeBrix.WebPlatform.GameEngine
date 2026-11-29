use crate::engine::{game_rules, Difficulty};

#[test]
fn report_titles_follow_the_real_numbering() {
    for (number, title) in [
        (1, "First Preliminary Report"),
        (3, "Third Preliminary Report"),
        (12, "Twelfth Preliminary Report"),
        (21, "Preliminary Report 21"),
    ] {
        assert_eq!(game_rules::report_title(number), title);
    }
}

#[test]
#[should_panic]
fn report_numbers_start_at_one() {
    game_rules::report_title(0);
}

#[test]
fn difficulty_shifts_by_one() {
    for (difficulty, shift) in [
        (Difficulty::Easy, -1),
        (Difficulty::Standard, 0),
        (Difficulty::Hard, 1),
    ] {
        assert_eq!(game_rules::difficulty_shift(difficulty), shift);
    }
}

#[test]
fn the_suggested_turns_per_season_follow_the_seat_count() {
    assert_eq!(game_rules::default_turns_per_season(2), 3);
    assert_eq!(game_rules::default_turns_per_season(3), 2);
    assert_eq!(game_rules::default_turns_per_season(4), 2);
}

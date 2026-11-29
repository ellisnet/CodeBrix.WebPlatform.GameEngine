//! The desktop `SettingsMenuTests` (the Game project's), for the browser game's rows. The desktop
//! test of the music model and instrument library rows has no counterpart: those rows do not
//! exist here.

use crate::{
    Difficulty, GameSettings, GamepadProfile, HighScoreTable, ScreenStateMachine, SettingsChange, SettingsMenu,
};

#[test]
fn there_is_one_row_per_setting_in_the_design() {
    assert_eq!(SettingsMenu::ROW_COUNT, ScreenStateMachine::DEFAULT_SETTINGS_ITEM_COUNT);
}

#[test]
fn adjust_steps_a_volume_by_a_tenth_within_zero_and_one() {
    for row in [SettingsMenu::MASTER_VOLUME_ROW, SettingsMenu::MUSIC_VOLUME_ROW, SettingsMenu::EFFECTS_VOLUME_ROW] {
        let mut settings = GameSettings::new();
        settings.set_master_volume(0.95);
        settings.set_music_volume(0.95);
        settings.set_effects_volume(0.95);
        let mut menu = SettingsMenu::new();
        let change = menu.adjust(row, 1, &mut settings);
        let top = menu.value_of(row, &settings);
        for _ in 0..15 {
            menu.adjust(row, -1, &mut settings);
        }
        assert_eq!(change, SettingsChange::Volumes);
        assert_eq!(top, "100%");
        assert_eq!(menu.value_of(row, &settings), "0%");
    }
}

#[test]
fn adjust_toggles_the_gamepad_profile() {
    let mut settings = GameSettings::new();
    let mut menu = SettingsMenu::new();
    let change = menu.adjust(SettingsMenu::GAMEPAD_PROFILE_ROW, 1, &mut settings);
    assert_eq!(change, SettingsChange::GamepadProfile);
    assert_eq!(settings.gamepad_profile(), GamepadProfile::Shoulder);
    assert!(menu.value_of(SettingsMenu::GAMEPAD_PROFILE_ROW, &settings).contains("RB fire"));
}

#[test]
fn adjust_cycles_all_twelve_ships_and_wraps() {
    let mut settings = GameSettings::new();
    let mut menu = SettingsMenu::new();
    menu.adjust(SettingsMenu::DEFAULT_SHIP_ROW, -1, &mut settings);
    let last = (settings.ship_shape(), settings.ship_colour());
    for _ in 0..12 {
        menu.adjust(SettingsMenu::DEFAULT_SHIP_ROW, 1, &mut settings);
    }
    assert_eq!(last, (2, 3));
    assert_eq!((settings.ship_shape(), settings.ship_colour()), (2, 3));
}

#[test]
fn adjust_wraps_the_default_difficulty() {
    let mut settings = GameSettings::new();
    settings.set_difficulty(Difficulty::Legend);
    let mut menu = SettingsMenu::new();
    let change = menu.adjust(SettingsMenu::DEFAULT_DIFFICULTY_ROW, 1, &mut settings);
    assert_eq!(change, SettingsChange::Defaults);
    assert_eq!(settings.difficulty(), Difficulty::Cadet);
}

#[test]
fn activate_needs_two_confirms_to_reset_the_high_scores() {
    let mut scores = HighScoreTable::new();
    scores.insert(Difficulty::Ace, "ACE", 900, 2);
    let settings = GameSettings::new();
    let mut menu = SettingsMenu::new();
    let first = menu.activate(SettingsMenu::RESET_HIGH_SCORES_ROW, &mut scores);
    let armed_text = menu.value_of(SettingsMenu::RESET_HIGH_SCORES_ROW, &settings);
    let kept = scores.entries_for(Difficulty::Ace).len();
    let second = menu.activate(SettingsMenu::RESET_HIGH_SCORES_ROW, &mut scores);
    assert_eq!(first, SettingsChange::ResetArmed);
    assert_eq!(armed_text, "Confirm again to clear");
    assert_eq!(kept, 1);
    assert_eq!(second, SettingsChange::HighScoresReset);
    assert!(scores.to_lines().is_empty());
    assert_eq!(menu.value_of(SettingsMenu::RESET_HIGH_SCORES_ROW, &settings), "Cleared");
}

#[test]
fn moving_away_disarms_the_reset() {
    let mut scores = HighScoreTable::new();
    scores.insert(Difficulty::Ace, "ACE", 900, 2);
    let mut settings = GameSettings::new();
    let mut menu = SettingsMenu::new();
    menu.activate(SettingsMenu::RESET_HIGH_SCORES_ROW, &mut scores);
    menu.adjust(SettingsMenu::MASTER_VOLUME_ROW, 1, &mut settings);
    let after_adjust = menu.activate(SettingsMenu::RESET_HIGH_SCORES_ROW, &mut scores);
    assert_eq!(after_adjust, SettingsChange::ResetArmed);
    assert_eq!(scores.entries_for(Difficulty::Ace).len(), 1);
}

#[test]
fn activate_does_nothing_on_the_other_rows() {
    let mut scores = HighScoreTable::new();
    assert_eq!(SettingsMenu::new().activate(SettingsMenu::MASTER_VOLUME_ROW, &mut scores), SettingsChange::None);
}

#[test]
fn every_row_has_a_label_and_a_value() {
    let menu = SettingsMenu::new();
    let settings = GameSettings::new();
    for row in 0..SettingsMenu::ROW_COUNT {
        assert!(!SettingsMenu::label_of(row).trim().is_empty(), "row {row}");
        assert!(!menu.value_of(row, &settings).trim().is_empty(), "row {row}");
    }
}

// Added.

#[test]
fn the_rows_show_the_documented_texts() {
    let menu = SettingsMenu::new();
    let settings = GameSettings::new();
    let values: Vec<String> = (0..SettingsMenu::ROW_COUNT).map(|row| menu.value_of(row, &settings)).collect();
    assert_eq!(
        values,
        vec!["80%", "60%", "80%", "Classic - A fire, B bomb", "Ship 1 - blue", "Pilot", "Confirm to clear"]
    );
    let labels: Vec<&str> = (0..SettingsMenu::ROW_COUNT).map(SettingsMenu::label_of).collect();
    assert_eq!(
        labels,
        vec!["Master volume", "Music volume", "Effects volume", "Gamepad buttons", "Default ship", "Default difficulty", "Reset high scores"]
    );
    assert_eq!(SettingsMenu::ship_name(1, 2), "Ship 2 - orange");
}

#[test]
fn a_zero_delta_changes_nothing_and_open_disarms() {
    let mut settings = GameSettings::new();
    let mut scores = HighScoreTable::new();
    let mut menu = SettingsMenu::new();
    assert_eq!(menu.adjust(SettingsMenu::MASTER_VOLUME_ROW, 0, &mut settings), SettingsChange::None);
    assert_eq!(settings.master_volume(), 0.8);
    menu.activate(SettingsMenu::RESET_HIGH_SCORES_ROW, &mut scores);
    assert!(menu.reset_armed());
    menu.open();
    assert!(!menu.reset_armed());
    assert!(!menu.reset_done());
}

#[test]
fn volume_steps_land_on_whole_tenths() {
    let mut settings = GameSettings::new();
    let mut menu = SettingsMenu::new();
    for _ in 0..3 {
        menu.adjust(SettingsMenu::MUSIC_VOLUME_ROW, -1, &mut settings);
    }
    assert_eq!(settings.music_volume(), 0.3);
    assert_eq!(menu.value_of(SettingsMenu::MUSIC_VOLUME_ROW, &settings), "30%");
}

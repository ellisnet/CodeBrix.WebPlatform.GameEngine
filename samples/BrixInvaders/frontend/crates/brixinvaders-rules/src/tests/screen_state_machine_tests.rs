//! Tests of [`crate::ScreenStateMachine`]: the screen flow, its menus and its commands.

use super::support::panics;
use crate::{
    Difficulty, GameScreen, MenuInput, PauseMenuItem, ScreenCommand, ScreenCommandKind, ScreenStateMachine, TitleMenuItem,
};

const FRAME: f64 = 1.0 / 60.0;

const CONFIRM: MenuInput = MenuInput { confirm: true, ..MenuInput::NONE };
const BACK: MenuInput = MenuInput { back: true, ..MenuInput::NONE };
const UP: MenuInput = MenuInput { up: true, ..MenuInput::NONE };
const DOWN: MenuInput = MenuInput { down: true, ..MenuInput::NONE };
const LEFT: MenuInput = MenuInput { left: true, ..MenuInput::NONE };
const RIGHT: MenuInput = MenuInput { right: true, ..MenuInput::NONE };
const PAUSE: MenuInput = MenuInput { pause: true, ..MenuInput::NONE };
const START: MenuInput = MenuInput { start: true, ..MenuInput::NONE };
const LINK: MenuInput = MenuInput { kenney_link: true, ..MenuInput::NONE };
const OTHER: MenuInput = MenuInput { other: true, ..MenuInput::NONE };

fn at_title() -> ScreenStateMachine {
    let mut machine = ScreenStateMachine::default();
    machine.notify_splash_complete();
    machine
}

fn wait(machine: &mut ScreenStateMachine, seconds: f64) {
    let frames = (seconds / FRAME).ceil() as i32;
    for _ in 0..frames {
        machine.update(FRAME, MenuInput::NONE);
    }
}

fn at_playing() -> ScreenStateMachine {
    let mut machine = at_title();
    machine.update(FRAME, CONFIRM);
    machine.update(FRAME, CONFIRM);
    machine.update(FRAME, CONFIRM);
    wait(&mut machine, ScreenStateMachine::BRIEFING_MIN_SECONDS);
    machine.update(FRAME, CONFIRM);
    machine
}

fn has(machine: &ScreenStateMachine, kind: ScreenCommandKind) -> bool {
    machine.commands().iter().any(|c| c.kind == kind)
}

fn single(machine: &ScreenStateMachine, kind: ScreenCommandKind) -> ScreenCommand {
    let found: Vec<&ScreenCommand> = machine.commands().iter().filter(|c| c.kind == kind).collect();
    assert_eq!(found.len(), 1, "{kind:?}");
    found[0].clone()
}

#[test]
fn the_machine_starts_on_the_splash() {
    let machine = ScreenStateMachine::default();
    assert_eq!(machine.current_screen(), GameScreen::Splash);
    assert_eq!(machine.difficulty(), Difficulty::Pilot);
}

#[test]
fn notify_splash_complete_goes_to_the_title() {
    let mut machine = ScreenStateMachine::default();
    machine.notify_splash_complete();
    assert_eq!(machine.current_screen(), GameScreen::Title);
    assert_eq!(machine.previous_screen(), GameScreen::Splash);
    assert_eq!(machine.commands(), &[ScreenCommand::with_value(ScreenCommandKind::ScreenChanged, GameScreen::Title.index())]);
}

#[test]
fn confirm_skips_the_splash() {
    let mut machine = ScreenStateMachine::default();
    machine.update(FRAME, CONFIRM);
    assert_eq!(machine.current_screen(), GameScreen::Title);
}

#[test]
fn the_splash_times_out_to_the_title() {
    let mut machine = ScreenStateMachine::default();
    wait(&mut machine, ScreenStateMachine::SPLASH_MAX_SECONDS + FRAME);
    assert_eq!(machine.current_screen(), GameScreen::Title);
}

#[test]
fn title_cursor_wraps_both_ways() {
    let mut machine = at_title();
    machine.update(FRAME, UP);
    let after_up = machine.title_cursor();
    machine.update(FRAME, DOWN);
    assert_eq!(after_up, TitleMenuItem::Quit);
    assert_eq!(machine.title_cursor(), TitleMenuItem::Play);
}

#[test]
fn quit_on_the_title_asks_the_host_to_close_and_stays_on_the_title() {
    let mut machine = at_title();
    for _ in 0..4 {
        machine.update(FRAME, DOWN);
    }
    machine.update(FRAME, CONFIRM);
    assert_eq!(machine.title_cursor(), TitleMenuItem::Quit);
    assert_eq!(machine.current_screen(), GameScreen::Title);
    assert_eq!(machine.commands(), &[ScreenCommand::new(ScreenCommandKind::QuitGame)]);
}

#[test]
fn title_menu_items_open_their_screens() {
    for (downs, expected) in
        [(0, GameScreen::ShipSelect), (1, GameScreen::HighScores), (2, GameScreen::Settings), (3, GameScreen::Credits)]
    {
        let mut machine = at_title();
        for _ in 0..downs {
            machine.update(FRAME, DOWN);
        }
        machine.update(FRAME, CONFIRM);
        assert_eq!(machine.current_screen(), expected);
    }
}

#[test]
fn start_also_confirms_on_the_title() {
    let mut machine = at_title();
    machine.update(FRAME, START);
    assert_eq!(machine.current_screen(), GameScreen::ShipSelect);
}

#[test]
fn attract_mode_starts_after_fifteen_idle_seconds_on_the_title() {
    let mut machine = at_title();
    wait(&mut machine, ScreenStateMachine::ATTRACT_IDLE_SECONDS - 0.1);
    let before = machine.current_screen();
    wait(&mut machine, 0.2);
    assert_eq!(before, GameScreen::Title);
    assert_eq!(machine.current_screen(), GameScreen::Attract);
}

#[test]
fn attract_mode_start_is_announced() {
    let mut machine = at_title();
    wait(&mut machine, ScreenStateMachine::ATTRACT_IDLE_SECONDS - FRAME);
    let mut commands_seen = false;
    for _ in 0..30 {
        if machine.current_screen() != GameScreen::Title {
            break;
        }
        machine.update(FRAME, MenuInput::NONE);
        commands_seen = has(&machine, ScreenCommandKind::StartAttract);
    }
    assert!(commands_seen);
}

#[test]
fn input_on_the_title_resets_the_idle_timer() {
    let mut machine = at_title();
    wait(&mut machine, 10.0);
    machine.update(FRAME, OTHER);
    wait(&mut machine, 10.0);
    assert_eq!(machine.current_screen(), GameScreen::Title);
}

#[test]
fn any_input_returns_from_attract_to_the_title() {
    let mut machine = at_title();
    wait(&mut machine, ScreenStateMachine::ATTRACT_IDLE_SECONDS + 0.1);
    machine.update(FRAME, OTHER);
    assert_eq!(machine.current_screen(), GameScreen::Title);
    assert!(has(&machine, ScreenCommandKind::StopAttract));
}

#[test]
fn attract_mode_times_out_to_the_title() {
    let mut machine = at_title();
    wait(&mut machine, ScreenStateMachine::ATTRACT_IDLE_SECONDS + 0.1);
    wait(&mut machine, ScreenStateMachine::ATTRACT_MAX_SECONDS + 0.1);
    assert_eq!(machine.current_screen(), GameScreen::Title);
}

#[test]
fn notify_attract_ended_returns_to_the_title() {
    let mut machine = at_title();
    wait(&mut machine, ScreenStateMachine::ATTRACT_IDLE_SECONDS + 0.1);
    machine.notify_attract_ended();
    assert_eq!(machine.current_screen(), GameScreen::Title);
    assert!(has(&machine, ScreenCommandKind::StopAttract));
}

#[test]
fn ship_select_cycles_three_shapes_and_four_colours_with_wrap() {
    let mut machine = at_title();
    machine.update(FRAME, CONFIRM);
    machine.update(FRAME, LEFT);
    let shape_after_left = machine.ship_shape();
    machine.update(FRAME, RIGHT);
    machine.update(FRAME, RIGHT);
    machine.update(FRAME, UP);
    let colour_after_up = machine.ship_colour();
    machine.update(FRAME, DOWN);
    machine.update(FRAME, DOWN);
    assert_eq!(shape_after_left, 2);
    assert_eq!(machine.ship_shape(), 1);
    assert_eq!(colour_after_up, 3);
    assert_eq!(machine.ship_colour(), 1);
}

#[test]
fn ship_select_back_returns_to_the_title_and_confirm_goes_to_difficulty() {
    let mut back_machine = at_title();
    back_machine.update(FRAME, CONFIRM);
    let mut confirm_machine = at_title();
    confirm_machine.update(FRAME, CONFIRM);
    back_machine.update(FRAME, BACK);
    confirm_machine.update(FRAME, CONFIRM);
    assert_eq!(back_machine.current_screen(), GameScreen::Title);
    assert_eq!(confirm_machine.current_screen(), GameScreen::DifficultySelect);
}

#[test]
fn difficulty_select_cycles_levels_and_back_returns_to_ship_select() {
    let mut machine = at_title();
    machine.update(FRAME, CONFIRM);
    machine.update(FRAME, CONFIRM);
    machine.update(FRAME, DOWN);
    machine.update(FRAME, DOWN);
    let after_two_downs = machine.difficulty();
    machine.update(FRAME, DOWN);
    let wrapped = machine.difficulty();
    machine.update(FRAME, BACK);
    assert_eq!(after_two_downs, Difficulty::Legend);
    assert_eq!(wrapped, Difficulty::Cadet);
    assert_eq!(machine.current_screen(), GameScreen::ShipSelect);
}

#[test]
fn the_start_sector_is_limited_to_the_unlocked_sector() {
    let mut machine = at_title();
    machine.set_unlocked_sector(Difficulty::Pilot, 3);
    machine.update(FRAME, CONFIRM);
    machine.update(FRAME, CONFIRM);
    for _ in 0..6 {
        machine.update(FRAME, RIGHT);
    }
    let highest = machine.start_sector();
    machine.update(FRAME, DOWN);
    let after_switching_to_locked_level = machine.start_sector();
    assert_eq!(highest, 3);
    assert_eq!(after_switching_to_locked_level, 1);
}

#[test]
fn confirming_the_difficulty_starts_a_new_game_at_the_briefing() {
    let mut machine = at_title();
    machine.set_unlocked_sector(Difficulty::Pilot, 2);
    machine.update(FRAME, CONFIRM);
    machine.update(FRAME, CONFIRM);
    machine.update(FRAME, RIGHT);
    machine.update(FRAME, CONFIRM);
    assert_eq!(machine.current_screen(), GameScreen::SectorBriefing);
    assert_eq!(machine.current_sector(), 2);
    assert!(machine.commands().iter().any(|c| c.kind == ScreenCommandKind::StartNewGame && c.value == 2));
}

#[test]
fn the_briefing_ignores_confirm_for_the_first_second_then_begins_the_sector() {
    let mut machine = at_title();
    machine.update(FRAME, CONFIRM);
    machine.update(FRAME, CONFIRM);
    machine.update(FRAME, CONFIRM);
    machine.update(FRAME, CONFIRM);
    let early = machine.current_screen();
    wait(&mut machine, ScreenStateMachine::BRIEFING_MIN_SECONDS);
    machine.update(FRAME, CONFIRM);
    assert_eq!(early, GameScreen::SectorBriefing);
    assert_eq!(machine.current_screen(), GameScreen::Playing);
    assert!(machine.commands().iter().any(|c| c.kind == ScreenCommandKind::BeginSector && c.value == 1));
}

#[test]
fn the_kenney_link_opens_from_the_card_screens() {
    for screen in [GameScreen::SectorBriefing, GameScreen::SectorClear, GameScreen::Credits] {
        let mut machine = at_title();
        match screen {
            GameScreen::SectorBriefing => {
                machine.update(FRAME, CONFIRM);
                machine.update(FRAME, CONFIRM);
                machine.update(FRAME, CONFIRM);
            }
            GameScreen::SectorClear => {
                machine = at_playing();
                machine.notify_sector_cleared(1);
            }
            _ => {
                // Up twice: past Quit (the last item) to Credits.
                machine.update(FRAME, UP);
                machine.update(FRAME, UP);
                machine.update(FRAME, CONFIRM);
            }
        }
        machine.update(FRAME, LINK);
        assert_eq!(machine.current_screen(), screen);
        assert!(has(&machine, ScreenCommandKind::OpenKenneyLink), "{screen:?}");
    }
}

#[test]
fn the_kenney_link_does_nothing_on_the_title() {
    let mut machine = at_title();
    machine.update(FRAME, LINK);
    assert!(!has(&machine, ScreenCommandKind::OpenKenneyLink));
}

#[test]
fn pause_or_start_opens_the_pause_overlay() {
    for use_start in [true, false] {
        let mut machine = at_playing();
        machine.update(FRAME, if use_start { START } else { PAUSE });
        assert_eq!(machine.current_screen(), GameScreen::Paused);
        assert_eq!(machine.pause_cursor(), PauseMenuItem::Resume);
        assert!(has(&machine, ScreenCommandKind::PauseGame));
    }
}

#[test]
fn the_pause_overlay_resumes() {
    for input in [PAUSE, START, BACK, CONFIRM] {
        let mut machine = at_playing();
        machine.update(FRAME, PAUSE);
        machine.update(FRAME, input);
        assert_eq!(machine.current_screen(), GameScreen::Playing, "{input:?}");
        assert!(has(&machine, ScreenCommandKind::ResumeGame));
    }
}

#[test]
fn quit_to_title_from_the_pause_overlay_abandons_the_game() {
    let mut machine = at_playing();
    machine.update(FRAME, PAUSE);
    machine.update(FRAME, DOWN);
    machine.update(FRAME, CONFIRM);
    assert_eq!(machine.current_screen(), GameScreen::Title);
    assert!(has(&machine, ScreenCommandKind::AbandonGame));
}

#[test]
fn a_cleared_sector_shows_the_clear_screen_then_the_next_briefing() {
    let mut machine = at_playing();
    machine.notify_sector_cleared(1);
    let screen = machine.current_screen();
    machine.update(FRAME, CONFIRM);
    let early = machine.current_screen();
    wait(&mut machine, ScreenStateMachine::SECTOR_CLEAR_MIN_SECONDS);
    machine.update(FRAME, CONFIRM);
    assert_eq!(screen, GameScreen::SectorClear);
    assert_eq!(early, GameScreen::SectorClear);
    assert_eq!(machine.current_screen(), GameScreen::SectorBriefing);
    assert_eq!(machine.current_sector(), 2);
    assert_eq!(machine.unlocked_sector(Difficulty::Pilot), 2);
}

#[test]
fn unlocks_stop_at_sector_five() {
    let mut machine = at_playing();
    machine.notify_sector_cleared(9);
    assert_eq!(machine.unlocked_sector(Difficulty::Pilot), ScreenStateMachine::MAX_UNLOCKABLE_SECTOR);
}

#[test]
fn a_qualifying_game_over_goes_through_name_entry_to_the_high_scores() {
    let mut machine = at_playing();
    machine.set_last_name("JER");
    machine.notify_game_over(12345, true);
    machine.update(FRAME, CONFIRM);
    let early = machine.current_screen();
    wait(&mut machine, ScreenStateMachine::GAME_OVER_MIN_SECONDS);
    machine.update(FRAME, CONFIRM);
    let entry_screen = machine.current_screen();
    let prefilled = machine.name_entry().name();
    machine.update(FRAME, UP);
    machine.update(FRAME, CONFIRM);
    machine.update(FRAME, CONFIRM);
    machine.update(FRAME, CONFIRM);
    assert_eq!(early, GameScreen::GameOver);
    assert_eq!(entry_screen, GameScreen::HighScoreEntry);
    assert_eq!(prefilled, "JER");
    assert_eq!(machine.current_screen(), GameScreen::HighScores);
    assert!(machine.commands().iter().any(|c| c.kind == ScreenCommandKind::SubmitHighScore && c.text == "KER"));
    assert_eq!(machine.last_name(), "KER");
    assert_eq!(machine.final_score(), 12345);
    assert!(!machine.pending_high_score());
    assert_eq!(machine.high_score_view_difficulty(), Difficulty::Pilot);
}

#[test]
fn a_non_qualifying_game_over_returns_to_the_title() {
    let mut machine = at_playing();
    machine.notify_game_over(10, false);
    wait(&mut machine, ScreenStateMachine::GAME_OVER_MIN_SECONDS);
    machine.update(FRAME, CONFIRM);
    assert_eq!(machine.current_screen(), GameScreen::Title);
}

#[test]
fn the_game_over_screen_moves_on_by_itself() {
    let mut machine = at_playing();
    machine.notify_game_over(10, true);
    wait(&mut machine, ScreenStateMachine::GAME_OVER_AUTO_SECONDS + FRAME);
    assert_eq!(machine.current_screen(), GameScreen::HighScoreEntry);
}

#[test]
fn game_over_from_the_pause_overlay_is_accepted() {
    let mut machine = at_playing();
    machine.update(FRAME, PAUSE);
    machine.notify_game_over(10, false);
    assert_eq!(machine.current_screen(), GameScreen::GameOver);
}

#[test]
fn notifications_are_ignored_on_unrelated_screens() {
    let mut machine = at_title();
    machine.notify_game_over(10, true);
    machine.notify_sector_cleared(1);
    machine.notify_attract_ended();
    machine.notify_splash_complete();
    assert_eq!(machine.current_screen(), GameScreen::Title);
    assert_eq!(machine.unlocked_sector(Difficulty::Pilot), 1);
}

#[test]
fn high_scores_screen_cycles_difficulties_and_returns_to_the_title() {
    let mut machine = at_title();
    machine.update(FRAME, DOWN);
    machine.update(FRAME, CONFIRM);
    machine.update(FRAME, LEFT);
    machine.update(FRAME, LEFT);
    let after_two_lefts = machine.high_score_view_difficulty();
    machine.update(FRAME, RIGHT);
    let after_right = machine.high_score_view_difficulty();
    machine.update(FRAME, BACK);
    assert_eq!(after_two_lefts, Difficulty::Legend);
    assert_eq!(after_right, Difficulty::Cadet);
    assert_eq!(machine.current_screen(), GameScreen::Title);
}

#[test]
fn settings_moves_the_cursor_and_asks_the_game_to_adjust_and_activate() {
    let mut machine = ScreenStateMachine::new(3, Difficulty::Pilot, 0, 0);
    machine.notify_splash_complete();
    machine.update(FRAME, DOWN);
    machine.update(FRAME, DOWN);
    machine.update(FRAME, CONFIRM);
    machine.update(FRAME, UP);
    let wrapped = machine.settings_cursor();
    machine.update(FRAME, LEFT);
    let adjust_down = single(&machine, ScreenCommandKind::AdjustSetting);
    machine.update(FRAME, RIGHT);
    let adjust_up = single(&machine, ScreenCommandKind::AdjustSetting);
    machine.update(FRAME, CONFIRM);
    let activate = single(&machine, ScreenCommandKind::ActivateSetting);
    machine.update(FRAME, BACK);
    assert_eq!(wrapped, 2);
    assert_eq!(adjust_down.value, 2);
    assert_eq!(adjust_down.delta, -1);
    assert_eq!(adjust_up.delta, 1);
    assert_eq!(activate.value, 2);
    assert_eq!(machine.current_screen(), GameScreen::Title);
}

#[test]
fn credits_return_to_the_title() {
    let mut machine = at_title();
    machine.update(FRAME, UP);
    machine.update(FRAME, UP);
    machine.update(FRAME, CONFIRM);
    machine.update(FRAME, BACK);
    assert_eq!(machine.current_screen(), GameScreen::Title);
    assert_eq!(machine.previous_screen(), GameScreen::Credits);
}

#[test]
fn commands_are_cleared_at_the_start_of_every_update() {
    let mut machine = at_title();
    machine.update(FRAME, MenuInput::NONE);
    assert!(machine.commands().is_empty());
}

#[test]
fn constructor_rejects_zero_settings_items() {
    assert!(panics(|| {
        ScreenStateMachine::new(0, Difficulty::Pilot, 0, 0);
    }));
}

#[test]
fn constructor_wraps_ship_defaults() {
    let machine = ScreenStateMachine::new(ScreenStateMachine::DEFAULT_SETTINGS_ITEM_COUNT, Difficulty::Pilot, 4, -1);
    assert_eq!(machine.ship_shape(), 1);
    assert_eq!(machine.ship_colour(), 3);
}

#[test]
fn every_screen_index_round_trips() {
    for screen in GameScreen::ALL {
        assert_eq!(GameScreen::from_index(screen.index()), Some(screen));
    }
    assert_eq!(GameScreen::from_index(14), None);
}

#[test]
fn opening_the_settings_from_the_title_resets_its_cursor() {
    let mut machine = at_title();
    machine.update(FRAME, DOWN);
    machine.update(FRAME, DOWN);
    machine.update(FRAME, CONFIRM);
    machine.update(FRAME, DOWN);
    machine.update(FRAME, BACK);
    machine.update(FRAME, CONFIRM);
    assert_eq!(machine.current_screen(), GameScreen::Settings);
    assert_eq!(machine.settings_cursor(), 0);
}

#[test]
fn the_name_entry_starts_from_the_restored_last_name() {
    let mut machine = at_playing();
    machine.set_last_name("r2d");
    machine.notify_game_over(500, true);
    wait(&mut machine, ScreenStateMachine::GAME_OVER_AUTO_SECONDS + FRAME);
    assert_eq!(machine.name_entry().name(), "R2D");
    assert_eq!(machine.name_entry().cursor(), 0);
}

#[test]
fn a_high_score_submission_names_its_screen_change_after_it() {
    let mut machine = at_playing();
    machine.notify_game_over(500, true);
    wait(&mut machine, ScreenStateMachine::GAME_OVER_AUTO_SECONDS + FRAME);
    for _ in 0..3 {
        machine.update(FRAME, CONFIRM);
    }
    let kinds: Vec<ScreenCommandKind> = machine.commands().iter().map(|c| c.kind).collect();
    assert_eq!(kinds, vec![ScreenCommandKind::SubmitHighScore, ScreenCommandKind::ScreenChanged]);
    assert_eq!(machine.commands()[1].value, GameScreen::HighScores.index());
    assert_eq!(ScreenCommand::new(ScreenCommandKind::QuitGame).to_string(), "QuitGame(value=0, delta=0, text='')");
}

// The browser game's title menu has no Quit (a page cannot close itself).
#[test]
fn a_title_without_quit_wraps_over_four_items_and_never_sends_quit() {
    let mut machine = at_title();
    machine.set_quit_offered(false);
    assert!(!machine.quit_offered());
    assert_eq!(machine.title_items(), &TitleMenuItem::WITHOUT_QUIT);
    machine.update(FRAME, UP);
    assert_eq!(machine.title_cursor(), TitleMenuItem::Credits);
    machine.update(FRAME, DOWN);
    assert_eq!(machine.title_cursor(), TitleMenuItem::Play);
    for _ in 0..4 {
        machine.update(FRAME, DOWN);
        assert!(!has(&machine, ScreenCommandKind::QuitGame));
    }
    assert_eq!(machine.title_cursor(), TitleMenuItem::Play);
}

// Leaving Quit out while the cursor is on it puts the cursor back on Play.
#[test]
fn leaving_quit_out_moves_a_cursor_on_quit_to_play() {
    let mut machine = at_title();
    machine.update(FRAME, UP);
    assert_eq!(machine.title_cursor(), TitleMenuItem::Quit);
    machine.set_quit_offered(false);
    assert_eq!(machine.title_cursor(), TitleMenuItem::Play);
    assert_eq!(machine.title_items().len(), 4);
    machine.set_quit_offered(true);
    assert_eq!(machine.title_items(), &TitleMenuItem::ALL);
}

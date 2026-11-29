//! The painter of every screen of the rules' screen flow, as the desktop game's screens draw
//! them: the splash, the title, attract mode, ship select, difficulty select, the sector
//! briefing, play, the pause menu, sector clear, game over, the name entry, the high scores, the
//! settings and the credits. Each takes the seconds since its screen opened.

use brixinvaders_rules::{
    difficulty_table, sector_rules, Difficulty, EnemyColour, EnemyRole, GameScreen, GameSetup, InputDevice, NameEntry,
    PauseMenuItem, Scoring, ScreenStateMachine, SectorFeatures, SettingsMenu, TitleMenuItem,
};
use codebrix_gameengine::draw::TextAlign;

use super::kenney_card;
use super::prompts;
use super::ui::{self, CENTER_X};
use super::PaintContext;
use crate::assets::keys::SpaceBackground;
use crate::credits::{CreditsLine, CreditsLineStyle, CREDIT_LINE};
use crate::hud;
use crate::palette;
use crate::rendering::frame::{Face, FrameLists, Layer};
use crate::rendering::playfield_painter::{paint_enemy, paint_ship};
use crate::rendering::splash::GAME_TITLE;
use crate::rendering::sprite_catalog;
use crate::session::game_session::{GameSession, SETTINGS_ROW_COUNT};

/// The title menu's row texts, by item.
pub fn title_item_text(item: TitleMenuItem) -> &'static str {
    match item {
        TitleMenuItem::Play => "PLAY",
        TitleMenuItem::HighScores => "HIGH SCORES",
        TitleMenuItem::Settings => "SETTINGS",
        TitleMenuItem::Credits => "CREDITS",
        TitleMenuItem::Quit => "QUIT",
    }
}

/// Whether a screen has a painter here (all of them do).
pub fn has_painter(screen: GameScreen) -> bool {
    match screen {
        GameScreen::Splash
        | GameScreen::Title
        | GameScreen::Attract
        | GameScreen::ShipSelect
        | GameScreen::DifficultySelect
        | GameScreen::SectorBriefing
        | GameScreen::Playing
        | GameScreen::Paused
        | GameScreen::SectorClear
        | GameScreen::GameOver
        | GameScreen::HighScoreEntry
        | GameScreen::HighScores
        | GameScreen::Settings
        | GameScreen::Credits => true,
    }
}

/// Draws a screen.
pub fn paint(screen: GameScreen, open_time: f64, credits: &[CreditsLine], context: &mut PaintContext<'_>) {
    match screen {
        GameScreen::Splash => splash(context),
        GameScreen::Title => title(context, open_time),
        GameScreen::Attract => attract(context, open_time),
        GameScreen::ShipSelect => ship_select(context, open_time),
        GameScreen::DifficultySelect => difficulty_select(context),
        GameScreen::SectorBriefing => sector_briefing(context, open_time),
        GameScreen::Playing => playing(context, open_time),
        GameScreen::Paused => paused(context),
        GameScreen::SectorClear => sector_clear(context, open_time),
        GameScreen::GameOver => game_over(context, open_time),
        GameScreen::HighScoreEntry => high_score_entry(context, open_time),
        GameScreen::HighScores => high_scores(context),
        GameScreen::Settings => settings(context),
        GameScreen::Credits => credits_screen(context, credits),
    }
}

/// A one-line description of a difficulty level ("4 lives - 3 bombs - score x1").
pub fn describe_difficulty(level: Difficulty) -> String {
    let settings = difficulty_table::for_level(level);
    format!("{} lives - {} bombs - score {}", settings.lives, settings.starting_bombs, difficulty_table::multiplier_text(level))
}

/// The "new in this sector" text for a design's features.
pub fn describe_features(features: SectorFeatures) -> String {
    let names = [
        (SectorFeatures::UFO, "BONUS UFO"),
        (SectorFeatures::DIVERS, "DIVING RAIDERS"),
        (SectorFeatures::SHIELDED, "SHIELDED SHIPS"),
        (SectorFeatures::METEOR_SHOWERS, "METEOR SHOWERS"),
        (SectorFeatures::HOMING_MISSILES, "HOMING MISSILES"),
        (SectorFeatures::SPLIT_FORMATION, "SPLIT FORMATIONS"),
    ];
    let parts: Vec<&str> = names.iter().filter(|(f, _)| features.contains(*f)).map(|(_, n)| *n).collect();
    if parts.is_empty() {
        String::new()
    } else {
        format!("NEW: {}", parts.join(" + "))
    }
}

/// The name entry's control hints in the glyph set of the device; `cursor` is the letter under
/// the cursor, 0..2 (confirm finishes on the last).
pub fn name_entry_footer(device: InputDevice, cursor: usize) -> String {
    let navigate = if device == InputDevice::Gamepad {
        format!("{} {}", prompts::navigate(device), prompts::move_ship(device))
    } else {
        prompts::navigate(device).to_string()
    };
    let confirm = if cursor >= NameEntry::LENGTH - 1 { "Done" } else { "Next" };
    format!(
        "{navigate} Up/Down letter (hold to scroll), Left/Right move    {} {confirm}    {} Previous",
        prompts::confirm(device),
        prompts::back(device)
    )
}

/// The play footer (`[A/D] Move    [SPACE] Fire    [SHIFT] Bomb    [ESC] Pause` on the keyboard).
pub fn play_footer(context: &PaintContext<'_>) -> String {
    let (d, p) = (context.device, context.profile);
    format!(
        "{} Move    {} Fire    {} Bomb    {} Pause",
        prompts::move_ship(d),
        prompts::fire(d, p),
        prompts::bomb(d, p),
        prompts::pause(d)
    )
}

/// Draws the drifting title fleet (the title and the credits).
pub fn paint_fleet(frame: &mut FrameLists, time: f64) {
    let sway = (time * 0.45).sin() * 150.0;
    let descent = (time * 9.0) % 260.0;
    let (columns, rows) = (9, 4);
    for row in 0..rows {
        for column in 0..columns {
            let x = CENTER_X + sway + ((f64::from(column) - (f64::from(columns - 1) / 2.0)) * 84.0);
            let y = 150.0 + descent + f64::from(row) * 62.0 - 130.0;
            let alpha = ((y - 40.0) / 80.0).clamp(0.0, 1.0) * ((560.0 - y) / 90.0).clamp(0.0, 1.0);
            if alpha <= 0.0 {
                continue;
            }
            let role = EnemyRole::ALL[((row + column) % 5) as usize];
            let colour = EnemyColour::ALL[(3 - row) as usize];
            let bob = ((time * 2.0) + f64::from(column)).sin() * 5.0;
            paint_enemy(frame, Layer::World, role, colour, x, y + bob, 48.0, ((time * 1.5) + f64::from(row)).sin() * 6.0, alpha * 0.9);
        }
    }
}

fn splash(c: &mut PaintContext<'_>) {
    c.playfield.star_speed = 0.4;
    c.playfield.paint_backdrop(c.frame, SpaceBackground::Black, None, 0.0, 0.0, 0.0, 1.0);
    ui::footer(c.frame, &format!("{} Skip", prompts::confirm(c.device)));
}

fn title(c: &mut PaintContext<'_>, open_time: f64) {
    let time = c.time();
    c.playfield.star_speed = 0.35;
    c.playfield.paint_backdrop(c.frame, SpaceBackground::DarkPurple, Some(sprite_catalog::planet(7)), CENTER_X, 900.0, 1000.0, 0.95);
    paint_fleet(c.frame, time);
    let pulse = 0.85 + (0.15 * (open_time * 2.0).sin());
    c.frame.text(GAME_TITLE, CENTER_X + 4.0, 134.0, Face::Future, 84.0, 0xB000_0000, TextAlign::Center, 1.0);
    c.frame.text(GAME_TITLE, CENTER_X, 130.0, Face::Future, 84.0, palette::ACCENT, TextAlign::Center, pulse);
    c.frame.centred("DEFEND THE SECTORS", CENTER_X, 190.0, Face::Thin, 20.0, palette::TEXT);
    let screens = c.session.screens();
    let best = c.session.high_scores().best_score(screens.difficulty());
    if best > 0 {
        let text = format!("BEST ON {}: {}", screens.difficulty().name().to_uppercase(), ui::format_score(best));
        c.frame.centred(&text, CENTER_X, 226.0, Face::Future, 16.0, palette::GOLD);
    }
    let items = screens.title_items();
    let panel_height = 30.0 + 60.0 * items.len() as f64;
    ui::panel(c.frame, CENTER_X, 280.0 + panel_height / 2.0, 480.0, panel_height, 0.85);
    for (i, item) in items.iter().enumerate() {
        ui::menu_row(c.frame, title_item_text(*item), CENTER_X, 310.0 + i as f64 * 60.0, screens.title_cursor() == *item, time);
    }
    c.frame.centred(CREDIT_LINE, CENTER_X, 634.0, Face::Thin, 14.0, palette::TEXT);
    ui::footer(c.frame, &format!("{} Choose    {} Select", prompts::navigate(c.device), prompts::confirm(c.device)));
    ui::message(c.frame, c.session);
}

fn attract(c: &mut PaintContext<'_>, open_time: f64) {
    let Some(demo) = c.session.attract() else { return };
    let time = c.time();
    c.playfield.star_speed = 1.0;
    c.playfield.paint_game(c.frame, demo, time);
    hud::paint(c.frame, demo, time);
    let alpha = 0.6 + (0.4 * (open_time * 3.0).sin());
    c.frame.text("DEMO", CENTER_X, 150.0, Face::Future, 48.0, palette::ACCENT, TextAlign::Center, alpha);
    let any = if c.device == InputDevice::Touch { "TAP OR PRESS ANY KEY OR BUTTON" } else { "PRESS ANY KEY OR BUTTON" };
    c.frame.centred(any, CENTER_X, 196.0, Face::Future, 18.0, palette::TEXT);
}

fn ship_select(c: &mut PaintContext<'_>, open_time: f64) {
    let time = c.time();
    let (shape_now, colour_now) = (c.session.screens().ship_shape(), c.session.screens().ship_colour());
    c.playfield.star_speed = 0.6;
    c.playfield.paint_backdrop(c.frame, SpaceBackground::Blue, Some(sprite_catalog::planet(2)), 1100.0, 620.0, 520.0, 0.8);
    ui::heading(c.frame, "CHOOSE YOUR SHIP", 90.0, 44.0);
    for shape in 0..GameSetup::SHIP_SHAPE_COUNT {
        let x = CENTER_X + f64::from(shape - 1) * 300.0;
        let selected = shape == shape_now;
        ui::panel(c.frame, x, 330.0, 240.0, 250.0, if selected { 1.0 } else { 0.55 });
        let scale = if selected { 2.0 + (0.08 * (open_time * 3.0).sin()) } else { 1.4 };
        paint_ship(c.frame, Layer::Overlay, shape, colour_now, x, 320.0, scale, time);
        c.frame.centred(&format!("SHIP {}", shape + 1), x, 430.0, Face::Future, 20.0, if selected { palette::ACCENT } else { palette::DIM });
    }
    for colour in 0..GameSetup::SHIP_COLOUR_COUNT {
        let x = CENTER_X + (f64::from(colour) - 1.5) * 110.0;
        let selected = colour == colour_now;
        let (w, h, a) = if selected { (52.0, 40.0, 1.0) } else { (36.0, 28.0, 0.5) };
        c.frame.image(Layer::Overlay, &sprite_catalog::life_icon(shape_now, colour), x, 530.0, w, h, 0.0, a);
    }
    c.frame.centred(&SettingsMenu::ship_name(shape_now, colour_now).to_uppercase(), CENTER_X, 590.0, Face::Future, 22.0, palette::TEXT);
    let footer = format!(
        "{} Left/Right hull, Up/Down colour    {} Next    {} Back",
        prompts::navigate(c.device),
        prompts::confirm(c.device),
        prompts::back(c.device)
    );
    ui::footer(c.frame, &footer);
}

fn difficulty_select(c: &mut PaintContext<'_>) {
    let time = c.time();
    let screens = c.session.screens();
    c.playfield.star_speed = 0.6;
    c.playfield.paint_backdrop(c.frame, SpaceBackground::Purple, Some(sprite_catalog::planet(4)), 180.0, 600.0, 460.0, 0.8);
    ui::heading(c.frame, "CHOOSE DIFFICULTY", 90.0, 44.0);
    ui::panel(c.frame, CENTER_X, 330.0, 620.0, 330.0, 0.85);
    let mut y = 210.0;
    for level in Difficulty::ALL {
        let selected = level == screens.difficulty();
        ui::menu_row(c.frame, &level.name().to_uppercase(), CENTER_X, y, selected, time);
        c.frame.centred(&describe_difficulty(level), CENTER_X, y + 28.0, Face::Thin, 13.0, if selected { palette::TEXT } else { palette::DIM });
        y += 78.0;
    }
    let unlocked = screens.unlocked_sector(screens.difficulty());
    let sector_text = if unlocked > 1 {
        format!("START AT SECTOR  < {} >   ({unlocked} unlocked)", screens.start_sector())
    } else {
        "START AT SECTOR 1   (clear sectors to unlock more)".to_string()
    };
    c.frame.centred(&sector_text, CENTER_X, 540.0, Face::Future, 18.0, palette::GOLD);
    c.frame.centred(&sector_rules::name_of(screens.start_sector()).to_uppercase(), CENTER_X, 572.0, Face::Thin, 16.0, palette::TEXT);
    let footer = format!(
        "{} Up/Down level, Left/Right sector    {} Launch    {} Back",
        prompts::navigate(c.device),
        prompts::confirm(c.device),
        prompts::back(c.device)
    );
    ui::footer(c.frame, &footer);
}

fn sector_briefing(c: &mut PaintContext<'_>, open_time: f64) {
    let sector = c.session.screens().current_sector();
    c.playfield.star_speed = 0.8;
    c.playfield.paint_backdrop(c.frame, sprite_catalog::sector_background(sector), Some(sprite_catalog::sector_planet(sector)), CENTER_X, 300.0, 560.0, 0.9);
    c.frame.centred(&format!("SECTOR {sector}"), CENTER_X, 70.0, Face::Future, 24.0, palette::DIM);
    ui::heading(c.frame, &sector_rules::name_of(sector).to_uppercase(), 118.0, 50.0);
    let features = describe_features(sector_rules::introduced_by(sector_rules::design_of(sector)));
    c.frame.centred(&features, CENTER_X, 176.0, Face::Future, 20.0, palette::GOLD);
    ui::panel(c.frame, CENTER_X, 236.0, 1000.0, 64.0, 0.8);
    c.frame.centred(&sector_rules::briefing_of(sector), CENTER_X, 236.0, Face::Thin, 16.0, palette::TEXT);
    kenney_card::paint(c, CENTER_X, 440.0);
    let ready = open_time >= ScreenStateMachine::BRIEFING_MIN_SECONDS;
    let alpha = if ready { 0.6 + (0.4 * (open_time * 4.0).sin()) } else { 0.3 };
    let launch = format!("{} LAUNCH", prompts::confirm(c.device));
    c.frame.text(&launch, CENTER_X, 610.0, Face::Future, 26.0, palette::ACCENT, TextAlign::Center, alpha);
    let footer = play_footer(c);
    ui::footer(c.frame, &footer);
    ui::message(c.frame, c.session);
}

fn playing(c: &mut PaintContext<'_>, open_time: f64) {
    let Some(game) = c.session.game() else { return };
    let time = c.time();
    c.playfield.star_speed = 1.0;
    c.playfield.paint_game(c.frame, game, time);
    hud::paint(c.frame, game, time);
    if open_time < 4.0 && game.wave() <= 1 {
        let footer = play_footer(c);
        ui::footer(c.frame, &footer);
    }
}

fn paused(c: &mut PaintContext<'_>) {
    let time = c.time();
    if let Some(game) = c.session.game() {
        c.playfield.star_speed = 0.0;
        c.playfield.paint_game(c.frame, game, time);
        hud::paint(c.frame, game, time);
    }
    ui::veil(c.frame, 0.8);
    ui::heading(c.frame, "PAUSED", 250.0, 56.0);
    let cursor = c.session.screens().pause_cursor();
    ui::menu_row(c.frame, "RESUME", CENTER_X, 350.0, cursor == PauseMenuItem::Resume, time);
    ui::menu_row(c.frame, "QUIT TO TITLE", CENTER_X, 420.0, cursor == PauseMenuItem::QuitToTitle, time);
    let footer = format!(
        "{} Choose    {} Select    {} Resume",
        prompts::navigate(c.device),
        prompts::confirm(c.device),
        if c.device == InputDevice::Touch { prompts::back(c.device) } else { prompts::pause(c.device) }
    );
    ui::footer(c.frame, &footer);
}

fn sector_clear(c: &mut PaintContext<'_>, open_time: f64) {
    let time = c.time();
    let sector = c.session.screens().current_sector();
    if let Some(game) = c.session.game() {
        c.playfield.star_speed = 1.6;
        c.playfield.paint_game(c.frame, game, time);
    }
    ui::veil(c.frame, 0.55);
    ui::heading(c.frame, &format!("SECTOR {sector} CLEAR"), 100.0, 52.0);
    let bonus = format!("SECTOR BONUS {}", ui::format_score(i64::from(Scoring::sector_clear_bonus(sector))));
    c.frame.centred(&bonus, CENTER_X, 160.0, Face::Future, 22.0, palette::GOOD);
    if let Some(game) = c.session.game() {
        c.frame.centred(&format!("SCORE {}", ui::format_score(game.score())), CENTER_X, 200.0, Face::Future, 26.0, palette::GOLD);
        c.frame.centred(&format!("BEST CHAIN {}", game.scoring().best_chain()), CENTER_X, 236.0, Face::Thin, 16.0, palette::TEXT);
    }
    kenney_card::paint(c, CENTER_X, 430.0);
    let ready = open_time >= ScreenStateMachine::SECTOR_CLEAR_MIN_SECONDS;
    let alpha = if ready { 0.6 + (0.4 * (open_time * 4.0).sin()) } else { 0.3 };
    let next = format!("{} NEXT SECTOR: {}", prompts::confirm(c.device), sector_rules::name_of(sector + 1).to_uppercase());
    c.frame.text(&next, CENTER_X, 610.0, Face::Future, 22.0, palette::ACCENT, TextAlign::Center, alpha);
    ui::message(c.frame, c.session);
}

fn game_over(c: &mut PaintContext<'_>, open_time: f64) {
    let time = c.time();
    let screens = c.session.screens();
    if let Some(game) = c.session.game() {
        c.playfield.star_speed = 0.3;
        c.playfield.paint_game(c.frame, game, time);
    }
    ui::veil(c.frame, (open_time / 1.5).min(1.0));
    ui::heading(c.frame, "GAME OVER", 250.0, 72.0);
    c.frame.centred(&format!("FINAL SCORE {}", ui::format_score(screens.final_score())), CENTER_X, 340.0, Face::Future, 30.0, palette::GOLD);
    if let Some(game) = c.session.game() {
        let line = format!("SECTOR {} - {}", game.sector(), game.setup().difficulty().name().to_uppercase());
        c.frame.centred(&line, CENTER_X, 384.0, Face::Thin, 18.0, palette::TEXT);
    }
    if screens.pending_high_score() {
        c.frame.centred("A NEW HIGH SCORE!", CENTER_X, 440.0, Face::Future, 28.0, palette::GOOD);
    }
    if open_time >= ScreenStateMachine::GAME_OVER_MIN_SECONDS {
        ui::footer(c.frame, &format!("{} Continue", prompts::confirm(c.device)));
    }
}

fn high_score_entry(c: &mut PaintContext<'_>, open_time: f64) {
    let screens = c.session.screens();
    let entry = screens.name_entry();
    c.playfield.star_speed = 0.5;
    c.playfield.paint_backdrop(c.frame, SpaceBackground::DarkPurple, Some(sprite_catalog::planet(9)), 1080.0, 560.0, 480.0, 0.8);
    ui::heading(c.frame, "NEW HIGH SCORE", 120.0, 52.0);
    c.frame.centred(&ui::format_score(screens.final_score()), CENTER_X, 190.0, Face::Future, 34.0, palette::GOLD);
    c.frame.centred(&format!("ON {}", screens.difficulty().name().to_uppercase()), CENTER_X, 230.0, Face::Thin, 16.0, palette::TEXT);
    for i in 0..NameEntry::LENGTH {
        let x = CENTER_X + (i as f64 - 1.0) * 110.0;
        let selected = i == entry.cursor() && !entry.is_complete();
        c.frame.rectangle(
            Layer::Overlay,
            x,
            360.0,
            90.0,
            110.0,
            if selected { palette::HIGHLIGHT } else { palette::PANEL },
            if selected { palette::ACCENT } else { palette::PANEL_EDGE },
            if selected { 3.0 } else { 2.0 },
            10.0,
            1.0,
        );
        c.frame.centred(&entry.letter_at(i).to_string(), x, 362.0, Face::Future, 64.0, if selected { palette::TEXT } else { palette::DIM });
        if selected {
            let bob = (open_time * 6.0).sin() * 3.0;
            c.frame.centred("^", x, 296.0 - bob, Face::Future, 22.0, palette::ACCENT);
            c.frame.centred("v", x, 428.0 + bob, Face::Future, 22.0, palette::ACCENT);
        }
    }
    ui::footer(c.frame, &name_entry_footer(c.device, entry.cursor()));
}

fn high_scores(c: &mut PaintContext<'_>) {
    let session: &GameSession = c.session;
    let shown = session.screens().high_score_view_difficulty();
    c.playfield.star_speed = 0.5;
    c.playfield.paint_backdrop(c.frame, SpaceBackground::Blue, Some(sprite_catalog::planet(5)), 150.0, 150.0, 360.0, 0.7);
    ui::heading(c.frame, "HIGH SCORES", 70.0, 44.0);
    let mut tab_x = CENTER_X - 330.0;
    for level in Difficulty::ALL {
        let selected = level == shown;
        c.frame.rectangle(
            Layer::Overlay,
            tab_x,
            130.0,
            200.0,
            40.0,
            if selected { palette::HIGHLIGHT } else { palette::PANEL },
            if selected { palette::ACCENT } else { palette::PANEL_EDGE },
            if selected { 2.0 } else { 1.0 },
            8.0,
            1.0,
        );
        c.frame.centred(&level.name().to_uppercase(), tab_x, 131.0, Face::Future, 18.0, if selected { palette::TEXT } else { palette::DIM });
        tab_x += 220.0;
    }
    ui::panel(c.frame, CENTER_X, 400.0, 760.0, 470.0, 0.85);
    let entries = session.high_scores().entries_for(shown);
    if entries.is_empty() {
        c.frame.centred("NO SCORES YET - GO AND SET ONE", CENTER_X, 400.0, Face::Future, 20.0, palette::DIM);
    }
    let highlight = if shown == session.screens().difficulty() { session.last_high_score_rank() } else { None };
    for (i, entry) in entries.iter().enumerate() {
        let y = 190.0 + i as f64 * 42.0;
        let colour = if Some(i) == highlight {
            palette::GOOD
        } else if i == 0 {
            palette::GOLD
        } else {
            palette::TEXT
        };
        c.frame.text(&format!("{}.", i + 1), CENTER_X - 300.0, y, Face::Future, 22.0, colour, TextAlign::Right, 1.0);
        c.frame.text(entry.name(), CENTER_X - 250.0, y, Face::Future, 22.0, colour, TextAlign::Left, 1.0);
        c.frame.text(&ui::format_score(entry.score()), CENTER_X + 150.0, y, Face::Future, 22.0, colour, TextAlign::Right, 1.0);
        c.frame.text(&format!("SECTOR {}", entry.sector()), CENTER_X + 330.0, y, Face::Thin, 16.0, palette::DIM, TextAlign::Right, 1.0);
    }
    ui::footer(c.frame, &format!("{} Difficulty    {} Back", prompts::navigate(c.device), prompts::back(c.device)));
}

fn settings(c: &mut PaintContext<'_>) {
    let session: &GameSession = c.session;
    c.playfield.star_speed = 0.5;
    c.playfield.paint_backdrop(c.frame, SpaceBackground::Black, Some(sprite_catalog::planet(3)), 1150.0, 150.0, 380.0, 0.7);
    ui::heading(c.frame, "SETTINGS", 70.0, 44.0);
    ui::panel(c.frame, CENTER_X, 370.0, 900.0, 560.0, 0.9);
    let cursor = session.screens().settings_cursor();
    for row in 0..SETTINGS_ROW_COUNT {
        let y = 130.0 + f64::from(row) * 56.0;
        let selected = row == cursor;
        if selected {
            c.frame.rectangle(Layer::Overlay, CENTER_X, y, 860.0, 46.0, palette::ROW_HIGHLIGHT, palette::ACCENT, 1.5, 8.0, 1.0);
        }
        let label = GameSession::settings_label(row).to_uppercase();
        c.frame.text(&label, CENTER_X - 410.0, y, Face::Future, 20.0, if selected { palette::TEXT } else { palette::DIM }, TextAlign::Left, 1.0);
        let value = session.settings_value(row);
        let is_reset = row == SettingsMenu::RESET_HIGH_SCORES_ROW;
        let armed = is_reset && session.settings_menu().reset_armed();
        let shown = if selected && !is_reset { format!("<  {value}  >") } else { value };
        let colour = if armed {
            palette::DANGER
        } else if selected {
            palette::ACCENT
        } else {
            palette::TEXT
        };
        c.frame.text(&shown, CENTER_X + 410.0, y, Face::Future, 18.0, colour, TextAlign::Right, 1.0);
    }
    if !c.gamepad_status.is_empty() {
        let status = c.gamepad_status.to_string();
        c.frame.centred(&status, CENTER_X, 672.0, Face::Thin, 13.0, palette::DIM);
    }
    let footer = format!(
        "{} Up/Down row, Left/Right change    {} Activate    {} Back",
        prompts::navigate(c.device),
        prompts::confirm(c.device),
        prompts::back(c.device)
    );
    ui::footer(c.frame, &footer);
}

fn credits_screen(c: &mut PaintContext<'_>, lines: &[CreditsLine]) {
    let time = c.time();
    c.playfield.star_speed = 0.5;
    c.playfield.paint_backdrop(c.frame, SpaceBackground::DarkPurple, Some(sprite_catalog::planet(0)), CENTER_X, 820.0, 900.0, 0.8);
    paint_fleet(c.frame, time);
    ui::panel(c.frame, CENTER_X, 350.0, 1000.0, 600.0, 0.9);
    let mut y = 80.0;
    for line in lines {
        match line.style {
            CreditsLineStyle::Heading => {
                c.frame.centred(&line.text, CENTER_X, y, Face::Future, 24.0, palette::ACCENT);
                y += 34.0;
            }
            CreditsLineStyle::Link => {
                c.frame.centred(&line.text, CENTER_X, y, Face::Future, 17.0, palette::GOLD);
                if let Some(url) = &line.url {
                    c.frame.hit_region(CENTER_X, y, 820.0, 26.0, url);
                }
                y += 28.0;
            }
            CreditsLineStyle::Spacer => y += 14.0,
            CreditsLineStyle::Body => {
                c.frame.centred(&line.text, CENTER_X, y, Face::Thin, 15.0, palette::TEXT);
                y += 24.0;
            }
        }
    }
    let footer = format!("Click a link    {} Kenney bundle    {} Back", prompts::link(c.device), prompts::back(c.device));
    ui::footer(c.frame, &footer);
    ui::message(c.frame, c.session);
}

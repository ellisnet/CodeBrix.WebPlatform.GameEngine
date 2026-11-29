//! The desktop `ScreenDirectorTests` and `HighScoreEntryScreenTests`: every screen painted from a
//! real session, read back from the draw lists.

use brixinvaders_rules::{
    playfield::FIXED_STEP, sector_rules, Difficulty, EnemyColour, EnemyRole, GameInput, GameScreen, GamepadProfile, InputDevice, MenuInput,
    ScreenStateMachine, TitleMenuItem,
};

use super::painters::{name_entry_footer, title_item_text};
use super::{kenney_card, PaintContext, ScreenDirector};
use crate::credits::{self, BUNDLE_URL, CREDIT_LINE, KENNEY_SITE_URL, PATREON_URL};
use crate::persistence::MemoryStorage;
use crate::rendering::frame::FrameLists;
use crate::rendering::playfield_painter::PlayfieldPainter;
use crate::rendering::sprite_catalog;
use crate::session::GameSession;
use crate::test_support::{has_text, TestImages};
use brixinvaders_rules::settings::storage_keys;

const CONFIRM: MenuInput = MenuInput { confirm: true, ..MenuInput::NONE };
const DOWN: MenuInput = MenuInput { down: true, ..MenuInput::NONE };
const PAUSE: MenuInput = MenuInput { pause: true, back: true, ..MenuInput::NONE };

struct Painted {
    frame: FrameLists,
    images: TestImages,
}

impl Painted {
    fn world_keys(&self) -> Vec<String> {
        self.images.image_keys(&self.frame.world)
    }

    fn overlay_keys(&self) -> Vec<String> {
        self.images.image_keys(&self.frame.overlay)
    }

    fn text(&self, text: &str) -> bool {
        has_text(&self.frame.overlay, text)
    }

    fn links(&self) -> Vec<String> {
        self.frame.overlay.hit_regions().iter().map(|r| r.id.clone()).collect()
    }
}

fn session(values: &[(&str, &str)]) -> GameSession {
    GameSession::new(Box::new(MemoryStorage::with_values(values.iter().copied())), 11)
}

fn press(s: &mut GameSession, input: MenuInput) {
    s.update(FIXED_STEP, input, GameInput::NONE);
}

fn wait(s: &mut GameSession, seconds: f64, play: GameInput) {
    for _ in 0..(seconds / FIXED_STEP).ceil() as usize {
        s.update(FIXED_STEP, MenuInput::NONE, play);
    }
    s.take_events();
    s.take_requests();
}

fn to_briefing(s: &mut GameSession) {
    s.notify_splash_complete();
    for _ in 0..3 {
        press(s, CONFIRM);
    }
}

fn to_playing(s: &mut GameSession) {
    to_briefing(s);
    wait(s, ScreenStateMachine::BRIEFING_MIN_SECONDS + FIXED_STEP, GameInput::NONE);
    press(s, CONFIRM);
}

fn paint(s: &GameSession, device: InputDevice) -> Painted {
    let images = TestImages::new();
    let mut frame = FrameLists::new(TestImages::new().images);
    let mut playfield = PlayfieldPainter::new();
    let mut director = ScreenDirector::new();
    director.follow(s.current_screen());
    director.update(0.5);
    let mut context = PaintContext {
        session: s,
        frame: &mut frame,
        playfield: &mut playfield,
        device,
        profile: GamepadProfile::Classic,
        gamepad_status: "Gamepad: none connected",
    };
    director.paint(&mut context);
    assert!(frame.images.missing().is_empty(), "every picture a painter draws is one the game loads: {:?}", frame.images.missing());
    Painted { frame, images }
}

fn keyboard(s: &GameSession) -> Painted {
    paint(s, InputDevice::Keyboard)
}

#[test]
fn covers_every_screen_is_true() {
    assert!(ScreenDirector::covers_every_screen());
}

#[test]
fn follow_opens_the_painter_of_the_screen_on_show_and_restarts_its_clock() {
    let mut director = ScreenDirector::new();
    director.follow(GameScreen::Credits);
    director.update(1.0);
    director.follow(GameScreen::Credits);
    assert_eq!(director.current(), GameScreen::Credits);
    assert_eq!(director.open_time(), 1.0, "the same screen stays open");
    director.follow(GameScreen::Title);
    assert_eq!(director.open_time(), 0.0);
}

#[test]
fn the_splash_draws_a_starfield_and_a_skip_prompt() {
    let painted = keyboard(&session(&[]));
    assert!(painted.frame.world.count() > 0);
    assert!(painted.text("Skip"));
}

#[test]
fn the_title_draws_the_fleet_the_menu_without_quit_and_the_kenney_credit() {
    let mut s = session(&[]);
    s.notify_splash_complete();
    let painted = keyboard(&s);
    assert!(painted.text("BRIXINVADERS"));
    for item in TitleMenuItem::WITHOUT_QUIT {
        assert!(painted.text(title_item_text(item)));
    }
    assert!(!painted.text("QUIT"));
    assert!(painted.text(CREDIT_LINE));
    assert!(painted.world_keys().iter().filter(|k| k.contains("#enemy")).count() > 10);
}

#[test]
fn prompts_follow_the_last_device() {
    let mut s = session(&[]);
    s.notify_splash_complete();
    let keys = paint(&s, InputDevice::Keyboard);
    let pad = paint(&s, InputDevice::Gamepad);
    let touch = paint(&s, InputDevice::Touch);
    assert!(keys.text("[ENTER]"));
    assert!(pad.text("[A]") && !pad.text("[ENTER]"));
    assert!(touch.text("[OK]") && !touch.text("[ENTER]"));
}

#[test]
fn the_briefing_shows_the_sector_and_a_clickable_kenney_card() {
    let mut s = session(&[]);
    to_briefing(&mut s);
    let painted = keyboard(&s);
    assert!(painted.text(&sector_rules::name_of(1).to_uppercase()));
    assert!(painted.text(kenney_card::PACKS_LINE));
    assert!(painted.text(kenney_card::BUNDLE_CAPTION));
    for preview in sprite_catalog::PACK_PREVIEWS {
        assert!(painted.overlay_keys().contains(&preview.to_string()));
    }
    assert!(painted.overlay_keys().contains(&sprite_catalog::PROMO_CARD.to_string()), "Kenney's bundle picture is on the card");
    assert!(!painted.text("GAME ASSETS"), "no plain panel in the picture's place");
    assert!(painted.links().contains(&BUNDLE_URL.to_string()));
    assert!(painted.text("Fire"), "the play footer names the fire control");
}

#[test]
fn play_draws_the_player_the_formation_and_the_hud() {
    let mut s = session(&[]);
    to_playing(&mut s);
    wait(&mut s, 0.5, GameInput::NONE);
    let painted = keyboard(&s);
    let world = painted.world_keys();
    assert!(world.contains(&sprite_catalog::player_ship(0, 0)));
    assert!(world.contains(&sprite_catalog::enemy(EnemyRole::Grunt, EnemyColour::Black)));
    assert!(painted.text("SCORE"));
}

#[test]
fn the_pause_overlay_offers_resume_and_quit() {
    let mut s = session(&[]);
    to_playing(&mut s);
    press(&mut s, PAUSE);
    let painted = keyboard(&s);
    assert!(painted.text("PAUSED") && painted.text("RESUME") && painted.text("QUIT TO TITLE"));
}

#[test]
fn the_title_menu_screens_draw_their_heading() {
    for (downs, heading) in [(1, "HIGH SCORES"), (2, "SETTINGS")] {
        let mut s = session(&[]);
        s.notify_splash_complete();
        for _ in 0..downs {
            press(&mut s, DOWN);
        }
        press(&mut s, CONFIRM);
        assert!(keyboard(&s).text(heading), "{heading}");
    }
}

#[test]
fn the_settings_show_eight_rows_with_the_rumble_row_and_the_gamepad_status() {
    let mut s = session(&[]);
    s.notify_splash_complete();
    press(&mut s, DOWN);
    press(&mut s, DOWN);
    press(&mut s, CONFIRM);
    let painted = keyboard(&s);
    for label in ["MASTER VOLUME", "MUSIC VOLUME", "EFFECTS VOLUME", "GAMEPAD BUTTONS", "DEFAULT SHIP", "DEFAULT DIFFICULTY", "RESET HIGH SCORES", "RUMBLE"] {
        assert!(painted.text(label), "{label}");
    }
    assert!(painted.text("<  80%  >"), "the selected row shows its arrows");
    assert!(painted.text("Gamepad: none connected"));
}

#[test]
fn the_credits_render_the_content_with_clickable_links() {
    let mut s = session(&[]);
    s.notify_splash_complete();
    for _ in 0..3 {
        press(&mut s, DOWN);
    }
    press(&mut s, CONFIRM);
    assert_eq!(s.current_screen(), GameScreen::Credits);
    let painted = keyboard(&s);
    assert!(painted.text(credits::PACK_CREDITS[0]));
    let links = painted.links();
    for url in [PATREON_URL, KENNEY_SITE_URL, BUNDLE_URL] {
        assert!(links.contains(&url.to_string()), "{url}");
    }
}

#[test]
fn ship_and_difficulty_select_draw_their_choices() {
    let mut s = session(&[]);
    s.notify_splash_complete();
    press(&mut s, CONFIRM);
    let ships = keyboard(&s);
    press(&mut s, CONFIRM);
    let levels = keyboard(&s);
    assert!(ships.text("CHOOSE YOUR SHIP"));
    assert!(ships.overlay_keys().contains(&sprite_catalog::player_ship(0, 0)));
    assert!(levels.text("LEGEND"));
}

#[test]
fn game_over_and_name_entry_draw_the_score() {
    let mut s = session(&[(storage_keys::DIFFICULTY, "Legend")]);
    to_playing(&mut s);
    let firing = GameInput::new(0.0, true, false);
    for _ in 0..(600.0 / FIXED_STEP) as usize {
        s.update(FIXED_STEP, MenuInput::NONE, firing);
        s.take_events();
        s.take_requests();
        if s.current_screen() == GameScreen::GameOver {
            break;
        }
    }
    let over = keyboard(&s);
    wait(&mut s, ScreenStateMachine::GAME_OVER_AUTO_SECONDS + FIXED_STEP, GameInput::NONE);
    let entry = keyboard(&s);
    assert!(over.text("GAME OVER"));
    assert!(entry.text("NEW HIGH SCORE"));
    assert_eq!(s.screens().difficulty(), Difficulty::Legend);
}

#[test]
fn the_attract_demo_draws_the_demo_banner() {
    let mut s = session(&[]);
    s.notify_splash_complete();
    wait(&mut s, ScreenStateMachine::ATTRACT_IDLE_SECONDS + 1.0, GameInput::NONE);
    assert!(keyboard(&s).text("DEMO"));
}

#[test]
fn every_drawn_image_is_a_picture_the_game_loads() {
    let mut s = session(&[]);
    to_playing(&mut s);
    wait(&mut s, 4.0, GameInput::new(0.3, true, false));
    let painted = keyboard(&s);
    assert!(!painted.world_keys().is_empty());
}

#[test]
fn the_name_entry_footer_uses_gamepad_glyphs_and_mentions_the_stick_and_holding() {
    let text = name_entry_footer(InputDevice::Gamepad, 0);
    assert!(text.contains("[D-PAD] [STICK]"));
    assert!(text.contains("hold to scroll"));
    assert!(text.contains("[A] Next"));
    assert!(text.contains("[B] Previous"));
}

#[test]
fn the_name_entry_footer_uses_keyboard_glyphs_and_says_done_on_the_last_letter() {
    let text = name_entry_footer(InputDevice::Keyboard, 2);
    assert!(text.starts_with("[ARROWS]"));
    assert!(text.contains("[ENTER] Done"));
    assert!(text.contains("[ESC] Previous"));
}

#[test]
fn every_screen_paints_within_bounded_draw_lists() {
    for screen in GameScreen::ALL {
        let s = session(&[]);
        let images = TestImages::new();
        let mut frame = FrameLists::new(images.images);
        let mut playfield = PlayfieldPainter::new();
        let mut director = ScreenDirector::new();
        director.follow(screen);
        let mut context = PaintContext { session: &s, frame: &mut frame, playfield: &mut playfield, device: InputDevice::Touch, profile: GamepadProfile::Shoulder, gamepad_status: "" };
        director.paint(&mut context);
        assert!(frame.world.count() + frame.overlay.count() < 2000, "{screen:?}");
    }
}

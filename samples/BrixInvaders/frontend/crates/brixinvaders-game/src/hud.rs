//! The in-play heads-up display (overlay list): score, chain and multiplier, lives, sector and
//! wave, bombs, active power-up timers, the boss health bar, and the stage banners ("WAVE 3",
//! "WARNING - BOSS INCOMING", "SECTOR CLEAR").

use brixinvaders_rules::{playfield, sector_rules, BossState, GameSimulation, PowerUpKind, StagePhase};
use codebrix_gameengine::draw::TextAlign;

use crate::palette;
use crate::rendering::frame::{Face, FrameLists, Layer};
use crate::rendering::sprite_catalog;
use crate::screens::ui::format_score;

/// The HUD band height (nothing spawns in it).
pub const BAND_HEIGHT: f64 = playfield::HUD_HEIGHT;

/// The chain readout ("CHAIN 23  x3").
pub fn format_chain(chain: i32, multiplier: i32) -> String {
    format!("CHAIN {chain}  x{multiplier}")
}

/// The short HUD name of a power-up.
pub fn power_up_name(kind: PowerUpKind) -> &'static str {
    match kind {
        PowerUpKind::SpreadShot => "SPREAD",
        PowerUpKind::RapidFire => "RAPID",
        PowerUpKind::PiercingLaser => "PIERCE",
        PowerUpKind::ShieldBubble => "SHIELD",
        PowerUpKind::SpeedBoost => "SPEED",
        PowerUpKind::ExtraLife => "LIFE",
        PowerUpKind::Bomb => "BOMB",
    }
}

/// The banner for the current stage, if any.
pub fn banner_for(game: &GameSimulation) -> Option<String> {
    match game.phase() {
        StagePhase::WaveIntro => Some(format!("WAVE {}", game.wave())),
        StagePhase::WaveIntermission if game.meteors().is_shower_active() => Some("METEOR SHOWER".to_string()),
        StagePhase::BossWarning => Some("WARNING - BOSS INCOMING".to_string()),
        StagePhase::SectorComplete => Some("SECTOR CLEAR".to_string()),
        _ => None,
    }
}

/// Draws the HUD for a game.
pub fn paint(frame: &mut FrameLists, game: &GameSimulation, time: f64) {
    let width = playfield::WIDTH;
    frame.rectangle(Layer::Overlay, width / 2.0, BAND_HEIGHT / 2.0, width, BAND_HEIGHT, 0xA004_0A18, palette::NONE, 0.0, 0.0, 1.0);
    frame.rectangle(Layer::Overlay, width / 2.0, BAND_HEIGHT, width, 2.0, 0xFF1E_3A5F, palette::NONE, 0.0, 0.0, 1.0);

    // Score and chain, left.
    frame.text("SCORE", 24.0, 16.0, Face::Future, 13.0, palette::DIM, TextAlign::Left, 1.0);
    frame.text(&format_score(game.score()), 24.0, 34.0, Face::Future, 22.0, palette::GOLD, TextAlign::Left, 1.0);
    let multiplier = game.scoring().chain_multiplier();
    let chain = format_chain(game.scoring().chain_count(), multiplier);
    frame.text(&chain, 250.0, 26.0, Face::Future, 16.0, if multiplier > 1 { palette::ACCENT } else { palette::DIM }, TextAlign::Left, 1.0);

    // Sector and wave, centre.
    let stage = if matches!(game.phase(), StagePhase::BossWarning | StagePhase::BossFight) {
        "BOSS".to_string()
    } else {
        format!("WAVE {}/{}", game.wave().min(sector_rules::WAVES_PER_SECTOR), sector_rules::WAVES_PER_SECTOR)
    };
    let sector = format!("SECTOR {} - {}", game.sector(), sector_rules::name_of(game.sector()).to_uppercase());
    frame.text(&sector, width / 2.0, 16.0, Face::Thin, 14.0, palette::TEXT, TextAlign::Center, 1.0);
    frame.text(&stage, width / 2.0, 34.0, Face::Future, 16.0, palette::ACCENT, TextAlign::Center, 1.0);

    // Lives and bombs, right.
    let life = sprite_catalog::life_icon(game.setup().ship_shape(), game.setup().ship_colour());
    let lives = game.player().lives().max(0);
    let shown = lives.min(5);
    for i in 0..shown {
        frame.image(Layer::Overlay, &life, width - 36.0 - f64::from(i) * 30.0, 16.0, 26.0, 20.0, 0.0, 1.0);
    }
    if lives > shown {
        frame.text(&format!("x{lives}"), width - 36.0 - f64::from(shown) * 30.0, 17.0, Face::Future, 14.0, palette::TEXT, TextAlign::Right, 1.0);
    }
    let bombs = game.player().bombs();
    for i in 0..bombs {
        frame.image(Layer::Overlay, &sprite_catalog::bomb_icon(), width - 36.0 - f64::from(i) * 28.0, 36.0, 20.0, 20.0, 0.0, 1.0);
    }
    frame.text("BOMBS", width - 36.0 - f64::from(bombs.max(1)) * 28.0, 37.0, Face::Future, 11.0, palette::DIM, TextAlign::Right, 1.0);

    paint_power_ups(frame, game);
    paint_boss_bar(frame, game, time);
    paint_banner(frame, game, time);
}

fn paint_power_ups(frame: &mut FrameLists, game: &GameSimulation) {
    let mut x = 24.0;
    let y = 700.0;
    for (kind, left) in game.power_ups().active_timers() {
        frame.image(Layer::Overlay, &sprite_catalog::power_up(kind), x + 12.0, y - 2.0, 22.0, 22.0, 0.0, 1.0);
        let text = format!("{} {:.0}", power_up_name(kind), left.ceil());
        frame.text(&text, x + 28.0, y, Face::Future, 13.0, if left < 3.0 { palette::DANGER } else { palette::TEXT }, TextAlign::Left, 1.0);
        x += 128.0;
    }
    let shield = game.player().shield_strength();
    if shield > 0 {
        frame.image(Layer::Overlay, &sprite_catalog::power_up(PowerUpKind::ShieldBubble), x + 12.0, y - 2.0, 22.0, 22.0, 0.0, 1.0);
        frame.text(&format!("SHIELD {shield}"), x + 28.0, y, Face::Future, 13.0, palette::ACCENT, TextAlign::Left, 1.0);
    }
}

fn paint_boss_bar(frame: &mut FrameLists, game: &GameSimulation, time: f64) {
    let Some(boss) = game.boss() else { return };
    if matches!(boss.state(), BossState::Gone | BossState::Dying) {
        return;
    }
    let width = 520.0;
    let y = 64.0;
    let centre = playfield::WIDTH / 2.0;
    let fraction = boss.health_fraction().clamp(0.0, 1.0);
    let fill = if fraction > 0.5 {
        0xFF46_D27A
    } else if fraction > 0.25 {
        0xFFF0_BE3C
    } else {
        0xFFEB_463C
    };
    frame.rectangle(Layer::Overlay, centre, y, width + 6.0, 16.0, 0xDC14_1820, 0xFFEB_F1F7, 1.0, 3.0, 1.0);
    let alpha = if boss.is_core_armoured() { 0.75 + (0.25 * (time * 6.0).sin()) } else { 1.0 };
    frame.rectangle(Layer::Overlay, centre - (width / 2.0) + (width * fraction / 2.0), y, width * fraction, 10.0, fill, palette::NONE, 0.0, 2.0, alpha);
    let text = format!("BOSS - PHASE {}/{}", boss.phase(), boss.phase_count());
    frame.text(&text, centre, y + 18.0, Face::Future, 11.0, palette::DIM, TextAlign::Center, 1.0);
}

fn paint_banner(frame: &mut FrameLists, game: &GameSimulation, time: f64) {
    let Some(banner) = banner_for(game) else { return };
    let warning = game.phase() == StagePhase::BossWarning;
    let alpha = if warning { 0.55 + (0.45 * (time * 5.0).sin().abs()) } else { 1.0 };
    frame.text(&banner, playfield::WIDTH / 2.0, 330.0, Face::Future, 46.0, if warning { palette::DANGER } else { palette::ACCENT }, TextAlign::Center, alpha);
    if game.phase() == StagePhase::WaveIntro && game.wave() == 1 {
        frame.text(&sector_rules::name_of(game.sector()).to_uppercase(), playfield::WIDTH / 2.0, 380.0, Face::Thin, 20.0, palette::TEXT, TextAlign::Center, 1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{has_text, TestImages};
    use brixinvaders_rules::{playfield::FIXED_STEP, Difficulty, GameInput, GameSetup};

    #[test]
    fn format_chain_shows_count_and_multiplier() {
        assert_eq!(format_chain(23, 3), "CHAIN 23  x3");
    }

    #[test]
    fn every_power_up_has_a_hud_name() {
        assert!(PowerUpKind::ALL.iter().all(|k| !power_up_name(*k).is_empty()));
    }

    #[test]
    fn the_banner_announces_the_first_wave_and_is_quiet_while_a_wave_is_active() {
        let mut game = GameSimulation::new(GameSetup::for_difficulty(Difficulty::Pilot));
        assert_eq!(game.phase(), StagePhase::WaveIntro);
        assert_eq!(banner_for(&game).as_deref(), Some("WAVE 1"));
        for _ in 0..200 {
            game.step(FIXED_STEP, GameInput::NONE);
        }
        assert_eq!(game.phase(), StagePhase::WaveActive);
        assert_eq!(banner_for(&game), None);
    }

    #[test]
    fn paint_draws_the_score_lives_and_sector_in_the_overlay() {
        let game = GameSimulation::new(GameSetup::new(Difficulty::Cadet, 1, 0, 1, 2));
        let images = TestImages::new();
        let mut frame = FrameLists::new(TestImages::new().images);
        paint(&mut frame, &game, 0.0);
        assert_eq!(frame.world.count(), 0);
        assert!(has_text(&frame.overlay, "SCORE"));
        let lives = images.image_keys(&frame.overlay).iter().filter(|k| **k == sprite_catalog::life_icon(1, 2)).count();
        assert_eq!(lives as i32, game.player().lives().min(5));
        assert!(crate::test_support::texts(&frame.overlay).iter().any(|t| t.starts_with("SECTOR 1")));
        assert!(frame.images.missing().is_empty());
    }
}

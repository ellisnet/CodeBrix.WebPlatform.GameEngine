//! Draws a running game into the world list: the space backdrop, the planet, the parallax stars,
//! the formation, the boss, the UFO, bolts, missiles, meteors, power-up drops and the player's
//! ship with its thrust, upgrade parts, damage overlay and shield bubble. Short impact flashes
//! come from the game events it is given.

use brixinvaders_rules::{
    playfield, BossSectionKind, BossState, EnemyColour, EnemyRole, EnemyState, GameEvent, GameEventKind, GameSimulation, MeteorSize,
    PowerUpKind, PowerUpSystem, Projectile,
};

use super::frame::{FrameLists, Layer};
use super::ship_loadout::{self, ShipPart, ShipPartEffect, ShipPartLayer, PLAYER_DRAW_HEIGHT, PLAYER_DRAW_WIDTH};
use super::sprite_catalog;
use super::star_field::StarField;
use crate::assets::keys::SpaceBackground;

/// A formation enemy's draw box (its hit box is 48 x 40).
pub const ENEMY_DRAW_SIZE: f64 = 56.0;

/// How long an impact flash lasts.
pub const FLASH_SECONDS: f64 = 0.18;

/// The most flashes at once.
pub const MAX_FLASHES: usize = 64;

/// The size of a background tile.
pub const BACKGROUND_TILE: f64 = 256.0;

#[derive(Clone, Debug, PartialEq)]
struct Flash {
    image: String,
    x: f64,
    y: f64,
    age: f64,
}

/// The playfield painter (see the module documentation).
#[derive(Clone, Debug)]
pub struct PlayfieldPainter {
    stars: StarField,
    flashes: Vec<Flash>,
    loadout: Option<String>,
    log: Vec<String>,
    /// Seconds of star scrolling (advances with [`Self::update`]).
    pub scroll_time: f64,
    /// The star speed multiplier (the title drifts slowly; play scrolls at full speed).
    pub star_speed: f64,
}

impl Default for PlayfieldPainter {
    fn default() -> Self {
        PlayfieldPainter { stars: StarField::default(), flashes: Vec::new(), loadout: None, log: Vec::new(), scroll_time: 0.0, star_speed: 1.0 }
    }
}

impl PlayfieldPainter {
    /// A painter with no flashes and the default star field.
    pub fn new() -> PlayfieldPainter {
        PlayfieldPainter::default()
    }

    /// The last loadout description drawn ([`ship_loadout::describe`]), or `None` before the
    /// first ship; a change adds one `loadout:` line to [`Self::take_log`].
    pub fn loadout(&self) -> Option<&str> {
        self.loadout.as_deref()
    }

    /// Takes the log lines written since the last call.
    pub fn take_log(&mut self) -> Vec<String> {
        std::mem::take(&mut self.log)
    }

    /// The number of live flashes.
    pub fn flash_count(&self) -> usize {
        self.flashes.len()
    }

    /// Advances the scrolling and the flashes.
    pub fn update(&mut self, dt: f64) {
        self.scroll_time += dt * self.star_speed;
        for flash in &mut self.flashes {
            flash.age += dt;
        }
        self.flashes.retain(|f| f.age < FLASH_SECONDS);
    }

    /// Turns hit events into impact flashes.
    pub fn add_flashes(&mut self, events: &[GameEvent]) {
        for event in events {
            let image = match event.kind {
                GameEventKind::EnemyShieldBroken | GameEventKind::BossHit | GameEventKind::MeteorHit => sprite_catalog::player_impact(),
                GameEventKind::PlayerHit | GameEventKind::ShieldAbsorbed => sprite_catalog::enemy_impact(),
                _ => continue,
            };
            if self.flashes.len() < MAX_FLASHES {
                self.flashes.push(Flash { image, x: event.x, y: event.y, age: 0.0 });
            }
        }
    }

    /// Forgets every flash (a new game, a new screen).
    pub fn clear_flashes(&mut self) {
        self.flashes.clear();
    }

    /// Draws the space backdrop: a tiled Kenney background, a planet (or none) and the stars.
    #[allow(clippy::too_many_arguments)]
    pub fn paint_backdrop(&self, frame: &mut FrameLists, background: SpaceBackground, planet: Option<&str>, planet_x: f64, planet_y: f64, planet_size: f64, planet_alpha: f64) {
        let tile = BACKGROUND_TILE;
        let offset = (self.scroll_time * 6.0) % tile;
        let image = sprite_catalog::background(background);
        let mut y = -tile + offset;
        while y < playfield::HEIGHT + tile {
            let mut x = 0.0;
            while x < playfield::WIDTH {
                frame.image(Layer::World, image, x + (tile / 2.0), y + (tile / 2.0), tile + 1.0, tile + 1.0, 0.0, 1.0);
                x += tile;
            }
            y += tile;
        }
        if let Some(planet) = planet {
            frame.image(Layer::World, planet, planet_x, planet_y, planet_size, planet_size, self.scroll_time * 0.6, planet_alpha);
        }
        self.stars.paint(frame, self.scroll_time, 1.0);
    }

    /// Draws a whole game: backdrop, every object and the flashes.
    pub fn paint_game(&mut self, frame: &mut FrameLists, game: &GameSimulation, time: f64) {
        self.paint_backdrop(
            frame,
            sprite_catalog::sector_background(game.sector()),
            Some(sprite_catalog::sector_planet(game.sector())),
            1060.0,
            250.0,
            420.0,
            0.55,
        );
        paint_drops(frame, game, time);
        paint_meteors(frame, game);
        paint_boss(frame, game, time);
        paint_enemies(frame, game, time);
        paint_ufo(frame, game);
        paint_projectiles(frame, game);
        self.paint_player(frame, game, time);
        for flash in &self.flashes {
            let size = 34.0 + (flash.age / FLASH_SECONDS * 24.0);
            frame.image(Layer::World, &flash.image, flash.x, flash.y, size, size, flash.age * 400.0, 1.0 - (flash.age / FLASH_SECONDS));
        }
    }

    fn paint_player(&mut self, frame: &mut FrameLists, game: &GameSimulation, time: f64) {
        let player = game.player();
        if !player.is_present() {
            return;
        }
        let shape = game.setup().ship_shape();
        let colour = game.setup().ship_colour();
        let alpha = if player.is_invulnerable() && ((time * 12.0) as i64 % 2 == 0) { 0.35 } else { 1.0 };
        let (x, y) = (player.x(), player.y());
        if game.power_ups().is_active(PowerUpKind::SpeedBoost) {
            frame.image(Layer::World, &sprite_catalog::speed_streak(), x - 30.0, y + 26.0, 10.0, 40.0, 0.0, 0.7 * alpha);
            frame.image(Layer::World, &sprite_catalog::speed_streak(), x + 30.0, y + 26.0, 10.0, 40.0, 0.0, 0.7 * alpha);
        }
        let parts = ship_loadout::parts_for(shape, &ship_loadout::active_kinds(game.power_ups()));
        self.note_loadout(shape, &parts);
        paint_parts(frame, game, &parts, ShipPartLayer::UnderHull, shape, alpha, time);
        let flicker = (time * 20.0) as i32;
        frame.image(Layer::World, &sprite_catalog::thrust(flicker), x, y + 36.0, 16.0, 34.0, 0.0, 0.9 * alpha);
        frame.image(Layer::World, &sprite_catalog::player_ship(shape, colour), x, y, PLAYER_DRAW_WIDTH, PLAYER_DRAW_HEIGHT, 0.0, alpha);
        if let Some(damage) = sprite_catalog::damage_overlay(shape, player.damage_tier()) {
            frame.image(Layer::World, &damage, x, y, PLAYER_DRAW_WIDTH, PLAYER_DRAW_HEIGHT, 0.0, alpha);
        }
        paint_parts(frame, game, &parts, ShipPartLayer::OverHull, shape, alpha, time);
        if player.shield_strength() > 0 {
            frame.image(Layer::World, &sprite_catalog::player_shield(player.shield_strength()), x, y - 4.0, 118.0, 104.0, 0.0, 0.75 + (0.15 * (time * 6.0).sin()));
        }
    }

    fn note_loadout(&mut self, shape: i32, parts: &[ShipPart]) {
        let description = ship_loadout::describe(shape, parts);
        if self.loadout.as_deref() != Some(description.as_str()) {
            self.log.push(format!("loadout: {description}"));
            self.loadout = Some(description);
        }
    }
}

/// Draws a formation enemy (the title fleet uses it too).
#[allow(clippy::too_many_arguments)]
pub fn paint_enemy(frame: &mut FrameLists, layer: Layer, role: EnemyRole, colour: EnemyColour, x: f64, y: f64, size: f64, rotation: f64, alpha: f64) {
    frame.image(layer, &sprite_catalog::enemy(role, colour), x, y, size, size, rotation, alpha);
}

/// Draws a player ship with its thrust flame (ship select and the title use it too).
#[allow(clippy::too_many_arguments)]
pub fn paint_ship(frame: &mut FrameLists, layer: Layer, shape: i32, colour: i32, x: f64, y: f64, scale: f64, time: f64) {
    let flicker = (time * 20.0) as i32;
    frame.image(layer, &sprite_catalog::thrust(flicker), x, y + (PLAYER_DRAW_HEIGHT * 0.55 * scale), 14.0 * scale, 32.0 * scale, 0.0, 0.9);
    frame.image(layer, &sprite_catalog::player_ship(shape, colour), x, y, PLAYER_DRAW_WIDTH * scale, PLAYER_DRAW_HEIGHT * scale, 0.0, 1.0);
}

fn paint_drops(frame: &mut FrameLists, game: &GameSimulation, time: f64) {
    for drop in game.power_ups().drops() {
        if !drop.is_alive() {
            continue;
        }
        let blinking = drop.age() > PowerUpSystem::DROP_LIFETIME - 2.0 && ((time * 8.0) as i64 % 2 == 0);
        let bob = ((time * 4.0) + f64::from(drop.id())).sin() * 3.0;
        frame.image(Layer::World, &sprite_catalog::power_up(drop.kind()), drop.x(), drop.y() + bob, 34.0, 34.0, 0.0, if blinking { 0.35 } else { 1.0 });
    }
}

fn paint_meteors(frame: &mut FrameLists, game: &GameSimulation) {
    for meteor in game.meteors().meteors() {
        if !meteor.is_alive() {
            continue;
        }
        let size = if meteor.size() == MeteorSize::Big { 74.0 } else { 38.0 };
        frame.image(Layer::World, &sprite_catalog::meteor(meteor.id(), meteor.size()), meteor.x(), meteor.y(), size, size, meteor.rotation().to_degrees(), 1.0);
    }
}

fn paint_boss(frame: &mut FrameLists, game: &GameSimulation, time: f64) {
    let Some(boss) = game.boss() else { return };
    if boss.state() == BossState::Gone {
        return;
    }
    let dying = boss.state() == BossState::Dying;
    let shake = if dying { (time * 60.0).sin() * 4.0 } else { 0.0 };
    for section in boss.sections() {
        let b = boss.box_of(section);
        let (x, y, w, h) = (b.center_x + shake, b.center_y, b.width(), b.height());
        if section.is_destroyed() {
            frame.image(Layer::World, &sprite_catalog::puff(section.id() + (time * 6.0) as i32), x, y, w, h, time * 40.0, 0.55);
            continue;
        }
        let flicker = if dying && ((time * 16.0) as i64 % 2 == 0) { 0.5 } else { 1.0 };
        let picture = sprite_catalog::boss_section(section.kind(), boss.design());
        match section.kind() {
            BossSectionKind::Core => {
                frame.image(Layer::World, &picture, x, y, w * 1.35, h * 1.6, sprite_catalog::BOSS_SHIP_FACING, flicker);
                if boss.is_core_armoured() && !dying {
                    frame.image(Layer::World, &sprite_catalog::enemy_shield(), x, y, w * 1.25, h * 1.5, 0.0, 0.35 + (0.1 * (time * 5.0).sin()));
                }
            }
            BossSectionKind::Turret => {
                frame.image(Layer::World, &picture, x, y, w, h, 0.0, flicker);
                let aim = aim_degrees(x, y, game.player().x(), game.player().y());
                frame.image(Layer::World, &sprite_catalog::boss_turret_gun(), x, y + 14.0, w * 0.45, h * 0.8, aim, flicker);
            }
            _ => frame.image(Layer::World, &picture, x, y, w * 1.2, h * 1.2, sprite_catalog::BOSS_SHIP_FACING, flicker),
        }
    }
}

fn paint_enemies(frame: &mut FrameLists, game: &GameSimulation, time: f64) {
    for enemy in game.enemies() {
        if !enemy.is_alive() {
            continue;
        }
        let tilt = if enemy.state() == EnemyState::InFormation {
            ((time * 3.0) + f64::from(enemy.column())).sin() * 4.0
        } else {
            (time * 10.0).sin() * 12.0
        };
        paint_enemy(frame, Layer::World, enemy.role(), enemy.colour(), enemy.x(), enemy.y(), ENEMY_DRAW_SIZE, tilt, 1.0);
        if enemy.has_shield() {
            frame.image(Layer::World, &sprite_catalog::enemy_shield(), enemy.x(), enemy.y(), 74.0, 74.0, time * 30.0, 0.55 + (0.15 * ((time * 6.0) + f64::from(enemy.id())).sin()));
        }
    }
}

fn paint_ufo(frame: &mut FrameLists, game: &GameSimulation) {
    if let Some(ufo) = game.ufo() {
        frame.image(Layer::World, &sprite_catalog::ufo(ufo.id()), ufo.x(), ufo.y(), 60.0, 60.0, ufo.x() * 0.8, 1.0);
    }
}

fn paint_projectiles(frame: &mut FrameLists, game: &GameSimulation) {
    let projectiles = game.projectiles();
    for bolt in projectiles.player_bolts().iter().filter(|b| b.is_alive()) {
        frame.image(Layer::World, &sprite_catalog::player_bolt(bolt.is_piercing()), bolt.x(), bolt.y(), 9.0, 30.0, heading_degrees(bolt) + 90.0, 1.0);
    }
    for bolt in projectiles.enemy_bolts().iter().filter(|b| b.is_alive()) {
        frame.image(Layer::World, &sprite_catalog::enemy_bolt(), bolt.x(), bolt.y(), 8.0, 24.0, heading_degrees(bolt) + 90.0, 1.0);
    }
    for missile in projectiles.missiles().iter().filter(|m| m.is_alive()) {
        frame.image(Layer::World, &sprite_catalog::missile(), missile.x(), missile.y(), 18.0, 36.0, heading_degrees(missile) + sprite_catalog::MISSILE_ART_OFFSET, 1.0);
    }
}

fn paint_parts(frame: &mut FrameLists, game: &GameSimulation, parts: &[ShipPart], layer: ShipPartLayer, shape: i32, alpha: f64, time: f64) {
    let scale = ship_loadout::hull_scale(shape);
    let player = game.player();
    let blink_off = (time * 8.0) as i64 % 2 == 0;
    for (i, part) in parts.iter().enumerate() {
        if part.layer != layer {
            continue;
        }
        let mut part_alpha = alpha;
        if blink_off && game.power_ups().time_left(part.power_up) < ship_loadout::EXPIRY_BLINK_SECONDS {
            part_alpha *= 0.35;
        }
        let mut image = &part.frames[0];
        match part.effect {
            ShipPartEffect::Flicker => image = &part.frames[(((time * 20.0) as usize) + i) % part.frames.len()],
            ShipPartEffect::Pulse => part_alpha *= 0.7 + (0.3 * (time * 10.0).sin()),
            ShipPartEffect::None => {}
        }
        frame.image(Layer::World, image, player.x() + (part.x * scale), player.y() + (part.y * scale), part.width * scale, part.height * scale, part.rotation, part_alpha);
    }
}

fn heading_degrees(projectile: &Projectile) -> f64 {
    projectile.heading().to_degrees()
}

fn aim_degrees(from_x: f64, from_y: f64, to_x: f64, to_y: f64) -> f64 {
    (to_y - from_y).atan2(to_x - from_x).to_degrees() + 90.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::TestImages;
    use brixinvaders_rules::{playfield::FIXED_STEP, AttractPilot, Difficulty, GameSetup};
    use std::collections::HashSet;

    const MAX_STEPS: usize = 60 * 60 * 10;

    fn paint(painter: &mut PlayfieldPainter, images: &TestImages, game: &GameSimulation) -> Vec<String> {
        let mut frame = FrameLists::new(TestImages::new().images);
        painter.paint_game(&mut frame, game, game.time());
        assert!(frame.images.missing().is_empty(), "missing pictures: {:?}", frame.images.missing());
        images.image_keys(&frame.world)
    }

    fn any_visible_active(game: &GameSimulation) -> bool {
        !ship_loadout::active_kinds(game.power_ups()).is_empty()
    }

    fn step_until(game: &mut GameSimulation, pilot: &AttractPilot, condition: impl Fn(&GameSimulation) -> bool) -> bool {
        for _ in 0..MAX_STEPS {
            if game.is_game_over() {
                return false;
            }
            if condition(game) && game.player().is_present() {
                return true;
            }
            let input = pilot.decide(game);
            game.step(FIXED_STEP, input);
        }
        false
    }

    #[test]
    fn paint_game_logs_the_bare_loadout_once_for_a_new_game() {
        let images = TestImages::new();
        let mut painter = PlayfieldPainter::new();
        let game = GameSimulation::new(GameSetup::new(Difficulty::Pilot, 1, 0, 2, 0));
        let drawn = paint(&mut painter, &images, &game);
        paint(&mut painter, &images, &game);
        let lines: Vec<String> = painter.take_log().into_iter().filter(|l| l.contains("loadout:")).collect();
        assert_eq!(lines, vec!["loadout: ship shape 3 parts []".to_string()]);
        assert_eq!(painter.loadout(), Some("ship shape 3 parts []"));
        let part_frames: HashSet<String> = ship_loadout::all_parts(2).into_iter().flat_map(|p| p.frames).collect();
        assert!(!drawn.iter().any(|k| part_frames.contains(k)));
        assert!(drawn.contains(&sprite_catalog::player_ship(2, 0)));
    }

    #[test]
    fn paint_game_draws_the_parts_of_an_active_power_up_and_drops_them_when_it_runs_out() {
        let images = TestImages::new();
        let mut painter = PlayfieldPainter::new();
        let mut game = GameSimulation::new(GameSetup::new(Difficulty::Pilot, 1, 7, 1, 0));
        let pilot = AttractPilot::new();
        paint(&mut painter, &images, &game);
        painter.take_log();
        assert!(step_until(&mut game, &pilot, any_visible_active), "the pilot collects a capability power-up eventually");
        let parts = ship_loadout::parts_for(1, &ship_loadout::active_kinds(game.power_ups()));
        let upgraded: HashSet<String> = paint(&mut painter, &images, &game).into_iter().collect();
        assert!(step_until(&mut game, &pilot, |g| !any_visible_active(g)), "timed power-ups run out");
        let bare = paint(&mut painter, &images, &game);
        assert!(!parts.is_empty());
        assert!(parts.iter().all(|p| p.frames.iter().any(|f| upgraded.contains(f))));
        let lines: Vec<String> = painter.take_log().into_iter().filter(|l| l.contains("loadout:")).collect();
        assert_eq!(lines.first().cloned(), Some(format!("loadout: {}", ship_loadout::describe(1, &parts))));
        assert_eq!(lines.last().map(String::as_str), Some("loadout: ship shape 2 parts []"));
        let all: HashSet<String> = ship_loadout::all_parts(1).into_iter().flat_map(|p| p.frames).collect();
        assert!(!bare.iter().any(|k| all.contains(k)));
    }

    #[test]
    fn flashes_come_from_hit_events_live_briefly_and_are_bounded() {
        let mut painter = PlayfieldPainter::new();
        let hits: Vec<GameEvent> = (0..100).map(|i| GameEvent::new(GameEventKind::BossHit).at(f64::from(i), 10.0)).collect();
        painter.add_flashes(&hits);
        painter.add_flashes(&[GameEvent::new(GameEventKind::WaveStarted)]);
        assert_eq!(painter.flash_count(), MAX_FLASHES);
        painter.update(FLASH_SECONDS / 2.0);
        assert_eq!(painter.flash_count(), MAX_FLASHES);
        painter.update(FLASH_SECONDS);
        assert_eq!(painter.flash_count(), 0);
        painter.add_flashes(&[GameEvent::new(GameEventKind::PlayerHit)]);
        painter.clear_flashes();
        assert_eq!(painter.flash_count(), 0);
    }

    #[test]
    fn the_backdrop_tiles_the_whole_playfield_and_scrolls() {
        let images = TestImages::new();
        let mut painter = PlayfieldPainter::new();
        let mut frame = FrameLists::new(TestImages::new().images);
        painter.paint_backdrop(&mut frame, SpaceBackground::Blue, Some(sprite_catalog::planet(2)), 100.0, 100.0, 200.0, 0.8);
        let keys = images.image_keys(&frame.world);
        let tiles = keys.iter().filter(|k| k.as_str() == SpaceBackground::Blue.key()).count();
        assert_eq!(tiles, 5 * 5, "five columns by five rows of 256 px tiles cover 1280 x 720 while scrolling");
        assert!(keys.contains(&sprite_catalog::planet(2).to_string()));
        painter.star_speed = 2.0;
        painter.update(1.0);
        assert!((painter.scroll_time - 2.0).abs() < 1e-12);
    }
}

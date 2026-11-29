//! Which picture every game object is drawn with: the role, colour, power-up and boss-part
//! tables of the design turned into IMAGE KEYS over [`crate::assets::keys`]. An image key is an
//! atlas frame (`"<atlas key>#<frame>"`) or a loose picture's asset key (planets, backgrounds,
//! pack previews).

use brixinvaders_rules::{sector_rules, BossSectionKind, EnemyColour, EnemyRole, MeteorSize, PowerUpKind};

use crate::assets::keys::{self, SpaceBackground, EXTENSION_ATLAS, MAIN_ATLAS};
use crate::assets::loading::frame_key;

/// The number of flame frames cycled behind the player ship.
pub const THRUST_FRAME_COUNT: i32 = 4;

/// How far the extension pack's ship art is turned (clockwise degrees) so a boss faces DOWN the
/// screen: the pack draws its ships nose-up.
pub const BOSS_SHIP_FACING: f64 = 180.0;

/// How far the pack's missile art is turned so rotation 0 means "flying right" (the art points up).
pub const MISSILE_ART_OFFSET: f64 = 90.0;

fn main(frame: &str) -> String {
    frame_key(MAIN_ATLAS, frame)
}

fn extension(frame: &str) -> String {
    frame_key(EXTENSION_ATLAS, frame)
}

fn wrap(index: i32, count: usize) -> usize {
    index.rem_euclid(count as i32) as usize
}

/// The player's ship; shape 0..2, colour 0..3.
pub fn player_ship(shape: i32, colour: i32) -> String {
    main(&keys::ships::player(shape, colour))
}

/// The small life icon of a ship.
pub fn life_icon(shape: i32, colour: i32) -> String {
    main(&keys::ships::life(shape, colour))
}

/// The damage overlay of a ship for a damage tier of 1 or 2 (`None` at tier 0).
pub fn damage_overlay(shape: i32, damage_tier: i32) -> Option<String> {
    (damage_tier > 0).then(|| main(&keys::ships::damage(shape, damage_tier.min(3))))
}

/// A formation enemy (five shapes = five roles, four colours = point tiers).
pub fn enemy(role: EnemyRole, colour: EnemyColour) -> String {
    main(&keys::enemies::enemy(role as i32, colour as i32))
}

/// The bubble round a shielded enemy.
pub fn enemy_shield() -> String {
    main(keys::shields::ENEMY)
}

/// The player's shield bubble for a strength of 1..3.
pub fn player_shield(strength: i32) -> String {
    main(&keys::shields::for_strength(strength))
}

/// The bonus UFO (its colour follows its id, so each crossing looks different).
pub fn ufo(id: i32) -> String {
    main(keys::UFOS[wrap(id, keys::UFOS.len())])
}

/// A player bolt (green while the piercing laser is active for it).
pub fn player_bolt(piercing: bool) -> String {
    main(if piercing { keys::lasers::PLAYER_PIERCING_BOLT } else { keys::lasers::PLAYER_BOLT })
}

/// An enemy bolt.
pub fn enemy_bolt() -> String {
    main(keys::lasers::ENEMY_BOLT)
}

/// A homing missile.
pub fn missile() -> String {
    extension(keys::bosses::HOMING_MISSILE)
}

/// The flash where a player bolt hits.
pub fn player_impact() -> String {
    main(keys::lasers::PLAYER_IMPACT)
}

/// The flash where an enemy bolt hits.
pub fn enemy_impact() -> String {
    main(keys::lasers::ENEMY_IMPACT)
}

/// A meteor (the picture follows its id).
pub fn meteor(id: i32, size: MeteorSize) -> String {
    let frames: &[&str] = if size == MeteorSize::Big { &keys::meteors::BIG } else { &keys::meteors::SMALL };
    main(frames[wrap(id, frames.len())])
}

/// A power-up drop, or its HUD icon.
pub fn power_up(kind: PowerUpKind) -> String {
    main(keys::POWER_UPS[kind.index()])
}

/// The HUD bomb icon.
pub fn bomb_icon() -> String {
    main(keys::ui::BOMB_ICON)
}

/// A thrust flame frame (the animation step wraps).
pub fn thrust(index: i32) -> String {
    main(keys::effects::FLAMES[wrap(index, THRUST_FRAME_COUNT as usize)])
}

/// The speed-boost streak beside the ship.
pub fn speed_streak() -> String {
    main(keys::effects::SPEED)
}

/// A background star sprite (wraps over three).
pub fn star(index: i32) -> String {
    main(keys::effects::STARS[wrap(index, keys::effects::STARS.len())])
}

/// The picture of one boss section; `design` 1..5 picks the core ship.
pub fn boss_section(kind: BossSectionKind, design: i32) -> String {
    match kind {
        BossSectionKind::Core => extension(keys::bosses::core_for_design(design)),
        BossSectionKind::Turret => main(keys::turrets::BASE_BIG),
        BossSectionKind::Cannon => extension(keys::bosses::CANNON),
        BossSectionKind::MissileBay => extension(keys::bosses::MISSILE_BAY),
    }
}

/// The gun drawn on a boss turret.
pub fn boss_turret_gun() -> String {
    main(keys::turrets::GUN01)
}

/// The armour plate over the core while it is armoured.
pub fn boss_armour() -> String {
    extension(keys::bosses::ARMOUR_PLATE)
}

/// A smoke puff (boss damage, wreckage; wraps).
pub fn puff(index: i32) -> String {
    extension(keys::bosses::PUFFS[wrap(index, keys::bosses::PUFFS.len())])
}

/// A menu button plate (wraps).
pub fn button(index: i32) -> String {
    main(keys::ui::BUTTONS[wrap(index, keys::ui::BUTTONS.len())])
}

/// The menu cursor.
pub fn cursor() -> String {
    main(keys::ui::CURSOR)
}

/// A planet backdrop by planet number (one of the painted planets: 0..5, 7, 9; another number
/// falls back to planet 7).
pub fn planet(number: i32) -> &'static str {
    keys::PLANETS.iter().find(|(n, _)| *n == number).map(|(_, k)| *k).unwrap_or(keys::PLANETS[6].1)
}

/// A tiling space background.
pub fn background(background: SpaceBackground) -> &'static str {
    background.key()
}

/// The planet behind a sector's briefing and playfield (designs 1..5 get planets 1, 3, 5, 7, 9).
pub fn sector_planet(sector: i32) -> &'static str {
    planet(sector_rules::design_of(sector.max(1)) * 2 - 1)
}

/// The space background of a sector.
pub fn sector_background(sector: i32) -> SpaceBackground {
    match sector_rules::design_of(sector.max(1)) {
        1 => SpaceBackground::Blue,
        2 => SpaceBackground::DarkPurple,
        3 => SpaceBackground::Black,
        4 => SpaceBackground::Purple,
        _ => SpaceBackground::DarkPurple,
    }
}

/// The pack preview pictures shown on the Kenney card.
pub const PACK_PREVIEWS: [&str; 3] = [keys::promo::REMASTERED_PREVIEW, keys::promo::EXTENSION_PREVIEW, keys::promo::PLANETS_PREVIEW];

/// Kenney's bundle picture on the Kenney card (the desktop's `SpriteCatalog.PromoCard`).
pub const PROMO_CARD: &str = keys::promo::BUNDLE;

/// Every loose picture the game draws.
pub fn loose_pictures() -> Vec<String> {
    keys::PLANETS.iter().map(|(_, k)| *k).chain(keys::BACKGROUNDS).chain(PACK_PREVIEWS).chain([PROMO_CARD]).map(str::to_string).collect()
}

/// Every atlas frame image key the game can draw (the full set of frames it uses).
pub fn all_atlas_frames() -> Vec<String> {
    let mut frames = Vec::new();
    for shape in 0..3 {
        for colour in 0..4 {
            frames.push(player_ship(shape, colour));
            frames.push(life_icon(shape, colour));
        }
        for tier in 1..=3 {
            frames.push(main(&keys::ships::damage(shape, tier)));
        }
    }
    for role in EnemyRole::ALL {
        for colour in EnemyColour::ALL {
            frames.push(enemy(role, colour));
        }
    }
    frames.extend(keys::UFOS.iter().map(|f| main(f)));
    for f in [
        keys::lasers::PLAYER_BOLT,
        keys::lasers::PLAYER_PIERCING_BOLT,
        keys::lasers::ENEMY_BOLT,
        keys::lasers::PLAYER_IMPACT,
        keys::lasers::ENEMY_IMPACT,
        keys::effects::SPEED,
        keys::ui::BOMB_ICON,
        keys::ui::CURSOR,
        keys::turrets::BASE_BIG,
        keys::turrets::GUN01,
        keys::ship_upgrades::NOSE_CANNON,
        keys::ship_upgrades::BOOST_ENGINE,
        keys::ship_upgrades::EMITTER_GLOW,
    ] {
        frames.push(main(f));
    }
    frames.extend(keys::effects::FLAMES.iter().map(|f| main(f)));
    frames.extend(keys::effects::STARS.iter().map(|f| main(f)));
    frames.extend((1..=3).map(player_shield));
    frames.extend(keys::meteors::BIG.iter().chain(keys::meteors::SMALL.iter()).map(|f| main(f)));
    frames.extend(keys::POWER_UPS.iter().map(|f| main(f)));
    frames.extend(keys::ui::BUTTONS.iter().map(|f| main(f)));
    frames.extend(keys::bosses::CORES.iter().chain(keys::bosses::PUFFS.iter()).map(|f| extension(f)));
    for f in [
        keys::bosses::CANNON,
        keys::bosses::MISSILE_BAY,
        keys::bosses::ARMOUR_PLATE,
        keys::bosses::HOMING_MISSILE,
        keys::ship_upgrade_parts::SPREAD_POD,
        keys::ship_upgrade_parts::EMITTER_BARREL,
    ] {
        frames.push(extension(f));
    }
    let mut seen = std::collections::HashSet::new();
    frames.retain(|f| seen.insert(f.clone()));
    frames
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assets::manifest;
    use brixinvaders_rules::GameSetup;

    fn pinned(key: &str) {
        assert!(all_atlas_frames().iter().any(|k| k == key), "'{key}' must be a frame the game pins");
    }

    #[test]
    fn every_enemy_role_and_colour_has_a_frame() {
        for role in EnemyRole::ALL {
            for colour in EnemyColour::ALL {
                pinned(&enemy(role, colour));
            }
        }
    }

    #[test]
    fn the_five_roles_are_five_different_shapes() {
        let shapes: std::collections::HashSet<String> = EnemyRole::ALL.iter().map(|r| enemy(*r, EnemyColour::Red)).collect();
        assert_eq!(shapes.len(), 5);
    }

    #[test]
    fn every_ship_shape_and_colour_has_a_ship_and_a_life_icon() {
        for shape in 0..GameSetup::SHIP_SHAPE_COUNT {
            for colour in 0..GameSetup::SHIP_COLOUR_COUNT {
                pinned(&player_ship(shape, colour));
                pinned(&life_icon(shape, colour));
            }
        }
    }

    #[test]
    fn damage_overlay_shows_at_two_thirds_and_one_third_hull_only() {
        for shape in 0..GameSetup::SHIP_SHAPE_COUNT {
            assert_eq!(damage_overlay(shape, 0), None);
            pinned(&damage_overlay(shape, 1).expect("tier 1"));
            pinned(&damage_overlay(shape, 2).expect("tier 2"));
        }
    }

    #[test]
    fn every_power_up_has_a_frame() {
        for kind in PowerUpKind::ALL {
            pinned(&power_up(kind));
        }
    }

    #[test]
    fn every_boss_part_of_every_design_has_a_frame() {
        for kind in [BossSectionKind::Core, BossSectionKind::Turret, BossSectionKind::Cannon, BossSectionKind::MissileBay] {
            for design in 1..=sector_rules::SECTORS_PER_LOOP {
                pinned(&boss_section(kind, design));
            }
        }
        pinned(&boss_turret_gun());
        pinned(&boss_armour());
    }

    #[test]
    fn every_boss_design_has_its_own_core_ship() {
        let cores: std::collections::HashSet<String> =
            (1..=sector_rules::SECTORS_PER_LOOP).map(|d| boss_section(BossSectionKind::Core, d)).collect();
        assert_eq!(cores.len(), sector_rules::SECTORS_PER_LOOP as usize);
    }

    #[test]
    fn projectiles_shields_effects_and_ui_have_frames() {
        for key in [
            player_bolt(false),
            player_bolt(true),
            enemy_bolt(),
            missile(),
            player_impact(),
            enemy_impact(),
            enemy_shield(),
            bomb_icon(),
            speed_streak(),
            cursor(),
        ] {
            pinned(&key);
        }
        for strength in 1..=3 {
            pinned(&player_shield(strength));
        }
    }

    #[test]
    fn cycled_frames_wrap_for_any_index() {
        for index in [-7, 0, 1, 2, 3, 4, 99] {
            pinned(&ufo(index));
            pinned(&thrust(index));
            pinned(&star(index));
            pinned(&puff(index));
            pinned(&button(index));
            pinned(&meteor(index, MeteorSize::Big));
            pinned(&meteor(index, MeteorSize::Small));
        }
    }

    #[test]
    fn loose_pictures_are_manifest_pictures() {
        for key in loose_pictures() {
            assert!(manifest::path_of(&key).is_some(), "{key} is not in the manifest");
        }
    }

    #[test]
    fn every_sector_has_a_painted_planet_and_a_background() {
        for sector in 1..=12 {
            assert!(keys::PLANETS.iter().any(|(_, k)| *k == sector_planet(sector)));
            assert!(SpaceBackground::ALL.contains(&sector_background(sector)));
        }
        assert_eq!(sector_planet(1), "kenney:planets/Planets/planet01");
        assert_eq!(sector_planet(5), "kenney:planets/Planets/planet09");
        assert_eq!(planet(8), planet(7), "an unpainted planet falls back");
    }
}

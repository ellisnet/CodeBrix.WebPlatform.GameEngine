//! The asset keys and atlas frame names the game draws and plays, as the desktop game's asset
//! keys spell them (`kenney:<pack>/<path without extension>`), so both games can share the
//! catalog. Frame names are the atlas XML's names without the `.png` ending.
//!
//! The atlas XML files are Kenney's, byte for byte, so every frame name here is Kenney's own.

/// The remastered pack's main atlas (ships, enemies, bolts, power-ups, interface).
pub const MAIN_ATLAS: &str = "kenney:space-shooter-remastered/Spritesheet/sheet";

/// The extension pack's atlas (boss cores, station pieces, ship parts, missiles, smoke).
pub const EXTENSION_ATLAS: &str = "kenney:space-shooter-extension/Spritesheet/spaceShooter2_spritesheet";

/// The player's ships and their life icons (main atlas).
pub mod ships {
    /// The four ship colours, as the frame names spell them.
    pub const COLOURS: [&str; 4] = ["blue", "green", "orange", "red"];

    /// A player ship frame ("playerShip2_orange"); shape 0..2, colour 0..3 (both wrap).
    pub fn player(shape: i32, colour: i32) -> String {
        format!("playerShip{}_{}", shape.rem_euclid(3) + 1, COLOURS[colour.rem_euclid(4) as usize])
    }

    /// A life icon frame ("playerLife1_blue").
    pub fn life(shape: i32, colour: i32) -> String {
        format!("playerLife{}_{}", shape.rem_euclid(3) + 1, COLOURS[colour.rem_euclid(4) as usize])
    }

    /// A damage overlay frame ("playerShip1_damage2"); tier 1..3.
    pub fn damage(shape: i32, tier: i32) -> String {
        format!("playerShip{}_damage{}", shape.rem_euclid(3) + 1, tier.clamp(1, 3))
    }
}

/// The formation enemies (main atlas): five shapes are the five roles, four colours the tiers.
pub mod enemies {
    /// The enemy colours, as the frame names spell them.
    pub const COLOURS: [&str; 4] = ["Black", "Blue", "Green", "Red"];

    /// An enemy frame ("enemyRed3"); role 0..4, colour 0..3 (both wrap).
    pub fn enemy(role: i32, colour: i32) -> String {
        format!("enemy{}{}", COLOURS[colour.rem_euclid(4) as usize], role.rem_euclid(5) + 1)
    }
}

/// The bonus UFOs (main atlas).
pub const UFOS: [&str; 4] = ["ufoBlue", "ufoGreen", "ufoRed", "ufoYellow"];

/// Bolts and their impacts (main atlas).
pub mod lasers {
    /// The player's bolt.
    pub const PLAYER_BOLT: &str = "laserBlue01";
    /// The player's bolt while the piercing laser is active.
    pub const PLAYER_PIERCING_BOLT: &str = "laserGreen11";
    /// An enemy bolt.
    pub const ENEMY_BOLT: &str = "laserRed01";
    /// The flash where a player bolt hits.
    pub const PLAYER_IMPACT: &str = "laserBlue08";
    /// The flash where an enemy bolt hits.
    pub const ENEMY_IMPACT: &str = "laserRed08";
}

/// Flames, stars and the speed streak (main atlas). The `fire..` frames are flames.
pub mod effects {
    /// The twenty flame frames.
    pub const FLAMES: [&str; 20] = [
        "fire00", "fire01", "fire02", "fire03", "fire04", "fire05", "fire06", "fire07", "fire08", "fire09", "fire10", "fire11",
        "fire12", "fire13", "fire14", "fire15", "fire16", "fire17", "fire18", "fire19",
    ];
    /// The three star sprites.
    pub const STARS: [&str; 3] = ["star1", "star2", "star3"];
    /// The speed streak.
    pub const SPEED: &str = "speed";
}

/// Shield bubbles (main atlas).
pub mod shields {
    /// The bubble round a shielded enemy.
    pub const ENEMY: &str = "shield1";

    /// The player's bubble for a strength of 1..3 (clamped).
    pub fn for_strength(strength: i32) -> String {
        format!("shield{}", strength.clamp(1, 3))
    }
}

/// Meteors (main atlas).
pub mod meteors {
    /// The big meteors.
    pub const BIG: [&str; 8] = [
        "meteorBrown_big1", "meteorBrown_big2", "meteorBrown_big3", "meteorBrown_big4", "meteorGrey_big1", "meteorGrey_big2",
        "meteorGrey_big3", "meteorGrey_big4",
    ];
    /// The small meteors.
    pub const SMALL: [&str; 4] = ["meteorBrown_small1", "meteorBrown_small2", "meteorGrey_small1", "meteorGrey_small2"];
}

/// Power-up drops and HUD icons (main atlas), by `PowerUpKind` order: spread shot, rapid fire,
/// piercing laser, shield bubble, speed boost, extra life, bomb.
pub const POWER_UPS: [&str; 7] =
    ["powerupBlue_star", "powerupYellow_bolt", "powerupGreen_bolt", "powerupBlue_shield", "powerupYellow_star", "pill_green", "powerupRed_star"];

/// Interface pictures (main atlas).
pub mod ui {
    /// The HUD bomb icon.
    pub const BOMB_ICON: &str = "powerupRed_star";
    /// The menu cursor.
    pub const CURSOR: &str = "cursor";
    /// The button plates.
    pub const BUTTONS: [&str; 4] = ["buttonBlue", "buttonGreen", "buttonRed", "buttonYellow"];
}

/// Turret pieces from the main atlas (boss turrets: a base with a gun on top).
pub mod turrets {
    /// Big turret base.
    pub const BASE_BIG: &str = "turretBase_big";
    /// The gun drawn on a boss turret, aimed at the player.
    pub const GUN01: &str = "gun01";
}

/// Boss pieces, missiles and smoke (extension atlas).
pub mod bosses {
    /// The core ship of each sector design 1..5.
    pub const CORES: [&str; 5] = ["spaceShips_001", "spaceShips_005", "spaceShips_004", "spaceShips_009", "spaceShips_007"];
    /// The cannon section.
    pub const CANNON: &str = "spaceStation_031";
    /// The missile bay section.
    pub const MISSILE_BAY: &str = "spaceStation_030";
    /// The armour plate.
    pub const ARMOUR_PLATE: &str = "spaceStation_001";
    /// A homing missile.
    pub const HOMING_MISSILE: &str = "spaceMissiles_012";
    /// The smoke puffs over a destroyed section.
    pub const PUFFS: [&str; 9] = [
        "spaceEffects_008", "spaceEffects_009", "spaceEffects_010", "spaceEffects_011", "spaceEffects_012", "spaceEffects_013",
        "spaceEffects_014", "spaceEffects_015", "spaceEffects_016",
    ];

    /// The core ship of a sector design (clamped to 1..5).
    pub fn core_for_design(design: i32) -> &'static str {
        CORES[(design.clamp(1, 5) - 1) as usize]
    }
}

/// The ship's upgrade parts from the main atlas.
pub mod ship_upgrades {
    /// Rapid fire: the long cannon barrel under the nose (muzzle drawn pointing down; rotate 180).
    pub const NOSE_CANNON: &str = "gun08";
    /// The boost engine nacelle.
    pub const BOOST_ENGINE: &str = "engine1";
    /// The boost flames.
    pub const BOOST_FLAMES: [&str; 4] = ["fire04", "fire05", "fire14", "fire15"];
    /// The green charge on the piercing emitters.
    pub const EMITTER_GLOW: &str = "laserGreen08";
}

/// The ship's upgrade parts from the extension atlas.
pub mod ship_upgrade_parts {
    /// Spread shot: the gun pod on each wing tip.
    pub const SPREAD_POD: &str = "spaceParts_093";
    /// The emitter barrel beside the cockpit (piercing laser).
    pub const EMITTER_BARREL: &str = "spaceParts_092";
}

/// The tiling space backgrounds (loose 256 px pictures).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SpaceBackground {
    /// Black.
    Black = 0,
    /// Blue.
    Blue = 1,
    /// Dark purple.
    DarkPurple = 2,
    /// Purple.
    Purple = 3,
}

impl SpaceBackground {
    /// Every background.
    pub const ALL: [SpaceBackground; 4] =
        [SpaceBackground::Black, SpaceBackground::Blue, SpaceBackground::DarkPurple, SpaceBackground::Purple];

    /// The picture's asset key.
    pub fn key(self) -> &'static str {
        BACKGROUNDS[self as usize]
    }
}

/// The background pictures' keys, in [`SpaceBackground`] order.
pub const BACKGROUNDS: [&str; 4] = [
    "kenney:space-shooter-remastered/Backgrounds/black",
    "kenney:space-shooter-remastered/Backgrounds/blue",
    "kenney:space-shooter-remastered/Backgrounds/darkPurple",
    "kenney:space-shooter-remastered/Backgrounds/purple",
];

/// The planets the game paints (1280 px pictures), by planet number. Planets 06 and 08 are never
/// painted and are not in the sample.
pub const PLANETS: [(i32, &str); 8] = [
    (0, "kenney:planets/Planets/planet00"),
    (1, "kenney:planets/Planets/planet01"),
    (2, "kenney:planets/Planets/planet02"),
    (3, "kenney:planets/Planets/planet03"),
    (4, "kenney:planets/Planets/planet04"),
    (5, "kenney:planets/Planets/planet05"),
    (7, "kenney:planets/Planets/planet07"),
    (9, "kenney:planets/Planets/planet09"),
];

/// The pictures shown on the Kenney card: the pack previews and Kenney's bundle picture.
pub mod promo {
    /// Kenney's own promotional picture of the Kenney game assets bundle (not part of any pack; the
    /// desktop game's key).
    pub const BUNDLE: &str = "promo/Kenney_asset_bundle";
    /// The remastered pack's preview.
    pub const REMASTERED_PREVIEW: &str = "kenney:space-shooter-remastered/preview";
    /// The extension pack's preview.
    pub const EXTENSION_PREVIEW: &str = "kenney:space-shooter-extension/Preview";
    /// The planets pack's preview.
    pub const PLANETS_PREVIEW: &str = "kenney:planets/Preview";
}

/// The two faces of the Kenney future font (the remastered pack's bonus fonts).
pub mod fonts {
    /// The future face (headings, menus, the HUD).
    pub const FUTURE: &str = "kenney:space-shooter-remastered/Bonus/kenvector_future";
    /// The thin face (body text, footers).
    pub const FUTURE_THIN: &str = "kenney:space-shooter-remastered/Bonus/kenvector_future_thin";
}

/// The sound effects' keys (each is also the name the sound is loaded under in the audio engine).
pub mod sfx {
    /// The player fires.
    pub const PLAYER_LASER: &str = "kenney:space-shooter-remastered/Bonus/sfx_laser1";
    /// An enemy fires a bolt.
    pub const ENEMY_LASER: &str = "kenney:space-shooter-remastered/Bonus/sfx_laser2";
    /// A boss section fires.
    pub const BOSS_LASER: &str = "kenney:sci-fi-sounds/Audio/laserLarge_000";
    /// A homing missile leaving its carrier.
    pub const MISSILE_LAUNCH: &str = "kenney:sci-fi-sounds/Audio/thrusterFire_000";
    /// A small explosion (an enemy, a missile, a meteor).
    pub const EXPLOSION_SMALL: &str = "kenney:sci-fi-sounds/Audio/explosionCrunch_000";
    /// A medium explosion (the UFO).
    pub const EXPLOSION_MEDIUM: &str = "kenney:sci-fi-sounds/Audio/explosionCrunch_002";
    /// A large explosion (the player's ship).
    pub const EXPLOSION_LARGE: &str = "kenney:sci-fi-sounds/Audio/lowFrequency_explosion_000";
    /// The UFO's engine.
    pub const UFO: &str = "kenney:sci-fi-sounds/Audio/spaceEngineLow_000";
    /// A power-up collected.
    pub const POWER_UP_PICKUP: &str = "kenney:digital-audio/Audio/powerUp2";
    /// A power-up lost.
    pub const POWER_UP_LOST: &str = "kenney:digital-audio/Audio/phaserDown3";
    /// The shield bubble collected.
    pub const SHIELD_UP: &str = "kenney:space-shooter-remastered/Bonus/sfx_shieldUp";
    /// The shield absorbing a hit.
    pub const SHIELD_HIT: &str = "kenney:space-shooter-remastered/Bonus/sfx_shieldDown";
    /// The player hit.
    pub const PLAYER_HIT: &str = "kenney:space-shooter-remastered/Bonus/sfx_zap";
    /// An enemy's shield broken.
    pub const ENEMY_SHIELD_BROKEN: &str = "kenney:sci-fi-sounds/Audio/forceField_001";
    /// A hit on armour.
    pub const ARMOUR_HIT: &str = "kenney:sci-fi-sounds/Audio/impactMetal_002";
    /// A hit on the boss.
    pub const BOSS_HIT: &str = "kenney:sci-fi-sounds/Audio/impactMetal_000";
    /// A boss section destroyed.
    pub const BOSS_SECTION_DESTROYED: &str = "kenney:sci-fi-sounds/Audio/explosionCrunch_004";
    /// The boss changing phase.
    pub const BOSS_PHASE: &str = "kenney:digital-audio/Audio/phaserDown2";
    /// The boss's final explosion.
    pub const BOSS_EXPLOSION: &str = "kenney:sci-fi-sounds/Audio/lowFrequency_explosion_001";
    /// The boss-warning stinger.
    pub const BOSS_WARNING: &str = "kenney:digital-audio/Audio/lowThreeTone";
    /// A bomb.
    pub const BOMB: &str = "kenney:sci-fi-sounds/Audio/forceField_000";
    /// An extra life.
    pub const EXTRA_LIFE: &str = "kenney:digital-audio/Audio/threeTone1";
    /// The chain multiplier rising.
    pub const CHAIN_UP: &str = "kenney:digital-audio/Audio/pepSound1";
    /// A long chain broken.
    pub const CHAIN_BROKEN: &str = "kenney:digital-audio/Audio/lowDown";
    /// A wave starting.
    pub const WAVE_START: &str = "kenney:digital-audio/Audio/twoTone1";
    /// A sector cleared.
    pub const SECTOR_CLEAR: &str = "kenney:digital-audio/Audio/powerUp7";
    /// The formation reaching the bottom.
    pub const FORMATION_LANDED: &str = "kenney:digital-audio/Audio/zapThreeToneDown";
    /// The four march notes.
    pub const MARCH: [&str; 4] = [
        "kenney:digital-audio/Audio/pepSound2",
        "kenney:digital-audio/Audio/pepSound3",
        "kenney:digital-audio/Audio/pepSound4",
        "kenney:digital-audio/Audio/pepSound5",
    ];
    /// A menu cursor move.
    pub const MENU_MOVE: &str = "kenney:digital-audio/Audio/tone1";
    /// A menu confirm (also opening a link).
    pub const MENU_CONFIRM: &str = "kenney:digital-audio/Audio/highUp";
    /// A menu back.
    pub const MENU_BACK: &str = "kenney:digital-audio/Audio/highDown";
    /// The game-over stinger.
    pub const GAME_OVER: &str = "kenney:space-shooter-remastered/Bonus/sfx_lose";
    /// A high score submitted.
    pub const HIGH_SCORE: &str = "kenney:digital-audio/Audio/zapThreeToneUp";
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_names_follow_the_kenney_patterns_and_wrap() {
        assert_eq!(ships::player(1, 2), "playerShip2_orange");
        assert_eq!(ships::player(3, -1), "playerShip1_red");
        assert_eq!(ships::life(2, 0), "playerLife3_blue");
        assert_eq!(ships::damage(0, 5), "playerShip1_damage3");
        assert_eq!(enemies::enemy(2, 3), "enemyRed3");
        assert_eq!(enemies::enemy(-1, 0), "enemyBlack5");
        assert_eq!(shields::for_strength(9), "shield3");
        assert_eq!(bosses::core_for_design(0), "spaceShips_001");
        assert_eq!(bosses::core_for_design(5), "spaceShips_007");
        assert_eq!(SpaceBackground::Purple.key(), BACKGROUNDS[3]);
    }
}

//! THE table from game events (and menu actions) to sound effects: the one place that decides
//! what the game sounds like. Every event kind is either mapped here or listed in
//! [`SILENT_KINDS`]. Volumes and priorities are the desktop game's.

use brixinvaders_rules::{GameEvent, GameEventKind, PowerUpKind, Scoring};

use crate::assets::keys::sfx;

/// Every sound effect the game plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(missing_docs)]
pub enum SoundEffect {
    PlayerLaser,
    EnemyLaser,
    BossLaser,
    MissileLaunch,
    ExplosionSmall,
    ExplosionMedium,
    ExplosionLarge,
    Ufo,
    PowerUpPickup,
    PowerUpLost,
    ShieldUp,
    ShieldHit,
    PlayerHit,
    EnemyShieldBroken,
    ArmourHit,
    BossHit,
    BossSectionDestroyed,
    BossPhase,
    BossExplosion,
    Bomb,
    ExtraLife,
    ChainUp,
    ChainBroken,
    WaveStart,
    SectorClear,
    FormationLanded,
    March0,
    March1,
    March2,
    March3,
    MenuMove,
    MenuConfirm,
    MenuBack,
    HighScore,
}

impl SoundEffect {
    /// The effect's sound key (also the name it is loaded under in the audio engine).
    pub fn key(self) -> &'static str {
        use SoundEffect::*;
        match self {
            PlayerLaser => sfx::PLAYER_LASER,
            EnemyLaser => sfx::ENEMY_LASER,
            BossLaser => sfx::BOSS_LASER,
            MissileLaunch => sfx::MISSILE_LAUNCH,
            ExplosionSmall => sfx::EXPLOSION_SMALL,
            ExplosionMedium => sfx::EXPLOSION_MEDIUM,
            ExplosionLarge => sfx::EXPLOSION_LARGE,
            Ufo => sfx::UFO,
            PowerUpPickup => sfx::POWER_UP_PICKUP,
            PowerUpLost => sfx::POWER_UP_LOST,
            ShieldUp => sfx::SHIELD_UP,
            ShieldHit => sfx::SHIELD_HIT,
            PlayerHit => sfx::PLAYER_HIT,
            EnemyShieldBroken => sfx::ENEMY_SHIELD_BROKEN,
            ArmourHit => sfx::ARMOUR_HIT,
            BossHit => sfx::BOSS_HIT,
            BossSectionDestroyed => sfx::BOSS_SECTION_DESTROYED,
            BossPhase => sfx::BOSS_PHASE,
            BossExplosion => sfx::BOSS_EXPLOSION,
            Bomb => sfx::BOMB,
            ExtraLife => sfx::EXTRA_LIFE,
            ChainUp => sfx::CHAIN_UP,
            ChainBroken => sfx::CHAIN_BROKEN,
            WaveStart => sfx::WAVE_START,
            SectorClear => sfx::SECTOR_CLEAR,
            FormationLanded => sfx::FORMATION_LANDED,
            March0 => sfx::MARCH[0],
            March1 => sfx::MARCH[1],
            March2 => sfx::MARCH[2],
            March3 => sfx::MARCH[3],
            MenuMove => sfx::MENU_MOVE,
            MenuConfirm => sfx::MENU_CONFIRM,
            MenuBack => sfx::MENU_BACK,
            HighScore => sfx::HIGH_SCORE,
        }
    }
}

/// One sound to play: which effect, how loud (0..1; the effects and master buses apply on top)
/// and how important it is when the voice pool is full (higher wins).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoundCue {
    /// The effect.
    pub effect: SoundEffect,
    /// The play volume.
    pub volume: f32,
    /// The pool priority.
    pub priority: i32,
}

impl SoundCue {
    /// A cue.
    pub const fn new(effect: SoundEffect, volume: f32, priority: i32) -> SoundCue {
        SoundCue { effect, volume, priority }
    }

    /// The effect's sound key.
    pub fn key(&self) -> &'static str {
        self.effect.key()
    }
}

/// A menu cursor move.
pub const MENU_MOVE: SoundCue = SoundCue::new(SoundEffect::MenuMove, 0.6, 5);

/// A menu confirm (also opening a link).
pub const MENU_CONFIRM: SoundCue = SoundCue::new(SoundEffect::MenuConfirm, 0.7, 5);

/// A menu back.
pub const MENU_BACK: SoundCue = SoundCue::new(SoundEffect::MenuBack, 0.7, 5);

/// A new high score.
pub const HIGH_SCORE: SoundCue = SoundCue::new(SoundEffect::HighScore, 0.9, 9);

/// The events that make no sound here: they are shown, not heard, another event sounds, or the
/// music director plays them as stingers (the boss warning and the game over).
pub const SILENT_KINDS: [GameEventKind; 14] = [
    GameEventKind::WaveCleared,
    GameEventKind::BonusAwarded,
    GameEventKind::DiverLaunched,
    GameEventKind::FormationDropped,
    GameEventKind::PlayerRespawned,
    GameEventKind::PowerUpDropped,
    GameEventKind::PowerUpExpired,
    GameEventKind::UfoEscaped,
    GameEventKind::MissileExpired,
    GameEventKind::MeteorShowerStarted,
    GameEventKind::MeteorShowerEnded,
    GameEventKind::BossAppeared,
    GameEventKind::BossIncoming,
    GameEventKind::GameOver,
];

/// The note of the four-note march for a `FormationStepped` value (wraps).
pub fn march_note(note: i32) -> SoundEffect {
    match note.rem_euclid(4) {
        0 => SoundEffect::March0,
        1 => SoundEffect::March1,
        2 => SoundEffect::March2,
        _ => SoundEffect::March3,
    }
}

/// The sound an event makes, if any.
pub fn cue_for(event: &GameEvent) -> Option<SoundCue> {
    use GameEventKind as K;
    use SoundEffect as S;
    let cue = |effect, volume, priority| Some(SoundCue::new(effect, volume, priority));
    match event.kind {
        K::WaveStarted => cue(S::WaveStart, 0.7, 6),
        K::SectorCleared => cue(S::SectorClear, 0.9, 9),
        K::PlayerFired => cue(S::PlayerLaser, 0.45, 2),
        K::EnemyFired if event.value > 1 => cue(S::BossLaser, 0.55, 3),
        K::EnemyFired => cue(S::EnemyLaser, 0.35, 1),
        K::MissileLaunched => cue(S::MissileLaunch, 0.5, 3),
        K::BombDetonated => cue(S::Bomb, 1.0, 8),
        K::EnemyShieldBroken => cue(S::EnemyShieldBroken, 0.6, 3),
        K::EnemyDestroyed => cue(S::ExplosionSmall, 0.55, 3),
        K::FormationStepped => cue(march_note(event.value), 0.5, 1),
        K::FormationLanded => cue(S::FormationLanded, 1.0, 9),
        K::PlayerHit => cue(S::PlayerHit, 0.9, 8),
        K::ShieldAbsorbed => cue(S::ShieldHit, 0.8, 7),
        K::PlayerDestroyed => cue(S::ExplosionLarge, 1.0, 9),
        K::PowerUpCollected => match event.power_up {
            PowerUpKind::ShieldBubble => cue(S::ShieldUp, 0.8, 6),
            PowerUpKind::ExtraLife => cue(S::ExtraLife, 0.9, 7),
            _ => cue(S::PowerUpPickup, 0.8, 6),
        },
        K::PowerUpLost => cue(S::PowerUpLost, 0.4, 2),
        K::UfoAppeared => cue(S::Ufo, 0.5, 4),
        K::UfoDestroyed => cue(S::ExplosionMedium, 0.8, 6),
        K::MissileDestroyed => cue(S::ExplosionSmall, 0.45, 3),
        K::MeteorHit => cue(S::ArmourHit, 0.4, 2),
        K::MeteorDestroyed => cue(S::ExplosionSmall, 0.5, 3),
        // Only a long chain's end is worth a sound.
        K::ChainBroken if event.value >= Scoring::CHAIN_STEP => cue(S::ChainBroken, 0.5, 4),
        K::ChainBroken => None,
        // Sent on every change; only a rise past x1 sounds (a break is ChainBroken's).
        K::ChainMultiplierChanged if event.value >= 2 => cue(S::ChainUp, 0.7, 5),
        K::ChainMultiplierChanged => None,
        K::BossHit if event.value == 1 => cue(S::ArmourHit, 0.45, 3),
        K::BossHit => cue(S::BossHit, 0.5, 3),
        K::BossPhaseChanged => cue(S::BossPhase, 0.9, 8),
        K::BossSectionDestroyed => cue(S::BossSectionDestroyed, 0.9, 8),
        K::BossDefeated => cue(S::BossExplosion, 1.0, 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assets::manifest;

    fn sounding(kind: GameEventKind) -> GameEvent {
        match kind {
            GameEventKind::ChainBroken => GameEvent::new(kind).with_value(Scoring::CHAIN_STEP),
            GameEventKind::ChainMultiplierChanged => GameEvent::new(kind).with_value(2),
            _ => GameEvent::new(kind),
        }
    }

    #[test]
    fn every_event_kind_is_either_mapped_or_deliberately_silent() {
        for kind in GameEventKind::ALL {
            let sounds = cue_for(&sounding(kind)).is_some();
            let silent = SILENT_KINDS.contains(&kind);
            assert!(sounds || silent, "{kind:?} needs a sound or a place in SILENT_KINDS");
            assert!(!(sounds && silent), "{kind:?} is both silent and mapped");
        }
    }

    #[test]
    fn every_cue_key_is_a_manifest_sound() {
        for kind in GameEventKind::ALL {
            if let Some(cue) = cue_for(&sounding(kind)) {
                assert!(manifest::path_of(cue.key()).is_some(), "{:?}", cue.effect);
                assert!((0.0..=1.0).contains(&cue.volume));
            }
        }
        for cue in [MENU_MOVE, MENU_CONFIRM, MENU_BACK, HIGH_SCORE] {
            assert!(cue.key().starts_with("kenney:"));
            assert!(manifest::path_of(cue.key()).is_some());
        }
    }

    #[test]
    fn march_note_plays_the_four_note_march() {
        let cases = [(0, SoundEffect::March0), (1, SoundEffect::March1), (2, SoundEffect::March2), (3, SoundEffect::March3), (4, SoundEffect::March0), (-1, SoundEffect::March3)];
        for (note, expected) in cases {
            assert_eq!(march_note(note), expected);
        }
        assert_eq!(cue_for(&GameEvent::new(GameEventKind::FormationStepped).with_value(2)).map(|c| c.effect), Some(SoundEffect::March2));
    }

    #[test]
    fn a_boss_fan_has_its_own_laser_and_armour_is_told_from_damage() {
        assert_eq!(cue_for(&GameEvent::new(GameEventKind::EnemyFired).with_value(5)).map(|c| c.effect), Some(SoundEffect::BossLaser));
        assert_eq!(cue_for(&GameEvent::new(GameEventKind::EnemyFired)).map(|c| c.effect), Some(SoundEffect::EnemyLaser));
        assert_eq!(cue_for(&GameEvent::new(GameEventKind::BossHit).with_value(1)).map(|c| c.effect), Some(SoundEffect::ArmourHit));
        assert_eq!(cue_for(&GameEvent::new(GameEventKind::BossHit)).map(|c| c.effect), Some(SoundEffect::BossHit));
    }

    #[test]
    fn power_ups_have_their_own_pickups() {
        let cases = [(PowerUpKind::ShieldBubble, SoundEffect::ShieldUp), (PowerUpKind::ExtraLife, SoundEffect::ExtraLife), (PowerUpKind::RapidFire, SoundEffect::PowerUpPickup)];
        for (kind, expected) in cases {
            assert_eq!(cue_for(&GameEvent::new(GameEventKind::PowerUpCollected).with_power_up(kind)).map(|c| c.effect), Some(expected));
        }
    }

    #[test]
    fn a_chain_that_only_drops_back_to_x1_is_quiet() {
        assert!(cue_for(&GameEvent::new(GameEventKind::ChainMultiplierChanged).with_value(1)).is_none());
        assert!(cue_for(&GameEvent::new(GameEventKind::ChainBroken).with_value(3)).is_none());
    }

    #[test]
    fn the_boss_warning_and_game_over_are_left_to_the_music_directors_stingers() {
        assert!(cue_for(&GameEvent::new(GameEventKind::BossIncoming)).is_none());
        assert!(cue_for(&GameEvent::new(GameEventKind::GameOver)).is_none());
    }
}

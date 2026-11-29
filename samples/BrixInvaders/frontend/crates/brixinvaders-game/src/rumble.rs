//! Rumble on the events that deserve it: the player hit, the player's ship lost, a bomb and a
//! defeated boss. Best effort: the game asks the engine to rumble every connected pad
//! (`Engine::rumble`), the browser may not have it, and the settings can turn it off.

use brixinvaders_rules::{GameEvent, GameEventKind};

/// One rumble: the strong (low-frequency) and weak (high-frequency) motor levels, 0..1, and how
/// long.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RumbleCue {
    /// The strong motor.
    pub low: f32,
    /// The weak motor.
    pub high: f32,
    /// Seconds.
    pub seconds: f64,
}

/// The player is hit.
pub const PLAYER_HIT: RumbleCue = RumbleCue { low: 0.35, high: 0.6, seconds: 0.15 };

/// The player's ship is lost.
pub const PLAYER_DESTROYED: RumbleCue = RumbleCue { low: 0.9, high: 0.6, seconds: 0.5 };

/// A bomb goes off.
pub const BOMB: RumbleCue = RumbleCue { low: 0.7, high: 0.4, seconds: 0.35 };

/// A boss is defeated.
pub const BOSS_DEFEATED: RumbleCue = RumbleCue { low: 1.0, high: 0.8, seconds: 0.8 };

/// The rumble an event makes, if any.
pub fn rumble_for(event: &GameEvent) -> Option<RumbleCue> {
    match event.kind {
        GameEventKind::PlayerHit => Some(PLAYER_HIT),
        GameEventKind::PlayerDestroyed => Some(PLAYER_DESTROYED),
        GameEventKind::BombDetonated => Some(BOMB),
        GameEventKind::BossDefeated => Some(BOSS_DEFEATED),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_hits_losses_bombs_and_a_defeated_boss_rumble() {
        let rumbling: Vec<GameEventKind> = GameEventKind::ALL.iter().copied().filter(|k| rumble_for(&GameEvent::new(*k)).is_some()).collect();
        assert_eq!(
            rumbling,
            vec![GameEventKind::BombDetonated, GameEventKind::PlayerHit, GameEventKind::PlayerDestroyed, GameEventKind::BossDefeated]
        );
        for cue in [PLAYER_HIT, PLAYER_DESTROYED, BOMB, BOSS_DEFEATED] {
            assert!((0.0..=1.0).contains(&cue.low) && (0.0..=1.0).contains(&cue.high) && cue.seconds > 0.0 && cue.seconds <= 1.0);
        }
    }
}

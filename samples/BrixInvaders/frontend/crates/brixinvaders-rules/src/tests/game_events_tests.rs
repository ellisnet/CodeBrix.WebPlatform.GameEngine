//! Tests of [`crate::GameEvents`] and [`crate::GameEvent`]: the events list and its kinds.

use crate::{BossSectionKind, EnemyColour, EnemyRole, GameEvent, GameEventKind, GameEvents, PowerUpKind};

#[test]
fn contains_and_count_of_look_at_the_kind() {
    let mut events = GameEvents::new();
    events.add_kind(GameEventKind::PlayerFired);
    events.add(GameEvent::new(GameEventKind::EnemyDestroyed).at(1.0, 2.0).with_points(30));
    events.add(GameEvent::new(GameEventKind::EnemyDestroyed).at(3.0, 4.0).with_points(40));
    assert_eq!(events.len(), 3);
    assert!(events.contains(GameEventKind::PlayerFired));
    assert!(!events.contains(GameEventKind::GameOver));
    assert_eq!(events.count_of(GameEventKind::EnemyDestroyed), 2);
    assert_eq!(events[2].points, 40);
}

#[test]
fn clear_empties_the_list() {
    let mut events = GameEvents::new();
    events.add_kind(GameEventKind::PlayerFired);
    events.clear();
    assert!(events.is_empty());
}

#[test]
fn game_event_to_string_names_the_kind() {
    assert!(GameEvent::new(GameEventKind::WaveStarted).with_value(3).to_string().starts_with("WaveStarted("));
}

#[test]
fn an_event_keeps_defaults_for_the_fields_it_does_not_set() {
    let event = GameEvent::new(GameEventKind::PowerUpExpired).with_power_up(PowerUpKind::SpeedBoost);
    assert_eq!(event.power_up, PowerUpKind::SpeedBoost);
    assert_eq!(event.role, EnemyRole::Grunt);
    assert_eq!(event.colour, EnemyColour::Black);
    assert_eq!(event.section, BossSectionKind::Core);
    assert_eq!((event.x, event.y, event.points, event.value), (0.0, 0.0, 0, 0));
}

#[test]
fn to_string_shows_at_most_one_decimal() {
    let event = GameEvent::new(GameEventKind::BossHit).at(12.25, 7.0).with_points(5).with_value(1);
    assert_eq!(event.to_string(), "BossHit(x=12.3, y=7, points=5, value=1)");
}

#[test]
fn events_iterate_in_order() {
    let mut events = GameEvents::new();
    events.add(GameEvent::new(GameEventKind::WaveStarted).with_value(1));
    events.add(GameEvent::new(GameEventKind::WaveCleared).with_value(1));
    let kinds: Vec<GameEventKind> = (&events).into_iter().map(|e| e.kind).collect();
    assert_eq!(kinds, vec![GameEventKind::WaveStarted, GameEventKind::WaveCleared]);
    assert_eq!(events.items().len(), 2);
}

// `GameEventKind::ALL` lists every kind exactly once.
#[test]
fn all_lists_every_event_kind_once() {
    use crate::GameEventKind;
    let mut seen = std::collections::HashSet::new();
    for kind in GameEventKind::ALL {
        assert!(seen.insert(kind), "{kind:?} is listed twice");
        // An exhaustive match: adding a kind without listing it fails to compile here.
        match kind {
            GameEventKind::WaveStarted | GameEventKind::WaveCleared | GameEventKind::SectorCleared | GameEventKind::BonusAwarded
            | GameEventKind::PlayerFired | GameEventKind::EnemyFired | GameEventKind::MissileLaunched
            | GameEventKind::BombDetonated | GameEventKind::EnemyShieldBroken | GameEventKind::EnemyDestroyed
            | GameEventKind::DiverLaunched | GameEventKind::FormationStepped | GameEventKind::FormationDropped
            | GameEventKind::FormationLanded | GameEventKind::PlayerHit | GameEventKind::ShieldAbsorbed
            | GameEventKind::PlayerDestroyed | GameEventKind::PlayerRespawned | GameEventKind::GameOver
            | GameEventKind::PowerUpDropped | GameEventKind::PowerUpCollected | GameEventKind::PowerUpExpired
            | GameEventKind::PowerUpLost | GameEventKind::UfoAppeared | GameEventKind::UfoDestroyed | GameEventKind::UfoEscaped
            | GameEventKind::MissileDestroyed | GameEventKind::MissileExpired | GameEventKind::MeteorShowerStarted
            | GameEventKind::MeteorShowerEnded | GameEventKind::MeteorHit | GameEventKind::MeteorDestroyed
            | GameEventKind::ChainBroken | GameEventKind::ChainMultiplierChanged | GameEventKind::BossIncoming
            | GameEventKind::BossAppeared | GameEventKind::BossHit | GameEventKind::BossPhaseChanged
            | GameEventKind::BossSectionDestroyed | GameEventKind::BossDefeated => {}
        }
    }
    assert_eq!(seen.len(), 40);
}

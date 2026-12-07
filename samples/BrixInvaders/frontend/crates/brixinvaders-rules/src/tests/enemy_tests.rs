//! Tests of [`crate::Enemy`]: hits, shields, boxes, roles and colour tiers.

use crate::{Enemy, EnemyColour, EnemyRole, EnemyState};

#[test]
fn shielded_enemies_take_two_hits_and_show_the_shield_until_the_first() {
    let mut enemy = Enemy::new(1, EnemyRole::Shielded, EnemyColour::Blue, 0, 0);
    let shielded_at_start = enemy.has_shield();
    enemy.health -= 1;
    assert_eq!(enemy.max_health(), 2);
    assert!(shielded_at_start);
    assert!(!enemy.has_shield());
    assert!(enemy.is_alive());
}

#[test]
fn other_roles_take_one_hit() {
    for role in [EnemyRole::Grunt, EnemyRole::Shooter, EnemyRole::Diver, EnemyRole::MissileCarrier] {
        let enemy = Enemy::new(1, role, EnemyColour::Red, 0, 0);
        assert_eq!(enemy.max_health(), 1, "{role:?}");
        assert!(!enemy.has_shield(), "{role:?}");
        assert_eq!(enemy.state(), EnemyState::InFormation, "{role:?}");
    }
}

#[test]
fn box_is_centred_on_the_enemy() {
    let mut enemy = Enemy::new(1, EnemyRole::Grunt, EnemyColour::Red, 0, 0);
    enemy.x = 100.0;
    enemy.y = 200.0;
    let hit_box = enemy.hit_box();
    assert_eq!(hit_box.width(), Enemy::WIDTH);
    assert_eq!(hit_box.height(), Enemy::HEIGHT);
    assert_eq!(hit_box.center_x, 100.0);
    assert_eq!(hit_box.center_y, 200.0);
}

#[test]
fn role_letters_and_colour_tiers_match_the_design() {
    let letters: String = EnemyRole::ALL.iter().map(|role| role.letter()).collect();
    assert_eq!(letters, "GSHDM");
    let tiers: Vec<i32> = EnemyColour::ALL.iter().map(|colour| colour.tier()).collect();
    assert_eq!(tiers, vec![0, 1, 2, 3]);
    assert_eq!(EnemyColour::Red.name(), "Red");
    assert_eq!(EnemyRole::MissileCarrier.index(), 4);
}

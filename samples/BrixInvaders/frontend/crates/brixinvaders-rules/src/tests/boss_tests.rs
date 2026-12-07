//! Tests of the bosses: each design's sections and phases, health by difficulty and loop, and
//! the fight.

use std::collections::BTreeSet;

use super::support::{bring_boss_to_fight, collect, DT};
use crate::{
    difficulty_table, playfield, Boss, BossDamageResult, BossSectionKind, BossState, Difficulty, GameEventKind,
    GameEvents, HitBox, IdSource, PlayerShip, Projectiles,
};

struct Rig {
    ids: IdSource,
    boss: Boss,
    player: PlayerShip,
    projectiles: Projectiles,
    events: GameEvents,
}

impl Rig {
    fn new(sector: i32) -> Self {
        Self::with(sector, Difficulty::Pilot)
    }

    fn with(sector: i32, level: Difficulty) -> Self {
        let mut ids = IdSource::new();
        let boss = Boss::create(sector, difficulty_table::for_level(level), &mut ids);
        Self { ids, boss, player: PlayerShip::new(3, 0), projectiles: Projectiles::new(), events: GameEvents::new() }
    }

    fn step(&mut self) {
        self.events.clear();
        self.boss.update(DT, &self.player, &mut self.projectiles, &mut self.ids, &mut self.events);
    }

    fn fight(&mut self) {
        bring_boss_to_fight(&mut self.boss, &self.player, &mut self.projectiles, &mut self.events);
    }

    fn damage(&mut self, section: usize) -> BossDamageResult {
        self.boss.apply_damage(section, 1, &mut self.events)
    }

    fn destroy(&mut self, section: usize) {
        while !self.boss.sections()[section].is_destroyed() {
            self.damage(section);
        }
    }

    /// Destroys every section, the core last, recording (fraction, phase) and the phase-change
    /// values after every hit.
    fn destroy_all_core_last(&mut self) -> (Vec<(f64, i32)>, Vec<i32>) {
        let mut phases = Vec::new();
        let mut changes = Vec::new();
        let order: Vec<usize> = (1..self.boss.sections().len()).chain([0]).collect();
        for section in order {
            while !self.boss.sections()[section].is_destroyed() {
                self.events.clear();
                self.damage(section);
                phases.push((self.boss.health_fraction(), self.boss.phase()));
                changes.extend(collect(&self.events, GameEventKind::BossPhaseChanged).iter().map(|e| e.value));
            }
        }
        (phases, changes)
    }
}

#[test]
fn create_builds_each_designs_sections_and_phases() {
    for (sector, sections, phases) in [(1, 3, 2), (2, 4, 3), (3, 4, 3), (4, 5, 3), (5, 6, 3)] {
        let boss = Rig::new(sector).boss;
        assert_eq!(boss.sections().len(), sections, "sector {sector}");
        assert_eq!(boss.sections()[0].kind(), BossSectionKind::Core);
        assert_eq!(boss.phase_count(), phases);
        assert_eq!(boss.phase(), 1);
        assert_eq!(boss.state(), BossState::Entering);
        assert_eq!(boss.total_health(), boss.sections().iter().map(|s| s.max_health()).sum::<i32>());
        assert_eq!(boss.health_fraction(), 1.0);
    }
}

#[test]
fn create_design_five_has_every_section_kind() {
    let kinds: BTreeSet<i32> = Rig::new(5).boss.sections().iter().map(|s| s.kind() as i32).collect();
    let expected: BTreeSet<i32> =
        [BossSectionKind::Core, BossSectionKind::Turret, BossSectionKind::Cannon, BossSectionKind::MissileBay]
            .iter()
            .map(|kind| *kind as i32)
            .collect();
    assert_eq!(kinds, expected);
}

#[test]
fn create_scales_core_health_by_difficulty_and_loop() {
    for (level, sector, core_health) in [
        (Difficulty::Cadet, 1, 45),
        (Difficulty::Pilot, 1, 60),
        (Difficulty::Ace, 1, 78),
        (Difficulty::Legend, 1, 102),
        (Difficulty::Pilot, 6, 90),
    ] {
        assert_eq!(Rig::with(sector, level).boss.sections()[0].max_health(), core_health, "{level:?} sector {sector}");
    }
}

#[test]
fn phase_for_switches_at_the_thresholds() {
    for (fraction, phase) in [(1.0, 1), (0.67, 1), (0.66, 2), (0.34, 2), (0.33, 3), (0.0, 3)] {
        assert_eq!(Boss::phase_for(fraction, &[0.66, 0.33]), phase, "fraction {fraction}");
    }
}

#[test]
fn the_boss_enters_armoured_then_fights_at_its_fight_height() {
    let mut rig = Rig::new(1);
    let while_entering = rig.damage(1);
    rig.fight();
    let turret = &rig.boss.sections()[1];
    assert_eq!(while_entering, BossDamageResult::Armoured);
    assert_eq!(turret.health(), turret.max_health());
    assert_eq!(rig.boss.state(), BossState::Fighting);
    assert_eq!(rig.boss.y(), Boss::FIGHT_Y);
}

#[test]
fn the_core_is_armoured_until_every_other_section_is_destroyed() {
    let mut rig = Rig::new(2);
    rig.fight();
    let early = rig.damage(0);
    for section in 1..rig.boss.sections().len() {
        rig.destroy(section);
    }
    let late = rig.damage(0);
    let core = &rig.boss.sections()[0];
    assert_eq!(early, BossDamageResult::Armoured);
    assert!(!rig.boss.is_core_armoured());
    assert_eq!(late, BossDamageResult::Damaged);
    assert_eq!(core.health(), core.max_health() - 1);
}

#[test]
fn destroying_a_section_reports_it_and_further_hits_are_ignored() {
    let mut rig = Rig::new(1);
    rig.fight();
    let max = rig.boss.sections()[1].max_health() as usize;
    let results: Vec<BossDamageResult> = (0..=max).map(|_| rig.damage(1)).collect();
    assert!(results[..max - 1].iter().all(|r| *r == BossDamageResult::Damaged));
    assert_eq!(results[max - 1], BossDamageResult::SectionDestroyed);
    assert_eq!(results[max], BossDamageResult::Ignored);
}

#[test]
fn phases_advance_at_the_thresholds_and_never_go_back() {
    let mut rig = Rig::new(3);
    rig.fight();
    let (phases, _) = rig.destroy_all_core_last();
    let thresholds = rig.boss.phase_thresholds().to_vec();
    assert!(phases.iter().filter(|p| p.0 > 0.0).all(|p| p.1 == Boss::phase_for(p.0, &thresholds)));
    assert!(phases.windows(2).all(|pair| pair[1].1 >= pair[0].1));
    assert_eq!(phases.last().expect("phases").1, 3);
}

#[test]
fn boss_phase_changed_is_raised_once_per_phase() {
    let mut rig = Rig::new(4);
    rig.fight();
    let (_, changes) = rig.destroy_all_core_last();
    assert_eq!(changes, vec![2, 3]);
}

#[test]
fn destroying_the_core_defeats_the_boss_which_is_gone_after_the_dying_time() {
    let mut rig = Rig::new(1);
    rig.fight();
    for section in 1..rig.boss.sections().len() {
        rig.destroy(section);
    }
    for _ in 1..rig.boss.sections()[0].max_health() {
        rig.damage(0);
    }
    let result = rig.damage(0);
    let mut steps = 0;
    while rig.boss.state() == BossState::Dying {
        rig.step();
        steps += 1;
    }
    assert_eq!(result, BossDamageResult::Defeated);
    assert_eq!(rig.boss.state(), BossState::Gone);
    assert!((f64::from(steps) * DT - Boss::DYING_DURATION).abs() <= DT * 1.5);
    assert_eq!(rig.damage(0), BossDamageResult::Ignored);
}

#[test]
fn the_weaving_boss_stays_inside_the_playfield() {
    for sector in [1, 4, 5] {
        let mut rig = Rig::new(sector);
        rig.fight();
        let mut boxes: Vec<HitBox> = Vec::new();
        for _ in 0..60 * 60 {
            rig.step();
            rig.projectiles.clear();
            boxes.extend(rig.boss.sections().iter().map(|section| rig.boss.box_of(section)));
        }
        assert!(
            boxes.iter().all(|b| b.left() >= playfield::SIDE_MARGIN
                && b.right() <= playfield::WIDTH - playfield::SIDE_MARGIN
                && b.top() >= playfield::HUD_HEIGHT),
            "sector {sector}"
        );
    }
}

#[test]
fn pods_aim_at_the_player() {
    let mut rig = Rig::new(1);
    rig.fight();
    rig.player.x = PlayerShip::MIN_X;
    for _ in 0..60 * 5 {
        if !rig.projectiles.enemy_bolts().is_empty() {
            break;
        }
        rig.step();
    }
    let bolt = &rig.projectiles.enemy_bolts()[0];
    let to_player_x = rig.player.x() - bolt.x();
    let to_player_y = rig.player.y() - bolt.y();
    let cross = (bolt.vx() * to_player_y) - (bolt.vy() * to_player_x);
    assert!(cross.abs() <= (1e-6 * (bolt.vy() * to_player_x).abs()) + 1e-6, "cross {cross}");
    assert!(bolt.vy() > 0.0);
}

#[test]
fn the_exposed_core_fires_a_three_bolt_fan() {
    let mut rig = Rig::new(1);
    rig.fight();
    for section in 1..rig.boss.sections().len() {
        rig.destroy(section);
    }
    for _ in 0..60 * 5 {
        if !rig.projectiles.enemy_bolts().is_empty() {
            break;
        }
        rig.step();
    }
    assert_eq!(rig.projectiles.enemy_bolts().len(), 3);
}

#[test]
fn missile_bays_respect_the_missile_cap() {
    let mut rig = Rig::with(4, Difficulty::Cadet);
    rig.fight();
    let mut most = 0;
    for _ in 0..60 * 40 {
        rig.step();
        let (x, y) = (rig.player.x(), rig.player.y());
        rig.projectiles.update(DT, x, y, &mut rig.events);
        most = most.max(rig.projectiles.missiles().len() as i32);
    }
    assert_eq!(most, difficulty_table::for_level(Difficulty::Cadet).missile_cap);
}

#[test]
fn base_healths_pin_every_design() {
    let healths: Vec<[i32; 4]> = (1..=5).map(Boss::base_healths).collect();
    assert_eq!(healths[0], [60, 20, 0, 0]);
    assert_eq!(healths[1], [80, 25, 35, 0]);
    assert_eq!(healths[2], [100, 30, 40, 0]);
    assert_eq!(healths[3], [120, 30, 0, 35]);
    assert_eq!(healths[4], [150, 35, 45, 40]);
}

#[test]
fn section_geometry_matches_the_design() {
    let boss = Rig::new(5).boss;
    let geometry: Vec<(BossSectionKind, f64, f64, f64, f64)> = boss
        .sections()
        .iter()
        .map(|s| (s.kind(), s.offset_x(), s.offset_y(), s.width(), s.height()))
        .collect();
    assert_eq!(
        geometry,
        vec![
            (BossSectionKind::Core, 0.0, 0.0, 160.0, 96.0),
            (BossSectionKind::Turret, -150.0, 20.0, 56.0, 56.0),
            (BossSectionKind::Turret, 150.0, 20.0, 56.0, 56.0),
            (BossSectionKind::Cannon, 0.0, 70.0, 64.0, 40.0),
            (BossSectionKind::MissileBay, -230.0, -10.0, 56.0, 48.0),
            (BossSectionKind::MissileBay, 230.0, -10.0, 56.0, 48.0),
        ]
    );
    assert_eq!(boss.total_health(), 150 + 35 + 35 + 45 + 40 + 40);
}

#[test]
fn health_rounds_half_to_even() {
    // Ace, design 2: each turret is 25 x 1.3 = 32.5, which rounds half to even (32) - not up to
    // 33. The core is 80 x 1.3 = 104.
    let boss = Rig::with(2, Difficulty::Ace).boss;
    assert_eq!(boss.sections()[1].max_health(), 32);
    assert_eq!(boss.sections()[0].max_health(), 104);
}

#[test]
fn the_cannon_fires_a_five_bolt_fan() {
    let mut rig = Rig::new(2);
    rig.fight();
    let mut fan = None;
    for _ in 0..60 * 10 {
        rig.step();
        if let Some(event) = rig.events.iter().find(|e| e.kind == GameEventKind::EnemyFired && e.value == 5) {
            fan = Some(*event);
            break;
        }
    }
    assert!(fan.is_some(), "no five-bolt fan");
}

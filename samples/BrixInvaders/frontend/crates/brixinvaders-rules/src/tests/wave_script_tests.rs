//! Tests of [`crate::wave_script`]: each wave's layout and the roles it uses.

use super::support::panics;
use crate::{wave_script, EnemyColour, EnemyRole};

#[test]
fn for_sector_one_wave_one_is_eight_by_four_with_shooters_on_top() {
    let layout = wave_script::layout_for(1, 1);
    assert_eq!(layout.columns(), 8);
    assert_eq!(layout.rows(), 4);
    assert_eq!(layout.enemy_count(), 32);
    assert_eq!(layout.row_roles(), &[EnemyRole::Shooter, EnemyRole::Grunt, EnemyRole::Grunt, EnemyRole::Grunt]);
    assert_eq!(layout.start_y(), 120);
    assert!(!layout.is_split());
}

#[test]
fn for_column_count_and_start_height_per_wave() {
    for (wave, columns) in [(1, 8), (2, 9), (3, 10), (4, 11), (5, 11), (6, 11)] {
        let layout = wave_script::layout_for(2, wave);
        assert_eq!(layout.columns(), columns);
        assert_eq!(layout.start_y(), 120 + (12 * (wave - 1)));
        assert_eq!(layout.wave(), wave);
        assert_eq!(layout.sector(), 2);
    }
}

#[test]
fn every_wave_only_uses_roles_its_design_has_introduced() {
    let allowed = ["GS", "GSD", "GSDH", "GSDHM", "GSDHM"];
    let mut violations = Vec::new();
    for design in 1..=5 {
        for wave in 1..=6 {
            let code = wave_script::code_of(design, wave);
            if code.chars().any(|c| !allowed[(design - 1) as usize].contains(c)) {
                violations.push(code);
            }
        }
    }
    assert!(violations.is_empty(), "{violations:?}");
}

#[test]
fn every_wave_of_a_design_shows_its_new_role() {
    for (design, letter) in [(2, 'D'), (3, 'H'), (4, 'M')] {
        for wave in 1..=6 {
            assert!(wave_script::code_of(design, wave).contains(letter), "design {design} wave {wave}");
        }
    }
}

#[test]
fn only_design_five_splits_from_wave_two() {
    let mut splits = Vec::new();
    for sector in 1..=10 {
        for wave in 1..=6 {
            if wave_script::layout_for(sector, wave).is_split() {
                splits.push((sector, wave));
            }
        }
    }
    assert_eq!(splits, vec![(5, 2), (5, 3), (5, 4), (5, 5), (5, 6), (10, 2), (10, 3), (10, 4), (10, 5), (10, 6)]);
}

#[test]
fn colour_of_row_top_rows_are_worth_more() {
    for (row, colour) in
        [(0, EnemyColour::Red), (1, EnemyColour::Green), (2, EnemyColour::Blue), (3, EnemyColour::Black), (4, EnemyColour::Black)]
    {
        assert_eq!(wave_script::colour_of_row(row), colour);
    }
}

#[test]
fn role_of_rejects_an_unknown_letter() {
    assert_eq!(wave_script::role_of('X'), None);
}

#[test]
fn for_rejects_wave_seven() {
    assert!(panics(|| {
        wave_script::layout_for(1, 7);
    }));
}

#[test]
fn loops_repeat_the_designs() {
    assert_eq!(wave_script::layout_for(7, 3).row_roles(), wave_script::layout_for(2, 3).row_roles());
}

#[test]
fn the_wave_table_pins_every_code() {
    let codes: Vec<Vec<&str>> = (1..=5).map(|d| (1..=6).map(|w| wave_script::code_of(d, w)).collect()).collect();
    assert_eq!(
        codes,
        vec![
            vec!["SGGG", "SSGG", "SGGGG", "SSGGG", "SGSGG", "SSSGG"],
            vec!["SDGG", "SDDGG", "DSGGG", "SDSGG", "DSDGG", "SDDSG"],
            vec!["HSGG", "SHHGG", "HSDGG", "SHDHG", "HHSDG", "SHHDG"],
            vec!["MSGG", "SMHGG", "MSDGG", "MHSDG", "SMDHG", "MMSHG"],
            vec!["MSHD", "MSHDG", "SMDHG", "MHSDD", "MSHHD", "MMSHD"],
        ]
    );
    for role in EnemyRole::ALL {
        assert_eq!(wave_script::role_of(role.letter()), Some(role));
    }
}

#[test]
fn code_of_rejects_design_six() {
    assert!(panics(|| {
        wave_script::code_of(6, 1);
    }));
}

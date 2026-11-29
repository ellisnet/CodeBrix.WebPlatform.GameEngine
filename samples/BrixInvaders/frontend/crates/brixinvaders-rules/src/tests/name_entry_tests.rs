//! The desktop `NameEntryTests`.

use crate::{MenuInput, NameEntry};

#[test]
fn a_new_entry_is_aaa_with_the_cursor_on_the_first_letter() {
    let entry = NameEntry::default();
    assert_eq!(entry.name(), "AAA");
    assert_eq!(entry.cursor(), 0);
    assert!(!entry.is_complete());
}

#[test]
fn up_cycles_forward_and_wraps_from_nine_to_a() {
    let mut entry = NameEntry::new("9AA");
    entry.up();
    assert_eq!(entry.name(), "AAA");
}

#[test]
fn up_from_z_goes_to_zero() {
    let mut entry = NameEntry::new("ZAA");
    entry.up();
    assert_eq!(entry.letter_at(0), '0');
}

#[test]
fn down_cycles_backward_and_wraps_from_a_to_nine() {
    let mut entry = NameEntry::default();
    entry.down();
    assert_eq!(entry.name(), "9AA");
}

#[test]
fn a_full_cycle_in_either_direction_returns_to_the_start() {
    let mut up = NameEntry::new("KAA");
    let mut down = NameEntry::new("KAA");
    for _ in 0..NameEntry::ALPHABET.len() {
        up.up();
        down.down();
    }
    assert_eq!(up.name(), "KAA");
    assert_eq!(down.name(), "KAA");
}

#[test]
fn left_and_right_stop_at_the_ends() {
    let mut entry = NameEntry::default();
    entry.left();
    let after_left = entry.cursor();
    entry.right();
    entry.right();
    entry.right();
    assert_eq!(after_left, 0);
    assert_eq!(entry.cursor(), 2);
}

#[test]
fn letters_are_edited_under_the_cursor() {
    let mut entry = NameEntry::default();
    entry.right();
    entry.up();
    entry.right();
    entry.down();
    assert_eq!(entry.name(), "AB9");
}

#[test]
fn confirm_moves_right_then_completes_and_freezes_the_entry() {
    let mut entry = NameEntry::new("JER");
    entry.confirm();
    entry.confirm();
    let before_last = entry.is_complete();
    entry.confirm();
    entry.up();
    entry.left();
    assert!(!before_last);
    assert!(entry.is_complete());
    assert_eq!(entry.name(), "JER");
    assert_eq!(entry.cursor(), 2);
}

#[test]
fn handle_maps_menu_input_and_reports_completion() {
    let mut entry = NameEntry::default();
    entry.handle(MenuInput { up: true, ..MenuInput::NONE });
    entry.handle(MenuInput { confirm: true, ..MenuInput::NONE });
    entry.handle(MenuInput { back: true, ..MenuInput::NONE });
    entry.handle(MenuInput { up: true, ..MenuInput::NONE });
    entry.handle(MenuInput { right: true, ..MenuInput::NONE });
    entry.handle(MenuInput { start: true, ..MenuInput::NONE });
    let completed = entry.handle(MenuInput { confirm: true, ..MenuInput::NONE });
    assert!(completed);
    assert_eq!(entry.name(), "CAA");
    assert!(!entry.handle(MenuInput { confirm: true, ..MenuInput::NONE }));
}

/// The desktop cases, with its null case read as empty text (a Rust string cannot be null).
#[test]
fn normalize_makes_any_text_a_valid_name() {
    for (raw, expected) in
        [("abc", "ABC"), ("a", "AAA"), ("TOOLONG", "TOO"), ("a-b", "AAB"), ("", "AAA"), ("r2d", "R2D")]
    {
        assert_eq!(NameEntry::normalize(raw), expected, "raw {raw:?}");
    }
}

// Added.

#[test]
fn normalize_replaces_letters_outside_the_alphabet() {
    assert_eq!(NameEntry::normalize("é9z"), "A9Z");
    assert_eq!(NameEntry::normalize("   "), "AAA");
}

#[test]
fn down_on_the_entry_wraps_through_the_digits() {
    let mut entry = NameEntry::new("0AA");
    entry.handle(MenuInput { down: true, ..MenuInput::NONE });
    assert_eq!(entry.letter_at(0), 'Z');
    assert_eq!(entry.letter_at(7), 'A', "positions past the end read the last letter");
}

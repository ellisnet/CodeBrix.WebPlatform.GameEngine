//! Tests of [`crate::HighScoreTable`]: ranks, order, the table's size and the stored lines.

use crate::{Difficulty, HighScoreEntry, HighScoreTable};

fn full_table(level: Difficulty) -> HighScoreTable {
    let mut table = HighScoreTable::new();
    for i in (1..=10).rev() {
        let name = format!("A{}", char::from(b'A' + i as u8));
        table.insert(level, &name, i64::from(i) * 100, 1);
    }
    table
}

fn scores(table: &HighScoreTable, level: Difficulty) -> Vec<i64> {
    table.entries_for(level).iter().map(HighScoreEntry::score).collect()
}

#[test]
fn an_empty_table_takes_any_positive_score_at_rank_zero() {
    let table = HighScoreTable::new();
    assert_eq!(table.rank_for(Difficulty::Ace, 1), Some(0));
    assert!(!table.qualifies(Difficulty::Ace, 0));
    assert_eq!(table.best_score(Difficulty::Ace), 0);
}

#[test]
fn entries_are_kept_highest_first() {
    let mut table = HighScoreTable::new();
    table.insert(Difficulty::Cadet, "BBB", 200, 1);
    table.insert(Difficulty::Cadet, "CCC", 300, 2);
    table.insert(Difficulty::Cadet, "AAA", 100, 1);
    assert_eq!(scores(&table, Difficulty::Cadet), vec![300, 200, 100]);
    assert_eq!(table.best_score(Difficulty::Cadet), 300);
}

#[test]
fn insert_at_every_rank_drops_the_old_tenth() {
    for (score, expected_rank) in
        [(1050, 0), (950, 1), (850, 2), (750, 3), (650, 4), (550, 5), (450, 6), (350, 7), (250, 8), (150, 9)]
    {
        let mut table = full_table(Difficulty::Pilot);
        let rank = table.insert(Difficulty::Pilot, "NEW", score, 3);
        let entries = table.entries_for(Difficulty::Pilot);
        assert_eq!(rank, Some(expected_rank), "score {score}");
        assert_eq!(entries.len(), 10);
        assert_eq!(entries[expected_rank].name(), "NEW");
        let list = scores(&table, Difficulty::Pilot);
        assert!(list.windows(2).all(|pair| pair[0] >= pair[1]));
        assert!(!list.contains(&100));
    }
}

#[test]
fn insert_rejects_a_score_below_the_tenth() {
    let mut table = full_table(Difficulty::Pilot);
    assert_eq!(table.insert(Difficulty::Pilot, "LOW", 50, 1), None);
    assert_eq!(table.entries_for(Difficulty::Pilot).len(), 10);
}

#[test]
fn a_tie_goes_below_the_existing_score() {
    let mut table = full_table(Difficulty::Pilot);
    let rank = table.insert(Difficulty::Pilot, "TIE", 500, 1);
    assert_eq!(rank, Some(6));
    assert_ne!(table.entries_for(Difficulty::Pilot)[5].name(), "TIE");
    assert_eq!(table.rank_for(Difficulty::Pilot, 100), None);
}

#[test]
fn difficulties_have_separate_tables() {
    let table = full_table(Difficulty::Legend);
    assert!(table.entries_for(Difficulty::Pilot).is_empty());
    assert_eq!(table.entries_for(Difficulty::Legend).len(), 10);
}

#[test]
fn to_lines_and_from_lines_round_trip() {
    let mut table = full_table(Difficulty::Ace);
    table.insert(Difficulty::Cadet, "ZED", 123_456_789_012, 17);
    let copy = HighScoreTable::from_lines(table.to_lines());
    assert_eq!(copy.to_lines(), table.to_lines());
    assert_eq!(copy.entries_for(Difficulty::Cadet)[0].score(), 123_456_789_012);
    assert_eq!(copy.entries_for(Difficulty::Cadet)[0].sector(), 17);
    assert_eq!(table.to_lines()[0], "Cadet|ZED|123456789012|17");
}

#[test]
fn from_lines_skips_malformed_lines_and_normalises_names() {
    let lines = ["garbage", "Pilot|ab|500|2", "Nope|AAA|1|1", "Ace|XYZ|notanumber|1", "", "Legend|x!yq|10|0", "Pilot|CCC|700|x"];
    let table = HighScoreTable::from_lines(lines);
    let pilot = table.entries_for(Difficulty::Pilot);
    assert_eq!(pilot.len(), 1);
    assert_eq!((pilot[0].name(), pilot[0].score()), ("ABA", 500));
    let legend = table.entries_for(Difficulty::Legend);
    assert_eq!(legend.len(), 1);
    assert_eq!((legend[0].name(), legend[0].sector()), ("XAY", 1));
    assert!(table.entries_for(Difficulty::Ace).is_empty());
}

/// No lines at all read as an empty table.
#[test]
fn from_lines_null_is_an_empty_table() {
    assert!(HighScoreTable::from_lines(Vec::<String>::new()).to_lines().is_empty());
}

#[test]
fn clear_and_clear_all_remove_entries() {
    let mut table = full_table(Difficulty::Cadet);
    table.insert(Difficulty::Ace, "ACE", 10, 1);
    table.clear(Difficulty::Cadet);
    let ace_after_clear = table.entries_for(Difficulty::Ace).len();
    table.clear_all();
    assert_eq!(ace_after_clear, 1);
    assert!(table.to_lines().is_empty());
}

#[test]
fn from_lines_takes_a_level_by_index_or_name_and_skips_or_clamps_bad_values() {
    let lines = ["1|BOB|900|2", " Ace |EVE| 77 | 3 ", "9|BAD|5|1", "Pilot|NEG|-5|1", "Pilot|ONE|1|-4"];
    let table = HighScoreTable::from_lines(lines);
    assert_eq!(table.entries_for(Difficulty::Pilot).iter().map(|e| e.name()).collect::<Vec<_>>(), vec!["BOB", "ONE"]);
    assert_eq!(table.entries_for(Difficulty::Pilot)[1].sector(), 1);
    let ace = table.entries_for(Difficulty::Ace);
    assert_eq!((ace[0].name(), ace[0].score(), ace[0].sector()), ("EVE", 77, 3), "white space around fields is allowed");
}

#[test]
fn an_entry_normalises_its_name_and_prints_itself() {
    let entry = HighScoreEntry::new("jer", 48_210, 4);
    assert_eq!(entry.name(), "JER");
    assert_eq!(entry.to_string(), "JER 48210 (sector 4)");
}

//! The desktop `SettingsServiceTests` JSON cases, and (added) the edges of the stored JSON form.

use crate::settings::{high_scores_from_json, high_scores_to_json};
use crate::{HighScoreEntry, HighScoreRecord};

#[test]
fn from_json_reads_malformed_data_as_no_records() {
    for json in ["", "not json", "{\"Name\":\"X\"}", "[null]"] {
        assert!(high_scores_from_json(json).is_empty(), "{json:?}");
    }
}

#[test]
fn to_json_and_from_json_round_trip() {
    let entries = [HighScoreEntry::new("ABC", 100, 2)];
    let records = high_scores_from_json(&high_scores_to_json(&entries));
    assert_eq!(records, vec![HighScoreRecord { name: "ABC".to_string(), score: 100, sector: 2 }]);
}

// Added.

#[test]
fn an_empty_table_is_an_empty_array() {
    assert_eq!(high_scores_to_json(&[]), "[]");
    assert!(high_scores_from_json("[]").is_empty());
    assert!(high_scores_from_json("null").is_empty());
}

#[test]
fn white_space_unknown_properties_and_escapes_are_read() {
    let json = " [ { \"Sector\" : 3 , \"Extra\" : [1, {\"a\": true}], \"Name\" : \"J\\u0045R\", \"Score\" : 1200 } ] \n";
    assert_eq!(high_scores_from_json(json), vec![HighScoreRecord { name: "JER".to_string(), score: 1200, sector: 3 }]);
}

#[test]
fn a_null_name_reads_as_empty_and_missing_values_as_zero() {
    let records = high_scores_from_json("[{\"Name\":null,\"Score\":7}]");
    assert_eq!(records, vec![HighScoreRecord { name: String::new(), score: 7, sector: 0 }]);
}

#[test]
fn records_without_a_positive_score_are_left_out() {
    let records = high_scores_from_json("[{\"Name\":\"A\",\"Score\":0,\"Sector\":1},{\"Name\":\"B\",\"Score\":-4,\"Sector\":1},{\"Name\":\"C\",\"Score\":9,\"Sector\":1}]");
    assert_eq!(records.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(), vec!["C"]);
}

#[test]
fn a_wrongly_typed_property_spoils_the_whole_array() {
    for json in [
        "[{\"Name\":\"A\",\"Score\":\"5\",\"Sector\":1}]",
        "[{\"Name\":\"A\",\"Score\":5.5,\"Sector\":1}]",
        "[{\"Name\":\"A\",\"Score\":5e2,\"Sector\":1}]",
        "[{\"Name\":7,\"Score\":5,\"Sector\":1}]",
        "[{\"Name\":\"A\",\"Score\":5,\"Sector\":99999999999}]",
        "[{\"Name\":\"A\",\"Score\":null,\"Sector\":1}]",
        "[{\"Name\":\"OK\",\"Score\":5,\"Sector\":1}, 3]",
    ] {
        assert!(high_scores_from_json(json).is_empty(), "{json}");
    }
}

#[test]
fn broken_documents_read_as_no_records() {
    for json in ["[", "[{]", "[{\"Name\":\"A\",}]", "[1,]", "[] x", "[\"unterminated]", "[01]", "[{\"Name\":\"\\q\"}]"] {
        assert!(high_scores_from_json(json).is_empty(), "{json}");
    }
}

#[test]
fn deeply_nested_documents_are_refused_without_harm() {
    let deep = format!("{}{}", "[".repeat(200), "]".repeat(200));
    assert!(high_scores_from_json(&deep).is_empty());
}

#[test]
fn surrogate_pairs_and_raw_utf8_survive() {
    let records = high_scores_from_json("[{\"Name\":\"\\ud83d\\ude00é\",\"Score\":1}]");
    assert_eq!(records[0].name, "\u{1F600}é");
}

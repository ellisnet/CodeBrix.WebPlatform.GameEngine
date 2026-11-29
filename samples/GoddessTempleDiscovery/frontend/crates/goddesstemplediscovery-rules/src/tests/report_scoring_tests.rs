use super::support::fixtures::discovery_in;
use crate::cards::{DiscoveryCard, Period};
use crate::engine::ReportKind;
use crate::scoring::ReportScoring;

fn card(id: &str, period: Period) -> DiscoveryCard {
    discovery_in(id, 1, period)
}

#[test]
fn three_cards_of_one_period_are_a_stratigraphy_report() {
    let cards = [
        card("a", Period::Kassite),
        card("b", Period::Kassite),
        card("c", Period::Kassite),
    ];
    assert_eq!(ReportScoring::classify(&cards), ReportKind::Stratigraphy);
}

#[test]
fn three_consecutive_periods_in_any_order_are_a_sequence_report() {
    let cards = [
        card("a", Period::Kassite),
        card("b", Period::UrIII),
        card("c", Period::OldBabylonian),
    ];
    assert_eq!(ReportScoring::classify(&cards), ReportKind::Sequence);
}

#[test]
fn a_gap_in_the_periods_makes_a_plain_report() {
    let cards = [
        card("a", Period::Kassite),
        card("b", Period::UrIII),
        card("c", Period::NeoBabylonian),
    ];
    assert_eq!(ReportScoring::classify(&cards), ReportKind::Plain);
}

#[test]
fn a_repeated_period_in_a_run_makes_a_plain_report() {
    let cards = [
        card("a", Period::Kassite),
        card("b", Period::UrIII),
        card("c", Period::OldBabylonian),
        card("d", Period::Kassite),
    ];
    assert_eq!(ReportScoring::classify(&cards), ReportKind::Plain);
}

#[test]
fn fewer_than_three_cards_are_always_plain() {
    let cards = [card("a", Period::Kassite), card("b", Period::Kassite)];
    assert_eq!(ReportScoring::classify(&cards), ReportKind::Plain);
}

#[test]
fn score_adds_the_kind_bonus_the_photographer_and_the_season() {
    let cards = [
        discovery_in("a", 7, Period::LateUruk),
        discovery_in("b", 6, Period::JemdetNasr),
        discovery_in("c", 5, Period::EarlyDynastic),
        discovery_in("d", 5, Period::Akkadian),
    ];

    let (kind, points) = ReportScoring::score(&cards, true, true);

    assert_eq!(kind, ReportKind::Sequence);
    assert_eq!(points, 4 + 3 + 3 + 3 + 8 + 1 + 1);
}

#[test]
fn references_to_cards_score_as_the_cards_do() {
    let cards = [
        card("a", Period::Kassite),
        card("b", Period::Kassite),
        card("c", Period::Kassite),
    ];
    let refs: Vec<&DiscoveryCard> = cards.iter().collect();
    assert_eq!(
        ReportScoring::score(&refs, false, false),
        ReportScoring::score(&cards, false, false)
    );
    assert_eq!(
        ReportScoring::score(&cards, false, false),
        (ReportKind::Stratigraphy, 3 + 3)
    );
}

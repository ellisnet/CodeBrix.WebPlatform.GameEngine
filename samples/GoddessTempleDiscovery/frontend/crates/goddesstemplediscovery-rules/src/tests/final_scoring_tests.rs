use super::support::fixtures::{discovery, starred, tablet};
use crate::cards::{TabletCard, TabletKind, TeamProfile};
use crate::engine::{Report, ReportKind, SeatKind, TeamState, Temperament};
use crate::scoring::FinalScoring;

fn team(name: &str, index: usize) -> TeamState {
    TeamState::new(
        TeamProfile {
            id: format!("p{index}"),
            name: name.to_owned(),
            art_key: String::new(),
            colour: "#000000".to_owned(),
            motto: String::new(),
        },
        name.to_owned(),
        SeatKind::Computer,
        Temperament::Scholar,
        index,
        index,
    )
}

fn report(cards: Vec<crate::cards::DiscoveryCard>, points: i32, year: &str) -> Report {
    Report {
        number: 1,
        cards,
        kind: ReportKind::Plain,
        points,
        season_year: year.to_owned(),
    }
}

#[test]
fn every_part_of_section_seven_is_counted() {
    let mut a = team("A", 0);
    a.published_points = 10;
    a.hand.push(discovery("a", 1));
    a.hand.push(discovery("b", 2));
    a.hand.push(starred("c", 3));
    a.tablets.extend([
        tablet("t1", TabletKind::Goddess),
        tablet("t2", TabletKind::Pantheon),
        tablet("t3", TabletKind::Culture),
        tablet("t4", TabletKind::Timeline),
        tablet("t5", TabletKind::Goddess),
    ]);
    let other = team("B", 1);

    let scores = FinalScoring::compute(&[a, other]);

    let a = &scores[0];
    assert_eq!(a.published, 10);
    assert_eq!(a.unpublished_half, (1 + 1 + 2) / 2);
    assert_eq!(a.tablets, 5 * TabletCard::POINT_VALUE);
    assert_eq!(a.set_bonus, 3);
    assert_eq!(a.star_bonus, 5);
    assert_eq!(a.total, 10 + 2 + 5 * TabletCard::POINT_VALUE + 3 + 5);
    assert_eq!(a.rank, 1);
    assert_eq!(scores[1].total, 0);
    assert_eq!(scores[1].rank, 2);
}

#[test]
fn unpublished_halves_round_down_over_the_whole_hand() {
    let mut a = team("A", 0);
    a.hand.push(discovery("a", 1));
    a.hand.push(discovery("b", 1));
    a.hand.push(discovery("c", 1));

    let score = &FinalScoring::compute(&[a, team("B", 1)])[0];

    assert_eq!(score.unpublished_half, 1);
}

#[test]
fn tied_stars_share_the_bonus_and_no_stars_win_nothing() {
    let mut a = team("A", 0);
    let mut b = team("B", 1);
    let c = team("C", 2);
    a.hand.push(starred("s1", 7));
    b.reports.push(report(vec![starred("s2", 7)], 4, "1930/31"));

    let scores = FinalScoring::compute(&[a, b, c]);
    let none = FinalScoring::compute(&[team("X", 0), team("Y", 1)]);

    assert_eq!(
        scores.iter().map(|s| s.star_bonus).collect::<Vec<_>>(),
        [5, 5, 0]
    );
    assert!(none.iter().all(|s| s.star_bonus == 0));
}

#[test]
fn ties_break_on_most_discoveries_then_the_deepest() {
    let mut a = team("A", 0);
    let mut b = team("B", 1);
    let mut c = team("C", 2);
    let mut d = team("D", 3);
    for t in [&mut a, &mut b, &mut c, &mut d] {
        t.published_points = 10;
    }

    a.reports
        .push(report(vec![discovery("a1", 1), discovery("a2", 1)], 0, "y"));
    b.reports.push(report(vec![discovery("b1", 9)], 0, "y"));
    c.reports.push(report(vec![discovery("c1", 3)], 0, "y"));
    d.reports.push(report(vec![discovery("d1", 3)], 0, "y"));

    let scores = FinalScoring::compute(&[a, b, c, d]);

    assert_eq!(
        scores.iter().map(|s| s.rank).collect::<Vec<_>>(),
        [1, 2, 3, 3]
    );
}

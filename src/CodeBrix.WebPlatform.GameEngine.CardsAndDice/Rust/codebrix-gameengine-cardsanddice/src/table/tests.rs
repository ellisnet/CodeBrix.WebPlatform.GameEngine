//! Host tests of the table: the .NET add-on's table and dealing tests carried over, and more.

use super::*;
use crate::cards::{BuiltInDecks, CardDefinition, DeckOptions, PlayingCardsOptions};
use crate::dice::DieFace;

fn playing(table: &mut CardsAndDiceTable) -> DeckId {
    BuiltInDecks::playing_cards(
        &mut table.cards,
        PlayingCardsOptions {
            seed: Some(1),
            ..Default::default()
        },
    )
    .unwrap()
}

fn draw_pile(table: &CardsAndDiceTable, deck: DeckId) -> PileId {
    table.cards.deck(deck).unwrap().draw_pile()
}

/// The .NET dealing tests' table: the deck as a stack at (0,0,200,300) and two manual areas.
fn setup() -> (CardsAndDiceTable, DeckId, AreaId, AreaId) {
    let mut table = CardsAndDiceTable::new(Some(3));
    let deck = playing(&mut table);
    let draw = draw_pile(&table, deck);
    table
        .add_area(
            draw,
            RectangleF::from_ltrb(0.0, 0.0, 200.0, 300.0),
            CardLayout::Stack,
        )
        .unwrap();
    let a_pile = table.cards.create_pile("A").unwrap();
    let b_pile = table.cards.create_pile("B").unwrap();
    let a = table
        .add_area(
            a_pile,
            RectangleF::from_ltrb(250.0, 0.0, 450.0, 300.0),
            CardLayout::Manual,
        )
        .unwrap();
    let b = table
        .add_area(
            b_pile,
            RectangleF::from_ltrb(500.0, 0.0, 700.0, 300.0),
            CardLayout::Manual,
        )
        .unwrap();
    (table, deck, a, b)
}

fn pile_of(table: &CardsAndDiceTable, area: AreaId) -> Vec<CardId> {
    let pile = table.area(area).unwrap().pile();
    table.cards.pile(pile).unwrap().cards().to_vec()
}

fn count_events(events: &[TableEvent], f: impl Fn(&TableEvent) -> bool) -> usize {
    events.iter().filter(|e| f(e)).count()
}

fn top_artwork(frame: &TableFrame) -> &TableDrawItem {
    frame.top_artwork().expect("an artwork item")
}

fn pose(x: f32, y: f32) -> DealToOptions {
    DealToOptions {
        pose: Some(CardPose::at(x, y)),
        ..DealToOptions::default()
    }
}

#[test]
fn arrival_flips_through_the_edge_before_notifying_and_a_hidden_round_waits_for_a_click() {
    let (mut table, deck, a, _) = setup();
    let first = table.deal_to(deck, a, pose(350.0, 150.0)).unwrap();
    let middle = table
        .deal_to(
            deck,
            a,
            DealToOptions {
                face_up: false,
                ..pose(350.0, 150.0)
            },
        )
        .unwrap();
    let third = table.deal_to(deck, a, pose(350.0, 150.0)).unwrap();
    table.update(0.45).unwrap();
    let card = table.deal_sequence(first).unwrap().cards()[0];
    assert_eq!(table.deal_sequence(first).unwrap().cards().len(), 1);
    let back = table.cards.card(card).unwrap().definition().back.clone();
    let face = table.cards.card(card).unwrap().definition().face.clone();
    let frame = table.frame();
    assert_eq!(top_artwork(&frame).artwork_key(), Some(back.as_str()));
    assert!(!table.deal_sequence(first).unwrap().is_complete());
    assert!(!table
        .take_events()
        .iter()
        .any(|e| matches!(e, TableEvent::CardDealt { .. })));
    table.update(0.14).unwrap();
    let frame = table.frame();
    assert!(
        top_artwork(&frame).size.width < 110.0 * 0.2,
        "edge-on half way through the reveal"
    );
    table.update(0.02).unwrap();
    let frame = table.frame();
    assert_eq!(top_artwork(&frame).artwork_key(), Some(face.as_str()));
    assert!(!table.deal_sequence(first).unwrap().is_complete());
    assert!(table.deal_sequence(middle).unwrap().cards().is_empty());
    table.complete_animations();
    let dealt = count_events(&table.take_events(), |e| {
        matches!(e, TableEvent::CardDealt { .. })
    });
    assert_eq!(dealt, 3);
    let first_card = table.deal_sequence(first).unwrap().cards()[0];
    let hidden = table.deal_sequence(middle).unwrap().cards()[0];
    let third_card = table.deal_sequence(third).unwrap().cards()[0];
    assert!(table.cards.card(first_card).unwrap().face_up);
    assert!(!table.cards.card(hidden).unwrap().face_up);
    assert!(table.cards.card(third_card).unwrap().face_up);

    // Put the hidden card in a free spot, then click it: the game's handler (here, the drained
    // event) flips it, as the .NET sample does.
    table
        .area_mut(a)
        .unwrap()
        .manual_poses
        .insert(hidden, CardPose::at(420.0, 260.0));
    table.complete_animations();
    table.pointer_press(Vector2::new(420.0, 260.0));
    table.pointer_release(Vector2::new(420.0, 260.0));
    for event in table.take_events() {
        if let TableEvent::CardClicked(c) = event {
            if !table.cards.card(c).unwrap().face_up {
                table.flip(c, None).unwrap();
            }
        }
    }

    assert!(table.cards.card(hidden).unwrap().face_up);
    assert!(table.is_animating());
    table.update(0.15).unwrap();
    let frame = table.frame();
    assert!(frame
        .items
        .iter()
        .any(|i| i.artwork_key().is_some() && i.size.width < 110.0 * 0.03));
    table.complete_animations();
    assert!(!table.is_animating());
}

#[test]
fn traditional_dice_tumble_through_pips_and_settle_on_the_logical_face() {
    let mut table = CardsAndDiceTable::new(Some(5));
    let die = table
        .add_die(Die::traditional(), Vector2::new(250.0, 250.0), None)
        .unwrap();
    table.roll();
    let result = table.die(die).unwrap().die.result_index().unwrap();
    table.update(0.2).unwrap();
    let frame = table.frame();
    assert!(frame
        .items
        .iter()
        .any(|i| i.artwork_key().is_some() && i.rotation_degrees != 0.0));
    table.complete_animations();
    let frame = table.frame();
    let faces: Vec<&TableDrawItem> = frame
        .items
        .iter()
        .filter(|i| i.artwork_key().is_some())
        .collect();
    assert_eq!(faces.len(), 1);
    assert_eq!(
        faces[0].artwork_key(),
        Some(format!("dice/pips/{}.svg", result + 1).as_str())
    );
    assert_eq!(faces[0].rotation_degrees, 0.0);
    assert_eq!(faces[0].role, DrawRole::DieWhole);
    assert_eq!(table.die(die).unwrap().die.result_index(), Some(result));
}

#[test]
fn round_robin_draws_top_cards_in_turn_and_waits_for_the_shuffle() {
    let (mut table, deck, a, b) = setup();
    let draw = draw_pile(&table, deck);
    table.shuffle(draw).unwrap();
    let order: Vec<CardId> = table.cards.pile(draw).unwrap().peek_many(6).to_vec();
    let sequence = table
        .deal_round_robin(deck, &[a, b], 3, DealOptions::default())
        .unwrap();
    table.update(1.0).unwrap();
    assert!(table.deal_sequence(sequence).unwrap().cards().is_empty());
    assert_eq!(table.cards.pile(draw).unwrap().count(), 52);
    table.update(2.1).unwrap();
    assert_eq!(table.deal_sequence(sequence).unwrap().cards().len(), 1);
    assert_eq!(pile_of(&table, a)[0], order[0]);
    assert!(!table.cards.card(order[0]).unwrap().face_up);
    assert!(pile_of(&table, b).is_empty());
    table.complete_animations();
    let s = table.deal_sequence(sequence).unwrap();
    assert!(s.is_complete() && !s.is_canceled());
    assert_eq!(s.cards(), order.as_slice());
    assert_eq!(pile_of(&table, a), vec![order[0], order[2], order[4]]);
    assert_eq!(pile_of(&table, b), vec![order[1], order[3], order[5]]);
    assert!(order.iter().all(|&c| table.cards.card(c).unwrap().face_up));
}

#[test]
fn an_arbitrary_pose_lands_exactly_and_notifies_once_in_every_style() {
    for style in [DealStyle::Slide, DealStyle::Arc, DealStyle::Toss] {
        let (mut table, deck, a, _) = setup();
        let sequence = table
            .deal_to(
                deck,
                a,
                DealToOptions {
                    pose: Some(CardPose::new(Vector2::new(380.0, 210.0), 37.0)),
                    face_up: false,
                    animation: DealAnimation {
                        style,
                        duration_seconds: 1.0,
                        ..DealAnimation::default()
                    },
                },
            )
            .unwrap();
        table.update(0.5).unwrap();
        assert!(!table.deal_sequence(sequence).unwrap().is_complete());
        let mid = table
            .card_visual(table.deal_sequence(sequence).unwrap().cards()[0])
            .unwrap()
            .position;
        // Half way: eased 0.5 between the stack top (100, 150) and (380, 210).
        assert!((mid.x - 240.0).abs() < 1e-3, "{mid:?}");
        if style == DealStyle::Slide {
            assert!((mid.y - 180.0).abs() < 1e-3, "{mid:?}");
        } else {
            assert!((mid.y - 120.0).abs() < 1e-3, "lifted 60 on an arc: {mid:?}");
        }

        assert_eq!(
            count_events(&table.take_events(), |e| matches!(
                e,
                TableEvent::CardDealt { .. }
            )),
            0
        );
        table.update(0.5).unwrap();
        assert!(table.deal_sequence(sequence).unwrap().is_complete());
        let events = table.take_events();
        assert_eq!(
            count_events(
                &events,
                |e| matches!(e, TableEvent::CardDealt { area, .. } if *area == a)
            ),
            1
        );
        table.update(5.0).unwrap();
        assert_eq!(
            count_events(&table.take_events(), |e| matches!(
                e,
                TableEvent::CardDealt { .. }
            )),
            0
        );
        let card = table.deal_sequence(sequence).unwrap().cards()[0];
        assert!(!table.cards.card(card).unwrap().face_up);
        let frame = table.frame();
        let landing: Vec<&TableDrawItem> = frame
            .items
            .iter()
            .filter(|i| i.artwork_key().is_some() && (i.rotation_degrees - 37.0).abs() < 0.001)
            .collect();
        assert_eq!(landing.len(), 1, "{style:?}");
        assert_eq!(landing[0].center, Vector2::new(380.0, 210.0));
    }
}

#[test]
fn exhaustion_and_cancel_keep_every_physical_card() {
    let (mut table, deck, a, b) = setup();
    let sequence = table
        .deal_round_robin(deck, &[a, b], 40, DealOptions::default())
        .unwrap();
    table.complete_animations();
    let s = table.deal_sequence(sequence).unwrap();
    assert!(s.is_complete());
    assert_eq!(s.cards().len(), 52);
    assert_eq!(s.requested(), 80);
    table.cards.reset_deck(deck, false).unwrap();
    let cancel = table
        .deal_round_robin(deck, &[a, b], 4, DealOptions::default())
        .unwrap();
    table.update(0.1).unwrap();
    table.cancel_deals();
    let s = table.deal_sequence(cancel).unwrap();
    assert!(s.is_complete() && s.is_canceled());
    assert_eq!(s.cards().len(), 1);
    assert_eq!(
        table.cards.pile(draw_pile(&table, deck)).unwrap().count(),
        51
    );
    assert_eq!(pile_of(&table, a).len(), 1);
    assert!(
        table.cards.card(pile_of(&table, a)[0]).unwrap().face_up,
        "lands with its final facing"
    );
    assert!(!table.is_dealing());
}

#[test]
fn validation_is_atomic_and_clear_cancels_queued_work() {
    let (mut table, deck, a, _) = setup();
    let foreign = AreaId(99);
    assert!(table
        .deal_round_robin(deck, &[a, foreign], 2, DealOptions::default())
        .is_err());
    assert!(!table.is_dealing());
    assert!(table
        .deal_round_robin(deck, &[], 2, DealOptions::default())
        .is_err());
    let draw_area = table.area_for_pile(draw_pile(&table, deck)).unwrap().id();
    assert!(
        table
            .deal_to(deck, draw_area, DealToOptions::default())
            .is_err(),
        "not into its own pile"
    );
    let row_pile = table.cards.create_pile("Row").unwrap();
    let row = table
        .add_area(
            row_pile,
            RectangleF::new(0.0, 400.0, 600.0, 200.0),
            CardLayout::Row,
        )
        .unwrap();
    assert!(
        table.deal_to(deck, row, pose(10.0, 10.0)).is_err(),
        "a pose needs a manual area"
    );
    assert!(table
        .deal_to(
            deck,
            a,
            DealToOptions {
                pose: Some(CardPose::at(f32::NAN, 0.0)),
                ..DealToOptions::default()
            }
        )
        .is_err());
    let bad = DealAnimation {
        duration_seconds: 0.0,
        ..DealAnimation::default()
    };
    assert!(table
        .deal_to(
            deck,
            a,
            DealToOptions {
                animation: bad,
                ..DealToOptions::default()
            }
        )
        .is_err());
    assert_eq!(
        table.cards.pile(draw_pile(&table, deck)).unwrap().count(),
        52
    );
    let sequence = table.deal_to(deck, a, DealToOptions::default()).unwrap();
    table.clear();
    assert!(table.deal_sequence(sequence).unwrap().is_canceled());
    assert_eq!(
        table.cards.pile(draw_pile(&table, deck)).unwrap().count(),
        52
    );
    assert!(table.areas().is_empty() && !table.is_animating());
}

#[test]
fn a_deal_needs_the_deck_shown() {
    let mut table = CardsAndDiceTable::new(Some(1));
    let deck = playing(&mut table);
    let hand = table.cards.create_pile("Hand").unwrap();
    let area = table
        .add_area(
            hand,
            RectangleF::new(0.0, 0.0, 400.0, 300.0),
            CardLayout::Fan,
        )
        .unwrap();
    assert!(table.deal_to(deck, area, DealToOptions::default()).is_err());
}

#[test]
fn large_and_small_updates_deal_the_same_order() {
    // Tables that only WATCH their events: the queue runs on without waiting for them (the
    // event hold off), so one large update deals everything.
    let (mut one, d1, a1, b1) = setup();
    let (mut two, d2, a2, b2) = setup();
    one.hold_steps_until_events_taken = false;
    two.hold_steps_until_events_taken = false;
    let draw1 = draw_pile(&one, d1);
    let draw2 = draw_pile(&two, d2);
    one.shuffle(draw1).unwrap();
    two.shuffle(draw2).unwrap();
    let s1 = one
        .deal_round_robin(d1, &[a1, b1], 4, DealOptions::default())
        .unwrap();
    let s2 = two
        .deal_round_robin(d2, &[a2, b2], 4, DealOptions::default())
        .unwrap();
    one.update(12.0).unwrap();
    for _ in 0..1200 {
        two.update(0.01).unwrap();
    }

    assert!(one.deal_sequence(s1).unwrap().is_complete());
    assert!(two.deal_sequence(s2).unwrap().is_complete());
    let keys = |t: &CardsAndDiceTable, ids: &[CardId]| -> Vec<String> {
        ids.iter()
            .map(|&c| t.cards.card(c).unwrap().definition().key.clone())
            .collect()
    };
    assert_eq!(
        keys(&one, one.deal_sequence(s1).unwrap().cards()),
        keys(&two, two.deal_sequence(s2).unwrap().cards())
    );
    assert_eq!(
        keys(&one, &pile_of(&one, a1)),
        keys(&two, &pile_of(&two, a2))
    );
}

#[test]
fn a_seeded_game_replays_identically_at_any_speed_or_with_reduced_motion() {
    let run = |speed: f32, reduced: bool, step: f64| -> (Vec<CardId>, Vec<usize>) {
        let (mut table, deck, a, b) = setup();
        table.set_animation_speed(speed).unwrap();
        table.reduced_motion = reduced;
        let draw = draw_pile(&table, deck);
        table
            .add_die(Die::new(20).unwrap(), Vector2::new(800.0, 100.0), None)
            .unwrap();
        table
            .add_die(Die::d6(), Vector2::new(900.0, 100.0), None)
            .unwrap();
        table.shuffle(draw).unwrap();
        table
            .deal_round_robin(deck, &[a, b], 3, DealOptions::default())
            .unwrap();
        table.queue_roll().unwrap();
        table.queue_shuffle(draw).unwrap();
        table
            .deal_round_robin(deck, &[b], 2, DealOptions::default())
            .unwrap();
        table.queue_roll().unwrap();
        for _ in 0..4000 {
            table.update(step).unwrap();
            table.take_events();
            if !table.is_animating() {
                break;
            }
        }

        let mut cards = pile_of(&table, a);
        cards.extend(pile_of(&table, b));
        let dice = table
            .dice()
            .iter()
            .map(|d| d.die.result_index().unwrap())
            .collect();
        (cards, dice)
    };

    let reference = run(1.0, false, 1.0 / 60.0);
    assert_eq!(reference.0.len(), 8);
    assert_eq!(run(2.5, false, 1.0 / 30.0), reference);
    assert_eq!(run(0.5, false, 0.25), reference);
    assert_eq!(run(1.0, true, 1.0 / 60.0), reference);
}

#[test]
fn click_selection_and_manual_drag_need_no_game_code() {
    let (mut table, deck, a, _) = setup();
    table.selection_mode = CardSelectionMode::Multiple;
    table.deal_to(deck, a, pose(350.0, 150.0)).unwrap();
    table.complete_animations();
    table.pointer_press(Vector2::new(350.0, 150.0));
    table.pointer_release(Vector2::new(350.0, 150.0));
    let card = pile_of(&table, a)[0];
    assert!(table.cards.card(card).unwrap().selected);
    table.cards.card_mut(card).unwrap().selected = false;
    table.pointer_press(Vector2::new(350.0, 150.0));
    table.pointer_move(Vector2::new(400.0, 230.0));
    assert!(table.is_dragging());
    assert_eq!(table.drop_target(), Some(a));
    table.pointer_release(Vector2::new(400.0, 230.0));
    table.complete_animations();
    assert_eq!(
        table.area(a).unwrap().manual_poses[&card].center,
        Vector2::new(400.0, 230.0)
    );
    assert_eq!(
        table.cards.card(card).unwrap().pile(),
        Some(table.area(a).unwrap().pile())
    );
}

#[test]
fn single_selection_clears_the_others_and_respects_the_game_rule() {
    let mut table = CardsAndDiceTable::new(Some(1));
    let deck = playing(&mut table);
    let hand = table.cards.create_pile("Hand").unwrap();
    table.cards.deal_from_deck(deck, 3, hand, true).unwrap();
    table
        .add_area(
            hand,
            RectangleF::new(0.0, 0.0, 600.0, 300.0),
            CardLayout::Row,
        )
        .unwrap();
    table.selection_mode = CardSelectionMode::Single;
    table.complete_animations();
    let cards = table.cards.pile(hand).unwrap().cards().to_vec();
    let at = |t: &CardsAndDiceTable, c: CardId| t.card_visual(c).unwrap().target;
    let p0 = at(&table, cards[0]);
    let p2 = at(&table, cards[2]);
    table.pointer_press(p0);
    table.pointer_release(p0);
    // A selected card is drawn 14 units higher.
    table.pointer_press(p2);
    table.pointer_release(p2);
    assert!(!table.cards.card(cards[0]).unwrap().selected);
    assert!(table.cards.card(cards[2]).unwrap().selected);
    let refused = cards[1];
    table.set_can_select(Some(Box::new(move |_, c| c != refused)));
    let p1 = at(&table, cards[1]);
    table.pointer_press(p1);
    table.pointer_release(p1);
    assert!(!table.cards.card(cards[1]).unwrap().selected);
    assert!(table.cards.card(cards[2]).unwrap().selected);
    let clicks = count_events(&table.take_events(), |e| {
        matches!(e, TableEvent::CardClicked(_))
    });
    assert_eq!(
        clicks, 3,
        "a click is reported even when selection is refused"
    );
}

#[test]
fn final_shuffle_top_matches_the_deck_even_with_different_backs() {
    let mut table = CardsAndDiceTable::new(None);
    let deck = table
        .cards
        .create_deck(
            [
                CardDefinition::new("a", "A", "playing/simple/AS.svg")
                    .unwrap()
                    .with_back("backs/royal.svg"),
                CardDefinition::new("b", "B", "playing/simple/2S.svg")
                    .unwrap()
                    .with_back("backs/crimson.svg"),
            ],
            DeckOptions::default(),
        )
        .unwrap();
    let draw = draw_pile(&table, deck);
    table
        .add_area(
            draw,
            RectangleF::from_ltrb(40.0, 200.0, 220.0, 510.0),
            CardLayout::Stack,
        )
        .unwrap();
    table.shuffle(draw).unwrap();
    table.update(SHUFFLE_DURATION_SECONDS - 0.01).unwrap();
    let frame = table.frame();
    let top = table.cards.pile(draw).unwrap().peek().unwrap();
    let back = table.cards.card(top).unwrap().definition().back.clone();
    assert_eq!(top_artwork(&frame).artwork_key(), Some(back.as_str()));
}

#[test]
fn the_final_riffle_visibly_replaces_the_left_top_card_with_the_right_top_card() {
    let mut table = CardsAndDiceTable::new(Some(2));
    let deck = playing(&mut table);
    let draw = draw_pile(&table, deck);
    table
        .add_area(
            draw,
            RectangleF::from_ltrb(40.0, 200.0, 220.0, 510.0),
            CardLayout::Stack,
        )
        .unwrap();
    table.shuffle(draw).unwrap();
    table.update(1.0).unwrap();
    assert!(top_artwork(&table.frame()).rotation_degrees < 0.0);
    table.update(1.25).unwrap();
    assert!(top_artwork(&table.frame()).rotation_degrees > 0.0);
}

#[test]
fn the_shuffle_keeps_to_its_sound_at_any_speed_and_loses_no_card() {
    for speed in [0.5f32, 1.0, 2.0] {
        let mut table = CardsAndDiceTable::new(Some(4));
        table.set_animation_speed(speed).unwrap();
        let deck = playing(&mut table);
        let draw = draw_pile(&table, deck);
        table
            .add_area(
                draw,
                RectangleF::from_ltrb(40.0, 200.0, 220.0, 510.0),
                CardLayout::Stack,
            )
            .unwrap();
        table.shuffle(draw).unwrap();
        let order = table.cards.pile(draw).unwrap().cards().to_vec();
        table.update(1.0).unwrap();
        let frame = table.frame();
        let cards: Vec<&TableDrawItem> = frame
            .items
            .iter()
            .filter(|i| i.artwork_key().is_some())
            .collect();
        assert_eq!(cards.len(), SHUFFLE_SHOWN_CARDS);
        let xs: Vec<f32> = cards.iter().map(|c| c.center.x).collect();
        let spread = xs.iter().cloned().fold(f32::MIN, f32::max)
            - xs.iter().cloned().fold(f32::MAX, f32::min);
        assert!(spread > 100.0, "{spread}");
        assert!(cards.iter().any(|c| c.rotation_degrees < 0.0));
        assert!(cards.iter().any(|c| c.rotation_degrees > 0.0));
        table.update(2.0).unwrap();
        assert!(table.is_animating());
        table
            .update(SHUFFLE_DURATION_SECONDS - 3.0 + 0.001)
            .unwrap();
        assert!(!table.is_animating(), "speed {speed}");
        assert_eq!(table.cards.pile(draw).unwrap().cards(), order.as_slice());
    }
}

#[test]
fn a_shuffle_in_progress_is_shuffled_again_and_its_riffle_carries_on() {
    // Not .NET's (it ignores the call): a second shuffle is never refused, so what the generator
    // draws depends on the calls alone, never on the time between them.
    let mut table = CardsAndDiceTable::new(Some(4));
    let deck = playing(&mut table);
    let draw = draw_pile(&table, deck);
    table
        .add_area(
            draw,
            RectangleF::new(0.0, 0.0, 200.0, 300.0),
            CardLayout::Stack,
        )
        .unwrap();
    assert!(table.shuffle(draw).unwrap().is_some());
    table.update(1.0).unwrap();
    let left = table.area_for_pile(draw).unwrap().shuffle_seconds_left();
    let state = table.random.state();
    assert!(table.shuffle(draw).unwrap().is_some());
    assert_ne!(
        table.random.state(),
        state,
        "the second shuffle drew its numbers"
    );
    assert_eq!(
        table.area_for_pile(draw).unwrap().shuffle_seconds_left(),
        left,
        "the running riffle carries on (it stays with its sound)"
    );
    let order: Vec<usize> = (0..52).rev().collect();
    let before = table.cards.pile(draw).unwrap().cards().to_vec();
    assert!(table.shuffle_to_order(draw, &order).unwrap());
    let after = table.cards.pile(draw).unwrap().cards().to_vec();
    assert_eq!(after, before.into_iter().rev().collect::<Vec<_>>());
}

#[test]
fn reduced_motion_shuffles_and_deals_complete_at_once() {
    let mut table = CardsAndDiceTable::new(Some(1));
    table.reduced_motion = true;
    let deck = playing(&mut table);
    let draw = draw_pile(&table, deck);
    table
        .add_area(
            draw,
            RectangleF::new(0.0, 0.0, 200.0, 300.0),
            CardLayout::Stack,
        )
        .unwrap();
    table.shuffle(draw).unwrap();
    assert!(!table.is_animating());
    let hand = table.cards.create_pile("Hand").unwrap();
    let area = table
        .add_area(
            hand,
            RectangleF::new(300.0, 0.0, 600.0, 300.0),
            CardLayout::Fan,
        )
        .unwrap();
    // With the event hold (the default) each update runs the queue to the next event: one card
    // per update while the game drains its events.
    let s = table
        .deal_round_robin(deck, &[area], 5, DealOptions::default())
        .unwrap();
    let mut events = Vec::new();
    for n in 1..=5 {
        table.update(0.0).unwrap();
        assert_eq!(table.deal_sequence(s).unwrap().cards().len(), n);
        events.extend(table.take_events());
    }

    assert!(table.deal_sequence(s).unwrap().is_complete());
    assert!(!table.is_animating());
    assert_eq!(
        count_events(&events, |e| matches!(e, TableEvent::CardDealt { .. })),
        5
    );
    // Without the hold one update completes the whole deal.
    table.hold_steps_until_events_taken = false;
    let s = table
        .deal_round_robin(deck, &[area], 5, DealOptions::default())
        .unwrap();
    table.update(0.0).unwrap();
    assert!(table.deal_sequence(s).unwrap().is_complete());
    assert!(!table.is_animating());
    let events = table.take_events();
    assert_eq!(
        count_events(&events, |e| matches!(e, TableEvent::CardDealt { .. })),
        5
    );
    assert_eq!(
        count_events(&events, |e| *e == TableEvent::AnimationsCompleted),
        1
    );
}

#[test]
fn dice_labels_share_the_face_centre_and_unrolled_dice_show_a_question_mark() {
    let mut table = CardsAndDiceTable::new(Some(1));
    table.label_font = Some("Open Sans".into());
    let die = table
        .add_die(Die::new(20).unwrap(), Vector2::new(210.0, 180.0), None)
        .unwrap();
    let frame = table.frame();
    let label = frame.with_role(DrawRole::DieLabel).next().unwrap();
    assert!(matches!(&label.content, DrawContent::Label { text, .. } if text == "?"));
    table.roll();
    table.complete_animations();
    let frame = table.frame();
    let labels: Vec<&TableDrawItem> = frame.with_role(DrawRole::DieLabel).collect();
    assert_eq!(labels.len(), 1);
    assert_eq!(labels[0].center, Vector2::new(210.0, 180.0));
    let value = table.die(die).unwrap().die.result().unwrap().label.clone();
    match &labels[0].content {
        DrawContent::Label {
            text,
            font_size,
            font,
            ..
        } => {
            assert_eq!(text, &value);
            assert!((font_size - 29.0).abs() < 1e-4);
            assert_eq!(font.as_deref(), Some("Open Sans"));
        }
        other => panic!("{other:?}"),
    }

    assert_eq!(
        frame
            .with_role(DrawRole::DieShape)
            .next()
            .unwrap()
            .artwork_key(),
        Some("dice/d20.svg")
    );
    table
        .add_die(Die::new(7).unwrap(), Vector2::new(400.0, 180.0), None)
        .unwrap();
    assert!(table.frame().artwork_keys().contains(&"dice/numbered.svg"));
}

#[test]
fn animation_timing_never_changes_rolls_and_held_dice_stay_fixed() {
    let mut a = CardsAndDiceTable::new(Some(77));
    let mut b = CardsAndDiceTable::new(Some(77));
    b.reduced_motion = true;
    let ad = a
        .add_die(Die::d6(), Vector2::new(50.0, 50.0), None)
        .unwrap();
    let bd = b
        .add_die(Die::d6(), Vector2::new(50.0, 50.0), None)
        .unwrap();
    for _ in 0..25 {
        a.roll();
        a.update(0.13).unwrap();
        a.update(1.7).unwrap();
        b.roll();
        assert_eq!(
            b.die(bd).unwrap().die.result_index(),
            a.die(ad).unwrap().die.result_index()
        );
    }

    let held = a.die(ad).unwrap().die.result_index();
    a.die_mut(ad).unwrap().die.held = true;
    let results = a.roll();
    assert!(results.is_empty());
    assert_eq!(a.die(ad).unwrap().die.result_index(), held);
    let one = a.roll_die(ad).unwrap();
    assert_eq!(a.die(ad).unwrap().die.result_index(), Some(one.face_index));
}

#[test]
fn a_roll_decided_elsewhere_tumbles_and_lands_on_that_face() {
    let mut table = CardsAndDiceTable::new(Some(9));
    let d1 = table
        .add_die(Die::traditional(), Vector2::new(100.0, 100.0), None)
        .unwrap();
    let d2 = table
        .add_die(Die::traditional(), Vector2::new(300.0, 100.0), None)
        .unwrap();
    let state = table.random.state();
    let results = table.roll_to(&[(d1, 5), (d2, 0)]).unwrap();
    assert_eq!(
        results.iter().map(|r| r.value).collect::<Vec<_>>(),
        vec![6, 1]
    );
    assert_eq!(table.random.state(), state, "no number drawn");
    assert!(table.die(d1).unwrap().is_rolling());
    let events = table.take_events();
    assert!(matches!(&events[0], TableEvent::DiceRolled(r) if r.len() == 2));
    assert!(table.roll_to(&[(d1, 6)]).is_err());
    assert!(table.roll_to(&[(d1, 2), (DieId(42), 0)]).is_err());
    assert_eq!(
        table.die(d1).unwrap().die.result_index(),
        Some(5),
        "a refused roll changes nothing"
    );
    table.complete_animations();
    let frame = table.frame();
    let faces: Vec<&str> = frame
        .with_role(DrawRole::DieWhole)
        .map(|i| i.artwork_key().unwrap())
        .collect();
    assert_eq!(faces, vec!["dice/pips/6.svg", "dice/pips/1.svg"]);
}

#[test]
fn clicking_a_settled_die_toggles_its_hold() {
    let mut table = CardsAndDiceTable::new(Some(9));
    let die = table
        .add_die(Die::d6(), Vector2::new(100.0, 100.0), Some(80.0))
        .unwrap();
    assert!(table.pointer_press(Vector2::new(130.0, 130.0)));
    assert!(table.die(die).unwrap().die.held);
    assert_eq!(table.take_events(), vec![TableEvent::DieClicked(die)]);
    let frame = table.frame();
    assert_eq!(frame.with_role(DrawRole::HoldRing).count(), 1);
    assert_eq!(frame.with_role(DrawRole::HeldLabel).count(), 1);
    assert!(
        !table.pointer_press(Vector2::new(141.0, 100.0)),
        "outside the square"
    );
    table.die_mut(die).unwrap().die.held = false;
    table.roll();
    assert!(
        !table.pointer_press(Vector2::new(100.0, 100.0)),
        "a rolling die ignores clicks"
    );
    assert!(!table.die(die).unwrap().die.held);
}

#[test]
fn rejected_drops_are_atomic_and_swap_and_displace_keep_every_card() {
    let mut table = CardsAndDiceTable::new(Some(1));
    let deck = playing(&mut table);
    let hand = table.cards.create_pile("hand").unwrap();
    let slot = table.cards.create_pile("slot").unwrap();
    let displaced = table.cards.create_pile("displaced").unwrap();
    let first = table
        .cards
        .draw_from_deck(deck, Some(hand), true)
        .unwrap()
        .unwrap();
    let second = table
        .cards
        .draw_from_deck(deck, Some(slot), true)
        .unwrap()
        .unwrap();
    table
        .add_area(
            hand,
            RectangleF::new(0.0, 0.0, 200.0, 200.0),
            CardLayout::Fan,
        )
        .unwrap();
    let area = table
        .add_area(
            slot,
            RectangleF::new(250.0, 0.0, 200.0, 200.0),
            CardLayout::Fan,
        )
        .unwrap();
    table.area_mut(area).unwrap().single_card = true;
    assert!(!table.try_drop(first, area).unwrap());
    assert_eq!(table.cards.card(first).unwrap().pile(), Some(hand));
    assert_eq!(table.cards.card(second).unwrap().pile(), Some(slot));
    table.area_mut(area).unwrap().occupied_rule = OccupiedDropRule::Swap;
    assert!(table.try_drop(first, area).unwrap());
    assert_eq!(table.cards.card(second).unwrap().pile(), Some(hand));
    table.area_mut(area).unwrap().occupied_rule = OccupiedDropRule::Displace;
    assert!(
        !table.try_drop(second, area).unwrap(),
        "no displacement pile"
    );
    table.area_mut(area).unwrap().displacement_pile = Some(displaced);
    assert!(table.try_drop(second, area).unwrap());
    assert_eq!(table.cards.card(first).unwrap().pile(), Some(displaced));
    table.area_mut(area).unwrap().occupied_rule = OccupiedDropRule::Stack;
    let third = table
        .cards
        .draw_from_deck(deck, Some(hand), true)
        .unwrap()
        .unwrap();
    assert!(table.try_drop(third, area).unwrap());
    assert_eq!(table.cards.pile(slot).unwrap().count(), 2);
    let dropped = count_events(&table.take_events(), |e| {
        matches!(e, TableEvent::CardDropped { .. })
    });
    assert_eq!(dropped, 3);
    assert!(
        table.try_drop(third, area).unwrap(),
        "into its own pile: true, no move"
    );
    assert!(table.take_events().is_empty());
}

#[test]
fn drop_rules_refuse_before_anything_moves() {
    let mut table = CardsAndDiceTable::new(Some(1));
    let deck = playing(&mut table);
    let hand = table.cards.create_pile("hand").unwrap();
    let card = table
        .cards
        .draw_from_deck(deck, Some(hand), true)
        .unwrap()
        .unwrap();
    let target_pile = table.cards.create_pile("target").unwrap();
    table
        .add_area(
            hand,
            RectangleF::new(0.0, 0.0, 200.0, 200.0),
            CardLayout::Fan,
        )
        .unwrap();
    let target = table
        .add_area(
            target_pile,
            RectangleF::new(300.0, 0.0, 200.0, 200.0),
            CardLayout::Stack,
        )
        .unwrap();
    table.area_mut(target).unwrap().accepts_drops = false;
    assert!(!table.try_drop(card, target).unwrap());
    table.area_mut(target).unwrap().accepts_drops = true;
    table
        .area_mut(target)
        .unwrap()
        .set_can_drop(Some(Box::new(|cards, c| {
            cards.card(c).unwrap().definition().value > 5
        })));
    assert!(!table.try_drop(card, target).unwrap(), "the ace is refused");
    assert_eq!(table.cards.card(card).unwrap().pile(), Some(hand));
    table.area_mut(target).unwrap().set_can_drop(None);
    assert!(table.try_drop(card, target).unwrap());
}

#[test]
fn flip_and_rotation_are_independent_and_completion_is_reported_once() {
    let mut table = CardsAndDiceTable::new(Some(1));
    let deck = playing(&mut table);
    let draw = draw_pile(&table, deck);
    table
        .add_area(
            draw,
            RectangleF::new(0.0, 0.0, 200.0, 200.0),
            CardLayout::Fan,
        )
        .unwrap();
    let card = table.cards.pile(draw).unwrap().peek().unwrap();
    table.flip(card, None).unwrap();
    table.rotate(card, 180.0).unwrap();
    table.update(0.1).unwrap();
    assert!(table.cards.card(card).unwrap().face_up);
    assert_eq!(table.cards.card(card).unwrap().rotation, 180.0);
    assert!(table.is_animating());
    table.complete_animations();
    table.update(10.0).unwrap();
    assert!(!table.is_animating());
    let completed = count_events(&table.take_events(), |e| {
        *e == TableEvent::AnimationsCompleted
    });
    assert_eq!(completed, 1);
    table.rotate(card, 270.0).unwrap();
    assert_eq!(table.cards.card(card).unwrap().rotation, 90.0);
    assert!(table.rotate(card, f32::NAN).is_err());
    table.flip(card, Some(true)).unwrap();
    assert!(!table.card_visual(card).unwrap().flip_left.is_nan());
}

#[test]
fn card_items_are_centred_and_a_cancelled_drag_keeps_the_card_in_place() {
    let mut table = CardsAndDiceTable::new(Some(1));
    let deck = playing(&mut table);
    let hand = table.cards.create_pile("hand").unwrap();
    let card = table
        .cards
        .draw_from_deck(deck, Some(hand), true)
        .unwrap()
        .unwrap();
    table
        .add_area(
            hand,
            RectangleF::from_ltrb(100.0, 100.0, 300.0, 300.0),
            CardLayout::Fan,
        )
        .unwrap();
    let frame = table.frame();
    let images: Vec<&TableDrawItem> = frame
        .items
        .iter()
        .filter(|i| i.artwork_key().is_some())
        .collect();
    assert_eq!(images.len(), 1);
    assert_eq!(images[0].center, Vector2::new(200.0, 200.0));
    assert_eq!(images[0].role, DrawRole::CardFace);
    assert!(table.pointer_press(Vector2::new(200.0, 200.0)));
    table.pointer_move(Vector2::new(500.0, 500.0));
    assert_eq!(
        table.card_visual(card).unwrap().position,
        Vector2::new(500.0, 500.0)
    );
    assert_eq!(
        top_artwork(&table.frame()).center,
        Vector2::new(500.0, 500.0),
        "the dragged card is drawn on top"
    );
    table.cancel_drag();
    table.complete_animations();
    assert_eq!(table.cards.card(card).unwrap().pile(), Some(hand));
    let frame = table.frame();
    assert_eq!(top_artwork(&frame).center.x, 200.0);
}

#[test]
fn modal_input_cannot_move_or_select_cards_underneath() {
    let mut table = CardsAndDiceTable::new(Some(1));
    let deck = playing(&mut table);
    let draw = draw_pile(&table, deck);
    table
        .add_area(
            draw,
            RectangleF::new(0.0, 0.0, 200.0, 200.0),
            CardLayout::Stack,
        )
        .unwrap();
    table.set_input_enabled(false);
    assert!(!table.pointer_press(Vector2::new(100.0, 100.0)));
    table.pointer_release(Vector2::new(100.0, 100.0));
    assert!(table.take_events().is_empty());
    assert_eq!(table.cards.pile(draw).unwrap().count(), 52);
    table.set_input_enabled(true);
    assert!(table.pointer_inspect(Vector2::new(100.0, 100.0)));
    let top = table.cards.pile(draw).unwrap().peek().unwrap();
    assert_eq!(table.take_events(), vec![TableEvent::InspectRequested(top)]);
}

#[test]
fn drag_disabled_still_clicks_and_can_drag_limits_cards() {
    let mut table = CardsAndDiceTable::new(Some(1));
    let deck = playing(&mut table);
    let hand = table.cards.create_pile("hand").unwrap();
    let other = table.cards.create_pile("other").unwrap();
    let card = table
        .cards
        .draw_from_deck(deck, Some(hand), true)
        .unwrap()
        .unwrap();
    table
        .add_area(
            hand,
            RectangleF::from_ltrb(0.0, 0.0, 200.0, 300.0),
            CardLayout::Fan,
        )
        .unwrap();
    table
        .add_area(
            other,
            RectangleF::from_ltrb(300.0, 0.0, 600.0, 300.0),
            CardLayout::Fan,
        )
        .unwrap();
    table.drag_enabled = false;
    table.pointer_press(Vector2::new(100.0, 150.0));
    table.pointer_move(Vector2::new(400.0, 150.0));
    table.pointer_release(Vector2::new(400.0, 150.0));
    assert_eq!(table.cards.card(card).unwrap().pile(), Some(hand));
    assert_eq!(table.take_events(), vec![TableEvent::CardClicked(card)]);
    table.drag_enabled = true;
    table.set_can_drag(Some(Box::new(|_, _| false)));
    table.pointer_press(Vector2::new(100.0, 150.0));
    table.pointer_move(Vector2::new(400.0, 150.0));
    table.pointer_release(Vector2::new(400.0, 150.0));
    assert_eq!(table.cards.card(card).unwrap().pile(), Some(hand));
    table.set_can_drag(None);
    table.pointer_press(Vector2::new(100.0, 150.0));
    table.pointer_move(Vector2::new(400.0, 150.0));
    table.pointer_release(Vector2::new(400.0, 150.0));
    assert_eq!(table.cards.card(card).unwrap().pile(), Some(other));
}

#[test]
fn a_batch_deal_flies_together_and_flips_on_arrival() {
    let mut table = CardsAndDiceTable::new(Some(1));
    table.sound_enabled = true;
    let deck = playing(&mut table);
    let draw = draw_pile(&table, deck);
    let hand = table.cards.create_pile("hand").unwrap();
    table
        .add_area(
            draw,
            RectangleF::new(0.0, 0.0, 200.0, 300.0),
            CardLayout::Stack,
        )
        .unwrap();
    table
        .add_area(
            hand,
            RectangleF::new(300.0, 0.0, 700.0, 300.0),
            CardLayout::Fan,
        )
        .unwrap();
    let dealt = table.deal(deck, hand, 5, true).unwrap();
    assert_eq!(dealt.len(), 5);
    assert!(dealt.iter().all(|&c| table.cards.card(c).unwrap().face_up));
    assert!(
        dealt
            .iter()
            .all(|&c| table.card_visual(c).unwrap().position.x < 200.0),
        "they start at the deck"
    );
    let sounds: Vec<TableSound> = table
        .take_sound_requests()
        .iter()
        .map(|s| s.sound)
        .collect();
    assert_eq!(
        sounds
            .iter()
            .filter(|s| **s == TableSound::CardPlace)
            .count(),
        5
    );
    assert!(sounds.contains(&TableSound::CardSlide));
    table.update(2.0).unwrap();
    assert!(dealt
        .iter()
        .all(|&c| table.card_visual(c).unwrap().is_settled()));
    assert!(table.deal(deck, draw, 1, true).is_err());
}

#[test]
fn sounds_are_asked_for_only_when_enabled_and_shuffle_sound_plays_once() {
    let mut table = CardsAndDiceTable::new(Some(1));
    let deck = playing(&mut table);
    let draw = draw_pile(&table, deck);
    table
        .add_area(
            draw,
            RectangleF::new(0.0, 0.0, 200.0, 300.0),
            CardLayout::Stack,
        )
        .unwrap();
    table.shuffle(draw).unwrap();
    assert!(table.take_sound_requests().is_empty());
    table.complete_animations();
    table.sound_enabled = true;
    let other = table
        .cards
        .create_deck(
            BuiltInDecks::playing_card_definitions(Default::default(), false, "backs/royal.svg"),
            DeckOptions::default(),
        )
        .unwrap();
    let other_draw = draw_pile(&table, other);
    table
        .add_area(
            other_draw,
            RectangleF::new(300.0, 0.0, 200.0, 300.0),
            CardLayout::Stack,
        )
        .unwrap();
    table.shuffle(draw).unwrap();
    table.shuffle(other_draw).unwrap();
    let sounds = table.take_sound_requests();
    assert_eq!(
        sounds,
        vec![SoundRequest {
            sound: TableSound::CardShuffle,
            volume: 0.5
        }]
    );
    table
        .add_die(Die::d6(), Vector2::new(800.0, 100.0), None)
        .unwrap();
    table.roll();
    table.update(ROLL_SECONDS + 0.01).unwrap();
    let sounds: Vec<TableSound> = table
        .take_sound_requests()
        .iter()
        .map(|s| s.sound)
        .collect();
    assert_eq!(sounds, vec![TableSound::DiceShake, TableSound::DieThrow]);
    assert!(TableSound::ALL
        .iter()
        .all(|s| s.asset_key().starts_with("sounds/") && s.asset_key().ends_with(".ogg")));
}

#[test]
fn every_table_sound_is_in_the_catalog_excerpt() {
    let catalog = crate::catalog::AssetCatalog::from_json(crate::catalog::tests::EXCERPT).unwrap();
    assert!(catalog.contains(TableSound::CardShuffle.asset_key()));
}

#[test]
fn the_queue_runs_steps_in_order_with_markers_waits_flips_and_gathers() {
    let (mut table, deck, a, b) = setup();
    let draw = draw_pile(&table, deck);
    table.queue_shuffle(draw).unwrap();
    table.queue_marker(1).unwrap();
    let deal = table
        .deal_round_robin(
            deck,
            &[a, b],
            1,
            DealOptions {
                face_up: false,
                ..DealOptions::default()
            },
        )
        .unwrap();
    table.queue_marker(2).unwrap();
    table.queue_wait(0.5).unwrap();
    table.queue_marker(3).unwrap();
    table.queue_roll().unwrap();
    assert!(table
        .queue_step(QueuedStep::Wait { seconds: -1.0 })
        .is_err());
    assert!(table
        .queue_step(QueuedStep::Deal {
            deck,
            destination: a,
            pose: None,
            face_up: true,
            animation: DealAnimation::default(),
            sequence: deal,
        })
        .is_err());
    assert_eq!(
        table.queued_steps().count(),
        8,
        "the round-robin deal is two steps"
    );
    let mut seen = Vec::new();
    let mut time = 0.0;
    let mut marks = Vec::new();
    while table.is_animating() && time < 20.0 {
        table.update(1.0 / 60.0).unwrap();
        time += 1.0 / 60.0;
        for e in table.take_events() {
            if let TableEvent::StepReached(m) = e {
                marks.push((m, time));
            }

            seen.push(e);
        }
    }

    let order: Vec<u32> = marks.iter().map(|m| m.0).collect();
    assert_eq!(order, vec![1, 2, 3]);
    assert!(
        marks[0].1 >= SHUFFLE_DURATION_SECONDS - 0.02,
        "marker 1 waits for the shuffle: {}",
        marks[0].1
    );
    assert!(
        marks[2].1 - marks[1].1 >= 0.5 - 0.02,
        "the wait holds the queue"
    );
    let dealt_before_2 = seen
        .iter()
        .take_while(|e| **e != TableEvent::StepReached(2))
        .filter(|e| matches!(e, TableEvent::CardDealt { .. }))
        .count();
    assert_eq!(dealt_before_2, 2);
    assert!(seen.iter().any(|e| matches!(e, TableEvent::DiceRolled(_))));
    assert!(table.deal_sequence(deal).unwrap().is_complete());

    // Flip both dealt cards one after the other, then gather everything home.
    let ca = pile_of(&table, a)[0];
    let cb = pile_of(&table, b)[0];
    table.queue_flip(ca, Some(true)).unwrap();
    table.queue_flip(cb, Some(true)).unwrap();
    table.update(0.1).unwrap();
    assert!(table.cards.card(ca).unwrap().face_up);
    assert!(
        !table.cards.card(cb).unwrap().face_up,
        "the second flip waits for the first"
    );
    table.update(0.25).unwrap();
    // The first flip finished during that update; the next update starts the second.
    table.update(0.0).unwrap();
    assert!(table.cards.card(cb).unwrap().face_up);
    let draw_area = table.area_for_pile(draw).unwrap().id();
    table
        .queue_step(QueuedStep::Gather {
            target: draw_area,
            sources: vec![table.area(a).unwrap().pile(), table.area(b).unwrap().pile()],
            face_up: Some(false),
        })
        .unwrap();
    table.queue_marker(9).unwrap();
    // The second flip still holds the queue.
    table.update(0.05).unwrap();
    assert_eq!(table.cards.pile(draw).unwrap().count(), 50);
    table.update(0.3).unwrap();
    table.update(0.0).unwrap();
    assert_eq!(table.cards.pile(draw).unwrap().count(), 52);
    assert!(
        !table.take_events().contains(&TableEvent::StepReached(9)),
        "waits until the cards are home"
    );
    for _ in 0..200 {
        table.update(1.0 / 60.0).unwrap();
    }

    assert!(table.take_events().contains(&TableEvent::StepReached(9)));
    assert!(!table.cards.card(ca).unwrap().face_up);
}

#[test]
fn gather_deck_brings_every_card_home_face_down() {
    let (mut table, deck, a, b) = setup();
    table
        .deal_round_robin(deck, &[a, b], 3, DealOptions::default())
        .unwrap();
    table.complete_animations();
    let card = pile_of(&table, a)[0];
    table.cards.card_mut(card).unwrap().selected = true;
    let cards = table.gather_deck(deck).unwrap();
    assert_eq!(cards.len(), 52);
    assert!(pile_of(&table, a).is_empty() && pile_of(&table, b).is_empty());
    assert!(
        table.card_visual(card).unwrap().flip_left > 0.0,
        "a face-up card flips on its way home"
    );
    table.complete_animations();
    assert!(table
        .cards
        .cards()
        .iter()
        .all(|c| !c.face_up && !c.selected));
    assert!(!table.card_visual(card).unwrap().face_shown);
}

#[test]
fn a_card_moved_by_the_game_mid_flight_cancels_the_deal_safely() {
    let (mut table, deck, a, b) = setup();
    let s = table
        .deal_round_robin(deck, &[a], 3, DealOptions::default())
        .unwrap();
    table.update(0.1).unwrap();
    let flying = table.in_flight().unwrap().card;
    let b_pile = table.area(b).unwrap().pile();
    table.cards.add_to_pile(flying, b_pile, false).unwrap();
    table.update(0.1).unwrap();
    let seq = table.deal_sequence(s).unwrap();
    assert!(seq.is_canceled() && seq.is_complete());
    assert_eq!(seq.cards(), &[flying]);
    assert!(!table.is_dealing());
    assert_eq!(
        table.cards.pile(draw_pile(&table, deck)).unwrap().count(),
        51
    );
}

#[test]
fn removing_an_area_cancels_its_deals_and_drops_its_visuals() {
    let (mut table, deck, a, _) = setup();
    let s = table
        .deal_round_robin(deck, &[a], 2, DealOptions::default())
        .unwrap();
    table.update(0.1).unwrap();
    table.remove_area(a).unwrap();
    assert!(table.deal_sequence(s).unwrap().is_canceled());
    assert!(table.area(a).is_none());
    assert!(table.remove_area(a).is_err());
    let draw = draw_pile(&table, deck);
    let draw_area = table.area_for_pile(draw).unwrap().id();
    table.remove_area(draw_area).unwrap();
    assert!(table
        .card_visual(table.cards.pile(draw).unwrap().peek().unwrap())
        .is_none());
}

#[test]
fn a_stack_draws_its_top_four_and_the_top_card_last() {
    let mut table = CardsAndDiceTable::new(Some(1));
    let deck = playing(&mut table);
    let draw = draw_pile(&table, deck);
    table
        .add_area(
            draw,
            RectangleF::new(0.0, 0.0, 200.0, 300.0),
            CardLayout::Stack,
        )
        .unwrap();
    let frame = table.frame();
    let cards: Vec<&TableDrawItem> = frame
        .items
        .iter()
        .filter(|i| i.artwork_key().is_some())
        .collect();
    assert_eq!(cards.len(), 4);
    let top = table.cards.pile(draw).unwrap().peek().unwrap();
    assert_eq!(cards[3].source, DrawSource::Card(top));
    assert_eq!(cards[3].role, DrawRole::CardBack);
    assert_eq!(frame.items[0].role, DrawRole::AreaFrame);
    let zs: Vec<u32> = frame.items.iter().map(|i| i.z).collect();
    assert_eq!(zs, (0..frame.items.len() as u32).collect::<Vec<_>>());
    assert_eq!(frame.artwork_keys(), vec!["backs/royal.svg"]);
    table.style.show_area_frames = false;
    assert_eq!(table.frame().with_role(DrawRole::AreaFrame).count(), 0);
    assert_eq!(table.card_at(Vector2::new(100.0, 150.0)), Some(top));
    // Only the fourth card (2 units higher per card) reaches y = 61; the top card stops at 66.
    let fourth = table.cards.pile(draw).unwrap().cards()[3];
    assert_eq!(table.card_at(Vector2::new(106.0, 61.0)), Some(fourth));
    // Above the top card but on the second card, which is drawn over the third and fourth.
    let second = table.cards.pile(draw).unwrap().cards()[1];
    assert_eq!(table.card_at(Vector2::new(106.0, 64.5)), Some(second));
}

#[test]
fn hovered_and_selected_cards_are_outlined_and_selected_cards_lift() {
    let mut table = CardsAndDiceTable::new(Some(1));
    let deck = playing(&mut table);
    let hand = table.cards.create_pile("hand").unwrap();
    let cards = table.cards.deal_from_deck(deck, 2, hand, true).unwrap();
    table
        .add_area(
            hand,
            RectangleF::new(0.0, 0.0, 600.0, 300.0),
            CardLayout::Row,
        )
        .unwrap();
    assert_eq!(table.frame().with_role(DrawRole::CardHighlight).count(), 0);
    let target = table.card_visual(cards[1]).unwrap().target;
    table.pointer_move(target);
    assert_eq!(table.hovered_card(), Some(cards[1]));
    let frame = table.frame();
    let outlines: Vec<&TableDrawItem> = frame.with_role(DrawRole::CardHighlight).collect();
    assert_eq!(outlines.len(), 1);
    assert_eq!(outlines[0].size, SizeF::new(116.0, 174.0));
    table.pointer_leave();
    table.cards.card_mut(cards[0]).unwrap().selected = true;
    let frame = table.frame();
    let face = frame
        .items
        .iter()
        .find(|i| i.source == DrawSource::Card(cards[0]) && i.artwork_key().is_some())
        .unwrap();
    assert_eq!(
        face.center.y,
        table.card_visual(cards[0]).unwrap().position.y - SELECTED_LIFT
    );
    assert_eq!(frame.with_role(DrawRole::CardHighlight).count(), 1);
}

#[test]
fn artwork_requests_name_what_is_about_to_show() {
    let (mut table, deck, a, _) = setup();
    table.take_artwork_requests();
    table.deal_to(deck, a, DealToOptions::default()).unwrap();
    let keys = table.take_artwork_requests();
    assert_eq!(keys.len(), 53, "the back and all 52 faces");
    assert_eq!(keys[0], "backs/royal.svg");
    table
        .add_die(Die::new(8).unwrap(), Vector2::new(800.0, 100.0), None)
        .unwrap();
    table
        .add_die(Die::traditional(), Vector2::new(900.0, 100.0), None)
        .unwrap();
    let keys = table.take_artwork_requests();
    assert_eq!(keys[0], "dice/d8.svg");
    assert_eq!(keys.len(), 7);
    let custom = Die::with_faces([
        DieFace::with_artwork("Sun", 1, "symbols/original/sun.svg"),
        DieFace::with_artwork("Water", 2, "symbols/original/water.svg"),
    ])
    .unwrap();
    table
        .add_die(custom, Vector2::new(1000.0, 100.0), None)
        .unwrap();
    assert_eq!(
        table.take_artwork_requests(),
        vec![
            "dice/numbered.svg",
            "symbols/original/sun.svg",
            "symbols/original/water.svg"
        ]
    );
    let card = table.cards.deck(deck).unwrap().cards()[0];
    assert_eq!(
        table.artwork_keys_for_cards(&[card, card]),
        vec!["backs/royal.svg", "playing/traditional/AS.svg"]
    );
}

#[test]
fn settings_and_bad_arguments_are_checked() {
    let mut table = CardsAndDiceTable::default();
    assert!(table.set_animation_speed(0.0).is_err());
    assert!(table.set_animation_speed(f32::NAN).is_err());
    assert_eq!(table.animation_speed(), 1.0);
    assert!(table.update(-1.0).is_err());
    assert!(table.update(f64::INFINITY).is_err());
    assert!(table
        .add_die(Die::d6(), Vector2::new(f32::NAN, 0.0), None)
        .is_err());
    assert!(table.add_die(Die::d6(), Vector2::ZERO, Some(0.0)).is_err());
    let pile = table.cards.create_pile("p").unwrap();
    assert!(table
        .add_area(pile, RectangleF::new(0.0, 0.0, 0.0, 1.0), CardLayout::Row)
        .is_err());
    assert!(table
        .add_area(
            PileId(99),
            RectangleF::new(0.0, 0.0, 1.0, 1.0),
            CardLayout::Row
        )
        .is_err());
    let area = table
        .add_area(pile, RectangleF::new(0.0, 0.0, 1.0, 1.0), CardLayout::Row)
        .unwrap();
    assert!(table
        .add_area(pile, RectangleF::new(0.0, 0.0, 1.0, 1.0), CardLayout::Row)
        .is_err());
    let a = table.area_mut(area).unwrap();
    assert!(a.set_bounds(RectangleF::new(0.0, 0.0, -1.0, 1.0)).is_err());
    assert!(a.set_card_size(SizeF::new(0.0, 1.0)).is_err());
    a.set_shuffle_seconds_left(f64::NAN);
    assert_eq!(a.shuffle_seconds_left(), 0.0);
    assert!(format!("{table:?}").contains("CardsAndDiceTable"));
}

#[test]
fn the_table_state_round_trips_through_the_public_api() {
    // A developer's own save of a settled table: read the cards, areas, dice, generator and
    // settings; build a fresh table with the same calls; set everything; compare what is drawn.
    let (mut table, deck, a, b) = setup();
    table.selection_mode = CardSelectionMode::Multiple;
    table.set_animation_speed(1.5).unwrap();
    let die = table
        .add_die(Die::traditional(), Vector2::new(800.0, 400.0), Some(90.0))
        .unwrap();
    table.shuffle(draw_pile(&table, deck)).unwrap();
    table
        .deal_round_robin(deck, &[a, b], 2, DealOptions::default())
        .unwrap();
    table.roll();
    table.complete_animations();
    let first = pile_of(&table, a)[0];
    table
        .area_mut(a)
        .unwrap()
        .manual_poses
        .insert(first, CardPose::new(Vector2::new(300.0, 100.0), 12.0));
    table.die_mut(die).unwrap().die.held = true;
    table.complete_animations();

    let saved_world = table.cards.clone();
    let saved_random = table.random.state();
    let saved_areas: Vec<(
        PileId,
        RectangleF,
        CardLayout,
        std::collections::HashMap<CardId, CardPose>,
    )> = table
        .areas()
        .iter()
        .map(|x| (x.pile(), x.bounds(), x.layout, x.manual_poses.clone()))
        .collect();
    let saved_dice: Vec<(Die, Vector2, f32)> = table
        .dice()
        .iter()
        .map(|d| (d.die.clone(), d.center, d.size()))
        .collect();

    let mut restored = CardsAndDiceTable::with_cards(saved_world, None);
    restored.random.set_state(saved_random);
    restored.selection_mode = table.selection_mode;
    restored
        .set_animation_speed(table.animation_speed())
        .unwrap();
    for (pile, bounds, layout, poses) in saved_areas {
        let id = restored.add_area(pile, bounds, layout).unwrap();
        restored.area_mut(id).unwrap().manual_poses = poses;
    }

    for (die, center, size) in saved_dice {
        restored.add_die(die, center, Some(size)).unwrap();
    }

    restored.complete_animations();
    assert_eq!(restored.frame(), table.frame());
    assert_eq!(restored.cards, table.cards);
    let next_a = table.roll();
    let next_b = restored.roll();
    assert_eq!(next_a, next_b, "the generator continues identically");
}

#[test]
fn a_queued_decided_shuffle_takes_that_order_and_holds_the_queue() {
    let mut table = CardsAndDiceTable::new(Some(1));
    let deck = playing(&mut table);
    let draw = draw_pile(&table, deck);
    table
        .add_area(
            draw,
            RectangleF::new(0.0, 0.0, 200.0, 300.0),
            CardLayout::Stack,
        )
        .unwrap();
    let before = table.cards.pile(draw).unwrap().cards().to_vec();
    let order: Vec<usize> = (0..52).rev().collect();
    assert!(table
        .queue_step(QueuedStep::ShuffleToOrder {
            pile: draw,
            order: vec![0, 0]
        })
        .is_err());
    table
        .queue_step(QueuedStep::ShuffleToOrder { pile: draw, order })
        .unwrap();
    table.queue_marker(5).unwrap();
    let state = table.random.state();
    table.update(0.0).unwrap();
    let after = table.cards.pile(draw).unwrap().cards().to_vec();
    assert_eq!(after.first(), before.last());
    assert_eq!(table.random.state(), state);
    assert!(table.area_for_pile(draw).unwrap().is_shuffling());
    table.update(1.0).unwrap();
    assert!(!table.take_events().contains(&TableEvent::StepReached(5)));
    table.update(SHUFFLE_DURATION_SECONDS).unwrap();
    assert!(table.take_events().contains(&TableEvent::StepReached(5)));
}

#[test]
fn place_card_moves_a_card_freely_onto_a_manual_board() {
    let (mut table, deck, a, _) = setup();
    let card = table
        .cards
        .pile(draw_pile(&table, deck))
        .unwrap()
        .peek()
        .unwrap();
    let start = table.card_visual(card).unwrap().position;
    table
        .place_card(
            card,
            a,
            Some(CardPose::new(Vector2::new(330.0, 90.0), -15.0)),
        )
        .unwrap();
    assert_eq!(
        table.card_visual(card).unwrap().position,
        start,
        "it glides from where it was"
    );
    table.complete_animations();
    let v = *table.card_visual(card).unwrap();
    assert_eq!((v.position, v.angle), (Vector2::new(330.0, 90.0), -15.0));
    let row_pile = table.cards.create_pile("Row").unwrap();
    let row = table
        .add_area(
            row_pile,
            RectangleF::new(0.0, 400.0, 600.0, 200.0),
            CardLayout::Row,
        )
        .unwrap();
    assert!(table
        .place_card(card, row, Some(CardPose::at(1.0, 1.0)))
        .is_err());
    table.place_card(card, row, None).unwrap();
    assert_eq!(table.cards.card(card).unwrap().pile(), Some(row_pile));
}

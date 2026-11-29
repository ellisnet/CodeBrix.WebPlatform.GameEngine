//! Host tests from an independent review of the table (each named for what it proves), and the
//! tests of the fixes made for it: determinism of a game that reacts to events, reduced motion,
//! deals against drags and the game's own moves, bounded lists, hit testing as drawn, and a
//! developer's own save of a table mid-deal and mid-roll through the public API only.

use super::*;
use crate::cards::{BuiltInDecks, PlayingCardsOptions};
use std::collections::HashSet;

struct Setup {
    t: CardsAndDiceTable,
    deck: DeckId,
    draw: PileId,
    hands: Vec<AreaId>,
    hand_piles: Vec<PileId>,
    discard_area: AreaId,
}

fn setup(seed: u64) -> Setup {
    let mut t = CardsAndDiceTable::new(Some(seed));
    let deck = BuiltInDecks::playing_cards(
        &mut t.cards,
        PlayingCardsOptions {
            seed: Some(seed ^ 0x55),
            ..Default::default()
        },
    )
    .unwrap();
    let draw = t.cards.deck(deck).unwrap().draw_pile();
    let discard = t.cards.deck(deck).unwrap().discard_pile();
    t.add_area(
        draw,
        RectangleF::new(0.0, 0.0, 200.0, 300.0),
        CardLayout::Stack,
    )
    .unwrap();
    let discard_area = t
        .add_area(
            discard,
            RectangleF::new(0.0, 400.0, 200.0, 300.0),
            CardLayout::Stack,
        )
        .unwrap();
    let mut hands = Vec::new();
    let mut hand_piles = Vec::new();
    for (i, layout) in [CardLayout::Fan, CardLayout::Row, CardLayout::Manual]
        .into_iter()
        .enumerate()
    {
        let p = t.cards.create_pile(format!("Hand {i}")).unwrap();
        hand_piles.push(p);
        hands.push(
            t.add_area(
                p,
                RectangleF::new(300.0 + 400.0 * i as f32, 0.0, 380.0, 300.0),
                layout,
            )
            .unwrap(),
        );
    }

    t.add_die(Die::d6(), Vector2::new(100.0, 800.0), None)
        .unwrap();
    t.add_die(Die::traditional(), Vector2::new(250.0, 800.0), None)
        .unwrap();
    t.add_die(Die::new(20).unwrap(), Vector2::new(400.0, 800.0), None)
        .unwrap();
    t.add_die(Die::percentile_tens(), Vector2::new(550.0, 800.0), None)
        .unwrap();
    Setup {
        t,
        deck,
        draw,
        hands,
        hand_piles,
        discard_area,
    }
}

type Snapshot = (Vec<Vec<CardId>>, Vec<Option<usize>>, u64, u64, Vec<bool>);

fn snapshot(s: &Setup) -> Snapshot {
    let piles = s.t.cards.piles().map(|p| p.cards().to_vec()).collect();
    let dice = s.t.dice().iter().map(|d| d.die.result_index()).collect();
    let faces = s.t.cards.cards().iter().map(|c| c.face_up).collect();
    (
        piles,
        dice,
        s.t.random.state(),
        s.t.cards.deck(s.deck).unwrap().random.state(),
        faces,
    )
}

fn script(s: &mut Setup) {
    let hands = s.hands.clone();
    s.t.queue_shuffle(s.draw).unwrap();
    s.t.deal_round_robin(s.deck, &hands, 3, DealOptions::default())
        .unwrap();
    s.t.queue_roll().unwrap();
    s.t.queue_wait(0.37).unwrap();
    s.t.deal_to(
        s.deck,
        hands[2],
        DealToOptions {
            pose: Some(CardPose::at(900.0, 100.0)),
            ..Default::default()
        },
    )
    .unwrap();
    s.t.queue_marker(7).unwrap();
    s.t.queue_step(QueuedStep::Gather {
        target: s.discard_area,
        sources: vec![s.hand_piles[0]],
        face_up: Some(false),
    })
    .unwrap();
    s.t.queue_shuffle(s.draw).unwrap();
    s.t.deal_round_robin(s.deck, &hands[..2], 2, DealOptions::default())
        .unwrap();
    s.t.queue_roll().unwrap();
    s.t.queue_step(QueuedStep::GatherDeck { deck: s.deck })
        .unwrap();
    s.t.queue_shuffle(s.draw).unwrap();
    s.t.deal_round_robin(s.deck, &hands, 1, DealOptions::default())
        .unwrap();
    s.t.queue_roll().unwrap();
}

/// A random frame step: zero, tiny, a frame, or seconds.
fn frame_step(r: &mut SeededRandom) -> f64 {
    match r.next_below(4) {
        0 => 0.0,
        1 => r.next_f64() * 0.002,
        2 => r.next_f64() * 0.1,
        _ => r.next_f64() * 4.0,
    }
}

#[test]
fn a_queue_only_script_replays_at_any_speed_step_and_with_reduced_motion() {
    let mut reference = None;
    for case in 0..40u64 {
        let mut s = setup(42);
        let speed = [0.25f32, 1.0, 3.7, 50.0][(case % 4) as usize];
        s.t.set_animation_speed(speed).unwrap();
        s.t.reduced_motion = case % 5 == 0;
        // Half the cases watch only (no hold), half drain with the hold on.
        s.t.hold_steps_until_events_taken = case % 2 == 0;
        script(&mut s);
        let mut r = SeededRandom::new(case * 31 + 1);
        let mut settled = false;
        for _ in 0..200_000 {
            s.t.update(frame_step(&mut r)).unwrap();
            let _ = s.t.frame();
            s.t.take_events();
            if !s.t.is_animating() {
                settled = true;
                break;
            }
        }

        assert!(settled, "case {case} never settled");
        let snap = snapshot(&s);
        match &reference {
            None => reference = Some(snap),
            Some(r) => assert_eq!(&snap, r, "case {case} speed {speed}"),
        }
    }
}

/// Review finding 2: a game that REACTS to an event (rolls the d20 on its first `CardDealt`) got
/// different dice with 1/60 s steps, 2 s steps or reduced motion, because the queued roll had
/// already run when the game saw the event. The event hold makes it land at the same point.
#[test]
fn a_game_reacting_to_events_gets_the_same_dice_at_any_frame_step() {
    let run = |step: f64, reduced: bool| {
        let mut s = setup(9);
        s.t.reduced_motion = reduced;
        let hands = s.hands.clone();
        s.t.deal_round_robin(s.deck, &hands[..1], 1, DealOptions::default())
            .unwrap();
        s.t.queue_roll().unwrap();
        let mut reacted = false;
        for _ in 0..100_000 {
            s.t.update(step).unwrap();
            for e in s.t.take_events() {
                if let TableEvent::CardDealt { .. } = e {
                    if !reacted {
                        reacted = true;
                        let d20 = s.t.dice()[2].id();
                        s.t.roll_die(d20).unwrap();
                    }
                }
            }

            if !s.t.is_animating() {
                break;
            }
        }

        snapshot(&s).1
    };
    let fine = run(1.0 / 60.0, false);
    assert_eq!(fine, run(2.0, false), "1/60 s steps vs 2 s steps");
    assert_eq!(fine, run(1.0 / 60.0, true), "normal vs reduced motion");
}

/// A game whose every reaction draws from the generators (rolls, shuffles and deals in answer
/// to dealt cards, markers and rolls), run at random frame steps from 0 to seconds, at several
/// speeds and with reduced motion: identical piles, faces, dice and generator states.
#[test]
fn a_reacting_game_replays_identically_at_random_steps_speeds_and_reduced_motion() {
    let play = |case: u64| -> Snapshot {
        let mut s = setup(77);
        s.t.set_animation_speed([0.3f32, 1.0, 2.0, 9.0][(case % 4) as usize])
            .unwrap();
        s.t.reduced_motion = case.is_multiple_of(3);
        script(&mut s);
        let mut r = SeededRandom::new(case * 7919 + 3);
        let hands = s.hands.clone();
        let (mut dealt, mut reactions) = (0u32, 0u32);
        for _ in 0..400_000 {
            s.t.update(frame_step(&mut r)).unwrap();
            for e in s.t.take_events() {
                if reactions >= 40 {
                    continue;
                }

                match e {
                    TableEvent::CardDealt { .. } => {
                        dealt += 1;
                        reactions += 1;
                        if dealt % 3 == 0 {
                            let d = s.t.dice()[(dealt as usize / 3) % 4].id();
                            s.t.roll_die(d).unwrap();
                        }
                        if dealt % 5 == 0 {
                            let _ = s.t.shuffle(s.hand_piles[1]);
                        }
                    }
                    TableEvent::StepReached(_) => {
                        reactions += 1;
                        s.t.roll();
                        s.t.deal_round_robin(s.deck, &hands[1..], 1, DealOptions::default())
                            .unwrap();
                    }
                    TableEvent::DiceRolled(_) => {
                        reactions += 1;
                        if reactions % 4 == 0 {
                            s.t.queue_marker(reactions).unwrap();
                        }
                    }
                    _ => {}
                }
            }

            if !s.t.is_animating() {
                return snapshot(&s);
            }
        }

        panic!("case {case} never settled");
    };
    let reference = play(0);
    for case in 1..24 {
        assert_eq!(play(case), reference, "case {case}");
    }
}

/// Review finding 3: `shuffle; update(0.5); shuffle; roll` drew different numbers with reduced
/// motion (there was no riffle, so the second shuffle was not refused). Now a shuffle is never
/// refused: the calls alone decide what is drawn.
#[test]
fn reduced_motion_does_not_change_what_the_generator_draws() {
    let run = |reduced: bool| {
        let mut s = setup(3);
        s.t.reduced_motion = reduced;
        s.t.shuffle(s.draw).unwrap();
        s.t.update(0.5).unwrap();
        assert!(s.t.shuffle(s.draw).unwrap().is_some());
        s.t.roll();
        s.t.complete_animations();
        snapshot(&s)
    };
    assert_eq!(run(false), run(true));
}

fn check_invariants(t: &CardsAndDiceTable, total: usize, ctx: &str) {
    let mut seen = HashSet::new();
    for p in t.cards.piles() {
        for &c in p.cards() {
            assert!(seen.insert(c), "{ctx}: card {c:?} listed twice");
            assert_eq!(
                t.cards.card(c).unwrap().pile(),
                Some(p.id()),
                "{ctx}: back-link"
            );
        }
    }

    assert_eq!(t.cards.cards().len(), total, "{ctx}: card count");
    let deck_cards: usize = t.cards.decks().iter().map(|d| d.cards().len()).sum();
    assert_eq!(deck_cards, total);
    if let (Some(f), Some(d)) = (t.in_flight(), t.dragged_card()) {
        assert_ne!(f.card, d, "{ctx}: a card both in flight and dragged");
    }
}

#[test]
fn random_long_sequences_conserve_cards_and_never_drag_a_flying_card() {
    for seed in 0..60u64 {
        let mut s = setup(seed);
        let total = s.t.cards.cards().len();
        let mut r = SeededRandom::new(seed + 1000);
        for step in 0..400 {
            let op = r.next_below(22);
            let card = CardId(r.next_below(total) as u32);
            let all_piles: Vec<PileId> = s.t.cards.piles().map(|p| p.id()).collect();
            let pile = all_piles[r.next_below(all_piles.len())];
            let areas: Vec<AreaId> = s.t.areas().iter().map(|a| a.id()).collect();
            let area = (!areas.is_empty()).then(|| areas[r.next_below(areas.len())]);
            let p = Vector2::new(r.next_f64() as f32 * 1500.0, r.next_f64() as f32 * 900.0);
            let ctx = format!("seed {seed} step {step} op {op}");
            match op {
                0 => {
                    let _ = s.t.cards.draw(pile);
                }
                1 => {
                    let _ = s.t.cards.add_to_pile(card, pile, r.next_below(2) == 0);
                }
                2 => {
                    let _ = s.t.shuffle(pile);
                }
                3 => {
                    if let Some(a) = area {
                        let _ = s.t.gather(a, &[pile], Some(r.next_below(2) == 0));
                    }
                }
                4 => {
                    let live: Vec<AreaId> = s
                        .hands
                        .iter()
                        .copied()
                        .filter(|h| s.t.area(*h).is_some())
                        .collect();
                    if !live.is_empty() {
                        let _ = s.t.deal_round_robin(
                            s.deck,
                            &live,
                            r.next_below(4),
                            DealOptions::default(),
                        );
                    }
                }
                5 => {
                    if let Some(a) = area {
                        let _ = s.t.deal_to(s.deck, a, DealToOptions::default());
                    }
                }
                6 => s.t.cancel_deals(),
                7 => s.t.cancel_steps(),
                8 => {
                    let _ = s.t.cards.reset_deck(s.deck, r.next_below(2) == 0);
                }
                9 => {
                    let _ = s.t.gather_deck(s.deck);
                }
                10 => {
                    s.t.pointer_press(p);
                }
                11 => {
                    s.t.pointer_move(p);
                }
                12 => {
                    s.t.pointer_release(p);
                }
                13 => {
                    if let Some(a) = area {
                        let _ = s.t.try_drop(card, a);
                    }
                }
                14 => {
                    if let Some(a) = area {
                        let _ = s.t.place_card(card, a, None);
                    }
                }
                15 | 16 => {
                    let _ =
                        s.t.update(r.next_f64() * [0.0, 0.01, 0.3, 5.0][r.next_below(4)]);
                    if r.next_below(3) > 0 {
                        s.t.take_events();
                    }
                }
                17 => {
                    let _ = s.t.frame();
                }
                18 => {
                    // Grab the deck's top card while deals may be queued.
                    if let Some(top) = s.t.cards.pile(s.draw).and_then(|p| p.peek()) {
                        if let Some(v) = s.t.card_visual(top) {
                            let at = v.position;
                            s.t.pointer_press(at);
                            s.t.pointer_move(at + Vector2::new(30.0, 0.0));
                        }
                    }
                }
                19 => {
                    if r.next_below(10) == 0 {
                        s.t.clear();
                    }
                }
                20 => s.t.reduced_motion = !s.t.reduced_motion,
                _ => {
                    let _ = s.t.queue_step(QueuedStep::Flip {
                        card,
                        face_up: None,
                    });
                    let _ = s.t.queue_shuffle(pile);
                }
            }

            check_invariants(&s.t, total, &ctx);
            // A frame never draws one card's artwork twice.
            let frame = s.t.frame();
            let mut drawn = HashSet::new();
            for i in frame
                .items
                .iter()
                .filter(|i| matches!(i.role, DrawRole::CardFace | DrawRole::CardBack))
            {
                if !s.t.areas().iter().any(TableArea::is_shuffling) {
                    assert!(drawn.insert(i.source), "{ctx}: {:?} drawn twice", i.source);
                }
            }
        }

        s.t.complete_animations();
        check_invariants(&s.t, total, "end");
    }
}

/// Review finding 4: the user drags the deck's top card while a deal is queued. The deal used to
/// launch that card without ending the drag, draw it twice, and the drop then cancelled the whole
/// deal.
#[test]
fn dragging_the_deck_top_during_a_deal_neither_doubles_the_card_nor_cancels_the_deal() {
    let mut s = setup(1);
    let hands = s.hands.clone();
    let top = s.t.cards.pile(s.draw).unwrap().peek().unwrap();
    let at = s.t.card_visual(top).unwrap().position;
    assert!(s.t.pointer_press(at));
    s.t.pointer_move(at + Vector2::new(30.0, 0.0));
    assert!(s.t.is_dragging());
    let seq =
        s.t.deal_round_robin(s.deck, &hands[..2], 5, DealOptions::default())
            .unwrap();
    s.t.update(0.05).unwrap();
    assert_eq!(
        s.t.in_flight().map(|f| f.card),
        Some(top),
        "the deal took the top card"
    );
    assert_eq!(s.t.dragged_card(), None, "and the drag ended");
    let frame = s.t.frame();
    let faces = frame
        .items
        .iter()
        .filter(|i| {
            matches!(i.role, DrawRole::CardBack | DrawRole::CardFace)
                && i.source == DrawSource::Card(top)
        })
        .count();
    assert_eq!(faces, 1, "drawn once");
    let discard = s.t.area(s.discard_area).unwrap().bounds().center();
    s.t.pointer_move(discard);
    s.t.pointer_release(discard);
    for _ in 0..1200 {
        s.t.update(1.0 / 60.0).unwrap();
        s.t.take_events();
    }

    let sq = s.t.deal_sequence(seq).unwrap();
    assert!(!sq.is_canceled());
    assert_eq!(sq.cards().len(), 10);
}

/// Review finding 5: the game takes a card back mid-flight (`reset_deck`: every card face down in
/// the draw pile); cancelling the deals then turned it face up in the draw pile.
#[test]
fn a_cancelled_flight_leaves_the_games_own_change_alone() {
    let mut s = setup(2);
    let hands = s.hands.clone();
    s.t.deal_to(s.deck, hands[0], DealToOptions::default())
        .unwrap();
    s.t.update(0.1).unwrap();
    let f = s.t.in_flight().expect("in flight").card;
    s.t.cards.reset_deck(s.deck, false).unwrap();
    s.t.update(0.1).unwrap();
    assert!(s.t.in_flight().is_none());
    let c = s.t.cards.card(f).unwrap();
    assert_eq!(c.pile(), Some(s.draw));
    assert!(!c.face_up, "the game's reset wins");
}

/// Review finding 5: while ANY area shuffled, the queue (and so the stale-flight check) did not run.
#[test]
fn a_stale_flight_ends_at_the_next_update_even_while_another_pile_shuffles() {
    let mut s = setup(2);
    let hands = s.hands.clone();
    let p = s.hand_piles[1];
    for _ in 0..3 {
        let c = s.t.cards.draw(s.draw).unwrap().unwrap();
        s.t.cards.add_to_pile(c, p, false).unwrap();
    }

    s.t.deal_to(s.deck, hands[0], DealToOptions::default())
        .unwrap();
    s.t.update(0.1).unwrap();
    let f = s.t.in_flight().unwrap().card;
    s.t.shuffle(p).unwrap();
    s.t.cards.add_to_pile(f, s.hand_piles[2], false).unwrap();
    s.t.update(1.0 / 60.0).unwrap();
    assert!(s.t.in_flight().is_none());
}

/// Review finding 7: a huge round-robin count queued a step per card asked for (6 million for a
/// 52-card deck).
#[test]
fn a_round_robin_queues_no_more_cards_than_the_draw_pile_holds() {
    let mut s = setup(7);
    let hands = s.hands.clone();
    let seq =
        s.t.deal_round_robin(s.deck, &hands, 2_000_000, DealOptions::default())
            .unwrap();
    assert_eq!(s.t.queued_steps().count(), 52);
    assert_eq!(s.t.deal_sequence(seq).unwrap().requested(), 6_000_000);
    s.t.complete_animations();
    assert!(s.t.deal_sequence(seq).unwrap().is_complete());
    assert_eq!(s.t.cards.pile(s.draw).unwrap().count(), 0);
    let counts: Vec<usize> = s
        .hand_piles
        .iter()
        .map(|&p| s.t.cards.pile(p).unwrap().count())
        .collect();
    assert_eq!(counts, vec![18, 17, 17], "round robin order kept");
    let huge =
        s.t.deal_round_robin(s.deck, &hands, usize::MAX, DealOptions::default());
    assert!(
        huge.is_ok(),
        "an overflowing count is the whole pile, not an error"
    );
}

/// Review finding 7: finished deals were kept for ever.
#[test]
fn finished_deals_are_forgotten_beyond_a_bound_and_the_event_list_is_bounded() {
    let mut s = setup(4);
    let hands = s.hands.clone();
    let mut ids = Vec::new();
    for _ in 0..(MAX_FINISHED_DEAL_SEQUENCES + 30) {
        ids.push(
            s.t.deal_to(s.deck, hands[0], DealToOptions::default())
                .unwrap(),
        );
        s.t.complete_animations();
        s.t.cards.reset_deck(s.deck, false).unwrap();
        s.t.complete_animations();
        s.t.take_events();
    }

    assert_eq!(s.t.deal_sequences().len(), MAX_FINISHED_DEAL_SEQUENCES);
    assert!(
        s.t.deal_sequence(ids[0]).is_none(),
        "the oldest finished deal is forgotten"
    );
    assert!(s
        .t
        .deal_sequence(*ids.last().unwrap())
        .unwrap()
        .is_complete());
    // Events nobody takes stay bounded.
    for _ in 0..(MAX_PENDING_EVENTS + 10) {
        s.t.roll();
    }

    assert_eq!(s.t.pending_events().len(), MAX_PENDING_EVENTS);
    assert!(s.t.events_dropped() >= 10);
}

/// The hold: a watching game turns it off; a game that never drains stalls the queue (and the
/// table says so).
#[test]
fn the_event_hold_waits_for_take_events_and_can_be_turned_off() {
    let mut s = setup(5);
    let hands = s.hands.clone();
    s.t.deal_round_robin(s.deck, &hands[..1], 3, DealOptions::default())
        .unwrap();
    for _ in 0..600 {
        s.t.update(1.0 / 60.0).unwrap();
    }

    assert!(s.t.is_holding_for_events(), "stalled after the first card");
    assert_eq!(s.t.cards.pile(s.hand_piles[0]).unwrap().count(), 1);
    s.t.take_events();
    assert!(!s.t.is_holding_for_events());
    s.t.hold_steps_until_events_taken = false;
    for _ in 0..600 {
        s.t.update(1.0 / 60.0).unwrap();
    }

    assert_eq!(s.t.cards.pile(s.hand_piles[0]).unwrap().count(), 3);
}

fn drawn_card_at(frame: &TableFrame, p: Vector2) -> Option<CardId> {
    frame
        .items
        .iter()
        .rev()
        .find(|i| matches!(i.role, DrawRole::CardFace | DrawRole::CardBack) && inside(i, p))
        .map(|i| match i.source {
            DrawSource::Card(c) => c,
            _ => unreachable!(),
        })
}

fn inside(item: &TableDrawItem, p: Vector2) -> bool {
    let d = p - item.center;
    let a = -(item.rotation_degrees as f64).to_radians();
    let (x, y) = (
        d.x as f64 * a.cos() - d.y as f64 * a.sin(),
        d.x as f64 * a.sin() + d.y as f64 * a.cos(),
    );
    x.abs() <= item.size.width as f64 / 2.0 && y.abs() <= item.size.height as f64 / 2.0
}

/// Review finding 10: a selected card being dragged was hit-tested with its lift, a flipping card
/// at its full width. `card_at` must name the card whose artwork is drawn on top at the point.
#[test]
fn hit_testing_matches_what_is_drawn_with_drags_flips_selection_and_rotation() {
    for drag in [false, true] {
        let mut mismatches = Vec::new();
        for seed in 0..30u64 {
            let mut s = setup(seed);
            let hands = s.hands.clone();
            s.t.deal_round_robin(s.deck, &hands, 6, DealOptions::default())
                .unwrap();
            s.t.complete_animations();
            let mut r = SeededRandom::new(seed);
            for &c in
                s.t.cards
                    .pile(s.hand_piles[0])
                    .unwrap()
                    .cards()
                    .to_vec()
                    .iter()
                    .take(3)
            {
                s.t.cards.card_mut(c).unwrap().selected = true;
            }

            let row = s.t.cards.pile(s.hand_piles[1]).unwrap().cards().to_vec();
            s.t.rotate(row[1], 37.0).unwrap();
            s.t.flip(row[2], None).unwrap();
            s.t.update(0.05).unwrap();
            if drag {
                let sel = s.t.cards.pile(s.hand_piles[0]).unwrap().cards()[0];
                let at = s.t.card_visual(sel).unwrap().position - Vector2::new(0.0, SELECTED_LIFT);
                s.t.pointer_press(at);
                s.t.pointer_move(at + Vector2::new(40.0, 25.0));
            }

            for _ in 0..4000 {
                let p = Vector2::new(r.next_f64() as f32 * 1500.0, r.next_f64() as f32 * 400.0);
                let frame = s.t.frame();
                let drawn = drawn_card_at(&frame, p);
                let hit = s.t.card_at(p);
                if drawn != hit {
                    mismatches.push((seed, p, drawn, hit));
                }
            }
        }

        assert!(
            mismatches.is_empty(),
            "drag {drag}: {} mismatches, e.g. {:?}",
            mismatches.len(),
            &mismatches[..mismatches.len().min(5)]
        );
    }
}

#[test]
fn the_card_in_flight_covers_what_is_under_it_and_is_not_hit() {
    let mut s = setup(11);
    let hands = s.hands.clone();
    s.t.deal_to(s.deck, hands[0], DealToOptions::default())
        .unwrap();
    s.t.update(0.2).unwrap();
    let flight = s.t.in_flight().unwrap().card;
    let frame = s.t.frame();
    let item = frame
        .items
        .iter()
        .rev()
        .find(|i| i.source == DrawSource::Card(flight) && i.artwork_key().is_some())
        .unwrap();
    assert_eq!(drawn_card_at(&frame, item.center), Some(flight));
    assert_eq!(s.t.card_at(item.center), None);
}

/// Labels are owned text now (a label chosen at run time).
#[test]
fn the_held_label_takes_text_chosen_at_run_time() {
    let mut s = setup(12);
    let d = s.t.dice()[0].id();
    s.t.die_mut(d).unwrap().die.held = true;
    s.t.style.held_label = format!("HALTEN {}", 1);
    let frame = s.t.frame();
    let label = frame.with_role(DrawRole::HeldLabel).next().unwrap();
    assert!(matches!(&label.content, DrawContent::Label { text, .. } if text == "HALTEN 1"));
}

// ----- a developer's own save, mid-deal and mid-roll -----

/// The test's OWN plain save of a table: numbers, ids and plain values only, read through the
/// public API. (The decks are the game's data: the restore builds them with the same calls.)
#[derive(Debug, Clone)]
struct PlainSave {
    piles: Vec<(PileId, Vec<CardId>)>,
    cards: Vec<(CardId, bool, f32, bool)>,
    deck_random: Vec<u64>,
    random: u64,
    speed: f32,
    reduced: bool,
    hold: bool,
    holding: bool,
    next_area: AreaId,
    areas: Vec<PlainArea>,
    next_die: DieId,
    dice: Vec<(DieId, Die, Vector2, f32, f64)>,
    visuals: Vec<(CardId, CardVisual)>,
    steps: Vec<QueuedStep>,
    flight: Option<FlightInfo>,
    wait: Option<StepWait>,
    pause: f64,
    next_sequence: DealSequenceId,
    sequences: Vec<(DealSequenceId, usize, usize, Vec<CardId>, bool)>,
    completion_pending: bool,
    drag: Option<DragInfo>,
    pointer: Option<Vector2>,
}

#[derive(Debug, Clone)]
struct PlainArea {
    id: AreaId,
    pile: PileId,
    bounds: RectangleF,
    layout: CardLayout,
    card_size: SizeF,
    poses: Vec<(CardId, CardPose)>,
    shuffle_left: f64,
}

fn save(t: &CardsAndDiceTable) -> PlainSave {
    PlainSave {
        piles: t
            .cards
            .piles()
            .map(|p| (p.id(), p.cards().to_vec()))
            .collect(),
        cards: t
            .cards
            .cards()
            .iter()
            .map(|c| (c.id(), c.face_up, c.rotation, c.selected))
            .collect(),
        deck_random: t.cards.decks().iter().map(|d| d.random.state()).collect(),
        random: t.random.state(),
        speed: t.animation_speed(),
        reduced: t.reduced_motion,
        hold: t.hold_steps_until_events_taken,
        holding: t.is_holding_for_events(),
        next_area: t.next_area_id(),
        areas: t
            .areas()
            .iter()
            .map(|a| PlainArea {
                id: a.id(),
                pile: a.pile(),
                bounds: a.bounds(),
                layout: a.layout,
                card_size: a.card_size(),
                poses: a.manual_poses.iter().map(|(k, v)| (*k, *v)).collect(),
                shuffle_left: a.shuffle_seconds_left(),
            })
            .collect(),
        next_die: t.next_die_id(),
        dice: t
            .dice()
            .iter()
            .map(|d| {
                (
                    d.id(),
                    d.die.clone(),
                    d.center,
                    d.size(),
                    d.roll_seconds_left(),
                )
            })
            .collect(),
        visuals: t
            .cards
            .cards()
            .iter()
            .filter_map(|c| t.card_visual(c.id()).map(|v| (c.id(), *v)))
            .collect(),
        steps: t.queued_steps().cloned().collect(),
        flight: t.in_flight(),
        wait: t.step_wait().cloned(),
        pause: t.step_pause_seconds(),
        next_sequence: t.next_deal_sequence_id(),
        sequences: t
            .deal_sequences()
            .iter()
            .map(|s| {
                (
                    s.id(),
                    s.requested(),
                    s.remaining(),
                    s.cards().to_vec(),
                    s.is_canceled(),
                )
            })
            .collect(),
        completion_pending: t.is_completion_pending(),
        drag: t.drag_info(),
        pointer: t.pointer_position(),
    }
}

/// The game's own set-up of its decks (the same calls as the saved game's).
fn new_world(seed: u64) -> CardWorld {
    let mut world = CardWorld::new();
    BuiltInDecks::playing_cards(
        &mut world,
        PlayingCardsOptions {
            seed: Some(seed ^ 0x55),
            ..Default::default()
        },
    )
    .unwrap();
    for i in 0..3 {
        world.create_pile(format!("Hand {i}")).unwrap();
    }

    world
}

fn restore(save: &PlainSave, seed: u64) -> CardsAndDiceTable {
    let mut t = CardsAndDiceTable::with_cards(new_world(seed), None);
    for (pile, cards) in &save.piles {
        t.cards.set_pile_contents(*pile, cards).unwrap();
    }

    for &(card, face_up, rotation, selected) in &save.cards {
        let c = t.cards.card_mut(card).unwrap();
        c.face_up = face_up;
        c.rotation = rotation;
        c.selected = selected;
    }

    for (i, &state) in save.deck_random.iter().enumerate() {
        t.cards
            .deck_mut(DeckId(i as u32))
            .unwrap()
            .random
            .set_state(state);
    }

    t.random.set_state(save.random);
    t.set_animation_speed(save.speed).unwrap();
    t.reduced_motion = save.reduced;
    t.hold_steps_until_events_taken = save.hold;
    for a in &save.areas {
        t.set_next_area_id(a.id).unwrap();
        let id = t.add_area(a.pile, a.bounds, a.layout).unwrap();
        assert_eq!(id, a.id);
        let area = t.area_mut(id).unwrap();
        area.set_card_size(a.card_size).unwrap();
        area.manual_poses = a.poses.iter().copied().collect();
        area.set_shuffle_seconds_left(a.shuffle_left);
    }

    t.set_next_area_id(save.next_area).unwrap();
    for (id, die, center, size, left) in &save.dice {
        t.set_next_die_id(*id).unwrap();
        let d = t.add_die(die.clone(), *center, Some(*size)).unwrap();
        t.die_mut(d).unwrap().set_roll_seconds_left(*left);
    }

    t.set_next_die_id(save.next_die).unwrap();
    t.frame(); // the visuals exist for every card shown
    for (card, v) in &save.visuals {
        *t.card_visual_mut(*card).unwrap() = *v;
    }

    t.set_next_deal_sequence_id(save.next_sequence).unwrap();
    t.set_deal_sequences(
        save.sequences
            .iter()
            .map(|(id, req, rem, cards, canceled)| {
                DealSequence::from_parts(*id, *req, *rem, cards.clone(), *canceled)
            })
            .collect(),
    )
    .unwrap();
    t.set_queued_steps(save.steps.clone()).unwrap();
    t.set_in_flight(save.flight).unwrap();
    t.set_step_wait(save.wait.clone()).unwrap();
    t.set_step_pause_seconds(save.pause);
    t.set_completion_pending(save.completion_pending);
    t.set_holding_for_events(save.holding);
    t.set_drag_info(save.drag).unwrap();
    t.set_pointer_position(save.pointer);
    t.take_artwork_requests();
    t
}

#[test]
fn a_table_saved_mid_deal_and_mid_roll_restores_through_the_public_api_and_runs_on_identically() {
    for (seed, save_at) in [(21u64, 37usize), (22, 80), (23, 5), (24, 140)] {
        let mut s = setup(seed);
        s.t.set_animation_speed(1.25).unwrap();
        script(&mut s);
        s.t.roll();
        let mut r = SeededRandom::new(seed);
        let steps: Vec<f64> = (0..4000).map(|_| r.next_f64() * 0.05).collect();
        let mut events = Vec::new();
        for &dt in &steps[..save_at] {
            s.t.update(dt).unwrap();
            events.extend(s.t.take_events());
        }

        // Saved while a card flies (or the queue waits) and dice tumble.
        assert!(s.t.is_animating(), "seed {seed}: saved mid-sequence");
        let saved = save(&s.t);
        let mut restored = restore(&saved, seed);
        assert_eq!(
            restored.frame(),
            s.t.frame(),
            "seed {seed}: the same picture at once"
        );
        for (i, &dt) in steps[save_at..].iter().enumerate() {
            s.t.update(dt).unwrap();
            restored.update(dt).unwrap();
            assert_eq!(
                restored.take_events(),
                s.t.take_events(),
                "seed {seed} step {i}: events"
            );
            assert_eq!(restored.frame(), s.t.frame(), "seed {seed} step {i}: frame");
            assert_eq!(restored.take_sound_requests(), s.t.take_sound_requests());
            if !s.t.is_animating() && !restored.is_animating() {
                break;
            }
        }

        assert!(!s.t.is_animating(), "seed {seed}: the run settled");
        // (The worlds' card data is compared by identity: compare the plain save instead.)
        let (x, y) = (save(&restored), save(&s.t));
        assert_eq!(
            (x.piles, x.cards, x.deck_random),
            (y.piles, y.cards, y.deck_random)
        );
        assert_eq!(restored.random.state(), s.t.random.state());
        assert_eq!(
            restored.roll(),
            s.t.roll(),
            "the generator continues identically"
        );
    }
}

#[test]
fn a_mid_flight_save_really_holds_a_flight_and_rolling_dice() {
    let mut s = setup(30);
    let hands = s.hands.clone();
    s.t.deal_round_robin(s.deck, &hands, 2, DealOptions::default())
        .unwrap();
    s.t.roll();
    s.t.update(0.2).unwrap();
    s.t.take_events();
    let saved = save(&s.t);
    let f = saved.flight.expect("a card in flight");
    assert!(f.elapsed_seconds > 0.0);
    assert!(saved.dice.iter().any(|d| d.4 > 0.0), "dice tumbling");
    assert_eq!(saved.steps.len(), 5);
    let mut restored = restore(&saved, 30);
    for _ in 0..300 {
        s.t.update(1.0 / 60.0).unwrap();
        restored.update(1.0 / 60.0).unwrap();
        assert_eq!(restored.take_events(), s.t.take_events());
        assert_eq!(restored.frame(), s.t.frame());
    }
}

#[test]
fn restore_setters_refuse_what_cannot_be() {
    let mut s = setup(31);
    assert!(
        s.t.set_next_area_id(AreaId(0)).is_err(),
        "ids are never reused"
    );
    assert!(s.t.set_next_die_id(DieId(1)).is_err());
    assert!(s.t.set_next_area_id(AreaId(99)).is_ok());
    let deal = QueuedStep::Deal {
        deck: s.deck,
        destination: s.hands[0],
        pose: None,
        face_up: true,
        animation: DealAnimation::default(),
        sequence: DealSequenceId(5),
    };
    assert!(
        s.t.set_queued_steps(vec![deal.clone()]).is_err(),
        "an unknown deal"
    );
    s.t.set_next_deal_sequence_id(DealSequenceId(6)).unwrap();
    s.t.set_deal_sequences(vec![DealSequence::from_parts(
        DealSequenceId(5),
        1,
        1,
        vec![],
        false,
    )])
    .unwrap();
    assert!(s.t.set_queued_steps(vec![deal]).is_ok());
    assert!(s.t.set_next_deal_sequence_id(DealSequenceId(5)).is_err());
    let card = s.t.cards.pile(s.draw).unwrap().peek().unwrap();
    let flight = FlightInfo {
        card,
        destination: s.hands[0],
        sequence: DealSequenceId(5),
        elapsed_seconds: 0.1,
        face_up: true,
        animation: DealAnimation::default(),
        from: Vector2::ZERO,
        from_angle: 0.0,
    };
    assert!(
        s.t.set_in_flight(Some(flight)).is_err(),
        "not in its destination yet"
    );
    assert!(s
        .t
        .set_step_wait(Some(StepWait::Seconds(f64::NAN)))
        .is_err());
    assert!(s
        .t
        .set_drag_info(Some(DragInfo {
            card: CardId(9999),
            grab: Vector2::ZERO,
            press: Vector2::ZERO,
            moved: false
        }))
        .is_err());
}

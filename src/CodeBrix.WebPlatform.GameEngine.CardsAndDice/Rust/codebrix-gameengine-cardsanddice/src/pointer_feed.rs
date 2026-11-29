//! [`PointerFeed`]: the engine's mouse and touch of one frame turned into the table's pointer
//! calls - browser-free, so it is tested on the host. The attached table (`browser::CardsAndDice`)
//! uses it every update; a game that drives a [`CardsAndDiceTable`] itself may use it too.
//!
//! - The MOUSE: moves, left-button presses and releases go to the table; a right-button press asks
//!   for inspection (and ends a drag); a left button the engine reports CANCELLED
//!   (`MouseEventKind::ButtonCancelled`: the browser cancelled the pointer, or the focus left the
//!   canvas) cancels the press or drag - nothing is dropped and nothing is clicked. Not while the
//!   mouse counts as touch (the engine's `emulate_mouse_as_touch`): then it arrives as a contact.
//! - TOUCH: the first contact that touches down while none is held presses the table; its moves
//!   drag; its lift releases (a drop or a click); a contact the BROWSER CANCELLED (the engine's
//!   pointer cancel: phase [`TouchPhase::Cancelled`]) ends the drag with nothing dropped and no
//!   click. A contact held still for [`PointerFeedOptions::long_press_seconds`] (on the input
//!   clock - real time, not the game's simulated time) asks for inspection instead.
//! - PAUSED frames: nothing reaches the table, a drag is cancelled once when the pause begins, a
//!   held contact that lifts or is cancelled while paused ends with nothing dropped, and a held
//!   contact that is no longer among the active contacts is let go ON EVERY FRAME, paused or not -
//!   so a lift the feed never saw cannot block touch for good.
//! - A contact that lifts in the same frame another one touches down: the lift is handled first,
//!   then the new contact is pressed (it is not lost). A contact that touches down and lifts within
//!   one frame is a press and a release at once (a tap).

use codebrix_gameengine::input::mouse::{MouseButton, MouseEvent, MouseEventKind};
use codebrix_gameengine::input::touch::{TouchPhase, TouchPoint};

use crate::geometry::Vector2;
use crate::table::CardsAndDiceTable;

/// How the feed treats touch.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PointerFeedOptions {
    /// How long a contact must stay down, still, to ask for inspection (seconds on the input
    /// clock). Default 0.5.
    pub long_press_seconds: f64,
    /// How far (in the units the contacts come in: playfield pixels) a contact may move and still
    /// be a long press. Default 10.
    pub long_press_slop: f32,
}

impl Default for PointerFeedOptions {
    fn default() -> PointerFeedOptions {
        PointerFeedOptions {
            long_press_seconds: 0.5,
            long_press_slop: 10.0,
        }
    }
}

/// One frame of input for [`PointerFeed::feed`], in the engine's own types.
#[derive(Debug, Clone, Copy)]
pub struct PointerFrame<'a> {
    /// The input clock's time now (seconds; the engine's `input.now()`: the frame time, which runs
    /// while the game is paused).
    pub now: f64,
    /// Whether the game is paused (or not running): nothing reaches the table.
    pub paused: bool,
    /// Whether the mouse counts as touch (the engine's `emulate_mouse_as_touch`): mouse events are
    /// then ignored here (they arrive as a contact).
    pub mouse_is_touch: bool,
    /// The frame's mouse events, in order.
    pub mouse: &'a [MouseEvent],
    /// The contacts that touched down this frame.
    pub touches_began: &'a [TouchPoint],
    /// The contacts that lifted or were cancelled this frame.
    pub touches_ended: &'a [TouchPoint],
    /// The contacts that are down now.
    pub touches_active: &'a [TouchPoint],
}

/// What one [`PointerFeed::feed`] did.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PointerFeedOutcome {
    /// Inspections asked for by a long press.
    pub long_presses: u32,
    /// Drags cancelled because the game paused.
    pub drags_cancelled_by_pause: u32,
    /// Held contacts let go because they ended unseen, were cancelled, or lifted while paused.
    pub contacts_let_go: u32,
}

/// The contact the feed follows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeldContact {
    /// The browser's pointer id.
    pub id: i64,
    /// Where it touched down (playfield pixels).
    pub start: Vector2,
    /// The input clock's time when it touched down.
    pub since: f64,
    /// Whether it moved beyond the long-press slop.
    pub moved: bool,
    /// Whether it is spent: it asked for inspection, or a pause took its drag. A spent contact
    /// reaches the table no more; its lift only ends it.
    pub spent: bool,
}

/// Turns each frame's mouse and touch into the table's pointer calls. See the
/// [module documentation](self).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PointerFeed {
    /// How touch is treated.
    pub options: PointerFeedOptions,
    held: Option<HeldContact>,
    was_paused: bool,
}

impl PointerFeed {
    /// A feed with these options.
    pub fn new(options: PointerFeedOptions) -> PointerFeed {
        PointerFeed {
            options,
            held: None,
            was_paused: false,
        }
    }

    /// The contact followed now.
    pub fn held(&self) -> Option<HeldContact> {
        self.held
    }

    /// Sets the contact followed (for a developer's own restore).
    pub fn set_held(&mut self, held: Option<HeldContact>) {
        self.held = held;
    }

    /// Hands one frame's input to the table; `to_table` maps a playfield point to table units.
    pub fn feed(
        &mut self,
        table: &mut CardsAndDiceTable,
        frame: PointerFrame<'_>,
        to_table: impl Fn(Vector2) -> Vector2,
    ) -> PointerFeedOutcome {
        let mut out = PointerFeedOutcome::default();
        if frame.paused {
            if !self.was_paused && table.dragged_card().is_some() {
                table.cancel_drag();
                out.drags_cancelled_by_pause += 1;
            }

            if let Some(held) = self.held.as_mut() {
                // A pause took its drag: the contact does nothing more after the pause.
                held.spent = true;
            }
        }

        self.was_paused = frame.paused;
        if !frame.paused && !frame.mouse_is_touch {
            for event in frame.mouse {
                let p = to_table(event.position);
                match event.kind {
                    MouseEventKind::Moved => {
                        table.pointer_move(p);
                    }
                    MouseEventKind::ButtonPressed(MouseButton::Left) => {
                        table.pointer_press(p);
                    }
                    MouseEventKind::ButtonReleased(MouseButton::Left) => {
                        table.pointer_release(p);
                    }
                    MouseEventKind::ButtonCancelled(MouseButton::Left) => {
                        table.cancel_drag();
                    }
                    MouseEventKind::ButtonPressed(MouseButton::Right) => {
                        table.cancel_drag();
                        table.pointer_inspect(p);
                    }
                    _ => {}
                }
            }
        }

        // 1. The held contact's end (a lift, a cancel), before any new contact.
        if let Some(held) = self.held {
            if let Some(t) = frame.touches_ended.iter().find(|t| t.id == held.id) {
                self.finish(table, held, t, frame.paused, &to_table, &mut out);
            }
        }

        // 2. New contacts: the first while none is held is pressed (one that also lifted in this
        //    frame is a tap: pressed and released at once).
        if !frame.paused {
            for t in frame.touches_began {
                if self.held.is_some() {
                    break;
                }

                let held = HeldContact {
                    id: t.id,
                    start: t.position,
                    since: frame.now,
                    moved: false,
                    spent: false,
                };
                self.held = Some(held);
                table.pointer_press(to_table(t.position));
                let active = frame.touches_active.iter().any(|a| a.id == t.id);
                if let Some(end) = frame.touches_ended.iter().find(|e| e.id == t.id) {
                    if !active {
                        self.finish(table, held, end, false, &to_table, &mut out);
                    }
                }
            }
        }

        // 3. A held contact that is gone without an end the feed saw: let go (every frame).
        if let Some(held) = self.held {
            if !frame.touches_active.iter().any(|t| t.id == held.id) {
                if !held.spent {
                    table.cancel_drag();
                }

                self.held = None;
                out.contacts_let_go += 1;
            }
        }

        // 4. The held contact's moves and its long press.
        if !frame.paused {
            if let Some(mut held) = self.held {
                if let Some(t) = frame.touches_active.iter().find(|t| t.id == held.id) {
                    if t.position.distance(held.start) > self.options.long_press_slop {
                        held.moved = true;
                    }

                    if !held.spent && (t.phase == TouchPhase::Moved || t.position != held.start) {
                        table.pointer_move(to_table(t.position));
                    }

                    if !held.moved
                        && !held.spent
                        && frame.now - held.since >= self.options.long_press_seconds
                    {
                        held.spent = true;
                        out.long_presses += 1;
                        table.cancel_drag();
                        table.pointer_inspect(to_table(t.position));
                    }
                }

                self.held = Some(held);
            }
        }

        out
    }

    fn finish(
        &mut self,
        table: &mut CardsAndDiceTable,
        held: HeldContact,
        end: &TouchPoint,
        paused: bool,
        to_table: &impl Fn(Vector2) -> Vector2,
        out: &mut PointerFeedOutcome,
    ) {
        if held.spent || paused || end.phase == TouchPhase::Cancelled {
            if !held.spent {
                table.cancel_drag();
            }

            out.contacts_let_go += 1;
        } else {
            table.pointer_release(to_table(end.position));
        }

        self.held = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::{BuiltInDecks, CardId, PlayingCardsOptions};
    use crate::geometry::RectangleF;
    use crate::table::TableEvent;
    use crate::CardLayout;

    fn table() -> (CardsAndDiceTable, CardId, Vector2) {
        let mut t = CardsAndDiceTable::new(Some(1));
        let deck =
            BuiltInDecks::playing_cards(&mut t.cards, PlayingCardsOptions::default()).unwrap();
        let draw = t.cards.deck(deck).unwrap().draw_pile();
        t.add_area(
            draw,
            RectangleF::new(0.0, 0.0, 200.0, 300.0),
            CardLayout::Stack,
        )
        .unwrap();
        let hand = t.cards.create_pile("Hand").unwrap();
        t.add_area(
            hand,
            RectangleF::new(400.0, 0.0, 400.0, 300.0),
            CardLayout::Row,
        )
        .unwrap();
        let top = t.cards.pile(draw).unwrap().peek().unwrap();
        let at = t.card_visual(top).unwrap().position;
        (t, top, at)
    }

    fn touch(id: i64, at: Vector2, phase: TouchPhase) -> TouchPoint {
        TouchPoint {
            id,
            position: at,
            phase,
            start_position: at,
            start_time: 0.0,
        }
    }

    struct Frame {
        now: f64,
        paused: bool,
        began: Vec<TouchPoint>,
        ended: Vec<TouchPoint>,
        active: Vec<TouchPoint>,
    }

    fn feed(f: &mut PointerFeed, t: &mut CardsAndDiceTable, fr: &Frame) -> PointerFeedOutcome {
        f.feed(
            t,
            PointerFrame {
                now: fr.now,
                paused: fr.paused,
                mouse_is_touch: false,
                mouse: &[],
                touches_began: &fr.began,
                touches_ended: &fr.ended,
                touches_active: &fr.active,
            },
            |p| p,
        )
    }

    fn quiet(now: f64, paused: bool, active: Vec<TouchPoint>) -> Frame {
        Frame {
            now,
            paused,
            began: vec![],
            ended: vec![],
            active,
        }
    }

    /// Review finding 1: a finger that lifts while the game is paused must not leave a contact
    /// "held" for ever (browser pointer ids are not reused, so every later touch was ignored).
    #[test]
    fn a_lift_during_a_pause_does_not_block_touch_for_good() {
        let (mut t, top, at) = table();
        let mut f = PointerFeed::default();
        let down = touch(1, at, TouchPhase::Began);
        feed(
            &mut f,
            &mut t,
            &Frame {
                now: 0.0,
                paused: false,
                began: vec![down],
                ended: vec![],
                active: vec![down],
            },
        );
        assert_eq!(t.dragged_card(), Some(top));
        // The game pauses; the finger lifts during the paused frame (its end is seen then only).
        let out = feed(
            &mut f,
            &mut t,
            &Frame {
                now: 0.1,
                paused: true,
                began: vec![],
                ended: vec![touch(1, at, TouchPhase::Ended)],
                active: vec![],
            },
        );
        assert_eq!(out.drags_cancelled_by_pause, 1);
        assert!(
            f.held().is_none(),
            "the lift seen while paused ends the contact"
        );
        assert_eq!(t.dragged_card(), None);
        feed(&mut f, &mut t, &quiet(0.2, false, vec![]));
        // A new touch works again.
        let again = touch(2, at, TouchPhase::Began);
        feed(
            &mut f,
            &mut t,
            &Frame {
                now: 0.3,
                paused: false,
                began: vec![again],
                ended: vec![],
                active: vec![again],
            },
        );
        assert_eq!(f.held().map(|h| h.id), Some(2));
        assert_eq!(t.dragged_card(), Some(top));
    }

    #[test]
    fn a_contact_that_vanished_unseen_is_let_go_on_the_next_frame_paused_or_not() {
        for paused in [false, true] {
            let (mut t, _, at) = table();
            let mut f = PointerFeed::default();
            let down = touch(1, at, TouchPhase::Began);
            feed(
                &mut f,
                &mut t,
                &Frame {
                    now: 0.0,
                    paused: false,
                    began: vec![down],
                    ended: vec![],
                    active: vec![down],
                },
            );
            // Its end fell in a frame the feed never saw: it is simply no longer active.
            let out = feed(&mut f, &mut t, &quiet(0.5, paused, vec![]));
            assert!(f.held().is_none(), "paused {paused}");
            assert_eq!(out.contacts_let_go, 1);
            assert_eq!(t.dragged_card(), None);
        }
    }

    #[test]
    fn a_cancelled_contact_drops_nothing_and_clicks_nothing() {
        let (mut t, top, at) = table();
        let mut f = PointerFeed::default();
        let down = touch(1, at, TouchPhase::Began);
        feed(
            &mut f,
            &mut t,
            &Frame {
                now: 0.0,
                paused: false,
                began: vec![down],
                ended: vec![],
                active: vec![down],
            },
        );
        let over_hand = Vector2::new(600.0, 150.0);
        let moved = touch(1, over_hand, TouchPhase::Moved);
        feed(
            &mut f,
            &mut t,
            &Frame {
                now: 0.05,
                paused: false,
                began: vec![],
                ended: vec![],
                active: vec![moved],
            },
        );
        assert!(t.is_dragging());
        t.take_events();
        feed(
            &mut f,
            &mut t,
            &Frame {
                now: 0.1,
                paused: false,
                began: vec![],
                ended: vec![touch(1, over_hand, TouchPhase::Cancelled)],
                active: vec![],
            },
        );
        assert!(t.take_events().is_empty(), "no drop and no click");
        let draw = t.areas()[0].pile();
        assert_eq!(
            t.cards.card(top).unwrap().pile(),
            Some(draw),
            "the card stayed home"
        );
        assert!(f.held().is_none());
    }

    #[test]
    fn a_contact_lifting_in_the_frame_another_begins_does_not_lose_the_new_one() {
        let (mut t, _, at) = table();
        let mut f = PointerFeed::default();
        let first = touch(1, Vector2::new(600.0, 150.0), TouchPhase::Began);
        feed(
            &mut f,
            &mut t,
            &Frame {
                now: 0.0,
                paused: false,
                began: vec![first],
                ended: vec![],
                active: vec![first],
            },
        );
        let second = touch(2, at, TouchPhase::Began);
        feed(
            &mut f,
            &mut t,
            &Frame {
                now: 0.05,
                paused: false,
                began: vec![second],
                ended: vec![touch(1, first.position, TouchPhase::Ended)],
                active: vec![second],
            },
        );
        assert_eq!(
            f.held().map(|h| h.id),
            Some(2),
            "the new contact is followed"
        );
        assert!(
            t.dragged_card().is_some(),
            "and pressed on the card under it"
        );
    }

    #[test]
    fn a_tap_within_one_frame_is_a_click() {
        let (mut t, top, at) = table();
        let mut f = PointerFeed::default();
        let down = touch(4, at, TouchPhase::Began);
        feed(
            &mut f,
            &mut t,
            &Frame {
                now: 0.0,
                paused: false,
                began: vec![down],
                ended: vec![touch(4, at, TouchPhase::Ended)],
                active: vec![],
            },
        );
        assert_eq!(t.take_events(), vec![TableEvent::CardClicked(top)]);
        assert!(f.held().is_none());
    }

    #[test]
    fn a_long_press_inspects_on_the_input_clock_and_a_touch_held_through_a_pause_is_spent() {
        let (mut t, top, at) = table();
        let mut f = PointerFeed::default();
        let down = touch(1, at, TouchPhase::Began);
        feed(
            &mut f,
            &mut t,
            &Frame {
                now: 10.0,
                paused: false,
                began: vec![down],
                ended: vec![],
                active: vec![down],
            },
        );
        let still = touch(1, at, TouchPhase::Stationary);
        let out = feed(&mut f, &mut t, &quiet(10.3, false, vec![still]));
        assert_eq!(out.long_presses, 0);
        let out = feed(&mut f, &mut t, &quiet(10.6, false, vec![still]));
        assert_eq!(out.long_presses, 1, "0.6 s of the input clock");
        assert!(t.take_events().contains(&TableEvent::InspectRequested(top)));
        // The lift after an inspection clicks nothing.
        feed(
            &mut f,
            &mut t,
            &Frame {
                now: 10.7,
                paused: false,
                began: vec![],
                ended: vec![touch(1, at, TouchPhase::Ended)],
                active: vec![],
            },
        );
        assert!(t.take_events().is_empty());

        // Held through a pause: no inspection and no click afterwards.
        let down = touch(2, at, TouchPhase::Began);
        feed(
            &mut f,
            &mut t,
            &Frame {
                now: 20.0,
                paused: false,
                began: vec![down],
                ended: vec![],
                active: vec![down],
            },
        );
        let still = touch(2, at, TouchPhase::Stationary);
        feed(&mut f, &mut t, &quiet(20.1, true, vec![still]));
        let out = feed(&mut f, &mut t, &quiet(21.0, false, vec![still]));
        assert_eq!(out.long_presses, 0);
        feed(
            &mut f,
            &mut t,
            &Frame {
                now: 21.1,
                paused: false,
                began: vec![],
                ended: vec![touch(2, at, TouchPhase::Ended)],
                active: vec![],
            },
        );
        assert!(t.take_events().is_empty());
        assert!(f.held().is_none());
    }

    #[test]
    fn the_mouse_presses_drags_inspects_and_is_ignored_while_paused_or_touch() {
        let (mut t, top, at) = table();
        let mut f = PointerFeed::default();
        let ev = |kind, position| MouseEvent { kind, position };
        let events = [
            ev(MouseEventKind::ButtonPressed(MouseButton::Left), at),
            ev(MouseEventKind::ButtonReleased(MouseButton::Left), at),
            ev(MouseEventKind::ButtonPressed(MouseButton::Right), at),
        ];
        for (paused, mouse_is_touch, expect) in
            [(true, false, 0), (false, true, 0), (false, false, 2)]
        {
            t.take_events();
            f.feed(
                &mut t,
                PointerFrame {
                    now: 0.0,
                    paused,
                    mouse_is_touch,
                    mouse: &events,
                    touches_began: &[],
                    touches_ended: &[],
                    touches_active: &[],
                },
                |p| p,
            );
            let got = t.take_events();
            assert_eq!(
                got.len(),
                expect,
                "paused {paused} touch {mouse_is_touch}: {got:?}"
            );
            if expect == 2 {
                assert_eq!(
                    got,
                    vec![
                        TableEvent::CardClicked(top),
                        TableEvent::InspectRequested(top)
                    ]
                );
            }
        }
    }

    #[test]
    fn a_cancelled_mouse_button_ends_the_drag_with_nothing_dropped_or_clicked() {
        let (mut t, top, at) = table();
        let mut f = PointerFeed::default();
        let ev = |kind, position| MouseEvent { kind, position };
        let over_hand = Vector2::new(600.0, 150.0);
        let frame = |mouse: &[MouseEvent]| -> Vec<MouseEvent> { mouse.to_vec() };
        let press = frame(&[
            ev(MouseEventKind::ButtonPressed(MouseButton::Left), at),
            ev(MouseEventKind::Moved, over_hand),
        ]);
        f.feed(
            &mut t,
            PointerFrame {
                now: 0.0,
                paused: false,
                mouse_is_touch: false,
                mouse: &press,
                touches_began: &[],
                touches_ended: &[],
                touches_active: &[],
            },
            |p| p,
        );
        assert!(t.is_dragging(), "the press and the move start a drag");
        t.take_events();
        let cancel = frame(&[ev(
            MouseEventKind::ButtonCancelled(MouseButton::Left),
            over_hand,
        )]);
        f.feed(
            &mut t,
            PointerFrame {
                now: 0.1,
                paused: false,
                mouse_is_touch: false,
                mouse: &cancel,
                touches_began: &[],
                touches_ended: &[],
                touches_active: &[],
            },
            |p| p,
        );
        assert!(!t.is_dragging(), "the cancel ends the drag");
        assert!(t.take_events().is_empty(), "no drop and no click");
        let draw = t.areas()[0].pile();
        assert_eq!(
            t.cards.card(top).unwrap().pile(),
            Some(draw),
            "the card stayed home"
        );
        // A release after the cancel (the browser may still send one) clicks nothing either.
        let release = frame(&[ev(
            MouseEventKind::ButtonReleased(MouseButton::Left),
            over_hand,
        )]);
        f.feed(
            &mut t,
            PointerFrame {
                now: 0.2,
                paused: false,
                mouse_is_touch: false,
                mouse: &release,
                touches_began: &[],
                touches_ended: &[],
                touches_active: &[],
            },
            |p| p,
        );
        assert!(t.take_events().is_empty());
    }
}

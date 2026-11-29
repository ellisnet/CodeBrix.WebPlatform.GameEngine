//! Pointer input, selection, drag and drop (.NET `Pointer`, `CardSelectionMode`, `CancelDrag`).
//!
//! The engine-backed part (later) feeds the mouse - or a touch or controller adapter of the
//! game's - through [`CardsAndDiceTable::pointer`] in TABLE units (for a table on a scene layer,
//! the point mapped through the view first), and calls [`CardsAndDiceTable::cancel_drag`] when the
//! engine pauses.

use super::area::{AreaId, DieId};
use super::events::TableEvent;
use super::{CardsAndDiceTable, DragState, DRAG_THRESHOLD, SELECTED_LIFT};
use crate::cards::CardId;
use crate::geometry::Vector2;
use crate::layout::{card_contains_point, CardLayout, CardPose};

/// The built-in click selection (.NET `CardSelectionMode`). Dragging is configured separately.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum CardSelectionMode {
    /// No built-in selection: the game decides what a click means. The default.
    #[default]
    None,
    /// A click toggles one card and clears every other selection on the table.
    Single,
    /// A click toggles a card, leaving other selections alone.
    Multiple,
}

/// A press or drag in progress, as [`CardsAndDiceTable::drag_info`] reports it and
/// [`CardsAndDiceTable::set_drag_info`] restores it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DragInfo {
    /// The card pressed.
    pub card: CardId,
    /// The pointer's offset from the card's centre when it was pressed.
    pub grab: Vector2,
    /// Where it was pressed.
    pub press: Vector2,
    /// Whether it moved far enough to be a drag.
    pub moved: bool,
}

/// What happened to the pointer at this point (.NET `Pointer` arguments).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct PointerOptions {
    /// The main button went down.
    pub pressed: bool,
    /// The main button went up.
    pub released: bool,
    /// Inspection was asked for (the .NET right click).
    pub inspect: bool,
}

impl CardsAndDiceTable {
    /// Handles the pointer at `point` (table units): a move, a press, a release or an inspection
    /// request. Returns whether the table used it (.NET `Pointer`).
    ///
    /// A press on a card picks it up (keeping the grab offset); moving more than 4 units drags it
    /// (when dragging is enabled and allowed for the card) and highlights the area under the
    /// pointer that accepts drops; the release drops it there ([`CardsAndDiceTable::try_drop`]; a
    /// drop into a manual area records the released pose, also within the same area) - or, without
    /// a drag, is a click: the built-in selection toggles and [`TableEvent::CardClicked`] is
    /// queued. A press on a settled die toggles its hold and queues [`TableEvent::DieClicked`].
    /// An inspection request on a card queues [`TableEvent::InspectRequested`].
    pub fn pointer(&mut self, point: Vector2, options: PointerOptions) -> bool {
        if !self.input_enabled {
            self.cancel_drag();
            return false;
        }

        self.pointer = Some(point);
        if let Some(mut drag) = self.drag {
            if !self.visuals.contains_key(&drag.card) {
                self.cancel_drag();
                return false;
            }

            let allowed = self.drag_enabled
                && self
                    .can_drag
                    .as_ref()
                    .is_none_or(|rule| rule(&self.cards, drag.card));
            if allowed && point.distance(drag.press) > DRAG_THRESHOLD {
                drag.moved = true;
            }

            if drag.moved {
                if let Some(v) = self.visuals.get_mut(&drag.card) {
                    v.position = point - drag.grab;
                }

                self.drop_highlight = self
                    .areas
                    .iter()
                    .rev()
                    .find(|a| a.accepts_drops && a.bounds.contains(point))
                    .map(|a| a.id);
            }

            self.drag = Some(drag);
            if options.released {
                let card = drag.card;
                let v = self.visuals[&card];
                let target = self.drop_highlight;
                self.cancel_drag();
                if drag.moved {
                    if let Some(target) = target {
                        if self.try_drop(card, target).unwrap_or(false) {
                            let (selected, rotation) = self
                                .cards
                                .card(card)
                                .map_or((false, 0.0), |c| (c.selected, c.rotation));
                            if let Some(area) = self.area_mut(target) {
                                if area.layout == CardLayout::Manual {
                                    let lift = if selected { SELECTED_LIFT } else { 0.0 };
                                    area.manual_poses.insert(
                                        card,
                                        CardPose::new(
                                            v.position + Vector2::new(0.0, lift),
                                            v.angle - rotation,
                                        ),
                                    );
                                }
                            }
                        }
                    }
                } else {
                    self.select_on_click(card);
                    self.push_event(TableEvent::CardClicked(card));
                }
            }

            return true;
        }

        let hit = self.card_at(point);
        if options.inspect {
            if let Some(card) = hit {
                self.push_event(TableEvent::InspectRequested(card));
                return true;
            }
        }

        if !options.pressed {
            return false;
        }

        if let Some(card) = hit {
            let lift = if self.cards.card(card).is_some_and(|c| c.selected) {
                SELECTED_LIFT
            } else {
                0.0
            };
            let v = self
                .visuals
                .get_mut(&card)
                .expect("a hit card has a visual");
            v.position.y -= lift;
            self.drag = Some(DragState {
                card,
                grab: point - v.position,
                press: point,
                moved: false,
            });
            return true;
        }

        if let Some(die) = self.die_at(point) {
            let d = self.die_mut(die).expect("found above");
            if !d.is_rolling() {
                d.die.held = !d.die.held;
                self.push_event(TableEvent::DieClicked(die));
                return true;
            }
        }

        false
    }

    /// The pointer moved to `point`.
    pub fn pointer_move(&mut self, point: Vector2) -> bool {
        self.pointer(point, PointerOptions::default())
    }

    /// The main button went down at `point`.
    pub fn pointer_press(&mut self, point: Vector2) -> bool {
        self.pointer(
            point,
            PointerOptions {
                pressed: true,
                ..PointerOptions::default()
            },
        )
    }

    /// The main button went up at `point`.
    pub fn pointer_release(&mut self, point: Vector2) -> bool {
        self.pointer(
            point,
            PointerOptions {
                released: true,
                ..PointerOptions::default()
            },
        )
    }

    /// Inspection was asked for at `point`.
    pub fn pointer_inspect(&mut self, point: Vector2) -> bool {
        self.pointer(
            point,
            PointerOptions {
                inspect: true,
                ..PointerOptions::default()
            },
        )
    }

    /// The pointer left the table (no card is hovered any more). Not in .NET.
    pub fn pointer_leave(&mut self) {
        self.pointer = None;
    }

    /// The last pointer position, if the pointer is over the table.
    pub fn pointer_position(&self) -> Option<Vector2> {
        self.pointer
    }

    /// Cancels a drag: nothing changes hands and the card glides back to its place (.NET
    /// `CancelDrag`).
    pub fn cancel_drag(&mut self) {
        self.drag = None;
        self.drop_highlight = None;
    }

    /// The press or drag in progress.
    pub fn drag_info(&self) -> Option<DragInfo> {
        self.drag.map(|d| DragInfo {
            card: d.card,
            grab: d.grab,
            press: d.press,
            moved: d.moved,
        })
    }

    /// Sets (or with `None` ends, as [`cancel_drag`](CardsAndDiceTable::cancel_drag)) the press
    /// or drag in progress (for a developer's own restore). Refused for a card not shown in an area
    /// or numbers that are not finite.
    pub fn set_drag_info(&mut self, drag: Option<DragInfo>) -> crate::error::CardsResult<()> {
        let Some(d) = drag else {
            self.cancel_drag();
            return Ok(());
        };

        self.synchronize(false);
        if !self.visuals.contains_key(&d.card) {
            return Err(crate::error::CardsError::state(
                "only a card shown in an area can be dragged",
            ));
        }

        if !d.grab.is_finite() || !d.press.is_finite() {
            return Err(crate::error::CardsError::invalid(
                "a drag needs finite numbers",
            ));
        }

        self.drag = Some(DragState {
            card: d.card,
            grab: d.grab,
            press: d.press,
            moved: d.moved,
        });
        Ok(())
    }

    /// Sets the last pointer position (`None`: off the table) without any press or move (for a
    /// developer's own restore; the hover outline follows it).
    pub fn set_pointer_position(&mut self, point: Option<Vector2>) {
        self.pointer = point.filter(|p| p.is_finite());
    }

    /// Sets the area highlighted as the drop target (for a developer's own restore; the next
    /// pointer move during a drag recomputes it).
    pub fn set_drop_target(&mut self, area: Option<AreaId>) {
        self.drop_highlight = area.filter(|&a| self.area(a).is_some());
    }

    /// The card being pressed or dragged.
    pub fn dragged_card(&self) -> Option<CardId> {
        self.drag.map(|d| d.card)
    }

    /// Whether the pressed card has moved far enough to be a drag.
    pub fn is_dragging(&self) -> bool {
        self.drag.is_some_and(|d| d.moved)
    }

    /// The area highlighted as the drop target.
    pub fn drop_target(&self) -> Option<AreaId> {
        self.drop_highlight
    }

    /// The card under the pointer (topmost), if any.
    pub fn hovered_card(&self) -> Option<CardId> {
        self.pointer.and_then(|p| self.card_at(p))
    }

    /// The topmost card DRAWN at a point: its drawn box (a selected card lifted - not while it is
    /// dragged - and a flipping card squeezed across, exactly as [`CardsAndDiceTable::frame`] draws
    /// it), allowing for rotation. Shuffling areas and hidden stack cards are not hit; the card in
    /// flight is not hit either, and it covers what is under it (a point on it hits nothing).
    /// Not quite .NET's, which hit-tests the full width and the lift of a dragged card.
    pub fn card_at(&self, point: Vector2) -> Option<CardId> {
        let flight = self.flight.as_ref().map(|f| f.card);
        let drag = self.dragged_card();
        let mut order: Vec<CardId> = Vec::new();
        for area in &self.areas {
            if area.is_shuffling() {
                continue;
            }

            order.extend(
                self.area_drawn_cards(area)
                    .into_iter()
                    .filter(|&c| Some(c) != flight && Some(c) != drag),
            );
        }

        // The frame's order on top: the card in flight, then the dragged card.
        if let Some(f) = flight {
            order.push(f);
        }

        if let Some(d) = drag.filter(|&d| Some(d) != flight) {
            order.push(d);
        }

        let hit = order.into_iter().rev().find(|card| {
            let Some(v) = self.visuals.get(card) else {
                return false;
            };

            let (center, size) = self.drawn_box(*card, v);
            card_contains_point(&CardPose::new(center, v.angle), size, 0.0, point)
        });
        hit.filter(|&c| Some(c) != flight)
    }

    /// The topmost die at a point (its square, `size` across).
    pub fn die_at(&self, point: Vector2) -> Option<DieId> {
        self.dice
            .iter()
            .rev()
            .find(|d| {
                (point.x - d.center.x).abs() <= d.size / 2.0
                    && (point.y - d.center.y).abs() <= d.size / 2.0
            })
            .map(|d| d.id)
    }

    /// The last-added area whose bounds hold the point.
    pub fn area_at(&self, point: Vector2) -> Option<AreaId> {
        self.areas
            .iter()
            .rev()
            .find(|a| a.bounds.contains(point))
            .map(|a| a.id)
    }

    fn select_on_click(&mut self, card: CardId) {
        if self.selection_mode == CardSelectionMode::None {
            return;
        }

        if let Some(rule) = &self.can_select {
            if !rule(&self.cards, card) {
                return;
            }
        }

        let Some(selected) = self.cards.card(card).map(|c| !c.selected) else {
            return;
        };

        if self.selection_mode == CardSelectionMode::Single {
            let shown: Vec<CardId> = self
                .areas
                .iter()
                .filter_map(|a| self.cards.pile(a.pile))
                .flat_map(|p| p.cards().to_vec())
                .collect();
            for c in shown {
                if let Some(c) = self.cards.card_mut(c) {
                    c.selected = false;
                }
            }
        }

        if let Some(c) = self.cards.card_mut(card) {
            c.selected = selected;
        }
    }
}

//! Card layouts as pure geometry, and hit testing of cards in a layout (.NET `CardLayout`,
//! `CardLayouts`, `CardPose`, `OccupiedDropRule`).
//!
//! Given an area, a card size and a count, [`arrange`] gives each card's centre and rotation, with
//! the .NET add-on's numbers; [`arrange_slots`] adds the drawing order and which cards are shown.
//! Layout bounds are PLACEMENT bounds, not clipping rectangles: cards keep their size and may reach
//! past the area (choose sizes that fit). Card 0 is the TOP of the pile.

use crate::error::{CardsError, CardsResult};
use crate::geometry::{RectangleExt, RectangleF, SizeExt, SizeF, Vector2};

/// The default card width in table units (.NET 110).
pub const DEFAULT_CARD_WIDTH: f32 = 110.0;

/// The default card height in table units (.NET 168).
pub const DEFAULT_CARD_HEIGHT: f32 = 168.0;

/// The default card size, [`DEFAULT_CARD_WIDTH`] x [`DEFAULT_CARD_HEIGHT`].
pub const DEFAULT_CARD_SIZE: SizeF = SizeF::new(DEFAULT_CARD_WIDTH, DEFAULT_CARD_HEIGHT);

/// How many top cards of a [`CardLayout::Stack`] are drawn (the rest are hidden beneath).
pub const STACK_VISIBLE_CARDS: usize = 4;

/// Built-in ways to arrange cards (.NET `CardLayout`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum CardLayout {
    /// A compact top-first stack: the top four cards stepped 2 units right and up.
    Stack,
    /// A horizontal row that overlaps to fit.
    Row,
    /// A curved, overlapping hand. The default (as the .NET `AddArea` default).
    #[default]
    Fan,
    /// A regular grid, left to right then top to bottom.
    Grid,
    /// A circle of cards, starting at the top, clockwise.
    Circle,
    /// Positions supplied by the game (cards without one are placed as in a row).
    Manual,
}

impl CardLayout {
    /// Every layout, in the .NET order.
    pub const ALL: [CardLayout; 6] = [
        CardLayout::Stack,
        CardLayout::Row,
        CardLayout::Fan,
        CardLayout::Grid,
        CardLayout::Circle,
        CardLayout::Manual,
    ];
}

/// One card's centre and clockwise rotation in degrees (.NET `CardPose`).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CardPose {
    /// The card's centre.
    pub center: Vector2,
    /// Rotation in degrees, clockwise.
    pub rotation: f32,
}

impl CardPose {
    /// A pose from a centre and a rotation.
    pub const fn new(center: Vector2, rotation: f32) -> CardPose {
        CardPose { center, rotation }
    }

    /// A pose at a point, not rotated.
    pub const fn at(x: f32, y: f32) -> CardPose {
        CardPose::new(Vector2::new(x, y), 0.0)
    }

    /// Whether the centre and rotation are finite.
    pub fn is_finite(&self) -> bool {
        self.center.is_finite() && self.rotation.is_finite()
    }
}

/// A card's place in a layout: its pose, its drawing order and whether it is drawn. Not in .NET
/// (there the table works these out while drawing).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LayoutSlot {
    /// Where the card goes.
    pub pose: CardPose,
    /// Drawing order within the layout: higher is drawn later, over lower.
    pub z: u32,
    /// Whether the card is drawn (false for the cards under the top four of a stack).
    pub visible: bool,
}

/// What happens when a card is dropped into a full single-card area (.NET `OccupiedDropRule`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum OccupiedDropRule {
    /// Refuse the drop. The default.
    #[default]
    Reject,
    /// Put the incoming card on top.
    Stack,
    /// Send the occupant back to the incoming card's pile.
    Swap,
    /// Send the occupant to the area's displacement pile.
    Displace,
}

/// The poses of `count` cards in `bounds` (.NET `CardLayouts.Arrange`, the same numbers). Refused
/// when the bounds or the card size are not finite and positive.
pub fn arrange(
    layout: CardLayout,
    count: usize,
    bounds: RectangleF,
    card_size: SizeF,
) -> CardsResult<Vec<CardPose>> {
    if !bounds.is_valid_area() {
        return Err(CardsError::invalid(
            "layout bounds must be finite with a positive width and height",
        ));
    }

    if !card_size.is_positive() {
        return Err(CardsError::invalid(
            "the card size must be finite and positive",
        ));
    }

    let (x, y, width, height) = (bounds.x, bounds.y, bounds.width, bounds.height);
    let (card_width, card_height) = (card_size.width, card_size.height);
    let columns = ((width / (card_width + 10.0)) as i64).max(1) as usize;
    let mid = (count as f32 - 1.0) / 2.0;
    let step = if count <= 1 {
        0.0
    } else {
        (card_width + 12.0).min((width - card_width).max(0.0) / (count as f32 - 1.0))
    };

    let mut poses = Vec::with_capacity(count);
    for i in 0..count {
        let fi = i as f32;
        let mut px = x + width / 2.0 + (fi - mid) * step;
        let mut py = y + height / 2.0;
        let mut angle = 0.0f32;
        match layout {
            CardLayout::Stack => {
                let depth = i.min(3) as f32 * 2.0;
                px = x + width / 2.0 + depth;
                py -= depth;
            }
            CardLayout::Fan => {
                angle = if count <= 1 {
                    0.0
                } else {
                    (fi - mid) * 5.0f32.min(32.0 / (count as f32 - 1.0).max(1.0))
                };
                py += angle.abs() * 1.2;
            }
            CardLayout::Grid => {
                px = x + card_width / 2.0 + (i % columns) as f32 * (card_width + 10.0);
                py = y + card_height / 2.0 + (i / columns) as f32 * (card_height + 10.0);
            }
            CardLayout::Circle => {
                let a = i as f64 * std::f64::consts::PI * 2.0 / count.max(1) as f64
                    - std::f64::consts::PI / 2.0;
                px = x + width / 2.0 + a.cos() as f32 * ((width - card_width) / 2.0).max(0.0);
                py = y + height / 2.0 + a.sin() as f32 * ((height - card_height) / 2.0).max(0.0);
            }
            CardLayout::Row | CardLayout::Manual => {}
        }

        poses.push(CardPose::new(Vector2::new(px, py), angle));
    }

    Ok(poses)
}

/// The slots of `count` cards: [`arrange`]'s poses, with the drawing order (a stack draws its top
/// card last; every other layout draws card 0 first and the last card on top) and visibility (only
/// the top [`STACK_VISIBLE_CARDS`] of a stack). Not in .NET.
pub fn arrange_slots(
    layout: CardLayout,
    count: usize,
    bounds: RectangleF,
    card_size: SizeF,
) -> CardsResult<Vec<LayoutSlot>> {
    let poses = arrange(layout, count, bounds, card_size)?;
    Ok(poses
        .into_iter()
        .enumerate()
        .map(|(i, pose)| {
            let (z, visible) = if layout == CardLayout::Stack {
                ((count - 1 - i) as u32, i < STACK_VISIBLE_CARDS)
            } else {
                (i as u32, true)
            };
            LayoutSlot { pose, z, visible }
        })
        .collect())
}

/// Whether a point is on a card of `size` at `pose`, raised by `lift` (a selected card is drawn
/// 14 units higher), allowing for the card's rotation. Edges count as on the card.
pub fn card_contains_point(pose: &CardPose, size: SizeF, lift: f32, point: Vector2) -> bool {
    let d = point - (pose.center - Vector2::new(0.0, lift));
    let a = -(pose.rotation as f64) * std::f64::consts::PI / 180.0;
    let (dx, dy) = (d.x as f64, d.y as f64);
    let x = dx * a.cos() - dy * a.sin();
    let y = dx * a.sin() + dy * a.cos();
    x.abs() <= size.width as f64 / 2.0 && y.abs() <= size.height as f64 / 2.0
}

/// The card (its index in the slots, 0 = top of the pile) under a point: of the visible slots
/// containing it, the one drawn last (highest z) wins. Not in .NET.
pub fn hit_test(slots: &[LayoutSlot], card_size: SizeF, point: Vector2) -> Option<usize> {
    slots
        .iter()
        .enumerate()
        .filter(|(_, s)| s.visible && card_contains_point(&s.pose, card_size, 0.0, point))
        .max_by_key(|(_, s)| s.z)
        .map(|(i, _)| i)
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA: RectangleF = RectangleF::new(0.0, 0.0, 800.0, 500.0);

    #[test]
    fn every_layout_gives_finite_poses_for_empty_single_and_many_cards() {
        for layout in CardLayout::ALL {
            for count in [0usize, 1, 80] {
                let poses = arrange(layout, count, AREA, DEFAULT_CARD_SIZE).unwrap();
                assert_eq!(poses.len(), count);
                assert!(poses.iter().all(CardPose::is_finite), "{layout:?} {count}");
            }
        }
    }

    #[test]
    fn bad_bounds_and_sizes_are_refused() {
        for bounds in [
            RectangleF::new(0.0, 0.0, 0.0, 10.0),
            RectangleF::new(0.0, 0.0, 10.0, -1.0),
            RectangleF::new(f32::NAN, 0.0, 10.0, 10.0),
        ] {
            assert!(arrange(CardLayout::Row, 3, bounds, DEFAULT_CARD_SIZE).is_err());
        }

        assert!(arrange(CardLayout::Row, 3, AREA, SizeF::new(0.0, 10.0)).is_err());
        assert!(arrange(CardLayout::Row, 3, AREA, SizeF::new(10.0, f32::INFINITY)).is_err());
    }

    #[test]
    fn a_single_card_sits_in_the_centre() {
        for layout in [
            CardLayout::Stack,
            CardLayout::Row,
            CardLayout::Fan,
            CardLayout::Manual,
        ] {
            let pose = arrange(
                layout,
                1,
                RectangleF::new(100.0, 100.0, 200.0, 200.0),
                DEFAULT_CARD_SIZE,
            )
            .unwrap()[0];
            assert_eq!(pose, CardPose::at(200.0, 200.0), "{layout:?}");
        }
    }

    #[test]
    fn a_stack_steps_its_top_four_and_shows_only_them() {
        let poses = arrange(CardLayout::Stack, 6, AREA, DEFAULT_CARD_SIZE).unwrap();
        assert_eq!(poses[0].center, Vector2::new(400.0, 250.0));
        assert_eq!(poses[1].center, Vector2::new(402.0, 248.0));
        assert_eq!(poses[3].center, Vector2::new(406.0, 244.0));
        assert_eq!(poses[5].center, Vector2::new(406.0, 244.0));
        let slots = arrange_slots(CardLayout::Stack, 6, AREA, DEFAULT_CARD_SIZE).unwrap();
        assert_eq!(slots[0].z, 5, "the top card is drawn last");
        assert!(slots[3].visible && !slots[4].visible);
    }

    #[test]
    fn a_row_overlaps_to_fit_and_never_spreads_wider_than_card_plus_twelve() {
        let wide = arrange(CardLayout::Row, 3, AREA, DEFAULT_CARD_SIZE).unwrap();
        assert_eq!(wide[1].center.x - wide[0].center.x, 122.0);
        assert_eq!(wide[1].center.x, 400.0);
        let tight = arrange(CardLayout::Row, 20, AREA, DEFAULT_CARD_SIZE).unwrap();
        let step = tight[1].center.x - tight[0].center.x;
        assert!((step - 690.0 / 19.0).abs() < 1e-4);
        assert!((tight[0].center.x - 55.0).abs() < 1e-3);
        assert!((tight[19].center.x - 745.0).abs() < 1e-3);
    }

    #[test]
    fn a_fan_turns_outer_cards_by_at_most_five_degrees_a_step_and_drops_them() {
        let poses = arrange(CardLayout::Fan, 5, AREA, DEFAULT_CARD_SIZE).unwrap();
        let angles: Vec<f32> = poses.iter().map(|p| p.rotation).collect();
        assert_eq!(angles, vec![-10.0, -5.0, 0.0, 5.0, 10.0]);
        assert_eq!(poses[0].center.y, 250.0 + 12.0);
        assert_eq!(poses[2].center.y, 250.0);
        let many = arrange(CardLayout::Fan, 17, AREA, DEFAULT_CARD_SIZE).unwrap();
        assert!((many[1].rotation - many[0].rotation - 2.0).abs() < 1e-5);
        assert!((many[0].rotation + 16.0).abs() < 1e-4);
    }

    #[test]
    fn a_grid_fills_rows_left_to_right() {
        let poses = arrange(CardLayout::Grid, 8, AREA, DEFAULT_CARD_SIZE).unwrap();
        // 800 / 120 = 6 columns.
        assert_eq!(poses[0].center, Vector2::new(55.0, 84.0));
        assert_eq!(poses[5].center, Vector2::new(55.0 + 5.0 * 120.0, 84.0));
        assert_eq!(poses[6].center, Vector2::new(55.0, 84.0 + 178.0));
        let narrow = arrange(
            CardLayout::Grid,
            2,
            RectangleF::new(0.0, 0.0, 50.0, 50.0),
            DEFAULT_CARD_SIZE,
        )
        .unwrap();
        assert_eq!(
            narrow[1].center.x, narrow[0].center.x,
            "at least one column"
        );
    }

    #[test]
    fn a_circle_starts_at_the_top_and_goes_clockwise() {
        let poses = arrange(CardLayout::Circle, 4, AREA, DEFAULT_CARD_SIZE).unwrap();
        let rx = (800.0 - 110.0) / 2.0;
        let ry = (500.0 - 168.0) / 2.0;
        let close = |a: Vector2, b: Vector2| a.distance(b) < 1e-3;
        assert!(close(poses[0].center, Vector2::new(400.0, 250.0 - ry)));
        assert!(close(poses[1].center, Vector2::new(400.0 + rx, 250.0)));
        assert!(close(poses[2].center, Vector2::new(400.0, 250.0 + ry)));
        assert!(close(poses[3].center, Vector2::new(400.0 - rx, 250.0)));
    }

    #[test]
    fn hit_testing_allows_for_rotation_lift_and_drawing_order() {
        let pose = CardPose::new(Vector2::new(100.0, 100.0), 90.0);
        let size = SizeF::new(20.0, 60.0);
        assert!(card_contains_point(
            &pose,
            size,
            0.0,
            Vector2::new(125.0, 100.0)
        ));
        assert!(!card_contains_point(
            &pose,
            size,
            0.0,
            Vector2::new(100.0, 125.0)
        ));
        assert!(card_contains_point(
            &pose,
            size,
            0.0,
            Vector2::new(129.0, 109.0)
        ));
        assert!(!card_contains_point(
            &pose,
            size,
            0.0,
            Vector2::new(131.0, 100.0)
        ));
        assert!(card_contains_point(
            &CardPose::at(0.0, 0.0),
            size,
            14.0,
            Vector2::new(0.0, -43.0)
        ));
        assert!(!card_contains_point(
            &CardPose::at(0.0, 0.0),
            size,
            14.0,
            Vector2::new(0.0, 25.0)
        ));

        let row = arrange_slots(CardLayout::Row, 3, AREA, DEFAULT_CARD_SIZE).unwrap();
        // Row cards 122 apart do not overlap.
        assert_eq!(
            hit_test(&row, DEFAULT_CARD_SIZE, Vector2::new(278.0, 250.0)),
            Some(0)
        );
        let fan = arrange_slots(CardLayout::Row, 20, AREA, DEFAULT_CARD_SIZE).unwrap();
        let between = Vector2::new((fan[3].pose.center.x + fan[4].pose.center.x) / 2.0, 250.0);
        // Cards 36.3 apart and 110 wide: cards 2 to 5 all cover the point; 5 is drawn last.
        assert_eq!(
            hit_test(&fan, DEFAULT_CARD_SIZE, between),
            Some(5),
            "later cards lie on top"
        );
        let stack = arrange_slots(CardLayout::Stack, 10, AREA, DEFAULT_CARD_SIZE).unwrap();
        assert_eq!(
            hit_test(&stack, DEFAULT_CARD_SIZE, Vector2::new(400.0, 250.0)),
            Some(0)
        );
        assert_eq!(
            hit_test(&stack, DEFAULT_CARD_SIZE, Vector2::new(0.0, 0.0)),
            None
        );
    }
}

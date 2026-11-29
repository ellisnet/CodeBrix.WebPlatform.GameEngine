//! The table's per-frame output: plain draw items a renderer turns into sprites and shapes
//! (.NET `CardsAndDiceTable.Draw`, which appends to a draw list).
//!
//! Each [`TableDrawItem`] is "draw this, centred here, this size, turned this much, at this
//! depth": artwork by KEY (a card's face or back, a die's shape or face - the renderer looks the
//! key up in its texture cache, see [`crate::artwork`]), rounded rectangles (area frames, shadows,
//! highlights), circles (die shadows, hold rings) and labels (die numbers, "HELD"). Items come in
//! drawing order (`z` counts up from 0): draw them back to front. Positions are table units and
//! centres, as the engine's draw lists use.

use super::area::{AreaId, DieId, TableArea, TableDie};
use super::{
    smoothstep, CardVisual, CardsAndDiceTable, FLIP_SECONDS, SELECTED_LIFT,
    SHUFFLE_DURATION_SECONDS, SHUFFLE_SHOWN_CARDS,
};
use crate::cards::CardId;
use crate::catalog::die_shape_key;
use crate::geometry::{Color, SizeF, Vector2, GOLD};
use crate::layout::{CardLayout, STACK_VISIBLE_CARDS};

/// How artwork is fitted into its item's size.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ArtworkFitMode {
    /// Fill the size exactly (cards; a flip squeezes the width).
    Stretch,
    /// Fit inside the size keeping the artwork's shape (dice shapes and symbols).
    Contain,
}

/// What a draw item draws.
#[derive(Debug, Clone, PartialEq)]
pub enum DrawContent {
    /// Artwork by key.
    Artwork {
        /// The artwork key.
        key: String,
        /// How it is fitted.
        fit: ArtworkFitMode,
    },
    /// A rounded rectangle.
    Rectangle {
        /// Fill colour.
        fill: Color,
        /// Outline colour, if any.
        stroke: Option<Color>,
        /// Outline width.
        stroke_width: f32,
        /// Corner radius.
        corner_radius: f32,
    },
    /// A circle whose diameter is the item's width.
    Circle {
        /// Fill colour.
        fill: Color,
        /// Outline colour, if any.
        stroke: Option<Color>,
        /// Outline width.
        stroke_width: f32,
    },
    /// A line of text centred on the item's centre.
    Label {
        /// The text.
        text: String,
        /// Font size in table units.
        font_size: f32,
        /// Colour.
        color: Color,
        /// The game's font key ([`CardsAndDiceTable::label_font`]).
        font: Option<String>,
    },
}

/// What a draw item belongs to, for a renderer that wants to know (hit regions, debugging).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DrawSource {
    /// An area.
    Area(AreaId),
    /// A card.
    Card(CardId),
    /// A die.
    Die(DieId),
}

/// The part a draw item plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DrawRole {
    /// An area's frame.
    AreaFrame,
    /// A card's shadow.
    CardShadow,
    /// The outline round a selected, dragged or hovered card.
    CardHighlight,
    /// A card's face.
    CardFace,
    /// A card's back.
    CardBack,
    /// A die's shadow.
    DieShadow,
    /// The ring round a held die.
    HoldRing,
    /// A die drawn whole from its face artwork (dotted dice).
    DieWhole,
    /// A die's shape (under its face).
    DieShape,
    /// A die face's artwork on the shape.
    DieFaceArtwork,
    /// A die face's label on the shape.
    DieLabel,
    /// The "HELD" label under a held die.
    HeldLabel,
}

/// One thing to draw: see [`CardsAndDiceTable::frame`].
#[derive(Debug, Clone, PartialEq)]
pub struct TableDrawItem {
    /// Drawing order: higher is drawn later, over lower.
    pub z: u32,
    /// The centre, in table units.
    pub center: Vector2,
    /// The size, in table units.
    pub size: SizeF,
    /// Rotation about the centre, degrees clockwise.
    pub rotation_degrees: f32,
    /// Opacity, 0 to 1, on top of the colours' own alpha.
    pub alpha: f32,
    /// What to draw.
    pub content: DrawContent,
    /// The part it plays.
    pub role: DrawRole,
    /// What it belongs to.
    pub source: DrawSource,
}

impl TableDrawItem {
    /// The artwork key, for an artwork item.
    pub fn artwork_key(&self) -> Option<&str> {
        match &self.content {
            DrawContent::Artwork { key, .. } => Some(key),
            _ => None,
        }
    }
}

/// One frame of the table: its draw items in drawing order.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TableFrame {
    /// The items, back to front.
    pub items: Vec<TableDrawItem>,
}

impl TableFrame {
    /// Every artwork key the frame draws, in first-drawn order, without repeats (what the
    /// renderer's cache must hold this frame).
    pub fn artwork_keys(&self) -> Vec<&str> {
        let mut out: Vec<&str> = Vec::new();
        for key in self.items.iter().filter_map(TableDrawItem::artwork_key) {
            if !out.contains(&key) {
                out.push(key);
            }
        }

        out
    }

    /// The items with a role, in order.
    pub fn with_role(&self, role: DrawRole) -> impl Iterator<Item = &TableDrawItem> {
        self.items.iter().filter(move |i| i.role == role)
    }

    /// The last artwork item (the one on top).
    pub fn top_artwork(&self) -> Option<&TableDrawItem> {
        self.items.iter().rev().find(|i| i.artwork_key().is_some())
    }
}

/// The colours and sizes of the table's own drawing. Every default is the .NET add-on's value.
/// Not in .NET (fixed there).
#[derive(Debug, Clone, PartialEq)]
pub struct TableStyle {
    /// Whether area frames are drawn. Default true.
    pub show_area_frames: bool,
    /// Area fill. Default (12, 25, 34, 70).
    pub area_fill: Color,
    /// Area outline. Default (111, 142, 141, 90).
    pub area_stroke: Color,
    /// Area outline width. Default 1.
    pub area_stroke_width: f32,
    /// Area corner radius. Default 12.
    pub area_corner_radius: f32,
    /// The outline of the area under a dragged card. Default gold.
    pub drop_highlight: Color,
    /// The outline of a selected, dragged or hovered card. Default gold.
    pub card_highlight: Color,
    /// That outline's width. Default 2.
    pub card_highlight_width: f32,
    /// How much larger the outline is than the card. Default 6.
    pub card_highlight_padding: f32,
    /// Card corner radius (shadows, outlines). Default 8.
    pub card_corner_radius: f32,
    /// Card shadow colour. Default (0, 0, 0, 90).
    pub card_shadow: Color,
    /// Shadow colour during a shuffle. Default (0, 0, 0, 65).
    pub shuffle_shadow: Color,
    /// Card shadow offset. Default (5, 8).
    pub card_shadow_offset: Vector2,
    /// Die shadow colour. Default (0, 0, 0, 80).
    pub die_shadow: Color,
    /// The ring round a held die, and the "HELD" label. Default gold.
    pub held: Color,
    /// The ring's width. Default 3.
    pub held_ring_width: f32,
    /// The "HELD" label's size. Default 13.
    pub held_label_size: f32,
    /// The text of the label under a held die (any text: a translation, say). Default "HELD".
    pub held_label: String,
    /// Die label colour. Default white.
    pub die_label: Color,
}

impl Default for TableStyle {
    fn default() -> TableStyle {
        TableStyle {
            show_area_frames: true,
            area_fill: Color::from_rgba(12, 25, 34, 70),
            area_stroke: Color::from_rgba(111, 142, 141, 90),
            area_stroke_width: 1.0,
            area_corner_radius: 12.0,
            drop_highlight: GOLD,
            card_highlight: GOLD,
            card_highlight_width: 2.0,
            card_highlight_padding: 6.0,
            card_corner_radius: 8.0,
            card_shadow: Color::from_rgba(0, 0, 0, 90),
            shuffle_shadow: Color::from_rgba(0, 0, 0, 65),
            card_shadow_offset: Vector2::new(5.0, 8.0),
            die_shadow: Color::from_rgba(0, 0, 0, 80),
            held: GOLD,
            held_ring_width: 3.0,
            held_label_size: 13.0,
            held_label: "HELD".to_string(),
            die_label: Color::WHITE,
        }
    }
}

struct Builder {
    items: Vec<TableDrawItem>,
}

impl Builder {
    #[allow(clippy::too_many_arguments)]
    fn push(
        &mut self,
        center: Vector2,
        size: SizeF,
        rotation: f32,
        content: DrawContent,
        role: DrawRole,
        source: DrawSource,
    ) {
        let z = self.items.len() as u32;
        self.items.push(TableDrawItem {
            z,
            center,
            size,
            rotation_degrees: rotation,
            alpha: 1.0,
            content,
            role,
            source,
        });
    }
}

impl CardsAndDiceTable {
    /// The draw items of the table as it is now (.NET `Draw`): area frames, each area's cards
    /// (a stack's top four; a shuffling pile as its riffle), the dice, then the card in flight and
    /// the dragged card on top.
    pub fn frame(&mut self) -> TableFrame {
        self.synchronize(false);
        let mut out = Builder { items: Vec::new() };
        let hovered = self.hovered_card();
        let flight = self.flight.as_ref().map(|f| f.card);
        let drag = self.drag.map(|d| d.card);
        for area in &self.areas {
            if self.style.show_area_frames {
                let stroke = if self.drop_highlight == Some(area.id) {
                    self.style.drop_highlight
                } else {
                    self.style.area_stroke
                };
                out.push(
                    area.bounds.center(),
                    area.bounds.size(),
                    0.0,
                    DrawContent::Rectangle {
                        fill: self.style.area_fill,
                        stroke: Some(stroke),
                        stroke_width: self.style.area_stroke_width,
                        corner_radius: self.style.area_corner_radius,
                    },
                    DrawRole::AreaFrame,
                    DrawSource::Area(area.id),
                );
            }

            if area.is_shuffling() {
                self.shuffle_items(area, &mut out);
                continue;
            }

            for card in self.area_drawn_cards(area) {
                if Some(card) != drag && Some(card) != flight {
                    if let Some(v) = self.visuals.get(&card) {
                        self.card_items(card, v, hovered == Some(card), &mut out);
                    }
                }
            }
        }

        for d in &self.dice {
            self.die_items(d, &mut out);
        }

        // The card in flight, then the dragged card, on top - each once (a deal never launches the
        // dragged card, but a restored state could name one card for both).
        let on_top = match (flight, drag) {
            (Some(f), Some(d)) if f == d => [Some(f), None],
            pair => [pair.0, pair.1],
        };
        for card in on_top.into_iter().flatten() {
            if let Some(v) = self.visuals.get(&card) {
                self.card_items(card, v, hovered == Some(card), &mut out);
            }
        }

        TableFrame { items: out.items }
    }

    /// The cards an area draws, back to front: a stack's top four (top card last), every other
    /// layout's cards in pile order (card 0 first).
    pub(crate) fn area_drawn_cards(&self, area: &TableArea) -> Vec<CardId> {
        let Some(pile) = self.cards.pile(area.pile) else {
            return Vec::new();
        };

        if area.layout == CardLayout::Stack {
            pile.peek_many(STACK_VISIBLE_CARDS)
                .iter()
                .rev()
                .copied()
                .collect()
        } else {
            pile.cards().to_vec()
        }
    }

    fn card_items(&self, card: CardId, v: &CardVisual, hovered: bool, out: &mut Builder) {
        let Some(c) = self.cards.card(card) else {
            return;
        };

        let dragged = self.drag.is_some_and(|d| d.card == card);
        let (center, size) = self.drawn_box(card, v);
        let style = &self.style;
        out.push(
            center + style.card_shadow_offset,
            size,
            v.angle,
            DrawContent::Rectangle {
                fill: style.card_shadow,
                stroke: None,
                stroke_width: 0.0,
                corner_radius: style.card_corner_radius,
            },
            DrawRole::CardShadow,
            DrawSource::Card(card),
        );
        if c.selected || dragged || hovered {
            out.push(
                center,
                SizeF::new(
                    size.width + style.card_highlight_padding,
                    size.height + style.card_highlight_padding,
                ),
                v.angle,
                DrawContent::Rectangle {
                    fill: Color::TRANSPARENT,
                    stroke: Some(style.card_highlight),
                    stroke_width: style.card_highlight_width,
                    corner_radius: style.card_corner_radius,
                },
                DrawRole::CardHighlight,
                DrawSource::Card(card),
            );
        }

        let (key, role) = if v.face_shown {
            (c.definition().face.clone(), DrawRole::CardFace)
        } else {
            (c.definition().back.clone(), DrawRole::CardBack)
        };
        out.push(
            center,
            size,
            v.angle,
            DrawContent::Artwork {
                key,
                fit: ArtworkFitMode::Stretch,
            },
            role,
            DrawSource::Card(card),
        );
    }

    /// Where a card's artwork is drawn and how large: a selected card is lifted (not while it is
    /// dragged: the drag carries it), and a flipping card is squeezed across. Hit testing uses the
    /// same box ([`CardsAndDiceTable::card_at`]).
    pub(crate) fn drawn_box(&self, card: CardId, v: &CardVisual) -> (Vector2, SizeF) {
        let dragged = self.drag.is_some_and(|d| d.card == card);
        let selected = self.cards.card(card).is_some_and(|c| c.selected);
        let lift = if !dragged && selected {
            SELECTED_LIFT
        } else {
            0.0
        };
        let center = Vector2::new(v.position.x, v.position.y - lift);
        let squeeze = if v.flip_left > 0.0 {
            ((1.0 - v.flip_left / FLIP_SECONDS) * std::f64::consts::PI)
                .cos()
                .abs()
                .max(0.015) as f32
        } else {
            1.0
        };
        (center, SizeF::new(v.size.width * squeeze, v.size.height))
    }

    /// The riffle (.NET `DrawShuffle`): representative cards split into two packets, riffled
    /// together one by one, squared and put down. Presentation only: the pile's order and the
    /// generator are untouched, and the card that finishes on top is the pile's real top card.
    fn shuffle_items(&self, area: &TableArea, out: &mut Builder) {
        let Some(pile) = self.cards.pile(area.pile) else {
            return;
        };

        let progress = 1.0 - area.shuffle_left / SHUFFLE_DURATION_SECONDS;
        let lift = smoothstep(progress / 0.12) * (1.0 - smoothstep((progress - 0.86) / 0.14));
        let split = smoothstep((progress - 0.12) / 0.20);
        let square = smoothstep((progress - 0.76) / 0.10);
        let count = pile.count().min(SHUFFLE_SHOWN_CARDS);
        let mid = area.bounds.center();
        let card = area.card_size;
        for layer in (0..count).rev() {
            // The right packet's top card is fed last and drawn over the left top card; swapping
            // these two layers late in the riffle avoids a visible change of order.
            let i = if count >= 2 && progress > 0.70 && layer < 2 {
                1 - layer
            } else {
                layer
            };
            // The card that finishes on top must be the pile's logical top card.
            let card_index = if count >= 2 && i < 2 { 1 - i } else { i };
            let card_id = pile.cards()[card_index];
            let Some(c) = self.cards.card(card_id) else {
                continue;
            };

            let side = if i % 2 == 0 { -1.0f32 } else { 1.0 };
            let feed_order = match i {
                0 => count as f64 - 2.0,
                1 => count as f64 - 1.0,
                _ => (count - 1 - i) as f64,
            };
            let feed = smoothstep(((progress - 0.34) / 0.42 * count as f64 - feed_order) / 1.4);
            let spread = side * card.width * 0.62 * split * (1.0 - feed);
            let depth = i.min(7) as f32 * 2.0;
            let x = mid.x + card.width * 0.65 * lift + spread + depth * 0.30 * (1.0 - square);
            let y = mid.y
                - 22.0 * lift
                - depth * (1.0 - square)
                - 16.0 * (feed * std::f32::consts::PI).sin() * split;
            let angle = side * 13.0 * split * (1.0 - feed);
            out.push(
                Vector2::new(x, y) + self.style.card_shadow_offset,
                card,
                angle,
                DrawContent::Rectangle {
                    fill: self.style.shuffle_shadow,
                    stroke: None,
                    stroke_width: 0.0,
                    corner_radius: self.style.card_corner_radius,
                },
                DrawRole::CardShadow,
                DrawSource::Card(card_id),
            );
            let (key, role) = if c.face_up {
                (c.definition().face.clone(), DrawRole::CardFace)
            } else {
                (c.definition().back.clone(), DrawRole::CardBack)
            };
            out.push(
                Vector2::new(x, y),
                card,
                angle,
                DrawContent::Artwork {
                    key,
                    fit: ArtworkFitMode::Stretch,
                },
                role,
                DrawSource::Card(card_id),
            );
        }
    }

    /// A die (.NET `DrawDie`): it bounces and spins while tumbling through faces (no random
    /// numbers: the faces shown follow the time left), and settles on its result.
    fn die_items(&self, d: &TableDie, out: &mut Builder) {
        let t = d.roll_left;
        let x = d.center.x + ((t * 35.0).sin() * 25.0 * t) as f32;
        let y = d.center.y - ((t * 19.0).sin().abs() * 50.0 * t) as f32;
        let faces = d.die.faces();
        let index = if t > 0.0 {
            (t * 23.0) as usize % faces.len()
        } else {
            d.die.result_index().unwrap_or(0)
        };
        let face = &faces[index];
        let angle = (t * 700.0) as f32;
        let size = d.size;
        let source = DrawSource::Die(d.id);
        let style = &self.style;
        let shadow_radius = size * 0.38;
        out.push(
            Vector2::new(x + 4.0, d.center.y + size * 0.35),
            SizeF::new(shadow_radius * 2.0, shadow_radius * 2.0),
            0.0,
            DrawContent::Circle {
                fill: style.die_shadow,
                stroke: None,
                stroke_width: 0.0,
            },
            DrawRole::DieShadow,
            source,
        );
        let here = Vector2::new(x, y);
        if d.die.held {
            out.push(
                here,
                SizeF::new(size * 1.2, size * 1.2),
                0.0,
                DrawContent::Circle {
                    fill: Color::TRANSPARENT,
                    stroke: Some(style.held),
                    stroke_width: style.held_ring_width,
                },
                DrawRole::HoldRing,
                source,
            );
        }

        if d.die.has_pips() && face.artwork.is_some() {
            let tumble = if t > 0.0 {
                1.0 - 0.18 * (t as f32 * 19.0).sin().abs()
            } else {
                1.0
            };
            out.push(
                here,
                SizeF::new(size * tumble, size),
                angle,
                DrawContent::Artwork {
                    key: face.artwork.clone().expect("checked"),
                    fit: ArtworkFitMode::Stretch,
                },
                DrawRole::DieWhole,
                source,
            );
        } else {
            out.push(
                here,
                SizeF::new(size, size),
                angle,
                DrawContent::Artwork {
                    key: die_shape_key(faces.len()),
                    fit: ArtworkFitMode::Contain,
                },
                DrawRole::DieShape,
                source,
            );
            if let Some(art) = &face.artwork {
                out.push(
                    here,
                    SizeF::new(size * 0.44, size * 0.44),
                    angle,
                    DrawContent::Artwork {
                        key: art.clone(),
                        fit: ArtworkFitMode::Contain,
                    },
                    DrawRole::DieFaceArtwork,
                    source,
                );
            } else {
                let text = if d.die.result().is_none() && t == 0.0 {
                    "?".to_string()
                } else {
                    face.label.clone()
                };
                let font_size = size * 0.29;
                out.push(
                    here,
                    SizeF::new(size, font_size),
                    angle,
                    DrawContent::Label {
                        text,
                        font_size,
                        color: style.die_label,
                        font: self.label_font.clone(),
                    },
                    DrawRole::DieLabel,
                    source,
                );
            }
        }

        if d.die.held {
            out.push(
                Vector2::new(d.center.x, d.center.y + size * 0.78),
                SizeF::new(size, style.held_label_size),
                0.0,
                DrawContent::Label {
                    text: style.held_label.clone(),
                    font_size: style.held_label_size,
                    color: style.held,
                    font: self.label_font.clone(),
                },
                DrawRole::HeldLabel,
                source,
            );
        }
    }
}

//! Where everything sits on the 1280 x 800 table, widened with the window (never narrower than 1280): the top band
//! (header, season banner, team ribbons), the Tell and the Site Row, the Expedition Row, the Tablet deck, the hand,
//! the dice tray and the action buttons, and the bottom band (specialist shelf, report stacks, the Favor deck). Pure
//! arithmetic, shared by the session (card areas) and the HUD painter (the desktop game's `TableLayout`).

use codebrix_gameengine_cardsanddice::{RectangleF, SizeF, Vector2};

/// A rectangle by its edges (the desktop's SKRect).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    /// The left edge.
    pub left: f32,
    /// The top edge.
    pub top: f32,
    /// The right edge.
    pub right: f32,
    /// The bottom edge.
    pub bottom: f32,
}

impl Rect {
    /// A rectangle by its edges.
    pub const fn new(left: f32, top: f32, right: f32, bottom: f32) -> Rect {
        Rect { left, top, right, bottom }
    }

    /// A rectangle by its corner and size.
    pub fn create(x: f32, y: f32, width: f32, height: f32) -> Rect {
        Rect::new(x, y, x + width, y + height)
    }

    /// The width.
    pub fn width(&self) -> f32 {
        self.right - self.left
    }

    /// The height.
    pub fn height(&self) -> f32 {
        self.bottom - self.top
    }

    /// The horizontal middle.
    pub fn mid_x(&self) -> f32 {
        (self.left + self.right) / 2.0
    }

    /// The vertical middle.
    pub fn mid_y(&self) -> f32 {
        (self.top + self.bottom) / 2.0
    }

    /// Whether a point is inside.
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.left && x <= self.right && y >= self.top && y <= self.bottom
    }

    /// The engine's rectangle.
    pub fn to_rectangle(&self) -> RectangleF {
        RectangleF::from_ltrb(self.left, self.top, self.right, self.bottom)
    }
}

/// The base table width.
pub const BASE_WIDTH: f32 = 1280.0;
/// The table height.
pub const HEIGHT: f32 = 800.0;
/// A Site Row card's size.
pub const SITE_CARD: SizeF = SizeF { width: 104.0, height: 166.0 };
/// An Expedition Row card's size.
pub const EXPEDITION_CARD: SizeF = SizeF { width: 96.0, height: 154.0 };
/// A hand card's size.
pub const HAND_CARD: SizeF = SizeF { width: 100.0, height: 160.0 };
/// A small card's size (reports, the shelf, the Favor deck).
pub const SMALL_CARD: SizeF = SizeF { width: 50.0, height: 80.0 };
/// A Favor shown centre-table.
pub const SHOWCASE_CARD: SizeF = SizeF { width: 150.0, height: 240.0 };
/// The Tablet deck's card size.
pub const TABLET_DECK_CARD: SizeF = SizeF { width: 90.0, height: 144.0 };
/// The size of a die.
pub const DIE_SIZE: f32 = 66.0;
/// Where a die waits off the table when it is not in play.
pub const DIE_PARKED: Vector2 = Vector2 { x: -400.0, y: -400.0 };

/// The layout of one table width.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TableLayout {
    /// The table width.
    pub width: f32,
}

impl TableLayout {
    /// The layout for a table width (clamped to at least 1280).
    pub fn new(width: f32) -> TableLayout {
        TableLayout { width: width.max(BASE_WIDTH) }
    }

    /// The width beyond 1280.
    pub fn extra(&self) -> f32 {
        self.width - BASE_WIDTH
    }

    /// The horizontal centre.
    pub fn centre_x(&self) -> f32 {
        self.width / 2.0
    }

    /// The header strip (wordmark, ticker, Journal and Settings).
    pub fn header(&self) -> Rect {
        Rect::new(0.0, 0.0, self.width, 44.0)
    }

    /// The header's pane buttons, right to left: 0 Settings, 1 Journal, 2 Gallery.
    pub fn header_button(&self, from_right: usize) -> Rect {
        Rect::create(self.width - 132.0 - from_right as f32 * 126.0, 5.0, 120.0, 34.0)
    }

    /// The season banner.
    pub fn season_banner(&self) -> Rect {
        Rect::new(self.centre_x() - 470.0, 46.0, self.centre_x() + 470.0, 104.0)
    }

    /// The team ribbons' band.
    pub fn ribbon_band(&self) -> Rect {
        Rect::new(16.0, 108.0, self.width - 16.0, 150.0)
    }

    /// The ribbon of team `index` of `count`.
    pub fn ribbon(&self, index: usize, count: usize) -> Rect {
        let band = self.ribbon_band();
        let w = (band.width() - (count as f32 - 1.0) * 12.0) / count.max(1) as f32;
        let left = band.left + index as f32 * (w + 12.0);
        Rect::new(left, band.top, left + w, band.bottom)
    }

    /// The plate under the Tell and the Site Row.
    pub fn site_plate(&self) -> Rect {
        Rect::new(12.0, 156.0, self.site_slot_centre(4).x + 72.0, 456.0)
    }

    /// The centre of the Tell (the Site deck).
    pub fn tell_centre(&self) -> Vector2 {
        Vector2::new(78.0, 272.0)
    }

    /// The centre of Site Row slot `slot` (0 to 4).
    pub fn site_slot_centre(&self, slot: usize) -> Vector2 {
        Vector2::new(206.0 + self.extra() * 0.12 + slot as f32 * (122.0 + self.extra() * 0.06), 272.0)
    }

    /// The label box under Site Row slot `slot`.
    pub fn site_label(&self, slot: usize) -> Rect {
        let c = self.site_slot_centre(slot);
        Rect::new(c.x - 60.0, 386.0, c.x + 60.0, 452.0)
    }

    /// The plate under the Expedition Row.
    pub fn expedition_plate(&self) -> Rect {
        Rect::new(self.expedition_centre(0).x - 60.0, 156.0, self.width - 12.0, 456.0)
    }

    /// The centre of Expedition Row slot `slot` (0 to 3).
    pub fn expedition_centre(&self, slot: usize) -> Vector2 {
        Vector2::new(self.width - 433.0 + slot as f32 * 112.0, 272.0)
    }

    /// The plate under the Tablet deck and the hand.
    pub fn hand_plate(&self) -> Rect {
        Rect::new(12.0, 462.0, self.hand_bounds().right + 10.0, 696.0)
    }

    /// The centre of the Tablet deck.
    pub fn tablet_deck_centre(&self) -> Vector2 {
        Vector2::new(78.0, 572.0)
    }

    /// The layout bounds of the hand fan.
    pub fn hand_bounds(&self) -> Rect {
        Rect::new(140.0, 470.0, 760.0 + self.extra() * 0.55, 674.0)
    }

    /// The dice tray.
    pub fn dice_tray(&self) -> Rect {
        let right = self.hand_bounds().right;
        Rect::new(right + 20.0, 462.0, right + 266.0, 640.0)
    }

    /// The centre of die `index` (0 to 2) when `count` dice are in play.
    pub fn die_centre(&self, index: usize, count: usize) -> Vector2 {
        let tray = self.dice_tray();
        let step = if count >= 3 { 76.0 } else { 92.0 };
        let first = tray.mid_x() - (count as f32 - 1.0) * step / 2.0;
        Vector2::new(first + index as f32 * step, tray.top + 66.0)
    }

    /// The line under the dice for the dig preview and the Worker stepper.
    pub fn preview_box(&self) -> Rect {
        let tray = self.dice_tray();
        Rect::new(tray.left, 642.0, tray.right, 694.0)
    }

    /// The action buttons' column.
    pub fn button_column(&self) -> Rect {
        Rect::new(self.dice_tray().right + 12.0, 462.0, self.width - 14.0, 694.0)
    }

    /// The action button `index` (two columns, row by row; 0 to 7).
    pub fn button(&self, index: usize) -> Rect {
        let column = self.button_column();
        let w = (column.width() - 8.0) / 2.0;
        let h = 50.0;
        let x = column.left + (index % 2) as f32 * (w + 8.0);
        let y = column.top + (index / 2) as f32 * (h + 8.0);
        Rect::new(x, y, x + w, y + h)
    }

    /// The bottom band.
    pub fn bottom_band(&self) -> Rect {
        Rect::new(12.0, 700.0, self.width - 12.0, 796.0)
    }

    /// The layout bounds of the current team's specialist shelf.
    pub fn shelf_bounds(&self) -> Rect {
        Rect::new(24.0, 708.0, 290.0, 790.0)
    }

    /// The cell of team `index` of `count` in the bottom band's report bar.
    pub fn report_cell(&self, index: usize, count: usize) -> Rect {
        let left = self.shelf_bounds().right + 20.0;
        let right = self.favor_deck_centre().x - 40.0;
        let width = (right - left) / count.max(1) as f32;
        let band = self.bottom_band();
        Rect::new(left + index as f32 * width, band.top + 4.0, left + (index + 1) as f32 * width, band.bottom - 4.0)
    }

    /// The centre of team `index`'s report stack when `count` teams play.
    pub fn report_centre(&self, index: usize, count: usize) -> Vector2 {
        let cell = self.report_cell(index, count);
        Vector2::new(cell.left + SMALL_CARD.width / 2.0 + 4.0, 749.0)
    }

    /// The centre of the Favor deck.
    pub fn favor_deck_centre(&self) -> Vector2 {
        Vector2::new(self.width - 150.0, 749.0)
    }

    /// The centre of the Favor discards.
    pub fn favor_discard_centre(&self) -> Vector2 {
        Vector2::new(self.width - 70.0, 749.0)
    }

    /// Where a drawn Favor is shown, centre-table.
    pub fn showcase_centre(&self) -> Vector2 {
        Vector2::new(self.centre_x(), 330.0)
    }

    /// A tiny area rectangle around a point: stacks and single slots lay their cards out on the centre.
    pub fn point(centre: Vector2) -> RectangleF {
        RectangleF::from_ltrb(centre.x - 1.0, centre.y - 1.0, centre.x + 1.0, centre.y + 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_is_never_narrower_than_its_base() {
        assert_eq!(TableLayout::new(900.0).width, BASE_WIDTH);
    }

    #[test]
    fn the_rows_and_the_buttons_do_not_overlap() {
        let l = TableLayout::new(BASE_WIDTH);
        assert!(l.site_slot_centre(4).x + SITE_CARD.width / 2.0 < l.expedition_centre(0).x - EXPEDITION_CARD.width / 2.0);
        assert!(l.hand_bounds().right < l.dice_tray().left);
        assert!(l.dice_tray().right < l.button_column().left);
        assert!(l.button(5).bottom <= l.button_column().bottom);
    }

    #[test]
    fn the_report_cells_share_the_bar() {
        let l = TableLayout::new(BASE_WIDTH);
        let cells: Vec<Rect> = (0..4).map(|i| l.report_cell(i, 4)).collect();
        assert!((cells[0].width() - cells[3].width()).abs() < 0.01);
        assert!((cells[3].right - (l.favor_deck_centre().x - 40.0)).abs() < 0.01);
    }
}

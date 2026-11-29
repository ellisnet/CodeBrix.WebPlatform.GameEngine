//! Paragraphs in a box over the test double: every character 6 px at size 10 (ascent 8,
//! descent 2, line height 12).

use super::*;
use crate::draw::{DrawCommand, DrawList};
use crate::math::Color;

fn ui() -> FontKey {
    FontKey::new("ui")
}

fn laid(text: &str, width: f32, options: TextBoxOptions) -> TextBoxLayout {
    FixedAdvanceTextLayout::new(["ui"]).layout_box(&ui(), 10.0, text, width, &options)
}

fn lines(l: &TextBoxLayout, text: &str) -> Vec<String> {
    l.lines.iter().map(|line| text[line.text_start..line.text_end].to_string()).collect()
}

fn right_aligned() -> TextBoxOptions {
    TextBoxOptions { align: TextAlign::Right, ..TextBoxOptions::default() }
}

#[test]
fn without_a_width_limit_nothing_wraps() {
    let t = "the quick brown fox";
    let l = laid(t, f32::INFINITY, TextBoxOptions::default());
    assert_eq!(lines(&l, t), vec![t]);
    assert!(l.fits && !l.truncated);
    assert!((l.content_width - 19.0 * 6.0).abs() < 1e-3);
}

#[test]
fn words_wrap_after_spaces_and_the_spaces_at_a_break_do_not_count() {
    let t = "the quick brown fox";
    let l = laid(t, 60.0, TextBoxOptions::default());
    assert_eq!(lines(&l, t), vec!["the quick", "brown fox"]);
    assert_eq!(l.lines[0].width, 54.0);
    assert_eq!(l.lines[1].baseline - l.lines[0].baseline, 12.0);
    assert_eq!(l.lines[0].baseline, 8.0, "the first baseline is the ascent below the box's top");
    assert_eq!(l.height, 8.0 + 2.0 + 12.0);
    assert!(l.fits);
    assert_eq!(l.line_count(), 2);
}

#[test]
fn each_alignment_places_the_lines_in_the_box() {
    let t = "the quick brown fox jumps";
    for (align, x_of_last) in [(TextAlign::Left, 0.0), (TextAlign::Right, 60.0 - 30.0), (TextAlign::Center, 15.0)] {
        let l = laid(t, 60.0, TextBoxOptions { align, ..TextBoxOptions::default() });
        assert_eq!(lines(&l, t), vec!["the quick", "brown fox", "jumps"], "{align:?}");
        assert_eq!(l.lines[2].x, x_of_last, "{align:?}");
        if align == TextAlign::Right {
            for i in 0..3 {
                let b = l.line_bounds(i, 0.0, 0.0).unwrap();
                assert!((b.right() - 60.0).abs() < 1e-4, "line {i} ends at the box's right edge: {b:?}");
                let last = l.line_glyphs(i).last().unwrap();
                assert!((last.destination.right() - 60.0).abs() < 1e-4, "its last glyph too");
            }
        }
    }
}

#[test]
fn trailing_spaces_never_count_towards_alignment() {
    let l = laid("ab   ", 30.0, right_aligned());
    assert_eq!(l.lines.len(), 1);
    assert_eq!((l.lines[0].width, l.lines[0].x), (12.0, 18.0));
}

#[test]
fn no_glyph_lands_outside_the_box() {
    let t = "a wrapped paragraph of several words, some of them long enough";
    for align in [TextAlign::Left, TextAlign::Right, TextAlign::Center] {
        let l = laid(t, 90.0, TextBoxOptions { align, ..TextBoxOptions::default() });
        let ink = l.ink_bounds(0.0, 0.0).unwrap();
        assert!(ink.x >= 0.0 && ink.right() <= 90.0 + 1e-4, "{align:?}: {ink:?}");
        assert!(ink.y >= 0.0 && ink.bottom() <= l.height + 1e-4, "{align:?}: {ink:?}");
    }
}

#[test]
fn a_word_wider_than_the_box_is_broken_inside_itself() {
    let t = "abcdefghijkl";
    let l = laid(t, 30.0, TextBoxOptions::default());
    assert_eq!(lines(&l, t), vec!["abcde", "fghij", "kl"]);
    assert!(l.lines[0].broken_inside_word && !l.lines[2].broken_inside_word);
    assert!(!l.fits, "a broken word does not fit");
    let narrow = laid("ab", 0.0, TextBoxOptions::default());
    assert_eq!(lines(&narrow, "ab"), vec!["a", "b"], "every line holds at least one character");
}

#[test]
fn break_anywhere_wraps_text_without_spaces() {
    let t = "abcdefghijkl";
    let l = laid(t, 30.0, TextBoxOptions { break_anywhere: true, ..TextBoxOptions::default() });
    assert_eq!(lines(&l, t), vec!["abcde", "fghij", "kl"]);
    assert!(l.lines.iter().all(|line| !line.broken_inside_word));
    assert!(l.fits);
}

#[test]
fn a_no_break_space_never_wraps() {
    let t = "aa\u{00A0}bb cc";
    let l = laid(t, 36.0, TextBoxOptions::default());
    assert_eq!(lines(&l, t), vec!["aa\u{00A0}bb", "cc"]);
}

#[test]
fn line_breaks_break_and_crlf_is_one_break() {
    let t = "one\r\ntwo\n\nfour";
    let l = laid(t, f32::INFINITY, TextBoxOptions::default());
    assert_eq!(lines(&l, t), vec!["one", "two", "", "four"]);
    assert_eq!(laid("", 50.0, TextBoxOptions::default()).lines.len(), 1, "an empty text is one empty line");
}

#[test]
fn a_line_limit_cuts_the_text_and_says_where() {
    let t = "the quick brown fox jumps";
    let l = laid(t, 60.0, TextBoxOptions { max_lines: Some(2), ..TextBoxOptions::default() });
    assert_eq!(lines(&l, t), vec!["the quick", "brown fox"]);
    assert!(l.truncated && !l.fits);
    assert_eq!(&t[..l.text_end], "the quick brown fox");
    // A height limit: two lines need 8 + 2 + 12 = 22 px.
    let h = laid(t, 60.0, TextBoxOptions { max_height: Some(22.0), ..TextBoxOptions::default() });
    assert_eq!(h.lines.len(), 2);
    assert!(h.truncated && h.height <= 22.0);
    assert_eq!(laid(t, 60.0, TextBoxOptions { max_height: Some(5.0), ..TextBoxOptions::default() }).lines.len(), 0);
}

#[test]
fn shrink_to_fit_finds_the_largest_size_that_fits() {
    let mut double = FixedAdvanceTextLayout::new(["ui"]);
    let options = TextBoxOptions { max_lines: Some(1), shrink_to_fit: Some(4.0), ..TextBoxOptions::default() };
    // "hello world" is 11 characters: 6.6 px each at size 11 fits 60 px only at 60 / 6.6 = 9.09.
    let l = double.layout_box(&ui(), 20.0, "hello world", 60.0, &options);
    assert!(l.fits && l.lines.len() == 1);
    assert!(l.size <= 60.0 / (11.0 * 0.6) && l.size > 60.0 / (11.0 * 0.6) - 1.0 / 64.0, "{}", l.size);
    assert_eq!((l.size * 64.0).fract(), 0.0, "a multiple of 1/64 px");
    // Already fits: the size as asked.
    assert_eq!(double.layout_box(&ui(), 5.0, "hello world", 60.0, &options).size, 5.0);
    // Cannot fit above the minimum: laid out at the minimum, cut.
    let cut = double.layout_box(&ui(), 20.0, "hello world", 20.0, &TextBoxOptions { shrink_to_fit: Some(8.0), ..options });
    assert_eq!(cut.size, 8.0);
    assert!(!cut.fits && cut.truncated);
}

#[test]
fn missing_characters_are_reported() {
    let mut double = FixedAdvanceTextLayout::new(["ui"]);
    double.known_chars = Some("abc ".chars().collect());
    let l = double.layout_box(&ui(), 10.0, "ab x cz", 100.0, &TextBoxOptions::default());
    assert_eq!(l.missing, vec!['x', 'z']);
}

#[test]
fn bounds_follow_the_corner() {
    let l = laid("the quick brown fox", 60.0, TextBoxOptions::default());
    assert_eq!(l.bounds(10.0, 20.0), RectangleF::new(10.0, 20.0, 60.0, 22.0));
    assert_eq!(l.line_bounds(1, 10.0, 20.0), Some(RectangleF::new(10.0, 32.0, 54.0, 10.0)));
    assert_eq!(l.line_bounds(2, 0.0, 0.0), None);
    let ink = l.ink_bounds(10.0, 20.0).unwrap();
    assert_eq!((ink.x, ink.y), (10.0, 20.0));
}

#[test]
fn the_draw_list_records_a_text_box_and_its_hit_region() {
    let mut list = DrawList::new();
    let options = TextBoxOptions { align: TextAlign::Center, alpha: 2.0, max_height: Some(-3.0), ..TextBoxOptions::default() };
    list.text_box("hello there", 5.0, 6.0, 80.0, &ui(), 10.0, Color::WHITE, options);
    list.text_box("x", f32::NAN, 0.0, 10.0, &ui(), 10.0, Color::WHITE, TextBoxOptions::default());
    let snap = list.publish();
    assert_eq!(snap.commands().len(), 1, "the NaN box is refused");
    let DrawCommand::TextBox(c) = &snap.commands()[0] else { panic!() };
    assert_eq!((c.position, c.width, c.options.alpha, c.options.max_height), (Vector2::new(5.0, 6.0), 80.0, 1.0, Some(0.0)));
    let c = TextBoxCommand { options: TextBoxOptions { max_height: None, ..c.options }, ..c.clone() };
    let l = laid("hello there", 80.0, c.options);
    let mut list = DrawList::new();
    list.hit_region_rect(l.bounds(5.0, 6.0), "para");
    let snap = list.publish();
    assert_eq!(snap.hit_test(40.0, 10.0).map(|r| r.id.as_str()), Some("para"));
    let placed = place_text_box(&c, &l);
    assert_eq!(placed.bounds, l.bounds(5.0, 6.0));
    assert_eq!(placed.glyphs[0].destination.x, l.glyphs[0].destination.x + 5.0);
}

//! The composer over the host double: 0.6 em a character (6 px at size 10), a space 0.25 em.

use super::*;

const FIRE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64" viewBox="0 0 64 64"><path d="M32 6 L58 54 H6Z" fill="none" stroke="#dfbb70" stroke-width="3"/><circle cx="32" cy="40" r="6" fill="#123456"/></svg>"##;

fn font() -> FixedAdvanceCardFont {
    FixedAdvanceCardFont::default()
}

fn area(width: f32, align: CardTextAlign) -> CardTextBox {
    CardTextBox {
        align,
        fill: "#fff".to_string(),
        ..CardTextBox::new(10.0, 20.0, width, 10.0)
    }
}

fn lines(t: &TextSvg, text: &str) -> Vec<String> {
    t.layout
        .lines
        .iter()
        .map(|l| text[l.text_start..l.text_end].to_string())
        .collect()
}

/// Every x and y of a path's data.
fn points(data: &str) -> Vec<(f32, f32)> {
    let numbers: Vec<f32> = data
        .split(|c: char| c.is_ascii_alphabetic() || c == ' ')
        .filter(|s| !s.is_empty())
        .map(|s| s.parse().unwrap())
        .collect();
    numbers.chunks(2).map(|p| (p[0], p[1])).collect()
}

#[test]
fn a_text_box_is_letter_outlines_where_the_layout_put_the_glyphs() {
    let t = compose_text_svg(&font(), "AB", &area(100.0, CardTextAlign::Left)).unwrap();
    // A at x 10, B at 16 (6 px advance); boxes 0.5 .. 5.5 px across, 0 .. 7 px up from the baseline at 20 + 8.
    assert_eq!(
        t.path_data,
        "M10.5 28L15.5 28L15.5 21L10.5 21ZM16.5 28L21.5 28L21.5 21L16.5 21Z"
    );
    assert_eq!(
        t.element,
        format!("<path d=\"{}\" fill=\"#fff\"/>", t.path_data)
    );
    assert!(!t.element.contains("<text"));
    assert_eq!(
        t.layout
            .glyphs
            .iter()
            .map(|g| (g.glyph_id, g.x, g.y))
            .collect::<Vec<_>>(),
        vec![('A' as u32, 0.0, 8.0), ('B' as u32, 6.0, 8.0)]
    );
    assert!(!t.cut && t.missing.is_empty() && t.size == 10.0);
}

#[test]
fn long_text_wraps_and_stays_inside_its_box_in_every_alignment() {
    let text = "a long description that wraps onto several lines";
    for align in [
        CardTextAlign::Left,
        CardTextAlign::Center,
        CardTextAlign::Right,
    ] {
        let t = compose_text_svg(&font(), text, &area(80.0, align)).unwrap();
        assert!(t.layout.lines.len() > 1, "{align:?}");
        for (x, y) in points(&t.path_data) {
            assert!((10.0..=90.0 + 1e-3).contains(&x), "{align:?}: x {x}");
            assert!(
                y >= 20.0 && y <= 20.0 + t.layout.height + 1e-3,
                "{align:?}: y {y}"
            );
        }
        for line in &t.layout.lines {
            let expected = match align {
                CardTextAlign::Left => 0.0,
                CardTextAlign::Center => (80.0 - line.width) / 2.0,
                CardTextAlign::Right => 80.0 - line.width,
            };
            assert!((line.x - expected).abs() < 1e-3, "{align:?}");
        }
    }
    let t = compose_text_svg(
        &font(),
        "the quick brown fox",
        &area(60.0, CardTextAlign::Left),
    )
    .unwrap();
    assert_eq!(
        lines(&t, "the quick brown fox"),
        vec!["the quick", "brown fox"]
    );
}

#[test]
fn shrink_to_fit_or_cut_with_the_flag() {
    let text = "a description far too long for one small box of two lines";
    let mut b = area(60.0, CardTextAlign::Center);
    b.height = Some(22.0); // two lines at size 10
    let cut = compose_text_svg(&font(), text, &b).unwrap();
    assert!(cut.cut && cut.layout.truncated && cut.size == 10.0);
    assert_eq!(cut.layout.lines.len(), 2);
    b.overflow = TextOverflow::ShrinkTo(4.0);
    let shrunk = compose_text_svg(&font(), text, &b).unwrap();
    assert!(
        !shrunk.cut && shrunk.layout.fits && shrunk.size < 10.0 && shrunk.size >= 4.0,
        "{}",
        shrunk.size
    );
    assert!(shrunk.layout.height <= 22.0 + 1e-3);
    b.overflow = TextOverflow::ShrinkTo(9.5);
    let floor = compose_text_svg(&font(), text, &b).unwrap();
    assert!(
        floor.cut && floor.size == 9.5,
        "below the minimum: laid out at the minimum and cut"
    );
}

#[test]
fn missing_glyphs_draw_the_missing_glyph_box_and_are_reported() {
    let f = FixedAdvanceCardFont {
        missing: vec!['☃'],
        ..FixedAdvanceCardFont::default()
    };
    let t = compose_text_svg(&f, "a☃b☃", &area(100.0, CardTextAlign::Left)).unwrap();
    assert_eq!(t.missing, vec!['☃']);
    assert_eq!(
        t.layout
            .glyphs
            .iter()
            .filter(|g| g.glyph_id == 0 && g.is_missing)
            .count(),
        2
    );
    assert_eq!(
        t.path_data.matches('M').count(),
        4,
        "the missing ones are drawn too (their box)"
    );
}

#[test]
fn break_anywhere_for_text_without_spaces() {
    let text = "日本語の文章は空白なしで書かれる";
    let plain = compose_text_svg(&font(), text, &area(30.0, CardTextAlign::Left)).unwrap();
    assert!(
        plain.cut,
        "without break_anywhere the text is one word broken inside itself"
    );
    let b = CardTextBox {
        break_anywhere: true,
        ..area(30.0, CardTextAlign::Left)
    };
    let anywhere = compose_text_svg(&font(), text, &b).unwrap();
    assert!(!anywhere.cut && anywhere.layout.lines.len() > 1);
}

#[test]
fn bad_boxes_and_colours_are_refused() {
    assert!(compose_text_svg(&font(), "x", &CardTextBox::new(0.0, 0.0, 0.0, 10.0)).is_err());
    assert!(compose_text_svg(&font(), "x", &CardTextBox::new(f32::NAN, 0.0, 10.0, 10.0)).is_err());
    assert!(compose_text_svg(
        &font(),
        "x",
        &CardTextBox {
            fill: "red".into(),
            ..CardTextBox::new(0.0, 0.0, 10.0, 10.0)
        }
    )
    .is_err());
    assert!(compose_text_svg(
        &font(),
        "x",
        &CardTextBox {
            fill: "#12345".into(),
            ..CardTextBox::new(0.0, 0.0, 10.0, 10.0)
        }
    )
    .is_err());
    let mut face = CardFace::new("T", None);
    face.accent = "#xyzxyz".into();
    assert!(CardComposer::new(&font()).compose(&face).is_err());
}

#[test]
fn the_composer_writes_the_dotnet_card_with_outlines_and_no_text_element() {
    let f = font();
    let mut face = CardFace::new("Fire", Some(6));
    face.symbol_svg = Some(FIRE.to_string());
    face.description = "An elemental token that burns brightly across several wrapped lines".into();
    face.accent = "#e69a70".into();
    let card = CardComposer::new(&f).compose(&face).unwrap();
    assert!(card
        .svg
        .starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\""));
    assert!(card.svg.contains("viewBox=\"0 0 250 400\"") && card.svg.ends_with("</svg>"));
    assert!(!card.svg.contains("<text"), "every letter is an outline");
    assert!(
        card.svg.contains("fill=\"#182638\" stroke=\"#e69a70\""),
        "the frame in the face's colours"
    );
    // The symbol: nested in its box, recoloured, `none` kept.
    assert!(card
        .svg
        .contains("<svg viewBox=\"0 0 64 64\" x=\"55\" y=\"108\" width=\"140\" height=\"140\">"));
    assert!(
        card.svg.contains("fill=\"none\" stroke=\"#e69a70\"")
            && card
                .svg
                .contains("<circle cx=\"32\" cy=\"40\" r=\"6\" fill=\"#e69a70\"/>")
    );
    assert!(!card.svg.contains("#123456") && !card.svg.contains("#dfbb70"));
    // The description wraps to more than one line inside its box.
    let (l, t, w, h) = CardComposer::DESCRIPTION_BOX;
    assert!(card.description.layout.lines.len() > 1 && !card.description_cut());
    for (x, y) in points(&card.description.path_data) {
        assert!(
            x >= l && x <= l + w + 1e-3 && y >= t && y <= t + h + 1e-3,
            "({x}, {y})"
        );
    }
    assert_eq!(card.value.as_ref().map(|v| v.layout.lines.len()), Some(1));
    assert_eq!(card.title.layout.lines.len(), 1);
    assert!(card.missing.is_empty());
    // The SVG is well-formed (the engine's XML reader reads it).
    let root = parse_xml(&card.svg).unwrap();
    assert_eq!(root.name, "svg");
}

#[test]
fn a_long_title_shrinks_and_wraps_and_a_description_too_long_is_cut_when_asked() {
    let f = font();
    let mut face = CardFace::new("A title much too long for the top of one card", None);
    face.description = "word ".repeat(200);
    face.description_overflow = TextOverflow::Cut;
    let card = CardComposer::new(&f).compose(&face).unwrap();
    assert!(card.title.size < CardComposer::TITLE_SIZE && card.title.layout.lines.len() <= 2);
    assert!(card.value.is_none());
    assert!(card.description_cut() && card.description.size == CardComposer::DESCRIPTION_SIZE);
    face.description_overflow = TextOverflow::ShrinkTo(DESCRIPTION_MIN_SIZE);
    let card = CardComposer::new(&f).compose(&face).unwrap();
    assert!(
        card.description_cut() && card.description.size == DESCRIPTION_MIN_SIZE,
        "even the minimum does not hold it: cut, flagged"
    );
}

#[test]
fn a_symbol_that_is_not_svg_is_refused_and_editor_attributes_are_dropped() {
    let f = font();
    let mut face = CardFace::new("X", None);
    face.symbol_svg = Some("<html/>".into());
    assert!(CardComposer::new(&f).compose(&face).is_err());
    face.symbol_svg = Some("not xml".into());
    assert!(CardComposer::new(&f).compose(&face).is_err());
    face.symbol_svg = Some(r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:inkscape="http://www.inkscape.org/namespaces/inkscape" viewBox="0 0 8 8" inkscape:version="1"><title>a &amp; b</title><rect width="8" height="8" fill="red"/></svg>"#.into());
    let card = CardComposer::new(&f).compose(&face).unwrap();
    assert!(!card.svg.contains("inkscape"));
    assert!(card.svg.contains("<title>a &amp; b</title>"));
    parse_xml(&card.svg).unwrap();
}

#[test]
fn numbers_are_rounded_to_a_hundredth() {
    assert_eq!(number(12.0), "12");
    assert_eq!(number(12.345), "12.35");
    assert_eq!(number(-0.001), "0");
    assert_eq!(number(f32::NAN), "0");
    assert_eq!(number(0.5), "0.5");
}

use super::*;
use crate::draw::text::{FixedAdvanceTextLayout, TEXT_TEXTURE_ID_BASE};
use crate::draw::{CircleOptions, DrawImageFit, DrawList, ImageOptions, ImageRegion, NoFrames, PolygonOptions, RectangleOptions, SubmittedList, TextOptions};
use crate::ids::FontKey;

/// A 200 x 100 playfield shown 2x in a 400 x 300 canvas: bars of 50 above and below.
fn screen() -> PlanScreen {
    PlanScreen::new(400, 300, PresentationTransform::fit(200, 100, 400.0, 300.0))
}

fn output(lists: Vec<(i32, DrawList)>) -> FrameOutput {
    let mut out = FrameOutput { clear_color: Color::BLACK, ..FrameOutput::default() };
    for (z, mut l) in lists {
        out.lists.push(SubmittedList { z_order: z, snapshot: l.publish() });
    }
    out
}

fn no_targets(_: RenderTargetId) -> Option<Size> {
    None
}

fn plan(out: &FrameOutput) -> RenderPlan {
    let mut text = FixedAdvanceTextLayout::new(["ui"]);
    build_render_plan(out, screen(), &NoFrames, &mut text, &no_targets)
}

fn region() -> ImageRegion {
    ImageRegion::new(TextureId(3), RectangleF::new(16.0, 0.0, 16.0, 8.0))
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

#[test]
fn an_empty_frame_is_one_pass_with_the_letterbox_colour_over_the_whole_canvas() {
    let mut out = output(vec![]);
    out.clear_color = Color::rgb(255, 0, 0);
    let p = plan(&out);
    assert_eq!(p.passes.len(), 1);
    assert_eq!(p.passes[0].target, PassTarget::Screen);
    assert_eq!(p.passes[0].clear, None, "the screen is never cleared by the engine's layer");
    let items: Vec<_> = p.items().collect();
    assert_eq!(items.len(), 1);
    let PlanItem::FillRect { rect, color, .. } = items[0] else { panic!("{:?}", items[0]) };
    assert_eq!(*rect, RectangleF::new(0.0, 0.0, 400.0, 300.0));
    assert_eq!(*color, Color::rgb(255, 0, 0).to_linear_straight());
    assert_eq!(p.batches().next().unwrap().scissor, ScissorRect { x: 0, y: 0, width: 400, height: 300 });
}

#[test]
fn a_transparent_clear_colour_draws_nothing_so_layers_under_the_engine_show() {
    let mut out = output(vec![]);
    out.clear_color = Color::TRANSPARENT;
    let p = plan(&out);
    assert_eq!(p.stats.items, 0);
    assert!(p.passes.is_empty());
}

#[test]
fn plain_drawing_is_one_pass_and_one_batch_clipped_to_the_playfield() {
    let mut l = DrawList::new();
    l.image_region(region(), 10.0, 10.0, 16.0, 8.0, ImageOptions::default());
    l.rectangle(50.0, 50.0, 20.0, 10.0, Color::WHITE, RectangleOptions::default());
    l.circle(5.0, 5.0, 3.0, Color::RED, CircleOptions::default());
    let p = plan(&output(vec![(0, l)]));
    assert_eq!(p.passes.len(), 1);
    let batches: Vec<_> = p.batches().collect();
    assert_eq!(batches.len(), 2, "the full-canvas letterbox colour, then the playfield's batch");
    assert_eq!(batches[1].scissor, ScissorRect { x: 0, y: 50, width: 400, height: 200 });
    assert_eq!(batches[1].items.len(), 3);
    assert_eq!(p.stats.items, 4);
}

#[test]
fn an_image_lands_where_the_presentation_puts_its_box() {
    let mut l = DrawList::new();
    l.image_region(region(), 100.0, 50.0, 32.0, 16.0, ImageOptions::default());
    let p = plan(&output(vec![(0, l)]));
    let PlanItem::Image { texture, transform, destination, source, tint } = p.items().nth(1).unwrap() else { panic!() };
    assert_eq!(*texture, PlanTexture::Texture(TextureId(3)));
    assert_eq!(*source, RectangleF::new(16.0, 0.0, 16.0, 8.0));
    let tl = transform.transform_point(Vector2::new(destination.left(), destination.top()));
    let br = transform.transform_point(Vector2::new(destination.right(), destination.bottom()));
    assert!(close(tl.x, 168.0) && close(tl.y, 134.0), "{tl:?}");
    assert!(close(br.x, 232.0) && close(br.y, 166.0), "{br:?}");
    assert_eq!(*tint, Color::WHITE.to_linear_straight());
}

#[test]
fn contain_keeps_the_aspect_and_alpha_multiplies_the_tint() {
    let mut l = DrawList::new();
    l.image_region(region(), 50.0, 50.0, 40.0, 40.0, ImageOptions { fit: DrawImageFit::Contain, alpha: 0.5, ..ImageOptions::default() });
    let p = plan(&output(vec![(0, l)]));
    let PlanItem::Image { destination, tint, .. } = p.items().nth(1).unwrap() else { panic!() };
    assert!(close(destination.width, 40.0) && close(destination.height, 20.0));
    assert!(close(tint[3], 0.5));
}

#[test]
fn rotation_turns_about_the_centre() {
    let mut l = DrawList::new();
    l.rectangle(100.0, 50.0, 20.0, 10.0, Color::WHITE, RectangleOptions { rotation: 90.0, ..RectangleOptions::default() });
    let p = plan(&output(vec![(0, l)]));
    let PlanItem::FillRect { transform, rect, .. } = p.items().nth(1).unwrap() else { panic!() };
    let centre = transform.transform_point(rect.center());
    assert!(close(centre.x, 200.0) && close(centre.y, 150.0));
    let right_end = transform.transform_point(Vector2::new(rect.right(), rect.center().y));
    assert!(close(right_end.x, 200.0) && close(right_end.y, 170.0), "clockwise, y down: {right_end:?}");
}

#[test]
fn transforms_apply_innermost_first_and_pop_restores() {
    let mut l = DrawList::new();
    l.push_transform(Transform2D::translation(Vector2::new(10.0, 0.0)));
    l.push_transform(Transform2D::scale(Vector2::new(2.0, 2.0)));
    l.circle(1.0, 1.0, 1.0, Color::WHITE, CircleOptions::default());
    l.pop_transform();
    l.circle(1.0, 1.0, 1.0, Color::WHITE, CircleOptions::default());
    l.pop_transform();
    l.pop_transform(); // an extra pop is ignored
    l.circle(1.0, 1.0, 1.0, Color::WHITE, CircleOptions::default());
    let p = plan(&output(vec![(0, l)]));
    let centres: Vec<Vector2> = p
        .items()
        .filter_map(|i| match i {
            PlanItem::FillCircle { transform, center, .. } => Some(transform.transform_point(*center)),
            _ => None,
        })
        .collect();
    // scale first, then translate, then the presentation (x2, +50 down).
    assert_eq!(centres, vec![Vector2::new(24.0, 54.0), Vector2::new(22.0, 52.0), Vector2::new(2.0, 52.0)]);
}

#[test]
fn a_clip_starts_a_new_batch_with_its_scissor_and_pop_returns_to_the_playfield() {
    let mut l = DrawList::new();
    l.circle(1.0, 1.0, 1.0, Color::WHITE, CircleOptions::default());
    l.push_clip(RectangleF::new(10.0, 10.0, 20.5, 5.0));
    l.circle(1.0, 1.0, 1.0, Color::WHITE, CircleOptions::default());
    l.pop_clip();
    l.circle(1.0, 1.0, 1.0, Color::WHITE, CircleOptions::default());
    let p = plan(&output(vec![(0, l)]));
    let scissors: Vec<ScissorRect> = p.batches().skip(1).map(|b| b.scissor).collect();
    assert_eq!(
        scissors,
        vec![
            ScissorRect { x: 0, y: 50, width: 400, height: 200 },
            ScissorRect { x: 20, y: 70, width: 41, height: 10 },
            ScissorRect { x: 0, y: 50, width: 400, height: 200 },
        ]
    );
}

#[test]
fn nested_clips_intersect_and_an_empty_clip_draws_nothing() {
    let mut l = DrawList::new();
    l.push_clip(RectangleF::new(0.0, 0.0, 10.0, 10.0));
    l.push_clip(RectangleF::new(5.0, 5.0, 10.0, 10.0));
    l.circle(1.0, 1.0, 1.0, Color::WHITE, CircleOptions::default());
    l.push_clip(RectangleF::new(50.0, 50.0, 10.0, 10.0));
    l.circle(1.0, 1.0, 1.0, Color::WHITE, CircleOptions::default());
    let p = plan(&output(vec![(0, l)]));
    let batches: Vec<_> = p.batches().collect();
    assert_eq!(batches[1].scissor, ScissorRect { x: 10, y: 60, width: 10, height: 10 });
    assert_eq!(batches.len(), 2);
    assert_eq!(p.stats.skipped, 1);
}

#[test]
fn a_clip_under_a_rotation_is_its_bounding_box() {
    let mut l = DrawList::new();
    l.push_transform(Transform2D::rotation_degrees_about(45.0, Vector2::new(50.0, 50.0)));
    l.push_clip(RectangleF::new(40.0, 40.0, 20.0, 20.0));
    l.circle(50.0, 50.0, 1.0, Color::WHITE, CircleOptions::default());
    let p = plan(&output(vec![(0, l)]));
    let s = p.batches().nth(1).unwrap().scissor;
    // the diagonal of the 20-pixel square is 28.28, shown 2x: 56.57 wide around (100, 150)
    assert_eq!((s.x, s.y, s.width, s.height), (71, 121, 58, 58));
}

#[test]
fn blend_changes_start_batches_and_every_list_starts_with_alpha_and_no_transform() {
    let mut a = DrawList::new();
    a.set_blend(BlendMode::Additive);
    a.circle(1.0, 1.0, 1.0, Color::WHITE, CircleOptions::default());
    a.set_blend(BlendMode::Multiply);
    a.circle(1.0, 1.0, 1.0, Color::WHITE, CircleOptions::default());
    a.push_transform(Transform2D::translation(Vector2::new(5.0, 0.0)));
    let mut b = DrawList::new();
    b.circle(1.0, 1.0, 1.0, Color::WHITE, CircleOptions::default());
    let p = plan(&output(vec![(0, a), (1, b)]));
    let blends: Vec<PlanBlend> = p.batches().skip(1).map(|b| b.blend).collect();
    assert_eq!(blends, vec![PlanBlend::Additive, PlanBlend::Multiply, PlanBlend::Alpha]);
    let PlanItem::FillCircle { transform, center, .. } = p.batches().last().unwrap().items[0].clone() else { panic!() };
    assert_eq!(transform.transform_point(center), Vector2::new(2.0, 52.0), "the next list starts fresh");
}

#[test]
fn lists_are_drawn_by_z_then_submission_order() {
    let mut low = DrawList::new();
    low.circle(1.0, 1.0, 1.0, Color::RED, CircleOptions::default());
    let mut high = DrawList::new();
    high.circle(1.0, 1.0, 1.0, Color::GREEN, CircleOptions::default());
    let mut low2 = DrawList::new();
    low2.circle(1.0, 1.0, 1.0, Color::BLUE, CircleOptions::default());
    let p = plan(&output(vec![(5, high), (0, low), (0, low2)]));
    let colours: Vec<[f32; 4]> = p
        .items()
        .filter_map(|i| match i {
            PlanItem::FillCircle { color, .. } => Some(*color),
            _ => None,
        })
        .collect();
    assert_eq!(colours, vec![Color::RED.to_linear_straight(), Color::BLUE.to_linear_straight(), Color::GREEN.to_linear_straight()]);
}

fn targets_64(id: RenderTargetId) -> Option<Size> {
    (id.0 == 7).then_some(Size::new(64, 32))
}

#[test]
fn a_render_target_is_its_own_pass_with_its_clear_and_the_screen_pass_resumes_loading() {
    let mut l = DrawList::new();
    l.circle(1.0, 1.0, 1.0, Color::WHITE, CircleOptions::default());
    l.push_transform(Transform2D::translation(Vector2::new(100.0, 0.0)));
    l.set_blend(BlendMode::Additive);
    l.begin_target(RenderTargetId(7), Some(Color::BLACK));
    l.circle(4.0, 4.0, 2.0, Color::WHITE, CircleOptions::default());
    l.end_target();
    l.set_blend(BlendMode::Multiply);
    l.image_target(RenderTargetId(7), 100.0, 50.0, 200.0, 100.0, ImageOptions::default());
    let mut text = FixedAdvanceTextLayout::new(["ui"]);
    let p = build_render_plan(&output(vec![(0, l)]), screen(), &NoFrames, &mut text, &targets_64);
    let shape: Vec<(PassTarget, Option<[f32; 4]>, usize)> = p.passes.iter().map(|x| (x.target, x.clear, x.batches.len())).collect();
    assert_eq!(
        shape,
        vec![(PassTarget::Screen, None, 2), (PassTarget::Target(RenderTargetId(7)), Some(Color::BLACK.to_linear_premultiplied()), 1), (PassTarget::Screen, None, 1)]
    );
    // inside the target: its own pixels, no transform, alpha blending, a scissor of the target
    let inside = &p.passes[1].batches[0];
    assert_eq!(inside.blend, PlanBlend::Alpha);
    assert_eq!(inside.scissor, ScissorRect { x: 0, y: 0, width: 64, height: 32 });
    let PlanItem::FillCircle { transform, center, .. } = &inside.items[0] else { panic!() };
    assert_eq!(transform.transform_point(*center), Vector2::new(4.0, 4.0));
    // after: the outer transform and blend were restored (the multiply set after it holds: a
    // target's premultiplied texels take the premultiplied multiply)
    let after = &p.passes[2].batches[0];
    assert_eq!(after.blend, PlanBlend::PremultipliedMultiply);
    let PlanItem::Image { texture, source, transform, destination, .. } = &after.items[0] else { panic!() };
    assert_eq!(*texture, PlanTexture::Target(RenderTargetId(7)));
    assert_eq!(*source, RectangleF::new(0.0, 0.0, 64.0, 32.0));
    let tl = transform.transform_point(Vector2::new(destination.left(), destination.top()));
    assert_eq!(tl, Vector2::new(200.0, 50.0), "the outer translation is back in force");
    assert_eq!(p.targets.get(&RenderTargetId(7)), Some(&Size::new(64, 32)));
}

#[test]
fn a_target_drawn_under_alpha_is_premultiplied() {
    let mut l = DrawList::new();
    l.image_target(RenderTargetId(7), 100.0, 50.0, 200.0, 100.0, ImageOptions { alpha: 0.5, ..ImageOptions::default() });
    let mut text = FixedAdvanceTextLayout::new(["ui"]);
    let p = build_render_plan(&output(vec![(0, l)]), screen(), &NoFrames, &mut text, &targets_64);
    let batch = p.batches().nth(1).unwrap();
    assert_eq!(batch.blend, PlanBlend::PremultipliedAlpha);
    let PlanItem::Image { tint, .. } = &batch.items[0] else { panic!() };
    assert!(close(tint[0], 0.5) && close(tint[3], 0.5));
}

#[test]
fn a_target_is_never_drawn_into_itself_and_an_unknown_target_drops_its_drawing() {
    let mut l = DrawList::new();
    l.begin_target(RenderTargetId(7), None);
    l.image_target(RenderTargetId(7), 1.0, 1.0, 2.0, 2.0, ImageOptions::default());
    l.end_target();
    l.begin_target(RenderTargetId(9), Some(Color::BLACK));
    l.circle(1.0, 1.0, 1.0, Color::WHITE, CircleOptions::default());
    l.begin_target(RenderTargetId(7), None);
    l.circle(1.0, 1.0, 1.0, Color::WHITE, CircleOptions::default());
    l.end_target();
    l.end_target();
    l.circle(1.0, 1.0, 1.0, Color::WHITE, CircleOptions::default());
    l.end_target(); // without a begin: ignored
    let mut text = FixedAdvanceTextLayout::new(["ui"]);
    let p = build_render_plan(&output(vec![(0, l)]), screen(), &NoFrames, &mut text, &targets_64);
    assert_eq!(p.stats.items, 2, "the letterbox and the last circle");
    assert!(!p.targets.contains_key(&RenderTargetId(9)));
}

#[test]
fn a_list_that_ends_inside_a_target_ends_it() {
    let mut a = DrawList::new();
    a.begin_target(RenderTargetId(7), None);
    a.circle(1.0, 1.0, 1.0, Color::WHITE, CircleOptions::default());
    let mut b = DrawList::new();
    b.circle(1.0, 1.0, 1.0, Color::WHITE, CircleOptions::default());
    let mut text = FixedAdvanceTextLayout::new(["ui"]);
    let p = build_render_plan(&output(vec![(0, a), (1, b)]), screen(), &NoFrames, &mut text, &targets_64);
    assert_eq!(p.passes.last().unwrap().target, PassTarget::Screen);
}

#[test]
fn rectangles_draw_fill_then_outline_and_rounded_ones_become_triangles_and_lines() {
    let mut l = DrawList::new();
    l.rectangle(50.0, 50.0, 20.0, 10.0, Color::WHITE, RectangleOptions { stroke: Color::RED, stroke_width: 2.0, ..RectangleOptions::default() });
    l.rectangle(50.0, 50.0, 20.0, 10.0, Color::TRANSPARENT, RectangleOptions { stroke: Color::RED, stroke_width: 2.0, ..RectangleOptions::default() });
    l.rectangle(50.0, 50.0, 20.0, 10.0, Color::WHITE, RectangleOptions { corner_radius: 3.0, stroke: Color::RED, stroke_width: 1.0, ..RectangleOptions::default() });
    let p = plan(&output(vec![(0, l)]));
    let items: Vec<&PlanItem> = p.items().skip(1).collect();
    assert!(matches!(items[0], PlanItem::FillRect { .. }));
    assert!(matches!(items[1], PlanItem::StrokeRect { thickness, .. } if *thickness == 2.0));
    assert!(matches!(items[2], PlanItem::StrokeRect { .. }), "no fill for a transparent fill colour");
    let points = 4 * (ROUNDED_CORNER_SEGMENTS + 1);
    let triangles = items.iter().filter(|i| matches!(i, PlanItem::Triangle { .. })).count();
    let lines = items.iter().filter(|i| matches!(i, PlanItem::Line { .. })).count();
    assert_eq!((triangles, lines), (points - 2, points));
}

#[test]
fn rounded_corner_points_stay_inside_the_rectangle_and_the_radius_is_capped() {
    let r = RectangleF::new(0.0, 0.0, 20.0, 10.0);
    let points = rounded_rect_points(r, 50.0);
    assert!(points.iter().all(|p| p.x >= -1e-4 && p.x <= 20.0001 && p.y >= -1e-4 && p.y <= 10.0001));
    assert!(points.iter().any(|p| close(p.y, 0.0)) && points.iter().any(|p| close(p.x, 20.0)));
    assert_eq!(rounded_rect_points(r, 0.0).len(), 4);
}

#[test]
fn polygons_are_cut_into_triangles_and_close_their_outline() {
    let mut l = DrawList::new();
    let pts = [Vector2::new(0.0, 0.0), Vector2::new(10.0, 0.0), Vector2::new(10.0, 10.0), Vector2::new(0.0, 10.0)];
    l.polygon(&pts, Color::WHITE, PolygonOptions { stroke: Color::RED, stroke_width: 1.0, ..PolygonOptions::default() });
    let p = plan(&output(vec![(0, l)]));
    let items: Vec<&PlanItem> = p.items().skip(1).collect();
    assert_eq!(items.len(), 2 + 4);
    let tris: Vec<[Vector2; 3]> = items[..2].iter().map(|i| match i { PlanItem::Triangle { points, .. } => *points, other => panic!("{other:?}") }).collect();
    assert_eq!(tris, triangulate(&pts));
    assert!(close(area(&tris), 100.0));
    let PlanItem::Line { from, to, .. } = items[5] else { panic!() };
    assert_eq!((*from, *to), (pts[3], pts[0]));
    assert!(fan(&pts[..2]).is_empty() && closed_edges(&pts[..1]).is_empty());
}

#[test]
fn circles_lines_and_degenerate_shapes() {
    let mut l = DrawList::new();
    l.circle(5.0, 5.0, 3.0, Color::WHITE, CircleOptions { stroke: Color::RED, stroke_width: 1.0, ..CircleOptions::default() });
    l.circle(5.0, 5.0, 0.0, Color::WHITE, CircleOptions::default());
    l.line(Vector2::new(0.0, 0.0), Vector2::new(5.0, 0.0), Color::WHITE, 2.0, 1.0);
    l.line(Vector2::new(0.0, 0.0), Vector2::new(5.0, 0.0), Color::WHITE, 0.0, 1.0);
    l.rectangle(1.0, 1.0, 0.0, 4.0, Color::WHITE, RectangleOptions::default());
    let p = plan(&output(vec![(0, l)]));
    let items: Vec<&PlanItem> = p.items().skip(1).collect();
    assert!(matches!(items[0], PlanItem::FillCircle { radius, .. } if *radius == 3.0));
    assert!(matches!(items[1], PlanItem::StrokeCircle { thickness, .. } if *thickness == 1.0));
    assert!(matches!(items[2], PlanItem::Line { thickness, .. } if *thickness == 2.0));
    assert_eq!(items.len(), 3);
    assert_eq!(p.stats.skipped, 3);
}

#[test]
fn text_is_glyph_images_placed_by_the_shared_arithmetic() {
    let mut l = DrawList::new();
    l.text("ab", 100.0, 50.0, &FontKey::new("ui"), 10.0, Color::WHITE, TextOptions::default());
    l.text("ab", 100.0, 50.0, &FontKey::new("missing"), 10.0, Color::WHITE, TextOptions::default());
    let p = plan(&output(vec![(0, l)]));
    let glyphs: Vec<&PlanItem> = p.items().skip(1).collect();
    assert_eq!(glyphs.len(), 2, "two characters of the known font; the unknown font draws nothing");
    let PlanItem::Image { texture, transform, destination, .. } = glyphs[0] else { panic!() };
    assert!(matches!(texture, PlanTexture::Glyphs(id) if id.0 >= TEXT_TEXTURE_ID_BASE));
    // centred: the line is 12 wide (0.6 * 10 per character), so it starts 6 left of x = 100
    let left = transform.transform_point(Vector2::new(destination.left(), 0.0)).x;
    assert!(close(left, 2.0 * 94.0), "{left}");
}

#[test]
fn nearest_filtering_follows_the_frame_output() {
    let mut out = output(vec![]);
    out.filter = RenderScalingFilter::NearestNeighbor;
    assert!(plan(&out).nearest_filtering);
    assert!(!plan(&output(vec![])).nearest_filtering);
}

#[test]
fn scissors_round_outwards_and_stay_inside_the_target() {
    assert_eq!(ScissorRect::covering(RectangleF::new(-5.0, 1.5, 20.0, 2.0), 10, 10), Some(ScissorRect { x: 0, y: 1, width: 10, height: 3 }));
    assert_eq!(ScissorRect::covering(RectangleF::new(20.0, 0.0, 5.0, 5.0), 10, 10), None);
    assert_eq!(ScissorRect::covering(RectangleF::new(f32::NAN, 0.0, 5.0, 5.0), 10, 10), None);
}

#[test]
fn the_presentation_matrix_maps_the_playfield_into_its_destination() {
    let m = presentation_matrix(&PresentationTransform::fit(200, 100, 400.0, 300.0));
    assert_eq!(m.transform_point(Vector2::new(0.0, 0.0)), Vector2::new(0.0, 50.0));
    assert_eq!(m.transform_point(Vector2::new(200.0, 100.0)), Vector2::new(400.0, 250.0));
}

#[test]
fn the_playfield_scissor_never_reaches_into_a_letterbox_bar() {
    // 200 x 100 in a 401 x 300 canvas: scale 2.005, the picture from y 49.75 (unsnapped) to 250.25.
    let screen = PlanScreen::new(401, 300, PresentationTransform::fit(200, 100, 401.0, 300.0));
    assert!((screen.presentation.destination.y - 49.75).abs() < 1e-3);
    let mut l = DrawList::new();
    // A sprite whose top half hangs over the playfield's top edge.
    l.rectangle(100.0, 0.0, 20.0, 20.0, Color::WHITE, RectangleOptions::default());
    let mut text = FixedAdvanceTextLayout::new(["ui"]);
    let p = build_render_plan(&output(vec![(0, l)]), screen, &NoFrames, &mut text, &no_targets);
    let s = p.passes[0].batches.last().unwrap().scissor;
    // Row 49 is three quarters bar and row 250 a quarter: neither is drawn into.
    assert_eq!((s.y, s.y + s.height), (50, 250), "scissor {s:?}");
    // A game's own clip reaching past the playfield is cut to the same whole pixels.
    let mut l = DrawList::new();
    l.push_clip(RectangleF::new(-10.0, -10.0, 300.0, 300.0));
    l.rectangle(100.0, 0.0, 20.0, 20.0, Color::WHITE, RectangleOptions::default());
    l.pop_clip();
    let p = build_render_plan(&output(vec![(0, l)]), screen, &NoFrames, &mut text, &no_targets);
    let s = p.passes[0].batches.last().unwrap().scissor;
    assert_eq!((s.y, s.y + s.height), (50, 250), "scissor {s:?}");
}

#[test]
fn scissors_inside_round_inwards() {
    assert_eq!(ScissorRect::inside(RectangleF::new(0.25, 49.75, 10.5, 200.5), 100, 300), Some(ScissorRect { x: 1, y: 50, width: 9, height: 200 }));
    assert_eq!(ScissorRect::inside(RectangleF::new(0.2, 0.2, 0.6, 0.6), 10, 10), None, "no whole pixel inside");
    assert_eq!(ScissorRect::inside(RectangleF::new(0.0, 0.0, 400.0, 300.0), 400, 300), Some(ScissorRect { x: 0, y: 0, width: 400, height: 300 }));
}

#[test]
fn a_target_drawn_under_each_blend_takes_the_premultiplied_preset_and_its_tint() {
    let tint = Color::WHITE;
    for (mode, want_blend) in [(BlendMode::Alpha, PlanBlend::PremultipliedAlpha), (BlendMode::Additive, PlanBlend::PremultipliedAdditive), (BlendMode::Multiply, PlanBlend::PremultipliedMultiply)] {
        let mut l = DrawList::new();
        l.set_blend(mode);
        l.image_target(RenderTargetId(7), 100.0, 50.0, 64.0, 64.0, ImageOptions { alpha: 0.5, tint, ..ImageOptions::default() });
        let mut text = FixedAdvanceTextLayout::new(["ui"]);
        let p = build_render_plan(&output(vec![(0, l)]), screen(), &NoFrames, &mut text, &targets_64);
        let b = p.batches().last().unwrap();
        assert_eq!(b.blend, want_blend, "{mode:?}");
        let PlanItem::Image { texture, tint, .. } = &b.items[0] else { panic!() };
        assert_eq!(*texture, PlanTexture::Target(RenderTargetId(7)));
        match mode {
            // Premultiplied: a half-alpha white tint scales all four channels by 0.5.
            BlendMode::Alpha | BlendMode::Additive => assert_eq!(*tint, [0.5, 0.5, 0.5, 0.5], "{mode:?}"),
            // A multiply: alpha 1 (the command's alpha does not fade a multiply).
            BlendMode::Multiply => assert_eq!(*tint, [1.0, 1.0, 1.0, 1.0]),
        }
    }
    // A plain image keeps the straight presets.
    let mut l = DrawList::new();
    l.set_blend(BlendMode::Additive);
    l.image_region(region(), 100.0, 50.0, 16.0, 8.0, ImageOptions::default());
    let p = plan(&output(vec![(0, l)]));
    assert_eq!(p.batches().last().unwrap().blend, PlanBlend::Additive);
}

#[test]
fn a_thick_rounded_outline_stays_inside_the_rectangle() {
    let mut l = DrawList::new();
    // A 10 x 10 box (45..55 on both axes) with an 8-wide outline: capped to 5 (half the side).
    l.rectangle(50.0, 50.0, 10.0, 10.0, Color::TRANSPARENT, RectangleOptions { stroke: Color::WHITE, stroke_width: 8.0, corner_radius: 3.0, ..RectangleOptions::default() });
    let screen = PlanScreen::new(200, 100, PresentationTransform::fit(200, 100, 200.0, 100.0));
    let mut text = FixedAdvanceTextLayout::new(["ui"]);
    let p = build_render_plan(&output(vec![(0, l)]), screen, &NoFrames, &mut text, &no_targets);
    let (mut left, mut right) = (f32::MAX, f32::MIN);
    for i in p.items() {
        if let PlanItem::Line { from, to, thickness, .. } = i {
            assert!(close(*thickness, 5.0), "{thickness}");
            if (from.x - to.x).abs() < 1e-3 {
                left = left.min(from.x - thickness / 2.0);
                right = right.max(from.x + thickness / 2.0);
            }
        }
    }
    assert!(left >= 45.0 - 1e-3 && right <= 55.0 + 1e-3, "the outline spans {left}..{right}, the rectangle 45..55");
}

fn inside_triangle(t: &[Vector2; 3], p: Vector2) -> bool {
    let s = |a: Vector2, b: Vector2| (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x);
    let (d1, d2, d3) = (s(t[0], t[1]), s(t[1], t[2]), s(t[2], t[0]));
    !((d1 < 0.0 || d2 < 0.0 || d3 < 0.0) && (d1 > 0.0 || d2 > 0.0 || d3 > 0.0))
}

fn area(tris: &[[Vector2; 3]]) -> f32 {
    tris.iter().map(|t| ((t[1].x - t[0].x) * (t[2].y - t[0].y) - (t[2].x - t[0].x) * (t[1].y - t[0].y)).abs() / 2.0).sum()
}

#[test]
fn a_concave_polygon_is_filled_exactly_inside_its_outline() {
    // A chevron, concave at (5, 5): (5, 3) is above its notch, outside; (5, 7) inside.
    let chevron = [Vector2::new(0.0, 0.0), Vector2::new(5.0, 5.0), Vector2::new(10.0, 0.0), Vector2::new(5.0, 10.0)];
    let fanned = fan(&chevron);
    assert!(fanned.iter().any(|t| inside_triangle(t, Vector2::new(5.0, 3.0))), "the old fan fills the notch");
    for points in [chevron.to_vec(), chevron.iter().rev().copied().collect::<Vec<_>>()] {
        let tris = triangulate(&points);
        assert_eq!(tris.len(), 2);
        assert!(!tris.iter().any(|t| inside_triangle(t, Vector2::new(5.0, 3.0))), "the notch is not filled");
        assert!(tris.iter().any(|t| inside_triangle(t, Vector2::new(5.0, 7.0))));
        assert!(close(area(&tris), 25.0), "the chevron's area: {}", area(&tris));
    }
    // An L shape (6 points), a star (10), a convex hexagon: the area is the polygon's.
    let l_shape = [Vector2::new(0.0, 0.0), Vector2::new(4.0, 0.0), Vector2::new(4.0, 1.0), Vector2::new(1.0, 1.0), Vector2::new(1.0, 3.0), Vector2::new(0.0, 3.0)];
    assert!(close(area(&triangulate(&l_shape)), 6.0));
    let star: Vec<Vector2> = (0..10).map(|i| {
        let r = if i % 2 == 0 { 10.0 } else { 4.0 };
        let a = (i as f32 * 36.0).to_radians();
        Vector2::new(r * a.sin(), -r * a.cos())
    }).collect();
    let tris = triangulate(&star);
    assert_eq!(tris.len(), 8);
    assert!(!tris.iter().any(|t| inside_triangle(t, Vector2::new(0.0, -8.0) * 1.0 + Vector2::new(3.5, 0.0))), "between two points of the star stays empty");
    // Straight corners and repeated points add nothing; no area gives no triangle.
    let square = [Vector2::new(0.0, 0.0), Vector2::new(1.0, 0.0), Vector2::new(2.0, 0.0), Vector2::new(2.0, 0.0), Vector2::new(2.0, 2.0), Vector2::new(0.0, 2.0)];
    assert!(close(area(&triangulate(&square)), 4.0));
    assert!(triangulate(&[Vector2::ZERO, Vector2::ONE, Vector2::new(2.0, 2.0)]).is_empty());
}

#[test]
fn a_concave_polygon_command_draws_its_triangulation() {
    let mut l = DrawList::new();
    let chevron = [Vector2::new(0.0, 0.0), Vector2::new(5.0, 5.0), Vector2::new(10.0, 0.0), Vector2::new(5.0, 10.0)];
    l.polygon(&chevron, Color::WHITE, PolygonOptions::default());
    let p = plan(&output(vec![(0, l)]));
    let tris: Vec<[Vector2; 3]> = p.items().filter_map(|i| match i { PlanItem::Triangle { points, .. } => Some(*points), _ => None }).collect();
    assert_eq!(tris, triangulate(&chevron));
}


#[test]
fn a_text_box_draws_its_wrapped_lines_inside_the_box() {
    let mut l = DrawList::new();
    let options = crate::draw::TextBoxOptions { align: crate::draw::TextAlign::Right, ..Default::default() };
    l.text_box("the quick brown fox", 10.0, 20.0, 60.0, &FontKey::new("ui"), 10.0, Color::WHITE, options);
    l.text_box("never drawn", 10.0, 20.0, 60.0, &FontKey::new("no such font"), 10.0, Color::WHITE, options);
    let p = plan(&output(vec![(0, l)]));
    let glyphs: Vec<RectangleF> = p
        .items()
        .filter_map(|i| match i {
            PlanItem::Image { texture: PlanTexture::Glyphs(t), destination, .. } if t.0 == u32::MAX => Some(*destination),
            _ => None,
        })
        .collect();
    assert_eq!(glyphs.len(), 16, "every letter of both lines, no space");
    for g in &glyphs {
        assert!(g.x >= 10.0 && g.right() <= 70.0 + 1e-4 && g.y >= 20.0 && g.bottom() <= 20.0 + 22.0 + 1e-4, "{g:?}");
    }
    let right = glyphs.iter().map(|g| g.right()).fold(0.0, f32::max);
    assert!((right - 70.0).abs() < 1e-4, "right-aligned lines end at the box's right edge");
}

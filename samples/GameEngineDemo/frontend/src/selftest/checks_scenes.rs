//! Scenes: the world the engine draws (tiles of both layers, the sprite), gravity and collisions (the runner lands on
//! the ground and a block stops it), the animation, the camera following, parallax, wrapping, a trigger, the debug
//! collision boxes, zoom and split views - with REAL keys; and the coordinate-system test: in each of the seven
//! systems a REAL click on a cell's drawn centre picks that cell.

use codebrix_gameengine::browser::GameHost;
use codebrix_gameengine::draw::DrawCommand;
use codebrix_gameengine::math::{Point, Vector2};
use codebrix_gameengine::scene::CoordinateSystemType;
use codebrix_gameengine::Engine;

use super::probe::client_point;
use super::{action, verdict, wait_for, Report, Shown, BOX_ID};
use crate::demo::Demo;
use crate::games::coordinates::{self, CoordinatesGame};
use crate::games::scenes::{self, ScenesGame, BLOCK_COLUMN};
use crate::web;

fn g<R: Default>(host: &GameHost, f: impl FnOnce(&mut ScenesGame, &mut Engine) -> R) -> R {
    host.with_game(|g: &mut ScenesGame, e| f(g, e)).unwrap_or_default()
}

/// The world's draw commands of the last frame (z 0).
fn world(e: &Engine) -> Vec<DrawCommand> {
    e.frame_output().lists.iter().filter(|l| l.z_order == 0).flat_map(|l| l.snapshot.commands().to_vec()).collect()
}

fn runner(host: &GameHost) -> Vector2 {
    g(host, |g, e| g.world.and_then(|w| e.managers.sprites.get(w.runner)).map(|s| s.position()).unwrap_or_default())
}

/// Runs the group.
pub async fn run(report: &mut Report, demo: Demo, mut shown: Shown) {
    let host = GameHost::with_game_factory(scenes::configuration(), demo.host_options(), |e| {
        let mut game = ScenesGame::default();
        if let Some(frames) = scenes::load_sheet(e) {
            game.world = scenes::build_world(e, frames);
        }
        game
    });
    let _ = demo.add_font(&host).await;
    shown.show(&host).await;
    if let Some((x, y)) = client_point(&host, BOX_ID, 160.0, 40.0) {
        action(&format!("click {x:.1} {y:.1}"));
    }
    wait_for(5.0, || g(&host, |g, _| g.started.is_some())).await;

    report
        .run("scenes: the engine draws the world", async {
            web::sleep_ms(200.0).await;
            let (images, clips) = g(&host, |_, e| {
                let w = world(e);
                (w.iter().filter(|c| matches!(c, DrawCommand::Image(_))).count(), w.iter().filter(|c| matches!(c, DrawCommand::PushClip(_))).count())
            });
            let built = g(&host, |g, _| g.world.is_some());
            verdict(built && images > 60 && clips == 1, format!("world built (made over the host's engine by with_game_factory) {built}; {images} images (tiles of both layers and the runner) inside {clips} view clip"))
        })
        .await;

    report
        .run("scenes: gravity, and the ground holds the runner", async {
            web::sleep_ms(1500.0).await;
            let a = runner(&host);
            web::sleep_ms(300.0).await;
            let b = runner(&host);
            verdict(a.y > scenes::START.1 + 2.0 && (a.y - b.y).abs() < 0.01 && a.y < 10.0, format!("fell from y {} to {:.2}; 0.3 s later {:.2} (row 10 is the ground)", scenes::START.1, a.y, b.y))
        })
        .await;

    report
        .run("scenes: the runner's animation moves on", async {
            let mut seen = Vec::new();
            for _ in 0..8 {
                let f = g(&host, |g, e| g.world.and_then(|w| e.managers.sprites.get(w.runner)).map(|s| (s.frame().x, s.frame().y)));
                if let Some(f) = f {
                    if !seen.contains(&f) {
                        seen.push(f);
                    }
                }
                web::sleep_ms(50.0).await;
            }
            verdict(seen.len() == 3, format!("frames seen over 0.4 s (three frames, 0.12 s each): {seen:?}"))
        })
        .await;

    report
        .run("scenes: a real key runs the runner into a block; the camera follows; a trigger reports", async {
            let x0 = runner(&host).x;
            let cam0 = g(&host, |g, e| g.world.and_then(|w| e.managers.views.view(w.view)).map(|v| v.camera().position_px().x).unwrap_or(0.0));
            action("key ArrowRight 2200");
            web::sleep_ms(2600.0).await;
            let x1 = runner(&host).x;
            let cam1 = g(&host, |g, e| g.world.and_then(|w| e.managers.views.view(w.view)).map(|v| v.camera().position_px().x).unwrap_or(0.0));
            let coins = g(&host, |g, _| g.coins);
            verdict(x1 > x0 + 4.0 && x1 < BLOCK_COLUMN as f32 && cam1 > cam0 && coins >= 1, format!("x {x0:.2} -> {x1:.2} (the block is at column {BLOCK_COLUMN}); camera x {cam0:.0} -> {cam1:.0} px; trigger contacts with the coin {coins}"))
        })
        .await;

    report
        .run("scenes: parallax and wrapping of the far layer", async {
            let (wraps, shift, cam) = g(&host, |g, e| {
                let Some(w) = g.world else { return (false, 0.0, 0.0) };
                let (Some(back), Some(ground)) = (e.managers.scenes.layer(w.back), e.managers.scenes.layer(w.ground)) else { return (false, 0.0, 0.0) };
                let Some(v) = e.managers.views.view(w.view) else { return (false, 0.0, 0.0) };
                let a = v.world_px_to_screen_px(back, Vector2::ZERO).x;
                let b = v.world_px_to_screen_px(ground, Vector2::ZERO).x;
                (back.wrap_horizontally(), a - b, v.camera().position_px().x)
            });
            verdict(wraps && cam > 0.0 && (shift - cam * 0.5).abs() < 1.0, format!("the far layer wraps {wraps}; it is drawn {shift:.1} px right of the ground layer with the camera at {cam:.1} px (parallax 0.5: half of it)"))
        })
        .await;

    report
        .run("scenes: a real key jumps", async {
            let y0 = runner(&host).y;
            action("key Space 80");
            let up = wait_for(2.0, || runner(&host).y < y0 - 1.0).await;
            web::sleep_ms(1500.0).await;
            let back = runner(&host).y;
            verdict(up && (back - y0).abs() < 0.05, format!("y {y0:.2}; rose above {:.2}; landed again at {back:.2}", y0 - 1.0))
        })
        .await;

    report
        .run("scenes: debug collision boxes (key B)", async {
            let before = g(&host, |_, e| world(e).iter().filter(|c| matches!(c, DrawCommand::Rectangle(_))).count());
            action("key KeyB 60");
            let shown = wait_for(2.0, || g(&host, |g, e| g.world.and_then(|w| e.managers.scenes.layer(w.ground)).map(|l| l.show_collision_boxes()).unwrap_or(false))).await;
            web::sleep_ms(150.0).await;
            let after = g(&host, |_, e| world(e).iter().filter(|c| matches!(c, DrawCommand::Rectangle(_))).count());
            action("key KeyB 60");
            verdict(shown && after > before + 10, format!("boxes shown {shown}; outline rectangles in the world {before} -> {after}"))
        })
        .await;

    report
        .run("scenes: zoom (key Z held)", async {
            let z0 = g(&host, |g, e| g.world.and_then(|w| e.managers.views.view(w.view)).map(|v| v.viewport().zoom()).unwrap_or(0.0));
            action("key KeyZ 600");
            web::sleep_ms(900.0).await;
            let z1 = g(&host, |g, e| g.world.and_then(|w| e.managers.views.view(w.view)).map(|v| v.viewport().zoom()).unwrap_or(0.0));
            verdict(z1 > z0 * 1.3, format!("zoom {z0:.2} -> {z1:.2}"))
        })
        .await;

    report
        .run("scenes: split views (key V)", async {
            action("key KeyV 60");
            let split = wait_for(2.0, || g(&host, |g, _| g.split.is_some())).await;
            web::sleep_ms(150.0).await;
            let clips: Vec<f32> = g(&host, |_, e| world(e).iter().filter_map(|c| if let DrawCommand::PushClip(r) = c { Some(r.width) } else { None }).collect());
            action("key KeyV 60");
            let joined = wait_for(2.0, || g(&host, |g, _| g.split.is_none())).await;
            verdict(split && clips == vec![160.0, 160.0] && joined, format!("split {split}: view clips {clips:?}; joined again {joined}"))
        })
        .await;
    shown.hide();

    // ---- the coordinate-system test ----
    let host = GameHost::with_options(coordinates::configuration(), CoordinatesGame::default(), demo.host_options());
    let _ = demo.add_font(&host).await;
    shown.show(&host).await;
    wait_for(3.0, || host.with_game(|g: &mut CoordinatesGame, _| g.layers.len() == 7).unwrap_or(false)).await;
    let mut results = Vec::new();
    for (i, kind) in CoordinateSystemType::ALL.iter().enumerate() {
        host.with_game(|g: &mut CoordinatesGame, e| g.show(e, i));
        web::sleep_ms(120.0).await;
        let mut ok = true;
        for cell in [Point::new(2, 1), Point::new(0, 4), Point::new(4, 3)] {
            let Some(at) = host.with_game(|g: &mut CoordinatesGame, e| g.cell_on_screen(e, cell)).flatten() else {
                ok = false;
                continue;
            };
            let Some((x, y)) = client_point(&host, BOX_ID, at.x, at.y) else {
                ok = false;
                continue;
            };
            host.with_game(|g: &mut CoordinatesGame, _| g.picked = None);
            action(&format!("click {x:.1} {y:.1}"));
            let got = wait_for(2.0, || host.with_game(|g: &mut CoordinatesGame, _| g.picked.is_some()).unwrap_or(false)).await;
            let picked = host.with_game(|g: &mut CoordinatesGame, _| g.picked).flatten();
            if !(got && picked == Some((*kind, cell))) {
                ok = false;
                results.push(format!("{}: clicked {},{} picked {:?}", kind.name(), cell.x, cell.y, picked));
            }
        }
        if ok {
            results.push(format!("{} ok", kind.name()));
        }
    }
    let all = results.iter().filter(|r| r.ends_with(" ok")).count() == 7;
    report.check("coordinates: a real click picks the cell drawn there, in all seven systems", if all { Ok(results.join("; ")) } else { Err(results.join("; ")) });
    shown.hide();
}

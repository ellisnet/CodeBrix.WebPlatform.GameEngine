//! Maps, assets and Mode B: the asset loader's progress on the loading screen, the Tiled import (layers, the object
//! layer as data, collisions from tile properties), the platformer played with REAL keys to its goal; and the
//! pixel-frame presenter's frames at their tic rate, uploaded and shown, in both formats.

use std::future::Future;

use codebrix_gameengine::browser::GameHost;

use super::probe::{client_point, pixels_after_frame};
use super::{action, verdict, wait_for, Report, Shown, BOX_ID};
use crate::demo::Demo;
use crate::games::pixel_frames::{self, PixelGame, TIC_RATE};
use crate::games::platformer::{self, Platformer};
use crate::pages::platformer::load_level;
use crate::web;

fn g<R: Default>(host: &GameHost, f: impl FnOnce(&mut Platformer) -> R) -> R {
    host.with_game(|g: &mut Platformer, _| f(g)).unwrap_or_default()
}

/// Runs the group.
pub async fn run(report: &mut Report, demo: Demo, mut shown: Shown) {
    let host = GameHost::with_options(platformer::configuration(), Platformer::default(), demo.host_options());
    let _ = demo.add_font(&host).await;
    shown.show(&host).await;

    // The loading screen: the loader's progress, sampled while it loads (each file slowed by 300 ms).
    let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::<f64>::new()));
    let sampler = {
        let (host, seen) = (host.clone(), seen.clone());
        async move {
            for _ in 0..60 {
                let p = g(&host, |g| g.progress);
                if seen.borrow().last() != Some(&p) {
                    seen.borrow_mut().push(p);
                }
                if g(&host, |g| g.import.is_some()) {
                    break;
                }
                web::sleep_ms(50.0).await;
            }
        }
    };
    let loading = load_level(&demo, &host, 300.0);
    let (loaded, _) = futures_join(loading, sampler).await;
    let fractions = seen.borrow().clone();
    report.check(
        "maps: the asset loader's progress on the loading screen",
        verdict(loaded.as_ref().is_ok_and(|p| p.done == 4 && p.failed == 0) && fractions.len() >= 3 && fractions.windows(2).all(|w| w[1] >= w[0]), format!("{:?}; progress seen {fractions:?}", loaded.as_ref().map(|p| (p.done, p.total)))),
    );

    report
        .run("maps: the Tiled map imported", async {
            let (names, objects, spawn, goal, coins) = (g(&host, |g| g.import.as_ref().map(|i| i.layer_names.clone()).unwrap_or_default()), g(&host, |g| g.import.as_ref().map(|i| i.object_groups.iter().map(|o| o.objects.len()).sum::<usize>()).unwrap_or(0)), g(&host, |g| g.spawn), g(&host, |g| g.goal), g(&host, |g| g.coins_total));
            let blocking = host.with_game(|g: &mut Platformer, e| g.layers.first().and_then(|l| e.managers.scenes.layer(*l)).and_then(|l| l.tile(0, 9)).map(|t| format!("{:?}", t.collision_type))).flatten();
            verdict(names == ["ground", "decor"] && objects == 2 && goal.is_some() && coins == 3 && blocking.as_deref() == Some("Blocking"), format!("layers {names:?}; {objects} objects (spawn {spawn:?}, goal {goal:?}); {coins} coins; the grass's collision from its property: {blocking:?}"))
        })
        .await;

    if let Some((x, y)) = client_point(&host, BOX_ID, 160.0, 60.0) {
        action(&format!("click {x:.1} {y:.1}"));
    }
    wait_for(5.0, || g(&host, |g| g.started.is_some())).await;

    report
        .run("maps: the platformer played with real keys to its goal", async {
            web::sleep_ms(800.0).await;
            let landed = host.with_game(|g: &mut Platformer, e| g.runner.and_then(|r| e.managers.sprites.get(r)).map(|s| s.position())).flatten();
            action("key-down ArrowRight");
            for _ in 0..24 {
                if g(&host, |g| g.won) {
                    break;
                }
                action("key Space 70");
                web::sleep_ms(450.0).await;
            }
            action("key-up ArrowRight");
            let at = host.with_game(|g: &mut Platformer, e| g.runner.and_then(|r| e.managers.sprites.get(r)).map(|s| s.position())).flatten();
            let (won, coins) = (g(&host, |g| g.won), g(&host, |g| g.coins));
            verdict(won && coins >= 1, format!("landed at {landed:?}; ran and jumped to {at:?}; coins {coins}; goal reached {won}"))
        })
        .await;
    shown.hide();

    // ---- Mode B ----
    let host = GameHost::with_options(pixel_frames::configuration(), PixelGame::default(), demo.host_options());
    let _ = demo.add_font(&host).await;
    shown.show(&host).await;
    report
        .run("mode B: frames at the tic rate, uploaded and shown, in both formats", async {
            web::sleep_ms(500.0).await;
            let (f0, t0) = (host.with_game(|g: &mut PixelGame, _| g.frames_presented).unwrap_or(0), web::now_ms());
            web::sleep_ms(2000.0).await;
            let (f1, t1) = (host.with_game(|g: &mut PixelGame, _| g.frames_presented).unwrap_or(0), web::now_ms());
            let rate = (f1 - f0) as f64 / ((t1 - t0) / 1000.0);
            let uploads = host.with_game(|g: &mut PixelGame, _| g.uploads).unwrap_or(0);
            let a = pixels_after_frame(BOX_ID).await;
            web::sleep_ms(200.0).await;
            let b = pixels_after_frame(BOX_ID).await;
            let Some((x, y)) = client_point(&host, BOX_ID, 80.0, 50.0) else { return Err("no canvas".to_string()) };
            action(&format!("click {x:.1} {y:.1}"));
            action("key KeyF 60");
            let rgba = wait_for(2.0, || host.with_game(|g: &mut PixelGame, _| g.rgba).unwrap_or(false)).await;
            let u0 = host.with_game(|g: &mut PixelGame, _| g.uploads).unwrap_or(0);
            web::sleep_ms(500.0).await;
            let u1 = host.with_game(|g: &mut PixelGame, _| g.uploads).unwrap_or(0);
            let changing = matches!((a, b), (Some(a), Some(b)) if a.hash != b.hash && a.colours > 50);
            verdict((rate - TIC_RATE).abs() < 4.0 && uploads > 30 && changing && rgba && u1 > u0 + 5, format!("{rate:.1} frames a second (tic rate {TIC_RATE}); {uploads} uploads; the picture changes and has {} colours; RGBA after F {rgba}, uploads going on ({u0} -> {u1})", a.map(|p| p.colours).unwrap_or(0)))
        })
        .await;
    shown.hide();
}

/// Runs two futures together (the page's event loop interleaves them) and gives both results.
async fn futures_join<A: Future, B: Future>(a: A, b: B) -> (A::Output, B::Output) {
    let (a_out, b_out) = (std::rc::Rc::new(std::cell::RefCell::new(None)), std::rc::Rc::new(std::cell::RefCell::new(None)));
    let (a2, b2) = (a_out.clone(), b_out.clone());
    let fa = async move { *a2.borrow_mut() = Some(a.await) };
    let fb = async move { *b2.borrow_mut() = Some(b.await) };
    let mut fa = Box::pin(fa);
    let mut fb = Box::pin(fb);
    std::future::poll_fn(|cx| {
        if a_out.borrow().is_none() {
            let _ = fa.as_mut().poll(cx);
        }
        if b_out.borrow().is_none() {
            let _ = fb.as_mut().poll(cx);
        }
        if a_out.borrow().is_some() && b_out.borrow().is_some() {
            std::task::Poll::Ready(())
        } else {
            std::task::Poll::Pending
        }
    })
    .await;
    let a = a_out.borrow_mut().take().expect("finished");
    let b = b_out.borrow_mut().take().expect("finished");
    (a, b)
}

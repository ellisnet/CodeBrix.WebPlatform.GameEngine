//! Pixels: colours READ OFF THE CANVAS where the blending arithmetic says what they must be - a tint, alpha,
//! Additive, Multiply, a render target's premultiplied picture drawn under each blend and with a tint, a clip under a
//! transform - and the REMOUNT: the same host shown by a new canvas (a route away and back with the host kept) still
//! has its textures and its render targets (one drawn into only once), makes no second renderer, and the canvas that
//! went away let go of its layer. Also: host calls made from inside a game callback answer (never panic), and a
//! loading screen's progress callback may take bytes from the loader. Read as numbers, never judged as a look.

use std::cell::RefCell;
use std::rc::Rc;

use codebrix_gameengine::assets::{AssetKind, AssetLoader};
use codebrix_gameengine::browser::{asset_fetch, load_assets, GameHost};
use codebrix_gameengine::logging::LogLevel;
use codebrix_gameengine::math::Vector2;

use super::probe::pixel_at;
use super::{verdict, wait_for, Report, Shown, BOX_ID};
use crate::demo::{log_lines, Demo};
use crate::files;
use crate::games::pixels::{self, expected, Pixels, PATCHES};
use crate::web;

/// The canvas pixel (device pixels) of a playfield point.
fn device_point(host: &GameHost, x: f32, y: f32) -> Option<(u32, u32)> {
    let p = host.with_engine(|e| e.presentation().device_transform().buffer_to_surface(Vector2::new(x, y)))?;
    Some((p.x.max(0.0) as u32, p.y.max(0.0) as u32))
}

/// Every patch: (name, read, expected, close enough).
async fn read_patches(host: &GameHost) -> Vec<(&'static str, Option<[u8; 4]>, [u8; 3], bool)> {
    let mut out = Vec::new();
    for (name, x, y) in PATCHES {
        let read = match device_point(host, x, y) {
            Some((px, py)) => pixel_at(BOX_ID, px, py).await,
            None => None,
        };
        let want = expected(name);
        let ok = read.is_some_and(|p| (0..3).all(|i| (p[i] as i32 - want[i] as i32).abs() <= 4));
        out.push((name, read, want, ok));
    }
    out
}

fn describe(patches: &[(&'static str, Option<[u8; 4]>, [u8; 3], bool)], only: &[&str]) -> (bool, String) {
    let chosen: Vec<_> = patches.iter().filter(|p| only.contains(&p.0)).collect();
    let ok = !chosen.is_empty() && chosen.iter().all(|p| p.3);
    let text = chosen.iter().map(|(n, r, w, ok)| format!("{n} {} (want {w:?}){}", r.map(|r| format!("{:?}", [r[0], r[1], r[2]])).unwrap_or("unread".to_string()), if *ok { "" } else { " WRONG" })).collect::<Vec<_>>().join("; ");
    (ok, text)
}

/// Runs the group.
pub async fn run(report: &mut Report, demo: Demo, mut shown: Shown) {
    let host = GameHost::with_options(pixels::configuration(), Pixels::default(), demo.host_options());
    let _ = demo.add_font(&host).await;
    shown.show(&host).await;
    web::sleep_ms(300.0).await;
    let patches = read_patches(&host).await;

    let (ok, text) = describe(&patches, &["tint", "alpha"]);
    report.check("pixels: a tinted image and alpha, read off the canvas", verdict(ok, text));
    let (ok, text) = describe(&patches, &["additive", "multiply"]);
    report.check("pixels: Additive adds src x alpha, Multiply is not faded by alpha", verdict(ok, text));
    let (ok, text) = describe(&patches, &["target-alpha", "target-additive", "target-multiply"]);
    report.check("pixels: a render target (premultiplied) drawn under Alpha, Additive and Multiply", verdict(ok, text));
    let (ok, text) = describe(&patches, &["target-additive-tint", "target-once"]);
    report.check("pixels: a render target with a tint's alpha under Additive, and one drawn into once", verdict(ok, text));
    let (ok, text) = describe(&patches, &["clip-inside", "clip-outside"]);
    report.check("pixels: a clip under a scaling transform", verdict(ok, text));

    report
        .run("pixels: the same host shown again by a new canvas keeps its textures and targets, the old layer freed", async {
            let before = host.stats();
            let warned_before = log_lines().into_iter().filter(|(l, m)| *l == LogLevel::Warning && m.contains("no pixels on the GPU")).count();
            // A route away: the canvas goes, the host is kept (here: by this check).
            shown.hide();
            let gone = wait_for(3.0, || host.stats().live_layers == 0).await;
            let layers_gone = host.layers().is_none();
            web::sleep_ms(200.0).await;
            // ... and back: a new canvas shows the same host.
            shown.show(&host).await;
            web::sleep_ms(400.0).await;
            let after = host.stats();
            let again = read_patches(&host).await;
            let (ok_pixels, text) = describe(&again, &["tint", "target-alpha", "target-additive", "target-once"]);
            let warned = log_lines().into_iter().filter(|(l, m)| *l == LogLevel::Warning && m.contains("no pixels on the GPU")).count() - warned_before;
            verdict(
                gone && layers_gone && ok_pixels && warned == 0 && after.mounts == before.mounts + 1 && after.renderers_made == 1 && after.live_layers == 1,
                format!("away: layers alive {} (freed {gone}), host layers cleared {layers_gone}; back: mounts {} -> {}, renderers made {}, layers alive {}, \"no pixels\" warnings {warned}; read again: {text}", before.live_layers, before.mounts, after.mounts, after.renderers_made, after.live_layers),
            )
        })
        .await;

    report
        .run("pixels: host calls from inside a game callback answer, never panic", async {
            host.with_game(|g: &mut Pixels, _| g.host = Some(host.clone()));
            let ran = wait_for(2.0, || host.with_game(|g: &mut Pixels, _| g.host_calls.0 > 5).unwrap_or(false)).await;
            let calls = host.with_game(|g: &mut Pixels, _| {
                g.host = None; // the clone would keep the host alive for ever (a cycle)
                g.host_calls
            });
            verdict(ran && calls.is_some_and(|c| c.1 && c.3), format!("from on_fixed_update: (calls, layers seen, audio seen, fonts with \"ui\") = {calls:?}"))
        })
        .await;

    report
        .run("pixels: a loading screen's progress callback may take the loader's bytes", async {
            let loader = Rc::new(RefCell::new(AssetLoader::new()));
            for (key, kind) in [(files::names::ROBOTO_TTF, AssetKind::Font), (files::names::SHEET_XML, AssetKind::SpriteAtlas)] {
                let _ = loader.borrow_mut().enqueue(key, kind);
            }
            let fetch = asset_fetch(|request| async move { files::bytes(&request.key).await });
            let taken = Rc::new(RefCell::new(0usize));
            let (l, t) = (loader.clone(), taken.clone());
            // Takes each file's bytes AS IT LANDS (what a screen that decodes as it goes does): the loader is borrowed
            // here, inside the callback.
            let done = load_assets(loader.clone(), fetch, move |_| {
                for key in [files::names::ROBOTO_TTF, files::names::SHEET_XML] {
                    if l.borrow_mut().take_bytes(key).is_some() {
                        *t.borrow_mut() += 1;
                    }
                }
            })
            .await;
            let taken = *taken.borrow();
            verdict(done.total == 2 && done.failed == 0 && taken == 2, format!("{} of {} files loaded, {} failed; bytes taken inside the progress callback: {taken}", done.done, done.total, done.failed))
        })
        .await;

    shown.hide();
}

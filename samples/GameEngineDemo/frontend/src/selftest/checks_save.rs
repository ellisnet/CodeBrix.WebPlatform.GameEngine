//! Save and restore with the public API only: the Scenes world is played with REAL keys
//! (run, jump, the collision boxes), saved into the page's own struct, played on, then restored into a FRESH engine
//! and game (a new host); the restored game must read back exactly as saved and run on (it falls and lands where the
//! saved one would). And the slider puzzle: real clicks slide tiles, a known order of moves solves it again.

use codebrix_gameengine::browser::GameHost;

use super::probe::client_point;
use super::{action, verdict, wait_for, Report, Shown, BOX_ID};
use crate::demo::Demo;
use crate::games::save_restore;
use crate::games::scenes::ScenesGame;
use crate::games::slider::{self, Slider};
use crate::pages::save_restore::{new_world_host, restore_host, save_host};
use crate::web;

fn runner(host: &GameHost) -> Option<codebrix_gameengine::math::Vector2> {
    host.with_game(|g: &mut ScenesGame, e| g.world.and_then(|w| e.managers.sprites.get(w.runner)).map(|s| s.position())).flatten()
}

/// Runs the group.
pub async fn run(report: &mut Report, demo: Demo, mut shown: Shown) {
    let host = new_world_host(&demo);
    let _ = demo.add_font(&host).await;
    shown.show(&host).await;
    if let Some((x, y)) = client_point(&host, BOX_ID, 160.0, 40.0) {
        action(&format!("click {x:.1} {y:.1}"));
    }
    wait_for(5.0, || host.with_engine(|e| e.is_running()).unwrap_or(false)).await;
    web::sleep_ms(1200.0).await;
    action("key ArrowRight 700");
    web::sleep_ms(900.0).await;
    action("key KeyB 60");
    action("key Space 60");
    web::sleep_ms(150.0).await;

    let saved = save_host(&host);
    report
        .run("save: the running game saved with public getters", async {
            match &saved {
                Some(s) => verdict(s.ground.len() > 100 && s.position.x > 6.0 && s.boxes && s.timer.is_some() && s.best > 6.0 && s.velocity.y < 0.0, format!("{} tiles, runner at {:?} moving {:?} (mid-jump), camera {:?}, boxes {}, timer {:?}, best distance {:.2}, counters {:?}, time {:.2} s", s.ground.len(), s.position, s.velocity, s.camera, s.boxes, s.timer, s.best, s.counters, s.time)),
                None => Err("nothing saved".to_string()),
            }
        })
        .await;
    let Some(saved) = saved else {
        shown.hide();
        return;
    };
    // Play on, so the old game is somewhere else when the save is restored.
    action("key ArrowRight 500");
    web::sleep_ms(800.0).await;
    let moved_on = runner(&host);

    let (restored, differences) = restore_host(&demo, &saved);
    let _ = demo.add_font(&restored).await;
    report.check(
        "save: restored into a fresh engine, it reads back exactly as saved",
        verdict(differences.is_empty(), format!("the old game had moved on to {moved_on:?}; differences after the restore: {differences:?}")),
    );
    drop(host);
    shown.show(&restored).await;
    report
        .run("save: the restored game runs on from there", async {
            let at = runner(&restored);
            web::sleep_ms(1500.0).await;
            let later = runner(&restored);
            let running = restored.with_engine(|e| e.is_running()).unwrap_or(false);
            let ok = matches!((at, later), (Some(a), Some(b)) if (b.y - 9.0).abs() < 0.01 && (a.x - saved.position.x).abs() < 0.5) && running;
            verdict(ok, format!("restored at {at:?} (saved {:?}, mid-jump), 1.5 s later {later:?} (landed on the ground row 9); running {running}; best distance {:.2}", saved.position, restored.with_engine(|e| e.managers.values.get(&save_restore::best_key(), 0.0)).unwrap_or(0.0)))
        })
        .await;
    shown.hide();

    // ---- the slider puzzle ----
    let host = GameHost::with_options(slider::configuration(), Slider::default(), demo.host_options());
    let _ = demo.add_font(&host).await;
    shown.show(&host).await;
    report
        .run("slider: real clicks slide tiles; the reverse moves put them in order", async {
            web::sleep_ms(200.0).await;
            // From the solved board (gap at 15): click 14 (slides right), 10 (down), 9 (right), then back: 10, 14, 15.
            let mut log = Vec::new();
            for i in [14usize, 10, 9, 10, 14, 15] {
                let (x, y) = Slider::cell_centre(i);
                let Some((cx, cy)) = client_point(&host, BOX_ID, x, y) else { return Err("no canvas".to_string()) };
                let before = host.with_game(|g: &mut Slider, _| g.moves).unwrap_or(0);
                action(&format!("click {cx:.1} {cy:.1}"));
                wait_for(2.0, || host.with_game(|g: &mut Slider, _| g.moves > before).unwrap_or(false)).await;
                log.push(host.with_game(|g: &mut Slider, _| (g.moves, g.is_solved())).unwrap_or_default());
            }
            let moves = host.with_game(|g: &mut Slider, _| g.moves).unwrap_or(0);
            let solved = host.with_game(|g: &mut Slider, _| g.is_solved()).unwrap_or(false);
            let mid = log.get(2).map(|l| l.1);
            verdict(moves == 6 && solved && mid == Some(false), format!("(moves, in order) after each click: {log:?}"))
        })
        .await;
    shown.hide();
}

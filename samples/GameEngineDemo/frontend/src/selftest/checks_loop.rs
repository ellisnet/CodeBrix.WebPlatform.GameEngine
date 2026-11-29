//! Loop, time and pause: no steps before the start action, a click anywhere starts a game without a button, the
//! fixed step's rate (60 and 30 a second, measured against the wall clock), the catch-up cap, the game's pause
//! (simulation stops, drawing goes on), stop and start, and the hidden page (another tab in front: the engine pauses
//! itself and comes back without a burst of steps).

use codebrix_gameengine::browser::GameHost;
use codebrix_gameengine::engine::{EngineEvent, EngineState, PauseReasons, StartAction};

use super::probe::client_point;
use super::{action, verdict, wait_for, Report, Shown, BOX_ID};
use crate::demo::Demo;
use crate::games::loop_time::{self, LoopGame};
use crate::web;

fn g<R>(host: &GameHost, f: impl FnOnce(&mut LoopGame) -> R) -> R
where
    R: Default,
{
    host.with_game(|g: &mut LoopGame, _| f(g)).unwrap_or_default()
}

/// Steps run in `ms` of wall time.
async fn steps_in(host: &GameHost, ms: f64) -> (u64, f64) {
    let (s0, t0) = (g(host, |g| g.steps), web::now_ms());
    web::sleep_ms(ms).await;
    (g(host, |g| g.steps) - s0, (web::now_ms() - t0) / 1000.0)
}

/// Runs the group.
pub async fn run(report: &mut Report, demo: Demo, mut shown: Shown) {
    let host = GameHost::with_options(loop_time::configuration(), LoopGame::default(), demo.host_options());
    let _ = demo.add_font(&host).await;
    shown.show(&host).await;

    report
        .run("loop: nothing steps before the start action", async {
            web::sleep_ms(500.0).await;
            let (steps, waiting, state) = (g(&host, |g| g.steps), g(&host, |g| g.waiting_frames), host.with_engine(|e| e.state()));
            verdict(steps == 0 && waiting > 10 && state == Some(EngineState::WaitingForStart), format!("steps {steps}, waiting frames {waiting}, state {state:?}"))
        })
        .await;

    report
        .run("loop: a click anywhere starts a game without a button", async {
            let Some((x, y)) = client_point(&host, BOX_ID, 40.0, 150.0) else { return Err("no canvas".to_string()) };
            action(&format!("click {x:.1} {y:.1}"));
            let started = wait_for(5.0, || g(&host, |g| g.started.is_some())).await;
            let stats = host.stats();
            verdict(started && stats.started_by == Some(StartAction::Click), format!("started by {:?} (the game saw {:?})", stats.started_by, g(&host, |g| g.started)))
        })
        .await;

    report
        .run("loop: 60 fixed steps a second", async {
            web::sleep_ms(300.0).await;
            let (steps, secs) = steps_in(&host, 2000.0).await;
            let rate = steps as f64 / secs;
            let most = g(&host, |g| g.most_steps_in_a_frame);
            verdict((rate - 60.0).abs() < 6.0 && most <= 5, format!("{steps} steps in {secs:.2} s = {rate:.1} a second; most in one frame {most} (cap 5)"))
        })
        .await;

    report
        .run("loop: the rate set to 30", async {
            host.with_engine(|e| e.set_fixed_update_rate(30.0));
            web::sleep_ms(200.0).await;
            let (steps, secs) = steps_in(&host, 2000.0).await;
            host.with_engine(|e| e.set_fixed_update_rate(60.0));
            let rate = steps as f64 / secs;
            verdict((rate - 30.0).abs() < 4.0, format!("{steps} steps in {secs:.2} s = {rate:.1} a second"))
        })
        .await;

    report
        .run("loop: a pause stops the simulation, not the drawing", async {
            host.with_engine(|e| e.pause());
            web::sleep_ms(100.0).await;
            let (sim0, pf0, f0) = (g(&host, |g| g.sim_time), g(&host, |g| g.paused_frames), host.stats().frames);
            web::sleep_ms(600.0).await;
            let (sim1, pf1, f1) = (g(&host, |g| g.sim_time), g(&host, |g| g.paused_frames), host.stats().frames);
            let items = host.stats().last_render.items;
            let reasons = host.with_engine(|e| e.pause_reasons()).unwrap_or_default();
            host.with_engine(|e| e.resume());
            let (steps_after, _) = steps_in(&host, 500.0).await;
            let events = g(&host, |g| g.events.clone());
            let saw = events.contains(&EngineEvent::Paused(PauseReasons::GAME)) && events.contains(&EngineEvent::Resumed);
            verdict(
                sim1 == sim0 && pf1 - pf0 >= 20 && f1 - f0 >= 20 && items > 10 && reasons == PauseReasons::GAME && steps_after >= 20 && saw,
                format!("simulation time {sim0:.3} -> {sim1:.3} s while paused, paused frames +{}, frames drawn +{} ({items} items), reasons {:?}; after resume {steps_after} steps in 0.5 s; events {events:?}", pf1 - pf0, f1 - f0, reasons.names()),
            )
        })
        .await;

    report
        .run("loop: stop and start", async {
            host.with_engine(|e| e.stop());
            web::sleep_ms(100.0).await;
            let (steps, _) = steps_in(&host, 400.0).await;
            let stopped = host.with_engine(|e| e.state());
            host.with_engine(|e| e.start());
            let (again, _) = steps_in(&host, 400.0).await;
            verdict(steps == 0 && stopped == Some(EngineState::Stopped) && again >= 15, format!("stopped: {steps} steps in 0.4 s (state {stopped:?}); started again: {again} steps in 0.4 s"))
        })
        .await;

    report
        .run("loop: a hidden page pauses, and comes back without a burst", async {
            let before = g(&host, |g| g.events.len());
            action("hide");
            let hidden = wait_for(6.0, || host.with_engine(|e| e.is_page_hidden()).unwrap_or(false)).await;
            let reasons = host.with_engine(|e| e.pause_reasons()).unwrap_or_default();
            // The browser draws no frame while the page is hidden: the game must hear of it now all the same.
            let told_while_hidden = wait_for(2.0, || g(&host, |g| g.events[before..].contains(&EngineEvent::PageHidden))).await;
            web::sleep_ms(1500.0).await;
            action("show");
            let shown_again = wait_for(6.0, || !host.with_engine(|e| e.is_page_hidden()).unwrap_or(true)).await;
            web::sleep_ms(300.0).await;
            let most_after = g(&host, |g| g.last_frame_steps);
            let events: Vec<EngineEvent> = g(&host, |g| g.events[before..].to_vec());
            let ok = hidden && told_while_hidden && shown_again && reasons.contains(PauseReasons::PAGE_HIDDEN) && events.contains(&EngineEvent::PageHidden) && events.contains(&EngineEvent::PageShown) && events.contains(&EngineEvent::Resumed) && most_after <= 2;
            verdict(ok, format!("hidden seen {hidden} (pause reasons {:?}), the game told while still hidden {told_while_hidden}, shown again {shown_again}, steps in the last frame after {most_after}, events {events:?}", reasons.names()))
        })
        .await;

    shown.hide();
}

//! Particles, light and effects: the fountain emits (and a REAL click bursts), the torch and the darkness reach the
//! renderer (an additive light, a light map drawn into a render target and multiplied over the view), every display
//! effect runs to its end with its channel moving on the way, a splash goes through its phases, the timers tick at
//! their rate and the health bar follows them; and the particle test's fireworks and rate.

use codebrix_gameengine::browser::GameHost;
use codebrix_gameengine::components::ComponentEvent;
use codebrix_gameengine::draw::{BlendMode, DrawCommand};
use codebrix_gameengine::effects::EffectStatus;
use codebrix_gameengine::Engine;

use super::probe::client_point;
use super::{action, verdict, wait_for, Report, Shown, BOX_ID};
use crate::demo::Demo;
use crate::games::effects::{EffectsGame, EFFECTS};
use crate::games::first_run::SHEET;
use crate::games::particle_test::{self, ParticleTest};
use crate::games::scenes;
use crate::web;

fn g<R: Default>(host: &GameHost, f: impl FnOnce(&mut EffectsGame, &mut Engine) -> R) -> R {
    host.with_game(|g: &mut EffectsGame, e| f(g, e)).unwrap_or_default()
}

fn particles(host: &GameHost) -> usize {
    g(host, |g, e| g.surface.and_then(|s| e.managers.particles.surface(s)).map(|s| s.particles().len()).unwrap_or(0))
}

fn world(e: &Engine) -> Vec<DrawCommand> {
    e.frame_output().lists.iter().filter(|l| l.z_order == 0).flat_map(|l| l.snapshot.commands().to_vec()).collect()
}

/// Runs the group.
pub async fn run(report: &mut Report, demo: Demo, mut shown: Shown) {
    let host = GameHost::with_game_factory(scenes::configuration(), demo.host_options(), EffectsGame::build);
    let _ = demo.add_font(&host).await;
    let _ = demo.add_sheet(&host, SHEET).await;
    shown.show(&host).await;
    if let Some((x, y)) = client_point(&host, BOX_ID, 160.0, 60.0) {
        action(&format!("click {x:.1} {y:.1}"));
    }
    wait_for(5.0, || host.with_engine(|e| e.is_running()).unwrap_or(false)).await;

    report
        .run("effects: the fountain emits; a real click bursts", async {
            web::sleep_ms(1000.0).await;
            let running = particles(&host);
            let circles = g(&host, |_, e| world(e).iter().filter(|c| matches!(c, DrawCommand::Circle(_))).count());
            let Some((x, y)) = client_point(&host, BOX_ID, 120.0, 80.0) else { return Err("no canvas".to_string()) };
            action(&format!("click {x:.1} {y:.1}"));
            let burst = wait_for(2.0, || g(&host, |g, _| g.burst) >= 80).await;
            verdict(running > 30 && circles > 30 && burst, format!("{running} particles after 1 s at 60 a second (lives 0.6-1.2 s), {circles} drawn; a click burst {} more", g(&host, |g, _| g.burst)))
        })
        .await;

    report
        .run("effects: the torch and the darkness reach the renderer", async {
            g(&host, |g, e| g.toggle_darkness(e));
            web::sleep_ms(300.0).await;
            let w = g(&host, |_, e| world(e));
            let additive = w.contains(&DrawCommand::SetBlend(BlendMode::Additive));
            let target = w.iter().any(|c| matches!(c, DrawCommand::BeginTarget { .. }));
            let multiply = w.contains(&DrawCommand::SetBlend(BlendMode::Multiply));
            let passes = host.stats().last_render.passes;
            g(&host, |g, e| g.toggle_darkness(e));
            verdict(additive && target && multiply && passes >= 2, format!("additive light {additive}, the light map drawn into a render target {target}, multiplied over the view {multiply}; the GPU frame had {passes} passes"))
        })
        .await;

    report
        .run("effects: every display effect runs to its end", async {
            let mut out = Vec::new();
            let mut ok = true;
            for name in EFFECTS {
                let Some(id) = g(&host, |g, e| g.run_effect(e, name)) else {
                    ok = false;
                    out.push(format!("{name}: not run"));
                    continue;
                };
                web::sleep_ms(450.0).await;
                let (status_mid, progress) = g(&host, |_, e| (e.managers.effects.status(id), e.managers.effects.progress(id).unwrap_or(0.0)));
                let done = wait_for(2.0, || host.with_engine(|e| e.managers.effects.status(id) != Some(EffectStatus::Running) && e.managers.effects.status(id) != Some(EffectStatus::Pending)).unwrap_or(true)).await;
                let end = g(&host, |_, e| e.managers.effects.status(id));
                let fine = status_mid == Some(EffectStatus::Running) && progress > 0.2 && progress < 0.8 && done && (end == Some(EffectStatus::Completed) || end.is_none());
                ok &= fine;
                out.push(format!("{name}: {status_mid:?} at {progress:.2}, then {}", end.map(|s| format!("{s:?}")).unwrap_or_else(|| "done (gone)".to_string())));
            }
            // Leave the view as it was.
            g(&host, |g, e| g.run_effect(e, "fade in"));
            web::sleep_ms(1100.0).await;
            verdict(ok, out.join("; "))
        })
        .await;

    report
        .run("effects: a splash fades in, holds, fades out and completes", async {
            let shown_ok = g(&host, |g, e| g.show_splash(e));
            let completed = wait_for(4.0, || g(&host, |g, _| g.component_events.iter().any(|ev| matches!(ev, ComponentEvent::SplashCompleted(_))))).await;
            let holding = g(&host, |g, _| g.component_events.iter().any(|ev| matches!(ev, ComponentEvent::SplashHolding(_))));
            verdict(shown_ok && holding && completed, format!("made {shown_ok}; events {:?}", g(&host, |g, _| g.component_events.clone())))
        })
        .await;

    report
        .run("effects: timers tick at their rate; the health bar follows", async {
            let (t0, h0) = (g(&host, |g, _| g.ticks), g(&host, |g, e| g.bar.and_then(|b| e.managers.components.health_bar(b)).map(|b| b.value()).unwrap_or(-1.0)));
            let s0 = web::now_ms();
            web::sleep_ms(2000.0).await;
            let secs = (web::now_ms() - s0) / 1000.0;
            let (t1, h1, colour) = (g(&host, |g, _| g.ticks), g(&host, |g, e| g.bar.and_then(|b| e.managers.components.health_bar(b)).map(|b| b.value()).unwrap_or(-1.0)), g(&host, |g, e| g.bar.and_then(|b| e.managers.components.health_bar(b)).map(|b| format!("{:?}", b.current_fill_color())).unwrap_or_default()));
            let once = g(&host, |g, _| g.once_ticks);
            let rate = (t1 - t0) as f64 / secs;
            verdict((rate - 4.0).abs() < 0.6 && once == 1 && h1 != h0, format!("the 0.25 s timer ticked {} times in {secs:.2} s ({rate:.2} a second); the one-time timer ticked {once} time(s); health {h0:.0} -> {h1:.0} (bar colour {colour})", t1 - t0))
        })
        .await;
    shown.hide();

    // ---- the particle test ----
    let host = GameHost::with_options(particle_test::configuration(), ParticleTest::default(), demo.host_options());
    let _ = demo.add_font(&host).await;
    shown.show(&host).await;
    report
        .run("particle test: fountains, fireworks on a real click, the rate on a real key", async {
            web::sleep_ms(1200.0).await;
            let count = |h: &GameHost| h.with_game(|g: &mut ParticleTest, e| g.surface.and_then(|s| e.managers.particles.surface(s)).map(|s| s.particles().len()).unwrap_or(0)).unwrap_or(0);
            let before = count(&host);
            let Some((x, y)) = client_point(&host, BOX_ID, 160.0, 60.0) else { return Err("no canvas".to_string()) };
            action(&format!("click {x:.1} {y:.1}"));
            let burst = wait_for(2.0, || host.with_game(|g: &mut ParticleTest, _| g.fireworks >= 1).unwrap_or(false)).await;
            let after = count(&host);
            action("key ArrowUp 60");
            let faster = wait_for(2.0, || host.with_game(|g: &mut ParticleTest, _| g.rate > 100.0).unwrap_or(false)).await;
            let drawn = host.stats().last_render.items;
            verdict(before > 100 && burst && after >= before + 100 && faster && drawn > 100, format!("{before} particles from three fountains; fireworks {burst} ({after} particles); rate doubled by ArrowUp {faster}; {drawn} items drawn"))
        })
        .await;
    shown.hide();
}

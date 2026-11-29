//! The first run's checks: the game in a real canvas, its Continue splash, THE START ACTION by a real click (audio
//! started inside that click's handler, the audio context running, gamepads read from then on), frames and drawing,
//! a canvas that is not blank, text from the glyph atlas, the ship steered by a real key, a sound on a real key, and
//! music streamed from the backend through the stream helper.

use codebrix_gameengine::browser::codebrix_audio::browser::{AudioStatus, PlayingKind};
use codebrix_gameengine::browser::GameHost;
use codebrix_gameengine::engine::StartAction;
use web_sys::AudioContextState;

use super::probe::{client_point, pixels_after_frame};
use super::{action, verdict, wait_for, Report, Shown, BOX_ID};
use crate::demo::Demo;
use crate::games::first_run::{self, FirstRun};
use crate::pages::start::load_first_run;
use crate::web;

fn game<R>(host: &GameHost, f: impl FnOnce(&mut FirstRun, &mut codebrix_gameengine::Engine) -> R) -> Option<R> {
    host.with_game(f)
}

/// Runs the group.
pub async fn run(report: &mut Report, demo: Demo, mut shown: Shown) {
    let host = GameHost::with_options(first_run::configuration(), FirstRun::new(), demo.host_options());
    shown.show(&host).await;

    report
        .run("first-run: WebGPU canvas runs frames", async {
            let ran = wait_for(8.0, || host.stats().frames > 30).await;
            let canvas = super::probe::canvas_in(BOX_ID);
            let stats = host.stats();
            verdict(ran && canvas.is_some(), format!("canvas present: {}, frames {} (the WebGPU boundary showed the canvas, not the 'not available' message)", canvas.is_some(), stats.frames))
        })
        .await;

    let loaded = load_first_run(demo.clone(), host.clone()).await;
    report.check("first-run: assets through the file source", loaded.clone().map_err(|e| format!("loading failed: {e}")));

    report
        .run("first-run: waits for the start action", async {
            wait_for(2.0, || host.stats().last_render.items > 5).await;
            let waiting = host.with_engine(|e| (e.is_waiting_for_start(), e.gamepads_started())).unwrap_or_default();
            let audio = demo.audio.as_ref().map(|a| a.audio_started()).unwrap_or(false);
            let stats = host.stats();
            let started = game(&host, |g, _| g.started).flatten();
            verdict(waiting.0 && !waiting.1 && !audio && started.is_none() && stats.started_by.is_none(), format!("waiting {}, gamepads read {}, audio started {audio}, game started {started:?}, last frame {} items", waiting.0, waiting.1, stats.last_render.items))
        })
        .await;

    report
        .run("first-run: Continue (a real click) is the start action", async {
            // The splash is drawn and its hit region published once the assets are in.
            wait_for(2.0, || host.with_engine(|e| e.frame_output().hit_test(first_run::CONTINUE_AT.0, first_run::CONTINUE_AT.1).is_some()).unwrap_or(false)).await;
            let Some((x, y)) = client_point(&host, BOX_ID, first_run::CONTINUE_AT.0, first_run::CONTINUE_AT.1) else { return Err("the canvas is not in the page".to_string()) };
            action(&format!("click {x:.1} {y:.1}"));
            let started = wait_for(10.0, || host.stats().started_by.is_some()).await;
            let stats = host.stats();
            let running = host.with_engine(|e| (e.is_running(), e.gamepads_started())).unwrap_or_default();
            let game_started = game(&host, |g, _| g.started).flatten();
            verdict(
                started && stats.started_by == Some(StartAction::Click) && stats.audio_started_in_event && running.0 && running.1 && game_started == Some(StartAction::Click),
                format!("clicked at ({x:.0}, {y:.0}): started by {:?}, audio started inside the click's handler {}, engine running {}, gamepads read {}, the game's on_started {game_started:?}", stats.started_by, stats.audio_started_in_event, running.0, running.1),
            )
        })
        .await;

    report
        .run("first-run: the audio context runs", async {
            let Some(audio) = demo.audio.clone() else { return Err("no audio engine".to_string()) };
            let ok = wait_for(3.0, || audio.audio_context().state() == AudioContextState::Running && audio.status() == AudioStatus::Running).await;
            let t0 = audio.now();
            web::sleep_ms(500.0).await;
            let t1 = audio.now();
            verdict(ok && t1 - t0 > 0.3, format!("context {:?}, engine {:?}, audio time advanced {:.3} s in 0.5 s", audio.audio_context().state(), audio.status(), t1 - t0))
        })
        .await;

    report
        .run("first-run: frames and drawing", async {
            let f0 = host.stats().frames;
            web::sleep_ms(1000.0).await;
            let stats = host.stats();
            let r = stats.last_render;
            verdict(stats.frames - f0 >= 20 && r.passes >= 1 && r.batches >= 1 && r.items >= 40 && r.draw_calls >= 1, format!("{} frames in 1 s; last frame {} passes, {} batches, {} items, {} draw calls", stats.frames - f0, r.passes, r.batches, r.items, r.draw_calls))
        })
        .await;

    report
        .run("first-run: the canvas is not blank and changes", async {
            let a = pixels_after_frame(BOX_ID).await;
            web::sleep_ms(300.0).await;
            let b = pixels_after_frame(BOX_ID).await;
            match (a, b) {
                (Some(a), Some(b)) => verdict(a.lit_share > 0.003 && a.colours >= 8 && a.hash != b.hash, format!("{} x {} px: {:.2} % lit, {} colours; a frame 0.3 s later differs: {}", a.width, a.height, a.lit_share * 100.0, a.colours, a.hash != b.hash)),
                _ => Err("the canvas's pixels could not be read".to_string()),
            }
        })
        .await;

    report
        .run("first-run: text from the glyph atlas", async {
            let glyphs = host.fonts().with_atlas(|a| a.glyph_count());
            let font = host.fonts().contains("ui");
            verdict(font && glyphs >= 20, format!("font \"ui\" added {font}; {glyphs} glyphs in the atlas"))
        })
        .await;

    report
        .run("first-run: a real key steers the ship", async {
            let before = game(&host, |g, _| (g.ship_x, g.steered)).unwrap_or_default();
            action("key ArrowLeft 400");
            let moved = wait_for(4.0, || game(&host, |g, _| g.steered < before.1 - 20.0).unwrap_or(false)).await;
            web::sleep_ms(200.0).await;
            let after = game(&host, |g, _| (g.ship_x, g.steered)).unwrap_or_default();
            verdict(moved && after.0 < before.0, format!("ship x {:.1} -> {:.1} (steered {:.1} px) after ArrowLeft held 0.4 s", before.0, after.0, after.1 - before.1))
        })
        .await;

    report
        .run("first-run: a real key plays a sound", async {
            let before = game(&host, |g, _| g.sounds_played).unwrap_or(0);
            action("key Space 80");
            let played = wait_for(4.0, || game(&host, |g, _| g.sounds_played > before).unwrap_or(false)).await;
            let heard = demo.audio.as_ref().map(|a| a.playing().iter().any(|p| p.name == first_run::ZAP && p.kind == PlayingKind::Sound)).unwrap_or(false);
            let voices = host.with_engine(|e| e.managers.audio.active_voices().len()).unwrap_or(0);
            verdict(played && heard, format!("sounds played {before} -> {}, the audio engine lists \"{}\" playing: {heard}, the facade's voices {voices}", game(&host, |g, _| g.sounds_played).unwrap_or(0), first_run::ZAP))
        })
        .await;

    report
        .run("first-run: music streams through the stream helper", async {
            let Some(audio) = demo.audio.clone() else { return Err("no audio engine".to_string()) };
            let asked = game(&host, |g, _| g.music_asked).unwrap_or(false);
            let playing = wait_for(10.0, || audio.playing().iter().any(|p| p.kind == PlayingKind::Stream && format!("{:?}", p.state).contains("Playing"))).await;
            let p0 = host.with_engine(|e| e.managers.music.position()).flatten().unwrap_or(-1.0);
            web::sleep_ms(1500.0).await;
            let p1 = host.with_engine(|e| e.managers.music.position()).flatten().unwrap_or(-1.0);
            let line = audio.playing().iter().filter(|p| p.kind == PlayingKind::Stream).map(|p| format!("{} {:?} heard at {:.2}", p.name, p.state, p.heard_gain)).collect::<Vec<_>>().join("; ");
            verdict(asked && playing && p1 - p0 > 1.0, format!("the director took the track {asked}; streams: {line}; music position {p0:.2} -> {p1:.2} s in 1.5 s"))
        })
        .await;

    shown.hide();
}

//! Sound and music: what the AUDIO ENGINE plays (its own list: each sound and stream, its group, its state and the
//! gain it is heard at) after the engine's facade and music director asked for it - effects with volume and
//! priority, the voice pool, a copy limit, buses as groups, and the director over two STREAMED tracks: play,
//! cross-fade (at once and quantised to a bar), a duck, a stinger, stems, a playlist. Never a judgement of how it
//! sounds.

use codebrix_gameengine::audio::{Bus, CullPolicy, SfxPlayOptions};
use codebrix_gameengine::browser::codebrix_audio::browser::{AudioEngine, PlayingKind, PlayingSound};
use codebrix_gameengine::browser::GameHost;
use codebrix_gameengine::music::{MusicEvent, MusicTransitionQuantize};
use codebrix_gameengine::Engine;

use super::{verdict, wait_for, Report, Shown};
use crate::demo::Demo;
use crate::games::audio_mix::{self, act, AudioMix};
use crate::pages::audio_mix::load_audio;
use crate::web;

fn e<R: Default>(host: &GameHost, f: impl FnOnce(&mut Engine) -> R) -> R {
    host.with_engine(f).unwrap_or_default()
}

fn streams(audio: &AudioEngine) -> Vec<PlayingSound> {
    audio.playing().into_iter().filter(|p| p.kind == PlayingKind::Stream && format!("{:?}", p.state).contains("Playing")).collect()
}

fn describe(list: &[PlayingSound]) -> String {
    list.iter().map(|p| format!("{} {:?} {:.2}", p.name, p.state, p.heard_gain)).collect::<Vec<_>>().join("; ")
}

/// Runs the group.
pub async fn run(report: &mut Report, demo: Demo, mut shown: Shown) {
    let Some(audio) = demo.audio.clone() else {
        report.check("audio: an audio engine", Err("the browser gave no audio engine".to_string()));
        return;
    };
    let host = GameHost::with_options(audio_mix::configuration(), AudioMix::default(), demo.host_options());
    let _ = demo.add_font(&host).await;
    shown.show(&host).await;
    report.check("audio: sounds and two music streams loaded", load_audio(&demo, &host).await.map(|_| "3 effects decoded, 2 streams registered".to_string()));
    host.start_now();
    wait_for(2.0, || host.with_game(|g: &mut AudioMix, _| g.started.is_some()).unwrap_or(false)).await;

    report
        .run("audio: an effect with volume and pan, on the effects bus", async {
            e(&host, |e| e.managers.audio.set_bus_volume(&Bus::Effects, 0.5));
            let ok = e(&host, |e| e.managers.audio.play_sfx(audio_mix::ZAP, &SfxPlayOptions { volume: 0.6, pan: -0.8, ..SfxPlayOptions::default() }).is_some());
            web::sleep_ms(60.0).await;
            let zap: Vec<PlayingSound> = audio.playing().into_iter().filter(|p| p.name == audio_mix::ZAP).collect();
            e(&host, |e| e.managers.audio.set_bus_volume(&Bus::Effects, 1.0));
            let gain = zap.first().map(|p| p.heard_gain).unwrap_or(-1.0);
            verdict(ok && zap.first().is_some_and(|p| p.group.as_deref() == Some("effects")) && (gain - 0.3).abs() < 0.02, format!("played {ok}; the audio engine: {} (0.6 x the effects bus at 0.5 = 0.30)", describe(&zap)))
        })
        .await;

    report
        .run("audio: the voice pool - oldest, lowest priority, refuse", async {
            let mut held = Vec::new();
            for policy in [CullPolicy::CullOldest, CullPolicy::CullLowestPriority, CullPolicy::RejectNew] {
                e(&host, |e| {
                    e.managers.audio.stop_all_sfx();
                    e.managers.audio.set_max_voices(3);
                    e.managers.audio.cull_policy = policy;
                });
                let mut taken = Vec::new();
                for p in [0, 5, 1, 5, 0, 9] {
                    taken.push(e(&host, |e| e.managers.audio.play_sfx(audio_mix::UP, &SfxPlayOptions { priority: p, looping: true, ..SfxPlayOptions::default() }).is_some()));
                }
                let voices: Vec<i32> = e(&host, |e| e.managers.audio.active_voices().iter().map(|v| v.priority).collect());
                held.push((policy, taken, voices));
            }
            e(&host, |e| {
                e.managers.audio.stop_all_sfx();
                e.managers.audio.set_max_voices(32);
                e.managers.audio.cull_policy = CullPolicy::default();
            });
            let ok = held[0].2 == vec![5, 0, 9] && held[1].2 == vec![5, 5, 9] && held[2].2 == vec![0, 5, 1] && held[2].1 == vec![true, true, true, false, false, false];
            verdict(ok, format!("{held:?} (the engine's pool decides before the audio engine is asked: codebrix-audio itself has no priority)"))
        })
        .await;

    report
        .run("audio: a copy limit of one", async {
            web::sleep_ms(200.0).await;
            for _ in 0..3 {
                e(&host, |e| e.managers.audio.try_play_sfx(audio_mix::DOWN, 1.0, 0.0, 0));
            }
            let copies = e(&host, |e| e.managers.audio.copies_of(audio_mix::DOWN));
            verdict(copies == 1, format!("\"{}\" copies playing after three plays: {copies}", audio_mix::DOWN))
        })
        .await;

    report
        .run("audio: buses are the audio engine's groups", async {
            e(&host, |e| {
                e.managers.audio.set_bus_volume(&Bus::custom(audio_mix::UI_BUS), 0.4);
                e.managers.audio.set_bus_muted(&Bus::Music, true);
            });
            web::sleep_ms(150.0).await;
            let (ui, music) = (audio.group(audio_mix::UI_BUS), audio.group("music"));
            e(&host, |e| {
                e.managers.audio.set_bus_volume(&Bus::custom(audio_mix::UI_BUS), 1.0);
                e.managers.audio.set_bus_muted(&Bus::Music, false);
            });
            verdict((ui.volume - 0.4).abs() < 0.01 && music.muted, format!("group \"ui\" volume {:.2}, group \"music\" muted {}", ui.volume, music.muted))
        })
        .await;

    report
        .run("audio: the director plays a streamed track", async {
            let ok = e(&host, act::play_a);
            let playing = wait_for(10.0, || streams(&audio).iter().any(|s| s.name == audio_mix::STREAM_A)).await;
            let p0 = e(&host, |e| e.managers.music.position().unwrap_or(-1.0));
            web::sleep_ms(1000.0).await;
            let p1 = e(&host, |e| e.managers.music.position().unwrap_or(-1.0));
            let group = streams(&audio).first().and_then(|s| s.group.clone());
            verdict(ok && playing && p1 - p0 > 0.8 && group.as_deref() == Some("music"), format!("taken {ok}; the audio engine: {}; position {p0:.2} -> {p1:.2} s in 1 s; group {group:?}", describe(&streams(&audio))))
        })
        .await;

    report
        .run("audio: a long track is fetched by parts, as it plays", async {
            // Track A anew from its start, counting only what this play asks for.
            e(&host, |e| e.managers.music.stop(0.0, MusicTransitionQuantize::Immediate));
            wait_for(3.0, || streams(&audio).is_empty()).await;
            let before = crate::files::traffic(crate::files::names::MUSIC_A_OGG);
            e(&host, act::play_a);
            wait_for(10.0, || streams(&audio).iter().any(|s| s.name == audio_mix::STREAM_A)).await;
            web::sleep_ms(4000.0).await;
            let position = e(&host, |e| e.managers.music.position().unwrap_or(0.0));
            let size = demo.size(crate::files::names::MUSIC_A_OGG).await.unwrap_or(0);
            let now = crate::files::traffic(crate::files::names::MUSIC_A_OGG);
            let t = crate::files::Traffic { ranges: now.ranges - before.ranges, downloads: now.downloads - before.downloads, requested: now.requested - before.requested, received: now.received - before.received };
            // The stream helper only answers what the audio crate asks for; a bounded read ahead is at most a few
            // hundred kilobytes for these seconds of a 10 MB track (2 MiB allowed).
            verdict(position > 3.0 && t.requested <= 2 * 1024 * 1024, format!("after {position:.1} s of playback: {} ranged reads and {} downloads from an offset asked for {} bytes of the {size}-byte file ({} received) - {}", t.ranges, t.downloads, t.requested, t.received, if t.requested > size / 2 { "the rest of the file was asked for at once (an open-ended read)" } else { "by parts" }))
        })
        .await;

    report
        .run("audio: a music pause holds the stream: it stands still, asks for nothing, and goes on without a new download", async {
            let of_a = |audio: &AudioEngine| audio.playing().into_iter().filter(|p| p.kind == PlayingKind::Stream && p.name == audio_mix::STREAM_A).map(|p| p.id).collect::<Vec<_>>();
            let ids_before = of_a(&audio);
            let at_pause = e(&host, |e| e.managers.music.position().unwrap_or(-1.0));
            let paused = e(&host, |e| e.managers.music.pause());
            // What was already on its way may still land: count from a moment later.
            web::sleep_ms(400.0).await;
            let p0 = e(&host, |e| e.managers.music.position().unwrap_or(-1.0));
            let t0 = crate::files::traffic(crate::files::names::MUSIC_A_OGG);
            web::sleep_ms(1500.0).await;
            let p1 = e(&host, |e| e.managers.music.position().unwrap_or(-1.0));
            let t1 = crate::files::traffic(crate::files::names::MUSIC_A_OGG);
            let held = of_a(&audio);
            let resumed = e(&host, |e| e.managers.music.resume());
            web::sleep_ms(1200.0).await;
            let p2 = e(&host, |e| e.managers.music.position().unwrap_or(-1.0));
            let ids_after = of_a(&audio);
            let t2 = crate::files::traffic(crate::files::names::MUSIC_A_OGG);
            let asked_paused = (t1.ranges + t1.downloads) - (t0.ranges + t0.downloads);
            let bytes_paused = t1.requested - t0.requested;
            let new_download = t2.downloads > t1.downloads && t2.requested - t1.requested > 4 * 1024 * 1024;
            verdict(
                paused && resumed && !ids_before.is_empty() && held == ids_before && ids_after == ids_before && (p1 - p0).abs() < 0.03 && (p0 - at_pause).abs() < 0.3 && asked_paused == 0 && bytes_paused == 0 && p2 - p1 > 0.8 && !new_download,
                format!("paused {paused} at {at_pause:.2} s; position while paused {p0:.3} -> {p1:.3} s in 1.5 s; requests while paused {asked_paused} ({bytes_paused} bytes); the stream {ids_before:?} kept {held:?}; resumed {resumed}: {p1:.2} -> {p2:.2} s in 1.2 s, the same stream {ids_after:?}, no new download from the start {}", !new_download),
            )
        })
        .await;

    report
        .run("audio: a duck lowers the music and lets it back", async {
            web::sleep_ms(600.0).await; // the 0.5 s fade-in is over
            let before = streams(&audio).first().map(|s| s.heard_gain).unwrap_or(-1.0);
            e(&host, act::duck);
            web::sleep_ms(500.0).await;
            let ducked = streams(&audio).first().map(|s| s.heard_gain).unwrap_or(-1.0);
            let multiplier = e(&host, |e| e.managers.music.duck_multiplier());
            web::sleep_ms(1400.0).await;
            let after = streams(&audio).first().map(|s| s.heard_gain).unwrap_or(-1.0);
            verdict(before > 0.9 && (ducked - 0.25).abs() < 0.05 && (multiplier - 0.25).abs() < 0.02 && after > 0.9, format!("heard at {before:.2}, ducked {ducked:.2} (multiplier {multiplier:.2}), after the release {after:.2}"))
        })
        .await;

    report
        .run("audio: a stinger plays and ducks the music", async {
            let ok = e(&host, act::stinger);
            web::sleep_ms(150.0).await;
            let sting = audio.playing().iter().any(|p| p.name == audio_mix::UP);
            let ducks = e(&host, |e| e.managers.music.ducks().len());
            verdict(ok && sting && ducks >= 1, format!("taken {ok}; \"{}\" in the audio engine's list {sting}; ducks held {ducks}", audio_mix::UP))
        })
        .await;

    report
        .run("audio: a cross-fade to the second track", async {
            web::sleep_ms(1500.0).await;
            let ok = e(&host, |e| act::crossfade_b(e, 1.0, MusicTransitionQuantize::Immediate));
            let both = wait_for(5.0, || streams(&audio).len() >= 2).await;
            let during = describe(&streams(&audio));
            let only_b = wait_for(6.0, || {
                let s = streams(&audio);
                s.len() == 1 && s[0].name == audio_mix::STREAM_B
            })
            .await;
            let now = e(&host, |e| e.managers.music.now_playing().map(|t| t.key.clone()));
            verdict(ok && both && only_b && now.as_deref() == Some("track-b"), format!("taken {ok}; during: {during}; then only B {only_b}; now playing {now:?}"))
        })
        .await;

    report
        .run("audio: a quantised cross-fade waits for the bar", async {
            e(&host, |e| {
                e.managers.music.stop(0.0, MusicTransitionQuantize::Immediate);
            });
            wait_for(3.0, || streams(&audio).is_empty()).await;
            e(&host, act::play_a);
            wait_for(10.0, || streams(&audio).iter().any(|s| s.name == audio_mix::STREAM_A)).await;
            web::sleep_ms(300.0).await;
            let ok = e(&host, |e| act::crossfade_b(e, 0.5, MusicTransitionQuantize::Bar));
            let pending = e(&host, |e| e.managers.music.has_pending_transition());
            let position = e(&host, |e| e.managers.music.position().unwrap_or(0.0));
            let done = wait_for(4.0, || !host.with_engine(|e| e.managers.music.has_pending_transition()).unwrap_or(true)).await;
            let at = e(&host, |e| e.managers.music.position().unwrap_or(0.0));
            let events = host.with_game(|g: &mut AudioMix, _| g.music_events.iter().filter(|m| matches!(m, MusicEvent::TransitionQueued)).count()).unwrap_or(0);
            // 120 bpm, 4 beats: a bar is 2 s; the transition waits for the next bar line.
            verdict(ok && pending && done && events >= 1, format!("asked at {position:.2} s into A (bars every 2 s): queued {pending}, carried out {done} (the new track at {at:.2} s); TransitionQueued events {events}"))
        })
        .await;

    report
        .run("audio: stems play in lock, the second faded in", async {
            e(&host, |e| {
                e.managers.music.stop(0.0, MusicTransitionQuantize::Immediate);
            });
            wait_for(3.0, || streams(&audio).is_empty()).await;
            let ok = e(&host, act::stems_play);
            let both = wait_for(10.0, || streams(&audio).len() == 2).await;
            let start: Vec<Option<f64>> = streams(&audio).iter().map(|s| s.started_at).collect();
            let quiet = streams(&audio).iter().find(|s| s.name == audio_mix::STREAM_B).map(|s| s.heard_gain).unwrap_or(-1.0);
            e(&host, |e| act::stem_fade(e, 1.0));
            web::sleep_ms(1400.0).await;
            let loud = streams(&audio).iter().find(|s| s.name == audio_mix::STREAM_B).map(|s| s.heard_gain).unwrap_or(-1.0);
            let same_start = start.len() == 2 && start[0].is_some() && start[0] == start[1];
            verdict(ok && both && same_start && quiet < 0.05 && loud > 0.9, format!("taken {ok}; both stems {both}, started at {start:?} (the same timeline time: {same_start}); the second heard at {quiet:.2}, after its fade-in {loud:.2}"))
        })
        .await;

    report
        .run("audio: a playlist and its next entry", async {
            let ok = e(&host, act::playlist_play);
            let first = wait_for(10.0, || host.with_engine(|e| e.managers.music.now_playing().map(|t| t.key == "list-a").unwrap_or(false)).unwrap_or(false)).await;
            web::sleep_ms(500.0).await;
            let next = e(&host, |e| e.managers.music.next(0.3));
            let second = wait_for(6.0, || host.with_engine(|e| e.managers.music.now_playing().map(|t| t.key == "list-b").unwrap_or(false)).unwrap_or(false)).await;
            let playing_b = wait_for(10.0, || streams(&audio).iter().any(|s| s.name == audio_mix::STREAM_B)).await;
            verdict(ok && first && next && second && playing_b, format!("taken {ok}; first entry {first}; next {next}; second entry {second}, its stream playing {playing_b}"))
        })
        .await;

    e(&host, act::stop);
    web::sleep_ms(700.0).await;
    shown.hide();
}

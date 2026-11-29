//! The Sound page: sound effects, the voice pool, buses, and the music director over streamed Ogg tracks.

use codebrix_gameengine::audio::{Bus, SfxPlayOptions};
use codebrix_gameengine::browser::GameHost;
use codebrix_gameengine::music::MusicTransitionQuantize;
use codebrix_gameengine::Engine;
use dioxus::prelude::*;

use crate::demo::{use_demo, use_font, use_page_host, use_ticker, Demo};
use crate::files::names;
use crate::games::audio_mix::{self, act, AudioMix};
use crate::ui::{PageCanvas, PageHead, Row, BUTTON, BUTTON_QUIET, READOUT};

/// Loads the sounds and registers both music streams with a host.
pub async fn load_audio(demo: &Demo, host: &GameHost) -> Result<(), String> {
    demo.add_sound(host, audio_mix::ZAP, names::ZAP_OGG).await?;
    demo.add_sound(host, audio_mix::UP, names::SHIELD_UP_OGG).await?;
    demo.add_sound(host, audio_mix::DOWN, names::SHIELD_DOWN_OGG).await?;
    host.with_engine(audio_mix::register_effects).ok_or("busy")?;
    demo.add_music(host, audio_mix::STREAM_A, names::MUSIC_A_OGG).await?;
    demo.add_music(host, audio_mix::STREAM_B, names::MUSIC_B_OGG).await?;
    Ok(())
}

/// A button that acts on the engine.
#[component]
fn Act(label: String, quiet: bool, act: Callback<(), ()>) -> Element {
    rsx! { button { class: if quiet { BUTTON_QUIET } else { BUTTON }, onclick: move |_| act.call(()), "{label}" } }
}

/// The page.
#[component]
pub fn AudioPage() -> Element {
    let demo = use_demo();
    let host = use_page_host(audio_mix::configuration, AudioMix::default);
    let font = use_font(&host);
    let mut loaded = use_signal(|| "loading the sounds...".to_string());
    {
        let (demo, host) = (demo.clone(), host.clone());
        use_future(move || {
            let (demo, host) = (demo.clone(), host.clone());
            async move {
                loaded.set(match load_audio(&demo, &host).await {
                    Ok(()) => "sounds and both music streams are in".to_string(),
                    Err(e) => format!("Error: {e}"),
                });
            }
        });
    }
    let _ = use_ticker(200.0);
    let on = |f: fn(&mut Engine)| {
        let host = host.clone();
        Callback::new(move |_| {
            host.with_engine(f);
        })
    };
    let playing: Vec<String> = demo.audio.as_ref().map(|a| a.playing().iter().map(|p| format!("{} ({:?}, group {}) heard at {:.2}", p.name, p.state, p.group.as_deref().unwrap_or("-"), p.heard_gain)).collect()).unwrap_or_default();
    rsx! {
        PageHead { title: "Sound and music",
            p { "Click the canvas (or press a key on it) first: that one action starts the sound. SOUND EFFECTS are played by key with a volume, a pan and a priority; at most so many play at once (the VOICE POOL: here 4), the lowest priority and the oldest giving way, and \"shield-down\" plays one copy at a time. The BUSES are the audio engine's groups: master, music, effects and a bus of the game's own (\"ui\")." }
            p { "The MUSIC DIRECTOR plays two pieces streamed from the backend (Ogg/Vorbis, read in parts as they play): play, cross-fade (at once, or on the next bar of track A's 120 bpm grid), a timed duck, a stinger that ducks the music, the two pieces as STEMS of one (the second faded in and out in lock), and a playlist." }
        }
        PageCanvas { host: host.clone(), font, label: "The sound demo: click to start the sound" }
        p { class: "mt-2 {READOUT}", "{loaded}" }
        Row {
            Act { label: "Play A", quiet: false, act: on(|e| { act::play_a(e); }) }
            Act { label: "Cross-fade to B", quiet: false, act: on(|e| { act::crossfade_b(e, 2.0, MusicTransitionQuantize::Immediate); }) }
            Act { label: "... on the next bar", quiet: true, act: on(|e| { act::crossfade_b(e, 1.0, MusicTransitionQuantize::Bar); }) }
            Act { label: "Duck", quiet: true, act: on(act::duck) }
            Act { label: "Stinger", quiet: true, act: on(|e| { act::stinger(e); }) }
            Act { label: "Stems", quiet: false, act: on(|e| { act::stems_play(e); }) }
            Act { label: "Second stem in", quiet: true, act: on(|e| { act::stem_fade(e, 1.0); }) }
            Act { label: "Second stem out", quiet: true, act: on(|e| { act::stem_fade(e, 0.0); }) }
            Act { label: "Playlist", quiet: false, act: on(|e| { act::playlist_play(e); }) }
            Act { label: "Next", quiet: true, act: on(|e| { e.managers.music.next(0.5); }) }
            Act { label: "Stop music", quiet: true, act: on(|e| { act::stop(e); }) }
        }
        Row {
            Act { label: "Zap left", quiet: false, act: on(|e| { e.managers.audio.try_play_sfx(audio_mix::ZAP, 1.0, -0.9, 0); }) }
            Act { label: "Zap centre", quiet: false, act: on(|e| { e.managers.audio.try_play_sfx(audio_mix::ZAP, 1.0, 0.0, 0); }) }
            Act { label: "Zap right", quiet: false, act: on(|e| { e.managers.audio.try_play_sfx(audio_mix::ZAP, 1.0, 0.9, 0); }) }
            Act { label: "Zap quiet", quiet: true, act: on(|e| { e.managers.audio.try_play_sfx(audio_mix::ZAP, 0.25, 0.0, 0); }) }
            Act { label: "Six at once (pool of 4, lowest priority gives way)", quiet: true, act: on(|e| { e.managers.audio.set_max_voices(4); e.managers.audio.cull_policy = codebrix_gameengine::audio::CullPolicy::CullLowestPriority; for i in 0..6 { e.managers.audio.play_sfx(audio_mix::UP, &SfxPlayOptions { priority: i % 2, looping: true, ..SfxPlayOptions::default() }); } }) }
            Act { label: "Stop effects", quiet: true, act: on(|e| { e.managers.audio.stop_all_sfx(); }) }
            Act { label: "Shield down (one copy)", quiet: true, act: on(|e| { e.managers.audio.try_play_sfx(audio_mix::DOWN, 1.0, 0.0, 0); }) }
        }
        Row {
            Act { label: "Effects bus 0.3", quiet: true, act: on(|e| e.managers.audio.set_bus_volume(&Bus::Effects, 0.3)) }
            Act { label: "Effects bus 1", quiet: true, act: on(|e| e.managers.audio.set_bus_volume(&Bus::Effects, 1.0)) }
            Act { label: "Mute music", quiet: true, act: on(|e| { let m = e.managers.audio.is_bus_muted(&Bus::Music); e.managers.audio.set_bus_muted(&Bus::Music, !m); }) }
            Act { label: "Fade master to 0.5", quiet: true, act: on(|e| e.managers.audio.fade_bus(&Bus::Master, 0.5, 1.0)) }
            Act { label: "Master 1", quiet: true, act: on(|e| e.managers.audio.set_bus_volume(&Bus::Master, 1.0)) }
        }
        div { id: "audio-playing", class: "mt-2 {READOUT}",
            for line in playing {
                p { "{line}" }
            }
        }
    }
}

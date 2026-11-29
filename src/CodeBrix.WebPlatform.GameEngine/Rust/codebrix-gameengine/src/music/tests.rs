use super::*;
use crate::audio::{RecordedInstance, RecordingSoundOutput, SoundCall};
use MusicTransitionQuantize::*;

const FRAME: f64 = 1.0 / 60.0;

fn setup() -> (MusicManager, RecordingSoundOutput) {
    let rec = RecordingSoundOutput::new();
    for name in ["a.ogg", "b.ogg", "c.ogg", "drums.ogg", "bass.ogg"] {
        rec.add_stream(name, Some(60.0));
    }
    rec.add_sound("sting.ogg", Some(1.0));
    rec.add_sound("loop.wav", Some(4.0));
    let mut m = MusicManager::default();
    m.set_output(SharedSoundOutput::new(rec.clone()));
    (m, rec)
}

fn tick(m: &mut MusicManager, rec: &RecordingSoundOutput, seconds: f64) {
    let mut left = seconds;
    while left > 1e-9 {
        let dt = left.min(FRAME);
        rec.advance(dt);
        m.update(dt);
        left -= dt;
    }
}

fn grid() -> MusicTimeline {
    MusicTimeline::new(120.0, 4.0).unwrap() // a bar every 2 s
}

fn instance_of(rec: &RecordingSoundOutput, name: &str) -> RecordedInstance {
    rec.instances().into_iter().rev().find(|i| i.name == name).expect("played")
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

#[test]
fn a_track_plays_in_the_music_group_and_loops() {
    let (mut m, rec) = setup();
    m.play(MusicTrack::stream("title", "a.ogg"), 0.0, Immediate).unwrap();
    let i = instance_of(&rec, "a.ogg");
    assert_eq!(i.request.group.as_deref(), Some("music"));
    assert!(i.request.looping);
    assert_eq!(i.request.volume, 1.0);
    assert_eq!(i.request.at, None);
    assert_eq!(m.now_playing().unwrap().key, "title");
    assert!(m.is_playing());
    assert_eq!(m.take_events(), vec![MusicEvent::Started { key: "title".into() }]);
    tick(&mut m, &rec, 1.0);
    assert!((m.position().unwrap() - 1.0).abs() < 1e-6);
}

#[test]
fn a_sound_track_plays_through_play() {
    let (mut m, rec) = setup();
    m.play(MusicTrack::sound("loop", "loop.wav"), 0.0, Immediate).unwrap();
    assert!(matches!(rec.calls()[0], SoundCall::Play { .. }));
}

#[test]
fn errors_are_plain() {
    let mut bare = MusicManager::default();
    assert!(matches!(bare.play(MusicTrack::stream("t", "a.ogg"), 0.0, Immediate), Err(EngineError::InvalidState(_))));
    let (mut m, _) = setup();
    let mut empty = MusicTrack::stream("t", "a.ogg");
    empty.layers.clear();
    assert!(matches!(m.play(empty, 0.0, Immediate), Err(EngineError::InvalidArgument(_))));
    assert!(m.play(MusicTrack::stream("t", ""), 0.0, Immediate).is_err());
    assert!(matches!(m.play(MusicTrack::stream("t", "missing.ogg"), 0.0, Immediate), Err(EngineError::NotFound(_))));
    assert!(!m.is_playing());
    assert!(!m.stop(1.0, Immediate));
    assert!(!m.pause());
    assert!(!m.resume());
    assert!(!m.seek(3.0));
    assert!(!m.jump_to_marker("x"));
    assert!(!m.fade_stem_to("x", 1.0, 1.0));
    assert_eq!(m.position(), None);
}

#[test]
fn a_fade_in_ramps_the_voice_every_frame() {
    let (mut m, rec) = setup();
    m.play(MusicTrack::stream("t", "a.ogg").with_volume(0.8), 2.0, Immediate).unwrap();
    let id = instance_of(&rec, "a.ogg").id;
    assert_eq!(instance_of(&rec, "a.ogg").request.volume, 0.0);
    tick(&mut m, &rec, 1.0);
    assert!(close(rec.instance(id).unwrap().volume, 0.4));
    let ramps: Vec<f64> = rec
        .calls()
        .iter()
        .filter_map(|c| match c {
            SoundCall::SetVolume { ramp_seconds, .. } => Some(*ramp_seconds),
            _ => None,
        })
        .collect();
    assert!(!ramps.is_empty());
    assert!(ramps.iter().all(|r| (r - FRAME).abs() < 1e-9), "each change ramps over the frame");
    tick(&mut m, &rec, 1.5);
    assert!(close(rec.instance(id).unwrap().volume, 0.8));
    assert_eq!(m.active_fade_count(), 0);
    let before = rec.calls().len();
    tick(&mut m, &rec, 0.5);
    assert_eq!(rec.calls().len(), before, "nothing is sent when nothing changes");
}

#[test]
fn a_crossfade_uses_one_progress_for_both_sides() {
    let (mut m, rec) = setup();
    m.play(MusicTrack::stream("a", "a.ogg"), 0.0, Immediate).unwrap();
    m.crossfade_to(MusicTrack::stream("b", "b.ogg"), 2.0, Immediate).unwrap();
    let (a, b) = (instance_of(&rec, "a.ogg").id, instance_of(&rec, "b.ogg").id);
    tick(&mut m, &rec, 1.0);
    let (ga, gb) = (rec.instance(a).unwrap().volume, rec.instance(b).unwrap().volume);
    assert!((ga * ga + gb * gb - 1.0).abs() < 1e-3, "equal power: {ga} {gb}");
    assert!(close(ga, gb));
    assert_eq!(m.active_fade_count(), 2);
    tick(&mut m, &rec, 1.1);
    assert!(!rec.is_playing(a), "the outgoing side is stopped at the end of its fade");
    assert!(close(rec.instance(b).unwrap().volume, 1.0));
    assert_eq!(m.now_playing().unwrap().key, "b");
    let ev = m.take_events();
    assert!(ev.contains(&MusicEvent::Stopped { key: "a".into() }));
    assert!(!ev.contains(&MusicEvent::Ended { key: "a".into() }), "a stop is never an end");
}

#[test]
fn a_linear_crossfade_sums_to_one() {
    let (mut m, rec) = setup();
    m.crossfade_curve = MusicFadeCurve::Linear;
    m.play(MusicTrack::stream("a", "a.ogg"), 0.0, Immediate).unwrap();
    m.crossfade_to(MusicTrack::stream("b", "b.ogg"), 2.0, Immediate).unwrap();
    tick(&mut m, &rec, 0.5);
    let (a, b) = (instance_of(&rec, "a.ogg"), instance_of(&rec, "b.ogg"));
    assert!(close(a.volume + b.volume, 1.0));
}

#[test]
fn a_crossfade_from_nothing_is_a_fade_in_and_with_zero_length_a_cut() {
    let (mut m, rec) = setup();
    m.crossfade_to(MusicTrack::stream("a", "a.ogg"), 1.0, Immediate).unwrap();
    assert_eq!(instance_of(&rec, "a.ogg").request.volume, 0.0);
    tick(&mut m, &rec, 1.1);
    m.crossfade_to(MusicTrack::stream("b", "b.ogg"), 0.0, Immediate).unwrap();
    assert!(!rec.is_playing(instance_of(&rec, "a.ogg").id));
    assert_eq!(instance_of(&rec, "b.ogg").request.volume, 1.0);
}

#[test]
fn play_over_a_track_cuts_it() {
    let (mut m, rec) = setup();
    m.play(MusicTrack::stream("a", "a.ogg"), 0.0, Immediate).unwrap();
    m.play(MusicTrack::stream("b", "b.ogg"), 0.0, Immediate).unwrap();
    assert!(!rec.is_playing(instance_of(&rec, "a.ogg").id));
    assert!(rec.is_playing(instance_of(&rec, "b.ogg").id));
}

#[test]
fn a_bar_quantised_crossfade_waits_and_lands_on_the_bar_exactly() {
    let (mut m, rec) = setup();
    m.play(MusicTrack::stream("a", "a.ogg").with_timeline(grid()), 0.0, Immediate).unwrap();
    tick(&mut m, &rec, 0.5);
    m.crossfade_to(MusicTrack::stream("b", "b.ogg"), 1.0, Bar).unwrap();
    assert!(m.has_pending_transition());
    assert!(m.take_events().contains(&MusicEvent::TransitionQueued));
    tick(&mut m, &rec, 1.3);
    assert!(rec.instances().iter().all(|i| i.name != "b.ogg"), "not yet");
    tick(&mut m, &rec, 0.15);
    assert!(!m.has_pending_transition());
    let b = instance_of(&rec, "b.ogg");
    let at = b.request.at.expect("placed at an exact time");
    assert!((at - 2.0).abs() < 1e-6, "the bar line at 2 s, placed at {at}");
    // Before the bar both sides hold their levels; the fade runs from the bar.
    assert!(close(rec.instance(instance_of(&rec, "a.ogg").id).unwrap().volume, 1.0));
    tick(&mut m, &rec, 0.5 + 0.05);
    let ga = rec.instance(instance_of(&rec, "a.ogg").id).unwrap().volume;
    assert!(ga < 0.99 && ga > 0.5, "the outgoing side is fading: {ga}");
}

#[test]
fn a_boundary_near_enough_is_placed_at_once() {
    let (mut m, rec) = setup();
    m.play(MusicTrack::stream("a", "a.ogg").with_timeline(grid()), 0.0, Immediate).unwrap();
    tick(&mut m, &rec, 0.45);
    m.play(MusicTrack::stream("b", "b.ogg"), 0.0, Beat).unwrap();
    assert!(!m.has_pending_transition());
    let at = instance_of(&rec, "b.ogg").request.at.unwrap();
    assert!((at - 0.5).abs() < 1e-6);
    assert!(rec.calls().iter().any(|c| matches!(c, SoundCall::Stop { at: Some(t), .. } if (t - 0.5).abs() < 1e-6)), "the old one stops on the beat");
}

#[test]
fn without_a_timeline_a_quantised_transition_happens_at_once() {
    let (mut m, rec) = setup();
    m.play(MusicTrack::stream("a", "a.ogg"), 0.0, Immediate).unwrap();
    tick(&mut m, &rec, 0.3);
    m.play(MusicTrack::stream("b", "b.ogg"), 0.0, Bar).unwrap();
    assert!(!m.has_pending_transition());
    assert_eq!(instance_of(&rec, "b.ogg").request.at, None);
    // Nothing playing: at once too.
    let (mut m2, rec2) = setup();
    m2.play(MusicTrack::stream("b", "b.ogg").with_timeline(grid()), 0.0, Bar).unwrap();
    assert_eq!(instance_of(&rec2, "b.ogg").request.at, None);
}

#[test]
fn a_queued_transition_can_be_cancelled_or_replaced() {
    let (mut m, rec) = setup();
    m.play(MusicTrack::stream("a", "a.ogg").with_timeline(grid()), 0.0, Immediate).unwrap();
    tick(&mut m, &rec, 0.2);
    m.crossfade_to(MusicTrack::stream("b", "b.ogg"), 1.0, Bar).unwrap();
    assert!(m.cancel_pending_transition());
    assert!(!m.cancel_pending_transition());
    tick(&mut m, &rec, 3.0);
    assert!(rec.instances().iter().all(|i| i.name != "b.ogg"));
    m.crossfade_to(MusicTrack::stream("b", "b.ogg"), 1.0, Bar).unwrap();
    m.crossfade_to(MusicTrack::stream("c", "c.ogg"), 1.0, Immediate).unwrap();
    assert!(!m.has_pending_transition(), "a transition outright cancels a queued one");
    tick(&mut m, &rec, 3.0);
    assert!(rec.instances().iter().all(|i| i.name != "b.ogg"), "the stale change never lands");
    assert_eq!(m.now_playing().unwrap().key, "c");
    assert!(m.take_events().contains(&MusicEvent::TransitionCancelled));
}

#[test]
fn a_pending_transition_cannot_start_while_the_director_is_not_updated() {
    let (mut m, rec) = setup();
    m.play(MusicTrack::stream("a", "a.ogg").with_timeline(grid()), 0.0, Immediate).unwrap();
    tick(&mut m, &rec, 0.5);
    m.stop(0.0, Bar);
    rec.advance(5.0); // an engine pause: the music plays on, the director does not run
    assert!(m.has_pending_transition());
    assert!(rec.is_playing(instance_of(&rec, "a.ogg").id));
    m.update(FRAME);
    // The position is now 5.5 + a frame: the next bar is at 6.
    assert!(m.has_pending_transition());
    tick(&mut m, &rec, 0.5);
    assert!(!m.has_pending_transition());
    let stop_at = rec.calls().iter().find_map(|c| match c {
        SoundCall::Stop { at, .. } => *at,
        _ => None,
    });
    assert!((stop_at.unwrap() - 6.0).abs() < 1e-6);
    assert!(m.now_playing().is_none());
}

#[test]
fn a_looping_tracks_wrap_finds_the_boundary_again() {
    let (mut m, rec) = setup();
    rec.add_stream("short.ogg", Some(3.0));
    let bar4 = MusicTimeline::new(60.0, 4.0).unwrap(); // a bar every 4 s, longer than the track
    m.play(MusicTrack::stream("s", "short.ogg").with_timeline(bar4), 0.0, Immediate).unwrap();
    tick(&mut m, &rec, 1.0);
    m.play(MusicTrack::stream("b", "b.ogg"), 0.0, Bar).unwrap();
    tick(&mut m, &rec, 2.5); // the track wraps at 3 s (its length is not declared), back to 0.5
    assert!(m.has_pending_transition(), "the boundary is found again after the wrap, not taken as passed");
    assert!(rec.instances().iter().all(|i| i.name != "b.ogg"));
}

#[test]
fn the_loop_point_of_a_track_of_known_length_is_a_boundary() {
    let (mut m, rec) = setup();
    rec.add_stream("short.ogg", Some(3.0));
    let bar4 = MusicTimeline::new(60.0, 4.0).unwrap();
    m.play(MusicTrack::stream("s", "short.ogg").with_timeline(bar4).with_duration(3.0), 0.0, Immediate).unwrap();
    tick(&mut m, &rec, 1.0);
    m.play(MusicTrack::stream("b", "b.ogg"), 0.0, Bar).unwrap();
    tick(&mut m, &rec, 1.5);
    assert!(m.has_pending_transition());
    tick(&mut m, &rec, 0.5);
    assert!(!m.has_pending_transition());
    let at = instance_of(&rec, "b.ogg").request.at.unwrap();
    assert!((at - 3.0).abs() < 1e-6, "placed on the loop point: {at}");
}

#[test]
fn stopping_fades_out_or_cuts() {
    let (mut m, rec) = setup();
    m.play(MusicTrack::stream("a", "a.ogg"), 0.0, Immediate).unwrap();
    assert!(m.stop(1.0, Immediate));
    assert!(m.now_playing().is_none());
    let a = instance_of(&rec, "a.ogg").id;
    tick(&mut m, &rec, 0.5);
    assert!(close(rec.instance(a).unwrap().volume, 0.5));
    tick(&mut m, &rec, 0.6);
    assert!(!rec.is_playing(a));
    m.play(MusicTrack::stream("b", "b.ogg"), 0.0, Immediate).unwrap();
    m.stop(0.0, Immediate);
    assert!(!rec.is_playing(instance_of(&rec, "b.ogg").id));
}

#[test]
fn pause_and_resume_keep_the_position_and_the_fade() {
    let (mut m, rec) = setup();
    m.play(MusicTrack::stream("a", "a.ogg"), 2.0, Immediate).unwrap();
    tick(&mut m, &rec, 1.0);
    assert!(m.pause());
    assert!(!m.pause());
    assert!(m.is_paused());
    assert!(!m.is_playing());
    assert!(!rec.is_playing(instance_of(&rec, "a.ogg").id));
    tick(&mut m, &rec, 10.0);
    assert!((m.position().unwrap() - 1.0).abs() < 1e-6);
    assert!(m.resume());
    assert!(!m.resume());
    let i = instance_of(&rec, "a.ogg");
    assert!((i.request.offset_seconds - 1.0).abs() < 1e-6);
    assert!(close(i.request.volume, 0.5), "the fade-in goes on from where it was: {}", i.request.volume);
    tick(&mut m, &rec, 0.5);
    assert!(close(rec.instance(i.id).unwrap().volume, 0.75));
    let starts = m.take_events().iter().filter(|e| matches!(e, MusicEvent::Started { .. })).count();
    assert_eq!(starts, 1, "a resume is not a start");
}

#[test]
fn seeking_and_markers() {
    let (mut m, rec) = setup();
    let t = grid().with_marker("Chorus", 32.0);
    m.play(MusicTrack::stream("a", "a.ogg").with_timeline(t).with_duration(60.0), 0.0, Immediate).unwrap();
    assert!(m.seek(10.0));
    assert!((m.position().unwrap() - 10.0).abs() < 1e-6);
    assert!(m.jump_to_marker("chorus"));
    assert!((m.position().unwrap() - 32.0).abs() < 1e-6);
    assert!(!m.jump_to_marker("bridge"));
    assert!((m.position().unwrap() - 32.0).abs() < 1e-6, "no marker: no seek");
    assert!(m.take_events().contains(&MusicEvent::MarkerJumped { name: "chorus".into(), time_seconds: 32.0 }));
    assert!(m.seek(75.0));
    assert!((m.position().unwrap() - 15.0).abs() < 1e-6, "a looping track wraps");
    m.pause();
    assert!(m.seek(5.0));
    assert_eq!(m.position(), Some(5.0));
    m.resume();
    assert!((instance_of(&rec, "a.ogg").request.offset_seconds - 5.0).abs() < 1e-6);
    assert!(m.seek(f64::NAN));
    assert_eq!(m.position(), Some(0.0));
}

#[test]
fn ducks_are_counted_and_the_deepest_wins() {
    let (mut m, rec) = setup();
    m.play(MusicTrack::stream("a", "a.ogg"), 0.0, Immediate).unwrap();
    let a = instance_of(&rec, "a.ogg").id;
    let d1 = m.push_duck(0.5, 0.0, 0.0);
    let d2 = m.push_duck(0.2, 1.0, 2.0);
    tick(&mut m, &rec, 1.0);
    assert!(close(m.duck_multiplier(), 0.2));
    assert!(close(rec.instance(a).unwrap().volume, 0.2));
    assert!(m.release_duck(d2));
    assert!(!m.release_duck(d2));
    tick(&mut m, &rec, 1.0);
    assert!(close(m.duck_multiplier(), 0.35), "half way back to the remaining 0.5 over 2 s: {}", m.duck_multiplier());
    tick(&mut m, &rec, 1.1);
    assert!(close(m.duck_multiplier(), 0.5));
    assert_eq!(m.ducks().len(), 1);
    m.release_duck(d1);
    assert!(close(m.duck_multiplier(), 1.0), "a release of 0 is at once");
    assert!(m.ducks().is_empty());
}

#[test]
fn a_shallower_duck_changes_nothing_and_depths_are_clamped() {
    let (mut m, _) = setup();
    m.push_duck(0.3, 0.0, 0.0);
    m.push_duck(0.8, 5.0, 5.0);
    assert!(close(m.duck_multiplier(), 0.3));
    let n = m.push_duck(f32::NAN, f64::NAN, -1.0);
    let info = m.ducks().into_iter().find(|d| d.handle == n).unwrap();
    assert_eq!((info.depth, info.attack_seconds, info.release_seconds), (1.0, 0.0, 0.0));
    m.push_duck(-3.0, 0.0, 0.0);
    assert!(close(m.duck_multiplier(), 0.0));
    m.clear_ducks();
    assert!(m.ducks().is_empty());
    assert!(close(m.duck_multiplier(), 0.0), "coming back over the longest release, from where it was");
}

#[test]
fn a_timed_duck_holds_on_the_directors_clock() {
    let (mut m, rec) = setup();
    m.duck(0.4, 0.5, 1.0, 0.5);
    tick(&mut m, &rec, 0.5);
    assert!(close(m.duck_multiplier(), 0.4));
    // An engine pause: no updates, so the hold does not run out.
    rec.advance(30.0);
    assert!(close(m.duck_multiplier(), 0.4));
    tick(&mut m, &rec, 0.9);
    assert_eq!(m.ducks().len(), 1, "still holding");
    tick(&mut m, &rec, 0.11);
    assert!(m.ducks().is_empty());
    tick(&mut m, &rec, 0.6);
    assert!(close(m.duck_multiplier(), 1.0));
}

#[test]
fn clear_ducks_is_the_escape_hatch() {
    let (mut m, rec) = setup();
    m.push_duck(0.2, 0.0, 1.0);
    m.push_duck(0.5, 0.0, 2.0);
    m.clear_ducks();
    tick(&mut m, &rec, 1.0);
    assert!(close(m.duck_multiplier(), 0.6), "back over the longest release: {}", m.duck_multiplier());
}

#[test]
fn a_stinger_on_the_music_bus_ducks_the_music_until_it_ends() {
    let (mut m, rec) = setup();
    m.stinger_duck_attack_seconds = 0.0;
    m.stinger_duck_release_seconds = 0.0;
    m.play(MusicTrack::stream("a", "a.ogg"), 0.0, Immediate).unwrap();
    assert!(m.play_stinger("sting.ogg", 0.9, true));
    let s = instance_of(&rec, "sting.ogg");
    assert_eq!(s.request.group.as_deref(), Some("music"));
    assert!(close(s.request.volume, 0.45), "the stinger is ducked too");
    tick(&mut m, &rec, 0.5);
    assert!(close(rec.instance(instance_of(&rec, "a.ogg").id).unwrap().volume, 0.5));
    tick(&mut m, &rec, 0.6);
    assert!(m.ducks().is_empty(), "the duck ends with the stinger");
    assert!(close(rec.instance(instance_of(&rec, "a.ogg").id).unwrap().volume, 1.0));
    assert!(!m.play_stinger("missing.ogg", 1.0, true));
    assert!(m.ducks().is_empty());
}

#[test]
fn a_stinger_on_another_bus_is_not_ducked() {
    let (mut m, rec) = setup();
    m.stinger_duck_attack_seconds = 0.0;
    m.push_duck(0.25, 0.0, 0.0);
    assert!(m.play_stinger_on_bus("sting.ogg", Bus::Effects, 1.0, true, 0.1));
    let s = instance_of(&rec, "sting.ogg");
    assert_eq!(s.request.group.as_deref(), Some("effects"));
    assert_eq!(s.request.volume, 1.0);
    assert!(close(m.duck_multiplier(), 0.1));
    assert!(m.play_stinger("sting.ogg", 1.0, false));
    assert_eq!(m.ducks().len(), 2);
}

#[test]
fn a_held_duck_outlives_its_stinger_and_is_held_even_when_it_does_not_play() {
    let (mut m, rec) = setup();
    let h = m.play_stinger_with_held_duck("sting.ogg", 0.2, 0.0, 0.0, Bus::Effects, 1.0);
    tick(&mut m, &rec, 2.0);
    assert!(close(m.duck_multiplier(), 0.2));
    assert!(m.release_duck(h));
    assert!(close(m.duck_multiplier(), 1.0));
    let h2 = m.play_stinger_with_held_duck("missing.ogg", 0.3, 0.0, 0.0, Bus::Effects, 1.0);
    assert!(close(m.duck_multiplier(), 0.3));
    assert_eq!(h2.id(), DuckHandle::from_id(h2.id()).id());
}

#[test]
fn stems_start_together_and_fade_independently() {
    let (mut m, rec) = setup();
    let set = MusicStemSet::new("battle", &[("drums", "drums.ogg"), ("bass", "bass.ogg")]);
    m.play(set, 0.0, Immediate).unwrap();
    let (d, b) = (instance_of(&rec, "drums.ogg"), instance_of(&rec, "bass.ogg"));
    assert_eq!(d.request.at, b.request.at);
    assert!((d.request.at.unwrap() - 0.05).abs() < 1e-9);
    assert_eq!((d.request.volume, b.request.volume), (1.0, 0.0));
    assert!(m.fade_stem_to("BASS", 1.0, 1.0));
    assert!(!m.fade_stem_to("guitar", 1.0, 1.0));
    tick(&mut m, &rec, 0.5);
    assert!(close(rec.instance(b.id).unwrap().volume, 0.5));
    assert_eq!(m.stem_volume("bass"), Some(1.0));
    assert!(m.set_stem_volume("drums", 0.0));
    tick(&mut m, &rec, FRAME);
    assert!(close(rec.instance(d.id).unwrap().volume, 0.0));
    assert_eq!(m.stem_volume("nope"), None);
}

#[test]
fn a_playlist_advances_at_each_natural_end_and_finishes() {
    let (mut m, rec) = setup();
    rec.add_stream("one.ogg", Some(1.0));
    rec.add_stream("two.ogg", Some(1.0));
    let p = MusicPlaylist::with_tracks([MusicTrack::stream("one", "one.ogg"), MusicTrack::stream("two", "two.ogg")]);
    m.play_playlist(p, 0.0).unwrap();
    assert!(!instance_of(&rec, "one.ogg").request.looping, "a playlist plays its entries once");
    tick(&mut m, &rec, 1.1);
    assert_eq!(m.now_playing().unwrap().key, "two");
    tick(&mut m, &rec, 1.1);
    assert!(m.now_playing().is_none());
    let ev = m.take_events();
    assert!(ev.contains(&MusicEvent::Ended { key: "one".into() }));
    assert!(ev.contains(&MusicEvent::PlaylistAdvanced { index: 1, key: "two".into() }));
    assert!(ev.contains(&MusicEvent::PlaylistFinished));
    assert!(m.playlist().unwrap().is_finished());
}

#[test]
fn next_and_previous_cross_fade_and_repeat_one_loops() {
    let (mut m, rec) = setup();
    let p = MusicPlaylist::with_tracks([MusicTrack::stream("a", "a.ogg"), MusicTrack::stream("b", "b.ogg")]).with_repeat(MusicRepeatMode::One);
    m.play_playlist(p, 1.0).unwrap();
    assert!(instance_of(&rec, "a.ogg").request.looping, "repeat One loops its track");
    assert!(m.next(1.0));
    assert_eq!(m.now_playing().unwrap().key, "b");
    assert_eq!(m.playlist().unwrap().current_index(), Some(1));
    assert!(m.previous(0.0));
    assert_eq!(m.now_playing().unwrap().key, "a");
    let mut plain = MusicPlaylist::with_tracks([MusicTrack::stream("c", "c.ogg")]);
    plain.repeat_mode = MusicRepeatMode::None;
    m.play_playlist(plain, 0.0).unwrap();
    assert!(!m.next(0.0), "past the end: the music stops");
    assert!(m.now_playing().is_none());
    assert!(m.play_playlist(MusicPlaylist::new(), 0.0).is_err());
    assert!(!m.next(0.0), "no playlist");
    m.play_playlist(MusicPlaylist::with_tracks([MusicTrack::stream("a", "a.ogg")]), 0.0).unwrap();
    m.play(MusicTrack::stream("b", "b.ogg"), 0.0, Immediate).unwrap();
    assert!(m.playlist().is_none(), "playing a track ends playlist play");
    m.play_playlist(MusicPlaylist::with_tracks([MusicTrack::stream("a", "a.ogg")]), 0.0).unwrap();
    assert!(m.clear_playlist().is_some());
}

#[test]
fn a_track_whose_voices_all_end_ends() {
    let (mut m, rec) = setup();
    m.play(MusicTrack::stream("a", "a.ogg"), 0.0, Immediate).unwrap();
    rec.finish(instance_of(&rec, "a.ogg").id);
    tick(&mut m, &rec, FRAME);
    assert!(m.now_playing().is_none());
    assert!(m.take_events().contains(&MusicEvent::Ended { key: "a".into() }));
}

#[test]
fn the_engine_drives_it_through_frame_step() {
    let (music, rec) = setup();
    let mut managers = Managers { music, ..Managers::default() };
    managers.music.play(MusicTrack::stream("a", "a.ogg"), 1.0, Immediate).unwrap();
    rec.advance(0.5);
    frame_step(&mut managers, &CycleContext { delta_seconds: 0.5, ..CycleContext::default() });
    assert!(close(rec.instance(instance_of(&rec, "a.ogg").id).unwrap().volume, 0.5));
    assert!((managers.music.clock() - 0.5).abs() < 1e-9);
    managers.music.update(f64::NAN);
    managers.music.update(-1.0);
    assert!((managers.music.clock() - 0.5).abs() < 1e-9, "bad deltas count as 0");
    assert!(format!("{:?}", managers.music).contains("MusicManager"));
}

#[test]
fn the_state_round_trips_through_the_public_api() {
    let (mut m, rec) = setup();
    let set = MusicStemSet::new("battle", &[("drums", "drums.ogg"), ("bass", "bass.ogg")]).with_timeline(grid().with_marker("x", 4.0));
    m.play(set, 0.0, Immediate).unwrap();
    m.fade_stem_to("bass", 0.6, 0.0);
    tick(&mut m, &rec, 3.25);
    let duck = m.push_duck(0.4, 0.0, 1.0);
    m.crossfade_curve = MusicFadeCurve::Linear;
    m.stinger_duck_depth = 0.7;

    // Read everything...
    let track = m.now_playing().unwrap().clone();
    let position = m.position().unwrap();
    let ducks = m.ducks();
    // ...and set it on a fresh director over a fresh output.
    let (mut fresh, _rec2) = setup();
    fresh.play(track.clone(), 0.0, Immediate).unwrap();
    assert!(fresh.seek(position));
    for d in &ducks {
        fresh.restore_duck(d.clone());
    }
    fresh.crossfade_curve = m.crossfade_curve;
    fresh.stinger_duck_depth = m.stinger_duck_depth;

    assert_eq!(fresh.now_playing(), m.now_playing());
    assert!((fresh.position().unwrap() - position).abs() < 1e-6);
    assert_eq!(fresh.ducks(), ducks);
    assert_eq!(fresh.stem_volume("bass"), Some(0.6));
    assert!(fresh.release_duck(duck), "a restored handle releases");
    let next = fresh.push_duck(0.5, 0.0, 0.0);
    assert!(next.id() > duck.id(), "new handles never collide with restored ones");
    assert_eq!(fresh.crossfade_curve, MusicFadeCurve::Linear);
}

#[test]
fn clearing_the_output_forgets_what_plays() {
    let (mut m, _rec) = setup();
    m.play(MusicTrack::stream("a", "a.ogg"), 0.0, Immediate).unwrap();
    assert!(m.output().is_some());
    m.clear_output();
    assert!(m.output().is_none());
    assert!(m.now_playing().is_none());
    m.update(1.0);
    assert!(!m.play_stinger("sting.ogg", 1.0, false));
}

#[test]
fn music_asked_for_before_the_audio_starts_plays_when_it_starts() {
    use crate::audio::SoundCall;
    let rec = RecordingSoundOutput::new();
    rec.add_stream("title.ogg", None);
    rec.add_stream("menu.ogg", None);
    rec.set_started(false);
    let mut m = MusicManager::default();
    m.set_output(SharedSoundOutput::new(rec.clone()));
    m.play(MusicTrack::stream("title", "title.ogg"), 0.0, MusicTransitionQuantize::Immediate).unwrap();
    m.play(MusicTrack::stream("menu", "menu.ogg"), 0.0, MusicTransitionQuantize::Immediate).unwrap();
    assert!(m.is_waiting_for_audio_start() && m.has_pending_transition());
    for _ in 0..10 {
        m.update(1.0 / 60.0);
    }
    assert!(!rec.calls().iter().any(|c| matches!(c, SoundCall::PlayStream { .. })), "nothing plays before the start");
    assert!(!m.is_playing());
    rec.set_started(true);
    m.update(1.0 / 60.0);
    let streams: Vec<String> = rec.calls().iter().filter_map(|c| match c { SoundCall::PlayStream { stream, .. } => Some(stream.clone()), _ => None }).collect();
    assert_eq!(streams, ["menu.ogg"], "the latest request plays, once");
    assert!(m.is_playing() && !m.is_waiting_for_audio_start());
    // A stop before the start drops the waiting request.
    let rec2 = RecordingSoundOutput::new();
    rec2.add_stream("title.ogg", None);
    rec2.set_started(false);
    let mut m2 = MusicManager::default();
    m2.set_output(SharedSoundOutput::new(rec2.clone()));
    m2.play(MusicTrack::stream("title", "title.ogg"), 0.0, MusicTransitionQuantize::Immediate).unwrap();
    assert!(m2.stop(0.0, MusicTransitionQuantize::Immediate));
    rec2.set_started(true);
    m2.update(0.1);
    assert!(!m2.is_playing());
}

#[test]
fn a_transition_waiting_for_a_loop_point_goes_when_a_late_frame_finds_the_track_looped() {
    let (mut m, rec) = setup();
    rec.add_stream("loop.ogg", Some(3.0));
    let bar4 = MusicTimeline::new(60.0, 4.0).unwrap(); // the next bar (4 s) is after the loop point (3 s)
    m.play(MusicTrack::stream("l", "loop.ogg").with_timeline(bar4).with_duration(3.0).with_looping(true), 0.0, Immediate).unwrap();
    tick(&mut m, &rec, 1.0);
    m.play(MusicTrack::stream("b", "b.ogg"), 0.0, Bar).unwrap();
    assert!(m.has_pending_transition(), "it waits for the loop point at 3 s");
    // A long frame (a hitch): the track is heard at 0.5 s of its second pass - the loop point went by.
    rec.advance(2.5);
    m.update(2.5);
    assert!(!m.has_pending_transition(), "the boundary it waited for has passed: it goes now, not at the next loop point");
    assert!(rec.is_playing(instance_of(&rec, "b.ogg").id));
}

#[test]
fn a_quantised_transition_does_not_outlive_a_track_that_ends_before_its_boundary() {
    let (mut m, rec) = setup();
    rec.add_stream("once.ogg", Some(3.0));
    let bar4 = MusicTimeline::new(60.0, 4.0).unwrap(); // the next bar (4 s) is after the end (3 s)
    m.play(MusicTrack::stream("o", "once.ogg").with_timeline(bar4.clone()).with_duration(3.0).with_looping(false), 0.0, Immediate).unwrap();
    tick(&mut m, &rec, 1.0);
    m.play(MusicTrack::stream("b", "b.ogg"), 0.0, Bar).unwrap();
    assert!(m.has_pending_transition());
    tick(&mut m, &rec, 2.0);
    assert!(!m.has_pending_transition(), "the end of the track is the boundary");
    let at = instance_of(&rec, "b.ogg").request.at.unwrap();
    assert!((at - 3.0).abs() < 1e-6, "placed at the track's end: {at}");
    // Without a declared length: the track ends (the output says so) and the transition goes then.
    let (mut m, rec) = setup();
    rec.add_stream("once.ogg", None);
    m.play(MusicTrack::stream("o", "once.ogg").with_timeline(bar4).with_looping(false), 0.0, Immediate).unwrap();
    tick(&mut m, &rec, 1.0);
    m.play(MusicTrack::stream("b", "b.ogg"), 0.0, Bar).unwrap();
    rec.finish(instance_of(&rec, "once.ogg").id);
    tick(&mut m, &rec, 0.1);
    tick(&mut m, &rec, 0.1);
    assert!(!m.has_pending_transition(), "nothing is left to wait for");
    assert!(rec.is_playing(instance_of(&rec, "b.ogg").id));
}

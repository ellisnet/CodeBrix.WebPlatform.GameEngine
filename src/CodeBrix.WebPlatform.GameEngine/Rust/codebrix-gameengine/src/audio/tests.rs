use super::*;

fn setup() -> (AudioManager, RecordingSoundOutput) {
    let rec = RecordingSoundOutput::new();
    rec.add_sound("laser.ogg", Some(0.5));
    rec.add_sound("boom.ogg", Some(2.0));
    let mut audio = AudioManager::default();
    audio.set_output(SharedSoundOutput::new(rec.clone()));
    audio.register_sound("laser", "laser.ogg");
    audio.register_sound("boom", "boom.ogg");
    rec.take_calls();
    (audio, rec)
}

fn plays(rec: &RecordingSoundOutput) -> Vec<SoundPlayRequest> {
    rec.calls()
        .into_iter()
        .filter_map(|c| match c {
            SoundCall::Play { request, .. } => Some(request),
            _ => None,
        })
        .collect()
}

#[test]
fn nothing_plays_without_an_output_or_before_the_start() {
    let mut audio = AudioManager::default();
    audio.register_sound("laser", "laser.ogg");
    assert!(!audio.try_play_sfx("laser", 1.0, 0.0, 0));
    let (mut audio, rec) = setup();
    rec.set_started(false);
    assert!(!audio.try_play_sfx("laser", 1.0, 0.0, 0));
    assert!(rec.calls().is_empty());
    rec.set_started(true);
    assert!(audio.try_play_sfx("laser", 1.0, 0.0, 0));
}

#[test]
fn a_play_carries_volume_pan_priority_and_the_effects_bus() {
    let (mut audio, rec) = setup();
    audio.register_sound_with("quiet", SoundEffect::new("laser.ogg").with_volume(0.5)).unwrap();
    assert!(audio.try_play_sfx("quiet", 0.5, -0.25, 7));
    let r = &plays(&rec)[0];
    assert_eq!(r.volume, 0.25);
    assert_eq!(r.pan, -0.25);
    assert_eq!(r.priority, 7);
    assert_eq!(r.group.as_deref(), Some("effects"));
    assert!(!r.looping);
}

#[test]
fn bad_numbers_are_made_safe() {
    let (mut audio, rec) = setup();
    let options = SfxPlayOptions {
        volume: f32::NAN,
        pan: 4.0,
        at: Some(f64::NAN),
        fade_in_seconds: -1.0,
        offset_seconds: f64::INFINITY,
        ..SfxPlayOptions::default()
    };
    assert!(audio.play_sfx("laser", &options).is_some());
    let r = &plays(&rec)[0];
    assert_eq!((r.volume, r.pan, r.at, r.fade_in_seconds, r.offset_seconds), (0.0, 1.0, None, 0.0, 0.0));
    assert!(audio.play_sfx("laser", &SfxPlayOptions { pan: f32::NAN, ..Default::default() }).is_some());
    assert_eq!(plays(&rec)[1].pan, 0.0);
}

#[test]
fn unknown_keys_and_unloaded_sounds_are_reported() {
    let (mut audio, rec) = setup();
    assert!(!audio.try_play_sfx("nope", 1.0, 0.0, 0));
    audio.register_sound("ghost", "ghost.ogg");
    assert!(!audio.try_play_sfx("ghost", 1.0, 0.0, 0));
    assert_eq!(
        audio.take_events(),
        vec![AudioEvent::Missing { key: "nope".into() }, AudioEvent::Missing { key: "ghost".into() }]
    );
    assert_eq!(rec.calls().len(), 1, "only the ghost reached the output");
    assert!(audio.active_voices().is_empty());
}

#[test]
fn registration_is_checked_and_replaceable() {
    let (mut audio, _) = setup();
    assert!(audio.register_sound_with("", SoundEffect::new("x")).is_err());
    assert!(audio.register_sound_with("k", SoundEffect::new("")).is_err());
    audio.register_sound("laser", "other.ogg");
    assert_eq!(audio.sound("laser").unwrap().name, "other.ogg");
    assert_eq!(audio.sound_keys(), vec!["boom".to_string(), "laser".to_string()]);
    assert_eq!(audio.unregister_sound("boom").unwrap().name, "boom.ogg");
    assert!(audio.sound("boom").is_none());
}

#[test]
fn the_pool_steals_the_oldest_by_default() {
    let (mut audio, rec) = setup();
    audio.set_max_voices(2);
    let a = audio.play_sfx("boom", &SfxPlayOptions::default()).unwrap();
    let b = audio.play_sfx("boom", &SfxPlayOptions::default()).unwrap();
    let c = audio.play_sfx("boom", &SfxPlayOptions::default()).unwrap();
    assert!(!rec.is_playing(a));
    assert!(rec.is_playing(b) && rec.is_playing(c));
    assert_eq!(audio.active_voices().len(), 2);
    assert_eq!(audio.take_events(), vec![AudioEvent::Culled { key: "boom".into(), instance: a }]);
}

#[test]
fn lowest_priority_is_stolen_unless_everything_outranks_the_new_play() {
    let (mut audio, _) = setup();
    audio.set_max_voices(2);
    audio.cull_policy = CullPolicy::CullLowestPriority;
    let high = audio.play_sfx("boom", &SfxPlayOptions { priority: 5, ..Default::default() }).unwrap();
    let low = audio.play_sfx("boom", &SfxPlayOptions { priority: 1, ..Default::default() }).unwrap();
    assert!(!audio.try_play_sfx("boom", 1.0, 0.0, 0), "both voices outrank 0");
    assert_eq!(audio.take_events(), vec![AudioEvent::Rejected { key: "boom".into() }]);
    assert!(audio.try_play_sfx("boom", 1.0, 0.0, 1), "a tie steals");
    assert_eq!(audio.take_events(), vec![AudioEvent::Culled { key: "boom".into(), instance: low }]);
    assert!(audio.active_voices().iter().any(|v| v.instance == high));
}

#[test]
fn reject_new_drops_the_new_play() {
    let (mut audio, _) = setup();
    audio.set_max_voices(1);
    audio.cull_policy = CullPolicy::RejectNew;
    let first = audio.play_sfx("boom", &SfxPlayOptions::default()).unwrap();
    assert!(!audio.try_play_sfx("laser", 1.0, 0.0, 99));
    assert_eq!(audio.active_voices()[0].instance, first);
}

#[test]
fn a_keys_copy_limit_steals_its_own_copies_only() {
    let (mut audio, rec) = setup();
    audio.register_sound_with("laser", SoundEffect::new("laser.ogg").with_max_copies(2)).unwrap();
    let boom = audio.play_sfx("boom", &SfxPlayOptions::default()).unwrap();
    let l1 = audio.play_sfx("laser", &SfxPlayOptions::default()).unwrap();
    let _l2 = audio.play_sfx("laser", &SfxPlayOptions::default()).unwrap();
    let _l3 = audio.play_sfx("laser", &SfxPlayOptions::default()).unwrap();
    assert_eq!(audio.copies_of("laser"), 2);
    assert!(rec.is_playing(boom));
    assert!(!rec.is_playing(l1));
    audio.register_sound_with("zero", SoundEffect::new("laser.ogg").with_max_copies(0)).unwrap();
    assert!(audio.try_play_sfx("zero", 1.0, 0.0, 0), "a limit of 0 counts as 1");
    assert!(audio.try_play_sfx("zero", 1.0, 0.0, 0));
    assert_eq!(audio.copies_of("zero"), 1);
}

#[test]
fn ended_voices_free_their_place() {
    let (mut audio, rec) = setup();
    audio.set_max_voices(1);
    audio.cull_policy = CullPolicy::RejectNew;
    assert!(audio.try_play_sfx("laser", 1.0, 0.0, 0));
    rec.advance(0.6);
    let mut m = Managers::default();
    std::mem::swap(&mut m.audio, &mut audio);
    frame_step(&mut m, &CycleContext::default());
    assert!(m.audio.active_voices().is_empty());
    assert!(m.audio.try_play_sfx("laser", 1.0, 0.0, 0));
}

#[test]
fn stopping_one_and_all() {
    let (mut audio, rec) = setup();
    let a = audio.play_sfx("boom", &SfxPlayOptions { looping: true, ..Default::default() }).unwrap();
    let b = audio.play_sfx("boom", &SfxPlayOptions::default()).unwrap();
    assert!(audio.stop_sfx(a, 0.5));
    assert!(!audio.stop_sfx(a, 0.0));
    assert!(rec.calls().contains(&SoundCall::Stop { instance: a, at: None, fade_seconds: 0.5 }));
    assert_eq!(audio.stop_all_sfx(), 1);
    assert!(!rec.is_playing(b));
    assert!(audio.active_voices().is_empty());
}

#[test]
fn a_play_on_another_bus_and_at_a_time() {
    let (mut audio, rec) = setup();
    audio.register_sound_with("ui", SoundEffect::new("laser.ogg").on_bus(Bus::custom("ui"))).unwrap();
    audio.try_play_sfx("ui", 1.0, 0.0, 0);
    let opts = SfxPlayOptions { bus: Some(Bus::Master), at: Some(3.0), ..Default::default() };
    let id = audio.play_sfx("laser", &opts).unwrap();
    let p = plays(&rec);
    assert_eq!(p[0].group.as_deref(), Some("ui"));
    assert_eq!(p[1].group, None);
    assert_eq!(p[1].at, Some(3.0));
    assert_eq!(audio.active_voices().iter().find(|v| v.instance == id).unwrap().started_at, 3.0);
}

#[test]
fn bus_volumes_and_mutes_reach_the_output() {
    let (mut audio, rec) = setup();
    audio.set_bus_volume(&Bus::Music, 0.4);
    audio.fade_bus(&Bus::Effects, 0.2, 1.5);
    audio.set_bus_volume(&Bus::Master, 0.9);
    audio.set_bus_muted(&Bus::custom("voice"), true);
    assert_eq!(rec.group_volume("music"), Some(0.4));
    assert_eq!(rec.group_volume("effects"), Some(0.2));
    assert!(rec.calls().contains(&SoundCall::SetGroupVolume { group: "effects".into(), volume: 0.2, ramp_seconds: 1.5, at: None }));
    assert_eq!(rec.master_volume(), Some(0.9));
    assert!(rec.is_group_muted("voice"));
    audio.set_bus_muted(&Bus::Master, true);
    assert_eq!(rec.master_volume(), Some(0.0));
    audio.set_bus_muted(&Bus::Master, false);
    assert_eq!(rec.master_volume(), Some(0.9));
    assert!(audio.is_bus_muted(&Bus::custom("voice")));
    assert_eq!(audio.bus_volume(&Bus::Music), 0.4);
    assert!((audio.heard_gain(&Bus::Music, 1.0) - 0.36).abs() < 1e-6);
}

#[test]
fn a_mixer_set_before_the_output_is_applied_when_it_arrives() {
    let mut audio = AudioManager::default();
    audio.set_bus_volume(&Bus::Music, 0.3);
    audio.set_bus_muted(&Bus::Effects, true);
    let rec = RecordingSoundOutput::new();
    audio.set_output(SharedSoundOutput::new(rec.clone()));
    assert_eq!(rec.group_volume("music"), Some(0.3));
    assert!(rec.is_group_muted("effects"));
    assert_eq!(rec.master_volume(), Some(1.0));
    assert!(audio.output().is_some());
    audio.clear_output();
    assert!(audio.output().is_none());
    assert!(format!("{audio:?}").contains("AudioManager"));
}

#[test]
fn the_state_round_trips_through_the_public_api() {
    let (mut audio, _) = setup();
    audio.register_sound_with("ui", SoundEffect::new("laser.ogg").on_bus(Bus::custom("ui")).with_max_copies(3)).unwrap();
    audio.set_max_voices(12);
    audio.cull_policy = CullPolicy::CullLowestPriority;
    audio.set_bus_volume(&Bus::Music, 0.25);
    audio.set_bus_muted(&Bus::custom("ui"), true);

    let mut fresh = AudioManager::default();
    for key in audio.sound_keys() {
        fresh.register_sound_with(&key, audio.sound(&key).unwrap().clone()).unwrap();
    }
    fresh.set_max_voices(audio.max_voices());
    fresh.cull_policy = audio.cull_policy;
    fresh.set_mixer(audio.mixer().clone());

    assert_eq!(fresh.sound_keys(), audio.sound_keys());
    for key in audio.sound_keys() {
        assert_eq!(fresh.sound(&key), audio.sound(&key));
    }
    assert_eq!(fresh.max_voices(), 12);
    assert_eq!(fresh.cull_policy, audio.cull_policy);
    assert_eq!(fresh.mixer(), audio.mixer());
    fresh.set_max_voices(0);
    assert_eq!(fresh.max_voices(), 1);
}

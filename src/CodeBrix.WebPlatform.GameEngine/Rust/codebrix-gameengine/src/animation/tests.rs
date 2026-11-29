use super::*;
use crate::handle::Handle;

fn f(x: u32) -> FrameRef {
    FrameRef { tilesheet: Handle::from_parts(0, 0), region: 0, x, y: 0 }
}

fn seq(n: u32, cycle_type: CycleType) -> FrameSequence {
    FrameSequence::from_frames((0..n).map(f), cycle_type)
}

fn frames_over(animator: &mut Animator, steps: usize, dt: f64) -> Vec<u32> {
    let lib = CycleLibrary::new();
    let mut out = vec![animator.current_frame().map_or(99, |fr| fr.x)];
    for _ in 0..steps {
        animator.advance(dt, &lib);
        out.push(animator.current_frame().map_or(99, |fr| fr.x));
    }
    out
}

#[test]
fn repeating_loops_at_the_throttle() {
    let mut a = Animator::with_cycle(Cycle::new(seq(3, CycleType::Repeating), 0.5, "walk"));
    assert!(a.start_animation());
    assert_eq!(frames_over(&mut a, 7, 0.25), vec![0, 0, 1, 1, 2, 2, 0, 0]);
    assert!(a.is_running());
}

#[test]
fn ping_pong_turns_at_both_ends() {
    let mut a = Animator::with_cycle(Cycle::new(seq(4, CycleType::PingPong), 1.0, "p"));
    a.start_animation();
    assert_eq!(frames_over(&mut a, 9, 1.0), vec![0, 1, 2, 3, 2, 1, 0, 1, 2, 3]);
    let mut two = Animator::with_cycle(Cycle::new(seq(2, CycleType::PingPong), 1.0, "p2"));
    two.start_animation();
    assert_eq!(frames_over(&mut two, 4, 1.0), vec![0, 1, 0, 1, 0]);
    let mut one = Animator::with_cycle(Cycle::new(seq(1, CycleType::PingPong), 1.0, "p1"));
    one.start_animation();
    assert_eq!(frames_over(&mut one, 3, 1.0), vec![0, 0, 0, 0]);
}

#[test]
fn simple_ends_when_its_last_frame_shows() {
    let mut cycle = Cycle::new(seq(3, CycleType::Simple), 0.1, "once");
    cycle.hide_tile_on_cycle_end = true;
    assert!((cycle.total_cycle_time() - 0.2).abs() < 1e-12);
    let mut a = Animator::with_cycle(cycle);
    a.start_animation();
    let lib = CycleLibrary::new();
    a.advance(0.1, &lib);
    assert!(a.is_running());
    a.advance(0.1, &lib);
    assert_eq!(a.current_frame(), Some(f(2)));
    assert!(!a.is_running(), "ends the moment the last frame shows");
    assert!(a.is_hidden());
    let events = a.take_events();
    assert_eq!(events[0], AnimatorEvent::Started);
    assert!(events.contains(&AnimatorEvent::CycleEnded { key: "once".into() }));
    assert!(events.contains(&AnimatorEvent::Hidden));
    assert_eq!(events.last(), Some(&AnimatorEvent::Stopped));
    assert!(!a.advance(1.0, &lib), "a stopped animator does nothing");
    // Starting again shows it again.
    a.start_animation();
    assert!(!a.is_hidden());
    assert_eq!(a.current_frame(), Some(f(0)));
}

#[test]
fn a_one_frame_simple_cycle_ends_at_the_first_advance() {
    let mut a = Animator::with_cycle(Cycle::new(seq(1, CycleType::Simple), 0.1, "one"));
    a.start_animation();
    a.advance(0.01, &CycleLibrary::new());
    assert!(!a.is_running());
}

#[test]
fn chaining_after_the_last_frame_has_shown() {
    let mut lib = CycleLibrary::new();
    lib.register(Cycle::new(seq(2, CycleType::Repeating), 1.0, "idle"));
    let mut attack = Cycle::new(FrameSequence::from_frames([f(5), f(6)], CycleType::Simple), 1.0, "attack");
    attack.next_cycle = NextCycle::Key("idle".into());
    let mut a = Animator::with_cycle(attack);
    a.start_animation();
    a.advance(1.0, &lib);
    assert_eq!(a.current_frame(), Some(f(6)));
    assert!(a.is_running(), "a next cycle follows, so the last frame shows for its time");
    a.advance(1.0, &lib);
    assert_eq!(a.current_cycle().unwrap().key, "idle");
    assert_eq!(a.current_frame(), Some(f(0)));
    let events = a.take_events();
    assert!(events.contains(&AnimatorEvent::Chained { from: "attack".into(), to: "idle".into() }));
    // A missing key ends the animation.
    let mut lost = Cycle::new(seq(1, CycleType::Simple), 1.0, "lost");
    lost.next_cycle = NextCycle::Key("nowhere".into());
    let mut b = Animator::with_cycle(lost);
    b.start_animation();
    b.advance(1.0, &lib);
    assert!(!b.is_running());
}

#[test]
fn itself_and_carried_cycles_chain() {
    let mut c = Cycle::new(seq(2, CycleType::Simple), 1.0, "again");
    c.next_cycle = NextCycle::Itself;
    let mut a = Animator::with_cycle(c);
    a.start_animation();
    assert_eq!(frames_over(&mut a, 4, 1.0), vec![0, 1, 0, 1, 0]);
    let mut d = Cycle::new(seq(1, CycleType::Simple), 1.0, "d");
    d.next_cycle = NextCycle::Cycle(Box::new(Cycle::new(FrameSequence::from_frames([f(9)], CycleType::Repeating), 1.0, "e")));
    let mut b = Animator::with_cycle(d);
    b.start_animation();
    b.advance(1.0, &CycleLibrary::new());
    assert_eq!(b.current_frame(), Some(f(9)));
}

#[test]
fn per_frame_durations_and_total_time() {
    let mut s = seq(4, CycleType::Repeating);
    s.set_duration_seconds(3, Some(0.5)).unwrap();
    assert!(s.has_frame_durations());
    assert!(s.set_duration_seconds(3, Some(0.0)).is_err());
    assert!(s.set_duration_seconds(3, Some(f64::NAN)).is_err());
    assert!(s.set_duration_seconds(9, Some(1.0)).is_err());
    let mut c = Cycle::new(s.clone(), 0.125, "c");
    assert_eq!(c.total_cycle_time(), 0.875);
    c.sequence.cycle_type = CycleType::Simple;
    assert_eq!(c.total_cycle_time(), 0.375);
    c.sequence.cycle_type = CycleType::PingPong;
    // ends once (0.125 + 0.5), middles twice (4 * 0.125)
    assert_eq!(c.total_cycle_time(), 1.125);
    c.sequence.cycle_type = CycleType::Repeating;
    let mut a = Animator::with_cycle(c);
    a.start_animation();
    let lib = CycleLibrary::new();
    a.advance(0.375, &lib);
    assert_eq!(a.frame_index(), 3);
    assert_eq!(a.current_frame_duration_seconds(), Some(0.5));
    a.advance(0.25, &lib);
    assert_eq!(a.frame_index(), 3);
    a.advance(0.25, &lib);
    assert_eq!(a.frame_index(), 0);
    s.remove_frame(0);
    assert_eq!(s.get_duration_seconds(2), Some(0.5), "durations stay on their frames");
    s.clear_frame_durations();
    assert!(!s.has_frame_durations());
    assert_eq!(Cycle::new(FrameSequence::new(), 1.0, "e").total_cycle_time(), 0.0);
}

#[test]
fn a_throttle_of_zero_or_below_stops() {
    for throttle in [0.0, -1.0, f64::NAN] {
        let mut a = Animator::with_cycle(Cycle::new(seq(3, CycleType::Repeating), throttle, "z"));
        assert!(a.start_animation());
        assert!(!a.is_running(), "throttle {throttle}");
        assert_eq!(a.take_events(), vec![AnimatorEvent::Started, AnimatorEvent::Stopped]);
    }
    let mut a = Animator::new();
    assert!(!a.start_animation(), "no cycle");
    let mut empty = Animator::with_cycle(Cycle::new(FrameSequence::new(), 1.0, "e"));
    assert!(!empty.start_animation(), "no frames");
    assert_eq!(empty.current_frame(), None);
    assert_eq!(empty.current_frame_duration_seconds(), None);
}

#[test]
fn bad_deltas_do_nothing_and_huge_ones_are_bounded() {
    let mut a = Animator::with_cycle(Cycle::new(seq(2, CycleType::Repeating), 1e-9, "fast"));
    a.start_animation();
    let lib = CycleLibrary::new();
    for d in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(!a.advance(d, &lib));
    }
    a.advance(10.0, &lib);
    assert_eq!(a.elapsed_in_frame(), 0.0, "the guard drops the backlog");
    assert!(a.is_running());
}

#[test]
fn library_hands_out_clones() {
    let mut lib = CycleLibrary::new();
    lib.register(Cycle::new(seq(2, CycleType::Repeating), 0.5, "walk"));
    lib.register(Cycle::new(seq(3, CycleType::Repeating), 0.5, "walk"));
    assert_eq!(lib.len(), 1, "a key registered again replaces");
    let mut a = Animator::new();
    assert!(a.start_animation_key(&lib, "walk"));
    a.current_cycle_mut().unwrap().throttle_seconds = 9.0;
    assert_eq!(lib.get("walk").unwrap().throttle_seconds, 0.5, "retiming the clone leaves the library alone");
    assert!(!a.start_animation_key(&lib, "run"));
    assert!(!a.set_current_cycle_key(&lib, "run"));
    lib.get_mut("walk").unwrap().throttle_seconds = 0.25;
    assert_eq!(lib.keys(), vec!["walk".to_string()]);
    assert!(lib.contains("walk"));
    assert_eq!(lib.iter().count(), 1);
    assert!(lib.remove("walk").is_some());
    assert!(lib.is_empty());
    lib.register(Cycle::new(seq(1, CycleType::Simple), 1.0, "x"));
    lib.clear();
    assert!(lib.is_empty());
}

#[test]
fn sequence_editing() {
    let mut s = FrameSequence::new();
    s.add_frame(f(0));
    s.add_frame_with_duration(f(1), 0.2).unwrap();
    assert!(s.add_frame_with_duration(f(2), -1.0).is_err());
    s.insert_frame(0, f(7)).unwrap();
    assert!(s.insert_frame(9, f(7)).is_err());
    assert_eq!(s.frames(), &[f(7), f(0), f(1)]);
    assert_eq!(s.get_duration_seconds(2), Some(0.2));
    assert!(s.set_frame(0, f(8)));
    assert!(!s.set_frame(5, f(8)));
    assert_eq!(s.frame(0), Some(f(8)));
    assert_eq!(s.remove_frame(5), None);
    assert_eq!(s.len(), 3);
    assert!(!s.is_empty());
    for t in [CycleType::Simple, CycleType::Repeating, CycleType::PingPong] {
        assert_eq!(CycleType::from_name(t.name()), Some(t));
    }
    assert_eq!(CycleType::from_name("Loop"), None);
}

#[test]
fn manager_reports_tile_frame_changes() {
    let mut m = AnimationManager::new();
    let tile = TileRef { layer: Handle::from_parts(0, 0), column: 3, row: 4 };
    let mut a = Animator::with_cycle(Cycle::new(seq(2, CycleType::Repeating), 1.0, "water"));
    a.start_animation();
    let id = m.create_animator(a, Some(tile));
    let free = m.create_animator(Animator::with_cycle(Cycle::new(seq(2, CycleType::Repeating), 1.0, "x")), None);
    m.get_mut(free).unwrap().animator.start_animation();
    m.advance(0.5);
    assert!(m.take_tile_frame_changes().is_empty());
    m.advance(0.5);
    let changes = m.take_tile_frame_changes();
    assert_eq!(changes, vec![TileFrameChange { animator: id, tile, frame: f(1), hidden: false }]);
    let events = m.take_events();
    assert!(events.iter().any(|(i, e)| *i == free && matches!(e, AnimatorEvent::Cycled { frame_index: 1, .. })));
    assert_eq!(m.len(), 2);
    assert!(m.remove(free).is_some());
    m.clear();
    assert!(m.is_empty());
}

#[test]
fn animator_round_trips_through_the_public_api() {
    let mut c = Cycle::new(seq(4, CycleType::PingPong), 0.25, "bob");
    c.sequence.set_duration_seconds(1, Some(0.5)).unwrap();
    c.hide_tile_on_cycle_end = true;
    c.next_cycle = NextCycle::Key("rest".into());
    let mut a = Animator::with_cycle(c);
    a.start_animation();
    let lib = CycleLibrary::new();
    a.advance(0.25 + 0.5 + 0.25 + 0.1, &lib);
    a.take_events();

    let mut copy = Animator::new();
    copy.set_current_cycle(a.current_cycle().cloned());
    copy.set_frame_index(a.frame_index());
    copy.set_reversed(a.is_reversed());
    copy.set_elapsed_in_frame(a.elapsed_in_frame());
    copy.set_hidden(a.is_hidden());
    copy.set_running(a.is_running());
    assert_eq!(copy, a);
    // And both play on identically.
    a.advance(0.3, &lib);
    copy.advance(0.3, &lib);
    assert_eq!(copy.current_frame(), a.current_frame());
    copy.set_frame_index(99);
    assert_eq!(copy.frame_index(), 3, "clamped to the sequence");
    copy.set_elapsed_in_frame(-5.0);
    assert_eq!(copy.elapsed_in_frame(), 0.0);

    let mut m = AnimationManager::new();
    let id = m.create_animator(a.clone(), None);
    let mut m2 = AnimationManager::new();
    m2.cycles = m.cycles.clone();
    for (i, e) in m.iter() {
        m2.insert_at(i, e.clone());
    }
    assert_eq!(m2.get(id), m.get(id));
}

#[test]
fn many_tile_animators_changing_together_keep_one_waiting_change_each() {
    use crate::ids::TileRef;
    let mut m = AnimationManager::new();
    let f = |x| FrameRef { tilesheet: Handle::from_parts(0, 0), region: 0, x, y: 0 };
    let seq = FrameSequence::from_frames([f(0), f(1), f(2), f(3)], CycleType::Repeating);
    let cycle = Cycle::new(seq, 0.1, "water");
    let layer = Handle::from_parts(0, 0);
    for i in 0..20_000 {
        let mut a = Animator::with_cycle(cycle.clone());
        a.start_animation();
        m.create_animator(a, Some(TileRef { layer, column: i % 200, row: i / 200 }));
    }
    m.advance(0.1);
    m.advance(0.1);
    assert_eq!(m.tile_change_merges(), 40_000, "one merge per change");
    let changes = m.take_tile_frame_changes();
    assert_eq!(changes.len(), 20_000, "the second change of each animator replaced its first");
    assert!(changes.iter().all(|c| c.frame == f(2)));
}

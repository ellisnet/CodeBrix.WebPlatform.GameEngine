//! The engine's own tests: the loop, the start action, pause, page and focus handling, requests.

use super::*;
use crate::draw::DrawList;
use crate::input::gamepad::SimulatedGamepadSource;
use crate::input::gamepad_mapping::{RawButton, RawGamepadSnapshot};
use crate::input::keyboard::KeyCode;
use crate::input::PointerKind;
use crate::math::Color;

const DT: f64 = 1.0 / 60.0;

#[derive(Default)]
struct Recorder {
    log: Vec<String>,
    steps: Vec<FixedUpdateStep>,
    pause_in_step: Option<u64>,
    continue_button: bool,
}

impl Game for Recorder {
    fn on_started(&mut self, _engine: &mut Engine, action: StartAction) {
        self.log.push(format!("started {action:?}"));
    }
    fn on_fixed_update(&mut self, engine: &mut Engine, step: FixedUpdateStep) {
        self.steps.push(step);
        if self.pause_in_step == Some(step.step_number) {
            engine.pause();
        }
    }
    fn on_after_fixed_updates(&mut self, _engine: &mut Engine, steps: u32) {
        self.log.push(format!("after {steps}"));
    }
    fn on_frame(&mut self, _engine: &mut Engine, _frame: &FrameTime) {
        self.log.push("frame".into());
    }
    fn on_paused_frame(&mut self, _engine: &mut Engine, _frame: &FrameTime) {
        self.log.push("paused frame".into());
    }
    fn on_waiting_frame(&mut self, _engine: &mut Engine, _frame: &FrameTime) {
        self.log.push("waiting".into());
    }
    fn on_render(&mut self, engine: &mut Engine, _frame: &FrameTime) {
        if self.continue_button {
            let mut list = DrawList::new();
            list.rectangle(320.0, 180.0, 100.0, 40.0, Color::WHITE, Default::default());
            list.hit_region(320.0, 180.0, 100.0, 40.0, "continue");
            engine.submit(10, list.publish());
        }
    }
    fn on_paused(&mut self, _engine: &mut Engine, reasons: PauseReasons) {
        self.log.push(format!("paused {:?}", reasons.names()));
    }
    fn on_resumed(&mut self, _engine: &mut Engine) {
        self.log.push("resumed".into());
    }
    fn on_stopped(&mut self, _engine: &mut Engine) {
        self.log.push("stopped".into());
    }
    fn on_page_hidden(&mut self, _engine: &mut Engine) {
        self.log.push("hidden".into());
    }
    fn on_page_shown(&mut self, _engine: &mut Engine) {
        self.log.push("shown".into());
    }
    fn on_focus_lost(&mut self, _engine: &mut Engine) {
        self.log.push("focus lost".into());
    }
    fn on_focus_gained(&mut self, _engine: &mut Engine) {
        self.log.push("focus gained".into());
    }
    fn on_render_resized(&mut self, _engine: &mut Engine, size: Size) {
        self.log.push(format!("resized {}x{}", size.width, size.height));
    }
}

fn engine() -> Engine {
    let mut e = Engine::new(EngineConfiguration { render_resolution: RenderResolution::Fixed { width: 640, height: 360 }, ..EngineConfiguration::default() });
    e.set_canvas_size(640.0, 360.0, 1.0);
    e
}

fn run(e: &mut Engine, g: &mut Recorder, frames: u64, delta: f64) {
    for _ in 0..frames {
        let f = e.frame();
        e.run_frame(g, FrameTime::new(f.number + 1, f.time + delta, delta));
    }
}

#[test]
fn the_engine_waits_for_the_start_action_then_steps() {
    let mut e = engine();
    let mut g = Recorder::default();
    assert!(e.is_waiting_for_start());
    run(&mut e, &mut g, 3, DT);
    assert!(g.steps.is_empty(), "no steps while waiting");
    assert_eq!(g.log, ["resized 640x360", "waiting", "waiting", "waiting"], "a fixed size is told with the first frame");
    assert_eq!(e.rumble(0, 1.0, 1.0, 0.5), RumbleOutcome::NotStarted);
    let outcome = e.handle_input(InputEvent::pointer_down(1, PointerKind::Mouse, 10.0, 10.0));
    assert_eq!(outcome.started, Some(StartAction::Click));
    assert!(outcome.requests_pending);
    assert_eq!(e.take_platform_requests(), [PlatformRequest::StartAudio, PlatformRequest::StartGamepads]);
    assert!(e.is_running() && e.gamepads_started());
    g.log.clear();
    let waited = e.time();
    assert!(waited > 0.0, "the world runs on the opening screen (run_world_while_waiting)");
    run(&mut e, &mut g, 2, DT);
    assert_eq!(g.log, ["started Click", "after 1", "frame", "after 1", "frame"]);
    assert_eq!(g.steps.len(), 2);
    assert_eq!(g.steps[0].step_number, 1, "the game's steps count from 1");
    assert!((e.time() - waited - 2.0 * DT).abs() < 1e-9);
    assert_eq!(e.handle_input(InputEvent::pointer_down(1, PointerKind::Mouse, 10.0, 10.0)).started, None, "only the first action starts");
}

#[test]
fn a_key_or_a_tap_starts_too_but_escape_does_not() {
    let mut e = engine();
    assert_eq!(e.handle_input(InputEvent::key_down(KeyCode::Escape)).started, None);
    assert_eq!(e.handle_input(InputEvent::pointer_down(2, PointerKind::Touch, 5.0, 5.0)).started, None, "a touch counts at its end");
    assert_eq!(e.handle_input(InputEvent::pointer_up(2, PointerKind::Touch, 5.0, 5.0)).started, Some(StartAction::Tap));
    let mut k = engine();
    assert_eq!(k.handle_input(InputEvent::key_down(KeyCode::Enter)).started, Some(StartAction::Key));
    assert!(k.input.keyboard.is_down(KeyCode::Enter), "the start action is ordinary input too");
}

#[test]
fn a_start_hit_region_uses_the_last_frame_drawn() {
    let mut e = Engine::new(EngineConfiguration {
        render_resolution: RenderResolution::Fixed { width: 640, height: 360 },
        start_gate: StartGateOptions { hit_region: Some("continue".into()), ..StartGateOptions::default() },
        ..EngineConfiguration::default()
    });
    e.set_canvas_size(1280.0, 720.0, 1.0);
    let mut g = Recorder { continue_button: true, ..Recorder::default() };
    run(&mut e, &mut g, 1, DT);
    assert_eq!(e.handle_input(InputEvent::pointer_down(1, PointerKind::Mouse, 10.0, 10.0)).started, None);
    assert_eq!(e.handle_input(InputEvent::pointer_down(1, PointerKind::Mouse, 640.0, 360.0)).started, Some(StartAction::Click));
}

#[test]
fn start_now_and_no_waiting() {
    let mut e = engine();
    e.start_now();
    assert!(e.is_running());
    assert_eq!(e.take_events(), [EngineEvent::RenderResized(Size::new(640, 360)), EngineEvent::Started(StartAction::Programmatic)]);
    e.start_now();
    assert!(e.take_events().is_empty());
    let n = Engine::new(EngineConfiguration { wait_for_start_action: false, ..EngineConfiguration::default() });
    assert!(n.is_running() && n.gamepads_started());
}

#[test]
fn the_game_pause_freezes_steps_and_resume_replays_nothing() {
    let mut e = engine();
    e.start_now();
    let mut g = Recorder::default();
    run(&mut e, &mut g, 2, DT);
    e.pause();
    e.pause();
    assert!(e.is_paused());
    run(&mut e, &mut g, 30, DT);
    assert_eq!(g.steps.len(), 2, "no steps while paused");
    let t = e.time();
    e.resume();
    run(&mut e, &mut g, 1, 0.5);
    assert_eq!(g.steps.len(), 7, "a long frame is cut to the cap (5)");
    assert!((e.time() - t - 5.0 * DT).abs() < 1e-9);
    assert!(g.log.iter().any(|l| l == "paused [\"Game\"]"));
    assert_eq!(g.log.iter().filter(|l| *l == "paused frame").count(), 30);
    assert!(g.log.iter().any(|l| l == "resumed"));
}

#[test]
fn a_pause_inside_a_step_ends_the_frame_s_steps() {
    let mut e = engine();
    e.start_now();
    let mut g = Recorder { pause_in_step: Some(2), ..Recorder::default() };
    run(&mut e, &mut g, 1, 4.0 * DT);
    assert_eq!(g.steps.len(), 2);
    assert!(g.log.contains(&"after 2".to_string()));
    assert!(!g.log.contains(&"frame".to_string()), "no frame upkeep once paused");
    assert!(g.log.iter().any(|l| l.starts_with("paused")), "the pause reaches the game in the same frame");
}

#[test]
fn a_hidden_page_pauses_and_showing_it_resumes_only_that_pause() {
    let mut e = engine();
    e.start_now();
    let mut g = Recorder::default();
    e.handle_input(InputEvent::key_down(KeyCode::KeyW));
    e.handle_input(InputEvent::PageHidden);
    e.handle_input(InputEvent::PageHidden);
    assert!(e.is_paused() && e.is_page_hidden());
    assert!(!e.input.keyboard.is_down(KeyCode::KeyW), "held keys are released");
    e.pause();
    e.handle_input(InputEvent::PageShown);
    assert!(e.is_paused(), "the game's own pause stays");
    assert!(e.pause_reasons().contains(PauseReasons::GAME));
    e.resume();
    assert!(!e.is_paused());
    run(&mut e, &mut g, 1, 10.0);
    assert_eq!(g.log.iter().filter(|l| *l == "hidden" || *l == "shown").count(), 2);
    assert_eq!(g.steps.len(), 5, "the hidden interval is never replayed beyond the cap");
}

#[test]
fn pause_when_hidden_can_be_off_and_focus_can_pause() {
    let mut e = Engine::new(EngineConfiguration { pause_when_hidden: false, pause_when_focus_lost: true, ..EngineConfiguration::default() });
    e.start_now();
    e.handle_input(InputEvent::PageHidden);
    assert!(!e.is_paused());
    e.handle_input(InputEvent::FocusLost);
    assert!(e.is_paused() && !e.has_focus());
    e.handle_input(InputEvent::FocusGained);
    assert!(!e.is_paused() && e.has_focus());
    e.handle_input(InputEvent::FocusLost);
    let config = EngineConfiguration { pause_when_focus_lost: false, ..e.config().clone() };
    e.set_config(config);
    assert!(!e.is_paused(), "switching the option off lifts its pause");
}

#[test]
fn stop_and_start() {
    let mut e = engine();
    e.start_now();
    let mut g = Recorder::default();
    e.stop();
    e.stop();
    run(&mut e, &mut g, 3, DT);
    assert!(g.steps.is_empty());
    assert_eq!(e.state(), EngineState::Stopped);
    e.start();
    run(&mut e, &mut g, 1, DT);
    assert_eq!(g.steps.len(), 1);
    assert_eq!(g.log.iter().filter(|l| *l == "stopped").count(), 1);
}

#[test]
fn the_fixed_step_can_be_turned_off_or_changed() {
    let mut e = engine();
    e.start_now();
    e.set_fixed_update_rate(0.0);
    let mut g = Recorder::default();
    run(&mut e, &mut g, 2, 2.0);
    assert!(g.steps.is_empty());
    assert!((e.time() - 0.5).abs() < 1e-9, "variable steps are capped at 0.25 s");
    e.set_fixed_update_rate(30.0);
    run(&mut e, &mut g, 1, 1.0 / 30.0);
    assert_eq!(g.steps.len(), 1);
    assert!((g.steps[0].delta_seconds - 1.0 / 30.0).abs() < 1e-12);
    e.set_max_fixed_update_steps(2);
    run(&mut e, &mut g, 1, 1.0);
    assert_eq!(g.steps.len(), 3);
    e.step_clock_mut().set_total_steps(100);
    run(&mut e, &mut g, 1, 1.0 / 30.0);
    assert_eq!(g.steps.last().unwrap().step_number, 101);
    assert_eq!(e.step_clock().total_steps(), 101);
    e.set_time(f64::NAN);
    assert_eq!(e.time(), 0.0);
    e.set_time(12.5);
    assert_eq!(e.time(), 12.5);
}

#[test]
fn bad_frame_deltas_do_not_step() {
    let mut e = engine();
    e.start_now();
    let mut g = Recorder::default();
    e.run_frame(&mut g, FrameTime::new(1, 0.0, f64::NAN));
    e.run_frame(&mut g, FrameTime::new(2, 0.0, -1.0));
    assert!(g.steps.is_empty());
    assert_eq!(e.frame().delta, 0.0);
}

#[test]
fn render_resizes_reach_the_game() {
    let mut e = Engine::new(EngineConfiguration::default());
    let mut g = Recorder::default();
    assert_eq!(e.render_size(), None);
    assert_eq!(e.set_canvas_size(400.0, 300.0, 2.0), Some(Size::new(800, 600)));
    assert_eq!(e.set_canvas_size(500.0, 300.0, 2.0), None, "established once");
    run(&mut e, &mut g, 1, DT);
    assert_eq!(g.log[0], "resized 800x600");
    assert_eq!(e.set_render_resolution(RenderResolution::Fixed { width: 320, height: 200 }), Some(Size::new(320, 200)));
    assert_eq!(e.presentation().render_size(), Some(Size::new(320, 200)));
    let config = EngineConfiguration { render_resolution: RenderResolution::Fixed { width: 100, height: 100 }, clear_color: Color::RED, ..e.config().clone() };
    e.set_config(config);
    assert_eq!(e.render_size(), Some(Size::new(100, 100)));
    assert_eq!(e.frame_output().clear_color, Color::RED);
}

#[test]
fn draw_lists_are_submitted_and_kept_until_the_next_frame() {
    let mut e = engine();
    let mut g = Recorder { continue_button: true, ..Recorder::default() };
    run(&mut e, &mut g, 1, DT);
    assert_eq!(e.frame_output().lists.len(), 1);
    assert_eq!(e.frame_output().lists[0].z_order, 10);
    assert_eq!(e.frame_output().hit_test(320.0, 180.0).unwrap().id, "continue");
    g.continue_button = false;
    run(&mut e, &mut g, 1, DT);
    assert!(e.frame_output().lists.is_empty());
}

#[test]
fn gamepads_are_read_only_after_the_start_and_rumble_goes_through() {
    let mut e = engine();
    let mut pad = RawGamepadSnapshot::standard(0, "Pad");
    pad.buttons[0] = RawButton::digital(true);
    e.set_gamepad_source(Box::new(SimulatedGamepadSource { pads: vec![pad], rumble_supported: true, rumble_log: vec![] }));
    let mut g = Recorder::default();
    run(&mut e, &mut g, 1, DT);
    assert_eq!(e.input.gamepads.count(), 0, "no pad is read before the start action");
    e.handle_input(InputEvent::key_down(KeyCode::Space));
    run(&mut e, &mut g, 1, DT);
    assert_eq!(e.input.gamepads.count(), 1);
    assert_eq!(e.rumble(0, 0.5, 0.5, 0.2), RumbleOutcome::Accepted);
    assert_eq!(e.rumble(2, 0.5, 0.5, 0.2), RumbleOutcome::NoSuchPad);
    assert!(e.gamepad_source_mut().is_some());
    let mut bare = engine();
    bare.start_now();
    assert_eq!(bare.rumble(0, 1.0, 1.0, 1.0), RumbleOutcome::NoSuchPad);
}

#[test]
fn platform_requests_and_links() {
    let mut e = engine();
    e.request_fullscreen(true);
    e.request_pointer_lock(true);
    e.set_cursor_hidden(true);
    e.set_wake_lock(true);
    assert!(e.open_link("https://kenney.nl").is_ok());
    assert!(e.open_link("mailto:someone@example.com").is_ok());
    for bad in ["kenney.nl", "/relative", "https://", "http:///x", "javascript:alert(1)", "https://a b", "mailto:"] {
        assert!(e.open_link(bad).is_err(), "{bad}");
    }
    assert_eq!(
        e.take_platform_requests(),
        [
            PlatformRequest::SetFullscreen(true),
            PlatformRequest::SetPointerLock(true),
            PlatformRequest::SetCursorHidden(true),
            PlatformRequest::SetWakeLock(true),
            PlatformRequest::OpenLink("https://kenney.nl".into()),
            PlatformRequest::OpenLink("mailto:someone@example.com".into()),
        ]
    );
    e.input.keyboard.claim_key(KeyCode::Tab);
    e.handle_input(InputEvent::FocusGained);
    assert_eq!(e.take_platform_requests(), [PlatformRequest::KeyClaimsChanged]);
}

#[derive(Default)]
struct LinkWatcher {
    refused: Vec<String>,
}

impl Game for LinkWatcher {
    fn on_link_refused(&mut self, _engine: &mut Engine, url: &str) {
        self.refused.push(url.to_string());
    }
}

#[test]
fn a_refused_link_reaches_the_game_at_the_next_frame() {
    let mut e = engine();
    let mut g = LinkWatcher::default();
    e.report_link_refused("https://kenney.nl");
    e.report_link_refused("mailto:someone@example.com");
    assert!(g.refused.is_empty(), "nothing until a frame runs");
    e.run_frame(&mut g, FrameTime::new(1, 0.0, 0.0));
    assert_eq!(g.refused, ["https://kenney.nl", "mailto:someone@example.com"]);
    e.run_frame(&mut g, FrameTime::new(2, DT, DT));
    assert_eq!(g.refused.len(), 2, "each refusal is told once");
    for i in 0..20 {
        e.report_link_refused(&format!("https://example.org/{i}"));
    }
    e.run_frame(&mut g, FrameTime::new(3, 2.0 * DT, DT));
    assert_eq!(g.refused.len(), 2 + 16, "at most 16 wait");
    assert_eq!(g.refused.last().map(String::as_str), Some("https://example.org/19"));
    // A game that does not implement the callback is not troubled by it.
    e.report_link_refused("https://kenney.nl");
    e.run_frame(&mut NoGame, FrameTime::new(4, 3.0 * DT, DT));
}

#[derive(Default)]
struct RequestWatcher {
    refused: Vec<PageRequest>,
}

impl Game for RequestWatcher {
    fn on_page_request_refused(&mut self, _engine: &mut Engine, request: PageRequest) {
        self.refused.push(request);
    }
}

#[test]
fn a_refused_page_request_reaches_the_game_at_the_next_frame_and_between_frames() {
    let mut e = engine();
    let mut g = RequestWatcher::default();
    e.report_page_request_refused(PageRequest::Fullscreen);
    assert!(g.refused.is_empty());
    e.run_frame(&mut g, FrameTime::new(1, 0.0, 0.0));
    assert_eq!(g.refused, [PageRequest::Fullscreen]);
    e.report_page_request_refused(PageRequest::PointerLock);
    e.deliver_notices_now(&mut g);
    assert_eq!(g.refused, [PageRequest::Fullscreen, PageRequest::PointerLock]);
    for _ in 0..20 {
        e.report_page_request_refused(PageRequest::Fullscreen);
    }
    e.run_frame(&mut g, FrameTime::new(2, DT, DT));
    assert_eq!(g.refused.len(), 2 + 16, "at most 16 wait");
}

#[test]
fn held_input_is_released_without_a_pause_or_a_focus_notice() {
    let mut e = engine();
    let mut g = NoGame;
    e.start_now();
    e.handle_input(InputEvent::KeyDown { code: "ArrowRight".to_string(), key: "ArrowRight".to_string(), repeat: false, modifiers: crate::input::Modifiers::default() });
    e.run_frame(&mut g, FrameTime::new(1, 0.0, 0.0));
    let right = KeyCode::from_code("ArrowRight").unwrap();
    assert!(e.input.keyboard.is_down(right));
    let _ = e.take_events();
    e.release_held_input();
    assert!(!e.input.keyboard.is_down(right), "the key-up went to a pane: the engine lets go itself");
    e.run_frame(&mut g, FrameTime::new(2, DT, DT));
    assert!(e.is_running() && !e.is_paused(), "the game goes on");
    assert!(!e.take_events().iter().any(|ev| matches!(ev, EngineEvent::FocusLost | EngineEvent::Paused(_))));
}

/// A game that pauses its music when the page is hidden (what BrixInvaders does).
struct HidesMusic {
    hidden: u32,
}

impl Game for HidesMusic {
    fn on_page_hidden(&mut self, engine: &mut Engine) {
        self.hidden += 1;
        engine.managers.music.pause();
    }
}

#[test]
fn a_hidden_page_reaches_the_game_at_once_without_a_frame() {
    use crate::audio::{RecordingSoundOutput, SharedSoundOutput, SoundCall};
    use crate::music::{MusicTrack, MusicTransitionQuantize};
    let mut e = engine();
    let rec = RecordingSoundOutput::new();
    rec.add_stream("theme.ogg", None);
    e.managers.music.set_output(SharedSoundOutput::new(rec.clone()));
    let mut g = HidesMusic { hidden: 0 };
    e.start_now();
    e.run_frame(&mut g, FrameTime::new(1, 0.0, 0.0));
    e.managers.music.play(MusicTrack::stream("theme", "theme.ogg"), 0.0, MusicTransitionQuantize::Immediate).unwrap();
    e.run_frame(&mut g, FrameTime::new(2, DT, DT));
    let playing = rec.playing();
    assert_eq!(playing.len(), 1);
    rec.take_calls();
    // The page is hidden: the browser draws NO frame now, only the signal arrives.
    e.handle_input(InputEvent::PageHidden);
    assert_eq!(g.hidden, 0, "queued, not yet told");
    e.deliver_notices_now(&mut g);
    assert_eq!(g.hidden, 1, "told at once");
    assert!(e.managers.music.is_paused());
    assert!(rec.calls().iter().any(|c| matches!(c, SoundCall::Stop { instance, .. } if *instance == playing[0].id)), "the music's stop reached the output without a frame: {:?}", rec.calls());
    // Told once: the next frame (the page shown again) does not tell it again.
    e.handle_input(InputEvent::PageShown);
    e.run_frame(&mut g, FrameTime::new(3, 2.0 * DT, DT));
    assert_eq!(g.hidden, 1);
}

#[test]
fn a_paused_music_is_held_by_an_output_that_can_and_carries_on() {
    use crate::audio::{RecordingSoundOutput, SharedSoundOutput, SoundCall};
    use crate::music::{MusicTrack, MusicTransitionQuantize};
    let mut e = engine();
    let rec = RecordingSoundOutput::new();
    rec.add_stream("theme.ogg", None);
    rec.set_pausable(true);
    e.managers.music.set_output(SharedSoundOutput::new(rec.clone()));
    let mut g = NoGame;
    e.start_now();
    e.managers.music.play(MusicTrack::stream("theme", "theme.ogg"), 0.0, MusicTransitionQuantize::Immediate).unwrap();
    e.run_frame(&mut g, FrameTime::new(1, 0.0, 0.0));
    rec.advance(3.0);
    let id = rec.playing()[0].id;
    assert!(e.managers.music.pause());
    assert!(rec.is_paused(id) && e.managers.music.is_paused());
    rec.advance(10.0);
    assert!(e.managers.music.resume());
    assert!(!rec.is_paused(id));
    let calls = rec.calls();
    assert!(calls.contains(&SoundCall::Pause { instance: id }) && calls.contains(&SoundCall::Resume { instance: id }));
    assert_eq!(calls.iter().filter(|c| matches!(c, SoundCall::PlayStream { .. })).count(), 1, "the stream is NOT opened again: {calls:?}");
    assert!(!calls.iter().any(|c| matches!(c, SoundCall::Stop { .. })));
    assert!((e.managers.music.position().unwrap() - 3.0).abs() < 1e-9, "it carries on from where it was held");
    // A seek while paused lets the held stream go: the resume plays anew from the new place.
    assert!(e.managers.music.pause());
    assert!(e.managers.music.seek(7.0));
    assert!(rec.calls().iter().any(|c| matches!(c, SoundCall::Stop { instance, .. } if *instance == id)));
    assert!(e.managers.music.resume());
    assert_eq!(rec.calls().iter().filter(|c| matches!(c, SoundCall::PlayStream { .. })).count(), 2);
    // An output that cannot hold (the default) stops and plays anew, as before.
    rec.set_pausable(false);
    let before = rec.calls().iter().filter(|c| matches!(c, SoundCall::PlayStream { .. })).count();
    assert!(e.managers.music.pause() && e.managers.music.resume());
    assert_eq!(rec.calls().iter().filter(|c| matches!(c, SoundCall::PlayStream { .. })).count(), before + 1);
}

#[test]
fn frames_per_second_is_measured() {
    let mut e = engine();
    let mut g = NoGame;
    for i in 0..121 {
        e.run_frame(&mut g, FrameTime::new(i + 1, i as f64 * DT, DT));
    }
    assert!((e.frames_per_second() - 60.0).abs() < 1.5, "{}", e.frames_per_second());
}

#[test]
fn on_screen_controls_are_drawn_when_touch_was_last_used() {
    use crate::input::gamepad::GamepadButton;
    use crate::input::virtual_controls::{VirtualButton, VirtualOutput};
    use crate::math::Vector2;
    let mut e = engine();
    e.input.virtual_controls.add_button(VirtualButton::new("fire", Vector2::new(600.0, 300.0), 30.0, VirtualOutput::Button(GamepadButton::A)));
    let mut g = NoGame;
    e.run_frame(&mut g, FrameTime::new(1, 0.0, 0.0));
    assert!(e.frame_output().lists.is_empty(), "hidden while the keyboard and mouse were last used");
    e.handle_input(InputEvent::pointer_down(4, PointerKind::Touch, 10.0, 10.0));
    e.run_frame(&mut g, FrameTime::new(2, DT, DT));
    assert_eq!(e.frame_output().lists.len(), 1);
    assert_eq!(e.frame_output().lists[0].z_order, VIRTUAL_CONTROLS_Z_ORDER);
}

// ---- the input latch: per-frame lists seen once by the fixed steps at any display rate --------

mod latch {
    use super::*;
    use crate::input::gestures::GestureEvent;
    use crate::input::keyboard::KeyAction;

    #[derive(Default)]
    struct Counter {
        step_taps: u32,
        frame_taps: u32,
        step_keys: u32,
        frame_keys: u32,
        step_wheel: f32,
        paused_keys: u32,
    }

    impl Game for Counter {
        fn on_fixed_update(&mut self, e: &mut Engine, _s: FixedUpdateStep) {
            self.step_taps += e.input.gestures().iter().filter(|g| matches!(g, GestureEvent::Tap(_))).count() as u32;
            self.step_keys += e.input.keyboard.key_events().iter().filter(|k| k.action == KeyAction::Pressed).count() as u32;
            self.step_wheel += e.input.mouse.wheel_this_frame().y;
        }
        fn on_frame(&mut self, e: &mut Engine, _f: &FrameTime) {
            self.frame_taps += e.input.gestures().iter().filter(|g| matches!(g, GestureEvent::Tap(_))).count() as u32;
            self.frame_keys += e.input.keyboard.key_events().iter().filter(|k| k.action == KeyAction::Pressed).count() as u32;
        }
        fn on_paused_frame(&mut self, e: &mut Engine, _f: &FrameTime) {
            let escape = e.input.keyboard.was_pressed_this_frame(KeyCode::Escape);
            self.paused_keys += escape as u32;
            if escape {
                e.resume();
            }
        }
    }

    fn running(display_hz: f64) -> Engine {
        let c = EngineConfiguration { wait_for_start_action: false, render_resolution: RenderResolution::Fixed { width: 100, height: 100 }, ..EngineConfiguration::default() };
        let mut e = Engine::new(c);
        e.set_canvas_size(100.0, 100.0, 1.0);
        let _ = display_hz;
        e
    }

    fn drive(display_hz: f64) -> Counter {
        let mut e = running(display_hz);
        let mut g = Counter::default();
        let mut n = 1u64;
        for _ in 0..20 {
            for _ in 0..3 {
                e.run_frame(&mut g, FrameTime::new(n, n as f64 / display_hz, 1.0 / display_hz));
                n += 1;
            }
            e.handle_input(InputEvent::pointer_down(1, PointerKind::Touch, 50.0, 50.0));
            e.handle_input(InputEvent::pointer_up(1, PointerKind::Touch, 50.0, 50.0));
            e.handle_input(InputEvent::key_down(KeyCode::Space));
            e.handle_input(InputEvent::key_up(KeyCode::Space));
            e.handle_input(InputEvent::Wheel { delta_x: 0.0, delta_y: 1.0 });
        }
        for _ in 0..3 {
            e.run_frame(&mut g, FrameTime::new(n, n as f64 / display_hz, 1.0 / display_hz));
            n += 1;
        }
        g
    }

    #[test]
    fn taps_keys_and_the_wheel_reach_exactly_one_fixed_step_at_120_hz() {
        let g = drive(120.0);
        assert_eq!((g.step_taps, g.step_keys, g.step_wheel), (20, 20, 20.0), "fast display: steps saw {} taps, {} keys", g.step_taps, g.step_keys);
        assert_eq!((g.frame_taps, g.frame_keys), (20, 20), "and on_frame sees each once");
    }

    #[test]
    fn taps_keys_and_the_wheel_reach_exactly_one_fixed_step_at_30_hz() {
        let g = drive(30.0);
        assert_eq!((g.step_taps, g.step_keys, g.step_wheel), (20, 20, 20.0), "slow display: steps saw {} taps, {} keys", g.step_taps, g.step_keys);
        assert_eq!((g.frame_taps, g.frame_keys), (20, 20));
    }

    #[test]
    fn taps_keys_and_the_wheel_reach_exactly_one_fixed_step_at_144_hz_and_45_hz() {
        for hz in [144.0, 45.0, 59.94] {
            let g = drive(hz);
            assert_eq!((g.step_taps, g.step_keys, g.step_wheel), (20, 20, 20.0), "{hz} Hz");
        }
    }

    #[test]
    fn the_key_that_lifts_a_pause_is_not_seen_by_the_first_step_after_it() {
        let mut e = running(60.0);
        let mut g = Counter::default();
        e.run_frame(&mut g, FrameTime::new(1, 0.0, DT));
        e.pause();
        e.run_frame(&mut g, FrameTime::new(2, DT, DT));
        e.handle_input(InputEvent::key_down(KeyCode::Escape));
        e.run_frame(&mut g, FrameTime::new(3, 2.0 * DT, DT));
        assert_eq!(g.paused_keys, 1, "the pause menu saw the key");
        assert!(!e.is_paused());
        let before = g.step_keys;
        e.run_frame(&mut g, FrameTime::new(4, 3.0 * DT, DT));
        e.run_frame(&mut g, FrameTime::new(5, 4.0 * DT, DT));
        assert_eq!(g.step_keys, before, "the first steps after the pause do not see the Escape again");
    }

    #[test]
    fn the_key_events_inside_a_step_and_outside_differ_only_by_the_latch() {
        let mut e = running(60.0);
        let mut g = NoGame;
        e.handle_input(InputEvent::key_down(KeyCode::KeyA));
        assert_eq!(e.input.keyboard.key_events().len(), 1, "outside a frame: the frame view");
        e.input.begin_step();
        assert_eq!(e.input.keyboard.key_events().len(), 1);
        e.input.end_step();
        e.input.begin_step();
        assert!(e.input.keyboard.key_events().is_empty(), "a second step does not see it");
        e.input.end_step();
        e.run_frame(&mut g, FrameTime::new(1, 0.0, DT));
        assert!(e.input.keyboard.key_events().is_empty());
    }
}

// ---- music and sound keep going while paused ---------------------------------------------------

#[test]
fn a_pause_menu_duck_reaches_the_music_while_paused() {
    use crate::audio::{RecordingSoundOutput, SharedSoundOutput};
    use crate::music::{MusicTrack, MusicTransitionQuantize};
    let rec = RecordingSoundOutput::new();
    rec.add_stream("title.ogg", None);
    let config = EngineConfiguration { wait_for_start_action: false, ..EngineConfiguration::default() };
    let mut engine = Engine::new(config);
    engine.managers.music.set_output(SharedSoundOutput::new(rec.clone()));
    engine.managers.music.play(MusicTrack::stream("title", "title.ogg"), 0.0, MusicTransitionQuantize::Immediate).unwrap();
    let mut g = NoGame;
    for n in 1..10 {
        engine.run_frame(&mut g, FrameTime::new(n, n as f64 / 60.0, 1.0 / 60.0));
    }
    let clock_before = engine.managers.music.clock();
    engine.pause();
    let duck = engine.managers.music.push_duck(0.3, 0.0, 0.5);
    for n in 10..120 {
        engine.run_frame(&mut g, FrameTime::new(n, n as f64 / 60.0, 1.0 / 60.0));
    }
    let v = rec.playing()[0].volume;
    assert!(v < 0.5, "music volume during the pause menu is {v} (the duck never reached it)");
    assert!(engine.managers.music.clock() > clock_before + 1.0, "the director's clock runs while paused");
    let time = engine.time();
    engine.managers.music.release_duck(duck);
    for n in 120..200 {
        engine.run_frame(&mut g, FrameTime::new(n, n as f64 / 60.0, 1.0 / 60.0));
    }
    assert!(rec.playing()[0].volume > 0.9, "the duck's release is heard while still paused");
    assert_eq!(engine.time(), time, "the game's time stands still");
}

#[test]
fn a_timer_does_not_run_while_paused() {
    use crate::timers::{TimerCycles, TimerType};
    let config = EngineConfiguration { wait_for_start_action: false, ..EngineConfiguration::default() };
    let mut e = Engine::new(config);
    e.managers.timers.add(Some("t"), TimerType::PostCycle, TimerCycles::Repeating, 0.1).unwrap();
    e.pause();
    let mut g = NoGame;
    for n in 1..60 {
        e.run_frame(&mut g, FrameTime::new(n, n as f64 * DT, DT));
    }
    assert!(e.managers.timers.take_ticks().is_empty(), "engine timers freeze with the game");
}

// ---- the world while waiting for the start action ----------------------------------------------

#[test]
fn the_world_runs_on_the_opening_screen_but_not_the_game() {
    use crate::timers::{TimerCycles, TimerType};
    let mut e = engine();
    e.managers.timers.add(Some("blink"), TimerType::PreCycle, TimerCycles::Repeating, 0.1).unwrap();
    let mut g = Recorder::default();
    run(&mut e, &mut g, 30, DT);
    assert!(e.is_waiting_for_start());
    assert!(!e.managers.timers.take_ticks().is_empty(), "timers (and the rest of the world) run while waiting");
    assert!(g.steps.is_empty() && !g.log.iter().any(|l| l == "frame"), "the game's own step and frame callbacks wait for the start");
    assert!(!e.gamepads_started());
}

#[test]
fn a_game_can_freeze_the_world_until_the_start() {
    use crate::timers::{TimerCycles, TimerType};
    let mut e = Engine::new(EngineConfiguration {
        render_resolution: RenderResolution::Fixed { width: 640, height: 360 },
        run_world_while_waiting: false,
        ..EngineConfiguration::default()
    });
    e.managers.timers.add(Some("blink"), TimerType::PreCycle, TimerCycles::Repeating, 0.1).unwrap();
    let mut g = Recorder::default();
    run(&mut e, &mut g, 30, DT);
    assert!(e.managers.timers.take_ticks().is_empty());
    assert_eq!(e.time(), 0.0);
}

// ---- the configuration changed at an awkward moment --------------------------------------------

#[test]
fn turning_the_start_gate_off_while_waiting_starts_the_engine() {
    let mut e = Engine::new(EngineConfiguration::default());
    let mut c = e.config().clone();
    c.wait_for_start_action = false;
    e.set_config(c);
    assert_eq!(e.state(), EngineState::Running);
    assert!(e.gamepads_started());
    assert_eq!(e.take_platform_requests(), [PlatformRequest::StartAudio, PlatformRequest::StartGamepads]);
}

#[test]
fn pause_options_switched_on_while_hidden_or_unfocused_pause_at_once() {
    let c = EngineConfiguration { wait_for_start_action: false, pause_when_hidden: false, ..EngineConfiguration::default() };
    let mut e = Engine::new(c);
    e.handle_input(InputEvent::PageHidden);
    e.handle_input(InputEvent::FocusLost);
    assert!(!e.is_paused());
    let mut c = e.config().clone();
    c.pause_when_hidden = true;
    c.pause_when_focus_lost = true;
    e.set_config(c);
    assert!(e.pause_reasons().contains(PauseReasons::PAGE_HIDDEN), "hidden page, pause_when_hidden on, not paused");
    assert!(e.pause_reasons().contains(PauseReasons::FOCUS_LOST));
    e.handle_input(InputEvent::PageShown);
    e.handle_input(InputEvent::FocusGained);
    assert!(!e.is_paused());
}

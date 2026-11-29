//! [`SharedSoundOutput`]: ONE sound output shared by the sound facade and the music director.
//!
//! The engine calls the per-frame upkeep of both (`audio::frame_step`, `music::frame_step`)
//! without an output, so each manager HOLDS the output it plays through. The browser bridge makes
//! one output over the audio crate's `AudioEngine` and hands the same shared handle to both
//! managers (`AudioManager::set_output`, `MusicManager::set_output`); a test hands them a
//! [`super::RecordingSoundOutput`].
//!
//! The handle is an `Rc<RefCell<..>>`: one main thread, no locks. Nothing in the engine borrows
//! it twice at once (an output never calls back into a manager).

use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;

use super::output::{SoundOutput, SoundPlayRequest};
use crate::ids::SoundInstanceId;

/// A sound output shared between the engine's sound facade and music director (cheap to clone:
/// every clone is the same output).
#[derive(Clone)]
pub struct SharedSoundOutput(Rc<RefCell<Box<dyn SoundOutput>>>);

impl SharedSoundOutput {
    /// Shares an output.
    pub fn new(output: impl SoundOutput + 'static) -> SharedSoundOutput {
        SharedSoundOutput(Rc::new(RefCell::new(Box::new(output))))
    }

    /// Shares an output that is already boxed.
    pub fn from_box(output: Box<dyn SoundOutput>) -> SharedSoundOutput {
        SharedSoundOutput(Rc::new(RefCell::new(output)))
    }

    /// Runs `f` with the output.
    pub fn with<R>(&self, f: impl FnOnce(&mut dyn SoundOutput) -> R) -> R {
        let mut output = self.0.borrow_mut();
        f(output.as_mut())
    }

    /// Whether two handles are the same output.
    pub fn same_as(&self, other: &SharedSoundOutput) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl fmt::Debug for SharedSoundOutput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "SharedSoundOutput")
    }
}

impl SoundOutput for SharedSoundOutput {
    fn now(&self) -> f64 {
        self.0.borrow().now()
    }

    fn is_started(&self) -> bool {
        self.0.borrow().is_started()
    }

    fn play(&mut self, sound: &str, request: &SoundPlayRequest) -> Option<SoundInstanceId> {
        self.0.borrow_mut().play(sound, request)
    }

    fn play_stream(&mut self, stream: &str, request: &SoundPlayRequest) -> Option<SoundInstanceId> {
        self.0.borrow_mut().play_stream(stream, request)
    }

    fn stop(&mut self, instance: SoundInstanceId, at: Option<f64>, fade_seconds: f64) {
        self.0.borrow_mut().stop(instance, at, fade_seconds)
    }

    fn is_playing(&self, instance: SoundInstanceId) -> bool {
        self.0.borrow().is_playing(instance)
    }

    fn position(&self, instance: SoundInstanceId) -> Option<f64> {
        self.0.borrow().position(instance)
    }

    fn set_volume(&mut self, instance: SoundInstanceId, volume: f32, ramp_seconds: f64, at: Option<f64>) {
        self.0.borrow_mut().set_volume(instance, volume, ramp_seconds, at)
    }

    fn set_group_volume(&mut self, group: &str, volume: f32, ramp_seconds: f64, at: Option<f64>) {
        self.0.borrow_mut().set_group_volume(group, volume, ramp_seconds, at)
    }

    fn set_group_muted(&mut self, group: &str, muted: bool) {
        self.0.borrow_mut().set_group_muted(group, muted)
    }

    fn pause_instance(&mut self, instance: SoundInstanceId) -> bool {
        self.with(|o| o.pause_instance(instance))
    }

    fn resume_instance(&mut self, instance: SoundInstanceId) -> bool {
        self.with(|o| o.resume_instance(instance))
    }

    fn set_master_volume(&mut self, volume: f32, ramp_seconds: f64) {
        self.0.borrow_mut().set_master_volume(volume, ramp_seconds)
    }
}

#[cfg(test)]
mod tests {
    use super::super::RecordingSoundOutput;
    use super::*;

    #[test]
    fn clones_are_one_output() {
        let rec = RecordingSoundOutput::new();
        rec.add_sound("beep", Some(1.0));
        let a = SharedSoundOutput::new(rec.clone());
        let mut b = a.clone();
        assert!(a.same_as(&b));
        assert!(!a.same_as(&SharedSoundOutput::new(RecordingSoundOutput::new())));
        let id = b.play("beep", &SoundPlayRequest::default()).unwrap();
        assert!(a.is_playing(id));
        assert_eq!(a.with(|o| o.position(id)), Some(0.0));
        rec.set_now(0.25);
        assert_eq!(a.now(), 0.25);
        assert_eq!(rec.calls().len(), 1);
        assert_eq!(format!("{a:?}"), "SharedSoundOutput");
    }
}

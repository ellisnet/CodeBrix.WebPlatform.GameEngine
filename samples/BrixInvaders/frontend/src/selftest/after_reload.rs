//! The self-test's second part, after the page was reloaded: what the first part stored in local storage must come
//! back into the game - the high score it entered and the settings it changed - and the reloaded game must wait at
//! its start splash again.

use brixinvaders_rules::{Difficulty, GamepadProfile, InputDevice};
use codebrix_gameengine::browser::GameHost;

use super::{audio, game, verdict, wait_for, Report};
use crate::storage::LocalStorage;

/// Runs the second part.
pub async fn run(report: &mut Report, host: GameHost, score: i64) {
    wait_for(10.0, || host.stats().frames > 30).await;
    {
        let table = game(&host, |g, _| g.session().high_scores().entries_for(Difficulty::Legend).iter().map(|e| (e.name().to_string(), e.score())).collect::<Vec<_>>()).unwrap_or_default();
        report.check(
            "storage after a reload: the high score is read back from local storage",
            verdict(score > 0 && table.iter().any(|e| e.0 == "BAA" && e.1 == score), format!("the score entered {score}; the Legend table the reloaded game read {table:?}")),
        );
    }
    {
        let settings = game(&host, |g, _| {
            let s = g.session().settings();
            (s.gamepad_profile(), s.difficulty(), s.last_input_device(), s.last_name().to_string())
        });
        report.check(
            "storage after a reload: the settings are read back from local storage",
            verdict(
                settings == Some((GamepadProfile::Shoulder, Difficulty::Legend, InputDevice::Touch, "BAA".to_string())),
                format!("(profile, difficulty, last device, last name) = {settings:?}; the game's keys {:?}", LocalStorage::game_keys()),
            ),
        );
    }
    {
        let waiting = host.with_engine(|e| (e.is_waiting_for_start(), e.gamepads_started())).unwrap_or_default();
        let audio_on = audio(&host).map(|a| a.audio_started()).unwrap_or(true);
        let stats = host.stats();
        report.check(
            "reload: the reloaded game waits at its start splash again",
            verdict(waiting.0 && !waiting.1 && !audio_on && stats.last_render.items > 5, format!("waiting {}, gamepads read {}, audio started {audio_on}, last frame {} items", waiting.0, waiting.1, stats.last_render.items)),
        );
    }
}

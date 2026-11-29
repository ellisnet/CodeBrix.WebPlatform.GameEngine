//! WHICH TRACK PLAYS WHEN - the one table to change. The ten pre-rendered tracks are in the
//! asset manifest ([`crate::assets::manifest::MUSIC`]); this maps the title, the five sector
//! designs and the boss onto them. Sectors 6-10, 11-15, ... repeat designs 1-5 (as the desktop
//! game's music does). Every track loops whole.
//!
//! The first mapping follows the proposal written when the tracks were rendered (from the
//! desktop design's moods and tempi, matched on the files' own data - mode, metre, tempo, form,
//! loudness - not by listening). Change the names below to re-map; a test checks that every name
//! is a manifest track.

use brixinvaders_rules::sector_rules;

/// The title (and the menus around it): "calm and spacious".
pub const TITLE_TRACK: &str = "music:safe-beyond-the-searchlights";

/// The tracks of sector designs 1..5, in order: Outer Picket ("steady and bright"), Raider Lanes
/// ("restless and swooping"), Aegis Belt ("wide and eerie"), Missile Reach ("tense and minor"),
/// Mothership Gate ("grand and driving").
pub const SECTOR_TRACKS: [&str; 5] = [
    "music:running-toward-the-light",
    "music:the-rope-reaches-the-window",
    "music:out-of-the-flood",
    "music:across-the-collapsing-bridge",
    "music:a-way-through-the-smoke",
];

/// Every boss fight.
pub const BOSS_TRACK: &str = "music:a-signal-from-the-helicopter";

/// The length of every track in seconds (they are all written to ten minutes), used for the
/// position before the stream reports one.
pub const TRACK_SECONDS: f64 = 600.0;

/// The track of a sector (by its design).
pub fn sector_track(sector: i32) -> &'static str {
    SECTOR_TRACKS[(sector_rules::design_of(sector.max(1)) - 1) as usize]
}

/// The track of a sector's boss.
pub fn boss_track(_sector: i32) -> &'static str {
    BOSS_TRACK
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assets::manifest;

    #[test]
    fn every_mapped_track_is_a_manifest_track() {
        for name in SECTOR_TRACKS.iter().chain([&TITLE_TRACK, &BOSS_TRACK]) {
            assert!(manifest::MUSIC.iter().any(|m| m.key == *name), "{name} is not in the manifest");
        }
    }

    #[test]
    fn sectors_past_the_fifth_repeat_the_designs_and_neighbours_differ() {
        assert_eq!(sector_track(1), SECTOR_TRACKS[0]);
        assert_eq!(sector_track(6), SECTOR_TRACKS[0]);
        assert_eq!(sector_track(10), SECTOR_TRACKS[4]);
        for sector in 1..15 {
            assert_ne!(sector_track(sector), sector_track(sector + 1));
            assert_ne!(sector_track(sector), TITLE_TRACK);
        }
        assert_eq!(boss_track(3), BOSS_TRACK);
    }
}

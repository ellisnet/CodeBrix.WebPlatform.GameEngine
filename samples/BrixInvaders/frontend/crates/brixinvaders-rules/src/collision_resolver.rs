//! Axis-aligned rectangle collision tests in world units.

use crate::hit_box::HitBox;
use crate::playfield;

/// True when two boxes overlap with a positive area (touching edges do not count).
pub fn overlaps(a: HitBox, b: HitBox) -> bool {
    a.intersects(b)
}

/// True when a box is entirely inside the playfield.
pub fn is_inside_playfield(hit_box: HitBox) -> bool {
    hit_box.is_inside(playfield::bounds())
}

/// The index of the first target (in slice order) that overlaps the probe, or `None`. The
/// simulation relies on slice order so that the result is deterministic.
pub fn first_overlap(probe: HitBox, targets: &[HitBox]) -> Option<usize> {
    targets.iter().position(|target| probe.intersects(*target))
}

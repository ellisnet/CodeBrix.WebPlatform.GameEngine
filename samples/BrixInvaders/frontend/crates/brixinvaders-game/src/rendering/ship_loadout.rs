//! The visible upgrades of the player's ship: which Kenney parts sit on which spot of each of the
//! three hull shapes while a capability power-up is active (design section 8, "Visible
//! upgrades"). Pure tables - the playfield painter draws them. The spread shot, rapid fire,
//! piercing laser and speed boost change the ship; the shield already shows as its bubble, and
//! the extra life and the bomb are not capabilities.

use brixinvaders_rules::{PowerUpKind, PowerUpSystem};

use crate::assets::keys::{ship_upgrade_parts, ship_upgrades, EXTENSION_ATLAS, MAIN_ATLAS};
use crate::assets::loading::{frame_key, split_frame_key};

/// The height of every player hull frame, in art pixels.
pub const HULL_ART_HEIGHT: f64 = 75.0;

/// Seconds before a timed power-up runs out when its parts start to blink.
pub const EXPIRY_BLINK_SECONDS: f64 = 2.0;

/// The art widths of the three hull frames.
pub const HULL_ART_WIDTHS: [f64; 3] = [99.0, 112.0, 98.0];

/// The player's ship draw box width (its hit box is 64 x 48).
pub const PLAYER_DRAW_WIDTH: f64 = 76.0;

/// The player's ship draw box height.
pub const PLAYER_DRAW_HEIGHT: f64 = 58.0;

/// Where a part is drawn relative to the hull.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ShipPartLayer {
    /// Under the hull (engines, flames, the nose cannon that pokes out from under the nose).
    UnderHull = 0,
    /// Over the hull and its damage overlay (wing pods, emitter barrels).
    OverHull = 1,
}

/// How a part moves while it is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ShipPartEffect {
    /// A still picture.
    None,
    /// Cycles through its frames (engine flames).
    Flicker,
    /// Its opacity pulses (the emitter glow).
    Pulse,
}

/// One upgrade part. Positions and sizes are in HULL ART pixels (the ship frame's own pixels,
/// centre = 0, 0, y down); the painter scales them with the hull by [`hull_scale`].
#[derive(Clone, Debug, PartialEq)]
pub struct ShipPart {
    /// A short name for the log ("spread pod left").
    pub name: &'static str,
    /// The power-up the part shows.
    pub power_up: PowerUpKind,
    /// The image keys; more than one only for [`ShipPartEffect::Flicker`].
    pub frames: Vec<String>,
    /// Centre x offset from the hull centre.
    pub x: f64,
    /// Centre y offset from the hull centre (positive = towards the tail).
    pub y: f64,
    /// Draw box width (unturned).
    pub width: f64,
    /// Draw box height (unturned).
    pub height: f64,
    /// Clockwise degrees.
    pub rotation: f64,
    /// Under or over the hull.
    pub layer: ShipPartLayer,
    /// Draw order inside its layer (lower first).
    pub order: i32,
    /// How the part moves.
    pub effect: ShipPartEffect,
}

impl ShipPart {
    /// The frame name of the part's first picture (without the atlas key), for the log.
    pub fn frame_name(&self) -> &str {
        let (_, frame) = split_frame_key(&self.frames[0]);
        frame.unwrap_or(&self.frames[0])
    }
}

/// The power-ups that change the ship, in the order their parts are listed.
pub const VISIBLE_KINDS: [PowerUpKind; 4] =
    [PowerUpKind::SpreadShot, PowerUpKind::RapidFire, PowerUpKind::PiercingLaser, PowerUpKind::SpeedBoost];

/// Whether a power-up puts parts on the ship.
pub fn changes_ship(kind: PowerUpKind) -> bool {
    VISIBLE_KINDS.contains(&kind)
}

fn check_shape(shape: i32) -> usize {
    assert!((0..3).contains(&shape), "the ship shape must be 0..2, was {shape}");
    shape as usize
}

/// The art width of a hull shape's frame.
///
/// # Panics
///
/// When the shape is not 0..2.
pub fn hull_art_width(shape: i32) -> f64 {
    HULL_ART_WIDTHS[check_shape(shape)]
}

/// How many playfield pixels one hull art pixel covers when the hull is fitted (aspect kept)
/// into the player's draw box.
pub fn hull_scale(shape: i32) -> f64 {
    (PLAYER_DRAW_WIDTH / hull_art_width(shape)).min(PLAYER_DRAW_HEIGHT / HULL_ART_HEIGHT)
}

/// The active power-ups (of [`VISIBLE_KINDS`]) of a running game, in that order.
pub fn active_kinds(power_ups: &PowerUpSystem) -> Vec<PowerUpKind> {
    VISIBLE_KINDS.iter().copied().filter(|k| power_ups.is_active(*k)).collect()
}

/// Every part a hull shape can carry (all four upgrades at once), in draw order.
///
/// # Panics
///
/// When the shape is not 0..2.
pub fn all_parts(shape: i32) -> Vec<ShipPart> {
    match check_shape(shape) {
        0 => build_shape(47.0, -10.0, 22.0, -14.0, 24.0, 34.0),
        1 => build_shape(47.0, -2.0, 24.0, -10.0, 30.0, 34.0),
        _ => build_shape(41.0, 6.0, 19.0, -6.0, 26.0, 38.0),
    }
}

/// The parts to draw on a hull shape for a set of active power-ups, in draw order (kinds that do
/// not change the ship are ignored).
pub fn parts_for(shape: i32, active: &[PowerUpKind]) -> Vec<ShipPart> {
    all_parts(shape).into_iter().filter(|p| active.contains(&p.power_up)).collect()
}

/// One log description of a loadout: `ship shape N parts [name (frame), ...]`.
pub fn describe(shape: i32, parts: &[ShipPart]) -> String {
    let names: Vec<String> = parts.iter().map(|p| format!("{} ({})", p.name, p.frame_name())).collect();
    format!("ship shape {} parts [{}]", check_shape(shape) + 1, names.join(", "))
}

#[allow(clippy::too_many_arguments)]
fn part(name: &'static str, power_up: PowerUpKind, frames: &[String], x: f64, y: f64, width: f64, height: f64, rotation: f64, layer: ShipPartLayer, order: i32, effect: ShipPartEffect) -> ShipPart {
    ShipPart { name, power_up, frames: frames.to_vec(), x, y, width, height, rotation, layer, order, effect }
}

fn build_shape(spread_x: f64, spread_y: f64, emitter_x: f64, emitter_y: f64, engine_x: f64, engine_y: f64) -> Vec<ShipPart> {
    let pod = [frame_key(EXTENSION_ATLAS, ship_upgrade_parts::SPREAD_POD)];
    let barrel = [frame_key(EXTENSION_ATLAS, ship_upgrade_parts::EMITTER_BARREL)];
    let glow = [frame_key(MAIN_ATLAS, ship_upgrades::EMITTER_GLOW)];
    let nose = [frame_key(MAIN_ATLAS, ship_upgrades::NOSE_CANNON)];
    let engine = [frame_key(MAIN_ATLAS, ship_upgrades::BOOST_ENGINE)];
    let flames: Vec<String> = ship_upgrades::BOOST_FLAMES.iter().map(|f| frame_key(MAIN_ATLAS, f)).collect();
    use PowerUpKind::*;
    use ShipPartEffect as E;
    use ShipPartLayer::*;
    let mut parts = vec![
        // Speed boost: an engine nacelle under each wing with its own blue flame.
        part("boost flame left", SpeedBoost, &flames, -engine_x, engine_y + 22.0, 14.0, 31.0, 0.0, UnderHull, 0, E::Flicker),
        part("boost flame right", SpeedBoost, &flames, engine_x, engine_y + 22.0, 14.0, 31.0, 0.0, UnderHull, 0, E::Flicker),
        part("boost engine left", SpeedBoost, &engine, -engine_x, engine_y, 22.8, 13.8, 0.0, UnderHull, 1, E::None),
        part("boost engine right", SpeedBoost, &engine, engine_x, engine_y, 22.8, 13.8, 0.0, UnderHull, 1, E::None),
        // Rapid fire: a long cannon barrel poking out from under the nose.
        part("nose cannon", RapidFire, &nose, 0.0, -40.0, 9.0, 42.3, 180.0, UnderHull, 2, E::None),
        // Piercing laser: two emitter barrels beside the cockpit, a green charge glowing on each tip.
        part("emitter left", PiercingLaser, &barrel, -emitter_x, emitter_y, 11.0, 30.0, 0.0, OverHull, 10, E::None),
        part("emitter right", PiercingLaser, &barrel, emitter_x, emitter_y, 11.0, 30.0, 0.0, OverHull, 10, E::None),
        part("emitter glow left", PiercingLaser, &glow, -emitter_x, emitter_y - 15.0, 5.2, 14.8, 0.0, OverHull, 11, E::Pulse),
        part("emitter glow right", PiercingLaser, &glow, emitter_x, emitter_y - 15.0, 5.2, 14.8, 0.0, OverHull, 11, E::Pulse),
        // Spread shot: a gun pod on each wing tip.
        part("spread pod left", SpreadShot, &pod, -spread_x, spread_y, 14.4, 34.2, 0.0, OverHull, 12, E::None),
        part("spread pod right", SpreadShot, &pod, spread_x, spread_y, 14.4, 34.2, 0.0, OverHull, 12, E::None),
    ];
    parts.sort_by_key(|p| (p.layer, p.order));
    parts
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rendering::sprite_catalog;
    use brixinvaders_rules::{Difficulty, GameSetup, GameSimulation};
    use std::collections::HashSet;

    fn every_combination() -> Vec<Vec<PowerUpKind>> {
        (0..(1 << PowerUpKind::ALL.len()))
            .map(|mask: u32| PowerUpKind::ALL.iter().enumerate().filter(|(i, _)| mask & (1 << i) != 0).map(|(_, k)| *k).collect())
            .collect()
    }

    #[test]
    fn changes_ship_only_for_the_four_capability_power_ups() {
        let changing: Vec<PowerUpKind> = PowerUpKind::ALL.iter().copied().filter(|k| changes_ship(*k)).collect();
        assert_eq!(changing, VISIBLE_KINDS.to_vec());
    }

    #[test]
    fn parts_for_every_combination_shows_exactly_the_parts_of_its_capability_power_ups_in_draw_order() {
        for shape in 0..GameSetup::SHIP_SHAPE_COUNT {
            for combination in every_combination() {
                let parts = parts_for(shape, &combination);
                let expected: Vec<ShipPart> = all_parts(shape).into_iter().filter(|p| combination.contains(&p.power_up)).collect();
                assert_eq!(parts, expected);
                let kinds: HashSet<PowerUpKind> = parts.iter().map(|p| p.power_up).collect();
                let wanted: HashSet<PowerUpKind> = combination.iter().copied().filter(|k| changes_ship(*k)).collect();
                assert_eq!(kinds, wanted);
                let orders: Vec<i32> = parts.iter().map(|p| (p.layer as i32) * 1000 + p.order).collect();
                assert!(orders.windows(2).all(|w| w[0] <= w[1]));
            }
        }
    }

    #[test]
    fn parts_for_is_empty_without_a_capability_power_up() {
        for shape in 0..GameSetup::SHIP_SHAPE_COUNT {
            assert!(parts_for(shape, &[]).is_empty());
            assert!(parts_for(shape, &[PowerUpKind::ShieldBubble, PowerUpKind::ExtraLife, PowerUpKind::Bomb]).is_empty());
        }
    }

    #[test]
    fn every_capability_puts_its_own_distinct_parts_on_every_shape() {
        for shape in 0..GameSetup::SHIP_SHAPE_COUNT {
            let sets: Vec<HashSet<String>> =
                VISIBLE_KINDS.iter().map(|k| parts_for(shape, &[*k]).into_iter().flat_map(|p| p.frames).collect()).collect();
            assert!(sets.iter().all(|s| !s.is_empty()));
            for a in 0..sets.len() {
                for b in (a + 1)..sets.len() {
                    assert!(sets[a].is_disjoint(&sets[b]));
                }
            }
        }
    }

    #[test]
    fn every_part_frame_is_an_atlas_frame_the_game_pins() {
        let pinned = sprite_catalog::all_atlas_frames();
        for shape in 0..GameSetup::SHIP_SHAPE_COUNT {
            for p in all_parts(shape) {
                assert!(p.frames.iter().all(|f| pinned.contains(f)), "{}", p.name);
            }
        }
    }

    #[test]
    fn parts_come_in_mirrored_pairs_except_the_nose_cannon() {
        for shape in 0..GameSetup::SHIP_SHAPE_COUNT {
            let parts = all_parts(shape);
            let unpaired: Vec<&ShipPart> =
                parts.iter().filter(|p| p.x != 0.0 && !parts.iter().any(|o| o.x == -p.x && o.y == p.y && o.frames == p.frames)).collect();
            assert!(unpaired.is_empty());
            let centred: Vec<&str> = parts.iter().filter(|p| p.x == 0.0).map(|p| p.name).collect();
            assert_eq!(centred, vec!["nose cannon"]);
        }
    }

    #[test]
    fn parts_sit_on_or_just_beyond_the_hull_of_every_shape() {
        for shape in 0..GameSetup::SHIP_SHAPE_COUNT {
            let half_width = hull_art_width(shape) / 2.0;
            let half_height = HULL_ART_HEIGHT / 2.0;
            for p in all_parts(shape) {
                assert!(p.x.abs() <= half_width, "{}", p.name);
                assert!(p.y.abs() <= half_height + 25.0, "{}", p.name);
                assert!(p.width > 0.0 && p.height > 0.0);
            }
        }
    }

    #[test]
    fn wing_pods_are_placed_per_shape() {
        let pods: HashSet<(i64, i64)> = (0..GameSetup::SHIP_SHAPE_COUNT)
            .map(|shape| {
                let p = parts_for(shape, &[PowerUpKind::SpreadShot]).into_iter().find(|p| p.name == "spread pod right").expect("pod");
                (p.x as i64, p.y as i64)
            })
            .collect();
        assert_eq!(pods.len(), 3);
    }

    #[test]
    fn speed_boost_flames_flicker_and_the_emitter_glow_pulses() {
        let parts = all_parts(0);
        assert!(parts
            .iter()
            .filter(|p| p.effect == ShipPartEffect::Flicker)
            .all(|p| p.power_up == PowerUpKind::SpeedBoost && p.frames.len() > 1 && p.layer == ShipPartLayer::UnderHull));
        assert!(parts.iter().filter(|p| p.effect == ShipPartEffect::Pulse).all(|p| p.power_up == PowerUpKind::PiercingLaser));
        assert!(parts.iter().filter(|p| p.effect != ShipPartEffect::Flicker).all(|p| p.frames.len() == 1));
    }

    #[test]
    fn hull_scale_fits_each_hull_into_the_player_draw_box() {
        assert!((hull_scale(0) - PLAYER_DRAW_WIDTH / 99.0).abs() < 1e-9);
        assert!((hull_scale(1) - PLAYER_DRAW_WIDTH / 112.0).abs() < 1e-9);
        assert!((hull_scale(2) - PLAYER_DRAW_HEIGHT / 75.0).abs() < 1e-9);
    }

    #[test]
    #[should_panic(expected = "the ship shape must be 0..2")]
    fn hull_art_width_rejects_an_unknown_shape() {
        hull_art_width(3);
    }

    #[test]
    fn describe_names_the_shape_and_every_part_with_its_frame() {
        let parts = parts_for(1, &[PowerUpKind::RapidFire]);
        assert_eq!(describe(1, &parts), "ship shape 2 parts [nose cannon (gun08)]");
        assert_eq!(describe(0, &[]), "ship shape 1 parts []");
    }

    #[test]
    fn active_kinds_is_empty_for_a_new_game() {
        let game = GameSimulation::new(GameSetup::for_difficulty(Difficulty::Pilot));
        assert!(active_kinds(game.power_ups()).is_empty());
    }
}

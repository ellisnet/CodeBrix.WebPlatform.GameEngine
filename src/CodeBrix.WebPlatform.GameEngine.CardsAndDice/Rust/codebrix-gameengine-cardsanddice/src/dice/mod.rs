//! Dice: [`Die`] and [`DieFace`] (.NET `Die`, `DieFace`).
//!
//! A die's result is a FACE INDEX decided once, at the roll, by a [`CardsRandom`] - or handed in
//! from elsewhere ([`Die::set_result_index`], [`Die::force_value`]), as when a rules engine has
//! already decided the roll and the table only shows it tumbling to that face.

use crate::error::{CardsError, CardsResult};
use crate::random::CardsRandom;

/// One equally likely face: a label, a number and optional artwork (.NET `DieFace`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DieFace {
    /// What the face shows when it has no artwork ("1", "00", "Sun").
    pub label: String,
    /// The face's number.
    pub value: i32,
    /// An artwork key drawn for the face, if any (`"dice/pips/3.svg"`).
    pub artwork: Option<String>,
}

impl DieFace {
    /// A face without artwork.
    pub fn new(label: impl Into<String>, value: i32) -> DieFace {
        DieFace {
            label: label.into(),
            value,
            artwork: None,
        }
    }

    /// A face with artwork.
    pub fn with_artwork(
        label: impl Into<String>,
        value: i32,
        artwork: impl Into<String>,
    ) -> DieFace {
        DieFace {
            label: label.into(),
            value,
            artwork: Some(artwork.into()),
        }
    }
}

/// A die with two or more equally likely faces (.NET `Die`). Weighted dice repeat a face.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Die {
    faces: Vec<DieFace>,
    result_index: Option<usize>,
    has_pips: bool,
    /// Held dice are skipped by group rolls ([`roll_dice`], the table's roll). Default false.
    pub held: bool,
}

impl Die {
    /// A numbered die: faces "1" to `sides`, values 1 to `sides`. Refused below 2 sides.
    pub fn new(sides: u32) -> CardsResult<Die> {
        if sides < 2 {
            return Err(CardsError::invalid("a die needs at least two sides"));
        }

        Die::with_faces((1..=sides as i32).map(|i| DieFace::new(i.to_string(), i)))
    }

    /// The six-sided numbered die (.NET `new Die()`).
    pub fn d6() -> Die {
        Die::new(6).expect("six sides is valid")
    }

    /// A die with custom faces. Refused with fewer than two.
    pub fn with_faces(faces: impl IntoIterator<Item = DieFace>) -> CardsResult<Die> {
        let faces: Vec<DieFace> = faces.into_iter().collect();
        if faces.len() < 2 {
            return Err(CardsError::invalid("a die needs at least two faces"));
        }

        Ok(Die {
            faces,
            result_index: None,
            has_pips: false,
            held: false,
        })
    }

    /// The traditional six-sided die with the bundled dotted faces `"dice/pips/1.svg"` to
    /// `"dice/pips/6.svg"` (.NET `Die.Traditional`).
    pub fn traditional() -> Die {
        let mut die = Die::with_faces(
            (1..=6).map(|i| DieFace::with_artwork(i.to_string(), i, format!("dice/pips/{i}.svg"))),
        )
        .expect("six faces is valid");
        die.has_pips = true;
        die
    }

    /// The tens die of a percentile pair: "00", "10", ... "90" (values 0 to 90).
    pub fn percentile_tens() -> Die {
        Die::with_faces((0..10).map(|i| DieFace::new(format!("{:02}", i * 10), i * 10)))
            .expect("ten faces is valid")
    }

    /// The units die of a percentile pair: "0" to "9".
    pub fn percentile_units() -> Die {
        Die::with_faces((0..10).map(|i| DieFace::new(i.to_string(), i)))
            .expect("ten faces is valid")
    }

    /// The result of a rolled percentile pair, 1 to 100: tens + units, with 00 + 0 meaning 100.
    /// Refused when the dice are not a percentile pair or either has no result.
    pub fn percentile_result(tens: &Die, units: &Die) -> CardsResult<i32> {
        let tens_ok = tens
            .faces
            .iter()
            .map(|f| f.value)
            .eq((0..10).map(|i| i * 10));
        let units_ok = units.faces.iter().map(|f| f.value).eq(0..10);
        if !tens_ok || !units_ok {
            return Err(CardsError::invalid(
                "expected a percentile tens and units pair",
            ));
        }

        match (tens.result(), units.result()) {
            (Some(t), Some(u)) => {
                let value = t.value + u.value;
                Ok(if value == 0 { 100 } else { value })
            }
            _ => Err(CardsError::state("roll both dice first")),
        }
    }

    /// The faces, all equally likely.
    pub fn faces(&self) -> &[DieFace] {
        &self.faces
    }

    /// The number of faces.
    pub fn face_count(&self) -> usize {
        self.faces.len()
    }

    /// Whether the die uses the bundled full-size dotted faces (drawn as the whole die).
    pub fn has_pips(&self) -> bool {
        self.has_pips
    }

    /// Marks the die as drawn with full-size face artwork (as [`Die::traditional`] is), for a
    /// custom die whose faces are whole-die pictures. Not in .NET (there it is set only by
    /// `Traditional`).
    pub fn set_has_pips(&mut self, has_pips: bool) {
        self.has_pips = has_pips;
    }

    /// The most recent result's face index, or `None` before the first roll.
    pub fn result_index(&self) -> Option<usize> {
        self.result_index
    }

    /// The most recent result, or `None` before the first roll.
    pub fn result(&self) -> Option<&DieFace> {
        self.result_index.map(|i| &self.faces[i])
    }

    /// Rolls the die - even when held (group rolls honour holds) - and returns the face index.
    pub fn roll(&mut self, random: &mut dyn CardsRandom) -> usize {
        let index = random.roll_face(self.faces.len());
        self.result_index = Some(index);
        index
    }

    /// Sets the result to a face decided elsewhere (a rules engine's roll, a replay, a restore),
    /// or clears it with `None`. Refused for an index past the faces. Not in .NET.
    pub fn set_result_index(&mut self, index: Option<usize>) -> CardsResult<()> {
        if let Some(i) = index {
            if i >= self.faces.len() {
                return Err(CardsError::invalid(format!(
                    "face {i} of a die with {} faces",
                    self.faces.len()
                )));
            }
        }

        self.result_index = index;
        Ok(())
    }

    /// The index of the first face with this value.
    pub fn face_index_of_value(&self, value: i32) -> Option<usize> {
        self.faces.iter().position(|f| f.value == value)
    }

    /// Sets the result to the first face with this value and returns its index ("force a face":
    /// a rules engine rolled `value`). Refused when no face has it. Not in .NET.
    pub fn force_value(&mut self, value: i32) -> CardsResult<usize> {
        let index = self.face_index_of_value(value).ok_or_else(|| {
            CardsError::invalid(format!("the die has no face with the value {value}"))
        })?;
        self.result_index = Some(index);
        Ok(index)
    }
}

/// Rolls every die that is not held, in order, and returns each die's new face index (`None` for
/// a held die, whose result is kept).
pub fn roll_dice(dice: &mut [Die], random: &mut dyn CardsRandom) -> Vec<Option<usize>> {
    dice.iter_mut()
        .map(|d| if d.held { None } else { Some(d.roll(random)) })
        .collect()
}

/// The sum of the dice's results' values; `None` while any die has no result.
pub fn total(dice: &[Die]) -> Option<i32> {
    dice.iter().map(|d| d.result().map(|f| f.value)).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::random::SeededRandom;
    use std::collections::HashSet;

    struct FixedRandom(usize);

    impl CardsRandom for FixedRandom {
        fn next_u64(&mut self) -> u64 {
            self.0 as u64
        }
    }

    #[test]
    fn dice_support_any_number_of_sides_and_seeded_results() {
        for sides in [2u32, 7, 20, 100] {
            let mut a = Die::new(sides).unwrap();
            let mut b = Die::new(sides).unwrap();
            let mut ar = SeededRandom::new(77);
            let mut br = SeededRandom::new(77);
            let mut seen = HashSet::new();
            for _ in 0..2000 {
                let i = a.roll(&mut ar);
                let value = a.result().unwrap().value;
                assert!((1..=sides as i32).contains(&value));
                assert_eq!(b.roll(&mut br), i);
                seen.insert(value);
            }

            if sides <= 20 {
                assert_eq!(seen.len(), sides as usize);
            }
        }

        assert!(Die::new(1).is_err());
        assert!(Die::new(0).is_err());
        assert!(Die::with_faces([DieFace::new("x", 1)]).is_err());
    }

    #[test]
    fn a_six_sided_roll_matches_the_rules_crate_default() {
        // A rules crate's default `roll_die` is next_below(6) + 1 on the same generator.
        let mut die = Die::d6();
        let mut ours = SeededRandom::from_i32_seed(1234);
        let mut theirs = SeededRandom::from_i32_seed(1234);
        for _ in 0..100 {
            die.roll(&mut ours);
            assert_eq!(die.result().unwrap().value, theirs.next_below(6) as i32 + 1);
        }
    }

    #[test]
    fn traditional_faces_have_pips_and_plain_labels() {
        let die = Die::traditional();
        assert!(die.has_pips());
        let labels: Vec<&str> = die.faces().iter().map(|f| f.label.as_str()).collect();
        assert_eq!(labels, vec!["1", "2", "3", "4", "5", "6"]);
        assert_eq!(die.faces()[2].artwork.as_deref(), Some("dice/pips/3.svg"));
        assert_eq!(die.result(), None);
        assert!(!Die::d6().has_pips());
    }

    #[test]
    fn percentile_pair_covers_one_to_one_hundred() {
        let mut tens = Die::percentile_tens();
        let mut units = Die::percentile_units();
        assert!(matches!(
            Die::percentile_result(&tens, &units),
            Err(CardsError::InvalidState(_))
        ));
        assert_eq!(tens.faces()[0].label, "00");
        assert_eq!(tens.faces()[9].label, "90");
        let mut values = Vec::new();
        for t in 0..10 {
            for u in 0..10 {
                tens.roll(&mut FixedRandom(t));
                units.roll(&mut FixedRandom(u));
                values.push(Die::percentile_result(&tens, &units).unwrap());
            }
        }

        values.sort();
        assert_eq!(values, (1..=100).collect::<Vec<_>>());
        assert!(Die::percentile_result(&units, &tens).is_err());
    }

    #[test]
    fn a_result_can_be_forced_or_set_and_is_checked() {
        let mut die = Die::traditional();
        assert_eq!(die.force_value(4).unwrap(), 3);
        assert_eq!(die.result().unwrap().value, 4);
        assert!(die.force_value(7).is_err());
        assert_eq!(die.result_index(), Some(3));
        die.set_result_index(Some(5)).unwrap();
        assert_eq!(die.result().unwrap().value, 6);
        assert!(die.set_result_index(Some(6)).is_err());
        die.set_result_index(None).unwrap();
        assert_eq!(die.result(), None);
    }

    #[test]
    fn group_rolls_skip_held_dice_and_total_adds_results() {
        let mut dice = vec![Die::d6(), Die::d6(), Die::d6()];
        let mut random = SeededRandom::new(5);
        assert_eq!(total(&dice), None);
        roll_dice(&mut dice, &mut random);
        let kept = dice[1].result_index();
        dice[1].held = true;
        for _ in 0..20 {
            let results = roll_dice(&mut dice, &mut random);
            assert_eq!(results[1], None);
            assert_eq!(dice[1].result_index(), kept);
        }

        let sum: i32 = dice.iter().map(|d| d.result().unwrap().value).sum();
        assert_eq!(total(&dice), Some(sum));
    }

    #[test]
    fn a_held_die_still_rolls_alone_and_weighted_faces_repeat() {
        let mut die = Die::with_faces([
            DieFace::new("Hit", 1),
            DieFace::new("Hit", 1),
            DieFace::new("Miss", 0),
        ])
        .unwrap();
        die.held = true;
        die.roll(&mut FixedRandom(2));
        assert_eq!(die.result().unwrap().label, "Miss");
        let mut random = SeededRandom::new(11);
        let hits = (0..3000)
            .filter(|_| {
                die.roll(&mut random);
                die.result().unwrap().value == 1
            })
            .count();
        assert!((1800..2200).contains(&hits), "{hits}");
    }

    #[test]
    fn a_die_round_trips_through_the_public_api() {
        let mut die = Die::traditional();
        die.roll(&mut SeededRandom::new(3));
        die.held = true;
        let mut copy = Die::with_faces(die.faces().to_vec()).unwrap();
        copy.set_has_pips(die.has_pips());
        copy.set_result_index(die.result_index()).unwrap();
        copy.held = die.held;
        assert_eq!(copy, die);
    }
}

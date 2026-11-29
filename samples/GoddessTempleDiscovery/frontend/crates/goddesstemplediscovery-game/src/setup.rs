//! The setup pane's seats (the desktop game's `SeatViewModel` and the sharing of team cards in its main view model):
//! two to four seats, each a person or a computer, each taking a team card or typing a name of its own with an emblem
//! chosen from the team cards'. A team card - by its name or as the emblem of a team of its own name - belongs to one
//! seat: the other seats' lists leave it out (their emblem choices veil it).

use goddesstemplediscovery_rules::content;
use goddesstemplediscovery_rules::engine::{game_rules, Difficulty, GameSetup, SeatKind, SeatSetup, Temperament};

use crate::settings::SeatRecord;

/// The team list's entry for a name of the seat's own.
pub const OWN_NAME: &str = "(type a name)";

/// One seat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seat {
    /// The seat's number, from 1.
    pub number: usize,
    /// The team card chosen by name, or [`OWN_NAME`].
    pub selected_team: String,
    /// The typed name (a team of its own name).
    pub team_name: String,
    /// The emblem's profile id of a team of its own name.
    pub emblem_profile_id: String,
    /// A computer seat.
    pub is_computer: bool,
    /// The computer's temperament (its name).
    pub temperament: String,
    /// The profile ids other seats hold.
    pub taken_by_others: Vec<String>,
}

fn temperament_options() -> Vec<&'static str> {
    Temperament::ALL.iter().map(|t| t.name()).collect()
}

impl Seat {
    /// A seat from a stored record, or the default seat of its number.
    pub fn new(number: usize, record: Option<&SeatRecord>) -> Seat {
        let teams = content::teams();
        let profile = record.and_then(|r| teams.iter().find(|t| t.id == r.team_profile_id));
        let typed = record.map(|r| r.team_name.clone()).unwrap_or_default();
        let (selected_team, emblem) = match record {
            None => (teams.get(number - 1).map_or(OWN_NAME.to_string(), |t| t.name.clone()), String::new()),
            Some(_) if profile.is_some() && typed.trim().is_empty() => (profile.map(|p| p.name.clone()).unwrap_or_default(), String::new()),
            Some(r) => {
                let emblem = if teams.iter().any(|t| t.id == r.emblem_profile_id) { r.emblem_profile_id.clone() } else { profile.map(|p| p.id.clone()).unwrap_or_default() };
                (OWN_NAME.to_string(), emblem)
            }
        };
        let options = temperament_options();
        let temperament = record
            .and_then(|r| options.iter().find(|o| **o == r.temperament).map(|s| s.to_string()))
            .unwrap_or_else(|| options[(number - 1) % options.len()].to_string());
        Seat {
            number,
            selected_team,
            team_name: typed,
            emblem_profile_id: emblem,
            is_computer: record.map_or(number > 1, |r| r.is_computer),
            temperament,
            taken_by_others: Vec::new(),
        }
    }

    /// "SEAT n".
    pub fn seat_label(&self) -> String {
        format!("SEAT {}", self.number)
    }

    /// "COMPUTER" or "HUMAN".
    pub fn kind_label(&self) -> &'static str {
        if self.is_computer {
            "COMPUTER"
        } else {
            "HUMAN"
        }
    }

    /// Whether the seat types a name of its own.
    pub fn has_own_name(&self) -> bool {
        self.selected_team == OWN_NAME
    }

    /// The profile id the seat holds (its team card, or its emblem's), if any.
    pub fn claimed_profile_id(&self) -> Option<String> {
        if self.has_own_name() {
            (!self.emblem_profile_id.is_empty()).then(|| self.emblem_profile_id.clone())
        } else {
            content::teams().iter().find(|t| t.name == self.selected_team).map(|t| t.id.clone())
        }
    }

    /// Chooses a team card by name, or [`OWN_NAME`]; turning a team card into a name of its own keeps the card's
    /// emblem, which the seat already holds.
    pub fn choose_team(&mut self, name: &str) {
        let before = std::mem::replace(&mut self.selected_team, name.to_string());
        if name == OWN_NAME && before != OWN_NAME {
            if let Some(kept) = content::teams().iter().find(|t| t.name == before) {
                self.emblem_profile_id = kept.id.clone();
            }
        }
    }

    /// Chooses an emblem when no other seat holds it; true when chosen.
    pub fn choose_emblem(&mut self, profile_id: &str) -> bool {
        if self.taken_by_others.iter().any(|t| t == profile_id) {
            return false;
        }
        self.emblem_profile_id = profile_id.to_string();
        true
    }

    /// The team list this seat offers: its own name, then the team cards no other seat holds (its own choice kept).
    pub fn team_options(&self) -> Vec<String> {
        std::iter::once(OWN_NAME.to_string())
            .chain(content::teams().iter().filter(|t| !self.taken_by_others.contains(&t.id) || t.name == self.selected_team).map(|t| t.name.clone()))
            .collect()
    }

    /// The temperaments.
    pub fn temperament_options(&self) -> Vec<&'static str> {
        temperament_options()
    }

    /// The seat as the engine takes it.
    pub fn to_setup(&self) -> SeatSetup {
        let temperament = Temperament::ALL.iter().copied().find(|t| t.name() == self.temperament).unwrap_or(Temperament::Surveyor);
        let kind = if self.is_computer { SeatKind::Computer } else { SeatKind::Human };
        if !self.has_own_name() {
            return SeatSetup::new("", self.claimed_profile_id(), kind, temperament);
        }
        let name = if self.team_name.trim().is_empty() { format!("Expedition {}", self.number) } else { self.team_name.trim().to_string() };
        SeatSetup::new(name, self.claimed_profile_id(), kind, temperament)
    }

    /// The seat as the last setup keeps it.
    pub fn to_record(&self) -> SeatRecord {
        SeatRecord {
            team_name: if self.has_own_name() { self.team_name.clone() } else { String::new() },
            team_profile_id: if self.has_own_name() { String::new() } else { self.claimed_profile_id().unwrap_or_default() },
            emblem_profile_id: if self.has_own_name() { self.emblem_profile_id.clone() } else { String::new() },
            is_computer: self.is_computer,
            temperament: self.temperament.clone(),
        }
    }
}

/// The setup pane: the seats, the season length, the difficulty and the seed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Setup {
    /// The seats.
    pub seats: Vec<Seat>,
    /// "1", "2" or "3".
    pub selected_turns: String,
    /// The difficulty's name.
    pub selected_difficulty: String,
    /// The seed as typed.
    pub seed_text: String,
}

impl Setup {
    /// The setup the pane opens with: the last setup's seats (at least two), its difficulty, an empty seed.
    pub fn open(last_seats: &[SeatRecord], difficulty: Difficulty) -> Setup {
        let mut setup = Setup { seats: Vec::new(), selected_turns: "2".into(), selected_difficulty: difficulty.name().into(), seed_text: String::new() };
        for r in last_seats.iter().take(game_rules::MAX_SEATS) {
            setup.add_seat(Some(r));
        }
        while setup.seats.len() < game_rules::MIN_SEATS {
            setup.add_seat(None);
        }
        setup.seats_changed();
        setup
    }

    /// Adds a seat (up to four).
    pub fn add_seat(&mut self, record: Option<&SeatRecord>) {
        if self.seats.len() >= game_rules::MAX_SEATS {
            return;
        }
        self.seats.push(Seat::new(self.seats.len() + 1, record));
        self.share_team_cards();
    }

    /// Adds a seat from the pane (ADD A SEAT).
    pub fn add_seat_pressed(&mut self) {
        if self.seats.len() < game_rules::MAX_SEATS {
            self.add_seat(None);
            self.seats_changed();
        }
    }

    /// Removes a seat (never below two).
    pub fn remove_seat(&mut self, index: usize) {
        if self.seats.len() <= game_rules::MIN_SEATS || index >= self.seats.len() {
            return;
        }
        self.seats.remove(index);
        for (i, s) in self.seats.iter_mut().enumerate() {
            s.number = i + 1;
        }
        self.share_team_cards();
        self.seats_changed();
    }

    /// A change in the seat count preselects the rules' default season length for that many seats.
    pub fn seats_changed(&mut self) {
        self.selected_turns = game_rules::default_turns_per_season(self.seats.len()).to_string();
    }

    /// A team card belongs to one seat. A clash goes to the earlier seat; the later one takes the first card no seat
    /// holds. Then every seat's lists leave out what the others hold.
    pub fn share_team_cards(&mut self) {
        let teams = content::teams();
        let mut held: Vec<String> = self.seats.iter().filter_map(|s| s.claimed_profile_id()).collect();
        let mut earlier: Vec<String> = Vec::new();
        for seat in self.seats.iter_mut() {
            let claim = seat.claimed_profile_id();
            if claim.as_ref().is_none_or(|c| earlier.contains(c)) {
                let free = teams
                    .iter()
                    .find(|t| !earlier.contains(&t.id) && (Some(&t.id) == claim.as_ref() || !held.contains(&t.id)))
                    .or_else(|| teams.iter().find(|t| !earlier.contains(&t.id)));
                if let Some(free) = free {
                    if seat.has_own_name() {
                        seat.emblem_profile_id = free.id.clone();
                    } else {
                        seat.selected_team = free.name.clone();
                    }
                    held.push(free.id.clone());
                }
            }
            if let Some(now) = seat.claimed_profile_id() {
                earlier.push(now);
            }
        }
        let claims: Vec<Option<String>> = self.seats.iter().map(|s| s.claimed_profile_id()).collect();
        for (i, seat) in self.seats.iter_mut().enumerate() {
            seat.taken_by_others = claims.iter().enumerate().filter(|(j, _)| *j != i).filter_map(|(_, c)| c.clone()).collect();
        }
    }

    /// Why the setup cannot start yet (empty when it can).
    pub fn problem(&self) -> &'static str {
        if self.seats.len() < game_rules::MIN_SEATS || self.seats.len() > game_rules::MAX_SEATS {
            return "A game has two to four seats.";
        }
        if !self.seed_text.trim().is_empty() && self.seed_text.trim().parse::<i32>().is_err() {
            return "The seed is a whole number, or empty for a fresh game.";
        }
        ""
    }

    /// The turns a season chosen.
    pub fn turns(&self) -> i32 {
        self.selected_turns.parse::<i32>().map_or(2, |t| t.clamp(game_rules::MIN_TURNS_PER_SEASON, game_rules::MAX_TURNS_PER_SEASON))
    }

    /// The difficulty chosen.
    pub fn difficulty(&self) -> Difficulty {
        Difficulty::ALL.iter().copied().find(|d| d.name() == self.selected_difficulty).unwrap_or(Difficulty::Standard)
    }

    /// The game's setup; `fresh_seed` is the seed when none is typed (the desktop takes a clock tick).
    pub fn build(&self, fresh_seed: i32) -> GameSetup {
        let seed = self.seed_text.trim().parse::<i32>().ok().unwrap_or(fresh_seed);
        GameSetup { seats: self.seats.iter().map(Seat::to_setup).collect(), turns_per_season: self.turns(), difficulty: self.difficulty(), seed: Some(seed) }
    }

    /// The seats as the last setup keeps them.
    pub fn records(&self) -> Vec<SeatRecord> {
        self.seats.iter().map(Seat::to_record).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_setup_has_two_seats_with_different_team_cards() {
        let setup = Setup::open(&[], Difficulty::Standard);

        assert_eq!(setup.seats.len(), 2);
        assert!(!setup.seats[0].is_computer && setup.seats[1].is_computer);
        assert_ne!(setup.seats[0].claimed_profile_id(), setup.seats[1].claimed_profile_id());
        assert_eq!(setup.selected_turns, "3");
    }

    #[test]
    fn a_team_card_held_by_one_seat_is_left_out_of_the_others_lists() {
        let mut setup = Setup::open(&[], Difficulty::Standard);
        setup.add_seat_pressed();
        let first = setup.seats[0].selected_team.clone();

        assert!(!setup.seats[1].team_options().contains(&first));
        assert!(setup.seats[0].team_options().contains(&first));
        assert_eq!(setup.selected_turns, "2");
    }

    #[test]
    fn a_clash_goes_to_the_earlier_seat() {
        let id = content::teams()[0].id.clone();
        let records = vec![
            SeatRecord { team_profile_id: id.clone(), temperament: "Scholar".into(), ..Default::default() },
            SeatRecord { team_profile_id: id.clone(), is_computer: true, temperament: "Scholar".into(), ..Default::default() },
        ];

        let setup = Setup::open(&records, Difficulty::Hard);

        assert_eq!(setup.seats[0].claimed_profile_id(), Some(id.clone()));
        assert_ne!(setup.seats[1].claimed_profile_id(), Some(id));
        assert_eq!(setup.difficulty(), Difficulty::Hard);
    }

    #[test]
    fn a_seat_of_its_own_name_keeps_the_cards_emblem() {
        let mut setup = Setup::open(&[], Difficulty::Standard);
        let id = setup.seats[0].claimed_profile_id();
        setup.seats[0].choose_team(OWN_NAME);
        setup.seats[0].team_name = "Ishtar's Own".into();
        setup.share_team_cards();

        assert_eq!(setup.seats[0].claimed_profile_id(), id);
        let s = setup.build(7);
        assert_eq!(s.seats[0].team_name, "Ishtar's Own");
        assert_eq!(s.seats[0].team_profile_id, id);
        assert_eq!(s.seed, Some(7));
        let back = Setup::open(&setup.records(), Difficulty::Standard);
        assert_eq!(back.seats[0].team_name, "Ishtar's Own");
        assert!(back.seats[0].has_own_name());
    }

    #[test]
    fn the_seed_must_be_a_whole_number() {
        let mut setup = Setup::open(&[], Difficulty::Standard);
        setup.seed_text = "x1".into();
        assert_eq!(setup.problem(), "The seed is a whole number, or empty for a fresh game.");
        setup.seed_text = " 2718 ".into();
        assert_eq!(setup.problem(), "");
        assert_eq!(setup.build(1).seed, Some(2718));
    }

    #[test]
    fn seats_stay_between_two_and_four() {
        let mut setup = Setup::open(&[], Difficulty::Standard);
        setup.remove_seat(0);
        assert_eq!(setup.seats.len(), 2);
        for _ in 0..5 {
            setup.add_seat_pressed();
        }
        assert_eq!(setup.seats.len(), 4);
        assert_eq!(setup.seats.iter().map(|s| s.number).collect::<Vec<_>>(), vec![1, 2, 3, 4]);
    }
}

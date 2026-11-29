//! The state hash (the desktop `GameEngine.Hash`).

use std::fmt::Write;

use super::GameEngine;
use crate::cards::SpecialistCard;

impl GameEngine {
    /// A stable 64-bit FNV-1a hash (16 lower-case hex digits) of the whole state: decks in order,
    /// rows, dice, every team, the journal's length and the random source's state. Identical for
    /// identical seeds and actions; it changes with every applied action.
    ///
    /// The hash runs over the UTF-16 code units of [`canonical_state`](Self::canonical_state), as
    /// the desktop game's does over its string's characters, so the two agree on a game.
    pub fn state_hash(&self) -> String {
        let mut hash: u64 = 14_695_981_039_346_656_037;
        for unit in self.canonical_state().encode_utf16() {
            hash ^= u64::from(unit);
            hash = hash.wrapping_mul(1_099_511_628_211);
        }

        format!("{hash:016x}")
    }

    /// The text the state hash is computed over: every part of the state as `name=value|` and
    /// `name[a,b,c]|` fields, in a fixed order.
    pub fn canonical_state(&self) -> String {
        let s = &self.state;
        let mut sb = String::new();
        field(&mut sb, "seed", i64::from(s.seed));
        let _ = write!(sb, "rng={}|", self.random.state_fingerprint());
        field(&mut sb, "phase", s.phase.index() as i64);
        field(&mut sb, "season", s.season_index as i64);
        field(&mut sb, "round", i64::from(s.turn_in_season));
        field(&mut sb, "pos", s.turn_order_position as i64);
        field(&mut sb, "actions", s.action_count as i64);
        list(&mut sb, "dice", s.dice.iter().map(|d| d.to_string()));
        list(&mut sb, "kept", s.chosen.iter().map(|d| d.to_string()));
        field(
            &mut sb,
            "used",
            i64::from(s.die_a_used)
                + 2 * i64::from(s.die_b_used)
                + 4 * i64::from(s.favor_drawn_this_turn),
        );
        for t in &s.teams {
            let _ = write!(sb, "team:{}|", t.name);
            field(&mut sb, "w", i64::from(t.workers));
            field(&mut sb, "pp", i64::from(t.published_points));
            field(
                &mut sb,
                "flags",
                i64::from(t.reroll_available)
                    + 2 * i64::from(t.extra_die_next_turn)
                    + 4 * i64::from(t.recruit_discount_pending)
                    + 8 * i64::from(t.no_hand_limit_this_turn)
                    + 16 * i64::from(t.foreman_used_this_turn)
                    + 32 * i64::from(t.surveyor_used_this_turn)
                    + 64 * i64::from(t.season_free_survey),
            );
            field(&mut sb, "fs", i64::from(t.favor_free_surveys));
            field(&mut sb, "p2", i64::from(t.plus_two_turns_left));
            list(&mut sb, "hand", t.hand.iter().map(|c| c.id.clone()));
            list(&mut sb, "tab", t.tablets.iter().map(|c| c.id.clone()));
            list(&mut sb, "spec", t.specialists.iter().map(key));
            for r in &t.reports {
                let name = format!(
                    "rep{}:{}:{}:{}",
                    r.number,
                    r.kind.name(),
                    r.points,
                    r.season_year
                );
                list(&mut sb, &name, r.cards.iter().map(|c| c.id.clone()));
            }
        }

        list(
            &mut sb,
            "row",
            s.site_row
                .iter()
                .map(|c| c.as_ref().map_or_else(|| "-".to_owned(), |c| c.id.clone())),
        );
        list(&mut sb, "site", s.site_deck.iter().map(|c| c.id.clone()));
        list(
            &mut sb,
            "exprow",
            s.expedition_row
                .iter()
                .map(|c| c.as_ref().map_or_else(|| "-".to_owned(), key)),
        );
        list(&mut sb, "exp", s.expedition_deck.iter().map(key));
        list(&mut sb, "tdeck", s.tablet_deck.iter().map(|c| c.id.clone()));
        list(
            &mut sb,
            "tdisc",
            s.tablet_discard.iter().map(|c| c.id.clone()),
        );
        list(&mut sb, "fdeck", s.favor_deck.iter().map(|c| c.id.clone()));
        list(
            &mut sb,
            "fdisc",
            s.favor_discard.iter().map(|c| c.id.clone()),
        );
        list(
            &mut sb,
            "gone",
            s.discarded_discoveries.iter().map(|c| c.id.clone()),
        );
        field(&mut sb, "journal", s.journal.len() as i64);
        sb
    }
}

fn key(card: &SpecialistCard) -> String {
    format!("{}:{}:{}", card.role.name(), card.title, card.cost)
}

fn field(sb: &mut String, name: &str, value: i64) {
    let _ = write!(sb, "{name}={value}|");
}

fn list(sb: &mut String, name: &str, values: impl Iterator<Item = String>) {
    let joined: Vec<String> = values.collect();
    let _ = write!(sb, "{name}[{}]|", joined.join(","));
}

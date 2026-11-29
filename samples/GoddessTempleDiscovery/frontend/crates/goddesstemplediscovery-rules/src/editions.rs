//! Which edition of a headline a game prints, and the few text helpers it rests on (the desktop
//! game library's `Editions` and the matching parts of its `CardText`). They live here, beside the
//! headline tables, because they are pure and because both the frontend (the inspector, the
//! season banner, the journal pane) and the Field Journal record need the same answer.
//!
//! Every Discovery and every Season is written up in several editions ([`crate::content`]). A
//! game prints one of them, chosen from the game's seed and the card's id by a stable hash
//! (32-bit FNV-1a of the id's UTF-8 bytes, the seed mixed in byte by byte, then `hash ^= hash >>
//! 15` and one more multiply by the FNV prime), so one game always shows the same edition of a
//! card and different games usually differ.

use crate::cards::{DiscoveryCard, SeasonCard, SeasonEffect};
use crate::content::{self, HeadlinePair};

const FNV_OFFSET: u32 = 2_166_136_261;
const FNV_PRIME: u32 = 16_777_619;

/// The final season's effect in the players' words, as the rules play it (no automatic
/// publishing): the presentation prints this whatever the content's line reads.
pub const FINAL_SEASON_EFFECT_TEXT: &str = "The Mask of Warka site enters the Site Row if it has not appeared yet. This is the final season: publish what you can; what stays in the crates scores half.";

/// The stable hash of an id within a game.
pub fn hash(seed: i32, id: &str) -> u32 {
    let mut hash = FNV_OFFSET;
    for b in id.as_bytes() {
        hash = (hash ^ u32::from(*b)).wrapping_mul(FNV_PRIME);
    }

    // Mix the seed in byte by byte, then once more through the prime so neighbouring seeds spread apart.
    let s = seed as u32;
    for i in 0..4 {
        hash = (hash ^ ((s >> (8 * i)) & 0xFF)).wrapping_mul(FNV_PRIME);
    }

    hash ^= hash >> 15;
    hash.wrapping_mul(FNV_PRIME)
}

/// The edition a game prints for an id (a discovery id or a season year): 0 to the id's
/// [`content::headline_variant_count`] less one.
pub fn edition(seed: i32, id: &str) -> usize {
    let count = content::headline_variant_count(id).max(1) as u32;
    (hash(seed, id) % count) as usize
}

/// The headline pair a game prints for an id, its byline always filled: the chosen edition, the
/// given sub-head when the edition has none, and the paper's byline when the edition carries none
/// (set as [`byline_line`] sets it).
pub fn for_id(seed: i32, id: &str, title: &str, sub_head_fallback: &str) -> HeadlinePair {
    let pair = content::headline_for_edition(id, title, edition(seed, id) as i32);
    let sub_head = if pair.sub_head.trim().is_empty() {
        sub_head_fallback.to_owned()
    } else {
        pair.sub_head
    };
    let byline = pair.byline.unwrap_or_else(|| byline(seed, id).to_owned());
    HeadlinePair::new(pair.headline, sub_head, Some(byline_line(&byline)))
}

/// The edition of a discovery a game prints. A headline written on the card itself is its only
/// edition; otherwise the headline tables' edition, falling back on the short title and the card
/// text's first sentence.
pub fn for_discovery(seed: i32, card: &DiscoveryCard) -> HeadlinePair {
    if !card.headline.trim().is_empty() {
        let sub_head = if card.sub_head.trim().is_empty() {
            first_sentence(&card.card_text)
        } else {
            card.sub_head.clone()
        };
        return HeadlinePair::new(
            card.headline.clone(),
            sub_head,
            Some(byline_line(byline(seed, &card.id))),
        );
    }

    for_id(
        seed,
        &card.id,
        &short_title(&card.title),
        &first_sentence(&card.card_text),
    )
}

/// The edition of a season a game prints.
pub fn for_season(seed: i32, season: &SeasonCard) -> HeadlinePair {
    for_id(
        seed,
        &season.year,
        &season.title,
        &first_sentence(&season.story),
    )
}

/// The paper's byline for an edition that carries none, picked by the same hash (divided by 7)
/// from [`content::bylines`].
pub fn byline(seed: i32, id: &str) -> &'static str {
    let bylines = content::bylines();
    if bylines.is_empty() {
        return "From our correspondent at Warka";
    }

    &bylines[((hash(seed, id) / 7) % bylines.len() as u32) as usize]
}

/// A byline as the paper sets it under the headline: "By ..." in front unless it already opens
/// with "By " or "From " (in any case); empty for an empty byline.
pub fn byline_line(byline: &str) -> String {
    let text = byline.trim();
    if text.is_empty() {
        return String::new();
    }

    let lower = text.to_lowercase();
    if lower.starts_with("by ") || lower.starts_with("from ") {
        text.to_owned()
    } else {
        format!("By {text}")
    }
}

/// The first sentence of a text (the newspaper sub-head when the content gives none): up to the
/// first '.', '!' or '?' that ends the text or is followed by white space; the whole trimmed text
/// when there is none.
pub fn first_sentence(text: &str) -> String {
    let trimmed = text.trim();
    let chars: Vec<(usize, char)> = trimmed.char_indices().collect();
    for (k, &(i, c)) in chars.iter().enumerate() {
        if matches!(c, '.' | '!' | '?')
            && chars
                .get(k + 1)
                .is_none_or(|(_, next)| next.is_whitespace())
        {
            return trimmed[..i + c.len_utf8()].to_owned();
        }
    }

    trimmed.to_owned()
}

/// A title without the German name in parentheses (for headlines made from titles).
pub fn short_title(title: &str) -> String {
    match title.find(" (") {
        Some(open) if open > 0 => title[..open].to_owned(),
        _ => title.to_owned(),
    }
}

/// A season's effect as the presentation prints it: [`FINAL_SEASON_EFFECT_TEXT`] for the final
/// season, the card's own effect text otherwise.
pub fn effect_line(season: &SeasonCard) -> String {
    if season.effect == SeasonEffect::FinalSeason {
        FINAL_SEASON_EFFECT_TEXT.to_owned()
    } else {
        season.effect_text.clone()
    }
}

/// The date line of a season, such as "WARKA, IRAQ — WINTER 1930/31" ("1912/13" for an empty
/// year).
pub fn dateline(season_year: &str) -> String {
    let year = if season_year.trim().is_empty() {
        "1912/13"
    } else {
        season_year
    };
    format!("WARKA, IRAQ — WINTER {year}")
}

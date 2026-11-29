//! What the credits screen and the Kenney cards say: the Kenney packs (CC0), Kenney's links and
//! the music card.

/// The one-line credit shown on the title, the cards and the credits.
pub const CREDIT_LINE: &str = "Ships, sounds and planets by Kenney - kenney.nl - CC0";

/// The Kenney asset bundle's page (the cards' link, K / Y).
pub const BUNDLE_URL: &str = "https://kenney.itch.io/kenney-game-assets";

/// Kenney's site.
pub const KENNEY_SITE_URL: &str = "https://kenney.nl";

/// Kenney's Patreon page.
pub const PATREON_URL: &str = "https://www.patreon.com/kenney/";

/// The credit of every Kenney pack the game uses (from each pack's own licence text).
pub const PACK_CREDITS: [&str; 5] = [
    "Space Shooter (Remastered, plus fonts and sounds) by Kenney Vleugels (www.kenney.nl) - CC0",
    "Space Shooter Extension by Kenney Vleugels (Kenney.nl) - CC0",
    "Planets by Kenney (www.kenney.nl) - CC0",
    "Sci-Fi Sounds by Kenney (www.kenney.nl) - CC0",
    "Digital Audio by Kenney Vleugels (Kenney.nl) - CC0",
];

/// The music card's lines.
pub const MUSIC_LINES: [&str; 2] = [
    "Ten original pieces, rendered once from their MIDI scores and streamed from the backend",
    "Played through the CodeBrix.WebPlatform.GameEngine packages",
];

/// How a credits line is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CreditsLineStyle {
    /// A section heading.
    Heading,
    /// Ordinary text.
    Body,
    /// A link the player can open (clicked or tapped).
    Link,
    /// An empty line.
    Spacer,
}

/// One line of the credits screen.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CreditsLine {
    /// The text shown.
    pub text: String,
    /// How it is drawn.
    pub style: CreditsLineStyle,
    /// The address a link opens.
    pub url: Option<String>,
}

impl CreditsLine {
    /// A heading.
    pub fn heading(text: &str) -> CreditsLine {
        CreditsLine { text: text.to_string(), style: CreditsLineStyle::Heading, url: None }
    }

    /// A body line.
    pub fn body(text: &str) -> CreditsLine {
        CreditsLine { text: text.to_string(), style: CreditsLineStyle::Body, url: None }
    }

    /// A link.
    pub fn link(text: &str, url: &str) -> CreditsLine {
        CreditsLine { text: text.to_string(), style: CreditsLineStyle::Link, url: Some(url.to_string()) }
    }

    /// An empty line.
    pub fn spacer() -> CreditsLine {
        CreditsLine { text: String::new(), style: CreditsLineStyle::Spacer, url: None }
    }
}

/// The credits, top to bottom: the game, every Kenney pack, the Kenney links and the music card.
pub fn credits_lines() -> Vec<CreditsLine> {
    let mut lines = vec![
        CreditsLine::heading("BRIXINVADERS"),
        CreditsLine::body("A CodeBrix.WebPlatform game engine showcase"),
        CreditsLine::spacer(),
        CreditsLine::heading("ART AND SOUND"),
        CreditsLine::body(CREDIT_LINE),
    ];
    lines.extend(PACK_CREDITS.iter().map(|c| CreditsLine::body(c)));
    lines.push(CreditsLine::link("Kenney - kenney.nl", KENNEY_SITE_URL));
    lines.push(CreditsLine::link("Support Kenney on Patreon", PATREON_URL));
    lines.push(CreditsLine::link("Get the bundle: kenney.itch.io/kenney-game-assets", BUNDLE_URL));
    lines.push(CreditsLine::spacer());
    lines.push(CreditsLine::heading("MUSIC"));
    lines.extend(MUSIC_LINES.iter().map(|l| CreditsLine::body(l)));
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_credits_carry_every_pack_the_kenney_links_and_the_music_card() {
        let lines = credits_lines();
        for pack in PACK_CREDITS {
            assert!(lines.iter().any(|l| l.text == pack));
        }
        let links: Vec<&str> = lines.iter().filter_map(|l| l.url.as_deref()).collect();
        assert_eq!(links, vec![KENNEY_SITE_URL, PATREON_URL, BUNDLE_URL]);
        assert!(lines.iter().any(|l| l.style == CreditsLineStyle::Heading && l.text == "MUSIC"));
        assert!(lines.iter().filter(|l| l.style == CreditsLineStyle::Link).all(|l| l.url.is_some()));
    }
}

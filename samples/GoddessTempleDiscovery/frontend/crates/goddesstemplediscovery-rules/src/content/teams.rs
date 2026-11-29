//! Generated from the desktop game's `Catalog.Teams.cs` by a one-time conversion: every string is copied byte for
//! byte from the C# source, and the comments above the entries are the source's own. Edit both together.

use super::s;
use crate::cards::TeamProfile;

/// The TeamProfile entries, in the source's order.
pub(super) fn team_profiles() -> Vec<TeamProfile> {
    vec![
        // Motto from sheet 21 entry Q36 (Heinrich in Jordan 1932, p. 19)
        TeamProfile {
            id: s("reed-marsh-expedition"),
            name: s("The Reed Marsh Expedition"),
            art_key: s("team-reed-marsh"),
            colour: s("#2A4B8D"),
            motto: s("Dwelling-places of reeds"),
        },
        // Motto from sheet 21 entry Q46 (Heinrich 1936, Kleinfunde)
        TeamProfile {
            id: s("lapis-road-society"),
            name: s("The Lapis Road Society"),
            art_key: s("team-lapis-road"),
            colour: s("#B8322A"),
            motto: s("From the lands far beyond the Persian mountains"),
        },
        // Motto from sheet 21 entry Q85 (Selz, Getty 2019 ch. 39)
        TeamProfile {
            id: s("morning-star-mission"),
            name: s("The Morning Star Mission"),
            art_key: s("team-morning-star"),
            colour: s("#D9A441"),
            motto: s("The gleaming, rising Inanna"),
        },
        // Motto from sheet 21 entry Q88 (Selz, Getty 2019 ch. 39)
        TeamProfile {
            id: s("date-palm-trust"),
            name: s("The Date Palm Trust"),
            art_key: s("team-date-palm"),
            colour: s("#7A8A3A"),
            motto: s("The first fruits"),
        },
        // Motto from sheet 21 entry Q26 (Jordan 1932, pp. 32-33)
        TeamProfile {
            id: s("gatepost-fellowship"),
            name: s("The Gatepost Fellowship"),
            art_key: s("team-gatepost"),
            colour: s("#9C6B3C"),
            motto: s("Her symbol, the ring-bundle"),
        },
        // Motto from sheet 21 entry Q01 (Enheduanna, lines 123-24)
        TeamProfile {
            id: s("lion-of-uruk-society"),
            name: s("The Lion of Uruk Society"),
            art_key: s("team-lion-of-uruk"),
            colour: s("#2B2622"),
            motto: s("Greatly exalted like heaven"),
        },
        // Motto from sheet 21 entry Q07 (Jordan 1932, p. 23)
        TeamProfile {
            id: s("clay-tablet-circle"),
            name: s("The Clay Tablet Circle"),
            art_key: s("team-clay-tablet"),
            colour: s("#5B7BC4"),
            motto: s("When does culture begin at Uruk?"),
        },
        // Motto from sheet 21 entry B01 (Eanna, Selz, Getty 2019 ch. 39)
        TeamProfile {
            id: s("great-court-foundation"),
            name: s("The Great Court Foundation"),
            art_key: s("team-great-court"),
            colour: s("#C9BFA8"),
            motto: s("House of Heaven"),
        },
    ]
}

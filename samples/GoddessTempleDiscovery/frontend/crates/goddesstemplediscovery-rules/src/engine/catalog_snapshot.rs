use super::CardCatalog;
use crate::cards::{DiscoveryCard, FavorCard, SeasonCard, SpecialistCard, TabletCard, TeamProfile};
use crate::content;

/// A set of decks held by value; [`CatalogSnapshot::from_catalog`] copies the game's own content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogSnapshot {
    discoveries: Vec<DiscoveryCard>,
    tablets: Vec<TabletCard>,
    specialists: Vec<SpecialistCard>,
    seasons: Vec<SeasonCard>,
    favors: Vec<FavorCard>,
    teams: Vec<TeamProfile>,
    final_season_discovery_id: Option<String>,
}

impl CatalogSnapshot {
    /// The id the game's own Mask of Warka is looked up by first.
    pub const MASK_OF_WARKA_KEY: &'static str = "mask-of-warka";

    /// A snapshot of the given decks; `final_season_discovery_id` names the discovery the
    /// FinalSeason effect brings into the row, or `None`.
    pub fn new(
        discoveries: Vec<DiscoveryCard>,
        tablets: Vec<TabletCard>,
        specialists: Vec<SpecialistCard>,
        seasons: Vec<SeasonCard>,
        favors: Vec<FavorCard>,
        teams: Vec<TeamProfile>,
        final_season_discovery_id: Option<String>,
    ) -> CatalogSnapshot {
        CatalogSnapshot {
            discoveries,
            tablets,
            specialists,
            seasons,
            favors,
            teams,
            final_season_discovery_id,
        }
    }

    /// A snapshot of the game's own content in [`crate::content`]. Seasons are put in order of
    /// their [`SeasonCard::index`].
    ///
    /// Decision: the Mask of Warka is found as the discovery whose id or art key is
    /// "mask-of-warka", else the first whose id contains "mask"; none found means the FinalSeason
    /// effect brings nothing into the row.
    pub fn from_catalog() -> CatalogSnapshot {
        let discoveries = content::discoveries();
        let mask = discoveries
            .iter()
            .find(|d| d.id == Self::MASK_OF_WARKA_KEY || d.art_key == Self::MASK_OF_WARKA_KEY)
            .or_else(|| discoveries.iter().find(|d| d.id.contains("mask")));
        let mut seasons = content::seasons().to_vec();
        seasons.sort_by_key(|s| s.index);
        CatalogSnapshot::new(
            discoveries.to_vec(),
            content::tablets().to_vec(),
            content::specialists().to_vec(),
            seasons,
            content::favors().to_vec(),
            content::teams().to_vec(),
            mask.map(|m| m.id.clone()),
        )
    }
}

impl CardCatalog for CatalogSnapshot {
    fn discoveries(&self) -> &[DiscoveryCard] {
        &self.discoveries
    }

    fn tablets(&self) -> &[TabletCard] {
        &self.tablets
    }

    fn specialists(&self) -> &[SpecialistCard] {
        &self.specialists
    }

    fn seasons(&self) -> &[SeasonCard] {
        &self.seasons
    }

    fn favors(&self) -> &[FavorCard] {
        &self.favors
    }

    fn teams(&self) -> &[TeamProfile] {
        &self.teams
    }

    fn final_season_discovery_id(&self) -> Option<&str> {
        self.final_season_discovery_id.as_deref()
    }
}

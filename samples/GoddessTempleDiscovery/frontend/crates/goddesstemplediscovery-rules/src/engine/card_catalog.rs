use crate::cards::{DiscoveryCard, FavorCard, SeasonCard, SpecialistCard, TabletCard, TeamProfile};

/// The decks a game is dealt from (the desktop `ICardCatalog`). [`super::CatalogSnapshot::from_catalog`]
/// reads the game's own content; a test or a variant of the game may supply its own decks.
pub trait CardCatalog {
    /// The Site deck's cards.
    fn discoveries(&self) -> &[DiscoveryCard];

    /// The Tablet deck's cards.
    fn tablets(&self) -> &[TabletCard];

    /// The Expedition deck's cards (copies included).
    fn specialists(&self) -> &[SpecialistCard];

    /// The seasons, in play order.
    fn seasons(&self) -> &[SeasonCard];

    /// The Favor deck's cards.
    fn favors(&self) -> &[FavorCard];

    /// The team profiles seats may choose.
    fn teams(&self) -> &[TeamProfile];

    /// The id of the discovery the FinalSeason effect brings into the Site Row if it has not
    /// appeared (the Mask of Warka), or `None` for none.
    fn final_season_discovery_id(&self) -> Option<&str>;
}

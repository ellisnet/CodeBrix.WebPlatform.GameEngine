named_enum! {
    /// The four kinds of knowledge a Tablet card teaches.
    pub enum TabletKind {
        /// Holy Inanna Herself.
        Goddess,
        /// The Sumerian pantheon and the heroes of Uruk.
        Pantheon,
        /// Sumerian culture, craft and daily life.
        Culture,
        /// The timeline of the city and the texts of Sumer.
        Timeline,
    }
}

/// One Tablet card: a piece of knowledge worth points at the end, collectable in sets of the four
/// kinds, or spent once for +2 on a dig. Everything on it is documented;
/// [`sources`](Self::sources) says where.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TabletCard {
    /// A stable kebab-case identifier, unique across the deck.
    pub id: String,
    /// The kind of knowledge.
    pub kind: TabletKind,
    /// The title.
    pub title: String,
    /// The key of the vector art drawn on the card face.
    pub art_key: String,
    /// A short cuneiform line shown on the face (may be empty).
    pub cuneiform: String,
    /// The transliteration and meaning of [`cuneiform`](Self::cuneiform) (may be empty).
    pub cuneiform_reading: String,
    /// Two to four plain sentences read on the card.
    pub card_text: String,
    /// The fuller account shown in the inspector and the Field Journal.
    pub long_text: String,
    /// A short quotation from an ancient text or an excavator (may be empty).
    pub quote: String,
    /// Who said or wrote [`quote`](Self::quote), and where (may be empty).
    pub quote_attribution: String,
    /// How to say the names on the card (may be empty).
    pub pronunciation: String,
    /// The sources the texts rest on.
    pub sources: String,
}

impl TabletCard {
    /// The points a Tablet is worth at the end of the game.
    pub const POINT_VALUE: i32 = 2;

    /// The bonus a Tablet adds to one dig when it is spent.
    pub const DIG_BONUS: i32 = 2;
}

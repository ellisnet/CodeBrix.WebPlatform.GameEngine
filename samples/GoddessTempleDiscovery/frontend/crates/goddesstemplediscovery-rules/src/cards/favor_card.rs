named_enum! {
    /// What a Favor of the Goddess grants.
    pub enum FavorEffect {
        /// Roll a third die next turn and keep the best two.
        ExtraDieNextTurn,
        /// Draw a Tablet now.
        FreeTablet,
        /// Gain a Worker now.
        FreeWorker,
        /// Survey now, free.
        FreeSurvey,
        /// +2 on the next dig this turn or next.
        PlusTwoNextDig,
        /// Recruit from the Expedition Row now at one less.
        RecruitDiscount,
        /// Score one point now.
        OnePoint,
        /// The hand limit does not apply at the end of this turn.
        NoHandLimit,
    }
}

/// A Favor card, drawn on doubles: a small gift and one true line about Holy Inanna.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FavorCard {
    /// A stable kebab-case identifier.
    pub id: String,
    /// The title.
    pub title: String,
    /// The gift.
    pub effect: FavorEffect,
    /// The gift in the players' words.
    pub effect_text: String,
    /// One true line about Her.
    pub fact: String,
    /// The key of the vector art.
    pub art_key: String,
    /// The sources the fact rests on.
    pub sources: String,
}

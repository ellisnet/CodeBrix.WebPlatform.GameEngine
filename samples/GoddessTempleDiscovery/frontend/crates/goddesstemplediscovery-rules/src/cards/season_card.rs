named_enum! {
    /// The one effect a Season card applies to every team for that season. The twelve Season
    /// cards are not shuffled: one flips each season, in order.
    pub enum SeasonEffect {
        /// No effect; the story only.
        None,
        /// Every team has one free survey for the season.
        FreeSurvey,
        /// Every team gains one Worker.
        GainWorker,
        /// Kassite and Old Babylonian sites (tier 3) cost one less.
        KassiteCheaper,
        /// Deep sounding sites (tier 9) cost one less.
        DeepCheaper,
        /// Every team may re-roll one die once this season.
        RerollOnce,
        /// Study draws two Tablets.
        StudyDrawsTwo,
        /// Recruit costs one less.
        RecruitCheaper,
        /// At most two Workers may be spent on one dig.
        WorkersCapped,
        /// Every report published this season scores one more.
        PublishBonus,
        /// The final season: the Mask enters the Site Row if it has not appeared; nothing is
        /// published automatically, so finds left in the crates score half.
        FinalSeason,
    }
}

/// One of the twelve campaigns the game is played through, with its true story.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeasonCard {
    /// 0 to 11, in order.
    pub index: usize,
    /// The campaign winter, such as "1930/31".
    pub year: String,
    /// A short title for the season.
    pub title: String,
    /// Who directed the excavation that winter.
    pub director: String,
    /// Two to four plain sentences shown when the season begins.
    pub story: String,
    /// The fuller account for the inspector and the Field Journal.
    pub long_story: String,
    /// The effect on play.
    pub effect: SeasonEffect,
    /// The effect in the players' words.
    pub effect_text: String,
    /// The key of the vector art for the season.
    pub art_key: String,
    /// The sources the story rests on.
    pub sources: String,
    /// The front-page banner headline for the season, in capitals; empty unless the card carries
    /// its own (the headlines normally come from [`crate::content::headline_for`]).
    pub headline: String,
    /// The sub-head under the banner; empty unless the card carries its own.
    pub sub_head: String,
}

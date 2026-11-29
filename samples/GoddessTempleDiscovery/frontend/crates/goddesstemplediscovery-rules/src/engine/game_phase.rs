named_enum! {
    /// Where the current turn stands.
    pub enum GamePhase {
        /// A Season card has just flipped and its effect applied; the season's first team has not
        /// rolled yet. The only legal action is the roll, exactly as in [`GamePhase::AwaitRoll`].
        SeasonStart,
        /// A turn has begun and the team must roll.
        AwaitRoll,
        /// The dice are rolled; the team digs, recruits, studies, surveys, publishes, or ends the turn.
        Spend,
        /// The team ended its turn over the hand limit and must discard (one discard per card).
        TurnEnd,
        /// The last season has ended and the final scores stand.
        GameOver,
    }
}

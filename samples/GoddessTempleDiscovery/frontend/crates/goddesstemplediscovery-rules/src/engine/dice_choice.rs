named_enum! {
    /// Which die an action spends, or both together as one sum.
    pub enum DiceChoice {
        /// The first die (the first of the two kept dice when three were rolled).
        DieA,
        /// The second die.
        DieB,
        /// Both dice together, their values summed.
        Both,
    }
}

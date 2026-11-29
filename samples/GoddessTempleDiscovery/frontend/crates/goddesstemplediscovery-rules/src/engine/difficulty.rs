named_enum! {
    /// The difficulty chosen at setup: it shifts every Dig Number.
    pub enum Difficulty {
        /// Every Dig Number is one less.
        Easy,
        /// Dig Numbers as printed.
        Standard,
        /// Every Dig Number is one more.
        Hard,
    }
}

impl Default for Difficulty {
    /// [`Difficulty::Standard`].
    fn default() -> Difficulty {
        Difficulty::Standard
    }
}

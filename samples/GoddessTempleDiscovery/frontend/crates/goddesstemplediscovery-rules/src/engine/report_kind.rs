named_enum! {
    /// The kind of a Preliminary Report, which sets the bonus it adds to the cards' printed points.
    pub enum ReportKind {
        /// No bonus.
        Plain,
        /// Every card from the same period: +1 per card.
        Stratigraphy,
        /// A run of three or more consecutive periods: +2 per card.
        Sequence,
    }
}

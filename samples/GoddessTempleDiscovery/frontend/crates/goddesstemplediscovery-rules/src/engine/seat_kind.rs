named_enum! {
    /// Who plays a seat.
    pub enum SeatKind {
        /// A person at the table.
        Human,
        /// A computer team driven by [`crate::brains::ComputerBrain`].
        Computer,
    }
}

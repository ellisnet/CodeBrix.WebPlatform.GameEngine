named_enum! {
    /// The periods of Uruk's history, in order, as the Getty chronological table divides them. The
    /// order matters: a sequence report needs consecutive periods in this order.
    pub enum Period {
        /// Ubaid period, sixth to fifth millennium BCE; Eanna levels XVIII to XVI.
        Ubaid,
        /// Ubaid transitional period, end of the fifth millennium BCE; levels XV to XIII.
        UbaidTransition,
        /// Early Uruk period, about 4000 to 3800 BCE; levels XII to X.
        EarlyUruk,
        /// Middle Uruk period, about 3800 to 3500 BCE; levels IX to VII.
        MiddleUruk,
        /// Late Uruk period, about 3500 to 3300 BCE; levels VI to IV. Monumental architecture, writing.
        LateUruk,
        /// Jemdet Nasr period, about 3300 to 3000 BCE; level III.
        JemdetNasr,
        /// Early Dynastic periods I to III, about 3000 to 2340 BCE; level I.
        EarlyDynastic,
        /// Akkadian period, about 2340 to 2200 BCE.
        Akkadian,
        /// Third Dynasty of Ur, about 2112 to 2004 BCE; Ur-Nammu's ziggurat.
        UrIII,
        /// Old Babylonian period, about 2025 to 1595 BCE; Sin-kashid.
        OldBabylonian,
        /// Middle Babylonian (Kassite) period, about 1650 to 1157 BCE; Karaindash.
        Kassite,
        /// Second Dynasty of Isin and the Assyrian kings, 1125 to 625 BCE.
        IsinIIAndAssyria,
        /// Neo-Babylonian period, 625 to 539 BCE; Nebuchadnezzar II, Nabonidus.
        NeoBabylonian,
        /// Achaemenid period, 538 to 332 BCE; Cyrus the Great.
        Achaemenid,
        /// Seleucid period, 332 to 141 BCE; the Resh and Eshgal sanctuaries.
        Seleucid,
        /// Parthian period, 141 BCE to 224 CE.
        Parthian,
        /// Sassanian period, 224 to 634 CE; Uruk abandoned in the early fourth century.
        Sassanian,
        /// The Arab conquest; the battle for al-Warka in 634 CE.
        ArabConquest,
        /// The Euphrates shifts west and the land empties, which preserved the ruins.
        EuphratesShifts,
    }
}

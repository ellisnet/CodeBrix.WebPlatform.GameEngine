//! Generated from the desktop game's `Catalog.Favors.cs` by a one-time conversion: every string is copied byte for
//! byte from the C# source, and the comments above the entries are the source's own. Edit both together.

use super::s;
use crate::cards::{FavorCard, FavorEffect};

/// The FavorCard entries, in the source's order.
pub(super) fn favor_cards() -> Vec<FavorCard> {
    vec![
        // Sheet 19 Part A, entry A1 (Her name, Mistress of Heaven)
        FavorCard {
            id: s("favor-mistress-of-heaven"),
            title: s("Mistress of Heaven"),
            effect: FavorEffect::ExtraDieNextTurn,
            effect_text: s("Next turn, roll a third die and keep the best two."),
            fact: s("Even in ancient times, the name Inanna was understood as short for Nin-an-ak, “Mistress of Heaven.”"),
            art_key: s("deity-inanna"),
            sources: s("Getty 2019 ch. 9 (Zgoll); ch. 39 (Selz); sheet 19 entry A1"),
        },

        // Sheet 19 Part A, entry A2 (the reed bundle)
        FavorCard {
            id: s("favor-the-reed-bundle"),
            title: s("The Reed Bundle"),
            effect: FavorEffect::FreeTablet,
            effect_text: s("Draw a Tablet now."),
            fact: s("Holy Inanna's name is written with a sign that began as a bundle of reeds, found on the very earliest clay tablets of Uruk."),
            art_key: s("symbol-reed-bundle-gatepost"),
            sources: s("Getty 2019 ch. 11, figs. 11.2, 11.3; ch. 39 (Selz); sheet 19 entry A2"),
        },

        // Sheet 19 Part A, entry A3 (Venus and the number 15)
        FavorCard {
            id: s("favor-the-number-fifteen"),
            title: s("Half of Thirty"),
            effect: FavorEffect::FreeWorker,
            effect_text: s("Gain a Worker now."),
            fact: s("Holy Inanna is seen in the planet Venus. Her father the moon god has the number 30, and She has half of it, 15."),
            art_key: s("deity-inanna-venus"),
            sources: s("Getty 2019 ch. 9 (Zgoll), “Astral Manifestation”; sheet 19 entry A3"),
        },

        // Sheet 19 Part A, entry A4 (the rising, setting and overhead Inanna)
        FavorCard {
            id: s("favor-the-rising-inanna"),
            title: s("The Rising Inanna"),
            effect: FavorEffect::FreeSurvey,
            effect_text: s("Survey now, free."),
            fact: s("The oldest texts from Eanna name a rising Inanna, a setting Inanna and an Inanna directly above, as Venus moves through the sky."),
            art_key: s("symbol-venus-morning"),
            sources: s("Getty 2019 ch. 39 (Selz) p. 215, citing Szarzyńska 1993 and Steinkeller 2002; sheet 19 entry A4"),
        },

        // Sheet 19 Part A, entry A6 (war and the lion)
        FavorCard {
            id: s("favor-the-lion"),
            title: s("She Rides the Lion"),
            effect: FavorEffect::PlusTwoNextDig,
            effect_text: s("+2 on your next dig, this turn or next."),
            fact: s("As a Goddess of battle, Holy Inanna carries maces and stands upon a lion."),
            art_key: s("deity-inanna-warrior"),
            sources: s("Getty 2019 ch. 9 (Zgoll), “Warfare and the Protection of Life,” fig. 9.5; sheet 19 entry A6"),
        },

        // Sheet 19 Part A, entry A7 (the Uruk Vase)
        FavorCard {
            id: s("favor-the-uruk-vase"),
            title: s("Gifts at Her Door"),
            effect: FavorEffect::RecruitDiscount,
            effect_text: s("Recruit from the Expedition Row now, at one less."),
            fact: s("The Uruk Vase is read from the bottom up: water, grain, sheep, men carrying gifts, and at the top the Goddess at Her door."),
            art_key: s("symbol-flowing-vase"),
            sources: s("Getty 2019 ch. 9 (Zgoll), figs. 9.1, 9.9; ch. 39 (Selz); sheet 19 entry A7"),
        },

        // Sheet 19 Part A, entry A8 (the Lady of Warka)
        FavorCard {
            id: s("favor-the-lady-of-warka"),
            title: s("The Lady of Warka"),
            effect: FavorEffect::OnePoint,
            effect_text: s("Score one point now."),
            fact: s("The Lady of Warka, a life-size stone face more than 5,000 years old, is suspected to show Holy Inanna."),
            art_key: s("hero-lady-of-uruk"),
            sources: s("Getty 2019 ch. 11, fig. 11.1; ch. 14; ch. 39 (Selz); sheet 19 entry A8"),
        },

        // Sheet 19 Part A, entry A9 (the Descent to the Netherworld)
        FavorCard {
            id: s("favor-the-descent"),
            title: s("The Descent"),
            effect: FavorEffect::NoHandLimit,
            effect_text: s("The hand limit does not apply at the end of this turn."),
            fact: s("In an old Sumerian story, Holy Inanna goes down to the land of the dead, and some scholars link Her return to Venus shining again."),
            art_key: s("deity-inanna-descending"),
            sources: s("Getty 2019 ch. 9 (Zgoll); sheet 19 entry A9"),
        },

        // Sheet 19 Part A, entry A10 (the divine powers, me)
        FavorCard {
            id: s("favor-the-divine-powers"),
            title: s("The Divine Powers"),
            effect: FavorEffect::ExtraDieNextTurn,
            effect_text: s("Next turn, roll a third die and keep the best two."),
            fact: s("The story “Inanna and Enki” tells of the divine powers, the me, that Holy Inanna brings home to Her city."),
            art_key: s("symbol-me-tablet"),
            sources: s("Getty 2019 ch. 9 (Zgoll), “The Goddess and Her Name”; sheet 19 entry A10"),
        },

        // Sheet 19 Part A, entry A11 (the House of Heaven)
        FavorCard {
            id: s("favor-house-of-heaven"),
            title: s("House of Heaven"),
            effect: FavorEffect::FreeTablet,
            effect_text: s("Draw a Tablet now."),
            fact: s("Her temple is Eanna, “House of Heaven,” and a myth says brave Inanna carries the model of a heavenly house down to earth."),
            art_key: s("symbol-ziggurat-glyph"),
            sources: s("Getty 2019 ch. 9 (Zgoll); ch. 39 (Selz); sheet 19 entry A11"),
        },

        // Sheet 19 Part A, entry A12 (the Sacred Marriage and Dumuzi)
        FavorCard {
            id: s("favor-the-shepherd"),
            title: s("The Shepherd's Bride"),
            effect: FavorEffect::FreeWorker,
            effect_text: s("Gain a Worker now."),
            fact: s("Holy Inanna's partner is Dumuzi, a shepherd god, whose part the king takes in a great festival; scholars still argue about how it was held."),
            art_key: s("deity-dumuzi"),
            sources: s("Getty 2019 ch. 9 (Zgoll), “Rituals for the (City-)State”; ch. 39 (Selz); sheet 19 entry A12"),
        },

        // Sheet 19 Part A, entry A13 (Enheduanna)
        FavorCard {
            id: s("favor-enheduanna"),
            title: s("The First Author"),
            effect: FavorEffect::FreeSurvey,
            effect_text: s("Survey now, free."),
            fact: s("Enheduanna, daughter of King Sargon and high priestess of the moon god at Ur, wrote a hymn to Holy Inanna in the 23rd century BCE; she is the first author in the world known by name."),
            art_key: s("hero-enheduanna"),
            sources: s("Getty 2019 ch. 9 (Zgoll), fig. 9.4, note 6; sheet 19 entry A13"),
        },

        // Sheet 19 Part A, entry A14 (Her cult beyond Uruk)
        FavorCard {
            id: s("favor-everywhere-honored"),
            title: s("Honored Everywhere"),
            effect: FavorEffect::PlusTwoNextDig,
            effect_text: s("+2 on your next dig, this turn or next."),
            fact: s("A list of holy places in Babylon names 180 shrines to Ishtar, beside 43 cult centres of the great gods."),
            art_key: s("symbol-eight-pointed-star"),
            sources: s("Getty 2019 ch. 9 (Zgoll), “Global Authority”; sheet 19 entry A14"),
        },

        // Sheet 19 Part A, entry A15 (raised hands on the rooftops)
        FavorCard {
            id: s("favor-raised-hands"),
            title: s("Raised Hands"),
            effect: FavorEffect::RecruitDiscount,
            effect_text: s("Recruit from the Expedition Row now, at one less."),
            fact: s("When Venus shines, families climb onto their rooftops and raise their hands to catch the Goddess's gaze."),
            art_key: s("symbol-raised-hands-prayer"),
            sources: s("Getty 2019 ch. 9 (Zgoll), “Rituals for Home and Family,” fig. 9.12; sheet 19 entry A15"),
        },

        // Sheet 19 Part A, entry A16 (the Eshgal and Nanaya)
        FavorCard {
            id: s("favor-the-eshgal"),
            title: s("The Eshgal"),
            effect: FavorEffect::OnePoint,
            effect_text: s("Score one point now."),
            fact: s("In the Seleucid age Uruk builds Holy Inanna the Eshgal, a huge baked-brick temple She shares with the goddess Nanaya."),
            art_key: s("deity-nanaya"),
            sources: s("Getty 2019 ch. 12 (van Ess); ch. 35, fig. 35.6; sheet 19 entry A16"),
        },

        // Sheet 19 Part A, entry A5 (love and fertility)
        FavorCard {
            id: s("favor-never-tired"),
            title: s("She Never Tires"),
            effect: FavorEffect::NoHandLimit,
            effect_text: s("The hand limit does not apply at the end of this turn."),
            fact: s("Holy Inanna is the Goddess of love and new life, and people hope Her power of fertility will never run out."),
            art_key: s("deity-inanna-of-love"),
            sources: s("Getty 2019 ch. 9 (Zgoll), “The Goddess and Her Power”; ch. 1; ch. 37; sheet 19 entry A5"),
        },
    ]
}

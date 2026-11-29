//! Generated from the desktop game's `Catalog.Headlines2.cs` by a one-time conversion: every string is copied byte for
//! byte from the C# source, and the comments above the entries are the source's own. Edit both together.

use std::collections::HashMap;

use super::HeadlinePair;
use super::{hp, s};

/// The first edition and the further editions for the second-pass discoveries.
pub(super) fn add_second_pass_headlines(
    table: &mut HashMap<String, HeadlinePair>,
    variants: &mut HashMap<String, Vec<HeadlinePair>>,
) {
    // eshgal-cult-statue (tier 1)
    table.insert(
        s("eshgal-cult-statue"),
        hp(
            "HOLY STATUE OF ISHTAR FOUND IN HER TEMPLE",
            "A burnt fig-wood torso lay beside the Eshgal's main pedestal: the only Babylonian cult statue ever dug up.",
            Some("From our correspondent at the dig"),
        ),
    );

    variants.insert(
        s("eshgal-cult-statue"),
        vec![
            hp(
                "THE GODDESS HERSELF, CARVED IN FIG WOOD!",
                "Her robe falls in wavy strips, and once, the museum believes, precious metal and gems covered Her wooden body.",
                Some("From our society editor"),
            ),
            hp(
                "ONLY EXCAVATED BABYLONIAN CULT IMAGE IDENTIFIED",
                "A pegged fig-wood torso, 32 centimeters high, survived the temple fire; the museum says it probably shows Ishtar.",
                Some("From the Society's scientific correspondent"),
            ),
        ],
    );

    // gareus-temple (tier 1)
    table.insert(
        s("gareus-temple"),
        hp(
            "TEMPLE OF AN UNKNOWN GOD, DATED 111",
            "A Greek decree found beside it gives the year in which Uruk raised a temple to the god Gareus.",
            Some("By wire from Baghdad"),
        ),
    );

    variants.insert(
        s("gareus-temple"),
        vec![
            hp(
                "GREEK COLUMNS IN THE CITY OF THE GODDESS",
                "Uruk's last builders borrowed the graceful style of Greece and Rome for a little temple to a mysterious god.",
                Some("From our lady correspondent at the Berlin museum"),
            ),
            hp(
                "GAREUS TEMPLE DATED BY GREEK INSCRIPTION",
                "The Getty volume places the building in the east of the city in one chapter and the south in another.",
                Some("From our science correspondent"),
            ),
        ],
    );

    // gareus-sea-dragon-brick (tier 1)
    table.insert(
        s("gareus-sea-dragon-brick"),
        hp(
            "WINGED SEA DRAGON ON A TEMPLE BRICK",
            "A relief brick from the blind arches of the Gareus temple shows a dragon of the sea, wings spread.",
            Some("From our special correspondent at Warka"),
        ),
    );

    variants.insert(
        s("gareus-sea-dragon-brick"),
        vec![
            hp(
                "A DRAGON GUARDS THE LAST TEMPLE OF URUK",
                "Molded in baked clay, the winged beast once looked down from the arches of the temple front.",
                Some("From our correspondent among the antiquities"),
            ),
            hp(
                "RELIEF IMPOST FROM LATE PARTHIAN FAÇADE",
                "The museum dates the dragon fragment, 21.5 centimeters wide, to 111 CE, the year of the Greek decree.",
                Some("From the Society's correspondent for antiquities"),
            ),
        ],
    );

    // nikarchos-inscription (tier 1)
    table.insert(
        s("nikarchos-inscription"),
        hp(
            "GOVERNOR REBUILDS THE SKY GOD'S TEMPLE",
            "Anu-uballit Nikarchos records new gates, seven courtyards and a gold crown for the Resh in 244 BCE.",
            Some("From our Berlin correspondent"),
        ),
    );

    variants.insert(
        s("nikarchos-inscription"),
        vec![
            hp(
                "THE GODS MOVE INTO THEIR NEW HOME!",
                "On a spring day the sky god Anu and his wife Antu took their seats in their shrine forever.",
                Some("From our society correspondent abroad"),
            ),
            hp(
                "SELEUCID BUILDING TEXT DATED TO APRIL 244",
                "Oracc gives 18 April 244 BCE for the gods' entry; the Getty volume prefers the year 243.",
                Some("From our correspondent at the museum stores"),
            ),
        ],
    );

    // kephalon-bricks (tier 1)
    table.insert(
        s("kephalon-bricks"),
        hp(
            "KEPHALON STAMPS HIS NAME ON THE RESH",
            "A second Anu-uballit rebuilt the rooms of Anu and Antu and put his inscription on baked bricks.",
            Some("By cable from Basra"),
        ),
    );

    variants.insert(
        s("kephalon-bricks"),
        vec![
            hp(
                "CEDAR DOORS FOR THE GODS OF HEAVEN",
                "Kephalon brought cedars from a strong mountain to roof the shrines of the sky god and his wife.",
                Some("Notes from the drawing rooms of Berlin"),
            ),
            hp(
                "STAMPED BRICKS DATED TO SELEUCID YEAR 110",
                "Oracc gives 202 BCE for the text; Berlin dates its stamped bricks variously, from 201 BCE onward.",
                Some("From the Society's correspondent for ancient languages"),
            ),
        ],
    );

    // seleucid-royal-bullae (tier 1)
    table.insert(
        s("seleucid-royal-bullae"),
        hp(
            "A KING'S FACE PRESSED INTO CLAY",
            "A sealing from Seleucid Uruk shows King Antiochus IV with rays around his head and Greek letters beside him.",
            Some("From our correspondent in the Eanna trenches"),
        ),
    );

    variants.insert(
        s("seleucid-royal-bullae"),
        vec![
            hp(
                "THE STRING IS STILL INSIDE!",
                "Bits of the cord that tied a lost document survive in the little clay seal of a Seleucid king.",
                Some("From our society editor"),
            ),
            hp(
                "SELEUCID BULLAE BEAR ROYAL PORTRAITS",
                "Impressions of Antiochus IV and Demetrios I survive on sealings once fastened to papyrus or parchment documents.",
                Some("From the Society's scientific correspondent"),
            ),
        ],
    );

    // star-distance-tablet (tier 1)
    table.insert(
        s("star-distance-tablet"),
        hp(
            "PRIESTS MEASURE THE SPACE BETWEEN STARS",
            "A clay tablet from Seleucid Uruk names constellations and lists the distances between single stars.",
            Some("From our correspondent at the dig"),
        ),
    );

    variants.insert(
        s("star-distance-tablet"),
        vec![
            hp(
                "THE NIGHT SKY WRITTEN IN CLAY",
                "Uruk's star-watchers kept a calendar for the sign of the Lion and charted the heavens line by line.",
                Some("From our lady correspondent at the Berlin museum"),
            ),
            hp(
                "SELEUCID STAR-DISTANCE LIST IN BERLIN",
                "VAT 16436, inscribed on front, back and edge, joins a zodiac calendar of about 200 BCE.",
                Some("From our science correspondent"),
            ),
        ],
    );

    // last-dated-tablets (tier 1)
    table.insert(
        s("last-dated-tablets"),
        hp(
            "LAST DATED TABLETS OF URUK IDENTIFIED",
            "A contract of 108 BCE and a sky diary of 99 to 97 BCE close three thousand years of writing.",
            Some("By wire from Baghdad"),
        ),
    );

    variants.insert(
        s("last-dated-tablets"),
        vec![
            hp(
                "FAREWELL TO THE WEDGE-WRITING OF URUK",
                "Only a handful of priests still kept the old script alive for the ancient gods.",
                Some("From our correspondent among the antiquities"),
            ),
            hp(
                "TERMINAL DATES FOR URUK CUNEIFORM: 108 AND 97",
                "Potts names the city's latest securely dated texts; the last dated cuneiform tablet anywhere comes from 75 CE.",
                Some("From the Society's correspondent for antiquities"),
            ),
        ],
    );

    // frehat-en-nufeji-tumuli (tier 1)
    table.insert(
        s("frehat-en-nufeji-tumuli"),
        hp(
            "GREEK-STYLE TOMBS FOUND NORTH OF URUK",
            "Two burial mounds held the burned remains of Seleucid nobles, with gifts laid beside them.",
            Some("From our special correspondent at Warka"),
        ),
    );

    variants.insert(
        s("frehat-en-nufeji-tumuli"),
        vec![
            hp(
                "NOBLES OF URUK SLEEP IN GRAND MOUNDS",
                "Uruk's highest families chose Greek fashions even in death, far from the crowded city.",
                Some("From our society correspondent abroad"),
            ),
            hp(
                "CREMATION TUMULI BESIDE BABYLONIAN POT GRAVES",
                "Hellenistic and Babylonian burial customs existed side by side in Seleucid Uruk, the Getty volume reports.",
                Some("From our correspondent at the museum stores"),
            ),
        ],
    );

    // loftus-parthian-plaster (tier 1)
    table.insert(
        s("loftus-parthian-plaster"),
        hp(
            "ENGLISHMAN'S 1853 FINDS FROM PARTHIAN HOUSES",
            "William Loftus dug Uruk's top layers and sent painted wall plaster to the British Museum.",
            Some("From our Berlin correspondent"),
        ),
    );

    variants.insert(
        s("loftus-parthian-plaster"),
        vec![
            hp(
                "PAINTED WALLS OF URUK'S LAST GRAND HOUSES",
                "The fine villas of the Parthian age had painted plaster walls, as Loftus's fragments show.",
                Some("Notes from the drawing rooms of Berlin"),
            ),
            hp(
                "LOFTUS'S PLASTER: SOURCES SPLIT ON 1853 OR 1854",
                "The Getty volume dates his three-month stay to 1853; some library files give 1854 for his excavation.",
                Some("From the Society's correspondent for ancient languages"),
            ),
        ],
    );

    // bit-akitu (tier 1)
    table.insert(
        s("bit-akitu"),
        hp(
            "NEW YEAR HOUSE STANDS OUTSIDE THE WALLS",
            "The Babylonian spring festival was celebrated in a holy building northeast of the city.",
            Some("By cable from Basra"),
        ),
    );

    variants.insert(
        s("bit-akitu"),
        vec![
            hp(
                "WHERE URUK GREETED THE SPRING",
                "Far from the crowded temples, a festival house welcomed the New Year at the equinox.",
                Some("From our society editor"),
            ),
            hp(
                "AKITU HOUSE AMONG SELEUCID SACRAL COMPLEXES",
                "The German Archaeological Institute's visualisation project reconstructed it beside the Resh and the Irigal.",
                Some("From the Society's scientific correspondent"),
            ),
        ],
    );

    // venus-hymn-tablet (tier 1)
    table.insert(
        s("venus-hymn-tablet"),
        hp(
            "HYMN TO THE GODDESS AS VENUS",
            "A Seleucid tablet from Uruk sings to Ishtar, the later name of Holy Inanna, shining as the planet Venus.",
            Some("From our correspondent in the Eanna trenches"),
        ),
    );

    variants.insert(
        s("venus-hymn-tablet"),
        vec![
            hp(
                "SHE SHINES AS THE EVENING STAR",
                "Even in Uruk's last centuries, scribes copied songs to the Goddess who lights the sky.",
                Some("From our lady correspondent at the Berlin museum"),
            ),
            hp(
                "LOUVRE TABLET AO 6458: ISHTAR AS VENUS",
                "The Getty volume publishes the Seleucid hymn among the evidence for Her astral form.",
                Some("From our science correspondent"),
            ),
        ],
    );

    // walnut-calf-dagger (tier 2)
    table.insert(
        s("walnut-calf-dagger"),
        hp(
            "WOODEN DAGGER WITH A CALF'S HEAD FOUND",
            "A walnut dagger came out of a Babylonian grave made of two clay pots, 2,800 years old.",
            Some("From our correspondent at the dig"),
        ),
    );

    variants.insert(
        s("walnut-calf-dagger"),
        vec![
            hp(
                "A CALF CARVED IN WALNUT FOR THE GRAVE",
                "Someone of old Uruk was laid to rest with a finely carved wooden dagger.",
                Some("From our correspondent among the antiquities"),
            ),
            hp(
                "WALNUT DAGGER W 21731,1 FROM A POT BURIAL",
                "The Getty caption calls the grave Neo-Babylonian and dates it to the eighth century BCE.",
                Some("From the Society's correspondent for antiquities"),
            ),
        ],
    );

    // double-pot-grave-bronzes (tier 2)
    table.insert(
        s("double-pot-grave-bronzes"),
        hp(
            "BRONZE BOWL AND CUP IN A POT GRAVE",
            "Grave goods were found exactly where they were placed, before the bent leg of the dead.",
            Some("By wire from Baghdad"),
        ),
    );

    variants.insert(
        s("double-pot-grave-bronzes"),
        vec![
            hp(
                "A RIVETED BOWL BESIDE THE SLEEPER",
                "A bronze bowl with a little cup inside lay by the bent leg of someone buried in two pots.",
                Some("From our society correspondent abroad"),
            ),
            hp(
                "GRAVE GOODS RECORDED IN POSITION",
                "The museum notes the cup stood within the bowl, before the flexed left lower leg of the burial.",
                Some("From our correspondent at the museum stores"),
            ),
        ],
    );

    // childrens-grave-necklaces (tier 2)
    table.insert(
        s("childrens-grave-necklaces"),
        hp(
            "BEADED NECKLACES IN CHILDREN'S GRAVES",
            "Carnelian, agate and lapis beads were laid with Uruk's young dead, one string with a frog pendant.",
            Some("From our special correspondent at Warka"),
        ),
    );

    variants.insert(
        s("childrens-grave-necklaces"),
        vec![
            hp(
                "TINY FROG CHARM FOR A CHILD OF URUK",
                "Little ones of old Uruk were laid to rest with necklaces of shining stone.",
                Some("Notes from the drawing rooms of Berlin"),
            ),
            hp(
                "CHILD BURIALS YIELD MIXED-STONE NECKLACES",
                "The museum lists carnelian, agate, rock crystal, lapis lazuli, limestone and Egyptian blue beads.",
                Some("From the Society's correspondent for ancient languages"),
            ),
        ],
    );

    // clay-camels (tier 2)
    table.insert(
        s("clay-camels"),
        hp(
            "BRANDED CLAY CAMEL FOUND AT URUK",
            "A little dromedary carries its owner's mark, and a clay boat on wheels holds an incense burner.",
            Some("From our Berlin correspondent"),
        ),
    );

    variants.insert(
        s("clay-camels"),
        vec![
            hp(
                "CAMELS COME TO THE CITY OF THE GODDESS",
                "Clay dromedaries, some with saddles, turn up again and again in Babylonian Uruk.",
                Some("From our society editor"),
            ),
            hp(
                "DROMEDARY FIGURINE BEARS OWNER'S BRAND",
                "The Getty volume calls the incised mark a wasm; Berlin holds further camel figurines of the eighth to sixth centuries.",
                Some("From the Society's scientific correspondent"),
            ),
        ],
    );

    // game-board-bricks (tier 2)
    table.insert(
        s("game-board-bricks"),
        hp(
            "ANCIENT GAME BOARDS FOUND ON BRICKS",
            "Grids scratched into two mud bricks were probably used for a board game, the museum says.",
            Some("By cable from Basra"),
        ),
    );

    variants.insert(
        s("game-board-bricks"),
        vec![
            hp(
                "WHAT GAMES DID URUK PLAY?",
                "Somebody idled away the hours with a game scratched into a humble brick.",
                Some("From our lady correspondent at the Berlin museum"),
            ),
            hp(
                "INCISED GRIDS INTERPRETED AS GAMING BOARDS",
                "VA 16226 bears three long and eleven short lines; its rules remain unknown.",
                Some("From our science correspondent"),
            ),
        ],
    );

    // incantation-tablets (tier 2)
    table.insert(
        s("incantation-tablets"),
        hp(
            "SPELLS FOR SICK CHILDREN ON CLAY",
            "Two cuneiform tablets from Uruk hold incantations, one for ailing children and one against Lamashtu.",
            Some("From our correspondent in the Eanna trenches"),
        ),
    );

    variants.insert(
        s("incantation-tablets"),
        vec![
            hp(
                "SPELLS TO KEEP THE LITTLE ONES SAFE",
                "One clay tablet holds words meant to help children who fell ill.",
                Some("From our correspondent among the antiquities"),
            ),
            hp(
                "INCANTATION TABLETS VAT 14505 AND 14506",
                "One text runs to twenty and eighteen lines; the other bears five pricked holes on one side.",
                Some("From the Society's correspondent for antiquities"),
            ),
        ],
    );

    // kudurru-deed-stone (tier 2)
    table.insert(
        s("kudurru-deed-stone"),
        hp(
            "STONE OF THE GODS' SIGNS UNEARTHED",
            "A weathered limestone slab carries three rows of divine symbols and a long inscription.",
            Some("From our correspondent at the dig"),
        ),
    );

    variants.insert(
        s("kudurru-deed-stone"),
        vec![
            hp(
                "SCORPION, DOG AND LAMP CARVED IN STONE",
                "The gods themselves seem to stand guard over this mysterious carved document.",
                Some("From our society correspondent abroad"),
            ),
            hp(
                "KUDURRU VA 15193 CATALOGUED IN BERLIN",
                "Its symbol rows include horned crowns on bases, staffs, lightning and a turtle; the text awaits translation here.",
                Some("From our correspondent at the museum stores"),
            ),
        ],
    );

    // humbaba-plaque (tier 2)
    table.insert(
        s("humbaba-plaque"),
        hp(
            "HUMBABA, MONSTER OF THE CEDARS, IN CLAY",
            "A molded plaque shows the forest guardian of the Gilgamesh tales beneath a figure with two swords.",
            Some("By wire from Baghdad"),
        ),
    );

    variants.insert(
        s("humbaba-plaque"),
        vec![
            hp(
                "GILGAMESH'S FOE TURNS UP AT HIS OWN CITY",
                "The fearsome guardian of the Cedar Forest appears on a little clay picture from Uruk.",
                Some("Notes from the drawing rooms of Berlin"),
            ),
            hp(
                "MOLD-MADE HUMBABA RELIEF, SIXTH CENTURY",
                "The museum dates VA 11545 to about 550 to 500 BCE and notes possible lion heads flanking the face.",
                Some("From the Society's correspondent for ancient languages"),
            ),
        ],
    );

    // geometry-problem-tablet (tier 3)
    table.insert(
        s("geometry-problem-tablet"),
        hp(
            "MATH HOMEWORK FROM 3,800 YEARS AGO",
            "A clay tablet from Uruk sets a geometry problem and draws the shape beside it.",
            Some("From our special correspondent at Warka"),
        ),
    );

    variants.insert(
        s("geometry-problem-tablet"),
        vec![
            hp(
                "THE SCRIBES OF URUK COULD DO SUMS!",
                "Young writers of the Old Babylonian age learned to calculate in clay as well as to write.",
                Some("From our society editor"),
            ),
            hp(
                "OLD BABYLONIAN PROBLEM TEXT WITH DIAGRAM",
                "VAT 07621 joins a two-sided mathematical fragment; base-sixty place value underlies such calculations.",
                Some("From the Society's scientific correspondent"),
            ),
        ],
    );

    // shamash-saw-seal (tier 3)
    table.insert(
        s("shamash-saw-seal"),
        hp(
            "SUN GOD ON A CRYSTAL SEAL",
            "A tiny rock-crystal seal from Old Babylonian Uruk probably shows Shamash holding his saw.",
            Some("From our Berlin correspondent"),
        ),
    );

    variants.insert(
        s("shamash-saw-seal"),
        vec![
            hp(
                "HER BROTHER THE SUN, IN CLEAR CRYSTAL",
                "Holy Inanna's brother steps forward on a seal no taller than a fingertip.",
                Some("From our lady correspondent at the Berlin museum"),
            ),
            hp(
                "WORN SEAL SHOWS SHAMASH AND A WARRIOR",
                "The museum reads the long object as the god's saw with caution, and the second figure as a warrior king.",
                Some("From our science correspondent"),
            ),
        ],
    );

    // praying-goddess-seal (tier 3)
    table.insert(
        s("praying-goddess-seal"),
        hp(
            "A PRIEST'S OWN SEAL COMES TO LIGHT",
            "A chalcedony seal shows a goddess praying for its owner, whom a five-line inscription names as a priest.",
            Some("By cable from Basra"),
        ),
    );

    variants.insert(
        s("praying-goddess-seal"),
        vec![
            hp(
                "A GODDESS PRAYS FOR HIM",
                "With both hands raised, a horned-crowned goddess pleads for a priest of old Uruk.",
                Some("From our correspondent among the antiquities"),
            ),
            hp(
                "INTERCEDING GODDESS ON CHALCEDONY SEAL",
                "The museum describes a many-horned crown, a flounced robe and a five-line owner's legend.",
                Some("From the Society's correspondent for antiquities"),
            ),
        ],
    );

    // heroes-and-beasts-seal (tier 3)
    table.insert(
        s("heroes-and-beasts-seal"),
        hp(
            "HERO WRESTLES BULL ON A TINY SEAL",
            "A hematite seal from Old Babylonian Uruk packs two battles of heroes and beasts into 1.8 centimeters.",
            Some("From our correspondent in the Eanna trenches"),
        ),
    );

    variants.insert(
        s("heroes-and-beasts-seal"),
        vec![
            hp(
                "MONSTERS BATTLE UNDER A CRESCENT MOON",
                "A bull-man, a winged lion-bird and a rearing lion fight on a jewel of polished stone.",
                Some("From our society correspondent abroad"),
            ),
            hp(
                "CONTEST SCENE IN TWO GROUPS, VA 12877",
                "The museum identifies a six-curled hero, a bull-man and a horned lion-bird hybrid.",
                Some("From our correspondent at the museum stores"),
            ),
        ],
    );

    // sin-kashid-building-document (tier 3)
    table.insert(
        s("sin-kashid-building-document"),
        hp(
            "KING SIN-KASHID'S BUILDING RECORD SURFACES",
            "A small clay document of the Old Babylonian king, probably from Uruk, is catalogued in Berlin.",
            Some("From our correspondent at the dig"),
        ),
    );

    variants.insert(
        s("sin-kashid-building-document"),
        vec![
            hp(
                "A ROYAL BUILDER'S PROMISE IN CLAY",
                "The king who built a palace at Uruk and tended Her sanctuary left his words on clay.",
                Some("Notes from the drawing rooms of Berlin"),
            ),
            hp(
                "VAT 30187 ACQUIRED, NOT EXCAVATED",
                "The museum gives Germany as the place of acquisition and Uruk as the probable origin.",
                Some("From the Society's correspondent for ancient languages"),
            ),
        ],
    );

    // ur-nammu-basket-figure (tier 4)
    table.insert(
        s("ur-nammu-basket-figure"),
        hp(
            "KING'S COPPER FIGURE BURIED FOR THE GODDESS",
            "Ur-Nammu carries a basket of earth on his head in a foundation figure for Her temple Eanna.",
            Some("By wire from Baghdad"),
        ),
    );

    variants.insert(
        s("ur-nammu-basket-figure"),
        vec![
            hp(
                "THE KING HIMSELF CARRIES THE BRICKS' EARTH",
                "Humble before Holy Inanna, Ur-Nammu shows himself as a worker building Her House of Heaven.",
                Some("From our society editor"),
            ),
            hp(
                "UR III FOUNDATION PEG NAMES EANNA",
                "The British Museum's figure 113896 bears nine and three lines recording the restoration of Inanna's temple.",
                Some("From the Society's scientific correspondent"),
            ),
        ],
    );

    // shulgi-basket-figure (tier 4)
    table.insert(
        s("shulgi-basket-figure"),
        hp(
            "ŠULGI'S BRONZE FOUNDATION FIGURE FOUND",
            "Ur-Nammu's son buried his own basket-carrier, inscribed with his name, with a tablet beside it.",
            Some("From our special correspondent at Warka"),
        ),
    );

    variants.insert(
        s("shulgi-basket-figure"),
        vec![
            hp(
                "LIKE FATHER, LIKE SON",
                "King Šulgi followed Ur-Nammu in carrying the builder's basket for the gods of Uruk.",
                Some("From our lady correspondent at the Berlin museum"),
            ),
            hp(
                "INSCRIBED BASKET-BEARER VA 15192 B",
                "Berlin pairs the 24.7-centimeter bronze with tablet VA 15192 a; its link to W 17304 is unconfirmed.",
                Some("From our science correspondent"),
            ),
        ],
    );

    // clay-mother-and-baby (tier 4)
    table.insert(
        s("clay-mother-and-baby"),
        hp(
            "CLAY MOTHER WITH HER BABY, 4,000 YEARS OLD",
            "A mold-made figure from Uruk shows a woman cradling a baby in her arms.",
            Some("From our Berlin correspondent"),
        ),
    );

    variants.insert(
        s("clay-mother-and-baby"),
        vec![
            hp(
                "A TENDER MOMENT PRESSED IN CLAY",
                "Curly-haired and belted, a young mother of Uruk holds her little one close.",
                Some("From our correspondent among the antiquities"),
            ),
            hp(
                "MOLD-MADE FIGURINE RETAINS TRACES OF GLAZE",
                "The museum dates VA 11620 to about 2150 to 2000 BCE and notes the infant's simpler modeling.",
                Some("From the Society's correspondent for antiquities"),
            ),
        ],
    );

    // horned-god-figure (tier 4)
    table.insert(
        s("horned-god-figure"),
        hp(
            "CLAY GOD IN A HORNED CAP FOUND",
            "A molded figure from Uruk wears the three-tiered horned cap that marks a god.",
            Some("By cable from Basra"),
        ),
    );

    variants.insert(
        s("horned-god-figure"),
        vec![
            hp(
                "A GOD WITH A GRAND BEARD AND HORNS",
                "Stern and splendid, a little clay deity folds his hands upon his chest.",
                Some("From our society correspondent abroad"),
            ),
            hp(
                "THREE-ROW HORNED CAP ON TERRACOTTA",
                "The museum dates the molded divine figure VA 11636 to about 2200 to 2000 BCE.",
                Some("From our correspondent at the museum stores"),
            ),
        ],
    );

    // ur-iii-bead-necklaces (tier 4)
    table.insert(
        s("ur-iii-bead-necklaces"),
        hp(
            "LAPIS AND CARNELIAN NECKLACES RESTRUNG",
            "Two bead necklaces of the Ur III age come from Uruk, one with a large agate disc.",
            Some("From our correspondent in the Eanna trenches"),
        ),
    );

    variants.insert(
        s("ur-iii-bead-necklaces"),
        vec![
            hp(
                "JEWELS FIT FOR THE COURT OF UR",
                "Deep-blue lapis and fiery carnelian adorned the people of Uruk four thousand years ago.",
                Some("Notes from the drawing rooms of Berlin"),
            ),
            hp(
                "UR III NECKLACES OF MIXED STONES CATALOGUED",
                "The museum lists lapis lazuli, carnelian, rock crystal, limestone and agate beads.",
                Some("From the Society's correspondent for ancient languages"),
            ),
        ],
    );

    // ziggurat-rain-drains (tier 4)
    table.insert(
        s("ziggurat-rain-drains"),
        hp(
            "TOWER'S RAIN GUTTERS FOUND IN BAKED BRICK",
            "Ur-Nammu's builders ran drains down Holy Inanna's ziggurat to protect its mud bricks from storms.",
            Some("From our correspondent at the dig"),
        ),
    );

    variants.insert(
        s("ziggurat-rain-drains"),
        vec![
            hp(
                "HOW THE GODDESS'S TOWER KEPT DRY",
                "Clever brick gutters carried the rare but fierce desert rains safely out of Her sanctuary.",
                Some("From our society editor"),
            ),
            hp(
                "FIRED-BRICK DRAINAGE SHAFTS ON UR III FAÇADES",
                "Van Ess describes shafts emptying into an open channel that led water from the courtyards.",
                Some("From the Society's scientific correspondent"),
            ),
        ],
    );

    // ziggurat-trapezoid-platform (tier 4)
    table.insert(
        s("ziggurat-trapezoid-platform"),
        hp(
            "TOWER BUILT ON A CROOKED BASE, ON PURPOSE",
            "Ur-Nammu's workers shaped the ziggurat's base as a slight trapezoid, though it cost extra labor.",
            Some("By wire from Baghdad"),
        ),
    );

    variants.insert(
        s("ziggurat-trapezoid-platform"),
        vec![
            hp(
                "WAS HER TOWER SHAPED LIKE THE STARS?",
                "Some scholars wonder whether the platform copies a starry picture of the gods' palace.",
                Some("From our lady correspondent at the Berlin museum"),
            ),
            hp(
                "TRAPEZOIDAL FOUNDATION PLATFORM DELIBERATE",
                "Van Ess reports a platform 0.8 to 1.5 meters tall, shaped with considerable extra effort.",
                Some("From our science correspondent"),
            ),
        ],
    );

    // lugal-sila-si-tablet (tier 5)
    table.insert(
        s("lugal-sila-si-tablet"),
        hp(
            "LAPIS TABLET NAMES AN AND INANNA",
            "A king of Kish built a wall for the sky god and the Goddess, his blue stone tablet says.",
            Some("From our special correspondent at Warka"),
        ),
    );

    variants.insert(
        s("lugal-sila-si-tablet"),
        vec![
            hp(
                "A TABLET BLUE AS THE SKY",
                "Carved from precious lapis lazuli, it honors Holy Inanna and the god of heaven.",
                Some("From our correspondent among the antiquities"),
            ),
            hp(
                "BM 91013: URUK OR SIPPAR?",
                "CDLI gives Uruk from the registration number; the museum record gives Sippar; it was bought in 1892.",
                Some("From the Society's correspondent for antiquities"),
            ),
        ],
    );

    // praying-limestone-man (tier 5)
    table.insert(
        s("praying-limestone-man"),
        hp(
            "PRAYING STONE MAN, PERHAPS A KING",
            "A limestone figure with hands folded at his chest was probably buried in a foundation.",
            Some("From our Berlin correspondent"),
        ),
    );

    variants.insert(
        s("praying-limestone-man"),
        vec![
            hp(
                "HIS HANDS FOLDED IN PRAYER FOREVER",
                "Long-haired and bearded, a man of Uruk stands before the gods in limestone.",
                Some("From our society correspondent abroad"),
            ),
            hp(
                "EARLY DYNASTIC FOUNDATION FIGURE IN ORANT POSE",
                "The Getty caption dates VA 10936 to the twenty-fifth century and suggests it may portray the king.",
                Some("From our correspondent at the museum stores"),
            ),
        ],
    );

    // clay-wall-inlays-2600 (tier 5)
    table.insert(
        s("clay-wall-inlays-2600"),
        hp(
            "ROSETTE, REED BUNDLE AND SHEEP IN CLAY",
            "Clay inlays of about 2600 BCE decorated Uruk's walls, one in the shape of Her reed bundle.",
            Some("By cable from Basra"),
        ),
    );

    variants.insert(
        s("clay-wall-inlays-2600"),
        vec![
            hp(
                "HER REED BUNDLE BLOOMS ON THE WALLS",
                "Builders of the Early Dynastic age set Holy Inanna's own sign into their walls.",
                Some("Notes from the drawing rooms of Berlin"),
            ),
            hp(
                "CERAMIC INLAYS DATED ABOUT 2600 BCE",
                "Berlin's rosette, reed-bundle and sheep inlays postdate the archaic reed-bundle inlay VA 14540.",
                Some("From the Society's correspondent for ancient languages"),
            ),
        ],
    );

    // silver-rod-ram (tier 5)
    table.insert(
        s("silver-rod-ram"),
        hp(
            "STONE RAM WITH A ROD OF SILVER",
            "A resting ram of dark limestone and a lapis-spotted calf come from early Uruk.",
            Some("From our correspondent in the Eanna trenches"),
        ),
    );

    variants.insert(
        s("silver-rod-ram"),
        vec![
            hp(
                "A CALF WITH CLOVER LEAVES OF LAPIS",
                "Tiny animals of stone, silver and lapis show the fine taste of Uruk's craftsmen.",
                Some("From our society editor"),
            ),
            hp(
                "RECUMBENT ANIMAL FIGURES, 2800 TO 2700 BCE",
                "The museum suggests the drilled calf VA 14536 served as a cylinder-seal grip.",
                Some("From the Society's scientific correspondent"),
            ),
        ],
    );

    // inlaid-libation-jugs (tier 5)
    table.insert(
        s("inlaid-libation-jugs"),
        hp(
            "INLAID STONE JUGS FOR POURING OFFERINGS",
            "Spouted libation jugs from Uruk carry bands of colored calcite chips.",
            Some("From our correspondent at the dig"),
        ),
    );

    variants.insert(
        s("inlaid-libation-jugs"),
        vec![
            hp(
                "STARS AND CIRCLES ON A SACRED JUG",
                "Gleaming inlays made the gods' offerings beautiful as they were poured.",
                Some("From our lady correspondent at the Berlin museum"),
            ),
            hp(
                "COMPOSITE LIBATION VESSELS WITH CALCITE INLAY",
                "VA 11054 joins a bituminous limestone body to a talc-schist spout; Selz notes libation's prominence.",
                Some("From our science correspondent"),
            ),
        ],
    );

    // akkadian-winged-shrine-seal (tier 5)
    table.insert(
        s("akkadian-winged-shrine-seal"),
        hp(
            "BULL CARRIES A WINGED SHRINE ON A SEAL",
            "A seal of the Akkadian age from Uruk shows a seated god, a star and a bull bearing a shrine.",
            Some("By wire from Baghdad"),
        ),
    );

    variants.insert(
        s("akkadian-winged-shrine-seal"),
        vec![
            hp(
                "A STAR ABOVE THE GOD'S HAND",
                "Even in quieter times, Uruk's seal-cutters carved the gods and their holy beasts.",
                Some("From our correspondent among the antiquities"),
            ),
            hp(
                "AKKADIAN STEATITE SEAL VA 12875",
                "The museum describes an enthroned deity before a recumbent bull with a winged shrine.",
                Some("From the Society's correspondent for antiquities"),
            ),
        ],
    );

    // city-wall-gates (tier 5)
    table.insert(
        s("city-wall-gates"),
        hp(
            "TWO GATES FOUND IN GILGAMESH'S WALL",
            "A north and a south gate are known, with a half-round tower every 10 meters.",
            Some("From our special correspondent at Warka"),
        ),
    );

    variants.insert(
        s("city-wall-gates"),
        vec![
            hp(
                "A CITY SPILLS BEYOND ITS WALLS",
                "Houses and shelters spread for kilometers outside Uruk's mighty ring of towers.",
                Some("From our society editor"),
            ),
            hp(
                "TOWER INTERVAL OF 10 METERS REPORTED",
                "The Getty volume estimates up to 140,000 people inside and outside the wall.",
                Some("From the Society's scientific correspondent"),
            ),
        ],
    );

    // pig-names-tablet (tier 6)
    table.insert(
        s("pig-names-tablet"),
        hp(
            "FIFTY-EIGHT WORDS FOR PIG ON ONE TABLET",
            "A complete word list from the Eanna's archaic Level III names the pig 58 ways.",
            Some("From our Berlin correspondent"),
        ),
    );

    variants.insert(
        s("pig-names-tablet"),
        vec![
            hp(
                "THE FIRST SCRIBES LOVED A LIST",
                "Early writers of Uruk practiced their signs with a whole tablet of words for pig.",
                Some("From our lady correspondent at the Berlin museum"),
            ),
            hp(
                "ARCHAIC LEXICAL LIST VAT 16773",
                "Thirty entries on the obverse and twenty-eight on the reverse, in three ruled columns per face.",
                Some("From our science correspondent"),
            ),
        ],
    );

    // unug-and-inanna-tablet (tier 6)
    table.insert(
        s("unug-and-inanna-tablet"),
        hp(
            "URUK AND INANNA WRITTEN SIDE BY SIDE",
            "An archaic accounting tablet sets the city's sign beside Her reed-bundle sign, counting sheep.",
            Some("By cable from Basra"),
        ),
    );

    variants.insert(
        s("unug-and-inanna-tablet"),
        vec![
            hp(
                "HER NAME BESIDE HER CITY'S, LONG AGO",
                "One of the first written records of Holy Inanna and Uruk turns up on a humble sheep tally.",
                Some("From our correspondent among the antiquities"),
            ),
            hp(
                "UNUG AND MUS3 PAIRED ON W 21446",
                "CDLI's transliteration shows the two signs with UDU, sheep; no translation is offered.",
                Some("From the Society's correspondent for antiquities"),
            ),
        ],
    );

    // archaic-professions-list (tier 6)
    table.insert(
        s("archaic-professions-list"),
        hp(
            "WORLD'S OLDEST LIST OF JOBS AT URUK",
            "The archaic Professions List begins with a title later read as 'king' and names leaders of barley and ploughs.",
            Some("From our correspondent in the Eanna trenches"),
        ),
    );

    variants.insert(
        s("archaic-professions-list"),
        vec![
            hp(
                "THE FIRST WHO'S WHO OF URUK",
                "Among the very first texts, Uruk's scribes wrote down the titles of the city's great officials.",
                Some("From our society correspondent abroad"),
            ),
            hp(
                "ARCHAIC LU A COPIED FOR A MILLENNIUM",
                "Witness VAT 01533 from Uruk anchors a list later copied at Fara, Abu Salabikh, Tell Brak and Kish.",
                Some("From our correspondent at the museum stores"),
            ),
        ],
    );

    // lion-hunt-stele (tier 6)
    table.insert(
        s("lion-hunt-stele"),
        hp(
            "HUNTERS AND LIONS CARVED IN BASALT",
            "A stele from Holy Inanna's precinct shows two men attacking lions with a spear and arrows.",
            Some("From our correspondent at the dig"),
        ),
    );

    variants.insert(
        s("lion-hunt-stele"),
        vec![
            hp(
                "THE BOLD LION-HUNTERS OF URUK",
                "Two brave men face the king of beasts on a dark stone slab a meter tall.",
                Some("Notes from the drawing rooms of Berlin"),
            ),
            hp(
                "LEVEL III FIND, STYLE PERHAPS OLDER",
                "Records place the stele in archaic Level III southeast of the ziggurat; its style is dated earlier.",
                Some("From the Society's correspondent for ancient languages"),
            ),
        ],
    );

    // six-petal-rosette-inlay (tier 6)
    table.insert(
        s("six-petal-rosette-inlay"),
        hp(
            "CLAY ROSETTE FROM A TEMPLE WALL",
            "A six-petalled rosette, complete and with a sign scratched on its side, once decorated a building.",
            Some("By wire from Baghdad"),
        ),
    );

    variants.insert(
        s("six-petal-rosette-inlay"),
        vec![
            hp(
                "A FLOWER THAT BLOOMED ON THE WALLS",
                "Uruk's builders set clay blossoms into their shining walls of colored cones.",
                Some("From our society editor"),
            ),
            hp(
                "INCISED MARK ON ARCHITECTURAL ROSETTE",
                "The museum dates VA 14942.01 to about 3100 to 3000 BCE.",
                Some("From the Society's scientific correspondent"),
            ),
        ],
    );

    // preusser-seal (tier 6)
    table.insert(
        s("preusser-seal"),
        hp(
            "SHEEP FEED AT HER REED BUNDLES",
            "A marble seal shows a man in a net skirt feeding sheep beside Holy Inanna's symbols.",
            Some("From our special correspondent at Warka"),
        ),
    );

    variants.insert(
        s("preusser-seal"),
        vec![
            hp(
                "A RESTING SHEEP CROWNS THE SEAL",
                "The famous Preusser Seal ends in a bronze handle shaped like a lying sheep.",
                Some("From our lady correspondent at the Berlin museum"),
            ),
            hp(
                "URUK VASE SHAPES CARVED ON SEAL VA 10537",
                "The museum notes the scene may abbreviate a temple entrance flanked by reed-ring bundles.",
                Some("From our science correspondent"),
            ),
        ],
    );

    // anu-great-platform (tier 6)
    table.insert(
        s("anu-great-platform"),
        hp(
            "GIANT TERRACE BURIES THE WHITE TEMPLE",
            "A brick platform 175 by 200 meters covered the sky god's hill at the end of the fourth millennium.",
            Some("From our Berlin correspondent"),
        ),
    );

    variants.insert(
        s("anu-great-platform"),
        vec![
            hp(
                "A WHOLE HILL WRAPPED IN BRICK",
                "A great many workers were needed to raise this enormous new landmark of Uruk.",
                Some("From our correspondent among the antiquities"),
            ),
            hp(
                "OLD TERRACE SURVIVES BENEATH THE RESH",
                "Eichmann notes at least 10 meters of masonry lost; its function remains unclear, van Ess writes.",
                Some("From the Society's correspondent for antiquities"),
            ),
        ],
    );

    // bound-prisoner-figures (tier 7)
    table.insert(
        s("bound-prisoner-figures"),
        hp(
            "BOUND PRISONERS CARVED IN STONE",
            "Little figures of captives with tied arms come from Late Uruk, matching scenes on seals.",
            Some("By cable from Basra"),
        ),
    );

    variants.insert(
        s("bound-prisoner-figures"),
        vec![
            hp(
                "THE SORROWFUL CAPTIVES OF URUK",
                "Kneeling and bound, these small stone men tell a darker story of the first city.",
                Some("From our society correspondent abroad"),
            ),
            hp(
                "PRISONER FIGURINES WITH BASAL DRILL HOLES",
                "A sealing from the same seal series shows captives and a whip-bearer before the ruler.",
                Some("From our correspondent at the museum stores"),
            ),
        ],
    );

    // dove-bottle (tier 7)
    table.insert(
        s("dove-bottle"),
        hp(
            "ALABASTER DOVE HELD PRECIOUS OIL",
            "A Late Uruk bottle only 4 centimeters high is carved as a sitting dove.",
            Some("From our correspondent in the Eanna trenches"),
        ),
    );

    variants.insert(
        s("dove-bottle"),
        vec![
            hp(
                "A DOVE TO HOLD SWEET OIL",
                "Its eyes once sparkled with inlay, and its feet are the bottle's little base.",
                Some("Notes from the drawing rooms of Berlin"),
            ),
            hp(
                "ZOOMORPHIC UNGUENT VESSEL WITH BITUMEN EYES",
                "The museum notes chiselled interior, incised wings and traces of eye inlays.",
                Some("From the Society's correspondent for ancient languages"),
            ),
        ],
    );

    // clay-counting-token (tier 7)
    table.insert(
        s("clay-counting-token"),
        hp(
            "CLAY TOKEN FROM BEFORE WRITING",
            "A little clay ball from Uruk is one of the counters people used to keep accounts.",
            Some("From our correspondent at the dig"),
        ),
    );

    variants.insert(
        s("clay-counting-token"),
        vec![
            hp(
                "FROM LITTLE CLAY BALLS TO WRITTEN WORDS",
                "From humble tokens like this, the scribes of Uruk found their way to the written word.",
                Some("From our society editor"),
            ),
            hp(
                "INCISED SPHERICAL COUNTER, 3500 TO 3300 BCE",
                "Potts places the invention of writing in the context of such token accounting.",
                Some("From the Society's scientific correspondent"),
            ),
        ],
    );

    // pine-roof-beams (tier 7)
    table.insert(
        s("pine-roof-beams"),
        hp(
            "TEMPLE ROOFS MADE OF FOREIGN PINE",
            "Wood tests show Uruk's great halls were roofed with pine from the Levantine-Turkish mountains.",
            Some("By wire from Baghdad"),
        ),
    );

    variants.insert(
        s("pine-roof-beams"),
        vec![
            hp(
                "TREES FROM DISTANT MOUNTAINS FOR HER HALLS",
                "Long pine beams traveled far to roof the splendid buildings of the Eanna.",
                Some("From our lady correspondent at the Berlin museum"),
            ),
            hp(
                "DENDROLOGY TRACES ROOF BEAMS TO THE NORTHWEST",
                "Eichmann cites spans up to 11 meters and infers a reliable trading network.",
                Some("From our science correspondent"),
            ),
        ],
    );

    // level-iv-bathhouses (tier 7)
    table.insert(
        s("level-iv-bathhouses"),
        hp(
            "WATER PIPES IN TINY LATE URUK BUILDINGS",
            "Small structures with plumbing in Level IV may have been bathhouses, Eichmann writes.",
            Some("From our special correspondent at Warka"),
        ),
    );

    variants.insert(
        s("level-iv-bathhouses"),
        vec![
            hp(
                "DID THE ELITE OF URUK TAKE BATHS?",
                "Behind high walls, the privileged few may have enjoyed running water and gardens.",
                Some("From our correspondent among the antiquities"),
            ),
            hp(
                "PLUMBED STRUCTURES OF UNCLEAR FUNCTION",
                "The Getty plan marks 'Baths' twice in the Level IV precinct.",
                Some("From the Society's correspondent for antiquities"),
            ),
        ],
    );

    // stone-cone-crown-tiles (tier 8)
    table.insert(
        s("stone-cone-crown-tiles"),
        hp(
            "CLAY SHELVES HELD THE STONE MOSAIC",
            "Crown tiles pressed into poured walls supported the Stone-Cone Building's skin of cones.",
            Some("From our Berlin correspondent"),
        ),
    );

    variants.insert(
        s("stone-cone-crown-tiles"),
        vec![
            hp(
                "THE SECRET BEHIND THE STONE MOSAICS",
                "Hidden clay slabs held thousands of colored stone cones in place on the walls.",
                Some("From our society correspondent abroad"),
            ),
            hp(
                "PERFORATED SLABS IN LIME-MORTAR PISÉ",
                "Eichmann and van Ess describe projecting crown tiles bearing black, red and white cones.",
                Some("From our correspondent at the museum stores"),
            ),
        ],
    );

    // limestone-temple-podium (tier 8)
    table.insert(
        s("limestone-temple-podium"),
        hp(
            "STONE PODIUM BEFORE THE TEMPLE DOOR",
            "A square stand of artificial stone blocks stood at one entrance of the Limestone Temple.",
            Some("By cable from Basra"),
        ),
    );

    variants.insert(
        s("limestone-temple-podium"),
        vec![
            hp(
                "A STAGE AT HER FIRST GREAT DOOR",
                "What once stood upon this little stage is still not known.",
                Some("Notes from the drawing rooms of Berlin"),
            ),
            hp(
                "ARTIFICIAL ASHLARS LATER CASED IN LARGE BRICK",
                "Eichmann matches the casing bricks to those of the White Temple.",
                Some("From the Society's correspondent for ancient languages"),
            ),
        ],
    );

    // room-165-limestone (tier 8)
    table.insert(
        s("room-165-limestone"),
        hp(
            "ROOM FOUND CRAMMED WITH LIMESTONE",
            "Blocks like those of the Limestone Temple filled a room of the Round-Pillar Hall almost to the top.",
            Some("From our correspondent in the Eanna trenches"),
        ),
    );

    variants.insert(
        s("room-165-limestone"),
        vec![
            hp(
                "A MYSTERY ROOM FULL OF STONE",
                "Was it a storeroom, a hiding place or simply fill? Even Jordan would not say.",
                Some("From our society editor"),
            ),
            hp(
                "ROOM 165: PACKING OF REUSED LIMESTONE",
                "A later well of Level II or III brick was cut through the deposit from above.",
                Some("From the Society's scientific correspondent"),
            ),
        ],
    );

    // anu-giant-bricks (tier 8)
    table.insert(
        s("anu-giant-bricks"),
        hp(
            "THE BIGGEST BRICKS IN ALL URUK",
            "Mud bricks half a meter long built the terraces of the sky god's hill.",
            Some("From our correspondent at the dig"),
        ),
    );

    variants.insert(
        s("anu-giant-bricks"),
        vec![
            hp(
                "BRICKS FIT FOR A GIANT'S HOUSE",
                "Each great brick helped raise the White Temple's hill high above the city.",
                Some("From our lady correspondent at the Berlin museum"),
            ),
            hp(
                "BRICK FORMAT LINKS ANU AND EANNA",
                "Eichmann notes the same large format on the White Temple and the Limestone Temple podium.",
                Some("From our science correspondent"),
            ),
        ],
    );

    // ubaid-painted-figurines (tier 9)
    table.insert(
        s("ubaid-painted-figurines"),
        hp(
            "PAINTED CLAY FIGURES OF URUK'S FIRST VILLAGERS",
            "Handmade figurines of the Ubaid age, one with a painted beard, are among Uruk's oldest objects.",
            Some("By wire from Baghdad"),
        ),
    );

    variants.insert(
        s("ubaid-painted-figurines"),
        vec![
            hp(
                "THE FIRST PORTRAITS OF URUK'S PEOPLE",
                "Six thousand years ago, villagers shaped little painted people from the river clay.",
                Some("From our correspondent among the antiquities"),
            ),
            hp(
                "UBAID FIGURINES WITH MONOCHROME PAINT",
                "Berlin dates VA 11523 and VA 11496 to 5000 to 4000 BCE; the Getty caption adds VA 14626.",
                Some("From the Society's correspondent for antiquities"),
            ),
        ],
    );

    // anu-ubaid-building (tier 9)
    table.insert(
        s("anu-ubaid-building"),
        hp(
            "THREE-PART BUILDING FOUND DEEP IN ANU HILL",
            "Jürgen Schmidt's team reached a niched Ubaid building at the bottom of the sky god's terrace.",
            Some("From our special correspondent at Warka"),
        ),
    );

    variants.insert(
        s("anu-ubaid-building"),
        vec![
            hp(
                "WHERE THE WHITE TEMPLE'S STORY BEGINS",
                "Long before any temple gleamed white, the first villagers built a special house on this hill.",
                Some("From our society correspondent abroad"),
            ),
            hp(
                "LATE UBAID TRIPARTITE PLAN UNDER THE TERRACE",
                "Eichmann records a clay platform raised at least ten times over five or six centuries.",
                Some("From our correspondent at the museum stores"),
            ),
        ],
    );

    // drill-cores-2002 (tier 9)
    table.insert(
        s("drill-cores-2002"),
        hp(
            "DRILLS FIND DUNE SAND UNDER URUK",
            "Thirteen cores drilled in 2002 reached sand and river mud beneath the oldest settlement.",
            Some("From our Berlin correspondent"),
        ),
    );

    variants.insert(
        s("drill-cores-2002"),
        vec![
            hp(
                "WHAT LIES BENEATH THE FIRST CITY?",
                "Long before the first reed huts, wind-blown dunes and flood mud made the ground of Uruk.",
                Some("Notes from the drawing rooms of Berlin"),
            ),
            hp(
                "THIRTEEN CORINGS QUESTION THE OLD SEA FLOOR",
                "Floodplain sediments over dune sands; the lowest occupation lies 1.5 meters above sea level.",
                Some("From the Society's correspondent for ancient languages"),
            ),
        ],
    );

    // ubaid-painted-sherds (tier 9)
    table.insert(
        s("ubaid-painted-sherds"),
        hp(
            "POTTERY DATES THE BOTTOM OF THE TRENCH",
            "Painted Ubaid sherds show people lived on Holy Inanna's hill from about 5000 BCE.",
            Some("By cable from Basra"),
        ),
    );

    variants.insert(
        s("ubaid-painted-sherds"),
        vec![
            hp(
                "SEVEN THOUSAND YEARS IN A BROKEN POT",
                "Painted lines on the oldest sherds tell us when Uruk's story began.",
                Some("From our society editor"),
            ),
            hp(
                "OBED WARE REUSED IN LAYER VI MORTAR",
                "Jordan's report illustrates the painted sherds and reassembled vessels on plates 21 and 22.",
                Some("From the Society's scientific correspondent"),
            ),
        ],
    );
}

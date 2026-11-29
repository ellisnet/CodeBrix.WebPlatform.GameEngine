//! What each sector is ([`sector_rules`]), the wave compositions ([`wave_script`]) and the
//! layout of one wave ([`WaveLayout`]).

use std::fmt;
use std::ops::{BitAnd, BitOr, BitOrAssign};

use crate::enemies::EnemyRole;

/// The behaviours active in a sector, as a set of flags. Each sector design adds its own and
/// keeps the earlier ones.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct SectorFeatures(u32);

impl SectorFeatures {
    /// Nothing.
    pub const NONE: SectorFeatures = SectorFeatures(0);
    /// The bonus UFO crosses the top of the playfield (design 1 onwards).
    pub const UFO: SectorFeatures = SectorFeatures(1);
    /// Divers leave the formation, swoop and return (design 2 onwards).
    pub const DIVERS: SectorFeatures = SectorFeatures(2);
    /// Shielded enemies that need two hits (design 3 onwards).
    pub const SHIELDED: SectorFeatures = SectorFeatures(4);
    /// Meteor showers between waves (design 3 onwards).
    pub const METEOR_SHOWERS: SectorFeatures = SectorFeatures(8);
    /// Missile carriers launch homing missiles (design 4 onwards).
    pub const HOMING_MISSILES: SectorFeatures = SectorFeatures(16);
    /// The formation splits into two independently stepping groups (design 5).
    pub const SPLIT_FORMATION: SectorFeatures = SectorFeatures(32);

    const NAMES: [(SectorFeatures, &'static str); 6] = [
        (Self::UFO, "UFO"),
        (Self::DIVERS, "DIVERS"),
        (Self::SHIELDED, "SHIELDED"),
        (Self::METEOR_SHOWERS, "METEOR_SHOWERS"),
        (Self::HOMING_MISSILES, "HOMING_MISSILES"),
        (Self::SPLIT_FORMATION, "SPLIT_FORMATION"),
    ];

    /// The raw flag bits (the desktop design's flag values).
    pub fn bits(self) -> u32 {
        self.0
    }

    /// True when every flag of `other` is set here.
    pub fn contains(self, other: SectorFeatures) -> bool {
        self.0 & other.0 == other.0
    }

    /// True when no flag is set.
    pub fn is_empty(self) -> bool {
        self.0 == 0
    }
}

impl BitOr for SectorFeatures {
    type Output = SectorFeatures;

    fn bitor(self, rhs: SectorFeatures) -> SectorFeatures {
        SectorFeatures(self.0 | rhs.0)
    }
}

impl BitOrAssign for SectorFeatures {
    fn bitor_assign(&mut self, rhs: SectorFeatures) {
        self.0 |= rhs.0;
    }
}

impl BitAnd for SectorFeatures {
    type Output = SectorFeatures;

    fn bitand(self, rhs: SectorFeatures) -> SectorFeatures {
        SectorFeatures(self.0 & rhs.0)
    }
}

impl fmt::Debug for SectorFeatures {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_empty() {
            return f.write_str("SectorFeatures(NONE)");
        }
        let names: Vec<&str> = Self::NAMES
            .iter()
            .filter(|(flag, _)| self.contains(*flag))
            .map(|(_, name)| *name)
            .collect();
        write!(f, "SectorFeatures({})", names.join(" | "))
    }
}

/// What each sector is. Sectors are numbered from 1 without limit; sectors 1..5 are the five
/// designs, and after sector 5 the designs repeat ("loop" 1, 2, ...) with tighter numbers while
/// the sector counter keeps climbing.
pub mod sector_rules {
    use super::SectorFeatures;

    /// Number of distinct sector designs before the loop restarts.
    pub const SECTORS_PER_LOOP: i32 = 5;

    /// Waves per sector (followed by the boss).
    pub const WAVES_PER_SECTOR: i32 = 6;

    const NAMES: [&str; 5] = ["Outer Picket", "Raider Lanes", "Aegis Belt", "Missile Reach", "Mothership Gate"];

    const BRIEFINGS: [&str; 5] = [
        "The invasion fleet's picket line. Watch the top of the screen for the bonus UFO.",
        "Raiders break away from the formation, swoop at you and return to their slots.",
        "Shielded ships take two hits. Meteor showers sweep the sector between waves.",
        "Missile carriers launch homing missiles. Shoot them down or out-turn them.",
        "Everything at once - and the formation splits into two groups.",
    ];

    /// What the briefing adds on every loop after the first.
    pub const LOOP_BRIEFING: &str = " The fleet is faster and fires tighter now.";

    /// The design (1..5) a sector uses.
    ///
    /// # Panics
    ///
    /// When `sector` is below 1.
    pub fn design_of(sector: i32) -> i32 {
        check_sector(sector);
        ((sector - 1) % SECTORS_PER_LOOP) + 1
    }

    /// The loop a sector belongs to: 0 for sectors 1..5, 1 for 6..10, and so on.
    ///
    /// # Panics
    ///
    /// When `sector` is below 1.
    pub fn loop_of(sector: i32) -> i32 {
        check_sector(sector);
        (sector - 1) / SECTORS_PER_LOOP
    }

    /// The features a design introduces (one flag each, except design 3, which introduces two).
    ///
    /// # Panics
    ///
    /// When the design is not 1..5.
    pub fn introduced_by(design: i32) -> SectorFeatures {
        match design {
            1 => SectorFeatures::UFO,
            2 => SectorFeatures::DIVERS,
            3 => SectorFeatures::SHIELDED | SectorFeatures::METEOR_SHOWERS,
            4 => SectorFeatures::HOMING_MISSILES,
            5 => SectorFeatures::SPLIT_FORMATION,
            _ => panic!("introduced_by: the design must be 1..5, was {design}"),
        }
    }

    /// Every feature active in a sector (cumulative over the designs up to its own).
    ///
    /// # Panics
    ///
    /// When `sector` is below 1.
    pub fn features_of(sector: i32) -> SectorFeatures {
        let design = design_of(sector);
        let mut features = SectorFeatures::NONE;
        for d in 1..=design {
            features |= introduced_by(d);
        }
        features
    }

    /// The sector's display name, e.g. "Raider Lanes" (loops add " II", " III", ...).
    ///
    /// # Panics
    ///
    /// When `sector` is below 1.
    pub fn name_of(sector: i32) -> String {
        let name = NAMES[(design_of(sector) - 1) as usize];
        let loop_index = loop_of(sector);
        if loop_index == 0 {
            name.to_string()
        } else {
            format!("{name} {}", roman_numeral(loop_index + 1))
        }
    }

    /// The one-line briefing text describing the sector's new behaviour (loops add
    /// [`LOOP_BRIEFING`]).
    ///
    /// # Panics
    ///
    /// When `sector` is below 1.
    pub fn briefing_of(sector: i32) -> String {
        let text = BRIEFINGS[(design_of(sector) - 1) as usize];
        if loop_of(sector) == 0 {
            text.to_string()
        } else {
            format!("{text}{LOOP_BRIEFING}")
        }
    }

    /// Multiplier for every enemy interval (bolts, formation steps, dives, missiles): 0.85 per
    /// loop.
    pub fn interval_scale(sector: i32) -> f64 {
        0.85_f64.powf(f64::from(loop_of(sector)))
    }

    /// Multiplier for enemy bolt and missile speeds: +10% per loop.
    pub fn speed_scale(sector: i32) -> f64 {
        1.0 + (0.1 * f64::from(loop_of(sector)))
    }

    /// Multiplier for boss health: +50% per loop.
    pub fn boss_health_scale(sector: i32) -> f64 {
        1.0 + (0.5 * f64::from(loop_of(sector)))
    }

    /// Extra enemy bolts allowed on screen: +2 per loop.
    pub fn extra_enemy_bolts(sector: i32) -> i32 {
        2 * loop_of(sector)
    }

    /// A positive number as a Roman numeral ("II", "IX", "XIV").
    pub(crate) fn roman_numeral(value: i32) -> String {
        const NUMERALS: [&str; 13] = ["M", "CM", "D", "CD", "C", "XC", "L", "XL", "X", "IX", "V", "IV", "I"];
        const VALUES: [i32; 13] = [1000, 900, 500, 400, 100, 90, 50, 40, 10, 9, 5, 4, 1];
        let mut value = value;
        let mut result = String::new();
        for (numeral, step) in NUMERALS.iter().zip(VALUES) {
            while value >= step {
                result.push_str(numeral);
                value -= step;
            }
        }
        result
    }

    fn check_sector(sector: i32) {
        assert!(sector >= 1, "sectors start at 1, was {sector}");
    }
}

/// The formation of one wave: columns, the role of each row (top row first), start height and
/// whether it is split.
#[derive(Clone, Debug, PartialEq)]
pub struct WaveLayout {
    pub(crate) sector: i32,
    pub(crate) wave: i32,
    pub(crate) columns: i32,
    pub(crate) row_roles: Vec<EnemyRole>,
    pub(crate) start_y: i32,
    pub(crate) split: bool,
}

impl WaveLayout {
    pub(crate) fn new(sector: i32, wave: i32, columns: i32, row_roles: Vec<EnemyRole>, start_y: i32, split: bool) -> Self {
        Self { sector, wave, columns, row_roles, start_y, split }
    }

    /// Sector number.
    pub fn sector(&self) -> i32 {
        self.sector
    }

    /// Wave number, 1..6.
    pub fn wave(&self) -> i32 {
        self.wave
    }

    /// Number of columns.
    pub fn columns(&self) -> i32 {
        self.columns
    }

    /// Number of rows.
    pub fn rows(&self) -> i32 {
        self.row_roles.len() as i32
    }

    /// The enemy role of every row, top row first.
    pub fn row_roles(&self) -> &[EnemyRole] {
        &self.row_roles
    }

    /// Centre y of the top row when the wave starts.
    pub fn start_y(&self) -> i32 {
        self.start_y
    }

    /// True when the formation is two independently stepping groups.
    pub fn is_split(&self) -> bool {
        self.split
    }

    /// Total number of enemies in the wave.
    pub fn enemy_count(&self) -> i32 {
        self.columns * self.rows()
    }
}

/// The wave compositions. Each wave is a row code, top row first: `G` grunt, `S` shooter, `H`
/// shielded, `D` diver, `M` missile carrier. A four-letter code is a four-row formation. Loops
/// repeat the five designs.
pub mod wave_script {
    use super::{sector_rules, WaveLayout};
    use crate::enemies::{EnemyColour, EnemyRole};

    /// Horizontal distance between formation columns.
    pub const COLUMN_SPACING: i32 = 72;

    /// Vertical distance between formation rows.
    pub const ROW_SPACING: i32 = 56;

    /// Centre y of the top row at wave 1; each later wave starts [`START_Y_PER_WAVE`] lower.
    pub const FIRST_START_Y: i32 = 120;

    /// How much lower each later wave of a sector starts.
    pub const START_Y_PER_WAVE: i32 = 12;

    const CODES: [[&str; 6]; 5] = [
        ["SGGG", "SSGG", "SGGGG", "SSGGG", "SGSGG", "SSSGG"],
        ["SDGG", "SDDGG", "DSGGG", "SDSGG", "DSDGG", "SDDSG"],
        ["HSGG", "SHHGG", "HSDGG", "SHDHG", "HHSDG", "SHHDG"],
        ["MSGG", "SMHGG", "MSDGG", "MHSDG", "SMDHG", "MMSHG"],
        ["MSHD", "MSHDG", "SMDHG", "MHSDD", "MSHHD", "MMSHD"],
    ];

    const COLUMNS_PER_WAVE: [i32; 6] = [8, 9, 10, 11, 11, 11];

    /// The row code of a design and wave, e.g. "SDDGG".
    ///
    /// # Panics
    ///
    /// When the design is not 1..5 or the wave is not 1..6.
    pub fn code_of(design: i32, wave: i32) -> &'static str {
        check_wave(wave);
        assert!(
            (1..=sector_rules::SECTORS_PER_LOOP).contains(&design),
            "code_of: the design must be 1..5, was {design}"
        );
        CODES[(design - 1) as usize][(wave - 1) as usize]
    }

    /// The layout of a wave of a sector.
    ///
    /// # Panics
    ///
    /// When the wave is not 1..6 or the sector is below 1.
    pub fn layout_for(sector: i32, wave: i32) -> WaveLayout {
        check_wave(wave);
        let design = sector_rules::design_of(sector);
        let code = code_of(design, wave);
        let roles = code
            .chars()
            .map(|letter| role_of(letter).expect("the wave codes use known letters only"))
            .collect();
        let split = design == 5 && wave >= 2;
        WaveLayout::new(
            sector,
            wave,
            COLUMNS_PER_WAVE[(wave - 1) as usize],
            roles,
            FIRST_START_Y + (START_Y_PER_WAVE * (wave - 1)),
            split,
        )
    }

    /// The colour (point tier) of a formation row: row 0 red, row 1 green, row 2 blue, rows 3
    /// and below black.
    pub fn colour_of_row(row: i32) -> EnemyColour {
        match row {
            0 => EnemyColour::Red,
            1 => EnemyColour::Green,
            2 => EnemyColour::Blue,
            _ => EnemyColour::Black,
        }
    }

    /// The role of a row-code letter (`G`, `S`, `H`, `D` or `M`), or `None` for any other
    /// letter.
    pub fn role_of(letter: char) -> Option<EnemyRole> {
        match letter {
            'G' => Some(EnemyRole::Grunt),
            'S' => Some(EnemyRole::Shooter),
            'H' => Some(EnemyRole::Shielded),
            'D' => Some(EnemyRole::Diver),
            'M' => Some(EnemyRole::MissileCarrier),
            _ => None,
        }
    }

    fn check_wave(wave: i32) {
        assert!(
            (1..=sector_rules::WAVES_PER_SECTOR).contains(&wave),
            "the wave must be 1..6, was {wave}"
        );
    }
}

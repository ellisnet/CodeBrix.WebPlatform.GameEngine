use crate::cards::SpecialistRole;
use crate::engine::Temperament;

/// How one temperament values the things a turn can gain or spend.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TemperamentWeights {
    /// The cost of a Worker spent on a site of tiers 1 to 6.
    pub worker_shallow: f64,
    /// The cost of a Worker spent on a site of tiers 7 to 9.
    pub worker_deep: f64,
    /// The cost of spending a Tablet on a dig.
    pub tablet_cost: f64,
    /// The extra value of a star-marked Discovery.
    pub star: f64,
    /// The extra value of a tier 7 to 9 Discovery.
    pub deep_tier: f64,
    /// The extra value of a tier 1 to 4 Discovery.
    pub shallow_tier: f64,
    /// The extra value of a Discovery whose period is already in the hand (stratigraphy).
    pub same_period: f64,
    /// The extra value of a Discovery next to a period in the hand (sequence).
    pub adjacent_period: f64,
    /// The extra value of each Tablet drawn by Study.
    pub study: f64,
    /// The extra value of publishing a stratigraphy report.
    pub publish_stratigraphy: f64,
    /// The extra value of publishing a sequence report.
    pub publish_sequence: f64,
    /// The value of recruiting each Specialist role, indexed by [`SpecialistRole::index`].
    pub roles: [f64; 6],
}

/// The role values in [`SpecialistRole`] order: Architect, Epigrapher, SmallFindsKeeper,
/// Photographer, Foreman, Surveyor.
const fn roles(
    architect: f64,
    epigrapher: f64,
    small_finds_keeper: f64,
    photographer: f64,
    foreman: f64,
    surveyor: f64,
) -> [f64; 6] {
    [
        architect,
        epigrapher,
        small_finds_keeper,
        photographer,
        foreman,
        surveyor,
    ]
}

impl TemperamentWeights {
    /// Steady shallow digs, keeps Tablets, publishes stratigraphy reports.
    pub const SURVEYOR: TemperamentWeights = TemperamentWeights {
        worker_shallow: 0.7,
        worker_deep: 0.7,
        tablet_cost: 1.6,
        star: 0.5,
        deep_tier: 0.0,
        shallow_tier: 0.5,
        same_period: 0.6,
        adjacent_period: 0.1,
        study: 0.2,
        publish_stratigraphy: 1.5,
        publish_sequence: 0.5,
        roles: roles(2.0, 1.2, 2.2, 1.5, 2.0, 2.5),
    };

    /// Banks Workers for tiers 7 to 9, spends Tablets freely, chases Her stars.
    pub const DEEP_DIGGER: TemperamentWeights = TemperamentWeights {
        worker_shallow: 1.5,
        worker_deep: 0.3,
        tablet_cost: 0.8,
        star: 1.5,
        deep_tier: 1.5,
        shallow_tier: -0.3,
        same_period: 0.2,
        adjacent_period: 0.2,
        study: 0.0,
        publish_stratigraphy: 0.5,
        publish_sequence: 0.5,
        roles: roles(2.2, 1.4, 1.8, 1.2, 2.6, 0.8),
    };

    /// Studies, recruits the Epigrapher and the Photographer, publishes sequence reports.
    pub const SCHOLAR: TemperamentWeights = TemperamentWeights {
        worker_shallow: 0.8,
        worker_deep: 0.6,
        tablet_cost: 1.4,
        star: 1.0,
        deep_tier: 0.8,
        shallow_tier: 0.0,
        same_period: 0.2,
        adjacent_period: 0.7,
        study: 0.8,
        publish_stratigraphy: 0.5,
        publish_sequence: 2.0,
        roles: roles(1.4, 3.0, 1.2, 3.0, 1.4, 1.0),
    };

    /// The weights of a temperament.
    pub fn for_temperament(temperament: Temperament) -> &'static TemperamentWeights {
        match temperament {
            Temperament::Surveyor => &Self::SURVEYOR,
            Temperament::DeepDigger => &Self::DEEP_DIGGER,
            Temperament::Scholar => &Self::SCHOLAR,
        }
    }

    /// The value of recruiting a role.
    pub fn role(&self, role: SpecialistRole) -> f64 {
        self.roles[role.index()]
    }
}

//! The classic stepping formation ([`FormationController`]) and its groups
//! ([`FormationGroup`]).

use crate::difficulty::DifficultySettings;
use crate::enemies::{Enemy, EnemyState};
use crate::ids::IdSource;
use crate::playfield;
use crate::sectors::{sector_rules, wave_script, WaveLayout};
use crate::simulation::{GameEvent, GameEventKind, GameEvents};

/// One independently stepping block of formation columns. A normal wave has one group spanning
/// the playfield; a split wave (sector design 5) has two, each confined to its half of the
/// playfield. Positions are whole world units.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormationGroup {
    pub(crate) first_column: i32,
    pub(crate) last_column: i32,
    pub(crate) origin_x: i32,
    pub(crate) origin_y: i32,
    pub(crate) direction: i32,
    pub(crate) min_x: i32,
    pub(crate) max_x: i32,
}

impl FormationGroup {
    pub(crate) fn new(
        first_column: i32,
        last_column: i32,
        origin_x: i32,
        origin_y: i32,
        direction: i32,
        min_x: i32,
        max_x: i32,
    ) -> Self {
        Self { first_column, last_column, origin_x, origin_y, direction, min_x, max_x }
    }

    /// First formation column in this group.
    pub fn first_column(&self) -> i32 {
        self.first_column
    }

    /// Last formation column in this group.
    pub fn last_column(&self) -> i32 {
        self.last_column
    }

    /// Centre x of the group's first column.
    pub fn origin_x(&self) -> i32 {
        self.origin_x
    }

    /// Centre y of the top row.
    pub fn origin_y(&self) -> i32 {
        self.origin_y
    }

    /// +1 stepping right, -1 stepping left.
    pub fn direction(&self) -> i32 {
        self.direction
    }

    /// Leftmost x any enemy edge of this group may reach.
    pub fn min_x(&self) -> i32 {
        self.min_x
    }

    /// Rightmost x any enemy edge of this group may reach.
    pub fn max_x(&self) -> i32 {
        self.max_x
    }

    /// True when the column belongs to this group.
    pub fn contains(&self, column: i32) -> bool {
        column >= self.first_column && column <= self.last_column
    }
}

/// The classic stepping formation: every step interval each group moves [`Self::STEP_X`]
/// sideways; when the next step would carry any live enemy of a group past its bound, that step
/// is a drop instead (exactly one drop of the difficulty's drop height, and the direction
/// reverses). The step interval shrinks as the formation thins, so the formation speeds up
/// steadily as enemies die.
#[derive(Clone, Debug, PartialEq)]
pub struct FormationController {
    pub(crate) layout: WaveLayout,
    pub(crate) enemies: Vec<Enemy>,
    pub(crate) groups: Vec<FormationGroup>,
    drop_height: i32,
    timer: f64,
    total_count: i32,
    base_interval: f64,
    start_y: i32,
    step_count: i32,
    drop_count: i32,
}

impl FormationController {
    /// Sideways distance per step.
    pub const STEP_X: i32 = 12;

    /// Fastest possible step interval in seconds (one enemy left).
    pub const MIN_STEP_INTERVAL: f64 = 0.06;

    /// Each later wave of a sector steps 3% faster than the one before.
    pub const WAVE_SPEED_UP_PER_WAVE: f64 = 0.03;

    /// Half the width of the gap between the bounds of the two groups of a split formation.
    pub const SPLIT_GAP_HALF_WIDTH: i32 = 12;

    /// A formation enemy whose bottom edge reaches this y has landed (the player's ship top is at
    /// 636).
    pub const LANDING_LINE: f64 = 620.0;

    /// Creates the formation of a wave and its enemies (ids from `ids`, row by row).
    pub fn new(layout: WaveLayout, difficulty: &DifficultySettings, ids: &mut IdSource) -> Self {
        let base_interval = difficulty.formation_base_interval
            * sector_rules::interval_scale(layout.sector)
            * (1.0 - (Self::WAVE_SPEED_UP_PER_WAVE * f64::from(layout.wave - 1)));
        let groups = Self::build_groups(&layout);
        let mut enemies = Vec::with_capacity(layout.enemy_count().max(0) as usize);
        for row in 0..layout.rows() {
            for column in 0..layout.columns {
                enemies.push(Enemy::new(
                    ids.next_id(),
                    layout.row_roles[row as usize],
                    wave_script::colour_of_row(row),
                    column,
                    row,
                ));
            }
        }
        let mut formation = Self {
            start_y: layout.start_y,
            total_count: enemies.len() as i32,
            layout,
            enemies,
            groups,
            drop_height: difficulty.drop_height,
            timer: 0.0,
            base_interval,
            step_count: 0,
            drop_count: 0,
        };
        formation.place_in_formation();
        formation
    }

    /// The wave layout.
    pub fn layout(&self) -> &WaveLayout {
        &self.layout
    }

    /// All enemies of the wave, alive or not, row by row.
    pub fn enemies(&self) -> &[Enemy] {
        &self.enemies
    }

    /// The stepping groups (one, or two for a split formation).
    pub fn groups(&self) -> &[FormationGroup] {
        &self.groups
    }

    /// Enemies at the start of the wave.
    pub fn total_count(&self) -> i32 {
        self.total_count
    }

    /// Enemies still alive.
    pub fn alive_count(&self) -> i32 {
        self.enemies.iter().filter(|enemy| enemy.is_alive()).count() as i32
    }

    /// Step interval with the whole formation alive.
    pub fn base_interval(&self) -> f64 {
        self.base_interval
    }

    /// The current step interval (it depends on how many enemies are alive).
    pub fn current_interval(&self) -> f64 {
        Self::interval_for(self.alive_count(), self.total_count, self.base_interval)
    }

    /// Top-row centre y at the start of the wave.
    pub fn start_y(&self) -> i32 {
        self.start_y
    }

    /// Sideways steps taken so far (drops not included).
    pub fn step_count(&self) -> i32 {
        self.step_count
    }

    /// Drops taken so far (all groups).
    pub fn drop_count(&self) -> i32 {
        self.drop_count
    }

    /// The step interval for a number of live enemies: linear from `base_interval` (all alive)
    /// down to [`Self::MIN_STEP_INTERVAL`] (one alive). It never grows as `alive` falls.
    pub fn interval_for(alive: i32, total: i32, base_interval: f64) -> f64 {
        let minimum = Self::MIN_STEP_INTERVAL.min(base_interval);
        if total <= 1 || alive >= total {
            return base_interval;
        }
        if alive <= 1 {
            return minimum;
        }
        minimum + ((base_interval - minimum) * f64::from(alive - 1) / f64::from(total - 1))
    }

    /// The home (slot) x of an enemy.
    pub fn home_x(&self, enemy: &Enemy) -> i32 {
        let group = self.group_of(enemy.column);
        group.origin_x + ((enemy.column - group.first_column) * wave_script::COLUMN_SPACING)
    }

    /// The home (slot) y of an enemy.
    pub fn home_y(&self, enemy: &Enemy) -> i32 {
        self.group_of(enemy.column).origin_y + (enemy.row * wave_script::ROW_SPACING)
    }

    /// The bottom edge of the lowest live enemy sitting in formation, or 0 when none is.
    pub fn lowest_formation_bottom(&self) -> f64 {
        let mut lowest = 0.0_f64;
        for enemy in &self.enemies {
            if enemy.is_alive() && enemy.state == EnemyState::InFormation {
                lowest = lowest.max(f64::from(self.home_y(enemy)) + (Enemy::HEIGHT / 2.0));
            }
        }
        lowest
    }

    /// True when a live in-formation enemy has reached [`Self::LANDING_LINE`].
    pub fn has_landed(&self) -> bool {
        self.lowest_formation_bottom() >= Self::LANDING_LINE
    }

    /// Advances the step timer, takes as many steps as are due and places the in-formation
    /// enemies.
    pub(crate) fn update(&mut self, dt: f64, events: &mut GameEvents) {
        self.timer += dt;
        let mut interval = self.current_interval();
        while self.timer >= interval && self.alive_count() > 0 {
            self.timer -= interval;
            self.step(events);
            interval = self.current_interval();
        }
        self.place_in_formation();
    }

    /// Takes one step (sideways or a drop) for every group with live enemies.
    pub(crate) fn step(&mut self, events: &mut GameEvents) {
        let mut stepped_sideways = false;
        for index in 0..self.groups.len() {
            let Some((left, right)) = self.try_get_extents(index) else {
                continue;
            };
            let drop_height = self.drop_height;
            let group = &mut self.groups[index];
            let dx = group.direction * Self::STEP_X;
            if right + f64::from(dx) > f64::from(group.max_x) || left + f64::from(dx) < f64::from(group.min_x) {
                group.origin_y += drop_height;
                group.direction = -group.direction;
                self.drop_count += 1;
                events.add_kind(GameEventKind::FormationDropped);
            } else {
                group.origin_x += dx;
                stepped_sideways = true;
            }
        }
        if stepped_sideways {
            events.add(GameEvent::new(GameEventKind::FormationStepped).with_value(self.step_count % 4));
            self.step_count += 1;
        }
        self.place_in_formation();
    }

    /// Pushes every group back up to the wave's start height (after a landing).
    pub(crate) fn reset_height(&mut self) {
        for group in &mut self.groups {
            group.origin_y = self.start_y;
        }
        self.place_in_formation();
    }

    /// Moves every in-formation enemy onto its slot.
    pub(crate) fn place_in_formation(&mut self) {
        for index in 0..self.enemies.len() {
            if self.enemies[index].state == EnemyState::InFormation {
                let x = self.home_x(&self.enemies[index]);
                let y = self.home_y(&self.enemies[index]);
                let enemy = &mut self.enemies[index];
                enemy.x = f64::from(x);
                enemy.y = f64::from(y);
            }
        }
    }

    /// The live enemies' left and right edges in a group (by index), computed from their home
    /// slots; `None` when the group has no live enemy.
    pub(crate) fn try_get_extents(&self, group_index: usize) -> Option<(f64, f64)> {
        let group = &self.groups[group_index];
        let mut left = f64::MAX;
        let mut right = f64::MIN;
        let mut any = false;
        for enemy in &self.enemies {
            if !enemy.is_alive() || !group.contains(enemy.column) {
                continue;
            }
            let x = f64::from(self.home_x(enemy));
            left = left.min(x - (Enemy::WIDTH / 2.0));
            right = right.max(x + (Enemy::WIDTH / 2.0));
            any = true;
        }
        any.then_some((left, right))
    }

    fn group_of(&self, column: i32) -> &FormationGroup {
        self.groups
            .iter()
            .find(|group| group.contains(column))
            .unwrap_or_else(|| self.groups.last().expect("a formation has at least one group"))
    }

    fn build_groups(layout: &WaveLayout) -> Vec<FormationGroup> {
        let margin = playfield::SIDE_MARGIN as i32;
        let width = playfield::WIDTH as i32;
        let center = playfield::CENTER_X as i32;
        if !layout.split {
            let span = (layout.columns - 1) * wave_script::COLUMN_SPACING;
            return vec![FormationGroup::new(
                0,
                layout.columns - 1,
                center - (span / 2),
                layout.start_y,
                1,
                margin,
                width - margin,
            )];
        }
        let left_columns = (layout.columns + 1) / 2;
        let right_columns = layout.columns - left_columns;
        let left_max = center - Self::SPLIT_GAP_HALF_WIDTH;
        let right_min = center + Self::SPLIT_GAP_HALF_WIDTH;
        let left_center = (margin + left_max) / 2;
        let right_center = (right_min + width - margin) / 2;
        let left_span = (left_columns - 1) * wave_script::COLUMN_SPACING;
        let right_span = (right_columns - 1) * wave_script::COLUMN_SPACING;
        vec![
            FormationGroup::new(0, left_columns - 1, left_center - (left_span / 2), layout.start_y, -1, margin, left_max),
            FormationGroup::new(
                left_columns,
                layout.columns - 1,
                right_center - (right_span / 2),
                layout.start_y,
                1,
                right_min,
                width - margin,
            ),
        ]
    }
}

//! Collision groups and profiles: [`CollisionMasks`], [`CollisionGroupRegistry`],
//! [`CollisionProfile`], [`CollisionProfileNames`] and [`CollisionProfileRegistry`].

use crate::error::EngineError;

/// The two mask constants (the .NET `CollisionMasks`). Masks are `u32` bit sets: one bit per
/// group.
#[derive(Clone, Copy, Debug)]
pub struct CollisionMasks;

impl CollisionMasks {
    /// No group.
    pub const NONE: u32 = 0;
    /// Every group.
    pub const ALL: u32 = !0;
}

/// Named collision-group bits (the .NET `CollisionGroupRegistry`). A new registry holds the four
/// preset groups `WorldStatic` (bit 0), `Actors` (bit 1), `Projectiles` (bit 2) and `Triggers`
/// (bit 3); [`define`](Self::define) allocates the next free bit, up to 32 groups.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CollisionGroupRegistry {
    groups: Vec<(String, u32)>,
}

impl Default for CollisionGroupRegistry {
    fn default() -> Self {
        CollisionGroupRegistry::new()
    }
}

impl CollisionGroupRegistry {
    /// The preset group of static world geometry (tiles).
    pub const WORLD_STATIC: &'static str = "WorldStatic";
    /// The preset group of actors (players, enemies).
    pub const ACTORS: &'static str = "Actors";
    /// The preset group of projectiles.
    pub const PROJECTILES: &'static str = "Projectiles";
    /// The preset group of trigger areas.
    pub const TRIGGERS: &'static str = "Triggers";
    /// The most groups a registry holds (one per mask bit).
    pub const MAX_GROUPS: usize = 32;

    /// A registry with the four preset groups.
    pub fn new() -> CollisionGroupRegistry {
        CollisionGroupRegistry {
            groups: vec![
                (Self::WORLD_STATIC.to_string(), 1 << 0),
                (Self::ACTORS.to_string(), 1 << 1),
                (Self::PROJECTILES.to_string(), 1 << 2),
                (Self::TRIGGERS.to_string(), 1 << 3),
            ],
        }
    }

    /// A registry with no groups at all (not even the presets). Not in .NET.
    pub fn empty() -> CollisionGroupRegistry {
        CollisionGroupRegistry { groups: Vec::new() }
    }

    /// The bit of a group, defining it with the next free bit when it is new. Fails for an empty
    /// name and when all 32 bits are taken.
    pub fn define(&mut self, name: &str) -> Result<u32, EngineError> {
        if name.trim().is_empty() {
            return Err(EngineError::invalid("A collision group needs a name."));
        }
        if let Some(bit) = self.get(name) {
            return Ok(bit);
        }
        let used = self.groups.iter().fold(0u32, |m, (_, b)| m | b);
        if used == CollisionMasks::ALL {
            return Err(EngineError::invalid(format!(
                "Collision group \"{name}\" cannot be defined: all {} group bits are taken.",
                Self::MAX_GROUPS
            )));
        }
        let bit = 1u32 << (!used).trailing_zeros();
        self.groups.push((name.to_string(), bit));
        Ok(bit)
    }

    /// Defines a group with a given bit, replacing any group of that name (to restore a
    /// developer's own saved registry). Fails when `bit` is not exactly one bit or another group
    /// has it. Not in .NET.
    pub fn define_with_bit(&mut self, name: &str, bit: u32) -> Result<(), EngineError> {
        if name.trim().is_empty() {
            return Err(EngineError::invalid("A collision group needs a name."));
        }
        if bit.count_ones() != 1 {
            return Err(EngineError::invalid(format!("Collision group \"{name}\": {bit:#x} is not a single bit.")));
        }
        if let Some((other, _)) = self.groups.iter().find(|(n, b)| *b == bit && n != name) {
            return Err(EngineError::invalid(format!("Collision group bit {bit:#x} already belongs to \"{other}\".")));
        }
        self.groups.retain(|(n, _)| n != name);
        self.groups.push((name.to_string(), bit));
        Ok(())
    }

    /// The bit of a group (`None` when it is not defined; .NET's `Get` throws instead).
    pub fn get(&self, name: &str) -> Option<u32> {
        self.groups.iter().find(|(n, _)| n == name).map(|(_, b)| *b)
    }

    /// The mask of several groups. Fails naming the first group that is not defined.
    pub fn get_mask<'a>(&self, names: impl IntoIterator<Item = &'a str>) -> Result<u32, EngineError> {
        let mut mask = 0;
        for name in names {
            mask |= self.get(name).ok_or_else(|| EngineError::not_found(format!("No collision group \"{name}\".")))?;
        }
        Ok(mask)
    }

    /// Removes a group; returns whether it was there. Not in .NET.
    pub fn remove(&mut self, name: &str) -> bool {
        let before = self.groups.len();
        self.groups.retain(|(n, _)| n != name);
        before != self.groups.len()
    }

    /// Every group name, in definition order.
    pub fn group_names(&self) -> Vec<String> {
        self.groups.iter().map(|(n, _)| n.clone()).collect()
    }

    /// Every group and its bit, in definition order (readable for a developer's own save).
    pub fn entries(&self) -> &[(String, u32)] {
        &self.groups
    }
}

/// The names of the four standard profiles (the .NET `CollisionProfileNames`).
#[derive(Clone, Copy, Debug)]
pub struct CollisionProfileNames;

impl CollisionProfileNames {
    /// Static world geometry: group WorldStatic, collides with Actors and Projectiles.
    pub const WORLD: &'static str = "World";
    /// Players and enemies: group Actors, collides with WorldStatic, Actors, Projectiles and
    /// Triggers.
    pub const ACTOR: &'static str = "Actor";
    /// Projectiles: group Projectiles, collides with WorldStatic and Actors.
    pub const PROJECTILE: &'static str = "Projectile";
    /// Trigger areas: group Triggers, collides with Actors.
    pub const SENSOR: &'static str = "Sensor";
}

/// A named group / collides-with pair (the .NET `CollisionProfile`), resolved to bits through a
/// [`CollisionGroupRegistry`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CollisionProfile {
    /// The profile's name.
    pub name: String,
    /// The group its colliders are in.
    pub collision_group: String,
    /// The groups its colliders collide with.
    pub collides_with: Vec<String>,
    /// Whether its colliders collide with every group (then `collides_with` is not read).
    pub collides_with_all: bool,
}

impl CollisionProfile {
    /// A profile.
    pub fn new(name: &str, collision_group: &str, collides_with: &[&str], collides_with_all: bool) -> CollisionProfile {
        CollisionProfile {
            name: name.to_string(),
            collision_group: collision_group.to_string(),
            collides_with: collides_with.iter().map(|s| s.to_string()).collect(),
            collides_with_all,
        }
    }

    /// The group's bit (`None` when the group is not defined in `groups`).
    pub fn resolve_collision_group(&self, groups: &CollisionGroupRegistry) -> Option<u32> {
        groups.get(&self.collision_group)
    }

    /// The collides-with mask (`CollisionMasks::ALL` with `collides_with_all`; groups not
    /// defined in `groups` add nothing).
    pub fn resolve_collides_with(&self, groups: &CollisionGroupRegistry) -> u32 {
        if self.collides_with_all {
            return CollisionMasks::ALL;
        }
        self.collides_with.iter().filter_map(|g| groups.get(g)).fold(0, |m, b| m | b)
    }
}

/// The named profiles (the .NET `CollisionProfileRegistry`). A new registry holds the four
/// standard profiles of [`CollisionProfileNames`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CollisionProfileRegistry {
    profiles: Vec<CollisionProfile>,
}

impl Default for CollisionProfileRegistry {
    fn default() -> Self {
        CollisionProfileRegistry::new()
    }
}

impl CollisionProfileRegistry {
    /// A registry with the four standard profiles.
    pub fn new() -> CollisionProfileRegistry {
        use CollisionGroupRegistry as G;
        CollisionProfileRegistry {
            profiles: vec![
                CollisionProfile::new(CollisionProfileNames::WORLD, G::WORLD_STATIC, &[G::ACTORS, G::PROJECTILES], false),
                CollisionProfile::new(
                    CollisionProfileNames::ACTOR,
                    G::ACTORS,
                    &[G::WORLD_STATIC, G::ACTORS, G::PROJECTILES, G::TRIGGERS],
                    false,
                ),
                CollisionProfile::new(CollisionProfileNames::PROJECTILE, G::PROJECTILES, &[G::WORLD_STATIC, G::ACTORS], false),
                CollisionProfile::new(CollisionProfileNames::SENSOR, G::TRIGGERS, &[G::ACTORS], false),
            ],
        }
    }

    /// A registry with no profiles. Not in .NET.
    pub fn empty() -> CollisionProfileRegistry {
        CollisionProfileRegistry { profiles: Vec::new() }
    }

    /// Defines a profile (replacing one of the same name) and returns it. Fails for an empty name
    /// or group.
    pub fn define(
        &mut self,
        name: &str,
        collision_group: &str,
        collides_with: &[&str],
        collides_with_all: bool,
    ) -> Result<&CollisionProfile, EngineError> {
        self.insert(CollisionProfile::new(name, collision_group, collides_with, collides_with_all))
    }

    /// Adds a profile value (replacing one of the same name). Fails for an empty name or group.
    pub fn insert(&mut self, profile: CollisionProfile) -> Result<&CollisionProfile, EngineError> {
        if profile.name.trim().is_empty() {
            return Err(EngineError::invalid("A collision profile needs a name."));
        }
        if profile.collision_group.trim().is_empty() {
            return Err(EngineError::invalid(format!("Collision profile \"{}\" needs a collision group.", profile.name)));
        }
        let index = match self.profiles.iter().position(|p| p.name == profile.name) {
            Some(i) => {
                self.profiles[i] = profile;
                i
            }
            None => {
                self.profiles.push(profile);
                self.profiles.len() - 1
            }
        };
        Ok(&self.profiles[index])
    }

    /// A profile by name (.NET `Get` / `TryGet`).
    pub fn get(&self, name: &str) -> Option<&CollisionProfile> {
        self.profiles.iter().find(|p| p.name == name)
    }

    /// Removes a profile; returns it. Not in .NET.
    pub fn remove(&mut self, name: &str) -> Option<CollisionProfile> {
        let i = self.profiles.iter().position(|p| p.name == name)?;
        Some(self.profiles.remove(i))
    }

    /// Every profile name, in definition order.
    pub fn profile_names(&self) -> Vec<String> {
        self.profiles.iter().map(|p| p.name.clone()).collect()
    }

    /// Every profile, in definition order.
    pub fn profiles(&self) -> &[CollisionProfile] {
        &self.profiles
    }

    /// A profile's group bit and collides-with mask through `groups`, or `None` when the profile
    /// or its group is not defined. Not in .NET (a shortcut for the two `resolve_*` calls).
    pub fn resolve(&self, name: &str, groups: &CollisionGroupRegistry) -> Option<(u32, u32)> {
        let profile = self.get(name)?;
        Some((profile.resolve_collision_group(groups)?, profile.resolve_collides_with(groups)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_have_the_first_four_bits() {
        let groups = CollisionGroupRegistry::new();
        assert_eq!(groups.get("WorldStatic"), Some(1));
        assert_eq!(groups.get("Actors"), Some(2));
        assert_eq!(groups.get("Projectiles"), Some(4));
        assert_eq!(groups.get("Triggers"), Some(8));
        assert_eq!(groups.get("Nothing"), None);
        assert_eq!(groups.group_names().len(), 4);
    }

    #[test]
    fn define_allocates_free_bits_and_is_idempotent() {
        let mut groups = CollisionGroupRegistry::new();
        assert_eq!(groups.define("Water").unwrap(), 16);
        assert_eq!(groups.define("Water").unwrap(), 16);
        assert!(groups.remove("Actors"));
        assert_eq!(groups.define("Ghosts").unwrap(), 2, "a removed bit is reused");
        assert!(groups.define("  ").is_err());
        assert_eq!(groups.get_mask(["Water", "Ghosts"]).unwrap(), 18);
        assert!(groups.get_mask(["Water", "Lava"]).is_err());
    }

    #[test]
    fn thirty_two_groups_then_refusal() {
        let mut groups = CollisionGroupRegistry::empty();
        for i in 0..32 {
            assert_eq!(groups.define(&format!("g{i}")).unwrap(), 1u32 << i);
        }
        let error = groups.define("one-too-many").unwrap_err();
        assert!(error.to_string().contains("32"));
    }

    #[test]
    fn define_with_bit_checks_the_bit() {
        let mut groups = CollisionGroupRegistry::empty();
        groups.define_with_bit("a", 64).unwrap();
        assert!(groups.define_with_bit("b", 64).is_err());
        assert!(groups.define_with_bit("b", 3).is_err());
        assert!(groups.define_with_bit("b", 0).is_err());
        groups.define_with_bit("a", 128).unwrap();
        assert_eq!(groups.entries(), &[("a".to_string(), 128)]);
    }

    #[test]
    fn standard_profiles_resolve_as_documented() {
        let groups = CollisionGroupRegistry::new();
        let profiles = CollisionProfileRegistry::new();
        assert_eq!(profiles.resolve("World", &groups), Some((1, 2 | 4)));
        assert_eq!(profiles.resolve("Actor", &groups), Some((2, 1 | 2 | 4 | 8)));
        assert_eq!(profiles.resolve("Projectile", &groups), Some((4, 1 | 2)));
        assert_eq!(profiles.resolve("Sensor", &groups), Some((8, 2)));
        assert_eq!(profiles.resolve("Nope", &groups), None);
        assert_eq!(profiles.profile_names(), ["World", "Actor", "Projectile", "Sensor"]);
    }

    #[test]
    fn profiles_define_replace_and_collide_with_all() {
        let mut groups = CollisionGroupRegistry::new();
        groups.define("Ghosts").unwrap();
        let mut profiles = CollisionProfileRegistry::new();
        profiles.define("Ghost", "Ghosts", &[], true).unwrap();
        assert_eq!(profiles.resolve("Ghost", &groups), Some((16, CollisionMasks::ALL)));
        profiles.define("Ghost", "Ghosts", &["Actors", "Undefined"], false).unwrap();
        assert_eq!(profiles.resolve("Ghost", &groups), Some((16, 2)), "undefined groups add nothing");
        profiles.define("Lost", "Undefined", &[], false).unwrap();
        assert_eq!(profiles.resolve("Lost", &groups), None, "an undefined group resolves to nothing");
        assert!(profiles.define("", "Actors", &[], false).is_err());
        assert!(profiles.define("x", " ", &[], false).is_err());
        assert_eq!(profiles.remove("Lost").unwrap().name, "Lost");
        assert!(profiles.get("Lost").is_none());
    }

    #[test]
    fn registries_round_trip_through_the_public_api() {
        let mut groups = CollisionGroupRegistry::new();
        groups.define("Water").unwrap();
        let mut profiles = CollisionProfileRegistry::new();
        profiles.define("Swimmer", "Actors", &["Water"], false).unwrap();

        let mut groups2 = CollisionGroupRegistry::empty();
        for (name, bit) in groups.entries() {
            groups2.define_with_bit(name, *bit).unwrap();
        }
        let mut profiles2 = CollisionProfileRegistry::empty();
        for p in profiles.profiles() {
            profiles2.insert(p.clone()).unwrap();
        }
        assert_eq!(groups2, groups);
        assert_eq!(profiles2, profiles);
    }
}

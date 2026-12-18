// Core types for Emergent Worlds
// Provides fundamental building blocks: IDs, clock, geometry, random

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

/// Stable, unique identifier for any entity in the simulation.
/// Persists across saves and never changes for the lifetime of an entity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EntityId(pub u64);

impl EntityId {
    /// Create a new EntityId from a raw u64 value.
    pub fn new(value: u64) -> Self {
        EntityId(value)
    }

    /// Get the raw u64 value.
    pub fn value(&self) -> u64 {
        self.0
    }
}

impl std::fmt::Display for EntityId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "EntityId({})", self.0)
    }
}

/// Authoritative integer simulation clock.
/// One tick represents one unit of simulated time.
/// This is the single source of truth for simulation time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Clock {
    tick: u64,
}

impl Clock {
    /// Create a new clock starting at tick 0.
    pub fn new() -> Self {
        Clock { tick: 0 }
    }

    /// Get the current tick value.
    pub fn tick(&self) -> u64 {
        self.tick
    }

    /// Advance the clock by one tick.
    pub fn advance(&mut self) {
        self.tick += 1;
    }

    /// Advance the clock by multiple ticks.
    pub fn advance_by(&mut self, ticks: u64) {
        self.tick += ticks;
    }

    /// Set the clock to a specific tick (used for save/load).
    pub fn set_tick(&mut self, tick: u64) {
        self.tick = tick;
    }
}

impl Default for Clock {
    fn default() -> Self {
        Self::new()
    }
}

/// 2D integer grid coordinate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Vec2 {
    pub x: i32,
    pub y: i32,
}

impl Vec2 {
    pub fn new(x: i32, y: i32) -> Self {
        Vec2 { x, y }
    }

    /// Compute Manhattan distance to another point.
    pub fn manhattan_distance(&self, other: &Vec2) -> u32 {
        self.x.abs_diff(other.x) + self.y.abs_diff(other.y)
    }

    /// Compute Euclidean distance squared (avoids floating point).
    pub fn euclidean_distance_squared(&self, other: &Vec2) -> u64 {
        let dx = (self.x - other.x) as i64;
        let dy = (self.y - other.y) as i64;
        (dx * dx + dy * dy) as u64
    }
}

/// 3D integer grid coordinate with vertical layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Vec3 {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl Vec3 {
    pub fn new(x: i32, y: i32, z: i32) -> Self {
        Vec3 { x, y, z }
    }

    /// Convert to 2D position (ignore z layer).
    pub fn to_2d(&self) -> Vec2 {
        Vec2::new(self.x, self.y)
    }
}

/// Deterministic random number generator.
/// Uses a seeded state that can be saved and restored.
/// Based on SplitMix64 for good statistical properties.
#[derive(Debug, Clone)]
pub struct DeterministicRng {
    state: u64,
}

impl DeterministicRng {
    /// Create a new RNG with the given seed.
    pub fn new(seed: u64) -> Self {
        DeterministicRng { state: seed }
    }

    /// Generate the next random u64.
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }

    /// Generate a random u64 in the range [0, max).
    pub fn next_bounded(&mut self, max: u64) -> u64 {
        if max == 0 {
            return 0;
        }
        self.next_u64() % max
    }

    /// Generate a random i32 in the range [min, max].
    pub fn next_i32_range(&mut self, min: i32, max: i32) -> i32 {
        if min >= max {
            return min;
        }
        let range = (max - min) as u64;
        min + (self.next_bounded(range) as i32)
    }

    /// Generate a random f64 in the range [0.0, 1.0).
    pub fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// Get the current state (for saving).
    pub fn state(&self) -> u64 {
        self.state
    }

    /// Restore from a saved state.
    pub fn from_state(state: u64) -> Self {
        DeterministicRng { state }
    }
}

/// Generate a deterministic hash from any Hashable value.
/// Useful for deriving sub-seeds from a master seed.
pub fn deterministic_hash<T: Hash>(value: &T, seed: u64) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    seed.hash(&mut hasher);
    hasher.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_entity_id() {
        let id = EntityId::new(42);
        assert_eq!(id.value(), 42);
        assert_eq!(format!("{}", id), "EntityId(42)");
    }

    #[test]
    fn test_clock() {
        let mut clock = Clock::new();
        assert_eq!(clock.tick(), 0);
        clock.advance();
        assert_eq!(clock.tick(), 1);
        clock.advance_by(5);
        assert_eq!(clock.tick(), 6);
        clock.set_tick(100);
        assert_eq!(clock.tick(), 100);
    }

    #[test]
    fn test_vec2() {
        let a = Vec2::new(0, 0);
        let b = Vec2::new(3, 4);
        assert_eq!(a.manhattan_distance(&b), 7);
        assert_eq!(a.euclidean_distance_squared(&b), 25);
    }

    #[test]
    fn test_vec3() {
        let v = Vec3::new(1, 2, 3);
        assert_eq!(v.to_2d(), Vec2::new(1, 2));
    }

    #[test]
    fn test_deterministic_rng() {
        let mut rng1 = DeterministicRng::new(12345);
        let mut rng2 = DeterministicRng::new(12345);

        // Same seed should produce same sequence
        for _ in 0..10 {
            assert_eq!(rng1.next_u64(), rng2.next_u64());
        }
    }

    #[test]
    fn test_rng_bounds() {
        let mut rng = DeterministicRng::new(999);
        for _ in 0..100 {
            let val = rng.next_bounded(10);
            assert!(val < 10);
        }

        for _ in 0..100 {
            let val = rng.next_i32_range(-5, 5);
            assert!(val >= -5 && val <= 5);
        }

        for _ in 0..100 {
            let val = rng.next_f64();
            assert!(val >= 0.0 && val < 1.0);
        }
    }

    #[test]
    fn test_rng_state_restore() {
        let mut rng = DeterministicRng::new(54321);
        let _ = rng.next_u64();
        let _ = rng.next_u64();
        let state = rng.state();
        let next_val = rng.next_u64();

        let mut rng2 = DeterministicRng::from_state(state);
        assert_eq!(rng2.next_u64(), next_val);
    }
}

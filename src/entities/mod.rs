// Entity system for Emergent Worlds
// Defines Person, Animal, Plant, and other entities

use crate::core::{EntityId, Vec2, DeterministicRng};

/// Life state of an entity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LifeState {
    Alive,
    Dead,
    Missing,
}

/// Basic needs for autonomous agents.
#[derive(Debug, Clone)]
pub struct Needs {
    pub hunger: f32,
    pub thirst: f32,
    pub fatigue: f32,
    pub shelter: f32,
    pub social: f32,
}

impl Needs {
    pub fn new() -> Self {
        Needs {
            hunger: 0.0,
            thirst: 0.0,
            fatigue: 0.0,
            shelter: 0.0,
            social: 0.0,
        }
    }

    /// Update needs based on elapsed time.
    pub fn update(&mut self, elapsed_ticks: u64) {
        let t = elapsed_ticks as f32;
        self.hunger = (self.hunger + t * 0.01).min(100.0);
        self.thirst = (self.thirst + t * 0.015).min(100.0);
        self.fatigue = (self.fatigue + t * 0.008).min(100.0);
        self.social = (self.social + t * 0.005).min(100.0);
    }

    /// Check if any need is critical.
    pub fn is_critical(&self) -> bool {
        self.hunger > 80.0 || self.thirst > 80.0 || self.fatigue > 90.0
    }

    /// Get the most urgent need.
    pub fn most_urgent(&self) -> (&'static str, f32) {
        let needs = [
            ("hunger", self.hunger),
            ("thirst", self.thirst),
            ("fatigue", self.fatigue),
            ("shelter", self.shelter),
            ("social", self.social),
        ];
        needs
            .iter()
            .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap())
            .map(|(name, value)| (*name, *value))
            .unwrap()
    }
}

impl Default for Needs {
    fn default() -> Self {
        Self::new()
    }
}

/// A person (human agent) in the simulation.
#[derive(Debug, Clone)]
pub struct Person {
    pub id: EntityId,
    pub name: String,
    pub position: Vec2,
    pub age_years: u16,
    pub life_state: LifeState,
    pub needs: Needs,
    pub health: u8,
    pub household_id: Option<EntityId>,
    pub inventory: Inventory,
    /// Predisposition traits (0-100)
    pub traits: Traits,
    /// Acquired skills (0-100)
    pub skills: Skills,
    pub created_tick: u64,
    pub alive_since_tick: u64,
}

/// Inventory of a person or entity.
#[derive(Debug, Clone, Default)]
pub struct Inventory {
    pub food: u16,
    pub water: u16,
    pub wood: u16,
    pub tools: u8,
}

/// Heritable predisposition traits (0-100 each).
#[derive(Debug, Clone)]
pub struct Traits {
    pub memory: u8,
    pub spatial_reasoning: u8,
    pub learning_rate: u8,
    pub curiosity: u8,
    pub social_aptitude: u8,
    pub manual_coordination: u8,
    pub temperament: u8, // 0 = calm, 100 = excitable
}

impl Traits {
    /// Generate random traits within bounded ranges.
    pub fn random(rng: &mut DeterministicRng) -> Self {
        Traits {
            memory: rng.next_i32_range(30, 70) as u8,
            spatial_reasoning: rng.next_i32_range(30, 70) as u8,
            learning_rate: rng.next_i32_range(30, 70) as u8,
            curiosity: rng.next_i32_range(20, 80) as u8,
            social_aptitude: rng.next_i32_range(30, 70) as u8,
            manual_coordination: rng.next_i32_range(30, 70) as u8,
            temperament: rng.next_i32_range(20, 80) as u8,
        }
    }

    /// Inherit traits from two parents with recombination and mutation.
    pub fn inherit(
        parent1: &Traits,
        parent2: &Traits,
        rng: &mut DeterministicRng,
    ) -> Self {
        fn recombine(a: u8, b: u8, rng: &mut DeterministicRng) -> u8 {
            let weight = rng.next_f64();
            let avg = (a as f64 * weight + b as f64 * (1.0 - weight)) as i32;
            let mutation = rng.next_i32_range(-5, 5);
            (avg + mutation).clamp(10, 90) as u8
        }

        Traits {
            memory: recombine(parent1.memory, parent2.memory, rng),
            spatial_reasoning: recombine(parent1.spatial_reasoning, parent2.spatial_reasoning, rng),
            learning_rate: recombine(parent1.learning_rate, parent2.learning_rate, rng),
            curiosity: recombine(parent1.curiosity, parent2.curiosity, rng),
            social_aptitude: recombine(parent1.social_aptitude, parent2.social_aptitude, rng),
            manual_coordination: recombine(
                parent1.manual_coordination,
                parent2.manual_coordination,
                rng,
            ),
            temperament: recombine(parent1.temperament, parent2.temperament, rng),
        }
    }
}

/// Acquired skills (0-100 each), distinct from traits.
#[derive(Debug, Clone, Default)]
pub struct Skills {
    pub gathering: u8,
    pub building: u8,
    pub crafting: u8,
    pub teaching: u8,
    pub fishing: u8,
    pub farming: u8,
}

impl Person {
    pub fn new(
        id: EntityId,
        name: String,
        position: Vec2,
        traits: Traits,
        created_tick: u64,
    ) -> Self {
        Person {
            id,
            name,
            position,
            age_years: 18,
            life_state: LifeState::Alive,
            needs: Needs::new(),
            health: 100,
            household_id: None,
            inventory: Inventory::default(),
            traits,
            skills: Skills::default(),
            created_tick,
            alive_since_tick: created_tick,
        }
    }

    /// Create a child from two parents.
    pub fn child(
        id: EntityId,
        name: String,
        position: Vec2,
        parent1: &Person,
        parent2: &Person,
        rng: &mut DeterministicRng,
        created_tick: u64,
    ) -> Self {
        let traits = Traits::inherit(&parent1.traits, &parent2.traits, rng);
        Person {
            id,
            name,
            position,
            age_years: 0,
            life_state: LifeState::Alive,
            needs: Needs::new(),
            health: 100,
            household_id: parent1.household_id,
            inventory: Inventory::default(),
            traits,
            skills: Skills::default(),
            created_tick,
            alive_since_tick: created_tick,
        }
    }

    /// Update needs based on elapsed time.
    pub fn update_needs(&mut self, elapsed_ticks: u64) {
        self.needs.update(elapsed_ticks);
        // Aging: roughly 1 year per 10000 ticks
        if elapsed_ticks >= 10000 {
            self.age_years += 1;
        }
    }

    /// Check if this person is an adult.
    pub fn is_adult(&self) -> bool {
        self.age_years >= 18
    }

    /// Check if this person can reproduce.
    pub fn can_reproduce(&self) -> bool {
        self.is_adult() && self.life_state == LifeState::Alive && self.age_years < 50
    }

    /// Kill this person.
    pub fn die(&mut self, _tick: u64) {
        self.life_state = LifeState::Dead;
        // Release household and claims
        self.household_id = None;
    }

    /// Eat food to reduce hunger.
    pub fn eat(&mut self, amount: u16) {
        if self.inventory.food >= amount {
            self.inventory.food -= amount;
            self.needs.hunger = (self.needs.hunger - amount as f32 * 2.0).max(0.0);
        }
    }

    /// Drink water to reduce thirst.
    pub fn drink(&mut self, amount: u16) {
        if self.inventory.water >= amount {
            self.inventory.water -= amount;
            self.needs.thirst = (self.needs.thirst - amount as f32 * 2.0).max(0.0);
        }
    }

    /// Rest to reduce fatigue.
    pub fn rest(&mut self, ticks: u64) {
        self.needs.fatigue = (self.needs.fatigue - ticks as f32 * 0.5).max(0.0);
    }
}

/// An animal in the simulation.
#[derive(Debug, Clone)]
pub struct Animal {
    pub id: EntityId,
    pub species: AnimalSpecies,
    pub position: Vec2,
    pub life_state: LifeState,
    pub energy: f32,
    pub age_ticks: u64,
    pub genome: AnimalGenome,
    pub learned_preferences: LearnedPreferences,
    pub created_tick: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimalSpecies {
    Deer,
    Rabbit,
    Fish,
    Bird,
    Boar,
}

impl AnimalSpecies {
    pub fn base_speed(&self) -> f32 {
        match self {
            AnimalSpecies::Deer => 5.0,
            AnimalSpecies::Rabbit => 8.0,
            AnimalSpecies::Fish => 3.0,
            AnimalSpecies::Bird => 10.0,
            AnimalSpecies::Boar => 4.0,
        }
    }

    pub fn food_needed_per_tick(&self) -> f32 {
        match self {
            AnimalSpecies::Deer => 0.5,
            AnimalSpecies::Rabbit => 0.3,
            AnimalSpecies::Fish => 0.4,
            AnimalSpecies::Bird => 0.2,
            AnimalSpecies::Boar => 0.6,
        }
    }

    pub fn reproduction_interval_ticks(&self) -> u64 {
        match self {
            AnimalSpecies::Deer => 5000,
            AnimalSpecies::Rabbit => 2000,
            AnimalSpecies::Fish => 3000,
            AnimalSpecies::Bird => 4000,
            AnimalSpecies::Boar => 6000,
        }
    }
}

/// Compact animal genome with heritable traits.
#[derive(Debug, Clone)]
pub struct AnimalGenome {
    pub size: u8,           // 0-100
    pub speed: u8,          // 0-100
    pub fertility: u8,      // 0-100
    pub hardiness: u8,      // 0-100 (environmental tolerance)
    pub sociability: u8,    // 0-100
}

impl AnimalGenome {
    pub fn random(species: AnimalSpecies, rng: &mut DeterministicRng) -> Self {
        fn base_variation(base: i32, rng: &mut DeterministicRng) -> u8 {
            (base + rng.next_i32_range(-15, 15)).clamp(20, 80) as u8
        }

        let (size, speed, fertility, hardiness, sociability) = match species {
            AnimalSpecies::Deer => (60, 70, 40, 50, 30),
            AnimalSpecies::Rabbit => (30, 80, 80, 40, 20),
            AnimalSpecies::Fish => (20, 50, 70, 60, 10),
            AnimalSpecies::Bird => (25, 90, 50, 55, 40),
            AnimalSpecies::Boar => (70, 40, 60, 65, 25),
        };

        AnimalGenome {
            size: base_variation(size, rng),
            speed: base_variation(speed, rng),
            fertility: base_variation(fertility, rng),
            hardiness: base_variation(hardiness, rng),
            sociability: base_variation(sociability, rng),
        }
    }

    /// Inherit genome from two parents.
    pub fn inherit(parent1: &AnimalGenome, parent2: &AnimalGenome, rng: &mut DeterministicRng) -> Self {
        fn recombine(a: u8, b: u8, rng: &mut DeterministicRng) -> u8 {
            let weight = rng.next_f64();
            let avg = (a as f64 * weight + b as f64 * (1.0 - weight)) as i32;
            let mutation = rng.next_i32_range(-3, 3);
            (avg + mutation).clamp(10, 90) as u8
        }

        AnimalGenome {
            size: recombine(parent1.size, parent2.size, rng),
            speed: recombine(parent1.speed, parent2.speed, rng),
            fertility: recombine(parent1.fertility, parent2.fertility, rng),
            hardiness: recombine(parent1.hardiness, parent2.hardiness, rng),
            sociability: recombine(parent1.sociability, parent2.sociability, rng),
        }
    }
}

/// Learned preferences and behaviors.
#[derive(Debug, Clone, Default)]
pub struct LearnedPreferences {
    pub favorite_terrain: Option<crate::world::TerrainType>,
    pub learned_danger_zones: Vec<Vec2>,
    pub familiar_routes: Vec<Vec2>,
    pub trust_level: f32, // toward humans, 0-100
}

impl Animal {
    pub fn new(
        id: EntityId,
        species: AnimalSpecies,
        position: Vec2,
        genome: AnimalGenome,
        created_tick: u64,
    ) -> Self {
        Animal {
            id,
            species,
            position,
            life_state: LifeState::Alive,
            energy: 100.0,
            age_ticks: 0,
            genome,
            learned_preferences: LearnedPreferences::default(),
            created_tick,
        }
    }

    /// Create offspring from two parents.
    pub fn offspring(
        id: EntityId,
        species: AnimalSpecies,
        position: Vec2,
        parent1: &Animal,
        parent2: &Animal,
        rng: &mut DeterministicRng,
        created_tick: u64,
    ) -> Self {
        let genome = AnimalGenome::inherit(&parent1.genome, &parent2.genome, rng);
        Animal::new(id, species, position, genome, created_tick)
    }

    /// Update energy based on elapsed time.
    pub fn update_energy(&mut self, elapsed_ticks: u64) {
        let energy_loss = self.species.food_needed_per_tick() * elapsed_ticks as f32;
        self.energy = (self.energy - energy_loss).max(0.0);
        self.age_ticks += elapsed_ticks;
    }

    /// Eat to restore energy.
    pub fn eat(&mut self, amount: f32) {
        self.energy = (self.energy + amount).min(100.0);
    }

    /// Check if this animal is an adult.
    pub fn is_adult(&self) -> bool {
        self.age_ticks >= 2000
    }

    /// Check if this animal can reproduce.
    pub fn can_reproduce(&self) -> bool {
        self.is_adult()
            && self.life_state == LifeState::Alive
            && self.energy > 50.0
            && self.age_ticks < 10000
    }

    /// Move the animal.
    pub fn move_to(&mut self, new_pos: Vec2) {
        self.position = new_pos;
        // Moving costs energy
        self.energy = (self.energy - 0.5).max(0.0);
    }
}

/// A plant or vegetation patch.
#[derive(Debug, Clone)]
pub struct Plant {
    pub id: EntityId,
    pub lineage_id: u64,
    pub position: Vec2,
    pub growth_stage: GrowthStage,
    pub biomass: f32,
    pub traits: PlantTraits,
    pub age_ticks: u64,
    pub created_tick: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GrowthStage {
    Seed,
    Sprout,
    Juvenile,
    Mature,
    Senescent,
    Dead,
}

/// Heritable plant traits.
#[derive(Debug, Clone)]
pub struct PlantTraits {
    pub growth_rate: u8,
    pub max_height: u8,
    pub drought_tolerance: u8,
    pub shade_tolerance: u8,
    pub seed_production: u8,
    pub wood_density: u8,
}

impl PlantTraits {
    pub fn random(rng: &mut DeterministicRng) -> Self {
        PlantTraits {
            growth_rate: rng.next_i32_range(30, 70) as u8,
            max_height: rng.next_i32_range(20, 80) as u8,
            drought_tolerance: rng.next_i32_range(20, 80) as u8,
            shade_tolerance: rng.next_i32_range(20, 80) as u8,
            seed_production: rng.next_i32_range(30, 70) as u8,
            wood_density: rng.next_i32_range(30, 70) as u8,
        }
    }

    pub fn inherit(parent1: &PlantTraits, parent2: &PlantTraits, rng: &mut DeterministicRng) -> Self {
        fn recombine(a: u8, b: u8, rng: &mut DeterministicRng) -> u8 {
            let weight = rng.next_f64();
            let avg = (a as f64 * weight + b as f64 * (1.0 - weight)) as i32;
            let mutation = rng.next_i32_range(-3, 3);
            (avg + mutation).clamp(10, 90) as u8
        }

        PlantTraits {
            growth_rate: recombine(parent1.growth_rate, parent2.growth_rate, rng),
            max_height: recombine(parent1.max_height, parent2.max_height, rng),
            drought_tolerance: recombine(parent1.drought_tolerance, parent2.drought_tolerance, rng),
            shade_tolerance: recombine(parent1.shade_tolerance, parent2.shade_tolerance, rng),
            seed_production: recombine(parent1.seed_production, parent2.seed_production, rng),
            wood_density: recombine(parent1.wood_density, parent2.wood_density, rng),
        }
    }
}

impl Plant {
    pub fn new(
        id: EntityId,
        lineage_id: u64,
        position: Vec2,
        traits: PlantTraits,
        created_tick: u64,
    ) -> Self {
        Plant {
            id,
            lineage_id,
            position,
            growth_stage: GrowthStage::Seed,
            biomass: 1.0,
            traits,
            age_ticks: 0,
            created_tick,
        }
    }

    /// Grow the plant based on elapsed time and conditions.
    pub fn grow(&mut self, elapsed_ticks: u64, water: f32, nutrients: f32) {
        let growth_factor = (self.traits.growth_rate as f32 / 100.0)
            * (water / 100.0)
            * (nutrients / 100.0);
        self.biomass += growth_factor * elapsed_ticks as f32 * 0.001;
        self.age_ticks += elapsed_ticks;

        // Update growth stage
        self.growth_stage = if self.biomass < 5.0 {
            GrowthStage::Seed
        } else if self.biomass < 20.0 {
            GrowthStage::Sprout
        } else if self.biomass < 50.0 {
            GrowthStage::Juvenile
        } else if self.age_ticks < 20000 {
            GrowthStage::Mature
        } else {
            GrowthStage::Senescent
        };
    }

    /// Harvest biomass from this plant.
    pub fn harvest(&mut self, amount: f32) -> f32 {
        let actual = amount.min(self.biomass - 1.0).max(0.0);
        self.biomass -= actual;
        actual
    }

    /// Produce seeds for reproduction.
    pub fn produce_seeds(&self) -> u32 {
        if self.growth_stage == GrowthStage::Mature {
            (self.traits.seed_production as u32 * self.biomass as u32) / 100
        } else {
            0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_person_creation() {
        let mut rng = DeterministicRng::new(12345);
        let traits = Traits::random(&mut rng);
        let person = Person::new(
            EntityId::new(1),
            "Alice".to_string(),
            Vec2::new(5, 5),
            traits,
            0,
        );
        assert_eq!(person.name, "Alice");
        assert_eq!(person.age_years, 18);
        assert_eq!(person.life_state, LifeState::Alive);
    }

    #[test]
    fn test_person_needs_update() {
        let mut rng = DeterministicRng::new(999);
        let traits = Traits::random(&mut rng);
        let mut person = Person::new(
            EntityId::new(1),
            "Bob".to_string(),
            Vec2::new(0, 0),
            traits,
            0,
        );

        person.update_needs(100);
        assert!(person.needs.hunger > 0.0);
        assert!(person.needs.thirst > 0.0);
    }

    #[test]
    fn test_person_eat() {
        let mut rng = DeterministicRng::new(777);
        let traits = Traits::random(&mut rng);
        let mut person = Person::new(
            EntityId::new(1),
            "Carol".to_string(),
            Vec2::new(0, 0),
            traits,
            0,
        );
        person.inventory.food = 100;
        person.needs.hunger = 50.0;

        person.eat(10);
        assert_eq!(person.inventory.food, 90);
        assert!(person.needs.hunger < 50.0);
    }

    #[test]
    fn test_traits_inheritance() {
        let mut rng = DeterministicRng::new(111);
        let t1 = Traits::random(&mut rng);
        let t2 = Traits::random(&mut rng);
        let child = Traits::inherit(&t1, &t2, &mut rng);

        // Child traits should be within bounded range
        assert!(child.memory >= 10 && child.memory <= 90);
        assert!(child.curiosity >= 10 && child.curiosity <= 90);
    }

    #[test]
    fn test_animal_creation() {
        let mut rng = DeterministicRng::new(222);
        let genome = AnimalGenome::random(AnimalSpecies::Deer, &mut rng);
        let animal = Animal::new(
            EntityId::new(1),
            AnimalSpecies::Deer,
            Vec2::new(10, 10),
            genome,
            0,
        );
        assert_eq!(animal.species, AnimalSpecies::Deer);
        assert_eq!(animal.energy, 100.0);
    }

    #[test]
    fn test_animal_genome_inheritance() {
        let mut rng = DeterministicRng::new(333);
        let g1 = AnimalGenome::random(AnimalSpecies::Rabbit, &mut rng);
        let g2 = AnimalGenome::random(AnimalSpecies::Rabbit, &mut rng);
        let child = AnimalGenome::inherit(&g1, &g2, &mut rng);

        assert!(child.size >= 10 && child.size <= 90);
        assert!(child.speed >= 10 && child.speed <= 90);
    }

    #[test]
    fn test_plant_growth() {
        let mut rng = DeterministicRng::new(444);
        let traits = PlantTraits::random(&mut rng);
        let mut plant = Plant::new(
            EntityId::new(1),
            1001,
            Vec2::new(5, 5),
            traits,
            0,
        );

        let initial_biomass = plant.biomass;
        plant.grow(1000, 80.0, 70.0);
        assert!(plant.biomass > initial_biomass);
    }

    #[test]
    fn test_plant_harvest() {
        let mut rng = DeterministicRng::new(555);
        let traits = PlantTraits::random(&mut rng);
        let mut plant = Plant::new(
            EntityId::new(1),
            1001,
            Vec2::new(5, 5),
            traits,
            0,
        );
        plant.biomass = 100.0;

        let harvested = plant.harvest(30.0);
        assert_eq!(harvested, 30.0);
        assert_eq!(plant.biomass, 70.0);
    }

    #[test]
    fn test_person_death() {
        let mut rng = DeterministicRng::new(666);
        let traits = Traits::random(&mut rng);
        let mut person = Person::new(
            EntityId::new(1),
            "David".to_string(),
            Vec2::new(0, 0),
            traits,
            0,
        );
        person.household_id = Some(EntityId::new(100));

        person.die(1000);
        assert_eq!(person.life_state, LifeState::Dead);
        assert_eq!(person.household_id, None);
    }
}

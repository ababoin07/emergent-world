// World state manager for Emergent Worlds
// Ties together terrain, entities, scheduler, and simulation state

use crate::core::{EntityId, Clock, Vec2, DeterministicRng};
use crate::sim::{Scheduler, EventType, ActionRegistry, ActionStatus};
use crate::world::{Terrain, Tile};
use crate::entities::{Person, Animal, Plant, LifeState, AnimalSpecies, Traits, AnimalGenome, PlantTraits};

/// The complete world state.
pub struct World {
    pub seed: u64,
    pub clock: Clock,
    pub terrain: Terrain,
    pub scheduler: Scheduler,
    pub action_registry: ActionRegistry,
    pub rng: DeterministicRng,

    // Entities
    pub people: Vec<Person>,
    pub animals: Vec<Animal>,
    pub plants: Vec<Plant>,

    // Entity ID counter
    next_entity_id: u64,

    // Social registry for households and relationships
    pub social: crate::social::SocialRegistry,

    // Event log for historical record
    pub event_log: Vec<WorldEvent>,
}

/// An event in the world's history.
#[derive(Debug, Clone)]
pub struct WorldEvent {
    pub tick: u64,
    pub event_type: WorldEventType,
    pub description: String,
    pub entity_ids: Vec<EntityId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorldEventType {
    PersonCreated,
    PersonDied,
    AnimalCreated,
    AnimalDied,
    PlantGrown,
    BuildingConstructed,
    BuildingAbandoned,
    ResourceHarvested,
    TerrainChanged,
}

impl World {
    /// Create a new world with the given seed and dimensions.
    pub fn new(seed: u64, width: u32, height: u32) -> Self {
        let terrain = Terrain::generate(width, height, seed);
        let rng = DeterministicRng::new(seed);

        World {
            seed,
            clock: Clock::new(),
            terrain,
            scheduler: Scheduler::new(),
            action_registry: ActionRegistry::new(),
            rng,
            people: Vec::new(),
            animals: Vec::new(),
            plants: Vec::new(),
            next_entity_id: 1,
            social: crate::social::SocialRegistry::new(),
            event_log: Vec::new(),
        }
    }

    /// Generate a unique entity ID.
    fn next_id(&mut self) -> EntityId {
        let id = EntityId::new(self.next_entity_id);
        self.next_entity_id += 1;
        id
    }

    /// Get the next entity ID value (for save/load).
    pub fn next_entity_id_value(&self) -> u64 {
        self.next_entity_id
    }

    /// Add a person to the world.
    pub fn add_person(&mut self, name: String, position: Vec2) -> EntityId {
        let id = self.next_id();
        let traits = Traits::random(&mut self.rng);
        let person = Person::new(id, name.clone(), position, traits, self.clock.tick());
        self.people.push(person);

        self.log_event(
            WorldEventType::PersonCreated,
            format!("{} was born", name),
            vec![id],
        );

        id
    }

    /// Add an animal to the world.
    pub fn add_animal(&mut self, species: AnimalSpecies, position: Vec2) -> EntityId {
        let id = self.next_id();
        let genome = AnimalGenome::random(species, &mut self.rng);
        let animal = Animal::new(id, species, position, genome, self.clock.tick());
        self.animals.push(animal);

        self.log_event(
            WorldEventType::AnimalCreated,
            format!("A {:?} was created", species),
            vec![id],
        );

        id
    }

    /// Add a plant to the world.
    pub fn add_plant(&mut self, position: Vec2) -> EntityId {
        let id = self.next_id();
        let traits = PlantTraits::random(&mut self.rng);
        let lineage_id = self.rng.next_u64();
        let plant = Plant::new(id, lineage_id, position, traits, self.clock.tick());
        self.plants.push(plant);

        id
    }

    /// Log an event to the historical record.
    fn log_event(&mut self, event_type: WorldEventType, description: String, entity_ids: Vec<EntityId>) {
        self.event_log.push(WorldEvent {
            tick: self.clock.tick(),
            event_type,
            description,
            entity_ids,
        });
    }

    /// Get a person by ID.
    pub fn get_person(&self, id: EntityId) -> Option<&Person> {
        self.people.iter().find(|p| p.id == id)
    }

    /// Get a mutable person by ID.
    pub fn get_person_mut(&mut self, id: EntityId) -> Option<&mut Person> {
        self.people.iter_mut().find(|p| p.id == id)
    }

    /// Get an animal by ID.
    pub fn get_animal(&self, id: EntityId) -> Option<&Animal> {
        self.animals.iter().find(|a| a.id == id)
    }

    /// Get a mutable animal by ID.
    pub fn get_animal_mut(&mut self, id: EntityId) -> Option<&mut Animal> {
        self.animals.iter_mut().find(|a| a.id == id)
    }

    /// Advance the simulation by one tick.
    pub fn tick(&mut self) {
        self.clock.advance();
        let current_tick = self.clock.tick();

        // Process due events from scheduler
        let due_events = self.scheduler.collect_due_events(current_tick);

        for (_event_id, event_type, entity_id) in due_events {
            self.handle_event(event_type, entity_id, current_tick);
        }

        // Update all people's needs
        let people_to_kill: Vec<(EntityId, String)> = {
            let mut to_kill = Vec::new();
            for person in &mut self.people {
                if person.life_state == LifeState::Alive {
                    person.update_needs(1);

                    // Check for death from starvation/dehydration
                    if person.needs.hunger >= 100.0 || person.needs.thirst >= 100.0 {
                        to_kill.push((person.id, person.name.clone()));
                    }
                }
            }
            to_kill
        };

        for (pid, name) in people_to_kill {
            if let Some(person) = self.get_person_mut(pid) {
                person.die(current_tick);
                person.household_id = None;
            }
            // Release claims and household membership
            self.social.handle_death(pid);
            self.log_event(
                WorldEventType::PersonDied,
                format!("{} died of neglect", name),
                vec![pid],
            );
        }

        // Update all animals
        let animals_to_kill: Vec<(EntityId, String)> = {
            let mut to_kill = Vec::new();
            for animal in &mut self.animals {
                if animal.life_state == LifeState::Alive {
                    animal.update_energy(1);
                    if animal.energy <= 0.0 {
                        to_kill.push((animal.id, format!("{:?}", animal.species)));
                    }
                }
            }
            to_kill
        };

        for (aid, species) in animals_to_kill {
            if let Some(animal) = self.get_animal_mut(aid) {
                animal.life_state = LifeState::Dead;
            }
            self.log_event(
                WorldEventType::AnimalDied,
                format!("A {} died of starvation", species),
                vec![aid],
            );
        }

        // Grow plants periodically
        if current_tick % 10 == 0 {
            for plant in &mut self.plants {
                // Simple growth: plants need water and nutrients
                // For now, assume adequate conditions
                plant.grow(10, 60.0, 50.0);
            }
        }

        // Regenerate terrain resources periodically
        if current_tick % 25 == 0 {
            self.terrain.regenerate_all(5);
        }
    }

    /// Handle a scheduled event.
    fn handle_event(&mut self, event_type: EventType, entity_id: Option<u64>, current_tick: u64) {
        match event_type {
            EventType::Movement => {
                // Move entities randomly within walkable area
                if let Some(id) = entity_id {
                    let target_id = EntityId::new(id);
                    // Find the person's current position
                    if let Some(person) = self.people.iter().find(|p| p.id == target_id && p.life_state == LifeState::Alive) {
                        let pos = person.position;
                        // Generate random movement
                        let dx = self.rng.next_i32_range(-3, 3);
                        let dy = self.rng.next_i32_range(-3, 3);
                        let new_pos = Vec2::new(pos.x + dx, pos.y + dy);
                        if let Some(tile) = self.terrain.get_tile(new_pos) {
                            if tile.is_walkable() {
                                if let Some(p) = self.get_person_mut(target_id) {
                                    p.position = new_pos;
                                }
                            }
                        }
                    }
                }
            }
            EventType::NeedsUpdate => {
                // Needs are updated every tick already
            }
            EventType::Decision => {
                // Agents make decisions
                self.agents_make_decisions(current_tick);
            }
            EventType::VegetationGrowth => {
                // Plants grow (handled in tick())
            }
            EventType::LifeEvent => {
                // Life events (births, deaths) are handled in tick()
            }
            EventType::AnimalBehavior => {
                // Animal behavior updates
                self.animals_act(current_tick);
            }
            EventType::Custom(_) => {}
        }
    }

    /// Have agents make decisions based on their needs.
    fn agents_make_decisions(&mut self, current_tick: u64) {
        // Collect person IDs that need decisions first to avoid borrow issues
        let person_ids: Vec<EntityId> = self
            .people
            .iter()
            .filter(|p| p.life_state == LifeState::Alive && p.needs.is_critical())
            .map(|p| p.id)
            .collect();

        for pid in person_ids {
            // Get person data needed for decision
            let (position, available_actions) = {
                let person = match self.people.iter().find(|p| p.id == pid) {
                    Some(p) => p,
                    None => continue,
                };
                let actions = self.action_registry.available_affordances(person, &self.terrain);
                (person.position, actions)
            };

            if !available_actions.is_empty() {
                let affordance = available_actions[0].clone();
                let action = self.action_registry.create_action(
                    affordance,
                    position,
                    pid,
                    current_tick,
                );

                // Execute immediate actions (simplified)
                // First get the tile data we need
                let tile_data = self.terrain.get_tile(position).map(|t| (t.food_amount, t.wood_amount, t.terrain_type, t.has_shelter));

                if let Some((food, wood, terrain_type, has_shelter)) = tile_data {
                    // Create a temporary tile for the action
                    let mut temp_tile = Tile::new(position, 0, terrain_type);
                    temp_tile.food_amount = food;
                    temp_tile.wood_amount = wood;
                    temp_tile.has_shelter = has_shelter;

                    if let Some(person) = self.get_person_mut(pid) {
                        let mut action = action;
                        action.status = ActionStatus::InProgress;
                        let result = action.complete(&mut temp_tile, person);

                        // Apply tile changes back
                        if let Some(tile) = self.terrain.get_tile_mut(position) {
                            tile.food_amount = temp_tile.food_amount;
                            tile.wood_amount = temp_tile.wood_amount;
                            tile.has_shelter = temp_tile.has_shelter;
                        }
                        let _ = result;
                    }
                }
            }
        }
    }

    /// Have animals behave (move, eat, etc.).
    fn animals_act(&mut self, _current_tick: u64) {
        // Collect animal IDs first to avoid borrow issues
        let animal_ids: Vec<EntityId> = self
            .animals
            .iter()
            .filter(|a| a.life_state == LifeState::Alive)
            .map(|a| a.id)
            .collect();

        for aid in animal_ids {
            let (position, energy) = {
                let animal = match self.animals.iter().find(|a| a.id == aid) {
                    Some(a) => a,
                    None => continue,
                };
                (animal.position, animal.energy)
            };

            if energy < 30.0 {
                // Try to find food nearby
                let mut found_food = false;
                for radius in 0..5 {
                    for dx in -(radius)..=(radius) {
                        for dy in -(radius)..=(radius) {
                            let check = Vec2::new(position.x + dx, position.y + dy);
                            if let Some(tile) = self.terrain.get_tile(check) {
                                if tile.food_amount > 10 && tile.is_walkable() {
                                    // Move to food and eat
                                    if let Some(animal) = self.get_animal_mut(aid) {
                                        animal.move_to(check);
                                    }
                                    if let Some(t) = self.terrain.get_tile_mut(check) {
                                        let (food, _) = t.harvest(5, 0);
                                        if let Some(animal) = self.get_animal_mut(aid) {
                                            animal.eat(food as f32 * 2.0);
                                        }
                                    }
                                    found_food = true;
                                    break;
                                }
                            }
                        }
                        if found_food {
                            break;
                        }
                    }
                    if found_food {
                        break;
                    }
                }
            } else {
                // Random movement
                let dx = self.rng.next_i32_range(-2, 2);
                let dy = self.rng.next_i32_range(-2, 2);
                let new_pos = Vec2::new(position.x + dx, position.y + dy);
                if let Some(tile) = self.terrain.get_tile(new_pos) {
                    if tile.is_walkable() {
                        if let Some(animal) = self.get_animal_mut(aid) {
                            animal.move_to(new_pos);
                        }
                    }
                }
            }
        }
    }

    /// Seed the world with initial life.
    pub fn seed_initial_life(&mut self, num_people: usize, num_animals: usize, num_plants: usize) {
        // Find walkable starting positions
        let walkable: Vec<Vec2> = self
            .terrain
            .walkable_tiles()
            .iter()
            .map(|t| t.position)
            .collect();

        if walkable.is_empty() {
            return;
        }

        // Add people near the center
        let center = Vec2::new(
            (self.terrain.width / 2) as i32,
            (self.terrain.height / 2) as i32,
        );
        let start_pos = self
            .terrain
            .nearest_walkable(center, 10)
            .unwrap_or(walkable[0]);

        let names = [
            "Alice", "Bob", "Carol", "David", "Eve", "Frank", "Grace", "Henry",
            "Ivy", "Jack", "Kate", "Liam", "Maya", "Noah", "Olivia",
        ];

        for i in 0..num_people {
            let name = names[i % names.len()].to_string();
            let offset_x = self.rng.next_i32_range(-5, 5);
            let offset_y = self.rng.next_i32_range(-5, 5);
            let pos = Vec2::new(start_pos.x + offset_x, start_pos.y + offset_y);
            let pos = self
                .terrain
                .nearest_walkable(pos, 5)
                .unwrap_or(start_pos);
            self.add_person(name, pos);
        }

        // Add animals
        let species_list = [
            AnimalSpecies::Deer,
            AnimalSpecies::Rabbit,
            AnimalSpecies::Bird,
            AnimalSpecies::Boar,
        ];

        for i in 0..num_animals {
            let species = species_list[i % species_list.len()];
            let idx = self.rng.next_bounded(walkable.len() as u64) as usize;
            self.add_animal(species, walkable[idx]);
        }

        // Add plants
        for _ in 0..num_plants {
            let idx = self.rng.next_bounded(walkable.len() as u64) as usize;
            self.add_plant(walkable[idx]);
        }

        // Schedule recurring events
        self.scheduler.schedule_recurring(EventType::Movement, None, 0, 5, 5);
        self.scheduler.schedule_recurring(EventType::NeedsUpdate, None, 0, 10, 3);
        self.scheduler.schedule_recurring(EventType::Decision, None, 0, 20, 7);
        self.scheduler.schedule_recurring(EventType::VegetationGrowth, None, 0, 50, 1);
        self.scheduler.schedule_recurring(EventType::AnimalBehavior, None, 0, 8, 4);
    }

    /// Run the simulation for a number of ticks.
    pub fn run(&mut self, ticks: u64) {
        for _ in 0..ticks {
            self.tick();
        }
    }

    /// Get statistics about the world.
    pub fn stats(&self) -> WorldStats {
        WorldStats {
            tick: self.clock.tick(),
            population: self.people.iter().filter(|p| p.life_state == LifeState::Alive).count(),
            dead_people: self.people.iter().filter(|p| p.life_state == LifeState::Dead).count(),
            animals: self.animals.iter().filter(|a| a.life_state == LifeState::Alive).count(),
            plants: self.plants.len(),
            events_logged: self.event_log.len(),
        }
    }
}

/// Statistics about the world state.
#[derive(Debug, Clone)]
pub struct WorldStats {
    pub tick: u64,
    pub population: usize,
    pub dead_people: usize,
    pub animals: usize,
    pub plants: usize,
    pub events_logged: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_world_creation() {
        let world = World::new(12345, 32, 32);
        assert_eq!(world.seed, 12345);
        assert_eq!(world.clock.tick(), 0);
        assert_eq!(world.people.len(), 0);
    }

    #[test]
    fn test_add_person() {
        let mut world = World::new(999, 32, 32);
        let id = world.add_person("Test".to_string(), Vec2::new(16, 16));
        assert_eq!(world.people.len(), 1);
        assert_eq!(world.people[0].name, "Test");
        assert_eq!(world.people[0].id, id);
    }

    #[test]
    fn test_add_animal() {
        let mut world = World::new(888, 32, 32);
        let id = world.add_animal(AnimalSpecies::Deer, Vec2::new(10, 10));
        assert_eq!(world.animals.len(), 1);
        assert_eq!(world.animals[0].species, AnimalSpecies::Deer);
    }

    #[test]
    fn test_world_tick() {
        let mut world = World::new(777, 32, 32);
        world.add_person("Test".to_string(), Vec2::new(16, 16));

        let initial_tick = world.clock.tick();
        world.tick();
        assert_eq!(world.clock.tick(), initial_tick + 1);
    }

    #[test]
    fn test_seed_initial_life() {
        let mut world = World::new(666, 64, 64);
        world.seed_initial_life(5, 10, 20);

        assert_eq!(world.people.len(), 5);
        assert_eq!(world.animals.len(), 10);
        assert_eq!(world.plants.len(), 20);
    }

    #[test]
    fn test_world_stats() {
        let mut world = World::new(555, 32, 32);
        world.seed_initial_life(3, 5, 10);
        world.run(100);

        let stats = world.stats();
        assert_eq!(stats.tick, 100);
        assert!(stats.population > 0);
    }
}

// Action registry and local planning for Emergent Worlds
// Provides affordances, actions, and bounded goal planning for agents

use crate::core::{EntityId, Vec2};
use crate::entities::Person;
use crate::world::{Terrain, Tile};

/// An affordance — what an object or place permits under current conditions.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Affordance {
    GatherFood,
    GatherWood,
    DrinkWater,
    Rest,
    BuildShelter,
    Socialize,
    MoveTo(Vec2),
    Eat,
    Sleep,
}

impl Affordance {
    /// Check if this affordance is available given the context.
    pub fn is_available(&self, tile: &Tile, person: &Person) -> bool {
        match self {
            Affordance::GatherFood => tile.food_amount > 0 && tile.is_walkable(),
            Affordance::GatherWood => tile.wood_amount > 0 && tile.is_walkable(),
            Affordance::DrinkWater => tile.terrain_type.is_water(),
            Affordance::Rest => tile.is_walkable() && !tile.has_shelter,
            Affordance::BuildShelter => {
                tile.is_walkable() && !tile.has_shelter && person.inventory.wood >= 10
            }
            Affordance::Socialize => tile.occupant.is_some(),
            Affordance::MoveTo(_) => tile.is_walkable(),
            Affordance::Eat => person.inventory.food > 0,
            Affordance::Sleep => tile.has_shelter || tile.is_walkable(),
        }
    }

    /// Get the labor cost in ticks.
    pub fn labor_cost(&self) -> u64 {
        match self {
            Affordance::GatherFood => 10,
            Affordance::GatherWood => 15,
            Affordance::DrinkWater => 5,
            Affordance::Rest => 50,
            Affordance::BuildShelter => 100,
            Affordance::Socialize => 30,
            Affordance::MoveTo(_) => 5,
            Affordance::Eat => 5,
            Affordance::Sleep => 200,
        }
    }

    /// Get the resource yield.
    pub fn resource_yield(&self) -> (u16, u16, u16) {
        // (food, wood, water)
        match self {
            Affordance::GatherFood => (20, 0, 0),
            Affordance::GatherWood => (0, 15, 0),
            Affordance::DrinkWater => (0, 0, 30),
            _ => (0, 0, 0),
        }
    }
}

/// An action that an agent can perform.
#[derive(Debug, Clone)]
pub struct Action {
    pub id: u64,
    pub affordance: Affordance,
    pub target: Vec2,
    pub performer: EntityId,
    pub status: ActionStatus,
    pub started_tick: u64,
    pub duration_ticks: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionStatus {
    Pending,
    InProgress,
    Completed,
    Failed,
    Cancelled,
}

impl Action {
    pub fn new(
        id: u64,
        affordance: Affordance,
        target: Vec2,
        performer: EntityId,
        start_tick: u64,
    ) -> Self {
        let duration = affordance.labor_cost();
        Action {
            id,
            affordance,
            target,
            performer,
            status: ActionStatus::Pending,
            started_tick: start_tick,
            duration_ticks: duration,
        }
    }

    /// Check if this action is complete at the given tick.
    pub fn is_complete(&self, current_tick: u64) -> bool {
        current_tick >= self.started_tick + self.duration_ticks
    }

    /// Complete this action and return the results.
    pub fn complete(&mut self, tile: &mut Tile, person: &mut Person) -> ActionResult {
        if self.status != ActionStatus::InProgress {
            return ActionResult::NotStarted;
        }

        let (food, wood, water) = self.affordance.resource_yield();

        match self.affordance {
            Affordance::GatherFood => {
                let (actual_food, _) = tile.harvest(food, 0);
                person.inventory.food += actual_food;
                person.needs.hunger = (person.needs.hunger - 10.0).max(0.0);
                self.status = ActionStatus::Completed;
                ActionResult::Success
            }
            Affordance::GatherWood => {
                let (_, actual_wood) = tile.harvest(0, wood);
                person.inventory.wood += actual_wood;
                self.status = ActionStatus::Completed;
                ActionResult::Success
            }
            Affordance::DrinkWater => {
                person.inventory.water += water;
                person.needs.thirst = (person.needs.thirst - 20.0).max(0.0);
                self.status = ActionStatus::Completed;
                ActionResult::Success
            }
            Affordance::Rest | Affordance::Sleep => {
                person.needs.fatigue = (person.needs.fatigue - 50.0).max(0.0);
                self.status = ActionStatus::Completed;
                ActionResult::Success
            }
            Affordance::Eat => {
                person.eat(10);
                self.status = ActionStatus::Completed;
                ActionResult::Success
            }
            Affordance::BuildShelter => {
                if person.inventory.wood >= 10 {
                    person.inventory.wood -= 10;
                    tile.has_shelter = true;
                    person.skills.building = (person.skills.building + 5).min(100);
                    self.status = ActionStatus::Completed;
                    ActionResult::Success
                } else {
                    self.status = ActionStatus::Failed;
                    ActionResult::InsufficientResources
                }
            }
            _ => {
                self.status = ActionStatus::Completed;
                ActionResult::Success
            }
        }
    }

    /// Cancel this action.
    pub fn cancel(&mut self) {
        self.status = ActionStatus::Cancelled;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionResult {
    Success,
    Failed,
    NotStarted,
    InsufficientResources,
    InvalidTarget,
}

/// A goal that an agent is pursuing.
#[derive(Debug, Clone)]
pub struct Goal {
    pub id: u64,
    pub description: String,
    pub priority: u8, // 1-10, higher = more important
    pub actions: Vec<Action>,
    pub status: GoalStatus,
    pub created_tick: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GoalStatus {
    Active,
    Completed,
    Failed,
    Abandoned,
}

impl Goal {
    pub fn new(id: u64, description: String, priority: u8, created_tick: u64) -> Self {
        Goal {
            id,
            description,
            priority,
            actions: Vec::new(),
            status: GoalStatus::Active,
            created_tick,
        }
    }

    /// Add an action to this goal.
    pub fn add_action(&mut self, action: Action) {
        self.actions.push(action);
    }

    /// Check if all actions are complete.
    pub fn is_complete(&self) -> bool {
        self.actions
            .iter()
            .all(|a| a.status == ActionStatus::Completed)
    }

    /// Check if any action failed.
    pub fn has_failure(&self) -> bool {
        self.actions
            .iter()
            .any(|a| a.status == ActionStatus::Failed)
    }
}

/// The action registry — available affordances and action templates.
pub struct ActionRegistry {
    next_action_id: u64,
    next_goal_id: u64,
}

impl ActionRegistry {
    pub fn new() -> Self {
        ActionRegistry {
            next_action_id: 1,
            next_goal_id: 1,
        }
    }

    /// Get all available affordances for a person at a position.
    pub fn available_affordances(
        &self,
        person: &Person,
        terrain: &Terrain,
    ) -> Vec<Affordance> {
        let mut available = Vec::new();

        if let Some(tile) = terrain.get_tile(person.position) {
            let candidates = [
                Affordance::GatherFood,
                Affordance::GatherWood,
                Affordance::DrinkWater,
                Affordance::Rest,
                Affordance::BuildShelter,
                Affordance::Eat,
                Affordance::Sleep,
            ];

            for affordance in candidates {
                if affordance.is_available(tile, person) {
                    available.push(affordance);
                }
            }
        }

        available
    }

    /// Create a new action.
    pub fn create_action(
        &mut self,
        affordance: Affordance,
        target: Vec2,
        performer: EntityId,
        start_tick: u64,
    ) -> Action {
        let id = self.next_action_id;
        self.next_action_id += 1;
        Action::new(id, affordance, target, performer, start_tick)
    }

    /// Create a new goal.
    pub fn create_goal(&mut self, description: String, priority: u8, created_tick: u64) -> Goal {
        let id = self.next_goal_id;
        self.next_goal_id += 1;
        Goal::new(id, description, priority, created_tick)
    }

    /// Plan actions to satisfy a need.
    pub fn plan_for_need(
        &mut self,
        person: &Person,
        terrain: &Terrain,
        current_tick: u64,
    ) -> Option<Goal> {
        let (need, urgency) = person.needs.most_urgent();

        if urgency < 30.0 {
            return None; // No urgent need
        }

        let priority = ((urgency / 10.0) as u8).clamp(1, 10);
        let mut goal = self.create_goal(
            format!("Address {}", need),
            priority,
            current_tick,
        );

        // Find the best action for this need
        let available = self.available_affordances(person, terrain);

        let action_affordance = match need {
            "hunger" => {
                if person.inventory.food > 0 {
                    Some(Affordance::Eat)
                } else {
                    available
                        .iter()
                        .find(|a| matches!(a, Affordance::GatherFood))
                        .cloned()
                }
            }
            "thirst" => {
                if person.inventory.water > 0 {
                    // Drink from inventory
                    None // Handle separately
                } else {
                    available
                        .iter()
                        .find(|a| matches!(a, Affordance::DrinkWater))
                        .cloned()
                }
            }
            "fatigue" => available
                .iter()
                .find(|a| matches!(a, Affordance::Rest | Affordance::Sleep))
                .cloned(),
            _ => None,
        };

        if let Some(affordance) = action_affordance {
            let action = self.create_action(
                affordance,
                person.position,
                person.id,
                current_tick,
            );
            goal.add_action(action);
            return Some(goal);
        }

        // Need to move to a better location
        if let Some(target) = self.find_target_for_need(person, terrain, need) {
            let move_action = self.create_action(
                Affordance::MoveTo(target),
                target,
                person.id,
                current_tick,
            );
            goal.add_action(move_action);
            return Some(goal);
        }

        None
    }

    /// Find a target location for a need.
    fn find_target_for_need(
        &self,
        person: &Person,
        terrain: &Terrain,
        need: &str,
    ) -> Option<Vec2> {
        let max_search_radius = 20;

        for radius in 0..=max_search_radius {
            for dx in -(radius as i32)..=(radius as i32) {
                for dy in -(radius as i32)..=(radius as i32) {
                    if dx.abs() != radius as i32 && dy.abs() != radius as i32 {
                        continue;
                    }

                    let check = Vec2::new(person.position.x + dx, person.position.y + dy);
                    if let Some(tile) = terrain.get_tile(check) {
                        let matches = match need {
                            "hunger" => tile.food_amount > 50,
                            "thirst" => tile.terrain_type.is_water(),
                            "fatigue" => tile.has_shelter,
                            _ => false,
                        };

                        if matches && tile.is_walkable() {
                            return Some(check);
                        }
                    }
                }
            }
        }

        None
    }
}

impl Default for ActionRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::DeterministicRng;
    use crate::entities::Traits;
    use crate::world::TerrainType;

    #[test]
    fn test_affordance_availability() {
        let mut rng = DeterministicRng::new(123);
        let traits = Traits::random(&mut rng);
        let person = Person::new(
            EntityId::new(1),
            "Test".to_string(),
            Vec2::new(0, 0),
            traits,
            0,
        );

        let mut tile = Tile::new(Vec2::new(0, 0), 10, TerrainType::Grass);
        tile.food_amount = 100;

        assert!(Affordance::GatherFood.is_available(&tile, &person));
        assert!(!Affordance::DrinkWater.is_available(&tile, &person));
    }

    #[test]
    fn test_action_creation() {
        let mut registry = ActionRegistry::new();
        let action = registry.create_action(
            Affordance::GatherFood,
            Vec2::new(5, 5),
            EntityId::new(1),
            0,
        );

        assert_eq!(action.id, 1);
        assert_eq!(action.status, ActionStatus::Pending);
        assert_eq!(action.duration_ticks, 10);
    }

    #[test]
    fn test_action_completion() {
        let mut registry = ActionRegistry::new();
        let mut action = registry.create_action(
            Affordance::GatherFood,
            Vec2::new(5, 5),
            EntityId::new(1),
            0,
        );
        action.status = ActionStatus::InProgress;

        let mut rng = DeterministicRng::new(456);
        let traits = Traits::random(&mut rng);
        let mut person = Person::new(
            EntityId::new(1),
            "Test".to_string(),
            Vec2::new(5, 5),
            traits,
            0,
        );

        let mut tile = Tile::new(Vec2::new(5, 5), 10, TerrainType::Grass);
        tile.food_amount = 100;

        let result = action.complete(&mut tile, &mut person);
        assert_eq!(result, ActionResult::Success);
        assert_eq!(action.status, ActionStatus::Completed);
        assert!(person.inventory.food > 0);
    }

    #[test]
    fn test_goal_creation() {
        let mut registry = ActionRegistry::new();
        let mut goal = registry.create_goal("Find food".to_string(), 8, 0);

        let action = registry.create_action(
            Affordance::GatherFood,
            Vec2::new(5, 5),
            EntityId::new(1),
            0,
        );
        goal.add_action(action);

        assert_eq!(goal.actions.len(), 1);
        assert!(!goal.is_complete());
    }

    #[test]
    fn test_available_affordances() {
        let registry = ActionRegistry::new();
        let mut rng = DeterministicRng::new(789);
        let traits = Traits::random(&mut rng);
        let mut person = Person::new(
            EntityId::new(1),
            "Test".to_string(),
            Vec2::new(5, 5),
            traits,
            0,
        );
        person.inventory.food = 10;

        let terrain = Terrain::generate(10, 10, 42);
        let available = registry.available_affordances(&person, &terrain);

        // Should have Eat available since person has food
        assert!(available.iter().any(|a| matches!(a, Affordance::Eat)));
    }
}

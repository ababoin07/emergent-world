// Terminal-based ASCII rendering for Emergent Worlds (fallback/inspection view).

use crate::core::EntityId;
use crate::world::{World, TerrainType};
use crate::entities::LifeState;

/// Render the world to a string (ASCII art).
pub fn render_world(world: &World) -> String {
    let mut output = String::new();
    let width = world.terrain.width as usize;
    let height = world.terrain.height as usize;

    output.push_str(&format!(
        "Emergent Worlds — Tick {} | Pop: {} | Animals: {} | Plants: {}\n",
        world.clock.tick(),
        world.people.iter().filter(|p| p.life_state == LifeState::Alive).count(),
        world.animals.iter().filter(|a| a.life_state == LifeState::Alive).count(),
        world.plants.len()
    ));
    output.push_str(&"=".repeat(width + 2));
    output.push('\n');

    let mut grid: Vec<Vec<char>> = vec![vec![' '; width]; height];

    for tile in &world.terrain.tiles {
        let x = tile.position.x as usize;
        let y = tile.position.y as usize;
        if x < width && y < height {
            grid[y][x] = terrain_char(tile.terrain_type);
        }
    }

    for plant in &world.plants {
        let x = plant.position.x as usize;
        let y = plant.position.y as usize;
        if x < width && y < height {
            grid[y][x] = match plant.growth_stage {
                crate::entities::GrowthStage::Seed => '.',
                crate::entities::GrowthStage::Sprout => '*',
                crate::entities::GrowthStage::Juvenile => 'v',
                crate::entities::GrowthStage::Mature => 'T',
                crate::entities::GrowthStage::Senescent => 't',
                crate::entities::GrowthStage::Dead => 'x',
            };
        }
    }

    for animal in &world.animals {
        if animal.life_state != LifeState::Alive {
            continue;
        }
        let x = animal.position.x as usize;
        let y = animal.position.y as usize;
        if x < width && y < height {
            grid[y][x] = match animal.species {
                crate::entities::AnimalSpecies::Deer => 'D',
                crate::entities::AnimalSpecies::Rabbit => 'r',
                crate::entities::AnimalSpecies::Fish => '~',
                crate::entities::AnimalSpecies::Bird => 'b',
                crate::entities::AnimalSpecies::Boar => 'B',
            };
        }
    }

    for person in &world.people {
        if person.life_state != LifeState::Alive {
            continue;
        }
        let x = person.position.x as usize;
        let y = person.position.y as usize;
        if x < width && y < height {
            grid[y][x] = '@';
        }
    }

    for row in grid {
        output.push('|');
        for c in row {
            output.push(c);
        }
        output.push('|');
        output.push('\n');
    }

    output.push_str(&"=".repeat(width + 2));
    output.push('\n');
    output.push_str("Legend: @=person D=deer r=rabbit b=bird B=boar T=tree v=plant ~=water .=sand ,=grass\n");
    output
}

fn terrain_char(t: TerrainType) -> char {
    match t {
        TerrainType::Water => '~',
        TerrainType::Sand => '.',
        TerrainType::Grass => ',',
        TerrainType::Forest => 'T',
        TerrainType::Rock => '^',
        TerrainType::Snow => '*',
    }
}

/// Render a person inspector.
pub fn render_person_info(world: &World, person_id: EntityId) -> String {
    if let Some(p) = world.people.iter().find(|p| p.id == person_id) {
        let mut output = String::new();
        output.push_str(&format!("=== Person: {} ===\n", p.name));
        output.push_str(&format!("ID: {:?}\n", p.id));
        output.push_str(&format!("Age: {} years\n", p.age_years));
        output.push_str(&format!("State: {:?}\n", p.life_state));
        output.push_str(&format!("Position: ({}, {})\n", p.position.x, p.position.y));
        output.push_str(&format!("Health: {}%\n", p.health));
        output.push_str(&format!("Household: {:?}\n", p.household_id));
        output.push_str("\nNeeds:\n");
        output.push_str(&format!("  Hunger: {:.1}%\n", p.needs.hunger));
        output.push_str(&format!("  Thirst: {:.1}%\n", p.needs.thirst));
        output.push_str(&format!("  Fatigue: {:.1}%\n", p.needs.fatigue));
        output.push_str(&format!("  Social: {:.1}%\n", p.needs.social));
        output.push_str("\nInventory:\n");
        output.push_str(&format!("  Food: {}\n", p.inventory.food));
        output.push_str(&format!("  Water: {}\n", p.inventory.water));
        output.push_str(&format!("  Wood: {}\n", p.inventory.wood));
        output.push_str("\nTraits:\n");
        output.push_str(&format!("  Memory: {}\n", p.traits.memory));
        output.push_str(&format!("  Curiosity: {}\n", p.traits.curiosity));
        output.push_str(&format!("  Social: {}\n", p.traits.social_aptitude));
        output.push_str("\nSkills:\n");
        output.push_str(&format!("  Gathering: {}\n", p.skills.gathering));
        output.push_str(&format!("  Building: {}\n", p.skills.building));
        output
    } else {
        format!("Person {:?} not found", person_id)
    }
}

/// Render recent events.
pub fn render_event_feed(world: &World, count: usize) -> String {
    let mut output = String::new();
    output.push_str("=== Recent Events ===\n");
    let recent: Vec<_> = world.event_log.iter().rev().take(count).collect();
    for event in recent.iter().rev() {
        output.push_str(&format!("[{}] {}\n", event.tick, event.description));
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::state::World;
    use crate::core::Vec2;
    use crate::entities::{AnimalSpecies, LifeState};

    #[test]
    fn test_render_world() {
        let mut world = World::new(12345, 16, 16);
        world.add_person("Test".to_string(), Vec2::new(8, 8));
        world.add_animal(AnimalSpecies::Deer, Vec2::new(5, 5));

        let output = render_world(&world);
        assert!(output.contains("Emergent Worlds"));
        assert!(output.contains("@"));
        assert!(output.contains("D"));
    }

    #[test]
    fn test_render_person_info() {
        let mut world = World::new(999, 16, 16);
        let pid = world.add_person("Alice".to_string(), Vec2::new(8, 8));

        let output = render_person_info(&world, pid);
        assert!(output.contains("Alice"));
        assert!(output.contains("Hunger"));
    }

    #[test]
    fn test_render_event_feed() {
        let mut world = World::new(777, 16, 16);
        world.add_person("Bob".to_string(), Vec2::new(8, 8));

        let output = render_event_feed(&world, 5);
        assert!(output.contains("Recent Events"));
        assert!(output.contains("Bob was born"));
    }
}

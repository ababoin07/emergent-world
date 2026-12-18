// Save/load and persistence for Emergent Worlds
// P01.07: Historical identity and persistence

use crate::world::state::World;
use crate::social::SocialRegistry;

/// Save file version.
pub const SAVE_VERSION: u32 = 1;

/// Complete save data for a world.
#[derive(Debug, Clone)]
pub struct SaveData {
    pub version: u32,
    pub seed: u64,
    pub clock_tick: u64,
    pub rng_state: u64,
    pub next_entity_id: u64,
    pub terrain: TerrainSave,
    pub people: Vec<PersonSave>,
    pub animals: Vec<AnimalSave>,
    pub plants: Vec<PlantSave>,
    pub households: Vec<HouseholdSave>,
    pub relationships: Vec<RelationshipSave>,
    pub claims: Vec<ClaimSave>,
    pub event_log: Vec<EventSave>,
}

#[derive(Debug, Clone)]
pub struct TerrainSave {
    pub width: u32,
    pub height: u32,
    pub tiles: Vec<TileSave>,
}

#[derive(Debug, Clone)]
pub struct TileSave {
    pub x: i32,
    pub y: i32,
    pub elevation: i16,
    pub terrain_type: String,
    pub soil_fertility: u8,
    pub moisture: u8,
    pub food_amount: u16,
    pub wood_amount: u16,
    pub has_shelter: bool,
    pub occupant: Option<u64>,
}

#[derive(Debug, Clone)]
pub struct PersonSave {
    pub id: u64,
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub age_years: u16,
    pub life_state: String,
    pub needs: NeedsSave,
    pub health: u8,
    pub household_id: Option<u64>,
    pub inventory: InventorySave,
    pub traits: TraitsSave,
    pub skills: SkillsSave,
    pub created_tick: u64,
    pub alive_since_tick: u64,
}

#[derive(Debug, Clone)]
pub struct NeedsSave {
    pub hunger: f32,
    pub thirst: f32,
    pub fatigue: f32,
    pub shelter: f32,
    pub social: f32,
}

#[derive(Debug, Clone)]
pub struct InventorySave {
    pub food: u16,
    pub water: u16,
    pub wood: u16,
    pub tools: u8,
}

#[derive(Debug, Clone)]
pub struct TraitsSave {
    pub memory: u8,
    pub spatial_reasoning: u8,
    pub learning_rate: u8,
    pub curiosity: u8,
    pub social_aptitude: u8,
    pub manual_coordination: u8,
    pub temperament: u8,
}

#[derive(Debug, Clone)]
pub struct SkillsSave {
    pub gathering: u8,
    pub building: u8,
    pub crafting: u8,
    pub teaching: u8,
    pub fishing: u8,
    pub farming: u8,
}

#[derive(Debug, Clone)]
pub struct AnimalSave {
    pub id: u64,
    pub species: String,
    pub x: i32,
    pub y: i32,
    pub life_state: String,
    pub energy: f32,
    pub age_ticks: u64,
    pub genome: GenomeSave,
    pub created_tick: u64,
}

#[derive(Debug, Clone)]
pub struct GenomeSave {
    pub size: u8,
    pub speed: u8,
    pub fertility: u8,
    pub hardiness: u8,
    pub sociability: u8,
}

#[derive(Debug, Clone)]
pub struct PlantSave {
    pub id: u64,
    pub lineage_id: u64,
    pub x: i32,
    pub y: i32,
    pub growth_stage: String,
    pub biomass: f32,
    pub traits: PlantTraitsSave,
    pub age_ticks: u64,
    pub created_tick: u64,
}

#[derive(Debug, Clone)]
pub struct PlantTraitsSave {
    pub growth_rate: u8,
    pub max_height: u8,
    pub drought_tolerance: u8,
    pub shade_tolerance: u8,
    pub seed_production: u8,
    pub wood_density: u8,
}

#[derive(Debug, Clone)]
pub struct HouseholdSave {
    pub id: u64,
    pub name: String,
    pub members: Vec<u64>,
    pub food: u16,
    pub water: u16,
    pub wood: u16,
    pub tools: u8,
    pub created_tick: u64,
}

#[derive(Debug, Clone)]
pub struct RelationshipSave {
    pub from: u64,
    pub to: u64,
    pub rel_type: String,
    pub strength: u8,
    pub created_tick: u64,
}

#[derive(Debug, Clone)]
pub struct ClaimSave {
    pub claim_id: u64,
    pub claimant: u64,
    pub target_type: String,
    pub target_id: u64,
    pub claim_type: String,
    pub created_tick: u64,
    pub active: bool,
}

#[derive(Debug, Clone)]
pub struct EventSave {
    pub tick: u64,
    pub event_type: String,
    pub description: String,
    pub entity_ids: Vec<u64>,
}

/// Save the world to a SaveData struct.
pub fn save_world(world: &World, social: &SocialRegistry) -> SaveData {
    SaveData {
        version: SAVE_VERSION,
        seed: world.seed,
        clock_tick: world.clock.tick(),
        rng_state: world.rng.state(),
        next_entity_id: world.next_entity_id_value(),
        terrain: TerrainSave {
            width: world.terrain.width,
            height: world.terrain.height,
            tiles: world
                .terrain
                .tiles
                .iter()
                .map(|t| TileSave {
                    x: t.position.x,
                    y: t.position.y,
                    elevation: t.elevation,
                    terrain_type: format!("{:?}", t.terrain_type),
                    soil_fertility: t.soil_fertility,
                    moisture: t.moisture,
                    food_amount: t.food_amount,
                    wood_amount: t.wood_amount,
                    has_shelter: t.has_shelter,
                    occupant: t.occupant.map(|id| id.value()),
                })
                .collect(),
        },
        people: world
            .people
            .iter()
            .map(|p| PersonSave {
                id: p.id.value(),
                name: p.name.clone(),
                x: p.position.x,
                y: p.position.y,
                age_years: p.age_years,
                life_state: format!("{:?}", p.life_state),
                needs: NeedsSave {
                    hunger: p.needs.hunger,
                    thirst: p.needs.thirst,
                    fatigue: p.needs.fatigue,
                    shelter: p.needs.shelter,
                    social: p.needs.social,
                },
                health: p.health,
                household_id: p.household_id.map(|id| id.value()),
                inventory: InventorySave {
                    food: p.inventory.food,
                    water: p.inventory.water,
                    wood: p.inventory.wood,
                    tools: p.inventory.tools,
                },
                traits: TraitsSave {
                    memory: p.traits.memory,
                    spatial_reasoning: p.traits.spatial_reasoning,
                    learning_rate: p.traits.learning_rate,
                    curiosity: p.traits.curiosity,
                    social_aptitude: p.traits.social_aptitude,
                    manual_coordination: p.traits.manual_coordination,
                    temperament: p.traits.temperament,
                },
                skills: SkillsSave {
                    gathering: p.skills.gathering,
                    building: p.skills.building,
                    crafting: p.skills.crafting,
                    teaching: p.skills.teaching,
                    fishing: p.skills.fishing,
                    farming: p.skills.farming,
                },
                created_tick: p.created_tick,
                alive_since_tick: p.alive_since_tick,
            })
            .collect(),
        animals: world
            .animals
            .iter()
            .map(|a| AnimalSave {
                id: a.id.value(),
                species: format!("{:?}", a.species),
                x: a.position.x,
                y: a.position.y,
                life_state: format!("{:?}", a.life_state),
                energy: a.energy,
                age_ticks: a.age_ticks,
                genome: GenomeSave {
                    size: a.genome.size,
                    speed: a.genome.speed,
                    fertility: a.genome.fertility,
                    hardiness: a.genome.hardiness,
                    sociability: a.genome.sociability,
                },
                created_tick: a.created_tick,
            })
            .collect(),
        plants: world
            .plants
            .iter()
            .map(|p| PlantSave {
                id: p.id.value(),
                lineage_id: p.lineage_id,
                x: p.position.x,
                y: p.position.y,
                growth_stage: format!("{:?}", p.growth_stage),
                biomass: p.biomass,
                traits: PlantTraitsSave {
                    growth_rate: p.traits.growth_rate,
                    max_height: p.traits.max_height,
                    drought_tolerance: p.traits.drought_tolerance,
                    shade_tolerance: p.traits.shade_tolerance,
                    seed_production: p.traits.seed_production,
                    wood_density: p.traits.wood_density,
                },
                age_ticks: p.age_ticks,
                created_tick: p.created_tick,
            })
            .collect(),
        households: social
            .households
            .iter()
            .map(|h| HouseholdSave {
                id: h.id.value(),
                name: h.name.clone(),
                members: h.members.iter().map(|id| id.value()).collect(),
                food: h.shared_resources.food,
                water: h.shared_resources.water,
                wood: h.shared_resources.wood,
                tools: h.shared_resources.tools,
                created_tick: h.created_tick,
            })
            .collect(),
        relationships: social
            .relationships
            .iter()
            .map(|r| RelationshipSave {
                from: r.from.value(),
                to: r.to.value(),
                rel_type: format!("{:?}", r.rel_type),
                strength: r.strength,
                created_tick: r.created_tick,
            })
            .collect(),
        claims: social
            .claims
            .iter()
            .map(|c| ClaimSave {
                claim_id: c.claim_id,
                claimant: c.claimant.value(),
                target_type: format!("{:?}", c.target_type),
                target_id: c.target_id,
                claim_type: format!("{:?}", c.claim_type),
                created_tick: c.created_tick,
                active: c.active,
            })
            .collect(),
        event_log: world
            .event_log
            .iter()
            .map(|e| EventSave {
                tick: e.tick,
                event_type: format!("{:?}", e.event_type),
                description: e.description.clone(),
                entity_ids: e.entity_ids.iter().map(|id| id.value()).collect(),
            })
            .collect(),
    }
}

/// Serialize save data to a string (simple text format).
pub fn serialize_save(data: &SaveData) -> String {
    let mut output = String::new();
    output.push_str(&format!("version={}\n", data.version));
    output.push_str(&format!("seed={}\n", data.seed));
    output.push_str(&format!("tick={}\n", data.clock_tick));
    output.push_str(&format!("rng_state={}\n", data.rng_state));
    output.push_str(&format!("next_id={}\n", data.next_entity_id));
    output.push_str(&format!("terrain={}x{}\n", data.terrain.width, data.terrain.height));
    output.push_str(&format!("people={}\n", data.people.len()));
    output.push_str(&format!("animals={}\n", data.animals.len()));
    output.push_str(&format!("plants={}\n", data.plants.len()));
    output.push_str(&format!("events={}\n", data.event_log.len()));
    output.push_str("---\n");

    // Serialize people (simplified: id, name, x, y, age, state)
    for p in &data.people {
        output.push_str(&format!(
            "P|{}|{}|{}|{}|{}|{}|{}|{}\n",
            p.id, p.name, p.x, p.y, p.age_years, p.life_state, p.health, p.created_tick
        ));
    }

    // Serialize animals (simplified: id, species, x, y, state, energy)
    for a in &data.animals {
        output.push_str(&format!(
            "A|{}|{}|{}|{}|{}|{}|{}\n",
            a.id, a.species, a.x, a.y, a.life_state, a.energy, a.age_ticks
        ));
    }

    // Serialize plants (simplified: id, lineage, x, y, stage, biomass)
    for p in &data.plants {
        output.push_str(&format!(
            "L|{}|{}|{}|{}|{}|{}|{}\n",
            p.id, p.lineage_id, p.x, p.y, p.growth_stage, p.biomass, p.age_ticks
        ));
    }

    output
}

/// Save the world to a file.
pub fn save_to_file(world: &World, social: &SocialRegistry, path: &str) -> Result<(), String> {
    let data = save_world(world, social);
    let serialized = serialize_save(&data);
    std::fs::write(path, serialized).map_err(|e| format!("Failed to write save file: {}", e))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::state::World;
    use crate::core::Vec2;
    use crate::entities::AnimalSpecies;
    use crate::social::SocialRegistry;

    #[test]
    fn test_save_creation() {
        let mut world = World::new(12345, 32, 32);
        world.add_person("Test".to_string(), Vec2::new(16, 16));
        world.add_animal(AnimalSpecies::Deer, Vec2::new(10, 10));

        let social = SocialRegistry::new();
        let save = save_world(&world, &social);

        assert_eq!(save.version, SAVE_VERSION);
        assert_eq!(save.seed, 12345);
        assert_eq!(save.people.len(), 1);
        assert_eq!(save.animals.len(), 1);
    }

    #[test]
    fn test_serialization() {
        let mut world = World::new(999, 32, 32);
        world.add_person("Alice".to_string(), Vec2::new(16, 16));

        let social = SocialRegistry::new();
        let save = save_world(&world, &social);
        let serialized = serialize_save(&save);

        assert!(serialized.contains("version=1"));
        assert!(serialized.contains("seed=999"));
        assert!(serialized.contains("P|"));
        assert!(serialized.contains("Alice"));
    }
}

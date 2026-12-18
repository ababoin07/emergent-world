// Emergent Worlds - Library root
// An isometric, retro pixel-art god game with emergent architecture,
// autonomous agents, ecology, and civilization simulation.

pub mod core;
pub mod sim;
pub mod world;
pub mod entities;
pub mod social;
pub mod io;
pub mod render;

pub use core::{EntityId, Clock, Vec2, Vec3, DeterministicRng};
pub use sim::{Scheduler, EventType, ActionRegistry, Action, Affordance, Goal};
pub use world::{Terrain, Tile, TerrainType, World, WorldEvent, WorldEventType, WorldStats};
pub use entities::{Person, Animal, Plant, Needs, Traits, Skills, LifeState, AnimalSpecies, GrowthStage};
pub use social::{SocialRegistry, Household, Relationship, Claim, RelationshipType, ClaimType, ClaimTarget};
pub use io::{save_world, save_to_file, SaveData};
pub use render::{render_world, render_person_info, render_event_feed, GraphicalRenderer, RenderInput};

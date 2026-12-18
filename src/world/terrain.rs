// World state and terrain for Emergent Worlds

use crate::core::{Vec2, EntityId, DeterministicRng};

/// Terrain tile type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerrainType {
    Water,
    Sand,
    Grass,
    Forest,
    Rock,
    Snow,
}

impl TerrainType {
    /// Check if this terrain is walkable.
    pub fn is_walkable(&self) -> bool {
        !matches!(self, TerrainType::Water | TerrainType::Rock | TerrainType::Snow)
    }

    /// Check if this terrain contains water.
    pub fn is_water(&self) -> bool {
        matches!(self, TerrainType::Water)
    }

    /// Base food productivity (0-100).
    pub fn food_productivity(&self) -> u8 {
        match self {
            TerrainType::Water => 20,
            TerrainType::Sand => 5,
            TerrainType::Grass => 60,
            TerrainType::Forest => 40,
            TerrainType::Rock => 0,
            TerrainType::Snow => 10,
        }
    }

    /// Base wood productivity (0-100).
    pub fn wood_productivity(&self) -> u8 {
        match self {
            TerrainType::Water => 0,
            TerrainType::Sand => 0,
            TerrainType::Grass => 10,
            TerrainType::Forest => 80,
            TerrainType::Rock => 30,
            TerrainType::Snow => 5,
        }
    }
}

/// A single terrain tile.
#[derive(Debug, Clone)]
pub struct Tile {
    pub position: Vec2,
    pub elevation: i16,
    pub terrain_type: TerrainType,
    pub soil_fertility: u8,
    pub moisture: u8,
    pub food_amount: u16,
    pub wood_amount: u16,
    pub has_shelter: bool,
    pub occupant: Option<EntityId>,
}

impl Tile {
    pub fn new(position: Vec2, elevation: i16, terrain_type: TerrainType) -> Self {
        Tile {
            position,
            elevation,
            terrain_type,
            soil_fertility: 50,
            moisture: 50,
            food_amount: terrain_type.food_productivity() as u16 * 10,
            wood_amount: terrain_type.wood_productivity() as u16 * 10,
            has_shelter: false,
            occupant: None,
        }
    }

    /// Check if this tile is walkable.
    pub fn is_walkable(&self) -> bool {
        self.terrain_type.is_walkable()
    }

    /// Regenerate resources based on terrain type.
    pub fn regenerate(&mut self, amount: u16) {
        let max_food = self.terrain_type.food_productivity() as u16 * 100;
        let max_wood = self.terrain_type.wood_productivity() as u16 * 100;

        self.food_amount = (self.food_amount + amount).min(max_food);
        self.wood_amount = (self.wood_amount + amount / 2).min(max_wood);
    }

    /// Harvest resources from this tile.
    pub fn harvest(&mut self, food: u16, wood: u16) -> (u16, u16) {
        let actual_food = food.min(self.food_amount);
        let actual_wood = wood.min(self.wood_amount);
        self.food_amount -= actual_food;
        self.wood_amount -= actual_wood;
        (actual_food, actual_wood)
    }
}

/// The terrain map (heightfield).
#[derive(Debug, Clone)]
pub struct Terrain {
    pub width: u32,
    pub height: u32,
    pub tiles: Vec<Tile>,
}

impl Terrain {
    /// Generate a new terrain with the given dimensions and seed.
    pub fn generate(width: u32, height: u32, seed: u64) -> Self {
        let mut rng = DeterministicRng::new(seed);
        let total = (width * height) as usize;
        let mut tiles = Vec::with_capacity(total);

        for y in 0..height {
            for x in 0..width {
                let pos = Vec2::new(x as i32, y as i32);

                // Simple terrain generation: more water at edges, land in center
                let center_x = width as f64 / 2.0;
                let center_y = height as f64 / 2.0;
                let dist_from_center = ((x as f64 - center_x).powi(2) + (y as f64 - center_y).powi(2)).sqrt();
                let max_dist = (center_x * center_x + center_y * center_y).sqrt();
                let normalized_dist = dist_from_center / max_dist;

                // Add some noise
                let noise = rng.next_f64() * 0.3;

                let terrain_type = if normalized_dist + noise > 0.7 {
                    TerrainType::Water
                } else if normalized_dist + noise > 0.5 {
                    TerrainType::Sand
                } else if normalized_dist + noise > 0.3 {
                    TerrainType::Grass
                } else if rng.next_f64() > 0.7 {
                    TerrainType::Forest
                } else {
                    TerrainType::Grass
                };

                let elevation = ((1.0 - normalized_dist) * 100.0 + rng.next_f64() * 20.0) as i16;

                tiles.push(Tile::new(pos, elevation, terrain_type));
            }
        }

        Terrain {
            width,
            height,
            tiles,
        }
    }

    /// Get a tile by 2D position.
    pub fn get_tile(&self, pos: Vec2) -> Option<&Tile> {
        if pos.x < 0 || pos.y < 0 || pos.x >= self.width as i32 || pos.y >= self.height as i32 {
            return None;
        }
        let index = (pos.y as u32 * self.width + pos.x as u32) as usize;
        self.tiles.get(index)
    }

    /// Get a mutable tile by 2D position.
    pub fn get_tile_mut(&mut self, pos: Vec2) -> Option<&mut Tile> {
        if pos.x < 0 || pos.y < 0 || pos.x >= self.width as i32 || pos.y >= self.height as i32 {
            return None;
        }
        let index = (pos.y as u32 * self.width + pos.x as u32) as usize;
        self.tiles.get_mut(index)
    }

    /// Get all walkable tiles.
    pub fn walkable_tiles(&self) -> Vec<&Tile> {
        self.tiles.iter().filter(|t| t.is_walkable()).collect()
    }

    /// Regenerate resources on all tiles.
    pub fn regenerate_all(&mut self, amount: u16) {
        for tile in &mut self.tiles {
            tile.regenerate(amount);
        }
    }

    /// Find the nearest walkable tile to a given position.
    pub fn nearest_walkable(&self, from: Vec2, max_radius: u32) -> Option<Vec2> {
        for radius in 0..=max_radius {
            for dx in -(radius as i32)..=(radius as i32) {
                for dy in -(radius as i32)..=(radius as i32) {
                    if dx.abs() != radius as i32 && dy.abs() != radius as i32 {
                        continue; // Only check perimeter
                    }
                    let check = Vec2::new(from.x + dx, from.y + dy);
                    if let Some(tile) = self.get_tile(check) {
                        if tile.is_walkable() {
                            return Some(check);
                        }
                    }
                }
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_terrain_generation() {
        let terrain = Terrain::generate(50, 50, 12345);
        assert_eq!(terrain.width, 50);
        assert_eq!(terrain.height, 50);
        assert_eq!(terrain.tiles.len(), 2500);
    }

    #[test]
    fn test_terrain_determinism() {
        let t1 = Terrain::generate(20, 20, 999);
        let t2 = Terrain::generate(20, 20, 999);

        for (tile1, tile2) in t1.tiles.iter().zip(t2.tiles.iter()) {
            assert_eq!(tile1.terrain_type, tile2.terrain_type);
            assert_eq!(tile1.elevation, tile2.elevation);
        }
    }

    #[test]
    fn test_get_tile() {
        let terrain = Terrain::generate(10, 10, 42);
        let tile = terrain.get_tile(Vec2::new(5, 5));
        assert!(tile.is_some());

        let invalid = terrain.get_tile(Vec2::new(-1, -1));
        assert!(invalid.is_none());
    }

    #[test]
    fn test_tile_harvest() {
        let mut tile = Tile::new(Vec2::new(0, 0), 10, TerrainType::Grass);
        let initial_food = tile.food_amount;
        let (harvested, _) = tile.harvest(50, 0);
        assert_eq!(harvested, 50);
        assert_eq!(tile.food_amount, initial_food - 50);
    }

    #[test]
    fn test_tile_regenerate() {
        let mut tile = Tile::new(Vec2::new(0, 0), 10, TerrainType::Grass);
        tile.food_amount = 0;
        tile.regenerate(100);
        assert!(tile.food_amount > 0);
    }
}

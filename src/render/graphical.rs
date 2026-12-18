// Graphical isometric renderer for Emergent Worlds
// Uses minifb for window + pixel buffer, custom isometric projection.
// Retro pixel-art style: nearest-neighbor, restrained palette.

use minifb::{Key, Window, WindowOptions};

use crate::core::EntityId;
use crate::entities::{AnimalSpecies, GrowthStage, LifeState};
use crate::world::{TerrainType, World};

/// Tile dimensions in pixels (2:1 isometric ratio).
pub const TILE_W: i32 = 32;
pub const TILE_H: i32 = 16;

/// Color palette (RGB).
pub mod palette {
    pub const WATER: [u8; 3] = [36, 64, 128];
    pub const WATER_DEEP: [u8; 3] = [24, 48, 96];
    pub const SAND: [u8; 3] = [198, 178, 120];
    pub const GRASS: [u8; 3] = [88, 160, 72];
    pub const GRASS_DARK: [u8; 3] = [72, 140, 60];
    pub const FOREST: [u8; 3] = [48, 112, 48];
    pub const ROCK: [u8; 3] = [128, 128, 128];
    pub const SNOW: [u8; 3] = [240, 240, 250];

    pub const TREE_TRUNK: [u8; 3] = [96, 64, 32];
    pub const TREE_LEAF: [u8; 3] = [40, 120, 40];
    pub const PLANT: [u8; 3] = [100, 180, 80];

    pub const PERSON_COLORS: [[u8; 3]; 8] = [
        [220, 60, 60],
        [240, 200, 60],
        [60, 200, 220],
        [200, 100, 220],
        [100, 220, 100],
        [240, 140, 60],
        [180, 180, 240],
        [240, 120, 180],
    ];

    pub const DEER: [u8; 3] = [160, 120, 80];
    pub const RABBIT: [u8; 3] = [200, 200, 190];
    pub const FISH: [u8; 3] = [100, 160, 200];
    pub const BIRD: [u8; 3] = [200, 200, 220];
    pub const BOAR: [u8; 3] = [120, 90, 60];

    pub const SHELTER: [u8; 3] = [150, 110, 70];
    pub const BACKGROUND: [u8; 3] = [16, 16, 24];
}

/// Convert grid coordinates to screen pixel coordinates (isometric projection).
/// Returns the center of the tile's diamond on screen.
pub fn grid_to_screen(x: i32, y: i32, z: i32, origin_x: i32, origin_y: i32) -> (i32, i32) {
    let sx = (x - y) * (TILE_W / 2) + origin_x;
    let sy = (x + y) * (TILE_H / 2) - z * TILE_H + origin_y;
    (sx, sy)
}

/// Terrain color with simple elevation-based shading.
fn terrain_color(t: TerrainType, elevation: i16) -> [u8; 3] {
    let shade = ((elevation / 10).clamp(-3, 3)) as i16;
    let base = match t {
        TerrainType::Water => palette::WATER,
        TerrainType::Sand => palette::SAND,
        TerrainType::Grass => palette::GRASS,
        TerrainType::Forest => palette::FOREST,
        TerrainType::Rock => palette::ROCK,
        TerrainType::Snow => palette::SNOW,
    };
    apply_shade(base, shade)
}

fn apply_shade(base: [u8; 3], shade: i16) -> [u8; 3] {
    let f = 1.0 + shade as f32 * 0.05;
    [
        (base[0] as f32 * f).clamp(0.0, 255.0) as u8,
        (base[1] as f32 * f).clamp(0.0, 255.0) as u8,
        (base[2] as f32 * f).clamp(0.0, 255.0) as u8,
    ]
}

fn entity_color_person(id: EntityId) -> [u8; 3] {
    palette::PERSON_COLORS[(id.value() as usize) % palette::PERSON_COLORS.len()]
}

fn entity_color_animal(species: AnimalSpecies) -> [u8; 3] {
    match species {
        AnimalSpecies::Deer => palette::DEER,
        AnimalSpecies::Rabbit => palette::RABBIT,
        AnimalSpecies::Fish => palette::FISH,
        AnimalSpecies::Bird => palette::BIRD,
        AnimalSpecies::Boar => palette::BOAR,
    }
}

/// The graphical renderer.
pub struct GraphicalRenderer {
    window: Window,
    buffer: Vec<u32>,
    width: usize,
    height: usize,
    /// Camera offset in screen pixels
    pub cam_x: i32,
    pub cam_y: i32,
    /// Zoom level (1 = native tile size)
    pub zoom: i32,
    /// Selected entity for inspection
    pub selected: Option<EntityId>,
    /// Paused state
    pub paused: bool,
}

impl GraphicalRenderer {
    pub fn new(map_width: u32, map_height: u32) -> Result<Self, String> {
        // Window sized to fit the map with margin
        let iso_width = ((map_width + map_height) as i32 * (TILE_W / 2)) as usize + 100;
        let iso_height = ((map_width + map_height) as i32 * (TILE_H / 2)) as usize + 150;
        let width = iso_width.clamp(640, 1280);
        let height = iso_height.clamp(480, 900);

        let mut window = Window::new(
            "Emergent Worlds",
            width,
            height,
            WindowOptions {
                resize: true,
                ..WindowOptions::default()
            },
        )
        .map_err(|e| format!("Failed to create window: {}", e))?;

        window.set_target_fps(60);
        window.set_position(100, 100);

        Ok(GraphicalRenderer {
            window,
            buffer: vec![0u32; width * height],
            width,
            height,
            cam_x: 50,
            cam_y: 50,
            zoom: 1,
            selected: None,
            paused: false,
        })
    }

    /// Convert RGB to minifb's 0x00RRGGBB format.
    fn rgb_to_u32(c: [u8; 3]) -> u32 {
        ((c[0] as u32) << 16) | ((c[1] as u32) << 8) | (c[2] as u32)
    }

    /// Set a pixel in the buffer (with bounds checking).
    fn set_pixel(&mut self, x: i32, y: i32, color: u32) {
        if x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.height {
            self.buffer[y as usize * self.width + x as usize] = color;
        }
    }

    /// Fill a rectangle.
    fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        for dy in 0..h {
            for dx in 0..w {
                self.set_pixel(x + dx, y + dy, color);
            }
        }
    }

    /// Draw a filled isometric diamond for a tile.
    fn draw_diamond(&mut self, cx: i32, cy: i32, color: u32) {
        let half_w = TILE_W / 2;
        let half_h = TILE_H / 2;
        for dy in -half_h..=half_h {
            let row_width = half_w - (dy.abs() * half_w / half_h).max(0);
            for dx in -row_width..=row_width {
                self.set_pixel(cx + dx, cy + dy, color);
            }
        }
    }

    /// Draw a small sprite (rectangle) centered at screen position.
    fn draw_sprite(&mut self, cx: i32, cy: i32, w: i32, h: i32, color: u32) {
        self.fill_rect(cx - w / 2, cy - h, w, h, color);
    }

    /// Render the world to the buffer.
    pub fn render(&mut self, world: &World) {
        // Clear to background
        let bg = Self::rgb_to_u32(palette::BACKGROUND);
        for p in &mut self.buffer {
            *p = bg;
        }

        let origin_x = self.cam_x;
        let origin_y = self.cam_y;

        // Collect tiles with their draw order key (x + y, then elevation)
        let mut draw_list: Vec<(i32, i32, &crate::world::Tile)> = world
            .terrain
            .tiles
            .iter()
            .map(|t| (t.position.x + t.position.y, t.elevation as i32, t))
            .collect();
        draw_list.sort_by_key(|(sum, elev, _)| (*sum, *elev));

        // Draw terrain diamonds
        for (_, _, tile) in &draw_list {
            let (sx, sy) = grid_to_screen(
                tile.position.x,
                tile.position.y,
                tile.elevation as i32 / 10,
                origin_x,
                origin_y,
            );
            let color = Self::rgb_to_u32(terrain_color(tile.terrain_type, tile.elevation));
            self.draw_diamond(sx, sy, color);

            // Draw shelter marker
            if tile.has_shelter {
                let shelter_color = Self::rgb_to_u32(palette::SHELTER);
                self.draw_sprite(sx, sy - 4, 12, 8, shelter_color);
            }
        }

        // Draw plants
        for plant in &world.plants {
            let (sx, sy) = grid_to_screen(
                plant.position.x,
                plant.position.y,
                0,
                origin_x,
                origin_y,
            );
            let color = match plant.growth_stage {
                GrowthStage::Seed => palette::SAND,
                GrowthStage::Sprout => palette::PLANT,
                GrowthStage::Juvenile => palette::PLANT,
                GrowthStage::Mature => palette::TREE_LEAF,
                GrowthStage::Senescent => palette::TREE_TRUNK,
                GrowthStage::Dead => palette::ROCK,
            };
            let size = match plant.growth_stage {
                GrowthStage::Seed => 2,
                GrowthStage::Sprout => 4,
                GrowthStage::Juvenile => 6,
                GrowthStage::Mature => 10,
                GrowthStage::Senescent => 8,
                GrowthStage::Dead => 4,
            };
            let c = Self::rgb_to_u32(color);
            self.draw_sprite(sx, sy - 2, size, size + 2, c);
            // Trunk for mature trees
            if plant.growth_stage == GrowthStage::Mature {
                let trunk = Self::rgb_to_u32(palette::TREE_TRUNK);
                self.fill_rect(sx - 1, sy - 4, 2, 6, trunk);
            }
        }

        // Draw animals
        for animal in &world.animals {
            if animal.life_state != LifeState::Alive {
                continue;
            }
            let (sx, sy) = grid_to_screen(
                animal.position.x,
                animal.position.y,
                0,
                origin_x,
                origin_y,
            );
            let color = Self::rgb_to_u32(entity_color_animal(animal.species));
            self.draw_sprite(sx, sy - 2, 6, 6, color);
        }

        // Draw people (on top)
        for person in &world.people {
            if person.life_state != LifeState::Alive {
                continue;
            }
            let (sx, sy) = grid_to_screen(
                person.position.x,
                person.position.y,
                0,
                origin_x,
                origin_y,
            );
            let color = Self::rgb_to_u32(entity_color_person(person.id));
            // Body
            self.draw_sprite(sx, sy - 2, 6, 10, color);
            // Head
            let head = Self::rgb_to_u32([240, 200, 160]);
            self.fill_rect(sx - 2, sy - 14, 4, 4, head);

            // Selection highlight
            if self.selected == Some(person.id) {
                let highlight = Self::rgb_to_u32([255, 255, 100]);
                for dx in -5..=5 {
                    self.set_pixel(sx + dx, sy - 16, highlight);
                    self.set_pixel(sx + dx, sy + 2, highlight);
                }
                for dy in -16..=2 {
                    self.set_pixel(sx - 5, sy + dy, highlight);
                    self.set_pixel(sx + 5, sy + dy, highlight);
                }
            }
        }
    }

    /// Handle input and return true if the user wants to quit.
    /// Returns some actions the caller should perform.
    pub fn handle_input(&mut self) -> RenderInput {
        let mut input = RenderInput::default();

        if self.window.is_key_pressed(Key::Escape, minifb::KeyRepeat::No) {
            input.quit = true;
        }
        if self.window.is_key_pressed(Key::Space, minifb::KeyRepeat::No) {
            input.toggle_pause = true;
        }
        if self.window.is_key_pressed(Key::Period, minifb::KeyRepeat::No) {
            input.step = true;
        }
        if self.window.is_key_pressed(Key::Left, minifb::KeyRepeat::Yes) {
            self.cam_x -= 16;
        }
        if self.window.is_key_pressed(Key::Right, minifb::KeyRepeat::Yes) {
            self.cam_x += 16;
        }
        if self.window.is_key_pressed(Key::Up, minifb::KeyRepeat::Yes) {
            self.cam_y -= 8;
        }
        if self.window.is_key_pressed(Key::Down, minifb::KeyRepeat::Yes) {
            self.cam_y += 8;
        }
        if self.window.is_key_pressed(Key::Equal, minifb::KeyRepeat::No) {
            self.zoom = (self.zoom + 1).min(3);
        }
        if self.window.is_key_pressed(Key::Minus, minifb::KeyRepeat::No) {
            self.zoom = (self.zoom - 1).max(1);
        }

        // Mouse click for selection
        if self.window.get_mouse_down(minifb::MouseButton::Left) {
            if let Some((mx, my)) = self.window.get_mouse_pos(minifb::MouseMode::Clamp) {
                input.click = Some((mx as i32, my as i32));
            }
        }

        input
    }

    /// Check if the window should close.
    pub fn should_close(&self) -> bool {
        self.window.is_open() == false
    }

    /// Present the buffer to the window.
    pub fn present(&mut self) -> Result<(), String> {
        self.window
            .update_with_buffer(&self.buffer, self.width, self.height)
            .map_err(|e| format!("Failed to update window: {}", e))
    }

    /// Get window dimensions.
    pub fn dimensions(&self) -> (usize, usize) {
        (self.width, self.height)
    }
}

/// Actions requested through input.
#[derive(Debug, Default)]
pub struct RenderInput {
    pub quit: bool,
    pub toggle_pause: bool,
    pub step: bool,
    pub click: Option<(i32, i32)>,
}

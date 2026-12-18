// Render a frame to a PPM image file for verification (no display needed).
// Usage: cargo run --bin render_preview -- [seed] [width] [height] [output.ppm]

use emergent_worlds::render::graphical::*;
use emergent_worlds::World;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let seed: u64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(42);
    let width: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(24);
    let height: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(24);
    let output = args.get(4).map(|s| s.as_str()).unwrap_or("/tmp/preview.ppm");

    let mut world = World::new(seed, width, height);
    world.seed_initial_life(3, 5, 10);
    for _ in 0..50 {
        world.tick();
    }

    // Create an off-screen renderer (no window)
    let img_w = ((width + height) as usize * (TILE_W as usize / 2)) + 100;
    let img_h = ((width + height) as usize * (TILE_H as usize / 2)) + 100;
    let mut buffer = vec![0u32; img_w * img_h];

    // Fill background
    let bg = rgb_to_u32(palette::BACKGROUND);
    for p in &mut buffer {
        *p = bg;
    }

    let origin_x = 50;
    let origin_y = 50;

    // Draw terrain (painter's algorithm: sort by x+y)
    let mut draw_list: Vec<(i32, &emergent_worlds::Tile)> = world
        .terrain
        .tiles
        .iter()
        .map(|t| (t.position.x + t.position.y, t))
        .collect();
    draw_list.sort_by_key(|(sum, _)| *sum);

    for (_, tile) in &draw_list {
        let (sx, sy) = grid_to_screen(
            tile.position.x,
            tile.position.y,
            tile.elevation as i32 / 10,
            origin_x,
            origin_y,
        );
        let color = rgb_to_u32(terrain_color_public(tile.terrain_type, tile.elevation));
        draw_diamond(&mut buffer, img_w, img_h, sx, sy, color);

        if tile.has_shelter {
            let c = rgb_to_u32(palette::SHELTER);
            draw_sprite(&mut buffer, img_w, img_h, sx, sy - 4, 12, 8, c);
        }
    }

    // Plants
    for plant in &world.plants {
        let (sx, sy) = grid_to_screen(plant.position.x, plant.position.y, 0, origin_x, origin_y);
        let color = match plant.growth_stage {
            emergent_worlds::GrowthStage::Mature => palette::TREE_LEAF,
            emergent_worlds::GrowthStage::Senescent => palette::TREE_TRUNK,
            _ => palette::PLANT,
        };
        let size = match plant.growth_stage {
            emergent_worlds::GrowthStage::Mature => 10,
            emergent_worlds::GrowthStage::Senescent => 8,
            emergent_worlds::GrowthStage::Seed => 2,
            _ => 5,
        };
        let c = rgb_to_u32(color);
        draw_sprite(&mut buffer, img_w, img_h, sx, sy - 2, size, size + 2, c);
    }

    // Animals
    for animal in &world.animals {
        if animal.life_state != emergent_worlds::LifeState::Alive {
            continue;
        }
        let (sx, sy) = grid_to_screen(animal.position.x, animal.position.y, 0, origin_x, origin_y);
        let color = match animal.species {
            emergent_worlds::AnimalSpecies::Deer => palette::DEER,
            emergent_worlds::AnimalSpecies::Rabbit => palette::RABBIT,
            emergent_worlds::AnimalSpecies::Fish => palette::FISH,
            emergent_worlds::AnimalSpecies::Bird => palette::BIRD,
            emergent_worlds::AnimalSpecies::Boar => palette::BOAR,
        };
        let c = rgb_to_u32(color);
        draw_sprite(&mut buffer, img_w, img_h, sx, sy - 2, 6, 6, c);
    }

    // People
    for (idx, person) in world.people.iter().enumerate() {
        if person.life_state != emergent_worlds::LifeState::Alive {
            continue;
        }
        let (sx, sy) = grid_to_screen(person.position.x, person.position.y, 0, origin_x, origin_y);
        let color = palette::PERSON_COLORS[idx % palette::PERSON_COLORS.len()];
        let c = rgb_to_u32(color);
        draw_sprite(&mut buffer, img_w, img_h, sx, sy - 2, 6, 10, c);
        let head = rgb_to_u32([240, 200, 160]);
        fill_rect(&mut buffer, img_w, img_h, sx - 2, sy - 14, 4, 4, head);
    }

    // Write PPM (P6 binary format)
    let mut ppm = format!("P6\n{} {}\n255\n", img_w, img_h).into_bytes();
    for px in &buffer {
        ppm.push(((px >> 16) & 0xFF) as u8);
        ppm.push(((px >> 8) & 0xFF) as u8);
        ppm.push((px & 0xFF) as u8);
    }
    std::fs::write(output, &ppm).expect("Failed to write PPM");
    println!("Wrote {} ({}x{})", output, img_w, img_h);
}

fn rgb_to_u32(c: [u8; 3]) -> u32 {
    ((c[0] as u32) << 16) | ((c[1] as u32) << 8) | (c[2] as u32)
}

fn set_pixel(buf: &mut [u32], w: usize, h: usize, x: i32, y: i32, color: u32) {
    if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h {
        buf[y as usize * w + x as usize] = color;
    }
}

fn fill_rect(buf: &mut [u32], w: usize, h: usize, x: i32, y: i32, rw: i32, rh: i32, color: u32) {
    for dy in 0..rh {
        for dx in 0..rw {
            set_pixel(buf, w, h, x + dx, y + dy, color);
        }
    }
}

fn draw_diamond(buf: &mut [u32], w: usize, h: usize, cx: i32, cy: i32, color: u32) {
    let half_w = TILE_W / 2;
    let half_h = TILE_H / 2;
    for dy in -half_h..=half_h {
        let row_width = half_w - (dy.abs() * half_w / half_h).max(0);
        for dx in -row_width..=row_width {
            set_pixel(buf, w, h, cx + dx, cy + dy, color);
        }
    }
}

fn draw_sprite(buf: &mut [u32], w: usize, h: usize, cx: i32, cy: i32, sw: i32, sh: i32, color: u32) {
    fill_rect(buf, w, h, cx - sw / 2, cy - sh, sw, sh, color);
}

fn terrain_color_public(t: emergent_worlds::TerrainType, elevation: i16) -> [u8; 3] {
    let shade = ((elevation / 10).clamp(-3, 3)) as i16;
    let base = match t {
        emergent_worlds::TerrainType::Water => palette::WATER,
        emergent_worlds::TerrainType::Sand => palette::SAND,
        emergent_worlds::TerrainType::Grass => palette::GRASS,
        emergent_worlds::TerrainType::Forest => palette::FOREST,
        emergent_worlds::TerrainType::Rock => palette::ROCK,
        emergent_worlds::TerrainType::Snow => palette::SNOW,
    };
    let f = 1.0 + shade as f32 * 0.05;
    [
        (base[0] as f32 * f).clamp(0.0, 255.0) as u8,
        (base[1] as f32 * f).clamp(0.0, 255.0) as u8,
        (base[2] as f32 * f).clamp(0.0, 255.0) as u8,
    ]
}

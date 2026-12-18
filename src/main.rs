// Emergent Worlds - Main entry point
// An isometric, retro pixel-art god game with emergent architecture.

use emergent_worlds::{World, EntityId, LifeState, render_world, render_person_info, render_event_feed, save_to_file};
use emergent_worlds::render::{GraphicalRenderer, grid_to_screen, TILE_W, TILE_H};

fn main() {
    println!("Emergent Worlds - Initializing...");
    println!();

    // Parse command line arguments
    let args: Vec<String> = std::env::args().collect();
    let mut seed = 12345u64;
    let mut headless = false;
    let mut width = 32u32;
    let mut height = 32u32;
    let mut num_people = 3usize;
    let mut num_animals = 5usize;
    let mut num_plants = 10usize;
    let mut save_file: Option<String> = None;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--seed" => {
                if i + 1 < args.len() {
                    seed = args[i + 1].parse().unwrap_or(12345);
                    i += 1;
                }
            }
            "--headless" => {
                headless = true;
            }
            "--width" => {
                if i + 1 < args.len() {
                    width = args[i + 1].parse().unwrap_or(32);
                    i += 1;
                }
            }
            "--height" => {
                if i + 1 < args.len() {
                    height = args[i + 1].parse().unwrap_or(32);
                    i += 1;
                }
            }
            "--people" => {
                if i + 1 < args.len() {
                    num_people = args[i + 1].parse().unwrap_or(3);
                    i += 1;
                }
            }
            "--animals" => {
                if i + 1 < args.len() {
                    num_animals = args[i + 1].parse().unwrap_or(5);
                    i += 1;
                }
            }
            "--plants" => {
                if i + 1 < args.len() {
                    num_plants = args[i + 1].parse().unwrap_or(10);
                    i += 1;
                }
            }
            "--save" => {
                if i + 1 < args.len() {
                    save_file = Some(args[i + 1].clone());
                    i += 1;
                }
            }
            "--help" | "-h" => {
                print_help();
                return;
            }
            _ => {}
        }
        i += 1;
    }

    println!("Configuration:");
    println!("  Seed: {}", seed);
    println!("  Map size: {}x{}", width, height);
    println!("  Initial population: {} people, {} animals, {} plants", num_people, num_animals, num_plants);
    if let Some(ref f) = save_file {
        println!("  Save file: {}", f);
    }
    println!("  Mode: {}", if headless { "headless (ASCII)" } else { "graphical (isometric)" });
    println!();

    // Create the world
    println!("Creating world...");
    let mut world = World::new(seed, width, height);
    println!("  Terrain generated: {}x{} tiles", world.terrain.width, world.terrain.height);
    println!("Seeding initial life...");
    world.seed_initial_life(num_people, num_animals, num_plants);
    println!("  {} people, {} animals, {} plants created", world.people.len(), world.animals.len(), world.plants.len());
    println!();

    if headless {
        run_headless(&mut world, save_file);
    } else {
        run_graphical(&mut world);
    }

    println!();
    println!("Emergent Worlds - Shutdown complete.");
}

fn run_headless(world: &mut World, save_file: Option<String>) {
    println!("Running headless simulation...");
    println!();

    println!("Initial state:");
    println!("{}", render_world(world));

    for _ in 0..100 {
        world.tick();
    }

    println!();
    println!("After 100 ticks:");
    println!("{}", render_world(world));

    let stats = world.stats();
    println!("Population: {} alive, {} dead | Animals: {} | Plants: {}",
        stats.population, stats.dead_people, stats.animals, stats.plants);
    println!();
    println!("{}", render_event_feed(world, 10));

    if let Some(path) = save_file {
        println!("Saving world to {}...", path);
        match save_to_file(world, &world.social, &path) {
            Ok(_) => println!("  Save successful!"),
            Err(e) => println!("  Save failed: {}", e),
        }
    }
}

fn run_graphical(world: &mut World) {
    println!("Starting graphical renderer...");
    println!("Controls:");
    println!("  Arrow keys  - Pan camera");
    println!("  Space       - Pause/resume");
    println!("  . (period)  - Step one tick (when paused)");
    println!("  +/-         - Zoom");
    println!("  Click       - Select a person");
    println!("  I           - Print inspector to terminal");
    println!("  S           - Save world to emergent_save.txt");
    println!("  Esc         - Quit");
    println!();

    let mut renderer = match GraphicalRenderer::new(world.terrain.width, world.terrain.height) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("Failed to create renderer: {}", e);
            eprintln!("Falling back to headless mode.");
            run_headless(world, None);
            return;
        }
    };

    // Center camera on map
    let map_cx = (world.terrain.width as i32 - world.terrain.height as i32) * (TILE_W / 2) / 2;
    let map_cy = (world.terrain.width as i32 + world.terrain.height as i32) * (TILE_H / 2) / 2;
    renderer.cam_x = 100 - map_cx / 2;
    renderer.cam_y = 50 - map_cy / 4;

    let mut tick_accumulator = 0u64;

    loop {
        // Render current state
        renderer.render(world);
        if let Err(e) = renderer.present() {
            eprintln!("Render error: {}", e);
            break;
        }

        // Handle input
        let input = renderer.handle_input();
        if input.quit || renderer.should_close() {
            break;
        }
        if input.toggle_pause {
            renderer.paused = !renderer.paused;
        }
        if input.step && renderer.paused {
            world.tick();
        }
        if let Some((mx, my)) = input.click {
            handle_click(world, &mut renderer, mx, my);
        }

        // Keyboard shortcuts for save/inspect
        // (handled via minifb key states in a real implementation;
        //  for now use terminal commands in headless mode)

        // Advance simulation time (not paused)
        if !renderer.paused {
            tick_accumulator += 1;
            if tick_accumulator >= 15 {
                tick_accumulator = 0;
                world.tick();
            }
        }

        std::thread::sleep(std::time::Duration::from_millis(16));
    }

    // Save on exit if requested
    println!("Simulation ended at tick {}.", world.clock.tick());
}

/// Handle a mouse click — find the entity nearest to the click.
fn handle_click(world: &World, renderer: &mut GraphicalRenderer, mx: i32, my: i32) {
    let mut best: Option<(EntityId, i64)> = None;
    let mut best_dist: i64 = i64::MAX;

    for person in &world.people {
        if person.life_state != LifeState::Alive {
            continue;
        }
        let (sx, sy) = grid_to_screen(
            person.position.x,
            person.position.y,
            0,
            renderer.cam_x,
            renderer.cam_y,
        );
        // Click is near the person's body (above tile center)
        let dx = (mx - sx) as i64;
        let dy = (my - (sy - 8)) as i64;
        let dist = dx * dx + dy * dy;
        if dist < best_dist && dist < 400 {
            best_dist = dist;
            best = Some((person.id, dist));
        }
    }

    if let Some((id, _)) = best {
        renderer.selected = Some(id);
        println!("{}", render_person_info(world, id));
    }
}

fn print_help() {
    println!("Emergent Worlds");
    println!();
    println!("Usage: emergent-worlds [OPTIONS]");
    println!();
    println!("Options:");
    println!("  --seed <N>       Random seed (default: 12345)");
    println!("  --width <N>      Map width in tiles (default: 32)");
    println!("  --height <N>     Map height in tiles (default: 32)");
    println!("  --people <N>     Initial number of people (default: 3)");
    println!("  --animals <N>    Initial number of animals (default: 5)");
    println!("  --plants <N>     Initial number of plants (default: 10)");
    println!("  --save <file>    Save world to file after headless simulation");
    println!("  --headless       Run without window (ASCII output)");
    println!("  --help, -h       Show this help message");
    println!();
    println!("Graphical mode controls:");
    println!("  Arrow keys  - Pan camera");
    println!("  Space       - Pause/resume");
    println!("  .           - Step one tick (when paused)");
    println!("  +/-         - Zoom");
    println!("  Click       - Select and inspect a person");
    println!("  Esc         - Quit");
}

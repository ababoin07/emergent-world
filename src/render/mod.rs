// Rendering module for Emergent Worlds

pub mod ascii;
pub mod graphical;

pub use ascii::{render_world, render_person_info, render_event_feed};
pub use graphical::{GraphicalRenderer, RenderInput, grid_to_screen, palette, TILE_W, TILE_H};

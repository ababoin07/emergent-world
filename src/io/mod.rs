// IO module for save/load and serialization

pub mod persistence;

pub use persistence::{save_world, save_to_file, serialize_save, SaveData, SAVE_VERSION};

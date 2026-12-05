//! Super Mario Bros. 3 - Pure Rust Reimplementation
//!
//! A faithful reimplementation of the classic NES game,
//! reverse-engineered and rewritten in Rust.

pub mod game;
pub mod player;
pub mod physics;
pub mod levels;
pub mod entities;
pub mod audio;
pub mod render;
pub mod egui_renderer;
pub mod level_data;

pub use game::GameState;
pub use player::Player;
pub use levels::Level;
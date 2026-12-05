//! Sprite Management
//! 
//! Handles sprite (enemy/NPC) data and behavior.

/// Sprite state
#[derive(Debug, Clone)]
pub struct Sprite {
    /// Sprite type
    pub sprite_type: u8,
    /// X position
    pub x: u16,
    /// Y position
    pub y: u16,
    /// X velocity
    pub vx: i16,
    /// Y velocity
    pub vy: i16,
    /// Direction (1 = right, -1 = left)
    pub direction: i8,
    /// State (alive, dead, etc.)
    pub state: SpriteState,
    /// Animation frame
    pub frame: u8,
    /// Tiles
    pub tiles: [u8; 4],
}

/// Sprite state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpriteState {
    Inactive,
    Active,
    Dead,
    Dying,
}

/// Sprite manager
pub struct SpriteManager {
    /// Active sprites
    pub sprites: Vec<Sprite>,
    /// Maximum sprites
    pub max_sprites: usize,
}

impl SpriteManager {
    /// Create a new sprite manager
    pub fn new() -> Self {
        Self {
            sprites: Vec::new(),
            max_sprites: 64,
        }
    }
    
    /// Reset the sprite manager
    pub fn reset(&mut self) {
        self.sprites.clear();
    }
    
    /// Update all sprites
    pub fn update(&mut self) {
        // Sprite update logic will go here
    }
}

impl Default for SpriteManager {
    fn default() -> Self {
        Self::new()
    }
}
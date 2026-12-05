//! Level Data
//! 
//! Level layouts, tile maps, and level progression.

/// Level data
#[derive(Debug, Clone)]
pub struct Level {
    /// World number
    pub world: u8,
    /// Level number
    pub level: u8,
    /// Level type (overworld, underground, underwater, etc.)
    pub level_type: LevelType,
    /// Tile map data
    pub tiles: Vec<u8>,
    /// Enemy spawn data
    pub enemies: Vec<EnemySpawn>,
    /// Item locations
    pub items: Vec<ItemSpawn>,
    /// Level width (in tiles)
    pub width: u16,
    /// Level height (in tiles)
    pub height: u16,
}

/// Level type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LevelType {
    Overworld,
    Underground,
    Underwater,
    Castle,
    Bonus,
}

/// Enemy spawn data
#[derive(Debug, Clone)]
pub struct EnemySpawn {
    /// Enemy type
    pub enemy_type: u8,
    /// X position
    pub x: u16,
    /// Y position
    pub y: u16,
}

/// Item spawn data
#[derive(Debug, Clone)]
pub struct ItemSpawn {
    /// Item type
    pub item_type: u8,
    /// X position
    pub x: u16,
    /// Y position
    pub y: u16,
}

impl Level {
    /// Create a new level
    pub fn new(world: u8, level: u8, level_type: LevelType) -> Self {
        Self {
            world,
            level,
            level_type,
            tiles: Vec::new(),
            enemies: Vec::new(),
            items: Vec::new(),
            width: 256,
            height: 16,
        }
    }
}
//! Level Management
//!
//! Level loading, tile maps, and level data.

use crate::level_data::LevelData;

/// Level type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LevelType {
    Overworld,
    Underground,
    Underwater,
    Castle,
    Bonus,
}

/// Tile type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TileType {
    Empty,
    Ground,
    Brick,
    QuestionBlock,
    HardBlock,
    Pipe,
    Coin,
    Platform,
    Water,
    Lava,
}

/// A single tile in the level
#[derive(Debug, Clone, Copy)]
pub struct Tile {
    pub tile_type: TileType,
    pub x: u32,
    pub y: u32,
    pub solid: bool,
}

/// Level data
#[derive(Clone)]
pub struct Level {
    /// World number
    pub world: u8,
    /// Level number
    pub level: u8,
    /// Level type
    pub level_type: LevelType,
    /// Tile map (width * height)
    pub tiles: Vec<Tile>,
    /// Level width in tiles
    pub width: u32,
    /// Level height in tiles
    pub height: u32,
    /// Background color
    pub bg_color: (u8, u8, u8),
    /// Extracted level data from ROM
    pub rom_data: Option<LevelData>,
}

impl Level {
    /// Create a new level
    #[must_use]
    pub fn new(world: u8, level: u8) -> Self {
        let width = 200; // Tiles
        let height = 15; // Tiles

        let mut tiles = Vec::with_capacity((width * height) as usize);

        // Fill with empty tiles
        for y in 0..height {
            for x in 0..width {
                tiles.push(Tile {
                    tile_type: TileType::Empty,
                    x,
                    y,
                    solid: false,
                });
            }
        }

        // Add ground (bottom 2 rows)
        for x in 0..width {
            for y in (height - 2)..height {
                if let Some(tile) = tiles.get_mut((y * width + x) as usize) {
                    tile.tile_type = TileType::Ground;
                    tile.solid = true;
                }
            }
        }

        Self {
            world,
            level,
            level_type: LevelType::Overworld,
            tiles,
            width,
            height,
            bg_color: (100, 150, 255), // Sky blue
            rom_data: None,
        }
    }

    /// Create a level from extracted ROM data
    pub fn from_rom_data(world: u8, level: u8, data: LevelData) -> Self {
        let mut level = Self::new(world, level);
        level.rom_data = Some(data);
        
        // TODO: Convert ROM objects to tiles
        // This would involve parsing the object data and creating appropriate tiles
        
        level
    }

    /// Get tile at position
    pub fn get_tile(&self, x: u32, y: u32) -> Option<&Tile> {
        if x < self.width && y < self.height {
            self.tiles.get((y * self.width + x) as usize)
        } else {
            None
        }
    }

    /// Check if tile is solid
    pub fn is_solid(&self, x: u32, y: u32) -> bool {
        self.get_tile(x, y).map_or(false, |tile| tile.solid)
    }

    /// Get tile at world position
    pub fn get_tile_at_world(&self, world_x: f32, world_y: f32) -> Option<&Tile> {
        let tile_size = 16.0;
        let x = (world_x / tile_size) as u32;
        let y = (world_y / tile_size) as u32;
        self.get_tile(x, y)
    }

    /// Ground Y position in world coordinates (top of ground tiles)
    pub fn ground_y(&self) -> f32 {
        (self.height - 2) as f32 * 16.0
    }

    /// Check if a world position is solid
    pub fn is_solid_at_world(&self, world_x: f32, world_y: f32) -> bool {
        self.get_tile_at_world(world_x, world_y)
            .map_or(false, |tile| tile.solid)
    }
}

impl Default for Level {
    fn default() -> Self {
        Self::new(1, 1)
    }
}
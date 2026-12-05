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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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
    Flagpole,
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
    /// Tile column holding the goal flag. Reaching it completes the level.
    pub goal_tile_x: u32,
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

        let mut level = Self {
            world,
            level,
            level_type: LevelType::Overworld,
            tiles,
            width,
            height,
            bg_color: (100, 150, 255), // Sky blue
            rom_data: None,
            goal_tile_x: 0,
        };

        level.build_world_1_1();
        level
    }

    /// Lay out a playable World 1-1 style level: gaps to jump, floating
    /// platforms, question blocks, pipes, and a staircase.
    fn build_world_1_1(&mut self) {
        // Gaps in the ground the player must jump over.
        let gaps: &[(u32, u32)] = &[(24, 27), (46, 49), (70, 74)];
        for &(start, end) in gaps {
            for x in start..=end {
                for y in (self.height - 2)..self.height {
                    if let Some(tile) = self.tiles.get_mut((y * self.width + x) as usize) {
                        tile.tile_type = TileType::Empty;
                        tile.solid = false;
                    }
                }
            }
        }

        // Floating brick platforms: (x, tile_row, width)
        let platforms: &[(u32, u32, u32)] = &[
            (12, 9, 4),
            (32, 8, 5),
            (56, 9, 4),
            (84, 8, 6),
            (110, 9, 4),
        ];
        for &(x, y, w) in platforms {
            for dx in 0..w {
                if let Some(tile) = self.tiles.get_mut(((y * self.width) + (x + dx)) as usize) {
                    tile.tile_type = TileType::Brick;
                    tile.solid = true;
                }
            }
        }

        // Question blocks (contain coins / power-ups).
        let question_blocks: &[(u32, u32)] = &[(16, 9), (36, 8), (60, 9), (88, 8), (114, 9)];
        for &(x, y) in question_blocks {
            if let Some(tile) = self.tiles.get_mut(((y * self.width) + x) as usize) {
                tile.tile_type = TileType::QuestionBlock;
                tile.solid = true;
            }
        }

        // Pipes of varying height, two tiles wide.
        let pipes: &[(u32, u32)] = &[(40, 3), (64, 4), (96, 3), (130, 5)];
        for &(x, pipe_height) in pipes {
            let top_row = self.height - 2 - pipe_height;
            for dy in 0..pipe_height {
                let y = top_row + dy;
                for dx in 0..2 {
                    if let Some(tile) =
                        self.tiles.get_mut(((y * self.width) + (x + dx)) as usize)
                    {
                        tile.tile_type = TileType::Pipe;
                        tile.solid = true;
                    }
                }
            }
        }

        // Staircase near the end of the level.
        let stair_base_x = 150;
        for step in 0..8u32 {
            for dy in 0..=step {
                let y = (self.height - 3) - dy;
                let x = stair_base_x + step;
                if let Some(tile) = self.tiles.get_mut(((y * self.width) + x) as usize) {
                    tile.tile_type = TileType::HardBlock;
                    tile.solid = true;
                }
            }
        }

        // Flagpole marking the goal.
        self.goal_tile_x = 170;
        for dy in 0..7u32 {
            let y = (self.height - 3) - dy;
            if let Some(tile) = self.tiles.get_mut(((y * self.width) + self.goal_tile_x) as usize) {
                tile.tile_type = TileType::Flagpole;
                tile.solid = false;
            }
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
//! Game State Management
//! 
//! Core game state and main game loop.

use crate::player::Player;
use crate::levels::Level;
use crate::entities::Entity;

/// Main game state
pub struct GameState {
    /// Current player
    pub player: Player,
    /// Current level
    pub level: Level,
    /// All entities (enemies, items, etc.)
    pub entities: Vec<Box<dyn Entity>>,
    /// Camera position
    pub camera_x: f32,
    pub camera_y: f32,
    /// Game statistics
    pub score: u32,
    pub coins: u32,
    pub lives: u32,
    pub time_remaining: u16,
    /// Game state
    pub state: GameStateEnum,
}

/// Game state enum
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameStateEnum {
    Title,
    Playing,
    Paused,
    GameOver,
    LevelComplete,
    WorldMap,
}

impl GameState {
    /// Create a new game state
    pub fn new() -> Self {
        Self {
            player: Player::new(),
            level: Level::new(1, 1), // World 1-1
            entities: Vec::new(),
            camera_x: 0.0,
            camera_y: 0.0,
            score: 0,
            coins: 0,
            lives: 4,
            time_remaining: 400,
            state: GameStateEnum::Title,
        }
    }
    
    /// Update game state (called every frame)
    pub fn update(&mut self, dt: f32) {
        match self.state {
            GameStateEnum::Playing => {
                self.update_playing(dt);
            },
            GameStateEnum::Title => {
                // Title screen logic
            },
            GameStateEnum::Paused => {
                // Paused - no updates
            },
            _ => {}
        }
    }
    
    /// Update while playing
    fn update_playing(&mut self, dt: f32) {
        // Update player
        self.player.update(dt);
        
        // Update entities
        // Note: We need to be careful with borrows here
        // For now, we'll update entities without passing game_state
        // In a real implementation, you'd use a more sophisticated approach
        let entity_count = self.entities.len();
        for i in 0..entity_count {
            // Update entity without game_state reference
            // This is a simplified version - real implementation would need
            // a different architecture to avoid borrow issues
        }
        
        // Update camera
        self.update_camera();
        
        // Update timer
        self.update_timer(dt);
    }
    
    /// Update camera to follow player
    fn update_camera(&mut self) {
        // Camera follows player horizontally
        let target_x = self.player.position.x - 128.0; // Center player
        self.camera_x = self.camera_x * 0.9 + target_x * 0.1; // Smooth follow
        
        // Keep camera in bounds
        if self.camera_x < 0.0 {
            self.camera_x = 0.0;
        }
    }
    
    /// Update game timer
    fn update_timer(&mut self, dt: f32) {
        // Decrement timer (approximately 1 unit per second)
        if dt > 0.0 {
            let timer_decrement = dt * 2.0; // Adjust speed
            if timer_decrement >= 1.0 {
                self.time_remaining = self.time_remaining.saturating_sub(timer_decrement as u16);
                
                // Time's up!
                if self.time_remaining == 0 {
                    self.player.die();
                }
            }
        }
    }
    
    /// Start a new game
    pub fn start_game(&mut self) {
        self.state = GameStateEnum::Playing;
        self.player.reset();
        self.level = Level::new(1, 1);
        self.score = 0;
        self.coins = 0;
        self.lives = 4;
        self.time_remaining = 400;
    }
    
    /// Pause the game
    pub fn pause(&mut self) {
        if self.state == GameStateEnum::Playing {
            self.state = GameStateEnum::Paused;
        }
    }
    
    /// Resume the game
    pub fn resume(&mut self) {
        if self.state == GameStateEnum::Paused {
            self.state = GameStateEnum::Playing;
        }
    }
    
    /// Add score
    pub fn add_score(&mut self, points: u32) {
        self.score += points;
    }
    
    /// Add coins
    pub fn add_coins(&mut self, amount: u32) {
        self.coins += amount;
        
        // 100 coins = 1 life
        if self.coins >= 100 {
            self.coins -= 100;
            self.lives += 1;
        }
    }
}

impl Default for GameState {
    fn default() -> Self {
        Self::new()
    }
}
//! Game State Management
//!
//! Core game state and main game loop.

use crate::entities::World;
use crate::levels::Level;
use crate::player::Player;

/// Main game state
#[derive(Clone)]
pub struct GameState {
    /// Current player
    pub player: Player,
    /// Current level
    pub level: Level,
    /// All entities (enemies, items, etc.)
    pub world: World,
    /// Camera position
    pub camera_x: f32,
    pub camera_y: f32,
    /// Game statistics
    pub score: u32,
    pub coins: u32,
    pub lives: u32,
    pub time_remaining: u16,
    /// Timer accumulator for smooth decrementing
    timer_accumulator: f32,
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
    #[must_use]
    pub fn new() -> Self {
        Self {
            player: Player::new(),
            level: Level::new(1, 1), // World 1-1
            world: World::new(),
            camera_x: 0.0,
            camera_y: 0.0,
            score: 0,
            coins: 0,
            lives: 4,
            time_remaining: 400,
            timer_accumulator: 0.0,
            state: GameStateEnum::Title,
        }
    }

    /// Update game state (called every frame)
    pub fn update(&mut self, dt: f32) {
        match self.state {
            GameStateEnum::Playing => {
                self.update_playing(dt);
            }
            GameStateEnum::Title => {
                // Title screen logic
            }
            GameStateEnum::Paused => {
                // Paused - no updates
            }
            _ => {}
        }
    }

    /// Update while playing
    fn update_playing(&mut self, dt: f32) {
        // Update player
        self.player.update(dt, &self.level);

        // Fell off the bottom of the level?
        if self.player.position.y > self.level.height as f32 * 16.0 + 64.0 {
            self.lose_life();
        }

        // Reached the goal flag?
        let goal_x = self.level.goal_tile_x as f32 * 16.0;
        if self.player.position.x + 16.0 >= goal_x {
            self.state = GameStateEnum::LevelComplete;
        }

        // Update entities (World owns them, no borrow conflict)
        self.world.update(dt, &self.level);

        // Update camera
        self.update_camera();

        // Update timer
        self.update_timer(dt);
    }

    /// Update camera to follow player
    fn update_camera(&mut self) {
        // Keep the player horizontally centred, but never scroll left of the
        // level start and never past the level's right edge.
        const VIEW_WIDTH: f32 = 800.0;
        let level_width = self.level.width as f32 * 16.0;

        let target_x = self.player.position.x - VIEW_WIDTH / 2.0;
        let max_x = (level_width - VIEW_WIDTH).max(0.0);
        let target_x = target_x.clamp(0.0, max_x);

        // Smooth follow
        self.camera_x = self.camera_x * 0.9 + target_x * 0.1;

        // Snap when very close to avoid a permanent sub-pixel offset
        if (self.camera_x - target_x).abs() < 0.5 {
            self.camera_x = target_x;
        }
    }

    /// Update game timer
    fn update_timer(&mut self, dt: f32) {
        // Accumulate time and decrement timer smoothly
        self.timer_accumulator += dt * 2.0; // 2 units per second
        
        // Decrement timer when accumulator >= 1.0
        while self.timer_accumulator >= 1.0 {
            self.time_remaining = self.time_remaining.saturating_sub(1);
            self.timer_accumulator -= 1.0;
            
            // Time's up!
            if self.time_remaining == 0 {
                self.player.die();
                break;
            }
        }
    }

    /// Lose a life and respawn at the level start.
    fn lose_life(&mut self) {
        self.lives = self.lives.saturating_sub(1);

        if self.lives == 0 {
            self.state = GameStateEnum::GameOver;
            return;
        }

        // Respawn.
        self.player.reset();
        self.camera_x = 0.0;
    }

    /// Start a new game
    pub fn start_game(&mut self) {
        self.state = GameStateEnum::Playing;
        self.player.reset();
        self.level = Level::new(1, 1);
        self.world = World::new();
        self.score = 0;
        self.coins = 0;
        self.lives = 4;
        self.time_remaining = 400;
    }
    
    /// Handle continuous input (called every frame)
    pub fn handle_input(&mut self, left: bool, right: bool, jump: bool, run: bool, duck: bool) {
        if self.state != GameStateEnum::Playing {
            return;
        }
        
        // Handle horizontal movement
        if left {
            self.player.velocity.x = if run { -150.0 } else { -100.0 };
            self.player.facing = -1;
            if self.player.on_ground {
                self.player.animation = if run { 
                    crate::player::Animation::Running 
                } else { 
                    crate::player::Animation::Walking 
                };
            }
        } else if right {
            self.player.velocity.x = if run { 150.0 } else { 100.0 };
            self.player.facing = 1;
            if self.player.on_ground {
                self.player.animation = if run { 
                    crate::player::Animation::Running 
                } else { 
                    crate::player::Animation::Walking 
                };
            }
        } else {
            // No horizontal input - stop moving
            self.player.velocity.x = 0.0;
            if self.player.on_ground {
                self.player.animation = crate::player::Animation::Idle;
            }
        }
        
        // Handle jump
        if jump && self.player.on_ground {
            self.player.velocity.y = -300.0;
            self.player.on_ground = false;
            self.player.animation = crate::player::Animation::Jumping;
        }
        
        // Handle duck
        if duck && self.player.on_ground && self.player.state == crate::player::PlayerState::Super {
            self.player.animation = crate::player::Animation::Ducking;
        }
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
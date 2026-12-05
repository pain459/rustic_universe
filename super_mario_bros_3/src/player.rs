//! Player Controller
//!
//! Player movement, states, and animations.

use crate::levels::Level;

/// 2D vector
#[derive(Debug, Clone, Copy)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
    
    pub fn length(&self) -> f32 {
        (self.x * self.x + self.y * self.y).sqrt()
    }
    
    pub fn normalized(&self) -> Vec2 {
        let len = self.length();
        if len > 0.0 {
            Vec2::new(self.x / len, self.y / len)
        } else {
            Vec2::new(0.0, 0.0)
        }
    }
}

/// Player state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerState {
    Small,
    Super,
    Fire,
    Star,
    Tanooki,
    Hammer,
    Frog,
}

/// Player animation
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Animation {
    Idle,
    Walking,
    Running,
    Jumping,
    Falling,
    Swimming,
    Ducking,
    Climbing,
    Entry,
    Death,
}

/// Player controller
#[derive(Clone)]
pub struct Player {
    /// Position in world
    pub position: Vec2,
    /// Velocity
    pub velocity: Vec2,
    /// Current state
    pub state: PlayerState,
    /// Current animation
    pub animation: Animation,
    /// Facing direction (1 = right, -1 = left)
    pub facing: i8,
    /// Is on ground
    pub on_ground: bool,
    /// Is invincible (star power)
    pub invincible: bool,
    /// Invincibility timer
    pub invincible_timer: f32,
    /// Animation frame
    pub anim_frame: u32,
    pub anim_timer: f32,
}

impl Player {
    /// Spawn X position in world coordinates.
    pub const SPAWN_X: f32 = 100.0;

    /// Create a new player standing on the ground of a default level.
    #[must_use]
    pub fn new() -> Self {
        // Default level ground surface: (15 - 2) * 16 = 208.
        // Small Mario is 16 tall, so his top-left Y is 208 - 16 = 192.
        Self {
            position: Vec2::new(Self::SPAWN_X, 192.0),
            velocity: Vec2::new(0.0, 0.0),
            state: PlayerState::Small,
            animation: Animation::Idle,
            facing: 1,
            on_ground: true,
            invincible: false,
            invincible_timer: 0.0,
            anim_frame: 0,
            anim_timer: 0.0,
        }
    }
    
    /// Reset player to initial state
    pub fn reset(&mut self) {
        self.position = Vec2::new(Self::SPAWN_X, 192.0);
        self.velocity = Vec2::new(0.0, 0.0);
        self.state = PlayerState::Small;
        self.animation = Animation::Idle;
        self.facing = 1;
        self.on_ground = true;
        self.invincible = false;
        self.invincible_timer = 0.0;
    }
    
    /// Update player (called every frame)
    ///
    /// Collides the player against the level's tile map.
    pub fn update(&mut self, dt: f32, level: &Level) {
        // Update invincibility
        if self.invincible {
            self.invincible_timer -= dt;
            if self.invincible_timer <= 0.0 {
                self.invincible = false;
            }
        }
        
        // Update animation
        self.update_animation(dt);
        
        // Apply physics
        self.apply_physics(dt, level);
    }
    
    /// Move left
    pub fn move_left(&mut self) {
        self.velocity.x = -100.0; // Adjust speed
        self.facing = -1;
        if self.on_ground {
            self.animation = Animation::Walking;
        }
    }
    
    /// Move right
    pub fn move_right(&mut self) {
        self.velocity.x = 100.0;
        self.facing = 1;
        if self.on_ground {
            self.animation = Animation::Walking;
        }
    }
    
    /// Stop moving
    pub fn stop_moving(&mut self) {
        self.velocity.x = 0.0;
        if self.on_ground {
            self.animation = Animation::Idle;
        }
    }
    
    /// Jump
    pub fn jump(&mut self) {
        if self.on_ground {
            self.velocity.y = -300.0; // Jump velocity (negative = up)
            self.on_ground = false;
            self.animation = Animation::Jumping;
        }
    }
    
    /// Duck
    pub fn duck(&mut self) {
        if self.on_ground && self.state == PlayerState::Super {
            self.animation = Animation::Ducking;
        }
    }
    
    /// Run (hold button)
    pub fn run(&mut self) {
        if self.on_ground {
            self.velocity.x = self.facing as f32 * 150.0; // Run speed
            self.animation = Animation::Running;
        }
    }
    
    /// Apply physics against the level's tile map.
    ///
    /// Resolves horizontal and vertical movement separately against solid
    /// tiles, so the player can stand on platforms, be blocked by pipes, and
    /// bump their head on blocks from below.
    fn apply_physics(&mut self, dt: f32, level: &Level) {
        const GRAVITY: f32 = 800.0;
        const MAX_FALL_SPEED: f32 = 400.0;
        const TILE: f32 = 16.0;

        // Gravity
        self.velocity.y += GRAVITY * dt;
        if self.velocity.y > MAX_FALL_SPEED {
            self.velocity.y = MAX_FALL_SPEED;
        }

        let height = self.hitbox_height();
        let width = 16.0;

        // --- Horizontal movement ---
        self.position.x += self.velocity.x * dt;

        // Clamp to the level's left edge.
        if self.position.x < 0.0 {
            self.position.x = 0.0;
            self.velocity.x = 0.0;
        }

        // Resolve horizontal collisions against solid tiles.
        // Find the leftmost solid tile column the player's leading edge is
        // entering, so we can snap flush against it.
        let mut blocking_col: Option<i64> = None;

        if self.velocity.x != 0.0 {
            let probe_x = if self.velocity.x > 0.0 {
                self.position.x + width
            } else {
                self.position.x
            };

            for tile_y in self.overlapping_tile_rows() {
                let col = (probe_x / TILE).floor() as i64;
                if col < 0 {
                    continue;
                }
                if let Some(tile) = level.get_tile(col as u32, tile_y as u32) {
                    if tile.solid {
                        blocking_col = Some(col);
                        break;
                    }
                }
            }
        }

        if let Some(col) = blocking_col {
            if self.velocity.x > 0.0 {
                // Snap so the player's right edge sits on the tile's left edge.
                self.position.x = (col as f32) * TILE - width;
            } else {
                // Snap so the player's left edge sits on the tile's right edge.
                self.position.x = ((col as f32) + 1.0) * TILE;
            }
            self.velocity.x = 0.0;
        }

        // --- Vertical movement ---
        self.position.y += self.velocity.y * dt;

        let mut landed_row: Option<i64> = None;
        let mut bumped_row: Option<i64> = None;

        for tile_x in self.overlapping_tile_cols(width) {
            if tile_x < 0 {
                continue;
            }

            // Falling: probe below the feet.
            if self.velocity.y > 0.0 {
                let probe_y = self.position.y + height;
                let row = (probe_y / TILE).floor() as i64;
                if let Some(tile) = level.get_tile(tile_x as u32, row as u32) {
                    if tile.solid {
                        landed_row = Some(row);
                        break;
                    }
                }
            }
            // Rising: probe above the head.
            else if self.velocity.y < 0.0 {
                let probe_y = self.position.y;
                let row = (probe_y / TILE).floor() as i64;
                if let Some(tile) = level.get_tile(tile_x as u32, row as u32) {
                    if tile.solid {
                        bumped_row = Some(row);
                        break;
                    }
                }
            }
        }

        if let Some(row) = landed_row {
            // Rest on top of the tile.
            self.position.y = (row as f32) * TILE - height;
            self.velocity.y = 0.0;
            self.on_ground = true;
            if self.animation == Animation::Jumping || self.animation == Animation::Falling {
                self.animation = Animation::Idle;
            }
        } else if let Some(row) = bumped_row {
            // Push back down below the tile.
            self.position.y = ((row as f32) + 1.0) * TILE;
            self.velocity.y = 0.0;
            self.on_ground = false;
        } else {
            // Airborne.
            self.on_ground = false;
            if self.velocity.y > 0.0 && self.animation == Animation::Jumping {
                self.animation = Animation::Falling;
            }
        }
    }

    /// Tile rows the player's vertical extent currently overlaps.
    fn overlapping_tile_rows(&self) -> std::ops::RangeInclusive<i64> {
        let height = self.hitbox_height();
        let first = (self.position.y / 16.0).floor() as i64;
        let last = ((self.position.y + height - 0.01) / 16.0).floor() as i64;
        first..=last
    }

    /// Tile columns the player's horizontal extent currently overlaps.
    fn overlapping_tile_cols(&self, width: f32) -> std::ops::RangeInclusive<i64> {
        let first = (self.position.x / 16.0).floor() as i64;
        let last = ((self.position.x + width - 0.01) / 16.0).floor() as i64;
        first..=last
    }

    /// Height of the player's collision box for the current state.
    fn hitbox_height(&self) -> f32 {
        match self.state {
            PlayerState::Small => 16.0,
            _ => 32.0,
        }
    }
    
    /// Update animation
    fn update_animation(&mut self, dt: f32) {
        self.anim_timer += dt;
        
        // Update animation frame
        const ANIM_SPEED: f32 = 0.1; // Seconds per frame
        if self.anim_timer >= ANIM_SPEED {
            self.anim_timer = 0.0;
            self.anim_frame = (self.anim_frame + 1) % 4; // 4 frames per animation
        }
    }
    
    /// Power up
    pub fn power_up(&mut self, new_state: PlayerState) {
        self.state = new_state;
        // TODO: Add power-up animation
    }
    
    /// Take damage
    pub fn take_damage(&mut self) {
        if self.invincible {
            return;
        }
        
        match self.state {
            PlayerState::Fire | PlayerState::Tanooki | PlayerState::Hammer | PlayerState::Frog => {
                // Degrade to super
                self.state = PlayerState::Super;
                self.invincible = true;
                self.invincible_timer = 2.0; // 2 seconds of invincibility
            },
            PlayerState::Super => {
                // Degrade to small and die
                self.die();
            },
            PlayerState::Small => {
                self.die();
            },
            _ => {}
        }
    }
    
    /// Die
    pub fn die(&mut self) {
        self.animation = Animation::Death;
        // TODO: Handle death animation and respawn
    }
    
    /// Get player hitbox
    pub fn get_hitbox(&self) -> (f32, f32, f32, f32) {
        // Return (x, y, width, height)
        let width = 16.0;
        let height = match self.state {
            PlayerState::Small => 16.0,
            _ => 32.0, // Super and above are taller
        };
        
        (self.position.x, self.position.y, width, height)
    }
}

impl Default for Player {
    fn default() -> Self {
        Self::new()
    }
}
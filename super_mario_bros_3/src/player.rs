//! Player Controller
//! 
//! Player movement, states, and animations.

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
    /// `ground_y` is the world-space Y of the walkable surface.
    pub fn update(&mut self, dt: f32, ground_y: f32) {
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
        self.apply_physics(dt, ground_y);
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
    
    /// Apply physics against a ground surface.
    ///
    /// `ground_y` is the world-space Y of the walkable surface (the top of the
    /// ground tiles). The player's feet are at `position.y + hitbox_height`.
    fn apply_physics(&mut self, dt: f32, ground_y: f32) {
        // Gravity
        const GRAVITY: f32 = 800.0;
        self.velocity.y += GRAVITY * dt;

        // Terminal velocity
        const MAX_FALL_SPEED: f32 = 400.0;
        if self.velocity.y > MAX_FALL_SPEED {
            self.velocity.y = MAX_FALL_SPEED;
        }

        // Apply velocity
        self.position.x += self.velocity.x * dt;
        self.position.y += self.velocity.y * dt;

        // Ground collision: feet must not sink below the surface.
        let feet = self.position.y + self.hitbox_height();
        if feet >= ground_y {
            self.position.y = ground_y - self.hitbox_height();
            self.velocity.y = 0.0;
            if !self.on_ground {
                self.on_ground = true;
                if self.animation == Animation::Jumping || self.animation == Animation::Falling {
                    self.animation = Animation::Idle;
                }
            }
        } else {
            // Airborne: switch to falling animation on the way down.
            self.on_ground = false;
            if self.velocity.y > 0.0 && self.animation == Animation::Jumping {
                self.animation = Animation::Falling;
            }
        }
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
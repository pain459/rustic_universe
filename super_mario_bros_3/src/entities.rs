//! Entity System
//! 
//! Enemies, items, and other interactive entities.

use crate::game::GameState;

/// Entity trait
pub trait Entity {
    /// Update entity
    fn update(&mut self, dt: f32, game_state: &mut GameState);
    
    /// Get entity position
    fn position(&self) -> (f32, f32);
    
    /// Get entity hitbox (x, y, width, height)
    fn hitbox(&self) -> (f32, f32, f32, f32);
    
    /// Check if entity is active
    fn is_active(&self) -> bool;
}

/// Enemy types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnemyType {
    Goomba,
    KoopaTroopa,
    PiranhaPlant,
    BuzzyBeetle,
    HammerBro,
    Lakitu,
    Spiny,
    BulletBill,
}

/// Enemy entity
pub struct Enemy {
    pub enemy_type: EnemyType,
    pub position: (f32, f32),
    pub velocity: (f32, f32),
    pub direction: i8,
    pub active: bool,
    pub health: u32,
    pub anim_frame: u32,
}

impl Enemy {
    pub fn new(enemy_type: EnemyType, x: f32, y: f32) -> Self {
        Self {
            enemy_type,
            position: (x, y),
            velocity: (0.0, 0.0),
            direction: -1, // Facing left by default
            active: true,
            health: 1,
            anim_frame: 0,
        }
    }
}

impl Entity for Enemy {
    fn update(&mut self, dt: f32, _game_state: &mut GameState) {
        if !self.active {
            return;
        }
        
        // Simple AI: move in direction
        self.position.0 += self.velocity.0 as f32 * dt;
        self.position.1 += self.velocity.1 as f32 * dt;
        
        // Apply gravity
        const GRAVITY: f32 = 800.0;
        self.velocity.1 += GRAVITY * dt;
        
        // TODO: Add collision with ground and platforms
    }
    
    fn position(&self) -> (f32, f32) {
        self.position
    }
    
    fn hitbox(&self) -> (f32, f32, f32, f32) {
        // Default enemy size
        (self.position.0, self.position.1, 16.0, 16.0)
    }
    
    fn is_active(&self) -> bool {
        self.active
    }
}

/// Item types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemType {
    Coin,
    Mushroom,
    FireFlower,
    Star,
    HammerSuit,
    TanookiSuit,
    FrogSuit,
    OneUp,
}

/// Item entity
pub struct Item {
    pub item_type: ItemType,
    pub position: (f32, f32),
    pub velocity: (f32, f32),
    pub active: bool,
    pub collected: bool,
}

impl Item {
    pub fn new(item_type: ItemType, x: f32, y: f32) -> Self {
        Self {
            item_type,
            position: (x, y),
            velocity: (0.0, 0.0),
            active: true,
            collected: false,
        }
    }
}

impl Entity for Item {
    fn update(&mut self, dt: f32, _game_state: &mut GameState) {
        if !self.active || self.collected {
            return;
        }
        
        // Apply gravity to falling items
        const GRAVITY: f32 = 400.0;
        self.velocity.1 += GRAVITY * dt;
        
        self.position.0 += self.velocity.0 * dt;
        self.position.1 += self.velocity.1 * dt;
    }
    
    fn position(&self) -> (f32, f32) {
        self.position
    }
    
    fn hitbox(&self) -> (f32, f32, f32, f32) {
        (self.position.0, self.position.1, 16.0, 16.0)
    }
    
    fn is_active(&self) -> bool {
        self.active && !self.collected
    }
}

/// Collectible item (coins, etc.)
pub struct Collectible {
    pub position: (f32, f32),
    pub collected: bool,
    pub value: u32,
}

impl Entity for Collectible {
    fn update(&mut self, _dt: f32, _game_state: &mut GameState) {
        // Collectibles don't update
    }
    
    fn position(&self) -> (f32, f32) {
        self.position
    }
    
    fn hitbox(&self) -> (f32, f32, f32, f32) {
        (self.position.0, self.position.1, 16.0, 16.0)
    }
    
    fn is_active(&self) -> bool {
        !self.collected
    }
}
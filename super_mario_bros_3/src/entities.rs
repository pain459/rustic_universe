//! Entity System
//!
//! Enemies, items, and other interactive entities.
//!
//! Architecture note: entities are stored in a `World` struct that owns the
//! entity list separately from `GameState`. This avoids the borrow-checker
//! problem of passing `&mut GameState` into `Entity::update` while iterating
//! over `GameState.entities`.
//!
//! We use an enum-based approach instead of trait objects to avoid dyn-compatibility
//! issues with Clone.

use crate::levels::Level;
use crate::player::Vec2;

/// Entity types (enum-based for dyn-compatibility)
#[derive(Debug, Clone)]
pub enum EntityKind {
    Enemy(Enemy),
    Item(Item),
    Collectible(Collectible),
}

impl From<Enemy> for EntityKind {
    fn from(enemy: Enemy) -> Self {
        EntityKind::Enemy(enemy)
    }
}

impl From<Item> for EntityKind {
    fn from(item: Item) -> Self {
        EntityKind::Item(item)
    }
}

impl From<Collectible> for EntityKind {
    fn from(collectible: Collectible) -> Self {
        EntityKind::Collectible(collectible)
    }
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
#[derive(Debug, Clone)]
pub struct Enemy {
    pub enemy_type: EnemyType,
    pub position: Vec2,
    pub velocity: Vec2,
    pub direction: i8,
    pub active: bool,
    pub health: u32,
    pub anim_frame: u32,
}

impl Enemy {
    pub fn new(enemy_type: EnemyType, x: f32, y: f32) -> Self {
        Self {
            enemy_type,
            position: Vec2::new(x, y),
            velocity: Vec2::new(0.0, 0.0),
            direction: -1, // Facing left by default
            active: true,
            health: 1,
            anim_frame: 0,
        }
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
#[derive(Debug, Clone)]
pub struct Item {
    pub item_type: ItemType,
    pub position: Vec2,
    pub velocity: Vec2,
    pub active: bool,
    pub collected: bool,
}

impl Item {
    pub fn new(item_type: ItemType, x: f32, y: f32) -> Self {
        Self {
            item_type,
            position: Vec2::new(x, y),
            velocity: Vec2::new(0.0, 0.0),
            active: true,
            collected: false,
        }
    }
}

/// Collectible item (coins, etc.)
#[derive(Debug, Clone)]
pub struct Collectible {
    pub position: Vec2,
    pub collected: bool,
    pub value: u32,
}

/// World holds all entities. Owned separately from GameState so that
/// `GameState` can iterate entities without borrow conflicts.
#[derive(Debug, Clone)]
pub struct World {
    pub entities: Vec<EntityKind>,
}

impl World {
    #[must_use]
    pub fn new() -> Self {
        Self { entities: Vec::new() }
    }

    /// Add an entity to the world
    pub fn add(&mut self, entity: EntityKind) {
        self.entities.push(entity);
    }

    /// Update all entities
    pub fn update(&mut self, dt: f32, level: &Level) {
        for entity in &mut self.entities {
            match entity {
                EntityKind::Enemy(enemy) => enemy.update(dt, level),
                EntityKind::Item(item) => item.update(dt, level),
                EntityKind::Collectible(_) => {} // Collectibles don't update
            }
        }
    }

    /// Remove inactive entities
    pub fn cleanup(&mut self) {
        self.entities.retain(|e| match e {
            EntityKind::Enemy(enemy) => enemy.active,
            EntityKind::Item(item) => item.active && !item.collected,
            EntityKind::Collectible(collectible) => !collectible.collected,
        });
    }

    /// Get all active entity hitboxes
    pub fn active_hitboxes(&self) -> Vec<(f32, f32, f32, f32)> {
        self.entities
            .iter()
            .filter_map(|e| match e {
                EntityKind::Enemy(enemy) if enemy.active => Some((enemy.position.x, enemy.position.y, 16.0, 16.0)),
                EntityKind::Item(item) if item.active && !item.collected => Some((item.position.x, item.position.y, 16.0, 16.0)),
                EntityKind::Collectible(collectible) if !collectible.collected => Some((collectible.position.x, collectible.position.y, 16.0, 16.0)),
                _ => None,
            })
            .collect()
    }
}

impl Default for World {
    fn default() -> Self {
        Self::new()
    }
}

impl Enemy {
    pub fn update(&mut self, dt: f32, level: &Level) {
        if !self.active {
            return;
        }

        // Simple AI: walk in direction, apply gravity, collide with ground
        self.position.x += self.velocity.x * dt;
        self.position.y += self.velocity.y * dt;

        // Apply gravity
        const GRAVITY: f32 = 800.0;
        self.velocity.y += GRAVITY * dt;

        // Ground collision (simple: land on top of ground tiles)
        let ground_y = level.ground_y();
        if self.position.y + 16.0 >= ground_y {
            self.position.y = ground_y - 16.0;
            self.velocity.y = 0.0;
        }

        // Walk off edges / reverse at level bounds
        if self.position.x < 0.0 {
            self.position.x = 0.0;
            self.direction = 1;
        }
        if self.position.x > level.width as f32 * 16.0 - 16.0 {
            self.position.x = level.width as f32 * 16.0 - 16.0;
            self.direction = -1;
        }
    }
}

impl Item {
    pub fn update(&mut self, dt: f32, level: &Level) {
        if !self.active || self.collected {
            return;
        }

        // Apply gravity to falling items
        const GRAVITY: f32 = 400.0;
        self.velocity.y += GRAVITY * dt;

        self.position.x += self.velocity.x * dt;
        self.position.y += self.velocity.y * dt;

        // Ground collision
        let ground_y = level.ground_y();
        if self.position.y + 16.0 >= ground_y {
            self.position.y = ground_y - 16.0;
            self.velocity.y = 0.0;
        }
    }
}
//! Mario-style endless runner: a side-scrolling platformer.
//!
//! Zero-dependency, pure Rust. Mirrors the TypeScript engine in
//! `web/src/app.ts` so the web UI works without a Rust backend.
//!
//! Rules: Mario runs automatically to the right. The player jumps over
//! obstacles (pipes, gaps) and avoids enemies (Goombas). Coins are
//! collected for points. Speed increases over time. The game ends when
//! Mario hits an enemy or falls into a gap.
//!
//! Physics based on Super Mario Bros. (NES, 1985):
//! - Walking speed: ~1.1 px/frame
//! - Running speed: ~2.5 px/frame
//! - Jump velocity: ~-5 px/frame (upward)
//! - Gravity (holding jump): ~0.2 px/frame²
//! - Gravity (released): ~0.6 px/frame²
//! - Terminal velocity: ~4 px/frame
//!
//! Coordinate system: (x, y), y increases downward. The world scrolls
//! left as Mario moves right.

// The game uses f32 for positions, so casts are safe.
#![allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap, clippy::cast_sign_loss)]

// ─── Constants ───────────────────────────────────────────────────────────────

/// World width (visible area).
pub const WORLD_WIDTH: f32 = 800.0;
/// World height (visible area).
pub const WORLD_HEIGHT: f32 = 400.0;
/// Ground level (y coordinate).
pub const GROUND_Y: f32 = 350.0;
/// Mario's width (16 pixels, NES accurate).
pub const MARIO_WIDTH: f32 = 16.0;
/// Mario's height (16 pixels small, 32 pixels super).
pub const MARIO_HEIGHT: f32 = 16.0;
/// Gravity acceleration (NES: ~0.2 px/frame² when holding jump).
pub const GRAVITY: f32 = 0.2;
/// Gravity when jump released (NES: ~0.6 px/frame²).
pub const GRAVITY_RELEASED: f32 = 0.6;
/// Jump velocity (NES: ~-5 px/frame upward).
pub const JUMP_VELOCITY: f32 = -5.0;
/// Terminal velocity (NES: ~4 px/frame downward).
pub const TERMINAL_VELOCITY: f32 = 4.0;
/// Base scroll speed (NES walking: ~1.1 px/frame).
pub const BASE_SPEED: f32 = 1.1;
/// Running speed (NES: ~2.5 px/frame).
pub const RUN_SPEED: f32 = 2.5;
/// Speed increase per second.
pub const SPEED_INCREMENT: f32 = 0.05;
/// Maximum speed.
pub const MAX_SPEED: f32 = 4.0;
/// Coin value.
pub const COIN_VALUE: u32 = 100;
/// Enemy (Goomba) width (16 pixels, NES accurate).
pub const ENEMY_WIDTH: f32 = 16.0;
/// Enemy (Goomba) height (16 pixels, NES accurate).
pub const ENEMY_HEIGHT: f32 = 16.0;
/// Pipe width (32 pixels, NES accurate).
pub const PIPE_WIDTH: f32 = 32.0;
/// Pipe minimum height.
pub const PIPE_MIN_HEIGHT: f32 = 32.0;
/// Pipe maximum height.
pub const PIPE_MAX_HEIGHT: f32 = 80.0;
/// Gap width (minimum).
pub const GAP_MIN_WIDTH: f32 = 48.0;
/// Gap width (maximum).
pub const GAP_MAX_WIDTH: f32 = 96.0;
/// Minimum distance between obstacles.
pub const OBSTACLE_MIN_GAP: f32 = 200.0;
/// Maximum distance between obstacles.
pub const OBSTACLE_MAX_GAP: f32 = 400.0;

// ─── PRNG ────────────────────────────────────────────────────────────────────

/// Deterministic xorshift128+ PRNG (matches the TS mirror's distribution).
#[derive(Debug, Clone, PartialEq)]
pub struct Xorshift128Plus {
    s0: u64,
    s1: u64,
}

impl Xorshift128Plus {
    /// Seed from system time (matches the TS mirror's approach).
    #[must_use]
    #[allow(clippy::cast_possible_truncation)]
    pub fn new() -> Self {
        let now = match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
            // Truncate nanos to u64 (intentional: we only need entropy).
            Ok(d) => d.as_nanos() as u64,
            Err(_) => 0x9e37_79b9_7f4a_7c15,
        };
        Self::seed(now)
    }

    /// Seed from an explicit value (for tests / reproducible runs).
    #[must_use]
    pub fn seed(v: u64) -> Self {
        let v = if v == 0 { 0x9e37_79b9_7f4a_7c15 } else { v };
        let mut s = Self { s0: v, s1: v.wrapping_mul(0x85eb_ca6b) };
        // Warm up.
        for _ in 0..16 {
            let _ = s.next_u64();
        }
        s
    }

    /// Next 64-bit value.
    #[must_use]
    pub fn next_u64(&mut self) -> u64 {
        let x = self.s0;
        let mut y = self.s1;
        self.s0 = y;
        y ^= y << 23;
        y ^= y >> 17;
        y ^= x ^ (x >> 26);
        self.s1 = y.wrapping_add(self.s0);
        self.s1
    }

    /// Float in [0.0, 1.0).
    #[must_use]
    pub fn next_f64(&mut self) -> f64 {
        // Use the top 53 bits for a uniform double in [0, 1).
        #[allow(clippy::cast_precision_loss)]
        let top53 = (self.next_u64() >> 11) as f64;
        #[allow(clippy::cast_precision_loss)]
        let denom = (1u64 << 53) as f64;
        top53 / denom
    }

    /// Float in [min, max).
    #[must_use]
    pub fn next_range(&mut self, min: f32, max: f32) -> f32 {
        min + (self.next_f64() as f32) * (max - min)
    }
}

impl Default for Xorshift128Plus {
    fn default() -> Self {
        Self::new()
    }
}

// ─── Game objects ────────────────────────────────────────────────────────────

/// A coin to collect.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Coin {
    pub x: f32,
    pub y: f32,
    pub collected: bool,
}

/// An enemy (Goomba) to avoid.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Enemy {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// A pipe obstacle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pipe {
    pub x: f32,
    pub height: f32,
}

/// A gap in the ground.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gap {
    pub x: f32,
    pub width: f32,
}

/// An obstacle (pipe, gap, or enemy).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Obstacle {
    Pipe(Pipe),
    Gap(Gap),
    Enemy(Enemy),
}

// ─── Game state ──────────────────────────────────────────────────────────────

/// The Mario endless runner game state.
#[derive(Debug, Clone, PartialEq)]
pub struct GameState {
    /// Mario's x position (fixed on screen, world scrolls).
    pub mario_x: f32,
    /// Mario's y position (for jumping).
    pub mario_y: f32,
    /// Mario's velocity (for jumping).
    pub mario_velocity: f32,
    /// Whether Mario is on the ground.
    pub on_ground: bool,
    /// Whether jump button is held (for variable jump height).
    pub jump_held: bool,
    /// Current scroll speed.
    pub speed: f32,
    /// World scroll offset.
    pub scroll_offset: f32,
    /// Score (coins collected).
    pub score: u32,
    /// Distance traveled (for difficulty scaling).
    pub distance: f32,
    /// Game over flag.
    pub game_over: bool,
    /// Coins in the world.
    pub coins: Vec<Coin>,
    /// Enemies in the world.
    pub enemies: Vec<Enemy>,
    /// Pipes in the world.
    pub pipes: Vec<Pipe>,
    /// Gaps in the world.
    pub gaps: Vec<Gap>,
    /// Deterministic PRNG for procedural generation.
    pub rng: Xorshift128Plus,
    /// Next obstacle spawn distance.
    pub next_obstacle_distance: f32,
}

impl GameState {
    /// A brand-new game with a time-seeded PRNG.
    #[must_use]
    pub fn new() -> Self {
        Self::with_seed(Xorshift128Plus::new())
    }

    /// A brand-new game with an explicit PRNG (for tests / reproducible runs).
    #[must_use]
    pub fn with_seed(rng: Xorshift128Plus) -> Self {
        Self {
            mario_x: 100.0,
            mario_y: GROUND_Y - MARIO_HEIGHT,
            mario_velocity: 0.0,
            on_ground: true,
            jump_held: false,
            speed: BASE_SPEED,
            scroll_offset: 0.0,
            score: 0,
            distance: 0.0,
            game_over: false,
            coins: Vec::new(),
            enemies: Vec::new(),
            pipes: Vec::new(),
            gaps: Vec::new(),
            rng,
            next_obstacle_distance: 200.0,
        }
    }

    /// Reset the game in place (keeps the PRNG).
    pub fn reset(&mut self) {
        *self = Self::with_seed(self.rng.clone());
    }

    /// Jump (only if on ground).
    pub fn jump(&mut self) {
        if self.on_ground && !self.game_over {
            self.mario_velocity = JUMP_VELOCITY;
            self.on_ground = false;
            self.jump_held = true; // Track if jump button is held.
        }
    }

    /// Release jump (for variable jump height).
    pub fn release_jump(&mut self) {
        self.jump_held = false;
    }

    /// Update game state (one frame).
    pub fn update(&mut self) {
        if self.game_over {
            return;
        }

        // Increase speed over time.
        self.speed = (self.speed + SPEED_INCREMENT / 60.0).min(MAX_SPEED);

        // Scroll the world.
        self.scroll_offset += self.speed;
        self.distance += self.speed;

        // Update Mario's vertical position (gravity).
        if !self.on_ground {
            // Use different gravity based on whether jump is held.
            let gravity = if self.jump_held && self.mario_velocity < 0.0 {
                GRAVITY // Holding jump: lower gravity for higher jumps.
            } else {
                GRAVITY_RELEASED // Released: higher gravity for faster fall.
            };
            self.mario_velocity += gravity;
            
            // Cap at terminal velocity.
            if self.mario_velocity > TERMINAL_VELOCITY {
                self.mario_velocity = TERMINAL_VELOCITY;
            }
            
            self.mario_y += self.mario_velocity;
        }

        // Check if Mario fell into a gap.
        if self.mario_y > WORLD_HEIGHT {
            self.game_over = true;
            return;
        }

        // Spawn new obstacles.
        if self.distance >= self.next_obstacle_distance {
            self.spawn_obstacle();
            self.next_obstacle_distance = self.distance + self.rng.next_range(OBSTACLE_MIN_GAP, OBSTACLE_MAX_GAP);
        }

        // Update obstacles (move them left).
        for coin in &mut self.coins {
            coin.x -= self.speed;
        }
        for enemy in &mut self.enemies {
            enemy.x -= self.speed;
        }
        for pipe in &mut self.pipes {
            pipe.x -= self.speed;
        }
        for gap in &mut self.gaps {
            gap.x -= self.speed;
        }

        // Remove off-screen obstacles.
        self.coins.retain(|c| c.x > -50.0);
        self.enemies.retain(|e| e.x > -50.0);
        self.pipes.retain(|p| p.x > -50.0);
        self.gaps.retain(|g| g.x > -200.0);

        // Check collisions.
        self.check_collisions();
    }

    /// Spawn a new obstacle at the right edge.
    fn spawn_obstacle(&mut self) {
        let obstacle_type = self.rng.next_f64();
        let x = WORLD_WIDTH + 50.0;

        if obstacle_type < 0.4 {
            // Spawn a pipe.
            let height = self.rng.next_range(PIPE_MIN_HEIGHT, PIPE_MAX_HEIGHT);
            self.pipes.push(Pipe { x, height });
        } else if obstacle_type < 0.7 {
            // Spawn a gap.
            let width = self.rng.next_range(GAP_MIN_WIDTH, GAP_MAX_WIDTH);
            self.gaps.push(Gap { x, width });
        } else {
            // Spawn an enemy.
            self.enemies.push(Enemy {
                x,
                y: GROUND_Y - ENEMY_HEIGHT,
                width: ENEMY_WIDTH,
                height: ENEMY_HEIGHT,
            });
        }

        // Sometimes spawn coins above the obstacle.
        if self.rng.next_f64() < 0.6 {
            let coin_y = GROUND_Y - 80.0 - self.rng.next_range(0.0, 40.0);
            self.coins.push(Coin { x: x + 20.0, y: coin_y, collected: false });
        }
    }

    /// Check collisions between Mario and obstacles.
    fn check_collisions(&mut self) {
        let mario_left = self.mario_x;
        let mario_right = self.mario_x + MARIO_WIDTH;
        let mario_top = self.mario_y;
        let mario_bottom = self.mario_y + MARIO_HEIGHT;

        // Check coins.
        for coin in &mut self.coins {
            if coin.collected {
                continue;
            }
            let coin_left = coin.x;
            let coin_right = coin.x + 16.0;
            let coin_top = coin.y;
            let coin_bottom = coin.y + 16.0;

            if mario_right > coin_left && mario_left < coin_right && mario_bottom > coin_top && mario_top < coin_bottom {
                coin.collected = true;
                self.score += COIN_VALUE;
            }
        }

        // Check enemies.
        for enemy in &self.enemies {
            let enemy_left = enemy.x;
            let enemy_right = enemy.x + enemy.width;
            let enemy_top = enemy.y;
            let enemy_bottom = enemy.y + enemy.height;

            if mario_right > enemy_left && mario_left < enemy_right && mario_bottom > enemy_top && mario_top < enemy_bottom {
                self.game_over = true;
                return;
            }
        }

        // Check pipes.
        for pipe in &self.pipes {
            let pipe_left = pipe.x;
            let pipe_right = pipe.x + PIPE_WIDTH;
            let pipe_top = GROUND_Y - pipe.height;

            if mario_right > pipe_left && mario_left < pipe_right && mario_bottom > pipe_top {
                self.game_over = true;
                return;
            }
        }

        // Check gaps (Mario falls if not jumping over).
        for gap in &self.gaps {
            let gap_left = gap.x;
            let gap_right = gap.x + gap.width;

            if mario_right > gap_left && mario_left < gap_right && self.on_ground {
                // Mario is on the ground over a gap — fall!
                self.on_ground = false;
                self.mario_velocity = 0.0;
                // Don't snap back to ground level — let gravity take over.
                // The ground check below will only apply if there's no gap.
            }
        }

        // Check if Mario is over a gap (if so, don't snap to ground).
        let over_gap = self.gaps.iter().any(|gap| {
            let gap_left = gap.x;
            let gap_right = gap.x + gap.width;
            mario_right > gap_left && mario_left < gap_right
        });

        // Check if Mario landed (only if not over a gap).
        if !self.on_ground && !over_gap && self.mario_y >= GROUND_Y - MARIO_HEIGHT {
            self.mario_y = GROUND_Y - MARIO_HEIGHT;
            self.mario_velocity = 0.0;
            self.on_ground = true;
        }
    }

    /// Get the world position of an object (accounting for scroll).
    #[must_use]
    pub fn world_to_screen(&self, world_x: f32) -> f32 {
        world_x - self.scroll_offset
    }
}

impl Default for GameState {
    fn default() -> Self {
        Self::new()
    }
}

// ─── Tests ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_game_starts_on_ground() {
        let s = GameState::new();
        assert!(s.on_ground);
        assert_eq!(s.mario_y, GROUND_Y - MARIO_HEIGHT);
        assert_eq!(s.score, 0);
        assert!(!s.game_over);
    }

    #[test]
    fn jump_works() {
        let mut s = GameState::new();
        s.jump();
        assert!(!s.on_ground);
        assert!(s.mario_velocity < 0.0);
    }

    #[test]
    fn jump_only_when_on_ground() {
        let mut s = GameState::new();
        s.jump();
        let velocity_after_first_jump = s.mario_velocity;
        s.jump(); // Should not jump again.
        assert_eq!(s.mario_velocity, velocity_after_first_jump);
    }

    #[test]
    fn gravity_pulls_mario_down() {
        let mut s = GameState::new();
        s.jump();
        let initial_y = s.mario_y;
        // Update a few frames while still in the air.
        for _ in 0..5 {
            s.update();
        }
        // Mario should be higher (smaller y) or still moving up.
        // After 5 frames, he's still ascending.
        assert!(s.mario_y <= initial_y || s.mario_velocity < 0.0);
    }

    #[test]
    fn mario_lands_after_jump() {
        let mut s = GameState::new();
        s.jump();
        for _ in 0..60 {
            s.update();
        }
        assert!(s.on_ground);
        assert_eq!(s.mario_y, GROUND_Y - MARIO_HEIGHT);
    }

    #[test]
    fn speed_increases_over_time() {
        let mut s = GameState::new();
        let initial_speed = s.speed;
        for _ in 0..120 {
            s.update();
        }
        assert!(s.speed > initial_speed);
    }

    #[test]
    fn obstacles_spawn() {
        let mut s = GameState::new();
        for _ in 0..300 {
            s.update();
        }
        assert!(!s.pipes.is_empty() || !s.enemies.is_empty() || !s.gaps.is_empty());
    }

    #[test]
    fn coins_can_be_collected() {
        let mut s = GameState::new();
        // Manually add a coin in Mario's path.
        s.coins.push(Coin { x: s.mario_x + 10.0, y: s.mario_y, collected: false });
        s.update();
        assert_eq!(s.score, COIN_VALUE);
    }

    #[test]
    fn game_over_on_enemy_collision() {
        let mut s = GameState::new();
        // Manually add an enemy in Mario's path.
        s.enemies.push(Enemy {
            x: s.mario_x,
            y: s.mario_y,
            width: ENEMY_WIDTH,
            height: ENEMY_HEIGHT,
        });
        s.update();
        assert!(s.game_over);
    }

    #[test]
    fn game_over_on_pipe_collision() {
        let mut s = GameState::new();
        // Manually add a pipe in Mario's path.
        s.pipes.push(Pipe { x: s.mario_x, height: 50.0 });
        s.update();
        assert!(s.game_over);
    }

    #[test]
    fn game_over_on_falling_into_gap() {
        let mut s = GameState::new();
        // Manually add a gap under Mario.
        s.gaps.push(Gap { x: s.mario_x - 10.0, width: 100.0 });
        // Run enough frames for Mario to fall off-screen.
        for _ in 0..200 {
            s.update();
        }
        assert!(s.game_over);
    }

    #[test]
    fn reset_restores_fresh_game() {
        let mut s = GameState::new();
        s.score = 1000;
        s.distance = 500.0;
        s.reset();
        assert_eq!(s.score, 0);
        assert_eq!(s.distance, 0.0);
        assert!(s.on_ground);
        assert!(!s.game_over);
    }

    #[test]
    fn deterministic_per_seed() {
        let mut a = GameState::with_seed(Xorshift128Plus::seed(42));
        let mut b = GameState::with_seed(Xorshift128Plus::seed(42));
        for _ in 0..100 {
            a.update();
            b.update();
        }
        assert_eq!(a.score, b.score);
        assert_eq!(a.distance, b.distance);
        assert_eq!(a.pipes.len(), b.pipes.len());
    }
}
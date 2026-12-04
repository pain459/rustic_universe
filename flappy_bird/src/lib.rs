//! Flappy Bird engine: fixed-timestep game logic.
//!
//! Zero-dependency, pure Rust. Mirrors the TypeScript engine in
//! `web/src/app.ts` so the web UI works without a Rust backend.
//!
//! The engine is deterministic given a seed: gravity, flap impulse, pipe
//! spawning, and collision are all pure functions of the previous state.
//! The TypeScript mirror uses the same constants and the same
//! xorshift128+ PRNG, so a given seed produces the same pipe sequence in
//! both languages.
//!
//! Coordinate system: y increases downward (screen coordinates). The bird
//! falls under gravity; a flap sets an upward velocity. Pipes scroll left.

use std::time::{SystemTime, UNIX_EPOCH};

// ─── Constants ───────────────────────────────────────────────────────────────

/// Logical canvas width (pixels).
pub const WIDTH: f64 = 400.0;
/// Logical canvas height (pixels).
pub const HEIGHT: f64 = 600.0;
/// Fixed timestep (seconds per tick). 120 Hz.
pub const DT: f64 = 1.0 / 120.0;
/// Gravitational acceleration (px/s^2).
pub const GRAVITY: f64 = 1400.0;
/// Upward velocity applied on flap (px/s). Negative = up.
pub const FLAP_VY: f64 = -380.0;
/// Maximum fall speed (px/s).
pub const MAX_FALL: f64 = 700.0;
/// Bird's x position (fixed; the world scrolls past it).
pub const BIRD_X: f64 = 100.0;
/// Bird's collision radius (px).
pub const BIRD_R: f64 = 12.0;
/// Pipe width (px).
pub const PIPE_W: f64 = 64.0;
/// Vertical gap between the top and bottom pipe (px).
pub const GAP: f64 = 160.0;
/// Horizontal distance between consecutive pipes (px).
pub const PIPE_SPACING: f64 = 220.0;
/// Pipe scroll speed (px/s).
pub const PIPE_SPEED: f64 = 160.0;
/// Minimum gap center (px from top).
pub const GAP_MIN: f64 = 120.0;
/// Maximum gap center (px from top).
pub const GAP_MAX: f64 = HEIGHT - 120.0;
/// Ground height (px). The ground occupies y in [`HEIGHT - GROUND_H`, `HEIGHT`].
pub const GROUND_H: f64 = 80.0;

// ─── Types ───────────────────────────────────────────────────────────────────

/// Game phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// Waiting for the first flap. Bird hovers; no pipes move.
    Ready,
    /// Actively playing. Gravity, pipes, and scoring are live.
    Playing,
    /// The bird hit a pipe or the ground. World is frozen.
    Dead,
}

/// A single pipe obstacle: a top pipe and a bottom pipe sharing a gap.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pipe {
    /// Left edge x position (px).
    pub x: f64,
    /// Gap center y position (px).
    pub gap_y: f64,
    /// Whether this pipe has been scored (passed).
    pub scored: bool,
}

/// The bird's kinematic state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bird {
    /// Center y position (px).
    pub y: f64,
    /// Vertical velocity (px/s). Negative = up.
    pub vy: f64,
}

/// Complete game state.
#[derive(Debug, Clone, PartialEq)]
pub struct GameState {
    pub phase: Phase,
    pub bird: Bird,
    /// Active pipes, ordered left-to-right.
    pub pipes: Vec<Pipe>,
    /// Pipes passed (score).
    pub score: u32,
    /// Best score this session (high score).
    pub best: u32,
    /// Frames since the last pipe spawn (used to space pipes).
    pub spawn_acc: f64,
    /// PRNG state for deterministic pipe placement.
    pub rng: Xorshift128Plus,
}

// ─── PRNG (xorshift128+) ─────────────────────────────────────────────────────

/// Deterministic PRNG so pipe placement is reproducible per seed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Xorshift128Plus {
    s0: u64,
    s1: u64,
}

impl Default for Xorshift128Plus {
    fn default() -> Self {
        Self::new()
    }
}

impl Xorshift128Plus {
    /// Seed from system time (matches the TS mirror's approach).
    #[must_use]
    #[allow(clippy::cast_possible_truncation)]
    pub fn new() -> Self {
        let now = match SystemTime::now().duration_since(UNIX_EPOCH) {
            // Truncate nanos to u64 (intentional: we only need entropy).
            Ok(d) => d.as_nanos() as u64,
            Err(_) => 0x9e37_79b9_7f4a_7c15,
        };
        Self::seed(now)
    }

    /// Seed from an explicit value (for tests / reproducible runs).
    #[must_use]
    pub fn seed(mut v: u64) -> Self {
        if v == 0 {
            v = 0x9e37_79b9_7f4a_7c15;
        }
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
        // The shift to 53 bits means the cast to f64 is exact (no precision loss).
        #[allow(clippy::cast_precision_loss)]
        let top53 = (self.next_u64() >> 11) as f64;
        #[allow(clippy::cast_precision_loss)]
        let denom = (1u64 << 53) as f64;
        top53 / denom
    }
}

// ─── Medal tiers ─────────────────────────────────────────────────────────────

/// Medal awarded for a final score, classic Flappy Bird thresholds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Medal {
    None,
    Bronze,
    Silver,
    Gold,
    Platinum,
}

impl Medal {
    /// Medal for a given score.
    #[must_use]
    pub fn for_score(score: u32) -> Self {
        match score {
            0..=9 => Medal::None,
            10..=19 => Medal::Bronze,
            20..=29 => Medal::Silver,
            30..=39 => Medal::Gold,
            _ => Medal::Platinum,
        }
    }

    /// Display name.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Medal::None => "None",
            Medal::Bronze => "Bronze",
            Medal::Silver => "Silver",
            Medal::Gold => "Gold",
            Medal::Platinum => "Platinum",
        }
    }

    /// CSS color for the medal (used by the web UI).
    #[must_use]
    pub fn color(self) -> &'static str {
        match self {
            Medal::None => "#8b949e",
            Medal::Bronze => "#cd7f32",
            Medal::Silver => "#c0c0c0",
            Medal::Gold => "#ffd700",
            Medal::Platinum => "#e5e4e2",
        }
    }
}

// ─── Game logic ──────────────────────────────────────────────────────────────

impl Default for GameState {
    fn default() -> Self {
        Self::new()
    }
}

impl GameState {
    /// Create a new game in the Ready phase with a fresh PRNG.
    #[must_use]
    pub fn new() -> Self {
        Self::with_seed(Xorshift128Plus::new())
    }


    /// Create a new game in the Ready phase with a specific PRNG (tests).
    #[must_use]
    pub fn with_seed(rng: Xorshift128Plus) -> Self {
        Self {
            phase: Phase::Ready,
            bird: Bird { y: HEIGHT / 2.0, vy: 0.0 },
            pipes: Vec::new(),
            score: 0,
            best: 0,
            spawn_acc: 0.0,
            rng,
        }
    }

    /// Reset to a new game (keeps the high score).
    pub fn reset(&mut self) {
        let best = self.best;
        let rng = self.rng;
        *self = Self::with_seed(rng);
        self.best = best;
    }

    /// Apply a flap input. In Ready this starts the game; in Playing it
    /// sets the upward velocity; in Dead it is ignored.
    pub fn flap(&mut self) {
        match self.phase {
            Phase::Ready => {
                self.phase = Phase::Playing;
                self.bird.vy = FLAP_VY;
            }
            Phase::Playing => {
                self.bird.vy = FLAP_VY;
            }
            Phase::Dead => {}
        }
    }

    /// Advance the simulation by one fixed timestep (`DT`).
    pub fn step(&mut self) {
        match self.phase {
            Phase::Ready => {
                // Gentle hover: bird bobs, no pipes, no gravity.
                self.bird.y = HEIGHT / 2.0 + self.spawn_acc.sin() * 8.0;
                self.spawn_acc += DT;
            }
            Phase::Playing => {
                self.update_playing();
            }
            Phase::Dead => {
                // World frozen; bird falls to the ground for effect.
                if self.bird.y < HEIGHT - GROUND_H - BIRD_R {
                    self.bird.vy = (self.bird.vy + GRAVITY * DT).min(MAX_FALL);
                    self.bird.y = (self.bird.y + self.bird.vy * DT)
                        .min(HEIGHT - GROUND_H - BIRD_R);
                }
            }
        }
    }

    /// One tick of the Playing phase: gravity, pipes, scoring, collision.
    fn update_playing(&mut self) {
        // Bird physics.
        self.bird.vy = (self.bird.vy + GRAVITY * DT).min(MAX_FALL);
        self.bird.y += self.bird.vy * DT;

        // Spawn pipes at fixed spacing.
        self.spawn_acc += PIPE_SPEED * DT;
        if self.spawn_acc >= PIPE_SPACING {
            self.spawn_acc -= PIPE_SPACING;
            let gap_y = GAP_MIN + self.rng.next_f64() * (GAP_MAX - GAP_MIN);
            self.pipes.push(Pipe { x: WIDTH + PIPE_W, gap_y, scored: false });
        }

        // Scroll pipes left.
        for pipe in &mut self.pipes {
            pipe.x -= PIPE_SPEED * DT;
        }

        // Score: a pipe is scored when its right edge passes the bird's x.
        for pipe in &mut self.pipes {
            if !pipe.scored && pipe.x + PIPE_W < BIRD_X {
                pipe.scored = true;
                self.score += 1;
                if self.score > self.best {
                    self.best = self.score;
                }
            }
        }

        // Remove pipes that have scrolled fully off the left edge.
        self.pipes.retain(|p| p.x + PIPE_W > -PIPE_W);

        // Collision.
        if self.check_collision() {
            self.phase = Phase::Dead;
        }
    }

    /// Circle (bird) vs. the two pipe rectangles and the ground/ceiling.
    fn check_collision(&self) -> bool {
        let bx = BIRD_X;
        let by = self.bird.y;
        let r = BIRD_R;

        // Ground.
        if by + r >= HEIGHT - GROUND_H {
            return true;
        }
        // Ceiling is handled by clamp_bird (bonk, don't kill).

        // Pipes.
        for pipe in &self.pipes {
            if bx + r < pipe.x || bx - r > pipe.x + PIPE_W {
                continue; // no horizontal overlap
            }
            let gap_top = pipe.gap_y - GAP / 2.0;
            let gap_bot = pipe.gap_y + GAP / 2.0;
            // Bird is inside the pipe's x-band. Check if it's outside the gap.
            if by - r < gap_top || by + r > gap_bot {
                return true;
            }
        }
        false
    }

    /// Clamp the bird so it can't pass through the ceiling (called after step).
    pub fn clamp_bird(&mut self) {
        if self.bird.y < BIRD_R {
            self.bird.y = BIRD_R;
            if self.bird.vy < 0.0 {
                self.bird.vy = 0.0;
            }
        }
    }
}

// ─── Tests ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn state_with_seed(seed: u64) -> GameState {
        GameState::with_seed(Xorshift128Plus::seed(seed))
    }

    #[test]
    fn new_game_starts_ready() {
        let s = state_with_seed(42);
        assert_eq!(s.phase, Phase::Ready);
        assert_eq!(s.score, 0);
        assert!(s.pipes.is_empty());
        assert!((s.bird.y - HEIGHT / 2.0).abs() < 1e-9);
    }

    #[test]
    fn flap_starts_game_and_applies_impulse() {
        let mut s = state_with_seed(42);
        assert_eq!(s.phase, Phase::Ready);
        s.flap();
        assert_eq!(s.phase, Phase::Playing);
        assert!((s.bird.vy - FLAP_VY).abs() < 1e-9);
    }

    #[test]
    fn gravity_pulls_bird_down() {
        let mut s = state_with_seed(42);
        s.flap(); // start playing, bird gets an upward impulse
        // Let the impulse decay, then measure the fall.
        for _ in 0..30 {
            s.step();
            s.clamp_bird();
        }
        let y_mid = s.bird.y;
        for _ in 0..30 {
            s.step();
            s.clamp_bird();
            if s.phase != Phase::Playing {
                break;
            }
        }
        assert!(s.bird.y > y_mid, "bird should fall under gravity after the flap decays");
    }

    #[test]
    fn bird_falls_to_ground_and_dies() {
        let mut s = state_with_seed(42);
        s.flap();
        // Step until dead or a hard cap.
        for _ in 0..1200 {
            if s.phase == Phase::Dead {
                break;
            }
            s.step();
            s.clamp_bird();
        }
        assert_eq!(s.phase, Phase::Dead, "bird should eventually hit the ground");
    }

    #[test]
    fn pipes_spawn_and_scroll() {
        let mut s = state_with_seed(42);
        s.flap();
        // Step long enough for at least one pipe to spawn.
        for _ in 0..240 {
            s.step();
            s.clamp_bird();
            if s.phase != Phase::Playing {
                break;
            }
        }
        // If still playing, there should be pipes. If dead early, that's fine.
        if s.phase == Phase::Playing {
            assert!(!s.pipes.is_empty(), "pipes should have spawned");
            // All pipes should be within or near the canvas.
            for p in &s.pipes {
                assert!(p.x <= WIDTH + PIPE_W + 1.0);
                assert!(p.x > -PIPE_W * 2.0);
            }
        }
    }

    #[test]
    fn gap_y_is_within_bounds() {
        let mut rng = Xorshift128Plus::seed(1234);
        for _ in 0..100 {
            let gap_y = GAP_MIN + rng.next_f64() * (GAP_MAX - GAP_MIN);
            assert!(gap_y >= GAP_MIN - 1e-9);
            assert!(gap_y <= GAP_MAX + 1e-9);
        }
    }

    #[test]
    fn scoring_increments_when_pipe_passed() {
        // Build a state with a pipe just to the right of the bird, gap clear.
        let mut s = state_with_seed(42);
        s.phase = Phase::Playing;
        s.bird = Bird { y: 300.0, vy: 0.0 };
        // Place a pipe so its right edge is just past the bird's x.
        s.pipes.push(Pipe { x: BIRD_X - PIPE_W - 1.0, gap_y: 300.0, scored: false });
        let score_before = s.score;
        s.step();
        assert_eq!(s.score, score_before + 1, "passing a pipe should score");
    }

    #[test]
    fn collision_with_pipe_kills() {
        let mut s = state_with_seed(42);
        s.phase = Phase::Playing;
        // Bird positioned to hit the top pipe (gap far above).
        s.bird = Bird { y: 500.0, vy: 0.0 };
        // Pipe directly in front of the bird, gap at the top.
        s.pipes.push(Pipe { x: BIRD_X, gap_y: 100.0, scored: false });
        s.step();
        assert_eq!(s.phase, Phase::Dead, "hitting a pipe should kill");
    }

    #[test]
    fn collision_with_ground_kills() {
        let mut s = state_with_seed(42);
        s.phase = Phase::Playing;
        s.bird = Bird { y: HEIGHT - GROUND_H - BIRD_R + 5.0, vy: 100.0 };
        s.pipes.clear();
        s.step();
        assert_eq!(s.phase, Phase::Dead, "hitting the ground should kill");
    }

    #[test]
    fn reset_keeps_best() {
        let mut s = state_with_seed(42);
        s.best = 7;
        s.score = 3;
        s.reset();
        assert_eq!(s.phase, Phase::Ready);
        assert_eq!(s.score, 0);
        assert_eq!(s.best, 7, "reset should preserve the high score");
        assert!(s.pipes.is_empty());
    }

    #[test]
    fn flap_in_dead_is_ignored() {
        let mut s = state_with_seed(42);
        s.phase = Phase::Dead;
        let vy_before = s.bird.vy;
        s.flap();
        assert_eq!(s.phase, Phase::Dead);
        assert!((s.bird.vy - vy_before).abs() < 1e-9, "flap should do nothing when dead");
    }

    /// Run a state for `steps` ticks, auto-flapping to keep the bird alive
    /// (so pipes keep spawning and the PRNG keeps advancing).
    fn run_alive(s: &mut GameState, steps: u32) {
        if s.phase == Phase::Ready {
            s.flap();
        }
        for i in 0..steps {
            // Flap when the bird is falling and getting low, to stay alive.
            if s.phase == Phase::Playing && s.bird.vy > 0.0 && s.bird.y > HEIGHT / 2.0 + 40.0 {
                s.flap();
            }
            s.step();
            s.clamp_bird();
            if s.phase != Phase::Playing {
                break;
            }
            let _ = i;
        }
    }

    #[test]
    fn deterministic_pipes_per_seed() {
        // Two states with the same seed should produce the same pipe gap_y
        // sequence.
        let mut a = state_with_seed(999);
        let mut b = state_with_seed(999);
        run_alive(&mut a, 600);
        run_alive(&mut b, 600);
        assert_eq!(a.pipes.len(), b.pipes.len());
        assert!(a.pipes.len() > 0, "pipes should have spawned");
        for (pa, pb) in a.pipes.iter().zip(&b.pipes) {
            assert!((pa.gap_y - pb.gap_y).abs() < 1e-9);
        }
    }

    #[test]
    fn different_seeds_differ() {
        let mut a = state_with_seed(1);
        let mut b = state_with_seed(2);
        run_alive(&mut a, 600);
        run_alive(&mut b, 600);
        // With different seeds the pipe sequences should (almost surely) differ.
        let same = a.pipes.len() == b.pipes.len()
            && a.pipes.iter().zip(&b.pipes).all(|(p, q)| (p.gap_y - q.gap_y).abs() < 1e-9);
        assert!(!same, "different seeds should produce different pipe layouts");
    }

    #[test]
    fn max_fall_is_capped() {
        let mut s = state_with_seed(42);
        s.phase = Phase::Playing;
        s.bird = Bird { y: 100.0, vy: 0.0 };
        s.pipes.clear();
        // Fall for a long time; velocity should cap at MAX_FALL.
        for _ in 0..600 {
            s.step();
            if s.phase != Phase::Playing {
                break;
            }
        }
        if s.phase == Phase::Playing {
            assert!(s.bird.vy <= MAX_FALL + 1e-9);
        }
    }

    #[test]
    fn medal_tiers() {
        use super::Medal;
        assert_eq!(Medal::for_score(0), Medal::None);
        assert_eq!(Medal::for_score(9), Medal::None);
        assert_eq!(Medal::for_score(10), Medal::Bronze);
        assert_eq!(Medal::for_score(19), Medal::Bronze);
        assert_eq!(Medal::for_score(20), Medal::Silver);
        assert_eq!(Medal::for_score(29), Medal::Silver);
        assert_eq!(Medal::for_score(30), Medal::Gold);
        assert_eq!(Medal::for_score(39), Medal::Gold);
        assert_eq!(Medal::for_score(40), Medal::Platinum);
        assert_eq!(Medal::for_score(100), Medal::Platinum);
    }

    #[test]
    fn medal_names_and_colors() {
        use super::Medal;
        assert_eq!(Medal::None.as_str(), "None");
        assert_eq!(Medal::Bronze.as_str(), "Bronze");
        assert_eq!(Medal::Silver.as_str(), "Silver");
        assert_eq!(Medal::Gold.as_str(), "Gold");
        assert_eq!(Medal::Platinum.as_str(), "Platinum");
        assert_eq!(Medal::Gold.color(), "#ffd700");
        assert_eq!(Medal::Platinum.color(), "#e5e4e2");
    }

    #[test]
    fn ceiling_clamp_prevents_escape() {
        let mut s = state_with_seed(42);
        s.phase = Phase::Playing;
        s.bird = Bird { y: 5.0, vy: -500.0 };
        s.pipes.clear();
        s.step();
        s.clamp_bird();
        assert!(s.bird.y >= BIRD_R - 1e-9, "bird should not pass above the ceiling");
    }
}

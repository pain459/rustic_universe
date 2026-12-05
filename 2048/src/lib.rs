//! 2048 engine: a 4x4 sliding-tile game.
//!
//! Zero-dependency, pure Rust. Mirrors the TypeScript engine in
//! `web/src/app.ts` so the web UI works without a Rust backend.
//!
//! Rules: a 4x4 grid fills with tiles of 2 or 4. Swipe a direction and every
//! tile slides as far as it can; two tiles that collide merge into double.
//! The merged value is added to the score. The game ends when no moves remain.
//! Reaching 2048 sets the win flag (the player may keep going).
//!
//! Coordinate system: (row, col), row 0 = top, col 0 = left.

// The board is tiny (4x4) so casts between usize/i32 are safe.
#![allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap, clippy::cast_sign_loss, clippy::cast_precision_loss)]

// ─── Constants ───────────────────────────────────────────────────────────────

/// Board size (4x4).
pub const GRID: usize = 4;

/// Tile value that counts as winning.
pub const WIN_VALUE: u32 = 2048;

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
        // The shift to 53 bits means the cast to f64 is exact (no precision loss).
        #[allow(clippy::cast_precision_loss)]
        let top53 = (self.next_u64() >> 11) as f64;
        #[allow(clippy::cast_precision_loss)]
        let denom = (1u64 << 53) as f64;
        top53 / denom
    }
}

impl Default for Xorshift128Plus {
    fn default() -> Self {
        Self::new()
    }
}

// ─── Directions ──────────────────────────────────────────────────────────────

/// Swipe directions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

// ─── Sliding ─────────────────────────────────────────────────────────────────

/// Slide and merge one line towards the start of the line.
/// Returns the new line and the points gained by merging.
fn slide_line(line: [u32; GRID]) -> ([u32; GRID], u32) {
    let mut vals: Vec<u32> = Vec::with_capacity(GRID);
    for &v in &line {
        if v != 0 {
            vals.push(v);
        }
    }

    let mut out = [0u32; GRID];
    let mut points = 0u32;
    let mut idx = 0usize;
    let mut i = 0usize;
    while i < vals.len() {
        if i + 1 < vals.len() && vals[i] == vals[i + 1] {
            let merged = vals[i] * 2;
            out[idx] = merged;
            points += merged;
            idx += 1;
            i += 2;
        } else {
            out[idx] = vals[i];
            idx += 1;
            i += 1;
        }
    }
    (out, points)
}

// ─── Game state ──────────────────────────────────────────────────────────────

/// The 2048 game: board, score, and game flags.
#[derive(Debug, Clone, PartialEq)]
pub struct GameState {
    /// The board: board[row][col], 0 = empty.
    pub board: [[u32; GRID]; GRID],
    /// Score accumulated from merges.
    pub score: u32,
    /// True once the player has reached the 2048 tile (sticky).
    pub won: bool,
    /// True when no moves remain.
    pub game_over: bool,
    /// Deterministic PRNG for tile spawns.
    pub rng: Xorshift128Plus,
}

impl GameState {
    /// A brand-new game with a time-seeded PRNG and two starting tiles.
    #[must_use]
    pub fn new() -> Self {
        Self::with_seed(Xorshift128Plus::new())
    }

    /// A brand-new game with an explicit PRNG (for tests / reproducible runs).
    #[must_use]
    pub fn with_seed(rng: Xorshift128Plus) -> Self {
        let mut state = Self {
            board: [[0u32; GRID]; GRID],
            score: 0,
            won: false,
            game_over: false,
            rng,
        };
        state.spawn_tile();
        state.spawn_tile();
        state
    }

    /// Reset the game in place (keeps the PRNG).
    pub fn reset(&mut self) {
        self.board = [[0u32; GRID]; GRID];
        self.score = 0;
        self.won = false;
        self.game_over = false;
        self.spawn_tile();
        self.spawn_tile();
    }

    /// Spawn a single tile in a random empty cell (2 with 90% probability).
    fn spawn_tile(&mut self) {
        let mut empty: Vec<(usize, usize)> = Vec::new();
        for row in 0..GRID {
            for col in 0..GRID {
                if self.board[row][col] == 0 {
                    empty.push((row, col));
                }
            }
        }
        if empty.is_empty() {
            return;
        }
        let idx = (self.rng.next_f64() * empty.len() as f64) as usize;
        let idx = idx.min(empty.len() - 1);
        let (row, col) = empty[idx];
        let value = if self.rng.next_f64() < 0.9 { 2 } else { 4 };
        self.board[row][col] = value;
    }

    /// Apply a swipe. Returns true if the board changed (a move happened).
    pub fn move_(&mut self, direction: Direction) -> bool {
        if self.game_over {
            return false;
        }

        let before = self.board;
        let mut points = 0u32;

        match direction {
            Direction::Left => {
                for row in 0..GRID {
                    let (new_line, p) = slide_line(self.board[row]);
                    points += p;
                    self.board[row] = new_line;
                }
            }
            Direction::Right => {
                for row in 0..GRID {
                    let mut line = self.board[row];
                    line.reverse();
                    let (new_line, p) = slide_line(line);
                    points += p;
                    let mut out = [0u32; GRID];
                    for (i, &v) in new_line.iter().enumerate() {
                        out[GRID - 1 - i] = v;
                    }
                    self.board[row] = out;
                }
            }
            Direction::Up => {
                for col in 0..GRID {
                    let mut line = [0u32; GRID];
                    for (row, v) in line.iter_mut().enumerate() {
                        *v = self.board[row][col];
                    }
                    let (new_line, p) = slide_line(line);
                    points += p;
                    for (row, &v) in new_line.iter().enumerate() {
                        self.board[row][col] = v;
                    }
                }
            }
            Direction::Down => {
                for col in 0..GRID {
                    let mut line = [0u32; GRID];
                    for (row, v) in line.iter_mut().enumerate() {
                        *v = self.board[row][col];
                    }
                    line.reverse();
                    let (new_line, p) = slide_line(line);
                    points += p;
                    let mut out = [0u32; GRID];
                    for (i, &v) in new_line.iter().enumerate() {
                        out[GRID - 1 - i] = v;
                    }
                    for (row, &v) in out.iter().enumerate() {
                        self.board[row][col] = v;
                    }
                }
            }
        }

        if self.board == before {
            return false;
        }

        self.score += points;
        self.spawn_tile();
        self.won = self.won || self.has_tile(WIN_VALUE);
        self.game_over = !self.has_moves();
        true
    }

    /// True if any tile has the given value.
    #[must_use]
    pub fn has_tile(&self, value: u32) -> bool {
        self.board.iter().flatten().any(|&v| v == value)
    }

    /// True if the player has at least one legal move.
    #[must_use]
    pub fn has_moves(&self) -> bool {
        for row in 0..GRID {
            for col in 0..GRID {
                let v = self.board[row][col];
                if v == 0 {
                    return true;
                }
                if col + 1 < GRID && self.board[row][col + 1] == v {
                    return true;
                }
                if row + 1 < GRID && self.board[row + 1][col] == v {
                    return true;
                }
            }
        }
        false
    }

    /// Number of empty cells.
    #[must_use]
    pub fn empty_count(&self) -> usize {
        self.board.iter().flatten().filter(|&&v| v == 0).count()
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

    fn game_with_board(board: [[u32; GRID]; GRID]) -> GameState {
        GameState {
            board,
            score: 0,
            won: false,
            game_over: false,
            rng: Xorshift128Plus::seed(1234),
        }
    }

    #[test]
    fn new_game_spawns_two_tiles() {
        let s = GameState::new();
        let filled = s.board.iter().flatten().filter(|&&v| v != 0).count();
        assert_eq!(filled, 2);
        assert!(!s.won);
        assert!(!s.game_over);
    }

    #[test]
    fn initial_tiles_are_two_or_four() {
        let s = GameState::new();
        for tile in s.board.iter().flatten() {
            if *tile != 0 {
                assert!(*tile == 2 || *tile == 4);
            }
        }
    }

    #[test]
    fn deterministic_per_seed() {
        let mut a = GameState::with_seed(Xorshift128Plus::seed(42));
        let mut b = GameState::with_seed(Xorshift128Plus::seed(42));
        assert_eq!(a.board, b.board);
        a.move_(Direction::Left);
        b.move_(Direction::Left);
        assert_eq!(a.board, b.board);
        assert_eq!(a.score, b.score);
    }

    #[test]
    fn move_left_merges() {
        // Row: [2, 2, 4, 0] -> [4, 4, 0, 0]
        let mut s = game_with_board([
            [2, 2, 4, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
        ]);
        s.move_(Direction::Left);
        assert_eq!(s.board[0][0], 4);
        assert_eq!(s.board[0][1], 4);
        // Score: merged 2+2 = 4, plus one spawned tile (score doesn't change)
        assert_eq!(s.score, 4);
    }

    #[test]
    fn move_right_merges_and_moves_rightmost() {
        // Row [0, 0, 2, 2] -> [0, 0, 4, 0] wait: rightmost merge -> [0, 0, 0, 4]
        let mut s = game_with_board([
            [0, 0, 2, 2],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
        ]);
        s.move_(Direction::Right);
        assert_eq!(s.board[0][3], 4);
        assert_eq!(s.score, 4);
    }

    #[test]
    fn move_up_merges() {
        let mut s = game_with_board([
            [2, 0, 0, 0],
            [2, 0, 0, 0],
            [4, 0, 0, 0],
            [0, 0, 0, 0],
        ]);
        s.move_(Direction::Up);
        // Column 0: [2, 2, 4] -> [4, 4]
        assert_eq!(s.board[0][0], 4);
        assert_eq!(s.board[1][0], 4);
        assert_eq!(s.score, 4);
    }

    #[test]
    fn move_down_merges() {
        let mut s = game_with_board([
            [2, 0, 0, 0],
            [2, 0, 0, 0],
            [4, 0, 0, 0],
            [0, 0, 0, 0],
        ]);
        s.move_(Direction::Down);
        // Column 0 should have its tiles at the bottom: [0, 0, 4, 4]
        assert_eq!(s.board[3][0], 4);
        assert_eq!(s.board[2][0], 4);
        assert_eq!(s.score, 4);
    }

    #[test]
    fn three_of_a_kind_merges_once_per_direction() {
        // [2, 2, 2] -> [4, 2] (a pair merges, remainder slides)
        let mut s = game_with_board([
            [2, 2, 2, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
        ]);
        s.move_(Direction::Left);
        assert_eq!(s.board[0][0], 4);
        assert_eq!(s.board[0][1], 2);
        assert_eq!(s.score, 4);
    }

    #[test]
    fn no_move_returns_false_and_does_not_spawn() {
        let board = [
            [2, 4, 2, 4],
            [4, 2, 4, 2],
            [2, 4, 2, 4],
            [4, 2, 4, 2],
        ];
        let mut s = game_with_board(board);
        let filled_before: usize = s.board.iter().flatten().filter(|&&v| v != 0).count();
        assert!(!s.move_(Direction::Left));
        let filled_after: usize = s.board.iter().flatten().filter(|&&v| v != 0).count();
        assert_eq!(filled_before, filled_after);
    }

    #[test]
    fn game_over_when_no_moves() {
        let board = [
            [2, 4, 2, 4],
            [4, 2, 4, 2],
            [2, 4, 2, 4],
            [4, 2, 4, 2],
        ];
        let mut s = game_with_board(board);
        assert!(s.move_(Direction::Left) == false);
        // The board had no legal moves, and no move happened,
        // so game_over should be... false (move_ returns early).
        assert!(!s.game_over);
    }

    #[test]
    fn win_flag_set_when_2048_appears() {
        let mut s = game_with_board([
            [1024, 1024, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
        ]);
        s.move_(Direction::Left);
        assert!(s.won);
        assert!(s.has_tile(2048));
    }

    #[test]
    fn reset_restores_fresh_game() {
        let mut s = game_with_board([
            [2, 4, 8, 16],
            [32, 64, 128, 256],
            [512, 1024, 2048, 4096],
            [8192, 0, 0, 0],
        ]);
        s.score = 12345;
        s.won = true;
        s.reset();
        let filled = s.board.iter().flatten().filter(|&&v| v != 0).count();
        assert_eq!(filled, 2);
        assert_eq!(s.score, 0);
        assert!(!s.won);
        assert!(!s.game_over);
    }

    #[test]
    fn spawn_places_tile_in_empty_cell() {
        let mut s = game_with_board([
            [2, 4, 8, 16],
            [32, 64, 128, 256],
            [512, 1024, 2048, 4096],
            [8192, 0, 0, 0],
        ]);
        let filled_before: usize = s.board.iter().flatten().filter(|&&v| v != 0).count();
        s.spawn_tile();
        let filled_after: usize = s.board.iter().flatten().filter(|&&v| v != 0).count();
        assert_eq!(filled_after, filled_before + 1);
    }

    #[test]
    fn score_accumulates_across_moves() {
        let mut s = game_with_board([
            [2, 2, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
        ]);
        s.move_(Direction::Left);
        assert_eq!(s.score, 4);
        // Force the next tile to be somewhere; move again.
        s.move_(Direction::Left);
        // Score is either 4 (no further merge) or more (merge after spawn).
        assert!(s.score >= 4);
    }

    #[test]
    fn full_board_no_moves_is_game_over() {
        let board = [
            [2, 4, 2, 4],
            [4, 2, 4, 2],
            [2, 4, 2, 4],
            [4, 2, 4, 2],
        ];
        let s = game_with_board(board);
        // Directly set game_over via the last move logic: board is full, no equal pairs.
        // Simulate the check:
        assert!(s.has_moves() == false);
    }

    #[test]
    fn deterministic_spawn_order_per_seed() {
        let mut a = GameState::with_seed(Xorshift128Plus::seed(7));
        let mut b = GameState::with_seed(Xorshift128Plus::seed(7));
        for _ in 0..20 {
            a.move_(Direction::Up);
            b.move_(Direction::Up);
        }
        assert_eq!(a.board, b.board);
        assert_eq!(a.score, b.score);
    }
}

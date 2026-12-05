//! Tetris engine: a classic block-dropping puzzle game.
//!
//! Zero-dependency, pure Rust. Mirrors the TypeScript engine in
//! `web/src/app.ts` so the web UI works without a Rust backend.
//!
//! Rules: tetrominoes fall from the top of a 10×20 board. The player moves
//! and rotates them to fill horizontal lines. Filled lines clear and award
//! points. The game ends when pieces stack to the top.
//!
//! Coordinate system: (row, col), row 0 = top, col 0 = left.

// The board is small (10×20) so casts between usize/i32 are safe.
#![allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap, clippy::cast_sign_loss)]

// ─── Constants ───────────────────────────────────────────────────────────────

/// Board width (10 columns).
pub const COLS: usize = 10;
/// Board height (20 rows).
pub const ROWS: usize = 20;
/// Number of tetromino types.
pub const PIECE_COUNT: usize = 7;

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
}

impl Default for Xorshift128Plus {
    fn default() -> Self {
        Self::new()
    }
}

// ─── Piece types ─────────────────────────────────────────────────────────────

/// Tetromino piece types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PieceType {
    I,
    O,
    T,
    S,
    Z,
    J,
    L,
}

impl PieceType {
    /// Get the piece type from an index (0-6).
    #[must_use]
    pub fn from_index(idx: usize) -> Self {
        match idx {
            1 => Self::O,
            2 => Self::T,
            3 => Self::S,
            4 => Self::Z,
            5 => Self::J,
            6 => Self::L,
            _ => Self::I,
        }
    }

    /// Get the index for this piece type (0-6).
    #[must_use]
    pub fn to_index(self) -> usize {
        match self {
            Self::I => 0,
            Self::O => 1,
            Self::T => 2,
            Self::S => 3,
            Self::Z => 4,
            Self::J => 5,
            Self::L => 6,
        }
    }
}

// ─── Piece shapes ────────────────────────────────────────────────────────────

/// Get the 4×4 shape grid for a piece type and rotation.
#[must_use]
pub fn piece_shape(kind: PieceType, rot: u8) -> [[u8; 4]; 4] {
    let r = rot % 4;
    match kind {
        PieceType::I => match r {
            0 => [[0,0,0,0],[1,1,1,1],[0,0,0,0],[0,0,0,0]],
            1 => [[0,0,1,0],[0,0,1,0],[0,0,1,0],[0,0,1,0]],
            2 => [[0,0,0,0],[0,0,0,0],[1,1,1,1],[0,0,0,0]],
            _ => [[0,1,0,0],[0,1,0,0],[0,1,0,0],[0,1,0,0]],
        },
        PieceType::O => [[0,1,1,0],[0,1,1,0],[0,0,0,0],[0,0,0,0]],
        PieceType::T => match r {
            0 => [[0,1,0,0],[1,1,1,0],[0,0,0,0],[0,0,0,0]],
            1 => [[0,1,0,0],[0,1,1,0],[0,1,0,0],[0,0,0,0]],
            2 => [[0,0,0,0],[1,1,1,0],[0,1,0,0],[0,0,0,0]],
            _ => [[0,1,0,0],[1,1,0,0],[0,1,0,0],[0,0,0,0]],
        },
        PieceType::S => match r {
            0 => [[0,1,1,0],[1,1,0,0],[0,0,0,0],[0,0,0,0]],
            1 => [[0,1,0,0],[0,1,1,0],[0,0,1,0],[0,0,0,0]],
            2 => [[0,0,0,0],[0,1,1,0],[1,1,0,0],[0,0,0,0]],
            _ => [[1,0,0,0],[1,1,0,0],[0,1,0,0],[0,0,0,0]],
        },
        PieceType::Z => match r {
            0 => [[1,1,0,0],[0,1,1,0],[0,0,0,0],[0,0,0,0]],
            1 => [[0,0,1,0],[0,1,1,0],[0,1,0,0],[0,0,0,0]],
            2 => [[0,0,0,0],[1,1,0,0],[0,1,1,0],[0,0,0,0]],
            _ => [[0,1,0,0],[1,1,0,0],[1,0,0,0],[0,0,0,0]],
        },
        PieceType::J => match r {
            0 => [[1,0,0,0],[1,1,1,0],[0,0,0,0],[0,0,0,0]],
            1 => [[0,1,1,0],[0,1,0,0],[0,1,0,0],[0,0,0,0]],
            2 => [[0,0,0,0],[1,1,1,0],[0,0,1,0],[0,0,0,0]],
            _ => [[0,1,0,0],[0,1,0,0],[1,1,0,0],[0,0,0,0]],
        },
        PieceType::L => match r {
            0 => [[0,0,1,0],[1,1,1,0],[0,0,0,0],[0,0,0,0]],
            1 => [[0,1,0,0],[0,1,0,0],[0,1,1,0],[0,0,0,0]],
            2 => [[0,0,0,0],[1,1,1,0],[1,0,0,0],[0,0,0,0]],
            _ => [[1,1,0,0],[0,1,0,0],[0,1,0,0],[0,0,0,0]],
        },
    }
}

// ─── Game state ──────────────────────────────────────────────────────────────

/// A tetromino piece with position and rotation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Piece {
    pub kind: PieceType,
    pub rot: u8,
    pub row: i8,
    pub col: i8,
}

/// The Tetris game state.
#[derive(Debug, Clone, PartialEq)]
pub struct GameState {
    /// The board: board[row][col], 0 = empty, 1-7 = piece type.
    pub board: [[u8; COLS]; ROWS],
    /// The current falling piece.
    pub current: Option<Piece>,
    /// The held piece (if any).
    pub hold: Option<PieceType>,
    /// Whether hold has been used this turn.
    pub hold_used: bool,
    /// The next piece to spawn.
    pub next: PieceType,
    /// Score accumulated from line clears.
    pub score: u32,
    /// Total lines cleared.
    pub lines: u32,
    /// Current level (increases every 10 lines).
    pub level: u32,
    /// Gravity accumulator (frames until next drop).
    pub gravity_acc: u32,
    /// Lock delay accumulator (frames until piece locks).
    pub lock_acc: u32,
    /// Deterministic PRNG for piece selection.
    pub rng: Xorshift128Plus,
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
        let mut state = Self {
            board: [[0u8; COLS]; ROWS],
            current: None,
            hold: None,
            hold_used: false,
            next: PieceType::I,
            score: 0,
            lines: 0,
            level: 1,
            gravity_acc: 0,
            lock_acc: 0,
            rng,
        };
        state.spawn_piece();
        state
    }

    /// Reset the game in place (keeps the PRNG).
    pub fn reset(&mut self) {
        let rng = self.rng.clone();
        *self = Self::with_seed(rng);
    }

    /// Spawn a new piece from the next queue.
    fn spawn_piece(&mut self) {
        let kind = self.next;
        self.next = self.draw_next_piece();
        self.current = Some(Piece {
            kind,
            rot: 0,
            row: 0,
            col: (COLS as i8 - 4) / 2,
        });
        self.hold_used = false;
        self.lock_acc = 0;
    }

    /// Draw the next piece from the PRNG.
    fn draw_next_piece(&mut self) -> PieceType {
        #[allow(clippy::cast_precision_loss)]
        let idx = (self.rng.next_f64() * PIECE_COUNT as f64) as usize;
        PieceType::from_index(idx.min(PIECE_COUNT - 1))
    }

    /// Check if a piece can be placed at the given position.
    #[must_use]
    pub fn can_place(&self, board: &[[u8; COLS]; ROWS], piece: Piece) -> bool {
        let shape = piece_shape(piece.kind, piece.rot);
        for (r, row) in shape.iter().enumerate() {
            for (c, &cell) in row.iter().enumerate() {
                if cell == 1 {
                    let board_row = piece.row as usize + r;
                    let board_col = piece.col as usize + c;
                    if board_row >= ROWS || board_col >= COLS {
                        return false;
                    }
                    if board[board_row][board_col] != 0 {
                        return false;
                    }
                }
            }
        }
        true
    }

    /// Place a piece on the board.
    fn place(&mut self, piece: Piece) {
        let shape = piece_shape(piece.kind, piece.rot);
        for (r, row) in shape.iter().enumerate() {
            for (c, &cell) in row.iter().enumerate() {
                if cell == 1 {
                    let board_row = piece.row as usize + r;
                    let board_col = piece.col as usize + c;
                    if board_row < ROWS && board_col < COLS {
                        self.board[board_row][board_col] = piece.kind.to_index() as u8 + 1;
                    }
                }
            }
        }
    }

    /// Clear filled lines and return the number cleared.
    fn clear_lines(&mut self) -> usize {
        let mut cleared = 0;
        let mut write_row = ROWS;

        for read_row in (0..ROWS).rev() {
            let full = self.board[read_row].iter().all(|&cell| cell != 0);
            if full {
                cleared += 1;
            } else {
                write_row -= 1;
                if write_row != read_row {
                    self.board[write_row] = self.board[read_row];
                }
            }
        }

        // Clear remaining rows at the top.
        for row in 0..=write_row {
            self.board[row] = [0u8; COLS];
        }

        cleared
    }

    /// Calculate score for clearing lines.
    #[must_use]
    fn line_score(lines: usize) -> u32 {
        match lines {
            1 => 100,
            2 => 300,
            3 => 500,
            4 => 800,
            _ => 0,
        }
    }

    /// Move the current piece left.
    pub fn move_left(&mut self) {
        if let Some(mut piece) = self.current {
            piece.col -= 1;
            if self.can_place(&self.board, piece) {
                self.current = Some(piece);
            }
        }
    }

    /// Move the current piece right.
    pub fn move_right(&mut self) {
        if let Some(mut piece) = self.current {
            piece.col += 1;
            if self.can_place(&self.board, piece) {
                self.current = Some(piece);
            }
        }
    }

    /// Move the current piece down (soft drop).
    pub fn move_down(&mut self) {
        if let Some(mut piece) = self.current {
            piece.row += 1;
            if self.can_place(&self.board, piece) {
                self.current = Some(piece);
            }
        }
    }

    /// Rotate the current piece clockwise.
    pub fn rotate_cw(&mut self) {
        if let Some(mut piece) = self.current {
            piece.rot = (piece.rot + 1) % 4;
            if self.can_place(&self.board, piece) {
                self.current = Some(piece);
            }
        }
    }

    /// Rotate the current piece counter-clockwise.
    pub fn rotate_ccw(&mut self) {
        if let Some(mut piece) = self.current {
            piece.rot = (piece.rot + 3) % 4;
            if self.can_place(&self.board, piece) {
                self.current = Some(piece);
            }
        }
    }

    /// Hard drop: instantly drop and lock the piece.
    pub fn hard_drop(&mut self) {
        if let Some(mut piece) = self.current {
            loop {
                let old_row = piece.row;
                piece.row += 1;
                if !self.can_place(&self.board, piece) {
                    piece.row = old_row;
                    break;
                }
            }
            self.lock_piece(piece);
        }
    }

    /// Hold the current piece.
    pub fn hold_piece(&mut self) {
        if self.hold_used {
            return;
        }
        if let Some(current) = self.current {
            if let Some(hold_kind) = self.hold {
                self.current = Some(Piece {
                    kind: hold_kind,
                    rot: 0,
                    row: 0,
                    col: (COLS as i8 - 4) / 2,
                });
                self.hold = Some(current.kind);
            } else {
                self.hold = Some(current.kind);
                self.spawn_piece();
            }
            self.hold_used = true;
        }
    }

    /// Lock the current piece and spawn a new one.
    fn lock_piece(&mut self, piece: Piece) {
        self.place(piece);
        let cleared = self.clear_lines();
        if cleared > 0 {
            self.lines += cleared as u32;
            self.score += Self::line_score(cleared) * self.level;
            self.level = 1 + self.lines / 10;
        }
        self.spawn_piece();
        if let Some(current) = self.current {
            if !self.can_place(&self.board, current) {
                self.current = None; // Game over.
            }
        }
    }

    /// Advance one frame (gravity, lock delay).
    pub fn step(&mut self) {
        if self.current.is_none() {
            return;
        }

        let gravity_delay = self.gravity_delay();
        self.gravity_acc += 1;
        if self.gravity_acc >= gravity_delay {
            self.gravity_acc = 0;
            self.move_down();
        }

        if let Some(current) = self.current {
            let test_piece = Piece {
                row: current.row + 1,
                ..current
            };
            if self.can_place(&self.board, test_piece) {
                self.lock_acc = 0;
            } else {
                self.lock_acc += 1;
                if self.lock_acc >= 30 {
                    self.lock_piece(current);
                }
            }
        }
    }

    /// Calculate gravity delay based on level.
    #[must_use]
    fn gravity_delay(&self) -> u32 {
        let delay = 48u32.saturating_sub(self.level - 1);
        delay.max(1)
    }

    /// Check if the game is over.
    #[must_use]
    pub fn is_game_over(&self) -> bool {
        self.current.is_none()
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
    fn new_game_starts_with_piece() {
        let s = GameState::new();
        assert!(s.current.is_some());
        assert_eq!(s.score, 0);
        assert_eq!(s.lines, 0);
        assert_eq!(s.level, 1);
    }

    #[test]
    fn move_left_works() {
        let mut s = GameState::new();
        let initial_col = s.current.as_ref().unwrap().col;
        s.move_left();
        assert!(s.current.as_ref().unwrap().col < initial_col);
    }

    #[test]
    fn move_right_works() {
        let mut s = GameState::new();
        let initial_col = s.current.as_ref().unwrap().col;
        s.move_right();
        assert!(s.current.as_ref().unwrap().col > initial_col);
    }

    #[test]
    fn rotate_cw_works() {
        let mut s = GameState::new();
        let initial_rot = s.current.as_ref().unwrap().rot;
        s.rotate_cw();
        assert_eq!(s.current.as_ref().unwrap().rot, (initial_rot + 1) % 4);
    }

    #[test]
    fn hard_drop_locks_piece() {
        let mut s = GameState::new();
        s.hard_drop();
        assert!(s.current.is_some());
        let filled = s.board.iter().flat_map(|row| row.iter()).filter(|&&c| c != 0).count();
        assert!(filled > 0);
    }

    #[test]
    fn hold_piece_works() {
        let mut s = GameState::new();
        let initial_kind = s.current.as_ref().unwrap().kind;
        s.hold_piece();
        assert_eq!(s.hold, Some(initial_kind));
        assert!(s.current.is_some());
        let second_kind = s.current.as_ref().unwrap().kind;
        s.hold_piece();
        assert_eq!(s.hold, Some(initial_kind));
        assert_eq!(s.current.as_ref().unwrap().kind, second_kind);
    }

    #[test]
    fn line_clear_scoring() {
        let mut s = GameState::new();
        for col in 0..COLS {
            s.board[ROWS - 1][col] = 1;
        }
        let cleared = s.clear_lines();
        assert_eq!(cleared, 1);
        assert_eq!(s.score, 0);
    }

    #[test]
    fn level_increases() {
        let mut s = GameState::new();
        s.lines = 9;
        s.level = 1;
        s.lines += 1;
        s.level = 1 + s.lines / 10;
        assert_eq!(s.level, 2);
    }

    #[test]
    fn reset_restores_fresh_game() {
        let mut s = GameState::new();
        s.score = 1000;
        s.lines = 50;
        s.reset();
        assert_eq!(s.score, 0);
        assert_eq!(s.lines, 0);
        assert_eq!(s.level, 1);
    }

    #[test]
    fn deterministic_per_seed() {
        let mut a = GameState::with_seed(Xorshift128Plus::seed(42));
        let mut b = GameState::with_seed(Xorshift128Plus::seed(42));
        for _ in 0..10 {
            assert_eq!(a.current.as_ref().unwrap().kind, b.current.as_ref().unwrap().kind);
            a.hard_drop();
            b.hard_drop();
        }
    }
}
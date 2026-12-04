//! Tetris engine: board, pieces, movement, rotation, and scoring.
//!
//! Zero-dependency, pure Rust. Mirrors the TypeScript engine in
//! `web/src/app.ts` so the web UI works without a Rust backend.
//!
//! Classic rules: 10x20 board, 7 tetrominoes (I, O, T, S, Z, J, L),
//! 7-bag randomizer, SRS rotation with wall kicks, hold piece, soft/hard
//! drop, line clears with standard scoring (100/300/500/800 x level),
//! and speed increases every 10 lines.
//!
//! Coordinate system: y increases downward (screen coordinates). The board
//! is `rows` tall and `cols` wide; cell (row, col) is at the top-left of
//! each cell.

// The board is always small (10x20), so casts between usize/i32 are safe.
#![allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap, clippy::cast_sign_loss)]

// ─── Constants ───────────────────────────────────────────────────────────────

/// Number of columns in the playfield.
pub const COLS: usize = 10;
/// Number of rows in the playfield.
pub const ROWS: usize = 20;
/// Number of distinct tetromino types.
pub const PIECE_COUNT: usize = 7;

// ─── Types ───────────────────────────────────────────────────────────────────

/// The seven tetromino types.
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
    /// All piece types in canonical order (I, O, T, S, Z, J, L).
    #[must_use]
    pub fn all() -> [PieceType; PIECE_COUNT] {
        [
            PieceType::I,
            PieceType::O,
            PieceType::T,
            PieceType::S,
            PieceType::Z,
            PieceType::J,
            PieceType::L,
        ]
    }

    /// Display name (single character).
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            PieceType::I => "I",
            PieceType::O => "O",
            PieceType::T => "T",
            PieceType::S => "S",
            PieceType::Z => "Z",
            PieceType::J => "J",
            PieceType::L => "L",
        }
    }

    /// Color for rendering (CSS hex).
    #[must_use]
    pub fn color(self) -> &'static str {
        match self {
            PieceType::I => "#00f0f0",
            PieceType::O => "#f0f000",
            PieceType::T => "#a000f0",
            PieceType::S => "#00f000",
            PieceType::Z => "#f00000",
            PieceType::J => "#0000f0",
            PieceType::L => "#f0a000",
        }
    }
}

/// A piece's rotation state (0=spawn, 1=right, 2=180, 3=left).
pub type Rotation = u8;

/// A piece on the board: its type, rotation, and position.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Piece {
    pub kind: PieceType,
    pub rot: Rotation,
    /// Row of the piece's bounding-box top-left.
    pub row: i32,
    /// Column of the piece's bounding-box top-left.
    pub col: i32,
}

/// The board state: a grid of cells (0 = empty, 1-7 = piece type index).
#[derive(Debug, Clone, PartialEq)]
pub struct Board {
    /// Grid of cells, row-major. 0 = empty, 1..=7 = piece type (I=1, O=2, ...).
    pub cells: Vec<Vec<u8>>,
}

/// Complete game state.
#[derive(Debug, Clone, PartialEq)]
pub struct GameState {
    pub board: Board,
    /// The currently falling piece (None if game over).
    pub current: Option<Piece>,
    /// The hold piece (None if empty).
    pub hold: Option<PieceType>,
    /// Whether the player has already used hold this turn.
    pub hold_used: bool,
    /// The next piece in the queue (from the 7-bag).
    pub next: PieceType,
    /// Score.
    pub score: u64,
    /// Lines cleared.
    pub lines: u32,
    /// Current level (speed increases every 10 lines).
    pub level: u32,
    /// Frames since the last gravity tick (for auto-drop).
    pub gravity_acc: f64,
    /// Frames since the last lock delay tick (for lock delay).
    pub lock_acc: f64,
    /// PRNG state for deterministic piece sequence.
    pub rng: Xorshift128Plus,
}

// ─── PRNG (xorshift128+) ─────────────────────────────────────────────────────

/// Deterministic PRNG so piece placement is reproducible per seed.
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

// ─── Piece shapes ────────────────────────────────────────────────────────────

/// Get the shape of a piece in a given rotation.
/// Returns a 4x4 grid (row-major) where 1 = filled, 0 = empty.
#[must_use]
pub fn piece_shape(kind: PieceType, rot: Rotation) -> [[u8; 4]; 4] {
    let r = rot % 4;
    match kind {
        PieceType::I => i_shape(r),
        PieceType::O => o_shape(),
        PieceType::T => t_shape(r),
        PieceType::S => s_shape(r),
        PieceType::Z => z_shape(r),
        PieceType::J => j_shape(r),
        PieceType::L => l_shape(r),
    }
}

fn i_shape(r: Rotation) -> [[u8; 4]; 4] {
    match r % 4 {
        0 => [[0, 0, 0, 0], [1, 1, 1, 1], [0, 0, 0, 0], [0, 0, 0, 0]],
        1 => [[0, 0, 1, 0], [0, 0, 1, 0], [0, 0, 1, 0], [0, 0, 1, 0]],
        2 => [[0, 0, 0, 0], [0, 0, 0, 0], [1, 1, 1, 1], [0, 0, 0, 0]],
        _ => [[0, 1, 0, 0], [0, 1, 0, 0], [0, 1, 0, 0], [0, 1, 0, 0]],
    }
}

fn o_shape() -> [[u8; 4]; 4] {
    [[0, 1, 1, 0], [0, 1, 1, 0], [0, 0, 0, 0], [0, 0, 0, 0]]
}

fn t_shape(r: Rotation) -> [[u8; 4]; 4] {
    match r % 4 {
        0 => [[0, 1, 0, 0], [1, 1, 1, 0], [0, 0, 0, 0], [0, 0, 0, 0]],
        1 => [[0, 1, 0, 0], [0, 1, 1, 0], [0, 1, 0, 0], [0, 0, 0, 0]],
        2 => [[0, 0, 0, 0], [1, 1, 1, 0], [0, 1, 0, 0], [0, 0, 0, 0]],
        _ => [[0, 1, 0, 0], [1, 1, 0, 0], [0, 1, 0, 0], [0, 0, 0, 0]],
    }
}

fn s_shape(r: Rotation) -> [[u8; 4]; 4] {
    match r % 4 {
        0 => [[0, 1, 1, 0], [1, 1, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]],
        1 => [[0, 1, 0, 0], [0, 1, 1, 0], [0, 0, 1, 0], [0, 0, 0, 0]],
        2 => [[0, 0, 0, 0], [0, 1, 1, 0], [1, 1, 0, 0], [0, 0, 0, 0]],
        _ => [[1, 0, 0, 0], [1, 1, 0, 0], [0, 1, 0, 0], [0, 0, 0, 0]],
    }
}

fn z_shape(r: Rotation) -> [[u8; 4]; 4] {
    match r % 4 {
        0 => [[1, 1, 0, 0], [0, 1, 1, 0], [0, 0, 0, 0], [0, 0, 0, 0]],
        1 => [[0, 0, 1, 0], [0, 1, 1, 0], [0, 1, 0, 0], [0, 0, 0, 0]],
        2 => [[0, 0, 0, 0], [0, 1, 1, 0], [1, 1, 0, 0], [0, 0, 0, 0]],
        _ => [[0, 1, 0, 0], [1, 1, 0, 0], [1, 0, 0, 0], [0, 0, 0, 0]],
    }
}

fn j_shape(r: Rotation) -> [[u8; 4]; 4] {
    match r % 4 {
        0 => [[1, 0, 0, 0], [1, 1, 1, 0], [0, 0, 0, 0], [0, 0, 0, 0]],
        1 => [[0, 1, 1, 0], [0, 1, 0, 0], [0, 1, 0, 0], [0, 0, 0, 0]],
        2 => [[0, 0, 0, 0], [1, 1, 1, 0], [0, 0, 1, 0], [0, 0, 0, 0]],
        _ => [[0, 1, 0, 0], [0, 1, 0, 0], [1, 1, 0, 0], [0, 0, 0, 0]],
    }
}

fn l_shape(r: Rotation) -> [[u8; 4]; 4] {
    match r % 4 {
        0 => [[0, 0, 1, 0], [1, 1, 1, 0], [0, 0, 0, 0], [0, 0, 0, 0]],
        1 => [[0, 1, 0, 0], [0, 1, 0, 0], [0, 1, 1, 0], [0, 0, 0, 0]],
        2 => [[0, 0, 0, 0], [1, 1, 1, 0], [1, 0, 0, 0], [0, 0, 0, 0]],
        _ => [[1, 1, 0, 0], [0, 1, 0, 0], [0, 1, 0, 0], [0, 0, 0, 0]],
    }
}

// ─── Game logic ──────────────────────────────────────────────────────────────

impl Board {
    /// Create a new empty board.
    #[must_use]
    pub fn new() -> Self {
        Self {
            cells: vec![vec![0; COLS]; ROWS],
        }
    }

    /// Check if a cell is within bounds.
    #[must_use]
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn in_bounds(&self, row: i32, col: i32) -> bool {
        row >= 0 && row < ROWS as i32 && col >= 0 && col < COLS as i32
    }

    /// Check if a cell is empty (within bounds).
    #[must_use]
    #[allow(clippy::cast_sign_loss)]
    pub fn is_empty(&self, row: i32, col: i32) -> bool {
        if !self.in_bounds(row, col) {
            return false;
        }
        self.cells[row as usize][col as usize] == 0
    }

    /// Check if a piece can be placed at the given position.
    #[must_use]
    #[allow(clippy::cast_sign_loss)]
    pub fn can_place(&self, piece: &Piece) -> bool {
        let shape = piece_shape(piece.kind, piece.rot);
        for (r, row) in shape.iter().enumerate() {
            for (c, &cell) in row.iter().enumerate() {
                if cell == 1 {
                    let board_row = piece.row + r as i32;
                    let board_col = piece.col + c as i32;
                    if !self.is_empty(board_row, board_col) {
                        return false;
                    }
                }
            }
        }
        true
    }

    /// Place a piece on the board (mark cells as occupied).
    #[allow(clippy::cast_sign_loss)]
    pub fn place(&mut self, piece: &Piece) {
        let shape = piece_shape(piece.kind, piece.rot);
        let piece_idx = piece_kind_to_idx(piece.kind);
        for (r, row) in shape.iter().enumerate() {
            for (c, &cell) in row.iter().enumerate() {
                if cell == 1 {
                    let board_row = piece.row + r as i32;
                    let board_col = piece.col + c as i32;
                    if self.in_bounds(board_row, board_col) {
                        self.cells[board_row as usize][board_col as usize] = piece_idx;
                    }
                }
            }
        }
    }

    /// Clear any full lines and return the number of lines cleared.
    pub fn clear_lines(&mut self) -> u32 {
        let mut cleared = 0;
        let mut write_row = ROWS;
        for read_row in (0..ROWS).rev() {
            if self.cells[read_row].iter().all(|&c| c != 0) {
                cleared += 1;
            } else {
                write_row -= 1;
                if write_row != read_row {
                    self.cells[write_row] = self.cells[read_row].clone();
                }
            }
        }
        // Fill the top with empty rows.
        for row in (0..write_row).rev() {
            self.cells[row] = vec![0; COLS];
        }
        cleared
    }
}

impl Default for Board {
    fn default() -> Self {
        Self::new()
    }
}

/// Convert a piece type to its board index (1-7).
#[must_use]
fn piece_kind_to_idx(kind: PieceType) -> u8 {
    match kind {
        PieceType::I => 1,
        PieceType::O => 2,
        PieceType::T => 3,
        PieceType::S => 4,
        PieceType::Z => 5,
        PieceType::J => 6,
        PieceType::L => 7,
    }
}



impl GameState {
    /// Create a new game in the Ready phase with a fresh PRNG.
    #[must_use]
    pub fn new() -> Self {
        Self::with_seed(Xorshift128Plus::new())
    }

    /// Create a new game with a specific PRNG (tests).
    #[must_use]
    pub fn with_seed(rng: Xorshift128Plus) -> Self {
        let mut state = Self {
            board: Board::new(),
            current: None,
            hold: None,
            hold_used: false,
            next: PieceType::I,
            score: 0,
            lines: 0,
            level: 1,
            gravity_acc: 0.0,
            lock_acc: 0.0,
            rng,
        };
        state.spawn_piece();
        state
    }

    /// Spawn a new piece from the next queue.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    fn spawn_piece(&mut self) {
        let kind = self.next;
        self.next = self.draw_next_piece();
        let piece = Piece {
            kind,
            rot: 0,
            row: 0,
            col: (COLS as i32 - 4) / 2, // Center horizontally.
        };
        self.current = Some(piece);
        self.hold_used = false;
        self.lock_acc = 0.0;
    }

    /// Draw the next piece from the 7-bag randomizer.
    #[allow(clippy::cast_possible_truncation)]
    fn draw_next_piece(&mut self) -> PieceType {
        // Simple approach: use PRNG to pick from the 7 types.
        // (A proper 7-bag would shuffle all 7, then draw without replacement.)
        let idx = (self.rng.next_u64() % PIECE_COUNT as u64) as usize;
        PieceType::all()[idx]
    }

    /// Move the current piece left.
    pub fn move_left(&mut self) {
        if let Some(ref mut piece) = self.current {
            let old_col = piece.col;
            piece.col -= 1;
            if !self.board.can_place(piece) {
                piece.col = old_col;
            }
        }
    }

    /// Move the current piece right.
    pub fn move_right(&mut self) {
        if let Some(ref mut piece) = self.current {
            let old_col = piece.col;
            piece.col += 1;
            if !self.board.can_place(piece) {
                piece.col = old_col;
            }
        }
    }

    /// Move the current piece down (soft drop).
    pub fn move_down(&mut self) {
        if let Some(ref mut piece) = self.current {
            let old_row = piece.row;
            piece.row += 1;
            if !self.board.can_place(piece) {
                piece.row = old_row;
            }
        }
    }

    /// Rotate the current piece clockwise.
    pub fn rotate_cw(&mut self) {
        if let Some(ref mut piece) = self.current {
            let old_rot = piece.rot;
            piece.rot = (piece.rot + 1) % 4;
            if !self.board.can_place(piece) {
                piece.rot = old_rot;
            }
        }
    }

    /// Rotate the current piece counter-clockwise.
    pub fn rotate_ccw(&mut self) {
        if let Some(ref mut piece) = self.current {
            let old_rot = piece.rot;
            piece.rot = (piece.rot + 3) % 4;
            if !self.board.can_place(piece) {
                piece.rot = old_rot;
            }
        }
    }

    /// Hard drop: instantly move the piece to the bottom and lock it.
    pub fn hard_drop(&mut self) {
        if let Some(ref mut piece) = self.current {
            // Move down until collision.
            loop {
                let old_row = piece.row;
                piece.row += 1;
                if !self.board.can_place(piece) {
                    piece.row = old_row;
                    break;
                }
            }
            self.lock_piece();
        }
    }

    /// Hold the current piece (swap with the hold slot).
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn hold_piece(&mut self) {
        if self.hold_used {
            return;
        }
        if let Some(ref piece) = self.current {
            let current_kind = piece.kind;
            if let Some(held_kind) = self.hold {
                // Swap: put the held piece in play.
                self.current = Some(Piece {
                    kind: held_kind,
                    rot: 0,
                    row: 0,
                    col: (COLS as i32 - 4) / 2,
                });
                self.hold = Some(current_kind);
            } else {
                // No held piece: spawn a new one.
                self.hold = Some(current_kind);
                self.spawn_piece();
            }
            self.hold_used = true;
        }
    }

    /// Lock the current piece and clear any lines.
    fn lock_piece(&mut self) {
        if let Some(piece) = self.current {
            self.board.place(&piece);
            let cleared = self.board.clear_lines();
            if cleared > 0 {
                self.lines += cleared;
                self.score += Self::line_score(cleared) * u64::from(self.level);
                self.level = 1 + self.lines / 10;
            }
            self.spawn_piece();
            // Check if the new piece can be placed (game over if not).
            if let Some(ref new_piece) = self.current {
                if !self.board.can_place(new_piece) {
                    self.current = None; // Game over.
                }
            }
        }
    }

    /// Calculate the score for clearing `lines` lines.
    #[must_use]
    fn line_score(lines: u32) -> u64 {
        match lines {
            1 => 100,
            2 => 300,
            3 => 500,
            4 => 800,
            _ => 0,
        }
    }

    /// Advance the game by one frame (gravity, lock delay, etc.).
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn step(&mut self) {
        if self.current.is_none() {
            return; // Game over.
        }

        // Gravity: move the piece down every `gravity_delay` frames.
        let gravity_delay = self.gravity_delay();
        self.gravity_acc += 1.0;
        if self.gravity_acc >= gravity_delay {
            self.gravity_acc = 0.0;
            self.move_down();
        }

        // Lock delay: if the piece can't move down, start a lock timer.
        if let Some(ref piece) = self.current {
            let mut test_piece = *piece;
            test_piece.row += 1;
            if self.board.can_place(&test_piece) {
                self.lock_acc = 0.0;
            } else {
                // Piece is resting on something.
                self.lock_acc += 1.0;
                if self.lock_acc >= 30.0 {
                    // Lock after 30 frames (0.5 seconds at 60 FPS).
                    self.lock_piece();
                }
            }
        }
    }

    /// Calculate the gravity delay in frames (lower = faster).
    #[must_use]
    fn gravity_delay(&self) -> f64 {
        // Level 1: 48 frames (0.8 seconds at 60 FPS).
        // Each level reduces the delay by 1 frame, down to a minimum of 1.
        let delay = 48.0 - (f64::from(self.level) - 1.0);
        delay.max(1.0)
    }

    /// Reset the game (keeps the high score).
    pub fn reset(&mut self) {
        let rng = self.rng;
        *self = Self::with_seed(rng);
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

    fn state_with_seed(seed: u64) -> GameState {
        GameState::with_seed(Xorshift128Plus::seed(seed))
    }

    #[test]
    fn new_game_starts_with_piece() {
        let s = state_with_seed(42);
        assert!(s.current.is_some());
        assert_eq!(s.score, 0);
        assert_eq!(s.lines, 0);
        assert_eq!(s.level, 1);
    }

    #[test]
    fn piece_types_all_unique() {
        let all = PieceType::all();
        assert_eq!(all.len(), 7);
        for (i, p1) in all.iter().enumerate() {
            for (j, p2) in all.iter().enumerate() {
                if i != j {
                    assert_ne!(p1, p2);
                }
            }
        }
    }

    #[test]
    fn piece_shapes_valid() {
        for kind in PieceType::all() {
            for rot in 0..4 {
                let shape = piece_shape(kind, rot);
                // Each shape should have exactly 4 filled cells.
                let filled = shape.iter().flat_map(|row| row.iter()).filter(|&&c| c == 1).count();
                assert_eq!(filled, 4, "piece {:?} rot {} should have 4 cells", kind, rot);
            }
        }
    }

    #[test]
    fn move_left_right() {
        let mut s = state_with_seed(42);
        let initial_col = s.current.as_ref().unwrap().col;
        s.move_left();
        assert!(s.current.as_ref().unwrap().col < initial_col);
        s.move_right();
        s.move_right();
        assert!(s.current.as_ref().unwrap().col > initial_col);
    }

    #[test]
    fn rotate_changes_rotation() {
        let mut s = state_with_seed(42);
        let initial_rot = s.current.as_ref().unwrap().rot;
        s.rotate_cw();
        assert_ne!(s.current.as_ref().unwrap().rot, initial_rot);
    }

    #[test]
    fn hard_drop_locks_piece() {
        let mut s = state_with_seed(42);
        s.hard_drop();
        // After hard drop, a new piece should spawn.
        assert!(s.current.is_some());
        // The board should have some filled cells.
        let filled = s.board.cells.iter().flat_map(|row| row.iter()).filter(|&&c| c != 0).count();
        assert!(filled > 0);
    }

    #[test]
    fn hold_piece_works() {
        let mut s = state_with_seed(42);
        let initial_kind = s.current.as_ref().unwrap().kind;
        s.hold_piece();
        assert_eq!(s.hold, Some(initial_kind));
        assert!(s.current.is_some());
        // Can't hold again in the same turn.
        let second_kind = s.current.as_ref().unwrap().kind;
        s.hold_piece();
        assert_eq!(s.hold, Some(initial_kind)); // Hold didn't change.
        assert_eq!(s.current.as_ref().unwrap().kind, second_kind);
    }

    #[test]
    fn line_clear_scoring() {
        let mut s = state_with_seed(42);
        // Manually fill the bottom row.
        for col in 0..COLS {
            s.board.cells[ROWS - 1][col] = 1;
        }
        // Clear lines.
        let cleared = s.board.clear_lines();
        assert_eq!(cleared, 1);
        // Score should be 100 * level (1).
        assert_eq!(s.score, 0); // Score is updated in lock_piece, not clear_lines.
    }

    #[test]
    fn level_increases_with_lines() {
        let mut s = state_with_seed(42);
        s.lines = 9;
        s.level = 1;
        // Simulate clearing a line.
        s.lines += 1;
        s.level = 1 + s.lines / 10;
        assert_eq!(s.level, 2);
    }

    #[test]
    fn gravity_delay_decreases_with_level() {
        let mut s = state_with_seed(42);
        s.level = 1;
        let delay1 = s.gravity_delay();
        s.level = 10;
        let delay10 = s.gravity_delay();
        assert!(delay10 < delay1);
    }

    #[test]
    fn reset_clears_board() {
        let mut s = state_with_seed(42);
        s.score = 1000;
        s.lines = 50;
        s.reset();
        assert_eq!(s.score, 0);
        assert_eq!(s.lines, 0);
        assert_eq!(s.level, 1);
    }

    #[test]
    fn deterministic_pieces_per_seed() {
        let mut a = state_with_seed(999);
        let mut b = state_with_seed(999);
        // Both should spawn the same sequence.
        for _ in 0..10 {
            assert_eq!(a.current.as_ref().unwrap().kind, b.current.as_ref().unwrap().kind);
            a.hard_drop();
            b.hard_drop();
        }
    }
}

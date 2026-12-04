//! Sudoku engine: generation, solving, and validation.
//!
//! Zero-dependency, pure Rust. Mirrors the TypeScript engine in
//! `web/src/app.ts` so the web UI works without a Rust backend.
//!
//! Difficulty levels control how many clues are given:
//! - Easy:     40 clues
//! - Medium:   32 clues
//! - Hard:     26 clues
//! - Expert:   22 clues

use std::collections::HashSet;
use std::time::{SystemTime, UNIX_EPOCH};

// ─── Types ───────────────────────────────────────────────────────────────────

/// Difficulty level for puzzle generation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Difficulty {
    Easy,
    Medium,
    Hard,
    Expert,
}

impl Difficulty {
    /// Number of clues (given cells) for this difficulty.
    #[must_use]
    pub fn clue_count(self) -> usize {
        match self {
            Difficulty::Easy => 40,
            Difficulty::Medium => 32,
            Difficulty::Hard => 26,
            Difficulty::Expert => 22,
        }
    }

    /// Display name.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Difficulty::Easy => "Easy",
            Difficulty::Medium => "Medium",
            Difficulty::Hard => "Hard",
            Difficulty::Expert => "Expert",
        }
    }
}

/// A generated Sudoku puzzle with its solution.
#[derive(Debug, Clone)]
pub struct Puzzle {
    /// The puzzle grid (0 = empty cell).
    pub grid: [u8; 81],
    /// The complete solution grid.
    pub solution: [u8; 81],
    /// Difficulty level used for generation.
    pub difficulty: Difficulty,
}

/// Result of validating a completed grid.
#[derive(Debug, Clone)]
pub struct ValidationResult {
    /// Whether the grid is a valid, complete Sudoku solution.
    pub valid: bool,
    /// List of constraint violations (empty if valid).
    pub errors: Vec<String>,
}

// ─── PRNG (xorshift128+) ─────────────────────────────────────────────────────

struct Xorshift128Plus {
    s0: u64,
    s1: u64,
}

impl Xorshift128Plus {
    fn new() -> Self {
        #[allow(clippy::cast_possible_truncation)]
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos() as u64;
        let pid = u64::from(std::process::id());
        let mut s0 = now.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let mut s1 = pid
            .wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
            .wrapping_add(0x1602_1FF6_D267_10E1);
        if s0 == 0 {
            s0 = 0xDEAD_BEEF;
        }
        if s1 == 0 {
            s1 = 0xCAFE_BABE;
        }
        let mut rng = Self { s0, s1 };
        for _ in 0..16 {
            rng.next_u64();
        }
        rng
    }

    fn next_u64(&mut self) -> u64 {
        let x = self.s0;
        let mut y = self.s1;
        self.s0 = y;
        y ^= y << 23;
        y ^= y >> 17;
        y ^= x ^ (x >> 26);
        self.s1 = y;
        self.s0.wrapping_add(y)
    }

    fn next_below(&mut self, bound: usize) -> usize {
        if bound == 0 {
            return 0;
        }
        #[allow(clippy::cast_possible_truncation)]
        let b = bound as u64;
        let limit = u64::MAX / b * b;
        loop {
            let r = self.next_u64();
            if r < limit {
                return usize::try_from(r % b).unwrap_or(usize::MAX);
            }
        }
    }

    fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            let j = self.next_below(i + 1);
            items.swap(i, j);
        }
    }
}

// ─── Grid helpers ────────────────────────────────────────────────────────────

#[inline]
fn row_of(cell: usize) -> usize {
    cell / 9
}

#[inline]
fn col_of(cell: usize) -> usize {
    cell % 9
}

#[inline]
fn box_of(cell: usize) -> usize {
    (row_of(cell) / 3) * 3 + col_of(cell) / 3
}

// ─── Fast bitmask solver ─────────────────────────────────────────────────────

/// Solve using bitmask backtracking. Returns the number of solutions found
/// (capped at `max_solutions`). The grid is restored to its original state.
fn count_solutions(grid: &mut [u8; 81], max_solutions: u32) -> u32 {
    fn solve_inner(
        grid: &mut [u8; 81],
        rows: &mut [u16; 9],
        cols: &mut [u16; 9],
        boxes: &mut [u16; 9],
        cell: usize,
        max_solutions: u32,
        count: &mut u32,
    ) -> bool {
        // Find next empty cell
        let mut c = cell;
        while c < 81 && grid[c] != 0 {
            c += 1;
        }
        if c >= 81 {
            *count += 1;
            return *count >= max_solutions;
        }

        let r = row_of(c);
        let col = col_of(c);
        let b = box_of(c);
        let available = !(rows[r] | cols[col] | boxes[b]) & 0x1FF;

        let mut bits = available;
        while bits != 0 {
            let bit = bits.isolate_lowest_one();
            bits ^= bit;
            let val = u8::try_from(bit.trailing_zeros() + 1).expect("digit 1-9 fits in u8");

            grid[c] = val;
            rows[r] |= bit;
            cols[col] |= bit;
            boxes[b] |= bit;

            if solve_inner(grid, rows, cols, boxes, c + 1, max_solutions, count) {
                grid[c] = 0;
                rows[r] ^= bit;
                cols[col] ^= bit;
                boxes[b] ^= bit;
                return true;
            }

            grid[c] = 0;
            rows[r] ^= bit;
            cols[col] ^= bit;
            boxes[b] ^= bit;
        }
        false
    }

    let mut rows = [0u16; 9];
    let mut cols = [0u16; 9];
    let mut boxes = [0u16; 9];

    // Build constraint bitmasks from given values
    for (i, &v) in grid.iter().enumerate() {
        if v != 0 {
            let bit = 1u16 << (v - 1);
            rows[row_of(i)] |= bit;
            cols[col_of(i)] |= bit;
            boxes[box_of(i)] |= bit;
        }
    }

    // Find first empty cell
    let mut cell = 0usize;
    while cell < 81 && grid[cell] != 0 {
        cell += 1;
    }

    let mut count = 0u32;
    let _ = solve_inner(grid, &mut rows, &mut cols, &mut boxes, cell, max_solutions, &mut count);
    count
}

/// Solve a copy of the grid. Returns the solution or None if unsolvable.
#[must_use]
pub fn solve_grid(grid: &[u8; 81]) -> Option<[u8; 81]> {
    fn solve_inplace(
        grid: &mut [u8; 81],
        rows: &mut [u16; 9],
        cols: &mut [u16; 9],
        boxes: &mut [u16; 9],
        cell: usize,
    ) -> bool {
        let mut c = cell;
        while c < 81 && grid[c] != 0 {
            c += 1;
        }
        if c >= 81 {
            return true;
        }

        let r = row_of(c);
        let col = col_of(c);
        let b = box_of(c);
        let available = !(rows[r] | cols[col] | boxes[b]) & 0x1FF;

        let mut bits = available;
        while bits != 0 {
            let bit = bits.isolate_lowest_one();
            bits ^= bit;
            let val = u8::try_from(bit.trailing_zeros() + 1).expect("digit 1-9 fits in u8");

            grid[c] = val;
            rows[r] |= bit;
            cols[col] |= bit;
            boxes[b] |= bit;

            if solve_inplace(grid, rows, cols, boxes, c + 1) {
                return true;
            }

            grid[c] = 0;
            rows[r] ^= bit;
            cols[col] ^= bit;
            boxes[b] ^= bit;
        }
        false
    }

    let mut g = *grid;

    // First check validity of givens
    let mut rows = [0u16; 9];
    let mut cols = [0u16; 9];
    let mut boxes = [0u16; 9];
    for (i, &v) in g.iter().enumerate() {
        if v != 0 {
            let bit = 1u16 << (v - 1);
            let r = row_of(i);
            let c = col_of(i);
            let b = box_of(i);
            if rows[r] & bit != 0 || cols[c] & bit != 0 || boxes[b] & bit != 0 {
                return None; // Duplicate in givens
            }
            rows[r] |= bit;
            cols[c] |= bit;
            boxes[b] |= bit;
        }
    }

    // Solve in-place using the same bitmask approach
    let mut cell = 0usize;
    while cell < 81 && g[cell] != 0 {
        cell += 1;
    }

    if solve_inplace(&mut g, &mut rows, &mut cols, &mut boxes, cell) {
        Some(g)
    } else {
        None
    }
}

// ─── Validator ───────────────────────────────────────────────────────────────

/// Validate a completed Sudoku grid.
#[must_use]
pub fn validate(grid: &[u8; 81]) -> ValidationResult {
    let mut errors = Vec::new();

    for (i, &v) in grid.iter().enumerate() {
        if v == 0 {
            errors.push(format!("Cell ({}, {}) is empty", row_of(i) + 1, col_of(i) + 1));
        }
    }
    if !errors.is_empty() {
        return ValidationResult {
            valid: false,
            errors,
        };
    }

    for r in 0..9 {
        let row = r + 1;
        let mut seen: HashSet<u8> = HashSet::new();
        for c in 0..9 {
            let v = grid[r * 9 + c];
            if !seen.insert(v) {
                errors.push(format!("Row {row} has duplicate {v}"));
            }
        }
    }

    for c in 0..9 {
        let col = c + 1;
        let mut seen: HashSet<u8> = HashSet::new();
        for r in 0..9 {
            let v = grid[r * 9 + c];
            if !seen.insert(v) {
                errors.push(format!("Column {col} has duplicate {v}"));
            }
        }
    }

    for br in 0..3 {
        for bc in 0..3 {
            let mut seen: HashSet<u8> = HashSet::new();
            for dr in 0..3 {
                for dc in 0..3 {
                    let v = grid[(br * 3 + dr) * 9 + (bc * 3 + dc)];
                    if !seen.insert(v) {
                        errors.push(format!(
                            "Box ({}, {}) has duplicate {}",
                            br + 1,
                            bc + 1,
                            v
                        ));
                    }
                }
            }
        }
    }

    ValidationResult {
        valid: errors.is_empty(),
        errors,
    }
}

// ─── Generator ───────────────────────────────────────────────────────────────

/// Generate a complete valid Sudoku grid by filling diagonal boxes
/// with permuted sequences, then solving the rest.
fn generate_full_grid(rng: &mut Xorshift128Plus) -> [u8; 81] {
    fn fill(
        grid: &mut [u8; 81],
        rows: &mut [u16; 9],
        cols: &mut [u16; 9],
        boxes: &mut [u16; 9],
        cell: usize,
    ) -> bool {
        let mut c = cell;
        while c < 81 && grid[c] != 0 {
            c += 1;
        }
        if c >= 81 {
            return true;
        }
        let r = row_of(c);
        let col = col_of(c);
        let b = box_of(c);
        let available = !(rows[r] | cols[col] | boxes[b]) & 0x1FF;
        let mut bits = available;
        while bits != 0 {
            let bit = bits.isolate_lowest_one();
            bits ^= bit;
            grid[c] = u8::try_from(bit.trailing_zeros() + 1).expect("digit 1-9 fits in u8");
            rows[r] |= bit;
            cols[col] |= bit;
            boxes[b] |= bit;
            if fill(grid, rows, cols, boxes, c + 1) {
                return true;
            }
            grid[c] = 0;
            rows[r] ^= bit;
            cols[col] ^= bit;
            boxes[b] ^= bit;
        }
        false
    }

    let mut grid = [0u8; 81];

    for box_idx in [0usize, 4, 8] {
        let mut nums: Vec<u8> = (1..=9).collect();
        rng.shuffle(&mut nums);
        let br = (box_idx / 3) * 3;
        let bc = (box_idx % 3) * 3;
        for dr in 0..3 {
            for dc in 0..3 {
                grid[(br + dr) * 9 + (bc + dc)] = nums[dr * 3 + dc];
            }
        }
    }

    // Solve using bitmask solver
    let mut rows = [0u16; 9];
    let mut cols = [0u16; 9];
    let mut boxes = [0u16; 9];
    for (i, &v) in grid.iter().enumerate() {
        if v != 0 {
            let bit = 1u16 << (v - 1);
            rows[row_of(i)] |= bit;
            cols[col_of(i)] |= bit;
            boxes[box_of(i)] |= bit;
        }
    }

    let mut cell = 0;
    while cell < 81 && grid[cell] != 0 {
        cell += 1;
    }
    fill(&mut grid, &mut rows, &mut cols, &mut boxes, cell);
    grid
}

/// Generate a Sudoku puzzle with a unique solution at the given difficulty.
#[must_use]
pub fn generate(difficulty: Difficulty) -> Puzzle {
    let mut rng = Xorshift128Plus::new();
    let target_clues = difficulty.clue_count();

    loop {
        let solution = generate_full_grid(&mut rng);
        let mut puzzle = solution;

        let mut cells: Vec<usize> = (0..81).collect();
        rng.shuffle(&mut cells);

        let mut clue_count = 81;
        for &cell in &cells {
            if clue_count <= target_clues {
                break;
            }
            let saved = puzzle[cell];
            puzzle[cell] = 0;

            // Check uniqueness with fast bitmask counter
            let mut test = puzzle;
            let solutions = count_solutions(&mut test, 2);
            if solutions == 1 {
                clue_count -= 1;
            } else {
                puzzle[cell] = saved;
            }
        }

        let actual_clues = puzzle.iter().filter(|&&v| v != 0).count();
        if actual_clues <= target_clues {
            return Puzzle {
                grid: puzzle,
                solution,
                difficulty,
            };
        }
        // Retry with a new grid (rare)
    }
}

// ─── Tests ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    // ── Difficulty ──

    #[test]
    fn difficulty_clue_counts() {
        assert_eq!(Difficulty::Easy.clue_count(), 40);
        assert_eq!(Difficulty::Medium.clue_count(), 32);
        assert_eq!(Difficulty::Hard.clue_count(), 26);
        assert_eq!(Difficulty::Expert.clue_count(), 22);
    }

    #[test]
    fn difficulty_as_str() {
        assert_eq!(Difficulty::Easy.as_str(), "Easy");
        assert_eq!(Difficulty::Medium.as_str(), "Medium");
        assert_eq!(Difficulty::Hard.as_str(), "Hard");
        assert_eq!(Difficulty::Expert.as_str(), "Expert");
    }

    // ── Grid helpers ──

    #[test]
    fn row_col_box() {
        assert_eq!(row_of(0), 0);
        assert_eq!(col_of(0), 0);
        assert_eq!(box_of(0), 0);
        assert_eq!(row_of(80), 8);
        assert_eq!(col_of(80), 8);
        assert_eq!(box_of(80), 8);
        assert_eq!(row_of(40), 4);
        assert_eq!(col_of(40), 4);
        assert_eq!(box_of(40), 4);
    }

    // ── Validation ──

    #[test]
    fn validate_valid_grid() {
        let grid = [
            5, 3, 4, 6, 7, 8, 9, 1, 2,
            6, 7, 2, 1, 9, 5, 3, 4, 8,
            1, 9, 8, 3, 4, 2, 5, 6, 7,
            8, 5, 9, 7, 6, 1, 4, 2, 3,
            4, 2, 6, 8, 5, 3, 7, 9, 1,
            7, 1, 3, 9, 2, 4, 8, 5, 6,
            9, 6, 1, 5, 3, 7, 2, 8, 4,
            2, 8, 7, 4, 1, 9, 6, 3, 5,
            3, 4, 5, 2, 8, 6, 1, 7, 9,
        ];
        let result = validate(&grid);
        assert!(result.valid);
        assert_eq!(result.errors, Vec::<String>::new());
    }

    #[test]
    fn validate_empty_grid() {
        let grid = [0u8; 81];
        let result = validate(&grid);
        assert!(!result.valid);
        assert_ne!(result.errors, Vec::<String>::new());
    }

    #[test]
    fn validate_duplicate_in_row() {
        let mut grid = [
            5, 3, 4, 6, 7, 8, 9, 1, 2,
            6, 7, 2, 1, 9, 5, 3, 4, 8,
            1, 9, 8, 3, 4, 2, 5, 6, 7,
            8, 5, 9, 7, 6, 1, 4, 2, 3,
            4, 2, 6, 8, 5, 3, 7, 9, 1,
            7, 1, 3, 9, 2, 4, 8, 5, 6,
            9, 6, 1, 5, 3, 7, 2, 8, 4,
            2, 8, 7, 4, 1, 9, 6, 3, 5,
            3, 4, 5, 2, 8, 6, 1, 7, 9,
        ];
        grid[8] = 5; // duplicate 5 in row 0
        let result = validate(&grid);
        assert!(!result.valid);
        assert!(result.errors.iter().any(|e| e.contains("Row 1")));
    }

    // ── Solver ──

    #[test]
    fn solve_known_puzzle() {
        let puzzle = [
            5, 3, 0, 0, 7, 0, 0, 0, 0,
            6, 0, 0, 1, 9, 5, 0, 0, 0,
            0, 9, 8, 0, 0, 0, 0, 6, 0,
            8, 0, 0, 0, 6, 0, 0, 0, 3,
            4, 0, 0, 8, 0, 3, 0, 0, 1,
            7, 0, 0, 0, 2, 0, 0, 0, 6,
            0, 6, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 4, 1, 9, 0, 0, 5,
            0, 0, 0, 0, 8, 0, 0, 7, 9,
        ];
        let solution = solve_grid(&puzzle).expect("should solve");
        let result = validate(&solution);
        assert!(result.valid);
    }

    #[test]
    fn solve_already_solved() {
        let grid = [
            5, 3, 4, 6, 7, 8, 9, 1, 2,
            6, 7, 2, 1, 9, 5, 3, 4, 8,
            1, 9, 8, 3, 4, 2, 5, 6, 7,
            8, 5, 9, 7, 6, 1, 4, 2, 3,
            4, 2, 6, 8, 5, 3, 7, 9, 1,
            7, 1, 3, 9, 2, 4, 8, 5, 6,
            9, 6, 1, 5, 3, 7, 2, 8, 4,
            2, 8, 7, 4, 1, 9, 6, 3, 5,
            3, 4, 5, 2, 8, 6, 1, 7, 9,
        ];
        let solution = solve_grid(&grid).expect("should solve");
        assert_eq!(solution, grid);
    }

    #[test]
    fn solve_unsolvable() {
        let grid = [
            5, 5, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0,
        ];
        assert!(solve_grid(&grid).is_none());
    }

    // ── Generation ──

    #[test]
    fn generate_easy() {
        let puzzle = generate(Difficulty::Easy);
        assert_eq!(puzzle.difficulty, Difficulty::Easy);
        let result = validate(&puzzle.solution);
        assert!(result.valid);

        for (i, &v) in puzzle.grid.iter().enumerate() {
            if v != 0 {
                assert_eq!(v, puzzle.solution[i]);
            }
        }

        let clues = puzzle.grid.iter().filter(|&&v| v != 0).count();
        assert!((35..=45).contains(&clues), "easy clues: {clues}");
    }

    #[test]
    fn generate_medium() {
        let puzzle = generate(Difficulty::Medium);
        assert_eq!(puzzle.difficulty, Difficulty::Medium);
        let result = validate(&puzzle.solution);
        assert!(result.valid);

        let clues = puzzle.grid.iter().filter(|&&v| v != 0).count();
        assert!((27..=37).contains(&clues), "medium clues: {clues}");
    }

    #[test]
    fn generate_hard() {
        let puzzle = generate(Difficulty::Hard);
        assert_eq!(puzzle.difficulty, Difficulty::Hard);
        let result = validate(&puzzle.solution);
        assert!(result.valid);

        let clues = puzzle.grid.iter().filter(|&&v| v != 0).count();
        assert!((21..=31).contains(&clues), "hard clues: {clues}");
    }

    #[test]
    fn generate_expert() {
        let puzzle = generate(Difficulty::Expert);
        assert_eq!(puzzle.difficulty, Difficulty::Expert);
        let result = validate(&puzzle.solution);
        assert!(result.valid);

        let clues = puzzle.grid.iter().filter(|&&v| v != 0).count();
        assert!((17..=27).contains(&clues), "expert clues: {clues}");
    }

    #[test]
    fn generate_unique_solution() {
        let puzzle = generate(Difficulty::Medium);
        let solved = solve_grid(&puzzle.grid).expect("should solve");
        assert_eq!(solved, puzzle.solution);
    }

    #[test]
    fn generate_different_each_time() {
        let p1 = generate(Difficulty::Easy);
        let p2 = generate(Difficulty::Easy);
        assert_ne!(p1.grid, p2.grid);
    }

    #[test]
    fn generate_all_difficulties_valid() {
        for diff in [
            Difficulty::Easy,
            Difficulty::Medium,
            Difficulty::Hard,
            Difficulty::Expert,
        ] {
            let puzzle = generate(diff);
            let result = validate(&puzzle.solution);
            assert!(result.valid, "solution invalid for {diff:?}");
            let solved = solve_grid(&puzzle.grid).expect("should solve");
            assert_eq!(solved, puzzle.solution, "solution mismatch for {diff:?}");
        }
    }

    // ── Integration ──

    #[test]
    fn full_workflow() {
        let puzzle = generate(Difficulty::Medium);

        let result = validate(&puzzle.solution);
        assert!(result.valid);

        let solved = solve_grid(&puzzle.grid).expect("should solve");
        assert_eq!(solved, puzzle.solution);

        for (i, &v) in puzzle.grid.iter().enumerate() {
            if v != 0 {
                assert_eq!(v, puzzle.solution[i]);
            }
        }

        let clues = puzzle.grid.iter().filter(|&&v| v != 0).count();
        assert!(clues > 0 && clues < 81);
    }
}

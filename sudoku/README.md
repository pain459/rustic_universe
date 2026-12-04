# Sudoku

A Sudoku game with a pure Rust engine and a TypeScript web UI.
The engine is a zero-dependency library crate; the web UI is a standalone
TypeScript mirror of the same engine.

## Features

### Difficulty Levels

| Difficulty | Target Clues | Description |
|---|---|---|
| Easy | 40 | Few empty cells, straightforward logic |
| Medium | 32 | Moderate challenge |
| Hard | 26 | Requires advanced techniques |
| Expert | 22 | Minimal clues, maximum difficulty |

### Generation

- **Diagonal-fill method**: the three diagonal 3×3 boxes are filled with
  permuted 1–9 sequences, then the rest of the grid is completed via
  bitmask backtracking.
- **Uniqueness guarantee**: cells are removed in shuffled order; each
  removal is accepted only if the puzzle still has exactly one solution
  (checked with a fast bitmask solution counter capped at 2 solutions).
- **Deterministic per seed**: uses an xorshift128+ PRNG seeded from
  system time + process ID, so each game is different.

### Solving

- **Bitmask backtracking**: row, column, and box constraints are tracked
  as `u16` bitmasks (bit `n` = digit `n+1` present). The solver picks the
  first empty cell and tries available digits in order.
- **Solution counting**: `count_solutions` (exposed as
  `countSolutions` in TS) counts solutions up to a cap, used for the
  uniqueness check during generation.

### Validation

- Checks that all 81 cells are filled.
- Checks each row, column, and 3×3 box contains digits 1–9 exactly once.
- Returns a list of human-readable error messages.

### Web UI

- 9×9 grid with box borders, given/user/wrong/selected/peer highlighting.
- Difficulty selector (Easy / Medium / Hard / Expert).
- Number pad (1–9 + erase) and keyboard input (digits, arrows, Backspace).
- **New Game** — generate a fresh puzzle at the selected difficulty.
- **Check** — validate the current grid and report errors.
- **Solve** — reveal the solution.
- Status bar showing difficulty, clue count, and empty-cell count.
- Dark theme consistent with the other crates in this workspace.

## Architecture

```
sudoku/
├── Cargo.toml          # Zero-dependency library crate
├── src/
│   └── lib.rs          # Engine: types, PRNG, solver, validator, generator
├── web/
│   ├── package.json    # esbuild + http-server (port 8084)
│   ├── src/
│   │   ├── index.html  # Dark-theme UI
│   │   ├── app.ts      # TS engine mirror + UI logic
│   │   └── app.js      # esbuild bundle (generated)
│   └── test/
│       └── run-tests.ts # Node 22 --experimental-strip-types tests
└── README.md
```

The Rust engine and the TypeScript engine are independent mirrors:
the web UI works without a Rust backend, and the Rust crate is
testable in isolation.

## Running

### Rust engine

```bash
cargo test -p sudoku          # 17 tests
cargo clippy -p sudoku        # zero warnings (all + pedantic)
```

### Web UI

```bash
cd sudoku/web
npm install
npm test                      # 140 tests
npm run build                 # esbuild bundle → src/app.js
npm run serve                 # http://localhost:8084
```

## Rust Library Usage

```rust
use sudoku::{generate, solve_grid, validate, Difficulty};

// Generate a puzzle
let puzzle = generate(Difficulty::Medium);

// The puzzle grid (0 = empty) and its unique solution
println!("Clues: {}", puzzle.grid.iter().filter(|&&v| v != 0).count());

// Solve it
let solution = solve_grid(&puzzle.grid).expect("should solve");
assert_eq!(solution, puzzle.solution);

// Validate a completed grid
let result = validate(&solution);
assert!(result.valid);
```

### Public API

| Item | Description |
|---|---|
| `Difficulty` | Enum: `Easy`, `Medium`, `Hard`, `Expert` |
| `Difficulty::clue_count()` | Target clue count for the difficulty |
| `Difficulty::as_str()` | Display name |
| `Puzzle` | Struct: `grid`, `solution`, `difficulty` |
| `ValidationResult` | Struct: `valid`, `errors` |
| `generate(difficulty)` | Generate a puzzle with a unique solution |
| `solve_grid(grid)` | Solve a grid; `None` if unsolvable |
| `validate(grid)` | Validate a completed grid |

## Conventions

- Zero dependencies, no `unsafe`.
- Clippy `all` + `pedantic` as warnings (workspace lints).
- MIT license, edition 2021.
- Web port: **8084** (markdown editor 8081, unit converter 8082,
  password generator 8083).

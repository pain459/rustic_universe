# 2048

A classic [2048](https://game2048.co/) game with a pure Rust engine and a
TypeScript web UI. The engine is a zero-dependency library crate; the web UI
is a standalone TypeScript mirror of the same engine, rendered on an HTML5
canvas.

## Features

- **Classic rules**: 4×4 board, tiles spawn as 2 (90%) or 4 (10%).
- **Swipe semantics**: slide + merge equal adjacent pairs once per swipe.
- **Score**: every merge awards points equal to the merged tile value.
- **Win state**: reaching the 2048 tile sets a sticky `won` flag (the player
  may keep going).
- **Game over**: when no moves remain (empty cells or adjacent equals).
- **Deterministic per seed**: a xorshift128+ PRNG drives tile spawning.
- **Canvas renderer**: retro 8-bit beveled tiles, dark neon theme, pixelated
  font (Press Start 2P).

## Controls

| Input | Action |
|---|---|
| ← → ↑ ↓ | Swipe in that direction |
| WASD | Swipe in that direction |
| R | Restart |
| Enter | Keep going after the win overlay |

## Architecture

```
2048/
├── Cargo.toml          # Zero-dependency library crate
├── src/
│   └── lib.rs          # Engine: board, sliding, merging, scoring, PRNG
├── web/
│   ├── package.json    # esbuild + http-server (port 8087)
│   ├── src/
│   │   ├── index.html  # Neon-theme UI + canvas + overlay
│   │   ├── app.ts      # TS engine mirror + canvas renderer + game loop
│   │   └── app.js      # esbuild bundle (generated)
│   └── test/
│       └── run-tests.ts # Node 22 --experimental-strip-types tests
└── README.md
```

The Rust engine and the TypeScript engine are independent mirrors:
the web UI works without a Rust backend, and the Rust crate is testable in
isolation. Both use identical constants and rules; the PRNG shares the same
distribution, but **is not bit-identical per seed** (the TS 32-bit PRNG and the
Rust 64-bit PRNG diverge under specific seeds), so spawn positions may differ
between the two.

## Running

### Rust engine

```bash
cargo test -p game2048
```

### Web UI

```bash
cd 2048/web
npm install
npm test                        # 48 tests
npm run build                   # esbuild bundle → src/app.js
npm run serve                   # http://localhost:8087
```

## Rust Library Usage

```rust
use game2048::{GameState, Direction};

let mut game = GameState::new();

loop {
    // Player inputs...
    // game.move_(Direction::Left);
    // game.move_(Direction::Down);

    if game.game_over {
        println!("Game Over! Score: {}", game.score);
        break;
    }
    // ... render game.board, game.score, game.won, etc. ...
}
```

### Public API

| Item | Description |
|---|---|
| `Direction` | Enum: `Up`, `Down`, `Left`, `Right` |
| `GameState` | Struct: `board`, `score`, `won`, `game_over`, `rng` |
| `Xorshift128Plus` | Deterministic PRNG (`new()`, `seed(u64)`, `next_u64()`, `next_f64()`) |
| `GameState::new()` | New game with a fresh PRNG |
| `GameState::with_seed(rng)` | New game with a specific PRNG (tests) |
| `GameState::reset()` | Reset the game in place (keeps the PRNG) |
| `GameState::move_(direction)` | Swipe; returns `true` if the board changed |
| `GameState::has_tile(value)` | True if any tile has the value |
| `GameState::has_moves()` | True if at least one legal move exists |
| `GameState::empty_count()` | Number of empty cells |
| Constants | `GRID` (4), `WIN_VALUE` (2048) |

## Conventions

- Zero dependencies, no `unsafe`.
- Clippy `all` + `pedantic` as warnings (workspace lints).
- MIT license, edition 2021.
- Web port: **8087** (markdown editor 8081, unit converter 8082,
  password generator 8083, sudoku 8084, flappy bird 8085, tetris 8086).

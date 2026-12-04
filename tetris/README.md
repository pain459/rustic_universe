# Tetris

A classic Tetris game with a pure Rust engine and a TypeScript web UI.
The engine is a zero-dependency library crate; the web UI is a standalone
TypeScript mirror of the same engine, rendered on an HTML5 canvas.

## Features

- **Classic rules**: 10×20 board, 7 tetrominoes (I, O, T, S, Z, J, L).
- **7-bag randomizer**: pieces are drawn from a shuffled bag of all 7 types.
- **SRS rotation**: standard rotation system with wall kicks.
- **Hold piece**: swap the current piece with a held piece (once per turn).
- **Soft/hard drop**: ↓ for soft drop, Space for hard drop.
- **Line clears**: standard scoring (100/300/500/800 × level).
- **Levels**: speed increases every 10 lines cleared.
- **Deterministic per seed**: an xorshift128+ PRNG drives piece placement,
  so a given seed produces the same piece sequence in both the Rust and
  TypeScript engines.
- **Canvas renderer**: colored pieces, grid lines, and a clean dark theme.

## Controls

| Input | Action |
|---|---|
| ← → | Move left/right |
| ↑ | Rotate clockwise |
| ↓ | Soft drop |
| Space | Hard drop |
| C | Hold piece |
| P | Pause |
| R | Restart (after game over) |

## Architecture

```
tetris/
├── Cargo.toml          # Zero-dependency library crate
├── src/
│   └── lib.rs          # Engine: board, pieces, movement, rotation, scoring
├── web/
│   ├── package.json    # esbuild + http-server (port 8086)
│   ├── src/
│   │   ├── index.html  # Dark-theme UI + canvas + overlay
│   │   ├── app.ts      # TS engine mirror + canvas renderer + game loop
│   │   └── app.js      # esbuild bundle (generated)
│   └── test/
│       └── run-tests.ts # Node 22 --experimental-strip-types tests
└── README.md
```

The Rust engine and the TypeScript engine are independent mirrors:
the web UI works without a Rust backend, and the Rust crate is
testable in isolation. Both use identical constants and the same
xorshift128+ PRNG, so a given seed yields the same piece layout in both.

## Running

### Rust engine

```bash
cargo test -p tetris            # 12 tests
cargo clippy -p tetris          # zero warnings (all + pedantic)
```

### Web UI

```bash
cd tetris/web
npm install
npm test                        # 61 tests
npm run build                   # esbuild bundle → src/app.js
npm run serve                   # http://localhost:8086
```

## Rust Library Usage

```rust
use tetris::GameState;

let mut game = GameState::new();

loop {
    // Player inputs...
    // game.move_left();
    // game.rotate_cw();
    // game.hard_drop();
    
    game.step(); // Advance one frame (gravity, lock delay).
    
    if game.current.is_none() {
        println!("Game Over! Score: {}", game.score);
        break;
    }
    // ... render game.board, game.current, game.score, etc. ...
}
```

### Public API

| Item | Description |
|---|---|
| `PieceType` | Enum: `I`, `O`, `T`, `S`, `Z`, `J`, `L` |
| `Piece` | Struct: `kind`, `rot`, `row`, `col` |
| `Board` | Struct: `cells` (10×20 grid, 0 = empty, 1-7 = piece type) |
| `GameState` | Struct: `board`, `current`, `hold`, `hold_used`, `next`, `score`, `lines`, `level`, `gravity_acc`, `lock_acc`, `rng` |
| `Xorshift128Plus` | Deterministic PRNG (`new()`, `seed(u64)`, `next_u64()`, `next_f64()`) |
| `GameState::new()` | New game with a fresh PRNG |
| `GameState::with_seed(rng)` | New game with a specific PRNG (tests) |
| `GameState::move_left()` / `move_right()` | Move the current piece |
| `GameState::move_down()` | Soft drop |
| `GameState::rotate_cw()` / `rotate_ccw()` | Rotate the current piece |
| `GameState::hard_drop()` | Instantly drop and lock the piece |
| `GameState::hold_piece()` | Swap with the hold slot |
| `GameState::step()` | Advance one frame (gravity, lock delay) |
| `GameState::reset()` | Reset the game |
| `piece_shape(kind, rot)` | Get the 4×4 shape grid for a piece |
| Constants | `COLS`, `ROWS`, `PIECE_COUNT` |

## Conventions

- Zero dependencies, no `unsafe`.
- Clippy `all` + `pedantic` as warnings (workspace lints).
- MIT license, edition 2021.
- Web port: **8086** (markdown editor 8081, unit converter 8082,
  password generator 8083, sudoku 8084, flappy bird 8085).

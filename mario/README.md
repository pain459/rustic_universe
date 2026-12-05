# Mario Runner

A Mario-style endless runner platformer with a pure Rust engine and a
TypeScript web UI. The engine is a zero-dependency library crate; the web UI
is a standalone TypeScript mirror of the same engine, rendered on an HTML5
canvas.

## Features

- **Endless runner**: Mario runs automatically to the right; the world scrolls.
- **Jump mechanics**: Space/Up/W to jump over obstacles.
- **Procedural obstacles**: pipes, gaps, and enemies (Goombas) spawn randomly.
- **Coins**: collect coins for points (100 per coin).
- **Increasing difficulty**: speed increases over time (capped at 12).
- **Game over**: hit an enemy, pipe, or fall into a gap.
- **Deterministic per seed**: a xorshift128+ PRNG drives obstacle placement.
- **Canvas renderer**: pixel art sprites (Mario, Goombas, coins, pipes),
  parallax sky, and a clean modern theme.

## Controls

| Input | Action |
|---|---|
| Space / ↑ / W | Jump |
| R | Restart |

## Architecture

```
mario/
├── Cargo.toml          # Zero-dependency library crate
├── src/
│   └── lib.rs          # Engine: physics, obstacles, collisions, PRNG
├── web/
│   ├── package.json    # esbuild + http-server (port 8088)
│   ├── src/
│   │   ├── index.html  # Modern UI + canvas + overlay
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
Rust 64-bit PRNG diverge under specific seeds), so obstacle positions may differ
between the two.

## Running

### Rust engine

```bash
cargo test -p mario
```

### Web UI

```bash
cd mario/web
npm install
npm test                        # 38 tests
npm run build                   # esbuild bundle → src/app.js
npm run serve                   # http://localhost:8088
```

## Rust Library Usage

```rust
use mario::GameState;

let mut game = GameState::new();

loop {
    // Player inputs...
    // game.jump();
    
    game.update(); // Advance one frame (gravity, obstacles, collisions).
    
    if game.game_over {
        println!("Game Over! Score: {}", game.score);
        break;
    }
    // ... render game.mario_x, game.mario_y, game.coins, game.enemies, etc. ...
}
```

### Public API

| Item | Description |
|---|---|
| `GameState` | Struct: `mario_x`, `mario_y`, `mario_velocity`, `on_ground`, `speed`, `scroll_offset`, `score`, `distance`, `game_over`, `coins`, `enemies`, `pipes`, `gaps`, `rng`, `next_obstacle_distance` |
| `Coin` | Struct: `x`, `y`, `collected` |
| `Enemy` | Struct: `x`, `y`, `width`, `height` |
| `Pipe` | Struct: `x`, `height` |
| `Gap` | Struct: `x`, `width` |
| `Xorshift128Plus` | Deterministic PRNG (`new()`, `seed(u64)`, `next_u64()`, `next_f64()`, `next_range(f32, f32)`) |
| `GameState::new()` | New game with a fresh PRNG |
| `GameState::with_seed(rng)` | New game with a specific PRNG (tests) |
| `GameState::reset()` | Reset the game in place (keeps the PRNG) |
| `GameState::jump()` | Jump (only if on ground) |
| `GameState::update()` | Advance one frame |
| `GameState::world_to_screen(x)` | Convert world x to screen x |
| Constants | `WORLD_WIDTH`, `WORLD_HEIGHT`, `GROUND_Y`, `MARIO_WIDTH`, `MARIO_HEIGHT`, `GRAVITY`, `JUMP_VELOCITY`, `BASE_SPEED`, `MAX_SPEED`, `COIN_VALUE`, etc. |

## Conventions

- Zero dependencies, no `unsafe`.
- Clippy `all` + `pedantic` as warnings (workspace lints).
- MIT license, edition 2021.
- Web port: **8088** (markdown editor 8081, unit converter 8082,
  password generator 8083, sudoku 8084, flappy bird 8085, tetris 8086,
  2048 8087).
# Flappy Bird

A Flappy Bird clone with a pure Rust engine and a TypeScript web UI.
The engine is a zero-dependency library crate; the web UI is a standalone
TypeScript mirror of the same engine, rendered on an HTML5 canvas.

## Features

- **Fixed-timestep simulation** (120 Hz) with an accumulator loop, so the
  game runs at the same speed regardless of display refresh rate.
- **Deterministic per seed**: an xorshift128+ PRNG drives pipe placement,
  so a given seed produces the same pipe sequence in both the Rust and
  TypeScript engines.
- **Three phases**: `ready` (bird hovers, waiting for the first flap),
  `playing` (gravity, pipes, scoring), `dead` (world frozen, bird drops to
  the ground).
- **Scoring + high score**: +1 per pipe passed; the best score persists
  across restarts within a session.
- **Medal tiers** (classic thresholds): 0–9 none, 10–19 bronze, 20–29
  silver, 30–39 gold, 40+ platinum. The medal is pure engine logic
  (`Medal::for_score` in Rust, `medalForScore` in TS) and is shown on the
  game-over overlay in its tier color.
- **Sound effects**: synthesized with the Web Audio API (no asset files) —
  a flap chirp, a score "ding-ding", and a hit thud. Toggle with **M**.
- **Parallax background**: three scrolling hill layers (far → near) driven
  by the world's scroll distance, drawn behind the pipes.
- **Canvas renderer**: gradient sky, parallax hills, scrolling pipes with
  edge caps, a striped ground, and a bird with a wing and eye.

## Controls

| Input | Action |
|---|---|
| Click / Space / ↑ / W | Flap (starts the game from `ready`) |
| R (or click after death) | Restart |
| M | Mute / unmute sound |

## Architecture

```
flappy_bird/
├── Cargo.toml          # Zero-dependency library crate
├── src/
│   └── lib.rs          # Engine: constants, PRNG, GameState, step/flap/collision
├── web/
│   ├── package.json    # esbuild + http-server (port 8085)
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
xorshift128+ PRNG, so a given seed yields the same pipe layout in both.

## Running

### Rust engine

```bash
cargo test -p flappy_bird          # 17 tests
cargo clippy -p flappy_bird        # zero warnings (all + pedantic)
```

### Web UI

```bash
cd flappy_bird/web
npm install
npm test                          # 59 tests
npm run build                     # esbuild bundle → src/app.js
npm run serve                     # http://localhost:8085
```

## Rust Library Usage

```rust
use flappy_bird::{GameState, Phase};

let mut game = GameState::new();

// Wait for the first flap.
game.flap(); // starts the game

loop {
    game.step();
    game.clamp_bird();
    if game.phase == Phase::Dead {
        println!("Score: {}", game.score);
        break;
    }
    // ... render game.bird.y, game.pipes, game.score ...
}
```

### Public API

| Item | Description |
|---|---|
| `Phase` | Enum: `Ready`, `Playing`, `Dead` |
| `Pipe` | Struct: `x`, `gap_y`, `scored` |
| `Bird` | Struct: `y`, `vy` |
| `Medal` | Enum: `None`, `Bronze`, `Silver`, `Gold`, `Platinum` |
| `Medal::for_score(score)` | Medal tier for a final score (classic thresholds) |
| `Medal::as_str()` / `Medal::color()` | Display name / CSS color for a medal |
| `GameState` | Struct: `phase`, `bird`, `pipes`, `score`, `best`, `spawn_acc`, `rng` |
| `Xorshift128Plus` | Deterministic PRNG (`new()`, `seed(u64)`, `next_u64()`, `next_f64()`) |
| `GameState::new()` | New game in `Ready` with a fresh PRNG |
| `GameState::with_seed(rng)` | New game with a specific PRNG (tests) |
| `GameState::reset()` | New game, keeping the high score |
| `GameState::flap()` | Apply a flap impulse (starts the game from `Ready`) |
| `GameState::step()` | Advance one fixed timestep (`DT`) |
| `GameState::clamp_bird()` | Keep the bird below the ceiling |
| Constants | `WIDTH`, `HEIGHT`, `DT`, `GRAVITY`, `FLAP_VY`, `MAX_FALL`, `BIRD_X`, `BIRD_R`, `PIPE_W`, `GAP`, `PIPE_SPACING`, `PIPE_SPEED`, `GAP_MIN`, `GAP_MAX`, `GROUND_H` |

### TypeScript-only additions (web UI)

| Item | Description |
|---|---|
| `medalForScore(score)` | TS mirror of `Medal::for_score` |
| `MEDAL_INFO` | Per-medal `{ label, color }` for the game-over overlay |
| `Sound` | Web Audio synth: `flap()`, `score()`, `hit()`, `muted` flag |
| `PARALLAX` | Three hill layers (`speed`, `period`, `color`, `y`, `h`), far → near |
| `GameState.scroll` | Total world distance scrolled (px); drives the parallax background |

## Conventions

- Zero dependencies, no `unsafe`.
- Clippy `all` + `pedantic` as warnings (workspace lints).
- MIT license, edition 2021.
- Web port: **8085** (markdown editor 8081, unit converter 8082,
  password generator 8083, sudoku 8084).

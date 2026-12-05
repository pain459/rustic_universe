# Tetris Rust

A classic Tetris game built in Rust with a TypeScript web frontend.

## Overview

This project consists of two parts:
- **Rust engine** (`src/lib.rs`): Zero-dependency, pure Rust implementation of the Tetris game logic
- **Web frontend** (`web/`): TypeScript mirror of the engine with HTML5 Canvas rendering

## Features

- Classic Tetris gameplay with 7 tetrominoes (I, O, T, S, Z, J, L)
- Hold piece functionality
- Next piece preview
- Progressive difficulty (speed increases with level)
- Deterministic PRNG for reproducible games
- Soft drop and hard drop
- Line clearing with scoring
- Level progression (every 10 lines)

## Controls

- **← →**: Move piece left/right
- **↓**: Soft drop
- **↑**: Rotate clockwise
- **Space**: Hard drop
- **C**: Hold piece
- **P**: Pause (not implemented in web version)

## Building

### Rust

```bash
cargo build --release -p tetris_rust
cargo test -p tetris_rust
```

### Web

```bash
cd web
npm install
npm run build
npm run serve  # Starts server on port 8089
```

## Game Rules

- Pieces fall from the top of a 10×20 board
- Rotate and move pieces to fill horizontal lines
- Filled lines clear and award points
- Game ends when pieces stack to the top
- Score increases with level multiplier

### Scoring

- 1 line: 100 × level
- 2 lines: 300 × level
- 3 lines: 500 × level
- 4 lines (Tetris): 800 × level

### Levels

Level increases every 10 lines cleared. Gravity speed increases with level.

## Architecture

The Rust engine is the source of truth. The TypeScript web frontend mirrors the same logic to work without a Rust backend. Both implementations use the same xorshift128+ PRNG algorithm for deterministic piece generation.

## License

MIT
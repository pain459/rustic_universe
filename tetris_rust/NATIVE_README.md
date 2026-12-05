# Tetris Rust - Native Application

A classic Tetris game built in Rust with a native GUI using egui.

## Features

- Native desktop application (no browser required)
- Full keyboard control
- Smooth 60 FPS gameplay
- Classic Tetris mechanics
- Hold piece functionality
- Next piece preview
- Progressive difficulty
- Pause/Resume functionality

## Building

### Prerequisites

- Rust 1.70+ (with cargo)
- Linux: X11 or Wayland display server
- macOS: Native Cocoa support
- Windows: Native Win32 support

### Build

```bash
cargo build --release -p tetris_rust
```

The binary will be at `target/release/tetris_rust`.

## Running

### Linux

Make sure you have a display server running (X11 or Wayland):

```bash
./target/release/tetris_rust
```

### macOS

```bash
./target/release/tetris_rust
```

### Windows

```bash
target\release\tetris_rust.exe
```

## Controls

- **← →**: Move piece left/right
- **↓**: Soft drop
- **↑**: Rotate clockwise
- **Space**: Hard drop
- **C**: Hold piece
- **P**: Pause/Resume
- **R**: Reset game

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

- **Engine** (`src/lib.rs`): Zero-dependency pure Rust game logic
- **GUI** (`src/main.rs`): egui-based native application
- **No web dependencies**: Pure native Rust application

## Dependencies

- `eframe`: egui framework for native applications
- `egui`: Immediate mode GUI library

Both are pure Rust with minimal system dependencies.

## Troubleshooting

### Linux: "neither WAYLAND_DISPLAY nor WAYLAND_SOCKET nor DISPLAY is set"

You need a display server. Make sure you're running from a graphical session, or set the DISPLAY environment variable:

```bash
export DISPLAY=:0
./target/release/tetris_rust
```

### Linux: Missing system libraries

On some minimal Linux installations, you may need to install X11 or Wayland libraries:

```bash
# Debian/Ubuntu
sudo apt-get install libx11-dev libwayland-dev

# Fedora
sudo dnf install libX11-devel wayland-devel

# Arch
sudo pacman -S libx11 wayland
```

## License

MIT
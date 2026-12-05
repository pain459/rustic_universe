# OpenWorld Godot + Rust

A GTA-style open-world prototype using Godot 4 with Rust bindings.

## Why This Approach?

Instead of fighting Bevy's ECS conflict detection, we use Godot which handles:
- ✅ Camera following (built-in)
- ✅ Input management (built-in)
- ✅ Physics (built-in or with Rapier plugin)
- ✅ Scene management (built-in)
- ✅ Rendering (built-in)

## Quick Start

### 1. Install Godot 4

```sh
# macOS
brew install godot

# Or download from https://godotengine.org/download
```

### 2. Build the Rust extension

```sh
cd openworld_godot
cargo build
```

This creates `target/debug/libopenworld_godot.dylib` (macOS) or `.so` (Linux).

### 3. Open in Godot

1. Open Godot Project Manager
2. Click "Import"
3. Navigate to `openworld_godot/godot/project.godot`
4. Click "Import & Edit"

### 4. Run the project

1. In Godot editor, click the "Play" button (top right)
2. Use WASD to move the player
3. The camera follows the player

## Project Structure

```
openworld_godot/
├── godot/
│   ├── project.godot          # Godot project config
│   ├── openworld.gdextension  # Rust extension config
│   └── scenes/
│       └── main.tscn          # Main scene
├── src/
│   ├── lib.rs                 # Extension entry point
│   └── player.rs              # Player character
├── Cargo.toml
└── README.md
```

## Next Steps

1. **Add a car**: Create a `Car` class that inherits from `VehicleBody3D`
2. **Add mode switching**: Press F to switch between on-foot and driving
3. **Add city generation**: Create buildings and roads procedurally
4. **Add physics**: Use Godot's built-in physics or Rapier plugin

## Resources

- [godot-rust book](https://godot-rust.github.io/book/)
- [Godot docs](https://docs.godotengine.org/)
- [Godot Rust examples](https://github.com/godot-rust/godot-rust/tree/master/demo)

## Troubleshooting

### "Library not found" error

Make sure you've built the Rust extension:
```sh
cargo build
```

### "Entry point not found" error

Check that `openworld.gdextension` has the correct paths for your platform.

### Player doesn't move

1. Check that the Player node type is set to `Player` (not `CharacterBody3D`)
2. Check that input actions are configured in Project Settings > Input Maps
3. Check the Godot console for errors
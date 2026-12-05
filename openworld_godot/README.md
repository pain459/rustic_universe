# OpenWorld Godot + Rust

A GTA-style open-world prototype using Godot 4 with Rust bindings (godot-rust).

## Why Godot + Rust?

Instead of fighting Bevy's ECS conflict detection, we use Godot which handles:
- Camera following
- Input management
- Physics (built-in or with Rapier plugin)
- Scene management
- Rendering

## Setup

### 1. Install Godot 4

Download from https://godotengine.org/download or:

```sh
# macOS
brew install godot

# Linux
# See https://godotengine.org/download for your distro
```

### 2. Build the Rust extension

```sh
cd openworld_godot
cargo build
```

This creates `target/debug/libopenworld_godot.dylib` (macOS) or `.so` (Linux).

### 3. Create the Godot project

1. Open Godot Project Manager
2. Create a new project in `openworld_godot/godot/`
3. Name it "openworld"
4. Create a new 3D scene

### 4. Wire up the Rust extension

Create `openworld_godot/godot/openworld.gdextension`:

```ini
[configuration]
entry_symbol = "gdext_rust_init"
compatibility_minimum = 4.1
reloadable = true

[libraries]
macos.debug.arm64 = "res://../target/debug/libopenworld_godot.dylib"
macos.release.arm64 = "res://../target/release/libopenworld_godot.dylib"
linux.debug.x86_64 = "res://../target/debug/libopenworld_godot.so"
linux.release.x86_64 = "res://../target/release/libopenworld_godot.so"
```

### 5. Create your first Rust class

In `src/lib.rs`, create a Player class:

```rust
use godot::prelude::*;
use godot::classes::{CharacterBody3D, ICharacterBody3D};

#[derive(GodotClass)]
#[class(base=CharacterBody3D)]
struct Player {
    speed: f64,
    base: Base<CharacterBody3D>,
}

#[godot_api]
impl ICharacterBody3D for Player {
    fn init(base: Base<CharacterBody3D>) -> Self {
        Self {
            speed: 400.0,
            base,
        }
    }

    fn physics_process(&mut self, delta: f64) {
        // Handle input and movement
        let mut velocity = self.base().velocity();
        
        // Get input
        let input = Input::singleton();
        let mut direction = Vector3::ZERO;
        
        if input.is_action_pressed("forward") {
            direction.z -= 1.0;
        }
        if input.is_action_pressed("backward") {
            direction.z += 1.0;
        }
        if input.is_action_pressed("left") {
            direction.x -= 1.0;
        }
        if input.is_action_pressed("right") {
            direction.x += 1.0;
        }
        
        // Apply movement
        velocity.x = direction.x * self.speed as f32;
        velocity.z = direction.z * self.speed as f32;
        
        self.base_mut().set_velocity(velocity);
        self.base_mut().move_and_slide();
    }
}
```

### 6. Run the project

1. Open the project in Godot
2. Add a `CharacterBody3D` node
3. Change its type to `Player` (the Rust class)
4. Add a `Camera3D` as a child
5. Add a `DirectionalLight3D` for lighting
6. Run the scene!

## Project Structure

```
openworld_godot/
├── godot/
│   ├── project.godot
│   ├── openworld.gdextension
│   └── scenes/
│       └── main.tscn
├── src/
│   ├── lib.rs
│   ├── player.rs
│   ├── car.rs
│   └── camera.rs
├── Cargo.toml
└── README.md
```

## Next Steps

- Add a car that can be driven
- Add a pedestrian character
- Implement mode switching (F key)
- Add city generation
- Add physics with Rapier plugin

## Resources

- [godot-rust book](https://godot-rust.github.io/book/)
- [Godot docs](https://docs.godotengine.org/)
- [godot-rust examples](https://github.com/godot-rust/godot-rust/tree/master/demo)
# openworld

GTA-style open-world prototype: a drivable car and a pedestrian share a
procedurally generated low-poly city block. Switch between on-foot and
in-car with the **F** key. A third-person camera follows the active entity.

## Stack

- **bevy 0.20** — ECS + wgpu rendering
- **bevy_rapier3d 0.37** — physics (Rapier)
- **rand 0.9** — procedural city generation

## Controls

| Key | On foot | In car |
|---|---|---|
| W / Up | Walk forward | Throttle |
| S / Down | Walk backward | Brake / reverse |
| A / Left | Strafe left | Steer left |
| D / Right | Strafe right | Steer right |
| Shift | Run | — |
| **F** | **Enter car** | **Exit car** |

## Running

```sh
cargo run -p openworld
```

Requires a GPU with Vulkan or Metal support (wgpu). On Linux, make sure
`libvulkan` is installed.

## Layout

```
openworld/
├── Cargo.toml
├── src/
│   ├── main.rs        # entry point
│   ├── lib.rs         # app setup, shared types (PlayerMode, CarRef, ...)
│   ├── city.rs        # procedural low-poly city: ground, roads, buildings
│   ├── car.rs         # drivable car: arcade physics model
│   ├── pedestrian.rs  # on-foot character: camera-relative movement
│   ├── camera.rs      # third-person follow camera
│   ├── input.rs       # keyboard state + F-key mode switching
│   └── world.rs       # placeholder for future world-level systems
└── README.md
```

## Design notes

- **Arcade physics, not simulation.** The car applies force along its forward
  axis and rotates its yaw directly. There are no wheel colliders or a
  raycast vehicle model — the goal is a drivable feel, not physical
  accuracy. Swapping in a proper vehicle model (e.g. Rapier's
  `RayCastVehicle`) is the natural next step.
- **Locked translation axes.** Both the car and pedestrian lock X/Z
  translation on their rigid bodies so gravity can't sink them through the
  ground; vertical motion is handled by the physics solver against the
  ground collider.
- **Procedural city.** A 5×5 block grid with roads between blocks and 4
  random building boxes per block. No asset pipeline — everything is
  bevy's built-in cube mesh with PBR materials.
- **Mode switching.** The `PlayerControlled` marker component moves between
  the car and pedestrian entities. The camera follows whichever entity has
  the marker. Exiting the car teleports the pedestrian to the car's side.

## Scope

This is a **playable prototype / vertical slice**, not a full game. Missing:
missions, AI traffic, world streaming, save system, audio, non-cube meshes,
and a proper vehicle physics model.

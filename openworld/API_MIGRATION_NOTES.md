# openworld API Migration Notes

## Status: Scaffolded, needs API alignment for bevy 0.20 / bevy_rapier3d 0.37

The openworld crate was scaffolded with bevy 0.20 + bevy_rapier3d 0.37 APIs, but the actual registry versions have different APIs. This document tracks what needs to be fixed.

## Current Errors (27 total)

### 1. Mesh Creation (6 errors)
**Problem**: `Cube` doesn't exist in bevy 0.20.  
**Fix**: Use `Cuboid::new(w, h, d).mesh().build()` or `meshes.add(Cuboid::new(w, h, d))`.

**Files affected**: car.rs, pedestrian.rs, city.rs

### 2. Material Handling (multiple errors)
**Problem**: `StandardMaterial` is not a Bundle; needs `MeshMaterial3d(materials.add(...))`.  
**Fix**: Materials must be added to the `Assets<StandardMaterial>` resource, then wrapped in `MeshMaterial3d`.

**Files affected**: car.rs, pedestrian.rs, city.rs

### 3. Query API (2 errors)
**Problem**: `Query::get_single()` and `get_single_mut()` don't exist in bevy 0.20.  
**Fix**: Use `Single<&Transform>` parameter or iterate the query.

**Files affected**: camera.rs

### 4. Collider Bundling (4 errors)
**Problem**: `Collider` is not a Bundle and can't be spawned directly with other components.  
**Fix**: Need to check bevy_rapier3d 0.37 docs for the correct way to attach colliders.

**Files affected**: car.rs, pedestrian.rs, city.rs

### 5. RigidBody API (multiple errors)
**Problem**: 
- `body.add_force()` signature changed
- `body.linvel()` / `body.set_linvel()` don't exist (velocity is now a separate `Velocity` component)
- `LockedAxes::LOCK_TRANSLATION_X` → `LockedAxes::TRANSLATION_LOCKED_X`

**Fix**: 
- Use `Velocity` component for velocity control
- Check bevy_rapier3d 0.37 docs for force application API
- Use correct LockedAxes constant names

**Files affected**: car.rs, pedestrian.rs

### 6. RapierPhysicsPlugin (1 error)
**Problem**: `RapierPhysicsPlugin::new()` signature changed.  
**Fix**: Use `RapierPhysicsPlugin::<()>::default()` or check the new configuration API.

**Files affected**: lib.rs (already fixed)

### 7. Window Resolution (1 error)
**Problem**: `(1280.0, 720.0).into()` doesn't work.  
**Fix**: Use `(1280, 720).into()` (u32, not f32).

**Files affected**: lib.rs (already fixed)

### 8. rand API (5 errors)
**Problem**: `rand::rng()` and `random_range` API changed in rand 0.9.  
**Fix**: Check rand 0.9 docs for the new API.

**Files affected**: city.rs

## Recommended Approach

Given the scope of changes, the best approach is:

1. **Study bevy 0.20 examples** for mesh/material creation patterns
2. **Study bevy_rapier3d 0.37 examples** for physics setup
3. **Rewrite the spawn functions** to use the correct patterns
4. **Test incrementally** after each major fix

## Alternative: Use an Older Version

If the API drift is too much, consider:
- Using bevy 0.14 or 0.15 (more stable, better documented)
- Using bevy_rapier3d 0.22 or similar (matches older bevy)

This would require changing Cargo.toml and potentially rewriting some systems, but the APIs would be more stable.

## Next Steps

1. Decide: fix for 0.20/0.37 or downgrade to older stable versions?
2. If fixing: study examples, rewrite spawn functions, test incrementally
3. If downgrading: update Cargo.toml, adjust APIs, test

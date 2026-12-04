//! Procedural low-poly city: a grid of road strips and building boxes.
//!
//! The city is a 5x5 block grid. Each block is a flat ground plane with a
//! few building boxes on it. Roads are dark strips between blocks. The whole
//! thing is static physics colliders so the car and pedestrian can drive and
//! walk on it.

use bevy::prelude::*;
use bevy_rapier3d::prelude::*;

/// Block size in meters (the paved area of one city block).
const BLOCK_SIZE: f32 = 40.0;
/// Road width between blocks.
const ROAD_WIDTH: f32 = 8.0;
/// Number of blocks per side.
const GRID: usize = 5;
/// Building height range.
const BUILDING_MIN_H: f32 = 6.0;
const BUILDING_MAX_H: f32 = 24.0;
/// Buildings per block.
const BUILDINGS_PER_BLOCK: usize = 4;

/// Spawns the ground, roads, and buildings.
pub fn spawn_city(world: &mut World) {
    let total = GRID as f32 * BLOCK_SIZE + (GRID as f32 + 1.0) * ROAD_WIDTH;
    let origin = total / 2.0;

    // Ground plane (one big collider under everything).
    world
        .spawn((
            PbrAsset {
                base_color: Color::srgb(0.18, 0.22, 0.16),
                ..default()
            },
            Mesh3d(bevy::render::mesh::shape::Cube::new(
                total,
                0.5,
                total,
            )),
            Transform::from_translation(Vec3::new(origin, -0.25, origin)),
            RigidBody::Fixed,
            Collider::cuboid(total / 2.0, 0.25, total / 2.0),
        ))
        .id();

    // Roads: horizontal and vertical strips.
    let road_color = Color::srgb(0.12, 0.12, 0.13);
    for i in 0..=GRID {
        let offset = origin - total / 2.0 + i as f32 * (BLOCK_SIZE + ROAD_WIDTH) + ROAD_WIDTH / 2.0;
        // Horizontal road strip.
        world
            .spawn((
                PbrAsset {
                    base_color: road_color,
                    ..default()
                },
                Mesh3d(bevy::render::mesh::shape::Cube::new(
                    total,
                    0.1,
                    ROAD_WIDTH,
                )),
                Transform::from_translation(Vec3::new(origin, 0.05, offset)),
                RigidBody::Fixed,
                Collider::cuboid(total / 2.0, 0.05, ROAD_WIDTH / 2.0),
            ))
            .id();
        // Vertical road strip.
        world
            .spawn((
                PbrAsset {
                    base_color: road_color,
                    ..default()
                },
                Mesh3d(bevy::render::mesh::shape::Cube::new(
                    ROAD_WIDTH,
                    0.1,
                    total,
                )),
                Transform::from_translation(Vec3::new(offset, 0.05, origin)),
                RigidBody::Fixed,
                Collider::cuboid(ROAD_WIDTH / 2.0, 0.05, total / 2.0),
            ))
            .id();
    }

    // Buildings: one box per block, placed at a pseudo-random offset.
    let building_color = Color::srgb(0.45, 0.42, 0.38);
    let mut rng = rand::rng();
    for bx in 0..GRID {
        for bz in 0..GRID {
            let block_x =
                origin - total / 2.0 + bx as f32 * (BLOCK_SIZE + ROAD_WIDTH) + BLOCK_SIZE / 2.0;
            let block_z =
                origin - total / 2.0 + bz as f32 * (BLOCK_SIZE + ROAD_WIDTH) + BLOCK_SIZE / 2.0;

            for _ in 0..BUILDINGS_PER_BLOCK {
                let w = rng.random_range(4.0..10.0);
                let d = rng.random_range(4.0..10.0);
                let h = rng.random_range(BUILDING_MIN_H..BUILDING_MAX_H);
                let ox = rng.random_range(-BLOCK_SIZE / 2.0 + w / 2.0..BLOCK_SIZE / 2.0 - w / 2.0);
                let oz = rng.random_range(-BLOCK_SIZE / 2.0 + d / 2.0..BLOCK_SIZE / 2.0 - d / 2.0);

                world
                    .spawn((
                        PbrAsset {
                            base_color: building_color,
                            ..default()
                        },
                        Mesh3d(bevy::render::mesh::shape::Cube::new(w, h, d)),
                        Transform::from_translation(Vec3::new(block_x + ox, h / 2.0, block_z + oz)),
                        RigidBody::Fixed,
                        Collider::cuboid(w / 2.0, h / 2.0, d / 2.0),
                    ))
                    .id();
            }
        }
    }
}

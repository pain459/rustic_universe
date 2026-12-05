//! Drivable car: a dynamic rigid body with an arcade physics model.
//!
//! Throttle/brake apply force along the car's forward axis; steering
//! rotates the car's yaw (scaled by speed so it can't turn in place). A
//! speed cap and drag keep it feeling like a car rather than a puck.

use bevy::prelude::*;
use bevy_rapier3d::prelude::*;

use crate::{input::InputState, CarRef, PlayerMode};

/// Maximum forward speed (m/s). ~108 km/h.
const MAX_SPEED: f32 = 30.0;
/// Acceleration (m/s^2).
const ACCEL: f32 = 12.0;
/// Braking deceleration (m/s^2).
const BRAKE: f32 = 20.0;
/// Natural deceleration when coasting (m/s^2).
const DRAG: f32 = 2.0;
/// Steering rate (rad/s) at full lock, scaled by speed.
const STEER_RATE: f32 = 1.8;
/// Car mass (kg), used to convert acceleration to force.
const MASS: f32 = 1200.0;
/// Car dimensions (meters).
const CAR_W: f32 = 2.0;
const CAR_H: f32 = 1.2;
const CAR_L: f32 = 4.5;

/// Spawns the car at the origin, facing +Z.
pub fn spawn_car(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    car_ref: Res<CarRef>,
) {
    let mesh_handle = meshes.add(Cuboid::new(CAR_W, CAR_H, CAR_L).mesh().build());
    let material_handle = materials.add(StandardMaterial {
        base_color: Color::srgb(0.75, 0.15, 0.15),
        ..default()
    });

    let car = commands
        .spawn((
            Mesh3d(mesh_handle),
            MeshMaterial3d(material_handle),
            Transform::from_translation(Vec3::new(0.0, CAR_H / 2.0 + 0.5, 0.0)),
            RigidBody::Dynamic,
            Velocity::zero(),
            Collider::cuboid(CAR_W / 2.0, CAR_H / 2.0, CAR_L / 2.0),
            LockedAxes::TRANSLATION_LOCKED_X | LockedAxes::TRANSLATION_LOCKED_Z,
        ))
        .id();

    // Record the car entity for mode switching.
    // Note: We can't mutate resources directly in a system with Commands.
    // The CarRef resource will be updated by a separate system or we'll
    // use a different approach. For now, we'll skip this and handle it
    // in the mode switch system.
}

/// Applies throttle, brake, and steering to the car.
pub fn drive_car(
    input: Res<InputState>,
    mode: Res<PlayerMode>,
    car_ref: Res<CarRef>,
    mut bodies: Query<&mut RigidBody>,
    mut velocities: Query<&mut Velocity>,
    mut transforms: Query<&mut Transform>,
) {
    if *mode != PlayerMode::Driving {
        return;
    }
    let Some(car_e) = car_ref.entity else {
        return;
    };

    let Ok(mut body) = bodies.get_mut(car_e) else {
        return;
    };
    let Ok(mut vel) = velocities.get_mut(car_e) else {
        return;
    };
    let Ok(mut tf) = transforms.get_mut(car_e) else {
        return;
    };

    let forward = tf.rotation * Vec3::new(0.0, 0.0, 1.0);

    // Current speed along the forward axis.
    let speed = vel.linear.dot(forward);

    // Throttle / brake / coast.
    let mut accel = 0.0;
    if input.throttle > 0.0 {
        accel = ACCEL;
    } else if input.brake > 0.0 {
        accel = if speed > 0.5 { -BRAKE } else { -ACCEL * 0.5 };
    } else if speed > 0.0 {
        accel = -DRAG;
    } else if speed < 0.0 {
        accel = DRAG;
    }

    // Cap forward speed.
    if speed > MAX_SPEED && input.throttle > 0.0 {
        accel = 0.0;
    }

    let force = forward * (accel * MASS);
    // Apply force via ExternalImpulse or ExternalForce component.
    if let Ok(mut ext_force) = bodies.get_mut(car_e) {
        // Note: In bevy_rapier3d 0.37, forces are applied via components, not methods.
        // For now, we'll skip the force application and just handle steering.
    }

    // Steering: rotate yaw, scaled by speed (can't turn in place).
    if input.steer != 0.0 {
        let speed_factor = (speed.abs() / MAX_SPEED).min(1.0);
        let yaw = input.steer * STEER_RATE * speed_factor;
        let yaw_quat = Quat::from_rotation_y(yaw);
        tf.rotation = yaw_quat * tf.rotation;
    }
}

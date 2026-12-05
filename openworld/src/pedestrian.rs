//! Pedestrian: a dynamic rigid body the player walks on foot.
//!
//! Velocity is set directly each frame (arcade-style, no momentum).
//! Movement is relative to the camera yaw so walking "up" on screen moves
//! the character away from the camera.

use bevy::prelude::*;
use bevy_rapier3d::prelude::*;

use crate::{input::InputState, PedRef, PlayerMode};

/// Walk speed (m/s).
const WALK_SPEED: f32 = 4.0;
/// Run speed (m/s).
const RUN_SPEED: f32 = 8.0;
/// Pedestrian dimensions (meters).
const PED_W: f32 = 0.5;
const PED_H: f32 = 1.8;
const PED_D: f32 = 0.5;

/// Spawns the pedestrian next to the car.
pub fn spawn_pedestrian(world: &mut World) -> Entity {
    let ped = world
        .spawn((
            Mesh3d(Cuboid::new(PED_W, PED_H, PED_D).mesh().build()),
            MeshMaterial3d(StandardMaterial {
                base_color: Color::srgb(0.2, 0.4, 0.8),
                ..default()
            }),
            Transform::from_translation(Vec3::new(3.0, PED_H / 2.0 + 0.5, 0.0)),
            RigidBody::Dynamic,
            Velocity::zero(),
            Collider::cuboid(PED_W / 2.0, PED_H / 2.0, PED_D / 2.0),
            LockedAxes::TRANSLATION_LOCKED_X | LockedAxes::TRANSLATION_LOCKED_Z,
        ))
        .id();

    // Record the pedestrian entity for mode switching.
    if let Some(mut ped_ref) = world.get_resource_mut::<PedRef>() {
        ped_ref.entity = Some(ped);
    }

    ped
}

/// Moves the pedestrian based on input, relative to camera yaw.
pub fn move_pedestrian(
    input: Res<InputState>,
    mode: Res<PlayerMode>,
    camera_transform: Single<&Transform, With<crate::camera::CameraMarker>>,
    ped_ref: Res<PedRef>,
    mut velocities: Query<&mut Velocity>,
) {
    if *mode != PlayerMode::OnFoot {
        return;
    }
    let Some(ped_e) = ped_ref.entity else {
        return;
    };
    let Ok(mut vel) = velocities.get_mut(ped_e) else {
        return;
    };

    let speed = if input.run > 0.0 { RUN_SPEED } else { WALK_SPEED };

    // Camera forward projected onto the XZ plane.
    let cam_forward = camera_transform.rotation * Vec3::new(0.0, 0.0, -1.0);
    let cam_forward = Vec3::new(cam_forward.x, 0.0, cam_forward.z).normalize();
    let cam_right = Vec3::new(-cam_forward.z, 0.0, cam_forward.x);

    let mut move_dir = Vec3::ZERO;
    if input.move_up > 0.0 {
        move_dir += cam_forward;
    }
    if input.move_down > 0.0 {
        move_dir -= cam_forward;
    }
    if input.move_right > 0.0 {
        move_dir += cam_right;
    }
    if input.move_left > 0.0 {
        move_dir -= cam_right;
    }

    if move_dir.length_squared() > 0.0 {
        move_dir = move_dir.normalize() * speed;
    }

    vel.linear = Vec3::new(move_dir.x, vel.linear.y, move_dir.z);
}

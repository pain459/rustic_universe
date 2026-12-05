//! Third-person camera: follows the active entity (car or pedestrian)
//! with a smooth offset and look-at.

use bevy::prelude::*;

use crate::{PlayerMode, PlayerControlled};

/// Marker for the main camera.
#[derive(Component)]
pub struct CameraMarker;

/// Camera offset behind the target (in target-local space).
const CAM_OFFSET: Vec3 = Vec3::new(0.0, 6.0, -10.0);
/// Smoothing factor for position (0..1, higher = snappier).
const POS_SMOOTH: f32 = 0.15;
/// Smoothing factor for the look-at target.
const LOOK_SMOOTH: f32 = 0.2;

/// Spawns the camera.
pub fn spawn_camera(world: &mut World) {
    spawn_camera_inner(&mut world.commands());
}

/// Inner spawn function (not a system).
pub fn spawn_camera_inner(commands: &mut Commands) {
    commands
        .spawn((
            Camera3d::default(),
            CameraMarker,
            Transform::from_translation(CAM_OFFSET),
        ));
}

/// Updates the camera to follow the player-controlled entity.
pub fn update_camera(
    _mode: Res<PlayerMode>,
    mut cameras: Query<&mut Transform, (With<CameraMarker>, Without<bevy::ecs::resource::IsResource>)>,
    targets: Query<&Transform, (With<PlayerControlled>, Without<bevy::ecs::resource::IsResource>)>,
) {
    let Ok(mut cam_tf) = cameras.single_mut() else {
        return;
    };
    let Ok(target_tf) = targets.single() else {
        return;
    };

    // Desired camera position: target + offset (world space).
    let desired_pos = target_tf.translation + CAM_OFFSET;
    let desired_look = target_tf.translation;

    // Smooth position.
    cam_tf.translation = cam_tf.translation.lerp(desired_pos, POS_SMOOTH);

    // Smooth look-at by rotating toward the target.
    let to_target = desired_look - cam_tf.translation;
    if to_target.length_squared() > 0.01 {
        // In bevy 0.20, use Quat::from_rotation_arc or similar.
        let desired_quat = Quat::from_rotation_arc(Vec3::Z, to_target.normalize());
        cam_tf.rotation = cam_tf.rotation.slerp(desired_quat, LOOK_SMOOTH);
    }
}

//! Input handling: keyboard state and mode switching (on-foot / driving).

use bevy::prelude::*;

use crate::{Driving, LastCarTransform, OnFoot, PlayerControlled, PlayerMode};

/// Accumulated input state, written each frame by `read_input` and read
/// by the movement systems.
#[derive(Resource, Default, Debug, Clone, Copy)]
pub struct InputState {
    /// 1.0 when W / Up is held.
    pub throttle: f32,
    /// 1.0 when S / Down is held.
    pub brake: f32,
    /// +1.0 when D / Right, -1.0 when A / Left, 0 otherwise.
    pub steer: f32,
    /// 1.0 when W / Up is held (on-foot forward).
    pub move_up: f32,
    /// 1.0 when S / Down is held (on-foot backward).
    pub move_down: f32,
    /// 1.0 when D / Right is held (on-foot strafe right).
    pub move_right: f32,
    /// 1.0 when A / Left is held (on-foot strafe left).
    pub move_left: f32,
    /// 1.0 when Shift is held (run).
    pub run: f32,
}

/// Reads keyboard state into the InputState resource.
pub fn read_input(input: Res<ButtonInput<KeyCode>>, mut state: ResMut<InputState>) {
    state.throttle = if input.pressed(KeyCode::KeyW) || input.pressed(KeyCode::ArrowUp) {
        1.0
    } else {
        0.0
    };
    state.brake = if input.pressed(KeyCode::KeyS) || input.pressed(KeyCode::ArrowDown) {
        1.0
    } else {
        0.0
    };
    state.steer = if input.pressed(KeyCode::KeyD) || input.pressed(KeyCode::ArrowRight) {
        1.0
    } else if input.pressed(KeyCode::KeyA) || input.pressed(KeyCode::ArrowLeft) {
        -1.0
    } else {
        0.0
    };
    state.move_up = state.throttle;
    state.move_down = state.brake;
    state.move_right = if input.pressed(KeyCode::KeyD) { 1.0 } else { 0.0 };
    state.move_left = if input.pressed(KeyCode::KeyA) { 1.0 } else { 0.0 };
    state.run = if input.pressed(KeyCode::ShiftLeft) || input.pressed(KeyCode::ShiftRight) {
        1.0
    } else {
        0.0
    };
}

/// Handles the F key to toggle between on-foot and driving.
///
/// When entering driving: the player-controlled marker moves to the car.
/// When entering on-foot: the marker moves to the pedestrian, who
/// teleports to the side of the car.
pub fn handle_mode_switch(
    input: Res<ButtonInput<KeyCode>>,
    mode: Res<PlayerMode>,
    mut mode_w: ResMut<PlayerMode>,
    car_ref: Res<crate::CarRef>,
    ped_ref: Res<crate::PedRef>,
    mut last_car: ResMut<LastCarTransform>,
    mut commands: Commands,
    car_tf: Single<&Transform, (With<crate::CarRef>, Without<crate::PedRef>, Without<bevy::ecs::resource::IsResource>)>,
    ped_tf: Single<&Transform, (With<crate::PedRef>, Without<bevy::ecs::resource::IsResource>)>,
) {
    if !input.just_pressed(KeyCode::KeyF) {
        return;
    }

    let Some(car_e) = car_ref.entity else {
        return;
    };
    let Some(ped_e) = ped_ref.entity else {
        return;
    };

    match *mode {
        PlayerMode::OnFoot => {
            // Enter the car: record its transform, move the marker to the car.
            last_car.translation = car_tf.translation;
            last_car.rotation = car_tf.rotation;
            commands.entity(car_e).insert((PlayerControlled, Driving));
            commands.entity(ped_e).remove::<PlayerControlled>();
            *mode_w = PlayerMode::Driving;
        }
        PlayerMode::Driving => {
            // Exit the car: teleport the pedestrian to the side of the car.
            let side = car_tf.rotation * Vec3::new(1.5, 0.0, 0.0);
            let ped_pos = car_tf.translation + side + Vec3::new(0.0, 0.9, 0.0);
            // Use Commands to defer the transform change (avoids ECS conflict).
            commands.entity(ped_e).insert(Transform::from_translation(ped_pos));
            commands.entity(ped_e).insert((PlayerControlled, OnFoot));
            commands.entity(car_e).remove::<PlayerControlled>();
            *mode_w = PlayerMode::OnFoot;
        }
    }
}

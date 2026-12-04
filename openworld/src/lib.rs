//! openworld — GTA-style open-world prototype.
//!
//! A drivable car and a pedestrian share a procedurally generated low-poly
//! city block. The player switches between on-foot and in-car with the F
//! key. A third-person camera follows the active entity.
//!
//! Stack: bevy 0.20 (ECS + wgpu rendering) + bevy_rapier3d 0.37 (physics).

pub mod camera;
pub mod car;
pub mod city;
pub mod input;
pub mod pedestrian;
pub mod world;

use bevy::prelude::*;
use bevy_rapier3d::prelude::*;

/// Marker: the entity the player is currently controlling.
#[derive(Component)]
pub struct PlayerControlled;

/// Marker: the player is on foot (pedestrian mode).
#[derive(Component)]
pub struct OnFoot;

/// Marker: the player is driving (in-car mode).
#[derive(Component)]
pub struct Driving;

/// Which mode the player is in. Drives camera + input routing.
#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum PlayerMode {
    #[default]
    OnFoot,
    Driving,
}

/// The car entity, so the pedestrian can find it on mode switch.
#[derive(Resource, Default)]
pub struct CarRef {
    pub entity: Option<Entity>,
}

/// The pedestrian entity, so the car can find it on mode switch.
#[derive(Resource, Default)]
pub struct PedRef {
    pub entity: Option<Entity>,
}

/// World-space position of the car, recorded on mode switch.
#[derive(Resource, Default)]
pub struct LastCarTransform {
    pub translation: Vec3,
    pub rotation: Quat,
}

pub fn app() -> App {
    let mut app = App::new();

    app.add_plugins(
        DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "openworld".into(),
                resolution: (1280.0, 720.0).into(),
                ..default()
            }),
            ..default()
        }),
    );

    // Physics
    app.add_plugins(
        RapierPhysicsPlugin::new(RapierConfiguration {
            gravity: Vec3::new(0.0, -9.81, 0.0),
            ..default()
        })
        .build(),
    );

    // State
    app.init_resource::<PlayerMode>()
        .init_resource::<CarRef>()
        .init_resource::<PedRef>()
        .init_resource::<LastCarTransform>()
        .init_resource::<input::InputState>();

    // Startup: build the world, then the actors, then the camera.
    app.add_systems(
        Startup,
        (
            city::spawn_city,
            car::spawn_car,
            pedestrian::spawn_pedestrian,
            camera::spawn_camera,
        )
            .chain(),
    );

    // Per-frame: read input, then simulate, then update the camera.
    app.add_systems(
        Update,
        (
            input::read_input,
            input::handle_mode_switch,
            car::drive_car,
            pedestrian::move_pedestrian,
            camera::update_camera,
        )
            .chain(),
    );

    app
}

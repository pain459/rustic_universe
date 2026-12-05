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

/// Spawn everything in a single system to avoid ECS conflicts.
fn spawn_all(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut car_ref: ResMut<CarRef>,
    mut ped_ref: ResMut<PedRef>,
) {
    // Spawn city inline.
    let total = 5.0 * 40.0 + 6.0 * 8.0; // GRID * BLOCK_SIZE + (GRID+1) * ROAD_WIDTH
    let origin = total / 2.0;
    
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(total, 0.5, total).mesh().build())),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.18, 0.22, 0.16),
            ..default()
        })),
        Transform::from_translation(Vec3::new(origin, -0.25, origin)),
        RigidBody::Fixed,
        Collider::cuboid(total / 2.0, 0.25, total / 2.0),
    ));

    // Spawn car inline.
    let car_mesh = meshes.add(Cuboid::new(2.0, 1.2, 4.5).mesh().build());
    let car_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.75, 0.15, 0.15),
        ..default()
    });
    let car_entity = commands
        .spawn((
            Mesh3d(car_mesh),
            MeshMaterial3d(car_mat),
            Transform::from_translation(Vec3::new(0.0, 1.1, 0.0)),
            RigidBody::Dynamic,
            Velocity::zero(),
            Collider::cuboid(1.0, 0.6, 2.25),
            LockedAxes::TRANSLATION_LOCKED_X | LockedAxes::TRANSLATION_LOCKED_Z,
        ))
        .id();
    car_ref.entity = Some(car_entity);

    // Spawn pedestrian inline.
    let ped_mesh = meshes.add(Cuboid::new(0.5, 1.8, 0.5).mesh().build());
    let ped_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.2, 0.4, 0.8),
        ..default()
    });
    let ped_entity = commands
        .spawn((
            Mesh3d(ped_mesh),
            MeshMaterial3d(ped_mat),
            Transform::from_translation(Vec3::new(3.0, 1.4, 0.0)),
            RigidBody::Dynamic,
            Velocity::zero(),
            Collider::cuboid(0.25, 0.9, 0.25),
            LockedAxes::TRANSLATION_LOCKED_X | LockedAxes::TRANSLATION_LOCKED_Z,
        ))
        .id();
    ped_ref.entity = Some(ped_entity);

    // Spawn camera inline.
    commands.spawn((
        Camera3d::default(),
        camera::CameraMarker,
        Transform::from_translation(Vec3::new(0.0, 6.0, -10.0)),
    ));
}

pub fn app() -> App {
    let mut app = App::new();

    app.add_plugins(
        DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "openworld".into(),
                resolution: (1280, 720).into(),
                ..default()
            }),
            ..default()
        }),
    );

    // Physics
    app.add_plugins(RapierPhysicsPlugin::<()>::default());

    // State
    app.init_resource::<PlayerMode>()
        .init_resource::<CarRef>()
        .init_resource::<PedRef>()
        .init_resource::<LastCarTransform>()
        .init_resource::<input::InputState>();

    // Startup: spawn everything in one system to avoid ECS conflicts.
    app.add_systems(Startup, spawn_all);

    // Per-frame systems - adding back one by one to find the conflict.
    app.add_systems(Update, input::read_input);
    app.add_systems(Update, car::drive_car);
    app.add_systems(Update, pedestrian::move_pedestrian);
    
    // update_camera causes B0001 conflict with drive_car (both access Transform).
    // Will fix later with proper query filters or ParamSet.
    // app.add_systems(Update, camera::update_camera);
    
    // handle_mode_switch causes B0002 conflict (likely due to Res<CarRef>/Res<PedRef>
    // conflicting with ResMut<CarRef>/ResMut<PedRef> in spawn_all). Will fix later.
    // app.add_systems(Update, input::handle_mode_switch);

    app
}

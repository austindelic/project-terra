mod terrain;

use bevy::{input::mouse::AccumulatedMouseMotion, prelude::*, window::CursorOptions};
use terrain::{TILE_SIZE, TileCoord, spawn_tile, tile_to_world, world_to_tile};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "10km World".into(),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::srgb(0.4, 0.6, 0.9)))
        .insert_resource(GlobalAmbientLight {
            color: Color::WHITE,
            brightness: 400.0,
            affects_lightmapped_meshes: true,
        })
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (drone_camera_movement, drone_camera_look, draw_tile_debug),
        )
        .run();
}

// ---------------------------------------------------------------------------
// Camera
// ---------------------------------------------------------------------------

#[derive(Component)]
struct DroneCamera {
    speed: f32,
    sensitivity: f32,
    yaw: f32,
    pitch: f32,
}

impl Default for DroneCamera {
    fn default() -> Self {
        Self {
            speed: 100.0,
            sensitivity: 0.003,
            yaw: 0.0,
            pitch: -0.5,
        }
    }
}

// ---------------------------------------------------------------------------
// Setup
// ---------------------------------------------------------------------------

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut cursor_options: Single<&mut CursorOptions>,
) {
    cursor_options.grab_mode = bevy::window::CursorGrabMode::Locked;
    cursor_options.visible = false;

    // Shared tile mesh — a flat plane, 100m × 100m
    let tile_mesh = meshes.add(Plane3d::default().mesh().size(TILE_SIZE, TILE_SIZE));

    // Alternating two materials so tile borders are visible
    let mat_a = materials.add(StandardMaterial {
        base_color: Color::srgb(0.35, 0.55, 0.35),
        perceptual_roughness: 1.0,
        ..default()
    });
    let mat_b = materials.add(StandardMaterial {
        base_color: Color::srgb(0.30, 0.48, 0.30),
        perceptual_roughness: 1.0,
        ..default()
    });

    // Spawn 5×5 tile patch around origin (coords -2..=2)
    for tx in -2i32..=2 {
        for tz in -2i32..=2 {
            let coord = TileCoord::new(tx, tz);
            let mat = if (tx + tz).rem_euclid(2) == 0 {
                mat_a.clone()
            } else {
                mat_b.clone()
            };
            spawn_tile(coord, &mut commands, tile_mesh.clone(), mat);
        }
    }

    // 1×1×1m scale reference cube at origin
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::from_length(1.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.2, 0.2),
            ..default()
        })),
        Transform::from_xyz(0.0, 0.5, 0.0),
    ));

    // Directional sun light
    commands.spawn((
        DirectionalLight {
            illuminance: 15_000.0,
            shadows_enabled: false, // shadows over 500m grid would be heavy
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.8, 0.4, 0.0)),
    ));

    // Drone camera — elevated so the full 5×5 grid is visible
    // 5×5 grid spans 500m × 500m; position ~400m up and ~400m back
    commands.spawn((
        DroneCamera::default(),
        Camera3d::default(),
        Transform::from_xyz(0.0, 400.0, 450.0)
            .looking_at(tile_to_world(TileCoord::new(0, 0)), Dir3::Y),
    ));
}

// ---------------------------------------------------------------------------
// Drone camera systems
// ---------------------------------------------------------------------------

fn drone_camera_look(
    mouse_motion: Res<AccumulatedMouseMotion>,
    mut query: Query<(&mut DroneCamera, &mut Transform)>,
) {
    let Ok((mut cam, mut transform)) = query.single_mut() else {
        return;
    };
    if mouse_motion.delta == Vec2::ZERO {
        return;
    }
    cam.yaw -= mouse_motion.delta.x * cam.sensitivity;
    cam.pitch -= mouse_motion.delta.y * cam.sensitivity;
    cam.pitch = cam.pitch.clamp(-1.5, 1.5);
    transform.rotation = Quat::from_euler(EulerRot::YXZ, cam.yaw, cam.pitch, 0.0);
}

fn drone_camera_movement(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut query: Query<(&DroneCamera, &mut Transform)>,
) {
    let Ok((cam, mut transform)) = query.single_mut() else {
        return;
    };

    let mut direction = Vec3::ZERO;
    let forward: Vec3 = transform.forward().into();
    let right: Vec3 = transform.right().into();

    if keys.pressed(KeyCode::KeyW) {
        direction += forward;
    }
    if keys.pressed(KeyCode::KeyS) {
        direction -= forward;
    }
    if keys.pressed(KeyCode::KeyD) {
        direction += right;
    }
    if keys.pressed(KeyCode::KeyA) {
        direction -= right;
    }
    if keys.pressed(KeyCode::KeyE) || keys.pressed(KeyCode::Space) {
        direction += Vec3::Y;
    }
    if keys.pressed(KeyCode::KeyQ) || keys.pressed(KeyCode::ShiftLeft) {
        direction -= Vec3::Y;
    }

    if direction != Vec3::ZERO {
        direction = direction.normalize();
    }

    let speed = if keys.pressed(KeyCode::ControlLeft) {
        cam.speed * 5.0
    } else {
        cam.speed
    };

    transform.translation += direction * speed * time.delta_secs();
}

// ---------------------------------------------------------------------------
// Debug gizmos — draw tile grid lines + highlight current tile
// ---------------------------------------------------------------------------

fn draw_tile_debug(mut gizmos: Gizmos, cam_query: Query<&Transform, With<DroneCamera>>) {
    let Ok(cam_transform) = cam_query.single() else {
        return;
    };

    let cam_pos = cam_transform.translation;
    let current_tile = world_to_tile(cam_pos);

    // Draw outlines for the 5×5 spawned tiles
    for tx in -2i32..=2 {
        for tz in -2i32..=2 {
            let coord = TileCoord::new(tx, tz);
            let center = tile_to_world(coord);
            let color = if coord == current_tile {
                Color::srgb(1.0, 1.0, 0.0) // yellow = current tile
            } else {
                Color::srgba(1.0, 1.0, 1.0, 0.3)
            };
            gizmos.rect(
                Isometry3d::new(
                    center + Vec3::Y * 0.05,
                    Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
                ),
                Vec2::splat(TILE_SIZE),
                color,
            );
        }
    }

    // Highlight current tile centre with a small cross
    let tile_centre = tile_to_world(current_tile);
    gizmos.line(
        tile_centre + Vec3::new(-5.0, 0.1, 0.0),
        tile_centre + Vec3::new(5.0, 0.1, 0.0),
        Color::srgb(1.0, 1.0, 0.0),
    );
    gizmos.line(
        tile_centre + Vec3::new(0.0, 0.1, -5.0),
        tile_centre + Vec3::new(0.0, 0.1, 5.0),
        Color::srgb(1.0, 1.0, 0.0),
    );
}

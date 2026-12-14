use bevy::prelude::*;

/// Marcador del jugador controlable.
#[derive(Component)]
pub struct Player;

/// Velocidades de movimiento del jugador (m/s).
#[derive(Resource)]
pub struct PlayerMovementSettings {
    pub walk_speed: f32,
    pub run_speed: f32,
    pub turn_speed: f32,
}

impl Default for PlayerMovementSettings {
    fn default() -> Self {
        Self {
            walk_speed: 3.5,
            run_speed: 6.5,
            turn_speed: 10.0,
        }
    }
}

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerMovementSettings>()
            .add_systems(Startup, spawn_player)
            .add_systems(Update, move_player);
    }
}

/// Crea el avatar del jugador (capsula simple como placeholder).
/// Mas adelante se reemplazara por un modelo 3D importado.
fn spawn_player(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let body_mesh = meshes.add(Capsule3d::new(0.35, 1.2));
    let head_mesh = meshes.add(Sphere::new(0.28));
    let body_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.2, 0.45, 0.85),
        perceptual_roughness: 0.6,
        metallic: 0.05,
        ..default()
    });
    let head_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.82, 0.72),
        perceptual_roughness: 0.7,
        ..default()
    });

    // Entidad raiz del jugador (controla posicion y orientacion).
    commands
        .spawn((
            Player,
            Name::new("Player"),
            SpatialBundle {
                transform: Transform::from_xyz(0.0, 0.0, 0.0),
                ..default()
            },
        ))
        .with_children(|parent| {
            // Cuerpo
            parent.spawn((
                Name::new("PlayerBody"),
                PbrBundle {
                    mesh: body_mesh,
                    material: body_material,
                    transform: Transform::from_xyz(0.0, 0.95, 0.0),
                    ..default()
                },
            ));
            // Cabeza
            parent.spawn((
                Name::new("PlayerHead"),
                PbrBundle {
                    mesh: head_mesh,
                    material: head_material,
                    transform: Transform::from_xyz(0.0, 1.85, 0.0),
                    ..default()
                },
            ));
        });
}

/// Movimiento basico en el plano XZ con WASD.
/// El movimiento es relativo a la orientacion de la camara (eje yaw).
fn move_player(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    settings: Res<PlayerMovementSettings>,
    camera_q: Query<&Transform, (With<crate::game::camera::MainCamera>, Without<Player>)>,
    mut player_q: Query<&mut Transform, With<Player>>,
) {
    let Ok(mut player_transform) = player_q.get_single_mut() else {
        return;
    };
    let Ok(camera_transform) = camera_q.get_single() else {
        return;
    };

    let mut input_dir = Vec3::ZERO;
    if keys.pressed(KeyCode::KeyW) {
        input_dir.z -= 1.0;
    }
    if keys.pressed(KeyCode::KeyS) {
        input_dir.z += 1.0;
    }
    if keys.pressed(KeyCode::KeyA) {
        input_dir.x -= 1.0;
    }
    if keys.pressed(KeyCode::KeyD) {
        input_dir.x += 1.0;
    }

    if input_dir.length_squared() == 0.0 {
        return;
    }
    input_dir = input_dir.normalize();

    // Tomar solo yaw de la camara para mover relativo a la vista.
    let (yaw, _, _) = camera_transform.rotation.to_euler(EulerRot::YXZ);
    let yaw_rot = Quat::from_rotation_y(yaw);
    let move_dir = yaw_rot * input_dir;

    let speed = if keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight) {
        settings.run_speed
    } else {
        settings.walk_speed
    };

    let delta = move_dir * speed * time.delta_seconds();
    player_transform.translation += delta;

    // Limites simples para mantenerse dentro del gimnasio (20x20, paredes en +/-10).
    let limit = 9.0;
    player_transform.translation.x = player_transform.translation.x.clamp(-limit, limit);
    player_transform.translation.z = player_transform.translation.z.clamp(-limit, limit);

    // Girar suavemente el personaje hacia la direccion de movimiento.
    let target_rot = Quat::from_rotation_y(move_dir.x.atan2(move_dir.z));
    player_transform.rotation = player_transform
        .rotation
        .slerp(target_rot, settings.turn_speed * time.delta_seconds());
}

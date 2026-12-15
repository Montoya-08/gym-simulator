use bevy::prelude::*;

use crate::game::character::{CharacterMotion, MALE_START_POSITION};
use crate::game::gym::GymObstacles;
use crate::game::gym::interaction::MachineInteraction;
use crate::game::{GameUiState, UiScreen};

/// Marcador del jugador controlable. Se transfiere entre los dos avatares
/// cuando se pulsa `C`; el sistema de camara y este modulo siguen leyendo el
/// mismo componente, por lo que no se rompe ningun sistema anterior.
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

/// Crea la raiz del avatar controlable en la posicion inicial del hombre del
/// prototipo `gym3d.html` (x = -1.5). El modelo 3D riggeado se cuelga de esta
/// entidad desde `character.rs`, sustituyendo la capsula placeholder de la
/// Fase 1 sin eliminar el marcador `Player` ni su logica de movimiento.
pub(crate) fn spawn_player(mut commands: Commands) {
    commands.spawn((
        Player,
        CharacterMotion::default(),
        Name::new("MaleAvatar"),
        SpatialBundle {
            transform: Transform::from_translation(MALE_START_POSITION),
            ..default()
        },
    ));
}

/// Movimiento basico en el plano XZ con flechas o WASD.
/// El movimiento es relativo a la orientacion de la camara (eje yaw).
/// Ademas publica `CharacterMotion` para que el sistema de animaciones sepa
/// cuando caminar, correr o quedarse en reposo.
fn move_player(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    settings: Res<PlayerMovementSettings>,
    camera_q: Query<&Transform, (With<crate::game::camera::MainCamera>, Without<Player>)>,
    mut player_q: Query<(&mut Transform, &mut CharacterMotion), With<Player>>,
    obstacles: Res<GymObstacles>,
    interaction: Res<MachineInteraction>,
    ui: Res<GameUiState>,
) {
    let Ok((mut player_transform, mut motion)) = player_q.get_single_mut() else {
        return;
    };
    if ui.screen != UiScreen::Playing {
        motion.moving = false;
        motion.running = false;
        motion.speed = 0.0;
        return;
    }
    let Ok(camera_transform) = camera_q.get_single() else {
        return;
    };

    // Si el jugador está usando una máquina, no se permite caminar fuera de ella.
    if interaction.using.is_some() {
        motion.moving = false;
        motion.running = false;
        motion.speed = 0.0;
        return;
    }

    let mut input_dir = Vec3::ZERO;
    if keys.pressed(KeyCode::ArrowUp) || keys.pressed(KeyCode::KeyW) {
        input_dir.z -= 1.0;
    }
    if keys.pressed(KeyCode::ArrowDown) || keys.pressed(KeyCode::KeyS) {
        input_dir.z += 1.0;
    }
    if keys.pressed(KeyCode::ArrowLeft) || keys.pressed(KeyCode::KeyA) {
        input_dir.x -= 1.0;
    }
    if keys.pressed(KeyCode::ArrowRight) || keys.pressed(KeyCode::KeyD) {
        input_dir.x += 1.0;
    }

    if input_dir.length_squared() == 0.0 {
        motion.moving = false;
        motion.running = false;
        motion.speed = 0.0;
        return;
    }
    input_dir = input_dir.normalize();

    // Tomar solo yaw de la camara para mover relativo a la vista.
    let (yaw, _, _) = camera_transform.rotation.to_euler(EulerRot::YXZ);
    let yaw_rot = Quat::from_rotation_y(yaw);
    let move_dir = yaw_rot * input_dir;

    let running = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    let speed = if running {
        settings.run_speed
    } else {
        settings.walk_speed
    };

    let delta = move_dir * speed * time.delta_seconds();
    let proposed = player_transform.translation + delta;

    // Resolver colisiones con obstaculos registrados (maquinas, casilleros, etc.).
    let resolved = obstacles.resolve(proposed, 0.35);
    player_transform.translation = resolved;

    // Limites simples para mantenerse dentro del gimnasio (20x20, paredes en +/-10).
    let limit = 9.0;
    player_transform.translation.x = player_transform.translation.x.clamp(-limit, limit);
    player_transform.translation.z = player_transform.translation.z.clamp(-limit, limit);

    // Girar suavemente el personaje hacia la direccion de movimiento.
    let target_rot = Quat::from_rotation_y(move_dir.x.atan2(move_dir.z));
    player_transform.rotation = player_transform
        .rotation
        .slerp(target_rot, settings.turn_speed * time.delta_seconds());

    motion.moving = true;
    motion.running = running;
    motion.speed = speed;
}

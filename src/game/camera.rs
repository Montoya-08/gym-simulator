use bevy::input::mouse::{MouseMotion, MouseWheel};
use bevy::prelude::*;

use crate::game::{GameUiState, UiScreen};
use crate::game::player::Player;

/// Marcador de la camara principal en tercera persona.
#[derive(Component)]
pub struct MainCamera;

/// Configuracion de la camara orbital en tercera persona.
#[derive(Resource)]
pub struct ThirdPersonCameraSettings {
    pub distance: f32,
    pub min_distance: f32,
    pub max_distance: f32,
    pub pitch: f32,
    pub min_pitch: f32,
    pub max_pitch: f32,
    pub yaw: f32,
    pub sensitivity: f32,
    pub zoom_speed: f32,
    pub follow_smoothness: f32,
    pub pivot_height: f32,
}

impl Default for ThirdPersonCameraSettings {
    fn default() -> Self {
        Self {
            distance: 7.0,
            min_distance: 2.5,
            max_distance: 32.0,
            pitch: -0.35, // mirando ligeramente hacia abajo
            min_pitch: -1.15,
            max_pitch: -0.06,
            yaw: 0.0,
            sensitivity: 0.005,
            zoom_speed: 1.0,
            follow_smoothness: 10.0,
            pivot_height: 1.4, // altura aproximada de hombros/cabeza
        }
    }
}

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ThirdPersonCameraSettings>()
            .add_systems(Startup, spawn_camera)
            .add_systems(Update, (orbit_camera_input, follow_player_camera).chain());
    }
}

fn spawn_camera(mut commands: Commands, settings: Res<ThirdPersonCameraSettings>) {
    let yaw_rot = Quat::from_rotation_y(settings.yaw);
    let pitch_rot = Quat::from_rotation_x(settings.pitch);
    let rotation = yaw_rot * pitch_rot;
    let offset = rotation * Vec3::new(0.0, 0.0, settings.distance);
    let pivot = Vec3::new(0.0, settings.pivot_height, 0.0);

    commands.spawn((
        MainCamera,
        Name::new("MainCamera"),
        Camera3dBundle {
            transform: Transform::from_translation(pivot + offset).looking_at(pivot, Vec3::Y),
            ..default()
        },
    ));
}

/// Orbita la camara con el boton izquierdo del mouse y hace zoom con la rueda.
fn orbit_camera_input(
    mut settings: ResMut<ThirdPersonCameraSettings>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    ui: Res<GameUiState>,
    mut motion_evr: EventReader<MouseMotion>,
    mut wheel_evr: EventReader<MouseWheel>,
) {
    if ui.screen != UiScreen::Playing {
        motion_evr.clear();
        wheel_evr.clear();
        return;
    }
    // Rotacion solo mientras se mantiene el boton izquierdo.
    if mouse_buttons.pressed(MouseButton::Left) {
        for ev in motion_evr.read() {
            settings.yaw -= ev.delta.x * settings.sensitivity;
            settings.pitch -= ev.delta.y * settings.sensitivity;
            settings.pitch = settings
                .pitch
                .clamp(settings.min_pitch, settings.max_pitch);
        }
    } else {
        // Consumir eventos para evitar acumulacion cuando no se usa.
        motion_evr.clear();
    }

    for ev in wheel_evr.read() {
        // En Bevy, y positivo suele ser "scroll up" (acercar).
        settings.distance -= ev.y * settings.zoom_speed;
        settings.distance = settings
            .distance
            .clamp(settings.min_distance, settings.max_distance);
    }
}

/// Sigue al jugador suavemente manteniendo el offset orbital.
fn follow_player_camera(
    time: Res<Time>,
    settings: Res<ThirdPersonCameraSettings>,
    player_q: Query<&Transform, (With<Player>, Without<MainCamera>)>,
    mut camera_q: Query<&mut Transform, (With<MainCamera>, Without<Player>)>,
) {
    let Ok(player_transform) = player_q.get_single() else {
        return;
    };
    let Ok(mut camera_transform) = camera_q.get_single_mut() else {
        return;
    };

    let pivot = player_transform.translation + Vec3::Y * settings.pivot_height;
    let yaw_rot = Quat::from_rotation_y(settings.yaw);
    let pitch_rot = Quat::from_rotation_x(settings.pitch);
    let rotation = yaw_rot * pitch_rot;
    let desired_pos = pivot + rotation * Vec3::new(0.0, 0.0, settings.distance);

    // Interpolacion exponencial suave para el seguimiento, evitando hundirse bajo el suelo.
    let t = (settings.follow_smoothness * time.delta_seconds()).min(1.0);
    camera_transform.translation = camera_transform.translation.lerp(desired_pos, t);
    camera_transform.translation.y = camera_transform.translation.y.max(0.45);
    camera_transform.look_at(pivot, Vec3::Y);
}

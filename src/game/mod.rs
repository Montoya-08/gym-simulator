use bevy::prelude::*;

pub mod camera;
pub mod character;
pub mod gym;
pub mod lighting;
pub mod player;

use camera::CameraPlugin;
use character::CharacterPlugin;
use gym::GymPlugin;
use lighting::LightingPlugin;
use player::PlayerPlugin;

/// Plugin principal del juego.
/// Agrupa todos los subsistemas de la Fase 1.
pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            LightingPlugin,
            GymPlugin,
            PlayerPlugin,
            CharacterPlugin,
            CameraPlugin,
        ))
        .add_systems(Startup, spawn_ui_hints);
    }
}

/// Marcador para el texto de ayuda en pantalla.
#[derive(Component)]
struct UiHint;

fn spawn_ui_hints(mut commands: Commands) {
    commands.spawn((
        TextBundle::from_sections([
            TextSection::new(
                "REAL GYM SIMULATOR 3D - Fase 2\n",
                TextStyle {
                    font_size: 22.0,
                    color: Color::WHITE,
                    ..default()
                },
            ),
            TextSection::new(
                "WASD: mover | Shift: correr | C: hombre/mujer | 1-6: reposo/caminar/correr/sentar/agarrar/maquina\n",
                TextStyle {
                    font_size: 16.0,
                    color: Color::srgb(0.9, 0.9, 0.9),
                    ..default()
                },
            ),
            TextSection::new(
                "Mouse der.: rotar camara | Rueda: zoom | ESC: salir",
                TextStyle {
                    font_size: 16.0,
                    color: Color::srgb(0.9, 0.9, 0.9),
                    ..default()
                },
            ),
        ])
        .with_style(Style {
            position_type: PositionType::Absolute,
            top: Val::Px(12.0),
            left: Val::Px(12.0),
            padding: UiRect::all(Val::Px(8.0)),
            ..default()
        })
        .with_background_color(Color::srgba(0.0, 0.0, 0.0, 0.45)),
        UiHint,
    ));
}

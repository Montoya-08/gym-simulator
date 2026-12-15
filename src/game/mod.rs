use bevy::app::AppExit;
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

/// Fuente UI con soporte completo de caracteres en español (tildes y ñ).
#[derive(Resource, Clone)]
pub struct UiFont(pub Handle<Font>);

/// Plugin principal del juego.
/// Agrupa todos los subsistemas del simulador.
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
        .add_systems(PreStartup, load_ui_font)
        .add_systems(Startup, spawn_ui_hints)
        .add_systems(Update, exit_on_escape);
    }
}

fn load_ui_font(mut commands: Commands, mut fonts: ResMut<Assets<Font>>) {
    let candidate_paths = [
        r"C:\Windows\Fonts\segoeui.ttf",
        r"C:\Windows\Fonts\arial.ttf",
        r"C:\Windows\Fonts\calibri.ttf",
        r"C:\Windows\Fonts\tahoma.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/System/Library/Fonts/Supplemental/Arial.ttf",
    ];

    for path in candidate_paths {
        if let Ok(bytes) = std::fs::read(path) {
            if let Ok(font) = Font::try_from_bytes(bytes) {
                commands.insert_resource(UiFont(fonts.add(font)));
                return;
            }
        }
    }

    commands.insert_resource(UiFont(Handle::default()));
}

/// Marcador para el texto de ayuda en pantalla.
#[derive(Component)]
struct UiHint;

fn spawn_ui_hints(mut commands: Commands, ui_font: Res<UiFont>) {
    let font = ui_font.0.clone();
    commands.spawn((
        TextBundle::from_sections([
            TextSection::new(
                "REAL GYM SIMULATOR 3D\n",
                TextStyle {
                    font: font.clone(),
                    font_size: 22.0,
                    color: Color::WHITE,
                },
            ),
            TextSection::new(
                "Flechas/WASD: mover | Shift: correr | C: hombre/mujer\n",
                TextStyle {
                    font: font.clone(),
                    font_size: 16.0,
                    color: Color::srgb(0.92, 0.94, 0.96),
                },
            ),
            TextSection::new(
                "TAB: seleccionar | E: seleccionar carga/salir | Clic: elegir carga o cámara | ENTER: confirmar | Rueda: zoom | ESC: salir",
                TextStyle {
                    font,
                    font_size: 16.0,
                    color: Color::srgb(0.92, 0.94, 0.96),
                },
            ),
        ])
        .with_style(Style {
            position_type: PositionType::Absolute,
            top: Val::Px(12.0),
            left: Val::Px(12.0),
            padding: UiRect::all(Val::Px(10.0)),
            ..default()
        })
        .with_background_color(Color::srgba(0.08, 0.14, 0.18, 0.68)),
        UiHint,
    ));
}

fn exit_on_escape(keys: Res<ButtonInput<KeyCode>>, mut exit: EventWriter<AppExit>) {
    if keys.just_pressed(KeyCode::Escape) {
        exit.send(AppExit::Success);
    }
}

use bevy::prelude::*;

/// Plugin de iluminacion y sombras.
/// Configura luz direccional (sol) y luz ambiental.
pub struct LightingPlugin;

impl Plugin for LightingPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(AmbientLight {
            color: Color::srgb(1.0, 0.97, 0.92),
            brightness: 350.0,
        })
        .add_systems(Startup, spawn_lighting);
    }
}

fn spawn_lighting(mut commands: Commands) {
    // Luz direccional con sombras (simula el sol entrando al gimnasio).
    commands.spawn((
        Name::new("SunLight"),
        DirectionalLightBundle {
            directional_light: DirectionalLight {
                color: Color::srgb(1.0, 0.96, 0.88),
                illuminance: 18_000.0,
                shadows_enabled: true,
                shadow_depth_bias: 0.02,
                shadow_normal_bias: 0.6,
                ..default()
            },
            transform: Transform::from_xyz(10.0, 18.0, 8.0).looking_at(Vec3::ZERO, Vec3::Y),
            ..default()
        },
    ));

    // Luz de relleno suave para evitar sombras totalmente negras.
    commands.spawn((
        Name::new("FillLight"),
        PointLightBundle {
            point_light: PointLight {
                color: Color::srgb(0.9, 0.95, 1.0),
                intensity: 250_000.0,
                range: 40.0,
                radius: 0.5,
                shadows_enabled: false,
                ..default()
            },
            transform: Transform::from_xyz(-6.0, 5.0, -4.0),
            ..default()
        },
    ));
}

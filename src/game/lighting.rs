use bevy::prelude::*;

/// Plugin de iluminacion y sombras.
/// Configura una iluminación cálida y luminosa estilo estudio cartoon (como en
/// `cartoon-gym-workout.jpg`), con luz solar entrando desde el ventanal y
/// relleno suave para realzar los colores y volúmenes redondeados.
pub struct LightingPlugin;

impl Plugin for LightingPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(AmbientLight {
            color: Color::srgb(1.0, 0.96, 0.92),
            brightness: 620.0,
        })
        .add_systems(Startup, spawn_lighting);
    }
}

fn spawn_lighting(mut commands: Commands) {
    // Luz direccional cálida simulando el ventanal lateral derecho del gimnasio.
    commands.spawn((
        Name::new("SunLight"),
        DirectionalLightBundle {
            directional_light: DirectionalLight {
                color: Color::srgb(1.0, 0.95, 0.88),
                illuminance: 14_000.0,
                shadows_enabled: true,
                shadow_depth_bias: 0.02,
                shadow_normal_bias: 0.5,
                ..default()
            },
            transform: Transform::from_xyz(11.0, 14.0, 6.0).looking_at(Vec3::ZERO, Vec3::Y),
            ..default()
        },
    ));

    // Luz de relleno cálida central para resaltar a los personajes al centro.
    commands.spawn((
        Name::new("CenterStudioLight"),
        PointLightBundle {
            point_light: PointLight {
                color: Color::srgb(1.0, 0.97, 0.94),
                intensity: 550_000.0,
                range: 24.0,
                radius: 0.8,
                shadows_enabled: false,
                ..default()
            },
            transform: Transform::from_xyz(0.0, 4.3, 1.5),
            ..default()
        },
    ));

    // Relleno frío suave desde el lado opuesto (luz de rebote celeste de pared).
    commands.spawn((
        Name::new("CoolBounceLight"),
        PointLightBundle {
            point_light: PointLight {
                color: Color::srgb(0.84, 0.95, 1.0),
                intensity: 340_000.0,
                range: 36.0,
                radius: 0.6,
                shadows_enabled: false,
                ..default()
            },
            transform: Transform::from_xyz(-6.5, 4.4, -2.0),
            ..default()
        },
    ));

    // Luces de acento sobre cada zona de entrenamiento.
    for (name, x, z, color) in [
        ("ZoneLightChest", -6.4, -7.2, Color::srgb(1.0, 0.96, 0.90)),
        ("ZoneLightBack", -2.2, -7.2, Color::srgb(1.0, 0.96, 0.90)),
        ("ZoneLightShoulders", 2.2, -7.2, Color::srgb(1.0, 0.96, 0.90)),
        ("ZoneLightArms", 6.4, -7.2, Color::srgb(1.0, 0.96, 0.90)),
        ("ZoneLightCardio", -6.2, 7.0, Color::srgb(0.94, 0.99, 1.0)),
        ("ZoneLightLegs", 0.0, 7.2, Color::srgb(0.96, 0.98, 1.0)),
        ("ZoneLightFreeWeights", 5.8, 7.0, Color::srgb(1.0, 0.97, 0.92)),
    ] {
        commands.spawn((
            Name::new(name),
            PointLightBundle {
                point_light: PointLight {
                    color,
                    intensity: 420_000.0,
                    range: 9.5,
                    radius: 0.4,
                    shadows_enabled: false,
                    ..default()
                },
                transform: Transform::from_xyz(x, 4.2, z),
                ..default()
            },
        ));
    }
}

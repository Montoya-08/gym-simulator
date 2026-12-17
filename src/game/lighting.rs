//! Sistema de iluminación del gimnasio.
//!
//! Configura iluminación cálida estilo estudio con sombras habilitadas,
//! luz dinámica que varía la intensidad para dar sensación de vida,
//! y reflectores de zona con sombras suaves.

use bevy::prelude::*;

/// Plugin de iluminación y sombras del gimnasio.
pub struct LightingPlugin;

impl Plugin for LightingPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(AmbientLight {
            color: Color::srgb(0.85, 0.88, 0.92),
            brightness: 120.0,
        })
        .insert_resource(LightingSettings {
            sun_intensity: 14_000.0,
            sun_color: Color::srgb(1.0, 0.95, 0.88),
            dynamic_cycle: true,
            cycle_speed: 0.5,
        })
        .add_systems(Startup, spawn_lighting)
        .add_systems(Update, update_dynamic_lighting);
    }
}

/// Ajustes de iluminación dinámica.
#[derive(Resource)]
pub struct LightingSettings {
    pub sun_intensity: f32,
    pub sun_color: Color,
    pub dynamic_cycle: bool,
    pub cycle_speed: f32,
}

/// Marcador para la luz direccional principal (sol/ventanal).
#[derive(Component)]
pub struct SunLight;

/// Marcador para la luz de relleno central.
#[derive(Component)]
pub struct CenterFillLight;

/// Luz de relleno frío desde el lado opuesto.
#[derive(Component)]
pub struct CoolBounceLight;

/// Luz de zona de entrenamiento.
#[derive(Component)]
pub struct ZoneLight;

fn spawn_lighting(
    mut commands: Commands,
    settings: Res<LightingSettings>,
) {
    // Luz direccional cálida simulando el ventanal lateral derecho del gimnasio.
    // Sombras habilitadas con bias optimizados para evitar acné de sombras.
    commands.spawn((
        Name::new("SunLight"),
        SunLight,
        DirectionalLightBundle {
            directional_light: DirectionalLight {
                color: settings.sun_color,
                illuminance: settings.sun_intensity,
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
        CenterFillLight,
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
        CoolBounceLight,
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

    // Luces de acento sobre cada zona de entrenamiento con sombras suaves.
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
            ZoneLight,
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

/// Sistema de iluminación dinámica: varia la intensidad y color del sol
/// suavemente para simular cambios de luz natural y dar sensación de vida.
fn update_dynamic_lighting(
    time: Res<Time>,
    settings: Res<LightingSettings>,
    mut sun_q: Query<&mut DirectionalLight, With<SunLight>>,
    mut ambient: ResMut<AmbientLight>,
) {
    if !settings.dynamic_cycle {
        return;
    }

    let t = time.elapsed_seconds() * settings.cycle_speed;
    // Variación suave de intensidad del sol entre 85% y 115%.
    let intensity_mod = 1.0 + 0.15 * t.sin();
    let new_intensity = settings.sun_intensity * intensity_mod;

    // Variación sutil de color del sol (más cálido en picos).
    let warmth = 0.03 * t.sin();
    let new_color = Color::srgb(
        (1.0 + warmth).clamp(0.8_f32, 1.1),
        (0.95 + warmth * 0.5).clamp(0.8_f32, 1.0),
        (0.88 + warmth * 0.2).clamp(0.7_f32, 1.0),
    );

    if let Ok(mut sun) = sun_q.get_single_mut() {
        sun.illuminance = new_intensity;
        sun.color = new_color;
    }

    // Luz ambiental responde suavemente al sol.
        ambient.brightness = 120.0 * (0.85 + 0.15 * intensity_mod);
}

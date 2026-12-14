use bevy::prelude::*;

/// Plugin que construye la escena inicial del gimnasio:
/// suelo, paredes, techo y algunos props placeholder.
/// Tambien prepara el punto de montaje para modelos 3D importados.
pub struct GymPlugin;

impl Plugin for GymPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (spawn_gym_shell, spawn_training_props, spawn_model_import_anchor));
    }
}

/// Dimensiones basicas del gimnasio (en metros).
const GYM_WIDTH: f32 = 20.0;
const GYM_DEPTH: f32 = 20.0;
const GYM_WALL_HEIGHT: f32 = 5.0;
const GYM_WALL_THICKNESS: f32 = 0.3;

fn spawn_gym_shell(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let floor_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.45, 0.46, 0.48),
        perceptual_roughness: 0.95,
        metallic: 0.02,
        ..default()
    });

    let wall_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.82, 0.82, 0.8),
        perceptual_roughness: 0.9,
        ..default()
    });

    let ceiling_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.92, 0.92, 0.92),
        perceptual_roughness: 1.0,
        ..default()
    });

    let accent_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.15, 0.35, 0.55),
        perceptual_roughness: 0.8,
        ..default()
    });

    // Suelo
    commands.spawn((
        Name::new("Floor"),
        PbrBundle {
            mesh: meshes.add(Plane3d::default().mesh().size(GYM_WIDTH, GYM_DEPTH)),
            material: floor_material.clone(),
            transform: Transform::from_xyz(0.0, 0.0, 0.0),
            ..default()
        },
    ));

    // Techo
    commands.spawn((
        Name::new("Ceiling"),
        PbrBundle {
            mesh: meshes.add(Cuboid::new(GYM_WIDTH, 0.2, GYM_DEPTH)),
            material: ceiling_material,
            transform: Transform::from_xyz(0.0, GYM_WALL_HEIGHT + 0.1, 0.0),
            ..default()
        },
    ));

    // Pared trasera (norte)
    commands.spawn((
        Name::new("WallNorth"),
        PbrBundle {
            mesh: meshes.add(Cuboid::new(GYM_WIDTH + GYM_WALL_THICKNESS * 2.0, GYM_WALL_HEIGHT, GYM_WALL_THICKNESS)),
            material: wall_material.clone(),
            transform: Transform::from_xyz(0.0, GYM_WALL_HEIGHT / 2.0, -GYM_DEPTH / 2.0 - GYM_WALL_THICKNESS / 2.0),
            ..default()
        },
    ));

    // Pared frontal (sur) con una "franja" de color (detalle visual simple)
    commands.spawn((
        Name::new("WallSouth"),
        PbrBundle {
            mesh: meshes.add(Cuboid::new(GYM_WIDTH + GYM_WALL_THICKNESS * 2.0, GYM_WALL_HEIGHT, GYM_WALL_THICKNESS)),
            material: wall_material.clone(),
            transform: Transform::from_xyz(0.0, GYM_WALL_HEIGHT / 2.0, GYM_DEPTH / 2.0 + GYM_WALL_THICKNESS / 2.0),
            ..default()
        },
    ));
    // Franja decorativa en pared frontal
    commands.spawn((
        Name::new("WallSouthAccent"),
        PbrBundle {
            mesh: meshes.add(Cuboid::new(6.0, 1.0, 0.05)),
            material: accent_material.clone(),
            transform: Transform::from_xyz(0.0, 2.5, GYM_DEPTH / 2.0 - 0.01),
            ..default()
        },
    ));

    // Pared izquierda (oeste)
    commands.spawn((
        Name::new("WallWest"),
        PbrBundle {
            mesh: meshes.add(Cuboid::new(GYM_WALL_THICKNESS, GYM_WALL_HEIGHT, GYM_DEPTH)),
            material: wall_material.clone(),
            transform: Transform::from_xyz(-GYM_WIDTH / 2.0 - GYM_WALL_THICKNESS / 2.0, GYM_WALL_HEIGHT / 2.0, 0.0),
            ..default()
        },
    ));

    // Pared derecha (este)
    commands.spawn((
        Name::new("WallEast"),
        PbrBundle {
            mesh: meshes.add(Cuboid::new(GYM_WALL_THICKNESS, GYM_WALL_HEIGHT, GYM_DEPTH)),
            material: wall_material,
            transform: Transform::from_xyz(GYM_WIDTH / 2.0 + GYM_WALL_THICKNESS / 2.0, GYM_WALL_HEIGHT / 2.0, 0.0),
            ..default()
        },
    ));

    // Franja de color en pared norte
    commands.spawn((
        Name::new("WallNorthAccent"),
        PbrBundle {
            mesh: meshes.add(Cuboid::new(6.0, 1.0, 0.05)),
            material: accent_material,
            transform: Transform::from_xyz(0.0, 2.5, -GYM_DEPTH / 2.0 + 0.01),
            ..default()
        },
    ));
}

/// Props simples para dar contexto visual al gimnasio.
/// Son placeholders que luego se pueden reemplazar por modelos glTF.
fn spawn_training_props(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mat_metal = materials.add(StandardMaterial {
        base_color: Color::srgb(0.35, 0.36, 0.4),
        metallic: 0.8,
        perceptual_roughness: 0.35,
        ..default()
    });
    let mat_rubber = materials.add(StandardMaterial {
        base_color: Color::srgb(0.08, 0.08, 0.08),
        metallic: 0.05,
        perceptual_roughness: 0.9,
        ..default()
    });
    let mat_bench = materials.add(StandardMaterial {
        base_color: Color::srgb(0.7, 0.15, 0.15),
        perceptual_roughness: 0.7,
        ..default()
    });
    let mat_wood = materials.add(StandardMaterial {
        base_color: Color::srgb(0.55, 0.38, 0.2),
        perceptual_roughness: 0.8,
        ..default()
    });

    // "Banco" simple
    commands.spawn((
        Name::new("BenchPlaceholder"),
        PbrBundle {
            mesh: meshes.add(Cuboid::new(1.2, 0.15, 0.5)),
            material: mat_bench.clone(),
            transform: Transform::from_xyz(-4.0, 0.45, -2.0),
            ..default()
        },
    ));
    // Patas del banco
    for (x, z) in [(-0.5, -0.2), (0.5, -0.2), (-0.5, 0.2), (0.5, 0.2)] {
        commands.spawn((
            Name::new("BenchLeg"),
            PbrBundle {
                mesh: meshes.add(Cuboid::new(0.08, 0.45, 0.08)),
                material: mat_metal.clone(),
                transform: Transform::from_xyz(-4.0 + x, 0.225, -2.0 + z),
                ..default()
            },
        ));
    }

    // "Rack" simple (dos postes y una barra)
    for x_offset in [-0.8_f32, 0.8_f32] {
        commands.spawn((
            Name::new("RackPost"),
            PbrBundle {
                mesh: meshes.add(Cuboid::new(0.12, 2.2, 0.12)),
                material: mat_metal.clone(),
                transform: Transform::from_xyz(4.0 + x_offset, 1.1, -3.5),
                ..default()
            },
        ));
    }
    commands.spawn((
        Name::new("RackBar"),
        PbrBundle {
            mesh: meshes.add(Cylinder::new(0.05, 1.8)),
            material: mat_metal.clone(),
            transform: Transform::from_xyz(4.0, 1.6, -3.5).with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
            ..default()
        },
    ));

    // Discos de goma (placeholders)
    for (i, x) in [-0.9_f32, 0.9_f32].into_iter().enumerate() {
        commands.spawn((
            Name::new(format!("RackPlate{}", i)),
            PbrBundle {
                mesh: meshes.add(Cylinder::new(0.35, 0.08)),
                material: mat_rubber.clone(),
                transform: Transform::from_xyz(4.0 + x, 1.6, -3.5).with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
                ..default()
            },
        ));
    }

    // Colchoneta / zona de estiramiento
    commands.spawn((
        Name::new("MatPlaceholder"),
        PbrBundle {
            mesh: meshes.add(Cuboid::new(2.0, 0.05, 1.0)),
            material: mat_wood,
            transform: Transform::from_xyz(-4.0, 0.025, 4.0),
            ..default()
        },
    ));

    // Mancuernas simples
    for (i, pos) in [Vec3::new(2.0, 0.1, 3.5), Vec3::new(2.6, 0.1, 3.8)].into_iter().enumerate() {
        spawn_dumbbell(&mut commands, &mut meshes, &mat_metal, &mat_rubber, pos, format!("Dumbbell{}", i));
    }
}

fn spawn_dumbbell(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    mat_metal: &Handle<StandardMaterial>,
    mat_rubber: &Handle<StandardMaterial>,
    position: Vec3,
    name: String,
) {
    commands
        .spawn((
            Name::new(name),
            SpatialBundle {
                transform: Transform::from_translation(position),
                ..default()
            },
        ))
        .with_children(|parent| {
            // Mango
            parent.spawn(PbrBundle {
                mesh: meshes.add(Cylinder::new(0.04, 0.5)),
                material: mat_metal.clone(),
                transform: Transform::from_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
                ..default()
            });
            // Pesos
            for x in [-0.28_f32, 0.28_f32] {
                parent.spawn(PbrBundle {
                    mesh: meshes.add(Cylinder::new(0.12, 0.12)),
                    material: mat_rubber.clone(),
                    transform: Transform::from_xyz(x, 0.0, 0.0)
                        .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
                    ..default()
                });
            }
        });
}

/// Punto de anclaje para importar modelos 3D en fases futuras.
///
/// Como usar en fases siguientes:
/// 1. Colocar archivos `.glb` / `.gltf` en `assets/models/`.
/// 2. Cargar con `asset_server.load("models/mi_modelo.glb#Scene0")`.
/// 3. Instanciar como hijo de esta entidad (`ImportedModelsRoot`) o en la posicion deseada.
///
/// Este ancla mantiene organizado el contenido importado.
fn spawn_model_import_anchor(mut commands: Commands) {
    commands.spawn((
        Name::new("ImportedModelsRoot"),
        SpatialBundle {
            transform: Transform::from_xyz(0.0, 0.0, 0.0),
            ..default()
        },
        ImportedModelsRoot,
    ));
}

/// Marcador para la raiz donde se montaran modelos importados (glTF/GLB).
#[derive(Component)]
pub struct ImportedModelsRoot;

//! Construccion del gimnasio 3D de estilo cartoon (interior y fachada exterior).
//!
//! - Interior (`Personajes.jpg` y `Accesorios.jpg`): suelo cálido terracota,
//!   paredes azul petróleo, espejos, señales 3D y equipamiento redondeado.
//! - Exterior (`Gym.jpg`): fachada con torre central de ladrillo oscuro, arco
//!   con emblema circular "FITNESS GYM", doble puerta de cristal con marquesina,
//!   alas laterales de ladrillo crema con ventanales, aceras, calle, arbustos
//!   y horizonte urbano al fondo.

mod collision;
mod equipment;
pub mod interaction;
mod materials;
mod primitives;
mod signage;

pub use collision::GymObstacles;

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::prelude::*;

use interaction::{InteractionPlugin, MachineInteraction};
use materials::{create_gym_materials, GymMaterials};
use primitives::{
    arch_prism_mesh, box_part, cylinder_part, spawn_floor_scale, spawn_jump_rope,
    spawn_kettlebell, spawn_water_bottle, spawn_yoga_mat,
};
use signage::{spawn_fitness_gym_emblem, spawn_sign};

/// Dimensiones interiores del gimnasio (en metros).
pub const GYM_WIDTH: f32 = 20.0;
pub const GYM_DEPTH: f32 = 20.0;
pub const GYM_WALL_HEIGHT: f32 = 6.0;
const GYM_WALL_THICKNESS: f32 = 0.3;

/// Plugin que construye la escena completa del gimnasio.
pub struct GymPlugin;

impl Plugin for GymPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GymObstacles>()
            .init_resource::<MachineInteraction>()
            .add_plugins(InteractionPlugin)
            .add_systems(Startup, spawn_gym_shell)
            .add_systems(
                Startup,
                (
                    apply_deferred,
                    spawn_gym_exterior,
                    spawn_zone_floors,
                    equipment::spawn_equipment,
                    spawn_amenities,
                    spawn_signage,
                    spawn_model_import_anchor,
                )
                    .chain()
                    .after(spawn_gym_shell),
            );
    }
}

/// Helper para crear una sección de muro bicolor (interior teal, exterior ladrillo).
fn spawn_bicolor_wall_segment(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    interior_mat: &Handle<StandardMaterial>,
    exterior_mat: &Handle<StandardMaterial>,
    name: &str,
    center_x: f32,
    center_y: f32,
    width: f32,
    height: f32,
    z_interior: f32,
    z_exterior: f32,
    thick_in: f32,
    thick_out: f32,
) {
    box_part(
        commands,
        meshes,
        interior_mat,
        format!("{name}_In"),
        Vec3::new(center_x, center_y, z_interior),
        Vec3::new(width, height, thick_in),
    );
    box_part(
        commands,
        meshes,
        exterior_mat,
        format!("{name}_Out"),
        Vec3::new(center_x, center_y, z_exterior),
        Vec3::new(width, height, thick_out),
    );
}

/// Ventana acristalada con marco crema y cruceta interior.
fn spawn_window_unit(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    mats: &GymMaterials,
    name: &str,
    center: Vec3,
    width: f32,
    height: f32,
    rotated_y: f32,
) {
    commands
        .spawn((
            Name::new(name.to_string()),
            SpatialBundle {
                transform: Transform::from_translation(center)
                    .with_rotation(Quat::from_rotation_y(rotated_y)),
                ..default()
            },
        ))
        .with_children(|w| {
            // Cristal translúcido.
            w.spawn(PbrBundle {
                mesh: meshes.add(Cuboid::new(width - 0.14, height - 0.14, 0.04)),
                material: mats.glass.clone(),
                ..default()
            });
            // Marco exterior crema/blanco.
            for (part, pos, sz) in [
                ("Top", Vec3::new(0.0, height * 0.5 - 0.05, 0.0), Vec3::new(width, 0.10, 0.16)),
                ("Bot", Vec3::new(0.0, -height * 0.5 + 0.05, 0.0), Vec3::new(width, 0.10, 0.18)),
                ("Left", Vec3::new(-width * 0.5 + 0.05, 0.0, 0.0), Vec3::new(0.10, height, 0.16)),
                ("Right", Vec3::new(width * 0.5 - 0.05, 0.0, 0.0), Vec3::new(0.10, height, 0.16)),
                ("MullionH", Vec3::ZERO, Vec3::new(width - 0.12, 0.06, 0.08)),
            ] {
                w.spawn(PbrBundle {
                    mesh: meshes.add(Cuboid::new(sz.x, sz.y, sz.z)),
                    material: mats.white.clone(),
                    transform: Transform::from_translation(pos),
                    ..default()
                });
                let _ = part;
            }
            for x_frac in [-0.25_f32, 0.0, 0.25] {
                w.spawn(PbrBundle {
                    mesh: meshes.add(Cuboid::new(0.06, height - 0.12, 0.08)),
                    material: mats.white.clone(),
                    transform: Transform::from_xyz(width * x_frac, 0.0, 0.0),
                    ..default()
                });
            }
        });
}

/// Crea materiales, suelo terracota, paredes, puertas, ventanales y techo.
fn spawn_gym_shell(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let mats = create_gym_materials(&mut materials, &mut images);
    commands.insert_resource(mats.clone());

    commands.spawn((
        Name::new("Floor"),
        PbrBundle {
            mesh: meshes.add(Plane3d::default().mesh().size(GYM_WIDTH, GYM_DEPTH)),
            material: mats.concrete.clone(),
            transform: Transform::from_xyz(0.0, 0.0, 0.0),
            ..default()
        },
    ));

    commands.spawn((
        Name::new("Ceiling"),
        PbrBundle {
            mesh: meshes.add(Cuboid::new(GYM_WIDTH + 0.6, 0.22, GYM_DEPTH + 0.6)),
            material: mats.ceiling.clone(),
            transform: Transform::from_xyz(0.0, GYM_WALL_HEIGHT + 0.11, 0.0),
            ..default()
        },
    ));

    let wall_x = GYM_WIDTH / 2.0 + GYM_WALL_THICKNESS / 2.0;
    let wall_z = GYM_DEPTH / 2.0 + GYM_WALL_THICKNESS / 2.0;

    // Paredes Norte, Oeste y Este (interior teal + recubrimiento ladrillo crema por fuera).
    commands.spawn((
        Name::new("WallNorth"),
        PbrBundle {
            mesh: meshes.add(Cuboid::new(
                GYM_WIDTH + GYM_WALL_THICKNESS * 2.0,
                GYM_WALL_HEIGHT,
                GYM_WALL_THICKNESS,
            )),
            material: mats.wall.clone(),
            transform: Transform::from_xyz(0.0, GYM_WALL_HEIGHT / 2.0, -wall_z),
            ..default()
        },
    ));
    commands.spawn((
        Name::new("WallWest"),
        PbrBundle {
            mesh: meshes.add(Cuboid::new(
                GYM_WALL_THICKNESS,
                GYM_WALL_HEIGHT,
                GYM_DEPTH,
            )),
            material: mats.wall.clone(),
            transform: Transform::from_xyz(-wall_x, GYM_WALL_HEIGHT / 2.0, 0.0),
            ..default()
        },
    ));
    commands.spawn((
        Name::new("WallEast"),
        PbrBundle {
            mesh: meshes.add(Cuboid::new(
                GYM_WALL_THICKNESS,
                GYM_WALL_HEIGHT,
                GYM_DEPTH,
            )),
            material: mats.wall.clone(),
            transform: Transform::from_xyz(wall_x, GYM_WALL_HEIGHT / 2.0, 0.0),
            ..default()
        },
    ));

    // Pared Sur (+Z) segmentada con aberturas reales para puertas de entrada y ventanales.
    let z_in = 10.06;
    let z_out = 10.27;
    let thick_in = 0.12;
    let thick_out = 0.30;

    // Pilares extremos izquierdo y derecho.
    for (label, cx) in [("SouthOuterL", -9.55_f32), ("SouthOuterR", 9.55)] {
        spawn_bicolor_wall_segment(
            &mut commands,
            &mut meshes,
            &mats.wall,
            &mats.brick_cream,
            label,
            cx,
            GYM_WALL_HEIGHT * 0.5,
            1.5,
            GYM_WALL_HEIGHT,
            z_in,
            z_out,
            thick_in,
            thick_out,
        );
    }

    // Alas con ventanales planta baja + planta superior (x = ±6.8, ancho = 4.0).
    for (label, cx) in [("SouthWingL", -6.8_f32), ("SouthWingR", 6.8)] {
        // Antepecho inferior (0..0.65).
        spawn_bicolor_wall_segment(
            &mut commands,
            &mut meshes,
            &mats.wall,
            &mats.brick_cream,
            &format!("{label}Sill"),
            cx,
            0.325,
            4.0,
            0.65,
            z_in,
            z_out,
            thick_in,
            thick_out,
        );
        // Franja intermedia (2.65..3.55).
        spawn_bicolor_wall_segment(
            &mut commands,
            &mut meshes,
            &mats.wall,
            &mats.brick_cream,
            &format!("{label}Mid"),
            cx,
            3.10,
            4.0,
            0.90,
            z_in,
            z_out,
            thick_in,
            thick_out,
        );
        // Dintel superior (5.15..6.0).
        spawn_bicolor_wall_segment(
            &mut commands,
            &mut meshes,
            &mats.wall,
            &mats.brick_cream,
            &format!("{label}Top"),
            cx,
            5.575,
            4.0,
            0.85,
            z_in,
            z_out,
            thick_in,
            thick_out,
        );

        spawn_window_unit(
            &mut commands,
            &mut meshes,
            &mats,
            &format!("{label}WindowBot"),
            Vec3::new(cx, 1.65, 10.16),
            4.0,
            2.0,
            0.0,
        );
        spawn_window_unit(
            &mut commands,
            &mut meshes,
            &mats,
            &format!("{label}WindowTop"),
            Vec3::new(cx, 4.35, 10.16),
            4.0,
            1.6,
            0.0,
        );
    }

    // Pilares intermedios (ala crema + borde de torre central oscura).
    for (label, cx) in [("SouthMidPierL", -4.2_f32), ("SouthMidPierR", 4.2)] {
        spawn_bicolor_wall_segment(
            &mut commands,
            &mut meshes,
            &mats.wall,
            &mats.brick_cream,
            label,
            cx,
            GYM_WALL_HEIGHT * 0.5,
            1.2,
            GYM_WALL_HEIGHT,
            z_in,
            z_out,
            thick_in,
            thick_out,
        );
    }
    for (label, cx) in [("TowerSideL", -3.1_f32), ("TowerSideR", 3.1)] {
        spawn_bicolor_wall_segment(
            &mut commands,
            &mut meshes,
            &mats.wall,
            &mats.brick_dark,
            label,
            cx,
            3.35,
            1.0,
            6.7,
            z_in,
            z_out + 0.06,
            thick_in,
            thick_out + 0.12,
        );
    }

    // Pilares flanqueando la puerta de entrada + dintel + ventana central superior.
    for (label, cx) in [("DoorPierL", -2.2_f32), ("DoorPierR", 2.2)] {
        spawn_bicolor_wall_segment(
            &mut commands,
            &mut meshes,
            &mats.wall,
            &mats.brick_dark,
            label,
            cx,
            1.75,
            0.8,
            3.5,
            z_in,
            z_out + 0.06,
            thick_in,
            thick_out + 0.12,
        );
    }
    spawn_bicolor_wall_segment(
        &mut commands,
        &mut meshes,
        &mats.wall,
        &mats.brick_dark,
        "DoorSpandrel",
        0.0,
        3.10,
        3.6,
        0.80,
        z_in,
        z_out + 0.06,
        thick_in,
        thick_out + 0.12,
    );
    spawn_bicolor_wall_segment(
        &mut commands,
        &mut meshes,
        &mats.wall,
        &mats.brick_dark,
        "TowerHeader",
        0.0,
        5.925,
        5.2,
        1.55,
        z_in,
        z_out + 0.06,
        thick_in,
        thick_out + 0.12,
    );
    spawn_window_unit(
        &mut commands,
        &mut meshes,
        &mats,
        "TowerCenterWindow",
        Vec3::new(0.0, 4.325, 10.22),
        5.2,
        1.65,
        0.0,
    );

    // Doble puerta de cristal de entrada.
    box_part(
        &mut commands,
        &mut meshes,
        &mats.dark_steel,
        "EntranceDoorTopFrame",
        Vec3::new(0.0, 2.66, 10.18),
        Vec3::new(3.6, 0.10, 0.18),
    );
    box_part(
        &mut commands,
        &mut meshes,
        &mats.dark_steel,
        "EntranceDoorCenterPost",
        Vec3::new(0.0, 1.35, 10.18),
        Vec3::new(0.10, 2.70, 0.18),
    );
    for (side, x) in [("L", -0.9_f32), ("R", 0.9)] {
        box_part(
            &mut commands,
            &mut meshes,
            &mats.glass,
            format!("EntranceDoorGlass{side}"),
            Vec3::new(x, 1.33, 10.18),
            Vec3::new(1.66, 2.58, 0.05),
        );
        box_part(
            &mut commands,
            &mut meshes,
            &mats.dark_steel,
            format!("EntranceDoorHandle{side}"),
            Vec3::new(x + if x < 0.0 { 0.70 } else { -0.70 }, 1.15, 10.26),
            Vec3::new(0.05, 0.42, 0.08),
        );
    }

    // Zócalos interiores crema y franjas decorativas.
    let inner_z = GYM_DEPTH / 2.0 - 0.03;
    let inner_x = GYM_WIDTH / 2.0 - 0.03;
    box_part(
        &mut commands,
        &mut meshes,
        &mats.trim,
        "NorthBaseboard",
        Vec3::new(0.0, 0.14, -inner_z + 0.01),
        Vec3::new(GYM_WIDTH, 0.28, 0.06),
    );
    box_part(
        &mut commands,
        &mut meshes,
        &mats.coral,
        "NorthAccent",
        Vec3::new(0.0, 5.2, -inner_z + 0.01),
        Vec3::new(14.0, 0.18, 0.04),
    );
    for (name, x, sign) in [("West", -inner_x, 1.0), ("East", inner_x, -1.0)] {
        box_part(
            &mut commands,
            &mut meshes,
            &mats.trim,
            format!("{name}Baseboard"),
            Vec3::new(x + sign * 0.01, 0.14, 0.0),
            Vec3::new(0.06, 0.28, GYM_DEPTH),
        );
        box_part(
            &mut commands,
            &mut meshes,
            &mats.teal,
            format!("{name}Accent"),
            Vec3::new(x + sign * 0.01, 5.2, 0.0),
            Vec3::new(0.04, 0.18, 14.0),
        );
    }

    // Puerta de madera cálida interior en la pared oeste.
    box_part(
        &mut commands,
        &mut meshes,
        &mats.trim,
        "WestDoorFrame",
        Vec3::new(-9.94, 1.45, -7.8),
        Vec3::new(0.10, 2.9, 1.65),
    );
    box_part(
        &mut commands,
        &mut meshes,
        &mats.wood,
        "WestDoorPanel",
        Vec3::new(-9.90, 1.38, -7.8),
        Vec3::new(0.08, 2.72, 1.36),
    );
    box_part(
        &mut commands,
        &mut meshes,
        &mats.yellow,
        "WestDoorHandle",
        Vec3::new(-9.82, 1.25, -7.28),
        Vec3::new(0.06, 0.18, 0.06),
    );

    // Ventanales soleados en la pared este.
    for (i, z) in [-6.8_f32, -2.5].into_iter().enumerate() {
        box_part(
            &mut commands,
            &mut meshes,
            &mats.trim,
            format!("EastWindowFrame{i}"),
            Vec3::new(9.94, 2.35, z),
            Vec3::new(0.10, 2.3, 3.0),
        );
        box_part(
            &mut commands,
            &mut meshes,
            &mats.window_glow,
            format!("EastWindowGlass{i}"),
            Vec3::new(9.89, 2.35, z),
            Vec3::new(0.06, 2.02, 2.72),
        );
        box_part(
            &mut commands,
            &mut meshes,
            &mats.trim,
            format!("EastWindowMullion{i}"),
            Vec3::new(9.87, 2.35, z),
            Vec3::new(0.07, 2.04, 0.10),
        );
    }

    // Vigas limpias en el techo.
    for i in -2..=2 {
        box_part(
            &mut commands,
            &mut meshes,
            &mats.trim,
            format!("CeilingBeam{i}"),
            Vec3::new(i as f32 * 4.0, GYM_WALL_HEIGHT - 0.14, 0.0),
            Vec3::new(0.20, 0.22, GYM_DEPTH),
        );
    }
}

/// Construye la fachada exterior del edificio y su entorno urbano según `Gym.jpg`.
fn spawn_gym_exterior(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mats: Res<GymMaterials>,
) {
    // 1. Arco superior de ladrillo oscuro sobre la torre central + emblema "FITNESS GYM".
    // El semicírculo arranca en y = 6.65 hacia arriba (sin tapar la ventana central).
    commands.spawn((
        Name::new("TowerArchBrick"),
        PbrBundle {
            mesh: meshes.add(arch_prism_mesh(3.15, 0.56, 28)),
            material: mats.brick_dark.clone(),
            transform: Transform::from_xyz(0.0, 6.68, 10.25),
            ..default()
        },
    ));
    commands.spawn((
        Name::new("TowerArchTrim"),
        PbrBundle {
            mesh: meshes.add(arch_prism_mesh(3.32, 0.44, 28)),
            material: mats.brick_terracotta.clone(),
            transform: Transform::from_xyz(0.0, 6.68, 10.16),
            ..default()
        },
    ));
    spawn_fitness_gym_emblem(
        &mut commands,
        &mut meshes,
        &mut materials,
        &mut images,
        3.2,
        Transform::from_xyz(0.0, 7.65, 10.56),
    );

    // Marquesina sobre la puerta de entrada.
    box_part(
        &mut commands,
        &mut meshes,
        &mats.brick_dark,
        "EntranceCanopy",
        Vec3::new(0.0, 3.05, 10.75),
        Vec3::new(6.8, 0.24, 0.95),
    );
    box_part(
        &mut commands,
        &mut meshes,
        &mats.trim,
        "EntranceCanopyTrim",
        Vec3::new(0.0, 3.16, 10.78),
        Vec3::new(6.95, 0.08, 1.02),
    );

    // Cornisas y pilastras exteriores en las alas laterales y caras del edificio.
    box_part(
        &mut commands,
        &mut meshes,
        &mats.trim,
        "SouthRoofCornice",
        Vec3::new(0.0, 6.18, 10.22),
        Vec3::new(20.9, 0.34, 0.52),
    );
    box_part(
        &mut commands,
        &mut meshes,
        &mats.brick_terracotta,
        "RoofParapetCap",
        Vec3::new(0.0, 6.38, 0.0),
        Vec3::new(20.9, 0.14, 20.9),
    );
    for (label, x) in [("CornerSW", -10.26_f32), ("CornerSE", 10.26)] {
        box_part(
            &mut commands,
            &mut meshes,
            &mats.brick_terracotta,
            label,
            Vec3::new(x, 3.1, 10.22),
            Vec3::new(0.42, 6.2, 0.48),
        );
    }

    // Revestimiento exterior crema y ventanas decorativas en muros Oeste, Este y Norte.
    box_part(
        &mut commands,
        &mut meshes,
        &mats.brick_cream,
        "NorthExteriorBrick",
        Vec3::new(0.0, 3.1, -10.36),
        Vec3::new(20.7, 6.2, 0.18),
    );
    for (label, x) in [("WestExteriorBrick", -10.36_f32), ("EastExteriorBrick", 10.36)] {
        box_part(
            &mut commands,
            &mut meshes,
            &mats.brick_cream,
            label,
            Vec3::new(x, 3.1, 0.0),
            Vec3::new(0.18, 6.2, 20.7),
        );
    }
    for (i, x) in [-6.5_f32, 0.0, 6.5].into_iter().enumerate() {
        spawn_window_unit(
            &mut commands,
            &mut meshes,
            &mats,
            &format!("NorthExtWindow{i}"),
            Vec3::new(x, 3.2, -10.48),
            3.4,
            1.8,
            PI,
        );
    }
    for (side, x, rot) in [
        ("WestExt", -10.48_f32, -FRAC_PI_2),
        ("EastExt", 10.48, FRAC_PI_2),
    ] {
        for (i, z) in [-5.0_f32, 2.5].into_iter().enumerate() {
            spawn_window_unit(
                &mut commands,
                &mut meshes,
                &mats,
                &format!("{side}Window{i}"),
                Vec3::new(x, 3.2, z),
                3.4,
                1.8,
                rot,
            );
        }
    }

    // 2. Acera perimetral, calle asfaltada, césped y muro bajo de jardín (`Gym.jpg`).
    box_part(
        &mut commands,
        &mut meshes,
        &mats.sidewalk,
        "ExteriorSidewalk",
        Vec3::new(0.0, -0.025, 1.5),
        Vec3::new(26.0, 0.04, 27.0),
    );
    box_part(
        &mut commands,
        &mut meshes,
        &mats.asphalt,
        "ExteriorStreet",
        Vec3::new(0.0, -0.07, 23.0),
        Vec3::new(90.0, 0.04, 16.0),
    );
    box_part(
        &mut commands,
        &mut meshes,
        &mats.trim,
        "StreetCurb",
        Vec3::new(0.0, -0.02, 15.05),
        Vec3::new(90.0, 0.10, 0.25),
    );
    for i in -4..=4 {
        box_part(
            &mut commands,
            &mut meshes,
            &mats.white,
            format!("RoadDash{i}"),
            Vec3::new(i as f32 * 8.0, -0.042, 22.8),
            Vec3::new(3.6, 0.015, 0.22),
        );
    }

    // Césped verde rodeando los laterales y parte trasera.
    for (name, x, z, w, d) in [
        ("LawnWest", -29.0, 0.0, 32.0, 46.0),
        ("LawnEast", 29.0, 0.0, 32.0, 46.0),
        ("LawnNorth", 0.0, -27.0, 90.0, 30.0),
    ] {
        box_part(
            &mut commands,
            &mut meshes,
            &mats.grass,
            name,
            Vec3::new(x, -0.045, z),
            Vec3::new(w, 0.03, d),
        );
    }

    // Muros bajos de jardín y arbustos redondeados a ambos lados del gimnasio.
    for (side, sign) in [("West", -1.0_f32), ("East", 1.0)] {
        box_part(
            &mut commands,
            &mut meshes,
            &mats.sidewalk,
            format!("GardenWall{side}"),
            Vec3::new(sign * 19.0, 0.9, 6.0),
            Vec3::new(14.0, 1.8, 0.35),
        );
        for (idx, (bx, bz, r)) in [
            (11.6, 11.4, 0.85),
            (13.0, 11.8, 0.68),
            (14.2, 11.3, 0.78),
            (12.2, 12.6, 0.55),
        ]
        .into_iter()
        .enumerate()
        {
            let mat = if idx % 2 == 0 {
                &mats.plant
            } else {
                &mats.foliage_dark
            };
            commands.spawn((
                Name::new(format!("ExteriorBush{side}{idx}")),
                PbrBundle {
                    mesh: meshes.add(Sphere::new(r)),
                    material: mat.clone(),
                    transform: Transform::from_xyz(sign * bx, r * 0.72, bz),
                    ..default()
                },
            ));
        }
    }

    // 3. Horizonte urbano lejano en silueta azul-grisácea (`Gym.jpg`).
    let buildings = [
        (-34.0, 14.0, 6.0),
        (-26.0, 19.0, 5.5),
        (-18.0, 12.0, 6.5),
        (-10.0, 16.0, 5.0),
        (11.0, 15.0, 5.5),
        (19.0, 21.0, 5.8),
        (27.0, 17.0, 5.2),
        (35.0, 13.0, 6.4),
    ];
    for (i, (bx, bh, bw)) in buildings.into_iter().enumerate() {
        box_part(
            &mut commands,
            &mut meshes,
            &mats.skyline,
            format!("SkylineBuilding{i}"),
            Vec3::new(bx, bh * 0.5 - 0.1, -38.0),
            Vec3::new(bw, bh, 4.0),
        );
    }
}

/// Alfombras suaves que delimitan cada zona y dejan libres los pasillos centrales.
fn spawn_zone_floors(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mats: Res<GymMaterials>,
) {
    let zones = [
        ("Chest", -6.4, -7.2, 3.8, 3.4, mats.teal.clone()),
        ("Back", -2.2, -7.2, 3.4, 3.4, mats.coral.clone()),
        ("Shoulders", 2.2, -7.2, 3.4, 3.4, mats.teal.clone()),
        ("Arms", 6.4, -7.2, 3.8, 3.4, mats.lavender.clone()),
        ("Cardio", -6.2, 7.0, 5.2, 3.8, mats.rubber_floor.clone()),
        ("Legs", 0.0, 7.2, 3.6, 3.4, mats.teal.clone()),
        ("FreeWeights", 5.8, 7.0, 5.4, 3.8, mats.rubber_floor.clone()),
    ];

    for (name, x, z, w, d, fill) in zones {
        spawn_zone_pad(&mut commands, &mut meshes, &mats, name, x, z, w, d, &fill);
    }

    for z in [-4.5_f32, 4.5] {
        box_part(
            &mut commands,
            &mut meshes,
            &mats.cream,
            format!("AisleMark_{z}"),
            Vec3::new(0.0, 0.016, z),
            Vec3::new(9.5, 0.014, 0.08),
        );
    }
}

fn spawn_zone_pad(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    mats: &GymMaterials,
    name: &str,
    x: f32,
    z: f32,
    w: f32,
    d: f32,
    fill: &Handle<StandardMaterial>,
) {
    box_part(
        commands,
        meshes,
        fill,
        format!("{name}Pad"),
        Vec3::new(x, 0.012, z),
        Vec3::new(w, 0.024, d),
    );

    let hw = w / 2.0;
    let hd = d / 2.0;
    let borders = [
        ("Front", 0.0, -hd, w, 0.07),
        ("Back", 0.0, hd, w, 0.07),
        ("Left", -hw, 0.0, 0.07, d),
        ("Right", hw, 0.0, 0.07, d),
    ];
    for (side, ox, oz, bw, bd) in borders {
        box_part(
            commands,
            meshes,
            &mats.yellow,
            format!("{name}Border{side}"),
            Vec3::new(x + ox, 0.028, z + oz),
            Vec3::new(bw, 0.014, bd),
        );
    }
}

/// Espejos, casilleros, fuente, plantas, luminarias y accesorios de referencia.
fn spawn_amenities(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mats: Res<GymMaterials>,
    mut obstacles: ResMut<GymObstacles>,
) {
    box_part(
        &mut commands,
        &mut meshes,
        &mats.dark_steel,
        "WestMirrorFrame",
        Vec3::new(-9.90, 1.95, -2.5),
        Vec3::new(0.08, 2.8, 5.4),
    );
    box_part(
        &mut commands,
        &mut meshes,
        &mats.mirror,
        "WestMirror",
        Vec3::new(-9.84, 1.95, -2.5),
        Vec3::new(0.04, 2.58, 5.18),
    );

    box_part(
        &mut commands,
        &mut meshes,
        &mats.dark_steel,
        "NorthMirrorFrame",
        Vec3::new(0.0, 1.90, -9.90),
        Vec3::new(5.6, 2.5, 0.08),
    );
    box_part(
        &mut commands,
        &mut meshes,
        &mats.mirror,
        "NorthMirror",
        Vec3::new(0.0, 1.90, -9.84),
        Vec3::new(5.36, 2.28, 0.04),
    );

    for i in 0..6 {
        let z = 3.1 + i as f32 * 0.62;
        box_part(
            &mut commands,
            &mut meshes,
            &mats.teal,
            format!("Locker{i}"),
            Vec3::new(-9.58, 0.98, z),
            Vec3::new(0.52, 1.96, 0.58),
        );
        box_part(
            &mut commands,
            &mut meshes,
            &mats.cream,
            format!("LockerDoor{i}"),
            Vec3::new(-9.28, 0.98, z),
            Vec3::new(0.04, 1.78, 0.52),
        );
        box_part(
            &mut commands,
            &mut meshes,
            &mats.yellow,
            format!("LockerHandle{i}"),
            Vec3::new(-9.24, 1.05, z + 0.18),
            Vec3::new(0.03, 0.22, 0.04),
        );
    }
    obstacles.add_box(Vec2::new(-9.5, 4.65), Vec2::new(0.45, 2.1));

    box_part(
        &mut commands,
        &mut meshes,
        &mats.wood,
        "EntryBench",
        Vec3::new(9.35, 0.45, 6.4),
        Vec3::new(0.55, 0.12, 2.4),
    );
    for z in [5.5, 7.3] {
        cylinder_part(
            &mut commands,
            &mut meshes,
            &mats.dark_steel,
            "EntryBenchLeg",
            Vec3::new(9.35, 0.22, z),
            0.07,
            0.44,
            'y',
        );
    }
    obstacles.add_box(Vec2::new(9.35, 6.4), Vec2::new(0.4, 1.35));

    box_part(
        &mut commands,
        &mut meshes,
        &mats.cream,
        "WaterStation",
        Vec3::new(9.55, 0.95, 1.6),
        Vec3::new(0.40, 1.1, 0.95),
    );
    cylinder_part(
        &mut commands,
        &mut meshes,
        &mats.chrome,
        "WaterFaucet",
        Vec3::new(9.28, 1.25, 1.6),
        0.045,
        0.20,
        'x',
    );
    obstacles.add_box(Vec2::new(9.5, 1.6), Vec2::new(0.32, 0.55));

    // Accesorios 3D inspirados en `Accesorios.jpg`.
    spawn_water_bottle(
        &mut commands,
        &mut meshes,
        &mats,
        Vec3::new(9.45, 1.50, 1.45),
        "WaterBottleStation",
    );
    spawn_water_bottle(
        &mut commands,
        &mut meshes,
        &mats,
        Vec3::new(9.35, 0.51, 5.75),
        "WaterBottleBench",
    );
    spawn_floor_scale(
        &mut commands,
        &mut meshes,
        &mats,
        Vec3::new(9.05, 0.0, 4.15),
        "FloorScaleEast",
    );
    spawn_yoga_mat(
        &mut commands,
        &mut meshes,
        &mats,
        Vec3::new(-3.2, 0.0, 2.8),
        0.15,
        "YogaMatWest",
    );
    spawn_yoga_mat(
        &mut commands,
        &mut meshes,
        &mats,
        Vec3::new(3.1, 0.0, 2.8),
        -0.12,
        "YogaMatEast",
    );
    spawn_jump_rope(
        &mut commands,
        &mut meshes,
        &mats,
        Vec3::new(-2.4, 0.0, 3.6),
        "JumpRope1",
    );
    spawn_jump_rope(
        &mut commands,
        &mut meshes,
        &mats,
        Vec3::new(2.3, 0.0, 3.6),
        "JumpRope2",
    );
    spawn_kettlebell(
        &mut commands,
        &mut meshes,
        &mats,
        Vec3::new(3.55, 0.0, 6.2),
        "Kettlebell1",
    );
    spawn_kettlebell(
        &mut commands,
        &mut meshes,
        &mats,
        Vec3::new(3.95, 0.0, 6.55),
        "Kettlebell2",
    );

    for (name, x, z) in [
        ("TrashCanNW", -8.6, -8.8),
        ("TrashCanNE", 8.6, -8.8),
        ("TrashCanSW", -8.6, 8.8),
        ("TrashCanSE", 8.6, 8.8),
    ] {
        spawn_trash_can(
            &mut commands,
            &mut meshes,
            &mats,
            Vec3::new(x, 0.0, z),
            name,
        );
        obstacles.add_box(Vec2::new(x, z), Vec2::new(0.24, 0.24));
    }

    spawn_towel_rack(
        &mut commands,
        &mut meshes,
        &mats,
        Vec3::new(9.35, 0.0, 3.0),
        "TowelRackEast",
    );
    obstacles.add_box(Vec2::new(9.35, 3.0), Vec2::new(0.3, 0.5));

    for (name, x, z) in [
        ("PlantNorthWest", -8.9, -9.0),
        ("PlantNorthEast", 8.9, -9.0),
        ("PlantSouthWest", -8.9, 7.2),
        ("PlantSouthEast", 8.9, 8.1),
    ] {
        spawn_plant(
            &mut commands,
            &mut meshes,
            &mats,
            Vec3::new(x, 0.0, z),
            name,
        );
    }

    for x in [-6.0_f32, 0.0, 6.0] {
        for z in [-5.0_f32, 0.0, 5.0] {
            box_part(
                &mut commands,
                &mut meshes,
                &mats.white,
                format!("CeilingPanel_{x}_{z}"),
                Vec3::new(x, GYM_WALL_HEIGHT - 0.08, z),
                Vec3::new(2.2, 0.06, 0.9),
            );
        }
    }
}

fn spawn_plant(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    mats: &GymMaterials,
    position: Vec3,
    name: impl Into<String>,
) {
    commands
        .spawn((
            Name::new(name.into()),
            SpatialBundle {
                transform: Transform::from_translation(position),
                ..default()
            },
        ))
        .with_children(|parent| {
            parent.spawn(PbrBundle {
                mesh: meshes.add(Cylinder::new(0.30, 0.52)),
                material: mats.pot.clone(),
                transform: Transform::from_xyz(0.0, 0.26, 0.0),
                ..default()
            });
            for (dx, dy, dz, scale) in [
                (0.0, 1.00, 0.0, 0.52),
                (-0.26, 0.80, 0.10, 0.40),
                (0.28, 0.84, -0.10, 0.42),
            ] {
                parent.spawn(PbrBundle {
                    mesh: meshes.add(Sphere::new(scale)),
                    material: mats.plant.clone(),
                    transform: Transform::from_xyz(dx, dy, dz),
                    ..default()
                });
            }
        });
}

/// Señales verticales dentro del mundo con texto bitmap legible.
fn spawn_signage(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let fg = Color::srgb(0.99, 0.82, 0.22);
    let bg = Color::srgb(0.11, 0.17, 0.24);

    let north = [
        ("PECHO", -6.4),
        ("ESPALDA", -2.2),
        ("HOMBROS", 2.2),
        ("BRAZOS", 6.4),
    ];
    for (text, x) in north {
        spawn_sign(
            &mut commands,
            &mut meshes,
            &mut materials,
            &mut images,
            text,
            2.2,
            0.55,
            Transform::from_xyz(x, 3.8, -9.94),
            fg,
            bg,
        );
    }

    // Colocados limpiamente en la franja intermedia entre ventanas en la pared Sur.
    let south = [
        ("CARDIO", -6.8),
        ("PIERNAS", 0.0),
        ("PESAS LIBRES", 6.8),
    ];
    for (text, x) in south {
        spawn_sign(
            &mut commands,
            &mut meshes,
            &mut materials,
            &mut images,
            text,
            2.8,
            0.54,
            Transform::from_xyz(x, 3.10, 9.94).with_rotation(Quat::from_rotation_y(PI)),
            fg,
            bg,
        );
    }

    spawn_sign(
        &mut commands,
        &mut meshes,
        &mut materials,
        &mut images,
        "ESPEJOS",
        2.4,
        0.55,
        Transform::from_xyz(-9.94, 3.8, -2.5).with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
        fg,
        bg,
    );
    spawn_sign(
        &mut commands,
        &mut meshes,
        &mut materials,
        &mut images,
        "CASILLEROS",
        2.8,
        0.55,
        Transform::from_xyz(-9.94, 3.8, 4.6).with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
        fg,
        bg,
    );
    spawn_sign(
        &mut commands,
        &mut meshes,
        &mut materials,
        &mut images,
        "AGUA",
        1.8,
        0.55,
        Transform::from_xyz(9.94, 3.2, 1.6).with_rotation(Quat::from_rotation_y(-FRAC_PI_2)),
        fg,
        bg,
    );
}

fn spawn_model_import_anchor(mut commands: Commands) {
    commands.spawn((
        Name::new("ImportedModelsRoot"),
        SpatialBundle {
            transform: Transform::from_translation(Vec3::ZERO),
            ..default()
        },
        ImportedModelsRoot,
    ));
}

fn spawn_trash_can(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    mats: &GymMaterials,
    position: Vec3,
    name: impl Into<String>,
) {
    commands
        .spawn((
            Name::new(name.into()),
            SpatialBundle {
                transform: Transform::from_translation(position),
                ..default()
            },
        ))
        .with_children(|parent| {
            parent.spawn(PbrBundle {
                mesh: meshes.add(Cylinder::new(0.22, 0.75)),
                material: mats.dark_steel.clone(),
                transform: Transform::from_xyz(0.0, 0.375, 0.0),
                ..default()
            });
            parent.spawn(PbrBundle {
                mesh: meshes.add(Cylinder::new(0.24, 0.08)),
                material: mats.chrome.clone(),
                transform: Transform::from_xyz(0.0, 0.755, 0.0),
                ..default()
            });
        });
}

fn spawn_towel_rack(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    mats: &GymMaterials,
    position: Vec3,
    name: impl Into<String>,
) {
    commands
        .spawn((
            Name::new(name.into()),
            SpatialBundle {
                transform: Transform::from_translation(position),
                ..default()
            },
        ))
        .with_children(|parent| {
            parent.spawn(PbrBundle {
                mesh: meshes.add(Cylinder::new(0.04, 1.4)),
                material: mats.chrome.clone(),
                transform: Transform::from_xyz(0.0, 0.7, 0.0),
                ..default()
            });
            parent.spawn(PbrBundle {
                mesh: meshes.add(Cylinder::new(0.03, 0.6)),
                material: mats.chrome.clone(),
                transform: Transform::from_xyz(0.0, 1.4, 0.0)
                    .with_rotation(Quat::from_rotation_z(FRAC_PI_2)),
                ..default()
            });
            parent.spawn(PbrBundle {
                mesh: meshes.add(Cuboid::new(0.5, 0.1, 0.5)),
                material: mats.dark_steel.clone(),
                transform: Transform::from_xyz(0.0, 0.05, 0.0),
                ..default()
            });
        });
}

#[derive(Component)]
pub struct ImportedModelsRoot;

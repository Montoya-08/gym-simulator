//! Helpers comunes para construir muebles, maquinaria redondeada y props estilo cartoon.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;

use super::materials::GymMaterials;

pub fn box_part(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    material: &Handle<StandardMaterial>,
    name: impl Into<String>,
    position: Vec3,
    size: Vec3,
) -> Entity {
    box_part_rotated(
        commands,
        meshes,
        material,
        name,
        position,
        size,
        Quat::IDENTITY,
    )
}

pub fn box_part_rotated(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    material: &Handle<StandardMaterial>,
    name: impl Into<String>,
    position: Vec3,
    size: Vec3,
    rotation: Quat,
) -> Entity {
    commands
        .spawn((
            Name::new(name.into()),
            PbrBundle {
                mesh: meshes.add(Cuboid::new(size.x, size.y, size.z)),
                material: material.clone(),
                transform: Transform::from_translation(position).with_rotation(rotation),
                ..default()
            },
        ))
        .id()
}

/// Cilindro alineado con el eje indicado: `'x'`, `'y'` o `'z'`.
pub fn cylinder_part(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    material: &Handle<StandardMaterial>,
    name: impl Into<String>,
    position: Vec3,
    radius: f32,
    height: f32,
    axis: char,
) -> Entity {
    commands
        .spawn((
            Name::new(name.into()),
            PbrBundle {
                mesh: meshes.add(Cylinder::new(radius, height)),
                material: material.clone(),
                transform: Transform::from_translation(position).with_rotation(cylinder_rotation(axis)),
                ..default()
            },
        ))
        .id()
}

/// Raiz transformable de una maquina; las piezas se añaden como hijos.
pub fn machine_root(
    commands: &mut Commands,
    name: impl Into<String>,
    position: Vec3,
    rotation_y: f32,
) -> Entity {
    commands
        .spawn((
            Name::new(name.into()),
            SpatialBundle {
                transform: Transform::from_translation(position)
                    .with_rotation(Quat::from_rotation_y(rotation_y)),
                ..default()
            },
        ))
        .id()
}

/// Marco tubular abierto moderno para máquinas de gimnasio (deja libre el paso del usuario).
pub fn frame(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    mats: &GymMaterials,
    parent: Entity,
    prefix: &str,
    width: f32,
    height: f32,
    depth: f32,
) {
    commands.entity(parent).with_children(|child| {
        for (x, z, suffix) in [
            (-width / 2.0, -depth / 2.0, "FrontLeft"),
            (width / 2.0, -depth / 2.0, "FrontRight"),
            (-width / 2.0, depth / 2.0, "BackLeft"),
            (width / 2.0, depth / 2.0, "BackRight"),
        ] {
            child_cylinder(
                child,
                meshes,
                &mats.dark_steel,
                format!("{prefix}Post{suffix}"),
                Vec3::new(x, height / 2.0, z),
                0.044,
                height,
                'y',
            );
            child_sphere(
                child,
                meshes,
                &mats.yellow,
                format!("{prefix}Cap{suffix}"),
                Vec3::new(x, height, z),
                0.052,
            );
            child_cylinder(
                child,
                meshes,
                &mats.rubber,
                format!("{prefix}Foot{suffix}"),
                Vec3::new(x, 0.025, z),
                0.064,
                0.05,
                'y',
            );
        }

        // Vigas superiores en los 4 lados y refuerzos laterales abajo (paso frontal/trasero libre).
        for (side, z) in [("Front", -depth / 2.0), ("Back", depth / 2.0)] {
            child_cylinder(
                child,
                meshes,
                &mats.steel,
                format!("{prefix}BeamTop{side}"),
                Vec3::new(0.0, height, z),
                0.036,
                width,
                'x',
            );
        }
        for (side, x) in [("Left", -width / 2.0), ("Right", width / 2.0)] {
            child_cylinder(
                child,
                meshes,
                &mats.steel,
                format!("{prefix}SideBeamTop{side}"),
                Vec3::new(x, height, 0.0),
                0.034,
                depth,
                'z',
            );
            child_cylinder(
                child,
                meshes,
                &mats.dark_steel,
                format!("{prefix}SideBeamLow{side}"),
                Vec3::new(x, 0.08, 0.0),
                0.032,
                depth,
                'z',
            );
        }
    });
}

/// Semicilindro sólido (arco superior plano en Y=0) para remates arquitectónicos.
pub fn arch_prism_mesh(radius: f32, depth: f32, segments: usize) -> Mesh {
    let half_d = depth * 0.5;
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut uvs = Vec::new();
    let mut indices = Vec::new();

    // Cara frontal (+Z) y trasera (-Z).
    for (sign, z) in [(1.0_f32, half_d), (-1.0_f32, -half_d)] {
        let center_idx = positions.len() as u16;
        positions.push([0.0, 0.0, z]);
        normals.push([0.0, 0.0, sign]);
        uvs.push([0.5, 0.0]);
        for i in 0..=segments {
            let theta = PI * i as f32 / segments as f32;
            let x = theta.cos() * radius;
            let y = theta.sin() * radius;
            positions.push([x, y, z]);
            normals.push([0.0, 0.0, sign]);
            uvs.push([0.5 + 0.5 * theta.cos(), theta.sin()]);
        }
        for i in 0..segments as u16 {
            if sign > 0.0 {
                indices.extend([center_idx, center_idx + 1 + i + 1, center_idx + 1 + i]);
            } else {
                indices.extend([center_idx, center_idx + 1 + i, center_idx + 1 + i + 1]);
            }
        }
    }

    // Borde curvo exterior.
    for i in 0..segments {
        let t0 = PI * i as f32 / segments as f32;
        let t1 = PI * (i + 1) as f32 / segments as f32;
        let (x0, y0) = (t0.cos() * radius, t0.sin() * radius);
        let (x1, y1) = (t1.cos() * radius, t1.sin() * radius);
        let n = Vec3::new(x0 + x1, y0 + y1, 0.0).normalize();
        let base = positions.len() as u16;
        positions.extend([
            [x0, y0, half_d],
            [x1, y1, half_d],
            [x1, y1, -half_d],
            [x0, y0, -half_d],
        ]);
        normals.extend([n.to_array(); 4]);
        uvs.extend([[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]);
        indices.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_indices(Indices::U16(indices))
}

pub fn child_box(
    child: &mut ChildBuilder,
    meshes: &mut ResMut<Assets<Mesh>>,
    material: &Handle<StandardMaterial>,
    name: impl Into<String>,
    position: Vec3,
    size: Vec3,
) -> Entity {
    child_box_rotated(child, meshes, material, name, position, size, Quat::IDENTITY)
}

pub fn child_box_rotated(
    child: &mut ChildBuilder,
    meshes: &mut ResMut<Assets<Mesh>>,
    material: &Handle<StandardMaterial>,
    name: impl Into<String>,
    position: Vec3,
    size: Vec3,
    rotation: Quat,
) -> Entity {
    child
        .spawn((
            Name::new(name.into()),
            PbrBundle {
                mesh: meshes.add(Cuboid::new(size.x, size.y, size.z)),
                material: material.clone(),
                transform: Transform::from_translation(position).with_rotation(rotation),
                ..default()
            },
        ))
        .id()
}

pub fn child_cylinder(
    child: &mut ChildBuilder,
    meshes: &mut ResMut<Assets<Mesh>>,
    material: &Handle<StandardMaterial>,
    name: impl Into<String>,
    position: Vec3,
    radius: f32,
    height: f32,
    axis: char,
) -> Entity {
    child
        .spawn((
            Name::new(name.into()),
            PbrBundle {
                mesh: meshes.add(Cylinder::new(radius, height)),
                material: material.clone(),
                transform: Transform::from_translation(position).with_rotation(cylinder_rotation(axis)),
                ..default()
            },
        ))
        .id()
}

pub fn child_sphere(
    child: &mut ChildBuilder,
    meshes: &mut ResMut<Assets<Mesh>>,
    material: &Handle<StandardMaterial>,
    name: impl Into<String>,
    position: Vec3,
    radius: f32,
) -> Entity {
    child
        .spawn((
            Name::new(name.into()),
            PbrBundle {
                mesh: meshes.add(Sphere::new(radius)),
                material: material.clone(),
                transform: Transform::from_translation(position),
                ..default()
            },
        ))
        .id()
}

/// Prisma hexagonal para mancuernas estilo `cartoon-gym-workout.jpg` e `istockphoto`.
pub fn hex_prism_mesh(radius: f32, length: f32) -> Mesh {
    let half = length * 0.5;
    let sides = 6usize;
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut uvs = Vec::new();
    let mut indices = Vec::new();

    for i in 0..sides {
        let a0 = TAU * i as f32 / sides as f32;
        let a1 = TAU * ((i + 1) % sides) as f32 / sides as f32;
        let (y0, z0) = (a0.cos() * radius, a0.sin() * radius);
        let (y1, z1) = (a1.cos() * radius, a1.sin() * radius);
        let n = Vec3::new(0.0, y0 + y1, z0 + z1).normalize();
        let base = positions.len() as u16;
        positions.extend([
            [-half, y0, z0],
            [half, y0, z0],
            [half, y1, z1],
            [-half, y1, z1],
        ]);
        normals.extend([n.to_array(); 4]);
        uvs.extend([[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]);
        indices.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    for (sign, x) in [(-1.0_f32, -half), (1.0_f32, half)] {
        let center_idx = positions.len() as u16;
        positions.push([x, 0.0, 0.0]);
        normals.push([sign, 0.0, 0.0]);
        uvs.push([0.5, 0.5]);
        for i in 0..sides {
            let a0 = TAU * i as f32 / sides as f32;
            let a1 = TAU * ((i + 1) % sides) as f32 / sides as f32;
            let v0 = positions.len() as u16;
            positions.push([x, a0.cos() * radius, a0.sin() * radius]);
            positions.push([x, a1.cos() * radius, a1.sin() * radius]);
            normals.extend([[sign, 0.0, 0.0]; 2]);
            uvs.extend([[0.0, 0.0], [1.0, 1.0]]);
            if sign > 0.0 {
                indices.extend([center_idx, v0, v0 + 1]);
            } else {
                indices.extend([center_idx, v0 + 1, v0]);
            }
        }
    }

    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_indices(Indices::U16(indices))
}

/// Mancuerna hexagonal negra con agarre cromado y collares amarillos.
pub fn child_hex_dumbbell(
    child: &mut ChildBuilder,
    meshes: &mut ResMut<Assets<Mesh>>,
    mats: &GymMaterials,
    position: Vec3,
    name: impl Into<String>,
) {
    let name = name.into();
    child_cylinder(
        child,
        meshes,
        &mats.chrome,
        format!("{name}Handle"),
        position,
        0.024,
        0.34,
        'x',
    );
    let hex_mesh = meshes.add(hex_prism_mesh(0.092, 0.085));
    for x in [-0.16_f32, 0.16] {
        child.spawn((
            Name::new(format!("{name}Hex{x}")),
            PbrBundle {
                mesh: hex_mesh.clone(),
                material: mats.rubber.clone(),
                transform: Transform::from_translation(position + Vec3::X * x),
                ..default()
            },
        ));
        child_cylinder(
            child,
            meshes,
            &mats.yellow,
            format!("{name}Collar{x}"),
            position + Vec3::X * (x.signum() * 0.105),
            0.036,
            0.022,
            'x',
        );
    }
}

/// Pesa rusa amarilla con asa negra redondeada (como en `istockphoto`).
pub fn spawn_kettlebell(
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
        .with_children(|child| {
            // Cuerpo amarillo redondeado.
            child.spawn(PbrBundle {
                mesh: meshes.add(Sphere::new(0.15)),
                material: mats.yellow.clone(),
                transform: Transform::from_xyz(0.0, 0.135, 0.0).with_scale(Vec3::new(1.0, 0.92, 1.0)),
                ..default()
            });
            // Base plana negra sutil.
            child_cylinder(
                child,
                meshes,
                &mats.rubber,
                "KettlebellBase",
                Vec3::new(0.0, 0.02, 0.0),
                0.10,
                0.04,
                'y',
            );
            // Asa superior negra en arco (toroide parcial o cilindros + esquinas).
            child_cylinder(
                child,
                meshes,
                &mats.black,
                "KettlebellTopHandle",
                Vec3::new(0.0, 0.36, 0.0),
                0.028,
                0.18,
                'x',
            );
            for x in [-0.088_f32, 0.088] {
                child_cylinder(
                    child,
                    meshes,
                    &mats.black,
                    format!("KettlebellHandleArm{x}"),
                    Vec3::new(x, 0.285, 0.0),
                    0.026,
                    0.14,
                    'y',
                );
                child_sphere(
                    child,
                    meshes,
                    &mats.black,
                    format!("KettlebellCorner{x}"),
                    Vec3::new(x, 0.355, 0.0),
                    0.029,
                );
            }
        });
}

/// Botella de agua deportiva teal con tapa negra (como en `istockphoto`).
pub fn spawn_water_bottle(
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
        .with_children(|child| {
            child_cylinder(
                child,
                meshes,
                &mats.teal,
                "BottleBodyLower",
                Vec3::new(0.0, 0.08, 0.0),
                0.068,
                0.16,
                'y',
            );
            child_cylinder(
                child,
                meshes,
                &mats.teal,
                "BottleBodyUpper",
                Vec3::new(0.0, 0.20, 0.0),
                0.065,
                0.09,
                'y',
            );
            child_cylinder(
                child,
                meshes,
                &mats.black,
                "BottleCap",
                Vec3::new(0.0, 0.265, 0.0),
                0.044,
                0.045,
                'y',
            );
            child.spawn(PbrBundle {
                mesh: meshes.add(Torus::new(0.012, 0.028)),
                material: mats.black.clone(),
                transform: Transform::from_xyz(0.032, 0.295, 0.0)
                    .with_rotation(Quat::from_rotation_x(FRAC_PI_2)),
                ..default()
            });
        });
}

/// Esterilla de yoga enrollada teal y carbón (como en `istockphoto`).
pub fn spawn_yoga_mat(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    mats: &GymMaterials,
    position: Vec3,
    rotation_y: f32,
    name: impl Into<String>,
) {
    commands
        .spawn((
            Name::new(name.into()),
            SpatialBundle {
                transform: Transform::from_translation(position)
                    .with_rotation(Quat::from_rotation_y(rotation_y)),
                ..default()
            },
        ))
        .with_children(|child| {
            // Cuerpo extendido teal sobre base oscura.
            child_box(
                child,
                meshes,
                &mats.teal,
                "YogaMatSheet",
                Vec3::new(0.0, 0.018, 0.16),
                Vec3::new(0.68, 0.024, 1.35),
            );
            // Rollo frontal en carbón con núcleo teal.
            child_cylinder(
                child,
                meshes,
                &mats.dark_steel,
                "YogaMatRoll",
                Vec3::new(0.0, 0.095, -0.52),
                0.095,
                0.69,
                'x',
            );
            child_cylinder(
                child,
                meshes,
                &mats.teal,
                "YogaMatRollCore",
                Vec3::new(0.0, 0.095, -0.52),
                0.068,
                0.70,
                'x',
            );
        });
}

/// Cuerda de saltar blanca con mangos rosa coral (como en `istockphoto`).
pub fn spawn_jump_rope(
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
        .with_children(|child| {
            // Arco blanco de la cuerda apoyado sobre el suelo.
            child.spawn(PbrBundle {
                mesh: meshes.add(Torus::new(0.014, 0.24)),
                material: mats.white.clone(),
                transform: Transform::from_xyz(0.0, 0.020, -0.10),
                ..default()
            });
            // Dos mangos rosa coral acanalados.
            for (i, x) in [-0.14_f32, 0.14].into_iter().enumerate() {
                child_cylinder(
                    child,
                    meshes,
                    &mats.coral,
                    format!("JumpRopeHandle{i}"),
                    Vec3::new(x, 0.032, 0.16),
                    0.028,
                    0.16,
                    'z',
                );
            }
        });
}

/// Báscula amarilla y negra con visor blanco (como en `istockphoto`).
pub fn spawn_floor_scale(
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
        .with_children(|child| {
            child_box(
                child,
                meshes,
                &mats.yellow,
                "ScaleBody",
                Vec3::new(0.0, 0.032, 0.0),
                Vec3::new(0.42, 0.064, 0.42),
            );
            child_box(
                child,
                meshes,
                &mats.black,
                "ScalePad",
                Vec3::new(0.0, 0.066, 0.04),
                Vec3::new(0.36, 0.012, 0.28),
            );
            child_box(
                child,
                meshes,
                &mats.white,
                "ScaleDial",
                Vec3::new(0.0, 0.067, -0.14),
                Vec3::new(0.14, 0.012, 0.08),
            );
            child_box(
                child,
                meshes,
                &mats.red,
                "ScaleNeedle",
                Vec3::new(0.0, 0.075, -0.14),
                Vec3::new(0.012, 0.008, 0.05),
            );
        });
}

/// Discos de barra redondeados con tapa amarilla (como en `istockphoto`).
#[allow(dead_code)]
pub fn child_round_barbell_plates(
    child: &mut ChildBuilder,
    meshes: &mut ResMut<Assets<Mesh>>,
    mats: &GymMaterials,
    bar_y: f32,
    bar_z: f32,
    plate_x: f32,
    prefix: &str,
) -> Vec<Entity> {
    let mut created = Vec::new();
    for side in [-1.0_f32, 1.0] {
        let x_inner = side * plate_x;
        let x_outer = side * (plate_x + 0.075);
        let x_cap = side * (plate_x + 0.14);
        created.push(child_cylinder(
            child,
            meshes,
            &mats.rubber,
            format!("{prefix}PlateInner{side}"),
            Vec3::new(x_inner, bar_y, bar_z),
            0.30,
            0.065,
            'x',
        ));
        created.push(child_cylinder(
            child,
            meshes,
            &mats.dark_steel,
            format!("{prefix}PlateOuter{side}"),
            Vec3::new(x_outer, bar_y, bar_z),
            0.22,
            0.055,
            'x',
        ));
        created.push(child_cylinder(
            child,
            meshes,
            &mats.yellow,
            format!("{prefix}Collar{side}"),
            Vec3::new(x_cap, bar_y, bar_z),
            0.055,
            0.045,
            'x',
        ));
    }
    created
}

fn cylinder_rotation(axis: char) -> Quat {
    match axis {
        'x' => Quat::from_rotation_z(FRAC_PI_2),
        'z' => Quat::from_rotation_x(FRAC_PI_2),
        _ => Quat::IDENTITY,
    }
}

/// Garantiza que `PI` no genere advertencias en utilidades geométricas.
#[allow(dead_code)]
fn _keep_pi_used() -> f32 {
    PI
}

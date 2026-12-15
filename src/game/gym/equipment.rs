//! Maquinaria de las zonas de entrenamiento y sincronización de piezas móviles.
//!
//! Cada máquina se crea con estética redondeada (marcos tubulares, collares
//! amarillos, discos redondeados y mancuernas hexagonales), registra su caja de
//! colisión en `GymObstacles`, define su propio `CharacterPose` biomecánico,
//! punto de colocación exacto (`snap_offset`), salida segura (`exit_offset`) y
//! piezas animadas (`MachineAnimatedPart`) que se mueven al ritmo del jugador.

use std::f32::consts::PI;

use bevy::prelude::*;

use super::collision::GymObstacles;
use super::interaction::{
    InteractionAction, InteractionPoint, MachineAnimatedPart, MachineMotionKind,
};
use super::materials::GymMaterials;
use super::primitives::{
    child_box, child_box_rotated, child_cylinder, child_hex_dumbbell, child_round_barbell_plates,
    frame, machine_root,
};
use crate::game::character::CharacterPose;

/// Construye todas las zonas de entrenamiento.
pub fn spawn_equipment(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mats: Res<GymMaterials>,
    mut obstacles: ResMut<GymObstacles>,
) {
    spawn_chest_zone(&mut commands, &mut meshes, &mats, &mut obstacles);
    spawn_back_zone(&mut commands, &mut meshes, &mats, &mut obstacles);
    spawn_shoulders_zone(&mut commands, &mut meshes, &mats, &mut obstacles);
    spawn_arms_zone(&mut commands, &mut meshes, &mats, &mut obstacles);
    spawn_cardio_zone(&mut commands, &mut meshes, &mats, &mut obstacles);
    spawn_legs_zone(&mut commands, &mut meshes, &mats, &mut obstacles);
    spawn_extended_machine_zone(&mut commands, &mut meshes, &mats, &mut obstacles);
    spawn_free_weights_zone(&mut commands, &mut meshes, &mats, &mut obstacles);
}

fn obstacle(obstacles: &mut ResMut<GymObstacles>, x: f32, z: f32, width: f32, depth: f32) {
    obstacles.add_box(Vec2::new(x, z), Vec2::new(width / 2.0, depth / 2.0));
}

fn attach_anim(
    commands: &mut Commands,
    entity: Entity,
    machine: Entity,
    base_translation: Vec3,
    base_rotation: Quat,
    kind: MachineMotionKind,
) {
    commands.entity(entity).insert(MachineAnimatedPart {
        machine,
        base_translation,
        base_rotation,
        kind,
        progress_limits: Vec2::new(0.0, 1.0),
    });
}

// ---------------------------------------------------------------------------
// Pecho
// ---------------------------------------------------------------------------

fn spawn_chest_zone(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    mats: &GymMaterials,
    obstacles: &mut ResMut<GymObstacles>,
) {
    // 1. Press de banca con barra y discos redondeados.
    let root = machine_root(commands, "Chest_BenchPress", Vec3::new(-7.0, 0.0, -7.2), 0.0);
    commands.entity(root).insert(InteractionPoint {
        action: InteractionAction::UseMachine,
        label: "Press de banca",
        pose: CharacterPose::BenchPress,
        radius: 2.2,
        snap_offset: Vec3::new(0.0, 0.05, 0.25),
        snap_rotation: 0.0,
        exit_offset: Vec3::new(0.0, 0.0, 1.35),
    });
    let mut bar_group = Entity::PLACEHOLDER;
    commands.entity(root).with_children(|child| {
        // Dos postes abiertos para la barra (sin barras frontales/traseras que atraviesen el cuerpo).
        for x in [-0.62_f32, 0.62] {
            child_cylinder(
                child,
                meshes,
                &mats.dark_steel,
                format!("BenchRackPost{x}"),
                Vec3::new(x, 0.62, -0.32),
                0.042,
                1.24,
                'y',
            );
            child_box(
                child,
                meshes,
                &mats.yellow,
                format!("BenchRackHook{x}"),
                Vec3::new(x, 1.00, -0.32),
                Vec3::new(0.09, 0.08, 0.14),
            );
        }
        child_cylinder(
            child,
            meshes,
            &mats.steel,
            "BenchRackBase",
            Vec3::new(0.0, 0.06, -0.32),
            0.036,
            1.28,
            'x',
        );
        child_box(
            child,
            meshes,
            &mats.upholstery_red,
            "BenchPad",
            Vec3::new(0.0, 0.56, 0.05),
            Vec3::new(0.44, 0.14, 1.38),
        );
        for z in [-0.45_f32, 0.55] {
            child_cylinder(
                child,
                meshes,
                &mats.dark_steel,
                format!("BenchLeg{z}"),
                Vec3::new(0.0, 0.26, z),
                0.05,
                0.52,
                'y',
            );
        }
        bar_group = child
            .spawn((
                Name::new("BenchBarAssembly"),
                SpatialBundle {
                    transform: Transform::from_xyz(0.0, 1.02, -0.32),
                    ..default()
                },
            ))
            .with_children(|b| {
                child_cylinder(b, meshes, &mats.chrome, "BenchBar", Vec3::ZERO, 0.036, 1.95, 'x');
                child_round_barbell_plates(b, meshes, mats, 0.0, 0.0, 0.76, "Bench");
            })
            .id();
    });
    attach_anim(
        commands,
        bar_group,
        root,
        Vec3::new(0.0, 1.02, -0.32),
        Quat::IDENTITY,
        MachineMotionKind::Translate(Vec3::new(0.0, 0.34, 0.0)),
    );
    obstacle(obstacles, -7.0, -7.2, 1.9, 1.7);

    // 2. Máquina de press de pecho sentado.
    let root = machine_root(commands, "Chest_PressMachine", Vec3::new(-5.2, 0.0, -7.6), 0.0);
    commands.entity(root).insert(InteractionPoint {
        action: InteractionAction::UseMachine,
        label: "Press de pecho",
        pose: CharacterPose::ChestPress,
        radius: 2.2,
        snap_offset: Vec3::new(0.0, 0.06, 0.14),
        snap_rotation: 0.0,
        exit_offset: Vec3::new(0.0, 0.0, 1.30),
    });
    frame(commands, meshes, mats, root, "ChestPress", 1.4, 1.75, 1.3);
    let mut handle_group = Entity::PLACEHOLDER;
    let mut stack = Entity::PLACEHOLDER;
    commands.entity(root).with_children(|child| {
        child_box(
            child,
            meshes,
            &mats.upholstery_blue,
            "ChestPressSeat",
            Vec3::new(0.0, 0.52, 0.16),
            Vec3::new(0.56, 0.12, 0.56),
        );
        child_box_rotated(
            child,
            meshes,
            &mats.upholstery_blue,
            "ChestPressBack",
            Vec3::new(0.0, 0.88, -0.16),
            Vec3::new(0.56, 0.78, 0.12),
            Quat::from_rotation_x(-0.14),
        );
        stack = child_box(
            child,
            meshes,
            &mats.black,
            "ChestPressStack",
            Vec3::new(0.0, 0.62, -0.56),
            Vec3::new(0.46, 0.95, 0.18),
        );
        handle_group = child
            .spawn((
                Name::new("ChestPressArms"),
                SpatialBundle {
                    transform: Transform::from_xyz(0.0, 1.02, 0.18),
                    ..default()
                },
            ))
            .with_children(|arms| {
                for x in [-0.38_f32, 0.38] {
                    child_cylinder(
                        arms,
                        meshes,
                        &mats.chrome,
                        format!("ChestPressHandle{x}"),
                        Vec3::new(x, 0.0, 0.0),
                        0.034,
                        0.42,
                        'z',
                    );
                    child_cylinder(
                        arms,
                        meshes,
                        &mats.yellow,
                        format!("ChestPressGrip{x}"),
                        Vec3::new(x, 0.0, 0.12),
                        0.042,
                        0.16,
                        'z',
                    );
                }
            })
            .id();
    });
    attach_anim(
        commands,
        handle_group,
        root,
        Vec3::new(0.0, 1.02, 0.18),
        Quat::IDENTITY,
        MachineMotionKind::Translate(Vec3::new(0.0, 0.0, 0.32)),
    );
    attach_anim(
        commands,
        stack,
        root,
        Vec3::new(0.0, 0.62, -0.56),
        Quat::IDENTITY,
        MachineMotionKind::Translate(Vec3::new(0.0, 0.30, 0.0)),
    );
    obstacle(obstacles, -5.2, -7.6, 1.5, 1.5);
}

// ---------------------------------------------------------------------------
// Espalda
// ---------------------------------------------------------------------------

fn spawn_back_zone(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    mats: &GymMaterials,
    obstacles: &mut ResMut<GymObstacles>,
) {
    // 1. Jalón al pecho (Lat Pulldown): usuario mira hacia la torre (-Z).
    let root = machine_root(commands, "Back_LatPulldown", Vec3::new(-2.2, 0.0, -8.0), 0.0);
    commands.entity(root).insert(InteractionPoint {
        action: InteractionAction::UseMachine,
        label: "Jalón al pecho",
        pose: CharacterPose::LatPulldown,
        radius: 2.2,
        snap_offset: Vec3::new(0.0, 0.06, 0.22),
        snap_rotation: PI,
        exit_offset: Vec3::new(0.0, 0.0, 1.30),
    });
    frame(commands, meshes, mats, root, "LatPulldown", 1.7, 2.35, 1.2);
    let mut bar_group = Entity::PLACEHOLDER;
    let mut stack = Entity::PLACEHOLDER;
    commands.entity(root).with_children(|child| {
        child_box(
            child,
            meshes,
            &mats.upholstery_red,
            "LatSeat",
            Vec3::new(0.0, 0.50, 0.22),
            Vec3::new(0.56, 0.12, 0.56),
        );
        for x in [-0.24_f32, 0.24] {
            child_cylinder(
                child,
                meshes,
                &mats.upholstery,
                format!("LatKneePad{x}"),
                Vec3::new(x, 0.78, -0.06),
                0.085,
                0.42,
                'x',
            );
        }
        child_cylinder(
            child,
            meshes,
            &mats.dark_steel,
            "LatCable",
            Vec3::new(0.0, 1.45, -0.38),
            0.02,
            1.7,
            'y',
        );
        stack = child_box(
            child,
            meshes,
            &mats.black,
            "LatStack",
            Vec3::new(0.0, 0.60, -0.54),
            Vec3::new(0.45, 0.95, 0.18),
        );
        bar_group = child
            .spawn((
                Name::new("LatBarAssembly"),
                SpatialBundle {
                    transform: Transform::from_xyz(0.0, 1.78, 0.06),
                    ..default()
                },
            ))
            .with_children(|bar| {
                child_cylinder(bar, meshes, &mats.chrome, "LatBar", Vec3::ZERO, 0.032, 1.36, 'x');
                for x in [-0.58_f32, 0.58] {
                    child_cylinder(
                        bar,
                        meshes,
                        &mats.yellow,
                        format!("LatGrip{x}"),
                        Vec3::new(x, 0.0, 0.0),
                        0.040,
                        0.18,
                        'x',
                    );
                }
            })
            .id();
    });
    attach_anim(
        commands,
        bar_group,
        root,
        Vec3::new(0.0, 1.78, 0.06),
        Quat::IDENTITY,
        MachineMotionKind::Translate(Vec3::new(0.0, -0.54, 0.0)),
    );
    attach_anim(
        commands,
        stack,
        root,
        Vec3::new(0.0, 0.60, -0.54),
        Quat::IDENTITY,
        MachineMotionKind::Translate(Vec3::new(0.0, 0.36, 0.0)),
    );
    obstacle(obstacles, -2.2, -8.0, 1.8, 1.4);

    // 2. Remo sentado: usuario mira hacia el apoyo pectoral (-Z).
    let root = machine_root(commands, "Back_SeatedRow", Vec3::new(-2.2, 0.0, -6.1), 0.0);
    commands.entity(root).insert(InteractionPoint {
        action: InteractionAction::UseMachine,
        label: "Remo sentado",
        pose: CharacterPose::SeatedRow,
        radius: 2.2,
        snap_offset: Vec3::new(0.0, 0.06, 0.28),
        snap_rotation: PI,
        exit_offset: Vec3::new(0.0, 0.0, 1.35),
    });
    frame(commands, meshes, mats, root, "SeatedRow", 1.4, 1.35, 1.5);
    let mut handle_group = Entity::PLACEHOLDER;
    let mut stack = Entity::PLACEHOLDER;
    commands.entity(root).with_children(|child| {
        child_box(
            child,
            meshes,
            &mats.upholstery_blue,
            "RowSeat",
            Vec3::new(0.0, 0.50, 0.28),
            Vec3::new(0.56, 0.12, 0.52),
        );
        child_box(
            child,
            meshes,
            &mats.upholstery,
            "RowChestPad",
            Vec3::new(0.0, 0.84, -0.06),
            Vec3::new(0.46, 0.36, 0.12),
        );
        stack = child_box(
            child,
            meshes,
            &mats.black,
            "RowStack",
            Vec3::new(0.0, 0.50, -0.66),
            Vec3::new(0.45, 0.85, 0.18),
        );
        handle_group = child
            .spawn((
                Name::new("RowHandles"),
                SpatialBundle {
                    transform: Transform::from_xyz(0.0, 0.88, -0.26),
                    ..default()
                },
            ))
            .with_children(|h| {
                for x in [-0.22_f32, 0.22] {
                    child_cylinder(
                        h,
                        meshes,
                        &mats.chrome,
                        format!("RowHandle{x}"),
                        Vec3::new(x, 0.0, 0.0),
                        0.032,
                        0.32,
                        'z',
                    );
                    child_cylinder(
                        h,
                        meshes,
                        &mats.yellow,
                        format!("RowGrip{x}"),
                        Vec3::new(x, 0.0, 0.10),
                        0.038,
                        0.14,
                        'z',
                    );
                }
            })
            .id();
    });
    attach_anim(
        commands,
        handle_group,
        root,
        Vec3::new(0.0, 0.88, -0.26),
        Quat::IDENTITY,
        MachineMotionKind::Translate(Vec3::new(0.0, 0.0, 0.32)),
    );
    attach_anim(
        commands,
        stack,
        root,
        Vec3::new(0.0, 0.50, -0.66),
        Quat::IDENTITY,
        MachineMotionKind::Translate(Vec3::new(0.0, 0.28, 0.0)),
    );
    obstacle(obstacles, -2.2, -6.1, 1.5, 1.6);
}

// ---------------------------------------------------------------------------
// Hombros
// ---------------------------------------------------------------------------

fn spawn_shoulders_zone(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    mats: &GymMaterials,
    obstacles: &mut ResMut<GymObstacles>,
) {
    // 1. Press de hombros.
    let root = machine_root(commands, "Shoulders_Press", Vec3::new(2.2, 0.0, -8.0), 0.0);
    commands.entity(root).insert(InteractionPoint {
        action: InteractionAction::UseMachine,
        label: "Press de hombros",
        pose: CharacterPose::ShoulderPress,
        radius: 2.2,
        snap_offset: Vec3::new(0.0, 0.06, 0.14),
        snap_rotation: 0.0,
        exit_offset: Vec3::new(0.0, 0.0, 1.30),
    });
    frame(commands, meshes, mats, root, "ShoulderPress", 1.5, 2.1, 1.2);
    let mut handle_group = Entity::PLACEHOLDER;
    let mut stack = Entity::PLACEHOLDER;
    commands.entity(root).with_children(|child| {
        child_box(
            child,
            meshes,
            &mats.upholstery_blue,
            "ShoulderSeat",
            Vec3::new(0.0, 0.52, 0.16),
            Vec3::new(0.56, 0.12, 0.56),
        );
        child_box_rotated(
            child,
            meshes,
            &mats.upholstery_blue,
            "ShoulderBack",
            Vec3::new(0.0, 0.86, -0.16),
            Vec3::new(0.56, 0.72, 0.12),
            Quat::from_rotation_x(-0.14),
        );
        stack = child_box(
            child,
            meshes,
            &mats.black,
            "ShoulderStack",
            Vec3::new(0.0, 0.60, -0.54),
            Vec3::new(0.44, 0.95, 0.18),
        );
        handle_group = child
            .spawn((
                Name::new("ShoulderPressHandles"),
                SpatialBundle {
                    transform: Transform::from_xyz(0.0, 1.26, 0.12),
                    ..default()
                },
            ))
            .with_children(|h| {
                for x in [-0.40_f32, 0.40] {
                    child_cylinder(
                        h,
                        meshes,
                        &mats.chrome,
                        format!("ShoulderHandle{x}"),
                        Vec3::new(x, 0.0, 0.0),
                        0.034,
                        0.32,
                        'x',
                    );
                    child_cylinder(
                        h,
                        meshes,
                        &mats.yellow,
                        format!("ShoulderGrip{x}"),
                        Vec3::new(x, 0.0, 0.0),
                        0.042,
                        0.16,
                        'x',
                    );
                }
            })
            .id();
    });
    attach_anim(
        commands,
        handle_group,
        root,
        Vec3::new(0.0, 1.26, 0.12),
        Quat::IDENTITY,
        MachineMotionKind::Translate(Vec3::new(0.0, 0.36, 0.0)),
    );
    attach_anim(
        commands,
        stack,
        root,
        Vec3::new(0.0, 0.60, -0.54),
        Quat::IDENTITY,
        MachineMotionKind::Translate(Vec3::new(0.0, 0.32, 0.0)),
    );
    obstacle(obstacles, 2.2, -8.0, 1.6, 1.4);

    // 2. Elevaciones laterales.
    let root = machine_root(commands, "Shoulders_LateralRaise", Vec3::new(2.2, 0.0, -6.1), 0.0);
    commands.entity(root).insert(InteractionPoint {
        action: InteractionAction::UseMachine,
        label: "Elevaciones laterales",
        pose: CharacterPose::LateralRaise,
        radius: 2.2,
        snap_offset: Vec3::new(0.0, 0.06, 0.14),
        snap_rotation: 0.0,
        exit_offset: Vec3::new(0.0, 0.0, 1.30),
    });
    frame(commands, meshes, mats, root, "LateralRaise", 1.35, 1.25, 1.2);
    let mut left_arm = Entity::PLACEHOLDER;
    let mut right_arm = Entity::PLACEHOLDER;
    let mut stack = Entity::PLACEHOLDER;
    commands.entity(root).with_children(|child| {
        child_box(
            child,
            meshes,
            &mats.upholstery_red,
            "LateralSeat",
            Vec3::new(0.0, 0.50, 0.16),
            Vec3::new(0.54, 0.12, 0.52),
        );
        child_box(
            child,
            meshes,
            &mats.upholstery_red,
            "LateralBack",
            Vec3::new(0.0, 0.84, -0.14),
            Vec3::new(0.50, 0.64, 0.12),
        );
        stack = child_box(
            child,
            meshes,
            &mats.black,
            "LateralStack",
            Vec3::new(0.0, 0.50, -0.52),
            Vec3::new(0.42, 0.82, 0.18),
        );
        left_arm = child
            .spawn((
                Name::new("LateralArmL"),
                SpatialBundle {
                    transform: Transform::from_xyz(0.32, 0.94, 0.12),
                    ..default()
                },
            ))
            .with_children(|p| {
                child_box(
                    p,
                    meshes,
                    &mats.upholstery,
                    "LateralPadL",
                    Vec3::new(0.08, -0.06, 0.08),
                    Vec3::new(0.14, 0.14, 0.34),
                );
            })
            .id();
        right_arm = child
            .spawn((
                Name::new("LateralArmR"),
                SpatialBundle {
                    transform: Transform::from_xyz(-0.32, 0.94, 0.12),
                    ..default()
                },
            ))
            .with_children(|p| {
                child_box(
                    p,
                    meshes,
                    &mats.upholstery,
                    "LateralPadR",
                    Vec3::new(-0.08, -0.06, 0.08),
                    Vec3::new(0.14, 0.14, 0.34),
                );
            })
            .id();
    });
    attach_anim(
        commands,
        left_arm,
        root,
        Vec3::new(0.32, 0.94, 0.12),
        Quat::IDENTITY,
        MachineMotionKind::RotateZ(1.05),
    );
    attach_anim(
        commands,
        right_arm,
        root,
        Vec3::new(-0.32, 0.94, 0.12),
        Quat::IDENTITY,
        MachineMotionKind::RotateZ(-1.05),
    );
    attach_anim(
        commands,
        stack,
        root,
        Vec3::new(0.0, 0.50, -0.52),
        Quat::IDENTITY,
        MachineMotionKind::Translate(Vec3::new(0.0, 0.28, 0.0)),
    );
    obstacle(obstacles, 2.2, -6.1, 1.5, 1.4);
}

// ---------------------------------------------------------------------------
// Brazos
// ---------------------------------------------------------------------------

fn spawn_arms_zone(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    mats: &GymMaterials,
    obstacles: &mut ResMut<GymObstacles>,
) {
    // 1. Curl de bíceps predicador: usuario mira hacia el pad (-Z).
    let root = machine_root(commands, "Arms_BicepCurl", Vec3::new(6.0, 0.0, -8.0), 0.0);
    commands.entity(root).insert(InteractionPoint {
        action: InteractionAction::UseMachine,
        label: "Curl de bíceps",
        pose: CharacterPose::BicepCurl,
        radius: 2.2,
        snap_offset: Vec3::new(0.0, 0.06, 0.28),
        snap_rotation: PI,
        exit_offset: Vec3::new(0.0, 0.0, 1.30),
    });
    frame(commands, meshes, mats, root, "BicepCurl", 1.4, 1.45, 1.2);
    let mut bar_group = Entity::PLACEHOLDER;
    let mut stack = Entity::PLACEHOLDER;
    commands.entity(root).with_children(|child| {
        child_box(
            child,
            meshes,
            &mats.upholstery_red,
            "CurlSeat",
            Vec3::new(0.0, 0.50, 0.28),
            Vec3::new(0.54, 0.12, 0.50),
        );
        child_box_rotated(
            child,
            meshes,
            &mats.upholstery,
            "CurlPad",
            Vec3::new(0.0, 0.86, -0.06),
            Vec3::new(0.54, 0.34, 0.12),
            Quat::from_rotation_x(0.45),
        );
        stack = child_box(
            child,
            meshes,
            &mats.black,
            "CurlStack",
            Vec3::new(0.0, 0.48, -0.54),
            Vec3::new(0.40, 0.82, 0.18),
        );
        bar_group = child
            .spawn((
                Name::new("CurlBarAssembly"),
                SpatialBundle {
                    transform: Transform::from_xyz(0.0, 0.72, -0.26),
                    ..default()
                },
            ))
            .with_children(|b| {
                child_cylinder(b, meshes, &mats.chrome, "CurlBar", Vec3::ZERO, 0.032, 0.92, 'x');
                for x in [-0.32_f32, 0.32] {
                    child_cylinder(
                        b,
                        meshes,
                        &mats.yellow,
                        format!("CurlGrip{x}"),
                        Vec3::new(x, 0.0, 0.0),
                        0.038,
                        0.16,
                        'x',
                    );
                }
            })
            .id();
    });
    attach_anim(
        commands,
        bar_group,
        root,
        Vec3::new(0.0, 0.72, -0.26),
        Quat::IDENTITY,
        MachineMotionKind::Translate(Vec3::new(0.0, 0.36, 0.16)),
    );
    attach_anim(
        commands,
        stack,
        root,
        Vec3::new(0.0, 0.48, -0.54),
        Quat::IDENTITY,
        MachineMotionKind::Translate(Vec3::new(0.0, 0.28, 0.0)),
    );
    obstacle(obstacles, 6.0, -8.0, 1.5, 1.4);

    // 2. Polea de tríceps: de pie frente a la torre mirando hacia -Z.
    let root = machine_root(commands, "Arms_TricepPushdown", Vec3::new(7.0, 0.0, -6.1), 0.0);
    commands.entity(root).insert(InteractionPoint {
        action: InteractionAction::UseMachine,
        label: "Polea de tríceps",
        pose: CharacterPose::TricepPushdown,
        radius: 2.2,
        snap_offset: Vec3::new(0.0, 0.0, 0.35),
        snap_rotation: PI,
        exit_offset: Vec3::new(0.0, 0.0, 1.25),
    });
    frame(commands, meshes, mats, root, "TricepPush", 1.2, 2.3, 1.0);
    let mut bar_group = Entity::PLACEHOLDER;
    let mut stack = Entity::PLACEHOLDER;
    commands.entity(root).with_children(|child| {
        child_cylinder(
            child,
            meshes,
            &mats.dark_steel,
            "PushdownCable",
            Vec3::new(0.0, 1.68, -0.10),
            0.018,
            1.1,
            'y',
        );
        stack = child_box(
            child,
            meshes,
            &mats.black,
            "PushdownStack",
            Vec3::new(0.0, 0.60, -0.44),
            Vec3::new(0.40, 0.95, 0.18),
        );
        bar_group = child
            .spawn((
                Name::new("PushdownBarAssembly"),
                SpatialBundle {
                    transform: Transform::from_xyz(0.0, 1.18, -0.02),
                    ..default()
                },
            ))
            .with_children(|b| {
                child_cylinder(b, meshes, &mats.chrome, "PushdownBar", Vec3::ZERO, 0.030, 0.78, 'x');
                for x in [-0.28_f32, 0.28] {
                    child_cylinder(
                        b,
                        meshes,
                        &mats.yellow,
                        format!("PushdownGrip{x}"),
                        Vec3::new(x, 0.0, 0.0),
                        0.036,
                        0.15,
                        'x',
                    );
                }
            })
            .id();
    });
    attach_anim(
        commands,
        bar_group,
        root,
        Vec3::new(0.0, 1.18, -0.02),
        Quat::IDENTITY,
        MachineMotionKind::Translate(Vec3::new(0.0, -0.34, 0.0)),
    );
    attach_anim(
        commands,
        stack,
        root,
        Vec3::new(0.0, 0.60, -0.44),
        Quat::IDENTITY,
        MachineMotionKind::Translate(Vec3::new(0.0, 0.34, 0.0)),
    );
    obstacle(obstacles, 7.0, -6.1, 1.3, 1.2);
}

// ---------------------------------------------------------------------------
// Cardio
// ---------------------------------------------------------------------------

fn spawn_cardio_zone(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    mats: &GymMaterials,
    obstacles: &mut ResMut<GymObstacles>,
) {
    for (i, x) in [-7.8_f32, -5.8].into_iter().enumerate() {
        let root = machine_root(commands, format!("Cardio_Treadmill{i}"), Vec3::new(x, 0.0, 6.2), 0.0);
        commands.entity(root).insert(InteractionPoint {
            action: InteractionAction::UseMachine,
            label: "Cinta de correr",
            pose: CharacterPose::TreadmillRun,
            radius: 2.3,
            snap_offset: Vec3::new(0.0, 0.31, 0.22),
            snap_rotation: PI,
            exit_offset: Vec3::new(0.0, 0.0, -1.55),
        });
        let mut roller = Entity::PLACEHOLDER;
        commands.entity(root).with_children(|child| {
            child_box(
                child,
                meshes,
                &mats.dark_steel,
                "TreadmillBase",
                Vec3::new(0.0, 0.16, 0.2),
                Vec3::new(0.88, 0.18, 2.05),
            );
            child_box(
                child,
                meshes,
                &mats.rubber,
                "TreadmillBelt",
                Vec3::new(0.0, 0.28, 0.2),
                Vec3::new(0.68, 0.06, 1.78),
            );
            roller = child_cylinder(
                child,
                meshes,
                &mats.yellow,
                "TreadmillFrontRoller",
                Vec3::new(0.0, 0.26, -0.68),
                0.06,
                0.70,
                'x',
            );
            for x_offset in [-0.36_f32, 0.36] {
                child_cylinder(
                    child,
                    meshes,
                    &mats.teal,
                    format!("TreadmillUpright{x_offset}"),
                    Vec3::new(x_offset, 0.78, -0.75),
                    0.045,
                    1.18,
                    'y',
                );
            }
            child_box(
                child,
                meshes,
                &mats.dark_steel,
                "TreadmillConsole",
                Vec3::new(0.0, 1.36, -0.75),
                Vec3::new(0.84, 0.36, 0.16),
            );
            child_box(
                child,
                meshes,
                &mats.screen,
                "TreadmillScreen",
                Vec3::new(0.0, 1.36, -0.65),
                Vec3::new(0.68, 0.25, 0.04),
            );
        });
        attach_anim(
            commands,
            roller,
            root,
            Vec3::new(0.0, 0.26, -0.68),
            Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
            MachineMotionKind::SpinX(-8.0),
        );
        obstacle(obstacles, x, 6.2, 1.0, 2.2);
    }

    for (i, x) in [-7.8_f32, -5.8].into_iter().enumerate() {
        let root = machine_root(commands, format!("Cardio_Bike{i}"), Vec3::new(x, 0.0, 8.0), 0.0);
        commands.entity(root).insert(InteractionPoint {
            action: InteractionAction::UseMachine,
            label: "Bicicleta estática",
            pose: CharacterPose::StationaryBike,
            radius: 2.2,
            snap_offset: Vec3::new(0.0, 0.36, 0.25),
            snap_rotation: PI,
            exit_offset: Vec3::new(0.95, 0.0, 0.0),
        });
        let mut crank = Entity::PLACEHOLDER;
        commands.entity(root).with_children(|child| {
            child_box(
                child,
                meshes,
                &mats.dark_steel,
                "BikeBase",
                Vec3::new(0.0, 0.06, 0.0),
                Vec3::new(0.55, 0.08, 1.25),
            );
            child_box(
                child,
                meshes,
                &mats.teal,
                "BikeBody",
                Vec3::new(0.0, 0.48, 0.0),
                Vec3::new(0.20, 0.54, 0.96),
            );
            child_cylinder(
                child,
                meshes,
                &mats.rubber,
                "BikeFlywheel",
                Vec3::new(0.0, 0.38, -0.45),
                0.32,
                0.08,
                'x',
            );
            child_cylinder(
                child,
                meshes,
                &mats.chrome,
                "BikeSeatPost",
                Vec3::new(0.0, 0.76, 0.25),
                0.032,
                0.42,
                'y',
            );
            child_box(
                child,
                meshes,
                &mats.upholstery,
                "BikeSeat",
                Vec3::new(0.0, 0.96, 0.25),
                Vec3::new(0.28, 0.09, 0.30),
            );
            child_cylinder(
                child,
                meshes,
                &mats.chrome,
                "BikeStem",
                Vec3::new(0.0, 0.85, -0.34),
                0.032,
                0.46,
                'y',
            );
            child_cylinder(
                child,
                meshes,
                &mats.yellow,
                "BikeHandlebar",
                Vec3::new(0.0, 1.05, -0.34),
                0.035,
                0.58,
                'x',
            );
            child_box(
                child,
                meshes,
                &mats.screen,
                "BikeScreen",
                Vec3::new(0.0, 1.20, -0.38),
                Vec3::new(0.32, 0.22, 0.07),
            );
            crank = child
                .spawn((
                    Name::new("BikeCrank"),
                    SpatialBundle {
                        transform: Transform::from_xyz(0.0, 0.38, 0.0),
                        ..default()
                    },
                ))
                .with_children(|c| {
                    child_cylinder(c, meshes, &mats.chrome, "CrankAxle", Vec3::ZERO, 0.03, 0.38, 'x');
                    child_box(
                        c,
                        meshes,
                        &mats.yellow,
                        "PedalL",
                        Vec3::new(0.22, 0.14, 0.0),
                        Vec3::new(0.10, 0.04, 0.14),
                    );
                    child_box(
                        c,
                        meshes,
                        &mats.yellow,
                        "PedalR",
                        Vec3::new(-0.22, -0.14, 0.0),
                        Vec3::new(0.10, 0.04, 0.14),
                    );
                })
                .id();
        });
        attach_anim(
            commands,
            crank,
            root,
            Vec3::new(0.0, 0.38, 0.0),
            Quat::IDENTITY,
            MachineMotionKind::SpinX(-std::f32::consts::TAU),
        );
        obstacle(obstacles, x, 8.0, 0.85, 1.4);
    }
}

// ---------------------------------------------------------------------------
// Piernas
// ---------------------------------------------------------------------------

fn spawn_legs_zone(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    mats: &GymMaterials,
    obstacles: &mut ResMut<GymObstacles>,
) {
    // 1. Prensa de piernas: respaldo detrás (+Z), plataforma delante (-Z), usuario mira hacia -Z.
    let root = machine_root(commands, "Legs_LegPress", Vec3::new(-0.8, 0.0, 7.3), 0.0);
    commands.entity(root).insert(InteractionPoint {
        action: InteractionAction::UseMachine,
        label: "Prensa de piernas",
        pose: CharacterPose::LegPress,
        radius: 2.3,
        snap_offset: Vec3::new(0.0, 0.02, 0.46),
        snap_rotation: PI,
        exit_offset: Vec3::new(-1.35, 0.0, 0.0),
    });
    frame(commands, meshes, mats, root, "LegPress", 1.6, 2.0, 2.0);
    let mut footplate = Entity::PLACEHOLDER;
    let mut stack = Entity::PLACEHOLDER;
    commands.entity(root).with_children(|child| {
        child_box(
            child,
            meshes,
            &mats.upholstery_red,
            "LegPressSeat",
            Vec3::new(0.0, 0.45, 0.44),
            Vec3::new(0.68, 0.12, 0.62),
        );
        child_box_rotated(
            child,
            meshes,
            &mats.upholstery_red,
            "LegPressBack",
            Vec3::new(0.0, 0.78, 0.76),
            Vec3::new(0.68, 0.82, 0.12),
            Quat::from_rotation_x(0.56),
        );
        footplate = child_box_rotated(
            child,
            meshes,
            &mats.steel,
            "LegPressFootplate",
            Vec3::new(0.0, 0.92, -0.44),
            Vec3::new(0.95, 0.78, 0.10),
            Quat::from_rotation_x(0.35),
        );
        stack = child_box(
            child,
            meshes,
            &mats.black,
            "LegPressStack",
            Vec3::new(0.0, 0.60, -0.92),
            Vec3::new(0.48, 0.96, 0.18),
        );
    });
    attach_anim(
        commands,
        footplate,
        root,
        Vec3::new(0.0, 0.92, -0.44),
        Quat::from_rotation_x(0.35),
        MachineMotionKind::Translate(Vec3::new(0.0, 0.14, -0.32)),
    );
    attach_anim(
        commands,
        stack,
        root,
        Vec3::new(0.0, 0.60, -0.92),
        Quat::IDENTITY,
        MachineMotionKind::Translate(Vec3::new(0.0, 0.34, 0.0)),
    );
    obstacle(obstacles, -0.8, 7.3, 1.7, 2.1);

    // 2. Extensión de cuádriceps: respaldo detrás (+Z), rodillo delante (-Z), usuario mira hacia -Z.
    let root = machine_root(commands, "Legs_LegExtension", Vec3::new(0.9, 0.0, 7.3), 0.0);
    commands.entity(root).insert(InteractionPoint {
        action: InteractionAction::UseMachine,
        label: "Extensión de cuádriceps",
        pose: CharacterPose::LegExtension,
        radius: 2.2,
        snap_offset: Vec3::new(0.0, 0.06, 0.22),
        snap_rotation: PI,
        exit_offset: Vec3::new(1.25, 0.0, 0.0),
    });
    frame(commands, meshes, mats, root, "LegExtension", 1.3, 1.35, 1.4);
    let mut roller_arm = Entity::PLACEHOLDER;
    let mut stack = Entity::PLACEHOLDER;
    commands.entity(root).with_children(|child| {
        child_box(
            child,
            meshes,
            &mats.upholstery_blue,
            "ExtensionSeat",
            Vec3::new(0.0, 0.52, 0.24),
            Vec3::new(0.58, 0.12, 0.54),
        );
        child_box(
            child,
            meshes,
            &mats.upholstery_blue,
            "ExtensionBack",
            Vec3::new(0.0, 0.84, 0.52),
            Vec3::new(0.56, 0.68, 0.12),
        );
        stack = child_box(
            child,
            meshes,
            &mats.black,
            "ExtensionStack",
            Vec3::new(0.0, 0.52, -0.62),
            Vec3::new(0.40, 0.86, 0.18),
        );
        roller_arm = child
            .spawn((
                Name::new("ExtensionArm"),
                SpatialBundle {
                    transform: Transform::from_xyz(0.0, 0.52, -0.06),
                    ..default()
                },
            ))
            .with_children(|arm| {
                child_cylinder(
                    arm,
                    meshes,
                    &mats.chrome,
                    "ExtensionShaft",
                    Vec3::new(0.0, -0.14, -0.10),
                    0.028,
                    0.34,
                    'y',
                );
                child_cylinder(
                    arm,
                    meshes,
                    &mats.upholstery,
                    "ExtensionPad",
                    Vec3::new(0.0, -0.22, -0.14),
                    0.09,
                    0.56,
                    'x',
                );
            })
            .id();
    });
    attach_anim(
        commands,
        roller_arm,
        root,
        Vec3::new(0.0, 0.52, -0.06),
        Quat::IDENTITY,
        MachineMotionKind::RotateX(-1.25),
    );
    attach_anim(
        commands,
        stack,
        root,
        Vec3::new(0.0, 0.52, -0.62),
        Quat::IDENTITY,
        MachineMotionKind::Translate(Vec3::new(0.0, 0.30, 0.0)),
    );
    obstacle(obstacles, 0.9, 7.3, 1.4, 1.5);
}

// ---------------------------------------------------------------------------
// Máquinas adicionales: jaca, Smith, cadera, femoral y cardio avanzado
// ---------------------------------------------------------------------------

fn spawn_extended_machine_zone(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    mats: &GymMaterials,
    obstacles: &mut ResMut<GymObstacles>,
) {
    // 1. Jaca / hack squat: carro guiado, respaldo y plataforma de pies.
    let root = machine_root(
        commands,
        "Legs_HackSquat",
        Vec3::new(-3.0, 0.0, 7.2),
        0.0,
    );
    commands.entity(root).insert(InteractionPoint {
        action: InteractionAction::UseMachine,
        label: "Jaca / Hack squat",
        pose: CharacterPose::HackSquat,
        radius: 2.3,
        snap_offset: Vec3::new(0.0, 0.02, 0.58),
        snap_rotation: PI,
        exit_offset: Vec3::new(0.0, 0.0, -1.35),
    });
    frame(commands, meshes, mats, root, "HackSquat", 1.9, 2.5, 1.8);
    let mut sled = Entity::PLACEHOLDER;
    commands.entity(root).with_children(|child| {
        sled = child
            .spawn((
                Name::new("HackSquatSled"),
                SpatialBundle {
                    transform: Transform::from_xyz(0.0, 1.36, 0.36)
                        .with_rotation(Quat::from_rotation_x(0.48)),
                    ..default()
                },
            ))
            .with_children(|s| {
                child_box(
                    s,
                    meshes,
                    &mats.upholstery_red,
                    "HackShoulderPad",
                    Vec3::new(0.0, 0.12, 0.0),
                    Vec3::new(0.96, 0.20, 0.26),
                );
                child_box(
                    s,
                    meshes,
                    &mats.upholstery_blue,
                    "HackBackPad",
                    Vec3::new(0.0, -0.28, 0.0),
                    Vec3::new(0.76, 0.72, 0.14),
                );
                child_box(
                    s,
                    meshes,
                    &mats.steel,
                    "HackFootplate",
                    Vec3::new(0.0, -0.66, 0.12),
                    Vec3::new(0.92, 0.10, 0.66),
                );
                for x in [-0.48_f32, 0.48] {
                    child_cylinder(
                        s,
                        meshes,
                        &mats.chrome,
                        format!("HackGrip{x}"),
                        Vec3::new(x, -0.02, -0.20),
                        0.035,
                        0.30,
                        'y',
                    );
                }
            })
            .id();
        for x in [-0.68_f32, 0.68] {
            child_cylinder(
                child,
                meshes,
                &mats.chrome,
                format!("HackRail{x}"),
                Vec3::new(x, 1.30, 0.0),
                0.028,
                2.15,
                'y',
            );
        }
    });
    attach_anim(
        commands,
        sled,
        root,
        Vec3::new(0.0, 1.36, 0.36),
        Quat::from_rotation_x(0.48),
        MachineMotionKind::Translate(Vec3::new(0.0, -0.42, 0.18)),
    );
    obstacle(obstacles, -3.0, 7.2, 2.0, 1.9);

    // 2. Smith: barra olímpica guiada verticalmente entre dos columnas.
    let root = machine_root(
        commands,
        "FreeWeights_SmithMachine",
        Vec3::new(3.1, 0.0, 7.2),
        0.0,
    );
    commands.entity(root).insert(InteractionPoint {
        action: InteractionAction::UseMachine,
        label: "Smith",
        pose: CharacterPose::SmithSquat,
        radius: 2.3,
        snap_offset: Vec3::new(0.0, 0.0, 0.10),
        snap_rotation: 0.0,
        exit_offset: Vec3::new(0.0, 0.0, -1.35),
    });
    frame(commands, meshes, mats, root, "Smith", 1.85, 2.45, 1.45);
    let mut smith_bar = Entity::PLACEHOLDER;
    commands.entity(root).with_children(|child| {
        child_box(
            child,
            meshes,
            &mats.upholstery_blue,
            "SmithBench",
            Vec3::new(0.0, 0.52, 0.20),
            Vec3::new(0.50, 0.14, 1.24),
        );
        child_box_rotated(
            child,
            meshes,
            &mats.upholstery_blue,
            "SmithBack",
            Vec3::new(0.0, 0.80, 0.48),
            Vec3::new(0.50, 0.56, 0.12),
            Quat::from_rotation_x(0.32),
        );
        smith_bar = child
            .spawn((
                Name::new("SmithBarAssembly"),
                SpatialBundle {
                    transform: Transform::from_xyz(0.0, 1.48, 0.0),
                    ..default()
                },
            ))
            .with_children(|bar| {
                child_cylinder(bar, meshes, &mats.chrome, "SmithBar", Vec3::ZERO, 0.040, 2.05, 'x');
                child_round_barbell_plates(bar, meshes, mats, 0.0, 0.0, 0.82, "Smith");
            })
            .id();
        for x in [-0.72_f32, 0.72] {
            child_cylinder(
                child,
                meshes,
                &mats.dark_steel,
                format!("SmithGuide{x}"),
                Vec3::new(x, 1.28, 0.0),
                0.032,
                2.30,
                'y',
            );
        }
    });
    attach_anim(
        commands,
        smith_bar,
        root,
        Vec3::new(0.0, 1.48, 0.0),
        Quat::IDENTITY,
        MachineMotionKind::Translate(Vec3::new(0.0, -0.42, 0.0)),
    );
    obstacle(obstacles, 3.1, 7.2, 2.0, 1.7);

    // 3. Aducción de cadera: dos almohadillas móviles con eje independiente.
    let root = machine_root(
        commands,
        "Legs_HipAdduction",
        Vec3::new(-3.3, 0.0, 4.8),
        0.0,
    );
    commands.entity(root).insert(InteractionPoint {
        action: InteractionAction::UseMachine,
        label: "Aducción de cadera",
        pose: CharacterPose::HipAdduction,
        radius: 2.1,
        snap_offset: Vec3::new(0.0, 0.05, 0.22),
        snap_rotation: PI,
        exit_offset: Vec3::new(0.0, 0.0, -1.20),
    });
    frame(commands, meshes, mats, root, "HipAdduction", 1.55, 1.40, 1.35);
    let mut pad_left = Entity::PLACEHOLDER;
    let mut pad_right = Entity::PLACEHOLDER;
    let mut stack = Entity::PLACEHOLDER;
    commands.entity(root).with_children(|child| {
        child_box(
            child,
            meshes,
            &mats.upholstery_blue,
            "HipAdductionSeat",
            Vec3::new(0.0, 0.52, 0.18),
            Vec3::new(0.58, 0.12, 0.54),
        );
        child_box_rotated(
            child,
            meshes,
            &mats.upholstery_blue,
            "HipAdductionBack",
            Vec3::new(0.0, 0.84, 0.40),
            Vec3::new(0.58, 0.66, 0.12),
            Quat::from_rotation_x(0.24),
        );
        pad_left = child
            .spawn((
                Name::new("HipAdductionPadL"),
                SpatialBundle {
                    transform: Transform::from_xyz(-0.28, 0.80, 0.02),
                    ..default()
                },
            ))
            .with_children(|p| {
                child_box(
                    p,
                    meshes,
                    &mats.upholstery,
                    "InnerThighPadL",
                    Vec3::new(-0.12, 0.0, 0.0),
                    Vec3::new(0.22, 0.30, 0.16),
                );
            })
            .id();
        pad_right = child
            .spawn((
                Name::new("HipAdductionPadR"),
                SpatialBundle {
                    transform: Transform::from_xyz(0.28, 0.80, 0.02),
                    ..default()
                },
            ))
            .with_children(|p| {
                child_box(
                    p,
                    meshes,
                    &mats.upholstery,
                    "InnerThighPadR",
                    Vec3::new(0.12, 0.0, 0.0),
                    Vec3::new(0.22, 0.30, 0.16),
                );
            })
            .id();
        stack = child_box(
            child,
            meshes,
            &mats.black,
            "HipAdductionStack",
            Vec3::new(0.0, 0.50, -0.52),
            Vec3::new(0.40, 0.84, 0.18),
        );
    });
    attach_anim(
        commands,
        pad_left,
        root,
        Vec3::new(-0.28, 0.80, 0.02),
        Quat::IDENTITY,
        MachineMotionKind::RotateZ(-0.34),
    );
    attach_anim(
        commands,
        pad_right,
        root,
        Vec3::new(0.28, 0.80, 0.02),
        Quat::IDENTITY,
        MachineMotionKind::RotateZ(0.34),
    );
    attach_anim(
        commands,
        stack,
        root,
        Vec3::new(0.0, 0.50, -0.52),
        Quat::IDENTITY,
        MachineMotionKind::Translate(Vec3::new(0.0, 0.28, 0.0)),
    );
    obstacle(obstacles, -3.3, 4.8, 1.7, 1.5);

    // 4. Curl femoral sentado: rodillo posterior y pila de placas.
    let root = machine_root(
        commands,
        "Legs_HamstringCurl",
        Vec3::new(-1.45, 0.0, 4.8),
        0.0,
    );
    commands.entity(root).insert(InteractionPoint {
        action: InteractionAction::UseMachine,
        label: "Curl femoral",
        pose: CharacterPose::HamstringCurl,
        radius: 2.1,
        snap_offset: Vec3::new(0.0, 0.05, 0.24),
        snap_rotation: PI,
        exit_offset: Vec3::new(0.0, 0.0, -1.20),
    });
    frame(commands, meshes, mats, root, "HamstringCurl", 1.45, 1.45, 1.35);
    let mut roller_arm = Entity::PLACEHOLDER;
    let mut stack = Entity::PLACEHOLDER;
    commands.entity(root).with_children(|child| {
        child_box(
            child,
            meshes,
            &mats.upholstery_red,
            "HamstringSeat",
            Vec3::new(0.0, 0.52, 0.22),
            Vec3::new(0.58, 0.12, 0.54),
        );
        child_box_rotated(
            child,
            meshes,
            &mats.upholstery_red,
            "HamstringBack",
            Vec3::new(0.0, 0.84, 0.46),
            Vec3::new(0.58, 0.68, 0.12),
            Quat::from_rotation_x(0.24),
        );
        stack = child_box(
            child,
            meshes,
            &mats.black,
            "HamstringStack",
            Vec3::new(0.0, 0.50, -0.52),
            Vec3::new(0.40, 0.86, 0.18),
        );
        roller_arm = child
            .spawn((
                Name::new("HamstringRollerArm"),
                SpatialBundle {
                    transform: Transform::from_xyz(0.0, 0.56, -0.08),
                    ..default()
                },
            ))
            .with_children(|arm| {
                child_cylinder(
                    arm,
                    meshes,
                    &mats.chrome,
                    "HamstringShaft",
                    Vec3::new(0.0, -0.12, -0.12),
                    0.028,
                    0.36,
                    'y',
                );
                child_cylinder(
                    arm,
                    meshes,
                    &mats.upholstery,
                    "HamstringRoller",
                    Vec3::new(0.0, -0.28, -0.16),
                    0.10,
                    0.62,
                    'x',
                );
            })
            .id();
    });
    attach_anim(
        commands,
        roller_arm,
        root,
        Vec3::new(0.0, 0.56, -0.08),
        Quat::IDENTITY,
        MachineMotionKind::RotateX(-1.10),
    );
    attach_anim(
        commands,
        stack,
        root,
        Vec3::new(0.0, 0.50, -0.52),
        Quat::IDENTITY,
        MachineMotionKind::Translate(Vec3::new(0.0, 0.28, 0.0)),
    );
    obstacle(obstacles, -1.45, 4.8, 1.6, 1.5);

    // 5. Elípticas: pedales y brazos que giran en sincronía con la zancada.
    for (i, x) in [-7.5_f32, -5.5].into_iter().enumerate() {
        let root = machine_root(
            commands,
            format!("Cardio_Elliptical{i}"),
            Vec3::new(x, 0.0, 3.6),
            0.0,
        );
        commands.entity(root).insert(InteractionPoint {
            action: InteractionAction::UseMachine,
            label: "Elíptica",
            pose: CharacterPose::Elliptical,
            radius: 2.2,
            snap_offset: Vec3::new(0.0, 0.34, 0.20),
            snap_rotation: PI,
            exit_offset: Vec3::new(0.0, 0.0, -1.20),
        });
        let mut pedal_group = Entity::PLACEHOLDER;
        let mut handle_group = Entity::PLACEHOLDER;
        commands.entity(root).with_children(|child| {
            child_box(
                child,
                meshes,
                &mats.dark_steel,
                "EllipticalBase",
                Vec3::new(0.0, 0.06, 0.0),
                Vec3::new(0.58, 0.10, 1.35),
            );
            child_cylinder(
                child,
                meshes,
                &mats.rubber,
                "EllipticalFlywheel",
                Vec3::new(0.0, 0.40, -0.42),
                0.30,
                0.10,
                'x',
            );
            child_cylinder(
                child,
                meshes,
                &mats.chrome,
                "EllipticalMast",
                Vec3::new(0.0, 0.86, -0.26),
                0.038,
                1.20,
                'y',
            );
            child_box(
                child,
                meshes,
                &mats.screen,
                "EllipticalConsole",
                Vec3::new(0.0, 1.44, -0.28),
                Vec3::new(0.56, 0.28, 0.12),
            );
            pedal_group = child
                .spawn((
                    Name::new("EllipticalPedals"),
                    SpatialBundle {
                        transform: Transform::from_xyz(0.0, 0.38, 0.0),
                        ..default()
                    },
                ))
                .with_children(|p| {
                    for x in [-0.20_f32, 0.20] {
                        child_box(
                            p,
                            meshes,
                            &mats.teal,
                            format!("EllipticalPedal{x}"),
                            Vec3::new(x, 0.0, 0.18),
                            Vec3::new(0.16, 0.06, 0.52),
                        );
                    }
                })
                .id();
            handle_group = child
                .spawn((
                    Name::new("EllipticalHandles"),
                    SpatialBundle {
                        transform: Transform::from_xyz(0.0, 1.08, -0.18),
                        ..default()
                    },
                ))
                .with_children(|h| {
                    for x in [-0.24_f32, 0.24] {
                        child_cylinder(
                            h,
                            meshes,
                            &mats.chrome,
                            format!("EllipticalGrip{x}"),
                            Vec3::new(x, 0.0, 0.0),
                            0.035,
                            0.72,
                            'y',
                        );
                    }
                })
                .id();
        });
        attach_anim(
            commands,
            pedal_group,
            root,
            Vec3::new(0.0, 0.38, 0.0),
            Quat::IDENTITY,
            MachineMotionKind::SpinX(-std::f32::consts::TAU),
        );
        attach_anim(
            commands,
            handle_group,
            root,
            Vec3::new(0.0, 1.08, -0.18),
            Quat::IDENTITY,
            MachineMotionKind::RotateZ(0.36),
        );
        obstacle(obstacles, x, 3.6, 0.90, 1.50);
    }

    // 6. Escaladora: banco de peldaños, pasamanos y consola frontal.
    let root = machine_root(
        commands,
        "Cardio_StairClimber",
        Vec3::new(7.4, 0.0, 3.6),
        0.0,
    );
    commands.entity(root).insert(InteractionPoint {
        action: InteractionAction::UseMachine,
        label: "Escaladora",
        pose: CharacterPose::StairClimber,
        radius: 2.2,
        snap_offset: Vec3::new(0.0, 0.34, 0.20),
        snap_rotation: PI,
        exit_offset: Vec3::new(0.0, 0.0, -1.20),
    });
    frame(commands, meshes, mats, root, "StairClimber", 1.35, 2.35, 1.45);
    let mut steps = Entity::PLACEHOLDER;
    commands.entity(root).with_children(|child| {
        child_box(
            child,
            meshes,
            &mats.dark_steel,
            "StairBase",
            Vec3::new(0.0, 0.08, 0.16),
            Vec3::new(0.82, 0.16, 0.92),
        );
        child_box(
            child,
            meshes,
            &mats.screen,
            "StairConsole",
            Vec3::new(0.0, 1.56, -0.48),
            Vec3::new(0.66, 0.34, 0.12),
        );
        steps = child
            .spawn((
                Name::new("StairSteps"),
                SpatialBundle {
                    transform: Transform::from_xyz(0.0, 0.18, 0.20),
                    ..default()
                },
            ))
            .with_children(|s| {
                for (i, z) in [-0.30_f32, -0.04, 0.22, 0.48].into_iter().enumerate() {
                    child_box(
                        s,
                        meshes,
                        &mats.rubber,
                        format!("StairStep{i}"),
                        Vec3::new(0.0, i as f32 * 0.10, z),
                        Vec3::new(0.62, 0.10, 0.22),
                    );
                }
            })
            .id();
        for x in [-0.42_f32, 0.42] {
            child_cylinder(
                child,
                meshes,
                &mats.chrome,
                format!("StairHandrail{x}"),
                Vec3::new(x, 1.16, -0.16),
                0.035,
                1.50,
                'y',
            );
        }
    });
    attach_anim(
        commands,
        steps,
        root,
        Vec3::new(0.0, 0.18, 0.20),
        Quat::IDENTITY,
        MachineMotionKind::Translate(Vec3::new(0.0, 0.10, -0.12)),
    );
    obstacle(obstacles, 7.4, 3.6, 1.25, 1.40);
}

// ---------------------------------------------------------------------------
// Pesas libres
// ---------------------------------------------------------------------------

fn spawn_free_weights_zone(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    mats: &GymMaterials,
    obstacles: &mut ResMut<GymObstacles>,
) {
    // 1. Rack de sentadillas con barra olímpica de discos redondeados y collares amarillos.
    let root = machine_root(commands, "FreeWeights_SquatRack", Vec3::new(5.0, 0.0, 7.4), 0.0);
    commands.entity(root).insert(InteractionPoint {
        action: InteractionAction::UseMachine,
        label: "Sentadilla con barra",
        pose: CharacterPose::SquatRack,
        radius: 2.3,
        snap_offset: Vec3::new(0.0, 0.0, 0.08),
        snap_rotation: 0.0,
        exit_offset: Vec3::new(0.0, 0.0, -1.45),
    });
    frame(commands, meshes, mats, root, "SquatRack", 2.2, 2.45, 1.6);
    let mut squat_bar = Entity::PLACEHOLDER;
    commands.entity(root).with_children(|child| {
        for x in [-0.82_f32, 0.82] {
            child_box(
                child,
                meshes,
                &mats.yellow,
                format!("SquatHook{x}"),
                Vec3::new(x, 1.42, 0.0),
                Vec3::new(0.10, 0.10, 0.28),
            );
        }
        squat_bar = child
            .spawn((
                Name::new("SquatBarAssembly"),
                SpatialBundle {
                    transform: Transform::from_xyz(0.0, 1.42, 0.0),
                    ..default()
                },
            ))
            .with_children(|b| {
                child_cylinder(b, meshes, &mats.chrome, "SquatBar", Vec3::ZERO, 0.040, 2.35, 'x');
                child_round_barbell_plates(b, meshes, mats, 0.0, 0.0, 0.96, "Squat");
            })
            .id();
    });
    attach_anim(
        commands,
        squat_bar,
        root,
        Vec3::new(0.0, 1.42, 0.0),
        Quat::IDENTITY,
        MachineMotionKind::Translate(Vec3::new(0.0, -0.34, -0.05)),
    );
    obstacle(obstacles, 5.0, 7.4, 2.3, 1.7);

    // 2. Rack de mancuernas hexagonales (con collares amarillos como en las referencias).
    let root = machine_root(commands, "FreeWeights_DumbbellRack", Vec3::new(7.6, 0.0, 7.4), 0.0);
    commands.entity(root).insert(InteractionPoint {
        action: InteractionAction::UseMachine,
        label: "Sentadilla con mancuernas",
        pose: CharacterPose::DumbbellSquat,
        radius: 2.2,
        snap_offset: Vec3::new(0.0, 0.0, -0.95),
        snap_rotation: PI,
        exit_offset: Vec3::new(0.0, 0.0, -1.25),
    });
    commands.entity(root).with_children(|child| {
        for x in [-0.96_f32, 0.96] {
            for z in [-0.30_f32, 0.30] {
                child_cylinder(
                    child,
                    meshes,
                    &mats.dark_steel,
                    format!("RackPost{x}{z}"),
                    Vec3::new(x, 0.46, z),
                    0.04,
                    0.92,
                    'y',
                );
            }
        }
        for (level, y) in [("Lower", 0.42), ("Upper", 0.82)] {
            child_box(
                child,
                meshes,
                &mats.steel,
                format!("DumbbellShelf{level}"),
                Vec3::new(0.0, y, 0.0),
                Vec3::new(1.9, 0.06, 0.6),
            );
            for (index, x) in [-0.66_f32, -0.22, 0.22, 0.66].into_iter().enumerate() {
                child_hex_dumbbell(
                    child,
                    meshes,
                    mats,
                    Vec3::new(x, y + 0.12, 0.0),
                    format!("Dumbbell{level}{index}"),
                );
            }
        }
    });
    obstacle(obstacles, 7.6, 7.4, 2.1, 0.9);

    // 3. Banco plano con mancuernas hexagonales.
    let root = machine_root(commands, "FreeWeights_FlatBench", Vec3::new(5.0, 0.0, 5.7), 0.0);
    commands.entity(root).insert(InteractionPoint {
        action: InteractionAction::UseMachine,
        label: "Press con mancuernas",
        pose: CharacterPose::DumbbellPress,
        radius: 2.2,
        snap_offset: Vec3::new(0.0, 0.04, 0.20),
        snap_rotation: 0.0,
        exit_offset: Vec3::new(-1.15, 0.0, 0.0),
    });
    commands.entity(root).with_children(|child| {
        child_box(
            child,
            meshes,
            &mats.upholstery,
            "FlatBenchTop",
            Vec3::new(0.0, 0.52, 0.0),
            Vec3::new(0.46, 0.14, 1.38),
        );
        for x in [-0.18_f32, 0.18] {
            for z in [-0.52_f32, 0.52] {
                child_cylinder(
                    child,
                    meshes,
                    &mats.dark_steel,
                    format!("FlatBenchLeg{x}{z}"),
                    Vec3::new(x, 0.24, z),
                    0.042,
                    0.48,
                    'y',
                );
            }
        }
    });
    obstacle(obstacles, 5.0, 5.7, 1.0, 1.5);

    // 4. Árbol de discos redondeados con collares amarillos.
    let root = machine_root(commands, "FreeWeights_PlateTree", Vec3::new(8.4, 0.0, 5.7), 0.0);
    commands.entity(root).insert(InteractionPoint {
        action: InteractionAction::UseMachine,
        label: "Curl con mancuernas",
        pose: CharacterPose::DumbbellCurl,
        radius: 2.1,
        snap_offset: Vec3::new(0.0, 0.0, -0.95),
        snap_rotation: PI,
        exit_offset: Vec3::new(0.0, 0.0, -1.25),
    });
    commands.entity(root).with_children(|child| {
        child_cylinder(
            child,
            meshes,
            &mats.dark_steel,
            "PlateTreeBase",
            Vec3::new(0.0, 0.04, 0.0),
            0.40,
            0.08,
            'y',
        );
        child_cylinder(
            child,
            meshes,
            &mats.chrome,
            "PlateTreePole",
            Vec3::new(0.0, 0.65, 0.0),
            0.05,
            1.28,
            'y',
        );
        child_cylinder(
            child,
            meshes,
            &mats.yellow,
            "PlateTreeTopCap",
            Vec3::new(0.0, 1.28, 0.0),
            0.068,
            0.06,
            'y',
        );
        for (i, (y, r)) in [(0.32_f32, 0.34), (0.64, 0.28), (0.94, 0.22)].into_iter().enumerate() {
            child_cylinder(
                child,
                meshes,
                &mats.rubber,
                format!("StoredPlate{i}"),
                Vec3::new(0.0, y, 0.0),
                r,
                0.065,
                'y',
            );
        }
    });
    obstacle(obstacles, 8.4, 5.7, 0.85, 0.85);
}

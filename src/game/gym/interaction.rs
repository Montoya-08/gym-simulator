//! Sistema de interacción con máquinas del gimnasio.
//!
//! Permite al jugador acercarse a cualquier máquina, pulsar `E` para iniciar
//! el ejercicio específico de esa máquina (con postura real, colocación exacta
//! y animación sincronizada de las piezas móviles de la máquina), y pulsar `E`
//! de nuevo para bajar a un punto seguro en el pasillo.

use std::f32::consts::TAU;

use bevy::prelude::*;

use crate::game::UiFont;
use crate::game::character::{CharacterPose, CharacterSelection};
use crate::game::player::Player;

/// Punto de interacción con una máquina o estación del gimnasio.
#[derive(Component)]
pub struct InteractionPoint {
    /// Tipo de acción que se puede realizar.
    #[allow(dead_code)]
    pub action: InteractionAction,
    /// Nombre legible de la máquina o ejercicio para mostrar en pantalla.
    pub label: &'static str,
    /// Pose / ejercicio real que ejecuta el personaje en esta máquina.
    pub pose: CharacterPose,
    /// Radio de detección en metros.
    pub radius: f32,
    /// Desplazamiento desde la raíz de la máquina al usarla.
    pub snap_offset: Vec3,
    /// Rotación en yaw (radianes) que adopta el personaje al subirse.
    pub snap_rotation: f32,
    /// Desplazamiento seguro en el pasillo al bajar de la máquina.
    pub exit_offset: Vec3,
}

/// Datos de diseño de una estación. Mantiene separados los datos de gameplay
/// de la geometría para que luego puedan conectarse peso, fuerza y animaciones
/// de rendimiento sin rehacer los modelos.
#[derive(Component, Clone, Debug)]
pub struct MachineSpec {
    pub category: &'static str,
    pub description: &'static str,
    pub muscles: &'static str,
    pub grip_points: Vec<Vec3>,
    /// Progreso normalizado permitido por la máquina [mínimo, máximo].
    pub movement_limits: Vec2,
    pub load_range_kg: Vec2,
}

/// Punto de agarre etiquetado dentro de la jerarquía de una máquina.
#[allow(dead_code)]
#[derive(Component, Clone, Debug)]
pub struct MachineGripPoint {
    pub machine: Entity,
    pub index: usize,
}

/// Estado mínimo de carga preparado para conectarse al sistema de fuerza.
#[allow(dead_code)]
#[derive(Component, Clone, Debug, Default)]
pub struct MachineLoadout {
    pub selected_load_kg: f32,
    pub applied_force: f32,
    pub repetitions: u32,
}

impl MachineSpec {
    /// Perfil inicial de cada ejercicio. Los valores de carga son una base de
    /// gameplay y no pretenden sustituir un sistema de fuerza posterior.
    pub fn for_pose(pose: CharacterPose) -> Self {
        let (category, description, muscles, grip_points, movement_limits, load_range_kg) = match pose {
            CharacterPose::BenchPress => (
                "Peso libre",
                "Press horizontal con barra sobre banco plano.",
                "Pectoral, tríceps y deltoides anterior",
                vec![Vec3::new(0.0, 1.02, -0.32)],
                Vec2::new(0.0, 1.0),
                Vec2::new(20.0, 180.0),
            ),
            CharacterPose::ChestPress => (
                "Máquina guiada",
                "Empuje sentado de dos agarres al frente.",
                "Pectoral y tríceps",
                vec![Vec3::new(-0.38, 1.02, 0.30), Vec3::new(0.38, 1.02, 0.30)],
                Vec2::new(0.0, 1.0),
                Vec2::new(5.0, 120.0),
            ),
            CharacterPose::LatPulldown => (
                "Polea",
                "Jalón vertical de barra hacia el pecho.",
                "Dorsal ancho, bíceps y romboides",
                vec![Vec3::new(-0.58, 1.78, 0.06), Vec3::new(0.58, 1.78, 0.06)],
                Vec2::new(0.0, 1.0),
                Vec2::new(5.0, 110.0),
            ),
            CharacterPose::SeatedRow => (
                "Máquina guiada",
                "Remo sentado con apoyo pectoral.",
                "Dorsal, trapecio medio y bíceps",
                vec![Vec3::new(-0.22, 0.88, 0.06), Vec3::new(0.22, 0.88, 0.06)],
                Vec2::new(0.0, 1.0),
                Vec2::new(5.0, 110.0),
            ),
            CharacterPose::ShoulderPress => (
                "Máquina guiada",
                "Press sentado con recorrido vertical.",
                "Deltoides y tríceps",
                vec![Vec3::new(-0.40, 1.26, 0.12), Vec3::new(0.40, 1.26, 0.12)],
                Vec2::new(0.0, 1.0),
                Vec2::new(5.0, 90.0),
            ),
            CharacterPose::LateralRaise => (
                "Máquina guiada",
                "Elevación lateral con almohadillas para los codos.",
                "Deltoides medio",
                vec![Vec3::new(-0.40, 0.94, 0.20), Vec3::new(0.40, 0.94, 0.20)],
                Vec2::new(0.0, 1.0),
                Vec2::new(2.5, 55.0),
            ),
            CharacterPose::BicepCurl => (
                "Máquina guiada",
                "Curl predicador con barra corta.",
                "Bíceps y braquial anterior",
                vec![Vec3::new(0.0, 0.72, -0.26)],
                Vec2::new(0.0, 1.0),
                Vec2::new(2.5, 55.0),
            ),
            CharacterPose::TricepPushdown => (
                "Polea",
                "Extensión de tríceps desde polea alta.",
                "Tríceps y core",
                vec![Vec3::new(-0.28, 1.18, -0.02), Vec3::new(0.28, 1.18, -0.02)],
                Vec2::new(0.0, 1.0),
                Vec2::new(2.5, 65.0),
            ),
            CharacterPose::TreadmillRun => (
                "Cardio",
                "Cinta con banda continua y consola.",
                "Tren inferior y sistema cardiovascular",
                vec![Vec3::new(0.0, 1.36, -0.75)],
                Vec2::new(0.0, 1.0),
                Vec2::new(0.0, 0.0),
            ),
            CharacterPose::StationaryBike => (
                "Cardio",
                "Bicicleta estática con pedaleo circular.",
                "Cuádriceps, glúteos y cardio",
                vec![Vec3::new(0.0, 1.05, -0.34)],
                Vec2::new(0.0, 1.0),
                Vec2::new(0.0, 0.0),
            ),
            CharacterPose::Elliptical => (
                "Cardio",
                "Elíptica de bajo impacto con brazos móviles.",
                "Glúteos, piernas y sistema cardiovascular",
                vec![Vec3::new(-0.24, 1.32, -0.30), Vec3::new(0.24, 1.32, -0.30)],
                Vec2::new(0.0, 1.0),
                Vec2::new(0.0, 0.0),
            ),
            CharacterPose::StairClimber => (
                "Cardio",
                "Escaladora con peldaños de altura controlada.",
                "Glúteos, cuádriceps y pantorrillas",
                vec![Vec3::new(-0.28, 1.45, -0.25), Vec3::new(0.28, 1.45, -0.25)],
                Vec2::new(0.0, 1.0),
                Vec2::new(0.0, 0.0),
            ),
            CharacterPose::LegPress => (
                "Piernas",
                "Empuje de plataforma con respaldo reclinado.",
                "Cuádriceps, glúteos e isquiosurales",
                vec![Vec3::new(-0.26, 0.92, -0.44), Vec3::new(0.26, 0.92, -0.44)],
                Vec2::new(0.0, 1.0),
                Vec2::new(20.0, 260.0),
            ),
            CharacterPose::HackSquat => (
                "Piernas",
                "Jaca / hack squat con carro guiado para sentadilla.",
                "Cuádriceps, glúteos e isquiosurales",
                vec![Vec3::new(-0.32, 1.55, 0.28), Vec3::new(0.32, 1.55, 0.28)],
                Vec2::new(0.0, 1.0),
                Vec2::new(20.0, 280.0),
            ),
            CharacterPose::SmithSquat => (
                "Peso guiado",
                "Sentadilla con barra Smith de recorrido vertical.",
                "Cuádriceps, glúteos y core",
                vec![Vec3::new(0.0, 1.45, 0.0)],
                Vec2::new(0.0, 1.0),
                Vec2::new(10.0, 220.0),
            ),
            CharacterPose::LegExtension => (
                "Piernas",
                "Extensión de rodilla con rodillo acolchado.",
                "Cuádriceps",
                vec![Vec3::new(0.0, 0.30, -0.20)],
                Vec2::new(0.0, 1.0),
                Vec2::new(2.5, 75.0),
            ),
            CharacterPose::HipAdduction => (
                "Piernas",
                "Aducción de cadera sentado con almohadillas regulables.",
                "Aductores y suelo pélvico",
                vec![Vec3::new(-0.36, 0.88, 0.08), Vec3::new(0.36, 0.88, 0.08)],
                Vec2::new(0.0, 1.0),
                Vec2::new(2.5, 90.0),
            ),
            CharacterPose::HamstringCurl => (
                "Piernas",
                "Curl femoral sentado con rodillo posterior.",
                "Isquiosurales y gemelos",
                vec![Vec3::new(-0.28, 0.64, -0.16), Vec3::new(0.28, 0.64, -0.16)],
                Vec2::new(0.0, 1.0),
                Vec2::new(2.5, 90.0),
            ),
            CharacterPose::SquatRack => (
                "Peso libre",
                "Sentadilla con barra olímpica y rack abierto.",
                "Cuádriceps, glúteos, espalda y core",
                vec![Vec3::new(0.0, 1.42, 0.0)],
                Vec2::new(0.0, 1.0),
                Vec2::new(20.0, 220.0),
            ),
            CharacterPose::DumbbellSquat => (
                "Peso libre",
                "Sentadilla con dos mancuernas hexagonales.",
                "Piernas, glúteos y core",
                vec![Vec3::new(-0.28, 0.98, -0.06), Vec3::new(0.28, 0.98, -0.06)],
                Vec2::new(0.0, 1.0),
                Vec2::new(2.0, 60.0),
            ),
            CharacterPose::DumbbellCurl => (
                "Peso libre",
                "Curl alterno de bíceps con mancuernas.",
                "Bíceps y antebrazos",
                vec![Vec3::new(-0.28, 0.80, 0.06), Vec3::new(0.28, 0.80, 0.06)],
                Vec2::new(0.0, 1.0),
                Vec2::new(2.0, 50.0),
            ),
            CharacterPose::DumbbellPress => (
                "Peso libre",
                "Press horizontal con dos mancuernas.",
                "Pectoral, tríceps y deltoides anterior",
                vec![Vec3::new(-0.24, 1.18, 0.0), Vec3::new(0.24, 1.18, 0.0)],
                Vec2::new(0.0, 1.0),
                Vec2::new(2.0, 70.0),
            ),
            CharacterPose::Idle
            | CharacterPose::Walk
            | CharacterPose::Run
            | CharacterPose::Sit
            | CharacterPose::Grab => (
                "General",
                "Punto de entrenamiento.",
                "Movimiento general",
                Vec::new(),
                Vec2::new(0.0, 1.0),
                Vec2::ZERO,
            ),
        };

        Self {
            category,
            description,
            muscles,
            grip_points,
            movement_limits,
            load_range_kg,
        }
    }
}

/// Tipo de interacción disponible en un punto.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InteractionAction {
    UseMachine,
}

/// Movimiento aplicado a una pieza móvil de máquina durante el ejercicio.
#[derive(Clone, Copy, Debug)]
pub enum MachineMotionKind {
    /// Traslada la pieza un delta proporcional al progreso del ejercicio [0..1].
    Translate(Vec3),
    /// Rota la pieza alrededor de su eje X local según el progreso [0..1].
    RotateX(f32),
    /// Rota la pieza alrededor de su eje Z local según el progreso [0..1].
    RotateZ(f32),
    /// Gira continuamente (por ejemplo, pedales de bicicleta estática).
    SpinX(f32),
}

/// Componente para animar barras, placas de peso, agarres o pedales de una máquina.
#[derive(Component)]
pub struct MachineAnimatedPart {
    pub machine: Entity,
    pub base_translation: Vec3,
    pub base_rotation: Quat,
    pub kind: MachineMotionKind,
    /// Límites normalizados de esta pieza para futuras cargas/controles.
    pub progress_limits: Vec2,
}

/// Estado de interacción actual del jugador.
#[derive(Resource, Default)]
pub struct MachineInteraction {
    /// Entidad con `InteractionPoint` más cercana (si hay una dentro del radio).
    pub nearby: Option<Entity>,
    /// Estación seleccionada por proximidad o con `Tab`.
    pub selected: Option<Entity>,
    /// Máquina que el jugador está usando actualmente (None si no usa ninguna).
    pub using: Option<Entity>,
    /// Pose del ejercicio activo.
    pub active_pose: Option<CharacterPose>,
    /// Tiempo acumulado usando la máquina actual (para sincronizar piezas móviles).
    pub elapsed: f32,
}

/// Componente del indicador en pantalla ("E - Usar máquina").
#[derive(Component)]
pub struct InteractionPrompt;

/// Panel de información contextual de la máquina seleccionada.
#[derive(Component)]
pub struct MachineInfoPanel;

/// Plugin de interacción con máquinas.
pub struct InteractionPlugin;

impl Plugin for InteractionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MachineInteraction>().add_systems(
            Update,
            (
                ensure_machine_specs,
                detect_nearby_interaction_points,
                cycle_machine_selection,
                update_interaction_prompt,
                update_machine_info_panel,
                handle_machine_interaction,
                animate_active_machine_parts,
            )
                .chain(),
        );
    }
}

/// Completa el contrato de datos en las estaciones antiguas sin alterar sus
/// componentes de interacción ni sus modelos ya construidos.
fn ensure_machine_specs(
    mut commands: Commands,
    points_q: Query<(Entity, &InteractionPoint, Option<&MachineSpec>)>,
) {
    for (entity, point, spec) in &points_q {
        if spec.is_none() {
            let machine_spec = MachineSpec::for_pose(point.pose);
            let grip_points = machine_spec.grip_points.clone();
            commands
                .entity(entity)
                .insert((machine_spec, MachineLoadout::default()))
                .with_children(|children| {
                    for (index, position) in grip_points.into_iter().enumerate() {
                        children.spawn((
                            MachineGripPoint {
                                machine: entity,
                                index,
                            },
                            Name::new(format!("GripPoint{index}")),
                            SpatialBundle {
                                transform: Transform::from_translation(position),
                                ..default()
                            },
                        ));
                    }
                });
        }
    }
}

/// Detecta qué punto de interacción está más cerca del jugador.
fn detect_nearby_interaction_points(
    mut interaction: ResMut<MachineInteraction>,
    player_q: Query<&Transform, (With<Player>, Without<InteractionPoint>)>,
    points_q: Query<(Entity, &Transform, &InteractionPoint), Without<Player>>,
) {
    let Ok(player_transform) = player_q.get_single() else {
        return;
    };
    let player_pos = player_transform.translation;

    let mut closest: Option<(Entity, f32)> = None;
    for (entity, transform, point) in &points_q {
        let distance = player_pos.distance(transform.translation);
        if distance <= point.radius {
            match closest {
                None => closest = Some((entity, distance)),
                Some((_, best_dist)) if distance < best_dist => {
                    closest = Some((entity, distance));
                }
                _ => {}
            }
        }
    }

    interaction.nearby = closest.map(|(e, _)| e);

    let selected_is_valid = interaction.selected.is_some_and(|selected| {
        points_q
            .get(selected)
            .map(|(_, transform, point)| player_pos.distance(transform.translation) <= point.radius)
            .unwrap_or(false)
    });
    if !selected_is_valid {
        interaction.selected = interaction.nearby;
    }
}

/// Permite recorrer las máquinas cercanas sin perder la selección por
/// proximidad. Es útil cuando dos estaciones comparten pasillo.
fn cycle_machine_selection(
    keys: Res<ButtonInput<KeyCode>>,
    mut interaction: ResMut<MachineInteraction>,
    player_q: Query<&Transform, (With<Player>, Without<InteractionPoint>)>,
    points_q: Query<(Entity, &Transform, &InteractionPoint), Without<Player>>,
) {
    if !keys.just_pressed(KeyCode::Tab) || interaction.using.is_some() {
        return;
    }
    let Ok(player_transform) = player_q.get_single() else {
        return;
    };
    let mut candidates: Vec<(Entity, f32)> = points_q
        .iter()
        .filter_map(|(entity, transform, point)| {
            let distance = player_transform.translation.distance(transform.translation);
            (distance <= point.radius).then_some((entity, distance))
        })
        .collect();
    candidates.sort_by(|a, b| a.1.total_cmp(&b.1));
    if candidates.is_empty() {
        interaction.selected = None;
        return;
    }
    let current = interaction.selected;
    let next_index = current
        .and_then(|entity| candidates.iter().position(|(candidate, _)| *candidate == entity))
        .map(|index| (index + 1) % candidates.len())
        .unwrap_or(0);
    interaction.selected = Some(candidates[next_index].0);
}

/// Muestra u oculta el prompt de interacción con fuente compatible con tildes (`á`).
fn update_interaction_prompt(
    mut commands: Commands,
    ui_font: Res<UiFont>,
    interaction: Res<MachineInteraction>,
    points_q: Query<&InteractionPoint>,
    mut prompt_q: Query<(&mut Text, &mut Visibility), With<InteractionPrompt>>,
) {
    let prompt_message = if let Some(using_entity) = interaction.using {
        points_q
            .get(using_entity)
            .map(|p| format!("E - Bajar de {} ({})", p.label, "en ejercicio"))
            .unwrap_or_else(|_| "E - Bajar de la máquina".to_string())
    } else if let Some(nearby_entity) = interaction.nearby {
        points_q
            .get(nearby_entity)
            .map(|p| format!("E - Usar máquina: {}", p.label))
            .unwrap_or_else(|_| "E - Usar máquina".to_string())
    } else {
        String::new()
    };

    let Ok((mut text, mut visibility)) = prompt_q.get_single_mut() else {
        if !prompt_message.is_empty() {
            commands.spawn((
                InteractionPrompt,
                TextBundle::from_section(
                    prompt_message,
                    TextStyle {
                        font: ui_font.0.clone(),
                        font_size: 20.0,
                        color: Color::srgb(1.0, 0.90, 0.30),
                    },
                )
                .with_style(Style {
                    position_type: PositionType::Absolute,
                    bottom: Val::Px(28.0),
                    left: Val::Px(24.0),
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                    ..default()
                })
                .with_background_color(Color::srgba(0.08, 0.14, 0.18, 0.72)),
            ));
        }
        return;
    };

    if prompt_message.is_empty() {
        *visibility = Visibility::Hidden;
    } else {
        text.sections[0].value = prompt_message;
        *visibility = Visibility::Inherited;
    }
}

/// Presenta la ficha de la estación seleccionada sin obligar al jugador a
/// iniciar el ejercicio.
fn update_machine_info_panel(
    mut commands: Commands,
    ui_font: Res<UiFont>,
    interaction: Res<MachineInteraction>,
    points_q: Query<&InteractionPoint>,
    specs_q: Query<&MachineSpec>,
    mut panel_q: Query<(&mut Text, &mut Visibility), With<MachineInfoPanel>>,
) {
    let selected = interaction.selected.or(interaction.nearby);
    let panel_message = selected.and_then(|entity| {
        let point = points_q.get(entity).ok()?;
        let spec = specs_q.get(entity).ok()?;
        Some(format!(
            "{}\n{} ({})\nMúsculos: {}\nAgarres: {} | Recorrido: {:.0}-{:.0}%\nCarga prevista: {:.0}-{:.0} kg\nTAB: seleccionar otra estación",
            point.label,
            spec.description,
            spec.category,
            spec.muscles,
            spec.grip_points.len(),
            spec.movement_limits.x * 100.0,
            spec.movement_limits.y * 100.0,
            spec.load_range_kg.x,
            spec.load_range_kg.y,
        ))
    });

    let Ok((mut text, mut visibility)) = panel_q.get_single_mut() else {
        if let Some(message) = panel_message {
            commands.spawn((
                MachineInfoPanel,
                TextBundle::from_section(
                    message,
                    TextStyle {
                        font: ui_font.0.clone(),
                        font_size: 15.0,
                        color: Color::WHITE,
                    },
                )
                .with_style(Style {
                    position_type: PositionType::Absolute,
                    top: Val::Px(118.0),
                    right: Val::Px(18.0),
                    max_width: Val::Px(340.0),
                    padding: UiRect::all(Val::Px(12.0)),
                    ..default()
                })
                .with_background_color(Color::srgba(0.04, 0.09, 0.12, 0.82)),
            ));
        }
        return;
    };

    if let Some(message) = panel_message {
        text.sections[0].value = message;
        *visibility = Visibility::Inherited;
    } else {
        *visibility = Visibility::Hidden;
    }
}

/// Gestiona subir/bajar de la máquina al pulsar `E`.
fn handle_machine_interaction(
    keys: Res<ButtonInput<KeyCode>>,
    mut interaction: ResMut<MachineInteraction>,
    mut selection: ResMut<CharacterSelection>,
    mut player_q: Query<&mut Transform, (With<Player>, Without<InteractionPoint>)>,
    points_q: Query<(&Transform, &InteractionPoint), Without<Player>>,
    mut parts_q: Query<(&MachineAnimatedPart, &mut Transform), (Without<Player>, Without<InteractionPoint>)>,
) {
    let Ok(mut player_transform) = player_q.get_single_mut() else {
        return;
    };

    if interaction.using.is_none() {
        if keys.just_pressed(KeyCode::KeyE) {
            if let Some(nearby_entity) = interaction.selected.or(interaction.nearby) {
                if let Ok((point_transform, point)) = points_q.get(nearby_entity) {
                    let snap_pos =
                        point_transform.translation + point_transform.rotation * point.snap_offset;
                    let snap_rot =
                        point_transform.rotation * Quat::from_rotation_y(point.snap_rotation);
                    player_transform.translation = snap_pos;
                    player_transform.rotation = snap_rot;

                    interaction.using = Some(nearby_entity);
                    interaction.selected = Some(nearby_entity);
                    interaction.active_pose = Some(point.pose);
                    interaction.elapsed = 0.0;
                    selection.forced_pose = Some(point.pose);
                }
            }
        }
    } else if keys.just_pressed(KeyCode::KeyE) {
        let used_entity = interaction.using;
        if let Some(used_entity) = used_entity {
            if let Ok((point_transform, point)) = points_q.get(used_entity) {
                let exit_pos =
                    point_transform.translation + point_transform.rotation * point.exit_offset;
                player_transform.translation = exit_pos;
            }
            for (part, mut part_tf) in &mut parts_q {
                if part.machine == used_entity {
                    part_tf.translation = part.base_translation;
                    part_tf.rotation = part.base_rotation;
                }
            }
        }
        interaction.using = None;
        interaction.selected = used_entity;
        interaction.active_pose = None;
        interaction.elapsed = 0.0;
        selection.forced_pose = None;
    }
}

/// Anima las barras, placas de peso y pedales de la máquina que el jugador está usando.
fn animate_active_machine_parts(
    time: Res<Time>,
    mut interaction: ResMut<MachineInteraction>,
    mut parts_q: Query<(&MachineAnimatedPart, &mut Transform)>,
) {
    let Some(used_machine) = interaction.using else {
        return;
    };
    let Some(pose) = interaction.active_pose else {
        return;
    };

    interaction.elapsed += time.delta_seconds();
    let cycle = pose.cycle_duration().max(0.1);
    let u = (interaction.elapsed / cycle).fract();
    let rep = 0.5 - 0.5 * (TAU * u).cos();

    for (part, mut transform) in &mut parts_q {
        if part.machine != used_machine {
            continue;
        }
        let progress = rep.clamp(part.progress_limits.x, part.progress_limits.y);
        match part.kind {
            MachineMotionKind::Translate(delta) => {
                transform.translation = part.base_translation + delta * progress;
            }
            MachineMotionKind::RotateX(angle) => {
                transform.rotation = Quat::from_rotation_x(angle * progress) * part.base_rotation;
            }
            MachineMotionKind::RotateZ(angle) => {
                transform.rotation = Quat::from_rotation_z(angle * progress) * part.base_rotation;
            }
            MachineMotionKind::SpinX(speed) => {
                transform.rotation =
                    Quat::from_rotation_x(interaction.elapsed * speed) * part.base_rotation;
            }
        }
    }
}

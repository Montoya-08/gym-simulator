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
}

/// Estado de interacción actual del jugador.
#[derive(Resource, Default)]
pub struct MachineInteraction {
    /// Entidad con `InteractionPoint` más cercana (si hay una dentro del radio).
    pub nearby: Option<Entity>,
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

/// Plugin de interacción con máquinas.
pub struct InteractionPlugin;

impl Plugin for InteractionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MachineInteraction>().add_systems(
            Update,
            (
                detect_nearby_interaction_points,
                update_interaction_prompt,
                handle_machine_interaction,
                animate_active_machine_parts,
            )
                .chain(),
        );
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
            if let Some(nearby_entity) = interaction.nearby {
                if let Ok((point_transform, point)) = points_q.get(nearby_entity) {
                    let snap_pos =
                        point_transform.translation + point_transform.rotation * point.snap_offset;
                    let snap_rot =
                        point_transform.rotation * Quat::from_rotation_y(point.snap_rotation);
                    player_transform.translation = snap_pos;
                    player_transform.rotation = snap_rot;

                    interaction.using = Some(nearby_entity);
                    interaction.active_pose = Some(point.pose);
                    interaction.elapsed = 0.0;
                    selection.forced_pose = Some(point.pose);
                }
            }
        }
    } else if keys.just_pressed(KeyCode::KeyE) {
        if let Some(used_entity) = interaction.using {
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
        match part.kind {
            MachineMotionKind::Translate(delta) => {
                transform.translation = part.base_translation + delta * rep;
            }
            MachineMotionKind::RotateX(angle) => {
                transform.rotation = Quat::from_rotation_x(angle * rep) * part.base_rotation;
            }
            MachineMotionKind::RotateZ(angle) => {
                transform.rotation = Quat::from_rotation_z(angle * rep) * part.base_rotation;
            }
            MachineMotionKind::SpinX(speed) => {
                transform.rotation =
                    Quat::from_rotation_x(interaction.elapsed * speed) * part.base_rotation;
            }
        }
    }
}

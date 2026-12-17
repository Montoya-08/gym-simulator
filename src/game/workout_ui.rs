//! Interfaz de usuario del sistema de entrenamiento.
//!
//! Pantallas: biblioteca de rutinas, creador de rutinas e historial de sesiones,
//! mas el HUD de entrenamiento activo que se muestra durante la partida.

use bevy::prelude::*;

use crate::game::character::CharacterPose;
use crate::game::gym::interaction::{InteractionPoint, MachineInteraction, MachineLoadout, MachinePhysicsState, MachineSpec};
use crate::game::{GameUiState, UiFont, UiPanel, UiScreen};
use crate::game::workout::*;

// ---------------------------------------------------------------------------
// Marcadores de paneles
// ---------------------------------------------------------------------------

#[derive(Component, Clone)]
pub(crate) struct RoutineCreatePanel;

// Items que se reconstruyen al cambiar la lista (para poder despacharlos antes de volver a construir).
#[derive(Component, Clone)]
pub(crate) struct RoutineListItem;

#[derive(Component, Clone)]
pub(crate) struct ExerciseCatalogItem;

#[derive(Component, Clone)]
pub(crate) struct RoutineExerciseItem;

#[derive(Component, Clone)]
pub(crate) struct HistoryListItem;

// ---------------------------------------------------------------------------
// Marcadores de botones y acciones
// ---------------------------------------------------------------------------

#[derive(Component, Clone)]
pub(crate) struct StartRoutineButton {
    pub routine_id: String,
}

#[derive(Component, Clone)]
pub(crate) struct CreateNewRoutine;

#[derive(Component, Clone)]
pub(crate) struct EditRoutineButton {
    pub routine_id: String,
}

#[derive(Component, Clone)]
pub(crate) struct DeleteRoutineButton {
    pub routine_id: String,
}

#[derive(Component, Clone)]
pub(crate) struct SaveRoutine;

#[derive(Component, Clone)]
pub(crate) struct BackToLibrary;

#[derive(Component, Clone)]
pub(crate) struct BackToMain;

#[derive(Component, Clone)]
pub(crate) struct MuscleGroupButton {
    pub group: MuscleGroup,
}

#[derive(Component, Clone)]
pub(crate) struct AddExerciseButton {
    pub exercise_id: String,
}

#[derive(Component, Clone)]
pub(crate) struct RemoveExerciseButton {
    pub index: usize,
}

#[derive(Component, Clone)]
pub(crate) struct AdjustSetsButton {
    pub index: usize,
    pub delta: i32,
}

#[derive(Component, Clone)]
pub(crate) struct AdjustRepsButton {
    pub index: usize,
    pub delta: i32,
}

#[derive(Component, Clone)]
pub(crate) struct AdjustRestButton {
    pub index: usize,
    pub delta: f32,
}

#[derive(Component, Clone)]
pub(crate) struct AdjustWeightButton {
    pub index: usize,
    pub delta: f32,
}

// ---------------------------------------------------------------------------
// Spawn de los paneles (llamado desde mod.rs al iniciar el juego)
// ---------------------------------------------------------------------------

pub fn spawn_workout_panels(mut commands: Commands, font: Res<UiFont>) {
    let font = font.0.clone();

    // ---------- Creador de rutinas ----------
    commands
        .spawn((
            RoutineCreatePanel,
            UiPanel {
                screen: UiScreen::RoutineCreate,
            },
            NodeBundle {
                style: Style {
                    width: Val::Px(760.0),
                    padding: UiRect::all(Val::Px(20.0)),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    ..default()
                },
                background_color: Color::srgba(0.015, 0.035, 0.045, 0.96).into(),
                ..default()
            },
        ))
        .with_children(|panel| {
            panel.spawn(TextBundle::from_section(
                "CREADOR DE RUTINAS",
                TextStyle {
                    font: font.clone(),
                    font_size: 26.0,
                    color: Color::srgb(0.25, 0.95, 0.52),
                },
            ));
            panel.spawn(TextBundle::from_section(
                "Selecciona un grupo muscular, elige ejercicios y configura series, reps, descanso y carga",
                TextStyle {
                    font: font.clone(),
                    font_size: 13.0,
                    color: Color::srgb(0.75, 0.82, 0.78),
                },
            ));
            // Filtro de grupos musculares.
            panel.spawn((
                NodeBundle {
                    style: Style {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        margin: UiRect::vertical(Val::Px(8.0)),
                        ..default()
                    },
                    ..default()
                },
            ))
            .with_children(|col| {
                for group in MuscleGroup::all() {
                    spawn_action_button(
                        col,
                        MuscleGroupButton { group },
                        group.label(),
                        font.clone(),
                    );
                }
            });
            // Catalogo de ejercicios filtrado.
            panel.spawn((
                ExerciseCatalogContainer,
                NodeBundle {
                    style: Style {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        margin: UiRect::vertical(Val::Px(6.0)),
                        ..default()
                    },
                    ..default()
                },
            ));
            // Rutina en construccion.
            panel.spawn((
                RoutineExercisesContainer,
                NodeBundle {
                    style: Style {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        margin: UiRect::vertical(Val::Px(6.0)),
                        ..default()
                    },
                    ..default()
                },
            ));
            panel.spawn((
                NodeBundle {
                    style: Style {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        margin: UiRect::top(Val::Px(10.0)),
                        ..default()
                    },
                    ..default()
                },
            ))
            .with_children(|row| {
                spawn_action_button(row, SaveRoutine, "GUARDAR RUTINA", font.clone());
                spawn_action_button(row, BackToLibrary, "VOLVER", font.clone());
            });
        });
}

#[derive(Component, Clone)]
pub(crate) struct ExerciseCatalogContainer;

#[derive(Component, Clone)]
pub(crate) struct RoutineExercisesContainer;

fn spawn_action_button<C: Component + Clone>(
    parent: &mut ChildBuilder,
    component: C,
    label: &str,
    font: Handle<Font>,
) {
    parent
        .spawn((component, ButtonBundle::default()))
        .insert(BackgroundColor(Color::srgb(0.07, 0.18, 0.12).into()))
        .with_children(|button| {
            button.spawn(TextBundle::from_section(
                label,
                TextStyle {
                    font: font.clone(),
                    font_size: 15.0,
                    color: Color::WHITE,
                },
            ));
        });
}

// ---------------------------------------------------------------------------
// HUD de entrenamiento activo durante la partida
// ---------------------------------------------------------------------------

pub fn update_routine_hud(
    ui: Res<GameUiState>,
    active: Res<ActiveWorkout>,
    interaction: Res<MachineInteraction>,
    points_q: Query<&InteractionPoint>,
    physics_q: Query<&MachinePhysicsState>,
    loadouts_q: Query<&MachineLoadout>,
) {
}

// ---------------------------------------------------------------------------
// Manejo de acciones de botones
// ---------------------------------------------------------------------------

pub fn handle_ui_actions(
    mut actions_q: Query<(&Interaction, &StartRoutineButton), Changed<Interaction>>,
    mut start_ev: EventWriter<StartWorkoutEvent>,
) {
    for (interaction, button) in &mut actions_q {
        if *interaction == Interaction::Pressed {
            start_ev.send(StartWorkoutEvent {
                routine_id: button.routine_id.clone(),
            });
        }
    }
}

pub fn handle_screen_navigation(
    mut ui: ResMut<GameUiState>,
    mut actions_q: Query<
        (
            &Interaction,
            Option<&CreateNewRoutine>,
            Option<&BackToLibrary>,
            Option<&BackToMain>,
        ),
        Changed<Interaction>,
    >,
) {
    for (interaction, create, back_lib, back_main) in &mut actions_q {
        if *interaction != Interaction::Pressed {
            continue;
        }
        if create.is_some() {
            ui.screen = UiScreen::RoutineCreate;
        } else if back_main.is_some() {
            ui.screen = UiScreen::MainMenu;
        }
    }
}

pub fn handle_muscle_group_filter(
    mut pending: ResMut<PendingRoutine>,
    mut actions_q: Query<(&Interaction, &MuscleGroupButton), Changed<Interaction>>,
) {
    for (interaction, button) in &mut actions_q {
        if *interaction == Interaction::Pressed {
            pending.filter_group = Some(button.group);
        }
    }
}

pub fn handle_add_exercise(
    mut pending: ResMut<PendingRoutine>,
    mut actions_q: Query<(&Interaction, &AddExerciseButton), Changed<Interaction>>,
    catalog: Res<WorkoutLibrary>,
) {
    let _ = catalog;
    for (interaction, button) in &mut actions_q {
        if *interaction == Interaction::Pressed {
            if let Some(def) = find_exercise(&button.exercise_id) {
                let exists = pending
                    .exercises
                    .iter()
                    .any(|e| e.exercise_id == def.id);
                if !exists {
                    let (sets, reps, rest, load) = defaults_for_pose(def.pose);
                    pending.exercises.push(RoutineExercise {
                        exercise_id: def.id.to_string(),
                        sets,
                        reps,
                        rest_seconds: rest,
                        load_kg: load,
                    });
                }
            }
        }
    }
}

pub fn handle_remove_exercise(
    mut pending: ResMut<PendingRoutine>,
    mut actions_q: Query<(&Interaction, &RemoveExerciseButton), Changed<Interaction>>,
) {
    for (interaction, button) in &mut actions_q {
        if *interaction == Interaction::Pressed {
            if button.index < pending.exercises.len() {
                pending.exercises.remove(button.index);
            }
        }
    }
}

pub fn handle_adjust_sets(
    mut pending: ResMut<PendingRoutine>,
    mut actions_q: Query<(&Interaction, &AdjustSetsButton), Changed<Interaction>>,
) {
    for (interaction, button) in &mut actions_q {
        if *interaction == Interaction::Pressed {
            if let Some(ex) = pending.exercises.get_mut(button.index) {
                let new_val = (ex.sets as i32 + button.delta).max(0);
                ex.sets = new_val as u32;
            }
        }
    }
}

pub fn handle_adjust_reps(
    mut pending: ResMut<PendingRoutine>,
    mut actions_q: Query<(&Interaction, &AdjustRepsButton), Changed<Interaction>>,
) {
    for (interaction, button) in &mut actions_q {
        if *interaction == Interaction::Pressed {
            if let Some(ex) = pending.exercises.get_mut(button.index) {
                let new_val = (ex.reps as i32 + button.delta).max(0);
                ex.reps = new_val as u32;
            }
        }
    }
}

pub fn handle_adjust_rest(
    mut pending: ResMut<PendingRoutine>,
    mut actions_q: Query<(&Interaction, &AdjustRestButton), Changed<Interaction>>,
) {
    for (interaction, button) in &mut actions_q {
        if *interaction == Interaction::Pressed {
            if let Some(ex) = pending.exercises.get_mut(button.index) {
                let new_val = (ex.rest_seconds + button.delta).max(0.0);
                ex.rest_seconds = new_val;
            }
        }
    }
}

pub fn handle_adjust_weight(
    mut pending: ResMut<PendingRoutine>,
    mut actions_q: Query<(&Interaction, &AdjustWeightButton), Changed<Interaction>>,
) {
    for (interaction, button) in &mut actions_q {
        if *interaction == Interaction::Pressed {
            if let Some(ex) = pending.exercises.get_mut(button.index) {
                let new_val = (ex.load_kg + button.delta).max(0.0);
                ex.load_kg = new_val;
            }
        }
    }
}

pub fn handle_save_routine_ui(
    mut save_ev: EventWriter<SaveRoutineEvent>,
    mut actions_q: Query<&Interaction, With<SaveRoutine>>,
    ui: Res<GameUiState>,
) {
    if ui.screen != UiScreen::RoutineCreate {
        return;
    }
    for interaction in &mut actions_q {
        if *interaction == Interaction::Pressed {
            save_ev.send(SaveRoutineEvent);
        }
    }
}

pub fn handle_delete_routine_ui(
    mut delete_ev: EventWriter<DeleteRoutineEvent>,
    mut actions_q: Query<(&Interaction, &DeleteRoutineButton), Changed<Interaction>>,
) {
    for (interaction, button) in &mut actions_q {
        if *interaction == Interaction::Pressed {
            delete_ev.send(DeleteRoutineEvent {
                routine_id: button.routine_id.clone(),
            });
        }
    }
}

pub fn build_routine_create_ui(
    ui: Res<GameUiState>,
    pending: Res<PendingRoutine>,
    mut commands: Commands,
    font: Res<UiFont>,
    panel_q: Query<Entity, With<RoutineCreatePanel>>,
    cat_q: Query<Entity, With<ExerciseCatalogItem>>,
    rut_q: Query<Entity, With<RoutineExerciseItem>>,
) {
    if ui.screen != UiScreen::RoutineCreate {
        return;
    }
    let Ok(panel) = panel_q.get_single() else {
        return;
    };
    for item in cat_q.iter() {
        commands.entity(item).despawn_recursive();
    }
    for item in rut_q.iter() {
        commands.entity(item).despawn_recursive();
    }
    let font = font.0.clone();

    // Catalogo filtrado por grupo muscular (o todos si no hay filtro).
    let all_exercises = exercise_catalog();
    let catalog: Vec<&ExerciseDefinition> = all_exercises
        .iter()
        .filter(|def| {
            pending
                .filter_group
                .map(|g| g == def.muscle_group)
                .unwrap_or(true)
        })
        .collect();

    commands.entity(panel).with_children(|parent| {
        parent
            .spawn((
                ExerciseCatalogContainer,
                NodeBundle {
                    style: Style {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        margin: UiRect::vertical(Val::Px(6.0)),
                        ..default()
                    },
                    ..default()
                },
            ))
            .with_children(|list| {
                let label = pending
                    .filter_group
                    .map(|g| format!("EJERCICIOS - {}", g.label()))
                    .unwrap_or_else(|| "TODOS LOS EJERCICIOS".to_string());
                list.spawn((
                    ExerciseCatalogItem,
                    TextBundle::from_section(
                        label,
                        TextStyle {
                            font: font.clone(),
                            font_size: 15.0,
                            color: Color::srgb(0.25, 0.95, 0.52),
                        },
                    ),
                ));
                for def in &catalog {
                    let already = pending
                        .exercises
                        .iter()
                        .any(|e| e.exercise_id == def.id);
                    list.spawn((
                        ExerciseCatalogItem,
                        NodeBundle {
                            style: Style {
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                margin: UiRect::vertical(Val::Px(3.0)),
                                ..default()
                            },
                            ..default()
                        },
                    ))
                    .with_children(|row| {
                        row.spawn(TextBundle::from_section(
                            format!("{} - {}", def.name, def.equipment.label()),
                            TextStyle {
                                font: font.clone(),
                                font_size: 14.0,
                                color: if already {
                                    Color::srgb(0.6, 0.6, 0.6)
                                } else {
                                    Color::WHITE
                                },
                            },
                        ));
                        if !already {
                            spawn_action_button(
                                row,
                                AddExerciseButton {
                                    exercise_id: def.id.to_string(),
                                },
                                "AGREGAR",
                                font.clone(),
                            );
                        } else {
                            row.spawn(TextBundle::from_section(
                                "en la rutina",
                                TextStyle {
                                    font: font.clone(),
                                    font_size: 12.0,
                                    color: Color::srgb(0.25, 0.95, 0.52),
                                },
                            ));
                        }
                    });
                }
            });
    });

    // Rutina en construccion.
    commands.entity(panel).with_children(|parent| {
        parent
            .spawn((
                RoutineExercisesContainer,
                NodeBundle {
                    style: Style {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        margin: UiRect::vertical(Val::Px(6.0)),
                        ..default()
                    },
                    ..default()
                },
            ))
            .with_children(|list| {
                if pending.exercises.is_empty() {
                    list.spawn((
                        RoutineExerciseItem,
                        TextBundle::from_section(
                            "Sin ejercicios aun. Agrega ejercicios del catalogo de arriba.",
                            TextStyle {
                                font: font.clone(),
                                font_size: 14.0,
                                color: Color::srgb(0.75, 0.82, 0.78),
                            },
                        ),
                    ));
                } else {
                    list.spawn((
                        RoutineExerciseItem,
                        TextBundle::from_section(
                            "EJERCICIOS DE LA RUTINA",
                            TextStyle {
                                font: font.clone(),
                                font_size: 15.0,
                                color: Color::srgb(0.25, 0.95, 0.52),
                            },
                        ),
                    ));
                    for (index, ex) in pending.exercises.iter().enumerate() {
                        let def = find_exercise(&ex.exercise_id);
                        let name = def
                            .map(|d| d.name as &str)
                            .unwrap_or(ex.exercise_id.as_str());
                        list.spawn((
                            RoutineExerciseItem,
                            NodeBundle {
                                style: Style {
                                    flex_direction: FlexDirection::Row,
                                    align_items: AlignItems::Center,
                                    margin: UiRect::vertical(Val::Px(4.0)),
                                    ..default()
                                },
                                ..default()
                            },
                        ))
                        .with_children(|row| {
                            row.spawn(TextBundle::from_section(
                                format!("{}. {}", index + 1, name),
                                TextStyle {
                                    font: font.clone(),
                                    font_size: 14.0,
                                    color: Color::WHITE,
                                },
                            ));
                            row.spawn(TextBundle::from_section(
                                format!(" series:{} reps:{} descanso:{}s carga:{}kg", ex.sets, ex.reps, ex.rest_seconds as u32, ex.load_kg as u32),
                                TextStyle {
                                    font: font.clone(),
                                    font_size: 13.0,
                                    color: Color::srgb(0.82, 0.88, 0.92),
                                },
                            ));
                            spawn_action_button(
                                row,
                                AdjustSetsButton { index, delta: 1 },
                                "+",
                                font.clone(),
                            );
                            spawn_action_button(
                                row,
                                AdjustSetsButton { index, delta: -1 },
                                "-",
                                font.clone(),
                            );
                            spawn_action_button(
                                row,
                                AdjustRepsButton { index, delta: 1 },
                                "+",
                                font.clone(),
                            );
                            spawn_action_button(
                                row,
                                AdjustRepsButton { index, delta: -1 },
                                "-",
                                font.clone(),
                            );
                            spawn_action_button(
                                row,
                                AdjustRestButton { index, delta: 15.0 },
                                "+",
                                font.clone(),
                            );
                            spawn_action_button(
                                row,
                                AdjustRestButton { index, delta: -15.0 },
                                "-",
                                font.clone(),
                            );
                            spawn_action_button(
                                row,
                                AdjustWeightButton { index, delta: 2.5 },
                                "+",
                                font.clone(),
                            );
                            spawn_action_button(
                                row,
                                AdjustWeightButton { index, delta: -2.5 },
                                "-",
                                font.clone(),
                            );
                            spawn_action_button(
                                row,
                                RemoveExerciseButton { index },
                                "QUITAR",
                                font.clone(),
                            );
                        });
                    }
                }
            });
    });
}

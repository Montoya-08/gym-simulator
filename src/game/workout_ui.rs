//! Interfaz de usuario del sistema de entrenamiento.
//!
//! Pantallas: biblioteca de rutinas, creador de rutinas e historial de sesiones,
//! mas el HUD de entrenamiento activo que se muestra durante la partida.

use bevy::prelude::*;

use crate::game::character::CharacterPose;
use crate::game::gym::interaction::{InteractionPoint, MachineInteraction, MachineLoadout, MachinePhysicsState};
use crate::game::{GameUiState, UiFont, UiPanel, UiScreen};
use crate::game::workout::*;

// ---------------------------------------------------------------------------
// Marcadores de paneles
// ---------------------------------------------------------------------------

#[derive(Component, Clone)]
pub(crate) struct RoutineLibraryPanel;

#[derive(Component, Clone)]
pub(crate) struct RoutineCreatePanel;

#[derive(Component, Clone)]
pub(crate) struct WorkoutHistoryPanel;

#[derive(Component, Clone)]
pub(crate) struct RoutineHud;

#[derive(Component, Clone)]
pub(crate) struct RoutineHudText;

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
pub(crate) struct GotoRoutineLibrary;

#[derive(Component, Clone)]
pub(crate) struct GotoHistory;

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

    // ---------- Biblioteca de rutinas ----------
    commands
        .spawn((
            RoutineLibraryPanel,
            UiPanel {
                screen: UiScreen::RoutineLibrary,
            },
            NodeBundle {
                style: Style {
                    width: Val::Px(640.0),
                    padding: UiRect::all(Val::Px(24.0)),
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
                "RUTINAS DE ENTRENAMIENTO",
                TextStyle {
                    font: font.clone(),
                    font_size: 26.0,
                    color: Color::srgb(0.25, 0.95, 0.52),
                },
            ));
            panel.spawn(TextBundle::from_section(
                "Crea, edita e inicia tus rutinas de entrenamiento",
                TextStyle {
                    font: font.clone(),
                    font_size: 14.0,
                    color: Color::srgb(0.75, 0.82, 0.78),
                },
            ));
            panel.spawn((
                RoutineListContainer,
                NodeBundle {
                    style: Style {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    ..default()
                },
            ));
            panel.spawn((
                NodeBundle {
                    style: Style {
                        flex_direction: FlexDirection::Row,
                        flex_wrap: FlexWrap::Wrap,
                        justify_content: JustifyContent::Center,
                        margin: UiRect::top(Val::Px(12.0)),
                        ..default()
                    },
                    ..default()
                },
            ))
            .with_children(|row| {
                spawn_action_button(row, CreateNewRoutine, "CREAR NUEVA RUTINA", font.clone());
                spawn_action_button(row, GotoHistory, "HISTORIAL DE SESIONES", font.clone());
                spawn_action_button(row, BackToMain, "VOLVER AL MENU", font.clone());
            });
        });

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
                        flex_direction: FlexDirection::Row,
                        flex_wrap: FlexWrap::Wrap,
                        justify_content: JustifyContent::Center,
                        margin: UiRect::vertical(Val::Px(8.0)),
                        ..default()
                    },
                    ..default()
                },
            ))
            .with_children(|row| {
                for group in MuscleGroup::all() {
                    spawn_action_button(
                        row,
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
                        flex_direction: FlexDirection::Row,
                        flex_wrap: FlexWrap::Wrap,
                        justify_content: JustifyContent::Center,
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

    // ---------- Historial de sesiones ----------
    commands
        .spawn((
            WorkoutHistoryPanel,
            UiPanel {
                screen: UiScreen::WorkoutHistory,
            },
            NodeBundle {
                style: Style {
                    width: Val::Px(680.0),
                    padding: UiRect::all(Val::Px(24.0)),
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
                "HISTORIAL DE SESIONES",
                TextStyle {
                    font: font.clone(),
                    font_size: 26.0,
                    color: Color::srgb(0.25, 0.95, 0.52),
                },
            ));
            panel.spawn((
                HistoryListContainer,
                NodeBundle {
                    style: Style {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    ..default()
                },
            ));
            panel.spawn((
                NodeBundle {
                    style: Style {
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::Center,
                        margin: UiRect::top(Val::Px(12.0)),
                        ..default()
                    },
                    ..default()
                },
            ))
            .with_children(|row| {
                spawn_action_button(row, GotoRoutineLibrary, "RUTINAS", font.clone());
                spawn_action_button(row, BackToMain, "MENU PRINCIPAL", font.clone());
            });
        });

    // ---------- HUD de entrenamiento activo ----------
    commands
        .spawn((
            RoutineHud,
            UiPanel {
                screen: UiScreen::Playing,
            },
            NodeBundle {
                style: Style {
                    position_type: PositionType::Absolute,
                    left: Val::Px(18.0),
                    top: Val::Px(198.0),
                    width: Val::Px(330.0),
                    padding: UiRect::all(Val::Px(14.0)),
                    flex_direction: FlexDirection::Column,
                    ..default()
                },
                background_color: Color::srgba(0.015, 0.035, 0.045, 0.88).into(),
                visibility: Visibility::Hidden,
                ..default()
            },
        ))
        .with_children(|hud| {
            hud.spawn(TextBundle::from_section(
                "ENTRENAMIENTO ACTIVO",
                TextStyle {
                    font: font.clone(),
                    font_size: 16.0,
                    color: Color::srgb(0.25, 0.95, 0.52),
                },
            ));
            hud.spawn((
                RoutineHudText,
                TextBundle::from_section(
                    "Sin rutina activa",
                    TextStyle {
                        font,
                        font_size: 13.0,
                        color: Color::WHITE,
                    },
                ),
            ));
        });
}

#[derive(Component, Clone)]
pub(crate) struct RoutineListContainer;

#[derive(Component, Clone)]
pub(crate) struct ExerciseCatalogContainer;

#[derive(Component, Clone)]
pub(crate) struct RoutineExercisesContainer;

#[derive(Component, Clone)]
pub(crate) struct HistoryListContainer;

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
// Sistemas de construccion de pantallas
// ---------------------------------------------------------------------------

pub fn build_routine_library_ui(
    ui: Res<GameUiState>,
    library: Res<WorkoutLibrary>,
    mut commands: Commands,
    font: Res<UiFont>,
    panel_q: Query<Entity, With<RoutineLibraryPanel>>,
    item_q: Query<Entity, With<RoutineListItem>>,
) {
    if ui.screen != UiScreen::RoutineLibrary {
        return;
    }
    let Ok(panel) = panel_q.get_single() else {
        return;
    };
    for item in item_q.iter() {
        commands.entity(item).despawn_recursive();
    }
    let font = font.0.clone();
    if library.routines.is_empty() {
        commands.entity(panel).with_children(|parent| {
            parent.spawn((
                RoutineListItem,
                TextBundle::from_section(
                    "No hay rutinas creadas. Usa CREAR NUEVA RUTINA.",
                    TextStyle {
                        font,
                        font_size: 15.0,
                        color: Color::srgb(0.75, 0.82, 0.78),
                    },
                ),
            ));
        });
        return;
    }
    for routine in &library.routines {
        commands.entity(panel).with_children(|parent| {
            parent
                .spawn((
                    RoutineListItem,
                    NodeBundle {
                        style: Style {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            margin: UiRect::vertical(Val::Px(5.0)),
                            ..default()
                        },
                        ..default()
                    },
                ))
                .with_children(|row| {
                    row.spawn(TextBundle::from_section(
                        format!("{}  ({} ejercicio{} )", routine.name, routine.exercises.len(), if routine.exercises.len() == 1 { "" } else { "s" }),
                        TextStyle {
                            font: font.clone(),
                            font_size: 15.0,
                            color: Color::WHITE,
                        },
                    ));
                    spawn_action_button(
                        row,
                        StartRoutineButton {
                            routine_id: routine.id.clone(),
                        },
                        "INICIAR",
                        font.clone(),
                    );
                    spawn_action_button(
                        row,
                        EditRoutineButton {
                            routine_id: routine.id.clone(),
                        },
                        "EDITAR",
                        font.clone(),
                    );
                    spawn_action_button(
                        row,
                        DeleteRoutineButton {
                            routine_id: routine.id.clone(),
                        },
                        "ELIMINAR",
                        font.clone(),
                    );
                });
        });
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

pub fn build_history_ui(
    ui: Res<GameUiState>,
    history: Res<WorkoutHistory>,
    mut commands: Commands,
    font: Res<UiFont>,
    panel_q: Query<Entity, With<WorkoutHistoryPanel>>,
    item_q: Query<Entity, With<HistoryListItem>>,
) {
    if ui.screen != UiScreen::WorkoutHistory {
        return;
    }
    let Ok(panel) = panel_q.get_single() else {
        return;
    };
    for item in item_q.iter() {
        commands.entity(item).despawn_recursive();
    }
    let font = font.0.clone();
    if history.entries.is_empty() {
        commands.entity(panel).with_children(|parent| {
            parent.spawn((
                HistoryListItem,
                TextBundle::from_section(
                    "No hay sesiones finalizadas.",
                    TextStyle {
                        font,
                        font_size: 15.0,
                        color: Color::srgb(0.75, 0.82, 0.78),
                    },
                ),
            ));
        });
        return;
    }
    for entry in history.entries.iter().rev() {
        let total_reps: u32 = entry
            .exercises
            .iter()
            .flat_map(|e| &e.sets)
            .map(|s| s.performed_reps)
            .sum();
        commands.entity(panel).with_children(|parent| {
            parent
                .spawn((
                    HistoryListItem,
                    NodeBundle {
                        style: Style {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            margin: UiRect::vertical(Val::Px(5.0)),
                            ..default()
                        },
                        ..default()
                    },
                ))
                .with_children(|row| {
                    row.spawn(TextBundle::from_section(
                        format!("{}  -  {}", entry.date, entry.duration_seconds as u32),
                        TextStyle {
                            font: font.clone(),
                            font_size: 14.0,
                            color: Color::WHITE,
                        },
                    ));
                    row.spawn(TextBundle::from_section(
                        format!("ejercicios:{} series:{} reps:{}", entry.exercises.len(), entry.total_sets, total_reps),
                        TextStyle {
                            font: font.clone(),
                            font_size: 13.0,
                            color: Color::srgb(0.82, 0.88, 0.92),
                        },
                    ));
                });
        });
    }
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
    mut hud_q: Query<&mut Visibility, With<RoutineHud>>,
    mut text_q: Query<&mut Text, With<RoutineHudText>>,
) {
    let should_show = ui.screen == UiScreen::Playing && active.clone().is_active();
    if let Ok(mut vis) = hud_q.get_single_mut() {
        *vis = if should_show {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    if !should_show {
        return;
    }
    let current = match active.current_exercise() {
        Some(c) => c,
        None => return,
    };
    let current_pose = find_exercise(&current.exercise_id)
        .map(|d| d.pose)
        .unwrap_or(CharacterPose::BenchPress);
    let on_machine = interaction
        .using
        .and_then(|e| points_q.get(e).ok())
        .map(|p| p.pose == current_pose)
        .unwrap_or(false);
    let performed = interaction
        .using
        .and_then(|e| physics_q.get(e).ok())
        .map(|p| p.repetitions.saturating_sub(active.reps_at_set_start))
        .unwrap_or(0);
    let weight = interaction
        .using
        .and_then(|e| loadouts_q.get(e).ok())
        .map(|l| l.confirmed_load_kg)
        .unwrap_or(0.0);

    let rest = if active.phase == WorkoutPhase::Resting {
        format!(" | Descanso: {:.0}s", active.rest_timer)
    } else {
        String::new()
    };
    let message = if active.phase == WorkoutPhase::Completed {
        "Rutina completada. Sesion guardada.".to_string()
    } else {
        format!(
            "{}\n{}\nSerie {}/{}  {}/{} reps  Carga: {:.1} kg{}\nMaquina: {} ({})",
            active.routine.as_ref().map(|r| r.name.as_str()).unwrap_or(""),
            current.exercise_id,
            active.set_index + 1,
            current.sets,
            performed,
            current.reps,
            weight,
            rest,
            exercise_name_by_id(&current.exercise_id),
            if on_machine { "en maquina" } else { "fuera de maquina" },
        )
    };
    if let Ok(mut text) = text_q.get_single_mut() {
        text.sections[0].value = message;
    }
}

// ---------------------------------------------------------------------------
// Manejo de acciones de botones
// ---------------------------------------------------------------------------

pub fn handle_ui_actions(
    mut actions_q: Query<(&Interaction, &StartRoutineButton), Changed<Interaction>>,
    mut start_ev: EventWriter<StartWorkoutEvent>,
    ui: Res<GameUiState>,
) {
    if ui.screen != UiScreen::RoutineLibrary {
        return;
    }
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
            Option<&GotoRoutineLibrary>,
            Option<&GotoHistory>,
            Option<&CreateNewRoutine>,
            Option<&BackToLibrary>,
            Option<&BackToMain>,
        ),
        Changed<Interaction>,
    >,
) {
    for (interaction, lib, hist, create, back_lib, back_main) in &mut actions_q {
        if *interaction != Interaction::Pressed {
            continue;
        }
        if lib.is_some() {
            ui.screen = UiScreen::RoutineLibrary;
        } else if hist.is_some() {
            ui.screen = UiScreen::WorkoutHistory;
        } else if create.is_some() {
            ui.screen = UiScreen::RoutineCreate;
        } else if back_lib.is_some() {
            ui.screen = UiScreen::RoutineLibrary;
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
    ui: Res<GameUiState>,
) {
    if ui.screen != UiScreen::RoutineLibrary {
        return;
    }
    for (interaction, button) in &mut actions_q {
        if *interaction == Interaction::Pressed {
            delete_ev.send(DeleteRoutineEvent {
                routine_id: button.routine_id.clone(),
            });
        }
    }
}

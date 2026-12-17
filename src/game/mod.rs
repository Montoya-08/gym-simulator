use bevy::app::AppExit;
use bevy::prelude::*;

pub mod camera;
pub mod character;
pub mod gym;

pub mod lighting;
pub mod player;
pub mod progression;
pub mod audio;
pub mod workout;
pub mod workout_ui;

use camera::CameraPlugin;
use character::{CharacterGender, CharacterPlugin, CharacterSelection};
use gym::interaction::{
    InteractionPoint, MachineAnimatedPart, MachineInteraction, MachineLoadout, MachinePhysicsState,
    MachineSpec,
};
use gym::GymPlugin;
use lighting::LightingPlugin;
use player::PlayerPlugin;
use progression::{PlayerProfile, ProgressionPlugin, ProgressionStats};
use audio::AudioPlugin;
use workout::{ActiveWorkout, PendingRoutine, WorkoutHistory, WorkoutLibrary, WorkoutPlugin};
use workout_ui::{
    build_history_ui, build_routine_create_ui, build_routine_library_ui, handle_add_exercise,
    handle_adjust_rest, handle_adjust_reps, handle_adjust_sets, handle_adjust_weight,
    handle_delete_routine_ui, handle_muscle_group_filter, handle_remove_exercise,
    handle_save_routine_ui, handle_screen_navigation,
    spawn_workout_panels, update_routine_hud,
};
/// Fuente UI con soporte completo de caracteres en español (tildes y ñ).
#[derive(Resource, Clone)]
pub struct UiFont(pub Handle<Font>);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiScreen {
    MainMenu,
    CharacterSelect,
    ExerciseMenu,
    Playing,
    Paused,
    RoutineLibrary,
    RoutineCreate,
    WorkoutHistory,
}

#[derive(Resource)]
pub struct GameUiState {
    pub screen: UiScreen,
    pub request_machine_cycle: bool,
}

impl Default for GameUiState {
    fn default() -> Self {
        Self {
            screen: UiScreen::MainMenu,
            request_machine_cycle: false,
        }
    }
}

#[derive(Resource, Default)]
pub struct WorkoutSession {
    pub series: u32,
    pub total_series: u32,
    pub elapsed_seconds: f32,
    pub active_machine: Option<Entity>,
}

#[derive(Component)]
struct GameUiRoot;

#[derive(Component)]
struct UiPanel {
    screen: UiScreen,
}

#[derive(Component, Clone, Copy)]
enum UiAction {
    Start,
    OpenCharacter,
    OpenExercises,
    Resume,
    BackMain,
    SelectMale,
    SelectFemale,
    Continue,
    CycleMachine,
    Quit,
}

#[derive(Component)]
struct UiButtonLabel;

#[derive(Component)]
struct ExerciseMenuStatus;

#[derive(Component)]
struct WorkoutHud;

#[derive(Component)]
struct HudStatusText;

#[derive(Component)]
struct HudResistanceFill;

#[derive(Component)]
struct HudForceFill;

/// Plugin principal del juego.
/// Agrupa todos los subsistemas del simulador.
pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            LightingPlugin,
            GymPlugin,
            PlayerPlugin,
            CharacterPlugin,
            CameraPlugin,
            WorkoutPlugin,
            ProgressionPlugin,
            AudioPlugin,
        ))
        .init_resource::<GameUiState>()
        .init_resource::<WorkoutSession>()
        .init_resource::<PendingRoutine>()
        .init_resource::<WorkoutLibrary>()
        .init_resource::<WorkoutHistory>()
        .init_resource::<ActiveWorkout>()
        .init_resource::<PlayerProfile>()
        .init_resource::<ProgressionStats>()
        .add_systems(PreStartup, load_ui_font)
        .add_systems(Startup, (spawn_ui_hints, spawn_game_ui, spawn_workout_panels).chain())
        .add_systems(
            Update,
            (
                handle_ui_shortcuts,
                handle_ui_actions,
                update_menu_button_styles,
                update_ui_visibility,
                update_exercise_menu_status,
                update_workout_session,
                update_workout_hud,
            )
                .chain(),
        )
        .add_systems(
            Update,
            (
                build_routine_library_ui,
                build_routine_create_ui,
                build_history_ui,
                update_routine_hud,
            )
                .chain(),
        )
        .add_systems(
            Update,
            (
                workout_ui::handle_ui_actions,
                handle_screen_navigation,
                handle_muscle_group_filter,
                handle_add_exercise,
                handle_remove_exercise,
                handle_adjust_sets,
                handle_adjust_reps,
                handle_adjust_rest,
                handle_adjust_weight,
                handle_save_routine_ui,
                handle_delete_routine_ui,
            )
                .chain(),
        );
    }
}

fn load_ui_font(mut commands: Commands, mut fonts: ResMut<Assets<Font>>) {
    let candidate_paths = [
        r"C:\Windows\Fonts\segoeui.ttf",
        r"C:\Windows\Fonts\arial.ttf",
        r"C:\Windows\Fonts\calibri.ttf",
        r"C:\Windows\Fonts\tahoma.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/System/Library/Fonts/Supplemental/Arial.ttf",
    ];

    for path in candidate_paths {
        if let Ok(bytes) = std::fs::read(path) {
            if let Ok(font) = Font::try_from_bytes(bytes) {
                commands.insert_resource(UiFont(fonts.add(font)));
                return;
            }
        }
    }

    commands.insert_resource(UiFont(Handle::default()));
}

/// Marcador para el texto de ayuda en pantalla.
#[derive(Component)]
struct UiHint;

fn spawn_ui_hints(mut commands: Commands, ui_font: Res<UiFont>) {
    let font = ui_font.0.clone();
    commands.spawn((
        TextBundle::from_sections([
            TextSection::new(
                "REAL GYM SIMULATOR 3D\n",
                TextStyle {
                    font: font.clone(),
                    font_size: 22.0,
                    color: Color::WHITE,
                },
            ),
            TextSection::new(
                "Flechas/WASD: mover | Shift: correr | C: hombre/mujer\n",
                TextStyle {
                    font: font.clone(),
                    font_size: 16.0,
                    color: Color::srgb(0.92, 0.94, 0.96),
                },
            ),
            TextSection::new(
                "TAB: seleccionar | E: seleccionar carga/salir | Clic: elegir carga o cámara | ENTER: confirmar | Rueda: zoom | ESC: salir",
                TextStyle {
                    font,
                    font_size: 16.0,
                    color: Color::srgb(0.92, 0.94, 0.96),
                },
            ),
        ])
        .with_style(Style {
            position_type: PositionType::Absolute,
            top: Val::Px(12.0),
            left: Val::Px(12.0),
            padding: UiRect::all(Val::Px(10.0)),
            ..default()
        })
        .with_background_color(Color::srgba(0.08, 0.14, 0.18, 0.68)),
        UiHint,
    ));
}

fn spawn_game_ui(mut commands: Commands, ui_font: Res<UiFont>) {
    let font = ui_font.0.clone();
    let root = commands
        .spawn((
            GameUiRoot,
            NodeBundle {
                style: Style {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
                ..default()
            },
        ))
        .id();

    commands.entity(root).with_children(|parent| {
        spawn_main_menu(parent, font.clone());
        spawn_character_menu(parent, font.clone());
        spawn_exercise_menu(parent, font.clone());
        spawn_pause_menu(parent, font.clone());
        spawn_workout_hud(parent, font);
    });
}

fn spawn_main_menu(parent: &mut ChildBuilder, font: Handle<Font>) {
    parent
        .spawn((
            UiPanel {
                screen: UiScreen::MainMenu,
            },
            NodeBundle {
                style: Style {
                    width: Val::Px(500.0),
                    padding: UiRect::all(Val::Px(34.0)),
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
                "REAL GYM",
                TextStyle {
                    font: font.clone(),
                    font_size: 46.0,
                    color: Color::srgb(0.25, 0.95, 0.52),
                },
            ));
            panel.spawn(TextBundle::from_section(
                "SIMULATOR 3D",
                TextStyle {
                    font: font.clone(),
                    font_size: 19.0,
                    color: Color::srgb(0.80, 0.90, 0.84),
                },
            ));
            panel.spawn(TextBundle::from_section(
                "Entrena. Controla. Progresa.",
                TextStyle {
                    font: font.clone(),
                    font_size: 16.0,
                    color: Color::srgb(0.55, 0.65, 0.60),
                },
            ));
            spawn_menu_button(panel, UiAction::Start, "COMENZAR", font.clone());
            spawn_menu_button(
                panel,
                UiAction::OpenCharacter,
                "SELECCIONAR PERSONAJE",
                font.clone(),
            );
            spawn_menu_button(
                panel,
                UiAction::OpenExercises,
                "MENÚ DE EJERCICIOS",
                font.clone(),
            );
            spawn_menu_button(panel, UiAction::OpenExercises, "RUTINAS DE ENTRENAMIENTO", font.clone());
            spawn_menu_button(panel, UiAction::OpenExercises, "HISTORIAL DE SESIONES", font.clone());
            spawn_menu_button(panel, UiAction::Quit, "SALIR", font);
        });
}

fn spawn_character_menu(parent: &mut ChildBuilder, font: Handle<Font>) {
    parent
        .spawn((
            UiPanel {
                screen: UiScreen::CharacterSelect,
            },
            NodeBundle {
                style: Style {
                    width: Val::Px(560.0),
                    padding: UiRect::all(Val::Px(30.0)),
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
                "SELECCIÓN DE PERSONAJE",
                TextStyle {
                    font: font.clone(),
                    font_size: 27.0,
                    color: Color::srgb(0.25, 0.95, 0.52),
                },
            ));
            panel.spawn(TextBundle::from_section(
                "Elige tu avatar para comenzar el entrenamiento",
                TextStyle {
                    font: font.clone(),
                    font_size: 15.0,
                    color: Color::srgb(0.75, 0.82, 0.78),
                },
            ));
            spawn_menu_button(panel, UiAction::SelectMale, "AVATAR MASCULINO", font.clone());
            spawn_menu_button(panel, UiAction::SelectFemale, "AVATAR FEMENINO", font.clone());
            spawn_menu_button(panel, UiAction::Continue, "CONTINUAR", font.clone());
            spawn_menu_button(panel, UiAction::BackMain, "VOLVER", font);
        });
}

fn spawn_exercise_menu(parent: &mut ChildBuilder, font: Handle<Font>) {
    parent
        .spawn((
            UiPanel {
                screen: UiScreen::ExerciseMenu,
            },
            NodeBundle {
                style: Style {
                    width: Val::Px(620.0),
                    padding: UiRect::all(Val::Px(30.0)),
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
                "MENÚ DE EJERCICIOS",
                TextStyle {
                    font: font.clone(),
                    font_size: 27.0,
                    color: Color::srgb(0.25, 0.95, 0.52),
                },
            ));
            panel.spawn(TextBundle::from_section(
                "PECHO   ESPALDA   HOMBROS   BRAZOS   PIERNAS   CARDIO",
                TextStyle {
                    font: font.clone(),
                    font_size: 14.0,
                    color: Color::srgb(0.75, 0.82, 0.78),
                },
            ));
            panel.spawn(TextBundle::from_section(
                "Acércate a una máquina para ver su ficha y seleccionar la carga.",
                TextStyle {
                    font: font.clone(),
                    font_size: 15.0,
                    color: Color::srgb(0.65, 0.73, 0.68),
                },
            ));
            panel.spawn((
                ExerciseMenuStatus,
                TextBundle::from_section(
                    "Máquina seleccionada: ninguna",
                    TextStyle {
                        font: font.clone(),
                        font_size: 16.0,
                        color: Color::srgb(0.25, 0.95, 0.52),
                    },
                ),
            ));
            spawn_menu_button(
                panel,
                UiAction::CycleMachine,
                "SELECCIONAR SIGUIENTE MÁQUINA (TAB)",
                font.clone(),
            );
            spawn_menu_button(panel, UiAction::Continue, "VOLVER AL GIMNASIO", font.clone());
            spawn_menu_button(panel, UiAction::BackMain, "MENÚ PRINCIPAL", font);
        });
}

fn spawn_pause_menu(parent: &mut ChildBuilder, font: Handle<Font>) {
    parent
        .spawn((
            UiPanel {
                screen: UiScreen::Paused,
            },
            NodeBundle {
                style: Style {
                    width: Val::Px(450.0),
                    padding: UiRect::all(Val::Px(30.0)),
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
                "PAUSA",
                TextStyle {
                    font: font.clone(),
                    font_size: 30.0,
                    color: Color::srgb(0.25, 0.95, 0.52),
                },
            ));
            spawn_menu_button(panel, UiAction::Resume, "CONTINUAR", font.clone());
            spawn_menu_button(panel, UiAction::BackMain, "MENÚ PRINCIPAL", font.clone());
            spawn_menu_button(panel, UiAction::Quit, "SALIR DEL JUEGO", font);
        });
}

fn spawn_menu_button(
    parent: &mut ChildBuilder,
    action: UiAction,
    label: &str,
    font: Handle<Font>,
) {
    parent
        .spawn((
            action,
            ButtonBundle {
                style: Style {
                    width: Val::Px(330.0),
                    min_height: Val::Px(42.0),
                    margin: UiRect::top(Val::Px(8.0)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                background_color: Color::srgb(0.07, 0.18, 0.12).into(),
                ..default()
            },
        ))
        .with_children(|button| {
            button.spawn((
                UiButtonLabel,
                TextBundle::from_section(
                    label,
                    TextStyle {
                        font,
                        font_size: 16.0,
                        color: Color::WHITE,
                    },
                ),
            ));
        });
}

fn spawn_workout_hud(parent: &mut ChildBuilder, font: Handle<Font>) {
    parent
        .spawn((
            WorkoutHud,
            NodeBundle {
                style: Style {
                    position_type: PositionType::Absolute,
                    left: Val::Px(18.0),
                    top: Val::Px(18.0),
                    width: Val::Px(330.0),
                    padding: UiRect::all(Val::Px(16.0)),
                    flex_direction: FlexDirection::Column,
                    ..default()
                },
                background_color: Color::srgba(0.015, 0.035, 0.045, 0.90).into(),
                ..default()
            },
        ))
        .with_children(|hud| {
            hud.spawn(TextBundle::from_section(
                "WORKOUT STATUS",
                TextStyle {
                    font: font.clone(),
                    font_size: 17.0,
                    color: Color::srgb(0.25, 0.95, 0.52),
                },
            ));
            hud.spawn((
                HudStatusText,
                TextBundle::from_section(
                    "Explora el gimnasio y selecciona una máquina",
                    TextStyle {
                        font: font.clone(),
                        font_size: 14.0,
                        color: Color::WHITE,
                    },
                ),
            ));
            hud.spawn(TextBundle::from_section(
                "RESISTENCIA",
                TextStyle {
                    font: font.clone(),
                    font_size: 12.0,
                    color: Color::srgb(0.65, 0.78, 0.68),
                },
            ));
            hud.spawn((
                NodeBundle {
                    style: Style {
                        width: Val::Percent(100.0),
                        height: Val::Px(10.0),
                        margin: UiRect::bottom(Val::Px(8.0)),
                        ..default()
                    },
                    background_color: Color::srgb(0.08, 0.12, 0.10).into(),
                    ..default()
                },
            ))
            .with_children(|meter| {
                meter.spawn((
                    HudResistanceFill,
                    NodeBundle {
                        style: Style {
                            width: Val::Percent(0.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        background_color: Color::srgb(0.95, 0.60, 0.18).into(),
                        ..default()
                    },
                ));
            });
            hud.spawn(TextBundle::from_section(
                "FUERZA APLICADA",
                TextStyle {
                    font: font.clone(),
                    font_size: 12.0,
                    color: Color::srgb(0.65, 0.78, 0.68),
                },
            ));
            hud.spawn((
                NodeBundle {
                    style: Style {
                        width: Val::Percent(100.0),
                        height: Val::Px(10.0),
                        margin: UiRect::bottom(Val::Px(8.0)),
                        ..default()
                    },
                    background_color: Color::srgb(0.08, 0.12, 0.10).into(),
                    ..default()
                },
            ))
            .with_children(|meter| {
                meter.spawn((
                    HudForceFill,
                    NodeBundle {
                        style: Style {
                            width: Val::Percent(0.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        background_color: Color::srgb(0.25, 0.95, 0.52).into(),
                        ..default()
                    },
                ));
            });
            hud.spawn(TextBundle::from_section(
                "WASD/Flechas: mover  |  Mouse: cámara\nM: ejercicios  |  ESC: pausa",
                TextStyle {
                    font,
                    font_size: 12.0,
                    color: Color::srgb(0.55, 0.65, 0.60),
                },
            ));
        });
}

fn handle_ui_shortcuts(
    keys: Res<ButtonInput<KeyCode>>,
    mut ui: ResMut<GameUiState>,
    interaction: Res<MachineInteraction>,
    mut session: ResMut<WorkoutSession>,
    mut exit: EventWriter<AppExit>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        match ui.screen {
            UiScreen::MainMenu => {
                exit.send(AppExit::Success);
            }
            UiScreen::Playing => ui.screen = UiScreen::Paused,
            UiScreen::Paused => ui.screen = UiScreen::Playing,
            UiScreen::CharacterSelect | UiScreen::ExerciseMenu | UiScreen::RoutineLibrary | UiScreen::RoutineCreate | UiScreen::WorkoutHistory => {
                ui.screen = UiScreen::MainMenu
            }
        }
    }

    if keys.just_pressed(KeyCode::Enter) && ui.screen == UiScreen::MainMenu {
        ui.screen = UiScreen::Playing;
    }
    if keys.just_pressed(KeyCode::KeyM) && ui.screen == UiScreen::Playing {
        ui.screen = UiScreen::ExerciseMenu;
    }
    if keys.just_pressed(KeyCode::KeyN)
        && ui.screen == UiScreen::Playing
        && interaction.using.is_some()
    {
        session.series = (session.series + 1).min(session.total_series.max(1));
    }
}

fn clear_active_machine(
    interaction: &mut MachineInteraction,
    selection: &mut CharacterSelection,
    parts_q: &mut Query<(&MachineAnimatedPart, &mut Transform)>,
) {
    if let Some(machine) = interaction.using {
        for (part, mut transform) in parts_q.iter_mut() {
            if part.machine == machine {
                transform.translation = part.base_translation;
                transform.rotation = part.base_rotation;
            }
        }
    }
    interaction.using = None;
    interaction.configuring = None;
    interaction.active_pose = None;
    interaction.elapsed = 0.0;
    selection.forced_pose = None;
}

fn handle_ui_actions(
    mut actions_q: Query<(&Interaction, &UiAction), Changed<Interaction>>,
    mut ui: ResMut<GameUiState>,
    mut character: ResMut<CharacterSelection>,
    mut interaction: ResMut<MachineInteraction>,
    mut parts_q: Query<(&MachineAnimatedPart, &mut Transform)>,
    mut exit: EventWriter<AppExit>,
) {
    for (interaction_state, action) in &mut actions_q {
        if *interaction_state != Interaction::Pressed {
            continue;
        }
        match action {
            UiAction::Start | UiAction::Continue => ui.screen = UiScreen::Playing,
            UiAction::OpenCharacter => ui.screen = UiScreen::CharacterSelect,
            UiAction::OpenExercises => ui.screen = UiScreen::ExerciseMenu,
            UiAction::Resume => ui.screen = UiScreen::Playing,
            UiAction::BackMain => {
                clear_active_machine(&mut interaction, &mut character, &mut parts_q);
                ui.screen = UiScreen::MainMenu;
            }
            UiAction::SelectMale => {
                character.gender = CharacterGender::Male;
                character.gender_changed = true;
            }
            UiAction::SelectFemale => {
                character.gender = CharacterGender::Female;
                character.gender_changed = true;
            }
            UiAction::CycleMachine => ui.request_machine_cycle = true,
            UiAction::Quit => {
                exit.send(AppExit::Success);
            }
        }
    }
}

fn update_menu_button_styles(
    mut buttons_q: Query<(&Interaction, &mut BackgroundColor), With<UiAction>>,
) {
    for (interaction, mut background) in &mut buttons_q {
        *background = match interaction {
            Interaction::Pressed => Color::srgb(0.18, 0.75, 0.38).into(),
            Interaction::Hovered => Color::srgb(0.11, 0.34, 0.20).into(),
            Interaction::None => Color::srgb(0.07, 0.18, 0.12).into(),
        };
    }
}

fn update_ui_visibility(
    ui: Res<GameUiState>,
    mut panels_q: Query<(&UiPanel, &mut Visibility), Without<WorkoutHud>>,
    mut hud_q: Query<&mut Visibility, With<WorkoutHud>>,
) {
    for (panel, mut visibility) in &mut panels_q {
        *visibility = if panel.screen == ui.screen {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    for mut visibility in &mut hud_q {
        *visibility = if ui.screen == UiScreen::Playing {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

fn update_exercise_menu_status(
    ui: Res<GameUiState>,
    interaction: Res<MachineInteraction>,
    points_q: Query<&InteractionPoint>,
    specs_q: Query<&MachineSpec>,
    mut status_q: Query<&mut Text, With<ExerciseMenuStatus>>,
) {
    if ui.screen != UiScreen::ExerciseMenu {
        return;
    }
    let selected = interaction.selected.or(interaction.nearby);
    let message = selected
        .and_then(|entity| {
            let point = points_q.get(entity).ok()?;
            let spec = specs_q.get(entity).ok()?;
            Some(format!(
                "Máquina seleccionada: {}\n{} | Carga: {:.0}-{:.0} kg",
                point.label, spec.category, spec.load_range_kg.x, spec.load_range_kg.y
            ))
        })
        .unwrap_or_else(|| "Máquina seleccionada: ninguna\nAcércate a una estación".to_string());
    if let Ok(mut text) = status_q.get_single_mut() {
        text.sections[0].value = message;
    }
}

fn update_workout_session(
    time: Res<Time>,
    ui: Res<GameUiState>,
    interaction: Res<MachineInteraction>,
    mut session: ResMut<WorkoutSession>,
) {
    if ui.screen != UiScreen::Playing {
        return;
    }
    if let Some(machine) = interaction.using {
        if session.active_machine != Some(machine) {
            session.active_machine = Some(machine);
            session.series = 1;
            session.elapsed_seconds = 0.0;
        }
        session.elapsed_seconds += time.delta_seconds();
    } else {
        session.active_machine = None;
    }
}

fn update_workout_hud(
    ui: Res<GameUiState>,
    session: Res<WorkoutSession>,
    interaction: Res<MachineInteraction>,
    points_q: Query<&InteractionPoint>,
    specs_q: Query<&MachineSpec>,
    loadouts_q: Query<&MachineLoadout>,
    physics_q: Query<&MachinePhysicsState>,
    mut status_q: Query<&mut Text, With<HudStatusText>>,
    mut resistance_q: Query<
        &mut Style,
        (With<HudResistanceFill>, Without<HudForceFill>),
    >,
    mut force_q: Query<&mut Style, (With<HudForceFill>, Without<HudResistanceFill>)>,
) {
    if ui.screen != UiScreen::Playing {
        return;
    }
    let selected = interaction
        .using
        .or(interaction.selected)
        .or(interaction.nearby);
    let mut message = String::from("Explora el gimnasio y selecciona una máquina");
    let mut resistance_ratio = 0.0;
    let mut force_ratio = 0.0;

    if let Some(entity) = selected {
        if let (Ok(point), Ok(spec), Ok(loadout)) = (
            points_q.get(entity),
            specs_q.get(entity),
            loadouts_q.get(entity),
        ) {
            let physics = physics_q.get(entity).ok();
            let (force, resistance, capacity, phase, repetitions) = physics
                .map(|state| {
                    (
                        state.applied_force_n,
                        state.resistance_force_n,
                        state.capacity_force_n,
                        state.phase.label(),
                        state.repetitions,
                    )
                })
                .unwrap_or((0.0, spec.resistance_newtons(loadout.selected_load_kg), 0.0, "selección", 0));
            resistance_ratio = if capacity > 0.0 {
                (resistance / capacity).clamp(0.0, 1.0)
            } else {
                0.0
            };
            force_ratio = if capacity > 0.0 {
                (force / capacity).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let timer_seconds = session.elapsed_seconds.max(0.0) as u32;
            message = format!(
                "{}\nCarga: {:.1} kg\nRepeticiones: {}   Series: {}/{}\nFuerza: {:.0} N | Resistencia: {:.0} N\nFase: {}\nTiempo: {:02}:{:02}\n\nE: configurar/salir   M: ejercicios   ESC: pausa",
                point.label,
                loadout.selected_load_kg,
                repetitions,
                session.series.max(1),
                session.total_series.max(1),
                force,
                resistance,
                phase,
                timer_seconds / 60,
                timer_seconds % 60,
            );
        }
    }
    if let Ok(mut text) = status_q.get_single_mut() {
        text.sections[0].value = message;
    }
    if let Ok(mut style) = resistance_q.get_single_mut() {
        style.width = Val::Percent(resistance_ratio * 100.0);
    }
    if let Ok(mut style) = force_q.get_single_mut() {
        style.width = Val::Percent(force_ratio * 100.0);
    }
}

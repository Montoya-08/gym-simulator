//! Sistema de progresión del jugador.
//!
//! Toda la progresión se calcula a partir del historial de sesiones
//! (`WorkoutHistory`). No hay incrementos arbitrarios: el nivel, la fuerza
//! virtual y la resistencia virtual se derivan del trabajo real registrado.

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::game::character::CharacterGender;
use crate::game::workout::{
    MuscleGroup, WorkoutHistory, WorkoutHistoryEntry,
};

/// Carpeta de guardado (junto a Cargo.toml).
fn saves_dir() -> PathBuf {
    std::env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("saves")
}

fn ensure_saves_dir() -> Result<PathBuf, String> {
    let dir = saves_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("No se pudo crear saves/: {e}"))?;
    Ok(dir)
}

/// Ruta del archivo de progresión del jugador.
fn progression_path() -> PathBuf {
    saves_dir().join("player_progression.json")
}

// ---------------------------------------------------------------------------
// Perfil del jugador
// ---------------------------------------------------------------------------

/// Perfil del jugador. Se deriva enteramente del historial de entrenamientos.
#[derive(Resource, Default, Clone, Debug, Serialize, Deserialize)]
pub struct PlayerProfile {
    pub name: String,
    pub character_gender: CharacterGender,
    pub level: u32,
    pub experience: u64,
    pub virtual_strength: f32,
    pub virtual_endurance: f32,
}

impl PlayerProfile {
    pub fn new(name: String, character_gender: CharacterGender) -> Self {
        Self {
            name,
            character_gender,
            ..Default::default()
        }
    }
}

/// Estadísticas calculadas desde el historial de sesiones.
#[derive(Resource, Default, Clone, Debug, Serialize, Deserialize)]
pub struct ProgressionStats {
    pub personal_records: Vec<PersonalRecord>,
    pub muscle_stats: Vec<MuscleGroupStats>,
    pub workout_evolution: Vec<WorkoutEvolutionPoint>,
    pub total_workouts: u32,
    pub total_sets: u32,
    pub total_reps: u32,
    pub total_volume_kg: f32,
    /// Contador interno para detectar cambios en el historial y disparar recalculo.
    #[serde(skip)]
    _last_history_len: usize,
}

/// Récord personal de un ejercicio.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PersonalRecord {
    pub exercise_id: String,
    pub exercise_name: String,
    pub max_weight_kg: f32,
    pub max_reps: u32,
    pub last_updated: String,
}

/// Estadísticas de un grupo muscular.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MuscleGroupStats {
    pub group: MuscleGroup,
    pub workouts: u32,
    pub sets: u32,
    pub reps: u32,
    pub volume_kg: f32,
    pub avg_weight: f32,
}

/// Punto de evolución de un entrenamiento.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WorkoutEvolutionPoint {
    pub date: String,
    pub session_id: String,
    pub duration_seconds: f32,
    pub sets: u32,
    pub reps: u32,
    pub volume_kg: f32,
    pub completed: bool,
}

// ---------------------------------------------------------------------------
// Calculo de progresion desde el historial
// ---------------------------------------------------------------------------

/// XP otorgado por completar una sesion.
const XP_SESSION_COMPLETED: u64 = 100;
/// XP por serie realizada.
const XP_PER_SET: u64 = 5;
/// XP por repeticion realizada.
const XP_PER_REP: u64 = 2;
/// XP necesarios por nivel.
const XP_PER_LEVEL: u64 = 1000;

fn xp_for_entry(entry: &WorkoutHistoryEntry) -> u64 {
    let mut xp = 0u64;
    if entry.completed {
        xp += XP_SESSION_COMPLETED;
    }
    for ex in &entry.exercises {
        for s in &ex.sets {
            xp += XP_PER_SET;
            xp += s.performed_reps as u64 * XP_PER_REP;
        }
    }
    xp
}

fn level_from_experience(xp: u64) -> u32 {
    ((xp / XP_PER_LEVEL) + 1) as u32
}

fn is_cardio_group(group_label: &str) -> bool {
    group_label.eq_ignore_ascii_case("cardio")
}

fn recalculate_from_history(
    profile: &mut PlayerProfile,
    stats: &mut ProgressionStats,
    history: &WorkoutHistory,
) {
    // --- Experiencia y nivel ---
    let total_xp: u64 = history.entries.iter().map(xp_for_entry).sum();
    profile.experience = total_xp;
    profile.level = level_from_experience(total_xp);

    // --- Récords personales ---
    let mut pr_map: HashMap<String, PersonalRecord> = HashMap::new();
    for entry in &history.entries {
        for ex in &entry.exercises {
            for s in &ex.sets {
                let pr = pr_map
                    .entry(ex.exercise_name.clone())
                    .or_insert(PersonalRecord {
                        exercise_id: ex.exercise_name.clone(),
                        exercise_name: ex.exercise_name.clone(),
                        max_weight_kg: 0.0,
                        max_reps: 0,
                        last_updated: entry.date.clone(),
                    });
                if s.performed_weight_kg > pr.max_weight_kg {
                    pr.max_weight_kg = s.performed_weight_kg;
                }
                if s.performed_reps > pr.max_reps {
                    pr.max_reps = s.performed_reps;
                }
                pr.last_updated = entry.date.clone();
            }
        }
    }
    let mut personal_records: Vec<PersonalRecord> = pr_map.into_values().collect();
    personal_records.sort_by(|a, b| {
        b.max_weight_kg
            .partial_cmp(&a.max_weight_kg)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    // --- Estadísticas por grupo muscular ---
    let mut muscle_map: HashMap<MuscleGroup, MuscleGroupStats> = HashMap::new();
    for entry in &history.entries {
        for ex in &entry.exercises {
            let group = muscle_group_from_label(&ex.muscle_group);
            let ms = muscle_map
                .entry(group)
                .or_insert(MuscleGroupStats {
                    group,
                    workouts: 0,
                    sets: 0,
                    reps: 0,
                    volume_kg: 0.0,
                    avg_weight: 0.0,
                });
            ms.workouts += 1;
            for s in &ex.sets {
                ms.sets += 1;
                ms.reps += s.performed_reps;
                ms.volume_kg += s.performed_weight_kg * s.performed_reps as f32;
            }
        }
    }
    for ms in muscle_map.values_mut() {
        if ms.reps > 0 {
            ms.avg_weight = ms.volume_kg / ms.reps as f32;
        }
    }
    let mut muscle_stats: Vec<MuscleGroupStats> = muscle_map.into_values().collect();
    muscle_stats.sort_by(|a, b| {
        b.volume_kg
            .partial_cmp(&a.volume_kg)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    // --- Evolución de entrenamientos ---
    let mut evolution: Vec<WorkoutEvolutionPoint> = Vec::new();
    for entry in &history.entries {
        let total_reps: u32 = entry
            .exercises
            .iter()
            .flat_map(|e| &e.sets)
            .map(|s| s.performed_reps)
            .sum();
        let volume_kg: f32 = entry
            .exercises
            .iter()
            .flat_map(|e| &e.sets)
            .map(|s| s.performed_weight_kg * s.performed_reps as f32)
            .sum();
        evolution.push(WorkoutEvolutionPoint {
            date: entry.date.clone(),
            session_id: entry.id.clone(),
            duration_seconds: entry.duration_seconds,
            sets: entry.total_sets,
            reps: total_reps,
            volume_kg,
            completed: entry.completed,
        });
    }

    // --- Fuerza virtual: promedio ponderado del peso max en ejercicios no cardio ---
    let non_cardio_prs: Vec<&PersonalRecord> = personal_records
        .iter()
        .filter(|pr| !is_cardio_group(&pr.exercise_name))
        .collect();
    let mut strength_weighted_sum = 0.0;
    let mut strength_weight_total = 0.0;
    for pr in &non_cardio_prs {
        if pr.max_weight_kg > 0.0 {
            // Ponderar por el propio peso para dar más relevancia a cargas altas.
            strength_weighted_sum += pr.max_weight_kg * pr.max_weight_kg;
            strength_weight_total += pr.max_weight_kg;
        }
    }
    let virtual_strength = if strength_weight_total > 0.0 {
        strength_weighted_sum / strength_weight_total
    } else {
        0.0
    };

    // --- Resistencia virtual: función de repeticiones totales y sesiones cardio ---
    let total_reps_all: u32 = history
        .entries
        .iter()
        .flat_map(|e| &e.exercises)
        .flat_map(|e| &e.sets)
        .map(|s| s.performed_reps)
        .sum();
    let cardio_sessions: u32 = history
        .entries
        .iter()
        .filter(|e| {
            e.exercises
                .iter()
                .any(|ex| is_cardio_group(&ex.muscle_group))
        })
        .count() as u32;
    let virtual_endurance = ((total_reps_all as f32) / 10.0 + (cardio_sessions as f32) * 5.0)
        .clamp(0.0, 100.0);

    profile.virtual_strength = virtual_strength;
    profile.virtual_endurance = virtual_endurance;

    stats.personal_records = personal_records;
    stats.muscle_stats = muscle_stats;
    stats.workout_evolution = evolution;
    stats.total_workouts = history.entries.len() as u32;
    stats.total_sets = history.entries.iter().map(|e| e.total_sets).sum();
    stats.total_reps = total_reps_all;
    stats.total_volume_kg = history
        .entries
        .iter()
        .flat_map(|e| &e.exercises)
        .flat_map(|e| &e.sets)
        .map(|s| s.performed_weight_kg * s.performed_reps as f32)
        .sum();
    stats._last_history_len = history.entries.len();
}

fn muscle_group_from_label(label: &str) -> MuscleGroup {
    match label {
        "Pecho" => MuscleGroup::Chest,
        "Espalda" => MuscleGroup::Back,
        "Hombros" => MuscleGroup::Shoulders,
        "Brazos" => MuscleGroup::Arms,
        "Piernas" => MuscleGroup::Legs,
        "Cardio" => MuscleGroup::Cardio,
        _ => MuscleGroup::Legs,
    }
}

// ---------------------------------------------------------------------------
// Persistencia
// ---------------------------------------------------------------------------

fn load_progression() -> (PlayerProfile, ProgressionStats) {
    let path = progression_path();
    if !path.exists() {
        return (PlayerProfile::default(), ProgressionStats::default());
    }
    match fs::read_to_string(&path) {
        Ok(text) => match serde_json::from_str::<ProgressionSaveFile>(&text) {
            Ok(save) => (
                save.profile,
                ProgressionStats {
                    personal_records: save.stats.personal_records,
                    muscle_stats: save.stats.muscle_stats,
                    workout_evolution: save.stats.workout_evolution,
                    total_workouts: save.stats.total_workouts,
                    total_sets: save.stats.total_sets,
                    total_reps: save.stats.total_reps,
                    total_volume_kg: save.stats.total_volume_kg,
                    _last_history_len: 0,
                },
            ),
            Err(e) => {
                warn!("No se pudo leer la progresión guardada: {e}");
                (PlayerProfile::default(), ProgressionStats::default())
            }
        },
        Err(e) => {
            warn!("No se pudo leer el archivo de progresión: {e}");
            (PlayerProfile::default(), ProgressionStats::default())
        }
    }
}

fn save_progression(profile: &PlayerProfile, stats: &ProgressionStats) -> Result<(), String> {
    let dir = ensure_saves_dir()?;
    let path = dir.join("player_progression.json");
    let save = ProgressionSaveFile {
        profile: profile.clone(),
        stats: ProgressionStatsSave {
            personal_records: stats.personal_records.clone(),
            muscle_stats: stats.muscle_stats.clone(),
            workout_evolution: stats.workout_evolution.clone(),
            total_workouts: stats.total_workouts,
            total_sets: stats.total_sets,
            total_reps: stats.total_reps,
            total_volume_kg: stats.total_volume_kg,
        },
    };
    let json = serde_json::to_string_pretty(&save).map_err(|e| e.to_string())?;
    fs::write(path, json).map_err(|e| e.to_string())
}

#[derive(Serialize, Deserialize)]
struct ProgressionSaveFile {
    profile: PlayerProfile,
    stats: ProgressionStatsSave,
}

#[derive(Serialize, Deserialize)]
struct ProgressionStatsSave {
    personal_records: Vec<PersonalRecord>,
    muscle_stats: Vec<MuscleGroupStats>,
    workout_evolution: Vec<WorkoutEvolutionPoint>,
    total_workouts: u32,
    total_sets: u32,
    total_reps: u32,
    total_volume_kg: f32,
}

// ---------------------------------------------------------------------------
// Sistemas Bevy
// ---------------------------------------------------------------------------

/// Carga la progresión guardada al iniciar el juego.
fn load_saved_progression(
    mut profile: ResMut<PlayerProfile>,
    mut stats: ResMut<ProgressionStats>,
) {
    let (loaded_profile, loaded_stats) = load_progression();
    *profile = loaded_profile;
    *stats = loaded_stats;
}

/// Recalcula la progresión cuando el historial de sesiones cambia.
fn recalculate_progression_system(
    mut profile: ResMut<PlayerProfile>,
    mut stats: ResMut<ProgressionStats>,
    history: Res<WorkoutHistory>,
) {
    if stats._last_history_len == history.entries.len() {
        return;
    }
    recalculate_from_history(&mut profile, &mut stats, &history);
}

/// Guarda la progresión cuando cambia.
fn save_progression_system(
    profile: Res<PlayerProfile>,
    stats: Res<ProgressionStats>,
) {
    if stats._last_history_len == 0 {
        return;
    }
    if let Err(e) = save_progression(&profile, &stats) {
        warn!("No se pudo guardar la progresión: {e}");
    }
}

// ---------------------------------------------------------------------------
// Plugin
// ---------------------------------------------------------------------------

pub struct ProgressionPlugin;

impl Plugin for ProgressionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerProfile>()
            .init_resource::<ProgressionStats>()
            .add_systems(Startup, load_saved_progression)
            .add_systems(
                Update,
                (recalculate_progression_system, save_progression_system).chain(),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::workout::{
        SetRecord, WorkoutHistory, WorkoutHistoryEntry,
    };

    fn make_set(performed_reps: u32, performed_weight_kg: f32) -> SetRecord {
        SetRecord {
            exercise_name: "Test".into(),
            set_number: 1,
            target_reps: performed_reps,
            performed_reps,
            target_weight_kg: performed_weight_kg,
            performed_weight_kg,
            rest_seconds: 60.0,
            completed: true,
        }
    }

    fn make_exercise_record(
        _exercise_id: &str,
        exercise_name: &str,
        muscle_group: &str,
        sets: Vec<SetRecord>,
    ) -> crate::game::workout::ExerciseRecord {
        crate::game::workout::ExerciseRecord {
            exercise_name: exercise_name.to_string(),
            muscle_group: muscle_group.to_string(),
            sets,
        }
    }

    #[test]
    fn xp_and_level_derive_from_history() {
        let entry = WorkoutHistoryEntry {
            id: "s1".into(),
            date: "dia 1".into(),
            duration_seconds: 3600.0,
            exercises: vec![make_exercise_record(
                "BenchPress",
                "Press de pecho",
                "Pecho",
                vec![make_set(10, 30.0), make_set(10, 30.0)],
            )],
            total_sets: 2,
            completed: true,
        };
        let xp = xp_for_entry(&entry);
        assert_eq!(xp, 100 + 2 * 5 + 2 * 10 * 2); // 100 + 10 + 40 = 150
        assert_eq!(level_from_experience(xp), 1);
    }

    #[test]
    fn personal_records_capture_max_weight() {
        let entry = WorkoutHistoryEntry {
            id: "s1".into(),
            date: "dia 1".into(),
            duration_seconds: 3600.0,
            exercises: vec![make_exercise_record(
                "BenchPress",
                "Press de pecho",
                "Pecho",
                vec![
                    make_set(10, 30.0),
                    make_set(8, 40.0),
                ],
            )],
            total_sets: 2,
            completed: true,
        };
        let history = WorkoutHistory {
            entries: vec![entry],
        };
        let mut profile = PlayerProfile::default();
        let mut stats = ProgressionStats::default();
        recalculate_from_history(&mut profile, &mut stats, &history);
        assert_eq!(stats.personal_records.len(), 1);
        let pr = &stats.personal_records[0];
        assert_eq!(pr.exercise_id, "Press de pecho");
        assert_eq!(pr.exercise_name, "Press de pecho");
        assert_eq!(pr.max_weight_kg, 40.0);
        assert_eq!(pr.max_reps, 10);
    }

    #[test]
    fn muscle_stats_aggregate_volume() {
        let entry = WorkoutHistoryEntry {
            id: "s1".into(),
            date: "dia 1".into(),
            duration_seconds: 3600.0,
            exercises: vec![
                make_exercise_record(
                    "BenchPress",
                    "Press de pecho",
                    "Pecho",
                    vec![make_set(10, 30.0)],
                ),
                make_exercise_record(
                    "LegPress",
                    "Prensa de piernas",
                    "Piernas",
                    vec![make_set(12, 60.0)],
                ),
            ],
            total_sets: 2,
            completed: true,
        };
        let history = WorkoutHistory { entries: vec![entry] };
        let mut profile = PlayerProfile::default();
        let mut stats = ProgressionStats::default();
        recalculate_from_history(&mut profile, &mut stats, &history);
        assert_eq!(stats.muscle_stats.len(), 2);
        let chest = stats
            .muscle_stats
            .iter()
            .find(|m| m.group == MuscleGroup::Chest)
            .unwrap();
        assert_eq!(chest.volume_kg, 300.0);
        let legs = stats
            .muscle_stats
            .iter()
            .find(|m| m.group == MuscleGroup::Legs)
            .unwrap();
        assert_eq!(legs.volume_kg, 720.0);
    }

    #[test]
    fn virtual_strength_zero_when_no_lifts() {
        let entry = WorkoutHistoryEntry {
            id: "s1".into(),
            date: "dia 1".into(),
            duration_seconds: 3600.0,
            exercises: vec![make_exercise_record(
                "TreadmillRun",
                "Cinta de correr",
                "Cardio",
                vec![make_set(20, 0.0)],
            )],
            total_sets: 1,
            completed: true,
        };
        let history = WorkoutHistory { entries: vec![entry] };
        let mut profile = PlayerProfile::default();
        let mut stats = ProgressionStats::default();
        recalculate_from_history(&mut profile, &mut stats, &history);
        assert_eq!(profile.virtual_strength, 0.0);
        assert!(profile.virtual_endurance > 0.0);
    }

    #[test]
    fn progression_depends_on_history_not_arbitrary() {
        // Sin historial: progresión en cero.
        let empty_history = WorkoutHistory { entries: vec![] };
        let mut profile = PlayerProfile::default();
        let mut stats = ProgressionStats::default();
        recalculate_from_history(&mut profile, &mut stats, &empty_history);
        assert_eq!(profile.level, 1);
        assert_eq!(profile.experience, 0);
        assert_eq!(profile.virtual_strength, 0.0);
        assert_eq!(profile.virtual_endurance, 0.0);
        assert_eq!(stats.total_workouts, 0);
    }
}

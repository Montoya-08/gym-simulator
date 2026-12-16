//! Sistema de interacción con máquinas del gimnasio.
//!
//! Permite al jugador acercarse a cualquier máquina, pulsar `E` para iniciar
//! el ejercicio específico de esa máquina (con postura real, colocación exacta
//! y animación sincronizada de las piezas móviles de la máquina), y pulsar `E`
//! de nuevo para bajar a un punto seguro en el pasillo.

use std::f32::consts::FRAC_PI_2;

use serde::{Deserialize, Serialize};

use bevy::prelude::*;

use super::materials::GymMaterials;
use crate::game::{GameUiState, UiFont, UiScreen};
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
    pub load_system: MachineLoadSystem,
    pub load_step_kg: f32,
    /// Multiplicador mecánico entre la carga indicada y la resistencia efectiva.
    pub resistance_factor: f32,
    pub default_load_kg: f32,
    /// Parámetros de simulación configurables para el recorrido de la estación.
    pub physics: MachinePhysicsConfig,
}

/// Grupo de fuerza virtual usado para calcular la capacidad del personaje.
/// Estos valores pertenecen al gameplay y no representan una medición humana.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MachineStrengthGroup {
    UpperBody,
    LowerBody,
    General,
}

/// Parámetros de la simulación de una máquina.
#[derive(Clone, Copy, Debug)]
pub struct MachinePhysicsConfig {
    pub effective_mass_kg: f32,
    pub friction_force_n: f32,
    pub return_spring_force_n: f32,
    /// Fracción configurable de la resistencia de la carga que actúa como gravedad.
    pub gravity_scale: f32,
    pub damping_per_second: f32,
    pub max_speed: f32,
    /// Límites articulares normalizados del mecanismo [mínimo, máximo].
    pub joint_limits: Vec2,
    pub strength_group: MachineStrengthGroup,
}

impl MachinePhysicsConfig {
    pub fn for_pose(pose: CharacterPose) -> Self {
        let general = Self {
            effective_mass_kg: 28.0,
            friction_force_n: 55.0,
            return_spring_force_n: 24.0,
            gravity_scale: 0.35,
            damping_per_second: 2.0,
            max_speed: 0.9,
            joint_limits: Vec2::new(0.05, 0.95),
            strength_group: MachineStrengthGroup::General,
        };

        match pose {
            CharacterPose::ChestPress => Self {
                effective_mass_kg: 24.0,
                friction_force_n: 75.0,
                return_spring_force_n: 32.0,
                gravity_scale: 0.35,
                damping_per_second: 1.8,
                max_speed: 0.85,
                joint_limits: Vec2::new(0.05, 0.95),
                strength_group: MachineStrengthGroup::UpperBody,
            },
            CharacterPose::LegPress => Self {
                effective_mass_kg: 90.0,
                friction_force_n: 130.0,
                return_spring_force_n: 45.0,
                gravity_scale: 0.90,
                damping_per_second: 1.6,
                max_speed: 0.70,
                joint_limits: Vec2::new(0.05, 0.95),
                strength_group: MachineStrengthGroup::LowerBody,
            },
            CharacterPose::BenchPress
            | CharacterPose::DumbbellPress
            | CharacterPose::DumbbellCurl
            | CharacterPose::BicepCurl
            | CharacterPose::LateralRaise
            | CharacterPose::ShoulderPress
            | CharacterPose::TricepPushdown
            | CharacterPose::LatPulldown
            | CharacterPose::SeatedRow => Self {
                strength_group: MachineStrengthGroup::UpperBody,
                ..general
            },
            CharacterPose::HackSquat
            | CharacterPose::SmithSquat
            | CharacterPose::LegExtension
            | CharacterPose::HipAdduction
            | CharacterPose::HamstringCurl
            | CharacterPose::SquatRack
            | CharacterPose::DumbbellSquat
            | CharacterPose::TreadmillRun
            | CharacterPose::StationaryBike
            | CharacterPose::Elliptical
            | CharacterPose::StairClimber => Self {
                strength_group: MachineStrengthGroup::LowerBody,
                ..general
            },
            _ => general,
        }
    }
}

/// Fase de la ejecución física que consume el sistema de animación.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MachineExercisePhase {
    Preparing,
    Effort,
    Return,
    Rest,
}

impl MachineExercisePhase {
    pub fn label(self) -> &'static str {
        match self {
            Self::Preparing => "preparación",
            Self::Effort => "esfuerzo",
            Self::Return => "retorno",
            Self::Rest => "descanso",
        }
    }
}

/// Capacidad de fuerza configurable del avatar virtual.
#[derive(Resource, Clone, Debug)]
pub struct VirtualCharacterStrength {
    pub upper_body_force_n: f32,
    pub lower_body_force_n: f32,
    pub general_force_n: f32,
    pub effort_ramp_per_second: f32,
}

impl Default for VirtualCharacterStrength {
    fn default() -> Self {
        Self {
            upper_body_force_n: 900.0,
            lower_body_force_n: 1_500.0,
            general_force_n: 700.0,
            effort_ramp_per_second: 4.0,
        }
    }
}

impl VirtualCharacterStrength {
    pub fn capacity_for(&self, group: MachineStrengthGroup) -> f32 {
        match group {
            MachineStrengthGroup::UpperBody => self.upper_body_force_n,
            MachineStrengthGroup::LowerBody => self.lower_body_force_n,
            MachineStrengthGroup::General => self.general_force_n,
        }
    }
}

/// Sistema físico de carga de una estación.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MachineLoadSystem {
    PlateLoaded,
    SelectorStack,
    Dumbbells,
    Bodyweight,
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
    pub confirmed_load_kg: f32,
    pub applied_force: f32,
    pub repetitions: u32,
    pub confirmed: bool,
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

        let load_system = match pose {
            CharacterPose::TreadmillRun
            | CharacterPose::StationaryBike
            | CharacterPose::Elliptical
            | CharacterPose::StairClimber => MachineLoadSystem::Bodyweight,
            CharacterPose::BenchPress
            | CharacterPose::HackSquat
            | CharacterPose::SmithSquat
            | CharacterPose::SquatRack => MachineLoadSystem::PlateLoaded,
            CharacterPose::DumbbellSquat
            | CharacterPose::DumbbellCurl
            | CharacterPose::DumbbellPress => MachineLoadSystem::Dumbbells,
            _ => MachineLoadSystem::SelectorStack,
        };
        let load_step_kg = match pose {
            CharacterPose::BenchPress
            | CharacterPose::HackSquat
            | CharacterPose::SmithSquat
            | CharacterPose::SquatRack
            | CharacterPose::DumbbellSquat
            | CharacterPose::DumbbellCurl
            | CharacterPose::DumbbellPress => 2.5,
            CharacterPose::LegPress => 10.0,
            CharacterPose::TreadmillRun
            | CharacterPose::StationaryBike
            | CharacterPose::Elliptical
            | CharacterPose::StairClimber => 0.0,
            _ => 5.0,
        };
        let resistance_factor = match pose {
            CharacterPose::LegPress => 0.65,
            CharacterPose::HackSquat => 0.80,
            CharacterPose::HipAdduction => 0.70,
            CharacterPose::HamstringCurl => 0.80,
            CharacterPose::TreadmillRun
            | CharacterPose::StationaryBike
            | CharacterPose::Elliptical
            | CharacterPose::StairClimber => 0.0,
            CharacterPose::LatPulldown
            | CharacterPose::SeatedRow
            | CharacterPose::TricepPushdown => 0.75,
            _ => 1.0,
        };
        let default_load_kg = if load_step_kg > 0.0 {
            let initial = (load_range_kg.x + load_step_kg * 2.0).min(load_range_kg.y);
            snap_load_to_step(initial, load_range_kg, load_step_kg)
        } else {
            0.0
        };

        Self {
            category,
            description,
            muscles,
            grip_points,
            movement_limits,
            load_range_kg,
            load_system,
            load_step_kg,
            resistance_factor,
            default_load_kg,
            physics: MachinePhysicsConfig::for_pose(pose),
        }
    }

    pub fn resistance_kg(&self, load_kg: f32) -> f32 {
        load_kg * self.resistance_factor
    }

    pub fn resistance_newtons(&self, load_kg: f32) -> f32 {
        self.resistance_kg(load_kg) * 9.81
    }

    /// Número de elementos visuales necesarios para representar la carga sin
    /// llenar la máquina con una cantidad irreal de discos.
    pub fn visual_unit_kg(&self) -> f32 {
        if self.load_step_kg <= 0.0 || self.load_range_kg.y <= 0.0 {
            return 0.0;
        }
        let target = self.load_range_kg.y / 12.0;
        (target / self.load_step_kg).ceil() * self.load_step_kg
    }

    pub fn visual_capacity(&self) -> usize {
        let unit = self.visual_unit_kg();
        if unit <= 0.0 {
            0
        } else {
            ((self.load_range_kg.y / unit).ceil() as usize).clamp(1, 16)
        }
    }

    /// Opciones compactas que se presentan como selección manual en la UI.
    /// Siempre respeta el paso físico de la máquina e incluye la carga máxima.
    pub fn selectable_loads(&self) -> Vec<f32> {
        if self.load_range_kg.y <= 0.0 || self.load_step_kg <= 0.0 {
            return vec![0.0];
        }
        let option_step = self.load_step_kg * 2.0;
        let count = ((self.load_range_kg.y - self.load_range_kg.x) / option_step)
            .floor()
            .max(0.0) as usize;
        let mut options = Vec::new();
        for index in 0..=count.min(11) {
            options.push(
                (self.load_range_kg.x + index as f32 * option_step)
                    .min(self.load_range_kg.y),
            );
        }
        if options
            .last()
            .is_none_or(|last| (*last - self.load_range_kg.y).abs() > 0.01)
        {
            options.push(self.load_range_kg.y);
        }
        options
    }
}

fn snap_load_to_step(value: f32, range: Vec2, step: f32) -> f32 {
    if step <= 0.0 {
        return range.x;
    }
    let steps = ((value - range.x) / step).round().max(0.0);
    (range.x + steps * step).clamp(range.x, range.y)
}

impl MachineLoadout {
    pub fn from_spec(spec: &MachineSpec) -> Self {
        Self {
            selected_load_kg: spec.default_load_kg,
            confirmed_load_kg: 0.0,
            applied_force: 0.0,
            repetitions: 0,
            confirmed: false,
        }
    }

    pub fn select_load(&mut self, spec: &MachineSpec, load_kg: f32) {
        if spec.load_step_kg <= 0.0 {
            return;
        }
        self.selected_load_kg =
            snap_load_to_step(load_kg, spec.load_range_kg, spec.load_step_kg);
        self.confirmed = false;
        self.applied_force = 0.0;
    }

    pub fn confirm(&mut self, _spec: &MachineSpec) {
        self.confirmed_load_kg = self.selected_load_kg;
        // La fuerza aplicada se calcula durante la simulación, no al confirmar
        // la carga. Mantenerla en cero evita confundir resistencia con esfuerzo.
        self.applied_force = 0.0;
        self.confirmed = true;
    }
}

/// Estado dinámico de una máquina durante el uso.
#[derive(Component, Clone, Debug)]
pub struct MachinePhysicsState {
    pub progress: f32,
    pub velocity: f32,
    pub acceleration: f32,
    pub applied_force_n: f32,
    pub resistance_force_n: f32,
    pub gravity_force_n: f32,
    pub capacity_force_n: f32,
    pub effort: f32,
    pub over_capacity: bool,
    pub repetitions: u32,
    pub phase: MachineExercisePhase,
    pub phase_time: f32,
    last_progress: f32,
}

impl MachinePhysicsState {
    pub fn new(spec: &MachineSpec) -> Self {
        let progress = spec.physics.joint_limits.x;
        Self {
            progress,
            velocity: 0.0,
            acceleration: 0.0,
            applied_force_n: 0.0,
            resistance_force_n: 0.0,
            gravity_force_n: 0.0,
            capacity_force_n: 0.0,
            effort: 0.0,
            over_capacity: false,
            repetitions: 0,
            phase: MachineExercisePhase::Preparing,
            phase_time: 0.0,
            last_progress: progress,
        }
    }

    pub fn reset(&mut self, spec: &MachineSpec) {
        *self = Self::new(spec);
    }

    /// Integra un paso de tiempo usando fuerza neta, resistencia, amortiguación
    /// y límites articulares. `effort_input` debe estar en [0, 1].
    pub fn step(
        &mut self,
        spec: &MachineSpec,
        loadout: &MachineLoadout,
        strength: &VirtualCharacterStrength,
        effort_input: f32,
        delta_seconds: f32,
    ) {
        let dt = delta_seconds.clamp(0.0001, 0.1);
        let config = spec.physics;
        self.phase_time += dt;
        let capacity = strength.capacity_for(config.strength_group).max(0.0);
        let load_force = spec.resistance_newtons(loadout.confirmed_load_kg).max(0.0);
        let gravity_force = load_force * config.gravity_scale.max(0.0);
        let resistance_force = gravity_force + config.friction_force_n.max(0.0);

        self.capacity_force_n = capacity;
        self.gravity_force_n = gravity_force;
        self.resistance_force_n = resistance_force;
        self.over_capacity = resistance_force > capacity + 0.01;

        let preparing = self.phase == MachineExercisePhase::Preparing;
        let target_effort = if preparing && self.phase_time < 0.35 {
            0.0
        } else {
            effort_input.clamp(0.0, 1.0)
        };
        self.effort = approach(
            self.effort,
            target_effort,
            strength.effort_ramp_per_second.max(0.0) * dt,
        );
        self.applied_force_n = capacity * self.effort;

        let return_force = (self.progress - config.joint_limits.x).max(0.0)
            * config.return_spring_force_n.max(0.0);
        let net_force = self.applied_force_n - resistance_force - return_force;
        self.acceleration = net_force / config.effective_mass_kg.max(0.1);
        self.velocity += self.acceleration * dt;
        self.velocity *= (-config.damping_per_second.max(0.0) * dt).exp();
        self.velocity = self
            .velocity
            .clamp(-config.max_speed.abs(), config.max_speed.abs());

        let previous = self.progress;
        self.progress = (self.progress + self.velocity * dt)
            .clamp(config.joint_limits.x, config.joint_limits.y);
        if (self.progress - config.joint_limits.x).abs() < 0.0001 && self.velocity < 0.0
            || (self.progress - config.joint_limits.y).abs() < 0.0001 && self.velocity > 0.0
        {
            self.velocity = 0.0;
        }
        if previous < config.joint_limits.y - 0.002
            && self.progress >= config.joint_limits.y - 0.002
        {
            self.repetitions = self.repetitions.saturating_add(1);
        }
        let next_phase = if preparing && self.phase_time < 0.35 {
            MachineExercisePhase::Preparing
        } else if effort_input > 0.01 {
            MachineExercisePhase::Effort
        } else if self.velocity < -0.01 || self.progress > config.joint_limits.x + 0.01 {
            MachineExercisePhase::Return
        } else {
            MachineExercisePhase::Rest
        };
        if next_phase != self.phase {
            self.phase = next_phase;
            self.phase_time = 0.0;
        }
        self.last_progress = previous;
    }
}

fn approach(current: f32, target: f32, amount: f32) -> f32 {
    if amount <= 0.0 {
        current
    } else if (target - current).abs() <= amount {
        target
    } else {
        current + (target - current).signum() * amount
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

/// Elemento visual que representa discos, cabezas de mancuerna o el selector.
#[derive(Component)]
pub struct MachineWeightVisual {
    pub machine: Entity,
    pub kind: MachineWeightVisualKind,
}

/// Carga física seleccionable directamente desde la vista ampliada.
#[derive(Clone, Copy, Debug)]
pub enum MachineWeightVisualKind {
    Plate { unit_kg: f32, index: usize },
    Dumbbell { unit_kg: f32, index: usize },
    Selector {
        base_translation: Vec3,
        travel: f32,
    },
}

/// Estado de interacción actual del jugador.
#[derive(Resource, Default)]
pub struct MachineInteraction {
    /// Entidad con `InteractionPoint` más cercana (si hay una dentro del radio).
    pub nearby: Option<Entity>,
    /// Estación seleccionada por proximidad o con `Tab`.
    pub selected: Option<Entity>,
    /// Estación que está en modo de preparación de carga.
    pub configuring: Option<Entity>,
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

/// Panel de selección manual de cargas.
#[derive(Component)]
pub struct WeightPickerPanel {
    pub machine: Entity,
}

/// Botón de una carga válida para la máquina seleccionada.
#[derive(Component)]
pub struct WeightOptionButton {
    pub machine: Entity,
    pub load_kg: f32,
}

/// Plugin de interacción con máquinas.
pub struct InteractionPlugin;

impl Plugin for InteractionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MachineInteraction>()
            .init_resource::<VirtualCharacterStrength>()
            .add_systems(
            Update,
            (
                ensure_machine_specs,
                detect_nearby_interaction_points,
                cycle_machine_selection,
                update_weight_picker,
                handle_weight_option_click,
                update_weight_picker_buttons,
                update_machine_weight_visuals,
                update_interaction_prompt,
                update_machine_info_panel,
                handle_machine_interaction,
                simulate_active_machine_physics,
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
    mut meshes: ResMut<Assets<Mesh>>,
    mats: Res<GymMaterials>,
    points_q: Query<(Entity, &InteractionPoint, Option<&MachineSpec>)>,
) {
    for (entity, point, spec) in &points_q {
        if spec.is_none() {
            let machine_spec = MachineSpec::for_pose(point.pose);
            let grip_points = machine_spec.grip_points.clone();
            commands
                .entity(entity)
                .insert((
                    machine_spec.clone(),
                    MachineLoadout::from_spec(&machine_spec),
                    MachinePhysicsState::new(&machine_spec),
                ))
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
            spawn_machine_weight_visuals(
                &mut commands,
                &mut meshes,
                &mats,
                entity,
                point.pose,
                &machine_spec,
            );
        }
    }
}

fn load_visual_anchor(pose: CharacterPose) -> Vec3 {
    match pose {
        CharacterPose::BenchPress => Vec3::new(0.0, 1.02, -0.32),
        CharacterPose::HackSquat => Vec3::new(0.0, 1.36, 0.36),
        CharacterPose::SmithSquat => Vec3::new(0.0, 1.48, 0.0),
        CharacterPose::SquatRack => Vec3::new(0.0, 1.42, 0.0),
        CharacterPose::DumbbellSquat => Vec3::new(0.0, 0.84, 0.0),
        CharacterPose::DumbbellCurl => Vec3::new(0.0, 0.86, 0.0),
        CharacterPose::DumbbellPress => Vec3::new(0.0, 0.65, 0.0),
        CharacterPose::LatPulldown => Vec3::new(0.0, 0.60, -0.54),
        CharacterPose::SeatedRow => Vec3::new(0.0, 0.50, -0.66),
        CharacterPose::ChestPress => Vec3::new(0.0, 0.62, -0.56),
        CharacterPose::ShoulderPress => Vec3::new(0.0, 0.60, -0.54),
        CharacterPose::LateralRaise => Vec3::new(0.0, 0.50, -0.52),
        CharacterPose::BicepCurl => Vec3::new(0.0, 0.48, -0.54),
        CharacterPose::TricepPushdown => Vec3::new(0.0, 0.60, -0.44),
        CharacterPose::LegPress => Vec3::new(0.0, 0.60, -0.92),
        CharacterPose::LegExtension => Vec3::new(0.0, 0.52, -0.62),
        CharacterPose::TreadmillRun => Vec3::new(0.0, 0.28, 0.20),
        CharacterPose::StationaryBike => Vec3::new(0.0, 0.96, 0.25),
        CharacterPose::Elliptical => Vec3::new(0.0, 0.88, 0.0),
        CharacterPose::StairClimber => Vec3::new(0.0, 1.20, -0.16),
        CharacterPose::HipAdduction | CharacterPose::HamstringCurl => {
            Vec3::new(0.0, 0.50, -0.52)
        }
        _ => Vec3::ZERO,
    }
}

fn plate_motion(pose: CharacterPose) -> MachineMotionKind {
    match pose {
        CharacterPose::BenchPress => MachineMotionKind::Translate(Vec3::new(0.0, 0.34, 0.0)),
        CharacterPose::HackSquat => MachineMotionKind::Translate(Vec3::new(0.0, -0.42, 0.18)),
        CharacterPose::SmithSquat => MachineMotionKind::Translate(Vec3::new(0.0, -0.42, 0.0)),
        CharacterPose::SquatRack => MachineMotionKind::Translate(Vec3::new(0.0, -0.34, -0.05)),
        _ => MachineMotionKind::Translate(Vec3::ZERO),
    }
}

fn spawn_machine_weight_visuals(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    mats: &GymMaterials,
    machine: Entity,
    pose: CharacterPose,
    spec: &MachineSpec,
) {
    let anchor = load_visual_anchor(pose);
    match spec.load_system {
        MachineLoadSystem::Bodyweight => {}
        MachineLoadSystem::SelectorStack => {
            commands.entity(machine).with_children(|children| {
                children.spawn((
                    MachineWeightVisual {
                        machine,
                        kind: MachineWeightVisualKind::Selector {
                            base_translation: anchor,
                            travel: 0.72,
                        },
                    },
                    Name::new("WeightSelector"),
                    PbrBundle {
                        mesh: meshes.add(Cuboid::new(0.18, 0.08, 0.10)),
                        material: mats.yellow.clone(),
                        transform: Transform::from_translation(anchor),
                        ..default()
                    },
                ));
            });
        }
        MachineLoadSystem::PlateLoaded => {
            let unit_kg = spec.visual_unit_kg();
            let capacity = spec.visual_capacity();
            let disc_mesh = meshes.add(Cylinder::new(0.22, 0.065));
            commands.entity(machine).with_children(|children| {
                children
                    .spawn((
                        Name::new("SelectedPlateAssembly"),
                        MachineAnimatedPart {
                            machine,
                            base_translation: anchor,
                            base_rotation: Quat::IDENTITY,
                            kind: plate_motion(pose),
                            progress_limits: Vec2::new(0.0, 1.0),
                        },
                        SpatialBundle {
                            transform: Transform::from_translation(anchor),
                            ..default()
                        },
                    ))
                    .with_children(|plates| {
                        for side in [-1.0_f32, 1.0] {
                            for index in 0..capacity {
                                plates.spawn((
                                    MachineWeightVisual {
                                        machine,
                                        kind: MachineWeightVisualKind::Plate { unit_kg, index },
                                    },
                                    Name::new(format!("SelectedPlate{side}{index}")),
                                    PbrBundle {
                                        mesh: disc_mesh.clone(),
                                        material: mats.rubber.clone(),
                                        transform: Transform::from_translation(Vec3::new(
                                            side * (0.76 + index as f32 * 0.075),
                                            0.0,
                                            0.0,
                                        ))
                                        .with_rotation(Quat::from_rotation_z(FRAC_PI_2)),
                                        visibility: Visibility::Hidden,
                                        ..default()
                                    },
                                ));
                            }
                        }
                    });
            });
        }
        MachineLoadSystem::Dumbbells => {
            let unit_kg = spec.visual_unit_kg();
            let capacity = spec.visual_capacity();
            let head_mesh = meshes.add(Cylinder::new(0.10, 0.12));
            commands.entity(machine).with_children(|children| {
                children
                    .spawn((
                        Name::new("SelectedDumbbellAssembly"),
                        SpatialBundle {
                            transform: Transform::from_translation(anchor),
                            ..default()
                        },
                    ))
                    .with_children(|heads| {
                        for side in [-1.0_f32, 1.0] {
                            for index in 0..capacity {
                                heads.spawn((
                                    MachineWeightVisual {
                                        machine,
                                        kind: MachineWeightVisualKind::Dumbbell { unit_kg, index },
                                    },
                                    Name::new(format!("SelectedDumbbell{side}{index}")),
                                    PbrBundle {
                                        mesh: head_mesh.clone(),
                                        material: mats.black.clone(),
                                        transform: Transform::from_translation(Vec3::new(
                                            side * (0.18 + index as f32 * 0.045),
                                            0.0,
                                            0.0,
                                        ))
                                        .with_rotation(Quat::from_rotation_z(FRAC_PI_2)),
                                        visibility: Visibility::Hidden,
                                        ..default()
                                    },
                                ));
                            }
                        }
                    });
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

    let configuring_is_valid = interaction.configuring.is_some_and(|configuring| {
        points_q
            .get(configuring)
            .map(|(_, transform, point)| player_pos.distance(transform.translation) <= point.radius)
            .unwrap_or(false)
    });
    if !configuring_is_valid {
        interaction.configuring = None;
    }
}

/// Permite recorrer las máquinas cercanas sin perder la selección por
/// proximidad. Es útil cuando dos estaciones comparten pasillo.
fn cycle_machine_selection(
    keys: Res<ButtonInput<KeyCode>>,
    mut ui: ResMut<GameUiState>,
    mut interaction: ResMut<MachineInteraction>,
    player_q: Query<&Transform, (With<Player>, Without<InteractionPoint>)>,
    points_q: Query<(Entity, &Transform, &InteractionPoint), Without<Player>>,
) {
    if ui.screen != UiScreen::Playing && ui.screen != UiScreen::ExerciseMenu {
        return;
    }
    let requested_by_menu = ui.request_machine_cycle;
    ui.request_machine_cycle = false;
    if !keys.just_pressed(KeyCode::Tab) && !requested_by_menu
        || interaction.using.is_some()
        || interaction.configuring.is_some()
    {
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
fn update_weight_picker(
    mut commands: Commands,
    ui_font: Res<UiFont>,
    ui: Res<GameUiState>,
    interaction: Res<MachineInteraction>,
    specs_q: Query<&MachineSpec>,
    mut panel_q: Query<(Entity, &WeightPickerPanel, &mut Visibility)>,
) {
    let Some(machine) = interaction.configuring.filter(|_| ui.screen == UiScreen::Playing) else {
        for (_, _, mut visibility) in &mut panel_q {
            *visibility = Visibility::Hidden;
        }
        return;
    };
    let Ok(spec) = specs_q.get(machine) else {
        return;
    };

    if let Ok((panel_entity, panel, mut visibility)) = panel_q.get_single_mut() {
        if panel.machine != machine {
            commands.entity(panel_entity).despawn_recursive();
            return;
        }
        *visibility = Visibility::Inherited;
        return;
    }

    let options = spec.selectable_loads();
    let font = ui_font.0.clone();
    commands
        .spawn((
            WeightPickerPanel { machine },
            NodeBundle {
                style: Style {
                    position_type: PositionType::Absolute,
                    left: Val::Px(18.0),
                    bottom: Val::Px(108.0),
                    width: Val::Px(430.0),
                    padding: UiRect::all(Val::Px(12.0)),
                    flex_direction: FlexDirection::Column,
                    ..default()
                },
                background_color: Color::srgba(0.03, 0.07, 0.10, 0.92).into(),
                ..default()
            },
        ))
        .with_children(|panel| {
            panel.spawn(TextBundle::from_section(
                "Selecciona una carga",
                TextStyle {
                    font: font.clone(),
                    font_size: 19.0,
                    color: Color::srgb(0.25, 0.95, 0.52),
                },
            ));
            panel
                .spawn(NodeBundle {
                    style: Style {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Row,
                        flex_wrap: FlexWrap::Wrap,
                        ..default()
                    },
                    ..default()
                })
                .with_children(|options_container| {
                    for load_kg in options {
                        let label = if load_kg <= 0.0 {
                            "Peso corporal".to_string()
                        } else {
                            format!("{load_kg:.1} kg")
                        };
                        options_container
                            .spawn((
                                WeightOptionButton { machine, load_kg },
                                ButtonBundle {
                                    style: Style {
                                        width: Val::Px(82.0),
                                        height: Val::Px(36.0),
                                        margin: UiRect::all(Val::Px(3.0)),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        ..default()
                                    },
                                    background_color: Color::srgb(0.14, 0.22, 0.28).into(),
                                    ..default()
                                },
                            ))
                            .with_children(|button| {
                                button.spawn(TextBundle::from_section(
                                    label,
                                    TextStyle {
                                        font: font.clone(),
                                        font_size: 14.0,
                                        color: Color::WHITE,
                                    },
                                ));
                            });
                    }
                });
            panel.spawn(TextBundle::from_section(
                "Haz clic en un peso y pulsa ENTER para confirmar",
                TextStyle {
                    font,
                    font_size: 14.0,
                    color: Color::srgb(0.82, 0.88, 0.92),
                },
            ));
        });
}

fn handle_weight_option_click(
    mut buttons_q: Query<(&Interaction, &WeightOptionButton), Changed<Interaction>>,
    mut loadouts_q: Query<(&MachineSpec, &mut MachineLoadout)>,
) {
    for (interaction, button) in &mut buttons_q {
        if *interaction != Interaction::Pressed {
            continue;
        }
        if let Ok((spec, mut loadout)) = loadouts_q.get_mut(button.machine) {
            loadout.select_load(spec, button.load_kg);
        }
    }
}

fn update_weight_picker_buttons(
    interaction: Res<MachineInteraction>,
    loadouts_q: Query<&MachineLoadout>,
    mut buttons_q: Query<(&WeightOptionButton, &mut BackgroundColor)>,
) {
    let Some(machine) = interaction.configuring else {
        return;
    };
    let Ok(loadout) = loadouts_q.get(machine) else {
        return;
    };
    for (button, mut background) in &mut buttons_q {
        if button.machine != machine {
            continue;
        }
        *background = if (button.load_kg - loadout.selected_load_kg).abs() < 0.01 {
            Color::srgb(0.18, 0.75, 0.38).into()
        } else {
            Color::srgb(0.14, 0.22, 0.28).into()
        };
    }
}

fn update_machine_weight_visuals(
    loadouts_q: Query<(&MachineSpec, &MachineLoadout)>,
    mut visuals_q: Query<(&MachineWeightVisual, &mut Visibility, &mut Transform)>,
) {
    for (visual, mut visibility, mut transform) in &mut visuals_q {
        let Ok((spec, loadout)) = loadouts_q.get(visual.machine) else {
            continue;
        };
        match visual.kind {
            MachineWeightVisualKind::Plate { unit_kg, index }
            | MachineWeightVisualKind::Dumbbell { unit_kg, index } => {
                let visible = unit_kg > 0.0
                    && loadout.selected_load_kg + 0.01 >= unit_kg * (index + 1) as f32;
                *visibility = if visible {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                };
            }
            MachineWeightVisualKind::Selector {
                base_translation,
                travel,
            } => {
                let range = (spec.load_range_kg.y - spec.load_range_kg.x).max(0.001);
                let ratio = ((loadout.selected_load_kg - spec.load_range_kg.x) / range)
                    .clamp(0.0, 1.0);
                transform.translation = base_translation + Vec3::Y * travel * ratio;
                *visibility = Visibility::Visible;
            }
        }
    }
}

fn update_interaction_prompt(
    mut commands: Commands,
    ui_font: Res<UiFont>,
    ui: Res<GameUiState>,
    interaction: Res<MachineInteraction>,
    points_q: Query<&InteractionPoint>,
    mut prompt_q: Query<(&mut Text, &mut Visibility), With<InteractionPrompt>>,
) {
    let prompt_message = if ui.screen != UiScreen::Playing {
        String::new()
    } else if let Some(using_entity) = interaction.using {
        points_q
            .get(using_entity)
            .map(|p| format!("SPACE: aplicar fuerza | E - Bajar de {} ({})", p.label, "en ejercicio"))
            .unwrap_or_else(|_| "E - Bajar de la máquina".to_string())
    } else if let Some(configuring_entity) = interaction.configuring {
        points_q
            .get(configuring_entity)
            .map(|p| {
                format!(
                    "Selecciona una carga para {} | ENTER: confirmar y comenzar | E: cancelar",
                    p.label
                )
            })
            .unwrap_or_else(|_| "ENTER: confirmar carga | E: cancelar".to_string())
    } else if let Some(nearby_entity) = interaction.nearby {
        points_q
            .get(nearby_entity)
            .map(|p| format!("E - Seleccionar carga: {}", p.label))
            .unwrap_or_else(|_| "E - Configurar carga".to_string())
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
    ui: Res<GameUiState>,
    interaction: Res<MachineInteraction>,
    points_q: Query<&InteractionPoint>,
    specs_q: Query<&MachineSpec>,
    loadouts_q: Query<&MachineLoadout>,
    physics_q: Query<&MachinePhysicsState>,
    mut panel_q: Query<(&mut Text, &mut Visibility), With<MachineInfoPanel>>,
) {
    let selected = (ui.screen == UiScreen::Playing)
        .then(|| interaction.selected.or(interaction.nearby))
        .flatten();
    let panel_message = selected.and_then(|entity| {
        let point = points_q.get(entity).ok()?;
        let spec = specs_q.get(entity).ok()?;
        let loadout = loadouts_q.get(entity).ok()?;
        let physics = physics_q.get(entity).ok()?;
        let load_label = match spec.load_system {
            MachineLoadSystem::PlateLoaded => "Discos",
            MachineLoadSystem::SelectorStack => "Selector",
            MachineLoadSystem::Dumbbells => "Mancuernas",
            MachineLoadSystem::Bodyweight => "Peso corporal",
        };
        let status = if loadout.confirmed {
            "confirmada"
        } else {
            "pendiente de confirmar"
        };
        let overload = if physics.over_capacity {
            " | SOBRECARGA: reduce la carga"
        } else {
            ""
        };
        let base = format!(
            "{}\n{} ({})\nMúsculos: {}\nAgarres: {} | Recorrido: {:.0}-{:.0}%\nCarga seleccionada: {:.1} kg ({}, {})\nResistencia efectiva: {:.1} kg | Fuerza: {:.0} N\nTAB: seleccionar | ENTER: confirmar",
            point.label,
            spec.description,
            spec.category,
            spec.muscles,
            spec.grip_points.len(),
            spec.movement_limits.x * 100.0,
            spec.movement_limits.y * 100.0,
            loadout.selected_load_kg,
            load_label,
            status,
            spec.resistance_kg(loadout.selected_load_kg),
            spec.resistance_newtons(loadout.selected_load_kg),
        );
        Some(format!(
            "{base}\nFisica: fuerza {:.0} N | resistencia {:.0} N | capacidad {:.0} N\nFase: {} | Velocidad: {:.2} | Aceleracion: {:.2}\nLimites articulares: {:.0}-{:.0}% | Repeticiones: {}{}\nTAB: seleccionar | ENTER: confirmar | SPACE: aplicar fuerza",
            physics.applied_force_n,
            physics.resistance_force_n,
            physics.capacity_force_n,
            physics.phase.label(),
            physics.velocity,
            physics.acceleration,
            spec.physics.joint_limits.x * 100.0,
            spec.physics.joint_limits.y * 100.0,
            physics.repetitions,
            overload,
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
    ui: Res<GameUiState>,
    mut interaction: ResMut<MachineInteraction>,
    mut selection: ResMut<CharacterSelection>,
    mut player_q: Query<&mut Transform, (With<Player>, Without<InteractionPoint>)>,
    points_q: Query<(&Transform, &InteractionPoint), Without<Player>>,
    specs_q: Query<&MachineSpec>,
    mut loadouts_q: Query<&mut MachineLoadout>,
    mut physics_q: Query<&mut MachinePhysicsState>,
    mut parts_q: Query<(&MachineAnimatedPart, &mut Transform), (Without<Player>, Without<InteractionPoint>)>,
) {
    if ui.screen != UiScreen::Playing {
        return;
    }
    let Ok(mut player_transform) = player_q.get_single_mut() else {
        return;
    };

    if interaction.using.is_none() {
        if interaction.configuring.is_none() {
            if keys.just_pressed(KeyCode::KeyE) {
                if let Some(nearby_entity) = interaction.selected.or(interaction.nearby) {
                    interaction.configuring = Some(nearby_entity);
                }
            }
        } else if keys.just_pressed(KeyCode::KeyE) {
            interaction.configuring = None;
        } else if keys.just_pressed(KeyCode::Enter) {
            let Some(configuring_entity) = interaction.configuring else {
                return;
            };
            if let (Ok((point_transform, point)), Ok(spec), Ok(mut loadout)) = (
                points_q.get(configuring_entity),
                specs_q.get(configuring_entity),
                loadouts_q.get_mut(configuring_entity),
            ) {
                loadout.confirm(spec);
                if let Ok(mut physics) = physics_q.get_mut(configuring_entity) {
                    physics.reset(spec);
                }
                let snap_pos =
                    point_transform.translation + point_transform.rotation * point.snap_offset;
                let snap_rot =
                    point_transform.rotation * Quat::from_rotation_y(point.snap_rotation);
                player_transform.translation = snap_pos;
                player_transform.rotation = snap_rot;

                interaction.using = Some(configuring_entity);
                interaction.selected = Some(configuring_entity);
                interaction.configuring = None;
                interaction.active_pose = Some(point.pose);
                interaction.elapsed = 0.0;
                selection.forced_pose = Some(point.pose);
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
fn simulate_active_machine_physics(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    ui: Res<GameUiState>,
    mut interaction: ResMut<MachineInteraction>,
    strength: Res<VirtualCharacterStrength>,
    specs_q: Query<&MachineSpec>,
    mut loadouts_q: Query<&mut MachineLoadout>,
    mut physics_q: Query<&mut MachinePhysicsState>,
) {
    if ui.screen != UiScreen::Playing {
        return;
    }
    let Some(used_machine) = interaction.using else {
        return;
    };
    let Ok(spec) = specs_q.get(used_machine) else {
        return;
    };
    let Ok(mut loadout) = loadouts_q.get_mut(used_machine) else {
        return;
    };
    let Ok(mut physics) = physics_q.get_mut(used_machine) else {
        return;
    };

    let delta_seconds = time.delta_seconds();
    let effort_input = if keys.pressed(KeyCode::Space) { 1.0 } else { 0.0 };
    physics.step(
        spec,
        &loadout,
        &strength,
        effort_input,
        delta_seconds,
    );
    loadout.applied_force = physics.applied_force_n;
    interaction.elapsed += delta_seconds;
}

fn animate_active_machine_parts(
    interaction: Res<MachineInteraction>,
    physics_q: Query<&MachinePhysicsState>,
    mut parts_q: Query<(&MachineAnimatedPart, &mut Transform)>,
) {
    let Some(used_machine) = interaction.using else {
        return;
    };
    let Ok(physics) = physics_q.get(used_machine) else {
        return;
    };

    for (part, mut transform) in &mut parts_q {
        if part.machine != used_machine {
            continue;
        }
        let progress = physics
            .progress
            .clamp(part.progress_limits.x, part.progress_limits.y);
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
                    Quat::from_rotation_x(physics.progress * speed) * part.base_rotation;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loadout_snaps_to_machine_step_and_calculates_resistance() {
        let spec = MachineSpec::for_pose(CharacterPose::LegPress);
        assert_eq!(spec.load_system, MachineLoadSystem::SelectorStack);
        assert_eq!(spec.load_step_kg, 10.0);

        let mut loadout = MachineLoadout::from_spec(&spec);
        loadout.select_load(&spec, 30.0);
        assert_eq!(loadout.selected_load_kg % spec.load_step_kg, 0.0);

        loadout.confirm(&spec);
        assert!(loadout.confirmed);
        assert_eq!(loadout.confirmed_load_kg, loadout.selected_load_kg);
        assert_eq!(loadout.applied_force, 0.0);
    }

    #[test]
    fn cardio_uses_bodyweight_and_does_not_accept_external_load() {
        let spec = MachineSpec::for_pose(CharacterPose::Elliptical);
        assert_eq!(spec.load_system, MachineLoadSystem::Bodyweight);
        assert_eq!(spec.load_step_kg, 0.0);
        assert_eq!(spec.default_load_kg, 0.0);
        assert_eq!(spec.resistance_newtons(80.0), 0.0);
    }

    #[test]
    fn plate_visual_capacity_is_bounded_and_nonzero() {
        let spec = MachineSpec::for_pose(CharacterPose::BenchPress);
        assert_eq!(spec.load_system, MachineLoadSystem::PlateLoaded);
        assert!((1..=16).contains(&spec.visual_capacity()));
        assert!(spec.visual_unit_kg() >= spec.load_step_kg);
    }

    #[test]
    fn chest_press_moves_only_when_force_is_applied() {
        let spec = MachineSpec::for_pose(CharacterPose::ChestPress);
        let mut loadout = MachineLoadout::from_spec(&spec);
        loadout.select_load(&spec, 20.0);
        loadout.confirm(&spec);
        let strength = VirtualCharacterStrength::default();
        let mut physics = MachinePhysicsState::new(&spec);
        let start = physics.progress;

        physics.step(&spec, &loadout, &strength, 0.0, 1.0 / 60.0);
        assert_eq!(physics.progress, start);

        for _ in 0..120 {
            physics.step(&spec, &loadout, &strength, 1.0, 1.0 / 60.0);
        }
        assert!(physics.progress > start);
        assert!(physics.applied_force_n > 0.0);
        assert!(!physics.over_capacity);
    }

    #[test]
    fn leg_press_detects_over_capacity_and_respects_joint_limit() {
        let spec = MachineSpec::for_pose(CharacterPose::LegPress);
        let mut loadout = MachineLoadout::from_spec(&spec);
        loadout.select_load(&spec, 260.0);
        loadout.confirm(&spec);
        let strength = VirtualCharacterStrength::default();
        let mut physics = MachinePhysicsState::new(&spec);
        let start = physics.progress;

        for _ in 0..120 {
            physics.step(&spec, &loadout, &strength, 1.0, 1.0 / 60.0);
        }
        assert!(physics.over_capacity);
        assert!(physics.progress <= start + 0.001);
        assert!(physics.progress >= spec.physics.joint_limits.x);
    }

    #[test]
    fn exercise_phases_follow_preparation_effort_and_return() {
        let spec = MachineSpec::for_pose(CharacterPose::ChestPress);
        let mut loadout = MachineLoadout::from_spec(&spec);
        loadout.select_load(&spec, 20.0);
        loadout.confirm(&spec);
        let strength = VirtualCharacterStrength::default();
        let mut physics = MachinePhysicsState::new(&spec);

        physics.step(&spec, &loadout, &strength, 0.0, 0.10);
        assert_eq!(physics.phase, MachineExercisePhase::Preparing);
        physics.step(&spec, &loadout, &strength, 0.0, 0.10);
        physics.step(&spec, &loadout, &strength, 0.0, 0.10);
        physics.step(&spec, &loadout, &strength, 0.0, 0.10);
        assert_eq!(physics.phase, MachineExercisePhase::Rest);

        for _ in 0..45 {
            physics.step(&spec, &loadout, &strength, 1.0, 1.0 / 60.0);
        }
        assert_eq!(physics.phase, MachineExercisePhase::Effort);
        assert!(physics.progress > spec.physics.joint_limits.x);

        physics.step(&spec, &loadout, &strength, 0.0, 1.0 / 60.0);
        assert_eq!(physics.phase, MachineExercisePhase::Return);
    }

    #[test]
    fn lighter_load_reaches_higher_speed_than_heavier_load() {
        let spec = MachineSpec::for_pose(CharacterPose::ChestPress);
        let strength = VirtualCharacterStrength::default();
        let mut light = MachineLoadout::from_spec(&spec);
        light.select_load(&spec, 10.0);
        light.confirm(&spec);
        let mut heavy = MachineLoadout::from_spec(&spec);
        heavy.select_load(&spec, 100.0);
        heavy.confirm(&spec);
        let mut light_physics = MachinePhysicsState::new(&spec);
        let mut heavy_physics = MachinePhysicsState::new(&spec);

        for _ in 0..45 {
            light_physics.step(&spec, &light, &strength, 1.0, 1.0 / 60.0);
            heavy_physics.step(&spec, &heavy, &strength, 1.0, 1.0 / 60.0);
        }
        assert!(light_physics.velocity >= heavy_physics.velocity);
    }
}

//! Personajes humanos 3D de estilo cartoon y sistema de animaciones realistas.
//!
//! El diseño visual toma como referencia directa `assets/reference/cartoon-gym-workout.jpg`
//! y `assets/reference/istockphoto-1487227894-612x612.jpg`:
//! - Proporciones cartoon expresivas (cabeza grande, ojos con iris/pupila/brillo,
//!   sonrisa, musculatura esculpida).
//! - Personaje masculino: piel cálida oscura, cabello con locs rizados, barba completa,
//!   camiseta sin mangas amarilla, pantalón corto verde menta y zapatillas teal/blanco.
//! - Personaje femenino: piel clara cálida con mejillas sonrosadas, cabello platino con
//!   coleta alta lateral y coletero rosa, top deportivo coral, leggings lavanda y
//!   zapatillas teal con cordones naranjas.
//! - Esqueleto riggeado de 22 huesos (`SkinnedMesh` + `AnimationTarget`) con mancuernas
//!   hexagonales acopladas a las manos durante ejercicios con peso libre.
//! - Clips de animación independientes y realistas para cada máquina y ejercicio del gimnasio.

use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use bevy::animation::prelude::AnimationTransitions;
use bevy::animation::{animate_targets, AnimationTarget, AnimationTargetId};
use bevy::prelude::*;
use bevy::render::mesh::skinning::{SkinnedMesh, SkinnedMeshInverseBindposes};
use bevy::render::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::render::render_asset::RenderAssetUsages;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::render::texture::ImageSampler;
use bevy::transform::TransformSystem;

use crate::game::gym::interaction::{
    MachineExercisePhase, MachineGripPoint, MachineInteraction, MachinePhysicsState,
};
use crate::game::{GameUiState, UiScreen};
use crate::game::player::Player;

// ---------------------------------------------------------------------------
// Indices del esqueleto. El orden debe coincidir con JOINT_NAMES,
// JOINT_PARENTS y con el orden en que se crean las entidades.
// ---------------------------------------------------------------------------
const J_ROOT: usize = 0;
const J_HIPS: usize = 1;
const J_SPINE: usize = 2;
const J_CHEST: usize = 3;
const J_NECK: usize = 4;
const J_HEAD: usize = 5;
const J_SHOULDER_L: usize = 6;
const J_UPPER_ARM_L: usize = 7;
const J_LOWER_ARM_L: usize = 8;
const J_HAND_L: usize = 9;
const J_SHOULDER_R: usize = 10;
const J_UPPER_ARM_R: usize = 11;
const J_LOWER_ARM_R: usize = 12;
const J_HAND_R: usize = 13;
const J_THIGH_L: usize = 14;
const J_SHIN_L: usize = 15;
const J_FOOT_L: usize = 16;
const J_TOE_L: usize = 17;
const J_THIGH_R: usize = 18;
const J_SHIN_R: usize = 19;
const J_FOOT_R: usize = 20;
const J_TOE_R: usize = 21;

/// Posiciones iniciales en el centro del gimnasio.
pub const MALE_START_POSITION: Vec3 = Vec3::new(-1.5, 0.0, 0.0);
pub const FEMALE_START_POSITION: Vec3 = Vec3::new(1.5, 0.0, 0.0);

const JOINT_NAMES: [&str; 22] = [
    "CharacterRoot",
    "Hips",
    "Spine",
    "Chest",
    "Neck",
    "Head",
    "ShoulderL",
    "UpperArmL",
    "LowerArmL",
    "HandL",
    "ShoulderR",
    "UpperArmR",
    "LowerArmR",
    "HandR",
    "ThighL",
    "ShinL",
    "FootL",
    "ToeL",
    "ThighR",
    "ShinR",
    "FootR",
    "ToeR",
];

const JOINT_PARENTS: [Option<usize>; 22] = [
    None,
    Some(0),
    Some(1),
    Some(2),
    Some(3),
    Some(4),
    Some(3),
    Some(6),
    Some(7),
    Some(8),
    Some(3),
    Some(10),
    Some(11),
    Some(12),
    Some(1),
    Some(14),
    Some(15),
    Some(16),
    Some(1),
    Some(18),
    Some(19),
    Some(20),
];

// ---------------------------------------------------------------------------
// Tipos publicos
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum CharacterGender {
    #[default]
    Male,
    Female,
}

impl CharacterGender {
    pub fn label(self) -> &'static str {
        match self {
            CharacterGender::Male => "Masculino",
            CharacterGender::Female => "Femenino",
        }
    }
}

/// Poses y ejercicios biomecánicos reales disponibles para los personajes.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum CharacterPose {
    Idle,
    Walk,
    Run,
    #[allow(dead_code)]
    Sit,
    #[allow(dead_code)]
    Grab,
    BenchPress,
    ChestPress,
    LatPulldown,
    SeatedRow,
    ShoulderPress,
    LateralRaise,
    BicepCurl,
    TricepPushdown,
    TreadmillRun,
    StationaryBike,
    LegPress,
    HackSquat,
    SmithSquat,
    LegExtension,
    HipAdduction,
    HamstringCurl,
    Elliptical,
    StairClimber,
    SquatRack,
    DumbbellSquat,
    DumbbellCurl,
    DumbbellPress,
}

const POSE_COUNT: usize = 27;

impl CharacterPose {
    fn index(self) -> usize {
        match self {
            CharacterPose::Idle => 0,
            CharacterPose::Walk => 1,
            CharacterPose::Run => 2,
            CharacterPose::Sit => 3,
            CharacterPose::Grab => 4,
            CharacterPose::BenchPress => 5,
            CharacterPose::ChestPress => 6,
            CharacterPose::LatPulldown => 7,
            CharacterPose::SeatedRow => 8,
            CharacterPose::ShoulderPress => 9,
            CharacterPose::LateralRaise => 10,
            CharacterPose::BicepCurl => 11,
            CharacterPose::TricepPushdown => 12,
            CharacterPose::TreadmillRun => 13,
            CharacterPose::StationaryBike => 14,
            CharacterPose::LegPress => 15,
            CharacterPose::HackSquat => 16,
            CharacterPose::SmithSquat => 17,
            CharacterPose::LegExtension => 18,
            CharacterPose::HipAdduction => 19,
            CharacterPose::HamstringCurl => 20,
            CharacterPose::Elliptical => 21,
            CharacterPose::StairClimber => 22,
            CharacterPose::SquatRack => 23,
            CharacterPose::DumbbellSquat => 24,
            CharacterPose::DumbbellCurl => 25,
            CharacterPose::DumbbellPress => 26,
        }
    }

    /// Indica si este ejercicio muestra mancuernas hexagonales en las manos.
    pub fn uses_hand_dumbbells(self) -> bool {
        matches!(
            self,
            CharacterPose::Grab
                | CharacterPose::DumbbellSquat
                | CharacterPose::DumbbellCurl
                | CharacterPose::DumbbellPress
        )
    }

    /// Duración de un ciclo completo de ejercicio (para sincronizar máquinas).
    #[allow(dead_code)]
    pub fn cycle_duration(self) -> f32 {
        match self {
            CharacterPose::BenchPress
            | CharacterPose::ChestPress
            | CharacterPose::LatPulldown
            | CharacterPose::SeatedRow
            | CharacterPose::ShoulderPress
            | CharacterPose::LateralRaise
            | CharacterPose::BicepCurl
            | CharacterPose::TricepPushdown
            | CharacterPose::LegPress
            | CharacterPose::HackSquat
            | CharacterPose::SmithSquat
            | CharacterPose::LegExtension
            | CharacterPose::HipAdduction
            | CharacterPose::HamstringCurl
            | CharacterPose::SquatRack
            | CharacterPose::DumbbellSquat
            | CharacterPose::DumbbellCurl
            | CharacterPose::DumbbellPress => 2.0,
            CharacterPose::StationaryBike | CharacterPose::Elliptical => 1.0,
            CharacterPose::StairClimber => 0.85,
            CharacterPose::TreadmillRun | CharacterPose::Run => 0.72,
            CharacterPose::Walk => 1.0,
            CharacterPose::Idle => 3.0,
            CharacterPose::Sit | CharacterPose::Grab => 1.6,
        }
    }
}

/// Seleccion actual de genero y pose forzada por el usuario o por una máquina.
#[derive(Resource)]
pub struct CharacterSelection {
    pub gender: CharacterGender,
    pub forced_pose: Option<CharacterPose>,
    pub gender_changed: bool,
}

impl Default for CharacterSelection {
    fn default() -> Self {
        Self {
            gender: CharacterGender::Male,
            forced_pose: None,
            gender_changed: false,
        }
    }
}

/// Estado de movimiento publicado por `player.rs` para el sistema de animacion.
#[derive(Component, Default)]
pub struct CharacterMotion {
    pub speed: f32,
    pub running: bool,
    pub moving: bool,
}

/// Marcador de la raiz del esqueleto (entidad con `AnimationPlayer`).
#[derive(Component)]
pub struct CharacterRig;

/// Entidades de los huesos del rig procedural, conservadas para resolver IK.
#[derive(Component, Clone)]
struct CharacterRigJoints {
    entities: Vec<Entity>,
}

/// Estado suavizado de la IK, respiración y contracción del personaje activo.
#[derive(Component, Default)]
struct CharacterIkState {
    weight: f32,
    left_target: Vec3,
    right_target: Vec3,
    left_rot: Quat,
    right_rot: Quat,
    breath_phase: f32,
    contraction: f32,
}

/// Raiz transformable de cada personaje. El que ademas tiene `Player` es el
/// personaje controlable; el otro permanece como personaje de referencia.
#[derive(Component)]
pub struct CharacterAvatar {
    pub gender: CharacterGender,
}

/// Marcador de cualquier malla/hueso que pertenece al personaje actual.
#[derive(Component)]
pub struct CharacterPart;

/// Mancuerna acoplada a una mano del personaje (se muestra según el ejercicio).
#[derive(Component)]
struct CharacterHandDumbbell {
    rig: Entity,
}

/// Estado del animador del personaje.
#[derive(Component)]
pub struct CharacterAnimator {
    pub pose: CharacterPose,
    pub changed: bool,
}

impl Default for CharacterAnimator {
    fn default() -> Self {
        Self {
            pose: CharacterPose::Idle,
            changed: true,
        }
    }
}

/// Texturas procedurales compartidas por todos los personajes.
#[derive(Resource)]
struct CharacterTextures {
    fabric: Handle<Image>,
    skin: Handle<Image>,
    rubber: Handle<Image>,
}

/// Grafo de animacion unico compartido por todos los personajes.
#[derive(Resource)]
struct CharacterAnimationAssets {
    graph: Handle<AnimationGraph>,
    nodes: [AnimationNodeIndex; POSE_COUNT],
}

/// Plugin de personajes. Se registra despues de `PlayerPlugin` para poder
/// colgar el esqueleto de la entidad `Player` ya existente.
pub struct CharacterPlugin;

impl Plugin for CharacterPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CharacterSelection>()
            .add_systems(Startup, init_character_assets)
            .add_systems(
                Startup,
                spawn_character_system
                    .after(init_character_assets)
                    .after(crate::game::player::spawn_player),
            )
            .add_systems(
                Update,
                (
                    character_input,
                    update_character_pose,
                    update_hand_dumbbells,
                    play_character_animation,
                    swap_character_system,
                )
                    .chain(),
            );
            app.add_systems(
                PostUpdate,
                apply_exercise_ik
                    .after(animate_targets)
                    .before(TransformSystem::TransformPropagate),
            );
    }
}

// ---------------------------------------------------------------------------
// Perfiles anatomicos y materiales (fieles a `cartoon-gym-workout.jpg`)
// ---------------------------------------------------------------------------

#[derive(Clone)]
struct CharacterProfile {
    hip_y: f32,
    spine_len: f32,
    chest_len: f32,
    neck_len: f32,
    head_offset: f32,
    shoulder_x: f32,
    shoulder_y: f32,
    arm_outset: f32,
    upper_arm_len: f32,
    forearm_len: f32,
    hip_width: f32,
    thigh_len: f32,
    shin_len: f32,
    foot_len: f32,
    waist_radius: (f32, f32),
    chest_radius: (f32, f32),
    pelvis_radius: (f32, f32),
    head_radius: (f32, f32, f32),
    upper_arm_radius: f32,
    forearm_radius: f32,
    thigh_radius: f32,
    calf_radius: f32,
    foot_radius: (f32, f32, f32),
    skin_color: Color,
    hair_color: Color,
    brow_color: Color,
    shirt_color: Color,
    shorts_color: Color,
    shoe_color: Color,
    lace_color: Color,
    accent_color: Color,
    iris_color: Color,
}

fn male_profile() -> CharacterProfile {
    // Proporciones Pixar/cartoon atléticas (cabeza grande expresiva, hombros anchos,
    // cintura estrecha, brazos y piernas musculosos). Suelas exactamente en y = 0.0.
    let thigh_len = 0.35;
    let shin_len = 0.35;
    let hip_y = 0.05 + thigh_len + shin_len + 0.055; // 0.805m
    CharacterProfile {
        hip_y,
        spine_len: 0.18,
        chest_len: 0.25,
        neck_len: 0.08,
        head_offset: 0.215,
        shoulder_x: 0.20,
        shoulder_y: 0.04,
        arm_outset: 0.085,
        upper_arm_len: 0.27,
        forearm_len: 0.24,
        hip_width: 0.105,
        thigh_len,
        shin_len,
        foot_len: 0.145,
        waist_radius: (0.155, 0.115),
        chest_radius: (0.235, 0.155),
        pelvis_radius: (0.184, 0.138),
        head_radius: (0.205, 0.228, 0.210),
        upper_arm_radius: 0.078,
        forearm_radius: 0.058,
        thigh_radius: 0.104,
        calf_radius: 0.074,
        foot_radius: (0.082, 0.046, 0.148),
        // Referencia `Personajes.jpg` (izquierda):
        skin_color: Color::srgb(0.47, 0.27, 0.18),
        hair_color: Color::srgb(0.08, 0.07, 0.08),
        brow_color: Color::srgb(0.08, 0.07, 0.08),
        shirt_color: Color::srgb(0.97, 0.67, 0.14),
        shorts_color: Color::srgb(0.29, 0.68, 0.57),
        shoe_color: Color::srgb(0.32, 0.72, 0.72),
        lace_color: Color::srgb(0.97, 0.97, 0.97),
        accent_color: Color::srgb(0.97, 0.67, 0.14),
        iris_color: Color::srgb(0.28, 0.14, 0.07),
    }
}

fn female_profile() -> CharacterProfile {
    let thigh_len = 0.33;
    let shin_len = 0.33;
    let hip_y = 0.05 + thigh_len + shin_len + 0.050; // 0.760m
    CharacterProfile {
        hip_y,
        spine_len: 0.16,
        chest_len: 0.21,
        neck_len: 0.075,
        head_offset: 0.195,
        shoulder_x: 0.145,
        shoulder_y: 0.03,
        arm_outset: 0.065,
        upper_arm_len: 0.24,
        forearm_len: 0.22,
        hip_width: 0.092,
        thigh_len,
        shin_len,
        foot_len: 0.125,
        waist_radius: (0.120, 0.095),
        chest_radius: (0.165, 0.120),
        pelvis_radius: (0.176, 0.132),
        head_radius: (0.190, 0.208, 0.196),
        upper_arm_radius: 0.052,
        forearm_radius: 0.042,
        thigh_radius: 0.092,
        calf_radius: 0.062,
        foot_radius: (0.070, 0.042, 0.128),
        // Referencia `Personajes.jpg` (derecha):
        skin_color: Color::srgb(0.94, 0.72, 0.61),
        hair_color: Color::srgb(0.95, 0.91, 0.96),
        brow_color: Color::srgb(0.45, 0.31, 0.25),
        shirt_color: Color::srgb(0.96, 0.34, 0.45),
        shorts_color: Color::srgb(0.60, 0.43, 0.91),
        shoe_color: Color::srgb(0.32, 0.72, 0.70),
        lace_color: Color::srgb(0.96, 0.59, 0.16),
        accent_color: Color::srgb(0.97, 0.36, 0.52),
        iris_color: Color::srgb(0.35, 0.18, 0.09),
    }
}

fn profile_for(gender: CharacterGender) -> CharacterProfile {
    match gender {
        CharacterGender::Male => male_profile(),
        CharacterGender::Female => female_profile(),
    }
}

struct CharacterMaterialSet {
    skin: Handle<StandardMaterial>,
    hair: Handle<StandardMaterial>,
    brow: Handle<StandardMaterial>,
    shirt: Handle<StandardMaterial>,
    shorts: Handle<StandardMaterial>,
    shoe: Handle<StandardMaterial>,
    sole: Handle<StandardMaterial>,
    lace: Handle<StandardMaterial>,
    eye_white: Handle<StandardMaterial>,
    iris: Handle<StandardMaterial>,
    eye_dark: Handle<StandardMaterial>,
    catchlight: Handle<StandardMaterial>,
    lip: Handle<StandardMaterial>,
    blush: Handle<StandardMaterial>,
    accent: Handle<StandardMaterial>,
    dumbbell_head: Handle<StandardMaterial>,
    dumbbell_bar: Handle<StandardMaterial>,
    dumbbell_collar: Handle<StandardMaterial>,
}

fn create_material_set(
    materials: &mut ResMut<Assets<StandardMaterial>>,
    profile: &CharacterProfile,
    textures: &CharacterTextures,
) -> CharacterMaterialSet {
    CharacterMaterialSet {
        skin: make_material(materials, profile.skin_color, &textures.skin, 0.58, 0.0),
        hair: make_material(materials, profile.hair_color, &textures.fabric, 0.48, 0.0),
        brow: make_material(materials, profile.brow_color, &textures.fabric, 0.55, 0.0),
        shirt: make_material(materials, profile.shirt_color, &textures.fabric, 0.70, 0.0),
        shorts: make_material(materials, profile.shorts_color, &textures.fabric, 0.72, 0.0),
        shoe: make_material(materials, profile.shoe_color, &textures.rubber, 0.52, 0.0),
        sole: make_material(
            materials,
            Color::srgb(0.96, 0.96, 0.96),
            &textures.rubber,
            0.78,
            0.0,
        ),
        lace: make_material(materials, profile.lace_color, &textures.fabric, 0.65, 0.0),
        eye_white: make_material(
            materials,
            Color::srgb(0.98, 0.98, 0.97),
            &textures.skin,
            0.20,
            0.0,
        ),
        iris: make_material(materials, profile.iris_color, &textures.skin, 0.16, 0.0),
        eye_dark: make_material(
            materials,
            Color::srgb(0.03, 0.03, 0.04),
            &textures.skin,
            0.12,
            0.0,
        ),
        catchlight: materials.add(StandardMaterial {
            base_color: Color::WHITE,
            emissive: LinearRgba::rgb(0.8, 0.8, 0.8),
            perceptual_roughness: 0.05,
            cull_mode: None,
            ..default()
        }),
        lip: make_material(
            materials,
            Color::srgb(0.90, 0.54, 0.50),
            &textures.skin,
            0.45,
            0.0,
        ),
        blush: make_material(
            materials,
            Color::srgb(0.95, 0.56, 0.54),
            &textures.skin,
            0.72,
            0.0,
        ),
        accent: make_material(materials, profile.accent_color, &textures.fabric, 0.56, 0.02),
        dumbbell_head: make_material(
            materials,
            Color::srgb(0.22, 0.23, 0.26),
            &textures.rubber,
            0.55,
            0.12,
        ),
        dumbbell_bar: make_material(
            materials,
            Color::srgb(0.78, 0.82, 0.86),
            &textures.skin,
            0.22,
            0.85,
        ),
        dumbbell_collar: make_material(
            materials,
            Color::srgb(0.98, 0.72, 0.12),
            &textures.rubber,
            0.42,
            0.10,
        ),
    }
}

fn make_material(
    materials: &mut ResMut<Assets<StandardMaterial>>,
    color: Color,
    texture: &Handle<Image>,
    roughness: f32,
    metallic: f32,
) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color: color,
        base_color_texture: Some(texture.clone()),
        perceptual_roughness: roughness,
        metallic,
        // Desactivar culling evita huecos visibles en articulaciones muy dobladas.
        cull_mode: None,
        ..default()
    })
}

// ---------------------------------------------------------------------------
// Texturas procedurales
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
enum TextureKind {
    Fabric,
    Skin,
    Rubber,
}

fn init_character_assets(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut clips: ResMut<Assets<AnimationClip>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    let textures = CharacterTextures {
        fabric: make_texture(&mut images, 64, TextureKind::Fabric),
        skin: make_texture(&mut images, 64, TextureKind::Skin),
        rubber: make_texture(&mut images, 64, TextureKind::Rubber),
    };

    let animation = create_animation_assets(&mut clips, &mut graphs);

    commands.insert_resource(textures);
    commands.insert_resource(animation);
}

fn make_texture(images: &mut ResMut<Assets<Image>>, size: u32, kind: TextureKind) -> Handle<Image> {
    let mut data = vec![0u8; (size * size * 4) as usize];
    for y in 0..size {
        for x in 0..size {
            let noise = (hash_noise(x, y) % 6) as i32 - 3;
            let value = match kind {
                TextureKind::Fabric => 242 + noise,
                TextureKind::Skin => 248 + noise / 2,
                TextureKind::Rubber => 222 + noise,
            };
            let index = ((y * size + x) * 4) as usize;
            let byte = value.clamp(0, 255) as u8;
            data[index] = byte;
            data[index + 1] = byte;
            data[index + 2] = byte;
            data[index + 3] = 255;
        }
    }

    let mut image = Image::new_fill(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &[255, 255, 255, 255],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.data = data;
    image.sampler = ImageSampler::linear();
    images.add(image)
}

fn hash_noise(x: u32, y: u32) -> u32 {
    let mut n = x
        .wrapping_mul(3_747_613_93)
        .wrapping_add(y.wrapping_mul(668_265_263));
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    n ^ (n >> 16)
}

// ---------------------------------------------------------------------------
// Esqueleto
// ---------------------------------------------------------------------------

struct JointDef {
    name: &'static str,
    parent: Option<usize>,
    translation: Vec3,
}

fn build_joints(profile: &CharacterProfile) -> Vec<JointDef> {
    let mut joints = Vec::with_capacity(JOINT_NAMES.len());
    let mut push = |name: &'static str, parent: Option<usize>, translation: Vec3| {
        joints.push(JointDef {
            name,
            parent,
            translation,
        });
    };

    push("CharacterRoot", None, Vec3::ZERO);
    push("Hips", Some(J_ROOT), Vec3::new(0.0, profile.hip_y, 0.0));
    push("Spine", Some(J_HIPS), Vec3::new(0.0, profile.spine_len, 0.0));
    push("Chest", Some(J_SPINE), Vec3::new(0.0, profile.chest_len, 0.0));
    push("Neck", Some(J_CHEST), Vec3::new(0.0, profile.neck_len, 0.0));
    push("Head", Some(J_NECK), Vec3::new(0.0, profile.head_offset, 0.0));

    push(
        "ShoulderL",
        Some(J_CHEST),
        Vec3::new(profile.shoulder_x, profile.shoulder_y, 0.0),
    );
    push(
        "UpperArmL",
        Some(J_SHOULDER_L),
        Vec3::new(profile.arm_outset, -0.02, 0.0),
    );
    push(
        "LowerArmL",
        Some(J_UPPER_ARM_L),
        Vec3::new(0.015, -profile.upper_arm_len, 0.0),
    );
    push(
        "HandL",
        Some(J_LOWER_ARM_L),
        Vec3::new(0.0, -profile.forearm_len, 0.0),
    );

    push(
        "ShoulderR",
        Some(J_CHEST),
        Vec3::new(-profile.shoulder_x, profile.shoulder_y, 0.0),
    );
    push(
        "UpperArmR",
        Some(J_SHOULDER_R),
        Vec3::new(-profile.arm_outset, -0.02, 0.0),
    );
    push(
        "LowerArmR",
        Some(J_UPPER_ARM_R),
        Vec3::new(-0.015, -profile.upper_arm_len, 0.0),
    );
    push(
        "HandR",
        Some(J_LOWER_ARM_R),
        Vec3::new(0.0, -profile.forearm_len, 0.0),
    );

    push(
        "ThighL",
        Some(J_HIPS),
        Vec3::new(profile.hip_width, -0.05, 0.0),
    );
    push(
        "ShinL",
        Some(J_THIGH_L),
        Vec3::new(0.0, -profile.thigh_len, 0.0),
    );
    push(
        "FootL",
        Some(J_SHIN_L),
        Vec3::new(0.0, -profile.shin_len, 0.02),
    );
    push(
        "ToeL",
        Some(J_FOOT_L),
        Vec3::new(0.0, -0.02, profile.foot_len * 0.6),
    );

    push(
        "ThighR",
        Some(J_HIPS),
        Vec3::new(-profile.hip_width, -0.05, 0.0),
    );
    push(
        "ShinR",
        Some(J_THIGH_R),
        Vec3::new(0.0, -profile.thigh_len, 0.0),
    );
    push(
        "FootR",
        Some(J_SHIN_R),
        Vec3::new(0.0, -profile.shin_len, 0.02),
    );
    push(
        "ToeR",
        Some(J_FOOT_R),
        Vec3::new(0.0, -0.02, profile.foot_len * 0.6),
    );

    joints
}

fn compute_bind_positions(joints: &[JointDef]) -> Vec<Vec3> {
    let mut positions = vec![Vec3::ZERO; joints.len()];
    for (index, joint) in joints.iter().enumerate() {
        positions[index] = match joint.parent {
            Some(parent) => positions[parent] + joint.translation,
            None => joint.translation,
        };
    }
    positions
}

fn joint_target_ids() -> Vec<AnimationTargetId> {
    let names: Vec<Name> = JOINT_NAMES.iter().map(|name| Name::new(*name)).collect();
    (0..JOINT_NAMES.len())
        .map(|index| {
            let mut path = Vec::new();
            let mut current = Some(index);
            while let Some(joint) = current {
                path.push(names[joint].clone());
                current = JOINT_PARENTS[joint];
            }
            path.reverse();
            AnimationTargetId::from_names(path.iter())
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Generacion de mallas skinneadas y estilizadas
// ---------------------------------------------------------------------------

struct CharacterMeshPart {
    name: String,
    mesh: Mesh,
    material: Handle<StandardMaterial>,
}

fn smoothstep(edge0: f32, edge1: f32, value: f32) -> f32 {
    let t = ((value - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Malla tubular con seccion eliptica variable y pesos suaves entre dos huesos.
fn oval_tube_mesh(
    start: Vec3,
    end: Vec3,
    radius_start: (f32, f32),
    radius_end: (f32, f32),
    bulge: (f32, f32),
    joint_start: usize,
    joint_end: usize,
    rings: usize,
    sides: usize,
) -> Mesh {
    let direction = (end - start).normalize();
    let helper = if direction.abs().dot(Vec3::Y) > 0.9 {
        Vec3::Z
    } else {
        Vec3::Y
    };
    let right = helper.cross(direction).normalize();
    let forward = direction.cross(right).normalize();

    let mut positions = Vec::with_capacity((rings + 1) * sides + 2);
    let mut normals = Vec::with_capacity(positions.capacity());
    let mut uvs = Vec::with_capacity(positions.capacity());
    let mut joints = Vec::with_capacity(positions.capacity());
    let mut weights = Vec::with_capacity(positions.capacity());
    let mut indices = Vec::with_capacity(rings * sides * 6 + sides * 6);

    for ring in 0..=rings {
        let t = ring as f32 / rings as f32;
        let center = start.lerp(end, t);
        let bell = (PI * t).sin();
        let rx = (radius_start.0 * (1.0 - t) + radius_end.0 * t + bulge.0 * bell).max(0.005);
        let rz = (radius_start.1 * (1.0 - t) + radius_end.1 * t + bulge.1 * bell).max(0.005);
        let blend = smoothstep(0.22, 0.85, t);
        for side in 0..sides {
            let theta = TAU * side as f32 / sides as f32;
            let cos = theta.cos();
            let sin = theta.sin();
            let offset = right * (cos * rx) + forward * (sin * rz);
            let normal = (right * (cos / rx) + forward * (sin / rz)).normalize();
            positions.push((center + offset).to_array());
            normals.push(normal.to_array());
            uvs.push([side as f32 / sides as f32, t]);
            joints.push([joint_start as u16, joint_end as u16, 0, 0]);
            weights.push([1.0 - blend, blend, 0.0, 0.0]);
        }
    }

    for ring in 0..rings {
        for side in 0..sides {
            let a = (ring * sides + side) as u16;
            let b = (ring * sides + (side + 1) % sides) as u16;
            let c = ((ring + 1) * sides + side) as u16;
            let d = ((ring + 1) * sides + (side + 1) % sides) as u16;
            indices.extend([a, b, c, b, d, c]);
        }
    }

    let bottom_center = positions.len() as u16;
    positions.push(start.to_array());
    normals.push((-direction).to_array());
    uvs.push([0.5, 0.0]);
    joints.push([joint_start as u16, 0, 0, 0]);
    weights.push([1.0, 0.0, 0.0, 0.0]);
    for side in 0..sides {
        indices.extend([bottom_center, ((side + 1) % sides) as u16, side as u16]);
    }

    let top_center = positions.len() as u16;
    positions.push(end.to_array());
    normals.push(direction.to_array());
    uvs.push([0.5, 1.0]);
    joints.push([joint_end as u16, 0, 0, 0]);
    weights.push([1.0, 0.0, 0.0, 0.0]);
    let top_ring = rings * sides;
    for side in 0..sides {
        indices.extend([
            top_center,
            (top_ring + side) as u16,
            (top_ring + (side + 1) % sides) as u16,
        ]);
    }

    finish_mesh(positions, normals, uvs, joints, weights, indices)
}

fn tube_mesh(
    start: Vec3,
    end: Vec3,
    radius_start: f32,
    radius_end: f32,
    bulge: f32,
    joint_start: usize,
    joint_end: usize,
    rings: usize,
    sides: usize,
) -> Mesh {
    oval_tube_mesh(
        start,
        end,
        (radius_start, radius_start),
        (radius_end, radius_end),
        (bulge, bulge),
        joint_start,
        joint_end,
        rings,
        sides,
    )
}

/// Elipsoide skinneado de un solo hueso (cabeza, ojos, nariz, cabello, barba, manos, pies).
fn ellipsoid_mesh(
    center: Vec3,
    radii: Vec3,
    joint: usize,
    rings: usize,
    sides: usize,
    jaw_taper: f32,
) -> Mesh {
    ellipsoid_rotated_mesh(
        center,
        radii,
        Quat::IDENTITY,
        joint,
        rings,
        sides,
        jaw_taper,
    )
}

fn ellipsoid_rotated_mesh(
    center: Vec3,
    radii: Vec3,
    rotation: Quat,
    joint: usize,
    rings: usize,
    sides: usize,
    jaw_taper: f32,
) -> Mesh {
    let mut positions = Vec::with_capacity((rings + 1) * sides);
    let mut normals = Vec::with_capacity(positions.capacity());
    let mut uvs = Vec::with_capacity(positions.capacity());
    let mut joints = Vec::with_capacity(positions.capacity());
    let mut weights = Vec::with_capacity(positions.capacity());
    let mut indices = Vec::with_capacity(rings * sides * 6);

    for ring in 0..=rings {
        let phi = PI * ring as f32 / rings as f32;
        let y = phi.cos() * radii.y;
        let horizontal = phi.sin();
        let jaw = 1.0 - jaw_taper * ((-y / radii.y).max(0.0));
        for side in 0..sides {
            let theta = TAU * side as f32 / sides as f32;
            let x = theta.cos() * radii.x * horizontal * jaw;
            let z = theta.sin() * radii.z * horizontal * jaw;
            let local_point = Vec3::new(x, y, z);
            let world_point = center + rotation * local_point;
            positions.push(world_point.to_array());
            let local_normal = Vec3::new(
                x / (radii.x * radii.x),
                y / (radii.y * radii.y),
                z / (radii.z * radii.z),
            )
            .normalize_or_zero();
            let normal = (rotation * local_normal).normalize_or_zero();
            normals.push(normal.to_array());
            uvs.push([side as f32 / sides as f32, ring as f32 / rings as f32]);
            joints.push([joint as u16, 0, 0, 0]);
            weights.push([1.0, 0.0, 0.0, 0.0]);
        }
    }

    for ring in 0..rings {
        for side in 0..sides {
            let a = (ring * sides + side) as u16;
            let b = (ring * sides + (side + 1) % sides) as u16;
            let c = ((ring + 1) * sides + side) as u16;
            let d = ((ring + 1) * sides + (side + 1) % sides) as u16;
            indices.extend([a, b, c, b, d, c]);
        }
    }

    finish_mesh(positions, normals, uvs, joints, weights, indices)
}

fn finish_mesh(
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    joints: Vec<[u16; 4]>,
    weights: Vec<[f32; 4]>,
    indices: Vec<u16>,
) -> Mesh {
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_JOINT_INDEX, VertexAttributeValues::Uint16x4(joints))
        .with_inserted_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, VertexAttributeValues::Float32x4(weights))
        .with_inserted_indices(Indices::U16(indices))
}

fn lerp_point(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    a.lerp(b, t)
}

/// Construye una malla de mancuerna hexagonal (para manos del personaje).
fn hex_prism_mesh(radius: f32, length: f32) -> Mesh {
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

fn build_character_meshes(
    profile: &CharacterProfile,
    bind_positions: &[Vec3],
    gender: CharacterGender,
    mats: &CharacterMaterialSet,
) -> Vec<CharacterMeshPart> {
    let mut parts = Vec::new();
    let mut part = |name: &str, mesh: Mesh, material: Handle<StandardMaterial>| {
        parts.push(CharacterMeshPart {
            name: name.to_string(),
            mesh,
            material,
        });
    };

    let p = |index: usize| bind_positions[index];
    let hips = p(J_HIPS);
    let spine = p(J_SPINE);
    let chest = p(J_CHEST);
    let neck = p(J_NECK);
    let head = p(J_HEAD);

    // -----------------------------------------------------------------------
    // Torso y vestimenta segun referencia `cartoon-gym-workout.jpg`
    // -----------------------------------------------------------------------
    match gender {
        CharacterGender::Male => {
            // Camiseta sin mangas amarilla (tirantes + espalda/pecho) sobre cuerpo musculoso.
            part(
                "TankWaist",
                oval_tube_mesh(
                    hips + Vec3::new(0.0, 0.01, 0.0),
                    spine,
                    profile.waist_radius,
                    (profile.waist_radius.0 * 1.12, profile.waist_radius.1 * 1.08),
                    (0.012, 0.014),
                    J_HIPS,
                    J_SPINE,
                    10,
                    20,
                ),
                mats.shirt.clone(),
            );
            part(
                "TankChest",
                oval_tube_mesh(
                    spine,
                    chest + Vec3::new(0.0, -0.02, 0.0),
                    (profile.waist_radius.0 * 1.12, profile.waist_radius.1 * 1.08),
                    (profile.chest_radius.0 * 0.90, profile.chest_radius.1 * 0.95),
                    (0.024, 0.026),
                    J_SPINE,
                    J_CHEST,
                    12,
                    20,
                ),
                mats.shirt.clone(),
            );
            // Parte superior del pecho descubierta (cuello en U de la camiseta sin mangas).
            part(
                "UpperChestSkin",
                oval_tube_mesh(
                    chest + Vec3::new(0.0, -0.05, 0.0),
                    chest + Vec3::new(0.0, 0.06, 0.0),
                    (profile.chest_radius.0 * 0.85, profile.chest_radius.1 * 0.88),
                    (profile.chest_radius.0 * 0.62, profile.chest_radius.1 * 0.68),
                    (0.01, 0.01),
                    J_CHEST,
                    J_CHEST,
                    6,
                    18,
                ),
                mats.skin.clone(),
            );
            // Tirantes planos integrados de la camiseta amarilla sobre clavículas.
            for (side, sign) in [("L", 1.0_f32), ("R", -1.0)] {
                part(
                    &format!("TankStrap{side}"),
                    oval_tube_mesh(
                        chest + Vec3::new(sign * profile.chest_radius.0 * 0.54, -0.04, 0.015),
                        chest + Vec3::new(sign * profile.chest_radius.0 * 0.56, 0.042, -0.005),
                        (0.036, 0.085),
                        (0.030, 0.072),
                        (0.0, 0.0),
                        J_CHEST,
                        J_CHEST,
                        4,
                        12,
                    ),
                    mats.shirt.clone(),
                );
            }
        }
        CharacterGender::Female => {
            // Cintura/abdomen descubierto entre leggings lavanda y top deportivo coral.
            part(
                "MidriffSkin",
                oval_tube_mesh(
                    hips + Vec3::new(0.0, 0.03, 0.0),
                    spine + Vec3::new(0.0, 0.06, 0.0),
                    (profile.waist_radius.0 * 0.96, profile.waist_radius.1 * 0.96),
                    (profile.waist_radius.0 * 1.03, profile.waist_radius.1 * 1.00),
                    (0.005, 0.008),
                    J_HIPS,
                    J_SPINE,
                    10,
                    20,
                ),
                mats.skin.clone(),
            );
            // Top deportivo coral-rosa.
            part(
                "SportsBra",
                oval_tube_mesh(
                    spine + Vec3::new(0.0, 0.04, 0.0),
                    chest + Vec3::new(0.0, -0.01, 0.0),
                    (profile.waist_radius.0 * 1.06, profile.waist_radius.1 * 1.04),
                    (profile.chest_radius.0 * 0.96, profile.chest_radius.1 * 1.05),
                    (0.016, 0.024),
                    J_SPINE,
                    J_CHEST,
                    10,
                    20,
                ),
                mats.shirt.clone(),
            );
            // Cuello y parte superior del pecho descubiertos.
            part(
                "UpperChestSkin",
                oval_tube_mesh(
                    chest + Vec3::new(0.0, -0.03, 0.0),
                    chest + Vec3::new(0.0, 0.05, 0.0),
                    (profile.chest_radius.0 * 0.72, profile.chest_radius.1 * 0.78),
                    (profile.chest_radius.0 * 0.45, profile.chest_radius.1 * 0.50),
                    (0.0, 0.0),
                    J_CHEST,
                    J_CHEST,
                    5,
                    16,
                ),
                mats.skin.clone(),
            );
            // Tirantes finos del top deportivo coral.
            for (side, sign) in [("L", 1.0_f32), ("R", -1.0)] {
                part(
                    &format!("BraStrap{side}"),
                    oval_tube_mesh(
                        chest + Vec3::new(sign * profile.chest_radius.0 * 0.50, -0.02, 0.02),
                        chest + Vec3::new(sign * profile.chest_radius.0 * 0.54, 0.055, -0.01),
                        (0.022, 0.072),
                        (0.020, 0.068),
                        (0.002, 0.004),
                        J_CHEST,
                        J_CHEST,
                        5,
                        10,
                    ),
                    mats.shirt.clone(),
                );
            }
        }
    }

    // Pretina y pelvis (pantalón corto menta en hombre, leggings lavanda en mujer).
    part(
        "WaistBand",
        oval_tube_mesh(
            hips + Vec3::new(0.0, 0.01, 0.0),
            hips + Vec3::new(0.0, 0.07, 0.0),
            (profile.pelvis_radius.0 * 0.96, profile.pelvis_radius.1 * 0.98),
            (profile.waist_radius.0 * 1.05, profile.waist_radius.1 * 1.05),
            (0.004, 0.004),
            J_HIPS,
            J_HIPS,
            4,
            20,
        ),
        mats.shorts.clone(),
    );
    part(
        "ShortsPelvis",
        oval_tube_mesh(
            hips + Vec3::new(0.0, -0.12, 0.0),
            hips + Vec3::new(0.0, 0.04, 0.0),
            profile.pelvis_radius,
            (profile.pelvis_radius.0 * 0.98, profile.pelvis_radius.1 * 0.98),
            (0.014, 0.016),
            J_HIPS,
            J_HIPS,
            8,
            20,
        ),
        mats.shorts.clone(),
    );

    // Cuello estilizado.
    part(
        "Neck",
        tube_mesh(
            chest + Vec3::new(0.0, 0.02, 0.0),
            neck + Vec3::new(0.0, 0.04, 0.0),
            if gender == CharacterGender::Male { 0.066 } else { 0.048 },
            if gender == CharacterGender::Male { 0.058 } else { 0.044 },
            0.0,
            J_CHEST,
            J_NECK,
            6,
            16,
        ),
        mats.skin.clone(),
    );

    // -----------------------------------------------------------------------
    // Brazos musculosos descubiertos (deltoides, bíceps, antebrazo, mano con pulgar)
    // -----------------------------------------------------------------------
    for (shoulder, upper, lower, hand, suffix, sign) in [
        (J_SHOULDER_L, J_UPPER_ARM_L, J_LOWER_ARM_L, J_HAND_L, "L", 1.0_f32),
        (J_SHOULDER_R, J_UPPER_ARM_R, J_LOWER_ARM_R, J_HAND_R, "R", -1.0),
    ] {
        let shoulder_pos = p(shoulder);
        let upper_pos = p(upper);
        let lower_pos = p(lower);
        let hand_pos = p(hand);

        // Deltoide descubierto (piel).
        part(
            &format!("Deltoid{suffix}"),
            ellipsoid_mesh(
                shoulder_pos.lerp(upper_pos, 0.45),
                Vec3::new(
                    profile.upper_arm_radius * 1.28,
                    profile.upper_arm_radius * 1.18,
                    profile.upper_arm_radius * 1.16,
                ),
                upper,
                12,
                16,
                0.0,
            ),
            mats.skin.clone(),
        );
        // Puente clavícula-hombro para evitar huecos al levantar brazos.
        part(
            &format!("ShoulderBridge{suffix}"),
            ellipsoid_mesh(
                shoulder_pos,
                Vec3::new(
                    profile.upper_arm_radius * 1.05,
                    profile.upper_arm_radius * 0.95,
                    profile.upper_arm_radius * 0.98,
                ),
                shoulder,
                10,
                14,
                0.0,
            ),
            mats.skin.clone(),
        );
        // Brazo superior con curva de bíceps.
        part(
            &format!("UpperArm{suffix}"),
            tube_mesh(
                upper_pos,
                lower_pos,
                profile.upper_arm_radius,
                profile.upper_arm_radius * 0.80,
                profile.upper_arm_radius * 0.30,
                upper,
                lower,
                12,
                16,
            ),
            mats.skin.clone(),
        );
        // Codo suave.
        part(
            &format!("Elbow{suffix}"),
            ellipsoid_mesh(
                lower_pos,
                Vec3::splat(profile.forearm_radius * 1.04),
                lower,
                10,
                14,
                0.0,
            ),
            mats.skin.clone(),
        );
        // Antebrazo musculoso.
        part(
            &format!("Forearm{suffix}"),
            tube_mesh(
                lower_pos,
                hand_pos,
                profile.forearm_radius * 1.05,
                profile.forearm_radius * 0.68,
                profile.forearm_radius * 0.22,
                lower,
                hand,
                12,
                16,
            ),
            mats.skin.clone(),
        );
        // Mano redondeada + pulgar estilizado.
        part(
            &format!("Hand{suffix}"),
            ellipsoid_mesh(
                hand_pos + Vec3::new(0.0, -0.036, 0.008),
                Vec3::new(profile.forearm_radius * 0.88, 0.056, 0.044),
                hand,
                10,
                14,
                0.0,
            ),
            mats.skin.clone(),
        );
        part(
            &format!("Thumb{suffix}"),
            ellipsoid_rotated_mesh(
                hand_pos + Vec3::new(-sign * profile.forearm_radius * 0.58, -0.022, 0.034),
                Vec3::new(0.017, 0.030, 0.017),
                Quat::from_rotation_x(-0.45),
                hand,
                8,
                10,
                0.0,
            ),
            mats.skin.clone(),
        );
    }

    // -----------------------------------------------------------------------
    // Piernas, leggings/shorts y zapatillas deportivas con suela y cordones
    // -----------------------------------------------------------------------
    for (thigh, shin, foot, toe, suffix) in [
        (J_THIGH_L, J_SHIN_L, J_FOOT_L, J_TOE_L, "L"),
        (J_THIGH_R, J_SHIN_R, J_FOOT_R, J_TOE_R, "R"),
    ] {
        let thigh_pos = p(thigh);
        let shin_pos = p(shin);
        let foot_pos = p(foot);

        match gender {
            CharacterGender::Male => {
                // Shorts hasta mitad del muslo (empieza bajo la pelvis para no sobresalir al sentarse/acostarse).
                part(
                    &format!("HipCap{suffix}"),
                    ellipsoid_mesh(
                        thigh_pos,
                        Vec3::splat(profile.thigh_radius * 1.02),
                        thigh,
                        8,
                        12,
                        0.0,
                    ),
                    mats.shorts.clone(),
                );
                part(
                    &format!("ShortsLeg{suffix}"),
                    tube_mesh(
                        lerp_point(thigh_pos, shin_pos, 0.04),
                        lerp_point(thigh_pos, shin_pos, 0.54),
                        profile.thigh_radius * 1.02,
                        profile.thigh_radius * 0.96,
                        0.010,
                        thigh,
                        shin,
                        8,
                        16,
                    ),
                    mats.shorts.clone(),
                );
                part(
                    &format!("Thigh{suffix}"),
                    tube_mesh(
                        lerp_point(thigh_pos, shin_pos, 0.42),
                        shin_pos,
                        profile.thigh_radius * 0.95,
                        profile.thigh_radius * 0.72,
                        profile.thigh_radius * 0.16,
                        thigh,
                        shin,
                        10,
                        16,
                    ),
                    mats.skin.clone(),
                );
                part(
                    &format!("Knee{suffix}"),
                    ellipsoid_mesh(
                        shin_pos,
                        Vec3::splat(profile.calf_radius * 1.06),
                        shin,
                        10,
                        14,
                        0.0,
                    ),
                    mats.skin.clone(),
                );
                part(
                    &format!("Calf{suffix}"),
                    tube_mesh(
                        shin_pos,
                        foot_pos,
                        profile.calf_radius,
                        profile.calf_radius * 0.62,
                        profile.calf_radius * 0.28,
                        shin,
                        foot,
                        12,
                        16,
                    ),
                    mats.skin.clone(),
                );
            }
            CharacterGender::Female => {
                part(
                    &format!("HipCap{suffix}"),
                    ellipsoid_mesh(
                        thigh_pos,
                        Vec3::splat(profile.thigh_radius * 0.98),
                        thigh,
                        8,
                        12,
                        0.0,
                    ),
                    mats.shorts.clone(),
                );
                // Leggings lavanda completos hasta 72% de la pantorrilla + tobillo descubierto.
                part(
                    &format!("ThighLegging{suffix}"),
                    tube_mesh(
                        lerp_point(thigh_pos, shin_pos, 0.04),
                        shin_pos,
                        profile.thigh_radius * 0.98,
                        profile.thigh_radius * 0.72,
                        0.016,
                        thigh,
                        shin,
                        12,
                        16,
                    ),
                    mats.shorts.clone(),
                );
                part(
                    &format!("KneeLegging{suffix}"),
                    ellipsoid_mesh(
                        shin_pos,
                        Vec3::splat(profile.calf_radius * 1.05),
                        shin,
                        10,
                        14,
                        0.0,
                    ),
                    mats.shorts.clone(),
                );
                let calf_cut = lerp_point(shin_pos, foot_pos, 0.72);
                part(
                    &format!("CalfLegging{suffix}"),
                    tube_mesh(
                        shin_pos,
                        calf_cut,
                        profile.calf_radius * 1.02,
                        profile.calf_radius * 0.76,
                        profile.calf_radius * 0.24,
                        shin,
                        foot,
                        10,
                        16,
                    ),
                    mats.shorts.clone(),
                );
                part(
                    &format!("AnkleSkin{suffix}"),
                    tube_mesh(
                        calf_cut,
                        foot_pos,
                        profile.calf_radius * 0.72,
                        profile.calf_radius * 0.60,
                        0.0,
                        shin,
                        foot,
                        5,
                        14,
                    ),
                    mats.skin.clone(),
                );
            }
        }

        // Calcetín blanco deportivo.
        part(
            &format!("Sock{suffix}"),
            tube_mesh(
                lerp_point(shin_pos, foot_pos, 0.80),
                foot_pos + Vec3::new(0.0, 0.01, 0.0),
                profile.calf_radius * 0.68,
                profile.calf_radius * 0.66,
                0.0,
                shin,
                foot,
                4,
                14,
            ),
            mats.sole.clone(),
        );
        // Zapatilla teal estilizada.
        part(
            &format!("Shoe{suffix}"),
            ellipsoid_mesh(
                foot_pos + Vec3::new(0.0, -0.008, 0.042),
                Vec3::new(profile.foot_radius.0, profile.foot_radius.1, profile.foot_radius.2),
                foot,
                12,
                16,
                0.0,
            ),
            mats.shoe.clone(),
        );
        // Suela blanca gruesa estilo cartoon.
        part(
            &format!("Sole{suffix}"),
            ellipsoid_mesh(
                foot_pos + Vec3::new(0.0, -0.040, 0.042),
                Vec3::new(
                    profile.foot_radius.0 * 1.04,
                    0.019,
                    profile.foot_radius.2 * 1.05,
                ),
                foot,
                10,
                16,
                0.0,
            ),
            mats.sole.clone(),
        );
        // Cordones (blancos en hombre, naranja/dorado en mujer).
        for row in 0..3 {
            let z_off = 0.03 + row as f32 * 0.028;
            let y_off = 0.025 - row as f32 * 0.004;
            part(
                &format!("Lace{suffix}_{row}"),
                ellipsoid_mesh(
                    foot_pos + Vec3::new(0.0, y_off, z_off),
                    Vec3::new(profile.foot_radius.0 * 0.45, 0.008, 0.010),
                    foot,
                    6,
                    10,
                    0.0,
                ),
                mats.lace.clone(),
            );
        }
        let _ = toe;
    }

    // -----------------------------------------------------------------------
    // Cabeza cartoon expresiva (ojos grandes con iris/pupila/brillo, sonrisa, cabello/barba)
    // -----------------------------------------------------------------------
    let (hx, hy, hz) = (
        profile.head_radius.0,
        profile.head_radius.1,
        profile.head_radius.2,
    );
    part(
        "Head",
        ellipsoid_mesh(head, Vec3::new(hx, hy, hz), J_HEAD, 20, 24, 0.12),
        mats.skin.clone(),
    );

    // Ojos grandes estilo Pixar con esclerótica, iris marrón, pupila y brillo especular.
    for (side, sign) in [("L", 1.0_f32), ("R", -1.0)] {
        let eye_x = sign * hx * 0.37;
        let eye_y = head.y + hy * 0.08;
        let eye_yaw = Quat::from_rotation_y(sign * 0.24);

        part(
            &format!("Ear{side}"),
            ellipsoid_mesh(
                head + Vec3::new(sign * hx * 0.96, -hy * 0.04, -hz * 0.04),
                Vec3::new(0.024, 0.042, 0.022),
                J_HEAD,
                10,
                12,
                0.0,
            ),
            mats.skin.clone(),
        );
        // Ojos más grandes y expresivos estilo Pixar.
        part(
            &format!("EyeWhite{side}"),
            ellipsoid_rotated_mesh(
                Vec3::new(eye_x, eye_y, head.z + hz * 0.85),
                Vec3::new(0.048, 0.052, 0.026),
                eye_yaw,
                J_HEAD,
                12,
                16,
                0.0,
            ),
            mats.eye_white.clone(),
        );
        part(
            &format!("EyeIris{side}"),
            ellipsoid_rotated_mesh(
                Vec3::new(eye_x, eye_y, head.z + hz * 0.945),
                Vec3::new(0.032, 0.035, 0.016),
                eye_yaw,
                J_HEAD,
                12,
                16,
                0.0,
            ),
            mats.iris.clone(),
        );
        part(
            &format!("EyePupil{side}"),
            ellipsoid_rotated_mesh(
                Vec3::new(eye_x, eye_y, head.z + hz * 0.992),
                Vec3::new(0.018, 0.020, 0.011),
                eye_yaw,
                J_HEAD,
                10,
                14,
                0.0,
            ),
            mats.eye_dark.clone(),
        );
        part(
            &format!("EyeCatchlight{side}"),
            ellipsoid_mesh(
                Vec3::new(eye_x + 0.013, eye_y + 0.014, head.z + hz * 1.04),
                Vec3::new(0.008, 0.009, 0.006),
                J_HEAD,
                8,
                10,
                0.0,
            ),
            mats.catchlight.clone(),
        );
        // Línea superior de pestañas.
        part(
            &format!("Eyelash{side}"),
            ellipsoid_rotated_mesh(
                Vec3::new(eye_x, eye_y + 0.042, head.z + hz * 0.90),
                Vec3::new(0.050, 0.010, 0.018),
                eye_yaw * Quat::from_rotation_z(sign * 0.08),
                J_HEAD,
                8,
                12,
                0.0,
            ),
            mats.eye_dark.clone(),
        );
        // Cejas arqueadas amigables.
        part(
            &format!("Brow{side}"),
            ellipsoid_rotated_mesh(
                Vec3::new(eye_x, head.y + hy * 0.36, head.z + hz * 0.89),
                Vec3::new(
                    0.046,
                    if gender == CharacterGender::Male { 0.014 } else { 0.009 },
                    0.016,
                ),
                eye_yaw * Quat::from_rotation_z(sign * 0.08),
                J_HEAD,
                8,
                12,
                0.0,
            ),
            mats.brow.clone(),
        );
    }

    // Nariz redondeada cartoon.
    part(
        "Nose",
        ellipsoid_mesh(
            head + Vec3::new(0.0, -hy * 0.08, hz * 0.99),
            Vec3::new(0.026, 0.022, 0.028),
            J_HEAD,
            10,
            14,
            0.0,
        ),
        mats.skin.clone(),
    );

    // Sonrisa amigable (con rubor en mejillas para el personaje femenino).
    if gender == CharacterGender::Female {
        for (side, sign) in [("L", 1.0_f32), ("R", -1.0)] {
            part(
                &format!("Blush{side}"),
                ellipsoid_mesh(
                    head + Vec3::new(sign * hx * 0.56, -hy * 0.14, hz * 0.78),
                    Vec3::new(0.032, 0.020, 0.014),
                    J_HEAD,
                    8,
                    12,
                    0.0,
                ),
                mats.blush.clone(),
            );
            // Comisuras ligeramente elevadas formando una sonrisa alegre.
            part(
                &format!("SmileCorner{side}"),
                ellipsoid_rotated_mesh(
                    head + Vec3::new(sign * 0.024, -hy * 0.32, hz * 0.91),
                    Vec3::new(0.022, 0.007, 0.010),
                    Quat::from_rotation_z(sign * 0.25),
                    J_HEAD,
                    6,
                    10,
                    0.0,
                ),
                mats.lip.clone(),
            );
        }
        part(
            "SmileTeeth",
            ellipsoid_mesh(
                head + Vec3::new(0.0, -hy * 0.34, hz * 0.90),
                Vec3::new(0.028, 0.009, 0.012),
                J_HEAD,
                8,
                12,
                0.0,
            ),
            mats.eye_white.clone(),
        );
    } else {
        part(
            "SmileTeeth",
            ellipsoid_mesh(
                head + Vec3::new(0.0, -hy * 0.33, hz * 0.93),
                Vec3::new(0.032, 0.009, 0.012),
                J_HEAD,
                8,
                12,
                0.0,
            ),
            mats.eye_white.clone(),
        );
    }

    // Cabello y barba según cada personaje de referencia.
    match gender {
        CharacterGender::Male => {
            // Base de cabello rizado.
            part(
                "HairBase",
                ellipsoid_mesh(
                    head + Vec3::new(0.0, hy * 0.34, -hz * 0.08),
                    Vec3::new(hx * 1.02, hy * 0.72, hz * 1.00),
                    J_HEAD,
                    14,
                    18,
                    0.0,
                ),
                mats.hair.clone(),
            );
            // Locs/rizos esculpidos en la parte superior y trasera de la cabeza.
            let locs = [
                (0.0, 0.95, 0.28, 0.055),
                (-0.075, 0.90, 0.25, 0.052),
                (0.075, 0.90, 0.25, 0.052),
                (-0.125, 0.78, 0.12, 0.048),
                (0.125, 0.78, 0.12, 0.048),
                (0.0, 1.02, -0.02, 0.060),
                (-0.080, 0.96, -0.05, 0.055),
                (0.080, 0.96, -0.05, 0.055),
                (-0.135, 0.80, -0.15, 0.050),
                (0.135, 0.80, -0.15, 0.050),
                (0.0, 0.92, -0.35, 0.058),
                (-0.085, 0.84, -0.38, 0.052),
                (0.085, 0.84, -0.38, 0.052),
                (0.0, 0.62, -0.78, 0.058),
                (-0.085, 0.56, -0.75, 0.050),
                (0.085, 0.56, -0.75, 0.050),
            ];
            for (idx, (lx, ly, lz, r)) in locs.into_iter().enumerate() {
                part(
                    &format!("HairLoc{idx}"),
                    ellipsoid_rotated_mesh(
                        head + Vec3::new(lx, hy * ly, hz * lz),
                        Vec3::new(r, r * 0.72, r * 1.35),
                        Quat::from_rotation_x(-0.22),
                        J_HEAD,
                        8,
                        12,
                        0.0,
                    ),
                    mats.hair.clone(),
                );
            }
            // Barba ajustada a la mandíbula y barbilla + patillas + bigote.
            part(
                "BeardChin",
                ellipsoid_mesh(
                    head + Vec3::new(0.0, -hy * 0.65, hz * 0.24),
                    Vec3::new(hx * 0.88, hy * 0.38, hz * 0.78),
                    J_HEAD,
                    12,
                    18,
                    0.24,
                ),
                mats.hair.clone(),
            );
            part(
                "BeardLower",
                ellipsoid_mesh(
                    head + Vec3::new(0.0, -hy * 0.78, hz * 0.45),
                    Vec3::new(hx * 0.62, hy * 0.26, hz * 0.50),
                    J_HEAD,
                    10,
                    14,
                    0.18,
                ),
                mats.hair.clone(),
            );
            for (side, sign) in [("L", 1.0_f32), ("R", -1.0)] {
                part(
                    &format!("BeardCheek{side}"),
                    ellipsoid_rotated_mesh(
                        head + Vec3::new(sign * hx * 0.70, -hy * 0.38, hz * 0.35),
                        Vec3::new(0.034, hy * 0.30, hz * 0.40),
                        Quat::from_rotation_y(sign * 0.45),
                        J_HEAD,
                        10,
                        12,
                        0.0,
                    ),
                    mats.hair.clone(),
                );
                part(
                    &format!("Mustache{side}"),
                    ellipsoid_rotated_mesh(
                        head + Vec3::new(sign * 0.030, -hy * 0.23, hz * 0.90),
                        Vec3::new(0.034, 0.013, 0.018),
                        Quat::from_rotation_z(sign * -0.18),
                        J_HEAD,
                        8,
                        10,
                        0.0,
                    ),
                    mats.hair.clone(),
                );
            }
        }
        CharacterGender::Female => {
            // Cabello platino suave con flequillo partido, mechón suave y coleta fluida continua.
            part(
                "HairCrown",
                ellipsoid_mesh(
                    head + Vec3::new(0.0, hy * 0.24, -hz * 0.14),
                    Vec3::new(hx * 1.05, hy * 0.82, hz * 0.98),
                    J_HEAD,
                    16,
                    20,
                    0.0,
                ),
                mats.hair.clone(),
            );
            for (side, sign) in [("L", 1.0_f32), ("R", -1.0)] {
                part(
                    &format!("HairBang{side}"),
                    ellipsoid_rotated_mesh(
                        head + Vec3::new(sign * hx * 0.46, hy * 0.62, hz * 0.58),
                        Vec3::new(hx * 0.52, hy * 0.24, hz * 0.34),
                        Quat::from_rotation_z(sign * -0.40) * Quat::from_rotation_y(sign * 0.35),
                        J_HEAD,
                        10,
                        14,
                        0.0,
                    ),
                    mats.hair.clone(),
                );
            }
            // Pequeño mechón superior suave.
            part(
                "HairFrontSweep",
                ellipsoid_rotated_mesh(
                    head + Vec3::new(0.02, hy * 0.96, hz * 0.16),
                    Vec3::new(0.035, 0.030, 0.048),
                    Quat::from_rotation_z(-0.32) * Quat::from_rotation_x(0.40),
                    J_HEAD,
                    8,
                    12,
                    0.0,
                ),
                mats.hair.clone(),
            );
            // Coletero rosa y coleta continua ahusada hacia un lado.
            let tie_pos = head + Vec3::new(-hx * 0.68, hy * 0.54, -hz * 0.52);
            let pony_mid = tie_pos + Vec3::new(-0.10, 0.03, -0.05);
            let pony_tip = tie_pos + Vec3::new(-0.15, -0.18, -0.09);
            part(
                "PonytailScrunchie",
                ellipsoid_rotated_mesh(
                    tie_pos,
                    Vec3::new(0.032, 0.032, 0.022),
                    Quat::from_rotation_y(-0.65),
                    J_HEAD,
                    8,
                    12,
                    0.0,
                ),
                mats.accent.clone(),
            );
            part(
                "PonytailCurveUpper",
                tube_mesh(
                    tie_pos,
                    pony_mid,
                    0.038,
                    0.056,
                    0.008,
                    J_HEAD,
                    J_HEAD,
                    8,
                    14,
                ),
                mats.hair.clone(),
            );
            part(
                "PonytailCurveLower",
                tube_mesh(
                    pony_mid,
                    pony_tip,
                    0.056,
                    0.012,
                    0.012,
                    J_HEAD,
                    J_HEAD,
                    10,
                    14,
                ),
                mats.hair.clone(),
            );
        }
    }

    parts
}

// ---------------------------------------------------------------------------
// Generador de clips biomecánicos suaves y realistas
// ---------------------------------------------------------------------------

struct ClipBuilder {
    curves: Vec<Option<VariableCurve>>,
}

impl ClipBuilder {
    fn new() -> Self {
        let mut curves = vec![None; JOINT_NAMES.len()];
        for curve in curves.iter_mut() {
            *curve = Some(VariableCurve {
                keyframe_timestamps: vec![0.0],
                keyframes: Keyframes::Rotation(vec![Quat::IDENTITY]),
                interpolation: Interpolation::Linear,
            });
        }
        curves[J_ROOT] = Some(VariableCurve {
            keyframe_timestamps: vec![0.0],
            keyframes: Keyframes::Translation(vec![Vec3::ZERO]),
            interpolation: Interpolation::Linear,
        });
        Self { curves }
    }

    fn rotation(&mut self, joint: usize, times: &[f32], rotations: Vec<Quat>) {
        self.curves[joint] = Some(VariableCurve {
            keyframe_timestamps: times.to_vec(),
            keyframes: Keyframes::Rotation(rotations),
            interpolation: Interpolation::Linear,
        });
    }

    fn constant_rotation(&mut self, joint: usize, duration: f32, rot: Quat) {
        self.rotation(joint, &[0.0, duration], vec![rot, rot]);
    }

    fn translation(&mut self, joint: usize, times: &[f32], positions: Vec<Vec3>) {
        self.curves[joint] = Some(VariableCurve {
            keyframe_timestamps: times.to_vec(),
            keyframes: Keyframes::Translation(positions),
            interpolation: Interpolation::Linear,
        });
    }

    fn constant_translation(&mut self, joint: usize, duration: f32, pos: Vec3) {
        self.translation(joint, &[0.0, duration], vec![pos, pos]);
    }

    /// Muestrea una curva periódica suavizada para evitar movimientos rígidos.
    fn sampled_rotation<F>(&mut self, joint: usize, duration: f32, steps: usize, f: F)
    where
        F: Fn(f32) -> Quat,
    {
        let mut times = Vec::with_capacity(steps + 1);
        let mut rots = Vec::with_capacity(steps + 1);
        for i in 0..=steps {
            let u = i as f32 / steps as f32;
            times.push(u * duration);
            rots.push(f(u));
        }
        self.rotation(joint, &times, rots);
    }

    fn sampled_translation<F>(&mut self, joint: usize, duration: f32, steps: usize, f: F)
    where
        F: Fn(f32) -> Vec3,
    {
        let mut times = Vec::with_capacity(steps + 1);
        let mut pos = Vec::with_capacity(steps + 1);
        for i in 0..=steps {
            let u = i as f32 / steps as f32;
            times.push(u * duration);
            pos.push(f(u));
        }
        self.translation(joint, &times, pos);
    }

    fn build(self, ids: &[AnimationTargetId]) -> AnimationClip {
        let mut clip = AnimationClip::default();
        for (index, curve) in self.curves.into_iter().enumerate() {
            if let Some(curve) = curve {
                clip.add_curve_to_target(ids[index], curve);
            }
        }
        clip
    }
}

fn rx(angle: f32) -> Quat {
    Quat::from_rotation_x(angle)
}

fn ry(angle: f32) -> Quat {
    Quat::from_rotation_y(angle)
}

fn rz(angle: f32) -> Quat {
    Quat::from_rotation_z(angle)
}

/// Curva suave [0..1..0] estilo repetición real (0 en extremos, 1 en la mitad del ciclo).
fn rep_curve(u: f32) -> f32 {
    0.5 - 0.5 * (TAU * u).cos()
}

fn idle_clip(ids: &[AnimationTargetId]) -> AnimationClip {
    let mut b = ClipBuilder::new();
    let d = 3.0;
    b.sampled_translation(J_ROOT, d, 12, |u| {
        Vec3::new(0.0, 0.012 * (TAU * u).sin(), 0.0)
    });
    b.sampled_rotation(J_CHEST, d, 12, |u| rx(0.03 * (TAU * u).sin()));
    b.sampled_rotation(J_HEAD, d, 12, |u| {
        ry(0.08 * (TAU * u).sin()) * rx(0.03 * (TAU * u * 2.0).cos())
    });
    // Brazos relajados naturalmente a los lados con codos ligeramente flexionados.
    b.sampled_rotation(J_UPPER_ARM_L, d, 12, |u| {
        rz(0.10 + 0.02 * (TAU * u).sin()) * rx(0.04 * (TAU * u).sin())
    });
    b.sampled_rotation(J_UPPER_ARM_R, d, 12, |u| {
        rz(-0.10 - 0.02 * (TAU * u).sin()) * rx(-0.04 * (TAU * u).sin())
    });
    b.constant_rotation(J_LOWER_ARM_L, d, rx(-0.16));
    b.constant_rotation(J_LOWER_ARM_R, d, rx(-0.16));
    b.build(ids)
}

fn walk_clip(ids: &[AnimationTargetId]) -> AnimationClip {
    let mut b = ClipBuilder::new();
    let d = 1.0;
    let steps = 16;
    b.sampled_translation(J_ROOT, d, steps, |u| {
        Vec3::new(0.0, 0.026 * (2.0 * TAU * u).sin().abs(), 0.0)
    });
    b.sampled_rotation(J_HIPS, d, steps, |u| ry(0.08 * (TAU * u).sin()));
    b.sampled_rotation(J_CHEST, d, steps, |u| {
        rx(0.04) * ry(-0.07 * (TAU * u).sin())
    });
    b.sampled_rotation(J_THIGH_L, d, steps, |u| rx(-0.52 * (TAU * u).sin()));
    b.sampled_rotation(J_THIGH_R, d, steps, |u| rx(0.52 * (TAU * u).sin()));
    // Rodillas se flexionan hacia atrás (+rx) al recoger la pierna.
    b.sampled_rotation(J_SHIN_L, d, steps, |u| {
        let swing = (-((TAU * u).cos())).max(0.0);
        rx(0.08 + 0.56 * swing)
    });
    b.sampled_rotation(J_SHIN_R, d, steps, |u| {
        let swing = ((TAU * u).cos()).max(0.0);
        rx(0.08 + 0.56 * swing)
    });
    b.sampled_rotation(J_FOOT_L, d, steps, |u| rx(0.14 * (TAU * u).cos()));
    b.sampled_rotation(J_FOOT_R, d, steps, |u| rx(-0.14 * (TAU * u).cos()));
    // Brazos en contrabalanceo con codos flexionados hacia ADELANTE (-rx).
    b.sampled_rotation(J_UPPER_ARM_L, d, steps, |u| {
        rz(0.08) * rx(0.42 * (TAU * u).sin())
    });
    b.sampled_rotation(J_UPPER_ARM_R, d, steps, |u| {
        rz(-0.08) * rx(-0.42 * (TAU * u).sin())
    });
    b.sampled_rotation(J_LOWER_ARM_L, d, steps, |u| {
        rx(-0.34 - 0.16 * (TAU * u).sin().max(0.0))
    });
    b.sampled_rotation(J_LOWER_ARM_R, d, steps, |u| {
        rx(-0.34 - 0.16 * (-(TAU * u).sin()).max(0.0))
    });
    b.build(ids)
}

fn run_clip(ids: &[AnimationTargetId]) -> AnimationClip {
    let mut b = ClipBuilder::new();
    let d = 0.72;
    let steps = 16;
    b.sampled_translation(J_ROOT, d, steps, |u| {
        Vec3::new(0.0, 0.055 * (2.0 * TAU * u).sin().abs() - 0.015, 0.0)
    });
    b.sampled_rotation(J_HIPS, d, steps, |u| ry(0.12 * (TAU * u).sin()));
    b.sampled_rotation(J_CHEST, d, steps, |u| {
        rx(0.20) * ry(-0.12 * (TAU * u).sin())
    });
    b.sampled_rotation(J_THIGH_L, d, steps, |u| rx(-0.88 * (TAU * u).sin() - 0.10));
    b.sampled_rotation(J_THIGH_R, d, steps, |u| rx(0.88 * (TAU * u).sin() - 0.10));
    b.sampled_rotation(J_SHIN_L, d, steps, |u| {
        let swing = (-((TAU * u).cos())).max(0.0);
        rx(0.22 + 1.05 * swing)
    });
    b.sampled_rotation(J_SHIN_R, d, steps, |u| {
        let swing = ((TAU * u).cos()).max(0.0);
        rx(0.22 + 1.05 * swing)
    });
    b.sampled_rotation(J_UPPER_ARM_L, d, steps, |u| {
        rz(0.12) * rx(0.82 * (TAU * u).sin())
    });
    b.sampled_rotation(J_UPPER_ARM_R, d, steps, |u| {
        rz(-0.12) * rx(-0.82 * (TAU * u).sin())
    });
    // Codos atléticamente doblados hacia adelante (-rx).
    b.constant_rotation(J_LOWER_ARM_L, d, rx(-1.38));
    b.constant_rotation(J_LOWER_ARM_R, d, rx(-1.38));
    b.build(ids)
}

fn sit_clip(ids: &[AnimationTargetId]) -> AnimationClip {
    let mut b = ClipBuilder::new();
    let d = 1.6;
    b.sampled_translation(J_ROOT, d, 8, |u| {
        Vec3::new(0.0, -0.26 + 0.008 * (TAU * u).sin(), 0.0)
    });
    b.sampled_rotation(J_CHEST, d, 8, |u| rx(0.05 + 0.02 * (TAU * u).sin()));
    b.constant_rotation(J_THIGH_L, d, rx(-1.48) * rz(0.08));
    b.constant_rotation(J_THIGH_R, d, rx(-1.48) * rz(-0.08));
    b.constant_rotation(J_SHIN_L, d, rx(1.48));
    b.constant_rotation(J_SHIN_R, d, rx(1.48));
    b.constant_rotation(J_UPPER_ARM_L, d, rx(-0.55) * rz(0.08));
    b.constant_rotation(J_UPPER_ARM_R, d, rx(-0.55) * rz(-0.08));
    b.constant_rotation(J_LOWER_ARM_L, d, rx(-0.60));
    b.constant_rotation(J_LOWER_ARM_R, d, rx(-0.60));
    b.build(ids)
}

fn grab_clip(ids: &[AnimationTargetId]) -> AnimationClip {
    let mut b = ClipBuilder::new();
    let d = 1.6;
    let steps = 12;
    b.sampled_translation(J_ROOT, d, steps, |u| {
        Vec3::new(0.0, -0.10 * rep_curve(u), 0.0)
    });
    b.sampled_rotation(J_CHEST, d, steps, |u| rx(0.18 * rep_curve(u)));
    b.sampled_rotation(J_THIGH_L, d, steps, |u| rx(-0.35 * rep_curve(u)));
    b.sampled_rotation(J_THIGH_R, d, steps, |u| rx(-0.35 * rep_curve(u)));
    b.sampled_rotation(J_SHIN_L, d, steps, |u| rx(0.45 * rep_curve(u)));
    b.sampled_rotation(J_SHIN_R, d, steps, |u| rx(0.45 * rep_curve(u)));
    b.sampled_rotation(J_UPPER_ARM_R, d, steps, |u| {
        rx(-0.85 * rep_curve(u)) * rz(-0.10)
    });
    b.sampled_rotation(J_LOWER_ARM_R, d, steps, |u| {
        rx(-0.90 * rep_curve(u) - 0.15)
    });
    b.sampled_rotation(J_UPPER_ARM_L, d, steps, |u| {
        rx(-0.85 * rep_curve(u)) * rz(0.10)
    });
    b.sampled_rotation(J_LOWER_ARM_L, d, steps, |u| {
        rx(-0.90 * rep_curve(u) - 0.15)
    });
    b.build(ids)
}

/// Press de banca: acostado boca arriba sobre el banco, pies apoyados en el suelo,
/// empujando la barra hacia arriba desde el pecho hasta extender los brazos.
fn bench_press_clip(ids: &[AnimationTargetId]) -> AnimationClip {
    let mut b = ClipBuilder::new();
    let d = 2.0;
    let steps = 16;
    b.constant_translation(J_ROOT, d, Vec3::new(0.0, -0.14, 0.0));
    b.constant_rotation(J_HIPS, d, rx(-FRAC_PI_2));
    // Piernas abiertas a los lados del banco con pies hacia el suelo.
    b.constant_rotation(J_THIGH_L, d, rx(-0.42) * rz(0.28));
    b.constant_rotation(J_THIGH_R, d, rx(-0.42) * rz(-0.28));
    b.constant_rotation(J_SHIN_L, d, rx(1.62));
    b.constant_rotation(J_SHIN_R, d, rx(1.62));
    // Brazos presionando verticalmente hacia el techo (+Z local del pecho = +Y mundo).
    b.sampled_rotation(J_UPPER_ARM_L, d, steps, |u| {
        let push = rep_curve(u);
        rx(-1.45 - 0.15 * push) * rz(0.85 - 0.65 * push)
    });
    b.sampled_rotation(J_UPPER_ARM_R, d, steps, |u| {
        let push = rep_curve(u);
        rx(-1.45 - 0.15 * push) * rz(-0.85 + 0.65 * push)
    });
    b.sampled_rotation(J_LOWER_ARM_L, d, steps, |u| {
        let push = rep_curve(u);
        rx(-1.45 + 1.30 * push)
    });
    b.sampled_rotation(J_LOWER_ARM_R, d, steps, |u| {
        let push = rep_curve(u);
        rx(-1.45 + 1.30 * push)
    });
    b.build(ids)
}

/// Press de pecho sentado en máquina: espalda apoyada, empujando agarres al frente.
fn chest_press_clip(ids: &[AnimationTargetId]) -> AnimationClip {
    let mut b = ClipBuilder::new();
    let d = 2.0;
    let steps = 16;
    b.constant_translation(J_ROOT, d, Vec3::new(0.0, -0.26, 0.0));
    b.constant_rotation(J_THIGH_L, d, rx(-1.48) * rz(0.14));
    b.constant_rotation(J_THIGH_R, d, rx(-1.48) * rz(-0.14));
    b.constant_rotation(J_SHIN_L, d, rx(1.48));
    b.constant_rotation(J_SHIN_R, d, rx(1.48));
    b.sampled_rotation(J_CHEST, d, steps, |u| rx(-0.08 + 0.06 * rep_curve(u)));
    b.sampled_rotation(J_UPPER_ARM_L, d, steps, |u| {
        let push = rep_curve(u);
        rx(-0.35 - 1.10 * push) * rz(0.95 - 0.72 * push)
    });
    b.sampled_rotation(J_UPPER_ARM_R, d, steps, |u| {
        let push = rep_curve(u);
        rx(-0.35 - 1.10 * push) * rz(-0.95 + 0.72 * push)
    });
    b.sampled_rotation(J_LOWER_ARM_L, d, steps, |u| {
        rx(-1.55 + 1.40 * rep_curve(u))
    });
    b.sampled_rotation(J_LOWER_ARM_R, d, steps, |u| {
        rx(-1.55 + 1.40 * rep_curve(u))
    });
    b.build(ids)
}

/// Jalón al pecho (Lat Pulldown): sentado con rodillas fijas, tirando la barra alta hacia el pecho.
fn lat_pulldown_clip(ids: &[AnimationTargetId]) -> AnimationClip {
    let mut b = ClipBuilder::new();
    let d = 2.0;
    let steps = 16;
    b.constant_translation(J_ROOT, d, Vec3::new(0.0, -0.26, 0.0));
    b.constant_rotation(J_THIGH_L, d, rx(-1.48) * rz(0.08));
    b.constant_rotation(J_THIGH_R, d, rx(-1.48) * rz(-0.08));
    b.constant_rotation(J_SHIN_L, d, rx(1.48));
    b.constant_rotation(J_SHIN_R, d, rx(1.48));
    b.sampled_rotation(J_CHEST, d, steps, |u| rx(0.04 - 0.20 * rep_curve(u)));
    // Arriba: brazos extendidos arriba y abiertos; Abajo: codos bajan a los costados.
    b.sampled_rotation(J_UPPER_ARM_L, d, steps, |u| {
        let pull = rep_curve(u);
        rz(2.55 - 1.75 * pull) * rx(-0.35 + 0.25 * pull)
    });
    b.sampled_rotation(J_UPPER_ARM_R, d, steps, |u| {
        let pull = rep_curve(u);
        rz(-2.55 + 1.75 * pull) * rx(-0.35 + 0.25 * pull)
    });
    b.sampled_rotation(J_LOWER_ARM_L, d, steps, |u| {
        rx(-0.20 - 1.45 * rep_curve(u))
    });
    b.sampled_rotation(J_LOWER_ARM_R, d, steps, |u| {
        rx(-0.20 - 1.45 * rep_curve(u))
    });
    b.build(ids)
}

/// Remo sentado (Seated Row): pecho apoyado, tirando los agarres hacia atrás.
fn seated_row_clip(ids: &[AnimationTargetId]) -> AnimationClip {
    let mut b = ClipBuilder::new();
    let d = 2.0;
    let steps = 16;
    b.constant_translation(J_ROOT, d, Vec3::new(0.0, -0.26, 0.0));
    b.constant_rotation(J_THIGH_L, d, rx(-1.48) * rz(0.12));
    b.constant_rotation(J_THIGH_R, d, rx(-1.48) * rz(-0.12));
    b.constant_rotation(J_SHIN_L, d, rx(1.48));
    b.constant_rotation(J_SHIN_R, d, rx(1.48));
    b.sampled_rotation(J_CHEST, d, steps, |u| rx(0.18 - 0.16 * rep_curve(u)));
    b.sampled_rotation(J_UPPER_ARM_L, d, steps, |u| {
        let pull = rep_curve(u);
        rx(-1.45 + 1.85 * pull) * rz(0.12)
    });
    b.sampled_rotation(J_UPPER_ARM_R, d, steps, |u| {
        let pull = rep_curve(u);
        rx(-1.45 + 1.85 * pull) * rz(-0.12)
    });
    b.sampled_rotation(J_LOWER_ARM_L, d, steps, |u| {
        rx(-0.18 - 1.38 * rep_curve(u))
    });
    b.sampled_rotation(J_LOWER_ARM_R, d, steps, |u| {
        rx(-0.18 - 1.38 * rep_curve(u))
    });
    b.build(ids)
}

/// Press de hombros sentado: manos a la altura de las orejas empujando por encima de la cabeza.
fn shoulder_press_clip(ids: &[AnimationTargetId]) -> AnimationClip {
    let mut b = ClipBuilder::new();
    let d = 2.0;
    let steps = 16;
    b.constant_translation(J_ROOT, d, Vec3::new(0.0, -0.26, 0.0));
    b.constant_rotation(J_THIGH_L, d, rx(-1.48) * rz(0.14));
    b.constant_rotation(J_THIGH_R, d, rx(-1.48) * rz(-0.14));
    b.constant_rotation(J_SHIN_L, d, rx(1.48));
    b.constant_rotation(J_SHIN_R, d, rx(1.48));
    b.sampled_rotation(J_CHEST, d, steps, |u| rx(-0.06 + 0.04 * rep_curve(u)));
    b.sampled_rotation(J_UPPER_ARM_L, d, steps, |u| {
        let press = rep_curve(u);
        rz(1.30 + 1.35 * press) * rx(-0.22)
    });
    b.sampled_rotation(J_UPPER_ARM_R, d, steps, |u| {
        let press = rep_curve(u);
        rz(-1.30 - 1.35 * press) * rx(-0.22)
    });
    b.sampled_rotation(J_LOWER_ARM_L, d, steps, |u| {
        rx(-1.60 + 1.40 * rep_curve(u))
    });
    b.sampled_rotation(J_LOWER_ARM_R, d, steps, |u| {
        rx(-1.60 + 1.40 * rep_curve(u))
    });
    b.build(ids)
}

/// Elevaciones laterales sentado: elevando ambos brazos hacia los costados hasta posición T.
fn lateral_raise_clip(ids: &[AnimationTargetId]) -> AnimationClip {
    let mut b = ClipBuilder::new();
    let d = 2.0;
    let steps = 16;
    b.constant_translation(J_ROOT, d, Vec3::new(0.0, -0.26, 0.0));
    b.constant_rotation(J_THIGH_L, d, rx(-1.48) * rz(0.12));
    b.constant_rotation(J_THIGH_R, d, rx(-1.48) * rz(-0.12));
    b.constant_rotation(J_SHIN_L, d, rx(1.48));
    b.constant_rotation(J_SHIN_R, d, rx(1.48));
    b.constant_rotation(J_CHEST, d, rx(0.05));
    b.sampled_rotation(J_UPPER_ARM_L, d, steps, |u| {
        rz(0.18 + 1.35 * rep_curve(u)) * rx(-0.15)
    });
    b.sampled_rotation(J_UPPER_ARM_R, d, steps, |u| {
        rz(-0.18 - 1.35 * rep_curve(u)) * rx(-0.15)
    });
    b.constant_rotation(J_LOWER_ARM_L, d, rx(-1.25));
    b.constant_rotation(J_LOWER_ARM_R, d, rx(-1.25));
    b.build(ids)
}

/// Curl de bíceps en banco predicador: brazos apoyados al frente, flexionando codos hacia los hombros.
fn bicep_curl_clip(ids: &[AnimationTargetId]) -> AnimationClip {
    let mut b = ClipBuilder::new();
    let d = 2.0;
    let steps = 16;
    b.constant_translation(J_ROOT, d, Vec3::new(0.0, -0.26, 0.0));
    b.constant_rotation(J_THIGH_L, d, rx(-1.48) * rz(0.14));
    b.constant_rotation(J_THIGH_R, d, rx(-1.48) * rz(-0.14));
    b.constant_rotation(J_SHIN_L, d, rx(1.48));
    b.constant_rotation(J_SHIN_R, d, rx(1.48));
    b.constant_rotation(J_CHEST, d, rx(0.26));
    b.constant_rotation(J_UPPER_ARM_L, d, rx(-0.92));
    b.constant_rotation(J_UPPER_ARM_R, d, rx(-0.92));
    b.sampled_rotation(J_LOWER_ARM_L, d, steps, |u| {
        rx(-0.22 - 1.85 * rep_curve(u))
    });
    b.sampled_rotation(J_LOWER_ARM_R, d, steps, |u| {
        rx(-0.22 - 1.85 * rep_curve(u))
    });
    b.build(ids)
}

/// Extensión de tríceps en polea alta: de pie, codos pegados al cuerpo empujando hacia abajo.
fn tricep_pushdown_clip(ids: &[AnimationTargetId]) -> AnimationClip {
    let mut b = ClipBuilder::new();
    let d = 2.0;
    let steps = 16;
    b.constant_rotation(J_CHEST, d, rx(0.14));
    b.constant_rotation(J_THIGH_L, d, rx(-0.08));
    b.constant_rotation(J_THIGH_R, d, rx(0.08));
    b.constant_rotation(J_SHIN_L, d, rx(0.10));
    b.constant_rotation(J_SHIN_R, d, rx(0.06));
    b.constant_rotation(J_UPPER_ARM_L, d, rx(-0.18) * rz(0.06));
    b.constant_rotation(J_UPPER_ARM_R, d, rx(-0.18) * rz(-0.06));
    b.sampled_rotation(J_LOWER_ARM_L, d, steps, |u| {
        rx(-1.85 + 1.68 * rep_curve(u))
    });
    b.sampled_rotation(J_LOWER_ARM_R, d, steps, |u| {
        rx(-1.85 + 1.68 * rep_curve(u))
    });
    b.build(ids)
}

/// Bicicleta estática: sentado inclinado sobre el manillar con pedaleo circular alternado de piernas.
fn stationary_bike_clip(ids: &[AnimationTargetId]) -> AnimationClip {
    let mut b = ClipBuilder::new();
    let d = 1.0;
    let steps = 16;
    b.constant_translation(J_ROOT, d, Vec3::new(0.0, -0.14, 0.0));
    b.sampled_rotation(J_CHEST, d, steps, |u| {
        rx(0.36 + 0.03 * (2.0 * TAU * u).sin())
    });
    b.constant_rotation(J_HEAD, d, rx(-0.26));
    b.constant_rotation(J_UPPER_ARM_L, d, rx(-1.05) * rz(0.10));
    b.constant_rotation(J_UPPER_ARM_R, d, rx(-1.05) * rz(-0.10));
    b.constant_rotation(J_LOWER_ARM_L, d, rx(-0.35));
    b.constant_rotation(J_LOWER_ARM_R, d, rx(-0.35));
    // Pedaleo circular continuo: cadera sube/baja y rodilla acompaña 180° desfasada.
    b.sampled_rotation(J_THIGH_L, d, steps, |u| {
        let a = TAU * u;
        rx(-0.92 + 0.42 * a.sin())
    });
    b.sampled_rotation(J_SHIN_L, d, steps, |u| {
        let a = TAU * u;
        rx(1.05 - 0.55 * a.sin() + 0.25 * a.cos())
    });
    b.sampled_rotation(J_THIGH_R, d, steps, |u| {
        let a = TAU * u + PI;
        rx(-0.92 + 0.42 * a.sin())
    });
    b.sampled_rotation(J_SHIN_R, d, steps, |u| {
        let a = TAU * u + PI;
        rx(1.05 - 0.55 * a.sin() + 0.25 * a.cos())
    });
    b.build(ids)
}

/// Prensa de piernas: espalda reclinada, flexionando y extendiendo ambas piernas contra la plataforma.
fn leg_press_clip(ids: &[AnimationTargetId]) -> AnimationClip {
    let mut b = ClipBuilder::new();
    let d = 2.0;
    let steps = 16;
    b.constant_translation(J_ROOT, d, Vec3::new(0.0, -0.22, 0.0));
    b.constant_rotation(J_HIPS, d, rx(-0.62));
    b.constant_rotation(J_UPPER_ARM_L, d, rx(-0.55) * rz(0.18));
    b.constant_rotation(J_UPPER_ARM_R, d, rx(-0.55) * rz(-0.18));
    b.constant_rotation(J_LOWER_ARM_L, d, rx(-0.45));
    b.constant_rotation(J_LOWER_ARM_R, d, rx(-0.45));
    b.sampled_rotation(J_THIGH_L, d, steps, |u| {
        let push = rep_curve(u);
        rx(-1.68 + 0.85 * push) * rz(0.12)
    });
    b.sampled_rotation(J_THIGH_R, d, steps, |u| {
        let push = rep_curve(u);
        rx(-1.68 + 0.85 * push) * rz(-0.12)
    });
    b.sampled_rotation(J_SHIN_L, d, steps, |u| {
        let push = rep_curve(u);
        rx(1.75 - 1.55 * push)
    });
    b.sampled_rotation(J_SHIN_R, d, steps, |u| {
        let push = rep_curve(u);
        rx(1.75 - 1.55 * push)
    });
    b.build(ids)
}

/// Jaca / hack squat: espalda apoyada y empuje simétrico de piernas.
fn hack_squat_clip(ids: &[AnimationTargetId]) -> AnimationClip {
    // La cinemática corporal comparte el patrón de empuje de la prensa, con
    // la misma flexión de rodilla y una trayectoria guiada por la máquina.
    leg_press_clip(ids)
}

/// Smith: sentadilla guiada con barra vertical.
fn smith_squat_clip(ids: &[AnimationTargetId]) -> AnimationClip {
    // El patrón de sentadilla libre mantiene el torso y las manos bajo la
    // barra; la guía vertical la aporta la pieza animada del equipo.
    squat_rack_clip(ids)
}

/// Extensión de cuádriceps sentado: extendiendo las pantorrillas hacia el frente.
fn leg_extension_clip(ids: &[AnimationTargetId]) -> AnimationClip {
    let mut b = ClipBuilder::new();
    let d = 2.0;
    let steps = 16;
    b.constant_translation(J_ROOT, d, Vec3::new(0.0, -0.26, 0.0));
    b.constant_rotation(J_CHEST, d, rx(-0.06));
    b.constant_rotation(J_THIGH_L, d, rx(-1.48) * rz(0.08));
    b.constant_rotation(J_THIGH_R, d, rx(-1.48) * rz(-0.08));
    b.sampled_rotation(J_SHIN_L, d, steps, |u| {
        rx(1.50 - 1.38 * rep_curve(u))
    });
    b.sampled_rotation(J_SHIN_R, d, steps, |u| {
        rx(1.50 - 1.38 * rep_curve(u))
    });
    b.constant_rotation(J_UPPER_ARM_L, d, rx(-0.20) * rz(0.24));
    b.constant_rotation(J_UPPER_ARM_R, d, rx(-0.20) * rz(-0.24));
    b.constant_rotation(J_LOWER_ARM_L, d, rx(-0.45));
    b.constant_rotation(J_LOWER_ARM_R, d, rx(-0.45));
    b.build(ids)
}

/// Aducción de cadera sentado: piernas que se cierran contra las almohadillas.
fn hip_adduction_clip(ids: &[AnimationTargetId]) -> AnimationClip {
    let mut b = ClipBuilder::new();
    let d = 2.0;
    let steps = 16;
    b.constant_translation(J_ROOT, d, Vec3::new(0.0, -0.26, 0.0));
    b.constant_rotation(J_THIGH_L, d, rx(-1.48));
    b.constant_rotation(J_THIGH_R, d, rx(-1.48));
    b.constant_rotation(J_SHIN_L, d, rx(1.48));
    b.constant_rotation(J_SHIN_R, d, rx(1.48));
    b.sampled_rotation(J_THIGH_L, d, steps, |u| {
        let close = rep_curve(u);
        rx(-1.48) * rz(-0.18 * close)
    });
    b.sampled_rotation(J_THIGH_R, d, steps, |u| {
        let close = rep_curve(u);
        rx(-1.48) * rz(0.18 * close)
    });
    b.constant_rotation(J_UPPER_ARM_L, d, rx(-0.22) * rz(0.20));
    b.constant_rotation(J_UPPER_ARM_R, d, rx(-0.22) * rz(-0.20));
    b.constant_rotation(J_LOWER_ARM_L, d, rx(-0.45));
    b.constant_rotation(J_LOWER_ARM_R, d, rx(-0.45));
    b.build(ids)
}

/// Curl femoral sentado: talones que se acercan hacia los isquiosurales.
fn hamstring_curl_clip(ids: &[AnimationTargetId]) -> AnimationClip {
    let mut b = ClipBuilder::new();
    let d = 2.0;
    let steps = 16;
    b.constant_translation(J_ROOT, d, Vec3::new(0.0, -0.26, 0.0));
    b.constant_rotation(J_THIGH_L, d, rx(-1.48) * rz(0.10));
    b.constant_rotation(J_THIGH_R, d, rx(-1.48) * rz(-0.10));
    b.sampled_rotation(J_SHIN_L, d, steps, |u| {
        rx(1.50 - 1.15 * rep_curve(u))
    });
    b.sampled_rotation(J_SHIN_R, d, steps, |u| {
        rx(1.50 - 1.15 * rep_curve(u))
    });
    b.constant_rotation(J_UPPER_ARM_L, d, rx(-0.20) * rz(0.18));
    b.constant_rotation(J_UPPER_ARM_R, d, rx(-0.20) * rz(-0.18));
    b.constant_rotation(J_LOWER_ARM_L, d, rx(-0.45));
    b.constant_rotation(J_LOWER_ARM_R, d, rx(-0.45));
    b.build(ids)
}

/// Elíptica: zancada continua con brazos acompañando los asideros.
fn elliptical_clip(ids: &[AnimationTargetId]) -> AnimationClip {
    run_clip(ids)
}

/// Escaladora: alternancia de piernas con el tronco estable.
fn stair_climber_clip(ids: &[AnimationTargetId]) -> AnimationClip {
    run_clip(ids)
}

/// Sentadilla con barra en rack: manos sujetando la barra tras la nuca, sentadilla profunda y subida.
fn squat_rack_clip(ids: &[AnimationTargetId]) -> AnimationClip {
    let mut b = ClipBuilder::new();
    let d = 2.0;
    let steps = 16;
    b.sampled_translation(J_ROOT, d, steps, |u| {
        Vec3::new(0.0, -0.34 * rep_curve(u), -0.06 * rep_curve(u))
    });
    b.sampled_rotation(J_CHEST, d, steps, |u| rx(0.32 * rep_curve(u)));
    b.sampled_rotation(J_HEAD, d, steps, |u| rx(-0.22 * rep_curve(u)));
    b.sampled_rotation(J_THIGH_L, d, steps, |u| {
        let s = rep_curve(u);
        rx(-1.42 * s) * rz(0.26 * s) * ry(0.18 * s)
    });
    b.sampled_rotation(J_THIGH_R, d, steps, |u| {
        let s = rep_curve(u);
        rx(-1.42 * s) * rz(-0.26 * s) * ry(-0.18 * s)
    });
    b.sampled_rotation(J_SHIN_L, d, steps, |u| rx(1.60 * rep_curve(u)));
    b.sampled_rotation(J_SHIN_R, d, steps, |u| rx(1.60 * rep_curve(u)));
    b.sampled_rotation(J_FOOT_L, d, steps, |u| rx(-0.24 * rep_curve(u)));
    b.sampled_rotation(J_FOOT_R, d, steps, |u| rx(-0.24 * rep_curve(u)));
    // Manos agarrando la barra detrás de los hombros.
    b.constant_rotation(J_UPPER_ARM_L, d, rz(1.38) * ry(-0.35));
    b.constant_rotation(J_UPPER_ARM_R, d, rz(-1.38) * ry(0.35));
    b.constant_rotation(J_LOWER_ARM_L, d, rx(-1.95));
    b.constant_rotation(J_LOWER_ARM_R, d, rx(-1.95));
    b.build(ids)
}

/// Sentadilla con mancuernas (idéntica a `cartoon-gym-workout.jpg`): postura amplia + mancuernas.
fn dumbbell_squat_clip(ids: &[AnimationTargetId]) -> AnimationClip {
    let mut b = ClipBuilder::new();
    let d = 2.0;
    let steps = 16;
    b.sampled_translation(J_ROOT, d, steps, |u| {
        Vec3::new(0.0, -0.34 * rep_curve(u), -0.05 * rep_curve(u))
    });
    b.sampled_rotation(J_CHEST, d, steps, |u| rx(0.28 * rep_curve(u)));
    b.sampled_rotation(J_HEAD, d, steps, |u| rx(-0.18 * rep_curve(u)));
    b.sampled_rotation(J_THIGH_L, d, steps, |u| {
        let s = rep_curve(u);
        rx(-1.42 * s) * rz(0.34 * s + 0.08) * ry(0.22 * s)
    });
    b.sampled_rotation(J_THIGH_R, d, steps, |u| {
        let s = rep_curve(u);
        rx(-1.42 * s) * rz(-0.34 * s - 0.08) * ry(-0.22 * s)
    });
    b.sampled_rotation(J_SHIN_L, d, steps, |u| rx(1.62 * rep_curve(u)));
    b.sampled_rotation(J_SHIN_R, d, steps, |u| rx(1.62 * rep_curve(u)));
    b.sampled_rotation(J_FOOT_L, d, steps, |u| rx(-0.22 * rep_curve(u)));
    b.sampled_rotation(J_FOOT_R, d, steps, |u| rx(-0.22 * rep_curve(u)));
    // Al bajar en sentadilla, eleva las mancuernas a la altura de los hombros.
    b.sampled_rotation(J_UPPER_ARM_L, d, steps, |u| {
        let s = rep_curve(u);
        rz(0.18 + 0.35 * s) * rx(-0.35 * s)
    });
    b.sampled_rotation(J_UPPER_ARM_R, d, steps, |u| {
        let s = rep_curve(u);
        rz(-0.18 - 0.35 * s) * rx(-0.35 * s)
    });
    b.sampled_rotation(J_LOWER_ARM_L, d, steps, |u| {
        rx(-0.35 - 1.45 * rep_curve(u))
    });
    b.sampled_rotation(J_LOWER_ARM_R, d, steps, |u| {
        rx(-0.35 - 1.45 * rep_curve(u))
    });
    b.build(ids)
}

/// Curl de bíceps de pie con mancuernas alternadas.
fn dumbbell_curl_clip(ids: &[AnimationTargetId]) -> AnimationClip {
    let mut b = ClipBuilder::new();
    let d = 2.0;
    let steps = 16;
    b.sampled_rotation(J_CHEST, d, steps, |u| ry(0.06 * (TAU * u).sin()));
    b.constant_rotation(J_UPPER_ARM_L, d, rz(0.10) * rx(-0.08));
    b.constant_rotation(J_UPPER_ARM_R, d, rz(-0.10) * rx(-0.08));
    // Brazo izquierdo sube en la primera mitad; brazo derecho en la segunda mitad.
    b.sampled_rotation(J_LOWER_ARM_L, d, steps, |u| {
        let curl = if u < 0.5 { rep_curve(u * 2.0) } else { 0.0 };
        rx(-0.18 - 1.95 * curl)
    });
    b.sampled_rotation(J_LOWER_ARM_R, d, steps, |u| {
        let curl = if u >= 0.5 { rep_curve((u - 0.5) * 2.0) } else { 0.0 };
        rx(-0.18 - 1.95 * curl)
    });
    b.build(ids)
}

/// Press de pecho con mancuernas acostado en banco plano.
fn dumbbell_press_clip(ids: &[AnimationTargetId]) -> AnimationClip {
    bench_press_clip(ids)
}

fn create_animation_assets(
    clips: &mut ResMut<Assets<AnimationClip>>,
    graphs: &mut ResMut<Assets<AnimationGraph>>,
) -> CharacterAnimationAssets {
    let ids = joint_target_ids();
    let clips_data = [
        idle_clip(&ids),
        walk_clip(&ids),
        run_clip(&ids),
        sit_clip(&ids),
        grab_clip(&ids),
        bench_press_clip(&ids),
        chest_press_clip(&ids),
        lat_pulldown_clip(&ids),
        seated_row_clip(&ids),
        shoulder_press_clip(&ids),
        lateral_raise_clip(&ids),
        bicep_curl_clip(&ids),
        tricep_pushdown_clip(&ids),
        run_clip(&ids), // TreadmillRun usa zancada atlética real
        stationary_bike_clip(&ids),
        leg_press_clip(&ids),
        hack_squat_clip(&ids),
        smith_squat_clip(&ids),
        leg_extension_clip(&ids),
        hip_adduction_clip(&ids),
        hamstring_curl_clip(&ids),
        elliptical_clip(&ids),
        stair_climber_clip(&ids),
        squat_rack_clip(&ids),
        dumbbell_squat_clip(&ids),
        dumbbell_curl_clip(&ids),
        dumbbell_press_clip(&ids),
    ];

    let mut graph = AnimationGraph::new();
    let mut nodes = [AnimationNodeIndex::default(); POSE_COUNT];
    for (index, clip) in clips_data.into_iter().enumerate() {
        let handle = clips.add(clip);
        nodes[index] = graph.add_clip(handle, 1.0, graph.root);
    }

    CharacterAnimationAssets {
        graph: graphs.add(graph),
        nodes,
    }
}

// ---------------------------------------------------------------------------
// Spawn de los dos personajes, mancuernas de mano y cambio de control
// ---------------------------------------------------------------------------

fn spawn_hand_dumbbell(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    mats: &CharacterMaterialSet,
    rig: Entity,
    hand: Entity,
    side: &str,
) {
    let parent = commands
        .spawn((
            CharacterHandDumbbell { rig },
            Name::new(format!("HandDumbbell{side}")),
            SpatialBundle {
                transform: Transform::from_xyz(0.0, -0.055, 0.025)
                    .with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
                visibility: Visibility::Hidden,
                ..default()
            },
        ))
        .with_children(|child| {
            // Barra cromada.
            child.spawn(PbrBundle {
                mesh: meshes.add(Cylinder::new(0.018, 0.24)),
                material: mats.dumbbell_bar.clone(),
                transform: Transform::from_rotation(Quat::from_rotation_z(FRAC_PI_2)),
                ..default()
            });
            // Cabezas hexagonales y collares amarillos (como en las referencias).
            let hex = meshes.add(hex_prism_mesh(0.068, 0.065));
            for x in [-0.11_f32, 0.11] {
                child.spawn(PbrBundle {
                    mesh: hex.clone(),
                    material: mats.dumbbell_head.clone(),
                    transform: Transform::from_xyz(x, 0.0, 0.0),
                    ..default()
                });
                child.spawn(PbrBundle {
                    mesh: meshes.add(Cylinder::new(0.025, 0.016)),
                    material: mats.dumbbell_collar.clone(),
                    transform: Transform::from_xyz(x.signum() * 0.072, 0.0, 0.0)
                        .with_rotation(Quat::from_rotation_z(FRAC_PI_2)),
                    ..default()
                });
            }
        })
        .id();
    commands.entity(hand).add_child(parent);
}

fn spawn_character_parts(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    bindposes: &mut ResMut<Assets<SkinnedMeshInverseBindposes>>,
    animation: &CharacterAnimationAssets,
    textures: &CharacterTextures,
    root: Entity,
    gender: CharacterGender,
) {
    let profile = profile_for(gender);
    let material_set = create_material_set(materials, &profile, textures);
    let joints = build_joints(&profile);
    let bind_positions = compute_bind_positions(&joints);
    let target_ids = joint_target_ids();

    let rig = commands
        .spawn((
            CharacterRig,
            Name::new(format!("{}Rig", gender.label())),
            SpatialBundle::default(),
            animation.graph.clone(),
            AnimationPlayer::default(),
            AnimationTransitions::new(),
            CharacterAnimator::default(),
            CharacterIkState::default(),
        ))
        .id();

    commands.entity(rig).insert(AnimationTarget {
        id: target_ids[J_ROOT],
        player: rig,
    });

    let mut joint_entities = vec![rig];
    for (index, joint) in joints.iter().enumerate().skip(1) {
        let entity = commands
            .spawn((
                CharacterPart,
                Name::new(joint.name),
                SpatialBundle {
                    transform: Transform::from_translation(joint.translation),
                    ..default()
                },
                AnimationTarget {
                    id: target_ids[index],
                    player: rig,
                },
            ))
            .id();
        joint_entities.push(entity);
        let parent = joint.parent.unwrap_or(J_ROOT);
        commands.entity(joint_entities[parent]).add_child(entity);
    }

    commands.entity(rig).insert(CharacterRigJoints {
        entities: joint_entities.clone(),
    });

    // Mancuernas hexagonales acopladas a ambas manos (se muestran al hacer ejercicios libres).
    spawn_hand_dumbbell(commands, meshes, &material_set, rig, joint_entities[J_HAND_L], "L");
    spawn_hand_dumbbell(commands, meshes, &material_set, rig, joint_entities[J_HAND_R], "R");

    let inverse_bindposes = bindposes.add(
        bind_positions
            .iter()
            .map(|position| Mat4::from_translation(-*position))
            .collect::<Vec<_>>(),
    );

    let parts = build_character_meshes(&profile, &bind_positions, gender, &material_set);
    for part in parts {
        let entity = commands
            .spawn((
                CharacterPart,
                Name::new(part.name),
                PbrBundle {
                    mesh: meshes.add(part.mesh),
                    material: part.material,
                    ..default()
                },
                SkinnedMesh {
                    inverse_bindposes: inverse_bindposes.clone(),
                    joints: joint_entities.clone(),
                },
            ))
            .id();
        commands.entity(rig).add_child(entity);
    }

    commands.entity(root).add_child(rig);
}

fn spawn_character_system(
    mut commands: Commands,
    mut initialized: Local<bool>,
    player_q: Query<Entity, With<Player>>,
    textures: Res<CharacterTextures>,
    animation: Res<CharacterAnimationAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut bindposes: ResMut<Assets<SkinnedMeshInverseBindposes>>,
) {
    if *initialized {
        return;
    }
    let Ok(male_root) = player_q.get_single() else {
        return;
    };

    commands.entity(male_root).insert(CharacterAvatar {
        gender: CharacterGender::Male,
    });
    spawn_character_parts(
        &mut commands,
        &mut meshes,
        &mut materials,
        &mut bindposes,
        &animation,
        &textures,
        male_root,
        CharacterGender::Male,
    );

    let female_root = commands
        .spawn((
            CharacterAvatar {
                gender: CharacterGender::Female,
            },
            CharacterMotion::default(),
            Name::new("FemaleAvatar"),
            SpatialBundle {
                transform: Transform::from_translation(FEMALE_START_POSITION),
                ..default()
            },
        ))
        .id();
    spawn_character_parts(
        &mut commands,
        &mut meshes,
        &mut materials,
        &mut bindposes,
        &animation,
        &textures,
        female_root,
        CharacterGender::Female,
    );

    *initialized = true;
    info!("Personajes cargados: masculino y femenino (estilo cartoon)");
}

fn swap_character_system(
    mut commands: Commands,
    mut selection: ResMut<CharacterSelection>,
    avatars: Query<(Entity, &CharacterAvatar)>,
    player_q: Query<Entity, With<Player>>,
) {
    if !selection.gender_changed {
        return;
    }
    let Ok(current) = player_q.get_single() else {
        return;
    };
    let Some((target, _)) = avatars
        .iter()
        .find(|(_, avatar)| avatar.gender == selection.gender)
    else {
        return;
    };

    if target != current {
        commands.entity(current).remove::<Player>();
        commands.entity(target).insert(Player);
    }
    selection.gender_changed = false;
    info!("Controlando personaje {}", selection.gender.label());
}

// ---------------------------------------------------------------------------
// Control y animacion
// ---------------------------------------------------------------------------

fn character_input(
    mut selection: ResMut<CharacterSelection>,
    keys: Res<ButtonInput<KeyCode>>,
    interaction: Res<MachineInteraction>,
    ui: Res<GameUiState>,
) {
    if ui.screen != UiScreen::Playing {
        return;
    }
    if keys.just_pressed(KeyCode::KeyC) && interaction.using.is_none() {
        selection.gender = match selection.gender {
            CharacterGender::Male => CharacterGender::Female,
            CharacterGender::Female => CharacterGender::Male,
        };
        selection.gender_changed = true;
    }

    // Si está usando una máquina, el ejercicio de la máquina mantiene el control hasta pulsar E.
    if interaction.using.is_some() {
        return;
    }

    // Flechas y WASD mueven al personaje y retoman el control real.
    if keys.pressed(KeyCode::ArrowUp)
        || keys.pressed(KeyCode::ArrowDown)
        || keys.pressed(KeyCode::ArrowLeft)
        || keys.pressed(KeyCode::ArrowRight)
        || keys.pressed(KeyCode::KeyW)
        || keys.pressed(KeyCode::KeyA)
        || keys.pressed(KeyCode::KeyS)
        || keys.pressed(KeyCode::KeyD)
    {
        selection.forced_pose = None;
    }
}

fn update_character_pose(
    selection: Res<CharacterSelection>,
    motion_q: Query<&CharacterMotion>,
    player_q: Query<&Player>,
    mut animators: Query<(&mut CharacterAnimator, &Parent)>,
) {
    for (mut animator, parent) in &mut animators {
        let root = parent.get();
        let desired = if player_q.get(root).is_err() {
            CharacterPose::Idle
        } else {
            match motion_q.get(root) {
                Ok(motion) => selection.forced_pose.unwrap_or_else(|| {
                    if motion.moving {
                        if motion.running {
                            CharacterPose::Run
                        } else {
                            CharacterPose::Walk
                        }
                    } else {
                        CharacterPose::Idle
                    }
                }),
                Err(_) => CharacterPose::Idle,
            }
        };

        if animator.pose != desired {
            animator.pose = desired;
            animator.changed = true;
        }
    }
}

fn update_hand_dumbbells(
    animators: Query<&CharacterAnimator>,
    mut dumbbells: Query<(&CharacterHandDumbbell, &mut Visibility)>,
) {
    for (dumbbell, mut vis) in &mut dumbbells {
        let show = animators
            .get(dumbbell.rig)
            .map(|anim| anim.pose.uses_hand_dumbbells())
            .unwrap_or(false);
        *vis = if show {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

fn play_character_animation(
    animation: Res<CharacterAnimationAssets>,
    interaction: Res<MachineInteraction>,
    motion_q: Query<&CharacterMotion>,
    physics_q: Query<&MachinePhysicsState>,
    mut rigs: Query<(
        &mut CharacterAnimator,
        &mut AnimationPlayer,
        &mut AnimationTransitions,
        &Parent,
    )>,
) {
    for (mut animator, mut player, mut transitions, parent) in &mut rigs {
        let node = animation.nodes[animator.pose.index()];
        let needs_play = animator.changed || transitions.get_main_animation() != Some(node);
        if needs_play {
            transitions
                .play(&mut player, node, Duration::from_millis(200))
                .repeat();
            animator.changed = false;
        }

        let motion = motion_q.get(parent.get()).ok();
        if let Some(active) = player.animation_mut(node) {
            let machine_speed = interaction
                .using
                .and_then(|machine| physics_q.get(machine).ok())
                .map(|physics| {
                    let phase_speed = match physics.phase {
                        MachineExercisePhase::Preparing => 0.42,
                        MachineExercisePhase::Effort => 1.0,
                        MachineExercisePhase::Return => 0.68,
                        MachineExercisePhase::Rest => 0.12,
                    };
                    (phase_speed * (0.35 + physics.effort * 0.85 + physics.velocity.abs() * 0.25))
                        .clamp(0.05, 1.45)
                })
                .unwrap_or(1.0);
            let speed = match animator.pose {
                CharacterPose::Walk => motion
                    .map(|value| 0.85 + (value.speed / 4.0).min(1.2))
                    .unwrap_or(1.0),
                CharacterPose::Run => motion
                    .map(|value| 0.85 + (value.speed / 7.0).min(1.1))
                    .unwrap_or(1.0),
                CharacterPose::BenchPress
                | CharacterPose::ChestPress
                | CharacterPose::LatPulldown
                | CharacterPose::SeatedRow
                | CharacterPose::ShoulderPress
                | CharacterPose::LateralRaise
                | CharacterPose::BicepCurl
                | CharacterPose::TricepPushdown
                | CharacterPose::TreadmillRun
                | CharacterPose::StationaryBike
                | CharacterPose::LegPress
                | CharacterPose::HackSquat
                | CharacterPose::SmithSquat
                | CharacterPose::LegExtension
                | CharacterPose::HipAdduction
                | CharacterPose::HamstringCurl
                | CharacterPose::Elliptical
                | CharacterPose::StairClimber
                | CharacterPose::SquatRack
                | CharacterPose::DumbbellSquat
                | CharacterPose::DumbbellCurl
                | CharacterPose::DumbbellPress => machine_speed,
                _ => 1.0,
            };
            active.set_speed(speed);
        }
    }
}

#[derive(Clone, Copy)]
struct IkWorldPose {
    translation: Vec3,
    rotation: Quat,
    scale: Vec3,
}

fn compose_ik_pose(parent: IkWorldPose, local: &Transform) -> IkWorldPose {
    IkWorldPose {
        translation: parent.translation + parent.rotation * (parent.scale * local.translation),
        rotation: parent.rotation * local.rotation,
        scale: parent.scale * local.scale,
    }
}

fn joint_world_pose(index: usize, rig_pose: IkWorldPose, locals: &[Transform]) -> IkWorldPose {
    if index == J_ROOT {
        return rig_pose;
    }
    let mut path = Vec::new();
    let mut current = Some(index);
    while let Some(joint) = current {
        if joint == J_ROOT {
            break;
        }
        path.push(joint);
        current = JOINT_PARENTS[joint];
    }
    path.reverse();

    path.into_iter()
        .fold(rig_pose, |parent, joint| compose_ik_pose(parent, &locals[joint]))
}

fn move_towards(current: f32, target: f32, amount: f32) -> f32 {
    if amount <= 0.0 || (target - current).abs() <= amount {
        target
    } else {
        current + (target - current).signum() * amount
    }
}

fn solve_two_bone_ik(
    start: Vec3,
    elbow: Vec3,
    hand: Vec3,
    target: Vec3,
    pole_vector: Vec3,
) -> Option<(Vec3, Vec3)> {
    let upper_length = start.distance(elbow);
    let lower_length = elbow.distance(hand);
    if upper_length < 0.0001 || lower_length < 0.0001 {
        return None;
    }

    let raw_direction = target - start;
    let raw_distance = raw_direction.length();
    if raw_distance < 0.0001 {
        return None;
    }
    let direction = raw_direction / raw_distance;
    let min_distance = (upper_length - lower_length).abs() + 0.0001;
    let max_distance = (upper_length + lower_length - 0.0001).max(min_distance);
    let distance = raw_distance.clamp(min_distance, max_distance);
    let target = start + direction * distance;

    // Pole vector: keep elbow pointing naturally (back/down relative to arm)
    let line_projection = (elbow - start).dot(direction);
    let mut bend = elbow - (start + direction * line_projection);
    if bend.length_squared() < 0.000001 {
        bend = pole_vector - direction * pole_vector.dot(direction);
        if bend.length_squared() < 0.000001 {
            bend = Vec3::Y.cross(direction);
            if bend.length_squared() < 0.000001 {
                bend = Vec3::Z.cross(direction);
            }
        }
    }
    let bend_direction = bend.normalize();
    let along = (upper_length.powi(2) - lower_length.powi(2) + distance.powi(2))
        / (2.0 * distance);
    let height = (upper_length.powi(2) - along.powi(2)).max(0.0).sqrt();
    let target_elbow = start + direction * along + bend_direction * height;
    Some((target_elbow, target))
}

fn solve_arm_rotations(
    shoulder_index: usize,
    upper_index: usize,
    lower_index: usize,
    hand_index: usize,
    target_pos: Vec3,
    target_rot: Quat,
    pole_vector: Vec3,
    world: &[IkWorldPose],
) -> Option<(Quat, Quat, Quat)> {
    let upper_start = world[upper_index].translation;
    let elbow = world[lower_index].translation;
    let hand = world[hand_index].translation;
    let shoulder_rot = world[shoulder_index].rotation;

    let (target_elbow, target_hand) = solve_two_bone_ik(upper_start, elbow, hand, target_pos, pole_vector)?;
    let current_upper_direction = (elbow - upper_start).normalize();
    let desired_upper_direction = (target_elbow - upper_start).normalize();
    let current_lower_direction = (hand - elbow).normalize();
    let desired_lower_direction = (target_hand - target_elbow).normalize();

    let desired_upper_world =
        Quat::from_rotation_arc(current_upper_direction, desired_upper_direction)
            * world[upper_index].rotation;
    let desired_lower_world =
        Quat::from_rotation_arc(current_lower_direction, desired_lower_direction)
            * world[lower_index].rotation;

    // Shoulder: rotate upper arm naturally toward target
    let upper_local = shoulder_rot.inverse() * desired_upper_world;
    // Forearm: relative rotation from upper arm
    let lower_local = desired_upper_world.inverse() * desired_lower_world;
    // Hand twist: align forearm end with grip rotation
    let hand_local = desired_lower_world.inverse() * target_rot;

    Some((upper_local, lower_local, hand_local))
}

fn grip_targets(
    machine: Entity,
    grips_q: &Query<(&MachineGripPoint, &GlobalTransform)>,
) -> Option<(Vec3, Vec3, Quat, Quat)> {
    let mut grips: Vec<(usize, Vec3, Quat)> = grips_q
        .iter()
        .filter(|(grip, _)| grip.machine == machine)
        .map(|(grip, transform)| {
            let world = transform.compute_transform();
            (grip.index, world.translation, world.rotation)
        })
        .collect();
    grips.sort_by_key(|(index, _, _)| *index);
    let first = grips.first()?;
    if grips.len() == 1 {
        let axis = first.2 * Vec3::X;
        let left = first.1 + axis * 0.18;
        let right = first.1 - axis * 0.18;
        Some((left, right, first.2, first.2))
    } else {
        Some((grips[1].1, first.1, grips[1].2, first.2))
    }
}

/// Aplica IK de dos huesos despuÃ©s de evaluar el clip de Bevy. El clip aporta
/// la intenciÃ³n corporal y esta capa corrige el extremo de cada brazo hacia el
/// agarre real, con suavizado de entrada y salida para evitar saltos.
fn apply_exercise_ik(
    time: Res<Time>,
    interaction: Res<MachineInteraction>,
    physics_q: Query<&MachinePhysicsState>,
    player_q: Query<Entity, With<Player>>,
    grips_q: Query<(&MachineGripPoint, &GlobalTransform)>,
    mut rigs_q: Query<(
        &CharacterRigJoints,
        &GlobalTransform,
        &Parent,
        &mut CharacterIkState,
    )>,
    mut transforms: ParamSet<(Query<&Transform>, Query<&mut Transform>)>,
) {
    let player = player_q.get_single().ok();
    let active_machine = interaction.using;
    let targets = active_machine.and_then(|machine| grip_targets(machine, &grips_q));
    let physics = active_machine.and_then(|machine| physics_q.get(machine).ok());

    // Pole vectors: elbows point backward relative to character facing
    let pole_left = Vec3::new(-0.5, -0.3, -1.0).normalize();
    let pole_right = Vec3::new(0.5, -0.3, -1.0).normalize();

    for (rig_joints, rig_global, parent, mut ik) in &mut rigs_q {
        let active = player.is_some_and(|player| parent.get() == player) && targets.is_some();
        // Snap IK weight instantly when attaching/detaching to avoid arm deformation
        ik.weight = if active { 1.0 } else { move_towards(ik.weight, 0.0, time.delta_seconds() * 4.0) };

        // Ease the IK blend so motion is smooth but snaps fully when engaged
        let w = if ik.weight > 0.999 { 1.0 } else { ik.weight * ik.weight * (3.0 - 2.0 * ik.weight) };

        if ik.weight < 0.001 {
            ik.contraction = move_towards(ik.contraction, 0.0, time.delta_seconds() * 4.0);
            continue;
        }
        if let Some((left_pos, right_pos, left_rot, right_rot)) = targets.filter(|_| active) {
            ik.left_target = left_pos;
            ik.right_target = right_pos;
            ik.left_rot = left_rot;
            ik.right_rot = right_rot;
        }

        let mut locals = {
            let local_q = transforms.p0();
            let Some(locals) = rig_joints
                .entities
                .iter()
                .map(|entity| local_q.get(*entity).ok().cloned())
                .collect::<Option<Vec<_>>>()
            else {
                continue;
            };
            locals
        };

        let rig_transform = rig_global.compute_transform();
        let rig_pose = IkWorldPose {
            translation: rig_transform.translation,
            rotation: rig_transform.rotation,
            scale: rig_transform.scale,
        };
        let mut world = Vec::with_capacity(rig_joints.entities.len());
        for index in 0..rig_joints.entities.len() {
            world.push(joint_world_pose(index, rig_pose, &locals));
        }

        let (effort, velocity, phase) = physics
            .map(|state| (state.effort, state.velocity, state.phase))
            .unwrap_or((0.0, 0.0, MachineExercisePhase::Rest));
        ik.contraction = move_towards(
            ik.contraction,
            if matches!(phase, MachineExercisePhase::Effort) {
                effort
            } else {
                0.0
            },
            time.delta_seconds() * 3.5,
        );
        if active {
            let breath_rate = 0.8 + effort * 1.8 + velocity.abs() * 0.5;
            ik.breath_phase = (ik.breath_phase + time.delta_seconds() * breath_rate * TAU)
                .rem_euclid(TAU);
            let breath_wave = ik.breath_phase.sin();
            let chest_breath = breath_wave * (0.006 + ik.contraction * 0.009);
            let chest = &mut locals[J_CHEST];
            chest.rotation = Quat::from_rotation_x(chest_breath) * chest.rotation;
            chest.scale = Vec3::splat(1.0 + ik.contraction * 0.006);
        }

        let left_hand = world[J_HAND_L].translation;
        let right_hand = world[J_HAND_R].translation;
        let left_rot_target = ik.left_rot;
        let right_rot_target = ik.right_rot;
        // IK muy sutil: solo corrección leve de posición de manos, sin tocar
        // hombro ni codo para preservar las animaciones de clip (más realistas).
        let hand_correction = 0.25;
        let left_target = left_hand.lerp(ik.left_target, hand_correction * w);
        let right_target = right_hand.lerp(ik.right_target, hand_correction * w);

        let left_rotations = solve_arm_rotations(
            J_SHOULDER_L,
            J_UPPER_ARM_L,
            J_LOWER_ARM_L,
            J_HAND_L,
            left_target,
            left_rot_target,
            pole_left,
            &world,
        );
        let right_rotations = solve_arm_rotations(
            J_SHOULDER_R,
            J_UPPER_ARM_R,
            J_LOWER_ARM_R,
            J_HAND_R,
            right_target,
            right_rot_target,
            pole_right,
            &world,
        );

        let mut local_q = transforms.p1();
        if let Some((upper, lower, hand)) = left_rotations {
            // Mezclar suavemente: 70% animación de clip, 30% corrección IK
            let blend = 0.30;
            if let Ok(mut transform) = local_q.get_mut(rig_joints.entities[J_UPPER_ARM_L]) {
                transform.rotation = transform.rotation.slerp(upper, blend);
            }
            if let Ok(mut transform) = local_q.get_mut(rig_joints.entities[J_LOWER_ARM_L]) {
                transform.rotation = transform.rotation.slerp(lower, blend);
            }
            if let Ok(mut transform) = local_q.get_mut(rig_joints.entities[J_HAND_L]) {
                transform.rotation = transform.rotation.slerp(hand, blend);
            }
        }
        if let Some((upper, lower, hand)) = right_rotations {
            let blend = 0.30;
            if let Ok(mut transform) = local_q.get_mut(rig_joints.entities[J_UPPER_ARM_R]) {
                transform.rotation = transform.rotation.slerp(upper, blend);
            }
            if let Ok(mut transform) = local_q.get_mut(rig_joints.entities[J_LOWER_ARM_R]) {
                transform.rotation = transform.rotation.slerp(lower, blend);
            }
            if let Ok(mut transform) = local_q.get_mut(rig_joints.entities[J_HAND_R]) {
                transform.rotation = transform.rotation.slerp(hand, blend);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Pruebas de funcionamiento de la generacion procedural
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skeleton_is_complete_and_bind_positions_are_consistent() {
        let profile = male_profile();
        let joints = build_joints(&profile);
        assert_eq!(joints.len(), JOINT_NAMES.len());

        let positions = compute_bind_positions(&joints);
        assert_eq!(positions.len(), JOINT_NAMES.len());
        assert_eq!(positions[J_ROOT], Vec3::ZERO);
        assert!(positions[J_HEAD].y > 1.4 && positions[J_HEAD].y < 1.85);
        assert!(positions[J_FOOT_L].y > 0.0);
        assert!(positions[J_FOOT_L].x > positions[J_FOOT_R].x);

        let female = build_joints(&female_profile());
        let female_positions = compute_bind_positions(&female);
        assert!(female_positions[J_HEAD].y < positions[J_HEAD].y);
        assert_eq!(female.len(), joints.len());
    }

    #[test]
    fn generated_meshes_are_skinned_with_normalized_weights() {
        let mesh = tube_mesh(
            Vec3::ZERO,
            Vec3::new(0.0, 1.0, 0.0),
            0.1,
            0.08,
            0.02,
            J_HIPS,
            J_SPINE,
            4,
            8,
        );
        let vertex_count = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().len();
        assert!(mesh.attribute(Mesh::ATTRIBUTE_NORMAL).is_some());
        assert!(mesh.attribute(Mesh::ATTRIBUTE_UV_0).is_some());
        assert_eq!(
            mesh.attribute(Mesh::ATTRIBUTE_JOINT_INDEX).unwrap().len(),
            vertex_count
        );

        match mesh.attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT).unwrap() {
            VertexAttributeValues::Float32x4(weights) => {
                assert_eq!(weights.len(), vertex_count);
                for weight in weights {
                    let total = weight[0] + weight[1] + weight[2] + weight[3];
                    assert!((total - 1.0).abs() < 1.0e-5);
                }
            }
            _ => panic!("pesos de skinning con formato inesperado"),
        }

        let head = ellipsoid_mesh(Vec3::Y, Vec3::new(0.1, 0.12, 0.11), J_HEAD, 6, 8, 0.12);
        assert!(head.attribute(Mesh::ATTRIBUTE_JOINT_INDEX).is_some());
        assert!(head.attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT).is_some());
    }

    #[test]
    fn all_animation_clips_are_generated() {
        let ids = joint_target_ids();
        assert_eq!(ids.len(), JOINT_NAMES.len());

        for clip in [
            idle_clip(&ids),
            walk_clip(&ids),
            run_clip(&ids),
            sit_clip(&ids),
            grab_clip(&ids),
            bench_press_clip(&ids),
            chest_press_clip(&ids),
            lat_pulldown_clip(&ids),
            seated_row_clip(&ids),
            shoulder_press_clip(&ids),
            lateral_raise_clip(&ids),
            bicep_curl_clip(&ids),
            tricep_pushdown_clip(&ids),
            stationary_bike_clip(&ids),
            leg_press_clip(&ids),
            leg_extension_clip(&ids),
            squat_rack_clip(&ids),
            dumbbell_squat_clip(&ids),
            dumbbell_curl_clip(&ids),
            dumbbell_press_clip(&ids),
        ] {
            assert!(clip.duration() > 0.0);
        }
    }

    #[test]
    fn two_bone_ik_reaches_a_reachable_grip_without_changing_bone_lengths() {
        let start = Vec3::ZERO;
        let elbow = Vec3::new(0.0, -0.27, 0.0);
        let hand = Vec3::new(0.0, -0.51, 0.0);
        let target = Vec3::new(0.18, -0.26, 0.12);
        let (target_elbow, target_hand) = solve_two_bone_ik(start, elbow, hand, target).unwrap();

        assert!((target_hand - target).length() < 0.0001);
        assert!((target_elbow.distance(start) - elbow.distance(start)).abs() < 0.0001);
        assert!((target_hand.distance(target_elbow) - hand.distance(elbow)).abs() < 0.0001);
    }

    #[test]
    fn reference_positions_match_center_gym() {
        assert_eq!(MALE_START_POSITION.x, -1.5);
        assert_eq!(FEMALE_START_POSITION.x, 1.5);
    }
}

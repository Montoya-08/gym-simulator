//! Personajes humanos 3D del gimnasio.
//!
//! Este modulo genera modelos humanos de alta calidad directamente en Rust:
//! - anatomia atletica de estilo cartoon (masculina y femenina),
//! - ropa deportiva con materiales PBR y texturas procedurales,
//! - esqueleto humano real (`SkinnedMesh` + `AnimationTarget`),
//! - clips de animacion creados en tiempo de ejecucion:
//!   reposo, caminar, correr, sentarse, agarrar y usar maquina,
//! - seleccion de genero en caliente con la tecla `C`.
//!
//! Referencia visual actual: `assets/reference/cartoon-gym-workout.jpg`.
//! De ella se toman la paleta cartoon (piel calida, azul, rosa/rojo,
//! amarillo de acento) y las proporciones redondeadas. Las posiciones
//! iniciales x = -1.5 y x = +1.5 se conservan del prototipo `gym3d.html`.
//!
//! El ancla `ImportedModelsRoot` de `gym.rs` se mantiene intacta: si en el
//! futuro se colocan modelos glTF/GLB de referencia en `assets/models`, este
//! modulo puede alternar entre la malla procedural y esos modelos sin tocar
//! los sistemas de movimiento, camara ni iluminacion.

use std::time::Duration;

use bevy::animation::prelude::AnimationTransitions;
use bevy::animation::{AnimationTarget, AnimationTargetId};
use bevy::prelude::*;
use bevy::render::mesh::skinning::{SkinnedMesh, SkinnedMeshInverseBindposes};
use bevy::render::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::render::render_asset::RenderAssetUsages;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::render::texture::ImageSampler;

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

/// Posiciones iniciales tomadas de `gym3d.html`.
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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CharacterGender {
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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CharacterPose {
    Idle,
    Walk,
    Run,
    Sit,
    Grab,
    Machine,
}

impl CharacterPose {
    fn index(self) -> usize {
        match self {
            CharacterPose::Idle => 0,
            CharacterPose::Walk => 1,
            CharacterPose::Run => 2,
            CharacterPose::Sit => 3,
            CharacterPose::Grab => 4,
            CharacterPose::Machine => 5,
        }
    }
}

/// Seleccion actual de genero y pose forzada por el usuario.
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

/// Raiz transformable de cada personaje. El que ademas tiene `Player` es el
/// personaje controlable; el otro permanece como personaje de referencia.
#[derive(Component)]
pub struct CharacterAvatar {
    pub gender: CharacterGender,
}

/// Marcador de cualquier malla/hueso que pertenece al personaje actual.
#[derive(Component)]
pub struct CharacterPart;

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
    nodes: [AnimationNodeIndex; 6],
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
                    play_character_animation,
                    swap_character_system,
                ),
            );
    }
}

// ---------------------------------------------------------------------------
// Perfiles anatomico y materiales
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
    shirt_color: Color,
    shorts_color: Color,
    shoe_color: Color,
    accent_color: Color,
}

fn male_profile() -> CharacterProfile {
    CharacterProfile {
        hip_y: 0.92,
        spine_len: 0.22,
        chest_len: 0.28,
        neck_len: 0.20,
        head_offset: 0.13,
        shoulder_x: 0.21,
        shoulder_y: 0.12,
        arm_outset: 0.10,
        upper_arm_len: 0.30,
        forearm_len: 0.27,
        hip_width: 0.10,
        thigh_len: 0.43,
        shin_len: 0.42,
        foot_len: 0.14,
        waist_radius: (0.165, 0.115),
        chest_radius: (0.225, 0.135),
        pelvis_radius: (0.195, 0.135),
        head_radius: (0.118, 0.150, 0.128),
        upper_arm_radius: 0.068,
        forearm_radius: 0.052,
        thigh_radius: 0.098,
        calf_radius: 0.070,
        foot_radius: (0.078, 0.045, 0.145),
        // Paleta cartoon de `cartoon-gym-workout.jpg`: piel calida, camiseta
        // azul, pantalon azul oscuro y acento amarillo.
        skin_color: Color::srgb(0.722, 0.490, 0.380),
        hair_color: Color::srgb(0.133, 0.133, 0.133),
        shirt_color: Color::srgb(0.180, 0.486, 0.722),
        shorts_color: Color::srgb(0.149, 0.212, 0.310),
        shoe_color: Color::srgb(0.933, 0.933, 0.933),
        accent_color: Color::srgb(1.0, 0.710, 0.259),
    }
}

fn female_profile() -> CharacterProfile {
    CharacterProfile {
        hip_y: 0.86,
        spine_len: 0.20,
        chest_len: 0.25,
        neck_len: 0.18,
        head_offset: 0.12,
        shoulder_x: 0.17,
        shoulder_y: 0.11,
        arm_outset: 0.06,
        upper_arm_len: 0.27,
        forearm_len: 0.25,
        hip_width: 0.085,
        thigh_len: 0.40,
        shin_len: 0.39,
        foot_len: 0.12,
        waist_radius: (0.135, 0.105),
        chest_radius: (0.190, 0.120),
        pelvis_radius: (0.190, 0.125),
        head_radius: (0.108, 0.135, 0.118),
        upper_arm_radius: 0.052,
        forearm_radius: 0.042,
        thigh_radius: 0.085,
        calf_radius: 0.060,
        foot_radius: (0.067, 0.040, 0.122),
        // Misma piel y pantalon/calzado; camiseta rosa y acento coral para
        // la variante femenina, segun la referencia cartoon.
        skin_color: Color::srgb(0.722, 0.490, 0.380),
        hair_color: Color::srgb(0.188, 0.090, 0.055),
        shirt_color: Color::srgb(0.851, 0.310, 0.440),
        shorts_color: Color::srgb(0.149, 0.212, 0.310),
        shoe_color: Color::srgb(0.933, 0.933, 0.933),
        accent_color: Color::srgb(1.0, 0.540, 0.500),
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
    shirt: Handle<StandardMaterial>,
    shorts: Handle<StandardMaterial>,
    shoe: Handle<StandardMaterial>,
    sole: Handle<StandardMaterial>,
    eye_white: Handle<StandardMaterial>,
    eye_dark: Handle<StandardMaterial>,
    accent: Handle<StandardMaterial>,
}

fn create_material_set(
    materials: &mut ResMut<Assets<StandardMaterial>>,
    profile: &CharacterProfile,
    textures: &CharacterTextures,
) -> CharacterMaterialSet {
    CharacterMaterialSet {
        skin: make_material(materials, profile.skin_color, &textures.skin, 0.72, 0.0),
        hair: make_material(materials, profile.hair_color, &textures.fabric, 0.55, 0.0),
        shirt: make_material(materials, profile.shirt_color, &textures.fabric, 0.78, 0.0),
        shorts: make_material(materials, profile.shorts_color, &textures.fabric, 0.82, 0.0),
        shoe: make_material(materials, profile.shoe_color, &textures.rubber, 0.62, 0.0),
        sole: make_material(
            materials,
            Color::srgb(0.10, 0.10, 0.12),
            &textures.rubber,
            0.94,
            0.0,
        ),
        eye_white: make_material(materials, Color::srgb(0.96, 0.96, 0.94), &textures.skin, 0.35, 0.0),
        eye_dark: make_material(materials, Color::srgb(0.04, 0.04, 0.05), &textures.skin, 0.35, 0.0),
        accent: make_material(materials, profile.accent_color, &textures.fabric, 0.65, 0.02),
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
        // Las mallas procedurales son cerradas, pero desactivar el culling
        // evita huecos visibles en articulaciones muy dobladas.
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
            let noise = (hash_noise(x, y) % 16) as i32 - 8;
            let value = match kind {
                TextureKind::Fabric => {
                    let thread = if (x / 3 + y / 3) % 2 == 0 { 10 } else { -10 };
                    218 + thread + noise / 2
                }
                TextureKind::Skin => 242 + noise / 3,
                TextureKind::Rubber => 178 + noise * 2,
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
    // El proyecto usa `ImagePlugin::default_nearest`; las texturas de piel y
    // tejido se ven mejor con filtrado lineal.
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
        Vec3::new(0.02, -profile.upper_arm_len, 0.0),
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
        Vec3::new(-0.02, -profile.upper_arm_len, 0.0),
    );
    push(
        "HandR",
        Some(J_LOWER_ARM_R),
        Vec3::new(0.0, -profile.forearm_len, 0.0),
    );

    push(
        "ThighL",
        Some(J_HIPS),
        Vec3::new(profile.hip_width, -0.06, 0.0),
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
        Vec3::new(-profile.hip_width, -0.06, 0.0),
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
// Generacion de mallas skinneadas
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

/// Malla tubular con pesos suaves entre dos huesos. Se usa para torsos,
/// brazos, piernas, mangas, calcetines y demas prendas.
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
    let direction = (end - start).normalize();
    let helper = if direction.abs().dot(Vec3::Y) > 0.9 {
        Vec3::X
    } else {
        Vec3::Y
    };
    let right = direction.cross(helper).normalize();
    let up = direction.cross(right).normalize();

    let mut positions = Vec::with_capacity((rings + 1) * sides + 2);
    let mut normals = Vec::with_capacity(positions.capacity());
    let mut uvs = Vec::with_capacity(positions.capacity());
    let mut joints = Vec::with_capacity(positions.capacity());
    let mut weights = Vec::with_capacity(positions.capacity());
    let mut indices = Vec::with_capacity(rings * sides * 6 + sides * 6);

    for ring in 0..=rings {
        let t = ring as f32 / rings as f32;
        let center = start.lerp(end, t);
        let radius = radius_start * (1.0 - t)
            + radius_end * t
            + bulge * (std::f32::consts::PI * t).sin();
        let blend = smoothstep(0.25, 0.85, t);
        for side in 0..sides {
            let theta = std::f32::consts::TAU * side as f32 / sides as f32;
            let radial = right * theta.cos() + up * theta.sin();
            positions.push((center + radial * radius).to_array());
            normals.push(radial.to_array());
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

    // Tapa inferior.
    let bottom_center = positions.len() as u16;
    positions.push(start.to_array());
    normals.push((-direction).to_array());
    uvs.push([0.5, 0.0]);
    joints.push([joint_start as u16, 0, 0, 0]);
    weights.push([1.0, 0.0, 0.0, 0.0]);
    for side in 0..sides {
        indices.extend([
            bottom_center,
            ((side + 1) % sides) as u16,
            side as u16,
        ]);
    }

    // Tapa superior.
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

/// Elipsoide skinneado de un solo hueso. Se usa para cabeza, manos, pies,
/// orejas, ojos y articulaciones.
fn ellipsoid_mesh(
    center: Vec3,
    radii: Vec3,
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
        let phi = std::f32::consts::PI * ring as f32 / rings as f32;
        let y = phi.cos() * radii.y;
        let horizontal = phi.sin();
        let jaw = 1.0 - jaw_taper * ((-y / radii.y).max(0.0));
        for side in 0..sides {
            let theta = std::f32::consts::TAU * side as f32 / sides as f32;
            let x = theta.cos() * radii.x * horizontal * jaw;
            let z = theta.sin() * radii.z * horizontal * jaw;
            let point = center + Vec3::new(x, y, z);
            positions.push(point.to_array());
            let normal = Vec3::new(
                x / (radii.x * radii.x),
                y / (radii.y * radii.y),
                z / (radii.z * radii.z),
            )
            .normalize();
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

    // Torso y ropa deportiva.
    part(
        "ShirtWaist",
        tube_mesh(
            hips + Vec3::new(0.0, 0.02, 0.0),
            spine,
            profile.waist_radius.0,
            profile.waist_radius.0 * 1.06,
            0.012,
            J_HIPS,
            J_SPINE,
            10,
            18,
        ),
        mats.shirt.clone(),
    );
    part(
        "ShirtChest",
        tube_mesh(
            spine,
            chest,
            profile.waist_radius.0 * 1.06,
            profile.chest_radius.0,
            0.02,
            J_SPINE,
            J_CHEST,
            12,
            18,
        ),
        mats.shirt.clone(),
    );
    part(
        "WaistBand",
        tube_mesh(
            hips + Vec3::new(0.0, -0.02, 0.0),
            hips + Vec3::new(0.0, 0.04, 0.0),
            profile.waist_radius.0 * 1.09,
            profile.waist_radius.0 * 1.09,
            0.0,
            J_HIPS,
            J_HIPS,
            2,
            18,
        ),
        mats.accent.clone(),
    );
    part(
        "ShortsPelvis",
        tube_mesh(
            hips + Vec3::new(0.0, -0.14, 0.0),
            hips + Vec3::new(0.0, 0.06, 0.0),
            profile.pelvis_radius.0,
            profile.pelvis_radius.0,
            0.015,
            J_HIPS,
            J_HIPS,
            8,
            18,
        ),
        mats.shorts.clone(),
    );
    part(
        "Neck",
        tube_mesh(
            chest,
            neck,
            0.055,
            0.050,
            0.0,
            J_CHEST,
            J_NECK,
            6,
            14,
        ),
        mats.skin.clone(),
    );

    // Brazos, hombros y manos.
    for (shoulder, upper, lower, hand, suffix) in [
        (J_SHOULDER_L, J_UPPER_ARM_L, J_LOWER_ARM_L, J_HAND_L, "L"),
        (J_SHOULDER_R, J_UPPER_ARM_R, J_LOWER_ARM_R, J_HAND_R, "R"),
    ] {
        let shoulder_pos = p(shoulder);
        let upper_pos = p(upper);
        let lower_pos = p(lower);
        let hand_pos = p(hand);

        part(
            &format!("ShoulderCap{}", suffix),
            ellipsoid_mesh(
                shoulder_pos,
                Vec3::new(profile.chest_radius.0 * 0.42, 0.09, 0.10),
                shoulder,
                10,
                14,
                0.0,
            ),
            mats.shirt.clone(),
        );
        part(
            &format!("UpperArm{}", suffix),
            tube_mesh(
                upper_pos,
                lower_pos,
                profile.upper_arm_radius,
                profile.upper_arm_radius * 0.85,
                profile.upper_arm_radius * 0.22,
                upper,
                lower,
                12,
                14,
            ),
            mats.skin.clone(),
        );
        part(
            &format!("Sleeve{}", suffix),
            tube_mesh(
                upper_pos,
                lerp_point(upper_pos, lower_pos, 0.38),
                profile.upper_arm_radius + 0.014,
                profile.upper_arm_radius + 0.008,
                0.006,
                upper,
                lower,
                6,
                14,
            ),
            mats.shirt.clone(),
        );
        part(
            &format!("Elbow{}", suffix),
            ellipsoid_mesh(
                lower_pos,
                Vec3::new(profile.forearm_radius * 1.12, profile.forearm_radius * 1.12, profile.forearm_radius * 1.12),
                lower,
                10,
                14,
                0.0,
            ),
            mats.skin.clone(),
        );
        part(
            &format!("Forearm{}", suffix),
            tube_mesh(
                lower_pos,
                hand_pos,
                profile.forearm_radius,
                profile.forearm_radius * 0.72,
                profile.forearm_radius * 0.18,
                lower,
                hand,
                12,
                14,
            ),
            mats.skin.clone(),
        );
        part(
            &format!("WristBand{}", suffix),
            tube_mesh(
                lerp_point(lower_pos, hand_pos, 0.74),
                lerp_point(lower_pos, hand_pos, 0.92),
                profile.forearm_radius * 0.82,
                profile.forearm_radius * 0.80,
                0.0,
                lower,
                hand,
                4,
                14,
            ),
            mats.accent.clone(),
        );
        part(
            &format!("Hand{}", suffix),
            ellipsoid_mesh(
                hand_pos + Vec3::new(0.0, -0.035, 0.01),
                Vec3::new(profile.forearm_radius * 0.92, 0.078, 0.046),
                hand,
                10,
                14,
                0.0,
            ),
            mats.skin.clone(),
        );
    }

    // Piernas, pantalones cortos y calzado.
    for (thigh, shin, foot, toe, suffix) in [
        (J_THIGH_L, J_SHIN_L, J_FOOT_L, J_TOE_L, "L"),
        (J_THIGH_R, J_SHIN_R, J_FOOT_R, J_TOE_R, "R"),
    ] {
        let thigh_pos = p(thigh);
        let shin_pos = p(shin);
        let foot_pos = p(foot);

        part(
            &format!("Thigh{}", suffix),
            tube_mesh(
                thigh_pos,
                shin_pos,
                profile.thigh_radius,
                profile.thigh_radius * 0.74,
                profile.thigh_radius * 0.24,
                thigh,
                shin,
                14,
                16,
            ),
            mats.skin.clone(),
        );
        part(
            &format!("ShortsLeg{}", suffix),
            tube_mesh(
                thigh_pos + Vec3::new(0.0, 0.02, 0.0),
                lerp_point(thigh_pos, shin_pos, 0.40),
                profile.thigh_radius + 0.016,
                profile.thigh_radius * 0.92 + 0.010,
                0.012,
                thigh,
                shin,
                8,
                16,
            ),
            mats.shorts.clone(),
        );
        part(
            &format!("Knee{}", suffix),
            ellipsoid_mesh(
                shin_pos,
                Vec3::new(profile.calf_radius * 1.08, profile.calf_radius * 1.08, profile.calf_radius * 1.08),
                shin,
                10,
                14,
                0.0,
            ),
            mats.skin.clone(),
        );
        part(
            &format!("Calf{}", suffix),
            tube_mesh(
                shin_pos,
                foot_pos,
                profile.calf_radius,
                profile.calf_radius * 0.66,
                profile.calf_radius * 0.26,
                shin,
                foot,
                12,
                14,
            ),
            mats.skin.clone(),
        );
        part(
            &format!("Sock{}", suffix),
            tube_mesh(
                lerp_point(shin_pos, foot_pos, 0.68),
                lerp_point(shin_pos, foot_pos, 0.94),
                profile.calf_radius * 0.74,
                profile.calf_radius * 0.70,
                0.0,
                shin,
                foot,
                5,
                14,
            ),
            mats.accent.clone(),
        );
        part(
            &format!("Shoe{}", suffix),
            ellipsoid_mesh(
                foot_pos + Vec3::new(0.0, -0.01, 0.035),
                Vec3::new(profile.foot_radius.0, profile.foot_radius.1, profile.foot_radius.2),
                foot,
                12,
                16,
                0.0,
            ),
            mats.shoe.clone(),
        );
        part(
            &format!("Sole{}", suffix),
            ellipsoid_mesh(
                foot_pos + Vec3::new(0.0, -0.040, 0.035),
                Vec3::new(profile.foot_radius.0 * 1.03, 0.016, profile.foot_radius.2 * 1.04),
                foot,
                10,
                16,
                0.0,
            ),
            mats.sole.clone(),
        );
        // El hueso del dedo se mantiene riggeado aunque no tenga malla propia;
        // esto deja la puerta abierta a animaciones de pie mas detalladas.
        let _ = toe;
    }

    // Cabeza, cabello y detalles faciales.
    let (hx, hy, hz) = (
        profile.head_radius.0,
        profile.head_radius.1,
        profile.head_radius.2,
    );
    part(
        "Head",
        ellipsoid_mesh(head, Vec3::new(hx, hy, hz), J_HEAD, 18, 20, 0.18),
        mats.skin.clone(),
    );
    part(
        "HairCap",
        ellipsoid_mesh(
            head + Vec3::new(0.0, hy * 0.18, -hz * 0.10),
            Vec3::new(hx * 1.04, hy * 0.80, hz * 1.00),
            J_HEAD,
            14,
            18,
            0.0,
        ),
        mats.hair.clone(),
    );
    if gender == CharacterGender::Female {
        part(
            "Ponytail",
            ellipsoid_mesh(
                head + Vec3::new(0.0, -hy * 0.55, -hz * 0.92),
                Vec3::new(hx * 0.55, hy * 0.85, hz * 0.46),
                J_HEAD,
                14,
                14,
                0.0,
            ),
            mats.hair.clone(),
        );
    }
    for (side, sign) in [("L", 1.0), ("R", -1.0)] {
        part(
            &format!("Ear{}", side),
            ellipsoid_mesh(
                head + Vec3::new(sign * hx * 0.98, -hy * 0.05, 0.0),
                Vec3::new(0.018, 0.034, 0.016),
                J_HEAD,
                8,
                12,
                0.0,
            ),
            mats.skin.clone(),
        );
        part(
            &format!("EyeWhite{}", side),
            ellipsoid_mesh(
                head + Vec3::new(sign * hx * 0.42, hy * 0.12, hz * 0.87),
                Vec3::new(0.029, 0.020, 0.014),
                J_HEAD,
                8,
                12,
                0.0,
            ),
            mats.eye_white.clone(),
        );
        part(
            &format!("Pupil{}", side),
            ellipsoid_mesh(
                head + Vec3::new(sign * hx * 0.42, hy * 0.12, hz * 0.965),
                Vec3::new(0.014, 0.014, 0.007),
                J_HEAD,
                8,
                12,
                0.0,
            ),
            mats.eye_dark.clone(),
        );
        part(
            &format!("Brow{}", side),
            ellipsoid_mesh(
                head + Vec3::new(sign * hx * 0.43, hy * 0.32, hz * 0.90),
                Vec3::new(0.030, 0.008, 0.010),
                J_HEAD,
                8,
                12,
                0.0,
            ),
            mats.hair.clone(),
        );
    }
    part(
        "Nose",
        ellipsoid_mesh(
            head + Vec3::new(0.0, -hy * 0.08, hz * 0.94),
            Vec3::new(0.021, 0.030, 0.030),
            J_HEAD,
            10,
            12,
            0.0,
        ),
        mats.skin.clone(),
    );
    part(
        "Mouth",
        ellipsoid_mesh(
            head + Vec3::new(0.0, -hy * 0.46, hz * 0.94),
            Vec3::new(0.028, 0.006, 0.007),
            J_HEAD,
            8,
            12,
            0.0,
        ),
        mats.eye_dark.clone(),
    );

    parts
}

// ---------------------------------------------------------------------------
// Animaciones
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

    fn translation(&mut self, joint: usize, times: &[f32], positions: Vec<Vec3>) {
        self.curves[joint] = Some(VariableCurve {
            keyframe_timestamps: times.to_vec(),
            keyframes: Keyframes::Translation(positions),
            interpolation: Interpolation::Linear,
        });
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

fn idle_clip(ids: &[AnimationTargetId]) -> AnimationClip {
    let mut builder = ClipBuilder::new();
    let times = [0.0, 1.0, 2.0];
    builder.translation(
        J_ROOT,
        &times,
        vec![Vec3::ZERO, Vec3::new(0.0, 0.012, 0.0), Vec3::ZERO],
    );
    builder.rotation(J_CHEST, &times, vec![Quat::IDENTITY, rx(0.018), Quat::IDENTITY]);
    let head_times = [0.0, 2.0, 4.0];
    builder.rotation(J_HEAD, &head_times, vec![ry(-0.025), ry(0.025), ry(-0.025)]);
    builder.rotation(
        J_UPPER_ARM_L,
        &head_times,
        vec![rx(0.02), rx(-0.02), rx(0.02)],
    );
    builder.rotation(
        J_UPPER_ARM_R,
        &head_times,
        vec![rx(-0.02), rx(0.02), rx(-0.02)],
    );
    builder.build(ids)
}

fn walk_clip(ids: &[AnimationTargetId]) -> AnimationClip {
    let mut builder = ClipBuilder::new();
    let t = [0.0, 0.25, 0.5, 0.75, 1.0];
    builder.translation(
        J_ROOT,
        &t,
        vec![
            Vec3::ZERO,
            Vec3::new(0.0, 0.020, 0.0),
            Vec3::ZERO,
            Vec3::new(0.0, 0.020, 0.0),
            Vec3::ZERO,
        ],
    );
    builder.rotation(J_HIPS, &t, vec![ry(0.0), ry(0.06), ry(0.0), ry(-0.06), ry(0.0)]);
    builder.rotation(
        J_CHEST,
        &t,
        vec![ry(0.0), ry(-0.05), ry(0.0), ry(0.05), ry(0.0)],
    );
    builder.rotation(
        J_THIGH_L,
        &t,
        vec![rx(0.0), rx(-0.52), rx(0.0), rx(0.52), rx(0.0)],
    );
    builder.rotation(
        J_THIGH_R,
        &t,
        vec![rx(0.0), rx(0.52), rx(0.0), rx(-0.52), rx(0.0)],
    );
    builder.rotation(
        J_SHIN_L,
        &t,
        vec![rx(0.10), rx(0.20), rx(0.10), rx(0.62), rx(0.10)],
    );
    builder.rotation(
        J_SHIN_R,
        &t,
        vec![rx(0.10), rx(0.62), rx(0.10), rx(0.20), rx(0.10)],
    );
    builder.rotation(
        J_FOOT_L,
        &t,
        vec![rx(0.0), rx(-0.14), rx(0.0), rx(0.10), rx(0.0)],
    );
    builder.rotation(
        J_FOOT_R,
        &t,
        vec![rx(0.0), rx(0.10), rx(0.0), rx(-0.14), rx(0.0)],
    );
    builder.rotation(
        J_UPPER_ARM_L,
        &t,
        vec![rx(0.0), rx(0.42), rx(0.0), rx(-0.42), rx(0.0)],
    );
    builder.rotation(
        J_UPPER_ARM_R,
        &t,
        vec![rx(0.0), rx(-0.42), rx(0.0), rx(0.42), rx(0.0)],
    );
    builder.rotation(
        J_LOWER_ARM_L,
        &t,
        vec![rx(0.24), rx(0.32), rx(0.24), rx(0.18), rx(0.24)],
    );
    builder.rotation(
        J_LOWER_ARM_R,
        &t,
        vec![rx(0.24), rx(0.18), rx(0.24), rx(0.32), rx(0.24)],
    );
    builder.build(ids)
}

fn run_clip(ids: &[AnimationTargetId]) -> AnimationClip {
    let mut builder = ClipBuilder::new();
    let t = [0.0, 0.175, 0.35, 0.525, 0.7];
    builder.translation(
        J_ROOT,
        &t,
        vec![
            Vec3::ZERO,
            Vec3::new(0.0, 0.055, 0.0),
            Vec3::new(0.0, -0.010, 0.0),
            Vec3::new(0.0, 0.055, 0.0),
            Vec3::ZERO,
        ],
    );
    builder.rotation(J_CHEST, &t, vec![rx(0.18); 5]);
    builder.rotation(J_HIPS, &t, vec![ry(0.0), ry(0.10), ry(0.0), ry(-0.10), ry(0.0)]);
    builder.rotation(
        J_THIGH_L,
        &t,
        vec![rx(0.0), rx(-0.88), rx(0.0), rx(0.86), rx(0.0)],
    );
    builder.rotation(
        J_THIGH_R,
        &t,
        vec![rx(0.0), rx(0.86), rx(0.0), rx(-0.88), rx(0.0)],
    );
    builder.rotation(
        J_SHIN_L,
        &t,
        vec![rx(0.18), rx(0.35), rx(0.20), rx(1.10), rx(0.18)],
    );
    builder.rotation(
        J_SHIN_R,
        &t,
        vec![rx(0.18), rx(1.10), rx(0.20), rx(0.35), rx(0.18)],
    );
    builder.rotation(
        J_UPPER_ARM_L,
        &t,
        vec![rx(0.0), rx(0.82), rx(0.0), rx(-0.82), rx(0.0)],
    );
    builder.rotation(
        J_UPPER_ARM_R,
        &t,
        vec![rx(0.0), rx(-0.82), rx(0.0), rx(0.82), rx(0.0)],
    );
    builder.rotation(J_LOWER_ARM_L, &t, vec![rx(0.75); 5]);
    builder.rotation(J_LOWER_ARM_R, &t, vec![rx(0.75); 5]);
    builder.build(ids)
}

fn sit_clip(ids: &[AnimationTargetId]) -> AnimationClip {
    let mut builder = ClipBuilder::new();
    let t = [0.0, 0.6, 1.2];
    let seated_root = Vec3::new(0.0, -0.42, -0.10);
    builder.translation(
        J_ROOT,
        &t,
        vec![seated_root, seated_root + Vec3::Y * 0.008, seated_root],
    );
    builder.rotation(J_CHEST, &t, vec![rx(0.05), rx(0.04), rx(0.05)]);
    builder.rotation(J_THIGH_L, &t, vec![rx(-1.45); 3]);
    builder.rotation(J_THIGH_R, &t, vec![rx(-1.45); 3]);
    builder.rotation(J_SHIN_L, &t, vec![rx(1.45); 3]);
    builder.rotation(J_SHIN_R, &t, vec![rx(1.45); 3]);
    builder.rotation(J_FOOT_L, &t, vec![rx(0.10); 3]);
    builder.rotation(J_FOOT_R, &t, vec![rx(0.10); 3]);
    builder.rotation(J_UPPER_ARM_L, &t, vec![rx(-0.70); 3]);
    builder.rotation(J_UPPER_ARM_R, &t, vec![rx(-0.70); 3]);
    builder.rotation(J_LOWER_ARM_L, &t, vec![rx(-0.40); 3]);
    builder.rotation(J_LOWER_ARM_R, &t, vec![rx(-0.40); 3]);
    builder.build(ids)
}

fn grab_clip(ids: &[AnimationTargetId]) -> AnimationClip {
    let mut builder = ClipBuilder::new();
    let t = [0.0, 0.25, 0.60, 0.95, 1.2];
    builder.rotation(J_CHEST, &t, vec![rx(0.0), rx(0.08), rx(0.08), rx(0.03), rx(0.0)]);
    builder.rotation(
        J_UPPER_ARM_R,
        &t,
        vec![rx(0.0), rx(-1.25), rx(-1.20), rx(-0.35), rx(0.0)],
    );
    builder.rotation(
        J_LOWER_ARM_R,
        &t,
        vec![rx(0.20), rx(-0.65), rx(-0.70), rx(-0.15), rx(0.20)],
    );
    builder.rotation(
        J_HAND_R,
        &t,
        vec![Quat::IDENTITY, rx(-0.30), rx(-0.30), rx(0.0), Quat::IDENTITY],
    );
    builder.rotation(
        J_UPPER_ARM_L,
        &t,
        vec![rx(0.0), rx(0.12), rx(0.12), rx(0.05), rx(0.0)],
    );
    builder.build(ids)
}

fn machine_clip(ids: &[AnimationTargetId]) -> AnimationClip {
    let mut builder = ClipBuilder::new();
    let t = [0.0, 0.30, 0.60, 0.90, 1.2];
    let seated_root = Vec3::new(0.0, -0.42, -0.08);
    builder.translation(J_ROOT, &t, vec![seated_root; 5]);
    builder.rotation(J_THIGH_L, &t, vec![rx(-1.45); 5]);
    builder.rotation(J_THIGH_R, &t, vec![rx(-1.45); 5]);
    builder.rotation(J_SHIN_L, &t, vec![rx(1.45); 5]);
    builder.rotation(J_SHIN_R, &t, vec![rx(1.45); 5]);
    builder.rotation(J_CHEST, &t, vec![rx(0.06); 5]);
    builder.rotation(
        J_UPPER_ARM_L,
        &t,
        vec![rx(-0.90), rx(-0.40), rx(-0.90), rx(-0.40), rx(-0.90)],
    );
    builder.rotation(
        J_UPPER_ARM_R,
        &t,
        vec![rx(-0.90), rx(-0.40), rx(-0.90), rx(-0.40), rx(-0.90)],
    );
    builder.rotation(
        J_LOWER_ARM_L,
        &t,
        vec![rx(-0.50), rx(-0.10), rx(-0.50), rx(-0.10), rx(-0.50)],
    );
    builder.rotation(
        J_LOWER_ARM_R,
        &t,
        vec![rx(-0.50), rx(-0.10), rx(-0.50), rx(-0.10), rx(-0.50)],
    );
    builder.build(ids)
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
        machine_clip(&ids),
    ];

    let mut graph = AnimationGraph::new();
    let mut nodes = [AnimationNodeIndex::default(); 6];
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
// Spawn de los dos personajes y cambio de control
// ---------------------------------------------------------------------------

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

    // Raiz del esqueleto: hija de la raiz del personaje, por lo que hereda
    // posicion y orientacion sin interferir con el sistema de movimiento.
    let rig = commands
        .spawn((
            CharacterRig,
            Name::new(format!("{}Rig", gender.label())),
            SpatialBundle::default(),
            animation.graph.clone(),
            AnimationPlayer::default(),
            AnimationTransitions::new(),
            CharacterAnimator::default(),
        ))
        .id();

    // Bevy requiere que `AnimationTarget::player` apunte a la entidad con
    // `AnimationPlayer`; la raiz se auto-referencia, el resto al rig.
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

/// Crea una sola vez los dos avatares de `gym3d.html`: hombre en x = -1.5
/// (controlable por defecto) y mujer en x = +1.5 (personaje de referencia).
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
    info!("Personajes cargados: masculino y femenino (estilo cartoon-gym-workout)");
}

/// `C` transfiere el componente `Player` al otro avatar. No se destruye
/// ningun personaje: ambos siguen en escena y conservan su animacion.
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

fn character_input(mut selection: ResMut<CharacterSelection>, keys: Res<ButtonInput<KeyCode>>) {
    if keys.just_pressed(KeyCode::KeyC) {
        selection.gender = match selection.gender {
            CharacterGender::Male => CharacterGender::Female,
            CharacterGender::Female => CharacterGender::Male,
        };
        selection.gender_changed = true;
    }

    if keys.just_pressed(KeyCode::Digit1) {
        selection.forced_pose = Some(CharacterPose::Idle);
    }
    if keys.just_pressed(KeyCode::Digit2) {
        selection.forced_pose = Some(CharacterPose::Walk);
    }
    if keys.just_pressed(KeyCode::Digit3) {
        selection.forced_pose = Some(CharacterPose::Run);
    }
    if keys.just_pressed(KeyCode::Digit4) {
        selection.forced_pose = Some(CharacterPose::Sit);
    }
    if keys.just_pressed(KeyCode::Digit5) {
        selection.forced_pose = Some(CharacterPose::Grab);
    }
    if keys.just_pressed(KeyCode::Digit6) {
        selection.forced_pose = Some(CharacterPose::Machine);
    }

    // El movimiento real siempre tiene prioridad sobre las poses de prueba.
    if keys.pressed(KeyCode::KeyW)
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
            // El avatar no controlado permanece en reposo dentro del gimnasio.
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

fn play_character_animation(
    animation: Res<CharacterAnimationAssets>,
    motion_q: Query<&CharacterMotion>,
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
                .play(&mut player, node, Duration::from_millis(220))
                .repeat();
            animator.changed = false;
        }

        let motion = motion_q.get(parent.get()).ok();
        if let Some(active) = player.animation_mut(node) {
            let speed = match animator.pose {
                CharacterPose::Walk => motion
                    .map(|value| 0.80 + (value.speed / 4.0).min(1.2))
                    .unwrap_or(1.0),
                CharacterPose::Run => motion
                    .map(|value| 0.85 + (value.speed / 7.0).min(1.1))
                    .unwrap_or(1.0),
                _ => 1.0,
            };
            active.set_speed(speed);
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
        assert!((positions[J_HEAD].y - 1.75).abs() < 0.01);
        assert!(positions[J_FOOT_L].y > 0.0);
        assert!(positions[J_FOOT_L].x > positions[J_FOOT_R].x);

        let female = build_joints(&female_profile());
        let female_positions = compute_bind_positions(&female);
        assert!(female_positions[J_HEAD].y < positions[J_HEAD].y);
        assert!(female.len() == joints.len());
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

        let head = ellipsoid_mesh(Vec3::Y, Vec3::new(0.1, 0.12, 0.11), J_HEAD, 6, 8, 0.18);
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
            machine_clip(&ids),
        ] {
            assert!(clip.duration() > 0.0);
        }
    }

    #[test]
    fn reference_positions_match_gym3d_html() {
        assert_eq!(MALE_START_POSITION.x, -1.5);
        assert_eq!(FEMALE_START_POSITION.x, 1.5);
    }
}

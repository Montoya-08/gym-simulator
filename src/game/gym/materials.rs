//! Materiales PBR y texturas procedurales del gimnasio de estilo cartoon.
//!
//! La paleta integra el interior cálido (`Personajes.jpg`), los accesorios
//! redondeados (`Accesorios.jpg`) y la fachada exterior de ladrillo bicolor,
//! cristal y entorno urbano (`Gym.jpg`).

use bevy::prelude::*;
use bevy::render::render_asset::RenderAssetUsages;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::render::texture::ImageSampler;

/// Conjunto de materiales compartido por todas las zonas del gimnasio.
#[derive(Resource, Clone)]
pub struct GymMaterials {
    pub concrete: Handle<StandardMaterial>,
    pub concrete_light: Handle<StandardMaterial>,
    pub rubber_floor: Handle<StandardMaterial>,
    pub rubber_floor_light: Handle<StandardMaterial>,
    pub wall: Handle<StandardMaterial>,
    pub wall_light: Handle<StandardMaterial>,
    pub ceiling: Handle<StandardMaterial>,
    pub trim: Handle<StandardMaterial>,
    pub steel: Handle<StandardMaterial>,
    pub steel_brushed: Handle<StandardMaterial>,
    pub dark_steel: Handle<StandardMaterial>,
    pub chrome: Handle<StandardMaterial>,
    pub chrome_polished: Handle<StandardMaterial>,
    pub rubber: Handle<StandardMaterial>,
    pub rubber_grip: Handle<StandardMaterial>,
    pub upholstery: Handle<StandardMaterial>,
    pub upholstery_red: Handle<StandardMaterial>,
    pub upholstery_blue: Handle<StandardMaterial>,
    pub upholstery_black: Handle<StandardMaterial>,
    pub wood: Handle<StandardMaterial>,
    pub wood_dark: Handle<StandardMaterial>,
    #[allow(dead_code)]
    pub plastic: Handle<StandardMaterial>,
    pub mirror: Handle<StandardMaterial>,
    pub screen: Handle<StandardMaterial>,
    pub plant: Handle<StandardMaterial>,
    pub plant_dark: Handle<StandardMaterial>,
    pub pot: Handle<StandardMaterial>,
    pub yellow: Handle<StandardMaterial>,
    pub red: Handle<StandardMaterial>,
    pub blue: Handle<StandardMaterial>,
    pub white: Handle<StandardMaterial>,
    pub black: Handle<StandardMaterial>,
    pub teal: Handle<StandardMaterial>,
    pub coral: Handle<StandardMaterial>,
    pub lavender: Handle<StandardMaterial>,
    pub cream: Handle<StandardMaterial>,
    pub window_glow: Handle<StandardMaterial>,
    pub brick_dark: Handle<StandardMaterial>,
    pub brick_cream: Handle<StandardMaterial>,
    pub brick_terracotta: Handle<StandardMaterial>,
    pub glass: Handle<StandardMaterial>,
    pub glass_tinted: Handle<StandardMaterial>,
    pub sidewalk: Handle<StandardMaterial>,
    pub asphalt: Handle<StandardMaterial>,
    pub grass: Handle<StandardMaterial>,
    pub foliage_dark: Handle<StandardMaterial>,
    pub foliage_light: Handle<StandardMaterial>,
    pub skyline: Handle<StandardMaterial>,
    pub weight_plate: Handle<StandardMaterial>,
    pub weight_plate_rubber: Handle<StandardMaterial>,
    pub dumbbell_hex: Handle<StandardMaterial>,
    pub cable: Handle<StandardMaterial>,
    pub pulley: Handle<StandardMaterial>,
}

/// Crea todos los materiales y sus texturas procedurales.
pub fn create_gym_materials(
    materials: &mut ResMut<Assets<StandardMaterial>>,
    images: &mut ResMut<Assets<Image>>,
) -> GymMaterials {
    let concrete_tex = make_texture(images, 128, Pattern::Concrete);
    let concrete_light_tex = make_texture(images, 128, Pattern::ConcreteLight);
    let rubber_tex = make_texture(images, 128, Pattern::Rubber);
    let metal_tex = make_texture(images, 128, Pattern::BrushedMetal);
    let wall_tex = make_texture(images, 128, Pattern::Wall);
    let brick_tex = make_texture(images, 128, Pattern::Brick);
    let weight_plate_tex = make_texture(images, 128, Pattern::WeightPlate);
    let dumbbell_tex = make_texture(images, 128, Pattern::DumbbellHex);

    let window_glow = materials.add(StandardMaterial {
        base_color: Color::srgb(0.84, 0.94, 0.99),
        emissive: LinearRgba::rgb(0.55, 0.72, 0.85),
        perceptual_roughness: 0.15,
        ..default()
    });

    let glass = materials.add(StandardMaterial {
        base_color: Color::srgba(0.60, 0.88, 0.92, 0.36),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 0.08,
        metallic: 0.15,
        reflectance: 0.9,
        cull_mode: None,
        ..default()
    });

    let glass_tinted = materials.add(StandardMaterial {
        base_color: Color::srgba(0.45, 0.70, 0.85, 0.28),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 0.06,
        metallic: 0.10,
        reflectance: 0.85,
        cull_mode: None,
        ..default()
    });

    GymMaterials {
        // Suelo interior coral-terracota (`Personajes.jpg`).
        concrete: make_material(materials, Color::srgb(0.85, 0.43, 0.31), &concrete_tex, 0.68, 0.0, 0.45),
        concrete_light: make_material(materials, Color::srgb(0.92, 0.52, 0.40), &concrete_light_tex, 0.60, 0.0, 0.50),
        // Suelo de goma para zonas de pesas.
        rubber_floor: make_material(materials, Color::srgb(0.24, 0.27, 0.32), &rubber_tex, 0.85, 0.0, 0.30),
        rubber_floor_light: make_material(materials, Color::srgb(0.35, 0.38, 0.42), &rubber_tex, 0.78, 0.0, 0.32),
        // Paredes interiores azul-petróleo suave (`Personajes.jpg`).
        wall: make_material(materials, Color::srgb(0.31, 0.50, 0.57), &wall_tex, 0.82, 0.0, 0.35),
        wall_light: make_material(materials, Color::srgb(0.42, 0.62, 0.68), &wall_tex, 0.75, 0.0, 0.38),
        ceiling: make_material(materials, Color::srgb(0.92, 0.89, 0.87), &wall_tex, 0.90, 0.0, 0.30),
        trim: make_material(materials, Color::srgb(0.95, 0.90, 0.85), &wall_tex, 0.65, 0.04, 0.45),
        steel: make_material(materials, Color::srgb(0.68, 0.73, 0.78), &metal_tex, 0.28, 0.82, 0.85),
        steel_brushed: make_material(materials, Color::srgb(0.72, 0.76, 0.80), &metal_tex, 0.32, 0.78, 0.88),
        dark_steel: make_material(materials, Color::srgb(0.20, 0.24, 0.29), &metal_tex, 0.38, 0.65, 0.65),
        chrome: make_material(materials, Color::srgb(0.86, 0.90, 0.94), &metal_tex, 0.12, 0.96, 1.0),
        chrome_polished: make_material(materials, Color::srgb(0.90, 0.92, 0.94), &metal_tex, 0.08, 0.99, 1.0),
        rubber: make_material(materials, Color::srgb(0.11, 0.12, 0.14), &rubber_tex, 0.78, 0.0, 0.30),
        rubber_grip: make_material(materials, Color::srgb(0.08, 0.09, 0.11), &rubber_tex, 0.88, 0.0, 0.25),
        upholstery: make_material(materials, Color::srgb(0.20, 0.24, 0.30), &rubber_tex, 0.68, 0.0, 0.35),
        upholstery_red: make_material(materials, Color::srgb(0.93, 0.35, 0.44), &rubber_tex, 0.62, 0.0, 0.38),
        upholstery_blue: make_material(materials, Color::srgb(0.28, 0.67, 0.68), &rubber_tex, 0.62, 0.0, 0.38),
        upholstery_black: make_material(materials, Color::srgb(0.12, 0.13, 0.15), &rubber_tex, 0.70, 0.0, 0.33),
        wood: make_material(materials, Color::srgb(0.82, 0.56, 0.38), &wall_tex, 0.68, 0.0, 0.40),
        wood_dark: make_material(materials, Color::srgb(0.55, 0.38, 0.25), &wall_tex, 0.72, 0.0, 0.42),
        plastic: make_material(materials, Color::srgb(0.28, 0.34, 0.40), &wall_tex, 0.50, 0.0, 0.55),
        mirror: make_material(materials, Color::srgb(0.75, 0.84, 0.89), &metal_tex, 0.06, 0.98, 1.0),
        screen: make_material(materials, Color::srgb(0.08, 0.18, 0.25), &metal_tex, 0.18, 0.2, 0.9),
        plant: make_material(materials, Color::srgb(0.45, 0.74, 0.24), &wall_tex, 0.78, 0.0, 0.25),
        plant_dark: make_material(materials, Color::srgb(0.28, 0.48, 0.15), &wall_tex, 0.82, 0.0, 0.22),
        pot: make_material(materials, Color::srgb(0.92, 0.85, 0.78), &concrete_tex, 0.72, 0.0, 0.38),
        yellow: make_material(materials, Color::srgb(0.98, 0.72, 0.16), &wall_tex, 0.46, 0.05, 0.55),
        red: make_material(materials, Color::srgb(0.95, 0.36, 0.44), &wall_tex, 0.52, 0.0, 0.50),
        blue: make_material(materials, Color::srgb(0.29, 0.68, 0.70), &wall_tex, 0.52, 0.0, 0.50),
        white: make_material(materials, Color::srgb(0.96, 0.96, 0.97), &wall_tex, 0.50, 0.0, 0.55),
        black: make_material(materials, Color::srgb(0.09, 0.10, 0.12), &rubber_tex, 0.62, 0.05, 0.40),
        teal: make_material(materials, Color::srgb(0.32, 0.73, 0.74), &wall_tex, 0.48, 0.02, 0.55),
        coral: make_material(materials, Color::srgb(0.96, 0.42, 0.48), &wall_tex, 0.48, 0.02, 0.52),
        lavender: make_material(materials, Color::srgb(0.62, 0.46, 0.90), &wall_tex, 0.52, 0.0, 0.48),
        cream: make_material(materials, Color::srgb(0.95, 0.90, 0.87), &wall_tex, 0.68, 0.0, 0.42),
        window_glow,
        // Exteriores de `Gym.jpg`: torre de ladrillo oscuro, alas de ladrillo crema y entorno.
        brick_dark: make_material(materials, Color::srgb(0.40, 0.13, 0.10), &brick_tex, 0.86, 0.0, 0.30),
        brick_cream: make_material(materials, Color::srgb(0.93, 0.81, 0.65), &brick_tex, 0.84, 0.0, 0.32),
        brick_terracotta: make_material(materials, Color::srgb(0.70, 0.32, 0.15), &brick_tex, 0.82, 0.0, 0.34),
        glass,
        glass_tinted,
        sidewalk: make_material(materials, Color::srgb(0.89, 0.83, 0.78), &concrete_tex, 0.88, 0.0, 0.28),
        asphalt: make_material(materials, Color::srgb(0.28, 0.28, 0.30), &rubber_tex, 0.92, 0.0, 0.20),
        grass: make_material(materials, Color::srgb(0.52, 0.78, 0.26), &concrete_tex, 0.92, 0.0, 0.20),
        foliage_dark: make_material(materials, Color::srgb(0.25, 0.44, 0.17), &wall_tex, 0.82, 0.0, 0.25),
        foliage_light: make_material(materials, Color::srgb(0.65, 0.85, 0.45), &wall_tex, 0.75, 0.0, 0.28),
        skyline: make_material(materials, Color::srgb(0.54, 0.69, 0.72), &wall_tex, 0.95, 0.0, 0.15),
        // Materiales específicos de equipamiento de pesas.
        weight_plate: make_material(materials, Color::srgb(0.55, 0.58, 0.62), &weight_plate_tex, 0.42, 0.70, 0.80),
        weight_plate_rubber: make_material(materials, Color::srgb(0.15, 0.15, 0.17), &rubber_tex, 0.82, 0.0, 0.28),
        dumbbell_hex: make_material(materials, Color::srgb(0.62, 0.66, 0.70), &dumbbell_tex, 0.30, 0.85, 0.82),
        cable: make_material(materials, Color::srgb(0.30, 0.32, 0.35), &rubber_tex, 0.70, 0.05, 0.45),
        pulley: make_material(materials, Color::srgb(0.70, 0.72, 0.75), &metal_tex, 0.20, 0.80, 0.85),
    }
}

fn make_material(
    materials: &mut ResMut<Assets<StandardMaterial>>,
    color: Color,
    texture: &Handle<Image>,
    roughness: f32,
    metallic: f32,
    reflectance: f32,
) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color: color,
        base_color_texture: Some(texture.clone()),
        perceptual_roughness: roughness,
        metallic,
        reflectance,
        ..default()
    })
}

#[derive(Clone, Copy)]
enum Pattern {
    Concrete,
    ConcreteLight,
    Rubber,
    BrushedMetal,
    Wall,
    Brick,
    WeightPlate,
    DumbbellHex,
}

fn make_texture(images: &mut ResMut<Assets<Image>>, size: u32, pattern: Pattern) -> Handle<Image> {
    let mut data = vec![0u8; (size * size * 4) as usize];
    for y in 0..size {
        for x in 0..size {
            let noise = (hash_noise(x, y) % 16) as i32 - 8;
            let value = match pattern {
                Pattern::Concrete => 238 + noise / 3,
                Pattern::Rubber => 195 + noise,
                Pattern::BrushedMetal => {
                    let brush = if y % 3 == 0 { 8 } else { -4 };
                    224 + brush + noise / 3
                }
                Pattern::Wall => 242 + noise / 4,
                Pattern::Brick => {
                    let row = y / 16;
                    let offset_x = (row % 2) * 16;
                    let mortar = y % 16 < 2 || (x + offset_x) % 32 < 2;
                    if mortar {
                        186
                    } else {
                        let tint = ((hash_noise(row, (x + offset_x) / 32) % 24) as i32) - 12;
                        236 + tint + noise / 3
                    }
                }
                Pattern::ConcreteLight => 245 + noise / 2,
                Pattern::WeightPlate => {
                    let ring = if (x as i32 - 64).abs() < 2 || (y as i32 - 64).abs() < 2 {
                        150
                    } else if ((x as i32 - 64).pow(2) + (y as i32 - 64).pow(2)) < 1600 {
                        200 + noise / 2
                    } else {
                        170 + noise
                    };
                    ring.clamp(0, 255)
                }
                Pattern::DumbbellHex => {
                    let center_dist = ((x as i32 - 64).abs() + (y as i32 - 64).abs()) as u32;
                    if center_dist < 30 {
                        210 + noise / 3
                    } else if center_dist < 55 {
                        180 + noise / 2
                    } else {
                        160 + noise
                    }
                }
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
        .wrapping_mul(3_747_613_933)
        .wrapping_add(y.wrapping_mul(668_265_263));
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    n ^ (n >> 16)
}

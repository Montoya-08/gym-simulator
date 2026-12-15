//! Señalización 3D generada proceduralmente.
//!
//! Dibuja una tipografía bitmap 5x7 directamente en una textura PBR aplicada a
//! un plano vertical orientado hacia +Z con coordenadas UV exactas, de modo que
//! todos los letreros del gimnasio queden pegados a la pared y sean legibles.

use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::render::texture::ImageSampler;

/// Crea y coloca una señal vertical con texto en el mundo (frente hacia +Z).
pub fn spawn_sign(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    images: &mut ResMut<Assets<Image>>,
    text: &str,
    width: f32,
    height: f32,
    transform: Transform,
    foreground: Color,
    background: Color,
) -> Entity {
    let texture = make_sign_texture(images, text, foreground, background);
    let material = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(texture),
        perceptual_roughness: 0.45,
        metallic: 0.0,
        ..default()
    });

    let hw = width * 0.5;
    let hh = height * 0.5;
    let quad = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_POSITION,
            vec![
                [-hw, hh, 0.0],
                [hw, hh, 0.0],
                [hw, -hh, 0.0],
                [-hw, -hh, 0.0],
            ],
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 0.0, 1.0]; 4])
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_UV_0,
            vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
        )
        .with_inserted_indices(Indices::U16(vec![0, 3, 2, 0, 2, 1]));

    commands
        .spawn((
            Name::new(format!("Sign_{}", text.replace(' ', "_"))),
            PbrBundle {
                mesh: meshes.add(quad),
                material,
                transform,
                ..default()
            },
        ))
        .id()
}

/// Emblema circular "FITNESS GYM" de la fachada principal (como en `Gym.jpg`).
pub fn spawn_fitness_gym_emblem(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    images: &mut ResMut<Assets<Image>>,
    size_meters: f32,
    transform: Transform,
) -> Entity {
    let texture = make_emblem_texture(images);
    let material = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(texture),
        alpha_mode: AlphaMode::Mask(0.5),
        perceptual_roughness: 0.45,
        metallic: 0.05,
        ..default()
    });

    let h = size_meters * 0.5;
    let quad = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_POSITION,
            vec![[-h, h, 0.0], [h, h, 0.0], [h, -h, 0.0], [-h, -h, 0.0]],
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 0.0, 1.0]; 4])
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_UV_0,
            vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
        )
        .with_inserted_indices(Indices::U16(vec![0, 3, 2, 0, 2, 1]));

    commands
        .spawn((
            Name::new("FacadeEmblem_FitnessGym"),
            PbrBundle {
                mesh: meshes.add(quad),
                material,
                transform,
                ..default()
            },
        ))
        .id()
}

fn make_emblem_texture(images: &mut Assets<Image>) -> Handle<Image> {
    const SIZE: u32 = 256;
    let mut data = vec![0u8; (SIZE * SIZE * 4) as usize];

    let set_px = |data: &mut [u8], x: u32, y: u32, rgba: [u8; 4]| {
        if x < SIZE && y < SIZE {
            let idx = ((y * SIZE + x) * 4) as usize;
            data[idx..idx + 4].copy_from_slice(&rgba);
        }
    };

    for y in 0..SIZE {
        for x in 0..SIZE {
            let fx = x as f32 - 128.0;
            let fy = y as f32 - 128.0;
            let r = (fx * fx + fy * fy).sqrt();
            if r > 123.0 {
                continue;
            }
            let color = if r > 114.0 {
                [68, 22, 18, 255]
            } else if r > 106.0 {
                [245, 232, 212, 255]
            } else {
                let sun_r = (fx * fx + (y as f32 - 116.0).powi(2)).sqrt();
                if sun_r <= 70.0 {
                    [246, 226, 198, 255]
                } else {
                    [214, 92, 42, 255]
                }
            };
            set_px(&mut data, x, y, color);
        }
    }

    // Silueta del atleta y barra olímpica en el centro.
    let dark = [32, 34, 38, 255];
    let highlight = [96, 104, 114, 255];
    for y in 52..164 {
        for x in 24..232 {
            let fx = x as f32;
            let fy = y as f32;
            let dx = fx - 128.0;

            let in_head = (dx * dx + (fy - 86.0).powi(2)) <= 13.5 * 13.5;
            let in_torso = fy >= 100.0
                && fy <= 156.0
                && dx.abs() <= (34.0 - (fy - 100.0) * 0.28).max(16.0);
            let in_arm_l = fy >= 86.0
                && fy <= 122.0
                && fx >= 68.0
                && fx <= 96.0
                && ((fy - 108.0).abs() <= 9.0 || (fx - 76.0).abs() <= 9.0);
            let in_arm_r = fy >= 86.0
                && fy <= 122.0
                && fx >= 160.0
                && fx <= 188.0
                && ((fy - 108.0).abs() <= 9.0 || (fx - 180.0).abs() <= 9.0);
            let in_bar = (fy - 83.0).abs() <= 3.5 && dx.abs() <= 84.0;
            let plate_dist_l = ((fx - 46.0) / 14.0).powi(2) + ((fy - 83.0) / 29.0).powi(2);
            let plate_dist_r = ((fx - 210.0) / 14.0).powi(2) + ((fy - 83.0) / 29.0).powi(2);
            let in_plates = plate_dist_l <= 1.0 || plate_dist_r <= 1.0;

            if in_head || in_torso || in_arm_l || in_arm_r || in_bar || in_plates {
                let is_pec = fy >= 106.0 && fy <= 124.0 && dx.abs() > 3.0 && dx.abs() < 22.0;
                let is_abs = fy >= 128.0 && fy <= 148.0 && dx.abs() < 10.0;
                set_px(&mut data, x, y, if is_pec || is_abs { highlight } else { dark });
            }
        }
    }

    // Cinta inferior "FITNESS GYM".
    for y in 160..192 {
        for x in 54..202 {
            let border = y < 163 || y >= 189 || x < 57 || x >= 199;
            set_px(
                &mut data,
                x,
                y,
                if border {
                    [245, 232, 212, 255]
                } else {
                    [30, 22, 20, 255]
                },
            );
        }
    }
    let banner_text = "FITNESS GYM";
    let scale = 2u32;
    let start_x = 62u32;
    let start_y = 169u32;
    for (ci, ch) in banner_text.chars().enumerate() {
        let Some(g) = glyph(ch) else { continue };
        for (row, line) in g.iter().enumerate() {
            for (col, pixel) in line.bytes().enumerate() {
                if pixel != b'1' && pixel != b'#' {
                    continue;
                }
                for sy in 0..scale {
                    for sx in 0..scale {
                        set_px(
                            &mut data,
                            start_x + (ci as u32 * 6 + col as u32) * scale + sx,
                            start_y + row as u32 * scale + sy,
                            [248, 240, 225, 255],
                        );
                    }
                }
            }
        }
    }

    let mut image = Image::new_fill(
        Extent3d {
            width: SIZE,
            height: SIZE,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &[0, 0, 0, 0],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.data = data;
    image.sampler = ImageSampler::linear();
    images.add(image)
}

fn make_sign_texture(
    images: &mut Assets<Image>,
    text: &str,
    foreground: Color,
    background: Color,
) -> Handle<Image> {
    const SCALE: u32 = 6;
    const GLYPH_W: u32 = 5;
    const GLYPH_H: u32 = 7;
    const ADVANCE: u32 = GLYPH_W + 1;

    let chars = text.chars().count().max(1) as u32;
    let width = (chars * ADVANCE + 3) * SCALE;
    let height = (GLYPH_H + 4) * SCALE;
    let fg = foreground.to_srgba();
    let bg = background.to_srgba();
    let fg = [
        (fg.red * 255.0) as u8,
        (fg.green * 255.0) as u8,
        (fg.blue * 255.0) as u8,
    ];
    let bg = [
        (bg.red * 255.0) as u8,
        (bg.green * 255.0) as u8,
        (bg.blue * 255.0) as u8,
    ];

    let mut data = vec![0u8; (width * height * 4) as usize];
    for y in 0..height {
        for x in 0..width {
            let border = x < SCALE || y < SCALE || x >= width - SCALE || y >= height - SCALE;
            let r = if border { fg } else { bg };
            let index = ((y * width + x) * 4) as usize;
            data[index] = r[0];
            data[index + 1] = r[1];
            data[index + 2] = r[2];
            data[index + 3] = 255;
        }
    }

    for (char_index, ch) in text.chars().enumerate() {
        let Some(glyph) = glyph(ch) else { continue };
        let origin_x = (char_index as u32 * ADVANCE + 2) * SCALE;
        let origin_y = 2 * SCALE;
        for (row, line) in glyph.iter().enumerate() {
            for (col, pixel) in line.bytes().enumerate() {
                if pixel != b'1' && pixel != b'#' {
                    continue;
                }
                for sy in 0..SCALE {
                    for sx in 0..SCALE {
                        let x = origin_x + col as u32 * SCALE + sx;
                        let y = origin_y + row as u32 * SCALE + sy;
                        if x >= width || y >= height {
                            continue;
                        }
                        let index = ((y * width + x) * 4) as usize;
                        data[index] = fg[0];
                        data[index + 1] = fg[1];
                        data[index + 2] = fg[2];
                        data[index + 3] = 255;
                    }
                }
            }
        }
    }

    let mut image = Image::new_fill(
        Extent3d {
            width,
            height,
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

fn glyph(ch: char) -> Option<[&'static str; 7]> {
    let normalized = match ch {
        'á' | 'Á' => 'Á',
        'é' | 'É' => 'É',
        'í' | 'Í' => 'Í',
        'ó' | 'Ó' => 'Ó',
        'ú' | 'Ú' => 'Ú',
        'ñ' | 'Ñ' => 'Ñ',
        other => other.to_ascii_uppercase(),
    };

    let g = match normalized {
        'A' => ["01110", "10001", "10001", "11111", "10001", "10001", "10001"],
        'Á' => ["00110", "01110", "10001", "11111", "10001", "10001", "10001"],
        'B' => ["11110", "10001", "10001", "11110", "10001", "10001", "11110"],
        'C' => ["01111", "10000", "10000", "10000", "10000", "10000", "01111"],
        'D' => ["11110", "10001", "10001", "10001", "10001", "10001", "11110"],
        'E' => ["11111", "10000", "10000", "11110", "10000", "10000", "11111"],
        'É' => ["00110", "11111", "10000", "11110", "10000", "10000", "11111"],
        'F' => ["11111", "10000", "10000", "11110", "10000", "10000", "10000"],
        'G' => ["01111", "10000", "10000", "10111", "10001", "10001", "01111"],
        'H' => ["10001", "10001", "10001", "11111", "10001", "10001", "10001"],
        'I' => ["11111", "00100", "00100", "00100", "00100", "00100", "11111"],
        'Í' => ["00110", "01110", "00100", "00100", "00100", "00100", "01110"],
        'J' => ["00111", "00010", "00010", "00010", "00010", "10010", "01100"],
        'K' => ["10001", "10010", "10100", "11000", "10100", "10010", "10001"],
        'L' => ["10000", "10000", "10000", "10000", "10000", "10000", "11111"],
        'M' => ["10001", "11011", "10101", "10101", "10001", "10001", "10001"],
        'N' => ["10001", "11001", "10101", "10011", "10001", "10001", "10001"],
        'Ñ' => ["01110", "00000", "11001", "10101", "10011", "10001", "10001"],
        'O' => ["01110", "10001", "10001", "10001", "10001", "10001", "01110"],
        'Ó' => ["00110", "01110", "10001", "10001", "10001", "10001", "01110"],
        'P' => ["11110", "10001", "10001", "11110", "10000", "10000", "10000"],
        'Q' => ["01110", "10001", "10001", "10001", "10101", "10010", "01101"],
        'R' => ["11110", "10001", "10001", "11110", "10100", "10010", "10001"],
        'S' => ["01111", "10000", "10000", "01110", "00001", "00001", "11110"],
        'T' => ["11111", "00100", "00100", "00100", "00100", "00100", "00100"],
        'U' => ["10001", "10001", "10001", "10001", "10001", "10001", "01110"],
        'Ú' => ["00110", "10001", "10001", "10001", "10001", "10001", "01110"],
        'V' => ["10001", "10001", "10001", "10001", "10001", "01010", "00100"],
        'W' => ["10001", "10001", "10001", "10101", "10101", "11011", "10001"],
        'X' => ["10001", "10001", "01010", "00100", "01010", "10001", "10001"],
        'Y' => ["10001", "10001", "01010", "00100", "00100", "00100", "00100"],
        'Z' => ["11111", "00001", "00010", "00100", "01000", "10000", "11111"],
        '0' => ["01110", "10001", "10011", "10101", "11001", "10001", "01110"],
        '1' => ["00100", "01100", "00100", "00100", "00100", "00100", "01110"],
        '2' => ["01110", "10001", "00001", "00010", "00100", "01000", "11111"],
        '3' => ["11110", "00001", "00001", "01110", "00001", "00001", "11110"],
        '4' => ["00010", "00110", "01010", "10010", "11111", "00010", "00010"],
        '5' => ["11111", "10000", "10000", "11110", "00001", "00001", "11110"],
        '6' => ["01110", "10000", "10000", "11110", "10001", "10001", "01110"],
        '7' => ["11111", "00001", "00010", "00100", "01000", "01000", "01000"],
        '8' => ["01110", "10001", "10001", "01110", "10001", "10001", "01110"],
        '9' => ["01110", "10001", "10001", "01111", "00001", "00001", "01110"],
        '-' => ["00000", "00000", "00000", "11111", "00000", "00000", "00000"],
        ':' => ["00000", "01100", "01100", "00000", "01100", "01100", "00000"],
        '/' => ["00001", "00010", "00010", "00100", "01000", "01000", "10000"],
        '.' => ["00000", "00000", "00000", "00000", "00000", "01100", "01100"],
        ' ' => ["00000", "00000", "00000", "00000", "00000", "00000", "00000"],
        _ => return None,
    };
    Some(g)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glyphs_support_spanish_accents_and_render_foreground_pixels() {
        for ch in ['Á', 'É', 'Í', 'Ó', 'Ú', 'Ñ', 'á', 'é', 'í', 'ó', 'ú', 'ñ', 'A', 'Z'] {
            assert!(glyph(ch).is_some(), "missing glyph for {ch}");
        }

        let mut images = Assets::<Image>::default();
        let handle = make_sign_texture(
            &mut images,
            "MÁQUINA",
            Color::srgb(1.0, 0.85, 0.2),
            Color::srgb(0.1, 0.1, 0.15),
        );
        let img = images.get(&handle).unwrap();
        let fg_count = img
            .data
            .chunks_exact(4)
            .filter(|px| px[0] > 200 && px[1] > 180)
            .count();
        assert!(fg_count > 100, "sign text pixels were not drawn");
    }

    #[test]
    fn fitness_gym_emblem_texture_has_opaque_badge_and_transparent_corners() {
        let mut images = Assets::<Image>::default();
        let handle = make_emblem_texture(&mut images);
        let img = images.get(&handle).unwrap();
        assert_eq!(img.data.len(), 256 * 256 * 4);
        assert_eq!(img.data[3], 0, "top-left corner should be transparent");
        let center_idx = ((128 * 256 + 128) * 4) as usize;
        assert_eq!(img.data[center_idx + 3], 255, "center should be opaque");
    }
}

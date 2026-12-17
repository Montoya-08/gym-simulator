//! Sistema de audio del gimnasio.
//!
//! Todos los sonidos se generan proceduralmente en formato WAV y se escriben
//! en `assets/audio/` para ser cargados por el `AssetServer` de Bevy.
//! Incluye:
//! - Golpes de discos y pesas (impacto bajo/metálico)
//! - Sonidos mecánicos de máquinas (engranajes, poleas)
//! - Pisadas del jugador
//! - Respiración y sonidos de esfuerzo
//! - Música ambiental en bucle

use std::fs;
use std::io::Write;

use bevy::audio::{AudioSource, PlaybackSettings, Volume};
use bevy::prelude::*;

/// Frecuencia de muestreo usada para todos los sonidos generados.
const SAMPLE_RATE: u32 = 44_100;

/// Directorio de sonidos dentro de assets/.
const AUDIO_DIR: &str = "assets/audio";

/// Recurso con los handles de todos los sonidos del juego.
#[derive(Resource, Clone)]
pub struct AudioAssets {
    pub weight_drop: Handle<AudioSource>,
    pub dumbbell_clank: Handle<AudioSource>,
    pub machine_mechanism: Handle<AudioSource>,
    pub footstep: Handle<AudioSource>,
    pub breath: Handle<AudioSource>,
    pub effort_grunt: Handle<AudioSource>,
    pub ambient_music: Handle<AudioSource>,
}

/// Eventos de audio que otros sistemas pueden disparar.
#[derive(Event, Debug, Clone, Copy)]
pub enum AudioEvent {
    WeightDrop,
    DumbbellClank,
    MachineMechanism,
    Footstep,
    Breath,
    EffortGrunt,
}

/// Plugin de audio. Carga los sonidos generados y registra los sistemas de reproducción.
pub struct AudioPlugin;

impl Plugin for AudioPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load_audio_assets)
            .add_event::<AudioEvent>()
            .add_systems(Update, play_audio_events);
    }
}

/// Carga todos los sonidos generados proceduralmente al iniciar.
fn load_audio_assets(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    // Asegurar que el directorio existe y escribir los archivos WAV.
    fs::create_dir_all(AUDIO_DIR).ok();
    write_wav_file("weight_drop.wav", generate_weight_drop_wav());
    write_wav_file("dumbbell_clank.wav", generate_dumbbell_clank_wav());
    write_wav_file("machine_mechanism.wav", generate_machine_mechanism_wav());
    write_wav_file("footstep.wav", generate_footstep_wav());
    write_wav_file("breath.wav", generate_breath_wav());
    write_wav_file("effort_grunt.wav", generate_effort_grunt_wav());
    write_wav_file("ambient_music.wav", generate_ambient_music_wav());

    let assets = AudioAssets {
        weight_drop: asset_server.load("audio/weight_drop.wav"),
        dumbbell_clank: asset_server.load("audio/dumbbell_clank.wav"),
        machine_mechanism: asset_server.load("audio/machine_mechanism.wav"),
        footstep: asset_server.load("audio/footstep.wav"),
        breath: asset_server.load("audio/breath.wav"),
        effort_grunt: asset_server.load("audio/effort_grunt.wav"),
        ambient_music: asset_server.load("audio/ambient_music.wav"),
    };
    let ambient_handle = assets.ambient_music.clone();
    commands.insert_resource(assets);

    // Música ambiental en bucle al iniciar el juego.
    commands.spawn((
        AudioBundle {
            source: ambient_handle,
            settings: PlaybackSettings {
                mode: bevy::audio::PlaybackMode::Loop,
                volume: Volume::new(0.15),
                paused: true,
                ..default()
            },
        },
        Name::new("AmbientMusic"),
    ));
}

/// Escribe un archivo WAV al directorio de audio.
fn write_wav_file(name: &str, data: Vec<u8>) {
    let path = format!("{AUDIO_DIR}/{name}");
    if let Ok(mut file) = fs::File::create(&path) {
        let _ = file.write_all(&data);
    }
}

/// Componente que marca una entidad como reproductor de audio controlado.
#[derive(Component)]
pub struct AudioPlayer {
    pub source: Handle<AudioSource>,
    pub looping: bool,
    pub playing: bool,
    pub volume: f32,
}

/// Sistema que reproduce eventos de audio disparados por otros sistemas.
fn play_audio_events(
    mut commands: Commands,
    assets: Res<AudioAssets>,
    mut events: EventReader<AudioEvent>,
    audio_sources: Res<Assets<AudioSource>>,
) {
    for event in events.read() {
        let (source, volume) = match event {
            AudioEvent::WeightDrop => (&assets.weight_drop, 0.6),
            AudioEvent::DumbbellClank => (&assets.dumbbell_clank, 0.5),
            AudioEvent::MachineMechanism => (&assets.machine_mechanism, 0.4),
            AudioEvent::Footstep => (&assets.footstep, 0.35),
            AudioEvent::Breath => (&assets.breath, 0.25),
            AudioEvent::EffortGrunt => (&assets.effort_grunt, 0.5),
        };
        // Solo reproducir si el asset ya está listo.
        if audio_sources.get(source).is_some() {
            commands.spawn((
                AudioBundle {
                    source: source.clone_weak(),
                    settings: PlaybackSettings {
                        volume: Volume::new(volume),
                        ..default()
                    },
                },
                Name::new(format!("audio_{:?}", event)),
            ));
        }
    }
}

// ---------------------------------------------------------------------------
// Generadores de WAV procedural
// ---------------------------------------------------------------------------

/// Escribe una cabecera WAV (PCM 16-bit mono) y devuelve los bytes completos.
fn wav_header(data_len: u32) -> Vec<u8> {
    let byte_rate = SAMPLE_RATE * 2; // 1 canal * 16 bits / 8 = 2 bytes por muestra
    let mut header = Vec::with_capacity(44);
    header.extend_from_slice(b"RIFF");
    header.extend_from_slice(&(36 + data_len).to_le_bytes()); // tamaño total - 8
    header.extend_from_slice(b"WAVE");
    header.extend_from_slice(b"fmt ");
    header.extend_from_slice(&16u32.to_le_bytes()); // tamaño del chunk fmt
    header.extend_from_slice(&1u16.to_le_bytes()); // formato PCM
    header.extend_from_slice(&1u16.to_le_bytes()); // 1 canal (mono)
    header.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    header.extend_from_slice(&byte_rate.to_le_bytes());
    header.extend_from_slice(&2u16.to_le_bytes()); // block align
    header.extend_from_slice(&16u16.to_le_bytes()); // bits por muestra
    header.extend_from_slice(b"data");
    header.extend_from_slice(&data_len.to_le_bytes());
    header
}

/// Añade una muestra int16 little-endian al buffer.
fn push_sample(buf: &mut Vec<u8>, sample: i16) {
    buf.extend_from_slice(&sample.to_le_bytes());
}

/// Genera un sonido de disco pesado cayendo al suelo: tono bajo con decay rápido y ruido de impacto.
fn generate_weight_drop_wav() -> Vec<u8> {
    let duration_secs = 1.2;
    let num_samples = (SAMPLE_RATE as f32 * duration_secs) as usize;
    let mut buf = Vec::with_capacity(num_samples * 2);

    // Tono base bajo (60 Hz) con decay exponencial.
    let base_freq = 60.0;
    // Segundo armónico para cuerpo.
    let harm_freq = 120.0;
    // Ruido de impacto inicial.
    let noise_burst_samples = (SAMPLE_RATE as f32 * 0.08) as usize;

    for i in 0..num_samples {
        let t = i as f32 / SAMPLE_RATE as f32;
        let decay = (-t * 8.0).exp();

        let tone = (2.0 * PI * base_freq * t).sin() * 0.5
            + (2.0 * PI * harm_freq * t).sin() * 0.3;

        let mut sample = tone * decay * 12000.0;

        // Impacto inicial: ruido de corta duración.
        if i < noise_burst_samples {
            let noise = ((i as u64 * 2654435761u64).wrapping_mul(987654321) % 1000) as f32 / 500.0 - 1.0;
            sample += noise * decay * 8000.0;
        }

        push_sample(&mut buf, sample.clamp(-16000.0, 16000.0) as i16);
    }

    let mut wav = wav_header(buf.len() as u32);
    wav.extend_from_slice(&buf);
    wav
}

/// Genera el sonido metálico de una mancuerna al reposar.
fn generate_dumbbell_clank_wav() -> Vec<u8> {
    let duration_secs = 0.8;
    let num_samples = (SAMPLE_RATE as f32 * duration_secs) as usize;
    let mut buf = Vec::with_capacity(num_samples * 2);

    let freq1 = 900.0;
    let freq2 = 1100.0;
    let decay = 6.0;

    for i in 0..num_samples {
        let t = i as f32 / SAMPLE_RATE as f32;
        let env = (-t * decay).exp();

        let tone = (2.0 * PI * freq1 * t).sin() * 0.6
            + (2.0 * PI * freq2 * t).sin() * 0.4;

        let mut sample = tone * env * 14000.0;

        // Click inicial de impacto.
        if i < (SAMPLE_RATE as f32 * 0.02) as usize {
            sample += 6000.0;
        }

        push_sample(&mut buf, sample.clamp(-16000.0, 16000.0) as i16);
    }

    let mut wav = wav_header(buf.len() as u32);
    wav.extend_from_slice(&buf);
    wav
}

/// Genera el sonido mecánico de una máquina (engranaje/polea).
fn generate_machine_mechanism_wav() -> Vec<u8> {
    let duration_secs = 0.6;
    let num_samples = (SAMPLE_RATE as f32 * duration_secs) as usize;
    let mut buf = Vec::with_capacity(num_samples * 2);

    let tone_freq = 400.0;
    let decay = 10.0;

    for i in 0..num_samples {
        let t = i as f32 / SAMPLE_RATE as f32;
        let env = (-t * decay).exp();

        // Tono metálico con modulación.
        let tone = (2.0 * PI * tone_freq * t).sin() * 0.7
            + (2.0 * PI * tone_freq * 1.5 * t).sin() * 0.3;

        let mut sample = tone * env * 10000.0;

        // Chasquido mecánico inicial.
        if i < (SAMPLE_RATE as f32 * 0.015) as usize {
            sample += 5000.0;
        }

        push_sample(&mut buf, sample.clamp(-16000.0, 16000.0) as i16);
    }

    let mut wav = wav_header(buf.len() as u32);
    wav.extend_from_slice(&buf);
    wav
}

/// Genera una pisada del jugador en suelo de goma.
fn generate_footstep_wav() -> Vec<u8> {
    let duration_secs = 0.4;
    let num_samples = (SAMPLE_RATE as f32 * duration_secs) as usize;
    let mut buf = Vec::with_capacity(num_samples * 2);

    let freq = 120.0;
    let decay = 15.0;

    for i in 0..num_samples {
        let t = i as f32 / SAMPLE_RATE as f32;
        let env = (-t * decay).exp();

        let tone = (2.0 * PI * freq * t).sin() * 0.8
            + (2.0 * PI * freq * 2.0 * t).sin() * 0.2;

        let mut sample = tone * env * 9000.0;

        // Golpe inicial.
        if i < (SAMPLE_RATE as f32 * 0.03) as usize {
            sample += 4000.0;
        }

        push_sample(&mut buf, sample.clamp(-16000.0, 16000.0) as i16);
    }

    let mut wav = wav_header(buf.len() as u32);
    wav.extend_from_slice(&buf);
    wav
}

/// Genera un sonido de respiración suave (aire entrando y saliendo).
fn generate_breath_wav() -> Vec<u8> {
    let duration_secs = 2.0;
    let num_samples = (SAMPLE_RATE as f32 * duration_secs) as usize;
    let mut buf = Vec::with_capacity(num_samples * 2);

    // Envolvente de respiración: inhalación y exhalación lenta.
    for i in 0..num_samples {
        let t = i as f32 / SAMPLE_RATE as f32;
        let breath_env = ((t * 2.5).sin() * 0.5 + 0.5).clamp(0.0, 1.0);

        // Ruido rosa aproximado para el sonido de aire.
        let noise = ((i as u64 * 1664525u64).wrapping_add(1013904223) % 1000) as f32 / 500.0 - 1.0;
        let prev_noise = (((i as u64).wrapping_add(1) * 1664525u64).wrapping_add(1013904223) % 1000) as f32 / 500.0 - 1.0;
        let pinkish = (noise + prev_noise) * 0.5;

        let sample = pinkish * breath_env * 3000.0;

        push_sample(&mut buf, sample.clamp(-16000.0, 16000.0) as i16);
    }

    let mut wav = wav_header(buf.len() as u32);
    wav.extend_from_slice(&buf);
    wav
}

/// Genera un sonido de esfuerzo/gruñido al levantar peso.
fn generate_effort_grunt_wav() -> Vec<u8> {
    let duration_secs = 1.0;
    let num_samples = (SAMPLE_RATE as f32 * duration_secs) as usize;
    let mut buf = Vec::with_capacity(num_samples * 2);

    let base_freq = 110.0; // A2, tono gutural bajo.
    let decay = 4.0;

    for i in 0..num_samples {
        let t = i as f32 / SAMPLE_RATE as f32;
        let env = (-t * decay).exp();

        // Tono base con armónicos para sonido gutural.
        let tone = (2.0 * PI * base_freq * t).sin() * 0.5
            + (2.0 * PI * base_freq * 2.0 * t).sin() * 0.3
            + (2.0 * PI * base_freq * 3.0 * t).sin() * 0.2;

        // Modulación de frecuencia para efecto de esfuerzo.
        let vibrato = (2.0 * PI * 6.0 * t).sin() * 0.02;
        let tone_mod = (2.0 * PI * (base_freq + vibrato * 20.0) * t).sin() * 0.4;

        let mut sample = (tone + tone_mod) * env * 10000.0;

        // Ataque de esfuerzo.
        if i < (SAMPLE_RATE as f32 * 0.1) as usize {
            let attack = i as f32 / (SAMPLE_RATE as f32 * 0.1);
            sample *= attack;
        }

        push_sample(&mut buf, sample.clamp(-16000.0, 16000.0) as i16);
    }

    let mut wav = wav_header(buf.len() as u32);
    wav.extend_from_slice(&buf);
    wav
}

/// Genera música ambiental simple y relajante en bucle.
fn generate_ambient_music_wav() -> Vec<u8> {
    let duration_secs = 16.0;
    let num_samples = (SAMPLE_RATE as f32 * duration_secs) as usize;
    let mut buf = Vec::with_capacity(num_samples * 2);

    // Acordes simples: Do, Sol, La menor, Fa (progresión relajante).
    let progression: [(f32, f32, f32); 4] = [
        (261.63, 329.63, 392.00), // Do mayor
        (196.00, 246.94, 293.66), // Sol mayor
        (220.00, 261.63, 329.63), // La menor
        (174.61, 220.00, 261.63), // Fa mayor
    ];
    let samples_per_chord = num_samples / progression.len();

    for (chord_idx, &(f1, f2, f3)) in progression.iter().enumerate() {
        let start = chord_idx * samples_per_chord;
        let end = start + samples_per_chord;
        for i in start..end {
            let t = i as f32 / SAMPLE_RATE as f32;
            // Posición dentro del acorde para el ataque/decay.
            let chord_t = (i - start) as f32 / samples_per_chord as f32;
            let env = ((-chord_t * 2.0).exp() * 0.3 + 0.7).clamp(0.0, 1.0);

            let melody = (2.0 * PI * f1 * t).sin() * 0.4
                + (2.0 * PI * f2 * t).sin() * 0.35
                + (2.0 * PI * f3 * t).sin() * 0.25;

            // Línea de melodía superior suave.
            let lead_freq = f1 * 1.5;
            let lead = (2.0 * PI * lead_freq * t).sin() * 0.15;

            let sample = (melody + lead) * env * 6000.0;

            push_sample(&mut buf, sample.clamp(-16000.0, 16000.0) as i16);
        }
    }

    let mut wav = wav_header(buf.len() as u32);
    wav.extend_from_slice(&buf);
    wav
}

const PI: f32 = std::f32::consts::PI;

use bevy::prelude::*;
use bevy::window::{PresentMode, WindowResolution, WindowTheme};

mod game;

use game::GamePlugin;

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.62, 0.78, 0.95)))
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "REAL GYM SIMULATOR 3D".to_string(),
                        resolution: WindowResolution::new(1280.0, 720.0),
                        present_mode: PresentMode::AutoVsync,
                        resizable: true,
                        window_theme: Some(WindowTheme::Dark),
                        ..default()
                    }),
                    ..default()
                })
                .set(ImagePlugin::default_nearest()),
        )
        .add_plugins(GamePlugin)
        .run();
}

#[cfg(test)]
mod visual_verify {
    use super::*;
    use bevy::app::AppExit;
    use bevy::render::view::screenshot::ScreenshotManager;
    use bevy::window::PrimaryWindow;

    #[test]
    #[ignore]
    fn capture_verification_screenshots() {
        let out_dir = r"C:\Users\telefonica\.gemini\antigravity\brain\7de294bc-f6b4-4afe-be0c-5dfa8eed1712\scratch";
        std::fs::create_dir_all(out_dir).unwrap();

        let mut winit = bevy::winit::WinitPlugin::<bevy::winit::WakeUp>::default();
        winit.run_on_any_thread = true;

        let mut app = App::new();
        app.insert_resource(ClearColor(Color::srgb(0.62, 0.78, 0.95)))
            .add_plugins(
                DefaultPlugins
                    .build()
                    .disable::<bevy::audio::AudioPlugin>()
                    .disable::<bevy::gilrs::GilrsPlugin>()
                    .set(WindowPlugin {
                        primary_window: Some(Window {
                            title: "REAL GYM SIMULATOR 3D".to_string(),
                            resolution: WindowResolution::new(1280.0, 720.0),
                            present_mode: PresentMode::AutoNoVsync,
                            ..default()
                        }),
                        ..default()
                    })
                    .set(ImagePlugin::default_nearest())
                    .set(winit),
            )
            .add_plugins(GamePlugin)
            .add_systems(
                Update,
                move |mut frame: Local<u32>,
                      mut shot: ResMut<ScreenshotManager>,
                      win_q: Query<Entity, With<PrimaryWindow>>,
                      mut cam_settings: ResMut<game::camera::ThirdPersonCameraSettings>,
                      mut selection: ResMut<game::character::CharacterSelection>,
                      mut player_q: Query<&mut Transform, With<game::player::Player>>,
                      mut exit: EventWriter<AppExit>| {
                    *frame += 1;
                    let Ok(win) = win_q.get_single() else { return };
                    cam_settings.follow_smoothness = 200.0;

                    match *frame {
                        10 => {
                            // Vista 1: Frente a ambos personajes + UI HUD + props
                            if let Ok(mut tf) = player_q.get_single_mut() {
                                tf.translation = Vec3::new(0.25, 0.0, 0.0);
                            }
                            cam_settings.distance = 3.8;
                            cam_settings.yaw = 0.22;
                            cam_settings.pitch = -0.14;
                            cam_settings.pivot_height = 1.05;
                        }
                        25 => {
                            let _ = shot.save_screenshot_to_disk(
                                win,
                                format!(r"{out_dir}\shot_1_characters.png"),
                            );
                        }
                        40 => {
                            // Vista 2: Sentadilla con mancuernas (como Personajes.jpg) + cerca de máquina para prompt 'á'
                            selection.forced_pose = Some(game::character::CharacterPose::DumbbellSquat);
                            if let Ok(mut tf) = player_q.get_single_mut() {
                                tf.translation = Vec3::new(6.8, 0.0, 6.8);
                            }
                            cam_settings.distance = 3.6;
                            cam_settings.yaw = 0.25;
                            cam_settings.pitch = -0.15;
                            cam_settings.pivot_height = 0.95;
                        }
                        60 => {
                            let _ = shot.save_screenshot_to_disk(
                                win,
                                format!(r"{out_dir}\shot_2_dumbbell_squat.png"),
                            );
                        }
                        75 => {
                            // Vista 3: Press de banca en máquina
                            selection.forced_pose = Some(game::character::CharacterPose::BenchPress);
                            if let Ok(mut tf) = player_q.get_single_mut() {
                                tf.translation = Vec3::new(-7.0, 0.05, -6.95);
                                tf.rotation = Quat::IDENTITY;
                            }
                            cam_settings.distance = 3.5;
                            cam_settings.yaw = 0.85;
                            cam_settings.pitch = -0.25;
                            cam_settings.pivot_height = 0.85;
                        }
                        95 => {
                            let _ = shot.save_screenshot_to_disk(
                                win,
                                format!(r"{out_dir}\shot_3_bench_press.png"),
                            );
                        }
                        110 => {
                            // Vista 4: Exterior completo del gimnasio (Gym.jpg) al alejar el zoom
                            selection.forced_pose = None;
                            if let Ok(mut tf) = player_q.get_single_mut() {
                                tf.translation = Vec3::new(0.0, 0.0, 0.0);
                            }
                            cam_settings.distance = 29.0;
                            cam_settings.yaw = 0.06;
                            cam_settings.pitch = -0.18;
                            cam_settings.pivot_height = 2.6;
                        }
                        130 => {
                            let _ = shot.save_screenshot_to_disk(
                                win,
                                format!(r"{out_dir}\shot_4_exterior.png"),
                            );
                        }
                        150 => {
                            exit.send(AppExit::Success);
                        }
                        _ => {}
                    }
                },
            )
            .run();
    }
}

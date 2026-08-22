//! Limen desktop debug (S2). Fake head, two hand proxies, one gold orb.
//!
//! Bevy owns main — never `#[tokio::main]`. No WS, no Palm, no OpenXR.
//! `crates/limen` stays Bevy-free.

mod poke;

use bevy::log::LogPlugin;
use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};
use bevy::window::{PresentMode, PrimaryWindow};

use poke::{emit_grant, ray_hits_sphere, FAKE_ACTION, FAKE_NONCE, ORB_RADIUS};

const HEAD_POS: Vec3 = Vec3::new(0.0, 1.32, 0.0);
const ORB_POS: Vec3 = Vec3::new(0.0, 1.22, -0.42);
const LEFT_HAND_POS: Vec3 = Vec3::new(-0.20, 1.08, -0.18);
const RIGHT_HAND_IDLE: Vec3 = Vec3::new(0.20, 1.08, -0.18);
const HEAD_RADIUS: f32 = 0.11;
const HAND_RADIUS: f32 = 0.035;
const PULSE_SECS: f32 = 0.28;

fn main() {
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Limen".into(),
                    resolution: (1280, 800).into(),
                    present_mode: PresentMode::AutoVsync,
                    ..default()
                }),
                ..default()
            })
            .set(LogPlugin {
                filter: format!("{},limen_app=info", bevy::log::DEFAULT_FILTER),
                ..default()
            }),
    )
    .insert_resource(ClearColor(Color::srgb(0.045, 0.038, 0.032)))
    .add_systems(Startup, spawn_rig)
    .add_systems(
        Update,
        (
            poke_orb,
            follow_right_hand,
            decay_pulse,
            quit_on_escape,
            f12_shot,
            auto_shot,
        ),
    );

    if let Ok(path) = std::env::var("LIMEN_SHOT") {
        app.insert_resource(AutoShot { path });
    }

    app.run();
}

#[derive(Component)]
struct GoldOrb {
    action: u64,
    nonce: u64,
}

#[derive(Component)]
struct OrbPulse(f32);

#[derive(Component)]
struct RightHand;

#[derive(Resource)]
struct AutoShot {
    path: String,
}

fn spawn_rig(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn(AmbientLight {
        color: Color::srgb(0.55, 0.48, 0.40),
        brightness: 120.0,
        ..default()
    });
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(1.0, 0.94, 0.82),
            illuminance: 2_400.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::default().looking_to(Vec3::new(-0.35, -0.8, -0.45), Vec3::Y),
    ));

    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.62, 1.48, 0.72).looking_at(ORB_POS, Vec3::Y),
        Projection::Perspective(PerspectiveProjection {
            fov: 48.0_f32.to_radians(),
            near: 0.05,
            far: 40.0,
            ..default()
        }),
    ));

    // Floor — the room stand-in. Not chrome.
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(6.0, 0.02, 6.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.09, 0.08, 0.07),
            perceptual_roughness: 0.92,
            metallic: 0.0,
            ..default()
        })),
        Transform::from_xyz(0.0, -0.01, -0.4),
    ));

    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(HEAD_RADIUS))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.22, 0.18, 0.16),
            perceptual_roughness: 0.72,
            metallic: 0.04,
            ..default()
        })),
        Transform::from_translation(HEAD_POS),
    ));

    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(HAND_RADIUS))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.42, 0.38, 0.34),
            perceptual_roughness: 0.55,
            metallic: 0.12,
            ..default()
        })),
        Transform::from_translation(LEFT_HAND_POS),
    ));

    commands.spawn((
        RightHand,
        Mesh3d(meshes.add(Sphere::new(HAND_RADIUS))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.48, 0.44, 0.38),
            perceptual_roughness: 0.5,
            metallic: 0.14,
            ..default()
        })),
        Transform::from_translation(RIGHT_HAND_IDLE),
    ));

    commands.spawn((
        GoldOrb {
            action: FAKE_ACTION,
            nonce: FAKE_NONCE,
        },
        OrbPulse(0.0),
        Mesh3d(meshes.add(Sphere::new(ORB_RADIUS))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.83, 0.65, 0.22),
            perceptual_roughness: 0.28,
            metallic: 0.92,
            emissive: LinearRgba::new(0.38, 0.24, 0.05, 1.0) * 2.2,
            ..default()
        })),
        Transform::from_translation(ORB_POS),
    ));

    bevy::log::info!(
        "desktop debug: click the gold orb (grant JSON on stderr). Esc quits. F12 shots."
    );
}

fn poke_orb(
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform)>,
    mut orbs: Query<(&GoldOrb, &GlobalTransform, &mut OrbPulse)>,
) {
    if !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    let Ok(window) = windows.single() else {
        return;
    };
    let Some(cursor) = window.cursor_position() else {
        return;
    };
    let Ok((camera, cam_tf)) = cameras.single() else {
        return;
    };
    let Ok(ray) = camera.viewport_to_world(cam_tf, cursor) else {
        return;
    };

    for (orb, tf, mut pulse) in &mut orbs {
        if ray_hits_sphere(ray.origin, *ray.direction, tf.translation(), ORB_RADIUS) {
            emit_grant(orb.action, orb.nonce);
            pulse.0 = PULSE_SECS;
        }
    }
}

fn follow_right_hand(
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform)>,
    mut hands: Query<&mut Transform, With<RightHand>>,
) {
    let Ok(mut hand) = hands.single_mut() else {
        return;
    };
    let Ok(window) = windows.single() else {
        return;
    };
    let Some(cursor) = window.cursor_position() else {
        hand.translation = RIGHT_HAND_IDLE;
        return;
    };
    let Ok((camera, cam_tf)) = cameras.single() else {
        return;
    };
    let Ok(ray) = camera.viewport_to_world(cam_tf, cursor) else {
        return;
    };
    let Some(hit) = ray.plane_intersection_point(ORB_POS, InfinitePlane3d::new(Dir3::Z)) else {
        return;
    };
    hand.translation = Vec3::new(
        hit.x.clamp(-0.08, 0.42),
        hit.y.clamp(0.96, 1.46),
        hit.z.clamp(ORB_POS.z - 0.08, ORB_POS.z + 0.12),
    );
}

fn decay_pulse(
    time: Res<Time>,
    mut q: Query<(&mut OrbPulse, &MeshMaterial3d<StandardMaterial>)>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    let dt = time.delta_secs();
    for (mut pulse, handle) in &mut q {
        pulse.0 = (pulse.0 - dt).max(0.0);
        let Some(mut mat) = mats.get_mut(&handle.0) else {
            continue;
        };
        let k = (pulse.0 / PULSE_SECS).clamp(0.0, 1.0);
        mat.emissive = LinearRgba::new(0.38, 0.24, 0.05, 1.0) * (2.2 + 10.0 * k);
    }
}

fn quit_on_escape(keys: Res<ButtonInput<KeyCode>>, mut exit: MessageWriter<AppExit>) {
    if keys.just_pressed(KeyCode::Escape) {
        exit.write(AppExit::Success);
    }
}

fn shot_frame() -> u32 {
    std::env::var("LIMEN_SHOT_FRAME")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(90)
}

fn f12_shot(keys: Res<ButtonInput<KeyCode>>, mut commands: Commands) {
    if keys.just_pressed(KeyCode::F12) {
        std::fs::create_dir_all("screenshots").ok();
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(format!("screenshots/limen_{stamp}.png")));
    }
}

fn auto_shot(
    shot: Option<Res<AutoShot>>,
    mut frame: Local<u32>,
    mut commands: Commands,
    mut exit: MessageWriter<AppExit>,
) {
    let Some(shot) = shot else {
        return;
    };
    *frame += 1;
    if *frame == shot_frame() {
        if let Some(parent) = std::path::Path::new(&shot.path).parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent).ok();
            }
        }
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(shot.path.clone()));
    }
    if *frame == shot_frame() + 110 {
        exit.write(AppExit::Success);
    }
}

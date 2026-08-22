//! Limen desktop debug (S2). Fake head, two hand proxies, one gold orb.
//!
//! Bevy owns main — never `#[tokio::main]`. No WS, no Palm, no OpenXR.
//! `crates/limen` stays Bevy-free.

mod poke;

use bevy::log::LogPlugin;
use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};
use bevy::window::PresentMode;

use poke::{emit_grant, FAKE_ACTION, FAKE_NONCE, ORB_RADIUS};

const HEAD_POS: Vec3 = Vec3::new(0.0, 1.32, 0.0);
const ORB_POS: Vec3 = Vec3::new(0.0, 1.22, -0.42);
const LEFT_HAND_POS: Vec3 = Vec3::new(-0.22, 1.08, -0.18);
const RIGHT_HAND_POS: Vec3 = Vec3::new(0.22, 1.08, -0.18);
const HEAD_RADIUS: f32 = 0.11;
const HAND_RADIUS: f32 = 0.035;
const PULSE_SECS: f32 = 0.35;
const EMISSIVE_IDLE: LinearRgba = LinearRgba::new(0.38, 0.24, 0.05, 1.0);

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
    .add_plugins(MeshPickingPlugin)
    .insert_resource(MeshPickingSettings {
        require_markers: true,
        ..default()
    })
    .insert_resource(ClearColor(Color::srgb(0.045, 0.038, 0.032)))
    .add_systems(Startup, spawn_rig)
    .add_systems(
        Update,
        (
            poke_from_space,
            breathe_orb,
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
struct OrbHover(bool);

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
        MeshPickingCamera,
        Transform::from_xyz(0.48, 1.40, 0.52).looking_at(ORB_POS, Vec3::Y),
        Projection::Perspective(PerspectiveProjection {
            fov: 42.0_f32.to_radians(),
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
        Pickable::IGNORE,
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
        Pickable::IGNORE,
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
        Pickable::IGNORE,
    ));

    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(HAND_RADIUS))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.48, 0.44, 0.38),
            perceptual_roughness: 0.5,
            metallic: 0.14,
            ..default()
        })),
        Transform::from_translation(RIGHT_HAND_POS),
        Pickable::IGNORE,
    ));

    commands
        .spawn((
            GoldOrb {
                action: FAKE_ACTION,
                nonce: FAKE_NONCE,
            },
            OrbPulse(0.0),
            OrbHover(false),
            Pickable::default(),
            Mesh3d(meshes.add(Sphere::new(ORB_RADIUS))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgb(0.83, 0.65, 0.22),
                perceptual_roughness: 0.28,
                metallic: 0.92,
                emissive: EMISSIVE_IDLE * 2.2,
                ..default()
            })),
            Transform::from_translation(ORB_POS),
        ))
        .observe(on_orb_over)
        .observe(on_orb_out)
        .observe(on_orb_click);

    bevy::log::info!(
        "desktop debug: hover the gold orb (it brightens), click or Space to grant. Esc quits. F12 shots."
    );
}

fn grant_orb(orb: &GoldOrb, pulse: &mut OrbPulse) {
    emit_grant(orb.action, orb.nonce);
    pulse.0 = PULSE_SECS;
    bevy::log::info!("granted action={} nonce={}", orb.action, orb.nonce);
}

fn on_orb_over(over: On<Pointer<Over>>, mut hovers: Query<&mut OrbHover>) {
    if let Ok(mut hover) = hovers.get_mut(over.entity) {
        hover.0 = true;
    }
}

fn on_orb_out(out: On<Pointer<Out>>, mut hovers: Query<&mut OrbHover>) {
    if let Ok(mut hover) = hovers.get_mut(out.entity) {
        hover.0 = false;
    }
}

fn on_orb_click(
    click: On<Pointer<Click>>,
    orbs: Query<&GoldOrb>,
    mut pulses: Query<&mut OrbPulse>,
) {
    if click.button != PointerButton::Primary {
        return;
    }
    let Ok(orb) = orbs.get(click.entity) else {
        return;
    };
    let Ok(mut pulse) = pulses.get_mut(click.entity) else {
        return;
    };
    grant_orb(orb, &mut pulse);
}

fn poke_from_space(keys: Res<ButtonInput<KeyCode>>, mut q: Query<(&GoldOrb, &mut OrbPulse)>) {
    if !keys.just_pressed(KeyCode::Space) {
        return;
    }
    for (orb, mut pulse) in &mut q {
        grant_orb(orb, &mut pulse);
    }
}

fn breathe_orb(
    time: Res<Time>,
    mut q: Query<(
        &mut OrbPulse,
        &OrbHover,
        &MeshMaterial3d<StandardMaterial>,
        &mut Transform,
    )>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    let dt = time.delta_secs();
    let breath = 0.55 + 0.45 * (time.elapsed_secs() * 1.7).sin();
    for (mut pulse, hover, handle, mut tf) in &mut q {
        pulse.0 = (pulse.0 - dt).max(0.0);
        let flash = (pulse.0 / PULSE_SECS).clamp(0.0, 1.0);
        let hover_k = if hover.0 { 1.0 } else { 0.0 };
        let gain = 1.6 + 1.4 * breath + 6.0 * hover_k + 12.0 * flash;
        if let Some(mut mat) = mats.get_mut(&handle.0) {
            mat.emissive = EMISSIVE_IDLE * gain;
        }
        let scale = 1.0 + 0.07 * hover_k + 0.12 * flash;
        tf.scale = Vec3::splat(scale);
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

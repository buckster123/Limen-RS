//! Limen desktop debug. Fake head, two hand proxies, gold orb, thought ribbon.
//!
//! Bevy owns main — never `#[tokio::main]`. No Palm, no OpenXR.
//! `crates/limen` stays Bevy-free.

mod net;
mod poke;
mod ribbon;

use std::path::PathBuf;

use bevy::gltf::GltfAssetLabel;
use bevy::log::LogPlugin;
use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};
use bevy::window::PresentMode;
use bevy::world_serialization::WorldInstanceReady;

use limen::{HumanAct, PhenomenonIntent};
use poke::{emit_grant, FAKE_ACTION, FAKE_NONCE};

use net::{NetEvent, NetInbox, NetOutbox};
use ribbon::RibbonBuf;

/// Fable's P0 gold_v1 — caustic glass (the poke orb).
const ORB_GLB: &str = "phenomena/orb/gold_v1/limen_orb_gold_v1.glb";
/// gold_v2 liquid metal — desktop fake-head stand-in. Keeper for a later class.
const HEAD_GLB: &str = "phenomena/orb/gold_v2/limen_orb_gold_v2.glb";

const HEAD_POS: Vec3 = Vec3::new(0.0, 1.32, 0.0);
const ORB_POS: Vec3 = Vec3::new(0.08, 1.24, -0.32);
const CAMERA_POS: Vec3 = Vec3::new(0.58, 1.42, 0.62);
const LOOK_AT: Vec3 = Vec3::new(0.0, 1.26, -0.18);
const LEFT_HAND_POS: Vec3 = Vec3::new(-0.28, 1.05, -0.18);
const RIGHT_HAND_POS: Vec3 = Vec3::new(0.28, 1.05, -0.18);
/// Desktop-debug prompt when Enter is pressed and LIMEN_PROMPT is unset.
const DESKTOP_PROMPT: &str = "Greet this room in one short sentence. Do not use tools.";
const HAND_RADIUS: f32 = 0.04;
/// Authored radius of the gold glbs (0.09 m diameter).
const GLB_RADIUS: f32 = 0.045;
/// Scale v2 up to a head-sized presence. Scale v1 so the filaments actually read.
const HEAD_SCALE: f32 = 0.12 / GLB_RADIUS;
const ORB_SCALE: f32 = 0.11 / GLB_RADIUS;
const PULSE_SECS: f32 = 0.35;

fn workspace_assets() -> String {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../assets")
        .to_string_lossy()
        .into_owned()
}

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
            })
            .set(AssetPlugin {
                file_path: workspace_assets(),
                ..default()
            }),
    )
    .add_plugins(MeshPickingPlugin)
    .insert_resource(MeshPickingSettings {
        require_markers: true,
        ..default()
    })
    .insert_resource(ClearColor(Color::srgb(0.045, 0.038, 0.032)));
    let (inbox, outbox) = net::boot();
    app.insert_resource(inbox)
        .insert_resource(outbox)
        .insert_resource(Weather::default())
        .insert_resource(ribbon::seed_for_shot())
        .add_systems(Startup, spawn_rig)
        .add_systems(
            Update,
            (
                drain_net,
                apply_weather,
                ribbon::sync,
                ribbon::demo_from_r,
                prompt_from_enter,
                send_limen_prompt,
                poke_from_space,
                decay_pulse,
                sync_orb_clips,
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

#[derive(Component, Clone)]
struct OrbClips {
    graph: Handle<AnimationGraph>,
    idle: AnimationNodeIndex,
    hover: AnimationNodeIndex,
    grant: AnimationNodeIndex,
}

#[derive(Component)]
struct HeadProxy;

#[derive(Component, Clone)]
struct HeadClips {
    graph: Handle<AnimationGraph>,
    idle: AnimationNodeIndex,
}

#[derive(Resource)]
struct AutoShot {
    path: String,
}

#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug)]
enum WeatherKind {
    Gone,
    Settled,
    Thinking,
    Error,
}

#[derive(Resource)]
struct Weather {
    kind: WeatherKind,
    error_t: f32,
    session_id: Option<u64>,
}

impl Default for Weather {
    fn default() -> Self {
        Self {
            kind: WeatherKind::Gone,
            error_t: 0.0,
            session_id: None,
        }
    }
}

fn spawn_rig(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    asset_server: Res<AssetServer>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    commands.spawn(AmbientLight {
        color: Color::srgb(0.55, 0.48, 0.40),
        brightness: 220.0,
        ..default()
    });
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(1.0, 0.94, 0.82),
            illuminance: 5_500.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::default().looking_to(Vec3::new(-0.35, -0.8, -0.45), Vec3::Y),
    ));
    // Fill so the transmissive shell has something to refract. A void reads as a
    // black marble — same note as gold_v2's README (image lighting).
    commands.spawn((
        PointLight {
            color: Color::srgb(1.0, 0.93, 0.82),
            intensity: 120_000.0,
            range: 4.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(0.35, 1.55, 0.45),
    ));

    commands.spawn((
        Camera3d::default(),
        MeshPickingCamera,
        Transform::from_translation(CAMERA_POS).looking_at(LOOK_AT, Vec3::Y),
        Projection::Perspective(PerspectiveProjection {
            fov: 40.0_f32.to_radians(),
            near: 0.05,
            far: 40.0,
            ..default()
        }),
    ));

    // Floor — the room stand-in. Not chrome.
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(6.0, 0.02, 6.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.28, 0.22, 0.16),
            perceptual_roughness: 0.85,
            metallic: 0.0,
            ..default()
        })),
        Transform::from_xyz(0.0, -0.01, -0.4),
        Pickable::IGNORE,
    ));

    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(5.0, 2.6, 0.04))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.42, 0.36, 0.30),
            perceptual_roughness: 0.92,
            metallic: 0.0,
            ..default()
        })),
        Transform::from_xyz(-0.15, 1.25, -1.35),
        Pickable::IGNORE,
    ));

    ribbon::spawn(
        &mut commands,
        &mut meshes,
        &mut materials,
        &mut images,
        CAMERA_POS,
    );

    let (head_graph, head_nodes) = AnimationGraph::from_clips([
        asset_server.load(GltfAssetLabel::Animation(0).from_asset(HEAD_GLB))
    ]);
    commands
        .spawn((
            HeadProxy,
            HeadClips {
                graph: graphs.add(head_graph),
                idle: head_nodes[0],
            },
            WorldAssetRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset(HEAD_GLB))),
            Transform::from_translation(HEAD_POS).with_scale(Vec3::splat(HEAD_SCALE)),
        ))
        .observe(on_head_scene_ready);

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

    let (graph, nodes) = AnimationGraph::from_clips([
        asset_server.load(GltfAssetLabel::Animation(0).from_asset(ORB_GLB)), // idle
        asset_server.load(GltfAssetLabel::Animation(1).from_asset(ORB_GLB)), // hover
        asset_server.load(GltfAssetLabel::Animation(2).from_asset(ORB_GLB)), // grant
    ]);
    commands
        .spawn((
            GoldOrb {
                action: FAKE_ACTION,
                nonce: FAKE_NONCE,
            },
            OrbPulse(0.0),
            OrbHover(false),
            OrbClips {
                graph: graphs.add(graph),
                idle: nodes[0],
                hover: nodes[1],
                grant: nodes[2],
            },
            WorldAssetRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset(ORB_GLB))),
            Transform::from_translation(ORB_POS).with_scale(Vec3::splat(ORB_SCALE)),
        ))
        .observe(on_orb_scene_ready)
        .observe(on_orb_over)
        .observe(on_orb_out)
        .observe(on_orb_click);

    bevy::log::info!(
        "desktop debug: gold_v2 head, gold_v1 glass orb, thought ribbon. Hover / click / Space grants. Enter prompts the node. R replays a local ribbon. Esc quits. F12 shots."
    );
}

fn drain_net(inbox: Res<NetInbox>, mut weather: ResMut<Weather>, mut ribbon: ResMut<RibbonBuf>) {
    for ev in inbox.drain(32) {
        match ev {
            NetEvent::Gone { reason } => {
                bevy::log::warn!("node gone: {reason}");
                weather.kind = WeatherKind::Gone;
                weather.session_id = None;
            }
            NetEvent::SessionInit {
                session_id,
                history_len,
            } => {
                weather.kind = WeatherKind::Settled;
                weather.session_id = Some(session_id);
                ribbon.clear();
                bevy::log::info!("weather settled session={session_id} history={history_len}");
            }
            NetEvent::Intent(intent) => match intent {
                PhenomenonIntent::WeatherSettle { .. } => {
                    weather.kind = WeatherKind::Settled;
                }
                PhenomenonIntent::RibbonFinish => {
                    weather.kind = WeatherKind::Settled;
                    ribbon.finish();
                }
                PhenomenonIntent::RibbonAppend { delta } => {
                    ribbon.append(&delta);
                    bevy::log::info!(
                        "ribbon append +{} now={}",
                        delta.chars().count(),
                        ribbon.text.chars().count()
                    );
                }
                PhenomenonIntent::WeatherThinking { .. } => {
                    weather.kind = WeatherKind::Thinking;
                }
                PhenomenonIntent::WeatherError { message } => {
                    bevy::log::warn!("weather error: {message}");
                    weather.kind = WeatherKind::Error;
                    weather.error_t = 0.6;
                }
                other => {
                    bevy::log::debug!("intent (later slice): {other:?}");
                }
            },
            NetEvent::Undecodable { type_tag, error } => {
                bevy::log::warn!("undecodable type={type_tag} err={error}");
            }
        }
    }
}

fn prompt_from_enter(
    keys: Res<ButtonInput<KeyCode>>,
    weather: Res<Weather>,
    outbox: Res<NetOutbox>,
) {
    if !(keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::NumpadEnter)) {
        return;
    }
    send_prompt(&weather, &outbox, None);
}

fn send_limen_prompt(mut done: Local<bool>, weather: Res<Weather>, outbox: Res<NetOutbox>) {
    if *done || weather.session_id.is_none() {
        return;
    }
    let Ok(text) = std::env::var("LIMEN_PROMPT") else {
        return;
    };
    if text.is_empty() {
        return;
    }
    *done = true;
    send_prompt(&weather, &outbox, Some(text));
}

fn send_prompt(weather: &Weather, outbox: &NetOutbox, override_text: Option<String>) {
    if weather.session_id.is_none() {
        bevy::log::warn!("no node — not sending prompt");
        return;
    }
    let text = override_text.unwrap_or_else(|| {
        std::env::var("LIMEN_PROMPT")
            .ok()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| DESKTOP_PROMPT.to_owned())
    });
    let n = text.chars().count();
    match outbox.send_act(&HumanAct::Prompt { text }) {
        Ok(()) => bevy::log::info!("user_prompt chars={n}"),
        Err(e) => bevy::log::warn!("user_prompt not sent: {e}"),
    }
}

fn apply_weather(
    time: Res<Time>,
    mut weather: ResMut<Weather>,
    mut clear: ResMut<ClearColor>,
    mut ambient: Query<&mut AmbientLight>,
    mut windows: Query<&mut Window>,
) {
    if weather.error_t > 0.0 {
        weather.error_t = (weather.error_t - time.delta_secs()).max(0.0);
        if weather.error_t == 0.0 && weather.kind == WeatherKind::Error {
            weather.kind = WeatherKind::Settled;
        }
    }
    let t = time.elapsed_secs();
    let (clear_c, amb_color, amb_bright, title) = match weather.kind {
        WeatherKind::Gone => (
            Color::srgb(0.012, 0.01, 0.016),
            Color::srgb(0.16, 0.14, 0.16),
            28.0,
            "Limen · no node".to_owned(),
        ),
        WeatherKind::Settled => (
            Color::srgb(0.045, 0.038, 0.032),
            Color::srgb(0.55, 0.48, 0.40),
            220.0,
            weather
                .session_id
                .map(|id| format!("Limen · session {id}"))
                .unwrap_or_else(|| "Limen · connected".into()),
        ),
        WeatherKind::Thinking => {
            let pulse = 0.5 + 0.5 * (t * 3.2).sin();
            (
                Color::srgb(0.06, 0.06, 0.07),
                Color::srgb(0.62, 0.62, 0.70),
                180.0 + 90.0 * pulse,
                weather
                    .session_id
                    .map(|id| format!("Limen · session {id} · thinking"))
                    .unwrap_or_else(|| "Limen · thinking".into()),
            )
        }
        WeatherKind::Error => (
            Color::srgb(0.12, 0.04, 0.16),
            Color::srgb(0.45, 0.22, 0.55),
            280.0,
            "Limen · error".into(),
        ),
    };
    clear.0 = clear_c;
    if let Ok(mut light) = ambient.single_mut() {
        light.color = amb_color;
        light.brightness = amb_bright;
    }
    if let Ok(mut window) = windows.single_mut() {
        if window.title != title {
            window.title = title;
        }
    }
}

fn grant_orb(orb: &GoldOrb, pulse: &mut OrbPulse) {
    emit_grant(orb.action, orb.nonce);
    pulse.0 = PULSE_SECS;
    bevy::log::info!("granted action={} nonce={}", orb.action, orb.nonce);
}

fn orb_root(
    start: Entity,
    orbs: &Query<(), With<GoldOrb>>,
    parents: &Query<&ChildOf>,
) -> Option<Entity> {
    let mut e = start;
    loop {
        if orbs.contains(e) {
            return Some(e);
        }
        let Ok(parent) = parents.get(e) else {
            return None;
        };
        e = parent.parent();
    }
}

#[allow(clippy::too_many_arguments)]
fn on_orb_scene_ready(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    children: Query<&Children>,
    clips: Query<&OrbClips>,
    mut players: Query<&mut AnimationPlayer>,
    meshes: Query<(), With<Mesh3d>>,
    names: Query<&Name>,
    parents: Query<&ChildOf>,
    mat_handles: Query<&MeshMaterial3d<StandardMaterial>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    let Ok(clips) = clips.get(ready.entity) else {
        return;
    };
    for child in children.iter_descendants(ready.entity) {
        if let Ok(mut player) = players.get_mut(child) {
            player.play(clips.idle).repeat();
            commands
                .entity(child)
                .insert(AnimationGraphHandle(clips.graph.clone()));
        }
        let name = gltf_name(child, &names, &parents);
        let shell = name.contains("limen_orb_gold_v1_shell") || name == "limen_orb_gold_v1";
        let fire = name.contains("wisp") || name.contains("core");
        if meshes.contains(child) {
            // Poke the glass shell; inner wisps would steal hits and flicker hover.
            commands.entity(child).insert(if shell {
                Pickable::default()
            } else {
                Pickable::IGNORE
            });
        }
        // Bevy draws specular transmission *before* alpha blend, so the BLEND
        // wisps are invisible through the shell. Desktop degrades to tinted
        // glass (same note as gold_v1 README / Quest). Inner fire stays emissive.
        if let Ok(handle) = mat_handles.get(child) {
            if let Some(mut mat) = mats.get_mut(&handle.0) {
                if shell {
                    mat.specular_transmission = 0.0;
                    mat.alpha_mode = AlphaMode::Blend;
                    mat.base_color = Color::srgba(0.93, 0.88, 0.78, 0.14);
                    mat.perceptual_roughness = 0.08;
                } else if fire {
                    mat.emissive = LinearRgba::new(1.0, 0.72, 0.28, 1.0) * 12.0;
                }
            }
        }
    }
}

fn on_head_scene_ready(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    children: Query<&Children>,
    clips: Query<&HeadClips, With<HeadProxy>>,
    mut players: Query<&mut AnimationPlayer>,
    meshes: Query<(), With<Mesh3d>>,
) {
    let Ok(clips) = clips.get(ready.entity) else {
        return;
    };
    for child in children.iter_descendants(ready.entity) {
        if let Ok(mut player) = players.get_mut(child) {
            player.play(clips.idle).repeat();
            commands
                .entity(child)
                .insert(AnimationGraphHandle(clips.graph.clone()));
        }
        if meshes.contains(child) {
            commands.entity(child).insert(Pickable::IGNORE);
        }
    }
}

fn gltf_name(mut e: Entity, names: &Query<&Name>, parents: &Query<&ChildOf>) -> String {
    loop {
        if let Ok(n) = names.get(e) {
            return n.as_str().to_owned();
        }
        let Ok(parent) = parents.get(e) else {
            return String::new();
        };
        e = parent.parent();
    }
}

fn on_orb_over(
    over: On<Pointer<Over>>,
    orbs: Query<(), With<GoldOrb>>,
    parents: Query<&ChildOf>,
    mut hovers: Query<&mut OrbHover>,
) {
    let Some(root) = orb_root(over.entity, &orbs, &parents) else {
        return;
    };
    if let Ok(mut hover) = hovers.get_mut(root) {
        hover.0 = true;
    }
}

fn on_orb_out(
    out: On<Pointer<Out>>,
    orbs: Query<(), With<GoldOrb>>,
    parents: Query<&ChildOf>,
    mut hovers: Query<&mut OrbHover>,
) {
    let Some(root) = orb_root(out.entity, &orbs, &parents) else {
        return;
    };
    if let Ok(mut hover) = hovers.get_mut(root) {
        hover.0 = false;
    }
}

fn on_orb_click(
    click: On<Pointer<Click>>,
    orbs: Query<&GoldOrb>,
    markers: Query<(), With<GoldOrb>>,
    parents: Query<&ChildOf>,
    mut pulses: Query<&mut OrbPulse>,
) {
    if click.button != PointerButton::Primary {
        return;
    }
    let Some(root) = orb_root(click.entity, &markers, &parents) else {
        return;
    };
    let Ok(orb) = orbs.get(root) else {
        return;
    };
    let Ok(mut pulse) = pulses.get_mut(root) else {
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

fn decay_pulse(time: Res<Time>, mut q: Query<&mut OrbPulse>) {
    let dt = time.delta_secs();
    for mut pulse in &mut q {
        pulse.0 = (pulse.0 - dt).max(0.0);
    }
}

fn sync_orb_clips(
    orbs: Query<(Entity, &OrbHover, &OrbPulse, &OrbClips)>,
    children: Query<&Children>,
    mut players: Query<&mut AnimationPlayer>,
) {
    for (root, hover, pulse, clips) in &orbs {
        for child in children.iter_descendants(root) {
            let Ok(mut player) = players.get_mut(child) else {
                continue;
            };
            if pulse.0 > 0.0 {
                if !player.is_playing_animation(clips.grant) {
                    player.stop_all();
                    player.start(clips.grant);
                }
            } else if hover.0 {
                if !player.is_playing_animation(clips.hover) {
                    player.stop_all();
                    player.play(clips.hover).repeat();
                }
            } else if !player.is_playing_animation(clips.idle) || player.all_finished() {
                player.stop_all();
                player.play(clips.idle).repeat();
            }
        }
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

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

use limen::{HumanAct, OrbClass, PhenomenonIntent};
use poke::{emit_decision, FAKE_ACTION, FAKE_NONCE};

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
const DENY_SECS: f32 = 0.6;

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
                poke_from_keys,
                cycle_orb_class,
                tint_orb_class,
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
    class: OrbClass,
    /// True only for a pending that arrived as `approval_pending`. Fake desktop
    /// pokes never go on the wire (FAKE_NONCE is not a live capability).
    live: bool,
}

#[derive(Component)]
struct OrbPulse(f32);

#[derive(Component)]
struct OrbDeny(f32);

#[derive(Component)]
struct OrbHover(bool);

#[derive(Component)]
struct OrbTinted(OrbClass);

#[derive(Component, Clone)]
struct OrbClips {
    graph: Handle<AnimationGraph>,
    idle: AnimationNodeIndex,
    hover: AnimationNodeIndex,
    grant: AnimationNodeIndex,
    deny: AnimationNodeIndex,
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
        asset_server.load(GltfAssetLabel::Animation(3).from_asset(ORB_GLB)), // deny
    ]);
    commands
        .spawn((
            GoldOrb {
                action: FAKE_ACTION,
                nonce: FAKE_NONCE,
                class: class_from_env(),
                live: false,
            },
            OrbPulse(0.0),
            OrbDeny(0.0),
            OrbHover(false),
            OrbClips {
                graph: graphs.add(graph),
                idle: nodes[0],
                hover: nodes[1],
                grant: nodes[2],
                deny: nodes[3],
            },
            WorldAssetRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset(ORB_GLB))),
            Transform::from_translation(ORB_POS).with_scale(Vec3::splat(ORB_SCALE)),
        ))
        .observe(on_orb_scene_ready)
        .observe(on_orb_over)
        .observe(on_orb_out)
        .observe(on_orb_click);

    bevy::log::info!(
        "desktop debug: gold_v2 head, gold_v1 glass orb, thought ribbon. Hover / click / Space grants, right-click / D denies. V cycles class (look-dev). Enter prompts. R replays a local ribbon. Esc quits. F12 shots."
    );
}

fn drain_net(
    inbox: Res<NetInbox>,
    mut weather: ResMut<Weather>,
    mut ribbon: ResMut<RibbonBuf>,
    mut orbs: Query<&mut GoldOrb>,
) {
    for ev in inbox.drain(32) {
        match ev {
            NetEvent::Gone { reason } => {
                bevy::log::warn!("node gone: {reason}");
                weather.kind = WeatherKind::Gone;
                weather.session_id = None;
                reset_orbs(&mut orbs);
            }
            NetEvent::SessionInit {
                session_id,
                history_len,
            } => {
                weather.kind = WeatherKind::Settled;
                weather.session_id = Some(session_id);
                ribbon.clear();
                reset_orbs(&mut orbs);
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
                PhenomenonIntent::OrbSpawn {
                    action,
                    nonce,
                    class,
                    tool,
                    ..
                } => {
                    for mut orb in &mut orbs {
                        orb.action = action;
                        orb.nonce = nonce;
                        orb.class = class;
                        orb.live = true;
                    }
                    bevy::log::info!(
                        "orb spawn action={action} nonce={nonce} class={class:?} tool={tool}"
                    );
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

fn reset_orbs(orbs: &mut Query<&mut GoldOrb>) {
    let class = class_from_env();
    for mut orb in orbs.iter_mut() {
        orb.action = FAKE_ACTION;
        orb.nonce = FAKE_NONCE;
        orb.class = class;
        orb.live = false;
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

fn decide_orb(
    orb: &mut GoldOrb,
    pulse: &mut OrbPulse,
    deny: &mut OrbDeny,
    granted: bool,
    outbox: &NetOutbox,
    session: Option<u64>,
) {
    emit_decision(orb.action, orb.nonce, granted);
    if granted {
        pulse.0 = PULSE_SECS;
        deny.0 = 0.0;
    } else {
        deny.0 = DENY_SECS;
        pulse.0 = 0.0;
    }
    let verb = if granted { "grant" } else { "deny" };
    if orb.live {
        if session.is_some() {
            let act = HumanAct::Approve {
                action: orb.action,
                nonce: orb.nonce,
                granted,
            };
            match outbox.send_act(&act) {
                Ok(()) => {
                    bevy::log::info!(
                        "user_approval {verb} action={} nonce={}",
                        orb.action,
                        orb.nonce
                    );
                    orb.live = false;
                }
                Err(e) => bevy::log::warn!("user_approval not sent: {e}"),
            }
        } else {
            bevy::log::warn!("live orb but no session — not sending {verb}");
        }
    } else {
        bevy::log::info!(
            "desktop fake {verb} action={} nonce={}",
            orb.action,
            orb.nonce
        );
    }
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
    orbs: Query<&GoldOrb>,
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
    let class = orbs
        .get(ready.entity)
        .map(|o| o.class)
        .unwrap_or(OrbClass::Gold);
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
                    mat.perceptual_roughness = 0.08;
                    apply_class_shell(&mut mat, class);
                } else if fire {
                    apply_class_fire(&mut mat, class);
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

#[allow(clippy::too_many_arguments)]
fn on_orb_click(
    click: On<Pointer<Click>>,
    mut orbs: Query<&mut GoldOrb>,
    markers: Query<(), With<GoldOrb>>,
    parents: Query<&ChildOf>,
    mut pulses: Query<&mut OrbPulse>,
    mut denies: Query<&mut OrbDeny>,
    outbox: Res<NetOutbox>,
    weather: Res<Weather>,
) {
    let granted = match click.button {
        PointerButton::Primary => true,
        PointerButton::Secondary => false,
        _ => return,
    };
    let Some(root) = orb_root(click.entity, &markers, &parents) else {
        return;
    };
    let Ok(mut orb) = orbs.get_mut(root) else {
        return;
    };
    let Ok(mut pulse) = pulses.get_mut(root) else {
        return;
    };
    let Ok(mut deny) = denies.get_mut(root) else {
        return;
    };
    decide_orb(
        &mut orb,
        &mut pulse,
        &mut deny,
        granted,
        &outbox,
        weather.session_id,
    );
}

fn poke_from_keys(
    keys: Res<ButtonInput<KeyCode>>,
    mut q: Query<(&mut GoldOrb, &mut OrbPulse, &mut OrbDeny)>,
    outbox: Res<NetOutbox>,
    weather: Res<Weather>,
) {
    let granted = if keys.just_pressed(KeyCode::Space) {
        true
    } else if keys.just_pressed(KeyCode::KeyD) {
        false
    } else {
        return;
    };
    for (mut orb, mut pulse, mut deny) in &mut q {
        decide_orb(
            &mut orb,
            &mut pulse,
            &mut deny,
            granted,
            &outbox,
            weather.session_id,
        );
    }
}

fn class_from_env() -> OrbClass {
    match std::env::var("LIMEN_ORB_CLASS").ok().as_deref() {
        Some("violet") => OrbClass::Violet,
        Some("copper") => OrbClass::Copper,
        _ => OrbClass::Gold,
    }
}

fn cycle_orb_class(keys: Res<ButtonInput<KeyCode>>, mut q: Query<&mut GoldOrb>) {
    if !keys.just_pressed(KeyCode::KeyV) {
        return;
    }
    for mut orb in &mut q {
        orb.class = match orb.class {
            OrbClass::Gold => OrbClass::Copper,
            OrbClass::Copper => OrbClass::Violet,
            OrbClass::Violet => OrbClass::Gold,
        };
        bevy::log::info!("orb class look-dev {:?}", orb.class);
    }
}

fn apply_class_shell(mat: &mut StandardMaterial, class: OrbClass) {
    match class {
        OrbClass::Gold => {
            mat.base_color = Color::srgba(0.93, 0.88, 0.78, 0.14);
            mat.emissive = LinearRgba::BLACK;
        }
        OrbClass::Copper => {
            mat.base_color = Color::srgba(0.95, 0.42, 0.12, 0.28);
            mat.emissive = LinearRgba::new(1.0, 0.32, 0.06, 1.0) * 2.8;
        }
        OrbClass::Violet => {
            mat.base_color = Color::srgba(0.42, 0.20, 0.95, 0.34);
            mat.emissive = LinearRgba::new(0.42, 0.16, 1.0, 1.0) * 4.0;
        }
    }
}

fn apply_class_fire(mat: &mut StandardMaterial, class: OrbClass) {
    match class {
        OrbClass::Gold => {
            mat.base_color = Color::srgb(1.0, 0.72, 0.28);
            mat.emissive = LinearRgba::new(1.0, 0.72, 0.28, 1.0) * 12.0;
        }
        OrbClass::Copper => {
            mat.base_color = Color::srgb(1.0, 0.38, 0.10);
            mat.emissive = LinearRgba::new(1.0, 0.38, 0.08, 1.0) * 14.0;
        }
        OrbClass::Violet => {
            mat.base_color = Color::srgb(0.55, 0.22, 1.0);
            mat.emissive = LinearRgba::new(0.65, 0.25, 1.4, 1.0) * 22.0;
        }
    }
}

fn tint_orb_class(
    mut commands: Commands,
    orbs: Query<(Entity, &GoldOrb, Option<&OrbTinted>)>,
    children: Query<&Children>,
    names: Query<&Name>,
    parents: Query<&ChildOf>,
    mat_handles: Query<&MeshMaterial3d<StandardMaterial>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    for (root, orb, tinted) in &orbs {
        if tinted.is_some_and(|t| t.0 == orb.class) {
            continue;
        }
        let mut painted = false;
        for child in children.iter_descendants(root) {
            let name = gltf_name(child, &names, &parents);
            let shell = name.contains("limen_orb_gold_v1_shell") || name == "limen_orb_gold_v1";
            let fire = name.contains("wisp") || name.contains("core");
            let Ok(handle) = mat_handles.get(child) else {
                continue;
            };
            let Some(mut mat) = mats.get_mut(&handle.0) else {
                continue;
            };
            if shell {
                apply_class_shell(&mut mat, orb.class);
                painted = true;
            } else if fire {
                apply_class_fire(&mut mat, orb.class);
                painted = true;
            }
        }
        if painted {
            bevy::log::info!("orb tinted {:?}", orb.class);
            commands.entity(root).insert(OrbTinted(orb.class));
        }
    }
}

fn decay_pulse(time: Res<Time>, mut pulses: Query<&mut OrbPulse>, mut denies: Query<&mut OrbDeny>) {
    let dt = time.delta_secs();
    for mut pulse in &mut pulses {
        pulse.0 = (pulse.0 - dt).max(0.0);
    }
    for mut deny in &mut denies {
        deny.0 = (deny.0 - dt).max(0.0);
    }
}

fn sync_orb_clips(
    orbs: Query<(Entity, &OrbHover, &OrbPulse, &OrbDeny, &OrbClips)>,
    children: Query<&Children>,
    mut players: Query<&mut AnimationPlayer>,
) {
    for (root, hover, pulse, deny, clips) in &orbs {
        for child in children.iter_descendants(root) {
            let Ok(mut player) = players.get_mut(child) else {
                continue;
            };
            if deny.0 > 0.0 {
                if !player.is_playing_animation(clips.deny) {
                    player.stop_all();
                    player.start(clips.deny);
                }
            } else if pulse.0 > 0.0 {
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

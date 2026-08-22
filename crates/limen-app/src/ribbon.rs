//! Thought ribbon: `agent_text` as a world-space strip of light.
//!
//! S4 is the first-run strip (LIMEN.md builder step 3) — wrapped type on a
//! silk quad in the room, not a HUD panel. Helix / Blender silk mesh wait.
//! Glyphs are UI-rendered onto a texture (`UiTargetCamera`); that texture
//! lives on a 3D quad. The window camera never draws the Text node.

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::RenderLayers;
use bevy::camera::RenderTarget;
use bevy::core_pipeline::Core3d;
use bevy::prelude::*;
use bevy::render::camera::CameraRenderGraph;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages};

/// Mid-field, slightly off-gaze — to the right of the gold orb, deeper than
/// the fake head. Length is real; we wrap rather than scroll.
const RIBBON_POS: Vec3 = Vec3::new(0.28, 1.42, -0.48);
const RIBBON_SIZE: Vec3 = Vec3::new(1.05, 0.18, 1.0);
const TEX_W: u32 = 2048;
const TEX_H: u32 = 320;
/// Display cap until the helix fold. Oldest glyphs fall off the origin.
pub const RIBBON_CAP: usize = 720;

/// Accumulated ribbon copy. Pure — the Bevy face paints this onto the strip.
#[derive(Resource, Debug, Clone, Default, PartialEq, Eq)]
pub struct RibbonBuf {
    pub text: String,
    pub writing: bool,
}

impl RibbonBuf {
    pub fn append(&mut self, delta: &str) {
        self.text.push_str(delta);
        trim_front(&mut self.text, RIBBON_CAP);
        self.writing = true;
    }

    pub fn finish(&mut self) {
        self.writing = false;
    }

    pub fn clear(&mut self) {
        self.text.clear();
        self.writing = false;
    }

    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }
}

fn trim_front(s: &mut String, cap: usize) {
    let n = s.chars().count();
    if n <= cap {
        return;
    }
    let skip = n - cap;
    *s = s.chars().skip(skip).collect();
}

#[derive(Component)]
pub(crate) struct RibbonInk;

#[derive(Component)]
pub(crate) struct RibbonStrip {
    ink: Handle<StandardMaterial>,
}

/// Seed a canned sentence for `LIMEN_SHOT` when no node is configured, so the
/// strip is a thing in the room in the PNG. Never fakes connected weather.
pub fn seed_for_shot() -> RibbonBuf {
    let mut buf = RibbonBuf::default();
    let shot = std::env::var("LIMEN_SHOT")
        .ok()
        .filter(|s| !s.is_empty())
        .is_some();
    let node = std::env::var("LIMEN_AGENTD")
        .ok()
        .filter(|s| !s.is_empty())
        .is_some();
    if shot && !node {
        buf.append("the weather in this room is settling.");
        buf.finish();
    }
    buf
}

pub fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
    camera_pos: Vec3,
) {
    let mut image = Image::new_fill(
        Extent3d {
            width: TEX_W,
            height: TEX_H,
            ..default()
        },
        TextureDimension::D2,
        &[0, 0, 0, 0],
        TextureFormat::Bgra8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.texture_descriptor.usage =
        TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST | TextureUsages::RENDER_ATTACHMENT;
    let image_handle = images.add(image);

    // Offscreen Camera3d, not Camera2d: the workspace Bevy features are 3d+ui
    // (no 2d render graph). Layer 1 sees none of the room.
    let texture_camera = commands
        .spawn((
            CameraRenderGraph::new(Core3d),
            Camera3d::default(),
            Camera {
                order: -1,
                clear_color: Color::srgba(0.0, 0.0, 0.0, 0.0).into(),
                ..default()
            },
            RenderTarget::Image(image_handle.clone().into()),
            Msaa::Off,
            RenderLayers::layer(1),
        ))
        .id();

    commands
        .spawn((
            Node {
                width: percent(100),
                height: percent(100),
                padding: UiRect::axes(px(36.0), px(20.0)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            UiTargetCamera(texture_camera),
        ))
        .with_children(|parent| {
            parent.spawn((
                RibbonInk,
                Text::new(""),
                TextFont {
                    font_size: FontSize::Px(34.0),
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.93, 0.72)),
                TextLayout::new(Justify::Left, LineBreak::WordOrCharacter),
            ));
        });

    let face = Transform::from_translation(RIBBON_POS).looking_at(camera_pos, Vec3::Y);
    // Rectangle lives in XY facing +Z; looking_at aims -Z, so flip to face the camera.
    let face = face.with_rotation(face.rotation * Quat::from_rotation_y(std::f32::consts::PI));

    let ink = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(image_handle.clone()),
        emissive: LinearRgba::new(1.0, 0.86, 0.52, 1.0) * 4.5,
        emissive_texture: Some(image_handle),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 1.0,
        ..default()
    });

    commands.spawn((
        Mesh3d(meshes.add(Rectangle::new(1.0, 1.0))),
        MeshMaterial3d(ink.clone()),
        face.with_scale(RIBBON_SIZE),
        Pickable::IGNORE,
        Visibility::Hidden,
        RibbonStrip { ink },
    ));
}

pub fn sync(
    ribbon: Res<RibbonBuf>,
    time: Res<Time>,
    mut ink_text: Query<&mut Text, With<RibbonInk>>,
    mut strips: Query<(&RibbonStrip, &mut Visibility)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if ribbon.is_changed() {
        if let Ok(mut text) = ink_text.single_mut() {
            if text.0 != ribbon.text {
                text.0 = ribbon.text.clone();
            }
        }
        let vis = if ribbon.is_empty() {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
        for (_, mut v) in &mut strips {
            *v = vis;
        }
    }

    let pulse = if ribbon.writing {
        4.5 + 2.0 * (time.elapsed_secs() * 5.0).sin().abs()
    } else {
        3.4
    };
    for (strip, _) in &strips {
        if let Some(mut mat) = materials.get_mut(&strip.ink) {
            mat.emissive = LinearRgba::new(1.0, 0.86, 0.52, 1.0) * pulse;
        }
    }
}

/// Desktop-debug replay. Does not claim a node is connected.
pub fn demo_from_r(keys: Res<ButtonInput<KeyCode>>, mut ribbon: ResMut<RibbonBuf>) {
    if !keys.just_pressed(KeyCode::KeyR) {
        return;
    }
    ribbon.clear();
    ribbon.append("the weather in this room is settling.");
    ribbon.finish();
    bevy::log::info!("ribbon replay (local, not a node turn)");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn append_finish_clear() {
        let mut r = RibbonBuf::default();
        r.append("hi");
        r.append(" there");
        assert_eq!(r.text, "hi there");
        assert!(r.writing);
        r.finish();
        assert!(!r.writing);
        assert_eq!(r.text, "hi there");
        r.clear();
        assert!(r.is_empty());
        assert!(!r.writing);
    }

    #[test]
    fn cap_drops_oldest() {
        let mut r = RibbonBuf::default();
        r.append(&"a".repeat(RIBBON_CAP + 40));
        assert_eq!(r.text.chars().count(), RIBBON_CAP);
        assert!(r.text.chars().all(|c| c == 'a'));
    }
}

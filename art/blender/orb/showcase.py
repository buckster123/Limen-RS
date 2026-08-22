# Live viewport showcase of the three gold orb variants, for screen capture.
# Drive via ../run_in_blender.py against the running Blender GUI:
#   exec(...); setup_showcase(); then phase('idle'), phase('hover'), ...
#
# Dev-time only. Imports the shipped glbs, lights them, loops one clip at a
# time in the viewport with a caption. EEVEE for real-time playback.

import math
import os

import bpy
from mathutils import Vector

BASE = "/home/andre/Projects/Limen-RS/assets/phenomena/orb"
SPACING = 0.16
LABELS = {
    "v1": "caustic glass",
    "v2": "liquid metal",
    "v3": "wet pearl",
}
CAPTIONS = {
    "idle": "idle - slow wet pulse (24 s loop)",
    "hover": "hover - scale-up + caustic crawl (4 s loop)",
    "grant": "grant - soft strike, 0.35 s",
    "deny": "deny - dry crumple, silhouette stays",
}
# frame span per clip, with a settle-hold so one-shots read before repeating
RANGES = {"idle": (1, 720), "hover": (1, 120), "grant": (1, 40), "deny": (1, 60)}


def _view3d():
    for win in bpy.context.window_manager.windows:
        for area in win.screen.areas:
            if area.type == "VIEW_3D":
                region = next(r for r in area.regions if r.type == "WINDOW")
                return win, area, region
    raise RuntimeError("no 3D viewport found")


def _text(name, body, location, size, color, align="CENTER"):
    fc = bpy.data.curves.new(name, type="FONT")
    fc.body = body
    fc.size = size
    fc.align_x = align
    obj = bpy.data.objects.new(name, fc)
    obj.location = location
    obj.rotation_euler = (math.radians(90), 0, 0)  # face -Y (toward camera)
    mat = bpy.data.materials.new(f"{name}_mat")
    mat.use_nodes = True
    bsdf = mat.node_tree.nodes["Principled BSDF"]
    bsdf.inputs["Base Color"].default_value = color
    bsdf.inputs["Emission Color"].default_value = color
    bsdf.inputs["Emission Strength"].default_value = 1.2
    obj.data.materials.append(mat)
    bpy.context.scene.collection.objects.link(obj)
    return obj


def setup_showcase():
    sc = bpy.context.scene
    for coll in (bpy.data.objects, bpy.data.meshes, bpy.data.materials,
                 bpy.data.images, bpy.data.actions, bpy.data.cameras,
                 bpy.data.lights, bpy.data.curves):
        for block in list(coll):
            try:
                coll.remove(block)
            except Exception:
                pass

    for i, v in enumerate(("v1", "v2", "v3")):
        bpy.ops.import_scene.gltf(
            filepath=os.path.join(BASE, f"gold_{v}", f"limen_orb_gold_{v}.glb"))
        for o in bpy.context.selected_objects:
            if o.parent is None:
                o.location.x = (i - 1) * SPACING
        _text(f"label_{v}", LABELS[v], ((i - 1) * SPACING, 0, -0.085),
              0.014, (0.75, 0.75, 0.78, 1))

    _text("caption", "", (0, 0, -0.115), 0.011, (0.83, 0.65, 0.22, 1))

    # warm wood slab under the orbs
    wood = bpy.data.materials.new("show_wood")
    wood.use_nodes = True
    nt = wood.node_tree
    bsdf = nt.nodes["Principled BSDF"]
    tc = nt.nodes.new("ShaderNodeTexCoord")
    mp = nt.nodes.new("ShaderNodeMapping")
    mp.inputs["Scale"].default_value = (1.0, 14.0, 1.0)
    nt.links.new(tc.outputs["Object"], mp.inputs["Vector"])
    nz = nt.nodes.new("ShaderNodeTexNoise")
    nz.inputs["Scale"].default_value = 9.0
    nz.inputs["Detail"].default_value = 8.0
    nt.links.new(mp.outputs["Vector"], nz.inputs["Vector"])
    ramp = nt.nodes.new("ShaderNodeValToRGB")
    ramp.color_ramp.elements[0].color = (0.16, 0.075, 0.03, 1)
    ramp.color_ramp.elements[1].color = (0.38, 0.21, 0.10, 1)
    nt.links.new(nz.outputs["Fac"], ramp.inputs["Fac"])
    nt.links.new(ramp.outputs["Color"], bsdf.inputs["Base Color"])
    bsdf.inputs["Roughness"].default_value = 0.35
    bpy.ops.mesh.primitive_plane_add(size=2.0, location=(0, 0, -0.14))
    bpy.context.active_object.data.materials.append(wood)

    key = bpy.data.objects.new("show_key", bpy.data.lights.new("show_key", "AREA"))
    key.data.shape = "DISK"
    key.data.size = 0.6
    key.data.energy = 30
    key.data.color = (1.0, 0.93, 0.82)
    key.location = (0.35, -0.25, 0.5)
    key.rotation_euler = (math.radians(28), 0, math.radians(55))
    sc.collection.objects.link(key)

    fill = bpy.data.objects.new("show_fill", bpy.data.lights.new("show_fill", "AREA"))
    fill.data.shape = "DISK"
    fill.data.size = 0.9
    fill.data.energy = 8
    fill.data.color = (0.75, 0.85, 1.0)
    fill.location = (-0.45, -0.3, 0.05)
    fill.rotation_euler = (math.radians(95), 0, math.radians(-55))
    sc.collection.objects.link(fill)

    w = bpy.data.worlds.get("show_world") or bpy.data.worlds.new("show_world")
    w.use_nodes = True
    w.node_tree.nodes["Background"].inputs["Color"].default_value = (0.03, 0.028, 0.025, 1)
    sc.world = w

    cam_data = bpy.data.cameras.new("show_cam")
    cam_data.lens = 60
    cam = bpy.data.objects.new("show_cam", cam_data)
    cam.location = (0.0, -0.55, 0.06)
    look = Vector((0, 0, -0.02)) - cam.location
    cam.rotation_euler = look.to_track_quat("-Z", "Y").to_euler()
    sc.collection.objects.link(cam)
    sc.camera = cam

    # EEVEE for live playback (engine id differs across 4.x/5.x)
    engines = {"BLENDER_EEVEE_NEXT", "BLENDER_EEVEE"}
    avail = {i.identifier for i in
             sc.render.bl_rna.properties["engine"].enum_items}
    sc.render.engine = next(iter(engines & avail))
    if hasattr(sc, "eevee") and hasattr(sc.eevee, "use_raytracing"):
        sc.eevee.use_raytracing = True
    sc.render.fps = 30
    sc.sync_mode = "FRAME_DROP"

    win, area, region = _view3d()
    space = area.spaces[0]
    space.shading.type = "RENDERED"
    space.overlay.show_overlays = False
    space.region_3d.view_perspective = "CAMERA"
    return "showcase ready"


def phase(clip):
    """Solo one clip's NLA tracks everywhere and loop-play its frame range."""
    sc = bpy.context.scene
    win, area, region = _view3d()
    with bpy.context.temp_override(window=win, area=area, region=region):
        bpy.ops.screen.animation_cancel(restore_frame=False)

    holders = []
    for o in bpy.data.objects:
        if o.animation_data:
            holders.append(o.animation_data)
        if o.type == "MESH" and o.data.shape_keys and o.data.shape_keys.animation_data:
            holders.append(o.data.shape_keys.animation_data)
    for ad in holders:
        for track in ad.nla_tracks:
            track.mute = track.name != clip

    f0, f1 = RANGES[clip]
    sc.frame_start, sc.frame_end = f0, f1
    sc.frame_set(f0)
    cap = bpy.data.objects.get("caption")
    if cap:
        cap.data.body = CAPTIONS[clip]

    with bpy.context.temp_override(window=win, area=area, region=region):
        bpy.ops.screen.animation_play()
    return f"phase {clip} playing ({f0}-{f1})"


def stop():
    win, area, region = _view3d()
    with bpy.context.temp_override(window=win, area=area, region=region):
        bpy.ops.screen.animation_cancel(restore_frame=False)
    return "stopped"

# Quick look-check render of whatever orb is in the current scene.
# exec via ../run_in_blender.py, then call preview('/tmp/out.png')

import math

import bpy


def preview(path, angle_deg=45.0, res=640, samples=32, world_grey=0.18):
    sc = bpy.context.scene
    for name in ("previewcam", "preview_key", "preview_fill"):
        o = bpy.data.objects.get(name)
        if o:
            bpy.data.objects.remove(o)

    a = math.radians(angle_deg)
    dist = 0.20
    cam_data = bpy.data.cameras.new("previewcam")
    cam_data.lens = 85
    cam = bpy.data.objects.new("previewcam", cam_data)
    sc.collection.objects.link(cam)
    cam.location = (dist * math.sin(a), -dist * math.cos(a), 0.05)
    look = -cam.location
    cam.rotation_euler = look.to_track_quat("-Z", "Y").to_euler()
    sc.camera = cam

    key = bpy.data.objects.new("preview_key", bpy.data.lights.new("preview_key", "AREA"))
    key.data.shape = "DISK"
    key.data.energy = 10
    key.data.size = 0.5
    key.data.color = (1.0, 0.93, 0.82)
    key.location = (0.25, -0.15, 0.35)
    key.rotation_euler = (math.radians(30), 0, math.radians(60))
    sc.collection.objects.link(key)

    fill = bpy.data.objects.new("preview_fill", bpy.data.lights.new("preview_fill", "AREA"))
    fill.data.shape = "DISK"
    fill.data.energy = 3
    fill.data.size = 0.7
    fill.data.color = (0.75, 0.85, 1.0)
    fill.location = (-0.3, -0.2, -0.1)
    fill.rotation_euler = (math.radians(100), 0, math.radians(-55))
    sc.collection.objects.link(fill)

    w = bpy.data.worlds.get("preview_grey") or bpy.data.worlds.new("preview_grey")
    w.use_nodes = True
    w.node_tree.nodes["Background"].inputs["Color"].default_value = (
        world_grey, world_grey, world_grey, 1)
    sc.world = w

    sc.render.engine = "CYCLES"
    sc.cycles.device = "GPU"
    sc.cycles.samples = samples
    sc.cycles.use_denoising = True
    sc.render.resolution_x = res
    sc.render.resolution_y = res
    sc.render.filepath = path
    bpy.ops.render.render(write_still=True)
    return path

# Look-dev stills for the gold orb variants (docs/assets.md §3, §8).
# Run headless per variant:
#   blender -b art/blender/orb/limen_orb_gold_v1.blend -P render_lookdev.py -- v1
#
# Emits 6 stills per variant into art/blender/_lookdev/:
#   orb_gold_<v>_{front,threequarter,silhouette}_{grey,wood}.png  (1920x1080)

import math
import os
import sys

import bpy

_args = sys.argv[sys.argv.index("--") + 1:]
VARIANT = _args[0]
QUICK = "quick" in _args  # low-res framing check, writes to /tmp
LOOKDEV = "/tmp" if QUICK else "/home/andre/Projects/Limen-RS/art/blender/_lookdev"
DIST = 0.42
SAMPLES = 16 if QUICK else 128

sc = bpy.context.scene
sc.render.engine = "CYCLES"
prefs = bpy.context.preferences.addons["cycles"].preferences
prefs.compute_device_type = "HIP"
for d in prefs.devices:
    d.use = True
sc.cycles.device = "GPU"
sc.cycles.samples = SAMPLES
sc.cycles.use_denoising = True
sc.render.resolution_x = 640 if QUICK else 1920
sc.render.resolution_y = 360 if QUICK else 1080
sc.render.film_transparent = False


cam_data = bpy.data.cameras.new("ldcam")
cam_data.lens = 85
cam = bpy.data.objects.new("ldcam", cam_data)
sc.collection.objects.link(cam)
sc.camera = cam

key = bpy.data.objects.new("ldkey", bpy.data.lights.new("ldkey", "AREA"))
key.data.shape = "DISK"
key.data.size = 0.5
key.data.color = (1.0, 0.93, 0.82)
sc.collection.objects.link(key)

fill = bpy.data.objects.new("ldfill", bpy.data.lights.new("ldfill", "AREA"))
fill.data.shape = "DISK"
fill.data.size = 0.7
fill.data.energy = 3
fill.data.color = (0.75, 0.85, 1.0)
fill.location = (-0.3, -0.2, -0.1)
fill.rotation_euler = (math.radians(100), 0, math.radians(-55))
sc.collection.objects.link(fill)

rim = bpy.data.objects.new("ldrim", bpy.data.lights.new("ldrim", "AREA"))
rim.data.shape = "DISK"
rim.data.size = 0.8
rim.data.color = (1.0, 0.9, 0.75)
rim.location = (0, 0.35, 0.1)
rim.rotation_euler = (math.radians(-80), 0, 0)
sc.collection.objects.link(rim)

# warm wood tabletop (procedural grain, warm walnut range)
wood_mat = bpy.data.materials.new("ld_wood")
wood_mat.use_nodes = True
nt = wood_mat.node_tree
bsdf = nt.nodes["Principled BSDF"]
tc = nt.nodes.new("ShaderNodeTexCoord")
mapping = nt.nodes.new("ShaderNodeMapping")
mapping.inputs["Scale"].default_value = (1.0, 14.0, 1.0)  # stretch = grain
nt.links.new(tc.outputs["Object"], mapping.inputs["Vector"])
nz = nt.nodes.new("ShaderNodeTexNoise")
nz.inputs["Scale"].default_value = 9.0
nz.inputs["Detail"].default_value = 8.0
nt.links.new(mapping.outputs["Vector"], nz.inputs["Vector"])
ramp = nt.nodes.new("ShaderNodeValToRGB")
ramp.color_ramp.elements[0].color = (0.16, 0.075, 0.03, 1)
ramp.color_ramp.elements[1].color = (0.38, 0.21, 0.10, 1)
nt.links.new(nz.outputs["Fac"], ramp.inputs["Fac"])
nt.links.new(ramp.outputs["Color"], bsdf.inputs["Base Color"])
bsdf.inputs["Roughness"].default_value = 0.35
bsdf.inputs["Coat Weight"].default_value = 0.4

bpy.ops.mesh.primitive_plane_add(size=2.0, location=(0, 0, -0.055))
table = bpy.context.active_object
table.name = "ld_table"
table.data.materials.append(wood_mat)

grey_world = bpy.data.worlds.new("ld_grey")
grey_world.use_nodes = True
grey_world.node_tree.nodes["Background"].inputs["Color"].default_value = (0.16, 0.16, 0.16, 1)
warm_world = bpy.data.worlds.new("ld_warm")
warm_world.use_nodes = True
warm_world.node_tree.nodes["Background"].inputs["Color"].default_value = (0.09, 0.07, 0.055, 1)

ANGLES = {
    # (camera azimuth deg, key energy, rim energy, bright world for silhouette)
    "front": (0, 10, 4, False),
    "threequarter": (45, 10, 4, False),
    "silhouette": (20, 0.6, 0, True),
}

os.makedirs(LOOKDEV, exist_ok=True)
for bg, world, show_table in (("grey", grey_world, False), ("wood", warm_world, True)):
    table.hide_render = not show_table
    base_bg = world.node_tree.nodes["Background"].inputs["Color"].default_value[:]
    for angle, (az, key_e, rim_e, bright) in ANGLES.items():
        sc.world = world
        world.node_tree.nodes["Background"].inputs["Color"].default_value = (
            (0.75, 0.73, 0.70, 1) if bright else base_bg)
        a = math.radians(az)
        cam.location = (DIST * math.sin(a), -DIST * math.cos(a), 0.045)
        cam.rotation_euler = (-cam.location).to_track_quat("-Z", "Y").to_euler()
        key.data.energy = key_e
        key.location = (0.25, -0.15, 0.35)
        key.rotation_euler = (math.radians(30), 0, math.radians(60))
        rim.data.energy = rim_e
        sc.render.filepath = os.path.join(
            LOOKDEV, f"orb_gold_{VARIANT}_{angle}_{bg}.png")
        bpy.ops.render.render(write_still=True)
        print("wrote", sc.render.filepath, flush=True)
    world.node_tree.nodes["Background"].inputs["Color"].default_value = base_bg

print(f"lookdev {VARIANT} done", flush=True)

# Limen gold consent orb — generation script (P0 first drop, docs/assets.md §6.1)
#
# Run inside Blender (5.0.x) via ../run_in_blender.py:
#   exec(compile(open(PATH).read(), PATH, 'exec')); build('v1')
#
# Three form-languages, one per variant index:
#   v1 caustic glass  — thin transmission shell, inner caustic fire wisps
#   v2 liquid metal   — mercury-gold, slow internal roll, clearcoat
#   v3 wet pearl      — subsurface-ish, dusty, least "VFX ball"
#
# Everything in metres. Orb diameter 0.09 m. Origin = poke centroid (sphere centre).
# Clips: idle / hover / grant / deny — authored as NLA tracks so the glTF
# exporter emits one named animation per track. 30 fps.

import math
import os

import bpy
from mathutils import Vector, noise

REPO = "/home/andre/Projects/Limen-RS"
ART = os.path.join(REPO, "art", "blender", "orb")
OUT = os.path.join(REPO, "assets", "phenomena", "orb")
RADIUS = 0.045  # 0.09 m diameter
FPS = 30

GOLD = (0.831, 0.647, 0.216, 1.0)  # #d4a537 family, linear-ish
GOLD_DEEP = (0.55, 0.35, 0.08, 1.0)
GOLD_EMBER = (1.0, 0.72, 0.28, 1.0)


# ---------------------------------------------------------------- scene utils

def reset_scene():
    # purge by hand — read_homefile would tear down the MCP addon socket
    for coll in (bpy.data.objects, bpy.data.meshes, bpy.data.materials,
                 bpy.data.images, bpy.data.actions, bpy.data.cameras,
                 bpy.data.lights, bpy.data.shape_keys):
        for block in list(coll):
            try:
                coll.remove(block)
            except Exception:
                pass
    sc = bpy.context.scene
    sc.render.fps = FPS
    sc.unit_settings.system = "METRIC"
    sc.unit_settings.scale_length = 1.0
    sc.render.engine = "CYCLES"
    sc.cycles.device = "GPU"
    sc.cycles.samples = 64
    prefs = bpy.context.preferences.addons["cycles"].preferences
    prefs.compute_device_type = "HIP"
    for d in prefs.devices:
        d.use = True
    return sc


def uv_sphere(name, radius, segments=48, rings=24):
    bpy.ops.mesh.primitive_uv_sphere_add(
        segments=segments, ring_count=rings, radius=radius, location=(0, 0, 0)
    )
    obj = bpy.context.active_object
    obj.name = name
    obj.data.name = name
    bpy.ops.object.shade_smooth()
    return obj


def tri_count(obj):
    m = obj.evaluated_get(bpy.context.evaluated_depsgraph_get()).to_mesh()
    m.calc_loop_triangles()
    n = len(m.loop_triangles)
    obj.evaluated_get(bpy.context.evaluated_depsgraph_get()).to_mesh_clear()
    return n


# ---------------------------------------------------------------- baking

def _bake_setup(obj, img):
    """Give obj a temp bake target image node in its active material."""
    mat = obj.active_material
    nt = mat.node_tree
    node = nt.nodes.new("ShaderNodeTexImage")
    node.image = img
    nt.nodes.active = node
    return node


def bake_emit(obj, name, size, colorspace="sRGB"):
    """Bake whatever feeds the material output as EMIT into a new image."""
    img = bpy.data.images.new(name, size, size, alpha=False, float_buffer=False)
    img.colorspace_settings.name = colorspace
    node = _bake_setup(obj, img)
    bpy.ops.object.select_all(action="DESELECT")
    obj.select_set(True)
    bpy.context.view_layer.objects.active = obj
    bpy.ops.object.bake(type="EMIT", margin=4)
    path = os.path.join(ART, "textures", f"{name}.png")
    os.makedirs(os.path.dirname(path), exist_ok=True)
    img.filepath_raw = path
    img.file_format = "PNG"
    img.save()
    obj.active_material.node_tree.nodes.remove(node)
    return img


def emission_mat(name, builder):
    """Material whose surface is Emission fed by builder(nt) -> color socket."""
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    nt = mat.node_tree
    nt.nodes.clear()
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    em = nt.nodes.new("ShaderNodeEmission")
    nt.links.new(em.outputs["Emission"], out.inputs["Surface"])
    color_socket = builder(nt)
    nt.links.new(color_socket, em.inputs["Color"])
    return mat


# ------------------------------------------------- procedural texture recipes

def caustic_web_nodes(nt, scale=70.0, power=2.2, width=28.0,
                      mask_scale=30.0, mask_low=0.42, mask_high=0.62):
    """Sparse gold caustic filaments: thin Voronoi edges gated by a soft
    noise mask so most of the sphere stays dark glass (concept still 01)."""
    tc = nt.nodes.new("ShaderNodeTexCoord")

    # bend the cells with low-freq noise so filaments curve organically
    warp_nz = nt.nodes.new("ShaderNodeTexNoise")
    warp_nz.inputs["Scale"].default_value = 18.0
    warp_nz.inputs["Detail"].default_value = 2.0
    nt.links.new(tc.outputs["Object"], warp_nz.inputs["Vector"])
    warp_mix = nt.nodes.new("ShaderNodeVectorMath")
    warp_mix.operation = "MULTIPLY_ADD"
    warp_mix.inputs[1].default_value = (0.012, 0.012, 0.012)
    nt.links.new(warp_nz.outputs["Color"], warp_mix.inputs[0])
    nt.links.new(tc.outputs["Object"], warp_mix.inputs[2])
    coords = warp_mix.outputs["Vector"]

    def edge_to_glow(s, w):
        vor = nt.nodes.new("ShaderNodeTexVoronoi")
        vor.feature = "DISTANCE_TO_EDGE"
        vor.inputs["Scale"].default_value = s
        nt.links.new(coords, vor.inputs["Vector"])
        inv = nt.nodes.new("ShaderNodeMath")
        inv.operation = "SUBTRACT"
        inv.inputs[0].default_value = 1.0
        mul = nt.nodes.new("ShaderNodeMath")
        mul.operation = "MULTIPLY"
        mul.inputs[1].default_value = w
        nt.links.new(vor.outputs["Distance"], mul.inputs[0])
        nt.links.new(mul.outputs["Value"], inv.inputs[1])
        clamp = nt.nodes.new("ShaderNodeMath")
        clamp.operation = "MAXIMUM"
        clamp.inputs[1].default_value = 0.0
        nt.links.new(inv.outputs["Value"], clamp.inputs[0])
        pw = nt.nodes.new("ShaderNodeMath")
        pw.operation = "POWER"
        pw.inputs[1].default_value = power
        nt.links.new(clamp.outputs["Value"], pw.inputs[0])
        return pw

    g1 = edge_to_glow(scale, width)
    g2 = edge_to_glow(scale * 1.9, width * 1.5)
    half = nt.nodes.new("ShaderNodeMath")
    half.operation = "MULTIPLY"
    half.inputs[1].default_value = 0.45
    nt.links.new(g2.outputs["Value"], half.inputs[0])
    add = nt.nodes.new("ShaderNodeMath")
    add.operation = "ADD"
    nt.links.new(g1.outputs["Value"], add.inputs[0])
    nt.links.new(half.outputs["Value"], add.inputs[1])

    # sparse gate: big soft noise, most of it below threshold
    mnz = nt.nodes.new("ShaderNodeTexNoise")
    mnz.inputs["Scale"].default_value = mask_scale
    mnz.inputs["Detail"].default_value = 2.0
    nt.links.new(tc.outputs["Object"], mnz.inputs["Vector"])
    mmap = nt.nodes.new("ShaderNodeMapRange")
    mmap.inputs["From Min"].default_value = mask_low
    mmap.inputs["From Max"].default_value = mask_high
    mmap.clamp = True
    nt.links.new(mnz.outputs["Fac"], mmap.inputs["Value"])
    gate = nt.nodes.new("ShaderNodeMath")
    gate.operation = "MULTIPLY"
    nt.links.new(add.outputs["Value"], gate.inputs[0])
    nt.links.new(mmap.outputs["Result"], gate.inputs[1])

    ramp = nt.nodes.new("ShaderNodeValToRGB")
    ramp.color_ramp.elements[0].position = 0.03
    ramp.color_ramp.elements[0].color = (0.002, 0.001, 0.0, 1)
    ramp.color_ramp.elements[1].position = 0.9
    ramp.color_ramp.elements[1].color = GOLD_EMBER
    e = ramp.color_ramp.elements.new(0.4)
    e.color = (0.30, 0.12, 0.02, 1)
    nt.links.new(gate.outputs["Value"], ramp.inputs["Fac"])
    return ramp.outputs["Color"]


def dust_nodes(nt, scale=90.0, low=0.25, high=0.75):
    """Fine grayscale dust/grain for roughness variation."""
    tc = nt.nodes.new("ShaderNodeTexCoord")
    nz = nt.nodes.new("ShaderNodeTexNoise")
    nz.inputs["Scale"].default_value = scale
    nz.inputs["Detail"].default_value = 6.0
    nz.inputs["Roughness"].default_value = 0.7
    nt.links.new(tc.outputs["Object"], nz.inputs["Vector"])
    mr = nt.nodes.new("ShaderNodeMapRange")
    mr.inputs["To Min"].default_value = low
    mr.inputs["To Max"].default_value = high
    nt.links.new(nz.outputs["Fac"], mr.inputs["Value"])
    ramp = nt.nodes.new("ShaderNodeValToRGB")
    nt.links.new(mr.outputs["Result"], ramp.inputs["Fac"])
    return ramp.outputs["Color"]


def swirl_lumps_nodes(nt, scale=3.5):
    """Large soft lumps for the liquid-metal surface roll (baked to normal)."""
    tc = nt.nodes.new("ShaderNodeTexCoord")
    nz = nt.nodes.new("ShaderNodeTexNoise")
    nz.inputs["Scale"].default_value = scale
    nz.inputs["Detail"].default_value = 3.0
    nz.inputs["Lacunarity"].default_value = 2.2
    nt.links.new(tc.outputs["Object"], nz.inputs["Vector"])
    ramp = nt.nodes.new("ShaderNodeValToRGB")
    ramp.color_ramp.interpolation = "B_SPLINE"
    nt.links.new(nz.outputs["Fac"], ramp.inputs["Fac"])
    return ramp.outputs["Color"], nz


# ---------------------------------------------------------------- animation

def push_clip(obj, clip, keyer, frame_end):
    """Create an action named for the clip, key it via keyer(), push to NLA."""
    ad = obj.animation_data_create()
    action = bpy.data.actions.new(f"{obj.name}.{clip}")
    ad.action = action
    keyer(obj)
    # slotted actions (4.4+): make sure the slot is bound before pushing down
    if action.slots and ad.action_slot is None:
        ad.action_slot = action.slots[0]
    track = ad.nla_tracks.new()
    track.name = clip
    track.strips.new(clip, 1, action)
    ad.action = None


def key_scale(obj, frame, s):
    obj.scale = (s, s, s)
    obj.keyframe_insert("scale", frame=frame)


def key_rot_z(obj, frame, deg):
    obj.rotation_euler = (0, 0, math.radians(deg))
    obj.keyframe_insert("rotation_euler", frame=frame)


def action_fcurves(action):
    """All fcurves of a slotted action (Blender 5.0 layered layout)."""
    for layer in action.layers:
        for strip in layer.strips:
            for cb in strip.channelbags:
                yield from cb.fcurves


def linearize_last_fcurves(obj, data_path=None):
    for fc in action_fcurves(obj.animation_data.action):
        if data_path and fc.data_path != data_path:
            continue
        for kp in fc.keyframe_points:
            kp.interpolation = "LINEAR"


def scale_pulse(obj, period_s, amount, cycles=1, base=1.0):
    """Sine-ish scale pulse: keyed at quarter points, bezier smoothed."""
    def keyer(o):
        frames_per = int(period_s * FPS)
        for c in range(cycles):
            f0 = 1 + c * frames_per
            key_scale(o, f0, base)
            key_scale(o, f0 + frames_per // 2, base + amount)
        key_scale(o, 1 + cycles * frames_per, base)
    return keyer


# --------------------------------------------------------------- shape keys

def add_crumple_key(obj, depth=0.011, freq=55.0):
    """'crumple' shape key: noisy inward dents, silhouette stays sphere-ish."""
    obj.shape_key_add(name="Basis")
    sk = obj.shape_key_add(name="crumple")
    me = obj.data
    for i, v in enumerate(me.vertices):
        n = noise.noise(v.co * freq)
        dent = max(0.0, n) * depth
        sk.data[i].co = v.co - v.co.normalized() * dent
    return sk


def key_shape(obj, key_name, frame, value):
    kb = obj.data.shape_keys.key_blocks[key_name]
    kb.value = value
    kb.keyframe_insert("value", frame=frame)


def push_shape_clip(obj, clip, keyer):
    keys = obj.data.shape_keys
    ad = keys.animation_data_create()
    action = bpy.data.actions.new(f"{obj.name}.keys.{clip}")
    ad.action = action
    keyer(obj)
    if action.slots and ad.action_slot is None:
        ad.action_slot = action.slots[0]
    track = ad.nla_tracks.new()
    track.name = clip
    track.strips.new(clip, 1, action)
    ad.action = None


# ---------------------------------------------------------------- export

def export_glb(variant, objects):
    # rest pose = unit transforms; meshes are authored at true metre size,
    # so there is no scale to apply (assets.md: "no leftover 1,1,1.02")
    bpy.context.scene.frame_set(1)
    for o in objects:
        o.scale = (1, 1, 1)
        o.rotation_euler = (0, 0, 0)
    bpy.ops.object.select_all(action="DESELECT")
    for o in objects:
        o.select_set(True)
    bpy.context.view_layer.objects.active = objects[0]
    folder = os.path.join(OUT, f"gold_{variant}")
    os.makedirs(folder, exist_ok=True)
    path = os.path.join(folder, f"limen_orb_gold_{variant}.glb")
    bpy.ops.export_scene.gltf(
        filepath=path,
        export_format="GLB",
        use_selection=True,
        export_apply=True,
        export_animation_mode="NLA_TRACKS",
        export_yup=True,
        export_skins=False,
        export_morph=True,
        export_extras=False,
    )
    return path


def save_blend(variant):
    path = os.path.join(ART, f"limen_orb_gold_{variant}.blend")
    bpy.ops.wm.save_as_mainfile(filepath=path)
    return path


def bake_normal(obj, name, size, noise_scale=3.5, bump_strength=0.4):
    """Bake a soft-lump tangent normal map from procedural noise."""
    mat = bpy.data.materials.new(f"_bake_{name}")
    mat.use_nodes = True
    nt = mat.node_tree
    bsdf = nt.nodes["Principled BSDF"]
    nz = nt.nodes.new("ShaderNodeTexNoise")
    nz.inputs["Scale"].default_value = noise_scale
    nz.inputs["Detail"].default_value = 4.0
    tc = nt.nodes.new("ShaderNodeTexCoord")
    nt.links.new(tc.outputs["Object"], nz.inputs["Vector"])
    bump = nt.nodes.new("ShaderNodeBump")
    bump.inputs["Strength"].default_value = bump_strength
    nt.links.new(nz.outputs["Fac"], bump.inputs["Height"])
    nt.links.new(bump.outputs["Normal"], bsdf.inputs["Normal"])
    obj.data.materials.clear()
    obj.data.materials.append(mat)

    img = bpy.data.images.new(name, size, size, alpha=False, float_buffer=True)
    img.colorspace_settings.name = "Non-Color"
    node = _bake_setup(obj, img)
    bpy.ops.object.select_all(action="DESELECT")
    obj.select_set(True)
    bpy.context.view_layer.objects.active = obj
    bpy.ops.object.bake(type="NORMAL", margin=4)
    path = os.path.join(ART, "textures", f"{name}.png")
    os.makedirs(os.path.dirname(path), exist_ok=True)
    img.filepath_raw = path
    img.file_format = "PNG"
    img.save()
    nt.nodes.remove(node)
    return img


# ------------------------------------------------------------ PBR materials

def pbr_mat(name, base_color=None, base_tex=None, metallic=0.0, rough=0.5,
            rough_tex=None, emis_tex=None, emis_color=None, emis_strength=0.0,
            transmission=0.0, ior=1.45, coat=0.0, alpha_from_emis=False,
            normal_tex=None):
    """Principled setup restricted to what the glTF exporter can carry."""
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    nt = mat.node_tree
    bsdf = nt.nodes["Principled BSDF"]
    if base_color:
        bsdf.inputs["Base Color"].default_value = base_color
    bsdf.inputs["Metallic"].default_value = metallic
    bsdf.inputs["Roughness"].default_value = rough
    bsdf.inputs["IOR"].default_value = ior
    if transmission:
        bsdf.inputs["Transmission Weight"].default_value = transmission
    if coat:
        bsdf.inputs["Coat Weight"].default_value = coat

    def img_node(img, non_color=False):
        n = nt.nodes.new("ShaderNodeTexImage")
        n.image = img
        if non_color:
            n.image.colorspace_settings.name = "Non-Color"
        return n

    if base_tex is not None:
        n = img_node(base_tex)
        nt.links.new(n.outputs["Color"], bsdf.inputs["Base Color"])
    if rough_tex is not None:
        n = img_node(rough_tex, non_color=True)
        nt.links.new(n.outputs["Color"], bsdf.inputs["Roughness"])
    if normal_tex is not None:
        n = img_node(normal_tex, non_color=True)
        nm = nt.nodes.new("ShaderNodeNormalMap")
        nt.links.new(n.outputs["Color"], nm.inputs["Color"])
        nt.links.new(nm.outputs["Normal"], bsdf.inputs["Normal"])
    if emis_tex is not None:
        n = img_node(emis_tex)
        nt.links.new(n.outputs["Color"], bsdf.inputs["Emission Color"])
        bsdf.inputs["Emission Strength"].default_value = emis_strength
        if alpha_from_emis:
            # luminance of the emissive web doubles as the alpha mask
            tobw = nt.nodes.new("ShaderNodeRGBToBW")
            nt.links.new(n.outputs["Color"], tobw.inputs["Color"])
            mr = nt.nodes.new("ShaderNodeMapRange")
            mr.inputs["From Min"].default_value = 0.05
            mr.inputs["From Max"].default_value = 0.6
            nt.links.new(tobw.outputs["Val"], mr.inputs["Value"])
            nt.links.new(mr.outputs["Result"], bsdf.inputs["Alpha"])
            mat.surface_render_method = "BLENDED"
    elif emis_color is not None:
        bsdf.inputs["Emission Color"].default_value = emis_color
        bsdf.inputs["Emission Strength"].default_value = emis_strength
    return mat


def assign(obj, mat):
    obj.data.materials.clear()
    obj.data.materials.append(mat)


# ------------------------------------------------------------------ variants

def build_v1():
    """Caustic glass: thin transmissive shell over rotating caustic wisps."""
    reset_scene()
    shell = uv_sphere("limen_orb_gold_v1", RADIUS)
    wisp1 = uv_sphere("wisp_outer", RADIUS * 0.66, segments=32, rings=16)
    wisp2 = uv_sphere("wisp_inner", RADIUS * 0.48, segments=32, rings=16)
    bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=2, radius=RADIUS * 0.10)
    core = bpy.context.active_object
    core.name = "core"
    bpy.ops.object.shade_smooth()

    # bake the caustic webs on each wisp's own UVs (object-space = seamless)
    assign(wisp1, emission_mat("_web_a", lambda nt: caustic_web_nodes(nt, 80.0)))
    web_a = bake_emit(wisp1, "orb_v1_web_a_1k", 1024)
    assign(wisp2, emission_mat("_web_b", lambda nt: caustic_web_nodes(nt, 120.0, mask_low=0.38)))
    web_b = bake_emit(wisp2, "orb_v1_web_b_1k", 1024)

    assign(shell, pbr_mat(
        "limen_orb_gold_v1_shell",
        base_color=(0.98, 0.92, 0.80, 1.0), rough=0.04,
        transmission=1.0, ior=1.45,
    ))
    assign(wisp1, pbr_mat(
        "limen_orb_gold_v1_web_a", base_color=(0, 0, 0, 1), rough=1.0,
        emis_tex=web_a, emis_strength=2.5, alpha_from_emis=True,
    ))
    assign(wisp2, pbr_mat(
        "limen_orb_gold_v1_web_b", base_color=(0, 0, 0, 1), rough=1.0,
        emis_tex=web_b, emis_strength=3.0, alpha_from_emis=True,
    ))
    assign(core, pbr_mat(
        "limen_orb_gold_v1_core", base_color=GOLD_DEEP, rough=0.4,
        emis_color=(1.0, 0.55, 0.16, 1.0), emis_strength=3.5,
    ))

    for child in (wisp1, wisp2, core):
        child.parent = shell

    # idle — 24 s: slow wet pulse, wisps counter-rotate one full seamless turn
    push_clip(shell, "idle", scale_pulse(shell, 8.0, 0.02, cycles=3), 720)
    push_clip(wisp1, "idle", lambda o: (key_rot_z(o, 1, 0), key_rot_z(o, 721, 360),
                                        linearize_last_fcurves(o)), 720)
    push_clip(wisp2, "idle", lambda o: (key_rot_z(o, 1, 0), key_rot_z(o, 721, -360),
                                        linearize_last_fcurves(o)), 720)

    # hover — 4 s: scale-up + fast caustic crawl
    push_clip(shell, "hover", scale_pulse(shell, 4.0, 0.015, cycles=1, base=1.05), 120)
    push_clip(wisp1, "hover", lambda o: (key_rot_z(o, 1, 0), key_rot_z(o, 121, 360),
                                         linearize_last_fcurves(o)), 120)
    push_clip(wisp2, "hover", lambda o: (key_rot_z(o, 1, 0), key_rot_z(o, 121, -360),
                                         linearize_last_fcurves(o)), 120)

    # grant — 0.35 s soft strike: compress, overshoot, settle
    def grant_keys(o):
        key_scale(o, 1, 1.05)
        key_scale(o, 4, 0.92)
        key_scale(o, 8, 1.02)
        key_scale(o, 11, 1.0)
    push_clip(shell, "grant", grant_keys, 11)

    # deny — 0.6 s dry crumple, wisps shrink out
    add_crumple_key(shell)
    def deny_shape(o):
        key_shape(o, "crumple", 1, 0.0)
        key_shape(o, "crumple", 9, 1.0)
        key_shape(o, "crumple", 18, 0.85)
    push_shape_clip(shell, "deny", deny_shape)
    def deny_scale(o):
        key_scale(o, 1, 1.0)
        key_scale(o, 18, 0.86)
    push_clip(shell, "deny", deny_scale, 18)
    for w in (wisp1, wisp2):
        push_clip(w, "deny", lambda o: (key_scale(o, 1, 1.0), key_scale(o, 18, 0.55)), 18)

    objs = [shell, wisp1, wisp2, core]
    tris = {o.name: tri_count(o) for o in objs}
    blend = save_blend("v1")
    glb = export_glb("v1", objs)
    print("v1 tris:", tris, "total:", sum(tris.values()))
    print("blend:", blend)
    print("glb:", glb)


def build_v2():
    """Liquid metal: mercury-gold, slow internal roll, no hard highlight grid."""
    reset_scene()
    orb = uv_sphere("limen_orb_gold_v2", RADIUS, segments=64, rings=32)

    normal_img = bake_normal(orb, "orb_v2_lumps_normal_1k", 1024,
                             noise_scale=55.0, bump_strength=3.0)
    assign(orb, emission_mat("_smudge", lambda nt: dust_nodes(nt, 70.0, 0.04, 0.30)))
    rough_img = bake_emit(orb, "orb_v2_rough_1k", 1024, colorspace="Non-Color")

    # swirled tonal variation so the roll reads in colour, not just normals
    def base_builder(nt):
        d = dust_nodes(nt, 55.0, 0.0, 1.0)
        ramp = nt.nodes.new("ShaderNodeValToRGB")
        ramp.color_ramp.interpolation = "B_SPLINE"
        ramp.color_ramp.elements[0].color = (0.52, 0.30, 0.07, 1)
        ramp.color_ramp.elements[1].color = (0.98, 0.70, 0.26, 1)
        nt.links.new(d, ramp.inputs["Fac"])
        return ramp.outputs["Color"]
    assign(orb, emission_mat("_v2base", base_builder))
    base_img = bake_emit(orb, "orb_v2_base_1k", 1024, colorspace="sRGB")

    assign(orb, pbr_mat(
        "limen_orb_gold_v2", base_tex=base_img, metallic=1.0,
        rough=0.12, rough_tex=rough_img, normal_tex=normal_img,
        coat=0.5, emis_color=GOLD_DEEP, emis_strength=0.15,
    ))

    # gentle undulation keys for the roll (lumps travel via slow rotation)
    add_crumple_key(orb)
    sk = orb.shape_key_add(name="swell")
    me = orb.data
    basis = orb.data.shape_keys.key_blocks["Basis"]
    for i, v in enumerate(me.vertices):
        n = noise.noise(v.co * 30.0 + Vector((7.7, 3.1, 9.2)))
        sk.data[i].co = v.co + v.co.normalized() * (n * 0.0035)

    # idle — 24 s: one seamless slow roll + breathing swell
    push_clip(orb, "idle", lambda o: (key_rot_z(o, 1, 0), key_rot_z(o, 721, 360),
                                      linearize_last_fcurves(o)), 720)
    def idle_swell(o):
        for c in range(3):
            f0 = 1 + c * 240
            key_shape(o, "swell", f0, 0.0)
            key_shape(o, "swell", f0 + 120, 1.0)
        key_shape(o, "swell", 721, 0.0)
    push_shape_clip(orb, "idle", idle_swell)

    # hover — 4 s: scale-up + faster roll
    def hover_keys(o):
        key_scale(o, 1, 1.05)
        key_scale(o, 121, 1.05)
        key_rot_z(o, 1, 0)
        key_rot_z(o, 121, 360)
        linearize_last_fcurves(o)
    push_clip(orb, "hover", hover_keys, 120)

    def grant_keys(o):
        key_scale(o, 1, 1.05)
        key_scale(o, 4, 0.92)
        key_scale(o, 8, 1.02)
        key_scale(o, 11, 1.0)
    push_clip(orb, "grant", grant_keys, 11)

    def deny_shape(o):
        key_shape(o, "crumple", 1, 0.0)
        key_shape(o, "crumple", 9, 1.0)
        key_shape(o, "crumple", 18, 0.85)
    push_shape_clip(orb, "deny", deny_shape)
    def deny_scale(o):
        key_scale(o, 1, 1.0)
        key_scale(o, 18, 0.86)
    push_clip(orb, "deny", deny_scale, 18)

    tris = tri_count(orb)
    blend = save_blend("v2")
    glb = export_glb("v2", [orb])
    print("v2 tris:", tris)
    print("blend:", blend)
    print("glb:", glb)


def build_v3():
    """Wet pearl: subsurface-ish, dusty, almost organic. Least 'VFX ball'."""
    reset_scene()
    orb = uv_sphere("limen_orb_gold_v3", RADIUS)

    # dusty matte patches over a wet-gloss body
    assign(orb, emission_mat("_dustr", lambda nt: dust_nodes(nt, 50.0, 0.08, 0.6)))
    rough_img = bake_emit(orb, "orb_v3_rough_1k", 1024, colorspace="Non-Color")

    # freckled honey-amber base — gold class, organic, not candy
    def base_builder(nt):
        d = dust_nodes(nt, 110.0, 0.0, 1.0)
        ramp = nt.nodes.new("ShaderNodeValToRGB")
        ramp.color_ramp.interpolation = "B_SPLINE"
        # noise Fac clusters around 0.5 — squeeze the ramp for contrast
        ramp.color_ramp.elements[0].position = 0.32
        ramp.color_ramp.elements[0].color = (0.30, 0.15, 0.03, 1)
        ramp.color_ramp.elements[1].position = 0.68
        ramp.color_ramp.elements[1].color = (0.78, 0.52, 0.20, 1)
        e = ramp.color_ramp.elements.new(0.5)
        e.color = (0.55, 0.33, 0.10, 1)
        nt.links.new(d, ramp.inputs["Fac"])
        return ramp.outputs["Color"]
    assign(orb, emission_mat("_base", base_builder))
    base_img = bake_emit(orb, "orb_v3_base_1k", 1024, colorspace="sRGB")

    assign(orb, pbr_mat(
        "limen_orb_gold_v3", base_tex=base_img,
        rough=0.3, rough_tex=rough_img, coat=0.55,
        # faint inner warmth standing in for SSS (flagged in SHADER.md)
        emis_color=(0.45, 0.22, 0.06, 1.0), emis_strength=0.15,
    ))

    add_crumple_key(orb)

    # idle — 24 s: slowest pulse of the three, barely-there roll
    def idle_keys(o):
        scale_pulse(o, 12.0, 0.012, cycles=2)(o)
        key_rot_z(o, 1, 0)
        key_rot_z(o, 721, 360)
        linearize_last_fcurves(o, "rotation_euler")
    push_clip(orb, "idle", idle_keys, 720)

    def hover_keys(o):
        key_scale(o, 1, 1.05)
        key_scale(o, 61, 1.06)
        key_scale(o, 121, 1.05)
    push_clip(orb, "hover", hover_keys, 120)

    def grant_keys(o):
        key_scale(o, 1, 1.05)
        key_scale(o, 4, 0.92)
        key_scale(o, 8, 1.02)
        key_scale(o, 11, 1.0)
    push_clip(orb, "grant", grant_keys, 11)

    def deny_shape(o):
        key_shape(o, "crumple", 1, 0.0)
        key_shape(o, "crumple", 9, 1.0)
        key_shape(o, "crumple", 18, 0.85)
    push_shape_clip(orb, "deny", deny_shape)
    def deny_scale(o):
        key_scale(o, 1, 1.0)
        key_scale(o, 18, 0.86)
    push_clip(orb, "deny", deny_scale, 18)

    tris = tri_count(orb)
    blend = save_blend("v3")
    glb = export_glb("v3", [orb])
    print("v3 tris:", tris)
    print("blend:", blend)
    print("glb:", glb)


def build(variant):
    {"v1": build_v1, "v2": build_v2, "v3": build_v3}[variant]()

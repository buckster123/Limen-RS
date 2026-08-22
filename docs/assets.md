# Limen-RS — Blender asset brief

> Worklist + look bible for the Blender specialist. Code still follows
> [`docs/design.md`](design.md). Product feel is [`docs/LIMEN.md`](LIMEN.md)
> §4 (phenomena) and §12 (production notes). Binding: [`docs/CHARTER.md`](CHARTER.md)
> D2 (six phenomena, no seventh) and D6 (chrome last).
>
> **This is a generation spec, not a runtime crate.** Deliver `.blend` sources
> plus engine-ready glTF. We pick from variants; do not collapse to one look
> until André signs off.

Concept stills (the vibe lock — match these, do not invent a sci-fi HUD):

| File | Phenomenon |
|------|------------|
| `assets/concept-art/01-consent-orb-ribbon.jpg` | Gold orb + thought ribbon, first-person hands |
| `assets/concept-art/02-image-plate.jpg` | Glass-thin plate, silver rim, offered to two palms |
| `assets/concept-art/03-audio-tone.jpg` | Teal standing-wave, spatial, no player chrome |
| `assets/concept-art/04-thinking-weather.jpg` | Projector-beam dust, almost nothing |
| `assets/concept-art/05-palm-chrome.jpg` | Frosted slab on an open palm — **last**, S8 |
| `assets/concept-art/06-wake-afterimages.jpg` | Phosphene ghosts on a real wall |

---

## 1. Look bible (non-negotiable)

Photoreal **room** is the art direction. Phenomena are **optical**, not UI
materials. They have to survive sitting on a real kitchen table in passthrough.

**Do**

- Caustics, silk, projector dust, thin glass, heat haze, wet gold, paper-and-air.
- Light as the medium. Surfaces that could exist as a physical object even if
  they are impossible.
- Palette is **only**: gold / copper / violet / teal / silver. Mixes of those
  four metals plus cool-white dust. Nothing else.

**Do not**

- Neon, iridescent plastic, sci-fi hex grids, holographic scan-lines, visor
  ticks, reticles, energy shields, Iron Man chrome, Clippy, avatars.
- Window decorations, hamburger glyphs, unread badges, docks, cursors.
- A seventh phenomenon type. Map unknown needs onto the six.
- A photoreal human head/hands as a *product* asset. The desktop fake-rig
  spheres stay debug proxies. Quest uses the user's real hands.

Type on ribbons is **light**, not ink on a panel. A single custom face, high
x-height, no serif drama — that typeface is a **separate commission**, not
this Blender pass. Ribbon geometry must leave a clean emissive strip the
shader can write into.

---

## 2. Engine contract (Bevy 0.19, Quest 3 later)

Runtime crate: `crates/limen-app`. Bevy **0.19**, `default-features = false`,
features `3d, ui, png, tonemapping_luts, default_font`. glTF is already
pulled in by `3d`.

| Rule | Detail |
|------|--------|
| Format | glTF 2.0 binary `.glb` for runtime. Keep the `.blend` next to it. |
| Units | Metres. Orb apple-sized ≈ **0.08–0.10 m diameter**. |
| Origin | Local origin at the **grab / poke centroid**. Forward is **−Z** (Bevy). Y-up. |
| Scale | Apply scale before export. No leftover `1,1,1.02` in the glTF node. |
| Materials | Prefer glTF PBR + `KHR_materials_transmission` / `volume` / `ior` / `emissive_strength` / `clearcoat`. Bevy 0.19 `StandardMaterial` consumes these. Do **not** rely on Cycles-only node graphs at runtime. |
| Look-dev | Cycles / EEVEE in the `.blend` is welcome as the *target still*. Bake or approximate into glTF so the Bevy scene can get within 80% without a custom shader. Flag anything that **must** be WGSL. |
| Vertex colour | Allowed. Use it for ribbon ink-mask, filament ember phase, wake fade. |
| UVs | UV0 required. UV1 optional for a second caustic scroll. 0–1, no overlap unless intentional trimsheet. |
| Textures | PNG. Colour in sRGB, ORM / roughness in linear. Max **2K** for a hero plate frame; everything else **1K** or **512**. Quest budget: live plates max 3 × 2K. |
| Triangles | Hero orb **< 8k tris**. Plate frame **< 2k**. Ribbon segment **< 1k** (we instance / strip). Filament **< 400**. Wake ghost **< 300**. |
| Animation | glTF clips, named, looping or one-shot as specified. 30 fps is enough. No baked 90 fps hero caches. |
| Naming | `limen_<kind>_<variant>_<n>.glb` — see §4. Clip names in §5. |
| No scene | Export **the phenomenon only**. No studio lights, no HDRI, no mannequin, no kitchen. We drop it into passthrough. |

Custom WGSL is fine and expected for weather, ribbon write-on, and tone
displacement. For those, Blender still delivers: (a) a look-dev still, (b) a
proxy mesh / volume bounds, (c) a short note of the parameters the shader
must expose.

---

## 3. Delivery layout

```
art/blender/                 # sources — not loaded at runtime
  orb/
  ribbon/
  plate/
  tone/
  filament/
  weather/
  wake/
  palm/
  _lookdev/                  # the stills we pick from (PNG, 1920×1080)
assets/phenomena/            # engine-ready .glb + textures
  orb/
  ribbon/
  plate/
  tone/
  filament/
  weather/
  wake/
  palm/
```

Each variant ships as a folder:

```
assets/phenomena/orb/gold_v1/
  limen_orb_gold_v1.glb
  README.md                  # 8–12 lines: intent, tri count, clip list, "needs WGSL?"
```

Look-dev stills: `art/blender/_lookdev/<kind>_<variant>_vN.png`, **three
angles** per variant (front / 3/4 / silhouette against a mid-grey and
against a photographed kitchen plate — we will composite). If a kitchen
plate photo is annoying, a mid-grey + a warm-wood plane is enough.

**Always ship at least three distinct variants per kind** so we can pick.
"Distinct" means different *form language*, not a roughness slider.

---

## 4. Worklist (builder order)

Priority follows charter D6. Chrome last. Do not start with the Palm.

| Pri | Kind | Variants | Animations | Slice it unblocks |
|-----|------|----------|------------|-------------------|
| **P0** | Gold consent orb | 3 form-languages × idle/hover/grant/deny | S2 desktop poke, S5 live grant |
| **P0** | Copper orb | 3, same clip set as gold | S5 |
| **P0** | Violet orb | 3, plus a "heavier" hold-pose | S5 two-hand hold |
| **P1** | Thought ribbon | 3 weaves (silk / crystalline / wick) | S4 |
| **P2** | Image plate | 3 frames (thin glass / paper-glass / silver-rim) | S6 |
| **P2** | Tone wave | 3 (thread / membrane / ember-line) | S6 |
| **P3** | Filament + bead | 2 threads × 3 bead kinds (image/audio/text) | S4–S6 |
| **P3** | Weather motes / volume bounds | 2 (particle proxy + volume cage) | S3 |
| **P4** | Wake ghosts | 3 (orb-ghost / ribbon-ghost / plate-ghost) | S7 |
| **P5** | Palm slab | 2 (frosted glass / thin ice) | S8 — **do not start before P0–P2 exist** |

Audio beds, haptics, and the ribbon typeface are **out of this brief**.
Tone *geometry* is in; the song itself is the agent's audio.

---

## 5. Animation clip names

One naming scheme so Bevy `AnimationPlayer` clips are boring to wire:

| Clip | Loop | Notes |
|------|------|-------|
| `idle` | yes | Gold: slow wet pulse. Violet: slower, heavier. Copper: slower still. |
| `approach` | no | Glass-wet tick. 8–12 frames. Driven later by proximity. |
| `hover` | yes | Slight scale-up + caustic crawl. Desktop mouse uses this. |
| `grant` | no | Soft strike, then settle or dissolve. ~0.35 s. |
| `deny` | no | Dry crumple. Mesh must remain a sphere-ish silhouette, not a cartoon squash. |
| `hold` | yes | Violet only. Weight, not a progress bar. |
| `drift` | yes | Unanswered orb, centimetres closer over 20 s — can be a tiny root motion. |
| `retreat` | no | After ~45 s unanswered. Mid-field, slower pulse. |
| `write_on` | no | Ribbon: ink travelling along UV. |
| `fold` | no | Ribbon helix for long answers. |
| `slide_in` | no | Plate from Horizon. Paper-and-air, no whoosh pose. |
| `catch` | no | Plate received into Near. |
| `wave` | yes | Tone standing-wave. Amplitude is a shader param, not a huge morph. |
| `collapse` | no | Tone thrown downward. |
| `travel` | yes | Filament embers. |
| `bead` | no | Filament success. |
| `crack` | no | Filament fail, one violet snap. |
| `afterimage` | yes | Wake: almost still. |

If a variant cannot support a clip honestly, **omit it** and say so in the
folder README. Do not fake a grant with a scale-up.

---

## 6. Per-kind briefs

### 6.1 Consent orb (P0 — start here)

Near-field, slightly in front of the sternum. Apple-sized. The only motion
when the agent is waiting on you.

Read `docs/LIMEN.md` §4.5. Three **classes**, three **form-languages** each
= 9 hero orbs. Form-languages (use all three, one per variant index):

1. **Caustic glass** — thin shell, inner fire, real caustics on a table.
   Closest to `01-consent-orb-ribbon.jpg`.
2. **Liquid metal** — mercury-gold / copper / violet, slow internal roll,
   no hard highlight grid.
3. **Wet pearl** — subsurface, dusty, almost organic. Least "VFX ball."

Class colour (keep saturation adult, not candy):

| Class | Hex-ish | Feel |
|-------|---------|------|
| Gold | `#d4a537` family | Warm, easy poke. Reversible writes. |
| Copper | `#b87333` family | Slower pulse. Network / fetch. |
| Violet | `#6b3fb0` family | Cold, *heavy*. Two-hand hold 0.6 s. |

Inspect state (hold without poke): a short args caustic crawls across the
surface. That can be a UV scroll + emissive mask, not modelled glyphs.

**Grant** is a strike, not an explosion. **Deny** is a crumple, not a
shatter into 400 shards (Quest cannot afford that, and it looks like a
game pickup).

### 6.2 Thought ribbon (P1)

A strip of light, slightly off-gaze. Length is real. Long answers fold
into a gentle helix. Not a scrolling panel.

Variants:

1. **Silk** — the concept-art trail. Soft, fibres, gold dust.
2. **Crystalline** — cooler, for code segments of the same ribbon.
3. **Wick** — compressed one-line, still the same family.

Need a **repeating strip** mesh (or a curve + profile) with a stable UV
along length (`u` = 0 at the origin, 1 at the live tip) so a shader can
write glyphs. Include a 2–3 m authoring length; we trim in engine.

Heading / list / code are *felt* on the same mesh (brighter, beaded,
cooler) — do not model three separate products.

### 6.3 Plate (P2)

Glass-thin, silver rim, slightly tilted, offered. Slides from Horizon.
No download-button geometry. No viewer chrome.

Variants:

1. **Museum glass** — 2–3 mm, bevel barely there, silver edge.
2. **Paper-glass** — a hint of fibre in the rim, warmer.
3. **Deep rim** — still thin, but a catchable edge for pinch-corners.

Image is a **texture slot** on the front face, not modelled content.
Keep the front face a clean quad (or a very light grid) so we can swap
`StandardMaterial.base_color_texture` at runtime. Aspect 4:3 and 1:1
are enough; 16:9 can share the 4:3 mesh with letterbox in the texture.

### 6.4 Tone (P2)

The room plays the song. The only visible control is a teal standing-wave.

Variants:

1. **Thread-wave** — concept art `03-audio-tone.jpg`. Layered sine threads.
2. **Membrane** — a single silk sheet in the same teal, displacement.
3. **Ember-line** — almost nothing: one bright ember and a faint wake.

Pinch-ember, stretch-to-seek, two-hand pull = volume — those are engine
gestures. Mesh just has to **read** as a wave you could pinch. An
end-ember vertex or a small separate ember mesh helps picking.

### 6.5 Filament (P3)

Thin luminous thread Horizon → Mid. Embers travel. Success **beads**;
failure **cracks** once (violet).

Thread: a cheap tube or ribbon, < 400 tris, world-length authored at 2 m.
Bead variants: image (tiny plate-seed), audio (tiny teal ember), text
(tiny wick). Dissolve = the thread is enough, no bead.

### 6.6 Weather (P3)

Default presence. No avatar. Idle is almost nothing.

Blender delivers:

1. **Mote proxy** — a single dust flake, instanced. < 80 tris. Additive.
2. **Volume cage** — a unit box / sphere the WGSL volume can fill, with a
   density preview in the look-dev still.

Do not ship an 8k-particle cache. Runtime budget is one GPU buffer, < 8k
live, or a fullscreen volume.

Thinking = denser along a faint filament. Error = **one** cold-violet pulse,
then settle — never a looping error animation.

### 6.7 Wake (P4)

Peripheral afterimages. Phosphenes, heat-haze, faint plates and
ribbon-ghosts. Capacity 12, then the oldest dies.

Variants are **ghosts of the other kinds**, not new types: orb-ghost,
ribbon-ghost, plate-ghost. Cheaper, more transparent, almost no specular.
Match `06-wake-afterimages.jpg`.

### 6.8 Palm slab (P5 — last)

Frosted glass, summoned from an open palm. Ashamed. Exists only while
the palm faces up.

Two variants, then stop. This is emergency chrome. If it looks like a
product, it is wrong. Content (settings, log, keyboard) is Bevy UI on
the slab, not modelled keys — unless a *very* light engraved keyboard
ghost helps the frosted look. Modelled QWERTY is a trap.

---

## 7. Shader / texture notes the specialist should flag

Write a `SHADER.md` in the variant folder when the glTF cannot carry the
look. Expected WGSL later (not this pass to author, but call the
parameters):

| Phenomenon | Likely WGSL | Params to expose |
|------------|-------------|------------------|
| Weather | Fullscreen / volume dust | density, colour-temp, filament bias |
| Ribbon | Unlit strip + SDF or atlas glyphs | write-head, fold, ink colour |
| Tone | Vertex displacement along a curve | amplitude, frequency, pause |
| Orb inspect | Caustic crawl | tool-name mask, crawl speed |
| Wake | Heat-haze impostor | age, kind |

Do **not** spend a week on a Cycles-only orb that cannot be approximated
with transmission + emissive + a 1K caustic map.

---

## 8. Review protocol

1. Drop look-dev stills in `art/blender/_lookdev/`. Three angles, three
   variants, per kind.
2. André + this repo pick **one form-language per class** (gold/copper/violet
   may share a language or not — do not assume they must).
3. Then we take that winner to glTF polish + clips. Losers stay in the
   folder; do not delete. Taste changes.
4. A variant is "done" when: stills exist, `.blend` is saved, `.glb` imports
   in `limen-app` at 1:1 metres, clips play, tri count is in budget, folder
   README is honest about WGSL leftovers.

**Picked (2026-08-22):** gold class = **v1 caustic glass** (loaded in
`limen-app`). v2 liquid metal is a keeper for a later class. v3 wet pearl
stays on disk as the organic alternate.

First in-engine drop is done: gold_v1 `idle` / `hover` / `grant`. Copper /
violet and the other kinds stay look-dev until we say go.

---

## 9. Explicitly out

- Avatars, Apex face ember, Clippy.
- Locomotion gizmos, playspace grids, skyboxes.
- Cursor, window chrome, docks, toasts.
- Photoreal fake-rig body for the desktop window.
- Sound design (sibling pass).
- Ribbon typeface (sibling pass).
- Baking the real kitchen. Passthrough is the kitchen.

If a request in chat fights this file, this file wins until the charter
is amended.
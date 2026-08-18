# LIMEN
### The threshold face of ApexOS
**v1 design specification — Meta Quest 3 · mixed reality · Rust**

> **Adopted 2026-08-18.** Product thesis below is binding. Wire chapter (§9) was
> iterated against ApexOS-RS `origin/main` — see `EVAL.md` in this folder. The
> living copies are `docs/LIMEN.md` (this brief) and `docs/design.md` (the
> contract). If this draft and those disagree, the `docs/` copies win.

> *Limen* (Latin): a threshold. Not a dashboard. Not a chatbot. The membrane where an agent’s work becomes something you can catch, keep, refuse, or let drift into the wake.

ApexOS already says it: **one core, every face.** The kiosk has a raymarched face. The PWA has a chat. Limen is the face that is not a face — a sensory stream in the room you actually live in.

This document is the builder brief. It is opinionated on purpose. Where something is v1-cut, it says so.

---

## 0. One-liner

A passthrough-first Quest 3 client that turns ApexOS-RS events into **phenomena** in peripersonal space. Hands and voice are the primary language. Classical chrome is an emergency instrument summoned from an open palm.

---

## 1. Thesis

Every existing agent UI — desktop, mobile, “spatial” included — is a **log with buttons**. A chat transcript is a filing cabinet. A floating panel in VR is the same filing cabinet, hung in the air.

Limen inverts that.

- The agent is not a character you look at.
- The agent is **weather** in the room, plus **objects that arrive**.
- Finished work does not “notify.” It **manifests**.
- Your hands do not click. They **receive, keep, refuse, forget**.
- Closing is the wrong verb. The right verb is **forgetting**.

If a builder ever adds a window chrome, a cursor, a hamburger, or a robot avatar to v1, they have left the design.

---

## 2. What this is not

- Not Immersed / Horizon Workrooms with an agent tab.
- Not an Iron Man HUD. No visor ticks, no reticle, no orbital menu of icons.
- Not a 3D chat bubble field.
- Not an avatar companion (the Apex face can arrive later as an optional ember, never as the product).
- Not a locomotion experience. You stand or sit in your room. The room is the app.
- Not Slint-inside-the-headset for v1. The kiosk UI is a sibling face, not a texture glued onto this one.

---

## 3. The room model

Quest 3 passthrough is the canvas. Phenomena are composited in stereo over the real room. No virtual skybox. No playspace grid.

### Rings (measured from the head)

| Ring | Distance | Role |
|---|---|---|
| **Near** | 0.30–0.80 m | Working memory. Consent orbs. Things you can grab without stepping. |
| **Mid** | 0.80–2.0 m | The stream. Ribbons write here. Plates wait to be received. Tones hang over furniture. |
| **Wake** | periphery + slightly behind | Dismissed afterimages. Not gone — demoted. Pinch to recall. |
| **Horizon** | above-right / above-left, just outside comfortable gaze | Generation origin. Plates *slide in from here*. You never stare at a spinner. |
| **Palm** | 0.25–0.45 m, above an open hand | The ashamed chrome. Settings, chat log, keyboard. Exists only while summoned. |

Rings are not drawn. They are felt through spawn positions and lerp targets.

### Placement rules

1. New phenomena spawn **off-gaze**, then ease into a comfortable offset (15–25° from current gaze, never dead-center unless it is a consent orb that has gone urgent).
2. Never spawn inside the user’s head or inside a real wall if a scene hit exists. If scene mesh is unavailable in v1, clamp to a spherical shell in front of the head.
3. Pinned objects become **world-locked** (spatial anchors when available; stage-space fallback).
4. Unpinned working-memory objects are **head-relative with heavy damping** — they drift with you like a thought, not like a helmet sticker.

### Handedness of memory (this is a feature, not a flourish)

Where you put a thing decides what it is:

| Placement | Meaning |
|---|---|
| Pull toward chest, release | **Personal pin.** Follows you. Survives the turn. |
| Place on a real table / mid-field | **Session object.** Stays in the room until the session ends. |
| Place on a real wall | **Persistent pin.** Spatial anchor. Still there tomorrow. |
| Swipe radially away | **Forget.** Becomes a wake afterimage. |

The builder should implement these four outcomes as first-class states, not as “grab and drop.”

---

## 4. Phenomenon vocabulary

Everything the agent does becomes one of these. Do not invent a seventh type for v1. Map to these.

### 4.1 Weather — the agent’s body

The default presence. No avatar.

- **Idle:** almost nothing. A slight coolness in the air, a barely audible floor tone.
- **Thinking (`agent_thinking`):** microscopic silver dust in a projector-beam, denser along a faint filament. Pitch floor rises a few cents.
- **Speaking / writing:** dust condenses into the thought ribbon. Weather thins.
- **Blocked / waiting on you:** air stills. Color temperature drops. Consent orb is the only motion.
- **Error:** a single cold-violet pulse through the volume, then settle. Do not loop an error animation.
- **Colony (later):** other nodes are distant pressure systems on the real horizon — not a roster.

Weather is a full-room particle field at very low density. Budget: one GPU particle buffer, < 8k particles, additive, no collision. If thermal is tight, weather becomes a single full-screen volume shader with scroll.

### 4.2 Thought ribbon — text as a thing you can tear

Streaming `agent_text` deltas write themselves as a silk ribbon of light, slightly to the side of gaze.

- Letters appear as if inked, not typed in a box.
- The ribbon has length. Long answers fold into a gentle helix, not a scrolling panel.
- **Pinch a phrase and pull it off** → that fragment becomes the next `user_prompt` (the quote-tear).
- Two-hand pull-apart expands the type. Push-together compresses to a one-line wick.
- Swipe-away forgets the whole ribbon.

Markdown is *felt*, not rendered as a document: headings slightly larger and brighter; lists bead; code is a cooler, more crystalline segment of the same ribbon. No markdown chrome.

### 4.3 Plate — an image that is handed to you

When the agent makes an image, it does **not** pop. It slides from the Horizon into mid-field, slightly tilted, glass-thin, silver rim, as if someone is offering you a print.

- If your hands rise to receive, it finishes the journey into Near.
- If you do not receive, it waits politely in Mid, hovering.
- Pinch-corners to scale. Flick toward a wall to pin. Swipe to forget.
- No download button. No “open in viewer.” The plate *is* the viewer.

### 4.4 Tone — sound with no player

When the agent makes a song or any audio, the **room starts playing it**. Spatialized, mid-field, over the nearest real surface if we have one.

The only visible control is a teal standing-wave ribbon:

- Pinch the ember = pause / resume.
- Stretch along the wave = seek.
- Two-hand pull-apart = volume up (yes, unusual; it feels like enlarging the sound).
- Throw downward = stop. The wave collapses into the table and is gone.
- No timeline, no skip icons, no album art unless a plate arrives with it.

### 4.5 Consent orb — policy as physics

`approval_pending` does not become a card. It becomes a hovering chromatic sphere in Near, slightly in front of the sternum.

| Tool class | Orb |
|---|---|
| Reversible / write | Warm gold, apple-sized, easy to touch |
| Network / fetch | Copper, slower pulse |
| Destructive / run_command / evolution | Cold violet, *heavier*, requires **two-hand hold for 0.6s** to grant |

Behaviors:

- **Poke / palm-touch** → `{type:user_approval, action:<id>, granted:true}`
- **Pinch-crush or flick down** → `granted:false`
- **Hold (don’t poke)** → inspect: tool name + a short args caustic crawls across the sphere’s surface. This is the only “read the command” UI.
- **Ignore** → the orb drifts closer by centimeters over ~20s. Weather stills. It never touches your face. After ~45s it retreats to Mid and pulses slower. It does not auto-deny.
- Unanswered orbs bend nearby unpinned phenomena slightly toward them (a tiny gravity well). Your attention is being requested.

Honor ApexOS latch etiquette in space: if the user swipe-forgets an orb (rare; they should grant/deny), treat it as a user-close. Do not respawn that class of ambient prompt this session.

### 4.6 Filament — work in flight

`tool_requested` without approval, workers, long jobs: a thin luminous thread from Horizon toward Mid.

- While running, dull embers travel along it.
- On `tool_result` success the filament **beads** — the bead becomes a plate, a tone, or a short ribbon, then the thread dissolves.
- On failure the filament **cracks** once (violet) and fades.

Multiple workers = multiple filaments. This is the work board, with no board.

---

## 5. Interaction language

Hands first. Voice second. Controllers are haptic prosthetics, not the grammar.

### 5.1 Gesture set (v1)

Keep this set small. A tech-demo of twenty poses will kill the product.

| Intent | Gesture | Notes |
|---|---|---|
| Attend | Gaze dwell ~400 ms on a phenomenon | Soft spotlight only. No reticle. |
| Grab | Pinch on highlighted phenomenon | Standard Quest pinch. |
| Receive | Both palms up toward an incoming plate | Completes the hand-off lerp. |
| Keep / pin | Grab + pull to chest or place | See handedness table. |
| Forget | Grab + radial swipe away from body, or a flick with velocity | Object becomes wake. |
| Approve | Poke / open-palm touch on orb | Gold/copper. |
| Commit-approve | Two-hand hold on violet orb 0.6s | Destructive. |
| Deny | Pinch-crush (both fingers through the orb) or flick down | |
| Inspect | Hold without poke > 350 ms | |
| Expand / compress | Two-hand distance change | Ribbon type size, plate scale, tone volume. |
| Quote-tear | Pinch a ribbon segment, pull off | Spawn a short “your words” condensation. |
| Summon chrome | Open palm, hold 0.8s, waist-to-chest | Palm slab rises. |
| Dismiss chrome | Palm down, or start speaking | Chrome is ashamed. It leaves. |
| Cancel turn | Edge-of-hand chop across Mid (v1.1 if chop recognition is noisy) | Sends `user_cancel`. Voice “stop” is the v1 path. |

No teleport. No snap-turn. No ray pointer unless a controller is actually in the hand.

### 5.2 Voice

Two layers, never mixed up:

1. **Local speech-acts** (on-device, tiny vocab): *yes, no, do it, stop, keep, gone, later, more, less, settings, type, fresh.* Bound to the gaze spotlight.
2. **Talking to the agent**: anything else becomes `{type:user_prompt, text}`. No wake word while the attention bloom is in gaze. If you look away at the real room and speak, Limen does not steal it (Quest system voice / conversation).

Your own speech leaves a brief **condensation trail** in the air — a few words of vapor — then fades. Pinch the trail within ~4s to edit/resend. This replaces the chat input line for 90% of turns.

### 5.3 Controllers

If a controller is gripped:

- The same grammar maps onto trigger = poke, grip = pinch, flick via IMU.
- Orbs gain a faint haptic tick on approach.
- Prefer hands whenever tracking is valid. Multimodal is fine; do not require controllers.

---

## 6. Working memory and the Wake

Miller, not a window manager: **at most 5 unpinned phenomena** in Near+Mid.

- Overflow: oldest unpinned object auto-forgets into the Wake.
- Pins (chest / table / wall) do not count against the 5.
- Consent orbs **always** count, and they win: if the field is full, something else wakes to make room.

The Wake is peripheral afterimages — phosphenes, heat-haze, faint plates and ribbon-ghosts along the real wall you last faced.

- Capacity: ~12 afterimages, then the oldest truly dies.
- Pinch an afterimage to recall it into Mid.
- There is no “history panel” in the main mode. History lives in the Palm chrome for emergencies.

Swipe-away is **forgetting**, not closing. The object does not pop out of existence. This is the single most important unintuitive-until-used rule. Teach it once with a first-run gesture, then never tutorial again.

---

## 7. The Palm — ashamed chrome

Palm-up hold 0.8s summons a frosted glass slab from the hand.

It contains only what the stream cannot:

- Connection / node / identity / token
- Policy mode readout (suggest / ask / yolo) — display only
- Session list + “fresh” (also both-palms-wipe)
- Full chat log (the archive, not the live stream)
- Virtual keyboard (also summoned by saying “type”)
- Debug: fps, WS seq, phenomenon count, thermal

Rules:

- The slab is world-locked to the palm while the palm faces up; it dies the instant the user speaks a prompt or turns the palm down.
- No agent content originates here. The agent still writes ribbons, not log lines.
- Keyboard is for secrets, URLs, and the 5% of prompts you will not say aloud. The moment voice starts, the keyboard leaves.

This is how Limen stays a stream without becoming a trap when you need a setting.

---

## 8. First-run (90 seconds, then never again)

No tutorial menu. The first connection plays a single scripted beat:

1. Weather gathers.
2. A gold orb appears. A ribbon writes: *touch to let me in.*
3. After approve, a plate slides from the Horizon — a simple generated image of *this* room’s window light, if we have passthrough context; otherwise a calm landscape.
4. A tone plays two bars and waits to be pinched.
5. The orb, plate, and tone then wait. If the user swipes one, it becomes a wake afterimage and a last ribbon says: *forgotten, not gone. pinch the edge to bring it back.*

Then Limen is silent. Silence is a first-class state. There is no “what can I help you with.”

---

## 9. ApexOS-RS mapping

Limen is a **sibling client** of `ui-slint` and the PWA. Same daemon, same wire, different face.
Ground-truthed against `apexos-protocol` + `docs/agentd-protocol.md` + `docs/web-ui.md`
+ `docs/voice.md`. Full errata: `EVAL.md`.

- Connect: `ws://<node>:8787/ws?token=<session-token>`. Server **pushes**
  `{"type":"session_init","session_id":N,"history":[…]}` first. That greeting is
  **not** an `Event` variant — parse it as raw JSON, then typed-dispatch the rest.
- Auth: PWA 3e login. `GET /api/auth/profiles` → `POST /api/auth/login {user_id,pin}`
  → `{ok, token, …}`. `GET /api/auth/me` revalidates. Unclaimed node: `/api/auth/setup`
  on loopback only. Discovery: `_apexos._tcp` / `GET /api/mesh/nodes`.
- Outbound: deserialize `apexos_protocol::Event`. Log undecodable frames. Never crash.
- Inbound intents stay the hand-built `ClientEvent` JSON. The gateway stamps `session`.
  A wrong field name is **silently dropped** (no error). Echo `nonce` on every grant:

```json
{"type":"hello","new":true}
{"type":"hello","resume_session":42}
{"type":"set_persona","persona":"apex"}
{"type":"user_prompt","text":"..."}
{"type":"user_approval","action":5,"granted":true,"nonce":881726453012}
{"type":"user_cancel"}
```

`user_cancel` aborts the turn and emits **no** `turn_complete` — clear local busy.

### Event → phenomenon

| Frame | Phenomenon |
|---|---|
| `session_init` (gateway greeting) | Weather settles. Replay `history` into Wake afterimages (v1: do not rebuild every ribbon). |
| `agent_thinking` | Weather shimmer + faint filament |
| `agent_text{delta}` | Ribbon writes. This is also the busy signal — Rust agentd never emits `turn_started`. |
| `turn_complete` | Weather settles. Ribbon finishes. Optional `POST /api/tts` → weather-voice. |
| `tool_requested` | Filament + ember. **Ignore `needs_approval`** (always false). Wait for `approval_pending`. Remember `call.id → call.tool` — `tool_result` will only carry the id. |
| `approval_pending` | Consent orb in Near. Class from `call.tool` (gold / copper / violet). Hold `nonce`. `propose_evolution` / `run_command` / `apply_daemon_update` are violet. |
| `tool_result` | Filament beads. Classify via the remembered tool name + `output.content` (`vision.path` / `vision.b64` → Plate; sonus / audio path → Tone; else short ribbon or dissolve). |
| `error` | One violet weather pulse |
| `sensor_alert` | Peripheral heat-bloom. Do not auto-open chrome. Latch if forgotten. |
| `worker_state_changed` | Extra filaments, one per live worker (`session: 0` is a remote-row sentinel — do not key residency off it). |
| `wake_triggered` | Attention bloom brightens; listen |
| `evolution_proposed` | Audit/global. The orb already fired on the matching `approval_pending`. Do not spawn a second orb. |

### Media

v1 does not invent a new binary frame type.

- Workspace files: `GET /api/workspace/download?path=<rel>&token=…`. Image listing:
  `GET /api/workspace/images`. **`/api/media/*` is USB exo-workspace, not artwork.**
- Images decode off the render thread (tokio + `image` crate) → wgpu texture → Plate.
- Audio: decode → spatial source on the Tone entity. Sonus: `/api/sonus/stream`.
- Detect `vision.path` / `vision.b64` on tool output. Those become Plates.

### Latch etiquette

ApexOS adaptive UI: the human always wins. Port the idea, not the window manager.
`ui_*` (`ui_open` / `ui_arrange` / `ui_theme` / `ui_reflex`) are desktop WM tools
riding `tool_requested`. v1 ignores them as verbs.

- Agent-spawned phenomenon the user forgets → latched. Limen will not auto-respawn
  that *kind* for the rest of the session (e.g. a sensor bloom they swiped away).
- User-summoned Palm chrome is never “agent opened.”
- Latches clear on “fresh” (`hello{new:true}`).

### Voice path

A Quest is a remote client. Same split as ui-slint / the PWA (`docs/voice.md`):

- Short speech-acts: on-headset.
- Long prompts: record on-headset, `POST /api/transcribe` (raw body). Do not call
  `/api/record/*` (that records the *node* mic).
- TTS: `POST /api/tts {text}` → WAV → spatialize as weather-voice at Mid, slightly
  above the ribbon. Do not call `/api/speak` (that plays on the node).

---

## 10. Other systems (after ApexOS-RS v1.0)

Do **not** fork the phenomenon vocabulary.

Add adapters behind a single trait:

```rust
trait StreamSource {
    fn inbound(&mut self) -> impl Stream<Item = PhenomenonIntent>;
    fn send(&mut self, act: HumanAct); // prompt / approve / cancel
}
```

- **Apex adapter** (v1): `Event` → `PhenomenonIntent`
- **MCP adapter** (later): tool-call / tool-result / elicitation → same intents
- **Hermes / grok-build**: sockets or HTTP streams mapped to the same six phenomena

The headset never knows which daemon it is inhabiting. Weather, ribbons, plates, tones, orbs, filaments are the whole language.

---

## 11. Technical architecture — Quest 3 v1

### Why Rust

ApexOS-RS is a pure-Rust colony. The protocol crate is already a serde-only dependency. A Rust face means one language from daemon to retina, and the phenomenon layer can later be reused on desktop/PCVR without a rewrite.

Quest is Android / OpenXR. This is possible. It is not the easiest path. We take it because it is the path that belongs to this OS. We keep an escape hatch.

### Recommended stack

```
limen/                          Cargo workspace
  crates/
    limen-app                   Bevy app + OpenXR session + Android entry
    limen-phenomena             ECS: Weather, Ribbon, Plate, Tone, Orb, Filament, Wake
    limen-gesture               Hand-tracking FSM (26-joint → the v1 gesture table)
    limen-protocol              apexos-protocol + WS client + adapters
    limen-audio                 Spatial playback, tone wave, TTS sink
    limen-wake                  Working-memory cap, afterimages, latch set
```

- **Engine:** Bevy + `bevy_mod_openxr` / `bevy_mod_xr` (`fb_passthrough`, `handtracking`)
- **Target:** `aarch64-linux-android`, NativeActivity, Vulkan
- **Protocol:** `apexos-protocol` git dep, JSON over tokio-tungstenite (postcard later if agentd grows a binary UI socket)
- **Threading:** Bevy owns the XR frame. Tokio runtime on a side thread for WS, decode, REST. Commands inbound via `mpsc` → ECS. Never block the render world.
- **Fallback HUD:** Bevy world-space quads. **Not Slint-in-XR for v1.** Render-loop ownership is how hybrid HUDs die on a headset.
- **Desktop debug binary:** same scene, fake rig (head + two hand proxies). Mandatory. Most of the gesture FSM and phenomenon motion must be iterable without a headset.

### Escape hatch

If Bevy-on-Quest packaging or thermal misses the v1 window: **Godot 4.7 OpenXR + Rust GDExtension** for `limen-protocol` / `limen-gesture` / `limen-wake`. The crates above are designed to be engine-agnostic on the logic side. Do not start in Unity. It fights the colony.

### Android / Quest manifest (minimum)

- `android.hardware.vr.headtracking` required
- `com.oculus.feature.PASSTHROUGH` required
- `oculus.software.handtracking` required
- permissions: `HAND_TRACKING`, microphone, internet (LAN)
- Tracking: 6DOF, stage or local-floor
- Blend: alpha / passthrough

### Performance budget (non-negotiable)

| Item | Budget |
|---|---|
| Frame rate | 72 Hz locked. 90 Hz only if thermal headroom is proven |
| PSS | stay well under 5.75 GiB; design for ~1.2–1.8 GiB steady |
| Unpinned phenomena | ≤ 5 |
| Wake ghosts | ≤ 12, each a cheap transparent mesh / impostor |
| Particles | ≤ 8k, or a volume shader instead |
| Texture: live plates | max 3 × 2K, rest downsampled to 1K |
| Audio sources | 1 weather bed + 1 TTS + 1 tone + 1 UI tick |
| Gesture FSM | < 0.3 ms / frame |
| WS apply | coalesce; never more than one phenomenon-spawn per 80 ms |

Foveated rendering on. Late-latched poses. No MSAA 4x on the whole scene — phenomena are simple enough to look sharp with MSAA 2x or even none plus a light FXAA.

Comfort: this is a standing/seated MR app. If the user walks, weather thins and unpinned objects damp harder. No artificial locomotion, no vehicle, no snap-turn.

### First-run engineering slice (builder order)

1. Empty passthrough + two tracked hands + a single gold orb you can poke.
2. WS hello → `session_init` → weather shader.
3. `agent_text` → ribbon (even if the ribbon is a strip of world-space text at first).
4. `approval_pending` → orb round-trip.
5. Image fetch → plate slide from Horizon.
6. Audio → tone wave.
7. Wake + 5-cap.
8. Palm chrome last.

Do not build the chrome first. That path recreates the PWA in mid-air.

---

## 12. Visual / audio / haptic production notes

For the later asset pass (Blender, image models, sound):

### Look

- Photoreal room is the art direction. Phenomena are **optical**, not “UI materials.”
- Think: caustics, silk, projector dust, thin glass, heat haze. Not neon, not iridescent plastic, not sci-fi hex grids.
- Type on ribbons: a single custom face, high x-height, no serif drama. Treat it as light, not ink on a panel.
- Gold / copper / violet / teal / silver are the whole palette. Nothing else.

### Sound

- Weather floor-tone: a very quiet fifth, almost felt.
- Orb: a glass-wet tick on approach, a soft strike on grant, a dry crumple on deny.
- Plate arrival: paper-and-air, not a whoosh.
- Tone: the content *is* the sound. The wave does not need a UI bed.
- No UI song. No notification chime.

### Haptics (controllers only)

- Orb proximity tick
- Grant strike
- Deny crumple
- Plate catch (one short bump)

Hands have no haptics. Visual + audio must carry the same grammar alone.

---

## 13. Scope cuts

### v1 (must)

Passthrough, hands, voice, six phenomena, Wake, Palm chrome, one ApexOS-RS node on LAN, approval round-trip, image plates, audio tones, desktop debug rig.

### v1.1

Spatial anchors for wall pins, scene-mesh sit-on-furniture, chop-to-cancel, quote-tear, condensation-trail edit, two-hand destructive approve polish.

### Later

Colony weathers, Apex raymarched face as optional ember, MCP / hermes / grok-build adapters, eye-tracked foveation niceties, Bevy “Tier B” compose verbs, sharing a pinned plate into the mesh.

### Explicitly never (for this face)

Cursors. Window decorations. Hamburger menus. Agent as Clippy. Locomotion. A home-world. Notification toasts. Unread badges. A dock.

---

## 14. A single turn, end to end

You are in the kitchen. Weather is idle.

You look toward the bloom and say: *make a quiet piece in the key of the fridge hum, and a still of this window.*

Condensation trail fades. Filaments grow from the Horizon. Weather dusts.

A plate slides in from above-right. You raise your hands; it settles between them. You flick it toward the real wall. It stays.

The room begins to play. A teal wave hangs over the counter. You pinch the ember when a guest walks in. Later you stretch the wave and the piece continues.

A gold orb has been waiting — the agent wants to write the file into the workspace. You poke it. It dissolves into a brief warm dust.

You swipe the leftover ribbon away. It becomes a wake ghost on the wall by the door.

You do not open a menu. You do not say “stop assistant.” The room is just a room again, with a picture on the wall and a song you can restart by pinching a ghost.

That is Limen.

---

## 15. Open questions for the builder (do not block v1)

1. Quest scene API vs. stage-space for v1 wall pins — start stage-space, add anchors in v1.1.
2. Whether Kokoro TTS is played on-node and streamed, or the headset fetches the wav. Prefer node-side generation, headset-side spatialize.
3. Pairing UX: mDNS list of Apex nodes as faint horizon embers you poke, vs. typing an IP in the Palm. Do both; mDNS first.
4. How much of `ui_*` to honor. v1: ignore arrange/theme, honor the latch idea, ignore window verbs.
5. Binary WS later. JSON is correct until profiling says otherwise.

Answers from Andre, closed 2026-08-18 against the live tree:

1. Stage-space v1; spatial anchors v1.1.
2. `POST /api/tts` on the node, spatialize on the HMD. `/api/speak` is kiosk-only.
3. No native ApexOS Android client exists to copy. Pairing is the PWA 3e login
   (profiles + PIN → session token) plus `_apexos._tcp` / `GET /api/mesh/nodes`
   as horizon embers. Palm IP is the fallback.
4. Ignore `ui_*` window verbs. Honor the latch. A spatial reflex table (same
   global triggers as `ui_reflex`) is allowed later if it earns a place.
5. JSON until a profile says otherwise.

---

*Limen is a face of ApexOS-RS. It must remain a client. The daemon stays the mind. The headset is a sense organ and a pair of hands.*

# Gotchas — the invariant ledger

> **RULE: before modifying ANY subsystem, grep this file for it and read the matching
> entries.** These are load-bearing invariants — most were written after something broke
> on a live node, and many end with an explicit "don't do X" that a future change would
> otherwise walk straight into.

- **`session_init` is not an `Event`.** The gateway synthesizes
  `{"type":"session_init","session_id","history"}` (`make_session_init`).
  `from_str::<Event>` fails on it. ui-slint handles it as raw JSON *before* typed
  dispatch. **Don't** feed every WS text frame to `Event`.

- **`user_approval` without `nonce` never grants.** Zero / missing / mismatched
  nonce is ignored and does **not** consume the pending entry. Pre-nonce examples
  in older docs are traps. **Don't** send `{action, granted}` alone.

- **`needs_approval` is always false.** The supervisor emits `approval_pending`
  when policy says Ask. **Don't** wait on the flag on `tool_requested`.

- **`tool_result.call` is a bare number.** `tool_requested.call` is a `ToolCall`
  object. The result has no tool name. **Don't** read `call.tool` on a result.

- **`/api/media` is USB, not artwork.** Images come from
  `/api/workspace/download`. **Don't** invent `/api/media/{id}`.

- **HMD voice is client-side.** `POST /api/tts` and `POST /api/transcribe`.
  `/api/speak` and `/api/record/*` drive the *node's* ALSA. **Don't** call them
  from Quest.

- **Policy mode is not `ask`.** Modes: `suggest` / `auto-edit` / `yolo`. `ask` is
  a per-tool rule. **Don't** write `ask` into `mode`.

- **`user_cancel` has no `turn_complete`.** Clear filaments / busy / orbs locally.
  **Don't** wait for a complete after cancel.

- **`evolution_proposed` is not the orb.** The orb is `approval_pending` for
  `propose_evolution`. The proposed event is audit/global. **Don't** spawn two
  violet orbs.

- **Remote worker `session: 0` is a sentinel.** The real session lives on the
  peer. **Don't** key residency or cancel routing off it.

- **Vendored protocol is pristine.** `vendor/apexos-protocol` is a pin
  (`UPSTREAM.md`). **Don't** edit it to fix Limen. Bump the pin.

- **Never `#[tokio::main]` on the XR/desktop app.** Bevy (and Slint) own main.
  Build a runtime, spawn WS on it, don't steal the frame thread.

- **Bevy types stay in `limen-app`.** `crates/limen` is engine-agnostic (D5).
  Don't import `bevy` from the core lib.

- **Desktop poke is stderr JSON; live pending is also WS.** S4 sends
  `user_prompt` on Enter. A gold-orb click always prints `HumanAct::Approve`
  on stderr. It sends `user_approval` on the socket **only** when the orb's
  action/nonce came from `approval_pending` (`live`). The fake desktop pair
  (`action=1`, `nonce=2026082202`) must never go on the wire — agentd would
  ignore it, and it is not a capability.

- **Ribbon text is not a HUD.** Glyphs render to an offscreen `Camera3d`
  (`UiTargetCamera` + `RenderTarget::Image`, render layer 1) and live on a
  3D strip in the room. Don't parent `Text` to the window camera — that's
  chrome. Don't add a `Camera2d` unless the `2d` Bevy feature is on; it has
  no render graph in this crate.

- **No node is a still sky.** Unset `LIMEN_AGENTD` must not fake connected
  weather. Title `Limen · no node`, ambient down. A 401 is "login required"
  (`LIMEN_TOKEN` or `LIMEN_USER`+`LIMEN_PIN`), not a crash.

- **Only the orb is pickable.** Floor, fake head, and hand proxies are
  `Pickable::IGNORE`. Don't let them steal the poke. The camera needs
  `MeshPickingCamera` while `MeshPickingSettings.require_markers` is true.
- **Blender asset work: load the `blender-forge` skill first.**
  `~/.claude/skills/blender-forge/` owns the pipeline (socket driver,
  `bforge.py`, Blender 5.x slotted-action + NLA-export gotchas, the
  render-and-look loop). `art/blender/` here is the reference
  implementation; don't rediscover the pipeline from scratch. Never
  `read_homefile` through the MCP socket — it kills the addon server.

- **Runtime glTF lives under workspace `assets/`.** `limen-app` points
  `AssetPlugin.file_path` at that folder (via `CARGO_MANIFEST_DIR`). Gold
  class is `phenomena/orb/gold_v1/`. Don't copy glbs into `crates/`.

- **Bevy hides BLEND meshes behind specular transmission.** Inner wisps use
  `AlphaMode::Blend`; the shell's transmission pass runs first, so the fire
  vanishes. Desktop degrades the shell to tinted `AlphaMode::Blend` (same
  Quest note on gold_v1). Don't expect Cycles glass to survive unmodified.

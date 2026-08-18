# Draft vs ApexOS-RS — evaluation

Ground-truthed 2026-08-18 against `~/Projects/ApexOS-RS` (`origin/main` `aea82afb`,
protocol crate last touched `73a4233`). The product thesis (six phenomena, no
chrome, Limen stays a client) holds. The wire chapter in `LIMEN_DESIGN.md` §9
needed iteration. Adopted corrections live in `docs/design.md` and `docs/LIMEN.md`.

The repos are ground truth. Where this file and a later `apexos-protocol` disagree,
the crate wins.

## What the draft got right

- Sibling client of `ui-slint` and `web/`. Same daemon, same port, same token
  query-string. Limen must not grow its own agent loop.
- `ws://<node>:8787/ws?token=…`. REST takes `Authorization: Bearer` or `?token=`.
- Inbound intents are the hand-built JSON the gateway accepts (`ClientEvent`):
  `hello`, `user_prompt`, `user_approval`, `user_cancel`. Plus `set_persona`,
  which the draft omitted.
- Outbound conversation frames deserialize as `apexos-protocol::Event`. Log
  undecodable frames. Never crash.
- `approval_pending` is the consent-orb trigger. `agent_text` writes the ribbon.
  `agent_thinking` is weather. `user_cancel` is the stop path.
- `{vision:{path|b64}}` is the real image sentinel on tool output. Detect it.
- Human-always-wins latch is the adaptive-UI idea to port, not the window manager.
- Voice should not grow a second ASR. Headset records; node transcribes.

## Corrections (load-bearing)

### 1. `session_init` is not an `Event`

The gateway *synthesizes* `{"type":"session_init","session_id":N,"history":[…]}`
on connect / resume (`gateway/src/lib.rs` `make_session_init`). It is **not** a
variant of `apexos-protocol::Event`. `serde_json::from_str::<Event>` on that
frame fails. ui-slint handles it as raw JSON *before* typed dispatch
(`main.rs` ~10717). Limen must do the same.

The server speaks first. The client sends nothing to start. `{"type":"hello","new":true}`
is only for minting a fresh session on an already-live socket.

### 2. `user_approval` must echo `nonce`

```json
{"type":"user_approval","action":5,"granted":true,"nonce":881726453012}
```

`nonce` is minted on `approval_pending`. Zero / missing / mismatched nonce, or a
socket that is not the pending call's session, is **ignored and does not consume**
the pending entry. The draft's `{action, granted}` is a pre-nonce client and will
never grant on a current node.

### 3. `needs_approval` is not a signal

The agent sets `ToolCall.needs_approval = false` unconditionally. The supervisor
emits `approval_pending` when policy says Ask. Clients spawn orbs from
`approval_pending`, never from the flag on `tool_requested`.

### 4. Policy modes are `suggest` / `auto-edit` / `yolo`

Not `suggest / ask / yolo`. `ask` is a **per-tool `PolicyRule`** (`allow` /
`ask` / `workspace`) in `policy.toml`. Conflating them corrupts the file if a
client ever writes policy. Palm chrome displays `PolicyMode` only.

Orb class follows the **tool name** on `approval_pending.call.tool`, against the
shipped `config/policy.toml`:

| Orb | Tools (non-exhaustive, v1 table) |
|---|---|
| Gold | `write_file`, `create_dir`, `imaginarium_image_generate`, `generate_song`, most reversible workspace writes |
| Copper | `http_fetch`, `web_submit`, `web_click` |
| Violet | `run_command`, `delete_path`, `propose_evolution`, `rollback_evolution`, `apply_daemon_update`, `git_push` / `git_reset` / `git_checkout` / `git_merge`, GPIO writes, imaginarium *video* generate/edit/extend |

`evolution_proposed` is an **audit/global** event after the ask-tool is granted.
The violet orb is the `approval_pending` for `propose_evolution` (and kin), not
the later `evolution_proposed` frame.

### 5. `tool_result.call` is a bare `ActionId`

`tool_requested.call` is a `ToolCall` object. `tool_result.call` is a **number**.
The result does not carry the tool name. Correlate by `ActionId` from the
matching `tool_requested`.

There is **no `/api/media/{id}`** for generated images. `/api/media/*` is the USB
exo-workspace (eject / candidates / prep). Fetch workspace files with

`GET /api/workspace/download?path=<rel>&token=…`

List images: `GET /api/workspace/images`. Sonus tracks: `/api/sonus/files` and
`/api/sonus/stream`.

### 6. Client-side voice, not `/api/record`

A Quest is a remote client. Same split as the desktop UI / PWA (`docs/voice.md`):

- TTS: `POST /api/tts {text}` → WAV bytes. Spatialize on the headset.
- STT: record on-headset, `POST /api/transcribe` (raw body, ≤16 MB).
- Do **not** call `/api/record/start|stop` or `/api/speak` — those play/record
  on the *node's* ALSA (kiosk). They are silent or wrong from an HMD.

This matches Andre's §15 #2: generate on-node, spatialize on HMD.

### 7. Auth is the PWA 3e login, not a mesh pair

`GET /api/auth/profiles` (ungated) → `POST /api/auth/login {user_id, pin}` →
`{ok, token, agent_id, role, expires_in}`. Unclaimed node: `POST /api/auth/setup`
on loopback only. Token goes on WS as `?token=` and on REST as Bearer.
`GET /api/auth/me` revalidates (in-memory tokens die on agentd restart).

There is **no native ApexOS Android client** in the garden. The pairing direction
Andre pointed at is this PWA login plus LAN discovery, not mesh pairing codes
(those are node↔node). Discovery: `_apexos._tcp` / `GET /api/mesh/nodes`. Type
an IP in the Palm if mDNS is empty.

### 8. `user_cancel` emits no `turn_complete`

The router `cascade_cancel`s and goes quiet. Clear filaments / busy / pending
orbs locally.

### 9. `ui_*` is a tool family, not a protocol

`ui_open` / `ui_arrange` / `ui_theme` / `ui_reflex` ride `tool_requested` the way
`display_face` does — validate+echo in apexos-tools, applied by ui-slint. They
are window-manager verbs. v1 Limen ignores arrange/theme/open. It **does** honor
the latch idea (user-forgotten *kind* stays forgotten for the session) and may
later grow a spatial reflex table keyed on the same global triggers
(`sensor_alert`, `wake_triggered`, `mesh_message`, `mesh_node_status`,
`goal_state_changed`, `council_started`, `evolution_proposed`, `error`).

### 10. History rides `session_init`

A resume (`hello{resume_session}`) returns the full `Message[]` history. v1 may
collapse it into Wake afterimages rather than replaying every ribbon, but it
must not pretend the session is empty.

### 11. Outbound frames are already scoped

The gateway write task delivers this socket's conversation stream plus globals.
Do not re-filter on `session`. Globals include sensors, mesh, council, vast,
evolution, `goal_state_changed`, `worker_state_changed`, `task_batch_done`.

### 12. `display_face` is not a phenomenon

ui-slint consumes `tool_requested` for `display_face` with no tool card. Limen's
thesis forbids an avatar in v1. Drop the event. An optional ember is post-v1.

## Things the draft left open — now closed

| # | Draft Q | Decision |
|---|---|---|
| 1 | Scene API vs stage-space | Stage-space v1; spatial anchors v1.1 (Andre). |
| 2 | TTS on-node vs HMD | `POST /api/tts` → spatialize. |
| 3 | Pairing | mDNS embers + 3e login; Palm IP fallback. No Android-native ApexOS app to copy. |
| 4 | `ui_*` | Ignore window verbs. Honor latch. Spatial reflexes later if they earn a place. |
| 5 | Binary WS | JSON until a profile says otherwise. |

## Not a protocol bug — keep

The six-phenomenon vocabulary, rings, handedness-of-memory, ashamed Palm, first-run
beat, performance budget, builder order (orb before chrome), and "Limen is a
face, the daemon stays the mind" are adopted unchanged.

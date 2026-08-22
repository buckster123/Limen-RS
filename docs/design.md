# Limen-RS — the contract

> **Contract first** (house doctrine #1). This document is pinned **before** the code it
> describes. Code follows this doc; a PR that changes behaviour updates this doc in the same
> commit. When the two disagree, that is a bug in one of them — find out which, don't guess.

Product thesis and builder order: [`docs/LIMEN.md`](LIMEN.md). Errata that produced
this contract: [`draft/EVAL.md`](../draft/EVAL.md). Binding decisions: [`docs/CHARTER.md`](CHARTER.md).

## Scope

How Limen speaks to ApexOS-RS, and how those frames become phenomena. Covers the
wire, the mapping, the wake field, latch, and orb classification.

Does **not** cover Bevy/OpenXR packaging, art production, or Quest store listing.
Those wait for their slice.

## The wire

Sibling client of `ui-slint` and `web/`. Same daemon, same port, different face.

### Connect and auth

1. Discover: mDNS `_apexos._tcp` or `GET /api/mesh/nodes`. Palm IP fallback.
2. `GET /api/auth/profiles` (ungated) → `{users, default_user, setup_required, login_open}`.
3. `POST /api/auth/login {user_id, pin}` → `{ok, token, agent_id, role, expires_in}`.
   Unclaimed node: `POST /api/auth/setup` on loopback only.
4. `ws://HOST:8787/ws?token=<token>`. REST: `Authorization: Bearer` or `?token=`.
5. `GET /api/auth/me` revalidates. agentd restart wipes in-memory tokens → login again.

The **server speaks first** with a gateway greeting (not an `Event`):

```json
{"type":"session_init","session_id":42,"history":[]}
```

### Inbound (`ClientEvent` — client omits `session`)

| `type` | Fields | Effect |
|---|---|---|
| `hello` | `new?`, `resume_session?`, `agent_id?`, `persona?` | mint / resume; server replies `session_init` |
| `set_persona` | `persona` | gateway-consumed, never re-emitted |
| `user_prompt` | `text`, `images?` | start/continue a turn |
| `user_approval` | `action` (bare `ToolCall.id`), `granted`, **`nonce`** | resolve pending; wrong nonce is ignored |
| `user_cancel` | — | abort. **No** `turn_complete` follows |

A frame that is not a `ClientEvent` is silently dropped. Wrong field names = no error.

### Outbound (daemon → Limen)

Parse `session_init` / Python-compat `hello{session_id}` as raw JSON. Everything
else is `serde_json::from_str::<apexos_protocol::Event>`. Log failures. Unknown
future variants with extra fields still deserialize (no `deny_unknown_fields`).

Ids (`session`, `action`, `call` on `tool_result`) are **bare numbers**.

`needs_approval` on `tool_requested` is always `false`. Orbs come from
`approval_pending` only.

`tool_result.call` is a bare `ActionId`. Remember `call.id → call.tool` from
`tool_requested` / `approval_pending`.

The gateway already scopes frames to this socket + globals. Do not re-filter.

### Event → phenomenon

| Frame | Phenomenon |
|---|---|
| `session_init` | Weather settles. Non-empty `history` → Wake afterimages, not a rebuilt transcript. |
| `agent_thinking` | Weather shimmer |
| `agent_text` | Ribbon writes. This is the busy signal (`turn_started` does not exist). |
| `turn_complete` | Weather settles, ribbon finishes. Optional `POST /api/tts`. |
| `tool_requested` | Filament. Record tool name. |
| `approval_pending` | Consent orb. Class from `call.tool`. Keep `nonce`. |
| `tool_result` | Filament beads or cracks. Classify via remembered tool + `output.content`. |
| `error` | One violet weather pulse |
| `sensor_alert` | Peripheral bloom. Latch if forgotten. |
| `worker_state_changed` | Extra filament. `session: 0` is a remote sentinel — do not key residency off it. |
| `wake_triggered` | Attention bloom; listen |
| `evolution_proposed` | Audit only. The orb already fired on the ask-tool's `approval_pending`. |
| `display_face` / `ui_*` `tool_requested` | Ignore in v1. |

### Media and voice

| Need | Endpoint |
|---|---|
| Workspace file | `GET /api/workspace/download?path=&token=` |
| Image list | `GET /api/workspace/images` |
| Sonus stream | `/api/sonus/stream` |
| TTS (WAV bytes) | `POST /api/tts {text}` |
| STT | `POST /api/transcribe` (raw body) |

`/api/media/*` is USB exo-workspace, **not** artwork. `/api/speak` and
`/api/record/*` are kiosk-side ALSA. Do not call them from the headset.

Image sentinel on tool output: `{vision:{path}}` or `{vision:{b64}}`.

## Types

`crates/limen` is the source of truth for Limen-side types. Serialized forms that
cross the WS are `apexos-protocol` types. Do not duplicate `Event`.

| Type | Role |
|---|---|
| `InboundFrame` | `SessionInit` / `Event` / `Undecodable` |
| `HumanAct` | outbound intent → `ClientEvent` JSON |
| `PhenomenonIntent` | what the scene should do |
| `OrbClass` | Gold / Copper / Violet |
| `Field` | 5 unpinned, 12 wake, pins, latches |
| `BeadKind` | Image / Audio / Text / Dissolve |

### Orb class (from `approval_pending.call.tool`)

| Class | Tools |
|---|---|
| Violet | `run_command`, `delete_path`, `propose_evolution`, `rollback_evolution`, `apply_daemon_update`, `git_push`/`git_reset`/`git_checkout`/`git_merge`, GPIO writes, imaginarium video generate/edit/extend |
| Copper | `http_fetch`, `web_submit`, `web_click` |
| Gold | everything else that asks (writes, image gen, song gen, …) |

Policy **modes** on the Palm: `suggest` / `auto-edit` / `yolo`. Not `ask`.
`ask` is a per-tool `PolicyRule`.

## Lifecycle

```
discover → login → WS connect
       → session_init (weather)
       → (optional hello{new|resume})
       → user_prompt / speech
       → thinking / text / filaments / orbs
       → turn_complete  OR  user_cancel (no complete)
```

A pending orb that is never answered is not auto-denied. It drifts, then retreats.
A grant with a stale nonce is a no-op.

Reconnect: exponential backoff (ui-slint pattern, 2s→30s). Wait for a new
`session_init`. Resume with `hello{resume_session}` if we still have the id.

## Environment

| Var | Default | Purpose |
|-----|---------|---------|
| `LIMEN_AGENTD` | unset | `http://host:8787` — desktop debug / override |
| `LIMEN_TOKEN` | unset | session token if 3e login is skipped (dev only, never committed) |
| `LIMEN_USER` / `LIMEN_PIN` | unset | 3e login when `LIMEN_TOKEN` is absent |
| `LIMEN_WS` | derived | `ws://host:8787/ws` override |
| `LIMEN_PROMPT` | unset | desktop: send this `user_prompt` after `session_init`; Enter uses it too |
| `LIMEN_ORB_CLASS` | gold | desktop look-dev: `gold` / `copper` / `violet` shell tint |
| `RUST_LOG` | `limen=info` | tracing |

Tokens live in the headset keystore / desktop env, never in the repo.

## Desktop debug (S2)

`cargo run -p limen-app` opens a Bevy 0.19 window: fake head, two hand
proxies, and Fable's **gold_v1 caustic-glass** orb (`idle` loops; hover /
grant clips). Click (or Space) prints
`HumanAct::Approve { action, nonce, granted: true }` JSON on stderr — the
same payload S5 will send as `ClientEvent::UserApproval`. gold_v2 is the
desktop fake-head stand-in. No Palm, no OpenXR. `crates/limen` stays
Bevy-free.

`LIMEN_SHOT=<path>` writes a PNG after ~90 frames and exits. F12 shots to
`screenshots/`.

## WS ingest (S3)

Tokio runtime on a **side thread**. Bevy owns main. `parse_frame` is the only
WS text entry. Unset `LIMEN_AGENTD` is an honest "no node" (weather stills,
title `Limen · no node`) — never a fake connected sky. A live greeting
settles weather and titles `Limen · session N`. `agent_thinking` shimmers;
`error` is one violet pulse. Poke JSON is on stderr; live grant is S5.

## Ribbon (S4)

`agent_text` deltas write a **world-space strip** of light slightly off-gaze
— UI glyphs rendered to an offscreen `Camera3d` texture, that texture on a
3D silk quad. Not a HUD panel, not markdown chrome. Long copy wraps on the
strip; display caps at 720 chars (oldest falls off) until the helix fold.
`turn_complete` finishes the write-head pulse.

Desktop: **Enter** sends `user_prompt` (canned, or `LIMEN_PROMPT`) once a
session exists. **R** replays a local sentence without claiming a node.
`LIMEN_SHOT` with no node seeds the same sentence so the PNG shows a strip.

## Approval (S5)

`approval_pending` binds `action` + `nonce` + `OrbClass` onto the consent orb.
A poke (click / Space) or deny (right-click / D) prints `user_approval` on
stderr **and**, when the pending is live, sends that JSON on the WS. The
desktop fake nonce (`2026082202`) never goes on the wire. Gold / copper /
violet are a shell tint on gold_v1 until the class glbs land. **V** cycles
class as look-dev and does not fake a pending.

## Invariants

1. `session_init` is not `Event`. Parse it first.
2. `user_approval` always carries the `nonce` from the matching orb.
3. `needs_approval` is not a signal.
4. `tool_result.call` is a number; tool name comes from our map.
5. `user_cancel` clears local busy; no `turn_complete` will arrive.
6. Unpinned Near+Mid ≤ 5. Orbs count and win. Pins do not count. Wake ≤ 12.
7. Forgotten kind → latched until `hello{new:true}`.
8. Palm exists only while summoned. Agent content does not originate there.
9. No chrome in the main mode. No reticle. No avatar in v1.
10. Vendored protocol is pristine. Drift is a pin bump, not a local edit.

## Honest degrades

| Failure | Behaviour |
|---|---|
| No token / 401 | Palm login. No fake connected weather. |
| WS down | Weather stills. Honest "node gone" tone once. Reconnect loop. |
| Undecodable frame | Log to stderr / Palm debug. Scene unchanged. |
| Image fetch fail | Filament cracks. No empty plate. |
| TTS/STT fail | Ribbon still writes. Voice is optional. Real error string in debug. |
| Scene mesh missing | Spherical shell in front of the head (v1). |

## Open questions

None blocking v1. See CHARTER.

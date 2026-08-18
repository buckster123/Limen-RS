# Limen-RS — charter

> **The decisions log below is BINDING.** Amend it with a dated entry; never silently.
> Where this document and the code disagree, one of them is a bug — say which.
> Where a later doc and D1–Dn disagree, **D1–Dn win**.

## What this is

The threshold face of ApexOS. A passthrough-first Quest 3 client that turns
`apexos-protocol` events into phenomena in the room you actually live in — weather,
ribbons, plates, tones, consent orbs, filaments. Hands and voice are the language.
Classical chrome is an emergency instrument summoned from an open palm.

## What it is not

- Not a floating chat panel, Iron Man HUD, 3D bubble field, or avatar companion.
- Not a daemon, agent loop, policy engine, or second protocol.
- Not Slint-inside-the-headset. The kiosk UI is a sibling face.
- Not a locomotion experience. The room is the app.
- Not Unity. Escape hatch is Godot 4.7 + Rust GDExtension, not a C# rewrite.

## Decisions

- **D1 — Client only.** Limen never becomes the mind. ApexOS-RS `agentd` stays
  the daemon. A PR that adds an agent loop, a private event enum, or a forked
  wire is out of charter. (2026-08-18)
- **D2 — Six phenomena in v1.** Weather, ribbon, plate, tone, orb, filament.
  Plus Wake (demoted afterimages) and Palm (ashamed chrome). Do not invent a
  seventh type. Map unknown events to these or ignore them. (2026-08-18)
- **D3 — Typed wire, special greeting.** Deserialize outbound frames as
  vendored `apexos-protocol::Event`. `session_init` is a gateway greeting, not
  an `Event`. Inbound is `ClientEvent` JSON; `user_approval` must echo `nonce`.
  Log undecodable frames. Never crash. (2026-08-18)
- **D4 — Rust + Bevy + OpenXR.** `aarch64-linux-android`, NativeActivity, Vulkan.
  Desktop debug binary with a fake rig is mandatory and comes first. Escape
  hatch: Godot 4.7 + Rust GDExtension for the engine-agnostic crates. (2026-08-18)
- **D5 — Engine-agnostic core.** `crates/limen` holds mapping, wake, latch,
  gesture vocabulary. No Bevy types, no Android types. A later Godot face
  consumes the same lib. (2026-08-18)
- **D6 — Desktop before headset.** Builder order: gold orb you can poke → WS
  weather → ribbon → approval round-trip → plate → tone → wake cap → Palm last.
  Chrome-first is a charter violation. (2026-08-18)
- **D7 — Client-side voice.** `POST /api/tts` and `POST /api/transcribe`. Never
  `/api/speak` or `/api/record/*` from the HMD. (2026-08-18)
- **D8 — Pairing is 3e login + mDNS.** `GET /api/auth/profiles` →
  `POST /api/auth/login`. Discover `_apexos._tcp` / `GET /api/mesh/nodes`. Palm
  IP is the fallback. Mesh pair-codes are node↔node, not human↔node. (2026-08-18)
- **D9 — Stage-space v1.** Spatial anchors and scene-mesh sit-on-furniture are
  v1.1. (2026-08-18)
- **D10 — Latch, not window verbs.** Ignore `ui_open` / `ui_arrange` / `ui_theme`.
  Honor the human-always-wins latch: a forgotten kind stays forgotten until
  `hello{new:true}`. (2026-08-18)
- **D11 — JSON until a profile says otherwise.** No binary WS in v1. (2026-08-18)
- **D12 — Protocol is vendored at a pin.** `vendor/apexos-protocol` tracks
  ApexOS-RS. Bump in its own commit with `UPSTREAM.md`. Never edit the vendor
  tree to paper over a Limen bug. (2026-08-18)
- **D13 — MIT.** Matches the garden default. (2026-08-18)
- **D14 — Cerebro agent `FORGE`.** Same as the other tool-side `*-RS` repos. (2026-08-18)

## Phases

| Phase | Scope | Done when |
|-------|-------|-----------|
| P0 | Bootstrap: house files, vendored protocol, `limen` crate | `cargo test --workspace` green; `grep -rn '«'` empty |
| P1 | Core: frame parse, Event→intent, wake/latch, orb class | unit tests cover the EVAL corrections |
| P2 | Desktop debug: window + fake hands + gold orb poke | a window opens; poke grants a fake approval |
| P3 | WS client: 3e login + `session_init` + weather | live against a local agentd |
| P4 | Ribbon from `agent_text` | streamed text is a thing in the room |
| P5 | Approval round-trip with nonce | gold/violet orbs grant/deny on a live node |
| P6 | Plate + tone | image fetch + spatial audio from real tool results |
| P7 | Wake + 5-cap + latch | overflow and forget behave as specified |
| P8 | Palm chrome last | settings / log / keyboard exist only while summoned |
| P9 | Quest 3 passthrough field | 72 Hz, hands, one LAN node |

## Deliberately out of v1

**Permanently out**

- Cursors, window decorations, hamburger menus, unread badges, docks
- Agent-as-Clippy / required avatar
- Artificial locomotion, snap-turn, a home-world
- Slint-in-XR

**Out of v1, honestly deferred**

- Spatial anchors / scene mesh — v1.1
- Quote-tear, condensation-trail edit, chop-to-cancel — v1.1
- Colony weathers, MCP/Hermes adapters, Apex face ember — later
- Binary WS — only if JSON is the measured bottleneck

## Open questions

None that block v1. Closed in `draft/EVAL.md`.

---

## Amendments

- **2026-08-18** — charter adopted after evaluating `draft/LIMEN_DESIGN.md` against ApexOS-RS.

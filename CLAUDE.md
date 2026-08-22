# Limen-RS — Agent & Developer Guide

> The threshold face of ApexOS — phenomena in the room, not a chat panel.
> Cargo workspace: core lib now, Bevy/OpenXR app next. Client of agentd, never a daemon.
> Consumers: a Quest 3 (v1), a desktop debug rig (mandatory), later any OpenXR headset.

Bootstrapped 2026-08-18. House conventions come from `~/Projects/Launchpad-RS/`
— load a doc from there when you need the detail behind a rule below.

**Read `docs/CHARTER.md` before any non-trivial change — its decisions log (D1–Dn) is
binding.** Amend it with a dated entry when a decision changes, never silently. Where the
charter and this file disagree, the charter wins.

Siblings: `../ApexOS-RS` (the daemon — **do not modify from this repo**),
`../Launchpad-RS` (bootstrap). Protocol is vendored at `vendor/apexos-protocol`
(pin in `UPSTREAM.md`).

---

## What this is

A passthrough-first Quest 3 client that maps `apexos-protocol` events onto six
phenomena: weather, ribbon, plate, tone, consent orb, filament. Hands and voice
are the language. Chrome is ashamed and summoned from an open palm.

```
crates/
  limen/                 # core lib — mapping, wake, latch, orb class. No I/O.
vendor/apexos-protocol   # pinned wire types. Pristine. Bump, don't edit.
docs/design.md           # THE contract
docs/LIMEN.md            # product brief (adopted draft)
docs/CHARTER.md          # binding D1–Dn
BACKLOG.md               # S0–S9
draft/                   # incoming brief + EVAL + concept art
```

Later crates (`limen-app`, gesture/audio faces) stay thin over `limen`.

---

## Locked decisions

The load-bearing summary; **`docs/CHARTER.md` D1–Dn is the binding long form.**
**Locked means locked — do not re-litigate these mid-session; amend deliberately, with a date.**

- **Language**: Rust — one Cargo workspace, every binary in it
- **Client only**: no agent loop, no forked `Event` enum
- **Six phenomena** in v1. No seventh type. No avatar. No HUD.
- **Typed wire**: vendored `apexos-protocol`. `session_init` is a greeting, not an `Event`
- **Inbound**: `ClientEvent` JSON; `user_approval` always echoes `nonce`
- **Engine**: Bevy + OpenXR; desktop fake-rig first; Godot+GDExtension is the escape hatch
- **Voice**: `POST /api/tts` + `POST /api/transcribe`. Never `/api/speak` or `/api/record/*`
- **Pairing**: 3e login + `_apexos._tcp`. Not mesh pair-codes
- **CI from commit 0**: fmt `--check` + clippy `-D warnings` + test + build
- **rustfmt-clean baseline from commit 0**
- **Nano-first does not apply to the HMD path** — Quest 3 is the v1 target. Desktop
  debug must still run on this laptop without a headset
- **Cerebro agent**: `FORGE`
- **Licence**: MIT

---

## The playbook (the house method — read once, then live it)

Full rationale: `~/Projects/Launchpad-RS/docs/house-doctrine.md`. The nine, condensed:

1. **Contract first.** Pin the wire/API/format in `docs/design.md` before code. Code follows
   docs; a PR updates both. **Docs travel with code.**
2. **Slices, not marathons.** One branch = one reviewable slice off freshly-fetched
   `origin/main`. Never open a PR whose base is another branch.
3. **Honesty invariants.** Never a fake success. Degrades are *stated* ("no key configured"
   beats a timeout). Failures carry the real reason. Check the response body, not just the
   HTTP status. Never silently clamp what you can honestly reject.
4. **Pure-fn test discipline.** Pure functions (parsers, builders, state mappers, ranking,
   formatting) are the unit-test surface; handlers are thin I/O glue. Upstream parsers get a
   fixture test built from real captured JSON. Effectful e2e tests skip *loudly*.
5. **Field truth beats green CI.** A slice is done when it runs on a live node — screenshots,
   real jobs, real output — not when tests pass. The ledger row gets its ✅ only then.
6. **Secrets hygiene.** Never print a key or token (lengths and heads only). Never write one
   into a repo, a transcript, a doc, or a non-0600 file. **No credentials in CLAUDE.md** —
   these files get committed, and repos go public.
7. **Cerebro is the thread.** `session_recall` at start, `session_save` at milestones and end.
8. **Spend is gated.** Paid operations (API credits, GPU rental, image/music generation) never
   auto-fire from a default flow. Live-fire runs are explicit, counted, and André's call.
9. **Cost the failure, not the happy path.** A paid job that outlives its poll window is
   *pending*, not failed — leave it recoverable (resumable ids), never orphan spend.

---

## Git discipline

- **Never commit to `main`.** Feature branch off freshly-fetched
  `origin/main`: `feat/…`, `fix/…`, `chore/…`, `docs/…`. One branch = one slice.
- **Ship via PR** (`gh pr create`). **Do NOT merge it yourself** — André reviews and merges,
  or explicitly tells you to. (Pre-publication bootstrap commits are the sanctioned exception.)
- **Commit format:** imperative, lowercase. End with the `Co-Authored-By` trailer.
- **Never amend a pushed commit. Never force-push.**
- **Push after every commit.** Local git is the floor of resilience: if Cerebro is
  unavailable, the repo + its docs must be enough to reconstruct full project context.

---

## Cerebro session protocol (mandatory)

All Cerebro MCP calls use agent FORGE (`agent_id="FORGE"`) — memories stay isolated per project.
Full tool menu + grading discipline: `~/Projects/Launchpad-RS/docs/cerebro-protocol.md`.

**Session START** — before touching any code:
```
session_recall(query="Limen-RS build status step progress", agent_id="FORGE")
```

**Session END** (and at milestones on long sessions):
```
session_save(session_summary="what was built, what broke, what was learned",
             key_discoveries=[...], unfinished_business=[...],
             agent_id="FORGE", priority="HIGH")
```

**The vaults:** CLAUDE.md = lean core + pointers · `docs/gotchas.md` = invariants ·
`docs/*.md` = per-topic detail · Cerebro = session memory, survives compaction · git = code truth.

---

## Dev commands

```bash
cargo test --workspace
cargo fmt --all && cargo clippy --workspace -- -D warnings
cargo build --release --workspace
cargo run -p limen-app          # desktop debug — gold orb poke
LIMEN_AGENTD=http://127.0.0.1:8787 cargo run -p limen-app   # S3 WS + weather
# protocol pin gates (after a vendor bump)
cargo test -p apexos-protocol
cargo test -p apexos-protocol --no-default-features --features alloc
```

No headset required until S9. S2 is a desktop window. Live agentd for S3+:

```
AGENTD_WORKSPACE=/tmp/limen-ws AGENTD_LOG=/tmp/limen-log AGENTD_UI=/tmp \
  AGENTD_BIND=127.0.0.1:8799 ../ApexOS-RS/target/debug/agentd
```

---

## Gotchas

Project invariants live in **`docs/gotchas.md`** — grep it for your subsystem **before**
modifying it. Two that bite every project in this garden:

- **MCP stdout is sacred.** All `tracing`/log output goes to **stderr**. (No MCP face yet;
  keep the habit when one appears.)
- **Read the pinned crate's docs for the exact version** — not memory of an older API.

---

## Docs

Load only the relevant doc when entering a subsystem — do not load all of them.

| File | Load when working on |
|------|----------------------|
| `docs/CHARTER.md` | **Binding decisions D1–Dn, phases, scope fence** |
| `docs/design.md` | **The contract** — wire, mapping, invariants |
| `docs/LIMEN.md` | Product thesis, rings, gestures, builder order |
| `docs/gotchas.md` | **Any subsystem change — grep it first** |
| `docs/assets.md` | Blender / glTF generation brief — look bible, variants, budgets |
| `BACKLOG.md` | Slice ledger |
| `draft/EVAL.md` | Why the draft's wire chapter was rewritten |
| `vendor/apexos-protocol/UPSTREAM.md` | Protocol pin |

---

## Meta — when to update this file

- A locked decision changes → **`docs/CHARTER.md` first** (dated amendment), then the summary here
- A gotcha is discovered → **`docs/gotchas.md`**, not here
- A slice completes → tick it in `BACKLOG.md`
- A doc file is created → add a row to `## Docs`
- **Keep this file under ~250 lines / ~20 KB.** Fat goes to `docs/`; this file points.

### What never goes in CLAUDE.md or docs/*.md

- Task progress, session logs, completed-work summaries → Cerebro (`session_save`)
- Git SHAs, version pins → stale in days, belong in git history / `UPSTREAM.md`
- Commentary on what you just did → belongs in commit messages
- **Credentials of any kind** → env files (0600), never a tracked file

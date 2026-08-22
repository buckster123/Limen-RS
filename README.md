<div align="center">

<img src="assets/banner.jpg" alt="Limen-RS" width="100%">

<h1>Limen-RS</h1>

<p><strong>The threshold face of ApexOS.</strong><br>
A passthrough-first Quest 3 client: the agent is weather in the room,
plus objects that arrive. Hands receive, keep, refuse, forget.</p>

<p>
<img alt="license" src="https://img.shields.io/badge/license-MIT-blue">
<img alt="rust" src="https://img.shields.io/badge/rust-2021-orange?logo=rust&logoColor=white">
<img alt="ci" src="https://img.shields.io/github/actions/workflow/status/buckster123/Limen-RS/ci.yml?label=ci">
<img alt="status" src="https://img.shields.io/badge/status-v0.1%20%C2%B7%20bootstrap-brightgreen">
</p>

</div>

---

> [!NOTE]
> Limen is a **client**. ApexOS-RS `agentd` stays the mind. This repo must not
> grow an agent loop or a private wire format.

## What it is

`Limen` (Latin): a threshold. Not a dashboard. Not a chatbot. A mixed-reality
face that turns `apexos-protocol` events into six phenomena — weather, thought
ribbon, image plate, audio tone, consent orb, work filament — in peripersonal
space. Closing is the wrong verb. The right verb is forgetting.

v1 target: Meta Quest 3 passthrough, Rust + Bevy + OpenXR, one LAN node.
Today: the contract, a tested core lib, and a desktop debug window with a
gold orb you can poke.

## Install

```sh
git clone https://github.com/buckster123/Limen-RS
cd Limen-RS
cargo test --workspace
```

## Use

```sh
cargo test -p limen
cargo run -p limen-app
```

Hover the gold orb (caustic-glass v1), then click — or press Space.
`HumanAct::Approve` JSON (with `nonce`) prints on stderr.

Against a live agentd:

```sh
LIMEN_AGENTD=http://127.0.0.1:8787 cargo run -p limen-app
# or LIMEN_TOKEN=… / LIMEN_USER + LIMEN_PIN
```

Title `Limen · session N` after `session_init`. Unset `LIMEN_AGENTD` is an
honest still sky (`Limen · no node`).
No headset required. The Quest binary is S9.

## How it works

Same daemon as `ui-slint` and the PWA. Same `ws://host:8787/ws?token=…`.
Different face. The mapping, wake field, and orb classes live in `crates/limen`
and are covered by fixture tests against the real protocol JSON.

See [`docs/design.md`](docs/design.md) for the wire contract and
[`docs/LIMEN.md`](docs/LIMEN.md) for the product brief.

## Docs

| File | What's in it |
|------|----------------------|
| [`docs/design.md`](docs/design.md) | The contract — wire format, mapping, invariants |
| [`docs/LIMEN.md`](docs/LIMEN.md) | Product spec — rings, gestures, builder order |
| [`docs/CHARTER.md`](docs/CHARTER.md) | Binding decisions |
| [`docs/assets.md`](docs/assets.md) | Blender / glTF generation brief |
| [`BACKLOG.md`](BACKLOG.md) | Slice ledger |
| [`draft/EVAL.md`](draft/EVAL.md) | Draft vs ApexOS-RS |

## License

MIT — see [LICENSE](LICENSE).

<sub>Banner generated with <a href="https://github.com/buckster123/Imaginarium-RS">Imaginarium-RS</a> (job 01M0AQZM6KW8EMPJ6CCG5HPMSE). Alt candidate 01M0AQZM6KBJD451KS3TJ6N0B5.</sub>

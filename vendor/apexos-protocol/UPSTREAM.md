# apexos-protocol — vendored pin

Pristine copy of `ApexOS-RS/apexos-protocol` so Limen can deserialize the same
`Event` enum agentd serializes, without cloning the whole sibling repo in CI.

| | |
|---|---|
| Upstream | `https://github.com/buckster123/ApexOS-RS` |
| Path | `apexos-protocol/` |
| Pin | `aea82afb2eda0e1676bf72015c6242d1032e9d25` (`origin/main` 2026-08-18) |
| Protocol lib last touch | `73a4233fdcd4e4382222e9081b3789de60d5f3ac` |
| Local patches | none |

Bump by replacing this directory with a fresh copy and updating the pin in the
same commit. Never edit `src/` in place to "fix" a Limen bug — that is protocol
drift. If the crate needs a change, it goes upstream first.

Run both gates after a bump:

```
cargo test -p apexos-protocol
cargo test -p apexos-protocol --no-default-features --features alloc
```

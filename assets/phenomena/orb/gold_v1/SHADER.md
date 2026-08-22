# WGSL leftovers — gold_v1

The glb carries the resting look. Two effects stay runtime (docs/assets.md §7):

| Effect | Where | Params to expose |
|--------|-------|------------------|
| Inspect caustic crawl | shell surface, UV scroll of an emissive mask | `tool_name_mask` (texture), `crawl_speed`, `crawl_strength` |
| Grant flash | all emissive materials | `emissive_boost` (spike ~3× over 0.35 s, synced to the `grant` clip) |

glTF cannot animate emissive strength; the `grant` clip only carries the
scale strike. Drive the boost from the same trigger in `limen-app`.

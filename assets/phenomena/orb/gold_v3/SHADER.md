# WGSL leftovers — gold_v3

- **Fake SSS**: the glb ships a faint uniform emissive standing in for
  subsurface glow. A future custom material could do view-dependent wrap
  lighting; params: `sss_color`, `sss_wrap`, `sss_strength`. Not required
  for the S2/S5 read — the fake survives at arm's length.
- **Inspect crawl / grant flash**: same params as gold_v1 `SHADER.md`.

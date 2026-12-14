# GF-9: karst and carve on for new worlds (Ruling IU items 1 and 2, 2026-12-05)

`geology_karst` and `geology_carve` are on in `params::defaults()` with `geology_processes` off; off in
`WorldParams::defaults` and for a save without the key; hidden (`params::NOT_OFFERED`). Readings and verdicts are in
`GEOLOGY_FIRST_SCOPE.md` §7 "GF-9 after Ruling IU"; this folder holds their inputs.

## Files

| Path | What it is |
|---|---|
| `logs/attribution_both_off.txt` | the 12 ignored tests of `fh_r2_baseline` and `g1_baseline` and the knowledge fixture provenance test on `565b83b4` (both switches off): all held on the old pins |
| `logs/pins_rerun_on.txt` | the same tests on the re-recorded pins with both on |
| `logs/gf9_karst_carve_harness.txt` | `tests/render_it/gf9_karst_carve.rs`: B8, lake and river-path readings on two app worlds, arms app / karst / carve / off, and the frame centres |
| `logs/gf2_arms_today_800km.txt` | `gf0_geology_harness.rs` `gf2_arms` with `GF0_TODAY=1 GF0_EXTENTS=800`: B1-B4, B8, B10 and the new B1′/B2′ lines on the five seeds |
| `frames/pair_<world>_<switch>_<zoom>.jpg` | off (left) and on (right), x1, x4 and x16 of fit about the 64-cell block the switch alone changed most, through the shipped tile path (Quality, Satellite). No carve pair at 40 075 km: the carve changed no cell there. A frame centred near the grid edge shows the edge row stretched past it (the harness clamps; the shell does not draw there) |

## Re-run

```
cargo test --release -p cartalith-godot --lib -- --ignored fh_r2_baseline g1_baseline
cargo test --release -p cartalith-godot --lib committed_fixture_worlds_equal
GF9_OUT=<dir> cargo test --release -p cartalith-godot --test render_it gf9_karst_carve:: -- --ignored --nocapture
GF0_TODAY=1 GF0_EXTENTS=800 cargo test --release -p cartalith-godot --test params_it gf0_geology_harness::gf2_arms -- --ignored --exact --nocapture
```

The pairs were stitched from the harness PNGs with PIL (off left, on right, 10 px gap).

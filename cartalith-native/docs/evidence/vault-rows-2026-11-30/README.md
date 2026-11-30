# TL-5: the arm64 town, found off-device (2026-11-30)

Ruling GZ's device leg (`OUTSTANDING_WORK.md`, "Ruling GZ's device leg (TL-5)"): a seed 483920 world frozen on x86-64
and reopened on the OnePlus 6T (arm64) drew one of 34 towns differently ("Dagrhurnridge", index 13) while its recipe
and `site_hash` agreed. Narrowed 2026-11-28 (`../vault-rows-2026-11-28/tl5_*.txt`): no std-`libm` site inside
`cartalith-urban` or `urban_adapter` explains it.

## What was measured here

All runs: this tree's debug `cartalith_godot.dll` (x86-64 Windows), `_tl5x.gd` (a temporary probe, copied here as
`tl5x_probe.gd`:
`generate_sized(483920, 800, 384, 288)`, `town_freeze` every settlement, `project_save`, then in a new process
`project_open` and `towns_check_all`), scratch APPDATA and config. The world at this tree has 36 towns, not the
23 November file's 34 (generation changed since); index 13 is again named Dagrhurnridge, but it need not be the 23 November town.
The experiment code (an env-gated nudge of the context, `TL5_NOISE` bit mask, `TL5_K` ulps) was temporary and is
not in the tree.

1. **`tl5_context_1ulp_sweep.txt`**: the world frozen unperturbed; each re-lay moves one group of the town contexts'
   reals by one ulp (`K=1` up, `K=-1` down), after the context is built. Bits: 1 terrain grid, 2 route ends, 4 primary
   (road) paths, 8 river path, 16 river width, 32 drawn strokes, 64 bank origin, 128 sea share / river order / sea and
   lake share, 256 settings (population, age, harbour scale, ore bearing), 512 the water distance transform.
   Result: one ulp on the road paths re-lays 8 to 9 of 36 towns as "changed", on the river path 17 to 18, on the river
   width 9 to 10, on the water shares 9 (down) or none (up), on the terrain 2 (down) or none (up). Every one of those
   inputs is in `site_hash` at 0.1 m or 1e-6, so the digest agrees while the town differs: the 6T's signature. The
   generator turns a one-ulp input difference into a different town.
2. **`tl5_snap_verify.txt`**: the fix, `urban_snap_inputs` (`town_freeze::snap_world_inputs`): the world frozen with
   the switch on (the app's default) and with it off, then re-laid with the nudge applied before the snap.
   Result: with the switch on every nudge (road paths, river path, river width; up and down) leaves 36 of 36 towns
   unchanged; with it off the same nudges give 26, 17 and 4 unchanged up (25, 19, 4 down), reproducing item 1.

## The cause, as far as off-device can go

The per-machine inputs are what each machine recomputes when it opens a save: the map's drawn river network (render
points and widths, `WorldGen::river_draws`, then `urban_bridge::drawn_river_runs`), the bank origin
(`bank_site`, std `hypot`/`cos`/`sin`), and everything read round that origin. Stored rasters are bit-identical
(`substrate.rs`: nothing is recomputed from the terrain). Which single `libm` call rounds differently on bionic is not
pinned: no arm64 emulator is available on this machine (WSL has no distribution installed, the Docker daemon is not
running, no qemu), and the app's own detail line (`town_freeze::diff::summary`, row key `detail`) on the 6T for the
23 November file is the measurement that would show where.

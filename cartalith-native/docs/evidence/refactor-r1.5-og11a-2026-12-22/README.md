# OG-11a: lakes left out of four readers, and the height precondition

Refactor block D, Ruling LC items 13 and 18. Branch `r1.5-og11a-lakes` on `0cdc6bbf3`. **Not merged: it waits for the owner's
look at the three sheets (OG-10, NQ-4).** No switch: forced lakes and the band are outside the JS goldens (D-2).

## What changed

| Item | Before | After | Worlds that move |
|---|---|---|---|
| L-05 `AtlasFields::build` | the exported atlas held the land under a lake the user had forced | it holds lake there | only worlds with a forced lake: on the probe's world 102 forced cells in the biome channel and 282 cells of settlement suitability; the other channels did not move |
| L-06 `loaded_water_mask` | in a project opened without a civilisation layer, land-only paint landed on forced lakes | it takes the water the map draws (`drawn_water_bodies`) | such projects only; paint already saved there stays |
| L-07 `grid_biome_boundary_dist` | a maar lake the map keeps had no biome edge band | the band follows it; both callers and all five call sites that have a volcano table pass it | only with Biome blend above 0 (its default is 0) and a maar lake that the floor or the balance would drop: 1 of 6 worlds tried |
| H-02 `build_water_bodies` | nothing said that heights must be numbers | the doc states it and debug builds assert it (NaN and infinity) | none |
| Item 5, `apply_force_lake` | without a civilisation layer, forcing a lake did not refresh the paint gate | it does | as L-06 |
| Item 5, `colour_paint_marks_on_water` | without a civilisation layer only ground below sea level counted as water | the water the map draws counts | that notice's number |

## H-02 and the damaged-save repair (NQ-5)

- **Release build** (the APK recipe and the desktop export): nothing is checked. It ends without a panic and a NaN cell is land, as before
  (`build_water_bodies_reads_a_nan_height_as_land_in_release`, run in release).
- **Debug build** (the DLL the editor loads, the `android-dev` library): a save with a NaN height would now panic in the first
  function that asks for the water, and that action is cut off. By reading; not run on a damaged save.
- **So the H-02 commit must not merge before NQ-5's wiring** (`refactor-r1.5-nq5-2026-12-22/README.md` section 5 on branch
  `r1.5-nq5-io`: `load_save` and `project_open` call `read_project_repaired`). That repairs the heights when they are read, before
  anything classifies water, so the assert then never meets a damaged save. It is a commit of its own; the others do not need it.

## Other readers of the water, checked

Searched: every caller of `build_water_bodies`, `water_bodies_floored*`, `water_bodies_at`, `RouteInputs::build`, `compute_civilisation`,
`PaintEditor::new`, `set_water_mask`, and the readers of `civ.water_bodies` that have a fallback. Right already: the screen, the sculpt preview,
the export session, the LOD tiles, routing, town water, recompute. **Left alone, for a decision or another step:**

1. `center_landmasses` turns the world but not the forced-lake mask, so forced lakes stay at their old columns (world maps only; by reading).
2. `set_sea_level_live` refreshes the paint gate only when there is a civilisation layer.
3. `measure_bridge`'s area tool without a civilisation layer counts only ground below sea level as water (it reports that it did).
4. The deep-zoom tile's own biome band (`render_biome_tile_rgba`) knows no lake at all, natural or forced: the reference's design, documented there.
5. `export_digest::with_ctx`: L-08, already planned in RR-1.

## Pictures

`1_atlas_forced_lake.png`, `2_paint_on_forced_lake.png`, `3_maar_lake_biome_band.png`: before left, after right, 64 x 64 cells at 9 pixels a cell,
made by `tools/sheets.py` and judged by the numbers in `logs/sheets.txt`, not by eye. Sheet 3 is faint: 789 cells in the window move by 4 of 765 on
average, 21 at most, with Biome blend at full; its third panel marks them. The band is drawn by the whole-map picture, not by deep-zoom tiles.

## Tests and mutants

- `a_kept_maar_lake_gets_a_biome_band_at_its_edge` (`tests/render_it/sdf_river_and_biome.rs`), and H-02's two tests in `cartalith-civ`.
- `godot-project/_forcedlakes_probe.gd` for L-05, L-06 and item 5: `WorldGen` cannot be built in a Rust test. 15 of 15 checks pass; the old DLL
  fails exactly the four that matter (A3 0 of 102 cells, P5, Q2, Q4).
- L-05 has no `cargo test`. One was written, but it added 57 lines that count against GT-layer's ceiling for `export_raster.rs`, and this lane
  may not edit that pin.
- Mutants: 5 of 5 killed by the Rust tests (`logs/mutants_unit.txt`), 4 of 4 by the probe (`logs/probe_mutants.txt`). The L-06 mutant also breaks
  the control P4, because it opens the gate on natural water too.

## Gates

Final tree unless a row says otherwise. Every digest equals its record, so worlds without a forced or restored maar lake did not move.

| Gate | Result |
|---|---|
| GT-par | 7 637 passed, 0 failed, 241 ignored, 86 binaries, doctests included |
| GT-world | 420 `WDIG` lines, sha256 `a24bdcc1abe33e8a407d939fc283c45db692c86b66c97bfbc7f649da9db7cb7b` |
| GT-bench, CPU | `terrain=c88c4ad7cf4a64f9 civ=23d3e0d8aa93d235` |
| GT-coast `b1;c9` | 30 of 30 digests equal; run before the last edits (comments, one signature, a test moved), none in the generator |
| GT-export, GT-info | `0ed3a02f77429031` and `2c69715e08a2c163`, line for line as recorded: neither gate has a forced or maar lake |
| GT-lod | `4a97a55f7595ebf8`, one process |
| GT-save, io route | 4 passed |
| GT-layer | 13 passed, no pin raised |
| Clippy | no new diagnostic from this step (6 against R0's list: 3 in the R2-0 gate files, 3 in `cartalith-engine`, neither touched here) |

Not run: GT-frame, GT-switch (no parameter changed), GT-save's app route, GT-func, the GPU arm of GT-bench, devices.

Rerun: `tools/run_forcedlakes.py <dll folder> <tag>` (paths of this lane inside), `tools/mutants.py`, `tools/sheets.py <frames> <out> 392,184`.

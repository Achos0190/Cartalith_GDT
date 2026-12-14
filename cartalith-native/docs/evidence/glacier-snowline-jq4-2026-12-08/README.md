# Ruling JQ item 4 (2026-12-08): the drawn glacier layer and the glacial-feature landmark at the snowline in metres

Evidence only. This file claims no status: `cartalith-native/docs/STATUS.md` holds progress.

**What was built.** One hidden section 7p switch, `glacier_ela_draw` (a top-level `WorldParams` bool): on in
`params::defaults`, off in `WorldParams::defaults`, off when a save lacks the key; in `params::NOT_OFFERED` and
`param_catalogue::EXCLUDED`; changing it is `Regen::Live` (tiles and landmarks are built on demand from the world, nothing
regenerates). With it on:

- **The drawn glacier layer.** `render::build_glacier_potential_rows` gates a cell on `field >= snow_el_rows[row]` and
  `T < 0` (the glacial kernel's own gate, as before), with one snowline height per grid row,
  `cartalith_engine::glacial_ela_rows_at(gh, world, sea, lat_n, lat_s, peak_m)`: the same rows the glacial pass carves at
  under `passes.glacial_ela` (Ruling IQ item 1). `LodSnapshot::build` (`lod_worker.rs`) builds the layer from them when
  `SnapshotInputs::glacial_ela` is set; off it calls the unchanged scalar `build_glacier_potential` (now a one-line wrapper over
  the rows form with one height for every row, asserted bit for bit equal). The tile cache key reads the switch
  (`lod_cache_key`, `ge`) and the snapshot fingerprint mixes it in only when it is on and ice is drawn, so a switch-off
  snapshot's fingerprint is the one it had before.
- **The Glacial feature landmark.** `pool_glacial` reads `LandmarkInputs::glacial_snow_rows` (the same rows,
  `landmark_bridge::glacial_snow_rows`) for its height test and its "above the snowline" figure instead of the one height
  `sea + (1 - sea) * glacial_snowline`. `glacial_snow_el` stays the "the glacial pass ran" gate: a world whose pass did not run
  still reports `NoTerrain`, and the rows exist only with `passes.glacial` on.

The glacial *pass* is untouched (Ruling IQ item 1 moved it). Nothing upstream of the renderer and the landmark pass reads the
switch, so terrain, flow, climate, civilisation and the JS goldens do not move.

## Measurement

`crates/cartalith-godot/tests/render_it/jq_glacier_frames.rs` (ignored, asserts nothing): seed 810621, `params::defaults()` on the CPU path,
the owner's 40 075 km world (2048 x 1024, 36 plates) and an 800 km region (2048 x 1311, 14 plates). `before` is the scalar share
line, `after` the rows, both through the shipped tile path (`pyramid_tile_padded`, `render_biome_tile_rgba_water`, Quality tier
under Satellite) with the glacier field attached by `TileFields::with_cryo` as `LodSnapshot::build` does. Run:
`JQ_OUT=<dir> cargo test --release -p cartalith-godot --test render_it jq_glacier_frames:: -- --ignored --nocapture`. Output:
`logs/harness_final.txt`; frames in `frames/` at 1600 x 900 (the desktop viewport; the map fills the frame, no overlays or
labels), 1x, 4x and 16x of fit, centred on the cell the switch moved most between 15 and 65 degrees (150 cells in from a bounded
map's edge).

| world | snowline | cells with potential > 0.05, all | share of land |
|---|---|---|---|
| 40 075 km, peak 8 327 m | before: share line 5 413 m | 37 758 | 3.08 % |
| 40 075 km, peak 8 327 m | after: metres by latitude | 417 302 | 34.03 % |
| 800 km, peak 5 912 m | before: share line 3 843 m | 8 863 | 0.43 % |
| 800 km, peak 5 912 m | after: metres by latitude | 6 255 | 0.30 % |

(Land shares by cells, not area: the planet's gain is mostly the high latitudes, where a cell is small on the sphere; Ruling IQ
measured 15 % of the planet's land by area.) The ice grows on the planet because the equilibrium line is 4.5 km in the tropics
and 0 m from 72 degrees, under the old 5.4 km everywhere; it shrinks on the 800 km region because that region's metres line
(4.5 km at 30 degrees, 2.0 km at 55 degrees on a 5.9 km peak) sits above the share line (3.8 km) over most of its rows.

Pixels moved by more than 8 levels, before against after (`frames/`):

| frame | moved |
|---|---|
| world40k 1x | 0.33 % |
| world40k 4x | 0.30 % |
| world40k 16x | 1.11 % |
| region800 1x | 0.00 % |
| region800 4x | 0.01 % |
| region800 16x | 0.03 % |

**What the frames show, honestly.** The map's snow is drawn by temperature (`material_weights`), so the visible change is the ice
tint and the lifted snow fraction where the potential moved: at 1x the polar land (the ice caps, 72 degrees poleward) turns a
more even glacier blue; at 4x and 16x the mid-latitude belt the harness framed changes little (a whiter, bluer sheet over the same
ridge, 0.3 % and 1.1 % of pixels); a first 4x frame centred on a polar cell (since replaced by the mid-latitude one) showed the
blue sheet reaching about a hundred pixels further toward the equator. The 800 km region barely moves. The
x1 frames smear the top and bottom rows into the empty screen above and below the map, the harness's clamp, not the product. The
wanted "drawn ice follows the carved line" is true in the data (the potential field above); on screen it is a subtle shift, which
is the measured size of the change and not a defect of it.

## Pins

`cargo test --workspace --no-fail-fast` on the tree with the switch on in `params::defaults`: no test moved. Nothing a pin
reads depends on the switch: `fh_r2_baseline`, `g1_baseline` and the knowledge fixtures hash the civilisation, manpower and
knowledge layers (no landmark and no tile), so no pin was re-recorded and there is no "old value" to keep in a comment. The 12
ignored baseline tests were run on the final tree as the section 7p rule asks; the result is in STATUS.

## Mutants (`logs/mutants.txt`)

Ten literal mutants, each its own cargo run, restored in a `finally`, each red: the rows index 0 (`render.rs`), the missing-row
guard dropped, the snapshot ignoring the switch, the fingerprint's tag dropped, the landmark ignoring the rows, the landmark's
row-length guard dropped, the bridge's `&&` as `||`, the bridge without the pass gate, the app default off
(`params_mapping`), the rows ignoring `peak_m` (`glacial_ela_rows_are_metres_whatever_the_peak`). Not unit-killable, said: the
wiring of `SnapshotInputs::glacial_ela` and of the `ge` term of `lod_cache_key` in `WorldGen` (a `GodotClass`, not constructible
in a unit test), like the existing `gl` term beside it; both are read by the next windowed run, not by `cargo test`.

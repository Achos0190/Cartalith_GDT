# X1: exact duplicates become one, dead code goes (2026-12-28)

R2 step X1 (`REFACTOR_PLAN.md`, §3.5). Branch `r2-x1` from `1aca65a21` (`rr-surface-gate` with `claude/codebase-refactor` in it),
worktree `C:/cw/pile`. No behaviour changes. Nine commits; then `claude/codebase-refactor` at `0c5eb1691` was merged in (T1's mends, S1-a1, RR-2, T2-b;
no conflict), and the records follow on the merged tree. A second merge (`f391e1789`) brought documents only.

Each of the nine can be taken back alone from the tip of the nine, and the workspace with all its tests compiles then (`reverts.txt`: `git revert`, then
`cargo check --workspace --all-targets`). The one exception: 4 comes off only after 6, for 6 moves a function that calls 4's.

| | Commit | What | `move_check` |
|---|---|---|---|
| 1 | `9edb4d253` | `d8_table`: erosion's and hydrology's are `cartalith_terrain::d8_table` | green, `move-1.list` |
| 2 | `98cd58101` | `bil_c`: climate's is terrain's; `sample_arr`: climate's and the renderer's are `cartalith_terrain::sample_arr`, which is `bil_c` without the wrap (X-05) | green, `move-2.list` |
| 3 | `9f57cb1f2` | `box_v` works in bands of 64 rows (below) | green, `move-3.list`; an edit, proven by tests, not by the tool |
| 4 | `d142a1957` | `box_h`, `box_v`: the renderer's are terrain's; `smooth_sea_h` and `blur_once` refuse a field that is not the grid (X-03) | green, `move-4.list` |
| 5 | `d62c9982e` | `slope_at`: civ's, climate's and erosion's are `cartalith_terrain::slope_at` (X-06) | green, `move-5.list` |
| 6 | `f5534c947` | `blur_once` stands in terrain, and `smooth_orogeny` calls it (X-07) | green, `move-6.list` |
| 7 | `99d298279` | dead code (FU-06) | green, `move-7.list` |
| 8 | `edc5cfe17` | the eleven `#[func]`s of Q-6, their rows of `_func_shape_list.txt` | green, `move-8.list` |
| 9 | `df08c6241` | comments: why look-alikes stay apart (D-9) | green, `move-9.list`, comments only |
| 10 | `2ba8b266c` | four more such comments, after the merges | green, `move-10.list`, comments only |

Beside these: the records that follow from them (`tools/clippy_list.tsv` is one finding shorter, `refactor-rr-2026-12-28/records/func_shape.tsv` eight lines shorter, `has.txt` counts 964 functions) and this folder.

## The proof that two were one

Read token by token, then a test that holds the old bodies as oracles and compares bits: whole grids, one cell wide or high, edges, wrap, radii
wider than the grid, `-0.0`, NaN and both infinities.

| One now | Test | Cases |
|---|---|---|
| `d8_table` | `the_shared_d8_table_is_the_one_both_crates_built` | the nine values |
| `bil_c`, `sample_arr` | `the_shared_samplers_are_the_copies_they_replaced` | 70 positions on 2 fields |
| `box_h`, `box_v` | `the_shared_box_passes_are_the_renderers` | 55 shapes and radii on 2 fields |
| `slope_at` | `the_shared_slope_is_the_three_it_replaced` | 62 cells and wraps on 2 fields |
| `blur_once` | `the_one_pass_blur_is_the_orogeny_smoothing_it_replaced` | 66 |

An empty grid panicked in every copy and panics still; the callers that can hold one keep their own guard.

**The band in `box_v`.** Terrain's `box_v` took a scratch of 4 bytes a cell, the renderer's none, and the renderer blurs export rasters whose
memory it budgets at 23 bytes a pixel (`export_raster.rs::PEAK_BYTES_PER_PIXEL`), two blurs at a time. A plain merge would have made that 31,
unsaid. So the scratch is one band of 64 rows; the running sums go on from band to band and no addition moves. Measured (`boxv_bench/`:
`main.rs` with `rayon` 1, release, fat LTO; the four forms give the same digests):

| Grid, radius 2 | the renderer's old | whole scratch | 64 rows |
|---|---|---|---|
| 2048 x 1311 | 24.8 ms, 0 MiB | 1.1 ms, 11 MiB | 0.7 ms, 1.4 MiB |
| 8192 x 5244 | 464 ms, 0 MiB | 65 ms, 165 MiB | 11.5 ms, 3.1 MiB |

## What stays two, and why

- **`slope_at` of the drawing side** (`RenderCtx::slope_at`, `sample_bridge::slope_at`, `pack::slope_at`): they end in `f64::hypot`, another last bit.
- **`sample_bridge::bil_c`**: is terrain's since FU-01; its guard for an empty grid is its own.
- **Every pair of D-9**, the two civilisation passes and the three `consolidate` calls with them: the code says why. Commits 9 and 10 wrote the comments
  that were missing (22 files); the other pairs said it already.

## Dead code

Each name was searched in the whole tree at this step, `.rs`, `.gd`, `.tscn`, `.json`, `.py` and shaders, as text too.
`WALL_SPECS`, `CIV_SETTLEMENT_ARCHETYPES` with its row type, `spliced_share`, `AtlasStore::chunk_len`, `BufferPool::is_enabled`, `Roughness::noise_at`,
`ColourPaint::has_emissive` with the field only it read, and `um_primary_paths` (one test called it; it calls `um_primary_paths_reach` with the same reach).
The eleven `#[func]`s: `timeline_export`, `knowledge_world_input_json`, `asset_pack_colour`, `set_river_deltas`, `set_river_meander`, `rock_lod_detail`, `geojson_inspect`,
`arc_label_line_width`, `route_join_ways`, `is_cancelled`, `is_finished`. Kept, because probes call them: `timeline_imported_counts`, `ns_can_undo_rename`, `town_frozen_count`.

**Left behind by them, not removed** (each is a decision or another step's): `WorldGen::river_delta_off` and `river_meander_off` are read, never set (they are terms of the tile
cache key); `timeline_items::export_chronos` in civ and `labels::arc_label_line_width` have only their tests; `LoadedPack::colour` is read by one test.

## Gates

Against RR-1's records. *Nine* is the run on `df08c6241`, the last of the nine; *merged* the run on `36ec3e6a7`, with the refactor branch in it (`gates.txt`).
After it came documents and commit 10, comments: GT-layer, the stage tests and GT-lint were run again on it.

| Gate | Nine | Merged | Result |
|---|---|---|---|
| `move_check`, a list a commit | green | | `move-N.list`, `move-N.out.txt`: every line has its reason |
| surface | green | green | `surface.list`: 6 new, 14 gone, 1 changed (`#[inline]`) |
| GT-par | 7,719 / 0 / 259 | 7,723 / 0 / 259 | the record's 7,712 and this step's 7 tests; four more came with the refactor branch; doc tests 1 / 0 / 2 |
| test names | equal | equal | no name gone |
| GT-gold | the same run as GT-par | | |
| GT-coast | equal | not run | 90 digests |
| GT-bench | equal | equal | `terrain=24528f73409c9c9e civ=ff9e8355f4956a62`, 45 towns, 64 ways |
| GT-base | equal | equal | 12 tests, 7,246 lines |
| GT-world | equal | equal | 1,960 lines |
| GT-save, io route | equal | equal | 79 member lines |
| GT-save, app route | | equal | the three fixtures saved again by the app in a window |
| GT-switch | equal | equal | 720 lines |
| GT-export, GT-info, GT-lod | equal | equal | 35, 194 and 75 lines |
| GT-layer | 13 and 2 | 13 and 2 | no ceiling raised |
| GT-lint | one finding fewer | equal to the new list | the one stood in `geojson_inspect` (`36ec3e6a7`'s message names another function, wrongly); clippy as configured ends with 0 |
| GT-android | green | green | asked for: `cartalith-godot/src/lib.rs` and `render.rs` have parts for one system only |
| GT-has | the 8 known names | the same | 731 guards, 964 functions |
| GT-func | | the record less 8 lines | `knowledge_world_input_json`, `asset_pack_colour`, `route_join_ways`, `rock_lod_detail`, each without and with a world (`func_diff.txt`); no other line moved |
| `.gd` parse check | | green | the two touched scripts and `shell/app.gd`, in an imported copy; a broken script is refused |

**Time** (`time.txt`). Planet world, 2048 x 1311, three alternating pairs of 5 runs: median 9,428 ms before, 9,321 after (-1.1 %), the same digest in all thirty; peak memory
539 MiB before, 540 after. Deep-zoom tiles, 24 cells: median -2.0 %, the worst +2.5 %. The limit is 3 %. The machine was shared with other lanes.

**The two mutants** (`mutant.txt`). In the merged `slope_at`, the wrapped neighbour one column too far: 8 tests red, in three crates (the equality test, six golden worlds with wrap in
civ, the windthrow golden). In `smooth_sea_h`'s guard, `==` to `>=`: `the_sea_blur_refuses_a_field_that_is_not_the_grid` red.

**Found on the way.** The first gate run was red on the layering ratchet: the comments of D-9 had made six files of the app crate 2 to 4 lines longer than their ceilings. The
ceilings stay; the comments were shortened or moved to where the function stands. Commits 8 and 9 are the mended ones.

**Not run:** GT-frame, a device, a second pair of eyes. GT-coast on the merged tree (it reads the terrain only, and the merge changes no line of code below the app crate).

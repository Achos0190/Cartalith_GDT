# T3-b: rivers, sampling and shading in `cartalith-render` (2026-12-29)

R2 step T3-b (`REFACTOR_PLAN.md` §4.1, §4.3). Branch `r2-t3b` from `869d72723`, worktree `C:/cw/emb`. A move: no value, output byte or behaviour changes.

| | Commit | What | `move_check` |
|---|---|---|---|
| 1 | `58118ddec` | in place, the three cuts: `town_water.rs` (point test out), the two render curves out of `lib.rs`, the tests of `sample_bridge.rs` that cannot leave | green, `move-1.list` |
| 2 | `5a1d0f4f8` | the list and the run of it | not a move |
| 3 | `665ee1958` | the river family and `valley_shade` to the crate | green, `move-2.list` |
| 4 | `eb9794043` | `town_water_core`, `way_render` to the crate | green, `move-3.list` |
| 5 | `b6ac7b304` | merge of `claude/codebase-refactor` at `9cee3fd61` (T2-c). By hand: two line ceilings added up; `sample_bridge.rs` as cut here; its fixture takes `FACTION_RGB` from where T2-c put it | not a move |
| 6 | `352cdf6e0` | `sample_bridge.rs` to `sample` in the crate | green, `move-4.list` |
| 7 | `7b050c146` | prose, 48 files | green, `move-5.list` |
| 8 | `f96e7d5cc` | `clippy_list.tsv`: its counts only fell | not a move |
| 9 | `7a4c413bd` | `names.list` | not a move |

## What stands where

`cartalith-render`: `river_delta`, `river_field`, `river_meander`, `river_realism`, `river_straight`, `river_stroke_core`, `valley_shade`, `town_water_core`
(the drawn water's point test and `setback_switches`), `way_render` (`way_render_polyline`, `river_render_polyline`), `sample` (was `sample_bridge`).
No gdext. `cartalith-engine` and `cartalith-climate` are normal dependencies of the crate now; `CRATE_GRAPH_TARGET.md` allows both. No edge outside it was needed.

`cartalith-godot`'s `lib.rs` passes the old names on, `sample as sample_bridge` among them. No `#[func]` moved, and none changed its order.

**Stayed in `cartalith-godot`, with the reason**
- `town_water.rs`: its `impl WorldGen`, and one test that reads it.
- `sample_journey_tests.rs`: two tests of `sample` that name `journey_bridge`. They read the crate's fixture, `sample/tests/world.rs`, by `#[path]`, until T5-d.

Every item made wider stands in the `move-N.list` of its commit with its reason.

## Gates

On `7a4c413bd` (`gates.txt`). The merge after it, `16769c517`, brought documents, comments and scripts of two small steps, no Rust code.

| | |
|---|---|
| green | names, lint, layer, has, android, export, lod, info, base, coast, switch, save, world, bench, save-app, func, surface |
| **par, gold** | red on their count alone, recorded again in a commit of its own: 7,428 passed, 0 failed, 259 ignored. The parent has 7,443, 15 more: 12 tests of `river_realism` and 3 of `river_straight`, which `params_it` compiled a second time (named in `names.list`). None is lost, none is new |
| screen | 18 of 40 cells, all pass (`frames.txt`): start and save, towns, plate, declutter, pack, 3D, census, export dialog, labels, new world |
| live exports | T3-0's `live.sh`, the library of `869d72723` against the step's: 76 files, 491 MB, all equal (`live.txt`). `_exportoptions_probe.gd` fails the same two checks on both sides |

**Not run:** 22 screen cells (ctxphone; exportdialog tablet, phone; factionhub ×3; fgui2_walk tablet, phone; func_shape; llmpanel ×3; newproj; newworld_sync tablet, phone;
pc1roster ×2; regenflow ×3; regenflow_shots; vault), GT-time, GT-trace, GT-deny, the card and planet arms of GT-bench, a device.

## Times

`lod_times.txt`: GT-lod's 30 views, the parent `9cee3fd61`, the step and a byte-identical copy of the parent by turns, six rounds, other lanes compiling beside.
The digest is `4b3500e86d805ddb` in all 36 runs.

| | step, median | copy, median | step, range | copy, range |
|---|---|---|---|---|
| release | 0.0 % | +3.2 % | -5.1 to +8.4 % | -5.2 to +7.2 % |
| debug | +1.9 % | -2.1 % | -8.5 to +7.5 % | -9.9 to +5.6 % |

Release shows no loss. **Debug leans the same way in three runs**: against a parent of before T2-c the step stood 1.8 and 1.2 % above it, the copy +0.2 and -2.6 %.
That is inside the spread of single views, but a debug loss of 2 to 4 % is not ruled out. No `#[inline]` was added: the tiles call the river
rasterizers once per tile, so no call per pixel crosses the border on this path. Where one does, in the info tiles (`class_at`, `detail_px`, `sample_at`, the `*_px`
of `sample`), a debug run of three rounds over 50 views gave the step +2.7 %, the copy +2.1 % (median), digest `6a1dcb2133c099f2` throughout.

## Mutants

`mutants.txt`, 29 with the exact edits; 27 red. Every module family has at least one that is caught. Of the source-reading tests these are red on the moved files:
the rock column test, `std_maths_ban` (two files), `gui_text_words`, `layering`'s include rule, and the test that compares `river_field` with `map_shore.gdshader`.

Two are green. **The shore field of `town_water_core` without the forced lakes** (`forced_mask` to `None`): no test sees it. The same edit on `869d72723`
passes all 1,557 unit tests of `cartalith-godot`, so the gap is older than this step. The other is a wrong filter: the crust-age colour was run against
`info_tile`, and is red against `sample`'s own tests (the `retry` line).

## For the next steps

- **T3-c** moves `info_tile`, `info_tile_digest`, `gate_world`, `lod_bridge` and `lod_worker`. GT-info and GT-lod change their `-p` with them (`REFACTOR_PLAN.md`, the gate table).
- **T3-c, T3-d:** `crate::sample_bridge` is only a name for `cartalith_render::sample`; code that moves into the crate writes `crate::sample`.
- **T5-d:** `town_water.rs`'s accessor, and the end of `sample_journey_tests.rs` with its include across the crates.
- `layering.rs` pins `lib.rs` at 6930; a step merged beside this one adds the two changes up.

## Independent check (2026-12-29, on `001ee8353`): PASS

By an agent that built none of it, against the parent `36c7a3084`. No product code changed; its scripts stayed in its scratch folder.

- **The move.** `move_check` run again on the five move and prose commits: all GREEN, no `map` or `moved` line in any list. Its own comparison of both crates: the only code lines gone
  are `use`, `mod` and path lines; 68 lines widened in visibility, no widened `use`, no `#[macro_use]`, four `//` comments reworded. The three cuts in place match their sources line by line.
  The merge `b6ac7b304` lost and doubled nothing. 934 `#[func]`, signal and export entries in 51 files are identical in order and signature. `cartalith-render` names no Godot type.
- **Tests.** Exactly the 15 fewer: 12 of `river_realism::tests`, 3 of `river_straight::tests`, each run twice on the parent (library and `params_it`), once now. None new, the same 259 ignored.
- **Gates** `names`, `layer`, `lint`, `par` (7,428, the record), `export`, `lod`, `info`: OK. **The 22 screen cells not run above: all PASS** against `rr_ref/gui2` with the RR masks
  (`factionhub phone`: two frames ROUNDING, 1 of 255). The three `regenflow` cells first failed because this check named its run root `frames`, which `frame_gate.py`'s path
  normaliser reads as the frames folder; the same logs under another name pass.
- **Pictures.** Ten worlds of its own (delta, meanders, a forced lake with a town dropped on it, two planets, several zooms): 1,260 digest lines equal, parent against step (tiles, info
  tiles, data views, rivers, roads, town layouts, raster, styled and height exports). `export_image` with overlays is refused on both sides, so that path is not in the set.
- **Mutants.** 15 of its own, 11 red. Four are green, **and green on the parent too** (old gaps): `RIVER_RDP_EPS_CELLS` 0.5 to 0.75 (`way_render`), `shore_field`'s world wrap forced off
  (`town_water_core::build_town_water`), `floodplain_weight` without its headwater term (`river_field`), `CONTEST_HATCH_T` 0.88 to 0.8 (`sample`).

**Speed** (test binaries; parent, a byte-identical copy and the step by turns):

| | step, median | copy | rounds | machine |
|---|---|---|---|---|
| map tiles, release | +2.1 %, then +1.7 % | 0.0 % | 6, 8 | loaded, quiet |
| map tiles, debug | -0.5 % | -0.6 % | 6 | loaded |
| info tiles and data views, release | -0.2 % | +0.1 % | 9 | loaded |
| info tiles and data views, debug | +0.8 %, then +0.5 % | +0.5 %, +0.1 % | 9, 9 | loaded, quiet |

- **Release map tiles** carry a small loss: on the quiet machine no one of the 30 views was faster and the two worst were +5.4 % in 8 of 8 rounds. Fat LTO leaves no crate border to name; code layout is a guess, not measured.
- **The debug loss is real, but not on the map tiles.** It is `temp` info tiles (+8 %), `rain` info tiles (+3 to 6 %) and `sample_cell` over a grid (+10 to 14 %), from the calls
  `info_tile` to `sample::{temp_color, rain_px, bil_c, push}` and the shell to `sample::sample_cell` / `slope_at`. A scratch build with `#[inline]` on those six brought `temp` to +1 % and the
  `sample_cell` loop to +1 %. It touches the `dev` and `android-dev` profiles only. Not changed here: the hints are not part of a verbatim move.

**Not run:** GT-time, GT-trace, GT-deny, the card and planet arms of GT-bench, a device.

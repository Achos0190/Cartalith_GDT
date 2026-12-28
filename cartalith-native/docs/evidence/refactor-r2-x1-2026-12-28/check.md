# X1, checked apart (2026-12-28)

**Verdict: PASS**, with one record to renew (section 8). Tree `333c074c3` (branch `r2-x1`), against `f391e1789` (the refactor branch it merges into). Nothing in the tree was changed by the check.
Harness, mutants and logs are scratch (`C:/cw/x1v`); the numbers that matter are here.

## 1. One function for two

The old bodies were cut by a script out of `f391e1789`'s own files (16 functions), compiled beside the crate of the step, and compared bit for bit.

| Merged | Inputs | Values compared | Different |
|---|---|---|---|
| `box_v`, against terrain's old and the renderer's old | 7 widths (1 to 100) x 12 heights (1, 2, 62 to 66, 127 to 129, 191, 193) x 9 radii (0 to 400) x 5 kinds of field (heights, 30 decades of exponent, NaN with infinities and subnormals, all `-0.0`, mixed NaN bits with the largest floats) | 18.1 million | 0 |
| `box_h`, both old ones, wrapped and not | the same | 36.1 million | 0 |
| `blur_once`; `smooth_orogeny` at six `blur_r`, a negative one and NaN too | the same | 18.1 and 48.2 million | 0 |
| `blur_once` at 2048 x 1311 and turned, radii 2 to 163 | | 21.5 million | 0 |
| `bil_c` (climate's, terrain's), `sample_arr` (climate's, the renderer's) | 6 grids from 1 x 1, 138 x 138 positions with NaN, infinities, `-0.0`, subnormals, one step under each edge | 3.4 million | 0 |
| `slope_at` (three) | every cell of the 6 grids, wrapped and not | 65,820 | 0 |
| `d8_table` (two) | | 9 values | 0 |

The blurs were run in pools of 1, 2, 3, 5, 8, 16 and 24 threads, for the even counts two at a time inside a `rayon::join` as the renderer does: the same result each time.

- **One difference, without effect:** where both answers are NaN, the *bits* of the NaN can differ from the old `box_v`'s (381 of 19,300 cells of a field full of them). Their test says "equal is NaN in both".
  Heights with NaN are repaired on loading, and the water flood asserts in debug builds that every height is finite.
- **Panics.** Empty grids: the same verdict as before for every public path. Only the renderer's old `box_v` alone returned on a grid of no columns; its two callers panicked one line before it, in `box_h`.
  A field *shorter* than the grid panicked before and does now. A field *longer* than the grid was blurred in part and panics now.

## 2. Callers

- The nine calls of `blur_once`, `smooth_sea_h`'s passes, the calls of `sample_arr` and `bil_c` in the renderer and climate and the eight of `slope_at` pass what they passed, the wrap with it (read in the diff).
- **Can the two length checks fire in the app? No.** `smooth_sea_h` and `blur_once` get either a buffer the caller has just made with `gw * gh` cells, or the world's heights, or its discharge. Both save layouts refuse a height raster of
  another length (`read_flat` through `load_from_archive`, the tree layout by its `RasterLength` checks), a loaded save hands no discharge, a generated world's is one value a cell, `valley_shade_field` returns none for a wrong length, and `gw`/`gh` are only ever set together with the world.
- No lock is new: `box_h` was already parallel at every place where `box_v` now is.

## 3. Dead code

- Every removed name (two tables, five functions, a wrapper, eleven `#[func]`s) searched again in every tracked file but the archive, the frozen reference and the evidence: comments, the methods of the same name on other types (`is_finished`, `is_cancelled`), and two setters' fields. No call by name.
- Calls by a built name: the shell has one `callv` with a variable (`colour_paint_layer_edit`, held to a fixed list) and none that joins text to a method of the engine; the probes' `call("_leg_" + ...)` are on themselves.
- **`river_delta_off` and `river_meander_off`: no user and no save could set them.** Their setters were called by one probe only, deleted with Ruling KU (`5e783611b`); neither the shell nor `project_bridge.rs`, the save crate or `params.rs` ever named them. Both stay `false`, the default.

## 4. What stayed two

Each reason was read against the code of both sides and is true (the floods, the four box blurs, the three bilinear forms, the two searches, the seeds and hashes, the lake counters, the three `consolidate` calls, the placement passes). The audit's NEAR rows all stay apart. Nothing was joined that the audit does not class TRUE; the civilisation passes and the lake rules are untouched.

## 5. Lists

- `move_check` run again on the ten commits with their lists: green, output equal to theirs. Each line read: true.
- `surface` run against `f391e1789` (theirs was against `1aca65a21`): green with the same list.
- `func_shape.tsv`: exactly the eight lines of four removed functions went; `_func_shape_list.txt`: exactly the eleven rows; `has.txt`: 975 to 964.
- `36ec3e6a7`'s message names the wrong function for the lint finding; their README says so.

## 6. Gates

Their logs carry the commits claimed, clean (`df08c6241`, `36ec3e6a7`). Run again here, on `333c074c3`, clean:

| Gate | Result |
|---|---|
| bench, processor | equal: `terrain=24528f73409c9c9e civ=ff9e8355f4956a62` |
| bench, card | equal: `terrain=9c1bd25fc52c3dd4 civ=107303fa4112b4af` |
| bench, planet | equal: `terrain=94f1d385f5e84499 civ=d2e3de4f7ce48f94` |
| world, coast, export, lod, switch | equal: 1,960, 90, 35, 75 and 720 lines (coast is now on the merged tree too) |
| layer, lint, names, has, surface | green |

## 7. Mutants of our own (on a copy)

| | Mutant | Result |
|---|---|---|
| M1 | `box_v` seeds its sums anew for each band | red: `the_shared_box_passes_are_the_renderers`. The other five blur tests stay green |
| M2 | the D8 table goes through `f32` | red: the equality test and a stream-power test |
| M3 | a `#[func]` behind a `_has` guard loses its attribute | red: GT-has names it |
| M4 | the finished picture's contrast forgets the wrap (`local_contrast_rows`) | the suite's `render_it` stays green; **red in GT-export**, both planet pictures (`fb343df8` to `36524c0e`); the two flat worlds do not move |
| M5 | the same in the deep-zoom tiles (`TileFields::new`) | **green everywhere it was tried**: the `lod` tests and GT-lod (`cc9cbd4d43d24963`, unmoved); `render_it` too, but for one test that wants the `reference/` folder, which that copy did not have |

GT-export and GT-lod were run once with M4 and M5 both in; that the export's red is M4's follows from the code (the tiles are not on its path), not from a run apart.

M5 is a hole in the gates, not a fault of X1: the line passes `ctx.world` before and after. A step that moves `TileFields::new` (T3) needs a tile at a planet's seam in GT-lod.

## 8. GT-frame (T2-b's too)

All 40 cells on `333c074c3` (dll `af5b50d6712f`), one window lock each: every probe passed, 0 script errors, 0 failed checks. Against RR-2's pinned reference with `--rust-step`: 367 frames and saves, 5,888 check lines,
**39 cells pass, one is red for the reason X1 names**: `func_shape desktop`, whose pinned table still has the eight lines of the four removed functions. That is its whole difference, and the run's table equals the renewed
`records/func_shape.tsv`. So the frame gate's exit is 1, not 0, until that file is pinned again.

In 15 cells the gate reports pixels and does not judge them (RR-2's list); their probes' checks passed. Some differ outside the mask, up to 283,092 pixels a cell (`regenflow_shots phone`). RR-2's own runs of one build differ in the same cells; the differences were not traced one by one, so these cells prove nothing about X1.

**The shared reference `C:/cw/rr_ref/gui` was overwritten during this run** (21:50, 16 cells, by another lane; recorded from `f057cf090`, `C:/cw/rr2/copy2`). It passed `gui_ref.py verify` at the start (533 files, 0 wrong) and has 242 wrong now.
Against what lies there now, five cells are red: `func_shape` and also `factionhub tablet` and `llmpanel` on all three forms. Those four are the new recording's: the result above is against the original, put together again
in scratch from `C:/cw/rr_ref/gui`, `C:/cw/rr2/ref_old`, `rec/B` and `new2`, each file taken only by its hash in the committed manifest (533 of 533). The shared folder was not touched.

## Small things, none for this step

- `EXPORT_SCOPE.md` still says `render::blur_once` and `STYLUS_HAPTICS_RESEARCH.md` `render.rs::sample_arr`; both are in `cartalith-terrain` now.
- Not run: the full suite (no reason found; theirs is of `36ec3e6a7`, and only comments and documents came after), a device.

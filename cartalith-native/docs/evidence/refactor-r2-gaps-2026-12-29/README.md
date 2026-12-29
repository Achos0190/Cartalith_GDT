# Four gaps in the refactor's tests and gates (2026-12-29)

Branch `r2-gaps` from `claude/codebase-refactor` (`982448b1b`), worktree `C:/cw/emb`, `CARGO_TARGET_DIR=C:/cw/emb-target`.
Tests, a probe, records and documents only: no product code changed. No new test function, so the test names and counts of
the RR records stand; the assertions are added to tests that were there.

## 1. Delta fans in live exports: not closed as asked, and cannot be

T3-0's check found that `impl ExportRiverSource for WorldGen::fans_under` can return nothing, or the network, and the live
files stay equal. It was not for want of a delta: the live probe's own worlds draw fans (region `20260906`, 1 200 km,
1 024 x 656: **10**; planet: **98**; asked of `river_delta_stats`, as were six more small worlds, each with 5 or more).

The cause is in the code. A look draws fans only when it paints its rivers (`river_delta::fans_drawn` is
`river_field::painted`, and nothing sets `river_delta_off`), and then `export_river_inputs` hands over a paint source too.
`with_export_rivers` ignores `fans` when it has a paint source; the fans in the file come from
`WorldGen::river_paint_source`'s own `delta_fans_for`. **So no export reads `fans_under`'s answer, and no live export can
turn red on it.** Making one do so needs a product change, which this step did not make.

Added instead:
- `the_export_methods_never_reread_the_sessions_look` (`export_raster.rs`) pins the delegation's line **as text**.
- `refactor-r2-t3-0-2026-12-28/tools/t30_live_probe.gd` writes each world's fan count into `answers.txt` and stops with an
  error if the region world draws none, so "the live files show a delta" is checked, not assumed.

Proof (`t30_live_probe.gd` alone, headless, one copy, each library against the unmutated one):

| Library | Live files that differ, of 60 | The text pin |
|---|---|---|
| unmutated, second run | 0 | green |
| `fans_under` returns `None` | **0** | red |
| `fans_under` returns the network | **0** | red |
| control: `river_paint_source` takes no fans | 12 | not run |

**Owed:** whether the `fans` input of `with_export_rivers` stays (it is live only in unit tests) is for T3-d or later.

## 2. GT-coast's five switches: closed

Arm `app` in `coast_detail.rs` is `c9` with `relief_reads_rock`, `volc.young_after_ice`, `volc.height_limit`,
`volc.lava_course` and `sea_floor_earth` on. `gate_check.py` runs it; its 15 lines are appended to RR-1's
`records/coast.txt`; no line that was there changed (the record's `GATE_CHECK run` header still names the six arms it was
first taken with).

`lava_course` moves none of those 15: it changes the height only through a lava bench, which needs a fine grid, and no
flow of the three worlds moves one. So a fourth world, `region200` (200 km, 512 x 328), runs for arm `app` alone, on seeds
6 and 31 (two of the five, among 45 tried, whose digest moves with the course off). **17 lines in all, the gate's 90 now
107.** The arm takes about 4.5 minutes (`RAYON_NUM_THREADS=5`, two other lanes running); the two small lines, 3 seconds.
Two runs of the 15 are equal.

Each switch turned off (by a temporary environment variable in the harness, taken out again), digests that differ from the
record. The last six are not this step's five; they are here for RR-5, which removes all eleven:

| Switch off | `region800`, of 5 | `region200`, of 2 |
|---|---|---|
| `relief_reads_rock` | 5 | 1 |
| `volc.young_after_ice` | 4 | 2 |
| `volc.height_limit` | 5 | 2 |
| `volc.lava_course` | **0** (and 0 of the 10 on the other two worlds) | 2 |
| `sea_floor_earth` | 5 | 2 |
| `tect.planet_window` | 5 | 2 |
| `tect.belt_zones` | 5 | 2 |
| `tect.belt_folds` | 5 | 2 |
| `tect.belt_causal` | 5 | 2 |
| `tect.belt_sheets` | 3 | **0** |
| `tect.belt_rock` | 5 | 2 |

## 3. `cartalith_civ::water`: one rule closed, one not

- **Rim, closed.** `lake_area_floor_then_force_keeps_every_forced_cell` (`cartalith-civ/src/tests.rs`) puts a maar with a
  half-cell rim and a two-cell edifice on a pooled pair. Mutant `let rr = e.r;` in `keep_maar_lakes`: red.
- **Playa mask against the floored flood, not closed.** The order stands only in the body of
  `water_bodies_floored_balanced`; `playa_mask` and `apply_lake_area_floor` take what they are given. The floor is above 1
  only from 1 006 962 cells (1254 x 803), and no smaller grid or inner function shows it. No test of that size was built.

## 4. Two small functions: closed, one of them as text

- `view_mesh`: `chunked_view_mesh_is_the_whole_mesh_in_order` now holds that a pan moves no UV and that no UV is below 0.
  Mutants `q.0 + offset.0` and `offset.0 - q.0`: both red.
- `river_label_visible_share` (`label_bridge/line.rs`) is a `#[func]`, which `cargo test` cannot call, so
  `a_zoom_labels_box_ignores_the_camera_zoom` pins its one line **as text**. Mutant `visible_share(2.0 * ppc as f32)`: red.
  It does not see a wrong law inside `visible_share` (its own test does) or a wrong `ppc` from the shell.

## Gates

On the tree with `claude/codebase-refactor` (`c2d2b4446`, RR-4) merged in:

| Run | Result |
|---|---|
| `rr_gates.py` `coast`, in full, both commands | OK, 107 lines, all equal to the record |
| `rr_gates.py` `names`, `lint` | OK |
| `rr_gates.py` `layer` | red first: `river_stroke_core.rs` 3442 to 3446 lines of its ceiling. The check was rewritten to add no line (ceiling untouched), its two mutants run again (both red), then OK |
| `cargo test -p cartalith-civ` | 1 277 passed, 5 ignored; its other binaries 240 passed, 28 ignored |
| `cargo test -p cartalith-godot --lib` | 1 639 passed, 75 ignored |
| `cargo test -p cartalith-godot --test coast_detail` | 1 passed, 1 ignored |

Not run: the whole suite; the other RR gates; T3-0's `live.sh` as a whole (only its `t30_live_probe.gd` half ran after the
edit); no windowed probe; no device.

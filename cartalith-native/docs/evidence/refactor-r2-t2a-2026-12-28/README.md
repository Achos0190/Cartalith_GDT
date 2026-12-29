# T2-a: the water classification stands in cartalith-civ (2026-12-28)

R2 step T2-a (`REFACTOR_PLAN.md` §3.5, §4.2). Branch `r2-t2a` from `1b477f52b`, worktree `C:/cw/pile`. No behaviour changes: a move, L-01's identity.
L-05, L-06 and L-07 (OG-11a) are not in it, and the owner's lake rules stand as they stood.

| Commit | What | `move_check` |
|---|---|---|
| `5bb239b06` | The nine items of the classification from `render.rs` (eight) and `sea_live_bridge.rs` (one) to the new `cartalith_civ::water`, byte for byte but for two path spellings | green, `move-1.list` |
| `34e08d9a2` | Prose that named the old place; four `allow(dead_code)` a public function does not need; two ceilings of the layering ratchet lowered to what the move left | green, `move-2.list` |

**Moved:** `lakes_rain_gated`, `apply_forced_lakes`, `water_bodies_floored`, `water_bodies_floored_keep`, `LakeBalanceInputs` with `when`, `water_bodies_floored_balanced`,
`playa_mask`, `keep_maar_lakes`, `water_bodies_at`. The call `cartalith_civ::build_water_bodies` is `crate::build_water_bodies` there: the same function, in both spellings.

**The old names stand.** `render.rs` gives the eight on with a `pub use`, and `sea_live_bridge.rs` gives `water_bodies_at` on, so no caller changed. Three of the eight have
callers only in the test program `render_it`, which compiles `render.rs` a second time; hence the one `allow(unused_imports)`, with its reason.

**What did not move:** `tile_water_class`, `shore_field_forced_with` and the drawing of water (T3-a, T3-b); `WorldGen::drawn_water_bodies` (T5).

## Gates

All on `34e08d9a2`, the tree clean, against RR-1's records (`gates.txt`).

| Gate | Result |
|---|---|
| `move_check`, a list a commit | green; ten items moved, one of them edited (`water_bodies_at`, the two spellings) |
| `surface` | green: `cartalith_civ::water` is new, nothing left (`surface.list`) |
| `names` | equal, no name gone |
| `layer`, `lint`, `has`, `android` | green, no new finding |
| `bench` on the processor, on the card, and the planet | equal |
| `base`, `world`, `coast` | equal: 7,246, 1,960 and 90 lines |
| `switch`, `save` (io route) | equal: 720 and 79 lines |
| `export`, `lod` | equal: 35 and 75 lines |
| `par` | once for both steps, on H1's tip (`refactor-r2-h1-2026-12-28/`) |

**Time** (`time.txt`). Planet world, 2048 x 1024, 5 generations a program, three rounds in turning order, with a byte-identical copy of the parent's program as control.
Processor time: parent 204.0 s, step 203.3 (-0.3 %), control 206.2 (+1.1 %). Wall time, median of 15: parent 9,149 ms, step 9,540 (+4.3 %), control 9,747 (+6.5 %); fastest of 15: 8,848,
8,801 and 8,922. So the step is past 3 % by wall time but not past what two identical programs differ by here, and it is not slower by processor time. The digest is one in all 45 runs; peak
memory 539, 539 and 540 MiB. The machine was shared with other lanes (17 to 47 % load at the starts).

**Mutants** (`mutant.txt`), in the moved body, taken back byte for byte. Each lake rule reads the other's runoff share: 3 tests of `render_it` red. The maar lakes are kept against the finished
map and not the flood's: 2 tests red. The library's own lake tests (41) stay green under both, so it is `render_it` that guards this wrapper.

**Not run:** a window (GT-frame, GT-func, the save gate's app route), a device. No `#[func]` was touched.

## Independent check (2026-12-29)

By a second agent that did not build it, on `6dc4cac3b` (T2-a and H1 together). **Pass.** No code was changed.

| Checked | Result |
|---|---|
| `move_check` on both commits, every list line read | green, exit 0 |
| The moved text, compared by a script of the check's own | after the two path spellings only doc lines and the four `dead_code` allows differ; no `//` comment inside a body changed |
| The tool's known gaps, by hand | no `use` widened from private, no `#[macro_use]`; the re-exports are the two named above; `water_bodies_at` went from `pub(crate)` to `pub`, as listed |
| A second copy of the rule in `cartalith-godot` | none: each moved function is defined once, in `cartalith_civ::water`, and every old name leads there |
| Parent against tip, both built into one program | 35 worlds in release and the first 22 of them in debug (region, continent, planet with wrap, islands, dry, wet, reference settings, ice; two on wider grids, one of them above a million cells, with 135,000 lake cells): 88 outputs a world (water in every arm, settlements, ways, territory, sea routes, towns), byte for byte equal |
| `names`, `layer`, `bench`, `coast`, `world` | equal to RR-1's records |
| GT-func | 534 lines, 0 differ |
| GT-frame, `--rust-step`, against `C:/cw/rr_ref/gui2` | 17 cells, all pass: `viewerframe` (the city view, 5 frames byte for byte), `declutter` x3, `townpins` x2, `plateframe` x2, `packclip`, `view3d_quadtree`, `exportdialog`, `factionhub` desktop and phone, `civilcensus`, `savereopen`, `viewkeep`, `fgui2_walk` |

GT-frame ran with RR-2's probes, masks and `frame_gate.py` (from `5fa049aca`) laid over a project copy, because this branch is older than `gui2`. One
frame of `view3d_quadtree`'s moving camera path (`c_path_36`) differs; such frames are reported, not gated. `townpins phone` gates its check lines only.

**Mutants of the check** (`water.rs`; none is one of the builder's), against the lake, playa, maar, water and sea tests of `cartalith-godot` (`render_it` and the library). Taken back byte for byte; the tree equals the commit.

| Mutant | Caught |
|---|---|
| `apply_forced_lakes` takes a mask of another size | yes, 3 failures |
| `playa_mask` marks a standing lake | yes, 2 |
| `LakeBalanceInputs::when` ignores the switch | yes, 7 |
| `lakes_rain_gated` turned over | yes, 9 |
| the forced lakes left out | yes, 6 |
| `keep_maar_lakes` keeps lakes out to the edifice's radius, not its rim | **no** |
| the playa mask compares with the flood before the area floor (grids from 1,006,848 cells on) | **no** |

The two were run again against the whole of `render_it` (570) and the library (1,638), the `world` gate and `bench-planet`: still green. No test holds "must never touch a cell outside a maar crater", nor the
playa mask on a large grid.

**Findings, both older than this step** (the moved text is the parent's):
- The two mutants not caught, above.
- The doc of `water_bodies_floored` says every production call of `build_water_bodies` in `cartalith-godot` goes through it. `TileFields::with_maar_lakes` (`render.rs`) calls the flood itself
  and then `keep_maar_lakes`. The sentence came over from the parent as it was.

**Not run:** the other 22 cells of GT-frame, `par` and the other gates, the timing, a device.

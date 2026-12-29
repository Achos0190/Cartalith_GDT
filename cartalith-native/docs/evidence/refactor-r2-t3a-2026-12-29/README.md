# T3-a: the crate `cartalith-render` (2026-12-29)

R2 step T3-a (`REFACTOR_PLAN.md` §3.5, §4.3). Branch `r2-t3a` from `982448b1b`, worktree `C:/cw/pile`. A move: no value, output byte or behaviour changes.

| | Commit | What | `move_check` |
|---|---|---|---|
| 1 | `5e85497be` | in place: what the new crate's callers need is made public; `png_chunks` in a test file of its own | green, `move-1.list` |
| 2 | `0410b87f0` | ten files to `crates/cartalith-render/src/`, all pure renames; the guards that name them follow | green, `move-2.list` |
| 3 | `7afa36dc0` | prose | green, `move-3.list` |
| 4 | `5d01b5937` | `names.list`, `tools/clippy_list.tsv` (counts only fell) | not a move |
| 5 | `3c44192c5` | merge of `claude/codebase-refactor` at `c2d2b4446` (RR-4); only `names.list` met | not a move |
| 6 | `72578552d` | the renderer's tests, `tests/render_it`, to the new crate | green, `move-4.list` |
| 7 | `753770345` | their prose | green, `move-5.list` |

## What stands where

`cartalith-render`: `render` with `adjust`, `pack` with `colour_import`, `print_gamut` with its tests, `print_sheet`, `volcano_look`, `export_stream`,
`export_options`. No gdext. It names jsmath, noise, spatial, terrain, hydrology, civ, assets and io; its tests also engine, climate, erosion and gpu.
`cartalith-godot`'s `lib.rs` passes the old names on (`pub(crate) use`), so its callers did not change.

**Stayed in `cartalith-godot`, with the reason**
- `colour_import_tests.rs`: it names `asset_bridge`.
- `tests/render_it/paint_preview_cost.rs`, in a small program of the old name: it compiles `paint_bridge.rs`, which moves at T5-c.

**No edge to a file that T3-b or T3-c moves was found.** `render`'s own `slope_at` and `pack`'s stay apart.

**Made wider.** Every item of `render.rs` that became `pub` stands in `move-1.list` with the file that reads it: three for `lod_bridge.rs`, the others for test files
of `render_it`, which link the crate now. The compiler named them; none was opened ahead of need. `TileFields::glacier_field` lost its `cfg(test)`, which does not cross a crate.

## Gates

On `753770345`, against the records RR-4 left (`gates.txt`).

| | |
|---|---|
| green | names, lint, layer, has, android, export, lod, info, base, coast, switch, save, world, bench, save-app, func, surface |
| **red on the count alone** | **par, gold**: 7,439 passed, 0 failed, 259 ignored; the record has 7,499 passed. 61 tests that ran in two programs run in one now; `names`, green, shows by name that none is lost. The record was left alone and has to be taken again |
| screen | 21 of 40 cells, all pass (`frames.txt`) |
| **live exports** | T3-0's `live.sh`, the library of `982448b1b` against the step's: 76 files, 491 MB, all equal byte for byte (`live.txt`). RR-4 changed no shipping file. `_exportoptions_probe.gd` fails the two checks T3-0 named, on both sides |
| scripts | `adjust_panel.gd`, `overlay_adjust.gd`, `_fx15_probe.gd` (comments only) and `app.gd` parse |

**Not run:** 19 screen cells (ctxphone; factionhub ×3; fgui2_walk tablet; func_shape; llmpanel ×3; newproj; newworld_sync tablet and phone; pc1roster ×2; regenflow ×3;
regenflow_shots; vault), GT-time, GT-trace, GT-deny, the card and planet arms of GT-bench, a device.

`surface` against `c2d2b4446`: the twenty old libraries are equal; everything new is under `cartalith_render` (`surface.list`).

## GT-lod's times

`lod_times.txt`: the parent, the step and a byte-identical copy of the parent, by turns, six rounds, two other lanes on the PC. The digest is `4b3500e86d805ddb` in all 18 runs.
Over 30 views the step's median is 1.6 % below the parent (from -5.8 to +4.2 %), the copy's 2.2 % above it (from -1.9 to +6.0 %). No loss shows, so no `#[inline]` was added.

## Mutants

`mutants.txt`. Caught in every family: render 2, volcano look 2, pack 1 and its imported colours 1, print 2, export stream 1, export options 1. The four guards that read the moved
files by crate or path are red too: the rock column test, `std_maths_ban`, `crate_layering`, `layering`'s include rule.

**Two mutants of `pack.rs` stay green**, and did before the move, since the tests are the same: `slope_at` reading one side only (it decides the wetland mask of the
feature icons), and `sample_bilinear` half a texel off. No test in `render_it` sees either.

## For the next steps

- `tiff` and `jpeg-encoder` have no use left in `cartalith-godot`'s own code but stay in its `Cargo.toml`: T3-d gives the codecs to the render crate alone.
- Many `allow(dead_code)` in `render.rs` do nothing on public items. They were left; taking them out is not a move.
- `lib.rs`'s ceiling in `layering.rs` came down with the files; a step merged beside this one has to add the two changes up.

## Independent check (2026-12-29, on `f854e477b`): PASS

Parent for tests and mutants: `c2d2b4446`. Nothing in the code was changed.

- **Moves.** `move_check` green again on the five commits; no `moved a => b` line stands in any list. By hand: no `use` widened, no `#[macro_use]`,
  the moved files are exact renames, the two prose commits change only comments, attributes and the two line ceilings. All 77 widened items are
  asked for by the compiler: each taken back to `pub(crate)`, `cargo check --tests` of both crates demanded every one.
- **Crate.** No `godot` in its tree; normal dependencies inside the target list; no profile or per-crate opt-level anywhere changed; the features
  `cargo tree` resolves for the library and the workspace differ by the new line alone; no `cfg`, `env!` or log call changed meaning.
- **Merge `3c44192c5`.** No added line of either parent is missing; only `names.list` was resolved, with both sides.
- **Tests.** `c2d2b4446` run here: 7,500 passed, 0 failed, 259 ignored; the step 7,439, 0, 259. The difference is 61 names, each run in
  `cartalith_godot` and in its `render_it` before and once in `cartalith_render` now; none lost or new, the ignored set equal, the test functions
  token-equal. `par` and `gold` records taken again (`71f6bd0ea`).
- **Gates.** names, trace, deny, bench, bench-gpu, bench-planet green. GT-frame: the other 19 cells, all PASS (`func_shape` too).
- **Mutants**, one replacement each, taken back. Red (12): levels gamma not inverted; `area_downscale` colour not weighted by alpha; marker raster
  over the native art; scale bar 1/2.5/5; half-cover point at 1500 mm; P3 BigTIFF not refused; format name case-sensitive; playa edge 0.3 to 0.2;
  a short export accepted; the render crate takes `godot`; a platform sine in an unlisted function; and the builder's half-texel sprite sample (below).
  Green, on the step and on the parent alike, so older gaps: `pack::slope_at` reading one side (the builder's); `coast_edge_fall`'s depth fade from
  50 to 80 m (`render.rs`); `SRGB_CHRM`'s white x off by 0.001 (`colour_import.rs`).

**Findings, none of which stops the merge**

1. The "Mutants" paragraph above is wrong about `sample_bilinear`: its filter `pack_` ran 25 tests. With both `- 0.5` gone, the whole `render_it` is
   red on the step and on the parent (`feature_icon_overlay::the_baked_path_is_byte_identical_to_the_pre_split_compositor`). The builder's exact
   replacement is not recorded. The `slope_at` gap is real.
2. Stale prose: `render.rs`, the doc above `pub use cartalith_civ::water` (says `tests/render_it` compiles the file; its `allow(unused_imports)` has
   no use now). Paths under `cartalith-godot/tests/render_it` in `cartalith-civ/tests/civ_it/volcano_cx_bars.rs`, `cartalith-engine/src/lib.rs`,
   `cartalith-spatial/src/colour_paint/fill.rs`, `cartalith-terrain/src/amplify.rs`. `cartalith-render/src/lib.rs`: `cartalith-godot` also runs its
   own unit tests without Godot. `cartalith-render/Cargo.toml`: `cartalith-godot` no longer uses `tiff` or `jpeg-encoder` itself.
3. `frames.txt` holds a FAIL row for `ctxphone`, a cell that had not run, and `civilcensus` twice.

**Not run:** GT-time, a device, and the gates not named here (lint, layer, has, android, export, lod, info, base, coast, switch, save, world,
save-app, func, surface: the builder's results stand). The 21 cells the builder ran were not run again.

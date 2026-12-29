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

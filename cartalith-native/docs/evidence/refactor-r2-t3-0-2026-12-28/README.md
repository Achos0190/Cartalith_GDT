# T3-0: the seams cut in place (2026-12-28)

R2 step T3-0 (`REFACTOR_PLAN.md`, §3.5 and §4.3). Branch `r2-t30` from `5fa049aca` (X1, T1, T2-b, T2-f, T7-a, T9 merged), worktree `C:/cw/fx08c`.
No behaviour changes: the Godot-free half of a file that T3 has to split now stands in a file of its own beside it, so that T3 moves whole files.

| | Commit | What | `move_check` |
|---|---|---|---|
| 1 | `875f5a7c3` | GT-lod reads the tiles on both sides of a planet's seam; tests and records only (`seam.txt`) | not a move |
| 2 | `64b91fd1e` | `river_stroke.rs`'s geometry and its tests to `river_stroke_core.rs` | green, `move-1.list`: 142 items moved, none changed |
| 3 | `b01753ea9` | `export_raster.rs`'s Godot-free half and its tests, and `bake_bridge::human_bytes`, to `export_raster_core.rs` | green, `move-2.list`: 137 items moved, none changed |
| 4 | `a966d6710` | the callers name the new files; the prose too | green, `move-3.list`; `renames.txt` |

## What stands where

| File | Holds | Goes |
|---|---|---|
| `river_stroke_core.rs` | the stroke's geometry, the visibility and width laws, the two rasters | to render, T3-b |
| `river_stroke.rs` | its 19 `#[func]`s; passes the core's names on (`pub(crate) use`) for the files that stay: `lib.rs`, `bank_site.rs`, `label_bridge/line.rs` | stays |
| `export_raster_core.rs` | the widths and memory budgets, the file-size model, `ExportRiverSource`, `export_river_inputs`, `with_export_rivers`, `bake_crop`, the PNG encoder, the tile writer, `human_bytes` | to render, T3-d |
| `export_raster.rs` | its 18 `#[func]`s, what they read from the session, the refusals, `AtlasFields`. Passes nothing on | stays |

**The band export needed no cut**: `export_stream::export_banded` and `render::bake_export_band` have no Godot in them already.

**Left, with the reason**
- `AtlasFields` and its test, in `export_raster.rs`. `build` calls `map_river_network` and `civ_river_network` of `lib.rs`, which go at T2-d, and the water call
  that T2-a changes now. It has no Godot in it; T3-d takes it out after both.
- The composition in `WorldGen::export_render_with`. It reads the session in some twenty places, so it does not move verbatim, and §4.3 does not list it. GT-export still copies it;
  a step that touches it owes `tools/live.sh`.

## The tests that read source text

One region marker changed: `the_export_methods_never_reread_the_sessions_look` ended its third region at `struct ExportRiverInputs`, which left the file; it ends at `fn fail(`, the
next function, now. The `impl` it guards is the same, byte for byte (`sha256` `6f2624b8...` on `5fa049aca` and on `b01753ea9`); only the doc comment after it is another. The other readers (`rock_column_tests`, `volcano_wire_tests`, `std_maths_ban`, `layering`) find what they read where it
stands: two rows of `std_maths_ban` name the new files. `tools/mutants.py`: ten mutants, ten red, the control green (`mutants.txt`): five
in the regions of `export_raster.rs`, five in bodies that moved.

## Gates

On `a966d6710`, the last commit that touches code, against RR-1's records (`gates.txt`).

| Gate | Result |
|---|---|
| `move_check`, a list a commit | green three times (`move-N.list`, `move-N.out.txt`) |
| the callers' commit | with the renames undone, the code of its 29 Rust files is equal token for token but for `use` lines (`renames.txt`) |
| surface | equal, 21,888 lines, `surface.list` empty |
| GT-par, GT-gold | 7,725 passed, 0 failed, 259 ignored; doc tests 1 / 0 / 2. The base is green: X1's and T2-f's tests are in it, no new test here |
| test names | equal, through the new lines of `names.list` |
| GT-layer | 13 and 2; the pins of the two old files fell, those of the new files hold the same lines |
| GT-lint | equal to the list |
| GT-bench, base, world, save (io and app), switch, info, trace, func, has, android | equal |
| GT-export | equal, three digests |
| GT-lod | equal to the record of commit 1, three processes. Times, six runs by turns: +0.9 % in the middle, the runs of each side 3 to 9 % apart (`lod_times.txt`); nothing crossed a crate |
| **live exports** | `tools/live.sh`: `_exportoptions_probe.gd` and `t30_live_probe.gd` (tiles, Display P3, JPEG, PDF, height map, previews, atlas, snapshot, overlay session; a region and a planet), headless, on `5fa049aca`'s library and on the step's: **76 files, 491 MB, all equal byte for byte** (`live.txt`) |
| GT-frame | 19 of 40 cells, those that show rivers and exports: all pass; the 11 byte frames of `viewerframe` and `declutter` hash for hash (`frames.txt`) |

**Not run:** the other 21 cells of GT-frame, GT-coast, GT-deny, the card and planet arms of GT-bench, GT-time (no function crossed a crate), a device.

**Found, not touched:** `_exportoptions_probe.gd` fails two of its checks on the parent and on the step alike: it expects the export's bare size, and since Ruling LA (a) the
plate frame stands around it (2,106 x 1,369 for 2,048 x 1,311). Its banded and its whole 16K picture are equal pixel for pixel.

## For the merge

T2-a (`r2-t2a` lane, `C:/cw/pile`) edits `layering.rs`, `lib.rs`, `render.rs` and `std_maths_ban.rs` too: take both sides, then measure the pins of `lib.rs` and `render.rs` again
(`LAYERING_PRINT=1`). A change that another branch makes in `export_raster.rs` or `river_stroke.rs` may belong in the `_core` file now.

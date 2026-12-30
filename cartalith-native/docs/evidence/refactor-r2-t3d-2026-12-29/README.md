# T3-d: the export's Godot-free code in `cartalith-render` (2026-12-29)

R2 step T3-d (`REFACTOR_PLAN.md` §4.1, §4.3). Branch `r2-t3d` from `19cc72c1a`, worktree `C:/cw/exitc`. A move: no value, output byte or behaviour changes.

| | Commit | What | `move_check` |
|---|---|---|---|
| 1 | `0e6f5a239` | in place, the seams (below) | green, `move-1.list` |
| 2 | `fdee4c4cc` | three files to the crate, byte for byte (git: three renames at 100 %), and `AtlasFields` cut out of `export_raster.rs` | green, `move-2.list` |
| 3 | `3b25e3c2d` | prose, and GT-export's command: it runs with `-p cartalith-render` | green, `move-3.list` |
| 4 | `dc72eea97` | `lib.rs` passes `river_stroke_core` on no longer: no file read that name there any more | green, `move-4.list` |
| 5 | `aae558ceb` | `export_raster.rs`: the print sheet's legend before the test module, the same lines | not a move |
| 6 | `482d1e65e` | rule 7 of `layering.rs` is on; `png` and `moxcms` are `cartalith-godot`'s for tests only | not a move |
| 7 | `762131587` | the scan of `layering.rs` names every file it must find (added by the coordinator after T3-c's check) | not a move |

## What stands where

`cartalith-render`: `export_session` (the overlay export, band by band), `export_raster_core` (the rivers of an export, the crop, the PNG encoder, the tile writer, the size model),
`atlas_fields` (`AtlasFields` and its test, 180 lines as they were); as a unit test module `export_digest` (GT-export).

`cartalith-godot`: `export_raster.rs` with its 18 `#[func]`s, the option parsing, `impl ExportRiverSource for WorldGen`, the legend, and the test that reads that file's own source.
`lib.rs` passes the three names on. No `#[func]` moved, and none changed its order.

**Where `AtlasFields` went, and why whole.** `build` reads `WorldState`, the parameters and lower crates; the highest are `map_river_network` and `civ_river_network` of
`cartalith_civ::pipeline`. The graph lets the renderer name the civ crate (§4.1; rank 7 over 6), so nothing had to be cut and no half stayed behind.

**The seams (commit 1).** 16 items of `export_raster_core.rs` were `pub(crate)` and are `pub`, each because `export_raster.rs` calls it from the other crate; so are `AtlasFields`, its seven
fields and `build`. The two river networks are named by their crate. Nothing else changed.

**`gate_world.rs` is read by one crate again**: its `#[path]` include and both `#[allow(dead_code)]` are gone.

**The export's `fans` input** is as it was: dead in the app, and kept (decided).

**Codecs.** `tiff` and `jpeg-encoder` left `cartalith-godot/Cargo.toml`; their reasons stand word for word in `cartalith-render`'s, with the same version and features. `Cargo.lock` lost two
lines and gained none. `png` and `moxcms` had only tests as readers left, so they are dev-dependencies, and **rule 7 of `layering.rs` ("only `cartalith-render` depends on the export codecs")
is enforced**; the plan has it go on with this step. A dev-dependency is let through.

**Guards.** `layering.rs`: the rows of `export_digest.rs` (436), `export_raster_core.rs` (2765) and `export_session.rs` (2129) are gone, `export_raster.rs` 306 to 126, `lib.rs` 3844 to 3829. One
row rose: **`rock_column_tests.rs` 170 to 171**, because its table has a row more (`atlas_fields.rs` makes the call `export_raster.rs` made).
`std_maths_ban` reads the file where it stands.

**The scan of `layering.rs`.** Its floor of 70 files (T3-c) let a walk through that skipped every subfolder. Now `unscanned` names each file that has a row in `GODOT_FREE_CEILING` and was not
read, and the floor, `GODOT_FILES`, is the 116 files that stand. A step that takes a file out of the crate takes its row out and lowers the number by that file.

## Panics and threads

`export_session.rs` is the parent's file byte for byte: its two threads (the one that renders the terrain, and `cartalith-export-close`), their names, the channel and the cancel flag are the same.
A panic of the closer still ends in the answer "the export closer panicked", through its `join`. Nothing here uses `catch_unwind`, on the parent or now, and no text or thread name holds the module's
path. The `#[func]`s that call these files did not change.

## Live exports, parent against step

| | |
|---|---|
| T3-0's set (`live-old.txt`) | a region and a planet: tiles, looks, Display P3, JPEG, BigTIFF, PDF, height map, previews, atlas, snapshot, overlay session, 16K by bands. **76 files, 491 MB, all equal** |
| new here (`live-new.txt`, `tools/live2.py`, `tools/t3d_live_probe.gd`) | the overlay session at 16384 px in five bands of 2296 rows, on a region and on a planet across its seam; PNG, BigTIFF, Display P3, JPEG at quality 70 under another look, an A3 print sheet with its legend. **17 files, all equal** |
| the shell's own export, windowed (`live-overlay.txt`, `tools/overlay.py`) | `_exportoverlay_probe`: the labels, icons, roads, town plans and territory of the real map, in one tile and in 1000 px tiles, with and without borders, and an adjustment stack. **6 files, all equal**, and 119 answer lines alike but for their times |
| Cancel | at once, after a band and before the close, for PNG, BigTIFF and JPEG: the same answer, one temporary file while it runs, none after; and the shell's Cancel in the overlay probe |
| a path that cannot be written | a file where a folder should be, a folder where the file should be, a name Windows refuses, a read-only file; for raster, tiles, image (three formats), session (three), height map, snapshot, print sheet, atlas and previews: the same text, and no file left |

The channel atlas has no legend and no labels in this app: the print sheet carries the legend, the overlay session the labels. Both are above.
A first run of the new set, the parent against itself, was not equal: a temporary file's name holds the process id, and a session refuses to start while a cancelled one still renders. The probe
now waits, and the id is cut out.

## Gates

From `gates.txt`; `--parent 19cc72c1a`. The engine gates ran on `aae558ceb`. The two commits after it touch a test and one manifest table; on `762131587` ran
par, gold, `save-app`, `func`, and again names, lint, layer, deny, android, has and surface.

| | |
|---|---|
| green, equal to the records | names, layer, lint, par, gold, bench, base, world, trace, coast, switch, save, export, lod, info, deny, has, android, surface, save-app, func |
| GT-export, with `-p cartalith-render` | `f6dac009c2e44602`, `0ef0dc37d036bde2`, `fb343df8d21a5e29`: the three of before |
| full suite | **7,386 passed, 0 failed**, 226 ignored (`par` and `gold`, both records written anew). Three more than the 7,383 of before, all of the older-land warning (Ruling LC item 78), in `rules_question::tests`: `a_removed_land_rule_held_off_is_older_land`, `land_without_the_newest_record_is_older`, `the_older_land_is_remembered_until_a_generate` |
| tests | 74 change program, from `cartalith-godot`'s library to `cartalith-render`'s: `export_session` 35, `export_raster_core` 37, the harness, and the atlas test, which has a new path (`names.list`). None lost |
| lint | 970 findings, the list as it was. The first run found one more: the print sheet's legend stood behind a test module once `AtlasFields` was gone; commit 5 |
| surface | every new line stands under `surface.list`'s three |
| screen | nine cells, `--rust-step` against `rr_ref/gui2` (`frames.txt`): `exportdialog` and `declutter` on three forms, `viewerframe` desktop, `plateframe` desktop and phone. All pass |

## Mutants

`mutants.txt`, ten at the seams, in an exported copy; seven red:

| mutant | |
|---|---|
| the atlas' water without the forced lakes | red, the atlas test in its new place |
| the atlas' rock not the open civilisation's | red, `rock_column_tests`, which reads `atlas_fields.rs` from the other crate |
| an export's fans dropped in `export_river_inputs` | red, two tests |
| a new session does not wait for the one that still renders | red: the test never ends |
| a second copy of `export_session.rs` in `cartalith-godot` | red, the ratchet |
| `tiff` back in `cartalith-godot`'s dependencies | red, rule 7 |
| `std_maths_ban` looks in the old place | red |
| the atlas' water access by the rebuilt river network where the map's is asked for | **green, on the parent too** |
| the text for a closer that panicked | **green, on the parent too** |
| the tile manifest's width when the picture is narrower than a tile | **green, on the parent too** |

`scan_mutants.txt`, the scan of `layering.rs`: a walk that skips the subfolders (101 of 116 files), one that stops after 100 files and one that stops a single file early. Each is red with both
guards, with the rows alone and with the floor alone; the unchanged walk is green in all three.

## Times and memory

Release libraries of `19cc72c1a` and `dc72eea97` (what came after moved one block of lines and touched tests), one process a run, a region of 1024 x 656 cells, 8 rounds of parent, step and an
identical copy of the parent in turning order (`times.txt`, `tools/timing.py`). A round beside another lane's compiler did not count: one of nine.

The parent's release library: an edit of commit 1 reached the worktree while it was being built. The compiler had read and checked the whole crate before that (its ten warnings, which need that, were
printed at 21:30:35, the edit was made at 21:32:24), so the library is the parent's; the debug library, which the live exports used, was built before any edit.

| 8192 px | parent, median | step, by pairs | slower in | the identical copy, by pairs |
|---|---|---|---|---|
| raster PNG | 3,383 ms | **+1.2 %** | 8 of 8 | +0.2 % |
| `export_image` PNG | 3,398 ms | +0.6 % | 6 of 8 | -0.2 % |
| BigTIFF | 5,091 ms | +0.9 % | 7 of 8 | 0.0 % |
| JPEG | 3,604 ms | +0.8 % | 6 of 8 | -0.4 % |
| overlay session | 3,505 ms | +1.1 % | 8 of 8 | 0.0 % |
| atlas (1024 x 656) | 185 ms | +1.0 % | 6 of 8 | +0.3 % |
| processor time of the whole run | 260 s | +1.1 % | 8 of 8 | +0.2 % |

**The step is about 1 % slower, and that is not noise**: the copy is not. It is a tenth of what stops a step (Ruling LC item 77). The code is the same text, so the compiler probably lays it out otherwise; not looked into.

| peak working set, 16384 px, three runs each (`memory.txt`) | parent | step | copy |
|---|---|---|---|
| in one piece (`export_raster_png`) | 4,031 to 4,039 MB | 4,024 to 4,054 MB | 4,026 to 4,056 MB |
| band by band (`export_image`) | 1,226 to 1,232 MB | 1,229 to 1,233 MB | 1,230 to 1,233 MB |

Committed memory differs by about 3 MB at most between any two runs of a kind: the same.

## For the next steps

- **T3-f:** `cartalith-godot`'s `lib.rs` has no `#[path]` include of a renderer's test file left but for `date_line_cone.rs` (T3-c). GT-lod, GT-info and GT-export all stand in `cartalith-render`.
- **T5:** `export_raster.rs` is glue: `PreparedExport`, `export_options_from` and `print_sheet_legend` take Godot types or `WorldGen`. `impl ExportRiverSource for WorldGen` is the seam a
  `WorldSession` would take over; its `fans_under` reaches no file, and only a text test sees it.
- **Every step that takes files out of `cartalith-godot`** lowers `GODOT_FILES` in `layering.rs` by what it took. Rule 8 is the only rule still pending.
- `cargo doc`: the links in the head of a moved file are shown unresolved when `lib.rs` has a doc comment on its `mod` line too (rustdoc reads both from `lib.rs`). The same for T3-a's to T3-c's files; no gate reads it.

**Not run:** the 31 other screen cells (`regenflow` among them, red since RR-5), GT-time, the card and planet arms of GT-bench, a device.

## Independent check (2026-12-30, on `a5a7188a5`): PASS

By an agent that built none of it, against the parent `19cc72c1a`. No product code changed; its scripts stayed in its scratch folder. No finding against the step.

**Findings, none of them the step's fault**

1. **The unit tests of the moved files see little of the tile export, the answers and the atlas.** Seven of twelve own mutants stay green on the step **and on the parent**: a session's answer with width and height
   swapped, every tile of a row holding the first column, the manifest's rows and columns swapped, the stroke law on the smaller cell side, the atlas' lead map holding the silver, its soil slope without the world
   wrap, and a session without rivers keeping the painted river. The last cannot be reached from the app (`export_river_inputs` gives no paint without rivers; its live files are equal). The other six change the
   live exports below, so the check that covers them today is a live comparison, not a test.
2. **The shared target had gone stale.** `exitc-target` held a renderer library built from the parent's tree after the gates of the build. Cargo took it for fresh, because the worktree's files were older, and
   `cargo build -p cartalith-godot` failed (E0432). After a `touch` of the step's files it builds clean. One target folder must not serve two source trees.
3. Eleven ceilings of `layering.rs` that this step did not touch have 280 lines of slack (`paint_bridge.rs` 2,350 of 2,411, `gen_watch.rs` 181 of 216, `civ_tools_bridge.rs` 966 of 997). `religion_layer_bridge.rs` has
   no row, so the scan misses it only by the count 116, not by name.

**The code.** Token by token: `export_digest.rs` and `export_session.rs` equal byte for byte; `export_raster_core.rs` differs in 16 `pub(crate)` made `pub`; `AtlasFields` in `pub` and two paths. All 17 public names of
`export_raster_core`, and every public field of `AtlasFields`, are used by `cartalith-godot`: nothing wider than needed. No `cfg` on a target, no caught panic and no static moved. `cargo tree` of `cartalith-godot`
without dev-dependencies, with features: the same 197 lines for Windows, 189 for Android; `png` and `moxcms` are named there only in tests, and the library builds without them for both.

**Live exports**, debug libraries of parent and step, every file and every answer compared:

| | |
|---|---|
| five worlds, headless | seed 777 (1,850 km, 900 x 560), a planet (seed 4242, 640 x 320), a tall one (seed 31, 300 x 520), an opened project, an opened HTML export: **290 files, 1.1 GB, 1,008 answer lines, equal** |
| a wide one, 16384 px in six bands | sessions in BigTIFF, JPEG in Display P3 and PNG in Display P3, and one `export_image`: 4 files, 497 MB, equal |
| what they hold | four looks and own ramp and light, JPEG quality 1 to 100, with and without rivers and paint, 1024 px tiles with their manifest (twice, over the first), the 16-bit height map, crops, layer previews, the atlas, print sheets on A4, A3 and Letter, overlay sessions in split tiles, 18 refused options |
| the shell's own export, windowed | labels, borders, coast, legend, in PNG, PNG in Display P3, BigTIFF, JPEG and a PDF sheet: 5 files equal; Cancel at two moments in three formats: the older file stays, nothing beside it |
| a target that cannot be written | over an older, longer file; held open by another program (os error 33 and 5); a write that fails midway, for each format and each way out: the same words, the older file kept, no stray `.tmp` |

There is no transparent export to compare, and only the height map has 16 bits. A full disk was not made: a locked range of the temporary file stood in for it.

**`layering.rs`.** 15 own mutants, all red: rule 7 (a codec under a target table, renamed, as a build dependency, optional, in a table of its own, gone from the renderer, the rule turned round), the scan (a folder or a
file skipped, the row-less file skipped, a row without its file) and the ratchet (one item, one line, a file come back). Own count: 116 files, 115 rows, 76,638 lines, no file above its row. `rock_column_tests.rs`
170 to 171 is justified: its table names one real call more, `civ_lithology`'s, which stands in a file of its own now.

**Records.** 7,565 `#[test]`s in the source on both sides, 227 ignored, no name or attribute differs; 74 changed file (37, 35, 1, 1) and with it program. The three tests over the old record are RR-5's older-land warning, in the parent already.

**Gates, own run:** the 16 without a window OK: `names layer lint par world trace coast switch save export lod info deny has android surface` (`par` 7,386 passed, 0 failed, 226 ignored). Windowed: `save-app` and `func` OK (`func` was refused once, because this check's own mutants had made the sources younger than the library; built again, it passed).

**Screen cells**, against `rr_ref/gui2`: `vault desktop`, `view3d_quadtree desktop`, `packclip desktop`, `viewkeep desktop`, `fgui2_walk tablet`, `newworld_sync phone`: **6 of 6 PASS**. One picture of
`view3d_quadtree`, taken in motion, differs; the gate counts it as information.

**Mutants.** 12 own ones in the moved code: 5 red, 7 green, the same on the parent (finding 1); all put back.

**Time.** The cause is code layout, not a lost inline. Linker maps of both release libraries: 17,728 functions have the same size and the same code but for addresses, among them `land_color`, `vnoise`, `pixel_at`,
`finish_px`, `bake_export_band`, `write_png` and both compressors. Of the per-pixel functions only `BakeFields::land_px` differs, by 16 bytes (6,736 to 6,752), and it did not move; it and its neighbours stand
at other addresses (`vnoise`, `pixel_at`, `finish_px` too). `bake_crop` is now a function of its own, called once a picture. That `land_px` or its place makes the 1 % is likely, not measured. Nothing to tune.

**Not run:** `factionhub phone` (planned; it waited for the window behind other lanes, and flickers anyway), the other screen cells, GT-time, a time measurement of its own, a full disk, a device.

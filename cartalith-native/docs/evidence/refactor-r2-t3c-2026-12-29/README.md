# T3-c: the zoom tiles in `cartalith-render` (2026-12-29)

R2 step T3-c (`REFACTOR_PLAN.md` §4.1, §4.3). Branch `r2-t3c` from `5cf75ffe9`, worktree `C:/cw/fx08c`. A move: no value, output byte or behaviour changes.

| | Commit | What | `move_check` |
|---|---|---|---|
| 1 | `2ffcddc97` | in place, the seams (below) | green, `move-1.list` |
| 2 | `61f0dd1e1` | in place: the four spans of `lod_worker.rs` name their trace target | green, `move-2.list` |
| 3 | `29672e009` | the six files to the crate, byte for byte (git: six renames at 100 %) | green, `move-3.list` |
| 4 | `f7b2c4ae3` | prose, and the gates' commands: GT-lod and GT-info run with `-p cartalith-render` | green, `move-4.list` |
| 5 | `ceea48f37` | the lists and their runs; `names.list` | not a move |
| 6 | `282dab361` | one doc link and one test comment | comments only |
| 7 | `4d6235c4b` | `names.list` in one count, `clippy_list.tsv` four lines shorter | not a move |

## What stands where

`cartalith-render`: `lod_bridge`, `lod_worker`, `info_tile`; as unit test modules `lod_tile_bench` (GT-lod), `info_tile_digest` (GT-info) and `gate_world`; new, cut out of
`cartalith-godot`: `tile_detail` (the detail statistic) and `render::session_npr`. New dependencies: `tracing` (the worker's spans) and, for tests, `zip`; both stand in the workspace already.

`cartalith-godot`'s `lib.rs` passes `lod_bridge`, `lod_worker` and `info_tile` on under their old names. No `#[func]` moved, and none changed its order.

**What the six files read.** None names a Godot type. All they read stood in `cartalith-render` or below, but for four things, each cut in commit 1:

| read | by | cut |
|---|---|---|
| `lod_sweep::detail_per_pixel`, `mapsharp_lum` | one test of `lod_bridge` | `tile_detail.rs` in the crate; `lod_sweep.rs` (`#[func]`s) reads it there |
| `session_npr` in `lib.rs` | `lod_tile_bench` | beside `Npr` in `render.rs` |
| `seam_wiring_tests::cone_over_the_line` | tests of both sides | one file, `cartalith-render/tests/support/date_line_cone.rs`, by `#[path]` in both |
| `crate::params`, `sea_live_bridge::water_bodies_at`, `sample_bridge` | the harnesses | the names of the crates they stand in |

**`gate_world.rs` is one file read by two crates**: `export_digest.rs` (GT-export) stays until T3-d and compiles it by `#[path]`, as T3-a and T3-b did for shared test code. Each side uses a part, hence one
`#[allow(dead_code)]` with its reason on each `mod` line.

**The trace.** `tracing` names a span after the module it stands in, and the opt-in trace file writes that name. Without commit 2 the move would have changed `cartalith_godot::lod_worker` in it.

**Guards.** `layering.rs`: six rows gone; `lib.rs` 3850 to 3844 lines; the floor of its own scan 120 to 70 files, because 119 are left and §4.1 leaves 70 in `godot`. `std_maths_ban` reads the two files where they stand.

## Threads

`lod_worker.rs` is the parent's file but for the four span names, so start, cancel, order and end are the same code: `pool` starts the threads on first use; `spawn_tracked` counts
a job in `LIVE_JOBS`; a landing tile is dropped when `generation` moved on; `take_ready` hands out from the front; `shutdown_jobs`, then `shutdown_pool`, are called by
`on_stage_deinit` in `cartalith-godot`'s `lib.rs`, whose lines did not change. Both statics exist once: the library is linked once.

## Gates

From `gates.txt`; `--parent 5cf75ffe9`. The code is the same in every run: the commits after `282dab361` hold records and texts only.

| | |
|---|---|
| green, equal to the records | names, layer, lint, par, gold, bench, base, world, trace, coast, switch, save, export, lod, info, deny, has, android, surface, save-app, func |
| GT-lod | `4b3500e86d805ddb` over 324 tiles, in three processes |
| GT-info | `6a1dcb2133c099f2` and `48d99273bbd7034f` |
| full suite | 7,383 passed, 0 failed (`par` and `gold`), as recorded |
| tests | 97 change program, from `cartalith-godot`'s library to `cartalith-render`'s: `lod_bridge` 48, `lod_worker` 39, `info_tile` 8, the two harnesses. None lost, none new, every name as before (`names.list`) |
| lint | 970 findings, four fewer: `level_for_zoom`, `synthesize_pyramid_masks`, `synthesize_tile_rgba_rivers` and `LodSnapshot::render_pyramid_masks` were "never used". Only tests call them, before and after; in a library they are public and the compiler is silent |
| surface | 257 new lines, all under `surface.list`'s five; one function "changed" by the source line of an attribute |
| screen | 15 of 40 cells, `--rust-step` against `rr_ref/gui2` (`frames.txt`): eleven pass, the four `regenflow` cells are red for their saves alone. In all 34 saves `params.json` lacks exactly RR-5's 34 keys; no other key or value differs. Their pictures are reported, not gated; the largest difference (`tablet_2_waiting_list_refused`, 24,922 pixels) is the one RR-5's run had |

## Tiles while the map moves

Windowed, OpenGL, the step's library and the parent's (`probes.txt`).

| probe | what it does | step | parent |
|---|---|---|---|
| `_lodredrop` | a dropped tile is asked for again | 9 of 9 | 9 of 9 |
| `_sculptlodcache` | sculpts while tiles stand | pass, 29 | pass, 29 |
| `_tracepref` | zooms with the trace on; the file names `cartalith_godot::lod_worker` | pass, 15 | pass, 15; the same 7 records |
| `_d6async` | cold entry, pan away and back, tier change, 2048 x 1311 | 1 of 28 red | the same one, three runs each |
| `_infotiles` | every layer deep, layer changes in flight | 4 red | the same four, same figures |
| `_glaciallodkey` | regenerates with and without ice, tiles rebuilt | 2 of 16 red | the same two, same figures |
| `regenflow` (screen cells) | regenerates in 2D and 3D | pass, 4 cells | the record |
| `view3d_quadtree` (screen cell) | flies the 3D view, tiles in flight | pass | the record |

The three red probes are older than this step. `_d6async`: with EF-9 off, panning back draws 3 to 6 tiles anew where the probe wants none.
`exit_check.py` (one headless run): PASS, the library stayed mapped until the process ended.

## Mutants

`mutants.txt`: 13, eight red (three of them the guards that read source files). Five are green and green on the parent too: a tile of the world before is accepted on landing; `take_ready` hands out
last first; `shutdown_pool` does not join its threads; an information tile's slope without its pixel pitch (GT-info's digests see it, no unit test); the name in the trace. One line in `OUTSTANDING_WORK.md`.

## Times

`lod_times.txt`: GT-lod's 30 views by turns. The digest is `4b3500e86d805ddb` in all 41 runs. No compiler ran, but two old headless Godot runs of another lane and, most of the
time, one of its windows did (its runner does not read `.quiet_wanted`), so the machine was not wholly quiet.

| against the parent `5cf75ffe9` | median of the views | range of the views | slower views | sum of the views, median of the rounds |
|---|---|---|---|---|
| release, 8 rounds: **step** | **0.0 %** | -3.3 to +5.6 % | 11 | +1.7 % |
| release: identical copy | 0.0 % | -2.7 to +2.2 % | 12 | +2.7 % |
| release: `1a72dfa8b` (before T3-b) | -1.7 % | -4.3 to +0.5 % | 2 | -0.4 % |
| debug, 3 rounds: **step** | **-4.2 %** | -8.9 to +0.9 % | 1 | -4.1 % |
| debug: identical copy | -0.5 % | -6.9 to +9.5 % | 13 | +2.5 % |

- **Release: the step costs nothing and cures nothing.** T3-b's small loss is still there: against `1a72dfa8b` the step's median is +1.8 %, slower in 24 of 30 views, about 0.1 ms a tile. So the crate
  border was not its cause, or not the only one. Far from OG-7's 10 %.
- **Debug: about 4 % faster**, in 27 of 30 views (two equal, one slower): caller and callee are in one crate again.
- The step's release program was built at `ceea48f37`; only two comments changed since. It stands in another test program than the parent's (`cartalith_render` for `cartalith_godot`); the app's own library was not timed.

## For the next steps

- **T3-d** moves `export_digest.rs`: then `mod gate_world` with its `#[path]` leaves `cartalith-godot`'s `lib.rs`, and the `#[allow(dead_code)]` goes from both `mod` lines. GT-export's `-p` changes with it.
  `tiff` and `jpeg-encoder` in `cartalith-godot/Cargo.toml` have no use left there.
- **T3-d:** `lib.rs` stands at 3844 lines without Godot in `layering.rs`; the scan's floor is 70 files.
- **R3:** the four functions of the lint row have only tests as callers.
- `date_line_cone.rs` is one file for the unit tests of two crates; `seam_wiring_tests.rs` is the reader left in `cartalith-godot`.

**Not run:** the 25 other screen cells, GT-time, the card and planet arms of GT-bench, a device.

## Independent check

2026-12-29, another agent, with its own scripts and tests. Step `5cf75ffe9..a4cd344a5` against its parent; gates and screens on the tip `19cc72c1a`. **PASS: no change of behaviour found.** Nothing was mended.

**Findings, by weight**

1. **The floor of `layering.rs`'s scan is too loose (this step's).** With 70, a walk that no longer enters subfolders (104 of the 119 files) stays green, and so does one that stops at 70 files; the parent's
   floor of 120 was red for the first (111 files there). 69 files, or none, is red. The tightest honest floor is **119**, today's count: one missed file is red, the whole tree green (both run). It must then fall with
   each step, as the ceilings do. Better: red when a file with a row in `GODOT_FREE_CEILING` was not scanned; those rows are edited by each step anyway. The floor's reason, "§4.1 leaves 70 in `godot`": counted here, 73.
2. **A 3D tile of the look before can be shown (old, `0ece9a3af`, 2026-11-13).** `LodWorker::prepare` empties the queues of the map and information tiles, not `relief_ready`, though the field's comment says it
   is cleared wherever those are. After a change of look a finished relief tile of the old look is handed out, and `view3d_quadtree.gd::_drain` keeps it without asking whose it is. A new world is safe: `lib.rs` calls
   `invalidate`, which clears it. Shown on the worker, on parent and step alike; not provoked in the app. Clearing the two relief fields in `prepare` ends it (tried in a scratch copy).
3. **`_d6async` is red for a real, small fault of the app (old).** `viewport_host.gd::_apply_lod_tiles` parks the 32 tiles of the view it leaves before it takes back the 18 it wants; the cache holds 35, so the wanted
   ones, the oldest, are thrown out and drawn anew. The picture is right, the work is wasted. With the two in the other order the probe is green, 28 of 28.
4. **A panic in a tile's job keeps its slot (old).** The tile is dropped and the app goes on, but its id stays in `in_flight` until the next `prepare` of another key or `invalidate`: one place fewer under the cap, and the tile
   is not asked for again. After a panic in the snapshot's build that key stays "building"; another key works.

**The other two red probes are stale.** `_glaciallodkey` moves `passes.glacial_snowline`, which the drawn glacier no longer reads since `glacier_ela_draw` (`d27a8a7be`, Ruling JQ); with that switch off it is green, 16 of 16.
`_infotiles` moves the camera before it zooms, where the view cannot move, so it looks at cell (95, 96) and not at the (62, 23) it chose; and its thresholds want a place where rain and rock vary. At (180, 130), moved after the zoom, it is green.

**The five old gaps are as old as said** (`c74a1503f` twice, `14a7a7a3e`, `91afe5f77`, `6384e6873`): each survives on the parent and on the step. A sixth of the same kind: the information tiles' own check of the generation.
Two tests would close the two that could show a wrong tile; both were tried and turn the mutant red:
- wrong world: ask for tiles of world A, `prepare` world B while they run, wait, and assert that every tile taken equals B's `render_tile` (the same for an information tile, which was not tried);
- order: let six tiles land one at a time and assert that `take_ready` gives them in that order.

**What was run**

| what | result |
|---|---|
| Code, token by token, comments at their items | equal but for the listed paths, `pub`, and four `target:`; no crate attribute, lint, feature, `cfg` or profile that differs; the two statics (`POOL`, `LIVE_JOBS`) stand once |
| Dependencies | one `tracing`, one `zip` in the lock file; the tree of `cartalith-godot` with features is equal for Windows (197 lines) and Android (189); no Godot in `cartalith-render` |
| `lib.rs` without Godot | 3844, by a count of its own |
| Tiles: 4 worlds of its own (2 regions, 2 planets at the seam; satellite, antique in Display P3, vibrant, tier) | 160 tiles (96 map, 32 relief, 32 information) and 84 masks, equal |
| Threads: 25 regenerates with tiles in flight, cancel, cap, order, panics, 10 exits with jobs running | the same on both sides; no tile of the world before, no job left after an exit |
| Mutants | 6 in the worker and the information tiles on each side, 5 in the scan |
| Gates on the tip | 18 of 18: `names layer lint par world trace coast switch save export lod info deny has android surface`, windowed `save-app func`; 7,386 passed, 0 failed, 226 ignored |
| GT-frame, ten cells | `view3d_quadtree`, `viewerframe`, `exportdialog`, `lmglyph`, `newworld_sync`, `vault` desktop; `exportdialog`, `ctxphone`, `civilcensus` phone; `factionhub` tablet: 10 pass, no pixel outside a mask but one moving frame, which never counts |
| Parent against tip in the window | `_infotiles` 18 frames equal; `_view3d_terrain` 17 frames equal but for the printed times, 51 checks each |

**Not run:** the times, a device, the 30 other screen cells (the builder ran 14 of them), `move_check` again.

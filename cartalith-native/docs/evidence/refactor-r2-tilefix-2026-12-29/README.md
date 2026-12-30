# Three faults in the zoom tiles, their test gaps, and three probes (2026-12-29)

Found by the independent check of T3-c (`../refactor-r2-t3c-2026-12-29/README.md`). Branch `r2-tilefix` from `4e29ffb1a`; no plan step. The finished picture is the same; what goes
is wasted work and a stale tile. No switch: the mends are how the app works.

| Commit | What |
|---|---|
| `bc7929d9f` | mend 2, and the tests of the old gaps |
| `041f2b189` | mend 3 |
| `c5314c76c` | mend 1 |
| `a8183eb97` | the two stale probes |

## The three mends

Each was shown red on the unchanged code first.

**1. Panning back drew tiles again** (`viewport_host.gd::_update_lod`). `_apply_lod_tiles` parked the tiles it left before the wanted ones were taken out of the cache; the cache holds 35, so
the wanted ones, the oldest, were thrown out. `_update_lod` now takes them back first (`_restore_lod_tile`), then parks. The cache's size and its limit did not change.
`_d6async_probe`: before, 1 of 28 red (6 tiles drawn anew on the way back); after, 28 of 28.

Tiles drawn anew when the view goes away and back, 32 trips a line (`tools/_panback_measure.gd`: four zooms, four directions, as one jump and as a drag of eight steps):

| | tiles in view | before | after | |
|---|---|---|---|---|
| **EF-9 off** | 20 to 52 | **613** | **278** | 55 % fewer |
| zoom 7 | 52 | 262 | 125 | |
| zoom 9 | 20 | 49 | 14 | |
| zoom 22 | 20 | 17 | 0 | |
| zoom 54 | 52 | 285 | 139 | |
| **the default** | 44 to 107 | **1,609** | **1,000** | 38 % fewer |
| zoom 7 | 107 | 676 | 513 | |
| zoom 9 | 58 | 357 | 199 | |
| zoom 22 | 44 | 216 | 73 | |
| zoom 54 | 61 | 360 | 215 | |

A jump gains most (1,306 to 459 over both modes), a drag little (916 to 819): in eight steps the cache of 35 is filled by the tiles passed on the way, and a view of 52 to 107 tiles never fits in it. The way out draws
what it drew before (2,936 and 2,939). The figures move by a few tiles from run to run, with the time a tile takes.

**2. The 3D view kept tiles of the look before** (`lod_worker.rs`). `LodWorker::prepare` and `install` emptied the queues of the map and information tiles, not the relief tiles'. All three now go in one place,
`WorkerState::forget_tiles`, which `invalidate` uses too. **Provoked in the app** (`tools/_relieflook_probe.gd`: 3D view, the look changes while finished tiles wait, three times): before, the settled 3D view still held
4 tiles of the old look each time; after, none. 4 of 7 checks held before, 7 of 7 after.

**3. A job that panicked kept its place under the cap** (`lod_worker.rs`). As many of them as the cap has places (4 at Quality) stopped all tiles until the next snapshot. `Place`, a drop guard, gives the place back when a job unwinds; the
three kinds start in one function (`spawn_job`), so none can miss it. The panic is reported as before ("a LOD tile job panicked; the tile was dropped"). The tile is noted (`WorkerState::panicked`) and not drawn again under the same
snapshot, where it would panic again: a new request is answered and counted as dropped. The next snapshot forgets the note.
With it: a job of an earlier snapshot no longer frees the place of the present one (`give_back`).

## Tests

Eight new, all in `cartalith-render`; deterministic, no sleeps; the 55 of the two modules ran 50 times without a failure.

| Test | Protects |
|---|---|
| `a_tile_of_the_world_before_never_lands` | map, information and relief tiles of world A never land in world B (gaps 1 and 6) |
| `finished_tiles_are_handed_out_in_the_order_they_landed` | `take_ready` and its two partners (gap 2) |
| `shutting_the_pool_down_waits_for_its_threads` | `shutdown_pool` joins (gap 3); in a process of its own |
| `a_plane_has_the_same_slope_at_every_level` | `info_tile`'s slope divides by the pixel pitch, each axis by its own (gap 4) |
| `a_trace_names_the_jobs_as_it_always_did` | the target and names of the four spans (gap 5); in a process of its own |
| `a_new_snapshot_forgets_every_tile_of_the_one_before` | mend 2, by `prepare` and by `install` |
| `a_job_that_panics_gives_its_place_back_and_is_not_run_again` | mend 3, with real panics |
| `a_late_tile_leaves_the_present_snapshots_place_alone` | mend 3 |

Two older tests (`a_tile_landing_after_an_invalidate_is_dropped` and the information tiles' twin) could pass before the job had run; they now wait for it.

Mutants: 28, all caught, each by the test written for it (`mutants.txt`, `tools/mutants.py`; in a scratch copy).

## Probes

No threshold was changed. Windowed, desktop.

| Probe | before | after | its mutant |
|---|---|---|---|
| `_d6async` | 1 of 28 red | green, probe unchanged | the old order (the unchanged build) is red |
| `_glaciallodkey` | 2 of 16 red | green, 20 checks | red, 5 of 20: the snowline out of the tile key (section 3), the switch out of it (3b) |
| `_infotiles` | 4 red | green | red, 8 checks: tiles without interpolation |
| `_sculptlodcache`, `_lodredrop`, `_tracepref` | green | green | |

- **`_glaciallodkey`** moved `passes.glacial_snowline`, which the drawn ice does not read since `glacier_ela_draw` is on (Ruling JQ). It now builds a world with that switch off, as every save from before the
  ruling is, checks the premise, and has a section 3b for today's default: the switch itself is in the key and moves the ice, and the snowline then moves no pixel.
- **`_infotiles`** moved the view before it zoomed, where it cannot move, and so judged the middle of the map. It now zooms first and checks that it stands on the cell it chose. The place was the roughest block of the land, a
  volcano's top with one rock and one rainfall; it is now the window in which every raster the probe judges varies (`_place_to_judge`, which never asks a tile). It is green on the unchanged build too: the fault was the probe's.

## Nothing else moved

- **The settled picture:** the map's rectangle of 192 frames (64 trips; before, away, back), unchanged build against mended: 191 equal to the pixel. The other one is the first look at zoom 22, before any pan: up to 6 of 255 on
  land, with the same tiles. The unchanged build shows the same difference between two looks at one place in another run, so it is not of this change; what makes it was not looked for (the blend of a level with
  its parent, `_lod_morph`, is a candidate).
- **GT-lod** `4b3500e86d805ddb` in three processes; **GT-info** `6a1dcb2133c099f2` and `48d99273bbd7034f`.
- **Gates** on `a8183eb97` (`gates.txt`): `names layer lint par world lod info func has` and the windowed `save-app`, ten of ten. No ceiling in `layering.rs` had to move.
- **Full suite:** 7,394 passed, 0 failed, 226 ignored: T3-c's check had 7,386, and eight are new. The record `par.txt` still says 7,383; it belongs to the next step that writes it.
- **Screens** (`frames.txt`): twelve cells with zoom tiles, layers or 3D. Eleven pass against RR-2's reference. `regenflow_shots phone` differs from it in `cards.json`, in its pictures and by RR-5's keys in the
  saves; against the unchanged build it passes, with no pixel changed under a mask and only a clock outside. So the difference came in before this branch; the picture that differs, `phone_6_older_project.png`, is the card of
  the older-land warning.

## Left as it is

- `info_tiles.gd::update` parks before it restores, as the zoom tiles did, with a cache of 17 (`_retire_unneeded` before `_restore`). Not in this brief; a line in `OUTSTANDING_WORK.md`.
- `lib.rs::lod_key_parts` folds `glacial_snowline` in while `glacier_ela_draw` is on and nothing reads it: a change of that setting draws every tile again for the same picture. The same line.
- A panic while the snapshot itself is built leaves its key at "building" until another key is asked for.

## Independent check

2026-12-30, another agent, with its own probe, tests and mutants. `4e29ffb1a..664d443e1` against a parent build. **PASS: the three mends do what they say, and no settled picture is changed by them.** Nothing was mended.

**Findings, by weight**

1. **The frame that differs is a real, old fault of the app: with EF-9 off, one late tile changes the blend of the whole view until the next move.** `viewport_host.gd::_drain_lod_tiles` puts up a late tile of the
   drawn level even when the view no longer wants it (only the EF-9 path asks `_ef9_wanted`). Its parent is not live, so `_refresh_lod_blend` says "parents not ready" for the whole level, and every tile blends with the
   base map instead of its parent level. "With the same tiles" above is therefore not right: the odd first look held 23 or 24 tiles, the others 20.
   - Provoked with a pan of 500 by 400 pixels away and at once back, at 11 zooms from 10 to 26: every time, and alike on parent and step. The change is up to 114 of 255 (mean 8 to 20 over nearly the whole map) in the
     first half of a level, up to 27 near zoom 20, 1 where the level is fully faded in. The next camera move puts it right.
   - With EF-9 on: no pixel, 11 of 11 on both sides. So it shows on the Performance tier, and on a world whose boost field is flat (read, not run).
   - A mend to try (not run): keep `_ef9_wanted` whichever way EF-9 stands and let the drain refuse, or park, what is not in it. Its comment says that with EF-9 off nothing is requested a level ahead; a pan is enough.
2. **A late panic has no test.** A job that panics after its snapshot was replaced must note nothing under the present one. The code is right; a `Place::drop` that notes it all the same passes all 55 tests of the two files, and
   so does one that counts it twice. The second kind of miss is only a counter. A test of the check's own, tried in a scratch copy, is green and turns the first red: replace the snapshot while a job waits, let it panic, assert
   `panicked` empty and the present place of the same name still held.
3. **Smaller test gaps, all old or only counters:** `request_relief`'s cap may leave out its own jobs; `forget_tiles` may leave the tiles it drops out of the count. `_infotiles` stays green when only the rain tiles lose their
   interpolation (its share of equal neighbours rises from 0.77 to 0.96, the limit is 0.976).
4. **Old, seen on the way:** a change of the render quality in the menu draws no zoom tile again (`menus.gd::_on_quality` only marks the project changed), so tiles of both qualities stand side by side after a pan, on the
   parent as here; and the cache then holds 35 under a limit of 32 until a tile is next parked.

**By part**

| part | result |
|---|---|
| Take back, then park | 200 random pans, zooms, resets, look and world changes, tier changes, on each of: desktop with EF-9 on and off, tablet Balanced, phone Performance, a planet of 40 075 km across the date line. 4,388 checks a side, none failed: each tile has one owner, the cache keeps its limit and order, no stale tile, no node lost. 50 settled states equal to the parent's in tiles, pixels, materials and order. Tiles drawn: 12,217 on the parent, 12,011 here |
| Pictures of those states | Desktop, tablet and planet: 39 of 40 equal by digest. The phone's ten differ; the two looked at differ by the status bar's clock alone (34 pixels) and are equal when the minute is the same. On the planet one state has two pictures, 7 pixels by 1 of 255, and both sides show both |
| Place after a panic | 60 random orders of 150 steps with 861 real panics, install, `prepare`, `invalidate`, caps: never over the cap, no place left at the end; a panic with the state's lock held poisons it and every call still answers, nothing hangs; 67 panics among 200 nested parallel jobs harm no other job |
| What the user sees | a library whose jobs panic for one tile: the same picture as the parent, to the pixel, and the worker comes to rest (the parent never does). With many such tiles the parent stops at 29 tiles for good; here the other 93 stand. No loop: 200 still frames, no further job |
| 3D | ten changes of look, world, detail and snapshot with tiles under way: 58 checks, none failed; settled in 12 to 85 frames, as the parent; the picture is a fresh start's. The parent fails 5 (stale tiles) |
| Probes | `_d6async` and `_relieflook` red on the parent, green here. `_glaciallodkey` and `_infotiles` green here; own mutants: the switch ignored (2 red), the snowline fixed (2 red), information tiles moved by 1.5 cells (4 red), rain alone without interpolation (missed, finding 3) |
| Tests | 55 tests of the two files, the eight new ones among them, 50 runs beside builds: all green. 17 own mutants: 11 caught, 6 not (findings 2 and 3; one, a conformed tile's name, has no caller) |
| Gates | ten of ten (`names layer lint par world lod info func has save-app`); 7,394 passed, 0 failed, 226 ignored |
| GT-frame, 8 cells | `ctxphone`, `llmpanel`, `fgui2_walk` phone; `exportdialog`, `factionhub`, `newworld_sync` tablet; `lmglyph` desktop: pass. `exportdialog` phone: 64 and 66 pixels of a scroll bar's grip, which the parent build shows too |
| Time, 3 pairs, medians in ms | call of a pan 0.99 and 0.96, of a jump 0.87 and 0.63, of a zoom step 0.71 and 0.73; whole frame 2.41 and 2.35, 1.83 and 1.85, 2.17 and 2.23 (parent, step): not slower |

**Not run:** a device, the other 32 screen cells, a panic while the snapshot is built.

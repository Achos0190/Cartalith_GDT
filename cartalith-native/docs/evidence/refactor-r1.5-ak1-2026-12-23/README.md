# R1.5: AK-1, RX-05, RX-06 (2026-12-23)

Branch `r1.5-ak1` from `c5bb7b95e`. One commit per row: AK-1 `90d20f905`, RX-05 `e7f7a3276`, RX-06 (this folder, no code).
Built in `C:/cw/exitc`, build folder `C:/cw/exitc-target`, `-j 3`. Nothing pushed. `STATUS.md`, `OUTSTANDING_WORK.md` and
`REFACTOR_PLAN.md` are not edited; the lines they need are at the end.

## What a user would notice

- **AK-1.** A world regenerated to other land no longer finds the old land's baked tiles under the same key. An
  opened old project that SW-1 regenerates to other land bakes its own tiles. A saved and reopened project keeps its key and
  its atlas. A locked (finalized) world keeps its bake and its Un-finalize. **Once, every existing atlas key changes**, so a
  user's old baked atlas is not found any more; the folders stay on disk (nothing is deleted) until the cache-size cap
  evicts them. The bake is hidden in the app (`r1.5-gui-texts`), so most users will not see this. Sculpt, carve, erode, rock
  paint and undo now move the key too: they used to leave stale tiles under an unchanged key.
- **RX-05.** Nothing, today. The strength `stream.uplift` is 0 in both defaults. Above 0, with `tect.belt_causal`, the
  rivers' uplift lifts the ranges where the belt stands, not along the plate boundaries.
- **RX-06.** Nothing. The early sea-level estimates are within 0.05 % of the level the map ends with.

## AK-1: the atlas key follows the land

**Fault.** `world_key_signature` hashed the parameters (and the origin) only. An old save and the world a fixed engine
regenerates from the same parameters share a key while the land differs; "Bake" skips tiles that exist, so the new land kept
the old land's tiles. Reproduced first on the base with real engine worlds (the same parameters, `gen.causal_tail` off and
on): the control in the new test shows the second bake skipping all 5 tiles under one key.

**Root fix.** The key carries a digest of the heights the tiles are cut from (`bake_bridge::field_digest`, a new array
element before the parameter object). Why not drop the tiles on a regenerate: nothing says a regenerate made other land
(the same parameters on a fixed engine and an edit of the heights are the same signal to a `regenerate` hook), and the
tiles of an unchanged regenerate are valid. Why not a build number: it does not tell a loaded old save from a regenerated
world, and moves every key on every release.

- `WorldGen::world_key` reads the digest from `land_digest()`, cached on `(world_epoch, sum of Height stage versions)`, the
  pair `drawn_water_key` trusts. Every height writer ends in `mark_and_recompute(Height)` (sculpt commit, carve, erode,
  rock paint, assistant edit, undo, redo), and `center_landmasses` bumps `world_epoch`. `run_bake` drops the cache first.
- A save stores the heights as raw `f32` and the reader hands the same bits back, so save then reopen gives the same digest
  (tested through `write_project`, `read_project` and the flat `load_save`, and in the real library).
- A locked world cannot change its heights (regenerate, sculpt and `center_landmasses` are refused), so its key and bake
  stay; `set_finalized(true)` still needs tiles under the current key; Un-finalize always works.
- The two `atlas_clear()` calls that ran after the key moved (`center_landmasses`, the repaired load of NQ-5) were
  no-ops once the key holds the land, and are removed with comments. `_damagedsave_probe.gd` now asserts the new fact: the
  repaired world has a different key and no tile, and the sound project still finds its own.

**Cost.** `field_digest` (parallel over 65 536-float chunks, folded in order, so the answer does not depend on the thread
count), median of 7 with min..max, release, 16 threads, two other lanes compiling (`logs/ak1_cost.txt`):

| field | `field_digest` | `undo_group_bridge::field_digest` (FNV over bytes, for scale) |
|---|---|---|
| 2048 x 2048 | 0.2 ms (0.2..0.7) | 13.0 ms (12.8..13.4) |
| 4096 x 4096 | 0.6 ms (0.6..1.3) | not run |
| 8192 x 8192 | 3.5 ms (3.4..4.9) | not run |

It is taken once per change of the heights (cached), not per chunk.

**Sibling caches** (the key shared with, or a sibling of, the atlas key):

| cache | keyed on | land in it? | action |
|---|---|---|---|
| atlas tiles on disk (`AtlasStore`, `WorldGen::world_key`) | parameters, origin | no | **fixed here** |
| atlas export and import zip (`atlas_import_zip`, `matches_current`) | the same `world_key()` | now yes | follows the fix; a zip made before has another key and reads as "for a different world" |
| `cartalith_io::project::lod_source_key` (a saved LOD pyramid) | parameters and the heightmap (FNV-64) | yes | none |
| `lod_worker`'s pyramid fingerprint (memory) | digests the field | yes | none |
| `journey_world_key`, town-layout fingerprints (`story_bridge`, `town_layout_bridge`) | the civilisation layer and the town switches | by their inputs | none |
| the `world_epoch`-keyed memory caches | the epoch | by epoch | none |

Only the atlas was keyed on the parameters alone.

**SW-1.** `WorldState::volcanoes_aged` is `p.volc.age_weathering`, which changes the stamped field, so the digest covers it:
land made with and without it never shares a key. `params::world_key_state` holds the switch row too; an old save without
the row has the same parameters key and other land, which the digest separates.

**Tests** (`bake_bridge.rs`, `_ak1_probe.gd`):
`a_regenerated_old_world_keeps_none_of_its_old_tiles` (real engine worlds, premise checked, control shows the old
fault), `a_saved_and_reopened_project_keeps_its_key` (both readers), `the_land_digest_sees_every_change_and_is_the_same_on_any_thread_count`
(one cell, order across cells and across chunks, `-0.0`, length, odd length, a 1-thread pool), the layout pins, and the
ignored cost measurement. `_ak1_probe.gd` (headless, real library, debug DLL, scratch APPDATA) 29 steps, 0 fails: generate,
bake, save (tree and flat), reopen both ways (same key, same 5 tiles), an unchanged regenerate keeps the tiles, an erosion
moves the key and serves no old tile, undo gives the old key and the whole old atlas back, finalize holds and Un-finalize
works. `_bake_probe.gd`: ALL PASS (0 failures).

**Mutants** (`logs/mutants_ak1*.txt`, `tools/ak1_mutants.py`): every one red.
`m5` the signature omits the land (Rust, 2 tests red); `m3` the digest drops the odd last cell; `m4` the chunk hashes folded
unordered (the whole-chunk-swap check; found a gap in my first test, then added); `m6` the digest by value (`-0.0`);
`m1` `world_key` passes 0 for the land (probe: 3 FAIL); `m2` the cache ignores the Height version (probe: FAILs). In
`mutants_ak1.txt` the `m1` and `m2` lines are empty because the probe launcher failed in that first run; the real ones are
in `mutants_ak1b.txt`. `m7` (`run_bake` keeps a stale digest) is in the script and was not run: a bake that finds the field
unchanged cannot show it.

**Not mine, seen.** `_damagedsave_probe.gd` with this build shows two FAILs (the sound project opens with "1 frozen town was
drawn by older rules or other town switches", step 1 and the re-save step); every AK-1 step in it passes. The same probe on
two older debug DLLs (`fx08_run`, 12-22 20:25; `f8c_run`) prints PASS. No key or atlas code is on that path
(`town_open_report` reads the town switches), and merges since then moved the defaults, but **I did not build the base to
prove it**: the verifier should run the probe on a base build.

## RX-05: the uplift pattern on the belt envelope

`stages/relief::uplift_envelope` returns the belt's envelope `E` (`BeltEnvelope::env_m`) only with `tect.belt_causal` on, a
belt drawn, `stream.uplift != 0` and a record of the world's size; otherwise `None` and the stream power reads S4e's stress
as before. `OrogenRelief::uplift_env` carries it, `Settled::stress_field` is now `Settled::uplift_field` (the driver
passes `uplift_env.as_deref().unwrap_or(&stress.stress_field)`), and the three stream-power calls (S19a, S20e, S20f) read
it. The kernel scales any source by its own maximum, so metres need no conversion.

- **Dormant by structure.** `None` at both defaults. GT-world 1855 lines identical to the base (sha256 `0c433229...81b1`),
  GT-bench CPU `terrain=c88c4ad7cf4a64f9 civ=23d3e0d8aa93d235`.
- **The new pattern** (`rx05_uplift_follows_the_belt_envelope`): at strength 0.05 on three front-tier 800 km windows
  (seeds 4242, 1, 2), the uplift's effect on the land (world with it less world without) has a correlation with `E` of
  0.85, 0.83, 0.87, and with the positive stress of 0.38, 0.26, -0.07. The test asks for >= 0.75 and >= stress + 0.3.
  `rx05_the_pattern_is_dormant_unless_all_three_ask` pins the four `None` arms and the `Some`.
- **Mutants**, all red (`logs/mutants_rx05.txt`): the filter always `None`; strength test dropped; switch test dropped; length
  test dropped; the driver hands the stress back.
- **Stage graph:** `stage_graph.txt` (the `Settled` line; `uplift_env` made by S6, read by S19a/S20e/S20f; one allowed stale
  value `uplift_env <- field`, as `belt_weight`), `stage_graph.rs` (alias `uplift_field`, 17 aliases). Order rules held at 44 and 69.
  Also run with `--features stage-trace`: 15 passed.
- **No D-2 switch** is needed: the changed code is not run by the parity path (`belt_causal` off, strength 0), and no default
  world value moves.
- **Not extended, reported:** `rock_paint::run_chain` (the tile erosion, the light pass) still reads the window of
  `ws.stress_field` with `p.stream.uplift`; `erode_op` has no uplift. At strength above 0 a rock-paint re-erosion would
  therefore use the stress pattern while generation uses the belt. Both defaults are 0, so nothing happens today.
- Ruling BY stands: GF-12 stays dropped.

## RX-06: the early sea-level estimates (measure only)

Three estimates, not two: `sea0` (S6, `orogen_relief`), `sea_for_scale` in `volcanism` (named `sea_volc` here) and
`sea_for_scale` in `craters` (`sea_crater`, only with `crater.own_age` and the physical model). All are
`apply_world_structure_sea_level` or `SeaSolver::solve` on the field before S11, which solves the level the map ends with.
Measured under `params::defaults()` (the app) plus an arm with `crater.own_age` on (what SW-1 will switch on): 5 seeds x 4
continentalities (0.20, 0.35, 0.50, 0.70) x 2 arms = 40 worlds at 320 x 205 cells, 800 km, CPU, in memory
(`tools/rx06_sea_estimates.rs`, a temporary capture patch `tools/rx06_capture.patch`, both reverted; the full table is
`rx06_table.tsv`, the lines `logs/rx06_lines.txt`).

"Scale" is `(1 - final) / (1 - estimate)`: how much the metres-per-unit a cone or crater was sized with are off (1.0000 is exact).
"Between" is the share of cells whose height lies between the estimate and the final level (on the finished field, so it
is indicative).

| estimate | arm | scale, min..max | estimate less final | between, max / mean |
|---|---|---|---|---|
| `sea0` | app | 0.9988 .. 1.0010 | -0.00038 .. +0.00032 | 1.14 % / 0.14 % |
| `sea_volc` | app | 0.9985 .. 1.0003 | -0.00046 .. +0.00008 | 0.42 % / 0.05 % |
| `sea_crater` | own_age | 1.0000 .. 1.0000 | 0 .. +0.00001 | 0.00 % |
| `sea0`, `sea_volc` | own_age | as app | as app | as app |

By continentality, `sea0` scale (app): 0.20: 0.9991..1.0010; 0.35: 0.9988..1.0004; 0.50: 0.9988..0.9999; 0.70: 0.9996..0.9999.
The worst worlds: `sea0` seed 4242 at 0.35 (0.9988), `sea_volc` seed 31337 at 0.20 (0.9985). `sea_crater` reproduces the final level to 5 digits
(it is solved on the field the old top leaves, which is what S11 solves on).

**What a user would notice:** nothing. A cone sized with the estimate is at most 0.15 % taller or shorter than one sized
with the final level (a 4 000 m cone, 6 m). The crater estimate is exact. The share of cells between the levels is at most
1.1 % at one low-continentality world and 0.1 % on average; those cells are the ones a stage could class as sea or land
differently, and no stage here does so by more than a cell's height.

**Recommendation:** no change. The three estimates are close enough that replacing them (solving S11 earlier, or iterating)
would buy less than a rounding and would move the parity-path worlds' neighbours for nothing. Close the OG-8 line as
measured. Limits: the 800 km window only (the 3200 km windows and a world map were not measured), CPU only, 5 seeds.

## Gates

| gate | result |
|---|---|
| GT-bench CPU | `terrain=c88c4ad7cf4a64f9 civ=23d3e0d8aa93d235 settlements=43 ways=60 gpu_stages_used=[]` after AK-1 and after RX-05 (`logs/ak1_done.txt`, `rx05_done.txt`) |
| GT-world | 1855 `WDIG\|` lines identical to the base's after AK-1 and after RX-05 (`logs/*_wdig.txt`, sha256 `0c4332299b27...81b1`) |
| GT-save, io route | `resave_gate` 4 passed (1 ignored: the app route) |
| GT-func, GT-has | func diff against `run5_after_fix_shapes.tsv` is the same 4 added lines as the FX-08a record (`regenerate_kept`, `regenerate_unfitted`), none changed; `has_func_join: OK` |
| cartalith-engine tests (release, all targets, `--no-fail-fast`) | all green: 284 lib tests (6 ignored), the JS-golden and belt tests, the layering test (13), `stage_graph` 14 (15 with `stage-trace`), doctests |
| cartalith-godot tests touched | `bake` 23, `atlas` 5, `finaliz` 1, `damaged_saves` 1, `cartalith-io` 184 + 26 |
| layering | `bake_bridge.rs` Godot-free ceiling 664 -> 907 (+243: the digest and its tests), in the same commit with a comment |
| clippy on the touched files | no new warning kind: `bake_bridge.rs` keeps the one `too_many_arguments` on `world_key_signature` (8 of 7 on the base, 9 of 7 now; the `chunks_exact` one in my digest I fixed); engine: 0 of 119 warnings on my lines |
| headless probes | `_ak1_probe.gd` 0 fails; `_bake_probe.gd` ALL PASS; `_damagedsave_probe.gd` see "Not mine, seen" |
| own mutants | AK-1 six red; RX-05 five red |

Not run: the full workspace suite (the verifier's), the app route of `resave_gate`, GT-par, GT-switch, the GPU arms of
GT-bench, any device, any windowed frame (no GUI changed), the world and 3200 km windows for RX-06, and the base build that
would settle the `_damagedsave_probe` question.

## Owner questions (defaults keep user data)

1. **Adopt old-key tiles on open?** Today an old atlas is not found after this change (new key), and the old folders wait for
   eviction. An adoption path (on open, if a folder under the old parameters-only key exists and the project's heights are
   unchanged since, copy or rename it to the new key) would keep a baked atlas across this change. Default chosen: not
   built; nothing deleted. Say if you want it; it is a small row.
2. Should rock paint's re-erosion (`rock_paint::run_chain`) use the belt envelope too when the strength is above 0? Default:
   no, reported only (strength is 0 in both defaults).

## Lines for the three documents

- **STATUS.md**: AK-1 built (`bake_bridge::field_digest`, `WorldGen::land_digest`): the atlas key holds a digest of the
  heights; every key changed once, old folders are not deleted. RX-05 built (`relief::uplift_envelope`), dormant. RX-06
  measured: the three early sea-level estimates are within 0.05 % of the final level; no change.
- **OUTSTANDING_WORK.md**: close AK-1, RX-05 and RX-06 (move to `archive/OUTSTANDING_DONE_LOG.md`). Add: the owner question 1 above
  (adopt old-key tiles), question 2 (rock paint and the belt uplift), and "the verifier runs `_damagedsave_probe.gd` on a
  base build".
- **REFACTOR_PLAN.md**: AK-1, RX-05, RX-06 done with the commits above; no D-2 switch needed (RX-05 dormant by structure,
  AK-1 changes a key and no land). SW-1's regeneration of reopened old projects is safe to switch on after AK-1 merges.

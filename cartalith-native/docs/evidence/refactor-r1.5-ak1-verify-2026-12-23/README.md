# R1.5: AK-1, RX-05, RX-06 checked apart (2026-12-23)

Verifier's record for `r1.5-ak1` (head `73e2ac19d`, base `c5bb7b95e`; builder's record in
`../refactor-r1.5-ak1-2026-12-23/README.md`). Branch `r1.5-ak1-verify`; the trial merge with the working branch (`214e353e2`)
is `r1.5-merge5`. Built in `C:/cw/exitc`, build folder `C:/cw/exitc-target`, `-j 3`. Nothing pushed. No production file was left
changed (every mutant and the RX-06 capture patch were restored; `git status` clean of tracked changes after each).

## Verdict
**MERGE AK-1, RX-05 and RX-06**, with one wrong text to correct (item 3) and two things to know (items 4 and 1). The key follows the
land: no route I could find changes the heights without moving it, and nothing but the heights moves it. RX-05 is dormant at both
defaults. RX-06 holds on 3 200 km windows and planets, in both orders. The red probe is **not** AK-1's and not a false warning: the
fixture is stale (item 1).

## 1. The red `_damagedsave_probe.gd`: stale fixture, a true warning
| build | result |
|---|---|
| base `c5bb7b95e` | RED, 2 steps: "a sound project opens with nothing to say" and "saved again it is sound" (`logs/damaged_base_c5bb7b95e.txt`) |
| working branch `214e353e2` | RED, the same 2 steps (`logs/damaged_work_214e353e2.txt`) |
| base with `URBAN_RULES_VERSION` set back to 30 (one-line mutant, restored) | **GREEN, 13/13** (`logs/damaged_base_rules30_mutant.txt`) |

**Cause.** The fixture `tests/fixtures/resave_gate/populated_2026-12-21.ctl`, which `damaged_saves.rs` rewrites into `sound.ctl`, holds
one frozen town whose recipe records `"rules_version":30` (read out of its `entities/town_layouts.json`). **`64db2f4aa`, "FX-10c:
town rules version 31, with a rotated town as the nineteenth fixture" (Dec 22 13:06), moved `URBAN_RULES_VERSION` to 31**
(`cartalith-civ/src/town_freeze.rs`) and did not touch this fixture or the probe. `town_open_report` counts a frozen town when its
recorded version differs from today's, so the line is **true**: that town was drawn by rules 30. A re-save keeps the frozen layout, so
"saved again it is sound" fails for the same reason. It passed on the two older libraries because FX-10c was not on their branches
yet (it reached the main line through the `r1.5-seammaths-verify` merge into `r1.5-merge3`, `dd58d2be4`). Not caused by AK-1 or RX-05
(red on the base). The switch half of the check is clean: with version 30 the probe is green, so `param_switches` against
`switch_record` agree (the FX-08a fault is not back).

**Would a user see it?** Only on a project whose frozen towns were laid under rules 30 or older (every project saved with a frozen town
before FX-10c), once per open until the town is re-laid in the City Viewer, which is what the line says and what the version bump is for.
A town frozen by this build records 31 and opens clean: `_ak1v_probe.gd` section 5 freezes a town, saves, opens, and the warnings carry
no "older rules" line. So it is not a false warning on every project with a frozen town. Not mended. The test that is out of date is the
probe's premise ("the fixture's town is current"); the way out is a fixture re-frozen under 31 (then its `.app.tsv`/`.io.tsv` pins move
and the owner's resave gate is touched) or a probe whose sound project is made by the build under test.

## 2. AK-1: the key follows the land
Read at the symbols (`WorldGen::world_key`, `land_digest`, `bake_field`, `run_bake`, `bake_bridge::world_key_signature`,
`field_digest`, `cartalith_io::world_key`) and run in the real library (`tools/_ak1v_probe.gd`, 70 steps, 0 fails,
`logs/ak1v_probe_final.log`; the builder's `_ak1_probe.gd` covers save/reopen, regenerate, erosion, undo, finalize).

- **What the tiles draw.** `run_bake` hands the baker the height field only (plus `seed`, `sea`, and the appearance's `sun_az_deg` and
  `exag` for the shading). Rock, climate, rivers and `volcanoes_aged` are not drawn into tiles; `volcanoes_aged` reaches the tiles only
  through the heights it changes, and those are in the digest. Key in: size, seed, map width, sea level, wrap flag, origin, the params
  rows of `world_key_state`, the land digest. **Not in the key: `sun_az_deg` and `exag`** (a baked tile keeps the light it was baked
  under). That is documented in the module header and was so before AK-1; unchanged, noted only.
- **Two lands, one key?** Only by hash collision: the 64-bit digest is folded into the signature string and `cartalith_io::world_key`
  takes FNV-1a **32-bit** of that string, so the residual is 2^-32 per pair of worlds in one atlas root (about 1 in 8 600 for 1 000
  kept worlds). Same as before for different params; stated because the digest is 64-bit and the key is not.
- **One land, two keys?** No, in every route I ran: regenerate with the same params (same key); save and reopen by the tree route and the
  flat route, also **after a region edit, a sculpt commit and an erosion** (same key, tiles found); undo and redo of a sculpt commit
  (old key back bit for bit, then the sculpted key again, each with its tiles); carve fjords and its undo. CPU twice: one key. GPU
  twice: one key. **GPU against CPU: two keys (two lands, `394f6078` and `b78e710a`)**, which is right (the heights differ), and a
  change from the stale-tile side of the old key (same params, GPU or CPU) to a cache miss.
- **Is the cached digest ever stale?** The cache is `(world_epoch, sum of the Height versions over all tiles)`. Every writer of
  `ws.field` in `cartalith-godot/src` was read: sculpt commit, carve fjords, region edit, rock paint (re-erosion window), erosion
  (`run_erode_with_recompute`), undo, redo, `undo_revert_to`, regenerate's `replay_sculpt` and turn (these two inside a call that
  bumps the epoch) each bump a Height version or the epoch; `center_landmasses` bumps the epoch and no version, which the cache key
  holds (`a_cache_ignores_epoch` below). The stage graph is rebuilt only in `install_reopened_world` and `absorb`, both of which
  bump the epoch. `run_bake` also drops the cache first, so a bake never files tiles under a digest it did not take. The remaining
  writers are tests.
- **My mutants** (`tools/ak1v_mutants.py`, each built, run on the probe, restored; `logs/ak1v_mutants*.txt`), all red:
  `a_cache_ignores_epoch` (Center landmasses: the key does not move; 2 fails), `b_digest_of_first_half` and `c_digest_of_second_half`
  (the digest sees half the field; both red on the local region edit, and **both survived the wide sculpt stamps**, which is why
  section 1b exists), `d_version_of_one_tile` (the cache sums one tile's version, not all). Not mine (the builder's): digest drops the
  odd tail, chunks folded unordered, signature without the land, digest by value, key ignores land, cache ignores height version.
- **The two removed `atlas_clear()` calls.** Neither was doing anything the key does not now do better. After Center landmasses the old
  tiles are under the old key and nothing asks for them; after a repaired load likewise. Clearing also released the finalize flag,
  which does not matter: Center is refused on a finalized world (`HeightEdit`), and a repaired load is not a finalized world.
- **Locked worlds.** Bake, finalize: regenerate, erosion and Center are refused and the key and tiles do not move; Un-finalize works and
  the tiles are still there (probe section 4 and the builder's section 5).
- **Cost.** The builder's measurement stands (0.2 ms at 2 048 squared, 3.5 ms at 8 192 squared, 16 threads); not re-measured.

### Text that is now wrong (one change, needs the owner's text approval)
`regenerate_cards.gd::ask_center` shows "N baked map tile(s) deleted, because the land in them moves." and `app.gd::_center_landmasses`
feeds it the chunk count. After AK-1 **nothing is deleted** (probe: file count identical before and after Center). The `center_landmasses`
doc comment in `lib.rs` says the same ("so they are deleted"). The card should say the tiles are no longer used (and still occupy disk
until the size cap runs). Not mended; not part of the merge's behaviour.

## 3. Old atlases: nothing is deleted; the cap reaches them, but not the last tile
Nothing in the change calls a delete (the only `delete`/`clear_world` callers are `atlas_clear` for the current key, `atlas_evict_to`
and the existing paths). Probe: files on disk 6 before and after Center (the repaired load is the builder's `_damagedsave_probe` change: the tiles of the
damaged key stay under it). **The size cap does remove them**
(`atlas_evict_to(0)` on a store with the old 5-tile atlas freed bytes: `AtlasStore::evict_to` counts the whole store, coldest first),
**but it keeps each world's coarsest level and, for a one-level world, its warmest chunk** (documented, tested in `atlas.rs`): every
orphaned key keeps one tile and its `meta.json` (3 files in the probe) for good. "Clear caches" clears the current key only. So the
leftovers are small and permanent unless the folder is removed by hand; nothing else deletes them. Noted, not a fault of AK-1.

## 4. RX-05: dormant, and what a strength means
- **Dormant.** `uplift_envelope` returns `None` unless `tect.belt_causal`, a belt drawn, `stream.uplift != 0` and a record of the
  world's size all hold; in every other case `uplift_field` is `&stress.stress_field` by control flow, as before. Both defaults have
  `stream.uplift = 0`, and at 0 the kernel multiplies whatever it reads by 0 in any case. Read in both orders: the three stream-power
  calls (S19a, S20e, S20f) take `s.uplift_field`; the old and the new order pass the same value. The builder's GT-world digest (1855
  lines equal to the base) covers the old order; at strength 0 the new order cannot differ for the reason above. The unit test pins the
  four `None` arms. **Not behind a switch**: a user who sets *Uplift* (control `sUp`, 0 to 0.4) above 0 with the belt on (on by default
  since CB-9) gets another land at the next regenerate. That is the row's purpose, but it means saved projects with `stream.uplift > 0`
  change on regenerate with no D-2 switch.
- **Right field and scale?** Right field: `BeltEnvelope::env_m`, metres per cell, 0 off the belts. The kernel keeps the positive part and
  divides by the source's own maximum, so the strength is "the rate at the source's peak" with either source: **the peak rate means what
  it meant.** What differs is the area it reaches (`tools/rx05_scale.rs`, `logs/rx05_scale.log`, 4 seeds, 800 and 3 200 km): the mean of
  the normalised pattern, which is the total uplift for a strength, is **0.5 to 0.9 times the stress's at 800 km and 0.25 to 0.6 times at
  3 200 km**; the share of cells above 10 % of the peak is 0.17 to 0.44 (envelope) against 0.36 to 0.56 (stress) at 800 km and 0.05 to
  0.16 against 0.19 to 0.28 at 3 200 km. So a given strength lifts less land in total than before, concentrated where the ranges stand
  (that is the point), and the same slider position is a milder uplift on a large map. The envelope covers 62 to 100 % of its own belt
  cells also on the stress's positive side (the stress is a broad superset).
- **Rock paint trap?** `rock_paint::run_chain` still passes `p.stream.uplift` with the window's cut of `ws.stress_field` (its
  `WindowInputs::stress`). It runs the chain twice on the window (before and after the painted column) and uses the difference, so
  the pattern cancels to first order, and the window already normalised it by the window's own maximum (not the world's). With
  `stream.uplift = 0` (default) there is no effect. With Uplift above 0 on a belt world the re-erosion window uplifts by the stress
  pattern where the world was made with the envelope: a **mild trap** (the painted delta is computed against a different uplift shape
  than the land was made with), not a wrong-data one. Worth one line in `OUTSTANDING_WORK.md`; not a blocker.

## 5. RX-06: wider (measure only)
`tools/rx06_ext.rs` with the builder's `rx06_capture.patch` (applied and reverted), release, CPU, in memory
(`logs/rx06x_w3200.log`, `logs/rx06x_planet.log`): 3 200 km windows (640 x 410) and planets (40 075 km, 512 x 256), seeds 12345, 4242,
810621, continentality 0.30 and 0.55, **three arms**: `app` (`params::defaults()`), `own_age` (the builder's), and `after_sw1`
(`crater.own_age`, `causal_tail` with LC-31, `volc.age_weathering`, and `seam_fit` on a planet), 36 worlds. Scale is
`(1 - final)/(1 - estimate)`; "between" the share of cells between estimate and final level.

| estimate | window 3 200 km (18) | planet (18) |
|---|---|---|
| `sea0` | 0.9988 .. 0.9997; between max 0.13 % | 0.9986 .. 1.0000; max 0.03 % |
| `sea_volc` | 0.9991 .. 1.0000; max 0.12 % | 0.9991 .. 1.0001; max 0.02 % |
| `sea_crater` (own_age, after_sw1) | 1.0000 .. 1.0001; max 0.09 % | 1.0000 .. 1.0002; max 0.49 % (own_age, seed 12345) |

The third arm moves nothing here (in the pair I compared, seed 4242 at 0.30, a window's final level is the same to 5 digits in all
arms; on the planet it moves at the 4th digit),
because the level is the continentality's quantile of the field and every estimate is that quantile a little earlier. The builder's
conclusion (no change) holds on windows of 4 times the width, on planets and with the order that is about to be the default.

## 6. Merge, lint, suite
- **Trial merge with `214e353e2`** (`r1.5-merge5`, commit `0e44d049e`): no conflict (auto-merged `engine/src/lib.rs`,
  `stages/carve.rs`, `stages/relief.rs`, `tests/layering.rs`, `tests/stage_graph.txt`, `godot/src/lib.rs`).
- **With `r1.5-sw1-merge`, by reading only** (`git merge-tree --write-tree` of `r1.5-merge5` and it; I did not enter its worktree):
  **no conflicts**, a tree is written. Its base is `214e353e2`; it edits `godot/src/lib.rs`, `params.rs`, `project_bridge.rs`,
  `engine/src/lib.rs`, `stage_graph.txt`, none of AK-1's hunks. Meaning: after SW-1 the switch rows move into the app's defaults, so
  every world's `world_key_state` changes and every key with it once; AK-1 does not add to that.
- **Clippy against the base** (`logs/clippy_vs_r0.txt`, the R0 baseline: 991 against 987): the five known extras of the working branch
  (`surface.rs` `collapsible_if`, `tests/layering.rs` `type_complexity`, three `unnecessary_cast` in `export_digest.rs`,
  `info_tile_digest.rs`) plus **two from AK-1**: `collapsible_if` at `land_digest`'s `if let ... { if k == at { .. } }` (`lib.rs`) and
  `too_many_arguments` 9/7 at `world_key_signature` (the same lint at 8/7 was already in the baseline: one more argument, not a new
  finding). No errors.
- **Full workspace suite** on `r1.5-merge5` (code of `0e44d049e`), as the last step, `tools/par_test.py --workers 1 --threads 3 --heavy-threads 3`:
  **passed 7806, failed 0, ignored 258, 89 binaries, 604 s; doctests 1 passed / 0 failed / 2 ignored** (`logs/par_summary.txt`). Test names
  against the R0 baseline: none gone except the three doctest names that were expected to go.

## Not run
GT-bench and GT-world on this tree (the builder's, equal to the base, are taken as given; I did not rerun), a GPU erosion of a large world
(GPU twice-same-key was tested on 192 x 120), a windowed frame (nothing drawn changed), a device, the app route of the resave gate.
`.claude`, `STATUS.md`, `OUTSTANDING_WORK.md`, `REFACTOR_PLAN.md` are not edited. Lines for them: AK-1/RX-05/RX-06 verified;
`_damagedsave_probe` premise stale since FX-10c (fixture rules 30); the Center card text; RX-05 not switch-gated and rock paint's
uplift source; orphaned atlases keep one tile each.

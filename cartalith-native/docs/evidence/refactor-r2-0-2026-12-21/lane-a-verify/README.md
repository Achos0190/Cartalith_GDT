# R2-0 lane A verification (G0-a, G0-b, G0-c), 2026-12-21

Adversarial verifier, Opus. Worktree `C:/cw/v0a`, branch `r2-0-lane-a-verify` = `c61993f7` (lanes B and C merged)
plus `git merge --no-ff r2-0-lane-a` (head `008ddc1a`). The merge was clean, with no conflicts. Target dir
`C:/cw/v0a-target`, `-j 4`. All hashes are of LF text.

## Results

| # | Claim | Verdict | Evidence |
|---|---|---|---|
| 1 | Product unchanged with the feature off | CONFIRMED | The off macro is `($($t:tt)*) => {}`, so its arguments are never compiled or evaluated. `world_digest` is `#[cfg(test)] mod`, and both shims are `#[cfg(test)]`. Only `cartalith-terrain` and `cartalith-engine` name `stage-trace`, and neither puts it in a default. No `--all-features` appears in `tools/`. |
| 2 | GT-bench digest, feature off and on, and the 44-line trace | CONFIRMED | `gt_bench_trace.txt`: both runs give `terrain=c88c4ad7cf4a64f9 civ=23d3e0d8aa93d235 settlements=43 ways=60`. Off: 0 trace lines. On (`SNAP_REPS=1 SNAP_WARM=0`): 44 lines, equal to `lane-a/stage_trace_bench.txt`. |
| 3 | GT-switch | CONFIRMED | A `99490df0…`, E `5ec467e2…`, N `6e52791f…` and K `99df3498…` all equal `baseline/6_dump_sha256.txt`. |
| 4 | GT-world stable, plus mutants | PARTIAL | Two runs each give 420 lines, sha256 `db6c5cb1…`, equal to lane A's. Flip test: 55 of 58 flipped, ok. Mutant `dens` was killed exactly: `civ.dens` moved in all 7 routes and nothing else moved. Mutant `roster` **survived**: it drops `fresh.faction_roster = old.faction_roster` in `civ_merge` Downstream and 0 lines moved. See `gt_world_mutants.txt`. |
| 5 | The four routes | PARTIAL | See "Coverage" below. |
| 6 | GT-coast `b1;c9` on 3 worlds | CONFIRMED | 30 of 30 tuples are identical to R0's run 1, with 0 trace lines (`gt_coast_b1c9.txt`). |
| 7 | GT-layer on the merged tree | REFUTED (red) | See `layering_merged.txt`. 9 passed, 2 failed: `godot_free_lines_never_rise` and `the_ratchets_fail_on_growth_and_on_a_new_include`. Both have one cause: lane A's `#[cfg(test)]` lines in `cartalith-godot/src`. |
| 8 | GT-par and names | PARTIAL | `par_test: FAIL passed 7621 failed 2 ignored 238 binaries 84`, doctests 1/0/2. The 2 failures are claim 7's. Names: 7 861 against R0's 7 840, 0 removed, 21 added (11 in `layering`, 5 in `resave_gate`, `switch_dump`, `export_digest`, `info_tile_digest`, and two `world_digest`). |
| 9 | Ruling BK | CONFIRMED, with nits | Every new fn, type and test has a doc comment. Three items have none: the helper macros `dig_num!` and `trace_ints!`, and the trait method `Dig::dig`. |
| 10 | T8 traces sufficient | PARTIAL | All of S1 to S25 are present (44 lines). One gap and one false sentence are listed below. |

## Coverage (claim 5)

These are not exercised by GT-world:

- **The carry-over lines in `civ_merge`.** On this world the keep route's old timeline, year, roster, religions,
  `place_extras` and `names_tracked` equal fresh ones, so any of these lines could be dropped unseen. The `roster`
  mutant showed this.
- **Other `civ_merge` modes.** Only `Downstream` runs; `Routes`, `Villages` and `Replace` do not.
- **Civ recompute after an operation.** After erode the report reads `still_stale=["civ"]`, and civ is never
  recomputed.
- **Restated routes.** Fresh (`absorb`), keep (`civ_rebuild`), open (`project_save_with_documents` / `project_open`),
  sculpt (`sculpt_commit`) and sea (`set_sea_level_live`, `drawn_water_classification`) restate their `#[func]`
  bodies. A refactor that breaks one of those bodies is therefore invisible here; for the save path, GT-save covers
  part of it.
- **Switches.** `world_structure` and `use_gpu` are off on this world.

## T8 trace notes (claim 10)

- **Gap: the geology column.** After S14 no trace line digests it. S19a, b, c, e, f and g and S20 write it when
  `rock.on`, and S25 omits it. In the app `rock.on` is false, and GT-world's world and GT-coast (height only) do not
  cover a rock-on world.
- **Acceptable: S4k as one line.** Each `BeltEnvelope` member is digested downstream. `raw0`, `arc`, `sea` and `front`
  show at S5; `env_m`, `rise` and `beds` (as `cb7_cut_m`) at S6; and `beds` again at S14's column. Members with no
  digest downstream (`lines`, `under`, `ground`, `structure`, `arc_stamps`) reach the output only through `field`,
  which S4k digests. An error there is detected, only localised coarsely.
- **False sentence in lane A's README.** It says *"A conditional stage prints its line whether or not it ran"*. That
  is false for S19a to S19h: they sit inside `if p.carve_rivers`, so with carving off there are 36 lines, not 44.

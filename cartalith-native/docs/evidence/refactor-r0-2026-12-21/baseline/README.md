# Refactor R0 proof-gate baselines (pre-refactor tree)

Recorded 2026-12-21 (lane G) on the worktree `C:/cw/r0`, detached at main `926d06b9` (baseline build v.26.12.21-002 plus the MISTAKES row). `git status` of that worktree was clean for every run below except item 6 (a scratch test, removed afterwards). Own target dir `C:/cw/r0-target`. Machine: 16 logical CPUs (`available_parallelism=16`), Windows 11, rustc/clippy 1.99 (the clippy doc links say `rust-1.99.0`). No other cargo, rustc or Godot process was running during any timed or digest run (checked with `tasklist` before the stage-bench runs); nothing else of mine ran in parallel with any command. Nothing here was committed.

All raw logs are in this folder. Per-test-binary logs of item 1 are in `par_logs/`.

## Status of the eight items

| # | Item | Status |
|---|---|---|
| 1 | Workspace tests | RECORDED |
| 2 | JS goldens | RECORDED (by name filter; see caveat) |
| 3 | coast_detail digests | RECORDED (6 arms x 3 worlds x 5 seeds = 90 digests, twice, identical) |
| 4 | World digests and stage timings | RECORDED (CPU digest; GPU-path digest also recorded as an extra) |
| 5 | Baseline harnesses | RECORDED for `fh_r2_baseline` and `g1_baseline`; the other 218 ignored tests are listed, not run (see section 5) |
| 6 | Sec.7p switch reading | RECORDED (no existing dump found; scratch test written, run, copied here, removed from `C:/cw/r0`) |
| 7 | clippy and cargo deny | RECORDED (clippy needs `--cap-lints warn` to reach every crate; see section 7) |
| 8 | Saves | RECORDED (existing tests named and shown passing; no owner-save byte-identical re-save test exists, see section 8) |

## 1. Workspace tests

Command (from `C:/cw/r0/cartalith-native`): `CARGO_TARGET_DIR=C:/cw/r0-target python -I tools/par_test.py --out <baseline>/par_logs`

Raw: `1_par_test.log` (summary line, exit 0), `par_logs/*.log` (one full log per binary).

Result line, verbatim:

```
par_test: OK  passed 7608  failed 0  ignored 232  binaries 81  wall 367s  (workers 4, threads 4/12)  doctests 1 passed / 0 failed / 2 ignored (19 runs)
```

- **7608 passed, 0 failed, 232 ignored, 81 test binaries** (plus 1 doctest passed, 2 doctests ignored, counted in those totals: 7607 + 1 passed, 230 + 2 ignored). par_test checks one `test result:` line per binary itself (81 binaries, 81 result lines). **No failing test.** There are no known reds on this tree.
- Full list of test names: `1b_test_names_by_binary.tsv` (7 840 names, 83 binary or doctest groups; from `cargo test --workspace --no-fail-fast -- --list`, raw in `1c_cargo_test_list_raw.txt`). 7 840 = 7 607 passed + 230 ignored + 3 doctests, so the list reconciles with the run. Diff a later list against this file by name, not only by total.
- Note: the per-binary logs cannot be used to list names exactly (10 `test x ... ok` lines are interleaved with test stdout), which is why the list comes from `--list`.

## 2. JS goldens

Source: `PARITY_TESTING.md` (golden tests live in `cartalith-<stage>/tests/golden_parity_*.rs` or as `golden_parity_*` modules of each crate's `*_it` binary). Selection command: every test whose binary or name contains `golden` (the filter is on the name only; it is the module prefix `golden_parity_<x>::`). Raw: `2_golden_tests.tsv` (binary, test, status in run 1).

- **619 golden tests: 618 passed, 1 ignored, 0 failed.** The ignored one is `golden_parity_tile_biome::tile_synthesis_cost_at_256_squared_is_over_the_scope_budget` (a cost measurement, `#[ignore]`).
- Per binary: tests/civ_it/main.rs 180; tests/terrain_it/main.rs 109; tests/assets_it/main.rs 86; unittests src/lib.rs 57; tests/climate_it/main.rs 37; tests/erosion_it/main.rs 34; tests/engine_it/main.rs 27; tests/spatial_it/main.rs 26; tests/render_it/main.rs 23; tests/io_it/main.rs 12; tests/hydrology_it/main.rs 11; tests/golden_parity_orogeny.rs 5; tests/golden_parity_world_structure.rs 5; tests/noise_it/main.rs 3; tests/golden_parity_orogeny_v236.rs 3; tests/rng_it/main.rs 1.
- Caveat: golden tests are only as numerous as their name says; a golden check in a test not named `golden*` is not in this list. The gate "bit-identical" is the pass of these tests (their fixtures hold the JS values); this baseline does not hash the fixtures. Status was matched by test name across binaries; all 619 names appear as ok or ignored in run 1.

## 3. coast_detail digests

Command, run twice (`3_coast_run1.log`, `3_coast_run2.log`; run 1 includes the release compile):

```
COAST_ARMS="b1;c9;w1;k1;f1;c0" COAST_WORLDS="region800,region3200,world40k" cargo test --release -p cartalith-godot --test coast_detail -- --ignored --nocapture --test-threads 1
```

Seeds are the file's defaults (`SEEDS`: 12345, 31337, 4242, 810621, 71077345). Worlds: `region800` (800 km, 2048x1311), `region3200` (3 200 km), `world40k` (40 075 km, 2048x1024, wrapped). Arm meanings (from the file's doc): `b1` belts-off, planet window off; `w1` window on; `k1` + belt zones; `f1` + folds; `c0` + causal belts; `c9` + sheets and rock = the CB-9 world. FNV-1a over the height field bytes.

**Determinism: all 90 digests (and the 90 land shares) are identical between run 1 and run 2.** Both tests passed (exit 0). The harness asserts no number; these values are the new reference. The old CB-9 `c9` digests recorded before the 2026-12-21 fixes are superseded by these.

Identity checks visible in the table: `world40k` `b1` equals `w1` for every seed (the planet world does not move with the window switch); the belts-off arms `b1`/`w1`/`k1`/`f1` use the pre-CB-9 code paths.

| world | seed | arm | land share | height digest (run 1) | run 2 digest | identical |
|---|---|---|---|---|---|---|
| region800 | 12345 | b1 | 0.3001 | `0xf8a3a0765323d0e3` | `0xf8a3a0765323d0e3` | yes |
| region800 | 12345 | w1 | 0.3013 | `0x3f38aa876b6245a9` | `0x3f38aa876b6245a9` | yes |
| region800 | 12345 | k1 | 0.3013 | `0x3f38aa876b6245a9` | `0x3f38aa876b6245a9` | yes |
| region800 | 12345 | f1 | 0.3013 | `0x3f38aa876b6245a9` | `0x3f38aa876b6245a9` | yes |
| region800 | 12345 | c0 | 0.3006 | `0x36b1ef1cd72c30eb` | `0x36b1ef1cd72c30eb` | yes |
| region800 | 12345 | c9 | 0.3021 | `0xd63a7ca656f55a4e` | `0xd63a7ca656f55a4e` | yes |
| region800 | 31337 | b1 | 0.3011 | `0x4de295c010231f3a` | `0x4de295c010231f3a` | yes |
| region800 | 31337 | w1 | 0.3021 | `0x8b7242612f12b576` | `0x8b7242612f12b576` | yes |
| region800 | 31337 | k1 | 0.3021 | `0x8b7242612f12b576` | `0x8b7242612f12b576` | yes |
| region800 | 31337 | f1 | 0.3021 | `0x8b7242612f12b576` | `0x8b7242612f12b576` | yes |
| region800 | 31337 | c0 | 0.3013 | `0x010adf2016af682d` | `0x010adf2016af682d` | yes |
| region800 | 31337 | c9 | 0.3023 | `0x39706944f9c95a20` | `0x39706944f9c95a20` | yes |
| region800 | 4242 | b1 | 0.3038 | `0xd53f5bff0c7a4b9a` | `0xd53f5bff0c7a4b9a` | yes |
| region800 | 4242 | w1 | 0.3017 | `0xb28bd3cd51c43eb3` | `0xb28bd3cd51c43eb3` | yes |
| region800 | 4242 | k1 | 0.3017 | `0xb28bd3cd51c43eb3` | `0xb28bd3cd51c43eb3` | yes |
| region800 | 4242 | f1 | 0.3017 | `0xb28bd3cd51c43eb3` | `0xb28bd3cd51c43eb3` | yes |
| region800 | 4242 | c0 | 0.3006 | `0xf95b79c2f52d3ad6` | `0xf95b79c2f52d3ad6` | yes |
| region800 | 4242 | c9 | 0.3012 | `0xf8fd0fc8aec19c27` | `0xf8fd0fc8aec19c27` | yes |
| region800 | 810621 | b1 | 0.3010 | `0x63c403084d1eb77a` | `0x63c403084d1eb77a` | yes |
| region800 | 810621 | w1 | 0.3039 | `0x03b2aa6b66f450a5` | `0x03b2aa6b66f450a5` | yes |
| region800 | 810621 | k1 | 0.3039 | `0x03b2aa6b66f450a5` | `0x03b2aa6b66f450a5` | yes |
| region800 | 810621 | f1 | 0.3039 | `0x03b2aa6b66f450a5` | `0x03b2aa6b66f450a5` | yes |
| region800 | 810621 | c0 | 0.3015 | `0x61faa523cce99ebf` | `0x61faa523cce99ebf` | yes |
| region800 | 810621 | c9 | 0.3019 | `0x21416703a54f7efa` | `0x21416703a54f7efa` | yes |
| region800 | 71077345 | b1 | 0.3002 | `0xd7b11b11932de7e9` | `0xd7b11b11932de7e9` | yes |
| region800 | 71077345 | w1 | 0.3013 | `0x13cf259146ce8751` | `0x13cf259146ce8751` | yes |
| region800 | 71077345 | k1 | 0.3013 | `0x13cf259146ce8751` | `0x13cf259146ce8751` | yes |
| region800 | 71077345 | f1 | 0.3013 | `0x13cf259146ce8751` | `0x13cf259146ce8751` | yes |
| region800 | 71077345 | c0 | 0.3028 | `0xd51405eb8c02a3ee` | `0xd51405eb8c02a3ee` | yes |
| region800 | 71077345 | c9 | 0.3031 | `0x07ebbb0e9b572b12` | `0x07ebbb0e9b572b12` | yes |
| region3200 | 12345 | b1 | 0.3004 | `0xaac8c207401b6850` | `0xaac8c207401b6850` | yes |
| region3200 | 12345 | w1 | 0.3018 | `0xb38a69e36caa1ffa` | `0xb38a69e36caa1ffa` | yes |
| region3200 | 12345 | k1 | 0.3042 | `0x5e683fd1dea250d2` | `0x5e683fd1dea250d2` | yes |
| region3200 | 12345 | f1 | 0.3045 | `0x3ea38c35b77cb60a` | `0x3ea38c35b77cb60a` | yes |
| region3200 | 12345 | c0 | 0.3019 | `0xcf311c13c1e24387` | `0xcf311c13c1e24387` | yes |
| region3200 | 12345 | c9 | 0.3018 | `0x7e7152dc20fdb5c7` | `0x7e7152dc20fdb5c7` | yes |
| region3200 | 31337 | b1 | 0.3011 | `0xb4b823e9980aa227` | `0xb4b823e9980aa227` | yes |
| region3200 | 31337 | w1 | 0.3026 | `0x3eb1b3482664b1f6` | `0x3eb1b3482664b1f6` | yes |
| region3200 | 31337 | k1 | 0.3023 | `0x0ad0629f36715cf8` | `0x0ad0629f36715cf8` | yes |
| region3200 | 31337 | f1 | 0.3016 | `0xaf866822e724ae89` | `0xaf866822e724ae89` | yes |
| region3200 | 31337 | c0 | 0.3024 | `0xb0431be4110e6e4e` | `0xb0431be4110e6e4e` | yes |
| region3200 | 31337 | c9 | 0.3023 | `0xaab7ffc018f495de` | `0xaab7ffc018f495de` | yes |
| region3200 | 4242 | b1 | 0.3014 | `0xb59a6c8cc6ef3af9` | `0xb59a6c8cc6ef3af9` | yes |
| region3200 | 4242 | w1 | 0.3034 | `0x340e4de954682033` | `0x340e4de954682033` | yes |
| region3200 | 4242 | k1 | 0.3035 | `0x6ee60b4a5a1d4537` | `0x6ee60b4a5a1d4537` | yes |
| region3200 | 4242 | f1 | 0.3035 | `0xea874133ad89fa5e` | `0xea874133ad89fa5e` | yes |
| region3200 | 4242 | c0 | 0.3011 | `0x118d2f2b1f430502` | `0x118d2f2b1f430502` | yes |
| region3200 | 4242 | c9 | 0.3011 | `0x4b621cc9468304db` | `0x4b621cc9468304db` | yes |
| region3200 | 810621 | b1 | 0.3003 | `0x29e04e7e72929346` | `0x29e04e7e72929346` | yes |
| region3200 | 810621 | w1 | 0.3039 | `0x3c4a15638ab146a8` | `0x3c4a15638ab146a8` | yes |
| region3200 | 810621 | k1 | 0.3046 | `0x792b42b7fbc45f56` | `0x792b42b7fbc45f56` | yes |
| region3200 | 810621 | f1 | 0.3047 | `0xbae7e865eb416439` | `0xbae7e865eb416439` | yes |
| region3200 | 810621 | c0 | 0.3012 | `0x4391986278d82f2f` | `0x4391986278d82f2f` | yes |
| region3200 | 810621 | c9 | 0.3013 | `0xe5e76f7610e627e5` | `0xe5e76f7610e627e5` | yes |
| region3200 | 71077345 | b1 | 0.3002 | `0x80fe64986eb40c0e` | `0x80fe64986eb40c0e` | yes |
| region3200 | 71077345 | w1 | 0.3025 | `0x0cdf98e79443b13e` | `0x0cdf98e79443b13e` | yes |
| region3200 | 71077345 | k1 | 0.3038 | `0x894d5cf260b21767` | `0x894d5cf260b21767` | yes |
| region3200 | 71077345 | f1 | 0.3034 | `0xb30b6e84fbdc61a2` | `0xb30b6e84fbdc61a2` | yes |
| region3200 | 71077345 | c0 | 0.3013 | `0xc0de63c6ea0c1580` | `0xc0de63c6ea0c1580` | yes |
| region3200 | 71077345 | c9 | 0.3014 | `0x18a444040fe8a108` | `0x18a444040fe8a108` | yes |
| world40k | 12345 | b1 | 0.3006 | `0x2c2f141cff44d088` | `0x2c2f141cff44d088` | yes |
| world40k | 12345 | w1 | 0.3006 | `0x2c2f141cff44d088` | `0x2c2f141cff44d088` | yes |
| world40k | 12345 | k1 | 0.3006 | `0xaacaab4da73a1779` | `0xaacaab4da73a1779` | yes |
| world40k | 12345 | f1 | 0.3006 | `0xaacaab4da73a1779` | `0xaacaab4da73a1779` | yes |
| world40k | 12345 | c0 | 0.3004 | `0x55f575a10240741d` | `0x55f575a10240741d` | yes |
| world40k | 12345 | c9 | 0.3004 | `0x5357836a5dd3d9d8` | `0x5357836a5dd3d9d8` | yes |
| world40k | 31337 | b1 | 0.3006 | `0x3667531979729f95` | `0x3667531979729f95` | yes |
| world40k | 31337 | w1 | 0.3006 | `0x3667531979729f95` | `0x3667531979729f95` | yes |
| world40k | 31337 | k1 | 0.3002 | `0xbe499cb16a0534ac` | `0xbe499cb16a0534ac` | yes |
| world40k | 31337 | f1 | 0.3002 | `0xbe499cb16a0534ac` | `0xbe499cb16a0534ac` | yes |
| world40k | 31337 | c0 | 0.3001 | `0xb8829bcc36057d42` | `0xb8829bcc36057d42` | yes |
| world40k | 31337 | c9 | 0.3001 | `0x0f9e42e995253a6b` | `0x0f9e42e995253a6b` | yes |
| world40k | 4242 | b1 | 0.3024 | `0xd817337ebcc3ae99` | `0xd817337ebcc3ae99` | yes |
| world40k | 4242 | w1 | 0.3024 | `0xd817337ebcc3ae99` | `0xd817337ebcc3ae99` | yes |
| world40k | 4242 | k1 | 0.3013 | `0xa6e0ed85c4521825` | `0xa6e0ed85c4521825` | yes |
| world40k | 4242 | f1 | 0.3013 | `0xa6e0ed85c4521825` | `0xa6e0ed85c4521825` | yes |
| world40k | 4242 | c0 | 0.3003 | `0x2162c0c57fd562ad` | `0x2162c0c57fd562ad` | yes |
| world40k | 4242 | c9 | 0.3003 | `0x6b6421a69344d9c5` | `0x6b6421a69344d9c5` | yes |
| world40k | 810621 | b1 | 0.3002 | `0x24e729a1f80fa646` | `0x24e729a1f80fa646` | yes |
| world40k | 810621 | w1 | 0.3002 | `0x24e729a1f80fa646` | `0x24e729a1f80fa646` | yes |
| world40k | 810621 | k1 | 0.3002 | `0x37d2425ccff2f9c9` | `0x37d2425ccff2f9c9` | yes |
| world40k | 810621 | f1 | 0.3002 | `0x37d2425ccff2f9c9` | `0x37d2425ccff2f9c9` | yes |
| world40k | 810621 | c0 | 0.3002 | `0xed921beca3958ecd` | `0xed921beca3958ecd` | yes |
| world40k | 810621 | c9 | 0.2997 | `0x4846acf60b1f0110` | `0x4846acf60b1f0110` | yes |
| world40k | 71077345 | b1 | 0.3014 | `0xf4944e4c5f059ee9` | `0xf4944e4c5f059ee9` | yes |
| world40k | 71077345 | w1 | 0.3014 | `0xf4944e4c5f059ee9` | `0xf4944e4c5f059ee9` | yes |
| world40k | 71077345 | k1 | 0.3005 | `0xa82dd3461de5f701` | `0xa82dd3461de5f701` | yes |
| world40k | 71077345 | f1 | 0.3005 | `0xa82dd3461de5f701` | `0xa82dd3461de5f701` | yes |
| world40k | 71077345 | c0 | 0.3003 | `0xb46fb14882b96ffc` | `0xb46fb14882b96ffc` | yes |
| world40k | 71077345 | c9 | 0.3003 | `0xcfa7030b66caff91` | `0xcfa7030b66caff91` | yes |

(Run-time `generate` ms is in the raw logs; it is not a measurement and is not part of the gate.)

## 4. World digests and stage timings

Harness: `cartalith-godot/src/device_stage_bench.rs` (`device_stage_bench`, `#[ignore]`). Command, run **three times** as separate processes (`4_stage_bench_A.log`, `_B.log`, `_C.log`), each with 1 untimed warm-up and 5 timed repetitions (`SNAP_REPS=5`):

```
CARGO_TARGET_DIR=C:/cw/r0-target SNAP_REPS=5 cargo test --release -p cartalith-godot --lib device_stage_bench -- --ignored --nocapture --test-threads 1
```

Config printed: `gw=2048 gh=1311 seed=12345 use_gpu=false reps=5 warm=1 rayon_threads=16`. Nothing else was running (see header).

**CPU digest (identical in all three processes):** `terrain=c88c4ad7cf4a64f9 civ=23d3e0d8aa93d235 settlements=43 ways=60 gpu_stages_used=[]`

(The `terrain=632b22...` quoted in the proposal Sec.5 is older and no longer current.)

Timings, median [min..max] ms per stage (harness polls `progress::snapshot()` every ms, so a stage boundary is resolved to about 1 ms; only five of the ten stages were long enough to be reported by the harness):

| stage | invocation A (5 reps) median [min..max] ms | B | C | pooled 15 reps median [min..max] |
|---|---|---|---|---|
| Tectonics | 2253.6 [2248.1..2274.8] (n=5) | 2250.3 [2243.5..2253.2] (n=5) | 2254.4 [2248.2..2261.5] (n=5) | 2251.9 [2243.5..2274.8] (n=15) |
| Volcanism & impacts | 672.3 [671.7..678.8] (n=5) | 673.2 [671.2..676.2] (n=5) | 671.5 [669.1..678.9] (n=5) | 672.3 [669.1..678.9] (n=15) |
| Erosion | 405.4 [403.2..408.6] (n=5) | 406.6 [403.3..407.8] (n=5) | 405.6 [402.3..407.1] (n=5) | 405.7 [402.3..408.6] (n=15) |
| Hydrology | 161.1 [160.9..162.2] (n=5) | 162.7 [160.7..163.8] (n=5) | 163.3 [162.0..165.2] (n=5) | 162.2 [160.7..165.2] (n=15) |
| Climate | 933.9 [924.6..934.7] (n=5) | 928.6 [922.8..933.8] (n=5) | 927.7 [923.0..944.9] (n=5) | 928.6 [922.8..944.9] (n=15) |
| terrain total | 4427.0 [4413.2..4446.2] (n=5) | 4416.1 [4410.3..4433.5] (n=5) | 4437.1 [4408.8..4447.3] (n=5) | 4423.2 [4408.8..4447.3] (n=15) |
| civilisation | 2272.1 [2261.3..2308.7] (n=5) | 2265.7 [2256.5..2292.7] (n=5) | 2267.5 [2257.1..2291.8] (n=5) | 2266.7 [2256.5..2308.7] (n=15) |
| TOTAL | 6699.4 [6675.1..6754.9] (n=5) | 6677.0 [6672.5..6715.6] (n=5) | 6704.4 [6675.2..6726.6] (n=5) | 6700.2 [6672.5..6754.9] (n=15) |

Extra (not asked for, PC GPU compute through wgpu, no windowed Godot, no device): `SNAP_GPU=1 SNAP_REPS=2` (`4_stage_bench_GPU_extra.log`): `terrain=1cc4d6f53d934736 civ=8e0465ff7dce3852 settlements=45 ways=65 gpu_stages_used=["plate_assignment", "base_field_blur"]`; TOTAL 6453.2 and 6457.3 ms. This is the GPU-path digest the Sec.5 gate wants; recorded once in one process on this PC's GPU, so a different GPU may differ.

## 5. Baseline harnesses

`#[ignore]` tests in the workspace: **230 `#[ignore]` test functions** found by scanning `crates/**/*.rs` (par_test reports 232 ignored, which adds 2 ignored doctests). Table with file, test, first doc line and ignore reason: `5a_ignored_tests.tsv`. By crate: cartalith-godot 184, cartalith-civ 31, cartalith-engine 10, cartalith-gpu 1, cartalith-knowledge 1, cartalith-llm 1, cartalith-urban 1, cartalith-vault 1. Almost all are measurements ("Protects: nothing by assertion" or "must never assert a number"); I read the heads of `lod_bridge.rs`, `layer_stack.rs`, `river_gap_harness.rs`, `iterative_network.rs`, `export_raster.rs`, `export_stream.rs` and `engine/src/lib.rs`: none of them asserts a recorded baseline.

Harnesses whose doc says they assert a recorded baseline, run here:

- `fh_r2_baseline` (7 ignored tests, `cartalith-godot/src/fh_r2_baseline.rs`: the M0 hashes of 20 worlds): `cargo test -p cartalith-godot --lib fh_r2_baseline -j 2 -- --ignored --nocapture` -> **7 passed, 0 failed** (debug profile, 40.56 s). Raw `5_fh_r2_baseline.log`.
- `g1_baseline` (5 ignored tests; `g1_0_baseline_columns` asserts the G1-0 governments and manpower hashes): `cargo test -p cartalith-godot --lib g1_baseline -j 2 -- --ignored --nocapture --test-threads 1` -> **5 passed, 0 failed** (debug, 70.61 s). Raw `5_g1_baseline.log` (it prints `G1 (...)`, `EA row`, `G1CMP` and `IA` lines; those printed lines are the digests to diff later).
- NOT RUN: the other 218 ignored tests (render, lake, river, census, timing harnesses). Reason: none asserts a recorded baseline by its own doc; each is a measurement of minutes. The one other file with bars (`river_gap_harness.rs` `river_gap_bars`, about 10 s per seed in release) was not run; add it to the gate list if R1 wants it.

## 6. Sec.7p switch reading

Searched `params_mapping.rs` and `params_it/`: they round-trip the table (`defaults_round_trip_through_every_key`, `every_default_lies_inside_its_own_range`, ...) but **none prints or pins the value of every field** of `params::defaults()` and `WorldParams::defaults()`. So I wrote a **scratch ignored test**, `crates/cartalith-godot/tests/switch_dump.rs`, only inside `C:/cw/r0`, ran it twice, copied it here as **`switch_dump_test.rs.txt`**, and removed it from `C:/cw/r0` (`git status` clean again). It includes `src/params.rs` by path like `params_mapping.rs` does, so it can land as a gate harness (it asserts only that the dumps are non-empty and every `PARAMS` key has a getter).

Command: `cargo test -p cartalith-godot --test switch_dump -- --ignored --nocapture --test-threads 1` (debug). Raw `6_switch_dump_raw.log`; split files:

- `6_dump_app_defaults.txt` (207 lines): `{:#?}` of `params::defaults()` flattened to `WorldParams.<path>: value` lines.
- `6_dump_engine_defaults.txt` (207 lines): the same for `WorldParams::defaults(0, 0, 0)` (the arguments `params::defaults()` itself starts from).
- `6_dump_params_table_get.txt` (200 lines): every `params::PARAMS` key through `params::get`, for the app defaults and the engine defaults, with kind, min, max.
- `6_dump_not_offered.txt` (46 lines): `params::NOT_OFFERED`.
- `6_diff_engine_vs_app.txt`: the diff between the two struct dumps (98 differing app lines), i.e. which Sec.7p switches the app turns on.
- `6_dump_sha256.txt`: sha256 of the four dumps (app defaults `99490df0...`, engine `5ec467e2...`, not-offered `6e52791f...`, table `99df3498...`). The app-defaults dump gave the same sha256 on a second run.

Gate: after each refactor step these four files must be byte-identical (`grep -o "DUMPA|.*"` etc. on the raw log, as in this folder).

## 7. clippy and cargo deny

**clippy, as configured, does not complete.** `cargo clippy --workspace --all-targets` stops on 7 deny-by-default findings in 4 crates (`clippy::approx_constant` x6 in tests of `cartalith-erosion`, `cartalith-llm`, `cartalith-urban`; `clippy::while_immutable_condition` x1 in production `cartalith-civ/src/city_states.rs:226`), and because that last one is in a library, `cartalith-godot` is never checked. Raw `7_clippy_failfast_first_attempt.log` (fail-fast), `7_clippy_keepgoing_as_configured.log`, JSON `7_clippy_asconfigured.json`; the 7 errors are in `7_clippy_errors_as_configured.tsv`. As configured, 390 unique diagnostics (383 warnings + 7 errors) before skipping `cartalith-godot`.

**The comparable count uses `cargo clippy --workspace --all-targets --keep-going -- --cap-lints warn`** (every lint as a warning, every crate checked, exit 0): raw `7_clippy_capped_raw.log`, JSON `7_clippy_capped.json`. Diagnostics de-duplicated by (lint, file, line, column, message), because a lib and its lib-test compile both report the same finding:

- **991 unique warnings**: 932 `clippy::*` and 59 rustc lints (`dead_code` 42, `unused_imports` 8, `unused_mut` 7, `unused_assignments` 1, `unused_variables` 1). 66 distinct lints. (The text log's per-crate "generated N warnings" lines count duplicates; use the JSON figure.)
- Per lint (`7_clippy_per_lint.tsv`), top: clippy::type_complexity 125, clippy::collapsible_if 115, clippy::neg_cmp_op_on_partial_ord 104, clippy::chunks_exact_to_as_chunks 96, clippy::needless_range_loop 57, clippy::excessive_precision 56, clippy::doc_lazy_continuation 55, clippy::too_many_arguments 46, dead_code 42, clippy::needless_borrow 40, clippy::unnecessary_cast 27, clippy::cloned_ref_to_slice_refs 25.
- Per crate (`7_clippy_per_crate.tsv`): cartalith-godot 527, cartalith-civ 183, cartalith-engine 62, cartalith-terrain 39, cartalith-assets 39, cartalith-vault 35, cartalith-urban 30, cartalith-llm 18, cartalith-erosion 15, cartalith-knowledge 12, cartalith-hydrology 10, cartalith-io 7, cartalith-gpu 5, cartalith-spatial 4, cartalith-trace 2, cartalith-climate 1, cartalith-rng 1, cartalith-jsmath 1.
- Gate: a refactor step must not add a warning to this table (compare per lint and per crate), and must not add to the 7 as-configured errors.

**cargo deny** (`cargo deny check`, cargo-deny 0.22.3, from `cartalith-native/`, `deny.toml` present; advisory DB fetched live): `advisories FAILED, bans ok, licenses ok, sources ok`. Exit 1. Raw `7_cargo_deny.log`, summary `7_cargo_deny_summary.txt`. 16 RustSec vulnerabilities, 4 yanked crates, 3 duplicate-crate warnings, 15 wildcard warnings (path dependencies without a version). The 16: zip 8.6.0 (RUSTSEC-2026-0367, 0368, 0369, 0429, 0545, 0546, 0547, 0548), serde_json 1.0.151 (0649, 0650, 0659), zstd 0.13.3 (0391), zstd-safe 7.2.4 (0398, 0403), zstd-sys 2.0.16 (0410), ctutils 0.4.2 (0385). Yanked: pin-project-lite 0.2.17, serde 1.0.229, serde_core 1.0.229, serde_derive 1.0.229. This is a baseline, not a refactor failure; the refactor must not worsen it. (Dependency updates are outside the refactor; the advisories are for the owner.)

## 8. Saves

Existing tests (names in `8_save_tests.tsv`, 119 names, all **passed in run 1**): `cartalith-io` lib unit tests (87 tests selected by name, plus `cartalith-godot`'s `project_bridge::tests::integrate_drainage_save_round_trip_is_stable`), the `io_it` binary (`golden_parity_save_writer`, `golden_parity_real_export` (the real HTML app export), `legacy_records_import`, `reference_geojson_round_trip`, `golden_parity_tiles`), and in `cartalith-godot`'s `params_it` binary `save_round_trip::*` (`a_generated_world_survives_save_and_reload`, `a_world_with_no_channels_still_writes_a_full_strahler_raster`), `project_round_trip::*` (`a_real_world_survives_the_tree_and_regenerates_bit_for_bit`, `a_flat_legacy_export_still_opens_through_the_project_reader`, `the_real_html_app_export_opens_as_a_flat_project`, `the_tree_is_the_tree_the_specification_publishes`; `measure_a_real_save` runs in the ordinary suite) and `project_document_channel::*` (`a_caller_owned_document_survives_the_archive_byte_for_byte` and four more), plus `params_mapping` tests on loading saves without newer keys (`a_save_without_integrated_drainage_reloads_with_it_on` and its siblings).

Gap: I found **no test that opens an old (owner or fixture) save and re-saves it byte-identical** as the Sec.5 "Saves" gate states. The closest are the document-channel byte-for-byte test and `a_real_world_survives_the_tree_and_regenerates_bit_for_bit`. If R1 wants the stated gate, a fixture and test must be added first. The `cartalith-io/tests/fixtures` folder and the `D:\...\CARTALITH` owner saves were not touched.

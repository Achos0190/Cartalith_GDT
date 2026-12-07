# Evidence: Ruling JP landed, the three exact speed-ups (2026-12-07)

What was built, the gates it passed, and the before/after measurements the owner asked for. The research behind it is
`PERFORMANCE_TECHNIQUES_RESEARCH.md` (sections 3, 6, 7); the ruling is `LARGE_ITEM_RULINGS.md` Ruling JP. Status is
`STATUS.md`'s ("Ruling JP landed").

Base tree for every "before": `origin/main` `b5e8574d` (Ruling JN, `lake_inflow_fill`, which moves lakes, so the research
document's section 7.4 digests are stale; the digests below are re-derived on this tree). Every "after" is the same tree
plus this change, both built by the workspace's own release profile (`lto = "fat"`, `codegen-units = 1`).

## 1. What landed

| # | Change | Symbol | Equality test (old form kept test-only) |
|---|---|---|---|
| 1 | Cache-blocked vertical blur: 16 adjacent columns a task (`BOX_V_BLOCK`), each column its own `f64` running sum in the old order, block-major scratch copied back a row a task; `box_h`'s three wraps division-free | `cartalith_terrain::box_v`, `box_h` (so `gauss_blur`) | `blur_tests::box_v_matches_the_column_at_a_time_form`, `box_h_matches_the_division_form`, `gauss_blur_matches_the_old_passes` (old `box_h`/`box_v` copied into the test module) |
| 2 | Branch-light sift-down (smaller child by a select, one branch a level); a `debug_assert!` against a NaN priority at `push` | `cartalith_erosion::MinHeap::pop`, `push` | `minheap_matches_the_previous_pop_for_pop` (the previous `pop` copied into the test, whole heap array compared slot for slot, ties, `-0.0`/`+0.0`, infinities), the existing `minheap_matches_the_swap_form_pop_for_pop`, and `minheap_push_refuses_a_nan_priority` |
| 2b | Division-free wrap, one helper `cartalith_jsmath::wrap_index(v, w)` (exact for every `v`, `w >= 1`) at the 14 hot sites of the research's `v1` list: `stream_power_routing` (2), both `mfd_area_scatter_*` (3), `glacial_core`, `lowest_neighbour`, `route_sediment`, `build_routing_surface_with`, `d8_receiver`, `build_channels_core`, `wb_visit`, `cc_visit`, `road_dijkstra_multi` | `cartalith-erosion`, `-hydrology`, `-civ`, `-terrain` | `cartalith_jsmath::tests::test_wrap_index_equals_the_division_form` (against `((v % w) + w) % w`, widths 1 to 4096, `i64` extremes); each site is held by the crate's own tests (section 3 below) |
| 3 | The `open` queue holds one packed `u64` `(key << 32) \| index` instead of a `(u32, u32)` pair | `cartalith_hydrology::build_routing_surface_with` | `routing_surface_tests::the_packed_key_surface_matches_the_pair_key_surface` (the whole old function copied into the test module; both tilts, wrapped and not, 1- and 2-wide grids, and 40 tie-rich seeds a shape whose raised cells land exactly on open cells' heights) |

`road_dijkstra_at_head` has the same expression and was **not** changed: it is not in the research's ranked table.

## 2. Gate 1: bit-identical output

The terrain digest hashes `field`, `temperature`, `rainfall`, `flow_discharge` and `river_mask`; the civ digest hashes
every settlement and way (`device_stage_bench`). Same tree, `base` and `new` binaries (`cartalith_godot` release test
binaries, MD5 `2e67602b...` and `fae36941...`), `params::defaults()`, CPU path.

| Frame | Digest, `base` and `new` in all 5 timing runs each | Equal |
|---|---|---|
| region 2048 x 1311 (800 km), seed 12345 | `terrain=9b2a4a8a45c5dba0 civ=b9af87aad3fc9260 settlements=47 ways=65` | yes |
| world 2048 x 1024 (40 075 km), seed 12345 | `terrain=8291e2d4492fe203 civ=f939826c6b330d52 settlements=49 ways=75` | yes |

The world's civ digest differs from the research's section 7.4 (`2830ecd0...`, 47 settlements, 70 ways): that is Ruling
JN, as the brief said, not this change.

Six more configurations, `base` against `new`, one run each (`logs/digest/`): seed 777, seed 4242 and "app" (36 plates,
no villages, the plate-derived peak, seed 99), each in both frames. **All six equal.**

| Config | Frame | Digest (both builds) |
|---|---|---|
| seed 777 | region | `terrain=14b4ef522c084c33 civ=0a903fe2cf6972fe settlements=44 ways=68` |
| seed 777 | world | `terrain=57af1ba5a6047000 civ=8305c243d007dbfe settlements=48 ways=71` |
| seed 4242 | region | `terrain=58433dac2b03ba0c civ=37417f03bad1c5df settlements=41 ways=62` |
| seed 4242 | world | `terrain=e52fe8636689052f civ=91af7d1c13edde07 settlements=47 ways=65` |
| app, seed 99 | region | `terrain=346ef8210f3931f7 civ=4fc36e997fc2bfc4 settlements=43 ways=68` |
| app, seed 99 | world | `terrain=1a2e2beedf2066a6 civ=90d168ad166a8bdb settlements=53 ways=66` |

Goldens and the §7p switch paths: `cargo test --workspace --no-fail-fast` on the final tree, **10 365 passed, 0 failed,
220 ignored** on the tree rebased onto `5b16945d` (10 363 before the rebase; 304 test binaries; `target` debug profile, so the `debug_assert!` in `MinHeap::push` is live across every
test that fills). The 12 ignored baseline tests (`fh_r2_baseline::`, `g1_baseline::`, CLAUDE.md's "Change generated
output" rule, run as the release test binary with `--ignored`): **12 passed** (`logs/baseline_new.log`, 161 s).

## 3. Gate 2: a mutant for each change, and each wrap site

`mutants.py`: exact literal replace of the Nth occurrence (asserted), restored in a `finally`, the file's hash checked
against its pre-run value after every mutant, `BUILD_ERROR` kept apart from `SURVIVED`, a green control first, the
tree otherwise idle (no measurement build running in the worktree; the measurements were done earlier, from the copied
binaries). `logs/mutants_final.log`, on the final tree: **control green, 24 of 24 mutants KILLED, none survived.**

| Mutant | Killed by |
|---|---|
| `wrap_index`: `v >= w` to `v > w` | `test_wrap_index_equals_the_division_form` |
| `box_v`: last block read at full width | `box_v_matches_the_column_at_a_time_form` |
| `box_v`: window end `yi + r + 1` to `yi + r` | same |
| `box_h`: wrap end `xi + r + 1` to `xi + r`; wrap start `xi - r` to `xi - r + 1` | `box_h_matches_the_division_form`, `gauss_blur_matches_the_old_passes` |
| `pop`: right child on a tie (`<` to `<=`) | `minheap_matches_the_previous_pop_for_pop` and the swap-form test |
| `pop`: stop test `>=` to `>` | same |
| `push`: the NaN `debug_assert!` removed | `minheap_push_refuses_a_nan_priority` |
| routing surface: index above the key in the packed word | `the_packed_key_surface_matches_the_pair_key_surface` |
| routing surface: the equal-height tie rule reads the low bits | same (needed the tie-rich seeds; the first fixture let this mutant survive, which is why they exist) |
| each of the 14 wrap sites, `nx` to `nx + 1`: erosion `lib.rs` (5), `passes.rs` (3), hydrology (3), civ `wb_visit`/`cc_visit`/`road_dijkstra_multi` (3) | the crate's own tests (the golden-parity and fill tests) |

## 4. Measurements

### 4.1 Machine and method

AMD Ryzen 7 9800X3D (8 cores, 16 threads, 96 MB L3), Windows 11, rustc as installed, the workspace's release profile.
**The machine is shared with other sessions' agents and was not idle.** Every stage run was preceded and followed by a
`LOAD` line (count of other `cargo`/`rustc`/`link`/Godot/test-binary processes, and an instantaneous CPU % from CIM; the
"after" sample is taken the moment the run ends, so it includes the run's own tail, and a CIM query itself costs a
little). In round 1 two such foreign processes were running (a Godot and a `cargo`); in rounds 2 to 5 there were none,
and the CPU % read between 2 and 100 around runs (a 100 once, after round 1's `base` world run, with the foreign processes still up). The full per-run table is in `logs/stage_combined.txt`.
Both builds were run **alternately in the same round** (odd rounds base first, even rounds new first), each in its own
process, 5 s apart, so a round's pair shares most of whatever load there was.

- **Stage benchmark:** `device_stage_bench` (`run_stage_jp.sh`), `SNAP_REPS=2 SNAP_WARM=1`, five rounds, so 10 samples
  a build a frame; region 2048 x 1311 at 800 km and world 2048 x 1024 at 40 075 km, seed 12345, CPU path, 16 rayon
  threads. `stage_combine_jp.py` pools the samples.
- **Micro-benchmarks:** `zz-perf-bench-jp/` (the research's `zz-perf-bench`, run from a scratch workspace outside the
  repository). Each holds the old loop verbatim beside the landed one (the landed `wrap_index`, `box_v` and `pop` copied
  in), checks the outputs bit for bit (every `bit-identical=` line in `logs/micro/` reads `true`), and times them
  interleaved after one warm-up. 9 reps, two separate processes a case (pass A, pass B); machine load 0 foreign
  processes, CPU 1 to 39 % at the case boundaries. Input: the same synthetic 6-octave fBm as the research (a proxy for
  real pits, flats and coasts, **not** the tectonic field).
- Per `MISTAKES.md`, a difference is called **established** only where it holds in same-round pairs (stage) or the
  min..max ranges do not overlap (micro).

### 4.2 Micro-benchmarks, old against new (ms, median (min..max), 9 reps)

| Loop | Frame | Old, pass A / B | New, pass A / B | Change A / B |
|---|---|---|---|---|
| Stream-power fill + receivers (`stream_power_routing`: the 8-neighbour wrap and `MinHeap::pop`) | world | 194.1 (191.3..199.4) / 193.5 (190.8..207.0) | **133.5 (132.9..134.6)** / **133.6 (131.2..135.9)** | -31.2 % / -31.0 % |
| same | region | 219.3 (217.0..225.3) / 223.5 (218.3..271.1) | **179.8 (177.6..180.9)** / **191.6 (178.8..230.4)** | -18.0 % / -14.3 % |
| Routing surface (`build_routing_surface_with`, `FillTilt::Breadth`: packed key and wrap) | world | 86.7 (86.0..89.1) / 88.8 (88.1..90.6) | **63.6 (63.1..64.3)** / **65.4 (64.0..66.1)** | -26.6 % / -26.3 % |
| same | region | 107.6 (107.2..108.4) / 108.8 (106.5..118.6) | **89.3 (88.3..89.8)** / **89.8 (88.8..91.0)** | -17.0 % / -17.4 % |
| Gaussian blur, 3 x (H + V), radius 12 (`gauss_blur`: blocked `box_v` and `box_h` wrap) | world | 38.8 (37.8..39.8) / 40.0 (38.0..40.2) | **5.2 (4.7..5.5)** / **5.1 (4.9..5.6)** | -86.7 % / -87.2 % |
| same | region | 47.6 (46.6..49.0) / 48.0 (47.5..49.9) | **6.1 (5.6..6.2)** / **5.9 (5.8..6.1)** | -87.2 % / -87.6 % |

The min..max ranges are apart in both passes for every row except the region fill in pass B (old 218.3..271.1, new
178.8..230.4: a load spike in one rep of each; the medians, and pass A's clean ranges, still separate them). Against the research's section 7.2 (same loops at
`7d88be13`): fill -28 % world, -17 to -19 % region; routing -21 % world, -16 to -18 % region; blur about 8x. These are
the same within a few points.

### 4.3 Stage benchmark, `base` against `new` (s, median (min..max), 10 samples a cell)

"Same-round pairs": rounds, of 5, in which `new`'s two samples have a lower median than `base`'s two (below) and in
which both of `new`'s samples are below both of `base`'s (apart).

| Frame | Stage | base | new | Change | below / apart of 5 |
|---|---|---|---|---|---|
| region | Tectonics | 3.070 (2.785..4.098) | 2.373 (2.316..4.140) | -22.7 % | 4 / 2 |
| | Volcanism & impacts | 0.798 (0.770..1.245) | 0.736 (0.700..1.049) | -7.7 % | 4 / 3 |
| | Erosion | 0.521 (0.500..0.647) | 0.456 (0.424..0.974) | -12.4 % | 4 / 4 |
| | Hydrology | 0.185 (0.174..0.246) | 0.171 (0.167..0.240) | -7.6 % | 5 / 3 |
| | Climate | 1.074 (1.046..1.401) | 0.964 (0.948..1.538) | -10.2 % | 4 / 4 |
| | **terrain total** | **5.826 (5.308..7.018)** | **5.068 (4.577..6.721)** | **-13.0 %** | **5 / 2** |
| | civilisation | 3.051 (2.739..3.515) | 2.892 (2.618..3.888) | -5.2 % | 3 / 2 |
| | **TOTAL** | **8.838 (8.046..10.218)** | **7.954 (7.292..10.025)** | **-10.0 %** | **4 / 2** |
| world | Tectonics | 2.951 (2.568..3.554) | 2.071 (2.045..2.770) | -29.8 % | 5 / 5 |
| | Volcanism & impacts | 0.657 (0.626..1.207) | 0.567 (0.553..0.678) | -13.6 % | 5 / 5 |
| | Erosion | 0.448 (0.408..0.901) | 0.323 (0.313..0.342) | -27.8 % | 5 / 5 |
| | Hydrology | 0.193 (0.180..0.332) | 0.170 (0.165..0.217) | -11.8 % | 5 / 4 |
| | Climate | 0.921 (0.896..1.742) | 0.778 (0.769..1.057) | -15.5 % | 5 / 5 |
| | **terrain total** | **5.286 (4.695..6.528)** | **3.902 (3.873..5.052)** | **-26.2 %** | **5 / 5** |
| | civilisation | 2.940 (2.880..4.198) | 2.820 (2.770..3.387) | -4.1 % | 3 / 3 |
| | **TOTAL** | **8.326 (7.595..10.726)** | **6.793 (6.680..8.439)** | **-18.4 %** | **5 / 5** |

**Reading it.**

- **World frame: established on the same-round rule** the research used (all five same-round pairs apart for terrain
  total and TOTAL, and for every terrain stage but Hydrology's 4 of 5). The pooled ranges still overlap (terrain total
  4.695..6.528 against 3.873..5.052) because a few `base` samples were slow, so by the strictest reading (pooled
  min..max apart) it is not. **Region frame: likely, not established**: terrain total and TOTAL are below in 5 and 4 of
  5 rounds and apart in 2, the pooled ranges overlap, and it is the smaller gain (-13 % terrain, -10 % total). The stages that carry it are Tectonics, Erosion and Climate (the blur and the fill both run inside
  Tectonics and Erosion, research section 7.3).
- **Civilisation** moved -5.2 % (region) and -4.1 % (world) with 3 of 5 rounds below in each: only the wraps in
  `wb_visit`, `cc_visit` and `road_dijkstra_multi` changed there. Suggestive, **not established**; do not quote it as a
  gain.
- Against the research's section 7.3 `v4` (region -13.4 % terrain, -8.3 % total; world -20.9 % terrain, -15.9 % total,
  the world figure then "partly load"): this run's -13.0 % / -10.0 % and -26.2 % / -18.4 % are the same size, the world
  figure larger, on a tree that now also carries Ruling JN. The research suspected part of its world figure was load on
  `base`; here `base`'s world range (4.695..6.528) is lower than the research's loaded one and `new`'s (3.873..5.052)
  still lies below it, with five of five pairs apart.
- Only the PC was measured. The 6T and the Pad 3 (where division is not cheaper and the caches are smaller) are
  unmeasured; the research expected more there (section 8), and that is an expectation, not a result.

## 5. Not verified

- The two handsets (above). Nothing was built for Android.
- A profile (the research's rank 5) was not run; the split of the terrain gain between the blur and the heap in the
  stage figures is read from the micro-benchmarks, not from a profile.
- The micro-benchmark's "new" columns are verbatim copies of the landed code in a scratch crate, not calls into the
  workspace crates (their functions are private); the stage benchmark is the end-to-end figure on the real code.
- Machine load: shared, disclosed in section 4.1; the stage ranges include it.

## 6. Reproduce

Scratch worktree off the base commit for `base`, then the same plus the change for `new`; `CARGO_TARGET_DIR` under
`C:/cw`; `cargo test --release -p cartalith-godot --lib --no-run -j 4`, copy the printed executable (the same file name
is overwritten by the second build, so copy it between builds) as `bench_base.exe` and `bench_new.exe` into one folder,
then `run_stage_jp.sh` (rounds), `run_digest.sh` (six more digests), `python -I stage_combine_jp.py stage`. Micro: copy
`zz-perf-bench-jp/` into a scratch workspace with `cartalith-noise`, `cargo build --release -p zz-perf-bench`, then
`run_micro_jp.sh` and `python micro_table.py`. Mutants: `python -I mutants.py` from a worktree holding the final tree
(edit its `ROOT`), alone. Only `APPDATA`, `LOCALAPPDATA` and `CARTALITH_CONFIG_PATH` may be pointed at scratch.

# Ruling JN: a shallow pool fills as far as its inflow pays (2026-12-07)

Ruling JN (`LARGE_ITEM_RULINGS.md`, 2026-12-07) on the row "Lake balance, Ruling JN" (measured in
`../lake-balance-2026-12-07/README.md`, finding 4): drop `lake_pools`' second `LAKE_DEPTH` margin behind a new hidden
section 7p switch and re-pick the runoff share so whole-map lake totals stay near the owner's 2026-11-13 calibration.

Symbols: `cartalith_civ::lake_balance::{lake_pools, apply_lake_balance, inflow_fill_level, RUNOFF_SHARE,
RUNOFF_SHARE_FILL}`, `WorldParams::lake_inflow_fill`, `render::{LakeBalanceInputs, water_bodies_floored_balanced}`.

## The rule

- **Before (the margin rule, still what `lake_inflow_fill` off runs):** a pool's cells are walked lowest first while their
  evaporation is paid by the inflow; the balanced level is the bed of the first unpaid cell; a paid cell is lake only
  if it stands a further `LAKE_DEPTH` (0.004) under that level. A pool shallower than two `LAKE_DEPTH`s therefore held no
  cell until it spilled, then every cell: all lake or all playa.
- **After (switch on):** a pool that does not spill holds every paid cell whose drawn surface stands above its bed,
  `min(fill, inflow_fill_level(level)) - LAKE_DEPTH > field`, where `inflow_fill_level` is the largest f32 whose drawn
  surface (`- LAKE_DEPTH`, the shore test of `render::shore_margins_with`) is not above the level. `apply_lake_balance`
  lowers the pool's fill to that same surface, so the drawn shore contours exactly the classified water. A cell whose
  bed is at the level is shore. A spilling pool is unchanged.
- Held cells now grow one cell at a time with the share, the "fill to the level the budget reaches" of the ruling
  (`a_shallow_pool_holds_what_its_inflow_pays_for_with_no_staircase`).

## The share: target and result

**Target** (the owner's 2026-11-13 choice of `RUNOFF_SHARE`, `DELTA_GEOMETRY_RESEARCH.md` 14.10): lake area as the app
draws it (floored, GPU on; `tests/params_it/lake_runoff_measurement.rs`) on 246371 (2048 x 1311), 483920 and 912345 (1024 x 656),
all 40 075 km, near its size before basin routing (the owner's bar: within about 20 %). Added for this ruling: near what
the margin rule draws at 0.58 today, so the switch does not move the calibrated totals.

`runoff_calibration_gpu.txt` (`BR_GPU=1`, the tree rebased onto `cff5c36e`, constant at 0.45; the sweep read the same on
the tree before the rebase): the "inflow fill (Ruling JN) share sweep" lines and the "inflow fill at RUNOFF_SHARE_FILL" line.
Lake cells, against before basin routing / against the margin rule at 0.58:

| share | 246371 | 483920 | 912345 | worst |
|---|---|---|---|---|
| margin rule, 0.58 (shipped) | 150 865 (+1.8 % / 0) | 90 452 (+0.8 % / 0) | 18 991 (+9.5 % / 0) | 9.5 |
| inflow fill, 0.40 | 155 706 (+5.1 / +3.2) | 91 216 (+1.6 / +0.8) | 16 259 (-6.3 / -14.4) | 14.4 |
| inflow fill, 0.42 | 156 873 (+5.9 / +4.0) | 91 257 (+1.7 / +0.9) | 16 832 (-3.0 / -11.4) | 11.4 |
| **inflow fill, 0.45 (chosen)** | **158 633 (+7.1 / +5.1)** | **91 321 (+1.7 / +1.0)** | **17 692 (+2.0 / -6.8)** | **7.1** |
| inflow fill, 0.50 | 161 558 (+9.1 / +7.1) | 91 425 (+1.9 / +1.1) | 18 997 (+9.5 / +0.0) | 9.5 |
| inflow fill, 0.58 | 166 212 (+12.2 / +10.2) | 91 600 (+2.1 / +1.3) | 18 999 (+9.5 / +0.0) | 12.2 |

`RUNOFF_SHARE_FILL` = **0.45**: every world within 7.1 % of both references (the shipped rule's worst is 9.5 %), inside
the owner's 20 % on every world. The area moves smoothly with the share on every world (no step between 0.25 and
0.58; 912345 saturates near 0.50, where its large basin fills to its spill). The 2026-11-13 readings were +7, -19 and
+15 % at 0.58; the tree has moved since (other generation changes), so both references were re-read on today's tree.
`RUNOFF_SHARE` stays 0.58 for the margin rule, so a world made before the ruling regenerates with its lakes: a
**deviation from the brief's wording** ("`RUNOFF_SHARE` re-picked"), taken because a single constant would move every
pre-ruling world when it regenerates, which section 7p forbids.

Test `the_inflow_fill_share_is_inside_the_measured_window` pins 0.43 to 0.50 (worst world within 10 % on both counts).

## Pins and fixtures

- `fh_r2_baseline::AT_CURRENT`: relations moved on 7 of 20 rows; `G1_0`: manpower on 8 of 20; EA-0: the default standing
  triple (132, 14, 144) -> (133, 14, 143) and the six sweep hashes. Old values kept in each row's comment.
- Attribution: with `lake_inflow_fill` forced off in `params::defaults()` (restored, hash checked) 11 of the 12 ignored
  tests held on the old pins; the twelfth failed on 12345 / 800 / 24's belief column alone, which reads the same with
  the switch on and off and on `cff5c36e` without this change: a move on main between `f501566b` and `cff5c36e`, not
  bisected, re-recorded here and routed in `OUTSTANDING_WORK.md`. 12 of 12 green after the re-record.
- `knowledge_eval_71077345.json` regenerated (`knowledge_bridge::regenerate_knowledge_fixtures`): with the switch forced
  off `committed_fixture_worlds_equal_what_the_engine_produces_today` passed on the old fixture; 24601 and 9137 did not
  move; `cartalith-knowledge`'s tests green after.

## Mutants (`mutate.py`, exact literal, occurs once, restored and hash-checked; run alone in the tree)

M1 fill branch never taken, M2 switch ignored (fill always), M3 drawn level without `+ LAKE_DEPTH`, M4 no `next_down`,
M5 hold every paid cell, M6 share outside its window, M7 shares swapped in the render funnel, M8 `when()` drops the rule,
M9 funnel ignores the rule, M10 app default off, M11 not withheld from the assistant, M12 tile-cache key ignores the
switch: 12 killed. (A first pass ran beside a measurement build in the same tree and contaminated it; the measurement
was re-run alone. `MISTAKES.md`, Mutation-test.)

## Before and after on the harness worlds: lake cells, pools paid against held

`removed_share_gpu.txt` (`tests/params_it/lake_removed_share_measurement.rs`, `LRS_GPU=1`, the rebased tree). Every pool above
sea, no area floor, the shipped `lake_pools` under both rules; before = the margin rule at 0.58 (shipped), after = the
inflow fill at 0.45. "Paid" is what the inflow pays for in pools that do not spill; "held" is what the rule keeps.

| world | lake cells before -> after | non-spilling pools, paid / held: before | after | pools paid for a cell holding none: before -> after |
|---|---|---|---|---|
| o51203 (the owner's, 2048 x 1024) | 6 232 -> 7 310 (+17 %) | 1 452 / 42 (3 %) | 1 123 / 1 123 | 14 -> 0 |
| o51203, owner window (35..295, 50..463) | 2 417 -> 2 428 (+0 %) | 67 / 41 | 52 / 52 | 0 -> 0 |
| h246371 (2048 x 1311) | 28 984 -> 36 762 (+27 %) | 33 375 / 18 011 (54 %) | 25 912 / 25 906 | 17 -> 4 |
| a483920 (40 075 km) | 7 326 -> 8 195 (+12 %) | 1 155 / 7 (1 %) | 884 / 883 | 4 -> 0 |
| a912345 (40 075 km) | 18 987 -> 17 688 (-7 %) | 8 / 0 | 12 986 / 12 986 | 3 -> 0 |
| h483920 (1 200 km) | 10 185 -> 10 128 (-1 %) | 9 / 0 | 4 719 / 4 719 | 2 -> 0 |
| h912345 (1 200 km) | 19 191 -> 18 977 (-1 %) | 17 923 / 14 112 (79 %) | 13 898 / 13 898 | 2 -> 0 |

- **The cliff is gone:** under the inflow fill a non-spilling pool holds what its inflow pays for (100 % on every world).
  The 7 cells on 246371 and 483920 that are paid and not held are cells whose bed is exactly at the balanced level (a
  flat pool floor), which the rule draws as shore (`a_cell_at_the_level_is_the_shore_not_the_lake`); 246371's 4 pools
  "paid for a cell, holding none" are such flats.
- **Why 246371 reads +27 % here and +5.1 % in the calibration:** the same absolute gain, about 7 800 cells (28 984 ->
  36 762 here; 150 865 -> 158 633 there), over a different base: the calibration counts every lake cell the app draws
  (the Ruling CC floor and the forced lakes included), this harness only the balanced pools above sea.
- 912345's large basin: at 40 075 km it spills at 0.58 (the margin rule holds it whole, 18 987 cells); at 0.45 it does
  not, and the fill holds the 12 986 cells its inflow pays for (17 688 in all, -7 %). The margin rule's own sweep jumps
  14 456 -> 18 987 between 0.45 and 0.50 as the basin reaches its spill; the fill's rises 17 688 -> 18 993. At 1 200 km
  the basin does not spill at 0.58 and the margin rule holds 14 112 of the 17 923 cells paid; the fill at 0.45 holds
  all 13 898 paid (18 977 in all, -1 %).
- The share sweep in the same file shows the inflow fill's totals rising smoothly with the share on every world, where
  the margin rule's move in steps (51203: 5 819 -> 6 185 between 0.33 and 0.35, then flat to 0.58, then 7 499 at 0.70).

## Frames (windowed, desktop 1 600 x 900, opened)

`run_arm.sh` (a copy of the 2026-12-07 recipe; scratch `USERPROFILE`, `APPDATA`, `LOCALAPPDATA` and
`CARTALITH_CONFIG_PATH`; `C:/cw/.win_lock` held only while Godot ran): `_rivercomb_probe.tscn` on the owner's 51203
parameters, `--set lake_balance=true,lake_inflow_fill=false` (`margin_*`) against `...=true` (`fill_*`), relief view,
x1 / x4 / x16 centred on cell (252, 483), the 1 255-cell pool of the cliff. Release DLL built 22:02:47 from sources last
changed 21:42:56 (`cartalith-civ/src/lake_balance.rs`, `cartalith-godot/src/{lib,params,render}.rs`).

- `margin_relief_z16.00.png`: the pool is a pale playa with the river drawn across it, though its inflow pays for 85 %
  of it. `fill_relief_z16.00.png`: a lake over most of the basin with a thin pale playa rim (the unpaid upper cells),
  its shore crenellated at x16 where x4 shows a smooth outline (zoom gains detail); the small pool below it is a lake
  too. Every other lake in the frame is the same in both arms.
- x4: the same pool, playa against lake; nothing else in the frame differs. x1: the two arms are indistinguishable at
  whole-map scale.
- Probe lines (`probe_summary.txt`): river cells under a drawn lake, whole map 1 798 (margin) -> 2 225 (fill); in the
  owner window 513 in both. The probe's "every parameter reads back" check fails on three rows in both arms
  (`tect.plates`, `tect.vel`, `volc.count`: the same three in both arms, keys the lake code does not read; not
  investigated here), not on any lake key.
- Seen, not changed: a pool that does not spill still has the river routed through it and out (Ruling ET moves no flow
  or channel), so the new lake has a drawn outflow; it did under the margin rule too, across the playa.

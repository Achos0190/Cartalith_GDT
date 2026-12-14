# Lake balance re-measured, 2026-12-07 (main `cb01d5f4`)

Row: `OUTSTANDING_WORK.md` (Rivers) "Lake balance: the owner's 51203 window not re-measured; removed share 93/65/65 %
vs harness 74-90 % unexplained; never looked at windowed". Symbols opened: `cartalith_civ::lake_balance::lake_pools`,
`apply_lake_balance`, `RUNOFF_SHARE` (0.58), `render::water_bodies_floored_balanced`, the harnesses
`tests/params_it/lake_balance_harness.rs`, `lake_balance_generation.rs`, `lake_runoff_measurement.rs`,
`river_basin_routing_measurement.rs`, and the new `tests/params_it/lake_removed_share_measurement.rs`.

## Where the figures came from

The triple "93/65/65" and the band "74-90 %" first appear in the backlog row of audit C (2026-11-12,
`archive/OUTSTANDING_WORK_ARCHIVE_2026-11-22.md`, the Lake filling row). **No log, table or test output in the repository
carries them**, and the definition of "removed share" was never written down, so the original run cannot be
reproduced. What was done instead: every plausible reading, side by side, on the same worlds
(`removed_share_today_cpu.txt`, `removed_share_audit_era_cpu_basin_off.txt`, `owner_51203_gpu_pools.txt`).

## Findings

1. **The two sets of figures are two different measures on two different inputs, not two implementations.**
   `lake_pools` is called by the harness and by generation; the new harness asserts, over the whole map, that its own walk
   equals `apply_lake_balance`'s report cell for cell (mutants of both counters killed).
   Inputs that differ between the harness and the app: map width (the harness runs 483920 and 912345 at 1 200 km,
   the app at 40 075 km), GPU on or off, basin routing (not in the rules until 2026-11-13), the runoff share (1.0 in the
   harness and in Ruling ET's table, 0.58 since 2026-11-13) and the unit (lakes, rain-test lake cells, or all pool cells).
   On the same world the dried share of the rain-test lake cells moves with them: 246371, 58 % (basin routing off, share
   1.0), 35 % (on), 73 % (off, 0.58), 64 % (on, 0.58); 483920 at 1 200 km 0 % at either share, at 40 075 km 22 % and 36 % (basin routing on).
2. **The "93" reproduces as the owner window of seed 51203, GPU on, at the shipped share: 311 of 334 rain-test lake
   cells dried (93 %); 96 % on the CPU path.** Likewise 246371 at the shipped share dries 64 % of its rain-test lake cells and
   leaves 65 % of its pool cells unheld. These are candidate readings: the original definition is not recoverable. "74-90 %"
   is not reproduced by any lake-cell measure; the share of pool cells that sit in non-spilling pools is 85-87 % on 246371
   (both shares, both rule sets) and 81-86 % on 912345 at 0.58.
3. **"Removed" is a misleading headline.** In the owner's window the balance dries 311 rain-test lake cells and holds
   2 394 other cells: 334 lake cells become 2 417 (7x). The removed cells are the crater lake's rim (a dark, wedge-shaped
   rain-test lake, `frames/off_relief_z04.00.png`, lower left, becomes a small round lake and a pale playa) and small
   pools; the large new lakes are river-fed pools the rain test left dry. Net, whole map: 3 173 to 6 232 cells.
4. **A real discontinuity, found by the new columns.** `lake_pools` keeps a balanced cell only if it stands `LAKE_DEPTH`
   under the lowered level, a second margin on top of the one that defines the pool under its spill level. In a
   shallow pool that second margin deletes water the inflow pays for. Seed 51203 (the app's world), share 0.58: the pool at
   cell (252, 483), 1 255 cells, inflow 2 311 against 2 723 evaporation at the spill (85 % paid), deepest cell 2.05
   `LAKE_DEPTH` under the spill, holds **0** cells (a full lake at share 1.0); the pool at (1913, 795), 199 cells, 79 %
   paid, 1.75 deep, holds 0. Across non-spilling pools the inflow pays for 1 452 cells and the margin holds 42 (3 %); on 483920 at 40 075 km,
   1 430 paid and 1 held. The shipped total is a staircase in the share (`share sweep` lines: 483920 at 40 075 km 7 319 to 7 352
   cells from share 0.30 to 0.70, then 8 801 at 1.0; 912345 at 40 075 km 14 408 at 0.45, 18 529 at 0.50), where dropping the
   margin gives a smooth curve. Frames: `frames/off_d_relief_z04.00.png` against `on_d_relief_z04.00.png` (the big river-fed
   lake in the middle becomes a pale playa with the river running through it), and the same at x16.
5. **Not fixed, and why.** Dropping the second margin (a non-spilling pool holds every paid cell under its level, the
   drawn shore contouring at the level) adds 23 % to the app's 51203, 53 % to 246371, 20 % to 912345 at 1 200 km and 19 % to
   483920 at 40 075 km at the shipped share, and about 0 on two worlds (483920 at 1 200 km, 912345 at 40 075 km). `RUNOFF_SHARE` was chosen by the owner
   (2026-11-13, "Runoff share of rain") so that lake area on 246371, 483920 and 912345 lands within 20 % of its size before
   basin routing, with the margin in place: a fix moves that calibration and needs a new share (the share that gives today's
   total without the margin is world-dependent: about 0.30 on 246371, 0.45 on 912345 at 1 200 km, below 0.30 on 51203 and
   on 483920 at 40 075 km, see the sweep) and the re-baselines (`g1_baseline`, `fh_r2_baseline`). That is the
   owner's call, so it is routed as a question in `OUTSTANDING_WORK.md`, not shipped.

## Windowed (desktop 1600 x 900 requested, the map pane renders about 950 x 734; GPU on; release DLL of `cb01d5f4`)

`_rivercomb_probe.tscn` on the owner's 2 048 x 1 024 world (`fixtures/owner_world_51203_params.txt`, rough routing, basin
routing, shared trunks on), arm `off` = `lake_balance=false` (rain-test lakes), arm `on` = `lake_balance=true` (what New World
makes). Frames opened and looked at, relief view, x1 / x4 / x16 (`frames/`): x1 (centre 165,256), x4 (centre 165,256), `_b_`
centre 190,330 at x4 and x16, `_d_` centre 252,483 at x4 and x16. What they show: at x1 the on arm has a chain of lakes in
the interior of the left continent that the off arm lacks; at x4 the off arm shows no lake in that basin and a large
shallow lake to the south, and the on arm the reverse (new dendritic lakes in the middle, the southern lake a pale playa);
at x16 the new lake's shore is smooth (no cell steps, the 2026-11-13 shore fix holds), the playa is a pale blob with the
river running across it. The probe's "every parameter reads back" check fails on three rows (`tect.plates`, `tect.vel`,
`volc.count`) because World Structure's derivation rewrites them; it passed on 2026-11-13, before that mode existed, and
the world is the same one New World makes from the dump, so it is not a lake defect.

## Commands

```text
cargo test --release -p cartalith-godot --test params_it lake_removed_share_measurement:: -- --ignored --nocapture --test-threads=1
LRS_BASIN=0 ... (the 2026-11-12 rules)    LRS_GPU=1 LRS_POOLS=1 LRS_CONFIGS=o51203 ... (the app's 51203, per-pool lines)
run_arm.sh TAG "k=v,..." --zooms 4,16 --center X,Y     (windowed, under C:/cw/.win_lock)
cargo test --release -p cartalith-godot --test params_it lake_balance_harness:: -- --ignored --nocapture --test-threads=1
```
The reproduced harness (today, share 1.0, basin routing on): 246371 248 lakes (67 860 cells) to 261 (52 219, -23 %);
483920 59 to 77 (+77 % cells); 912345 15 to 37 (+55 %).

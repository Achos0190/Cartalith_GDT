# World-scale tile step, timed on the OnePlus 6T and the PC (2026-12-27/28)

Tests the scaled estimates of `../world-scale-preanalysis-2026-12-27/README.md` sections 6.1 and 6.2.
**Measured:** the kernels of one tile step, stage by stage, on both machines. **Inferred:** the wait for a view. **One step
timed is not a finished tile** (section 9).

## 1. What the figures say

| | pre-analysis estimate | measured |
|---|---|---|
| 6T, one 512 tile, one thread | 6 to 9 s | **3.2 to 5.1 s** |
| 6T, one 1,024 tile, one thread | 20 to 32 s | **12.4 to 19.5 s** |
| PC, one 512 tile, one thread (PC busy) | 0.8 to 1.3 s | 1.1 to 1.7 s |
| PC, one 1,024 tile, one thread (PC busy) | 3 to 4.5 s | 4.1 to 6.3 s |
| 6T against PC | 7x | **2.7 to 3.2x** (processor time) |
| Threads inside one tile, pool of 8 | "about nothing" | **2.4x on the 6T, 3.1x on the PC** |
| Fresh 200 km view at 76 m on the 6T, 2 workers, 512 tiles | 1.5 to 2.5 min | **0.7 to 1.6 min** |
| the same at 306 m | 30 to 40 s | **10 to 32 s** |
| Tile bytes, 6T against PC | expected equal | **equal: 197 stage digests, 0 differ** |
| Heat, 3 minutes of 4 tiles side by side | unknown | **no slowdown**; battery 34 to 37 C |

The solve is 80 to 88 % of a tile on the 6T. After the tile size, the routing count moves the total most.

## 2. Conditions

- **6T:** OnePlus 6T (`ONEPLUS A6013`, Snapdragon 845, Android API 35), serial `9608b26b`, on USB power, screen awake, 90
  to 98 % charged. A plain executable in `/data/local/tmp/ws_tile_timing`, run from `adb shell` under `nohup`; the folder
  was removed afterwards and confirmed gone. Nothing was installed, stopped or changed. The baby monitor app was not
  running; other system processes were active before the first run (the Google app about 0.4 of a core).
- **PC:** AMD Ryzen 7 9800X3D (8 cores, 16 threads), Windows 11. **Other agents were compiling throughout**: instantaneous
  load 45 to 100 % at the samples beside each case (`pc_out.log`, `L` lines; the table output lists them). Processor time of
  the working thread is given beside wall time. Sharing a core with another thread still slows it, so **a quiet PC would be
  faster and the ratio higher by an unknown amount**.
- **Build:** the workspace release profile (`lto = "fat"`, `codegen-units = 1`), branch `ws-tile-timing` from `8ecf7d2c0`;
  Android through `cargo ndk -t arm64-v8a`.
- **Parent world:** `params::defaults()`, seed 24601, 2,048 x 1,311 cells, 800 km region, peak 5,423 m (391 m a cell). One
  tile cell is 98 m (4x).
- **Windows,** chosen by rule on the 1,024-tile window (95 % land or more, then the largest and the smallest summed
  slope; the 512 window has the same centre): **mountain** at latitude 19, -424 to 6,438 m; **plain** at latitude 10, 974 to
  1,173 m.
- **Tile:** 512 or 1,024 cells plus a margin of 32 each side (576² = 0.33 M cells, 1,088² = 1.18 M).
- **Routings:** 6 and 10, one solve iteration per routing (`refresh_every = 1`). App values: `k` 0.012, deposit 0.3, climate
  term 0.5, no uplift.
- **Repeats:** one warm-up, then 3; median and range. 20 s pause between cases; a case would not start above 42 C battery
  and would be killed at 45 C. Neither happened.

### The chain timed (harness `crates/cartalith-godot/examples/ws_tile_timing.rs`)

| stage | what runs | stands for |
|---|---|---|
| base | two non-overshooting cubic x2 steps (`zr0_refine.rs`'s) of height, stress, resistance, rain, temperature; two octaves of hash noise at 0.25 of the parent's local relief; lapse | base upsample and band |
| solve | `stream_power_kernel_pinned_refreshed`, ring pinned | the refreshed solve |
| ice | `glacial_kernel_rows`, 8 passes, snowline by latitude | the ice |
| mean | per-4x4 difference to the base, interpolated back | parent-mean correction |
| breach | `breach_belt_valleys` over the whole tile, 50 m cap | the breach |
| trace | roughness, routing surface, flow, channels, orders, polylines, widths | trace |
| carve | `carve_graded_network` | graded carve |
| ice_worst | the ice kernel with every land cell freezing, on a copy, not in the total | upper bound |

**Which solve a tile uses:** the app has `geology_processes` off, so a tile's solve is the plain refreshed kernel, not the
rock one. Only that one was timed.

**River rules:** threshold (268 cells) and drawn width are those of a native 200 km map on the 2,048 grid, the owner's bar.
The first run used the tile's own width instead (`run1-tile-width-rivers/`): a 512 tile then had about 8x the channels, its
valleys were 3.5x wider, and the carve took 1.5 to 1.9 s on the 6T instead of 0.07 to 0.10 s. **The river rule a tile uses is
a speed decision.** Every figure here is from the second run.

## 3. One tile alone, one thread (seconds, median of 3; ranges in `tables.txt`)

`R` = routings. Total is (min..max).

### OnePlus 6T

| window | R | base | solve | ice | mean | breach | trace | carve | **total** | ice_worst |
|---|---|---|---|---|---|---|---|---|---|---|
| mountain 512 | 6 | 0.10 | 2.69 | 0.15 | 0.01 | 0.08 | 0.19 | 0.07 | **3.31** (3.27..3.32) | 0.62 |
| plain 512 | 6 | 0.10 | 2.62 | 0.11 | 0.01 | 0.08 | 0.21 | 0.10 | **3.24** (3.24..3.25) | 0.61 |
| mountain 512 | 10 | 0.11 | 4.51 | 0.15 | 0.01 | 0.08 | 0.19 | 0.08 | **5.14** (5.13..5.14) | 0.64 |
| plain 512 | 10 | 0.11 | 4.36 | 0.11 | 0.01 | 0.08 | 0.21 | 0.09 | **4.98** (4.98..4.98) | 0.61 |
| mountain 1,024 | 6 | 0.28 | 10.24 | 0.60 | 0.04 | 0.35 | 0.87 | 0.27 | **12.71** (12.66..12.79) | 2.62 |
| plain 1,024 | 6 | 0.28 | 9.91 | 0.53 | 0.04 | 0.37 | 0.91 | 0.35 | **12.44** (12.42..12.46) | 2.53 |
| mountain 1,024 | 10 | 0.27 | 17.04 | 0.60 | 0.04 | 0.35 | 0.94 | 0.26 | **19.53** (19.48..19.53) | 2.61 |
| plain 1,024 | 10 | 0.27 | 16.50 | 0.54 | 0.05 | 0.36 | 0.90 | 0.34 | **18.99** (18.96..18.99) | 2.56 |

### PC (busy)

| window | R | base | solve | ice | mean | breach | trace | carve | **total** | processor time |
|---|---|---|---|---|---|---|---|---|---|---|
| mountain 512 | 6 | 0.02 | 1.00 | 0.05 | 0.01 | 0.03 | 0.08 | 0.02 | **1.19** (1.18..1.20) | 1.19 |
| plain 512 | 6 | 0.03 | 0.96 | 0.03 | 0.01 | 0.03 | 0.08 | 0.03 | **1.15** (1.14..1.17) | 1.14 |
| mountain 512 | 10 | 0.02 | 1.50 | 0.05 | 0.00 | 0.03 | 0.07 | 0.02 | **1.69** (1.67..1.70) | 1.69 |
| plain 512 | 10 | 0.02 | 1.44 | 0.03 | 0.01 | 0.03 | 0.08 | 0.03 | **1.64** (1.61..1.75) | 1.62 |
| mountain 1,024 | 6 | 0.08 | 3.38 | 0.15 | 0.02 | 0.12 | 0.26 | 0.07 | **4.06** (3.92..4.17) | 4.03 |
| plain 1,024 | 6 | 0.08 | 3.33 | 0.13 | 0.02 | 0.11 | 0.28 | 0.10 | **4.06** (3.99..4.22) | 4.03 |
| mountain 1,024 | 10 | 0.08 | 5.46 | 0.14 | 0.02 | 0.11 | 0.27 | 0.07 | **6.19** (6.05..6.27) | 6.14 |
| plain 1,024 | 10 | 0.09 | 5.55 | 0.12 | 0.01 | 0.11 | 0.27 | 0.09 | **6.27** (6.19..6.28) | 6.23 |

### Against section 6.1's table (both windows, R 6 to 10)

| stage | PC 1,024 est. / measured | PC 512 est. / measured | 6T 1,024 | 6T 512 |
|---|---|---|---|---|
| base and band | 0.15 / 0.08-0.09 | 0.05 / 0.02-0.03 | 0.27-0.28 | 0.10-0.11 |
| refreshed solve | 2.0-3.3 / **3.3-5.5** | 0.55-0.9 / **0.96-1.50** | 9.9-17.0 | 2.6-4.5 |
| ice | 0.2-0.6 / 0.12-0.15 | 0.05-0.15 / 0.03-0.05 | 0.53-0.60 | 0.11-0.15 |
| mean correction, breach | 0.2 / 0.12-0.14 | 0.05 / 0.03-0.04 | 0.39-0.42 | 0.09 |
| trace and carve | 0.25 / 0.33-0.38 | 0.07 / 0.09-0.11 | 1.14-1.26 | 0.26-0.31 |
| total | 3-4.5 / 4.1-6.3 | 0.8-1.3 / 1.1-1.7 | 12.4-19.5 (est. 20-32) | 3.2-5.1 (est. 6-9) |

One routing and its iteration, from the difference between 6 and 10: PC 0.125 s (512), 0.52 s (1,024); 6T 0.455 s and 1.70 s.
The estimate used 330 ms at 1,024² for the PC.

### 6T against PC, one thread, processor time

| | base | solve | ice | breach | trace | carve | total |
|---|---|---|---|---|---|---|---|
| range over the 8 cases | 3.0-4.8 | 2.7-3.1 | 3.3-4.3 | 2.8-3.4 | 2.5-3.5 | 3.4-3.9 | **2.7-3.2** |

## 4. Tiles side by side, and threads inside a tile

**6T, one thread each** (the counted repeats ran on the four 2.8 GHz cores):

| | 512, R 6 | 512, R 10 | 1,024, R 6 | 1,024, R 10 |
|---|---|---|---|---|
| per tile, alone | 3.2-3.3 s | 5.0-5.1 s | 12.4-12.7 s | 19.0-19.5 s |
| per tile, 2 side by side | 3.5-3.6 s | 5.3-5.5 s | 13.6-14.0 s | 20.9-21.4 s |
| per tile, 4 side by side | 3.6-3.8 s | 5.5-5.7 s | 15.0-15.3 s | 23.1-23.4 s |
| tiles a second against one: 2 / 4 | 1.85-1.87 / 3.51-3.57 | 1.87 / 3.59-3.63 | 1.82-1.83 / 3.31-3.32 | 1.82 / 3.29-3.34 |

PC, same cases: 2 side by side 1.84 to 2.01x, 4 side by side 3.61 to 3.95x.

**One tile with a pool of 8** (10 routings, mountain): the same bytes, faster.

| | 6T 512 | 6T 1,024 | PC 512 | PC 1,024 |
|---|---|---|---|---|
| 1 thread | 5.14 s | 19.53 s | 1.69 s | 6.19 s |
| pool of 8 | 2.14 s | 8.17 s | 0.54 s | 2.02 s |
| solve alone | 4.51 to 1.58 s | 17.04 to 6.04 s | 1.50 to 0.39 s | 5.46 to 1.45 s |

The pre-analysis says the parts inside a tile that run in parallel are 1 to 2 %. That is no longer so: since 2026-11-15 the
incision and deposition run one drainage tree per task (`BasinGroups`), and the routing's per-cell parts are parallel. Tiles
side by side still give more tiles a second (4 jobs beat one 8-thread tile on both machines); threads inside a tile give a
shorter wait where a level has one tile to make, as the ancestors do. A mix (for example 2 tiles of 4 threads) was not timed.

## 5. Same bytes on both machines

197 stage digests on the 6T against the PC: **0 differ**. Over all job and thread counts each (window, routings, stage) has
one digest on each machine (64 of them). This covers only the kernels in this chain, for these four windows.

## 6. Clock, core and heat (6T)

- Idle before the first case: big cores 826 to 979 MHz, little 1,766 MHz. 2,518 of 2,520 per-stage readings ended on a core
  at 2,803 MHz; the two others were one warm-up solve on a little core (1,766 MHz) and one 8-thread solve at 1,613 MHz.
  Single tiles ran on the big cores, 4 to 7.
- Temperature samples every 5 s (`phone_temps.log`): battery 31.1 to 37.4 C over the run, hottest core zone 39 to 95 C.
  No case was held back or killed.
- **Sustained:** 512 mountain, 10 routings, 4 tiles side by side for 186 s (32 batches). Batch time 5.66 to 5.89 s with no
  trend (first 5.74 s, last 5.85 s); slowest big core 2,803 MHz in all 28 samples; hottest zone 94.6 C; battery 34.3 to
  37.2 C. **No slowdown from heat in 3 minutes.** A longer session, a case, a charger or the app's own screen and GPU load
  were not tried.

## 7. Corrected wait for a fresh 200 km view (section 6.2's model)

**Inferred from measured per-tile times.** As in section 6.2: each level L1 to L3 holds 1 to 3 tiles, L4 (76 m) holds 18 to
24 tiles of 512 or 6 to 12 of 1,024, and a level starts when its parent level is done. A batch of r tiles takes the measured
per-tile time with r side by side. Low: fewest tiles and 6 routings. High: most tiles and 10 routings.

| 6T | workers | 306 m view (L1 to L3) | 76 m view (L1 to L4) |
|---|---|---|---|
| 512 | 2 | **10 to 32 s** | **41 to 98 s** |
| 512 | 4 | 10 to 17 s | 28 to 51 s |
| 1,024 | 2 | **37 to 123 s** | **1.3 to 4.2 min** |
| 1,024 | 4 | 37 to 70 s | 1.1 to 2.3 min |

The PC with 4 workers, while busy, same model: 512 3 to 5 s (306 m) and 9 to 16 s (76 m); 1,024 12 to 20 s and 21 to 41 s. The
pre-analysis's PC rows (5 workers) sit at the low end of these for 512 and at or below it for 1,024; 5 workers were not timed.

Not in these figures: the items of section 9, above all encoding and storing, drawing the tile, and the head re-run at the
first zoom of a session. A 306 m view of 200 x 112 km may need up to 6 tiles of 512 at L3, not 3, if it falls badly on the
grid.

## 8. Lines of the pre-analysis these figures change (not edited here)

| line | says | change |
|---|---|---|
| 13 (verdict 9) | 6T-class about 1.5 to 3 minutes, or 306 m in under a minute | 512: 76 m in 0.7 to 1.6 min, 306 m in 10 to 32 s (2 workers) |
| 98 (S19a) | the refreshed kernels have `pinned` and `area_seed` | **no public refreshed entry takes `area_seed`**; `_pinned_refreshed` has only `pinned`, `_rock_refreshed` has neither. Only `stream_power_kernel_bounded` has both, without refresh. WS-1 needs an entry |
| 238-239 | bars: PC 512 at most 1.2 s, 1,024 at most 4 s; 6T at most 8x the PC | busy PC: 1.15 to 1.69 s and 4.1 to 6.3 s, so the PC bar is missed at 10 routings (and just at 6 for 1,024); 6T ratio 2.7 to 3.2 meets its bar |
| 241 | PC, 5 workers: 76 m in at most 20 s, 306 m in at most 8 s | 4 workers, busy: 512 meets both (9 to 16 s, 3 to 5 s); 1,024 misses 306 m (12 to 20 s) and at the high end 76 m (21 to 41 s) |
| 243 | 306 m on the 6T at most 45 s | 512 meets it (10 to 32 s); 1,024 only at the low end (37 to 123 s) |
| 267 | 7x is the right ratio for a tile | 2.7 to 3.2x (PC busy) |
| 271-278 | stage table | section 3 here |
| 281 | solve about 70 %; all three parts single-threaded | 80 to 88 % on the 6T; the solve is partly parallel |
| 296 | 6T, 2 workers: 4 to 5 min (1,024), 1.5 to 2.5 min (512), 306 m 30 to 40 s | section 7 |
| 329 | side by side: 5x at 70 % load | 3.3 to 3.6x with 4 on the 6T, 1.8 to 1.9x with 2 |
| 330 | threads inside one tile: about nothing, not worth doing | **wrong**: 2.4x (6T), 3.1x (PC) with 8, same bytes |
| 352, 479 (question 9) | a 6T may stop at 306 m | the case is weaker: 76 m is 41 to 98 s with 512 tiles and 2 workers |

## 9. Limits and what was not run

- **Stand-ins:** the noise band is not the FG amplitude law or `fold_relief`; the mean correction is a plain block
  interpolation; `contact` is not moved.
- **Not run:** trunks pinned inside and inflow area (cost of the pin is in the ring only); the rock solve; karst, hillslope,
  coastal, the young-cone re-stamps, edifice pit fill, crater or dome stamps, open sea; encoding and storing; loading the
  parent; the head re-run; drawing the tile; peak memory; the Pad.
- The parent is an 800 km region map, not the planet's ladder: the tile is 98 m, not 306 or 76 m. Cost follows the cell count,
  but the ground's shape differs.
- One seed, one mountain window and one plain window; 3 repeats.
- The PC was busy. Re-time it alone before quoting its figures or the ratio.
- The ice had little to do (mountain 3 to 8 % of cells could freeze, plain none); `ice_worst` is the bound.

## 10. Commands and files

```
cd cartalith-native
cargo build --release -p cartalith-godot --example ws_tile_timing
ws_tile_timing make <dir>                       # PC: the four window files
cargo ndk -t arm64-v8a build --release -p cartalith-godot --example ws_tile_timing
adb -s 9608b26b push <exe, *.win, bench.sh> /data/local/tmp/ws_tile_timing/
adb -s 9608b26b shell "cd /data/local/tmp/ws_tile_timing && (nohup sh bench.sh > out.log 2>&1 &)"
bash bench_pc.sh <exe>                          # PC, from the folder holding the windows
python -I analyse.py .                          # writes the tables of tables.txt
```

`bench.sh`, `bench_pc.sh`, `analyse.py`, `tables.txt`, `phone_out.log`, `phone_temps.log`, `pc_out.log`, and the first run
(tile-width river rules, solve and ice figures the same) in `run1-tile-width-rivers/`. The window files (4 MB) are not kept;
`make` rebuilds them.

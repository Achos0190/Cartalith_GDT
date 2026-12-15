# Belt worlds keep their lakes (owner Ruling KQ (d), 2026-12-15)

Seed 51203, Earth-like, 2 400 km lost its lakes: 1 177 lake cells without the height remap, 1 with it (384-cell grid).
Shipped: the hidden §7p switch `hypsometry_kq`. With it the world has 1 203.

## 1. The cause, confirmed

On this world the belts' protection covers so much land (full on 52 %) that no curve can bring the land median down to
Earth's 420.5 m. The fit ran to `hypsometry::GAMMA_MAX` = 8 and flattened the land outside the belts. Lifting only that
saturation (`rows/sweep_51203_483920.txt`, made with `tools/sweep_hook.py`, never committed):

| gamma ceiling | 8 (as it was) | 5 | 3 | 2 | 1.5 |
|---|---|---|---|---|---|
| lake cells | 1 | 1 | 1 | 81 | 1 190 |

The 793 to 59 step was not split by pass: lifting the saturation restores the lakes, so the split was not needed.

## 2. The two candidates

| arm | 51203 lake cells | 483920 lake cells |
|---|---|---|
| before | 1 | 573 |
| A: fit on the land the curve can move | 1 203 | 581 |
| B: late breach cap at 1, 1.5 or 100 x the lake depth | 1 / 1 / 1 | 573 / 573 / 573 |
| A (unprotected land only) and B (1, 1.5 or 100 x) | 1 205 / 1 205 / 1 205 (A alone 1 205) | 577 / 577 / 577 (A alone 577) |

B restores nothing, alone or on top of A, so it was not built.

**A is not applied to every world.** On Classic worlds (`rows/sweep_classic.txt`, the unprotected-land variant) it
lifts the land median to 0.9-1.6 km and one world to 2.7 km, and frozen land by up to 10 to 20 points of land, past Rulings KI and KJ.

## 3. What shipped

`remap_land_heights` takes `refit_free`. It acts only where **both** hold:

- belts are drawn in km (`tect.belt_zones` with Ruling KF's gate open);
- the whole land's median cannot reach the target even at `GAMMA_MAX`.

There the median is fitted over the cells the curve can move (protection weight under 1). Every other world is
bit-identical. On in `params::defaults`, off in `WorldParams::defaults`, off when a save lacks the key.

`level_land`'s second call site (`tect.belt_causal`) passes no protection and `false`, so the switch does not touch it.

## 4. Before and after (`table.txt`, all rows in `rows/`)

Final code, 384-cell grid, Earth-like. "Outside belt" is the median of the land outside the belt. Frozen is % of land.

| seed, km | lake cells off / before / after | land median m | outside belt m | frozen % |
|---|---|---|---|---|
| 51203, 2 400 | 1 177 / 1 / 1 203 | 1 429 -> 1 673 | 180 -> 434 | 32.85 -> 34.29 |
| 51203, 3 200 | 29 / 30 / 28 | 1 076 -> 1 522 | 199 -> 460 | 33.67 -> 33.67 |
| 4, 1 600 | 651 / 76 / 646 | 2 511 -> 2 528 | 165 -> 215 | 38.49 -> 39.26 |
| 4, 2 400 | 397 / 210 / 344 | 782 -> 1 404 | 147 -> 346 | 32.44 -> 32.60 |
| 42, 3 200 | 129 / 10 / 128 | 603 -> 1 118 | 95 -> 350 | 29.08 -> 29.17 |
| 909090, 3 200 | 1 053 / 403 / 1 028 | 1 162 -> 1 731 | 63 -> 228 | 31.34 -> 31.60 |
| 246371, 3 200 | 264 / 169 / 261 | 1 053 -> 1 611 | 83 -> 289 | 39.84 -> 42.07 |
| 8, 3 200 | 768 / 371 / 750 | 2 809 -> 2 807 | 95 -> 270 | 37.40 -> 37.93 |

Gamma on 51203 at 2 400 km: 8.000 to 1.272; mean protection 0.577 (both from the sweep, same curve).

- **Who moves:** 21 of 90 worlds in the census (30 seeds at 1 600, 2 400 and 3 200 km); none at 800 km in the 8-seed
  run. 483920 and 707 do not move.
- **Must not move, and do not:** 40 of 40 Classic worlds (10 seeds, 800 to 3 200 km) and 24 of 24 with the belts off.
- **No flooding at 384 cells:** after the fix every moved world has no more lake than without the remap, or at most
  3 cells more (99 at 2 400 km 35 against 32, 51203 at 2 400 km 1 203 against 1 177 is +2 %). Finer grids have a few higher ones (section 5).
- Land share moves at most 0.06 points at 384 cells (0.10 on any grid); the highest peak does not move.

## 5. Grid size matters

The worlds change with the grid, so the same seed is not hit at every size (`rows/grid_*.txt`):

| grid | worlds that move | examples, lake cells off / before / after |
|---|---|---|
| 512 | 19 of 90 | 51203 at 3 200 km 518 / 39 / 517 |
| 1024 | 12 of 90 | 12 at 2 400 km 4 096 / 2 270 / 4 088 |
| 2048 (the dialog's default rows are 1 311) | 10 of 34 (seeds chosen because they moved at 384) | 2 at 3 200 km 17 861 / 3 958 / 17 038 |

**51203 at 2 400 km does not lose its lakes at 1024 or 2048** (14 537 cells at 2048, before and after). The row's
diagnosis was made on the 384-cell test grid, which the New World dialog does not offer as a preset.
Worlds that end more than 5 % above their no-remap count on the finer grids: at 512 seeds 1 (3 200 km, 82 against 78),
2 (3 200 km, 38 against 24), 31337 (2 400 km, 127 against 113) and 300125 (2 400 km, 145 against 131); at 1024 seed 1
(2 400 km, 550 against 492); at 2048 seed 1 (2 400 km, 3 981 against 3 379).
One world to note at 2048: 99 at 2 400 km already had far more lake with the remap (61 640 against 13 104) and gains
10 % (68 156). That excess is not this switch's and its cause was not looked for.

## 6. Against Rulings KI, KJ and KM

- **Ruling KI** (frozen land about 15 % over Ruling II's): holds. The largest excess on a moved world is
  10.6 % (31337 at 2 400 km, 39.05 against 35.30). At and above 3 km the frozen share does not rise by more than 0.1 point.
- **Ruling KJ** (Classic median 0.82-0.91 km): unmoved, because no Classic world moves.
- **Ruling KM O2** (224-1 006 m median for 3 200 km belt windows): **moves.** At 384 cells seeds 42 (603 to 1 118),
  1 (960 to 1 617) and 300125 (977 to 1 680) leave the span; 51203, 246371, 909090, 8, 2 and 8888 were already above it.
  The land outside the belts comes nearer Earth's 420 m on almost every one.

## 7. Left as it is

Worlds whose median is just reachable keep the old fit, and a few lose lakes to it: 31337 at 3 200 km (gamma 2.4) has
673 of 1 777 lake cells, 12 at 3 200 km (gamma 2.8) 402 of 636. Refitting them restores 1 480 and 634
(`rows/sweep_refit_every_world.txt`) but takes 31337's frozen land from 35.2 to 40.7 %, at Ruling KI's limit.

## 8. Sheets (`sheets/`, before left, after right; all opened)

Brown and white bands above and below the x1 maps are the frame's stretched edge rows, not terrain.

- `sheet_2400km_s51203.jpg` (384 cells): a large lake returns in the basin under the mountains, with a smooth shore and the
  river leaving it at the east; a small round one south of it. The belt and the coast do not move. Lowland forest is fuller.
- `sheet_3200km_s42.jpg` (384): narrow lakes along a river valley and at its confluence, where there were two ponds. They
  read as flooded valley floor more than as round lakes.
- `sheet_3200km_s909090.jpg` (384): the water looks almost the same. The inland sea was already drawn; it now counts as
  a lake. The visible change is greener lowland.
- `sheet_3200km_s2_grid2048.jpg` (the app's grid): a new lake at the mountain foot and water in several valleys; most of
  the counted gain is again an inland sea that was already drawn. The lowlands keep more relief and are greener.

`ki_frames.rs` did not tell the renderer that the lakes were balanced, so it left lakes in dry country undrawn; fixed here.
The Ruling KI sheets were made with that fault.
It also drew the traced river chains straight across lakes (owner, 2026-12-15: a lake is one sheet of water); `draw_rivers` now
draws nothing on water and the four sheets were re-rendered. The app cuts its strokes at the shore (`river_stroke::stroke_pieces`)
and never had this fault in code; older sheets from this harness did.

## 9. Checks

- Mutants (`rows/mutants.txt`): all red on the final tests. One survived the first version (the belts gate dropped:
  the Classic fixture saturates on its free land too); the fixtures were changed and it is red, for a shut gate and for Classic separately.
- Switch off: the call passes `false` and the added branch is not entered. Measured: the 381 rows run both on the code
  before the change and on the final code (off, II and the shipped arm, 141 of them the shipped arm) print the same. The 12 ignored
  baselines (FH-R2, G1, EA-0) pass on their old pins with the switch **on** (`rows/baselines.txt`). No pin was re-recorded.

`tools/`: `table.py`, `make_sheets.py`, `sweep_hook.py`, `mutants.py`, `final_runs.sh`, `grid_runs.sh`.

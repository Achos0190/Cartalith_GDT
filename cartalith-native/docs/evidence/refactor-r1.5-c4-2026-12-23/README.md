# C-4: relief outside the mountain belts follows the rock (2026-12-23 and 24)

Ruling LC item 7, Q-9. Branch `r1.5-c4` from `602401a29`, worktree `C:/cw/c5`, not pushed. One switch, `relief_reads_rock`, off, a struct field only (D-2). The rule is
`cartalith_terrain::country`; the relief stage calls it inside its `cb8` branch, so no parity path can reach it.

**What a user would see:** outside the mountain belts, ground on shale and sandstone is calmer, and hard rock beside it stands higher and hillier. It is a quiet change: 1 to 6 % of the
pixels of a whole map differ clearly. Mountain belts and the sea stay as they are.

## 0. The mend after the check (2026-12-24)

`refactor-r1.5-c4-verify-2026-12-24` found a wall of 33 to 44 m along the belts' edge. **This section holds for the form as it is now; sections 3 to 5 describe the first form** (`WEAR` 0.3, all of the loss back, 100 km, low ground
within 3 cells).

1. **The wall.** Wear and rise now fade to nothing over one distance (20 km, 3 cells at least) towards a belt and the sea. It was red first by the check's reader, then by a test.
2. **Grain on planets.** On 20 to 40 km cells the first form wore hills towards ground up to 120 km off, and lifted coasts, because the 20 km fade is under one cell there. Low ground is now sought one cell off. What is left over today's level lies
   where soft ground meets hard rock: the step the rule is for. Away from such contacts the 99th percentile is 0.62 to 1.04 times today's.
3. **The rise.** Not real as it was: all of the loss came back, over 100 km, two to five cells of a planet. Now four fifths of it (crust over mantle density), over 200 km, balanced to the metre. No source was found for the 80 % or the width in one search:
   textbook densities and a judgement. 30 to 50 % of the country still stands higher, which a rebound does by nature; the largest is 28 to 84 m on regions and 48 to 133 on planets (57 to 162 and 203 to 340 before).
4. **The wear is gentler, `WEAR` 0.2 for 0.3,** for the middle height. Granite keeps 93 % of a hill, sandstone 82, shale 54.
5. **The surviving mutant** has its test. Mutants: 24 of 27 killed (`tools/mutants.py`). The three left are "the belts wear" and "the sea wears", now held twice (the fade is nothing there), and "the map edge repeated", which the balance evens out.

| Bar | Today | First form | Now | |
|---|---|---|---|---|
| Step over a belt's edge, middle, over today's: 11 maps of 1 024 cells, 5 of 2 048 | 1 | to 10.8 | 0.93 to 1.04 | holds (1.2) |
| Walls there, % of crossings | 0.1 to 22.6 | to 60.5 | 0.0 to 22.0; over 1.2 times today's on two maps of 2 048: 0.4 > 0.8 and 0.1 > 0.2 %, some six crossings and one or two | **two miss, tiny** |
| Soft ground under 500 m, 99th percentile of the grain, planets | 1 | 1.11 to 1.35 | 0.83 to 1.05; away from hard rock 0.62 to 1.04 | **misses by up to 5 %** |
| 1. crystalline over sandstone and shale, mean of nine | 1.32 | 1.51 | 1.53, raised by one map at 3.97; the middle one 1.13 > 1.17 | mean holds; **four regions under 1.1** (0.55, 0.94, 1.00, 1.04; today 0.38, 0.93, 0.63, 0.81), one before |
| 1b. inside of shields | 1 | 0.96 | 0.97 | holds |
| 2. crystalline over shale | 1.27 | 1.60 | 1.60 | holds |
| 3. hard side higher at contacts, six worlds | 58 % | 72 % | 69 %; under 65 on four | **misses in part** |
| 4. signed correlation | 0.014 | 0.095 | 0.073 | the bar itself was missed before too |
| 5. middle height within 2 % | | 2.9 % on one | within 2.0 on all but seed 2, 2.1 % **higher** (510 > 521 m); seed 1208 at 2 048 cells just holds (-2.0) | **one misses by 0.1** |
| 6. rivers in the sea or dry | 0 | 0 | 0 | holds |
| 7. along x over y within 0.02 | | three miss | two miss (1.06 > 1.12, 1.06 > 1.01) | see section 4 |
| 8. belts' heights within 2 % | | one miss | none | holds |
| 9. lakes; hollows | 1 | 0.955; 0.69 | 0.947; 0.79 | holds in sum |
| Soft plains, slope from cell to cell | 1 | 0.74 | 0.81 | calmer |

**Two bars pull against each other:** "no world under 1.1" wants more wear, the middle height less. I chose the height, as the coordinator asked. The belt study was not run again: no zone's height moves by over 1.1 %.

**Gates, switch off:** on `967358400`, `gates_mend.txt`: bench CPU, GPU and planet, tiles, export, info and world lines equal to merge10's, both stage references as recorded, both baselines passed (7 and 5), 3 680 tests of terrain, engine and godot, none failed (layering in them). Clippy: nothing on the added lines. Not run again: the coast records, the civ crate's tests, the full suite.

**Sheets:** `planet`, `k3200`, `k800` and `edge` (today, first form, now), new; the 150 km sheet of the first form is gone. Judged by script only.

## 1. What was there

- **`resistance_field` holds no beds.** It is the plate's crust and its age (`compute_resistance`, `resistance_from_crust`). Handing it to the relief stage would have changed nothing useful.
  The rock the surface shows is ready there: the belt's stage 6 column, which holds C-10's cover. The step reads that (`beds::Erosion`), as CB-8 does.
- **The stage had no hands inside a continent.** Its dissection runs where the old belt weight lies, which is a margin.
- `resistance_field` itself is unchanged; the light erosion (S19a) still reads crust and age. Making it read rock is GF-2's work (built, off).

## 2. The ground before, twelve worlds, 2 048 cells

Land outside the belts, on continental crust, no volcano, four cells from the sea; compared at equal distance from a plate margin (ten equal bands of the crust's age).
Crystalline ground was 0.38 to 0.93 times as steep as sandstone and shale on four of six regions: **the wrong way round**. Two regions had 2.3 and 3.1, planets 1.1 to 1.4. The rock explains 0 to 34 % of the relief,
much of that the wrong way. Relief and hardness correlate at 0.014 in the mean: not at all.

## 3. The rule, and the one that failed

**Failed: stream power by rock on all land** (the stand-in's kernel, its rate times the rock's erodibility; `measure/stream_power_*.txt`). Rivers deepen in soft rock faster than the slopes beside them fall, in the
time the engine gives them. Shale came out steeper than before: hard over soft from 1.24 to 1.06 at a slow pace, 0.85 at a faster one.

**Built: a country wears in proportion to its relief, soft rock faster.**

1. Each hill comes down towards the low ground within 10 km (3 cells where the grid is coarser): it keeps `e^(-0.3 f)` of its height, `f` the rock's erodibility over 0.8, the table and the reference CB-8 uses. Granite
   keeps 89 %, limestone 80, sandstone 74, shale 39.
2. In four steps, the rock read again before each, so a hill worn through one bed goes on at the rate of the next.
3. The land rises again by what its district lost (100 km), shared by the country alone and fading out within 20 km of the sea or a belt. So heights stay the Earth's and the belts do not move.
4. The wear is added to the cut the rock column is told, so the map shows the bed the wear reached.

Hard rock gets no relief from its name. **An old shield stays as flat as it was.** Limestone stands in the middle: the climate is not known at this stage, so it cannot be hard in dry land and low in wet.

| Constant | Source |
|---|---|
| Wear in proportion to relief | Ahnert 1970: mean denudation of a river basin is directly proportional to its mean relief (search summary) |
| Its 20 km squares, so 10 km to each side | Ahnert, from memory, not looked up |
| Soft rock faster | sedimentary outcrops lose 20 m a million years, metamorphic 11, igneous 8.7: Portenga and Bierman 2011, [read](https://rock.geosociety.org/gsatoday/archive/21/8/article/i1052-5173-21-8-4.htm). The factors are the engine's own `kappa` (judgement, `ROCK_PROPS`), so that belts and country read one table |
| `WEAR` 0.3 | **fitted** to 1.5, with `params::defaults` plus C-10's three and `seam_fit`: 0.15 gives 1.39 and 0.3 gives 1.47 on five worlds. The 1.5: Moosdorf and others 2018, from hillslopes: index 1.0 for plutonic, metamorphic and carbonate rock, 1.5 for sandstone and shale ([values read](https://data.mendeley.com/datasets/y8g64m2v52/1); that hillslopes are its base: search summary) |
| 100 km, 20 km | `cover::WEAR_SMOOTH_KM`, CB-8's `FADE_KM` |
| 3 cells, 4 steps | judgement |

## 4. The bars (named before the build)

`measure/w30_bars.txt`, twelve worlds: three planets, nine regions of 150 to 3 200 km; today > new.

| # | Bar | Result | |
|---|---|---|---|
| 1 | crystalline over sandstone and shale, slope: mean 1.25 to 1.9, no world under 1.1 | **1.32 > 1.51**, up on all nine worlds that have both. One under 1.1: seed 71077345 at 3 200 km, 0.38 > 0.60 | mean holds, **one world misses** |
| 1b | inside of shields (over 200 km from other rock, over 750 from a margin): not steeper | 0.96 times today | holds |
| 2 | crystalline over shale at least 1.3 | 1.27 > 1.60 | holds |
| 3 | hard side higher at 65 % of its contacts with shale, step over 0 on every world | the same contacts in both arms, six worlds have any: 58 > 72 % in the mean, the hard side gains on all of them. Three stay under 65 (61, 59, 49), one step under 0 (-41 > -7 m) | **misses in part** |
| 4 | the share the rock explains doubled | 10.7 > 10.4 %. **The bar was badly put:** relief that follows the rock the wrong way counts as explained. With its sign the correlation goes from 0.014 to 0.095 | **misses**; the signed figure is reported beside it, not in its place |
| 5 | median height within 2 %, 90th percentile 3; land 0.5; sea level | worst 1.9, 2.7 and 0.07 %; the sea level moves by up to 0.02 % of its own height over the field's zero | holds, sea level not to the bit |
| 6 | rivers | none in the sea, none ending dry | holds |
| 7 | lone peaks at most 1.15 times; along x over y within 0.02; facing the grid 2 points; date line | 0.91; under 0.3 points; date line steps under the columns' middle or as before. x over y: within 0.02 on eight, but 1.07 > 1.18 (seed 31337), 1.06 > 0.99, 0.93 > 0.96 | **three miss**: see below |
| 8 | belts: middle and 90th height within 2 % | all but one, a foreland basin of 800 km seed 3, 3.2 % lower | one miss |
| 8 | the belt study's bars, eight worlds | **no verdict changes** (`measure/belts.txt`) | holds |
| 9 | lakes within 15 %, hollows at most 1.15 | number 0.955, area 0.987, hollows 0.69. By world: seed 3 60 > 44, seed 2 33 > 26; hollows on two planets 120 > 173 and 47 > 70 | sums hold |
| 10 | time at most 3 % more | 1.002 times, one run each on a busy PC | holds, to be timed properly |

- **The one world under 1.1:** its crystalline ground is the rim of an old shield, flat before and after; its ratio rose by more than half all the same. To reach 1.1 the shield would have to get relief.
- **Along x over y is not the rule's.** A map turned on its side wears exactly as the map turned afterwards, and so does a planet rolled round (test `neither_the_grid_nor_the_date_line_shows`). Where the fine noise
  goes, what is left has a grain of its own.
- **Planets change least** (1.13 > 1.18 to 1.41 > 1.46): their cells are 20 km, so most hills that would wear are not on the map.

## 5. Soft plains, near and far

Sandstone and shale under 500 m: **slope from cell to cell 0.74 times today's in the middle, 0.83 at the 90th percentile; relief 0.84.** In the frames (`measure/sheets.txt`), brightness from pixel to pixel at 4 and 16
times: 3 200 km 0.95 and 0.95 times, 800 km 1.02 and 1.00, planet 1.02 and 1.02. So plains get calmer or stay; no frame gets busier by more than 2 %.

## 6. Which worlds it reaches

`measure/scan.txt`, 50 seeds a width, World Structure on: a belt is drawn on all 300, so the branch runs on all. The land outside the belts is 96 % of a planet's in the middle, 73 % at 3 200 km, 25 at 800, 4 at 400, and
**43 of 50 maps of 150 km have none**: they lie wholly in a belt and do not change. **Classic worlds never draw a causal belt and stay as they are,** all of them (agreed with the coordinator).

## 7. Flagged, not solved

- **CB-8's moat:** the rise fades to nothing within 20 km of a belt, so a soft foreland beside it can lie a little lower than before (seed 3: 3 %).
- **Lakes:** small regions lose some of their lakes outside the belts; planets get more hollows over 20 m, where hard rock now stands across a soft valley.
- **BR-6 and the gully term** are untouched; the old dissection at the margins still reads no rock.

## 8. Gates, switch off

`gates.txt`, against `refactor-r1.5-merge10-2026-12-23/README.md`: **every value equal**: GT-bench CPU, GPU and planet, GT-lod, GT-export, GT-info, GT-world (1 918 lines, the 7 new ones are the switch itself), GT-coast (90), both baselines
(7 and 5 passed). 5 301 tests of terrain, engine, civ and godot, none failed, layering with no pin raised. GT-trace: the graph 15, the recorded worlds 5, no record changed. Clippy: nothing on the added lines.
The runs were made on `2aae764b5`; since then only comments changed.

Mutants: 21 of 21 killed (`tools/mutants.py`; three survived the first round and got tests). Not run: the full suite (as asked), a window, a device, timing in alternation.

## 9. Pictures

`sheets/`: planet, 3 200, 800 and 150 km, whole, 4 and 16 times closer, rock beside, by the app's own route. Judged by script, not looked at.

## 10. Next

1. A check by another agent, then the owner's pictures.
2. Switching on, in one commit: `params::defaults` true; a hidden row `gen.relief_reads_rock` beside `gen.geology_cover`; `NOT_OFFERED`, `EXCLUDED`, `JS_PATHS`, `R15_FIXES`; the field's comment; the lists and counts C-10's section 8
   names (its table is the pattern); `OPEN_STEPS` in `stage_graph.rs` loses C-4. Every terrain record of a World Structure map moves, and the towns with it.
3. Lines for the coordinator. `REFACTOR_PLAN.md` C-4: "built, off (`relief_reads_rock`); reads the belt's stage 6 column, not `resistance_field`". `STATUS.md`: the same. `CAUSAL_ORDER_DESIGN.md` 3.1 says the target is `resistance_field`: no longer.
   False prose: `stages/relief.rs`, the comments of S6 and S7, and `lib.rs` at the call ("C-4 will hand it over") are corrected in this branch.

## 11. How to repeat it

`tools/wire.py test <exe>` (C-10's wiring), `tools/all.sh <exe> <worlds> <name>`, `c4_scan`; `wire.py dll`, `tiles.sh`, `sheet.py`, `fine.py`; `belts.py`; `gates.sh`; `mutants.py`.

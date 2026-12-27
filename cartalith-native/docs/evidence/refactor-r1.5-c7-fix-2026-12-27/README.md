# C-7 mended: young volcanoes cover their ground, and the ground is kept (`volc.young_after_ice`, still off), 2026-12-27

Branch `r1.5-c7`, worktree `C:/cw/c5`, code commit `5c1075b03`. Not pushed. It mends the two faults of the independent check (`../refactor-r1.5-c7-verify-2026-12-27/`) in the first build (`../refactor-r1.5-c7-2026-12-26/`).
**Off everywhere: no map changes until the owner has seen the pictures.** Checked by its builder only; an independent check is still owed.

> **Superseded in part, 2026-12-27.** The second check (`../refactor-r1.5-c7-fix-verify-2026-12-27/`) found that the valley fill of section 1 ends in cliffs, and that some claims below were wrong or too narrow.
> The fill is gone: a cone now lies as thick as it was planned on any ground (`../refactor-r1.5-c7-fix2-2026-12-27/`, which has the pictures to look at). The wrong claims are corrected where they stand, marked **[corrected]**. The numbers here are those of the build with the fill. The kept ground (fault 2) stands as written.

## 0. For the owner

**What changes when it goes on.** A volcano younger than 10 000 years is laid on the land after the rivers and the ice of the past have worn it. It stands whole, it buries the narrow valleys under it (no longer, see above), and what stood there before (an older peak, an island) only gets higher.

Measured on 27 maps (21 regions, 6 planets; the builder's and the check's seeds), and 3 small planets for the date line. "Before" is the first build.

| Bar | Result | Met |
|---|---|---|
| Volcanoes under 10 000 years come after the ice, none older does | 202 of 533 come after, on every map the same set and order as the rule gives | yes |
| The sea level stays the same | to the last bit on every map | yes |
| No young volcano ends too low | of 113 summits planned over 100 m the middle one ends as planned and 75 within 5 % of it; 9 are more than a tenth lower, one of them drowned (section 3) | yes, with that note |
| Islands stay islands | cells of young volcanoes at exactly 1 m: 460 today, **352** with the switch on (before: more on all 10 maps the check listed, 7106 650) | yes |
| The ground under a young volcano is the true ground | off by **1 m at most** on the whole map, on every world (before: up to kilometres near the top of the world) | yes |
| No cone lost, none twice | each stands once; lava lies under each | yes |
| No hole, no wall at the foot | no cell is lowered when a cone is laid | yes at the foot; **[corrected] further up, no: where a valley opens wider than the closing's disc the fill ends in a cliff, on land in 15 of the check's 22 worlds, up to 34 km long and over 1 000 m high (7106)** |
| No dry river | none, of 316 000 river cells | yes |
| Rivers climbing over 50 m | 196 today, **189** on; 9102 0 > 0 (before 2); 9101 9 > 12 (**[corrected]** the fill makes them: 8 without it) | yes, with that note |
| No lake cut off | 7106 loses three (104 cells) under the young volcanoes that now lie on them; elsewhere at most 43 cells (9101) **[corrected] on these maps; on the check's seed 9601 the lakes fall from 495 to 132 cells, 368 without the fill** | yes, with that note |
| No town in the water | none | yes |
| Towns on young volcanoes | 12 today, **9** on, most in other places (section 5) | owner's decision, not changed |
| Nothing breaks at the date line | tests, and planets 9414, 9417 with a young cone over the line: whole on both sides | yes |
| Processor and graphics card | 3 regions on the card: the same bars, no fault | yes |
| Time | the four stages take 1 to 47 ms together (5 worlds, middle of three runs; least 1.3, most 48.2; other work was running on the PC) **[corrected] at 1 024 cells; the check found 29 to 83 ms there, 550 ms at 2 048 and 3 173 ms at 4 096, because the closing's window was not clipped to the map**. The first build took up to 21 ms: K10 works the ground out once more, up to 36 ms | yes |

**The largest changes, one cell, in the finished map.** On the volcanoes: +8 447 m (9103) and +8 108 m (7106) on regions, +12 329 m on a small planet (9419) **[corrected] on its sea floor, and the fill makes it (-20 377 m today, -20 040 without the fill, -8 048 with it)**; -2 018 m (9105). **[corrected]** The check's seeds: 9604 +9 615 m, sea floor again and the fill again (-14 996 m today, -14 915 without it, -5 380 with it). Before: -11 257 and -7 574 m, which were the flattened summits.
Away from them, on land: +668 and -583 m (9301) and +377 and -625 m (7108), both with the strongest ice, otherwise at most +331 and -487 m **[corrected] on these maps; the check's seeds have -909 m (9606), +752 m (9608) and -1 329 m (planet 9610), rivers that take another way**; on a planet of 256 cells -2 419 m, a valley one cell over. On the deep sea floor +1 944 and -2 329 m (9108; **[corrected]** the check's 9604: +4 866 and -4 286 m) and, just beside a cone, -3 839 m (9105): trenches that take another way, as the check found.

**Pictures** (`sheets/`, off beside on; the whole map and two close-ups; drawn by the app's own library, looked at by a script only, `sheets.txt`): 7101, 7102, 7103, 7106, 9109 and the planet 7206, each as `_sat.jpg` (Satellite relief) and `_nat.jpg` (Natural Vibrant). **The three clearest: `7103_sat.jpg`, `7106_nat.jpg`, `9109_nat.jpg`.**
No frame is empty or black. Clearly different pixels: whole maps 0.0 to 0.2 %; close up 3.7 to 10.0 % on 7103, 1.7 to 10.8 % on 7106, 0.3 to 2.0 % on 9109, under 1 % on the other three.

**For you to decide:** 1. does it go on? 2. the scoria cones, the 34 km volcanoes and the towns on young volcanoes are as they were: separate decisions, untouched here.

## 1. The two rules

**[corrected] The laying rule below was refused:** nothing in it keeps the fill continuous. The bare thickness, first row of the table, took its place.

**Laying (fault 1).** Every place under a cone gets the cone's whole thickness. A valley gets up to as much again, but never past its lower shoulder. A valley is what is narrower than two thirds of the cone's radius: the ground is *closed* by a disc of a third of the radius (the highest ground in the disc's reach, and of that the lowest;
Serra 1982, *Image Analysis and Mathematical Morphology*). Slopes, peaks and the foot of a cliff are not valleys to it, so high ground is never planed and never even read as low.

Why this is how lava covers relief: ash and pumice that fall drape hill and valley evenly (Wright, Smith and Self 1980, *J. Volcanol. Geotherm. Res.* 8, 315-336); lava runs down the valleys and fills them (US National Park Service, *Inverted Topography*, https://www.nps.gov/articles/000/volcanic-inverted-topography.htm).
**Judgements, no source:** the third of the radius (kept from the first build) and the fill of one extra thickness.

Compared on 7 worlds (`measure/variants.txt`; the closing there was a first form of it, so single counts differ a little from section 2):

| Rule | Cells at 1 m (off 327) | Rivers climbing (off 36) | Worst summit |
|---|---|---|---|
| Bare thickness, valleys not filled | 278 | 28 | 1.35 of its plan; the cone carries the old valley up its side |
| A hollow told by a mean, one thickness | 269 | 35 | **16.3**: a scoria cone beside a peak at 3 776 m, planned 231 |
| **A valley told by a closing, one thickness** | **247** | **28** | 1.55 |
| The same, two thicknesses | 240 | 25 | 1.55 |

One thickness, not two: on nearly the same numbers it buries less that no lava was laid for.

**The ground (fault 2).** Nothing is computed back any more. K9 keeps the land as it is just before the ceiling (S10), which is the last place where a cone can be taken off exactly. K10, after S13, takes the young cones off that copy and gives it what the planned land got: the same ceiling and world top, the same levelling curve,
the older volcanoes' calderas, the supervolcano. K7 then takes the difference off. So the older cones, the ceiling, the sea level, the world's top and the levelling curve still come from all volcanoes (the five duties of `CAUSAL_ORDER_DESIGN.md` 3.3). A re-ordering was weighed and refused: stamping the young ones after S12 would take them out of the sea level and the top.

Inert, as before, in the reference's order and without a volcano table; and now without `tect.orogen_relief`, whose hard top cuts summits off for good.

## 2. Before and after on the worst seeds

| Map | Cells at 1 m: today / before / **now** | Largest plate, km2 | Ground near the top off by, middle (p10 to p90): before | now |
|---|---|---|---|---|
| 7106 | 12 / 650 / **5** | 0.6 / 271 / **0.6** | +687 (-852 to +3 189) | 0; one cell 1 m |
| 9103 | 16 / 238 / **7** | 1.2 / 77 / **0.6** | +6 297 (+4 477 to +22 569) | 0 |
| 9102 | 26 / 145 / **21** | 7.9 / 43 / **4.9** | +11 142 (+691 to +16 029) | 0 |
| 9104 | 84 / 281 / **56** | 6.9 / 38 / **3.4** | | 0 |
| 9109 | 25 / 207 / **23** | 1.9 / 36 / **3.6** | | 0 |
| 7103 | 37 / 80 / **26** | 10.4 / 21 / **5.5** | +3 852 (+1 759 to +11 489) | 0 |
| 9101 | 46 / 143 / **30** | 2.0 / 11 / **1.8** | +11 (-198 to +144) | 0 |
| 7101 | 97 / 231 / **86** | 2.7 / 5 / **1.3** | | 0 |

The island of 9109 (831-year stratocone at (518,387)): 3 349 m today, 1 m before, **3 518 m now**, planned 3 406. The error is measured against the same world whose young volcanoes were never stamped, given the same sea level, top and curve (`V_SIDE=1`), over all cells.
What stays at 1 m is the coast hold (S24) on low coasts, as today; it is not a fault of the cones.

`pooled.txt` (`tools/pool.py`) has every world, `gpu.txt` the three on the card, `again.txt` two worlds made twice (equal). The 30 worlds were run before the last edits to the code, which change no number: seven of them run again on the committed code give the same lines. The `summit` lines of `worlds.txt` give for every young cone its height planned, today, laid and finished: a summit that ends flat cannot hide in the sums again; `short` and `tall` (`tall.txt`) trace those far from the plan stage by stage.

**[corrected] The fill also turned sea into land**, which was not measured here: 821 cells in the check's 22 worlds (9103 95 km2, 7106 88, 9608 185).

## 3. Summits that are not where they were planned (`measure/tall.txt`)

- **One is drowned:** 9301 (strongest ice), a scoria cone of 72 years planned at 544 m. The ice cut a fjord 1 039 m deeper through its place; the cone adds 877 m there and ends at -352 m. The coast hold then puts that cell at 1 m, as it does with every fjord cell that was land. Laid on that ground this is right; the 1 m is S24's rule.
- **Eight stand 10 to 29 % lower.** On 7113, four: S12 levels land but spares volcanoes, so the planned cone stood on a plinth of unlevelled ground, up to 900 m; now its ground is levelled like the land beside it. The other four (7108, 9103, 9414, 9417) stand on ground worn lower or at the top of the world.
- **Eleven stand more than a fifth higher.** Six (7106, 9103): an older volcano's caldera had cut the *planned* young cone by 2.7 to 10.6 km; the caldera is older than the cone, which now stands whole in it. That is the +8.4 km. Five: valleys filled under small or stacked cones (most: 9103, 303 > 927 m).

## 4. Rivers that climb

Two causes, and both are there with the switch off. **Over a sill:** the course is found on the filled surface, so in a closed hollow the river runs across the lake floor and up to the outlet; of 17 such cells on young cones 16 are in a lake (28 of 28 today). **Cut unevenly:** the carve takes more from one cell than from the next (3 cells on cones; 2 today).
The smoothing of the first build made new sills; without it 9102 is back at 0. 9101 has 12 against 9: 10 of them (7 today) on the cone of 3 608 years in a mountain belt, whose lava dams the same valley a little higher. On the cones of all maps together 20 against 30. **[corrected]** On 9101 it is the valley fill, not the lava alone: without the fill the count is 8, one below today.

## 5. Towns on young volcanoes (`conetown` lines)

12 off, 9 on. Off: 7101, 7103 (4), 7106, 7108, 9101, 9102, 9103, 9104, 9109. On: 7103 (2), 7108, 9101 (2), 9102, 9103, 9104, 9109. Two stay in their cell (9101, 7108). The steepest is as today on 9104 (2 903 m high, 79 degrees; today 2 024 m, 68 degrees). Towns 1 083 > 1 070, people +3.3 %; on 9109 the young volcano's coast now carries a town of 21 500.
Domes and maars per world: `pooled.txt`.

## 6. Tests and mutants

New or rewritten: a cone on an older peak, on an island and at the top stands at every cell as high as planned; a valley of 26 cells is buried and one of 27 is not, both ways across, on a slope too; the closing equals its definition worked out on the whole map; the ground equals that of the same world without young volcanoes, levelled or not;
land levelled on another's curve; and the check's four survivors (stacked cones' ground, the south edge, the cell size, the age law), all red now.
**On the first build's sources three whole-world tests fail** (`tools/first_build.py`): 1 373 m too low on seed 24601, the ground 12 m off there, and the switch not inert under the hard top. Its rule, as a mutant, fails three unit tests.

**[corrected]** The check's own mutants found three that no test saw (the last claim instead of the largest in `marks_without`; K7 taking off positive lift only; the closing going round the north and south edge).

**93 mutants, one for each new constant and branch and each wrong place in the order: 93 red** on the committed code (`mutants.txt`, `tools/mutants.py`; green control; sources compared after). The first run left 8 alive. One was a parameter that did nothing, now gone. Two sat on a condition written twice, now asked once (`levels_land`).
Three needed the test of the borrowed levelling curve, one a coarser cell in the ground's test, one an assertion at the very top; all red when run again on their own. The switch of S12 itself is red only against the recorded traces (GT-trace), because `level_land` asks it a second time.

## 7. Gates, switch off (`gates.txt`)

GT-bench CPU, GPU and planet, GT-lod, GT-export, GT-info: equal to `../refactor-r1.5-c4-on-2026-12-26/` section 3. GT-world 1 925 lines: the 1 918 equal, and one new line a route, the switch. GT-coast 90 of 90 digests equal to `../refactor-r1.5-merge10-2026-12-23/`. fh_r2 7, g1 5, GT-trace references 5 passed. GT-switch: without the ten keys and the field all four dumps have R0's sha256.
GT-save, io and app route: 5 passed, no record moved. Parameters 210. Clippy: no warning on a new line. **Full suite, once, on the committed code: 7 949 passed, 0 failed, 258 ignored**, 92 binaries.

## 8. Not run

The gates with the switch on; a device; an old save generated again with the switch on; regions wider than 2 400 km or grids over 1 024 cells. No person has looked at the pictures.

## 9. The switch-on, and lines for the other documents

The list of the first README, section 8, stands; K9 and K10 print no trace row either. An independent check of this commit comes first.

- **`STATUS.md`**: "C-7 (`volc.young_after_ice`, branch `r1.5-c7`): the two faults of its check are mended (`refactor-r1.5-c7-fix-2026-12-27`), still off; it waits for a second check and the owner's look."
- **`OUTSTANDING_WORK.md`**, C-7: "second check of `5c1075b03`, then the owner sees `refactor-r1.5-c7-fix-2026-12-27/sheets/`."
- **`CAUSAL_ORDER_DESIGN.md`** 3.3: the planning copy is K9 (the land before the ceiling) and K10 (the ground under the young volcanoes, made from it as the planned land was made).

Tools: `c7f.rs` with `wire.py` (the harness), `run.sh`, `pool.py`, `mutants.py`, `first_build.py`, `build.sh`, `gates.sh`, `switches.py`, `save.sh`, `pic_build.py`, `on_tiles.gd`, `pics.sh` with `specs.txt`, `sheets.py`.

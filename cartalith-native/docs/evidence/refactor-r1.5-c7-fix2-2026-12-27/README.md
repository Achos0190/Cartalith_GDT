# C-7, second mending: a young volcano lies as thick as it was planned, and no valley is filled (`volc.young_after_ice`, still off), 2026-12-27

Branch `r1.5-c7`, worktree `C:/cw/c5`, code commit `d71db464f`. Not pushed. It answers the second check (`../refactor-r1.5-c7-fix-verify-2026-12-27/`), which refused the valley fill of the first mending (`../refactor-r1.5-c7-fix-2026-12-27/`).
**Off everywhere: no map changes until the owner has seen the pictures.** The third check (`../refactor-r1.5-c7-fix2-verify-2026-12-27/README.md`) passed it, off and on, and found three claims here wrong. They are corrected in place, marked **[corrected]**.

## 0. For the owner

**What changes when it goes on.** A volcano younger than 10 000 years is laid on the land after the rivers and the ice of the past have worn it. Every place under it rises by the volcano's thickness there, and by nothing more. It stands whole, and what stood there before (a peak, an island, a valley) shows through it, only higher.

Measured on 41 maps (30 regions, 11 planets): the seeds of both checks and of the builder.

| Bar | Result | Met |
|---|---|---|
| The laying makes no cliff | the step between two neighbouring cells grows by at most 0.01 m more than the volcano's thickness differs between them; the check's cliff count is 0 cells (656 with the fill, up to 34 km long) | yes |
| No sea becomes land but by the volcano's own thickness | 0 cells (821 with the fill) | yes |
| Volcanoes under 10 000 years come after the ice, none older does | 364 of 1 004 come after, on every map the set and order of the rule | yes |
| The sea level and the volcanoes' marks stay the same | to the last bit on every map | yes |
| The ground under a young volcano is the true ground | off by 0.0 m, on every map, against the same world whose young volcanoes were never stamped | yes |
| No young volcano ends too low | of 168 summits planned over 100 m the middle one ends as planned and 125 within 5 % of it; 13 are more than a tenth lower (44 today), one of them drowned (section 3) | yes, with that note |
| Islands stay islands | cells of young volcanoes at exactly 1 m: 697 today, **603** on | yes |
| Rivers | dry 0 > 0; climbing over 50 m 325 > **317** | yes |
| Lakes | 155 918 > 155 697 cells; 9601 495 > 368 (132 with the fill); 7106 loses three (104 cells) under young volcanoes that now stand whole | yes, with that note |
| Towns | 1 462 > 1 451, people +1.9 %; none in the water | yes |
| Towns on young volcanoes | 25 today, **22** on; within 9 km of a young vent 5 > 4 | owner's decision, not changed |
| Nothing breaks at the date line | 11 planets, two of them with a young volcano over the line (9414, 9419): the thickness steps less there than elsewhere | yes |
| Time added, 9601, median of 3 (min to max) | 1 024 cells 82 ms (80 to 109); 2 048 489 ms (485 to 597); 4 096 **2 082 ms** (2 073 to 2 083) of a world of 58 s. With the fill: 83, 550 and 3 173 ms | yes, with the note in section 1 |

**Pictures** (`sheets/`, off beside on; drawn by the app's own library, looked at by a script only): 7101, 7102, 7103, 7106, 9109, 9601 and the planet 7206, each as `_sat.jpg` (Satellite relief) and `_nat.jpg` (Natural Vibrant).
**The worst case is `9701_sat.jpg` and `9701_nat.jpg`,** added after the third check: 250 km wide under the strongest ice, the roughest world of all it measured. Closer on the largest new step (2 286 m at (560,633), 1 106 today) and on a scoria cone of 1 121 years that stands 1.7 km higher than today, 30 % over its plan, because an old caldera no longer cuts it.
Clearly different there: 0.1 % of the whole map, 2.9 to 5.8 % close up. The picture is no sharper than today at the step (5.31, 5.32), and a third sharper on the scoria cone (7.96, 10.81): it is steeper.
**The three clearest: `7106_nat.jpg`, `7103_sat.jpg`, `9601_sat.jpg`.** 7106 and 9601 have a close-up at the places where the refused build had its cliffs. No frame is empty or black, and the volcanoes have about as many level patches as today (at most 16 > 25 of 567 blocks of 12 pixels, 7106).
The change is quieter than on the sheets of the refused build: clearly different are at most 0.2 % of a whole map; close up 0.7 to 6.1 % on 7106, 1.0 to 1.9 % on 7103, 0.4 to 2.0 % on 9601, under 1 % on the rest. In the close-ups of the regions 82 to 100 % of that lies on or by the young volcanoes (`sheets_by_place.txt`); on 7206 most lies elsewhere, so that sheet shows little of C-7.
At the cliff of 7106 the satellite picture is as sharp as today (mean step of brightness 8.72 today, 8.58 on; 9.12 with the fill), at that of 9601 too (9.60, 9.65; `edge.txt`).

**For you to decide:** 1. does it go on? 2. the scoria cones, the 34 km volcanoes and the towns on young volcanoes are as they were: separate decisions, untouched here.

## 1. The choice: the bare thickness

`lay_down` raises every cell of a cone's disc by the cone's thickness there, through the world's top, and lowers none. The fill, its closing and their tests are gone (133 lines fewer in all).

**Why:** it is the simplest rule, and it cannot make a cliff: it moves two neighbours apart by no more than the thickness differs. It is what the stamp of S8 has always done to the ground it found. The cited source supports it: fallen ash and cinders lie over hill and valley alike (Wright, Smith and Self 1980, *J. Volcanol. Geotherm. Res.* 8, 315-336).

**What it leaves out:** lava runs down valleys and fills them (US National Park Service, *Inverted Topography*). An old valley therefore shows through a young volcano. The bar for keeping a fill was a clear fault that numbers show. There is none:

| On the land of young volcanoes, 41 maps | Today | On, bare |
|---|---|---|
| Cells in a valley over 200 m deep (within three cells) | 7 338 | 7 347 |
| over 500 m | 2 073 | **2 025** |
| over 1 000 m | 488 | **403** |
| Steps over 1 000 m | 48 918 | 48 814 |
| All but level land over 50 m | 688 | 572 |

So a young volcano is not more cut up than today's, which the rivers and the ice cut. No continuous fill was built: nothing asked for one.

**Against the fill, on the check's 22 maps** (its numbers for the fill, `../refactor-r1.5-c7-fix-verify-2026-12-27/measure/pooled.txt`; its own run without the fill gives the numbers of this build):

| | Today | With the fill | **Bare** |
|---|---|---|---|
| Land cells at a cliff of the laying (over 1 000 m) | | 656 (114) | **0** |
| Sea made land past the thickness, cells | | 821 | **0** |
| New land steps over 500 m | | 304 | **157** |
| Cells at 1 m | 385 | **282** | 336 |
| Rivers climbing over 50 m | 188 | 176 | **175** |
| Lake cells | 25 172 | 24 645 | **24 950** |
| Summits within 5 % of the plan, of 104 | | 67 | **76** |
| Summits over a fifth too high | | 12 | **7** |
| Towns | 706 | 697 | **701** |

The fill was better at one thing, the cells at 1 m. Those are low coasts that S24 holds at 1 m, not plates.

**Time.** Laying the cones (K8) takes 386 ms at 4 096 cells; with the fill it took 1 447. The other 1.7 s are K10, which makes the ground under the cones: it is the same as before (1 706 ms in the check) and this round did not touch it. Other lanes' work ran on the computer during all timings; the first run at 2 048 cells gave 610 ms (438 to 628). `measure/times.txt`.

**The places the check named** (heights in m; first cell / its neighbour):

| Place | Today | With the fill | Bare |
|---|---|---|---|
| 7106 (502,356) / (501,355) | 1 746 / 768 | 7 006 / 4 855 | **1 689 / 714** |
| 9601 (465,246) / (466,247) | 2 686 / 2 273 | 4 768 / 3 567 | **2 679 / 2 265** |
| 9608 (90,14) | 1 616 | 4 431 | **1 922** |
| 9103 (277,571) | -2 219 | | **-2 274** |
| 9419 (222,16), sea floor | -20 377 | -8 048 | **-20 040** |

## 2. What is still new against today

- **191 land cells of 108 558 have a new step over 500 m** (at least twice today's). 135 of them are in the ground before the cone lies on it (a trough of the ice, a river's cut); 30 are the cone's own flank, which today's ice or an old caldera had cut; the other 26 are neither alone. The laying makes none.
  **[corrected]** I had called those 26 "both a little". The check traced its own 51: every one is cut after the laying, by the last river pass and what follows it. 11 of my 26 are among them (9104, 9601, 9603, 9612); the 15 on 7101 and 7103 were not traced.
- **Cells at 1 m rise on four maps:** 7108 13 > 15, 9301 11 > 15, 9605 46 > 49 and 7206 1 > 2. The first three have the strongest ice: it leaves lower ground under the cone (inferred), and S24 holds what is then low coast at 1 m. The largest plate is larger on 9101 (2.0 > 2.1 km2), 9109 (1.9 > 3.6), 9110 (0.3 > 0.5) and 9203 (30.5 > 45.8, one cell of 15 km2 more).
- **Rivers climb more on three maps:** 7108 17 > 20 and 7113 5 > 6, one of them on a young volcano and in a lake, the rest away from the cones; 9104 0 > 4, all four on young volcanoes, one in a lake. Everywhere else as today or fewer (7106 25 > 14).

**The largest changes, one cell, finished map:**

| Where | Up | Down |
|---|---|---|
| On young volcanoes, land | +8 365 m 9103 (308,528); +7 467 m 7106 (499,368): old calderas had cut the planned cone | -2 032 m 9102 (354,399) |
| On them, sea floor | +4 149 m 9604 (537,493) | -6 672 m 9604 (506,482) |
| Beside them (to half a radius off), land | +2 382 m 9419 (73,21), one cell of 12 km | -998 m 9603 (346,295) |
| Away from them, land | +752 m 9608 (135,34) | -2 419 m 9414 (94,99), a valley one cell over |
| Away from them, sea floor | +4 866 m 9604 (547,503) | -4 286 m 9604 (463,422) |

Off the volcanoes these equal the world in which the young volcanoes were never stamped, or lie close to it: rivers and trenches that take another way because the cone was not there yet. 9604 has 61 764 m in a unit of height, so its sea floor moves in thousands.

## 3. Summits that are not where they were planned

- **Thirteen lower by more than a tenth.** One is drowned: 9301 (133,538), a scoria cone of 72 years planned at 544 m, laid at -495 m in a fjord the ice cut 1 000 m deeper; S24 holds it at 1 m. Seven stand on ground that is lower since (7108, 9104, 9414, 9610, 9611, two on 9612), or, four on 7113, on ground levelled like the land beside it (`../refactor-r1.5-c7-fix-2026-12-27/README.md` section 3).
  **[corrected]** The eighth, 9103 (265,592), 11 630 > 9 690 m, I had put down to lower ground too. That is 56 m of it. The rest is its summit crater: S13 swaps the caldera of S9 for a crater and adds the difference after the world's top has squeezed the summit, while K8 lays the whole cone through the top at once.
  With nothing worn that alone makes 1 937 m (the check's `measure/replay.txt`). It also makes crater cells lower on 7108 (1 008 m), 9102 (1 676 m) and 9602 (1 141 m).
- **Seven higher by more than a fifth** (most 1.50): 7106 (five) and 9103, where an old caldera had cut the planned cone, and one cone of 9609 two cells in radius.

## 4. Tests and mutants

- **New: `a_cone_makes_no_cliff`.** Two overlapping cones on a valley that opens like a funnel, a bay in a steep coast, a massif at the world's top, and hills: no step between neighbours grows by more than the thickness differs. **On the refused code it fails** (0.135 of the height scale at (45,46) on the funnel).
- **Sharper: `a_young_volcano_ends_as_high_as_it_was_planned`** (whole worlds, nothing worn) now holds the cone from above too. It fails on the refused code at 250 m too high. Up to 28 m of play is the dip of a foot's roughness: K8 lowers no cell.
  **[corrected]** 28 m is on the test's own worlds. On real ones the dip is up to 198 m (9102 (432,371), sea floor), and there too the ground stays.
- `a_cone_lies_as_thick_as_it_was_planned_on_any_ground` adds a gorge deeper than the cone is thick to the peak, the island and the massif.
- Gone with the closing: the valley, the window, the thin edge, and the valley over the date line. The disc over the line is held by the lifting's test against the real stamp.

**91 mutants, 91 red** on the committed rule (`mutants.txt`, `tools/mutants.py`; green control; sources compared after): 75 of round one's 93 (the closing's are gone), seven more for the rule, and the nine of the second check's twelve that still name code. Its survivors:

| Survivor | Now |
|---|---|
| the last claim instead of the largest, `marks_without` | red: two old cones overlap in the test, the weaker one last |
| K7 takes off only positive lift | red: one cell of the ground stands higher than the planned land |
| the closing goes round the north and south edge | gone with the closing |
| the third check's: `marks_without` stops at the date line | red since: an old cone stands over the right edge in `what_is_lifted_off_is_what_was_stamped` |

## 5. Gates, switch off (`gates.txt`)

GT-bench CPU, GPU and planet, GT-lod, GT-export (12), GT-info (96): equal to `../refactor-r1.5-c4-on-2026-12-26/` section 3. GT-world 1 925 lines: the 1 918 equal, 7 new ones, all the switch. GT-coast 90 of 90 digests equal to `../refactor-r1.5-merge10-2026-12-23/`. fh_r2 7, g1 5, GT-trace references 5 passed.
GT-switch: without the ten keys and the field all four dumps have R0's sha256. GT-save, io and app route: 5 passed. Parameters 210.

**Full suite, once, on the committed code: 7 946 passed, 0 failed, 258 ignored**, 92 binaries (three tests fewer than before: four gone, one new). Terrain and engine alone: 1 125 passed. Clippy: no warning on a new line.

## 6. Not run

The gates with the switch on; the app itself (the pictures come from its library, headless); a device; an old save generated again with the switch on; regions wider than 2 400 km. Only three worlds on the card (9601, 9103, 7106: the same bars and, but for one lake cell and one valley cell on 9601, the same numbers). Only one world is timed over 1 024 cells.
No person has looked at the pictures.

## 7. Files, and lines for the other documents

`measure/`: `pooled.txt` (a line a world, the fill's numbers beside), `worlds.txt` (everything; per young volcano its height planned, today, laid and finished), `times.txt`, `gpu.txt`. `sheets/`, `sheets.txt`, `sheets_by_place.txt`, `edge.txt`.
`tools/`: `c7x.rs` (the check's `c7w.rs`, with the changes its head names) and `wire.py`, `run.sh`, `pool_x.py`, `mutants.py`, `sheets_x.py`, `edge.py`, `specs.txt`. The rest are round one's (`../refactor-r1.5-c7-fix-2026-12-27/tools/`).

- **`STATUS.md`**: "C-7 (`volc.young_after_ice`, branch `r1.5-c7`): the valley fill is gone, a young volcano lies as thick as it was planned (`refactor-r1.5-c7-fix2-2026-12-27`); still off, waits for the owner's look."
- **`OUTSTANDING_WORK.md`**, C-7: "the owner sees `refactor-r1.5-c7-fix2-2026-12-27/sheets/`."
- **`MISTAKES.md`**, if wanted: "a morphological closing, or any fill by a fixed window, ends in a step where the hollow opens wider than the window; assert the step between neighbours, not the sums."

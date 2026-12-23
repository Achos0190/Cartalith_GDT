# Check of LC-32: the land fits at the date line

2026-12-23, branch `r1.5-lc32-verify` on `r1.5-lc32` (`19d4b12ce`). I built none of it. All figures are from my own runs and my own planets (`tools/lcv.rs`): seeds the builder did not use, six kinds of world, 14 to 44 plates,
quick release build, 1 024 cells round unless said. No source file is changed here. No picture was opened.

**MERGE, with the switch off.** It moves nothing. Switched on, the date line is an ordinary column: over 50 planets it steps 0.88 times as much as the others, before 5.3 times.
Two things should follow, neither at the size of today's planets: findings 1 and 2.

**Recheck of the five commits after it: MERGE too.** Both findings are cured: section 11. The trial merge with C-8 is green: section 12.

## 1. Findings

| # | How bad | What |
|---|---|---|
| 1 | medium, **before planets of fine cells** | **The river valley's width does put a cliff back** once a cell is smaller than about 2 km. The README files it under "no share seen", read only. `cartalith-hydrology::carve_network` cuts the valley's disc off at the first and last column (`x0`, `x1`). Step beside rivers at the line against elsewhere: 1.0 at 5 km a cell and wider, 1.2 at 2.3 km, 2.1 at 1.2 km, 4.3 at 0.6 km, 28 at 0.1 km. With the disc going on across the line (a scratch patch, not committed) 0.9 to 1.5. A 40 075 km planet of 2 048 cells has 20 km a cell: there the patch changes nothing measured. **It matters for world-scale terrain** (16 384 and 32 768 cells: 2.4 and 1.2 km) and for a small map marked "Whole world". So the README's "a 60 km planet fits" holds only without rivers, as in its test: with the app's settings the land still steps 6 times there. `valley.txt` |
| 2 | low to medium, at the switch-on | **The far half of a volcano at the line is raised, but nobody knows it is one.** `VolcanoIndex::winner_at` compares places without going round: 10 033 of 11 405 cells on the far side find no owner, 0 of 52 068 on the near side. So that half gets no volcano colour and its crater is not dried. `geology.rs` measures the core's distance the same way: 0 of 212 core cells on the far side are andesite, 6 149 of 6 192 on the near side. Before LC-32 there was no far half. On 800 km "planets"; at 20 km a cell discs hardly ever reach the line |
| 3 | low, a gap | **An imported planet's volcanic arcs still stop at the line** (6 to 23 times on seven of eight). `infer::stamp_volcanic_arcs` passes a fixed `false`; it can take the same switch as the age beside it |
| 4 | low, a gap | **Tests: 8 of my 12 mutants survive** (section 8). One would let a cliff inside the fade through |
| 5 | low, text | **A supervolcano sited by the rule never reaches the line:** `ellipse_on_land` asks for its whole apron inside the map. Only the forced one, used for measuring, crosses. The wrap in its stamp does no harm |
| 6 | low, text | **The reason for the new towns is not only "chosen by rank".** Section 6 |

## 2. Off is off

- **Switch off:** ten worlds against my own records of 2026-12-22 (`refactor-r1.5-seammaths-verify-2026-12-22`, seven regions and three planets, 60 fields, all places, roads, lanes and 13 layers): identical. Only the digest of the
  parameter list itself differs, which has new fields.
- **Switch on, seven regions:** identical.

## 3. The cause

**The test:** which share of the other columns steps more than the line? If the line is ordinary, that share spreads evenly over many planets, with a mean of 0.5. 50 planets, `rank.txt`:

| | Land: step at the line over the others | Mean share stepping more (even: 0.500 +- 0.041) | Planets where fewer than 5 % step more |
|---|---|---|---|
| Off | 5.28 | 0.015 | 94 % |
| Age alone | 4.70 | 0.020 | 90 % |
| Noise alone | 1.87 | 0.181 | 34 % |
| **Both** | **0.88** | **0.567** | **4 %** |

**The noise first, the age second, and nothing else that shows.** Land against sea at the line: 17.2 rows before, 1.8 after, 2.5 at other columns.

Stage by stage over the same 50 planets (`stages.txt`), the three passes the builder judged by reading or by eye:

| | At the line, switch on | Judgement |
|---|---|---|
| Old mountain stamps | 1.17 times, share 0.39 +- 0.05 (33 planets with mountains) | a hint, two spreads; gone in what is handed on (1.05, 0.44) |
| The belts' arch noise | belt weight 0.78 times, share 0.54; median of the 14 planets with a belt at the line 0.68 | none. The island and fold noises (18 to 65 km) do not close either and are not in the README; shorter than two or three cells, they show nowhere |
| Width of the river valley | none at this size | **finding 1** |

`continental_field` steps 339 times, and is read at the plates' centres only (`build_plates`): the builder is right.

## 4. The fade over the last eighth

50 planets with and without the switch, in 32 strips round (`band.txt`; strips 28 to 31 are the fade).

- **No band shows in the land.** Steepness in the four strips lies -1.2 to +1.1 spreads from the other 28. On over off: 0.98 east to west, 1.03 north to south.
- **Coarser shapes:** differences over 2, 8 and 32 columns are 4, 6 and 9 % smaller east to west than without the switch, unchanged north to south. Part of that is the cliff itself, which the switch takes away.
- **Direction of the ranges:** east-west over north-south steepness 1.04, 1.09, 1.07 and 0.98 in the four strips, against 1.05 +- 0.06.
- **In the noise itself it does show:** in the middle of the fade it is 18 % weaker (0.37 against 0.45), as a mean of two patterns must be, and changes 1.7 times faster. The land does not pass that on.
- The three sheets by my own script: colour step at the line 1.4 to 4.5 after against 7 to 23 before, in five of the six wider views, where other columns have 1.6 to 3.8. 2718's whole view keeps 11 (others 6): 5 % of its columns step more.

## 5. Combinations

| | Line over others, off > on | Mean share, on | |
|---|---|---|---|
| `crater.own_age`, `volc.age_weathering`, `causal_tail` (LC-31 in it), 100 craters, 8 planets | 5.46 > 0.76 | 0.65 | no value that is not a number, no river cell in the sea, uphill river cells as before (1.3 %) |
| The graphics card, 8 planets | 5.62 > 0.79 | 0.62 | both kernels ran on the card |
| All of it on the card | 5.43 > 0.76 | 0.65 | the same |
| **Imported whole-world heights,** 8 planets, each also turned half way round | age 7 to 44 > 0.7 to 1.3 | | heights untouched. Hardness follows. Arcs: finding 3 |
| **Thirteen awkward shapes,** 52 worlds each way: 8 x 4 to 64 x 512 cells, 60 to 40 075 km | | | no crash, no value that is not a number. Under 200 km round: finding 1 |

**Discs at the line** (`discs.txt`), 50 planets of 800 km:

- Volcanoes, calderas included, and craters: 9 366 and 32 cells inside a disc were unmarked without the switch, **0 with it**. Craters: no mark outside a disc.
- **Not doubled, not halved.** What a disc standing alone does to the land, near side and far side at the same distance: volcanoes 0.0247 and 0.0234 (without the switch 0.0328 and -0.0030), with the supervolcano 0.0188 and 0.0178, crater
  -0.0151 and -0.0138. Few stand alone: 3, 4 and 1.
- A disc can only be stamped twice if it is wider than the planet. Volcanoes and craters are held to 12 % of the shorter side. A supervolcano's apron could be, on a planet under about 185 km. By reading, not seen.

## 6. Towns, roads and names

**Confirmed,** 10 planets of 2 048 cells (`keep.txt`): of 477 places 111 keep their cell (2 to 29 a planet), 176 stay within 5 cells, 17 keep place and name; of 519 roads 5 keep their course. In the far half 66 of 238 keep their cell.

**The reason is mostly not the ranking.** Raise one cell half way round by a hair and all 477 places, names and roads stay. What moves them is that the whole far half moves, by 25 m on average, because three scales are taken from the
whole planet: the largest age, the largest noise, the land's range.

**A cheap way? Half of one. Tried in a scratch build, not proposed for building:** with those three scales held at their old values:

| | Same cell | Far half | Roads, same course | Far half moves by |
|---|---|---|---|---|
| Switch on | 111 of 477 | 66 of 238 | 5 of 519 | 25 m |
| Scales held | 190 | 115 | 51 | 9 m |

On one planet it saves 34 of 46 places, on others nothing: the land remap, the sea level and the climate have planet-wide scales too. It would mean working out the old age, noise and land each time only to read three numbers off them, and it
would tie every new planet to the fault. **My advice: accept the new towns.** Open planets do not change, and regenerating has its own rules for keeping the user's work.

## 7. The rain

**The cause is confirmed.** `finish_weather_grid_with` reads the coarse grid from edge to edge, `x / (gw - 1) * (ww - 1)`, so the stretch from the last coarse column back to the first has no room. If that is all, the step at the line must be an
ordinary step over one coarse cell. It is: **0.99 times (median of 16 planets), 3.9 times a step over one cell.** At 2 048 cells a coarse cell is 8.6 cells, which gives the builder's larger figures.

**The same enlargement serves:** the coast and river moisture (`apply_climate_moisture_correctors_with`), **the ocean currents' share of rain and temperature** (`apply_ocean_currents`; its part of the temperature steps 1.7 times, at
most 7.9; the finished temperature is ordinary, 0.6 times), the windthrow's wind, the drawn wind and ocean layers, and the continentality grid. One cure has to go through all of them and through the grid's own reading of the
heights, which goes edge to edge as well. Its own row, as the builder says.

## 8. Mutants

`tools/mut.py`, `mutants.txt`; none is the builder's. Each ran against the terrain and the engine crate, all tests (1 046).

| Mutant | |
|---|---|
| The age's diagonal at full precision | KILLED |
| Volcanoes in provinces cut off | KILLED |
| The fade read from the wrong side | KILLED |
| Noise fades on a regional map | survived, and changes nothing: that arm is only read inside `if world` |
| **The fade as steep as a cliff** (nothing for nine tenths of it, then a jump) | **SURVIVED** |
| **An import's age stops at the line; a regional import reads the switch** (two) | **SURVIVED** |
| **Volcanoes without provinces cut off** (the second of the two calls in `volcanism`) | **SURVIVED** |
| **Calderas re-cut without the wrap** in `old_volcano_kinds` | **SURVIVED** |
| **A volcano's lumps, a caldera's new shape, a supervolcano's scallops read by the column, not the place** (three): a crease down the middle | **SURVIVED** |

**Eight survive that change something.** Most are the builder's own places asked in another way: the switch reaching a second call, or the *place* a disc reads its noise at. The code is right in each of these places: the ranks of section 3, the imports and the discs of section 5 came out as they should, and I read the rest. The first survivor is the one that matters: the test
holds the last column against the others, so a cliff moved a few columns inward passes. Wanted with the switch-on: no column of the fade may step more than the columns outside it; one import, one planet and one
region; the caldera and the lumps in the disc test, which today stamps smooth cones only.

## 9. Gates

- **Full workspace suite, once, on the clean tree:** 7 779 passed, 0 failed, 257 ignored, 89 binaries, doctests 1 / 0 / 2.
- The switch-off records of section 2.
- Merges on paper (`git merge-tree`) with `claude/codebase-refactor` (`c5bb7b95e`), `r1.5-sw1` (`df283203c`), `r1.5-fx08c` and `r1.5-gui-texts`: no conflict. With `r1.5-c8` (`1f4b64a01`): one, in
  `cartalith-engine/src/lib.rs`.

## 10. Not run

- GT-bench, GT-coast, GT-world, GT-save and clippy: the builder's runs stand, with my ten worlds beside them. A window, a device, timing.
- Whether goldens turn red with the switch on in the defaults (D-2): not repeated.
- Real planets of 8 192 cells and more: finding 1 is measured on smaller planets with the same size of cell.
- The app's own drawing: the pictures are judged from the builder's sheets.

## 11. Recheck of the five commits after it (`7d6a9e5f8` to `fe3d6a9fa`)

**MERGE, with the switch off.** Findings 1 to 3 of section 1 are cured, by my own cases. Nothing is cut twice that matters. With the switch off exactly two answers change, and on planets as the app makes them neither occurs: 150 planets, 50 of them again at 2 048 cells, 173 of the 200 really turned.

**The river valley** (`valley_recheck.txt`, `rivers.txt`, `tiny.txt`). Step at the line over elsewhere, beside rivers, 12 planets of 512 cells round, switch on:

| Cell | Today's order: before > now | Causal order: before > now |
|---|---|---|
| 0.59 km | 4.31 > **1.06** | 3.20 > **1.49** |
| 0.29 km | 7.12 > **0.91** | 5.90 > **0.94** |
| 0.12 km | 27.6 > **1.32** | 26.6 > **1.34** |

- **Special rivers, 96 cases:** along the line in one column, along it from side to side, over it and back, over it by corners, two tributaries joining from both sides, a mouth on it (straight and over a corner), a lake on it; each with
  both rules and six widths. Every one is, bit for bit and with every cell cut as often, the same river 24 columns inland. The control (cut off at the line) differs in 64 of the 96; the other 32 are valleys too narrow to reach over.
- **A planet narrower than its valley:** the widest valley is about 47 cells to each side at 60 km round and 70 at 5 km, on any grid. So a disc can meet itself only on a grid of about 140 columns or fewer. There a cell is cut twice by one disc:
  no difference on 128 columns and more, at most 1.5 m in one or two cells on 64 columns. No cell goes missing, no step is infinite, no time is lost. Not worth a line of code.

**The volcano's owner** (`far_half_recheck.txt`, `turned_*.txt`):

| 50 worlds of 800 km round, 60 volcanoes | Before | Now |
|---|---|---|
| Cells of the far side without an owner | 10 033 of 11 405 | **0 of 11 405** |
| Andesite in arc cores there | 0 of 212 | **211 of 212** (near side 6 159 of 6 192) |

- **"Judged by its own marks" holds.** 230 planets made with the switch and the ageing off: 46 volcanoes reach the edge, **none** is taken for a whole one. With ageing on, 100 more: of 77 only the 8 domes and maars, which are whole. Saved and reopened
  (41 planets, through the real writer and reader): the same answer in every number. Turned: nothing is dropped that was kept.
- **With the switch on** (`touching.txt`, 50 worlds, 67 volcanoes at the edge, and 74 with ageing): every stamped volcano with a cell beyond the edge is recognised, and none of its cells there lacks its mark. The 12 that are not have no
  cell beyond it; they still leave the table when the planet is turned, as the builder says. **Left, low:** a flood basalt over the line (7) still ends there in colour and rock, as today; the builder's list does not name it.

**With the switch off: what changes.** Both changes are real, and I found no third: ten worlds against my own records (4 033 lines: fields, places, roads, lanes, 13 layers) are identical, and every other reader asks the switch or the same marks.
A volcano that owns its far half gives that ground its colour, its name in the Sample panel and its landmark text; no height changes.

| | Planets | Volcanoes | With a volcano known on both sides now | Cells whose volcano changes | Of these on land |
|---|---|---|---|---|---|
| **(a) Turned, the app's settings, 1 024 cells** | 150 (130 turned) | 3 578 | **0** | **0** | **0** |
| (a) the same, 2 048 cells | 50 (43 turned) | 1 200 | **0** | **0** | **0** |
| (a) forced: 800 km round, 60 volcanoes | 30 (26 turned) | 1 819 | 18 planets, 36 volcanoes | 3 992 (0.1 %) | 434, on 4 planets |
| **(b) Ageing on, not turned, the app's settings** | 50 | 1 178 | **0** | **0** | **0** |
| (b) forced: 800 km round, 60 volcanoes | 50 | 3 070 | 8 domes and maars | 18 | 18 |

- **"A cone under water" is nearly but not quite right.** The edge goes to the column with the least land, which can still cross an island: on the small planets 24 of the 36 have their centre on land. Of the 200 ordinary runs four had small cones at the new edge, some on an island, and
  none reached a cell beyond it.
- Both changes put right what was wrong (half a volcano without its colour). Volcano ageing is itself off in the app.

**Imported planets' arcs:** 6 to 23 times on seven of eight > **0.02 to 2.1**, as made and turned; the eighth has no arc near. Heights untouched. One of the eight still has rock 27 times as steep there: a plate's edge lies exactly on the line, as in section 5.

**Mutants** (`mutants3.txt`, `tools/mut3.py`; the control is green):

| Mutant | |
|---|---|
| Only the graded carve stops at the line | KILLED |
| The tiles, the export session, the Sample panel and the crater lake's pattern, all four without the far half | **SURVIVED** (2 532 tests) |
| The landmark text does not know the far half, nor a lake in it | **SURVIVED** |
| A dome or a maar over the line owns its near half only: **change (b)** | **SURVIVED** |
| With the switch off, the turn keeps the volcanoes that the old edge cut off | **SURVIVED** |
| With the switch off, every planet cuts its valleys, or dries its craters, over the line | **SURVIVED** the engine's tests for the seam, the carve and the craters; whether a gate's record of a planet catches it was not tried |
| A region reads the switch in the river carve | **SURVIVED**: the region's test makes no rivers |
| Half the mark is enough to stand over the line; a flood basalt owns ground there | **SURVIVED** |
| A bucket of the index is named twice | survived, and costs only time |

The code is right in each of these places, by reading and by the runs above. **Wanted at the switch-on, not before:** rivers and dry craters in the region's test, one off-planet record for both, a dome in the owner's test, one test through `LodSnapshot`.

## 12. The trial merge `r1.5-merge4` (not pushed)

`c5bb7b95e` + `r1.5-lc32` (`fe3d6a9fa`) + `r1.5-c8` (`e45e4ca6d`), head `f7324c8d5`. All switches off.

- **Conflicts:** none with `r1.5-lc32`; one file with `r1.5-c8`, `cartalith-engine/src/lib.rs`, twice the same: each lane adds a field after `WorldParams::causal_tail` and its default. Both kept, `rebound_lifts_beds` then `seam_fit`.
- **Nothing else to join by hand:** `build_geology` and `stages/carve.rs` merge by themselves; `r1.5-lc32` adds no call of `compute_civilisation` and no line to a file under the line ratchet, so C-8's numbers in `layering.rs` stand.

| Gate on the merged tree | |
|---|---|
| Full workspace suite, once | **7 801 passed, 0 failed**, 257 ignored, 89 binaries, doctests 1 / 0 / 2 |
| GT-bench, CPU | `terrain=c88c4ad7cf4a64f9 civ=23d3e0d8aa93d235`: equal |
| GT-world, by line name | 1 883 lines. LC-32's 1 862 and C-8's 1 876 all present and equal; the rest are the other lane's new parameters, 7 lines each |

**Not run in this recheck:** clippy, GT-coast, GT-save, GT-switch, the graphics card, a window, a device, timing; both switches on together. The far half in the tiles and the export session is read, not measured.

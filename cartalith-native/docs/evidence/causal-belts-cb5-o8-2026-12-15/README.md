# CB-5, question O8: should the rivers choose the gaps? (2026-12-15)

The fourth and last Python round on CB-5's trunks. The earlier rounds placed the trunks first and grew the folds round
them (Ruling KK's order), and the folds sent the water elsewhere. This one turns the order round: folds first, sediment
on the syncline floors, then the trunks are the rivers that form. **O8 is still the owner's question.** This is a
measurement under Ruling KR (c); section 11.1 of the study is not changed by it, and **no Rust changed**.

**Result.**

- **Arm A (the rivers choose every gap) passes every bar CB-5 is judged on**, on all five regional worlds: section 3.
  Two of those passes cost nothing in this order, though: CB-R3b is true by construction, and filling the synclines is
  what removes the basins CB-R4 counts. The measures that can still fail are in section 4.
- **The drainage pattern is a real fold belt's** by junction angle and by the share of streams along strike, on the
  three 3 200 km worlds.
- **Three things are still not like a real belt**: the water is gathered into big rivers about half as much, the outlets
  stand closer together than Hovius's, and one flank of seed 31337 drains as a comb.
- **Arm B (older rivers kept across the folds) adds little.** The pattern hardly moves, and the older rivers collect
  0.26-0.60 of their own ground, as in the earlier rounds. In the frames they read as scratches across the belt.
- **Pinning the trunks adds little too.** The folds and the filled synclines make the same pattern before any trunk is
  cut (section 4, first column).

**Recommendation, not a ruling:** put the folds and their sediment first, and drop CB-5's separate trunks and the fixed
third of older rivers. Let the dissection stage (CB-8) carve the rivers that form. If CB-8 turns out to move or dam
them, arm A's pins are the tested fallback.

Contents: 1 what was run; 2 sources and judgements; 3 the bars as written; 4 what can still fail, against two real
belts; 5 the frames; 6 the grid chooses too; 7 limits; 8 reproduce.

## 1. What was run

- Worlds: run 3's, dumped again from the engine at `bb9401ba` (`tect.belt_causal` on, BR-3's folds off). Region 3 200 km
  seeds 12345, 31337, 4242; region 1 600 km seeds 12345, 31337; the planet, seed 12345. `stage3_drain.py` printed the
  committed stage-3 results again, line for line, on all six.
- Stage 3 is the drained one (the belt's own basins filled with sediment, `../causal-belts-cb5-stage3-2026-12-15/`).
- `o8.py` builds the surface and prints the bars; the order of its steps is at its top. `pattern.py` reads the drainage
  pattern, on our worlds and on two real belts. `grid.py` asks whether a coarser grid picks the same gaps. `rows.py`
  shows why run 3's whalebacks were equal, and `width.py` reads the gathering by the belt's width. `sheets.py` draws the frames.
- **Older rivers:** asked for at one third and at two thirds of arm A's trunk count. The folds bring their own rivers as
  well, so the share that came out is 0.25-0.32 and 0.36-0.52. The columns below are named "about 1 in 3" and "about
  1 in 2" for that reason.
- **The planet** has 0.4 of a cell to a fold, so it gets no fold and no trunk (section 11.2's rule: none under two
  cells). Its stage 3 reads as in run 3: 11 basins, 1.2 m RMS outside the belts.

## 2. Sources and judgements

**The share of older rivers is a judgement.** No source gives one. Searched: Oberlander 1965; Ramsey, Walker and
Jackson 2008; Burberry, Cosgrove and Liu 2008; Collignon et al. 2016; Lee 2019 (opened: a global list of 1 549
transverse drainages, with no split by cause). What was found, as search summaries: only two rivers, the Mand and the
Kul, run through the Fars part of the Zagros; Fars has at least 35 water gaps and 34 wind gaps.

| Used for | Value | Source |
|---|---|---|
| Whaleback length | median 20.2 km, 90th percentile 61 km, at most 200 km | The study's own measurement on the Zagros DEM (section 5.1). The 200 km is Kabir Kuh, **search summary** |
| Spacing of the rows | varies by 21 % round its mean | 14 +- 3 km in Fars, **search summary** |
| Height | 0.5 to 1.0 of BR-3's amplitude, less for short folds | Zagros fold relief "typically reaches 1000 m" (Mouthereau and Yamato 2011, EGU abstract, opened); the 500 m end is a **search summary** |
| Syncline sediment | 0.5 m/km | run 3's plain grade |
| Trunk size | 1 000 km^2 where it leaves the belt, followed up to 100 km^2 | the study's "big river" and channel thresholds |

Judgements, with no source: every other constant at the top of `o8.py`.

**The equal pills in run 3's frames were a fault of the recipe.** Each row of whalebacks was built from the middles of
the row before, so every length was an average of two, and the spread of lengths fell from 0.56 to 0.22 of the mean in
20 rows (`results/rows.txt`). Here every row draws its own lengths (spread 0.97). Ridge bodies on our 3 200 km worlds
now measure 12-15 km at the median and 43-82 km at the 90th percentile; the two real belts read 8-22 and 38-66 on the
same grid.

## 3. The bars CB-5 is judged on, as written

Worlds in the order 3 200 km 12345 / 31337 / 4242, then 1 600 km 12345 / 31337.

| Bar | Limit | Run 3 | **Arm A** | Arm B, about 1 in 3 | Arm B, about 1 in 2 |
|---|---|---|---|---|---|
| Trunks (older ones) | | 26 / 94 / 30 / 13 / 95 | 37 / 81 / 73 / 23 / 25 | 37 (12) / 99 (27) / 78 (24) / 29 (8) / 32 (8) | 48 (25) / 124 (54) / 77 (28) / 28 (13) / 41 (17) |
| CB-R4 closed basins | 30 | 106 / 101 / 210 / 51 / 24 | **1 / 4 / 3 / 1 / 0** | the same | the same |
| CB-R3a outlet delivery | 0.95 | .96 / .91 / .93 / .92 / .95 | **1.00 / .98 / .99 / 1.00 / 1.00** | 1.00 / .97 / .97 / .97 / 1.00 | **.94** / .96 / .97 / .96 / .98 |
| CB-R3b own-course share | 0.8 | .16 / .44 / .21 / .16 / .18 | **1.00 / .99 / 1.00 / 1.00 / 1.00** (by construction) | 1.00 / .99 / 1.00 / 1.00 / 1.00 | **.47** / .94 / .99 / .80 / .95 |
| the same, older rivers only | 0.8 | | none | **.34 / .60 / .46 / .32 / .26** | **.31 / .56 / .44 / .32 / .29** |
| CB-R5 sinuosity | 1.05-1.4 | 1.13 / 1.07 / 1.18 / 1.10 / 1.08 | 1.28 / 1.20 / 1.32 / 1.26 / 1.19 | 1.24 / 1.18 / 1.23 / 1.21 / 1.15 | 1.19 / 1.15 / 1.23 / 1.17 / 1.16 |
| CB-R5 straight over 20 km | 0 | 1 / 1 / 0 / 0 / 2 | 0 on all | 0 on all | 0 on all |
| CB-R6 cells under the cap | 0 | 69 / 4 / 16 / 0 / 115 | 0 on all | 0 on all | 0 on all |
| RMS outside the belts, m | 20 | 1.2 at most | 5 / 6 / 7 / 3 / 7 | the same | the same |

- **CB-R3b is no test in arm A.** A trunk's own ground is the ground that drained to its river before the trunk was
  pinned. The older rivers are the ones it still tests, and they miss it.
- **CB-R4 passes because the fill removes basins.** What it took is the honest reading: sediment on 4-8 % of the belt,
  17-35 m thick at the median and 62-139 m at the 90th percentile.
- A trunk's line is drawn again, up to four times, when its river leaves it or it breaks CB-R5 or CB-R6. Older rivers
  are chosen only from run 3's courses that keep both bars, so B's R5 and R6 are 0 by selection.
- **CB-R5 is stricter than nature.** On the same grid, 8 of 27 big rivers in the Zagros and 17 of 41 in the Valley and
  Ridge run straight, within one cell, for more than 20 km. The bar was not changed.

## 4. What can still fail, against two real belts

Our surfaces and the two DEM windows of the study are read by one code (`pattern.py`), on one grid (1.5625 km cells) and
inside the study's own belt mask. The study's measures come back as it printed them: 0.74 and 0.50 big rivers across
the belt line per 100 km.

| | No trunk pinned | **Arm A** | Arm B, about 1 in 3 | Zagros | Valley and Ridge |
|---|---|---|---|---|---|
| Channels along strike, share | .50 / .55 / .47 / .40 / .41 | .50 / .52 / .45 / .39 / .40 | .48 / .51 / .43 / .38 / .39 | .50 | .51 |
| Channels across strike, share | .24 / .19 / .28 / .28 / .29 | .23 / .19 / .27 / .28 / .30 | .26 / .20 / .29 / .27 / .31 | .17 | .19 |
| Junction angle, median, degrees | 56 / 53 / 60 / 59 / 40 | 58 / 60 / 68 / 59 / 44 | 59 / 70 / 68 / 67 / 51 | 59 | 72 |
| Junctions over 60 degrees, share | .41 / .45 / .51 / .45 / .38 | .46 / .50 / .59 / .44 / .38 | .48 / .61 / .60 / .53 / .43 | .48 | .66 |
| Rivers over 1 000 km^2 across the middle of the belt, per 100 km | .67 / .33 / 1.03 / .81 / .05 | .67 / .40 / 1.03 / 1.08 / .05 | .76 / .40 / 1.00 / 1.35 / .05 | .74 | .50 |
| The same at the mountain front (CB-R1's other reading) | | .81 / 1.44 / 1.48 / 1.11 / .46 | .72 / 1.44 / 1.48 / 1.11 / .30 | not measured | not measured |
| Belt water that reaches a 1 000 km^2 river inside the belt | .17 / .13 / .33 / .12 / .02 | **.18 / .13 / .34 / .16 / .03** | .17 / .13 / .37 / .18 / .03 | .35 | .61 |
| Own share on fixed ground (below) | .22 / .16 / .35 / .17 / .14 | **.22 / .15 / .37 / .24 / .15** | .22 / .16 / .41 / .26 / .18 | .44 | .60 |
| CB-R2, front-to-divide over outlet spacing (1.91-2.23) | | **4.6 / 2.7 / 5.0 / 3.4 / 0.3** | 4.4 / 2.3 / 4.3 / 5.4 / 0.2 | not measured | not measured |

- **Own share on fixed ground** is the form of CB-R3b that can still fail: a river's ground is the part of the belt
  nearest to it, which no flow decides, and the number is the median share of it that drains to that river first. Two
  real belts read 0.44 and 0.60, so CB-R3b's 0.8 would fail the Zagros as well. Ours read 0.15-0.37: short of both.
- **The gathering is the real shortfall.** It is not the belts' width: on the three 3 200 km worlds it reads much
  the same where the belt is 50-100 km from front to divide and where it is over 150 km (`results/width.txt`). Pinned trunks do not change it either.
  A real belt has had millions of years of one river capturing the next; whether CB-8's dissection supplies that was
  not tested.
- **CB-R1 as written** (0.15-0.8, the study's count): two of three 3 200 km worlds are inside, and 4242 is over, at
  1.03. At the front the count is higher, because rivers grow on the way out.
- Our 1 600 km seed 31337 has only eight junctions, so its pattern row says little.

## 5. The frames

Opened and judged: `frames/arms_*.jpg` (arm A and arm B at x1 and x4, with every stream over 60 km^2) and
`frames/real_*.jpg` (arm A's 800 km window above the Zagros and the Valley and Ridge, same scale, same renderer, same
river rule).

- **Seed 4242 (`real_region3200_s4242.jpg`) is the best world.** Rivers run along the synclines, take short streams at
  right angles from both sides, and step through a gap to the next one. Beside the Zagros the river map reads as the
  same kind of country.
- **Seed 31337 (`real_region3200_s31337.jpg`) is the worst.** On its western flank the folds run obliquely down to the
  front, so each syncline keeps its own river, and a dozen or more of them leave side by side. That is the comb again.
- **The whalebacks are no longer equal pills.** Their length, width and height vary, and long ridges stand beside short
  ones. **They still do not look real:** the rows follow one another like contour lines, stand too close in the narrow
  fans of 31337, and read as steps on 12345. In the Zagros fewer folds stand out and they are more broken. That is
  CB-6's shape to settle, not this question's.
- **Older rivers read as scratches.** In arm B they cut straight over ten or more folds in a trench of even width. Over
  all trunks, the 90th percentile of the cut below the folded ground is 310-570 m on four of the five worlds, against
  180-250 m in arm A.
- Broad pale blue patches on the lowland are filled flats where plain D8 runs in parallel lines. They are the
  renderer's routing on flat ground, and the real windows show them too.

## 6. The grid chooses too

Trunks placed by rule are lines in kilometres, and any grid draws the same ones (section 11.2). Rivers that form on a
grid belong to that grid. With the same folds put on cells twice as wide, **54, 57 and 64 % of the big rivers of the
3 200 km worlds leave by the same gap** (within 10 km), and 78 and 76 % at 1 600 km (`results/grid.txt`). By area it is
53, 62, 76, 88 and 89 %. So a closer view of the same belt could move some of its rivers. Every river the engine routes today depends on its grid in
this way; a belt pipeline that must hold still across zoom would have to find its rivers once, on one fixed grid, and
keep them as lines.

## 7. Limits

- Every surface here is before erosion. Whether CB-8 keeps these rivers is not known.
- Three seeds at 3 200 km and two at 1 600 km; the bars of section 11.5 that ask for five seeds are not settled here.
- Two real belts, at 1.5625 km cells. A real cell takes the lower quartile of its block, so that a gorge narrower than
  a cell lets its river through; ours takes the pinned floor.
- A river over 1 000 km^2 that leaves and returns to the belt is counted once, at its last way out.

## 8. Reproduce

1. In a scratch worktree add one line to the `match` on arm parts in `crates/cartalith-godot/tests/mrb_belts.rs`:
   `"nf" => p.tect.belt_folds = false,` (run 3's dump, its README section 9; not committed). Dump arm `c0+nf` with
   `MRB_ARMS=c0+nf MRB_FRAME_SEEDS=0 MRB_FIELDS=<dir>` and the worlds of section 1.
2. `CB5_FIELDS=<dir> CB5_OUT=<scratch>`, then `python stage3_drain.py <stem>` in run 3's folder.
3. Here: `python o8.py <stem> 0`, then `0.3333` and `0.6667`; `python pattern.py <stem> none 0 0.3333 0.6667`;
   `python grid.py <stem>` and `python width.py <stem>`; `python sheets.py <stem> <corner> <real dir>` with the corners 600,1080 (4242), 740,690
   (12345), 150,820 (31337) and 700,560 (1 600 km, 12345); `python rows.py`.
4. The real windows: the study's `tools/fetch.py` and `dem.window` at zoom 8 (its README), saved as `real_<name>.npy`;
   `python pattern.py real <dir>`.

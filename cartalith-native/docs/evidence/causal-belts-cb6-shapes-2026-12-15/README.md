# CB-6's fold shapes: the best state after two rounds, not settled (2026-12-15)

Ruling KS put the folds before the rivers and asked CB-6 to fix three faults of the prototype
(`../causal-belts-cb5-o8-2026-12-15/`): the river comb on seed 31337's western flank, folds that follow one another like
contour lines, and fine parallel ridges on low plains at 800 km. This lane tried to settle the fold shapes in Python before
any Rust. It changed no Rust.

**Result: one fault of three is fixed, and CB-6's shapes are not settled.** Two rounds of changes are used, so the stop rule
applies and nothing was retuned afterwards.

| Fault | State |
|---|---|
| Washboard on low plains | **Fixed** on the five 800 km worlds. It was BR-3's folds drawn on the forearc. Seed 2 keeps about six low ridges on one plain |
| Comb on 31337's western flank | **Halved, not gone**: 28 rivers leave side by side before, 12 to 15 after (three random draws). CB-R2 falls from 9.63 to 2.31-4.37; its limit is 1.91-2.23 |
| Combs on other flanks | **Not better, and worse after erosion.** A flank with few or no folds still drains as a comb, and the new design leaves more flanks without folds |
| Contour-line look | **Not fixed.** The folds are separate, tapered and longer, but still run in step. Their coherence rose on four of the five 3 200 km worlds, to 0.74-0.90 (it was 0.69-0.82), against 0.18-0.60 on real belts |

Study section 11.10 holds the design with every constant and its source, and what must be settled before Rust starts.

## 1. How it was measured

- **Worlds.** Tuned on 3 200 km seeds 12345, 31337, 4242 and 1 600 km seeds 12345, 31337. Checked on the planet (12345) and
  800 km seeds 1, 2, 3, 4, 123456. Held out until the design was frozen: 71077345 and 483920 at 3 200 and 1 600 km.
- **Start.** The engine's `S3 = L + E` without BR-3's folds, its own basins filled with sediment (run 3), as in run 4.
- **The comb, per flank (`flank.py`).** A flank is one side of the drainage divide along one margin. The committed reader
  grouped outlets by side of the margin. On an ocean-continent margin the divide stands well inland, so both flanks fell in one group and
  31337's western flank had no row. The new reader gives that flank 28 outlets and CB-R2 9.63 on the old prototype, so it
  sees the comb the owner saw. **Run 4's CB-R2 row (4.6 / 2.7 / 5.0 / 3.4 / 0.3) was read by the old grouping.**
- Three numbers per flank: **R2**, CB-R2 as written (front-to-divide distance over the distance to the nearest outlet);
  **mean**, the same over the mean spacing; **worst8**, `mean` over the eight outlets closest together. Rivers that share a
  gap (within 10 km) count once.
- **After erosion** means after a stand-in, section 6. It is not CB-8 and no bar is judged on it.
- Everything else is read by one code on one 1.5625 km grid, on our worlds and on six real belts (`read.py`).

## 2. No real belt lies inside CB-R2 as written

Front and divide lines were placed by hand on the study's DEM windows.

| Belt | Outlets | R2 | mean |
|---|---|---|---|
| Zagros | 5 | 6.91 | 1.48 |
| Valley and Ridge | 4 | 3.02 | 1.24 |
| Himalaya | 7 | 1.59 | 1.32 |
| Alps, south side | 9 | 1.56 | 1.65 |
| Andes, Bolivia, east side | 5 | 2.48 | 2.50 |
| Rockies, Canada | 5 | 1.70 | 1.22 |

**None lands inside 1.91-2.23.** Three are above it, the comb's side, with 4 or 5 outlets each. Three are below it, where rivers
stand farther apart. Only the Alps have the eight outlets the bar asks for, and they read 1.56. Moving
the hand-placed front 8-16 % toward the divide moves R2 between 1.0 and 10.4, and `mean` between 0.8 and 2.7. The limit was
not moved. `mean` is steadier, and by it the real belts span 1.22-2.50. Which reading decides is not this lane's choice.

## 3. Before and after

One random draw; 3 200 km worlds. Real range: the six belts.

| | Limit | 12345 | 31337 | 4242 | *71077345* | *483920* | Real belts |
|---|---|---|---|---|---|---|---|
| | | before → new | before → new | before → new | *held out* | *held out* | |
| Closed basins, CB-R4 | 30 | 1 → 1 | 4 → 4 | 3 → 3 | 4 → 4 | 1 → 1 | |
| Big rivers across the belt per 100 km, CB-R1 | 0.15-0.8 | .46 → .41 | .46 → .40 | .58 → .63 | .43 → .41 | .26 → .29 | .15-.74 |
| The same at the front | | .81 → .58 | 1.33 → .91 | 1.48 → .97 | .92 → .95 | .65 → .47 | not measured |
| RMS outside the belts, m | 20 | 5 → 0.4 | 6 → 0.9 | 7 → 0.4 | 3 → 1 | 15 → 14 (the fill's) | |
| Streams along strike, share | | .52 → .47 | .54 → .70 | .46 → .54 | .54 → .66 | .67 → .58 | .49-.56 |
| Junction angle, degrees | | 68 → 70 | 39 → 82 | 68 → 76 | 70 → 61 | 64 → 68 | 59-79 |
| Belt water reaching a big river inside the belt | | .31 → .27 | .23 → .10 | .32 → .31 | .31 → .30 | .40 → .30 | .35-.84 |
| the same after erosion | | .59 → .59 | .66 → .63 | .64 → .64 | .61 → .62 | .68 → .63 | .35-.84 |
| Coherence (the contour look, B1) | .10-.45 | .69 → .80 | .82 → .74 | .71 → .85 | .79 → .90 | .81 → .86 | .18-.60 |
| the same after erosion | | .31 → .30 | .46 → .31 | .26 → .31 | .35 → .43 | .46 → .34 | .18-.60 |
| Ridge length, km, p50 / p90 | p90 35-70 | 19/57 → 16/64 | 9/57 → 13/50 | 13/53 → 16/75 | 17/58 → 19/81 | 13/66 → 20/76 | 8-22 / 38-66 |
| Ridge width, km, p50 / p90 | | 3.5/12 → 2.7/16 | 1.4/5 → 2.5/7 | 2.7/7 → 2.6/9 | 3.3/7 → 3.1/6 | 1.5/7 → 2.6/8 | 2.9-7.5 / 14-24 |
| Ridge height, m, p50 | | 584 → 539 | 461 → 527 | 451 → 448 | 646 → 601 | 465 → 478 | 138-694 |
| Ridge spacing, km, p50 | 5-12 | 9.4 → 9.4 | 7.8 → 7.8 | 9.4 → 10.9 | 10.9 → 10.9 | 7.8 → 9.4 | 10.9-14.1 |

Also: no fold where `E` is 0 (CB-F1), no fold over 0.8 `E` (CB-C2 b), no closed crest loop (CB-F2) on any world. CB-F2's
35 degrees holds by construction, since each axis is the strike turned by its own small angle. LB-B4 was not read with its own script. The planet draws no fold
and stays cell for cell the surface without them. All worlds: `results/tables_worlds.txt`.

**The comb, every flank of 3 200 km worlds** (`none` is the surface without folds; `new` has three draws):

| | Flanks over 2.23 | R2, median | mean, median / p90 | worst8, median / p90 | Outlets a world |
|---|---|---|---|---|---|
| none | 15 of 15 | 4.69 | 1.90 / 3.08 | 3.29 / 8.16 | 74 |
| before | 12 of 14 | 3.79 | 1.77 / 3.23 | 2.50 / 7.84 | 68 |
| **new** | **39 of 42** | 4.25 | 1.89 / 2.67 | 2.85 / 4.84 | 60 |
| none, eroded | 12 of 13 | 5.03 | 2.55 / 3.24 | 4.39 / 10.56 | 82 |
| before, eroded | 9 of 14 | 2.48 | 1.33 / 2.44 | 2.07 / 4.92 | 49 |
| **new, eroded** | **32 of 36** | 3.83 | 1.85 / 2.67 | 2.87 / 5.23 | 55 |

- **What improved:** the worst combs. `worst8` at the 90th percentile falls from 7.84 to 4.84, and 11 % fewer big rivers leave.
- **What did not:** the middle flank. R2 and `mean` are slightly higher than before.
- **After erosion the old prototype combs less than the new design.** The difference is on the bare flanks: 16 outlets a world
  before, 25 after. Where ridges stand on at least half the flank, the new design has 29 against 32, and its worst flanks are better (4.46
  against 5.17). The old rows also stood on the forearc, where no fold belt belongs, and gathered its water.
- An earlier table of this lane counted only flanks with ridges, and it hid this. `tables.py comb` prints both.

31337's western flank, under every idea: `results/tables_flanks.txt`.

**Held-out seeds.** They behave as the tuned ones. Before erosion 23 of 32 flanks miss CB-R2 (old prototype 8 of 10), and
after it 14 of 16 (3 of 6). The seaward flank of 71077345 is the worst case: 40 outlets after erosion, against 23 before.

**The same gap on cells twice as wide** (same folds; share of big rivers, by count, 3 200 km 12345 / 31337 / 4242 / *71077345* / *483920*):
before .57 / .57 / .63 / .68 / .76, new **.72 / .85 / .76 / .73 / .90**. At 1 600 km before .78 / .76 / .76 / .62, new .74 / .96
/ .87 / .75 (12345 / 31337 / 71077345 / 483920). Better on eight of nine worlds. Ruling KS (c) is still CB-8's to show.

## 4. What each idea did

Five tuning worlds, three draws each. "Taken out" compares the final design without the idea. Two draws of the same design differ by up to 0.34 in the
pooled `mean` and 20 rivers over the five worlds, so a smaller change is not a gain.

| Idea | Kept | What it did |
|---|---|---|
| Single whalebacks placed one by one, not rows (`objects`) | yes | Ended the wavy rows. No help to the comb alone (31337 west: 18-22 outlets) |
| Folds only in the fold belt, internal and retro zones (`zones`) | yes | **Ended the washboard**: RMS outside the belts 3-7 m → under 1 m on the tuning worlds. On 800 km seed 1 the forearc held 41 % of the belt's ground and 43 % of its squared fold relief. Cost: bare forearcs comb |
| Strike across the fall of `E`, not along the margin's distance contour (`strike`) | yes | Taken out, 31337's west goes back to 23-24 outlets from 12-15. The folds had met that front at about 45 degrees |
| Longest ridges placed first (`long`) | yes | **The largest gain**: taken out, outlets a world 23.8 → 29.1 and `mean` 2.03 → 2.46 on flanks with ridges |
| Whalebacks linked along strike by saddles (`link`) | yes | Helps when added (`mean` 2.59 → 2.31). Taken out of the final design, R2 4.78 against 3.57 and no change in `mean` |
| Thrust sheets of the basement in the core and arches, twice as far apart (`sheets`) | yes, weakly | Only 4242 gains: its two flanks send out 29-31 and 36 rivers without it, 19-25 and 30-33 with it, and the gain lasts after erosion. Pooled `mean` after erosion is worse, 1.66 → 1.96 |
| Folds that end together at cross-strike zones (`cross`, Wheeler 1980) | no | No gain on any comb number |
| Outer folds buried by sediment (`bury`) | no | R2 3.57 → 3.02 before erosion, nothing after it |
| Uneven heights (`vary`) | no | No gain; frames show no clear change |
| Wider spacing over salt (`weak`) | no | Inside the spread between draws |
| Uneven spacing (`spread`), links that do not pinch the ridge | no | Judged by eye on one and two worlds only; the contour look stays. Not measured |

**The constants are not finely tuned** (one draw, `results/tables_pooled.txt`): strike smoothed over 15, 40 or 80 km, link
chance 0.5-0.85 and sheets 1-3 times as far apart all stay inside the spread between draws. Strike over 150 km brings the comb
back on 31337's west (18 outlets, R2 9.03). Coherence stays 0.78-0.80 throughout: none of these constants touches the contour look.

Sheet spacing: the crystalline belts (Himalaya, Alps, Rockies) have a 75th percentile of 14-17 km, which bounds the factor 2.

## 5. Place the folds once

Placing one ridge at a time is chaotic. Placed again from a grid twice as coarse, only 17-19 % of the fold cells agree at 3 200 km. So the axes
must be placed once per world, on a grid of their own (3.125 km), and kept as lines in kilometres.

## 6. The erosion stand-in

`erode.py` is the engine's `orogen_dissect` with its defaults, in Python: no rock, no rainfall, one pass. It answers one
question: does the comb on bare ground survive the erosion the engine already has? **It does.** The surface without folds keeps 82 big
outlets a world after it. It also cuts straight, right-angled gullies between folds, which look artificial.

## 7. The frames

Each sheet has the Zagros and the Valley and Ridge on top, then x1 and x4: before, new, and new after the stand-in. Every world was
opened at both zooms; these eight are kept (`frames.py` draws the others again).

| Sheet | Judgement |
|---|---|
| `region1600_s12345.jpg` | **Best.** Long separate whalebacks that overlap at their ends, as in the Zagros. Still evenly spaced; after the stand-in, a ladder of right-angled cuts |
| `region3200_s31337_arc.jpg` | **Worst.** The arc's outer flank has no folds and turns into a comb of parallel valleys after erosion |
| `region3200_s31337_west.jpg` | The owner's comb. Half as many rivers, but the ridges near the front still run in close step and hook round the northern end. Still wrong |
| `region3200_s12345.jpg` | No comb, but the folds wrap the bulge like contour lines. Still wrong. The wall through its core is `belt::join_envelope`'s known fault |
| `region3200_s4242.jpg` | Reads as a trellis. Long ridges across the core still run in step |
| `region3200_s71077345.jpg` (held out) | The folds look right. The seaward coast has a row of parallel notches after erosion |
| `region3200_s483920.jpg` (held out) | Folds much better than before. The seaward flank combs after erosion |
| `region800_s1.jpg` | The washboard is gone. After the stand-in, straight parallel gullies on the arc's inner flank |

Of the sheets not kept: 1 600 km 31337, 71077345 and 483920 look right on their folds, but the flat ground of 71077345 drains in
straight parallel lines. At 800 km, seed 2 keeps its six low ridges, 3 and 4 look right until the stand-in cuts straight gullies
down their flanks, and 123456 still has close parallel ridges over its whole south.

## 8. What limits it, and what to try next

1. **Bare ground combs.** Water on a smooth tilted flank runs straight down it. Folds cannot help where none belong.
   **Next: give `E` itself highs and lows along strike**, spaced as cross-strike structures are (one each 57-71 km: Wheeler's 8-10 km zones
   over 14 % of the belt, my arithmetic), with a height read from real crest profiles. Judge it after the stand-in, on all flanks.
2. **First, read two real bare flanks with `flank.py`**, for example the Pacific side of Peru and the west side of the Sierra
   Nevada. I recall both as draining in parallel rivers; neither was measured. If they do, "no comb on any flank" and
   realism disagree there, and that is the owner's call.
3. **The contour look is in the shape, not the constants.** All folds take their direction from one smooth field, and our ridges are narrow:
   2.5-3.1 km at the median against 4.7-7.5 km on five of the six real belts. Next: fewer and wider ridges. Erosion
   brings coherence into the real range on every 3 200 km world, so the look may be better judged after CB-8.
4. **CB-R2 needs one reading that real belts pass** (section 2).

Considered and not built: a few large basement arches to gather each flank's rivers. Laramide arches stand about 200 km
apart (2017 AGU abstract, search summary), so a flank would hold one at most.

## 9. Reproduce

1. Dumps: `mrb_belts`'s `measure_multi_ridge_belts` (`--ignored --nocapture`), with `MRB_ARMS=c0+nf MRB_FRAME_SEEDS=0 MRB_FIELDS=<dumps>
   MRB_WORLDS=region3200 MRB_SEEDS=...`. The arm `nf` is not in the committed harness: add `"nf" => p.tect.belt_folds = false,` to
   `world_params`'s `match suffix`, and do not commit it.
2. Real windows: the study's `fetch.py` and `dem.window` (zoom 8), saved as `real_<name>.npy`.
3. `CB5_FIELDS=<dumps> CB5_OUT=<scratch>`, then `python folds.py <stem> none before new`, `erode.py` and `read.py` with the same
   arms, `same_gap.py <stem> new`, `frames.py <stem> <real dir> before new` (31337's two sheets: corners `150,820` and `406,218`, renamed).
4. `python tables.py pool|comb|flanks|worlds results/*.jsonl`. `fast.py` checks its numba loops against the committed Python ones.

Needs numpy, scipy, numba and Pillow. Scripts of `../causal-belts-cb5-o8-2026-12-15/`, `../causal-belts-cb5-stage3-2026-12-15/` and the
study are imported, not copied.

## 10. Sources

- Wheeler 1980, *AAPG Bulletin* 64:2166 (abstract): https://www.osti.gov/biblio/6796145-cross-strike-structural-discontinuities-possible-exploration-tool-natural-gas-appalachian-overthrust-belt
- Hovius 1996 (search summary): https://onlinelibrary.wiley.com/doi/10.1111/j.1365-2117.1996.tb00113.x
- Jobard and Lefer 1997, evenly spaced streamlines (abstract, search): DOI 10.1007/978-3-7091-6876-9_5
- Laramide arches (2017 AGU abstract, search summary): https://ui.adsabs.harvard.edu/abs/2017AGUFM.T54A..08T/abstract
- Fold constants: study section 11.10. Elevation in the sheets: Terrain Tiles on AWS (SRTM, GMTED2010, 3DEP courtesy of the U.S.
  Geological Survey; ETOPO1 courtesy of NOAA; EU-DEM produced using Copernicus data funded by the European Union; Austria DGM CC BY
  3.0 AT; Canada under the Open Government Licence - Canada), as the study credits them.

# CB-6's fold shapes, round 4: the Hovius reader fixed, the folded flanks judged under Ruling KX (2026-12-19)

The fourth Python round on CB-6's fold shapes (study section 11.10; Rulings KK, KS, KX). Ruling KX: a comb is drainage
denser than real flanks; CB-R2 is Hovius's reading with the limit 1.86; flanks without folds move to CB-8, so CB-6 is
judged on its folded flanks. This lane changed no Rust.

**Result: CB-6 passes on its folded flanks except one, and its coherence can only be judged after CB-8. The build
specification is written (study section 11.10, round 4). The Rust waits for the owner's answer to O10.**

1. **The reader had two faults, both fixed (section 1).** It took a flank's half-width from ground the flank does not
   reach: two mainland ridges 300-400 km away on 31337, which made the island arc's inner flank read 10-12 on every arm. It
   also counted outlets at a flank's lateral end, not at its front. Fixed, the real flanks stay under the limit: Himalaya
   0.54, Alps 0.74-0.85, Peru 1.67-1.71, Sierra Nevada 1.84-1.86, Chile 1.45-1.67.
2. **Folded flanks pass CB-R2 everywhere but one flank of one tuning world (sections 2 and 5).** On the held-out seeds
   none of 14 folded flanks is over 1.86, before or after the erosion stand-in. On the tuning worlds (four draws), 1-2
   of 46-48 are over, all on the same flank. That flank is half bare (share 0.59), its front is a bay coast that cuts the
   belt across the strike, and it has 3-5 outlets. The bare belt there reads 1.60 before and 3.28 after the stand-in, so
   the folds do not cause it. Whether it counts is O10.
3. **Coherence reaches the real span only after dissection (section 3).** On the stage-5 surface rounds 3 and 4 read
   0.68-0.90, against 0.18-0.60 on real belts. After the stand-in they read 0.32-0.60 on the tuning worlds. On held-out
   1 600 km 483920 it reads 0.66-0.72. The stand-in measures in cells, so at 1 600 km it cuts half as far in kilometres.
   Section 11.5 reads this bar on finished worlds, so it is CB-8's to meet.
4. **The contour look improves with two changes kept from round B (section 4).** The strike is turned by a smooth random
   angle (15 degrees on a 30 km lattice). A fold's axis turns toward the strike only over 40 km. The fan of folds that
   turned in step goes, and whalebacks run oblique and varied. The dashed seam on 31337 and the S-swirl on 71077345 both
   came from `lic`, which round 3 did not keep.

## 1. The reader (step 1)

`hk.py` is round 3's `hov.py` reader with two changes. Nothing else is changed: catchments must reach within 0.15
half-widths of the divide, outlets within 10 km merge, and a flank with fewer than 3 outlets has no reading.

**Fault 1: the half-width was taken on ground the flank does not reach.** `flank.geometry` gives each belt cell its
nearest margin piece. A flank's half-width is the 98th percentile of |`rel`| per 50 km station, over every belt cell
nearest the piece, connected or not. On 31337 at 3 200 km, two separate envelope ridges on the mainland lie 300-400 km
behind the island arc, and they are nearest margin piece 2. Flank `2+`, the arc's inner side, is 30-60 km from divide to
coast, but it took 368 km as its half-width. The inflated half-width also made 731 of 3 628 one-cell coastal outlets
(median 2.4 km2) count as reaching the divide. **The fix:** a flank is the ground of its piece that is connected
(8-neighbour) to that piece's divide. Ground that is not connected gets no half-width and is not read.

**Fault 2: outlets at a flank's lateral end were counted.** Drawn with `outl.py`, 15 of the 19 transverse outlets of
31337's west flank `0-` (round 3's design) sat in one cluster. It is where the divide meets the north-east coast: the
flank's end, not its front. Round 3 said Hovius "counts the small teeth" (42 catchments); most of those were this
cluster. **The fix:** an outlet counts only if it lies at least `AT_FRONT` = 0.5 of the half-width from the divide.
0.5 is a judgement, set below the real reader's own rule: there, outlets within 12 cells (18.75 km) of the hand-placed
front line lie at 0.80-0.94 of the half-width on the nine real windows (`hk.real_both`'s `station_front`).

`frames/reader_region3200_s31337.jpg` draws both faults on the bare arm. Top: flank `2+`, round 3's reader (731
transverse outlets of 3 628, on the mainland ridges and the arc's whole inner coast) against the fixed one (10 of 1 191).
Bottom: flank `0-` (153 against 12).

**Real flanks, three readings** (`results/real_fixed.jsonl`; outlets in brackets):

| Flank | Hovius, each outlet's own distance to the divide | Station half-width | Station half-width, front rule |
|---|---|---|---|
| Himalaya | 0.54 (3) | 0.54 (3) | 0.54 (3) |
| Alps, south | 0.78 (4) | 0.85 (4) | 0.74 (5) |
| Peru, Pacific | 1.71 (13) | 1.67 (14) | 1.67 (14) |
| Sierra Nevada, west | 1.86 (10) | 1.84 (10) | 1.84 (10) |
| Chile, central | 1.45 (11) | 1.67 (12) | 1.67 (12) |
| Zagros, Valley and Ridge, Bolivia, Rockies | 1-2 transverse outlets: no reading | the same | the same |

All stay at or under 1.86; the limit was not moved. Folded real belts drain along strike to one or two gaps, which is
why the Zagros and the Valley and Ridge have nothing to read. Hovius set the Nepal Himalaya aside for the same reason.

**Old reading against new** (`results/tables.md`, first table, every flank of every arm): 31337 3 200 km `2+` (folded,
1.0) 10.77 to 0.16 on round 3's design and 10.05 to 0.34 bare; `1-` (0.83) 4.60 to 0.61; 4242 `0-` (0.79) 1.81 to 1.01,
bare 3.93 to 2.60; 31337's west `0-` (0.80) 3.00 to no reading (2 outlets), bare 5.09 to 2.00.

**How the front rule moves it** (`results/at_front_sweep.txt`, `AT_FRONT` 0, 0.3, 0.5, 0.7): on 4242 round 3's design
reads 1.36, 1.32, 1.23, 0.62 (`0+`) and 1.94, 1.21, 1.01, 1.17 (`0-`); bare it reads 2.92-3.55 and 2.5-4.67. Folds pass
for any `AT_FRONT` from 0.3 to 0.7.

**What it cannot see.** The fixed reader barely sees the bare comb on 31337's west: 2.00 before the stand-in, 1.68 after.
That comb's teeth are short and do not reach the divide, so by Hovius's definition they are not transverse catchments.
The frames stay the check for short teeth.

## 2. Round 3's design re-judged (step 2)

Five tuning worlds (12345, 31337 at 3 200 and 1 600 km, 4242 at 3 200 km), two draws, before and after `erode.py`'s
stand-in (`results/k0_*.jsonl`). A folded flank has at least half its own ground in the zones that carry folds or
thrust sheets (`read.BUILT`); the rest are bare and CB-8's.

| Arm | Folded flanks over 1.86 / read | Hovius p50 / max | Bare flanks over | Coherence p50 (min-max) | Ridge width p50 km | Spacing p50 km | Length p50 / p90 km | Closed basins (CB-R4) max |
|---|---|---|---|---|---|---|---|---|
| round 3 (`new+wide`) | 0 / 21 | 0.61 / 1.69 | 6 / 14 | 0.83 (0.77-0.86) | 4.5 | 12.5 | 20.4 / 71.6 | 4 |
| the same, after the stand-in | 0 / 21 | 0.51 / 1.67 | 7 / 14 | 0.41 (0.32-0.57) | 3.75 | 11.3 | 12.1 / 41.6 | 6 |
| bare (`none`) | 6 / 13 | 1.60 / 5.94 | 4 / 8 | 0.29 (0.23-0.52) | 9.5 | 21.1 | 16.4 / 70.1 | 4 |
| bare, after the stand-in | 7 / 13 | 2.28 / 5.41 | 4 / 7 | 0.49 (0.48-0.73) | 3.9 | 9.4 | 12.9 / 42.1 | 9 |

On the same ground the bare belt has 6 of 13 folded-ground flanks over; the folds bring that to 0. Two more draws
(`results/kC_*.jsonl`) put round 3's design at 2 of 41 before and 2 of 44 after: both on 1 600 km 12345 `0+`
(section 5).

## 3. Coherence

Real belts read 0.18-0.60 by this code (round 2). Rounds 3 and 4 read 0.68-0.90 on the stage-5 surface (tuning and
held-out, every draw). Dissection brings it down: after the stand-in they read 0.32-0.60 on the tuning worlds (four
draws), and 0.29-0.72 on the held-out seeds. The only reading above 0.60 is 1 600 km 483920, at 0.66-0.69 (round 3) and 0.68-0.72
(round 4). The bare belt reads 0.59 there before the stand-in and 0.32 after. The stand-in is the engine's
`orogen_dissect`, which counts areas and lengths in cells and runs a fixed 24 steps. At 1 600 km a cell is half as
wide, so it cuts half as far in kilometres. Its own header says it must never be read as a bar's result.

Section 11.5 reads B1 on finished worlds, so coherence is CB-8's to meet, read through the CB-9 harness.

## 4. The contour look (step 3): causes and two rounds of changes

**The dashed seam on 31337** (`seam.py`, `frames/seam_region3200_s31337.png`) appears only with `lic`, which round 3
dropped; round 3's kept design has none. Along the seam, `lic`'s share field has a sharp line. There `rel` jumps
15.7 km per cell (window median 1.56), and the arc length `s` jumps 36.7 km per cell (window median 0): it is the
margin's medial axis, where the nearest margin point switches. `lic`'s amplitude ramp, from |`rel`| / half-width, jumps
there by about 20 times its usual gradient (0.075 against 0.004). The crease enters `E` x (1 + m) and then stage 3's
refill, so every fold that crosses it is notched. It is not the strike: the turn rate at the crease is the window's
(0.008 against 0.008). It is not a 50 km station edge either: the median distance to one is 10.8 km, against 12.5 by
chance. It is the same class of fault as round 3's `env` creases.

**The S-swirl in 71077345's core** (`swirl.py`, `frames/swirl_region3200_s71077345.jpg`) also comes from `lic`. Its lows
change the fall of `E`, and the strike is taken from that `E`. Around a point defect the strike turns by up to
90 degrees (p50 3.5, p90 33 in the x4 window at 444, 1221). Round 3's kept design does not swirl. No bar was read on
this held-out seed before the design was frozen.

**What is left of the look** is that every fold follows one smooth strike field. Round 3's whalebacks bend in step
round a bulge, like contour lines, and fan out at 31337's north end. The two rounds (stop rule: two after step 1):

| Round | Arm | Folded over, before / after | Coherence before / after | Length p90 before / after km | By eye (`frames/a_*`, `b_*`, `b2_*`) | Kept |
|---|---|---|---|---|---|---|
| A | axis stiffness 40 km + stop at 30 degrees of turn | 1 / 22, 3 / 23 | 0.83 / 0.41 | 65.3 / 53.2 | a little straighter; folds still fan at 31337's north end | no |
| A | the same + each fold's own turn 12 degrees (from 6) | 1 / 19, 1 / 21 | 0.82 / 0.41 | 58.7 / 45.5 | the same, more crossing | no |
| B | strike averaged over 120 km (from 40) | 2 / 20, 2 / 22 | 0.83 / 0.49 (0.39-0.69) | 70.4 / 50.3 | folds run straight across 12345's bulge and the belt edge cuts them obliquely | no |
| B | strike turned by smooth noise, 15 degrees | 1 / 22, 0 / 21 | 0.80 / 0.42 | 56.9 / 41.4 | the fan and the bulge's in-step bend are broken; folds vary but are a little wormy | - |
| B | the same, 25 degrees | 1 / 24, 0 / 24 | 0.74 / 0.43 | 58.3 / 42.5 | too wormy | no |
| B | **15 degrees + axis stiffness 40 km** | 1 / 25, 1 / 25 | 0.82 / 0.43 (0.39-0.60) | 57.5 / 49.3 | **straighter oblique whalebacks, the fan reduced, less wormy than 15 alone** | **yes** |

The last arm was added inside round B after the first B frames were seen, not as a third round. Every "over" in rounds
A and B is the same flank, 1 600 km 12345 `0+`. Round 4's design is round 3's plus the kept arm: `new+wide+wob=15+stiff=40`.

**Four draws, tuning worlds** (`results/k0_*`, `kB2_*`, `kC_*`):

| Design | Folded over before / after | Hovius p50 / max | Coherence before / after | Width p50 km | Spacing p50 km | Length p50 / p90 km | CB-R4 max |
|---|---|---|---|---|---|---|---|
| round 3 | 2 / 41, 2 / 44 | 0.61 / 3.74 | 0.83 / 0.41 (0.32-0.57) | 4.5 | 12.5 | 19.2 / 69.6 | 5 |
| round 4 | 1 / 46, 2 / 48 | 0.71 / 2.51 | 0.82 / 0.43 (0.35-0.60) | 4.55 | 12.5 | 18.9 / 58.3 | 5 |

Real: width 2.9-7.5 km, spacing 10.9-14.1 km (round 3), ridge bodies median 20.2 km and p90 61 km (the Zagros, study
section 11.10). Round 4's 90th percentile comes down from 69.6 to 58.3 km, near the Zagros's 61.

**Per world, first draws, round 3 to round 4** (before the stand-in unless named; `tab.py worlds`):

| | 1 600 km 12345 | 1 600 km 31337 | 3 200 km 12345 | 3 200 km 31337 | 3 200 km 4242 |
|---|---|---|---|---|---|
| Coherence | 0.82 to 0.79 | 0.77 to 0.74 | 0.85 to 0.82 | 0.83 to 0.85 | 0.86 to 0.82 |
| Coherence after the stand-in | 0.57 to 0.60 | 0.36 to 0.45 | 0.33 to 0.39 | 0.40 to 0.39 | 0.38 to 0.39 |
| Ridge width p50 / p90 km | 5.5/10 to 5.5/14 | 5.4/13 to 5.5/15 | 4.4/13 to 5.1/15 | 3.0/5 to 3.6/6 | 4.4/11 to 4.3/9 |
| Spacing p50 km | 10.9 to 12.5 | 15.6 to 16.4 | 12.5 to 12.5 | 7.8 to 9.4 | 12.5 to 12.5 |
| Length p50 / p90 km | 22/72 to 18/56 | 21/50 to 22/53 | 20/81 to 24/76 | 16/47 to 16/57 | 20/81 to 18/69 |
| Height p50 m | 659 to 616 | 351 to 322 | 562 to 600 | 402 to 446 | 469 to 448 |
| CB-R4 | 1 to 1 | 0 to 0 | 1 to 1 | 4 to 4 | 3 to 3 |

**CB-F1, CB-F2, CB-C2(b)** (`f2.py`; crest cells within 35 degrees of the strike before any wobble, closed crest loops,
fold cells where `E` is 0, cells over 0.8 `E`): round 3 1.000 on every world. Round 4 0.991 (1 600 km 12345),
0.999 (1 600 km 31337), 0.994 (3 200 km 12345), 0.992 (3 200 km 31337), 0.991 (4242). 0 rings, 0 cells on lowland and
0 cells over 0.8 `E` everywhere. The wobble is clipped at 2 standard deviations (30 degrees), so it stays inside 35.

**RMS outside the belts** compares with stage 3 before its own fill. The bare arm reads 0-14.3 m (14.3 on 3 200 km
483920, 8.0 on 1 600 km 71077345), and that is stage 3's fill. The folds add 0-1.8 m to it.

## 5. The held-out seeds and the one flank over

Run once with the design frozen: 71077345 and 483920 at 3 200 and 1 600 km, two draws (`results/kH_*.jsonl`).

| Design | Folded over before / after | Hovius p50 / max | Coherence before / after | Width p50 km | Spacing p50 km | Length p50 / p90 km | CB-R4 max |
|---|---|---|---|---|---|---|---|
| round 3 | 0 / 12, 0 / 11 | 0.46 / 1.30 | 0.86 / 0.53 (0.29-0.69) | 4.8 | 14.1 | 25.4 / 82.7 | 4 |
| round 4 | 0 / 14, 0 / 14 | 0.64 / 1.55 | 0.86 / 0.50 (0.37-0.72) | 4.55 | 14.1 | 20.6 / 73.1 | 4 |
| bare | 2 / 7, 2 / 7 | 0.92 / 4.14 | 0.51 / 0.67 | 13.5 | 21.9 | 26.1 / 154 | 4 |

**1 600 km 12345 `0+`**, the only folded flank over 1.86 anywhere, and on both designs. Over four draws:

| Design | Before | After the stand-in |
|---|---|---|
| round 3 | 1.55-3.74, over in 2 of 4 | 0.60-2.51, over in 2 of 4 |
| round 4 | 1.52-2.51, over in 1 of 4 | 1.72-2.68, over in 2 of 3 read |
| bare | 1.60 | 3.28 |

Its folded share is 0.59, so the flank is almost half bare. It has 3-5 transverse outlets, at a 54-57 km half-width
(`why.py`): each catchment is wholly on fold ground and 35-64 % under folds. The flank's front is a bay coast that cuts
the belt across the strike (`frames/worst_region1600_s12345.jpg`). There the synclines run straight down to the sea,
one every fold spacing. On a real coast that cuts a fold belt across its strike, the synclines are drowned the same way
(a ria coast; textbook geomorphology, not measured here). Hovius's ratio comes from linear belts whose fronts run along
the strike. The bare belt fails here too (3.28 after the stand-in), so the folds do not cause it. Whether CB-R2
applies to a front that runs across the strike is O10 (study section 11.9). A miss stops CB-6 (Ruling KS (e)), so it
is the owner's.

## 6. The frames (opened and looked at)

Columns left to right; each sheet has x1 and x4 rows, with and without rivers (`sheet2.py`, the committed renderer).

| Sheet | Columns | Judgement |
|---|---|---|
| `best_region3200_s4242.jpg` (best: 0 over, the most folds) | bare, round 3, round 4, round 4 after the stand-in | Bare: a smooth band with radial drainage and flooded flats. Round 3: short varied whalebacks along the belt, trellis drainage. Round 4: the same, more oblique and less parallel. After the stand-in the synclines incise and the folds read as ridges |
| `worst_region1600_s12345.jpg` (worst: the flank over) | bare, round 3 draw 2, round 4 draw 1, the same after the stand-in | The folds fan toward the belt's north end in both designs, less in round 4. Their synclines run to the bay coast across the strike; that flank is section 5's. After the stand-in, the stand-in's own D8 lines cross-hatch the north-west corner |
| `b2_31337.jpg` (31337 west) and `b2_12345.jpg` | round 3, 15 degrees, 15 degrees + stiffness | 31337: round 3's folds wrap the arc's north end in step; round 4's run oblique, the fan reduced. 12345: round 3's ridges bend in step round the bulge; round 4's break it into oblique sets |
| `heldout_region3200_s71077345.jpg` (held out) | bare, round 3, round 4, round 4 after the stand-in | No swirl in either design. Round 4's whalebacks are varied and en echelon. After the stand-in the seaward flank keeps short parallel coastal streams, which are bare ground and CB-8's |
| `a_*.jpg`, `b_*.jpg` | rounds A and B | as section 4's table |
| `reader_region3200_s31337.jpg` | the two readers | section 1 |

A dark north-south crease along 12345's divide shows in every arm, bare included. It is probably `E`'s crest, and it is
not this lane's.

## 7. Verdict and next

**CB-6 passes on folded flanks, with one exception, and its coherence is CB-8's.** On folded flanks:

- **CB-R2 by Hovius:** 0 of 14 over on the held-out seeds, 1-2 of 46-48 on the tuning worlds, all on one flank (O10).
- **CB-R4, CB-F1, CB-F2, CB-C2(b):** pass.
- **Coherence:** in the span after the stand-in on 8 of 9 worlds; the 9th reads 0.66-0.72, where the stand-in cuts half
  as far.
- **Frames:** round 4's design is accepted by eye.

The build specification is study section 11.10, round 4.

Next, in order:

1. **O10 to the owner** (study section 11.9): does CB-R2 apply to a flank whose front is a coast across the strike?
   Recommended: no; it is a ria coast, and Hovius's belts have fronts along strike. If yes, CB-6 needs another round
   (for example folds that plunge out at such a coast, which section 11.7's CB-6 row already names).
2. **Then CB-6's Rust** from the specification, on Opus xhigh, after the arc-core lane lands in `belt.rs`.
3. **CB-8 in Python first** (Ruling KX (c)): whether a network-growth erosion gathers the bare flanks into Hovius's
   spacing, and brings coherence into the span at every scale. It needs stream power with hillslope diffusion over many
   steps, lengths in km, and a router that does not cut D8 lines.

## 8. Reproduce

1. The stage-3 fields as round 3 (`../causal-belts-cb6-flanks-2026-12-19/README.md` section 7, step 1), and its
   `results/bare_lines.json` copied into the real-window folder.
2. With `CB5_FIELDS` and `CB5_OUT` set: `python hk.py <real dir>` (the real flanks); `python k6.py <stem> none new+wide
   new+wide_1` (step 2); `new+wide+stiff=40+rot=30 new+wide+stiff=40+rot=30+turn=12` (round A);
   `new+wide+wob=15 new+wide+wob=25 new+wide+trend=120 new+wide+wob=15+stiff=40` with `_1` draws (round B);
   `new+wide+wob=15+stiff=40_2 _3 new+wide_2 _3` (two more draws); then `none new+wide new+wide_1
   new+wide+wob=15+stiff=40 new+wide+wob=15+stiff=40_1` on the held-out stems. Stems are `region<km>_s<seed>_c0+nf`.
3. `python tab.py flanks|pool|worlds <jsonl>...` and `python tab.py folded <arm> <jsonl>...` (all of them in
   `results/tables.md`); `python sens.py <stem> <arm>...`; `python f2.py <stem> <arm>...`; `python why.py <stem> <arm>
   <flank>`; `python outl.py <stem> <arm> <flank> <y0,y1,x0,x1> [old]`; `python seam.py`; `python swirl.py <stem>`;
   `python sheet2.py <name> <stem> <y,x> <arm>...`.

Python 3.11 with numpy, scipy, numba and Pillow (`py -3.11`). The scripts of rounds 2 and 3 are imported as committed.

## 9. Sources

- Hovius 1996, *Regular spacing of drainage outlets from linear mountain belts*, Basin Research 8:29-44 (search summaries,
  as round 3: half-width from the mountain front to the main divide over the mean outlet spacing; the Nepal Himalaya an
  exception). The limit 1.86 is Ruling KX's, the top of the real readings by this code.
- Ridge body lengths, spacing and amplitude: study section 11.10. Real widths, spacing and heights: round 3's README.
- Elevation in the real windows: Terrain Tiles on AWS, credited as in the study.

# CB-8's erosion made independent of the cell size, column 4 re-read with it, in Python (2026-12-20)

Ruling LA (e) and (f) (owner, 2026-12-20): **column 4 is the target** (stage 5 + thrust sheets on wide bare flanks + CB-8's
erosion). CB-8's erosion is made **independent of cell size first**, before anything else is tuned. **CB-R2's 1.86 binds
only on flanks with 6 or more transverse outlets**; flanks with 3-5 are judged by eye. Still open: judging 12345 `2+` (the
front on seas enclosed by land) by eye, and setting early uplift aside.

This folder covers five things:
1. the cell-size fix (Fable's advice item 1);
2. column 4 re-read with it on every flank, held-out seeds last, with `pre` re-tested after the fix;
3. the outlet spread on the real flanks;
4. 12345 `2+` framed with its enclosed seas;
5. the material for the thrust sheets' build specification, which is in the study's section 11.10.

Python only; no engine code changed. Nothing here is a ruling but what Ruling LA says.

## 1. Answer

**The cut depth is fixed; `1+` is not.** Drainage area found on a fixed 1.5625 km network grid (`net`), not on the map's
own cells, cuts as deep at half the cell size: a median ratio of 0.99-1.015 on four real worlds and 1.01-1.03 on the
synthetic flank. The candidate reads 0.50-0.58 on the same worlds.

| Bar (half the cell size against the map's own) | Candidate | `net=1.5625` (round 1) | `net=1.5625+smooth=1` (round 2) |
|---|---|---|---|
| Median cut ratio, 0.9-1.1 (synthetic flank, two noise lattices; four real worlds) | 0.52-0.56; 0.50-0.58 | **1.01-1.03; 0.99-1.015** | **0.98-1.07; 0.92-1.04** |
| Coherence agrees within 0.06 (the draw-to-draw 90th percentile) | 0.05-0.16 | **0.01-0.06** | 0.01-0.08 |
| CB-R2 agrees within 0.36 (the draw-to-draw 90th percentile), of the flanks read at both sizes | 12 of 13 | 10 of 12 | 9 of 12 |
| Binding CB-R2 verdicts (Ruling LA (f)) that change with the cell | 1 | 1 | 1 |

The candidate's network already agrees between cell sizes about as well as two draws do. What depends on the cell is the
depth, and coherence with it.

**Column 4 with the fix, 1 600 km 71077345 `1+`:**

| Surface | Committed column 4 | `net` | `net+smooth` | `net+smooth`, `pre` 0.25 | `net+smooth`, `pre` 0.75 |
|---|---|---|---|---|---|
| draw 0 | 2.41 (6) | 2.32 (6) | 2.05 (5) | 2.05 (5) | 2.40 (6) |
| draw 1 | 2.26 (6) | 2.20 (6) | 1.96 (5) | 1.94 (5) | 1.34 (7) |
| bare | 2.41 (6) | 2.32 (6) | 2.05 (5) | 2.05 (5) | 2.40 (6) |

- **`1+` is not fixed.** The fix lowers it from 2.26-2.41 to 1.96-2.32, still over 1.86 on every surface. With `smooth`
  it keeps 5 outlets, so under Ruling LA (f) it is judged by eye rather than failing the bar. That is one outlet, not a
  cure. Its kept outlets sit within 391-450 km of a 755 km flank under all three erosions (spread 0.07-0.08,
  `results/outlets_71077345.jsonl`): only the middle bay's catchments reach the divide.
- **`pre` no longer fixes it.** Before the fix, `pre` 0.75 read 0.89 on all three surfaces. After it, 0.75 reads 1.34 on
  one and 2.40 on two. It also takes two passing flanks over: 800 km 71077345 bare `0-` reads 1.93 (11), and 800 km 4242
  `0+` reads 2.25 (9). `pre` 0.25 fixes nothing and takes 800 km 4242 `0+` over (1.96 on 8). Early uplift stays not
  adopted, on its numbers: this is the re-test Ruling LA (i) asked for after the scale fix (section 5).
- **12345 `2+` reads over, 2.46 on 12 outlets, on every arm; Ruling LA (h) judges it by eye for now.** Its frame is
  `frames/seas_region3200_s12345_2plus.png`
  (section 7).
- **Coherence comes into span at 800 km.**
  - On the sheets: 31337 reads 0.74 under the candidate and 0.39 under `net+smooth`. Held out, 71077345 reads 0.43-0.49
    and 0.29-0.31; 483920 reads 0.70-0.71 and 0.37-0.41.
  - On the fold ground: 483920 reads 0.63-0.69 and 0.43-0.46.
  - The erosion now cuts as deep at 800 km as at 3 200 km: a median 223-279 m, against the candidate's 63-87 m.
- **B13a and B13b are 0 on every line.**
- **The cost: at 800 and 1 600 km the erosion draws the 3 200 km map's network** (section 8). No channel narrower than
  1.5625 km is placed. The frames show it at full resolution:
  - `net` draws steps at its blocks' edges;
  - `smooth` draws the coarse network's D8 trunks as straight trenches.
  Detail below 1.5625 km has to come from elsewhere: BR-6, `LOD_DETAIL_SCOPE.md`. This weighs against the zoom
  requirement and is the owner's call.

**Which of the two?** Both meet the depth bar. On the network neither separates clearly:
- CB-R2 moves by more than the draw-to-draw 90th percentile on 2 (`net`) and 3 (`smooth`) of 12 flanks, where two draws
  would give about 1.2; each flips one binding verdict, as the candidate does.
- `net` keeps coherence within 0.06; `smooth` misses by 0.02 on one world.

`smooth` was made to take `net`'s block steps out of the frames (section 8), and on column 4 it is the better:
- tuning worlds: `net` takes 800 km 12345 `0-` over (1.76 on 5 to 2.11 on 6); `smooth` takes nothing over;
- held out at 800 and 1 600 km: `net` fails five bare readings (`1+` on its three surfaces, 2.20-2.32 on 6, and 800 km
  71077345 `0-` at 1.87 on 9 on two); `smooth` fails none (four are over on 4-5 outlets, for the eye).

This round names **`net=1.5625+smooth=1`** as the cell-size-aware erosion, chosen on the tuning worlds and the frames before
`net` was read held out, and reports `net` beside it. The choice is the owner's.

**Real outlet spread** (section 6). The real flanks that read span 0.65-0.98 by our worlds' reader:
- Peru 0.98, the Sierra Nevada 0.85, Chile 0.81;
- the Himalaya 0.74 on 3 outlets;
- the southern Alps 0.65, or 0.39 on 4 outlets by the reader's own front line.

Ours pass at a median of 0.80 and fail at 0.07-0.18 (`../causal-belts-cb8-pre-2026-12-20/`). A floor of 0.2 would cost
no real reading.

## 2. Why the candidate depends on the cell: two causes

The synthetic flank is `cells.py`'s: 100 by 200 km at 40 m/km, with 30 m of value noise on a 3.125 km lattice (seed
20261220). It is drawn at 1.5625, 0.78125 and 0.390625 km, the fine surfaces bilinear from the coarse one, and each cut is
averaged back onto the coarse cells (`cellsize.py syn`, `results/syn.jsonl`).

1. **A strip one cell wide.** Where the flow has not gathered, a D8 cell drains a strip one cell wide, so its area is
   `A = c l`, with `l` the flow path. Halving the cell halves the area, and the cut (`K A^m S`, m 0.5) falls to about
   0.71.
   - On a plane (noise 0) the candidate cuts 0.72 and 0.70 as deep at each halving.
   - A floor on the area of a strip `lam` km wide (`A = max(A, lam l)`, `l` the longest flow path, `cb8._flowlen`) brings
     the plane to 1.005 and 0.972. This is the area per unit contour width of Dietrich et al. (1993), recalled.
2. **Channels one cell wide.** With noise the flow gathers. A channel's cut is spread over its cell, so the volume a
   river removes per km of its length grows with the cell.
   - On the noisy flank, `lam` alone reads 0.70 and 0.69.
   - Under the candidate, the cut's spread across the slope (`across_sd`) is 170 m at 1.5625 km, against 114 and 66 m on
     the finer cells. The coarse grid gathers its cut into fewer, wider channels.

**Why no physical constant fixes it.** Perron, Dietrich and Kirchner (2008) give the hillslope-channel length scale
`(D/K)^(1/(2m+1))`. For this erosion's `D/K` (0.5 / 2), that is 0.5 km (recalled; the form is theirs, the number ours).
Every map cell here is 0.39-1.56 km, at or above it. The grid, not the physics, sets where valleys stand, until cells are
well under 0.5 km.

A channel-initiation threshold in km² (Montgomery and Dietrich 1988, 1992; `ac=25`) leaves only creep below 25 km². The
cut collapses to about 10 m, and the ratio reads 0.78 and 0.86 at the median, 0.52 at the mean: the channels that do cut
are still one cell wide.

## 3. The fix: the network on a fixed km grid (`net`, `cb8.net_area`)

The area each cell erodes with is found on a grid of 1.5625 km cells: the 3 200 km map's own.
- The grid is anchored to the map's cell 0, so it nests at every scale.
- Each block is the mean height of its cells, and is free where most of its cells are.
- The blocks are routed and summed as the map itself is (`_route`, `_area`).
- Each fine cell takes its block's area. The cut is `K A^m S` with the fine cell's own slope.
- At 3 200 km the block is one cell, so `net` is the identity. That was checked on 3 200 km 12345, 31337 and 4242: every
  reading is equal.

`smooth=1` (round 2) interpolates `A^m` bilinearly between block centres. Blocks off the belt first take their nearest
free block's value. This takes the steps out of the cut.

| Erosion (synthetic flank) | Median ratio, 0.78 / 1.56 and 0.39 / 0.78 | Kept |
|---|---|---|
| candidate | 0.556, 0.517 | - |
| `lam` 1.5625, 3.125, 6.25 km | 0.69-0.81 | no |
| `lam`, D 0 | 0.80, 0.78 | no (creep is not the cause) |
| stream power (`sp`), D 0, with `lam` | 0.88, 0.91 | no (0.80, 0.74 with D 0.5) |
| `lam`, D 2 | 0.70, 0.83 | no |
| `lam` + threshold 25 km² (`ac`) | 0.78, 0.86 (a cut of about 10 m) | no |
| valley-floor maximum filter (`vf`) 1.5625 km, with and without `lam` | 0.94-1.25, uneven between the halvings | no |
| `net` with the block's area shared by the fine cells' `A^m` (`share`) | 1.09-1.25 | no (overshoots) |
| **`net` 1.5625** | **1.034, 1.024**; noise lattice 6.25 km: 1.008, 1.033; plane: 1.000, 1.018 | round 1 |
| **`net` + `smooth`** | **1.037, 1.052**; 6.25 km: 0.981, 1.072; plane: 1.000, 1.018 | round 2 |

Not tried: rescaling `K` by the cell. It would match the median on one surface and not on another, because the plane's
ratio (0.72) is not the noisy flank's (0.55).

**Mutants** (Python, one literal each, restored in `finally`, `cb8.py` byte-identical after):
- `net_area`'s block area `(k * c) ** 2` as `c ** 2`, so area is counted in the fine cells: the synthetic median ratio
  falls to 0.38 and 0.47. **Killed** by the depth bar.
- `smooth`'s interpolation `order=1` as `order=0`, which is `net` again: 1.034 and 1.024. **Survives** the depth bar,
  because `net` passes it too. `smooth` is judged by the frames (section 8), not by the depth.

## 4. The bar on real worlds (`cellsize.py twox`, `results/twox.jsonl`)

Each world's saved stage-5 surface is eroded on its own cells and on cells half as wide (upsampled bilinearly). The fine
cut is averaged back onto the native cells and taken off the native surface. Both surfaces are drained and read by the
native world's own readers (`read.world`, `hk.world_flanks`): one reader, one grid, two erosions.

| World (folds, draw 0 unless noted) | Erosion | Cut p50, m (own / half) | Median ratio | Coherence (own / half) | CB-R2 (own / half, outlets) |
|---|---|---|---|---|---|
| 3 200 km 12345 | candidate | 417 / 242 | 0.581 | 0.38 / 0.54 | `2+` 2.47 (12) / 2.64 (11); `2-` 0.82 / 0.81 |
| | `net` | 417 / 418 | **1.003** | 0.38 / 0.44 | `2+` 2.47 (12) / 2.56 (11); `2-` 0.82 (4) / 1.19 (5) |
| | `net+smooth` | 417 / 392 | 0.940 | 0.38 / 0.46 | `2+` 2.47 (12) / 2.68 (13); `2-` 0.82 / 1.18 |
| 3 200 km 31337 | candidate | 231 / 130 | 0.563 | 0.43 / 0.58 | `0+` 2.15 (6) / 2.18 (6) |
| | `net` | 231 / 228 | **0.988** | 0.43 / 0.45 | `0+` 2.15 (6) / 1.61 (5) |
| | `net+smooth` | 231 / 213 | 0.922 | 0.43 / 0.45 | `0+` 2.15 (6) / 1.60 (5) |
| 1 600 km 71077345 | candidate | 135 / 68 | 0.503 | 0.28 / 0.33 | `1+` 2.41 (6) / 1.37 (7) |
| | `net` | 237 / 239 | **1.008** | 0.24 / 0.25 | `1+` 2.43 (6) / 2.50 (6) |
| | `net+smooth` | 223 / 231 | 1.039 | 0.29 / 0.28 | `1+` 2.17 (5) / 1.19 (6) |
| 1 600 km 483920, draw 1 | candidate | 126 / 67 | 0.527 | 0.63 / 0.74 | `0+` 1.15 (5) / 1.17 (5) |
| | `net` | 210 / 213 | **1.015** | 0.44 / 0.43 | `0+` 1.23 (5) / 1.52 (6) |
| | `net+smooth` | 200 / 207 | 1.032 | 0.41 / 0.43 | `0+` 1.23 (5) / 3.63 (5) |

The other flanks are in `results/tables.md`. **The tolerance was set from draws, not from these readings,** though after
the first world was read:
- coherence: the 90th percentile of the change between two draws of one world and arm, 0.06 (n = 42);
- CB-R2: the same for the ratio, 0.36 (n = 114; the median change is 0.11, and outlets change by 1 at the median).

Taken from the earlier rounds' held-out files. At that percentile, two draws would differ by more on about 1.2 of 12
flanks:
- the candidate: 71077345 `1+` (2.41 on 6 to 1.37 on 7, a binding verdict that flips);
- `net`: 31337 `0+` (2.15 on 6 to 1.61 on 5, flips) and 12345 `2-` (0.82 to 1.19, both under);
- `smooth`: 31337 `0+` (flips), 71077345 `1+` (2.17 on 5 to 1.19) and 483920 `0+` (1.23 to 3.63 on 5); and 12345's
  coherence by 0.02.

## 5. Column 4 re-read (`col4.py`, `results/col4_tuning.jsonl`, `results/col4_heldout.jsonl`, `results/tables.md`)

Column 4 is round 4's stage-5 surface + the sheets `sh=110+in=0.5+long=1`, **numbered tip to tip** (`col4.tip_to_tip`), +
CB-8's candidate with this round's constants. CB-R2 is read under Ruling LA (f): **a fail is over 1.86 on 6 or more
outlets**; over on 3-5 is marked for the eye. `pre` was re-tested with `net+smooth`, the arm chosen on the tuning worlds,
not with `net` alone.

**Tip to tip barely moves the committed readings.** With the candidate, this folder reproduces the committed column 4
(`../causal-belts-cb6-sheets-2026-12-20/results/main.jsonl`) on every tuning flank but 3 200 km 31337 `0+`: 1.61 on 5
outlets, not 1.17 on 4, still under. Held out, five readings move by 0.01-0.03 and 3 200 km 71077345 `0-` gains a reading
(0.18 on 3); no verdict changes.

**Tuning worlds** (800, 1 600 and 3 200 km: 12345, 31337, 4242; the folds surface; draw 0):

| Arm | Bare: fail / by eye / read | Folded: fail / by eye / read | Coherence in span (fold ground; sheets) | Binding change against the candidate |
|---|---|---|---|---|
| candidate | 1 / 0 / 6 | 0 / 1 / 17 | 8 / 8; 4 / 5 | - |
| `net` | 1 / 0 / 6 | 1 / 0 / 15 | 8 / 8; 5 / 5 | 800 km 12345 `0-` 1.76 (5) to 2.11 (6) |
| `net+smooth` | 1 / 0 / 6 | 0 / 0 / 15 | 8 / 8; 5 / 5 | none |
| `net+smooth`, `pre` 0.25 | 1 / 0 / 6 | 1 / 0 / 15 | 8 / 8; 5 / 5 | 800 km 4242 `0+` 1.02 (9) to 1.96 (8) |
| `net+smooth`, `pre` 0.75 | 1 / 0 / 8 | 1 / 0 / 15 | 8 / 8; 5 / 5 | 800 km 4242 `0+` 1.02 (9) to 2.25 (9) |

- The bare failure is 12345 `2+` on every arm (2.46-2.72 on 12-14 outlets).
- The candidate's folded flank by eye is 1 600 km 12345 `0+`, 2.36 on 4 outlets: Ruling KZ's front across the strike.
- At 3 200 km `net` and `smooth` are the identity, so the 3 200 km `pre` rows are the plain `pre` arms.

**Held out** (71077345 and 483920 at 800 and 1 600 km, three surfaces each):

| Arm | Bare: fail / by eye / read | Folded: fail / by eye / read | Coherence in span (fold ground; sheets) |
|---|---|---|---|
| candidate | 3 / 1 / 12 | 0 / 0 / 13 | 9 / 12; 9 / 12 |
| `net` | 5 / 1 / 12 | 0 / 0 / 13 | 11 / 12; 12 / 12 |
| `net+smooth` | 0 / 4 / 12 | 0 / 0 / 13 | 11 / 12; 12 / 12 |
| `net+smooth`, `pre` 0.25 | 0 / 4 / 13 | 0 / 0 / 13 | 11 / 12; 12 / 12 |
| `net+smooth`, `pre` 0.75 | 3 / 1 / 15 | 0 / 0 / 13 | 11 / 12; 12 / 12 |

- **At 3 200 km every arm is the candidate** (the identity): bare 0 of 9 fail; folded 1 of 13, 71077345 `2-` at 2.02 on 8
  outlets. That reading is on the `none` surface, the belt without folds, which is a control. Both fold surfaces read `2-`
  at 0.56 and 0.92 on 3 outlets.
- **The candidate's three bare failures are `1+`.** `net`'s five are `1+` (2.20-2.32 on 6) and 800 km 71077345 `0-` at
  1.87 on 9 on two surfaces (1.64-1.65 under the candidate).
- **By eye under `net+smooth`:** `1+` on its three surfaces (1.96-2.05 on 5 outlets) and 483920 `0+` draw 1 (3.13 on 4).
  The latter clusters on its narrow stretch (the sheets round, section 4).
- **`net+smooth` coherence out of span:** 1 600 km 71077345 bare, 0.64 on the fold ground (0.59 under the candidate).

**The sheets' forelimb** (`+fl=0.35`, the specification's shape) changes no binding verdict anywhere it was read: every
tuning world, and the held-out seeds at all three scales, with the candidate at 3 200 km and with `net` and `net+smooth`
at 800 and 1 600 km. The largest moves are 1 600 km 71077345 `0-` under `net+smooth` (0.35 to 0.86 on 4-5 outlets, and
bare 0.42 to 1.54), still under.

## 6. Outlet spread on the real flanks (`spread.py`, `results/real_spread.jsonl`)

`spread` is `pre.py`'s: the kept outlets' span along the divide, over the flank's own length on its outer half. It is
read by `hk.real_both` unchanged; `spread.py` asserts its ratio and count equal `real_both`'s.

| Real flank | CB-R2 (outlets), our worlds' reader (`station_front`) | Spread | By the window's own front line (`own`) |
|---|---|---|---|
| Peru, Pacific | 1.67 (14) | 0.98 | 1.71 (13), 0.98 |
| Sierra Nevada, west | 1.84 (10) | 0.85 | 1.86 (10), 0.85 |
| Chile, central | 1.67 (12) | 0.81 | 1.45 (11), 0.81 |
| Himalaya | 0.54 (3) | 0.74 | the same |
| Alps, south | 0.74 (5) | 0.65 | 0.78 (4), **0.39** |
| Zagros | no reading (2) | 0.59 | no reading (1) |
| Bolivia | no reading (2) | 0.41 | the same |
| Valley and Ridge, Rockies | no reading (1 each) | - | the same |

The synthetic flanks beside them (`../causal-belts-cb8-pre-2026-12-20/`): passing median 0.80, failing 0.07-0.18.

Under Ruling LA (f), only Peru, the Sierra Nevada and Chile bind (6 or more outlets); the Himalaya and the Alps would be
judged by eye. A real window is cropped, so its flank is only as long as the window holds.

## 7. 12345 `2+` and its enclosed seas (`seas.py`, `frames/seas_region3200_s12345_2plus.png`)

Two panels, opened:
- left: stage 5 + CB-8's candidate (16 transverse outlets: 5 to the open sea, 11 to seas enclosed by land; CB-R2 2.47 on
  12 kept);
- right: column 4 (14: 5 and 9; 2.46 on 12).

In the drawing:
- open sea is dark blue;
- enclosed sea is teal with a light rim;
- outlets are magenta to the open sea and orange to an enclosed one;
- other front outlets are red rings;
- the flank is yellow, its divide white.

**What the frame shows.** The flank's front is not one coast:
- a large enclosed sea fills its south-west;
- a chain of small enclosed seas (lakes on a sea-level plain) sits in its middle;
- the open sea reaches it at the west and east ends and in one bay in the middle of its front.

The orange outlets sit on the shores of the middle chain and of the big south-western sea; the 5 magenta ones are at the two
ends and in the bay. The sheets take two of the enclosed-sea outlets away and do not change the picture.

Ruling LA (h), given after this frame: 12345 `2+` is judged by eye, temporarily, until the lake and basin work shows
whether the comb or the enclosed seas are unrealistic. It is not a Ruling KZ exemption.

## 8. Frames, opened and looked at

- **`frames/zoom_region800_s31337.png`**: an 800 km sheet ground, full resolution, two pixels a cell. Left to right: the
  candidate, `net`, `net+smooth`.
  - The candidate draws fine D8 channels one cell (0.39 km) wide, shallow.
  - `net` cuts as deep as 3 200 km does, along valleys about 1.5 km wide, with visible steps on the 4-cell blocks' edges.
  - `net+smooth` has no steps. It shows the coarse network's straight D8 trunks as trenches: a north-south line, and a
    beaded diagonal at the lower right.
  - Both erosions draw the 3 200 km network. At 800 km that is coarser than the cells. Image quality at full resolution
    is not better than the candidate's: the zoom requirement needs its own detail pass.
- **`frames/seas_region3200_s12345_2plus.png`**: section 7.
- **`frames/outlets_region1600_s71077345_1plus.png`**: `1+` under column 4 with the candidate, `net` and `net+smooth`.
  - The three look alike.
  - The catchments that reach the divide are all on the middle bay and its north-west corner.
  - The long north peninsula and the south half drain by short streams that stop short of the divide (red rings).
  - In the south the rivers run along strike.
  - The fix deepens and widens the bay's catchments and adds none on the two long coasts. That is why `1+`'s spread stays
    0.07-0.08.

## 9. What this means (for the owner; not a ruling)

1. **The scale fix works for depth and coherence and costs detail.** At 800 and 1 600 km, erosion detail below 1.5625 km
   has to come from another pass. CB-8's specification should say which, or accept it.
2. **`1+` is still CB-8's.** Its ratio falls but stays over 1.86. With `smooth` it drops below 6 outlets and is judged by
   eye. `pre` no longer fixes it after the scale fix.
3. **12345 `2+` is unchanged** (2.46 on 12 outlets). Ruling LA (h) judges it by eye for now. With that, `net+smooth`
   fails no design surface; the 3 200 km `none` control's 71077345 `2-` (2.02 on 8) fails on every arm.
4. **`pre`, re-tested after the fix (with `net+smooth`):** 0.25 fixes nothing and takes one 800 km flank over; 0.75
   fixes `1+` on one surface of three and takes two flanks over. Nothing supports adopting it.
5. **`net` or `net+smooth`:** both fix the depth; `smooth` reads better on column 4 and draws no block steps. Each draws the
   coarse network into the fine map in its own way.

## 10. Reproduce

`py -3.11` (numba), with `CB5_FIELDS` (the fields dumps, as earlier rounds) and `CB5_OUT` (a scratch folder holding round
4's `f6_*` surfaces and their candidate erosions; every file this folder writes is named `+<arm>`, so an earlier round's
surface is never overwritten). The real windows are the mountain-belt study's.

```
python cellsize.py syn grow+K=2+D=0.5+keep=1 grow+K=2+D=0.5+keep=1+lam=1.5625 grow+K=2+D=0.5+keep=1+net=1.5625 ...
CELLS_LATTICE=4 python cellsize.py syn ...        # the 6.25 km noise lattice
CELLS_NOISE=0 python cellsize.py syn ...          # a plane
python cellsize.py twox region3200_s12345_c0+nf new+wide+wob=15+stiff=40 grow+K=2+D=0.5+keep=1 grow+K=2+D=0.5+keep=1+net=1.5625
python col4.py run region800_s12345_c0+nf new+wide+wob=15+stiff=40 sh=110+in=0.5+long=1 "sh=110+in=0.5+long=1@net=1.5625" \
    "sh=110+in=0.5+long=1@net=1.5625+smooth=1" "sh=110+in=0.5+long=1@net=1.5625+smooth=1+pre=0.25" ...
python col4.py tab results/col4_tuning.jsonl     # and results/col4_heldout.jsonl
python col4.py outlets region1600_s71077345_c0+nf new+wide+wob=15+stiff=40 "+sh=110+in=0.5+long=1@grow+K=2+D=0.5+keep=1" ...
python spread.py real <real dir>
python seas.py seas_region3200_s12345_2plus region3200_s12345_c0+nf 2+ "new+wide+wob=15+stiff=40@grow+K=2+D=0.5+keep=1" \
    "new+wide+wob=15+stiff=40+sh=110+in=0.5+long=1@grow+K=2+D=0.5+keep=1"
python col4.py zoom zoom_region800_s31337 region800_s31337_c0+nf 300,760,260 <three saved surfaces>
```

One process per world and surface; two processes never write the same `+<arm>` file. Seeds are the worlds'. Every random
draw is hashed or seeded (synthetic flank: 20261220).

## Sources

- Montgomery, D. R. and Dietrich, W. E. (1988). Where do channels begin? *Nature* 336, 232-234. Recalled, not read here.
- Montgomery, D. R. and Dietrich, W. E. (1992). Channel initiation and the problem of landscape scale. *Science* 255,
  826-830. Recalled.
- Dietrich, W. E., Wilson, C. J., Montgomery, D. R. and McKean, J. (1993). Analysis of erosion thresholds, channel
  networks, and landscape morphology using a digital terrain model. *Journal of Geology* 101, 259-278. Recalled: the area
  per unit contour width.
- Perron, J. T., Dietrich, W. E. and Kirchner, J. W. (2008). Controls on the spacing of first-order valleys. *JGR Earth
  Surface* 113 (doi 10.1029/2007JF000977; the citation was checked through a search result, the content recalled).
  Perron, Kirchner and Dietrich (2009), *Nature* 460 (doi 10.1038/nature08174), give the same balance as a Péclet number,
  read through a search summary.
- Hovius, N. (1996). Regular spacing of drainage outlets from linear mountain belts. *Basin Research* 8, 29-44.
- Suppe, J. (1983). Geometry and kinematics of fault-bend folding. *American Journal of Science* 283, 684-721. Recalled
  (the forelimb).

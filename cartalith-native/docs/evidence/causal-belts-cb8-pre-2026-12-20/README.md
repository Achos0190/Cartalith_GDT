# Early uplift (`pre`) on column 4, and asymmetric thrust sheets, in Python (2026-12-20)

Ruling LA (c) (owner, 2026-12-20): test "part of the uplift stands from the start" (`pre`) on every flank before adopting
it. The owner leans to **column 4** of the thrust-sheet frames: stage 5 + the sheets (`sh=110+in=0.5+long=1`) + CB-8's
candidate erosion (`grow+K=2+D=0.5+keep=1`); Fable agreed on realism. This folder runs `pre` on column 4 across every flank,
and two of Fable's realism points: a steep front limb on the sheets, and the straight ruled river strokes on the flats.
Python only; no engine code changed. Nothing here is a ruling.

## 1. Answer

**No `pre` value fixes 1 600 km 71077345 `1+` without regressing a flank that passes. No build specification is
written: column 4 with `pre` does not pass everywhere but the owner's two open points (section 6).**

| | column 4 (`pre` 0) | `pre` 0.25 (the sweep's choice, section 2) | `pre` 0.5 | `pre` 0.75 |
|---|---|---|---|---|
| 1 600 km 71077345 `1+` (draw 0 / draw 1 / bare) | 2.41 / 2.26 / 2.41 | 2.19 / 1.93 / 2.19 | 2.05 / 1.95 / 2.05 | **0.89 / 0.89 / 0.89** |
| 3 200 km 12345 `2+` (enclosed-sea front) | 2.46 (12) | 2.72 (13) | 2.62 (13) | 2.55 (14) |
| 1 600 km 483920 `0+`, held out, draw 1 | 2.99 (4) | 2.25 (5) | 2.25 (5) | 2.25 (5) |
| passing flanks taken over 1.86 | - | none | 3 200 km 31337 `0+` 1.17 to 2.18 (4); 800 km 12345 `1-` 1.82 to 1.99 (4) | 800 km 12345 `0-` 1.76 to 1.93 (6) and `1-` 1.82 to 1.99 (4) |

(Transverse outlets in brackets; over 1.86 is CB-R2's limit, Ruling KX.)

- **`pre` 0.75 fixes `1+` on all three surfaces** (0.89 on 5 outlets, as the sheets round's `off@pre=0.75` read without
  the sheets), but takes two folded flanks of 800 km 12345 over the bar. Both were already near it in column 4.
- **`pre` 0.25**, the value the sweep chose on the tuning worlds before the held-out seeds were read, regresses nothing,
  and leaves `1+` over (1.93-2.19).
- **12345 `2+` reads worse at every `pre`** (2.55-2.72 against 2.46). 10-12 of its 15-17 transverse outlets still drain
  into seas enclosed by land (`fronts.py`; CB-8's candidate: 11 of 16).
- **483920 `0+` draw 1 falls from 2.99 on 4 outlets to 2.25 on 5 at every `pre`**, still over.
- **B13a and B13b are 0 on every line.** Coherence on the fold ground is in span on every tuning surface at every `pre`
  and on 15-16 of 18 held-out surfaces (column 4: 15).

**Fable's realism points:**
- **A steep front limb** (each sheet's forelimb 0.35 of its width, as the engine's `belt::FORELIMB_SHARE` shapes BR-3's
  folds) changes no CB-R2 verdict at `pre` 0.25 (section 7). It does not bring 800 km sheet coherence into span: 0.75 to
  0.77 on 31337.
- **800 km sheet coherence follows the erosion's depth.** One ablation on 800 km 31337 (`pre` 0.25): `K t` 4 instead of 2
  cuts a median 210 m instead of 72 m, and the sheets' coherence reads 0.42 instead of 0.75. CB-R2 does not move. That is
  the grid dependence CB-8 already has (section 8).
- **The straight ruled river strokes are mostly the frames' router, not valleys in the surface.** At 3 200 and 1 600 km,
  64-88 % of the ruled stroke cells after the erosion have no valley across them, and 69-90 % lie off the belt. On 3 200 km
  12345, 82 % sit on ground the frame's own fill raised. Where a ruled stroke lies on the eroded belt, it is mostly in a
  channel the erosion's D8 cut, so it is in the surface (section 9).

## 2. What was run

**The target.** Column 4: round 4's stage-5 surface with the thrust sheets of `causal-belts-cb6-sheets-2026-12-20/`
(`sh=110+in=0.5+long=1`), eroded by CB-8's candidate and drained before it is read (`cb8.drain`). `pre=<share>`
(`cb8.py`, added by the sheets round) lets that share of the rise stand from the start. The arm is
`sheets.py run <stem> <surface> "sh=110+in=0.5+long=1@pre=<share>"`.

**Worlds and surfaces.** The sheets round's main design:
- tuning: 3 200 km 12345, 31337 and 4242; 1 600 km 12345 and 31337; 800 km 12345, 31337 and 4242; round 4's folds, draw 0;
- held out, read last: 71077345 and 483920 at 800, 1 600 and 3 200 km, on round 4's folds draws 0 and 1 and the bare
  surface (`none`). 71077345 is not fully held out: two of the sheets round's four failing flanks are on it.

Every flank of every line is read, bare and folded, by `hk.world_flanks` (CB-R2) and `read.world` (coherence).

**The sweep, one value for every flank.** `pre` 0.25, 0.5 and 0.75. The rule was written before the held-out lines were
read: among the three values, fewest tuning flanks over 1.86 (Ruling KZ's 1 600 km 12345 `0+` left out, as before),
then fewest tuning flanks that pass in column 4 and fail after, then the smaller `pre`. The held-out lines were run on all
three values, and the chosen value's reading is the held-out verdict.

**Rounds.** Round 1, the sweep. Round 2, the asymmetric sheets at the chosen `pre`, and at `pre` 0, on every line.
Then one diagnostic ablation (`K`, section 8). No round changed CB-R2's reader or its limit.

**Reproduction.** `pre` 0 re-run on 1 600 km 31337 reproduces the sheets round's line exactly (every flank, coherence,
`stuck`). Inputs are the sheets round's saved surfaces, hard-linked or copied into a scratch of this lane's own.

## 3. Tuning worlds (`results/tuning.jsonl`, `results/tables.md`)

| `pre` | bare flanks over / read | folded over / read | passing flanks taken over | readings lost |
|---|---|---|---|---|
| 0 (column 4) | 1 / 6 | 1 / 17 (Ruling KZ's) | - | - |
| **0.25** | 1 / 6 | 0 / 16 | **none** | 1 600 km 12345 `2-` (1.76 on 3 outlets in column 4) |
| 0.5 | 2 / 6 | 1 / 16 | 3 200 km 31337 `0+` 1.17 to 2.18 (4); 800 km 12345 `1-` 1.82 to 1.99 (4) | two |
| 0.75 | 1 / 8 | 2 / 16 | 800 km 12345 `0-` 1.76 to 1.93 (6) and `1-` 1.82 to 1.99 (4) | one |

The one bare flank over at every value is 3 200 km 12345 `2+`. Every `pre` value brings Ruling KZ's flank under the bar
(2.36 to 0.56-0.71). **The rule chooses 0.25.**

The response is not smooth. The owner's comb flank (3 200 km 31337 `0+`) reads 1.17, 1.19, 2.18 and 1.57 on 3-4 outlets
across the four values. One outlet more or less moves a flank read on 3-5 outlets by a third or more.

**Coherence** (fold ground, B1's real span 0.18-0.60) is in span on all 8 tuning surfaces at every value. On the sheet
ground it is in span on 4 of 5 at every value. 800 km 31337 reads 0.75, 0.75, 0.67 and 0.53 over the four values, so
only `pre` 0.75 brings it in.

**`stuck`** (the belt's share that drained into pits before the drain) rises with `pre`. On 3 200 km 31337 it goes from
0.37 in column 4 to 0.42, 0.59 and 0.61. Every reading is on the drained surface.

## 4. Held out (`results/heldout.jsonl`)

| `pre` | bare over / read | folded over / read | fixed | coherence in span: fold ground; sheet ground |
|---|---|---|---|---|
| 0 (column 4) | 4 / 20 | 1 / 26 | - | 15 / 18; 15 / 18 |
| **0.25** | 4 / 23 | 1 / 26 | - | 15 / 18; 15 / 18 |
| 0.5 | 4 / 24 | 1 / 27 | - | 16 / 18; 15 / 18 |
| 0.75 | 1 / 24 | 1 / 28 | 1 600 km 71077345 `1+` on all three surfaces (to 0.89) | 15 / 18; 16 / 18 |

**At the chosen `pre` 0.25 the four bare flanks over are:**
- 1 600 km 71077345 `1+` on three surfaces: 2.19, 1.93, 2.19 (5 outlets);
- 1 600 km 483920 `0+` draw 1: 2.25 (5).

At `pre` 0.75 only 483920's is left. No held-out flank that passes in column 4 fails at any `pre`.

**The folded flank over** at every value is 3 200 km 71077345 `2-` on the bare surface. That surface is a control with no
folds, and the sheets round already read it over (2.02). It reads 2.56, 2.85 and 4.15 with `pre`. On both fold draws the
same flank reads 0.56-1.02.

**Other flanks the sheets round named:**
- 800 km 71077345 `0-` stays under: 1.62-1.81, against 1.64 in column 4.
- 3 200 km 71077345 `1+` falls from 1.54 (3 outlets) to 0.72 (5) at 0.75.

**Coherence over 0.60 on the fold ground:**
- 800 km 483920: draw 0 at every value (0.67-0.69); draw 1 at 0 and 0.25 (0.63, 0.62), in span at 0.5 and 0.75 (0.59, 0.52).
- 1 600 km 483920 draw 1 in column 4 only (0.63).
- The bare 1 600 km 71077345 at 0.25 and over (0.61-0.65), and the bare 3 200 km 483920 at 0.75 (0.64).

On the sheet ground, 800 km 483920 reads 0.68-0.70 at 0.25 and 0.57-0.65 at 0.75.

## 5. Where the flanks' water goes, and the three flanks by eye

- **1 600 km 71077345 `1+`** (`frames/outlets_region1600_s71077345_1plus_pre.png`: column 4, `pre` 0.25 and `pre` 0.75;
  front red, transverse catchments in colour, their outlets magenta). In column 4 and at 0.25 the transverse catchments
  sit by the inner bay. At 0.75 one more reaches the divide from the north end of the flank, so the outlets spread along
  the front again. The sheets round's `why1.py` reading without sheets: crest outlets at 82-741 km of a 755 km flank,
  against 391-448 km in column 4.
- **3 200 km 12345 `2+`**: enclosed-sea outlets 10 of 15, 10 of 16 and 12 of 17 at 0.25, 0.5 and 0.75
  (`results/fronts_12345.jsonl`). `pre` moves its catchments, not its fronts.
- **1 600 km 483920 `0+` draw 1**: 5 outlets at every `pre` against 4. The spread of each flank's outlets along its front
  is in `results/outlets.jsonl` (section 6).

## 6. The owner's open points: the numbers each needs

These are not decided here (Ruling LA (c) leaves them to the owner).

**(a) Exempting 3 200 km 12345 `2+`** (a front mostly on seas enclosed by land), as Ruling KZ exempted a front across the
strike. With it exempt:
- the tuning worlds pass in column 4 and at `pre` 0.25;
- at 0.5 and 0.75 they still fail on the regressions of section 3;
- held out still fails 1 600 km 71077345 `1+` at 0, 0.25 and 0.5, and 483920 `0+` draw 1 at every `pre`;
- so does the bare-surface control's 3 200 km 71077345 `2-` at every `pre` (section 4).

Its numbers: 2.46-2.72 on 12-14 outlets, 10-12 of 15-17 transverse outlets into enclosed seas, at every `pre`. It is not
a front across the strike, so Ruling KZ's wording does not cover it as written.

**(b) A minimum outlet count before a flank is read** (`results/tables.md`, `pre.py minout`). Every line of the sweep
(26 lines, tuning and held out), Ruling KZ's flank left out:

| `pre` | N = 3 (today): read, over | N = 4 | N = 5 | N = 6 | N = 7 |
|---|---|---|---|---|---|
| 0 (column 4) | 68, 6 | 55, 6 | 43, 5 (483920 `0+` d1 drops) | 35, 5 | 27, 2 (71077345 `1+` drops) |
| 0.25 | 70, 6 | 57, 6 | 47, 6 | 37, 2 (71077345 `1+` and 483920 drop) | 29, 2 |
| 0.5 | 72, 8 | 63, 8 | 51, 6 | 40, 2 | 32, 2 |
| 0.75 | 75, 5 | 66, 5 | 57, 4 | 42, 3 | 33, 2 |

The two left at N = 7 are 12345 `2+` (12-14 outlets) and the bare-surface control's 3 200 km 71077345 `2-` (8-16).
Rows are counted once per line and arm. The re-run of column 4 that checked reproduction is not counted twice.

**What a minimum costs, on the real side and on ours:**
- On the real side, by the same reader (`station_front_n` in round 4's
  `../causal-belts-cb6-folded-2026-12-19/results/real_fixed.jsonl`): the Himalaya reads on 3 outlets and the southern
  Alps on 5. Peru, the Sierra Nevada and central Chile read on 10-14. The Zagros, the Valley and Ridge, Bolivia and the
  Canadian Rockies have 1-2 and no reading.
- So N = 4 drops the Himalaya's reading, and N = 6 drops the Alps' too.
- On ours, N = 6 drops half the readings.
- 483920 `0+` draw 1 drops at N = 5 in column 4 (4 outlets), but only at N = 6 with any `pre` (5 outlets).

**Spread.** `results/outlets.jsonl` gives, for every flank read on every line, the kept outlets' places along the divide,
the flank's length at its front, and their span over that length (`spread`). Each line's ratio and count match CB-R2's
(asserted). Section 6.1 has the spread of the failing flanks against the passing ones.

### 6.1 Spread of the outlets

This is not one of the owner's two points. It is a third reading, given because the failing flanks share it: their
outlets bunch. Columns: `pre.py spreadtab results/outlets.jsonl`, in `results/tables.md`.

| flank | outlets along the divide, km (front length) | spread |
|---|---|---|
| 1 600 km 71077345 `1+`, column 4, three surfaces | 391-448 (755) | 0.08 |
| the same, `pre` 0.25 and 0.5 | 391-447 (755) | 0.07 |
| 1 600 km 483920 `0+` draw 1, column 4 | 888-997 (1 348) | 0.08 |
| the same, any `pre` | 888-1 136 (1 348) | 0.18 |
| 3 200 km 12345 `2+`, every `pre` | 37-533 (536) | 0.93 |
| 3 200 km 71077345 `2-`, bare-surface control | 0-350 (942) | 0.37 |

**The passing flanks spread wider.** At `pre` 0.25 the median spread is 0.80 (p5 0.11, p25 0.56). In column 4 the median
is 0.79 (p5 0.27, p25 0.52).

**A spread floor of 0.2** removes 71077345 `1+` and 483920 `0+` at `pre` 0 and 0.25, leaving 12345 `2+` and the control.
It also removes passing flanks: in column 4 one flank on two surfaces (3 200 km 71077345 `1+`, 1.54 on 3 outlets, 0.10) and five at 0.25. No
real flank's spread was measured here, so it is not known what such a floor would cost on the real side.

## 7. Asymmetric sheets (round 2, `results/asym.jsonl`)

**What.** `sheets.py`'s `+fl=<share>` draws each sheet's cos² lens across its axis over `2 fl` of the half-width on the
front side and `2 (1 - fl)` on the back. The front side is down the envelope, smoothed over 10 km (`front_dir`). The crest
stays on the axis, the width is unchanged and the height is unchanged.

**The share, `fl` 0.35.** This is the engine's `belt::FORELIMB_SHARE`, a labelled judgement already shaping BR-3's
folds. The sources:
- Suppe (1983): a fault-bend fold's backlimb dips at the ramp angle and its forelimb is steeper. For a 30° ramp the fold's
  half-interlimb angle at the front is 60° (a lecture summary read through a search). That makes the forelimb about 60°,
  so `fl` = tan 30° / (tan 30° + tan 60°) = 0.25 for a bed with the same rise on both limbs (derived here).
- Boyer and Elliott (1982): imbricate sheets climb ramps toward the foreland (recalled; no constant is taken from it).
- A landscape's limbs are eroded, so 0.35 is used, the engine's value. 0.25 is the bed geometry's bound.

**Switch-off identity** (`pre.py ident`, `results/ident.jsonl`). At `fl` 0.5, `_draw_asym` equals `folds._draw` within
1.7e-13 m on 800 km and 3 200 km 31337. Without `fl`, `folds._draw` itself runs, unchanged. At `fl` 0.35 the slope falling
toward the front over the slope rising toward it, on the sheet ground, is 1.63 at 800 km and 1.36 at 3 200 km, against
0.96-0.98 symmetric. At 3 200 km many sheets are only a few cells wide.

**Readings** (all 26 lines, against the symmetric sheets at the same `pre`):
- **At `pre` 0.25, no verdict changes.** Eight flank readings move. The largest are 3 200 km 483920 `0+` (0.36-0.45 to
  0.55, on draw 0 and the bare surface) and 800 km 483920 `0+` draw 1 (0.49 on 3 outlets to 0.69 on 4). 12345 `2+` reads
  2.68 against 2.72, and 483920 `0+` draw 1 reads 2.26 against 2.25.
- **At `pre` 0 (column 4 with asymmetric sheets)**, 12345 `2+` worsens, 2.46 to 3.24 (11 outlets), and the bare control
  3 200 km 71077345 `0-` loses its reading (3 to 2 outlets). No other verdict changes.
- **Coherence on the 800 km sheets does not come into span:**
  - 31337: 0.75 to 0.77 at `pre` 0.25;
  - 483920: 0.68-0.70, unchanged;
  - 71077345: 0.42-0.48 to 0.44-0.47.
  Coherence reads how parallel the ridges run, and a steeper limb does not change their direction.
- **In the frames** (column 6) the inner strike ridges read a little sharper on their front side. Nothing else differs from
  column 5 by eye.

So the asymmetry is a realism choice the reader does not see. It costs nothing at `pre` 0.25 and worsens 12345 `2+`
without `pre`.

## 8. Coherence at 800 km is the erosion's depth (one ablation, `results/k800.jsonl`)

On 800 km 31337 (`pre` 0.25, symmetric sheets), the candidate run with `K t` 2, 4 and 8:

| `K t` | cut p10 / p50 / p90 m | p95 height kept | coherence on the sheets | on the fold ground | CB-R2 `0+`, `1-` |
|---|---|---|---|---|---|
| 2 (the candidate) | 17 / 72 / 302 | 0.89 | 0.75 | 0.47 | 0.73 (6), 0.10 (3) |
| 4 | 62 / 210 / 620 | 0.76 | **0.42** | 0.45 | 0.73 (6), 0.10 (3) |
| 8 | 225 / 524 / 1 173 | 0.53 | 0.29 | 0.48 | 0.63 (5), 0.11 (3) |

At `pre` 0.25 the candidate at `K t` 2 cuts a median 287-456 m at 3 200 km, 136-282 m at 1 600 km and 72-184 m at
800 km (the tuning lines' `cut`). CB-8's `cells.py` already showed the cause: at half the cell size every erosion tried cuts 0.55-0.75 as deep.
`K t` 4 at 800 km cuts about as deep as `K t` 2 does at 3 200 km, and the sheets' coherence comes into span. This is one
world and one ablation, not a design. A cell-size-aware coefficient, or a router that ends the grid dependence, is CB-8's
open item. It is not the sheets' shape: the asymmetric sheets read 0.77 at `K t` 2.

## 9. The straight ruled river strokes (`results/strokes.jsonl`)

`pre.py strokes` takes the frames' own rivers on each frame's x4 window: `panel`'s graded fill (0.02 m/km, no noise),
then D8, 60 km² and up. A river cell is **ruled** where it and its next 7 receivers step the same way (12.5 km at
3 200 km). Each ruled cell is then sorted three ways:
- by cause: the frame's fill raised it, or not;
- across the flow: a **channel** where both neighbours across the step stand 0.5 m or more above it, otherwise a **plane**;
- by place: on the belt (`E` over 10 m) or off it.

| Window | stage 5: ruled share of river cells; ruled cells on planes | column 4: same | column 4 + `pre` 0.25 | of the ruled cells on the belt, share on a plane, column 4 |
|---|---|---|---|---|
| 3 200 km 31337 west | 0.19; 0.81 | 0.13; 0.67 | 0.14; 0.64 | 0.00 |
| 3 200 km 12345 worst | 0.12; 0.77 (0.78 raised by the frame's fill) | 0.11; 0.74 (0.82) | 0.11; 0.74 | 0.00 |
| 1 600 km 483920, draw 1 | 0.37; 0.89 | 0.21; 0.88 | 0.21; 0.86 | 0.04 |
| 800 km 31337 | 0.27; 0.97 | 0.06; 0.36 | 0.06; 0.38 | 0.36 |

**So the strokes are mostly the router's, drawn over ground with no valley.**
- At 3 200 and 1 600 km, after the erosion, the ruled cells are 69-90 % off the belt: the lowland of stage 3 and the
  filled basins, which nothing here erodes.
- There D8 rules a straight line across a plane, and on 12345 across basins the frame itself fills at one grade with no
  noise. The surface holds the plane, not the line.
- On the eroded belt the ruled strokes left sit in channels, so they are in the surface: the candidate cuts along its own
  D8 receivers. At 800 km, where it cuts least, a third of them are still on planes.
- Neither `pre` nor the asymmetric sheets move any of this (all six columns in `results/strokes.jsonl`).

A frame that drew rivers by a spreading router, or the engine's own rivers, would not rule them. That is a renderer
question for the study's frames, not a terrain one.

## 10. Frames, opened and looked at

Each sheet has one column per arm:
1. round 4's stage 5;
2. CB-8's candidate;
3. stage 5 with the sheets;
4. column 4;
5. column 4 with `pre` 0.25;
6. the asymmetric sheets with `pre` 0.25.

Rows: x1, x1 with rivers, an x4 window, x4 with rivers.

| Sheet | Seen |
|---|---|
| `frames/cb8p_31337_west.jpg` (3 200 km 31337 west, corner 150,820) | Columns 4 to 6 look alike: strike ridges with trellis drainage on the outer flank, a thinner south-east comb. In columns 5 and 6 the north-east coastal slope above the bay carries a band of short straight parallel gullies, fainter in column 4. In column 6 the inner strike ridges read a little sharper on one side |
| `frames/cb8p_12345_worst.jpg` (3 200 km 12345, corner 984,580) | Columns 4 to 6 alike: the belt dissected into many short valleys falling to the inland seas. The lowland to the north carries short ruled strokes in every column |
| `frames/cb8p_heldout_region1600_s483920_draw1.jpg` (held out, corner 759,114) | A filled strip along the belt's edge carries long straight diagonal and vertical ruled strokes in every column (section 9). In columns 5 and 6 the belt to the east shows more strike ridges and dendritic valleys than in column 4 |
| `frames/cb8p_region800_s31337.jpg` (800 km 31337, corner 248,728, the window holding 96 % of its sheet cells) | The sheets stand as broad smooth ridges parallel to the coast with dendritic valleys between them: the contour look coherence reads. Columns 4 to 6 alike; column 6's ridges are a little steeper on the seaward side. A radial gully fan at the coast is the same in every column |
| `frames/outlets_region1600_s71077345_1plus_pre.png` | Section 5 |

## 11. What this means (for the owner; not a ruling)

1. **`pre` has no value that does both.** 0.75 fixes the inherited drainage of 71077345 `1+`, but takes 800 km 12345's
   two folded flanks over the bar. They sit near it already (1.76 and 1.82 in column 4). 0.25 is clean and fixes nothing
   held out. The flanks that decide it read on 4-6 outlets, where one outlet moves a ratio by a third.
2. **The owner's two open points do not close the rest.**
   - Exempting 12345 `2+` leaves 71077345 `1+` at `pre` up to 0.5 and 483920 `0+` draw 1 at every `pre`.
   - A minimum of 6 outlets removes both, and also the real Himalaya's and Alps' readings and half of ours.
3. **800 km's high coherence on the sheets is CB-8's grid dependence**, not the sheets' shape. A deeper cut at 800 km
   brings it into span with no CB-R2 change on that world.
4. Next, if the owner wants another round:
   - `pre` 0.75 with a cell-size-aware `K` at 800 km, to see whether 800 km 12345's two flanks come back under;
   - the CB-8 router question (`cells.py`), which the same ablation points at.

## 12. Reproduce

Python 3.11 with numpy, scipy, numba and Pillow.
- Set `CB5_FIELDS` (the stage-3 dumps) and `CB5_OUT` (the surfaces).
- Copy in round 4's `f6_*`, the `d3_*` files, CB-8's `@grow+K=2+D=0.5+keep=1` surfaces and the sheets round's `+sh=...`
  surfaces.

```
cd ../causal-belts-cb6-sheets-2026-12-20
py -3.11 sheets.py run region3200_s31337_c0+nf new+wide+wob=15+stiff=40 "sh=110+in=0.5+long=1@pre=0.25" "sh=110+in=0.5+long=1@pre=0.5" "sh=110+in=0.5+long=1@pre=0.75" > t.jsonl
py -3.11 sheets.py run region3200_s31337_c0+nf new+wide+wob=15+stiff=40 "sh=110+in=0.5+long=1+fl=0.35@pre=0.25" "sh=110+in=0.5+long=1+fl=0.35" > a.jsonl
py -3.11 sheets.py run region800_s31337_c0+nf new+wide+wob=15+stiff=40 "sh=110+in=0.5+long=1@pre=0.25+K=4" "sh=110+in=0.5+long=1@pre=0.25+K=8" > k.jsonl
py -3.11 fronts.py region3200_s12345_c0+nf "new+wide+wob=15+stiff=40+sh=110+in=0.5+long=1@grow+K=2+D=0.5+keep=1+pre=0.25" 2+
cd ../causal-belts-cb8-pre-2026-12-20
py -3.11 pre.py tab results/tuning.jsonl                 # likewise heldout.jsonl, asym.jsonl
py -3.11 pre.py minout results/tuning.jsonl results/heldout.jsonl
py -3.11 pre.py outlets region1600_s483920_c0+nf new+wide+wob=15+stiff=40_1 "+sh=110+in=0.5+long=1@grow+K=2+D=0.5+keep=1" ...
py -3.11 pre.py ident region800_s31337_c0+nf
py -3.11 pre.py strokes region3200_s31337_c0+nf 150,477,820,1332 <arm>...
py -3.11 pre.py sheet cb8p_31337_west region3200_s31337_c0+nf 150,820 <arm>...
```

Every arm of one world and surface ran in one process, so no two processes wrote the same `+<arm>.npz`. The lines in
`results/` were concatenated from one file per process.

## Sources

- Suppe, J. (1983). Geometry and kinematics of fault-bend folding. *American Journal of Science* 283, 684-721. The 30°
  ramp and 60° half-interlimb angle: a lecture page and a formula sheet read through a search summary, not the paper.
- Boyer, S. E. and Elliott, D. (1982). Thrust systems. *AAPG Bulletin* 66, 1196-1230. Recalled; no constant is taken
  from it.
- Castelltort, S. and Simpson, G. (2006). River spacing and drainage network growth in widening mountain ranges. *Basin
  Research* 18, 267-276.
- Hovius, N. (1996). Regular spacing of drainage outlets from linear mountain belts. *Basin Research* 8, 29-44.

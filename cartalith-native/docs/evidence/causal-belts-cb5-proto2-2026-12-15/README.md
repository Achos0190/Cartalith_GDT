# CB-5's second Python prototype: the revised stages 4 and 5 on the engine's own `S3` (2026-12-15)

`MOUNTAIN_BELT_REALISM_STUDY.md` section 11.8, "The next prototype run", run against section 11's revised stages 4
and 5 (commit `6efafe60`). The first run is `../causal-belts-cb5-proto-2026-12-15/`. **No app or engine code
changed.** The only Rust change is in the `mrb_belts` test harness: it now dumps `S3`, so stage 3's surface is the
engine's own and is no longer stood in for.

**Verdict: no-go, on all three 3 200 km seeds and both 1 600 km seeds, on every go criterion.** Section 11.8 says that
when the run fails like this, **CB-5's Rust does not start**: the sheets and O7 go to the owner. **O7 alone would not
pass the gate.** The first failure is stage 3's own surface. Before any trunk or fold is added, the engine's
`S3 = L + E` holds 148, 194 and 292 closed basins over 25 km^2 touching the belt at 3 200 km. CB-R4 allows 30. The
levelled ground `L` alone holds 61, 133 and 275 of them. Section 6 has the detail.

**Correction (2026-12-15, `../causal-belts-cb5-stage3-2026-12-15/README.md` section 3).** Two faults below, found by
the run that followed. The dumped `S3` was not `L + E`: it carried BR-3's folds, which `tect.belt_folds` still adds under
the switch. Without them `S3` holds 45, 93 and 93 closed basins, not 148, 194 and 292. And `stag_whalebacks` makes each
row one whaleback shorter than the last, so far rows stop inside the belt: the low basin counts of the `stag` arms (1 on
seed 4242) are not the structure's. The no-go stands.

Contents: 1 what was run; 2 the harness dump; 3 the prototype; 4 the numbers; 5 frames, opened and judged; 6 verdict
and causes; 7 limits; 8 reproduce.

## 1. What was run

- Worlds: `origin/main` `6efafe60` plus the harness dump (section 2), arm `c0` (`tect.belt_causal` on, CB-4). Region
  3 200 km seeds 12345, 31337 and 4242; region 1 600 km seeds 12345 and 31337; the planet (40 075 km) seed 12345.
  These are the seeds the brief names. The run used a release binary in a fresh worktree `C:/cw/cb5q` with its own
  target and a scratch `APPDATA`, `LOCALAPPDATA` and `CARTALITH_CONFIG_PATH`. All of them are removed now.
- Script: `cb5_proto2.py`, one world per call. It imports the first run's `cb5_proto.py` for the margins, outlets,
  Dijkstra search, whalebacks, flood and hillshade. `cb5b_table.py` makes `results/table.txt`. A world takes 1-4
  minutes.
- The harness's margin lines are in `results/harness_margins.txt`, and the new `lines.json` dumps are in
  `results/lines/`.

## 2. The harness dump (`crates/cartalith-godot/tests/mrb_belts.rs`, test code only)

Beside `.env.f32`, under `MRB_FIELDS`, the harness now also writes:

- **`<stem>.ground.f32`**: `BeltEnvelope::ground` (`L`), in metres above the sea, using the sidecar's `sea` and `mpu`
  (the conversion `.height.f32` is read with).
- **`<stem>.s3.f32`**: stage 3's surface exactly as the engine joins it. It is `belt::join_envelope` over the same
  `raw0`, `under`, `ground` and `env_m`, with `belt_zone_map`'s zones and the share `1 - continentality`, in the same
  metres. Section 11.8 proposed only `ground`, so that Python could add `E` to it. But the join floors the coast and
  adds `E` in the field's units, so the harness writes the joined field instead. The two differ from `L + E` by a
  median of 0.1-2.0 m over the belt, which the `s3_minus_L_plus_E_median_abs_m` column in the table records.
- **`<stem>.lines.json`**: each `MarginLine` (pair, upper plate, `v_cm`, `L_s`, summit, crest, mean crest, cells),
  plus `env_sea` (the sea `L` was levelled against), the sidecar's `sea` and `mpu`, and `front`. **Section 11.8
  item 5 says this file carries "points in planet km, strike". It does not: `cartalith_terrain::belt::MarginLine`
  has neither field.** The prototype therefore still cuts the margins from `.btype.u8` cells, as the first run did.

Existing outputs and arms are unchanged. `cargo test -p cartalith-godot --test mrb_belts` reported 59 passed, 0 failed
and 3 ignored on the final tree.

## 3. The prototype: what changed from the first run

- **Surface.** `S3` is the engine's own (`.s3.f32`). The first run's low-passed CB-4 world and its `B`/`R` split are
  gone.
- **Course.** The guide is a least-cost path on `S3`: cost per km `1 + 1.5 n`, with `n` the 25 km wander noise, plus
  0.05 km for each metre climbed on `S3`, inside the first run's catchment. It is resampled at half a cell and
  Gaussian-smoothed over 5 km, with both ends pinned. It is then offset sideways by curvature noise: two sines of
  11 and 29 km wavelength (each jittered by up to 15 %), 1.2 km in amplitude, tapered over 5 km at each end. The
  result is rasterised at a quarter cell and ends at its first toe or sea cell. All of these are labelled
  judgements.
- **Floor.** The first run's concave graded profile, clipped to lie at most `cap x A` below `S3`, where `A` is the
  local fold amplitude `min(110 m/km x lambda, 0.8 E)` and `cap` is 1/8 (`c8`), 1/4 (`c4`) or 1/2 (`c2`). It is then
  held non-increasing toward the outlet, with a strict fall of 0.01 m per course cell. `unc` is the uncapped
  comparator. **There are no valley sides and no tilt.** The surface is `S3` with each course cell pinned to its
  floor.
  - **Run history:** the numbers below are from pass 3. Pass 2 had no strict fall. Its held stretches were D8 flats,
    and delivery (CB-R3a) read 0.00-0.46 on the capped arms against 0.07-0.69 now. Pass 1 lacked the `stag_c2_fh`
    arm. CB-R3 rose with delivery (`stag_c2_fh` from 0.17, 0.27 and 0.00 to 0.37, 0.59 and 0.41). CB-R3b, the basins,
    CB-R5, CB-R6 and the RMS are the same in all three passes to within 0.01, 1 basin or 1 m.
- **Width rule.** A trunk is dropped where its corridor is under two cells wide. The corridor is twice the course's
  median wavelength, because the corridor weight reaches one wavelength each side.
- **Structure arms** (whalebacks times one minus the corridor weight; the weight is 1 on the course and falls by a
  cosine to 0 at one wavelength):
  - `rand` is the first run's random relays.
  - `stag` builds each margin's trains in across-strike order. The first train is a seeded lognormal row. Each next
    train puts its gaps at the middle of the previous train's whalebacks, jittered by up to 10 % of their length,
    with widths 15-40 % of that length and at most its length less two noses (a nose is 20 % of the length). Every
    gap is then covered in both neighbouring trains, and the gap phases of neighbouring trains differ by about half
    a whaleback.
  - `stag_fall` is `stag` with each catchment raised by its along-strike distance from its trunk times the
    culmination term's mean slope, `0.35 E / 150 km` per km.
  - `rand0` and `stag0` are the same structures with no trunks. `s3` is `S3` alone.
- **Diagnostics, not the design.** These arms use `S3` with every depression filled (priority flood with a 0.01 m
  rise per step): `s3f`; `rand_c2_f`, `stag_c2_f` and `stag_fall_c2_f`; and `stag_c2_fh`, which is `stag_c2_f` plus
  the first run's corridor hold (corridor cells held 1 m per cell above their nearest course floor). They ask whether
  the design would pass on a drainable stage 3, and whether delivery needs the valley sides that the revision
  removed.
- **Measures.** All capture measures use a **plain D8** of each stage-5 surface: steepest descent with no fill, and
  a pit ends a path.
  - CB-R3: the outlet cell carries at least half its catchment.
  - CB-R3a: the outlet carries at least 0.95 of the most flow on its course.
  - CB-R3b: the median share of a catchment whose water first meets its own course.
  - "Any course": the median share whose water meets any course.
  - CB-R4: closed basins over 25 km^2 touching the belt, from a priority-flood fill as `br4_basins.py` does it.
  - CB-R5: on the polylines. Sinuosity, and straight runs, meaning stretches within one cell of their chord for
    over 20 km.
  - CB-R6: course cells whose floor lies deeper below `S3` than the cap, plus 0.5 m.
  - The RMS move of land where `E` is 0.
  - The monotone share: syncline-floor cells (belt cells inside a catchment, outside the corridor, in the flat half
    of the wavelength), grouped by margin, train and catchment and binned by arc length. A cell counts when its
    bin's mean height never rises from the trunk's arc position out to that bin.

## 4. The numbers (`results/table.txt`; per world `results/<stem>_cb5b.json` and `.out`)

Worlds are in the order 3 200 km 12345, 31337 and 4242; 1 600 km 12345 and 31337; then the planet 12345.

**Trunks and CB-R5:**

| World | Trunks kept (dropped under 2 cells) | Sinuosity median (p10-p90) | Straight runs > 20 km (longest) |
|---|---|---|---|
| 3 200 km 12345 | 30 (0) | 1.07 (1.02-1.19) | 21 (39 km) |
| 3 200 km 31337 | 85 (0) | 1.03 (1.00-1.13) | 29 (41 km) |
| 3 200 km 4242 | 27 (0) | 1.10 (1.06-1.21) | 25 (46 km) |
| 1 600 km 12345 | 12 (0) | 1.05 (1.02-1.13) | 0 (16 km) |
| 1 600 km 31337 | 105 (0) | 1.04 (1.01-1.08) | 1 (20.2 km) |
| planet 12345 | 0 (715) | - | - |

The smoothed polylines are straighter than the first run's grid paths (sinuosity median 1.07-1.15 there). The 3 200 km
worlds still have 21-29 runs over 20 km, so CB-R5 fails at 3 200 km. At 1 600 km it holds on 12345 and misses by
0.2 km on 31337. The planet keeps no trunk: all 715 corridors are under two cells.

**CB-R6:** course cells deeper than the cap (trunks with any) and the median floor depth:

| World | `c8` | `c4` | `c2` | `unc` (no cap) |
|---|---|---|---|---|
| 3 200 km 12345 | 1 020 (28 of 30), 131 m | 964 (28), 205 m | 851 (26), 297 m | 624 m |
| 3 200 km 31337 | 1 816 (68 of 85), 33 m | 1 683 (65), 39 m | 1 496 (53), 43 m | 43 m |
| 3 200 km 4242 | 1 426 (27 of 27), 119 m | 1 366 (27), 199 m | 1 223 (27), 393 m | 968 m |
| 1 600 km 12345 | 846 (12 of 12), 132 m | 799 (10), 263 m | 728 (10), 515 m | 572 m |
| 1 600 km 31337 | 3 440 (82 of 105), 63 m | 3 289 (77), 93 m | 2 967 (72), 136 m | 331 m |

The cap does not hold on nearly any trunk. `S3` rises along the courses, so holding the floor non-increasing digs it
below the cap. On filled `S3` (`c2_f`) the violations are 753, 1 431, 1 161, 705 and 2 983 cells. They fall by about
a tenth, not to zero, because the guide is routed on unfilled `S3` and may climb.

**CB-R3** (bar 0.8 on all three 3 200 km seeds):

| Arm | 12345 | 31337 | 4242 | 1 600 12345 | 1 600 31337 |
|---|---|---|---|---|---|
| `s3` (no trunks) | 0.00 | 0.06 | 0.00 | 0.00 | 0.00 |
| `rand_c2` | 0.03 | 0.31 | 0.00 | 0.00 | 0.10 |
| `stag_c8` / `c4` / `c2` | 0.07 / 0.07 / 0.07 | 0.21 / 0.24 / 0.25 | 0 / 0 / 0 | 0.08 / 0.08 / 0.08 | 0.04 / 0.05 / 0.08 |
| `stag_fall_c2` | 0.07 | 0.27 | 0.00 | 0.08 | 0.08 |
| `stag_unc` | 0.23 | 0.26 | 0.00 | 0.08 | 0.13 |
| `s3f` (filled, no trunks) | 0.10 | 0.06 | 0.00 | 0.00 | 0.03 |
| `stag_c2_f` (filled) | 0.20 | 0.35 | 0.26 | 0.25 | 0.18 |
| **`stag_c2_fh`** (filled and held) | **0.37** | **0.59** | **0.41** | 0.50 | 0.35 |

**CB-R3a** (bar 0.95):

- The capped arms read 0.07-0.69: `stag_c2` 0.50, 0.68 and 0.30 at 3 200 km.
- The uncapped arms read 0.59-0.93.
- On filled `S3`, `stag_c2_f` reads 0.57, 0.68 and 0.37.
- **With the corridor hold** (`stag_c2_fh`) it reads 0.80, 0.86 and 0.81, then 0.83 and 0.70 at 1 600 km: still under
  0.95.

**CB-R3b** (bar 0.8):

- 0.12-0.28 on every arm on unfilled `S3`.
- 0.29-0.39 on filled `S3` (`stag_c2_f`).
- 0.31, 0.46 and 0.35 with the hold.

**Any course:** 0.15-0.31 unfilled, and at best 0.37-0.60 filled.

**CB-R4**, closed basins over 25 km^2 touching the belt (bar 30 at 3 200 km on the stage-5 surface):

| Arm | 12345 | 31337 | 4242 | 1 600 12345 | 1 600 31337 | planet |
|---|---|---|---|---|---|---|
| **`s3` (stage 3 alone)** | **148** | **194** | **292** | 64 | 37 | 61 |
| `rand0` | 334 | 393 | 655 | 206 | 96 | 130 |
| `stag0` | 246 | 244 | 292 | 89 | 65 | 129 |
| `rand_c2` | 293 | 364 | 588 | 187 | 72 | 130 |
| `stag_c2` | 211 | 224 | 263 | 81 | 52 | 129 |
| `stag_fall_c2` | 202 | 225 | 290 | 89 | 54 | 129 |
| `s3f` (filled) | 0 | 0 | 0 | 0 | 0 | 0 |
| `rand_c2_f` | 277 | 335 | 526 | 174 | 63 | 100 |
| `stag_c2_f` | 109 | 89 | **1** | 35 | 29 | 95 |
| `stag_fall_c2_f` | 135 | 163 | 127 | 61 | 40 | 95 |
| `stag_c2_fh` | 120 | 98 | 16 | 39 | 36 | - |

The cap does not move the counts (`c8`, `c4`, `c2` and `unc` are within a few basins of each other). The planet with
trunks equals the planet without them (130 and 129 against `rand0` 130 and `stag0` 129), because no trunk is kept
there. So the planet criterion "no new closed basin against no trunks" holds, trivially.

**Where the basins of stage 3 are** (`s3diag.py`, `results/s3diag.txt`; 3 200 km). `L` alone holds 61, 133 and 275 closed
basins over 25 km^2 touching the belt. On 12345, 56 % of `S3`'s basin cells lie where `E < 0`, the foreland moat, in
zones 0 and 1. The rest are high in the belt (median basin `E` 1 700-1 900 m, depth median 161 m). On 31337 and 4242,
0 % and 9 % of basin cells lie in the moat. The median basin there sits at `E` 2 900-3 200 m and 1 450-1 650 m, 105
and 118 m deep, mostly in the core and retro-wedge zones.

**RMS move where `E` is 0** (bar 20 m): 0.0-0.8 m on every design arm, so it passes. The filled diagnostics move 8-39 m
in the regions and 336 m on the planet. That is the fill filling lowland lakes: a property of the diagnostic, not of
the design.

**Syncline floors that fall monotonically to their trunk:** 0.42-0.55 of the floor cells on every arm without the
explicit fall. `stag_fall` raises the share to 0.43-0.59. `S3`'s own along-strike fall, the culmination term, does not
bring about half the syncline floors to their trunk.

## 5. Frames, opened and judged (`frames/`)

Each frame has four panels, left to right: `stag0 | rand_c2 | stag_c2 | stag_fall_c2`. They are hillshades with x3
vertical exaggeration. `x1` is the whole window. `x4` is a quarter of the width, centred on the densest cluster of
outlets. In the `_rivers` frames, blue is plain-D8 drainage over 200 km^2, red the courses and yellow the outlets.

- **3 200 km 4242, x4** (`_x4_hs.jpg`, `_x4_rivers.jpg`):
  - The pinned courses read as **hairline cracks**: one-cell dark slots through the whaleback field, with no valley
    around them. They no longer draw as planar V-gorges, and their line is smooth and curved, with no right-angle
    jogs.
  - Some pairs of courses converge and run side by side.
  - Toward the lower right the fold trains bend into concentric arcs that follow the margin's curve.
  - The drainage overlay shows almost no long river inside the belt. There are only short disconnected fragments,
    because plain D8 ends every path in one of `S3`'s pits.
  - **No trellis is visible, and no comb either: the water never gets far enough to form either.**
  - In `stag_fall`, faint pale straight streaks run along strike where neighbouring catchments' falls meet.
- **1 600 km 12345, x4** (`_x4_rivers.jpg`):
  - **The whaleback trains close into concentric rings**: a bullseye about a short margin piece on the right, the
    failure section 11.8 names for CB-6 ("the sheets read as contour lines or as rings"). The cause is the
    prototype's across-strike coordinate, taken from the nearest margin cell's 150 km normal. It does not do what
    section 11.1 stage 5 asks: the trains should run on straight past a margin's end. This is a limit of the
    prototype (section 7), not a measurement of that design.
  - Straight seam lines cross the field (horizontal at the bottom, vertical on the right) where the nearest margin
    piece changes.
  - The drainage inside the belt is short streams running straight down the dip between the arcs.
  - The two trunks are smooth lines cut across the rings.
- **3 200 km 12345, x1 and x4**: the belt is a crescent of fold-train stripes. At x1 the courses are hardly visible,
  and there is almost no drainage inside the belt.
- **3 200 km 31337, x1** (`_x1_rivers.jpg`): the lowland north of the belts carries a dense drainage net, and the net
  stops at the belts' edge. Inside both belts there is almost no blue: the plain-D8 water ends in `S3`'s pits.

The real Zagros and Valley and Ridge sheets show long strike-parallel streams in the synclines joined by a few
right-angle crossings. **None of the arms draws that.** The water does not travel along strike, because the synclines
sit on a surface that is already pitted.

## 6. Verdict and causes

**No-go.** Section 11.8's go criteria, at 3 200 km:

| Criterion | Bar | Best arm on the design surface |
|---|---|---|
| CB-R3 | 0.8 on all 3 seeds | 0.07 / 0.31 / 0.00 |
| CB-R3a | 0.95 | 0.50 / 0.69 / 0.37 (`c2`) |
| CB-R3b | 0.8 | 0.18 / 0.28 / 0.18 |
| CB-R4 | 30 on every seed | 202 / 224 / 263 |
| CB-R5 | no run over 20 km | 21 / 29 / 25 trunks |
| CB-R6 | 0 cells over the cap | 851 / 1 496 / 1 223 (`c2`) |

Each criterion fails on 3 of 3 seeds, and every cap and structure arm fails too.

**Causes, in order of how much they decide:**

1. **Stage 3's surface is not drainable.** `S3 = L + E` holds 148-292 closed basins in the belt at 3 200 km before
   anything is added. The levelled ground `L` under the envelope holds 61 of 148, 133 of 194 and 275 of 292 on its
   own. On 12345, 56 % of the basin cells also lie over the foreland moat, where `E < 0`. Plain D8 ends almost every path in one of them, so CB-R3 is 0.00-0.06
   with no trunks and stays near 0 with them.
   - **This was measured, but the cause is only partly shown.** The counts were measured. How `L`'s pits and `E`'s
     moat combine into `S3`'s basins was not separated.
   - The first run's stand-in, CB-4 low-passed at 28 km, held 1, 14 and 9 basins, so it hid this.
   - The risk row "the prototype's surface is not the engine's" fires. CB-R3 moved from 0.63/0.65/0.82 (`syn`, first
     run) to 0.07/0.25/0.00 (`stag_c2`). The routing also changed, from priority flood to plain D8, so not all of that
     move is the surface's.
2. **The pinned floors do not hold their water without sides.** On filled `S3`, CB-R3a is 0.57, 0.68 and 0.37 for
   `stag_c2_f`. With the first run's corridor hold added (`stag_c2_fh`) it rises to 0.80, 0.86 and 0.81, and CB-R3 to
   0.37, 0.59 and 0.41. That is measured, and the hold is the only difference between the two arms.
   - The likely mechanism, a suspicion and not measured: a one-cell slot capped at a fraction of the fold amplitude is
     shallower than the wedge's down-dip fall to the next cell, so the water leaves sideways. Near the toe `A`, and
     with it the cap, tends to 0.
   - Delivery is still under 0.95 with the hold. The first run's 1.00 also had 250 m/km sides.
3. **The cap cannot hold on a surface that rises along the course.** Hence the CB-R6 counts above.
4. **The structure does help when the surface is drainable.** On filled `S3`, staggered relays cut the closed basins
   against random relays: 109, 89 and 1 against 276, 335 and 526. They also raise own-course capture from 0.18-0.32
   to 0.29-0.39. **Both still miss their bars,** except CB-R4 on 4242.
   - The explicit fall (`stag_fall`) adds basins against `stag` and lowers own-course capture. Raising each catchment
     along strike builds ridges where neighbouring catchments meet: the pale streaks in the frames.
5. **Straight runs survive the smoothing at 3 200 km.** A 5 km Gaussian with 1.2 km of curvature noise leaves the
   guide's long straight stretches straight. The guides themselves are straighter on `S3` than on `E`.

**O7.** Section 11.8 says to bring O7 to the owner on a no-go, and this is one. **O7 would not change the verdict.**
It would only redefine which catchments CB-R3 counts. CB-R3a, CB-R3b, CB-R4, CB-R5 and CB-R6 fail on their own, and
the first failure, `S3`'s closed basins, is upstream of every trunk.

What the owner is asked, together with the sheets in `frames/`, is in order:

1. **Should stage 3 be made drainable before CB-5?** One option, a proposal not tested here: inside the belt, take
   `L`'s relief out as `E` rises (for example, low-pass `L` there, or fill its depressions where `E` is over a
   threshold), and close the foreland moat where `E < 0`. Then re-run this prototype.
2. **Should the trunks keep a minimal valley at stage 4,** a corridor held above the floor as the first run's
   delivery needed, against section 11.1's "no valley sides"?
3. **O7**, as stated.

**No Rust algorithm is written for CB-5**, because the brief writes one only on a go.

## 7. Limits

- **Rings and seams** come from the prototype's across-strike coordinate, the nearest margin cell's 150 km normal.
  Section 11.1 stage 5 asks for trains that run on straight past a margin's end, and that is not implemented.
  `rand` and `stag` share this coordinate, so their comparison stands. Their look is not section 11's.
- **The routing differs from the first run's.** This run reads CB-R3 on plain D8, as section 11.8 asks; the first run
  used priority-flood routing. CB-R3 under that routing was not computed here.
- **The guide is routed on unfilled `S3`,** and the filled diagnostics reuse those courses.
- **The monotone share** reads a catchment's trunk at the outlet's arc position, not where the course crosses each
  syncline. A course that wanders along strike shifts it.
- **The antecedent side** is arbitrary, as in the first run (one side of each margin).
- **Sample size and timing.** These are single runs of each world on a shared machine, and no timing claim is made.
  Two 1 600 km seeds were run and 800 km was not, as the brief names.

## 8. Reproduce

```
git worktree add --detach C:/cw/cb5q origin/main      # 6efafe60, plus the mrb_belts dump in this commit
CARGO_TARGET_DIR=C:/cw/cb5q_target cargo test --release -p cartalith-godot --test mrb_belts --no-run
APPDATA=<scratch> LOCALAPPDATA=<scratch> CARTALITH_CONFIG_PATH=<scratch>/cfg.json MRB_ARMS=c0 MRB_FRAME_SEEDS=0 \
  MRB_FIELDS=<fields> MRB_WORLDS=region3200 MRB_SEEDS=12345,31337,4242 <mrb_belts.exe> measure_multi_ridge_belts --ignored --nocapture
  (and MRB_WORLDS=region1600 MRB_SEEDS=12345,31337; MRB_WORLDS=world40k MRB_SEEDS=12345)
python -I cb5_proto2.py <fields> region3200_s12345_c0 <out>     # one call per world; CB5_FRAME_CAP=c2 picks the frames' cap
python -I cb5b_table.py <out> region3200_s12345_c0 region3200_s31337_c0 region3200_s4242_c0 region1600_s12345_c0 region1600_s31337_c0 world40k_s12345_c0
python -I s3diag.py <fields> region3200_s12345_c0               # where S3's closed basins lie, and L's own count
```

# CB-5: a drainable stage 3, and CB-5's trunks on it (Ruling KQ (a), 2026-12-15)

The owner's answer on CB-5's trough was "Fill and drain it": sediment fills the foreland moat and a river drains it
along its length, as the Ganges and the Po do. This run builds that in Python on the same worlds as run 2
(`../causal-belts-cb5-proto2-2026-12-15/`) and runs CB-5's trunks again on the result, with no held corridor and
without O7.

**Verdict: no-go for CB-5, on all five regional worlds.** The question asked of stage 3 has a good answer: an alluvial
fill leaves 0-4 closed basins in a regional belt (limit 30) and draws the river along the foreland. But the trunks
still do not collect their water. CB-R3b, the share of a catchment that reaches its own trunk, is 0.16-0.44 against
0.8, and **the fill does not move it** (0.13-0.45 without the fill). The water is lost in stage 5's folds, not in
stage 3's moat. **No Rust changed.**

Contents: 1 what was run; 2 the real slopes; 3 two faults in run 2; 4 stage 3, each source alone, then filled; 5 the
trunks against section 11.5's limits; 6 the frames; 7 why, and what could come next; 8 limits; 9 reproduce.

## 1. What was run

- Worlds: the engine at `17cdbf95`, `tect.belt_causal` on (arm `c0`), BR-3's folds off (section 3). Region 3 200 km
  seeds 12345, 31337, 4242; region 1 600 km seeds 12345, 31337; the planet, seed 12345: run 2's worlds.
- `stage3_drain.py` re-does the engine's own join (it asserts that it reproduces the dumped `S3` within 0.01 m), so
  `L` and `E` can be changed one at a time. `trunks.py` runs stages 4 and 5 and every bar. `sheets.py` draws the
  frames, `table.py` prints section 5 from `results/`, `corewall.py` measures section 7's last point.

## 2. The real slopes, and which numbers are judgements

| Used for | Value | Source |
|---|---|---|
| Gravel fan next to the front | 1.5 m/km over 25 km | Dingle et al. 2020, *Geology*: gravel reaches at 1-2 m/km, ending 10-40 km from the Himalayan front. **Read as search summaries and abstracts, not the paper** |
| Plain beyond the fan | 0.5 m/km | The Kosi megafan falls 0.8 m/km at its apex and 0.06 m/km near its toe. Gaurav et al. 2015, *Earth Surf. Dynam.* 3, 321-331, opened; it cites earlier surveys for both |
| Along the axis | 0.2 m/km | The middle Po's bed falls 0.11-0.28 m/km (Brenna et al. 2024, *Catena*, **search summary**) |
| Zagros and Mesopotamia | none | **No slope was found**, only foreland deposits 1-6 km thick (an AGU 2016 abstract, search summary) |

Judgements, with no source: the axis at 0.8 of the basin's width on the craton side; 0.02 m/km outside the belt zones;
each grade varied between 0.4 and 1.6 times by noise, so that the plain drains along wandering lines; the 40 km
low-pass, 12 km fade and 15 % share kept when `L`'s relief is taken out; a basin is the belt's to fill when half of it
lies in the belt zones; the fold-side numbers at the top of `trunks.py`.

## 3. Two faults in run 2, found here

1. **Run 2's "stage 3" carried BR-3's folds.** With `tect.belt_causal` on, `tect.belt_folds` is still on, and
   `BeltEnvelope::env_m` holds the fold field, so the dumped `S3` was not section 11.1's `L + E`. With the folds off,
   the basins in `S3` fall from 148 / 194 / 292 to **45 / 93 / 93** at 3 200 km and from 64 / 37 to **12 / 15** at
   1 600 km. The planet is 61 either way. Run 2 also put its own whalebacks on top of those folds. Every number below
   is with the folds off.
2. **Run 2's staggered whalebacks ran out.** `stag_whalebacks` makes each row one whaleback shorter than the row
   before, so far rows stopped inside the belt and part of it had no folds. Its low `stag` basin counts (1 on seed
   4242) come from that. `trunks.py`'s `whalebacks` starts with rows long enough and asserts it.

Run 2's verdict stands; its size for stage 3's share of the fault does not.

## 4. Stage 3: each source alone, then filled

Closed basins over 25 km^2 touching the belt (CB-R4's count), on `S3`:

| | 3 200: 12345 | 31337 | 4242 | 1 600: 12345 | 31337 | planet |
|---|---|---|---|---|---|---|
| `S3` today (folds off) | 45 | 93 | 93 | 12 | 15 | 61 |
| `L` alone | 61 | 133 | 275 | 55 | 22 | 41 |
| `E` alone, moat included | 0 | 1 | 1 | 0 | 0 | 28 |
| the moat removed | 48 | 97 | 97 | 18 | 17 | 63 |
| the moat as a graded ramp | 46 | 96 | 93 | 18 | 16 | 60 |
| `L`'s relief taken out | 20 | 69 | 35 | 1 | 6 | 62 |
| both | 20 | 70 | 35 | 4 | 6 | 63 |
| **filled, the belt's own basins** | **1** | **4** | **3** | **1** | **0** | **11** |
| relief out, ramp and fill | 0 | 6 | 3 | 1 | 0 | 10 |
| filled, every basin touching the belt | 0 | 0 | 0 | 0 | 0 | 0 |

- **The moat is not the source.** Regionally `E` closes at most one basin by itself, and taking the moat out adds a few.
  The relief of `L` under the belt is what holds water. This corrects study section 11 and run 2, which proposed to
  "take `L`'s relief out and close the moat" as two equal parts.
- **The fill is the part that works.** It raises each closed basin to a surface that falls to its outlet at section 2's
  grades, and touches nothing else. It changes 3.0-15.5 % of the belt zones' land on the regions and 7.2 % on the
  planet (rms 7-66 m in the zones), and moves ground outside them by 0.0-0.7 m rms on the regions and 1.2 m on the
  planet (limit 20 m). Flattening `L` as well costs 164-354 m rms inside the regional belts and gains nothing on `S3`.
- **"Fill everything that touches a belt" fails on the planet.** One belt there seals a continent's interior, 23
  million km^2 and about 1 050 m deep at the median. Filling it raises 25 million km^2 of land (352 m rms outside the
  belts). Hence the rule "the belt's own basins": the planet keeps 11 closed basins under it, that interior among them.

## 5. The trunks on the filled stage 3, against section 11.5's limits as written

Plain D8. The stage-5 surface is the filled `S3`, the trunks' floors pinned within run 2's `c2` cap (half the local fold
amplitude), and the corrected staggered whalebacks.

| Bar | Limit | 3 200: 12345 | 31337 | 4242 | 1 600: 12345 | 31337 |
|---|---|---|---|---|---|---|
| trunks | | 26 | 94 | 30 | 13 | 95 |
| **CB-R4** basins, stage 5 | at most 30 (at 3 200 km) | **106** | **101** | **210** | 51 | 24 |
| **CB-R3a** delivery | at least 0.95 | 0.96 | **0.91** | **0.93** | **0.92** | 0.95 |
| **CB-R3b** own course | at least 0.8 | **0.16** | **0.44** | **0.21** | **0.16** | **0.18** |
| **CB-R5** sinuosity | 1.05-1.4 | 1.13 | 1.07 | 1.18 | 1.10 | 1.08 |
| **CB-R5** straight runs over 20 km (longest) | 0 | **1** (25) | **1** (26) | 0 (20) | 0 (16) | **2** (31) |
| **CB-R6** cells below the cap (trunks) | 0 | **69** (1) | **4** (1) | **16** (2) | 0 | **115** (3) |
| CB-R3, judged at CB-6 | at least 0.8 | 0.08 | 0.57 | 0.03 | 0.15 | 0.24 |

Bold misses its limit. On the planet all 715 trunks are under two cells wide and are dropped, as in run 2, so nothing
is judged there. With `L`'s relief out as well: CB-R4 58 / 77 / 61 / 14 / 12 and CB-R3b 0.18 / 0.48 / 0.23 / 0.16 / 0.17.
Without any fill: CB-R4 114 / 135 / 258 / 57 / 31 and CB-R3b 0.16 / 0.45 / 0.21 / 0.13 / 0.17 (`results/table.txt`).

**CB-R3a, CB-R5 and CB-R6 are close, and they are the course's rules, not the surface's.** They are nearly the same
without the fill. Run 2's own course rules on this same filled surface read CB-R3a 0.58 / 0.74 / 0.40 / 0.77 / 0.57, with
16 / 31 / 29 / 1 / 1 straight runs and the cap broken on 20 / 38 / 30 / 12 / 74 trunks (a scratch run, its script not
kept). `trunks.py` changes three rules: a wider wander, a head that starts where the cap can hold a falling floor, and
the ground's own stream at the toe. The few courses that still miss could probably be fixed. CB-R3b could not, by
anything tried here.

### Where the water goes

Share of the trunks' ground, by where its water ends:

| | 3 200: 12345 | 31337 | 4242 | 1 600: 12345 | 31337 |
|---|---|---|---|---|---|
| its own trunk | 0.13 | 0.16 | 0.19 | 0.16 | 0.10 |
| another trunk | 0.01 | 0.04 | 0.02 | 0.00 | 0.03 |
| a pit inside the belt | 0.33 | 0.21 | 0.58 | 0.63 | 0.13 |
| leaves the belt between trunks | 0.53 | 0.59 | 0.21 | 0.21 | 0.74 |

### Diagnostics that are not the design

| CB-R3b on the filled `S3` | 3 200: 12345 | 31337 | 4242 | 1 600: 12345 | 31337 |
|---|---|---|---|---|---|
| synclines filled too, graded at 0.5 m/km | 0.24 | 0.50 | 0.44 | 0.29 | 0.22 |
| and tilted toward the trunk, x4 of run 1's fall | 0.36 | 0.53 | 0.58 | 0.45 | 0.23 |
| any trunk, synclines filled (median) | 0.32 | 0.73 | 0.59 | 0.40 | 0.53 |

Filling the synclines leaves **0 closed basins on every regional world** and joins the streams into one network. CB-R3a
drops to 0.77-0.87 with it; the cause was not traced.

With **no trunk placed at all**, the folds and filled synclines send half of the belt's water out through 12, 6, 21, 10
and 16 outlets, where the rule places 26, 94, 30, 13 and 95 trunks. The belt gathers its own water into few gaps. They
are not the gaps the rule chose.

## 6. The frames, opened and judged

`frames/stage3_*.jpg` (today beside filled; x1, x4, and x4 with rivers, filled ground outlined in orange) and
`frames/trunks_*.jpg` (trunks in red; right, top: where each trunk's ground drains, green its own, orange another's, grey none).
x1 is the whole map; x4 is a quarter of it each way.

- **Straight trench: none.** The fill never cuts.
- **Billiard-table plain: none at x1.** At x4 one filled patch on top of 31337's belt reads smoother than the ground
  round it. The fill is thin and follows the hollows, so it does not draw a broad alluvial plain either: the foreland
  stays a gently rolling lowland with a river in it, less of a plain than the Ganges has.
- **Visible fill edge: none found** without the orange outline. The first version, which also filled lowland lakes
  outside the belt, left a visible flat field beside 12345's belt. The "own basins" rule removed it.
- **The axial river is there** on 4242 and on 1 600 km 12345, where one river follows the belt front to the sea. On
  3 200 km 12345 it stays in short pieces.
- Not caused by the fill, and still there: parallel straight streams down the smooth flanks, with and without it.
- **The trunks read as lines laid over the folds.** On the stage-5 frames almost no stream joins them; the dark rivers run
  elsewhere. The catchment map shows it at a glance: green only in a strip beside each trunk.
- With the synclines filled, 4242 and 1 600 km 12345 show rivers that follow the synclines and step through the gaps
  between whalebacks, which is the trellis the design wants, and it mostly passes the trunks by.

## 7. Why, and what could come next

1. **The folds decide where the water goes, and the trunks are placed without asking them.** On the folds, water ends in
   pits between whalebacks or goes through a gap and down the dip. A staggered gap moves it along strike by about half a
   whaleback (12 km at the 25 km median, by geometry, not measured). Half of a trunk's ground is more than 10-18 km from
   it along strike and a quarter more than 17-28 km. No fill of stage 3, cap or course changes that.
2. **The next realistic option: let the rivers choose the gaps.** Build the folds with sediment-floored synclines, route
   the water on that surface, and take the trunks from the largest rivers that form, with their floors pinned as now.
   Real fold-belt rivers use fold noses and low gaps, and synclines in the Zagros are valleys (study section 11.1's
   sources, marked recalled there). **Untested**: section 5 shows only that such rivers exist and are few. It changes
   Ruling KK's order (trunks before folds), so it is the owner's decision. CB-R3b would then hold by construction, so
   it could not judge it; the outlet spacing (CB-R2), crossings (CB-R1), CB-R3a, CB-R4, CB-R5, CB-R6 and the frames would.
3. **Stage 3's fill can be built on its own**, as written in `World.stage3(fill=True, own=True)`. What it does to the
   finished world, with BR-3's folds and the dissection after it, was not measured.
4. **A separate fault, for the arc-core lane (Ruling KR): a wall inside the core where the old coast ran.**
   `belt::join_envelope` adds `E` to the levelled ground on old land, but to the un-levelled field on the old sea cells that
   the core lifts out. On 3 200 km 12345 the lifted strip stands a median 775 m above the core beside it and draws as a
   dark line down the range. 31337's steps reach 1 300 m and more at the 90th percentile at both widths
   (`results/corewall.txt`). Not changed here.

## 8. Limits

- Python only. Nothing here ran in the engine, so there are no digests, tile checks or climate numbers.
- The whalebacks stand in for CB-6's. Seeds at 800 km were not run, as in run 2.
- The outside-zones move is stage 3's alone; the pins add to it only where `E` is above the toe threshold.
- Most real slopes in section 2 come from search summaries and are marked so.

## 9. Reproduce

The dumps need a harness arm with BR-3's folds off. Add one line to the suffix `match` of `world_params` in
`crates/cartalith-godot/tests/mrb_belts.rs` (not committed, because a no-go changes no Rust):

```rust
"nf" => p.tect.belt_folds = false,
```

Then, from `cartalith-native/crates/cartalith-godot`, with `APPDATA`, `LOCALAPPDATA` and `CARTALITH_CONFIG_PATH` on a
scratch folder:

```sh
MRB_ARMS=c0+nf MRB_FRAME_SEEDS=0 MRB_FIELDS=<dumps> MRB_WORLDS=region3200 MRB_SEEDS=12345,31337,4242 \
  cargo test --release -p cartalith-godot --test mrb_belts measure_multi_ridge_belts -- --ignored --nocapture
export CB5_FIELDS=<dumps> CB5_OUT=<scratch>
python stage3_drain.py region3200_s4242_c0+nf                  # results/stage3_region3200_s4242.txt
python trunks.py region3200_s4242_c0+nf fill_own_basins save   # results/trunks_region3200_s4242_fill_own_basins.txt
python sheets.py region3200_s4242_c0+nf 600,1080               # x4 corners: 12345 740,690; 31337 150,820; 1600/12345 700,560
python table.py
```

The same with `MRB_WORLDS=region1600` (seeds 12345, 31337) and `world40k` (12345).

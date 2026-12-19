# CB-6's fold shapes, round 3: real flanks without folds, highs and lows in the envelope, wider ridges (2026-12-19)

The third Python round on CB-6's fold shapes (study section 11.10; Rulings KK, KM, KS). Ruling KS (e) says no flank
of any test world may drain as a comb, and CB-6 does not land until that holds. This lane changed no Rust.

**Result: not settled, and the bar cannot judge it as written.**

1. **Real flanks without folds drain as parallel rivers.** On Peru's Pacific side, the Sierra Nevada's west side and central
   Chile's Andean flank, 13 to 19 rivers of 1 000 km2 or more leave side by side, one every 41-56 km. CB-R2 as written reads
   them 5.80, 2.99 and 2.50, so all three fail the bar.
2. **The metric is wrong, and its limit is narrower than this reader's own spread.** Section 2 explains why. Question O9 for the
   owner is written in study section 11.9. The limit was not moved.
3. **The envelope's highs and lows do not cure the comb.** The first version drew creases. The second has no creases and helps
   the bare flanks of the tuning worlds, but not those of the held-out seeds.
4. **Wider ridges have the real size, and the contour look stays.** Ridges are 4.4-6.1 km wide at the median, against 2.9-7.5 on real
   belts, and stand 12.5 km apart, against 10.9-14.1. Coherence stays at 0.67-0.84 before erosion, against 0.18-0.60 on real belts.
5. **The engine's own erosion does not gather a bare flank either.** On the finished world, 31337's western flank sends out 26 big
   rivers, against 15 on the smooth surface.

## 1. Real flanks without folds (step 1)

`bare.py` fetches z8 Terrain Tiles for the six study belts and for three bare flanks. Each window is turned so that x runs
along strike. `hov.py` places the bare flanks' front and divide. The divide is the edge of the ground that drains to the sea
side. The front is, seaward of the divide, the first 9 km of ground flatter than 8 m/km, or the sea. The Sierra's divide is
hand-placed for x < 250, because the automatic one follows the White and Inyo Mountains. The front and divide are drawn on
`frames/real_bare_flanks.jpg`, which was opened and checked. The six belts keep the study's hand-placed lines. Their numbers
reproduce the previous round's exactly, which shows the refetched tiles are the same.

Every number below is read on 1.5625 km cells by one code. **R2** is CB-R2 as written: the front-to-divide distance over the
distance to the nearest other outlet, for rivers of 1 000 km2 or more. **mean** divides by the mean spacing instead, and
**worst8** takes the worst eight outlets in a row. **Hovius** follows Hovius's own definition. It counts the outlets of every
catchment that reaches the divide, whatever its area, and divides the half-width by their mean spacing. A catchment reaches
the divide when it comes within 15 % of the half-width of it. Values in brackets have the front moved 10 % toward the divide.

| Flank | Kind | Half-width km | Big outlets | R2 | mean | worst8 | Hovius (catchments) |
|---|---|---|---|---|---|---|---|
| Zagros | fold belt | 217 | 5 | 6.91 | 1.48 | 1.48 | - (1) |
| Valley and Ridge | fold belt | 158 | 4 | 3.02 | 1.24 | 1.24 | - (1) |
| Himalaya | | 167 | 7 | 1.59 | 1.32 | 1.32 | 0.54 (3) |
| Alps, south side | | 97 | 9 | 1.56 | 1.65 | 1.79 | 0.78 (4) |
| Andes, Bolivia, east side | fold belt | 335 | 5 | 2.48 | 2.50 | 2.50 | - (2) |
| Rockies, Canada | | 95 | 5 | 1.70 | 1.22 | 1.22 | - (1) |
| **Peru, Pacific side** | no folds | 108 | 19 | **5.80** (5.01) | 2.44 (2.31) | 3.22 (2.93) | 1.71 (13) |
| **Sierra Nevada, west side** | no folds | 98 | 13 | **2.99** (2.65) | 2.39 (2.11) | 2.90 (2.54) | 1.86 (10) |
| **Central Chile, Andean flank** | no folds | 93 | 14 | **2.50** (2.38) | 1.66 (1.47) | 2.31 (2.13) | 1.45 (11) |

The fold belts drain along strike into a few gaps, so 1-2 catchments reach their divide and the Hovius reading has nothing
to read. Hovius set the Nepal Himalaya aside for the same reason.

**Does a real flank without folds drain as parallel rivers? Yes.** In the river panels of `real_bare_flanks.jpg`, each flank sends a
row of near-parallel transverse rivers from the divide to the front. Each river branches at its head, and short streams lie
between them. Ruling KS (e) can therefore hold for ours only if "comb" means rivers closer together than real flanks have
them. It cannot mean no parallel rivers at all.

## 2. Is the metric wrong, or its limit? Both

- **The metric is wrong in two ways.**
  - It divides by the nearest-neighbour distance. Hovius divided by the average spacing, per the search summaries of Hovius 1996
    ("average spacing ratios") and of Talling et al. 1997; the full text was not read. For outlets spaced by chance, the nearest
    neighbour stands about half a mean spacing away, so R2 can run to twice the ratio. On the nine flanks, R2 over `mean` is 0.95-4.7.
  - It counts only rivers of 1 000 km2 or more. On a smooth flank most of a comb's teeth are smaller: the pale 60-200 km2 lines in
    the sheets. On 31337's west, the surface without folds sends out 15 big rivers, and 42 catchments reach its divide. So
    R2 misses most of the comb the owner sees. The Hovius reading counts them.
- **The limit is too narrow for any reading this code can make.** 1.91-2.23 is Hovius's band from careful work on 11 belts. The same
  code on real flanks reads 1.22-2.50 by `mean` (nine flanks) and 0.54-1.86 by Hovius (the five it can read, three of them bare).
  Hovius's own definition reads the bare flanks at 1.45-1.86, close to his band but below it. Our hand and automatic fronts, the
  1.5625 km cells and D8 routing are the likely reasons. That is a judgement, not measured.
- **What follows.** As written, CB-R2 puts all nine real flanks outside its band. Six lie over it, on the comb side: the three bare flanks and the Zagros, the Valley and Ridge and Bolivia. Three lie under it. So it cannot carry Ruling KS (e).
  The Hovius reading reproduces Hovius's number on real bare flanks to within about 20 %, and it sees the small teeth. It is the better
  candidate. Its half-width still comes from `flank.geometry`, which goes wrong where a flank ends in a long prong or is short:
  31337's flank `2+` has a 368 km half-width and reads 10-12 on every arm, including the bare one. That needs fixing before it is a bar.
  Section 11.9's O9 puts the choice to the owner.

## 3. What each idea did (steps 2 and 3, two rounds)

Five tuning worlds: 12345, 31337 and 4242 at 3 200 km, and 12345 and 31337 at 1 600 km. Two draws of the folds where they are
drawn. "~e" marks the result after `erode.py`'s stand-in. The thresholds are the tops of the real readings: `mean` at most 2.50,
Hovius at most 1.86. Every row is in `results/tables_pool.txt`. Pooled at 3 200 km:

| Arm | R2 bar over / judged | mean over 2.50 | mean p50 / p90 | worst8 p90 | Hovius over 1.86 | Hovius p50 | Coherence | Ridge width p50 | Spacing p50 |
|---|---|---|---|---|---|---|---|---|---|
| none (no folds) | 9/9 | 3/11 | 1.68 / 3.40 | 7.34 | 13/17 | 3.08 | 0.25 | - | - |
| none, eroded | 10/10 | 6/12 | 2.39 / 3.37 | 7.15 | 13/17 | 2.68 | 0.69 | - | - |
| new (previous round) | 14/16 | 0/20 | 1.79 / 2.26 | 4.22 | 18/32 | 2.04 | 0.80 | 2.65 | 10.2 |
| new, eroded | 14/16 | 1/24 | 1.90 / 2.44 | 4.81 | 18/31 | 2.29 | 0.30 | 2.45 | 10.9 |
| new+env+wide (round 1) | 15/16 | 3/20 | 1.96 / 2.61 | 5.56 | 18/32 | 2.32 | 0.45 | 4.95 | 12.5 |
| new+wide | 15/16 | 0/20 | 1.83 / 2.08 | 4.17 | 16/32 | 2.06 | 0.84 | 4.40 | 12.5 |
| none+lic | 6/8 | 2/10 | 2.02 / 2.57 | 6.50 | 11/17 | 2.46 | 0.52 | - | - |
| none+lic, eroded | 8/9 | 2/12 | 2.03 / 2.70 | 6.73 | 13/17 | 2.57 | 0.53 | - | - |
| **new+wide+lic** | 12/16 | 0/20 | 1.70 / 2.06 | 4.05 | 18/32 | 2.06 | 0.71 | 5.25 | 12.5 |
| **new+wide+lic, eroded** | 15/18 | 0/24 | 1.69 / 2.24 | 4.68 | 21/32 | 2.23 | 0.29 | 3.50 | 10.9 |
| new+wide+licw | 14/16 | 0/22 | 1.65 / 2.16 | 3.09 | 17/32 | 1.92 | 0.80 | 4.55 | 12.5 |

| Idea | Kept | What it did |
|---|---|---|
| `env`: highs and lows of `E` along the margin's arc length, one low each 64 km, amplitude 0.10 at the divide rising to 0.29 at half-flank | no | **Drew creases.** The arc length at each cell's nearest margin point jumps at a concave bend, so straight seams ran across the flank, and rivers and folds followed them (round 1's sheet of 31337 west). It was worse on bare flanks: `mean` over 2.50 went from 3 to 5 of 11. Its coherence fall, 0.80 to 0.45-0.47, came from the seams |
| `lic`: the same lows as noise in km, drawn out along the fall of `E` (a line integral convolution, 40 km each way), with no seam | no | On the tuning worlds' bare flanks it helped: `mean` over 2.50 went from 3/11 to 2/10, and after erosion from 6/12 to 2/12; Hovius p50 went from 3.08 to 2.46. **On the held-out bare flanks it was worse**: `mean` p50 1.60 to 2.12, worst8 p90 7.58 to 8.81. With folds, the change lies inside the spread between draws. Coherence fell from 0.84 to 0.71 |
| `licw`: lows spaced at the half-width over 2, Hovius's spacing | no | At 3 200 km like `lic`, with the best worst8 (3.09). At 1 600 km 2 of 11 flanks go over 2.50, against 0 of 14 without it |
| `wide`: folds 1.3 times as far apart, anticline half-width 0.30-0.45 of the spacing, the amplitude cap kept | **yes** | Ridges at the real size: width p50 2.65 → 4.4-6.1 km (real 2.9-7.5), spacing 10.2 → 12.5 km (real 10.9-14.1), height p50 603-668 m (real 138-694). No change to the comb or to coherence |

**Amplitude and spacing of the lows were read from real belts** (`crest.py`, `results/real_crests.jsonl`). Profiles were taken along
the divide and at a quarter and half of the way to the front, smoothed at 8 km and detrended over 250 km. Relative amplitude, median
of nine: 0.10 at the crest, 0.15 at a quarter, 0.29 at half. Lows at half-flank lie a median 62 km apart (30-93 km). The bare flanks'
transverse rivers, from the Hovius reading, stand 53-64 km apart. **Not verified:** the lows' spacing in our own `lic` field. Its
check, `lows`, bins by the same arc length that drew the creases, and printed 4-18 km.

**31337's western flank** (flank `0-`, half-width 222 km): before the folds-first design, 28 big rivers, R2 9.63, `mean` 3.52.
Without folds, 15 rivers, 5.76 / 2.41, Hovius 5.09 with 42 catchments. After the previous round (`new`), 15 rivers, 3.57 / 2.40,
Hovius 3.05. With `new+wide+lic`, 13 rivers, 2.58-3.39 / 1.80-2.10, Hovius 2.97-3.28; eroded, 17-21 rivers, 3.43-5.33 / 2.31-2.41,
Hovius 2.90-3.05. By `mean` it is now inside the real span. By Hovius it is still about 1.6 times the real top, and the flank is
twice as wide as the real bare ones.

**Held-out seeds** (71077345 and 483920 at 3 200 and 1 600 km; design frozen before they were run). At 3 200 km, `new+wide+lic`
reads `mean` over 2.50 on 2 of 14 flanks (`new` 1 of 9), p50 / p90 1.81 / 2.64, and Hovius over 1.86 on 10 of 20 (`new` 3 of 10).
71077345's seaward flank (`0+`) stays the worst: 20-21 big rivers and `mean` 2.77-2.92 (`new` 26 rivers, 3.06). At 1 600 km, nothing
goes over 2.50. Coherence is 0.68 and 0.79 (`new` 0.86 and 0.90). Widths are 4.6-6.0 km and spacings 10.9-14.1 km.

The design's other numbers, per world (`results/tables_flanks.txt`, last table), are inside or at the edge of the real range.
At 3 200 km, water reaching a big river inside the belt goes from 0.10-0.31 to 0.30-0.43 (real 0.35-0.84), and junction angles
go from 61-82 to 56-62 degrees (real 59-79). Closed basins stay at 1-4 (483920 goes from 1 to 3). RMS outside the belts rises from 0.4-1.1 m to 3.5-6.9 m, because `E`'s lows
reach the apron outside the zones; the old limit was 20 m. On 483920 it is 14.3 → 15.0 m, from the fill.

## 4. The finished world combs as well (`finished.py`)

The harness's finished height for arm `c0+nf` carries the causal pipeline as built, BR-3's folds off, and the engine's own
erosion and detail. It is read on the same flanks. On 31337's west it sends out 26 big rivers, R2 9.58, `mean` 3.68, Hovius 5.03,
against 15, 5.76, 2.41 and 5.09 on the smooth surface. On 4242 it reads 51 and 43 rivers. The engine's current erosion does
not gather a bare flank's water, and neither does the stand-in, whose D8 gullies run parallel on smooth ground (sheets).
`results/finished.jsonl`.

## 5. The frames (opened and looked at)

| Sheet | Columns | Judgement |
|---|---|---|
| `real_bare_flanks.jpg` | Peru, Sierra Nevada, Chile, with front (magenta), divide (cyan) and rivers | Parallel transverse rivers about 40-60 km apart, each branched at its head. This is what a bare flank looks like |
| `region3200_s31337_150_820.jpg` (31337 west) | before, none, new, new+wide+lic, the same eroded | The comb of thin straight lines on the bare surface is gone from the folded flank. Wider, varied whalebacks and a few larger rivers replace it. The folds still wrap the arc's north end in step, like contour lines. Eroded: incised valleys follow the synclines, and the seaward flank keeps short parallel coastal streams. A short dashed seam lies in the middle of the fold field (cause not traced) |
| `region3200_s12345.jpg` (best) | none, new, new+wide+lic, the same eroded | Trellis drainage inside the belt, no comb. The ridges still curve in step round the bulge |
| `region3200_s71077345.jpg` (worst, held out) | the same | The seaward flank drains by a row of short parallel streams to the coast, which erosion notches. It looks like Peru's Pacific side, but sits over the real `mean` span. The core's folds swirl into a tight S that follows the strike field |

## 6. Verdict and next step

**Not settled; no build specification.** What is ready for CB-6 when it is built: `wide`'s constants, which replace section 11.10's
spacing and half-width rows (spacing x 1.3, half-width 0.30-0.45 of it, amplitude cap unchanged). Nothing else from this round is kept.

Next, in order:

1. **O9 (study section 11.9) to the owner.** Which reading judges the comb, and that real bare flanks have parallel rivers.
2. **If the Hovius reading is chosen:** fix its half-width for flanks that end in a prong or the sea. Then measure whether a
   network-growth erosion gathers a smooth flank into Hovius's spacing, in Python on the bare surface. Neither the stand-in nor the
   engine's own erosion does today (section 4). Such an erosion is stream power with hillslope diffusion over many steps, with a
   router that does not cut D8 lines. If it does, the bare flanks' comb is CB-8's and CB-6 can be judged on the folded flanks. That
   split changes Ruling KS (e), so it is the owner's.
3. **The contour look** is not changed by width or by the envelope. All folds take their direction from one smooth strike field.
   Erosion brings coherence into the real range on every world (0.28-0.40 after the stand-in), as in the last round.

## 7. Reproduce

1. Harness dumps as `../causal-belts-cb6-shapes-2026-12-15/README.md` section 9: arm `c0+nf`, with the uncommitted `"nf" =>
   p.tect.belt_folds = false,` line. Worlds `region3200,region1600`, seeds `12345,31337,4242,71077345,483920`.
2. `MBS_DL=<tiles> python bare.py fetch`, then `python bare.py make <real dir>`, `python hov.py lines <real dir>`, `python hov.py real <real dir>`
   and `python crest.py <real dir>`. The automatic lines are saved in `results/bare_lines.json`; copy it into `<real dir>` to reuse them.
3. With `CB5_FIELDS` and `CB5_OUT` set: `python cb6f.py <stem> none none+env new new_1 new+env new+env_1 new+wide new+wide_1
   new+env+wide new+env+wide_1` (round 1), then `none+lic none+licw new+wide+lic new+wide+lic_1 new+wide+licw new+wide+licw_1`
   (round 2), then `none new new+wide+lic new+wide+lic_1 none+lic` on the held-out seeds. Finally `python finished.py <stem>...`.
4. `python table.py pool|flanks|worlds <jsonl>...` and `python sheet.py real <real dir>` or `python sheet.py <stem> <arm>... [--at y,x]`.

Python 3.11 with numpy, scipy, numba and Pillow (`py -3.11` here; the default 3.13 has no numba). The scripts of
`../causal-belts-cb6-shapes-2026-12-15/` and the folders it imports are used as committed, not copied.

## 8. Sources

- Hovius 1996, *Regular spacing of drainage outlets from linear mountain belts*, Basin Research 8:29-44 (search summaries: "average
  spacing ratios" of 1.91-2.23; half-width from the mountain front to the main drainage divide; the Nepal Himalaya an exception).
  Talling et al. 1997, Basin Research 9 (search summary: the same half-width).
- Wheeler 1980 and the fold constants: study section 11.10.
- Elevation in the windows and sheets: Terrain Tiles on AWS (SRTM, GMTED2010 and 3DEP courtesy of the U.S. Geological Survey; ETOPO1
  courtesy of NOAA; EU-DEM produced using Copernicus data funded by the European Union; Austria DGM CC BY 3.0 AT; Canada under the
  Open Government Licence - Canada), as the study credits them.

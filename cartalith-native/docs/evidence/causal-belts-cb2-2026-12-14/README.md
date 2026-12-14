# CB-2 of the causal belt pipeline: the envelope in metres (2026-12-14)

Owner Rulings KK, KM and KN; `MOUNTAIN_BELT_REALISM_STUDY.md` section 11 (stage 3 in section 11.1, the quantities in
section 11.2, the ends and coasts in section 11.4, the bars in section 11.5, CB-2's row in section 11.7). Arms:
**f1** = BR-3's belts through Ruling KF's gate (the app today); **c0 before** = f1 with `tect.belt_causal` at
`df7a8d8c` (CB-0 and CB-1); **CB-2** = the same switch on this tree. The switch stays **off at both boundaries**
(Ruling KM O4), so no world the app makes moves.

## 1. What was built

All of it runs only with `tect.belt_causal` on and BR-2's zones drawn.

- **Margin lines** (`cartalith_terrain::planet_window::planet_margins`, `pair_margins`, `PairOnPlanet`): each plate pair's
  boundary on the planet's 512 x 256 grid, its length `L_s` (edge count times the cell times pi/4, the Cauchy-Crofton
  mean for a curve on a square grid) and its junctions (corners where three plates meet). Windows and world maps both
  read it, so a margin has one length in every map of a seed.
- **The envelope `E` in metres** (`cartalith_terrain::belt::causal_sections`, `MarginLine`, `Causal`): per margin,
  the summit is the peak law at the margin's own convergence and `L_s` (`peak_from_energy` or its Earth fit, never
  the map's width), the crest aims at `SUMMIT_CREST_SHARE` (0.57) of it, and then, per margin cell:
  - an along-strike culmination: value noise on a 150 km planet lattice, `1 + 0.69 (1/2 - n)` (`culmination`,
    `CULMINATION_KM`, `CULMINATION_DEPTH`);
  - the section bounded by 300 km and a third of `L_s` (`SECTION_MAX_KM`, `SECTION_LENGTH_SHARE`): where the
    crest's own wedge would be wider, the crest is lowered to fit (`section_width_km`);
  - the ends: the crest plunges to zero over the section's width at a junction and where the pair's boundary stops
    being collision or ocean-continent (`mean_within`'s share of margin-typed boundary cells);
  - the coast: a collision cell under the sea in `S0` keeps the crest only as far as land lies within its section
    (an ocean-continent margin keeps it).
  The sections then go through BR-2's profile and blur as before; the crest is no longer normalised to the map's
  strongest margin.
- **The join** (`belt::join_envelope`, `belt::ground_under`, `belt::sea_of`; the engine's `tectonic_substrate`): `S0`
  is `compute_height` without the belt, normalised; each land cell of `S0` takes `E` on top at `(1 - c0) / peak_m`
  field units a metre (the scale the finished world reads metres at), standing on `S0` with the stamps under the
  drawn zones taken off; sea cells keep their value unless they are the core and the crest lifts them above the coast.
  The KF gate still reads BR-2's sections (CB-4 replaces it).
- **Harness**: `mrb_belts` prints each margin line (`MRB ... margin a-b upper u: v, L_s, summit, crest, mean crest,
  cells`), dumps `.env.f32` and the frame, and has a `region3200h` world (the 3 200 km window on 1 024 cells, run
  only when named) for CB-C4 (a).

**Found while measuring, fixed here.** The first build added `E` on `S0` as it was. On 3 200 km 12345 a stretch of
the 7-12 margin that the tracer typed as arc kept its subduction stamp in `S0`, and its trench ran down the crest:
the height stood 1.7 km below the envelope along the suture (a row across it read `h - E` from +5 064 m to -1 710 m in
40 km). `ground_under` now takes the stamps off under the drawn zones (ramped over `SMOOTH_KM`); the same row reads
+1 071 to +3 762 m with no dip. A world map first read its lengths on its own 2 048-cell grid (7 377 km against the
windows' 7 746 km for one pair); it now reads the planet grid like the windows.

**Not done here, by the brief.** The levelling did not move (CB-3). Section 11.2 item 1 also says the world's unit
anchor `peak_m` "is taken at the planet's width"; `derived_peak_m` still reads the map's width. That anchor scales all
land, not only belts, so it goes with the levelling to CB-3.

## 2. Constants and their sources

| Constant | Value | Source |
|---|---|---|
| `SUMMIT_CREST_SHARE` | 0.57 | Measured on the study's six DEM windows (`tools/cb2_real.py`, `bars/real_crest_and_strike.json`): 5 km-smoothed crest within 50 km of each belt line over the 99.9th percentile there. Median 0.567, range 0.504 (Valley and Ridge) to 0.707 (Himalaya). At 25 km: 0.531; at 100 km: 0.688. The study's starting value was "about 0.6" |
| `CULMINATION_KM` | 150 | Measured, same script: the first zero of the crest line's autocorrelation, median 145 km (80-190 km, 8 lines); the model's lattice that gives it, 150 km (model 140 km) |
| `CULMINATION_DEPTH` | 0.69 | Measured, same script: the crest line's p10 / p90, median 0.713 (0.439-0.817); the depth that gives the model that median, 0.688 |
| `SECTION_MAX_KM` | 300 | The study's section 1.2 table (Fars and the Himalaya "250-300 km wide"). Secondary; its primary sources were not opened, so it is labelled a judgement standing on section 11.2's target |
| `SECTION_LENGTH_SHARE` | 1/3 | The design's own words ("bounded ... by a third of `L_s`"). Labelled judgement |

## 3. The switch-off arm is bit-identical

`mrb_belts` f1 height dumps at `df7a8d8c` and on this tree: 11 of 11 byte-equal (3 200 km five seeds, 800 km 123456,
the planet five seeds), read on the tree before the last two fixes, which sit inside the switch's branch. On the
final tree, `coast_detail` digests for k1 and f1: section 7. The engine test `belt_causal_draws_each_margins_own_crest`
checks the switch off draws no envelope; CB-0's `belt_causal_moves_only_belts_drawn_in_zones` still holds Classic
worlds identical.

## 4. Bars (f1 / c0 before / CB-2)

3 200 km seeds in the order 12345, 31337, 4242, 71077345, 810621; planet the same five; 800 km 123456. Scripts in
`tools/` and in the earlier evidence folders; outputs in `bars/`.

| Bar (band) | f1 | c0 before | CB-2 |
|---|---|---|---|
| **CB-S1** section, toe to back foot (150-300 km median, 4 of 5) | 502 567 645 441 448 (0/5); 800: 241; planet 411 333 333 411 411 | the same (zones unchanged) | **248 52 302 328 259 (2/5)**; 800: 191; planet 274 254 274 294 274 (5/5) |
| **CB-S2** crest over summits, finished height (0.5-0.7) | 0.88 0.49 0.73 0.87 0.89 (0/5); 800: 0.72 | 0.87 0.47 0.70 0.86 0.88 | **0.74 0.25 0.83 0.88 0.86 (0/5)**; 800: 0.84; planet 0.64 0.93 0.43 0.69 0.86 (2/5) |
| the same on `E` alone | - | - | 0.53 0.22 0.60 0.77 0.62 (3/5); 800: 0.67; planet 0.42 0.77 0.44 0.50 0.71 (1/5) |
| **B6** width at half relief (90-220 km), pooled collision | 180; 800: 288; planet 176 | 175; 288; 176 | 156; 262; 157 |
| **B7** slope (at most 55 m/km; real 8-52) | 64; 800: 73; planet 34 | 63; 70; 32 | **93**; 85; 55 |
| B6, B7 on `E` alone | - | - | 138 km, 24 m/km; 800: 129, 51; planet 137, 42 |
| **B10** planet land within 60 deg above 2 km (4-8 %) | 7.4 6.4 3.9 6.9 5.5 (4/5) | 7.3 6.3 3.7 6.8 5.4 | **17.2 7.1 4.6 17.0 7.8 (3/5)** |
| **B10** above 4 km (at most 3 %) | 3.0 4.5 1.6 3.3 3.9 (2/5) | 2.8 4.2 1.3 2.9 3.7 | **5.0 4.4 1.7 6.3 3.8 (1/5)** |
| **B11** largest body above 2 km (at most 6 M km^2 and 8 000 km) | 7.8/16 040, 3.0/7 236, 3.9/12 820, 9.7/15 490, 8.7/20 280 (1/5) | about the same | **28.6/27 070, 3.4/6 047, 3.9/13 680, 26.3/21 410, 11.9/16 780 (1/5)** |
| **B11** bodies of 0.25 M km^2 or more (at least 3) | 4 3 3 2 1 (3/5) | 4 3 3 2 1 | 4 3 3 2 2 (3/5) |
| **CB-C2 (a)** planet, Spearman rho of convergence against mean crest (at least 0.7) | - | - | **0.37 0.80 0.52 0.14 0.80 (2/5)**; against the crest aim, 0.89-1.00 |
| **CB-C4 (a)** `E` at 1 024 and 2 048 cells, matched km (at most 25 m RMS) | - | - | **115 82 86 132 90 m (0/5)**; means within 12 m |
| **CB-C4 (b)** summit and `L_s` across maps | - | - | `L_s` equal on every shared pair (windows at 800, 3 200 and 3 200 on 1 024 cells, and the planet); summit and `v` bit-equal between windows; the planet's `v` differs in the third decimal (its plates are relaxed on its own grid, before this lane), summits by at most 33 m |
| **B13a** land share (within 0.005 of f1) | - | 5/5 | +0.0002 +0.0007 -0.0008 -0.0003 -0.0025 (5/5); 800 -0.0015; planet within 0.0008 |
| Coast D (Earth 1.01-1.27, BR-1's README) | 1.172 1.135 1.209 1.114 1.233; 800: 1.134 | 1.171 1.131 1.207 1.108 1.230 | 1.189 1.225 1.232 1.141 1.243 (5/5 in range); 800: 1.135 |
| B1 fold coherence (0.10-0.45, 4 of 5) | 0.33 0.35 0.39 0.56 0.44 (4/5) | 0.47 0.41 0.54 0.71 0.60 (1/5) | 0.58 0.35 0.53 0.66 0.60 (1/5) |
| B2 crests per 50 km (3-6) | 3 3 3 3 3 | 3 4 3 3 4 | 4 4 3 3 4 (5/5) |
| B3 ridge p90 (35-70 km) | 58 38 94 95 74 (2/5) | 60 42 105 89 62 (3/5) | 80 38 56 70 59 (4/5) |
| B4 ridge ends per 100 km (6-12) | 8.8 11.1 5.6 5.5 7.5 (3/5) | 8.7 11.0 5.3 5.7 7.7 (3/5) | 6.0 12.3 7.9 6.9 8.7 (4/5) |
| B5 crest spacing (5-12 km) | 9.4 9.4 10.9 12.5 9.4 (4/5) | 9.4 7.8 9.4 10.9 9.4 (5/5) | 9.4 7.8 9.4 9.4 9.4 (5/5) |
| LB-B4 fold spacing over the member (20-35) | 27/52 | 39/50 | 20/28 (the fold belts are narrower: 696-2 502 fold cells against 2 306-4 926) |
| Closed basins over 25 km^2 in the belt | 24 61 41 54 13 (193) | 2 7 9 1 5 (24) | 2 6 9 6 5 (28); 800: 3, 2, 2 |
| **CB-T** time (at most 1.5 times f1) | - | 0.97-1.02 | section 6 |

**What fails, and why.**

1. **CB-S2 on the finished height, B7, B10 and B11: the ground under the belt is not levelled.** `E` alone is
   inside its bars at 3 200 km (B6 138 km, B7 24 m/km; CB-S2 3 of 5). The finished height is `E` on `S0`, and `S0` is
   normalised on its own range: with no belt in it, the land the old belt used to compress spans the whole range. On
   the planet, 12345 with the hypsometry remap off reads the land away from every belt at median 877 m (f1) against
   1 773 m (CB-2), p90 1 915 against 3 811 m (`c0+nh`, `f1+nh`, run alone for this). The remap then pulls the median
   down but keeps the tail: B10 at 2 km doubles on 12345 and 71077345, and their largest body above 2 km joins up
   (28.6 and 26.3 M km^2). Under the belts the same ground stands 1.2-4.7 km below the finished surface (median of
   `h - E` where `E` > 1 km: 1 601 1 247 4 018 1 688 2 911 m at 3 200 km, 579 m at 800 km, 1 514-4 735 m on the
   planet), which is where B7's 93 m/km comes from. Section 11.1 fits the remap on the belt-free land before `E`
   joins; that is CB-3.
2. **CB-S1 on 31337 (52 km) and the windows' plunges.** The ruler's stations are collision-typed cells, and on
   31337 those are the 8-13 margin's (562 cells; the 3-8 margin, mean crest 3 103 m, is typed ocean-continent). Its
   crest averages 120 m against an aim of 3 516 m: the window's boundary is island arc on 51 % of its cells and
   collision on 9 %, and the type-end and coast plunges take the crest down (mean factors 0.22 and 0.49, read with a
   diagnostic print not kept in the tree). The windows' boundary types change at the cell scale along a coast (BR-1's
   `window_crust`; section 11.2 names it: "which stretch of a margin is a collision is not yet a function of the
   planet alone"), so the type-end factor read 0.22-0.73 on four of the six window margins printed (31337, 12345),
   where the planet's margins (12345, 71077345) read 1.00. 4242 (302 km) and 71077345 (328 km) are just over the
   band.
3. **CB-C2 (a) on the planet (2 of 5).** The crest aims rank with convergence (rho 0.89-1.00); the means after the
   plunges do not, because the plunges depend on where a margin meets the coast and its junctions, not on its speed.
4. **CB-C4 (a) (0 of 5).** The two grids' frames differ by up to 1 km in y (`window_plates`, before this lane), and
   every cell-quantised step (the margin cells, the chamfer distance, the type share) moves `E` by its slope times a
   cell; 82-132 m RMS against 25.
5. **B1** stays at CB-0's level (1 of 5): the folds alone are too orderly (CB-0's finding; CB-6 and CB-8).

## 5. The frames (x1, x4, x16), opened

`sheets/`: f1 | c0 before | CB-2, rows x1, x4, x16, for the five 3 200 km seeds, 800 km 123456 and the planet 12345
and 4242; `sheet_3200km_x1_all_seeds.jpg` the five at x1. Opened and judged:

- **3 200 km.** The belts are narrower, with a single crest and plains either side (4242 and 810621 read closest to a
  real belt of any arm; 12345's crest is about half f1's width). No trench in the crest after the fix above. Where a
  margin plunges at its ends or at a coast the belt goes: 12345's southern block and its two south-east arc islands
  shrink, 31337's northern snowfield is gone. **Worse, not Ruling KN's:** on 31337 at x1 a band of high bare land
  stands along the window's north edge where f1 had olive lowland (the unlevelled `S0`, section 4 item 1), and at x4
  the south-west arm's tip breaks into parallel strips of land along the fold axes where the crest plunges into the
  sea (a drowned-fold coast; the coast D rises 1.135 -> 1.225 there, still inside Earth's range).
- **800 km 123456.** The crest is higher (its own margin's summit, no longer the 800 km width factor): mean crest
  4 718 m against 2 496 m, and wider snowfields at x4 and x16, smooth inside (Ruling KN).
- **Planet.** 12345: the ridge is wider, with long smooth grey flanks at x4 and x16 where f1 had a crisp ridge on
  desert (the flanks have no gullies, Ruling KN; their height is item 1). 4242 barely moves.

## 6. Time (CB-T)

`coast_detail` with `f1;c0` interleaved five times, harness alone after the other measurements (`harness/time_*.txt`).
Generation in ms, median (min..max) of five:

| World | f1 | CB-2 | CB-2 / f1 |
|---|---|---|---|
| 3 200 km 12345 | 7 137 (6 812..8 497) | 6 552 (6 496..8 016) | 0.92 |
| 3 200 km 4242 | 6 869 (6 820..7 039) | 6 615 (6 055..6 631) | 0.96 |
| 800 km 123456 | 7 305 (7 267..8 021) | 7 389 (7 254..7 537) | 1.01 |
| planet 123456 | 9 075 (5 436..9 381) | 9 494 (6 236..9 855) | 1.05 |

The bar (at most 1.5) passes. The planet-grid margins (a 512 x 256 plate map and its pairs), the second
`compute_height` for the ground and the envelope's sections cost nothing measurable beside the windows' own work.

## 7. Identity on the final tree

| Harness | Worlds | Result |
|---|---|---|
| `coast_detail` digests, arms k1 and f1, built at `df7a8d8c` and on the final tree | 800 km, 3 200 km and the planet, seeds 12345, 4242, 71077345 | 18 of 18 equal (`identity/base_coast.txt`, `identity/cb2_coast.txt`) |
| `mrb_belts` f1 height dumps, sha256 | 3 200 km five seeds, 800 km 123456, the planet five seeds | 11 of 11 equal (`identity/f1_height_sha.txt`; the CB-2 side from the run before the last two fixes, which sit inside the switch's branch) |

## 8. Named mutants

`tools/mutants.py`, run alone after the measurements (`mutants.log`): exact-literal replacement asserted once, the
guarding test run, the bytes restored in `finally`, a build error never counted as a kill.

| Mutant | Guard | Result |
|---|---|---|
| `no_share` (the crest aim at the whole summit) | `belt::a_margin_reads_its_own_summit_not_the_maps` | KILLED |
| `no_length` (the law sees no length) | the same | KILLED |
| `max_400` (`SECTION_MAX_KM` 400) | `belt::a_section_is_no_wider_than_300_km_or_a_third_of_its_margin` | KILLED |
| `length_half` (`SECTION_LENGTH_SHARE` 1/2) | the same | KILLED |
| `junction_whole` (no plunge at a junction) | `belt::a_crest_plunges_at_a_junction_and_where_the_margin_ends` | KILLED |
| `type_end_whole` (no plunge at a type end) | the same | KILLED |
| `coast_ignored` (no coast plunge) | `belt::a_collision_plunges_out_to_sea_and_an_arc_does_not` | KILLED |
| `culmination_biased` (mean 1.345) | `belt::the_culmination_has_mean_one_and_no_seam` | KILLED |
| `culmination_seam` (no wrap at the date line) | the same | KILLED |
| `metre_unscaled` (a metre as `1 / peak_m`) | `belt::the_envelope_joins_in_metres_and_keeps_the_sea` | KILLED |
| `core_always` (every core cell rises out of the sea) | the same | KILLED |
| `stands_on_raw0` (the envelope on `S0`, not the ground) | the same | KILLED |
| `ground_kept` (`ground_under` keeps the stamps) | `belt::the_ground_under_a_belt_loses_its_stamps_and_nothing_else` | KILLED |
| `no_crofton` (lengths without pi/4) | `planet_window::a_pair_is_measured_by_its_edges_and_ends_at_its_junctions` | KILLED |
| `no_junction` (four plates to make a junction) | the same | KILLED |
| `causal_not_passed` (`causal: None` in the engine) | engine `belt_causal_draws_each_margins_own_crest` | KILLED |
| `world_own_grid` (a world map's lengths on its own grid) | the same | KILLED |
| `ground_unused` (the engine passes `oro`, not the ground, to `compute_height`) | the same | **SURVIVED** |
| `summit_fit_swapped` (the two peak fits swapped) | the same | KILLED |
| `causal_unfiltered` (CB-0's filter dropped) | engine `belt_causal_moves_only_belts_drawn_in_zones` | KILLED |
| `zone_not_passed` (CB-0's zones not passed) | the same | KILLED |

20 of 21 red. The tree's diff after the run equalled the diff before it. **`ground_unused` survives**: the engine's
small test window has no stamp under a drawn zone that the test reads, so nothing at the engine level checks that the
ground reaches `compute_height`; `ground_under` itself and the join's use of it are guarded (`ground_kept`,
`stands_on_raw0`), and the 3 200 km 12345 frames and section 1's row show the wiring working. An engine-level guard
needs a world with an arc-typed stretch under a collision zone; not added here.

## 9. Reproduce

With a scratch `APPDATA`, `LOCALAPPDATA` and `CARTALITH_CONFIG_PATH`:

```
MRB_WORLDS=region3200 MRB_SEEDS=12345,31337,4242,810621,71077345 MRB_ARMS="f1;c0" MRB_FIELDS=<f> MRB_OUT=<fr> \
  MRB_FRAME_SEEDS=12345,31337,4242,810621,71077345 cargo test --release -p cartalith-godot --test mrb_belts \
  measure_multi_ridge_belts -- --ignored --nocapture
(the same with MRB_WORLDS=region800 MRB_SEEDS=123456, world40k with the five seeds, and region3200h for CB-C4 (a))
python -I tools/cb2_measure.py <fields> <out.json>          # CB-S1, CB-S2, B10, B11, land
python -I tools/cb2_lines.py <harness logs>                 # CB-C2 (a), CB-C4 (b)
python -I tools/cb2_window.py <fields 2048> <fields 1024> 12345 31337 4242 810621 71077345   # CB-C4 (a)
python -I ../mountain-belt-br2-2026-12-13/tools/br2_measure.py <fields> <out.json>          # B6, B7
python -I ../mountain-belt-br3-2026-12-14/tools/br3_measure.py <fields> <out.json>          # B1-B5, LB-B4
python -I ../causal-belts-cb0-2026-12-14/tools/br4_measure.py <fields> <out.json> region    # basins, rivers
python -I ../br1-coast-detail-2026-12-13/tools/coast_metrics.py port <fields> <out.json>   # coast D
python -I tools/cb2_sheets.py <before root> <after root> sheets
python -I tools/cb2_real.py <dir of real_<name>.npy> <out.json>   # the constants (the study's make_windows.py first)
```

`E` alone for B6 and B7: a dump whose height is `sea + E / mpu` (section 4's row), made from the `.env.f32` dumps.

# Ruling IC item 8: the peak law re-fitted for taller default mountains, 2026-11-28

Harness: `cartalith-godot`'s `peak_refit_harness::measure_peak_refit` (ignored; `cargo test --release -p cartalith-godot --lib -- --ignored peak_refit_harness --nocapture --test-threads=1`, `PEAK_FRAMES=<dir>` writes the frames, `PEAK_E_ONLY=1` prints only the energies). The app's world (`params::defaults()`, CPU, 384 cells wide), six factions, eight seeds (the FH-R2 five plus Ruling GQ's 483920, 912345, 246371), at 800, 1 200, 2 400 and 40 075 km. Each world is generated twice at a typed peak: Ruling GQ's law ("before") and the re-fitted law ("after"). Raw rows: `harness_rows.txt`.

## Today's defaults (before), metres, seed mean (min-max)

| map | 800 km | 1 200 km | 2 400 km | planet |
|---|---|---|---|---|
| `peak_m` (the law) | 4 545 (3 910-5 244) | 4 797 (4 099-5 565) | 4 936 (4 203-5 743) | 5 145 (4 241-6 007) |
| highest point on the map | 6 787 | 6 948 | 8 552 | 8 563 |
| mean land elevation | 1 940 | 2 038 | 2 067 | 2 085 |

`peak_m` is the metres-per-unit scale (the land range's 1.0), so it is the range crest. The highest point exceeds it because `tect.high_ceiling` lets cones on high ground rise above 1. Collision energy E ranges from 1.75 to 3.34 cm/yr over these worlds.

## Target and its source

A labelled judgement. Range crests by map width: **5.5 km at 800 km, 5.9 km at 1 200 km, 6.1 km at 2 400 km, 6.5 km on the planet**, for the seed mean.

- For 800 and 1 200 km, the summit of the ranges a map that size holds: Elbrus 5 642 m (Caucasus, about 1 100 km long) and Denali 6 190 m (Alaska Range). These heights are recalled from the standard references and still need confirming.
- 2 400 km and the planet are held below Aconcagua (6 961 m) and Everest (8 849 m) by a measured bar. The first fit went to Earth summits (5.5 / 6.2 / 7.0 / 8.0 km, constants 1.66 / 1.5 / 875). It put 45 % of a 2 400 km world's land below 0 C (21 % before) and a planet's mean land temperature at -10 C (-3 C before). Its seed means were 5 366 / 6 191 / 7 255 / 7 824 m, with T<0 at 26.0 / 33.5 / 44.8 / 66.9 % and glacier at 4.2 / 6.9 / 11.6 / 16.5 %.
- The reason is that `peak_m` scales ALL land, not only the crests. Mean land elevation is already about 2 km here (Earth's is about 840 m).
- Bar: land below 0 C rises by about ten points at most at any width. Measured: +8.1, +9.7, +11.3 and +8.9.

## Constants

| | Ruling GQ (before) | Ruling IC item 8 (after) |
|---|---|---|
| `PEAK_SCALE_CM` | 3.8 | 2.48 |
| `PEAK_SHAPE` | 1.25 | 1.5 |
| `PEAK_SIZE_KM` | 400 | 450 |

`PEAK_BASE_M` 2 000, `PEAK_RANGE_M` 7 000 and `PEAK_CM_PER_UNIT` 2 are unchanged. Law anchors, for a continent-wide map: 0.5 cm/yr gives 2.6 km, 1 cm/yr 3.6 km, 5 cm/yr 8.6 km (near the Himalaya), and the curve saturates at 9 km. The fit is an rms of 43 m on the four seed means, from a grid search over scale, shape and width with the shape capped at 1.5. Frame: `fit.png` (solid is the new law, dashed GQ's, dots the eight seeds, x the targets).

## Before and after: seed means over eight seeds

| width | arm | peak | top | mean_elev | land% | T<0% | glacier% | glac_cells | rivers | river_cells | lake_cells | lakes | settlements | T_mean | rain |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 800 | before | 4545 (3910-5244) | 6787 (5110-9278) | 1940 | 71.81 | 18.60 | 3.32 | 2345 | 555 | 16313 | 2718 | 17 | 31 | 8.53 | 0.3368 |
| 800 | after | 5472 (4600-6356) | 7780 (5651-10711) | 2315 | 71.79 | 26.71 | 4.33 | 3012 | 555 | 16290 | 2783 | 15 | 30 | 6.10 | 0.3355 |
| 1200 | before | 4797 (4099-5565) | 6948 (5180-8803) | 2038 | 71.77 | 20.68 | 4.81 | 3346 | 825 | 11285 | 2491 | 14 | 32 | 7.90 | 0.3373 |
| 1200 | after | 5887 (4911-6877) | 8056 (6283-10468) | 2478 | 71.76 | 30.40 | 6.50 | 4481 | 832 | 11272 | 2462 | 14 | 32 | 5.03 | 0.3334 |
| 2400 | before | 4936 (4203-5743) | 8552 (7413-9879) | 2067 | 71.65 | 21.35 | 6.88 | 4742 | 1840 | 5557 | 2485 | 11 | 33 | 7.71 | 0.3441 |
| 2400 | after | 6157 (5113-7216) | 9592 (6722-11732) | 2561 | 71.64 | 32.60 | 9.86 | 6766 | 1860 | 5508 | 2484 | 11 | 32 | 4.50 | 0.3392 |
| 40075 | before | 5145 (4241-6007) | 8563 (4984-10858) | 2085 | 68.70 | 50.33 | 11.60 | 6550 | 7812 | 9019 | 6782 | 10 | 31 | -3.20 | 0.3498 |
| 40075 | after | 6444 (5178-7529) | 9144 (5808-13696) | 2593 | 68.69 | 59.20 | 15.26 | 8488 | 7797 | 9016 | 6772 | 10 | 28 | -6.50 | 0.3497 |

Columns: `peak` is `peak_m`; `top` is the highest point; `mean_elev` is the mean land elevation in metres; `T<0%` is land below 0 C (the snow proxy); `glacier%` is land with `render::build_glacier_potential` over 0.5. `rivers` counts the traced river polylines; `river_cells` comes from `river_mask`. `lake_cells` and `lakes` count `water_bodies == 2`, as cells and as 4-connected components. `T_mean` and `rain` are land means.

Reading:
- Land share, rivers, river cells and lakes barely move. The height field is the same normalised field, and the peak only scales metres.
- Snow and glacier grow, and the land's mean temperature falls by 2.4 to 3.3 C.
- Settlements are unchanged at 800 to 2 400 km. On the planet the mean falls from 31 to 28 (seeds 12345 and 246371: 32 to 27).
- The highest point exceeds 10 km on some worlds before and after alike. The planet's maximum went from 10.9 to 13.7 km. These are cones under `tect.high_ceiling`, not the law.

## Frames (looked at)

- `fit.png`: the law curves and the eight seeds.
- `483920_800_before_after.png`: the 800 km world. After the re-fit the main range has a snow crest; before, it had a snow patch at its east end.
- `483920_2400_before_after.png`: the 2 400 km world. After the re-fit a plateau east of the gulf and the range's south flank go below 0 C. This is the "all land rises" effect behind the bar.

Each frame is a harness look, not the app's render. It is coloured by metres on one fixed ramp: white for land below 0 C, pale blue for glacier potential, blue for order-3+ rivers, red for settlements.

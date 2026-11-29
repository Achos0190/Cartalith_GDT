# Ruling IE: Earth-summit peaks, the climate base, the cone cap (2026-11-29)

Harness: `cartalith-godot`'s `peak_refit_harness::measure_peak_refit` (ignored; `cargo test --release -p cartalith-godot --lib -- --ignored peak_refit_harness --nocapture --test-threads=1`, `PEAK_FRAMES=<dir>` writes the frames). The app's world (`params::defaults()`, CPU, 384 cells wide), six factions, eight seeds (12345, 314159, 404, 707, 24601, 483920, 912345, 246371) at 800, 1 200, 2 400 and 40 075 km. Each world is generated twice: **before** with `peak_earth` off (the app before this ruling: Ruling IC item 8's law, cones up to twice `peak_m`) and **after** with it on (the Earth-summit law and the cone cap). Raw rows: `harness_rows.txt`.

## What changed

- **Peak law** (`cartalith_engine::derived_peak_m`): with `peak_earth` on it uses `peak_from_energy_earth`, `2000 + 7000 (1 - e^(-(E/1.66)^1.5)) (1 - e^(-W/875))` m (`EARTH_PEAK_SCALE_CM` 1.66, `PEAK_SHAPE` 1.5, `EARTH_PEAK_SIZE_KM` 875), the Earth-summit fit of `../peak-refit-2026-11-28/REPORT.md`. Off: Ruling IC item 8's 2.48 / 1.5 / 450, unchanged.
- **Cone cap** (`cartalith_terrain::orogen::EARTH_CONE_HEADROOM` 0.3, `high_ceiling_top_with`): with `peak_earth` and `tect.high_ceiling` on, H2's smooth top saturates toward `1 + 0.3 (1 - sea)`, so 1.3x `peak_m`, instead of twice it.
- **Climate base: no code change, by measurement.** Temperature is already absolute metres times a fixed lapse: `t_sea(lat) - lapse_rate * g * (h - sea) * peak_m / (1 - sea) / 1000` (`cartalith_climate::compute_temperature`, the same expression in `compute_temp_into`, `build_weather_grid`, `current_wind_field`; `lapse_rate` 6.5 C/km, `g` 1, `t_sea` from `pole_temp` -25 and `equator_temp` 30 through `clim_effective_equator_temp`). So the same height at the same latitude is exactly as warm as before; only land that rose gets colder. The sea-level base re-fit the brief suggested was fitted to the lowland-band bars below and came out at 0.0 C (every band within its tolerance unchanged), so none was added.

## Seed means, before and after

`top` is the highest point (min-max over seeds), `ratio` top / `peak_m` (min-max), `mean_elev` / `median` land metres, `land` % of cells, `T<0` % land below 0 C, `glacier` % land with `render::build_glacier_potential` > 0.5, `rivers` traced polylines, `river_cells` from `river_mask`, `lake_cells` / `lakes` from `water_bodies == 2`, `T_mean` / `rain_mean` land means. `T500` / `T1000`: mean temperature of land below 500 m / 1 000 m (absolute bands). `same500` / `same1000`: the after arm's temperature over the cells that were below 500 m / 1 000 m in the before arm. `F1000` / `F3000`: frozen (below 0 C) share of land below 1 000 m / above 3 000 m. `hyps`: land share per 1 km band.

| km | arm | n | peak | top | ratio | mean_elev | median | land | T<0 | glacier | rivers | river_cells | lake_cells | lakes | settlements | T_mean | rain_mean | T500 | T1000 | same500 | same1000 | F1000 | F3000 | hyps 0-1/1-2/2-3/3-4/4-5/5+ km % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 800 | before | 8 | 5472 | 7780 (5.65e+03-1.07e+04) | 1.416 (1.19-1.69) | 2315 | 2397 | 71.79 | 26.71 | 4.33 | 555 | 16290 | 2783 | 15.25 | 30.25 | 6.10 | 0.335 | 20.19 | 18.75 | 20.19 | 18.75 | 0.00 | 52.83 | 15.9/22.1/33.4/21.8/5.2/1.7 |
| 800 | after | 8 | 5366 | 6671 (5.74e+03-7.62e+03) | 1.243 (1.14-1.3) | 2272 | 2355 | 71.79 | 25.98 | 4.18 | 554 | 16320 | 2769 | 15.00 | 30.62 | 6.37 | 0.336 | 20.17 | 18.72 | 20.21 | 18.79 | 0.00 | 54.23 | 16.1/22.7/34.9/20.2/4.8/1.3 |
| 1200 | before | 8 | 5887 | 8056 (6.28e+03-1.05e+04) | 1.376 (1.06-1.72) | 2478 | 2583 | 71.76 | 30.40 | 6.50 | 832 | 11272 | 2462 | 13.50 | 31.50 | 5.03 | 0.333 | 20.28 | 18.85 | 20.28 | 18.85 | 0.00 | 54.98 | 15.0/19.2/29.4/26.9/6.9/2.5 |
| 1200 | after | 8 | 6191 | 7582 (6.53e+03-8.39e+03) | 1.228 (1.04-1.3) | 2603 | 2719 | 71.75 | 33.52 | 6.92 | 834 | 11232 | 2459 | 13.50 | 33.50 | 4.22 | 0.332 | 20.28 | 18.85 | 20.21 | 18.71 | 0.00 | 58.07 | 14.4/17.2/26.8/29.5/8.8/3.3 |
| 2400 | before | 8 | 6157 | 9592 (6.72e+03-1.17e+04) | 1.582 (1.06-2) | 2561 | 2692 | 71.64 | 32.60 | 9.86 | 1860 | 5508 | 2484 | 10.75 | 32.50 | 4.50 | 0.339 | 20.19 | 18.82 | 20.19 | 18.82 | 0.00 | 57.11 | 15.0/17.7/26.6/29.2/8.6/2.9 |
| 2400 | after | 8 | 7255 | 9164 (8e+03-1e+04) | 1.265 (1.07-1.3) | 3008 | 3172 | 71.66 | 44.77 | 11.63 | 1880 | 5545 | 2529 | 10.88 | 33.00 | 1.60 | 0.332 | 20.24 | 18.84 | 19.94 | 18.32 | 0.00 | 68.66 | 13.3/12.5/20.7/26.5/19.5/7.6 |
| 40075 | before | 8 | 6444 | 9144 (5.81e+03-1.37e+04) | 1.426 (1.04-2) | 2593 | 2699 | 68.69 | 59.20 | 15.26 | 7797 | 9016 | 6772 | 9.75 | 28.00 | -6.50 | 0.350 | 9.17 | 7.53 | 9.17 | 7.53 | 33.54 | 74.16 | 17.6/20.1/22.0/20.2/14.8/5.2 |
| 40075 | after | 8 | 7824 | 8705 (6.98e+03-1.06e+04) | 1.111 (1.02-1.3) | 3137 | 3278 | 68.68 | 66.85 | 16.50 | 7769 | 8996 | 6770 | 9.75 | 31.50 | -10.04 | 0.348 | 9.35 | 7.48 | 8.86 | 6.90 | 33.89 | 83.80 | 14.5/16.1/17.8/17.8/16.2/17.7 |

## The bars (after minus before; seed mean, per-seed min..max)

| km | dT500 | dT1000 | dsame500 | dsame1000 | dF1000 (pts) | dF3000 (pts) | dT_mean |
|---|---|---|---|---|---|---|---|
| 800 | -0.03 (-0.09..+0.03) | -0.04 (-0.13..+0.01) | +0.01 (-0.05..+0.07) | +0.03 (-0.09..+0.18) | +0.00 (+0.00..+0.00) | +1.40 (-2.07..+11.58) | +0.27 (-0.44..+1.38) |
| 1200 | +0.00 (-0.14..+0.11) | +0.00 (-0.23..+0.15) | -0.07 (-0.14..+0.01) | -0.15 (-0.33..+0.02) | +0.00 (+0.00..+0.00) | +3.10 (+0.14..+4.77) | -0.81 (-1.63..+0.19) |
| 2400 | +0.04 (-0.32..+0.27) | +0.02 (-0.51..+0.50) | -0.26 (-0.39..-0.14) | -0.50 (-0.75..-0.29) | +0.00 (+0.00..+0.00) | +11.54 (-2.95..+21.13) | -2.90 (-3.86..-2.17) |
| 40075 | +0.19 (-0.08..+1.23) | -0.05 (-1.39..+2.06) | -0.30 (-0.43..-0.20) | -0.63 (-0.82..-0.40) | +0.35 (-5.02..+4.80) | +9.64 (+0.16..+26.89) | -3.54 (-5.26..-2.87) |

| bar | 800 km | 1 200 km | 2 400 km | planet | verdict |
|---|---|---|---|---|---|
| mean T, land below 500 m, within +-0.5 C | -0.03 | +0.00 | +0.04 | +0.19 | held |
| mean T, land below 1 000 m, within +-0.5 C | -0.04 | +0.00 | +0.02 | -0.05 | held |
| frozen share below 1 000 m within +-2 points | 0.00 | 0.00 | 0.00 | +0.35 | held |
| frozen share above 3 000 m rises | +1.40 | +3.10 | +11.54 | +9.64 | held |
| planet mean land temperature (reported) | | | | -6.50 -> -10.04 C | reported |

Per seed, the planet's lowland bands spread more widely (-1.39..+2.06 C below 1 000 m, frozen -5.0..+4.8 points), because a planet's lowland is a small, latitude-mixed set; the seed means hold.

**What the bars do not say.** The same cells (`same500`, `same1000`) cool by 0.26-0.30 C (below 500 m) and 0.50-0.63 C (below 1 000 m) at 2 400 km and on the planet, because those cells rose with the peak; the land as a whole cools by 2.9 C at 2 400 km and 3.5 C on the planet, and 45 % / 67 % of it is below 0 C. That is land that is now high, not a colder climate: the mean land height is 3.0 km at 2 400 km and 3.1 km on the planet (Earth: about 0.84 km), so broad uplands at 2.5-3.5 km turn white (frame `483920_2400_before_after.png`, the plateau east of the gulf and the upland south of the range). Ruling IE item 2's `HEIGHT_DISTRIBUTION_SCOPE.md` is the fix for that; a climate term that warmed plateaus would contradict "cold at heights".

## Cone cap: highest point / `peak_m`

| map | before mean (min-max) | after mean (min-max) |
|---|---|---|
| 800 km | 1.416 (1.19-1.69) | 1.243 (1.14-1.30) |
| 1 200 km | 1.376 (1.06-1.72) | 1.228 (1.04-1.30) |
| 2 400 km | 1.582 (1.06-2.00) | 1.265 (1.07-1.30) |
| planet | 1.426 (1.04-2.00) | 1.111 (1.02-1.30) |

No world exceeds 1.30 after. Highest points: before up to 13.7 km (planet), after at most 10.6 km.

## What else moved

- `peak_m` (seed means): 5 472 / 5 887 / 6 157 / 6 444 m -> 5 366 / 6 191 / 7 255 / 7 824 m. The 800 km maps come down slightly (the Earth fit's 875 km width scale), the rest rise.
- Land share, rivers, river cells, lakes: within about 2 % everywhere (the height field is the same normalised field; only metres and the top tenth change).
- Settlements: 30.3 -> 30.6, 31.5 -> 33.5, 32.5 -> 33.0, 28.0 -> 31.5 (planet).
- Glacier: 4.3 -> 4.2, 6.5 -> 6.9, 9.9 -> 11.6, 15.3 -> 16.5 % of land.
- Rain: unchanged within 0.007.

## Frames (looked at)

Harness looks, not the app's render: land coloured by metres on one fixed ramp, white for land below 0 C, pale blue for glacier potential, blue for order-3+ rivers, red for settlements; left before, right after.
- `483920_800_before_after.png`: almost identical (peak 5 495 -> 5 410 m); the coast and lowland green unchanged.
- `483920_2400_before_after.png`: the range's snow widens, and a plateau east of the gulf and the upland south of the range go below 0 C; the lowland coast stays green.
- `246371_800_before_after.png`: the peak comes down (6 356 -> 5 858 m); the cones on the southern plain lose their tall white tops (ratio 1.69 -> 1.30).
- `246371_2400_before_after.png`: ridges and isolated highs whiten; the coastal lowlands and river plains are unchanged.

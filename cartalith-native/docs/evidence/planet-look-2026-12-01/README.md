# Planet look, render-only fixes (2026-12-01)

Evidence for the render-only options of `docs/evidence/planet-look-2026-11-30/README.md` §4 (C1 a, b, c; C3 a; C6) and for
Ruling IQ item 3 (`ramp_strength` on relief only). This file claims no status: `cartalith-native/docs/STATUS.md` ("Planet
look, render-only fixes") holds progress and `OUTSTANDING_WORK.md` what is left. Nothing generated moves: every change is an
appearance field, `0.0` in `js_reference()` (the goldens are untouched) and a no-op by control flow on a map whose cells are no
coarser than the 800 km / 2 048 anchor's (0.39 km), except the two colour stages named below.

## What was built

| Field (`TerrainAppearance`) | Item | What it does | Symbol |
|---|---|---|---|
| `land_grain_km` (1.0) | 1 | The land colour grain's four lattices draw the anchor's kilometre wavelengths (6.51, 8.33, 18.18 and 5.33 km) instead of Ruling FG's 20 km cap and its flat-ground fade. At the planet's fit they are sub-pixel and fade to their mean (Nyquist, 2.5 px) as before; zoomed to a region's ground scale they draw as a region's do | `grain_lattice_km`, `land_grain_at` |
| `zoom_detail_floor_km` (0.002) | 2 | The km zoom-detail law's lowland floor in normalised height per **kilometre**, the larger of it and the per-cell floor (Ruling FG bar B4). Unchanged at or below 0.77 km per cell | `zoom_detail_km_law`, `ZOOM_DETAIL_FLOOR_KM` |
| `snow_cell_spread` (1.0) | 3 | A coarse cell is a distribution of heights: snow weights are averaged over a 3-point Gauss-Hermite rule on the cell's temperature sd, taken from its relief (`snow_spread_c`), so a belt flank is partly snow. The term is `0` on a resolved cell | `snow_spread_c`, `material_weights_spread` |
| `land_data_tint` (1.0) | 4 | Where the noise lattices are sub-pixel (a world's fit) each material's ramp position follows the cell's own moisture and drainage. Weighted `1 - vis` of the grain, so it is `0` wherever the grain draws | `land_data_weight`, `land_data_shift` |
| `ramp_relief_only` (1.0) | IQ 3 | The default colour-relief ramp (`ramp_strength` 0.3) contributes its **brightness** at the pixel's height, not its colour: the biome's own colour scaled to the ramp's luma (clamped 0.6..1.8). Presets and edited ramps keep their colours | `ramp_luma_only`, `ramp_is_shipped_default` |

Item 5 (the LOD tile drop) is shell code: `viewport_host.gd` `_reconcile_lod_pending()` now counts a dropped chunk in
`_lod_redrops` and runs one `_update_lod()` while the count is under `LOD_REDROP_MAX` (2); it is erased when the chunk lands and
cleared with the world. Probe `_lodredrop_probe.tscn` (windowed): forces a drop on a live tile at rest and asserts it is live again
with the camera unmoved, and that a chunk the engine never answers is re-asked exactly twice. Its mutants, all killed:
`LOD_REDROP_MAX` 2 -> 0, the `_update_lod()` call removed (which is the pre-fix behaviour), the counter never advancing
(`logs/gd_mutants.txt`).

`ramp_off()` (the pinned tests' pre-Ruling-IC default) also zeroes the five new fields, so the pinned hashes keep their meaning.
The only pinned value that moved is the **fingerprint** column of `export_raster::adjust_census_tests`'s five rows (the fields
serialize); its note lists old -> new. `both_sdf_legs_move_both_consumer_paths` now runs with `land_grain_km` 0, because on a
128-cell, 800 km fixture the km-keyed lattices are a grid cell wide and fade on the screen raster, leaving no jitter for the biome leg
to widen.

## How it was measured

Same method as the findings (`planet-look-2026-11-30`): the real desktop shell, 1600 x 900, a scratch APPDATA and config, the lock
held, worlds made by the New World path (`bridge.generate(request, true)`, Classic plate counts, `use_gpu`), every frame after the
LOD queue drained. Before = the tree at `fb3e7828` (DLL `pl_dll_before`), after = the tree rebased on `b7488af6` with the five
fields on. Seeds 810621 (the owner's), 912345, 483920 and 51203 at 800, 2 400 and 40 075 km, 2 048 cells wide. Views: fit, x3.3,
x7.4 and x16.7 about the highest sampled land cell, x7.4 about a flat inland lowland, and the planet's lowland at 13.1x and 39.2x
(2.1 and 0.70 km per pixel, the ground scale of a 2 400 km and an 800 km map's fit). Tools in `tools/` (`pl_run.py` drives, `table.py`
and `lowcrop.py` measure with the findings' `richness.py`, `run_probe.py` and `mut_gd.py` run the probe and its mutants).
The "before" rows reproduce the findings' table to two decimals (11.49 / 21.55 at 800 km fit; 2.80 / 3.00 and 1.22 / 1.64 for the
planet's lowland), so the two sets of measurements are one.

## Richness, mean of four seeds (`logs/richness_table.txt`)

| View | colours/10k | tex | locsd | flat% | hue_sd |
|---|---|---|---|---|---|
| 800 km, fit: before / after | 11.49 / 13.50 | 21.55 / 22.12 | 18.25 / 18.50 | 0.29 / 0.29 | 6.08 / 7.05 |
| 2 400 km, fit: before / after | 10.92 / 12.64 | 20.81 / 23.54 | 18.38 / 20.41 | 0.04 / 0.02 | 5.90 / 7.34 |
| 40 075 km, fit: before / after | 9.48 / 11.18 | 17.76 / 17.73 | 16.31 / 15.98 | 1.38 / 0.75 | 4.72 / 5.29 |
| **40 075 km lowland at 2.1 km/px** (a 2 400 km fit's): before / after | 2.80 / **5.20** | 3.00 / **12.17** | 4.17 / **19.84** | 19.45 / **0.27** | 1.55 / **7.87** |
| **40 075 km lowland at 0.70 km/px** (an 800 km fit's): before / after | 1.22 / **1.65** | 1.64 / **4.64** | 2.20 / **6.75** | 67.80 / **2.73** | 0.87 / **2.32** |
| 40 075 km, x7.4 about the peak: before / after | 3.94 / 5.82 | 16.67 / 24.92 | 16.44 / 23.71 | 18.74 / 5.92 | 3.07 / 5.66 |
| 40 075 km, x16.7 about the peak: before / after | 2.98 / 3.44 | 25.48 / 29.40 | 30.86 / 33.31 | 8.09 / 4.99 | 4.33 / 4.89 |

**Against the bars.**

- **Flat single-colour fill under 5 %: met.** 19.5 % and 67.8 % before, 0.27 % and 2.73 % after, on all four seeds.
- **Texture energy within 2x of the region's at the same km per pixel: met at 2.1 km/px** (12.17 against the 2 400 km fit's 23.54,
  1.9x; locsd and hue_sd equal or above the region's), **not met at 0.70 km/px** (4.64 against 22.12, 4.8x; it was 13x).
- **Colour levels within 2x: not met** (5.20 against 12.64 at 2.1 km/px, 2.4x, it was 3.9x; 1.65 against 13.50 at 0.70 km/px, 8.2x,
  it was 9.4x). A region's fit frame also carries several biomes, rivers, pins and labels, which the lowland crop of a 650 km planet
  view does not; `logs/richness_lowland_crops.txt` measures central 220 x 220 crops on both sides (the planet at 2.1 km/px: 22.9
  colours and 10.7 tex after, 8.4 and 1.7 before, against the region lowland's 66.8 and 20.4), and the gap is the same shape.
- **Why 0.70 km/px stays short, measured:** the floor arms (`logs/richness_floor_tuning.txt`, 0.0009, 0.002, 0.004, 0.008) lift the
  texture at 2.1 km/px (11.4, 14.9, 17.2, 19.1 on seed 810621) and leave it at 4.9-5.1 at 0.70 km/px while `flat%` rises with the
  floor (0.8 to 14.7 %): the law's summed excursion is soft-capped at `ZOOM_DETAIL_KM_CAP_FRAC` of the land range, and at the finer
  octaves a larger floor saturates it into plateaus instead of adding relief. The remaining lever there is the cap or a physical
  amplitude spectrum for the law (`H` below 1), both of which move every world's tiles; not touched.

`ZOOM_DETAIL_FLOOR_KM` 0.002 is the least floor that brings the 2.1 km/px texture within 2x; 0.004 and above read as stamped pebbles
(`frames/` shows 0.002).

## The 800 km and 2 400 km worlds

Share of the map area where any channel moves by more than 8, seed 810621 (the owner's), after against before, and the control
(`logs/shell_run_control_all_off.txt`: the same tree with the five fields at 0, which isolates what the fields do from the rebase's
snow-aspect change, commit `615a593a`):

| World, view | after vs before | control vs before | after vs control |
|---|---|---|---|
| 800 km, fit | 18.5 % | 1.2 % | 16.9 % |
| 800 km, x7.4 about the peak | 16.3 % | 11.4 % | 0.2 % |
| 800 km, x7.4 lowland | 36.7 % | 3.6 % | 32.3 % |
| 2 400 km, fit | 43.7 % | 0.7 % | 43.7 % |
| 2 400 km, x7.4 about the peak | 54.4 % | 6.0 % | 54.1 % |
| 2 400 km, x7.4 lowland | 76.7 % | 0.0 % | 76.7 % |

At 800 km (the anchor) only `ramp_relief_only` can move a pixel (the four km stages are off by control flow, pinned by
`the_anchor_and_finer_maps_are_untouched`): the 17-32 % is the default ramp no longer tinting the biome colours (the hues are
stronger; see `frames/before_after_810621_region800.jpg`). The 11 % at x7.4 in the control is the snow-aspect knee change. At
2 400 km (1.17 km per cell) the grain and the floor (0.0023 against 0.00153) are on, as intended: its lowland gets the anchor's
mottle. Per-seed deltas are in `logs/richness_table.txt`.

## Frames (all opened and looked at)

`frames/before_after_810621_planet.jpg` (fit, x3.3, x7.4, x16.7, before left), `before_after_810621_region800.jpg`,
`before_after_810621_region2400.jpg`, `equal_ground_planet_lowland_vs_region_fit.jpg`. What they show: the planet's fit and x7.4 have
the regional greens and a mottled lowland (before: a smooth wash); the belt is still white at its crest (the crest is above the snow
line at 8.3 km peaks, which is the generation question for the owner, `glacial_snowline` in metres, Ruling IQ item 1) but its flanks
now break into green where the cell's relief puts part of it below the line; the 800 km frames are the same terrain with stronger
hue. A cold lowland pick (seed 810621's is tundra at -1.5 C, on the snow ramp's middle) shows the lattice as high-contrast patches;
that is the existing biome jitter crossing the ramp, and a warmer pick is calmer.

## Mutants (all killed; `logs/rust_mutants.txt`)

`<=` -> `<` at the anchor test; the anchor 800/2048 -> 1.0; `LAND_GRAIN_NYQ_PX` -> 0; the km-keyed gate inverted; the floor `.max` ->
`.min`; `snow_cell_spread` 1 -> 0 in `default()`; `SNOW_SPREAD_RELIEF_K` 4 -> 0; the Gauss-Hermite centre weight 2/3 -> 1; the data
weight not inverted; the ramp's luma clamp 1.8 -> 3.0; and the three shell mutants above.

## Not measured, said plainly

- The phone: nothing here ran on a device; the shell change is a GDScript dictionary and a counter, probed on desktop.
- Seeds other than the four; widths other than 800, 2 400 and 40 075 km; a 2 048-wide grid throughout.
- `SNOW_SPREAD_RELIEF_K` 4 is a labelled judgement tuned by eye on the belt flanks, not a measurement of real sub-cell relief.

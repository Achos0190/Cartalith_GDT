# Planet look (2026-11-30): why a 40 075 km world looks flat, banded and poorer than a region

Findings only. No product code changed. This file claims no status: `cartalith-native/docs/STATUS.md` holds progress, and
the routed row is in `OUTSTANDING_WORK.md` ("Planet look").

**What the owner reported** (build v.26.11.30-004, OnePlus 12, the owner's own world: seed 810621, 2048 x 1024,
40 075 km):

1. *"the standard landscape/climate on world size of 40k km almost look cel shaded and the mountains like straight
   bands. We did fix climate didn't we. Or was that only on smaller map sizes?"*
2. *"Far cry from the graphics we had before."*
3. *"Visually it's not the same richness as a region for coloring."*

The screenshots are in `owner/` (117 %, 384 % and 866 %).

**Short answer.**

- **The climate rulings are on at 40 075 km.** On the generated world the run reads `peak_earth`, `hypsometry_earth`,
  `hypsometry_ii` and `hypsometry_il` as true and `hypsometry_climate` as false (`logs/shell_run_arms.txt`). The world
  reproduces the owner's: `peak_m` 8 327 m with 36 plates, as on the phone.
- **"Before" is explained in full.** Four changes made since v.26.11.24-003 (`4bf29521`) account for the regression:
  1. the taller peak laws (Ruling IC item 8 and Ruling IE);
  2. Ruling IC's `ramp_strength` 0.3;
  3. the IH/II/IL height remap;
  4. Ruling IJ's ecotone blend.

  With all four switched off, today's tree draws the old tree's frame: 0.00-0.01 % of pixels differ at fit, x3.3, x7.4
  and x16.7, against 53-92 % for today's frame as the control. The two that change the look most are the peaks (the
  white belt) and `ramp_strength` (the washed hues).
- **The flat, "cel-shaded", poorer look is older than 11-24, and it comes from the map's width.** A 2048-wide grid at
  19.6 km per cell has no landforms smaller than a cell. The renderer adds what is missing in three ways:
  - the land-colour grain (Ruling FG);
  - the km zoom-detail law;
  - the canopy texture.

  Each is sized or masked by the coarse cell's own relief, or faded on flat ground. So a planet's lowland stays a smooth
  wash at any zoom. Two figures show it:
  - at the same km per pixel as an 800 km region's fit, the planet's lowland has **1.2 colour levels per 10 000 px
    against the region's 11.5**, and 68 % of it is flat fill against 0.3 %;
  - the belt is a 21-cell (410 km) ribbon whose gullies are clamped to a 6-cell comb (117 km).
- **The toon stage is not involved.** `toon_strength` is 0 on every run.

## 1. How this was measured

**Shell runs.** Every frame comes from the real shell: desktop 1600x900, a scratch APPDATA and config, holding
`C:/cw/.win_lock`.
- The driver is `tools/planet_look_drive.gd.txt`, run through `fennara_drive.drive` by `tools/pl_run.py`.
- Each scratch project is built by `tools/pl_setup.py`, which copies the owner's `*.import` files in.
- Worlds are made by the New World path, `bridge.generate(request, true)`, which restores the app's rules, with:
  - New World's Classic plate count (`plates_for_km`: 14, 20 and 36 at 800, 2 400 and 40 075 km);
  - `use_gpu` on, as on the phone;
  - the reference grid height (2048 x 1311 for a region, 2048 x 1024 for the world).
- Views:
  - fit;
  - x3.3 and x7.4 of fit about the highest sampled land cell (the owner's 384 % and 866 % over 117 %);
  - x7.4 about a flat inland lowland cell;
  - on the planet, x16.7 about the peak;
  - on the planet, x13.1 and x39.2 about the lowland. These match the km per pixel of a 2 400 km and an 800 km map's fit
    (2.1 and 0.70 km/px).
- Every frame was taken after the LOD queue drained (pending 0, backlog 0, in every log line).
- Note on the frames: the desktop scale bar reads "3276 km" at every zoom. The driver sets the camera without calling
  `_update_scale_bar()`, so this is an artefact of the driver, not of the product.

**Attribution.** For seed 810621 at 40 075 km, each change was switched off on today's tree at the same seed:
- parameters with a regenerate and no rule restore;
- appearance values with a re-render only.

The combined arm also pins `peak_m` to 5 598.7, the old tree's own `peak_auto` value. The old tree
(`4bf29521`, built into `C:/cw/pl_old_target`) ran the same driver.

**Engine measurement.** `tools/planet_look_harness.rs.txt` is an ignored test, run from a scratch copy and not
committed. It uses `params::defaults()`, the CPU path, and the New World plate count. For each world it prints:
- the switches;
- relief per cell in metres;
- a Lambert shade on `exag` 3.4;
- temperature and rain gradients per cell, and the ecotone widths they give;
- snow (T < -1 C, where the snow weight `smoothstep(3, -5, T)` is at least 0.69) and glacier potential by height band
  and, on belts, by latitude;
- the orogen belt's geometry (`orogen_belt_weight` at 0.5: width = 2·area/perimeter; straightness = major-axis length
  over area/width).

The output is in `logs/harness_*.txt`.

**Richness.** `tools/richness.py` reads the map area of each frame (x 372..1318, y 118..848), with water and a 2 px rim
removed. Its columns are:

| Column | What it measures |
|---|---|
| colours | distinct colours at 4 bits per channel, per 10 000 land px |
| tex | mean \|Laplacian\| of luma |
| locsd | mean luma standard deviation in a 9x9 window |
| flat% | share of land px with a 9x9 luma standard deviation under 1.5 |
| hue_sd | chroma variation in a 9x9 window |
| jump% | share of neighbour steps where a channel jumps by more than 24 |

All frames are in `logs/richness_all_frames.txt`. Labels, pins and rivers count as texture, which favours busy regional
frames slightly.

## 2. Before and after (seed 810621, 40 075 km)

The frames are `frames/before_after_810621_40k_*.jpg` (old tree on the left, today on the right). The cumulative ladder
is `frames/ladder_810621_40k_{fit,k3p3,k7p4}.jpg`:
1. today;
2. peaks back to 5.6 km;
3. remap off as well;
4. `ramp_strength` and the ecotone off as well, which equals 5;
5. the old tree.

The single-switch sheets are `frames/attribution_810621_40k_*.jpg`.

### Attribution table

How to read it:
- "px moved" is the share of the map area where any channel moves by more than 8 against today's frame.
- "white" is the share of pixels with every channel above 225.
- Arms that regenerate the world also move the civilisation's pins and labels, which inflates their share a little.
- The richness columns are colours/10k and hue_sd at x3.3 and x7.4. Today reads 8.30 / 3.03 at x3.3 and 6.86 / 4.66 at
  x7.4.

| Rank | Change (since 11-24) | Kind | px moved: fit / x3.3 / x7.4 | white x3.3 | richness x3.3 | richness x7.4 | What it does to the picture |
|---|---|---|---|---|---|---|---|
| 1 | **Peak laws**: IC item 8 (`peak_auto` law, old 5 599 → 7 059 m) plus IE (`peak_earth`, → 8 327 m); both off pins 5 599 m | §7p generation | 21 / 14 / 21 % | 1.6 → 0.6 % | 9.93 / 3.35 | 8.05 / 5.20 | `peak_m` scales every land metre, so belt crests move from 5.7 to 8.3 km. At 40 075 km, 41 % of belt cells below 20° latitude are colder than -1 C (25 % with IE off). The belt is one uniform white ribbon instead of white crests with dark spurs. Each law alone moves 13-15 % at fit |
| 2 | **`ramp_strength` 0.3** (Ruling IC; was 0.0) | render | 40 / 32 / 55 % | 1.6 → 3.6 % | 10.39 / 3.48 | 8.74 / 5.10 | A 30 % hypsometric tint over every material. Forest greens and the dark flanks wash toward the ramp's colour for their height, and snow goes off-white. This is the largest single loss of hue and colour count. Its doc comment (`TerrainAppearance::ramp_strength`) still says "`0.0` is the shipped default", which is stale prose |
| 3 | **IH remap** (`hypsometry_earth`; II and IL read only with it on) | §7p generation | 45 / 32 / 41 % | 1.6 → 2.4 % | 8.82 / 3.02 | 6.12 / 4.55 | It moves the lowlands, and that is its intent. Off, this world's lowland sits at about 2.8 km and is frozen white; on, it is green and tan. IL off alone moves 33 / 21 / 29 %. The remap also flattens: lowland relief p50 is 9.1 m/cell on and 14.3 off, and land under 2 m per cell is 15 % on and 6 % off. That is part of the flat wash |
| 4 | **Ecotone blend** (`climate_ecotone_c` 8, Ruling IJ) | render | 3 / 3 / 8 % | 1.6 → 1.6 % | 8.39 / 3.26 | 6.95 / 5.06 | Softens biome edges. Small |
| — | All four off (5 599 m, remap off, ramp 0, ecotone 0) | — | equals the old tree: 0.01 / 0.00 / 0.00 % differ (control: today against old, 57 / 53 / 73 %) | 1.6 → 0.9 % | 10.89 / 3.56 | 8.20 / 5.36 | — |

**Context: three older terms, all present on 11-24 too.** Each was switched off on today's tree to see how much of
today's picture it carries:

| Term | Ruling | px moved | Measured effect |
|---|---|---|---|
| `zoom_detail_km` 0 | km law | 0 / 5 / 31 % | the only texture on the planet at zoom: tex at x7.4 17.6 → 7.2, lowland flat% 29 → 44 |
| `tect.orogen_relief` off | CU | 24 / 25 / 45 % | removes the gully comb and the white crests |
| `land_grain_warp` 0 | FG, the per-cell reference grain | 23 / 23 / 33 % | — |

## 3. Planet against region (four seeds, the same rules)

The frames are:
- `frames/widths_<seed>.jpg`: 800, 2 400 and 40 075 km at fit, x3.3, x7.4 and lowland x7.4;
- `frames/equal_ground_region_fit_vs_planet.jpg`: each seed's 800 km and 2 400 km fit beside the 40 075 km lowland at
  the same km per pixel.

### Richness per width (mean over seeds 810621, 912345, 483920 and 51203)

| View | colours/10k | tex | locsd | flat% | hue_sd | jump% |
|---|---|---|---|---|---|---|
| 800 km, fit (0.70 km/px) | 11.49 | 21.55 | 18.25 | 0.29 | 6.08 | 9.50 |
| 2 400 km, fit (2.1 km/px) | 10.92 | 20.81 | 18.38 | 0.04 | 5.90 | 9.18 |
| 40 075 km, fit (27 km/px) | 9.48 | 17.75 | 16.31 | 1.38 | 4.72 | 8.51 |
| 40 075 km lowland at 2.1 km/px | **2.81** | **3.00** | 4.17 | **19.45** | **1.54** | 1.09 |
| 40 075 km lowland at 0.70 km/px | **1.22** | **1.64** | 2.20 | **67.80** | **0.87** | 0.46 |
| 40 075 km belt at 1.6 km/px (x16.7) | 3.09 | 26.12 | 25.86 | 5.11 | 3.84 | 19.82 |
| 800 km, lowland x7.4 | 4.20 | 9.07 | 7.76 | 14.89 | 2.85 | 3.32 |
| 2 400 km, lowland x7.4 | 3.03 | 3.04 | 3.19 | 38.53 | 1.39 | 0.99 |
| 40 075 km, lowland x7.4 | 4.62 | 6.38 | 6.69 | 28.27 | 2.04 | 4.12 |

**What the table shows.**
- At fit, the planet is only modestly poorer: colours 18 % fewer, hue variation 22 % lower.
- At the region's own ground scale, the planet's lowland has:
  - 4-9x fewer colour levels;
  - 7-13x less texture;
  - 5-7x less hue variation;
  - 20-68 % of its area in flat single-colour fill.

  That is the owner's "not the same richness", and it holds on all four seeds (`equal_ground_region_fit_vs_planet.jpg`).
- The belt at that scale is textured (tex 26), but in one hue: white, with 3.1 colours per 10 000 px.

### Engine fields per width (harness; 800 / 2 400 / 40 075 km, ranges over the four seeds)

| Quantity | 800 km | 2 400 km | 40 075 km |
|---|---|---|---|
| km per cell | 0.39 | 1.17 | 19.6 |
| Land relief p50, m per cell | 4.7-5.9 | 4.6-7.0 | 6.6-10.7 |
| Land relief p50, degrees | 0.7-0.9 | 0.2-0.3 | 0.02 |
| Land under 2 m per cell | 24-30 % | 21-29 % | 10-19 % |
| Base hillshade sd (Lambert, `exag` 3.4) | 0.022-0.033 | 0.021-0.029 | 0.034-0.038 |
| Temperature gradient p50, C per cell | 0.038-0.043 | 0.033-0.040 | 0.142-0.155 |
| 8 C ecotone width | 187-210 cells, 73-82 km | 155-223 cells, 182-261 km | 48-52 cells, 939-1 022 km |
| 0.2 moisture ecotone | 126-430 cells | 88-229 cells | 96-100 cells |
| Orogen belt blur radius (`belt_km` 30) | 77 cells | 26 cells | **2 cells** |
| Belt width (weight ≥ 0.5) | 127-151 cells, 49-59 km | 49-56 cells, 58-66 km | **20-22 cells, 384-424 km** |
| Belt share of the grid | 15-25 % | 7-9 % | 3.3-5.1 % |
| Belt straightness | 0.42-0.57 | 0.41-0.63 | 0.51-0.62 |
| Gully first lattice (`wavelength_km` 20, `MIN_LATTICE_CELLS` 6) | 20 km = 51 cells | 20 km = 17 cells | **117 km = 6 cells (clamped)** |
| Belt relief p50, m per cell | 52-58 | 129-161 | 228-257 |
| Belt cells colder than -1 C below 20° latitude (world only) | — | — | 19-49 % |

## 4. Causes, ranked, with fix options

Labels used below:
- **render**: changes no generated byte.
- **§7p**: a generation change behind a switch, with a re-baseline needing an owner ruling.
- **Fable row**: the scheduled multi-ridge belt (`RC_ENGINE_CHANGES.md` §6b).

Each option keeps the ruling's intent (owner rule: improve the new pipeline, never revert).

### C1. The planet has no sub-cell landforms, and the renderer refuses to invent them on flat ground (owner 1 and 3: "cel shaded", "not the same richness")

**Mechanism.** The base hillshade is a per-cell normalised difference times `exag` (`RenderCtx::shade`), so its
amplitude is the same in cells at every width (sd 0.02-0.04 above). A 20 km cell's interior is therefore uniform.

What fills it on screen is three render terms. Each is tied to the coarse cell's relief or faded where the ground is
flat:

| Term | Where it is | Why it stays out of a planet's lowland |
|---|---|---|
| Land-colour grain | `render::land_grain_at` | `LAND_GRAIN_MAX_KM` 20 km caps every lattice at about one planet cell. The lattice is Nyquist-faded under `LAND_GRAIN_NYQ_PX`. On flat ground at far zoom it is cut to `LAND_GRAIN_FLAT_KEEP` 0.25 (`grain_relief_keep`, `LAND_GRAIN_FLAT_SLOPE`) |
| km zoom-detail law | `KmZoomDetail` | Amplitude is proportional to `km_local_relief` of the coarse field, with floor `ZOOM_DETAIL_KM_RELIEF_FLOOR` 0.00153 per coarse cell |
| Canopy | `canopy_relief` | Forest only |

A region at its own fit shows its per-cell grain: n_low at 16.7 cells is 6.5 km of ground, or 16 px. The same ground on
the planet is 1/3 of a cell, and nothing draws it.

**Fix options.**
- **(a) render, recommended first.** Key the grain lattices to **the anchor's kilometres** (800 km / 2048: n_low
  16.7 cells = 6.5 km, n_hi 21.3 cells = 8.3 km, n_bio 18.2 and 5.3 km) instead of per cell with a 20 km cap. Drop the flat-ground fade wherever the
  view is at a region's ground scale (km per px under about 2). A planet zoomed to a region's scale then gets the
  region's mottle. At the planet's fit those lattices are sub-pixel and fade by Nyquist, as a region's would at that
  scale. So Ruling FG's "no 327 km camouflage" holds.
- **(b) render.** Give the km law a lowland floor **in kilometres**: the anchor's median lowland slope per km, not
  `relief_floor` per coarse cell. A planet's plains then get the anchor plains' sub-cell relief at equal ground scale.
  This is Ruling FG's bar B4, still open (`OUTSTANDING_WORK.md`, "Ruling FG bars B1, B4, B5").
- **(c) render, for the fit view.** Bind colour variation to real per-cell data that exist at every width, rather than
  noise: rain and moisture, TWI or `hydro_wet`, drainage, soil and lithology already reach `land_color`. A planet's fit
  then has structure at the 400 km scale, where a region's fit has its grain.
- **(d) §7p generation, the real fix, parked.** Sub-cell landforms from `WORLD_SCALE_TERRAIN_PLAN.md`: a tiled two-level
  world, or a finer grid for planets. Owner-parked behind the refactor.
- **(e) §7p generation.** The IL remap halves lowland relief per cell (9.1 against 14.3 m/cell; flat 15 % against 6 %).
  Raise `IL_KEEP_SHARE`, or keep the remap and restore relief contrast in the render (local contrast on the remapped
  height). This is an owner call, because IL's 0.25 was the owner's choice.

### C2. The belts are 2-cell-blurred ribbons with a clamped comb (owner 1: "mountains like straight bands")

**Mechanism.** `orogen_belt_weight` blurs by `belt_km` 30 km. That is 2 cells at 19.6 km per cell, against 77 at 800 km.
So the belt is the raw plate-boundary uplift: a constant 20-22-cell (about 410 km) ribbon along Voronoi plate edges.
Inside it:
- the gully octaves are clamped by `MIN_LATTICE_CELLS` 6 to 117 km, the regular rib comb in the owner's 384 % frame;
- belt relief is 4-5 times steeper per cell than at 800 km;
- the white crinkle at 866 % is the km law on a uniformly high belt.

Straightness is not worse than a region's (0.51-0.62 against 0.42-0.63). The band looks straighter because, in cells,
it is narrow and featureless.

**Fix options.**
- **(a) Fable row, §7p.** The multi-sheet belt (`RC_ENGINE_CHANGES.md` §6b.2). Its own measurement says sheets do not
  resolve at 19.53 km/cell: an 8-cell floor, 0.07-0.18 of stations at 8.8 cells. So on a 2048-wide planet it adds width,
  not ranges. It must be paired with (b) or with C1(d).
- **(b) §7p.** When `MIN_LATTICE_CELLS` binds, jitter the first lattice's spacing and the per-point strength more
  (`GULLY_VARY` 0.5, `GULLY_TURN` 0.06 today), so the comb breaks into irregular spurs.
- **(c) render.** Let the km law draw ridge-and-valley structure inside the belt at zoom (it already adds texture there),
  bound to the belt's direction, so x7.4 reads as ranges rather than crinkle.

### C3. Snow covers whole belts (owner's (a); "Far cry", rank 1 above)

**Mechanism.** The drawn snow is **already by temperature**: `material_weights` uses `smoothstep(3, -5, T)` with T from
the lapse model. So "snowline by temperature, not normalised height" is how it already works.

What changed is the heights. `peak_m` 5.6 → 8.3 km (IC item 8 plus IE) lifts every belt cell, and with no valleys
resolved at 20 km per cell, the whole belt cross-section is above the equatorial snowline (about 4.8 km at 30 C, 6.5 C
per km). The glacier layer is different: its gate `build_glacier_potential` uses the **normalised**
`passes.glacial_snowline` 0.65 × (1 − sea), which is peak-relative (3.6 km at 5.6 km peaks, 5.4 km at 8.3 km). That is
the one height-normalised snow term.

**Fix options.**
- **(a) render, recommended.** A fractional snow cover per cell: the share of a cell above its T = 0 C height, estimated
  from the cell's mean, its local relief and the lapse. A 20 km belt cell with crests at 8 km and valley floors at 3 km
  then draws partly snow-covered, not all white. Keeps IE's summits.
- **(b) §7p.** Express `glacial_snowline` in metres or by temperature, not as a share of `peak_m`.
- **(c) §7p, with C2.** Give the belt valleys, so cells below the snowline exist.

### C4. `ramp_strength` 0.3 washes the hues ("Far cry", rank 2)

**Mechanism.** It is a render-only stage, and it is the largest single hue loss (§2).

**Fix options** (owner call; Ruling IC chose 0.3):
- (a) apply the ramp to relief only (scale it by slope or by belt), so lowland biome colours keep their hue;
- (b) 0.1-0.15;
- (c) make it part of a Look preset rather than the default;
- also fix its stale doc comment.

### C5. Ecotones are not a cause

At 40 075 km the 8 C hand-over is about 50 cells, or 1 000 km. In cells that is narrower than a region's 190-230 cells,
but it is still 39 screen px at fit, and jump% is no higher than a region's. Biome zones are planet-sized because the
climate is latitude-driven, and the climate model is right to make them so. No fix.

### C6. Pixelated block at 866 % (owner's (c)): not reproduced on desktop, likely mechanism found

All 115 zoomed desktop frames (143 frames in all) settled fully (pending 0, backlog 0) with no coarse block. The code has a path that leaves
one, though:
- `_reconcile_lod_pending()` (`viewport_host.gd`) clears a chunk the engine dropped. Its doc says it is "simply
  re-requested by the next `_update_lod()`", but `_update_lod()` runs only on camera motion.
- `_drain_lod_tiles()` also discards a ready tile whose level is no longer drawn, without re-requesting.

A dropped or discarded tile then shows the NEAREST-filtered base raster (`_raster()`) until the user pans. On a
19.6 km-per-cell world that is about 5 px blocks at 866 %, the owner's block.

This is not proven: it needs a device run with `lod_worker_stats()` logged. The fix (call `_update_lod()` once after
reconcile clears a non-empty pending set while the view is still) is small. It was not made here, because the cause is
not demonstrated.

### C7. Pale polar bands (owner's (d))

At 40 075 km, 23-47 % of land under 2 km is colder than -1 C: the poles. On an equirectangular grid the polar rows hold
as many cells as the equator. With `ramp_strength` 0.3 the snow is tinted off-white, and the grain is faded. The colour
is physically right, and the projection exaggerates it.

**Fix options** (both render): C1(c) data-bound variation on snow and tundra; C4.

## 5. Files

| Path | What it is |
|---|---|
| `owner/` | the owner's three phone screenshots |
| `frames/before_after_*.jpg`, `frames/ladder_*.jpg`, `frames/attribution_*.jpg` | §2 |
| `frames/widths_<seed>.jpg`, `frames/equal_ground_region_fit_vs_planet.jpg` | §3 |
| `logs/shell_run_*.txt` | every run's switches, centre cells and LOD state per frame |
| `logs/harness_*.txt` | the engine table |
| `logs/attribution_pixels.txt` | the px-moved table |
| `logs/richness_all_frames.txt` | richness for every frame |
| `tools/` | the driver, the harness (as `.txt`, not compiled into the tree), the run wrappers, `richness.py` and `stitch.py` |

The raw frames are in `C:/cw/pl_frames/` (not committed).

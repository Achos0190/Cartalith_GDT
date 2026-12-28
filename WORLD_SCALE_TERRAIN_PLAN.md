# World-scale terrain: findings, decisions and the plan (2026-11-15 to 2026-11-16)

One document for the work that started with the owner's report that a whole world looks embossed and uniform where a
region looks right. It consolidates the findings, what was built, what was measured and refused, the owner's rulings
and design direction, the costs, and the next steps. It **defines and explains; it does not track** -- status is
`cartalith-native/docs/STATUS.md`'s, and the backlog rows are in `OUTSTANDING_WORK.md` under queue item 7.

**Read first: `cartalith-native/docs/evidence/world-scale-preanalysis-2026-12-27/README.md`** (2026-12-27).
It checks §14 to §16 against the causal generation order, replaces §15.4's stage table, and holds the first test's brief.
The owner's goal and answers are Ruling LF. Everything here that sizes a whole 16k or 32k grid is history: §5 direction
item 1, §6's 16k and 32k rows, §7, §11 items 1, 2 and 4, §11a, and §14.1's "4k-8k".

**Since 2026-12-05 (Ruling IS) the working design is §14, reviewed in §15.** Sections 1-13 stay as the record of how
the plan got there; where §14 and an earlier section disagree, §14 wins.

Source documents (read them for the full evidence; this file summarises and links):

| Document | What it holds |
|---|---|
| `TERRAIN_COMPUTE_METHODS_RESEARCH.md` | sourced cheaper-method research for §10, §10a and §7: erosion, depression filling, climate, detail synthesis, tiling, storage, GPU determinism, with licences and exact-versus-§7p verdicts |
| `WORLD_EMBOSS_FINDINGS_2026-11-15.md` (`f7afcc79`) | the diagnosis, the width sweep, the three culprits, bars B1-B8 |
| `cartalith-native/docs/evidence/world-emboss-2026-11-15/` | on/off frames per width, `metrics.txt` |
| `cartalith-native/docs/evidence/world-emboss-fg-2026-11-16/` (`a673a1df`) | the Ruling FG build: bars before/after, deep-zoom frames |
| `ZOOM_REFINEMENT_SCOPE.md` (`9460f1e6`, ZR-0 results appended in `1ca8d859`) | the per-tile refinement design, the atlas inventory, the ZR-0 no-go |
| `cartalith-native/docs/evidence/zoom-refine-zr0-2026-11-16/` | ZR-0 sheets, `VERDICT.md`, `metrics.txt` |
| `LARGE_ITEM_RULINGS.md` Rulings CI, FG, FH, GV | the owner's rulings |
| `archive/WORLD_SCALE_CHATGPT_REVIEW_2026-11-22.md` | the review of a ChatGPT regenerate-from-source proposal: claims checked at their symbols, the halo per stage, the two-resolution measurement |
| `ELEVATION_FIELD_ARCHITECTURE_RESEARCH.md`, `LOD_DETAIL_SCOPE.md`, `archive/LOD_TILING_BASE_SCOPE.md` | earlier research and scopes this builds on |

---

## 1. The problem the owner reported

- A **whole world** (40 075 km) at zoom 0 shows a blotchy, camouflage-like mottle over all land; zoomed in (about 760 %)
  a fine crinkled emboss covers every biome equally, unrelated to slope, drainage or land type.
- A **region** (1 200 km) shows relief that follows the terrain: strong on mountains, soft and drainage-aligned on
  plains, each biome with its own character. The owner prefers it.
- The owner's own tests then showed the effect depends on **map width (km per base cell)**, not on world versus
  region, and set the bar: *"with the LOD scaling mechanism [the map scale] shouldn't make a difference. As the viewed
  scale constantly goes lower effectively."* A 40 075 km world zoomed to a 200 km view should look as refined and
  terrain-bound as a 200 km map at fit.

## 2. Diagnosis (render-only causes)

Three terms tied detail to the **base grid** instead of the **viewed scale** (`WORLD_EMBOSS_FINDINGS`):

1. **The deep-zoom tile law (Ruling CI)**, `cartalith_terrain::amplify::KmZoomDetail`: octave amplitude grew with km
   per cell while being written in normalised height, so a 40 075 km world got about 37 km of noise peak per octave
   (290 m at 200 km); its slope mask (`1.5625/L`) switched off on wide cells, so the noise landed uniformly. Side
   effects: clamp blobs and noise-snow flecks.
2. **LOD depth counted in base cells** (`lod_bridge::MAX_LEVEL = 10`): a 200 km map refined to about 6 m, a 40 075 km
   world stopped at about 1.2 km, then only magnified.
3. **Per-cell land colour jitter** (`render::land_grain` / `bio_jitter`): one blotch was about 330 km on a world --
   the mottle at zoom 0.

Measured (seed 1200, ×8): detail added 7.9 (200 km) to 60.1 (world mode); terrain binding (`bind_r`) 0.14-0.62 and
-0.03 for the world.

## 3. What was built: Ruling FG (`a673a1df`)

Render-only, behind Ruling CI's switches; JS goldens untouched.

- **F1** zoom-detail amplitude = strength · biome roughness ρ · the coarse field's own relief R · (λ/L), soft-capped in
  metres; the fading slope and height terms removed; up to 14 octaves.
- **F2** LOD depth in ground units: `ceil(z_base + 1 + log2(L / 15 m))`, levels 10-16 (16 = the f32 exact-integer
  ceiling).
- **F3** colour-jitter lattices capped at 20 km of ground, fading by screen footprint.

Results: met B6 (the 800 km anchor kept), B7 (no noise snow), B8 (no mottle); partly B2 (binding) and B3 (flat land
smooth); **not** B1 (same detail at every width), B4 (zoomed world equals a native map at equal km/px) or the first
steps of B5 (zoom always gains detail). Tile time 7.5 → 9 ms on PC, memory unchanged. Follow-ups: F3's low-relief fade
and a phone time/memory pass (in progress at the time of writing).

**Why the misses are fundamental:** a 19.6 km cell holds no information about 1 km valleys. Noise can follow the
terrain; it cannot create landforms.

## 4. What was measured and refused: per-tile refinement (ZR-0, `1ca8d859`)

The idea: on zoom, refine each tile from its parent (upsample, terrain-bound detail, local drainage with parent inflow,
river burn, light erosion), generate once and cache (owner direction, 2026-11-16).

**Verdict: no-go.** Terrain binding failed in 5 of 6 cells (0.10-0.25 against native 0.47-0.59); drainage, burn and
erosion added only 4-12 % over plain noise; per-tile steps cannot grow kilometre-long valley systems from a smooth cell.

What worked and is reusable: speed (Braun-Willett implicit erosion: 20 ms per tile on one PC thread, about 81 ms on
the 6T; EF-3's kernel looked no better at twice the cost), **bit-identical seams**, 95-98 % channel continuity across
tile edges with parent inflow, and determinism across thread counts and across PC/6T.

Inventory facts worth keeping (ZR scope §2): the atlas tile store is **write-only** (nothing reads it at draw time),
has no rules version and no sculpt invalidation; the LOD pyramid derives every level from the coarse field; EF-1
(`tile_flow`) and EF-3 (`tile_erode`) are built and tested but have no shipping caller; the reference v2.71's per-tile
Burn rivers / Micro-erode passes are not ported (off by default there, and two defects a faithful port would inherit).

## 5. The owner's rulings and design direction

- **Ruling FG** (2026-11-15): build F1-F3 (done).
- **Ruling FH** (2026-11-16): refine as deep as the LOD goes; **on save, ask how many refined levels to include, with a
  size estimate**; the disk cap is a Preferences setting (defaults 2 GB desktop, 512 MB phone); ZR-0 first (done: no-go).
- **Ruling GV** (2026-11-22, after `archive/WORLD_SCALE_CHATGPT_REVIEW_2026-11-22.md`): three cut-out modes (§9). Keep
  **New world from selection** (fidelity A), add the constrained **Regenerate region from source**. (A free **Re-simulate region**, fidelity B, was
  added and then **dropped** by the owner the same day: *"Drop it"*; §9a records why.) Also: a `region_source` manifest on region worlds, a generation-rules version and a field digest in every
  save (§8); cell-unit parameters in ground units for new worlds, behind a switch, with the tiled-pipeline scope
  (§6); the cut-out is a mode, not a third save type; Generate on a region world warns. All of it stays parked behind
  the refactor.
- **Direction, discussed, not scheduled** (2026-11-16):
  1. **Generate the base height at 16k-32k** so real landforms exist, shown through the existing LOD pyramid (2k
     overview at level 0; the full base at the top level).
  2. **Chunk/tile every layer and data layer**, with a two-level pipeline (section 6).
  3. **Storage**: store only what is expensive to recompute (section 7).
  4. **A full save reopens the complete interactive system**, rebuilt on view, until a static PNG export.
  5. **Two save types**: a light map save and a full simulation save (section 8).
  6. **Regenerate a selection cut-out at high density from the world**, with the world's rivers and erosion as
     boundary conditions; **towns and everything else copy over 1-to-1** (section 9).

## 6. Scale arithmetic and the tiled two-level pipeline

| Base width (40 075 km planet) | km per cell | Equivalent native map |
|---|---|---|
| 2 048 | 19.6 | 20 000 km at 1 024 |
| 16 384 (16k) | 2.45 | about 2 500 km at 1 024 |
| 32 768 (32k) | 1.22 | about 1 250 km at 1 024 |
| about 410 000 | 0.098 | **200 km at 2 048 (98 m/cell)** |
| about 801 500 | 0.05 | 50 m/cell |

50 m over a whole planet: about 321 billion cells (96 billion land), about 130-250 GB for all levels, days to
generate -- not up front. Per area it is cheap: 200 × 200 km at 50 m is 16 M cells (16-32 MB, seconds to minutes);
1 000 × 1 000 km is 400 M cells (0.4-0.8 GB).

**Two-level tiled pipeline** (bounded memory, any size):

| Stage kind | Examples | Tiling |
|---|---|---|
| Local | climate→biome, colour, shading, soils | per tile |
| Neighbourhood | erosion, slope, smoothing, coast distance | per tile with a halo (seams proven exact in ZR-0) |
| Global | drainage accumulation, sea/lake fill, plates, wind/rain shadow, routes, civ | a **coarse whole-world pass** gives long-range fields; the fine per-tile pass uses them as boundary conditions (river inflow at edges, spill levels, climate); civ stays coarse |
| Global normalisers | `normalize_field`'s min/max, the stress maxima (`normalize_by_abs_max`) and `compute_flexure`'s, `build_age_field`'s maximum distance, the World-Structure sea anchor | computed once by the coarse whole-world pass and passed to every tile and block as constants; never recomputed over a tile, a block or a cut-out (review §2.3) |

Requirements: results independent of tile order; new worlds only, behind a switch (§7p); the reference baseline
untouched.

- Cell-unit parameters (`tect.blur_r`, `ROUGH_WAVELENGTH_CELLS`, the erosion iteration and pass counts, the fill
  tilt's per-step rise, cell-list RNG draws) are expressed in ground units or map fraction for the new pipeline,
  behind a switch (§7p), with the reference width 2048 so default-resolution worlds stay byte-identical (Ruling GV).
  Measured for `blur_r` alone (review §4.1, 18 comparisons): river agreement across a resolution change 25.5 % ->
  49.7 % median, height r 0.959 -> 0.994. Until then, a 16k generate of a seed is a different world from its 2k
  generate. The stage-by-stage census of these terms and of each stage's halo starts from review §2.2 and §2.4.

## 7. Storage options

1. Store only height (and river flow) at fine resolution; rebuild biome, colour, shading, soils and Inspect data on
   view from seed and coarse fields (deterministic).
2. Height as **residuals against the upsampled parent** (Laplacian pyramid): all levels about 1.33× the finest;
   residuals compress well -- estimate 0.5-1 B/texel against ZR-0's measured 1.97 B (to measure).
3. **zstd** instead of gzip (about 5× faster, smaller).
4. **Skip ocean and uniform tiles** (about 70 % of a planet is ocean): about 3× less on a typical world.
5. 16-bit height with a per-tile range for display; full precision only during generation.
6. Colour tiles, if cached at all, in GPU-native formats (ASTC phone, BC7 PC), about 1 B/px; or redraw on view
   (60 ms PC, 189 ms 6T per tile).
7. Inspect layers stay coarse and interpolated.
8. Save depth chosen by the user (Ruling FH); deeper levels in the capped local cache.

Rough total for a 32k world down to about 1 km detail, land only: a few GB.

## 8. Two save types

| | Light map save | Full simulation save |
|---|---|---|
| Contents | baked image tiles to a chosen depth; towns, roads/routes, sea lanes, POIs/pins, labels, provinces; vault notes and links; a coarse land/water cost grid; optionally seed and rules version | seed, rules version, settings, edits; fine height (and flow) to the chosen depth; coarse world fields; civ layer |
| Works | view, pan, zoom, click, cards and notes, add/edit pins/labels/notes, planner on existing routes, PNG export | everything (restyle, Inspect, sculpt, regenerate, rerun civ); derived layers rebuilt on view |
| Not | sculpt, regenerate, restyle (images fixed), detailed Inspect | -- |
| Size | mostly images: tens to hundreds of MB | larger; first view costs drawing time |
| Provenance | the rules version and rules hash when the seed is kept | `generation_rules_version`, the rules hash (`world_key_signature`), a digest of `heightmap` and `flow_discharge`; on a region world, `world.region_source` (parent seed, rules version, rules hash, digest, grid, extent, wrap, bounds in parent cells and map fractions) |

**Provenance (Ruling GV).** The rules version follows `ZOOM_REFINEMENT_SCOPE.md` §4.3's pattern for
`generate_terrain`: a literal beside a committed hash of a fixture world, both bumped together, and a mutant of the
version alone must go red. The switch rows (`cartalith_godot::params::LOADS_WHEN_ABSENT`, Ruling EV) cover switched
changes only; the version covers the rest (Ruling EZ item 3's GPU-world change kept no switch). A regenerate compares
version, rules hash and digest before it claims to reproduce a world. `world.region_source` is a MAY, additive member
of `project.json` with no `format_version` bump (`SAVEFILE_COMPAT.md` §6.3, §7). Today `generator` is
`cartalith-native 0.1.0` in every build and a region world keeps only `origin: "region"` and the parent's seed. The
cut-out is a world-construction mode (§9), not a third save type.

A light save made from a full project is a one-way publish; its annotations (pins, notes) can merge back. Open
question: whether the light save should store biome and shade layers instead of finished images, so restyling stays
possible.

## 9. Regenerating a cut-out at high density

Today `File > New world from selection` (`region_export::extract_region_as_world`) only upsamples and amplifies the
selected heights; civ is cleared.

**Three modes (Ruling GV).** Each opens a **new world** and never writes to the parent.

| Mode | Fidelity | Rivers and coasts | Towns and the civ layer |
|---|---|---|---|
| **New world from selection** (shipped) | A: `amplify_region` + `infer_tectonics` | the parent's, upsampled, plus noise | cleared, as today |
| **Regenerate region from source** (below) | constrained: real landforms grown inside the parent's geography | pinned by the parent's inflow, outlets and water levels | copied 1-to-1 |

**Regenerate region from source does not re-run the substrate.** The plates, stress, flexure, age, crust and the
global normalisers come from the parent's stored rasters, upsampled. Their supports (stress ±33, flexure ±102 parent
cells at `blur_r` 18; review §2.4) exceed any margin, so the margin cannot supply them; it serves the fine-grid
erosion and drainage only. Climate is interpolated from the parent's grids, not re-simulated: a non-wrapping block
resets its upwind edge to ocean humidity (`simulate_weather_with`), which would erase rain shadows cast from outside
it. A free re-run at the finer grid was measured to move about half of the major river cells by more than one parent
cell (review §4.1), which is incompatible with step 4's 1-to-1 copy; that is why the free re-run is a separate mode.

Proposed (Regenerate region from source):
1. Inputs: seed, settings, rules version, the cut-out's coordinates, and the world's coarse fields over the cut-out
   **plus a 15-25 % margin** (height as initial shape, rock and plates, climate, sea and lake levels, river flow),
   plus the parent's `region_source` manifest (§8), so the result records its parent and can be checked against it
   and snapped back (step 5).
2. Boundary conditions: inject the world's river inflow where rivers cross the margin edge, honour its outlets, keep
   its water levels, interpolate climate.
3. Regenerate the whole block at e.g. 98 m/cell with **full erosion at once** (a 4 000 × 4 000 block, about 400 km,
   can grow real drainage -- the reason this differs from ZR-0's per-tile failure), then crop the margin.
4. **Copy everything over 1-to-1** (owner): settlements, roads and routes, sea lanes, provinces, factions, labels,
   POIs and pins, landmarks, notes and vault links, remapped exactly; conflicts with the refined terrain (a town now
   in water, a river town off its refined river) are reported, and any nudge stays within one world cell.
5. Optionally snap the regenerated region back into the world as its fine levels (the bridge to section 6).

Cost: about 16 M cells for 400 × 400 km at 98 m -- about the size of today's 4k map, a minute or two on PC.

### 9a. ~~Re-simulate region (fidelity B)~~: dropped (owner, 2026-11-22)

Briefly added under Ruling GV as a harness-only proof of concept, then dropped by the owner: *"Drop it"*, after
*"our original thesis still stands and the chatgpt one we can reject"*. The reason is measured in
`archive/WORLD_SCALE_CHATGPT_REVIEW_2026-11-22.md` §3 and §8: a free re-simulation at a finer grid moves about half the major
river cells even with the cell-unit terms corrected, so it is not the same region. It is not built, not planned and
not a PoC. The constrained mode above is the plan's only regeneration path.

## 10. Cheaper ways to the same result

| Costly step | Measured | Cheaper | Expected gain | Same result? |
|---|---|---|---|---|
| Iterative erosion | 19 ms/tile | Braun-Willett implicit stream power | about 4× (measured) | ZR-0: indistinguishable |
| World-scale erosion | dominates | erode coarse, refine locally | large | close |
| Depression fill | grows with cells | fill coarse, hand spill levels down; ε-flat fill | several × | same lakes |
| Full-resolution climate | heavy | coarse climate, interpolated | about 64× fewer cells at 16k | practically same |
| CPU tile colouring | 61 ms PC / 189 ms 6T | GPU shader colouring | 10×+ | same if ported exactly |
| Noise per level | about 6.7 ms | one new octave per level, cached/GPU noise | a few × | identical |
| gzip encode | 7.3 ms | zstd | about 5× | identical |
| Drainage, upsample, burn | 1-4 ms each | per tile on all cores | ×cores | identical |

Two larger options, to measure first: **erosion-like analytic noise** (slope-damped fBm, erosion filters; 10-100×
cheaper, visually close, only at the deepest levels) and a **learned upsampler** trained on the app's own high-res
output (longer project; determinism needs care).

## 10a. The GPU, on PC and on phones (owner, 2026-11-16)

*"let's not forget that, at least on pc we can use a gpu. Same for mobile devices albeit less powerful."* Every
expensive stage above is a candidate for the GPU on both: per-tile colouring and shading, noise octaves, upsampling,
implicit erosion sweeps, flow accumulation (parallel prefix over a flow tree), and coarse climate. The constraint
learned in Ruling EZ item 3 (`e4183543`): float GPU kernels (warp, heterogeneity, weather) gave **different worlds per
device** because of FMA contraction and division/`exp` precision, while integer or exact kernels (plate assignment,
stress, blur with a CPU-uploaded normaliser) were bit-identical on PC, 6T and Pad. So generation kernels that must make
the same world everywhere are written integer/fixed-point (or kept on CPU), and display-only kernels (colouring,
shading, tile drawing) may use floats freely since they change no saved data. Measure each on the RX 7800 XT, the
9800X3D's iGPU, the 6T (Adreno 630) and the Pad 3, and keep a kernel on the GPU only where it pays on that device.

## 11. Next steps (owner-ordered)

1. **16k test run on the PC** (owner, 2026-11-16): CPU alone, then CPU + discrete GPU, then CPU + iGPU + GPU, with each GPU stage checked for a bit-identical result against the CPU and across devices
   (RX 7800 XT and the 9800X3D's integrated Radeon; 31 GB RAM). Per stage: time, peak memory, page-file use.
   State which cell-unit correction the run applies: with defaults, a 16k world is not the 2k world of the same seed
   at a higher resolution (§6).
2. **32k measurement**, run in full using the SSD page file (owner: *"don't worry"*); stages in RAM and paging
   reported separately; page-file size and free SSD space checked first and reported, never changed without asking.
3. **Cut-out measurement**: one 400 km cut-out regenerated at 98 m with world boundary conditions against a native
   200 km map (landform quality, `bind_r`, seam and river continuity, time).
4. Then a scope for the tiled two-level pipeline (stage-by-stage locality census, a two-level drainage prototype at
   16k in 4k blocks, storage measurements) and the two save types. The census starts from
   `archive/WORLD_SCALE_CHATGPT_REVIEW_2026-11-22.md` §2.2 (cell-unit terms) and §2.4 (halo per stage).


### What the PC runs of 2026-11-16 mean (`PERFORMANCE_BENCHMARKS.md` §13; items 1 and 2 above are measured, 32k only as far as the commit limit allows)

Measured on the 9800X3D, 31.9 GB, seed 1200, CPU unless stated. Inference is marked as such.

- **16k works on this PC and costs 12 minutes**: 725 and 747 s on the CPU, 683 s with the RX 7800 XT, one world digest
  per mode. **32k does not complete as the machine is set up**: the process's commit reached 35.9 GB at 7 minutes, inside
  the first stage, and the system hit its 51.4 GB commit limit (31.9 GB RAM plus a 19.5 GB system-managed page file that
  grew by 1 GB in that time). Scaling the 16k commit peaks by cells (about 105 B per cell in Tectonics, 127 in the
  terrain stages, 200 in civilisation) gives about 56, 68 and 108 GB at 32k (inference). **Every stage needs tiling or a
  coarse pass at 32k, not just the heavy ones**: even Tectonics alone is bigger than RAM plus the page file.
- **Which stages dominate at 16k** (CPU): civilisation 315 s (43 %), Tectonics 222-239 s (31 %), Climate 108 s (15 %),
  Erosion 38 s, Volcanism 23 s, Hydrology 19 s. **Every stage is slower than linear in cells** (exponents 1.05 to 1.31),
  civilisation worst (7.2x from 8k to 16k): it is also the only stage that pages at 16k, and the largest memory user.
- **Civilisation should not run on the full grid.** It is CPU on every path (Ruling EZ item 3), takes 8 s at 4k and 315 s
  at 16k, and holds 200 B per cell. §6 already says civ stays coarse; these numbers say how coarse is needed: a 4k
  civilisation of a 32k terrain costs about 8 s and, at the 4k run's whole-process commit peak, about 1.8 GB on this PC (inference).
- **Climate (108 s at 16k, exponent 1.20) is the next candidate for the coarse pass.** §10's "coarse climate,
  interpolated" row is aimed at it; it is the second-largest terrain stage and reads fields at every cell.
- **Tectonics needs a coarse global pass first and a fine pass per tile.** At 16k about 75 s of its 222-239 s is five
  kernels (warp 5, plate assignment 49, stress 5, flexure 5, blur 4); the remaining 150 s is tectonic work this run did
  not break out (age, orogeny, height, normalisation) and is the first thing to measure before tiling it.
- **Where the GPU helps today, and how much.** Only two generation kernels run on it, plate assignment (885 ms against 48.6 s on
  the CPU at 16k, 55x) and the plate-base blur (196 ms against 4.4 s, 23x). Together they cut Tectonics by 45-67 s and
  the whole generation by 6-13 % (one GPU run each, beside two CPU runs that differ by 21 s). Both are among the kernels
  that give the same bits on the PC, 6T and Pad 3 (§10a's constraint), so they are the right ones to keep. The plain-D8 flow
  kernel is also identical and 4.5x faster at 16k (975 ms against 4.4 s) but is not on the generation path (rough routing
  does not reach it, and the Pad measured it slower). Warp (14x), heterogeneity (5x) and weather (no gain) differ per device
  and stay on the CPU. **Nothing in Erosion, Hydrology, Climate or civilisation is on the GPU**, and those plus the 150 s
  of unbroken-out Tectonics are 90 % of the time; §10a's candidates (implicit erosion sweeps, flow accumulation,
  coarse climate) are where a GPU win would have to come from, written to the identical-kernel rule.
- **Two GPUs add nothing to generation.** `split_tiles` only partitions the warp kernel, which generation does not call;
  the second device is opened and idle (identical digest, time inside noise). A real second-GPU gain would need a stage
  that is both identical-kernel and partitionable (the blur and plate assignment are, row by row), built new.
- **The integrated Radeon cannot be trusted at 16k**: the device is lost on a 134 M-cell readback, and in the full run the
  result is a different world with a Tectonics stage 3-4x shorter than any other run, unexplained (hypothesis: wrong but
  in-range plate ids, unverified; `PERFORMANCE_BENCHMARKS.md` §13.6). *(Corrected 2026-11-16 by the docs audit: verified and fixed the same day, `1a6800d2`; every cell came back plate 0, and plate and blur readbacks are now vetted with a CPU fallback, `STATUS.md` "The integrated Radeon's silent 16k world fixed". A full 16k run on the iGPU was not repeated.)* The GPU buffer limit (2 GiB) is also exactly one
  32k f32 field, so the GPU path at 32k is unmeasured and at the edge of the device limit.
- **Paging.** At 16k only civilisation paged (page file 2-3.4 GB, up to 127 000 pages in per second) and only because
  other programs held 10-17 GB. With the machine otherwise idle, 16k terrain would be fully RAM-resident (peak 13-17 GB
  commit, inference).


## 11a. Mobile sizes (owner, 2026-11-16)

16k is off the table on phones and tablets (about 10-15 GB peak). Owner's own test: **a 4k world generated on the
Pad 3 peaked at about 2.5 GB** of memory (read from the device, 2026-11-16) -- inside the estimated 1.5-3 GB, so 4k is
feasible on the tablet. 8k (about 33.5 M cells, estimated 6-10 GB peak, 3-5 min) is to be measured on the Pad after the
PC 16k/32k runs, with per-stage time, peak memory and the device's per-app memory limit. **Owner's own 8k test (2026-11-16): an 8k world generated on the Pad 3 in 392.2 s, CPU only, peaking at about 5.4 GB** -- under the 6-10 GB estimate, so 8k fits on the tablet; generation time is the cost (about 6.5 min).

## 12. Which agent for which job

| Job | Agent | Why |
|---|---|---|
| 16k/32k benchmarks, cut-out measurement runs, storage measurements | **Sonnet** | scripted, procedural measurement; reliable and cheaper |
| Stage-by-stage locality census, two-level pipeline design, determinism and boundary-condition design | **Opus** | deep reasoning across the generation code and its invariants |
| Building the tiled engine, the cut-out regeneration and erosion boundary conditions | **Opus** | correctness-critical engine work with §7p and determinism constraints |
| Save dialog with level count and size estimate, disk-cap slider, light/full save plumbing | **Sonnet** | shell and plumbing work with clear specs |
| Visual judgement of landforms against native maps, icon and look reviews | **Fable** | the owner's preferred visual judge |

## 13. From the 2026-11-22 review of a ChatGPT region proposal (merged 2026-11-29)

`archive/WORLD_SCALE_CHATGPT_REVIEW_2026-11-22.md` checked a ChatGPT proposal to regenerate a region from the source
world against this port. Ruling GV answered its owner questions and its answers are already written into sections 5,
6, 8, 9 and 9a above (free B, "Re-simulate region", was then dropped entirely). Merged here under Ruling IG: the
review's section 3 (what has merit) and section 4.1 (its two-resolution measurement), verbatim. Its claim-by-claim
reading, the proposed edits (applied by Ruling GV) and the owner questions stay in the archived review.

### 13.1 What has merit and is new to the plan (review section 3)

Each item names what the plan lacks today.

1. **A generation-rules version for `generate_terrain`, with a fixture-hash guard.** The plan's §8 names "rules
   version" and never designs it. Copy `ZOOM_REFINEMENT_SCOPE.md` §4.3's pattern:
   - a `GENERATION_RULES_VERSION` literal beside a committed hash of a small fixture world;
   - any change to generated output moves the hash, and the fix is to bump both;
   - mutating the version alone must also go red;
   - the save writes the version.

   This closes the hole the switch rows leave: unswitched changes such as Ruling EZ item 3.
2. **A generation digest in the save.** Store a hash of the generated `heightmap` (and of `flow_discharge`) at
   generate time, beside `world_key_signature`'s rules hash. A regenerate-from-source then checks itself before it
   trusts its output: *same rules version + same rules hash + same digest = the source world*. Without the digest,
   "deterministic" is a promise nobody verifies.
3. **A source-world manifest on region worlds.** Add a `world.region_source` object to `project.json`: MAY, additive,
   no `format_version` bump, under §6.3's unknown-entry rule. It holds:
   - the parent's seed, rules version, rules hash and digest;
   - the parent's `grid_width` × `grid_height`, `map_width_km` and `wrap_x`;
   - the selection in parent cells **and** in map fractions.

   This is ChatGPT's best point. It is what lets the plan's §9 regeneration, and its §9.5 snap-back, find their
   source.
4. **Name the regeneration a mode.** Call it "Regenerate region from source", beside today's "New world from
   selection". The two map onto A and plan §9; giving them distinct names stops the two being confused. **It is a
   world-construction mode, not a third save type.** The plan's two save types (§8) stay. The full save gains items
   1-3.
5. **Carry the global normalisers from the coarse pass** (§2.3 item 3). These are `normalize_field`'s min and max,
   the stress and flexure maxima (`normalize_by_abs_max`, `compute_flexure`), the age normaliser and the World-Structure sea anchor. They are not new as an
   idea, since the plan's §6 already gives global stages a coarse pass. They are **missing from its table**, and they
   are the cheapest global state to carry: a handful of scalars.
6. **A cell-unit census as the first step of the tiled-pipeline scope.** §2.2's table is the start of the
   "stage-by-stage locality census" in plan §11 step 4. It also bears on plan §5 direction 1 (*"generate the base at
   16k-32k"*). **A 16k generate of a seed is not a higher-resolution copy of the same seed at 2k**, because `blur_r`
   is in cells. §4 measures the cost.

---

### 13.2 The measurement (review section 4.1)

**Purpose.** What does option B do to a region? The same seed and the same parameters were run at two widths, and a
central cut-out was compared.

**Harness.** A scratch binary in `C:/cw/wsreview` (removed after). It called `cartalith_engine::generate_terrain` on
`cartalith_godot::params::defaults()`, the app's own parameters, included by path as `nwprev_cost.rs` does. The
settings:

- `use_gpu` off;
- six plates for a 1 200 km region and 36 for a 40 075 km world;
- grid heights as `nwprev_cost.rs`'s `grid_h`.

**Arms.**

- **naive:** the same parameters at both widths.
- **scaled:** `tect.blur_r` × the width ratio. This is `preview_params`' correction 1. The map width is held, so the
  cell size really changes, and nothing else is converted.
- **negative control:** the fine world of the next seed.

**Window and metrics.** The fine world is block-reduced onto the coarse grid. Metrics are taken in the central
40 % × 40 % window:

- land/ocean agreement;
- Pearson r of sea-relative height;
- the median |Δh| over the window's 5-95 % relief;
- **rivers:** the share of major-river cells (the land cells at or above the 0.98 quantile of discharge; block
  maximum for the fine world) that have a river in the other world within one coarse cell, counted both ways.

**Runs.** Seeds 1200, 42 and 51127, at 512 vs 1024, 1024 vs 2048 and 512 vs 2048. That is 18 comparisons per arm,
one run each. **Times are not reported**: the coordinator's APK build was running on the same machine.

| Arm | Land agreement | Height r | median \|Δh\| / relief | Rivers within one cell |
|---|---|---|---|---|
| naive | 95.8 % (87.9..98.8) | 0.959 (0.654..0.988) | 0.065 (0.024..0.180) | **25.5 % (0.0..49.6)** |
| scaled | 98.6 % (90.7..99.6) | 0.994 (0.720..0.999) | 0.010 (0.003..0.059) | **49.7 % (7.8..82.1)** |
| negative control | 33.7..59.0 % | -0.333..0.428 | 0.279..0.605 | 0.0..8.1 % |

Each cell is the median (min..max) of 18. `[measured]`

**Reading it** `[measured]` + `[inference]`:

- **The broad geography survives a resolution change once `blur_r` is in ground units.** The median r is 0.994 and
  median land agreement is 98.6 %. That matches the preview proposal's land-only result and extends it to heights.
- **It does not survive at the cell scale that matters for a cut-out.** Even corrected, half the major river cells
  move by more than one coarse cell, and the worst case keeps 7.8 %. The worst height case (region, seed 42, 1024 vs
  2048) falls to r 0.72. Settlements are bound to real river and coast geometry (Ruling N), and plan §9.4 copies them
  1:1. **So B, a free re-run, breaks the 1:1 copy.** The river network is decided by drainage, and drainage is
  re-decided at every resolution.
- **Converting `blur_r` closes most of the naive gap but not all of it.** The other cell-unit terms of §2.2 are still
  unconverted: roughness, iteration counts, fill ULPs and cell-list draws.

**Not measured:**

- the GPU path;
- World-Structure archetypes;
- volcano and crater positions on their own;
- any cut-out regenerated as its own map. Its plates would sit in a different frame (§2.5), so it would be an
  unrelated world `[inference]`;
- more seeds.

---

## 14. Fixed-level block regeneration (owner, 2026-12-05, Ruling IS)

**A proposal under review (§15), not a build.** It waits for the refactor (Ruling IS item 4). Figures marked
`[inference]` are scaled from measured stage times and were not run.

### 14.1 The bar, restated by the owner

> **Amended by Ruling LD (2026-12-22), see §16:** a globe to work on is wanted, and whether the world model leaves the
> grid is an open design question. The zoom bar below stands.

Keep the map: no vertex/polygon world model, no spherical fly-through. A 40 075 km world zoomed to a 200 km view must
look like a **native 200 km map at 2k, ideally 4k-8k**. That is 98 m down to 24 m a cell against the world's 19.6 km:
**200-800 times** the base resolution, with landforms a native map of that width would have, not upsampled noise.

### 14.2 What was considered and set aside in the same discussion

- **A permanent move to vertices/polygons with "infinite" zoom, as in No Man's Sky.** The representation does not
  create detail; the height of a new vertex still comes from a simulation (finite) or a local function (unbounded but
  causally blind). No Man's Sky's terrain is the second kind, which is why it has no drainage networks. Flow routing,
  erosion, priority-flood, climate and the GPU kernels need a regular grid, and civ, routes, towns, the planner and the
  saves all read grid cells. The 3D view stays the vertex mesh it already is (`DECISIONS.md` §4a, CDLOD).
- **A rewrite toward a "causal geographic field" architecture** (an externally produced research note the owner
  brought, 2026-12-05). Most of its tier-1/2 list already exists in the crates: plates with stress, flexure and
  subduction (`cartalith_terrain::infer::infer_plate_velocities`), priority-flood, implicit stream power, the geology
  column with rock-dependent erosion (`cartalith_erosion::construction`), weather with rain shadow, glacial erosion,
  sediment, hillslope diffusion. Kept from it: (a) the **drainage network as a graph** that does not depend on
  resolution (Génévaux et al. 2013; Cordonnier et al. 2016), (b) **Tzathas et al. 2024**'s multigrid stream-power
  solve with time as a parameter, already in `TERRAIN_COMPUTE_METHODS_RESEARCH.md`, (c) **geomorphons**
  (Jasiewicz and Stepinski 2013) as a scoring metric, not a generator. A spherical planet with Euler-pole plate motion
  is a separate decision, not taken.
- The earlier research's block on coarse-to-fine generation (golden parity across grids) is mostly lifted by
  `DECISIONS.md` §7p: a deliberate improvement away from the reference is correct, on new worlds behind a switch.

### 14.3 Hypothesis

**H1.** A block regenerated by the app's own pipeline at a finer cell size, from its parent block only, with the
parent's substrate inherited and erosion and drainage run across the whole block, looks like a native map at that
cell size. ZR-0 failed because small tiles with light steps cannot grow kilometre-long valleys (§4); a 1024-cell block
with full erosion is the difference this hypothesis bets on.

**H2 (the fallback, if H1 is bland).** A native 200 km map gets its small-scale mountains from running its *own*
tectonics at that scale. A block whose parent covers it in about 10 x 10 cells inherits a smooth substrate. If blocks
come out well drained but featureless, add a **local-structure stage**: fault blocks, folds, volcanic fields and
basins generated inside the block, conditioned on the parent's tectonic setting (collision, rift, arc, craton) and
rock column. That stage is Cartalith-specific design work.

### 14.4 The design under review

| Level | km/cell (40 075 km world) | Factor | A 1024² block covers |
|---|---|---|---|
| L0 | 19.6 | -- | the whole world at 2048 |
| L1 | 2.45 | 8x | about 2 500 km |
| L2 | 0.31 | 8x | about 310 km |
| L3 | 0.04 | 8x | about 40 km |

1. **Blocks on a fixed global grid per level**, so a place gets the same result whatever path the user zoomed by.
   Each block is generated **from its parent level only** (with a margin), never from a neighbour at its own level:
   the result does not depend on generation order.
2. **Inherited from the parent, upsampled:** plates, stress, flexure, age, crust, the rock column, climate, sea and
   lake levels, and the global normalisers (§6). **Re-run in the block:** detail, erosion, drainage and lake fill,
   the rock processes; rivers **pinned** where the parent's rivers cross the block edge, outlets honoured.
3. **Civ stays on L0** (§11's measurements). Towns, roads and pins are not re-sited by a block; conflicts are
   reported as in §9 step 4.
4. **All-sea blocks take a light path** (owner, Ruling IS item 3): a block with no land in it **or in its margin**
   gets bathymetry from the upsampled parent plus seabed detail, and no erosion, drainage, lake fill or climate
   re-run. A block with any land in its margin is a coast block and gets the full path, so neighbouring coast blocks
   see the same treatment at their shared edge. About 70 % of a planet is ocean (§7 item 4), so most blocks at every
   level are expected to take the light path `[inference]`.
5. **Generated on view, cached**: the current amplified LOD tiles show while a block runs, then the block swaps in.
   The cache is the atlas store, which nothing reads at draw time today (§4); Ruling FH's save prompt and disk cap
   decide how many levels a save keeps.
6. **Determinism**: generation kernels stay integer/exact or on the CPU (§10a), so a block is the same on the PC and
   the phones.

### 14.5 Cost `[inference]`

Measured: a 2k world's terrain stages take 4.81 s on the 9800X3D, Tectonics 2.78 s and Climate 1.06 s of it (§13.3 of
`PERFORMANCE_BENCHMARKS.md`, seed 1200, CPU); a whole 2k generate takes about 40 s on the 6T against 8 s on the PC
(§12 there). Inferred: a 1024² land block that inherits tectonics and climate costs about 1-2 s on the PC; a first
zoom into a fresh 200 km view needs about 2-5 L1 and L2 blocks, so a few seconds on the PC and about 15-40 s on a
phone, then cached; sea blocks cost a fraction of that.

### 14.6 Risks to be judged

- **Blandness** (H2): the inherited substrate is too smooth to make native-looking relief.
- **Seams between blocks** of one level: both see the same parent, and rivers are pinned at the parent's crossings,
  but small features generated independently near a shared edge can disagree. ZR-0's exact seams came from tiles
  sharing a halo; whether that carries to full-pipeline blocks is unmeasured.
- **Drift across levels**: L2's rivers must stay within one L1 cell of L1's, or towns bound to the parent's rivers
  (Ruling N) land off them.
- **The 8x step**: one hop of 8x versus one hop of 64x (L0 to L2 directly) is part of the measurement.
- **Phone wait** on a first zoom.

### 14.7 The first step after the refactor: measurement WS-M1

Harness only, no app change. One area of one seed, regenerated **L0 -> L2 in one hop** and **L0 -> L1 -> L2 in two**,
against a **native 200 km map at 2k** of the same character. Score each on: terrain binding (`bind_r`), the relief
spectrum, drainage density and Strahler order, the geomorphon class mix, seams between two adjacent blocks, river
drift across levels, and frames at x1-x64; time each block on the PC and the Pad; also time a sea block on the light
path. A no-go on blandness triggers H2's design, not an abandonment.

---

## 15. Review of §14 and the plan that follows (Fable, 2026-12-05, Ruling IS item 5)

**A review and a plan. It defines; it does not track.** Nothing was built or run for it; every figure is read or
derived, none is measured. Tags: `[source]` = read this session at the named symbol or file; `[repo-doc]` = taken from
a named project document, not re-checked; `[inference]` = my reasoning or arithmetic on read constants; `[judgement]`
= a design choice or a recommended default. Papers are cited through `TERRAIN_COMPUTE_METHODS_RESEARCH.md` and §14.2;
I did not open them, so what I say about their content is `[inference]` (recalled).

### 15.1 Verdict in short

1. **H1 as written will most likely fail, for the reason ZR-0 failed.** Block size is not what ZR-0's verdict points
   to. The two things it points to are a smooth input and an erosion step too weak to organise drainage; §14's
   "inherited substrate plus the app's own erosion" has both. `[inference]`, evidence in §15.2.
2. **H2 is not the fallback; it is the design.** But not as "the block runs its own tectonics": mini-plates inside a
   block would contradict the parent. The missing relief is two **named terms the code already keys to the world
   frame**, cut off by the parent's cell size, plus a stream-power solve of the strength the code already uses
   inside mountain belts. §15.3.
3. **Keep the fixed-level, parent-only, global-grid blocks.** That part of §14 is right. Changes: levels every **4x**
   (not 8x), the parent's rivers pinned **inside** the block (not only at its edge), the block's low-pass held equal
   to the parent, block edges solved first so seams are exact, and the all-sea path reduced to "no block at all".
   §15.5-§15.6.
4. **The first view of a fresh 200 km area at native-2k detail is tens of seconds on the PC and minutes on a phone**,
   then cached. A coarser real level (306 m cells) arrives in seconds. §15.8. `[inference]`

### 15.2 Question 1: is H1 plausible, and what differs from ZR-0?

**What ZR-0 ran**, per tile (`cartalith-godot/tests/render_it/zr0_refine.rs`, module doc and constants) `[source]`:

- 2x per level; a 256-texel tile plus a 16-texel halo (`TILE`, `HALO`);
- upsample, then **one** noise octave per level (`band_delta`, the FG law);
- D8 drainage over the 288-texel window with the parent's flow as inflow (`tile_flow`);
- a burn 2-4 texels wide (`burn`);
- **three** implicit stream-power passes over that one frozen routing (`BW_PASSES` = 3, `bw_erode`);
- every non-local change faded to **exactly zero at the tile edge** (`refine_tile` step 7). That fade, not a shared
  halo, is where the bit-identical seams came from. §14.6 has this wrong.

**What its verdict blames** (`VERDICT.md`, "Why it fails") `[repo-doc]`: noise dominates; drainage, burn and erosion
add 4-12 %; *"nothing in the per-tile chain builds structure at that scale from a smooth 19.6 km cell"*; *"stream
power over 3 passes barely moves a field this smooth"*.

**Was the tile too small?** Not at the levels that matter. The native maps' valleys are 10-30 km long (same file). At
ZR levels 1-3 a texel is 9.8-2.45 km and a tile spans 2 500-630 km, so a 10-30 km valley fits inside one tile many
times over. The domain was big enough; the erosion was too weak and its input too smooth. `[inference]`

**What H1 changes against ZR-0, and whether it is the right change:**

| Difference | H1 (§14.3-14.4) | Is it what ZR-0's failure points to? |
|---|---|---|
| Domain | 1024² block, not 288² | Partly. It lets a valley run through, but see above `[inference]` |
| Step | 8x per hop, not 2x | No. It makes the unconstrained band three octaves wide instead of one |
| Erosion | "the app's own pipeline" | **Only if that pipeline is strong, and outside belts it is not.** The default light pass is `max(4, round(15 x 0.6))` = 9 iterations on one frozen routing (`generate_terrain_inner`, `light_iters`; `stream_power_kernel` builds its routing once per call) `[source]`. `orogen_dissect`'s own doc says this pass *"frozen-routed and 9 iterations long, cannot organise a drainage on its own"*, which is why belts got a separate pass with the routing rebuilt (24 iterations, 6 routings, `OrogenTuning::dissect_*`) `[source]` |
| Input | parent substrate, upsampled | **No. This is the main cause, unchanged.** §15.3 |

So the one difference H1 names (block size) is the weakest of the four. **H1 literal is kept as a control arm in
WS-M1 (arm A1), not as the design.** `[judgement]`

**A flaw in the old bar worth fixing now.** `bind_r` does not separate landforms from noise: at 0.078 km/px on the
mountain, plain FG noise scored 0.48 against the native 0.50, and at 0.471 the ZR chain "passed" with 4.4x the
native gradient (`VERDICT.md` table) `[repo-doc]`. WS-M1 needs metrics taken on the height field that noise cannot
pass (§15.9).

### 15.3 Question 2: where a native 200 km map's relief comes from, and what the block needs

**"Native 200 km map" needs one clarification first.** A native map is a complete miniature world: its own plates,
its own sea, and its whole height range stretched to its own minimum and maximum (`normalize_field`) `[source]`. A
200 km view of a planet is one place: part of one plain or one range. So the bar is read as **"each kind of terrain
looks as it does on a native map of that cell size"** (ZR-0's same-terrain windows), not "every 200 km view holds a
small continent". Owner question Q2. `[judgement]`

**The stages that put sub-20 km relief on a native 200 km map** `[source]` for the symbols, `[inference]` for the
arithmetic:

| Term (symbol) | Unit it is keyed to | Native 200 km map at 1024 (195 m cells) | 40 075 km world at 2048 (19.6 km cells) |
|---|---|---|---|
| Relief noise: `compute_height`'s `b · noise · (0.25 + 0.75 · rug)`, frequency `5 · terrain_detail_k` cycles per map width; `fbm` 6 octaves (region), `pfbm`/`pridged` 5 (world) | map fraction | wavelengths **20 km down to 0.6 km** (10 km to 0.3 km at 2048) | wavelengths **8 000 km down to 500 km** |
| Tectonic terms: stress and flexure through `gauss_blur(blur_r)`, support ±33 and ±102 cells (review §2.4 `[repo-doc]`) | cells | belts a few km wide: real structure inside a 200 km view | smooth over ±650 to ±2 000 km |
| Orogen gullies: `apply_orogen_relief`, first lattice `OrogenTuning::wavelength_km` = 20 km, octaves down to two cells, 3 000 m at full belt weight | **kilometres** | 6 octaves, 20 km to 0.6 km | clamped by `MIN_LATTICE_CELLS` to a 117 km first lattice; **2 octaves** (117 and 59 km) |
| Belt dissection: `orogen_dissect` (24 iterations, routing rebuilt every 4) | cells, in the belt | valleys cut at 195 m cells | valleys cut at 19.6 km cells |
| Light pass, channel carve, glacial pass (`passes.glacial` is on in `params::defaults`) | iterations per cell | sharpen what is there | same, at 19.6 km |

**What this shows** `[inference]`:

- Between 500 km and about 40 km (two cells) the world's substrate holds **nothing except** the two clamped gully
  octaves in belts, volcano and crater stamps, and what erosion cut at 19.6 km cells. Below two cells it holds
  nothing at all.
- Every smooth term (stress, flexure, plate base, age, heterogeneity, the 500 km noise) is band-limited far above
  the parent's cell size. Upsampling them loses nothing, and **re-running them on the block would add nothing**.
  So "inherit the substrate, upsampled" is correct, and it is also exactly why the block comes out bland.
- The native map's look is mostly its **two rough terms** (noise and gullies) at 20 km to 0.6 km, organised by
  erosion. `orogen.rs`' module doc records the same finding for whole ranges: the reference formula gives smooth
  swells, the uniform noise is the only rough term, and *"nothing downstream ... can show a range that is not in the
  height field"* `[source]`. WS-M0 confirms the shares by ablation before any block code exists (§15.9).

**What the local-structure stage therefore is** `[judgement]`, built from parts that exist:

1. **Base.** A non-overshooting cubic upsample of the parent block's height (ZR-0's `up2_at` rule: invent no pit and
   no spur) `[source]`.
2. **A structure band in the world frame**, covering only the wavelengths between about two parent cells and two
   block cells:
   - **in belts:** the next octaves of the *same* gully series (`gully_noise`: same lattice family, same
     `2^(-1.5·o)` weights, direction from the base's regional slope). They are the octaves the parent's cell size
     cut off. The term is already a pure function of world position, slope, belt weight and one global mean, built
     on integer hashing with no `libm` call `[source]`;
   - **elsewhere:** the continuation of `compute_height`'s own law (`b · noise · (0.25 + 0.75 · rug)`, where `rug`
     falls with crust age), in metres, with an amplitude per tectonic setting and rock taken from a table WS-M0
     measures on native maps;
   - the band is made **zero-mean per parent cell**, so it cannot move a parent height;
   - integer-hash noise only (as `gully_noise` and ZR-0's `vnoise_int` do), so it is the same on every device.
3. **Erosion that can organise drainage:** the belt pass generalised to all land in the block:
   `stream_power_kernel_pinned_refreshed` (or its rock form `stream_power_kernel_rock_refreshed`) with the routing
   rebuilt between iterations, `pinned` and `area_seed` carrying the boundary conditions. **Both kernels and both
   boundary inputs already exist** (`stream_power_kernel_bounded`'s doc; `tile_erode`, `tile_flow`) `[source]`.
4. **Conditioning on the parent:** amplitude and erodibility come from the parent's belt weight, age, crust and rock
   column. Categorical parent fields (rock type, plate id, boundary type) are looked up through a small world-frame
   warp of about half a parent cell; otherwise their 19.6 km staircase is read by erosion and becomes square
   landforms. `[inference]`

**Not in the first version** `[judgement]`: new fault blocks, folds, volcanic fields or basins inside a block
(§14.3's list). They are new geology with no parent record, each needs its own rule for staying consistent across
blocks, and nothing yet shows they are needed. WS-M1's frames decide which settings still look empty; those get a
feature later. Existing volcanoes are different: `WorldState::volcanoes` keeps each edifice, so a later milestone can
re-stamp them at block resolution.

**Is there a better option?**

- **The drainage network as a resolution-independent graph** (Génévaux 2013, Cordonnier 2016, via §14.2
  `[repo-doc]`). **Adopt its core idea, not its generator.** The parent's network already is that graph at trunk
  level. Pin it inside the block as base level and let the solve grow tributaries toward it (§15.5). A pure
  graph-first generator would replace the erosion engine the app has and lose its rock and ice processes.
  `[judgement]`
- **Tzathas 2024** (analytic stream power, multigrid, time as a parameter; `TERRAIN_COMPUTE_METHODS_RESEARCH.md` §1
  `[repo-doc]`). The steady-state height along a fixed drainage tree is a single upstream sum, so
  "route, set heights, route again" a few times could replace many implicit iterations `[inference]`. It is the
  optional arm A4 of WS-M1, to be taken only if the solve is the cost that hurts.

### 15.4 Question 3: every stage, on a block

Read at `generate_terrain_inner` and `tectonic_substrate` `[source]`; halos and cell-unit terms from review §2.2 and
§2.4 `[repo-doc]`. "Carry" means a constant handed down from L0 and never recomputed (§6).

| Stage (symbol) | Why it assumes a whole world | On a block |
|---|---|---|
| Continentality, plates (`generate_continentality_field`, `build_plates`) | global Lloyd relaxation; the plate frame | **Never re-run.** Inherit |
| Warp, plate assignment (`compute_warp`, `assign_plates`) | none (point terms), but the GPU path makes its own world | Inherit `plate_id` upsampled through the warped lookup |
| Stress, flexure, plate-base blur, orogeny (`compute_stress`, `compute_flexure`, `gauss_blur`, `smooth_orogeny`) | ±33 / ±102 / ±6 cell support; global maxima | Inherit, upsampled. Carry the maxima |
| Age (`build_age_field`) | unbounded distance; global maximum | Inherit, upsampled |
| Heterogeneity, height, normalise (`compute_heterogeneity`, `compute_height`, `normalize_field`) | global max; global min and max | Inherit the result. Carry min, range, `peak_m`, sea level. Its rough term continues in the structure band |
| Orogen relief (`belt_weight`, `apply_orogen_relief`) | belt's global 99.5th percentile; the term's global mean; x-wrap of the lattice | Inherit the belt weight. Carry the percentile and the mean. Evaluate the further octaves in the world frame |
| Belt dissection (`orogen_dissect`) | routing over the whole map | Replaced by the block solve |
| Volcanoes, craters (`stamp_volcanoes_provinces_traced`, `stamp_craters`) | sites drawn from global cell lists; radius capped at 12 % of the map | Inherit the stamped heights. Later: re-stamp recorded edifices finer. **No new sites** |
| Ceiling, sea anchor, height remap (`soft_ceiling_to`, `apply_world_structure_sea_level`, `remap_land_heights`) | world histogram | Already in the parent's heights. Carry sea level and top. Not re-run |
| Rock column (`build_geology`) | reads `blur_r` | Inherit, warped lookup for the categorical layers |
| Depression fill and flow (`routing_view_with`, `compute_flow_with`) | spill path to the sea or map edge; whole basin upstream | Run on block plus margin. Edge cells are outlets at the heights fixed by the edge solve (§15.5). Inflow as `area_seed` in the world's units. Parent lake levels are pinned water levels |
| Temperature (`compute_temperature`) | none: latitude and height | **Recompute per cell** from block heights with world-frame latitude. Cheap, and gives real snowlines on new summits |
| Weather, moisture, currents (`simulate_weather_with` and the correctors) | whole-map sweeps; a non-wrapping map resets its upwind edge to ocean air | **Interpolate from L0.** They already run on a grid at most 240 cells wide (`gw.min(240)`), 167 km a cell on a planet, so interpolation loses nothing the parent had |
| Light pass, rebound (`rock.stream_power`, `rock.rebound`) | global routing; `blur_r` | Block solve replaces the pass. Rebound is not run: the low-pass rule (§15.5) holds the parent-scale mass in place |
| Threshold hillslope, karst, hillslope diffusion (`threshold_hillslope`, `karst`, `hillslope_extent_scale`) | none; already read `map_width_km` | Run in the block; one-cell halo |
| Glacial, coastal, velocity passes (`passes.*`) | counts in iterations per cell; snowline by row latitude | Run in the block with counts restated in ground units; latitude from the world frame |
| Channel network and carve (`build_channels`, the carve block) | thresholds mix cells and km | Trunks are the parent's, pinned. New tributaries by a threshold in km² of drained area |
| Late volcano kinds, lava, pit breach (`late_kinds`, `breach_belt_pits`) | reads the edifice table | Breach, not fill, on every pit the solve leaves, so no flat patches appear |
| Biomes, soils, colour | none | Per cell on view from block height and interpolated climate. Not stored |
| Civilisation | everything | Stays on L0 (§14.4 item 3) |

**Cell-unit terms.** The stream-power coefficient is `K·dt·A^m/L` with `m` = 0.5 (`stream_power_routing` in `cartalith-erosion`) `[source]`.
For one physical basin on cells `f` times smaller, `A` in cells grows by `f²` and `L` by `f`, so `A^0.5/L` is
unchanged: with drained area carried in the world's units the solve has the same strength at every level
`[inference]`. The other cell-unit rows (roughness wavelength, pass counts, fill tilt) are restated in ground units
for blocks only; L0 is not touched, so no world and no golden moves.

### 15.5 Question 4: levels, block size, margin, seams, drift

**One hop is ruled out by arithmetic.** A 1024-cell block made in one 64x hop covers 16 parent cells a side. The
parent then says almost nothing about the block, a parent river is one cell (64 block cells) wide with no say on
where in it the river runs, and two neighbouring blocks share no information finer than that cell. §14.7's
"L0 -> L2 in one hop" arm should be dropped. `[inference]`

**4x per level instead of 8x** `[judgement]`, to be confirmed by one arm of WS-M1:

| Level | km per cell | 1024² block covers | Blocks on the planet | Equal to a native 200 km map at |
|---|---|---|---|---|
| L0 | 19.6 | -- | -- | -- |
| L1 | 4.89 | 5 009 km | 32 | -- |
| L2 | 1.22 | 1 252 km | 512 | -- |
| L3 | 0.306 | 313 km | 8 192 | 654 px wide |
| L4 | 0.076 | 78 km | 131 072 | 2.6k (the owner's 2k bar) |
| L5 | 0.019 | 19.6 km (one L0 cell) | 2.1 M | 10k (past the 8k bar) |

Reasons `[inference]`:

- **Cost at the bar.** A view needs the first level at least as fine as its km per pixel. With 8x steps that level
  can be up to 8x finer than needed (64x the cells); with 4x, up to 4x (16x the cells). For 200 km on a 2k screen
  (98 m per pixel) the 8x chain must use 38 m cells, about 18-24 blocks; the 4x chain uses 76 m, about 6-12.
- **Less to invent per hop**: two octaves, not three.
- **More context**: a block spans 256 parent cells, not 128.
- **Display**: block levels sit two LOD levels apart, so the FG noise that fills between them never covers more
  than one octave beyond real terrain.
- The 306 m level exists in both chains. The cost of 4x is one more hop and about 1/16 more storage.

**Block size 1024², margin 8 parent cells (32 block cells)** `[judgement]`. Larger rivers are pinned from the parent,
so only basins smaller than the parent's channel threshold can reach across an edge; the margin has to cover those.
WS-M1 measures it by solving one block with the margin doubled.

**Seams: solve the edges first** `[judgement]`. ZR-0's fade-to-zero cannot be reused with strong erosion: the edge
would stay un-eroded and stand as a wall (ZR-0 already saw a seam step of 1.06-1.21 with light erosion) `[repo-doc]`
`[inference]`. Blending two blocks across an overlap would need every neighbour generated before a block can be
shown. Instead, on the fixed block grid of a level:

1. a small patch around each grid corner is solved from the parent only;
2. a strip along each block edge is solved from the parent, pinned to the corner patches;
3. each block interior is solved with the strips' centre lines as fixed edge heights, and the strips' edge discharge
   as inflow.

Every piece depends on the parent only, so the result does not depend on order, two blocks agree bit for bit on
their shared edge, and the edge itself is eroded terrain. Fallback if the pinned lines show: the overlap blend.

**Drift: two rules that hold by construction** `[judgement]`:

1. **Trunk rivers are pinned inside the block**, on the curve the map already draws for the parent's river
   (`river_stroke`), with the parent's long profile as base level. Hillslopes and tributaries grade to them. A river
   therefore cannot leave its drawn line at any level, and towns bound to rivers (Ruling N) stay bound. Tributaries
   born at one level are stored with the block and become pinned trunks for the next.
2. **The block's mean over each parent cell equals the parent's height.** The structure band is zero-mean, and after
   the solve a smooth correction restores the means. The block changes how height is arranged inside a parent cell,
   never how much there is. Inspect values, climate and civ read on L0 stay true at every zoom.

**Coasts.** A block may move the shoreline only inside parent cells that touch the parent's coast. It creates no new
island and drowns no land elsewhere. Owner question Q3. `[judgement]`

### 15.6 Question 5: the all-sea path

**Definition** `[judgement]`. A block is all-sea when every parent cell under the block, its margin and one further
parent cell is below sea level by more than a guard depth. The guard is the largest height the seabed detail can add,
so nothing in the block can surface. A lake is not sea: a block with open water of a large lake and no dry land in
that window takes the same path with the lake's level.

**What it computes: nothing new.** Its heights are the base function of §15.3 (upsampled parent plus a seabed band
keyed to the world frame). That is a pure function of position and the parent, so an all-sea block needs **no
generation, no cache entry and no storage**; the tile path evaluates it as it evaluates FG tiles today
(`pyramid_tile_padded_rough`, `ZOOM_REFINEMENT_SCOPE.md` §1.2) `[repo-doc]`. Seabed features at parent scale (ridges, trenches, seamounts) are already
in the parent's heights.

**Why its edges agree with a coast block** `[inference]`: one rule on the full path. **No land process may change a
sea cell farther than the margin from land**; beyond that, a coast block's sea cells are the same base function. An
all-sea block has no land within its margin, so the edge it shares with a coast block lies wholly in that zone, and
both sides evaluate the same function. Coastal erosion, deltas and offshore deposition need a stated reach inside
the margin; that is a check in WS-2.

**Corrections to §14.4 item 4** `[inference]`: climate is not re-run in *any* block (§15.4), so the sea path saves
nothing there; and at L1 a block is 5 000 km wide, so few are all-sea. The saving is real from L3 down, where blocks
are small against oceans. The share per level is counted in WS-M0.

### 15.7 Question 6: cache, storage, save, determinism

- **What a block stores**: height as a 16-bit residual against its upsampled parent with a per-block range (§7 items
  2 and 5), plus discharge and receiver on its channel cells. Rock, climate, temperature, biome and colour are
  rebuilt on view. About 2 MB per land block at ZR-0's 1.97 B per texel (§7) `[repo-doc]` `[inference]`.
- **Key by content.** rules version + level + block position + a digest of the parent window and pinned rivers it
  was made from. A sculpt or a new world then misses the cache by itself, only where the parent changed. This closes
  the two gaps ZR's inventory found in `cartalith_io::atlas::AtlasStore` (no rules version, no edit invalidation)
  `[repo-doc]`. The third gap, that nothing reads the store at draw time, is WS-3's work. The fixture-hash guard is
  §13.1 item 1's pattern.
- **Save (Ruling FH).** Blocks can always be regenerated, so the default save holds none. The prompt offers
  "include detail down to level N" with a size estimate from the cached blocks; the disk cap evicts deepest and
  coldest first, as `AtlasStore::evict_to` does `[repo-doc]`. A save without blocks regenerates them under the rules
  of the app that opens it; anything the user pinned to block-level detail is the reason to include them. `[judgement]`
- **On view.** Jobs run on the existing worker pattern (`lod_worker::LodWorker`, its `generation` counter) `[repo-doc]`.
  Ancestors first, then the view's blocks from the centre out; FG tiles show until a block lands, then morph.
- **Determinism (§10a).** Blocks run on the CPU. The ZR-0 chain and whole CPU worlds gave identical digests on the
  PC, 6T and Pad (§4; review §2.1) `[repo-doc]`. The stream-power routine calls `powf` (`area.powf(m)`,
  `sl.powf(1.1)`) `[source]`, which is the platform's library; it has matched so far, but a per-block digest check
  on all three devices is a gate, not an assumption. GPU kernels may be added later only under §10a's rule.

### 15.8 Cost, stated plainly `[inference]`, to be replaced by WS-M1's timings

- One land block with its margin is about 1.3 M cells. The belt pass costs about half a second per routing at
  2.7 M cells (`OrogenTuning`'s doc) `[source]`; 6-10 routings plus base, carve and passes gives **2-4 s on the PC,
  10-20 s on the 6T** (5x, §14.5's ratio). §14.5's 1-2 s is low.
- **200 km view, 306 m cells (L3):** 3-12 blocks with ancestors: about 5-15 s on the PC, about a minute on a phone.
- **200 km view, 76 m cells (L4, the 2k bar):** 6-12 blocks plus ancestors: about 15-40 s on the PC with blocks in
  parallel, 2-4 minutes on a phone. Then cached.
- Memory: about 170 MB per block being solved at 127 B per cell (§11) `[repo-doc]`: two at a time on a phone.
- A native 2k map of 200 km costs 4.8 s of terrain stages on the same PC (`PERFORMANCE_BENCHMARKS.md` §13.3)
  `[repo-doc]`. Real terrain at that density cannot cost less than that per view; the hierarchy adds the ancestors.

### 15.9 Question 7: the measurements

Both are harness-only, after the refactor (Ruling IS item 4), three seeds, places chosen by rule (ZR-0's mountain,
plain, plus a coast).

**WS-M0: what makes a native map look native (no block code).**

1. **Ablations** of a native 200 km map at 1024 and 2048: default; relief noise off (`tect.beta` 0); orogen relief
   off; light pass off (`streak.skip_light_pass`); carve off. Each scored with the metrics below. This turns §15.3's
   table into shares.
2. **Metric validation.** Each candidate metric must separate native maps from FG noise on the world at equal km per
   pixel, by more than the spread between two native seeds. A metric that does not is dropped; `bind_r` is expected
   to be. Candidates, all on the height field: the slope-area relation along drainage (its exponent and fit),
   drainage density at a fixed threshold in km², the geomorphon class mix (§14.2), relief per octave band.
3. **The amplitude table**: relief per octave band by tectonic setting and rock, from native maps at 3 200, 800 and
   200 km, whose bands overlap. It is the structure band's amplitude law.
4. **Counts**: the all-sea share of blocks per level on three planets.

No go/no-go: M0 sets M1's "native range" (the minimum to maximum over seeds and places).

**WS-M1: the go/no-go.** One 4x chain L0 to L3 and on to L4, and one 8x chain to the same 306 m level, per arm:

| Arm | What it is |
|---|---|
| A0 | today's FG tiles (control) |
| A1 | §14 literal: upsampled substrate, the app's erosion chain, rivers pinned at the edge (H1) |
| A2 | A1 plus the structure band |
| A3 | A2 plus the refreshed solve, trunks pinned inside, the low-pass rule, edges first (**the proposed design**) |
| A4 | optional: A3 with the analytic steady-state solve |

Bars for a **go** on an arm (all must hold on at least two of three places, on every seed, **the plain included**):

| Bar | Number |
|---|---|
| Slope-area exponent and fit | inside the native range, ±0.1 |
| Drainage density | 0.7-1.4x native |
| Geomorphon class mix | distance to native at most 1.5x the native-to-native spread |
| Relief per octave band | 0.5-2x the M0 table, every band down to two cells |
| Luma gradient against the same-terrain native window | 0.7-1.5 (an upper bound too: ZR-0 passed at 4.4) |
| Parent means | each parent cell's block mean within 1 % of the block's relief |
| Land and sea | no parent cell flips except cells on the parent's coast |
| Trunk rivers | 100 % of parent channel cells have the block's channel within half a parent cell; discharge at crossings within 5 % |
| Seams | 0 differing edge cells between neighbours; seam step ratio at most 1.05; channel continuity at least 98 % |
| Margin | doubling the margin changes the kept interior by under 1 % of relief (RMS) |
| Drift over two hops | the L1 tributaries are within one L1 cell at L2: 100 % |
| Determinism | block digests equal at 1, 4 and 16 threads and on PC, 6T and Pad |
| Cost | land block median at most 4 s PC, 20 s 6T; peak memory at most 300 MB; all-sea block: no generation |
| Frames | sheets at x1-x64 beside native windows, looked at by the owner |

**Outcomes.** A3 passes: build, with the level factor the two chains favour. A2 passes without A3: build the simpler
arm. Only mountains pass: a second design round for plains (the graph-first idea of §15.3), no build yet. Nothing
passes: stop; blocks are not built, FG stays, and §9's regenerate-a-region remains the explicit, slower route.

### 15.10 Milestones after a go

| | Milestone | Bar |
|---|---|---|
| WS-1 | `generate_block` in the engine: a pure function of the parent window and the carried constants; behind a switch, off at both boundaries; rules version with fixture hash | M1's landform and parent bars re-met by the product code; version mutant red; L0 digests and JS goldens unmoved |
| WS-2 | Edges-first seams, the all-sea path, the offshore-reach check | M1's seam bars over a 3 x 3 block field including a coast and a wrap seam; zero generation for all-sea blocks |
| WS-3 | Store: block record, content key, a reader, eviction | a revisit loads with no solve; a sculpt invalidates only blocks over the edit; cap honoured |
| WS-4 | On-view pipeline on the PC: jobs, ancestors, centre-out, morph swap | 306 m view of a fresh 200 km area within 15 s; no frame over 50 ms caused by a swap; no popping at x1-x64 |
| WS-5 | Rivers and readouts: tributary lines per block, Inspect and the 3D view read block heights | tributaries join trunks with no gap at seams; Inspect height equals the drawn height |
| WS-6 | Phone and tablet: job count, memory, heat, deepest level per device | 6T and Pad: M1's cost bar; no kill by the system in a 10-minute pan-and-zoom |
| WS-7 | Save prompt and disk cap (Ruling FH); export reads blocks; "Regenerate region from source" (§9) becomes "new world from this area's blocks" with the 1-to-1 copy | size estimate within 10 % of the written size; a save with blocks reopens with no solve |
| WS-8 | Close FG's B1, B4, B5; remove what blocks supersede (§7p's scrub rule) | the three bars measured on three widths; no uncalled refinement path left |

**How it fits the refactor.** Nothing here is built or measured before it. Four requests to the refactor's R1
design, all of them moves that change no output `[judgement]`:

1. The unified fill, routing and stream-power cores take a **window with boundary conditions** (`pinned`,
   `area_seed`, outlet heights) as their one signature, the whole world being the unbounded case.
   `stream_power_kernel` already delegates to `stream_power_kernel_bounded` this way `[source]`.
2. Every noise and lattice sampler takes a **world-frame origin and a cell size in km** explicitly.
3. `generate_terrain_inner` is split into named stage functions with explicit inputs, as `tectonic_substrate` was,
   so a block can call a stage without copying it.
4. **One tile and block store** with a rules version, a content key and a reader (the refactor's "tile caches and
   stores" family, `CODEBASE_REFACTOR_PROPOSAL.md` §8) `[repo-doc]`.

Order: refactor, WS-M0, WS-M1, owner go/no-go, WS-1 to WS-8.

### 15.11 Risks

| Risk | What limits it |
|---|---|
| Plains stay bland: stream power has little to cut on flat ground | the go bar includes the plain; the graph-first round is the stated next step |
| Pinned trunks read as drawn-in trenches | the trunk takes the parent's long profile, not a burn depth; frames at x16-x64 |
| The low-pass correction bends a valley floor into a pit | the correction is near zero along pinned rivers; breach after it; pit share is measured |
| Edge lines visible although exact | seam step bar; overlap blend as fallback |
| Parent staircase (rock, plate id) printed into landforms | warped lookup; looked for in frames |
| Three or four hops compound small errors | parent-mean and trunk rules hold per hop; the two-hop drift bar |
| `powf` differs on some device | per-block digest gate on PC, 6T, Pad before any shared cache or save |
| Phone wait on first view | 306 m level first; deepest level per device; a "prepare this area" command |
| Rules change after blocks were saved | version in the key; saved blocks keep their look; unsaved ones regenerate |
| Towns sit badly on refined ground | §9 step 4's report; owner question Q5 |

### 15.12 Owner questions, each with the default this plan assumes

- **Q1. Level step.** 4x per level (five levels to 19 m) instead of §14's 8x? *Default: 4x, confirmed or overturned
  by WS-M1's two chains.*
- **Q2. What "native" means.** Each kind of terrain looks as on a native map of that cell size; a plain stays a
  plain. *Default: yes.*
- **Q3. Coasts.** A block may refine the shoreline inside coastal parent cells, and makes no new islands. *Default:
  yes.*
- **Q4. Rivers.** World rivers stay exactly on their drawn line at every zoom; new small tributaries appear as you
  zoom in. *Default: yes.*
- **Q5. Towns on refined ground.** Report conflicts only (§9 step 4), or also hold a small level pad under each
  town? *Default: report only in the first version.*
- **Q6. Deepest level per device.** *Default: 76 m on the PC and the Pad, 306 m on 6T-class phones, a Preferences
  setting.*
- **Q7. New local features** (fault blocks, volcanic fields, dunes, karst) inside blocks. *Default: none in the
  first version; decided per terrain kind from WS-M1's frames.*
- **Q8. Sculpting.** Edits apply to L0 and the blocks under them regenerate; no sculpting at block level. *Default:
  yes.*
- **Q9. First-view wait.** Coarser real terrain in seconds, the finest filling in from the centre, plus a "prepare
  this area" command for use before a session. *Default: yes.*
- **Q10. Saves.** No blocks in a save unless the owner picks a depth in Ruling FH's prompt. *Default: yes.*
- **Q11. Snowlines.** Temperature recomputed from block heights (rain interpolated). *Default: yes.*

## 16. Spherical tectonics as a generation option (owner, 2026-12-05, Ruling IV)

> **Widened 2026-12-22 (owner, Ruling LD): the globe is also a place to work.** Painting, sculpting and placing happen
> directly on it. This lifts §14's "no spherical fly-through" for the view, not its zoom bar. To design first: does the
> world model leave the equirect grid, or is the globe a view and an input surface over it? Then brush footprints near
> the poles, distances and areas, picking, labels, old saves, and phones.

For world-extent maps, a New World option computes plates on the sphere: seeds as unit vectors, great-circle Voronoi in `assign_plates` (and `build_plates`' Lloyd step), plate velocities as rotations about per-plate Euler poles, then rasterised to the equirect grid so every later stage reads the same layout. Motivation: on today's grid-space Voronoi, polar plates pinch into wedges on the globe and seeds stick at the top and bottom rows; a torus wrap is rejected (it joins the poles). Proof of concept: https://claude.ai/artifact/JWw4vjzq1Vuarh7ERyWSoZ. It is a §7p change (new worlds, its own switch, re-baseline); the GPU plate kernel needs the same metric. Related: the slope measurement of 2026-12-05 (`docs/evidence/slope-cellsize-it-2026-12-05/`) found terrain even per grid cell, not on the globe; if this option ever makes terrain even on the globe, the display slope and the measure tools take the cos(latitude) factor together. A future 3D sphere view reads the same plates.

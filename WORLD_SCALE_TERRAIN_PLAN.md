# World-scale terrain: findings, decisions and the plan (2026-11-15 to 2026-11-16)

One document for the work that started with the owner's report that a whole world looks embossed and uniform where a
region looks right. It consolidates the findings, what was built, what was measured and refused, the owner's rulings
and design direction, the costs, and the next steps. It **defines and explains; it does not track** -- status is
`cartalith-native/docs/STATUS.md`'s, and the backlog rows are in `OUTSTANDING_WORK.md` under queue item 7.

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

# Mountain belts BR-1: a region is a window onto a planet's plates (2026-12-13)

Owner Ruling KC D1 (2026-12-13): *"Window onto a planet"*. A World Structure region map takes its plates from a
planet-scale layout it is a window onto, so an 800 km map sees the one or two margins that cross it, as arcs. Design
and bars: `MOUNTAIN_BELT_REALISM_STUDY.md` section 7 (BR-1 (a), bar B9; B13 for regressions; the brief's own bars
below). Status is `STATUS.md`'s ("Mountain belts BR-1"); what is left is `OUTSTANDING_WORK.md`'s.

## 1. What was built

- `cartalith_terrain::planet_window` (new): `planet_plates` (the archetype's plate count on a 512 x 256 planet,
  `build_plates`), `window_centre` (the window is placed near a converging margin with continental crust on one side
  at least, weighted by closing speed, within 60 degrees of the equator, offset by up to 0.3 of the shorter side),
  `window_plates` (each map cell takes the plate nearest its warped planet position: the planet warp of
  `compute_warp`'s world branch plus a km-based fine warp, `fine_warp_km`, octaves 320 to 20 km, so a margin bends at
  every scale), `window_crust` (crust per cell: the region's continentality field plus 0.5 of each plate's own crust,
  re-cut so the archetype's land share plus a shelf is continental, `CONTINENT_PER_LAND` = `1 / (1 - 0.306)` from
  Cogley 1984, then `crust_base`), `resistance_from_crust`.
- `cartalith_terrain::compute_stress_typed`: `compute_stress` with the margins typed by the crust on the two sides
  where they run (`None` is `compute_stress` exactly); `crust_base` (v2.10 lines 2758-2765, `buildPlates`' World
  Structure branch, factored out unchanged).
- `cartalith_engine::tectonic_substrate`: with `planet_window_on` (World Structure, `tect.planet_window`, a region
  narrower than 40 075 km) it uses the window's plates and crust; `collision_energy_cm_yr` (the peak law's proxy grid)
  and `preview::land_mask` see the same window.
- Switch `tect.planet_window` (DECISIONS.md section 7p): hidden (`params::NOT_OFFERED`), on in `params::defaults`,
  off in `WorldParams::defaults` and for a save without the key (`LOADS_WHEN_ABSENT`). JS goldens never read it.

## 2. Bars

| Bar | Measured (5 seeds: 12345, 31337, 4242, 810621, 71077345) | Verdict |
|---|---|---|
| B9 junctions in an 800 km region: at most 2 on 4 of 5 seeds | 0 on 5 of 5 (before: 21-27) | **pass** |
| An 800 km window sees 0-2 margins crossing it as arcs | 2 plates and 1 margin on 5 of 5; frames and sheets show one arc | **pass**, with a caveat: the window is placed on a converging margin, so it is never 0 or 2 (section 4) |
| Junction density per million km^2 in Earth's range (0.05-0.20, study 5.2) | 800 km: 0 (an integer; Earth's density gives 0.02-0.08 junctions in 0.41 M km^2); 3 200 km: 0-1 in 6.6 M km^2 (0-0.15); 12 800 km: 2-6 in 105 M km^2 (0.02-0.06); the planet world 24-46 in 803 M km^2 as drawn (0.03-0.06), unchanged | **pass** at 800 and 3 200 km; at 12 800 km **below Earth's low end on 4 of 5 seeds** (2, 3, 4, 4 junctions; 6 on the fifth), the density of the planet layout it is cut from (16 plates, the Earth-like archetype's count; the study counted the planet world's 0.03-0.06 as Earth's) |
| Margin count per million km^2 | 800 km: 1 margin (2.44 per M km^2, before 78-83); 3 200 km: 1-3 (0.15-0.46, before 4.9-5.2); 12 800 km: 6-13 (0.06-0.12, before 0.31-0.32); planet 35-39 (0.04-0.05) | falls toward the planet's density as the map widens: **pass** |
| Plate count scales with map area | 2 / 2-3 / 5-8 / 16 plates at 800 / 3 200 / 12 800 / 40 075 km (before: 16 at every width) | **pass** |
| The 40 075 km planet world unchanged or improved | unchanged byte for byte: trace and raw orogeny digests, terrain lines and the x1, x4 and x16 frames equal on 5 of 5 seeds | **pass** |
| B13 land share within 0.005 | per seed, after minus before: +0.0047, +0.0004, +0.0010, +0.0008, -0.0001 at 800 km (12345, 31337, 4242, 71077345, 810621); at most +0.0036 at 3 200 km and +0.0028 at 12 800 km | **pass** (12345 at 800 km is near the edge: 0.3048 against 0.3001) |
| B13 land p50 within 15 % | per seed it moves -78 % to +82 % at 800 km, because the window is a different world, not a moved one | **fails as written**; the spread moves toward Earth's 420.5 m median (section 3) |
| B13 Classic worlds byte-identical | `the_planet_window_moves_only_world_structure_regions` (a Classic world with the switch on equals it off, and a World Structure world map too); `WorldParams::defaults` has the switch off, so no golden moves (`cargo test --workspace` green); the ignored baselines were not re-run | **pass** |
| Generation time | `generate_terrain` at 800 km on 2 048 x 1 311, release, five each interleaved (`timing.txt`; other agents shared the machine): 4 416 ms (4 172..4 743) after, 5 465 ms (5 317..5 918) before; an earlier run of the pre-shelf build 4 320 (4 207..4 539) against 5 277 (5 213..5 648). `window_plates` alone: 60-94 ms on 2 048 x 1 311 for 800-12 800 km, 225-264 ms on 8 192 x 5 244; the 39 000 km window (the km-sized lattice's worst case) 183 ms (91..220) and 251 ms (238..492), 88 and 241 ms in the earlier run | **pass**: faster overall (fewer margins to trace and stamp) |

The belt bars B1-B8 (shape inside the belt) are BR-2 to BR-4's; BR-1 does not touch the stamp. Measured with the
study's `run_port.py` on the same dumps (`port_metrics_region800.json`), after (before): B1 coherence 0.46-0.82
(0.48-0.66; bar 0.10-0.45); B2 0.99-1.53 crests per 50 km (1.10-1.28; bar 3-6); B3 ridge p90 67-657 km (75-368; bar
35-70); B4 0.7-3.1 ends per 100 km (1.0-4.9; bar 6-12). B6 and B7 read only along collision margins of 24 points or
more, which 3 of the 5 windows do not have (their margin is ocean-continent or island arc); on 12345's 132 km and
86 m/km, on 810621's 33 km and 200 m/km (before: 61-132 km, 52-124 m/km; bars 90-220 km, at most 55 m/km). All
fail before and after; the belt is still v2.10's single ridge.

B10 and B11 (planet hypsometry and the largest high body) are BR-5's; the planet world is unchanged, so they fail as
the study measured.

## 3. Hypsometry

Land heights in metres above the sea, five seeds, after (before); Earth within 60 degrees from the study (section 5.3)
and the 420.5 m land median the hypsometry remap aims at (`hypsometry::EARTH_MEDIAN_LAND_M`). `br1_metrics.json`.

| Map | land p10 | land p50 | land above 1 km | above 2 km | above 4 km |
|---|---|---|---|---|---|
| 800 km | 19-99 (46-556) | 199-548 (255-911) | 0.08-0.26 (0.10-0.42) | 0.035-0.109 (0.031-0.216) | 0.006-0.059 (0.002-0.035) |
| 3 200 km | 30-84 (66-727) | 271-610 (352-1 122) | 0.11-0.31 (0.19-0.72) | 0.034-0.083 (0.047-0.187) | 0.009-0.039 (0.012-0.057) |
| 12 800 km | 40-74 (65-733) | 406-722 (357-1 130) | 0.15-0.41 (0.19-0.74) | 0.055-0.192 (0.048-0.183) | 0.016-0.033 (0.012-0.044) |
| 40 075 km | unchanged | unchanged | unchanged | unchanged | unchanged |
| Earth | - | 420.5 | 0.213 | 0.063 | 0.022 |

**Found and fixed in this batch (ablated before attributing).** The first build cut the window's crust at the land
share itself, so the sea level the archetype forces fell on the crust's step from ocean to continent, and land began
high: p10 120-429 m at 800 km and 370-1 060 m at 12 800 km, land median 661-1 656 m at 12 800 km (above 1 km:
0.15-0.92). Ablations on the w1 arm (`ablate.log`, `ablate2.log`; Python exact replace, restored in `finally`):
erosion resistance from the plates instead of the crust moved nothing (land p50 within 1 m on 10 of 10 worlds), so
it was not the cause; base from the plates instead of the crust brought p10 to 26-71 m but let land drift to
0.302-0.312 (not exact). A shelf did it: continental crust is wider than land (Cogley 1984: 30.6 % of the continents
is under the sea), so the window now makes `continentality / (1 - 0.306)` of its cells continental and the coast
falls inside continental crust, with a shelf offshore (the light blue round every coast in the sheets). Land then
starts on coastal plains and the medians sit about Earth's.

## 4. What the window does and does not do

- **The window is placed, not drawn at random.** A random 800 km window on Earth usually holds no margin; this one is
  centred on a converging margin with continental crust on one side at least (the archetype's tectonic energy and
  continentality are promises of mountains and land). First builds: with every edge weighted, seed 12345's window
  was 68 % transform and 31337's and 71077345's margins 76 % and 67 % island arc; with only converging edges
  weighted, 12345's was 71 % island arc. With the continental requirement, over 60 seeds of two-plate windows the
  pairs are C-C 18, C-O 28, O-O 0 (14 windows held another plate count; `probe_pull.txt`).
- **Crust per cell, typed margins.** On a 512 x 328 probe (`probe_pull.txt`), of the 328 margin cells of the four
  ocean-continent windows at 800 km 159-260 are subduction with `PLATE_CRUST_PULL` 0.5 and 0-2 with 0 (the crust then
  differs across the margin on 0-2 cells); at 12 800 km 99-287 against 0-2. The pull is what lets an Andean margin
  exist in a window.
- **Margin cells by type** after (800 km): collision 0.15-0.56, subduction 0.02-0.72, island arc 0.00-0.50, no rift
  or transform (the window's one margin converges); before: collision 0.00-0.16, rift 0.28-0.49, transform
  0.32-0.47. Where a converging margin runs out to sea between oceanic crust on both sides it is an island arc.
- **Coasts.** Before, coasts followed plate polygons (straight edges and corners); after, they follow the
  continentality field, cut inside it now that there is a shelf, so bays, peninsulas and islands appear; the field is
  still smooth at 800 km (lobes a few hundred km across). Neither is a real coast; the sheets show both.

## 5. Mutants (`mutants.log`; Python exact replace, occurs-once asserted, restored in `finally`)

| Mutant | Change | Test that turns red |
|---|---|---|
| `applies_le` | `map_width_km < PLANET_KM` to `<=` | `only_a_region_narrower_than_the_planet_is_a_window` |
| `warp_at_index` | the lattice read at the cell index instead of the planet position | `the_window_is_the_same_window_at_any_resolution` |
| `centre_middle` | the window centred on the planet's middle, not the picked margin | `an_800_km_window_sees_one_or_two_margins` |
| `pull_zero` | `PLATE_CRUST_PULL` 0.0 | `the_window_crust_keeps_the_share_and_follows_the_plates` |
| `no_shelf` | `CONTINENT_PER_LAND` 1.0 | `the_window_crust_keeps_the_share_and_follows_the_plates` |
| `type_one_side` | `cr[j]` to `cr[i]` in the typed stress | `a_margin_is_typed_by_the_crust_it_crosses` |
| `resist_no_clamp` | the crust's ocean side not clamped to 0 in resistance | `resistance_reads_the_cells_crust` |
| `window_on_world` | `planet_window_on` without `applies` | `the_planet_window_moves_only_world_structure_regions` |

All eight KILLED; sources byte-identical afterwards (grep of each original literal: one occurrence).

## 6. Sheets and frames

- `sheet_br1_800km_real_before_after.jpg`: the study's format, real | before | after, Zagros with seed 12345 and the
  central Himalaya with seed 71077345, one renderer (`dem.render`).
- `sheet_br1_800km_seeds_before_after.jpg`: five seeds, before | after.
- `sheet_br1_scale_before_after.jpg`: 800, 3 200, 12 800 and 40 075 km, seed 12345.
- `sheet_br1_zoom_before_after.jpg`: the app's tile path (Quality, Satellite) at fit, x4 and x16, before and after,
  for 800 km seeds 71077345 and 12345 and the planet world. Before frames the longest collision margin; after frames
  the window's own converging margin (`mrb_belts.rs`, `framed`). The stripes at map edges are the harness's framing
  (tiles past the edge), in both arms.

Looked at: the 800 km windows show one margin crossing as a bending arc (71077345: an Andean coast range on an
ocean-continent margin; 810621: a collision range through a continent; 4242: a collision range with a volcano on
it; 12345: a collision margin through a land bridge); shelves round every coast; the planet frames are
pixel-identical; at x16 the belt is the tile path's texture over v2.10's single ridge, as before.

## 7. Reproduce

From `cartalith-native/`, with `CARGO_TARGET_DIR` under `C:/cw`:

```
MRB_FIELDS=<fields> MRB_OUT=<frames> MRB_ARMS="b1;w1" MRB_WORLDS=region800,world40k,region3200,region12800 \
  MRB_FRAME_SEEDS=12345,71077345 cargo test -p cartalith-godot --test mrb_belts measure_multi_ridge_belts -- --ignored --nocapture
cargo test --release -p cartalith-godot --test mrb_belts time_planet_window -- --ignored --nocapture
python -I docs/evidence/mountain-belt-br1-2026-12-13/tools/br1_metrics.py <fields> br1_metrics.json
MBS_FIELDS=<fields> python -I docs/evidence/mountain-belt-study-2026-12-13/tools/run_port.py <out> "region800_*"
python -I docs/evidence/mountain-belt-br1-2026-12-13/tools/br1_sheets.py <fields> <out> <frames>
```

Files here: `harness_lines.txt` (the harness's per-world lines, before and after), `br1_metrics.json`,
`port_metrics_region800.json`, `timing.txt`, `mutants.log`, `ablate.log` and `ablate2.log` (the hypsometry
ablations; `ablate2.log`'s shelf used 41.2 / 29.2, the shipped constant `1 / (1 - 0.306)`), `probe_pull.txt`,
`tools/`.

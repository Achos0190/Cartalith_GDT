# R1.5 block D: the world-seam fixes RX-07, RX-08 and FU-01 (with X-08)

Branch `r1.5-seam`, from `c7a3e8d61`. It changes wrapped worlds, so it waits unmerged until the owner has seen `frames/` (OG-10, NQ-4).

## What changed

| Item | Change | Where it applies |
|---|---|---|
| RX-07 | `infer::chamfer_dist` takes `wrap`. With it the two passes repeat until nothing falls, so the result does not depend on the column the map is cut at (tested bit for bit). `false` is the old transform | see the callers below |
| RX-08 | `build_travel_cost` takes `wrap` | territory, provinces, the Influence and Travel cost layers, the land route tool and the village tracks (`RouteContext::wrap_slope`) |
| FU-01, X-08 | `sample_bridge::bil_c` calls `cartalith_terrain::bil_c` and keeps its empty-grid guard | the Wind and Ocean layers, `flow_fx_raster`; `info_tile.rs` never wraps |

RX-07 per caller:

| Caller | Wraps? |
|---|---|
| `climate::tides` | `TideParams::wrap`: on in the Tides layer. **Off in the engine's tidal-flats pass** until `stages/passes.rs::tidal_flats` gets one field (below) |
| civ `build_water_access`, `resource_copper_dist`, `civ_ocean_dist_field` | yes, every app caller passes its `world` |
| civ `compute_affordance_fields` | no: only golden tests call it |
| `urban_adapter::civ_coast_dist_field` | takes `wrap`; no app code calls it (`urban_bridge` passes an empty slice) |
| `carve_fjords` and the Fjord layer | yes, both, so the preview and the carve agree |
| `infer::stamp_volcanic_arcs` (heightmap import) | no: it has no `world` argument and runs in the engine's import; listed below |
| `region_edit` (2) | no: a patch, not a world |

**D-2: no switch.** `WorldParams::defaults` runs none of the changed code with a changed value: civ is not on that path and the
engine's tide call is untouched. But JS goldens do run wrapped worlds through these civ functions by direct call, so the wrap is an explicit
argument and every golden passes `false`. Where one flag cannot serve both, the function has its own: `place_settlements_on_rivers`'
`wrap_ocean` and `RouteContext::wrap_slope`. The second is not a precaution: with `ctx.world` instead,
`golden_parity_village_connect::wrapped_world_tracks_cross_the_seam` fails.

**Needed in the engine (another lane's file).** `stages/passes.rs::tidal_flats`:
`&TideParams { g: p.planet.g, wrap: p.world, ..TideParams::default() }`. `passes.tidal_flats` decides whether it runs; it moves wrapped
worlds that run that pass, and D-2's question must be asked again there. Until then the Tides layer wraps and the mudflats' tide does not.

## What moves

Two `world40k` worlds (seeds 12345 and 810621; 40 075 km, 2048 x 1024, wrapped, 36 plates, CPU), `seam_frames.rs` run before (`c7a3e8d61`)
and after, read by `seam_compare.py`; full output in `compare_after.txt`. One cell is 19.6 km. The terrain, climate and flow digests are the same.

| | seed 12345 | seed 810621 |
|---|---|---|
| **ruler: drawn roads crossing the seam** | **4 -> 4** of 57 | **2 -> 2** of 65 |
| sea lanes crossing it | 0 -> 0 of 0 | 0 -> 0 of 1 |
| road lines, settlement places, territory, provinces | identical, **on these two worlds only** (correction below) | identical |
| settlements | one town's population, 1834 -> 1835, 60 cells from the seam | two, below |
| Tides layer: cells that differ, farthest from the seam | 0.34 %, 67 | 1.12 %, 128 |
| Water access | 0.16 %, 14 | 0.08 %, 20 |
| Resources | 0.66 %, 113 | 0.05 %, 24 |
| Suitability | 0.86 %, 232 | 0.19 %, 136 |
| Carrying capacity | 89 cells, 7 | 21 cells, 9 |
| Fjord | 6 cells, 1 | 149 cells, 36 |
| Travel cost | 58 cells, 0 | 107 cells, 0 |
| Contested borders | 0.03 %, 404 | 0.06 %, 526 |
| Wind, Ocean (FU-01), Control, the cartographic ground | identical at 8 bits | identical at 8 bits |

Mean colour step between the last and the first column (ordinary columns: 1 to 5):

| Layer | 12345 | 810621 |
|---|---|---|
| Water access | 37.5 -> 5.6 | 15.1 -> 3.0 |
| Tides | 13.8 -> 9.4 | 17.9 -> 4.8 |

**Changes far from the seam, explained from the code and the text dumps.**
- Seed 810621, a hamlet 282 cells away: the town 9 cells from the seam (2039, 75) now scores higher and passes the hamlet (1766, 657) in rank.
  Names and populations are drawn from one random stream in rank order, so the two swap their draws: 1928 -> 2477 and 198 -> 154 people, and
  both have new names. No other settlement changes.
- Suitability at 232 cells: the copper source distance fades over `gw / 24` = 85 cells, so a deposit across the seam still counts
  `exp(-232 / 85)` = 6 % there.
- Contested borders: each cell shows the ratio of two travel costs summed along whole paths, and a path that crosses the seam carries its new
  cost to the end. The owner of every cell is the same.

**Correction, 2026-12-22, by the independent check** (`../refactor-r1.5-seammaths-verify-2026-12-22/README.md`, finding 1). Places and roads do not
always stay. Of eleven more planets ten keep every place and road; three of eight change 1 to 18 border cells. The eleventh, seed 66 on 1 024 cells with volcano ageing and craters on, goes
from 54 settlements to 49 (45 keep their place, three change size class), and 40 of its 65 drawn roads keep their course. The cause is RX-07's copper
distance alone, not RX-08: a deposit across the date line counts where settlements are weighed. Accepted by Ruling LC item 30.

**Roads did not move here, and RX-08 could hardly have moved them.** The plan expects "roads on wrapped worlds", but the generated network does
not use `build_travel_cost`: `civ_enhanced_travel_cost` takes its own slope, which still stops at the edge (first row below).

## Other places that treat the seam as an edge (found, not fixed)

Found by a scan for edge clamps in functions with no wrap argument, then read. "Golden" means a JS golden runs the function, so a fix needs
an argument or switch as here.

| Place | Effect on a world map |
|---|---|
| **The generated height itself** | Land meets sea between the last and first column in 12 rows (12345) and 5 (810621), against 0 to 4 between other columns: a small cliff at the seam. This is the rest of the tide step above. Likely cause, not isolated: `cartalith_terrain::build_age_field` has no wrap and feeds heterogeneity and resistance. Golden. Moves whole worlds |
| `civ_enhanced_travel_cost` (road network, `way_merge`), `tools::civ_mixed_cost_grid` | half slope in the edge columns. Measured by wrapping the first in a scratch build: both worlds identical (`compare_enh.txt`). Golden |
| `build_coast_reach`, `build_river_reach`, `build_river_front` | no coast or river bonus from across the seam. Measured the same way: 0.06 % and 0.01 % of suitability cells, at most 3 cells from the seam; no settlement or road moves (`compare_reach.txt`) |
| `civ_snap_land`, `civ_snap_to_water_edge`, `civ_nearest_valid_pt` | a town at the edge is never moved to land or water across it. Golden |
| engine `passes::tidal_flats` | the tide it reads; above |
| `infer::stamp_volcanic_arcs` | an imported world heightmap's arc fades at the seam. Golden |
| `build_fjord_mask`'s relief window, `build_landform_field`, `analysis::slope` and `aspect` | relief, slope and landform read one side only within 1 to 2 cells (Fjord: its own radius) |
| `render.rs`: `shade`, `curvature_at`, `build_svf`, `build_sun_shadow`, `coast_distance`, `build_biome_boundary_dist`, `build_coast_sdf` | the drawn map's relief light, shadow (up to 90 cells), shelf and biome edge stop at the seam |
| `province_boundary_texture_impl`, `contested_cell_count` | a province line along the seam is not drawn; a border there is not counted |
| `landmark/raised_kinds.rs`'s labelled distance, `civ_mark_way_neighborhood`, `nearest_land_dist` | landmark spacing, road reuse and nearest land do not see across |

OG-11b and OG-11c (flank pits, dry craters, belt breach) are planned already.

## Frames for the owner

`frames/<seed>_<layer>_<zoom>x.png`, before left and after right, the seam in the middle (pink ticks): tides, water access and travel cost at 3
and 12 pixels a cell, and the roads and towns, whose two halves are the same. They are drawn from the debug layers without a window. They were
checked by script (sizes, pixels that differ, the step table above), not by eye.

## Gates

`gates.sh`, one run on `31456fb42` (the final code), output in `gates.txt`.

| Gate | Result |
|---|---|
| GT-par (GT-gold inside) | 7655 passed, 0 failed, 242 ignored; no golden file touched |
| GT-coast | 90 of 90 identical, `world40k` too: the terrain is not touched |
| GT-bench CPU | `terrain=c88c4ad7cf4a64f9 civ=23d3e0d8aa93d235`, as required |
| GT-world | 420 lines, identical to the C-2 preparation's |
| GT-switch | the four hashes of the C-2 preparation: no parameter added |
| GT-lod, GT-export, GT-info | `4a97a55f7595ebf8` three times; 0 of 13 and 0 of 97 lines differ |
| GT-layer | 13 pass, no ceiling raised |
| GT-lint | 988 against 991; the five that are new against R0 are in files this lane did not write; clippy as configured exits 0 |

Mutants: 12 of 12 killed against green controls (`mutants.py`, `mutants.txt`).

Not run: GT-save, GT-func, GT-has, GT-base, GT-frame, the GPU bench, devices, and the app in a window. GT-info's fixture is a region, so it says
nothing about wrapped samples. The timing of the wrapped distance was not measured: it needs two to a few pairs of passes instead of one.

### Discarded numbers

Lanes that share `C:/cw/merge-target` gave their workspace crates the same file names, so a build could link another lane's code. Every
number this lane took before 10:46 on 2026-12-22 is discarded: the first tests, gates, ruler and frames. `seamwrap.rs`, compiled to
a path of this lane's own and set as `RUSTC_WORKSPACE_WRAPPER`, gives its crates their own names. Shown by a marker string inside
`cartalith-civ`: the "before" binary holds its own marker and not the "after" one, and the reverse; the `cartalith-civ` file
names differ from the other lanes'. Everything in this folder is from the rerun. The rerun of the ruler gave the same text as the discarded one, byte for byte.

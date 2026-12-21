# Similarity table: engine crates (R0, census lane A)

Tree: `C:/cw/r0` at main `926d06b9`, read-only. One row per implementation, grouped by family. Columns follow the
proposal's R0 role: callers | element type / precision | tie-break or visit order | NaN policy | parity-bound? (JS golden /
§7p / free) | GPU mirror? | differences that matter. **Differences only; no judgement of sameness** (that is the R0
Fable run's). Every row names the symbol opened; "not opened" marks what was located by grep only. Civ, urban, godot and
assets rows are included where an engine-family function has a copy there (lane B owns their internals).

Families are ordered by implementation count (largest first). Counts are of the rows below, not of every helper.

---

## F1. Depression fill / priority flood (17 rows)

| Implementation | Callers | Element / key | Tie-break / visit order | NaN policy | Parity | GPU | Differences that matter |
|---|---|---|---|---|---|---|---|
| `cartalith_hydrology::build_routing_surface_with` (`FillTilt::Breadth`) | `routing_view_with` (S16, S19f/g/h, `refresh_climate`, `sediment_fill`), `staleness`, civ `fresh_river_network_with`, `rock_paint` | f32 heights; open heap `BinaryHeap<Reverse<u64>>`, key `(order bits << 32) | index` | equal height -> lower index; pit cells FIFO with one `next_up` each (Barnes 2014, RichDEM rule) | `debug_assert` / undefined (NaN order bits sort above +inf: **UNVERIFIED**) | §7p (`integrate_drainage`, DECISIONS §7f) | no | seeds sub-sea + y edges, x edges only if `!world`; 8-connected; x wraps on worlds |
| same, `FillTilt::Floor` | as above when `basin_routing` | pit key `(terrain key, raised key, idx)`, rise 5/7 ULP chamfer | lowest terrain first, then raised, then index | as above | §7p (`basin_routing`) | no | slopes lake floors toward the outlet; same seeds |
| `cartalith_erosion::stream_power_routing` (inside `stream_power_core_with`) + `MinHeap` (JS port) | every stream-power call (S6 `orogen_dissect`, S19a, S20, tile erosion) | f32 priority, i32 value, array heap | JS heap sift order (non-strict `<=` on sift-up); ties by heap shape, not index | NaN priority `debug_assert` (Ruling JP) | JS golden (`streamPowerKernel`) | no | own D8 table; computes the fill order consumed by MFD and implicit incision |
| `cartalith_erosion::passes::glacial_core` (`MinHeap`) | `glacial_kernel_to`, `glacial_kernel_rows` (S19e/S20) | f32, same `MinHeap` | JS heap order | as `MinHeap` | JS golden (`glacialKernel`) + §7p (`glacial_ela`) | no | distance-from-divide (`dist`) as a by-product; seeds edges and sea |
| `cartalith_erosion::construction::flood4` | `construct_relief` (GF-11) | `OrdF32` heap | 4-connected; tie order of `BinaryHeap` (unspecified for equal keys) | `OrdF32` (total order? **not opened**) | §7p (`relief_model`) | no | 4-connected, unlike the 8-connected routing |
| `cartalith_terrain::orogen::breach_belt_pits` | S22 late breach | key `(f32 bits after max(0), idx)` | lower height then index | negative heights clamped to 0 before bits; NaN **not opened** | §7p (`orogen_relief`) | no | modifies the field in place (notch sills up to `max_depth`), seeded by `open_sea` mask |
| inline open-sea flood in `generate_terrain_inner` (S22) | S22 only | bool queue | 4-connected BFS from map edges below sea | n/a | §7p | no | BFS, not a priority flood; defines "open sea" for the breach mask |
| `cartalith_terrain::edifice_pits::fill_edifice_flank_pits` (`fill_edifice_pits`) | S21 | f32, own heap | 4-connected, `next_up` raise | **not opened** | §7p (`fill_edifice_pits`, Ruling CO) | no | flank-only mask |
| `cartalith_terrain::edifice_pits::dry_active_craters` | S23 | f32 | 4-connected | **not opened** | §7p (`dry_active_craters`) | no | crater floors only |
| `cartalith_terrain::hypsometry::spill_pour_and_basin_weight` | `level_land` / `remap_land_heights_on` (S4k-causal, S12) | `total_cmp` bit key | 4 neighbours, x wraps | `total_cmp` orders NaN | §7p (`hypsometry_*`) | no | returns pour level and a basin weight, not a filled surface |
| `cartalith_terrain::belt::dissect` `route` | CB-8 `belt::dissect::dissect` (S6) | key + `count << 32 | index` | count-of-push tie (FIFO among equals) | **not opened** | §7p (`belt_causal`) | no | own routing for the carve, separate from hydrology's |
| `cartalith_terrain::belt::structure::graded_fill` | CB-6 `build_structure` (S4k-causal) | f64 | **not opened** | **not opened** | §7p | no | the only f64 flood found |
| `cartalith_terrain::volcano_kinds::fill_new_pockets` | `late_kinds` (S23) | located by grep, **not opened** | - | - | §7p | no | - |
| `cartalith_spatial::colour_paint::fill::pour_point` | colour paint (UI) | f32 `HeapCell` | 4-connected | **not opened** | free (UI tool) | no | outside generation |
| `cartalith_civ::build_water_bodies` (own JS-port `MinHeap`, `wb_seed`/`wb_visit`) | `water_bodies_at` (civ stage 1), render `drawn_water_bodies` (same function? **UNVERIFIED**) | f32 priorities, raise `EPS = 1e-6` in f64 then stored f32 | JS heap order (`<=` sift-up), not index | **not opened** | JS golden (`buildWaterBodies`, PROVENANCE "hand-port carefully") | no | additive `1e-6` raise vs hydrology's 1-ULP raise: the same surface can give different lake extents |
| `cartalith_civ::lake_balance::inflow_fill_level` | civ (lake balance) | located by grep, **not opened** | - | - | §7p (`lake_balance`, `lake_inflow_fill`) | no | - |
| `cartalith_civ::landmark::drainage_basins` | landmarks | located by grep, **not opened** | - | - | ? | no | - |

Shared building blocks with copies: heaps (`erosion::MinHeap`, `civ::MinHeap`, `civ::DijkstraHeap`, `BinaryHeap<Reverse<u64>>`, `OrdF32`, `HeapCell`); the "seed from sea and edges" step appears in at least the hydrology, erosion, glacial, civ and breach floods with different edge rules (wrap/no wrap, 4 vs 8).

## F2. FNV-1a and other hashes (35 production files)

Command: `grep -rlE "0xcbf2_?9ce4_?8422_?2325|0x811c_?9dc5|0x100_?0000_?01b3|0x0100_?0193|16777619|14695981039346656037" --include=*.rs cartalith-native/crates` = 72 files; 35 outside `tests/`, `examples/`, `*tests.rs`.

| Implementation | Callers | Width | Differences that matter |
|---|---|---|---|
| `cartalith_io::atlas::fnv1a32_hex` | atlas keys (`world_key`) | 32-bit, hex string | key format is on disk: cannot change without a migration |
| per-file inline FNV-1a (34 other production files across engine, godot, civ, spatial, io) | digests (world digest in `device_stage_bench`, cache keys `drawn_water_key`, `river_network_key_str`, `river_paint_key`), seeds | 32 and 64 | identical algorithm, re-typed; some hash f32 bits, some bytes; digests used by proof gates must stay bit-identical |
| `cartalith_noise::hash` / `gpu_hash` | all positional noise | 32-bit integer hash (not FNV) | JS golden (`hash`), GPU-safe variant for WGSL |
| `cartalith_terrain` `colour_paint::material::hash2` (SplitMix) | colour paint | 64 | separate mixer |
| `cartalith_hydrology::rough` `mix` (salted) | `Roughness` | 64 | separate mixer, seeded by `"RughRout"` |

## F3. Value noise / fbm (14 rows)

| Implementation | Callers | Precision | Parity | GPU | Differences |
|---|---|---|---|---|---|
| `cartalith_noise::{vnoise, fbm, ridged, ridged_oct}` | terrain (`compute_height`, warp, heterogeneity), climate, erosion | f64 math, JS order | JS golden | WGSL in `cartalith-gpu` shaders | reference |
| `cartalith_noise::{pvnoise, pfbm, pridged}` (periodic) | world-wrap terrain | f64 | JS golden | yes | period wraps x |
| `cartalith_noise::{gpu_hash, gpu_vnoise, gpu_fbm, gpu_ridged, gpu_pvnoise, gpu_pfbm}` | GPU mirrors and `orogen::gully_noise` | f32, GPU-safe integer hash | §7p / free | is the CPU twin of WGSL | different values from the JS-golden set by design |
| `cartalith_gpu::vnoise_grid_cpu`, `gpu_safe_noise_grid_cpu`, `vnoise_grid` | gpu tests only | f32 | - | mirrors | test-only (census §5) |
| `cartalith_terrain::sculpt` `sculpt_fbm`, `sculpt_ridged` (`octave_seed`) | sculpt brushes | **not opened** | JS golden (sculpt goldens exist) | no | own octave seeding |
| `cartalith_terrain::amplify` km-octave noise | `amplify` (LOD detail) | f64 | §7p / free | no | octaves in kilometres, not cells |
| `cartalith_terrain::foreland::planet_noise` | foreland | **not opened** | §7p | no | planet-frame coordinates |
| `cartalith_terrain::belt` arc / culmination / pericline noises | `build_belt` | positional | §7p | no | along-strike 1-D noise |
| `cartalith_terrain::belt::structure::{wander_noise, turn_noise}` | CB-6 | **not opened** | §7p | no | - |
| `cartalith_terrain::orogen::gully_noise` | `apply_orogen_relief` | uses `gpu_hash` | §7p | no | |
| `cartalith_spatial::colour_paint::material::{value_noise, fbm}` | colour paint | **not opened** | free | no | a separate fbm |
| godot `volcano_look::zoom_fbm` | render | not opened | free | no | lane B |
| `cartalith_hydrology::rough` roughness field | routing | f32 | §7p (`rough_routing`) | no | own mixer |

## F4. Distance transforms (chamfer, JFA, Dijkstra) (10 rows)

| Implementation | Callers | Precision / metric | Wrap | Parity | GPU | Differences |
|---|---|---|---|---|---|---|
| `cartalith_terrain::build_age_field` (inline chamfer) | S4h | chamfer 1 / **1.4142** (truncated literal, golden-pinned) | no | JS golden | no | differs from `infer::chamfer_dist`'s full `SQRT_2` |
| `cartalith_terrain::infer::chamfer_dist` | civ lib (x3), `urban_adapter::civ_coast_dist_field`, `climate::tides`, godot lib, `sample_bridge` | f32 store, f64 compare, `SQRT_2` full JS literal | **no** ("World-wrap is not applied") | JS golden | no | wrap missing on worlds (pipeline flag a6) |
| `cartalith_terrain::geology::labelled_boundary_distance` | `belt::build_belt`, geology | f32, `SQRT_2` | **yes** | §7p | no | carries the source label |
| `cartalith_terrain::assign_plates` (JFA Voronoi) | S4c | f32 `best_d2`, `js_round` wrap | yes | JS golden | **yes**: `assign_plates_grid_gpu_with` / `init_gpu_jfa_plates` (CPU fallback on invalid id) | GPU path is one of the two generation GPU kernels |
| `cartalith_gpu::brute_force_nearest_plate` | gpu tests | exact | - | - | oracle | test-only |
| `cartalith_civ::jfa_dist` via `build_coast_sdf` | civ stage 13 | Euclidean JFA, i32/u32 | **not opened** | §7p? | no | 0.81 s on PC (§12.6) |
| `cartalith_terrain::belt::dissect::nearest_free` | CB-8 | two-pass transform | **not opened** | §7p | no | |
| `cartalith_terrain::belt::structure::flank::geodesic` | CB-6 | Dijkstra, `SQRT_2` steps | **not opened** | §7p | no | |
| godot `town_river_census::cs0_edt` | harness | EDT | - | free | no | lane B |
| civ `sea_lanes::land_distance` | sea lanes | not opened | - | §7p | no | lane B |

## F5. Bilinear / bicubic samplers (11 rows)

| Implementation | Callers | Precision | Edge rule | Differences |
|---|---|---|---|---|
| `cartalith_terrain::amplify::samp` | amplify | f64 | clamp | - |
| `cartalith_terrain::amplify::sample_elevation` | amplify, LOD | f64 | clamp | wraps `samp` |
| `cartalith_climate::bil_c` | weather upsample | f32/f64 | `wrap_x` | JS golden |
| `cartalith_climate::bspline_c` | weather upsample (`rain_bspline`) | f64 | `wrap_x` | §7p cubic B-spline |
| `cartalith_climate::coarse_sample`, `sample_arr` | climate, planner | **not opened** | - | - |
| `cartalith_erosion::passes::bilin` | glacial / passes | f32 | clamp | - |
| `cartalith_terrain::planet_window::bilinear` | window crust | f64 | planet frame | - |
| `cartalith_engine::continuous_lod` `sample` | LOD | **not opened** | - | - |
| godot `pack::sample_bilinear`, `render` `bilinear`, `render::sample_arr` | render | not opened | - | lane B |
| `cartalith_assets::lineart::bilinear` | asset lines | not opened | - | lane B |

## F6. Blur (10 rows)

| Implementation | Callers | Method | Edge | Parity | GPU | Differences |
|---|---|---|---|---|---|---|
| `cartalith_terrain::gauss_blur` | S4g base blur, `belt::spread_field`, others | 3 box passes H/V, running sum, `pr = js_round(r/1.6)`; `r < 1` copies | `wrap_x` on worlds | JS golden | **yes**: `gauss_blur_grid_gpu_with` (generation's second GPU kernel), CPU twin `gpu_gauss_blur_grid_cpu` | reference |
| `cartalith_terrain::analysis` `box_h` / `box_v` | `analysis::blur` | box, count-normalised at edges | clamp | free | no | a second box blur with a different edge normalisation |
| `cartalith_terrain::smooth_orogeny` | S4j | own smoothing (**not opened**) | - | JS golden | no | |
| `cartalith_climate::blur_coarse` | weather | 3-tap | - | JS golden | no | |
| `cartalith_terrain::belt::spread_field` | `build_belt` | normalised convolution via `gauss_blur` | as `gauss_blur` | §7p | no | divides blurred value by blurred weight |
| `cartalith_civ::border_terrain::box_blur` | territory | summed-area table, f64 | **not opened** | §7p (`border_friction`) | no | lane B |
| `cartalith_assets::refine::box_blur` | assets | not opened | - | free | no | lane B |
| godot `render::blur_once` | render | not opened | - | free | no | lane B |

## F7. Polyline and polygon geometry (13 rows)

| Implementation | Domain | Differences |
|---|---|---|
| `cartalith_spatial::measure::polygon_area` / `point_in_polygon` | measure tool | f64 |
| `cartalith_spatial::contour::contour_polylines` | contours | marching squares (**not opened**) |
| `cartalith_terrain::vector::trace_coastline` | coast vector, civ `build_coast_reach` | JS golden |
| urban `geom::point_in_poly`, `chaikin`, `simplify` | urban | lane B; `chaikin` also in civ `border_terrain::chaikin` |
| civ `civ_rdp_simplify`, `civ_catmull_rom_sample` | civ ways | lane B |
| point-to-segment distance: `tools::dist2_to_segment`, `colour_paint::seg_dist2`, `context_pick::point_segment`, `sea_site_census::seg_dist`, `labels::distance_to_line`, `sculpt::nearest_on_stroke` | six crates/modules | six copies of one formula; squared vs not, f32 vs f64 not checked per row (**not opened** beyond names) |

## F8. Slope / gradient (9 rows)

`cartalith_terrain::analysis::{slope, aspect, curvature, tpi}`; `cartalith_erosion::passes::slope_at`;
`cartalith_climate::windthrow::slope_at`; civ `slope_at`, `build_slope_field`, `build_raw_slope_field`;
`cartalith_terrain::lava_flows::gradient`; godot `rock_detail_bridge::steepest`. Differences recorded: civ keeps two
slope fields (`build_slope_field` and `build_raw_slope_field`) for different consumers; stencils (central difference
vs max-drop) were **not compared** (bodies not opened beyond civ's names).

## F9. D8 neighbour tables and receivers (5 rows)

| Implementation | Callers | Order | Differences |
|---|---|---|---|
| `cartalith_hydrology` `d8_table` + `d8_receiver` | `compute_flow_with`, `build_channels_routed_with` | first strictly greater drop, scanned dy then dx; `wrap_index` on x | reference for flow |
| `cartalith_erosion` `d8_table` | `stream_power_routing`, `glacial_core` | table **identical** to hydrology's (opened both) | duplicated constant table |
| `cartalith_hydrology::rough` receivers | rough routing | perturbed drops | §7p |
| `cartalith_hydrology::tile` receivers (`tile_flow`) | tile rivers (test-only `tile_rivers`) | **not opened** | |
| `cartalith_erosion::tile` (`tile_erode*`) | EF-3 tile erosion | calls `stream_power_core` with a seeded area | shares the core |

## F10. Flow routing / accumulation (6 rows)

| Implementation | Method | Differences |
|---|---|---|
| `cartalith_hydrology::compute_flow_with` | D8, `flow_sort_desc` (LSD radix, descending, index ties, `-0` canonical), serial f32 accumulation in that order; rain floor 0.05, rescale | JS golden; parallel sort, serial accumulation |
| `cartalith_hydrology::compute_flow_routed_with` | same on a routing surface | used by `refresh_climate`, `sediment_fill` |
| `cartalith_erosion::stream_power_routing` MFD (Freeman 1991) | multiple-flow area, `mfd_area_scatter` parallel by basin | not D8: drainage area differs from `compute_flow_with` on the same field |
| `cartalith_erosion::passes::glacial_core` | ice flux along the fill order | |
| `cartalith_hydrology::tile::tile_flow` | per-tile | **not opened** |
| `cartalith_civ::fresh_river_network_with` | civ's own river tree (when `civ.map_rivers` off) | re-routes the final field with the stored roughness and tilt |

## F11. Tile stores, pyramids and packers (7 rows)

`cartalith_io::atlas::AtlasStore` (disk, IndexedDB layout); `cartalith_io::tiles::{pack_height16, unpack_height16}`,
`TileManifest`; `cartalith_engine::channel_atlas::{pack_rgb8, unpack_rgb8}` (`unpack_rgb8` test-only);
`cartalith_spatial::pyramid` (`ChunkId`, `pyramid_dims`, `tiles_in_view`, `baked_cover`); `cartalith_engine::bake`
`pyramid_tile*`; `cartalith_engine::elevation` (`world_elevation_tile*`, partly test-only); godot LOD RAM caches (lane B).
Differences: two packings of height (16-bit in `io::tiles`, RGB8 in `channel_atlas`); three tile addressings (atlas
`<z>_<col>_<row>`, spatial `ChunkId`, slippy `z/x/y` in `io::slippy` / `engine::slippy_export`, **not opened**).

## F12. Sea-level solvers (4 rows)

| Implementation | Method | Differences |
|---|---|---|
| `cartalith_terrain::apply_world_structure_sea_level` | 2000-bin histogram quantile | JS golden |
| `exact_world_structure_sea_level` (via `world_sea_level(exact)`) | exact quantile | §7p (`belt_causal`) |
| `cartalith_engine::world_sea_level_without` | quantile excluding the arc islands (CB-4b) | §7p |
| `belt::sea_of` | S0 sea on the pre-belt field | §7p |

## F13. Height remaps / hypsometry (3 rows)

`hypsometry::remap_land_heights` / `remap_land_heights_on` (called by `level_land` in S4k-causal and S12),
`hypsometry::soften_belt_skirt`, `orogen::soft_ceiling` / `soft_ceiling_to` / `high_ceiling_top_with`. Differences:
`level_land` runs on the ground before the envelope join on the causal path and on the finished field otherwise (the
same function, two positions in the graph).

## F14. Climate refresh sequences (2 rows)

| Implementation | Order | Parity |
|---|---|---|
| inline tail of the carve block in `generate_terrain_inner` (S19h) | discharge with the old rain -> temperature -> weather -> correctors -> currents | JS golden (reference order) |
| `cartalith_engine::refresh_climate` (S20, `recompute_stale`) | temperature/weather -> discharge with the new rain -> correctors -> currents | §7p (documented divergence) |

## F15. World Structure derivation (2 rows)

`cartalith_engine::world_structure_derived` (read-only, inside generation; gate `enabled && !ws_tect_editable`) and
`cartalith_engine::apply_world_structure_derivation` (writes `p`; gate `enabled && ws_tect_editable`): the same three
formulas (`plates = clamp(js_round(4 + fragmentation*24), 4, 40)`, `vel = tectonic_energy*2`, `volc_count =
js_round(hotspot_density*60)`) typed twice.

## F16. GPU CPU-mirror kernels (one per GPU kernel)

`cartalith_gpu` carries a CPU twin per WGSL kernel (`gpu_warp_grid_cpu`, `gpu_heterogeneity_grid_cpu`,
`gpu_height_grid_cpu`, `gpu_gauss_blur_grid_cpu`, `vnoise_grid_cpu`, `gpu_safe_noise_grid_cpu`, `brute_force_nearest_plate`)
that re-implements the terrain formula in f32 rather than calling `cartalith-terrain` (`cartalith-gpu`'s production
deps are `cartalith-noise` only). Differences: f32 vs the terrain crate's f64/JS order; these exist so GPU output can be
judged by principled equivalence. Two of these kernels run in generation (F4 `assign_plates`, F6 `gauss_blur`); the
rest are bench/test only (census §5).

---

## Top 10 families by implementation count (this lane's rows)

1. F1 depression fill / priority flood - 17
2. F2 hashes (FNV-1a in 35 production files; 5 distinct hash kinds)
3. F3 value noise / fbm - 14
4. F7 polyline / polygon / point-to-segment - 13 (six point-to-segment copies)
5. F5 samplers - 11
6. F4 distance transforms - 10
7. F6 blur - 10 (8 tabled + GPU twin + CPU mirror)
8. F8 slope / gradient - 9
9. F11 tile stores / pyramids / packers - 7
10. F10 flow routing / accumulation - 6 (and F9 D8 tables - 5)

Small but exact duplicates worth naming: F9's D8 table (byte-identical in erosion and hydrology), F15's derivation
formulas, F14's two climate-refresh orders.

## Proposal §8 hypotheses checked

All §8 families were found. Added here: F12 sea-level solvers, F13 hypsometry remaps (one function, two graph
positions), F14 climate refresh orders, F15 World Structure derivation, F16 GPU CPU mirrors, and the heap family inside
F1 (five heap types).

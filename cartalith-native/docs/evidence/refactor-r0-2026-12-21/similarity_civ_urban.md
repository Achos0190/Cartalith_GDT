# R0 similarity input, lane B: `cartalith-civ` and `cartalith-urban`

Tree: `C:/cw/r0` (detached at main `926d06b9`), `cartalith-native/crates/`. Read-only; nothing built, nothing committed.
Purpose: for each family, list every implementation I found and describe the differences. **This file does not judge sameness**; a
later run does. Where I write "same" I mean "I read both and the cited feature matches"; it is not a verdict on mergeability.

How to read the columns.
- **callers**: a measured token count, `grep -rn -w -E '<name>' --include=*.rs . | grep -v -E '^\S+:[0-9]+:\s*//' | grep -v -E 'tests?\.rs|/tests/|_tests\.rs' | wc -l`
  run from `crates/` (workspace-wide, comment lines and test files excluded, **definition lines and inline `#[cfg(test)]` mods included**). So it
  over-counts by the definition and any inline tests, and a common word (`project`, `simplify`, `chamfer`) over-counts by homonyms. "n/m" means not measured.
- **parity-bound**: `JS golden` = ported from the reference and pinned by a golden or hash; `7p` = behaviour behind a deliberate-change switch;
  `free` = this port's own, no JS to match; `UNVERIFIED` = not established.
- **NaN policy**: what I read the code do; `not read` where I did not look.
- Symbols opened are named in the implementation column; line numbers are at `926d06b9` and drift.

---------------------------------------------------------------------------------------------------------------------

## F1. Priority queues and heaps

| implementation | callers | element, precision | tie-break / visit order | NaN | parity-bound | differences from the family |
|---|---|---|---|---|---|---|
| `cartalith_civ::MinHeap` (lib.rs ~510) | 22 (token `MinHeap`, all crates; includes erosion's, see below) | two parallel vectors, `f32` priority and `usize` value | hand-written; sift-up breaks on `<=`, sift-down on strict `<`, copied from the JS heap; the doc says `BinaryHeap` is unsafe here | not read | JS golden (Float32Array priorities) | used by `build_water_bodies`; f32 on purpose |
| `cartalith_civ::DijkstraHeap` (lib.rs ~7271) | 5 | the same shape with `f64` priority | same sift rules | not read | JS golden (a plain JS array heap) | doc: reusing the f32 heap would diverge; used by `road_dijkstra_multi` |
| `cartalith_urban::astar` private `push`/`pop` (astar.rs) | 6 (token `astar`) | `Vec<(usize, f64)>`, one array of pairs | same sift rules; the 8-direction `DIRS` order is load-bearing | cells with NaN or Infinity cost never relax (pinned by goldens) | JS golden | a third copy of the same JS heap, array-of-pairs layout |
| `cartalith_erosion::MinHeap` (lib.rs ~519; outside my crates, read for comparison) | within the 22 | one array of `(f32, i32)` pairs, moving-hole sift (2026-11-15) | same comparisons as the JS swap form, held to it by `minheap_matches_the_swap_form_pop_for_pop` | `debug_assert!` refuses a NaN priority (Ruling JP) | JS golden | NaN is an assertion here; `i32` value; a fourth copy of the same heap |
| `way_merge::Key(f64, usize)` in `std::collections::BinaryHeap` | n/m | `f64` cost, `usize` cell | reversed `total_cmp`, ties to the lower cell index | `total_cmp`, so NaN is ordered, not skipped (UNVERIFIED how NaN is produced) | free (a post-reference pass) | the only civ heap that is std `BinaryHeap`; also imported by `sea_lanes::search` (`Key`, `Window`, `window_for`) |
| `city_states::Front(f64, usize, usize)` in `BinaryHeap` | n/m | `f64`, sphere index, cell | `total_cmp` on cost, then sphere, then cell | `total_cmp` | free | a three-key tie-break; carries the sphere id in the key |
| `cartalith_urban::setback::bridge_roads` (setback.rs ~700) | n/m | `BinaryHeap<Reverse<(u64, usize)>>` with the `f64` bits as `u64` | bits order (equal to numeric order for non-negative floats), then node | cannot hold a negative or NaN meaningfully (UNVERIFIED) | free | a Dijkstra over the street graph, not a grid; the float-as-bits trick appears nowhere else I read |
| `cartalith_civ::trade::dijkstra` (trade.rs ~1219) | n/m | linear-scan O(n^2) Dijkstra over an adjacency list, no heap | strict `<`, lowest node index wins | not read | free | no priority queue at all |
| other crates, listed not read: `cartalith-erosion` `construction.rs` (`OrdF32`, `BinaryHeap`, `SwapHeap`); `cartalith-hydrology` `BinaryHeap<Reverse<..>>` at lines ~411, 428, 6031; `cartalith-spatial` `colour_paint/fill.rs` `HeapCell`; `cartalith-terrain` `belt/dissect.rs`, `belt/structure.rs`, `flank.rs`, `edifice_pits.rs`, `hypsometry.rs`, `orogen.rs`, `volcano_kinds.rs`; `cartalith-godot` `way_census.rs`, `river_stroke.rs` | | | | | | UNVERIFIED: located by grep for `BinaryHeap`, bodies not opened |

Command for the heap-name scan: `grep -rn -E 'BinaryHeap|MinHeap|DijkstraHeap' --include=*.rs cartalith-*/src | grep -v -E '^\S+:[0-9]+:\s*//'`.
The JS-faithful hand heap exists **four times** (civ `MinHeap` f32, civ `DijkstraHeap` f64, urban `astar`, erosion `MinHeap`), each with a different element layout and precision.

## F2. Shortest-path kernels on grids

| implementation | callers | element, precision | tie-break / visit order | NaN / infinity | parity-bound | differences |
|---|---|---|---|---|---|---|
| `civ::road_dijkstra_multi` (lib.rs ~7461) | 8 | cost `&[f32]` read as `f64`; step `(SQRT_2 or 1) * 0.5 * (cost[i] + cost[j])` in f64; **distance stored as f32**; `visited[]` | 8 neighbours in dy-then-dx loop order; wrap by `jsmath::wrap_index` when `world`; optional `edge_cost` closure; `want_prev`; `stop_at` (ET-D4) | infinite cost cells impassable | JS golden | the one kernel; wrappers below |
| `civ::road_dijkstra` | 22 | calls the multi with one source | same | same | JS golden | single-source |
| `civ::road_dijkstra_until` | 4 | calls the multi with `stop_at` | same | same | free | early exit |
| `civ::tools::civ_dijkstra_path*` (885, 1024, 1045 whole-map oracle), `civ_route_leg` | 28 and 4 | wraps the kernel through a per-leg cost grid (`civ_route_cost_grid`, `CostGrid`) | as the kernel | as the kernel | free (route tool) | adds mode, guide, gravity and way discounts to the cost grid before the kernel |
| `civ::way_join` uses at 486, 578, 598 | within the 22 | the kernel on the router's own `CostGrid` | as the kernel | as the kernel | free | costs candidates on the router's grid so the join and the router agree |
| `civ::way_merge::search` | n/m | windowed, `f64` throughout, `Key` heap, `done[]`, `prev`; cell cost multiplied by `reuse_factor` for `laid > 0`; skips non-finite cells | ties to lower cell index | skips non-finite | free | **not** the kernel: windowed, f64 distance, different step helper `way_merge::step` |
| `civ::sea_lanes::search` | n/m | near-copy of the above: windowed, `Key` heap, `done[]`, `prev`; step from `inp.base(gi, gj, dx, dy)` times the mean of two `mult()` values with REUSE and THREAD factors | same | not read | free | shares `Key`, `Window`, `window_for` with `way_merge` |
| `civ::city_states::spheres` | n/m | multi-source sweep with the kernel's 8-neighbour step formula, an `edge` option and weights; `Front` heap | cost, sphere, cell | `total_cmp` | free | multi-source with owner labels |
| `urban::astar::astar` (astar.rs ~140) | 6 | `f64` cost raster; step `dl * 0.5 * (cost[i] + cost[ni])`; frontier `g + 0.9 * js_hypot`; asserts out-of-range; `None` if `came[goal] < 0` | `DIRS` order | NaN or Infinity cells never relax | JS golden | A* with a 0.9 heuristic weight (the others are Dijkstra); the same step rule as civ's kernel written again |
| `civ::territory_sweep_batched` | n/m | per-capital `road_dijkstra` on the travel cost, weight `1 + ln(1 + pop/15000)`, batch bounded by a 64 MiB budget | settlement order | n/m | JS golden for the base rule (UNVERIFIED for the batching) | a consumer of the kernel, listed because it re-implements the "lowest effective distance wins" merge |
| `civ::build_road_network` / `civ_hierarchical_network_topology*` | test-only and driver | consumers of the kernel on the downsampled routing grid | n/m | n/m | JS golden | not new kernels |

Duplicated step rule. The expression `(dx != 0 && dy != 0 ? SQRT_2 : 1) * 0.5 * (cost[i] + cost[j])` is **written out** in at least: `road_dijkstra_multi`, `way_merge::step`,
`way_merge::path_cost` (uses `is_diag`), `way_join::path_cost` (treats a wrap step as one cell via `dx > 1 -> 1`), `sea_lanes` (as `base(..) * mean mult`),
`city_states::spheres`, and `urban::astar` (as `dl * 0.5 * ...`). Command: `grep -rn -E '0\.5 \* \((cost|c)\[' --include=*.rs cartalith-civ/src cartalith-urban/src | grep -v tests` (the exact variable names differ; I read each site by name above, I did not run this grep as written, so treat the list as read-by-hand).

Path-cost helpers: `way_merge::path_cost(cost, path, rw, world)` (way_merge.rs ~191) and `way_join::path_cost(cost, rw, cells)` (way_join.rs ~165). Callers (token count, `path_cost`): 20 (includes tests-in-file definitions and other crates' homonyms; UNVERIFIED).

## F3. Journey planner, sea lanes, river legs

| implementation | callers | what it does | differences |
|---|---|---|---|
| `civ::jp_plan`, `jp_plan_ex`, `jp_plan_full` (lib.rs ~19090, ~19145) | n/m | plans a journey over a `JpWorld` with stage derivation | stateless; planner cost rules live in ~9 000 lines I did not read, so I cannot say whether it contains its own path search (UNVERIFIED) |
| `civ::jp_reroute_for_mode` (class B: tests only) | tests | reroutes for a mode | superseded path (see census section 5.2) |
| `civ::river_stretch::jp_apply_river_legs` (class B) | tests | river legs of a journey | reading rules for river current (Ruling IM); no tests inside its own file |
| `civ::sea_lanes::civ_sea_routes_lanes` | driver | sea routes using `sea_lanes::search` and `road_dijkstra` at lib.rs ~11147 | uses both kernel (`road_dijkstra`) and the windowed `search` |
| `civ::civ_sea_routes` (class B) | tests | the older sea route builder | test oracle |
| `urban::setback::bridge_roads` | n/m | Dijkstra over the street graph between crossings and the market | a graph (not grid) search; see F1 |

## F4. Flood fills and connected components

| implementation | callers | connectivity | stack / queue | wrap and bounds | label type | parity-bound | differences |
|---|---|---|---|---|---|---|---|
| `civ::build_water_bodies` (lib.rs ~815-860) | 73 (token; includes callers in godot) | 4-neighbour via `cc_visit` order -x, +x, then y | `Vec` stack, LIFO | y-bounds checked; x-wrap via `jsmath::wrap_index`; reports `touches_boundary` | water-body class bytes | JS golden | the reference flood |
| `civ::water_body_topology` (~1151; class B) | tests | 4-neighbour, array `[(-1,0),(1,0),(0,-1),(0,1)]` | not read | x-wrap by modulo | not read | JS golden (UNVERIFIED) | wrap by `%` instead of `wrap_index` |
| `civ::apply_lake_area_floor` (~1385) | n/m | 4-neighbour via an `nb4` closure; two floods | not read | not read | | free | closure-based neighbours |
| `civ::build_landmass_quality` (~2490) | n/m | **8-neighbour**, dy/dx loops | not read | x-wrap by double modulo | | JS golden (UNVERIFIED) | the only 8-neighbour flood in civ apart from `labels/range.rs` |
| `civ::label_land_components` (~5614) | 5 | 4-neighbour with `DX4 = [1,-1,0,0]`, `DY4 = [0,0,1,-1]` | stack | not read | `i32` labels | free; tests pin that diagonal-only islands are separate | neighbour order differs from `cc_visit` |
| `civ::lake_balance::nb4(i, gw, gh, wrap)` (lake_balance.rs ~127) | n/m | 4-neighbour iterator with a `wrap` flag | n/m | `wrap` flag | | 7p (`lake_balance`) | a neighbour iterator rather than a loop table |
| `civ::labels::lake_features_styled` (labels.rs ~1598) | n/m (`lake_features` is class B) | 4-neighbour, no wrap | stack | none | `water == 2` cells | free | no wrap, unlike the water-body flood |
| `civ::landmark::pool_lake` (landmark.rs ~4355) | n/m | 4-neighbour via `c.nb` | stack | context-supplied | | free | neighbours come from a context table |
| `civ::landmark::natural_kinds` (~284) | n/m | 4-neighbour, intact-forest patch areas | | | | free | |
| `civ::labels::range` (range.rs ~85) | n/m | 8-neighbour, no wrap, a `high` mask | | none | | free | |
| `civ::wildlife` ecoregions (~385) | n/m | 4-neighbour TPI with a `wrap` flag | `stack` | `wrap` flag | | free | |
| `civ::border_terrain::snap_seams` | n/m | three `VecDeque` BFS passes, 4-neighbour via `nbrs` | queue | via `nbrs` | | free | BFS where the others are DFS |
| `civ::sea_lanes::land_distance` | n/m | BFS `VecDeque`, 8-neighbour, `u16` cap 4095 | queue | wrap | `u16` distance | free | a flood that returns a distance (see F5) |
| `civ::timeline` ~961 | n/m | graph BFS and stack (betweenness, see F7) | | | | JS golden | graph, not grid |
| `urban::cleanup::prune_components` | n/m | `HashMap` adjacency, LIFO | stack | | | JS golden (UNVERIFIED) | graph components over a hash map |
| urban graph traversals: `cleanup::reaches_without`, `cleanup.rs` ~393, `graph.rs` ~725, `setback.rs` ~588, `stretch.rs` ~703, `wallhug.rs` ~551 | n/m | graph | | | | mixed | listed by location; bodies not read, UNVERIFIED which are the same |
| other crates (named, not read): `erosion::construction::flood4`, `terrain::belt::structure::components`, `godot::paint_bridge::components`, `assets::lineart::label_components`, `godot::peak_refit_harness::lake_components` | | | | | | | UNVERIFIED |

Search command: `grep -rn -E 'DX4|DY4|nb4|cc_visit|flood|components|stack\.pop' --include=*.rs cartalith-civ/src cartalith-urban/src | grep -v -E 'tests?\.rs|_tests'`
followed by opening each hit.

Union-find: one hit in the workspace (`grep -rn -E 'fn (find|union|uf_find)\b' --include=*.rs cartalith-*/src`): `civ::trade::RoadComponents` (`find`, `union`, `connected`, trade.rs ~485-505).

## F5. Distance fields

| implementation | callers | method | precision | wrap | parity-bound | differences |
|---|---|---|---|---|---|---|
| `civ::jfa_dist` (lib.rs ~2838) | 5 | jump flood; `i32` coordinates, `u32` squared distance, `1e9` sentinel, strict `<` | `u32` d2 | none | JS golden | exact Euclid, not chamfer |
| `civ::build_coast_sdf` (~2943) | n/m | two `jfa_dist` under `rayon::join` | | none | JS golden | signed |
| `civ::civ_ocean_dist_field` (~3406) | n/m | calls `terrain::infer::chamfer_dist` | | n/m | free | delegates to terrain |
| `civ::landmark::natural_kinds::chamfer_km` (~191) | 2 | chamfer, `f32`, forward and backward passes up to `CHAMFER_MAX_SWEEPS`, uses `c.nb` | `f32` | context | free | km units |
| `civ::landmark::raised_kinds::chamfer` (~90) | within 20 (`chamfer` token) | chamfer, `f32`, plus carries labels; no x-wrap; a "ponytail" note | `f32` | none | free | labels travel with the distance |
| `civ::sea_lanes::land_distance` | n/m | BFS, 8-neighbour, `u16` cap 4095 | `u16` | yes | free | BFS rather than chamfer |
| `urban::site::chamfer` (site.rs ~331) | within 20 | chamfer, `f64` | `f64` | none | JS golden (UNVERIFIED) | |
| `urban::wallhug::chamfer_grid` (~336) | 3 | chamfer, `u32` | `u32` | none | free | integer cells |
| `civ::urban_adapter::civ_coast_dist_field` (~2210; class B) | tests | | | | | |
| `civ::resource_copper_dist` (~2251) | n/m | a per-resource distance | | | | UNVERIFIED how it computes |
| `civ::nearest_land_dist` (~17533, a test helper) | tests | | | | | |
| other crates (named, not read): `terrain::infer::chamfer_dist` (15 tokens workspace-wide), `assets::lineart::edt`, `godot::render::coast_distance`, `godot::sea_site_census::land_distance`, `godot::town_river_census::cs0_edt`, `gpu` `jfa_plates` | | | | | | UNVERIFIED |

Seven distance transforms in civ and urban alone (`jfa_dist`, `chamfer_km`, `raised_kinds::chamfer`, `land_distance`, `site::chamfer`, `chamfer_grid`, plus `terrain::infer::chamfer_dist` reached through
`civ_ocean_dist_field`) with three element types (`u32`, `u16`, `f32`, `f64`) and different wrap rules.

## F6. Polygon and polyline utilities

### Point-to-segment distance

| implementation | callers | form | degenerate rule | precision | parity-bound |
|---|---|---|---|---|---|
| `urban::geom::dist_pt_seg` | 64 (token) | distance, clamped `t` | degenerate when `l2 < 1e-12` | `f64`, `js_hypot` | JS golden |
| `civ::tools::dist2_to_segment` | 2 | squared distance | guard `1e-18` | `f64` | free |
| `civ::way_join::project` | 207 (token `project` is noisy, not usable) | returns `(k, t, x, y, d)` and uses plain `hypot` | not read | `f64` | free |
| `civ::town_freeze::seg` (private) | n/m | distance and `t` | not read | `f64` | free |
| `urban::field::dist_to_line` | n/m | polyline minimum over `dist_pt_seg` | not read | `f64` | free |
| `urban::growth::dist_to_line` | n/m | polyline minimum over `dist_pt_seg`, uses `js_min`; `Infinity` for fewer than two points | | `f64` | JS golden (UNVERIFIED) |
| `civ::labels::distance_to_line` (labels.rs ~449) | n/m | polyline minimum, tuples `(f64, f64)`, own `l2` | | `f64` | free |
| other crates: `godot::context_pick_bridge::point_segment`, `infra_tools_bridge::seg_dist`, `sea_site_census::seg_dist`, `spatial::colour_paint::seg_dist2` | | | | | UNVERIFIED (named by grep) |

### Point in polygon, area, centroid

| implementation | callers | notes |
|---|---|---|
| `urban::geom::point_in_poly` | 86 | crossing number; `n = 0` gives false; JS golden |
| `urban::geom::poly_area` | 55 | signed shoelace / 2 |
| `urban::geom::poly_centroid` | 81 | area centroid; falls back to the vertex mean when `|2A| < 1e-9` |
| `civ::town_freeze::inside` (private) | n/m | even-odd, equivalent to `point_in_poly` by reading (UNVERIFIED by test) |
| `civ::town_freeze::area` (private) | n/m | `|geom::poly_area|`, absolute value |
| `civ::town_freeze::centroid` (private) | n/m | **vertex mean**, not the area centroid; differs from `poly_centroid` |
| `spatial::geo::point_in_ring` (geo.rs ~205), `spatial::measure::point_in_polygon` (measure.rs ~179) | | other crate; not read |

### Segment intersection, hull, clipping, offset

| implementation | callers | notes |
|---|---|---|
| `urban::geom::seg_int` | 56 | denominator guard `1e-12`, parameters accepted in `[-1e-9, 1 + 1e-9]` |
| `urban::geom::clip_convex` | class B (tests) | Sutherland-Hodgman style, convex clip |
| `urban::geom::convex_hull`, `poly_self_intersects` | n/m | |
| `urban::geom::inset_poly` | n/m | miter offset; rejects area < 15 or a self-intersection with <= 60 vertices |
| `urban::geom::ensure_ccw` | n/m | |
| `urban::wallhug::taut_hull`, `subdivide_runs`, `simplify_out` | n/m | `simplify_out` (~893): DP biased inward by `orient`, over `dist_pt_seg` |
| `urban::fortify::densify_loop` | n/m | resampling |

### Simplify and smooth

| implementation | callers | element | rule | differences |
|---|---|---|---|---|
| `urban::geom::simplify` | 23 (token, includes homonyms) | `Vec2` | iterative DP, distance `dist_pt_seg` (to the **segment**), `mx` initialised at -1 with `d > mx`, `keep` flags | JS golden |
| `civ::civ_rdp_simplify` (lib.rs ~9915) | 3 | `(f64, f64)` | the same stack form, but the distance is the perpendicular distance to the **infinite line** (`|cross| / sqrt(l2)`); degenerate case uses `js_hypot` | differs from `geom::simplify` in the distance definition |
| `urban::wallhug::simplify_out` | n/m | `Vec2` | DP with an inward bias | a third DP |
| `urban_adapter.rs` ~2100 and ~3172 stacks | n/m | | a stack-based bisection and another stack walk | UNVERIFIED whether either is a DP |
| `civ::civ_catmull_rom_sample` (~9992) | 23 | `(f64, f64)` | chord-length Barry-Goldman; dedups repeated points (a documented parity-neutral deviation) | free |
| `civ::civ_smooth_path` (~10195) | n/m | | | free |
| `urban::geom::chaikin` | 18 (token, shared with border_terrain's) | `Vec2`, open or closed | JS golden | |
| `civ::border_terrain::chaikin` (~959) | within the 18 | `(f32, f32)`; `p.len() < 3` passes through; closed means first == last | different element type and closing convention from `geom::chaikin` |
| `civ::labels::smooth_course` (~419) | n/m | `(f64, f64)` | resample every quarter of the mean advance then box-average over `LINE_LABEL_SMOOTH_ADV` advances, the window shrinking at the ends | a moving average, not a subdivision |
| `infra_tools_bridge::uniform_catmull_rom` (godot) | | | a second Catmull-Rom with uniform parametrisation (UNVERIFIED) |

Vec2 vs tuple. urban uses its own `geom::Vec2` (`#[derive]` with `add`, `sub`, `lerp`, ...). civ re-exports an urban `Vec2` in `urban_adapter` but uses raw
`(f64, f64)` and `(f32, f32)` tuples in `lib.rs`, `labels`, `border_terrain`, `way_join`. `town_freeze` defines its **own** `add`/`sub`/`len`/`rot` on `Vec2` (private helpers) beside the type.

## F7. Graph algorithms on settlements (betweenness and adjacency)

| implementation | callers | notes |
|---|---|---|
| `civ::timeline::civ_betweenness_from_adjacency` (timeline.rs ~957) | n/m | Brandes; one BFS per source; raw un-normalised; `sigma[v] / js_max(1e-9, sigma[w])` | JS golden |
| `civ::civ_network_betweenness` (lib.rs ~8870) | n/m | builds an insertion-ordered adjacency from `pairs`, skips out-of-range and self pairs, calls the timeline function, divides by `(n-1)(n-2)` when `n > 2`; its doc says the two reference copies agree because every stacked `w` has `sigma[w] >= 1` | a wrapper, with the comment recording that two JS copies exist |
| `civ::timeline::civ_proximity_adjacency` (~905) | n/m | adjacency from proximity | |

## F8. Grid samplers, slope and neighbour lookups

| implementation | callers | form | precision | edge rule | parity-bound |
|---|---|---|---|---|---|
| `civ::slope_at` (lib.rs ~287, private) | n/m | central difference `js_hypot((r-l)*0.5, (d-u)*0.5)` | `f64` from `f32` field | clamp at y; x-wrap `(x + gw - 1) % gw` when `world`, else clamp | JS golden (a measured 1-ulp `Math.hypot` divergence documented) |
| `civ::build_slope_field`, `build_raw_slope_field` (~3020) | n/m | per cell `slope_at`, scaled by `gw` or raw; `f32` store | `f32` | as `slope_at` | JS golden |
| `civ::build_travel_cost` (lib.rs ~7347) | n/m | slope by `((xr - xl) * 0.5).hypot((yb - yt) * 0.5)` with **plain `.hypot`**, cost `1 + 50 * slope^2` as `f32`; clamps in x always (no wrap) | `f32` | clamp in x and y, **ignores `world` wrap** | JS golden (the reference's `buildTravelCost`) | a second slope stencil, not `slope_at`, with different hypot and no wrap |
| `civ::civ_routing_grid` (~8266) | n/m | downsample by nearest cell `((x / sc) as usize).min(gw - 1)` | `f32` | clamp | JS golden (UNVERIFIED) |
| `urban::field::sample_field` (field.rs ~739) | n/m | **not a grid sampler**: it samples a direction field along a line (`DirectionField`, `Site`, market, `max_rf`, `step`) and returns grains | | | free | named for the family; unrelated to bilinear |
| `civ::urban_adapter::um_terrain_ctx_box`, `um_water_ctx_box` (~2135 and ~2192) | n/m | a coarse 22 m local heightfield bilinearly sampled from the map relief | | | JS golden (the reference's `_umTerrainCtx`) | |
| `civ::urban_adapter` water-edge contour code (~2060-2125) | n/m | marching squares over the bilinear field with edge refinement by halving (`SHORE_REFINE_M`, `SHORE_REFINE_DEPTH`) | | | free (Ruling HN) | |

I did not find a shared bilinear or nearest-sample helper in civ or urban by name (`grep -rn -i -E 'fn [a-z0-9_]*(bilinear|bicubic|sample_(field|grid|at|bil)|field_at|value_at|grid_at)' cartalith-civ/src cartalith-urban/src --include=*.rs`
returned only `urban::field::sample_field` and test names), so bilinear sampling is inline in each user. UNVERIFIED how many inline copies there are.

## F9. Spatial indices

| implementation | callers | structure | metric | wrap | parity-bound |
|---|---|---|---|---|---|
| `civ::RoadProximityIndex` (lib.rs ~9602) | 5 | `Vec<Vec<(f64, f64)>>` buckets, 3x3 query | `powi(2).sqrt()` (not `js_hypot`) | none | free |
| `civ::landmark::Buckets` (landmark.rs ~2762) | 11 | the same bucket structure | world-wrap `dx`; `fits` checks 3x3 | yes | free |
| `civ::landmark::WayGrid` (~2599) | 9 | per-cell way count and rank rasters | | | free |
| `civ::junction::civ_junctions` grid | n/m | `HashMap<(i32, i32), Vec<..>>` of densified samples | `.hypot` | n/m | free |
| `civ::border_terrain` buckets (~852) | n/m | `HashMap<(i32, i32), ..>` | | | free |
| `civ::way_audit::SegIndex` | 5 | `HashMap<(i64, i64)>` of segments with run-end flags | | | free |
| `urban::graph::Graph.grid` | n/m | `HashMap<(i64, i64), Vec<usize>>`, 26 m cell, `cells_for_seg` | | | JS golden (the reference graph) |
| `urban::wallgap::SegGrid` | 4 | `HashMap<(i32, i32)>`, ring search | | | free |
| JP `road_cells` and `road_sources` in the planner | n/m | `HashMap<(i64, i64)>` | | | free |
| other crates: `cartalith-assets` placement and scatter buckets; `cartalith-engine/bake.rs` | | | | | UNVERIFIED |

Key types differ across the family: `(i32, i32)`, `(i64, i64)`, and a flat `Vec<Vec<..>>` indexed by cell; hash maps use the default SipHash `HashMap` (iteration order is not
deterministic across runs, so an iterated result would be, UNVERIFIED where any index is iterated rather than looked up).

## F10. RNG, hashing and seed derivation

| implementation | callers | form | notes |
|---|---|---|---|
| `cartalith_rng::Mulberry32` | n/m (37 non-comment civ lines mention `cartalith_rng::`) | the one generator | all of the below build on it |
| `civ::civ_name_rng` (lib.rs ~6995) | 22 | `Mulberry32::new(raw == 0 ? 1 : raw)` from `CIV_NAME_RNG_SEED_INPUT * 31337 + 999` | the shared name stream (census section 6) |
| `civ::civ_continent_name_rng` (~2663) | n/m | same zero guard, seed 54321 based | |
| `civ::labels::civ_lake_name_rng` (labels.rs ~1567) | n/m | same zero guard | **three copies of "seed zero becomes one"** |
| `civ::naming::world_name` and `world_name_styled` | n/m | `seed * 0x9E3779B1 + 0x517CC1B7`, 0 becomes 1 | |
| `civ::landmark::raised_kinds::founder_name` | n/m | `(tid ^ TOMB_NAME_SALT) * 0x9E3779B97F4A7C15 ^ GENERATOR_VERSION`, folded to `u32` | a different mix constant |
| `civ::junction::JUNCTION_STREAM_SEED` | n/m | `0x4A554E43 ^ settlements.len()` into `Mulberry32` | a seeded side stream |
| `urban::rng::stream(seed, label)` | 18 (`Substream`) | `Mulberry32::new(seed ^ fnv1a(label))`; `fnv1a` over UTF-16 units; `Substream` has `u`, `range`, `int`, `pick`, `norm` (Box-Muller via `geom::js_log` and `js_cos`), `logn` | the per-label stream design; civ has no equivalent |
| `urban::rng::fnv1a` | 36 (shared token with `town_freeze::fnv1a64` tokens, see below) | 32-bit FNV-1a over UTF-16 units | |
| `civ::town_freeze::fnv1a64` | 6 | 64-bit FNV-1a over bytes (`0xcbf29ce484222325`, prime `0x100000001b3`) | its doc says it matches `hash_model` and `SAVEFILE_COMPAT.md` section 13.3.4; **but** `urban::hash_model` uses the 32-bit `fnv1a` over a joined string, so "one hash function" means one family, two widths (UNVERIFIED that this is the intended reading) |
| `civ::landmark::refined_view::Fnv` (~309) | n/m | 64-bit FNV-1a, same constants | **a second 64-bit FNV-1a in civ** |
| `civ::name_style` (~781) | n/m | 64-bit FNV-1a inline loop, same constants | **a third** |
| `civ/examples/_memlane_peak.rs::fnv` | example | 64-bit FNV-1a | a fourth (example only) |
| `godot::asset_bridge::fnv1a64` (~451), `godot::asset_store::fnv` (~154), `assets::raster::fnv` (test), `godot::device_stage_bench::fnv`, `godot::fh_r2_baseline::Fnv` | | 64-bit FNV-1a each | outside civ and urban; named by grep (`grep -rn -i -E 'fnv|0xcbf29ce4|0x100000001b3|0x01000193' --include=*.rs .`), not opened |
| `cartalith_noise::hash(x, y, s)` | 1 civ use (`urban_adapter.rs` ~3232) | integer lattice hash returning `f64` | used once; `spatial::colour_paint::material::hash2` is a different hash in another crate |

## F11. JS-math helpers and libm calls

Counts, non-comment non-test code in each crate (script `libm_use.py`, which strips `#[cfg(test)]` modules and test files and counts regex matches; run `python -I libm_use.py` from `crates/`):

| call | civ | urban |
|---|---|---|
| `.hypot(` | 62 | 4 |
| `js_hypot(` | 44 | 16 |
| `.exp()` | 10 | 1 |
| `js_exp(` | 3 | 6 |
| `.ln()` | 9 | 0 |
| `js_log(` | 0 | 1 |
| `.sin()` | 9 | 7 |
| `js_sin(` | 1 | 30 |
| `.cos()` | 11 | 9 |
| `js_cos(` | 1 | 29 |
| `.atan2(` | 8 | 10 (urban: `field.rs` 8, `wallhug.rs` 2; `field.rs` is a port-own module) |
| `js_atan2(` | 2 | 10 |
| `.round()` | 81 | 5 |
| `js_round(` | 106 | 20 |
| `js_min(` / `js_max(` | 77 / 131 | 95 / 74 |
| `.sqrt()` | 49 | 25 |
| `.powf(` | 26 | 1 |

(The scratch file's figures; an earlier raw `grep` without test stripping gave different totals, e.g. civ `.hypot(` 65 and `js_hypot(` 43, because that run included inline tests and comment lines; the table above is the stripped one.)

Reading. **Urban is almost fully on the `js_*` helpers** (its `sin` and `cos` are 59 `js_*` calls against 16 plain; `field.rs` uses plain `atan2` 8 times while `fortify.rs` uses `js_atan2`). The `js_*` libm functions come from `cartalith_jsmath` (`pub use libm::{js_acos, js_atan, js_atan2, js_cos, js_exp, js_log, js_log10, js_sin}`, jsmath `lib.rs` line 57); **civ is mixed**: 62 plain `.hypot(` against 44 `js_hypot(`, 10 plain `.exp()` and only 3 `js_exp(`, 9 plain `.ln()` and no `js_log`. The civ `lib.rs` comment says the plain calls are deliberately outside the `js_hypot` chain; I did not verify each of the 62 sites against a golden. Where civ is bit-sensitive and it matters, it uses `js_hypot` (documented: `slope_at`, a measured 1-ulp difference, table in the `slope_at` doc).

Definitions and re-exports. `civ` has `pub(crate) use cartalith_jsmath::{js_hypot, js_round}` at the top of `lib.rs` plus `smoothstep` taken from jsmath (its own copy was removed earlier). `urban::geom` re-exports `js_acos, js_cos, js_exp, js_hypot, js_log, js_log10, js_max, js_min, js_round, js_sin, js_truthy_num` and **defines its own `js_or` and `js_num_cmp`**; those two are not in jsmath (UNVERIFIED: I did not check jsmath's export list for equivalents).

Small helpers defined more than once (by name, `grep -rn -E 'fn (clamp01|clamp|lerp|smoothstep|mix|sat)\b' cartalith-civ/src cartalith-urban/src`): `civ::clamp01` (lib.rs ~2972, private),
`urban::rules::clamp(v, lo, hi)` (rules.rs ~64, public), `urban::geom::Vec2::lerp`; `civ` uses `jsmath::smoothstep`. `civ::terrain_ruggedness_d` (lib.rs ~3032) is a public primitive that `military` uses (the reference's shared primitive).

## F12. Duplicates across crates, named on both sides

Only items I opened on both sides or identified by an exact name are listed. "Opened" means I read the definition; "named" means a grep hit.

| civ or urban symbol | other crate symbol | status |
|---|---|---|
| `civ::MinHeap` and `civ::DijkstraHeap`, `urban::astar` heap | `erosion::MinHeap` (lib.rs ~519, opened) | the same JS heap four times; element layouts differ (see F1) |
| `civ::jfa_dist` | `gpu` `jfa_plates` (named) | a jump flood in another crate; UNVERIFIED relationship |
| `civ::civ_ocean_dist_field` -> `terrain::infer::chamfer_dist` | itself a cross-crate call, not a duplicate | civ delegates |
| `urban::geom::point_in_poly`, `poly_area` | `spatial::geo::point_in_ring`, `spatial::measure::point_in_polygon` (named) | UNVERIFIED differences |
| `urban::geom::dist_pt_seg`, `civ::tools::dist2_to_segment`, `civ::way_join::project` | `godot::context_pick_bridge::point_segment`, `godot::infra_tools_bridge::seg_dist`, `godot::sea_site_census::seg_dist`, `spatial::colour_paint::seg_dist2` (named) | at least eight point-to-segment distances in the workspace |
| `civ::town_freeze::fnv1a64`, `civ::landmark::refined_view::Fnv`, `civ::name_style` inline FNV | `godot::asset_bridge::fnv1a64`, `godot::asset_store::fnv`, `godot::fh_r2_baseline::Fnv`, `godot::device_stage_bench::fnv`, `assets::raster::fnv` (test) (named) | the 64-bit FNV-1a offset basis and prime appear in at least eight places |
| `civ::label_land_components`, `civ::build_water_bodies` | `erosion::construction::flood4`, `terrain::belt::structure::components`, `godot::paint_bridge::components`, `assets::lineart::label_components`, `godot::peak_refit_harness::lake_components` (named) | connected-component labelling in six crates |
| `civ::build_coast_sdf`, `urban::site::chamfer` | `terrain::infer::chamfer_dist`, `assets::lineart::edt`, `godot::render::coast_distance`, `godot::sea_site_census::land_distance`, `godot::town_river_census::cs0_edt` (named) | distance transforms in four crates |
| `civ::labels::smooth_course` and `civ::civ_catmull_rom_sample` | `godot::infra_tools_bridge::uniform_catmull_rom` (named) | two Catmull-Rom parametrisations |

## 10. Top 10 duplicate families by size (largest first, as best I can count)

Size = number of separate implementations, scaled by how much code each carries. This ranking is **my judgement** from the tables above, not a measured quantity.

1. Connected-component and flood fill (F4): at least 14 implementations inside civ and urban and six more named in other crates; three neighbourhood conventions (4-neighbour, 8-neighbour, graph), DFS and BFS, wrap by `wrap_index`, by modulo, by flag, or none.
2. Point-to-segment distance and polyline distance (F6): at least eight in the workspace, four in civ and urban plus two `dist_to_line` variants and `distance_to_line`.
3. Distance transforms (F5): seven in civ and urban (`jfa_dist`, `chamfer_km`, `raised_kinds::chamfer`, `land_distance`, `site::chamfer`, `chamfer_grid`, `terrain::infer::chamfer_dist` through civ), four element types, plus four in other crates.
4. 64-bit FNV-1a (F10): at least eight places carrying the same two constants.
5. Grid Dijkstra step rule (F2): the one kernel plus six restatements of the same step formula (`way_merge::step`, `way_merge::path_cost`, `way_join::path_cost`, `sea_lanes`, `city_states::spheres`, `urban::astar`).
6. JS-faithful binary heap (F1): four copies (civ f32, civ f64, urban pairs, erosion pairs) plus two std `BinaryHeap` forms in civ and a third in urban.
7. Polyline simplify and smooth (F6): `geom::simplify` (segment distance), `civ_rdp_simplify` (line distance), `wallhug::simplify_out`, three smoothers (`chaikin` twice with different element types, `smooth_course`, `civ_smooth_path`) and two Catmull-Roms.
8. Spatial bucket indices (F9): nine structures with three key types.
9. Seeded stream construction (F10): three "zero seed becomes one" copies, plus `naming`'s, `raised_kinds`'s, `junction`'s own seed derivations and urban's `stream`.
10. Slope stencils (F8): `slope_at` (js_hypot, wrap-aware) against `build_travel_cost`'s inline stencil (plain `.hypot`, no wrap); a smaller family but the pair differ on a parity-relevant point (the hypot).

## 11. What I did NOT read

- The bodies of: `trade` other than `RoadComponents` and `dijkstra` signatures; `belief`, `manpower`, `travel_library`, `religion_*`, `roster`, `garrison`, `conflict`, `campaign`, `relations`, `poi`, `way_class`.
- The internals of the journey planner (`jp_*`, ~9 000 lines of `lib.rs`); whether it contains a path search of its own, a sixth Dijkstra, is **UNVERIFIED**.
- `landmark/*` beyond `Buckets`, `WayGrid`, the two chamfers and `pool_lake`.
- `urban` stage bodies (`wallhug`, `water`, `growth`, `districts`, `fortify`, `site` beyond `chamfer`, `cleanup` beyond `prune_components`'s signature, `hinterland`, `riverbank`); every "urban graph traversal" row in F4 is named by a grep hit only.
- `way_merge::search`, `sea_lanes::search`, `city_states::spheres`: read for their heap and step shape, not line by line.
- `way_audit::sample_way`, `civ_smooth_path` body, `civ_catmull_rom_sample` beyond its doc, `urban_adapter.rs` ~2100 and ~3172 stacks.
- All non-civ, non-urban crates: only the symbols named above were located by `grep`, none was opened except `erosion::MinHeap`.
- Test coverage of any family; mutation status; whether any "differences" row is protected by a golden.
- Exact caller counts for rows marked n/m; the counts that are given are token-line counts with the over-counting described at the top.
- Whether the JS reference contains the same duplicates (no `reference/` file was opened).

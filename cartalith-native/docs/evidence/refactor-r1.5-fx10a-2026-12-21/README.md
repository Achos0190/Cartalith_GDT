# FX-10a: which std `hypot` / `exp` sites are parity-bound

Read-only classification at `de0c4642` for `REFACTOR_PLAN.md` FX-10a (Ruling LC item 7, FX-10). No code changed.
Line numbers are `de0c4642`'s and will drift: **use the symbol**. "Ref" is a line of
`reference/Cartalith Gen1 v2.10.html`, each opened for this list.

Files: `sites.tsv` (every site with its class), `results.txt` (measurements), `measure.rs` and `scan.py` (how they were made).

## Summary

The "about 14 sites" is out of date. Outside test modules the workspace has 290 std `hypot`/`exp` lines, plus 7 lines
that spell a reference `Math.hypot` as `(dx*dx + dy*dy).sqrt()`, which the audit never looked for.

| Class | Lines | FX-10b |
|---|---|---|
| **PARITY-BOUND**, std call | 58 | switch |
| **PARITY-BOUND**, `sqrt` spelling | 7 | switch |
| **PARITY, LEAVE**: the D8 distance tables | 3 | leave: 0 of 9 values differ (re-measured) |
| **UNSURE**: port-only, but must agree with a parity-bound partner | 7 | switch with the partner (recommended; see below) |
| **PORT-ONLY** | 153 | leave |
| Test-only modules (`*_census.rs`, `*_tests.rs`, `tests.rs`, harnesses) | 69 | leave |

- **No JS golden is expected to move.** The helpers matched V8 on every one of 400 000 draws each (`node` v26.15.1).
  This is an argument, not a run: the suites were not executed with the change.
- **No D-2 switch is needed**, on the same condition. If a golden does move, revert that site and document it as
  fixture-pinned (`REFACTOR_DESIGN.md` FX-10).
- **Climate is the crate most likely to move app worlds.** It is the only place where a stored `f32` changed in the measurements.
- **Two civ sites can change a discrete result** (which faction, which shore cell) when two distances tie exactly.

## Measurements (`results.txt`)

20 million random draws per formula, std against helper, in each formula's own precision. The inputs are synthetic, not worlds.

| Formula | `f64` differs | Stored `f32`, or decision, differs |
|---|---|---|
| travel cost, soil, water access, carrying capacity, NPP, copper, suitability | 4 to 35 % | 0 |
| `compute_height` age term; volcano and crater profile; stress projection and its transform test | 10 to 38 % | 0 |
| `deflect_flow` last stage, multiplier at its lower clamp 0.45 | 35 % | **0.45 %** |
| the same stage, other multipliers; `build_wind` speed cap | 35 to 37 % | 0 |
| droplet step direction (kept in `f64`, fed back each step) | 38 % | 38 % (no `f32` store absorbs it) |
| village accept probability against the random draw | 12 % | 0 |

- **Exact ties:** of 4 374 equal-distance offset pairs in [0, 64)², V8 ranks 1 080 as unequal. `sqrt` and std `hypot`
  rank none as unequal. The nearest is (2, 9) against (6, 7).
- **Cost per call**, median (min to max) of 21 runs on a shared machine: std `hypot` 5.1 ns (2.4 to 7.8), `js_hypot` 4.2
  (2.7 to 4.9); std `exp` 4.9 (2.8 to 6.2), `js_exp` 6.9 (5.0 to 7.9). GT-bench still decides the timing gate.
- std `hypot` and `exp` come from the platform's C library, so these sites can also differ between Windows and Android.
  The helpers cannot. That is a side benefit, not measured here.

## Parity-bound sites

"Runs": **both** = golden defaults (`WorldParams::defaults`) and app worlds; **app** = needs a switch that golden defaults
leave off; **tool** = a user tool or the planner, never generation; **draw** = rendering or a readout.
All arithmetic is `f64` on both sides; "Out" is what the port stores. "Golden" names a suite that calls the function;
whether it reaches that exact branch was not checked. In-file = expected values captured from the reference, in the crate's own tests.

### `cartalith-climate` (10)

| Symbol, line | Ref | Golden | Runs | Out | Feeds |
|---|---|---|---|---|---|
| `sat_cap` 190 (`exp`) | 5295 | weather | both | `f64`, then `f32` moisture | `min`/`max` clamps |
| `deflect_flow` 435, 467 | 5338, 5353 | deflect_flow, ocean_current | both | `f32` | `sp > 1e-6`; repeated 16 to 20 times |
| `build_wind` 540, 590, 597 | 5478, 5507, 5512 | weather, windthrow | both | `f32` | maximum used as a scale; `m > cap` |
| `current_wind_field` 719 | 5567 | windthrow | draw, planner | `f64` | maximum used as a scale |
| `compute_ocean_current` 875 | 5456 | ocean_current | both | `f32` | value only |
| `simulate_weather_with` 1312, 1357 | 5703, 5712 | weather | both | `f64`, then `f32` | sample position; `pr > w2` |

### `cartalith-terrain` (15)

| Symbol, line | Ref | Golden | Runs | Out | Feeds |
|---|---|---|---|---|---|
| `stress_edge` 864 | 2843 | stress | both (GPU path too) | `f64`, `f32` sum | `classify_boundary`, strongest-pair test |
| `compute_height` 1303 (`exp`) | 2339 | height | both, CPU path | `f32` | value only |
| `stamp_one_volcano` 2754 | 3469 | volc_craters, volc_provinces | both | `f32` | `d > r`, `t < 0.16` |
| `place_province_volcanoes` 3172 | 3517 | volc_provinces | both | `f64` centre | volcano position |
| the same, 3211 | 3528 | volc_provinces | both | bool | candidate count, so **the whole random stream** |
| the same, 3261 | 3533 | volc_provinces | both | bool | which vents are chosen |
| `stamp_one_crater` 3677 | 3562 | volc_craters | both | `f32` | ring and bowl thresholds |
| `stamp_craters` 4171 | 3574 | volc_craters | both | bool | skips a crater, so **the random stream** |
| `orogeny_g` 4615 (`exp`) | 3032 | orogeny | app | `f64`, then `f32` | largest magnitude wins |
| `build_orogeny_field` 4733 | 3009 | orogeny | app | `f64` | rounded cell, then the ocean-side vote |
| the same, 4769 | 3025 | orogeny | app | `f32` | `d > rad`; nearest segment |
| the same, 4813, 4814 (`exp`) | 3055, 3056 | orogeny | app | `f64`, then `f32` | value only |
| `sculpt.rs` `eval` 1783 (`exp`) | 8912 | sculpt | tool | `f32` | value only |
| `sculpt.rs` `freehand_shape` 1974 (`exp`) | 8995 | sculpt | tool | `f32` | value only |

- `build_orogeny_field` runs only with World Structure on.
- 3211, 3261 and 4171 compare against a threshold drawn from the random stream, so a flip needs a near-exact tie:
  very unlikely, but it would change every later draw. This agrees with audit §4.1.

### `cartalith-erosion` (1)

| Symbol, line | Ref | Golden | Runs | Out | Feeds |
|---|---|---|---|---|---|
| `droplet_kernel` 216 | 3612 | droplet (exact equality) | tool: its one production caller is the engine's `erode_op.rs` | `f64` position | `len < 1e-6`; path feeds back |

### `cartalith-civ`, std calls (17)

The civ layer is built after terrain generation; "both" here means no switch gates the line.

| Symbol, line | Ref | Golden | Runs | Out | Feeds |
|---|---|---|---|---|---|
| `build_soil_fertility` 329, 331 (`exp`) | 5856, 5858 | settlement_prereqs | both | `f32` | value only |
| `build_water_access` 371 (`exp`) | 5872 | settlement_prereqs | both | `f32` | value only |
| `build_carrying_capacity` 1678 (`exp`) | 6245 | carrying_capacity | both | `f32` | value only |
| `build_npp` 1718, 1719 (`exp`) | 6500 | carrying_capacity | readouts and the population op, not world building | `f32` | value only |
| `build_resource_potentials` 2057 (`exp`) | 6113 | resource_potentials | both | `f32` | value only |
| `build_settlement_suitability` 5021 (`exp`) | 6404 | settlement_suitability | both | `f32` | seeds are thresholded on it |
| `build_travel_cost` 7379 | 3262 | road_network | both | `f32` | shortest-path order |
| `civ_enhanced_travel_cost` 8336 | 20979 | hierarchical_network | both | `f32` | shortest-path order |
| `civ_village_accept_prob` 9584 (`exp`) | 25160 | village_seeding | app (`civ.villages`) | `f64` | **accept or reject against a random draw** |
| `jp_stage_dry_km` 15666 | 18719 | in-file | tool | `f64` | longest run |
| `jp_resupply_reach` 15736 | 19230 | in-file | tool | `f64` | km thresholds |
| `jp_sea_condition` 16907, 16922 | 18454, 18459 | in-file | tool | `f64` | condition bands |
| `jp_derive_stages_core` 18217 | 18565 | in-file | tool | `f64` | land share, minimum stage km |
| `tools.rs` `civ_mixed_cost_grid` 823 | 21103 | civ_tools | tool | `f32` | shortest-path order |

### `cartalith-civ`, `sqrt` spelling (7): the audit missed these

| Symbol, line | Ref | Golden | Runs | Feeds |
|---|---|---|---|---|
| `assign_landmass_factions` 6201, 6219 | 25075, 25082 | faction_aggregates | both | `>= min_sep`: which places become capitals |
| `assign_landmass_factions` 6246 | 25089 | faction_aggregates | both | **nearest capital: a tie decides the faction** |
| `civ_snap_coast` 5973 | 20860 | settlement_placement | both | **nearest shore cell on equal suitability** |
| `civ_snap_to_water_edge` 5884 | 20820 | in-file | both | `d > max_r`, 0.5-cell bands |
| `RoadProximityIndex::nearest_dist` 9670 | 25149 | village_seeding | app (`civ.villages`) | the accept probability above |
| `civ_seed_villages_on_rivers` 9847 | 25193 | village_seeding | app (`civ.villages`) | **nearest place: a tie decides the faction** |

- `civ_snap_coast` needs a radius of 9 cells to meet a split tie, and its radius is `max(4, gw / 160)`, so grids below 1 440 wide cannot change.
- `civ_snap_to_water_edge` cannot change below a radius of 125 cells, the first where V8 puts a whole-number distance outside its circle.

### `cartalith-godot` (15), drawing and readouts only

| Symbol, line | Ref | Golden | Note |
|---|---|---|---|
| `render.rs` `slope_at` 5990 | 7584 | render | |
| `render.rs` `vignette_at` 6025, `vignette_at_f` 6192 | 7585 | render, tile_biome | |
| `render.rs` `shade` 6080 | 7646, 8346 | render | **use `js_hypot3`** |
| `render.rs` `sea_shade_from` 4856 | 8117 | render | **use `js_hypot3`** |
| `render.rs` `material_weights` 6901, 6903, 6907, 6910 (`exp`) | 7674, 7676, 7681, 7684 | render, tile_biome | |
| `render.rs` `land_color` 8517 | 7882 | render | haze distance |
| `render.rs` `apply_npr` 8935 | 7925 | npr (tolerance 1e-9) | hachure |
| `pack.rs` `slope_at` 528 | 7584 | none | feeds `sn < 1.0`, the icon wetland mask |
| `sample_bridge.rs` `slope_at` 368 | 7584 | none | a test pins it equal to civ's `slope_at`, which already uses `js_hypot` |
| `sample_bridge.rs` `debug_raster_with` 2276 | 8513 | none | Wind view brightness |
| `lib.rs` `coarse_ocean_wind_fields` 5109 | 5592 | none | planner's current scale |

`shade` and `sea_shade_from` chain two 2-argument calls, `nx.hypot(ny).hypot(nz)`, where the reference makes one
3-argument call. Replacing each `hypot` with `js_hypot` would still be wrong; the port of that line is `js_hypot3(nx, ny, nz)`.

## Unsure (7): port-only code tied to a parity-bound partner

No reference line exists, so the FX-10 rule says "leave". Each one repeats a partner's arithmetic and is meant to agree
with it, so switching only the partner makes the two differ in the last bit. **Recommendation: switch each in the same
commit as its partner.** What settles it: the coordinator accepting that a paired site follows its partner.

| Site | Partner | Why they must agree |
|---|---|---|
| civ `explain_settlement_suitability` 5300 (`exp`) | `build_settlement_suitability` | a test asserts equal scores |
| civ `jp_resupply_walk` 15944 | `jp_resupply_reach` | its comment says it is the same step |
| civ `jp_derive_stages_spliced` 18611 | `jp_derive_stages_core` | re-splits the partner's stage km |
| terrain `volcano_kinds::reprofile_calderas` 192 | `stamp_one_volcano` | subtracts the profile the stamp added, at the same `t` |
| terrain `volcano_attr` `winner_at` 426, `top2_at` 456, `owner_of` 490 | `stamp_one_volcano` | documented as the stamp's own ownership rule |

## Port-only (153)

Every line is in `sites.tsv`. The reason, by file:

| Crate | Files | Why there is no reference line |
|---|---|---|
| civ (48) | `junction`, `river_port`, `river_stretch`, `sea_lanes`, `setback`, `way_audit`, `way_join`, `way_merge`, `town_freeze`; line-following labels in `labels`; `landmark` | owner rulings' own passes |
| civ, in `lib.rs` | `join_cut_end`, `pin_node_onto_trunk`, `civ_sea_routes_lanes`, `jp_way_spans`, the river-leg `channel_*` functions | Rulings EU, GR, IM |
| terrain (31) | `belt`, `belt/structure`, `edifice_furrows`, `edifice_pits`, `foreland`, `geology`, `geology/beds`, `lava_flows`, `rift_trend`, `vector`, `volcano_kinds` | post-reference models; `vector`'s is another D8 table |
| terrain, in `lib.rs` | `stamp_one_crater` 3656, `poisson_sample` 3871 | physical crater model, app switch |
| godot (46) | `bank_site`, `town_*`, `valley_shade`, `measure_bridge`, `print_gamut`, `export_raster`, `info_tile`, `infra_tools_bridge`, `rock_detail_bridge`, two in `sample_bridge`, seven in `render` | port tools, looks and readouts |
| engine (4) | `geo_clock`, `importance`, `peak_law` | `peak_law` is not `suggestPeakM` (ref 13729) |
| erosion (1), gpu (1), assets (1) | `subcell_edge_factor`; `gpu_height_grid_cpu`, the `f32` twin of the shader; `lineart` blur | port's own |
| spatial (9), llm (7), urban (5) | `stroke`, `colour_paint`, `measure`; `place_facts`; `field`, `setback`, `stretch`, `wallhug` | port's own |

**Comments:** 153 one-line comments would be noise. Suggested: comment only in files that also hold parity-bound sites
(civ, terrain and erosion `lib.rs`, `render.rs`, `sample_bridge.rs`) and on the three D8 tables.

## Commit plan for FX-10b

| # | Crate | Sites | Goldens | App digests |
|---|---|---|---|---|
| 1 | climate | 10 | stay; `golden_parity_weather` should get closer | **expect movement** (wind, rain, then biomes, rivers, civ) |
| 2 | terrain | 15, plus 4 paired | stay | can move; every stored value measured was unchanged |
| 3 | erosion | 1 | stay | generation digests must **not** move; the Erode tool's output will |
| 4 | civ, std calls | 17, plus 2 paired and `explain_settlement_suitability` | stay | `civ=` can move; planner km in the last digits |
| 5 | civ, `sqrt` spelling | 7 | stay | can move only through an exact tie or a boundary case |
| 6 | godot | 15 | stay | world digests must **not** move; tile and frame bytes can |

- **No commit** for hydrology (two D8 tables), engine, gpu, spatial, assets, llm, urban, io.
- Civ gets two commits so that a changed faction can be traced to the tie rule.
- "Stay" rests on this: each golden was captured from V8 and the replacement equals V8. The remaining risk is a golden
  that passes today because a std `hypot` error cancels an error from another std function on the same path.
- `golden_parity_weather` documents std `hypot` as the cause of its 1-ulp drift and its `1e-5` tolerance. After commit 1,
  re-measure that drift and consider tightening it.
- `fh_r2_baseline`, `g1_baseline` and the other pinned app hashes follow D-3: re-pin with the reason, and stop if a ruled bar fails.
- Commit 1's world changes reach every later digest, so record a before and after per commit (D-1).

## Other std functions on reference lines (outside FX-10)

FX-10 names only `hypot` and `exp`. These lines port a reference call and use std although a helper exists. Matched by
grep and a reading of the line, not measured. `js_sin`, `js_cos`, `js_atan2`, `js_log`, `js_log10` and `js_acos` all exist.

| Helper | Sites (ref) |
|---|---|
| `js_atan2` | civ `um_terrain_orient` 852, 901 (22184, 22200); `build_ecoregions` 478 (6556); godot `debug_raster_with` 2279 (8513) |
| `js_sin`, `js_cos` | civ `um_route_ends` 688-689, `um_primary_paths_reach` 742-743 (22239, 22259); `build_ecoregions` 422-423 (6547); `region_richness` 568 (6574); climate latitude and wind terms: `lib.rs` 27, 159, 518-519, 567, 704, 789-790, 932, 1014, 1443, `koppen.rs` 104; terrain 3233-3234 (3530), 3696 (3565), 4799 (3040), `tile_render` 204, 266; the sun vectors in `render.rs` |
| `js_log` | civ 2135 (6136), `build_flood_field` 3002-3011 (5635-5639), `river_class` 72 (20993); hydrology 688, 2779, 2860 (4552, 4495, 4532); wetness index in `render.rs` 10821, 11334, 14811 |
| `js_log10` | civ `resource_scarcity_cut` 1883-1885 (6058), `build_landmass_quality` 2558 (6003), `um_infer_age` 528 (22098), `wild_sig2` 530 (6568) |
| `js_acos` | civ `civ_sea_time_edge_cost` 10977 (21225), `jp_sea_condition` 16925 (18461) |
| **no helper exists** | `Math.pow` (many sites; the audit measured 0.04 % differing), `Math.tan` in `build_sun_shadow` 4272 (8060), `Math.log2` in terrain 580 and `spatial::pyramid` 115 |

- The four `um_*` sites matter most: they set a town's orientation and road entries, which the town generator reads at
  full precision, and `MISTAKES.md` records that generator re-laying towns on a one-ulp input change.
- `jp_sea_condition` will still not be fully V8-exact after FX-10b, because of its `acos`.
- `build_channels_core`'s `sin`/`cos` are a measured, deliberate exception (audit §2.3).
- NaN handling in `min`/`max` was not re-swept; audit §4.3 stands as written.

## Method and limits

- `scan.py` lists `.hypot(`, `.exp()` and the `f32::`/`f64::` paths in every `crates/*/src` file, skipping `#[cfg(test)]`
  blocks (81 more lines there). `sqrt` spellings came from a separate search compared with the reference's 204
  `Math.hypot`/`Math.exp` lines; a differently shaped spelling could still be missing.
- Shader code and GDScript were not scanned.
- `measure.rs` needs `cartalith-jsmath`'s source beside it as `js/mod.rs` and `js/libm.rs`, with the test module cut off.

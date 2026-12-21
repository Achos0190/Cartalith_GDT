# Census of the engine crates (R0, census lane A)

Tree: frozen baseline worktree `C:/cw/r0`, detached at main `926d06b9` (2026-12-21). Read-only; nothing built or run.
Crates: `cartalith-jsmath`, `-rng`, `-noise`, `-terrain`, `-erosion`, `-hydrology`, `-climate`, `-engine`, `-gpu`,
`-spatial`, `-io`. Every count below was measured in this session with the command shown (Git Bash, cwd
`C:/cw/r0/cartalith-native/crates`). `CODEBASE_INVENTORY.md` was not used for any number.

---

## 1. Per-crate summary

Commands:
- LOC: `find cartalith-$c/src -name '*.rs' | xargs cat | wc -l`
- `pub` items: `find cartalith-$c/src -name '*.rs' | xargs grep -hcE '^\s*pub (fn|struct|enum|const|static|type|trait|mod|use) |^\s*pub (async |unsafe )?fn '` summed (declared items, incl. methods; not struct fields); `pub(crate)`: `grep -hcE '^\s*pub\(crate\) '`
- tests: `find cartalith-$c -name '*.rs' -not -path '*/target/*' | xargs grep -hcE '^\s*#\[test\]'` summed; ignores the same with `'^\s*#\[ignore'`
- deps: the `[dependencies]` / `[dev-dependencies]` keys of each `Cargo.toml`; fan-in: `grep -l "^cartalith-$c\b" */Cargo.toml`

| Crate | src LOC | src files | `pub` items | `pub(crate)` | `#[test]` | `#[ignore]` | Deps (workspace / external) | Dev-deps | Fan-in (who depends on it) |
|---|---|---|---|---|---|---|---|---|---|
| cartalith-jsmath | 2 318 | 2 | 23 | 0 | 18 | 0 | - / - | - | assets, civ, climate, engine, erosion, godot, hydrology, spatial, terrain, urban |
| cartalith-rng | 100 | 1 | 4 | 0 | 5 | 0 | - / - | - | civ, erosion, godot, terrain, urban |
| cartalith-noise | 801 | 1 | 14 | 0 | 18 | 0 | - / - | - | assets, civ, climate, erosion, godot, gpu, terrain |
| cartalith-terrain | 36 032 | 31 | 740 | 10 | 593 | 0 | jsmath, noise, rng, spatial / rayon | serde_json | civ, climate, engine, erosion, godot, hydrology; gpu (dev) |
| cartalith-erosion | 7 148 | 6 | 92 | 9 | 118 | 0 | jsmath, noise, rng, terrain / rayon | - | civ, engine; godot (dev) |
| cartalith-hydrology | 7 041 | 3 | 68 | 4 | 87 | 0 | jsmath, terrain / rayon | - | civ, engine, godot; gpu (dev) |
| cartalith-climate | 3 137 | 5 | 52 | 2 | 67 | 0 | jsmath, noise, terrain / rayon | serde_json | engine, godot; gpu (dev) |
| cartalith-engine | 22 215 | 20 | 313 | 17 | 384 | 10 | jsmath, terrain, climate, hydrology, erosion, spatial, io, assets, gpu / tracing, rayon, serde_json | zip | civ, godot; gpu (dev) |
| cartalith-gpu | 10 353 | 6 | 137 | 30 | 117 | 1 | noise / wgpu, pollster, bytemuck | terrain, climate, hydrology, engine, civ | engine, godot |
| cartalith-spatial | 10 085 | 13 | 259 | 0 | 224 | 0 | jsmath / serde | serde_json | engine, godot, io, terrain; civ (dev) |
| cartalith-io | 10 024 | 10 | 156 | 1 | 194 | 0 | spatial / serde, serde_json, zip | - | engine, godot |

Crate-graph observations (from the manifests above):
- **Dev-dependency cycle**: `cartalith-engine` depends on `cartalith-gpu`; `cartalith-gpu` dev-depends on `cartalith-engine` (and on `cartalith-civ`, which depends on `cartalith-engine`). Cargo allows it; a CI layering check (`RUSTGIS_STUDY.md` §8, cited by the proposal) would have to exempt or remove it.
- `cartalith-terrain` depends on `cartalith-spatial` (a geometry/paint crate) - the only engine-to-spatial edge below `cartalith-engine`.
- `cartalith-civ` depends on `cartalith-engine` (civ reaches the engine's `WorldState`, `routing_roughness_of`, `fill_tilt_of`, `glacial_ela_rows_at`).
- `cartalith-gpu` depends only on `cartalith-noise` in production: its CPU mirrors (`gpu_*_grid_cpu`) re-implement terrain formulas rather than calling them (similarity family F16).
- Fan-out: engine 9 workspace crates (highest of this lane); terrain 4; erosion 4; climate 3; hydrology 2; io 1; spatial 1; gpu 1; jsmath, rng, noise 0.
- `WorldParams` is defined in `cartalith-engine`. In terrain, erosion, hydrology, climate, gpu and io the name appears **only in comments** (`grep -rn "WorldParams" ... | grep -v "///\|//!"` returned nothing for them): those crates take scalars, so every §7p switch is read in `cartalith-engine` (and `cartalith-godot`).

---

## 2. Modules with LOC (largest first)

Command: `find cartalith-$c/src -name '*.rs' | xargs wc -l | sort -rn`. Test files under `tests/` listed separately where large.

**cartalith-terrain** (31 files): `lib.rs` 5 958; `sculpt.rs` 3 425; `belt.rs` 3 306; `amplify.rs` 2 286; `region_edit.rs` 1 757; `volcano_kinds.rs` 1 643; `geology.rs` 1 616; `orogen.rs` 1 269; `belt/structure.rs` 1 243; `lava_flows.rs` 1 210; `analysis.rs` 1 117; `belt/structure/tests.rs` 1 089; `belt/dissect/tests.rs` 955; `hypsometry.rs` 863; `belt/dissect.rs` 824; `planet_window.rs` 796; `infer.rs` 750; `volcano_attr.rs` 722; `foreland.rs` 678; `vector.rs` 667; `edifice_pits.rs` 578; `belt/structure/flank.rs` 535; `tile_render.rs` 495; `geology/beds.rs` 473; `edifice_furrows.rs` 465; `fjord.rs` 280; `geology/beds/tests.rs` 254; `landform.rs` 216; `rift_trend.rs` 208; `center.rs` 186; `region_paint.rs` 168. `tests/`: 26 files, 4 333 lines (`golden_parity_sculpt.rs` 669 largest).

**cartalith-engine** (20): `lib.rs` 9 184; `elevation.rs` 1 744; `subdivision.rs` 1 329; `importance.rs` 1 051; `region_export.rs` 992; `bake.rs` 824; `erode_op.rs` 742; `rock_paint.rs` 722; `staleness.rs` 709; `continuous_lod.rs` 649; `geojson.rs` 623; `import.rs` 553; `sculpt_commit.rs` 516; `channel_atlas.rs` 479; `preview.rs` 436; `center.rs` 432; `geo_clock.rs` 394; `progress.rs` 349; `gpu_divergence_bench.rs` 246; `slippy_export.rs` 241. `tests/`: 30 files, 5 809 lines (`engine_it/ef3_tile_erosion.rs` 986 largest).

**cartalith-gpu** (6): `lib.rs` 6 507; `multi.rs` 1 752; `pool.rs` 913; `affordance.rs` 728; `tier.rs` 277; `timing_harness.rs` 176.

**cartalith-erosion** (6): `lib.rs` 2 295; `passes.rs` 1 967; `construction.rs` 1 237; `tile.rs` 998; `karst.rs` 363; `carve_width.rs` 288.

**cartalith-hydrology** (3): `lib.rs` 6 176; `tile.rs` 587; `rough.rs` 278.

**cartalith-spatial** (13): `colour_paint.rs` 2 248; `pass.rs` 1 345; `stroke.rs` 1 240; `paint.rs` 1 165; `colour_paint/material.rs` 629; `colour_paint/fill.rs` 596; `staleness.rs` 592; `measure.rs` 475; `geo.rs` 461; `contour.rs` 451; `pyramid.rs` 312; `lib.rs` 287; `region.rs` 284.

**cartalith-io** (10): `project.rs` 4 695; `atlas.rs` 1 055; `geojson_import.rs` 1 046; `legacy.rs` 749; `tiles.rs` 627; `save.rs` 545; `lib.rs` 510; `slippy.rs` 441; `atomic.rs` 221; `gzip.rs` 135.

**cartalith-climate** (5): `lib.rs` 1 900; `koppen.rs` 488; `geoid.rs` 291; `tides.rs` 269; `windthrow.rs` 189.

**cartalith-jsmath** (2): `lib.rs` 1 463; `libm.rs` 855. **cartalith-noise**: `lib.rs` 801. **cartalith-rng**: `lib.rs` 100.

Largest modules in the lane: `cartalith-engine/src/lib.rs` (9 184; holds `WorldParams`, `generate_terrain_inner` of about 1 440 lines, `tectonic_substrate` about 400, `RockContext`, `refresh_climate`, threads, peak law), `cartalith-gpu/src/lib.rs` (6 507), `cartalith-hydrology/src/lib.rs` (6 176), `cartalith-terrain/src/lib.rs` (5 958), `cartalith-io/src/project.rs` (4 695).

---

## 3. `#[ignore]` harnesses (by name)

Command: for each file with `^\s*#\[ignore`, the next `fn` name (awk). 11 in the lane:

| Crate | File | Harness |
|---|---|---|
| engine | `src/erode_op.rs` | `measured_thermal_gpu_vs_cpu` |
| engine | `src/gpu_divergence_bench.rs` | `gpu_divergence_bench` |
| engine | `src/lib.rs` | `measured_generate_terrain_reuses_the_gpu_device_across_calls`, `measured_generate_terrain_gpu_vs_cpu_timing`, `measured_stress_gpu_vs_cpu` |
| engine | `src/staleness.rs` | `measured_recompute_stale_vs_a_full_generate` |
| engine | `tests/engine_it/bake_real_world.rs` | `a_real_world_bakes_persists_and_round_trips` |
| engine | `tests/engine_it/ef3_tile_erosion.rs` | `measure_tile_erosion_cost` |
| engine | `tests/engine_it/peak_f29.rs` | `measure_f29`, `sweep_cold_share` |
| gpu | `src/lib.rs` | `measured_device_handshake_and_per_stage_pipeline_build` |

The proof-gate harnesses the proposal names (`device_stage_bench`, `coast_detail`, `fh_r2_baseline`, `g1_baseline`, `peak_refit_harness`) are in `cartalith-godot` (lane B), not in these crates.

---

## 4. §7p switch reads per module

Only `cartalith-engine` reads `WorldParams` (section 1). Command: for each switch field name `s` in the list below,
`grep -v '^\s*//' $f | grep -cE "\.$s\b"` per engine module (counts include `#[cfg(test)]` code; a field shared by name
between structs, e.g. `provinces`, `currents`, is counted wherever the name appears).

Switch list (bool fields of `WorldParams`, `TectonicParams`, `VolcanismParams`, `CraterParams`, `ClimateInputParams`,
`StreakSpikeParams`, read from the struct definitions): `peak_auto peak_earth hypsometry_earth hypsometry_ii
hypsometry_climate hypsometry_il hypsometry_ki hypsometry_kq carve_rivers integrate_drainage rough_routing
ws_tect_editable basin_routing lake_balance lake_inflow_fill glacier_ela_draw geology_model geology_processes
relief_model geology_karst geology_carve use_gpu ridged dynamic_lithology narrow_plate_base_blur orogen_relief
orogen_gully_irregular boundary_crossing_number planet_window belt_zones belt_folds belt_causal belt_sheets belt_rock
high_ceiling provinces exclude_transform edifice_model fill_edifice_pits morphometry cinder_grid_law gully_by_kind
cinder_floor_cull dry_active_craters lava_bench kind_caldera kind_dome kind_maar kind_supervolcano kind_flood_basalt
kinds_force_rare super_scalloped_rim maar_water_sites physical_model wind_manual bulk_evap terrain_wind_deflection
currents rain_bspline skip_light_pass skip_channel_carve`. (The 26 `urban_*` / civ / label switches were not scanned:
they are read in `cartalith-godot` / civ, lane B.)

| Engine module | Switches read (count) |
|---|---|
| `lib.rs` | peak_auto(4) peak_earth(9) hypsometry_earth(8) hypsometry_ii(4) hypsometry_climate(1) hypsometry_il(4) hypsometry_ki(3) hypsometry_kq(1) carve_rivers(8) integrate_drainage(10) rough_routing(1) ws_tect_editable(4) basin_routing(6) geology_model(11) geology_processes(1) relief_model(1) geology_karst(2) geology_carve(1) use_gpu(15) ridged(1) dynamic_lithology(3) narrow_plate_base_blur(4) orogen_relief(18) orogen_gully_irregular(2) boundary_crossing_number(2) planet_window(20) belt_zones(22) belt_folds(11) belt_causal(23) belt_sheets(1) belt_rock(4) high_ceiling(6) provinces(1) exclude_transform(1) edifice_model(10) fill_edifice_pits(4) morphometry(7) cinder_grid_law(6) gully_by_kind(4) cinder_floor_cull(3) dry_active_craters(1) lava_bench(1) kind_caldera(1) kind_dome(2) kind_maar(4) kind_supervolcano(3) kind_flood_basalt(1) kinds_force_rare(2) super_scalloped_rim(4) maar_water_sites(4) physical_model(4) wind_manual(4) bulk_evap(1) terrain_wind_deflection(1) currents(5) rain_bspline(6) skip_light_pass(2) skip_channel_carve(2) |
| `import.rs` | hypsometry_earth(1) hypsometry_climate(3) integrate_drainage(2) wind_manual(2) bulk_evap(1) terrain_wind_deflection(1) currents(2) |
| `rock_paint.rs` | carve_rivers(1) integrate_drainage(1) geology_processes(1) geology_karst(1) skip_light_pass(1) |
| `staleness.rs` | integrate_drainage(3) basin_routing(1) |
| `preview.rs` | use_gpu(6) narrow_plate_base_blur(1) |
| `geo_clock.rs` | geology_model(2) geology_processes(4) |
| `elevation.rs` | orogen_relief, planet_window, belt_zones, belt_folds, belt_causal, belt_sheets, belt_rock (1 each; all in its tests, which build an app-like `p`) |
| `center.rs` | geology_model(1) edifice_model(1) |
| `erode_op.rs` | use_gpu(3) |
| `gpu_divergence_bench.rs` | use_gpu(1) bulk_evap(1) |
| `geojson.rs` | provinces(1) (a name collision with a civ field: **UNVERIFIED** which struct) |
| `region_export.rs` | use_gpu(1) |
| all other engine modules | none |

Where each switch's *effect* lands in the pipeline is in `pipeline_dataflow.md` (per stage).

---

## 5. Dead-code candidates

Method (all within `C:/cw/r0/cartalith-native`):
1. Every `pub fn` / `pub const fn` name in the lane's `src/` (`grep -hoE '^\s*pub (const )?fn [a-z_0-9]+'`): 864 distinct (name, crate) pairs.
2. Identifier counts over **all `.rs` in every crate of the workspace**, comment lines (`^\s*//`) removed (`rs_code`).
3. The same over production code only: every crate's `src/`, excluding `tests/`, `benches/`, `examples/`, `tests.rs`, `*_tests.rs`, and every `#[cfg(test)] mod x { ... }` block (brace-tracked) (`rs_prod`).
4. Name-reached use: every identifier in `cartalith-native/godot-project/**/*.gd` and `*.tscn` (this covers `call("`, `callv("`, `has_method("`, `_has("`, `connect` strings and `#[func]` names used from GDScript, because it is a whole-word count, not a pattern for those calls); every identifier in `docs/evidence/assistant-actions-ac0-2026-10-31/tools/tasks.json`. `#[func]` names live in `cartalith-godot`, which this lane's `pub fn`s are not, so the `#[func]` check reduces to step 2 (a godot `#[func]` calling one of these is a Rust reference).
5. DEAD = count ≤ 1 in step 2 (only the definition) and 0 in step 4. TEST-ONLY = more than one reference overall but ≤ 1 in step 3 (only the definition in production).

Limits: names are matched as words, so a method name shared with another item (`new`, `sample`, `at`) counts as used: the lists below are a lower bound. Names of 1-2 characters were dropped by an earlier pass and re-checked by the second; pub structs, enums and consts were **not** checked.

**DEAD (no reference anywhere but the definition)**: `cartalith-io` `chunk_len`; `cartalith-spatial` `has_emissive`; `cartalith-gpu` `is_enabled`; `cartalith-hydrology` `Roughness::noise_at` (its doc says "for tests and the measurement"; no caller found).

**TEST-ONLY (53; production holds only the definition)**:
- engine (14): `belt_zone_map`, `conform_plan`, `curvature_energy`, `drawn_level`, `from_array`, `has_boundary`, `has_stream_order`, `has_volcanic`, `layer_weights`, `select_tiles`, `slippy_tile_count`, `unpack_rgb8`, `world_elevation_tile_conformed`, `world_sample_elevation`.
- gpu (10): `biome_raster_grid_gpu_with`, `carrying_capacity_grid_gpu_with`, `resource_potentials_grid_gpu_with`, `settlement_suitability_grid_gpu_with` (the `affordance.rs` GPU civ kernels), `buffer_pool`, `compute_tier`, `is_split`, `set_enabled`, `warp_band_gpu_with`, `warp_grid_gpu_split`.
- hydrology (9): `build_channels_routed`, `build_routing_surface`, `fine_to_coarse`, `flow_receivers`, `river_draw_plan_unthinned`, `river_draw_plan_with_comb`, `river_half_width_profile`, `tile_channel_thresh`, `tile_rivers`.
- spatial (8): `acknowledge`, `dirty_tiles`, `encode_sparse`, `is_erase`, `mark_changed`, `merge_over`, `sample_nearest`, `touched_tiles`.
- terrain (8): `crest_loops`, `high_ceiling_top`, `spill_and_basin_weight`, `stage6_off`, `stamp_volcanoes_provinces`, `strike_share`, `trace_fault_lines`, `trace_ridgelines`.
- climate (2): `apply_climate_moisture_correctors`, `build_tide_field`.
- erosion (2): `stream_power_kernel_refreshed`, `stream_power_kernel_rock_refreshed`.
Several are deliberate thin wrappers kept for goldens (e.g. `build_routing_surface` = `_with(Breadth)`, `stamp_volcanoes_provinces` = the untraced form); a test-only `pub` is a candidate for `pub(crate)` or `#[cfg(test)]`, not automatically for deletion.

Separately (opened, not by the word count): GPU functions with **no caller outside `cartalith-gpu/src/lib.rs`**: `gpu_warp_grid_cpu`, `gpu_heterogeneity_grid_cpu`, `gpu_height_grid_cpu`, `vnoise_grid_cpu`, `gpu_safe_noise_grid_cpu`, `vnoise_grid`, `brute_force_nearest_plate` (all used by that file's own tests). In generation only two GPU kernels run (`GPU_PATH_KERNELS` = `["plate_assignment", "base_field_blur"]`, `assign_plates_grid_gpu_with`, `gauss_blur_grid_gpu_with`); `thermal_grid_gpu_with` runs in the user Erode op (`erode_op.rs`); `compute_stress_gpu` / `flexure_gpu` in `cartalith-engine` are `#[cfg(test)]`; warp, heterogeneity, weather and flow GPU kernels are reached only from `gpu_divergence_bench`, `pool.rs` and tests (`grep -rln "\b$f\b"` per kernel). Data files in `cartalith-native/docs/evidence/.../tasks.json` name none of them.

---

## 6. Hot paths

From `PERFORMANCE_BENCHMARKS.md` §12.3 (cited, not re-measured; 2048 x 1311, seed 12345, `params::defaults()`, medians with min..max): PC terrain total 7.51 s (7.51..7.56): Tectonics 4.55, Volcanism 0.39, Erosion 1.03, Hydrology 0.30, Climate-to-end 1.26; civilisation 2.93. 6T terrain 41.51 s final. Digest `terrain=632b22edf25908e1 civ=f6708d1a30982bb1` on every CPU run then (2026-11-14; the tree has moved since: re-record per the proof gate).

From §12.6 (where the serial time was, one PC run, before that day's changes): orogen dissection's stream power 3.33 s; light pass 1.06 s (MFD area 0.30 s per routing x 7 routings; priority flood 0.21 s per routing); `assign_plates` in-place JFA 0.28 s; four D8 flow accumulations about 0.11 s each; civ coast SDF two JFAs 0.81 s, capitals' Dijkstras 0.53 s, water bodies' flood 0.31 s; on the 6T also `compute_stress` per-cell allocation and memory-latency-bound incision loops. §12.6 then parallelised MFD (`mfd_area_scatter`), incision/deposition by basin (`BasinGroups`), `MinHeap`'s pop, D8 receivers, glacial and `compute_stress`; the remaining serial floor is the priority floods, the JFAs and the D8 accumulation (Ruling FL item 3 routes them to this refactor).

`device_stage_bench` (`cartalith-godot/src/device_stage_bench.rs`, lane B's crate; header read): times each of the ten `progress` stages by polling `progress::snapshot()` every millisecond, plus civ and total, prints rayon threads, `gpu_stages_used` and a world digest; `#[ignore]`, release, `--test-threads 1`.

Hot symbols in this lane, by that evidence: `cartalith_erosion::stream_power_core_with` / `stream_power_routing` (priority flood + D8 + MFD), `orogen_dissect` (S6), `cartalith_terrain::assign_plates`, `cartalith_hydrology::compute_flow_with` + `flow_sort_desc`, `build_routing_surface_with` (called up to five times per generation: S16, S19f, S19g, S19h, S20 `refresh_climate`/`sediment_fill`), `compute_stress_typed`, `gauss_blur` (`box_h`/`box_v`), `simulate_weather_with`, `glacial_core`.

No Criterion benches exist in these crates (`ls cartalith-*/benches` found none for the lane's crates).

---

## 7. Behavioural contracts of the critical components

Each: inputs, outputs, side effects, owned state, error cases. Symbols opened unless marked.

### 7.1 Stage driver: `cartalith_engine::generate_terrain(p: &WorldParams) -> WorldState`
- **Inputs**: `p` (grid, world flag, seed, every switch); process-wide state: the rayon pool (`ensure_thread_pool`, configured thread count), the GPU device selection (`open_gpu_set`).
- **Outputs**: a complete `WorldState` (fields listed in `pipeline_dataflow.md` S25); `gpu_stages_used` names the GPU stages that actually ran.
- **Side effects**: `progress::begin_run/advance/finish` (process-global counter read by `device_stage_bench` and the shell); `cartalith_gpu::record_opened_backend` and `record_usage` (process-global readouts); builds the rayon pool once per process.
- **Owned state**: none across calls (pure function of `p` plus the device choice); `use_gpu` makes a different world per device (Ruling EZ item 3 limits it to two kernels).
- **Error cases**: no `Result`. Panics are possible on `flow_sort_desc`'s `assert!(n <= u32::MAX)`, `compute_flow_with`'s `expect("rain field required ...")`, `trace_river_polylines`' `expect` on `poly.last()`; GPU validation errors are avoided by `supports_grid`/`gpu_allowed_for_grid` gating and fall back to CPU; an invalid GPU plate id falls back to `assign_plates`. Must not run while the gdext object is otherwise bound (Godot side).

### 7.2 Erosion: `cartalith_erosion::stream_power_core_with` (behind `stream_power_kernel*`, `tile_erode*`) and `RockContext`
- **Inputs**: `fld` (`&mut [f32]`), `stress` (uplift source), `resist` (or the rock column through `stream_power_kernel_rock`), `rain`, `StreamPowerParams {k, uplift, deposit, climate_k, iters, resist, g, world, sea}`, optional `pinned` mask, `area_seed` (tile), routing refresh period.
- **Outputs**: `fld` lowered (implicit Braun-Willett incision), optional deposition; clamped.
- **Side effects**: none outside `fld`; `RockContext` wrappers also update the geology column (`account_regolith`, `lift_column`) when `on`.
- **Owned state**: a `StreamPowerRouting` (fill order, receivers, distances, MFD area, `Cc`) built per routing; frozen unless `refresh_every` is set.
- **Error cases**: `MinHeap::push` of a NaN priority is a `debug_assert` (Ruling JP); `MinHeap::pop` on empty indexes `e[0]` (callers guard with `size`). JS parity: `Cc` in `f64`, area and sediment additions rounded to `f32` per write, in the reference order.

### 7.3 Hydrology / flow routing
- `compute_flow_with(gw, gh, field, rain, use_rain, world, rough) -> Vec<f32>`: D8 (or rough) receivers in parallel, `flow_sort_desc` (stable LSD radix, `-0.0` canonicalised, ties ascending index), serial accumulation in that order; rain floored at 0.05 and rescaled to mean 1. Pure. Panics if `use_rain` without `rain`.
- `build_routing_surface_with(field, gw, gh, sea, world, tilt) -> Vec<f32>`: Priority-Flood+ε (Barnes et al. 2014, RichDEM tie rule), seeds = sub-sea cells and the non-wrapping edges, open queue keyed `(f32 order bits << 32) | index`, `Breadth` = FIFO pit queue + one `next_up`, `Floor` = pit priority `(terrain, raised, index)` + 5/7 ULP chamfer. Never lowers a cell; leaves unreached cells bit-identical. Pure.
- `build_channels_routed_with`, `strahler_from_receivers`, `trace_river_polylines`, `stamp_river_intensity`, `carve_channel_network(field, ..., lake_surface, sea, 0.0006) -> Vec<usize>` (cut cells; lowers `field`, leaves lakes the routing surface fills). Error cases: an `expect` that polylines have at least two points.
- **Owned state**: none; `Roughness` is built once per world (`roughness_for`) and stored as a seed on `WorldState`.

### 7.4 The priority floods (family F1 in `similarity_engine.md`)
Common contract: input a height field (and a seed set: sub-sea cells, the map edge, a mask), output either a raised copy (fill/routing surface), a level per cell (pool level), or an in-place modified field (breach/fill), plus sometimes a label (pour point, basin). Each owns its heap and `closed`/`done` arrays for one call; none keeps state. Error cases are uniformly "none returned": NaN handling differs per implementation (table in `similarity_engine.md`).

### 7.5 Belt pipeline (`cartalith_terrain::belt::*`)
- `belt::build_belt(&BeltInputs) -> Belt`: inputs the grid, `PlanetFrame`, seed, `plate_id`, `plates`, `vel`, `cm_per_unit`, `crust`, `boundary_type`, `stress`, `peak_m`, `trench_k`, `folds`, `causal: Option<Causal {summit law, planet margin pairs, sea (S0), front, warp}>`; outputs `uplift`, `zone`, `fold`, `normal`, `lines: Vec<MarginLine>`, `arc`, `t_scale`. Margin distances by `geology::labelled_boundary_distance` per margin box; section parameters spread by a normalised `gauss_blur` (`spread_field`). Pure.
- `belts_on` (Ruling KF gate), `sea_of`, `ground_under`, `ground_field`, `join_envelope`, `keep_coast`, `arc_islands`: pure functions over fields.
- `belt::structure::build_structure(&StructureInputs) -> Structure {field, lens_share, fill_m, sheet_ground, prism, ...}` (CB-6; `graded_fill` priority flood, `flank::geodesic` Dijkstra).
- `belt::dissect::rise`, `belt::dissect::dissect(field, &DissectInputs) -> Vec<f32>` (CB-8 cut; its own `route` priority flood with a `count << 32 | index` tie key; `nearest_free` two-pass transform). Must never lower a cell under the lower of its input and the floor (`orogen_relief_stage` doc).
- `geology::beds::BeltBeds::{new, set_stage6, erosion}` (CB-7).
- Error cases: `belt_frame.expect("a causal belt is drawn only with a planet frame")` in `tectonic_substrate`.

### 7.6 Climate
- `compute_temperature(gw, gh, field, geoid, &ClimateParams) -> Vec<f32>`; `simulate_weather_with(gw, gh, field, iters, decl, &WeatherParams, upsample) -> Vec<f32>` (coarse grid, `blur_coarse`, `bil_c` or `bspline_c` upsample by `rain_bspline`); `apply_climate_moisture_correctors_with(.., flow, &mut rain, ..)`; `apply_ocean_currents(.., &mut temp, &mut rain, ..)`. Pure (outputs only).
- `cartalith_engine::refresh_climate(p, sea, field, cp, wp, &mut temp, &mut rain, &mut flow)`: outputs only; never reads the values it is handed (its doc); weather first, then discharge with the new rain (the opposite of the carve block's inline order, `pipeline_dataflow.md` c3).
- GPU weather (`simulate_weather_loop_gpu_with`) is not on the generation path (Ruling EZ item 3).

### 7.7 Save reader and writer (`cartalith-io`)
- `project::write_project<W: Write + Seek>(sink, &ProjectWrite) -> Result<Vec<String>, SaveError>`: writes the tree layout (`project.json` manifest, rasters zstd-compressed at `RASTER_ZSTD_LEVEL`); returns warnings (a dropped stale LOD pyramid). Atomicity is the caller's (`atomic::write_atomic`, `temp_sibling`, `sweep_stale_temporaries`).
- `project::read_project<R: Read + Seek>(reader) -> Result<ProjectData, LoadError>`: reads either layout (tree if `project.json` exists, else flat via `read_flat`); an absent optional raster is `None`, an undecodable entry is an error (`read_entry_bytes`). `read_height_samples`, `read_document` read parts.
- `save::write_save` is the lossy legacy interoperability export only (`DECISIONS.md` §7h); `lib::load_save` reads the flat layout.
- Owned state: none. Error cases: `SaveError`, `LoadError`, `zip::ZipError` mapped to `io::Error`.

### 7.8 Tile store (`cartalith_io::atlas::AtlasStore`)
- Filesystem stand-in for the reference's IndexedDB store: `<root>/<worldKey>/meta.json` and `<root>/<worldKey>/ts<tileSize>/LOD<z>/<z>_<col>_<row>.{bin,png}`; keys `world_key`, `atlas_key_str`, `atlas_meta_key`, `atlas_chunk_file`, `fnv1a32_hex`; chunks `encode_chunk`/`decode_chunk`.
- Owned state: the root path only; everything else is on disk. Every operation returns `io::Result` (no swallow-and-false). Not opened beyond its type doc and constructor: method list and eviction (`evict_to`, `clear_world` appear in the test-only list above) **UNVERIFIED**.
- Related in the lane: `io::tiles` (`pack_height16`/`unpack_height16`, `TileManifest`), `spatial::pyramid` (`ChunkId`, `pyramid_dims`, `tiles_in_view`, `baked_cover`), `engine::bake` (`pyramid_tile*`), `engine::channel_atlas`. The live LOD RAM caches are in `cartalith-godot` (lane B).

---

## 8. What this census did not do
- No `cargo clippy` warning count, `cargo deny`, or Criterion benches (proposal §3.1 asks R0 to record them; another lane is running cargo in `C:/cw/r0`, and this lane was told not to build).
- No `pub` struct/enum/const dead-code check; no module-level fan-in.
- `FEATURES.md` feature inventory not re-verified (proposal §3.2 item 1).

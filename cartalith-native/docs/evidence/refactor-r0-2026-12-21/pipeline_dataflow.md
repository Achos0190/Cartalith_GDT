# Generation pipeline as a causal data-flow graph (R0, census lane A, Ruling KL)

Read at the frozen baseline worktree `C:/cw/r0`, detached at main `926d06b9` (2026-12-21). Read-only: nothing was built
or run. Evidence is the symbol named in each row; line numbers are deliberately not used. Where a claim was not checked
in the code it is marked **UNVERIFIED**.

Scope: the terrain pipeline from `cartalith_engine::generate_terrain` / `generate_terrain_inner` (crate
`cartalith-engine/src/lib.rs`), its substrate `tectonic_substrate`, its Godot entries
(`cartalith-godot` `WorldGen::generate_world_structure` / `generate_world_structure_sized`, `absorb`,
`warm_render_caches`), and the civilisation entry `cartalith-godot` `compute_civilisation` at the stage-order level only
(lane B covers civ internals).

Vocabulary, from the Ruling KK audit: **DERIVES** = the stage's output is a function of the layer below it (it reads
the field it changes and its causes). **ADDS** = the stage puts an independent term on top (noise, a stamp, a remap)
whose value does not follow from the layer below. **REPLACES** = it recomputes a field wholesale.

Switch names are `WorldParams` fields (`p.x`, `p.tect.x`, `p.volc.x`, `p.passes.x`, `p.climate.x`, `p.stream.x`,
`p.streak.x`). "App" means `cartalith-godot` `params::defaults()`; "parity" means `WorldParams::defaults()` (§7p).
App values checked in `params::defaults` (opened): `integrate_drainage`, `rough_routing`, `basin_routing`,
`peak_earth`, `hypsometry_earth`, `passes.glacial`, `passes.glacial_ela`, `geology_model` on, `geology_processes` off,
`relief_model` off, `geology_karst`, `geology_carve`, `volc.edifice_model`, `volc.fill_edifice_pits`,
`tect.orogen_relief`, `tect.boundary_crossing_number`, `tect.planet_window`, `tect.belt_zones`, `tect.belt_folds`,
`tect.belt_causal`, `tect.belt_sheets`, `tect.belt_rock`, `tect.high_ceiling`, every `volc.kind_*`,
`volc.morphometry`, `volc.cinder_grid_law`, `volc.cinder_floor_cull`, `volc.dry_active_craters`, `volc.lava_bench`,
`civ.map_rivers` all on. `use_gpu` is not set in `params::defaults` (the shell sets it; not read here: **UNVERIFIED**
which value ships).

---

## 0. Entry points (Godot side)

| Order | Symbol | What it does to the world | Notes |
|---|---|---|---|
| E1 | `cartalith-godot` `WorldGen::generate_world_structure` -> `generate_world_structure_sized` (`#[func]`) | builds `p` by `call_params`, sets `p.world_structure = archetype_knobs(archetype)` | refuses while `bake` is finalized |
| E2 | `cartalith_engine::apply_world_structure_derivation(&mut p)` | when `world_structure.enabled && ws_tect_editable`: writes `p.tect.plates`, `p.tect.vel`, `p.volc.count` from the archetype | **the same three formulas** are re-derived inside generation by `world_structure_derived` with the opposite gate (`enabled && !ws_tect_editable`); see similarity family F15 |
| E3 | `cartalith_engine::resolve_peak(&mut p)` | `p.peak_m = derived_peak_m(p)` when `peak_auto` | `peak_m` feeds every metres<->field-unit conversion below (`geology::m_to_norm`) |
| E4 | `generate_terrain(&p)` -> `generate_terrain_inner(p, false)` | stages S1-S25 below | `force_precarve_flow` is a test-only hatch |
| E5 | `WorldGen::absorb` | `coarse_ocean_wind_fields(field, ...)`, then `compute_civilisation` (section 3), then editors (`SculptEditor::new` takes `river_mask`, `river_floor`), `pipeline_stage_graph` | civ reads the `WorldState` as returned |
| E6 | `WorldGen::warm_render_caches` -> `warm_render_inputs` (worker, after generate) | **no world data written**; fills render caches: `drawn_water_bodies` (a second water-body flood of the final field), `valley_shade_field`, `river_geometry`, `river_colour_field`, `river_detail_field`, starts `market_job_ensure` | caches are keyed (`drawn_water_key`, `river_network_key_str`, `river_paint_key`); it computes world-derived data but stores it only as caches |
| (other) | `generate` / `generate_sized` (Classic) | same `generate_terrain` with `world_structure.enabled = false` | **not opened** (only the WS entry was read) |
| (other) | `preview::land_mask` | runs `tectonic_substrate` (shared function) for the New World preview | shares S4 by construction (`NWP-1`) |
| (re-run) | `staleness::recompute_stale` | after an edit: one `refresh_climate` (hydrology + climate); `channels`, `stream_order`, `river_mask`, `river_floor` and civ stay stale by design | `pipeline_stage_graph` is Height -> Hydrology -> Climate -> Civ |

---

## 1. `generate_terrain_inner`, stage by stage (execution order)

RNG: every stochastic term below is either a **positional hash** (`cartalith_noise::hash/vnoise/fbm/ridged/pvnoise`,
`gpu_hash`) whose value depends only on `(x, y, seed ^ salt)` and so is order-independent, or a **`Mulberry32` stream**
whose draws are consumed in sequence. The Mulberry32 streams found (grep `Mulberry32::new` in the engine crates, opened at
each owner):

| Stream | Seed | Owner | Coupling |
|---|---|---|---|
| plates | `tect.seed as u32` | `cartalith_terrain::build_plates` | self-contained (positions, Lloyd); not shared |
| window | `seed ^ WINDOW_SALT` | `planet_window::window_plates` | self-contained |
| volcanoes | `seed ^ 0x5bf03635` | `stamp_volcanoes_provinces_traced` / `stamp_volcanoes_simple_traced` (passed `&mut` into `place_sized_volcano`, `stamp_one_volcano`) | draw count depends on `volc_count`, `volc.provinces`, the boundary/convergent/divergent candidate pools (from `stress`), never on the field; `EdificeModel` reuses the size roll `r` (no extra draw). Any change to the plate/stress stages moves every volcano |
| crater count | `seed ^ 0x9E37_79B1` | `auto_crater_count` | only under `crater.physical_model` |
| craters | `seed ^ 0x27d4eb2f` | `stamp_craters` | draw count = crater count; independent of the field |
| erosion droplets | `p.seed ^ 0x9e3779b9` | `cartalith_erosion::droplet_kernel` | user Erode op only, not generation |

No two generation stages share a Mulberry32 stream, so stage re-ordering cannot shift another stage's draws; it can only
change a stream's *inputs* (candidate pools), as noted for volcanoes.

### S1 - init and derived counts
- **Symbol**: `ensure_thread_pool`, `progress::begin_run`, `world_structure_derived(p)`.
- **Switches**: `world_structure.enabled`, `ws_tect_editable`.
- **Reads**: `p.world_structure.{fragmentation, tectonic_energy, hotspot_density}` or `p.tect.plates/vel`, `p.volc.count`.
- **Writes**: locals `tect_plates`, `tect_vel`, `volc_count`.
- Kind: parameter derivation.

### S2 - continentality field (World Structure)
- **Symbol**: `cartalith_terrain::generate_continentality_field(gw, gh, world, seed, continentality, fragmentation)`.
- **Switches**: `world_structure.enabled`.
- **Reads**: seed (noise salt `seed ^ 0x00c0_ffee`, positional).
- **Writes**: `continental_field` (local), wrapped as `WorldStructure { ocean_depth, continental_field }`.
- Kind: ADDS (root input; no layer below).

### S3 - device, routing roughness, fill tilt
- **Symbol**: `open_gpu_set(p)`, `record_opened_backend`, `roughness_for(p)` (-> `cartalith_hydrology::Roughness`, salt `"RughRout"` positional), `fill_tilt_for(p)`.
- **Switches**: `use_gpu`, `rough_routing`, `integrate_drainage`, `basin_routing`.
- **Writes**: `gpu_set`, `rough`, `rough_seed`, `tilt` - consumed by every routing below (S16, S19, S20) and stored on `WorldState` (`routing_roughness`, `basin_routing`) so civ and `recompute_stale` route the same tree.

### S4 - tectonic substrate (`tectonic_substrate`)
Sub-stages in order (all inside the one function, shared with `preview::land_mask`):

| Sub | Symbol | Switches | Reads | Writes | Kind |
|---|---|---|---|---|---|
| S4a | `compute_warp(gw, gh, seed, tect.warp, world)` | `tect.warp` | seed (positional noise) | `warp_x/warp_y` | ADDS (root) |
| S4b | `planet_window::window_plates` or `build_plates` | `planet_window_on` (= WS && `tect.planet_window` && map narrower than planet && !world), `tect.lloyd`, `tect.plates` via S1 | seed, `WorldStructure.continental_field` (plate base) | `plates` (`Plate { x, y, vx, vy, base, ...}`), `window_frame` | ADDS (root) |
| S4c | `assign_plates` (JFA Voronoi, CPU) / `cartalith_gpu::assign_plates_grid_gpu_with` (GPU, falls back on any invalid id) / window ids | `use_gpu` | `plates`, `warp` | `plate_id: Vec<u16>` | DERIVES |
| S4d | `planet_window::window_crust` | window only | continental field, `plate_id`, `plates`, `continentality`, `ocean_depth` | `window_crust`, `coast_relief` (positional noise) | DERIVES + ADDS (coast relief) |
| S4e | `compute_stress_typed(gw, gh, world, plate_id, plates, vel, blur_r, window_crust)` | `tect.vel`, `tect.blur_r` | `plate_id`, `plates` | `stress {stress_field, boundary_mask, boundary_type, shear_field}` | DERIVES |
| S4f | `compute_flexure` | `tect.blur_r` | `boundary_mask`, `stress_field` | `flexure_field` | DERIVES |
| S4g | `base_raw` (plate base or window crust); `gauss_blur(base_raw, plate_base_blur_r)` (GPU `gauss_blur_grid_gpu_with` when `use_gpu`); `+ coast_relief` | `tect.narrow_plate_base_blur`, `use_gpu` | `plate_id`, `plates` | `base_raw` (kept as `crust_field`), `base_field` | DERIVES |
| S4h | `build_age_field(gw, gh, boundary_mask)` (chamfer distance, truncated 1.4142, no wrap) | - | `boundary_mask` | `age_field` | DERIVES |
| S4i | `compute_heterogeneity(gw, gh, seed, map_width_km, world, age_field, warp)` | - | `age_field`, warp, seed salt `0x44bb` | `heterogeneity_field` | DERIVES (age) + ADDS (noise) |
| S4j | orogeny (WS on): `trace_boundaries`, `tag_boundary_types`, `world_structure_orogeny_ks`, `belt::belts_on` (Ruling KF gate), `build_orogeny_field` + `smooth_orogeny` (stamps), `belt::build_belt` (BR-2 zones, BR-3 folds, CB-2 causal sections via `planet_window::planet_plates/planet_margins`, `belt::sea_of`), `belt::ground_under`; joins by larger magnitude into `oro` | `world_structure.enabled`, `tect.belt_zones`, `tect.planet_window`, `tect.belt_folds`, `tect.belt_causal`, `tect.belt_rock`, `tect.boundary_crossing_number`, `peak_earth` | `boundary_mask`, `boundary_type`, `stress_field`, `shear_field`, `base_raw`, `plate_id`, `plates`, `tect_vel`, `peak_m` (via `gate_peak_m`) | `oro` (Option), `stamps (before, zone, fold)`, `envelope` | DERIVES from plates/stress; the belt's along-strike noise (`arc_*`, `culmination`, fold pericline salts) ADDS positional terms |
| S4k | height: `compute_height(base_field, stress, flexure, hetero, age, warp, oro, HeightParams)` then one of: `normalize_field` (no belt), `belt::keep_coast` (BR-2), or the causal branch (below) | `tect.alpha/beta/age_inf/flexure/hetero/ridged`, `terrain_detail_k` | everything above | `field` | DERIVES (+ ridged noise `nf`) |
| S4k-causal | `belt::ground_field(raw0, under, zone, share, top)` -> `belt::join_envelope` -> **`level_land(ground)`** (Rulings IH/II/IL/KI; basins on the joined surface, Ruling LA (an)) -> `join_envelope` again (`s3`) -> `belt::structure::build_structure` (CB-6 folds/sheets, stage 3 basins filled by `graded_fill`) -> `belt::dissect::rise` (CB-8 input) -> `geology::beds::BeltBeds::new` + `build_geology` + `set_stage6` (CB-7 stage-6 column) | `tect.belt_causal` (+ `belt_folds`, `belt_sheets`, `belt_rock`, `orogen_relief`, `hypsometry_*`) | `raw0` (S0, field without the belt), `under`, `env_m`, zones, normals, `boundary_type`, `base_raw` | `field`, `belt_env: BeltEnvelope {env_m, lines, raw0, under, ground, sea, front, arc, arc_stamps, structure, rise, beds}` | DERIVES in causal order (Ruling KK item 1) |
| out | `Substrate { plates, plate_id, stress, base_raw, age_field, field, oro, window, belt_rock: (zone, fold, frame), belt_env }` | | | | |

### S5 - arc islands and the sea solver choice
- **Symbol**: `belt::arc_islands(raw0, field, arc, sea, share)`; closure `solve_sea` = `world_sea_level_without` (CB-4b) or `world_sea_level(exact = causal_sea.is_some())` (`exact_world_structure_sea_level` vs the reference's 2000-bin `apply_world_structure_sea_level`).
- **Switches**: `tect.belt_causal` (front tier), `world_structure.continentality`.
- **Reads**: `belt_env.{raw0, arc, sea, front}`, `field`. **Writes**: `arc_islands`, `causal_sea`.

### S6 - orogen relief stage (`orogen_relief_stage`)
- **Switches**: `tect.orogen_relief` (gate), `tect.orogen_gully_irregular`, `tect.belt_causal` (CB-0 zones, CB-8), `tect.belt_rock` (CB-7 beds), `hypsometry_earth` (keeps belt weight).
- **Reads**: `t` = `oro + min(stress, 0)` (rebuilt as `compute_height` forms it), `sea0` (= `apply_world_structure_sea_level` on the **pre-volcano** field, or `p.sea_level`), `peak_m`, `map_width_km`, seed (gully stream `seed + 0x6f72`, positional `gpu_hash`), CB-8: `zone`, `env_m`, `rise`, `cell_km`, `beds`.
- **Writes**: `field` (in place), `belt` weight (-> `orogen_belt` via `late_breach_cells`, `belt_weight` for S12), `cut_m` (-> `cb7_rock` for S14).
- Steps: `orogen::apply_orogen_relief` (**ADDS**: lift and gully noise; under CB-8 the gully term is held off every drawn zone by `cb8_relief_zones`); `orogen_dissect` (stream power `stream_power_kernel_pinned_refreshed` on `field*0.5` with **`resist: 0.0`, `climate_k: 0.0`, `uplift: 0.0`**, pinned outside the belt, below sea and on causal zones); `belt::dissect::dissect` (CB-8: DERIVES, rock-aware when beds exist).
- Then `drop(belt_env)`: nothing after S6 reads stage 3's record.

### S7 - resistance field
- **Symbol**: `planet_window::resistance_from_crust(base_raw, age_field)` (window) or `compute_resistance(gw, gh, plate_id, plates, age_field)`.
- **Reads**: `base_raw` or `plate_id/plates`, `age_field`. **Writes**: `resistance_field`. DERIVES. Moved here from inside the substrate (comment: order-neutral, `nwprev_generate_identity`).

### S8 - volcanism
- **Symbol**: `stamp_volcanoes_provinces_traced` (`volc.provinces`) or `stamp_volcanoes_simple_traced`; then `rift_trend::rift_trend` per rift edifice.
- **Switches**: `volc.count` (S1), `volc.age`, `volc.provinces`, `volc.exclude_transform`, `volc.edifice_model`, `volc.morphometry`, `volc.cinder_grid_law`, `volc.gully_by_kind`, `volc.cinder_floor_cull`, `tect.orogen_relief` (soft top), `geology_model` (trace).
- **Reads**: `stress.boundary_mask`, `stress.stress_field`, `stress.boundary_type`, `plate_id`, `plates`, `peak_m`, `map_width_km`; for the morphometric scale `sea_for_scale` = `apply_world_structure_sea_level(field)` on the **pre-volcano** field (estimate of a value S11 settles); stream `seed ^ 0x5bf03635`.
- **Writes**: `field` (stamps, **ADDS**), `volcanic_field`, `volcano_trace` (edifice table, `rift_bearing`).

### S9 - craters
- **Symbol**: `crater_min_diameter_km`, `auto_crater_count` (`crater.physical_model`), `stamp_craters`.
- **Switches**: `crater.count`, `crater.age`, `crater.physical_model`, `crater.surface_age_myr`, `passes.diffuse_d` (read raw as diffusivity), `tect.orogen_relief` (grey-bar fix: clamp only changed cells).
- **Reads**: seed streams above, `planet.g`. **Writes**: `field` (**ADDS**), `impact_field`.

### S10 - ceiling and clamp
- **Symbol**: `orogen::soft_ceiling`, `soft_ceiling_to`, `high_ceiling_top_with` (Ruling DB), clamp `[0, world_top]`.
- **Switches**: `tect.orogen_relief`, `tect.high_ceiling`, `peak_earth` (headroom).
- **Reads**: `field`; `early_sea` = `solve_sea` on a soft-ceiled-and-clamped copy (so the solve sees the old top). **Writes**: `field`, `world_top`, `early_sea`.

### S11 - sea level
- **Symbol**: `early_sea` / `solve_sea(field)` / `p.sea_level`.
- **Writes**: `sea_level` (stored on `WorldState`). Every later stage reads this value.

### S12 - land-height remap (Ruling IH; non-causal path)
- **Symbol**: `level_land` -> `hypsometry::remap_land_heights_on`; protection `max(belt skirt (hypsometry::soften_belt_skirt), volcanic_field)`.
- **Switches**: `hypsometry_earth` (and `!causal_sea`), `hypsometry_ii`, `hypsometry_il`, `hypsometry_ki`, `hypsometry_kq`.
- **Reads**: `field`, `sea_level`, `belt_weight`, `volcanic_field`, `peak_m`. **Writes**: `field`; `land_at_remap` (kept for S24 whenever `hypsometry_earth`).
- Kind: **REPLACES** land heights per map (a monotone remap; Ruling KK: "re-levels land per map after the belts set their heights"). Under `tect.belt_causal` with a belt drawn it is skipped here because it ran in S4k-causal on the ground only.

### S13 - old volcano kinds (VA-6)
- **Symbol**: `volcano_kinds::reprofile_calderas`, `supervolcano_site`, `stamp_supervolcano`.
- **Switches**: `volc.kind_caldera` (+`edifice_model`, `morphometry`), `volc.kind_supervolcano`, `volc.kinds_force_rare`, `volc.super_scalloped_rim`.
- **Reads**: `volcano_trace.edifices`, `field`, `base_raw`, `plate_id`/`plates` (drift), `sea_level`. **Writes**: `field`, `volcanic_field`, edifice rows, `super_site`.

### S14 - geology column (GF-1) and rock context
- **Symbol**: `geology::build_geology(GeologyInputs)` -> `Geology::Column`; `RockContext { on: geology_processes && column, contrast: tect.resist, r_expose, clock: GeoClock::new(on, geo_age), top }`.
- **Switches**: `geology_model`, `geology_processes`, `geo_age`, `tect.belt_rock` (CB-7 via `cb7_rock`).
- **Reads**: `field`, `sea_level`, `peak_m`, `base_raw`, `boundary_mask`, `boundary_type`, `volcanic_field`, `volcano_trace`, row latitudes (`cartalith_climate::lat_at`), `tect.blur_r`, `belt_rock (zone, fold, frame)`, `cb7_rock (beds, cut_m)`.
- **Writes**: `geology`; `volcanoes` table (trace dropped).
- Kind: DERIVES from the relief and tectonics **after** relief exists (Ruling KK: "the rock is painted ... after the relief exists"; the CB-7 stage-6 column in S4k-causal is the earlier, causal one for belts).

### S15 - construction (GF-11)
- **Symbol**: `cartalith_erosion::construct_relief`.
- **Switches**: `rock_on && relief_model`, skipped (recorded) when `world_structure.enabled`. App: off (`relief_model` false, `geology_processes` false).
- **Reads**: column, `sea_level`, `peak_m`, `blur_r`, `tau`, `resist`, `stress`, `boundary_*`, `base_raw`. **Writes**: `field`, column `construction`.

### S16 - priming drainage
- **Symbol**: `routing_view_with(field, ..., integrate, tilt)` (= `build_routing_surface_with` when `integrate_drainage`, else the field borrowed) -> `compute_flow_with(..., rain None, use_rain false, rough)`.
- **Writes**: `flow_area` (local; first moisture-corrector pass only).

### S17 - priming climate
- **Symbol**: `climate_params_for(p, sea_level)` (`climate_base_shift_c` under `hypsometry_climate`), `compute_temperature`, `weather_params_for`, `simulate_weather_with(field, climate.w_iters, decl 0, rain_upsample())`, `apply_climate_moisture_correctors_with(field, flow_area, ...)`, `apply_ocean_currents` (`climate.currents`).
- **Switches**: `climate.*` (`rain_bspline`, `currents`, `wind_manual`, `bulk_evap`, `terrain_wind_deflection`), `hypsometry_climate`.
- **Reads**: `field`, `sea_level`, `flow_area`. **Writes**: `temperature`, `rainfall`.

### S18 - pre-carve discharge
- `flow_discharge = compute_flow_with(route, Some(rainfall), ...)` only when `!carve_rivers` (or the test hatch). On the carve path it is `Vec::new()` until S19h (`DECISIONS.md` §7f skip; `precarve_flow_skip_leaves_generation_bit_identical`).

### S19 - carve block (`carve_rivers`; parity and app on)
| Sub | Symbol | Switches | Reads | Writes | Kind |
|---|---|---|---|---|---|
| S19a | `RockContext::stream_power` (`stream_power_kernel` / `stream_power_kernel_rock`) then `RockContext::rebound` (`isostatic_rebound`, `lift_column`) | skipped if `constructed` or `streak.skip_light_pass`; `stream.*`, `tect.resist`, `planet.g` | `field`, `stress.stress_field` (uplift source when `stream.uplift > 0`), `resistance_field`, **priming `rainfall`** | `field`, column | DERIVES |
| S19b | `RockContext::threshold_hillslope` | `rock.on` | `field` | `field`, column | DERIVES |
| S19c | `RockContext::karst` | `geology_karst` (+ column) | `field`, priming `rainfall` | `field`, column | DERIVES |
| S19d | `recompute_resistance_after_erosion(resistance, pre, field, 6.0)` | `tect.dynamic_lithology` | `pre`, `field` | `resistance_field` | DERIVES |
| S19e | `RockContext::glacial` | `rock.on && passes.glacial` (app: not here, `rock.on` false) | `field`, **priming `temperature`** | `field`, `resistance_field`, column | DERIVES |
| S19f | `RockContext::coastal` with its own `compute_flow_with` | `passes.coastal` | `field`, priming `rainfall` | `field`, column | DERIVES |
| S19g | routing surface; `RockContext::runoff`; `compute_flow_with` (`flow_for_network`); `build_channels_routed_with` (`river_density`, `map_width_km`, `integrate`, `rough`); `strahler_from_receivers`; `trace_river_polylines`; `river_width_scale_k`; `stamp_river_intensity` (`river_flow_thresh`, `river_render_area_bar`); half widths; `RockContext::carve_widths` (`geology_carve`); `carve_channel_network(field, polys, half_ws, recv, lake_surface, sea, 0.0006)` (skipped by `streak.skip_channel_carve`); `RockContext::strip` | `river_density`, `integrate_drainage`, `rough_routing`, `basin_routing`, `geology_carve`, `geology_karst` | `field`, priming `rainfall` (or karst runoff) | `channels (ChannelResult, slope dropped)`, `stream_order`, `river_mask`, `river_floor`, `field` | DERIVES |
| S19h | refresh in **reference order**: `flow_discharge = compute_flow_with(route(field), Some(&rainfall))` **with the priming rainfall**, then `compute_temperature`, `simulate_weather_with`, `apply_climate_moisture_correctors_with(field, flow_discharge)`, `apply_ocean_currents` | `climate.*` | carved `field`, priming `rainfall` | `flow_discharge`, `temperature`, `rainfall` | REPLACES |

### S20 - generation-time erosion passes (`p.passes.any()`; app: `passes.glacial` on)
In order: `velocity_erode_kernel` (`passes.velocity`; reads `rainfall`); `RockContext::glacial` (`passes.glacial`, unless it ran in S19e; reads `temperature` from S19h, rock-blind when `rock.on` is false: `glacial_kernel_to` / `glacial_kernel_rows` with `glacial_ela_rows`); `RockContext::coastal` (`passes.coastal && !carve_rivers`, reads `flow_discharge`); `hillslope_diffuse_to` (`passes.hillslope`, `hillslope_extent_scale`); `evolve_cycles` x (`stream_power` + `rebound` + `recompute_resistance_after_erosion` + `refresh_climate`); `sediment_fill` (`stream_power`, `compute_flow_routed_with`, `route_sediment`, `RockContext::deposit`); `tidal_flats` (`compute_tide_field` + `apply_tidal_sedimentation`); the `erodeFinish` clamp to `[0, world_top]`; then **`refresh_climate`** (weather first, then discharge with the new rainfall, then correctors, then currents).
- **Writes**: `field`, `resistance_field`, column, `temperature`, `rainfall`, `flow_discharge`. **Not rewritten**: `channels`, `stream_order`, `river_mask`, `river_floor` (from S19g).

### S21 - edifice pit fill (Ruling CO)
- **Symbol**: `edifice_pits::fill_edifice_pits(gw, gh, field, volcanic_field)` (4-connected priority flood on flank cells).
- **Switches**: `volc.fill_edifice_pits && volc.edifice_model` (app on). **Writes**: `field`. Flow, channels and climate are **not** recomputed (its own comment).

### S22 - late belt breach (Ruling CU item 1, CB-0, CB-4)
- **Symbol**: `edifice_pits::flank_mask_from_volcanic_field`; an inline 4-connected open-sea flood from the map edge; `breach_leaves_deep_sea`; `orogen::breach_belt_pits(gw, gh, field, mask, sea_level, max_depth)`.
- **Switches**: `tect.orogen_relief` (`orogen_belt` is `Some`), `tect.belt_causal`.
- **Reads**: `field`, `volcanic_field`, `orogen_belt`, `sea_level`, `peak_m`. **Writes**: `field` (notched sills, filled below-sea hollows).

### S23 - late volcano rows and field steps
- `volcano_kinds::record_supervolcano` (table only); `volcano_kinds::late_kinds` (`volc.kind_dome`, `kind_maar`, `maar_water_sites`; reads `rainfall`, `channels.chan`; writes `field`, rows); `volcano_kinds::flood_basalt_row` (table only); `edifice_pits::dry_active_craters` (`volc.dry_active_craters`; its own 4-connected flood; writes `field`); `lava_flows::lava_benches` (`volc.lava_bench`; writes `field`).

### S24 - coast hold (Ruling IH)
- **Symbol**: inline over `land_at_remap`: any cell that was land at S12 and is now `<= sea_level` is set to `sea + m_to_norm(1 m)`.
- **Switches**: `hypsometry_earth`. **Writes**: `field`.

### S25 - `WorldState`
`sea_level, field, plate_id, boundary_mask, stress_field, age_field, resistance_field, crust_field (= base_raw), boundary_type, shear_field, volcanic_field, impact_field, temperature, rainfall, flow_discharge, integrated_drainage, routing_roughness, basin_routing, channels, stream_order, river_mask, river_floor, gpu_stages_used, geology, volcanoes`.

Last writer of each stored derived field (app defaults), checked by reading the stage list above:

| Field | Last written at | Later `field` writers it does not see |
|---|---|---|
| `channels`, `stream_order` | S19g | S20 (glacial in the app), S21, S22, S23, S24 |
| `river_mask`, `river_floor` | S19g | as above |
| `flow_discharge`, `temperature`, `rainfall` | S20 `refresh_climate` (app); S19h (parity) | S21, S22, S23, S24 |
| `geology` column | S14 (+ S19/S20 only when `rock.on`) | with `geology_processes` off (app): every erosion stage S19-S24 |
| `resistance_field` | S7 / S19d / S20 | - |

---

## 2. Graph

```mermaid
flowchart TD
  P[WorldParams p] --> E2[apply_world_structure_derivation / world_structure_derived]
  E2 --> E3[resolve_peak -> peak_m]
  S2[continentality field] --> S4b
  S4a[compute_warp] --> S4c
  S4b[build_plates / window_plates] --> S4c[assign_plates JFA -> plate_id]
  S4c --> S4d[window_crust + coast relief]
  S4c --> S4e[compute_stress_typed -> stress, boundary_mask/type, shear]
  S4e --> S4f[compute_flexure]
  S4c --> S4g[base_raw -> gauss_blur -> base_field]
  S4d --> S4g
  S4e --> S4h[build_age_field]
  S4h --> S4i[compute_heterogeneity]
  S4a --> S4i
  S4e --> S4j[orogeny stamps + belt::build_belt -> oro, zones, folds]
  S4g --> S4j
  S4f --> S4k[compute_height -> field]
  S4g --> S4k
  S4i --> S4k
  S4j --> S4k
  S4k --> S4kc[causal: ground_field -> join_envelope -> level_land -> structure -> rise -> beds stage 6]
  S4kc --> S6
  S4k --> S6[orogen relief: ADD lift+gullies; dissect resist 0; CB-8 dissect]
  S4e --> S7[resistance_field]
  S4h --> S7
  S6 --> S8[volcanoes ADD stamps]
  S4e --> S8
  S8 --> S9[craters ADD]
  S9 --> S10[soft ceiling + clamp]
  S10 --> S11[sea_level solve]
  S11 --> S12[level_land remap REPLACES land heights]
  S12 --> S13[calderas, supervolcano]
  S13 --> S14[geology column]
  S14 --> S15[construction GF-11]
  S15 --> S16[priming flow_area]
  S16 --> S17[priming climate: temperature, rainfall]
  S17 --> S19a[light stream power + rebound]
  S7 --> S19a
  S19a --> S19g[channels, strahler, polylines, carve]
  S17 --> S19g
  S19g --> S19h[flow_discharge with PRIMING rain; climate refresh]
  S19h --> S20[passes: glacial ... refresh_climate]
  S20 --> S21[fill_edifice_pits]
  S21 --> S22[breach_belt_pits]
  S22 --> S23[domes, maars, dry craters, lava benches]
  S23 --> S24[coast hold]
  S24 --> WS[(WorldState)]
  S19g -. stale after S20-S24 .-> WS
  S20 -. stale after S21-S24 .-> WS
  WS --> CIV[compute_civilisation]
  WS --> WARM[warm_render_caches: drawn water flood, river geometry]
```

---

## 3. Civilisation entry (stage order and terrain fields read; internals are lane B's)

Entry: `WorldGen::absorb` -> `coarse_ocean_wind_fields(ws.field, ...)` (`JpCoarseField` ocean and wind for the planner)
-> `compute_civilisation(&ws, gw, gh, world, map_width_km, river_density, &p.civ, cultures, keep=None, (ocean, wind),
None, lake_balance, lake_inflow_fill)`. Order of the calls in its body (opened, `cartalith-godot` `compute_civilisation`):

1. `sea_live_bridge::water_bodies_at(field, rainfall, ..., volcanoes, LakeBalanceInputs(flow_discharge, temperature))` -> `wb` (its own depression flood; `civ::build_water_bodies` uses an `EPS = 1e-6` raise and a JS-port `MinHeap`).
2. `build_biome_raster(wb.classification, temperature, rainfall)`.
3. `build_slope_field(field)`; `build_lithology(field, age_field, volcanic_field, crust_field, resistance_field, rainfall, sea)` (**the legacy label; `ws.geology` is not read anywhere in `compute_civilisation`**); `build_soil_fertility(lithology, temperature, rainfall, slope, age_field)`.
4. `river_flow_thresh`; `build_water_access(flow_discharge, field, ...)`; `build_wetland_mask` (`civ.biome_k`); `build_carrying_capacity(soil, water_access, biome, temperature, field, sea)`.
5. `build_resource_potentials(boundary_type, flow_discharge, field, rainfall, age_field, volcanic_field, ...)` (GPU variant noted in its comment; CPU per Ruling EZ).
6. `build_raw_slope_field`; `build_route_corridors(field, raw_slope, flow_discharge)`; `build_landmass_quality`; `build_coast_reach(trace_coastline(field))`; `build_flood_field(field, flow_discharge, raw_slope)`.
7. River network: `map_river_network(ws)` = `trace_river_polylines(ws.stream_order, ws.channels.recv)` when `civ.map_rivers` (app on); otherwise `civ_river_network` -> `cartalith_civ::fresh_river_network_with(field, flow_discharge, ..., routing_roughness_of(ws.routing_roughness), fill_tilt_of(ws.basin_routing))` (a re-trace on the final field). Then `build_river_reach`, `build_river_front`, `build_river_on`, `build_river_confluence`.
8. `build_settlement_suitability(soil, water_access, carrying_cap, field, slope, SuitabilityCtx{flow, rain, ...})`.
9. Placement: `find_settlement_seeds`, `place_settlements_on_rivers(seeds, suit, field, wb.classification, wb.fill_level, flood, flow_discharge, ...)`, `harbour_badge`.
10. Network: `civ_iterative_network_with(field, flow_discharge, river_order, biome, wb.classification)`, `civ_betweenness_from_adjacency`, `civ_select_metropolises`, `way_merge::civ_merge_network_paths`.
11. `build_travel_cost(field)`; naming (`civ_name_rng`, `name_and_populate_settlements_with_rng`); junction settlements (`junction::civ_junction_settlements`, stream `JUNCTION_STREAM_SEED ^ n`); villages on rivers (`civ_seed_villages_on_rivers`, routing grid capped at `RW_CAP`); way consolidation (`civ_consolidate_merged_ways` / `civ_consolidate_and_smooth_ways`); village add-ons; recovery (`timeline::civ_apply_recovery`).
12. Trade: `civ_world_mean_resources`, `civ_place_resource_context`, `civ_resource_trade_balance`.
13. `build_coast_sdf(field)` (JFA); explanations; territory (`border_terrain::assign_territory_terrain` with `civ.border_friction`, or `assign_territory`); provinces; continents (`civ_continents_with_cultures`).
14. Ports (coastal, `river_port::river_port_mouth`); `civ_sea_routes_lanes(ports, field, wb.classification)`; tids; `timeline::civ_current_agrarian_density(carrying_cap, water_access, biome, rainfall, field)`; the rest **not read** (lane B).

Terrain fields civ reads: `field`, `sea_level`, `rainfall`, `temperature`, `flow_discharge`, `age_field`, `volcanic_field`, `crust_field`, `resistance_field`, `boundary_type`, `volcanoes`, `stream_order`, `channels.recv`, `integrated_drainage`, `routing_roughness`, `basin_routing`. **Not read**: `geology`, `river_mask`, `river_floor`, `plate_id`, `stress_field`, `shear_field`, `impact_field` (by grep of `ws.` inside `compute_civilisation`; `river_mask/river_floor` go to `SculptEditor` in `absorb`).

---

## 4. Flags

### (a) A stage that ignores an input it should causally depend on
- **a1** `orogen::apply_orogen_relief` (S6) adds a lift and a gully lattice that read no fold or rock (Ruling KK audit). Under `tect.belt_causal` the gully term is held off every drawn zone (`cb8_relief_zones`) but the lift term is applied as before: **the lift's inputs were not re-checked in `apply_orogen_relief`'s body (UNVERIFIED beyond the call site)**.
- **a2** `orogen_dissect` (S6) runs stream power with `resist: 0.0`, `climate_k: 0.0`, `uplift: 0.0` (opened): ignores rock, rain and uplift. The rock column it would need is built at S14, after it (only the CB-7/CB-8 path reads rock, from S4k-causal's stage-6 column).
- **a3** Stream power's uplift term (S19a, S20 `evolve`/`sediment_fill`) is built from `stress.stress_field` (the substrate's boundary stress; `stream_power_core_with` normalises it by its max times `stream.uplift`, falling back to `field - 0.3` when the stress sums under `1e-3`), not from the belt envelope `env_m` or `oro` that set the mountains. Dormant while `stream.uplift = 0` (its own comments say the default is 0; the app value was not checked: **UNVERIFIED**).
- **a4** `compute_civilisation` builds soils from `cartalith_civ::build_lithology` (legacy label on the finished, rained-on surface) and never reads `ws.geology`, although the app builds the GF-1 column (`geology_model` on).
- **a5** With the app's `geology_model` on and `geology_processes` off, every erosion stage (S19a-S20) is rock-blind (`RockContext.on` false): the column exists and no landform process reads it (a documented choice, `GEOLOGY_FIRST_SCOPE.md` §5.6, cited in the code, not re-read here).
- **a6** `cartalith_climate::tides::compute_tide_field` measures coast distance with `cartalith_terrain::infer::chamfer_dist`, whose doc says "World-wrap is not applied": on a world map tidal distances do not cross the seam. Reached only by `passes.tidal_flats` (off in both defaults as far as read).

### (b) A stage whose output a later stage overwrites or undoes
- **b1** `level_land` / `hypsometry::remap_land_heights_on` (S12) re-levels the land heights that S4k, S6 and S8 set (non-causal path; Ruling KK). The causal path moves it into the substrate (S4k-causal), before the envelope joins.
- **b2** S20's passes (`glacial` in the app; also `velocity_erode_kernel`, `hillslope_diffuse_to`, `evolve`, `sediment_fill`, tidal, the clamp) rewrite `field` after S19g fixed `channels`, `stream_order`, `river_mask`, `river_floor`. The stored network and `river_floor` then describe the pre-pass surface; `recompute_stale` documents that it never rebuilds the network either.
- **b3** S21 `fill_edifice_pits`, S22 `breach_belt_pits`, S23 `late_kinds` / `dry_active_craters` / `lava_benches` and S24's coast hold write `field` after the last `flow_discharge` / `temperature` / `rainfall` (S20's `refresh_climate` in the app) and after the channels: those stored fields are stale against the final `field`. `fill_edifice_pits`' own comment says flow, channels and climate are deliberately not recomputed; the breach notches sills, which changes drainage the stored `flow_discharge` does not show.
- **b4** S24's coast hold lifts every cell that was land at S12 and is now at or under the sea back to `sea + 1 m`: it undoes `carve_channel_network` (S19g) and coastal/glacial cuts at river mouths and the coastal fringe, after `river_floor` recorded the carved floor there (field and `river_floor` then disagree on those cells; count not measured).
- **b5** S10's `soft_ceiling_to` + clamp saturates the tops S6 and S8 wrote (designed, Ruling DB; listed for completeness).
- **b6** S19h's refresh replaces S17's priming climate wholesale; the priming values survive only inside S19a-S19f (the reference's order; listed for completeness).

### (c) A stage that reads a field before the stage that should produce it
- **c1** S6 judges land against `sea0` (`apply_world_structure_sea_level` on the pre-volcano field), while the world's sea level is solved at S10/S11 after volcanoes, craters and the clamp (the code comment says the term never moves a cell across the split, so the anchor's land count is unchanged: an argument, not re-measured here).
- **c2** S8's morphometric volcano scale (`EdificeModel::Morphometric { m_per_unit }`) uses `sea_for_scale`, an estimate of S11's sea level from the pre-volcano field (Ruling CX item 4's documented workaround).
- **c3** S19h routes the stored `flow_discharge` with the **priming** `rainfall` (pre-carve surface) and only then recomputes `rainfall`. On any world where S20 does not run (`WorldParams::defaults`, and any app world with every pass off), the stored `flow_discharge` and `rainfall` describe different surfaces. `refresh_climate` (S20, `recompute_stale`) does the opposite order (weather first) by deliberate divergence (`DECISIONS.md` §7p, its doc), so the pipeline has two refresh orders.
- **c4** S19e (`rock.on`) and S20 `glacial` read `temperature` computed before the stages just ahead of them changed the field (S19e: priming climate, before the light pass; S20: the S19h climate, before `velocity_erode_kernel` in the same block).
- **c5** The GF-1 column (S14) is computed before erosion; with `geology_processes` off nothing updates it, so any later reader of `WorldState::geology` reads exposure from the pre-erosion surface against the final `field`. Which readers exist (render rock paint `cartalith-engine` `rock_paint`, landmarks) was **not opened: UNVERIFIED**.

### Notes (not flags)
- Every Mulberry32 stream is owned by one stage (table in section 1); re-ordering stages cannot shift another stage's draws.
- The final field is depression-flooded by several independent fills after generation: civ's `build_water_bodies`, the render's `drawn_water_bodies`, plus generation's own routing surfaces. They use different raises (ULP vs `1e-6`) and heaps; whether the lakes they find agree was not measured (similarity family F1).
- Two river networks can exist: generation's (`channels`/`stream_order`) and civ's `fresh_river_network_with` when `civ.map_rivers` is off (app: on).

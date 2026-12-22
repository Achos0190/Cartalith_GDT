//! orchestrator: owns WorldState, runs the pipeline stages in order
//!
//! `generate_terrain()` (reference HTML `generate()`, lines 3339-3391, its
//! `buildTectonicSubstrate` prefix at lines 3396-3462, and — when
//! `carve_rivers` is on, the JS default — `carveRiverValleys()` at lines
//! 8761-8789) — the sync, no-worker-pool path specifically, since this port
//! has no browser worker pool (`ARCHITECTURE.md`, threading: Rust's
//! equivalent is `rayon`, not ported yet for this stage). Runs every
//! already-ported subsystem in the JS engine's own order, from a seed all
//! the way through carved river valleys — the same point a fresh default
//! `generate()` call leaves `field`/`tempField`/`rainField`/`flowField` at.
//!
//! ## World-Structure archetypes — ported, including graph-driven orogeny
//!
//! `state.world_structure.enabled` (default `false`, so this whole section
//! is a no-op path at the JS engine's own defaults) now runs
//! `generate_continentality_field`/`apply_world_structure_sea_level`
//! (`cartalith-terrain`) and derives `tect.plates`/`tect.vel`/`volc.count`
//! from the archetype's own params (`deriveFromWorldStructure()`, reference
//! HTML lines 2528-2538) exactly as JS does. JS's `deriveFromWorldStructure()`
//! also always sets `state.tect.tectonicGraph=true` alongside that
//! derivation (the only trigger this port models — nothing here exposes an
//! independent toggle, matching JS's own only caller); when enabled, this
//! traces `stress.boundary_mask` into typed polylines
//! (`trace_boundaries`/`tag_boundary_types`; the v2.35 crossing-number tracer
//! under `tect.boundary_crossing_number`, `RC_ENGINE_CHANGES.md` §6b.1) and
//! stamps `build_orogeny_field` and `smooth_orogeny` (T2+T3, reference HTML
//! lines 2981-3080) into `oro`,
//! which `compute_height` folds in exactly as `fillHeightRows`'s own
//! `T=oro?oro[i]+Math.min(sf,0):sf` does — the kept negative (divergent)
//! stress layered under the structured margin features, not replaced by
//! them. `foldIntensity`/`trenchDepth`/`faultBlock` (JS's own orogeny-only
//! T5 tuning knobs) aren't exposed as configurable params, but on this path
//! the reference never uses its null-coalescing fallbacks either:
//! `deriveFromWorldStructure()` sets `foldIntensity = 0.6 + tectonicEnergy`
//! and `trenchDepth = 0.7 + 0.8·oceanDepth` (each through `+toFixed(3)`), and
//! `state.tect` carries `faultBlock: 0.6` (v2.10 2265, 2536-2538; v2.11 2291,
//! 2562-2564). [`world_structure_orogeny_ks`] ports exactly that (Ruling AS,
//! 2026-09-24 — until then this port hardcoded `0.16`/`1.0`/`0`, which the
//! reference never reaches with World Structure on).
//!
//! ## What else this deliberately does NOT reproduce, and why
//! - **Ocean-current SST folding** (`state.climate.currents`, JS default
//!   `true`): ported (`cartalith_climate::ocean_sst_anomaly`/
//!   `apply_ocean_currents`, both built on `compute_ocean_current`/
//!   `deflect_flow`) and reachable via `p.climate.currents`, now fully
//!   verified (`compute_ocean_current` golden-tested bit-exact including
//!   its western-intensification heuristic; the two orchestration
//!   functions checked line-for-line against JS) — see
//!   `WeatherParams::currents`'s own doc comment. **Defaults `true` here
//!   since 2026-08-15**, matching JS: `golden_parity_ocean_current.rs` and
//!   the re-extracted `golden_parity_weather.rs` (its own `currents_case`)
//!   cover it on. `golden_parity_carve.rs` alone still pins it `false`
//!   explicitly, by choice, not by any remaining default.
//! - **Terrain wind deflection** (`buildWind`'s `deflectFlow` block, JS
//!   unconditional since v1.78): ported (`cartalith_climate::deflect_flow`,
//!   now golden-verified — `golden_parity_deflect_flow.rs`, bit-exact) and
//!   reachable via `p.climate.terrain_wind_deflection`. `build_wind`'s own
//!   wiring around it (the `block` field's `land`/`mtn` terms, the
//!   `DeflectFlowParams` constants, the elevation-band damping combine)
//!   checked line-for-line against reference HTML lines 5521-5535 — matches
//!   exactly. **Defaults `true` here since 2026-08-15**
//!   (`WorldParams::defaults()`), matching JS's own unconditional (always-on)
//!   behaviour: `golden_parity_deflect_flow.rs` and the re-extracted
//!   `golden_parity_weather.rs`/`golden_parity_pipeline.rs` cover it on.
//!   `golden_parity_carve.rs` alone still pins it `false` explicitly, by
//!   choice (see that file), not by any remaining default.
//! - **Dynamic lithology** (`state.tect.dynamicLithology`, default `false`):
//!   ported and wired in (`recompute_resistance_after_erosion`, gated on
//!   `p.tect.dynamic_lithology` exactly as JS gates it on the flag of the
//!   same name in `eroFinish`) — off at the default, so this pipeline is
//!   bit-identical to before unless a caller opts in.
//! - **`enforceRiverChannels()`**: a no-op on any *fresh* `generate()` —
//!   `riverMask` only ever gets cells locked by a PRIOR `carveRiverValleys`
//!   call (or manual river brushing, which this port doesn't have), and
//!   both start empty on a fresh world. `generate_terrain` always runs
//!   fresh, so this call is always a no-op here and is omitted rather than
//!   ported as dead code.
//! - **River-network render/export helpers** (`splitRiverPolylines`,
//!   `riverSinuAmp`/`riverSinuosity`, `buildFeatureRegistry`,
//!   `buildRiverNetwork`'s own width/intensity/depth "cells" stamping
//!   loop): all render- or export-time concerns, not part of the
//!   generate()/carve pipeline — `carveRiverValleys` computes its own,
//!   simpler per-polyline half-width directly rather than reusing that
//!   loop's per-cell output (reference HTML's own comment on
//!   `splitRiverPolylines`: "Applied at the render/export sites ONLY;
//!   traceRiverPolylines itself is untouched so the generate()/carve
//!   pipeline stays bit-identical").

/// Cartalith's generation-stage dependency chain as a deferred staleness
/// graph (`UNIFIED_TOOL_PLAN.md` milestone A). `generate_terrain_inner`
/// below does not consult it directly, but it is wired: `cartalith-godot`
/// (`recompute_stale`, `pipeline_stage_graph`) drives the shell's partial
/// recompute, reached from `right_dock.gd`/`world_workspace.gd`/`app.gd`/
/// `menus.gd`/`phone_menu.gd`.
pub mod staleness;

/// The process-global, ten-stage progress counter the Android spec's staged
/// generation readout reads (`ANDROID_UI_SPEC.md` §1.3). Wired: every
/// `advance()` call in `generate_terrain_inner` below is real, not a stub.
pub mod progress;

/// `sculptCommit`'s River/Lake water hooks (`UNIFIED_TOOL_PLAN.md`
/// milestone C). `generate_terrain_inner` below does not call it, but it is
/// wired: `cartalith-godot::sculpt_bridge` calls `commit_sculpt_pass` from a
/// real sculpt commit, reached from `viewport_host.gd`/`tool_bar.gd`/
/// `world_workspace.gd`/`app.gd`/`right_dock.gd`.
pub mod sculpt_commit;

/// `exportRegionTiles`' assembly of the region-export archive, complete with
/// its per-tile PNG, gzip and `.zip` steps (`UNIFIED_TOOL_PLAN.md` milestones
/// E and E2). Wired: `cartalith-godot::lib.rs` calls
/// `export_region_tiles`/`zip_region_export`, reached from
/// `data_manager_window.gd`/`engine_bridge.gd`/`right_dock.gd`; also used by
/// the LOD tile bake (`bake.rs`) and slippy export.
pub mod region_export;

/// The LOD tile-pyramid bake, the persistent atlas it writes into, the
/// portable `World/` archive, and the finalize lock that keeps a baked world
/// from being regenerated out from under its own atlas
/// (`GUI_GAP_REGISTER.md` WW-01/PR-10/S4/S5).
pub mod bake;
/// The LOD pyramid under XYZ/TMS/WMTS addressing (`FUNCTIONAL_CONTRACT.md`
/// capabilities 6/9, §7d modernize — no reference ancestor).
pub mod slippy_export;

/// `exportGeoJSON` and its two feature builders (`UNIFIED_TOOL_PLAN.md`
/// milestone E2). Wired: `cartalith-godot::geojson_bridge` calls it from a
/// real `#[func]`, reached from `data_manager_window.gd`/`engine_bridge.gd`.
pub mod geojson;

/// Heightmap import + the tectonic-inversion pass that makes an imported
/// elevation field behave like a generated world (`GENERATION_PARAMETERS.md`).
pub mod import;

/// `centerLandmasses()` — the X-rotation that moves the emptiest meridian
/// to the map edge, over every retained raster at once
/// (`GUI_GAP_REGISTER.md` MS-01).
pub mod center;

/// `erode()` — the reference's droplet-erosion button (`PARITY_AUDIT.md` §23
/// F11). An OP, not a generation stage: `generate_terrain` below does not call
/// it, and it takes its own `ErodeOpts` rather than `WorldParams` fields.
pub mod erode_op;

/// **EF-0** (`ELEVATION_FIELD_ARCHITECTURE_RESEARCH.md` §5) — the elevation
/// field as a queryable, deterministic, multi-resolution primitive over a
/// world: one pyramid tile's refined elevation, or one point of it. Composes
/// `bake`'s own `pyramid_tile` and `cartalith-terrain`'s new
/// `sample_elevation` with the world's seed and sea level. Unwired: no Godot
/// bridge calls it yet, deliberately.
pub mod elevation;

/// **EF-9.1** (`ELEVATION_FIELD_ARCHITECTURE_RESEARCH.md` §8.3) -- per-tile
/// importance: footprint aggregates of terrain, hydrology and geology inputs,
/// scored with weights fitted against EF-9.0's measured refinement gain. A
/// pure addition: it chooses nothing, draws nothing, and no generation or
/// bridge code calls it yet (EF-9.2 and EF-9.4 are the consumers).
pub mod importance;

/// **EF-9.2** (`ELEVATION_FIELD_ARCHITECTURE_RESEARCH.md` §8.3) -- the
/// subdivision rule: which pyramid tiles of a view to draw (today's zoom-only
/// level, plus at most one promoted level for the highest-importance tiles
/// within a budget and a cap) and in what order to synthesise them. A pure
/// addition: nothing calls it yet (EF-9.4 wires it), and with importance
/// absent or uniform it returns today's selection and order exactly.
pub mod subdivision;

/// **EF-9.4's continuous effective level** (`ELEVATION_FIELD_ARCHITECTURE_RESEARCH.md`
/// §8.5) -- importance as a smooth per-position boost to the zoom's continuous
/// level, with a per-pixel morph (CDLOD's distance morph with importance in
/// place of distance): the weight arithmetic the tile shader runs, its
/// continuity tests, and the once-per-world boost field. Display only; no
/// generation code calls it.
pub mod continuous_lod;

/// The channel atlas — the world's affordance fields packed three to an RGB8
/// PNG, plus its decode manifest (`chanAtlasChk`, `PARITY_AUDIT.md` §5 item
/// 14). Data, not a picture: the export raster it ships alongside is
/// `cartalith-godot`'s `render::bake_rect`.
pub mod channel_atlas;

/// GF-7's geological clock (`GEOLOGY_FIRST_SCOPE.md` §4.12, Ruling BJ): the
/// response laws and the effective pass/iteration counts for
/// [`WorldParams::geo_age`]. Scales nothing unless `geology_processes` is on
/// and τ ≠ 1; see the module's own doc for what it must never do.
pub mod geo_clock;

/// GF-8 (`GEOLOGY_FIRST_SCOPE.md` §4.13, Ruling BJ): lithology painting's
/// bake and the differential re-erosion of the painted window. **No
/// production caller yet**: the shell's Rock paint target (GF-8's second
/// slice) is to call [`rock_paint::commit`] from `WorldGen::paint_commit`;
/// today only `tests/gf8_rock_paint.rs` does. Nothing in `generate_terrain`
/// calls it, so it cannot move a generated world.
pub mod rock_paint;

/// **NWP-1** (`NEW_WORLD_PREVIEW_PROPOSAL.md`, Ruling CE): the New World
/// dialog's seed preview -- a coarse land/ocean mask from the same
/// [`tectonic_substrate`] generation runs, with two cell-unit corrections.
/// Wired: `cartalith-godot`'s static `WorldGen::preview_land_mask` calls it.
pub mod preview;

/// The New World dialog's plate count from the map width: the Rust candidate for the shell's rule, measured equal by
/// FX-15a (`REFACTOR_PLAN.md` §3.3). No production caller until T6.
pub mod plates;

/// Per-kernel GPU-versus-CPU hashes and timings, run on each device to find
/// which GPU kernel makes a seed's world differ between devices
/// (`PERFORMANCE_BENCHMARKS.md` §12.6). An `#[ignore]`d measurement.
#[cfg(test)]
mod gpu_divergence_bench;

use cartalith_climate::{
    apply_climate_moisture_correctors_with, apply_ocean_currents, compute_temperature, simulate_weather_with,
    ClimateParams, CoarseUpsample, WeatherParams,
};
use cartalith_climate::tides::{compute_tide_field, TideParams};
use cartalith_erosion::{
    apply_tidal_sedimentation, isostatic_rebound,
    recompute_resistance_after_erosion, route_sediment, stream_power_kernel, velocity_erode_kernel, CoastalParams,
    GlacialParams, StreamPowerParams, VelocityParams,
};
use cartalith_hydrology::{
    build_channels_routed_with, compute_flow_routed_with, compute_flow_with, carve_channel_network, river_width_scale_k,
    routing_view_with, strahler_from_receivers, trace_river_polylines, ChannelResult,
};
use cartalith_terrain::{
    apply_world_structure_sea_level, assign_plates, build_age_field, build_orogeny_field, build_plates,
    compute_flexure, compute_height, compute_heterogeneity, compute_resistance, compute_stress, compute_warp,
    gauss_blur, generate_continentality_field, normalize_field, smooth_orogeny, stamp_craters,
    tag_boundary_types, trace_boundaries,
    HeightParams, OrogenyParams, WorldStructure,
};

// `Math.round` (ties toward `+Infinity`), from `cartalith-jsmath`.
use cartalith_jsmath::js_round;

use std::sync::Arc;

/// `(fold_k, trench_k, fault_block_k)` for [`OrogenyParams`] with World
/// Structure on — the reference's own values on that path (Ruling AS,
/// 2026-09-24). `deriveFromWorldStructure()` (v2.10 2536-2538) sets
/// `foldIntensity = +(0.6 + tectonicEnergy·1.0).toFixed(3)` and
/// `trenchDepth = +(0.7 + oceanDepth·0.8).toFixed(3)`; the orogeny call site
/// (v2.10 3442) passes `foldK: 0.16·foldIntensity`, `trenchK: trenchDepth` and
/// `faultBlockK: state.tect.faultBlock`, which `state.tect` initialises to
/// `0.6` (v2.10 2265) and nothing on the World-Structure path changes.
pub fn world_structure_orogeny_ks(ws: &WorldStructureParams) -> (f64, f64, f64) {
    let fold_intensity = cartalith_jsmath::js_to_fixed(0.6 + ws.tectonic_energy * 1.0, 3);
    let trench_depth = cartalith_jsmath::js_to_fixed(0.7 + ws.ocean_depth * 0.8, 3);
    (0.16 * fold_intensity, trench_depth, 0.6)
}

/// `state.tect` (reference HTML line 2264-2265) — the formula's real tuning
/// knobs, plus `resist` (`streamParams()`'s erodibility-resistance weight,
/// now read by `carveRiverValleys`'s light stream-power pass) and
/// `dynamic_lithology` (`eroFinish`'s L4 exhumation-hardening gate — see
/// `recompute_resistance_after_erosion`'s call site below). The remaining
/// World-Structure-gated fields (`tectonicGraph`/`foldIntensity`/
/// `trenchDepth`/`faultBlock`) stay omitted: the reference sets them only in
/// `deriveFromWorldStructure()`, which this port models as
/// [`world_structure_orogeny_ks`] off [`WorldStructureParams`] rather than as
/// independent knobs (see the module doc comment).
#[derive(Clone, Debug, PartialEq)]
pub struct TectonicParams {
    pub seed: i32,
    pub plates: usize,
    pub vel: f64,
    pub warp: f64,
    pub blur_r: f64,
    pub alpha: f64,
    pub beta: f64,
    pub age_inf: f64,
    pub ridged: bool,
    pub lloyd: usize,
    pub flexure: f64,
    pub hetero: f64,
    pub resist: f64,
    pub dynamic_lithology: bool,
    /// Blur the plate-base field with [`PLATE_BASE_BLUR_K`] (source v2.57)
    /// rather than [`PLATE_BASE_BLUR_K_V2_10`] -- see [`plate_base_blur_r`].
    ///
    /// **`false` here and `true` in the shipped app** (`cartalith-godot`'s
    /// `params::defaults`), the same split as `integrate_drainage`: this
    /// function is the goldens' parity baseline, captured from the v2.10/v2.11
    /// reference, which blurred at 0.35. `DECISIONS.md` §7n registers v2.57
    /// as a re-baseline to carry; Ruling AP authorises carrying it.
    pub narrow_plate_base_blur: bool,
    /// **Orogen relief** (owner Ruling CU item 1, 2026-10-19;
    /// `MOUNTAIN_RELIEF_INVESTIGATION_2026-10-17.md` H1 and H2 at its §4
    /// defaults): add a belt-localised, kilometre-keyed gully relief term to
    /// the normalised height field before volcanism
    /// ([`cartalith_terrain::orogen::apply_orogen_relief`]), and let volcano
    /// stamps and that term saturate smoothly toward 1
    /// ([`cartalith_terrain::orogen::soft_ceiling`]) instead of being clipped
    /// flat. The investigation measured every belt as one smooth swell (top
    /// decile median slope 0.3-2.8°, crests no denser than the lowlands).
    ///
    /// **`false` here and `true` in the shipped app** (`params::defaults`), the
    /// `integrate_drainage` split (`DECISIONS.md` §7p): this function is the
    /// goldens' parity baseline and the reference has no such term. A save
    /// without the key reloads `false`, so a project saved before the ruling
    /// regenerates as it was saved. It never changes the land mask (see the
    /// orogen module's doc).
    pub orogen_relief: bool,
    /// **Irregular gully spacing** (owner Ruling IQ item 2, 2026-12-01;
    /// `docs/evidence/planet-look-2026-11-30/README.md` C2(b)): where
    /// [`cartalith_terrain::orogen::MIN_LATTICE_CELLS`] clamps the first gully
    /// lattice (a 40 075 km world on 2 048 cells: 117 km), each lattice point's
    /// stripe takes its own spacing, turn and strength from the seed
    /// ([`cartalith_terrain::orogen::OrogenInputs::irregular`]), so the ribs stop
    /// drawing a regular comb. Reads only with [`Self::orogen_relief`] on; a no-op
    /// wherever the clamp does not bind. A hidden key: **`false` here**, `true`
    /// in `cartalith-godot`'s `params::defaults`, `false` when a save lacks it.
    /// `DECISIONS.md` §7p.
    pub orogen_gully_irregular: bool,
    /// **The crossing-number junction predicate** (source v2.35,
    /// `RC_ENGINE_CHANGES.md` §6b.1; owner, 2026-12-13: "Pull in the
    /// multiridge belts", scheduled under Ruling AP): trace the plate-boundary
    /// skeleton with [`cartalith_terrain::trace_boundaries`]'s crossing-number
    /// branch count and its walk instead of the raw neighbour count, so an
    /// ordinary diagonal staircase is one margin rather than a chain of
    /// one-cell "junctions". The orogeny stamp reads each margin's mean stress
    /// and its ocean side per polyline, so a whole margin now gets one
    /// amplitude and one side instead of many fragments' own.
    ///
    /// Reaches terrain only with World Structure on (the only caller of the
    /// orogeny field). A hidden key: **`false` here**, `true` in
    /// `cartalith-godot`'s `params::defaults`, `false` when a save lacks it.
    /// `DECISIONS.md` §7p.
    pub boundary_crossing_number: bool,
    /// **A region is a window onto a planet's plates** (BR-1, owner Ruling KC
    /// D1, 2026-12-13, *"Window onto a planet"*;
    /// `MOUNTAIN_BELT_REALISM_STUDY.md` section 7.1): under World Structure, a
    /// map that does not wrap and is narrower than the planet takes its plates,
    /// its per-cell crust and its margins' types from
    /// [`cartalith_terrain::planet_window`] instead of `build_plates` and
    /// `assign_plates` on its own grid, so an 800 km map sees one or two margins
    /// instead of a planet's network. World maps and Classic worlds never read
    /// it. A hidden key: **`false` here**, `true` in `cartalith-godot`'s
    /// `params::defaults`, `false` when a save lacks it. `DECISIONS.md` §7p.
    pub planet_window: bool,
    /// **Mountain belts as zones in kilometres** (BR-2 and LB-2, owner Rulings
    /// KC D2 and KE, 2026-12-13; `MOUNTAIN_BELT_REALISM_STUDY.md` sections 7
    /// and 10.5): under World Structure, on a map with a planet frame (a window,
    /// [`planet_window_on`], or a world map), collision and ocean-continent
    /// margins are drawn by [`cartalith_terrain::belt::build_belt`] (foreland
    /// basin, fold-and-thrust wedge, core, plateau, retro slope, in km, on the
    /// side the plates decide, shaped by the margin's convergence and its
    /// foreland column) instead of `build_orogeny_field`'s cell-unit stamps.
    /// Classic worlds and World Structure regions without a window never read
    /// it. A hidden key: **`false` here**, `true` in `cartalith-godot`'s
    /// `params::defaults` since owner Ruling KF (2026-12-13), whose gate
    /// (`belt::belts_on`) draws the belts on the planet, on windows of 3 200 km
    /// and wider, and below that only where the window shows a long enough
    /// collision margin; `false` when a save lacks it. `DECISIONS.md` §7p.
    pub belt_zones: bool,
    /// **The fold field over the belts** (BR-3 and LB-3, owner Rulings KB, KC,
    /// KE and KF; `MOUNTAIN_BELT_REALISM_STUDY.md` sections 7.1 and 10.5):
    /// where [`Self::belt_zones`] draws a belt, trains of doubly plunging
    /// folds parallel to the margin, their wavelength 27 times the foreland
    /// column's competent member (wider over salt, box folds there), en echelon
    /// under oblique convergence ([`cartalith_terrain::belt::FOLD_PER_COMPETENT`]
    /// and its neighbours). Separate from `belt_zones` so a world saved with
    /// BR-2's belts before the folds existed regenerates as it was saved. A
    /// hidden key: **`false` here**, `true` in `cartalith-godot`'s
    /// `params::defaults`, `false` when a save lacks it. `DECISIONS.md` §7p.
    pub belt_folds: bool,
    /// **The causal mountain-belt pipeline** (owner Rulings KK and KM,
    /// 2026-12-14; `MOUNTAIN_BELT_REALISM_STUDY.md` section 11): one switch for
    /// milestones CB-0 to CB-9, each landing behind it. Built so far, CB-0:
    /// where [`Self::belt_zones`] draws a belt, the orogen relief stage reads
    /// its zones (`cartalith_terrain::orogen::OrogenInputs::zone`: no gullies
    /// in the fold belt, internal zone, retro wedge, foreland basin or
    /// basement arches; no lift on any drawn zone), and the late breach
    /// (`orogen::breach_belt_pits`) reaches every zone cell, not only the
    /// dissected belt. A hidden key: **`false` here (the JS parity boundary),
    /// `true` in `cartalith-godot`'s `params::defaults` since CB-9** (Ruling KM,
    /// O4: one switch-on at the end, so no world is saved on a half-built
    /// pipeline; done 2026-12-21, `915e264f`, and it moves with
    /// [`Self::belt_sheets`] and [`Self::belt_rock`], Ruling LA (ap)); `false`
    /// when a save lacks it, so an older world regenerates as made. CB-4 adds the **tiers**: where Ruling KF's gate is shut
    /// the world draws the front tier (fold belt and front, no plateau, the
    /// summit held at `PEAK_BASE_M`) in place of the old stamps, and the sea
    /// level is solved on an exact order statistic
    /// ([`cartalith_terrain::exact_world_structure_sea_level`]). `DECISIONS.md` §7p.
    pub belt_causal: bool,
    /// **Thrust sheets on wide bare flanks** (CB-6's step 5b; `MOUNTAIN_BELT_REALISM_STUDY.md` section 11.10, "Thrust
    /// sheets on wide bare flanks: the build specification"; owner Ruling LA (e), (o) and (p), 2026-12-20): with
    /// [`Self::belt_causal`] and [`Self::belt_folds`] on, imbricate thrust sheets on the outer half of every bare flank
    /// at least 110 km wide (`cartalith_terrain::belt::structure::SHEET_W0_KM`), as a subaerial accretionary prism where
    /// that flank is forearc (Ruling LA (p)). Read only under both switches. A hidden key: **`false` here (the JS parity boundary),
    /// `true` in `cartalith-godot`'s `params::defaults` since CB-9** (2026-12-21, moving with [`Self::belt_causal`], Ruling LA
    /// (ap)); `false` when a save lacks it. `DECISIONS.md` §7p.
    pub belt_sheets: bool,
    /// **CB-7, rock types** (`MOUNTAIN_BELT_REALISM_STUDY.md` section 11.11; owner Ruling LA (r), (v), (w), (y), (z),
    /// (aa), (ab), (af) and (ai), 2026-12-20): with [`Self::belt_causal`] and [`Self::belt_folds`] on, the belt's rock
    /// drives its relief: the bed stack intersected with stage 5's surface (`cartalith_terrain::geology::beds`), its
    /// erodibility scaling CB-8's erosion, the folds' vergence by their detachment, forearc sheets only where the trench
    /// carries sediment, the competent member 1.3 times as thick, a schist band round each collision core, and the belt's
    /// zones, `E` and rock lookups read through one warp so no zone edge or contact runs as a ruled line. Read only under
    /// both switches. A hidden key: **`false` here (the JS parity boundary), `true` in `cartalith-godot`'s
    /// `params::defaults` since CB-9** (2026-12-21, moving with [`Self::belt_causal`], Ruling LA (ap)); `false` when a save
    /// lacks it. `DECISIONS.md` §7p.
    pub belt_rock: bool,
    /// **Higher world ceiling** (owner Ruling DB item 3, 2026-10-25, chosen
    /// from the options Ruling DA's summit census put to the owner): with
    /// `orogen_relief` on, H2's smooth top saturates toward
    /// [`cartalith_terrain::orogen::high_ceiling_top`] (twice `peak_m`; 1.3x under Ruling IE's
    /// `WorldParams::peak_earth`) instead of 1, so the
    /// height field may hold values above 1 and a tall cone on high ground
    /// keeps its summit instead of a flat cap at 1 (71077345's "caldera lake
    /// cut by a straight edge"). Inert unless `orogen_relief` is on (that
    /// switch owns the smooth top). Heights at or below the knee (0.9) are
    /// unchanged, and the World Structure sea-level solve reads the field as
    /// the old top would have left it, so sea level is identical by
    /// construction; what moves is the high ground and whatever erosion,
    /// climate and water downstream make of it.
    ///
    /// **`false` here and `true` in the shipped app** (`params::defaults`),
    /// the §7p split: the reference clips at 1. A save without the key
    /// reloads `false`, so a project saved before the ruling regenerates as
    /// it was saved.
    pub high_ceiling: bool,
}

/// `PLATE_BASE_BLUR_K` (source v2.57, `RC_ENGINE_CHANGES.md` §6i): the
/// plate-base blur radius as a fraction of `tect.blur_r`.
///
/// **The highest-leverage single number in the height formula.** `baseField`
/// is piecewise-constant -- each cell is its plate's `base` -- and this one
/// blur is the only thing that turns it into a ramp. A box blur's edge
/// gradient scales as 1/radius, so the radius decides how far the noise term
/// can push the shoreline off the plate polygon: the source measured the pure
/// Voronoi partition reproducing its land mask at IoU 0.813, i.e. the coast was
/// the level set of a blurred plate map. Narrowing K lets the noise carry the
/// coast off the polygon edges: at its seed 77805 on a 40 000 km world,
/// straight coast 49.3% -> 36.9% and box-count dimension 1.032 -> 1.074 as K
/// goes 0.35 -> 0.18, monotone in both directions.
///
/// Why 0.18 and not further (the source's own reasoning): 0.25 moved the app
/// default too little to justify re-baselining every world, and 0.112 lands
/// exactly on the `max(2, ..)` floor at the default `blur_r` of 18, so the dial
/// would stop responding to `blur_r` at and below its own default.
pub const PLATE_BASE_BLUR_K: f64 = 0.18;

/// The plate-base blur fraction before v2.57 -- what the frozen v2.10/v2.11
/// reference and every golden fixture captured from it use. Read only when
/// [`TectonicParams::narrow_plate_base_blur`] is off, which is the parity
/// baseline `WorldParams::defaults` and nothing the shipped app generates.
pub const PLATE_BASE_BLUR_K_V2_10: f64 = 0.35;

/// `plateBaseBlurR()` (source v2.57): `max(2, blurR * K)`. v2.57 changed K
/// alone; the 2-cell floor is the reference's own, unchanged.
pub fn plate_base_blur_r(tect: &TectonicParams) -> f64 {
    let k = if tect.narrow_plate_base_blur { PLATE_BASE_BLUR_K } else { PLATE_BASE_BLUR_K_V2_10 };
    (tect.blur_r * k).max(2.0)
}

/// `state.volc` (reference HTML line 2266). `provinces` selects
/// `stamp_volcanoes_provinces` (JS default, `true`, and this port's default
/// too since 2026-08-15) vs. `stamp_volcanoes_simple` (`false`) — see
/// `generate_terrain`'s own volcanism section.
#[derive(Clone, Debug, PartialEq)]
pub struct VolcanismParams {
    pub count: i32,
    pub age: f64,
    pub provinces: bool,
    /// Drop shear-dominant (`btype::TRANSFORM`) cells from the arc and rift
    /// candidate pools. Transform margins are not a major volcanic
    /// environment — they make earthquakes and fault scarps, not
    /// stratocones — but the reference selects arcs on the *sign of the
    /// blurred normal stress*, which cannot see shear, so a measured 34% of
    /// the arc pool and 32% of the rift pool sit on transform boundaries
    /// (`cartalith-terrain/tests/terrain_it/volcano_transform_boundaries.rs`).
    ///
    /// **`false` here and `true` in `cartalith_godot::params::defaults`**, the
    /// same split `crater.physical_model` uses and for the same reason. Turning
    /// it on moves the height field, and therefore lithology, biomes, carrying
    /// capacity, settlements, roads and sea routes — so it ships at the app
    /// boundary (owner ruling 1, 2026-09-02, `DECISIONS.md` §7l-ii) while this
    /// function stays what ~28 golden suites mean by "the reference's
    /// baseline". With the flag on, the 34.3%/32.3% contamination above is
    /// 0.0% by construction, and both pools stay populated on every one of the
    /// twelve seeds measured.
    pub exclude_transform: bool,

    /// Build volcanoes as **shaped edifices** — a shield, a stratocone or a
    /// scoria cone chosen by the province's own volcanic setting — instead of
    /// the reference's one power-law cone at every scale, and give each one a
    /// summit that has genuinely *collapsed* rather than a crater subtracted
    /// from its peak.
    ///
    /// The reference has no edifice-type distinction at all: `stampOneVolcano`
    /// stamps `H*(1-t)^(1.6-age*0.8)` for a 200 m scoria cone and a 7 000 m
    /// shield alike, and its summit dip (`add -= H*0.5*(1-t/0.16)`) bottoms out
    /// at a single point with no floor and no ring-fault wall. The
    /// arc/rift/hotspot classification that would say *which* edifice to build
    /// already exists one frame up, in `placeProvinceVolcanoes`, and is
    /// discarded there. See `cartalith_terrain::EdificeModel`.
    ///
    /// **`false` here and `true` in `cartalith_godot::params::defaults`.**
    /// Changing an edifice's shape moves the height field, and therefore
    /// lithology, biomes, carrying capacity, settlements, roads and sea routes;
    /// §7l's authorisation was **for craters**, so this needed its own — which
    /// it has, as owner ruling 1 of 2026-09-02 (`DECISIONS.md` §7l-ii). It
    /// ships at the app boundary and this function stays the parity baseline.
    pub edifice_model: bool,

    /// **Fill the closed hollows on edifice flanks in the final height
    /// field** (owner Ruling CO, 2026-10-18; measured as variant (c-late) in
    /// `EDIFICE_AND_STREAKS_2026-10-18.md`), after every stage that can re-cut
    /// them. See `cartalith_terrain::edifice_pits`.
    ///
    /// Why: the morphological edifice's radial gullies shallow faster than a
    /// concave cone falls on the lower flank, which leaves about 600 closed
    /// hollows of a few metres per 800 km world; the lake classifier pooled a
    /// median 41 of them into 1-3-cell lakes on volcanoes. With the fill: 10,
    /// with outlets agreeing within five cells on 99.93 % of land (five app
    /// worlds; before/after in `cartalith-native/docs/STATUS.md`, 2026-10-18).
    ///
    /// Acts only with [`Self::edifice_model`] on (the reference's single cone
    /// has no gullies to leave pits); summits inside
    /// `cartalith_terrain::edifice_pits::SUMMIT_T` of the radius are kept,
    /// because a caldera is a real closed basin. It moves only `field`, and
    /// what is derived from it later (water bodies, the render): flow,
    /// channels and climate are not recomputed, because integrated drainage
    /// already routes over a depression-filled surface. With
    /// `geology_processes` on, the raised metres are not booked as regolith
    /// (no process runs after this step to read it).
    ///
    /// **`false` here and `true` in `cartalith_godot::params::defaults`**, the
    /// same split as the flag above: it moves every app world's height in
    /// those hollows, so it ships at the app boundary as a disclosed
    /// re-baseline (`DECISIONS.md` §7p) and this function stays the parity
    /// baseline. A save without the key reloads `false`, so a project saved
    /// before the ruling regenerates as it was saved.
    pub fill_edifice_pits: bool,
    /// VA-5 of `VOLCANO_APPEARANCE_RESEARCH.md` (owner Ruling CW: "the shape
    /// corrections ... only after measuring final heights", an app-only
    /// divergence): with [`Self::edifice_model`] on, stamp scoria cones at the
    /// cited fresh H/W (their radius from their height) and give every
    /// stratocone but a minority a summit crater instead of the caldera
    /// (`cartalith_terrain::EdificeModel::Morphometric`). No RNG draw moves.
    ///
    /// **`false` here and `true` in `cartalith_godot::params::defaults`**
    /// (owner Ruling CX item 1, 2026-10-24, after VA-5's measured numbers in
    /// `cartalith-native/docs/STATUS.md`): it moves the height field of every
    /// app world's volcanoes, so it ships at the app boundary as a disclosed
    /// re-baseline (`DECISIONS.md` §7p) and this function stays the parity
    /// baseline. A save without the key reloads `false`, so a project saved
    /// before the ruling regenerates as it was saved.
    pub morphometry: bool,
    /// Owner Ruling CX item 4 (2026-10-24): with [`Self::morphometry`] on,
    /// size each scoria cone to the height it keeps in the final field, not
    /// the height it is stamped at, never below a floor in grid cells
    /// (`cartalith_terrain::CINDER_KEPT_SHARE`, `CINDER_MIN_RADIUS_CELLS`),
    /// and read the cone's metres per unit off an estimate of the sea level
    /// the final field will have (a World Structure world re-anchors its sea
    /// after the stamps; the estimate applies the same rule to the
    /// pre-volcano field and trails the final sea by a few hundredths).
    /// Measured on five census worlds: fresh cinder median H/W
    /// 0.061-0.120 → 0.132-0.167 against the cited 0.15-0.21, mean flank
    /// slope 12-22° → 25-30° (cited fresh 30-33°).
    ///
    /// **`false` here and `true` in `cartalith_godot::params::defaults`**:
    /// it moves the height field of every app world's scoria cones, so it
    /// ships at the app boundary as a disclosed re-baseline (`DECISIONS.md`
    /// §7p). A save without the key reloads `false`.
    pub cinder_grid_law: bool,
    /// Owner Ruling CO item 2 (built 2026-12-01): with [`Self::morphometry`]
    /// on, space each edifice's flank gullies in kilometres by kind
    /// (`cartalith_terrain::EdificeModel::Morphometric`'s `gully_by_kind`:
    /// stratocones 1.5 km, shields 6 km, scoria cones 0.3 km), fade them out
    /// where the grid cannot hold that spacing, and cap their depth by the
    /// cone so a gully floor falls to the toe instead of pinching into a
    /// closed hollow. No RNG draw moves. Measured in `STATUS.md` (2026-12-01,
    /// Ruling CO item 2).
    ///
    /// **`false` here and, for now, in `cartalith_godot::params::defaults`
    /// too**: measured, it doubled the closed hollows on one of four census
    /// seeds' edifices, so switching it on (a disclosed re-baseline of every
    /// app world's volcano flanks, `DECISIONS.md` §7p) waits for the owner.
    /// A save without the key reloads `false`.
    pub gully_by_kind: bool,
    /// Owner Ruling IU item 4, option E (2026-12-05): with
    /// [`Self::cinder_grid_law`] on, a scoria cone whose grid floor
    /// (`CINDER_MIN_RADIUS_CELLS` x the cell's km) is over 5 km on the ground
    /// is not stamped into the world
    /// (`cartalith_terrain::cinder_floor_culled`): at 40 075 km across 2048
    /// cells every scoria cone, at 3 000 km and 800 km none, so only
    /// world-extent maps change. The cone keeps its table row (pin,
    /// mark, colour) and every RNG draw; it adds no height and no
    /// `volcanic_field` claim.
    ///
    /// **`false` here and `true` in `cartalith_godot::params::defaults`**: it
    /// moves the height field of world-extent app worlds (a disclosed
    /// re-baseline, `DECISIONS.md` §7p). A save without the key reloads
    /// `false`. Hidden (`params::NOT_OFFERED`).
    pub cinder_floor_cull: bool,
    /// Owner Ruling CX item 6 (2026-10-24): an **active** volcano keeps a
    /// dry crater ("a young volcano that has magma or lava in its crater must
    /// not be filled with a lake"): after every stage that shapes the field,
    /// the pooled cells of each active edifice's summit zone are raised to a
    /// flat floor just under the level the water-body classifier pools them
    /// to (`cartalith_terrain::edifice_pits::dry_active_craters`), so every
    /// path that classifies water leaves them dry by its own rule. Dormant
    /// and extinct craters keep their lakes. Needs the volcano table (the
    /// geology model). Moves only `field` in active summit zones (flow,
    /// channels and climate are computed before it).
    ///
    /// **`false` here and `true` in `cartalith_godot::params::defaults`**: it
    /// moves the height field of every app world's active craters, a
    /// disclosed re-baseline (`DECISIONS.md` §7p). A save without the key
    /// reloads `false`.
    pub dry_active_craters: bool,
    /// Owner Ruling DB item 2 (2026-10-25): a young lava flow that reaches
    /// the sea builds a small **bench** of new land where it enters
    /// (`cartalith_terrain::lava_flows::lava_benches`: at most 1.5 km^2 a
    /// flow, Kilauea 2018's scale, USGS; flows under 1 000 years; water no
    /// deeper than 50 m; 5 m above the sea). The flows are the ones the
    /// renderer draws, traced on the finished field. The last field step, so
    /// like `dry_active_craters` it moves only `field` (flow, channels and
    /// climate are computed before it). Needs the volcano table.
    ///
    /// **`false` here and `true` in `cartalith_godot::params::defaults`**
    /// once its bars passed (`STATUS.md`, Ruling DB item 2): it moves the
    /// land mask at a few coasts, a disclosed re-baseline (`DECISIONS.md`
    /// §7p). A save without the key reloads `false`.
    pub lava_bench: bool,
    /// VA-6 (`VOLCANO_APPEARANCE_RESEARCH.md` §7; the owner's notes under the
    /// VA-6 row of `OUTSTANDING_WORK.md`): an **old** arc stratocone's summit
    /// is a collapse caldera with a resurgent dome on its floor, a young one
    /// keeps VA-5's summit crater (`cartalith_terrain::volcano_kinds::
    /// reprofile_calderas`), replacing VA-5's hash-picked caldera share.
    /// Needs [`Self::morphometry`] and the volcano table. Applied after the
    /// sea level is settled, so the sea level is unchanged by construction.
    ///
    /// **`false` here and `true` in `cartalith_godot::params::defaults`**
    /// since owner Ruling DJ item 1 (2026-10-25) accepted the age rule as a
    /// disclosed re-baseline that moves settlements, outlets and small lakes
    /// near the old stratocones (`DECISIONS.md` §7p; the moves and the
    /// caldera diameters are measured in `STATUS.md`). A save without the key
    /// reloads `false`.
    pub kind_caldera: bool,
    /// VA-6: a lava dome on the upper flank of every active or dormant arc
    /// stratocone (`volcano_kinds::late_kinds`), stamped on the finished
    /// field off river cells; one volcano-table row each (kind `dome`).
    ///
    /// **`false` here and `true` in `cartalith_godot::params::defaults`**:
    /// every bar held on the six census worlds (`STATUS.md`, 2026-10-25), so
    /// it ships at the app boundary as a disclosed re-baseline (`DECISIONS.md`
    /// §7p). A save without the key reloads `false`.
    pub kind_dome: bool,
    /// VA-6: a maar beside every scoria cone whose ground holds water (wet
    /// climate or the coast near), stamped on the finished field; only its
    /// crater must keep clear of rivers, the sea and other summits (owner
    /// Ruling DJ item 2 relaxed the site rule from the whole tuff ring), and
    /// its ring never raises a river or sea cell. One volcano-table row each
    /// (kind `maar`). Its lake stands under the app's lake-area floor
    /// (`cartalith_civ::apply_lake_area_floor`'s maar exemption).
    ///
    /// **`false` here; at the app boundary as `STATUS.md`'s VA-6 entry
    /// records** (Ruling DJ item 2: on if its bars hold). A save without the
    /// key reloads `false`.
    pub kind_maar: bool,
    /// VA-6 (owner Ruling DJ item 3, 2026-10-25): a supervolcano where a
    /// hotspot sits under continental crust with its caldera and ash apron
    /// on land -- zero or one a world, usually none -- stamped as a 20-42 km
    /// elliptical collapse with two resurgent domes and a 150 m ash apron,
    /// and recorded as an old quiet caldera (`volcano_kinds::
    /// record_supervolcano`: the youngest continental hotspot edifice's row,
    /// at least 631 ka, never an active vent).
    ///
    /// **`false` here and `true` in `cartalith_godot::params::defaults`**:
    /// the owner exempted this one rare feature from Ruling CX's bars; its
    /// local effects are measured in `STATUS.md`. A save without the key
    /// reloads `false`.
    pub kind_supervolcano: bool,
    /// VA-6 (owner Ruling DJ item 4, 2026-10-25): a flood-basalt province at
    /// the old end of a continental hotspot track (100 000 km^2, the large
    /// igneous province minimum), **render-only**: one volcano-table row
    /// (`volcano_kinds::flood_basalt_row`) that Satellite relief draws as a
    /// dark basalt plateau with trap steps; it never moves the height field
    /// (the terraced prototype, which failed every bar, is gone).
    ///
    /// **`false` here and `true` in `cartalith_godot::params::defaults`**. A
    /// save without the key reloads `false`.
    pub kind_flood_basalt: bool,
    /// Measurement only (the VA-6 census): place the supervolcano at the
    /// most interior continental ground when no hotspot rule admits one, to
    /// measure what one would change. Never on in the app.
    pub kinds_force_rare: bool,
    /// The "Volcano leftovers" row (2026-12-13; before the refactor under
    /// Ruling KG because it moves output): the supervolcano's ring fault
    /// follows a scalloped, noisy rim (`volcano_kinds::rim_push`: landslide
    /// embayments as at Crater Lake, a chain of arcs as at Toba) instead of
    /// the exact ellipse, so its caldera lake's shore is no longer an
    /// ellipse. Inert without `kind_supervolcano`.
    ///
    /// **`false` here and `true` in `cartalith_godot::params::defaults`**
    /// (`DECISIONS.md` §7p). A save without the key reloads `false`. Hidden
    /// (`params::NOT_OFFERED`).
    pub super_scalloped_rim: bool,
    /// The "Volcano leftovers" row (2026-12-13): a maar's site is chosen by
    /// its setting, not by the first of eight bearings that survives the
    /// refusals: every admissible site on the cone's ring plain is scored by
    /// groundwater (open water -- a river, a lake or the sea -- near the
    /// crater, the cited phreatomagmatic setting) and the wettest kept, and
    /// a cone counts as wet when such water lies within
    /// `volcano_kinds::MAAR_WATER_KM` as well as on the earlier rain or
    /// coast rule (`volcano_kinds::late_kinds`). Inert without `kind_maar`.
    ///
    /// **`false` here and `true` in `cartalith_godot::params::defaults`**
    /// (`DECISIONS.md` §7p). A save without the key reloads `false`. Hidden
    /// (`params::NOT_OFFERED`).
    pub maar_water_sites: bool,
}

/// `state.crater` (reference HTML line 2267).
#[derive(Clone, Debug, PartialEq)]
pub struct CraterParams {
    pub count: i32,
    pub age: f64,
    /// Generate craters from an area density and a size-frequency law instead
    /// of an absolute count.
    ///
    /// **Defaults to `true` in the shipped app, on the owner's ruling of
    /// 2026-09-02 — see `DECISIONS.md` §7l** — but `false` in
    /// `WorldParams::defaults()` (see that function's own comment on
    /// `CraterParams`), the baseline the ~28 golden suites mean by "the
    /// reference's baseline", deliberately kept at the reference's own
    /// behaviour so those goldens need no re-extraction. This diverges from
    /// the reference deliberately in the shipped app: the reference stamps
    /// exactly `count` craters whatever the map represents, so the same
    /// slider is a negligible density on a 40 000 km world and an
    /// unrenderably dense one on a 5 km region; the two differ in area by
    /// 64 000 000x. Setting this `false` restores the reference's own path byte
    /// for byte, and the import/inversion path keeps using it.
    ///
    /// See `cartalith_terrain::crater_lambda`.
    pub physical_model: bool,

    /// **Geological** surface exposure age, in millions of years — how long
    /// this surface has been accumulating impacts.
    ///
    /// Not the civilisation Timeline, which runs in years to millennia and is
    /// six orders of magnitude away; and not [`Self::age`], which is a
    /// morphological 0-1 term for how worn each crater looks. Three different
    /// quantities. See `cartalith_terrain::CRATER_SURFACE_AGE_MYR`.
    pub surface_age_myr: f64,
}

/// `state.planet` (reference HTML lines 2277-2279), minus `radiusRel`
/// (only read by `circulationCells`'s `radius_rel` argument, which
/// `simulate_weather` already accepts a fixed default for via its own
/// `WeatherParams` — not re-exposed here since nothing in this pipeline
/// varies it yet) and the geoid/tides sub-objects (both default `enabled:
/// false`, matching `compute_temperature`'s/`simulate_weather`'s own
/// `None`-geoid reasoning).
#[derive(Clone, Debug, PartialEq)]
pub struct PlanetParams {
    pub g: f64,
    pub rotation_hours: f64,
    pub axial_tilt_deg: f64,
}

/// `state.climate` (reference HTML line 2287) fields this pipeline's
/// temperature/weather/moisture-corrector stages actually read.
#[derive(Clone, Debug, PartialEq)]
pub struct ClimateInputParams {
    pub lat_n: f64,
    pub lat_s: f64,
    pub equator_temp: f64,
    pub pole_temp: f64,
    pub lapse_rate: f64,
    pub albedo_k: f64,
    pub zonal_k: f64,
    pub wind_manual: bool,
    pub wind_dir_deg: f64,
    pub press_k: f64,
    pub ocean_hum: f64,
    pub evap: f64,
    pub ocean: f64,
    pub rain_k: f64,
    pub rain_dep: f64,
    pub bulk_evap: bool,
    pub w_iters: i32,
    /// `cartalith_climate::WeatherParams::terrain_wind_deflection` passed
    /// straight through. Used to default this port to `false` where JS has
    /// no equivalent flag (always on since v1.78); since 2026-08-15 this
    /// defaults `true` here too, matching JS's real, unconditional
    /// behaviour (`golden_parity_deflect_flow.rs`) -- see
    /// [`WorldParams::defaults`]'s own comment. `golden_parity_carve.rs`
    /// still pins both flags off explicitly, by choice, not by the default.
    pub terrain_wind_deflection: bool,
    /// `cartalith_climate::WeatherParams::currents`/`apply_ocean_currents`'s
    /// own gate, passed straight through. Since 2026-08-15 this defaults
    /// `true`, matching JS's own default (`golden_parity_ocean_current.rs`,
    /// `golden_parity_weather.rs`'s `currents_case`) -- see
    /// [`WorldParams::defaults`]'s own comment.
    pub currents: bool,
    pub current_k: f64,
    /// How the rain field and the two moisture boosts are brought from the
    /// coarse weather grid (at most 240 nodes wide) up to the full grid:
    /// `false` = the reference's bilinear `bilC`, `true` = a C2 uniform cubic
    /// B-spline ([`cartalith_climate::CoarseUpsample::CubicBSpline`]).
    ///
    /// **Why.** Bilinear is only C0: its slope jumps on every weather-grid
    /// line, so the up-sampled rain carries a square lattice of creases about
    /// `gw / 240` cells apart. Measured by the terrain-streak spike
    /// (`TERRAIN_STREAK_SPIKE_2026-10-18.md`, `lattice_index`): 2.617
    /// (1.076-3.519) on five app worlds with bilinear, 0.984 (0.956-1.082)
    /// with the B-spline, basin outlets agreeing within 5 cells on 99.996 % of
    /// land. Owner Ruling CM (2026-10-18) ships it: **`true` in the app's
    /// `params::defaults()`, `false` here** in `WorldParams::defaults` and
    /// under every JS-captured golden, which compare against the reference's
    /// bilinear by control flow. Read by every rain computation that takes
    /// `WorldParams` (`generate_terrain`'s priming and post-carve weather,
    /// `refresh_climate`, the heightmap import) and by the Köppen debug view's
    /// two solstice runs. Must never change the `false` arm's arithmetic.
    pub rain_bspline: bool,
}

impl ClimateInputParams {
    /// [`Self::rain_bspline`] as the climate crate's up-sample choice -- the
    /// one place the flag becomes a [`CoarseUpsample`], so every rain
    /// computation that reads it agrees. `false` is `Bilinear`, the
    /// reference's own sampler by control flow.
    pub fn rain_upsample(&self) -> CoarseUpsample {
        if self.rain_bspline { CoarseUpsample::CubicBSpline } else { CoarseUpsample::Bilinear }
    }
}

/// `state.stream` (reference HTML line 2269) fields `carveRiverValleys`'s
/// light stream-power pass reads via `streamParams()`. `cycles` is omitted
/// — only read by `evolveCoupled()`, the manual "Stream evolve" tool, not
/// `carveRiverValleys`.
#[derive(Clone, Debug, PartialEq)]
pub struct StreamParams {
    pub uplift: f64,
    pub k: f64,
    pub iters: i32,
    pub deposit: f64,
    pub climate_k: f64,
}

/// The reference's **manual erosion buttons**, exposed here as
/// generation-time passes instead (`GUI_GAP_REGISTER.md` §19, WW-02/MS-04/
/// MS-05; permitted by `DECISIONS.md` §7d).
///
/// **Every toggle is off and every cycle count is zero by default**, so a
/// default `generate_terrain` is bit-identical to before this struct existed
/// — the same guarantee the reference gives for its own ops (*"A new op
/// (never auto-runs) → generate() bit-identical at defaults"*).
///
/// ## Why parameters and not buttons
///
/// The reference runs none of these inside `generate()`; each is a button
/// over the finished field followed by `computeFlow(true); refreshClimate()`.
/// This port takes the §7d route: the *same* kernels, run at the *end* of
/// generation (after `carve_rivers`, which is where the reference's finished
/// field is), followed by the flow+climate refresh — [`refresh_climate`], which
/// since 2026-09-29 routes flow *after* its weather step rather than before
/// it (its own doc says why).
/// Growing the reference's opt-in buttons on top of these is still open and
/// costs nothing extra, since the run path now exists.
///
/// **One exception since GF-4** (`GEOLOGY_FIRST_SCOPE.md` §3.2 item 2):
/// with `carve_rivers` on, `coastal` runs ahead of the river trace, not
/// here, because run after it the pass sank land the traced rivers already
/// crossed (B8's ocean-on-paths guard, measured in
/// `cartalith-godot/tests/params_it/gf4_glacial_coastal.rs`). With `geology_processes`
/// on, `glacial` runs ahead of the trace too (Ruling CH). The others keep this
/// position.
///
/// ## Order
///
/// Fixed and not user-orderable: `velocity → glacial → coastal →
/// hillslope → evolve → sediment_fill → tidal_flats` (coastal ahead of the
/// trace when `carve_rivers` is on, above). It is the reference's own panel
/// order, which is the only ordering evidence there is — the reference never
/// composes two of these in one op, so there is no reference answer and
/// therefore **no golden fixture for the composed result**. Each *kernel* is
/// golden-parity bit-exact on its own (`cartalith-erosion::passes`); the
/// sequence is this port's choice, disclosed rather than implied.
///
/// Field names follow the reference's `state.velo`/`state.glacial`/
/// `state.coastal`/`state.erosion` keys; the derived knobs each kernel needs
/// beyond these (`dt`, `rain_rate`, `evap`, …) come from the reference's own
/// `veloParams()`/`glacialParams()` mappings, not from new judgement.
#[derive(Clone, Debug, PartialEq)]
pub struct ErosionPassParams {
    /// `velocityErodeKernel` — Mei virtual-pipes hydraulic erosion.
    pub velocity: bool,
    /// `state.velo.iters`, clamped 10..160 by `veloParams()`. Default `60`.
    pub velo_iters: i32,
    /// `state.velo.strength`. Drives `capacity` and `erodeK`. Default `0.5`.
    pub velo_strength: f64,
    /// `state.velo.meander`. Drives `centrifugalK`. Default `0.6`.
    pub velo_meander: f64,

    /// `glacialKernel` — ice abrasion carving U-shaped valleys.
    pub glacial: bool,
    /// `state.glacial.kg`, erodibility. Default `0.15`.
    pub glacial_kg: f64,
    /// `state.glacial.mg`, discharge exponent. Default `0.4`.
    pub glacial_mg: f64,
    /// `state.glacial.snowline`, fraction of the above-sea range. Default `0.65`.
    pub glacial_snowline: f64,
    /// **Snowline in metres** (owner Ruling IQ item 1, 2026-12-01;
    /// `docs/evidence/planet-look-2026-11-30/README.md` C3(b)). Off, the glacial
    /// pass forms ice above [`Self::glacial_snowline`]'s share of the above-sea
    /// range, which rises with `peak_m` (5.4 km at 8.3 km peaks). On, it forms
    /// ice above the real-world equilibrium-line altitude for each row's
    /// latitude, [`cartalith_erosion::ela_m_at_latitude`], in metres, so the
    /// ice line falls toward the poles and no longer follows the peak;
    /// `glacial_snowline` is then not read. The kernel's own `temp < 0` gate
    /// stays. A hidden key: **`false` here**, `true` in `cartalith-godot`'s
    /// `params::defaults`, `false` when a save lacks it. `DECISIONS.md` §7p.
    pub glacial_ela: bool,
    /// `state.glacial.uFactor`, trough-wall share. Default `0.6`.
    pub glacial_u_factor: f64,
    /// `state.glacial.passes`. Default `8`.
    pub glacial_passes: i32,

    /// `coastalProcess` — cliff retreat, estuaries, tidal marsh.
    pub coastal: bool,
    /// `state.coastal.waveStr`. Default `0.5`.
    pub wave_str: f64,
    /// `state.coastal.estuaryDepth`. Default `0.08`.
    pub estuary_depth: f64,
    /// `state.coastal.marshBand`. Default `0.03`.
    pub marsh_band: f64,
    /// `state.coastal.passes`. Default `4`.
    pub coastal_passes: i32,

    /// `hillslopeDiffuseCPU` — `∂z/∂t = D∇²z`.
    pub hillslope: bool,
    /// `state.erosion.diffuseD`. Default `0.15`.
    ///
    /// **Not only an erosion-pass knob.** Since owner ruling 2 of 2026-09-02
    /// (`DECISIONS.md` §7l-ii) this is the world's hillslope diffusivity, and
    /// `cartalith_terrain::crater_degradation_tau` reads it: under
    /// `CraterParams::physical_model` — on at the app boundary — raising it
    /// relaxes craters further at the same surface age, **whether or not
    /// [`Self::hillslope`] is enabled**. So this is the one member of this
    /// struct whose value alone changes generated terrain with every pass off,
    /// and the exception to `erosion_passes_off_leave_generation_bit_identical`
    /// is deliberate. Pinned by
    /// `the_erosion_diffusivity_reaches_craters_only_under_the_physical_model`.
    pub diffuse_d: f64,
    /// `state.erosion.diffusePasses`. Default `6`.
    pub diffuse_passes: i32,

    /// `depositSediment()` — stream-power carve, then route the eroded mass
    /// downstream and redeposit it (mass-conserving), building deltas and
    /// floodplains instead of the broad isostatic rebound.
    pub sediment_fill: bool,
    /// `routeSediment`'s `opts.capacity`. The reference's own default, and
    /// its only caller's, is `6.0`.
    pub sediment_capacity: f64,

    /// `evolveCoupled(cycles)` — coupled climate ↔ terrain evolution, one
    /// stream-power carve + full climate refresh per cycle, so the rain
    /// driving the next cycle's incision reflects the orography it just
    /// helped build. `0` (the default) is off; `state.stream.cycles`.
    pub evolve_cycles: i32,

    /// `applyTidalSedimentation()` — the *Tidal flats* button's kernel:
    /// submerged cells inside the spring tidal range accrete toward sea
    /// level, hardest where the water is shallowest.
    ///
    /// The reference gates its own op on `tideField`, which only exists
    /// while `state.planet.tides.enabled` is on. This port has no separate
    /// enable: **this toggle is it**, and turning it on computes the tide
    /// field (`cartalith_climate::tides::compute_tide_field`) from the
    /// finished surface right before the kernel reads it — which is exactly
    /// what `refreshTides()` does in the reference before the button is
    /// reachable. `PlanetParams` carries no moon roster, so the field is
    /// built with `TideParams::default()`'s single Earth–Moon-equivalent
    /// companion at this world's own `planet.g` — the same substitution
    /// `sample_bridge`'s Tides debug view already documents.
    pub tidal_flats: bool,
    /// `applyTidalSedimentation`'s accretion rate. The reference's own
    /// default, and its only caller's, is `0.45`.
    pub tidal_k: f64,
}

impl ErosionPassParams {
    /// Every pass off, every knob at the reference's own `state` literal
    /// (reference HTML lines 2268-2275). Off means `generate_terrain` is
    /// unchanged, so the knobs are documentation until a toggle is flipped.
    pub fn off() -> Self {
        ErosionPassParams {
            velocity: false,
            velo_iters: 60,
            velo_strength: 0.5,
            velo_meander: 0.6,
            glacial: false,
            glacial_kg: 0.15,
            glacial_mg: 0.4,
            glacial_snowline: 0.65,
            // Ruling IQ item 1; on at the app boundary.
            glacial_ela: false,
            glacial_u_factor: 0.6,
            glacial_passes: 8,
            coastal: false,
            wave_str: 0.5,
            estuary_depth: 0.08,
            marsh_band: 0.03,
            coastal_passes: 4,
            hillslope: false,
            diffuse_d: 0.15,
            diffuse_passes: 6,
            sediment_fill: false,
            sediment_capacity: 6.0,
            evolve_cycles: 0,
            tidal_flats: false,
            tidal_k: 0.45,
        }
    }

    /// Whether any pass would actually run — the guard that keeps a default
    /// generation from paying for the flow+climate refresh these need.
    pub fn any(&self) -> bool {
        self.velocity
            || self.glacial
            || self.coastal
            || self.hillslope
            || self.sediment_fill
            || self.evolve_cycles > 0
            || self.tidal_flats
    }
}

/// `state.world_structure` (reference HTML line 2263) — the five
/// archetype knobs `ARCHETYPES`'s presets (earth/supercontinent/
/// archipelago/volcanic/rift, reference HTML lines 2521-2526) set
/// together. This port takes the five raw values directly rather than
/// modeling named archetypes — a caller wanting "Archipelago" passes
/// `ARCHETYPES.archipelago`'s own numbers. See the module doc comment for
/// `tectonicGraph`/graph-driven orogeny, the other thing `enabled` turns on.
#[derive(Clone, Debug, PartialEq)]
pub struct WorldStructureParams {
    pub enabled: bool,
    pub continentality: f64,
    pub fragmentation: f64,
    pub tectonic_energy: f64,
    pub ocean_depth: f64,
    pub hotspot_density: f64,
}

/// The civilisation layer's own dials.
///
/// **`generate_terrain` reads none of them.** This struct is carried on
/// [`WorldParams`] rather than consumed here, and its one reader is
/// `cartalith-godot`'s `compute_civilisation` — the civ layer is built above
/// this crate (`ARCHITECTURE.md`: `cartalith-civ` is stateless, the
/// orchestration lives in the Godot bridge), so there is no `cartalith-engine`
/// stage to read it. It lives here anyway because `cartalith-godot`'s
/// `params::PARAMS` table is keyed on `WorldParams` field paths, and the
/// alternative — a second parameter table beside it — is exactly the
/// duplication that table exists to prevent. Adding a field here costs
/// generation nothing: no stage branches on it.
///
/// The first four are the reference's four civ-layer module flags
/// (`_civVillages`, `_civMetropolis`, `_civRecoveryPhase`, `_biomeK`,
/// reference HTML lines 6441-6444), each of which the reference's own comment
/// marks a *transient UI preference* that `serializeState` does not write —
/// hence their empty `JS_PATHS` rows. Every default below reproduces the
/// reference's own, so a default civ layer is bit-identical to before this
/// struct existed.
#[derive(Clone, Debug, PartialEq)]
pub struct CivParams {
    /// `_civVillages` (reference 6444), default OFF — the additive
    /// village-seeding pass.
    pub villages: bool,
    /// `_civMetropolis` (reference 6442), default OFF — "OFF by default =>
    /// auto-populate output bit-identical", the reference's own comment.
    pub metropolis: bool,
    /// `_civRecoveryPhase` (reference 6443), `0` Stable / `1` Survival /
    /// `2` Subsistence / `3` Regional / `4` Mature. `0` is a strict no-op.
    pub recovery_phase: i32,
    /// `_biomeK` (reference 6441), default OFF — the biome carrying-capacity
    /// residual. The reference's own comment on that default: "0 = biome
    /// carrying-capacity residual OFF (bit-identical)".
    pub biome_k: bool,
    /// How many factions settlement placement assigns into — the reference's
    /// `CIV_FACTIONS` length (its literal, reference 14568, is 6). No
    /// reference *control*: the reference edits that array through
    /// `_civAddFaction`/`_civRemoveFaction` rather than a count dial.
    pub factions: i32,
    /// `SETTLE_SEED_THRESH` (reference 6415, `const SETTLE_SEED_THRESH=0.42`)
    /// — the suitability a cell must reach to seed a settlement at all. A
    /// reference constant with no control; raising it thins the world out,
    /// lowering it settles marginal land.
    pub seed_thresh: f64,
    /// The divisor in the seed-suppression radius, `max(6, floor(gw / d))` —
    /// reference 25360's `Math.max(6,(GW/22)|0)`, so the default is `22`.
    /// Larger means a smaller radius, so settlements pack closer together.
    /// The `6`-cell floor is not a dial: it is what stops a small grid from
    /// suppressing nothing at all.
    pub seed_suppress_div: f64,
    /// The reference's Auto-populate count inputs (`civNCap`/`civNCity`/
    /// `civNTown`/`civNVil`/`civNHam`, v2.11 lines 1393-1399), switched on as
    /// a set. The reference tells "blank" from `0` per field, but only one
    /// distinction survives into generation: either every field is blank
    /// (automatic placement) or at least one is set and every blank one
    /// counts as `0` (`c.capital||0`). This flag is that distinction, so no
    /// count ever needs a "no value" sentinel. See [`CivParams::want_counts`].
    pub fixed_counts: bool,
    /// `[capital, city, town, village, hamlet]`, read only while
    /// `fixed_counts` is on.
    pub counts: [i32; 5],
    /// The garrison rule's border-exposure scale (Ruling AZ, 2026-09-28,
    /// `LARGE_ITEM_RULINGS.md`; `MILITARY_MANPOWER_SCOPE.md` §5.6) --
    /// `cartalith_civ::garrison::GarrisonInput::exposure_scale`. Folded in
    /// here from a standalone `WorldGen` field once the lock that kept it
    /// off this struct at 382945a lifted; nothing about its shape changed to
    /// make that move, per that field's own closing note.
    ///
    /// **Not read by `generate_terrain`, like every other field on this
    /// struct** -- `cartalith-godot`'s `civ_military_bridge.rs` reads it
    /// fresh every time a garrison is asked for, never cached, so there is
    /// nothing to invalidate and moving this dial re-generates nothing
    /// (`cartalith-godot`'s `params.rs` special-cases
    /// `"civ.garrison_exposure_scale"` in `invalidates()` for exactly that
    /// reason, rather than the wildcard every other `civ.*` row gets).
    ///
    /// Default `1.0`, the rule's old fixed value and
    /// `cartalith_civ::garrison::EXPOSURE_SCALE`'s own value -- duplicated as
    /// a literal rather than imported because `cartalith-engine` sits below
    /// `cartalith-civ` in `ARCHITECTURE.md`'s layering (`cartalith-civ`
    /// depends on `cartalith-engine`, never the reverse), so this crate
    /// cannot name that constant. `cartalith-godot`'s
    /// `garrison_exposure_scale_default_matches_civ_constant` guards the two
    /// from drifting apart.
    pub garrison_exposure_scale: f64,
    /// Owner Ruling EU item 1 (2026-11-12, `LARGE_ITEM_RULINGS.md`): the
    /// generated road network is re-traced so routes that come close on the
    /// way to the same place share one trunk instead of running as parallel
    /// strokes (`cartalith_civ::way_merge::civ_merge_network_paths`, called by
    /// `cartalith-godot`'s `compute_civilisation` after the centrality loop).
    /// The edge pairs, the settlement tiers and the metropolis pick are
    /// unchanged; only each edge's cells, the per-cell usage count and so the
    /// drawn ways move.
    ///
    /// **`false` here, `true` in the shipped app** (`cartalith-godot`'s
    /// `params::defaults`), the `DECISIONS.md` §7p split: the reference has no
    /// such pass, so every golden keeps the reference's network. A save without
    /// the key loads it off (`params::apply_saved_state`), so a Recompute or
    /// Generate roads on an old world rebuilds the roads it had.
    pub merge_ways: bool,
    /// Owner report 2026-11-14 (`LARGE_ITEM_RULINGS.md` Ruling EX, under Ruling
    /// N): *"The river passes below it. It's not on the river. And for the same
    /// matter double check this on the bigger map that it sits correctly."*
    /// Settlement suitability gains a **river frontage** term
    /// (`cartalith_civ::build_river_front`, weight
    /// `cartalith_civ::SUIT_W_FULL_RIVER_FRONT`): a cell whose own town box a real
    /// traced river crosses scores higher, so a river town sits on its river.
    /// **And, since the same day's follow-ups** (*"per town placement is
    /// critical. If it misses it just looks silly"*), a constraint: a town or
    /// village with the map's river in reach but not on it is moved onto the
    /// best-ranked cell on it (`cartalith_civ::civ_settle_on_river`), the
    /// ranking still choosing where on the river (Ruling N). Until then this
    /// doc said "never a gate or a snap"; the owner lifted that restraint.
    ///
    /// **`false` here, `true` in the shipped app** (`cartalith-godot`'s
    /// `params::defaults`), the `DECISIONS.md` §7p split: the reference has no
    /// such term, so every golden keeps the reference's placements. A save
    /// without the key loads it off (`params::apply_saved_state`), so a
    /// regenerate of an old world places its towns where they were.
    pub river_front: bool,
    /// Owner Ruling FF item 5 (2026-11-15, `LARGE_ITEM_RULINGS.md`; Ruling EX's
    /// follow-up (a), and Ruling N's river term): town siting and the road
    /// network read **the map's own river network** (`WorldState::stream_order`
    /// traced along `channels`, the rivers the map draws and the town layouts
    /// read) instead of the civ pass's rebuild
    /// (`cartalith_civ::fresh_river_network_with`), which shares only about two
    /// thirds of its cells with it. In `cartalith-godot`'s `compute_civilisation`
    /// that is Ruling N's suitability river term (`build_river_reach`), the road
    /// network's ford/bridge crossing costs and navigable discount
    /// (`civ_iterative_network`, `way_merge`), and the settlement panel's river
    /// readings. A world without that network (a loaded save) keeps the rebuild.
    ///
    /// **`false` here, `true` in the shipped app** (`params::defaults`), the
    /// `DECISIONS.md` §7p split: the reference rebuilds its network on the final
    /// field (`_riverNet` nulled after `carveRiverValleys`), so every golden keeps
    /// it. A save without the key loads it off, so a regenerate of an old world
    /// sites its towns and roads where they were.
    pub map_rivers: bool,
    /// Owner Ruling FF item 6 (2026-11-15; Ruling EX's follow-up (b)): the
    /// harbour badge (`SettlementPlacement::coastal`, which also makes a town a
    /// port for the sea lanes and the trade and recovery passes) needs **sea in
    /// the town's own box** (`cartalith_civ::urban_adapter::um_box_has_sea`: more
    /// than 2 % of the 1.7 x 1.25 km box's 22 m raster, the test the town layout
    /// draws its coast from), on top of `civ_is_coastal`'s ocean within about
    /// 12.5 km. Without it a river town a cell or two up from the sea was badged
    /// a harbour and drawn without one.
    ///
    /// **`false` here, `true` in the shipped app**, the same §7p split: the
    /// reference badges on the radius alone (`_civIsCoastal`). A save without the
    /// key loads it off.
    pub harbour_box: bool,
    /// Owner Ruling FI items 1 and 3 (2026-11-16, `LARGE_ITEM_RULINGS.md`):
    /// a town placement treats as a port candidate (`civ_is_coastal`'s ocean
    /// within about 12.5 km) whose own town box holds no sea is moved onto the
    /// nearest cell within `cartalith_civ::SHORE_NUDGE_KM` whose box does
    /// (`cartalith_civ::civ_settle_on_shore`, inside
    /// `place_settlements_on_rivers`), so it becomes a harbour that
    /// `harbour_box` keeps; a river-mouth town keeps to its river where it can.
    /// A town the radius test does not badge is never moved. Without it,
    /// `harbour_box` cut ports from 15 to 5 at 384 (`8919dc7c`).
    ///
    /// **`false` here, `true` in the shipped app** (`params::defaults`), the
    /// `DECISIONS.md` §7p split: the reference places towns without it. A save
    /// without the key loads it off.
    pub port_shore: bool,
    /// Owner Ruling FI item 2 (2026-11-16): the road network charges a ford or
    /// bridge **wherever a road crosses a river the map draws** (the order
    /// raster the network is priced on, the map's own with `map_rivers`), not
    /// only where discharge exceeds the river threshold, the reference's gate
    /// (`civ_river_crossing_cost`), which left about half the drawn crossings
    /// free (280 of 531 at 384, 291 of 654 at 2 048, `8919dc7c`). See
    /// `cartalith_civ`'s `civ_map_river_crossing_cost`.
    ///
    /// **`false` here, `true` in the shipped app**, the same §7p split. A save
    /// without the key loads it off.
    pub map_crossings: bool,
    /// Owner Ruling FK item 2 (2026-11-16, `LARGE_ITEM_RULINGS.md`): a town is
    /// a port candidate (`civ_is_coastal`'s badge, which the shore nudge and
    /// `harbour_box` then read) only with the ocean within about 4 km
    /// (`cartalith_civ::PORT_REACH_KM`, `civ_port_radius_cells`) instead of the
    /// reference's `max(6, floor(gw / 60))` cells, about 12.5 km at 384 x 288
    /// (Rulings N and AR), so only towns that can reach the shore are port
    /// candidates. Its own switch rather than `port_shore`'s, which moves towns:
    /// this decides which towns are candidates.
    ///
    /// **`false` here, `true` in the shipped app** (`params::defaults`), the
    /// `DECISIONS.md` §7p split: the reference badges on its own radius. A save
    /// without the key loads it off.
    pub port_reach: bool,
    /// F33 (owner finding 2026-11-21: the planner named a desert the route never crossed). A planner stage
    /// that absorbed a neighbour keeps the neighbour's biome name in the reference; with this on a land stage
    /// is named for the biome that covers most of its km (`cartalith_civ::JpWorld::dominant_stage_biome`). It
    /// changes only what the planner prints and the biome-keyed numbers of merged stages, never the world.
    ///
    /// **`false` here, `true` in the shipped app** (`params::defaults`), the `DECISIONS.md` §7p split. A
    /// save without the key loads it off.
    pub planner_dominant_biome: bool,
    /// **Ruling IM** (owner, 2026-11-29; built at `RIVER_LEG_CURRENT_SCOPE.md`'s defaults
    /// by Ruling IN item 2): new journeys plan their river stages with the current as a
    /// speed from discharge and slope (upstream always costs, a tracking floor) and
    /// their river legs along the drawn river. Read only when a journey is **created**:
    /// the value is copied into the journey (`cartalith_civ::JpPlan::river_current_im`)
    /// and a saved journey keeps its own, so changing this never moves a saved
    /// journey's figures. Changes no world output.
    ///
    /// **`false` here, `true` in the shipped app** (`params::defaults`), the `DECISIONS.md`
    /// §7p split; a save without the key loads it off. Hidden (`params::NOT_OFFERED`).
    pub jp_river_current_im: bool,
    /// **Ruling IP** (owner, 2026-11-30; `HULL_TABLE_SCOPE.md` at its defaults plus the
    /// Raft): new journeys use the rebalanced river hull table (the Longship rowed on a
    /// river, a draft per hull gated on depth, the River Barge towed upstream, the
    /// Flatboat, Dugout and Raft, the party's days in a hull's cost). Read only when a
    /// journey is **created** (copied into `cartalith_civ::JpPlan::hull_table_io`); a
    /// saved journey keeps its own. Changes no world output.
    ///
    /// **`false` here, `true` in the shipped app** (`params::defaults`), the `DECISIONS.md`
    /// §7p split; a save without the key loads it off. Hidden (`params::NOT_OFFERED`).
    pub jp_hull_table_io: bool,
    /// **Ruling IP follow-up** (2026-12-07, the hull census over party size and cargo): on a
    /// river stage of a hull the rebalanced table models, the party's own people count against
    /// the hold (`cartalith_civ::JP_PERSON_KG` each), so a 600 kg Dugout is no longer
    /// recommended for a 150-person party. Read only when a journey is **created** (copied into
    /// `cartalith_civ::JpPlan::hull_pax_io`); a saved journey keeps its own. Changes no world output.
    ///
    /// **`false` here, `true` in the shipped app** (`params::defaults`), the `DECISIONS.md`
    /// §7p split; a save without the key loads it off. Hidden (`params::NOT_OFFERED`).
    pub jp_hull_pax_io: bool,
    /// **Ruling KI** (owner 2026-12-13, "Better reading"): a journey's river current reads its
    /// slope on the valley beside a carve-levelled bed rather than the floor slope. Read only when
    /// a journey is **created** (copied into `cartalith_civ::JpPlan::river_reading_ki`); a saved
    /// journey keeps its own. Changes no world output.
    ///
    /// **`false` here, `true` in the shipped app** (`params::defaults`), the `DECISIONS.md`
    /// §7p split; a save without the key loads it off. Hidden (`params::NOT_OFFERED`).
    pub jp_river_reading_ki: bool,
    /// Owner findings F16 and F39 (2026-11-21): sea lanes call at the ports they
    /// sail past, stop running side by side, and merge into
    /// shared trunks (`cartalith_civ::sea_lanes`), the treatment
    /// [`merge_ways`](Self::merge_ways) gave the land ways.
    ///
    /// **`false` here, `true` in the shipped app** (`params::defaults`), the
    /// `DECISIONS.md` section 7p split: the reference draws every pair's own
    /// least-time path. A save without the key loads it off.
    pub sea_lanes: bool,
    /// Owner Ruling JZ (2026-12-12): a town on a navigable river whose mouth lies within
    /// `cartalith_civ::river_port::RIVER_PORT_MOUTH_KM` along the river joins the sea routes as a
    /// port standing at the mouth (`cartalith_civ::river_port`), so its lane starts where the
    /// map's river meets the sea. Needs the map's channel network; a world without one (a loaded
    /// save) gains no river port.
    ///
    /// **`false` here, `true` in the shipped app**, the same section 7p split: the reference's
    /// ports are the coastal towns only. A save without the key loads it off. Hidden
    /// (`params::NOT_OFFERED`).
    pub river_ports: bool,
    /// Owner finding F36 (2026-11-21): settlement suitability gains a **river
    /// confluence** term (`cartalith_civ::build_river_confluence`) and a
    /// stronger coast term (`SUIT_W_SITE_COAST`), both inside the existing
    /// ranking (Ruling N: a term, never a bypass).
    ///
    /// **`false` here, `true` in the shipped app**, the same section 7p split.
    /// A save without the key loads it off.
    pub site_map_terms: bool,
    /// Owner finding F27 / Ruling GL (2026-11-22): a hamlet is **founded where roads converge**
    /// (`cartalith_civ::junction`), at generation (after the roads and the village pass) and in
    /// each recovery step of the timeline. The chance is higher near a river and midway between
    /// larger settlements. New worlds only; never on the SG-02 keep path.
    ///
    /// **`false` here, `true` in the shipped app**, the same section 7p split. A save without the
    /// key loads it off.
    pub junction_settlements: bool,
    /// Owner Ruling HG (2026-11-22, `LARGE_ITEM_RULINGS.md`): **a settlement's marker stands on the
    /// river bank, not in the river.** Read by the shell's marker drawing through
    /// `cartalith_godot::bank_site` (`WorldGen::settlement_bank_offsets`): a marker whose cell centre
    /// lies inside a drawn river stroke is drawn at the nearest dry point just outside the stroke's
    /// edge. Every settlement keeps its cell, and nothing in the engine reads this field. It is a
    /// world parameter so the choice is saved with the world.
    ///
    /// **Since Ruling HM (owner, 2026-11-23) it also moves town layouts**, which the host generates
    /// on demand (no pipeline stage, no golden): with it on a river town is laid round the drawn
    /// river's edge, its river is as wide as the map draws it, every other drawn river in its box
    /// is water to it and its roads keep to its bank (`cartalith_godot::bank_site::town_origin`,
    /// `cartalith_civ::urban_adapter::BankOrigin`). Off, every layout is as before the ruling.
    /// Ruling HN made the town's lake and sea edges the map's, and Ruling HQ (2026-11-23) gives a
    /// both-banks town more far bank, a ferry where a crossing is wider than 400 m over the water,
    /// and walls routed round the water (`cartalith_urban::GenOpts::bank_sites`).
    ///
    /// **`false` here, `true` in the shipped app**, the same section 7p split. A save without the
    /// key loads it off.
    pub bank_sites: bool,
    /// Owner Ruling FO item 1 (2026-11-16, `LARGE_ITEM_RULINGS.md`): every settlement a generation places
    /// is given a **founding year**, stored beside its place-editor extras (`PlaceExtras::founded`, saved
    /// as `extras.founded`, `SAVEFILE_COMPAT.md` 9.1). The year is `-um_infer_age(population)`: the
    /// engine's one existing settlement-age model (the town generator's `settlement_age`), measured back
    /// from the civilisation timeline's year 0, so a place's founding year and its drawn age agree. It
    /// reads no random number, so every settlement, road and golden is unchanged by the switch; a place
    /// dropped by hand later is founded in the year the timeline cursor shows. `None` (absent) is
    /// "unknown", never a plausible year.
    ///
    /// **`false` here, `true` in the shipped app** (`params::defaults`), the `DECISIONS.md` section 7p
    /// split: the reference has no founding year. A save without the key loads it off, so an old world
    /// stays "unknown" and is not stamped on load.
    pub founding_year: bool,
    /// Owner request 2026-11-13 (New World: "set the base tech level for the whole world also, next to the phase the
    /// world is in"): the **base agricultural technology** every faction's roster row starts with, an index into
    /// `cartalith_civ::roster::AG_TECH_LEVELS` (`0` subsistence, `1` traditional agrarian, `2` advanced agrarian, `3`
    /// improved agrarian, `4` early industrial, `5` industrial). It is read once, where a generation seeds the faction
    /// roster (`cartalith-godot`'s `compute_civilisation`, `FactionRoster::seeded_with_tech`), so it sets `ag_tech` for
    /// factions 1..=`factions`; a faction's own pick in CIVIL stays its own, and a roster already built is not rewritten
    /// by moving this (the roster survives `civ_populate`, by design). `ag_tech` in turn feeds
    /// `farmers_per_urbanite`, which the military manpower model (levy reach, standing-army upkeep) and the trade
    /// bridge read.
    ///
    /// Default `1`, **the reference's own default for every faction** (`_civFactionAgTech` is `traditionalAgrarian`),
    /// at both boundaries: a world made without touching it is bit-identical to one made before this field existed, so
    /// no golden moves and `DECISIONS.md` §7p needs no split here. Clamped to `0..=5` by the parameter row; a value
    /// outside that range reaching this field is read as the reference default rather than panicking
    /// (`FactionRoster::seeded_with_tech`).
    pub base_ag_tech: i32,
    /// Ruling GK (owner, 2026-11-22): **an unclaimed settlement keeps its own
    /// garrison** (`cartalith_civ::garrison::loose_garrison`) also in a world
    /// that has factions. Ruling GI already gives one to every settlement of a
    /// world with no faction; this extends it to the unclaimed places of a world
    /// with factions, which changes their garrison readout (and a siege's
    /// garrison) from none to a figure.
    ///
    /// **`false` here, `true` in the shipped app** (`cartalith-godot`'s
    /// `params::defaults`), the `DECISIONS.md` §7p split: off is the MM-6 rule
    /// every earlier world was read with. A save without the key loads it off
    /// (`params::LOADS_WHEN_ABSENT`). Read fresh by `civ_military_bridge.rs` at
    /// every garrison read, never by `compute_civilisation`.
    pub loose_garrisons: bool,
    /// Owner Ruling GO (2026-11-22): **borders follow terrain**, as a strength
    /// in `0..=1` (`cartalith_civ::border_terrain`). Above 0 the territory sweep
    /// runs over a friction field (relief, ridges and canyons dear, rivers cheap
    /// along and dear across, passes discounted, forest/marsh/desert as
    /// multipliers) instead of the road cost, its seams are snapped onto nearby
    /// ridges, canyons and major rivers, and the shell draws a thin border line.
    /// The road cost itself is untouched at every strength. Owner Ruling HR
    /// (2026-11-23): above `0.0` the provinces follow the same logic inside
    /// each faction (`cartalith_civ::border_terrain::provinces_terrain`), with
    /// a lighter drawn line; at `0.0` they are the nearest-seat split.
    ///
    /// **`0.0` here, `0.6` in the shipped app** (`params::defaults`, the owner's
    /// accepted research Q7 default), the `DECISIONS.md` §7p split: `0.0` is the
    /// weighted cost-distance Voronoi of §7b exactly, by control flow. A save
    /// without the key loads `0.0`.
    pub border_friction: f64,
    /// Finding F26 under owner Ruling GL (2026-11-22): **city-states and
    /// their spheres of influence** (`cartalith_civ::city_states`). A sizeable
    /// unclaimed settlement is a city-state; its sphere covers unclaimed land
    /// over the territory cost, and loose settlements inside it are aligned to
    /// it (shown, never made a faction: the user promotes a sphere).
    ///
    /// **`false` here, `true` in the shipped app** (`params::defaults`), the
    /// `DECISIONS.md` §7p split. Read live by the shell's sphere view
    /// (`cartalith-godot`'s `city_state_bridge`), never by
    /// `compute_civilisation`, so no generated output moves either way. A save
    /// without the key loads it off (`params::LOADS_WHEN_ABSENT`).
    pub city_states: bool,
}

impl CivParams {
    /// The reference's `wantCounts`: `Some` only when fixed counts are on
    /// AND they ask for at least one settlement. The reference refuses an
    /// all-zero request with an alert and places nothing; a generation pass
    /// here has nobody to alert, so an all-zero request falls back to
    /// automatic placement instead -- the shell says so beside the fields.
    pub fn want_counts(&self) -> Option<[usize; 5]> {
        let w = self.counts.map(|n| n.max(0) as usize);
        (self.fixed_counts && w.iter().sum::<usize>() >= 1).then_some(w)
    }
}

/// Everything `generate_terrain` needs from `state` — one struct per
/// `state` sub-object (`tect`/`volc`/`crater`/`planet`/`climate`/`stream`/
/// `world_structure`), plus the handful of top-level fields (`world`/
/// `seaLevel`/`peakM`/`mapWidthKm`/`carveRivers`) every stage reads
/// directly. `river_density` is `state.viz.riverDensity` — grouped at the
/// top level since `viz` is otherwise a render-only settings bag this
/// crate has no other reason to model.
#[derive(Clone, Debug, PartialEq)]
pub struct WorldParams {
    pub gw: usize,
    pub gh: usize,
    pub world: bool,
    pub sea_level: f64,
    pub peak_m: f64,
    /// **Ruling GL / F29: peak altitude from tectonics** (owner, 2026-11-22). On, the app
    /// boundary replaces `peak_m` with [`derived_peak_m`] before generating
    /// ([`resolve_peak`]) and `peak_m` is only the value that call wrote; off, `peak_m`
    /// is the user's override (the 4 000 m default was a cap that ignored the plates).
    /// `generate_terrain` itself never reads this: it takes `peak_m` as given, so every
    /// direct caller (tests, goldens, tools) is unchanged. **`false` here** (the
    /// goldens' baseline), `true` in `cartalith-godot`'s `params::defaults`, and
    /// `false` when a save lacks the key (`LOADS_WHEN_ABSENT`). `DECISIONS.md` §7p.
    pub peak_auto: bool,
    /// **Ruling IE: Earth-summit peaks with the cones capped** (owner, 2026-11-29). On,
    /// [`derived_peak_m`] uses the Earth-summit fit ([`EARTH_PEAK_SCALE_CM`],
    /// [`EARTH_PEAK_SIZE_KM`]; about 5.4 / 6.2 / 7.3 / 7.8 km at 800 / 1 200 / 2 400 km and the
    /// planet) instead of Ruling IC item 8's, and Ruling DB's higher ceiling saturates toward
    /// `1 + `[`cartalith_terrain::orogen::EARTH_CONE_HEADROOM`] times the land range (a cone
    /// tops out near 1.3x `peak_m`) instead of twice it. Inert for a typed peak's law (the cap
    /// still applies) and for the cap without `tect.high_ceiling`. A hidden key
    /// (`params::NOT_OFFERED`): **`false` here** (the goldens' baseline), `true` in
    /// `cartalith-godot`'s `params::defaults`, `false` when a save lacks the key. Must never move
    /// a world generated with it off. `DECISIONS.md` §7p.
    pub peak_earth: bool,
    /// **Ruling IH: land heights toward Earth's hypsometric curve** (owner, 2026-11-29;
    /// `HEIGHT_DISTRIBUTION_SCOPE.md` method H1). On, once the sea level is settled and before
    /// erosion, land is remapped by one monotone curve
    /// ([`cartalith_terrain::hypsometry::remap_land_heights`]) fitted so the land median lands on
    /// Earth's 420.5 m, with the coast and the highest point fixed and the orogen belt
    /// (`tect.orogen_relief`'s belt weight) protected by a blend, so high plateaus inside ranges stay
    /// high. No climate term: plateaus follow the climate simulation at their real height (Ruling
    /// IH). A hidden key (`params::NOT_OFFERED`): **`false` here** (the goldens' baseline), `true` in
    /// `cartalith-godot`'s `params::defaults`, `false` when a save lacks the key. Must never move a
    /// world generated with it off. `DECISIONS.md` §7p.
    pub hypsometry_earth: bool,
    /// **Ruling II: the hypsometry remap's two follow-ups** (owner, 2026-11-29). Read only with
    /// [`Self::hypsometry_earth`] on. (1) Closed basins keep their depth: the remap finds the
    /// field's closed basins and lowers each one's sill with the land while keeping its depth below it
    /// (`cartalith_terrain::hypsometry::remap_land_heights`' `basins`), because the curve otherwise
    /// flattened lowland basins under the lake classifier's depth and about half the lake area went.
    /// (2) The skirt where a protected orogen belt meets the lowered plain is softened: the belt's
    /// protection is spread outward over `hypsometry::SKIRT_KM`
    /// (`cartalith_terrain::hypsometry::soften_belt_skirt`), never lowered, so belt plateaus keep
    /// their height. A hidden key (`params::NOT_OFFERED`): **`false` here**, `true` in
    /// `cartalith-godot`'s `params::defaults`, `false` when a save lacks the key. Must never move a
    /// world generated with it off, or with `hypsometry_earth` off. `DECISIONS.md` §7p.
    pub hypsometry_ii: bool,
    /// **Ruling IJ: the climate's sea-level base re-anchored to the remapped land** (owner,
    /// 2026-11-29). Read only with [`Self::hypsometry_earth`] on. The remap moves the lowland from
    /// the substrate's height (a fixed share of `peak_m`) down to Earth's, and under the unchanged
    /// absolute-metre lapse that warmed it 10-16 C (boreal and shrub plains turned savanna). On,
    /// the sea-level temperatures the climate model starts from (`climate.equator_temp`,
    /// `climate.pole_temp`) are lowered by [`climate_base_shift_c`], the lapse times the height the
    /// remap took off the lowland, so the lowland keeps the warmth it had while height still cools
    /// at the same lapse (high ground colder than before). Every climate output -- temperature,
    /// snow, glacier, rain, biome, currents -- is still the simulation's, everywhere; there is no
    /// per-cell or per-biome term (owner: *"climate should follow the models"*). A hidden key
    /// (`params::NOT_OFFERED`): **`false` here**, `true` in `cartalith-godot`'s
    /// `params::defaults`, `false` when a save lacks the key. Must never move a world generated
    /// with it off, or with `hypsometry_earth` off. `DECISIONS.md` §7p.
    pub hypsometry_climate: bool,
    /// **Ruling IL: a gentler lowland remap** (owner, 2026-11-29). Read only with
    /// [`Self::hypsometry_earth`] on. Ruling IH's curve took the lowland from 0.7-4 km to under 1 km,
    /// so under the unchanged lapse the lowland warmed 9-13 C (Ruling II's world), and Ruling IJ's
    /// uniform base shift that undid it also made the protected belts 99-100 % frozen, the sea
    /// 9-15 C colder, and took away the warm desert and savanna. On, every unprotected land cell keeps
    /// [`cartalith_terrain::hypsometry::IL_KEEP_SHARE`] of its own height above the sea on top of the
    /// curve's (`remap_land_heights`' `keep`), so the lowland keeps a quarter of its old height and
    /// spread and its climate comes out of the unchanged model at that height; the app turns Ruling
    /// IJ's base shift off with it (`cartalith-godot`'s `params::defaults`). A hidden key
    /// (`params::NOT_OFFERED`): **`false` here**, `true` in `cartalith-godot`'s `params::defaults`,
    /// `false` when a save lacks the key. Must never move a world generated with it off, or with
    /// `hypsometry_earth` off. `DECISIONS.md` §7p.
    pub hypsometry_il: bool,
    /// **Ruling KI: Ruling IL's lift bounded in metres** (owner, 2026-12-13, "Fix before refactor"). Read
    /// only with [`Self::hypsometry_earth`] and [`Self::hypsometry_il`] on. Ruling IL's keep share lifts each
    /// unprotected cell by a quarter of the height the curve took off it, so the lift grows with the cell's
    /// substrate height and with the peak: foothills and the belt's skirt rose 0.3-1 km, by the lapse alone
    /// into frozen ground, and all frozen land at 800-2 400 km stood 18-33 % above Ruling II's world (seed
    /// means, 4-72 % per world) against the owner's guide of about 15 %. On, each cell's lift passes
    /// through a smooth knee that keeps a lowland lift almost whole and holds the largest near
    /// [`cartalith_terrain::hypsometry::KI_LIFT_CAP_M`] (`remap_land_heights`' `lift_cap_m`,
    /// [`cartalith_terrain::hypsometry::ki_lift_knee`]). The climate is the unchanged model at those heights
    /// (Ruling IN item 1). A hidden key (`params::NOT_OFFERED`): **`false` here**, `true` in
    /// `cartalith-godot`'s `params::defaults`, `false` when a save lacks the key. Must never move a world
    /// generated with it off, or with `hypsometry_earth` or `hypsometry_il` off. `DECISIONS.md` §7p.
    pub hypsometry_ki: bool,
    /// **Ruling KQ (d): a world its belts mostly protect keeps its lakes** (owner, 2026-12-15). Read only with
    /// [`Self::hypsometry_earth`] on, and acts only where belts are drawn in km ([`TectonicParams::belt_zones`], Ruling
    /// KF's gate open) and protect so much land that no curve puts the whole land's median on Earth's. There the fit ran
    /// to `hypsometry::GAMMA_MAX`, flattened the unprotected land and lost the lakes (seed 51203, Earth-like, 2 400 km:
    /// 1 lake cell of 1 177). On, such a world is fitted over the land the curve can move (`remap_land_heights`'
    /// `refit_free`). Classic worlds, shut gates, reachable medians and the causal belts' own levelling
    /// (`tect.belt_causal`, no protection) are bit-identical either way. A hidden key (`params::NOT_OFFERED`):
    /// **`false` here**, `true` in `cartalith-godot`'s `params::defaults`, `false` when a save lacks the key. Must never
    /// move a world generated with it off. `DECISIONS.md` §7p.
    pub hypsometry_kq: bool,
    pub map_width_km: f64,
    pub carve_rivers: bool,
    pub river_density: f64,
    /// Integrated drainage (`RC_ENGINE_CHANGES.md` §6g/§6k; the source's
    /// `state.hydro.integrate`): route every flow accumulation and the
    /// channel network's receiver tree over
    /// [`cartalith_hydrology::build_routing_surface`] — the depression-filled,
    /// ε-tilted surface — instead of the raw field, so a local pit no longer
    /// terminates the water that reaches it. The heightmap itself keeps its
    /// pits; only routing sees them filled.
    ///
    /// **`false` here and `true` in the shipped app** (`cartalith-godot`'s
    /// `params::defaults`), the same split as `crater.physical_model`: this
    /// function is the goldens' parity baseline and the v2.10/v2.11 reference
    /// they were captured from has no fill. The source itself shipped the fill
    /// off (v2.41) and then on (v2.59) while its loader kept defaulting a save
    /// without the key to off. This port followed that until Ruling BW item 4
    /// (owner, 2026-10-10): `params::apply_saved_state` now loads a save whose
    /// key is ABSENT with it on, accepting that its rivers change; a save that
    /// carries the key (even an explicit false) is honoured.
    ///
    /// It also switches the channel network off the reference's slope ease
    /// away from `river_density == 1` (owner, 2026-10-05: steep ramps drew a
    /// comb of parallel rivers); see `cartalith_hydrology::build_channels_routed`'s
    /// `integrated` section. At density 1 that changes nothing.
    pub integrate_drainage: bool,
    /// **Rough routing** (owner Ruling ER, 2026-11-11;
    /// `DELTA_GEOMETRY_RESEARCH.md` section 13): every flow routing of the
    /// generation picks each cell's receiver with a seeded sub-grid roughness
    /// ([`cartalith_hydrology::Roughness`]) among its strictly lower
    /// neighbours, and the channel network follows that accumulation tree,
    /// so a river crossing a planar slope wanders instead of running as a
    /// ruler line on a grid axis (section 11 measured 32-58 % of every
    /// network's length in such runs).
    ///
    /// **`false` here and `true` in the shipped app** (`DECISIONS.md` §7p):
    /// the reference and every golden route plain D8. It acts only with
    /// [`Self::integrate_drainage`] on (the routing surface's fill is what
    /// guarantees every land cell a strictly lower neighbour). The world's
    /// rivers move -- Ruling ER overrides Ruling EN item 5 for new worlds;
    /// a saved world keeps its rivers ([`WorldState::routing_roughness`]).
    pub rough_routing: bool,
    /// **F28 (owner, 2026-11-21): plates, drift and volcano count stay editable
    /// after a World-Structure archetype set them.** `false` here (every golden
    /// and every saved world): [`world_structure_derived`] replaces
    /// `tect.plates`/`tect.vel`/`volc.count` with the archetype's values on every
    /// generate, so those three dials are dead while World Structure is on.
    /// `true` in the shipped app (`DECISIONS.md` §7p): the reference calls
    /// `deriveFromWorldStructure` only from the World-Structure UI handlers
    /// (v2.71 line 3244; "never inside generate()", invariant 5), so the sliders
    /// keep whatever the user sets next. With it on the derivation is
    /// [`apply_world_structure_derivation`], called where the dials change.
    pub ws_tect_editable: bool,
    /// **Basin routing** (owner Ruling EV, 2026-11-13, after *"Still see some
    /// heavy combing"*; `DELTA_GEOMETRY_RESEARCH.md` section 14): the routing
    /// surface tilts each filled depression by
    /// [`cartalith_hydrology::FillTilt::Floor`] -- water inside the basin runs
    /// down its real slopes to its floor and leaves by one path to the spill
    /// -- instead of [`cartalith_hydrology::FillTilt::Breadth`], whose
    /// chessboard tilt crossed every filled basin in parallel grid-axis runs
    /// hung from 45-degree diagonals (measured on the full pipeline with rough
    /// routing on, on the four worlds of `DELTA_GEOMETRY_RESEARCH.md` 14.5: 26
    /// to 34 % of the traced network on filled ground was straight, against 8
    /// to 18 % elsewhere; 7 to 14 % with this on).
    ///
    /// **`false` here and `true` in the shipped app** (`DECISIONS.md` §7p):
    /// every golden and every world before the change fills breadth-first. It
    /// acts only with [`Self::integrate_drainage`] on (without it nothing is
    /// filled). The world's rivers move where they cross filled ground; a
    /// saved world keeps its rivers ([`WorldState::basin_routing`]).
    pub basin_routing: bool,
    /// **Town walls hug the built-up area** -- owner Ruling EW item 1
    /// (2026-11-13, `LARGE_ITEM_RULINGS.md`: *"walls were expensive so a lot of
    /// free space between the wall and the first city on the inside is
    /// unrealistic"*). On, a generated town layout refits its wall to the
    /// platted lots (`cartalith_urban::wallhug`, reached through
    /// `cartalith_civ::urban_adapter::PlaceOverrides::wall_hug`) instead of
    /// the reference's growth-reserve circuit. Since Ruling FE item 1
    /// (2026-11-15: *"Wall: taut"*) the refitted circuit is straight curtain
    /// runs between towers, not a traced outline (`wallhug::tauten`); a world
    /// saved with the switch on between 2026-11-13 and that change redraws its
    /// walls taut, as Ruling FE asked of the switch.
    ///
    /// **`false` here and `true` in the shipped app** (`DECISIONS.md` §7p):
    /// the reference has no such step, so every JS-captured urban golden keeps
    /// its circuit. Read fresh each time a layout is asked for (a town is laid
    /// out on demand from the world, never stored), so it moves no terrain,
    /// water or civ value and needs no regeneration. A save without the key
    /// loads it off (`params::LOADS_WHEN_ABSENT`), so a reopened world draws the
    /// walls it was saved with.
    pub urban_wall_hug: bool,
    /// **River towns are the towns on the map's rivers** -- Ruling EX's
    /// follow-up (c) (2026-11-15; owner, 2026-11-14: *"per town placement is
    /// critical. If it misses it just looks silly"*). On, the siting proxy
    /// `cartalith_civ::urban_adapter::um_site_kind_from_terrain` counts the
    /// map's river cells (`stream_order`, the network the map draws, the river
    /// constraint moves towns onto and a town's drawn river is bound to)
    /// instead of the reference's flow cells when it calls a town a river
    /// town (`UrbanWorld::river_kind_from_map`). It decides a town's laid-out
    /// kind before the box check, a trade site's navigability
    /// (`cartalith_civ::trade::place_navigability`, also read by the military
    /// water access and the knowledge base) and the site profile's kind.
    ///
    /// **`false` here and `true` in the shipped app** (`DECISIONS.md` §7p):
    /// the reference reads flow, and `golden_parity_urban_adapter`'s
    /// `site_kind_matches_reference` pins it. Read fresh each time a layout or
    /// a trade answer is asked for (never stored), so it moves no generated
    /// field and needs no regeneration. A save without the key loads it off
    /// (`params::LOADS_WHEN_ABSENT`), so a reopened world answers as it did.
    pub urban_river_kind_map: bool,
    /// **A river town builds to its riverbank** -- 2026-11-15, under Ruling EX's
    /// follow-ups (owner, 2026-11-14: *"per town placement is critical. If it
    /// misses it just looks silly"*). On, `cartalith_urban::generate` measures
    /// a real-water river site's river from its own channel
    /// (`cartalith_urban::Site::use_riverbank`) instead of from the 22 m band
    /// stamped into the water mask, resamples its centreline
    /// (`cartalith_urban::riverbank::fine_river_path`) and lays an embankment
    /// along each bank the town reaches (`riverbank::build_embankment`), so the
    /// riverside streets, lots and buildings stand at the bank rather than a
    /// band back from it, and the town draws its river as the channel. The
    /// same switch carries Rulings FB and EZ item 1 (owner, 2026-11-15): the
    /// riverside alternates embankment quays with houses on the water
    /// (`riverbank::BANK_CLASS`), a riverside lot is judged on its slope alone
    /// (`districts::lot_suitability`), a town of
    /// `riverbank::BOTH_BANKS_MIN_POP` and up that houses under its target
    /// is laid out again with a bridge (`riverbank::lay_town_bridge`) and a
    /// far bank grown after its own, from the shortfall
    /// (`growth::grow_far_bank`, `riverbank::second_pass`), its wall is
    /// refitted to the built area's outline and spans the river only when
    /// both banks are built (`wallhug::outline`, `wallhug::one_bank_by_lots`)
    /// with its market square beside the market and inside it
    /// (`plaza::riverbank_square`), and a village housing over
    /// `riverbank::RIVER_HOUSING_CAP` of its target is grown again from a
    /// smaller street budget (`riverbank::fit_village`), emptying lots
    /// (`riverbank::trim_overbuilt`) only for what that leaves over. **The reference's distance raster already measures from the
    /// bank** (`_umWaterCtx` stamps the river band into the mask before the
    /// distance transform), and its margins (`riverW/2+1`, `riverW/2+30`, ...)
    /// were written for the synthetic site, whose distance is to the
    /// centreline: on the real-water path the half-width is counted twice.
    ///
    /// **`false` here and `true` in the shipped app** (`DECISIONS.md` §7p): the
    /// urban goldens pin the reference's layouts. Read fresh each time a layout
    /// is asked for (never stored), so it moves no generated field and needs no
    /// regeneration. A save without the key loads it off
    /// (`params::LOADS_WHEN_ABSENT`), so a reopened world draws the towns it was
    /// saved with.
    pub urban_riverbank: bool,
    /// **Street villages** (owner Ruling FE item 2, 2026-11-15: *"Villages:
    /// rows along the road"*; `TOWN_GENERATOR_JUDGEMENT.md` change 2): a
    /// settlement under the chartered-town line is laid out as houses lining
    /// its roads with the green at the market point, not as a small town's
    /// blocks grown from the reference's 1 600 m street floor
    /// (`cartalith_urban::village`). Every village, river or not, so it is its
    /// own switch rather than `urban_riverbank`'s.
    ///
    /// **`false` here and `true` in the shipped app** (`DECISIONS.md` §7p): the
    /// urban goldens pin the reference's layouts. Read fresh each time a layout
    /// is asked for (never stored), so it moves no generated field and needs no
    /// regeneration. A save without the key loads it off
    /// (`params::LOADS_WHEN_ABSENT`), so a reopened world draws the villages it
    /// was saved with.
    pub urban_street_village: bool,
    /// **The market square sized with the town** (`TOWN_GENERATOR_JUDGEMENT.md`
    /// change 6, 2026-11-15): on the organic plan a town's market square, or
    /// a village's green, is sized from its population
    /// (`cartalith_urban::plaza::square_scale`: a labelled share of the
    /// research's settled-area law) instead of the reference's one size of
    /// about 0.2 ha from a hamlet to a city, and placed nearest the market point
    /// where it fits. Every town, river or not, so it is its own switch rather
    /// than `urban_riverbank`'s.
    ///
    /// **`false` here and `true` in the shipped app** (`DECISIONS.md` §7p): the
    /// urban goldens pin the reference's square. Read fresh each time a layout
    /// is asked for (never stored), so it moves no generated field and needs no
    /// regeneration. A save without the key loads it off
    /// (`params::LOADS_WHEN_ABSENT`), so a reopened world draws the squares it
    /// was saved with.
    pub urban_market_scale: bool,
    /// **Harbour towns lay out to their water** (owner Ruling FK item 1,
    /// 2026-11-16: *"the town layout grows toward its sea (quay, harbour
    /// district) and a river-mouth town's river runs through the town to the
    /// sea, so no harbour stands inland of its own water"*). For a town whose
    /// own box holds sea (`cartalith_civ::urban_adapter::um_box_has_sea`'s
    /// test): its market, which the reference pins at the box centre, moves
    /// toward the nearest open water to the reference's own market-to-harbour
    /// distance (`cartalith_urban::generate::harbour_front_market`), the real
    /// roads stay where the map draws them, and the layout reports where the
    /// map pin falls (`cartalith_urban::Town::pin`); and a river whose
    /// downstream end stops inside such a box is carried on to the sea
    /// (`cartalith_civ::urban_adapter::um_water_ctx_with`). Every harbour town,
    /// river or not, so it is its own switch rather than `urban_riverbank`'s.
    ///
    /// **`false` here and `true` in the shipped app** (`DECISIONS.md` §7p): the
    /// urban goldens pin the reference's layouts. Read fresh each time a layout
    /// is asked for (never stored), so it moves no generated field and needs no
    /// regeneration. A save without the key loads it off
    /// (`params::LOADS_WHEN_ABSENT`), so a reopened world draws the towns it was
    /// saved with.
    pub urban_harbour_front: bool,
    /// **River towns stretched along their river** (owner Ruling FN,
    /// 2026-11-16: *"river towns may stretch along their river beyond the
    /// square town box where terrain allows"*). A river town of 1 500 people
    /// and up (`cartalith_urban::stretch::STRETCH_MIN_POP`) whose box holds no
    /// sea is laid out in a box elongated to its river and grows in a
    /// river-following frame: farther along its banks, less far inland
    /// (`cartalith_urban::stretch`), up to 1.5 times its growth radius each
    /// way and short of open water, unbuildable bank and the other
    /// settlements (`cartalith_civ::urban_adapter::um_place_context_with`).
    /// A stretched layout that misses Ruling FQ's bars (housed share, wall
    /// over hull, square inside the wall, unbuilt ground inside it) is tried
    /// once more milder and otherwise laid out in the reference's box
    /// (`cartalith_urban::stretch::stretch_holds`,
    /// `cartalith_civ::urban_adapter::run_layout`). Rides `urban_riverbank`
    /// (read only with it on); villages and harbour towns are untouched.
    ///
    /// **`false` here and `true` in the shipped app** (`DECISIONS.md` §7p;
    /// Ruling FS, owner 2026-11-17, accepted the 4.1 % (384) and 3.7 %
    /// (2 048) riverside share Ruling FQ's fix reached against its "about
    /// 5 %"). The urban goldens pin the reference's box. Read
    /// fresh each time a layout is asked for (never stored), so it moves no
    /// generated field and needs no regeneration. A save without the key
    /// loads it off (`params::LOADS_WHEN_ABSENT`), so a reopened world draws
    /// the towns it was saved with.
    pub urban_river_stretch: bool,
    /// **Deep burgage plots, a prototype** (owner Ruling FE item 3,
    /// 2026-11-15: *"Deep burgage plots with backland are built behind their
    /// own switch, measured and shown in frames before the owner decides"*;
    /// `TOWN_GENERATOR_JUDGEMENT.md` change 4): a town on the organic plan,
    /// not a street village, lays its streets further apart and plats deep,
    /// narrow lots with the house on the street and the yard behind
    /// (`cartalith_urban::burgage`, `cartalith_urban::GenOpts::burgage`).
    ///
    /// **`false` here AND in the shipped app** (`params::defaults`) until the
    /// owner rules on the prototype's measurements (`DECISIONS.md` §7p;
    /// `STATUS.md`, "Deep burgage plots, a prototype"). Read fresh each time a
    /// layout is asked for (never stored), so it moves no generated field and
    /// needs no regeneration. A save without the key loads it off. Not a user
    /// control since Ruling IB (2026-11-28): no surface offers it
    /// (`params::NOT_OFFERED`).
    pub urban_burgage: bool,
    /// **A river town's market on its roads' bank** (2026-11-17, the 483920
    /// #4 under-build of `OUTSTANDING_WORK.md`): a river town (not a street
    /// village) whose layout box centre stands in the channel takes its
    /// market across to the bank holding more of the host's road, by the
    /// street village's rule, where the reference's first dry point round the
    /// centre fell on the bank across the river from the roads
    /// (`cartalith_urban::GenOpts::market_road_bank`). On that bank the town barely grew: seed 483920 #4
    /// at 384 x 288 in the app's world housed 3 245 of 20 000.
    ///
    /// **`false` here** (the reference's market, which every urban golden
    /// pins); **`true` in the shipped app** (`params::defaults`), and off on
    /// load for a save without the key (`DECISIONS.md` §7p). Read fresh each
    /// time a layout is asked for (never stored), so it moves no generated
    /// field and needs no regeneration.
    pub urban_market_road_bank: bool,
    /// **Under-built towns, cause A** (Ruling GB, owner 2026-11-17): a town
    /// whose growth disc is mostly water (a market on a coast or lake shore)
    /// grows over a radius scaled by 1 / sqrt(land share), at most 1.6 times,
    /// only where the share is under 0.8 (`cartalith_urban::GenOpts::water_widen`,
    /// `widened_reach`). Seed 246371 #0 at 2 048 x 1 311 housed 29 % of its
    /// target, 483920 #10 55 %. **`false` here** (the reference's radius, which
    /// every urban golden pins); **`true` in the app** (`params::defaults`);
    /// off on load for a save without the key (`DECISIONS.md` section 7p).
    /// Read fresh each time a layout is asked for, so it needs no regeneration.
    pub urban_growth_water_widen: bool,
    /// **Under-built towns, cause B** (Ruling GB): when the site's own bridge
    /// point cannot hold a crossing, a both-banks town tries the centreline
    /// vertices near its market so the far bank is grown
    /// (`cartalith_urban::riverbank::lay_town_bridge_search`). Seed 912345 #10
    /// at 2 048 x 1 311 had 55 far-bank buildings against about 1 000 in
    /// healthy towns. Same defaults and load rule as
    /// [`WorldParams::urban_growth_water_widen`].
    pub urban_town_bridge_search: bool,
    /// **The coastal setback** (owner Ruling HS, 2026-11-23,
    /// `COASTAL_SETBACK_RESEARCH.md` section 3.2): on a 2 048-class grid a
    /// coastal town's market comes to the water, or stands back up to 600 m
    /// on ground with no storm-surge, cliff or marsh reason, with its quay at
    /// the water (`cartalith_urban::setback::coast_market`). **`false` here**
    /// (every urban golden pins the reference); **`true` in the app**
    /// (`params::defaults`); off on load for a save without the key
    /// (`DECISIONS.md` section 7p). Read fresh each time a layout is asked
    /// for, so it needs no regeneration.
    pub urban_coastal_setback: bool,
    /// **The floodplain setback** (owner Ruling HS, research section 3.4): a
    /// river town whose market stands on floodplain moves back to the first
    /// ground above flood level on its own bank, up to 500 m, on a
    /// 2 048-class grid (`cartalith_urban::setback::river_market`), and on a
    /// coarser one with [`WorldParams::urban_coarse_terrace`]. Same
    /// defaults and load rule as [`WorldParams::urban_coastal_setback`].
    pub urban_floodplain_setback: bool,
    /// **TL-5 (Ruling GZ's device leg, 2026-11-30): a town's world-derived inputs at the precision its digest
    /// stores them** (`cartalith_civ::town_freeze::snap_world_inputs`): its river paths and widths, road paths,
    /// route ends, terrain heights, boxes and drawn strokes are rounded to `site_hash`'s 0.1 m and 1e-6 quanta
    /// before it is laid out, so a frozen town reopened on another machine (an arm64 phone recomputes the drawn
    /// rivers with its own `libm`) is drawn from the same bits whenever its digest agrees. Off here (every golden
    /// pins the unrounded reference context), **on in the app** (`params::defaults`), off on load for a save
    /// without the key (`DECISIONS.md` section 7p), and not offered (`params::NOT_OFFERED`). Read fresh each time a
    /// layout is asked for, so it needs no regeneration.
    pub urban_snap_inputs: bool,
    /// **CS-3 (owner Ruling IX, 2026-12-06; `COASTAL_SETBACK_RESEARCH.md` section 3.3): the landing.** With
    /// [`WorldParams::urban_coastal_setback`] on, a coastal town the rule placed that has no quay gets a hard at its
    /// harbour street's water end, reaching the shore the map draws, with one to three boathouses
    /// (`cartalith_urban::setback::lay_hard`), and every town with a landing reports where it is and the walk to it
    /// (`cartalith_urban::setback::Landing`). Off: no hard and no report, as before. Off here, **on in the app**
    /// (`params::defaults`), off on load for a save without the key (`DECISIONS.md` section 7p), and not offered
    /// (`params::NOT_OFFERED`). Read fresh each time a layout is asked for.
    pub urban_landing: bool,
    /// **Ruling IX point 3 (owner, 2026-12-06; `COASTAL_SETBACK_RESEARCH.md` sections 3.4 and 7.7): on a coarse grid
    /// (a world cell over 625 m, a 384-class map) the floodplain rule acts where its walk finds a terrace.** With
    /// [`WorldParams::urban_floodplain_setback`] on, a river town on floodplain there walks to the first ground above
    /// flood level by the in-box heights (`cartalith_urban::setback::river_market`) and records "no terrace in reach"
    /// where there is none; off, a coarse grid records that without walking (Ruling HS). The coastal rule never acts
    /// on a coarse grid ("no reading"). Off here, **on in the app** (`params::defaults`), off on load for a save
    /// without the key (`DECISIONS.md` section 7p), and not offered (`params::NOT_OFFERED`). Read fresh each time a
    /// layout is asked for.
    pub urban_coarse_terrace: bool,
    /// **Ruling IX point 2 (owner, 2026-12-06; `COASTAL_SETBACK_RESEARCH.md` sections 3.2 and 7.7): a sheltered shore
    /// takes half `H_SURGE`.** With [`WorldParams::urban_coastal_setback`] on, a coastal town whose shore is sheltered
    /// (under `cartalith_civ::setback::E_EXPOSED` open sea in front of it) reads a storm band of
    /// `cartalith_civ::setback::SHELTERED_SURGE_SHARE` (0.5) of `H_SURGE`; off, such a shore has no band (Ruling HS).
    /// Off here, **on in the app** (`params::defaults`), off on load for a save without the key (`DECISIONS.md`
    /// section 7p), and not offered (`params::NOT_OFFERED`). Read fresh each time a layout is asked for.
    pub urban_sheltered_surge: bool,
    /// **Ruling IY item 2 (owner, 2026-12-06; `COASTAL_SETBACK_RESEARCH.md` section 9.9): a box with any sea is
    /// coastal to the setback rule.** With [`WorldParams::urban_coastal_setback`] on, a town whose box holds sea
    /// under the harbour badge's 2 % is coastal to the rule where that sea stands within the rule's 600 m cap of the
    /// box centre (`cartalith_civ::setback::sliver_coastal`); off, only a box over 2 % sea is (Ruling HS). The
    /// harbour badge, ports and the site kind keep the 2 % test either way. Off here, **on in the app**
    /// (`params::defaults`), off on load for a save without the key (`DECISIONS.md` section 7p), and not offered
    /// (`params::NOT_OFFERED`). Read fresh each time a layout is asked for.
    pub urban_coast_any_sea: bool,
    /// **Ruling IZ item 2 (owner, 2026-12-06; `COASTAL_SETBACK_RESEARCH.md` section 9.10): harbour works are laid
    /// only within walking reach of the town.** With a setback switch on ([`WorldParams::urban_coastal_setback`] or
    /// [`WorldParams::urban_floodplain_setback`], whose context carries it), a town on the map's water lays its
    /// quay, back street and piers only where its harbour point stands within 600 m of its market
    /// (`cartalith_urban::setback::HARBOUR_WALK_M`); past it the town has no harbour works. Off: the reference,
    /// which lays them at the shore nearest the box centre however far. The harbour badge, ports and sea lanes read
    /// the box's sea, not the works, either way. Off here, **on in the app** (`params::defaults`), off on load for
    /// a save without the key (`DECISIONS.md` section 7p), and not offered (`params::NOT_OFFERED`). Read fresh each
    /// time a layout is asked for.
    pub urban_harbour_reach: bool,
    /// **Ruling JA item 1 (owner, 2026-12-06; `COASTAL_SETBACK_RESEARCH.md` section 9.11): a river town by the sea
    /// also gets a sea quay.** With a setback switch on (whose context carries it), a `riverthrough` town (a river
    /// town whose box holds sea) whose river port was built also lays a quay, back street and piers at its box's
    /// sea, at the shore point nearest its river port within 600 m of its market or the town's own radius where
    /// larger (`cartalith_urban::setback::sea_quay`). Off: its only works are the river port, which B-FK1 measures far from
    /// the sea. Off here, **on in the app** (`params::defaults`), off on load for a save without the key
    /// (`DECISIONS.md` section 7p), and not offered (`params::NOT_OFFERED`). Read fresh each time a layout is asked
    /// for.
    pub urban_sea_quay: bool,
    /// **Ruling JA item 2 (owner, 2026-12-06; `COASTAL_SETBACK_RESEARCH.md` section 9.11): a river hamlet's far port
    /// is moved to the market's own bank.** With a setback switch on, a river town under 600 people whose river
    /// port stands over 600 m from its market has the port moved to the river point nearest the market, its quay on
    /// the market's side of the channel (`cartalith_urban::setback::port_near_market`). Off: the reference's port, a
    /// little downstream of the bridge however far from the houses. Off here, **on in the app**
    /// (`params::defaults`), off on load for a save without the key (`DECISIONS.md` section 7p), and not offered
    /// (`params::NOT_OFFERED`). Read fresh each time a layout is asked for.
    pub urban_port_near_market: bool,
    /// **A town cut by the map's water** (the town census reds, 2026-12-06; `STATUS.md` "Town census reds"):
    /// with `civ.bank_sites`, a town whose market the map's water cuts off from the larger piece of its plan keeps
    /// the market's streets too (seed 483920 #0 at 2 048 x 1 536, 83744 #6 at 384: an empty wall round the market),
    /// a street killed for the water or the box edge keeps its dry part (the owner's 532187 hamlet #26, housed 20 %),
    /// a coast or bay town's shoreline is bridged by no street (912345 #193 at 384: a 4 m ferry), and a run of the
    /// wall still over a drawn river gets a water gate (six wall runs over the drawn river on 483920 at 2 048, one
    /// on the owner's #35). `cartalith_urban::generate::GenOpts::water_cuts`.
    /// Off here, **on in the app** (`params::defaults`), off on load for a save without the key (`DECISIONS.md`
    /// section 7p), and not offered (`params::NOT_OFFERED`). Read fresh each time a layout is asked for.
    pub urban_water_cuts: bool,
    /// **Ruling JB** (owner, 2026-12-06; `STATUS.md` "Ruling JB"): with `civ.bank_sites`, a long bridge chain whose far
    /// bank lies outside the town's box takes its far ferry landing from the drawn river's edge (seed 912345 #7 at
    /// 384: a 2 063 m chain over a 1 791 m river with a near landing only), a settlement whose centre stands on a dry
    /// islet lays a small plan there instead of none (912345 #200 at 2 048 x 1 311, an islet of about 0.03 km2), and
    /// a gated wall segment that also runs over the sea has its sea stretch routed along the shore (912345 #10 at
    /// 2 048 x 1 311, a wall from its river gate straight across the bay). `cartalith_urban::generate::GenOpts::water_edges`.
    /// Off here, **on in the app** (`params::defaults`), off on load for a save without the key (`DECISIONS.md`
    /// section 7p), and not offered (`params::NOT_OFFERED`). Read fresh each time a layout is asked for.
    pub urban_water_edges: bool,
    /// **Not the reference** (2026-12-07, the owner's 532187 #4 row; `STATUS.md` "A confluence town binds to the
    /// river it stands beside"): where two of the map's drawn runs pass the vertex a town binds to (a junction), the
    /// town's river is the run whose centreline runs nearest its box centre (the river the host stood it beside)
    /// before Ruling HN's widest-run rule (`cartalith_civ::urban_adapter::PlaceOverrides::junction_nearest`). On a
    /// coarse grid every drawn river is about as wide in cells, so the widest-run rule bound the owner's #4 at
    /// 384 x 288 to a tributary ending on the trunk it stood beside: it housed 26 of 2 564. Off here, **on in the
    /// app** (`params::defaults`), off on load for a save without the key (`DECISIONS.md` section 7p), and not
    /// offered (`params::NOT_OFFERED`). Read fresh each time a layout is asked for.
    pub urban_junction_nearest: bool,
    /// **Ruling IN item 3 (owner, 2026-11-30; `ECOLOGICAL_ARMY_TERM_SCOPE.md` section 10.16, option D): the
    /// `improvedAgrarian` levy reaches its own mobilization band.** On, a faction on bracket 3
    /// (`alpha_bracket == 3`, the `improvedAgrarian` row) adds
    /// `cartalith_civ::manpower::IMPROVED_AGRARIAN_LEVY_BONUS` to its levy reach inside the 0.60 cap, the
    /// value the khanate's own rule derives for that bracket; that removes the logistics-floor class
    /// (standing army not below the field army) and moves Kingdom B's field army to about 73 600. It changes
    /// the levy and field army of bracket-3 factions only, never the standing army, and no generated faction
    /// is on bracket 3 at the default `civ.base_ag_tech` (so no world's digest moves). Off here (the model as
    /// every earlier reading had it), **on in the app** (`params::defaults`), off on load for a save without
    /// the key (`DECISIONS.md` section 7p), not offered (`params::NOT_OFFERED`). Read fresh at every military
    /// read, so it needs no regeneration.
    pub improved_agrarian_levy: bool,
    /// **One river curve for town and map** (RR-T1, Ruling FE item 4,
    /// `RIVER_REALISM_SCOPE.md`): a riverbank town's river centreline is the
    /// curve the map draws (`river_render_polyline`: RDP at 0.5 cells then
    /// Catmull-Rom), not the raw D8 trace's chords and elbows. Changes the
    /// generated layout. **`false` here** (every golden); **`true` in the app**
    /// (`params::defaults`); off on load for a save without the key
    /// (`DECISIONS.md` section 7p). Read fresh when a layout is asked for.
    pub urban_river_smooth: bool,
    /// **Parallel streets, PS-1: the town-type rule, the direction field and
    /// the ground gate** (`PARALLEL_STREETS_SCOPE.md`; owner Rulings FY, GA,
    /// GC and GF): every town of 1 500 and up is typed market-street,
    /// river-front, organic-core or no grain, given the field later
    /// milestones grow streets along, and measured for the ground a larger
    /// footprint needs (`cartalith_urban::field`, reported on the layout).
    /// **With it on, a town of 1 500 and up with a street grain grows differently** (PS-2, Ruling GM,
    /// 2026-11-22: back streets and a heading bent toward the grain); every other town is unchanged.
    ///
    /// **`false` here** (every golden); **`true` in the app** (`params::defaults`)
    /// since owner Ruling IB (2026-11-28, PS-7), and off on load for a save
    /// without the key (`DECISIONS.md` §7p). Not a user control: no surface
    /// offers it (`params::NOT_OFFERED`, Ruling IB). Read fresh each time a
    /// layout is asked for (never stored), so it moves no generated field and
    /// needs no regeneration.
    pub urban_parallel_streets: bool,
    /// **Names for the kinds the engine did not name** (Ruling FZ item 5, owner 2026-11-17): rivers get a
    /// proper name and every landmark of a kind that has a name-style section (mounts, cliffs, holy sites,
    /// waterfalls, passes ...) gets a `style_name`, drawn from the world's name style (the world default
    /// if one is set, else the built-in culture the lakes already use) by `cartalith_civ::name_style`.
    /// Read when `get_rivers`, `river_at` and `landmark_names` are asked (never stored), so it moves no
    /// generated field and needs no regeneration.
    ///
    /// **`false` here** (no such key is written, nothing is named); **`true` in the shipped app**
    /// (`params::defaults`), and off on load for a save without the key (`DECISIONS.md` section 7p).
    pub name_unnamed_kinds: bool,
    /// **Labels that follow a line, and point labels that try other places before hiding** (Ruling IT item 2,
    /// owner 2026-12-05): a drawn river's name (one `name_unnamed_kinds` already made; Ruling IU item 9's major
    /// rivers) is laid glyph by glyph along its run (`cartalith_civ::labels::line_label_layout`), and a generated
    /// point label (a landmark's) tries up to eight offsets around its point, with pins and icons as obstacles,
    /// before the map hides it. Read only by the shell's label pass (`label_bridge/line.rs`), so it moves no
    /// generated field and needs no regeneration.
    ///
    /// **`false` here** (every golden); **`true` in the app** (`params::defaults`), and off on load for a save
    /// without the key (`DECISIONS.md` section 7p). Not a user control (`params::NOT_OFFERED`).
    pub labels_follow_lines: bool,
    /// **The raised cultural landmark kinds** (`CULTURAL_LANDMARKS_DESIGN.md`, owner Ruling IW,
    /// 2026-12-05): Temple, Tomb, Monument and Pilgrimage site are generated by the landmark pass
    /// (`cartalith_civ::landmark::raised_kinds`). Read only when the user runs that pass, so it moves
    /// no terrain, civ field or golden; with it off the four report `NotBuildable`, as before.
    ///
    /// **`false` here** (every golden); **`true` in the app** (`params::defaults`), and off on load
    /// for a save without the key (`DECISIONS.md` section 7p). Not a user control (`params::NOT_OFFERED`).
    pub landmark_cultural_kinds: bool,
    /// **Pilgrimage site's adherent towns by belief** (Ruling IW Q7, `CULTURAL_LANDMARKS_DESIGN.md` Q7,
    /// 2026-12-07): a town counts for a faith by the faith most of its people hold in the belief layer
    /// (`civ_belief_run`) rather than by its faction's faith. Read only when the user runs the landmark
    /// pass, and only for a town the current belief layer covers, so it moves no terrain, civ field or
    /// golden, and a world whose belief diffusion was never run places the same pilgrimage sites.
    ///
    /// **`false` here** (every golden); **`true` in the app** (`params::defaults`), and off on load
    /// for a save without the key (`DECISIONS.md` section 7p). Not a user control (`params::NOT_OFFERED`).
    pub landmark_pilgrim_belief: bool,
    /// **The per-basin lake water balance** (`RIVER_REALISM_SCOPE.md` RR-6,
    /// owner Ruling ET, 2026-11-12: *"In regards to the lakes, make it the new
    /// default on setting"*): a lake holds water only where its inflow covers
    /// its evaporation, otherwise it shrinks or is a playa
    /// (`cartalith_civ::lake_balance`). It governs the **water
    /// classification**, not the field: terrain, flow and channels are
    /// unchanged and no engine stage reads this flag; it is read where the
    /// classification is built
    /// (`cartalith_godot::render::water_bodies_floored_keep`).
    ///
    /// **`false` here and `true` in the shipped app** (`DECISIONS.md` section
    /// 7p): every golden and every world before the ruling classifies lakes by
    /// the reference's per-cell rain test. A save without the key loads it off.
    pub lake_balance: bool,
    /// **Owner Ruling JN (2026-12-07): a pool the inflow cannot fill holds every cell its inflow pays for.**
    /// Read only where [`WorldParams::lake_balance`] runs (`cartalith_civ::lake_balance::lake_pools`). Off, a
    /// balanced cell of a pool that does not spill must also stand `LAKE_DEPTH` under the lowered level, a second
    /// margin on top of the one that defines the pool, so a shallow pool is all lake (it spills) or all playa
    /// whatever its inflow (seed 51203: a 1 255-cell pool 85 % paid held 0 cells; evidence
    /// `docs/evidence/lake-balance-2026-12-07/`). On, it holds every paid cell strictly under the level its budget
    /// reaches, and the balance reads `RUNOFF_SHARE_FILL` instead of `RUNOFF_SHARE` (the share re-picked for this
    /// rule). Moves the water classification only, like `lake_balance`; no engine stage reads it.
    ///
    /// **`false` here and `true` in the shipped app** (`params::defaults`, `DECISIONS.md` section 7p), off on load
    /// for a save without the key, and not offered (`params::NOT_OFFERED`).
    pub lake_inflow_fill: bool,
    /// **The drawn glacier layer and the Glacial feature landmark gate on the snowline in metres** (owner Ruling JQ
    /// item 4, 2026-12-07; Ruling IQ item 1 moved the glacial *pass* and left these two on the share of the peak).
    /// Off, `render::build_glacier_potential` and the landmark pool read `passes.glacial_snowline`'s share of the
    /// above-sea range, which rises with `peak_m` (5.4 km at an 8.3 km peak). On, both read the latitude's
    /// equilibrium-line altitude per row ([`glacial_ela_rows_at`]), the line the pass carves at, so the ice drawn and
    /// the feature named sit where the trough was cut. It moves the tile renderer's ice and the landmark table only;
    /// no engine stage reads it. **`false` here and `true` in the shipped app** (`params::defaults`, `DECISIONS.md`
    /// section 7p), off on load for a save without the key, and not offered (`params::NOT_OFFERED`).
    pub glacier_ela_draw: bool,
    /// The geology-first lithology model (`GEOLOGY_FIRST_SCOPE.md`, owner
    /// Rulings BH and BJ): run the geology stage and store its column on
    /// [`WorldState::geology`].
    ///
    /// **`false` here and `true` in the shipped app** (§6.1's switch, the
    /// standing convention for the build's duration). Building the column
    /// alone moves no other array (GF-1, asserted by
    /// `geology_stage_leaves_every_other_array_bit_identical`). The processes
    /// read it only with [`Self::geology_processes`] on as well
    /// (`tests/geology_gf2.rs`). It
    /// gets no GUI control (§6.1) and no `PARAMS` row: GF-9 removes it.
    pub geology_model: bool,
    /// GF-2's landform processes read the column (`GEOLOGY_FIRST_SCOPE.md`
    /// §4.1, §4.2, §4.9): stream power takes κ of the exposed rock with the
    /// in-loop contact switch, rebound lifts the contact, deposition writes
    /// regolith and lowering strips it first. Takes effect only with
    /// [`Self::geology_model`] on (without a column there is nothing to read).
    ///
    /// **`false` here and `false` in the shipped app, for now** (coordinator
    /// decision, 2026-09-27, on GF-2's measurement): with it on, B1 and B2 did
    /// not move on any of five seeds at 800 km and B8's 1-3-cell lakes rose
    /// 1.28x and 1.26x against a 1.25x bar on two of them -- the regression
    /// RV-1 fixed (`GEOLOGY_FIRST_SCOPE.md` §5.6).
    ///
    /// Since GF-3 it also runs the threshold hillslope stage (§4.3,
    /// `cartalith_erosion::threshold_hillslope`). Measured with both on
    /// (§5.7): B8 passes on all fifteen worlds, B1 and B2 still do not move.
    /// Since GF-7 it also gates the geological clock ([`Self::geo_age`]); the
    /// clock's sweep (§5.8) found no age at which B1, B2 or B4 pass, and B8
    /// failing at every age above 1. It stays off until the main loop decides
    /// on that measurement. Must never be turned on in
    /// `cartalith_godot::params::defaults()` without that decision.
    ///
    /// A save without the key reloads with it off (`params::apply_saved_state`),
    /// as `geology_model` does.
    pub geology_processes: bool,
    /// GF-7's geological age τ (`GEOLOGY_FIRST_SCOPE.md` §4.12, Ruling BJ):
    /// how long the landform processes have run, relative to a default world.
    /// Dimensionless, 0.25 to 4.0; it scales pass and iteration counts
    /// ([`geo_clock::GeoClock`]), never rate constants.
    ///
    /// **1.0 at both boundaries, and not a divergence**: at 1.0 every count is
    /// today's expression by control flow, and the clock acts only with
    /// [`Self::geology_processes`] on, so neither boundary's output moves.
    /// A save without the key reloads at 1.0, which is exactly the age an
    /// older world was generated at (§2.6). Must never scale anything while
    /// `geology_processes` is off.
    pub geo_age: f64,
    /// GF-11's relief switch (`GEOLOGY_FIRST_SCOPE.md` §4.14, §4.16; owner
    /// Rulings BM and BY): rock-aware construction
    /// (`cartalith_erosion::construct_relief`) lowers the structural surface
    /// through the rock column after the geology stage and before the
    /// priming flow, and the light pass's stream power and rebound do not run
    /// (§4.16: they are replaced; under Ruling BY nothing replaces them, the
    /// arm GF-11's bars measured). A construction that skips (no land, no
    /// two-layer land, or world-structure on: the reason is recorded as
    /// `GeologyColumn::construction`) leaves the field alone and the light
    /// pass running, so the world is the processes-on one. Acts only with [`Self::geology_model`] and
    /// [`Self::geology_processes`] on as well; otherwise every call is
    /// today's, by control flow. Under it, τ ([`Self::geo_age`]) also scales
    /// the construction budget, so τ = 1 is not the identity there (§4.16).
    ///
    /// **`false` here and `false` in the shipped app** until GF-13 decides
    /// (§6.3): GF-11 passed its own pre-registered rule (G1-G4 under rule v3,
    /// G5 at Ruling CA's relaxed 1.25 x), which licenses building it behind
    /// this switch, not turning it on. A save without the key reloads with it
    /// off (`params::apply_saved_state`). No GUI control.
    pub relief_model: bool,
    /// GF-5's karst switch (`GEOLOGY_FIRST_SCOPE.md` §4.6, §7 GF-5; owner
    /// Rulings BH and BJ): karst dissolution on exposed soluble rock after
    /// the threshold hillslope, and permeability-reduced runoff seeding the
    /// channel network's flow (`cartalith_erosion::karst`). Acts whenever
    /// [`Self::geology_model`] gives the world a rock column, on the light
    /// pass's path (`carve_rivers`), where §3.1 places both; otherwise every
    /// statement is today's, by control flow. Since Ruling IR item 3
    /// (2026-12-01) it no longer needs [`Self::geology_processes`]: karst
    /// passed its own bars on the 2026-11-30 re-measure while the processes
    /// failed theirs.
    ///
    /// **`false` here** (the goldens' baseline), **`true` in the shipped app**
    /// (`cartalith-godot`'s `params::defaults`, owner Ruling IU item 1,
    /// 2026-12-05, after its bars held processes-off; `DECISIONS.md` §7p). Its
    /// own switch so that a world without it stays the pre-GF-5 world, and
    /// GF-5's bars compare the two on one binary. A save without the key
    /// reloads with it off (`params::apply_saved_state`). Hidden
    /// (`params::NOT_OFFERED`).
    pub geology_karst: bool,
    /// GF-6's carve switch (`GEOLOGY_FIRST_SCOPE.md` §4.7, §7 GF-6; owner
    /// Ruling BH): each run's carve half-width is multiplied by `ω(run)`, the
    /// median over its land points of a per-rock valley-width factor
    /// (`cartalith_erosion::carve_width`), so valleys are narrower in strong
    /// rock and wider in weak. The carve's `drop`, `CARVE_LAND_MARGIN` and
    /// `CARVE_KEEP_LAKE_DEPTH` do not change. Acts whenever
    /// [`Self::geology_model`] gives the world a rock column, on the
    /// `carve_rivers` path; otherwise every statement is today's, by control
    /// flow. Since Ruling IR item 3 (2026-12-01) it no longer needs
    /// [`Self::geology_processes`].
    ///
    /// **`false` here** (the goldens' baseline), **`true` in the shipped app**
    /// (`cartalith-godot`'s `params::defaults`, owner Ruling IU item 1,
    /// 2026-12-05, after its bars held processes-off; `DECISIONS.md` §7p). Its
    /// own switch so that a world without it stays the pre-GF-6 world, and
    /// GF-6's bars compare the two on one binary. A save without the key
    /// reloads with it off (`params::apply_saved_state`). Hidden
    /// (`params::NOT_OFFERED`).
    pub geology_carve: bool,
    pub tect: TectonicParams,
    pub volc: VolcanismParams,
    pub crater: CraterParams,
    pub planet: PlanetParams,
    pub climate: ClimateInputParams,
    pub stream: StreamParams,
    /// The reference's manual erosion ops, run at the end of generation.
    /// Entirely off by default — see [`ErosionPassParams`].
    pub passes: ErosionPassParams,
    pub world_structure: WorldStructureParams,
    /// The civ layer's dials. Read by `cartalith-godot`'s
    /// `compute_civilisation`, by no stage in this crate — see [`CivParams`].
    pub civ: CivParams,
    /// The GPU path: run the kernels [`GPU_PATH_KERNELS`] names on the GPU
    /// instead of the CPU (plate assignment and the plate-base blur since
    /// Ruling EZ item 3, 2026-11-15; see that constant for why only those). Default `false` -- with this flag at its
    /// default, `generate_terrain`'s behaviour and output are byte-for-byte
    /// those of the golden-parity path. **Not a performance-only switch**:
    /// plate assignment's double-buffered jump flood and the f32 blur give
    /// a slightly different plate map and base field (`DECISIONS.md` §7a's
    /// principled equivalence), so `use_gpu: true` produces a different
    /// (still valid, deterministic-per-seed, and the same on every device
    /// measured: PC, 6T, Pad 3) world for the same seed, not just a faster path to the same
    /// one. On any GPU init/dispatch failure, each stage
    /// falls back to CPU individually rather than crashing
    /// (`HARDWARE_ACCELERATION.md` §27) -- which path each stage actually
    /// took is recorded on `WorldState.gpu_stages_used`, not hidden.
    pub use_gpu: bool,
    /// The terrain-streak measurement spike's two remaining ablation switches
    /// (`TERRAIN_STREAK_SPIKE_2026-10-18.md`; owner, 2026-10-18, "measure a fix
    /// first"). **Both off at both boundaries** -- here and in
    /// `cartalith-godot`'s `params::defaults()` -- so no golden, no shipped
    /// world and no save moves. See [`StreakSpikeParams`] for each switch and
    /// why it has no `PARAMS` row.
    pub streak: StreakSpikeParams,
}

/// The terrain-streak spike's **ablation** switches
/// (`TERRAIN_STREAK_SPIKE_2026-10-18.md`): each removes one piece of the
/// generation carve block so the spike harness
/// (`cartalith-godot/tests/render_it/terrain_streak_spike.rs`) can measure what that
/// piece contributes to the downslope fine structure. Neither is a variant
/// and neither is ever meant to ship.
///
/// **What this struct no longer carries (Ruling CM, 2026-10-18).** The spike's
/// three de-aligned variants were decided: (a) the B-spline rain up-sample
/// shipped as a named parameter, [`ClimateInputParams::rain_bspline`]; (b) the
/// sub-cell carve and (c) the Rho8 light pass were retired and their code
/// removed (DECISIONS §7p, scrub rather than dual-path), as were the
/// display-only MFD flow (no consumer) and the plain-D8 channel ablation
/// (measured no effect, 0.995-1.001 of head; its result is the spike
/// document's record).
///
/// **Nor the volcano-edifice follow-up's variants (Ruling CO, 2026-10-18;
/// `EDIFICE_AND_STREAKS_2026-10-18.md`).** Its final-field pit fill (c-late)
/// shipped as [`VolcanismParams::fill_edifice_pits`]; the kilometre-keyed
/// gullies (a), the stamp-time fill (c) and the gully/lump ablations were
/// retired and their code removed (§7p), so the stamps are their pre-spike
/// selves again.
///
/// **Every field defaults to off** (`Default`), and every switch, off, takes
/// the existing code by control flow, never by an arithmetic identity
/// (`MISTAKES.md`, "Change generated output"); `cartalith-civ`'s
/// `gf6_carve_identity_hashes` (13 arrays, run before and after) checks it.
///
/// **No `PARAMS`/`JS_PATHS` row, deliberately**: measurement switches only. A
/// row would make them settable from the shell and saved in a project.
///
/// Must never be read by anything but `generate_terrain`, and must never be
/// switched on in `WorldParams::defaults` or `params::defaults()`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StreakSpikeParams {
    /// Ablation: skip the carve block's light stream-power pass and its
    /// isostatic rebound (`rock.stream_power`, `rock.rebound`), keeping the
    /// channel trace and the channel carve. Isolates the D8-routed incision.
    pub skip_light_pass: bool,
    /// Ablation: skip [`cartalith_hydrology::carve_channel_network`] (the
    /// trench along the traced network), keeping the light pass, the trace,
    /// `river_mask` empty. Isolates the cell-centre channel cut.
    pub skip_channel_carve: bool,
}

impl WorldParams {
    /// `state`'s own literal defaults (reference HTML lines 2258-2310) at
    /// the given grid size and seed — `state.tect.seed` is normally
    /// `(Math.random()*99999)|0` in JS; the caller supplies it here since
    /// this port has no equivalent of reading real time/entropy inside a
    /// deterministic-by-construction crate.
    pub fn defaults(gw: usize, gh: usize, seed: i32) -> Self {
        WorldParams {
            gw,
            gh,
            world: false,
            sea_level: 0.42,
            peak_m: 4000.0,
            peak_auto: false,
            peak_earth: false,
            hypsometry_earth: false,
            hypsometry_ii: false,
            hypsometry_climate: false,
            hypsometry_il: false,
            hypsometry_ki: false,
            hypsometry_kq: false,
            map_width_km: 800.0,
            carve_rivers: true,
            river_density: 1.0,
            // Off: the reference this baseline reproduces has no fill. On at
            // the app boundary -- see the field's own doc comment.
            integrate_drainage: false,
            // Off: the reference routes plain D8. On at the app boundary
            // (Ruling ER) -- see the field's own doc comment.
            rough_routing: false,
            // Off: golden worlds derive tectonics from the archetype on every
            // generate. On at the app boundary (F28) -- see the field's doc comment.
            ws_tect_editable: false,
            // Off: the shipped breadth-first fill every golden routes over.
            // On at the app boundary (2026-11-13) -- see the field's doc.
            basin_routing: false,
            // Off: the reference's growth-reserve circuit. On at the app boundary
            // (Ruling EW item 1) -- see the field's own doc comment.
            urban_wall_hug: false,
            // Off: the reference's flow-cell river test. On at the app boundary
            // (Ruling EX follow-up (c)) -- see the field's own doc comment.
            urban_river_kind_map: false,
            // Off: the reference's doubled half-width on a real river. On at the
            // app boundary (2026-11-15) -- see the field's own doc comment.
            urban_riverbank: false,
            urban_street_village: false,
            // Off: the reference's one square size. On at the app boundary
            // (change 6) -- see the field's own doc comment.
            urban_market_scale: false,
            // Ruling FK item 1: the reference pins the market at the box centre.
            urban_harbour_front: false,
            // Ruling FN: the reference's square-ish box round the market.
            urban_river_stretch: false,
            urban_burgage: false,
            // The reference's first dry ring point (the 483920 #4 row).
            urban_market_road_bank: false,
            // Ruling GB: the reference's radius and single bridge point.
            urban_growth_water_widen: false,
            urban_town_bridge_search: false,
            // Ruling HS: markets where the reference puts them.
            urban_coastal_setback: false,
            urban_floodplain_setback: false,
            // TL-5: the unrounded context, as every golden had it.
            urban_snap_inputs: false,
            urban_landing: false,
            urban_coarse_terrace: false,
            urban_sheltered_surge: false,
            urban_coast_any_sea: false,
            urban_harbour_reach: false,
            urban_sea_quay: false,
            urban_port_near_market: false,
            urban_water_cuts: false,
            urban_water_edges: false,
            urban_junction_nearest: false,
            // Ruling IN item 3: the bracket-3 levy as every earlier reading had it.
            improved_agrarian_levy: false,
            // RR-T1: the raw trace, as every golden had it.
            urban_river_smooth: false,
            // PS-1 of the parallel streets: no plan, as every golden had.
            urban_parallel_streets: false,
            // Ruling FZ: no names for the unnamed kinds, as every golden and every old save had.
            name_unnamed_kinds: false,
            labels_follow_lines: false,
            landmark_cultural_kinds: false,
            landmark_pilgrim_belief: false,
            // Off: the reference's per-cell rain test. On at the app boundary
            // (Ruling ET) -- see the field's own doc comment.
            lake_balance: false,
            // Off: the second `LAKE_DEPTH` margin, as every world before Ruling JN.
            lake_inflow_fill: false,
            // Off: the glacier layer and landmark read the share of the peak, as before Ruling JQ item 4.
            glacier_ela_draw: false,
            // Off: the parity baseline. On at the app boundary (§6.1).
            geology_model: false,
            // Off: the parity baseline, and off in the app too until §5.6's
            // bars pass (the field's doc comment).
            geology_processes: false,
            // GF-7 (§4.12): the identity age; see the field's doc comment.
            geo_age: geo_clock::GEO_AGE_DEFAULT,
            // GF-11 (§4.16): off at both boundaries until GF-13; see the
            // field's doc comment.
            relief_model: false,
            // GF-5 (§4.6): off at both boundaries; see the field's doc comment.
            geology_karst: false,
            // GF-6 (§4.7): off at both boundaries; see the field's doc comment.
            geology_carve: false,
            tect: TectonicParams {
                seed,
                plates: 14,
                vel: 1.0,
                warp: 0.45,
                blur_r: 18.0,
                alpha: 0.85,
                beta: 0.22,
                age_inf: 0.6,
                ridged: true,
                lloyd: 2,
                flexure: 0.20,
                hetero: 0.08,
                resist: 0.50,
                dynamic_lithology: false,
                // The v2.10/v2.11 blur the goldens were captured at. On at the
                // app boundary -- see the field's own doc comment.
                narrow_plate_base_blur: false,
                orogen_relief: false,
                // Ruling IQ item 2; on at the app boundary.
                orogen_gully_irregular: false,
                // The v2.10 raw neighbour count the goldens were captured at;
                // on at the app boundary (the multi-ridge port, 2026-12-13).
                boundary_crossing_number: false,
                // BR-1 (Ruling KC D1); on at the app boundary.
                planet_window: false,
                // BR-2 (Rulings KC D2, KE); on at the app boundary since Ruling KF.
                belt_zones: false,
                // BR-3 and LB-3 (the fold field); on at the app boundary.
                belt_folds: false,
                // The causal belt pipeline (Rulings KK, KM); off here (the JS
                // parity boundary), on at the app boundary since CB-9.
                belt_causal: false,
                // Its thrust sheets (Ruling LA (e)); off here, on at the app
                // boundary since CB-9 (it moves with `belt_causal`, LA (ap)).
                belt_sheets: false,
                // Its rock types (CB-7, Ruling LA (r)); off here, on at the app
                // boundary since CB-9 (it moves with `belt_causal`, LA (ap)).
                belt_rock: false,
                // The reference's clip at 1; on at the app boundary (Ruling DB).
                high_ceiling: false,
            },
            // `provinces: true`, matching JS's own literal default.
            // stamp_volcanoes_provinces is golden-verified
            // (cartalith-terrain/tests/terrain_it/golden_parity_volc_provinces.rs --
            // captured by driving the real reference `generate()` under
            // Node with a small grid, bit-exact), and golden_parity_pipeline.rs
            // has been re-extracted against this default (2026-08-15,
            // cartalith-native/docs/CHANGELOG.md). `terrain_wind_deflection`/
            // `currents` below were flipped to their own JS-matching
            // defaults (`true`) the same day; golden_parity_carve.rs pins
            // both `false` explicitly rather than reading the struct
            // default, and was not re-extracted since it never claimed to
            // cover this volcanism default.
            // `exclude_transform: false` is the parity baseline: the
            // reference puts volcanoes on transform margins and the goldens
            // pin that. See `VolcanismParams::exclude_transform`.
            // `edifice_model: false` for the same reason: the goldens pin the
            // reference's single cone shape. See `VolcanismParams::edifice_model`.
            volc: VolcanismParams {
                count: 20,
                age: 0.40,
                provinces: true,
                exclude_transform: false,
                edifice_model: false,
                // Ruling CO's pit fill: off on the parity path, like the
                // edifice it fills. See `VolcanismParams::fill_edifice_pits`.
                fill_edifice_pits: false,
                // VA-5: off on the parity path (on in the app, Ruling CX).
                morphometry: false,
                // Ruling CX item 4: off on the parity path (see the field).
                cinder_grid_law: false,
                // Ruling CO item 2: off on the parity path (see the field).
                gully_by_kind: false,
                // Ruling IU item 4: off on the parity path (see the field).
                cinder_floor_cull: false,
                // Ruling CX item 6: off on the parity path (see the field).
                dry_active_craters: false,
                lava_bench: false,
                kind_caldera: false,
                kind_dome: false,
                kind_maar: false,
                kind_supervolcano: false,
                kind_flood_basalt: false,
                kinds_force_rare: false,
                // The "Volcano leftovers" row: off on the parity path (see the fields).
                super_scalloped_rim: false,
                maar_water_sites: false,
            },
            // `physical_model: false` HERE and `true` in the shipped app, on
            // purpose. `WorldParams::defaults` is what ~28 golden suites mean
            // by "the reference's baseline" -- 16 of them in `cartalith-civ`
            // alone run `generate_terrain(&defaults())` and compare the civ
            // layer against fixtures captured from the reference under Node.
            // Flipping this here changes the height field, so lithology,
            // biomes, carrying capacity, settlement placement, roads and sea
            // routes all move, and every one of those goldens stops being a
            // parity test. The owner's §7l ruling was to change the *shipped
            // generation*, not to delete the parity baseline; so the divergence
            // lives at the app boundary (`params.rs`'s `crater.physical_model`,
            // default on) and this stays the reference's own behaviour.
            crater: CraterParams {
                count: 100,
                age: 0.50,
                physical_model: false,
                surface_age_myr: cartalith_terrain::CRATER_SURFACE_AGE_MYR,
            },
            planet: PlanetParams { g: 1.0, rotation_hours: 24.0, axial_tilt_deg: 23.4 },
            climate: ClimateInputParams {
                lat_n: 55.0,
                lat_s: 5.0,
                equator_temp: 30.0,
                pole_temp: -25.0,
                lapse_rate: 6.5,
                albedo_k: 0.0,
                zonal_k: 0.5,
                wind_manual: false,
                wind_dir_deg: 0.0,
                press_k: 0.6,
                ocean_hum: 1.0,
                evap: 0.12,
                ocean: 1.0,
                rain_k: 1.0,
                rain_dep: 0.35,
                bulk_evap: true,
                w_iters: 70,
                // Matching JS's real defaults now (terrain wind deflection
                // is unconditional since v1.78; state.climate.currents
                // defaults true) -- both golden-verified
                // (golden_parity_deflect_flow.rs, golden_parity_ocean_current.rs,
                // golden_parity_weather.rs's own currents_case) as of
                // cartalith-native/docs/CHANGELOG.md, 2026-08-15.
                // golden_parity_carve.rs still assumes both off -- pinned
                // there explicitly rather than left to silently break.
                terrain_wind_deflection: true,
                currents: true,
                current_k: 1.0,
                // The reference's bilinear `bilC`: this is the goldens' parity
                // baseline. The app turns the B-spline on (Ruling CM,
                // `cartalith-godot`'s `params::defaults()`).
                rain_bspline: false,
            },
            stream: StreamParams { uplift: 0.0, k: 0.012, iters: 15, deposit: 0.3, climate_k: 0.5 },
            passes: ErosionPassParams::off(),
            world_structure: WorldStructureParams {
                enabled: false,
                continentality: 0.30,
                fragmentation: 0.50,
                tectonic_energy: 0.60,
                ocean_depth: 0.60,
                hotspot_density: 0.20,
            },
            // Every one of these is the reference's own default (see
            // `CivParams`), so a civ layer built from `defaults()` is
            // bit-identical to the one built before this struct existed.
            civ: CivParams {
                villages: false,
                metropolis: false,
                recovery_phase: 0,
                biome_k: false,
                factions: 6,
                seed_thresh: 0.42,
                seed_suppress_div: 22.0,
                fixed_counts: false,
                counts: [0; 5],
                garrison_exposure_scale: 1.0,
                // Ruling EU item 1: the reference has no trunk-merging pass.
                merge_ways: false,
                // Ruling EX: the reference has no river frontage term.
                river_front: false,
                // Ruling FF item 5: the reference rebuilds its river network.
                map_rivers: false,
                // Ruling FF item 6: the reference badges on the radius alone.
                harbour_box: false,
                // Ruling FI items 1 and 3: the reference does not nudge ports to the shore.
                port_shore: false,
                sea_lanes: false,
                // Ruling JZ: the reference's ports are the coastal towns only.
                river_ports: false,
                site_map_terms: false,
                junction_settlements: false,
                bank_sites: false,
                // Ruling FI item 2: the reference charges a crossing only above the flow threshold.
                map_crossings: false,
                // Ruling FK item 2: the reference badges ports within its own radius.
                port_reach: false,
                // F33: the reference names a merged stage for the survivor's biome.
                planner_dominant_biome: false,
                // Ruling IM: the reference's banded river factor and grid legs.
                jp_river_current_im: false,
                // Ruling IP: the reference's `JP_SHIPS`.
                jp_hull_table_io: false,
                // Ruling IP follow-up: the hold is weight of cargo, food and water only.
                jp_hull_pax_io: false,
                // Ruling KI: Ruling IO's reading of a carved bed's slope.
                jp_river_reading_ki: false,
                // Ruling FO item 1: the reference has no founding year.
                founding_year: false,
                // The reference's own default tech level for every faction (`traditionalAgrarian`, index 1).
                base_ag_tech: 1,
                // Ruling GK: MM-6 gives an unclaimed place of a faction world no garrison.
                loose_garrisons: false,
                // Ruling GO: the §7b territory, with no friction, snap or line.
                border_friction: 0.0,
                // F26 / Ruling GL: the reference has no city-states or spheres.
                city_states: false,
            },
            use_gpu: false,
            // Off: the streak spike's ablations are measurement-only; see
            // `StreakSpikeParams`.
            streak: StreakSpikeParams::default(),
        }
    }
}

/// Everything `generate_terrain` produces — the Rust equivalent of the JS
/// module globals `field`/`plateId`/`boundaryMask`/.../`flowField`/
/// `tempField`/`rainField`/`riverMask`/`riverFloor` a fresh `generate()`
/// call leaves behind. `channels`/`stream_order`/`river_mask`/
/// `river_floor` are `None` when `carve_rivers` is off — matching JS,
/// where `buildRiverNetwork` (and therefore any channel topology at all)
/// is never called anywhere in a default sync `generate()` except from
/// inside `carveRiverValleys`. `field`/`temperature`/`rainfall`/
/// `flow_discharge` reflect the state right after `carveRiverValleys`
/// when it ran, or right after the pre-carve `computeFlow(true)`/
/// `refreshClimate()` when it didn't — either way, the same fields
/// `generate()` itself leaves as current.
///
/// # Four grids that used to be here and are not
///
/// `flexure_field`, `heterogeneity_field`, `flow_area` and
/// `ChannelResult::slope` were retained on this struct and read by nothing
/// outside `generate_terrain` — 40.96 MiB a world at 2048 × 1311, resident
/// for the whole session and carried through every civilisation stage on
/// top of it. Each is still **computed**, still feeds the stage that needs
/// it (`compute_height` for the first two, the moisture correctors for
/// `flow_area`, the channel threshold for `slope`), and is dropped where
/// its last reader finishes. See `MEMORY_OPTIMIZATION_SCOPE.md` R2 for the
/// evidence each was dead, including which golden assertions went with
/// them and why that was judged safe.
pub struct WorldState {
    /// The sea level actually used for this generation — equal to
    /// `p.sea_level` unless `world_structure.enabled` re-anchored it
    /// (`apply_world_structure_sea_level`). Callers that classify land vs.
    /// ocean (a renderer, a land-fraction check) must use this, not
    /// `p.sea_level` directly.
    pub sea_level: f64,
    /// `Arc`, not a plain `Vec` — and so are `temperature`, `rainfall` and
    /// `flow_discharge` below. These four are the grids a background LOD
    /// worker needs a whole copy of (`cartalith_godot::lod_worker::
    /// SnapshotInputs`), and LOD-D6 reported the per-snapshot clone of them
    /// at **43.0 MB** at 2 048 × 1 311 — 10.74 MB each — against its own
    /// 60 MiB budget. A worker cannot borrow from the world, so the only way
    /// not to copy the bytes is for the world to hold them behind a refcount.
    /// Making the difference real was measured, at that same 2 684 928 cells,
    /// as a host-polled peak working set: **89 862 144 B** for four deep
    /// clones against **46 886 912 B** for four `Arc` clones, 5 runs each,
    /// spread under 0.01 MB.
    ///
    /// **Reads are unchanged**: `Arc<Vec<f32>>` derefs to `Vec<f32>` derefs
    /// to `[f32]`, so `&ws.field`, `ws.field[i]` and `ws.field.len()` all
    /// compile and mean exactly what they did. The four crates that only read
    /// these grids (`cartalith-civ`, `-hydrology`, `-terrain`, `-spatial`)
    /// needed no change at all.
    ///
    /// **Writes go through `Arc::make_mut`**, which clones only when a second
    /// holder exists — i.e. only when a sculpt, erode, undo or re-centre
    /// lands while an LOD snapshot is still alive. That case costs one copy
    /// of one grid, which is what the old code paid on every snapshot for all
    /// four. The mutating call sites are `erode_op`, `center_landmasses`,
    /// `recompute_stale` and `cartalith-godot`'s sculpt-commit and undo/redo.
    ///
    /// `Arc<[f32]>` was the other candidate and was rejected on two counts:
    /// it has no `make_mut`, so every one of those call sites would need
    /// interior mutability or a rebuild-and-replace; and it cannot be made
    /// from an existing `Vec<f32>` without copying it, so `generate_terrain`
    /// would pay a full copy of each grid to hand it over.
    pub field: Arc<Vec<f32>>,
    /// `u16`, not `usize`: `tect.plates` is clamped to `4..=40` at every
    /// entry point (`params.rs`'s `ParamSpec`, and the World-Structure
    /// override's own `.clamp(4, 40)`), and the import path's
    /// `pick_plate_seeds` caps at 40 too — so 8 B/cell held a number below
    /// 41. 2 B/cell is 15.36 MiB off both peak and resident at
    /// 2 048 × 1 311 (`MEMORY_OPTIMIZATION_SCOPE.md` R4). Index `plates[]`
    /// with `as usize` at the read.
    pub plate_id: Vec<u16>,
    pub boundary_mask: Vec<u8>,
    pub stress_field: Vec<f32>,
    /// **The second `Arc` group**, with `resistance_field`, `crust_field` and
    /// `volcanic_field` below — the four tectonic-substrate grids
    /// `cartalith_godot::lod_worker::LithoSource` needs, for the one call
    /// `LodSnapshot::build` makes to `cartalith_civ::build_lithology`. They
    /// were plain `Vec`s and were deep-cloned into every LOD snapshot, which
    /// [`WorldState::field`]'s own doc flagged as the next ~43 MB of the same
    /// shape it had just removed: four grids of 2 684 928 cells at 2 048 ×
    /// 1 311 is 10.74 MB each. Same reasoning, same `Arc<Vec<f32>>`, same
    /// rejection of `Arc<[f32]>` (no `make_mut`; `Arc::from(vec)` copies).
    ///
    /// **Transient rather than retained, and that is the only difference**
    /// from the four grids above: `LodSnapshot::build` drops the
    /// `LithoSource` as soon as the lithology is built, so this never showed
    /// up in `LodSnapshot::retained_bytes` — it was a peak, not a residency.
    /// The peak is what a small device runs out of.
    ///
    /// Reads are unchanged (`Deref`), and the one mutating site is
    /// `center_landmasses`, which goes through `Arc::make_mut`.
    pub age_field: Arc<Vec<f32>>,
    pub resistance_field: Arc<Vec<f32>>,
    /// `plateCrust()` (reference HTML line 3083): raw, unblurred per-cell
    /// plate base (`<0` = oceanic crust). Already computed internally as
    /// `base_raw` for orogeny/height, but not previously retained past
    /// `generate_terrain` -- added for `cartalith-civ`'s `buildLithology`
    /// port, which reads this exact same value (`currentLithology()`'s
    /// `crust` argument in the reference).
    ///
    /// `Arc` for the reason [`WorldState::age_field`] gives.
    pub crust_field: Arc<Vec<f32>>,
    /// `StressResult::boundary_type`/`shear_field` (`cartalith-terrain`):
    /// per-cell plate-boundary classification and shear magnitude. Already
    /// computed for T2+T3 orogeny (`tag_boundary_types`/`OrogenyParams::
    /// shear`) but not previously retained past `generate_terrain` --
    /// added for `cartalith-civ`'s `buildResourcePotentials` port (Phase 2
    /// milestone 5, `PHASE2_SCOPE.md`), the same `boundaryType`/
    /// `shearField` arguments the reference passes it.
    pub boundary_type: Vec<u8>,
    pub shear_field: Vec<f32>,
    /// `Arc` for the reason [`WorldState::age_field`] gives. Note this is
    /// also the one of the four that `cartalith_io::SaveFields` carries, so
    /// the save path takes an explicit `.as_ref().clone()` — a save is a
    /// serialisation, and it owns its bytes.
    pub volcanic_field: Arc<Vec<f32>>,
    pub impact_field: Vec<f32>,
    /// See [`WorldState::field`] for why these three are `Arc` too.
    pub temperature: Arc<Vec<f32>>,
    pub rainfall: Arc<Vec<f32>>,
    pub flow_discharge: Arc<Vec<f32>>,
    /// Whether `flow_discharge` and `channels` were routed over the
    /// depression-filled surface ([`WorldParams::integrate_drainage`]) — a
    /// property of *this world's* drainage, recorded so every consumer that
    /// rebuilds a receiver tree from `field` + `flow_discharge`
    /// (`cartalith_civ::fresh_river_network`) builds it over the same surface
    /// the discharge was accumulated on (`RC_ENGINE_CHANGES.md` §6g: "both
    /// trees need the same surface"). Read it from here, not from the live
    /// parameters, which may have moved since the world was made.
    pub integrated_drainage: bool,
    /// **The seed of the routing roughness this world's flow and channels
    /// were routed with** ([`WorldParams::rough_routing`], Ruling ER), or
    /// `None` for plain D8 -- every world before the ruling, every golden and
    /// every world generated with it off. Like
    /// [`Self::integrated_drainage`], a property of *this world's* drainage:
    /// a consumer that rebuilds a receiver tree from `field` and
    /// `flow_discharge` ([`routing_roughness_of`]) must use it to rebuild the
    /// same tree, whatever the live parameters say now.
    pub routing_roughness: Option<i64>,
    /// **Whether this world's filled depressions were tilted floor-first**
    /// ([`WorldParams::basin_routing`] with integrated drainage on:
    /// [`cartalith_hydrology::FillTilt::Floor`]), or breadth-first (`false`:
    /// every world before the change, every golden, and every world generated
    /// with it off). Like [`Self::routing_roughness`], a property of *this
    /// world's* drainage: a consumer that rebuilds a receiver tree from
    /// `field` ([`fill_tilt_of`]) must use it, whatever the live parameters
    /// say now.
    pub basin_routing: bool,
    /// **`ChannelResult::slope` is released before this is stored** and is
    /// an empty `Vec` here — see `generate_terrain`'s own note at the point
    /// it drops it (`MEMORY_OPTIMIZATION_SCOPE.md` R2). `recv` and `chan`
    /// are the two arrays every consumer in this workspace actually reads.
    pub channels: Option<ChannelResult>,
    pub stream_order: Option<Vec<i16>>,
    pub river_mask: Option<Vec<u8>>,
    pub river_floor: Option<Vec<f32>>,
    /// `GPU_LAYER_INTEGRATION_SCOPE.md` milestone 6: which of the GPU stages
    /// this file can push ([`GPU_PATH_KERNELS`]: `"plate_assignment"`,
    /// `"base_field_blur"`) actually ran on GPU this generation. Since Ruling
    /// EZ item 3 (2026-11-15) warp, stress, flexure, heterogeneity, flow and
    /// weather always run on the CPU and are never reported. Empty when `p.use_gpu` was `false`, or when every stage
    /// fell back to CPU (`HARDWARE_ACCELERATION.md` §27 -- GPU failure
    /// falls back silently in terms of *correctness*, but the caller can
    /// always tell which path actually ran by reading this).
    pub gpu_stages_used: Vec<String>,
    /// The GF-1 rock column (`GEOLOGY_FIRST_SCOPE.md` §2.5), or why there is
    /// none. With [`WorldParams::geology_processes`] on (GF-2), stream power
    /// reads it and rebound and deposition update `contact` and `regolith`
    /// (`GEOLOGY_FIRST_SCOPE.md` §4.1, §4.2, §4.9); the rock types themselves
    /// are never re-derived. Off (the app today), it is GF-1's inert column.
    pub geology: Geology,
    /// Every volcanic edifice the stampers placed, in placement order, with
    /// its setting, centre, radius, morphology and own age draw (VA-1,
    /// `VOLCANO_APPEARANCE_RESEARCH.md` §7, owner Ruling CW). `None` when the
    /// world has no record: generated with [`WorldParams::geology_model`] off
    /// (the trace that records it only runs with the column, the parity
    /// path), with no volcanoes, imported, or reopened from a save that
    /// carries no table (every save before 2026-10-24). Never an empty
    /// stand-in for "unknown": `Some(empty)` is not produced.
    ///
    /// Recording only: nothing in generation reads it, so `field` and
    /// `volcanic_field` are the same bytes with or without it (asserted by
    /// `tests/engine_it/volcano_record.rs`). The renderer reads it through
    /// `cartalith_terrain::volcano_attr::VolcanoIndex` for the Satellite
    /// relief look's volcano colours (VA-2..VA-4).
    pub volcanoes: Option<Arc<Vec<cartalith_terrain::PlacedEdifice>>>,
}

/// Why a world has no geology column. Each is a reason a reader shows; none
/// is a value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GeologyAbsent {
    /// Generated with [`WorldParams::geology_model`] off (the parity baseline).
    ModelOff,
    /// An imported heightmap (`import::infer_tectonics`). GF-1's scope asks
    /// for a single-layer import column; not built yet.
    Imported,
    /// Rebuilt from a saved substrate whose archive carries no usable geology
    /// set (`SAVEFILE_COMPAT.md` §8.4, `GEOLOGY_FIRST_SCOPE.md` §2.6): saved
    /// before the set existed (2026-10-18), re-saved by an older build (which
    /// carries the rasters but drops the `geology` member), or with the set
    /// damaged. A save that carries the set restores `Geology::Column`
    /// instead (`cartalith-godot`'s `geology_save.rs`).
    Restored,
}

impl GeologyAbsent {
    /// The user-facing string for a reader that shows "no geology column" —
    /// never a value, so never treat this as data to compute with.
    pub fn reason(self) -> &'static str {
        match self {
            GeologyAbsent::ModelOff => "geology model off for this world",
            GeologyAbsent::Imported => "imported heightmap: no rock column is built for imports yet",
            GeologyAbsent::Restored => {
                "opened from a save that carries no geology column (saved before the column was stored, re-saved by an older build, or with the column damaged)"
            }
        }
    }
}

/// [`WorldState::geology`]: the column, or the reason it is absent.
#[derive(Clone, Debug)]
pub enum Geology {
    Column(Box<cartalith_terrain::geology::GeologyColumn>),
    Absent(GeologyAbsent),
}

impl Geology {
    /// The column, read-only. `None` when absent (see [`Geology::absent_reason`]
    /// for why) -- never invents a column to fill the gap.
    pub fn column(&self) -> Option<&cartalith_terrain::geology::GeologyColumn> {
        match self {
            Geology::Column(c) => Some(c),
            Geology::Absent(_) => None,
        }
    }

    /// The column, writable -- GF-2's processes update `regolith` and
    /// `contact` in place (`GEOLOGY_FIRST_SCOPE.md` §4.2, §4.9). `None` when
    /// absent; never invents a column.
    pub fn column_mut(&mut self) -> Option<&mut cartalith_terrain::geology::GeologyColumn> {
        match self {
            Geology::Column(c) => Some(c),
            Geology::Absent(_) => None,
        }
    }

    /// The reader-facing reason string when there is no column, or `None`
    /// when there is one -- pairs with [`Geology::column`]/[`Geology::column_mut`]
    /// so a caller never has to guess which arm it is in.
    pub fn absent_reason(&self) -> Option<&'static str> {
        match self {
            Geology::Column(_) => None,
            Geology::Absent(a) => Some(a.reason()),
        }
    }
}

// -- CPU worker threads (owner ruling, `LARGE_ITEM_RULINGS.md` "CPU worker
// threads": "Call `ThreadPoolBuilder` at engine init with a count from
// settings; expose a `#[func]` to read and set it") --------------------------
//
// Rayon builds its global pool implicitly, at whatever
// `available_parallelism()` reports, the moment anything first calls
// `par_iter()`/`join()`/etc. `menus.gd`'s own "CPU worker threads" TODO named
// exactly that gap: "this port never calls ThreadPoolBuilder, so there is no
// `#[func]` to set it and no pool init to set it at." `ensure_thread_pool`
// below is that init; `generate_terrain_inner` calls it first, before any
// other work.
//
// **The global pool can be built exactly once per process**
// (`ThreadPoolBuilder::build_global`'s own doc: "this function may only be
// called once"). A rebuildable *scoped* pool installed only around
// `generate_terrain` was the alternative and was rejected: `render.rs`,
// `sample_bridge.rs` and `bake.rs` also run `par_iter()` outside
// `generate_terrain`'s own call graph, in files this lane does not own, and
// would keep reading the *un*configured global pool underneath a scoped one
// -- silently covering only part of the engine's parallel work is the exact
// "setter that silently does nothing" failure this exists to avoid, merely
// spread thinner and harder to notice. The global pool has no such gap:
// every `par_iter()` anywhere in the process reads it, by construction,
// forever after it is built.
//
// So `set_configured_thread_count` **records a preference, and applies it
// immediately only if it is the call that actually builds the pool** --
// otherwise it is inert until the next process launch, and says so. There is
// no live "rebuild" once anything has already used the pool.
// `thread_pool_active_count` is how a caller tells which state it is in,
// rather than being told a change landed when it did not.
//
// **The first version of that return value was wrong, measured false
// 2026-09-03**, and the shape of the mistake is worth keeping: it inferred
// "the pool is still unbuilt" from `ACTIVE_THREADS == 0`, but only
// `ensure_thread_pool` ever writes that counter, while *any* `par_iter()`
// anywhere in the process builds Rayon's global pool implicitly without
// passing through it -- `render.rs`, `sample_bridge.rs` and `bake.rs` all do,
// outside `generate_terrain`'s call graph. In a shell that had drawn
// anything, `set_configured_thread_count(2)` therefore found `ACTIVE_THREADS`
// still `0`, ran `build_global()` (which returned `Err`, discarded),
// changed nothing, and returned `true`. [`POOL_BUILT_FROM`] replaces that
// inference with what the build actually did.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Once;

/// `0` = "let Rayon pick its own default" -- the same number an untouched
/// process always ran at before this existed, and never a value SS2.5's own
/// "1 to the logical core count" range can produce, so it doubles safely as
/// the "nothing configured yet" sentinel the way `DccSettings.
/// gpu_vram_budget_gb`'s `0` = "no cap" does.
static CONFIGURED_THREADS: AtomicUsize = AtomicUsize::new(0);
/// The pool's real, already-built size -- `0` until [`ensure_thread_pool`]
/// has actually run once this process, never `0` after (Rayon guarantees a
/// built pool has at least one worker). Ground truth: what
/// [`configured_thread_count`] asks for and what is actually running can
/// disagree (see this section's own doc comment above), and this is the
/// other half of that pair, not a copy of it.
static ACTIVE_THREADS: AtomicUsize = AtomicUsize::new(0);
/// What [`ensure_thread_pool`]'s one build actually asked Rayon for -- the
/// [`CONFIGURED_THREADS`] value at that instant -- or `usize::MAX` for **"the
/// running pool is not ours"**, which is what `build_global()` returning
/// `Err` means: something else (any implicit `par_iter()`) had already built
/// the global pool, so nothing this crate asked for is in effect.
///
/// `usize::MAX` is safe as that marker because it is not a value any request
/// can carry: [`set_configured_thread_count`] clamps every request to
/// `0..=logical_core_count()` before storing it.
///
/// This is the third distinct number in this section and not a duplicate of
/// either: [`CONFIGURED_THREADS`] is what is wanted *next*,
/// [`ACTIVE_THREADS`] is how many workers are running, and this is what the
/// build was told to do -- the only one of the three that can answer "did my
/// request take effect" without inferring it.
static POOL_BUILT_FROM: AtomicUsize = AtomicUsize::new(usize::MAX);
static POOL_INIT: Once = Once::new();

/// Logical cores this machine reports -- the same `available_parallelism()`
/// call `cartalith_godot::render::recommended_quality_tier` already makes,
/// exposed here too because [`set_configured_thread_count`] needs it to
/// clamp into SS2.5's "1 to the logical core count" range, and a settings UI
/// needs it to lay out a ladder (its own quarter/half/all rungs) without a
/// second source for the same number.
#[must_use]
pub fn logical_core_count() -> usize {
    std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1)
}

/// The pool size "auto" builds with (2026-11-15, owner: *"Should provide a
/// base for the pad and other mobile devices"*; `PERFORMANCE_BENCHMARKS.md`
/// §12.6): **every core this process may be scheduled on**, whatever their
/// type. On Linux and Android that is the CPU list of `/proc/self/status`'s
/// `Cpus_allowed_list` (the cpuset the system put the process in) when it is
/// larger than [`logical_core_count`]; elsewhere, and whenever the file
/// cannot be read or parsed, it is [`logical_core_count`] unchanged.
///
/// Why the two differ: a Snapdragon kernel's core control parks cores while
/// the phone idles and `sched_getaffinity` leaves parked cores out, so the
/// OnePlus 6T's `available_parallelism()` reads 6 at process start although
/// its `Cpus_allowed_list` is `0-7` and all eight cores are online (read on
/// the device 2026-11-15); the kernel brings the parked cores back under
/// load. Measured there with this pass's code: 8 workers beat 6 by about 4 %
/// (§12.6), so the parked cores are worth having.
///
/// Why no per-core-type rule (big.LITTLE: the 6T's 4 x 1.77 GHz + 4 x 2.80
/// GHz, the Pad 3's 6 x 3.53 + 2 x 4.32): rayon's work stealing hands a slow
/// core fewer chunks, and the serial stages run on the calling thread, which
/// the scheduler moves to a fast core when it is busy (§12.4: the 6T's big
/// cores carried 77-78 % of the ticks). Must never return 0, and must never
/// exceed the allowed list: oversubscribing a cpuset only adds switching.
#[must_use]
pub fn auto_thread_count() -> usize {
    let seen = logical_core_count();
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        if let Some(n) = std::fs::read_to_string("/proc/self/status").ok().as_deref().and_then(cpus_allowed_count) {
            return n.max(seen);
        }
    }
    seen
}

/// The number of CPUs in a `/proc/<pid>/status` text's `Cpus_allowed_list`
/// line (proc(5): a comma-separated list of indices and `a-b` ranges, e.g.
/// `0-3,6,8-9`), or `None` when the line is missing, malformed or empty. Pure,
/// so it is tested on every platform.
fn cpus_allowed_count(status: &str) -> Option<usize> {
    let list = status.lines().find_map(|l| l.strip_prefix("Cpus_allowed_list:"))?.trim();
    let mut n = 0usize;
    for part in list.split(',') {
        let part = part.trim();
        let (a, b) = match part.split_once('-') {
            Some((a, b)) => (a.trim().parse::<usize>().ok()?, b.trim().parse::<usize>().ok()?),
            None => {
                let v = part.parse::<usize>().ok()?;
                (v, v)
            }
        };
        if b < a {
            return None;
        }
        n += b - a + 1;
    }
    (n > 0).then_some(n)
}

/// **Engine init.** Builds Rayon's global pool sized from
/// [`CONFIGURED_THREADS`] -- called at the top of `generate_terrain_inner`,
/// the one function every generation reaches, and of `cartalith_godot::
/// WorldGen::load_save` (a real top-level entry point that never calls
/// `generate_terrain` -- loading replaces the world by decoding a save
/// instead of generating one, but can still reach `par_iter()` downstream,
/// e.g. via a texture rebuild, so it needs this too). `pub` so any other
/// entry point this crate does not know about can call it defensively;
/// idempotent by construction (`Once`), so doing so always costs at most one
/// atomic check. A second call, from any thread, does nothing, and a
/// concurrent first call from another thread blocks on this one rather than
/// racing it.
pub fn ensure_thread_pool() {
    POOL_INIT.call_once(|| {
        let want = CONFIGURED_THREADS.load(Ordering::Relaxed);
        let mut b = rayon::ThreadPoolBuilder::new();
        if want > 0 {
            b = b.num_threads(want);
        } else if std::env::var_os("RAYON_NUM_THREADS").is_none() {
            // "Auto": every core the process may run on, not the count
            // `available_parallelism()` happens to see at this instant
            // ([`auto_thread_count`]). `RAYON_NUM_THREADS`, when set, still
            // wins, as it does for Rayon's own default.
            b = b.num_threads(auto_thread_count());
        }
        // `Err` whenever the global pool already exists -- which is the
        // ordinary case in the Godot shell, not an exotic one: an implicit
        // `par_iter()` in `render.rs`/`sample_bridge.rs`/`bake.rs` builds it
        // at Rayon's own default long before any settings row is opened. The
        // `Result` **is** needed, and discarding it is what let
        // `set_configured_thread_count` claim a count it never applied.
        POOL_BUILT_FROM
            .store(if b.build_global().is_ok() { want } else { usize::MAX }, Ordering::Relaxed);
        ACTIVE_THREADS.store(rayon::current_num_threads(), Ordering::Relaxed);
    });
}

/// The preference [`ensure_thread_pool`] will build with, or already built
/// with -- `0` for "follow Rayon's own default". Exactly what was last
/// stored by [`set_configured_thread_count`], which does the clamping; this
/// does not re-clamp, so it always answers what that call actually set.
#[must_use]
pub fn configured_thread_count() -> usize {
    CONFIGURED_THREADS.load(Ordering::Relaxed)
}

/// Record the preferred worker count, clamped to `0..=logical_core_count()`
/// (`0` = auto). The preference is **always** stored, whatever the return
/// value: a caller persisting it for the next launch reads
/// [`configured_thread_count`] back and gets exactly what it asked for.
///
/// Returns whether **the pool this process is actually running is the one
/// this request asked for** -- `true` only when this call built it (or an
/// earlier call built it from the identical request), `false` when anything
/// else got there first, including the implicit build any `par_iter()`
/// performs. `false` therefore means "recorded; takes effect at next start",
/// and it is the honest answer in every already-warm process. See this
/// section's own doc comment above for why a live rebuild is not offered, and
/// for the measured false-`true` this replaces.
pub fn set_configured_thread_count(threads: usize) -> bool {
    let clamped = if threads == 0 { 0 } else { threads.min(logical_core_count()) };
    CONFIGURED_THREADS.store(clamped, Ordering::Relaxed);
    ensure_thread_pool();
    // Not `ACTIVE_THREADS == clamped`, which would answer `true` for a
    // request that merely *coincides* with a pool somebody else built, and
    // could not describe `0` (auto) at all.
    POOL_BUILT_FROM.load(Ordering::Relaxed) == clamped
}

/// What Rayon's global pool is **actually** running with this process --
/// `0` before [`ensure_thread_pool`] has run for the first time (no
/// generation and no [`set_configured_thread_count`] call yet this process),
/// never `0` after.
#[must_use]
pub fn thread_pool_active_count() -> usize {
    ACTIVE_THREADS.load(Ordering::Relaxed)
}

/// `compute_stress` with every per-cell part on `gpu` (`OUTSTANDING_WORK.md`
/// §2.6): the boundary loop as `gpu_stress.wgsl`'s gather over a per-plate-pair
/// table of the CPU's own `stress_edge`, then both blurs on the existing
/// `gauss_blur_grid_gpu_with`, then the CPU's own `normalize_by_abs_max`.
/// Same arguments as `compute_stress`; `None` at any GPU step, and the caller
/// runs the CPU function instead.
///
/// Mask and type are bit-identical to the CPU's; the two fields are
/// principled-equivalent, held to `STRESS_GPU_TOL` in this file's tests.
///
/// **Not on the generation path** since Ruling EZ item 3 (2026-11-15,
/// [`GPU_PATH_KERNELS`]): the same on every device measured, but slower than
/// `compute_stress` on the 6T. Kept, test-only, so `gpu_divergence_bench` can
/// re-measure it on a new device (the rule is a measurement, and the Pad 3
/// has not been measured) and so its kernel's tests keep it honest.
#[cfg(test)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn compute_stress_gpu(
    gpu: &cartalith_gpu::GpuDevice,
    gw: usize,
    gh: usize,
    world: bool,
    plate_id: &[u16],
    plates: &[cartalith_terrain::Plate],
    vel: f64,
    blur_r: f64,
) -> Option<cartalith_terrain::StressResult> {
    use cartalith_terrain::{normalize_by_abs_max, stress_edge};
    let pairs: Vec<_> = plates.iter().flat_map(|a| plates.iter().map(move |b| stress_edge(a, b, vel))).collect();
    let g = cartalith_gpu::stress_gather_grid_gpu_with(gpu, gw as u32, gh as u32, world, plate_id, &pairs)?;
    let blur = |f: &[f32]| cartalith_gpu::gauss_blur_grid_gpu_with(gpu, f, blur_r, gw as u32, gh as u32, world);
    let mut stress_field = blur(&g.raw)?;
    let mut shear_field = blur(&g.raw_s)?;
    normalize_by_abs_max(&mut stress_field);
    normalize_by_abs_max(&mut shear_field);
    Some(cartalith_terrain::StressResult {
        boundary_mask: g.boundary_mask,
        boundary_type: g.boundary_type,
        stress_field,
        shear_field,
    })
}

/// `compute_flexure` with its blur on `gpu`: mask the stress field by the
/// boundary, blur it at `blur_r * 3` with `gauss_blur_grid_gpu_with` (the
/// base-field blur's kernel), then max-normalise on the CPU exactly as
/// `compute_flexure` does (a cheap reduction, not worth its own kernel).
/// `None` when the dispatch fails; the caller then runs `compute_flexure`.
/// Not on the generation path since Ruling EZ item 3 ([`GPU_PATH_KERNELS`]:
/// slower than the CPU on the 6T); test-only, for `gpu_divergence_bench`.
///
/// Must never: normalise differently from `compute_flexure` (`1e-6` floor,
/// f64 maximum of the absolute value), or the GPU path's flexure would move
/// for a reason that is not the blur.
#[cfg(test)]
pub(crate) fn flexure_gpu(
    gpu: &cartalith_gpu::GpuDevice,
    gw: usize,
    gh: usize,
    world: bool,
    stress: &cartalith_terrain::StressResult,
    blur_r: f64,
) -> Option<Vec<f32>> {
    let mut raw = vec![0f32; gw * gh];
    for (r, (&mask, &sv)) in raw.iter_mut().zip(stress.boundary_mask.iter().zip(stress.stress_field.iter())) {
        if mask != 0 {
            *r = sv;
        }
    }
    let broad = cartalith_gpu::gauss_blur_grid_gpu_with(gpu, &raw, blur_r * 3.0, gw as u32, gh as u32, world)?;
    let mut mx = 1e-6f64;
    for &v in &broad {
        let v = (v as f64).abs();
        if v > mx {
            mx = v;
        }
    }
    Some(broad.iter().map(|&v| (v as f64 / mx) as f32).collect())
}

/// GF-2's switch point inside `generate_terrain_inner` (`GEOLOGY_FIRST_SCOPE.md`
/// §4.1, §4.2, §4.9; owner Rulings BH and BJ): each landform call site goes
/// through one of these methods, which take the rock-reading form when `on`
/// and the legacy call **verbatim** otherwise.
///
/// Why one gate for every site: §6.1 ships the model behind
/// `WorldParams::geology_model`, and GF-2's processes behind
/// `WorldParams::geology_processes` (off at both boundaries until §5.6's bars
/// pass). The parity path and today's app worlds must stay bit-identical by
/// control flow: with `on` false every method is exactly the pre-GF-2
/// statement it replaced.
///
/// Must never be `on` without a column (the constructor derives `on` from
/// the column's presence), and must never make a process read rock that its
/// milestone has not reached. The carve strips regolith, and since GF-6 its
/// half-widths read rock behind their own switch ([`RockContext::carve_widths`]).
/// The coastal and glacial passes read rock since GF-4
/// ([`RockContext::coastal`], [`RockContext::glacial`]; Ruling CH).
struct RockContext {
    on: bool,
    /// §4.1's rock contrast `c`: `tect.resist`, repurposed (§9 Q5's default).
    contrast: f64,
    /// §2.5's `R_EXPOSE` (5 m) in normalised units for this world.
    r_expose: f32,
    /// GF-7's clock (§4.12), built with the same `on` as this context, so it
    /// scales nothing while the processes are gated off. Every count call
    /// site reads it; at τ = 1 each returns today's expression.
    clock: geo_clock::GeoClock,
    /// The world's top for the glacial and coastal kernels' clamps
    /// (`glacial_kernel_to`, `coastal_process_to`): exactly 1.0, the
    /// reference's clip, unless the world was generated under owner Ruling DB
    /// item 3's higher ceiling (`TectonicParams::high_ceiling`).
    top: f32,
}

impl RockContext {
    /// Stream power: `stream_power_kernel_rock` (κ lookup, in-loop contact
    /// switch) when on, then §4.9's caller-side regolith rule on the call's
    /// net change (gains are deposit, losses strip regolith first); the
    /// legacy kernel otherwise.
    #[allow(clippy::too_many_arguments)]
    fn stream_power(
        &self,
        geology: &mut Geology,
        field: &mut [f32],
        stress: &[f32],
        resistance: &[f32],
        rain: &[f32],
        gw: usize,
        gh: usize,
        sp: &StreamPowerParams,
    ) {
        match geology.column_mut().filter(|_| self.on) {
            Some(column) => {
                let before = field.to_vec();
                cartalith_erosion::stream_power_kernel_rock(
                    field,
                    stress,
                    rain,
                    gw,
                    gh,
                    sp,
                    &mut cartalith_erosion::StreamPowerRock { column, contrast: self.contrast, r_expose: self.r_expose },
                );
                cartalith_erosion::account_regolith(column, &before, field, true);
            }
            None => stream_power_kernel(field, stress, resistance, rain, gw, gh, sp),
        }
    }

    /// Isostatic rebound; when on, the contact rises by the same increment
    /// (§4.2, `cartalith_erosion::lift_column`).
    #[allow(clippy::too_many_arguments)]
    fn rebound(&self, geology: &mut Geology, field: &mut [f32], pre: &[f32], gw: usize, gh: usize, blur_r: f64, world: bool) {
        match geology.column_mut().filter(|_| self.on) {
            Some(column) => {
                let before = field.to_vec();
                isostatic_rebound(field, pre, gw, gh, blur_r, world);
                cartalith_erosion::lift_column(column, &before, field);
            }
            None => isostatic_rebound(field, pre, gw, gh, blur_r, world),
        }
    }

    /// GF-3 (`GEOLOGY_FIRST_SCOPE.md` §4.3, §3.1): the threshold hillslope
    /// stage, `cartalith_erosion::threshold_hillslope` for
    /// `THRESHOLD_HILLSLOPE_PASSES` passes (scaled linearly by GF-7's clock
    /// when it acts, §4.12), then §4.9's caller-side regolith
    /// rule on the stage's net change: the talus a cell receives becomes
    /// regolith (§4.3: "the moved mass becomes regolith where it lands"), and
    /// what it sheds strips its regolith before its bedrock.
    ///
    /// Why it is a stage only when on: it is new to generation (§1.3: thermal
    /// erosion "is not in generation at all" today), so off there is **no
    /// statement** to keep verbatim -- the method returns without touching
    /// `field`, and the parity path and the app's gated-off world are
    /// bit-identical by control flow.
    ///
    /// Must never be followed by `isostatic_rebound`: the stage moves mass
    /// downslope within a few cells, and rebound is one-sided (it counts only
    /// net removal), so it would lift every shedding cell and ignore the
    /// cells that received the same mass -- uplift from a process that
    /// removed nothing from the column.
    #[allow(clippy::too_many_arguments)]
    fn threshold_hillslope(
        &self,
        geology: &mut Geology,
        field: &mut [f32],
        gw: usize,
        gh: usize,
        world: bool,
        map_width_km: f64,
        sea_level: f64,
        peak_m: f64,
    ) {
        let Some(column) = geology.column_mut().filter(|_| self.on) else {
            return;
        };
        let before = field.to_vec();
        cartalith_erosion::threshold_hillslope(
            field,
            gw,
            gh,
            self.clock.hillslope_passes(cartalith_erosion::THRESHOLD_HILLSLOPE_PASSES).n,
            world,
            &cartalith_erosion::ThresholdHillslope {
                column: &*column,
                r_expose: self.r_expose,
                // §4.3: `cell_m = map_width_km·1000/gw`.
                cell_m: map_width_km * 1000.0 / gw as f64,
                sea: sea_level,
                peak_m,
            },
        );
        cartalith_erosion::account_regolith(column, &before, field, true);
    }

    /// GF-4 (`GEOLOGY_FIRST_SCOPE.md` §4.5, §4.9): the coastal pass. When on,
    /// `coastal_process_rock` (wave cut, debris and estuary cut each times
    /// the cutting cell's `ρ(exposed)^c`), then §4.9's caller-side rule on
    /// the call's net change: the debris and the marsh's accretion become
    /// regolith, and the cut strips regolith before bedrock. Off, the legacy
    /// `coastal_process` verbatim, so a world with the processes off is the
    /// pre-GF-4 pass by control flow.
    ///
    /// Must never be followed by `isostatic_rebound`: the reference's
    /// `coastalProcess` has no `eroFinish` rebound (only glacial does), and
    /// the debris it moves stays on the grid.
    #[allow(clippy::too_many_arguments)]
    fn coastal(
        &self,
        geology: &mut Geology,
        field: &mut [f32],
        flow: &[f32],
        gw: usize,
        gh: usize,
        sea_level: f64,
        world: bool,
        g: f64,
        cp: &CoastalParams,
    ) {
        match geology.column_mut().filter(|_| self.on) {
            Some(column) => {
                let before = field.to_vec();
                cartalith_erosion::coastal_process_to(
                    field,
                    flow,
                    gw,
                    gh,
                    sea_level,
                    world,
                    g,
                    cp,
                    Some(&cartalith_erosion::PassRock { column: &*column, contrast: self.contrast, r_expose: self.r_expose }),
                    self.top,
                );
                cartalith_erosion::account_regolith(column, &before, field, true);
            }
            None => cartalith_erosion::coastal_process_to(field, flow, gw, gh, sea_level, world, g, cp, None, self.top),
        }
    }

    /// The glacial pass with its tail, as the passes block ran it before
    /// GF-4: the kernel, §4.9's strip (lowering takes regolith first), the
    /// reference's `eroFinish` isostatic rebound (glacial is the one pass the
    /// reference follows with one; the column rises with it when on), and
    /// `dynamic_lithology`'s resistance update.
    ///
    /// When on (GF-4, Ruling CH; `GEOLOGY_FIRST_SCOPE.md` §4.4) the kernel is
    /// `glacial_kernel_rock`: every lowering term times the exposed rock's
    /// `γ^c`. Off, `glacial_kernel` verbatim and the strip is skipped, so a
    /// world with the processes off (the app, the parity path) runs the
    /// pre-GF-4 statements by control flow.
    #[allow(clippy::too_many_arguments)]
    fn glacial(
        &self,
        geology: &mut Geology,
        resistance: &mut [f32],
        field: &mut Vec<f32>,
        temperature: &[f32],
        gw: usize,
        gh: usize,
        sea_level: f64,
        world: bool,
        p: &WorldParams,
    ) {
        let q = &p.passes;
        let gp = GlacialParams {
            kg: q.glacial_kg,
            mg: q.glacial_mg,
            snowline: q.glacial_snowline,
            u_factor: q.glacial_u_factor,
            // Saturating in τ when GF-7's clock acts (§4.12).
            passes: self.clock.glacial_passes(q.glacial_passes).n,
            g: p.planet.g,
            sea: sea_level,
            world,
        };
        let pre = field.clone();
        let rock_of = |column| cartalith_erosion::PassRock { column, contrast: self.contrast, r_expose: self.r_expose };
        if q.glacial_ela {
            // Ruling IQ item 1: one snowline height per row, the latitude's
            // equilibrium-line altitude in metres taken into field units at
            // this world's own `peak_m` (the climate's `metersPerUnit`).
            let rows = glacial_ela_rows(gh, world, sea_level, p);
            let rock = geology.column().filter(|_| self.on).map(rock_of);
            cartalith_erosion::glacial_kernel_rows(field, temperature, gw, gh, &gp, rock.as_ref(), self.top, &rows);
        } else {
            match geology.column().filter(|_| self.on) {
                Some(column) => cartalith_erosion::glacial_kernel_to(field, temperature, gw, gh, &gp, Some(&rock_of(column)), self.top),
                None => cartalith_erosion::glacial_kernel_to(field, temperature, gw, gh, &gp, None, self.top),
            }
        }
        // GF-2 (§4.9): glacial lowering strips regolith first.
        self.strip(geology, Some(&pre), field);
        self.rebound(geology, field, &pre, gw, gh, p.tect.blur_r, world);
        if p.tect.dynamic_lithology {
            recompute_resistance_after_erosion(resistance, &pre, field, 6.0);
        }
    }

    /// GF-5 (`GEOLOGY_FIRST_SCOPE.md` §4.6, §4.12's karst row): the karst
    /// dissolution pass, `cartalith_erosion::karst::karst_dissolution` with
    /// `k_k = KARST_DEPTH_M` in this world's normalised units times GF-7's
    /// τ (`GeoClock::karst_budget_factor`, exactly 1 at τ = 1), then §4.9's
    /// caller-side rule (the lowering strips regolith before bedrock).
    ///
    /// `karst` is GF-5's switch, [`WorldParams::geology_karst`]. Since Ruling
    /// IR item 3 (2026-12-01) it acts on its own whenever the world has a rock
    /// column, NOT only with this context `on` (`geology_processes`): the
    /// 2026-11-30 re-measure found karst passing its own bars while the
    /// processes fail theirs. It must never be re-gated on `on`. With the
    /// processes off the clock is off too, so τ scales nothing (factor 1).
    /// Off it returns without touching `field`, so every world without the
    /// switch is the pre-GF-5 world by control flow. `sea` is the world's sea level (land is `field > sea`).
    ///
    /// Must never be followed by `isostatic_rebound`: no source here says
    /// solution loss should rebound, and the reference's `eroFinish` rebound
    /// belongs to glacial alone (a labelled judgement, as GF-3 made for the
    /// threshold hillslope).
    #[allow(clippy::too_many_arguments)]
    fn karst(&self, karst: bool, geology: &mut Geology, field: &mut [f32], rain: &[f32], sea: f64, peak_m: f64) {
        let Some(column) = geology.column_mut().filter(|_| karst) else {
            return;
        };
        let before = field.to_vec();
        let depth = cartalith_terrain::geology::m_to_norm(cartalith_erosion::karst::KARST_DEPTH_M, sea, peak_m)
            * self.clock.karst_budget_factor();
        cartalith_erosion::karst::karst_dissolution(
            field,
            rain,
            depth,
            &cartalith_erosion::karst::KarstRock { column: &*column, r_expose: self.r_expose, sea },
        );
        cartalith_erosion::account_regolith(column, &before, field, false);
    }

    /// GF-5 (§4.6): the rain the channel network's flow accumulation seeds
    /// with. With `karst` (GF-5's switch) on and a rock column present
    /// (Ruling IR item 3: not gated on this context's `on`),
    /// `rain·(1 − φ·P(exposed))` (`cartalith_erosion::karst::effective_runoff`,
    /// φ = `PERMEABLE_RUNOFF_LOSS`) on this surface; otherwise `rain`
    /// itself, borrowed, so the off path costs nothing and seeds exactly as
    /// before.
    fn runoff<'a>(&self, karst: bool, geology: &Geology, field: &[f32], rain: &'a [f32], sea: f64) -> std::borrow::Cow<'a, [f32]> {
        match geology.column().filter(|_| karst) {
            Some(column) => std::borrow::Cow::Owned(cartalith_erosion::karst::effective_runoff(
                field,
                rain,
                cartalith_erosion::karst::PERMEABLE_RUNOFF_LOSS,
                &cartalith_erosion::karst::KarstRock { column, r_expose: self.r_expose, sea },
            )),
            None => std::borrow::Cow::Borrowed(rain),
        }
    }

    /// GF-6 (§4.7): multiplies each run's carve half-width by `ω(run)`
    /// (`cartalith_erosion::carve_width::scale_half_widths`), reading the
    /// exposed rock on `field`, the surface the carve is handed. `carve` is
    /// GF-6's switch, [`WorldParams::geology_carve`]; since Ruling IR item 3
    /// (2026-12-01) it acts on its own whenever the world has a rock column,
    /// not only with this context `on`, and must never be re-gated on it. Off
    /// it returns without touching `half_ws`,
    /// so every world without the switch is the pre-GF-6 world by control flow.
    #[allow(clippy::too_many_arguments)]
    fn carve_widths(&self, carve: bool, geology: &Geology, field: &[f32], gw: usize, gh: usize, sea: f64, polys: &[Vec<(f64, f64)>], half_ws: &mut [f64]) {
        let Some(column) = geology.column().filter(|_| carve) else {
            return;
        };
        cartalith_erosion::carve_width::scale_half_widths(polys, half_ws, column, field, gw, gh, sea, self.r_expose);
    }

    /// A lowering process that does not read rock: strip regolith first
    /// (§4.9). `before` is `None` exactly when off (the caller skips the
    /// snapshot then), so off costs nothing.
    fn strip(&self, geology: &mut Geology, before: Option<&[f32]>, after: &[f32]) {
        if let (Some(column), Some(before)) = (geology.column_mut().filter(|_| self.on), before) {
            cartalith_erosion::account_regolith(column, before, after, false);
        }
    }

    /// A depositing process (sediment routing): gains become regolith,
    /// losses strip it (§4.9).
    fn deposit(&self, geology: &mut Geology, before: Option<&[f32]>, after: &[f32]) {
        if let (Some(column), Some(before)) = (geology.column_mut().filter(|_| self.on), before) {
            cartalith_erosion::account_regolith(column, before, after, true);
        }
    }
}

/// Runs the full ported pipeline once, from a seed to (when
/// `p.carve_rivers`, the JS default) carved river valleys. See the module
/// doc comment for the exact JS functions this mirrors and what's
/// deliberately not reproduced yet.
pub fn generate_terrain(p: &WorldParams) -> WorldState {
    generate_terrain_inner(p, false)
}

/// **Ruling IH's measurement instrument**: the orogen belt weight `generate_terrain(p)` builds
/// (`cartalith_terrain::orogen::belt_weight` over `compute_height`'s uplift term `t`, exactly as the
/// orogen relief stage forms it) and, under `hypsometry_earth`, protects from the height remap. It
/// re-runs the tectonic substrate, so it is for harnesses (`peak_refit_harness`'s plateau measure),
/// never the generation path. Empty when `tect.orogen_relief` is off (generation then builds no belt).
/// It must never differ from the belt generation uses: both read the same substrate function.
#[must_use]
pub fn orogen_belt_weight(p: &WorldParams) -> Vec<f32> {
    if !p.tect.orogen_relief {
        return Vec::new();
    }
    ensure_thread_pool();
    let (tect_plates, tect_vel, _) = world_structure_derived(p);
    let cf = p.world_structure.enabled.then(|| {
        generate_continentality_field(p.gw, p.gh, p.world, p.tect.seed, p.world_structure.continentality, p.world_structure.fragmentation)
    });
    let ws_arg = cf.as_ref().map(|cf| WorldStructure { ocean_depth: p.world_structure.ocean_depth, continental_field: cf.as_slice() });
    let gpu_set = open_gpu_set(p);
    let mut unused = Vec::new();
    let s = tectonic_substrate(p, tect_plates, tect_vel, ws_arg, p.map_width_km, gpu_set.as_ref(), &mut unused);
    let t: Vec<f32> = match s.oro.as_deref() {
        Some(o) => o.iter().zip(&s.stress.stress_field).map(|(&o, &st)| (o as f64 + (st as f64).min(0.0)) as f32).collect(),
        None => s.stress.stress_field.clone(),
    };
    let tune = cartalith_terrain::orogen::OrogenTuning::default();
    let r = (tune.belt_km / (p.map_width_km / p.gw as f64)).round().max(0.0) as i64;
    cartalith_terrain::orogen::belt_weight(&t, p.gw, p.gh, r, p.world, &tune)
}

/// **LB-4's measurement instrument**: BR-2's zone per cell ([`cartalith_terrain::belt::zone`]) as
/// `generate_terrain(p)` draws it and `build_geology` reads it, or `None` where no belt was drawn (`tect.belt_zones`
/// off, no planet frame, Ruling KF's gate shut, a Classic world). It re-runs the tectonic substrate, so it is for
/// harnesses (`mrb_belts`' LB-B5 dumps), never the generation path, and it must never differ from the zones generation
/// uses: both read the same substrate function.
#[must_use]
pub fn belt_zone_map(p: &WorldParams) -> Option<Vec<u8>> {
    ensure_thread_pool();
    let (tect_plates, tect_vel, _) = world_structure_derived(p);
    let cf = p.world_structure.enabled.then(|| {
        generate_continentality_field(p.gw, p.gh, p.world, p.tect.seed, p.world_structure.continentality, p.world_structure.fragmentation)
    });
    let ws_arg = cf.as_ref().map(|cf| WorldStructure { ocean_depth: p.world_structure.ocean_depth, continental_field: cf.as_slice() });
    let gpu_set = open_gpu_set(p);
    let mut unused = Vec::new();
    tectonic_substrate(p, tect_plates, tect_vel, ws_arg, p.map_width_km, gpu_set.as_ref(), &mut unused).belt_rock.map(|(zone, _, _)| zone)
}

/// **What the causal belt's stage 3 wrote** (CB-2 and CB-3 of `MOUNTAIN_BELT_REALISM_STUDY.md` section 11, under
/// `tect.belt_causal`): the instrument [`belt_envelope`] returns, so a harness or a test reads each input of the join
/// rather than inferring it from the finished field. Never kept by generation: `generate_terrain_inner` reads only
/// whether it exists (to skip the old remap site) and drops it as soon as the substrate returns.
#[derive(Debug, Clone)]
pub struct BeltEnvelope {
    /// The envelope `E`, metres per cell (`belt::Belt::uplift` over its `t_scale`).
    pub env_m: Vec<f32>,
    /// Each margin as drawn ([`cartalith_terrain::belt::MarginLine`]).
    pub lines: Vec<cartalith_terrain::belt::MarginLine>,
    /// `S0`, `compute_height`'s field without the belt, in its own units (before normalisation).
    pub raw0: Vec<f32>,
    /// The ground under the envelope in the same units: `S0` with the stamps under the drawn zones taken off
    /// (`belt::ground_under`). Equal to [`Self::raw0`] farther than the zone blur's reach from every drawn zone.
    pub under: Vec<f32>,
    /// `L`, the ground after the levelling (`belt::ground_field`, then [`level_land`]), in the field's normalised units.
    pub ground: Vec<f32>,
    /// The sea level solved on `S0` (`belt::ground_field`), in the field's units: the level the ground was levelled
    /// against. The world solves its own again after the volcanoes, as before CB-3 (study section 11.8's fallback).
    pub sea: f64,
    /// CB-4: Ruling KF's gate was shut and the margins were drawn as the front tier (`belt::Causal::front`); false where
    /// the gate was open or the map is the planet, and the margins were drawn whole.
    pub front: bool,
    /// CB-4b: the island arcs' edifices (`belt::Belt::arc`); empty off the front tier.
    pub arc: cartalith_terrain::belt::Arcs,
    /// CB-4b: how many ocean-ocean margin stamps ([`cartalith_terrain::btype::ARC_OO`] polylines) are left in the stamped
    /// field `S0` is built from, counted after [`belt_replaces_stamp`] took the belt's own off: 0 at the front tier, which
    /// draws the island arc itself, and the margin's own at the full tier. Lets a test see the call in
    /// [`tectonic_substrate`], not only the rule.
    pub arc_stamps: usize,
    /// CB-6 (study section 11.10, round 4): stage 5's record ([`cartalith_terrain::belt::structure::Structure`]): the
    /// whalebacks in metres and their axes in planet km (both empty with `tect.belt_folds` off). Its `field`, stage 5's
    /// surface in the field's units, is filled by [`belt_envelope`] only; generation takes it as the substrate's field
    /// and leaves this one empty, so no second copy of the map is held.
    pub structure: cartalith_terrain::belt::structure::Structure,
    /// CB-8 (study section 11.10, "CB-8's build specification, rock-free", row D5): how far each cell rose with the
    /// belt, in the field's units ([`cartalith_terrain::belt::dissect::rise`]): stage 5 with the folds left out, less the
    /// belt-free ground. What the erosion lifts back over its run, so the folds stand from the start. Empty where the
    /// relief stage is off (`tect.orogen_relief`), which is the only place CB-8 runs.
    pub rise: Vec<f32>,
    /// CB-7 (`tect.belt_rock`; study section 11.11): stage 6, the bed stack intersected with stage 5's surface, with the
    /// stage-6 column off its ground that CB-8's rock read takes ([`cartalith_terrain::geology::beds::BeltBeds`]).
    /// `None` with the switch off, the folds off, or the relief stage off.
    pub beds: Option<cartalith_terrain::geology::beds::BeltBeds>,
}

/// **CB-2's and CB-3's measurement instrument**: stage 3 of the causal belt ([`BeltEnvelope`]: the envelope `E` in
/// metres, each margin as drawn, `S0`, the ground, the levelled ground and the sea level), as `generate_terrain(p)`
/// joins them, or `None` where no causal belt was drawn (`tect.belt_causal` or `tect.belt_zones` off, no planet frame, a
/// Classic world). Ruling KF's gate shut is no longer one of them since CB-4: the map draws the front tier ([`BeltEnvelope::front`]). Like [`belt_zone_map`] it re-runs the tectonic substrate, so it is for
/// harnesses (`mrb_belts`' CB-2 lines and dumps) and tests, never the generation path, and it reads the same substrate
/// function generation does.
#[must_use]
pub fn belt_envelope(p: &WorldParams) -> Option<BeltEnvelope> {
    ensure_thread_pool();
    let (tect_plates, tect_vel, _) = world_structure_derived(p);
    let cf = p.world_structure.enabled.then(|| {
        generate_continentality_field(p.gw, p.gh, p.world, p.tect.seed, p.world_structure.continentality, p.world_structure.fragmentation)
    });
    let ws_arg = cf.as_ref().map(|cf| WorldStructure { ocean_depth: p.world_structure.ocean_depth, continental_field: cf.as_slice() });
    let gpu_set = open_gpu_set(p);
    let mut unused = Vec::new();
    let Substrate { field, belt_env, .. } = tectonic_substrate(p, tect_plates, tect_vel, ws_arg, p.map_width_km, gpu_set.as_ref(), &mut unused);
    // CB-6: stage 5's surface, the substrate's own field.
    belt_env.map(|mut b| {
        b.structure.field = field;
        b
    })
}


/// `deriveFromWorldStructure()` (reference HTML lines 2528-2538): once a
/// World-Structure archetype is active, plates/velocity/volcano count are
/// ALWAYS the archetype-derived values, not independently configurable --
/// `(tect_plates, tect_vel, volc_count)`, replacing `p.tect.plates`/
/// `p.tect.vel`/`p.volc.count` wherever World Structure is enabled.
///
/// A function (it was inline in `generate_terrain_inner`) so the New World
/// preview (`preview::land_mask`) derives the plate count exactly as
/// generation does. Must stay the one place this derivation is written.
pub(crate) fn world_structure_derived(p: &WorldParams) -> (usize, f64, i32) {
    if p.world_structure.enabled && !p.ws_tect_editable {
        let ws = &p.world_structure;
        let plates = (js_round(4.0 + ws.fragmentation * 24.0) as usize).clamp(4, 40);
        let vel = ws.tectonic_energy * 2.0;
        let volc_count = js_round(ws.hotspot_density * 60.0) as i32;
        (plates, vel, volc_count)
    } else {
        (p.tect.plates, p.tect.vel, p.volc.count)
    }
}

// ---- F29 / Ruling GL: peak altitude from tectonics --------------------------------------
//
// Real orogens, the anchors the law below is fitted to (heights recalled from the standard
// sources, to be confirmed; convergence rates likewise): Himalaya 8 849 m (Everest) at the
// India-Eurasia rate of about 4-5 cm/yr (Molnar & Tapponnier 1975, Science 189; Patriat &
// Achache 1984, Nature 311); Andes 6 961 m (Aconcagua) over Nazca subduction at about 7-8
// cm/yr (Somoza 1998, J. S. Am. Earth Sci. 11); Alps 4 808 m (Mont Blanc) at under 1 cm/yr
// and long since slowed; old belts lower still: Appalachians 2 037 m, Urals 1 895 m. A summit
// ceiling near 9-10 km follows from rock strength and the collapse of over-thick crust
// (Dalmayrac & Molnar 1981, EPSL 55; England & Houseman 1989) and, at the other end, glaciers
// cap range height near the snowline (Egholm et al. 2009, Nature 460) -- both are why the law
// SATURATES instead of growing without bound; neither is a clamp the user sees.
/// Highest summit of a belt that had no collision at all (a worn old range), in metres. Labelled judgement.
pub const PEAK_BASE_M: f64 = 2000.0;
/// What the strongest collision adds on top of [`PEAK_BASE_M`] as it saturates (so ~9 km). Labelled judgement.
pub const PEAK_RANGE_M: f64 = 7000.0;
/// One plate-velocity unit (`Plate::vx`, in `[-1, 1]`) in cm/yr. Judgement, calibrated by measurement: at 5 cm/yr the
/// default world (14 plates, drift 1) put 7-8 km summits everywhere and 50 % of land below 0 C (14 % at the old 4 000 m),
/// so the typical convergent margin (2-4 cm/yr, 90th percentile of the unit speeds ~1-1.5) is 2 cm/yr per unit.
pub const PEAK_CM_PER_UNIT: f64 = 2.0;
/// Scale of the saturation, cm/yr. The law is `1 - exp(-(E / scale)^PEAK_SHAPE)`: 1 cm/yr -> 3.6 km, 5 cm/yr -> 8.6 km
/// (the Himalaya, 8 849 m at 4-5 cm/yr). **Ruling IC item 8 re-fit (owner, 2026-11-28), for taller default
/// mountains:** fitted by `peak_refit_harness` (`cartalith-godot`) to the seed mean of the app's default world (eight
/// seeds) at a judged target of 5.5 km on an 800 km map, 5.9 km at 1 200 km, 6.1 km at 2 400 km and 6.5 km on the
/// planet. The two small maps follow the summits of the ranges such a map holds (Elbrus 5 642 m, Denali 6 190 m;
/// recalled from the standard references, to be confirmed); the two large ones are held below Aconcagua (6 961 m) and
/// Everest (8 849 m) by a measured bar, because `peak_m` scales ALL land, not only the crests: the Earth-summit fit
/// (scale 1.66, shape 1.5, width 875 km, measured the same day) put 45 % of a 2 400 km world's land below 0 C (21 %
/// before) and a planet's mean land temperature at -10 C (-3 C before). Bar: land below 0 C rises by at most about
/// ten points at any width. Was 3.8 (Ruling GQ, 2026-11-22) and, before that, F29's plain exponential with scale 3.
pub const PEAK_SCALE_CM: f64 = 2.48;
/// Exponent of the saturation: above 1 the curve starts convex, so a weak collision stays low (0.5 cm/yr is about
/// 2.6 km) while a strong one climbs toward the ~9 km ceiling. 1.5 since Ruling IC item 8 (the fit above; 1.25 under
/// Ruling GQ). Fitted, a labelled judgement.
pub const PEAK_SHAPE: f64 = 1.5;
/// e-folding map width, km: a range needs a belt (Himalaya ~250 km wide, ~2 400 km long) to hold its relief, and a
/// wider map holds the stronger of more collisions. 450 since Ruling IC item 8 (0.83 of full at 800 km, 0.995 at
/// 2 400 km); Ruling GQ had 400, F29 1 000. Fitted.
pub const PEAK_SIZE_KM: f64 = 450.0;
/// **Ruling IE (owner, 2026-11-29): the Earth-summit fit**, used when `WorldParams::peak_earth` is on.
/// The scale of the saturation, cm/yr, with [`PEAK_SHAPE`] 1.5 and [`EARTH_PEAK_SIZE_KM`]: fitted the same day as
/// Ruling IC item 8 by `peak_refit_harness` to the summits of Earth's ranges a map that size holds (recalled from the
/// standard references, to be confirmed: Elbrus 5 642 m, Denali 6 190 m, Aconcagua 6 961 m, Everest 8 849 m) for the
/// eight-seed mean of the app's default world; seed means 5 366 / 6 191 / 7 255 / 7 824 m at 800 / 1 200 / 2 400 km
/// and the planet (`docs/evidence/peak-refit-2026-11-28/REPORT.md`). Item 8 held it back for its cold land; the owner
/// took it with the cones capped and the cold re-measured (`docs/evidence/peak-climate-ie-2026-11-29/`).
pub const EARTH_PEAK_SCALE_CM: f64 = 1.66;
/// The Earth-summit fit's e-folding map width, km (see [`EARTH_PEAK_SCALE_CM`]): 0.60 of full at 800 km, 0.94 at
/// 2 400 km, so the small maps stay near Elbrus while the wide ones climb toward Everest. Fitted.
pub const EARTH_PEAK_SIZE_KM: f64 = 875.0;
/// The proxy grid's width in cells (see [`collision_energy_cm_yr`]).
const PEAK_PROXY_W: usize = 256;

/// Collision energy of this world's plates, cm/yr: the 90th percentile of the positive
/// (closing) relative speed over every plate-boundary cell edge, `stress_edge`'s own `c` (so
/// it scales with `tect.vel` and the archetype's `tectonic_energy`) times
/// [`PEAK_CM_PER_UNIT`]. Edge counts weight it by boundary length; the percentile keeps one
/// fast pair from deciding it. Read on a <=256-wide proxy of the grid (same seed, same plates
/// up to Lloyd's grid dependence) so it costs milliseconds at 8192^2 and does not change with
/// resolution. 0 when no boundary closes.
pub fn collision_energy_cm_yr(p: &WorldParams) -> f64 {
    let (plates_n, vel, _) = world_structure_derived(p);
    let (gw, gh) = (p.gw.min(PEAK_PROXY_W).max(4), (p.gh * p.gw.min(PEAK_PROXY_W) / p.gw.max(1)).max(4));
    // BR-1: a window's plates are the planet's, the same window at any grid
    // (`planet_window::window_plates`); the closing speeds read no crust.
    let (plates, id) = if planet_window_on(p, p.map_width_km) {
        let (plates, id, _) = cartalith_terrain::planet_window::window_plates(gw, gh, p.map_width_km, p.tect.seed, plates_n, p.tect.lloyd, p.tect.warp);
        (plates, id)
    } else {
        let cf = p.world_structure.enabled.then(|| {
            generate_continentality_field(gw, gh, p.world, p.tect.seed, p.world_structure.continentality, p.world_structure.fragmentation)
        });
        let ws = cf.as_ref().map(|c| WorldStructure { ocean_depth: p.world_structure.ocean_depth, continental_field: c.as_slice() });
        let warp = compute_warp(gw, gh, p.tect.seed, p.tect.warp, p.world);
        let (wx, wy) = match &warp {
            Some((a, b)) => (Some(a.as_slice()), Some(b.as_slice())),
            None => (None, None),
        };
        let plates = build_plates(gw, gh, p.tect.seed as u32, plates_n, p.tect.lloyd, p.world, ws);
        let id = assign_plates(gw, gh, p.world, &plates, wx, wy);
        (plates, id)
    };
    closing_p90_cm_yr(&plates, &id, gw, gh, p.world, vel)
}

/// The body of [`collision_energy_cm_yr`], moved out unchanged (CB-3) so the planet's anchor reads the same statistic:
/// over every plate-boundary cell edge of the `gw` x `gh` plate map `id` (x wrapped when `wrap`), the 90th percentile of
/// the positive closing speed (`stress_edge`'s `c` at drift `vel`), times [`PEAK_CM_PER_UNIT`]. 0 when no edge closes.
fn closing_p90_cm_yr(plates: &[cartalith_terrain::Plate], id: &[u16], gw: usize, gh: usize, wrap: bool, vel: f64) -> f64 {
    let mut closing: Vec<f64> = Vec::new();
    for y in 0..gh {
        for x in 0..gw {
            let i = y * gw + x;
            let mut nb = [usize::MAX; 3];
            if x + 1 < gw { nb[0] = i + 1 } else if wrap { nb[0] = y * gw }
            if y + 1 < gh { nb[1] = i + gw }
            for &j in nb.iter().filter(|&&j| j != usize::MAX && id[j] != id[i]) {
                let c = cartalith_terrain::stress_edge(&plates[id[i] as usize], &plates[id[j] as usize], vel).0;
                if c > 0.0 { closing.push(c) }
            }
        }
    }
    if closing.is_empty() {
        return 0.0;
    }
    closing.sort_by(|a, b| a.total_cmp(b));
    closing[(closing.len() - 1) * 9 / 10] * PEAK_CM_PER_UNIT
}

/// **CB-3: whether a world takes the planet's unit anchor** ([`derived_peak_m`]): `tect.belt_causal` on, on a map whose
/// belts the causal pipeline would draw (World Structure and `tect.belt_zones` on, and a planet frame: a window onto
/// the planet, [`planet_window_on`], or a world map, the planet itself). Independent of Ruling KF's gate, which is
/// decided inside generation: one seed has one anchor in every map, whether or not a narrow window draws its belt.
/// Off on every other world, whose anchor reads its own width as before.
#[must_use]
pub fn causal_anchor(p: &WorldParams) -> bool {
    p.tect.belt_causal && p.world_structure.enabled && p.tect.belt_zones && (p.world || planet_window_on(p, p.map_width_km))
}

/// **The planet's collision energy, cm/yr** (CB-3): [`collision_energy_cm_yr`]'s statistic read on the planet's own
/// plates and plate map ([`cartalith_terrain::planet_window::planet_plates`] and `planet_plate_map`, the 512 x 256 grid
/// every window of the seed is cut from and the causal belt reads its margins' lengths on), not on the map's. The same
/// number for every map of one seed: an 800 km window, a 3 200 km window and the world map. Must never read the map's
/// width, grid or window.
#[must_use]
pub fn planet_collision_energy_cm_yr(p: &WorldParams) -> f64 {
    use cartalith_terrain::planet_window::{planet_plate_map, planet_plates, PLANET_GH, PLANET_GW};
    let (plates_n, vel, _) = world_structure_derived(p);
    let planet = planet_plates(p.tect.seed, plates_n, p.tect.lloyd);
    let id = planet_plate_map(&planet, p.tect.seed, p.tect.warp);
    closing_p90_cm_yr(&planet, &id, PLANET_GW, PLANET_GH, true, vel)
}

/// The peak law: `base + range * (1 - e^(-(E/scale)^shape)) * (1 - e^(-W/size))`, metres. Monotone in both
/// arguments; saturating at ~9 km, not clamped at any user-facing number.
pub fn peak_from_energy(energy_cm_yr: f64, map_width_km: f64) -> f64 {
    peak_law(energy_cm_yr, map_width_km, PEAK_SCALE_CM, PEAK_SIZE_KM)
}

/// The same law at Ruling IE's Earth-summit fit ([`EARTH_PEAK_SCALE_CM`], [`EARTH_PEAK_SIZE_KM`]).
pub fn peak_from_energy_earth(energy_cm_yr: f64, map_width_km: f64) -> f64 {
    peak_law(energy_cm_yr, map_width_km, EARTH_PEAK_SCALE_CM, EARTH_PEAK_SIZE_KM)
}

/// The one body of both fits: `base + range * (1 - e^(-(E/scale)^PEAK_SHAPE)) * (1 - e^(-W/size))`.
fn peak_law(energy_cm_yr: f64, map_width_km: f64, scale_cm: f64, size_km: f64) -> f64 {
    PEAK_BASE_M + PEAK_RANGE_M * (1.0 - (-(energy_cm_yr.max(0.0) / scale_cm).powf(PEAK_SHAPE)).exp()) * (1.0 - (-map_width_km.max(0.0) / size_km).exp())
}

/// The highest summit this world's tectonics and size support, metres: the Earth-summit fit under
/// `peak_earth` (Ruling IE), Ruling IC item 8's otherwise. It is the world's unit anchor: `peak_m` metres span the
/// normalised land range, so it scales all land, not only the crests.
///
/// **CB-3, the planet unit anchor** (owner Rulings KK item 2 and KM O3; `MOUNTAIN_BELT_REALISM_STUDY.md` section 11.2,
/// row 1: "The world's unit anchor `peak_m` is taken at the planet's width, so one seed has one anchor"): where
/// [`causal_anchor`] holds, the law reads the planet's collision energy ([`planet_collision_energy_cm_yr`]) at the
/// planet's width (`planet_window::PLANET_KM`), not the map's own. A causal belt draws each margin's own summit in
/// metres whatever the map's width, so the unit those metres are read in must not shrink with the map either. It moves
/// metres on land with no belt on World Structure maps narrower than the planet (an 800 km window's anchor rises from
/// about 0.6 of the law to its whole, under the Earth fit); the levelling, fitted per map, takes the lowland back to
/// its median, and Ruling KI's bound caps what Ruling IL's share lifts (the evidence for CB-3 measures both). Off,
/// exactly the old law at the map's own width and energy, by control flow.
pub fn derived_peak_m(p: &WorldParams) -> f64 {
    if !causal_anchor(p) {
        return map_peak_m(p);
    }
    let (e, width_km) = (planet_collision_energy_cm_yr(p), cartalith_terrain::planet_window::PLANET_KM);
    if p.peak_earth { peak_from_energy_earth(e, width_km) } else { peak_from_energy(e, width_km) }
}

/// **The map's own anchor**: the peak law at the map's own collision energy ([`collision_energy_cm_yr`]) and width,
/// the Earth fit under `peak_earth` (Ruling IE), Ruling IC item 8's otherwise. [`derived_peak_m`] on every world
/// [`causal_anchor`] does not hold; under it (CB-3), what Ruling KF's gate reads ([`gate_peak_m`]). Must never read
/// the planet's plates.
fn map_peak_m(p: &WorldParams) -> f64 {
    let e = collision_energy_cm_yr(p);
    if p.peak_earth { peak_from_energy_earth(e, p.map_width_km) } else { peak_from_energy(e, p.map_width_km) }
}

/// **The `peak_m` Ruling KF's gate reads** (`belt::belts_on`'s `BeltInputs::peak_m`, in `tectonic_substrate` and in
/// any harness that re-reads the gate): `p.peak_m`, except under CB-3's planet unit anchor ([`causal_anchor`], with the
/// peak derived), where it is the map's own anchor ([`map_peak_m`]), as before CB-3. BR-2's section width, which the
/// gate compares with the window, grows with the crest, so the planet's anchor shut the gate on windows it had opened
/// (800 km 123456 at 2 048 cells, 2026-12-14: the width read 240 -> 408 km, 0.51 of the window); which maps draw a
/// causal belt stays Ruling KF's rule until CB-4 replaces it. The belt itself still reads `p.peak_m`.
#[must_use]
pub fn gate_peak_m(p: &WorldParams) -> f64 {
    if p.peak_auto && causal_anchor(p) { map_peak_m(p) } else { p.peak_m }
}

/// Ruling IQ item 1: the glacial pass's snowline per grid row, as an absolute
/// normalised height: `sea + ela_m(lat) · (1 − sea) / peak_m`, the latitude
/// the climate reads ([`cartalith_climate::lat_at`]) and the metres-to-field
/// anchoring the climate uses. Read only with `passes.glacial_ela` on. Must
/// never be read where `peak_m` is not positive (it then answers the sea, so
/// all cold land is above it, the same degenerate case the share form has at
/// snowline 0).
pub fn glacial_ela_rows(gh: usize, world: bool, sea: f64, p: &WorldParams) -> Vec<f64> {
    glacial_ela_rows_at(gh, world, sea, p.climate.lat_n, p.climate.lat_s, p.peak_m)
}

/// [`glacial_ela_rows`] from the numbers it reads, for the callers that hold a snapshot and no
/// `WorldParams` (the tile renderer's worker, Ruling JQ item 4). Same rule, same must-never: not for a
/// `peak_m` that is not positive.
pub fn glacial_ela_rows_at(gh: usize, world: bool, sea: f64, lat_n: f64, lat_s: f64, peak_m: f64) -> Vec<f64> {
    (0..gh)
        .map(|y| {
            let lat = cartalith_climate::lat_at(y, gh, world, lat_n, lat_s);
            sea + cartalith_terrain::geology::m_to_norm(cartalith_erosion::ela_m_at_latitude(lat), sea, peak_m)
        })
        .collect()
}

/// The app boundary's one call: with `peak_auto` on, write [`derived_peak_m`] into `peak_m`.
pub fn resolve_peak(p: &mut WorldParams) {
    if p.peak_auto {
        p.peak_m = derived_peak_m(p);
    }
}

/// `deriveFromWorldStructure()`'s three writes (v2.71 line 3244), for the
/// [`WorldParams::ws_tect_editable`] mode: copies the archetype's derived plate
/// count, drift and volcano count into `p.tect.plates`/`p.tect.vel`/`p.volc.count`,
/// once, where the World-Structure dials change, so the user can edit them
/// afterwards. A no-op while World Structure is off or the mode is off (the
/// generate-time override then does the work). Same three formulas as
/// [`world_structure_derived`]'s override branch, which stays the one other copy.
pub fn apply_world_structure_derivation(p: &mut WorldParams) {
    if !p.world_structure.enabled || !p.ws_tect_editable {
        return;
    }
    let ws = &p.world_structure;
    p.tect.plates = (js_round(4.0 + ws.fragmentation * 24.0) as usize).clamp(4, 40);
    p.tect.vel = ws.tectonic_energy * 2.0;
    p.volc.count = js_round(ws.hotspot_density * 60.0) as i32;
}

/// **Which kernels the GPU path runs on the GPU** (owner Ruling EZ item 3,
/// 2026-11-15: *"Yes, gpu should be used in the most efficient way."*), as the
/// names `WorldState::gpu_stages_used` reports. Every other GPU-capable stage
/// runs its CPU function in the GPU path too.
///
/// **The rule:** a kernel is on the GPU only when (a) its output, fed the same
/// inputs, is bit-identical on every device measured, so one seed makes one
/// GPU world on the PC, the 6T and the Pad 3, and (b) it is measured faster
/// than its CPU stage on every device measured. A
/// fixed set, not a per-device calibration: a kernel on the GPU on one device
/// and on the CPU on another would make two worlds again, which is what (a)
/// exists to stop. Measured with `gpu_divergence_bench` (same CPU inputs on
/// each device, 2048 x 1311, seed 12345, median of 3, GPU / CPU ms;
/// `PERFORMANCE_BENCHMARKS.md` §12.8):
///
/// Devices: the RX 7800 XT (PC), the Adreno 630 (OnePlus 6T) and the Adreno
/// 830 (OnePlus Pad 3).
///
/// - `plate_assignment`: identical on all three; PC 11 / 279, 6T 313 / 1 013,
///   Pad 41 / 514. **On.**
/// - `base_field_blur` (the plate-base blur): identical on all three, and
///   equal to its f32 CPU mirror bit for bit once the box normaliser is
///   computed on the CPU (`gpu_gauss_blur.wgsl`, same ruling); PC 4 / 47,
///   6T 185 / 420, Pad 19 / 137. **On.**
/// - flow (plain D8 accumulation, fixed point): identical (and equal to the
///   CPU's on that input), faster on the PC (19 / 30) and the 6T (585 / 950)
///   but **slower on the Pad** (132 / 101). **Off.** The app's defaults
///   (rough routing) never reached it.
/// - stress: identical, but slower on the 6T (645 / 575; PC 24 / 63, Pad
///   99 / 237). **Off.**
/// - the flexure blur (the same blur kernel at three times the radius): the
///   6T differed before the normaliser fix (identical on all three after),
///   and it is slower on the 6T (482 / 373; PC 13 / 52, Pad 50 / 134). **Off.**
/// - warp, heterogeneity, weather: **differ between all three devices**
///   (driver FMA contraction and f32 division / `exp` precision, which WGSL
///   leaves to the driver; §12.6) and are slower or level on the 6T. **Off.**
///   Making them identical would need integer or fixed-point noise and
///   weather, which is not cheap; the CPU already gives the same bits
///   everywhere.
///
/// Must never: gain an entry without both measurements on at least the PC
/// and one handset, or lose one without saying which measurement moved.
pub const GPU_PATH_KERNELS: [&str; 2] = ["plate_assignment", "base_field_blur"];

/// The GPU device set a generation of `p` runs on, or `None` for the CPU path:
/// `None` unless `p.use_gpu` is on, the VRAM budget allows `p`'s grid
/// (`gpu_allowed_for_grid`), a device opens, and it supports the grid (the hard
/// device limit -- see the long comment at this call in `generate_terrain_inner`).
/// One function so the New World preview (`preview::preview_field`) takes the
/// path Create takes: the GPU path is a different world for the same seed (its
/// plate assignment and plate-base blur differ slightly from the CPU's,
/// [`GPU_PATH_KERNELS`]), so a CPU preview of a GPU world would mispredict it.
/// `init_gpu_device_set` caches the set process-wide, so only the first caller
/// pays the device handshake.
pub(crate) fn open_gpu_set(p: &WorldParams) -> Option<cartalith_gpu::GpuDeviceSet> {
    if p.use_gpu && cartalith_gpu::gpu_allowed_for_grid(p.gw, p.gh) {
        cartalith_gpu::init_gpu_device_set().ok().filter(|s| s.supports_grid(p.gw, p.gh))
    } else {
        None
    }
}

/// What [`tectonic_substrate`] hands on: the products later stages of
/// `generate_terrain_inner` read (the rest -- warp, flexure, the blurred
/// base, heterogeneity, orogeny, the raw height -- end inside it).
pub(crate) struct Substrate {
    pub(crate) plates: Vec<cartalith_terrain::Plate>,
    pub(crate) plate_id: Vec<u16>,
    pub(crate) stress: cartalith_terrain::StressResult,
    /// `plateCrust()`: the raw, unblurred per-cell plate base.
    pub(crate) base_raw: Vec<f32>,
    pub(crate) age_field: Vec<f32>,
    /// The normalised height field (`normalize_field`), before volcanism.
    pub(crate) field: Vec<f32>,
    /// The smoothed World-Structure orogeny field `compute_height` read, or
    /// `None` on a classic world. Kept (it used to end inside the substrate)
    /// because the orogen relief term (`TectonicParams::orogen_relief`) rebuilds
    /// `compute_height`'s uplift term `t` from it; dropped right after.
    pub(crate) oro: Option<Vec<f32>>,
    /// Whether the plates came from BR-1's window onto a planet
    /// ([`planet_window_on`]); `base_raw` is then the window's per-cell crust,
    /// and resistance must read it rather than the plates' `base`.
    pub(crate) window: bool,
    /// LB-4: BR-2's zone per cell and where the map lies on the planet, when the belts were drawn (`tect.belt_zones`
    /// on and Ruling KF's gate open); `None` where the stamps ran. `build_geology` draws a collision's rock from it.
    /// LB-3: with it BR-3's fold field, metres per cell (`belt::Belt::fold`; empty with `tect.belt_folds` off).
    pub(crate) belt_rock: Option<(Vec<u8>, Vec<f32>, cartalith_terrain::planet_window::PlanetFrame)>,
    /// CB-2 and CB-3 (`tect.belt_causal`): stage 3's inputs and outputs ([`BeltEnvelope`]), when the belts were drawn
    /// with the switch on; `None` otherwise. Generation has already joined them into `field`; it reads whether it exists,
    /// its sea, and CB-8's inputs (`env_m`, `rise`) in the relief stage; the rest is for [`belt_envelope`] (a harness and
    /// test instrument).
    pub(crate) belt_env: Option<BeltEnvelope>,
}

/// **The land levelling, with this world's switches** (Ruling IH's `hypsometry::remap_land_heights`, with Ruling II's
/// basins, Ruling IL's keep share and Ruling KI's bound as `p` turns them on; nothing when `p.hypsometry_earth` is off):
/// `field` in the normalised field's units, `sea` its sea level, `protect` the per-cell protection weight (`None`:
/// none). One body for its two call sites, so they cannot drift apart: the old site in `generate_terrain_inner`, after
/// the belts, volcanoes and the sea-level solve (every world but a causal belt's), and CB-3's site in the tectonic
/// substrate, on the ground under a causal belt before its envelope joins (study section 11.1, stage 3: "with today's
/// arguments ... and no belt protection").
///
/// `refit_free` is Ruling KQ (d)'s fit for a world its belts mostly protect; the old site decides it, because only it
/// protects anything (with `protect` `None` it changes nothing, so the substrate's site passes `false`).
///
/// `basin_ref` (Ruling LA (an); only the substrate's site passes one): the surface whose closed basins Ruling II's rule
/// keeps, in `field`'s units (`hypsometry::remap_land_heights_on`): the ground with the belt's envelope joined, so a
/// basin the envelope rims keeps its depth on the joined surface (each floor its ground depth under its overflow
/// point's levelled ground) and its lake. `None` reads the basins on `field`, the remap as before bit for bit.
///
/// Must never run twice on one world (the old site is skipped where the substrate's site ran), or change a cell
/// under `sea` (the remap's own rule).
#[allow(clippy::too_many_arguments)] // the grid's three numbers and the remap's inputs; a struct for one private call pair is not worth a type.
fn level_land(p: &WorldParams, field: &mut [f32], sea: f64, protect: Option<&[f32]>, refit_free: bool, basin_ref: Option<&[f32]>, gw: usize, gh: usize, world: bool) {
    if !p.hypsometry_earth {
        return;
    }
    let basins = p.hypsometry_ii.then_some((cartalith_terrain::hypsometry::BasinGrid { gw, gh, wrap: world }, basin_ref));
    cartalith_terrain::hypsometry::remap_land_heights_on(
        field,
        sea,
        p.peak_m,
        protect,
        basins,
        cartalith_terrain::hypsometry::EARTH_MEDIAN_LAND_M,
        // Ruling IL (`WorldParams::hypsometry_il`): each unprotected cell keeps a share of its own height;
        // off, 0.0 and Ruling IH's curve bit for bit (`0 * u + 1 * r == r`).
        if p.hypsometry_il { cartalith_terrain::hypsometry::IL_KEEP_SHARE } else { 0.0 },
        // Ruling KI (`WorldParams::hypsometry_ki`): that share's lift through the knee in metres; `None` (the
        // switch off, or no Ruling IL share to bound) is Ruling IL's blend bit for bit, by control flow.
        (p.hypsometry_il && p.hypsometry_ki).then_some(cartalith_terrain::hypsometry::KI_LIFT_CAP_M),
        refit_free,
    );
}

/// The substrate's [`level_land`] basin reference, `joined` as passed, except that a test may ask for the ground's own
/// basins ([`SUBSTRATE_OWN_BASINS`]) to measure what the reference does on one world. Exists so a test can compare the
/// two arms through the real substrate; in a build that is not a test it is the identity. Must never change `joined`
/// outside a test.
fn substrate_basin_ref(joined: Option<&[f32]>) -> Option<&[f32]> {
    #[cfg(test)]
    if SUBSTRATE_OWN_BASINS.with(std::cell::Cell::get) {
        return None;
    }
    joined
}

#[cfg(test)]
thread_local! {
    /// Test-only: the substrate's levelling reads Ruling II's basins on the ground alone, as before Ruling LA (an)
    /// ([`substrate_basin_ref`]). Per thread, so a test sets it for its own run only.
    static SUBSTRATE_OWN_BASINS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// **BR-1 (owner Ruling KC D1)**: whether a world's plates come from a window
/// onto a planet ([`cartalith_terrain::planet_window`]): World Structure on,
/// `tect.planet_window` on, and a map `window_km` wide that does not wrap and
/// is narrower than the planet. `window_km` is the map's real width, which the
/// New World preview's parameters do not carry (`preview::preview_params`
/// scales `map_width_km` with its grid), so callers pass it.
pub(crate) fn planet_window_on(p: &WorldParams, window_km: f64) -> bool {
    p.world_structure.enabled && p.tect.planet_window && cartalith_terrain::planet_window::applies(p.world, window_km)
}

/// **The tectonic substrate** (`buildTectonicSubstrate`, reference HTML lines
/// 3396-3462, from the warp to `normalize_field`): warp, plates, plate
/// assignment, stress, flexure, the plate-base blur, age, heterogeneity,
/// World-Structure orogeny, height, normalise.
///
/// Extracted from `generate_terrain_inner` by moving its body here unchanged
/// (`NEW_WORLD_PREVIEW_PROPOSAL.md` NWP-1) so that the New World preview
/// (`preview::land_mask`) runs the same code generation runs, not a copy that
/// could drift. Identity by control flow: `generate_terrain_inner` passes what
/// it used to compute in place; `nwprev_generate_identity`
/// (`crates/cartalith-godot/tests/params_it/nwprev_cost.rs`) hashes whole worlds before
/// and after, CPU and GPU.
///
/// - `tect_plates`/`tect_vel`: [`world_structure_derived`]'s, not `p.tect`'s.
/// - `world_structure_arg`: the continentality field, when World Structure is on.
/// - `window_km`: the map's real width in km, for BR-1's window
///   ([`planet_window_on`]); the full map's even when `p` is the preview's.
/// - `gpu_set`: the device set generation opened, or `None` (every stage then
///   runs its CPU function). The GPU branches are additionally gated on
///   `p.use_gpu`, exactly as they were inline. Only plate assignment and the
///   plate-base blur use it ([`GPU_PATH_KERNELS`], Ruling EZ item 3); warp,
///   stress, flexure and heterogeneity are CPU on both paths.
/// - `gpu_stages_used`: each stage that ran on the GPU is appended.
///
/// Must never: call `progress::*` or record a GPU backend (a preview drawn
/// during a generation would move that generation's readout), or read
/// anything from `p` that the preview's cell-unit corrections
/// (`preview::preview_params`) do not account for without saying so there.
#[allow(clippy::too_many_arguments)]
pub(crate) fn tectonic_substrate(
    p: &WorldParams,
    tect_plates: usize,
    tect_vel: f64,
    world_structure_arg: Option<WorldStructure<'_>>,
    window_km: f64,
    gpu_set: Option<&cartalith_gpu::GpuDeviceSet>,
    gpu_stages_used: &mut Vec<String>,
) -> Substrate {
    let gw = p.gw;
    let gh = p.gh;
    let world = p.world;
    let gpu_device: Option<&cartalith_gpu::GpuDevice> = gpu_set.map(|s| s.primary());

    // Warp is CPU on both paths (Ruling EZ item 3, [`GPU_PATH_KERNELS`]): its
    // GPU kernel's f32 value noise gave a different field on each device
    // measured (PC `b6f9c648`, 6T `abb0cb86`), and every later stage inherits
    // the warp, so the GPU world was a different world per device. The
    // split-tiles mode's row bands (`warp_grid_gpu_split`) split only this
    // kernel, so that mode has nothing to split in generation now.
    let warp = compute_warp(gw, gh, p.tect.seed, p.tect.warp, world);
    let (warp_x, warp_y) = match &warp {
        Some((wx, wy)) => (Some(wx.as_slice()), Some(wy.as_slice())),
        None => (None, None),
    };

    // Refactor gate GT-trace (REFACTOR_PLAN.md G0-c): every `stage_trace!` in this function prints one line per stage
    // (names and ids from refactor-r0-2026-12-21/pipeline_dataflow.md) under the `stage-trace` feature and compiles to
    // nothing without it; each reads its arguments only.
    cartalith_terrain::stage_trace!("tectonic_substrate", "S4a warp", "warp_x" => warp_x, "warp_y" => warp_y);
    // BR-1 (owner Ruling KC D1): a region under World Structure is a window
    // onto a planet's plates. Its plates and per-cell plate map come from
    // `planet_window::window_plates` (CPU: a nearest-plate search at each
    // cell's planet position, not the JFA), and its crust per cell from
    // `window_crust`; the map's own warp still shapes heterogeneity and height
    // below. Off (the switch, a world map, a Classic world) nothing here moves.
    let window_cf = world_structure_arg
        .as_ref()
        .map(|ws| (ws.ocean_depth, ws.continental_field))
        .filter(|_| planet_window_on(p, window_km));
    let (plates, window_id, window_frame) = if window_cf.is_some() {
        let (plates, id, frame) = cartalith_terrain::planet_window::window_plates(gw, gh, window_km, p.tect.seed, tect_plates, p.tect.lloyd, p.tect.warp);
        (plates, Some(id), Some(frame))
    } else {
        (build_plates(gw, gh, p.tect.seed as u32, tect_plates, p.tect.lloyd, world, world_structure_arg), None, None)
    };
    cartalith_terrain::stage_trace!("tectonic_substrate", "S4b plates", "plates" => format!("{plates:?}"), "window_frame" => format!("{window_frame:?}"));

    // `world` reaches the kernel: a world map's plates wrap at the x seam on
    // the GPU exactly as `assign_plates` wraps them on the CPU. Until
    // 2026-09-24 it was never passed, and the kernel had no wrap, so the
    // shipped shell (GPU on at boot) cut every seam-straddling plate in two.
    let plate_id = if let Some(id) = window_id {
        id
    } else if p.use_gpu {
        let plate_x: Vec<f32> = plates.iter().map(|pl| pl.x as f32).collect();
        let plate_y: Vec<f32> = plates.iter().map(|pl| pl.y as f32).collect();
        gpu_device
            .as_ref()
            .and_then(|gpu| {
                cartalith_gpu::assign_plates_grid_gpu_with(gpu, gw as u32, gh as u32, &plate_x, &plate_y, warp_x, warp_y, world)
            })
            // Any unassigned cell => treat as a failed dispatch, fall back. So is
            // an id past the last plate: the CPU stress loop indexes `plates` by
            // it, and an out-of-range index is a panic in the Godot process, not
            // a wrong map (seen once, `cartalith_gpu::read_back`'s lost-device note).
            .filter(|ids| ids.iter().all(|&id| id >= 0 && (id as usize) < plates.len()))
            .map(|ids| {
                gpu_stages_used.push("plate_assignment".to_string());
                ids.into_iter().map(|id| id as u16).collect::<Vec<u16>>()
            })
            .unwrap_or_else(|| assign_plates(gw, gh, world, &plates, warp_x, warp_y))
    } else {
        assign_plates(gw, gh, world, &plates, warp_x, warp_y)
    };
    cartalith_terrain::stage_trace!("tectonic_substrate", "S4c plate_id", "plate_id" => plate_id);

    // Stress is CPU on both paths (Ruling EZ item 3, [`GPU_PATH_KERNELS`]):
    // its GPU form is the same on every device measured but slower than the
    // CPU on the 6T (648 against 570 ms), and a GPU stage on some devices only
    // would make two worlds again.
    // In a window the margins are typed by the crust they cross (one plate there
    // spans continent and ocean); `None` is `compute_stress` exactly. The
    // window also returns its coast relief, laid on the base field after the
    // blur below (`planet_window::window_crust`; the BR-1 coast fix, 2026-12-13).
    let (window_crust, coast_relief) = match window_cf.map(|(ocean_depth, cf)| {
        let cell_km = window_km / gw as f64;
        cartalith_terrain::planet_window::window_crust(cf, &plate_id, &plates, p.world_structure.continentality, ocean_depth, gw, cell_km, p.tect.seed)
    }) {
        Some((crust, relief)) => (Some(crust), Some(relief)),
        None => (None, None),
    };
    cartalith_terrain::stage_trace!("tectonic_substrate", "S4d window crust", "window_crust" => window_crust, "coast_relief" => coast_relief);
    let stress = cartalith_terrain::compute_stress_typed(gw, gh, world, &plate_id, &plates, tect_vel, p.tect.blur_r, window_crust.as_deref());
    cartalith_terrain::stage_trace!("tectonic_substrate", "S4e stress", "stress_field" => stress.stress_field, "boundary_mask" => stress.boundary_mask, "boundary_type" => stress.boundary_type, "shear_field" => stress.shear_field);

    // Flexure is CPU on both paths (Ruling EZ item 3, [`GPU_PATH_KERNELS`]):
    // its blur runs at three times the base blur's radius, and the box
    // kernel's per-cell cost grows with the radius, so on the 6T the GPU was
    // slower (485 against 369 ms). `flexure_gpu` stays for the bench.
    let flexure_field = compute_flexure(gw, gh, &stress.boundary_mask, &stress.stress_field, p.tect.blur_r, world);
    cartalith_terrain::stage_trace!("tectonic_substrate", "S4f flexure", "flexure_field" => flexure_field);

    let window = window_crust.is_some();
    let base_raw: Vec<f32> = match window_crust {
        Some(crust) => crust,
        None => plate_id.iter().map(|&pid| plates[pid as usize].base as f32).collect(),
    };
    let base_blur_r = plate_base_blur_r(&p.tect);
    let base_field = if p.use_gpu {
        match gpu_device.and_then(|gpu| {
            cartalith_gpu::gauss_blur_grid_gpu_with(gpu, &base_raw, base_blur_r, gw as u32, gh as u32, world)
        }) {
            Some(v) => {
                gpu_stages_used.push("base_field_blur".to_string());
                v
            }
            None => gauss_blur(&base_raw, base_blur_r, gw, gh, world),
        }
    } else {
        gauss_blur(&base_raw, base_blur_r, gw, gh, world)
    };

    // BR-1's coast (`planet_window::window_crust`): the window's coast relief
    // goes on after the blur, which would otherwise erase every octave finer
    // than a few cells and leave the coast the level set of a smooth ramp.
    // Outside a window there is none and the base field is the blur's.
    let base_field = match coast_relief {
        Some(relief) => base_field.iter().zip(&relief).map(|(&b, &r)| b + r).collect(),
        None => base_field,
    };
    cartalith_terrain::stage_trace!("tectonic_substrate", "S4g base field", "base_raw" => base_raw, "base_field" => base_field);

    let age_field = build_age_field(gw, gh, &stress.boundary_mask);
    cartalith_terrain::stage_trace!("tectonic_substrate", "S4h age", "age_field" => age_field);

    // Heterogeneity is CPU on both paths (Ruling EZ item 3,
    // [`GPU_PATH_KERNELS`]): its GPU kernel's f32 noise differed between the
    // devices measured (PC `29a576a9`, 6T `3e7f9860`).
    let heterogeneity_field = compute_heterogeneity(gw, gh, p.tect.seed, p.map_width_km, world, &age_field, warp_x, warp_y);
    cartalith_terrain::stage_trace!("tectonic_substrate", "S4i heterogeneity", "heterogeneity_field" => heterogeneity_field);

    // resistanceToOrogeny() (reference HTML lines 3433-3444): T2+T3,
    // gated on `state.tect.tectonicGraph`, which JS's own
    // deriveFromWorldStructure() sets true exactly when World-Structure is
    // enabled (see this module's doc comment) -- the only trigger this
    // port models. foldK/trenchK/faultBlockK are the values the reference
    // actually reaches on that path: `deriveFromWorldStructure` derives
    // foldIntensity/trenchDepth from the archetype and `state.tect` carries
    // `faultBlock: 0.6` -- see `world_structure_orogeny_ks` (Ruling AS).
    //
    // BR-2 (`tect.belt_zones`, owner Rulings KC D2 and KE): on a map that knows
    // where it lies on the planet (a window, or a world map, which is the
    // planet), collision and ocean-continent margins are drawn as zones in km by
    // `belt::build_belt` instead of the stamps below, which keep the island arcs,
    // rifts and transforms. The belt joins the smoothed field by the larger
    // magnitude, as the stamps join each other. Off, or without a frame, the
    // stamps run exactly as before.
    let belt_frame = window_frame
        .or_else(|| world.then(|| cartalith_terrain::planet_window::PlanetFrame::world(window_km, gw)))
        .filter(|_| p.world_structure.enabled && p.tect.belt_zones);
    // The height formula (reference HTML lines 3361-3363), a pure function of the fields above and the orogeny it is
    // given; defined here, before the orogeny, so CB-2 can read the field without the belt (`S0`) before drawing it.
    let height_params = HeightParams {
        nf: 5.0 * cartalith_terrain::terrain_detail_k(gw, p.map_width_km),
        seed: p.tect.seed,
        a: p.tect.alpha,
        b: p.tect.beta,
        age_inf: p.tect.age_inf,
        fwt: p.tect.flexure,
        hwt: p.tect.hetero,
        world,
        ridged: p.tect.ridged,
    };
    let height = |o: Option<&[f32]>| {
        compute_height(gw, gh, &base_field, &stress.stress_field, &flexure_field, &heterogeneity_field, &age_field, warp_x, warp_y, o, &height_params)
    };
    // CB-2 (`tect.belt_causal`, owner Rulings KK and KM): the field without the belt (`compute_height` over the stamps
    // alone), the envelope in metres and the margins as drawn, when the belts are drawn with the switch on.
    // CB-3b: with the stamped field's top (`stamped_top` below), the scale the ground is read at.
    // CB-6: with the margin's normal per cell (`belt::Belt::normal`), which stage 5's strike reads.
    #[allow(clippy::type_complexity)] // one private hand-off from the orogeny to the join, named field by field where it is read
    let mut envelope: Option<(Vec<f32>, Vec<f32>, Vec<f32>, Vec<cartalith_terrain::belt::MarginLine>, f32, bool, cartalith_terrain::belt::Arcs, Vec<[f32; 2]>)> = None;
    // The smoothed field before the belt joins it, and the belt's zones and fold field (BR-3), kept when a belt is
    // drawn (`belt::keep_coast` below; the zones and the folds for the rock column).
    let mut stamps: Option<(Vec<f32>, Vec<u8>, Vec<f32>)> = None;
    let mut arc_stamps = 0usize;
    let oro = if p.world_structure.enabled {
        let mut graph = trace_boundaries(&stress.boundary_mask, gw, gh, p.tect.boundary_crossing_number);
        tag_boundary_types(&mut graph, &stress.boundary_type, gw);
        let (fold_k, trench_k, fault_block_k) = world_structure_orogeny_ks(&p.world_structure);
        let belt_inputs = belt_frame.map(|frame| cartalith_terrain::belt::BeltInputs {
            gw,
            gh,
            world,
            frame,
            seed: p.tect.seed,
            plate_id: &plate_id,
            plates: &plates,
            vel: tect_vel,
            cm_per_unit: PEAK_CM_PER_UNIT,
            crust: &base_raw,
            boundary_type: &stress.boundary_type,
            stress: &stress.stress_field,
            peak_m: p.peak_m,
            trench_k,
            // CB-6 (`tect.belt_causal`; study section 11.10, step 1): under the causal switch BR-3's fold field does not
            // join the envelope; `tect.belt_folds` there turns CB-6's whalebacks on instead (`belt::structure`, below).
            // Off, BR-3's field as before, by control flow.
            folds: p.tect.belt_folds && !p.tect.belt_causal,
            // Ruling KF's gate reads BR-2's sections under CB-2 as well (since CB-4 it chooses the tier, `front` below, and
            // stays `belt::belts_on`); the causal inputs join below, for the belt itself.
            causal: None,
        });
        // Ruling KF (owner, 2026-12-13, with both amendments): the planet and windows of 3 200 km and wider always
        // draw the belts; a narrower window only where it shows a long enough collision margin for a belt of its
        // width (`belt::belts_on`, a pure function of the map's geometry). Otherwise the stamps, as with the switch
        // off (CB-4: the front tier under the switch, below). `window_km` is the map's real width, so the New World
        // preview reads the same rule.
        // CB-3: under the planet unit anchor the gate reads BR-2's sections at the map's own anchor ([`gate_peak_m`]).
        let gate_peak = gate_peak_m(p);
        let gate_open = belt_inputs.as_ref().is_some_and(|inp| {
            cartalith_terrain::belt::belts_on(&cartalith_terrain::belt::BeltInputs { peak_m: gate_peak, ..*inp }, &graph.polylines, window_km)
        });
        // CB-4 (`tect.belt_causal`; owner Ruling KM O1, study section 11.3): the gate no longer chooses between the belt and
        // the stamps but between the full tier and the front tier, so under the switch every framed map draws its collision
        // and ocean-continent margins as a km belt (`front` marks the shut gate); the cell-sized stamps for those margins
        // are gone. With the switch off, as before: the belt where the gate is open and the stamps where it is shut.
        let front = !gate_open && p.tect.belt_causal;
        let belt_inputs = belt_inputs.filter(|_| gate_open || front);
        let oro_params = OrogenyParams {
            blur_r: p.tect.blur_r,
            seed: p.tect.seed,
            shear: Some(&stress.shear_field),
            fold_k,
            trench_k,
            fault_block_k,
        };
        // CB-3b (owner Ruling KP (b), "scale on the old field"): where a causal belt will be drawn, the highest value of
        // the stamped field, `compute_height` over the orogeny with every margin's old stamp (the collision and
        // ocean-continent stamps the belt replaces included, before they are dropped below): the field the map had with
        // its old mountains, the belt-free world bar B13b compares with. `belt::ground_field` reads the causal belt's
        // ground at its scale. `Some` exactly where the switch is on and a belt is drawn (either tier, CB-4), which is the
        // causal branch's condition below; nothing else reads it, so the switch off computes nothing more.
        let stamped_top = belt_inputs.as_ref().filter(|_| p.tect.belt_causal).map(|_| {
            let old = smooth_orogeny(&build_orogeny_field(&graph.polylines, &stress.stress_field, &base_raw, gw, gh, &oro_params), gw, gh, p.tect.blur_r, world);
            height(Some(&old)).into_iter().fold(f32::NEG_INFINITY, f32::max)
        });
        if belt_inputs.is_some() {
            // CB-4b: the front tier draws island arcs (ocean-ocean margins) as the belt's arcs, so their stamps go too.
            graph.polylines.retain(|pl| !belt_replaces_stamp(pl.kind, front));
        }
        arc_stamps = graph.polylines.iter().filter(|pl| pl.kind == cartalith_terrain::btype::ARC_OO).count();
        let raw = build_orogeny_field(&graph.polylines, &stress.stress_field, &base_raw, gw, gh, &oro_params);
        let mut oro = smooth_orogeny(&raw, gw, gh, p.tect.blur_r, world);
        if let Some(inp) = &belt_inputs {
            let belt = if let Some(top) = stamped_top {
                // CB-2: `S0`, the field without the belt, says which cells lie under the sea (a collision crest plunges
                // where its margin runs out to sea), and each pair's length and junctions come from the planet's grid,
                // for a window and a world map alike, so a margin's length is one number in every map of the planet
                // (bar CB-C4 (b); a world map read on its own 2 048-cell grid gave 7 377 km where the windows gave
                // 7 746 km for one pair, 3 200 km 12345, 2026-12-14).
                let raw0 = height(Some(&oro));
                let sea = cartalith_terrain::belt::sea_of(&raw0, 1.0 - p.world_structure.continentality);
                let planet = cartalith_terrain::planet_window::planet_plates(p.tect.seed, tect_plates, p.tect.lloyd);
                let pairs = cartalith_terrain::planet_window::planet_margins(&planet, p.tect.seed, p.tect.warp);
                let summit = if p.peak_earth { peak_from_energy_earth } else { peak_from_energy };
                // CB-7 (Ruling LA (ai)): the zones and `E` read through the rock's warp, with the rock switch and the folds.
                let warp = p.tect.belt_rock && p.tect.belt_folds;
                let causal = cartalith_terrain::belt::Causal { summit, pairs: &pairs, sea: &sea, front, warp };
                let mut belt = cartalith_terrain::belt::build_belt(&cartalith_terrain::belt::BeltInputs { causal: Some(causal), ..*inp });
                // `t_scale` is 0 only where no margin carries stress, and then the uplift is all zeros.
                let per_m = if belt.t_scale > 0.0 { 1.0 / belt.t_scale } else { 0.0 };
                let env_m = belt.uplift.iter().map(|&u| (f64::from(u) * per_m) as f32).collect();
                // The ground the envelope stands on: `S0` with the stamps under the drawn zones taken off
                // (`belt::ground_under`, which says why).
                let under = cartalith_terrain::belt::ground_under(&oro, &belt.zone, gw, gh, world, inp.frame.cell_km);
                let normal = std::mem::take(&mut belt.normal);
                envelope = Some((raw0, height(Some(&under)), env_m, belt.lines.clone(), top, front, belt.arc.clone(), normal));
                belt
            } else {
                cartalith_terrain::belt::build_belt(inp)
            };
            let before = oro.clone();
            for (o, &b) in oro.iter_mut().zip(&belt.uplift) {
                if b.abs() > o.abs() {
                    *o = b;
                }
            }
            stamps = Some((before, belt.zone, belt.fold));
        }
        Some(oro)
    } else {
        None
    };
    cartalith_terrain::stage_trace!("tectonic_substrate", "S4j orogeny", "oro" => oro, "stamp_before" => stamps.as_ref().map(|s| &s.0), "zone" => stamps.as_ref().map(|s| &s.1), "fold" => stamps.as_ref().map(|s| &s.2), "causal_envelope" => envelope.is_some(), "arc_stamps" => arc_stamps);

    // ---- height -> normalize (reference HTML lines 3361-3363) ----
    // (`height`, defined above the orogeny so CB-2 can read the field without the belt before drawing it.)
    let raw_height = if envelope.is_some() { Vec::new() } else { height(oro.as_deref()) };
    // BR-2: the belt shapes the land and does not move the coast (`belt::keep_coast`): the same field without the
    // belt says which cells the sea-level solve (`apply_world_structure_sea_level`, the archetype's land share) will
    // put under the sea, and those keep the values they would have had.
    // CB-2 (`tect.belt_causal`): the envelope joins in metres after the normalisation (`belt::join_envelope`), not
    // through `compute_height`; the coast is held as `keep_coast` holds it.
    // CB-3 (owner Ruling KK item 2; study section 11.1, stage 3): the ground the envelope stands on is levelled first,
    // against `S0`'s sea level, on its own land with no belt protection ([`level_land`], Rulings IH, II, IL and KI,
    // fitted per map as Ruling KM O6 keeps it); then the envelope is added and nothing levels it afterwards
    // (`generate_terrain_inner` skips the old remap site when this branch ran, and solves the world's sea level as
    // before, after the volcanoes).
    // CB-3b (owner Ruling KP (b)): that ground is read at the stamped field's scale (`belt::ground_field`'s `top`), not
    // `S0`'s own, so the plains keep the metres they had with the old mountains before the levelling runs.
    let share = 1.0 - p.world_structure.continentality;
    let mut belt_env = None;
    let field = match (&stamps, envelope) {
        (Some((_, zone, fold)), Some((raw0, under, env_m, lines, top, front, arc, normal))) => {
            let (mut ground, sea) = cartalith_terrain::belt::ground_field(&raw0, &under, zone, share, top);
            // Ruling LA (an): the levelling finds Ruling II's basins on the ground with the envelope joined (the surface
            // the world will have), and keeps each one's depth on that surface: its floor goes its ground depth under
            // where the curve puts its overflow point's ground, so with the envelope joined again it is as deep as
            // before (`remap_land_heights_on`). Read on the ground alone, the levelling flattened the upland hollows
            // the belt rims (71077345 at 800 km, 2 048 cells: 701 lake cells against 3 823 unlevelled).
            let joined = cartalith_terrain::belt::join_envelope(&raw0, &under, &ground, &env_m, zone, &arc, share, p.peak_m);
            level_land(p, &mut ground, sea, None, false, substrate_basin_ref(Some(&joined)), gw, gh, world);
            let s3 = cartalith_terrain::belt::join_envelope(&raw0, &under, &ground, &env_m, zone, &arc, share, p.peak_m);
            // CB-6 (study section 11.10, round 4; Rulings KS, KX and KZ): stage 5 over stage 3, in metres on the join's
            // own scale (`per_m` is `join_envelope`'s): stage 3's own basins filled, then with `tect.belt_folds` the
            // whalebacks and their synclines filled. `belt_frame` is `Some` wherever a belt was drawn (`stamps` is).
            let frame = belt_frame.expect("a causal belt is drawn only with a planet frame");
            let inputs = |folds: bool| cartalith_terrain::belt::structure::StructureInputs {
                gw,
                gh,
                world,
                frame,
                seed: p.tect.seed,
                field: &s3,
                c0: sea,
                per_m: (1.0 - sea) / p.peak_m.max(1.0),
                env_m: &env_m,
                zone,
                normal: &normal,
                boundary_type: &stress.boundary_type,
                folds,
                // Step 5b, the thrust sheets on wide bare flanks (study section 11.10; Ruling LA (e)): read only here,
                // under the causal switch, and by `build_structure` only with the folds on.
                sheets: p.tect.belt_sheets,
                // CB-7's rock types (study section 11.11): likewise, read by `build_structure` only with the folds on.
                rock: p.tect.belt_rock,
            };
            let mut structure = cartalith_terrain::belt::structure::build_structure(&inputs(p.tect.belt_folds));
            let field = std::mem::take(&mut structure.field);
            // CB-8 (study section 11.10, "CB-8's build specification, rock-free", row D5): what each cell's envelope and
            // stage 3's fill raised, which the erosion lifts back while the folds and the thrust sheets stand from the
            // start. Its `bare` is stage 5 with the folds left out (CB-6's own switch-off arm: stage 3 filled; the
            // sheets come only with the folds, so they are left out with them); with the folds off that is the field
            // itself. Only where the relief stage runs, the one place CB-8 does.
            let rise = if p.tect.orogen_relief {
                let bare = if p.tect.belt_folds { cartalith_terrain::belt::structure::build_structure(&inputs(false)).field } else { field.clone() };
                cartalith_terrain::belt::dissect::rise(&raw0, &under, &ground, zone, share, &bare)
            } else {
                Vec::new()
            };
            // CB-7 (study section 11.11, G-R3-G-R5, G-R11): stage 6 on stage 5, where the rock switch, the folds and the
            // relief stage (the only place CB-8 runs) are on.
            let beds = (p.tect.belt_rock && p.tect.belt_folds && p.tect.orogen_relief).then(|| {
                let land: Vec<bool> = s3.iter().map(|&v| f64::from(v) >= sea).collect();
                let mut beds = cartalith_terrain::geology::beds::BeltBeds::new(&cartalith_terrain::geology::beds::BedsInputs {
                    gw,
                    gh,
                    world,
                    frame,
                    seed: p.tect.seed,
                    zone,
                    env_m: &env_m,
                    land: &land,
                    lens_share: &structure.lens_share,
                    fill_m: &structure.fill_m,
                    sheet_ground: &structure.sheet_ground,
                    prism: &structure.prism,
                });
                // The stage-6 column off the intersect ground, before any volcano (CB-8 runs before volcanism), on stage
                // 5 at the sea the belt was joined at: what CB-8's rock read takes off the ground (G-R8).
                let row_lat: Vec<f64> = (0..gh).map(|y| cartalith_climate::lat_at(y, gh, world, p.climate.lat_n, p.climate.lat_s)).collect();
                let col = cartalith_terrain::geology::build_geology(&cartalith_terrain::geology::GeologyInputs {
                    gw,
                    gh,
                    world,
                    seed: p.tect.seed,
                    field: &field,
                    sea_level: sea,
                    peak_m: p.peak_m,
                    crust: &base_raw,
                    boundary_mask: &stress.boundary_mask,
                    boundary_type: &stress.boundary_type,
                    volcanic_field: &vec![0.0; gw * gh],
                    volcano: None,
                    row_lat_deg: &row_lat,
                    blur_r: p.tect.blur_r,
                    belt: Some(cartalith_terrain::geology::BeltRock {
                        zone,
                        frame,
                        fold,
                        cb7: Some(cartalith_terrain::geology::Cb7Rock { beds: &beds, cut_m: &[] }),
                    }),
                });
                beds.set_stage6(&col, &field, p.peak_m / (1.0 - sea).max(1e-6));
                beds
            });
            belt_env = Some(BeltEnvelope { env_m, lines, raw0, under, ground, sea, front, arc, arc_stamps, structure, rise, beds });
            field
        }
        (Some((stamps, zone, _)), None) => cartalith_terrain::belt::keep_coast(&raw_height, &height(Some(stamps)), zone, share),
        (None, _) => normalize_field(&raw_height),
    };
    cartalith_terrain::stage_trace!("tectonic_substrate", "S4k height", "field" => field, "causal_belt" => belt_env.is_some());

    // LB-4: the zones the belt drew, with the frame it drew them in, for the rock column.
    let belt_rock = stamps.map(|(_, zone, fold)| (zone, fold)).zip(belt_frame).map(|((zone, fold), frame)| (zone, fold, frame));
    Substrate { plates, plate_id, stress, base_raw, age_field, field, oro, window, belt_rock, belt_env }
}

/// **The World Structure sea level a world is split at** (CB-4): the reference's 2 000-bin solve
/// ([`apply_world_structure_sea_level`], golden-pinned) everywhere, and the exact order statistic
/// ([`cartalith_terrain::exact_world_structure_sea_level`]) where `exact` (a causal belt was drawn,
/// `tect.belt_causal`; owner decision of 2026-12-15 under the realism rule), so the land share matches the archetype's to
/// the cell and not to the coast's bin (B13a on 3 200 km 31337: +0.0081 with the bin, CB-3b's README section 9). Must
/// never be exact where the switch is off: the parity path's sea level is the reference's.
fn world_sea_level(exact: bool, field: &[f32], continentality: f64) -> f64 {
    if exact {
        cartalith_terrain::exact_world_structure_sea_level(field, continentality)
    } else {
        apply_world_structure_sea_level(field, continentality)
    }
}

/// **Whether a causal belt takes a margin's old stamp off** (CB-4 and CB-4b): a collision and an ocean-continent margin
/// always (the belt draws them), an ocean-ocean margin (an island arc) only at the front tier (`front`), where the belt
/// draws it as an arc; every other kind keeps its stamp. Why the island arc's goes: kept, its ridge stays ground in `S0` and
/// the arc's own edifice stands on it, a continuous ridge and not a chain (`causal-belts-arc-cores-2026-12-15/README.md`,
/// section 3). Must never drop a stamp the belt does not replace.
fn belt_replaces_stamp(kind: u8, front: bool) -> bool {
    kind == cartalith_terrain::btype::COLLISION || kind == cartalith_terrain::btype::SUBDUCTION_OC || (front && kind == cartalith_terrain::btype::ARC_OO)
}

/// **The exact World Structure sea level with the island arcs' cells left out of the pool** (CB-4b, owner Ruling KR):
/// [`world_sea_level`] (exact) over the cells of `field` that `islands` ([`cartalith_terrain::belt::arc_islands`]) does not
/// mark, so the plains' sea level is the one the map would have without the arc's islands, which stand on arc crust and
/// not on the continent (`arc_islands` has the measurements). The islands are then land in addition to the archetype's
/// share (800 km seed 4: about +0.01 of the map). Must never be used where no island arc was drawn (the switch-off arm
/// keeps the reference's solve), and must never read an island cell.
fn world_sea_level_without(islands: &[bool], field: &[f32], continentality: f64) -> f64 {
    let pool: Vec<f32> = field.iter().zip(islands).filter(|&(_, &k)| !k).map(|(&v, _)| v).collect();
    world_sea_level(true, &pool, continentality)
}

/// **Whether the late breach leaves a cell out of its mask as deep sea** (CB-4, `tect.belt_causal`): true only where a
/// causal belt was drawn (`causal_drawn`) and the cell `h` lies more than the notch cap `max_depth` (field units, the
/// 50 m `OrogenTuning::breach_max_depth_m`) under `sea_level`: an enclosed forearc sea is a sea, not a hollow for
/// `orogen::breach_belt_pits` to fill (800 km seed 2, `generate_terrain_inner`'s late breach says more). Must never
/// answer true with `causal_drawn` false: the switch-off arm's mask is the old one, bit for bit.
fn breach_leaves_deep_sea(causal_drawn: bool, h: f32, sea_level: f64, max_depth: f64) -> bool {
    causal_drawn && f64::from(h) < sea_level - max_depth
}

/// **Orogen dissection** (owner Ruling CU item 1; the investigation's H1 step
/// (b), "stream power with uplift > 0 on the orogeny mask"): stream-power
/// incision run inside the belt only
/// ([`cartalith_erosion::stream_power_kernel_pinned_refreshed`]), with the
/// routing refreshed every `tune.dissect_refresh` iterations so the drainage
/// reorganises around the relief it cuts into dendritic valleys and spurs.
///
/// **Why.** The relief term alone (the first build's ridged term, measured
/// with it) left a crumpled surface with closed hollows (top-decile pits
/// 0.0006 -> 0.0025 on 71077345); the investigation's arm G
/// showed that the shipped light pass, frozen-routed and 9 iterations long,
/// cannot organise a drainage on its own. Measured on 71077345 (§7 of the
/// investigation): this pass at its defaults brings the pits back to the
/// world's own level (0.0009) and sharpens the valleys; doing it at half
/// resolution was cheaper but softer and left more pits (0.0035), so it runs
/// at full resolution.
///
/// **What it must never do.** Move anything outside the belt or any sea cell:
/// both are pinned (a Dirichlet base level), so valleys grade to the belt's
/// own forelands and coasts. Lower a land cell below `sea + 10 m` (the land
/// mask must not move). Let the kernel's final clamp at 1 flatten crests the
/// relief term lifted past 1: the kernel runs on the field scaled by one half
/// (the implicit update and the routing order are linear in height, and
/// deposition is off), and `orogen::soft_ceiling` saturates the top later.
/// Touch a causal belt CB-8 erodes: with `causal` (its zones) every zone cell is pinned too (study section 11.10,
/// "CB-8's build specification, rock-free", step 2).
#[allow(clippy::too_many_arguments)]
fn orogen_dissect(
    field: &mut [f32],
    belt: &[f32],
    gw: usize,
    gh: usize,
    world: bool,
    sea: f64,
    peak_m: f64,
    tune: &cartalith_terrain::orogen::OrogenTuning,
    causal: Option<&[u8]>,
) {
    let n = gw * gh;
    let Some(every) = std::num::NonZeroUsize::new(tune.dissect_refresh) else {
        return;
    };
    if tune.dissect_iters == 0 || belt.iter().all(|&v| v == 0.0) {
        return;
    }
    // CB-8: with `causal` (the zones of a causal belt CB-8 erodes) every zone cell is pinned too, so the stand-in
    // leaves the causal belt to CB-8 and still dissects the belts the causal pipeline does not draw. `None`: as before.
    let pinned: Vec<bool> = (0..n)
        .map(|i| belt[i] < tune.dissect_pin_below || (field[i] as f64) < sea || causal.is_some_and(|z| z[i] != cartalith_terrain::belt::zone::NONE))
        .collect();
    let mut work: Vec<f32> = field.iter().map(|&v| v * 0.5).collect();
    // No rock resistance and no climate term: the incision rate is the
    // kernel's `K·A^m/L` alone (resist 0 makes the strength factor 1;
    // `climate_k` 0 makes the rain unread), and the "stress" argument is the
    // belt weight, which the kernel would turn into an uplift field were
    // `uplift` not 0 (uplift-on arms were measured and not kept: §7).
    let zeros = vec![0f32; n];
    let sp = StreamPowerParams {
        k: tune.dissect_k,
        uplift: 0.0,
        deposit: 0.0,
        climate_k: 0.0,
        iters: tune.dissect_iters as i32,
        resist: 0.0,
        g: 1.0,
        world,
        sea: sea * 0.5,
    };
    cartalith_erosion::stream_power_kernel_pinned_refreshed(&mut work, belt, &zeros, &zeros, gw, gh, &sp, &pinned, every);
    let floor = sea + cartalith_terrain::geology::m_to_norm(tune.floor_m, sea, peak_m);
    for i in 0..n {
        if !pinned[i] {
            let h0 = field[i] as f64;
            field[i] = (work[i] as f64 * 2.0).max(floor.min(h0)) as f32;
        }
    }
}

/// CB-8's inputs to the relief stage ([`orogen_relief_stage`]): a causal belt's drawn zones (`belt_rock`'s), its
/// envelope `E` in metres and its rise in field units (`BeltEnvelope::env_m`, `rise`), and the map's cell in km
/// (`PlanetFrame::cell_km`). Exists only where `tect.belt_causal` drew a belt and the relief stage runs.
#[derive(Clone, Copy)]
struct Cb8Ground<'a> {
    zone: &'a [u8],
    env_m: &'a [f32],
    rise: &'a [f32],
    cell_km: f64,
    /// CB-7's stage 6 (`tect.belt_rock`), which CB-8's rock read takes; `None`: rock-blind.
    beds: Option<&'a cartalith_terrain::geology::beds::BeltBeds>,
}

/// **The orogen relief stage** (owner Ruling CU item 1; CB-0; CB-8's steps 1-3 in `MOUNTAIN_BELT_REALISM_STUDY.md`
/// section 11.10, "CB-8's build specification, rock-free"), as [`generate_terrain_inner`] runs it after the substrate
/// and before volcanism: the relief term ([`cartalith_terrain::orogen::apply_orogen_relief`]), the dissection stand-in
/// ([`orogen_dissect`]) and, on a causal belt, CB-8's erosion ([`cartalith_terrain::belt::dissect::dissect`]).
/// Returns the belt weight the relief used (the late breach and the plateau protection read it).
///
/// `inp.zone` is CB-0's zone map (`None` without `tect.belt_causal`). With `cb8` (a causal belt drawn under the switch):
/// 1. the relief holds its gully term off every drawn zone ([`cb8_relief_zones`]), not only CB-0's folded and flat ones;
/// 2. the stand-in is pinned on every drawn zone cell (it still dissects outside them: the belts the causal pipeline does
///    not draw, and the fade band below);
/// 3. CB-8 erodes the belt's ground inside the zones, fading out over `belt::dissect::FADE_KM` past them (D12, Ruling
///    LA (ac)), cutting only to the sea level (Ruling LA (ag) (1)) and routing across the inland hollows under the sea
///    at their spill (D13, Ruling LA (ae)), floored at `sea + tune.floor_m` (D10, the stand-in's floor).
///
/// Why a function: so a test can run the stage's own wiring with a `tune` of its choosing (the call-site wirings were
/// untested: two mutants survived the build and a third the verifier's run, 2026-12-20). Without `cb8` every statement is
/// the stage as it was before CB-8, by control flow.
///
/// With CB-7's beds (`Cb8Ground::beds`), CB-8 reads the rock at every step (study section 11.11, G-R7, G-R8) at
/// `cartalith_terrain::geology::beds::ROCK_C`; at 0 it stays rock-blind by control flow. Returns, beside the belt
/// weight, CB-8's cut in metres per cell (empty without `cb8`), which the finished geology adds to stage 6's depth.
///
/// Must never move a zone cell by the relief term's gullies or by the stand-in when `cb8` is given, or let CB-8 lower a
/// cell under the lower of its input height and the floor.
fn orogen_relief_stage(
    field: &mut [f32],
    inp: &cartalith_terrain::orogen::OrogenInputs,
    cb8: Option<Cb8Ground>,
    tune: &cartalith_terrain::orogen::OrogenTuning,
) -> (Vec<f32>, Vec<f32>) {
    let relief_zone = cb8.map(|c| cb8_relief_zones(c.zone));
    let belt = cartalith_terrain::orogen::apply_orogen_relief(
        field,
        &cartalith_terrain::orogen::OrogenInputs { zone: relief_zone.as_deref().or(inp.zone), ..*inp },
        tune,
    );
    orogen_dissect(field, &belt, inp.gw, inp.gh, inp.world, inp.sea, inp.peak_m, tune, cb8.map(|c| c.zone));
    let mut cut_m = Vec::new();
    if let Some(c) = cb8 {
        let floor = inp.sea + cartalith_terrain::geology::m_to_norm(tune.floor_m, inp.sea, inp.peak_m);
        let mpu = inp.peak_m / (1.0 - inp.sea).max(1e-6);
        let rock = c.beds.filter(|_| cartalith_terrain::geology::beds::ROCK_C != 0.0).and_then(|b| b.erosion(c.zone, mpu));
        let cut = cartalith_terrain::belt::dissect::dissect(
            field,
            &cartalith_terrain::belt::dissect::DissectInputs {
                gw: inp.gw,
                gh: inp.gh,
                world: inp.world,
                cell_km: c.cell_km,
                env_m: c.env_m,
                zone: c.zone,
                rise: c.rise,
                sea: inp.sea,
                floor,
                rock: rock.as_ref(),
            },
        );
        if c.beds.is_some() {
            cut_m = cut.iter().map(|&v| (f64::from(v) * mpu) as f32).collect();
        }
    }
    (belt, cut_m)
}

/// **CB-8's zone map for the relief stage** (study section 11.10, "CB-8's build specification, rock-free", step 1):
/// every drawn zone read as one whose gully term [`cartalith_terrain::orogen::gully_zone`] holds off (the fold belt's
/// code), so the relief adds no gullies anywhere on a causal belt CB-8 erodes, ramped at the zones' edge as CB-0's are;
/// `NONE` stays `NONE`, so the lift is held off exactly where it was. Why: every surface the Python measured CB-8 on
/// carried no gully term; O5 (gullies in the crystalline core, study section 11.9) is the owner's on CB-8's frames, and
/// keeping them is passing the zones unchanged. Must never turn a `NONE` cell into a zone, or the reverse.
fn cb8_relief_zones(zone: &[u8]) -> Vec<u8> {
    use cartalith_terrain::belt::zone::{FOLD_BELT, NONE};
    zone.iter().map(|&z| if z == NONE { NONE } else { FOLD_BELT }).collect()
}

/// The cells the late breach (`orogen::breach_belt_pits`, at the end of [`generate_terrain_inner`]) may lower, or
/// where it must fill raise: 1 for the dissected belt (belt weight at or over `pin`, every cell
/// [`orogen_dissect`] did not pin), 0 elsewhere. With `zone` (CB-0, `tect.belt_causal`; owner Rulings KK and KM,
/// `MOUNTAIN_BELT_REALISM_STUDY.md` sections 11.1 and 11.7) also every cell a belt zone covers: the BR-4 ablation
/// found the closed basins left in the belts sit in the fold belt, outside the belt weight's reach (`RESUME.md` of the
/// parked branch, section 7.3). Must never drop a cell the belt weight puts in, so the switch-off mask is the old one.
fn late_breach_cells(belt: &[f32], pin: f32, zone: Option<&[u8]>) -> Vec<u8> {
    belt.iter()
        .enumerate()
        .map(|(i, &b)| u8::from(b >= pin || zone.is_some_and(|z| z[i] != cartalith_terrain::belt::zone::NONE)))
        .collect()
}

/// `generate_terrain`'s body, with one test-only escape hatch:
/// `force_precarve_flow` restores the reference's own literal call order
/// (the pre-carve `computeFlow(true)` that the carve path never reads --
/// see its call site below and `DECISIONS.md` §7f). Nothing but
/// `precarve_flow_skip_leaves_generation_bit_identical` passes `true`; it
/// exists so that "the skip changes nothing" is a proof this crate can run
/// rather than an argument in a comment.
fn generate_terrain_inner(p: &WorldParams, force_precarve_flow: bool) -> WorldState {
    // **Engine init** -- see this module's "CPU worker threads" section
    // above. Must run before any `par_iter()` this function (or anything it
    // calls) reaches; a no-op after the first call this process.
    ensure_thread_pool();

    // `progress.rs`'s own doc comment carries the full banner->stage mapping
    // every `progress::advance` call below encodes. `begin_run` resets the
    // counter to stage 0 (Planet); Planet and Extent & scale both tick
    // through immediately since neither has real computation of its own in
    // this function (see the module doc for why).
    crate::progress::begin_run();
    crate::progress::advance(crate::progress::EXTENT_SCALE);

    let gw = p.gw;
    let gh = p.gh;
    let world = p.world;

    // `deriveFromWorldStructure()` (reference HTML lines 2528-2538): once a
    // World-Structure archetype is active, plates/velocity/volcano count
    // are ALWAYS the archetype-derived values, not independently
    // configurable -- these three overrides replace `p.tect.plates`/
    // `p.tect.vel`/`p.volc.count` wherever WS is enabled, everywhere below.
    let (tect_plates, tect_vel, volc_count) = world_structure_derived(p);
    // Refactor gate GT-trace (REFACTOR_PLAN.md G0-c): every `stage_trace!` in this function prints one line per stage
    // (names and ids from refactor-r0-2026-12-21/pipeline_dataflow.md) under the `stage-trace` feature and compiles to
    // nothing without it; each reads its arguments only.
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S1 init", "tect_plates" => tect_plates, "tect_vel" => tect_vel, "volc_count" => volc_count);

    // ---- buildTectonicSubstrate (reference HTML lines 3396-3462) ----
    // World structure (stage 2): the continentality field is this stage's
    // own product, and it precedes the real tectonics work below despite
    // sharing this banner with it (`progress.rs`'s own doc comment).
    crate::progress::advance(crate::progress::WORLD_STRUCTURE);
    // generateContinentalityField(): a no-op (`None`) at World-Structure's
    // default `enabled:false` -- bit-identical to omitting it entirely.
    let continental_field = if p.world_structure.enabled {
        Some(generate_continentality_field(
            gw,
            gh,
            world,
            p.tect.seed,
            p.world_structure.continentality,
            p.world_structure.fragmentation,
        ))
    } else {
        None
    };
    let world_structure_arg = continental_field.as_ref().map(|cf| WorldStructure {
        ocean_depth: p.world_structure.ocean_depth,
        continental_field: cf.as_slice(),
    });
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S2 continentality", "continental_field" => continental_field);

    // Tectonics (stage 3): plates, stress, flexure, resistance and the
    // finished height field, through `compute_height`/`normalize_field`
    // below -- the rest of the "buildTectonicSubstrate" banner once World
    // structure's own slice (just above) is subtracted from its front.
    crate::progress::advance(crate::progress::TECTONICS);

    let mut gpu_stages_used: Vec<String> = Vec::new();

    // ---- GPU_LAYER_INTEGRATION_SCOPE.md milestone 6: opt-in partial-GPU
    // substrate path. `p.use_gpu=false` (the default) takes the exact same
    // code path as before this milestone -- every `if p.use_gpu` branch
    // below is additive, never altering the `else` arm's behaviour.
    //
    // Milestone 8 (context reuse): one `GpuDevice` is requested here, once,
    // and threaded through every stage below via the `_with` wrappers --
    // milestone 6 found each of the five GPU dispatches paying its own
    // ~1.3-1.4s adapter/device handshake independently, the dominant cost
    // at every size this port ships at by default below 2048x2048. A
    // `None` here (no adapter, or device-creation failure) makes every
    // stage below fall through to its existing CPU fallback exactly as it
    // did before this milestone -- one failure point instead of five
    // independent (and independently wasteful) retries of a failing
    // handshake.
    //
    // Multi-GPU (`GUI_GAP_REGISTER.md` PR-01/PR-02/PR-04/PR-05): the single
    // `init_gpu_shared_device()` call became `init_gpu_device_set()`, which
    // honours the process-wide device selection and multi-GPU mode. With no
    // preference set -- the default, and what every existing test and every
    // untouched install has -- the set holds exactly one device, obtained by
    // the exact same `PowerPreference::HighPerformance` request as before,
    // so nothing below changes. `gpu_allowed_for_grid` is the VRAM budget
    // gate and is unconditionally `true` while no budget is set.
    //
    // `supports_grid` is the second gate, and it is a *hard device* limit
    // rather than the user-set budget `gpu_allowed_for_grid` applies: a
    // whole-grid dispatch binds a `gw*gh*f32` storage buffer, and a device
    // opened with limits below that does not fail softly -- `create_bind_group`
    // raises a wgpu validation error, which panics, which takes the Godot
    // process down (`cartalith-rust-conventions`). Found by measurement, not by
    // reading: `use_gpu = true` at 8192² (a `RESOLUTION_PRESETS` entry, with the
    // shell's GPU default of on) died on exactly that during
    // `PERFORMANCE_BENCHMARKS.md`'s run. `cartalith-gpu` now opens devices at
    // the adapter's own ceilings, which covers every size this port offers on
    // real hardware; this check is what makes an adapter that still cannot
    // reach a size fall back to CPU (`HARDWARE_ACCELERATION.md` §27) instead.
    let gpu_set = open_gpu_set(p);

    // What this generation actually opened, for `diagnostic_report.gd` to
    // report instead of inferring (owner ruling 19, 2026-09-06, deleted the
    // Performance window this used to be read for; the reading moved to
    // Diagnostics). Recorded HERE and not beside the
    // `record_usage` call at the tail of this function: that one is inside an
    // `if let Some(set)`, so a CPU-only run would leave the last GPU run's
    // reading standing. Every path through this line has just decided, so
    // both answers -- a backend, or "no device at all" -- are written on every
    // call. See `multi::record_opened_backend`.
    cartalith_gpu::record_opened_backend(gpu_set.as_ref());

    // Flow accumulation is CPU on both paths (Ruling EZ item 3,
    // [`GPU_PATH_KERNELS`]): the milestone 9 kernel gave the same bits on the
    // PC, the 6T and the Pad 3, but was slower than the CPU on the Pad (132
    // against 101 ms), and the app's defaults (rough routing) never reached
    // it anyway. Its pipeline is therefore no longer built per world either.
    // Ruling ER: the routing roughness, built once and handed to every flow
    // routing below and to the channel network, so the accumulation tree and
    // the channel tree are one tree. `None` (rough routing off, or no
    // integrated drainage) is plain D8: every call below is then the call it
    // was before, cell for cell.
    let rough = roughness_for(p);
    let rough_seed = rough.as_ref().map(|_| p.tect.seed as i64);
    // The basin-routing tilt (2026-11-13; `WorldParams::basin_routing`), the
    // same for every routing surface below so the accumulation and channel
    // trees are one tree. `Breadth` (off, or no integrated drainage) is the
    // surface every call below built before, cell for cell.
    let tilt = fill_tilt_for(p);
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S3 routing", "gpu_set" => gpu_set.is_some(), "rough_seed" => rough_seed, "tilt" => format!("{tilt:?}"));

    // The tectonic substrate, warp to `normalize_field`: one function shared
    // with the New World preview (`preview::land_mask`), so the two can never
    // run different copies of it (`NEW_WORLD_PREVIEW_PROPOSAL.md` §7 risk 2).
    let Substrate { plates, plate_id, stress, base_raw, age_field, field, oro, window, belt_rock, mut belt_env } = tectonic_substrate(
        p,
        tect_plates,
        tect_vel,
        world_structure_arg,
        p.map_width_km,
        gpu_set.as_ref(),
        &mut gpu_stages_used,
    );
    let mut field = field;
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S4 substrate", "field" => field, "plate_id" => plate_id, "base_raw" => base_raw, "age_field" => age_field, "oro" => oro, "window" => window);
    // CB-3 (`tect.belt_causal`, a causal belt drawn): the sea level the substrate levelled the ground against (study
    // section 11.1, stage 3, step 1, `S0`'s), `None` everywhere else. The world does not keep it: every level below is
    // solved after the volcanoes (section 11.8's fallback for bar B13a: kept, `S0`'s level left a rim of land a few metres
    // high round the coasts, +0.010 of the map on 3 200 km 31337 and +0.007 on 71077345, measured 2026-12-14, against
    // 0.005), on the exact order statistic under the switch (`solve_sea` below). Read to skip the old remap site and to
    // choose the solve; the rest of stage 3's record is a harness's.
    // CB-4b (owner Ruling KR): the cells an island arc raised out of `S0`'s sea stand on arc crust, so the solve leaves
    // them out of its pool (`belt::arc_islands` says why); empty off the front tier.
    let arc_islands: Option<Vec<bool>> = belt_env
        .as_ref()
        .filter(|b| b.front)
        .map(|b| cartalith_terrain::belt::arc_islands(&b.raw0, &field, &b.arc, b.sea, 1.0 - p.world_structure.continentality))
        .filter(|m| m.iter().any(|&k| k));
    let causal_sea = belt_env.as_ref().map(|b| b.sea);
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S5 arc islands", "arc_islands" => arc_islands, "causal_sea" => causal_sea);
    // CB-4 (`tect.belt_causal`, a causal belt drawn; owner decision 2026-12-15): the world's own sea level, solved after
    // the volcanoes, is the exact order statistic (`cartalith_terrain::exact_world_structure_sea_level`) and not the
    // reference's 2 000-bin histogram, whose coast bin goes whole to land (B13a on 3 200 km 31337: +0.0073 at the solve).
    // Every other world, the switch off included, keeps the reference's solve, golden-pinned, by control flow.
    let solve_sea = |f: &[f32]| match &arc_islands {
        Some(m) => world_sea_level_without(m, f, p.world_structure.continentality),
        None => world_sea_level(causal_sea.is_some(), f, p.world_structure.continentality),
    };
    // ---- OROGEN RELIEF (Ruling CU item 1; `TectonicParams::orogen_relief`) ----
    // After the substrate and before volcanism, so the cones stand on the
    // ridged belt. Off (the parity path) nothing here runs. The term reads
    // `compute_height`'s own uplift term `t` (rebuilt here exactly as that
    // function forms it) and judges land against the sea level this world will
    // be split at: `p.sea_level` on a classic world, the archetype's histogram
    // anchor otherwise (re-taken after volcanism below; the term never moves a
    // cell across the split, so the anchor's sea/land count is unchanged).
    let mut orogen_belt: Option<Vec<u8>> = None;
    // The belt weight itself, kept for Ruling IH's plateau protection (`hypsometry_earth`) only.
    let mut belt_weight: Option<Vec<f32>> = None;
    // CB-7 (`tect.belt_rock`): stage 6 and CB-8's cut in metres, carried to the geology stage; `None` with it off.
    let mut cb7_rock: Option<(cartalith_terrain::geology::beds::BeltBeds, Vec<f32>)> = None;
    if p.tect.orogen_relief {
        let t: Vec<f32> = match oro.as_deref() {
            Some(o) => o.iter().zip(&stress.stress_field).map(|(&o, &s)| (o as f64 + (s as f64).min(0.0)) as f32).collect(),
            None => stress.stress_field.clone(),
        };
        let sea0 = if p.world_structure.enabled {
            apply_world_structure_sea_level(&field, p.world_structure.continentality)
        } else {
            p.sea_level
        };
        let tune = cartalith_terrain::orogen::OrogenTuning::default();
        // CB-0 (`tect.belt_causal`, Rulings KK and KM): the zones the belt drew, where one was drawn (`belt_rock` is
        // `None` on Classic worlds, without a planet frame and where Ruling KF's gate kept the stamps). Off, `None`,
        // and the relief and the breach below are as before by control flow.
        let causal_zone = belt_rock.as_ref().filter(|_| p.tect.belt_causal).map(|(zone, _, _)| zone.as_slice());
        // CB-8 (study section 11.10, "CB-8's build specification, rock-free", steps 1-3): where a causal belt is drawn,
        // `None` with the switch off or no causal belt drawn ([`orogen_relief_stage`] says what it changes).
        let cb8 = belt_env
            .as_ref()
            .zip(belt_rock.as_ref())
            .filter(|(b, _)| p.tect.belt_causal && !b.rise.is_empty())
            .map(|(b, (zone, _, frame))| Cb8Ground { zone, env_m: &b.env_m, rise: &b.rise, cell_km: frame.cell_km, beds: b.beds.as_ref() });
        let (belt, cut_m) = orogen_relief_stage(
            &mut field,
            &cartalith_terrain::orogen::OrogenInputs {
                gw,
                gh,
                world,
                seed: p.tect.seed,
                map_width_km: p.map_width_km,
                peak_m: p.peak_m,
                sea: sea0,
                t: &t,
                irregular: p.tect.orogen_gully_irregular,
                zone: causal_zone,
            },
            cb8,
            &tune,
        );
        // CB-7: stage 6 and CB-8's cut, for the finished geology (G-R8).
        cb7_rock = belt_env.as_mut().and_then(|b| b.beds.take()).map(|b| (b, cut_m));
        orogen_belt = Some(late_breach_cells(&belt, tune.dissect_pin_below, causal_zone));
        if p.hypsometry_earth {
            belt_weight = Some(belt);
        }
    }
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S6 orogen relief", "ran" => p.tect.orogen_relief, "field" => field, "orogen_belt" => orogen_belt, "belt_weight" => belt_weight, "cb7_cut_m" => cb7_rock.as_ref().map(|c| &c.1));
    drop(oro);
    // Stage 3's record served the relief stage (CB-8) and the sea solve's choice; nothing below reads it.
    drop(belt_env);
    // Was computed between heterogeneity and orogeny, inside what is now the
    // substrate; moved after it unchanged. A pure function of `plate_id`,
    // `plates` and `age_field`, all final before it in either position, and
    // nothing in the substrate reads it -- so the order cannot change a byte
    // (verified: `nwprev_generate_identity`, NWP-1 acceptance (i)).
    // BR-1: in a window the crust is per cell (`base_raw`), not per plate.
    let mut resistance_field = if window {
        cartalith_terrain::planet_window::resistance_from_crust(&base_raw, &age_field)
    } else {
        compute_resistance(gw, gh, &plate_id, &plates, &age_field)
    };
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S7 resistance", "resistance_field" => resistance_field);

    // ---- volcanism + craters (reference HTML lines 3365-3369) ----
    crate::progress::advance(crate::progress::VOLCANISM);
    let mut volcanic_field = vec![0f32; gw * gh];
    let mut impact_field = vec![0f32; gw * gh];
    // GF-1: with the geology model on, the stampers also record each edifice
    // and its setting (arc/rift/hotspot), which they otherwise discard after
    // placement. Recording only -- `field` and `volcanic_field` are the same
    // bytes either way. Dropped once the geology stage has read it.
    let mut volcano_trace = (p.geology_model && volc_count > 0).then(|| cartalith_terrain::VolcanoTrace::new(gw * gh));
    if volc_count > 0 {
        // `EdificeModel::Reference` is `stampOneVolcano` exactly; the
        // morphological model is opt-in and needs its own owner ruling before
        // it can be the default. See `VolcanismParams::edifice_model`.
        let edifice = if p.volc.edifice_model && p.volc.morphometry {
            // VA-5: the stamp's normalised heights stand at `peak_m / (1 -
            // sea)` metres per unit (`cartalith_terrain::geology::m_to_norm`'s
            // relation), with the sea level as configured -- a World
            // Structure archetype re-anchors it later, after the stamps.
            // Ruling CX item 4: with the grid-aware cinder law, the metres
            // per unit the FINAL field will have -- on a World Structure
            // world the sea is re-anchored after the stamps
            // (`apply_world_structure_sea_level`, below), so it is estimated
            // here from the same rule on the pre-volcano field. Measured: on
            // 24601's archipelago the configured sea gave 6 897 m per unit
            // where the final field has 12 557, so every cone the law sized
            // stood about 1.8 times as steep as intended (H/W 0.28, mean
            // flank 44°, past scoria's angle of repose); with the estimate,
            // H/W 0.167 and 29.9°. Without the law the configured sea is
            // kept, VA-5's arithmetic exactly.
            let sea_for_scale = if p.volc.cinder_grid_law && p.world_structure.enabled {
                cartalith_terrain::apply_world_structure_sea_level(&field, p.world_structure.continentality)
            } else {
                p.sea_level
            };
            cartalith_terrain::EdificeModel::Morphometric { m_per_unit: p.peak_m / (1.0 - sea_for_scale).max(1e-6), cinder_grid_law: p.volc.cinder_grid_law, gully_by_kind: p.volc.gully_by_kind, cinder_floor_cull: p.volc.cinder_floor_cull }
        } else if p.volc.edifice_model {
            cartalith_terrain::EdificeModel::Morphological
        } else {
            cartalith_terrain::EdificeModel::Reference
        };
        // stampVolcanoes() (reference HTML lines 3474-3478): dispatches on
        // state.volc.provinces, JS default true.
        if p.volc.provinces {
            cartalith_terrain::stamp_volcanoes_provinces_traced(
                gw,
                gh,
                p.tect.seed as u32,
                p.map_width_km,
                p.peak_m,
                &stress.boundary_mask,
                &stress.stress_field,
                p.volc.exclude_transform.then_some(&stress.boundary_type[..]),
                &plate_id,
                &plates,
                volc_count,
                p.volc.age,
                &mut field,
                &mut volcanic_field,
                edifice,
                volcano_trace.as_mut(),
                p.tect.orogen_relief,
            );
        } else {
            cartalith_terrain::stamp_volcanoes_simple_traced(
                gw,
                gh,
                p.tect.seed as u32,
                p.map_width_km,
                p.peak_m,
                &stress.boundary_mask,
                volc_count,
                p.volc.age,
                &mut field,
                &mut volcanic_field,
                edifice,
                volcano_trace.as_mut(),
                p.tect.orogen_relief,
            );
        }
    }
    // Owner Ruling DB item 1 (2026-10-25): every rift edifice records the
    // trend of the plate boundary it sits on (`rift_trend`), read from this
    // generation's own plate field, which nothing after this point keeps.
    // Recorded beside the edifice only: no field value moves, and every other
    // setting keeps `None`.
    if let Some(t) = volcano_trace.as_mut() {
        for e in t.edifices.iter_mut().filter(|e| e.setting == cartalith_terrain::VolcanicSetting::Rift) {
            e.rift_bearing = cartalith_terrain::rift_trend::rift_trend(&plate_id, &plates, gw, gh, world, e.cx, e.cy);
        }
    }
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S8 volcanism", "field" => field, "volcanic_field" => volcanic_field, "edifices" => format!("{:?}", volcano_trace.as_ref().map(|t| &t.edifices)));
    // Craters as a density over the map's real area, not an absolute count
    // (`DECISIONS.md` §7l). `physical_model: false` restores the reference's
    // own path exactly.
    let crater_d_min = cartalith_terrain::crater_min_diameter_km(p.map_width_km, gw);
    let crater_count = if p.crater.physical_model {
        let height_km = p.map_width_km * gh as f64 / gw.max(1) as f64;
        cartalith_terrain::auto_crater_count(
            p.tect.seed as u32,
            p.crater.count,
            p.map_width_km * height_km,
            crater_d_min,
            p.crater.surface_age_myr,
        )
    } else {
        p.crater.count
    };
    stamp_craters(
        gw,
        gh,
        p.tect.seed as u32,
        p.map_width_km,
        p.planet.g,
        crater_count,
        p.crater.age,
        p.crater.physical_model,
        crater_d_min,
        // One geological exposure age drives both how many craters accumulated
        // and how far each has since relaxed -- see
        // `cartalith_terrain::crater_degradation_tau`. Inert under
        // `physical_model: false`.
        p.crater.surface_age_myr,
        // One world, one diffusivity: crater relaxation is the same physics as
        // `hillslope_diffuse` (`DECISIONS.md` §7m) at a different scale, so it
        // reads the same coefficient rather than a private anchor -- owner
        // ruling 2, 2026-09-02, §7l-ii. Read RAW, not through
        // `hillslope_extent_scale`: that correction is a discretisation fix for
        // the one-cell Laplacian below, while `crater_degradation_tau` works in
        // km and Myr and wants the physical quantity. Read whether or not
        // `passes.hillslope` is on, because a diffusivity is a property of the
        // landscape rather than of which passes the user enabled. Also inert
        // under `physical_model: false`.
        p.passes.diffuse_d,
        // The grey-bar fix (owner, 2026-12-21: "Fix the grey bar", and "Shouldn't
        // be behind a switch, default behaviour"): with H2's soft top on, a
        // crater clamps only the cells it changed, and only at the bottom, so
        // it no longer flattens soft-top volcano ground to a rectangle of 1.0.
        // Gated on the same condition the volcano stamps' `soft_top` is (the
        // orogen switch), which is what put ground above 1 before this stage
        // and what saturates the top after it (`soft_ceiling_to` below). Off,
        // the reference's square-window clamp runs unchanged.
        p.tect.orogen_relief,
        &mut field,
        &mut impact_field,
    );
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S9 craters", "field" => field, "impact_field" => impact_field, "crater_count" => crater_count);
    // H2 (Ruling CU item 1, app-side): with the orogen switch on, the stamps
    // above did not cut summits flat at 1 (`soft_top`) and the relief term may
    // have lifted crests past 1, so the top saturates smoothly here first; the
    // clamp below then bounds only the bottom. Off, the clamp alone runs, as
    // the reference does.
    //
    // Ruling DB item 3 (`TectonicParams::high_ceiling`): the same smooth top
    // saturating toward `orogen::high_ceiling_top(sea_level)` instead of 1 --
    // twice the world's land range above the sea, so twice `peak_m` in metres
    // whatever the sea level. Because that top depends on the sea level, the
    // sea level is settled first, and from the field as the old top would
    // have left it (through `soft_ceiling` and the clamp at 1): the World
    // Structure solve bins the histogram over the field's own min..max, so a
    // higher maximum would widen every bin and move the threshold by up to
    // one bin, which moves coasts on a flat archipelago (Ruling DA's
    // cone-scaling trial failed 24601's bars this way). Read through the old
    // top, the solve sees the same numbers as before, so the sea level is
    // identical by construction. Off, the order is the reference's: top,
    // clamp, then the solve on the clamped field.
    let high_top = p.tect.orogen_relief && p.tect.high_ceiling;
    let early_sea: Option<f64> = if high_top {
        Some(if p.world_structure.enabled {
            let old_top: Vec<f32> = field
                .iter()
                .map(|&v| (cartalith_terrain::orogen::soft_ceiling(v as f64) as f32).clamp(0.0, 1.0))
                .collect();
            solve_sea(&old_top)
        } else {
            p.sea_level
        })
    } else {
        None
    };
    // Ruling IE (`WorldParams::peak_earth`): the cones are capped near 1.3x `peak_m`, not twice it.
    let headroom = if p.peak_earth { cartalith_terrain::orogen::EARTH_CONE_HEADROOM } else { cartalith_terrain::orogen::HIGH_CEILING_HEADROOM };
    let top = early_sea.map_or(1.0, |s| cartalith_terrain::orogen::high_ceiling_top_with(s, headroom));
    if p.tect.orogen_relief {
        for v in &mut field {
            *v = cartalith_terrain::orogen::soft_ceiling_to(*v as f64, top) as f32;
        }
    }
    // The clamp bounds the bottom at 0 and the top at the world's ceiling: 1
    // as the reference clips, or the higher top under Ruling DB (where the
    // saturation above already holds the field under it).
    let world_top = top as f32;
    for v in &mut field {
        *v = v.clamp(0.0, world_top);
    }
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S10 ceiling", "field" => field, "world_top" => world_top, "early_sea" => early_sea);

    // applyWorldStructureSeaLevel() (reference HTML lines 2603-2617): a
    // no-op at World-Structure's default `enabled:false` -- `sea_level`
    // stays `p.sea_level` unchanged. When enabled, re-anchors sea level
    // against the ACTUAL generated field's histogram so the archetype's
    // promised land fraction holds regardless of how tectonicEnergy/
    // oceanDepth reshaped the height distribution -- everything from here
    // down reads `sea_level`, not `p.sea_level`. Under Ruling DB the level
    // was settled above (`early_sea`), from the old-top field. CB-3: under a
    // causal belt too (`causal_sea` above says why).
    let sea_level = if let Some(s) = early_sea {
        s
    } else if p.world_structure.enabled {
        solve_sea(&field)
    } else {
        p.sea_level
    };
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S11 sea level", "sea_level" => sea_level);

    // ---- Ruling IH: land heights toward Earth's curve (`WorldParams::hypsometry_earth`) ----
    // Here because it needs the settled sea level (the land/sea split it must keep) and must come
    // before every stage that reads relief: the geology column, erosion, rivers, lakes, climate,
    // glaciers and settlements all then see one terrain (`HEIGHT_DISTRIBUTION_SCOPE.md` §4 rejects
    // a metres-only remap, H3, because a field that erodes as a plateau and draws as a lowland
    // disagrees with itself). After the World Structure solve, so the solve reads the field it
    // always read and the coast is the same. Off, nothing runs.
    // The protection weight: the orogen belt (its plateaus) or a volcanic edifice (its own
    // proximity weight, `volcanic_field`), whichever is larger, so the crests -- range summits and
    // the cones that are most worlds' highest points -- keep their heights (Ruling IH).
    // The land the remap kept, so the coast can be held end to end (below, before `WorldState`).
    // CB-3 (`tect.belt_causal`, a causal belt drawn): the land was levelled in the substrate, before the envelope joined
    // (`causal_sea` is that branch's sea level), and nothing levels it again here; the coast hold still runs.
    let mut land_at_remap: Option<Vec<bool>> = None;
    if p.hypsometry_earth {
        land_at_remap = Some(field.iter().map(|&h| h as f64 > sea_level).collect());
    }
    if p.hypsometry_earth && causal_sea.is_none() {
        // Ruling II (`WorldParams::hypsometry_ii`): the belt's protection spread outward so the
        // plateau's drop to the plain is not a wall, and each basin's depth kept below its sill.
        // Off, the belt's own weight and no basin rule: exactly Ruling IH's remap.
        let skirt = belt_weight.as_deref().map(|b| {
            if p.hypsometry_ii {
                let r = (cartalith_terrain::hypsometry::SKIRT_KM / (p.map_width_km / gw as f64)).round().max(0.0) as i64;
                cartalith_terrain::hypsometry::soften_belt_skirt(b, gw, gh, r, world)
            } else {
                b.to_vec()
            }
        });
        let protect: Vec<f32> = match skirt.as_deref() {
            Some(b) => b.iter().zip(&volcanic_field).map(|(&b, &v)| b.max(v)).collect(),
            None => volcanic_field.clone(),
        };
        // Ruling KQ (d) (`WorldParams::hypsometry_kq`): only where belts were drawn in km. Classic worlds and shut gates
        // also reach `GAMMA_MAX` now and then, and their heights are the ones Rulings KI and KJ accepted.
        level_land(p, &mut field, sea_level, Some(&protect), p.hypsometry_kq && belt_rock.is_some(), None, gw, gh, world);
    }
    drop(belt_weight);
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S12 land remap", "ran" => p.hypsometry_earth && causal_sea.is_none(), "field" => field, "land_at_remap" => land_at_remap);

    // ---- VA-6 old volcano kinds (calderas, the supervolcano) ----
    // After the sea level is settled, so a World Structure world's solve
    // reads the field without them and no coast moves through it; before the
    // geology column and erosion, which act on them as on every edifice.
    // Each is off in `WorldParams::defaults`, so the parity path skips them
    // by control flow. See `VolcanismParams::kind_caldera`. The flood basalt
    // (Ruling DJ item 4) is render-only and placed with the late kinds.
    // The supervolcano's site, kept for its table row, which is written
    // after the geology column has read the stamped rows (so the column
    // reads exactly the rows it read before the ruling).
    let mut super_site: Option<cartalith_terrain::volcano_kinds::SuperSite> = None;
    if let Some(t) = volcano_trace.as_mut() {
        let cell_km = p.map_width_km / gw as f64;
        let m_per_unit = p.peak_m / (1.0 - sea_level).max(1e-6);
        if p.volc.kind_caldera && p.volc.edifice_model && p.volc.morphometry {
            cartalith_terrain::volcano_kinds::reprofile_calderas(gw, gh, &mut field, &mut t.edifices, cell_km, world_top);
        }
        let drift = |x: f64, y: f64| {
            let pid = plate_id[(y as usize).min(gh - 1) * gw + (x as usize).min(gw - 1)] as usize;
            plates[pid].vy.atan2(plates[pid].vx)
        };
        if p.volc.kind_supervolcano
            && let Some(s) = cartalith_terrain::volcano_kinds::supervolcano_site(&t.edifices, &field, &base_raw, gw, gh, sea_level, cell_km, &drift, p.volc.kinds_force_rare)
        {
            cartalith_terrain::volcano_kinds::stamp_supervolcano(&mut field, &mut volcanic_field, gw, gh, &s, m_per_unit, world_top, p.volc.super_scalloped_rim);
            super_site = Some(s);
        }
    }
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S13 old volcano kinds", "field" => field, "volcanic_field" => volcanic_field, "super_site" => format!("{super_site:?}"), "edifices" => format!("{:?}", volcano_trace.as_ref().map(|t| &t.edifices)));

    // ---- GEOLOGY (GF-1, `GEOLOGY_FIRST_SCOPE.md` §2.4, §3.1) ----
    // After volcanism, craters, the clamp and sea level; before the first
    // flow. Every input is final here and none is a product of erosion or of
    // climate -- which is what makes this the model and not the legacy
    // `build_lithology` label (defined on the finished, eroded, rained-on
    // surface). With `geology_processes` on (GF-2) the landform calls below
    // read it through `RockContext` (§4.1, §4.2, §4.9).
    let mut geology = if p.geology_model {
        let row_lat: Vec<f64> =
            (0..gh).map(|y| cartalith_climate::lat_at(y, gh, world, p.climate.lat_n, p.climate.lat_s)).collect();
        Geology::Column(Box::new(cartalith_terrain::geology::build_geology(&cartalith_terrain::geology::GeologyInputs {
            gw,
            gh,
            world,
            seed: p.tect.seed,
            field: &field,
            sea_level,
            peak_m: p.peak_m,
            crust: &base_raw,
            boundary_mask: &stress.boundary_mask,
            boundary_type: &stress.boundary_type,
            volcanic_field: &volcanic_field,
            volcano: volcano_trace.as_ref(),
            row_lat_deg: &row_lat,
            blur_r: p.tect.blur_r,
            // LB-4 (owner Ruling KE LD5): where BR-2's belts were drawn, a collision's rock follows their zones in km.
            // CB-7 (`tect.belt_rock`): stage 6 cut as CB-8 cut it (`None` with the switch off: LB-4 as before).
            belt: belt_rock.as_ref().map(|(zone, fold, frame)| cartalith_terrain::geology::BeltRock {
                zone,
                frame: *frame,
                fold,
                cb7: cb7_rock.as_ref().map(|(beds, cut_m)| cartalith_terrain::geology::Cb7Rock { beds, cut_m }),
            }),
        })))
    } else {
        Geology::Absent(GeologyAbsent::ModelOff)
    };
    // VA-1: keep the edifice table (small: one record per volcano) and drop
    // the per-cell winner, which nothing after the geology stage reads. An
    // empty table is no record (`WorldState::volcanoes`' doc).
    let mut volcanoes = volcano_trace.take().map(|t| t.edifices).filter(|e| !e.is_empty()).map(Arc::new);
    drop(volcano_trace);
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S14 geology", "rock_top" => geology.column().map(|c| &c.rock_top), "rock_sub" => geology.column().map(|c| &c.rock_sub), "contact" => geology.column().map(|c| &c.contact), "regolith" => geology.column().map(|c| &c.regolith), "volcanic_setting" => geology.column().map(|c| &c.volcanic_setting), "volcanoes" => format!("{volcanoes:?}"));
    // GF-2: whether the landform processes below read the column. Off
    // whenever the column is absent (`geology_model` off: the parity path) or
    // `geology_processes` is off (the app today, §5.6) -- and then every call
    // below is the legacy statement, verbatim.
    let rock_on = p.geology_processes && geology.column().is_some();
    let rock = RockContext {
        on: rock_on,
        contrast: p.tect.resist,
        r_expose: cartalith_terrain::geology::m_to_norm(cartalith_terrain::geology::R_EXPOSE_M, sea_level, p.peak_m) as f32,
        // GF-7 (§4.12): the clock shares the rock gate, so with the processes
        // off (the app today) or at τ = 1 every count below is today's.
        clock: geo_clock::GeoClock::new(rock_on, p.geo_age),
        // 1.0 unless Ruling DB's higher ceiling is on (`world_top` above).
        top: world_top,
    };

    // ---- CONSTRUCTION (GF-11, `GEOLOGY_FIRST_SCOPE.md` §4.14, §4.16) ----
    // With the relief switch on (and the rock gate, which it needs): lower
    // the structural surface through the column just derived from it, fill
    // what that opens, and record the structural surface on the column. The
    // priming flow and climate below then read the constructed surface
    // (§4.16's order). Off, this block is skipped and nothing below differs.
    if rock_on && p.relief_model {
        if let Some(column) = geology.column_mut() {
            if p.world_structure.enabled {
                // The budget's orogeny term is not available here, and GF-11
                // was measured without world-structure; see the variant.
                column.construction =
                    cartalith_terrain::geology::Construction::Skipped(cartalith_terrain::geology::ConstructionSkip::WorldStructureOn);
            } else {
                // A skip (no land, no two-layer land) is recorded on the
                // column by the call itself, and leaves `field` untouched.
                let _ = cartalith_erosion::construct_relief(
                    &mut field,
                    column,
                    &cartalith_erosion::ConstructionInputs {
                        gw,
                        gh,
                        world,
                        sea: sea_level,
                        peak_m: p.peak_m,
                        blur_r: p.tect.blur_r,
                        // The clock's clamped τ, the same value every count
                        // under the gate reads.
                        tau: rock.clock.age(),
                        contrast: p.tect.resist,
                        stress: &stress.stress_field,
                        boundary_mask: &stress.boundary_mask,
                        boundary_type: &stress.boundary_type,
                        crust: &base_raw,
                    },
                );
            }
        }
    }
    // Whether construction actually lowered this world. A requested but
    // skipped construction (its reason is on the column) leaves the light
    // pass to run as it does without the switch, so a skip yields the
    // processes-on world rather than one with no denudation at all.
    let constructed = matches!(
        geology.column().map(|c| &c.construction),
        Some(cartalith_terrain::geology::Construction::Built { .. })
    );
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S15 construction", "ran" => rock_on && p.relief_model, "constructed" => constructed, "field" => field);

    // ---- natural order: structural drainage -> climate -> discharge-
    // weighted drainage (reference HTML lines 3382-3386) ----
    // Every flow accumulation here is `compute_flow_with`, on both paths
    // (Ruling EZ item 3; milestone 9's GPU kernel is kept in `cartalith-gpu`
    // and measured by `gpu_divergence_bench`).
    //
    // Integrated drainage (`p.integrate_drainage`, `RC_ENGINE_CHANGES.md`
    // §6g): every flow accumulation below routes over the depression-filled
    // surface of the field *as it is at that call* -- the carve moves the
    // field between them, so each takes its own. `routing_view` borrows
    // `field` unchanged when the flag is off, so the off path is the old call.
    // The GPU kernel takes the surface the same way the CPU one does: it only
    // orders and picks receivers by the heights it is handed.
    let integrate = p.integrate_drainage;
    let flow_area = {
        let route = routing_view_with(&field, gw, gh, sea_level, world, integrate, tilt);
        compute_flow_with(gw, gh, &route, None, false, world, rough.as_ref())
    };
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S16 priming drainage", "flow_area" => flow_area);

    let climate_params = climate_params_for(p, sea_level);
    let mut temperature = compute_temperature(gw, gh, &field, None, &climate_params);

    let weather_params = weather_params_for(p, sea_level);
    // decl=0: refreshClimate()'s own simulateWeather(state.climate.wIters)
    // call passes no declination argument, which defaults to 0 (annual
    // mean, no seasonal tilt) -- reference HTML line 5154.
    // Weather is CPU on both paths (Ruling EZ item 3, [`GPU_PATH_KERNELS`]):
    // its GPU loop (milestone 7) differed between the devices measured (PC
    // `effcd018`, 6T `3bcde0dd`: `exp` and division precision) and was slower
    // than the CPU on both (PC 74 / 28 ms, 6T 414 / 359).
    let mut rainfall = simulate_weather_with(gw, gh, &field, p.climate.w_iters, 0.0, &weather_params, p.climate.rain_upsample());

    // applyClimateMoistureCorrectors() -- unconditional, see
    // cartalith-climate's own doc comment on this function.
    apply_climate_moisture_correctors_with(
        gw,
        gh,
        &field,
        &flow_area,
        &mut rainfall,
        sea_level,
        world,
        p.climate.lat_n,
        p.climate.lat_s,
        p.climate.zonal_k,
        p.climate.rain_upsample(),
    );
    // applyOceanCurrents() (reference HTML lines 5270-5288): gated on
    // p.climate.currents, off by default in this port -- see
    // WeatherParams::currents's own doc comment. computeSeasons() stays
    // deferred (module doc comment).
    if p.climate.currents {
        apply_ocean_currents(
            gw,
            gh,
            &field,
            &mut temperature,
            &mut rainfall,
            sea_level,
            world,
            p.climate.lat_n,
            p.climate.lat_s,
            sea_level_base_temps(p).0,
            sea_level_base_temps(p).1,
            p.planet.axial_tilt_deg,
            p.planet.rotation_hours,
            p.climate.wind_manual,
            p.climate.wind_dir_deg,
            p.climate.press_k,
            p.climate.current_k,
        );
    }
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S17 priming climate", "temperature" => temperature, "rainfall" => rainfall);

    // `computeFlow(true)` before `carveRiverValleys()` (reference HTML line
    // 8760). **Deliberate deviation from the reference's own call order,
    // disclosed here and in `DECISIONS.md` §7f rather than taken silently**
    // (`CLAUDE.md`): in JS `flowField` is a module global the renderer and
    // every overlay may read at any moment, so the reference has to keep it
    // current between the two ops. Here it is a *local*, and when
    // `p.carve_rivers` is on (the default) every statement in the carve
    // block below reads `field`, `pre`, `stress`, `resistance_field`,
    // `rainfall` and its own `flow_for_network` -- never `flow_discharge` --
    // before step (3) overwrites it wholesale. So on the default path the
    // call's result is discarded unread: 402 ms of a measured 4.83 s
    // generation at 2048^2 (~8 %), for a skip rather than an algorithm.
    //
    // When `carve_rivers` is off this call **is** the output, so the skip is
    // conditional, never unconditional.
    //
    // `gpu_stages_used` is unaffected: no flow call reaches the GPU (Ruling
    // EZ item 3).
    // `precarve_flow_skip_leaves_generation_bit_identical` holds all of this
    // to `assert_eq!` identity against the unskipped call order.
    let mut flow_discharge = if p.carve_rivers && !force_precarve_flow {
        Vec::new()
    } else {
        let route = routing_view_with(&field, gw, gh, sea_level, world, integrate, tilt);
        compute_flow_with(gw, gh, &route, Some(&rainfall), true, world, rough.as_ref())
    };
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S18 pre-carve discharge", "carve" => p.carve_rivers, "flow_discharge" => flow_discharge);
    if !p.carve_rivers {
        // No carve pass this run: the direct `flow_discharge` just computed
        // above IS Hydrology's whole output, and the climate priming pass
        // already run above (the "natural order" block) is never refreshed
        // again below -- so Erosion, Hydrology and Climate are all as done
        // as they are going to get. Erosion itself never actually computed
        // anything here (no light carve without `carve_rivers`), but the
        // standalone `passes.*` toggles below (velocity/glacial/coastal/
        // hillslope/evolveCoupled/sediment/tidal) are that same stage's own
        // work too and `advance` is monotonic, so ticking through here does
        // not hide any of it if one fires.
        crate::progress::advance(crate::progress::EROSION);
        crate::progress::advance(crate::progress::HYDROLOGY);
        crate::progress::advance(crate::progress::CLIMATE);
    }

    let mut channels = None;
    let mut stream_order = None;
    let mut river_mask = None;
    let mut river_floor = None;

    if p.carve_rivers {
        // ---- carveRiverValleys (reference HTML lines 8761-8789) ----
        // Erosion (stage 5): the light physical erosion pass below is this
        // stage's real, generation-time work (`progress.rs`'s own doc
        // comment on why the earlier climate-priming pass above gets no
        // bump of its own).
        crate::progress::advance(crate::progress::EROSION);
        // (1) light physical erosion pass -- natural, discharge-weighted
        // valley networks. `rainfall` here is still the PRE-carve field
        // JS computed above; refreshClimate() doesn't run again until
        // step (3), exactly matching the reference's own read order.
        let pre = field.clone();
        // `max(4, round(iters·0.6))` today; GF-7's clock scales it by τ
        // (linear, §4.12) only with the processes on and τ ≠ 1.
        let light_iters = rock.clock.light_pass_iters(p.stream.iters).n;
        let stream_params = StreamPowerParams {
            k: p.stream.k,
            uplift: p.stream.uplift,
            deposit: p.stream.deposit,
            climate_k: p.stream.climate_k,
            iters: light_iters,
            resist: p.tect.resist,
            g: p.planet.g,
            world,
            sea: sea_level,
        };
        // GF-11 (§4.16, Ruling BY): once construction has denuded the
        // surface (the relief switch on, and not skipped) these two do not run; GF-12's
        // uplift-driven stage, which §4.16 puts in their place, is not built
        // (Ruling BY item 1), so nothing replaces them. That is the arm
        // GF-11's pre-registered bars were measured on.
        // `p.streak.skip_light_pass` is the streak spike's ablation (off at both
        // boundaries; `StreakSpikeParams`): it removes exactly these two calls.
        if !constructed && !p.streak.skip_light_pass {
            rock.stream_power(&mut geology, &mut field, &stress.stress_field, &resistance_field, &rainfall, gw, gh, &stream_params);
            rock.rebound(&mut geology, &mut field, &pre, gw, gh, p.tect.blur_r, world);
        }
        cartalith_terrain::stage_trace!("generate_terrain_inner", "S19a light stream power", "field" => field);
        // GF-3 (§4.3): the threshold hillslope, in §3.1's order -- after
        // stream power and its rebound, before the channels are traced, so the
        // network and the carve describe the relaxed surface. It runs only
        // with `geology_processes` on, and only here: §3.1 places it once, in
        // the light pass that `carve_rivers` already gates (§3.2 item 2).
        rock.threshold_hillslope(&mut geology, &mut field, gw, gh, world, p.map_width_km, sea_level, p.peak_m);
        cartalith_terrain::stage_trace!("generate_terrain_inner", "S19b threshold hillslope", "field" => field);
        // GF-5 (§4.6, §3.1's order: after the threshold hillslope, before
        // glacial): karst dissolution on exposed soluble rock, reading the
        // priming climate's `rainfall` (the post-carve refresh is below).
        // Only with `geology_karst` on; otherwise no statement runs.
        rock.karst(p.geology_karst, &mut geology, &mut field, &rainfall, sea_level, p.peak_m);
        cartalith_terrain::stage_trace!("generate_terrain_inner", "S19c karst", "field" => field);
        if p.tect.dynamic_lithology {
            // recomputeResistanceAfterErosion(reference HTML line 3144):
            // JS's own call site (`eroFinish`) passes no `opts`, so `k`
            // uses the function's built-in default of 6.0.
            recompute_resistance_after_erosion(&mut resistance_field, &pre, &field, 6.0);
        }
        cartalith_terrain::stage_trace!("generate_terrain_inner", "S19d dynamic lithology", "resistance_field" => resistance_field);
        // GF-4 (Ruling CH; `GEOLOGY_FIRST_SCOPE.md` §3.2 item 2, §4.4): with
        // the processes on, glacial runs here, ahead of the trace and of the
        // coastal pass (§3.1's order: glacial, rebound, coastal), reading
        // rock, so the network and the carve describe the surface the ice
        // left. It reads the priming climate's `temperature` (the only one
        // computed by now; the post-carve refresh is below). Off -- the app
        // and the parity path -- it stays in the passes block, after the
        // trace, rock-blind, as before. This moves every processes-on world
        // that runs glacial (the app's own parameters do); none ships.
        if rock.on && p.passes.glacial {
            rock.glacial(&mut geology, &mut resistance_field, &mut field, &temperature, gw, gh, sea_level, world, p);
        }
        cartalith_terrain::stage_trace!("generate_terrain_inner", "S19e rock glacial", "field" => field, "resistance_field" => resistance_field);
        // GF-4 (`GEOLOGY_FIRST_SCOPE.md` §3.2 item 2, §4.5): the coastal pass
        // runs here, ahead of the trace, whenever it is on, so the channel
        // network and the carve describe the surface it leaves. After the
        // trace (where it ran until GF-4) it turned land the trace had
        // already routed through into sea: measured on the app's own worlds
        // with the pass on, 154 to 1 933 ocean cells on river paths per seed
        // at 2048 x 1311 against B8's hard 0, and 0 on every seed after the
        // move (`cartalith-godot/tests/params_it/gf4_glacial_coastal.rs`, `gf4_bars`;
        // `GEOLOGY_FIRST_SCOPE.md` §7 "GF-4 measured"). Off -- the app and the parity path today --
        // nothing here runs. With `carve_rivers` off there is no trace, and
        // the pass stays in the passes block below.
        //
        // Its estuary cut reads a discharge; here that is the same quantity
        // the passes block used to hand it (rain-weighted flow over the
        // routing surface), taken on this pre-trace surface, so it costs one
        // extra flow accumulation on worlds with the pass on.
        if p.passes.coastal {
            let route = routing_view_with(&field, gw, gh, sea_level, world, integrate, tilt);
            let coast_flow = compute_flow_with(gw, gh, &route, Some(&rainfall), true, world, rough.as_ref());
            drop(route);
            rock.coastal(
                &mut geology,
                &mut field,
                &coast_flow,
                gw,
                gh,
                sea_level,
                world,
                p.planet.g,
                &CoastalParams {
                    wave_str: p.passes.wave_str,
                    estuary_depth: p.passes.estuary_depth,
                    marsh_band: p.passes.marsh_band,
                    // Saturating in τ when GF-7's clock acts (§4.12).
                    passes: rock.clock.coastal_passes(p.passes.coastal_passes).n,
                },
            );
        }
        cartalith_terrain::stage_trace!("generate_terrain_inner", "S19f coastal", "field" => field);
        // enforceRiverChannels(): always a no-op here -- see the module
        // doc comment.
        //
        // Hydrology (stage 6): `build_channels`/`strahler_from_receivers`/
        // `trace_river_polylines`/the carve loop below produce the
        // `channels`/`stream_order`/`river_mask`/`river_floor` fields
        // `WorldState` actually stores -- this stage's real product.
        crate::progress::advance(crate::progress::HYDROLOGY);
        // One routing surface for BOTH trees -- the accumulation and the
        // channel network's own receivers (`RC_ENGINE_CHANGES.md` §6g: filling
        // one and not the other makes the flow and the traced network describe
        // two different objects). Slope stays on the real field inside
        // `build_channels_routed`.
        let route = routing_view_with(&field, gw, gh, sea_level, world, integrate, tilt);
        // GF-5 (§4.6, §3.1: "flow uses permeability-reduced runoff"): with
        // `geology_karst` on, the network's accumulation seeds with the
        // runoff permeable outcrops leave at the surface; off, `rainfall`
        // itself (borrowed: the same call as before).
        let runoff = rock.runoff(p.geology_karst, &geology, &field, &rainfall, sea_level);
        let flow_for_network = compute_flow_with(gw, gh, &route, Some(&runoff), true, world, rough.as_ref());
        drop(runoff);

        // (2) vector network -> distance-field channel carve + lock
        let mut ch = build_channels_routed_with(
            &field,
            &route,
            &flow_for_network,
            gw,
            gh,
            sea_level,
            world,
            p.river_density,
            p.map_width_km,
            // The integrated path drops the slope ease away from density 1
            // (`build_channels_routed`'s `integrated` section, owner
            // 2026-10-05); off, this is the reference's threshold.
            integrate,
            // Ruling ER: channels follow the rough accumulation tree.
            rough.as_ref(),
        );
        // Kept past the channel build for one more reader: the carve below
        // leaves the depressions this surface fills standing as lakes rather
        // than trenching their rims (`carve_channel_network`, Ruling BD). Only
        // the integrated surface is an owned fill; without integration it is
        // the field itself, and there are no filled depressions to keep.
        let lake_surface: Option<Vec<f32>> = match route {
            std::borrow::Cow::Owned(v) => Some(v),
            std::borrow::Cow::Borrowed(_) => None,
        };
        // `MEMORY_OPTIMIZATION_SCOPE.md` R2: `ChannelResult::slope` has no
        // reader anywhere in this workspace -- `strahler_from_receivers` and
        // `trace_river_polylines` below take `recv`/`chan` only, and the
        // slope-area test that produced it already consumed it inside
        // `build_channels`. Released here rather than deleted from
        // `build_channels` itself, because `golden_parity_river.rs` asserts
        // it cell for cell against the JS reference and that check is worth
        // more than the transient it costs for the length of one call.
        // 10.24 MiB a world at 2048x1311, off the resident set for good.
        ch.slope = Vec::new();
        let order = strahler_from_receivers(&ch.recv, &flow_for_network, &ch.chan);
        let polys = trace_river_polylines(&order, &ch.recv, gw, gh, 1);

        let width_k = river_width_scale_k(p.map_width_km);

        // The drawn river's width, which until 2026-08-30 did not exist: the
        // renderer tested `chan[i] != 0`, so every river was one grid cell
        // wide whatever its order and whatever the world's real extent. This
        // is the reference's own disc stamp (HTML 4528-4543), and it is
        // computed here rather than in `build_channels` because it needs
        // Strahler order, which is `strahler_from_receivers`' output above.
        //
        // Costs one `gw*gh` f32 grid, and is skipped entirely when the stamp
        // would be uniform anyway -- see `stamp_river_intensity`'s own note on
        // the 0.5 half-width floor, which binds at world scale.
        //
        // `river_render_area_bar` is recorded as v2.72's second, independent
        // gate -- "a detection ease is not a display threshold" -- but v2.72
        // is not a real source version (owner, 2026-09-28); this gate is a
        // port-original improvement, not a v2.72 port -- see `STATUS.md` --
        // on top of
        // `river_flow_thresh`'s own already-eased channelization threshold
        // above. See `stamp_river_intensity`'s own doc comment for why this
        // is a per-cell drainage bar and not a re-use of `river_flow_thresh`.
        ch.intensity = cartalith_hydrology::stamp_river_intensity(
            &field,
            &flow_for_network,
            &ch.chan,
            &ch.recv,
            &order,
            gw,
            gh,
            world,
            cartalith_hydrology::river_flow_thresh(gw, gh, gw, p.map_width_km),
            width_k,
            cartalith_hydrology::river_render_area_bar(p.map_width_km),
        );

        let half_w_cap = 4.0 * width_k;
        let mut rmask = vec![0u8; gw * gh];
        let mut rfloor = vec![0f32; gw * gh];
        let mut half_ws: Vec<f64> = polys
            .iter()
            .map(|poly| {
                let &(lx, ly) = poly.last().expect("trace_river_polylines only returns polylines with >=2 points");
                let li = ((ly as i64) * gw as i64 + lx as i64).clamp(0, (gw * gh) as i64 - 1) as usize;
                let o_raw = order[li];
                let o = if o_raw != 0 { o_raw as f64 } else { 1.0 };
                let half_w = (0.8 + 0.5 * (o - 1.0)) * width_k;
                if half_w > half_w_cap { half_w_cap } else { half_w }
            })
            .collect();
        // `carveRiverValleys`' per-run `enforceChannelDescent` loop, replaced
        // by one carve over the whole network (Ruling BD, RV-1): the per-run
        // loop left pits at confluences, on every diagonal step and wherever a
        // lowland floor walked under sea level, and `build_water_bodies`
        // classified each one as a lake. See `carve_channel_network`.
        // GF-6 (§4.7): with `geology_carve` and the rock gate on, each run's
        // half-width takes its `ω`; off, nothing here runs.
        rock.carve_widths(p.geology_carve, &geology, &field, gw, gh, sea_level, &polys, &mut half_ws);
        // GF-2 (§4.9): the carve lowers the surface, so it strips regolith
        // before bedrock like any erosion.
        let pre_carve = rock.on.then(|| field.clone());
        // The streak spike's ablation (`StreakSpikeParams`, off at both
        // boundaries): `skip_channel_carve` cuts nothing. Off, this is
        // `carve_channel_network` by control flow.
        let cut = if p.streak.skip_channel_carve {
            Vec::new()
        } else {
            carve_channel_network(&mut field, gw, gh, world, &polys, &half_ws, &ch.recv, lake_surface.as_deref(), sea_level, 0.0006)
        };
        for i in cut {
            rmask[i] = 1;
        }
        rock.strip(&mut geology, pre_carve.as_deref(), &field);
        drop(lake_surface);
        for (i, &m) in rmask.iter().enumerate() {
            if m != 0 {
                rfloor[i] = field[i];
            }
        }
        cartalith_terrain::stage_trace!("generate_terrain_inner", "S19g channels and carve", "field" => field, "recv" => ch.recv, "chan" => ch.chan, "intensity" => ch.intensity, "order" => order, "river_mask" => rmask, "river_floor" => rfloor);

        // (3) recompute so overlay + rainfall reflect the carved valleys
        //
        // Climate (stage 7): this refresh -- not the priming pass computed
        // before Erosion above -- is climate's real, final, stored state on
        // this (default) path. `progress.rs`'s own doc comment explains why
        // the earlier pass gets no bump: showing it would walk the counter
        // backward from Climate to Erosion/Hydrology, which `advance`'s
        // monotonic contract forbids.
        crate::progress::advance(crate::progress::CLIMATE);
        flow_discharge = {
            let route = routing_view_with(&field, gw, gh, sea_level, world, integrate, tilt);
            compute_flow_with(gw, gh, &route, Some(&rainfall), true, world, rough.as_ref())
        };
        temperature = compute_temperature(gw, gh, &field, None, &climate_params);
        // CPU on both paths, as the first weather pass above (Ruling EZ item 3).
        rainfall = simulate_weather_with(gw, gh, &field, p.climate.w_iters, 0.0, &weather_params, p.climate.rain_upsample());
        apply_climate_moisture_correctors_with(
            gw,
            gh,
            &field,
            &flow_discharge,
            &mut rainfall,
            sea_level,
            world,
            p.climate.lat_n,
            p.climate.lat_s,
            p.climate.zonal_k,
            p.climate.rain_upsample(),
        );
        // applyOceanCurrents() -- refreshClimate()'s own next step
        // (reference HTML line 8783: `computeFlow(true); refreshClimate();`).
        if p.climate.currents {
            apply_ocean_currents(
                gw,
                gh,
                &field,
                &mut temperature,
                &mut rainfall,
                sea_level,
                world,
                p.climate.lat_n,
                p.climate.lat_s,
                sea_level_base_temps(p).0,
                sea_level_base_temps(p).1,
                p.planet.axial_tilt_deg,
                p.planet.rotation_hours,
                p.climate.wind_manual,
                p.climate.wind_dir_deg,
                p.climate.press_k,
                p.climate.current_k,
            );
        }

        cartalith_terrain::stage_trace!("generate_terrain_inner", "S19h refresh", "flow_discharge" => flow_discharge, "temperature" => temperature, "rainfall" => rainfall);
        channels = Some(ch);
        stream_order = Some(order);
        river_mask = Some(rmask);
        river_floor = Some(rfloor);
    }
    // The geology column's fields too: the rock passes in the carve block and the erosion passes write it (R2-0 lane A fix, verifier finding).
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S19 carve block", "ran" => p.carve_rivers, "field" => field, "rock_top" => geology.column().map(|c| &c.rock_top), "rock_sub" => geology.column().map(|c| &c.rock_sub), "contact" => geology.column().map(|c| &c.contact), "regolith" => geology.column().map(|c| &c.regolith), "volcanic_setting" => geology.column().map(|c| &c.volcanic_setting), "construction" => format!("{:?}", geology.column().map(|c| &c.construction)));

    // ---- the reference's manual erosion ops, as generation-time passes ----
    // `ErosionPassParams`; `GUI_GAP_REGISTER.md` §19, WW-02/MS-04/MS-05.
    // Runs here, at the very end, because "the finished field" is what every
    // one of these buttons operates on in the reference -- except the coastal
    // pass on a world with a trace, which GF-4 moved ahead of it (the carve
    // block, `ErosionPassParams`' doc). Entirely skipped
    // when every toggle is off -- which is the default, so a default world is
    // bit-identical to one generated before this block existed.
    if p.passes.any() {
        let q = &p.passes;
        if q.velocity {
            // veloParams() (reference HTML line 3995), verbatim -- including
            // its own `Math.max(10,Math.min(160,...))` on the iteration count.
            let vp = VelocityParams {
                iters: q.velo_iters.clamp(10, 160),
                dt: 0.02,
                gravity: 9.8 * p.planet.g,
                rain_rate: 0.012,
                evap: 0.05,
                capacity: 0.5 + 1.5 * q.velo_strength,
                erode_k: 0.05 + 0.5 * q.velo_strength,
                deposit_k: 0.25,
                min_slope: 0.001,
                centrifugal_k: 1.4 * q.velo_meander,
                sea: sea_level,
            };
            // The returned water/vx/vy are the reference's Velocity debug
            // view and Pillar-3 flow-map, neither of which this port has a
            // consumer for -- dropped rather than carried on `WorldState`.
            // `veloFinish()` is deliberately *not* an isostatic rebound: the
            // reference's own comment says so ("it's a full hydraulic sim").
            let _ = velocity_erode_kernel(&mut field, Some(&rainfall), gw, gh, &vp);
        }
        // GF-4 (Ruling CH): with the processes on and a trace, glacial already
        // ran ahead of it (the carve block); only the other worlds run it here.
        if q.glacial && !(rock.on && p.carve_rivers) {
            rock.glacial(&mut geology, &mut resistance_field, &mut field, &temperature, gw, gh, sea_level, world, p);
        }
        if q.coastal && !p.carve_rivers {
            rock.coastal(
                &mut geology,
                &mut field,
                &flow_discharge,
                gw,
                gh,
                sea_level,
                world,
                p.planet.g,
                &CoastalParams {
                    wave_str: q.wave_str,
                    estuary_depth: q.estuary_depth,
                    marsh_band: q.marsh_band,
                    // Saturating in τ when GF-7's clock acts (§4.12).
                    passes: rock.clock.coastal_passes(q.coastal_passes).n,
                },
            );
        }
        if q.hillslope {
            // The one call site that knows the map's real extent, so the one
            // that can correct for it. `diffuse_d` is a coefficient over a
            // one-cell Laplacian, so it must scale as 1/cell_km^2; without
            // this a 5 km region and a 40 000 km world diffused identically,
            // wrong by the same 64 000 000x factor `DECISIONS.md` §7l cites
            // for craters. Exactly 1.0 at the app's own 800 km / 2048 default,
            // so nothing moves there. `DECISIONS.md` §7m.
            let d_scale =
                cartalith_erosion::hillslope_extent_scale(p.map_width_km, gw, q.diffuse_d);
            // `world_top`: 1.0 unless Ruling DB's higher ceiling is on.
            cartalith_erosion::hillslope_diffuse_to(&mut field, gw, gh, q.diffuse_passes, q.diffuse_d, d_scale, world, world_top);
        }
        // ---- evolveCoupled(cycles) (reference HTML lines 4270-4279) ----
        // Pure orchestration in the reference too; the per-cycle
        // `refreshClimate()` is the whole point -- the rain driving the next
        // cycle's incision reflects the orography the last one built.
        for _ in 0..q.evolve_cycles.max(0) {
            let pre = field.clone();
            let sp = StreamPowerParams {
                k: p.stream.k,
                uplift: p.stream.uplift,
                deposit: p.stream.deposit,
                climate_k: p.stream.climate_k,
                // evolveCoupled's own `Math.max(4,Math.round(iters*0.6))`,
                // scaled by GF-7's clock only when it acts (§4.12).
                iters: rock.clock.light_pass_iters(p.stream.iters).n,
                resist: p.tect.resist,
                g: p.planet.g,
                world,
                sea: sea_level,
            };
            rock.stream_power(&mut geology, &mut field, &stress.stress_field, &resistance_field, &rainfall, gw, gh, &sp);
            rock.rebound(&mut geology, &mut field, &pre, gw, gh, p.tect.blur_r, world);
            if p.tect.dynamic_lithology {
                recompute_resistance_after_erosion(&mut resistance_field, &pre, &field, 6.0);
            }
            refresh_climate(
                p,
                sea_level,
                &field,
                &climate_params,
                &weather_params,
                &mut temperature,
                &mut rainfall,
                &mut flow_discharge,
            );
        }
        // ---- depositSediment() (reference HTML lines 4310-4320) ----
        if q.sediment_fill {
            let pre = field.clone();
            let sp = StreamPowerParams {
                k: p.stream.k,
                uplift: p.stream.uplift,
                deposit: p.stream.deposit,
                climate_k: p.stream.climate_k,
                // `iters` today; `max(4, round(iters·τ))` when GF-7's clock
                // acts (§4.12).
                iters: rock.clock.sediment_fill_iters(p.stream.iters).n,
                resist: p.tect.resist,
                g: p.planet.g,
                world,
                sea: sea_level,
            };
            rock.stream_power(&mut geology, &mut field, &stress.stress_field, &resistance_field, &rainfall, gw, gh, &sp);
            // the eroded column *is* the sediment supply
            let mut supply = vec![0f32; gw * gh];
            for i in 0..gw * gh {
                let d = (pre[i] as f64 - field[i] as f64) as f32;
                if d > 0.0 {
                    supply[i] = d;
                }
            }
            // discharge on the carved surface, before routing
            flow_discharge = compute_flow_routed_with(gw, gh, &field, Some(&rainfall), true, world, sea_level, integrate, rough.as_ref(), tilt);
            // GF-2 (§4.9): what routing deposits is regolith.
            let pre_route = rock.on.then(|| field.clone());
            route_sediment(&mut field, &flow_discharge, &supply, gw, gh, sea_level, q.sediment_capacity, world);
            rock.deposit(&mut geology, pre_route.as_deref(), &field);
        }
        // ---- applyTidalSedimentation() (reference HTML lines 4324-4334) ----
        // Last, as it is in the reference's own source order (immediately
        // after `depositSediment`), and because mudflats accrete onto the
        // coastline the passes above finished shaping.
        //
        // The reference's own `if(!tideField) return;` gate is satisfied here
        // by *building* the field: `refreshTides()` recomputes it from the
        // live surface, so reading it off the just-finished `field` is the
        // reference's own ordering, not a shortcut. No geoid (`None`) --
        // `PlanetParams` carries none, the same reasoning `compute_temperature`
        // and `simulate_weather` already give for their own `None`.
        if q.tidal_flats {
            let tide = compute_tide_field(
                gw,
                gh,
                &field,
                None,
                sea_level,
                &TideParams { g: p.planet.g, ..TideParams::default() },
            );
            apply_tidal_sedimentation(&mut field, &tide, sea_level, gw, gh, q.tidal_k);
        }
        // `erodeFinish`'s own clamp statement (reference HTML line 3894),
        // borrowed from the droplet op's tail. **A deliberate deviation,
        // disclosed** (`CLAUDE.md`'s no-silent-deviation rule): the reference
        // runs this clamp only after the droplet pass, and `veloFinish` /
        // `routeSediment` genuinely can leave a cell outside 0..1 -- velocity
        // erosion carries only a +-1e9 finite guard, and sediment routing adds
        // without an upper bound. In the reference that is a transient a user
        // sees and re-runs past; here it would be baked into a `WorldState`
        // whose 0..1 field range every downstream stage and the renderer both
        // assume (and `generate_terrain`'s own end-to-end test asserts).
        // Applied once for the sequence, after the last pass, so no pass reads
        // a clamped value the reference would have left unclamped.
        // Not `f32::clamp`: this is the reference's own two-statement
        // `if(f<0)f=0; else if(f>1)f=1;`, transcribed -- the same reason
        // `cartalith_erosion::passes` gives for its own copy of this shape.
        //
        // The top is `world_top`, exactly 1.0 unless the world was generated
        // under Ruling DB item 3's higher ceiling, where a clamp at 1 would
        // cut every summit back to the flat cap the ruling removes; the 0..1
        // assumption above then reads 0..`world_top`.
        #[allow(clippy::manual_clamp)]
        for v in field.iter_mut() {
            if *v < 0.0 {
                *v = 0.0;
            } else if *v > world_top {
                *v = world_top;
            }
        }

        // `computeFlow(true); refreshClimate();` -- the tail every one of
        // these ops has in the reference, paid once for the whole sequence
        // rather than once per pass. Composing several of them in one run is
        // this port's own addition (the reference never does), so there is no
        // reference behaviour to differ from here -- see `ErosionPassParams`.
        refresh_climate(
            p,
            sea_level,
            &field,
            &climate_params,
            &weather_params,
            &mut temperature,
            &mut rainfall,
            &mut flow_discharge,
        );
    }
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S20 erosion passes", "ran" => p.passes.any(), "field" => field, "resistance_field" => resistance_field, "temperature" => temperature, "rainfall" => rainfall, "flow_discharge" => flow_discharge, "rock_top" => geology.column().map(|c| &c.rock_top), "rock_sub" => geology.column().map(|c| &c.rock_sub), "contact" => geology.column().map(|c| &c.contact), "regolith" => geology.column().map(|c| &c.regolith), "volcanic_setting" => geology.column().map(|c| &c.volcanic_setting), "construction" => format!("{:?}", geology.column().map(|c| &c.construction)));

    // Owner Ruling CO (2026-10-18): fill the closed hollows left on edifice
    // flanks in the FINAL field, after every stage that can re-cut them (a
    // stamp-time fill measured almost no change in the 1-3-cell lakes on
    // edifices: erosion and the carve cut them again downstream). Flow,
    // channels and climate are not recomputed -- integrated drainage already
    // routes over a filled surface -- so this moves only `field` and what is
    // derived from it later. See `VolcanismParams::fill_edifice_pits`; off in
    // `WorldParams::defaults`, so the parity path skips it by control flow.
    if p.volc.fill_edifice_pits && p.volc.edifice_model {
        cartalith_terrain::edifice_pits::fill_edifice_pits(gw, gh, &mut field, &volcanic_field);
    }
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S21 edifice pit fill", "ran" => p.volc.fill_edifice_pits && p.volc.edifice_model, "field" => field);
    // Ruling CU item 1, the late drain over the orogen belt: the dissected
    // relief and every stage after it (light pass, carve, glacial) leave
    // closed hollows there, which the water-body classifier pools into
    // 1-3-cell lakes (measured: 63-355 per world against 16-61 with the term
    // off; `MOUNTAIN_RELIEF_INVESTIGATION_2026-10-17.md` §7). Drained by
    // `orogen::breach_belt_pits` over the belt's land and its enclosed
    // below-sea hollows (never the open sea; a volcano's summit depression is
    // never touched). Until the 2026-10-19 follow-up (§7.7) this was the CO
    // fill's Priority-Flood+ε, which left every filled hollow dead flat (flat
    // basins at x4-x16); the breach notches the sill instead and fills only
    // what it must (below-sea floors, the part of a hollow deeper than the
    // notch cap). Off (`tect.orogen_relief` false: the parity path),
    // `orogen_belt` is `None`. Under CB-0 (`tect.belt_causal`) the mask also
    // takes every belt zone cell ([`late_breach_cells`]); and, with a causal belt drawn (CB-4), a cell more than the notch cap
    // under the sea is left out of the mask whatever put it in (an enclosed forearc sea is a sea, not a hollow to fill).
    if let Some(belt) = orogen_belt {
        use cartalith_terrain::edifice_pits::{flank_mask_from_volcanic_field, FLANK_CALDERA, FLANK_FLANK, FLANK_NONE};
        let flank = flank_mask_from_volcanic_field(&volcanic_field, gw, gh);
        // The open sea: below-sea cells 4-connected to the map edge. A
        // below-sea cell the sea does not reach is a closed hollow too (a
        // carved gorge floor dropping under sea level inland -- measured on
        // 24601's archipelago, where those were most of the remaining
        // 1-3-cell lakes), so it is drained like one (the breach fills a
        // below-sea floor rather than opening it to the sea); the open sea
        // never is.
        let open_sea = {
            let n = gw * gh;
            let mut sea_open = vec![false; n];
            let mut stack: Vec<usize> = (0..n)
                .filter(|&i| {
                    let (x, y) = (i % gw, i / gw);
                    (x == 0 || y == 0 || x + 1 == gw || y + 1 == gh) && (field[i] as f64) < sea_level
                })
                .collect();
            for &i in &stack {
                sea_open[i] = true;
            }
            while let Some(i) = stack.pop() {
                let (x, y) = (i % gw, i / gw);
                for j in [(x > 0).then(|| i - 1), (x + 1 < gw).then(|| i + 1), (y > 0).then(|| i - gw), (y + 1 < gh).then(|| i + gw)]
                    .into_iter()
                    .flatten()
                {
                    if !sea_open[j] && (field[j] as f64) < sea_level {
                        sea_open[j] = true;
                        stack.push(j);
                    }
                }
            }
            sea_open
        };
        let tune = cartalith_terrain::orogen::OrogenTuning::default();
        let max_depth = cartalith_terrain::geology::m_to_norm(tune.breach_max_depth_m, sea_level, p.peak_m);
        // CB-4 (`tect.belt_causal`, a causal belt drawn): a below-sea cell deeper than the notch cap under the sea is a
        // sea, not a hollow, even where the belt's arc and the continent enclose it (the front tier's forearc basin: an
        // 800 km window whose ocean-continent margin shut off 3.5 % of the map, which the fill raised out of the sea,
        // land share 0.30 -> 0.336, 800 km seed 2; `cartalith-native/docs/evidence/causal-belts-cb4-2026-12-15/README.md`
        // section 2). The hollows this mask is for (a carved gorge floor dropping under the sea inland) are within the
        // cap of it. Off, `deep_sea` is false everywhere and the mask is the old one ([`breach_leaves_deep_sea`]).
        let causal_drawn = causal_sea.is_some();
        let deep_sea = |i: usize| breach_leaves_deep_sea(causal_drawn, field[i], sea_level, max_depth);
        let mask: Vec<u8> = (0..gw * gh)
            .map(|i| {
                if flank[i] == FLANK_CALDERA {
                    FLANK_CALDERA
                } else if belt[i] != 0 && !open_sea[i] && !deep_sea(i) {
                    FLANK_FLANK
                } else {
                    FLANK_NONE
                }
            })
            .collect();
        cartalith_terrain::orogen::breach_belt_pits(gw, gh, &mut field, &mask, sea_level, max_depth);
    }
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S22 late belt breach", "field" => field);
    // Ruling DJ item 3: the supervolcano stamped above becomes its hotspot
    // parent's row (an old quiet caldera), before the late kinds read the
    // table's summit zones and before the dry craters and the flows read
    // activity. Moves no cell. See `VolcanismParams::kind_supervolcano`.
    if let (Some(s), Some(v)) = (super_site.as_ref(), volcanoes.as_mut()) {
        let m_per_unit = p.peak_m / (1.0 - sea_level).max(1e-6);
        cartalith_terrain::volcano_kinds::record_supervolcano(Arc::make_mut(v), s, m_per_unit);
    }
    // VA-6 young volcano kinds (lava domes, maars): stamped on the finished
    // field, off river cells, and appended to the volcano table, before the
    // dry craters and the benches read it. Off in `WorldParams::defaults`.
    // See `VolcanismParams::kind_dome`.
    if (p.volc.kind_dome || p.volc.kind_maar)
        && let Some(v) = volcanoes.as_mut()
    {
        let m_per_unit = p.peak_m / (1.0 - sea_level).max(1e-6);
        let which = cartalith_terrain::volcano_kinds::LateKinds { dome: p.volc.kind_dome, maar: p.volc.kind_maar, maar_water: p.volc.maar_water_sites };
        let chan = channels.as_ref().map(|c| c.chan.as_slice());
        cartalith_terrain::volcano_kinds::late_kinds(which, Arc::make_mut(v), &mut field, gw, gh, sea_level, &rainfall, chan, p.map_width_km / gw as f64, m_per_unit, world_top);
    }
    // Ruling DJ item 4: the flood basalt, render-only -- one row appended
    // last (no index moves), placed on the finished field; it never moves a
    // cell. Off in `WorldParams::defaults`. See
    // `VolcanismParams::kind_flood_basalt`.
    if p.volc.kind_flood_basalt
        && let Some(v) = volcanoes.as_mut()
        && let Some(row) = cartalith_terrain::volcano_kinds::flood_basalt_row(v, &field, &base_raw, gw, gh, sea_level, p.map_width_km / gw as f64)
    {
        Arc::make_mut(v).push(row);
    }
    // Owner Ruling CX item 6 (2026-10-24): an active volcano keeps a dry
    // crater. Last of the field's shaping steps, so nothing after it can pool
    // the crater again; it reads the volcano table (so it needs the geology
    // model's trace) and moves only active summit zones. Off in
    // `WorldParams::defaults` (the parity path skips it by control flow).
    // See `VolcanismParams::dry_active_craters`.
    if p.volc.dry_active_craters
        && let Some(v) = volcanoes.as_deref()
    {
        cartalith_terrain::edifice_pits::dry_active_craters(gw, gh, world, &mut field, sea_level, v);
    }
    // Owner Ruling DB item 2 (2026-10-25): lava benches where young flows
    // meet the sea, after every other field step (`VolcanismParams::
    // lava_bench`). Off in `WorldParams::defaults` by control flow.
    if p.volc.lava_bench
        && let Some(v) = volcanoes.as_deref()
    {
        let m_per_unit = p.peak_m / (1.0 - sea_level).max(1e-6);
        cartalith_terrain::lava_flows::lava_benches(v, &mut field, gw, gh, sea_level, p.map_width_km / gw as f64, m_per_unit);
    }
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S23 late volcano rows", "field" => field, "volcanoes" => format!("{volcanoes:?}"));

    // PR-04: record each active device's real allocation total *before* the
    // set is dropped, so Preferences ▸ Devices can show a measured number
    // without paying its own ~1.3 s adapter/device handshake to ask.
    if let Some(set) = gpu_set.as_ref() {
        cartalith_gpu::record_usage(set);
    }

    // Ecology & biomes (8) / Resources & soils (9): no code in this function
    // at all -- see `progress.rs`'s own doc comment for what actually
    // computes biome/soil/resource fields (`cartalith-godot::
    // compute_civilisation`, outside this function and outside the WORLD
    // domain's ten-stage pipeline this counter represents). Both tick
    // through together, honestly reporting "no engine work here" rather
    // than lingering as if real computation were happening.
    // Ruling IH keeps the coastline: the remap lowers the coastal fringe to tens of metres, and the
    // carve and erosion passes then cut 200-850 of its cells per world under the sea (measured
    // 2026-11-29 on `peak_refit_harness::measure_height_distribution`'s 32 worlds: all but a handful
    // within two cells of the sea). Any cell that was land when the remap ran and is now at or under
    // the sea is set one metre above it. Off (`hypsometry_earth` false), nothing runs.
    if let Some(land) = land_at_remap {
        let lift = (sea_level + cartalith_terrain::geology::m_to_norm(1.0, sea_level, p.peak_m)) as f32;
        for (h, _) in field.iter_mut().zip(&land).filter(|(h, l)| **l && **h as f64 <= sea_level) {
            *h = lift;
        }
    }
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S24 coast hold", "field" => field);

    crate::progress::advance(crate::progress::ECOLOGY_BIOMES);
    crate::progress::advance(crate::progress::RESOURCES_SOILS);
    crate::progress::finish();
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S25 world state", "sea_level" => sea_level, "field" => field, "gpu_stages_used" => format!("{gpu_stages_used:?}"), "integrate" => integrate, "rough_seed" => rough_seed, "rock_top" => geology.column().map(|c| &c.rock_top), "rock_sub" => geology.column().map(|c| &c.rock_sub), "contact" => geology.column().map(|c| &c.contact), "regolith" => geology.column().map(|c| &c.regolith), "volcanic_setting" => geology.column().map(|c| &c.volcanic_setting), "construction" => format!("{:?}", geology.column().map(|c| &c.construction)));

    WorldState {
        sea_level,
        field: Arc::new(field),
        plate_id,
        boundary_mask: stress.boundary_mask,
        stress_field: stress.stress_field,
        age_field: Arc::new(age_field),
        resistance_field: Arc::new(resistance_field),
        crust_field: Arc::new(base_raw),
        boundary_type: stress.boundary_type,
        shear_field: stress.shear_field,
        volcanic_field: Arc::new(volcanic_field),
        impact_field,
        temperature: Arc::new(temperature),
        rainfall: Arc::new(rainfall),
        flow_discharge: Arc::new(flow_discharge),
        integrated_drainage: integrate,
        routing_roughness: rough_seed,
        basin_routing: tilt == cartalith_hydrology::FillTilt::Floor,
        channels,
        stream_order,
        river_mask,
        river_floor,
        gpu_stages_used,
        geology,
        volcanoes,
    }
}

/// **Ruling IJ's re-anchored climate base, in C** (owner, 2026-11-29; [`WorldParams::hypsometry_climate`]):
/// how far the sea-level temperatures the climate model starts from are lowered on a world whose land
/// was remapped onto Earth's curve. `0.0` -- the parameters' own base, by control flow -- unless both
/// `hypsometry_earth` and `hypsometry_climate` are on.
///
/// **Why this is the model's input and not a patch.** Temperature is `t_sea(lat) - lapse * g * metres`
/// (`cartalith_climate::compute_temperature`), so the lowland's warmth is the sea-level base less the
/// lapse times the lowland's height. The remap takes the lowland from about
/// [`cartalith_terrain::hypsometry::LOWLAND_SUBSTRATE_SHARE`] of `peak_m` (the substrate's, the
/// height the climate base was tuned against) to about
/// [`cartalith_terrain::hypsometry::LOWLAND_EARTH_MEAN_M`]; lowering the base by the lapse times that
/// drop keeps the lowland's mean temperature where it was, and every cell -- sea, lowland, plateau,
/// crest -- then gets the same model at its real height, so ground above the lowland is colder than
/// before (Ruling IE item 1: "keep cold at heights and make the more flat areas still keep the same
/// warmth"). The lapse is unchanged and nothing reads a cell's height to pick a term.
///
/// A function of `p` alone (both constants are measured over the harness's worlds,
/// `peak_refit_harness::measure_lowland_climate`), so [`refresh_climate`], the staleness re-runs and
/// a reopened save re-derive the same base without a stored number. Never negative: a lowland
/// already at Earth's height is not warmed.
pub fn climate_base_shift_c(p: &WorldParams) -> f64 {
    if !(p.hypsometry_earth && p.hypsometry_climate) {
        return 0.0;
    }
    let drop_m = cartalith_terrain::hypsometry::LOWLAND_SUBSTRATE_SHARE * p.peak_m - cartalith_terrain::hypsometry::LOWLAND_EARTH_MEAN_M;
    (p.climate.lapse_rate * p.planet.g * drop_m / 1000.0).max(0.0)
}

/// `(equator_temp, pole_temp)` as the climate model is to read them: the parameters' values less
/// [`climate_base_shift_c`] (both by the same amount, so `t_sea(lat)` moves uniformly and the
/// equator-to-pole contrast is the parameters'). Every engine reader of the sea-level base goes
/// through this, so temperature, weather, currents and the civilisation's coarse wind agree. Off
/// (the shift is `0.0`), it returns the parameters' own two numbers, bit for bit.
pub fn sea_level_base_temps(p: &WorldParams) -> (f64, f64) {
    let d = climate_base_shift_c(p);
    if d == 0.0 { (p.climate.equator_temp, p.climate.pole_temp) } else { (p.climate.equator_temp - d, p.climate.pole_temp - d) }
}

/// The [`ClimateParams`] `generate_terrain` builds, as a function so any
/// other caller of [`refresh_climate`] gets *the same* struct rather than a
/// hand-copied second literal that can drift field-by-field. A pure
/// re-projection of `p` — no arithmetic, so nothing here can move a golden
/// value.
///
/// `sea_level` is separate because it is not `p.sea_level`: a World-Structure
/// archetype re-anchors it during generation, and `WorldState::sea_level`
/// carries the value actually used.
pub fn climate_params_for(p: &WorldParams, sea_level: f64) -> ClimateParams {
    let (equator_temp, pole_temp) = sea_level_base_temps(p);
    ClimateParams {
        world: p.world,
        lat_n: p.climate.lat_n,
        lat_s: p.climate.lat_s,
        pole_temp,
        equator_temp,
        tilt_deg: p.planet.axial_tilt_deg,
        rotation_hours: p.planet.rotation_hours,
        lapse_rate: p.climate.lapse_rate,
        g: p.planet.g,
        sea_level,
        peak_m: p.peak_m,
        albedo_k: p.climate.albedo_k,
    }
}

/// [`climate_params_for`]'s sibling for [`WeatherParams`], and for the same
/// reason.
pub fn weather_params_for(p: &WorldParams, sea_level: f64) -> WeatherParams {
    let (equator_temp, pole_temp) = sea_level_base_temps(p);
    WeatherParams {
        world: p.world,
        lat_n: p.climate.lat_n,
        lat_s: p.climate.lat_s,
        pole_temp,
        equator_temp,
        tilt_deg: p.planet.axial_tilt_deg,
        rotation_hours: p.planet.rotation_hours,
        lapse_rate: p.climate.lapse_rate,
        sea_level,
        peak_m: p.peak_m,
        wind_manual: p.climate.wind_manual,
        wind_dir_deg: p.climate.wind_dir_deg,
        press_k: p.climate.press_k,
        ocean_hum: p.climate.ocean_hum,
        evap: p.climate.evap,
        ocean: p.climate.ocean,
        rain_k: p.climate.rain_k,
        rain_dep: p.climate.rain_dep,
        bulk_evap: p.climate.bulk_evap,
        terrain_wind_deflection: p.climate.terrain_wind_deflection,
        currents: p.climate.currents,
        current_k: p.climate.current_k,
    }
}

/// **The routing roughness generation uses for parameters `p`**: `Some`
/// exactly when [`WorldParams::rough_routing`] and
/// [`WorldParams::integrate_drainage`] are both on (Ruling ER acts only over
/// the depression-filled surface), seeded by the world's own seed
/// (`p.tect.seed`, as `WorldState::routing_roughness` records it). `None` is
/// plain D8: the reference path.
pub fn roughness_for(p: &WorldParams) -> Option<cartalith_hydrology::Roughness> {
    (p.rough_routing && p.integrate_drainage).then(|| cartalith_hydrology::Roughness::new(p.gw, p.gh, roughness_seed_bits(p.tect.seed as i64), p.world))
}

/// The roughness a stored world was routed with ([`WorldState::routing_roughness`]),
/// for a consumer rebuilding its receiver tree; `None` for a plain-D8 world.
pub fn routing_roughness_of(ws_seed: Option<i64>, gw: usize, gh: usize, world: bool) -> Option<cartalith_hydrology::Roughness> {
    ws_seed.map(|s| cartalith_hydrology::Roughness::new(gw, gh, roughness_seed_bits(s), world))
}

/// **The fill tilt generation uses for parameters `p`**:
/// [`cartalith_hydrology::FillTilt::Floor`] exactly when
/// [`WorldParams::basin_routing`] and [`WorldParams::integrate_drainage`] are
/// both on (without the fill there is nothing to tilt), else `Breadth`, the
/// reference path's and every earlier world's.
pub fn fill_tilt_for(p: &WorldParams) -> cartalith_hydrology::FillTilt {
    if p.basin_routing && p.integrate_drainage {
        cartalith_hydrology::FillTilt::Floor
    } else {
        cartalith_hydrology::FillTilt::Breadth
    }
}

/// The fill tilt a stored world was routed with ([`WorldState::basin_routing`]),
/// for a consumer rebuilding its receiver tree: pass the world's own flag,
/// never the live parameters'.
pub fn fill_tilt_of(ws_basin_routing: bool) -> cartalith_hydrology::FillTilt {
    if ws_basin_routing { cartalith_hydrology::FillTilt::Floor } else { cartalith_hydrology::FillTilt::Breadth }
}

/// The one mapping from a world's seed to the roughness noise's seed, so
/// generation and every rebuild agree bit for bit.
fn roughness_seed_bits(seed: i64) -> u64 {
    seed as u64
}

/// `computeFlow(true); refreshClimate();` (reference HTML line 5154) — the
/// tail every terrain-changing op in the reference runs: re-derive discharge
/// on the new surface, then temperature, rainfall, the moisture correctors
/// and (when enabled) ocean currents over it. [`refresh_climate`] is that
/// tail, with the discharge step moved after the weather (the third paragraph below says why).
///
/// `GUI_GAP_REGISTER.md` MS-04 named this as the one genuinely missing engine
/// function: `generate_terrain` used to sequence
/// `compute_temperature`/`simulate_weather` inline, so nothing could re-derive
/// climate over a surface that changed afterwards. It is `pub` because that
/// is the point — any future post-generation op needs exactly this.
///
/// **A function of the surface and the parameters, and nothing else.** The
/// three `&mut` fields are outputs only: nothing here reads the values they
/// arrive with.
///
/// **A deliberate divergence from the reference's order** (`DECISIONS.md`
/// §7p). The reference's tail is `computeFlow(true); refreshClimate();`, and
/// `computeFlow(true)` weights discharge by the rain field *already in the
/// module global* -- the rainfall from before this refresh, i.e. from
/// whatever ran last. This port did the same until 2026-09-29, and it made
/// every recompute depend on history: an `erode_op`, an undo that restores
/// the height field alone, and the same `erode_op` again gave a different
/// `flow_discharge` on every cell and a different rainfall on thousands, with
/// the elevation bit-identical (`GPU_STREAM_POWER_SCOPE.md` §7;
/// `staleness.rs`'s `erode_undo_erode_recomputes_bit_identical_drainage_and_climate`).
///
/// So the weather runs first and discharge is routed with **this** surface's
/// uncorrected rainfall. That breaks the one real cycle cleanly: the moisture
/// correctors then read the new discharge, exactly as before, and nothing
/// reads a value this call has not produced. `computeSeasons()` stays
/// deferred, as it is in `generate_terrain` itself.
///
/// What it moves: every caller of this function. `generate_terrain` calls it
/// only when an erosion pass is on (`ErosionPassParams::any`), which
/// `WorldParams::defaults` -- and so every golden -- leaves off, so the
/// reference path is bit-identical by control flow. The shipped default
/// (`passes.glacial`, Ruling AU) does end here, and its drainage and rainfall
/// move. The carve block's own inline climate in `generate_terrain` keeps the
/// reference order, because it is golden-pinned; see `STATUS.md`.
///
/// CPU only. `p.use_gpu` selects GPU paths inside `generate_terrain` where a
/// device handle is in scope; per `HARDWARE_ACCELERATION.md` §27 a CPU path
/// is always a valid outcome for any stage, and `WorldState.gpu_stages_used`
/// reports what actually ran rather than what was asked for.
#[allow(clippy::too_many_arguments)]
pub fn refresh_climate(
    p: &WorldParams,
    sea_level: f64,
    field: &[f32],
    climate_params: &ClimateParams,
    weather_params: &WeatherParams,
    temperature: &mut Vec<f32>,
    rainfall: &mut Vec<f32>,
    flow_discharge: &mut Vec<f32>,
) {
    let (gw, gh, world) = (p.gw, p.gh, p.world);
    *temperature = compute_temperature(gw, gh, field, None, climate_params);
    *rainfall = simulate_weather_with(gw, gh, field, p.climate.w_iters, 0.0, weather_params, p.climate.rain_upsample());
    // Routed with the rainfall computed one line up, never the one this call
    // was handed -- see this function's own doc for why.
    // Ruling ER: the same roughness generation routed with (`roughness_for`).
    *flow_discharge =
        compute_flow_routed_with(gw, gh, field, Some(rainfall), true, world, sea_level, p.integrate_drainage, roughness_for(p).as_ref(), fill_tilt_for(p));
    apply_climate_moisture_correctors_with(
        gw,
        gh,
        field,
        flow_discharge,
        rainfall,
        sea_level,
        world,
        p.climate.lat_n,
        p.climate.lat_s,
        p.climate.zonal_k,
        p.climate.rain_upsample(),
    );
    if p.climate.currents {
        apply_ocean_currents(
            gw,
            gh,
            field,
            temperature,
            rainfall,
            sea_level,
            world,
            p.climate.lat_n,
            p.climate.lat_s,
            sea_level_base_temps(p).0,
            sea_level_base_temps(p).1,
            p.planet.axial_tilt_deg,
            p.planet.rotation_hours,
            p.climate.wind_manual,
            p.climate.wind_dir_deg,
            p.climate.press_k,
            p.climate.current_k,
        );
    }
}

/// Engine-level integration tests: the GF-3/GF-7 rock-column wiring, the
/// erosion-pass on/off contract, the sync generation pipeline end to end,
/// CPU thread-count invariance, and the GPU paths' determinism/tolerance
/// against the CPU reference. Not golden-parity tests (those live in
/// `tests/golden_parity_*.rs`) -- these check this crate's own internal
/// contracts, most of which have no JS analogue to diff against.
#[cfg(test)]
mod thread_count_tests {
    use super::*;

    /// Protects: the `Cpus_allowed_list` reader counts ranges and single
    /// CPUs as proc(5) writes them, and refuses rather than guesses on a
    /// missing, empty, reversed or non-numeric list (the caller then keeps
    /// `available_parallelism()`).
    #[test]
    fn cpus_allowed_count_reads_the_proc_list() {
        assert_eq!(cpus_allowed_count("Name:	x
Cpus_allowed:	ff
Cpus_allowed_list:	0-7
"), Some(8));
        assert_eq!(cpus_allowed_count("Cpus_allowed_list:	0-3,6,8-9
"), Some(7));
        assert_eq!(cpus_allowed_count("Cpus_allowed_list:	5
"), Some(1));
        assert_eq!(cpus_allowed_count("Cpus_allowed_list:	
"), None);
        assert_eq!(cpus_allowed_count("Cpus_allowed_list:	4-2
"), None);
        assert_eq!(cpus_allowed_count("Cpus_allowed_list:	x
"), None);
        assert_eq!(cpus_allowed_count("Cpus_allowed:	ff
"), None);
    }

    /// Protects: auto never shrinks below what `available_parallelism()`
    /// reports, and is never zero.
    #[test]
    fn auto_thread_count_is_at_least_the_logical_core_count() {
        assert!(auto_thread_count() >= logical_core_count());
        assert!(auto_thread_count() >= 1);
    }
}

/// Tests of the engine's own wiring: that each generation switch reaches `generate_terrain` and moves only what it claims to (and is off in the parity defaults). Golden parity is in `tests/golden_parity_*.rs`.
#[cfg(test)]
mod tests {
    use super::*;

    /// Protects: owner Ruling EV's switch (`WorldParams::basin_routing`) reaching generation and doing
    /// only what it says, on a small app-like world (integrated drainage on): it is off in the parity
    /// defaults (a literal); on, the world records it (`WorldState::basin_routing`, which every
    /// consumer rebuilds its receiver tree from) and its discharge moves (the world has a depression
    /// the two tilts fill differently: checked, so the test cannot pass on a world without one); with
    /// integrated drainage off the switch is inert (bit-identical world, recorded false). A lost
    /// wiring, or a switch that leaks past `integrate_drainage`, fails here. That the tilt it routes
    /// over is the Floor one is the hydrology tests' and `fill_tilt_for`'s (one variable, every call
    /// site); the final discharge is accumulated with the rain of the step before the last climate
    /// refresh, so it cannot be recomputed from the stored rain here.
    #[test]
    fn the_basin_routing_switch_reaches_generation_and_only_with_the_fill() {
        let mut base = WorldParams::defaults(192, 124, 314_159);
        assert!(!base.basin_routing, "the parity baseline fills breadth-first");
        base.integrate_drainage = true;
        let off = generate_terrain(&base);
        let mut p = base.clone();
        p.basin_routing = true;
        let on = generate_terrain(&p);
        assert!(!off.basin_routing && on.basin_routing, "the world records the tilt it was routed with");
        let (gw, gh) = (p.gw, p.gh);
        let floor = cartalith_hydrology::build_routing_surface_with(&on.field, gw, gh, on.sea_level, p.world, cartalith_hydrology::FillTilt::Floor);
        let breadth = cartalith_hydrology::build_routing_surface(&on.field, gw, gh, on.sea_level, p.world);
        assert_ne!(floor, breadth, "premise: the world has a depression the two tilts fill differently");
        assert_ne!(*on.flow_discharge, *off.flow_discharge, "the switch moved nothing");
        // Without the fill there is nothing to tilt: the switch is inert.
        let mut raw = WorldParams::defaults(192, 124, 314_159);
        raw.integrate_drainage = false;
        let raw_off = generate_terrain(&raw);
        raw.basin_routing = true;
        let raw_on = generate_terrain(&raw);
        assert!(!raw_on.basin_routing, "no fill, no tilt recorded");
        assert!(raw_on.field == raw_off.field && raw_on.flow_discharge == raw_off.flow_discharge, "inert without integrated drainage");
    }

    /// Protects: BR-1's switch (`TectonicParams::planet_window`, owner Ruling KC D1) moves only a World Structure
    /// region. It is off in the parity defaults (a literal); on, a Classic world and a World Structure world map are
    /// bit-identical to off (identity by control flow, [`planet_window_on`]), while a World Structure region takes
    /// other plates, fewer of them (a window onto a planet's sixteen), and keeps the archetype's land share.
    /// MUTATION: dropping `applies(p.world, window_km)` from `planet_window_on` moves the world map.
    #[test]
    fn the_planet_window_moves_only_world_structure_regions() {
        let mut classic = WorldParams::defaults(160, 102, 12_345);
        assert!(!classic.tect.planet_window, "the parity baseline lays plates out in the map's own rectangle");
        classic.map_width_km = 800.0;
        let mut on = classic.clone();
        on.tect.planet_window = true;
        assert!(generate_terrain(&classic).field == generate_terrain(&on).field, "a Classic world never reads the switch");

        let mut planet = WorldParams::defaults(160, 80, 12_345);
        planet.world = true;
        planet.map_width_km = 40_075.0;
        planet.world_structure.enabled = true;
        apply_world_structure_derivation(&mut planet);
        let mut on = planet.clone();
        on.tect.planet_window = true;
        let (a, b) = (generate_terrain(&planet), generate_terrain(&on));
        assert!(a.field == b.field && a.plate_id == b.plate_id, "the planet is not a window onto itself");

        let mut region = classic.clone();
        region.world_structure.enabled = true;
        apply_world_structure_derivation(&mut region);
        let mut on = region.clone();
        on.tect.planet_window = true;
        let (a, b) = (generate_terrain(&region), generate_terrain(&on));
        let plates = |ws: &WorldState| ws.plate_id.iter().collect::<std::collections::BTreeSet<_>>().len();
        assert!(plates(&b) < plates(&a), "a window holds fewer plates: {} against {}", plates(&b), plates(&a));
        let land = |ws: &WorldState| ws.field.iter().filter(|&&h| h as f64 >= ws.sea_level).count() as f64 / ws.field.len() as f64;
        assert!((land(&a) - land(&b)).abs() < 0.01, "the archetype's land share holds: {} against {}", land(&b), land(&a));
    }

    /// Protects: BR-2's switch (`TectonicParams::belt_zones`, owner Rulings KC D2 and KE) moves only a World Structure
    /// map that knows where it lies on the planet. It is off in the parity defaults (a literal); on, a Classic world and
    /// a World Structure region without a window (no planet frame) are bit-identical to off (identity by control flow,
    /// `belt_frame` in [`tectonic_substrate`]); a World Structure world map (the planet) moves. With BR-1's window on,
    /// Ruling KF's gate (`cartalith_terrain::belt::belts_on`) decides: a 3 200 km window always moves, and an 800 km
    /// window that shows too little collision margin for a belt of its width is bit-identical to off (the stamps).
    /// MUTATIONS: dropping the `.filter(..)` on `belt_frame` draws the belt with the switch off as well, so the two
    /// planet arms agree and this goes red; dropping the `belts_on` filter draws the 800 km window's belts.
    #[test]
    fn belt_zones_move_only_maps_with_a_planet_frame() {
        let mut classic = WorldParams::defaults(160, 102, 12_345);
        assert!(!classic.tect.belt_zones, "the parity baseline stamps its belts in grid cells");
        classic.map_width_km = 800.0;
        let mut on = classic.clone();
        on.tect.belt_zones = true;
        assert!(generate_terrain(&classic).field == generate_terrain(&on).field, "a Classic world never reads the switch");

        let mut region = classic.clone();
        region.world_structure.enabled = true;
        apply_world_structure_derivation(&mut region);
        let mut on = region.clone();
        on.tect.belt_zones = true;
        assert!(generate_terrain(&region).field == generate_terrain(&on).field, "a region that is no window has no frame");

        let mut planet = WorldParams::defaults(160, 80, 12_345);
        planet.world = true;
        planet.map_width_km = 40_075.0;
        planet.world_structure.enabled = true;
        apply_world_structure_derivation(&mut planet);
        let mut on = planet.clone();
        on.tect.belt_zones = true;
        let (a, b) = (generate_terrain(&planet), generate_terrain(&on));
        assert!(a.field != b.field, "the planet's belts are drawn in km");
        assert!(a.plate_id == b.plate_id, "the plates do not move");

        // BR-1's windows, through Ruling KF's gate.
        let window = |km: f64| {
            let mut w = region.clone();
            w.map_width_km = km;
            w.tect.planet_window = true;
            let mut on = w.clone();
            on.tect.belt_zones = true;
            (generate_terrain(&w), generate_terrain(&on))
        };
        let (a, b) = window(3200.0);
        assert!(a.field != b.field, "a 3 200 km window always draws its belts");
        let (a, b) = window(800.0);
        assert!(a.field == b.field, "an 800 km window without a belt-sized collision margin keeps the stamps");
    }

    /// Protects: BR-3's switch (`TectonicParams::belt_folds`) reaches generation and moves only maps whose belts are
    /// drawn at a grid fine enough for a fold. Off in the parity defaults (a literal). On: a Classic world is
    /// bit-identical (no belt); the planet at 160 cells (250 km cells) and a 3 200 km window at 160 cells (20 km) are
    /// bit-identical to BR-2's belts (folds of 5-14 km are sub-cell there and fade out, `FOLD_MIN_CELLS`); a 3 200 km
    /// window at 1 024 cells (3.1 km) moves, its fold belt far more than the land no belt reaches, and its rock reads
    /// the folds (LB-3: shale in the fold belt's synclines, none without the folds). MUTATIONS: `folds: p.tect.belt_folds`
    /// as `folds: false` in [`tectonic_substrate`] leaves the fine window unmoved; passing `fold: &[]` to `BeltRock` in
    /// [`generate_terrain_inner`] leaves its synclines capped.
    #[test]
    fn belt_folds_move_only_drawn_belts_on_a_fine_grid() {
        let mut classic = WorldParams::defaults(160, 102, 12_345);
        assert!(!classic.tect.belt_folds, "the parity baseline draws no folds");
        classic.map_width_km = 3200.0;
        let mut on = classic.clone();
        on.tect.belt_folds = true;
        assert!(generate_terrain(&classic).field == generate_terrain(&on).field, "a Classic world never reads the switch");

        let ws = |gw: usize, gh: usize, km: f64, world: bool, folds: bool| {
            let mut p = WorldParams::defaults(gw, gh, 12_345);
            p.world = world;
            p.map_width_km = km;
            p.world_structure.enabled = true;
            apply_world_structure_derivation(&mut p);
            p.tect.planet_window = !world;
            p.tect.belt_zones = true;
            p.tect.belt_folds = folds;
            p.geology_model = true;
            (generate_terrain(&p), p)
        };
        assert!(ws(160, 80, 40_075.0, true, false).0.field == ws(160, 80, 40_075.0, true, true).0.field, "no sub-cell folds on the planet");
        assert!(ws(160, 102, 3200.0, false, false).0.field == ws(160, 102, 3200.0, false, true).0.field, "no sub-cell folds at 20 km cells");
        let ((a, p), (b, _)) = (ws(1024, 656, 3200.0, false, false), ws(1024, 656, 3200.0, false, true));
        let zone = belt_zone_map(&p).expect("a 3 200 km window draws its belts (Ruling KF)");
        // The RMS change in the fold belt against the land no belt reaches: the folds are the belt's (the hypsometry
        // remap, refitted to the new land, moves the rest a little).
        let rms = |pick: &dyn Fn(usize) -> bool| {
            let (s, n) = (0..a.field.len()).filter(|&i| pick(i)).fold((0.0f64, 0usize), |(s, n), i| (s + f64::from(a.field[i] - b.field[i]).powi(2), n + 1));
            (s / n.max(1) as f64).sqrt()
        };
        let fold = rms(&|i| zone[i] == cartalith_terrain::belt::zone::FOLD_BELT);
        let away = rms(&|i| zone[i] == cartalith_terrain::belt::zone::NONE);
        assert!(fold > 0.0 && fold > 3.0 * away, "the folds move the fold belt ({fold}) more than the land away from it ({away})");
        // LB-3: the rock reads the folds: the fold belt's synclines are shale; without the folds none is (LB-4 caps it).
        let shale = |ws: &WorldState| {
            let col = ws.geology.column().expect("the geology model is on");
            (0..zone.len())
                .filter(|&i| zone[i] == cartalith_terrain::belt::zone::FOLD_BELT && ws.crust_field[i] >= 0.0)
                .filter(|&i| matches!(col.top(i), Some(cartalith_terrain::geology::Rock::Shale)))
                .count()
        };
        assert!(shale(&a) == 0 && shale(&b) >= 100, "synclines floored with shale: {} without folds, {} with", shale(&a), shale(&b));
    }

    /// Protects: CB-0's switch (`TectonicParams::belt_causal`, owner Rulings KK and KM; `MOUNTAIN_BELT_REALISM_STUDY.md`
    /// section 11.7) reaches generation through the orogen relief stage and moves only maps whose belts are drawn in
    /// zones. Off in the parity defaults (a literal). On: a Classic world (no zones) is bit-identical to off (identity
    /// by control flow). On a 3 200 km window with its belts drawn, the share of the drawn zones' land the relief stage
    /// raises by more than 100 m (relief on minus relief off) is under 0.7 of the switch-off arm's: the lift (up to 400 m
    /// at full belt weight) and the gullies are gone from the zones, and the dissection only lowers land. Measured on this
    /// window (2026-12-15): 0.028 with the switch against 0.059 without (0.47); the mutants below read 0.97 and 1.47.
    /// Since CB-2 the switch also draws the envelope with the relief stage off, so each switch-on run carries the same
    /// envelope and the relief stage's change is read against it. Until CB-3b this read the mean change over the zones
    /// (at least 40 m less with the switch); the mean mixes the lift with the dissection, which cuts deeper where the
    /// ground stands higher, and once CB-3b read the causal ground at the stamped field's scale the two cancelled
    /// (-554.9 m without the switch, -553.1 m with it; -618.8 m at CB-3's scale), so the test reads the raised share,
    /// which only the lift and the gullies make. And the late breach's mask
    /// takes the zones ([`late_breach_cells`]): a zone cell the belt weight leaves out is in, and without zones the mask
    /// is the old one. MUTATIONS: dropping `.filter(|_| p.tect.belt_causal)` from `causal_zone` takes the causal relief
    /// with the switch off too, so both differences agree and this goes red; `zone: causal_zone` as `zone: None` leaves
    /// the lift; `z[i] != ..::NONE` as `z[i] == 255` (no zone code) in `late_breach_cells` leaves the zone cell out.
    #[test]
    fn belt_causal_moves_only_belts_drawn_in_zones() {
        use cartalith_terrain::belt::zone;
        assert!(!WorldParams::defaults(16, 16, 1).tect.belt_causal, "the parity baseline has no causal pipeline");
        let mut classic = WorldParams::defaults(160, 102, 12_345);
        classic.map_width_km = 3200.0;
        classic.tect.orogen_relief = true;
        let mut on = classic.clone();
        on.tect.belt_causal = true;
        assert!(generate_terrain(&classic).field == generate_terrain(&on).field, "a Classic world draws no zones");

        let window = |relief: bool, causal: bool| {
            let mut p = WorldParams::defaults(160, 102, 12_345);
            p.map_width_km = 3200.0;
            p.world_structure.enabled = true;
            apply_world_structure_derivation(&mut p);
            p.tect.planet_window = true;
            p.tect.belt_zones = true;
            p.tect.orogen_relief = relief;
            p.tect.belt_causal = causal;
            (generate_terrain(&p), p)
        };
        // The share of the drawn zones' land (with the relief on) that the relief stage raises by more than 100 m.
        let relief_adds = |causal: bool| {
            let ((on, p), (off, _)) = (window(true, causal), window(false, causal));
            let z = belt_zone_map(&p).expect("a 3 200 km window draws its belts (Ruling KF)");
            let mpu = p.peak_m / (1.0 - on.sea_level);
            let drawn: Vec<usize> = (0..z.len()).filter(|&i| z[i] != zone::NONE && f64::from(on.field[i]) > on.sea_level).collect();
            assert!(drawn.len() >= 100, "the window holds belt land: {} cells", drawn.len());
            drawn.iter().filter(|&&i| f64::from(on.field[i] - off.field[i]) * mpu > 100.0).count() as f64 / drawn.len() as f64
        };
        let (old, new) = (relief_adds(false), relief_adds(true));
        println!("CB-0: the relief stage raises {old:.3} of drawn-zone land by over 100 m without the switch, {new:.3} with it");
        assert!(new < 0.7 * old, "the lift is off the drawn zones: {new:.3} raised with the switch against {old:.3} without");

        let belt = [0.0f32, 0.01, 0.5, 0.5];
        let zones = [zone::FOLD_BELT, zone::NONE, zone::NONE, zone::CORE];
        assert_eq!(late_breach_cells(&belt, 0.02, None), vec![0, 0, 1, 1], "without zones, the dissected belt alone");
        assert_eq!(late_breach_cells(&belt, 0.02, Some(&zones)), vec![1, 0, 1, 1], "with them, every zone cell too");
    }

    /// Protects: CB-8's hook in the relief stage (`MOUNTAIN_BELT_REALISM_STUDY.md` section 11.10, "CB-8's build
    /// specification, rock-free", steps 1-3). (a) [`cb8_relief_zones`] reads every drawn zone as the fold belt's code and
    /// leaves `NONE` alone (literal codes). (b) [`orogen_dissect`] with a causal zone map moves no zone cell and still
    /// dissects a belt cell no zone covers. (c) On a 3 200 km window with the switch on, the relief stage (relief on
    /// against off) lowers the causal belt's ground in its zones (`E` over 10 m, land, a drawn zone: D1 and D12, Ruling LA
    /// (ac)) by a median of more than 20 m, where without CB-8 the stand-in is pinned there and the gullies are off, so it
    /// moves that ground by a few metres at most (measured 2026-12-20 on this window's 20 km cells, where the network grid
    /// is the identity and D12's fade is one cell: 903 m with CB-8, 0.3 m with its call removed). (d) The rise is the
    /// same with the folds on and off (D5's `keep`: the folds stand from the start). MUTATIONS: the `dissect` call removed
    /// (`if let Some(c) = cb8 {` as `if let Some(c) = cb8.filter(|_| false) {` in [`orogen_relief_stage`]) reads (c)'s
    /// 0.3 m; `z[i] != NONE` in `orogen_dissect`'s pins as `== 255` moves (b)'s zone cell; `FOLD_BELT` as the core's code
    /// in `cb8_relief_zones` fails (a); the bare surface built with the folds (`inputs(false)` as `inputs(true)` in
    /// `tectonic_substrate`) fails (d). The stage's own wirings are [`the_relief_stage_wires_cb8_as_specified`]'s.
    #[test]
    fn belt_causal_dissects_its_ground_by_cb8() {
        use cartalith_terrain::belt::zone;
        assert_eq!(cb8_relief_zones(&[zone::NONE, zone::CORE, zone::FOREARC, zone::PLATEAU, zone::FOLD_BELT]), vec![0, 2, 2, 2, 2]);

        let (gw, gh) = (24, 16);
        let base: Vec<f32> = (0..gw * gh).map(|i| 0.5 + 0.02 * (i / gw) as f32 + 0.003 * ((i * 7) % 5) as f32).collect();
        let belt = vec![1.0f32; gw * gh];
        let zones: Vec<u8> = (0..gw * gh).map(|i| if i % gw < 12 { zone::FOLD_BELT } else { zone::NONE }).collect();
        let mut f = base.clone();
        orogen_dissect(&mut f, &belt, gw, gh, false, 0.4, 4000.0, &cartalith_terrain::orogen::OrogenTuning::default(), Some(&zones));
        assert!((0..gw * gh).filter(|&i| zones[i] != zone::NONE).all(|i| f[i].to_bits() == base[i].to_bits()), "a zone cell moved");
        assert!((0..gw * gh).any(|i| zones[i] == zone::NONE && f[i] != base[i]), "the stand-in still dissects outside the zones");

        let window = |relief: bool| {
            let mut p = WorldParams::defaults(160, 102, 12_345);
            p.map_width_km = 3200.0;
            p.world_structure.enabled = true;
            apply_world_structure_derivation(&mut p);
            (p.tect.planet_window, p.tect.belt_zones, p.tect.belt_causal, p.tect.orogen_relief) = (true, true, true, relief);
            p
        };
        let (on, off) = (window(true), window(false));
        let env = belt_envelope(&on).expect("a 3 200 km window draws its belts (Ruling KF)").env_m;
        let z = belt_zone_map(&on).expect("and its zones");
        let (a, b) = (generate_terrain(&on), generate_terrain(&off));
        let mpu = on.peak_m / (1.0 - a.sea_level);
        let mut drop: Vec<f64> = (0..env.len())
            .filter(|&i| f64::from(env[i]) > 10.0 && z[i] != zone::NONE && f64::from(b.field[i]) > b.sea_level)
            .map(|i| f64::from(b.field[i] - a.field[i]) * mpu)
            .collect();
        assert!(drop.len() >= 100, "the window holds causal ground: {} cells", drop.len());
        drop.sort_by(f64::total_cmp);
        let median = drop[drop.len() / 2];
        println!("CB-8: the relief stage lowers the causal ground by a median of {median:.1} m ({} cells)", drop.len());
        assert!(median > 20.0, "CB-8 erodes the causal ground: median lowered {median:.1} m");

        // (d) D5's `keep`: the rise is read on stage 5 with the folds left out, so the folds stand from the start and
        // the rise is the same with them on or off, bit for bit, and somewhere not 0. On CB-6's 800 km window at 2.5 km
        // cells, where the whalebacks stand (the 3 200 km window's 20 km cells place none).
        let folds = |on: bool| {
            let mut p = WorldParams::defaults(320, 204, 123_456);
            p.map_width_km = 800.0;
            p.world_structure.enabled = true;
            apply_world_structure_derivation(&mut p);
            (p.tect.planet_window, p.tect.belt_zones, p.tect.belt_causal, p.tect.belt_folds, p.tect.orogen_relief) = (true, true, true, on, true);
            belt_envelope(&p).expect("a belt on the window")
        };
        let (with, without) = (folds(true), folds(false));
        assert!(with.structure.fold_m.iter().filter(|&&f| f > 50.0).count() > 100, "the whalebacks stand");
        assert!(with.rise.iter().any(|&r| r > 0.0), "the belt rises somewhere");
        assert!(with.rise.iter().zip(&without.rise).all(|(a, b)| a.to_bits() == b.to_bits()), "the folds moved the rise");
    }

    /// Protects: the relief stage's own wiring of CB-8 ([`orogen_relief_stage`]; study section 11.10, "CB-8's build
    /// specification, rock-free", steps 1-3), which the generation tests cannot isolate (two wiring mutants survived the
    /// build and a third the verifier's run, 2026-12-20). A 320 x 240 km map of 5 km cells, a ramp with a little noise, all
    /// land, and the relief's belt weight 1 everywhere (`t` 1): a core block (columns 4-27) and a fold-belt block (36-59),
    /// rows 8-39, `NONE` around them. (a) With CB-8 given but no ground for it (`E` 0), the relief and the stand-in leave
    /// both blocks' interiors (past the relief's zone ramp, 3 x 2 cells) unmoved: the gully term is held off the core
    /// (step 1: CB-0 alone keeps a core's gullies) and the stand-in is pinned on the fold belt (step 2); on `NONE` ground
    /// they move cells by tens of metres. (b) Every cell zoned, `E` 1 000 m and `tune.floor_m` 400: the relief and the
    /// stand-in are held off, CB-8 alone erodes, no cell ends under the lower of its height before the stage and the sea
    /// plus 400 m, and that floor binds (D10, read from the `tune` given). MUTATIONS: the relief reading CB-0's zones
    /// (`relief_zone.as_deref().or(inp.zone)` as `inp.zone`) moves (a)'s core; the stand-in unpinned
    /// (`cb8.map(|c| c.zone)` as `None`) moves (a)'s fold belt; the floor at the sea itself (`let floor = inp.sea +
    /// cartalith_terrain::geology::m_to_norm(tune.floor_m, inp.sea, inp.peak_m);` as `let floor = inp.sea;`) fails (b).
    #[test]
    fn the_relief_stage_wires_cb8_as_specified() {
        use cartalith_terrain::belt::zone;
        let (gw, gh) = (64usize, 48usize);
        let n = gw * gh;
        let (sea, peak) = (0.4, 4000.0);
        let base: Vec<f32> = (0..n).map(|i| 0.42 + 0.004 * (gh - i / gw) as f32 + 0.0004 * ((i * 7 + (i / gw) * 3) % 5) as f32).collect();
        let t = vec![1.0f32; n];
        let run = |zone: &[u8], env: &[f32], tune: &cartalith_terrain::orogen::OrogenTuning| -> Vec<f32> {
            let rise = vec![0f32; n];
            let mut f = base.clone();
            let inputs = cartalith_terrain::orogen::OrogenInputs {
                gw,
                gh,
                world: false,
                seed: 7,
                map_width_km: 320.0,
                peak_m: peak,
                sea,
                t: &t,
                irregular: false,
                zone: Some(zone),
            };
            orogen_relief_stage(&mut f, &inputs, Some(Cb8Ground { zone, env_m: env, rise: &rise, cell_km: 5.0, beds: None }), tune);
            f
        };
        let mpu = peak / (1.0 - sea);
        let blocks: Vec<u8> = (0..n)
            .map(|i| match (i % gw, i / gw) {
                (4..=27, 8..=39) => zone::CORE,
                (36..=59, 8..=39) => zone::FOLD_BELT,
                _ => zone::NONE,
            })
            .collect();
        let tune = cartalith_terrain::orogen::OrogenTuning::default();
        let a = run(&blocks, &vec![0.0; n], &tune);
        let moved = |cols: std::ops::RangeInclusive<usize>| {
            (14..=33).flat_map(|y| cols.clone().map(move |x| y * gw + x)).map(|i| f64::from(a[i] - base[i]).abs() * mpu).fold(0.0, f64::max)
        };
        let (core, fold) = (moved(11..=20), moved(43..=52));
        let none = (0..n).filter(|&i| blocks[i] == zone::NONE).map(|i| f64::from(a[i] - base[i]).abs() * mpu).fold(0.0, f64::max);
        println!("relief stage: the core interior moved {core:.4} m, the fold belt's {fold:.4} m, NONE ground up to {none:.1} m");
        assert!(none > 10.0, "the relief and the stand-in act off the zones: {none:.1} m");
        assert!(core < 0.01, "step 1: the gully term is held off the core (moved {core:.4} m)");
        assert!(fold < 0.01, "step 2: the stand-in is pinned on the fold belt (moved {fold:.4} m)");

        let floor_m = 400.0;
        let all = vec![zone::FOLD_BELT; n];
        let b = run(&all, &vec![1000.0; n], &cartalith_terrain::orogen::OrogenTuning { floor_m, ..tune });
        let floor = sea + cartalith_terrain::geology::m_to_norm(floor_m, sea, peak);
        let under = (0..n).filter(|&i| f64::from(b[i]) < f64::from(base[i]).min(floor) - 1e-6).count();
        let at_floor = (0..n).filter(|&i| f64::from(base[i]) > floor && (f64::from(b[i]) - floor).abs() < 1e-6).count();
        let eroded = (0..n).filter(|&i| b[i] < base[i]).count();
        println!("relief stage: CB-8 lowers {eroded} cells, {at_floor} of them to the 400 m floor, {under} under it");
        assert!(eroded > n / 4, "CB-8 erodes the zoned map: {eroded} cells lowered");
        assert_eq!(under, 0, "D10: no cell under the lower of its height and the 400 m floor");
        assert!(at_floor > 0, "the floor binds somewhere");
    }

    /// Protects: CB-2 (`TectonicParams::belt_causal`; owner Rulings KK and KM; `MOUNTAIN_BELT_REALISM_STUDY.md` sections
    /// 11.1 stage 3 and 11.5's CB-C4 (b)) reaches generation. Off, no envelope ([`belt_envelope`] is `None`). On, a 3 200
    /// km window draws each margin's own crest: every margin's summit is the peak law at the margin's own convergence
    /// and planet length (Ruling IC item 8's fit, `peak_earth` being off here; never the map's `peak_m`), and its crest
    /// aim 0.57 of that (the measured share); the envelope reaches the field with the relief stage off. And an 800 km
    /// window of the same seed reads the pairs it shares with the 3 200 km one at the same convergence, length and
    /// summit to the bit (kilometres only: the length is read on the planet's grid, not the window's), and a world map
    /// reads its lengths from the same grid. MUTATIONS:
    /// `causal: Some(causal)` as `causal: None` in [`tectonic_substrate`] leaves no margin lines; `if p.peak_earth {
    /// peak_from_energy_earth } else { peak_from_energy }` with its arms swapped reads the other fit.
    #[test]
    fn belt_causal_draws_each_margins_own_crest() {
        let window = |km: f64, causal: bool| {
            let mut p = WorldParams::defaults(160, 102, 123_456);
            p.map_width_km = km;
            p.world_structure.enabled = true;
            apply_world_structure_derivation(&mut p);
            p.tect.planet_window = true;
            p.tect.belt_zones = true;
            p.tect.belt_causal = causal;
            p
        };
        assert!(belt_envelope(&window(3200.0, false)).is_none(), "off, no envelope");
        let p = window(3200.0, true);
        assert!(!p.peak_earth, "this test reads Ruling IC item 8's fit");
        let crate::BeltEnvelope { env_m: env, lines, .. } = belt_envelope(&p).expect("a 3 200 km window draws its belts (Ruling KF)");
        assert!(!lines.is_empty() && env.iter().any(|&e| e > 100.0), "{lines:?}");
        for l in &lines {
            assert_eq!(l.summit_m, peak_from_energy(l.v_cm, l.length_km), "{l:?}");
            assert!((l.crest_m - 0.57 * l.summit_m).abs() < 1e-9, "{l:?}");
        }
        assert!(generate_terrain(&window(3200.0, false)).field != generate_terrain(&p).field, "the envelope reaches the field");
        let small = belt_envelope(&window(800.0, true)).expect("this 800 km window draws its belts (Ruling KF)").lines;
        let shared: Vec<_> = small.iter().filter_map(|s| lines.iter().find(|l| l.pair == s.pair).map(|l| (s, l))).collect();
        println!("CB-2: {} of the 800 km window's {} margins shared with the 3 200 km window", shared.len(), small.len());
        assert!(!shared.is_empty(), "the two windows share a margin: {small:?} against {lines:?}");
        for (s, l) in shared {
            assert!(s.v_cm == l.v_cm && s.length_km == l.length_km && s.summit_m == l.summit_m, "{s:?} against {l:?}");
        }
        // A world map reads its pairs' lengths from the planet's grid as the windows do (its convergence comes from its
        // own plates, relaxed on its own grid, and is not compared): every margin it draws has the planet grid's length.
        let mut w = WorldParams::defaults(256, 128, 123_456);
        w.world = true;
        w.map_width_km = cartalith_terrain::planet_window::PLANET_KM;
        w.world_structure.enabled = true;
        apply_world_structure_derivation(&mut w);
        (w.tect.planet_window, w.tect.belt_zones, w.tect.belt_causal) = (true, true, true);
        let drawn = belt_envelope(&w).expect("a world map draws its belts").lines;
        let planet = cartalith_terrain::planet_window::planet_plates(w.tect.seed, world_structure_derived(&w).0, w.tect.lloyd);
        let on_planet = cartalith_terrain::planet_window::planet_margins(&planet, w.tect.seed, w.tect.warp);
        assert!(drawn.iter().any(|l| l.cells > 20), "{drawn:?}");
        for l in &drawn {
            assert_eq!(l.length_km, on_planet[&l.pair].length_km, "{l:?}");
        }
    }

    /// An 800 km window of Earth-like World Structure on the planet's plates, the causal switch as given: 160 x 102 cells,
    /// the seed named. Seed 4242 fails Ruling KF's gate here and seed 123 456 passes it (both measured 2026-12-15, the
    /// summit and the zone checks below read the tier either way).
    fn cb4_window(seed: i32, causal: bool) -> WorldParams {
        let mut p = WorldParams::defaults(160, 102, seed);
        p.map_width_km = 800.0;
        p.world_structure.enabled = true;
        apply_world_structure_derivation(&mut p);
        (p.tect.planet_window, p.tect.belt_zones, p.tect.belt_causal) = (true, true, causal);
        p
    }

    /// Protects: CB-4's front tier (owner Rulings KM O1 and KP (a); `MOUNTAIN_BELT_REALISM_STUDY.md` section 11.3). Where
    /// Ruling KF's gate is shut (800 km, seed 4242) the switch on draws the front tier in place of the stamps: a belt
    /// ([`belt_envelope`] is `Some`, `front`), every margin's summit the peak law's own base (`PEAK_BASE_M`, no
    /// convergence left), its crest 0.57 of that, a zone map with a core and no plateau, and a crest under 1 700 m (0.57 of
    /// 2 000 times the culmination's 1.345 at most); and the field is not the switch-off field (the stamps are gone).
    /// Where the gate is open (123 456) the tier is the full one: not `front`, the summit the law's at the margin's own
    /// convergence. The switch off draws no belt in either. MUTATIONS: `let front = !gate_open && p.tect.belt_causal;` as
    /// `let front = false;` (and `belt_inputs.filter(|_| gate_open || front)` then shuts the window: no envelope);
    /// `let v_cm = if cz.front { 0.0 } else { v_cm };` in `belt::causal_sections` as `let v_cm = v_cm;` (the front tier
    /// reads its real convergence: summit and plateau); `front` dropped from `Causal { .., front }` in [`tectonic_substrate`]
    /// as `front: false`.
    #[test]
    fn belt_causal_draws_the_front_tier_where_the_gate_is_shut() {
        assert!(belt_envelope(&cb4_window(4242, false)).is_none(), "off, no envelope");
        let p = cb4_window(4242, true);
        let b = belt_envelope(&p).expect("a gate-shut window draws the front tier under the switch");
        assert!(b.front && !b.lines.is_empty(), "{:?}", b.lines);
        for l in &b.lines {
            assert_eq!(l.summit_m, PEAK_BASE_M, "the front tier's summit is the law's base: {l:?}");
            assert!((l.crest_m - 0.57 * PEAK_BASE_M).abs() < 1e-9, "{l:?}");
        }
        let top = b.env_m.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        assert!(top > 400.0 && top < 1700.0, "a low belt, still a belt: crest {top} m");
        let zones = belt_zone_map(&p).expect("zones under the front tier");
        assert!(zones.contains(&cartalith_terrain::belt::zone::CORE), "a core");
        assert!(!zones.contains(&cartalith_terrain::belt::zone::PLATEAU), "no plateau on the front tier");
        assert!(generate_terrain(&cb4_window(4242, false)).field != generate_terrain(&p).field, "the stamps are gone");
        let open = belt_envelope(&cb4_window(123_456, true)).expect("an open gate draws the full tier");
        assert!(!open.front && open.lines.iter().any(|l| l.summit_m > PEAK_BASE_M + 500.0), "{:?}", open.lines);
    }

    /// Protects: CB-4b's island arcs reach the finished world (owner Ruling KR; study section 11.3): on the 800 km seed-2
    /// window (the front tier, an island arc to the south-west), the switch on carries arc cells, and some of the cells
    /// that stood under the sea in `S0` finish above it (islands) while most of the arc's S0-sea cells stay under it
    /// (straits: a chain, not a wall). The same window with the switch off, and a window whose gate is open (the full
    /// tier), carry no arcs. MUTATIONS: `belt.arc.clone()` in [`tectonic_substrate`] as `Default::default()` (no island
    /// stands).
    #[test]
    fn belt_causal_stands_an_island_chain_on_the_front_tier_arc() {
        let p = cb4_window(2, true);
        let b = belt_envelope(&p).expect("the front tier");
        assert!(b.front);
        let ws = generate_terrain(&p);
        let sea0 = cartalith_terrain::belt::sea_of(&b.raw0, 1.0 - p.world_structure.continentality);
        let arc: Vec<usize> = (0..b.arc.top_m.len()).filter(|&i| b.arc.top_m[i].is_finite() && sea0[i]).collect();
        let up = arc.iter().filter(|&&i| f64::from(ws.field[i]) > ws.sea_level).count();
        assert!(arc.len() > 300, "the arc has sea cells: {}", arc.len());
        assert!(up >= 5 && up * 5 < arc.len() * 2, "islands over the sea, as a chain with straits: {up} of {}", arc.len());
        assert!(belt_envelope(&cb4_window(2, false)).is_none());
        assert!(belt_envelope(&cb4_window(123_456, true)).expect("full tier").arc == cartalith_terrain::belt::Arcs::default());
    }

    /// Protects: which margins' old stamps a causal belt takes off (CB-4 and CB-4b): a collision's and an ocean-continent
    /// margin's always (the belt draws them), an ocean-ocean margin's (an island arc) only at the front tier, where the belt
    /// draws it as an arc; at the full tier the island arc keeps its stamp, and every other kind (a rift, a transform, no
    /// margin) keeps its stamp at both. Why the island arc's stamp goes at the front tier: kept, its ridge stays ground in
    /// `S0` and the arc's own edifice stands on it, a continuous ridge and not a chain (README of the arc cores, section 3).
    /// MUTATIONS: the island-arc arm dropped from [`belt_replaces_stamp`] (the stamp stays at the front tier); the arm read without `front` (the full tier loses it); the collision arm dropped.
    #[test]
    fn a_belt_takes_the_island_arc_stamp_off_at_the_front_tier_only() {
        use cartalith_terrain::btype::{ARC_OO, COLLISION, SUBDUCTION_OC};
        for front in [false, true] {
            assert!(belt_replaces_stamp(COLLISION, front) && belt_replaces_stamp(SUBDUCTION_OC, front), "front {front}");
            assert!(!belt_replaces_stamp(0, front) && !belt_replaces_stamp(4, front) && !belt_replaces_stamp(5, front), "front {front}");
        }
        assert!(belt_replaces_stamp(ARC_OO, true), "the front tier draws the island arc itself");
        assert!(!belt_replaces_stamp(ARC_OO, false), "the full tier keeps the island arc's stamp");
    }

    /// Protects: the **call** that takes the island arc's stamp off in [`tectonic_substrate`], not only the rule
    /// ([`belt_replaces_stamp`], which the test above reads alone: the verifier found that `belt_replaces_stamp(pl.kind, false)`
    /// at the call survived every belt test). [`BeltEnvelope::arc_stamps`] counts the ocean-ocean polylines left stamped in
    /// `S0`'s field. The 800 km 160 x 102 windows of seeds 1, 2, 3, 5 and 6 draw the front tier and carry island-arc
    /// margins (18, 47, 22, 18 and 35 of their polylines with the stamp kept, measured 2026-12-20 with the call's `front` as
    /// `false`): none is left. Seeds 4 and 26 open Ruling KF's gate (the full tier, 2 and 60 left): the stamps stay. MUTATIONS:
    /// `front` as `false` in `graph.polylines.retain(|pl| !belt_replaces_stamp(pl.kind, front))` (the front tier keeps them:
    /// red); as `true` (the full tier loses them: red).
    #[test]
    fn the_island_arc_stamp_is_taken_off_in_the_front_tier_world_only() {
        for seed in [1, 2, 3, 5, 6, 4, 26] {
            let mut p = cb4_window(seed, true);
            resolve_peak(&mut p);
            let b = belt_envelope(&p).expect("a belt is drawn");
            if b.front {
                assert_eq!(b.arc_stamps, 0, "seed {seed}: the front tier draws the island arc, its stamp is gone");
            } else {
                assert!(b.arc_stamps > 0, "seed {seed}: the full tier keeps the island arc's stamp");
            }
        }
        assert!([1, 2, 3, 5, 6].iter().all(|&s| belt_envelope(&cb4_window(s, true)).is_some_and(|b| b.front)), "seeds 1, 2, 3, 5 and 6 are front-tier worlds");
        assert!([4, 26].iter().all(|&s| belt_envelope(&cb4_window(s, true)).is_some_and(|b| !b.front)), "seeds 4 and 26 are full-tier worlds");
    }

    /// Protects: the island arcs' cells are left out of the world's sea-level solve where it counts (the wiring of
    /// `arc_islands` in [`generate_terrain`]; the unit test below covers the solve itself). **The app's world** at 800 km seed 2
    /// ([`app_flag_window`], 1 024 x 656 cells; the 160 x 102 window the test read until 2026-12-20 has only 23 island cells
    /// since the ragged islands, too few to tell the two builds apart) has 6 802 island cells
    /// ([`cartalith_terrain::belt::arc_islands`]); the exact solve leaves the plains their land share and the islands stand over
    /// the level in addition, so the cells over the sea level run over the archetype's share: by 2 652 cells as built (the
    /// plains fall short of their share by the rest: the later stages move the coast), by 1 223 with the islands counted in the
    /// pool, where they take a share of the land. Asserts the excess is at least a third of the island cells (2 267).
    /// MUTATION: `.filter(|m| m.iter().any(|&k| k));
    /// let causal_sea` as `.filter(|_| false); let causal_sea` in `generate_terrain`.
    #[test]
    fn the_island_cells_stand_over_the_land_share_in_the_generated_world() {
        let mut p = app_flag_window(2);
        p.tect.belt_causal = true;
        resolve_peak(&mut p);
        let b = belt_envelope(&p).expect("the front tier");
        let ws = generate_terrain(&p);
        let isl = cartalith_terrain::belt::arc_islands(&b.raw0, &ws.field, &b.arc, b.sea, 1.0 - p.world_structure.continentality).iter().filter(|&&k| k).count();
        let over = ws.field.iter().filter(|&&v| f64::from(v) > ws.sea_level).count();
        let share = (p.world_structure.continentality * ws.field.len() as f64) as usize;
        assert!(isl >= 5_000, "island cells over the coast: {isl}");
        assert!(over >= share + isl / 3, "{over} cells over the level, the share {share}, islands {isl}");
    }

    /// Protects: the island arcs' cells stay out of the sea-level solve ([`world_sea_level_without`]). A field of 110
    /// cells: 100 plains 0.00 to 0.99 and 10 island cells at 1.5, a land share of 0.3. Solved with the islands counted,
    /// 33 cells are over the level, 23 of them plains; with the islands left out, the plains keep their 30 (29 to 31: the
    /// target is a floored float product) and the 10 islands stand over the level as well. MUTATION: `.filter(|&(_, &k)|
    /// !k)` as `.filter(|_| true)` in [`world_sea_level_without`].
    #[test]
    fn island_cells_are_left_out_of_the_sea_level_solve() {
        let field: Vec<f32> = (0..110).map(|i| if i < 100 { i as f32 / 100.0 } else { 1.5 }).collect();
        let islands: Vec<bool> = (0..110).map(|i| i >= 100).collect();
        let plains_over = |s: f64| field[..100].iter().filter(|&&v| f64::from(v) > s).count();
        let counted = plains_over(world_sea_level(true, &field, 0.3));
        assert!((22..=24).contains(&counted), "counted, the islands take a share of the land: {counted} plains over");
        let s = world_sea_level_without(&islands, &field, 0.3);
        assert!((29..=31).contains(&plains_over(s)), "left out, the plains keep their 30 %: {}", plains_over(s));
        assert!(field[100..].iter().all(|&v| f64::from(v) > s), "and the islands stand over the level");
    }

    /// Protects: CB-4's exact sea level reaches generation only under a causal belt ([`world_sea_level`]): exact, the
    /// level leaves exactly `floor((1 - continentality) n)` cells under it; the reference's, on the same crowded coast,
    /// leaves more cells on land than the archetype promises. MUTATIONS: `if exact {` as `if !exact {` in
    /// [`world_sea_level`]; `solve_sea`'s `causal_sea.is_some()` argument as `false` is the wiring's, caught by the B13a
    /// bar in the harness and not here.
    #[test]
    fn the_exact_sea_level_is_used_only_under_a_causal_belt() {
        let mut field: Vec<f32> = (0..600).map(|i| 0.10 + 0.4 * i as f32 / 600.0).collect();
        field.extend((0..100).map(|i| 0.5 + 0.000_000_2 * i as f32));
        field.extend((0..300).map(|i| 0.7 + 0.2 * i as f32 / 300.0));
        let land = |sea: f64| field.iter().filter(|&&v| f64::from(v) > sea).count();
        assert_eq!(land(world_sea_level(true, &field, 0.3)), 300, "exact: the promised 30 %");
        assert!(land(world_sea_level(false, &field, 0.3)) > 350, "the reference gives the coast's bin to land");
        assert_eq!(world_sea_level(false, &field, 0.3), apply_world_structure_sea_level(&field, 0.3), "off, the reference's own");
    }

    /// Protects: CB-4's late-breach rule reaches only a world with a causal belt ([`breach_leaves_deep_sea`]): with
    /// `causal_drawn` false no cell, however deep, leaves the mask (the switch-off arm's mask is the old one, which no
    /// generation test of the switched arm reads); with it true a cell more than the cap under the sea leaves it and a
    /// cell within the cap (a gorge floor dipping just under the sea) stays. Sea 0.4, cap 0.01. MUTATIONS: `causal_drawn
    /// && ` dropped from [`breach_leaves_deep_sea`] (the off arm leaves a deep cell out: red); `<` as `>` (red).
    #[test]
    fn the_late_breach_leaves_deep_sea_alone_only_under_a_causal_belt() {
        assert!(!breach_leaves_deep_sea(false, 0.1, 0.4, 0.01), "off: a deep cell stays breach ground");
        assert!(breach_leaves_deep_sea(true, 0.1, 0.4, 0.01), "on: a cell 0.3 under the sea is a sea");
        assert!(!breach_leaves_deep_sea(true, 0.395, 0.4, 0.01), "on: a cell within the cap stays breach ground");
    }

    /// The cells of `field` under `sea_level` that no path of under-sea cells joins to the map's border (an enclosed sea),
    /// and, of those, how many lie deeper than `cap` under it: `(enclosed, deeper_than_cap)`.
    fn enclosed_sea(field: &[f32], gw: usize, gh: usize, sea_level: f64, cap: f64) -> (usize, usize) {
        let under = |i: usize| f64::from(field[i]) < sea_level;
        let mut open = vec![false; gw * gh];
        let mut stack: Vec<usize> = (0..gw * gh).filter(|&i| under(i) && (i % gw == 0 || i / gw == 0 || i % gw + 1 == gw || i / gw + 1 == gh)).collect();
        for &i in &stack {
            open[i] = true;
        }
        while let Some(i) = stack.pop() {
            let (x, y) = (i % gw, i / gw);
            for j in [(x > 0).then(|| i - 1), (x + 1 < gw).then(|| i + 1), (y > 0).then(|| i - gw), (y + 1 < gh).then(|| i + gw)].into_iter().flatten() {
                if under(j) && !open[j] {
                    open[j] = true;
                    stack.push(j);
                }
            }
        }
        let enclosed: Vec<usize> = (0..gw * gh).filter(|&i| under(i) && !open[i]).collect();
        (enclosed.len(), enclosed.iter().filter(|&&i| f64::from(field[i]) < sea_level - cap).count())
    }

    /// Protects: CB-4's late breach mask (`tect.belt_causal`, a causal belt drawn): an enclosed sea deeper than the notch
    /// cap is a sea, not a hollow. 800 km seed 2 on 1 024 x 656 cells, the app's height flags ([`app_flag_window`]) draws the
    /// front tier over an ocean-continent margin whose forearc basin the arc and the continent enclose, which the breach's
    /// fill raised out of the sea (land share 0.30 -> 0.336 on the first build) until the mask left deep sea out.
    /// Two reads. (1) **The sea itself** (the direct one; the follow-up of 2026-12-20 replaced a land-share read that the
    /// mutant moved by only 0.006): the enclosed sea cells ([`enclosed_sea`]) deeper than the notch cap (50 m) number over
    /// 2 000 (4 079 as built, 530 with the rule dropped). (2) **Bar B13a on this world, islands included** (the verifier's
    /// finding 5 on `0f5bb3fb`: +0.0064 there, over the 0.005 bar): the finished land share with the switch is within 0.005 of
    /// the switch off's (+0.0030 as built: 0.3009 without, 0.3039 with, 6 802 island cells). MUTATION: `&& !deep_sea(i)`
    /// dropped from the mask in [`generate_terrain_inner`]'s late breach (the enclosed deep sea falls to 530: red on (1)).
    /// (2) is the B13a bar's own row for this world and is guarded in the harness by the island constants; no one literal
    /// turns it red.
    #[test]
    fn belt_causal_leaves_an_enclosed_sea_out_of_the_late_breach() {
        let mut p = app_flag_window(2);
        let mut world = |causal: bool| {
            p.tect.belt_causal = causal;
            resolve_peak(&mut p);
            generate_terrain(&p)
        };
        let (off, on) = (world(false), world(true));
        let share = |w: &WorldState| w.field.iter().filter(|&&v| f64::from(v) > w.sea_level).count() as f64 / w.field.len() as f64;
        println!("CB-4: finished land share {:.4} without the switch, {:.4} with it", share(&off), share(&on));
        assert!((share(&on) - share(&off)).abs() < 0.005, "B13a: land share {:.4} with the switch against {:.4} without", share(&on), share(&off));
        let cap = cartalith_terrain::geology::m_to_norm(cartalith_terrain::orogen::OrogenTuning::default().breach_max_depth_m, on.sea_level, p.peak_m);
        let (enclosed, deep) = enclosed_sea(&on.field, p.gw, p.gh, on.sea_level, cap);
        println!("CB-4: enclosed sea {enclosed} cells, {deep} deeper than the notch cap");
        assert!(deep > 2_000, "the enclosed sea survives the late breach: {deep} of {enclosed} cells deeper than the cap");
    }

    /// Protects: the substrate's call passes the joined surface as `level_land`'s basin reference (Ruling LA (an)), which
    /// the hypsometry unit tests cannot see. The app's 800 km world, seed 71077345 (the investigation's world), causal
    /// belts on, previewed through the real substrate (`preview::preview_field`) at 256 cells: the land cells pooled deeper
    /// than the lake classifier's depth (0.004 of the field, `cartalith_civ::LAKE_DEPTH`, which this crate cannot name)
    /// under their Priority-Flood fill, with the reference against the same world levelled on the ground's own basins
    /// (`SUBSTRATE_OWN_BASINS`): at least 10 % more with the reference (measured 2026-12-20: 715 against 581). MUTATION: `substrate_basin_ref(Some(&joined))` as
    /// `substrate_basin_ref(None)` in [`tectonic_substrate`] (the two arms are then one), and this goes red.
    #[test]
    fn the_substrate_levelling_keeps_the_basins_the_envelope_rims() {
        let mut p = app_flag_window(71_077_345);
        p.tect.belt_causal = true;
        resolve_peak(&mut p);
        let deep = |own: bool| {
            SUBSTRATE_OWN_BASINS.with(|c| c.set(own));
            let (field, b) = preview::preview_field(&p, 256).expect("a 256-cell preview");
            SUBSTRATE_OWN_BASINS.with(|c| c.set(false));
            let gh = field.len() / 256;
            let (fill, _) = cartalith_terrain::hypsometry::spill_and_basin_weight(&field, b, &[], cartalith_terrain::hypsometry::BasinGrid { gw: 256, gh, wrap: p.world });
            (0..field.len()).filter(|&i| f64::from(field[i]) > b && f64::from(fill[i] - field[i]) > 0.004).count()
        };
        let (with, own) = (deep(false), deep(true));
        println!("Ruling LA (an): {with} cells deeper than the lake depth with the joined reference, {own} on the ground's own basins");
        // Measured 2026-12-20 (branch head 77c0267c plus this change): 715 against 581, 23 % more. The bar asks for 10 %,
        // so a change elsewhere in the belt (CB-6's basin fill) can move both without turning this red, and the mutant's
        // equal arms cannot pass it.
        assert!(own >= 100, "the world holds basins on its own ground: {own}");
        assert!(with * 10 >= own * 11, "the joined reference keeps the envelope's basins: {with} deep cells against {own} without it");
    }

    /// **The app's world at 800 km** (`seed`, 1 024 x 656 cells): the height flags of Rulings IE to KI and the relief stage,
    /// restated here because this crate cannot read `cartalith-godot`'s `params::defaults`, with World Structure 0.30 land
    /// derived; `tect.belt_causal` is left off for the caller to set. The world the late-breach test and the B13a bar's
    /// app-flag row read.
    fn app_flag_window(seed: i32) -> WorldParams {
        let mut p = WorldParams::defaults(1024, 656, seed);
        p.map_width_km = 800.0;
        p.world_structure = WorldStructureParams { enabled: true, continentality: 0.30, fragmentation: 0.50, tectonic_energy: 0.60, ocean_depth: 0.60, hotspot_density: 0.20 };
        apply_world_structure_derivation(&mut p);
        (p.tect.planet_window, p.tect.belt_zones, p.tect.belt_folds, p.tect.boundary_crossing_number) = (true, true, true, true);
        (p.peak_auto, p.peak_earth, p.hypsometry_earth, p.hypsometry_ii, p.hypsometry_il, p.hypsometry_ki) = (true, true, true, true, true, true);
        (p.tect.orogen_relief, p.tect.orogen_gully_irregular, p.tect.high_ceiling, p.geology_model) = (true, true, true, true);
        p.use_gpu = false;
        p
    }

    /// Protects: CB-6's wiring (study section 11.10, round 4; Rulings KS, KX and KZ) on the 800 km window at 2.5 km cells
    /// (seed 123 456, the full tier): (step 1) under the causal switch the envelope carries no BR-3 fold field, so `E` is
    /// the same bit for bit with `tect.belt_folds` on and off; (stage 5) with it on, the whalebacks stand (fold cells,
    /// axes) and stage 5 raises the joined field `S3` and never lowers it (recomputed here from the envelope's own
    /// pieces, as the harness does); with it off, stage 5 carries no fold and no axis; and the generated world differs
    /// between the two (stage 5 reaches it). MUTATIONS: `folds: p.tect.belt_folds && !p.tect.belt_causal` as
    /// `folds: p.tect.belt_folds` (BR-3's field joins `E`); `folds: p.tect.belt_folds,` in the stage-5 call as
    /// `folds: false,` (no whalebacks); the match arm's `field` as `s3` (stage 5 never reaches the world).
    #[test]
    fn belt_causal_stage_5_stands_whalebacks_on_the_joined_field() {
        let window = |folds: bool| {
            let mut p = WorldParams::defaults(320, 204, 123_456);
            p.map_width_km = 800.0;
            p.world_structure.enabled = true;
            apply_world_structure_derivation(&mut p);
            (p.tect.planet_window, p.tect.belt_zones, p.tect.belt_causal, p.tect.belt_folds) = (true, true, true, folds);
            p
        };
        let (on, off) = (window(true), window(false));
        let b = belt_envelope(&on).expect("a belt on the window");
        let b0 = belt_envelope(&off).expect("the same belt");
        assert!(b.env_m.iter().zip(&b0.env_m).all(|(a, c)| a.to_bits() == c.to_bits()), "E carries no fold field under the switch");
        let s = &b.structure;
        assert!(!s.axes.is_empty() && s.fold_m.iter().filter(|&&f| f > 50.0).count() > 100, "whalebacks: {} axis points", s.axes.len());
        let zone = belt_zone_map(&on).expect("zones");
        let s3 = cartalith_terrain::belt::join_envelope(&b.raw0, &b.under, &b.ground, &b.env_m, &zone, &b.arc, 1.0 - on.world_structure.continentality, on.peak_m);
        assert_eq!(s.field.len(), s3.len());
        assert!(s.field.iter().zip(&s3).all(|(f, g)| *f >= *g - 1e-6), "stage 5 lowers no cell of S3");
        assert!(s.field.iter().zip(&s3).filter(|(f, g)| *f > *g).count() > 100, "stage 5 raises the folds");
        assert!(b0.structure.fold_m.is_empty() && b0.structure.axes.is_empty(), "no whalebacks with the folds off");
        assert!(generate_terrain(&on).field != generate_terrain(&off).field, "stage 5 reaches the world");
    }

    /// The 3 200 km window CB-3's tests read: [`belt_causal_draws_each_margins_own_crest`]'s (160 x 102, seed 123456,
    /// Earth-like World Structure derived, BR-1's window, BR-2's zones) with `tect.belt_causal` on and Ruling IH's
    /// levelling with Ruling II's basins (Ruling IL's share and KI's bound off, so the levelled land's median is the
    /// remap's own target, `hypsometry::EARTH_MEDIAN_LAND_M`).
    fn cb3_window() -> WorldParams {
        let mut p = WorldParams::defaults(160, 102, 123_456);
        p.map_width_km = 3200.0;
        p.world_structure.enabled = true;
        apply_world_structure_derivation(&mut p);
        (p.tect.planet_window, p.tect.belt_zones, p.tect.belt_causal) = (true, true, true);
        (p.hypsometry_earth, p.hypsometry_ii) = (true, true);
        p
    }

    /// The median of a sample (upper middle), NaN when it is empty.
    fn median_of(mut v: Vec<f64>) -> f64 {
        v.sort_by(f64::total_cmp);
        v.get(v.len() / 2).copied().unwrap_or(f64::NAN)
    }

    /// Protects: CB-3 (owner Rulings KK item 2 and KM O6; `MOUNTAIN_BELT_REALISM_STUDY.md` section 11.1, stage 3): with
    /// the switch on, (a) the ground under the envelope is levelled before the envelope joins, on the land with no belt:
    /// its land median, in the world's metres, is the levelling's target (Earth's 420.5 m, Ruling IH; the remap fits it
    /// by bisection on a sample, so within 15 m) where the unlevelled ground stands far above it; (b) the world's land
    /// share is the one the switch off gives (bar B13a), with the orogen relief and Ruling DB's early level off and on:
    /// the world solves its sea level again after the volcanoes (the study's section 11.8 fallback), where keeping `S0`'s
    /// left a rim of low land round the coasts (+0.010 of the map on 3 200 km 31337 at 2 048 cells, against B13a's
    /// 0.005). This window is coarser, so the bound is 0.0015 of the map, measured between the two: as built (CB-3b,
    /// 2026-12-15) it reads +0.0002 and -0.0010, with `S0`'s level kept -0.0020 and -0.0023 (CB-3, 2026-12-14: +0.0010
    /// and +0.0006 against -0.0029 and -0.0032, under the 0.002 bound it had then); (c) the belt's
    /// land (`E` over 1 km) stands on the levelled ground: on the finished world the median of its height less `E` lies
    /// between -400 m and 900 m (462 m as built; 637 m with the ground left unlevelled, which (a) catches first, at
    /// CB-3b's scale; at CB-3's, 496 and 1 200 m; CB-2's worlds read 1.2-4.7 km at 3 200 km); and (d) nothing levels the
    /// land again afterwards: with the app's levelling (Ruling IL's share and KI's bound on) the land with no belt (`E`
    /// under 1 m) has its finished median within 30 m of the levelled ground's (432 m levelled, 429 m finished as built;
    /// 356 m finished with the old remap site run again, 2026-12-15. At CB-3's scale the bound was 80 m, with 546 / 527 /
    /// 358 m: CB-3b's ground stands lower, so the old site's second pass moves it less). MUTATIONS: `level_land(p, &mut ground, sea, None, false, gw, gh, world);` deleted in
    /// [`tectonic_substrate`] (a, c); `if p.hypsometry_earth && causal_sea.is_none() {` as `if p.hypsometry_earth {` in
    /// `generate_terrain_inner` (d); `let sea_level = if let Some(s) = early_sea {` as `let sea_level = if let Some(s) =
    /// early_sea.or(causal_sea) {` there, and `Some(if p.world_structure.enabled {` as `Some(if let Some(s) = causal_sea
    /// { s } else if p.world_structure.enabled {` (b).
    #[test]
    fn belt_causal_levels_the_ground_before_the_envelope() {
        let p = cb3_window();
        let b = belt_envelope(&p).expect("a 3 200 km window draws its belts (Ruling KF)");
        let mpu = p.peak_m / (1.0 - b.sea);
        let ground = median_of(b.ground.iter().filter(|&&g| f64::from(g) > b.sea).map(|&g| (f64::from(g) - b.sea) * mpu).collect());
        let ws = generate_terrain(&p);
        let belt: Vec<f64> =
            (0..ws.field.len()).filter(|&i| b.env_m[i] > 1000.0 && f64::from(ws.field[i]) > ws.sea_level).map(|i| (f64::from(ws.field[i]) - ws.sea_level) * mpu - f64::from(b.env_m[i])).collect();
        let stands = median_of(belt.clone());
        println!("CB-3: levelled ground median {ground:.0} m; belt land less E, median {stands:.0} m over {} cells; sea {} / {}", belt.len(), ws.sea_level, b.sea);
        assert!((ground - cartalith_terrain::hypsometry::EARTH_MEDIAN_LAND_M).abs() < 15.0, "the ground is levelled: median {ground:.0} m");
        let land = |p: &WorldParams| {
            let w = generate_terrain(p);
            w.field.iter().filter(|&&v| f64::from(v) > w.sea_level).count() as f64 / w.field.len() as f64
        };
        let unswitched = |p: &WorldParams| {
            let mut o = p.clone();
            o.tect.belt_causal = false;
            o
        };
        let (on, off) = (ws.field.iter().filter(|&&v| f64::from(v) > ws.sea_level).count() as f64 / ws.field.len() as f64, land(&unswitched(&p)));
        println!("CB-3: land share {on:.4} on, {off:.4} off");
        assert!((on - off).abs() < 0.0015, "the world keeps the archetype's land share (B13a): {on:.4} against {off:.4}");
        assert!(belt.len() >= 50, "the window holds belt land over 1 km: {} cells", belt.len());
        assert!((-400.0..900.0).contains(&stands), "the belt stands on the levelled ground: median height less E {stands:.0} m");
        // With the orogen relief and Ruling DB's higher ceiling on (the app's), the level is settled early, before the
        // ceiling (`early_sea`); it keeps the land share there too.
        let mut q = p.clone();
        (q.tect.orogen_relief, q.tect.high_ceiling) = (true, true);
        let (on, off) = (land(&q), land(&unswitched(&q)));
        println!("CB-3: land share {on:.4} on, {off:.4} off, with the early level");
        assert!((on - off).abs() < 0.0015, "the early level keeps the land share (B13a): {on:.4} against {off:.4}");
        // With Ruling IL's share and KI's bound (the app's levelling), the land with no belt is levelled once: on the
        // finished world its median stands where the levelled ground put it.
        let mut r = p.clone();
        (r.hypsometry_il, r.hypsometry_ki) = (true, true);
        let br = belt_envelope(&r).expect("the same belts");
        let wr = generate_terrain(&r);
        let mr = r.peak_m / (1.0 - br.sea);
        let plain: Vec<usize> = (0..wr.field.len()).filter(|&i| br.env_m[i].abs() < 1.0 && f64::from(br.ground[i]) > br.sea).collect();
        let before = median_of(plain.iter().map(|&i| (f64::from(br.ground[i]) - br.sea) * mr).collect());
        let after = median_of(plain.iter().map(|&i| (f64::from(wr.field[i]) - wr.sea_level) * mr).collect());
        let all_l = median_of(br.ground.iter().filter(|&&g| f64::from(g) > br.sea).map(|&g| (f64::from(g) - br.sea) * mr).collect());
        let all_f = median_of(wr.field.iter().filter(|&&g| f64::from(g) > wr.sea_level).map(|&g| (f64::from(g) - wr.sea_level) * mr).collect());
        println!("CB-3: IL+KI no-belt land median {before:.0} m levelled, {after:.0} m finished, over {} cells; all land {all_l:.0} / {all_f:.0} m", plain.len());
        assert!(plain.len() >= 500, "the window holds land with no belt: {} cells", plain.len());
        assert!((after - before).abs() < 30.0, "the land with no belt is levelled once: median {before:.0} m levelled, {after:.0} m finished");
    }

    /// Protects: CB-3's stage 3 builds its ground from `S0` with the stamps under the drawn zones taken off
    /// (`belt::ground_under`; CB-2 found an arc-typed stretch's trench running down the crest without it), not from `S0`
    /// itself: on this window some cells' ground differs from `S0` (the stamps the zones replace), and none does farther
    /// than the zone mask's blur from every drawn zone (three times [`cartalith_terrain::belt::SMOOTH_KM`]). MUTATION:
    /// `envelope = Some((raw0, height(Some(&under)), env_m, belt.lines.clone()));` as `envelope = Some((raw0,
    /// height(Some(&oro)), env_m, belt.lines.clone()));` in [`tectonic_substrate`] (CB-2's survivor `ground_unused`).
    #[test]
    fn belt_causal_ground_loses_the_stamps_under_its_zones() {
        use cartalith_terrain::belt::zone;
        let p = cb3_window();
        let b = belt_envelope(&p).expect("a 3 200 km window draws its belts (Ruling KF)");
        let z = belt_zone_map(&p).expect("the zones the belt drew");
        let (gw, gh) = (p.gw, p.gh);
        let reach = (3.0 * cartalith_terrain::belt::SMOOTH_KM / (p.map_width_km / gw as f64)).ceil() as i64 + 1;
        let near_zone = |i: usize| {
            let (x, y) = ((i % gw) as i64, (i / gw) as i64);
            (-reach..=reach).any(|dy| {
                (-reach..=reach).any(|dx| {
                    let (xx, yy) = (x + dx, y + dy);
                    (0..gw as i64).contains(&xx) && (0..gh as i64).contains(&yy) && z[yy as usize * gw + xx as usize] != zone::NONE
                })
            })
        };
        let lost: Vec<usize> = (0..b.raw0.len()).filter(|&i| b.under[i] != b.raw0[i]).collect();
        println!("CB-3: the ground lost a stamp on {} cells", lost.len());
        assert!(!lost.is_empty(), "the ground under the zones has lost the stamps they replace");
        assert!(lost.iter().all(|&i| near_zone(i)), "only near a drawn zone");
    }

    /// Protects: CB-3's planet unit anchor (owner Rulings KK item 2 and KM O3; `MOUNTAIN_BELT_REALISM_STUDY.md` section
    /// 11.2, row 1: "The world's unit anchor `peak_m` is taken at the planet's width, so one seed has one anchor"). With
    /// the switch on, an 800 km window, a 3 200 km window and the world map of one seed get one [`derived_peak_m`], the
    /// peak law at the planet's collision energy and the planet's 40 075 km; with it off each reads its own energy at its
    /// own width as before, and the 800 km window's anchor is lower than the planet's (the Earth fit's width factor at
    /// 800 km is 0.60). MUTATIONS: `cartalith_terrain::planet_window::PLANET_KM)` as `p.map_width_km)` in
    /// [`derived_peak_m`]; `(planet_collision_energy_cm_yr(p),` as `(collision_energy_cm_yr(p),` there; `p.tect.belt_causal
    /// && p.world_structure.enabled` as `p.world_structure.enabled` in [`causal_anchor`].
    #[test]
    fn belt_causal_takes_the_planets_unit_anchor() {
        let map = |km: f64, causal: bool| {
            let (gw, gh, world) = if km >= cartalith_terrain::planet_window::PLANET_KM { (256, 128, true) } else { (160, 102, false) };
            let mut p = WorldParams::defaults(gw, gh, 4242);
            (p.map_width_km, p.world, p.peak_earth) = (km, world, true);
            p.world_structure.enabled = true;
            apply_world_structure_derivation(&mut p);
            (p.tect.planet_window, p.tect.belt_zones, p.tect.belt_causal) = (true, true, causal);
            p
        };
        let planet = cartalith_terrain::planet_window::PLANET_KM;
        let on: Vec<f64> = [800.0, 3200.0, planet].iter().map(|&km| derived_peak_m(&map(km, true))).collect();
        let off: Vec<f64> = [800.0, 3200.0].iter().map(|&km| derived_peak_m(&map(km, false))).collect();
        println!("CB-3: anchor on {on:?}, off {off:?}");
        assert!(on.iter().all(|&a| a == on[0]), "one seed, one anchor: {on:?}");
        assert_eq!(on[0], peak_from_energy_earth(planet_collision_energy_cm_yr(&map(800.0, true)), planet));
        for (k, &km) in [800.0, 3200.0].iter().enumerate() {
            let p = map(km, false);
            assert_eq!(off[k], peak_from_energy_earth(collision_energy_cm_yr(&p), km), "off: the map's own law at {km} km");
        }
        assert!(off[0] < on[0], "an 800 km window's own anchor is lower than the planet's: {off:?} against {on:?}");
    }

    /// Protects: CB-3b (owner Ruling KP (b), "scale on the old field"; `MOUNTAIN_BELT_REALISM_STUDY.md` section 11.5's
    /// bar B13b): the ground under a causal belt is read at the stamped field's scale, the scale at which the belt-free
    /// world (BR-2's zones off, the old collision and ocean-continent stamps drawn) reads its land. On a 3 200 km window
    /// (320 x 205 cells, seed 4242, no levelling, so the ground is `belt::ground_field`'s own), over the land where no
    /// zone is drawn and the envelope is under 1 m, the median height above the coast as a share of the land range,
    /// `(v - sea) / (1 - sea)`, is within 15 % (B13b's band) of the belt-free world's tectonic substrate on the same
    /// cells: +6.4 % as built; read at `S0`'s own range (CB-3's scale) the same ground stood far above it (the mutants'
    /// figures are in `causal-belts-cb3b-2026-12-15/README.md` section 8). The belt-free world never reaches the causal
    /// branch, so the reference is independent of the code under test. MUTATIONS: `ground_field(&raw0, &under, share,
    /// top)` as `ground_field(&raw0, &under, share, f32::NEG_INFINITY)` in [`tectonic_substrate`] (the stamped top never
    /// passed); `smooth_orogeny(&build_orogeny_field(&graph.polylines,` as `smooth_orogeny(&build_orogeny_field(&[],`
    /// there (the stamped field read without its stamps); and `belt::ground_field`'s own (its terrain test's).
    #[test]
    fn belt_causal_reads_the_ground_at_the_stamped_scale() {
        use cartalith_terrain::belt::zone;
        let mk = |zones: bool| {
            let mut p = WorldParams::defaults(320, 205, 4242);
            p.map_width_km = 3200.0;
            p.world_structure.enabled = true;
            apply_world_structure_derivation(&mut p);
            (p.tect.planet_window, p.tect.belt_zones, p.tect.belt_causal, p.hypsometry_earth) = (true, zones, zones, false);
            p
        };
        let (c, w) = (mk(true), mk(false));
        let b = belt_envelope(&c).expect("a 3 200 km window draws its belts (Ruling KF)");
        let z = belt_zone_map(&c).expect("the zones the belt drew");
        // The belt-free world's substrate field (`normalize_field` of the stamped height), and its coast, the archetype's
        // sea share as an order statistic, as `belt::ground_field` takes `S0`'s.
        let (plates, vel, _) = world_structure_derived(&w);
        let cf = generate_continentality_field(w.gw, w.gh, w.world, w.tect.seed, w.world_structure.continentality, w.world_structure.fragmentation);
        let ws = WorldStructure { ocean_depth: w.world_structure.ocean_depth, continental_field: cf.as_slice() };
        let s = tectonic_substrate(&w, plates, vel, Some(ws), w.map_width_km, None, &mut Vec::new());
        let k = ((1.0 - w.world_structure.continentality) * s.field.len() as f64) as usize;
        let mut order = s.field.clone();
        let coast = f64::from(*order.select_nth_unstable_by(k, f32::total_cmp).1);
        let plains: Vec<usize> = (0..s.field.len())
            .filter(|&i| b.env_m[i].abs() < 1.0 && z[i] == zone::NONE && f64::from(b.ground[i]) > b.sea && f64::from(s.field[i]) > coast)
            .collect();
        let ground = median_of(plains.iter().map(|&i| (f64::from(b.ground[i]) - b.sea) / (1.0 - b.sea)).collect());
        let stamped = median_of(plains.iter().map(|&i| (f64::from(s.field[i]) - coast) / (1.0 - coast)).collect());
        let rel = ground / stamped - 1.0;
        println!("CB-3b: plains at {ground:.4} of the land range against the stamped world's {stamped:.4} ({:+.1} %) over {} cells", rel * 100.0, plains.len());
        assert!(plains.len() >= 5000, "the window holds plains: {} cells", plains.len());
        assert!(rel.abs() < 0.15, "the plains keep the stamped world's scale: {:+.1} %", rel * 100.0);
    }

    /// Protects: CB-3's planet unit anchor leaves Ruling KF's gate where it was (CB-4 replaces the gate): under the
    /// switch the gate reads BR-2's sections at the map's own anchor ([`map_peak_m`]), so an 800 km window whose gate
    /// opens with the switch off opens with it on and draws a causal belt, though its anchor rises from 4 320 m to
    /// 8 039 m (160 x 102 cells, seed 123456, the Earth fit, measured 2026-12-14). Read at the planet's anchor the gate
    /// shut it (the same day, here and at 2 048 cells, where BR-2's width read 240 -> 408 km, 0.51 of the window; seed
    /// 810621 the same). MUTATION: `if p.peak_auto && causal_anchor(p) { map_peak_m(p) } else { p.peak_m }` as
    /// `p.peak_m` in [`gate_peak_m`].
    #[test]
    fn belt_causal_anchor_leaves_ruling_kf_gate_alone() {
        let window = |causal: bool| {
            let mut p = WorldParams::defaults(160, 102, 123_456);
            p.map_width_km = 800.0;
            p.world_structure.enabled = true;
            apply_world_structure_derivation(&mut p);
            (p.tect.planet_window, p.tect.belt_zones, p.tect.belt_causal, p.peak_earth, p.peak_auto) = (true, true, causal, true, true);
            resolve_peak(&mut p);
            p
        };
        let (off, on) = (window(false), window(true));
        println!("CB-3: 800 km anchor {:.0} m off, {:.0} m on", off.peak_m, on.peak_m);
        assert!(on.peak_m > off.peak_m + 3000.0, "the planet's anchor is the higher here: {} against {}", on.peak_m, off.peak_m);
        assert!(belt_zone_map(&off).is_some(), "the gate opens with the switch off");
        assert!(belt_envelope(&on).is_some_and(|e| !e.front), "and with it on, where the full tier is drawn (not the front tier CB-4 gives a shut gate)");
    }

    /// Protects: LB-4 (owner Ruling KE LD5) reaches generation. On a 3 200 km window with BR-2's belts drawn and the
    /// geology model on, the rock column reads the belt's zones ([`belt_zone_map`], the zones generation drew): no
    /// continental cell of the fold belt has a gneiss or schist top (GF-1's band in cells put both across it), and at
    /// least 80 % of them carry the cover's limestone or sandstone (LB-B5's share; the rest may be a volcanic cap).
    /// And a Classic world with the geology model on never reads the switch, its rock included (identity by control
    /// flow: no planet frame, no belt). MUTATIONS: passing `belt: None` to `build_geology` in
    /// [`generate_terrain_inner`] puts GF-1's band back and this goes red.
    #[test]
    fn a_drawn_belt_reaches_the_rock_column() {
        use cartalith_terrain::geology::Rock;
        let mut p = WorldParams::defaults(160, 102, 12_345);
        p.world_structure.enabled = true;
        apply_world_structure_derivation(&mut p);
        p.map_width_km = 3200.0;
        p.tect.planet_window = true;
        p.tect.belt_zones = true;
        p.geology_model = true;
        let ws = generate_terrain(&p);
        let zone = belt_zone_map(&p).expect("a 3 200 km window draws its belts (Ruling KF)");
        let col = ws.geology.column().expect("the geology model is on");
        let fold: Vec<usize> = (0..zone.len()).filter(|&i| zone[i] == cartalith_terrain::belt::zone::FOLD_BELT && ws.crust_field[i] >= 0.0).collect();
        assert!(fold.len() >= 20, "the window holds a fold belt: {} cells", fold.len());
        let met = fold.iter().filter(|&&i| matches!(col.top(i), Some(Rock::Gneiss | Rock::Schist))).count();
        let cover = fold.iter().filter(|&&i| matches!(col.top(i), Some(Rock::Limestone | Rock::Sandstone))).count();
        assert_eq!(met, 0, "gneiss or schist in the fold belt ({} cells)", fold.len());
        assert!(cover * 10 >= fold.len() * 8, "the fold belt is cover: {cover} of {}", fold.len());

        let mut classic = WorldParams::defaults(160, 102, 12_345);
        classic.map_width_km = 3200.0;
        classic.geology_model = true;
        let mut on = classic.clone();
        on.tect.belt_zones = true;
        let (a, b) = (generate_terrain(&classic), generate_terrain(&on));
        let rock = |ws: &WorldState| ws.geology.column().map(|c| c.rock_top.clone());
        assert!(rock(&a).is_some() && a.field == b.field && rock(&a) == rock(&b), "a Classic world never reads the switch");
    }

    /// Protects: both streak-spike ablations (`StreakSpikeParams`) and the
    /// shipped rain up-sample switch (`ClimateInputParams::rain_bspline`,
    /// Ruling CM) reach generation -- each one, alone, moves the world it
    /// claims to move on a small app-like world (integrated drainage on, as in
    /// the app) -- and the parity defaults leave all three off (literals). A
    /// switch whose wiring was lost would read as "no effect" in the spike's
    /// measurements; this makes that a failure.
    #[test]
    fn every_streak_switch_reaches_generation() {
        let mut base = WorldParams::defaults(192, 124, 314_159);
        base.integrate_drainage = true;
        assert_eq!(base.streak, StreakSpikeParams { skip_light_pass: false, skip_channel_carve: false });
        assert!(!base.climate.rain_bspline, "the parity baseline is the reference's bilinear");
        let head = generate_terrain(&base);
        let arms: [(&str, fn(&mut WorldParams)); 3] = [
            ("skip_light_pass", |p| p.streak.skip_light_pass = true),
            ("skip_channel_carve", |p| p.streak.skip_channel_carve = true),
            ("rain_bspline", |p| p.climate.rain_bspline = true),
        ];
        for (name, on) in arms {
            let mut p = base.clone();
            on(&mut p);
            let ws = generate_terrain(&p);
            let moved = ws.field != head.field
                || ws.rainfall != head.rainfall
                || ws.channels.as_ref().map(|c| &c.recv) != head.channels.as_ref().map(|c| &c.recv);
            assert!(moved, "{name} on moved nothing");
        }
    }

    /// Protects: owner Ruling CO item 2's switch reaches generation -- off in
    /// `WorldParams::defaults` (a literal); on, under the morphometry, it
    /// moves the field and redraws no volcano (positions, kinds, radii and ages equal); and it is
    /// inert without the morphometry, the gate its doc states.
    /// MUTATION: pass `gully_by_kind: false` into `EdificeModel::Morphometric`
    /// and the field no longer moves.
    #[test]
    fn gully_by_kind_reaches_generation_only_on_edifices() {
        assert!(!WorldParams::defaults(0, 0, 0).volc.gully_by_kind, "the parity baseline must not carry the law");
        let mut base = WorldParams::defaults(256, 164, 71_077_345);
        base.geology_model = true;
        base.volc.edifice_model = true;
        base.volc.morphometry = true;
        base.volc.count = 30;
        base.map_width_km = 200.0;
        let off = generate_terrain(&base);
        let mut p = base.clone();
        p.volc.gully_by_kind = true;
        let on = generate_terrain(&p);
        let (a, b) = (off.volcanoes.as_ref().expect("a table"), on.volcanoes.as_ref().expect("a table"));
        assert_eq!(a.len(), b.len());
        for (x, y) in a.iter().zip(b.iter()) {
            assert_eq!((x.cx, x.cy, x.kind, x.r, x.age), (y.cx, y.cy, y.kind, y.r, y.age), "the law moved a draw");
        }
        assert_eq!(off.volcanic_field, on.volcanic_field, "the volcanic-field mark is placement only");
        let moved = off.field.iter().zip(on.field.iter()).filter(|(x, y)| x != y).count();
        assert!(moved > 0, "the law moved nothing");
        let mut q = base.clone();
        q.volc.morphometry = false;
        let q_off = generate_terrain(&q);
        q.volc.gully_by_kind = true;
        assert_eq!(q_off.field, generate_terrain(&q).field, "without the morphometry the switch is inert");
    }

    #[test]
    fn cinder_grid_law_reaches_generation_and_reads_the_final_sea() {
        // Protects: owner Ruling CX item 4's switch -- off in
        // `WorldParams::defaults` (a literal), live when on (the scoria cones
        // change radius and nothing else is redrawn: positions, kinds and
        // ages equal), and, on a World Structure world, sized with the metres
        // per unit of the sea the final field ends with rather than the
        // configured one (implied from each sized cone's radius, it matches
        // `WorldState::sea_level` within 0.05; the configured 0.42 is 0.36
        // off on this fixture).
        assert!(!WorldParams::defaults(0, 0, 0).volc.cinder_grid_law, "the parity baseline must not carry the law");
        let mut base = WorldParams::defaults(256, 164, 24_601);
        base.geology_model = true;
        base.volc.edifice_model = true;
        base.volc.morphometry = true;
        base.volc.count = 30;
        base.map_width_km = 200.0;
        base.world_structure = WorldStructureParams { enabled: true, continentality: 0.15, fragmentation: 0.9, tectonic_energy: 0.8, ocean_depth: 0.3, hotspot_density: 0.5 };
        let off = generate_terrain(&base);
        let mut p = base.clone();
        p.volc.cinder_grid_law = true;
        let on = generate_terrain(&p);
        let (a, b) = (off.volcanoes.as_ref().expect("a table"), on.volcanoes.as_ref().expect("a table"));
        assert_eq!(a.len(), b.len());
        assert!((on.sea_level - base.sea_level).abs() > 0.2, "premise: the archetype re-anchors the sea ({})", on.sea_level);
        let cell_km = base.map_width_km / base.gw as f64;
        let (mut sized, mut changed) = (0, 0);
        for (x, y) in a.iter().zip(b.iter()) {
            assert_eq!((x.cx, x.cy, x.kind, x.age), (y.cx, y.cy, y.kind, y.age), "the law moved a draw");
            if y.kind != Some(cartalith_terrain::EdificeKind::Cinder) {
                continue;
            }
            changed += usize::from(x.r != y.r);
            // Above the 2.5-cell floor and inside the stamp's own clamps,
            // `r = 0.45 h/(1 - age/2) m / (2 * 0.179) / cell_km` with
            // `m = peak / (1 - sea)`: solve for the sea the stamp used.
            if y.r > 2.6 && y.r < 0.9 * (base.gw.min(base.gh) as f64) / 4.0 {
                let m = y.r * cell_km * 1000.0 * 2.0 * 0.179 / (0.45 * y.h / (1.0 - y.age * 0.5));
                let sea_used = 1.0 - base.peak_m / m;
                // The estimate reads the pre-volcano field, so it trails the
                // final sea a little (measured on this fixture: 0.754 against
                // 0.784); the configured 0.42 would be 0.36 off.
                assert!((sea_used - on.sea_level).abs() < 0.05, "a cone sized with sea {sea_used}, the final field's is {}", on.sea_level);
                sized += 1;
            }
        }
        assert!(changed > 0, "the law changed no cone");
        assert!(sized >= 2, "only {sized} cones above the floor; the test reaches too little");
    }

    /// Protects: the "Volcano leftovers" switches reaching generation: off in
    /// `WorldParams::defaults` (literals); on a 256 x 164, 800 km world with
    /// a forced supervolcano and maars, the scalloped rim moves the height
    /// field and the water rule moves a maar (field or table); with neither
    /// kind on, both are byte-inert.
    /// MUTATIONS: pass `false` for `p.volc.super_scalloped_rim` into
    /// `stamp_supervolcano` and the rim arm stops moving; pass `false` for
    /// `maar_water` into `LateKinds` and the water arm stops moving.
    #[test]
    fn volcano_leftovers_switches_reach_generation() {
        let d = WorldParams::defaults(0, 0, 0);
        assert!(!d.volc.super_scalloped_rim && !d.volc.maar_water_sites, "the parity baseline keeps the ellipse and the eight bearings");
        let mut b = WorldParams::defaults(256, 164, 24_601);
        b.geology_model = true;
        b.volc.edifice_model = true;
        b.volc.morphometry = true;
        b.volc.count = 40;
        b.map_width_km = 800.0;
        b.volc.kind_supervolcano = true;
        b.volc.kinds_force_rare = true;
        b.volc.kind_maar = true;
        let run = |rim: bool, water: bool| {
            let mut p = b.clone();
            p.volc.super_scalloped_rim = rim;
            p.volc.maar_water_sites = water;
            generate_terrain(&p)
        };
        let base = run(false, false);
        let rows = base.volcanoes.as_ref().expect("a table");
        assert!(rows.iter().any(|e| e.kind == Some(cartalith_terrain::EdificeKind::Supervolcano)), "premise: a (forced) supervolcano");
        assert_ne!(run(true, false).field, base.field, "the scalloped rim moved no height");
        let water = run(false, true);
        assert!(water.field != base.field || water.volcanoes != base.volcanoes, "the water rule moved no maar");
        // Without their kinds both switches are inert.
        let mut nk = b.clone();
        nk.volc.kind_supervolcano = false;
        nk.volc.kind_maar = false;
        let mut nk_on = nk.clone();
        nk_on.volc.super_scalloped_rim = true;
        nk_on.volc.maar_water_sites = true;
        assert_eq!(generate_terrain(&nk).field, generate_terrain(&nk_on).field, "inert without the supervolcano and the maar");
    }

    /// Protects: owner Ruling IU item 4's cull reaching generation. Off in
    /// `WorldParams::defaults` (a literal). On a grid whose 2.5-cell floor is
    /// over 5 km on the ground (1 000 km across 256 cells: 9.8 km) it moves
    /// the height field and leaves the volcano table exactly equal (the
    /// row is the pin, mark and colour) while every scoria cone loses its
    /// `volcanic_field` claim; on a grid under the line (400 km: 3.9 km) and
    /// without `cinder_grid_law` (no floor to exceed) it is byte-inert.
    /// MUTATIONS: drop `cinder_floor_cull &&` from `place_sized_volcano` and
    /// the 400 km arm moves; change `CINDER_CULL_FLOOR_KM` to 12.0 and the
    /// 1 000 km arm stops moving.
    #[test]
    fn cinder_floor_cull_reaches_generation_only_where_the_floor_binds() {
        assert!(!WorldParams::defaults(0, 0, 0).volc.cinder_floor_cull, "the parity baseline must not cull");
        let mk = |width_km: f64| {
            let mut b = WorldParams::defaults(256, 164, 24_601);
            b.geology_model = true;
            b.volc.edifice_model = true;
            b.volc.morphometry = true;
            b.volc.cinder_grid_law = true;
            b.volc.count = 40;
            b.map_width_km = width_km;
            b
        };
        let run = |b: &WorldParams, cull: bool| {
            let mut p = b.clone();
            p.volc.cinder_floor_cull = cull;
            generate_terrain(&p)
        };
        let wide = mk(1000.0);
        let (off, on) = (run(&wide, false), run(&wide, true));
        assert_eq!(off.volcanoes, on.volcanoes, "the cull must keep every table row");
        let rows = off.volcanoes.as_ref().expect("a table");
        assert!(rows.iter().any(|e| e.kind == Some(cartalith_terrain::EdificeKind::Cinder)), "premise: the fixture has scoria cones");
        assert_ne!(off.field, on.field, "the cull moved no height");
        assert_ne!(off.volcanic_field, on.volcanic_field, "a culled cone must not claim volcanic_field");
        // A culled world still raises its stratocones and shields.
        assert!(on.volcanic_field.iter().any(|&v| v > 0.0), "strato and shield must still be stamped");
        let narrow = mk(400.0);
        let (n_off, n_on) = (run(&narrow, false), run(&narrow, true));
        assert_eq!(n_off.field, n_on.field, "under 5 km the cull must be byte-inert");
        assert_eq!(n_off.volcanic_field, n_on.volcanic_field);
        let mut no_law = mk(1000.0);
        no_law.volc.cinder_grid_law = false;
        assert_eq!(run(&no_law, false).field, run(&no_law, true).field, "without the grid law there is no floor to cull");
    }

    /// Protects: Ruling CO's `VolcanismParams::fill_edifice_pits` reaching
    /// generation and doing only what it says: on a small morphological-edifice
    /// world it moves the height field, only upward, only on edifice ground
    /// (`volcanic_field > 0`), and leaves every other output (placement,
    /// flow, channels, climate) bit-identical, because it runs after them. With
    /// `edifice_model` off it is inert (the gate the doc states). And it is off
    /// in `WorldParams::defaults`, a literal.
    #[test]
    fn fill_edifice_pits_raises_only_edifice_ground() {
        let mut base = WorldParams::defaults(256, 164, 71_077_345);
        assert!(!base.volc.fill_edifice_pits, "the parity baseline must not fill");
        base.volc.edifice_model = true;
        base.volc.count = 12;
        base.integrate_drainage = true;
        let off = generate_terrain(&base);
        let mut p = base.clone();
        p.volc.fill_edifice_pits = true;
        let on = generate_terrain(&p);
        assert!(off.volcanic_field.iter().any(|&v| v > 0.0), "no volcano was placed; the test reaches nothing");
        let mut moved = 0usize;
        for i in 0..on.field.len() {
            if on.field[i].to_bits() != off.field[i].to_bits() {
                moved += 1;
                assert!(on.field[i] > off.field[i], "cell {i} was lowered");
                assert!(off.volcanic_field[i] > 0.0, "cell {i} off every edifice moved");
            }
        }
        assert!(moved > 0, "the fill moved nothing");
        assert_eq!(on.volcanic_field, off.volcanic_field, "placement moved");
        assert_eq!(on.flow_discharge, off.flow_discharge, "flow is computed before the fill");
        assert_eq!(on.rainfall, off.rainfall, "climate is computed before the fill");
        let ch = |w: &WorldState| w.channels.as_ref().map(|c| (c.recv.clone(), c.chan.clone()));
        assert_eq!(ch(&on), ch(&off), "channels are computed before the fill");
        let mut cone = base.clone();
        cone.volc.edifice_model = false;
        let a = generate_terrain(&cone);
        cone.volc.fill_edifice_pits = true;
        let b = generate_terrain(&cone);
        assert_eq!(a.field, b.field, "without the morphological edifice the fill must be inert");
    }

    /// Protects: Ruling DB item 1's record -- with the volcano table on, every
    /// rift edifice records its rift's trend as an axis in `0..PI` and every
    /// other edifice records none; and the record is deterministic: two runs
    /// agree bit for bit on the field and on every trend. (That it moves no
    /// generated value holds by control flow: it is written after the stamps
    /// and no later stage reads it.)
    #[test]
    fn rift_edifices_record_their_trend_and_nothing_else_does() {
        let mut p = WorldParams::defaults(512, 328, 71_077_345);
        p.geology_model = true;
        let a = generate_terrain(&p);
        let t = a.volcanoes.as_ref().expect("a volcano table");
        let rifts = t.iter().filter(|e| e.setting == cartalith_terrain::VolcanicSetting::Rift).count();
        assert!(rifts > 0, "premise: this world has rift edifices");
        for e in t.iter() {
            match (e.setting, e.rift_bearing) {
                (cartalith_terrain::VolcanicSetting::Rift, Some(b)) => assert!((0.0..std::f64::consts::PI).contains(&b), "{b}"),
                (cartalith_terrain::VolcanicSetting::Rift, None) => {}
                (s, Some(b)) => panic!("a {s:?} edifice recorded a trend {b}"),
                _ => {}
            }
        }
        assert!(t.iter().any(|e| e.rift_bearing.is_some()), "no rift edifice found its boundary");
        let b = generate_terrain(&p);
        assert_eq!(a.field, b.field);
        assert_eq!(t.iter().map(|e| e.rift_bearing.map(f64::to_bits)).collect::<Vec<_>>(), b.volcanoes.as_ref().unwrap().iter().map(|e| e.rift_bearing.map(f64::to_bits)).collect::<Vec<_>>());
    }

    /// Protects: Ruling DB item 3's `TectonicParams::high_ceiling` -- off in
    /// `WorldParams::defaults` (a literal); inert without `orogen_relief`
    /// (bit-identical field); on, the field rises above 1 where it did, under
    /// the sea-relative top, the World Structure sea level is **identical**
    /// to the old top's (the solve reads the old-top field: replacing it by
    /// the live field moves the level on this archipelago), and heights at
    /// or below the knee before the erosion stages agree closely enough that
    /// the land fraction moves by under 0.2 points. 24601 as the archipelago
    /// archetype at 512 x 328. Also Ruling IE's cone cap under `peak_earth`: the same sea level, the top under
    /// 1.3x the land range.
    #[test]
    fn the_higher_ceiling_keeps_the_sea_level_and_lifts_only_summits() {
        let mut base = WorldParams::defaults(512, 328, 24_601);
        assert!(!base.tect.high_ceiling, "the parity baseline keeps the top at 1");
        base.world_structure = WorldStructureParams {
            enabled: true,
            continentality: 0.15,
            fragmentation: 0.90,
            tectonic_energy: 0.80,
            ocean_depth: 0.30,
            hotspot_density: 0.50,
        };
        let mut inert = base.clone();
        inert.tect.high_ceiling = true;
        assert_eq!(generate_terrain(&inert).field, generate_terrain(&base).field, "inert without orogen_relief");
        let mut old = base.clone();
        old.tect.orogen_relief = true;
        let mut new = old.clone();
        new.tect.high_ceiling = true;
        let (a, b) = (generate_terrain(&old), generate_terrain(&new));
        assert_eq!(a.sea_level.to_bits(), b.sea_level.to_bits(), "the sea level must not move");
        let top = cartalith_terrain::orogen::high_ceiling_top(b.sea_level) as f32;
        let amax = a.field.iter().copied().fold(0.0f32, f32::max);
        let bmax = b.field.iter().copied().fold(0.0f32, f32::max);
        assert!(amax <= 1.0 && bmax > 1.0 && bmax <= top, "max {amax} -> {bmax}, top {top}");
        let n = a.field.len();
        let frac = |w: &WorldState| w.field.iter().filter(|&&h| h as f64 > w.sea_level).count() as f64 / n as f64;
        assert!((frac(&a) - frac(&b)).abs() < 0.002, "land {} -> {}", frac(&a), frac(&b));
        // Ruling IE's cone cap (`peak_earth`): same sea level, the summit under `1 + 0.3 (1 - sea)` (the literal
        // headroom, not the constant), and lower than the uncapped world's where that one stood above it.
        let mut cap = new.clone();
        cap.peak_earth = true;
        let c = generate_terrain(&cap);
        assert_eq!(c.sea_level.to_bits(), b.sea_level.to_bits(), "the cap must not move the sea level");
        let cmax = c.field.iter().copied().fold(0.0f32, f32::max);
        let cap_top = (1.0 + 0.3 * (1.0 - c.sea_level)) as f32;
        assert!(cmax <= cap_top && bmax > cap_top && cmax < bmax, "max {bmax} -> {cmax}, cap {cap_top}");
    }

    /// Protects: Ruling CU item 1's `TectonicParams::orogen_relief` -- off in
    /// `WorldParams::defaults` (a literal), live when on (the field moves and
    /// the land's high ground gets steeper), and bounded: on a classic world,
    /// whose sea level is fixed, the land mask agrees with the switch-off world
    /// on at least 99 % of cells (the term itself never crosses the split; the
    /// stages after it respond to the new relief) and the land fraction moves
    /// by under one percentage point; and the late breach leaves no dead-flat
    /// patch on the high ground (the 2026-10-19 follow-up's defect (a)).
    /// 71077345 at 512 x 328 has a plate-boundary belt in its east
    /// (`MOUNTAIN_RELIEF_INVESTIGATION_2026-10-17.md`).
    #[test]
    fn orogen_relief_is_off_on_the_parity_path_and_bounded_when_on() {
        let base = WorldParams::defaults(512, 328, 71_077_345);
        assert!(!base.tect.orogen_relief, "the parity baseline must not add orogen relief");
        let off = generate_terrain(&base);
        let mut p = base.clone();
        p.tect.orogen_relief = true;
        let on = generate_terrain(&p);
        assert_eq!(on.sea_level, off.sea_level, "a classic world keeps its sea level");
        let sea = off.sea_level;
        let n = on.field.len();
        let land = |w: &WorldState, i: usize| w.field[i] as f64 >= sea;
        let moved = (0..n).filter(|&i| on.field[i].to_bits() != off.field[i].to_bits()).count();
        assert!(moved > n / 50, "the switch moved only {moved} of {n} cells");
        let agree = (0..n).filter(|&i| land(&on, i) == land(&off, i)).count();
        assert!(agree as f64 >= 0.99 * n as f64, "land mask agreement {agree} of {n}");
        let frac = |w: &WorldState| (0..n).filter(|&i| land(w, i)).count() as f64 / n as f64;
        assert!((frac(&on) - frac(&off)).abs() < 0.01, "land {} -> {}", frac(&off), frac(&on));
        // Steeper high ground: the mean absolute east-west step over the
        // highest tenth of land (picked on the switch-off world, an input).
        let mut hs: Vec<f32> = (0..n).filter(|&i| land(&off, i)).map(|i| off.field[i]).collect();
        hs.sort_by(|a, b| a.total_cmp(b));
        let p90 = hs[hs.len() * 9 / 10];
        let step = |w: &WorldState| {
            let (mut s, mut k) = (0f64, 0usize);
            for i in 0..n - 1 {
                if off.field[i] >= p90 && (i + 1) % 512 != 0 {
                    s += (w.field[i + 1] - w.field[i]).abs() as f64;
                    k += 1;
                }
            }
            s / k.max(1) as f64
        };
        assert!(step(&on) > 1.5 * step(&off), "high-ground step {} -> {}", step(&off), step(&on));
        // The late belt breach: the rough belt must not leave more closed
        // single-cell hollows (land below all four orthogonal neighbours) on
        // the map than the smooth world had.
        let pits = |w: &WorldState| {
            (0..n)
                .filter(|&i| {
                    let (x, y) = (i % 512, i / 512);
                    x > 0 && y > 0 && x < 511 && y < 327 && land(w, i) && [i - 1, i + 1, i - 512, i + 512].iter().all(|&j| w.field[j] > w.field[i])
                })
                .count()
        };
        assert!(pits(&on) <= pits(&off), "closed hollows {} -> {}", pits(&off), pits(&on));
        // The dissection: valley cells (a strict profile minimum along at
        // least two of the four axes) on that same high ground.
        let valleys = |w: &WorldState| {
            (0..n)
                .filter(|&i| {
                    let (x, y) = (i % 512, i / 512);
                    x > 0 && y > 0 && x < 511 && y < 327 && off.field[i] >= p90 && {
                        let f = &w.field;
                        [(1usize, 1usize), (512, 512), (513, 513), (511, 511)].iter().filter(|&&(a, b)| f[i] < f[i - a] && f[i] < f[i + b]).count() >= 2
                    }
                })
                .count()
        };
        println!("valleys on the off-world's top decile: {} -> {}", valleys(&off), valleys(&on));
        // Measured 2026-10-19 with the first build's ridged term: 70 -> 1 208,
        // and 70 -> 934 with the dissection pass removed, so the 15x floor was
        // what failed if `orogen_dissect` stopped running. RE-BASELINED
        // (2026-10-19 follow-up, gully term and breach): 70 -> 1 320; the floor stands.
        assert!(valleys(&on) > 15 * valleys(&off), "valleys {} -> {}", valleys(&off), valleys(&on));
        // The late breach (`orogen::breach_belt_pits`): no dead-flat patch
        // left in the belt. A flat cell is land whose four neighbours are all
        // within 1e-6 of it (the Priority-Flood+ε fill it replaced left its
        // filled hollows one `f32` step apart); counted on the off-world's top
        // tenth (an input) and under `SOFT_CEILING_KNEE`, so the summits the
        // reference clip flattens at 1 (the off-world's own flats) are not
        // counted.
        let flats = |w: &WorldState| {
            (0..n)
                .filter(|&i| {
                    let (x, y) = (i % 512, i / 512);
                    x > 0
                        && y > 0
                        && x < 511
                        && y < 327
                        && off.field[i] >= p90
                        && land(w, i)
                        && (w.field[i] as f64) < cartalith_terrain::orogen::SOFT_CEILING_KNEE
                        && [i - 1, i + 1, i - 512, i + 512].iter().all(|&j| (w.field[j] - w.field[i]).abs() < 1e-6)
                })
                .count()
        };
        println!("flat cells on the off-world's top decile: off {} on {}", flats(&off), flats(&on));
        // Measured 2026-10-19: off 0, on 0; the Priority-Flood+ε fill it
        // replaced left 31 (HEAD `491693b4`), so a bound of 5 fails on it.
        assert!(flats(&on) <= 5, "flat cells {} -> {}", flats(&off), flats(&on));
        // H2: with the switch on, fewer cells sit flat at exactly 1 than the
        // reference clip leaves (not none: `soft_ceiling` rounds to 1.0 in
        // `f32` about 0.8 above the knee, which the reference cone stamped on
        // high ground reaches -- measured 1 288 -> 790 here), and the ground
        // above the knee is reached.
        let at_one = |w: &WorldState| w.field.iter().filter(|&&v| v >= 1.0).count();
        let above_knee = on.field.iter().filter(|&&v| v as f64 > cartalith_terrain::orogen::SOFT_CEILING_KNEE).count();
        println!("cells at 1.0: off {} on {}; on above the knee {}", at_one(&off), at_one(&on), above_knee);
        assert!(at_one(&on) < at_one(&off), "cells flat at 1: {} -> {}", at_one(&off), at_one(&on));
        assert!(above_knee > 0, "the fixture never reaches the knee band; the H2 check reaches nothing");
    }

    /// Protects: `ClimateInputParams::rain_bspline` reaches the recompute
    /// path too, not just generation (Ruling CM; `MISTAKES.md`, "derive the
    /// consumer list from the definition"): `refresh_climate`, which a sculpt
    /// or a manual erosion pass re-runs, gives a different rainfall on the
    /// same surface with it on, and with it off reproduces the generated
    /// world's own rainfall bit for bit on a world whose tail ends in
    /// `refresh_climate` (an erosion pass on), so a recompute agrees with the
    /// generation it refreshes in both states.
    #[test]
    fn rain_bspline_reaches_refresh_climate() {
        let mut p = WorldParams::defaults(192, 124, 24_601);
        p.integrate_drainage = true;
        p.passes.glacial = true;
        for on in [false, true] {
            p.climate.rain_bspline = on;
            let ws = generate_terrain(&p);
            let sea = ws.sea_level as f64;
            let (mut t, mut r, mut f) = (Vec::new(), Vec::new(), Vec::new());
            refresh_climate(&p, sea, &ws.field, &climate_params_for(&p, sea), &weather_params_for(&p, sea), &mut t, &mut r, &mut f);
            assert!(r.iter().zip(ws.rainfall.iter()).all(|(a, b)| a.to_bits() == b.to_bits()), "on={on}: the recompute disagrees with generation");
            let mut q = p.clone();
            q.climate.rain_bspline = !on;
            let (mut t2, mut r2, mut f2) = (Vec::new(), Vec::new(), Vec::new());
            refresh_climate(&q, sea, &ws.field, &climate_params_for(&q, sea), &weather_params_for(&q, sea), &mut t2, &mut r2, &mut f2);
            assert!(r2 != r, "on={on}: flipping rain_bspline moved no rain in refresh_climate");
        }
        // And BOTH of its rain stages read the flag, not only the correctors:
        // with currents off (so the chain is the weather, the routed flow and
        // the two boosts), refresh_climate's rain equals that chain run with
        // the B-spline in both stages, and not the chain with the weather
        // stage left bilinear (positive control: the weather stage's choice
        // is visible). Mutation-found: the first half alone let a bilinear
        // weather stage survive.
        p.climate.rain_bspline = true;
        p.climate.currents = false;
        let ws = generate_terrain(&p);
        let sea = ws.sea_level as f64;
        let (cp, wp) = (climate_params_for(&p, sea), weather_params_for(&p, sea));
        let (mut t, mut r, mut f) = (Vec::new(), Vec::new(), Vec::new());
        refresh_climate(&p, sea, &ws.field, &cp, &wp, &mut t, &mut r, &mut f);
        let chain = |weather: CoarseUpsample| {
            let mut rain = simulate_weather_with(p.gw, p.gh, &ws.field, p.climate.w_iters, 0.0, &wp, weather);
            let flow = compute_flow_routed_with(p.gw, p.gh, &ws.field, Some(&rain), true, p.world, sea, p.integrate_drainage, roughness_for(&p).as_ref(), fill_tilt_for(&p));
            apply_climate_moisture_correctors_with(p.gw, p.gh, &ws.field, &flow, &mut rain, sea, p.world, p.climate.lat_n, p.climate.lat_s, p.climate.zonal_k, CoarseUpsample::CubicBSpline);
            rain
        };
        assert!(r == chain(CoarseUpsample::CubicBSpline), "refresh_climate is not the B-spline chain");
        assert!(r != chain(CoarseUpsample::Bilinear), "positive control: the weather stage's up-sample is invisible");
    }

    /// GF-4's coastal fixture: a 10 x 6 coast, one bare single-layer rock
    /// everywhere; the left four columns sea at 0.05 (sea 0.1), the rest
    /// land at 0.15 + 0.02 per column.
    fn gf4_coast(rock: cartalith_terrain::geology::Rock) -> (Geology, Vec<f32>) {
        use cartalith_terrain::geology::{GeologyColumn, NO_LAYER};
        let n = 60;
        let col = GeologyColumn {
            rock_top: vec![rock as u8; n],
            rock_sub: vec![NO_LAYER; n],
            contact: vec![f32::NAN; n],
            regolith: vec![0.0; n],
            volcanic_setting: vec![0; n],
            construction: cartalith_terrain::geology::Construction::Off,
            painted: None,
        };
        let f = (0..n).map(|i| if i % 10 < 4 { 0.05 } else { 0.15 + 0.02 * (i % 10 - 4) as f32 }).collect();
        (Geology::Column(Box::new(col)), f)
    }

    /// Protects: GF-4's wiring of the coastal pass through `RockContext`
    /// (`GEOLOGY_FIRST_SCOPE.md` §4.5, §4.9). On, it is
    /// `coastal_process_rock` at the context's contrast, and every cell the
    /// pass raised (the debris) gains exactly that rise as regolith while
    /// the cut cells, bare to start with, stay at 0; off, it is the legacy
    /// `coastal_process` bit for bit and the column is untouched.
    #[test]
    fn gf4_rock_context_coastal_reads_rock_and_accounts_debris_as_regolith() {
        use cartalith_terrain::geology::Rock;
        let (w, h) = (10usize, 6usize);
        let cp = CoastalParams { wave_str: 10.0, estuary_depth: 0.08, marsh_band: 0.0, passes: 1 };
        let flow = vec![0.0f32; w * h];
        let ctx = |on: bool| RockContext { on, contrast: 0.5, r_expose: 0.001, clock: geo_clock::GeoClock::new(on, 1.0), top: 1.0 };
        let (mut geo, mut f) = gf4_coast(Rock::Tuff);
        let before = f.clone();
        ctx(true).coastal(&mut geo, &mut f, &flow, w, h, 0.1, false, 1.0, &cp);
        let (tuff, _) = gf4_coast(Rock::Tuff);
        let mut expect = before.clone();
        cartalith_erosion::coastal_process_rock(
            &mut expect,
            &flow,
            w,
            h,
            0.1,
            false,
            1.0,
            &cp,
            &cartalith_erosion::PassRock { column: tuff.column().unwrap(), contrast: 0.5, r_expose: 0.001 },
        );
        assert!(f.iter().zip(&expect).all(|(a, b)| a.to_bits() == b.to_bits()), "on: not the rock kernel at the context's contrast");
        let mut legacy = before.clone();
        cartalith_erosion::coastal_process(&mut legacy, &flow, w, h, 0.1, false, 1.0, &cp);
        assert!(f != legacy, "on: the pass must read the rock (tuff moves more than the legacy pass)");
        let col = geo.column().unwrap();
        let mut gained = 0;
        for i in 0..w * h {
            let dz = (f[i] as f64 - before[i] as f64) as f32;
            if dz > 0.0 {
                assert_eq!(col.regolith[i], dz, "cell {i}: the debris it received must become regolith");
                gained += 1;
            } else {
                assert_eq!(col.regolith[i], 0.0, "cell {i}: a cut cell that started bare stays bare");
            }
        }
        assert!(gained >= 6, "the fixture must deposit debris: {gained} cells");

        let (mut geo_off, mut f_off) = gf4_coast(Rock::Tuff);
        ctx(false).coastal(&mut geo_off, &mut f_off, &flow, w, h, 0.1, false, 1.0, &cp);
        assert!(f_off.iter().zip(&legacy).all(|(a, b)| a.to_bits() == b.to_bits()), "off: not the legacy pass");
        assert!(geo_off.column().unwrap().regolith.iter().all(|&r| r == 0.0), "off: the column must not move");
    }

    /// Protects: GF-4's glacial wiring through `RockContext` (Ruling CH;
    /// `GEOLOGY_FIRST_SCOPE.md` §4.4, §4.9). On, it is `glacial_kernel_rock`
    /// at the context's contrast, then the strip (the lowering takes the
    /// fixture's regolith first, exactly), then the rebound with the column
    /// lifted; off, `glacial_kernel` and the rebound with the column untouched.
    /// Replaces `geology_gf2.rs`'s retired replay of the same sequence.
    #[test]
    fn gf4_rock_context_glacial_is_the_rock_kernel_strip_and_rebound() {
        use cartalith_terrain::geology::{GeologyColumn, Rock, NO_LAYER};
        let (w, h) = (8usize, 12usize);
        let n = w * h;
        let mut p = WorldParams::defaults(w, h, 1);
        p.passes.glacial_kg = 5.0;
        p.passes.glacial_snowline = 0.0;
        p.passes.glacial_passes = 1;
        let field0: Vec<f32> = (0..n).map(|i| 0.3 + 0.04 * (i / w) as f32 + 0.003 * (i % w) as f32).collect();
        let temp = vec![-5.0f32; n];
        let col0 = GeologyColumn {
            rock_top: vec![Rock::Shale as u8; n],
            rock_sub: vec![NO_LAYER; n],
            contact: vec![f32::NAN; n],
            // Thin regolith (under R_EXPOSE), so the rock read is shale's.
            regolith: vec![0.0005; n],
            volcanic_setting: vec![0; n],
            construction: cartalith_terrain::geology::Construction::Off,
            painted: None,
        };
        let ctx = |on: bool| RockContext { on, contrast: 0.5, r_expose: 0.001, clock: geo_clock::GeoClock::new(on, 1.0), top: 1.0 };
        let gp = GlacialParams { kg: 5.0, mg: p.passes.glacial_mg, snowline: 0.0, u_factor: p.passes.glacial_u_factor, passes: 1, g: p.planet.g, sea: 0.1, world: false };

        let mut geo = Geology::Column(Box::new(col0.clone()));
        let mut f = field0.clone();
        let mut res = vec![0.5f32; n];
        ctx(true).glacial(&mut geo, &mut res, &mut f, &temp, w, h, 0.1, false, &p);
        let mut e = field0.clone();
        cartalith_erosion::glacial_kernel_rock(&mut e, &temp, w, h, &gp, &cartalith_erosion::PassRock { column: &col0, contrast: 0.5, r_expose: 0.001 });
        let mut ecol = col0.clone();
        cartalith_erosion::account_regolith(&mut ecol, &field0, &e, false);
        let before_rb = e.clone();
        isostatic_rebound(&mut e, &field0, w, h, p.tect.blur_r, false);
        assert!(f.iter().zip(&e).all(|(a, b)| a.to_bits() == b.to_bits()), "on: not kernel + rebound");
        let stripped = (0..n).filter(|&i| ecol.regolith[i] < 0.0005).count();
        assert!(stripped >= 20, "the fixture must strip regolith: {stripped} cells");
        cartalith_erosion::lift_column(&mut ecol, &before_rb, &e);
        let got = geo.column().unwrap();
        assert!(got.regolith.iter().zip(&ecol.regolith).all(|(a, b)| a.to_bits() == b.to_bits()), "on: regolith is not the strip");

        let mut geo_off = Geology::Column(Box::new(col0.clone()));
        let mut f_off = field0.clone();
        ctx(false).glacial(&mut geo_off, &mut res, &mut f_off, &temp, w, h, 0.1, false, &p);
        let mut l = field0.clone();
        cartalith_erosion::glacial_kernel(&mut l, &temp, w, h, &gp);
        isostatic_rebound(&mut l, &field0, w, h, p.tect.blur_r, false);
        assert!(f_off.iter().zip(&l).all(|(a, b)| a.to_bits() == b.to_bits()), "off: not the legacy kernel + rebound");
        assert!(f_off != f, "on must differ from off: the rock factor has to reach the field");
        assert!(geo_off.column().unwrap().regolith.iter().all(|&r| r == 0.0005), "off: the column must not move");
    }

    /// A two-cell shale row with a 0.1 step at 800 km over 2048 cells (sea
    /// 0.42, peak 4000 m): steeper than shale's θc of 30°, so GF-3's stage
    /// sheds it.
    fn gf3_row() -> (Geology, Vec<f32>) {
        use cartalith_terrain::geology::{GeologyColumn, Rock, NO_LAYER};
        let col = GeologyColumn {
            rock_top: vec![Rock::Shale as u8; 2],
            rock_sub: vec![NO_LAYER; 2],
            contact: vec![f32::NAN; 2],
            regolith: vec![0.0, 0.0],
            volcanic_setting: vec![0; 2],
            construction: cartalith_terrain::geology::Construction::Off,
            painted: None,
        };
        (Geology::Column(Box::new(col)), vec![0.6, 0.5])
    }

    /// GF-3's gate (`GEOLOGY_FIRST_SCOPE.md` §4.3, §6.1): with the processes
    /// off the stage does not exist -- `field` and the column are untouched,
    /// bit for bit -- which is what keeps the app's gated-off world and the
    /// parity path identical by control flow.
    #[test]
    fn gf3_threshold_stage_off_touches_nothing() {
        // Protects: with geology_processes off, RockContext::threshold_hillslope
        // must be a true no-op -- field and regolith untouched bit for bit.
        let (mut geo, mut f) = gf3_row();
        let rock = RockContext { on: false, contrast: 0.5, r_expose: 0.001, clock: geo_clock::GeoClock::new(false, 1.0), top: 1.0 };
        // 390.625 m cells: with the stage on, this step would shed (the next
        // test), so "untouched" here is the gate's doing, not the geometry's.
        rock.threshold_hillslope(&mut geo, &mut f, 2, 1, false, 800.0 * 2.0 / 2048.0, 0.42, 4000.0);
        assert_eq!(f, vec![0.6f32, 0.5]);
        assert_eq!(geo.column().unwrap().regolith, vec![0.0f32, 0.0]);
    }

    /// GF-3 on: the stage relaxes a lone step by `THRESHOLD_HILLSLOPE_PASSES`
    /// passes (each removes a quarter of the excess, so 8 leave `0.75^8 ≈
    /// 0.1001` of it, arithmetic), and §4.3's "the moved mass becomes regolith
    /// where it lands": the lower cell's regolith is exactly its height gain,
    /// and the shedding cell, bare rock, stays at `0.0` (a loss strips
    /// regolith first and never drives it negative).
    #[test]
    fn gf3_threshold_stage_on_relaxes_and_records_talus_as_regolith() {
        // Protects: the GF-3 hillslope stage's per-pass relaxation fraction
        // and its "moved mass becomes regolith where it lands" bookkeeping.
        let (mut geo, mut f) = gf3_row();
        let rock = RockContext { on: true, contrast: 0.5, r_expose: 1.0, clock: geo_clock::GeoClock::new(true, 1.0), top: 1.0 };
        rock.threshold_hillslope(&mut geo, &mut f, 2, 1, false, 800.0, 0.42, 4000.0);
        let t = cartalith_erosion::critical_talus(30.0, 800_000.0 / 2.0, 0.42, 4000.0);
        // Two cells over 800 km: 400 km cells, so t is huge and nothing sheds.
        // The stage's `cell_m` is `map_width_km·1000/gw`; this pins that.
        assert!(t > 1.0, "400 km cells: nothing is over-steep ({t})");
        assert_eq!(f, vec![0.6f32, 0.5], "at 400 km cells a 0.1 step is flat");

        // The same row at 2048 cells' width: 390.625 m cells.
        let (mut geo, mut f) = gf3_row();
        rock.threshold_hillslope(&mut geo, &mut f, 2, 1, false, 800.0 * 2.0 / 2048.0, 0.42, 4000.0);
        let t = cartalith_erosion::critical_talus(30.0, 390.625, 0.42, 4000.0);
        let excess = (f[0] - f[1]) as f64 - t;
        let ratio = excess / (0.1 - t);
        assert!((ratio - 0.1001129150390625).abs() < 1e-4, "8 passes leave 0.75^8 of the excess; got {ratio}");
        let reg = &geo.column().unwrap().regolith;
        assert_eq!(reg[0], 0.0, "the shedding cell was bare rock and stays bare");
        assert!((reg[1] as f64 - (f[1] as f64 - 0.5)).abs() < 1e-7, "talus landed as regolith: {} vs gain {}", reg[1], f[1] - 0.5);
        assert!(reg[1] > 0.0);
    }

    /// GF-3 on a world map: the stage passes `world` through as the kernel's
    /// x-wrap, so the drop from the last cell of a row to the first sheds.
    /// A three-cell shale row, 390.625 m cells, the high cell last.
    #[test]
    fn gf3_threshold_stage_wraps_on_world_maps() {
        // Protects: the hillslope stage's x-wrap neighbour lookup on world
        // maps -- a row's last cell must be able to shed onto its first.
        use cartalith_terrain::geology::{GeologyColumn, Rock, NO_LAYER};
        let run = |world: bool| {
            let col = GeologyColumn {
                rock_top: vec![Rock::Shale as u8; 3],
                rock_sub: vec![NO_LAYER; 3],
                contact: vec![f32::NAN; 3],
                regolith: vec![0.0; 3],
                volcanic_setting: vec![0; 3],
                construction: cartalith_terrain::geology::Construction::Off,
                painted: None,
            };
            let mut geo = Geology::Column(Box::new(col));
            let mut f = vec![0.5f32, 0.5, 0.6];
            let rock = RockContext { on: true, contrast: 0.5, r_expose: 1.0, clock: geo_clock::GeoClock::new(true, 1.0), top: 1.0 };
            rock.threshold_hillslope(&mut geo, &mut f, 3, 1, world, 3.0 * 390.625 / 1000.0, 0.42, 4000.0);
            f
        };
        let (open, wrapped) = (run(false), run(true));
        assert!(wrapped[0] > open[0], "the 2 -> 0 wrap neighbour must receive talus: open {open:?} wrapped {wrapped:?}");
    }

    /// GF-7 (§4.12) reaches the hillslope stage: at τ = 4 the stage runs
    /// `round(8·4) = 32` passes, leaving `0.75^32 ≈ 1.004e-4` of a lone
    /// step's excess (arithmetic), against `0.75^8` at τ = 1. And with the
    /// gate off, τ = 4 is today's 8 passes. Protects the clock's wiring into
    /// `RockContext::threshold_hillslope`, not just the count function.
    #[test]
    fn gf7_clock_scales_the_threshold_stage_only_when_on() {
        // Protects: GeoClock's tau wiring into RockContext::threshold_hillslope
        // specifically -- pass count scales with tau when on, and the gate
        // still fully disables the stage regardless of tau.
        let ratio_at = |on: bool, tau: f64| {
            let (mut geo, mut f) = gf3_row();
            let rock = RockContext { on, contrast: 0.5, r_expose: 1.0, clock: geo_clock::GeoClock::new(on, tau), top: 1.0 };
            rock.threshold_hillslope(&mut geo, &mut f, 2, 1, false, 800.0 * 2.0 / 2048.0, 0.42, 4000.0);
            let t = cartalith_erosion::critical_talus(30.0, 390.625, 0.42, 4000.0);
            ((f[0] - f[1]) as f64 - t) / (0.1 - t)
        };
        let r4 = ratio_at(true, 4.0);
        assert!((r4 - 1.004_074_2e-4).abs() < 2e-5, "32 passes leave 0.75^32 of the excess; got {r4}");
        let r1 = ratio_at(true, 1.0);
        assert!((r1 - 0.100_112_915_039_062_5).abs() < 1e-4, "tau = 1 is today's 8 passes; got {r1}");
        // Gate off: the stage does not run at any tau, so the row is untouched
        // bit for bit (a ratio would read f32 rounding of 0.6 - 0.5).
        let (mut geo, mut f) = gf3_row();
        let rock = RockContext { on: false, contrast: 0.5, r_expose: 1.0, clock: geo_clock::GeoClock::new(false, 4.0), top: 1.0 };
        rock.threshold_hillslope(&mut geo, &mut f, 2, 1, false, 800.0 * 2.0 / 2048.0, 0.42, 4000.0);
        assert_eq!(f, vec![0.6f32, 0.5]);
    }

    /// `ErosionPassParams`' whole contract: **off is bit-identical**. Not a
    /// tolerance — `assert_eq!` on the raw `f32`s, plus temperature, rainfall
    /// and discharge, because `refresh_climate` must not run either.
    #[test]
    fn erosion_passes_off_leave_generation_bit_identical() {
        // Protects: ErosionPassParams::any() -- every pass field can move
        // without any pass being "on" reaching generation at all.
        let mut p = WorldParams::defaults(24, 18, 4242);
        let base = generate_terrain(&p);
        // Every knob moved, every toggle still off: a knob alone must do
        // nothing at all, or "default-off" is only half true.
        p.passes.velo_strength = 0.9;
        p.passes.glacial_kg = 0.8;
        p.passes.wave_str = 1.0;
        p.passes.diffuse_d = 0.2;
        p.passes.sediment_capacity = 1.0;
        p.passes.tidal_k = 1.0;
        assert!(!p.passes.any());
        let same = generate_terrain(&p);
        assert_eq!(base.field, same.field);
        assert_eq!(base.temperature, same.temperature);
        assert_eq!(base.rainfall, same.rainfall);
        assert_eq!(base.flow_discharge, same.flow_discharge);
    }

    /// **Owner ruling 2, 2026-09-02, and the one exception it carves into the
    /// contract above.**
    ///
    /// `crater_degradation_tau` now reads `passes.diffuse_d`, so under
    /// `crater.physical_model` that knob is no longer a pure erosion-pass knob:
    /// it is the world's hillslope diffusivity, and craters relax at it whether
    /// or not the hillslope *pass* runs. Moving it therefore changes generation
    /// with every toggle off — which is the intended coupling, not a leak.
    ///
    /// Pinned in both directions so neither half can rot silently: inert on the
    /// reference path (which is what keeps the test above true, and with it the
    /// sixteen `cartalith-civ` golden suites), live on the shipped path.
    #[test]
    fn the_erosion_diffusivity_reaches_craters_only_under_the_physical_model() {
        // Protects: owner ruling 2/3 (2026-09-02) -- crater_degradation_tau
        // reading passes.diffuse_d only under crater.physical_model, inert
        // otherwise, with a fixture proven to actually draw craters.
        //
        // A REGION, deliberately, and an old surface. Under the physical model
        // the crater count is a Poisson draw about an area density, and at the
        // app's own 800 km extent a small test grid resolves nothing below
        // ~33 km, giving lambda ~ 0.12 -- i.e. usually **no craters at all**,
        // and a test that proves nothing while passing. (Written that way
        // first; it passed once and then flipped. The fifth instance of this
        // project's silently-empty-output trap.) At 64 km over 96x72 the floor
        // is 1.33 km and lambda ~ 15, and the assertion below makes the
        // population's existence a precondition rather than a hope.
        let mut p = WorldParams::defaults(96, 72, 913);
        p.map_width_km = 64.0;
        p.crater.count = 200;
        p.crater.surface_age_myr = 2000.0;
        assert!(!p.passes.any(), "the coupling must be visible with every pass off");

        // Reference path: `physical_model` is false in `WorldParams::defaults`,
        // so degradation never runs and the diffusivity is inert.
        assert!(!p.crater.physical_model);
        let a = generate_terrain(&p);
        p.passes.diffuse_d = 0.02;
        let b = generate_terrain(&p);
        assert_eq!(a.field, b.field, "the reference path must ignore diffuse_d entirely");

        // Shipped path: the same move now changes the world.
        p.crater.physical_model = true;
        p.passes.diffuse_d = 0.15;
        let c = generate_terrain(&p);
        p.passes.diffuse_d = 0.02;
        let d = generate_terrain(&p);
        let craters = c.impact_field.iter().filter(|&&v| v > 0.0).count();
        assert!(
            craters > 50,
            "only {craters} shocked cells -- the physical model drew no crater \
             population, so this test would pass on emptiness"
        );
        assert_ne!(c.field, d.field, "diffuse_d did not reach crater degradation");
        assert_ne!(
            c.impact_field, d.impact_field,
            "diffuse_d did not reach the shock record (owner ruling 3)"
        );
    }

    /// The anchor `cartalith_terrain::crater_degradation_tau` was calibrated at
    /// must be the diffusivity this crate actually ships, or the "bit-identical
    /// at the default" claim in its doc comment is quietly false. The two live
    /// in different crates — `cartalith-terrain` cannot import this one — so
    /// this is where they are compared.
    #[test]
    fn the_crater_anchor_matches_the_shipped_diffusivity() {
        // Protects: the cross-crate calibration anchor between
        // cartalith_terrain::CRATER_DEGRADATION_DIFFUSE_D_REF and this
        // crate's own ErosionPassParams::off().diffuse_d.
        assert_eq!(
            cartalith_terrain::CRATER_DEGRADATION_DIFFUSE_D_REF,
            ErosionPassParams::off().diffuse_d,
            "crater degradation was calibrated at a diffusivity this crate no longer \
             ships -- re-anchor it deliberately or restore the default"
        );
    }

    /// `DECISIONS.md` §7f's proof obligation: skipping the pre-carve
    /// `compute_flow` must be a **pure performance change**. Not a
    /// tolerance — `assert_eq!` on the raw `f32`s of every field
    /// `generate_terrain` returns, plus `gpu_stages_used`, against the same
    /// generation run with the reference's own literal call order restored.
    ///
    /// Several seeds and both `world` modes, because the carve block's
    /// reads are what the claim rests on and a wrapped world takes
    /// different branches through `compute_flow`, `build_channels` and
    /// `carve_channel_network`. The `carve_rivers = false` case is here
    /// too: there the call is **not** dead, so `force_precarve_flow` must
    /// make no difference for the opposite reason, and a skip that leaked
    /// into that path would show up as an empty `flow_discharge`.
    #[test]
    fn precarve_flow_skip_leaves_generation_bit_identical() {
        // Protects: DECISIONS.md §7f -- skipping the pre-carve compute_flow
        // call must be a pure performance change, across seeds, world modes
        // and carve_rivers on/off.
        for &(gw, gh, seed, world, carve) in &[
            (24usize, 18usize, 4242i32, false, true),
            (24, 18, 4242, true, true),
            (31, 17, 991, false, true),
            (20, 20, 7, true, true),
            (24, 18, 4242, false, false),
            (20, 20, 7, true, false),
        ] {
            let mut p = WorldParams::defaults(gw, gh, seed);
            p.world = world;
            p.carve_rivers = carve;
            let skipped = generate_terrain_inner(&p, false);
            let faithful = generate_terrain_inner(&p, true);
            let label = format!("{gw}x{gh} seed={seed} world={world} carve={carve}");
            assert_eq!(skipped.field, faithful.field, "field ({label})");
            assert_eq!(skipped.temperature, faithful.temperature, "temperature ({label})");
            assert_eq!(skipped.rainfall, faithful.rainfall, "rainfall ({label})");
            assert_eq!(skipped.flow_discharge, faithful.flow_discharge, "flow_discharge ({label})");
            assert_eq!(skipped.river_mask, faithful.river_mask, "river_mask ({label})");
            assert_eq!(skipped.river_floor, faithful.river_floor, "river_floor ({label})");
            assert_eq!(skipped.stream_order, faithful.stream_order, "stream_order ({label})");
            assert_eq!(skipped.resistance_field, faithful.resistance_field, "resistance_field ({label})");
            assert_eq!(skipped.gpu_stages_used, faithful.gpu_stages_used, "gpu_stages_used ({label})");
            assert_eq!(
                skipped.flow_discharge.len(),
                gw * gh,
                "the skip must never leave flow_discharge empty ({label})"
            );
        }
    }

    /// Each pass, alone, must actually move the surface — the check that the
    /// wiring reaches the kernel rather than merely compiling next to it.
    /// Fixtures are shaped to *reach* each one: glacial needs cells above the
    /// snowline **and** below freezing, so its case drops the snowline and
    /// runs a cold world.
    #[test]
    fn each_erosion_pass_changes_the_field_on_its_own() {
        // Protects: each of the seven erosion passes' wiring from
        // ErosionPassParams into generate_terrain -- turning one on, alone,
        // must actually reach its kernel and move the field.
        let base_p = WorldParams::defaults(48, 36, 991);
        let base = generate_terrain(&base_p);

        /// One row of the table below: the pass's name, and what turning it
        /// on (plus whatever the fixture needs to *reach* it) looks like.
        type Case = (&'static str, fn(&mut WorldParams));

        let cases: [Case; 7] = [
            ("velocity", |p| {
                p.passes.velocity = true;
                p.passes.velo_iters = 20;
            }),
            ("glacial", |p| {
                p.passes.glacial = true;
                // reach it: an ice-age world with a low snowline
                p.passes.glacial_snowline = 0.05;
                p.climate.equator_temp = -20.0;
                p.climate.pole_temp = -60.0;
            }),
            ("coastal", |p| p.passes.coastal = true),
            ("hillslope", |p| p.passes.hillslope = true),
            ("sediment_fill", |p| p.passes.sediment_fill = true),
            ("evolve", |p| p.passes.evolve_cycles = 2),
            ("tidal_flats", |p| p.passes.tidal_flats = true),
        ];

        for (name, apply) in cases {
            let mut p = base_p.clone();
            apply(&mut p);
            let ws = generate_terrain(&p);
            // The glacial case also changes the climate inputs, so compare it
            // against its own climate-only twin rather than the plain base.
            let reference = if name == "glacial" {
                let mut q = p.clone();
                q.passes.glacial = false;
                generate_terrain(&q).field
            } else {
                base.field.clone()
            };
            let moved = ws.field.iter().zip(reference.iter()).filter(|(a, b)| a != b).count();
            assert!(moved > 0, "{name}: the pass ran but nothing moved");
            assert!(ws.field.iter().all(|v| v.is_finite()), "{name}: produced a non-finite height");
            assert!(
                ws.field.iter().all(|&v| (0.0..=1.0).contains(&v)),
                "{name}: left the field outside 0..1"
            );
        }
    }

    /// Protects: Ruling IQ item 1's point -- the glacial snowline is metres, not a share of the peak. On a world
    /// grid whose middle row is the equator, that row's snowline reads 4 500 m above the sea (the cited equatorial
    /// ELA) at a 4 000 m peak and at an 8 300 m peak alike, and the polar rows sit at the sea. The share form it
    /// replaces would read 0.65 of each peak (2 600 m and 5 395 m). MUTATION: build the rows from `glacial_snowline`
    /// instead and the first assertion goes red.
    #[test]
    fn glacial_ela_rows_are_metres_whatever_the_peak() {
        let sea = 0.42;
        for peak in [4000.0, 8300.0] {
            let mut p = WorldParams::defaults(16, 181, 1);
            p.peak_m = peak;
            let rows = glacial_ela_rows(181, true, sea, &p);
            let metres = |y: usize| (rows[y] - sea) * peak / (1.0 - sea);
            assert!((metres(90) - 4500.0).abs() < 1e-6, "equator at peak {peak}: {}", metres(90));
            assert!(metres(0).abs() < 1e-9 && metres(180).abs() < 1e-9, "poles at peak {peak}");
        }
    }

    /// The tidal-flats pass's own shape, which "something moved" cannot see:
    /// it is *accretion only* — every changed cell was submerged, every change
    /// is upward, and none of them is pushed past sea level (the kernel's own
    /// `sea - 1e-4` ceiling). A sign error or a swapped `sea`/`depth` would
    /// still move cells and still pass the table above.
    #[test]
    fn the_tidal_flats_pass_only_raises_submerged_cells_toward_sea_level() {
        // Protects: the tidal-flats kernel's direction and ceiling -- accretion
        // only, only on submerged cells, never past sea level -- which a bare
        // "something moved" check cannot distinguish from a sign or swap error.
        let base_p = WorldParams::defaults(48, 36, 991);
        let base = generate_terrain(&base_p);
        let mut p = base_p.clone();
        p.passes.tidal_flats = true;
        let ws = generate_terrain(&p);

        let sea = base.sea_level;
        assert_eq!(ws.sea_level, sea, "the pass must not move sea level");
        let mut moved = 0usize;
        for (i, (&after, &before)) in ws.field.iter().zip(base.field.iter()).enumerate() {
            if after == before {
                continue;
            }
            moved += 1;
            assert!(after > before, "cell {i}: tidal sedimentation deposits, never erodes");
            assert!(
                (before as f64) < sea,
                "cell {i}: a cell already at or above sea level must be untouched"
            );
            assert!(
                (after as f64) <= sea,
                "cell {i}: accretion must stop at sea level, not build land"
            );
        }
        assert!(moved > 0, "no mudflat accreted — the tide field never reached the kernel");
    }

    /// `generate_terrain`'s basic contract on a fresh, default-parameter
    /// world: every returned field present, correctly sized and
    /// range-bounded, with river topology populated (carve_rivers defaults
    /// true).
    #[test]
    fn generate_terrain_runs_end_to_end() {
        // Protects: the basic contract of generate_terrain -- every returned
        // field is present, correctly sized and range-bounded, and channel
        // topology is populated when carve_rivers is on (its default).
        let p = WorldParams::defaults(24, 18, 12345);
        let ws = generate_terrain(&p);
        let n = 24 * 18;
        assert_eq!(ws.field.len(), n);
        assert_eq!(ws.temperature.len(), n);
        assert_eq!(ws.rainfall.len(), n);
        assert_eq!(ws.flow_discharge.len(), n);
        assert!(ws.field.iter().all(|&v| (0.0..=1.0).contains(&v)));
        assert!(ws.rainfall.iter().all(|&v| (0.0..=1.0).contains(&v)));
        // carve_rivers defaults true -- channel topology should be present.
        assert!(ws.channels.is_some());
        assert!(ws.stream_order.is_some());
    }

    /// A thread count must never move a golden -- the CPU worker-thread
    /// lane's own hard constraint. Independent, disposable *scoped* pools
    /// (not the global one `ensure_thread_pool` builds) so two genuinely
    /// different worker counts can be compared within one test process
    /// without fighting Rayon's "global pool builds exactly once" rule.
    /// Every `par_iter()` this pipeline reaches must already be
    /// order-independent of its worker count (`cartalith-civ`'s
    /// indexed-collection comment at its own `par_iter().collect()` sites is
    /// why) -- this checks that claim directly against a live generation
    /// rather than trusting the comment.
    #[test]
    fn thread_count_does_not_change_generated_output() {
        // Protects: the CPU worker-thread lane's hard constraint -- the
        // Rayon pool's worker count must never move a golden.
        let p = WorldParams::defaults(24, 18, 909);
        // Warm the global pool outside any scoped `install()` first.
        // `ensure_thread_pool` reads `rayon::current_num_threads()`, which
        // reports whichever pool is "current" -- triggering its one-shot
        // `Once` from inside a scoped `install()` below would wrongly record
        // that pool's size as the *global* one for the rest of this test
        // binary. This guarantees the `Once` has already fired against the
        // real global pool before the comparison runs.
        let _ = generate_terrain(&p);

        let one = rayon::ThreadPoolBuilder::new().num_threads(1).build().expect("1-thread pool");
        let many = rayon::ThreadPoolBuilder::new().num_threads(4).build().expect("4-thread pool");
        let a = one.install(|| generate_terrain(&p));
        let b = many.install(|| generate_terrain(&p));
        assert_eq!(a.field, b.field, "generation must be identical regardless of the Rayon pool's worker count");
    }

    /// `ensure_thread_pool` is called from `generate_terrain_inner` before
    /// any other work (see this module's "CPU worker threads" section) --
    /// reverting that call leaves `ACTIVE_THREADS` at its `0` initial value
    /// forever, since nothing else in this crate writes it. Order-independent
    /// against the rest of this test binary: once built, the pool stays
    /// built for the process, so an earlier test having already triggered
    /// this only makes the assertion trivially still true.
    #[test]
    fn generate_terrain_builds_the_thread_pool() {
        // Protects: generate_terrain_inner calling ensure_thread_pool before
        // any other work -- reverting that call leaves ACTIVE_THREADS at 0.
        let p = WorldParams::defaults(8, 8, 1);
        let _ = generate_terrain(&p);
        assert!(thread_pool_active_count() > 0, "the global pool must be built by the time a generation returns");
    }

    /// SS2.5's own range, "an integer from 1 to the logical core count", plus
    /// the `0` = auto sentinel this port adds. Reads back exactly what was
    /// clamped, independent of pool-build state or of what any other test in
    /// this binary has done to it.
    #[test]
    fn set_configured_thread_count_clamps_into_the_logical_range() {
        // Protects: SS2.5's range -- 0 means auto and stays 0, an over-range
        // request clamps to the logical core count, both read back exactly.
        set_configured_thread_count(0);
        assert_eq!(configured_thread_count(), 0, "0 must read back as 0 (auto), not resolve to a core count");
        let cores = logical_core_count();
        assert!(cores >= 1);
        set_configured_thread_count(usize::MAX);
        assert_eq!(configured_thread_count(), cores, "an over-range request must clamp to the logical core count");
        set_configured_thread_count(1);
        assert_eq!(configured_thread_count(), 1);
    }

    /// `GPU_LAYER_INTEGRATION_SCOPE.md` milestone 6: the GPU path (when
    /// available on this machine) is internally deterministic and produces
    /// statistically sane terrain -- NOT checked against the CPU/JS
    /// reference (`DECISIONS.md` §7a: principled equivalence, a different
    /// world by design). Environment-tolerant: if this machine has no usable GPU,
    /// every stage falls back to CPU and `gpu_stages_used` is empty --
    /// still a valid, asserted-on outcome, not a test failure.
    #[test]
    fn generate_terrain_gpu_path_is_deterministic_and_valid() {
        // Protects: GPU_LAYER_INTEGRATION_SCOPE.md milestone 6 -- the GPU
        // path is internally deterministic within measured tolerance and
        // produces statistically sane terrain, on this machine's own GPU
        // or its CPU fallback.
        let mut p = WorldParams::defaults(24, 18, 777);
        p.use_gpu = true;
        let a = generate_terrain(&p);
        let b = generate_terrain(&p);

        // Determinism: same seed, same use_gpu path, same result -- twice.
        //
        // Held to `DECISIONS.md` §7a's bar for GPU paths -- *principled
        // equivalence*, not bit-identity -- on the owner's decision of
        // 2026-08-25. This was an `assert_eq!` over the whole field, and it
        // failed **intermittently**: roughly 2 of 6 full-workspace runs and 0
        // of 6 in isolation, two runs of one seed differing by about one ulp
        // of `f32`. That is the GPU scheduling its own reductions in a
        // different order between dispatches, which §7a already says this
        // project does not chase; the assertion simply predated the rule.
        //
        // 1e-6 on a field normalised to [0,1] is about eight ulps -- tight
        // enough that genuine non-determinism (a different seed reaching the
        // noise, a stage silently falling back on one run and not the other)
        // still fails, and the worst deviation is reported so a regression
        // says how far it drifted rather than merely that it did.
        const GPU_DETERMINISM_TOL: f32 = 1e-6;
        assert_eq!(
            a.field.len(),
            b.field.len(),
            "GPU-path generation must produce the same field length for a fixed seed"
        );
        let worst = a
            .field
            .iter()
            .zip(b.field.iter())
            .map(|(x, y)| (x - y).abs())
            .fold(0.0f32, f32::max);
        assert!(
            worst <= GPU_DETERMINISM_TOL,
            "GPU-path generation must be deterministic for a fixed seed: \
             worst element deviation {worst:e} exceeds {GPU_DETERMINISM_TOL:e}"
        );
        assert_eq!(a.gpu_stages_used, b.gpu_stages_used, "which stages ran on GPU must itself be deterministic");

        // Statistical sanity: real terrain, not garbage, whichever path
        // (GPU or CPU-fallback) actually produced it.
        let n = 24 * 18;
        assert_eq!(a.field.len(), n);
        assert!(a.field.iter().all(|&v| v.is_finite()), "no NaN/Inf in a GPU-path height field");
        assert!(a.field.iter().all(|&v| (0.0..=1.0).contains(&v)), "GPU-path height field still normalized to [0,1]");
        let mn = a.field.iter().cloned().fold(f32::INFINITY, f32::min);
        let mx = a.field.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
        assert!(mx - mn > 0.05, "GPU-path terrain shouldn't be a degenerate flat field");

        // Every reported stage name is one the GPU path runs (Ruling EZ item
        // 3's `GPU_PATH_KERNELS`), written out as literals so a change to the
        // constant cannot widen this check with it.
        let known = ["plate_assignment", "base_field_blur"];
        for s in &a.gpu_stages_used {
            assert!(known.contains(&s.as_str()), "unexpected gpu_stages_used entry: {s}");
        }
    }

    /// Ruling EZ item 3 (2026-11-15): with a device open, the GPU path runs
    /// **exactly** plate assignment and the plate-base blur on the GPU, on a
    /// world map and a region alike, and nothing else: warp, stress, flexure,
    /// heterogeneity, flow and weather made a different world on each device
    /// or were slower on the 6T or the Pad (`GPU_PATH_KERNELS`,
    /// `PERFORMANCE_BENCHMARKS.md` §12.8). These are `WorldParams::defaults()`
    /// worlds (rough and basin routing off), the configuration in which flow
    /// used to reach the GPU, so a flow dispatch coming back would show here.
    /// Replaces the §2.6 test that required warp and heterogeneity on the GPU
    /// under world wrap.
    #[test]
    fn generate_terrain_gpu_path_runs_only_the_device_identical_kernels() {
        // Protects: Ruling EZ item 3's kernel set -- a GPU run that dispatched
        // warp, stress, heterogeneity or weather again, or stopped dispatching
        // plate assignment or the base blur, goes red here.
        for world in [true, false] {
            let mut p = WorldParams::defaults(24, 18, 777);
            p.use_gpu = true;
            p.world = world;
            let ws = generate_terrain(&p);
            assert!(ws.field.iter().all(|&v| v.is_finite()), "no NaN/Inf in a GPU-path height field (world {world})");
            if cartalith_gpu::last_backend().is_none() {
                eprintln!("no GPU opened on this run (CPU fallback) -- the kernel set has nothing to prove here");
                return;
            }
            assert_eq!(ws.gpu_stages_used, ["plate_assignment", "base_field_blur"], "world {world}");
        }
    }

    /// Ruling EZ item 3: the GPU path's stress is the CPU path's own
    /// function, bit for bit, of the GPU path's plate map (`build_plates` is
    /// CPU on both paths, and the stress fields read only the plate map).
    #[test]
    fn generate_terrain_gpu_path_stress_is_the_cpu_function_of_its_plate_map() {
        // Protects: stress staying on the CPU in the GPU path -- the GPU
        // kernel's f32 sums differ from the CPU's in 723 022 cells of the
        // §12.8 world, so a GPU stress here fails the bit equality.
        let (gw, gh) = (72usize, 48usize);
        let mut p = WorldParams::defaults(gw, gh, 4242);
        p.use_gpu = true;
        let g = generate_terrain(&p);
        let plates = cartalith_terrain::build_plates(gw, gh, p.tect.seed as u32, p.tect.plates, p.tect.lloyd, false, None);
        let want = compute_stress(gw, gh, false, &g.plate_id, &plates, p.tect.vel, p.tect.blur_r);
        assert_eq!(g.boundary_mask, want.boundary_mask);
        assert_eq!(g.boundary_type, want.boundary_type);
        assert_eq!(g.stress_field, want.stress_field, "the GPU path's stress must be compute_stress's own output");
        assert_eq!(g.shear_field, want.shear_field, "the GPU path's shear must be compute_stress's own output");
        assert!(!g.gpu_stages_used.iter().any(|s| s == "stress"));
    }

    /// The same reachability check, but proving `use_gpu=true` under
    /// `world=true` produces a genuinely different -- and still valid --
    /// field from `world=false`, the way any other world-wrap toggle does
    /// (`compute_warp`'s own `wf`/noise-function branch on `world`).
    #[test]
    fn generate_terrain_world_wrap_gpu_output_differs_from_non_world() {
        // Protects: world=true under use_gpu=true reaching compute_warp's
        // own world-wrap noise branch, not silently collapsing to the
        // world=false result.
        let mut p_world = WorldParams::defaults(24, 18, 777);
        p_world.use_gpu = true;
        p_world.world = true;
        let mut p_flat = WorldParams::defaults(24, 18, 777);
        p_flat.use_gpu = true;
        p_flat.world = false;

        let a = generate_terrain(&p_world);
        let b = generate_terrain(&p_flat);

        assert_eq!(a.field.len(), b.field.len());
        assert!(a.field.iter().all(|&v| v.is_finite()));
        assert!(b.field.iter().all(|&v| v.is_finite()));
        let differs = a.field.iter().zip(b.field.iter()).any(|(x, y)| (x - y).abs() > 1e-6);
        assert!(differs, "world=true must produce a genuinely different field from world=false under use_gpu=true");
    }

    /// Alignment audit A1 (`OUTSTANDING_WORK.md` §2.11): with `use_gpu` on --
    /// the shipped shell's boot default -- a world map's plates must wrap at
    /// the x seam as the CPU's do. The GPU call site used to pass no `world`
    /// and the kernel had no wrap, so every plate straddling the seam was
    /// assigned on a flat sheet and cut in two.
    ///
    /// Warp is zeroed so both paths assign from the same plates with the same
    /// (absent) warp. Written when the GPU warp was different noise from
    /// `compute_warp` (`DECISIONS.md` §7c); since Ruling EZ item 3 both paths
    /// run `compute_warp`, and the zero warp only keeps the fixture simple. The
    /// cells that matter are the ones the wrap decides -- where the CPU's
    /// world assignment and a flat `assign_plates` disagree. The GPU must side
    /// with the world there; elsewhere it may differ from the CPU only by the
    /// double-buffered-vs-in-place JFA gap `cartalith-gpu`'s own tests measure.
    #[test]
    fn generate_terrain_world_wrap_gpu_plates_wrap_like_the_cpu() {
        // Protects: alignment audit A1 -- with use_gpu on and world=true, GPU
        // plate assignment must wrap at the x seam the way the CPU's does,
        // specifically on the cells the wrap decides.
        let (gw, gh) = (128usize, 64usize);
        let mut cpu_p = WorldParams::defaults(gw, gh, 777);
        cpu_p.world = true;
        cpu_p.tect.warp = 0.0;
        let mut gpu_p = cpu_p.clone();
        gpu_p.use_gpu = true;

        let gpu = generate_terrain(&gpu_p);
        if gpu.gpu_stages_used.is_empty() {
            eprintln!("no GPU stage ran on this machine (CPU fallback) -- nothing to prove about the GPU wrap");
            return;
        }
        assert!(
            gpu.gpu_stages_used.iter().any(|s| s == "plate_assignment"),
            "a GPU opened but plate assignment did not run on it: {:?}",
            gpu.gpu_stages_used
        );
        let cpu = generate_terrain(&cpu_p);
        let plates = cartalith_terrain::build_plates(gw, gh, 777, cpu_p.tect.plates, cpu_p.tect.lloyd, true, None);
        assert_eq!(
            cpu.plate_id,
            cartalith_terrain::assign_plates(gw, gh, true, &plates, None, None),
            "the fixture's own premise: the CPU path is assign_plates(world) over these plates with no warp"
        );
        let flat = cartalith_terrain::assign_plates(gw, gh, false, &plates, None, None);

        let n = gw * gh;
        let decided: Vec<usize> = (0..n).filter(|&i| cpu.plate_id[i] != flat[i]).collect();
        let sided = decided.iter().filter(|&&i| gpu.plate_id[i] == cpu.plate_id[i]).count();
        let off = (0..n).filter(|&i| gpu.plate_id[i] != cpu.plate_id[i]).count();
        eprintln!(
            "world {gw}x{gh}: the wrap decides {} cells, the GPU sides with the CPU's world assignment on {sided}; \
             GPU vs CPU plate_id differ on {off}/{n}",
            decided.len()
        );
        assert!(decided.len() > 50, "only {} cells depend on the wrap -- the fixture tests nothing", decided.len());
        assert!(
            sided * 100 >= decided.len() * 95,
            "the GPU matched the CPU's wrapped plates on only {sided} of the {} cells the wrap decides",
            decided.len()
        );
        assert!(off * 100 < n * 2, "GPU vs CPU world plate_id differ on {off}/{n} cells");
    }

    /// The 16k integrated-Radeon defect (`PERFORMANCE_BENCHMARKS.md` §13.6):
    /// a GPU dispatch whose readback succeeds but is all zeros (plate 0
    /// everywhere, in range, no error) used to become the world. With a zeroed
    /// readback injected for this grid, `generate_terrain` must reject both GPU
    /// kernels, record none as used, and return a world **bit-identical** to
    /// the `use_gpu = false` one (plate ids, height field and the rest).
    ///
    /// Protects: `cartalith_gpu`'s result vetting at the engine boundary -- a
    /// failed GPU result falls back to the CPU, never to garbage. Skips, saying
    /// so, when no GPU stage runs on this machine.
    #[test]
    fn a_zeroed_gpu_readback_falls_back_to_a_cpu_identical_world() {
        let (gw, gh) = (131usize, 67usize); // a size no other test uses: the injection is keyed on it
        let mut cpu_p = WorldParams::defaults(gw, gh, 4242);
        cpu_p.world = true;
        let mut gpu_p = cpu_p.clone();
        gpu_p.use_gpu = true;
        let clean = generate_terrain(&gpu_p);
        if clean.gpu_stages_used.is_empty() {
            eprintln!("no GPU stage ran on this machine -- nothing to refuse");
            return;
        }
        let guard = cartalith_gpu::inject_zeroed_readback(gw as u32, gh as u32);
        let faulted = generate_terrain(&gpu_p);
        drop(guard);
        let cpu = generate_terrain(&cpu_p);
        assert!(faulted.gpu_stages_used.is_empty(), "a rejected kernel was recorded as run on the GPU: {:?}", faulted.gpu_stages_used);
        assert!(cpu.plate_id.iter().any(|&i| i != 0), "the fixture needs more than one plate to mean anything");
        assert_eq!(faulted.plate_id, cpu.plate_id, "plate ids must be the CPU's");
        assert_eq!(
            faulted.field.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
            cpu.field.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
            "the height field must be bit-identical to the CPU world's"
        );
    }

    /// v2.57's `plateBaseBlurR()` (`RC_ENGINE_CHANGES.md` §6i), asserted as
    /// literals rather than against the constants: `max(2, blurR * K)`, with K
    /// 0.18 when the v2.57 flag is on and the reference's 0.35 when it is off.
    /// At the default `blur_r` of 18 that is 3.24 against 6.3; at 10 the new K
    /// meets the 2-cell floor (1.8 -> 2) and the old one does not (3.5).
    #[test]
    fn plate_base_blur_r_is_v2_57s_on_and_the_references_off() {
        // Protects: plate_base_blur_r's two constants (PLATE_BASE_BLUR_K,
        // PLATE_BASE_BLUR_K_V2_10) and the 2-cell floor, pinned as literals.
        let parity = WorldParams::defaults(8, 8, 1).tect;
        assert!(!parity.narrow_plate_base_blur, "the parity baseline must keep the v2.10/v2.11 blur");
        assert_eq!(parity.blur_r, 18.0);
        let mut narrow = parity.clone();
        narrow.narrow_plate_base_blur = true;
        let close = |a: f64, b: f64| (a - b).abs() < 1e-12;
        assert!(close(plate_base_blur_r(&parity), 6.3), "{}", plate_base_blur_r(&parity));
        assert!(close(plate_base_blur_r(&narrow), 3.24), "{}", plate_base_blur_r(&narrow));
        let (mut p10, mut n10) = (parity.clone(), narrow.clone());
        p10.blur_r = 10.0;
        n10.blur_r = 10.0;
        assert!(close(plate_base_blur_r(&p10), 3.5), "{}", plate_base_blur_r(&p10));
        assert_eq!(plate_base_blur_r(&n10), 2.0, "the reference's own 2-cell floor");
    }

    /// The flag has to reach the blur: moving it moves the height field, and
    /// nothing upstream of the base-field blur -- the plate partition is the
    /// same world either way. Both paths are the CPU one, so this is exact.
    #[test]
    fn narrow_plate_base_blur_moves_the_height_field_and_nothing_upstream() {
        // Protects: narrow_plate_base_blur reaches the height field, and only
        // the height field -- plate assignment and boundary stress unmoved.
        let mut old = WorldParams::defaults(96, 72, 2026);
        old.carve_rivers = false;
        let mut new = old.clone();
        new.tect.narrow_plate_base_blur = true;
        let a = generate_terrain(&old);
        let b = generate_terrain(&new);
        assert_eq!(a.field.len(), 96 * 72, "the probe generated nothing");
        assert_eq!(a.plate_id, b.plate_id, "the blur is downstream of plate assignment");
        assert_eq!(a.boundary_mask, b.boundary_mask, "and of the boundary stress");
        let moved = a.field.iter().zip(b.field.iter()).filter(|(x, y)| x != y).count();
        eprintln!("v2.57 blur: {moved} of {} height cells moved", a.field.len());
        assert!(moved * 2 > a.field.len(), "only {moved} cells moved -- the flag is not reaching the blur");
        assert!(b.field.iter().all(|&v| (0.0..=1.0).contains(&v)), "height escaped [0,1]");
    }

    /// Ruling Y (`LARGE_ITEM_RULINGS.md`, 2026-09-21): the actual entry
    /// point the ruling is about, not `cartalith-gpu`'s own lower-level
    /// handshake measurement. Before the ruling, every `use_gpu=true`
    /// `generate_terrain` call opened (and dropped) its own device, so call
    /// two paid the same ~190-235 ms adapter/device handshake as call one
    /// (`cartalith_gpu::GpuDevice`'s own doc comment carries that figure and
    /// its range). After it, `cartalith_gpu::init_gpu_device_set`'s
    /// process-wide cache means only the *first* GPU-path call of the
    /// process pays it.
    ///
    /// `#[ignore]`d for the same reason as `cartalith-gpu`'s own
    /// `measured_device_handshake_and_per_stage_pipeline_build`: it wants an
    /// uncontended device, and this project's own timing rule
    /// (`MISTAKES.md`) is that a figure taken under a parallel `cargo test`
    /// run is a figure about contention, not about the code. Run alone:
    /// `cargo test --release -p cartalith-engine measured_generate_terrain_reuses_the_gpu_device -- --ignored --test-threads=1 --nocapture`.
    ///
    /// Tiny grid (24x18, `generate_terrain_gpu_path_is_deterministic_and_valid`'s
    /// own size) on purpose: at this size the CPU-equivalent work is a
    /// rounding error next to the handshake, so the wall-clock gap between
    /// call one and every call after it is almost entirely the thing this
    /// test is measuring, not noise from the generation itself.
    #[test]
    #[ignore = "wants an uncontended device; run alone with --ignored --test-threads=1 --nocapture"]
    fn measured_generate_terrain_reuses_the_gpu_device_across_calls() {
        // Protects: Ruling Y -- init_gpu_device_set's process-wide cache
        // means only the first use_gpu=true generate_terrain call in the
        // process pays the adapter/device handshake.
        let mut p = WorldParams::defaults(24, 18, 777);
        p.use_gpu = true;

        let mut elapsed = Vec::new();
        for _ in 0..3 {
            let t = std::time::Instant::now();
            let ws = generate_terrain(&p);
            elapsed.push(t.elapsed());
            assert!(!ws.field.is_empty(), "a generation that produces nothing measures nothing");
        }
        eprintln!(
            "generate_terrain(use_gpu=true) x3, same process: call 1 = {:?}, call 2 = {:?}, call 3 = {:?}",
            elapsed[0], elapsed[1], elapsed[2]
        );

        if cartalith_gpu::last_backend().is_none() {
            eprintln!("no GPU opened on this run (CPU fallback) -- the device-reuse cost has nothing to measure here");
            return;
        }
        assert!(
            elapsed[1] < elapsed[0],
            "call 2 must be faster than call 1 once the device is cached -- call 1 = {:?}, call 2 = {:?}",
            elapsed[0],
            elapsed[1]
        );
    }

    /// The structural requirement: `use_gpu=true`/`false` must never change
    /// which fields exist or their shapes -- only, potentially, the actual
    /// substrate values (per §7c). A crash or a length mismatch here would
    /// mean the GPU path broke `WorldState`'s own contract with every
    /// downstream consumer (climate, erosion, hydrology, every Phase 2
    /// field).
    #[test]
    fn generate_terrain_gpu_and_cpu_paths_share_worldstate_shape() {
        // Protects: use_gpu true/false must never change which fields exist
        // or their lengths -- only, per §7c, the substrate values.
        let mut p_gpu = WorldParams::defaults(20, 16, 42);
        p_gpu.use_gpu = true;
        let p_cpu = WorldParams::defaults(20, 16, 42);

        let a = generate_terrain(&p_gpu);
        let b = generate_terrain(&p_cpu);

        assert_eq!(a.field.len(), b.field.len());
        // `heterogeneity_field`/`flexure_field` were checked here until R2
        // stopped retaining them; `field` is downstream of both (they are
        // two of `compute_height`'s inputs), so a GPU path that produced a
        // wrongly-shaped one still cannot pass this.
        assert_eq!(a.plate_id.len(), b.plate_id.len());
        assert!(b.gpu_stages_used.is_empty(), "CPU path (use_gpu=false) must never report GPU stages used");
    }

    /// GPU_LAYER_INTEGRATION_SCOPE.md milestone 6's own required
    /// measurement: end-to-end `use_gpu=true` vs `use_gpu=false`
    /// `generate_terrain` at the four established sizes -- not isolated
    /// kernel dispatch time (already measured per-kernel in milestones
    /// 2/4/5), but the real cost including a *fresh `GpuContext` per stage,
    /// per call* (see the milestone-6 header comment above `warp_grid_gpu_with`
    /// et al. in `cartalith-gpu` for why that's an accepted tradeoff for
    /// one-shot batch generation). `--nocapture` to see the numbers; `#[ignore]`d
    /// since it's a timing report, not a correctness check, and full
    /// 2048x2048 CPU pipeline runs are slow enough to not want in the
    /// default `cargo test` loop.
    ///
    /// **Now a median of [`TIMING_ROUNDS`] per size, with the spread printed.**
    /// `OUTSTANDING_WORK.md` §2.6: *"the 2048² ratio moved 1.19x -> 0.98x with
    /// no code change, so single-run variance is currently indistinguishable
    /// from a result."* It was -- and worse than that row knew. While §2.6's
    /// GPU rows were being answered, one `gpu_height` dispatch at 2048²
    /// measured anywhere from 38 ms to 78 ms across runs of the same binary,
    /// and taking medians *reversed the sign* of one conclusion drawn from
    /// single samples. A lone `Instant::now()` pair here reports noise with
    /// the confidence of a result. The min/max are printed beside the median
    /// so a reader can see how much to trust it, rather than being handed one
    /// number with no spread.
    #[test]
    #[ignore]
    fn measured_generate_terrain_gpu_vs_cpu_timing() {
        // Protects: nothing by assertion -- a timing report, run manually
        // (see the doc comment above), median of TIMING_ROUNDS with spread.
        /// Odd, so the median is a real sample and not an average of two.
        const TIMING_ROUNDS: usize = 3;

        /// Median, min and max of `TIMING_ROUNDS` runs of `f`, plus its last
        /// value (the `WorldState`, for `gpu_stages_used`).
        fn timed<T>(mut f: impl FnMut() -> T) -> (std::time::Duration, std::time::Duration, std::time::Duration, T) {
            let mut times = Vec::with_capacity(TIMING_ROUNDS);
            let mut last = None;
            for _ in 0..TIMING_ROUNDS {
                let t0 = std::time::Instant::now();
                let v = f();
                times.push(t0.elapsed());
                last = Some(v);
            }
            times.sort_unstable();
            (times[TIMING_ROUNDS / 2], times[0], times[TIMING_ROUNDS - 1], last.expect("TIMING_ROUNDS is non-zero"))
        }

        for &sz in &[128usize, 512, 1024, 2048] {
            let mut p_gpu = WorldParams::defaults(sz, sz, 24601);
            p_gpu.use_gpu = true;
            let p_cpu = WorldParams::defaults(sz, sz, 24601);

            let (gpu_time, gpu_min, gpu_max, ws_gpu) = timed(|| generate_terrain(&p_gpu));
            let (cpu_time, cpu_min, cpu_max, _ws_cpu) = timed(|| generate_terrain(&p_cpu));

            eprintln!(
                "generate_terrain {sz}x{sz} (median of {TIMING_ROUNDS}): use_gpu=true = {:?} [{:?}..{:?}] \
                 (stages actually on GPU: {:?}), use_gpu=false = {:?} [{:?}..{:?}], ratio (CPU/GPU) = {:.2}x",
                gpu_time,
                gpu_min,
                gpu_max,
                ws_gpu.gpu_stages_used,
                cpu_time,
                cpu_min,
                cpu_max,
                cpu_time.as_secs_f64() / gpu_time.as_secs_f64().max(1e-9)
            );
        }
    }

    /// `carve_rivers = false`: the river-topology fields must all be absent,
    /// not empty `Vec`s or zeroed placeholders -- a reader distinguishes "no
    /// carve happened" from "carve happened and found nothing" by this.
    #[test]
    fn generate_terrain_without_carve_matches_pre_carve_shape() {
        // Protects: carve_rivers = false leaving channels/stream_order/
        // river_mask/river_floor as None, never a hollow Some.
        let mut p = WorldParams::defaults(20, 14, 555);
        p.carve_rivers = false;
        let ws = generate_terrain(&p);
        assert!(ws.channels.is_none());
        assert!(ws.stream_order.is_none());
        assert!(ws.river_mask.is_none());
        assert!(ws.river_floor.is_none());
    }

    /// Protects: F28: with `ws_tect_editable` off the archetype overrides plates / drift /
    /// volcanoes at generate time (the golden rule: 26, 1.6, 30 for 0.9 / 0.8 / 0.5);
    /// with it on, `apply_world_structure_derivation` writes those literals once into
    /// `p.tect` / `p.volc`, a later hand edit (plates 9) survives, and with World Structure
    /// off it changes nothing.
    #[test]
    fn ws_tect_editable_derives_once_and_keeps_hand_edits() {
        let mut p = WorldParams::defaults(64, 48, 1);
        p.world_structure = WorldStructureParams { enabled: true, continentality: 0.3, fragmentation: 0.9, tectonic_energy: 0.8, ocean_depth: 0.5, hotspot_density: 0.5 };
        assert_eq!(world_structure_derived(&p), (26, 1.6, 30), "off: the archetype overrides");
        p.ws_tect_editable = true;
        assert_eq!(world_structure_derived(&p).0, p.tect.plates, "on: generate reads p.tect, not the archetype");
        apply_world_structure_derivation(&mut p);
        assert_eq!((p.tect.plates, p.tect.vel, p.volc.count), (26, 1.6, 30));
        p.tect.plates = 9;
        assert_eq!(world_structure_derived(&p), (9, 1.6, 30), "a hand edit survives");
        let mut off = WorldParams::defaults(64, 48, 1);
        off.ws_tect_editable = true;
        let before = (off.tect.plates, off.tect.vel, off.volc.count);
        apply_world_structure_derivation(&mut off);
        assert_eq!((off.tect.plates, off.tect.vel, off.volc.count), before, "World Structure off: no-op");
    }

    /// World-Structure is verified numerically against real JS in
    /// `cartalith-terrain`'s own golden tests (`generate_continentality_field`/
    /// `apply_world_structure_sea_level`); this only checks the *wiring* --
    /// that an enabled archetype actually reaches a different, still-valid
    /// `WorldState`, and that a low-continentality archetype (Archipelago)
    /// produces less land than a high-continentality one (Supercontinent),
    /// which is the whole reason `applyWorldStructureSeaLevel` exists
    /// (`cartalith-terrain`'s own doc comment: the v1.25 bug it fixed).
    #[test]
    fn generate_terrain_world_structure_shapes_land_fraction() {
        // Protects: World Structure's wiring into generate_terrain -- an
        // enabled archetype reaches a valid WorldState, and continentality
        // orders land fraction (low continentality -> less land) the way
        // apply_world_structure_sea_level's own v1.25 fix requires.
        let land_fraction = |p: &WorldParams| {
            let ws = generate_terrain(p);
            let land = ws.field.iter().filter(|&&h| (h as f64) >= ws.sea_level).count();
            land as f64 / ws.field.len() as f64
        };

        let mut archipelago = WorldParams::defaults(20, 16, 7);
        archipelago.world_structure = WorldStructureParams {
            enabled: true,
            continentality: 0.15,
            fragmentation: 0.90,
            tectonic_energy: 0.80,
            ocean_depth: 0.30,
            hotspot_density: 0.50,
        };

        let mut supercontinent = WorldParams::defaults(20, 16, 7);
        supercontinent.world_structure = WorldStructureParams {
            enabled: true,
            continentality: 0.60,
            fragmentation: 0.10,
            tectonic_energy: 0.50,
            ocean_depth: 0.70,
            hotspot_density: 0.10,
        };

        let archipelago_land = land_fraction(&archipelago);
        let supercontinent_land = land_fraction(&supercontinent);
        assert!(
            archipelago_land < supercontinent_land,
            "archipelago land {archipelago_land} should be less than supercontinent land {supercontinent_land}"
        );
    }

    /// CPU-vs-GPU tolerance for `compute_stress_gpu`'s `stress_field` and
    /// `shear_field` (both normalised to a max `|v|` of 1), **derived from
    /// measurement**, not assumed. `measured_stress_gpu_vs_cpu` below,
    /// 2026-09-23, AMD Radeon RX 7800 XT (Vulkan), release, run alone: the
    /// generator's own plate maps at 128², 256², 512², 1024² and 2048², each
    /// with and without world-wrap -- worst element deviation **5.36e-7**
    /// (1024² world shear; 2.98e-7 to 4.77e-7 elsewhere), i.e. a few ulp of
    /// f32 at 1.0. `boundary_mask`/`boundary_type` mismatched on **0** cells in
    /// all ten, and GPU-vs-GPU was **exactly 0** in all ten.
    ///
    /// 2e-6 is ~3.7x the measured worst. A real porting error -- a dropped or
    /// doubled edge, a flipped pair orientation -- moves `raw` by a whole
    /// edge's `c`, which survives the blur at the 1e-2 scale, so it cannot
    /// hide under this (the mutation run confirms it per defect).
    const STRESS_GPU_TOL: f32 = 2e-6;

    /// The generator's own plate map for `p`: `generate_terrain`'s `plate_id`
    /// and the `build_plates` call it makes (world-structure off, the default,
    /// so `plates`/`vel` are `p.tect`'s). Asserts the pair reproduces the
    /// generation's own boundary mask, so the fixture cannot drift from what
    /// `generate_terrain` actually feeds `compute_stress`.
    fn stress_fixture(p: &WorldParams) -> (Vec<u16>, Vec<cartalith_terrain::Plate>) {
        assert!(!p.world_structure.enabled && !p.use_gpu);
        let ws = generate_terrain(p);
        let plates =
            cartalith_terrain::build_plates(p.gw, p.gh, p.tect.seed as u32, p.tect.plates, p.tect.lloyd, p.world, None);
        let cpu = compute_stress(p.gw, p.gh, p.world, &ws.plate_id, &plates, p.tect.vel, p.tect.blur_r);
        assert_eq!(cpu.boundary_mask, ws.boundary_mask, "fixture must be generate_terrain's own plate map");
        (ws.plate_id.clone(), plates)
    }

    /// Worst per-element absolute deviation between two same-length fields --
    /// the shared measure `STRESS_GPU_TOL` and its callers compare against.
    fn worst_abs(a: &[f32], b: &[f32]) -> f32 {
        assert_eq!(a.len(), b.len());
        a.iter().zip(b).map(|(x, y)| (x - y).abs()).fold(0.0f32, f32::max)
    }

    /// The whole contract, one fixture: mask and type bit-identical, both
    /// fields within `STRESS_GPU_TOL`, and a second dispatch bit-identical.
    fn assert_stress_gpu_matches(
        gpu: &cartalith_gpu::GpuDevice,
        what: &str,
        (gw, gh, world): (usize, usize, bool),
        plate_id: &[u16],
        plates: &[cartalith_terrain::Plate],
        vel: f64,
        blur_r: f64,
    ) -> bool {
        let cpu = compute_stress(gw, gh, world, plate_id, plates, vel, blur_r);
        let Some(g) = compute_stress_gpu(gpu, gw, gh, world, plate_id, plates, vel, blur_r) else {
            eprintln!("{what}: device refused {gw}x{gh} -- skipped");
            return false;
        };
        assert!(cpu.boundary_mask.iter().any(|&m| m != 0), "{what}: the fixture must have boundaries");
        assert_eq!(g.boundary_mask, cpu.boundary_mask, "{what}: boundary_mask must be bit-identical");
        assert_eq!(g.boundary_type, cpu.boundary_type, "{what}: boundary_type must be bit-identical");
        let (ws, wh) = (worst_abs(&g.stress_field, &cpu.stress_field), worst_abs(&g.shear_field, &cpu.shear_field));
        assert!(ws <= STRESS_GPU_TOL, "{what}: stress_field deviates by {ws:e} > {STRESS_GPU_TOL:e}");
        assert!(wh <= STRESS_GPU_TOL, "{what}: shear_field deviates by {wh:e} > {STRESS_GPU_TOL:e}");
        let again = compute_stress_gpu(gpu, gw, gh, world, plate_id, plates, vel, blur_r).expect("same device, same grid");
        assert_eq!(again.stress_field, g.stress_field, "{what}: a gather with no atomics must be bit-deterministic");
        assert_eq!(again.shear_field, g.shear_field, "{what}: a gather with no atomics must be bit-deterministic");
        true
    }

    /// The GPU stress path against the real CPU `compute_stress`, on the
    /// generator's own plate maps -- **non-square** (a swapped axis cannot
    /// pass), with and without world-wrap -- plus hand-built fixtures for what
    /// a real map rarely reaches: one- and two-column world grids (where the
    /// row-wrap edge and the right edge coincide), and a many-plate map built
    /// from EXACT and NEAR magnitude ties with different boundary types, which
    /// is what decides the dominant-type pick's order and its f64-vs-f32 `>=`.
    /// Environment-tolerant: no device is a skip.
    #[test]
    fn gpu_stress_matches_cpu_stress_within_measured_tolerance() {
        // Protects: compute_stress_gpu against compute_stress within
        // STRESS_GPU_TOL, on real generated plate maps and on hand-built
        // exact/near-tie fixtures the generated ones rarely reach.
        let Some(set) = cartalith_gpu::init_gpu_device_set().ok() else {
            eprintln!("no GPU device -- CPU-only machine, nothing to compare");
            return;
        };
        let gpu = set.primary();
        for &(gw, gh, seed, world) in &[(96usize, 64usize, 24601, false), (150, 200, 777, true), (64, 48, 31337, true)] {
            let mut p = WorldParams::defaults(gw, gh, seed);
            p.world = world;
            let (plate_id, plates) = stress_fixture(&p);
            // The pair table is orientation-symmetric: swapping scanner and
            // neighbour negates both the normal and the velocity difference,
            // so `c`, `s`, `mag` and the type are unchanged (equal as f64s;
            // only a zero's sign can differ, and `+0 + -0` is `+0`). That is
            // why reading the table transposed is an EQUIVALENT mutant of the
            // shader, not a missed one -- asserted here rather than claimed.
            for a in &plates {
                for b in &plates {
                    let (ab, ba) = (cartalith_terrain::stress_edge(a, b, p.tect.vel), cartalith_terrain::stress_edge(b, a, p.tect.vel));
                    assert!(ab.0 == ba.0 && ab.1 == ba.1 && ab.2 == ba.2 && ab.3 == ba.3, "stress_edge must be symmetric in its plates");
                }
            }
            if !assert_stress_gpu_matches(gpu, "generated", (gw, gh, world), &plate_id, &plates, p.tect.vel, p.tect.blur_r) {
                return;
            }
        }

        // Exact ties with different types. A (continental, at rest) meets B
        // (oceanic, at (1,0), moving -x) and C (continental, at (0,1), moving
        // -y): both edges are pure convergence of exactly `vel` in f64, one a
        // subduction and one a collision, so the dominant-type pick is decided
        // by the tie rule alone -- by the ORDER edges reach a cell, and by the
        // CPU's f64 `mag >= f32 dom`. At vel 1.1 `f32(mag)` rounds UP, so the
        // CPU keeps the FIRST edge; at 1.3 it rounds down and the LATER edge
        // wins. A real plate map almost never ties two types exactly (the
        // generated fixtures above cannot see an order or `>=` defect).
        let plate = |x: f64, y: f64, vx: f64, vy: f64, base: f64| cartalith_terrain::Plate { x, y, vx, vy, base };
        let plates = [plate(0.0, 0.0, 0.0, 0.0, 0.4), plate(1.0, 0.0, -1.0, 0.0, -0.4), plate(0.0, 1.0, 0.0, -1.0, 0.4)];
        assert_eq!(cartalith_terrain::stress_edge(&plates[0], &plates[1], 1.1).2, 1.1);
        assert_eq!(cartalith_terrain::stress_edge(&plates[0], &plates[2], 1.1).2, 1.1);
        assert!(1.1f64 < f64::from(1.1f32) && 1.3f64 > f64::from(1.3f32), "one vel must round up, one down");
        let mut rng = 0x9e37_79b9u32;
        let mut ids = |n: usize| {
            (0..n)
                .map(|_| {
                    rng = rng.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    ((rng >> 8) % 3) as u16
                })
                .collect::<Vec<u16>>()
        };
        for &(gw, gh, world) in &[(1usize, 7usize, true), (2, 5, true), (2, 5, false), (37, 23, true), (37, 23, false)] {
            let id = ids(gw * gh);
            for vel in [1.1, 1.3] {
                for blur in [0.0, 2.5] {
                    let what = format!("exact ties {gw}x{gh} world {world} vel {vel} blur {blur}");
                    if !assert_stress_gpu_matches(gpu, &what, (gw, gh, world), &id, &plates, vel, blur) {
                        return;
                    }
                }
            }
        }
    }

    /// Measurement harness: CPU `compute_stress` vs `compute_stress_gpu` on
    /// the generator's own plate maps, deviation and timing. `#[ignore]`d --
    /// run alone:
    /// `cargo test --release -p cartalith-engine measured_stress_gpu -- --ignored --test-threads=1 --nocapture`
    #[test]
    #[ignore]
    fn measured_stress_gpu_vs_cpu() {
        // Protects: nothing by assertion -- a measurement harness (run
        // manually, see the doc comment above) for compute_stress_gpu vs
        // compute_stress deviation and timing across sizes and world modes.
        // Sample count for the median timing this harness reports (MISTAKES.md
        // "quote a timing" rule: median with min..max, never a point estimate).
        const ROUNDS: usize = 5;
        /// Median, min and max elapsed time over [`ROUNDS`] calls to `f`,
        /// plus its last return value -- this function's own local twin of
        /// `measured_generate_terrain_gpu_vs_cpu_timing`'s `timed`, kept
        /// separate because the two live in different test fns and neither
        /// can see the other's local `const`.
        fn timed<T>(mut f: impl FnMut() -> T) -> (std::time::Duration, std::time::Duration, std::time::Duration, T) {
            let mut times = Vec::new();
            let mut last = None;
            for _ in 0..ROUNDS {
                let t0 = std::time::Instant::now();
                last = Some(f());
                times.push(t0.elapsed());
            }
            times.sort_unstable();
            (times[ROUNDS / 2], times[0], times[ROUNDS - 1], last.unwrap())
        }
        let Some(set) = cartalith_gpu::init_gpu_device_set().ok() else {
            eprintln!("no GPU device -- nothing to measure");
            return;
        };
        let gpu = set.primary();
        eprintln!("device: {} ({:?})", gpu.adapter_name, gpu.adapter_backend);
        for &(sz, seed) in &[(128usize, 24601), (256, 777), (512, 24601), (1024, 4242), (2048, 24601)] {
            for world in [false, true] {
                let mut p = WorldParams::defaults(sz, sz, seed);
                p.world = world;
                let (plate_id, plates) = stress_fixture(&p);
                let (vel, br) = (p.tect.vel, p.tect.blur_r);
                let (cpu_t, cpu_lo, cpu_hi, cpu) = timed(|| compute_stress(sz, sz, world, &plate_id, &plates, vel, br));
                let (gpu_t, gpu_lo, gpu_hi, g) = timed(|| {
                    compute_stress_gpu(gpu, sz, sz, world, &plate_id, &plates, vel, br).expect("GPU dispatch")
                });
                let g2 = compute_stress_gpu(gpu, sz, sz, world, &plate_id, &plates, vel, br).expect("GPU dispatch");
                let boundary = cpu.boundary_mask.iter().filter(|&&m| m != 0).count();
                let mask_ne = cpu.boundary_mask.iter().zip(&g.boundary_mask).filter(|(a, b)| a != b).count();
                let type_ne = cpu.boundary_type.iter().zip(&g.boundary_type).filter(|(a, b)| a != b).count();
                let unequal = |a: &[f32], b: &[f32]| a.iter().zip(b).filter(|(x, y)| x != y).count();
                eprintln!(
                    "{sz}x{sz} seed {seed} world {world} plates {}: boundary cells {boundary}; mask/type mismatches {mask_ne}/{type_ne}; \
                     stress worst {:e} (unequal {}), shear worst {:e} (unequal {}); GPU-vs-GPU stress {:e} shear {:e}; \
                     CPU {cpu_t:?} [{cpu_lo:?}..{cpu_hi:?}] GPU {gpu_t:?} [{gpu_lo:?}..{gpu_hi:?}] (n={ROUNDS})",
                    plates.len(),
                    worst_abs(&cpu.stress_field, &g.stress_field),
                    unequal(&cpu.stress_field, &g.stress_field),
                    worst_abs(&cpu.shear_field, &g.shear_field),
                    unequal(&cpu.shear_field, &g.shear_field),
                    worst_abs(&g.stress_field, &g2.stress_field),
                    worst_abs(&g.shear_field, &g2.shear_field),
                );
            }
        }
    }
}

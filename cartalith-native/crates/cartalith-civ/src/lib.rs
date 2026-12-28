//! Civilisation-layer affordance fields (`ROADMAP.md` Phase 2, milestone 1
//! per `PHASE2_SCOPE.md`): lithology classification, soil fertility, and
//! water access. Ported from the reference HTML's "Affordance Field
//! Foundation" (v0.104, lines 5824-5878) -- the same milestone boundary the
//! original project itself used ("this lands lithology -> soil -> water
//! access; resources + carrying-capacity + settlement suitability are the
//! v0.105-0.106 follow-ups").
//!
//! Depends on `cartalith-engine::WorldState` (already-computed terrain/
//! climate output) and `cartalith-hydrology` (the shared river-flow
//! threshold) -- reads both, modifies neither, per `ARCHITECTURE.md`'s
//! crate-per-subsystem rule. Zero dependency on `gdext`.

use cartalith_engine::WorldState;
use cartalith_terrain::geology::{m_to_norm, GeologyColumn, R_EXPOSE_M};
use rayon::prelude::*;

/// `RELIGION_DIFFUSION_SCOPE.md` — the culture/religion trait model and the
/// compatibility relation between them. New scope beyond the reference: the
/// frozen snapshot considered a spatial religion-spread layer at v1.10 and
/// deliberately scoped it down to a per-faction categorical label (reference
/// line 14772), so unlike every ported module there is no source to check
/// this against. Additive only — [`CIV_CULTURES`], [`CIV_CULTURE_TERRAIN_KEY`]
/// and [`roster::CIV_RELIGIONS`] are read, never modified, so settlement
/// naming stays golden.
pub mod belief;
pub mod belief_map;
pub mod lake_balance;
/// Name shaping for things the reference does not name -- a length bound, a
/// per-map uniqueness set, and feature-kind templates. Confined to callers
/// with no parity contract; see the module header for why nothing here
/// touches `civ_settle_name`.
pub mod naming;
pub mod name_style;
/// Region-name labels (`UNIFIED_TOOL_PLAN.md` milestone E). Unwired.
pub mod labels;
/// User-placed points of interest (Ruling EW item 4, CL-11): the record, the kind list, id issue. Never read by generation.
pub mod poi;
/// `LANDMARK_GENERATION_RESEARCH.md` / `LANDMARK_GENERATION_SCOPE.md` — the
/// landmark record (§22), the 49-type cap table (§29/§23) and the placement
/// pass (§30), including the per-kind funnel that answers "why fewer than the
/// cap".
///
/// Here rather than in a new crate because every input it composes already
/// lives in this one or one below it: water bodies, route corridors, resource
/// potentials and settlements are all `cartalith-civ`, the analytical fields
/// are `cartalith-terrain::analysis`, and the channel threshold is
/// `cartalith-hydrology`. `LANDMARK_GENERATION_SCOPE.md` open question 4 poses
/// the crate-boundary fork; this answers it the way the existing dependency
/// graph already did, and adds no edge to it.
pub mod landmark;
/// `MILITARY_MANPOWER_SCOPE.md` — what a polity can put and keep under
/// arms: standing army, field army, emergency mobilization and maximum war
/// duration, from five interacting variables. CV-25's *other* half, and the
/// one with no reference implementation at all: unlike [`military`] below,
/// the frozen snapshot has no army-size model at any line.
pub mod manpower;
/// `GUI_GAP_REGISTER.md` CV-25 — the reference's fortification ladder
/// (`_umWallSpec`/`_umInferWalls`) and per-settlement defensive strength
/// (`_civPlaceDefensibility`). A port, not a design; see its module doc for
/// why the register said otherwise.
pub mod military;
/// `GUI_GAP_REGISTER.md` CV-26 — the faction-to-faction edge, derived and
/// recomputed. The one thing here with no reference implementation to port;
/// its module doc states the four terms and what is deliberately absent.
pub mod relations;
/// `STORY_PLANNING_SCOPE.md` SP-4 -- a drawn conflict (front, arrow, siege,
/// battle), its optional settlement/province anchor (Ruling AO), and each
/// side's reading of [`manpower`]. No combat resolution; no reference
/// ancestor (`DECISIONS.md` §7d).
pub mod conflict;
/// Ruling AW -- war campaigns over time: siege rings, fronts and cells that
/// changed hands, read per cursor year from [`conflict`] and the recorded
/// timeline (`MILITARY_MANPOWER_SCOPE.md` §5). Moves no unit, resolves no
/// battle.
pub mod campaign;
/// Ruling AW -- per-settlement garrisons, derived: each faction's
/// [`manpower`] standing army split across its settlements by the rule
/// `MILITARY_MANPOWER_SCOPE.md` §5.6 states (walls, capital, border
/// exposure), largest-remainder exact. STATUS MM-6.
pub mod garrison;
/// `STORY_PLANNING_SCOPE.md` SP-2 -- a saved journey's party position,
/// supply use and arrival over elapsed days, read off a [`JpJourneyPlan`]
/// (so the Journey Planner's own speed governs), plus the regenerate re-snap
/// of a journey's endpoints. No reference ancestor (`DECISIONS.md` §7d).
pub mod journey_progress;
/// `TIMELINE_SCOPE.md` milestone 1 -- the `_civSettlementPopulation`
/// dependency chain, the shared tier tables, and the stable-id (`tid`)
/// helpers `NamedSettlement`/`Way` carry.
/// The faction roster's and place editor's vocabulary tables, plus
/// `_civFactionColor` (`PARITY_AUDIT.md` §5 items 3, 9, 10).
pub mod roster;
/// Custom religions as named variants of the eight built-ins
/// (`FACTION_HUB_DESIGN.md` §6 R1): the record, the library, and the
/// boundary resolver every engine consumer reads a faction's religion through.
pub mod religion_library;
/// FH-R2 R2-1: each built-in religion's structural axes (research document
/// axes 1-5) and the canvas TYPE, as a parallel table keyed by religion key.
pub mod religion_profile;
/// FH-R2 R2-6: the per-faction religious policy (toleration), a modifier on
/// minority retention and conversion in the belief step.
pub mod religious_policy;
/// Per-faction currency conversion (Rulings R/AR/AU): the engine converts
/// at a user-set rate and derives none. Nothing in the simulation reads it.
pub mod currency;
pub mod timeline;
pub mod timeline_items;
pub mod tools;
/// `GUI_GAP_REGISTER.md` **IN-13** -- trade *flows*: which settlement
/// supplies which, over what water, along which way. Five of its six pieces
/// are ports of the reference's own food-shed machinery, which already does
/// exactly this for one good; see the module doc for the line numbers and
/// for the one step that is new.
pub mod trade;
/// `TRAVEL_LIBRARY_SPEC.md` -- the Travel Library data model, validation,
/// stock content and the `jp_capacity_ex`/`jp_calc_land_ex`/`jp_plan_ex`
/// resolver-building functions. See that module's own doc comment for the
/// full picture, including exactly what is and is not wired into
/// computation yet.
pub mod travel_library;
/// `URBAN_MORPHOLOGY_SCOPE.md` milestone 17's home, started early and
/// deliberately partial: the reference's block-2 `_um*` adapter, restricted
/// to the subset milestones 1-7 of `cartalith-urban` can consume and produce.
/// See its own module doc for the exact function-by-function boundary and for
/// why it is not golden-verified.
pub mod urban_adapter;
/// Ruling HS: the coastal and floodplain setback's hazard fields (`urban_coastal_setback`, `urban_floodplain_setback`).
pub mod setback;
/// `TOWN_LAYOUT_SAVE_SCOPE.md` (Rulings GZ, HA): frozen town layouts' pure half -- the rules version, the switch
/// record, `site_hash`, the integer codec, the fingerprint and pin anchors. The save slot is `cartalith-godot`'s.
pub mod town_freeze;
/// Ruling CD item 1: the river-channel classes (navigability gate, current
/// strength, `JP_TERRAIN.river` row, current band) the Journey Planner and the
/// mixed-domain router both read. Beside `way_class`; see the module doc.
pub mod river_class;
/// Ruling CD item 3: the one way-class table the Route/Way tools' router and
/// the Journey Planner both read (planner row and router cost discount per way
/// type), so the two cannot drift. See the module doc.
pub mod way_class;
/// Owner Ruling EU item 1 (2026-11-12): shared trunks for the generated road
/// network -- edges re-traced so later roads join the trunks earlier ones laid,
/// behind `CivParams::merge_ways`. See the module doc.
pub mod way_merge;
pub mod sea_lanes;
/// Owner Ruling JZ (2026-12-12): a town on a navigable river whose mouth lies
/// within `river_port::RIVER_PORT_MOUTH_KM` joins the sea routes by way of the
/// mouth. Port-only; called only behind `civ.river_ports`. See the module doc.
pub mod river_port;
/// Owner Ruling GO (2026-11-22): territory over a terrain friction field,
/// seams snapped to ridges, canyons and rivers, and the drawn border line.
/// Behind `CivParams::border_friction`; see the module doc.
pub mod border_terrain;
/// Finding F26 under Ruling GL: city-states and their spheres of influence
/// over unclaimed land (see the module doc).
pub mod city_states;
/// Owner Ruling EU item 1 (2026-11-12): measures of the drawn road network
/// (side-by-side bundles, duplicates, water, crossings, grade). Measurement
/// only; see the module doc.
pub mod way_audit;
/// Owner Ruling EU item 2 (2026-11-12): a planned route joins a way heading
/// toward its destination and is drawn on the way's own line. Port-only; called
/// only when the shell's join switch is on. See the module doc.
pub mod way_join;
/// Owner finding F27 / Ruling GL (2026-11-22): a settlement founded where roads converge, more
/// likely near a river and between larger settlements. Port-only; behind `civ.junction_settlements`.
pub mod junction;
/// Owner Ruling LC item 62 (2026-12-27, R1.5 step C-12): no new settlement in or right beside a living volcano's crater. Port-only; behind
/// `civ.crater_keep_out`.
pub mod crater_zone;
/// Owner Ruling EU item 3 (2026-11-12): river stretches offered per stretch,
/// each with a recommended hull, and accepted stretches spliced into the plan as
/// river legs. Port-only; a plan with no legs is unchanged. See the module doc.
pub mod river_stretch;
/// The reference's per-ecoregion wildlife layer (HTML lines 6489-6620 plus
/// the roster popup's own formatter at 8257). Here rather than in
/// `cartalith-climate` because every input it needs -- `build_npp`,
/// `build_cart_biome`, `build_water_access`, `build_carrying_capacity` --
/// already lives in this crate.
pub mod wildlife;

/// `LITH_KEYS` (reference line 5830) -- frozen, append-only.
pub const LITH_KEYS: [&str; 7] = [
    "granite",
    "basalt",
    "andesite",
    "limestone",
    "sandstone",
    "shale",
    "metamorphic",
];

/// `LITH_WEATHER` (line 5831) -- weatherability \[0,1\] (Jenny): granite/
/// metamorphic weather slowly, basalt/limestone quickly.
pub const LITH_WEATHER: [f64; 7] = [0.35, 0.85, 0.70, 0.80, 0.55, 0.65, 0.30];

/// `LITH_NAMES` (line 5848).
pub const LITH_NAMES: [&str; 7] = [
    "Granite / shield",
    "Basalt (oceanic)",
    "Andesite (arc)",
    "Limestone",
    "Sandstone",
    "Shale",
    "Metamorphic",
];

/// `buildLithology` (reference HTML line 5835): categorical rock type from
/// the engine's tectonic proxies. Pure, single-pass, no neighbour reads.
///
/// The reference signature also takes `hetero` (heterogeneity field) but
/// never reads it in the function body -- a dead parameter in the original
/// too. Omitted here (`cartalith-porting-discipline`'s "internal
/// restructuring that preserves output: proceed" -- this changes no
/// computed value, only an unused signature slot).
///
/// All inputs are read at `f64` (matching JS's `Float32Array` read-promotes-
/// to-f64 semantics, `cartalith-rust-conventions`); output is categorical
/// (`u8`), so no precision question there.
pub fn build_lithology(
    field: &[f32],
    age: &[f32],
    volc: &[f32],
    crust: &[f32],
    resist: &[f32],
    rain: &[f32],
    sea: f64,
) -> Vec<u8> {
    let n = field.len();
    let mut out = vec![0u8; n];
    let denom = (1.0 - sea).max(1e-6);
    let volc_th = 0.35;
    let age_old = 0.6;
    let res_hard = 0.55;

    out.par_iter_mut().enumerate().for_each(|(i, o)| {
        if (crust[i] as f64) < 0.0 {
            *o = 1; // oceanic crust -> basalt
            return;
        }
        if (volc[i] as f64) > volc_th {
            *o = 2; // volcanic arc / hotspot -> andesite
            return;
        }
        if (resist[i] as f64) > res_hard {
            *o = if (age[i] as f64) > age_old { 0 } else { 6 }; // hard basement: old shield -> granite, young orogen -> metamorphic
            return;
        }
        let r = (field[i] as f64 - sea) / denom;
        let m = rain[i] as f64;
        if r < 0.30 {
            *o = if m > 0.55 {
                3 // limestone (wet)
            } else if m < 0.25 {
                4 // sandstone (arid)
            } else {
                5 // shale (mid)
            };
            return;
        }
        *o = if (age[i] as f64) > age_old { 0 } else { 5 }; // upland default: old -> granite, else shale
    });
    out
}

/// **The rock the civilisation lives on, read off the world's own column** (`REFACTOR_PLAN.md` C-8, RX-04): per cell, what
/// lies open at the surface of `field` ([`GeologyColumn::exposed`]), as the [`LITH_KEYS`] class soil and resources know it
/// (`RockProps::legacy_class`, the projection owner Ruling BJ accepted with the eleven rocks).
///
/// Why: a town's stone, ore and soil and the map's rock must be one model; [`build_lithology`] is a second one, guessed from
/// the finished height, today's rain and the crust's age.
///
/// `field` must be the finished land: called on an earlier one it names a bed that has since been cut away or not yet
/// reached (FR-1), so the result is never kept, only made again. `peak_m` and `sea` give [`R_EXPOSE_M`] in height units.
/// Panics on a cell that holds no valid rock, as every reader of the column does (the save's reader refuses such a column).
pub fn column_lithology(column: &GeologyColumn, field: &[f32], sea: f64, peak_m: f64) -> Vec<u8> {
    let r_expose = m_to_norm(R_EXPOSE_M, sea, peak_m) as f32;
    assert_eq!(column.len(), field.len(), "the rock column covers another grid");
    field
        .par_iter()
        .enumerate()
        .map(|(i, &z)| column.exposed(i, z, r_expose).unwrap_or_else(|| panic!("cell {i} of the rock column holds no valid rock")).props().legacy_class)
        .collect()
}

/// The rock classes one civilisation is built and read with: [`column_lithology`] when it was placed on the column
/// (`on_column`) and the world has one, else [`build_lithology`]. The one place that chooses, so no reader can mix the two.
pub fn civ_lithology(ws: &WorldState, sea: f64, peak_m: f64, on_column: bool) -> Vec<u8> {
    match ws.geology.column().filter(|_| on_column) {
        Some(column) => column_lithology(column, &ws.field, sea, peak_m),
        None => build_lithology(&ws.field, &ws.age_field, &ws.volcanic_field, &ws.crust_field, &ws.resistance_field, &ws.rainfall, sea),
    }
}

/// `slopeAt` (render.rs already ports this identically for rendering --
/// this is a deliberate, small, ponytail-sanctioned duplicate rather than a
/// cross-crate extraction for one ~10-line pure function; `render.rs`'s
/// copy lives in `cartalith-godot`, which this crate must not depend on).
///
/// The final `Math.hypot` is [`js_hypot`], **not** `f64::hypot`. This is a
/// measured 1-ulp divergence, not a precaution: the block-2 golden's
/// `Small/cornerClamped` profile disagreed on `slope_n` alone, and the two
/// candidate expressions were run in `node` v24.19.0 over the failing cell's
/// own operands (`a = 0x3f58938000000000`, `b = 0x3f7a9fc000000000`):
///
/// | | `slopeAt(95,63) * GW` |
/// |---|---|
/// | `Math.hypot(a,b)` — the reference, and the captured golden | `0x3fe47e2979e9bda9` |
/// | `Math.sqrt(a*a+b*b)` — what `f64::hypot` returns here | `0x3fe47e2979e9bda8` |
///
/// [`build_slope_field`] truncates to `f32` and so never saw it; `slope_n`
/// on [`crate::urban_adapter::SiteProfile`] is `f64` and did.
fn slope_at(field: &[f32], gw: usize, gh: usize, world: bool, x: usize, y: usize) -> f64 {
    let (xl, xr) = if world {
        ((x + gw - 1) % gw, (x + 1) % gw)
    } else {
        (
            if x > 0 { x - 1 } else { x },
            if x + 1 < gw { x + 1 } else { x },
        )
    };
    let (yu, yd) = (
        if y > 0 { y - 1 } else { y },
        if y + 1 < gh { y + 1 } else { y },
    );
    let l = field[y * gw + xl] as f64;
    let r = field[y * gw + xr] as f64;
    let u = field[yu * gw + x] as f64;
    let d = field[yd * gw + x] as f64;
    cartalith_jsmath::js_hypot((r - l) * 0.5, (d - u) * 0.5)
}

/// `currentSoil()`'s own inline `slopeN` build (reference line 5877):
/// `slopeAt(x,y)*GW`, stored into a `Float32Array` -- truncate to `f32` at
/// store, matching every other ported field in this project.
pub fn build_slope_field(field: &[f32], gw: usize, gh: usize, world: bool) -> Vec<f32> {
    let mut out = vec![0f32; gw * gh];
    out.par_iter_mut().enumerate().for_each(|(i, o)| {
        let (x, y) = (i % gw, i / gw);
        *o = (slope_at(field, gw, gh, world, x, y) * gw as f64) as f32;
    });
    out
}

/// `buildSoilFertility` (reference HTML line 5852): pedological interaction
/// (Jenny 1941) -- climate bell x moisture x lithology-weatherability x
/// slope-shedding x age-development.
pub fn build_soil_fertility(
    lith: &[u8],
    temp: &[f32],
    rain: &[f32],
    slope_n: &[f32],
    age: &[f32],
) -> Vec<f32> {
    let n = lith.len();
    let mut out = vec![0f32; n];
    let slope_k = 1.5;
    let t_opt = 18.0;
    let t_var = 600.0;

    out.par_iter_mut().enumerate().for_each(|(i, o)| {
        let w = LITH_WEATHER.get(lith[i] as usize).copied().unwrap_or(0.5);
        let t = temp[i] as f64;
        let t_f = js_exp(-((t - t_opt) * (t - t_opt)) / t_var);
        let m_f = (rain[i] as f64).clamp(0.0, 1.0);
        let sl_f = js_exp(-(slope_n[i] as f64).max(0.0) / slope_k);
        let ti_f = 0.4 + 0.6 * (age[i] as f64).clamp(0.0, 1.0);
        *o = (t_f * m_f * w * sl_f * ti_f).clamp(0.0, 1.0) as f32;
    });
    out
}

/// `chamferDist` (reference HTML line 7423). One implementation, in
/// `cartalith-terrain::infer`, where the tectonic-inversion pass
/// (`stampVolcanicArcs`) needed the same transform this file was already
/// carrying privately -- rather than a second copy that could drift.
use cartalith_terrain::infer::chamfer_dist;

/// `buildWaterAccess` (reference HTML line 5866): exponential distance
/// decay from rivers + coast (pre-industrial gathering radius). `flow_thresh`
/// is the caller-supplied `riverFlowThresh()` value (`cartalith_hydrology::
/// river_flow_thresh`) -- threaded explicitly rather than recomputed here,
/// matching this port's existing convention of passing former-globals in.
///
/// `wrap` (RX-07): the distance runs across the seam of a whole-world map. The reference does not; its golden
/// tests pass `false`, the app its own `world`.
pub fn build_water_access(
    flow: &[f32],
    field: &[f32],
    gw: usize,
    gh: usize,
    sea: f64,
    flow_thresh: f64,
    wrap: bool,
) -> Vec<f32> {
    let n = gw * gh;
    let lam = (gw as f64 / 64.0).max(3.0);
    let mut src = vec![0u8; n];
    src.par_iter_mut().enumerate().for_each(|(i, s)| {
        if (field[i] as f64) < sea || (flow[i] as f64) > flow_thresh {
            *s = 1;
        }
    });
    let d = chamfer_dist(&src, gw, gh, wrap);
    let mut out = vec![0f32; n];
    out.par_iter_mut().enumerate().for_each(|(i, o)| {
        *o = if (field[i] as f64) < sea {
            1.0
        } else {
            js_exp(-(d[i] as f64) / lam).clamp(0.0, 1.0) as f32
        };
    });
    out
}

/// The three milestone-1 affordance fields, computed in the reference's own
/// dependency order (`currentLithology()` -> `currentSoil()` ->
/// `currentWaterAccess()`).
pub struct AffordanceFields {
    pub lithology: Vec<u8>,
    pub soil_fertility: Vec<f32>,
    pub water_access: Vec<f32>,
}

/// Computes all three fields from an already-generated `WorldState`.
/// `world`/`map_width_km` are `WorldParams` fields the caller already has
/// (not stored on `WorldState` itself) -- threaded explicitly rather than
/// duplicated onto `WorldState`.
pub fn compute_affordance_fields(
    state: &WorldState,
    gw: usize,
    gh: usize,
    world: bool,
    map_width_km: f64,
) -> AffordanceFields {
    let lithology = build_lithology(
        &state.field,
        &state.age_field,
        &state.volcanic_field,
        &state.crust_field,
        &state.resistance_field,
        &state.rainfall,
        state.sea_level,
    );

    let slope_field = build_slope_field(&state.field, gw, gh, world);
    let soil_fertility = build_soil_fertility(
        &lithology,
        &state.temperature,
        &state.rainfall,
        &slope_field,
        &state.age_field,
    );

    let flow_thresh = cartalith_hydrology::river_flow_thresh(gw, gh, gw, map_width_km);
    let water_access = build_water_access(
        &state.flow_discharge,
        &state.field,
        gw,
        gh,
        state.sea_level,
        flow_thresh,
        false, // only the golden tests call this function, and the reference does not wrap (RX-07)
    );

    AffordanceFields {
        lithology,
        soil_fertility,
        water_access,
    }
}

/// `buildWaterBodies` output (reference HTML line 5753): per-cell
/// classification (0 land, 1 ocean, 2 lake) plus the pooled fill-level
/// raster (`fillOut`/`_lakeFill` in the reference) -- not consumed by this
/// milestone, kept for later milestones' renderers per `PHASE2_SCOPE.md`.
///
/// **`basin` / `basin_outlet` (additive, `LAKE_FILL_RESEARCH.md` Part 3 row
/// "Return spill point / outlet / basin id", shortlist item 3).** They record
/// what the priority flood already knew and used to discard. They change no
/// other field: `classification` and `fill_level` are byte-identical to what
/// they were before these two existed. `basin` is read by
/// [`apply_lake_area_floor`] (Ruling CC); `basin_outlet` is read by nothing
/// yet.
///
/// *Definition.* The flood visits each cell exactly once, from the popped
/// cell that reached it first (its *releaser*). A cell is a **pool cell** when
/// that visit had to **raise** it (`wb_visit`'s `filled <= cur` branch, which
/// lifts it to `releaser_level + EPS`). Pool cells are exactly the cells where
/// `fill_level > field`, except for a field value so large that `EPS = 1e-6`
/// vanishes in `f32` (about 8 and up; this port's fields are normalised to
/// roughly 0..1). A pool cell joins its releaser's basin when the releaser is
/// itself a pool cell; otherwise it opens a new basin whose **outlet is the
/// releaser**, the first not-raised cell the flood popped before spilling
/// into the depression. Ids are therefore dense from 1, in the order the
/// flood discovered the basins.
///
/// Ocean cells and border cells are flood seeds, never raised, so they are
/// never in a basin. Below-sea lake components are pools like any other.
/// Flat ground is raised one `EPS` step at a time, so **micro-pools of depth
/// of order `EPS` are basins too**: a consumer that wants real lakes must
/// still apply [`LAKE_DEPTH`] and [`LAKE_RAIN`], as `classification` does.
///
/// **One depression can carry several ids** (measured 2026-10-11, seed 483920
/// at 2048: 510 of 7 114 raised components hold more than one id), because
/// `wb_visit` opens a new id for every raised neighbour of a non-raised spill
/// cell. A consumer must join ids by adjacency before treating an id as a
/// depression (`cartalith-godot`'s `tests/params_it/lake_candidates_harness.rs` and
/// [`apply_lake_area_floor`] do).
#[derive(Clone)]
pub struct WaterBodies {
    pub classification: Vec<u8>,
    /// **Playa mask** (Ruling ET follow-up, 2026-11-12), `gw * gh` long when
    /// present: `1` on a cell that is a lake under the pre-balance rule (the
    /// flood with Ruling CC's floor) and dry land under the lake water balance
    /// -- the floor of a basin the balance emptied. **Empty means "no playa
    /// information"** (the balance is off, or this value was not built by
    /// `render::water_bodies_floored_balanced`), never "no playa": a consumer
    /// length-checks before reading. Render and trade read it; it never moves
    /// `classification`, so every lake consumer keeps its meaning.
    pub playa: Vec<u8>,
    pub fill_level: Vec<f32>,
    /// Per-cell basin id, `gw * gh` long. **`0` means "no basin"** (the cell
    /// was not raised by the flood); real ids start at `1`, so `0` can never
    /// be mistaken for a basin. See the struct doc for the definition.
    pub basin: Vec<u32>,
    /// Per-basin outlet cell index, indexed by `basin id - 1`, so
    /// `basin_outlet.len()` is the number of basins. The outlet is the
    /// not-raised cell the flood spilled out of into the basin, so
    /// `fill_level[outlet]` is the basin's spill height; every cell of the
    /// basin sits at least one `EPS` step above that.
    /// No basin has "no outlet", so no sentinel value is needed.
    pub basin_outlet: Vec<usize>,
}

/// Binary min-heap backing the priority-flood fill below, hand-ported to
/// match the reference's own array-based heap (line ~5786) index-for-index
/// and comparison-for-comparison -- `PROVENANCE.md` flags this exact
/// algorithm as "hand-port, carefully: equal-priority pop order decides
/// the fill tie-break and therefore lake shape." `std::collections::
/// BinaryHeap` (or any other heap) is not a safe substitute here: two
/// cells can genuinely tie on priority (before either is EPS-raised), and
/// tie-break order is decided by this exact sift-up/-down shape, not by
/// the priority values alone.
///
/// Priorities are `f32` (matching the reference's `Float32Array`-backed
/// `p`) -- every priority a caller pushes must already be truncated to
/// `f32` the same way the reference's `filled` (also `Float32Array`)
/// truncates on every store.
struct MinHeap {
    p: Vec<f32>,
    v: Vec<usize>,
}

impl MinHeap {
    /// An empty heap whose two parallel vectors each reserve `cap` entries. `cap` is
    /// only a capacity hint (the heap still grows past it); the water-body flood
    /// passes the cell count `n` so the pushes never reallocate.
    fn with_capacity(cap: usize) -> Self {
        MinHeap {
            p: Vec::with_capacity(cap),
            v: Vec::with_capacity(cap),
        }
    }

    /// Number of queued entries (the length of the priority vector).
    fn size(&self) -> usize {
        self.p.len()
    }

    /// Sift-up break condition is `p[parent] <= p[child]` (non-strict) --
    /// reference line: `if(p[pa]<=p[i])break;`.
    fn push(&mut self, pr: f32, va: usize) {
        self.p.push(pr);
        self.v.push(va);
        let mut i = self.p.len() - 1;
        while i > 0 {
            let pa = (i - 1) / 2;
            if self.p[pa] <= self.p[i] {
                break;
            }
            self.p.swap(pa, i);
            self.v.swap(pa, i);
            i = pa;
        }
    }

    /// Sift-down child selection is strict `<` -- reference lines:
    /// `if(l<m&&p[l]<p[s])s=l; if(r<m&&p[r]<p[s])s=r;`.
    fn pop(&mut self) -> usize {
        let rv = self.v[0];
        let last = self.p.len() - 1;
        if last > 0 {
            self.p[0] = self.p[last];
            self.v[0] = self.v[last];
        }
        self.p.pop();
        self.v.pop();
        let m = self.p.len();
        let mut i = 0usize;
        loop {
            let l = 2 * i + 1;
            let r = 2 * i + 2;
            let mut s = i;
            if l < m && self.p[l] < self.p[s] {
                s = l;
            }
            if r < m && self.p[r] < self.p[s] {
                s = r;
            }
            if s == i {
                break;
            }
            self.p.swap(s, i);
            self.v.swap(s, i);
            i = s;
        }
        rv
    }
}

/// Queues border cell `i` at its current `filled` level, once. The `done` flag
/// is set as it is queued, so a cell reached by two border sweeps (a corner) is
/// pushed a single time; the pop order, and therefore the lake shape, depends on
/// that. Used only by `build_water_bodies`'s border seeding.
fn wb_seed(i: usize, filled: &[f32], done: &mut [bool], heap: &mut MinHeap) {
    if !done[i] {
        done[i] = true;
        heap.push(filled[i], i);
    }
}

/// Reference line 5801-5802's `visit` closure. `cur` is threaded explicitly
/// (the reference's own v1.87 hoist, already the convention this port's
/// hydrology/terrain flood-style code follows -- an explicit parameter
/// instead of a closure recreated per neighbour).
///
/// `from` is the popped cell this neighbour is reached from (its releaser);
/// `basin` / `basin_outlet` are the additive [`WaterBodies::basin`] records,
/// written only when this visit raises the neighbour. They never feed back
/// into `filled`, `done` or the heap, so the flood's behaviour is unchanged.
#[allow(clippy::too_many_arguments)]
fn wb_visit(
    nx: isize,
    ny: isize,
    cur: f64,
    from: usize,
    gw: isize,
    gh: isize,
    world: bool,
    filled: &mut [f32],
    done: &mut [bool],
    heap: &mut MinHeap,
    basin: &mut [u32],
    basin_outlet: &mut Vec<usize>,
) {
    let nx = if world {
        cartalith_jsmath::wrap_index(nx as i64, gw as i64) as isize
    } else {
        if nx < 0 || nx >= gw {
            return;
        }
        nx
    };
    if ny < 0 || ny >= gh {
        return;
    }
    let j = (ny * gw + nx) as usize;
    if done[j] {
        return;
    }
    done[j] = true;
    /// Reference line 5797 (`EPS=1e-6`, the `visit` closure): the amount a flooded
    /// cell is lifted above the level it is reached from when it would otherwise sit
    /// at or below it, so a flat basin keeps a defined fill order. The value is the
    /// reference's own.
    const EPS: f64 = 1e-6;
    if (filled[j] as f64) <= cur {
        filled[j] = (cur + EPS) as f32;
        // Raised: `j` is a pool cell. Join the releaser's basin if it is one;
        // else `from` is the spill cell and `j` opens a new basin (ids from 1).
        if basin[from] != 0 {
            basin[j] = basin[from];
        } else {
            basin_outlet.push(from);
            basin[j] = basin_outlet.len() as u32;
        }
    }
    heap.push(filled[j], j);
}

/// Reference line ~5764's `nb` closure (connected-components flood fill,
/// distinct from `wb_visit`'s priority-flood one -- same neighbour-offset
/// shape, different guard: below-sea-and-unlabelled instead of not-yet-done).
#[allow(clippy::too_many_arguments)]
fn cc_visit(
    nx: isize,
    ny: isize,
    gw: isize,
    gh: isize,
    world: bool,
    sea: f64,
    field: &[f32],
    lab: &mut [i32],
    comp: i32,
    stack: &mut Vec<usize>,
) {
    let nx = if world {
        cartalith_jsmath::wrap_index(nx as i64, gw as i64) as isize
    } else {
        if nx < 0 || nx >= gw {
            return;
        }
        nx
    };
    if ny < 0 || ny >= gh {
        return;
    }
    let j = (ny * gw + nx) as usize;
    if lab[j] < 0 && (field[j] as f64) < sea {
        lab[j] = comp;
        stack.push(j);
    }
}

/// The reference's own (and Ruling T's restored, and Ruling Q's fallback)
/// size-primary tie-break: the largest below-sea connected component, first
/// index wins ties. Matches the pre-Ruling-Q Rust body of
/// [`build_water_bodies`] (`git show c6de2a2:crates/cartalith-civ/src/lib.rs`)
/// exactly -- `sz > best_size` with a `0` floor behaves identically to that
/// version's `sz as i64 > best` with a `-1` floor, since every component
/// has at least one cell.
fn largest_component(sizes: &[usize]) -> Option<usize> {
    let mut best_idx: Option<usize> = None;
    let mut best_size: usize = 0;
    for (c, &sz) in sizes.iter().enumerate() {
        if sz > best_size {
            best_size = sz;
            best_idx = Some(c);
        }
    }
    best_idx
}

/// The pooled depth past which [`build_water_bodies`]' priority-flood pass
/// makes an above-sea cell a lake: `fill_level - field > LAKE_DEPTH` (with
/// the rainfall gate). The reference's own `lakeDepth` (`buildWaterBodies`),
/// unchanged -- a name, not a new value, so the drawn shoreline
/// (`cartalith_godot::render::shore_depth`) contours the same surface this
/// classification thresholds, `fill_level - LAKE_DEPTH`. Must never be
/// changed for a drawing reason: it moves the `buildWaterBodies` goldens.
pub const LAKE_DEPTH: f64 = 0.004;

/// The rainfall below which [`build_water_bodies`] leaves a pooled
/// above-sea cell dry: lake only where `rain >= LAKE_RAIN`. The reference's
/// own `lakeRain` gate, unchanged -- named so the drawn shoreline
/// (`cartalith_godot::render::shore_margins`) cuts a lake off where this
/// classification does, along the rainfall's own contour. Must never be
/// changed for a drawing reason: it moves the `buildWaterBodies` goldens.
pub const LAKE_RAIN: f64 = 0.22;

/// `buildWaterBodies` (reference HTML line 5753 for the raster's presence
/// and shape). For a **bounded** map (`world == false`) the reference's own
/// SIZE-PRIMARY ocean/lake rule is REPLACED by a TOPOLOGY-PRIMARY one, per
/// `LARGE_ITEM_RULINGS.md`'s Ruling Q (2026-09-21) and its source,
/// `HYDROLOGY_CLASSIFICATION_RESEARCH.md` (owner-supplied, imported verbatim
/// 2026-09-08). **This is a deliberate divergence from the reference, not a
/// straight port** -- the reference itself calls the largest connected
/// below-sea component the ocean and every other one a lake, which the
/// research paper's whole argument is against (§1: "surface area must not
/// be the primary determinant").
///
/// **A `world == true` (toroidal, X-wrapped) map is special-cased back to
/// the reference's original SIZE-PRIMARY rule, per `LARGE_ITEM_RULINGS.md`'s
/// Ruling T (2026-09-21).** Ruling Q's own agent flagged rather than
/// silently decided this: the boundary-touching argument is about a
/// component that "may continue outside" the generated region, and on a
/// wrapped map X has no real edge to continue past in the first place --
/// `HYDROLOGY_CLASSIFICATION_RESEARCH.md` never addresses wrapped-world
/// topology at all. The owner ruled the argument does not transfer, so a
/// wrapped map keeps the exact pre-Ruling-Q rule below; only a bounded map
/// uses Ruling Q's rule. The two rules:
///
/// **Bounded (`world == false`), Ruling Q -- restated from the research's
/// own §8/§11** (a below-sea component that reaches the generated region's
/// real edge "may continue outside... should not automatically be
/// classified as a lake" -- PRESUMED marine, not confirmed enclosed):
///
/// - A below-sea connected component that touches the grid's real boundary
///   (an X edge counts, `!world` always holding here; a Y edge always
///   counts too -- the same edge test [`water_body_topology`] uses) becomes
///   OCEAN (`1`), **regardless of size**. Two disconnected below-sea
///   components can both be boundary-touching and both become ocean -- the
///   research's own point that multiple marine basins can coexist with the
///   world ocean.
/// - A below-sea component that touches no real boundary is fully enclosed
///   within the generated region, so nothing outside the map can be feeding
///   or draining it: it becomes LAKE (`2`) unconditionally, however large
///   (the research's `ENDOREIC` case, §6/§7 -- "a water body occupying one
///   third of the generated world may still be a lake").
/// - **Fallback, disclosed rather than silent:** if NO below-sea component
///   touches a real boundary at all (an entirely interior below-sea
///   system -- a landlocked bounded map), there is no topological signal
///   left to pick an ocean from. The research argues against size as the
///   PRIMARY signal; it does not forbid using it as a last-resort tiebreak
///   when no better signal exists, and leaving the whole map with zero
///   ocean cells would be a far larger behaviour change than this
///   reclassification and is not required by anything in the research. So
///   the largest below-sea component is chosen ocean in this case only --
///   the reference's old rule, kept as the degenerate fallback rather than
///   removed outright.
///
/// **Wrapped (`world == true`), Ruling T -- the reference's original rule,
/// restored bit-for-bit** (the pre-Ruling-Q Rust body, `git show
/// c6de2a2:crates/cartalith-civ/src/lib.rs`): the single largest below-sea
/// connected component is OCEAN (`1`), first index wins ties; every other
/// below-sea component is LAKE (`2`), whatever its size and whatever it
/// touches. No boundary test runs for this branch at all -- a wrapped map's
/// only real edges are its poles, and a below-sea polar component that is
/// not the largest is a LAKE under this rule, same as it was before Ruling
/// Q existed.
///
/// Above-sea depressions a priority-flood fill pools past `lakeDepth`
/// (gated on local rainfall) are untouched by this reclassification: they
/// were never part of the largest-wins rule to begin with (a separate pass,
/// always lake) and the research's `ENDOREIC`/closed-basin framing already
/// describes them correctly.
///
/// `geo` (per-cell sea-level offset/geoid) does not exist in this port yet
/// -- treated as always-absent, matching the reference's own
/// `geo ? geo[i] : 0` null guard (`hE(i) = fld[i]` here, unconditionally).
/// `forceLake` (user-painted lakes) is not a parameter here. It was
/// originally omitted outright -- "no painting UI exists in this port, so it
/// would be an always-false input with no caller ever setting it",
/// `PHASE2_SCOPE.md`'s guidance against half-porting a feature nothing
/// calls. `UNIFIED_TOOL_PLAN.md` milestone C built the producer (the Lake
/// stamp's commit hook), so it now ships as the post-pass
/// [`apply_force_lake`] -- bit-equivalent, because `force` is the last
/// mutation the reference makes to `out`, and it leaves this signature and
/// every caller alone.
///
/// **Precondition: every height is a finite number** (H-02, Ruling LC item
/// 18). The flood orders cells by height in a heap, and a NaN has no order:
/// two correct heaps may then pop in different orders and draw different
/// lakes. An infinity is not a height either (`filled - field` would be NaN).
/// Debug builds assert it at entry. A release build does not check, and its
/// behaviour is defined: it ends without a panic, a NaN cell is classed land
/// (`0`: every comparison with it is false), and lakes elsewhere may differ
/// from those of the sound field. Making a damaged height map sound is the
/// caller's job, before this call, never this function's: it must not replace
/// a height with a plausible value.
pub fn build_water_bodies(
    field: &[f32],
    gw: usize,
    gh: usize,
    sea: f64,
    world: bool,
    rain: Option<&[f32]>,
) -> WaterBodies {
    let n = gw * gh;
    debug_assert!(field.iter().all(|h| h.is_finite()), "build_water_bodies: every height must be a finite number (repair the field first)");
    let gw_i = gw as isize;
    let gh_i = gh as isize;
    let mut out = vec![0u8; n];

    // ---- connected components of below-sea water ----
    let mut lab = vec![-1i32; n];
    let mut comp: i32 = 0;
    let mut sizes: Vec<usize> = Vec::new();
    // Per-component: does any cell touch the grid's real boundary? Same
    // world-aware edge test [`water_body_topology`] uses on the raster
    // afterwards (X counts only when `!world`; Y always counts) -- computed
    // here, on the raw below-sea mask, because the ocean/lake decision this
    // pass makes now DEPENDS on it (Ruling Q, see this function's own doc
    // comment above).
    let mut touches_boundary: Vec<bool> = Vec::new();
    let mut stack: Vec<usize> = Vec::new();

    for s in 0..n {
        if lab[s] >= 0 || (field[s] as f64) >= sea {
            continue;
        }
        lab[s] = comp;
        stack.clear();
        stack.push(s);
        let mut cnt = 0usize;
        let mut touches = false;
        while let Some(i) = stack.pop() {
            cnt += 1;
            let x = (i % gw) as isize;
            let y = (i / gw) as isize;
            if (!world && (x == 0 || x == gw_i - 1)) || y == 0 || y == gh_i - 1 {
                touches = true;
            }
            cc_visit(
                x - 1,
                y,
                gw_i,
                gh_i,
                world,
                sea,
                field,
                &mut lab,
                comp,
                &mut stack,
            );
            cc_visit(
                x + 1,
                y,
                gw_i,
                gh_i,
                world,
                sea,
                field,
                &mut lab,
                comp,
                &mut stack,
            );
            cc_visit(
                x,
                y - 1,
                gw_i,
                gh_i,
                world,
                sea,
                field,
                &mut lab,
                comp,
                &mut stack,
            );
            cc_visit(
                x,
                y + 1,
                gw_i,
                gh_i,
                world,
                sea,
                field,
                &mut lab,
                comp,
                &mut stack,
            );
        }
        sizes.push(cnt);
        touches_boundary.push(touches);
        comp += 1;
    }

    // Ocean-component selection: branches on `world` per Ruling T. See this
    // function's doc comment for the full reasoning and citations.
    let mut is_ocean_comp = vec![false; sizes.len()];
    if world {
        // Ruling T (2026-09-21): a wrapped map has no real X edge for the
        // boundary-touching argument to apply to, so it keeps the
        // pre-Ruling-Q rule unconditionally -- the single largest below-sea
        // component is ocean, whatever it touches.
        if let Some(c) = largest_component(&sizes) {
            is_ocean_comp[c] = true;
        }
    } else {
        // Ruling Q (2026-09-21): every boundary-touching component is
        // ocean, regardless of size. Only when NONE touch the boundary --
        // no topological signal available at all -- fall back to the
        // reference's old largest-component rule, so the map is never left
        // with zero ocean cells.
        is_ocean_comp = touches_boundary.clone();
        if !is_ocean_comp.iter().any(|&t| t) {
            if let Some(c) = largest_component(&sizes) {
                is_ocean_comp[c] = true;
            }
        }
    }
    for i in 0..n {
        if (field[i] as f64) < sea {
            out[i] = if is_ocean_comp[lab[i] as usize] { 1 } else { 2 };
        }
    }

    // ---- above-sea depression lakes via priority-flood fill ----
    let mut filled: Vec<f32> = field.to_vec();
    let mut done = vec![false; n];
    let mut heap = MinHeap::with_capacity(n);
    // Additive basin records (see `WaterBodies::basin`); `0` = no basin.
    let mut basin = vec![0u32; n];
    let mut basin_outlet: Vec<usize> = Vec::new();

    for x in 0..gw {
        wb_seed(x, &filled, &mut done, &mut heap);
        wb_seed((gh - 1) * gw + x, &filled, &mut done, &mut heap);
    }
    if !world {
        for y in 0..gh {
            wb_seed(y * gw, &filled, &mut done, &mut heap);
            wb_seed(y * gw + gw - 1, &filled, &mut done, &mut heap);
        }
    }
    for (i, &o) in out.iter().enumerate() {
        if o == 1 {
            wb_seed(i, &filled, &mut done, &mut heap);
        }
    }

    while heap.size() > 0 {
        let i = heap.pop();
        let x = (i % gw) as isize;
        let y = (i / gw) as isize;
        let cur = filled[i] as f64;
        wb_visit(
            x - 1,
            y,
            cur,
            i,
            gw_i,
            gh_i,
            world,
            &mut filled,
            &mut done,
            &mut heap,
            &mut basin,
            &mut basin_outlet,
        );
        wb_visit(
            x + 1,
            y,
            cur,
            i,
            gw_i,
            gh_i,
            world,
            &mut filled,
            &mut done,
            &mut heap,
            &mut basin,
            &mut basin_outlet,
        );
        wb_visit(
            x,
            y - 1,
            cur,
            i,
            gw_i,
            gh_i,
            world,
            &mut filled,
            &mut done,
            &mut heap,
            &mut basin,
            &mut basin_outlet,
        );
        wb_visit(
            x,
            y + 1,
            cur,
            i,
            gw_i,
            gh_i,
            world,
            &mut filled,
            &mut done,
            &mut heap,
            &mut basin,
            &mut basin_outlet,
        );
    }

    let lake_depth = LAKE_DEPTH;
    let lake_rain = LAKE_RAIN;
    for i in 0..n {
        if out[i] == 0 {
            let depth = filled[i] as f64 - field[i] as f64;
            if depth > lake_depth {
                let rain_ok = match rain {
                    Some(r) => (r[i] as f64) >= lake_rain,
                    None => true,
                };
                if rain_ok {
                    out[i] = 2;
                }
            }
        }
    }

    WaterBodies {
        classification: out,
        playa: Vec::new(),
        fill_level: filled,
        basin,
        basin_outlet,
    }
}

/// A single connected water body's topology, derived from
/// [`WaterBodies::classification`] without moving a single classified cell.
///
/// `OUTSTANDING_WORK.md` §2.3 named this `HYDROLOGY_CLASSIFICATION_RESEARCH.md`'s
/// own "cheapest honest first step" when it was built (commit `c6de2a2`):
/// the paper's central argument is that a water body's classification
/// should describe its physical relationship to the world's hydrological
/// system, not merely its size, and at the time [`build_water_bodies`] was
/// still size-primary (largest below-sea component wins the ocean label).
/// **`LARGE_ITEM_RULINGS.md`'s Ruling Q (2026-09-21) has since moved
/// [`build_water_bodies`] onto a topology-primary rule for a bounded map,
/// and Ruling T (2026-09-21) special-cases a `world`-wrapped one back to
/// the original size-primary rule** (see that function's own doc comment
/// for both) -- this function's own body is unchanged either time (still a
/// read-only re-derivation of the raster's own output, still never moving a
/// classified cell, still indifferent to which rule chose `kind`), but the
/// facts it restates now describe whichever rule [`build_water_bodies`]
/// applied for that map's own `world` flag, because `kind` itself can mean
/// a different thing depending on it.
///
/// Only the two facts this port can establish without a river/flow network
/// crossing this crate's boundary are computed: whether a body IS the ocean
/// (`ocean_connected`, restating [`build_water_bodies`]'s own `kind == 1`
/// as a fact about the body rather than inferred from its value each
/// time), and whether it touches the generated region's own edge
/// (`map_boundary_contact`) -- the paper's §8 "the water may continue
/// outside the generated region" case, which today's raster has no
/// representation for at all. `inflow_count`/`outflow_count`/`salinity`
/// from the paper's §9 `WaterBody` record are deliberately not attempted
/// here: they need a channel network this crate does not carry into this
/// function, and inventing a value for them would be exactly what
/// `MISTAKES.md`'s "never encode 'no value' as a plausible value" rule
/// forbids.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WaterBodyTopology {
    /// This body's [`WaterBodies::classification`] value: `1` (ocean) or
    /// `2` (lake). Never `0` -- land cells are not water bodies.
    pub kind: u8,
    /// Cells belonging to this connected component.
    pub cell_count: usize,
    /// `true` for every body carrying `kind == 1` -- the raster's own
    /// definition of "ocean", restated as a per-body fact so a caller need
    /// not compare `kind` itself. What decides `kind == 1` depends on the
    /// map's own `world` flag ([`build_water_bodies`]'s own doc comment has
    /// the full rule): on a **bounded** map (Ruling Q) it is any below-sea
    /// component touching the grid's real boundary, or the largest below-sea
    /// component when none do -- **can be `true` for more than one body at
    /// once**, since two disconnected below-sea components can both touch
    /// the boundary (two separate marine basins). On a **wrapped**
    /// (`world == true`) map (Ruling T) it is the single largest below-sea
    /// component only, exactly the reference's own pre-Ruling-Q rule --
    /// `true` for at most one body. Always `false` for a lake, by the
    /// raster's own construction, on either map kind.
    pub ocean_connected: bool,
    /// `true` if any cell of this body sits on an edge the grid does not
    /// wrap. `world` only wraps in X (matching [`build_water_bodies`]'s own
    /// `cc_visit`/`wb_visit` adjacency), so `x == 0`/`x == gw - 1` count
    /// only when `world` is `false`, while `y == 0`/`y == gh - 1` always
    /// count -- a toroidal *world* map still has real poles.
    pub map_boundary_contact: bool,
    /// Derived from the two facts above. See [`WaterBodyBasin`]'s own doc
    /// comment for what each state does and does not claim.
    pub basin_type: WaterBodyBasin,
}

/// A conservative subset of `HYDROLOGY_CLASSIFICATION_RESEARCH.md` §9's
/// recommended states (`OCEAN`, `SEA`, `INLAND_LAKE`, `ENDOREIC_LAKE`,
/// `MARINE_BASIN`, `MAP_BOUNDED_WATER`, `UNKNOWN` -- the paper's own
/// spelling, "ENDOREIC" rather than the dictionary "endorheic", kept
/// verbatim so a search for the paper's term finds this). Only the three
/// states this port can actually tell apart today are represented; `Sea`,
/// `InlandLake`, `MarineBasin` and `Unknown` all need the connection-type
/// and salinity data `WaterBodyTopology`'s own doc comment says this
/// function does not have, and are not guessed at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaterBodyBasin {
    /// `kind == 1`: a below-sea component classified ocean under whichever
    /// rule [`build_water_bodies`] applied for the map's own `world` flag
    /// -- on a bounded map (Ruling Q), normally because it touches the
    /// grid's real boundary (possibly one of several such components), or
    /// the largest below-sea component in the fallback case where none
    /// touch it; on a wrapped map (Ruling T), the single largest below-sea
    /// component unconditionally.
    Ocean,
    /// `kind == 2`, no boundary contact: closed on every side within the
    /// generated region, so nothing outside the map can be feeding or
    /// draining it. The paper's own `ENDOREIC` state (§9's worked example).
    EndoreicLake,
    /// `kind == 2`, touches the map's edge: the paper's §8
    /// `MAP-BOUNDED / UNRESOLVED` case, restated with its §9 record name.
    /// This port cannot tell a genuinely landlocked lake the map happened
    /// to clip from a marine inlet or sea the map edge truncated --
    /// resolvable only by generating past the boundary, which the paper's
    /// own text defers to "when a larger world region becomes available".
    MapBoundedWater,
}

/// Walks [`WaterBodies::classification`] and groups it into connected
/// bodies via the same 4-connectivity and `world` wraparound
/// [`build_water_bodies`] itself uses (`cc_visit`/`wb_visit`), so a body
/// found here is never split or merged differently than the raster's own
/// components. Purely additive: `wb` is read, never written, and no
/// existing caller of [`build_water_bodies`] is touched by adding this.
///
/// Two classes of components already exist per the array's own semantics
/// and both are covered by one flood fill: below-sea components from
/// [`build_water_bodies`]' first pass, and above-sea rain-pooled
/// depressions its priority-flood pass separately marks `2` -- re-deriving
/// topology from the *output* value rather than threading through both
/// internal passes keeps this function correct for either origin without
/// duplicating either algorithm.
pub fn water_body_topology(
    wb: &WaterBodies,
    gw: usize,
    gh: usize,
    world: bool,
) -> Vec<WaterBodyTopology> {
    let n = gw * gh;
    debug_assert_eq!(wb.classification.len(), n);
    let gw_i = gw as isize;
    let gh_i = gh as isize;
    let mut seen = vec![false; n];
    let mut out = Vec::new();
    let mut stack: Vec<usize> = Vec::new();

    for start in 0..n {
        let kind = wb.classification[start];
        if kind == 0 || seen[start] {
            continue;
        }
        seen[start] = true;
        stack.clear();
        stack.push(start);
        let mut cell_count = 0usize;
        let mut touches_boundary = false;
        while let Some(i) = stack.pop() {
            cell_count += 1;
            let x = (i % gw) as isize;
            let y = (i / gw) as isize;
            // `world` only wraps X (`cc_visit`/`wb_visit` fold `nx` modulo
            // `gw` when `world`, but always bound-check `ny` against `gh`
            // regardless of it) -- so an X edge is a real boundary only when
            // `!world`, while a Y edge is always one, wrapped or not.
            if (!world && (x == 0 || x == gw_i - 1)) || y == 0 || y == gh_i - 1 {
                touches_boundary = true;
            }
            for (dx, dy) in [(-1isize, 0isize), (1, 0), (0, -1), (0, 1)] {
                let nx_raw = x + dx;
                let ny = y + dy;
                if ny < 0 || ny >= gh_i {
                    continue;
                }
                let nx = if world {
                    ((nx_raw % gw_i) + gw_i) % gw_i
                } else {
                    if nx_raw < 0 || nx_raw >= gw_i {
                        continue;
                    }
                    nx_raw
                };
                let j = (ny * gw_i + nx) as usize;
                if !seen[j] && wb.classification[j] == kind {
                    seen[j] = true;
                    stack.push(j);
                }
            }
        }
        let ocean_connected = kind == 1;
        let basin_type = if ocean_connected {
            WaterBodyBasin::Ocean
        } else if touches_boundary {
            WaterBodyBasin::MapBoundedWater
        } else {
            WaterBodyBasin::EndoreicLake
        };
        out.push(WaterBodyTopology {
            kind,
            cell_count,
            ocean_connected,
            map_boundary_contact: touches_boundary,
            basin_type,
        });
    }
    out
}

/// `buildWaterBodies`' `opts.forceLake` (reference HTML lines 5808-5809):
/// user-deposited lakes are classified as lakes unconditionally, whether or
/// not their floor ends up below sea level or holds enough rain to pool.
///
/// **[`build_water_bodies`]' doc comment says `force_lake` is "omitted
/// entirely: no painting UI exists in this port, so it would be an
/// always-false input with no caller ever setting it". That reasoning has
/// now expired** -- `UNIFIED_TOOL_PLAN.md` milestone C ports the Lake
/// stamp's commit hook, whose whole output is exactly this array
/// (`cartalith_engine::sculpt_commit::WaterState::lake_mask`). Without this
/// function that output has no consumer and a painted lake would silently
/// not be a lake.
///
/// A separate post-pass rather than a `build_water_bodies` parameter, and
/// that is **bit-equivalent, not an approximation**: in the reference,
/// `force` is applied after the depression-pooling pass and is the last
/// mutation of `out`; the only statement after it writes the independent
/// `fillOut` raster. So folding it in afterwards produces the identical
/// classification, and every existing caller keeps its signature (one of
/// them lives in `cartalith-godot`, which this milestone must not touch).
///
/// `force` shorter than the classification is tolerated the way the
/// reference's own `if(force[i])` on a `Uint8Array` is -- missing entries
/// simply do not force.
pub fn apply_force_lake(classification: &mut [u8], force: &[u8]) {
    for (c, &f) in classification.iter_mut().zip(force.iter()) {
        if f != 0 {
            *c = 2;
        }
    }
}

/// Ruling CC's floor at the reference grid, in cells of pool area: `4`. The
/// owner's number (`LARGE_ITEM_RULINGS.md`, Ruling CC item 1: "a 4-cell floor
/// at the reference size"), chosen from `LAKE_FILL_RESEARCH.md`'s measured
/// comparison: just above the 1-3-cell band B8 counts. Read through
/// [`lake_area_floor_cells`], never directly, so it scales with the grid.
pub const LAKE_AREA_FLOOR_REF_CELLS: f64 = 4.0;

/// The grid [`LAKE_AREA_FLOOR_REF_CELLS`] is stated at: `2048 x 1311`, the
/// harness worlds the owner was shown (`tests/params_it/lake_candidates_harness.rs` in
/// `cartalith-godot`, `gh = round(0.64 * gw)`), which is also the app's
/// default grid.
pub const LAKE_AREA_FLOOR_REF_GRID: (usize, usize) = (2048, 1311);

/// **Ruling CC: the lake basin-area floor for a `gw x gh` grid, in cells.**
///
/// `round(LAKE_AREA_FLOOR_REF_CELLS * (gw * gh) / (2048 * 1311))`, never below
/// `1`. **A labelled judgement**, the coordinating session's reading of the
/// owner's "the floor must scale properly with world size": the ruling fixes
/// 4 cells at the reference grid and says a fixed cell count is wrong; scaling
/// by the grid's CELL COUNT keeps the floor at the same share of the map (a
/// pond the same fraction of the world is removed on a coarse grid and a fine
/// one alike). Scaling by cell count rather than by map width in km is the
/// reading given in the ruling's own text; it is not sourced beyond that.
///
/// Consequence, stated so nobody reads it as a defect: below
/// `0.375 * 2048 * 1311` = 1 006 848 cells (1253 x 802 is under it, 1254 x
/// 803 over it) the rounded floor is `1`, and a 1-cell floor removes nothing
/// ([`apply_lake_area_floor`]'s early return), so small worlds -- 512 x 328
/// and 384 x 246 among them -- keep every lake.
pub fn lake_area_floor_cells(gw: usize, gh: usize) -> usize {
    let (rw, rh) = LAKE_AREA_FLOOR_REF_GRID;
    let share = (gw as f64 * gh as f64) / (rw as f64 * rh as f64);
    ((LAKE_AREA_FLOOR_REF_CELLS * share).round() as usize).max(1)
}

/// What [`apply_lake_area_floor`] did: the floor it applied and how many lake
/// bodies (4-connected `classification == 2` components) and cells it turned
/// back into land. Counts, never a sentinel: `0` removed means the pass ran
/// and found nothing under the floor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LakeFloorReport {
    /// The floor applied, in cells of pool area.
    pub floor: usize,
    /// Lake bodies whose every cell went from lake (`2`) to land (`0`).
    pub lakes_removed: usize,
    /// Cells that went from lake (`2`) to land (`0`).
    pub cells_removed: usize,
}

/// **Ruling CC (owner, 2026-10-11): the lake basin-area floor**, candidate 1
/// of `LAKE_FILL_RESEARCH.md`'s shortlist. A post-pass on
/// [`build_water_bodies`]' output; `build_water_bodies` itself, and so every
/// `golden_parity_*` test against the JS reference, is untouched. This is a
/// deliberate port-only divergence from the reference (`DECISIONS.md` §7p):
/// the reference keeps every pooled pit, and 1-3-cell pits are numerical noise
/// from the erosion and noise stages (`LAKE_FILL_RESEARCH.md` Part 1(f), and
/// B8's 1-3-cell lake count).
///
/// *Unit: a depression.* A 4-connected component of raised cells
/// (`wb.basin != 0`), x wrapping when `world` -- the classifier's own
/// adjacency (`wb_visit`). [`WaterBodies::basin`] ids alone are NOT one id per
/// depression (its doc: one depression can carry several), so ids are joined
/// by adjacency here exactly as `tests/params_it/lake_candidates_harness.rs` (the
/// prototype the owner ruled on) joins them. Diagonal contact does not join
/// two depressions, as it does not join two lake bodies in the classifier.
///
/// *Area:* the depression's count of above-sea lake cells (`classification ==
/// 2 && field >= sea`, `build_water_bodies`' own above/below-sea test).
///
/// *Rule:* every lake body lying wholly above sea and wholly inside a
/// depression whose area is below `floor` is set back to land (`0`). Untouched,
/// always: a body with any cell below sea (a below-sea lake component, Ruling
/// Q/T's pass, with or without pooled cells joined to it); a body any of whose
/// cells is outside a depression (cannot arise from `build_water_bodies`, kept
/// as the conservative answer).
///
/// *What a removed lake looks like afterwards:* `classification` `0`, with
/// `fill_level` and `basin` left as the flood made them. That is exactly the
/// state `build_water_bodies` already leaves a pooled cell its rain gate kept
/// dry (`classification` `0`, `fill_level > field`), so no consumer meets a
/// new kind of cell. Every reader of `fill_level` gates on `classification ==
/// 2` first (`civ_lake_flooded`; `cartalith_godot::render::shore_margins` and
/// `is_lake_pixel`), so a removed lake's fill is read by nothing. `basin`
/// describes the flood, not the lakes, so it does not change either.
///
/// *Order, and forced lakes (Ruling BO; Ruling CC item 2: never removed):*
/// run after `build_water_bodies` and BEFORE [`apply_force_lake`], so every
/// forced cell is a lake whatever this pass did -- the reference's own order,
/// `forceLake` being the last write to the classification. The pass takes no
/// mask on purpose: one LOD path (`cartalith_godot::render::TileFields::new`)
/// classifies before it is handed the mask, so a mask-aware rule would let
/// the tiles and the base map disagree. Stated consequence: painting part of
/// a pool under the floor keeps the painted cells and removes the rest.
///
/// Never adds a lake cell, never touches ocean (`1`), `field`, `fill_level` or
/// `basin`; deterministic (two scans in index order). Writes nothing a save
/// stores beyond the classification the civ layer already stores. A `floor <=
/// 1` removes nothing (every depression holding a lake has area >= 1) and
/// returns at once; so do mismatched lengths (a classification not `gw * gh`
/// long, or a shorter `field`), which no caller produces.
pub fn apply_lake_area_floor(
    wb: &mut WaterBodies,
    field: &[f32],
    gw: usize,
    gh: usize,
    sea: f64,
    world: bool,
    floor: usize,
) -> LakeFloorReport {
    let n = gw * gh;
    let mut rep = LakeFloorReport { floor, lakes_removed: 0, cells_removed: 0 };
    if floor <= 1 || n == 0 || wb.classification.len() != n || wb.basin.len() != n || field.len() < n {
        return rep;
    }
    // 4-neighbours of `i`, x wrapping when `world`: `wb_visit`'s adjacency.
    let nb4 = |i: usize| -> [Option<usize>; 4] {
        let (x, y) = (i % gw, i / gw);
        let left = if x > 0 { Some(i - 1) } else if world { Some(i + gw - 1) } else { None };
        let right = if x + 1 < gw { Some(i + 1) } else if world { Some(i + 1 - gw) } else { None };
        let up = (y > 0).then(|| i - gw);
        let down = (y + 1 < gh).then(|| i + gw);
        [left, right, up, down]
    };
    // Depressions: raised cells joined by adjacency. `0` = no depression;
    // ids from 1, so `0` can never be read as one.
    let mut dep = vec![0u32; n];
    let mut area: Vec<usize> = Vec::new();
    let mut stack: Vec<usize> = Vec::new();
    for s in 0..n {
        if dep[s] != 0 || wb.basin[s] == 0 {
            continue;
        }
        area.push(0);
        let id = area.len() as u32;
        dep[s] = id;
        stack.push(s);
        while let Some(i) = stack.pop() {
            if wb.classification[i] == 2 && (field[i] as f64) >= sea {
                area[id as usize - 1] += 1;
            }
            for j in nb4(i).into_iter().flatten() {
                if dep[j] == 0 && wb.basin[j] != 0 {
                    dep[j] = id;
                    stack.push(j);
                }
            }
        }
    }
    // Lake bodies (4-connected class 2), each judged whole.
    let mut seen = vec![false; n];
    let mut body: Vec<usize> = Vec::new();
    for s in 0..n {
        if seen[s] || wb.classification[s] != 2 {
            continue;
        }
        seen[s] = true;
        body.clear();
        stack.push(s);
        while let Some(i) = stack.pop() {
            body.push(i);
            for j in nb4(i).into_iter().flatten() {
                if !seen[j] && wb.classification[j] == 2 {
                    seen[j] = true;
                    stack.push(j);
                }
            }
        }
        let d = dep[body[0]];
        let removable = d != 0
            && body.iter().all(|&i| dep[i] == d && (field[i] as f64) >= sea)
            && area[d as usize - 1] < floor;
        if removable {
            for &i in &body {
                wb.classification[i] = 0;
            }
            rep.lakes_removed += 1;
            rep.cells_removed += body.len();
        }
    }
    rep
}

/// `BIOME_KEYS` (reference line 6796) -- frozen, append-only. `BIOME_INDEX`
/// (line 6797) maps `ocean -> 0` plus each key to its 1-based position
/// here, so `BIOME_KEYS[i]`'s index constant is `i + 1`. `lake` (index 13)
/// is appended for `buildWaterBodies` overrides only -- `classifyBiome`
/// itself never returns it (reference's own comment, line 6796).
pub const BIOME_KEYS: [&str; 13] = [
    "ice",
    "tundra",
    "boreal",
    "conifer",
    "tempForest",
    "tempRain",
    "grass",
    "shrub",
    "desert",
    "savanna",
    "tropDry",
    "tropWet",
    "lake",
];

/// Index constants matching `BIOME_INDEX` (reference line 6797) --
/// `ocean` is 0 (not a `BIOME_KEYS` entry, added explicitly by the
/// reference's own `BIOME_INDEX` literal).
pub const BIOME_OCEAN: u8 = 0;
/// `BIOME_INDEX` value of the `ice` biome (reference line 6797): its 1-based position in `BIOME_KEYS`.
pub const BIOME_ICE: u8 = 1;
/// `BIOME_INDEX` value of the `tundra` biome (reference line 6797): its 1-based position in `BIOME_KEYS`.
pub const BIOME_TUNDRA: u8 = 2;
/// `BIOME_INDEX` value of the `boreal` biome (reference line 6797): its 1-based position in `BIOME_KEYS`.
pub const BIOME_BOREAL: u8 = 3;
/// `BIOME_INDEX` value of the `conifer` biome (reference line 6797): its 1-based position in `BIOME_KEYS`.
pub const BIOME_CONIFER: u8 = 4;
/// `BIOME_INDEX` value of the `tempForest` biome (reference line 6797): its 1-based position in `BIOME_KEYS`.
pub const BIOME_TEMP_FOREST: u8 = 5;
/// `BIOME_INDEX` value of the `tempRain` biome (reference line 6797): its 1-based position in `BIOME_KEYS`.
pub const BIOME_TEMP_RAIN: u8 = 6;
/// `BIOME_INDEX` value of the `grass` biome (reference line 6797): its 1-based position in `BIOME_KEYS`.
pub const BIOME_GRASS: u8 = 7;
/// `BIOME_INDEX` value of the `shrub` biome (reference line 6797): its 1-based position in `BIOME_KEYS`.
pub const BIOME_SHRUB: u8 = 8;
/// `BIOME_INDEX` value of the `desert` biome (reference line 6797): its 1-based position in `BIOME_KEYS`.
pub const BIOME_DESERT: u8 = 9;
/// `BIOME_INDEX` value of the `savanna` biome (reference line 6797): its 1-based position in `BIOME_KEYS`.
pub const BIOME_SAVANNA: u8 = 10;
/// `BIOME_INDEX` value of the `tropDry` biome (reference line 6797): its 1-based position in `BIOME_KEYS`.
pub const BIOME_TROP_DRY: u8 = 11;
/// `BIOME_INDEX` value of the `tropWet` biome (reference line 6797): its 1-based position in `BIOME_KEYS`.
pub const BIOME_TROP_WET: u8 = 12;
/// `BIOME_INDEX` value of `lake`, the 13th key. `classify_biome` never returns it;
/// only the water-body overrides in `build_biome_raster` write it.
pub const BIOME_LAKE: u8 = 13;

/// `classifyBiome` (reference HTML line 5736): pure temperature/moisture ->
/// one of 12 climate-biome categories. Returns the `BIOME_INDEX` value
/// directly (never `BIOME_OCEAN`/`BIOME_LAKE` -- those are
/// `buildBiomeRaster`'s own water-body overrides, matching the reference's
/// own comment that this function never returns `'lake'`).
///
/// Threshold order matters and is preserved exactly: each `if` only
/// fires when every earlier one has already failed, so e.g. the `t<12`
/// bracket's `m<0.30` check only ever sees moisture that already cleared
/// the `t<5` bracket above it.
pub fn classify_biome(t: f64, m: f64) -> u8 {
    if t < -7.0 {
        return BIOME_ICE;
    }
    if t < 0.0 {
        return BIOME_TUNDRA;
    }
    if t < 5.0 {
        return if m < 0.20 { BIOME_TUNDRA } else { BIOME_BOREAL };
    }
    if t < 12.0 {
        if m < 0.30 {
            return BIOME_GRASS;
        }
        if m < 0.60 {
            return BIOME_CONIFER;
        }
        return BIOME_TEMP_RAIN;
    }
    if t < 20.0 {
        if m < 0.12 {
            return BIOME_DESERT;
        }
        if m < 0.28 {
            return BIOME_SHRUB;
        }
        if m < 0.55 {
            return BIOME_TEMP_FOREST;
        }
        return BIOME_TEMP_RAIN;
    }
    if m < 0.12 {
        return BIOME_DESERT;
    }
    if m < 0.30 {
        return BIOME_SAVANNA;
    }
    if m < 0.55 {
        return BIOME_TROP_DRY;
    }
    BIOME_TROP_WET
}

/// `buildBiomeRaster` (reference HTML line 6798): per-cell biome
/// classification, with `buildWaterBodies`' classification overriding
/// climate for water cells (ocean -> `BIOME_OCEAN`, lake -> `BIOME_LAKE`,
/// land -> `classify_biome(temp, rain)`).
///
/// The reference caches this (`_biomeRaster`) since it's re-read many
/// times per render; this port leaves caching to the caller (matching
/// this crate's existing pure-function convention -- `compute_
/// affordance_fields` doesn't cache either).
pub fn build_biome_raster(water_bodies: &[u8], temp: &[f32], rain: &[f32]) -> Vec<u8> {
    let n = water_bodies.len();
    let mut out = vec![0u8; n];
    out.par_iter_mut().enumerate().for_each(|(i, o)| {
        *o = match water_bodies[i] {
            1 => BIOME_OCEAN,
            2 => BIOME_LAKE,
            _ => classify_biome(temp[i] as f64, rain[i] as f64),
        };
    });
    out
}

/// `BIOME_DENSITY_RESIDUAL` (reference line 6192): disease/climate-friction
/// correction on carrying capacity, indexed to `BIOME_KEYS` order via
/// `biome_idx - 1`. `tropWet` (index 11) is the lowest non-ocean entry --
/// the reference's own "rainforest paradox" comment (pathogen suppression,
/// Tallavaara 2018).
pub const BIOME_DENSITY_RESIDUAL: [f64; 13] = [
    0.60, 0.65, 0.85, 0.85, 1.00, 0.90, 0.90, 0.95, 0.55, 0.80, 0.75, 0.55, 0.00,
];

/// `biomeDensityResidual` (reference line 6193).
pub fn biome_density_residual(biome_idx: u8) -> f64 {
    if biome_idx == 0 {
        return 0.0;
    }
    BIOME_DENSITY_RESIDUAL
        .get((biome_idx - 1) as usize)
        .copied()
        .unwrap_or(0.9)
}

/// `BIOME_INTENSIFY_ELIGIBLE` (reference line 6198): how transformative
/// irrigation/wetland farming was per biome, same `BIOME_KEYS` indexing.
pub const BIOME_INTENSIFY_ELIGIBLE: [f64; 13] = [
    0.10, 0.10, 0.20, 0.20, 0.30, 0.30, 0.50, 0.40, 1.00, 0.50, 0.60, 0.90, 0.00,
];

/// `biomeIntensifyEligible` (reference line 6199).
pub fn biome_intensify_eligible(biome_idx: u8) -> f64 {
    if biome_idx == 0 {
        return 0.0;
    }
    BIOME_INTENSIFY_ELIGIBLE
        .get((biome_idx - 1) as usize)
        .copied()
        .unwrap_or(0.3)
}

/// `WETLAND_DENSITY_RESIDUAL`/`WETLAND_INTENSIFY_ELIGIBLE` (reference lines
/// 6208-6209): between grass and tropWet on the density axis (productive
/// but disease/flood friction); near the top on the intensify axis (managed
/// wetlands/rice are the historical intensification story).
pub const WETLAND_DENSITY_RESIDUAL: f64 = 0.70;
/// Reference line 6209: a wetland's intensify-eligibility, near the top of that
/// axis (managed wetlands/rice). The value is the reference's own.
pub const WETLAND_INTENSIFY_ELIGIBLE: f64 = 0.95;

/// `buildWetlandMask` (reference HTML line 6839): the same moisture (>0.62)
/// and low-elevation (<0.18) and flat (slope<1.0) condition `buildCartBiome`
/// uses for its Wetlands/Marshes override, on land only (water-body cells
/// are never a land wetland). `geoAt(i)` (per-cell sea-level offset) does
/// not exist in this port -- treated as always-zero, matching milestone
/// 2's own `geo`-absent precedent (`build_water_bodies`'s doc comment).
/// `slope_n` is `build_slope_field`'s output (already `slopeAt(x,y)*GW`).
pub fn build_wetland_mask(
    water_bodies: &[u8],
    field: &[f32],
    rain: &[f32],
    slope_n: &[f32],
    sea: f64,
) -> Vec<u8> {
    let n = water_bodies.len();
    let mut out = vec![0u8; n];
    let denom = (1.0 - sea).max(1e-6);
    out.par_iter_mut().enumerate().for_each(|(i, o)| {
        if water_bodies[i] != 0 {
            return;
        }
        let r = (field[i] as f64 - sea) / denom;
        let sn = slope_n[i] as f64;
        let m = rain[i] as f64;
        if m > 0.62 && r < 0.18 && sn < 1.0 {
            *o = 1;
        }
    });
    out
}

/// `buildCarryingCapacity` (reference HTML line 6238): food productivity
/// K(x,y) in \[0,1\] -- soil x temperature-bell x water modifier x an
/// optional biome-residual disease/climate correction. `biome_k=0.0`
/// reproduces the reference's own real default (`_biomeK=0`, "byte-
/// identical to v0.68" per its own comment) -- `wet_mask` is only ever
/// consulted when `biome_k != 0.0`, matching `bM=(bK&&biome) ? ... : 1`
/// exactly (a zero `biome_k` short-circuits the whole residual/wetland
/// correction, not just zeroes its contribution).
#[allow(clippy::too_many_arguments)]
pub fn build_carrying_capacity(
    soil: &[f32],
    water: &[f32],
    biome: Option<&[u8]>,
    temp: &[f32],
    field: &[f32],
    sea: f64,
    biome_k: f64,
    wet_mask: Option<&[u8]>,
) -> Vec<f32> {
    let n = field.len();
    let mut out = vec![0f32; n];
    let t_opt = 18.0;
    let t_var = 800.0;
    out.par_iter_mut().enumerate().for_each(|(i, o)| {
        if (field[i] as f64) < sea {
            return;
        }
        if let Some(b) = biome
            && b[i] == 0
        {
            return;
        }
        let t = temp[i] as f64;
        let t_f = js_exp(-((t - t_opt) * (t - t_opt)) / t_var);
        let w_mod = 0.25 + 0.75 * water[i] as f64;
        let mut resid = biome.map(|b| biome_density_residual(b[i])).unwrap_or(1.0);
        if let Some(w) = wet_mask
            && w[i] != 0
        {
            resid = WETLAND_DENSITY_RESIDUAL;
        }
        let b_m = if biome_k != 0.0 && biome.is_some() {
            1.0 - biome_k + biome_k * resid
        } else {
            1.0
        };
        *o = (soil[i] as f64 * t_f * w_mod * b_m).clamp(0.0, 1.0) as f32;
    });
    out
}

/// `buildNPP` (reference HTML line 6497): Miami-model net primary
/// productivity (Lieth 1975), g dry matter/m^2/yr; 0 over ocean.
/// `max_rain_mm` matches `opts.maxRainMm` (reference default 3000,
/// `state.climate.maxRainMm`'s own literal default) -- this port has no
/// caller-configurable equivalent yet, so callers should pass `3000.0`
/// until one exists, rather than this function guessing at a knob nothing
/// can turn.
pub fn build_npp(
    temp: &[f32],
    rain: &[f32],
    field: &[f32],
    sea: f64,
    max_rain_mm: f64,
) -> Vec<f32> {
    let n = field.len();
    let mut out = vec![0f32; n];
    out.par_iter_mut().enumerate().for_each(|(i, o)| {
        if (field[i] as f64) < sea {
            return;
        }
        let t = temp[i] as f64;
        let p = (rain[i] as f64).max(0.0) * max_rain_mm;
        let n_t = 3000.0 / (1.0 + js_exp(1.315 - 0.119 * t));
        let n_p = 3000.0 * (1.0 - js_exp(-0.000664 * p));
        *o = n_t.min(n_p) as f32;
    });
    out
}

/// `FORAGER_NPP_SLOPE`/`FORAGER_NPP_INTERCEPT`/`NPP_DRYMATTER_TO_CARBON`
/// (reference line 6184): converts Miami-model NPP (dry matter basis) to
/// the MODIS-NPP-carbon-basis regression `foragerFloorKm2` is fit on. The
/// reference's own comment: "The x0.45 is load-bearing -- omitting it
/// gives 22/km2, 10x high."
const FORAGER_NPP_SLOPE: f64 = 9.6e-4;
/// Intercept of the `foragerFloorKm2` log10 regression (reference line 6184), in
/// the same units as the slope above. The value is the reference's own.
const FORAGER_NPP_INTERCEPT: f64 = -1.53;
/// Dry-matter-to-carbon fraction applied before the regression (reference line
/// 6184). Load-bearing: the reference's own comment says omitting it gives
/// 22/km2, 10x high. Never drop it from `forager_floor_km2`.
const NPP_DRYMATTER_TO_CARBON: f64 = 0.45;

/// `foragerFloorKm2` (reference line 6185): pre-agricultural population
/// floor from NPP alone (persons/km^2).
pub fn forager_floor_km2(npp_dry_matter: f64) -> f64 {
    let npp_c = npp_dry_matter * NPP_DRYMATTER_TO_CARBON;
    js_pow(10f64, FORAGER_NPP_SLOPE * npp_c + FORAGER_NPP_INTERCEPT)
}

/// `RAINFED_CEILING_KM2`/`INTENSIVE_CEILING_KM2` (reference line 6216):
/// the pre-industrial rain-fed density cap vs. the water-driven-
/// intensification cap (Low Countries c.1500 vs. Classic Maya lidar).
pub const RAINFED_CEILING_KM2: f64 = 45.0;
/// Water-driven-intensification density cap in persons/km2 (reference line 6216;
/// the doc above names its Classic Maya lidar anchor). The value is the
/// reference's own.
pub const INTENSIVE_CEILING_KM2: f64 = 165.0;

/// `estimateRegionalDensityKm2` (reference HTML line 6217): real regional
/// population density (persons/km^2) -- additive to carrying capacity `k`,
/// never feeds back into it. Forager floor (even bad land supports some
/// people) plus `k` scaled by a water-gated ceiling between the rain-fed
/// and water-intensified caps.
#[allow(clippy::too_many_arguments)]
pub fn estimate_regional_density_km2(
    k: &[f32],
    water: &[f32],
    biome: Option<&[u8]>,
    npp: Option<&[f32]>,
    field: &[f32],
    sea: f64,
    wet_mask: Option<&[u8]>,
) -> Vec<f32> {
    let n = field.len();
    let mut out = vec![0f32; n];
    out.par_iter_mut().enumerate().for_each(|(i, o)| {
        if (field[i] as f64) < sea {
            return;
        }
        let mut iw = biome.map(|b| biome_intensify_eligible(b[i])).unwrap_or(0.3);
        if let Some(w) = wet_mask
            && w[i] != 0
        {
            iw = WETLAND_INTENSIFY_ELIGIBLE;
        }
        let w = water[i] as f64;
        let ceiling =
            RAINFED_CEILING_KM2 + (INTENSIVE_CEILING_KM2 - RAINFED_CEILING_KM2) * iw * w * w;
        let npp_v = npp.map(|p| p[i] as f64).unwrap_or(0.0);
        *o = (forager_floor_km2(npp_v) + k[i] as f64 * ceiling) as f32;
    });
    out
}

/// `RESOURCE_KEYS` (reference HTML line 6027): the full block-1 resource
/// vocabulary, frozen/append-only (`resource_index.json`/`.f32` export
/// names are keyed to this exact order).
///
/// **[`CIV_RESOURCE_KEYS`] is the SAME vocabulary, deliberately duplicated.**
/// Corrected 2026-08-31: this comment previously called block 2's copy "a
/// *different*, larger vocabulary", which the reference's own comment at line
/// 6292-6293 contradicts in as many words -- *"block 2's CIV_RESOURCE_KEYS is
/// the same vocabulary, but this function must stay pure/block-1-only, so it
/// carries its own copy. Keep the two in step."* The two arrays here are
/// byte-identical 15-key lists, and `civ_resource_keys_track_resource_keys`
/// below is what keeps them that way rather than a sentence asking a reader
/// to. `SUIT_RESOURCE_KEYS` (settlement suitability's copy, reference line
/// 6294) genuinely is different: a smaller 9-key ore-only subset.
pub const RESOURCE_KEYS: [&str; 15] = [
    "copper",
    "tin",
    "iron",
    "gold",
    "salt",
    "timber",
    "lead",
    "silver",
    "clay",
    "buildstone",
    "flint",
    "obsidian",
    "gems",
    "sulfur",
    "alum",
];

/// `RESOURCE_NAMES` (reference line 6029).
pub const RESOURCE_NAMES: [&str; 15] = [
    "Copper (Cu)",
    "Tin (Sn)",
    "Iron (Fe)",
    "Gold (Au)",
    "Salt",
    "Timber",
    "Lead (Pb)",
    "Silver (Ag)",
    "Clay",
    "Building stone",
    "Flint / chert",
    "Obsidian",
    "Gemstones",
    "Sulfur",
    "Alum",
];

/// `RESOURCE_ABUNDANCE_PPM` (reference line 6043): elemental crustal
/// abundance in ppm, `resource_scarcity_cut`'s log-compression anchor.
/// `None` for non-elemental (rock/mineral/biotic) keys.
fn resource_abundance_ppm(key: &str) -> Option<f64> {
    match key {
        "iron" => Some(50000.0),
        "copper" => Some(70.0),
        "lead" => Some(16.0),
        "tin" => Some(2.0),
        "silver" => Some(0.1),
        "gold" => Some(0.005),
        _ => None,
    }
}

/// `RESOURCE_OCCUPANCY` (reference line 6047): design-value land-fraction
/// occupancy ceiling for keys with no crustal-abundance figure. Matches
/// the reference's own `!=null?...:0.30` fallback for anything neither
/// table lists.
fn resource_occupancy(key: &str) -> f64 {
    match key {
        "salt" => 0.10,
        "timber" => 0.45,
        "clay" => 0.55,
        "buildstone" => 0.40,
        "flint" => 0.14,
        "obsidian" => 0.03,
        "gems" => 0.05,
        "sulfur" => 0.05,
        "alum" => 0.06,
        _ => 0.30,
    }
}

/// `resourceScarcityCut` (reference line 6055): log-compresses crustal
/// abundance onto a 0.02-0.45 land-fraction occupancy band (gold..iron
/// span), or falls back to `resource_occupancy` for untabled keys.
pub fn resource_scarcity_cut(key: &str) -> f64 {
    match resource_abundance_ppm(key) {
        None => resource_occupancy(key),
        Some(ppm) => {
            let lo = js_log10(0.005f64);
            let hi = js_log10(50000f64);
            let t = ((js_log10(ppm) - lo) / (hi - lo)).clamp(0.0, 1.0);
            0.02 + t * 0.43
        }
    }
}

/// `applyResourceScarcity` (reference line 6067): keeps only the
/// strongest `cut` fraction of LAND cells' non-zero values, zeroing the
/// rest -- rank-based over cells the geology already flagged, so it only
/// thins an existing signal, never invents a deposit. In place.
pub fn apply_resource_scarcity(arr: &mut [f32], field: &[f32], sea: f64, cut: f64) {
    let n = arr.len();
    // Collection order doesn't matter -- `vals` is sorted immediately below,
    // and rayon's `collect()` on an indexed range preserves encounter order
    // regardless anyway (filter_map stays order-preserving).
    let mut vals: Vec<f64> = (0..n)
        .into_par_iter()
        .filter(|&i| (field[i] as f64) >= sea && arr[i] > 0.0)
        .map(|i| arr[i] as f64)
        .collect();
    if vals.is_empty() {
        return;
    }
    let land = field[..n]
        .par_iter()
        .filter(|&&h| (h as f64) >= sea)
        .count();
    let keep = ((land as f64 * cut).round() as usize).max(1);
    if vals.len() <= keep {
        return; // already rarer than its ceiling
    }
    // Unstable parallel sort: `thresh` depends only on the VALUE at rank
    // `keep-1`, never on which physical duplicate lands there, so tie
    // order (the only thing "unstable" changes) can't affect the result.
    vals.par_sort_unstable_by(|a, b| b.partial_cmp(a).unwrap());
    let thresh = vals[keep - 1];
    arr[..n].par_iter_mut().for_each(|v| {
        if (*v as f64) < thresh {
            *v = 0.0;
        }
    });
}

/// `buildResourcePotentials`'s 15 output fields (reference HTML line 6085).
pub struct ResourcePotentials {
    pub copper: Vec<f32>,
    pub tin: Vec<f32>,
    pub iron: Vec<f32>,
    pub gold: Vec<f32>,
    pub salt: Vec<f32>,
    pub timber: Vec<f32>,
    pub lead: Vec<f32>,
    pub silver: Vec<f32>,
    pub clay: Vec<f32>,
    pub buildstone: Vec<f32>,
    pub flint: Vec<f32>,
    pub obsidian: Vec<f32>,
    pub gems: Vec<f32>,
    pub sulfur: Vec<f32>,
    pub alum: Vec<f32>,
}

/// `buildResourcePotentials` (reference HTML lines 6085-6172): 15 `[0,1]`
/// geological-potential fields from lithology x boundary type x shear x
/// crustal age x volcanism x flow x rain x biome -- every signal already
/// computed elsewhere, per the reference's own v1.31 comment ("nothing
/// here needed a new pipeline stage"). Computed over the FULL map,
/// submerged cells included (`r` clamped to >=0 for the surface-formed
/// branches) -- v0.86's own fix for a sea-slider-dependent blank layer.
///
/// `boundary_type`/`shear_field`/`flow`/`biome`/`volcanic` are all
/// `Option` -- the reference's own `boundaryType?...` /`shearField?...`
/// null guards, not assumed-present. `gw`/`gh` are threaded explicitly for
/// `chamfer_dist` (matching `build_water_access`'s existing convention in
/// this crate).
///
/// `scarcity`/`scarcity_legacy` match `opts.scarcity`/`opts.scarcityLegacy`
/// (reference lines 6164-6169). The real default call
/// (`currentResourcePotentials()`, reference line ~6452) passes neither
/// explicitly, so production runs with `scarcity=true, scarcity_legacy=
/// false` -- meaning the original six (copper/tin/iron/gold/salt/timber)
/// are genuinely NOT scarcity-thinned by default; only the nine v1.31
/// additions are.
///
/// `wrap` is [`resource_copper_dist`]'s: the app passes `world`, a golden test `false`.
#[allow(clippy::too_many_arguments)]
pub fn build_resource_potentials(
    lith: &[u8],
    boundary_type: Option<&[u8]>,
    shear_field: Option<&[f32]>,
    flow: Option<&[f32]>,
    biome: Option<&[u8]>,
    field: &[f32],
    rain: &[f32],
    age: &[f32],
    gw: usize,
    gh: usize,
    sea: f64,
    volcanic: Option<&[f32]>,
    scarcity: bool,
    scarcity_legacy: bool,
    wrap: bool,
) -> ResourcePotentials {
    let n = gw * gh;
    let denom = (1.0 - sea).max(1e-6);
    let age_old = 0.60;
    let cu_lam = (gw as f64 / 24.0).max(3.0);
    let cu_dist = resource_copper_dist(boundary_type, gw, gh, wrap);

    let mut copper = vec![0f32; n];
    let mut tin = vec![0f32; n];
    let mut iron = vec![0f32; n];
    let mut gold = vec![0f32; n];
    let mut salt = vec![0f32; n];
    let mut timber = vec![0f32; n];
    let mut lead = vec![0f32; n];
    let mut silver = vec![0f32; n];
    let mut clay = vec![0f32; n];
    let mut buildstone = vec![0f32; n];
    let mut flint = vec![0f32; n];
    let mut obsidian = vec![0f32; n];
    let mut gems = vec![0f32; n];
    let mut sulfur = vec![0f32; n];
    let mut alum = vec![0f32; n];

    let flow_max = resource_flow_max(flow);

    // 15 outputs written per cell, computed in parallel into one `[f32; 15]`
    // per cell (rayon can't zip 15 output slices as cleanly as one), then
    // scattered into the 15 named `Vec`s in a cheap sequential pass (plain
    // data movement, negligible next to the branchy math above).
    //
    // Run in fixed blocks into ONE reused buffer rather than collecting the
    // whole grid at once. That intermediate was 60 bytes a cell on top of the
    // fifteen output `Vec`s allocated just above -- 153.63 MiB at 2048x1311,
    // the single largest transient anywhere in the pipeline and the stage the
    // whole generation peak sat on (`MEMORY_OPTIMIZATION_SCOPE.md` R3). At
    // this block size the buffer is 15.0 MiB and never grows.
    //
    // **Parity-safe by construction, not by measurement.** Every cell is
    // independent (`silver`/`clay`'s kaolin bonus reads this SAME index's
    // just-written value only), the kernel is unchanged, and the scatter is
    // the same assignment at the same index -- no float operation is
    // reordered and no reduction crosses a block edge. Verified: at
    // 512x328 and 1024x655 every one of the fifteen output grids, the
    // suitability field derived from nine of them and the settlement list
    // that is a discrete argmax over that are all bit-identical to the
    // monolithic form.
    //
    // *Cost.* A synthetic dispatch probe predicted +38-50 ms on the handset;
    // the real stage came in at 460 ms there against a 470 ms baseline, so
    // the branchy geology dominates the dispatch and the change is free
    // inside run-to-run noise. 65 536-cell blocks were measured and are
    // worse (too many dispatches); 256 K and 512 K are the flat part.
    const RESOURCE_BLOCK: usize = 1 << 18; // 262 144 cells
    let mut per_cell: Vec<[f32; 15]> = Vec::with_capacity(RESOURCE_BLOCK.min(n));
    let mut block_start = 0usize;
    while block_start < n {
        let block_end = (block_start + RESOURCE_BLOCK).min(n);
        (block_start..block_end)
            .into_par_iter()
            .map(|i| {
                let li = lith[i];
                let ai = age[i] as f64;
                let ri = rain[i] as f64;
                let sh = shear_field.map(|s| (s[i] as f64).abs()).unwrap_or(0.0);
                let bt = boundary_type.map(|b| b[i]).unwrap_or(0);
                let r = ((field[i] as f64 - sea) / denom).max(0.0);

                // copper: Gaussian decay from subduction/arc boundary, amplified in andesite/basalt.
                let cu_mult = match li {
                    2 => 1.0,
                    1 => 0.8,
                    _ => 0.55,
                };
                let copper_v = (js_exp(-(cu_dist[i] as f64) / cu_lam) * cu_mult).min(1.0) as f32;

                // tin: pegmatite Sn in old granites, skarn in metamorphic.
                let tin_v = (if li == 0 && ai > age_old {
                    0.70
                } else if li == 6 {
                    0.45
                } else if li == 0 {
                    0.30
                } else {
                    0.0
                }) as f32;

                // iron: BIF in old shields, bog iron in wet shale lowlands.
                let iron_v = (if li == 0 && ai > age_old && bt == 0 {
                    0.65
                } else if li == 5 && ri > 0.55 && r < 0.25 {
                    0.55
                } else if li == 3 {
                    0.20
                } else {
                    0.0
                }) as f32;

                // gold: orogenic Au from transform faults + quartz veins in sheared granites.
                let gold_v = (if bt == 5 {
                    (0.65 + 0.35 * sh).min(1.0)
                } else if sh > 0.25 && li == 0 {
                    (0.20 + sh).min(0.55)
                } else if li == 0 && ai > age_old {
                    0.12
                } else {
                    0.0
                }) as f32;

                // salt: evaporite basins, arid lowlands in limestone/sandstone.
                let mut salt_v = 0f32;
                if r < 0.25 && ri < 0.22 {
                    salt_v = (if li == 3 || li == 4 {
                        (0.50 + 0.40 * (0.22 - ri) / 0.22).min(0.90)
                    } else if r < 0.12 && ri < 0.12 {
                        0.40
                    } else {
                        0.0
                    }) as f32;
                }

                // timber: closed-canopy biomes (boreal/conifer/tempForest/tempRain/tropWet).
                let mut timber_v = 0f32;
                if let Some(b) = biome {
                    let bv = b[i];
                    if bv == 3 || bv == 4 || bv == 5 || bv == 6 || bv == 12 {
                        timber_v = (0.40 + 0.60 * (ri * 1.5).min(1.0)).min(1.0) as f32;
                    }
                }

                let vv = volcanic.map(|v| v[i] as f64).unwrap_or(0.0);

                // lead (galena): hydrothermal veins in limestone, needs a shear/boundary driver.
                let lead_v = (if li == 3 {
                    (0.25 + 0.55 * (sh * 2.2).min(1.0) + if bt != 0 { 0.20 } else { 0.0 }).min(1.0)
                } else if li == 6 && sh > 0.30 {
                    0.25
                } else {
                    0.0
                }) as f32;

                // silver: byproduct of argentiferous galena -- lead's terrain, scaled down.
                let silver_v = if lead_v > 0.0 {
                    lead_v as f64 * 0.55
                } else {
                    0.0
                } as f32;

                // clay: riverine/floodplain/lake-margin, near-universal on lowlands with real drainage.
                let mut clay_v = 0f32;
                {
                    let wet = flow
                        .map(|f| (js_log(1.0 + f[i] as f64) / js_log(1.0 + flow_max * 0.05)).min(1.0))
                        .unwrap_or(0.0);
                    if r < 0.35 {
                        let v = 0.30 + 0.50 * wet + 0.25 * (ri * 1.6).min(1.0)
                            - if li == 0 { 0.25 } else { 0.0 };
                        clay_v = v.clamp(0.0, 1.0) as f32;
                    }
                }
                // kaolin: weathered-granite tail of the same clay signal, folded in as a bonus.
                if li == 0 && ri > 0.5 && clay_v > 0.0 {
                    clay_v = ((clay_v as f64) + 0.20).min(1.0) as f32;
                }

                // building stone: limestone (workable+mortar), granite/basalt (durable, hard).
                let buildstone_v: f32 = match li {
                    3 => 0.85,
                    0 | 1 => 0.70,
                    4 => 0.45,
                    6 => 0.40,
                    _ => 0.15,
                };

                // flint/chert: nodules in limestone, no hydrothermal requirement (unlike lead).
                let flint_v: f32 = if li == 3 { 0.60 } else { 0.0 };

                // obsidian: volcanic glass, young silica-rich volcanism (andesite arc).
                let obsidian_v = (if vv > 0.45 && (li == 2 || li == 1) {
                    (0.35 + 0.65 * vv).min(1.0)
                } else if li == 2 && bt == 3 {
                    0.30
                } else {
                    0.0
                }) as f32;

                // gemstones: pegmatite veins in old granite, metamorphic contact zones.
                let gems_v = (if li == 0 && ai > age_old {
                    (0.30 + 0.50 * (sh * 2.0).min(1.0)).min(1.0)
                } else if li == 6 {
                    (0.20 + 0.55 * (sh * 2.5).min(1.0)).min(1.0)
                } else {
                    0.0
                }) as f32;

                // sulfur: volcanic/hot-spring/fumarole zones.
                let sulfur_v = if vv > 0.35 {
                    (0.25 + 0.75 * vv).min(1.0)
                } else {
                    0.0
                } as f32;

                // alum: volcanic OR sedimentary evaporite route (shares salt's arid-evaporite logic).
                let alum_v = (if vv > 0.30 {
                    (0.20 + 0.60 * vv).min(1.0)
                } else if r < 0.25 && ri < 0.30 && (li == 4 || li == 5) {
                    0.45
                } else {
                    0.0
                }) as f32;

                [
                    copper_v,
                    tin_v,
                    iron_v,
                    gold_v,
                    salt_v,
                    timber_v,
                    lead_v,
                    silver_v,
                    clay_v,
                    buildstone_v,
                    flint_v,
                    obsidian_v,
                    gems_v,
                    sulfur_v,
                    alum_v,
                ]
            })
            .collect_into_vec(&mut per_cell);

        for (j, c) in per_cell.iter().enumerate() {
            let i = block_start + j;
            copper[i] = c[0];
            tin[i] = c[1];
            iron[i] = c[2];
            gold[i] = c[3];
            salt[i] = c[4];
            timber[i] = c[5];
            lead[i] = c[6];
            silver[i] = c[7];
            clay[i] = c[8];
            buildstone[i] = c[9];
            flint[i] = c[10];
            obsidian[i] = c[11];
            gems[i] = c[12];
            sulfur[i] = c[13];
            alum[i] = c[14];
        }
        block_start = block_end;
    }

    finish_resource_potentials(
        [
            copper, tin, iron, gold, salt, timber, lead, silver, clay, buildstone, flint, obsidian, gems, sulfur, alum,
        ],
        field,
        sea,
        scarcity,
        scarcity_legacy,
    )
}

/// `build_resource_potentials`' copper-source distance field: chamfer
/// distance from every subductionOC (2) / arcOO (3) boundary cell. A
/// whole-raster two-pass sweep, not a per-cell function -- split out so the
/// GPU path (`cartalith_gpu::resource_potentials_grid_gpu_with`) can run it
/// on the CPU and hand the kernel its result. `wrap` (RX-07): distances run across the seam of a whole-world map,
/// which the reference's do not.
pub fn resource_copper_dist(boundary_type: Option<&[u8]>, gw: usize, gh: usize, wrap: bool) -> Vec<f32> {
    let n = gw * gh;
    let mut cu_src = vec![0u8; n];
    if let Some(bt) = boundary_type {
        for i in 0..n {
            if bt[i] == 2 || bt[i] == 3 {
                cu_src[i] = 1;
            }
        }
    }
    chamfer_dist(&cu_src, gw, gh, wrap)
}

/// `build_resource_potentials`' clay normaliser: the whole-raster maximum
/// of `flow`, or `1.0` when there is no flow field or it is all zero. A
/// global reduction, split out for the same reason as
/// [`resource_copper_dist`].
pub fn resource_flow_max(flow: Option<&[f32]>) -> f64 {
    let flow_max_raw = flow
        .map(|f| f.iter().fold(0.0f64, |m, &v| m.max(v as f64)))
        .unwrap_or(0.0);
    if flow_max_raw > 0.0 { flow_max_raw } else { 1.0 }
}

/// `build_resource_potentials`' tail: the scarcity cut over the fifteen
/// per-cell fields, in `ResourcePotentials` field order (copper, tin, iron,
/// gold, salt, timber, lead, silver, clay, buildstone, flint, obsidian,
/// gems, sulfur, alum). A rank threshold over every land cell -- a sort,
/// not a per-cell function -- so the GPU path runs it here on the CPU
/// after reading its fifteen fields back.
pub fn finish_resource_potentials(
    fields: [Vec<f32>; 15],
    field: &[f32],
    sea: f64,
    scarcity: bool,
    scarcity_legacy: bool,
) -> ResourcePotentials {
    let [mut copper, mut tin, mut iron, mut gold, mut salt, mut timber, mut lead, mut silver, mut clay, mut buildstone, mut flint, mut obsidian, mut gems, mut sulfur, mut alum] =
        fields;

    // Scarcity cut, applied AFTER geology so it can only remove deposits,
    // never invent them. Production default: scarcity=true,
    // scarcity_legacy=false -- the pre-v1.31 six stay unthinned.
    if scarcity {
        for key in RESOURCE_KEYS {
            let legacy_six = matches!(key, "copper" | "tin" | "iron" | "gold" | "salt" | "timber");
            if !scarcity_legacy && legacy_six {
                continue;
            }
            let cut = resource_scarcity_cut(key);
            let arr: &mut [f32] = match key {
                "copper" => &mut copper,
                "tin" => &mut tin,
                "iron" => &mut iron,
                "gold" => &mut gold,
                "salt" => &mut salt,
                "timber" => &mut timber,
                "lead" => &mut lead,
                "silver" => &mut silver,
                "clay" => &mut clay,
                "buildstone" => &mut buildstone,
                "flint" => &mut flint,
                "obsidian" => &mut obsidian,
                "gems" => &mut gems,
                "sulfur" => &mut sulfur,
                "alum" => &mut alum,
                _ => unreachable!(),
            };
            apply_resource_scarcity(arr, field, sea, cut);
        }
    }

    ResourcePotentials {
        copper,
        tin,
        iron,
        gold,
        salt,
        timber,
        lead,
        silver,
        clay,
        buildstone,
        flint,
        obsidian,
        gems,
        sulfur,
        alum,
    }
}

/// `currentSlopeField()` (reference HTML line 5661): raw `slopeAt(x,y)` per
/// cell, UNSCALED -- distinct from `build_slope_field`'s output above
/// (`currentSoil()`'s own inline `slopeAt(x,y)*GW` convention). Confuse the
/// two and `build_route_corridors`'s cost field silently double-scales.
pub fn build_raw_slope_field(field: &[f32], gw: usize, gh: usize, world: bool) -> Vec<f32> {
    let mut out = vec![0f32; gw * gh];
    out.par_iter_mut().enumerate().for_each(|(i, o)| {
        let (x, y) = (i % gw, i / gw);
        *o = slope_at(field, gw, gh, world, x, y) as f32;
    });
    out
}

/// `CORRIDOR_KNEE` (reference line 5902): below this the flanks are a
/// hillside, not a pass.
pub const CORRIDOR_KNEE: f64 = 0.45;

/// `buildRouteCorridors` (reference HTML line 5903): natural crossroads --
/// passes, fords, isthmuses -- computed from terrain alone (roads are
/// generated AFTER settlements in the reference, so a road-derived signal
/// would make the dependency circular). A corridor cell is cheap to cross
/// with expensive flanks on BOTH sides of at least one of four axes (a MIN
/// across the two flanking maxima, not a MAX -- one steep side is a
/// hillside, two is a pass).
///
/// `slope` is `currentSlopeField()`'s raw, unscaled output
/// (`build_raw_slope_field`, NOT `build_slope_field`) -- this function does
/// its own `*slope_k` normalisation (`slope_k` defaults to `gw`, the
/// file-wide resolution-normalised convention). `flow_hi` is the caller-
/// supplied `riverFlowThresh()` value, matching this crate's existing
/// `build_water_access`/`build_resource_potentials` convention of threading
/// former-globals in explicitly.
#[allow(clippy::too_many_arguments)]
pub fn build_route_corridors(
    field: &[f32],
    slope: &[f32],
    flow: Option<&[f32]>,
    gw: usize,
    gh: usize,
    sea: f64,
    world: bool,
    flow_hi: f64,
) -> Vec<f32> {
    let n = gw * gh;
    let slope_k = gw as f64;
    let r_reach = ((gw as f64 / 64.0).round() as i64).max(2);
    let mut out = vec![0f32; n];

    // Traversal cost: steep is expensive, open water is impassable.
    let mut cost = vec![0f32; n];
    cost.par_iter_mut().enumerate().for_each(|(i, c)| {
        if (field[i] as f64) < sea {
            *c = 1.0;
            return;
        }
        let sl = ((slope[i] as f64) * slope_k / 6.0).min(1.0);
        let riv = if flow.is_some_and(|f| (f[i] as f64) > flow_hi) {
            0.55
        } else {
            0.0
        };
        *c = (sl * 0.85 + riv).clamp(0.0, 1.0) as f32;
    });

    let axes: [(i64, i64); 4] = [(1, 0), (0, 1), (1, 1), (1, -1)];
    // `cost` is fully computed and read-only from here on -- each cell reads
    // only a fixed-radius (`r_reach`) window of already-frozen `cost` values
    // and writes only its own `out[i]`, the same "local-neighbourhood, still
    // safe" shape `CPU_MULTITHREADING_SCOPE.md` names this function under.
    out.par_iter_mut().enumerate().for_each(|(i, o)| {
        let (x, y) = (i % gw, i / gw);
        if (field[i] as f64) < sea {
            return;
        }
        let here = cost[i] as f64;
        if here > 0.45 {
            return;
        }
        let mut best_gap = 0.0f64;
        for &(ax, ay) in &axes {
            let mut hi_a = 0.0f64;
            let mut hi_b = 0.0f64;
            for r in 1..=r_reach {
                let xa = x as i64 + ax * r;
                let ya = y as i64 + ay * r;
                let xb = x as i64 - ax * r;
                let yb = y as i64 - ay * r;
                if xa >= 0 && xa < gw as i64 && ya >= 0 && ya < gh as i64 {
                    let c = cost[ya as usize * gw + xa as usize] as f64;
                    if c > hi_a {
                        hi_a = c;
                    }
                }
                if xb >= 0 && xb < gw as i64 && yb >= 0 && yb < gh as i64 {
                    let c = cost[yb as usize * gw + xb as usize] as f64;
                    if c > hi_b {
                        hi_b = c;
                    }
                }
            }
            // A corridor needs a barrier on BOTH sides of the axis --
            // min, not max.
            let gap = hi_a.min(hi_b) - here;
            if gap > best_gap {
                best_gap = gap;
            }
        }
        *o = if best_gap > CORRIDOR_KNEE {
            ((best_gap - CORRIDOR_KNEE) / (1.0 - CORRIDOR_KNEE)).min(1.0) as f32
        } else {
            0.0
        };
    });
    let _ = world; // `wrap` is not read by the reference's own buildRouteCorridors -- land-only, no x-wrap in the flanking scan.
    out
}

/// `buildLandmassQuality`'s per-cell output plus the component bookkeeping
/// the reference's own return object carries (`comp`/`sizes`/`count`) --
/// not consumed by this milestone, kept for parity with the reference's
/// real shape and for later milestones, same precedent `WaterBodies` set.
pub struct LandmassQuality {
    pub quality: Vec<f32>,
    pub comp: Vec<i32>,
    pub sizes: Vec<usize>,
    pub count: usize,
    /// Whether the components were filled over the east-west edges (a world that wraps), so that one touching both edges
    /// may be in one piece over the date line. [`civ_continents_with_styles`] places its centre by it.
    pub world: bool,
}

/// `buildLandmassQuality` (reference HTML line 5970): per-cell quality of
/// the LAND COMPONENT a cell sits on (area + mean carrying capacity), not
/// the cell alone -- an islet whose own cell scores well should not beat a
/// merely-decent cell on a large fertile landmass. **8-neighbour** flood
/// fill (diagonals included) -- deliberately different from
/// `build_water_bodies`'s 4-neighbour below-sea fill; component labelling
/// order doesn't affect the final partition (unlike the priority-flood
/// heap's pop order, which does), so this port's own stack-based DFS need
/// not replicate the reference's flat-array stack mechanics index-for-
/// index, only the connectivity rule and per-component aggregation.
/// RELATIVE to the world's own largest landmass (log-scaled area score),
/// not an absolute cutoff -- an archipelago world is legitimately all
/// small islands.
pub fn build_landmass_quality(
    field: &[f32],
    carrying_cap: Option<&[f32]>,
    gw: usize,
    gh: usize,
    sea: f64,
    world: bool,
) -> LandmassQuality {
    let n = gw * gh;
    let mut comp = vec![-1i32; n];
    let mut sizes: Vec<usize> = Vec::new();
    let mut cap_sum: Vec<f64> = Vec::new();
    let mut n_comp: i32 = 0;
    let mut stack: Vec<usize> = Vec::new();

    for s in 0..n {
        if (field[s] as f64) < sea || comp[s] >= 0 {
            continue;
        }
        let id = n_comp;
        n_comp += 1;
        comp[s] = id;
        stack.clear();
        stack.push(s);
        let mut cells = 0usize;
        let mut cap = 0.0f64;
        while let Some(c) = stack.pop() {
            cells += 1;
            cap += carrying_cap.map(|k| k[c] as f64).unwrap_or(0.0);
            let cx = (c % gw) as i64;
            let cy = (c / gw) as i64;
            for dy in -1i64..=1 {
                for dx in -1i64..=1 {
                    if dx == 0 && dy == 0 {
                        continue;
                    }
                    let ny = cy + dy;
                    if ny < 0 || ny >= gh as i64 {
                        continue;
                    }
                    let nx = if world {
                        ((cx + dx) % gw as i64 + gw as i64) % gw as i64
                    } else {
                        cx + dx
                    };
                    if !world && (nx < 0 || nx >= gw as i64) {
                        continue;
                    }
                    let ni = ny as usize * gw + nx as usize;
                    if (field[ni] as f64) < sea || comp[ni] >= 0 {
                        continue;
                    }
                    comp[ni] = id;
                    stack.push(ni);
                }
            }
        }
        sizes.push(cells);
        cap_sum.push(cap);
    }

    let mut out = vec![0f32; n];
    if n_comp == 0 {
        return LandmassQuality {
            quality: out,
            comp,
            sizes,
            count: 0,
            world,
        };
    }
    let max_size = *sizes.iter().max().unwrap() as f64;
    let area_score: Vec<f64> = sizes
        .iter()
        .map(|&sz| {
            let r = sz as f64 / max_size;
            ((js_log10(r) + 3.0) / 3.0).clamp(0.0, 1.0)
        })
        .collect();
    let cap_mean: Vec<f64> = sizes
        .iter()
        .zip(cap_sum.iter())
        .map(|(&sz, &cs)| if sz > 0 { cs / sz as f64 } else { 0.0 })
        .collect();
    let best_cap = cap_mean.iter().cloned().fold(1e-6, f64::max);
    // Only this final per-cell fold is parallelized -- `comp`'s own flood
    // fill above is a genuine sequential graph traversal (connected
    // components), the same "hard" category `CPU_MULTITHREADING_SCOPE.md`
    // already names. This loop reads `comp`/`area_score`/`cap_mean` as
    // already-frozen, read-only lookups.
    out.par_iter_mut().enumerate().for_each(|(i, o)| {
        if (field[i] as f64) < sea {
            return;
        }
        let c = comp[i] as usize;
        *o = (0.65 * area_score[c] + 0.35 * (cap_mean[c] / best_cap)).clamp(0.0, 1.0) as f32;
    });
    LandmassQuality {
        world,
        quality: out,
        comp,
        sizes,
        count: n_comp as usize,
    }
}

/// One addressable landmass — `MARKDOWN_VAULT_SCOPE.md` milestone 0.
///
/// **This is new scope, not a port.** The reference HTML app has no continent
/// entity: `buildLandmassQuality` labels land components as a *step* in
/// scoring settlement sites and throws the labelling away, and this port did
/// the same until the vault integration needed a third linkable entity beside
/// settlements and provinces. Nothing here is golden-matched, because there is
/// nothing in the reference to match; what is reused unchanged is
/// [`build_landmass_quality`]'s own 8-neighbour flood fill, which *is*
/// golden-verified, so the partition itself is not new code.
///
/// ## Identity is derived, and therefore only as stable as the terrain
///
/// `id` is the landmass's **rank by area**, largest first, 1-based. That is a
/// deliberate choice over the raw component index, which is scan order and
/// would renumber every landmass when an island appears in the top-left. Rank
/// is stable under edits that do not change the size ordering, and "continent
/// 1 is the biggest one" is a property a user can verify by looking.
///
/// It is still derived. Sculpting a land bridge between two landmasses merges
/// them, and the survivor keeps one id while the other's disappears. A
/// knowledge link to a continent therefore also stores the name it was made
/// against (`KnowledgeLink::entity_label`) so a stale id can be re-bound by
/// hand rather than silently pointing somewhere else. This is recorded in
/// `MARKDOWN_VAULT_SCOPE.md` as a known limitation, not smoothed over.
#[derive(Debug, Clone, PartialEq)]
pub struct Continent {
    /// 1-based rank by cell count, largest first.
    pub id: i32,
    /// Generated by [`civ_settle_name`] in the naming culture of the faction
    /// holding the most cells on this landmass (ties to the lowest id),
    /// resolved through the roster's culture column exactly as settlement
    /// naming resolves it ([`civ_faction_culture`]) -- so an edited faction
    /// culture reaches the name. A landmass no faction holds is named in
    /// `civ_default_culture(1)`, the default this function has always used
    /// for it; see [`civ_continents_with_cultures`]. The reference has no separate
    /// continent-name vocabulary and inventing one is out of scope, so this
    /// reuses the one syllable generator the world already speaks in.
    pub name: String,
    pub cells: usize,
    /// Inclusive cell bounds — the boundary a "continent view" needs to frame
    /// one, and cheap enough to keep for every landmass.
    pub min_x: usize,
    pub min_y: usize,
    pub max_x: usize,
    pub max_y: usize,
    /// Cell-space centroid, for the landmass's label and for focusing the camera. For a landmass over a wrapping world's
    /// date line, its centre on its own land ([`date_line_centre`]).
    pub cx: f64,
    pub cy: f64,
    /// The faction that holds the most cells here, or `0` for unclaimed.
    pub faction: i32,
}

/// A **separate** naming stream from [`civ_name_rng`], and the reason is a
/// bug the first real end-to-end run produced rather than a precaution.
///
/// [`civ_name_rng`] is fixed-seed by a genuine reference quirk (see its own
/// doc comment: `state.seed` never exists, so `state.seed||12345` is always
/// `12345`), which means its first draw is the same string in every world.
/// Naming continents from it made continent 1 and settlement 1 come out with
/// the *same name* in a real generated world — the map said "Sevjuniana" twice
/// and it read as a defect, because it was one.
///
/// So continents get their own stream. `54321` rather than `12345` through the
/// same `*31337 + 999` derivation the reference uses, so this is the same
/// generator with a different starting point, not a second scheme. Nothing
/// golden-parity depends on it: continents are new scope with no reference
/// behaviour to match (see [`Continent`]).
pub const CIV_CONTINENT_NAME_RNG_SEED_INPUT: u32 = 54321;

/// The deterministic stream every continent name is drawn from: a
/// `Mulberry32` seeded with `54321 * 31337 + 999` (wrapping), the reference's
/// own seed derivation applied to the continent seed input. A raw seed of 0 is
/// mapped to 1; that guard cannot fire for the current input and only protects a
/// future edit of the constant. Never share this stream with `civ_name_rng`
/// (see [`CIV_CONTINENT_NAME_RNG_SEED_INPUT`] for why).
pub fn civ_continent_name_rng() -> cartalith_rng::Mulberry32 {
    let raw = CIV_CONTINENT_NAME_RNG_SEED_INPUT.wrapping_mul(31337).wrapping_add(999);
    cartalith_rng::Mulberry32::new(if raw == 0 { 1 } else { raw })
}

/// Turns [`build_landmass_quality`]'s component labelling into addressable
/// [`Continent`]s, largest first, dropping anything under `min_cells`.
///
/// `min_cells` is a floor, not a definition of "continent": a world made of
/// islands legitimately has no large landmass, and the caller decides what is
/// worth listing. `territory` is [`assign_territory`]'s per-cell output when
/// there is one — it only supplies the naming culture and the reported
/// faction, and passing `None` names every landmass in faction 1's default
/// culture.
///
/// This entry point holds no roster, so it names in each faction's
/// **default** culture — [`civ_continents_with_cultures`] with an empty
/// culture column, which is what an unedited roster names as too.
///
/// Deliberately returns no per-cell raster. The obvious companion would be a
/// `Vec<i32>` of continent ids for hit-testing, and at this port's 8192x8192
/// ceiling that is 268 MB for a lookup nothing yet performs — `MEMORY_
/// OPTIMIZATION_SCOPE.md`'s standing objection to exactly that shape. The
/// bounding box and centroid below are what the UI actually reads.
pub fn civ_continents(lq: &LandmassQuality, gw: usize, gh: usize, min_cells: usize, territory: Option<&[i32]>) -> Vec<Continent> {
    civ_continents_with_cultures(lq, gw, gh, min_cells, territory, &[])
}

/// [`civ_continents`], naming each landmass in the roster culture of the
/// faction that holds the most of it.
///
/// Port-only naming — the reference has no continents — so the rule is this
/// port's own, stated here so it can be checked:
///
/// - **Which faction:** the one holding the most `territory` cells on the
///   landmass; a tie goes to the **lowest faction id**. Unclaimed (`0`)
///   cells never count.
/// - **Which culture:** `cultures[faction]` through [`civ_faction_culture`],
///   the same resolver settlement naming uses — so a faction the column does
///   not cover (including every faction, for `cultures = &[]`) takes its
///   [`civ_default_culture`], and an unedited roster names exactly as no
///   roster.
/// - **No faction holds any of it:** `civ_default_culture(1)`, the fixed
///   default this function used before it took a roster. Deliberately **not**
///   `cultures[1]`: editing faction 1 must not rename land it does not hold.
pub fn civ_continents_with_cultures(
    lq: &LandmassQuality,
    gw: usize,
    gh: usize,
    min_cells: usize,
    territory: Option<&[i32]>,
    cultures: &[&str],
) -> Vec<Continent> {
    civ_continents_with_styles(lq, gw, gh, min_cells, territory, cultures, None)
}

/// [`civ_continents_with_cultures`] with Ruling FZ's name styles: a landmass whose plurality faction's culture key
/// is a registered `style:` key ([`name_style::style_for_key`]) is named by that style's `[Continents]` section,
/// and a landmass **no faction holds** by `default_style` when one is given. With no style anywhere this is the
/// same function byte for byte (every built-in key takes the original branch), which the golden tests pin.
pub fn civ_continents_with_styles(
    lq: &LandmassQuality,
    gw: usize,
    gh: usize,
    min_cells: usize,
    territory: Option<&[i32]>,
    cultures: &[&str],
    default_style: Option<&name_style::NameStyle>,
) -> Vec<Continent> {
    if lq.count == 0 {
        return Vec::new();
    }
    /// Per-component accumulator for `civ_continents_with_cultures`: cell count, bounding
    /// box, coordinate sums (for the centroid) and a per-faction cell tally (for the
    /// plurality owner). Local to the one function; nothing outside sees it.
    #[derive(Clone)]
    struct Acc {
        cells: usize,
        min_x: usize,
        min_y: usize,
        max_x: usize,
        max_y: usize,
        sx: f64,
        sy: f64,
        by_faction: BTreeMap<i32, usize>,
    }
    let mut acc = vec![
        Acc { cells: 0, min_x: usize::MAX, min_y: usize::MAX, max_x: 0, max_y: 0, sx: 0.0, sy: 0.0, by_faction: BTreeMap::new() };
        lq.count
    ];
    for (i, &c) in lq.comp.iter().enumerate() {
        if c < 0 {
            continue;
        }
        let a = &mut acc[c as usize];
        let (x, y) = (i % gw, i / gw);
        a.cells += 1;
        a.min_x = a.min_x.min(x);
        a.min_y = a.min_y.min(y);
        a.max_x = a.max_x.max(x);
        a.max_y = a.max_y.max(y);
        a.sx += x as f64;
        a.sy += y as f64;
        if let Some(t) = territory {
            let f = t[i];
            if f > 0 {
                *a.by_faction.entry(f).or_insert(0) += 1;
            }
        }
    }
    let _ = gh;

    let mut order: Vec<usize> = (0..lq.count).filter(|&c| acc[c].cells >= min_cells.max(1)).collect();
    // A landmass over the date line has columns at both edges, and the plain mean of them lies between its two ends,
    // often on open sea. Only a world that wraps has one.
    let over_the_line: BTreeMap<usize, (f64, f64)> = order
        .iter()
        .filter(|&&c| lq.world && acc[c].min_x == 0 && acc[c].max_x + 1 == gw)
        .map(|&c| {
            let cells: Vec<usize> = (0..lq.comp.len()).filter(|&i| lq.comp[i] == c as i32).collect();
            (c, date_line_centre(&cells, gw))
        })
        .collect();
    // Rank by area, largest first; ties broken by the component index so the
    // ordering is total and reproducible rather than sort-stability-dependent.
    order.sort_by(|&a, &b| acc[b].cells.cmp(&acc[a].cells).then(a.cmp(&b)));

    let mut rng = civ_continent_name_rng();
    // Per-map uniqueness set. Local, because this crate is stateless
    // (`ARCHITECTURE.md`) and uniqueness is a property of the map being built.
    let mut seen_names: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    order
        .into_iter()
        .enumerate()
        .map(|(rank, c)| {
            let a = &acc[c];
            // Plurality faction, ties going to the lowest id (`BTreeMap`
            // iteration order) so the name does not depend on hash order.
            let faction = a.by_faction.iter().max_by_key(|(id, n)| (**n, std::cmp::Reverse(**id))).map(|(id, _)| *id).unwrap_or(0);
            // Unowned land keeps the fixed default; see this function's doc.
            let culture = if faction > 0 { civ_faction_culture(cultures, faction) } else { civ_default_culture(1) };
            // Ruling FZ: a user style names this landmass when its faction (or, unclaimed, the world default) has one.
            let styled: Option<std::sync::Arc<name_style::NameStyle>> = if faction > 0 {
                usize::try_from(faction).ok().and_then(|f| cultures.get(f)).and_then(|k| name_style::style_for_key(k))
            } else {
                default_style.map(|d| std::sync::Arc::new(d.clone()))
            };
            let name = match &styled {
                Some(st) => st.feature_name(&mut rng, "Continents", &mut seen_names),
                None => crate::naming::decorate(
                    &crate::naming::civ_settle_name_bounded_in(&mut rng, culture, &mut seen_names),
                    crate::naming::FeatureKind::Continent,
                    &mut rng,
                ),
            };
            Continent {
                id: rank as i32 + 1,
                // A continent used to take the bare settlement stem, so it
                // came out called "Sevjuniana" and read as a town.
                // `naming::decorate` gives it a form of its own, and
                // `civ_settle_name_bounded` keeps it short and unique across
                // the map -- neither is a parity change, because the reference
                // has no continents at all (`MARKDOWN_VAULT_SCOPE.md`'s entity
                // audit found they did not exist).
                name,
                cells: a.cells,
                min_x: a.min_x,
                min_y: a.min_y,
                max_x: a.max_x,
                max_y: a.max_y,
                cx: over_the_line.get(&c).map_or(a.sx / a.cells as f64, |at| at.0),
                cy: over_the_line.get(&c).map_or(a.sy / a.cells as f64, |at| at.1),
                faction,
            }
        })
        .collect()
}

/// Where a landmass that reaches both edges of a wrapping world is centred: the mean of its cells with the columns
/// turned so that it is in one piece ([`labels::seam_shift`]; a landmass that goes all round the world has no such turn
/// and keeps the plain mean), and, when that falls off the land, its own cell nearest to it, measured the short way round
/// (ties to the lower cell index). `cells` are its cell indices on a grid `gw` wide, ascending, never empty. The column is
/// never past the last one (`gw - 1`, under a cell's shift): consumers round it to a cell, and the label, half a cell
/// further east, stays on the map.
fn date_line_centre(cells: &[usize], gw: usize) -> (f64, f64) {
    let shift = labels::seam_shift(cells, gw);
    let n = cells.len() as f64;
    let (sx, sy) = cells.iter().fold((0.0, 0.0), |(x, y), &i| (x + ((i % gw + shift) % gw) as f64, y + (i / gw) as f64));
    let (mut cx, mut cy) = ((sx / n - shift as f64).rem_euclid(gw as f64).min((gw - 1) as f64), sy / n);
    if cells.binary_search(&(cy.round() as usize * gw + cx.round() as usize)).is_err() {
        let far = |i: usize| {
            let dx = ((i % gw) as f64 - cx).abs();
            let dx = dx.min(gw as f64 - dx);
            dx * dx + ((i / gw) as f64 - cy).powi(2)
        };
        if let Some(i) = cells.iter().copied().min_by(|&a, &b| far(a).total_cmp(&far(b))) {
            (cx, cy) = ((i % gw) as f64, (i / gw) as f64);
        }
    }
    (cx, cy)
}

/// `jfaDist` (reference HTML line 7444): Jump Flooding Algorithm (Rong &
/// Tan 2006) -- true Euclidean distance from a boolean seed mask via
/// `log2(N)` halving passes, each cell propagating its nearest seed cell's
/// COORDINATE (not just a running distance) from 8 neighbours at the
/// current step size. Sharper than `chamfer_dist`'s <=1-cell anisotropy;
/// this is the SDF backend `buildCoastSDF` actually uses in production
/// (`{euclid:true}`, the only call site in this port's scope).
fn jfa_dist(seed_mask: &[u8], gw: usize, gh: usize) -> Vec<f32> {
    let n = gw * gh;
    // `MEMORY_OPTIMIZATION_SCOPE.md` R5: `i64`/`i64`/`f64` was 24 B/cell for a
    // pair of coordinates that fit in `i32` at every grid this port offers and
    // a squared distance that is always an exact non-negative integer.
    // `i32`/`i32`/`u32` is 12 B/cell and **bit-identical**, for three reasons,
    // each of which was checked rather than assumed:
    //
    //  1. `dd` is `ex*ex + ey*ey` with `ex`,`ey` integer cell offsets, so it is
    //     an exact integer bounded by `2*(max_dim-1)^2`. At the port's largest
    //     grid (8192) that is 1.34e8 -- 32x below `u32::MAX`, and it was
    //     equally exact as an `f64` (1.34e8 << 2^53). The `debug_assert`
    //     below names the real ceiling (46 341, where `2*(d-1)^2` would pass
    //     `u32::MAX`); the products are formed in `i64` so only storage, not
    //     arithmetic, has to respect it.
    //  2. The `dd < d2[i]` test therefore compared exact integers in both
    //     forms, and the only non-integer `f64` value `d2` ever held was the
    //     `1e30` sentinel, which `dd` was unconditionally below -- exactly as
    //     `dd` is unconditionally below the `u32::MAX` sentinel. Same branch,
    //     every time, including the ties (`<` is strict in both).
    //  3. `d2[i].sqrt() as f32` becomes `(d2[i] as f64).sqrt() as f32` over
    //     the identical `f64` value, so the output bits are unchanged.
    debug_assert!(
        gw.max(gh) < 46_341,
        "jfa_dist: u32 `d2` holds 2*(dim-1)^2 exactly only below 46341 cells"
    );
    /// The "no seed reached this cell yet" squared distance for `jfa_dist`. It sits
    /// above any real value (a squared distance is at most `2*(dim-1)^2`, which the
    /// `debug_assert` above bounds below `u32::MAX`), so every real distance wins the
    /// strict `<` against it.
    const INF: u32 = u32::MAX;
    let mut sx = vec![-1i32; n];
    let mut sy = vec![-1i32; n];
    let mut d2 = vec![0u32; n];
    for i in 0..n {
        if seed_mask[i] != 0 {
            sx[i] = (i % gw) as i32;
            sy[i] = (i / gw) as i32;
            d2[i] = 0;
        } else {
            d2[i] = INF;
        }
    }
    let max_dim = gw.max(gh).max(2) as f64;
    let mut max_step: i64 = 1;
    while (max_step as f64) < max_dim {
        max_step <<= 1;
    }
    let mut step = max_step >> 1;
    while step >= 1 {
        for y in 0..gh {
            for x in 0..gw {
                let i = y * gw + x;
                let mut dy = -step;
                while dy <= step {
                    let mut dx = -step;
                    while dx <= step {
                        if dx != 0 || dy != 0 {
                            let nx = x as i64 + dx;
                            let ny = y as i64 + dy;
                            if nx >= 0 && nx < gw as i64 && ny >= 0 && ny < gh as i64 {
                                let j = ny as usize * gw + nx as usize;
                                if sx[j] >= 0 {
                                    let ex = x as i64 - sx[j] as i64;
                                    let ey = y as i64 - sy[j] as i64;
                                    let dd = (ex * ex + ey * ey) as u32;
                                    if dd < d2[i] {
                                        d2[i] = dd;
                                        sx[i] = sx[j];
                                        sy[i] = sy[j];
                                    }
                                }
                            }
                        }
                        dx += step;
                    }
                    dy += step;
                }
            }
        }
        step >>= 1;
    }
    let mut out = vec![0f32; n];
    for i in 0..n {
        out[i] = if sx[i] < 0 { 1e9 } else { (d2[i] as f64).sqrt() as f32 };
    }
    out
}

/// `buildCoastSDF` (reference HTML line 7462): signed distance to the
/// coastline -- negative inland (distance to water), positive offshore
/// (distance to land), zero at the shoreline. Always the JFA (true
/// Euclidean) backend: `currentSettlementSuitability()`, the caller this
/// was ported for, passes `{euclid:true}` -- the `chamferDist` fallback
/// (`opts.euclid` falsy) has no consumer in this port's scope, so it's not
/// ported here (`PHASE2_SCOPE.md`'s own guidance against half-porting a
/// path nothing calls).
///
/// **No longer the settlement suitability coastal term's input.** Ruling N's
/// coastal half (`LARGE_ITEM_RULINGS.md`, 2026-09-20) replaced that with
/// [`build_coast_reach`], because this function measures the distance to the
/// nearest water cell **of any kind** and so cannot tell a sea from a tarn.
/// It is still live, for the "cells to nearest water" reading in the
/// settlement panel and for the renderer's coastal-shading stage -- both of
/// which want exactly the any-water answer it gives.
pub fn build_coast_sdf(field: &[f32], gw: usize, gh: usize, sea: f64) -> Vec<f32> {
    let n = gw * gh;
    let mut land = vec![0u8; n];
    let mut water = vec![0u8; n];
    for i in 0..n {
        if (field[i] as f64) < sea {
            water[i] = 1;
        } else {
            land[i] = 1;
        }
    }
    // The two transforms read disjoint inputs and write their own outputs, so
    // they run side by side (2026-11-15, `PERFORMANCE_BENCHMARKS.md` §12.6).
    // Each stays the serial in-place jump flood it was -- its scan order is
    // part of its (approximate) answer -- so both results are bit-identical.
    let (d_to_land, d_to_water) = rayon::join(|| jfa_dist(&land, gw, gh), || jfa_dist(&water, gw, gh));
    let mut sdf = vec![0f32; n];
    for i in 0..n {
        sdf[i] = if (field[i] as f64) < sea {
            d_to_land[i]
        } else {
            -d_to_water[i]
        };
    }
    sdf
}

/// `x` clamped to `[0, 1]`. Plain `f64::clamp`, so a NaN passes through
/// unchanged rather than being absorbed to a bound.
fn clamp01(x: f64) -> f64 {
    x.clamp(0.0, 1.0)
}

// `smoothstep()` (reference line 7569). One implementation, in
// `cartalith-jsmath`: this crate's own copy was the only one of four that
// dropped the reference's `||1e-6` guard entirely, which is exactly the
// divergence-by-copy `JS_SEMANTICS_AUDIT.md` §3.2/§3.3 already resolved for
// `js_hypot` and `js_min`. Every call site here passes constant bounds, so
// nothing moved.
// Our own maths, not the platform's: one seed gives one world on every device (Ruling LE, FX-10b/c).
use cartalith_jsmath::{js_acos, js_exp, js_log, js_log10, js_pow, smoothstep};

/// `buildFloodField` (reference HTML line 5634): a flood-risk raster from
/// topographic wetness index (TWI, Beven & Kirkby 1979: `ln(a/tanβ)`) +
/// normalised discharge + a lowland-proximity term. No geoid field exists
/// in this port (`build_water_bodies`'s own `geo: Option<&[f32]>` already
/// established the pattern of treating it as always-absent), so
/// `field[i]-geoAt(i)` becomes just `field[i]`, matching the reference's
/// own `geoAt(i)==0` behaviour when no geoid is active. Feeds
/// `build_settlement_suitability`'s flood penalty term.
pub fn build_flood_field(
    field: &[f32],
    flow: &[f32],
    slope_raw: &[f32],
    gw: usize,
    gh: usize,
    sea: f64,
) -> Vec<f32> {
    let n = gw * gh;
    let mut out = vec![0f32; n];
    let log_max = js_log(1.0 + (gw * gh) as f64);
    out.par_iter_mut().enumerate().for_each(|(i, o)| {
        let vw = field[i] as f64;
        if vw < sea {
            return;
        }
        let sl = (slope_raw[i] as f64).max(0.002);
        let a = (flow[i] as f64 / (gw * gh) as f64).max(1e-4);
        let twi = js_log(a / sl);
        let disc = js_log(1.0 + flow[i] as f64) / log_max;
        let lowland = smoothstep(0.18, 0.0, vw - sea);
        *o = clamp01(0.5 * smoothstep(-2.0, 6.0, twi) + 0.5 * disc + 0.4 * lowland) as f32;
    });
    out
}

/// `_civTerrainRuggednessD` (reference HTML line 6318): mild upland
/// (`r≈0.35`, elevation as a `[0,1]` fraction of the land band above sea
/// level) scores highest, falling off on both sides.
/// Public because [`crate::military`] is the reference's own second and
/// third caller of this exact primitive (`_umWallSpec`'s commanding-village
/// rung and `_civPlaceDefensibility`'s terrain term), and the reference
/// calls it a *shared* primitive rather than copying it.
pub fn terrain_ruggedness_d(r: f64) -> f64 {
    (1.0 - 4.0 * (r - 0.35).abs()).max(0.0)
}

/// Phase 2 economy investigation (`ECONOMY_SCOPE.md`): the reference's
/// per-settlement/per-faction economy layer turned out to be two genuinely
/// large, separately-scoped subsystems (`_civFactionAggregates`'s ~170-line
/// aggregate pass plus `_civPlaceTrade`'s multi-source orchestration, and
/// the Journey Planner's ~70 `jp*` functions, matching `ROADMAP.md`'s own
/// "consider it a sub-phase" warning) -- this is the one fully
/// self-contained piece ported so far, not the whole layer.
///
/// `_civResourceTradeBalance` (reference HTML line 24175, v1.33): the ONE
/// resource trade-threshold rule, shared by both the per-settlement
/// inspector and the faction-level Economy page after v1.33 unified two
/// drifted copies (the reference's own comment: "this is the third time
/// this shape has appeared... so the rule now lives in exactly one place
/// and both callers use it"). Pure: given a settlement's (or faction's)
/// own catchment-mean resource values and the world mean for the same
/// keys, classifies each resource as an export (mean well above world
/// average) or an import (mean well below average, and only for resources
/// this settlement actually consumes -- exporting a surplus of something
/// nobody needs isn't a trade relationship). `CONSUMED_RESOURCES` (line
/// 24263) is the subset of `CIV_RESOURCE_KEYS` an import can ever apply
/// to; the other seven keys can only ever be exports.
pub const CIV_RESOURCE_KEYS: [&str; 15] = [
    "copper",
    "tin",
    "iron",
    "gold",
    "salt",
    "timber",
    "lead",
    "silver",
    "clay",
    "buildstone",
    "flint",
    "obsidian",
    "gems",
    "sulfur",
    "alum",
];
const CIV_CONSUMED_RESOURCES: [&str; 8] = [
    "iron",
    "salt",
    "timber",
    "copper",
    "clay",
    "buildstone",
    "alum",
    "lead",
];

/// The resource keys a faction exports and imports, each in
/// `CIV_RESOURCE_KEYS` order. Both lists are empty when either input map is empty.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct TradeBalance {
    pub exports: Vec<&'static str>,
    pub imports: Vec<&'static str>,
}

/// `civResourceTradeBalance` (reference line 24180): which of the 15 resources a
/// faction's mean potential makes it export or import, judged against the world
/// mean. Rule per key, in `CIV_RESOURCE_KEYS` order: where the world mean is
/// essentially absent (`<= 0.002`) the faction exports only if its own mean is
/// above 0.05; otherwise it exports when `mine/world > 1.35` and `mine > 0.02`,
/// or imports when `mine/world < 0.65` and the key is in the consumed set. A key
/// missing from either map reads as 0. The thresholds are the reference's own.
/// Never reports an unconsumed key as an import.
pub fn civ_resource_trade_balance(
    mean: &std::collections::HashMap<&str, f64>,
    world_mean: &std::collections::HashMap<&str, f64>,
) -> TradeBalance {
    let mut out = TradeBalance::default();
    if mean.is_empty() || world_mean.is_empty() {
        return out;
    }
    for &k in CIV_RESOURCE_KEYS.iter() {
        let mine = *mean.get(k).unwrap_or(&0.0);
        let world = *world_mean.get(k).unwrap_or(&0.0);
        // `!(world > 0.002)`, not `world <= 0.002` -- deliberately mirrors
        // the reference's `!(world>0.002)` (line 24180) bit-for-bit,
        // including its NaN behaviour: `!(NaN > x)` is `true` in both JS
        // and Rust, but `NaN <= x` is `false` in Rust -- the rewrite
        // clippy suggests would silently diverge on a NaN input.
        #[allow(clippy::neg_cmp_op_on_partial_ord)]
        if !(world > 0.002) {
            // essentially absent worldwide
            if mine > 0.05 {
                out.exports.push(k);
            }
            continue;
        }
        let ratio = mine / world;
        if ratio > 1.35 && mine > 0.02 {
            out.exports.push(k);
        } else if ratio < 0.65 && CIV_CONSUMED_RESOURCES.contains(&k) {
            out.imports.push(k);
        }
    }
    out
}

/// All 15 `CIV_RESOURCE_KEYS`, unlike `resource_field`'s 9-key
/// `SUIT_RESOURCE_KEYS` subset -- a separate accessor rather than widening
/// `resource_field` itself, since every existing caller of that function
/// only ever needs the ore subset and this project's own convention is to
/// add a new function rather than change an existing one's contract mid-use
/// (`cartalith-rust-conventions`).
fn resource_field_all<'a>(res: &'a ResourcePotentials, key: &str) -> &'a [f32] {
    match key {
        "copper" => &res.copper,
        "tin" => &res.tin,
        "iron" => &res.iron,
        "gold" => &res.gold,
        "salt" => &res.salt,
        "timber" => &res.timber,
        "lead" => &res.lead,
        "silver" => &res.silver,
        "clay" => &res.clay,
        "buildstone" => &res.buildstone,
        "flint" => &res.flint,
        "obsidian" => &res.obsidian,
        "gems" => &res.gems,
        "sulfur" => &res.sulfur,
        "alum" => &res.alum,
        other => panic!("resource_field_all: unknown key {other}"),
    }
}

/// `_civFactionAggregates`'s own `worldResourceSum`/`worldMeanResource`
/// computation (reference lines 23640/23658), extracted as a standalone
/// pure function -- the full 165-line `_civFactionAggregates` (territory
/// aggregation, five-axis "power" heuristic, sector output) is real future
/// scope (`ECONOMY_SCOPE.md`), but this one piece is genuinely
/// self-contained: a land-cell mean over `CIV_RESOURCE_KEYS`, independent
/// of territory/faction ownership. `_civPlaceTrade`'s own `worldMean`
/// argument (reference line 24464: `agg.worldMeanResource`) reuses this
/// exact value, confirming it's the right unit to extract rather than
/// reimplementing a second copy.
pub fn civ_world_mean_resources(
    res: &ResourcePotentials,
    field: &[f32],
    sea: f64,
) -> std::collections::HashMap<&'static str, f64> {
    let land: Vec<usize> = field
        .iter()
        .enumerate()
        .filter(|&(_, &h)| (h as f64) >= sea)
        .map(|(i, _)| i)
        .collect();
    let mut out = std::collections::HashMap::with_capacity(CIV_RESOURCE_KEYS.len());
    if land.is_empty() {
        for &k in CIV_RESOURCE_KEYS.iter() {
            out.insert(k, 0.0);
        }
        return out;
    }
    for &k in CIV_RESOURCE_KEYS.iter() {
        let f = resource_field_all(res, k);
        let sum: f64 = land.iter().map(|&i| f[i] as f64).sum();
        out.insert(k, sum / land.len() as f64);
    }
    out
}

/// `_CIV_CATCHMENT_KM2` (reference line 23407): per-tier catchment area in
/// km². All six reference entries, `metropolis` included since
/// [`civ_select_metropolises`] now produces that tier.
pub fn civ_catchment_km2(kind: SettlementKind) -> f64 {
    match kind {
        SettlementKind::Hamlet => 6.0,
        SettlementKind::Village => 25.0,
        SettlementKind::Town => 150.0,
        SettlementKind::City => 800.0,
        SettlementKind::Capital => 1400.0,
        SettlementKind::Metropolis => 2500.0,
    }
}

/// `_civCatchmentRadiusRaw`/`_civCatchmentRadiusCells` (reference lines
/// 23481-23487): area of a circle -> radius in cells, at least 1.
pub fn civ_catchment_radius_cells(cat_km2: f64, map_width_km: f64, gw: usize) -> usize {
    let cell_km = map_width_km / gw as f64;
    let raw = (cat_km2 / std::f64::consts::PI).sqrt() / cell_km.max(1e-6);
    raw.round().max(1.0) as usize
}

/// `_civPlaceResourceContext` (reference line 24567): windowed mean of
/// `CIV_RESOURCE_KEYS` over the land cells within `radius_cells` of
/// `(x, y)` -- a settlement's produced/nearby resource profile, world-wrap
/// aware. Pure read over already-computed fields, same fixed-radius idiom
/// this crate already uses elsewhere (`_civCatchmentDensityMean`'s Rust
/// analogue).
///
/// **The centre is signed, and that is load-bearing.** The reference reads
/// `Math.round(p.x)`/`Math.round(p.y)` off the settlement *unclamped*, and
/// then drops each out-of-range `xx`/`yy` individually inside the loop --
/// so a site half a radius past the edge contributes only the part of its
/// window that is on the grid, and a site well past it contributes nothing
/// at all (`n === 0`, every mean `0`). Taking a `usize` centre forced the
/// caller to clamp first, which recentres the window instead of trimming it;
/// the block-2 golden's `pastTheEdge` profile caught exactly that, reading
/// `resources[timber] = 0.569` where the reference reports `0`.
#[allow(clippy::too_many_arguments)]
pub fn civ_place_resource_context(
    res: &ResourcePotentials,
    field: &[f32],
    gw: usize,
    gh: usize,
    sea: f64,
    x: i64,
    y: i64,
    radius_cells: usize,
    world_wrap: bool,
) -> std::collections::HashMap<&'static str, f64> {
    let r = radius_cells.max(1) as i64;
    let r2 = r * r;
    let (x0, y0) = (x, y);
    let mut cells = Vec::new();
    for dy in -r..=r {
        // `saturating_add`, because a caller may hand over a coordinate that
        // came from `f64 as i64` and so saturated at the extremes; a
        // saturated sum is still out of `0..gh`, which is the reference's
        // own answer for a point that far away.
        let yy = y0.saturating_add(dy);
        if yy < 0 || yy >= gh as i64 {
            continue;
        }
        for dx in -r..=r {
            if dx * dx + dy * dy > r2 {
                continue;
            }
            let mut xx = x0.saturating_add(dx);
            if world_wrap {
                xx = ((xx % gw as i64) + gw as i64) % gw as i64;
            } else if xx < 0 || xx >= gw as i64 {
                continue;
            }
            let i = yy as usize * gw + xx as usize;
            if (field[i] as f64) < sea {
                continue;
            }
            cells.push(i);
        }
    }
    let mut out = std::collections::HashMap::with_capacity(CIV_RESOURCE_KEYS.len());
    for &k in CIV_RESOURCE_KEYS.iter() {
        let f = resource_field_all(res, k);
        let mean = if cells.is_empty() {
            0.0
        } else {
            cells.iter().map(|&i| f[i] as f64).sum::<f64>() / cells.len() as f64
        };
        out.insert(k, mean);
    }
    out
}

// ===================== Faction aggregates (`ECONOMY_SCOPE.md`) =====================
//
// `_civFactionAggregates` (reference line 23575, v1.16, extended by v1.55's
// "Territory Fit"). The reference's own header comment (line 23530) is the
// scope statement: *"Pure UI/data-exposure layer ... NOT new simulation.
// Every number below is either a direct read of existing state ... a cheap
// on-demand aggregation of already-computed per-cell fields ... or an
// explicitly-labeled heuristic composite"*. Ported as exactly that: one
// `O(GW*GH + nPlaces)` pass over fields this crate already builds, no new
// simulation and no new upstream stage.
//
// **What the port does not have, and how that is handled.** Two of the
// reference's per-settlement reads have no equivalent anywhere in this
// workspace (verified by grep across every crate, 2026-09-03):
// `p.tradeVolume` and `p.economicImportance`, persisted by the reference's own
// Auto-Populate/Generate-Roads passes, which this port has not ported.
//
// **The other two now do, and this comment claimed otherwise until
// 2026-09-03.** `_umInferWalls` is [`crate::military::um_infer_walls`] -- in
// this crate, a hundred lines of Rust away, golden-verified -- and
// `p.specialisation` is a real per-settlement field in `cartalith-godot`'s
// `civ_roster_bridge::PlaceExtrasTable`, written by the ED-03 place editor and
// persisted across a save. `civ_military_bridge::defences` composes both into
// its `FactionPlace` rows today, which is exactly what the reference's own
// aggregate pass does (`if(_umInferWalls(p)) b.fortifiedCount++`).
//
// None of the four is invented here: all are caller-supplied fields on
// [`FactionPlace`], defaulting to zero/`None`/`false` -- which is precisely
// what the reference itself computes for a place that lacks them
// (`p.tradeVolume||0`, `CIV_PRIMARY_SPECIALISATION[undefined]||'craft'`). A
// caller with real values gets the real aggregation, and
// `FactionPlace::from_settlement` fills the defaults explicitly rather than
// pretending, because `NamedSettlement` alone carries none of them.
//
// **Resource residency.** `resources` is `Option`, mirroring the
// reference's own nullable `pots` (`const pots=(typeof
// currentResourcePotentials==='function')?currentResourcePotentials():null`
// and every use of it guarded by `if(pots)`). That is not a convenience:
// the full 15-key `CIV_RESOURCE_KEYS` aggregation is the *only* part of
// this function that needs the six fields `compute_civilisation()` frees
// (clay/buildstone/flint/obsidian/sulfur/alum, `MEMORY_OPTIMIZATION_SCOPE.md`),
// and the terrain-mix half -- the half that actually unblocks
// `civ_culture_terrain_fit` -- needs no resource field at all. So a caller
// that only wants Territory Fit passes `None` and the memory decision never
// comes up; a caller that wants the resource means must keep them resident
// past `assign_territory`, which is a one-line move of that free and a
// deliberate choice for whoever adds that caller, not something taken here
// on speculation.

/// `CIV_PRIMARY_SPECIALISATION` (reference line 23553): the specialisation
/// keys that map onto a named primary-sector total. Every other
/// specialisation (`none`/`vineyard`/`trade_hub`/`monastic`/`garrison`, and
/// an absent one) folds into `craft` -- the one sector with no direct
/// backing signal, which the reference itself labels "(approximate)".
pub const CIV_PRIMARY_SPECIALISATION: [(&str, &str); 5] = [
    ("fishing", "fishing"),
    ("grain", "agriculture"),
    ("pastoral", "livestock"),
    ("timber", "forestry"),
    ("mining", "mining"),
];

/// `CIV_TAX_RATE` (reference line 23557): per-tier tax rate on population,
/// an administrative-capacity heuristic, not a simulated fiscal model. The
/// reference's table has ten entries; this port's `SettlementKind` has the
/// six tiers the pipeline actually produces (five from `place_settlements`,
/// plus `Metropolis` from [`civ_select_metropolises`]) and their rates match
/// exactly. The four the port does not model (monastery 0.03, fortress 0.04,
/// university 0.06, industrial 0.08) are listed here for provenance but not
/// approximated, and the reference's `!=null?...:0.04` fallback is
/// unreachable through an exhaustive enum.
pub fn civ_tax_rate(kind: SettlementKind) -> f64 {
    match kind {
        SettlementKind::Hamlet => 0.02,
        SettlementKind::Village => 0.03,
        SettlementKind::Town => 0.05,
        SettlementKind::City => 0.07,
        SettlementKind::Capital => 0.09,
        SettlementKind::Metropolis => 0.10,
    }
}

/// `CIV_SETTLEMENT_CLASSES[].rank` (reference line 14674) for the six tiers
/// this port models. `CIV_MAX_TIER_RANK` is 5 -- the reference's `maxRank`
/// is `Math.max(1, ...CIV_SETTLEMENT_CLASSES.map(c=>c.rank))` over its
/// *full* ten-entry table, whose top entry is `metropolis` at rank 5. That
/// was already the value here before `Metropolis` existed as a variant
/// (normalising by 4 would have inflated every faction's `capitalTierNorm`
/// by 25%); it is now also this port's own highest rank, so the two agree.
fn civ_tier_rank(kind: SettlementKind) -> f64 {
    match kind {
        SettlementKind::Hamlet => 0.0,
        SettlementKind::Village => 1.0,
        SettlementKind::Town => 2.0,
        SettlementKind::City => 3.0,
        SettlementKind::Capital => 4.0,
        SettlementKind::Metropolis => 5.0,
    }
}
/// The reference's `maxRank` (5, the `metropolis` tier over its full ten-entry
/// table), the divisor for `capitalTierNorm`. See `civ_tier_rank` above for why
/// it is 5 and not 4.
const CIV_MAX_TIER_RANK: f64 = 5.0;

// One implementation of each of these now lives in `cartalith-jsmath`, the
// workspace's dependency-free leaf crate (`JS_SEMANTICS_AUDIT.md`
// recommendation #2). They were written independently in five crates and had
// already drifted apart in three measurable ways (§3).
//
// `js_min`/`js_max` propagate NaN where Rust's `f64::min`/`f64::max` absorb it:
// the whole power breakdown below is `Math.max(0,Math.min(1,...))`, so a `NaN`
// reaching it (an empty faction's `0/0` mean, a `NaN` density cell) must come
// out `NaN` rather than silently clamping to a plausible-looking number.
// `js_num_or_zero`/`js_truthy_num` are JS's falsiness of `NaN`, which the
// reference relies on at every `p.pop||0` and `maxPop ? ... : 0`.
use cartalith_jsmath::{js_max, js_min, js_num_or_zero, js_truthy_num};

/// `_civOceanDistField` (reference line 22450): the cached chamfer distance
/// transform to the nearest **ocean** cell (`wb[i]===1`, ocean only -- lakes
/// are not coast, matching `_civIsCoastal`'s own convention). Falls back to
/// `field[i] < sea` when no water-body classification is available, exactly
/// as the reference's `wb?...:...` does. `wrap` (RX-07): an ocean across the seam of a whole-world map is near; the
/// reference does not see it, so a golden test passes `false`.
pub fn civ_ocean_dist_field(
    water_bodies: Option<&[u8]>,
    field: &[f32],
    gw: usize,
    gh: usize,
    sea: f64,
    wrap: bool,
) -> Vec<f32> {
    let n = gw * gh;
    let mut src = vec![0u8; n];
    for (i, s) in src.iter_mut().enumerate() {
        *s = match water_bodies {
            Some(wb) => u8::from(wb[i] == 1),
            None => u8::from((field[i] as f64) < sea),
        };
    }
    chamfer_dist(&src, gw, gh, wrap)
}

/// The five terrain-mix axes (`_civFactionAggregates`'s v1.55 Territory Fit),
/// in the reference's own `worldTerrainSum` declaration order. These are the
/// keys `civ_culture_terrain_fit` looks up.
pub const CIV_TERRAIN_MIX_KEYS: [&str; 5] = ["river", "coast", "arid", "forest", "hills"];

/// A settlement as `_civFactionAggregates`'s `state.places` loop reads it.
///
/// `trade_volume`/`economic_importance` have no producer in this port;
/// `specialisation` and `fortified` **do** -- `cartalith-godot`'s
/// `civ_military_bridge::defences` fills both off
/// `civ_roster_bridge::PlaceExtrasTable` plus
/// [`crate::military::um_infer_walls`]. See this section's own header comment.
/// The zero/`None`/`false` defaults reproduce the reference's behaviour for a
/// place that lacks the fields, which is what `from_settlement` builds -- a
/// caller with a source for them sets them instead.
///
/// The reference filters `p.category!=='settlement'` before this point;
/// this port has no non-settlement place category, so callers simply do not
/// put one in the slice.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FactionPlace<'a> {
    pub faction: i32,
    pub pop: f64,
    pub kind: SettlementKind,
    pub trade_volume: f64,
    pub economic_importance: f64,
    pub specialisation: Option<&'a str>,
    pub fortified: bool,
}

impl FactionPlace<'_> {
    /// This port's real settlement data, with every field it does not have
    /// left at the reference's own absent-field value.
    pub fn from_settlement(s: &NamedSettlement) -> Self {
        FactionPlace {
            faction: s.placement.faction,
            pop: s.pop as f64,
            kind: s.placement.kind,
            trade_volume: 0.0,
            economic_importance: 0.0,
            specialisation: None,
            fortified: false,
        }
    }
}

/// The five-axis "power" composite. **Explicitly a labeled heuristic, never
/// a simulation** -- the reference's own words; `cultural` is a
/// population-proportional placeholder because no spread/assimilation model
/// exists, and `religious` is the same expression gated on the faction
/// having a religion at all.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct FactionPower {
    pub military: f64,
    pub economic: f64,
    pub political: f64,
    pub cultural: f64,
    pub religious: f64,
    pub overall: f64,
}

/// Primary-sector production proxy, weighted by the reference's own
/// `tradeVolume` formula (`pop*(0.4+0.6*economicImportance)`) -- a
/// production proxy reusing an established shape, not a new model.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SectorOutput {
    pub fishing: f64,
    pub agriculture: f64,
    pub livestock: f64,
    pub forestry: f64,
    pub mining: f64,
    pub craft: f64,
}

impl SectorOutput {
    /// `Object.values(b.sectorOutput).reduce((s,v)=>s+v,0)` -- declaration
    /// order, which is the summation order, which is the float result.
    fn total(&self) -> f64 {
        ((((self.fishing + self.agriculture) + self.livestock) + self.forestry) + self.mining)
            + self.craft
    }

    /// Adds `v` to the named sector's output; a sector name that is not one of the
    /// five primary sectors is accumulated into `craft`, so no production is
    /// dropped. The caller already defaults a faction with no specialisation to
    /// `"craft"`, and this fallback also covers any unrecognised name.
    fn add(&mut self, sector: &str, v: f64) {
        match sector {
            "fishing" => self.fishing += v,
            "agriculture" => self.agriculture += v,
            "livestock" => self.livestock += v,
            "forestry" => self.forestry += v,
            "mining" => self.mining += v,
            _ => self.craft += v,
        }
    }
}

/// One faction's row of `_civFactionAggregates`' `byFaction` output.
#[derive(Debug, Clone, PartialEq)]
pub struct FactionAggregate {
    pub pop: f64,
    pub territory_km2: f64,
    pub food_production_capacity: f64,
    pub food_surplus: f64,
    pub trade_volume: f64,
    pub mean_importance: f64,
    pub fortified_fraction: f64,
    pub settlement_count: usize,
    /// Index into the caller's `places` slice, `_civFactionCapital`'s pick.
    pub capital: Option<usize>,
    pub resource_potential: std::collections::HashMap<&'static str, f64>,
    pub power: FactionPower,
    pub tax_income: f64,
    pub imports: Vec<&'static str>,
    pub exports: Vec<&'static str>,
    pub strategic_resources: Vec<&'static str>,
    pub sector_output: SectorOutput,
    pub craft_share: f64,
    pub terrain_mix: std::collections::HashMap<&'static str, f64>,
}

/// `_civFactionAggregates`' full return value.
#[derive(Debug, Clone, PartialEq)]
pub struct FactionAggregates {
    pub by_faction: Vec<FactionAggregate>,
    pub max_pop: f64,
    pub max_trade_volume: f64,
    pub max_territory_km2: f64,
    pub max_settlement_count: usize,
    pub world_mean_resource: std::collections::HashMap<&'static str, f64>,
    pub world_mean_terrain: std::collections::HashMap<&'static str, f64>,
}

/// Everything `_civFactionAggregates` reads out of module state, threaded
/// explicitly. Every `Option` here is a real `null` guard in the reference,
/// not a Rust convenience -- `dens`, `pots`, `terr`, `_tmBio`, `flowField`
/// and `_tmOceanDT` are each separately allowed to be absent there, and each
/// absence has its own defined behaviour (no food capacity, no resource
/// means, world sums only and no per-faction rows, biome index 0, no river
/// cells, no coast cells respectively).
#[derive(Clone, Copy)]
pub struct FactionAggregatesInput<'a> {
    /// `CIV_FACTIONS.length` -- index 0 is "Unclaimed" and, per the
    /// reference's own `if(f<=0||f>=nF) continue`, never accumulates
    /// territory (it can still accumulate settlements).
    pub faction_count: usize,
    pub gw: usize,
    pub gh: usize,
    pub sea: f64,
    pub map_width_km: f64,
    pub field: &'a [f32],
    /// `civTerritory`: faction index per cell, `0` = unclaimed.
    pub territory: Option<&'a [i32]>,
    /// `currentPopulationDensity()` (persons/km^2).
    pub density: Option<&'a [f32]>,
    pub resources: Option<&'a ResourcePotentials>,
    /// `buildBiomeRaster()`.
    pub biome: Option<&'a [u8]>,
    /// `flowField` plus `riverFlowThresh(GW,GH)` -- a cell is "river" when
    /// its discharge exceeds the threshold.
    pub flow: Option<&'a [f32]>,
    pub flow_thresh: f64,
    /// `_civOceanDistField()` (see [`civ_ocean_dist_field`]).
    pub ocean_dist: Option<&'a [f32]>,
    /// `civFactionReligion[f] !== 'none'`, per faction. Absent (or short)
    /// means every faction is on the reference's own module-load default
    /// `'none'`, which zeroes the religious axis.
    pub faction_has_religion: Option<&'a [bool]>,
}

/// `_civFactionAggregates` (reference line 23575). See this section's header
/// comment for what is and is not ported, and why.
///
/// Deliberately **not** cached: the reference memoises on
/// `[_civAggGen,_civTerrGen,_fieldGen,CIV_FACTIONS.length]` because it is
/// called from UI render paths that can fire many times per interaction.
/// A pure function with explicit inputs has no such call pattern and no
/// module state to key a cache on; a caller that needs one caches the
/// result it already holds.
pub fn civ_faction_aggregates(
    input: &FactionAggregatesInput,
    places: &[FactionPlace],
) -> FactionAggregates {
    let n_f = input.faction_count;
    let (gw, gh, sea) = (input.gw, input.gh, input.sea);
    let n = gw * gh;
    let cell_km = input.map_width_km / gw as f64;
    let cell_km2 = cell_km * cell_km;

    // The reference's v1.55 "called before any world exists" guard
    // (`field.length!==GW*GH`). Its companion `plates.length` check is a
    // JS boot-order artifact with no analogue here -- this function cannot
    // be reached before its inputs are built. Note `worldMeanResource` is
    // `{}` (genuinely empty, not zero-filled) on this path, while
    // `worldMeanTerrain` is zero-filled; that asymmetry is the reference's.
    if input.field.len() != n || n == 0 {
        let empty_terrain: std::collections::HashMap<&'static str, f64> =
            CIV_TERRAIN_MIX_KEYS.iter().map(|&k| (k, 0.0)).collect();
        return FactionAggregates {
            by_faction: (0..n_f)
                .map(|_| FactionAggregate {
                    pop: 0.0,
                    territory_km2: 0.0,
                    food_production_capacity: 0.0,
                    food_surplus: 0.0,
                    trade_volume: 0.0,
                    mean_importance: 0.0,
                    fortified_fraction: 0.0,
                    settlement_count: 0,
                    capital: None,
                    resource_potential: std::collections::HashMap::new(),
                    power: FactionPower::default(),
                    tax_income: 0.0,
                    imports: Vec::new(),
                    exports: Vec::new(),
                    strategic_resources: Vec::new(),
                    sector_output: SectorOutput::default(),
                    craft_share: 0.0,
                    terrain_mix: empty_terrain.clone(),
                })
                .collect(),
            max_pop: 0.0,
            max_trade_volume: 0.0,
            max_territory_km2: 0.0,
            max_settlement_count: 0,
            world_mean_resource: std::collections::HashMap::new(),
            world_mean_terrain: empty_terrain,
        };
    }

    // ---- accumulators, one row per faction ----
    const NK: usize = CIV_RESOURCE_KEYS.len();
    let mut territory_cells = vec![0f64; n_f];
    let mut food_capacity = vec![0f64; n_f];
    let mut resource_sum = vec![[0f64; NK]; n_f];
    let mut terrain_cells = vec![[0f64; 5]; n_f]; // river, coast, arid, forest, hills
    let mut world_resource_sum = [0f64; NK];
    let mut world_terrain_sum = [0f64; 5];
    let mut world_land_cells = 0f64;

    // `terr=(civTerritory&&civTerritory.length===GW*GH)?civTerritory:null`
    // (reference line 23636). A wrong-length raster is treated as absent,
    // not indexed into -- the reference guards it because a resolution
    // change can leave a stale one behind, and here it is also the
    // difference between "no per-faction rows" and a panic.
    let territory = input.territory.filter(|t| t.len() == n);
    let res_fields: Option<Vec<&[f32]>> = input.resources.map(|r| {
        CIV_RESOURCE_KEYS
            .iter()
            .map(|&k| resource_field_all(r, k))
            .collect()
    });
    // `_tmElevDenom=Math.max(1e-6,1-sea)`.
    let elev_denom = js_max(1e-6, 1.0 - sea);

    for i in 0..n {
        if (input.field[i] as f64) < sea {
            continue;
        }
        world_land_cells += 1.0;
        if let Some(rf) = res_fields.as_ref() {
            for k in 0..NK {
                world_resource_sum[k] += rf[k][i] as f64;
            }
        }
        let is_river = input
            .flow
            .is_some_and(|f| (f[i] as f64) > input.flow_thresh);
        let is_coast = input.ocean_dist.is_some_and(|d| (d[i] as f64) <= 1.5);
        let bi = input.biome.map_or(0u8, |b| b[i]);
        let is_arid = bi == BIOME_DESERT || bi == BIOME_SAVANNA || bi == BIOME_TROP_DRY;
        let is_forest = bi == BIOME_CONIFER
            || bi == BIOME_TEMP_FOREST
            || bi == BIOME_TEMP_RAIN
            || bi == BIOME_TROP_WET;
        // `_civPlaceDefensibility`'s own mild-upland relative-elevation cut,
        // reused rather than inventing a second "hills" threshold.
        let is_hill = ((input.field[i] as f64 - sea) / elev_denom) > 0.35;
        let flags = [is_river, is_coast, is_arid, is_forest, is_hill];
        for (t, &on) in world_terrain_sum.iter_mut().zip(flags.iter()) {
            if on {
                *t += 1.0;
            }
        }
        let Some(terr) = territory else { continue };
        let f = terr[i];
        if f <= 0 || f as usize >= n_f {
            continue;
        }
        let f = f as usize;
        territory_cells[f] += 1.0;
        if let Some(d) = input.density {
            food_capacity[f] += d[i] as f64 * cell_km2;
        }
        if let Some(rf) = res_fields.as_ref() {
            for k in 0..NK {
                resource_sum[f][k] += rf[k][i] as f64;
            }
        }
        for (t, &on) in terrain_cells[f].iter_mut().zip(flags.iter()) {
            if on {
                *t += 1.0;
            }
        }
    }

    let mut world_mean_resource: std::collections::HashMap<&'static str, f64> =
        std::collections::HashMap::with_capacity(NK);
    for (k, &key) in CIV_RESOURCE_KEYS.iter().enumerate() {
        world_mean_resource.insert(
            key,
            if world_land_cells > 0.0 {
                world_resource_sum[k] / world_land_cells
            } else {
                0.0
            },
        );
    }
    let mut world_mean_terrain: std::collections::HashMap<&'static str, f64> =
        std::collections::HashMap::with_capacity(5);
    for (t, &key) in CIV_TERRAIN_MIX_KEYS.iter().enumerate() {
        world_mean_terrain.insert(
            key,
            if world_land_cells > 0.0 {
                world_terrain_sum[t] / world_land_cells
            } else {
                0.0
            },
        );
    }
    let territory_km2: Vec<f64> = territory_cells
        .iter()
        .map(|&c| js_round(c * cell_km2))
        .collect();

    // ---- one pass over places ----
    let mut pop = vec![0f64; n_f];
    let mut trade_volume = vec![0f64; n_f];
    let mut importance_sum = vec![0f64; n_f];
    let mut tax_income = vec![0f64; n_f];
    let mut settlement_count = vec![0usize; n_f];
    let mut fortified_count = vec![0usize; n_f];
    let mut sector_output = vec![SectorOutput::default(); n_f];
    for p in places {
        let fid = p.faction;
        if fid < 0 || fid as usize >= n_f {
            continue;
        }
        let f = fid as usize;
        // `pop=p.pop||0`, `p.tradeVolume||0`, `p.economicImportance||0` --
        // see [`js_num_or_zero`] for why the coercion is load-bearing.
        let p_pop = js_num_or_zero(p.pop);
        let p_imp = js_num_or_zero(p.economic_importance);
        settlement_count[f] += 1;
        pop[f] += p_pop;
        trade_volume[f] += js_num_or_zero(p.trade_volume);
        importance_sum[f] += p_imp;
        if p.fortified {
            fortified_count[f] += 1;
        }
        tax_income[f] += p_pop * civ_tax_rate(p.kind);
        let prod_weight = p_pop * (0.4 + 0.6 * p_imp);
        let sector = p
            .specialisation
            .and_then(|s| {
                CIV_PRIMARY_SPECIALISATION
                    .iter()
                    .find(|&&(k, _)| k == s)
                    .map(|&(_, v)| v)
            })
            .unwrap_or("craft");
        sector_output[f].add(sector, prod_weight);
    }

    // `_civFactionCapital` (reference line 23566): highest-pop settlement of
    // kind capital/metropolis if the faction has one, else highest-pop of any
    // kind. Strict `>` -- a tie keeps the earlier place, matching the
    // reference's own `if((p.pop||0)>(best.pop||0))`.
    let capital: Vec<Option<usize>> = (0..n_f)
        .map(|f| {
            let list: Vec<usize> = places
                .iter()
                .enumerate()
                .filter(|(_, p)| p.faction == f as i32)
                .map(|(i, _)| i)
                .collect();
            if list.is_empty() {
                return None;
            }
            let seats: Vec<usize> = list
                .iter()
                .copied()
                .filter(|&i| {
                    matches!(
                        places[i].kind,
                        SettlementKind::Capital | SettlementKind::Metropolis
                    )
                })
                .collect();
            let pool = if seats.is_empty() { &list } else { &seats };
            let mut best = pool[0];
            for &i in pool {
                if js_num_or_zero(places[i].pop) > js_num_or_zero(places[best].pop) {
                    best = i;
                }
            }
            Some(best)
        })
        .collect();

    let mut max_pop = 0f64;
    let mut max_trade_volume = 0f64;
    let mut max_territory_km2 = 0f64;
    let mut max_settlement_count = 0usize;
    for f in 0..n_f {
        max_pop = js_max(max_pop, pop[f]);
        max_trade_volume = js_max(max_trade_volume, trade_volume[f]);
        max_territory_km2 = js_max(max_territory_km2, territory_km2[f]);
        max_settlement_count = max_settlement_count.max(settlement_count[f]);
    }

    let by_faction = (0..n_f)
        .map(|f| {
            let norm_pop = if js_truthy_num(max_pop) {
                pop[f] / max_pop
            } else {
                0.0
            };
            let norm_trade = if js_truthy_num(max_trade_volume) {
                trade_volume[f] / max_trade_volume
            } else {
                0.0
            };
            let norm_terr = if js_truthy_num(max_territory_km2) {
                territory_km2[f] / max_territory_km2
            } else {
                0.0
            };
            let norm_settle = if max_settlement_count != 0 {
                settlement_count[f] as f64 / max_settlement_count as f64
            } else {
                0.0
            };
            let fortified_fraction = if settlement_count[f] != 0 {
                fortified_count[f] as f64 / settlement_count[f] as f64
            } else {
                0.0
            };
            let mean_importance = if settlement_count[f] != 0 {
                importance_sum[f] / settlement_count[f] as f64
            } else {
                0.0
            };
            let cap_rank = capital[f].map_or(0.0, |i| civ_tier_rank(places[i].kind));
            let capital_tier_norm = cap_rank / CIV_MAX_TIER_RANK;

            // Power breakdown (0-100 each) -- explicitly heuristic, never
            // presented as simulated (the reference's own words).
            let military = 100.0
                * js_max(
                    0.0,
                    js_min(
                        1.0,
                        0.45 * norm_pop + 0.35 * fortified_fraction + 0.20 * capital_tier_norm,
                    ),
                );
            let economic = 100.0
                * js_max(
                    0.0,
                    js_min(
                        1.0,
                        0.40 * norm_trade + 0.30 * norm_pop + 0.30 * mean_importance,
                    ),
                );
            let political = 100.0
                * js_max(
                    0.0,
                    js_min(
                        1.0,
                        0.35 * norm_terr
                            + 0.30 * capital_tier_norm
                            + 0.20 * norm_settle
                            + 0.15 * mean_importance,
                    ),
                );
            let cultural = 100.0 * js_max(0.0, js_min(1.0, 0.7 * norm_pop + 0.3 * norm_settle));
            let has_religion = input
                .faction_has_religion
                .and_then(|r| r.get(f).copied())
                .unwrap_or(false);
            let religious = if has_religion {
                100.0 * js_max(0.0, js_min(1.0, 0.7 * norm_pop + 0.3 * norm_settle))
            } else {
                0.0
            };
            let overall = (military + economic + political + cultural + religious) / 5.0;

            let mut resource_mean: std::collections::HashMap<&'static str, f64> =
                std::collections::HashMap::with_capacity(NK);
            for (k, &key) in CIV_RESOURCE_KEYS.iter().enumerate() {
                resource_mean.insert(
                    key,
                    if territory_cells[f] != 0.0 {
                        resource_sum[f][k] / territory_cells[f]
                    } else {
                        0.0
                    },
                );
            }
            let food_surplus = js_round(food_capacity[f] - pop[f]);
            let bal = civ_resource_trade_balance(&resource_mean, &world_mean_resource);
            let mut exports = bal.exports;
            let mut imports = bal.imports;
            if food_surplus > 0.0 {
                exports.push("food");
            } else if food_surplus < 0.0 {
                imports.push("food");
            }
            let strategic_resources: Vec<&'static str> = CIV_RESOURCE_KEYS
                .iter()
                .copied()
                .filter(|k| resource_mean.get(k).copied().unwrap_or(0.0) > 0.4)
                .collect();
            let sector_total = sector_output[f].total();
            let craft_share = if js_truthy_num(sector_total) {
                sector_output[f].craft / sector_total
            } else {
                0.0
            };
            let mut terrain_mix: std::collections::HashMap<&'static str, f64> =
                std::collections::HashMap::with_capacity(5);
            for (t, &key) in CIV_TERRAIN_MIX_KEYS.iter().enumerate() {
                terrain_mix.insert(
                    key,
                    if territory_cells[f] != 0.0 {
                        terrain_cells[f][t] / territory_cells[f]
                    } else {
                        0.0
                    },
                );
            }

            FactionAggregate {
                pop: js_round(pop[f]),
                territory_km2: territory_km2[f],
                food_production_capacity: js_round(food_capacity[f]),
                food_surplus,
                trade_volume: js_round(trade_volume[f]),
                mean_importance,
                fortified_fraction,
                settlement_count: settlement_count[f],
                capital: capital[f],
                resource_potential: resource_mean,
                power: FactionPower {
                    military,
                    economic,
                    political,
                    cultural,
                    religious,
                    overall,
                },
                tax_income: js_round(tax_income[f]),
                imports,
                exports,
                strategic_resources,
                sector_output: sector_output[f],
                craft_share,
                terrain_mix,
            }
        })
        .collect();

    FactionAggregates {
        by_faction,
        max_pop,
        max_trade_volume,
        max_territory_km2,
        max_settlement_count,
        world_mean_resource,
        world_mean_terrain,
    }
}

/// `SUIT_W_BASE` (reference line 6307): the five-weight legacy set used
/// only when `ctx` is absent -- `currentSettlementSuitability()` always
/// supplies `ctx`, so production never takes this branch, but it's ported
/// for completeness/testability the way the reference itself keeps it
/// callable with the original 8 arguments.
const SUIT_W_BASE_K: f64 = 0.35;
/// Legacy water-access weight (reference line 6307).
const SUIT_W_BASE_W: f64 = 0.25;
/// Legacy flatness (`1 - slope/slope_max`) weight (reference line 6307).
const SUIT_W_BASE_A: f64 = 0.15;
/// Legacy terrain-form weight (reference line 6307).
const SUIT_W_BASE_D: f64 = 0.10;
/// Legacy "water bonus" weight (reference line 6307), applied to
/// `min(1, 1.2 * water)` on top of the other four.
const SUIT_W_BASE_C: f64 = 0.15;

/// `SUIT_W_FULL` (reference line 6308) -- the real, production weight set.
pub const SUIT_W_FULL_K: f64 = 0.35;
/// Production water-access weight (reference line 6308).
pub const SUIT_W_FULL_W: f64 = 0.20;
/// Production flatness weight (reference line 6308).
pub const SUIT_W_FULL_A: f64 = 0.15;
/// Production terrain-form weight (reference line 6308).
pub const SUIT_W_FULL_D: f64 = 0.10;
/// Additive farmland-opportunity weight (reference line 6308).
pub const SUIT_W_FULL_AGRI: f64 = 0.12;
/// Additive buildable-ground weight (reference line 6308).
pub const SUIT_W_FULL_BUILD: f64 = 0.08;
/// Additive coastal-access weight (reference line 6308).
pub const SUIT_W_FULL_COAST: f64 = 0.14;
/// Additive river weight (reference line 6308).
pub const SUIT_W_FULL_RIVER: f64 = 0.14;
/// Additive lake weight (reference line 6308).
pub const SUIT_W_FULL_LAKE: f64 = 0.06;
/// Additive minerals weight (reference line 6308).
pub const SUIT_W_FULL_MINERAL: f64 = 0.08;
/// Additive route-corridor weight (reference line 6308).
pub const SUIT_W_FULL_CORRIDOR: f64 = 0.08;
/// Flood-risk weight, applied as a **subtracted** penalty (reference line
/// 6308).
pub const SUIT_W_FULL_FLOOD: f64 = 0.14;
/// Islet-penalty weight, applied as a **subtracted** penalty (reference line 6308;
/// the term arrived in the reference's v1.40).
pub const SUIT_W_FULL_ISLET: f64 = 0.30;

/// How far a real traced river reaches, in grid cells, before
/// [`build_river_reach`] falls to zero -- Ruling N (`LARGE_ITEM_RULINGS.md`,
/// 2026-09-20), which replaced the river term's raw `flow`/Strahler sample
/// at the settlement's own cell with real-geometry proximity.
///
/// **Not the reference's, because the reference has no distance-based river
/// term to take it from.** `5.0` is the ramp its *coastal* term already uses
/// in this same function (`coast = 1 - dist/5` over `build_coast_sdf`'s cell
/// distances, reference line 6349 (v2.10) / 6375 (v2.11)), reused so the two waterfront terms stay
/// the same shape in the same units. Ruling N's coastal half has since
/// landed as [`SUIT_COAST_REACH_CELLS`], which is the same `5.0` for the
/// same reason -- the two are deliberately equal, not coincidentally so.
///
/// Resolution-dependent, exactly as that coastal term already is: 5 cells is
/// ~2 km at 2 048 cells over 800 km and ~16 km at 256. Left that way
/// deliberately -- making one waterfront term scale-aware while its twin is
/// not would be a second divergence, undisclosed and unruled.
pub const SUIT_RIVER_REACH_CELLS: f64 = 5.0;

/// `buildSettlementSuitability`'s own Strahler ladder (reference line 6345),
/// unchanged: order >= 4 is a main stem, 3 a river, 2 a stream, and 1 or 0
/// nothing this term rewards.
///
/// Ruling N changes only **where** it is read -- at the nearest cell of a
/// real traced polyline rather than at the settlement's own cell -- not what
/// it says about a given order.
fn river_order_tier(order: i16) -> f64 {
    if order >= 4 {
        1.0
    } else if order >= 3 {
        0.7
    } else if order >= 2 {
        0.3
    } else {
        0.0
    }
}

/// [`SuitabilityCtx::river_reach`]'s raster: per cell, how strongly a
/// **real, connected, traced** river reaches it.
///
/// `tier(order at the nearest traced river cell) * (1 - d/R)`, clamped at
/// zero, maximised over every traced cell within `R` = [`SUIT_RIVER_REACH_CELLS`].
/// Taking the maximum rather than the nearest seed's value is deliberate: a
/// main stem six cells away outscores a stream two cells away, and a plain
/// nearest-neighbour distance field would answer the wrong question.
///
/// # Why the polylines and not the order raster -- corrected by an
/// adversarial verifier, 2026-09-20, after the claim below shipped wrong
///
/// **For this river term specifically, passing polylines is not what makes
/// it correct.** An independent reimplementation seeded from `{cells with
/// order >= 2}` alone -- no polylines at all -- produced bit-identical
/// output on five real worlds. The reason is structural, not a coincidence:
/// [`river_order_tier`] scores nothing below order 2, and an order-2+ cell
/// always has upstream channel donors (that is what "order 2" means), so it
/// can never be the one-point fragment `trace_river_polylines` drops.
/// Connectivity here is enforced by the *order threshold*, not by the trace.
///
/// The polylines are still the right input to pass -- they are what Ruling N
/// actually authorised, they cost nothing extra since [`fresh_river_network`]
/// computes both together, and **the coastal half of Ruling N does not have
/// the same shortcut.** Do not read this function's passing tests as proof
/// that polyline-based binding matters in general -- for river, at this tier
/// cutoff, it does not yet visibly diverge from the raster it was meant to
/// replace.
///
/// That last sentence predicted *why* the coastal half would differ and got
/// the reason wrong, so it is corrected here rather than left standing: it
/// said "a coastline has no order-like connectivity proxy". The measured
/// difference is not about connectivity at all -- see [`build_coast_reach`],
/// where what the traced line buys is telling **the sea from a lake**, a
/// distinction `build_coast_sdf` never made.
///
/// # Two approximations, both stated rather than assumed away
///
/// - **Distance is measured cell-centre to cell-centre**, i.e. to the
///   nearest polyline *vertex*, not to the nearest point on a *segment*.
///   Vertices are cell centres one D8 step apart, so the two differ by at
///   most 0.293 cells (the worst case is the pair of cells flanking a
///   diagonal step: 1.0 to either endpoint against sqrt(2)/2 to the segment),
///   under 6% of `R`.
/// - **No world wrap.** The seam is not crossed, matching the lake scan and
///   the coastal SDF this term sits beside in `build_settlement_suitability`
///   -- none of which wrap either.
pub fn build_river_reach(polys: &[Vec<(f64, f64)>], order: &[i16], gw: usize, gh: usize) -> Vec<f32> {
    let mut out = vec![0f32; gw * gh];
    let reach = SUIT_RIVER_REACH_CELLS;
    let r = reach.ceil() as isize;
    for pl in polys {
        for &(px, py) in pl {
            // `trace_river_polylines` emits `(col + 0.5, row + 0.5)`.
            let (cx, cy) = (px.floor() as isize, py.floor() as isize);
            if cx < 0 || cy < 0 || cx >= gw as isize || cy >= gh as isize {
                continue;
            }
            let tier = river_order_tier(order[cy as usize * gw + cx as usize]);
            if tier <= 0.0 {
                continue;
            }
            for dy in -r..=r {
                for dx in -r..=r {
                    let (nx, ny) = (cx + dx, cy + dy);
                    if nx < 0 || ny < 0 || nx >= gw as isize || ny >= gh as isize {
                        continue;
                    }
                    let d = (((dx * dx + dy * dy) as f64).sqrt()) / reach;
                    if d >= 1.0 {
                        continue;
                    }
                    let v = (tier * (1.0 - d)) as f32;
                    let o = &mut out[ny as usize * gw + nx as usize];
                    if v > *o {
                        *o = v;
                    }
                }
            }
        }
    }
    out
}

/// Weight of the **river frontage** term ([`build_river_front`]) in
/// `build_settlement_suitability`'s full-context sum -- Ruling EX
/// (`LARGE_ITEM_RULINGS.md`, owner report 2026-11-14, under Ruling N).
///
/// **A labelled judgement, measured, not a reference value** (the reference
/// has no such term). Swept on `town_river_census` (seeds 483920, 912345 and
/// 246371 at 2 048 cells over 800 km, the app's default grid): the share of
/// river towns whose river runs further than [`SUIT_RIVER_FRONT_M`] from the
/// marker was 60 % with the term off, 47 % at 0.14, 31 % at 0.25 and 11 % at
/// 0.40; but at 0.40 only 4 to 8 of each world's 40 settlements kept their
/// cell (median move 23 to 37 cells), which Ruling N's constraint (the
/// ranking stays the authority for where towns go) rules out, while at 0.25
/// 18 to 21 kept theirs (median move 0 to 5 cells). 0.14 (Ruling N's own
/// river weight) is the weight the sweep started from. Numbers in `cartalith-native/docs/STATUS.md`
/// ("Towns sit on their river").
pub const SUIT_W_FULL_RIVER_FRONT: f64 = 0.25;

/// How far from a cell's centre a traced river may run and still front a
/// town there, in metres: half the town layout box's short side
/// (`urban_adapter::SITE_HM / 2` = 625 m, the reference's `UME.SITE_HM`).
/// A river nearer than this crosses the box the town is drawn in on every
/// side of its market, so the City Viewer shows the town on it.
///
/// In metres, not cells, on purpose: "on the river" is a question about the
/// town's own size, so it must mean the same thing at every resolution. At
/// 2 048 cells over 800 km (391 m a cell) it is 1.6 cells; at 384 (2 083 m a
/// cell) only the river's own cell is within it. [`build_river_on`] and the
/// placement audit (`cartalith-godot`'s `town_river_census.rs`) use it as the
/// definition of "on the river"; [`build_river_front`]'s ramp reaches
/// [`river_front_reach_cells`], which is never shorter.
pub const SUIT_RIVER_FRONT_M: f64 = urban_adapter::SITE_HM / 2.0;

/// The shortest reach, in grid cells, [`build_river_front`]'s ramp is given
/// (owner, 2026-11-14, Ruling EX's first follow-up: *"per town placement is
/// critical"*).
///
/// **Why a floor in cells.** At 384 cells over 800 km [`SUIT_RIVER_FRONT_M`]
/// is 0.3 cells, so a ramp of that length scored the river's own cell and
/// nothing else: a town one cell off saw no gradient pointing at its river,
/// which is how the owner's seed-483920 town #6 stayed 1.5 cells away with the
/// term on. One and a half cells is the floor `_umWaterReachKm` (reference line
/// 22050, [`urban_adapter::um_water_reach_km`]) puts on the water reach for
/// the same reason: a reach under a cell cannot be satisfied, and 1.5 reaches
/// the eight neighbours (the diagonal at 1.41). **A labelled judgement that
/// borrows the reference's figure**, not a measurement.
pub const SUIT_RIVER_FRONT_MIN_CELLS: f64 = 1.5;

/// [`build_river_front`]'s reach in grid cells for a grid of `cell_m` metres a
/// cell: [`SUIT_RIVER_FRONT_M`] in cells, floored at
/// [`SUIT_RIVER_FRONT_MIN_CELLS`]. 1.6 cells at 2 048 over 800 km (the metre
/// figure wins), 1.5 at 384 (the floor wins). `0` for a cell size that is not
/// positive, which [`build_river_front`] reads as "no term".
pub fn river_front_reach_cells(cell_m: f64) -> f64 {
    if !(cell_m > 0.0) {
        return 0.0;
    }
    (SUIT_RIVER_FRONT_M / cell_m).max(SUIT_RIVER_FRONT_MIN_CELLS)
}

/// [`SuitabilityCtx::river_front`]'s raster: per cell, how squarely a **real,
/// traced** river runs through the town box a settlement there would be drawn
/// in (Ruling EX, owner report 2026-11-14).
///
/// `tier(order at the traced cell) * (1 - d / F)`, maximised over every traced
/// point within `F` = [`river_front_reach_cells`] (in cells), `d` in cells from
/// this cell's centre to the traced point. The same tiers as
/// [`build_river_reach`] (Ruling N's river term); only the reach differs: that
/// term rewards a river five cells off, this one only a river through the
/// town. `cell_m` is the grid's cell size in metres. A cell further than `F`
/// from every traced cell reads `0`.
///
/// **Which rivers.** `polys` and `order` must be the network the map draws and
/// the town layouts read (`WorldState::stream_order` traced along
/// `WorldState::channels`): the civ pass's own rebuild
/// (`fresh_river_network_with`) shares only about two thirds of its cells with
/// it (measured 2026-11-14 on seeds 483920, 912345 and 246371: 4 408 of 6 941
/// map cells at 384 x 288 on the first), so a term built on the rebuild pulls
/// towns onto rivers the map does not draw. `cartalith-godot`'s
/// `compute_civilisation` passes the map's network when the world has one.
///
/// Distance is cell centre to cell centre: `trace_river_polylines` writes
/// `(col + 0.5, row + 0.5)`, so a traced point names its cell exactly. Never
/// wraps the seam, as [`build_river_reach`] does not.
pub fn build_river_front(polys: &[Vec<(f64, f64)>], order: &[i16], gw: usize, gh: usize, cell_m: f64) -> Vec<f32> {
    let mut out = vec![0f32; gw * gh];
    if !(cell_m > 0.0) {
        return out;
    }
    let reach = river_front_reach_cells(cell_m);
    let r = reach.floor() as isize;
    for pl in polys {
        for &(px, py) in pl {
            let (cx, cy) = (px.floor() as isize, py.floor() as isize);
            if cx < 0 || cy < 0 || cx >= gw as isize || cy >= gh as isize {
                continue;
            }
            let tier = river_order_tier(order[cy as usize * gw + cx as usize]);
            if tier <= 0.0 {
                continue;
            }
            for dy in -r..=r {
                for dx in -r..=r {
                    let (nx, ny) = (cx + dx, cy + dy);
                    if nx < 0 || ny < 0 || nx >= gw as isize || ny >= gh as isize {
                        continue;
                    }
                    let d = ((dx * dx + dy * dy) as f64).sqrt() / reach;
                    if d >= 1.0 {
                        continue;
                    }
                    let v = (tier * (1.0 - d)) as f32;
                    let o = &mut out[ny as usize * gw + nx as usize];
                    if v > *o {
                        *o = v;
                    }
                }
            }
        }
    }
    out
}

/// Weight of the **river confluence** term ([`build_river_confluence`]) in the
/// full-context suitability sum (owner finding F36, 2026-11-21: *"Location with
/// multiple rivers confluencing for example and near a coast"*), under Ruling N:
/// a term inside the ranking, never a bypass.
///
/// **A labelled judgement, measured, not a reference value.** Sized below
/// [`SUIT_W_FULL_RIVER_FRONT`] (0.25) because a confluence is a refinement of
/// being on a river, not a second reason to be near water; the census in
/// `cartalith-godot`'s `site_census.rs` (seeds 483920, 912345, 246371 at 384 and
/// 2 048) sweeps it and `STATUS.md` records the figures.
pub const SUIT_W_SITE_CONFLUENCE: f64 = 0.15;

/// Extra weight on the existing coast term ([`SUIT_W_FULL_COAST`] 0.14, on
/// [`build_coast_reach`]'s raster) when `civ.site_map_terms` is on: the coast
/// half of F36. A labelled judgement, swept with [`SUIT_W_SITE_CONFLUENCE`].
pub const SUIT_W_SITE_COAST: f64 = 0.10;

/// How far, in grid cells, a confluence attracts: the town box of a river town
/// is about 1.6 cells across at 2 048, so 3 cells reaches the junction from
/// either bank while staying local. A labelled judgement.
pub const SUIT_CONFLUENCE_REACH_CELLS: f64 = 3.0;

/// [`SuitabilityCtx::confluence`]'s raster: per cell, how near a **confluence**
/// of traced rivers it is (owner finding F36). A confluence is a cell that two
/// or more polylines of `polys` pass through (`trace_river_polylines` ends a
/// tributary on the first cell of the trunk it joins, so that cell is in both),
/// valued by the Strahler tier ([`river_order_tier`]) of the joined river there,
/// so a brook meeting a brook earns nothing and a river meeting a river earns
/// the most. Spread as `tier * (1 - d / R)`, `R` = [`SUIT_CONFLUENCE_REACH_CELLS`],
/// maximised, like [`build_river_front`]. `polys` and `order` must be the map's
/// own network, as there. Never wraps the seam.
pub fn build_river_confluence(polys: &[Vec<(f64, f64)>], order: &[i16], gw: usize, gh: usize) -> Vec<f32> {
    let mut out = vec![0f32; gw * gh];
    let mut count: std::collections::HashMap<usize, u8> = std::collections::HashMap::new();
    for pl in polys {
        let mut last = usize::MAX;
        for &(px, py) in pl {
            let (cx, cy) = (px.floor() as isize, py.floor() as isize);
            if cx < 0 || cy < 0 || cx >= gw as isize || cy >= gh as isize {
                continue;
            }
            let c = cy as usize * gw + cx as usize;
            if c != last {
                let e = count.entry(c).or_insert(0);
                *e = e.saturating_add(1);
                last = c;
            }
        }
    }
    let reach = SUIT_CONFLUENCE_REACH_CELLS;
    let r = reach.floor() as isize;
    let mut cells: Vec<usize> = count.into_iter().filter(|&(_, n)| n >= 2).map(|(c, _)| c).collect();
    cells.sort_unstable(); // HashMap order must never reach the output
    for c in cells {
        let tier = river_order_tier(order[c]);
        if tier <= 0.0 {
            continue;
        }
        let (cx, cy) = ((c % gw) as isize, (c / gw) as isize);
        for dy in -r..=r {
            for dx in -r..=r {
                let (nx, ny) = (cx + dx, cy + dy);
                if nx < 0 || ny < 0 || nx >= gw as isize || ny >= gh as isize {
                    continue;
                }
                let d = ((dx * dx + dy * dy) as f64).sqrt() / reach;
                if d >= 1.0 {
                    continue;
                }
                let v = (tier * (1.0 - d)) as f32;
                let o = &mut out[ny as usize * gw + nx as usize];
                if v > *o {
                    *o = v;
                }
            }
        }
    }
    out
}

/// Per cell, whether a town there sits **on** a traced river: the nearest
/// river segment passes within [`SUIT_RIVER_FRONT_M`] (625 m, half the town
/// box's short side) of the cell's centre, so the river runs through the box
/// the town is drawn in, through or beside its market (owner, 2026-11-14:
/// *"per town placement is critical. If it misses it just looks silly"*).
///
/// `polys` are `trace_river_polylines` output (points at `(col + 0.5,
/// row + 0.5)`), every order: a brook the map draws is a river a town can sit
/// on. Like [`build_river_front`] they must be the map's own network. Distance
/// is to the segment, not the vertex, so it is the distance the placement audit
/// measures. A one-point polyline counts as its point. `cell_m <= 0` (no grid)
/// marks nothing. Never wraps the seam.
///
/// Must never mark a cell the river does not reach: [`civ_settle_on_river`]
/// moves towns onto exactly these cells, and the urban layout then draws the
/// river through the town (`urban_adapter::um_water_ctx`).
pub fn build_river_on(polys: &[Vec<(f64, f64)>], gw: usize, gh: usize, cell_m: f64) -> Vec<bool> {
    let mut out = vec![false; gw * gh];
    if !(cell_m > 0.0) || gw == 0 || gh == 0 {
        return out;
    }
    let near = SUIT_RIVER_FRONT_M / cell_m; // in cells
    let pad = near.ceil() as isize + 1;
    let seg = |p: (f64, f64), a: (f64, f64), b: (f64, f64)| -> f64 {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let l2 = dx * dx + dy * dy;
        let t = if l2 > 0.0 { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / l2).clamp(0.0, 1.0) } else { 0.0 };
        ((p.0 - a.0 - t * dx).powi(2) + (p.1 - a.1 - t * dy).powi(2)).sqrt()
    };
    for pl in polys {
        // Every segment, and a one-point line as a segment of zero length.
        let pairs: Vec<((f64, f64), (f64, f64))> = match pl.len() {
            0 => Vec::new(),
            1 => vec![(pl[0], pl[0])],
            _ => pl.windows(2).map(|w| (w[0], w[1])).collect(),
        };
        for (a, b) in pairs {
            let (x0, x1) = (a.0.min(b.0).floor() as isize - pad, a.0.max(b.0).floor() as isize + pad);
            let (y0, y1) = (a.1.min(b.1).floor() as isize - pad, a.1.max(b.1).floor() as isize + pad);
            for y in y0.max(0)..=y1.min(gh as isize - 1) {
                for x in x0.max(0)..=x1.min(gw as isize - 1) {
                    let i = y as usize * gw + x as usize;
                    if !out[i] && seg((x as f64 + 0.5, y as f64 + 0.5), a, b) <= near {
                        out[i] = true;
                    }
                }
            }
        }
    }
    out
}

/// Moves a river-town candidate at `(x, y)` onto its river, or `None` when it
/// stays (owner, 2026-11-14, Ruling EX's follow-ups: *"You can push it harder,
/// roads will connect anyway. But per town placement is critical"*).
///
/// **A river-town candidate** is a town with a cell of `on` ([`build_river_on`])
/// in the square of half-side `reach` cells round it. `reach` is the radius the
/// siting proxy (`urban_adapter::um_site_kind_from_terrain`) looks for river
/// cells in ([`urban_adapter::um_site_kind_radius_cells`]), so the towns it moves are the
/// ones the layout would otherwise call a river town from a river beside them.
/// A town already on an `on` cell, and one with no river in reach, stay.
///
/// **Inside the ranking, per Ruling N.** Among the `on` cells in reach that
/// `ok` accepts (the caller's dry-land, landmass and spacing tests), the town
/// takes the one with the highest suitability `suit`, the nearer on a tie, the
/// earlier in row-then-column order after that. Suitability still decides
/// where on the river; the constraint only decides that it is on the river.
/// When `ok` refuses every `on` cell in reach the town stays where it is, and
/// the layout then draws it without a river (`urban_adapter::um_place_context`).
///
/// Never moves a town further than `reach` cells on either axis, never onto a
/// cell `ok` refuses, and never off an `on` cell.
pub fn civ_settle_on_river(
    x: usize,
    y: usize,
    on: &[bool],
    suit: &[f32],
    gw: usize,
    gh: usize,
    reach: isize,
    ok: impl Fn(usize, usize) -> bool,
) -> Option<(usize, usize)> {
    if x >= gw || y >= gh || on[y * gw + x] {
        return None;
    }
    let mut best: Option<(usize, usize, f64, f64)> = None;
    for dy in -reach..=reach {
        let yy = y as isize + dy;
        if yy < 0 || yy >= gh as isize {
            continue;
        }
        for dx in -reach..=reach {
            let xx = x as isize + dx;
            if xx < 0 || xx >= gw as isize {
                continue;
            }
            let (ux, uy) = (xx as usize, yy as usize);
            let i = uy * gw + ux;
            if !on[i] || !ok(ux, uy) {
                continue;
            }
            let sv = suit.get(i).copied().unwrap_or(0.0) as f64;
            let d = ((dx * dx + dy * dy) as f64).sqrt();
            let better = match best {
                None => true,
                Some((_, _, bs, bd)) => sv > bs || (sv == bs && d < bd),
            };
            if better {
                best = Some((ux, uy, sv, d));
            }
        }
    }
    best.map(|(bx, by, _, _)| (bx, by))
}

/// How far, in km, [`civ_settle_on_shore`] may move a port candidate whose own
/// town box holds no sea (Ruling FI items 1 and 3, owner 2026-11-16).
///
/// A **labelled judgement**, checked against measurement
/// (`docs/evidence/fi-ports-shore-2026-11-16/summary.txt`, seeds 483920,
/// 912345 and 246371 on an 800 km map): the port candidates the nudge moved
/// sat 0.39 to 2.34 km from the nearest cell whose town box (1.7 x 1.25 km)
/// holds sea, and those left behind 4.17 km (one, at 384) and 6.6 to 12 km
/// away: towns several km inland that `civ_is_coastal`'s 12.5 km radius
/// badges. 4 km sits in that gap, so the nudge recovers the river-mouth and
/// one-cell-short towns and leaves the inland ones inland, a third of the
/// port radius: a nudge, never a re-siting. In whole cells it is
/// `floor(4 / cell_km)`, at least one: 1 cell (2.08 km) at 384 x 288, 10 at
/// 2 048.
pub const SHORE_NUDGE_KM: f64 = 4.0;

/// How far, in km, the ocean may lie from a town for [`civ_is_coastal`] to
/// call it a port candidate in [`place_settlements_on_rivers`] when its
/// `port_reach` switch is on (owner Ruling FK item 2, 2026-11-16: *"port
/// reach shrinks to about 4 km, so only towns that can reach the shore are
/// port candidates"*). The owner's figure, and the same 4 km as
/// [`SHORE_NUDGE_KM`] on purpose: a candidate the nudge cannot bring to a
/// sea box within its reach is not a port. In whole cells it is
/// `round(4 / cell_km)`, at least one: 2 cells (4.17 km) at 384 cells over
/// 800 km, 10 cells (3.91 km) at 2 048. Off, the reference's
/// `max(6, floor(gw / 60))` cells (about 12.5 km at 384, 13.3 km at 2 048;
/// Rulings N and AR) stands.
pub const PORT_REACH_KM: f64 = 4.0;

/// [`civ_is_coastal`]'s radius, in cells, for [`place_settlements_on_rivers`]:
/// the reference's `max(6, floor(gw / 60))` with `port_reach` off, and
/// [`PORT_REACH_KM`] rounded to whole cells of `cell_km` (at least one) with it
/// on (Ruling FK item 2). Must never return less than one cell: a zero radius
/// would badge only a town standing in the ocean.
pub fn civ_port_radius_cells(gw: usize, cell_km: f64, port_reach: bool) -> isize {
    if port_reach {
        ((PORT_REACH_KM / cell_km.max(1e-6)).round() as isize).max(1)
    } else {
        ((gw as f64 / 60.0) as isize).max(6)
    }
}

/// Moves a port candidate at `(x, y)` (a town [`civ_is_coastal`] badges, ocean
/// within its radius) whose own town box holds no sea onto the nearest cell
/// whose box does, or `None` when it stays (Ruling FI items 1 and 3, owner
/// 2026-11-16: *"a town that the placement treats as a port candidate is
/// placed so its own box touches the sea"*, and *"river-mouth towns that read
/// as seaside shift to the shore"*).
///
/// `has_sea(x, y)` is the caller's town-box sea test
/// (`urban_adapter::um_box_has_sea`, the test the harbour badge and the town
/// layout read); `ok(x, y)` the caller's dry-land, landmass and spacing tests.
/// A town whose own cell already passes `has_sea` stays (`None`).
///
/// **Ranking.** Among the cells within `reach` cells (Euclidean) that `ok` and
/// `has_sea` accept: when `river_on` is given and the town stands on an
/// `river_on` cell (Ruling EX put it on its river), cells still on the river
/// come first, so a river-mouth town moves down its own river to the mouth
/// rather than off it where a river cell's box holds sea (the five river-mouth
/// towns measured at 384 had none, and left their river for the shore: the
/// trade Ruling FI item 3 asks for); then the nearer; then the higher
/// suitability `suit`;
/// then row-then-column order. Distance decides before suitability because the
/// move is a nudge: the town keeps the site suitability chose for it, as close
/// as the sea allows.
///
/// Never moves a town further than `reach` cells, never onto a cell `ok` or
/// `has_sea` refuses, and never moves a town whose box already holds sea.
#[allow(clippy::too_many_arguments)]
pub fn civ_settle_on_shore(
    x: usize,
    y: usize,
    reach: isize,
    river_on: Option<&[bool]>,
    suit: &[f32],
    gw: usize,
    gh: usize,
    has_sea: impl Fn(usize, usize) -> bool,
    ok: impl Fn(usize, usize) -> bool,
) -> Option<(usize, usize)> {
    if x >= gw || y >= gh || has_sea(x, y) {
        return None;
    }
    // Only a town that is on its river prefers the river.
    let keep_river = river_on.filter(|on| on[y * gw + x]);
    // (x, y, off_river, d2, suit)
    let mut best: Option<(usize, usize, bool, isize, f64)> = None;
    for dy in -reach..=reach {
        let yy = y as isize + dy;
        if yy < 0 || yy >= gh as isize {
            continue;
        }
        for dx in -reach..=reach {
            let d2 = dx * dx + dy * dy;
            let xx = x as isize + dx;
            if d2 == 0 || d2 > reach * reach || xx < 0 || xx >= gw as isize {
                continue;
            }
            let (ux, uy) = (xx as usize, yy as usize);
            let i = uy * gw + ux;
            let off = keep_river.is_some_and(|on| !on[i]);
            let sv = suit.get(i).copied().unwrap_or(0.0) as f64;
            let better = match best {
                None => true,
                Some((_, _, bo, bd, bs)) => (off, d2) < (bo, bd) || ((off, d2) == (bo, bd) && sv > bs),
            };
            // The box test is the expensive one (a 77 x 57 raster): last.
            if better && ok(ux, uy) && has_sea(ux, uy) {
                best = Some((ux, uy, off, d2, sv));
            }
        }
    }
    best.map(|(bx, by, ..)| (bx, by))
}

/// How far a real traced coastline reaches, in grid cells, before
/// [`build_coast_reach`] falls to zero -- Ruling N's coastal half
/// (`LARGE_ITEM_RULINGS.md`, 2026-09-20).
///
/// **Not a new number.** `5.0` is the divisor the coastal term has always
/// used -- `coast = 1 - dist/5` over `build_coast_sdf`'s cell distances,
/// reference line 6349 (v2.10) / 6375 (v2.11) -- kept so the re-baseline changes *what the term
/// measures* and not how fast it falls off. [`SUIT_RIVER_REACH_CELLS`] took
/// its own value from this one, and the two are deliberately equal so the
/// pair of waterfront terms stays one shape in one unit.
///
/// Resolution-dependent, exactly as the term it replaces already was: five
/// cells is ~2 km at 2 048 cells over 800 km and ~16 km at 256.
pub const SUIT_COAST_REACH_CELLS: f64 = 5.0;

/// [`SuitabilityCtx::coast_reach`]'s raster: per cell, how near a **real,
/// traced ocean** coastline runs.
///
/// `max(0, 1 - d/R)` over every traced ocean-shore point within
/// `R` = [`SUIT_COAST_REACH_CELLS`], maximised the way [`build_river_reach`]
/// maximises its own tiered value.
///
/// `polys` is `cartalith_terrain::vector::trace_coastline`'s output (EF-6);
/// `wb` is `build_water_bodies`' classification, and it is **load-bearing,
/// not a convenience**.
///
/// # What this actually changes, measured before it was written
///
/// The river half of Ruling N found its own polyline plumbing was not yet
/// what made that term correct (the order-2 cutoff already implied
/// connectivity), and said the coastal half would have no such shortcut.
/// It does not, and the reason turns out to be a different one than
/// "connectivity": **`build_coast_sdf` measures distance to the nearest
/// water cell of any kind**, so under the term this replaces a settlement
/// beside a mountain tarn scored the full coastal weight and collected the
/// separate `lake` term on top. Measured over six generated worlds: 848 of
/// 9 742 scored cells at 192x128 and 898 of 23 537 at 256x171 had
/// `coast > 0` with a *lake* as their nearest water; afterwards 16 and 0
/// do, the survivors being cells within five cells of both a lake and the
/// sea. Over the same six worlds **no cell whose nearest water is the ocean
/// scores lower than it did** (delta range `[0, +0.20]` over 12 712 such
/// cells) -- the traced line runs between the cell centres, so it is nearer
/// than the water centre the SDF measured to.
///
/// **What this does NOT do, stated because the obvious story is wrong.** The
/// river half's defect was "high flow belonging to nothing connected", and
/// the natural guess is that this half rejects the sea equivalent -- ground
/// near ocean cells that no real coastline actually reaches. **Measured, on
/// those same six worlds, that case never occurs: zero cells have an ocean
/// cell within five and no traced ocean shoreline within five.** It cannot
/// easily: a land cell within five of an ocean cell almost always has the
/// land/ocean transition itself inside that radius. The whole measurable
/// effect of this change is the sea-versus-lake one above. A fuller check
/// at `civ_is_coastal`'s wider radius found the same thing (see that
/// function's doc comment), and the disagreements there are the reference's
/// unconditional x-wrap, not inaccessible water.
///
/// # The ocean restriction, and why it is here rather than in the tracer
///
/// `trace_coastline` returns the level set of the height field, which is
/// every water edge at that level -- a lake shore and an enclosed basin's
/// shore are geometrically indistinguishable from the sea's. Its own doc
/// comment says so and names this function as the caller that must
/// intersect with an ocean mask; `cartalith-terrain` cannot, because
/// `build_water_bodies`' classification lives downstream of it.
///
/// A crossing separates two cell centres, one of them exactly
/// `(px.floor(), py.floor())` and the other exactly one orthogonal step
/// away, so the plus-shape of radius 1 about the floor cell always contains
/// the water cell this crossing is the shore of. It can also see an ocean
/// cell that is *not* that one -- but only within a cell of the crossing,
/// which is a one-cell slop inside a five-cell reach and errs toward
/// calling a shore one cell from the sea a sea shore.
///
/// # Three approximations, stated rather than discovered later
///
/// - **Distance is measured to the real interpolated point**, not centre to
///   centre the way [`build_river_reach`] does it. That is not a
///   divergence for its own sake: a river polyline's vertices *are* cell
///   centres and a contour's are not (`cartalith_terrain::vector`'s own
///   header warns about exactly this), so centre-to-centre here would
///   quantise away the sub-cell precision that is the whole reason a
///   contour beats a distance field.
/// - **A polyline is sampled at its vertices, not along its segments.**
///   Marching-squares vertices are at most ~1.4 cells apart, so the error
///   against a true point-to-segment distance is bounded by ~0.7 cells at
///   the midpoint of the longest possible segment, under 15% of `R`.
/// - **No world wrap**, matching `build_coast_sdf`'s own JFA, the lake scan
///   and [`build_river_reach`] -- none of the four wrap, and
///   `cartalith_spatial::contour_polylines` returns two open chains at the
///   seam rather than one ring.
pub fn build_coast_reach(polys: &[Vec<(f64, f64)>], wb: &[u8], gw: usize, gh: usize) -> Vec<f32> {
    let mut out = vec![0f32; gw * gh];
    let reach = SUIT_COAST_REACH_CELLS;
    // `|ddx| = |dx + 0.5 - (px - cx)|` with `px - cx` in `[0, 1)`, so a cell
    // at `|dx| > ceil(R)` is always at least `R` away and the scan needs no
    // wider bound. `coast_reach_matches_a_brute_force_scan` proves it rather
    // than leaving it as this paragraph's word.
    let r = reach.ceil() as isize;
    for pl in polys {
        for &(px, py) in pl {
            let (cx, cy) = (px.floor() as isize, py.floor() as isize);
            if cx < 0 || cy < 0 || cx >= gw as isize || cy >= gh as isize {
                continue;
            }
            if !coast_point_is_ocean(wb, gw, gh, cx, cy) {
                continue;
            }
            for dy in -r..=r {
                for dx in -r..=r {
                    let (nx, ny) = (cx + dx, cy + dy);
                    if nx < 0 || ny < 0 || nx >= gw as isize || ny >= gh as isize {
                        continue;
                    }
                    let ex = (nx as f64 + 0.5) - px;
                    let ey = (ny as f64 + 0.5) - py;
                    let d = (ex * ex + ey * ey).sqrt() / reach;
                    if d >= 1.0 {
                        continue;
                    }
                    let v = (1.0 - d) as f32;
                    let o = &mut out[ny as usize * gw + nx as usize];
                    if v > *o {
                        *o = v;
                    }
                }
            }
        }
    }
    out
}

/// Is the traced coastline crossing whose `floor` cell is `(cx, cy)` the
/// shore of the **ocean** (`build_water_bodies` class 1) rather than of a
/// lake or an enclosed basin? See [`build_coast_reach`]'s own note on why
/// the plus-shape of radius 1 is the right neighbourhood.
fn coast_point_is_ocean(wb: &[u8], gw: usize, gh: usize, cx: isize, cy: isize) -> bool {
    for (ox, oy) in [(0isize, 0isize), (1, 0), (-1, 0), (0, 1), (0, -1)] {
        let (nx, ny) = (cx + ox, cy + oy);
        if nx < 0 || ny < 0 || nx >= gw as isize || ny >= gh as isize {
            continue;
        }
        if wb[ny as usize * gw + nx as usize] == 1 {
            return true;
        }
    }
    false
}

/// `ISLET_KNEE` (reference line 6414): landmass quality at or above this
/// pays no islet penalty.
pub const ISLET_KNEE: f64 = 0.55;

/// `SETTLE_SEED_THRESH` (reference line 6415).
pub const SETTLE_SEED_THRESH: f64 = 0.42;

/// `SETTLE_WATER_SNAP_KM` (reference line 20778): how far
/// [`civ_snap_to_water_edge`] may nudge a site toward water -- "a
/// morning's walk".
const SETTLE_WATER_SNAP_KM: f64 = 12.0;

/// `SETTLE_FLOOD_SAFE` (reference line 20779): above this flood exposure a
/// cell is channel bottom, not terrace, and [`civ_snap_to_water_edge`]
/// refuses to land a settlement there.
const SETTLE_FLOOD_SAFE: f64 = 0.55;

/// `_civSnapToWaterEdge`'s own default `opts.tolerance` (reference line
/// 20829's `opts.tolerance!=null?opts.tolerance:0.80` fallback) -- how much
/// suitability a site may trade away for guaranteed waterfront access.
const SETTLE_WATER_SNAP_DEFAULT_TOLERANCE: f64 = 0.80;

/// `SETTLE_COAST_SWAP_TOLERANCE` (reference line 20786): the wider
/// tolerance `_civIterativeAutoWorld` passes when a site is already close
/// to the sea (reference line 25574's `seaNear` branch) -- the ONE
/// "suitability traded for guaranteed coastal access" number the v1.46
/// coastal-preference swap and `_civSnapToWaterEdge`'s own seaNear override
/// share (a real reference quirk: the comment at that line notes the two
/// call sites read the SAME 0.60 literal, distinct from this function's own
/// 0.80 default above).
const SETTLE_COAST_SWAP_TOLERANCE: f64 = 0.60;

/// `SUIT_RESOURCE_KEYS` (reference line 6294): the ORE subset of
/// `RESOURCE_KEYS` that feeds the mineral term -- clay/buildstone/flint/
/// obsidian/sulfur/alum are ubiquitous-enough materials that including
/// them would flatten the term, per the reference's own comment.
pub const SUIT_RESOURCE_KEYS: [&str; 9] = [
    "copper", "tin", "iron", "gold", "salt", "timber", "lead", "silver", "gems",
];

/// The optional context rasters `buildSettlementSuitability` reads when
/// `ctx` is supplied (reference lines 6328-6333) -- every field is
/// `Option` because the reference guards every read individually ("a
/// partial context degrades term by term rather than throwing"), though
/// `currentSettlementSuitability()`'s own production call always supplies
/// all of them once milestones 1-7 are complete.
#[derive(Default)]
pub struct SuitabilityCtx<'a> {
    pub water_bodies: Option<&'a [u8]>,
    pub corridor: Option<&'a [f32]>,
    pub landmass: Option<&'a [f32]>,
    pub flow: Option<&'a [f32]>,
    /// [`build_river_reach`]'s raster -- **not** a Strahler-order field.
    ///
    /// Ruling N (`LARGE_ITEM_RULINGS.md`, 2026-09-20): the river term used to
    /// be `riverOrder[i]`/`flow[i]` sampled at the settlement's own cell, a
    /// proxy that scored full marks for locally-high flow belonging to no
    /// connected waterway. It is now proximity to a real traced river
    /// polyline, precomputed once per generation exactly as `corridor`,
    /// `coast_sdf` and `flood` beside it already are. `None` leaves the term
    /// at zero, the same graceful degradation `river_order: None` gave.
    pub river_reach: Option<&'a [f32]>,
    /// [`build_coast_reach`]'s raster -- **not** `build_coast_sdf`'s signed
    /// distance field.
    ///
    /// Ruling N's coastal half (`LARGE_ITEM_RULINGS.md`, 2026-09-20): the
    /// coastal term used to be `1 - (-coast_sdf[i])/5`, distance to the
    /// nearest water cell **of any kind**, so a tarn five cells away scored
    /// the same coastal weight the sea would and the `lake` term below
    /// collected on the same cell a second time. It is now proximity to a
    /// real traced *ocean* coastline, precomputed once per generation
    /// exactly as `corridor`, `river_reach` and `flood` beside it already
    /// are. `None` leaves the term at zero, the same graceful degradation
    /// `coast_sdf: None` gave.
    ///
    /// `build_coast_sdf` itself is untouched and still has callers -- the
    /// `coast_dist_cells` reading in the settlement panel, and the
    /// renderer's coastal-shading stage.
    pub coast_reach: Option<&'a [f32]>,
    /// [`build_river_front`]'s raster, the river frontage term (Ruling EX,
    /// 2026-11-14). `None` is the term switched off (`CivParams::river_front`
    /// false, the reference boundary): it adds nothing and is not listed in a
    /// cell's explanation, rather than being listed as a zero.
    pub river_front: Option<&'a [f32]>,
    /// [`build_river_confluence`]'s raster, the F36 confluence term, and with it
    /// the F36 extra coast weight ([`SUIT_W_SITE_COAST`]): `Some` is
    /// `civ.site_map_terms` on. `None` adds nothing and lists nothing.
    pub confluence: Option<&'a [f32]>,
    pub resources: Option<&'a ResourcePotentials>,
    pub rain: Option<&'a [f32]>,
    pub flood: Option<&'a [f32]>,
    pub slope_raw: Option<&'a [f32]>,
    /// `riverFlowThresh(GW,GH)` (reference line 6481) -- unlike every
    /// other `ctx` field, production always supplies this explicitly
    /// (`currentSettlementSuitability()` never omits it), so it's required
    /// rather than optional-with-a-fallback: a fallback here would need
    /// `map_width_km` to compute correctly (`cartalith_hydrology::
    /// river_flow_thresh`'s Rust signature takes it explicitly, unlike the
    /// reference's 2-arg `riverFlowThresh(W,H)`), and a placeholder value
    /// for that would silently compute the WRONG threshold rather than
    /// matching JS's real fallback -- safer to require the caller compute
    /// it correctly once, which every real call site already can.
    pub flow_thresh: f64,
}

/// `buildSettlementSuitability` (reference HTML line 6319) -- the "v1.30
/// one function": the settlement-suitability debug view, the `.f32`
/// export, the seed list, and auto-populate all read this one field.
/// `slope_n` is `slopeAt(x,y)*GW` (`build_slope_field`'s convention, NOT
/// `build_raw_slope_field`'s -- the two slope fields this crate carries
/// are genuinely different scalings for different callers, verified
/// against the reference at each call site, not assumed interchangeable).
#[allow(clippy::too_many_arguments)]
pub fn build_settlement_suitability(
    soil: &[f32],
    water: &[f32],
    carrying_cap: &[f32],
    field: &[f32],
    slope_n: &[f32],
    gw: usize,
    gh: usize,
    sea: f64,
    ctx: Option<&SuitabilityCtx>,
) -> Vec<f32> {
    let n = gw * gh;
    let mut out = vec![0f32; n];
    let slope_max = 4.0;
    let denom = (1.0 - sea).max(1e-6);
    let lake_r = ((gw as f64 / 170.0).round() as isize).max(2);

    out.par_iter_mut().enumerate().for_each(|(i, o)| {
        if (field[i] as f64) < sea {
            return;
        }
        if let Some(wb) = ctx.and_then(|c| c.water_bodies)
            && wb[i] != 0
        {
            return;
        }
        let k = carrying_cap[i] as f64;
        let wa = water[i] as f64;
        let a = (1.0 - slope_n[i] as f64 / slope_max).max(0.0);
        let r = (field[i] as f64 - sea) / denom;
        let d = terrain_ruggedness_d(r);

        let (w_k, w_w, w_a, w_d) = if ctx.is_some() {
            (SUIT_W_FULL_K, SUIT_W_FULL_W, SUIT_W_FULL_A, SUIT_W_FULL_D)
        } else {
            (SUIT_W_BASE_K, SUIT_W_BASE_W, SUIT_W_BASE_A, SUIT_W_BASE_D)
        };
        let mut z = w_k * k + w_w * wa + w_a * a + w_d * d;

        match ctx {
            None => {
                z += SUIT_W_BASE_C * (wa * 1.2).min(1.0);
            }
            Some(c) => {
                let x = i % gw;
                let y = i / gw;
                let flow_thresh = c.flow_thresh;

                // Ruling N: real geometry, not a proxy. Was `1 - dist/5` over
                // `build_coast_sdf`, the distance to the nearest water cell of
                // ANY kind -- which never asked whether the water it found was
                // the sea. The estuary bonus below is the reference's own and
                // is unchanged, including that it reads `flow` at this cell.
                let mut coast = c.coast_reach.map(|cr| cr[i] as f64).unwrap_or(0.0);
                if coast > 0.0
                    && let Some(flow) = c.flow
                    && flow[i] as f64 > flow_thresh * 3.0
                {
                    coast = (coast + 0.6).min(1.0);
                }

                // Ruling N: real geometry, not a proxy. Was the reference's
                // `riverOrder[i]` ladder plus a `flow[i] > thresh*2` local-max
                // bonus, both read at this cell -- neither of which asks
                // whether a connected river actually reaches it.
                let river = c.river_reach.map(|rr| rr[i] as f64).unwrap_or(0.0);

                let mut lake = 0.0;
                if let Some(wb) = c.water_bodies {
                    'lake: for dy in -lake_r..=lake_r {
                        for dx in -lake_r..=lake_r {
                            let nx = x as isize + dx;
                            let ny = y as isize + dy;
                            if nx < 0 || nx >= gw as isize || ny < 0 || ny >= gh as isize {
                                continue;
                            }
                            if wb[ny as usize * gw + nx as usize] == 2 {
                                lake = 0.55;
                                break 'lake;
                            }
                        }
                    }
                    let l_n = y > 0 && wb[(y - 1) * gw + x] == 2;
                    let l_s = y < gh - 1 && wb[(y + 1) * gw + x] == 2;
                    let l_e = x < gw - 1 && wb[i + 1] == 2;
                    let l_w = x > 0 && wb[i - 1] == 2;
                    if (l_n && l_s) || (l_e && l_w) {
                        lake = 1.0;
                    }
                }

                let mut mineral = 0.0;
                if let Some(res) = c.resources {
                    let s: f64 = SUIT_RESOURCE_KEYS
                        .iter()
                        .map(|k| resource_field(res, k)[i] as f64)
                        .sum();
                    mineral = (s / (SUIT_RESOURCE_KEYS.len() as f64 / 3.0)).min(1.0);
                }

                let mut agri = 0.0;
                if let Some(rain) = c.rain {
                    let rr = rain[i] as f64;
                    let r_bell = if rr < 0.30 {
                        rr / 0.30
                    } else if rr < 0.60 {
                        1.0
                    } else if rr < 0.85 {
                        (0.85 - rr) / 0.25
                    } else {
                        0.0
                    };
                    agri = (soil[i] as f64 * r_bell).clamp(0.0, 1.0);
                }

                let fl = c.flood.map(|f| f[i] as f64).unwrap_or(0.0);
                let build = if let Some(slope_raw) = c.slope_raw {
                    ((1.0 - (slope_raw[i] as f64 * gw as f64 / slope_max).min(1.0)) * (1.0 - fl))
                        .clamp(0.0, 1.0)
                } else {
                    a * (1.0 - fl)
                };

                let corr = c.corridor.map(|cr| cr[i] as f64).unwrap_or(0.0);

                let islet = c
                    .landmass
                    .map(|lm| (1.0 - lm[i] as f64 / ISLET_KNEE).max(0.0))
                    .unwrap_or(0.0);

                z += SUIT_W_FULL_COAST * coast
                    + SUIT_W_FULL_RIVER * river
                    + SUIT_W_FULL_LAKE * lake
                    + SUIT_W_FULL_MINERAL * mineral
                    + SUIT_W_FULL_CORRIDOR * corr
                    + SUIT_W_FULL_AGRI * agri
                    + SUIT_W_FULL_BUILD * build
                    - SUIT_W_FULL_FLOOD * fl
                    - SUIT_W_FULL_ISLET * islet;
                // Ruling EX: added only when switched on, so the reference
                // boundary's sum is the same expression it always was.
                if let Some(rf) = c.river_front {
                    z += SUIT_W_FULL_RIVER_FRONT * rf[i] as f64;
                }
                // Finding F36: the same rule, one more term and one stronger.
                if let Some(cf) = c.confluence {
                    z += SUIT_W_SITE_CONFLUENCE * cf[i] as f64 + SUIT_W_SITE_COAST * coast;
                }
            }
        }

        *o = clamp01(1.0 / (1.0 + js_exp(-6.0 * (z - 0.5)))) as f32;
    });
    out
}

/// The raster for one of the nine ores settlement suitability scores
/// (`SUIT_RESOURCE_KEYS`). **Panics** on any other key; `resource_field_all` is the
/// 15-key variant for callers that may name the others. Never pass it a key it
/// has not been given a raster for: the panic is deliberate (a caller bug), not a
/// `None` to be swallowed.
fn resource_field<'a>(res: &'a ResourcePotentials, key: &str) -> &'a [f32] {
    match key {
        "copper" => &res.copper,
        "tin" => &res.tin,
        "iron" => &res.iron,
        "gold" => &res.gold,
        "salt" => &res.salt,
        "timber" => &res.timber,
        "lead" => &res.lead,
        "silver" => &res.silver,
        "gems" => &res.gems,
        other => panic!("resource_field: unknown key {other}"),
    }
}

/// One weighted term in `build_settlement_suitability`'s own score sum,
/// broken out so a caller can say *why* a cell scored what it did.
/// `contribution == weight * value`, signed -- flood and islet are real
/// penalties and carry negative weights.
#[derive(Debug, Clone, PartialEq)]
pub struct SuitTerm {
    /// Stable identifier (`"carrying_capacity"`, `"river"`, ...). Human
    /// phrasing is deliberately NOT here: that's presentation, owned by
    /// the UI layer (`ARCHITECTURE.md` -- Godot computes nothing beyond
    /// layout, and wording *is* layout).
    pub key: &'static str,
    /// The term's own value before weighting. `0..1` for every term, the
    /// two penalties included (stored positive, weighted negative).
    pub value: f64,
    /// The weight `build_settlement_suitability` multiplies `value` by.
    pub weight: f64,
    /// `weight * value` -- this term's signed contribution to `z`.
    pub contribution: f64,
}

/// Why one cell scored what it did in `build_settlement_suitability`.
///
/// This is a genuine decomposition of that function's own arithmetic, not
/// a plausible-looking reconstruction: `explanation_reconstructs_real_
/// suitability` (this module's own test) asserts `score` here equals
/// `build_settlement_suitability`'s output at the same cell, so the two
/// cannot silently drift apart.
#[derive(Debug, Clone, PartialEq)]
pub struct SuitExplanation {
    pub x: usize,
    pub y: usize,
    /// Identical to `build_settlement_suitability`'s own output here.
    pub score: f32,
    /// The pre-sigmoid weighted sum.
    pub z: f64,
    /// Every term, sorted by `|contribution|` descending -- dominant
    /// reason first. Empty when `excluded` is set.
    pub terms: Vec<SuitTerm>,
    /// `Some(reason)` when the cell is excluded outright (below sea level,
    /// or inside a water body) and scores `0` with no terms evaluated --
    /// both are real early-return branches in
    /// `build_settlement_suitability`, not error states.
    pub excluded: Option<&'static str>,
}

/// Decompose `build_settlement_suitability`'s score at one cell.
///
/// Deliberately a single-cell function rather than a whole-field one: the
/// inputs it needs (a dozen full-grid rasters) are alive only inside
/// `compute_civilisation`, and retaining them all just to answer "why
/// here?" for a handful of settlements would cost hundreds of MB at
/// production resolutions -- exactly what `MEMORY_OPTIMIZATION_SCOPE.md`'s
/// own work went the other way on. Call this while the rasters are still
/// in scope, keep the small result.
///
/// Mirrors `build_settlement_suitability`'s per-cell arithmetic exactly,
/// including both weight sets and every early return.
#[allow(clippy::too_many_arguments)]
pub fn explain_settlement_suitability(
    soil: &[f32],
    water: &[f32],
    carrying_cap: &[f32],
    field: &[f32],
    slope_n: &[f32],
    gw: usize,
    gh: usize,
    sea: f64,
    ctx: Option<&SuitabilityCtx>,
    x: usize,
    y: usize,
) -> SuitExplanation {
    let i = y * gw + x;
    let mut terms: Vec<SuitTerm> = Vec::new();
    let push = |terms: &mut Vec<SuitTerm>, key: &'static str, value: f64, weight: f64| {
        terms.push(SuitTerm {
            key,
            value,
            weight,
            contribution: weight * value,
        });
    };

    if (field[i] as f64) < sea {
        return SuitExplanation {
            x,
            y,
            score: 0.0,
            z: 0.0,
            terms,
            excluded: Some("below_sea_level"),
        };
    }
    if let Some(wb) = ctx.and_then(|c| c.water_bodies)
        && wb[i] != 0
    {
        return SuitExplanation {
            x,
            y,
            score: 0.0,
            z: 0.0,
            terms,
            excluded: Some("water_body"),
        };
    }

    let slope_max = 4.0;
    let denom = (1.0 - sea).max(1e-6);
    let lake_r = ((gw as f64 / 170.0).round() as isize).max(2);

    let k = carrying_cap[i] as f64;
    let wa = water[i] as f64;
    let a = (1.0 - slope_n[i] as f64 / slope_max).max(0.0);
    let r = (field[i] as f64 - sea) / denom;
    let d = terrain_ruggedness_d(r);

    let (w_k, w_w, w_a, w_d) = if ctx.is_some() {
        (SUIT_W_FULL_K, SUIT_W_FULL_W, SUIT_W_FULL_A, SUIT_W_FULL_D)
    } else {
        (SUIT_W_BASE_K, SUIT_W_BASE_W, SUIT_W_BASE_A, SUIT_W_BASE_D)
    };
    push(&mut terms, "carrying_capacity", k, w_k);
    push(&mut terms, "water_access", wa, w_w);
    push(&mut terms, "gentle_slope", a, w_a);
    push(&mut terms, "terrain_form", d, w_d);
    let mut z = w_k * k + w_w * wa + w_a * a + w_d * d;

    match ctx {
        None => {
            let v = (wa * 1.2).min(1.0);
            push(&mut terms, "water_bonus", v, SUIT_W_BASE_C);
            z += SUIT_W_BASE_C * v;
        }
        Some(c) => {
            let flow_thresh = c.flow_thresh;

            // Ruling N -- see `build_settlement_suitability`'s own note at the
            // same term.
            let mut coast = c.coast_reach.map(|cr| cr[i] as f64).unwrap_or(0.0);
            if coast > 0.0
                && let Some(flow) = c.flow
                && flow[i] as f64 > flow_thresh * 3.0
            {
                coast = (coast + 0.6).min(1.0);
            }

            // Ruling N -- see `build_settlement_suitability`'s own note at the
            // same term.
            let river = c.river_reach.map(|rr| rr[i] as f64).unwrap_or(0.0);

            let mut lake = 0.0;
            if let Some(wb) = c.water_bodies {
                'lake: for dy in -lake_r..=lake_r {
                    for dx in -lake_r..=lake_r {
                        let nx = x as isize + dx;
                        let ny = y as isize + dy;
                        if nx < 0 || nx >= gw as isize || ny < 0 || ny >= gh as isize {
                            continue;
                        }
                        if wb[ny as usize * gw + nx as usize] == 2 {
                            lake = 0.55;
                            break 'lake;
                        }
                    }
                }
                let l_n = y > 0 && wb[(y - 1) * gw + x] == 2;
                let l_s = y < gh - 1 && wb[(y + 1) * gw + x] == 2;
                let l_e = x < gw - 1 && wb[i + 1] == 2;
                let l_w = x > 0 && wb[i - 1] == 2;
                if (l_n && l_s) || (l_e && l_w) {
                    lake = 1.0;
                }
            }

            let mut mineral = 0.0;
            if let Some(res) = c.resources {
                let s: f64 = SUIT_RESOURCE_KEYS
                    .iter()
                    .map(|k| resource_field(res, k)[i] as f64)
                    .sum();
                mineral = (s / (SUIT_RESOURCE_KEYS.len() as f64 / 3.0)).min(1.0);
            }

            let mut agri = 0.0;
            if let Some(rain) = c.rain {
                let rr = rain[i] as f64;
                let r_bell = if rr < 0.30 {
                    rr / 0.30
                } else if rr < 0.60 {
                    1.0
                } else if rr < 0.85 {
                    (0.85 - rr) / 0.25
                } else {
                    0.0
                };
                agri = (soil[i] as f64 * r_bell).clamp(0.0, 1.0);
            }

            let fl = c.flood.map(|f| f[i] as f64).unwrap_or(0.0);
            let build = if let Some(slope_raw) = c.slope_raw {
                ((1.0 - (slope_raw[i] as f64 * gw as f64 / slope_max).min(1.0)) * (1.0 - fl))
                    .clamp(0.0, 1.0)
            } else {
                a * (1.0 - fl)
            };

            let corr = c.corridor.map(|cr| cr[i] as f64).unwrap_or(0.0);
            let islet = c
                .landmass
                .map(|lm| (1.0 - lm[i] as f64 / ISLET_KNEE).max(0.0))
                .unwrap_or(0.0);

            push(&mut terms, "coastal_access", coast, SUIT_W_FULL_COAST);
            push(&mut terms, "river", river, SUIT_W_FULL_RIVER);
            push(&mut terms, "lake", lake, SUIT_W_FULL_LAKE);
            push(&mut terms, "minerals", mineral, SUIT_W_FULL_MINERAL);
            push(&mut terms, "route_corridor", corr, SUIT_W_FULL_CORRIDOR);
            push(&mut terms, "farmland", agri, SUIT_W_FULL_AGRI);
            push(&mut terms, "buildable_ground", build, SUIT_W_FULL_BUILD);
            push(&mut terms, "flood_risk", fl, -SUIT_W_FULL_FLOOD);
            push(&mut terms, "islet_penalty", islet, -SUIT_W_FULL_ISLET);

            z += SUIT_W_FULL_COAST * coast
                + SUIT_W_FULL_RIVER * river
                + SUIT_W_FULL_LAKE * lake
                + SUIT_W_FULL_MINERAL * mineral
                + SUIT_W_FULL_CORRIDOR * corr
                + SUIT_W_FULL_AGRI * agri
                + SUIT_W_FULL_BUILD * build
                - SUIT_W_FULL_FLOOD * fl
                - SUIT_W_FULL_ISLET * islet;
            // Ruling EX, as in `build_settlement_suitability`: listed and
            // added only when switched on.
            if let Some(rf) = c.river_front {
                let v = rf[i] as f64;
                push(&mut terms, "river_frontage", v, SUIT_W_FULL_RIVER_FRONT);
                z += SUIT_W_FULL_RIVER_FRONT * v;
            }
            // Finding F36, as in `build_settlement_suitability`.
            if let Some(cf) = c.confluence {
                let v = cf[i] as f64;
                push(&mut terms, "river_confluence", v, SUIT_W_SITE_CONFLUENCE);
                push(&mut terms, "coast_extra", coast, SUIT_W_SITE_COAST);
                z += SUIT_W_SITE_CONFLUENCE * v + SUIT_W_SITE_COAST * coast;
            }
        }
    }

    // Stable sort: equal contributions keep the insertion order above, so
    // the same world always explains a cell the same way.
    terms.sort_by(|p, q| q.contribution.abs().total_cmp(&p.contribution.abs()));

    SuitExplanation {
        x,
        y,
        score: clamp01(1.0 / (1.0 + js_exp(-6.0 * (z - 0.5)))) as f32,
        z,
        terms,
        excluded: None,
    }
}

/// One `findSettlementSeeds` candidate (reference HTML line 6418): a local
/// suitability maximum above threshold, with a suppression radius applied.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SettlementSeed {
    pub x: usize,
    pub y: usize,
    pub score: f32,
}

/// `findSettlementSeeds` (reference HTML line 6418): advisory local maxima
/// of `P_settle` above `thresh`, greedily suppressed within `supp_r` of
/// any already-accepted seed, sorted by score descending. Never places
/// settlements -- purely advisory. Pure post-processing over `suit`, no
/// new affordance data needed.
pub fn find_settlement_seeds(
    suit: &[f32],
    gw: usize,
    gh: usize,
    thresh: f64,
    supp_r: f64,
) -> Vec<SettlementSeed> {
    let mut cands = Vec::new();
    for y in 1..gh.saturating_sub(1) {
        for x in 1..gw.saturating_sub(1) {
            let i = y * gw + x;
            let v = suit[i];
            if (v as f64) < thresh {
                continue;
            }
            let mut is_max = true;
            'lp: for dy in -1isize..=1 {
                for dx in -1isize..=1 {
                    if dy == 0 && dx == 0 {
                        continue;
                    }
                    let j = (y as isize + dy) as usize * gw + (x as isize + dx) as usize;
                    if suit[j] > v {
                        is_max = false;
                        break 'lp;
                    }
                }
            }
            if is_max {
                cands.push(SettlementSeed { x, y, score: v });
            }
        }
    }
    cands.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap());
    let mut seeds: Vec<SettlementSeed> = Vec::new();
    let supp_r2 = supp_r * supp_r;
    for c in cands {
        let ok = !seeds.iter().any(|s| {
            let dx = c.x as f64 - s.x as f64;
            let dy = c.y as f64 - s.y as f64;
            dx * dx + dy * dy < supp_r2
        });
        if ok {
            seeds.push(c);
        }
    }
    seeds
}

/// A fresh Strahler stream-order pass over `field`/`flow`, matching the
/// reference's own `currentSettlementSuitability()` behaviour: `_riverNet`
/// is explicitly nulled at the end of `carveRiverValleys()` (reference
/// line 8783), so the network settlement suitability reads is ALWAYS
/// rebuilt fresh on the FINAL, post-carve field -- never the intermediate
/// state `WorldState.stream_order` was computed from mid-carve (before the
/// channel-lock stamp that follows it in `generate_terrain`). Confirmed by
/// direct comparison: `build_channels`'s own doc comment already cites it
/// as a line-for-line port of `buildRiverNetwork`'s channelization loop
/// (reference lines 4503-4522) -- the ALGORITHM already matches, the
/// earlier `WorldState.stream_order` value simply isn't computed on the
/// right INPUT for this specific caller. Reuses `build_channels`/
/// `strahler_from_receivers` directly rather than porting a second
/// receiver-tree implementation.
///
/// `integrate` is the world's own `WorldState::integrated_drainage`: when
/// `flow` was accumulated over the depression-filled routing surface, the
/// receiver tree must be built over that same surface or the network stops at
/// every pit the discharge flowed straight through (`RC_ENGINE_CHANGES.md`
/// §6g, "both trees need the same surface"). `false` is the old call exactly.
#[allow(clippy::too_many_arguments)]
pub fn fresh_river_order(
    field: &[f32],
    flow: &[f32],
    gw: usize,
    gh: usize,
    sea: f64,
    world: bool,
    river_density: f64,
    map_width_km: f64,
    integrate: bool,
) -> Vec<i16> {
    fresh_river_network(field, flow, gw, gh, sea, world, river_density, map_width_km, integrate).0
}

/// [`fresh_river_order`]'s network, with the **traced polylines** of the same
/// pass alongside the order raster.
///
/// Ruling N's river term needs both -- the polylines say which channels are
/// real connected waterways, the order raster says how big each one is where
/// it passes -- and they have to come from one `build_channels` call or they
/// describe two different networks. Every non-test caller of
/// [`fresh_river_order`] needs both, so that function is a wrapper over this
/// one rather than the other way round.
#[allow(clippy::too_many_arguments)]
pub fn fresh_river_network(
    field: &[f32],
    flow: &[f32],
    gw: usize,
    gh: usize,
    sea: f64,
    world: bool,
    river_density: f64,
    map_width_km: f64,
    integrate: bool,
) -> (Vec<i16>, Vec<Vec<(f64, f64)>>) {
    fresh_river_network_with(field, flow, gw, gh, sea, world, river_density, map_width_km, integrate, None, cartalith_hydrology::FillTilt::Breadth)
}

/// [`fresh_river_network`] for a world routed with a roughness (Ruling ER)
/// and a fill tilt (the 2026-11-13 basin routing): `rough` is
/// `cartalith_engine::routing_roughness_of` of the world's own
/// `WorldState::routing_roughness` and `tilt` is
/// `cartalith_engine::fill_tilt_of` of its `WorldState::basin_routing`, so
/// the tree rebuilt here is the tree the world's discharge was accumulated
/// along and its rivers were drawn on. `None` with
/// [`cartalith_hydrology::FillTilt::Breadth`] is `fresh_river_network`
/// exactly. Must never be handed a roughness or a tilt the world was not
/// generated with: the network would then describe rivers the map does not
/// draw.
#[allow(clippy::too_many_arguments)]
pub fn fresh_river_network_with(
    field: &[f32],
    flow: &[f32],
    gw: usize,
    gh: usize,
    sea: f64,
    world: bool,
    river_density: f64,
    map_width_km: f64,
    integrate: bool,
    rough: Option<&cartalith_hydrology::Roughness>,
    tilt: cartalith_hydrology::FillTilt,
) -> (Vec<i16>, Vec<Vec<(f64, f64)>>) {
    let route = cartalith_hydrology::routing_view_with(field, gw, gh, sea, world, integrate, tilt);
    let ch = cartalith_hydrology::build_channels_routed_with(
        field,
        &route,
        flow,
        gw,
        gh,
        sea,
        world,
        river_density,
        map_width_km,
        // Same rule as `generate_terrain`'s network, so both describe one
        // set of rivers (`build_channels_routed`'s `integrated` section).
        integrate,
        rough,
    );
    let order = cartalith_hydrology::strahler_from_receivers(&ch.recv, flow, &ch.chan);
    // `min_order = 1`, the same argument `generate_terrain`'s carve loop and
    // `urban_bridge`'s town-layout trace both pass -- so all three see the
    // same set of rivers.
    let polys = cartalith_hydrology::trace_river_polylines(&order, &ch.recv, gw, gh, 1);
    (order, polys)
}

/// [`fresh_river_order`]'s network with the **receiver tree** of the same pass
/// alongside the order raster: `(order, recv)`, `recv[i]` the downstream cell
/// of channel cell `i` or `-1` (`ChannelResult::recv`'s own sentinel).
///
/// What it is for (Ruling CD item 1): the Journey Planner costs River
/// Transport on real channels ([`JpRiverNet`]) and reads its flow direction
/// from `recv`. It is built with exactly the calls and arguments
/// [`fresh_river_network`] makes, so the planner's navigable cells are the
/// cells the Route tool's mixed domain discounts (`RouteInputs::build` reads
/// [`fresh_river_order`] with the same arguments), on the final field rather
/// than `WorldState`'s mid-carve channels, which a sculpt edit also leaves
/// stale. Must never diverge from [`fresh_river_network`]'s pass: the two
/// would then describe two different river networks.
#[allow(clippy::too_many_arguments)]
pub fn fresh_river_channels(
    field: &[f32],
    flow: &[f32],
    gw: usize,
    gh: usize,
    sea: f64,
    world: bool,
    river_density: f64,
    map_width_km: f64,
    integrate: bool,
) -> (Vec<i16>, Vec<i32>) {
    fresh_river_channels_with(field, flow, gw, gh, sea, world, river_density, map_width_km, integrate, None, cartalith_hydrology::FillTilt::Breadth)
}

/// [`fresh_river_channels`] for a world routed with a roughness (Ruling ER)
/// and a fill tilt (the 2026-11-13 basin routing); see
/// [`fresh_river_network_with`], whose pass this must stay identical to.
/// `None` with [`cartalith_hydrology::FillTilt::Breadth`] is
/// `fresh_river_channels` exactly.
#[allow(clippy::too_many_arguments)]
pub fn fresh_river_channels_with(
    field: &[f32],
    flow: &[f32],
    gw: usize,
    gh: usize,
    sea: f64,
    world: bool,
    river_density: f64,
    map_width_km: f64,
    integrate: bool,
    rough: Option<&cartalith_hydrology::Roughness>,
    tilt: cartalith_hydrology::FillTilt,
) -> (Vec<i16>, Vec<i32>) {
    let route = cartalith_hydrology::routing_view_with(field, gw, gh, sea, world, integrate, tilt);
    let ch = cartalith_hydrology::build_channels_routed_with(
        field,
        &route,
        flow,
        gw,
        gh,
        sea,
        world,
        river_density,
        map_width_km,
        integrate,
        rough,
    );
    let order = cartalith_hydrology::strahler_from_receivers(&ch.recv, flow, &ch.chan);
    (order, ch.recv)
}

// ===================== Phase 2 milestone 8: settlement placement + faction assignment =====================
// The pure, non-DOM-coupled core of `_civIterativeAutoWorld` (reference HTML line ~25336) --
// `PHASE2_SCOPE.md` milestone 8. That function itself reads `document.getElementById(...)` for
// user-fixed tier-count inputs and calls `alert()` on failure paths; neither belongs in a pure Rust
// crate, so the counts arrive as an argument (`place_settlements_with_counts`, read from
// `CivParams::want_counts` by the bridge) and this ports only the deterministic algorithm it calls: land-component labelling, snap
// seeds onto land then coast, faction assignment by landmass, settlement tier classification, and
// ocean-port detection. Stops before population/naming (`_civSettleName`/`_civBasePopForKind`,
// culture/economy -- milestone 9+, out of scope here).

use std::collections::{BTreeMap, HashMap, HashSet};

/// A settlement candidate after land/coast snapping, tagged with its
/// landmass id (reference: the `candidates` array in
/// `_civIterativeAutoWorld`, ~line 25393).
#[derive(Debug, Clone, Copy)]
pub struct SettlementCandidate {
    pub x: usize,
    pub y: usize,
    pub suit: f64,
    pub cont_id: i32,
}

/// Settlement tier (reference: the `isCapital`/`isCity`/`isTown`/
/// `isVillage` rank cascade inline in `_civIterativeAutoWorld`,
/// ~lines 25409-25421, plus the v0.75 `Metropolis` imperial seat that
/// [`civ_select_metropolises`] promotes *after* that cascade has run).
///
/// `Metropolis` is never produced by the placement cascade itself -- the
/// reference's own comment (line 23428) makes the same point about
/// `_CIV_BASE_POP_BY_KIND`: "metropolis is a promotion that runs later in
/// the pipeline than either of those two call sites". Every per-tier table
/// in this crate nevertheless carries its real reference value, because a
/// promoted metropolis flows straight into all of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettlementKind {
    /// v0.75 imperial seat (`CIV_SETTLEMENT_CLASSES` rank 5, reference line
    /// 14680) -- an opt-in promotion of a high-betweenness capital of a
    /// large polity, never seeded directly. See [`civ_select_metropolises`].
    Metropolis,
    Capital,
    City,
    Town,
    Village,
    Hamlet,
}

/// A placed settlement: land/coast-snapped position, faction, tier, and
/// ocean-port flag. Reference `_civIterativeAutoWorld` (~lines 25366-
/// 25425), stopping before population/naming (culture/economy,
/// `PHASE2_SCOPE.md` milestone 9+, out of scope here).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SettlementPlacement {
    pub x: usize,
    pub y: usize,
    pub suit: f64,
    pub faction: i32,
    pub capital: bool,
    pub kind: SettlementKind,
    pub coastal: bool,
}

/// 4-connected flood fill labelling every LAND cell's connected
/// component (reference `_civIterativeAutoWorld`'s own land-component
/// pass, ~lines 25366-25386). Deliberately NOT `build_landmass_quality`'s
/// 8-connected fill -- a different algorithm for a different purpose;
/// reusing it here would silently change which cells count as "the same
/// landmass" for faction assignment. `world` gates x-wrap, matching the
/// reference's `wrapX=!!state.world`. DFS via an explicit stack, matching
/// the reference's own `q.push`/`q.pop()` (used as a stack despite the
/// name) -- scan order and traversal order both preserved for determinism.
pub fn label_land_components(
    field: &[f32],
    gw: usize,
    gh: usize,
    sea: f64,
    world: bool,
) -> Vec<i32> {
    let n = gw * gh;
    let mut comp = vec![-1i32; n];
    let mut n_comp: i32 = 0;
    let mut stack: Vec<usize> = Vec::new();
    /// Four-connected neighbour x offsets (+x, -x, then the two vertical steps, which have dx 0); pairs with `DY4`.
    const DX4: [isize; 4] = [1, -1, 0, 0];
    /// Four-connected neighbour y offsets (the two horizontal steps have dy 0, then +y, -y); pairs with `DX4`.
    const DY4: [isize; 4] = [0, 0, 1, -1];

    for s in 0..n {
        if (field[s] as f64) < sea || comp[s] >= 0 {
            continue;
        }
        let id = n_comp;
        n_comp += 1;
        comp[s] = id;
        stack.clear();
        stack.push(s);
        while let Some(ci) = stack.pop() {
            let cx = (ci % gw) as isize;
            let cy = (ci / gw) as isize;
            for d in 0..4 {
                let mut nx = cx + DX4[d];
                let ny = cy + DY4[d];
                if world {
                    nx = ((nx % gw as isize) + gw as isize) % gw as isize;
                } else if nx < 0 || nx >= gw as isize {
                    continue;
                }
                if ny < 0 || ny >= gh as isize {
                    continue;
                }
                let ni = ny as usize * gw + nx as usize;
                if (field[ni] as f64) < sea || comp[ni] >= 0 {
                    continue;
                }
                comp[ni] = id;
                stack.push(ni);
            }
        }
    }
    comp
}

/// `_civLakeFlooded` (reference line 20737): true when (x,y) is
/// classified "land" by the coarse water-body raster but sits below a
/// neighbouring lake's pooled fill level, so it reads dry on the map but
/// wet once a sub-cell renderer floods the shoreline band. `lake_fill` is
/// `WaterBodies::fill_level` (milestone 2's `build_water_bodies` output).
fn civ_lake_flooded(
    x: usize,
    y: usize,
    field: &[f32],
    wb: &[u8],
    lake_fill: &[f32],
    gw: usize,
    gh: usize,
) -> bool {
    let h = field[y * gw + x];
    for dy in -1isize..=1 {
        for dx in -1isize..=1 {
            let nx = x as isize + dx;
            let ny = y as isize + dy;
            if nx < 0 || nx >= gw as isize || ny < 0 || ny >= gh as isize {
                continue;
            }
            let ni = ny as usize * gw + nx as usize;
            if wb[ni] == 2 && lake_fill[ni] > h {
                return true;
            }
        }
    }
    false
}

/// `_civSnapLand` (reference line 20747): spiral outward (Chebyshev
/// rings, scan order dy-outer/dx-inner, first hit wins) up to `max_r` for
/// the nearest dry cell -- guards a settlement seed from spawning in a
/// lake when coarse-grid coordinates round into water at full
/// resolution. Does NOT world-wrap -- the reference's own search offsets
/// are unwrapped, bounded strictly by grid edges regardless of
/// `state.world`.
#[allow(clippy::too_many_arguments)]
fn civ_snap_land(
    x: usize,
    y: usize,
    max_r: isize,
    field: &[f32],
    wb: &[u8],
    lake_fill: &[f32],
    gw: usize,
    gh: usize,
    sea: f64,
) -> Option<(usize, usize)> {
    let dry = |xx: isize, yy: isize| -> bool {
        if xx < 0 || xx >= gw as isize || yy < 0 || yy >= gh as isize {
            return false;
        }
        let i = yy as usize * gw + xx as usize;
        (field[i] as f64) >= sea
            && wb[i] == 0
            && !civ_lake_flooded(xx as usize, yy as usize, field, wb, lake_fill, gw, gh)
    };
    if dry(x as isize, y as isize) {
        return Some((x, y));
    }
    for r in 1..=max_r {
        for dy in -r..=r {
            for dx in -r..=r {
                if dx.abs().max(dy.abs()) != r {
                    continue;
                }
                let xx = x as isize + dx;
                let yy = y as isize + dy;
                if dry(xx, yy) {
                    return Some((xx as usize, yy as usize));
                }
            }
        }
    }
    None
}

/// `_civSnapToWaterEdge` (reference line 20787, v1.36/v1.39): nudges a
/// site onto the nearest habitable water-edge cell within
/// `SETTLE_WATER_SNAP_KM` (`opts.maxKm` in the reference; `max_km` here),
/// if -- and only if -- that cell scores no worse than `tolerance` times
/// the site's own suitability. Ocean, lake, AND river all count as
/// "water" (`is_water`/`is_river`/`waterish`), unlike [`civ_snap_coast`]
/// above, which is ocean-shore-only; `habitable` additionally excludes the
/// flood zone (`SETTLE_FLOOD_SAFE`) -- the intent is the historical
/// waterfront-for-transport rule, "the bank terrace, not the channel".
///
/// This is the reference's real two-phase settlement-placement design:
/// suitability alone chooses WHERE (soil, defensibility, resources,
/// carrying capacity -- [`build_settlement_suitability`]), and only once
/// that region is chosen does this bounded, separate post-process decide
/// whether nudging the site a short distance toward water is worth the
/// (capped) suitability cost. It is not a snap-to-nearest-water step
/// layered indiscriminately onto every candidate: `on_edge` makes it a
/// no-op for a site already on the water, and the final `there <
/// here*tolerance` check refuses any move that would cost the site more
/// than that budget -- so a materially better inland site is never dragged
/// to a mediocre waterfront just to touch it.
///
/// `PHASE2_SCOPE.md` milestone 8's own golden-parity harness deliberately
/// scoped this function OUT of [`place_settlements`] (see that function's
/// own doc comment: only `_civSnapLand`/`_civSnapCoast`/`_civIsCoastal`/
/// `_civAssignLandmassFactions` were wired in) as reference logic reaching
/// into cached DOM/global state (`currentWaterBodies`/`currentFloodField`/
/// `flowField`) rather than a pure per-cell formula. That scoping left a
/// real gap: `place_settlements` never applied this snap, so a settlement
/// whose suitability optimum sat a cell or two off the actual coastline or
/// riverbank stayed there -- the coastal FLAG (`civ_is_coastal`, a wider
/// radius than this snap ever reaches) could still read true from water
/// merely being nearby, while the pin itself was visibly not on the water
/// once zoomed in. Ported and wired into `place_settlements` below as the
/// fix for that gap (owner report 2026-08-19), matching the reference's
/// own v1.36 changelog numbers for the same complaint ("79.3% of
/// settlements on the water edge vs 65.5%, mean river distance
/// 16.3 -> 3.6 km").
///
/// Loop order matters for parity, not just for correctness: ties within
/// half a cell of the true nearest distance are broken by ascending
/// row-then-column scan order when suitability doesn't discriminate
/// (verified against the real reference via a small hand-built harness --
/// see this file's own `tests::civ_snap_to_water_edge_matches_reference_*`
/// unit tests below), so `dy` must be the outer loop and `dx` the inner
/// one, both ascending, exactly as here.
#[allow(clippy::too_many_arguments)]
fn civ_snap_to_water_edge(
    gx: usize,
    gy: usize,
    field: &[f32],
    wb: &[u8],
    lake_fill: &[f32],
    flood: Option<&[f32]>,
    flow: Option<&[f32]>,
    flow_thresh: f64,
    gw: usize,
    gh: usize,
    sea: f64,
    suit: Option<&[f32]>,
    max_km: f64,
    cell_km: f64,
    tolerance: f64,
) -> Option<(usize, usize)> {
    let max_r = (((max_km / cell_km.max(1e-6)).round()) as isize).max(1);
    let x0 = gx.min(gw.saturating_sub(1));
    let y0 = gy.min(gh.saturating_sub(1));
    let i0 = y0 * gw + x0;

    let is_water = |x: isize, y: isize| -> bool {
        if x < 0 || y < 0 || x >= gw as isize || y >= gh as isize {
            return false;
        }
        let i = y as usize * gw + x as usize;
        (field[i] as f64) < sea || wb[i] == 2
    };
    let is_river = |x: isize, y: isize| -> bool {
        let Some(flow) = flow else { return false };
        if x < 0 || y < 0 || x >= gw as isize || y >= gh as isize {
            return false;
        }
        (flow[y as usize * gw + x as usize] as f64) > flow_thresh
    };
    let waterish = |x: isize, y: isize| is_water(x, y) || is_river(x, y);
    let habitable = |x: isize, y: isize| -> bool {
        if x < 0 || y < 0 || x >= gw as isize || y >= gh as isize {
            return false;
        }
        let (ux, uy) = (x as usize, y as usize);
        let i = uy * gw + ux;
        if (field[i] as f64) < sea {
            return false;
        }
        if wb[i] != 0 {
            return false;
        }
        if civ_lake_flooded(ux, uy, field, wb, lake_fill, gw, gh) {
            return false;
        }
        if let Some(fl) = flood
            && (fl[i] as f64) > SETTLE_FLOOD_SAFE
        {
            return false;
        }
        true
    };
    let on_edge = |x: isize, y: isize| -> bool {
        if !habitable(x, y) {
            return false;
        }
        for dy in -1..=1 {
            for dx in -1..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                if waterish(x + dx, y + dy) {
                    return true;
                }
            }
        }
        false
    };

    if on_edge(x0 as isize, y0 as isize) {
        return None;
    }

    let mut best: Option<(usize, usize)> = None;
    let mut best_d = f64::INFINITY;
    let mut best_s = f64::NEG_INFINITY;
    for dy in -max_r..=max_r {
        let yy = y0 as isize + dy;
        if yy < 0 || yy >= gh as isize {
            continue;
        }
        for dx in -max_r..=max_r {
            let xx = x0 as isize + dx;
            if xx < 0 || xx >= gw as isize {
                continue;
            }
            let d = js_hypot(dx as f64, dy as f64);
            if d > max_r as f64 || d == 0.0 {
                continue;
            }
            if !on_edge(xx, yy) {
                continue;
            }
            let sv = suit.map_or(0.0, |s| s[yy as usize * gw + xx as usize] as f64);
            if d < best_d - 0.5 || ((d - best_d).abs() <= 0.5 && sv > best_s) {
                best = Some((xx as usize, yy as usize));
                best_d = d;
                best_s = sv;
            }
        }
    }
    let (bx, by) = best?;
    if let Some(s) = suit {
        let here = s[i0] as f64;
        let there = s[by * gw + bx] as f64;
        if there < here * tolerance {
            return None;
        }
    }
    Some((bx, by))
}

/// `_civSnapCoast` (reference line 20841): if (x,y) sits within `max_r`
/// cells of the ocean (water-body class 1), relocate to the best SHORE
/// cell (dry land 4-adjacent to ocean) by highest suitability, nearest
/// wins ties. `used` prevents two seeds converging on the same shore
/// cell (mutated in place, matching the reference's shared `Set`).
#[allow(clippy::too_many_arguments)]
fn civ_snap_coast(
    x: usize,
    y: usize,
    max_r: isize,
    suit: &[f32],
    used: &mut HashSet<usize>,
    field: &[f32],
    wb: &[u8],
    gw: usize,
    gh: usize,
    sea: f64,
    world: bool,
) -> Option<(usize, usize)> {
    /// Four-connected neighbour x offsets, as in `label_land_components`; used by `civ_snap_coast` to test whether a dry cell touches ocean water.
    const DX4: [isize; 4] = [1, -1, 0, 0];
    /// Four-connected neighbour y offsets; pairs with `DX4`.
    const DY4: [isize; 4] = [0, 0, 1, -1];
    let mut best: Option<(usize, usize, usize)> = None;
    let mut bs = f64::NEG_INFINITY;
    let mut bd = f64::INFINITY;
    for dy in -max_r..=max_r {
        let ny = y as isize + dy;
        if ny < 0 || ny >= gh as isize {
            continue;
        }
        for dx in -max_r..=max_r {
            let mut nx = x as isize + dx;
            if world {
                nx = ((nx % gw as isize) + gw as isize) % gw as isize;
            } else if nx < 0 || nx >= gw as isize {
                continue;
            }
            let ni = ny as usize * gw + nx as usize;
            if (field[ni] as f64) < sea || wb[ni] != 0 {
                continue;
            }
            let mut shore = false;
            for d in 0..4 {
                let mut qx = nx + DX4[d];
                let qy = ny + DY4[d];
                if world {
                    qx = ((qx % gw as isize) + gw as isize) % gw as isize;
                } else if qx < 0 || qx >= gw as isize {
                    continue;
                }
                if qy < 0 || qy >= gh as isize {
                    continue;
                }
                if wb[qy as usize * gw + qx as usize] == 1 {
                    shore = true;
                    break;
                }
            }
            if !shore || used.contains(&ni) {
                continue;
            }
            let sv = suit[ni] as f64;
            let d = js_hypot(dx as f64, dy as f64);
            if sv > bs + 1e-9 || ((sv - bs).abs() <= 1e-9 && d < bd) {
                bs = sv;
                bd = d;
                best = Some((nx as usize, ny as usize, ni));
            }
        }
    }
    let (bx, by, bi) = best?;
    used.insert(bi);
    Some((bx, by))
}

/// `_civIsCoastal` (reference line 20917): true if any cell within
/// circular radius `r` (`dx*dx+dy*dy<=r*r`) is water. `ocean_only`
/// restricts to water-body class 1 -- a settlement on an enclosed
/// inland-sea/lake shore is waterside but not a sea-lane port.
///
/// **x wraps only when `world` is set** (a whole-world map that wraps in
/// longitude), the same conditional wrap `civ_snap_coast` uses. The
/// reference wraps unconditionally (`nx=((gx+dx)+GW)%GW`, no `state.world`
/// guard), so on a flat map a settlement near the east edge read as coastal
/// because of ocean at the west edge, with no coastline between them. The
/// owner ruled that a defect to fix, not a quirk to keep (Ruling AR,
/// `LARGE_ITEM_RULINGS.md`, 2026-09-24), with the goldens it moves
/// re-baselined and disclosed beside the values. On a world map the answer
/// is unchanged.
///
/// # Ruling N names this function and this function was left alone. Why.
///
/// `LARGE_ITEM_RULINGS.md`'s Ruling N (2026-09-20) lists *"`civ_is_coastal`,
/// a wider radius-proximity-to-any-ocean-cell proxy"* alongside the
/// suitability river term as deciding "has coast" from a proxy, and says the
/// fix re-baselines both. The suitability half shipped as
/// [`build_coast_reach`]. **This function did not change, and that was a
/// decision made against measurement, not an oversight.** Three reasons, in
/// the order they actually decided it:
///
/// 1. **It does not have the defect the traced line fixes.** What made the
///    suitability term wrong was `build_coast_sdf` measuring distance to the
///    nearest water cell *of any kind*, so a lake read as the sea. This
///    function has always tested `wb[i] == 1` -- `build_water_bodies`' ocean
///    class -- at every one of its three call sites (`ocean_only: true`).
///    A lake was never coast here.
/// 2. **Measured, the two agree except on the seam.** Over two generated
///    worlds every single cell where this function says coastal and no
///    traced ocean coastline lies within the same radius -- 108 of 108 at
///    96x64, 110 of 110 at 192x128 -- has its ocean reachable *only across
///    the x-wrap*, on a map that is not a wrapping world. **Zero** had an
///    in-bounds ocean cell with no ocean shoreline in range, which is the
///    shape Ruling N's defect would take. The converse disagreements are the
///    half-cell shell where the interpolated shoreline is nearer than the
///    water cell centre. At real settlement positions across ten worlds, 2
///    of 92 differ, and both sit within five cells of the east edge of a
///    non-wrapping map -- the wrap again.
/// 3. **So changing it would re-baseline the wrap quirk, not the proxy.**
///    `cartalith_spatial::contour_polylines` does not wrap at all (it
///    returns two open chains at the seam), so a traced version would
///    *lose* seam behaviour on a genuine world map while "fixing" it on a
///    flat one -- and this flag drives port and sea-lane eligibility, a
///    second blast radius past the suitability one, on a path the owner's
///    constraint (*a term inside the existing suitability ranking*) does
///    not reach.
///
/// **The one real defect that measurement found was the wrap itself**: on
/// a non-wrapping map the unconditional wrap let a settlement five cells
/// from the east edge read as coastal because of ocean at the *west* edge,
/// with no continuous coastline between them. Ruling N did not authorise
/// that change; Ruling AR (2026-09-24) did, and the `world` guard above is
/// it. Points 1 and 3 still hold for the proxy itself.
#[allow(clippy::too_many_arguments)]
fn civ_is_coastal(
    x: usize,
    y: usize,
    r: isize,
    ocean_only: bool,
    field: &[f32],
    wb: Option<&[u8]>,
    gw: usize,
    gh: usize,
    sea: f64,
    world: bool,
) -> bool {
    let wb = if ocean_only { wb } else { None };
    for dy in -r..=r {
        let ny = y as isize + dy;
        if ny < 0 || ny >= gh as isize {
            continue;
        }
        for dx in -r..=r {
            if dx * dx + dy * dy > r * r {
                continue;
            }
            let nx = x as isize + dx;
            let nx = if world {
                (nx % gw as isize + gw as isize) % gw as isize
            } else if nx < 0 || nx >= gw as isize {
                continue;
            } else {
                nx
            };
            let i = ny as usize * gw + nx as usize;
            let hit = match wb {
                Some(w) => w[i] == 1,
                None => (field[i] as f64) < sea,
            };
            if hit {
                return true;
            }
        }
    }
    false
}

/// `_civAssignLandmassFactions` (reference line 25022): apportions
/// faction "seats" across landmasses (capacity-weighted, iterative,
/// capped by each landmass's own candidate count), then assigns concrete
/// faction ids -- a landmass with exactly one seat gets its whole
/// candidate list; a landmass with K>1 seeds by suitability+spacing (5
/// attempts, halving minimum separation each attempt, falling back to
/// top-suitability-regardless-of-spacing if the spacing search never
/// finds enough), then assigns every other candidate on that landmass to
/// its nearest seed. Deterministic by construction (fixed iteration over
/// ascending-sorted landmass ids, no RNG) -- golden-verified bit-exact.
pub fn assign_landmass_factions(
    candidates: &[SettlementCandidate],
    faction_count: i32,
) -> (Vec<i32>, Vec<bool>) {
    // Ruling HK: zero factions (the New World floor is 0) claims nothing -- every place is loose
    // (`0`, "Unclaimed") and none is a capital. Without this the `.max(1)` below read 0 as one
    // faction and quietly seeded a faction 1 over the whole map. Output for any count >= 1 is
    // untouched, which is why no section 7p switch gates the new floor.
    if faction_count <= 0 {
        return (vec![0; candidates.len()], vec![false; candidates.len()]);
    }
    let mut by_cont: BTreeMap<i32, Vec<usize>> = BTreeMap::new();
    for (idx, c) in candidates.iter().enumerate() {
        by_cont.entry(c.cont_id).or_default().push(idx);
    }
    let cont_ids: Vec<i32> = by_cont.keys().copied().collect(); // BTreeMap: already ascending
    let l = cont_ids.len() as i32;

    let mut primary_faction_of: HashMap<i32, i32> = HashMap::new();
    {
        let mut fi: i32 = 1;
        for &cid in &cont_ids {
            primary_faction_of.insert(cid, fi);
            fi = fi % faction_count.max(1) + 1;
        }
    }

    let capacity_of: HashMap<i32, f64> = cont_ids
        .iter()
        .map(|&cid| {
            (
                cid,
                by_cont[&cid]
                    .iter()
                    .map(|&i| candidates[i].suit.max(0.05))
                    .sum(),
            )
        })
        .collect();
    let mut seats_of: HashMap<i32, i32> = cont_ids.iter().map(|&cid| (cid, 1)).collect();
    let mut spare_seats = (faction_count - l).max(0);
    while spare_seats > 0 {
        let mut best: Option<i32> = None;
        let mut best_score = -1.0f64;
        for &cid in &cont_ids {
            let seats = seats_of[&cid];
            let n = by_cont[&cid].len() as i32;
            if seats >= n {
                continue;
            }
            let score = capacity_of[&cid] / (seats + 1) as f64;
            if score > best_score {
                best_score = score;
                best = Some(cid);
            }
        }
        match best {
            Some(cid) => {
                *seats_of.get_mut(&cid).unwrap() += 1;
                spare_seats -= 1;
            }
            None => break,
        }
    }

    let mut next_spare_id = l + 1;
    let mut faction_ids_of: HashMap<i32, Vec<i32>> = HashMap::new();
    for &cid in &cont_ids {
        let mut ids = vec![primary_faction_of[&cid]];
        for _ in 1..seats_of[&cid] {
            ids.push(next_spare_id);
            next_spare_id += 1;
        }
        faction_ids_of.insert(cid, ids);
    }

    let mut faction_of = vec![1i32; candidates.len()];
    let mut capital_of = vec![false; candidates.len()];
    for &cid in &cont_ids {
        let idxs = &by_cont[&cid];
        let ids = &faction_ids_of[&cid];
        if ids.len() == 1 {
            for &i in idxs {
                faction_of[i] = ids[0];
            }
            capital_of[idxs[0]] = true;
            continue;
        }
        let mut ranked = idxs.clone();
        ranked.sort_by(|&a, &b| candidates[b].suit.partial_cmp(&candidates[a].suit).unwrap());

        let (mut min_x, mut max_x, mut min_y, mut max_y) = (
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
        );
        for &i in idxs {
            let (x, y) = (candidates[i].x as f64, candidates[i].y as f64);
            min_x = min_x.min(x);
            max_x = max_x.max(x);
            min_y = min_y.min(y);
            max_y = max_y.max(y);
        }
        let diag_raw = js_hypot(max_x - min_x, max_y - min_y);
        let diag = if diag_raw == 0.0 { 1.0 } else { diag_raw };
        let mut min_sep = diag / (2.0 * (ids.len() as f64).sqrt());
        let mut seeds: Vec<usize> = Vec::new();
        for _attempt in 0..5 {
            if seeds.len() >= ids.len() {
                break;
            }
            seeds.clear();
            for &i in &ranked {
                if seeds.len() >= ids.len() {
                    break;
                }
                let c = &candidates[i];
                let ok = seeds.iter().all(|&si| {
                    let s = &candidates[si];
                    let dx = s.x as f64 - c.x as f64;
                    let dy = s.y as f64 - c.y as f64;
                    js_hypot(dx, dy) >= min_sep
                });
                if ok {
                    seeds.push(i);
                }
            }
            min_sep *= 0.5;
        }
        for &i in &ranked {
            if seeds.len() >= ids.len() {
                break;
            }
            if !seeds.contains(&i) {
                seeds.push(i);
            }
        }
        for &i in &seeds {
            capital_of[i] = true;
        }
        for &i in idxs {
            let c = &candidates[i];
            let mut bi = seeds[0];
            let mut bd = f64::INFINITY;
            for &si in &seeds {
                let s = &candidates[si];
                let dx = s.x as f64 - c.x as f64;
                let dy = s.y as f64 - c.y as f64;
                let d = js_hypot(dx, dy);
                if d < bd {
                    bd = d;
                    bi = si;
                }
            }
            let pos = seeds.iter().position(|&x| x == bi).unwrap();
            faction_of[i] = ids[pos];
        }
    }
    (faction_of, capital_of)
}

/// The pure, non-DOM-coupled core of `_civIterativeAutoWorld` (reference
/// ~lines 25336-25425, stopping before population/naming): land-component
/// labelling, snap seeds onto land then coast, faction assignment by
/// landmass, settlement tier classification, ocean-port detection, and
/// (owner report 2026-08-19, `PHASE2_SCOPE.md` milestone 8's own
/// deliberately-scoped-out step, ported here) the water-edge snap
/// (`_civSnapToWaterEdge`, reference line 25558's "v1.39: water-edge snap"
/// block) that nudges the final site onto an actual river/lake/coast edge
/// when that costs little suitability -- see [`civ_snap_to_water_edge`]'s
/// own doc comment for why this closes a real placement-fidelity gap, not
/// a cosmetic one. `max_places = min(40, max(8, (gw*gh/65536*20)|0))`
/// matches the reference's own default; the `wantCounts` branch that
/// overrides it is [`place_settlements_with_counts`]. The v1.46
/// landmass-scoped coastal-PREFERENCE swap (reference line 25447,
/// redistributing WHICH settlements are coastal to hit a per-landmass
/// target share) and the crossroads-settlement promotion pass (reference
/// line ~25607) are both separate, larger, not-yet-ported reference
/// features and out of scope for this fix -- this only corrects the
/// GEOMETRY of a chosen site, it does not change which sites get chosen.
///
/// `coastal` is computed from the FINAL (post-water-edge-snap) position,
/// a deliberate departure from the reference's own statement order (which
/// computes `_civIsCoastal` once, before `_civSnapToWaterEdge` runs, and
/// never re-checks it -- reference lines 25423 vs 25558). Recomputing here
/// costs nothing extra (the position and `civ_is_coastal` both already
/// exist) and removes any chance of the flag going stale relative to
/// where the pin actually renders -- `DECISIONS.md` §7a "principled
/// equivalence" territory: the reference's own ordering is a latent
/// inconsistency (never observed to matter in practice, since the snap
/// only ever moves a site closer to water) rather than an intentional
/// design the port needs to preserve bit-for-bit.
///
/// Named `_with_water_edge_snap` rather than replacing the original
/// `place_settlements` in place because `cartalith-godot`'s bridge call site
/// was mid-edit by a concurrent session when this fix landed (Travel Library
/// `#[func]` boundary, unrelated) and could not safely be touched.
///
/// **That constraint is gone, and this doc claimed otherwise until
/// 2026-09-01.** The bridge switched: `cartalith-godot/src/lib.rs`'s
/// auto-populate path calls *this* function, and so do both golden-parity
/// settlement tests. (The two `_peakaudit_*` examples that also called it
/// were deleted 2026-09-03, the memory audit having closed.) **This is the
/// production entry point; nothing calls [`place_settlements`] any more.**
/// It is kept as the pre-snap reference (see its own doc), not as a
/// compilation crutch, and no call-site change remains outstanding.
#[allow(clippy::too_many_arguments)]
pub fn place_settlements_with_water_edge_snap(
    seeds: &[SettlementSeed],
    suit: &[f32],
    field: &[f32],
    wb: &[u8],
    lake_fill: &[f32],
    gw: usize,
    gh: usize,
    sea: f64,
    world: bool,
    faction_count: i32,
    flood: &[f32],
    flow: &[f32],
    flow_thresh: f64,
    map_width_km: f64,
) -> Vec<SettlementPlacement> {
    place_settlements_with_counts(
        seeds, suit, field, wb, lake_fill, gw, gh, sea, world, faction_count, flood, flow, flow_thresh, map_width_km, None,
    )
}

/// [`place_settlements_with_water_edge_snap`] with the reference's
/// `wantCounts` branch (`_civIterativeAutoWorld`, v2.11 lines 25863-25876 and
/// 25925-25931): user-fixed per-tier counts in `[capital, city, town,
/// village, hamlet]` order.
///
/// `Some(w)` changes two things and nothing else: `max_places` becomes the
/// sum of `w`, and the rank cascade is REPLACED by the reference's stateful
/// quota classifier -- a capital seat (`capital_of[rank]`) takes the capital
/// quota first; otherwise a place takes the first tier, capital -> hamlet,
/// with quota left; with every quota spent it is a hamlet. Note the second
/// clause includes `capital`: while capital quota remains, a non-seat can take
/// it, exactly as the reference's own `for(const k of ['capital',...])` does.
///
/// `None` is the other function, by control flow: the same `max_places`
/// expression and the same cascade, untouched.
///
/// `capital` (this port's territory-seat flag, which the reference does not
/// have) stays `capital_of[rank]` whatever tier the quota hands the place,
/// the same rule [`civ_iterative_network`] follows when it moves `kind` --
/// asking for zero capitals must not leave every faction without a seat.
#[allow(clippy::too_many_arguments)]
pub fn place_settlements_with_counts(
    seeds: &[SettlementSeed],
    suit: &[f32],
    field: &[f32],
    wb: &[u8],
    lake_fill: &[f32],
    gw: usize,
    gh: usize,
    sea: f64,
    world: bool,
    faction_count: i32,
    flood: &[f32],
    flow: &[f32],
    flow_thresh: f64,
    map_width_km: f64,
    want_counts: Option<[usize; 5]>,
) -> Vec<SettlementPlacement> {
    place_settlements_on_rivers(
        seeds, suit, field, wb, lake_fill, gw, gh, sea, world, faction_count, flood, flow, flow_thresh, map_width_km, want_counts,
        None, false, false, false,
    )
}

/// Where river-town candidates may be moved to, for
/// [`place_settlements_on_rivers`] and [`civ_seed_villages_on_rivers`]: the
/// [`build_river_on`] raster and the reach [`civ_settle_on_river`] searches.
#[derive(Clone, Copy)]
pub struct RiverOn<'a> {
    /// [`build_river_on`] over the map's own river network.
    pub on: &'a [bool],
    /// Half-side of the search square, in cells:
    /// [`urban_adapter::um_site_kind_radius_cells`].
    pub reach: isize,
}

/// [`place_settlements_with_counts`] with Ruling EX's river constraint
/// (`civ.river_front`, owner 2026-11-14): `Some(r)` moves each placed town
/// that has the map's river within `r.reach` cells, but is not on it, onto the
/// best-ranked cell on it ([`civ_settle_on_river`]), after the water-edge snap
/// and before the coastal flag is taken, so the flag describes where the pin
/// is. The cell must be dry land in the sense [`civ_snap_land`] tests, on the
/// town's own landmass, and not touching (Chebyshev distance 1) a town placed
/// before it in rank order.
///
/// `shore` is Ruling FI's shore nudge (`civ.port_shore`, owner 2026-11-16):
/// a town [`civ_is_coastal`] badges as a port candidate whose own town box
/// holds no sea (`urban_adapter::um_box_has_sea`) is moved, after the river
/// constraint, onto the nearest cell within [`SHORE_NUDGE_KM`] whose box does
/// ([`civ_settle_on_shore`]; a town on its river keeps to the river where it
/// can), under the same dry-land, landmass and spacing tests. A town the radius
/// test does not badge is never moved by it.
///
/// `port_reach` is Ruling FK item 2 (`civ.port_reach`, owner 2026-11-16): the
/// radius [`civ_is_coastal`] badges a port candidate within is
/// [`PORT_REACH_KM`] (about 4 km) instead of the reference's
/// `max(6, floor(gw / 60))` cells (about 12.5 km at 384), through
/// [`civ_port_radius_cells`]. It decides the badge everywhere this function
/// takes it, so it also decides which towns the shore nudge may move.
///
/// `wrap_ocean` (RX-07): the distance to the ocean that widens the water-edge search runs across the seam. The app
/// passes `world`. It is not `world` itself because the golden tests run wrapped worlds through this body and the
/// reference's distance stops at the edge.
///
/// `None`, `false`, `false` and `false` are [`place_settlements_with_counts`] by control flow:
/// the reference boundary (`DECISIONS.md` section 7p) and every golden-parity
/// caller.
#[allow(clippy::too_many_arguments)]
pub fn place_settlements_on_rivers(
    seeds: &[SettlementSeed],
    suit: &[f32],
    field: &[f32],
    wb: &[u8],
    lake_fill: &[f32],
    gw: usize,
    gh: usize,
    sea: f64,
    world: bool,
    faction_count: i32,
    flood: &[f32],
    flow: &[f32],
    flow_thresh: f64,
    map_width_km: f64,
    want_counts: Option<[usize; 5]>,
    river: Option<RiverOn<'_>>,
    shore: bool,
    port_reach: bool,
    wrap_ocean: bool,
) -> Vec<SettlementPlacement> {
    let max_places = match want_counts {
        Some(w) => w.iter().sum(),
        None => (((gw * gh) as f64 / 65536.0 * 20.0) as i64).clamp(8, 40) as usize,
    };
    let mut quota = want_counts;

    let comp = label_land_components(field, gw, gh, sea, world);

    let coast_snap_r: isize = ((gw as f64 / 160.0) as isize).max(4);
    let mut used_shore: HashSet<usize> = HashSet::new();

    let mut candidates: Vec<SettlementCandidate> = Vec::new();
    for s in seeds.iter().take(max_places) {
        let Some((sx, sy)) = civ_snap_land(s.x, s.y, 6, field, wb, lake_fill, gw, gh, sea) else {
            continue;
        };
        let (fx, fy) = civ_snap_coast(
            sx,
            sy,
            coast_snap_r,
            suit,
            &mut used_shore,
            field,
            wb,
            gw,
            gh,
            sea,
            world,
        )
        .unwrap_or((sx, sy));
        let cont_id = comp[fy * gw + fx];
        if cont_id < 0 {
            continue;
        }
        candidates.push(SettlementCandidate {
            x: fx,
            y: fy,
            suit: s.score as f64,
            cont_id,
        });
    }
    if candidates.is_empty() {
        return Vec::new();
    }

    let (faction_of, capital_of) = assign_landmass_factions(&candidates, faction_count);

    let cell_km = (map_width_km / gw as f64).max(1e-6);
    // Ruling FK item 2 (`port_reach`): about 4 km; off, the reference's radius.
    let coast_r: isize = civ_port_radius_cells(gw, cell_km, port_reach);
    // `_umSiteProfile(pl).coastDistKm` (reference line 25574's `seaNear`
    // gate) is urban-morphology apparatus this port hasn't built; the same
    // "how far is the real ocean, in km" scalar is already available from
    // the ocean chamfer distance field this crate ports elsewhere
    // (`civ_ocean_dist_field`), so that's what drives the seaNear widening
    // here instead of porting `_umSiteProfile` for one number.
    let ocean_dist = civ_ocean_dist_field(Some(wb), field, gw, gh, sea, wrap_ocean);
    // Final positions so far, rank order: the river constraint's and the shore
    // nudge's spacing test.
    let mut placed: Vec<(usize, usize)> = Vec::new();
    // Ruling FI's nudge reach, in whole cells of this grid (at least one).
    let shore_reach = ((SHORE_NUDGE_KM / cell_km).floor() as isize).max(1);

    candidates
        .iter()
        .enumerate()
        .map(|(rank, c)| {
            let is_capital = capital_of[rank];
            let kind = if let Some(q) = quota.as_mut() {
                civ_quota_tier(q, is_capital)
            } else {
                let is_city = !is_capital && rank < 4;
                let is_town = !is_capital && !is_city && rank < 12;
                let is_village = !is_capital && !is_city && !is_town && rank < 24;
                if is_capital {
                    SettlementKind::Capital
                } else if is_city {
                    SettlementKind::City
                } else if is_town {
                    SettlementKind::Town
                } else if is_village {
                    SettlementKind::Village
                } else {
                    SettlementKind::Hamlet
                }
            };
            let sea_near =
                (ocean_dist[c.y * gw + c.x] as f64) * cell_km <= SETTLE_WATER_SNAP_KM * 2.5;
            let (max_km, tolerance) = if sea_near {
                (SETTLE_WATER_SNAP_KM * 2.5, SETTLE_COAST_SWAP_TOLERANCE)
            } else {
                (SETTLE_WATER_SNAP_KM, SETTLE_WATER_SNAP_DEFAULT_TOLERANCE)
            };
            let (fx, fy) = civ_snap_to_water_edge(
                c.x,
                c.y,
                field,
                wb,
                lake_fill,
                Some(flood),
                Some(flow),
                flow_thresh,
                gw,
                gh,
                sea,
                Some(suit),
                max_km,
                cell_km,
                tolerance,
            )
            .unwrap_or((c.x, c.y));
            // Ruling EX's river constraint; `None` leaves (fx, fy) alone.
            let (fx, fy) = match river {
                Some(r) => {
                    let home = comp[fy * gw + fx];
                    let dry = |x: usize, y: usize| {
                        let i = y * gw + x;
                        (field[i] as f64) >= sea && wb[i] == 0 && !civ_lake_flooded(x, y, field, wb, lake_fill, gw, gh)
                    };
                    let clear = |x: usize, y: usize| {
                        placed.iter().all(|&(px, py): &(usize, usize)| px.abs_diff(x).max(py.abs_diff(y)) > 1)
                    };
                    civ_settle_on_river(fx, fy, r.on, suit, gw, gh, r.reach, |x, y| {
                        dry(x, y) && comp[y * gw + x] == home && clear(x, y)
                    })
                    .unwrap_or((fx, fy))
                }
                None => (fx, fy),
            };
            let mut coastal = civ_is_coastal(fx, fy, coast_r, true, field, Some(wb), gw, gh, sea, world);
            // Ruling FI items 1 and 3 (`shore`): a port candidate whose own box
            // holds no sea moves to the nearest cell whose box does; a town the
            // radius test did not badge is never moved. `false` leaves (fx, fy).
            let (fx, fy) = if shore && coastal {
                let home = comp[fy * gw + fx];
                let has_sea = |x: usize, y: usize| urban_adapter::um_box_has_sea(field, wb, gw, gh, sea, map_width_km, x as f64, y as f64);
                let ok = |x: usize, y: usize| {
                    let i = y * gw + x;
                    (field[i] as f64) >= sea
                        && wb[i] == 0
                        && !civ_lake_flooded(x, y, field, wb, lake_fill, gw, gh)
                        && comp[i] == home
                        && placed.iter().all(|&(px, py): &(usize, usize)| px.abs_diff(x).max(py.abs_diff(y)) > 1)
                };
                match civ_settle_on_shore(fx, fy, shore_reach, river.map(|r| r.on), suit, gw, gh, has_sea, ok) {
                    Some((nx, ny)) => {
                        // The badge describes where the pin now is.
                        coastal = civ_is_coastal(nx, ny, coast_r, true, field, Some(wb), gw, gh, sea, world);
                        (nx, ny)
                    }
                    None => (fx, fy),
                }
            } else {
                (fx, fy)
            };
            placed.push((fx, fy));
            SettlementPlacement {
                x: fx,
                y: fy,
                suit: c.suit,
                faction: faction_of[rank],
                capital: is_capital,
                kind,
                coastal,
            }
        })
        .collect()
}

/// The seed-finding pair the reference substitutes when `wantCounts` is given
/// (v2.11 25878-25879): `thresh 0.35` and `suppR = max(3,
/// round((GW/22)*sqrt(33/max(8,total))))`, as `(thresh, supp_r)` for
/// [`find_settlement_seeds`]. `f64::round` is JS `Math.round` for a positive
/// argument (ties go up in both).
pub fn civ_want_counts_seed_params(gw: usize, total: usize) -> (f64, f64) {
    (0.35, ((gw as f64 / 22.0) * (33.0 / (total as f64).max(8.0)).sqrt()).round().max(3.0))
}

/// One step of the reference's `wantCounts` tier classifier (v2.11 lines
/// 25928-25931), consuming from `quota` (`[capital, city, town, village,
/// hamlet]`): a capital seat takes the capital quota first; otherwise the
/// first tier, capital -> hamlet, with quota left; with every quota spent, a
/// hamlet. Called once per candidate in rank order by
/// [`place_settlements_with_counts`]; golden-verified against the reference's
/// own text in `tests/civ_it/golden_parity_want_counts.rs`.
pub fn civ_quota_tier(quota: &mut [usize; 5], is_capital: bool) -> SettlementKind {
    const TIERS: [SettlementKind; 5] = [
        SettlementKind::Capital,
        SettlementKind::City,
        SettlementKind::Town,
        SettlementKind::Village,
        SettlementKind::Hamlet,
    ];
    let t = if quota[0] > 0 && is_capital { Some(0) } else { quota.iter().position(|&n| n > 0) };
    match t {
        Some(t) => {
            quota[t] -= 1;
            TIERS[t]
        }
        None => SettlementKind::Hamlet,
    }
}

/// The original (pre-water-edge-snap) `place_settlements` -- land-component
/// labelling, snap seeds onto land then coast, faction assignment by
/// landmass, settlement tier classification, ocean-port detection, and
/// nothing past that.
///
/// **This function has no caller, by design.** It is kept byte-for-byte as
/// the pre-snap reference: the isolated half of the water-edge-snap fix, so
/// the snap's effect can be read as a diff between two live functions rather
/// than reconstructed from history. `UNWIRED_FUNCTIONS.md` registers it under
/// "Superseded twins" and `PARITY_AUDIT.md` classifies it as not a gap; both
/// are the standing decision, and neither is an invitation to call it.
///
/// The justification here until 2026-09-01 -- that it kept "every existing
/// caller (in particular `cartalith-godot`'s bridge, which could not be
/// touched this pass)" compiling -- outlived the mid-edit it described. The
/// bridge and both golden-parity settlement tests all call
/// [`place_settlements_with_water_edge_snap`], which is
/// the production entry point and additionally closes the real
/// placement-fidelity gap that function documents.
#[allow(clippy::too_many_arguments)]
pub fn place_settlements(
    seeds: &[SettlementSeed],
    suit: &[f32],
    field: &[f32],
    wb: &[u8],
    lake_fill: &[f32],
    gw: usize,
    gh: usize,
    sea: f64,
    world: bool,
    faction_count: i32,
) -> Vec<SettlementPlacement> {
    let max_places = (((gw * gh) as f64 / 65536.0 * 20.0) as i64).clamp(8, 40) as usize;

    let comp = label_land_components(field, gw, gh, sea, world);

    let coast_snap_r: isize = ((gw as f64 / 160.0) as isize).max(4);
    let mut used_shore: HashSet<usize> = HashSet::new();

    let mut candidates: Vec<SettlementCandidate> = Vec::new();
    for s in seeds.iter().take(max_places) {
        let Some((sx, sy)) = civ_snap_land(s.x, s.y, 6, field, wb, lake_fill, gw, gh, sea) else {
            continue;
        };
        let (fx, fy) = civ_snap_coast(
            sx,
            sy,
            coast_snap_r,
            suit,
            &mut used_shore,
            field,
            wb,
            gw,
            gh,
            sea,
            world,
        )
        .unwrap_or((sx, sy));
        let cont_id = comp[fy * gw + fx];
        if cont_id < 0 {
            continue;
        }
        candidates.push(SettlementCandidate {
            x: fx,
            y: fy,
            suit: s.score as f64,
            cont_id,
        });
    }
    if candidates.is_empty() {
        return Vec::new();
    }

    let (faction_of, capital_of) = assign_landmass_factions(&candidates, faction_count);

    let coast_r: isize = ((gw as f64 / 60.0) as isize).max(6);

    candidates
        .iter()
        .enumerate()
        .map(|(rank, c)| {
            let is_capital = capital_of[rank];
            let is_city = !is_capital && rank < 4;
            let is_town = !is_capital && !is_city && rank < 12;
            let is_village = !is_capital && !is_city && !is_town && rank < 24;
            let kind = if is_capital {
                SettlementKind::Capital
            } else if is_city {
                SettlementKind::City
            } else if is_town {
                SettlementKind::Town
            } else if is_village {
                SettlementKind::Village
            } else {
                SettlementKind::Hamlet
            };
            let coastal = civ_is_coastal(c.x, c.y, coast_r, true, field, Some(wb), gw, gh, sea, world);
            SettlementPlacement {
                x: c.x,
                y: c.y,
                suit: c.suit,
                faction: faction_of[rank],
                capital: is_capital,
                kind,
                coastal,
            }
        })
        .collect()
}

// ===================== Milestone 9: settlement population + naming =====================
// PHASE2_SCOPE.md milestone 9. `_civBasePopForKind` (reference line
// ~23433) and `_civSettleName` (reference line ~20717), ported together
// because production computes them in the SAME closure over the SAME
// shared RNG stream (`_civIterativeAutoWorld`'s `places.map(...)`,
// reference lines ~25409-25444) -- name generation and the population
// variance multiplier are not independent, they interleave on one stream
// per settlement, in rank order (best suitability first, matching
// `place_settlements`'s own output order).

/// A settlement's culture (naming flavour) -- `CIV_CULTURES` (reference
/// lines 14607-14634). Seven pools: `common` (the original pre-v1.07
/// `_SYL`/`_SFX` pool, reference lines 14588-14594) plus six per-faction
/// cultures. Ported verbatim as inert lookup data, not redesigned.
pub struct Culture {
    pub key: &'static str,
    pub syl: &'static [&'static str],
    pub sfx: &'static [&'static str],
}

pub const CIV_CULTURES: [Culture; 7] = [
    Culture {
        key: "common",
        syl: &[
            "ar", "bel", "cor", "dun", "el", "far", "gol", "hal", "ith", "kor", "lan", "mor",
            "nor", "os", "par", "quel", "ral", "sen", "tor", "ul", "val", "wyn", "yr", "zan",
            "aer", "bri", "cas", "dor", "eth", "fen", "gal", "hur", "ire", "kar", "las", "mel",
            "nar", "osh", "pre", "ris", "syl", "tur", "vol", "war", "xan", "yel", "zel",
        ],
        sfx: &[
            "", "", "", "heim", "ford", "burg", "ton", "vale", "moor", "fell", "wick", "stead",
            "holt", "crest", "mere", "haven",
        ],
    },
    Culture {
        key: "imperial",
        syl: &[
            "aur", "cas", "dom", "flav", "gal", "imp", "jun", "luc", "marc", "nov", "oct", "pris",
            "quin", "reg", "sev", "tib", "ulp", "val", "arc", "cor",
        ],
        sfx: &[
            "ium", "ora", "ara", "um", "opolis", "ica", "iana", "forum", "portus", "castra",
        ],
    },
    Culture {
        key: "highland",
        syl: &[
            "brak", "dun", "gorm", "krag", "thorn", "bruk", "garn", "hask", "krun", "morg", "stok",
            "vrag", "and", "bald", "crun", "dagr", "forn", "grim", "hurn", "kar",
        ],
        sfx: &[
            "dun", "crag", "hold", "fell", "stone", "peak", "ridge", "cairn", "tor", "ward",
        ],
    },
    Culture {
        key: "desert",
        syl: &[
            "ash", "bahr", "dahn", "far", "ghal", "har", "irs", "kad", "mir", "nash", "qir", "rah",
            "sah", "taz", "ush", "wah", "zaf", "abed", "yus", "omar",
        ],
        sfx: &[
            "abad", "sar", "ir", "oasis", "dune", "well", "rest", "march", "gate", "span",
        ],
    },
    Culture {
        key: "riverlands",
        syl: &[
            "aven", "bryn", "del", "esh", "flor", "ila", "lor", "mira", "ness", "ova", "rev",
            "sila", "tam", "ula", "ves", "wela", "isla", "oren", "anwe", "ely",
        ],
        sfx: &[
            "ford", "mere", "brook", "wick", "vale", "mill", "reach", "wash", "bend", "shallows",
        ],
    },
    Culture {
        key: "sylvan",
        syl: &[
            "a'el", "el'a", "fae", "ily", "leth", "mira", "nym", "ora", "sil", "thal", "vel",
            "wyn", "ael", "ith", "lor", "sae", "tael", "yl", "enne", "iel",
        ],
        sfx: &[
            "leaf", "thorn", "wood", "glen", "bough", "dell", "shade", "bloom", "hollow", "rest",
        ],
    },
    Culture {
        key: "maritime",
        syl: &[
            "bjor", "fjor", "hald", "kell", "lund", "nord", "skal", "torv", "vik", "yorn", "bren",
            "fjal", "holv", "karsk", "morn", "sker", "torg", "ulve", "vann", "yist",
        ],
        sfx: &[
            "holm", "ness", "bay", "port", "haven", "skerry", "sound", "strand", "wick", "fjord",
        ],
    },
];

/// `_civDefaultCulture(fid)` (reference line 14642): `CIV_CULTURES[fid %
/// CIV_CULTURES.length]`. Faction `0` ("Unclaimed") lands on index 0
/// ("common") purely because that's `CIV_CULTURES`' own declared order --
/// no special-casing needed.
///
/// This is a faction's culture **until someone edits it**, not its culture.
/// The reference seeds `civFactionCulture` with it at module load
/// (`.map(_civDefaultCulture)`) and then lets the user reassign it; this
/// port does the same through `cartalith-godot`'s faction roster
/// (`FactionEntry::culture`, seeded from this function and written by the
/// roster and Culture profiles windows). So naming reads the roster through
/// [`civ_faction_culture`], and this function answers directly only for a
/// caller that holds no roster at all.
pub fn civ_default_culture(faction: i32) -> &'static Culture {
    let idx = (faction as usize) % CIV_CULTURES.len();
    &CIV_CULTURES[idx]
}

/// `_civCultureByKey(key)` (reference v2.10 line 14635): the culture with
/// this key, or `CIV_CULTURES[0]` ("common") for an unknown one -- the
/// reference's own fallback, kept rather than turned into an error because
/// the roster only ever stores keys `set_field` has already validated.
pub fn civ_culture_by_key(key: &str) -> &'static Culture {
    CIV_CULTURES.iter().find(|c| c.key == key).unwrap_or(&CIV_CULTURES[0])
}

/// `civFactionCulture[faction]`, resolved the way `_civSettleName` reads it
/// (reference v2.10 line 20718:
/// `_civCultureByKey((faction!=null&&civFactionCulture[faction])||'common')`).
///
/// `cultures` is the roster's culture column indexed by faction id
/// (`cartalith-godot`'s `FactionRoster::cultures`). A faction with no entry
/// -- every faction, for a caller that passes `&[]` because it holds no
/// roster -- falls back to [`civ_default_culture`], which is exactly what the
/// roster seeds that row with. So an unedited roster and no roster name
/// identically, and only an edited culture moves a name. (The reference's
/// missing-entry fallback is `'common'` instead; that branch is unreachable
/// with a roster, which is grown to cover every faction a settlement can
/// carry.)
pub fn civ_faction_culture(cultures: &[&str], faction: i32) -> &'static Culture {
    match usize::try_from(faction).ok().and_then(|f| cultures.get(f)) {
        Some(key) => civ_culture_by_key(key),
        None => civ_default_culture(faction),
    }
}

/// `_civCultureTerrainFit` (reference line 23748, v1.55): the one real
/// culture-beyond-naming computation in the reference -- `PHASE2_SCOPE.md`'s
/// culture investigation confirmed this is the only such function; Culture
/// alongside Government/Religion/Ag-technology are otherwise plain
/// user-editable categorical labels with zero derived computation (reference
/// line ~26309's own comment: those four "editing a faction's..." pills have
/// no simulation behind them). Does a faction's territory terrain-mix match
/// what its culture is thematically associated with (highland->hills,
/// desert->arid, riverlands->river, sylvan->forest, maritime->coast)?
/// `common`/`imperial` are identity-flavored, not terrain-themed, and
/// deliberately get no verdict (`None`) rather than a fabricated one --
/// same "never fabricate a verdict without a real basis" discipline the
/// reference's own v1.35 `basis` field already established for trade.
///
/// **Wired now.** It was ported ahead of its caller; the live caller is
/// `civ_culture_terrain_fit`, which `cartalith-godot`'s `lib.rs` calls from
/// non-test code and which `belief::culture_domain`/`belief::compat` and
/// `roster::civ_default_religion` read through. Its inputs
/// (`terrain_mix`/`world_mean_terrain`) are `_civFactionAggregates`'s v1.55
/// "Territory Fit" output.
pub const CIV_CULTURE_TERRAIN_KEY: [(&str, &str); 5] = [
    ("highland", "hills"),
    ("desert", "arid"),
    ("riverlands", "river"),
    ("sylvan", "forest"),
    ("maritime", "coast"),
];

/// One culture's terrain verdict: the terrain-mix `key` it is themed on, the
/// faction's `value` for it, the world mean, their `ratio`, and the `verdict`
/// (`"match"`, `"mismatch"` or `"typical"`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CultureTerrainFit {
    pub key: &'static str,
    pub value: f64,
    pub world_mean: f64,
    pub ratio: f64,
    pub verdict: &'static str,
}

/// `_civCultureTerrainFit` (reference lines 23747-23753): how well a faction's
/// territory suits its culture, judged against the **world mean** of the same
/// terrain, not an absolute cut. `None` for a culture with no themed terrain key
/// (`common`, `imperial`, or any unknown key), never a fabricated verdict.
/// `ratio = value / world_mean`; where the world mean is not above `1e-6` the
/// ratio is 2 if the faction has any of that terrain and 1 if it has none.
/// Verdict is `"match"` at `ratio >= 1.15`, `"mismatch"` at `ratio <= 0.85`, else
/// `"typical"`; those cutoffs are the reference's own. A key missing from either
/// map reads as 0.
pub fn civ_culture_terrain_fit(
    culture_key: &str,
    terrain_mix: &std::collections::HashMap<&str, f64>,
    world_mean_terrain: &std::collections::HashMap<&str, f64>,
) -> Option<CultureTerrainFit> {
    let tk = CIV_CULTURE_TERRAIN_KEY
        .iter()
        .find(|&&(c, _)| c == culture_key)?
        .1;
    let value = *terrain_mix.get(tk).unwrap_or(&0.0);
    let world_mean = *world_mean_terrain.get(tk).unwrap_or(&0.0);
    let ratio = if world_mean > 1e-6 {
        value / world_mean
    } else if value > 0.0 {
        2.0
    } else {
        1.0
    };
    let verdict = if ratio >= 1.15 {
        "match"
    } else if ratio <= 0.85 {
        "mismatch"
    } else {
        "typical"
    };
    Some(CultureTerrainFit {
        key: tk,
        value,
        world_mean,
        ratio,
        verdict,
    })
}

/// `_civIterativeAutoWorld`'s settlement-naming RNG seed input
/// (reference line 25339: `_civRng((state.seed||12345)*31337+999)`).
/// **`state.seed` is never assigned anywhere in the reference file** --
/// verified by grepping every `.seed=` assignment in the whole source;
/// the only matches are unrelated (`_sculptCtx.seed`, `opts.seed` for
/// erosion droplets, an export-metadata field that itself reads
/// `state.tect.seed`, not `state.seed`). So `state.seed||12345` always
/// evaluates to the literal `12345`, and this civ-naming RNG stream is
/// seeded IDENTICALLY for every world regardless of its actual terrain
/// seed -- a genuine, verified quirk of the reference (most likely dead
/// code surviving from before the real generation seed moved to
/// `state.tect.seed`), ported exactly as it actually behaves, not as it
/// "should".
pub const CIV_NAME_RNG_SEED_INPUT: u32 = 12345;

/// `_civRng`'s generator body (reference lines 20707-20714) is
/// `mulberry32` in disguise, proved by hand rather than assumed: XOR/OR
/// are both commutative, and JS's `ToInt32` coercion (applied implicitly
/// by every `^`/`>>>`/`|` operator) is idempotent under modular
/// reduction -- so `_civRng`'s state `s` (accumulated via plain `+=`,
/// never explicitly `|0`-wrapped between calls) is numerically identical
/// at every step to `mulberry32`'s explicitly wrapped state `a`, for any
/// call count far short of `f64`'s 2^53 exact-integer limit (this port
/// never approaches that). The only real difference is `_civRng`'s own
/// seed-derivation wrapper: `(seed>>>0)||1` (substitute `1` if the
/// derived seed is exactly `0`). Reuses `cartalith_rng::Mulberry32`
/// directly rather than a second hand-rolled generator.
pub fn civ_name_rng() -> cartalith_rng::Mulberry32 {
    let raw = CIV_NAME_RNG_SEED_INPUT
        .wrapping_mul(31337)
        .wrapping_add(999);
    let seed = if raw == 0 { 1 } else { raw };
    cartalith_rng::Mulberry32::new(seed)
}

/// `_civSettleName` (reference line 20717): 2-4 syllables (RNG-chosen
/// count and, per syllable, RNG-chosen index into the culture's syllable
/// pool) plus one RNG-chosen suffix, first letter capitalised.
///
/// Takes the culture, not the faction: the reference resolves the faction's
/// *editable* culture first, so every caller says which culture it means --
/// [`civ_faction_culture`] over the roster for a settlement, or
/// [`civ_default_culture`] where no roster exists. Consumes
/// `1 + n + 1` RNG calls in that exact order -- callers sharing this RNG
/// stream (population generation, same call site) depend on that count.
/// `rng.next_f64()` is always strictly `< 1.0` (verified:
/// `cartalith_rng::Mulberry32::next_f64` divides a `u32` by exactly
/// `2^32`, so the maximum possible value is `(2^32-1)/2^32 < 1`), so
/// every index computed below is provably in-bounds without a defensive
/// clamp -- adding one would silently mask a real bug instead of
/// matching the reference's own unclamped indexing.
pub fn civ_settle_name(rng: &mut cartalith_rng::Mulberry32, cul: &Culture) -> String {
    let n = 2 + (rng.next_f64() * 3.0) as usize;
    let mut s = String::new();
    for _ in 0..n {
        let idx = (rng.next_f64() * cul.syl.len() as f64) as usize;
        s.push_str(cul.syl[idx]);
    }
    let suf_idx = (rng.next_f64() * cul.sfx.len() as f64) as usize;
    let suf = cul.sfx[suf_idx];
    let mut chars = s.chars();
    let mut out = String::with_capacity(s.len() + suf.len());
    if let Some(first) = chars.next() {
        out.extend(first.to_uppercase());
    }
    out.push_str(chars.as_str());
    out.push_str(suf);
    out
}

/// `_civBasePopForKind` (reference line 23433) / `_CIV_BASE_POP_BY_KIND`
/// (line 23432) -- all six entries. The reference's own `!=null?...:120`
/// fallback (which in practice only ever protects against an unrecognised
/// `kind` string, impossible here since `SettlementKind` is a closed enum)
/// has no equivalent needed.
///
/// The `Metropolis` entry (45000) is genuinely unreachable through
/// `name_and_populate_settlements`, exactly as the reference's own line
/// 23428 comment says: metropolis is a promotion that runs *later* in the
/// pipeline than any base-population call site. It is ported anyway so the
/// table is the reference's table, not a subset of it.
pub fn civ_base_pop_for_kind(kind: SettlementKind) -> f64 {
    match kind {
        SettlementKind::Metropolis => 45000.0,
        SettlementKind::Capital => 15000.0,
        SettlementKind::City => 6000.0,
        SettlementKind::Town => 1500.0,
        SettlementKind::Village => 400.0,
        SettlementKind::Hamlet => 120.0,
    }
}

/// A settlement with its RNG-generated name and population, continuing
/// `place_settlements`'s output (milestone 8) with the rest of
/// `_civIterativeAutoWorld`'s own `places.map(...)` closure (reference
/// lines ~25409-25444).
#[derive(Debug, Clone, PartialEq)]
pub struct NamedSettlement {
    /// Stable id, playing the reference's `tid`'s role
    /// (`timeline::civ_assign_tid`/`_civAssignTid`, reference line 20564) --
    /// lets milestone 4's diff logic tell "same settlement, renamed/moved"
    /// from "different settlement" across timeline snapshots. `0` is the
    /// "unassigned" sentinel (matching JS's `tid==null`); every function in
    /// this crate that constructs a fresh `NamedSettlement` leaves it `0`
    /// -- `cartalith-civ` is stateless and holds no id counter
    /// (`ARCHITECTURE.md`), so real assignment happens at the
    /// `cartalith-godot` boundary (`timeline::civ_assign_tid`, called from
    /// `compute_civilisation`/`civ_tools_bridge::drop_settlement`). See
    /// `timeline`'s own module doc for the full design decision.
    pub tid: u64,
    pub placement: SettlementPlacement,
    pub name: String,
    pub pop: u32,
}

/// Names and populates settlements produced by `place_settlements`, in
/// the same rank order, sharing ONE RNG stream (`civ_name_rng()`) --
/// name-then-population-variance per settlement, not two separate passes
/// each with their own stream (reference line 25444:
/// `pop:Math.round(basePop*(0.7+c.suit*0.8)*(0.8+rng()*0.4))`, drawing
/// its one `rng()` call immediately after that settlement's name is
/// generated, inside the same `.map()` iteration).
pub fn name_and_populate_settlements(placements: &[SettlementPlacement]) -> Vec<NamedSettlement> {
    let mut rng = civ_name_rng();
    name_and_populate_settlements_with_rng(placements, &mut rng, &[])
}

/// Same as `name_and_populate_settlements`, but threads an external RNG
/// instead of starting a fresh `civ_name_rng()` -- needed by milestone 15
/// (`civ_seed_villages`), which must continue the SAME stream naming left
/// off at (reference: one `rng` closure shared across the whole
/// `_civIterativeAutoWorld` flow -- placement/naming, then village
/// seeding, draw from one continuous sequence, not two independent ones).
///
/// `cultures` is the roster's culture column ([`civ_faction_culture`]);
/// `&[]` names every faction in its default culture, which is what the
/// plain [`name_and_populate_settlements`] does.
pub fn name_and_populate_settlements_with_rng(
    placements: &[SettlementPlacement],
    rng: &mut cartalith_rng::Mulberry32,
    cultures: &[&str],
) -> Vec<NamedSettlement> {
    placements
        .iter()
        .map(|p| {
            let name = name_style::settle_name_for_key(rng, cultures, p.faction);
            let base_pop = civ_base_pop_for_kind(p.kind);
            let pop =
                (base_pop * (0.7 + p.suit * 0.8) * (0.8 + rng.next_f64() * 0.4)).round() as u32;
            NamedSettlement {
                tid: 0,
                placement: *p,
                name,
                pop,
            }
        })
        .collect()
}

// ===================== v0.75: imperial-seat (metropolis) promotion =====================
//
// `_civSelectMetropolises` (reference lines 24961-24988). Lawrence et al.
// 2016's thesis, as the reference's own header states it: post-2000 BC
// settlement growth is driven by administrative/taxation capacity, not
// local farmland -- which betweenness centrality (trade-through) and
// polity size proxy for. So a metropolis is a *capital* that is both a
// dominant trade hub (normalised betweenness >= `btw_thr`) AND the seat of
// a large polity (its faction holds >= `min_faction_size` settlements).
// Rare by construction: ranked by centrality, <= `per_faction` per faction,
// <= `global_cap` total.

/// [`civ_select_metropolises`]'s `opts`. Every field is the reference's own
/// `opts.X != null ? opts.X : DEFAULT` default (lines 24963-24966), kept
/// overridable for the same reason the reference keeps them so ("opts
/// overridable for testing").
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MetropolisOpts {
    /// `opts.btwThr` (default 0.85): minimum normalised betweenness.
    pub btw_thr: f64,
    /// `opts.minFactionSize` (default 6): settlements the candidate's own
    /// faction must hold.
    pub min_faction_size: usize,
    /// `opts.perFaction` (default 1).
    pub per_faction: usize,
    /// `opts.globalCap` (default 3).
    pub global_cap: usize,
}

impl Default for MetropolisOpts {
    /// The reference's own defaults (lines 24963-24966): betweenness threshold 0.85,
    /// minimum faction size 6, one metropolis per faction, three overall.
    fn default() -> Self {
        Self {
            btw_thr: 0.85,
            min_faction_size: 6,
            per_faction: 1,
            global_cap: 3,
        }
    }
}

/// `_civSelectMetropolises` (reference line 24961): which capitals to
/// promote to [`SettlementKind::Metropolis`]. Pure -- returns the **indices
/// into `places`** to promote (the reference returns a `Set` of the place
/// objects themselves; indices are the same information under Rust's
/// ownership rules, and the caller mutates through them exactly as the
/// reference's own caller does at line 25712).
///
/// `betweenness` is parallel to `places` -- one raw betweenness per place,
/// and `max_btw` its maximum. Only the *ratio* `betweenness[i] / max_btw`
/// is read, so the reference's `_civNetworkMetrics` normalisation
/// (dividing every entry by `(n-1)(n-2)`, line 21990) cancels out: passing
/// un-normalised Brandes output and its own max gives bit-identical
/// answers to passing the normalised pair. `max_btw <= 0` returns nothing,
/// the reference's own `maxBtwF<=0` guard.
///
/// The sort is the reference's exact three-key comparator: normalised
/// betweenness descending, then `x` ascending, then `y` ascending -- a
/// deterministic tie-break, which is why this is a stable-sortable total
/// order and not a `partial_cmp().unwrap()` hazard.
pub fn civ_select_metropolises(
    places: &[SettlementPlacement],
    betweenness: &[f64],
    max_btw: f64,
    opts: MetropolisOpts,
) -> Vec<usize> {
    if places.is_empty() || max_btw <= 0.0 {
        return Vec::new();
    }
    // `facCount` (reference line 24969): every place counts toward its
    // faction's size, not just the eligible capitals.
    let mut fac_count: BTreeMap<i32, usize> = BTreeMap::new();
    for p in places {
        *fac_count.entry(p.faction).or_insert(0) += 1;
    }

    let mut elig: Vec<(usize, i32, f64)> = places
        .iter()
        .enumerate()
        .filter(|(_, p)| p.kind == SettlementKind::Capital)
        .filter(|(_, p)| fac_count.get(&p.faction).copied().unwrap_or(0) >= opts.min_faction_size)
        .filter_map(|(i, p)| {
            let norm_b = betweenness.get(i).copied().unwrap_or(0.0) / max_btw;
            (norm_b >= opts.btw_thr).then_some((i, p.faction, norm_b))
        })
        .collect();
    // `elig.sort((a,b)=> b.normB-a.normB || (a.place.x-b.place.x) || (a.place.y-b.place.y))`
    elig.sort_by(|a, b| {
        b.2.total_cmp(&a.2)
            .then_with(|| places[a.0].x.cmp(&places[b.0].x))
            .then_with(|| places[a.0].y.cmp(&places[b.0].y))
    });

    let mut chosen: Vec<usize> = Vec::new();
    let mut fac_used: BTreeMap<i32, usize> = BTreeMap::new();
    for (i, faction, _) in elig {
        if chosen.len() >= opts.global_cap {
            break;
        }
        let used = fac_used.entry(faction).or_insert(0);
        if *used >= opts.per_faction {
            continue;
        }
        chosen.push(i);
        *used += 1;
    }
    chosen
}

// ===================== Milestone 11: road network algorithm =====================
//
// `PHASE2_SCOPE.md` milestone 11: `buildTravelCost`/`roadDijkstra`/
// `buildRoadNetwork` (reference lines 3257/3275/3316). Placed in this
// crate rather than a new one -- the reference's own block-1 placement
// (well before the civ block, line ~12000+) is a real signal, weighed and
// rejected: `ARCHITECTURE.md` says "later subsystems (civ, urban
// morphology, assets) arrive as new crates depending on
// `cartalith-engine`'s public types" and names `cartalith-civ` for this
// exact phase (`ROADMAP.md`). Road connectivity between settlements is
// conceptually a civ-layer concern regardless of which reference script
// block happened to define the pure function first; this crate already
// depends on `cartalith-engine::WorldState` read-only with zero `gdext`,
// the same shape a new crate would have to duplicate for no real benefit
// (`ponytail`: no second crate until something actually needs the split).
//
// Caller-agnostic on purpose: this ports the algorithm only, not
// `buildRoadsOp()` (reads `state.places`, user-clicked map markers, a
// distinct manual-placement tool) and not any civ-auto-populate wiring.

/// `roadDijkstra`'s own local min-heap (reference lines 3286-3288) is a
/// DIFFERENT precision regime from this crate's existing `MinHeap`
/// (used by `build_water_bodies`): the reference's v1.89 comment confirms
/// a Float32Array-backed heap was tried here and measured WORSE (reverted)
/// -- `roadDijkstra` deliberately keeps a PLAIN (untyped, therefore
/// double/`f64`) JS array heap. `build_water_bodies`'s heap stores true
/// `f32` priorities (its `filled` array is genuinely `Float32Array`-backed
/// in the reference); this heap stores `f64` priorities computed fresh
/// each push (`nd`, `cartalith-rust-conventions`: f32 fields read-promote
/// to f64 for arithmetic, matching JS). Reusing the crate's f32 `MinHeap`
/// here would silently diverge from the reference -- this is the exact
/// "Float64 push priorities vs Float32 dist array" mismatch the
/// reference's own v0.70 comment documents as load-bearing, not
/// incidental.
struct DijkstraHeap {
    p: Vec<f64>,
    v: Vec<usize>,
}

impl DijkstraHeap {
    /// An empty heap reserving `cap` entries in each parallel vector (a capacity
    /// hint only; it still grows).
    fn with_capacity(cap: usize) -> Self {
        DijkstraHeap {
            p: Vec::with_capacity(cap),
            v: Vec::with_capacity(cap),
        }
    }

    /// Number of queued entries.
    fn size(&self) -> usize {
        self.p.len()
    }

    /// Sift-up break condition `p[parent] <= p[child]` -- reference:
    /// `if(hp[par]<=hp[i])break;`.
    fn push(&mut self, pr: f64, va: usize) {
        self.p.push(pr);
        self.v.push(va);
        let mut i = self.p.len() - 1;
        while i > 0 {
            let pa = (i - 1) / 2;
            if self.p[pa] <= self.p[i] {
                break;
            }
            self.p.swap(pa, i);
            self.v.swap(pa, i);
            i = pa;
        }
    }

    /// Sift-down child selection strict `<` -- reference:
    /// `if(l<m&&hp[l]<hp[s])s=l; if(r<m&&hp[r]<hp[s])s=r;`.
    fn pop(&mut self) -> usize {
        let rv = self.v[0];
        let last = self.p.len() - 1;
        if last > 0 {
            self.p[0] = self.p[last];
            self.v[0] = self.v[last];
        }
        self.p.pop();
        self.v.pop();
        let m = self.p.len();
        let mut i = 0usize;
        loop {
            let l = 2 * i + 1;
            let r = 2 * i + 2;
            let mut s = i;
            if l < m && self.p[l] < self.p[s] {
                s = l;
            }
            if r < m && self.p[r] < self.p[s] {
                s = r;
            }
            if s == i {
                break;
            }
            self.p.swap(s, i);
            self.v.swap(s, i);
            i = s;
        }
        rv
    }
}

/// `buildTravelCost` (reference line 3257): slope^2 travel cost, water
/// cells impassable (`Infinity`). `slopeK=50`/`waterCost=Infinity` are the
/// reference's own `opts` defaults -- no caller in this port's current
/// scope needs a non-default value, so they're hardcoded rather than an
/// options surface nobody constructs differently yet (`ponytail`).
///
/// `wrap` (RX-08): the first and last columns of a whole-world map are neighbours, so the slope there is a central
/// difference like everywhere else. The reference takes half of one cell's step instead (its own height for the missing
/// neighbour), so a golden test passes `false` and the app its `world`. The road network's own grid
/// ([`civ_enhanced_travel_cost`]) takes its slope separately and still stops at the edge.
pub fn build_travel_cost(field: &[f32], gw: usize, gh: usize, sea: f64, wrap: bool) -> Vec<f32> {
    /// Slope-squared cost weight, the reference's default `slopeK=50` for
    /// `buildTravelCost` (line 3257). Hardcoded because no caller here passes another.
    const SLOPE_K: f64 = 50.0;
    let n = gw * gh;
    let mut cost = vec![0.0f32; n];
    cost.par_iter_mut().enumerate().for_each(|(i, c)| {
        let (x, y) = (i % gw, i / gw);
        if (field[i] as f64) < sea {
            *c = f32::INFINITY;
            return;
        }
        let xl = if x > 0 {
            field[i - 1] as f64
        } else if wrap {
            field[i + gw - 1] as f64
        } else {
            field[i] as f64
        };
        let xr = if x < gw - 1 {
            field[i + 1] as f64
        } else if wrap {
            field[i + 1 - gw] as f64
        } else {
            field[i] as f64
        };
        let yt = if y > 0 {
            field[i - gw] as f64
        } else {
            field[i] as f64
        };
        let yb = if y < gh - 1 {
            field[i + gw] as f64
        } else {
            field[i] as f64
        };
        let slope = js_hypot((xr - xl) * 0.5, (yb - yt) * 0.5);
        *c = (1.0 + SLOPE_K * slope * slope) as f32;
    });
    cost
}

/// `roadDijkstra` (reference line 3275): single-source Dijkstra over an
/// 8-neighbour cost grid, diagonal steps x sqrt(2), optional x-wrap.
/// Returns `(dist, prev)` -- `dist[i]=Infinity` unreachable, `prev[i]=-1`
/// no predecessor.
///
/// The scalar single-source form. The reference's v1.71 multi-source form
/// (`sx` as an array of cell indices) is [`road_dijkstra_multi`], which this
/// function calls with a one-element source list -- see that function for
/// why a single source takes exactly the path this one always took.
///
/// The `edgeCost` (v1.98 optional directional-cost callback) parameter was
/// omitted through milestone 13 -- no call site in this port's scope passed
/// one, and the reference's own comment confirmed every such call site was
/// bit-identical to the unconditional `(dx&&dy?SQ2:1)*0.5*(cost[i]+cost[j])`
/// path ported here. [`civ_sea_routes`]' current/wind-costed lanes
/// (`DECISIONS.md` §7i, the `_civSeaTimeEdgeCost` port) is now that first
/// real caller; every pre-existing call site still passes `None` and is
/// untouched -- this parameter is purely additive. It is `+ Sync` only so
/// that [`civ_sea_routes`] may fan its per-port sources out across Rayon;
/// the traversal below is still strictly sequential (see `want_prev`).
///
/// `want_prev` (`MEMORY_OPTIMIZATION_SCOPE.md` R7, the same shape
/// `territory_sweep`'s own `want_rival` already uses): `prev` is written
/// and never read inside this function, so a caller that binds `_prev` and
/// throws it away -- `territory_sweep`, once per capital -- can ask for an
/// empty `Vec` instead of a `4 * gw * gh` allocation. Passing `false`
/// cannot change `dist`: the `prev[j] = i` write has no effect on the
/// relaxation test, the heap, or any float in this function.
///
/// **The traversal itself stays sequential and must.** Its heap pops in a
/// float-comparison order the goldens depend on; only *independent sources*
/// (whole separate calls) may be parallelised, which is what the four
/// `par_iter()` call sites below do. The fifth caller, `territory_sweep`,
/// runs its capitals' traversals side by side in bounded batches
/// (2026-11-15) but merges them one at a time in settlement order: its
/// running per-cell min is *meant* to compare across capitals in that order
/// (see the comment at its own call).
#[allow(clippy::too_many_arguments)]
fn road_dijkstra(
    cost: &[f32],
    gw: usize,
    gh: usize,
    sx: usize,
    sy: usize,
    world: bool,
    edge_cost: Option<&(dyn Fn(usize, usize, isize, isize) -> f64 + Sync)>,
    want_prev: bool,
) -> (Vec<f32>, Vec<i32>) {
    road_dijkstra_multi(cost, gw, gh, &[sy * gw + sx], world, edge_cost, want_prev, None)
}

/// [`road_dijkstra`] from cell `si` that **stops when `target` is popped**, and
/// returns only `prev`. ET-D4 commit cost (2026-11-29): the way router reads
/// nothing but `prev` along the chain from `target` back to `si`, and that chain
/// is final once `target` is popped, so the rest of the whole-map traversal is
/// work no reader sees. Callers must pass `stop` only when no cost is negative
/// (`tools::civ_route_leg` checks); see [`road_dijkstra_multi`]'s `stop_at` for
/// the proof. `dist` past the stop is incomplete, which is why it is not returned.
pub(crate) fn road_dijkstra_until(cost: &[f32], gw: usize, gh: usize, si: usize, target: usize, world: bool, stop: bool) -> Vec<i32> {
    road_dijkstra_multi(cost, gw, gh, &[si], world, None, true, stop.then_some(target)).1
}

/// `roadDijkstra`'s v1.71 multi-source form (reference v2.11 line 3301,
/// `if(Array.isArray(sx)){ for(const si of sx){ if(dist[si]!==0){ dist[si]=0;
/// push(0,si); } } }`): every cell index in `sources` is seeded at distance 0
/// in the given order, so one shortest-path tree answers "nearest of several
/// sources" for every other cell at once. `_civConnectVillageAddons`
/// ([`tools::civ_connect_village_addons`]) is its caller.
///
/// **The scalar form is this function with one source, by construction.**
/// `dist` starts at `Infinity`, so the `dist[si] != 0` duplicate guard is
/// always true for the first (and only) seed: one `dist[si] = 0`, one
/// `heap.push(0, si)` -- exactly the reference's scalar `else` branch -- and
/// the relaxation loop below is shared, not copied.
/// `road_dijkstra_single_source_list_is_the_scalar_form` pins it anyway.
#[allow(clippy::too_many_arguments)]
pub(crate) fn road_dijkstra_multi(
    cost: &[f32],
    gw: usize,
    gh: usize,
    sources: &[usize],
    world: bool,
    edge_cost: Option<&(dyn Fn(usize, usize, isize, isize) -> f64 + Sync)>,
    want_prev: bool,
    stop_at: Option<usize>,
) -> (Vec<f32>, Vec<i32>) {
    // Bit-identical to the reference's own literal `1.4142135623730951`
    // (both parse to the same nearest f64) -- named per clippy's
    // approx_constant lint rather than kept as a literal.
    const SQ2: f64 = std::f64::consts::SQRT_2;
    let n = gw * gh;
    let mut dist = vec![f32::INFINITY; n];
    let mut prev = if want_prev { vec![-1i32; n] } else { Vec::new() };
    let mut heap = DijkstraHeap::with_capacity(n);
    for &si in sources {
        if dist[si] != 0.0 {
            dist[si] = 0.0;
            heap.push(0.0, si);
        }
    }
    let mut visited = vec![false; n];
    while heap.size() > 0 {
        let i = heap.pop();
        if visited[i] {
            continue;
        }
        visited[i] = true;
        // `stop_at` (ET-D4 commit cost, 2026-11-29; `None` for every other
        // caller, which then runs exactly as before): leave once that cell is
        // popped. Exact for `prev` along the chain from it back to a source,
        // provided no cost is negative. Proof: write D for a popped cell's
        // stored f32 `dist`. Every pushed key k is `D_i + step >= D_i`, and f32
        // rounding is monotone, so the D of the cells popped (not skipped) never
        // decreases; a cell's D is the f32 rounding of its smallest key, and
        // keys are popped smallest first. A later relaxation of an already
        // popped cell j would need `D_i + step < D_j` with `D_i >= D_j` and
        // `step >= 0`: impossible. So a popped cell's `prev` never changes
        // again; `prev[stop]` names a popped cell, and so on back to the
        // source, which makes the whole chain final at this pop. Nothing after
        // it can move what the full run would have returned along that chain.
        if stop_at == Some(i) {
            break;
        }
        let d = dist[i] as f64;
        if d.is_infinite() {
            break;
        }
        let x = (i % gw) as isize;
        let y = (i / gw) as isize;
        for dy in -1isize..=1 {
            for dx in -1isize..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let nx = if world {
                    cartalith_jsmath::wrap_index((x + dx) as i64, gw as i64) as isize
                } else {
                    let v = x + dx;
                    if v < 0 || v >= gw as isize {
                        continue;
                    }
                    v
                };
                let ny = y + dy;
                if ny < 0 || ny >= gh as isize {
                    continue;
                }
                let j = ny as usize * gw + nx as usize;
                let step = match edge_cost {
                    Some(f) => f(i, j, dx, dy),
                    None => {
                        (if dx != 0 && dy != 0 { SQ2 } else { 1.0 }) * 0.5 * (cost[i] as f64 + cost[j] as f64)
                    }
                };
                let nd = d + step;
                if nd < dist[j] as f64 {
                    dist[j] = nd as f32;
                    if want_prev {
                        prev[j] = i as i32;
                    }
                    heap.push(nd, j);
                }
            }
        }
    }
    (dist, prev)
}

/// A road-network edge: `a`/`b` are indices into the `places` slice given
/// to `build_road_network`, `path` is the sequence of cell indices from
/// `b` back to `a` (inclusive), reconstructed by walking `a`'s own
/// Dijkstra `prev` tree -- matching the reference's own path order
/// (`path.push(c)` starting from `b`'s cell), not reversed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoadEdge {
    pub a: usize,
    pub b: usize,
    pub path: Vec<usize>,
}

/// `buildRoadNetwork` (reference line 3316): Prim's MST over `places`
/// using cost-distance (`road_dijkstra`, run once per place as edge
/// weights). Place index `0` is always the deterministic MST root
/// (reference: `best[0]=0`, every other place starts `Infinity`) -- not
/// "nearest to some external point"; a caller wanting a specific root
/// orders `places` accordingly. Places on an unreachable landmass
/// correctly get no edge (`bu===Infinity` break); `places.len()<2`
/// short-circuits to no edges, matching the reference's own guard. Only
/// `place.x`/`place.y` are read (matching the reference, which only reads
/// `places[s].x`/`.y` throughout) -- callers pass `SettlementPlacement`
/// for ergonomic real-pipeline use, not because every other field
/// matters here.
pub fn build_road_network(
    places: &[SettlementPlacement],
    cost: &[f32],
    gw: usize,
    gh: usize,
    world: bool,
) -> Vec<RoadEdge> {
    let p_count = places.len();
    if p_count < 2 {
        return Vec::new();
    }
    let idx_of = |p: &SettlementPlacement| -> usize {
        let cx = p.x.min(gw - 1);
        let cy = p.y.min(gh - 1);
        cy * gw + cx
    };
    // The `p_count` sources are independent whole Dijkstras, so they fan out;
    // `road_dijkstra`'s own traversal stays sequential (a documented hard
    // hazard). `par_iter().collect()` over the indexed `places` writes each
    // result into its own source's slot, so the pairs arrive in exactly the
    // order the sequential `for place in places` produced -- which is what
    // keeps Prim's `best[k] < bu` tie-breaks, and so the goldens, identical.
    // Same shape as `civ_road_network`'s and `civ_sea_routes`' own fan-outs.
    let (dists, prevs): (Vec<Vec<f32>>, Vec<Vec<i32>>) = places
        .par_iter()
        .map(|place| {
            let sx = place.x.min(gw - 1);
            let sy = place.y.min(gh - 1);
            road_dijkstra(cost, gw, gh, sx, sy, world, None, true)
        })
        .collect::<Vec<_>>()
        .into_iter()
        .unzip();
    let mut in_tree = vec![false; p_count];
    let mut best = vec![f64::INFINITY; p_count];
    let mut from = vec![-1i32; p_count];
    let mut edges = Vec::new();
    best[0] = 0.0;
    for _ in 0..p_count {
        let mut u: i32 = -1;
        let mut bu = f64::INFINITY;
        for k in 0..p_count {
            if !in_tree[k] && best[k] < bu {
                bu = best[k];
                u = k as i32;
            }
        }
        if u < 0 || bu.is_infinite() {
            break;
        }
        let u = u as usize;
        in_tree[u] = true;
        if from[u] >= 0 {
            let a = from[u] as usize;
            let b = u;
            let mut path = Vec::new();
            let mut c: i64 = idx_of(&places[b]) as i64;
            let target: i64 = idx_of(&places[a]) as i64;
            let mut guard = gw * gh;
            while c >= 0 && guard > 0 {
                guard -= 1;
                path.push(c as usize);
                if c == target {
                    break;
                }
                c = prevs[a][c as usize] as i64;
            }
            edges.push(RoadEdge { a, b, path });
        }
        for k in 0..p_count {
            if !in_tree[k] {
                let d = dists[u][idx_of(&places[k])] as f64;
                if d < best[k] {
                    best[k] = d;
                    from[k] = u as i32;
                }
            }
        }
    }
    edges
}

// ===================== Milestone 12: civ auto-populate road network topology =====================
//
// `_civHierarchicalNetwork` (reference ~line 21526) is the real dependency
// `_civSeedVillages` needs (`civWays`) -- NOT `build_road_network` above,
// which is the *manual*-tool algorithm (`buildRoadsOp`, a different,
// simpler system; confirmed by reading every real call site of both).
//
// Scope decision (2026-08-16, made after reading the reference in full,
// per `PHASE2_SCOPE.md`'s own instruction to decide based on what's
// actually there): `_civHierarchicalNetwork` has real structure beyond
// what was estimated when this milestone was scoped -- THREE passes (MST,
// min-degree fill, Floyd-Warshall shortcut-detour-relief), not two, plus a
// substantial corridor-consolidation + Catmull-Rom-smoothing + road-class/
// name-emission step that turns raw MST-family edges into pretty,
// deduplicated polylines for rendering (reference lines ~21670-21739).
//
// This port stops at the raw topology: the three passes producing
// `HierarchicalNetworkResult { edges, usage_count, degree_of }`, where each
// edge's `path` is the raw (un-consolidated, un-smoothed) routing-grid
// cell-index sequence. This is what `_civSeedVillages`'s
// `_civRoadProximityQuery(ways, cell)` needs FUNCTIONALLY -- distance to
// nearest road cell -- even though the reference's own `ways` at that call
// site is the fully consolidated/smoothed/classified structure. The
// consolidation/smoothing/classification step (needs `_civSmoothPath`,
// `_civTerrainValidTest`, road-class/name assignment -- none read or
// ported here) is real, separate work, deferred to its own milestone
// rather than implemented under budget pressure and risking a rushed,
// unverified port of `_civSmoothPath`'s Catmull-Rom + wrap-aware seam
// splitting. Flagged explicitly here and in `PHASE2_SCOPE.md`/`CHANGELOG.md`
// -- this is a real, honest gap, not a silent one.
//
// *Since closed:* that tail is ported as [`civ_consolidate_and_smooth_ways`]
// (reference ~21670-21739), which consumes this function's raw edges. This
// function itself still stops at the raw topology, as described above.
//
// `_civPreferSeaRoutes` and `opts.existingWays` are out of scope per the
// milestone's own investigation: the real auto-populate call site
// (`_civIterativeAutoWorld`, reference lines 25581-25680) calls
// `_civHierarchicalNetwork(places,{})` with EMPTY opts (no existingWays)
// and never calls `_civPreferSeaRoutes` at all -- that function is only
// used by the separate `_civAutoRoutes` (manual-tool-adjacent) caller.
// Sea routes (`_civMstRoutes(ports,true)`, appended via `ways.push(...)`)
// are a real, separate, simpler MST with its own new dependencies
// (current/wind-costed sea edges, sea-lane augmentation, path smoothing)
// -- not a same-shape sibling of this function, its own future milestone.

/// `_civBiomeFriction` (reference ~line 20938): a per-biome travel-cost
/// multiplier lookup. `b` is the 1-based `BIOME_KEYS` index this port's
/// `build_biome_raster` already produces (0 = ocean/lake, handled upstream
/// by the water-body Infinity check, never reaches this function in
/// practice, but the reference's own `return 1.0` default covers it
/// harmlessly either way).
fn civ_biome_friction(b: u8) -> f64 {
    match b {
        3 | 4 | 6 | 12 => 1.6, // dense forest: boreal/conifer/tempRain/tropWet
        5 | 11 => 1.3,         // medium forest: tempForest/tropDry
        8 | 10 => 1.1,         // scrub/savanna
        1 | 2 | 9 => 1.2,      // ice/tundra/desert
        _ => 1.0,
    }
}

/// `_civNavigableRiverDiscount` (reference ~line 20951): a `[0,1]`
/// multiplier, gated at Strahler order >= 3 (barge/raft-navigable).
/// `order` is `i16` matching `fresh_river_order`'s own output type; the
/// reference compares against a JS number so a negative "no channel"
/// sentinel (if `fresh_river_order` ever produces one) is handled the same
/// as any order < 3: no discount, matching `order>=3` being false.
///
/// The gate is [`river_class::NAVIGABLE_ORDER`] (Ruling CD item 1), the same
/// constant the Journey Planner's river classification reads, so the router
/// and the planner agree on which cells are navigable. Its value is the
/// reference's `3`; this function's output is unchanged by sharing it.
fn civ_navigable_river_discount(order: i16) -> f64 {
    if order >= river_class::NAVIGABLE_ORDER {
        1.0 - 0.35 * (((order - 2) as f64) / 4.0).min(1.0)
    } else {
        1.0
    }
}

/// The swamp/floodplain multiplier out of `_civEnhancedTravelCost`'s own
/// "near-sea land with high flow accumulation = marshland" comment
/// (reference line 20988): `1.8x` when a cell is low-lying (within `0.06`
/// of sea level, in the same normalised `field` units `sea` is) **and** its
/// full-resolution flow accumulation exceeds eight times the river
/// threshold; `1.0` (no penalty) otherwise, including whenever no flow
/// field is available at all -- `flow` is `None` for every caller that has
/// not retained one (`DECISIONS.md` §7i's "named as the obvious next step"
/// note), and a missing field must read as "no data", not "no swamp".
///
/// The two literals live in [`river_class`] ([`river_class::DELTA_LOWLAND_DH`],
/// [`river_class::DELTA_FLOW_MULT`]) because the Journey Planner's River Delta
/// test reads the same rule (Ruling CD item 1); their values are unchanged.
///
/// `fi` indexes `flow` at *its own* resolution -- full-res for
/// `civ_enhanced_travel_cost`'s caller, whatever `flow` actually is for
/// [`tools::civ_land_cost_grid`]/[`tools::civ_mixed_cost_grid`] (both of
/// which resample it the same way `flow` reaches this cell already).
fn civ_swamp_penalty(flow: Option<&[f32]>, flow_thresh: f64, d_i: f64, sea: f64, fi: usize) -> f64 {
    let Some(fl) = flow else { return 1.0 };
    if d_i < sea + river_class::DELTA_LOWLAND_DH && (fl[fi] as f64) > flow_thresh * river_class::DELTA_FLOW_MULT {
        1.8
    } else {
        1.0
    }
}

/// The river ford-vs-bridge additive cost from the same function
/// (reference line 20990): zero below the river threshold (no crossing at
/// all, matching the reference's own `if(flow&&flow[fi]>flowThresh)` guard)
/// or with no flow field, `8 * mag * ford_k` above it -- `mag` a
/// log-compressed magnitude of how far above threshold the flow is (capped
/// at `1`), `ford_k` cheaper for a Strahler order 1-2 ford than an order-5+
/// bridge crossing.
fn civ_river_crossing_cost(flow: Option<&[f32]>, flow_thresh: f64, river_order: Option<&[i16]>, fi: usize) -> f64 {
    let Some(fl) = flow else { return 0.0 };
    let flow_fi = fl[fi] as f64;
    if flow_fi > flow_thresh {
        let ord = river_order.map(|ro| ro[fi]).unwrap_or(0);
        // The same expression as before, now shared with the Journey
        // Planner's current strength (Ruling CD item 1, `river_class`).
        let mag = river_class::magnitude_raw(flow_fi, flow_thresh);
        let ford_k = if ord <= 2 {
            0.35
        } else if ord <= 4 {
            0.75
        } else {
            1.0
        };
        8.0 * mag * ford_k
    } else {
        0.0
    }
}

/// The full-resolution cells routing cell `v` of a `w`-cell routing axis
/// covers along that axis of `n >= w` full-resolution cells:
/// `v * n / w .. (v + 1) * n / w` in integer arithmetic, never empty (as
/// `n >= w`), and over `v = 0 .. w` an exact partition of `0 .. n` (integer
/// division, so no float rounding can leave the last column uncovered).
fn routing_block(v: usize, w: usize, n: usize) -> std::ops::Range<usize> {
    (v * n / w).min(n - 1)..((v + 1) * n / w).clamp(v * n / w + 1, n)
}

/// Ruling FI item 2 (`civ.map_crossings`, owner 2026-11-16): the ford/bridge
/// cost of a routing cell when **every crossing of a river the map draws** is
/// charged, or `None` when no full-resolution cell the routing cell covers is
/// on that network (the caller then applies [`civ_river_crossing_cost`] as
/// before).
///
/// The routing cell `(x, y)` of a `w x h` routing grid covers the
/// full-resolution cells [`routing_block`] gives (`x * gw / w .. (x + 1) * gw /
/// w`, likewise in y), one cell when the grids match (every map at or below [`RW_CAP`] wide), two
/// across at 2 048. A river is there when one of them has `river_order >= 1`
/// (the map's Strahler order with `civ.map_rivers`), so a river one cell wide
/// cannot slip between the routing grid's samples. The rate is the reference's
/// expression ([`civ_river_crossing_cost`]): `8 * mag * ford_k`, `ford_k` from
/// the highest order there, `mag` from the highest discharge on those river
/// cells **floored at the river threshold**, so a river the map draws below the
/// threshold costs what one just at it does (`8 * ln 2 / 5 * ford_k`, about
/// 0.39 for an order-1 ford against a base step cost of 1) and the charge is
/// continuous where the reference's gate begins.
///
/// Must never charge where the map draws no river. The caller takes the larger
/// of this and [`civ_river_crossing_cost`] at the cell it samples, so the rule
/// never charges less than the reference's.
#[allow(clippy::too_many_arguments)]
fn civ_map_river_crossing_cost(
    flow: &[f32],
    flow_thresh: f64,
    river_order: &[i16],
    gw: usize,
    gh: usize,
    (x, y): (usize, usize),
    (w, h): (usize, usize),
) -> Option<f64> {
    let (mut ord, mut q) = (0i16, f64::NEG_INFINITY);
    for fy in routing_block(y, h, gh) {
        for fx in routing_block(x, w, gw) {
            let i = fy * gw + fx;
            if river_order[i] >= 1 {
                ord = ord.max(river_order[i]);
                q = q.max(flow[i] as f64);
            }
        }
    }
    if ord < 1 {
        return None;
    }
    let mag = river_class::magnitude_raw(q.max(flow_thresh), flow_thresh);
    let ford_k = if ord <= 2 {
        0.35
    } else if ord <= 4 {
        0.75
    } else {
        1.0
    };
    Some(8.0 * mag * ford_k)
}

/// The additive river-crossing term of routing cell `(x, y)` in
/// [`civ_enhanced_travel_cost`], which samples full-resolution cell `fi`:
/// the reference's [`civ_river_crossing_cost`] at `fi`, or with
/// `map_crossings` (Ruling FI item 2) the larger of that and
/// [`civ_map_river_crossing_cost`] over the cells the routing cell covers.
/// One function so the cost grid and the census's charge map
/// ([`civ_crossing_charge_map`]) cannot disagree.
#[allow(clippy::too_many_arguments)]
fn civ_crossing_term(
    flow: Option<&[f32]>,
    flow_thresh: f64,
    river_order: Option<&[i16]>,
    gw: usize,
    gh: usize,
    xy: (usize, usize),
    wh: (usize, usize),
    fi: usize,
    map_crossings: bool,
) -> f64 {
    let sampled = civ_river_crossing_cost(flow, flow_thresh, river_order, fi);
    // `false` is the reference by control flow.
    let drawn = match (map_crossings, flow, river_order) {
        (true, Some(fl), Some(ro)) => civ_map_river_crossing_cost(fl, flow_thresh, ro, gw, gh, xy, wh),
        _ => None,
    };
    drawn.map_or(sampled, |d| d.max(sampled))
}

/// Whether routing cell `(x, y)` of a `w x h` routing grid is passable, and
/// which full-resolution cell its per-cell lookups (flow, order, biome) read:
/// `Some(fi)` for the sampled cell `fi` when the reference passes it, `None`
/// when the cost grid makes it impassable. One function, so the road router
/// ([`civ_enhanced_travel_cost`]) and the census's charge map
/// ([`civ_crossing_charge_map`]) cannot disagree about which cells are water.
///
/// The reference's test is the sample's: impassable when the downsampled
/// height `d_i` is under `sea` or the sampled full-resolution cell `fi` is in
/// a water body. With `map_crossings` off that is all, by control flow.
///
/// **Not the reference** -- Ruling FI's left item (iii) (`civ.map_crossings`,
/// 2026-11-17). On a map wider than [`RW_CAP`] a routing cell covers a block
/// of full-resolution cells but reads one of them, so where a drawn river
/// reaches the shore or a lake the block can hold dry river cells while its
/// sample is water. The router then never enters it, and a drawn way smoothed
/// across that corner crosses the river on a cell the cost grid never charged
/// (8 of 525 drawn crossings at 2 048 on seeds 483920, 912345 and 246371, each
/// one cell from a charged crossing of the same river). With `map_crossings`
/// such a cell is passable, and its lookups read the block's first dry cell
/// on the drawn river (row-major, the same [`routing_block`]s
/// [`civ_map_river_crossing_cost`] reads; dry: in no water body and not under
/// `sea`), so it is charged as the ford or bridge it is. Inert where routing
/// is 1:1, every map up to [`RW_CAP`] wide. Must never open a block with no
/// dry cell on a drawn river, and never open anything without the full-
/// resolution `field`, `water_bodies` and `river_order` (no data is not
/// "dry").
#[allow(clippy::too_many_arguments)]
fn civ_routing_cell_passable(
    d_i: f64,
    sea: f64,
    field: Option<&[f32]>,
    water_bodies: Option<&[u8]>,
    river_order: Option<&[i16]>,
    gw: usize,
    gh: usize,
    (x, y): (usize, usize),
    (w, h): (usize, usize),
    fi: usize,
    map_crossings: bool,
) -> Option<usize> {
    if d_i >= sea && !water_bodies.is_some_and(|wb| wb[fi] != 0) {
        return Some(fi);
    }
    // `d_i < sea` is false for NaN, so a NaN height passes above exactly as the
    // reference's `if d_i < sea` lets it; only a cell the reference stops gets here.
    let (true, Some(fl), Some(wb), Some(ro)) = (map_crossings, field, water_bodies, river_order) else {
        return None;
    };
    // Dry as the reference's own test reads a sample: in no water body and
    // not under the sea. Where routing is 1:1 (every map up to `RW_CAP` wide)
    // the block is the sample itself, which failed that test, so nothing opens.
    routing_block(y, h, gh)
        .flat_map(|fy| routing_block(x, w, gw).map(move |fx| fy * gw + fx))
        .find(|&j| wb[j] == 0 && fl[j] as f64 >= sea && ro[j] >= 1)
}

/// For a census (`cartalith-godot`'s `town_river_census.rs`, Ruling FI item
/// 2): the river-crossing charge the road network's cost grid
/// ([`civ_enhanced_travel_cost`]) adds at each routing cell, spread back over
/// the full-resolution cells that routing cell covers (the same
/// [`routing_block`]s [`civ_map_river_crossing_cost`] reads), so a drawn
/// road's crossing, given as full-resolution cells, can be asked whether the
/// router paid to cross it. A routing cell the cost grid makes impassable
/// ([`civ_routing_cell_passable`], the router's own test) reads `0` (water,
/// not charged) as before: a census that must tell the two apart reads
/// `water_bodies` beside it. Read-only; never used to route.
pub fn civ_crossing_charge_map(
    field: &[f32],
    water_bodies: &[u8],
    flow: &[f32],
    river_order: &[i16],
    gw: usize,
    gh: usize,
    sea: f64,
    map_width_km: f64,
    map_crossings: bool,
) -> Vec<f32> {
    let grid = civ_routing_grid(field, gw, gh);
    let (w, h) = (grid.rw, grid.rh);
    let (sc_x, sc_y) = (gw as f64 / w as f64, gh as f64 / h as f64);
    let flow_thresh = cartalith_hydrology::river_flow_thresh(gw, gh, gw, map_width_km);
    let mut out = vec![0.0f32; gw * gh];
    for y in 0..h {
        for x in 0..w {
            let fx = ((x as f64 * sc_x).round() as usize).min(gw - 1);
            let fy = ((y as f64 * sc_y).round() as usize).min(gh - 1);
            let Some(fi) = civ_routing_cell_passable(
                grid.dfld[y * w + x] as f64, sea, Some(field), Some(water_bodies), Some(river_order), gw, gh, (x, y), (w, h), fy * gw + fx, map_crossings,
            ) else {
                continue;
            };
            let c = civ_crossing_term(Some(flow), flow_thresh, Some(river_order), gw, gh, (x, y), (w, h), fi, map_crossings) as f32;
            for yy in routing_block(y, h, gh) {
                for xx in routing_block(x, w, gw) {
                    out[yy * gw + xx] = c;
                }
            }
        }
    }
    out
}

/// `_civRoutingGrid` (reference ~line 21022): the shared downsampled
/// routing grid every civ router builds through, so paths/discount masks/
/// place snapping all agree cell-for-cell.
///
/// The reference caps this at `rw <= 384` because its own canvas never
/// exercised a wider world. On worlds above that size the cap starved
/// corridor consolidation's endpoint snap (`snap_t2`, below) of resolution:
/// on the owner's 2048x1311 world, 20 of 236 ways stopped 59-585 cells
/// short of their own settlement (diagnosed in commit `63bedc8d`). Ruling
/// BT (owner, 2026-09-28, `LARGE_ITEM_RULINGS.md`) chose to scale the
/// routing grid with world size instead: `RW_CAP` is a deliberate
/// improvement on the reference (`DECISIONS.md` §7p), not a port of it.
/// Worlds at or below the old 384-cell cap are untouched -- `gw.min(RW_CAP)`
/// is `gw` itself there, so `sc == 1.0` and every golden at or below that
/// size is unaffected.
///
/// `RW_CAP` was measured, not guessed, on the owner's 2048x1311 benchmark
/// world (seed 246371, metropolis on, villages on, river_density 1.55,
/// geology_model on) via `_roadsettle_probe`: the pre-fix 384 cap generated
/// in 14.2s with 20/236 ways short of their own settlement; 1024 (`sc` =
/// 0.5) generated in 18.1s with 15/244 short; full resolution (2048, `sc` =
/// 1.0) generated in 32.9s with the same 15/246 short -- no further
/// improvement for nearly double the cost, so 1024 was kept. The remaining
/// 15 were not resolution-limited (`snap_t2`'s own bound stays a handful of
/// cells wide at any `sc`, far short of the 55-580 cell gaps) -- they were
/// corridor consolidation's busiest-edge-first claim order stranding a run
/// mid-corridor, fixed by the separate extend-back pass in
/// `civ_consolidate_and_smooth_ways` (see its own doc comment, same owner
/// follow-up). With both: 0/244 ways have an endpoint >2 cells from their
/// own settlement. See `STATUS.md`'s entry for this row for the full
/// numbers.
///
/// `pub` (not crate-private like the rest of this function's neighbourhood)
/// because `cartalith-godot`'s village-seeding path
/// (`crates/cartalith-godot/src/lib.rs`, `civ_seed_villages` call site)
/// must replicate this same `(rw, sc)` pair -- `civ_seed_villages` needs
/// the identical downsampled grid `civ_hierarchical_network_topology` used
/// internally, and that function is itself crate-private. One constant,
/// referenced from both places, so the two callers cannot drift apart the
/// way the plain-384-literal version silently could have.
pub const RW_CAP: usize = 1024;

/// The road network's routing-grid width and scale for a map `gw` cells wide:
/// `(rw, sc)` with `rw = min(gw, RW_CAP)` and `sc = rw / gw` (full-resolution
/// cells to routing cells). The one place that pair is computed: [`civ_routing_grid`]
/// builds the grid with it and [`road_edge_map_path`] reads a [`RoadEdge::path`]
/// back with it, so the two cannot disagree. `sc` is exactly `1.0` whenever
/// `gw <= RW_CAP` (`rw == gw`, and an integer divided by itself is exact).
pub fn routing_grid_scale(gw: usize) -> (usize, f64) {
    let rw = gw.min(RW_CAP);
    (rw, rw as f64 / gw as f64)
}

/// A [`RoadEdge::path`] (routing-grid cell indices) as full-resolution map
/// points, for the two consumers that credit an edge's cells: the planner's
/// [`jp_road_cells`] and the router's `tools::civ_road_edge_polylines`. Returns
/// the points and the indices where the routing path itself is not
/// 8-connected (a "break": the walker emits that point alone instead of
/// rasterising a line to it).
///
/// Routing cell `(cx, cy)` (`cx = i % rw`, `cy = i / rw`, `(rw, sc)` from
/// [`routing_grid_scale`]) becomes the full-resolution cell
/// `(round(cx / sc), round(cy / sc))`, clamped to the map. That is the exact
/// inverse of the router's own forward map, `_civMarkWayNeighborhood`'s
/// `round(px * sc)` (`tools::civ_mark_way_neighborhood`): for `sc < 1`,
/// `|round(cx / sc) * sc - cx| <= sc / 2 < 0.5`, so the point maps back to `cx`.
/// The points are integral because [`jp_road_cells`] records only integral
/// emissions.
///
/// **Why this exists** (found-bug sweep 2026-10-11, R2). Both consumers read
/// the path as `(i % gw, i / gw)`, which is only right while the routing grid
/// is 1:1 with the map; above `RW_CAP` (1024) cells wide it credited cells in
/// the wrong place entirely (a routing index divided by the map width). The
/// reference reads its own `state.roads.edges` through the routing width too
/// (`buildRoadsOp`, v2.11 line 4849: `cx = idx % RW`, then `(cx + 0.5) / sc`,
/// and `_jpRoadCells` rounds that, line 18829-18830); the cell-centre `+0.5`
/// is deliberately not adopted here, because at `sc = 1` it would move every
/// credited cell by one and with it the planner output on every world the
/// goldens cover (no ruling for that; reported, not changed).
///
/// **Identity at `sc == 1`** (every world up to `RW_CAP` wide, so every golden):
/// `rw == gw` and `round(cx / 1.0) == cx`, so the points are exactly the old
/// `(i % gw, i / gw)`; and because consecutive cells of a real path are
/// 8-adjacent (and a non-adjacent step is a break), walking them emits exactly
/// the points themselves, in the same order -- the same writes as before.
///
/// Must never be used on anything but a `RoadEdge::path` built on this grid
/// (`civ_hierarchical_network_topology`, or one restored from a save of it).
pub fn road_edge_map_path(path: &[usize], gw: usize) -> (Vec<(f64, f64)>, Vec<usize>) {
    if gw == 0 {
        return (Vec::new(), Vec::new());
    }
    let (rw, sc) = routing_grid_scale(gw);
    let full = |c: usize| ((c as f64 / sc).round()).min(gw as f64 - 1.0);
    let mut pts = Vec::with_capacity(path.len());
    let mut brks = Vec::new();
    for (k, &i) in path.iter().enumerate() {
        let (cx, cy) = (i % rw, i / rw);
        if k > 0 {
            let (px, py) = (path[k - 1] % rw, path[k - 1] / rw);
            if px.abs_diff(cx) > 1 || py.abs_diff(cy) > 1 {
                brks.push(k);
            }
        }
        // y is not clamped here (this function is not given `gh`): a routing
        // row `cy < rh = round(gh * sc)` maps to at most row `gh` itself, one
        // past the map, only on the last routing row of a downsampled grid.
        // Both consumers already tolerate that: `jp_road_cells` keys are a
        // lookup table (an off-map key is never asked for) and the router's
        // `civ_mark_way_neighborhood` clamps to `rh - 1`.
        pts.push((full(cx), (cy as f64 / sc).round()));
    }
    (pts, brks)
}

/// The routing-grid cap before Ruling BT (owner, 2026-09-28, commit
/// `1127dfef`) raised it to [`RW_CAP`]. A project saved between 2026-09-24
/// (when `road_edges` began to be saved, `e8b92fbd`) and that commit, of a
/// map wider than 384 cells, holds [`RoadEdge::path`] indices on a grid this
/// wide, with no member saying so. Kept only so such a save can still be read
/// ([`road_edges_infer_grid_w`], [`road_edge_regrid`]); nothing routes on it.
pub const RW_CAP_BEFORE_RULING_BT: usize = 384;

/// The routing grid a map `gw x gh` has when its width is `rw`: `(rh, sc)`,
/// `sc = rw / gw` and `rh = max(2, round(gh x sc))` -- [`civ_routing_grid`]'s
/// own height rule, for any `rw` (today's is [`routing_grid_scale`]'s).
fn routing_grid_rows(rw: usize, gw: usize, gh: usize) -> (usize, f64) {
    let sc = rw as f64 / gw as f64;
    (((gh as f64 * sc).round() as usize).max(2), sc)
}

/// One routing cell `i` of a grid `w` wide (scale `sc`) as a full-resolution
/// cell: `(round(cx / sc), round(cy / sc))`, clamped to the map --
/// [`road_edge_map_path`]'s inverse map, also clamping `y`.
fn routing_cell_to_map(i: usize, w: usize, sc: f64, gw: usize, gh: usize) -> (usize, usize) {
    let (cx, cy) = (i % w, i / w);
    (((cx as f64 / sc).round() as usize).min(gw - 1), ((cy as f64 / sc).round() as usize).min(gh - 1))
}

/// Which routing-grid width a saved list of road edges was laid on, for an
/// archive whose `ways.json` does not say (`SAVEFILE_COMPAT.md` §9.3,
/// `road_edges_grid_w`, absent before 2026-10-12).
///
/// Two widths are possible: today's (`min(gw, RW_CAP)`) and
/// [`RW_CAP_BEFORE_RULING_BT`]'s `min(gw, 384)`. They are equal on a map no
/// wider than 384, which is answered without looking. Otherwise each candidate
/// is judged by **where it puts each edge's two ends**: an edge runs from
/// settlement `b`'s routing cell to `a`'s ([`RoadEdge`]), so decoded on the
/// grid it was laid on, both ends land on (or next to) those two settlements,
/// and decoded on the wrong one they land wherever the misread index points.
/// A candidate that puts any cell off its own grid is out. The score is the
/// summed Chebyshev distance, in map cells, from each edge's two ends to its
/// two settlements (either orientation); the lower wins, and a tie -- no edge
/// with in-range endpoints to judge by -- returns today's width (the format
/// was written for two weeks after the cap changed, against four days before).
///
/// `places` is each settlement's `(x, y)` in map cells, in saved order.
/// Returns the width and whether the evidence decided it (`false`: the
/// candidates were equal, or nothing could tell them apart).
///
/// Must never be used to second-guess an archive that does record its width.
pub fn road_edges_infer_grid_w(edges: &[RoadEdge], places: &[(usize, usize)], gw: usize, gh: usize) -> (usize, bool) {
    let today = routing_grid_scale(gw).0;
    let before = gw.min(RW_CAP_BEFORE_RULING_BT);
    if gw == 0 || gh == 0 || today == before {
        return (today, false);
    }
    let score = |w: usize| -> Option<u64> {
        let (rh, sc) = routing_grid_rows(w, gw, gh);
        if edges.iter().any(|e| e.path.iter().any(|&c| c >= w * rh)) {
            return None;
        }
        let d = |p: (usize, usize), q: (usize, usize)| p.0.abs_diff(q.0).max(p.1.abs_diff(q.1)) as u64;
        Some(
            edges
                .iter()
                .filter(|e| e.a < places.len() && e.b < places.len() && !e.path.is_empty())
                .map(|e| {
                    let first = routing_cell_to_map(e.path[0], w, sc, gw, gh);
                    let last = routing_cell_to_map(e.path[e.path.len() - 1], w, sc, gw, gh);
                    let (pa, pb) = (places[e.a], places[e.b]);
                    (d(first, pb) + d(last, pa)).min(d(first, pa) + d(last, pb))
                })
                .sum(),
        )
    };
    match (score(today), score(before)) {
        (Some(t), Some(b)) if b < t => (before, true),
        (Some(t), Some(b)) => (today, b > t),
        (None, Some(_)) => (before, true),
        (Some(_), None) => (today, true),
        (None, None) => (today, false),
    }
}

/// A [`RoadEdge::path`] laid on a routing grid `from_w` wide, re-expressed on
/// today's grid for a `gw x gh` map ([`routing_grid_scale`]), so every reader
/// of the path ([`road_edge_map_path`] and the router's polylines) can keep
/// assuming today's grid. For a project saved under the old 384 cap
/// ([`RW_CAP_BEFORE_RULING_BT`]); see `SAVEFILE_COMPAT.md` §9.3.
///
/// `from_w` equal to today's width returns the path unchanged (identity by
/// control flow, so every save written on today's grid reopens exactly as it
/// did). Otherwise each cell goes to the map (`round(c / sc_from)`, clamped)
/// and from there to today's grid (`round(m x sc_today)`, the router's own
/// forward map, clamped), and two cells that were 8-adjacent on the old grid
/// are joined by a straight 8-connected run on the new one, so a coarse path
/// stays a continuous path; a step that was already a break (not 8-adjacent)
/// stays a jump. A repeated cell is written once.
///
/// `None` when any cell is off the `from_w` grid (the caller drops the edge
/// and reports it, as for any off-grid edge), or the map or width is empty.
/// Must never be used to change a path that was laid on today's grid.
pub fn road_edge_regrid(path: &[usize], from_w: usize, gw: usize, gh: usize) -> Option<Vec<usize>> {
    if gw == 0 || gh == 0 || from_w == 0 {
        return None;
    }
    let (rw, sc) = routing_grid_scale(gw);
    let (fh, fsc) = routing_grid_rows(from_w, gw, gh);
    if path.iter().any(|&c| c >= from_w * fh) {
        return None;
    }
    if from_w == rw {
        return Some(path.to_vec());
    }
    let (rh, _) = routing_grid_rows(rw, gw, gh);
    let to_grid = |i: usize| {
        let (mx, my) = routing_cell_to_map(i, from_w, fsc, gw, gh);
        (((mx as f64 * sc).round() as usize).min(rw - 1), ((my as f64 * sc).round() as usize).min(rh - 1))
    };
    let mut out: Vec<usize> = Vec::with_capacity(path.len());
    let mut push = |c: (usize, usize), out: &mut Vec<usize>| {
        let i = c.1 * rw + c.0;
        if out.last() != Some(&i) {
            out.push(i);
        }
    };
    for (k, &i) in path.iter().enumerate() {
        let to = to_grid(i);
        let joined = k > 0 && {
            let p = path[k - 1];
            (p % from_w).abs_diff(i % from_w) <= 1 && (p / from_w).abs_diff(i / from_w) <= 1
        };
        if joined {
            // A straight 8-connected run from the previous cell (already
            // written) to this one: `n` steps, each rounding the lerp.
            let from = to_grid(path[k - 1]);
            let (dx, dy) = (to.0 as i64 - from.0 as i64, to.1 as i64 - from.1 as i64);
            let n = dx.abs().max(dy.abs());
            for s in 1..=n {
                let t = s as f64 / n as f64;
                let c = ((from.0 as f64 + dx as f64 * t).round() as usize, (from.1 as f64 + dy as f64 * t).round() as usize);
                push(c, &mut out);
            }
        }
        push(to, &mut out);
    }
    Some(out)
}

/// The downsampled grid the road router works on: the sampled heights `dfld`, its
/// size `rw` x `rh`, and the scale `sc` from full-resolution cells to routing
/// cells. Built only by `civ_routing_grid`.
struct CivRoutingGrid {
    dfld: Vec<f32>,
    rw: usize,
    rh: usize,
    sc: f64,
}

/// Builds the routing grid: width `min(gw, RW_CAP)`, scale `sc = rw / gw`, height
/// `max(2, round(gh * sc))`, each cell the nearest full-resolution height (the
/// coordinate truncated, then clamped to the grid). A map no wider than
/// `RW_CAP` is therefore sampled 1:1. Caps the Dijkstra grid so road routing
/// cost does not grow with the full map size.
fn civ_routing_grid(field: &[f32], gw: usize, gh: usize) -> CivRoutingGrid {
    let (rw, sc) = routing_grid_scale(gw);
    let rh = ((gh as f64 * sc).round() as usize).max(2);
    let mut dfld = vec![0.0f32; rw * rh];
    for y in 0..rh {
        for x in 0..rw {
            let fx = ((x as f64 / sc) as usize).min(gw - 1);
            let fy = ((y as f64 / sc) as usize).min(gh - 1);
            dfld[y * rw + x] = field[fy * gw + fx];
        }
    }
    CivRoutingGrid { dfld, rw, rh, sc }
}

/// `_civEnhancedTravelCost` (reference ~line 20958): terrain-aware cost
/// model -- mountain-pass detection, swamp/floodplain penalty, river
/// ford-vs-bridge cost, navigable-river discount, biome friction, and
/// (when `usage_count` is `Some`) a road-reuse corridor discount. All
/// full-resolution lookups (`flow`, `river_order`, `biome`, `water_bodies`)
/// are sampled at the downsampled `(x,y)` cell's nearest full-res cell via
/// `sc_x`/`sc_y`, matching the reference's own `Math.round(x*scX)` mapping.
#[allow(clippy::too_many_arguments)]
fn civ_enhanced_travel_cost(
    dfld: &[f32],
    w: usize,
    h: usize,
    sea: f64,
    usage_count: Option<&[u16]>,
    gw: usize,
    gh: usize,
    water_bodies: Option<&[u8]>,
    flow: Option<&[f32]>,
    flow_thresh: f64,
    river_order: Option<&[i16]>,
    biome: Option<&[u8]>,
    map_crossings: bool,
    field: Option<&[f32]>,
) -> Vec<f32> {
    /// Slope-squared cost weight, the reference's `slopeK` default of 50 (`_civEnhancedTravelCost`, line 20960).
    const SLOPE_K: f64 = 50.0;
    /// Cost multiplier on a cell an earlier road already uses, the reference's
    /// `roadReuseK` default of 0.55 (line 20961); makes later roads follow existing
    /// corridors.
    const ROAD_REUSE_K: f64 = 0.55;
    let sc_x = gw as f64 / w as f64;
    let sc_y = gh as f64 / h as f64;
    let mut cost = vec![0.0f32; w * h];
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let fx = ((x as f64 * sc_x).round() as usize).min(gw - 1);
            let fy = ((y as f64 * sc_y).round() as usize).min(gh - 1);
            // The reference's water test, plus (with `map_crossings`) a
            // coastal or lakeside block on a drawn river opened and read at
            // its dry river cell: [`civ_routing_cell_passable`].
            let Some(fi) = civ_routing_cell_passable(
                dfld[i] as f64, sea, field, water_bodies, river_order, gw, gh, (x, y), (w, h), fy * gw + fx, map_crossings,
            ) else {
                cost[i] = f32::INFINITY;
                continue;
            };
            // A cell opened that way keeps its sampled height, which can be
            // under the sea: the slope reads the neighbours either way, and
            // the swamp and pass tests (`d_i` against `sea + 0.06` and
            // `sea + 0.15`) read it as low ground, which a river mouth is.
            let d_i = dfld[i] as f64;
            let xl = if x > 0 { dfld[i - 1] as f64 } else { d_i };
            let xr = if x < w - 1 { dfld[i + 1] as f64 } else { d_i };
            let yt = if y > 0 { dfld[i - w] as f64 } else { d_i };
            let yb = if y < h - 1 { dfld[i + w] as f64 } else { d_i };
            let sl = js_hypot((xr - xl) * 0.5, (yb - yt) * 0.5);
            let mut c = 1.0 + SLOPE_K * sl * sl;
            let ew_pass = xr > d_i + 0.018 && xl > d_i + 0.018 && d_i > sea + 0.15;
            let ns_pass = yb > d_i + 0.018 && yt > d_i + 0.018 && d_i > sea + 0.15;
            if ew_pass || ns_pass {
                c = 1.0 + SLOPE_K * sl * sl * 0.40;
            }
            // Swamp/floodplain + ford-vs-bridge: factored out to
            // [`civ_swamp_penalty`]/[`civ_river_crossing_cost`] so
            // [`tools::civ_land_cost_grid`]/[`tools::civ_mixed_cost_grid`]
            // can apply the SAME formula (`DECISIONS.md` §7i) rather than a
            // second copy free to drift -- the exact trap `_civBiomeFriction`'s
            // own v1.95 comment already found once for this file's other
            // shared terrain-cost terms.
            c *= civ_swamp_penalty(flow, flow_thresh, d_i, sea, fi);
            c += civ_crossing_term(flow, flow_thresh, river_order, gw, gh, (x, y), (w, h), fi, map_crossings);
            if let Some(ro) = river_order {
                c *= civ_navigable_river_discount(ro[fi]);
            }
            if let Some(bi) = biome {
                c *= civ_biome_friction(bi[fi]);
            }
            if usage_count.is_some_and(|uc| uc[i] > 0) {
                c *= ROAD_REUSE_K;
            }
            cost[i] = c.max(0.05) as f32;
        }
    }
    cost
}

/// `_civApplySettlementGravity` (reference ~line 21119): a capped,
/// radius-limited cost discount around every settlement so a least-cost
/// path naturally threads through nearby settlements. Mutates `cost` in
/// place; only finite (traversable) cells are discounted. `places` here is
/// every settlement in the network build (this port has no separate
/// "labels/non-settlement places" concept the reference's own
/// `CIV_SETTLE_KEYS` filter exists to exclude).
fn civ_apply_settlement_gravity(
    cost: &mut [f32],
    rw: usize,
    rh: usize,
    sc: f64,
    places: &[SettlementPlacement],
    world: bool,
) {
    /// Settlement-gravity strength: the reference's `strength` default 0.5 (line
    /// 21121, "centre cost x(1-g)"), so a settlement's own cell costs half as much.
    const G: f64 = 0.5;
    let rg = ((rw as f64 / 80.0).round() as isize).max(3);
    if places.is_empty() {
        return;
    }
    let rg2 = (rg * rg) as f64;
    for p in places {
        let rx = ((p.x as f64 * sc).round() as isize).clamp(0, rw as isize - 1);
        let ry = ((p.y as f64 * sc).round() as isize).clamp(0, rh as isize - 1);
        for dy in -rg..=rg {
            let ny = ry + dy;
            if ny < 0 || ny >= rh as isize {
                continue;
            }
            for dx in -rg..=rg {
                let d2 = (dx * dx + dy * dy) as f64;
                if d2 > rg2 {
                    continue;
                }
                let nx = if world {
                    (((rx + dx) % rw as isize) + rw as isize) % rw as isize
                } else {
                    let v = rx + dx;
                    if v < 0 || v >= rw as isize {
                        continue;
                    }
                    v
                };
                let j = (ny as usize) * rw + (nx as usize);
                if !cost[j].is_finite() {
                    continue;
                }
                let f = 1.0 - G * (1.0 - d2.sqrt() / rg as f64);
                cost[j] *= f as f32;
            }
        }
    }
}

/// `snapFinite`/`snapToFinite` (reference, both `_civHierarchicalNetwork`
/// and `_civMstRoutes` have their own copy with identical logic): snaps a
/// downsampled `(rx,ry)` to the nearest cell with finite cost, expanding
/// r=1..=6 as a full `(2r+1)x(2r+1)` square scanned row-major (`dy` outer,
/// `dx` inner) each time -- NOT an optimized ring/spiral. Ported literally:
/// a ring-based rewrite would return a different cell on ties whenever more
/// than one finite cell exists at the same minimal `r`, since the
/// reference's own row-major first-match order is the tie-break.
fn civ_snap_finite(
    cost: &[f32],
    rw: usize,
    rh: usize,
    rx: usize,
    ry: usize,
    max_r: isize,
) -> usize {
    if cost[ry * rw + rx].is_finite() {
        return ry * rw + rx;
    }
    for r in 1isize..=max_r {
        for dy in -r..=r {
            for dx in -r..=r {
                let nx = (rx as isize + dx).clamp(0, rw as isize - 1) as usize;
                let ny = (ry as isize + dy).clamp(0, rh as isize - 1) as usize;
                if cost[ny * rw + nx].is_finite() {
                    return ny * rw + nx;
                }
            }
        }
    }
    ry * rw + rx
}

/// `tracePath` (reference, inline in `_civHierarchicalNetwork`): walks a
/// Dijkstra `prev` tree from `ti` back to `si`, inclusive, in
/// target-to-source order then reversed to source-to-target -- matching
/// `RoadEdge.path`'s existing convention from `build_road_network` above.
fn civ_trace_path(prev: &[i32], si: usize, ti: usize) -> Vec<usize> {
    let mut raw = Vec::new();
    let mut ci = ti as i64;
    let mut guard = prev.len();
    while ci != si as i64 && ci >= 0 && guard > 0 {
        guard -= 1;
        raw.push(ci as usize);
        let pv = prev[ci as usize];
        if pv < 0 || pv as i64 == ci {
            break;
        }
        ci = pv as i64;
    }
    raw.push(si);
    raw.reverse();
    raw
}

/// The raw topology `_civHierarchicalNetwork` produces before corridor
/// consolidation/smoothing (not done here: ported separately as
/// [`civ_consolidate_and_smooth_ways`], which consumes these edges; see the module
/// doc comment above). `edges[i].a`/`.b` index into the `places` slice
/// given to `civ_hierarchical_network_topology`.
pub struct HierarchicalNetworkResult {
    pub edges: Vec<RoadEdge>,
    pub usage_count: Vec<u16>,
    pub degree_of: Vec<u32>,
}

/// `_civHierarchicalNetwork`'s three real passes (reference ~lines
/// 21526-21668, stopping before corridor consolidation at ~21670 -- see
/// this module's own doc comment for why). `opts.existingWays` is not
/// ported (see the same doc comment); this is the `{}` / no-existing-ways
/// shape, which is what the real auto-populate call site
/// (`_civIterativeAutoWorld`) always uses in production.
///
/// This is [`civ_hierarchical_network_topology_with`] with
/// `map_crossings` false: the reference's flow-gated crossing cost.
#[allow(clippy::too_many_arguments)]
pub fn civ_hierarchical_network_topology(
    places: &[SettlementPlacement],
    gw: usize,
    gh: usize,
    sea: f64,
    field: &[f32],
    flow: &[f32],
    river_order: &[i16],
    biome: &[u8],
    water_bodies: &[u8],
    world: bool,
    map_width_km: f64,
) -> HierarchicalNetworkResult {
    civ_hierarchical_network_topology_with(places, gw, gh, sea, field, flow, river_order, biome, water_bodies, world, map_width_km, false)
}

/// [`civ_hierarchical_network_topology`] with Ruling FI item 2's crossing rule:
/// `map_crossings` true charges a ford or bridge on every routing cell over a
/// river `river_order` draws ([`civ_map_river_crossing_cost`]), in both passes'
/// cost grids; false is the reference by control flow.
#[allow(clippy::too_many_arguments)]
pub fn civ_hierarchical_network_topology_with(
    places: &[SettlementPlacement],
    gw: usize,
    gh: usize,
    sea: f64,
    field: &[f32],
    flow: &[f32],
    river_order: &[i16],
    biome: &[u8],
    water_bodies: &[u8],
    world: bool,
    map_width_km: f64,
    map_crossings: bool,
) -> HierarchicalNetworkResult {
    let n = places.len();
    if n < 2 {
        return HierarchicalNetworkResult {
            edges: Vec::new(),
            usage_count: Vec::new(),
            degree_of: vec![0; n],
        };
    }
    let grid = civ_routing_grid(field, gw, gh);
    let (rw, rh, sc) = (grid.rw, grid.rh, grid.sc);
    let flow_thresh = cartalith_hydrology::river_flow_thresh(gw, gh, gw, map_width_km);

    let mut usage_count = vec![0u16; rw * rh];
    let mut degree_of = vec![0u32; n];
    let mut all_edges: Vec<RoadEdge> = Vec::new();

    // --- PASS 1: no-reuse cost -> Prim MST -> mark usage ---
    let mut cost1 = civ_enhanced_travel_cost(
        &grid.dfld,
        rw,
        rh,
        sea,
        None,
        gw,
        gh,
        Some(water_bodies),
        Some(flow),
        flow_thresh,
        Some(river_order),
        Some(biome),
        map_crossings,
        Some(field),
    );
    civ_apply_settlement_gravity(&mut cost1, rw, rh, sc, places, world);
    let rp1: Vec<usize> = places
        .iter()
        .map(|p| {
            let rx = ((p.x as f64 * sc).round() as usize).min(rw - 1);
            let ry = ((p.y as f64 * sc).round() as usize).min(rh - 1);
            civ_snap_finite(&cost1, rw, rh, rx, ry, 6)
        })
        .collect();
    // The `n` sources are independent whole Dijkstras, so they fan out;
    // `road_dijkstra`'s own traversal stays sequential (a documented hard
    // hazard). `par_iter().collect()` over the indexed `rp1` writes each
    // result into its own source's slot, so `res1` is in exactly the order
    // the sequential `.iter()` produced -- which is what keeps Prim's
    // `best[i] < bd` tie-breaks, and so the goldens, identical.
    //
    // R8: every `dist` read below is `res1[u].0[rp1[v]]` -- a settlement's
    // own routing cell, never an arbitrary one -- so each source keeps only
    // its `n` probes and the whole `rw * rh` grid dies inside the closure.
    // `prev` has to stay whole: `civ_trace_path` walks it from any source.
    let res1: Vec<(Vec<f32>, Vec<i32>)> = rp1
        .par_iter()
        .map(|&ri| {
            let (dist, prev) = road_dijkstra(&cost1, rw, rh, ri % rw, ri / rw, world, None, true);
            (rp1.iter().map(|&t| dist[t]).collect(), prev)
        })
        .collect();

    {
        let mut in_tree = vec![false; n];
        let mut best = vec![f64::INFINITY; n];
        let mut from = vec![-1i32; n];
        best[0] = 0.0;
        for _ in 0..n {
            let mut u: i32 = -1;
            let mut bd = f64::INFINITY;
            for i in 0..n {
                if !in_tree[i] && best[i] < bd {
                    bd = best[i];
                    u = i as i32;
                }
            }
            if u < 0 || !bd.is_finite() {
                break;
            }
            let u = u as usize;
            in_tree[u] = true;
            if from[u] >= 0 {
                let a = from[u] as usize;
                let path = civ_trace_path(&res1[a].1, rp1[a], rp1[u]);
                for &ci in &path {
                    usage_count[ci] += 1;
                }
                all_edges.push(RoadEdge { a, b: u, path });
                degree_of[a] += 1;
                degree_of[u] += 1;
            }
            for v in 0..n {
                if in_tree[v] {
                    continue;
                }
                // R8: `.0` is now the per-settlement probe row, indexed by
                // settlement id, not the whole routing grid.
                let d = res1[u].0[v] as f64;
                if d.is_finite() && d < best[v] {
                    best[v] = d;
                    from[v] = u as i32;
                }
            }
        }
    }
    // R8, the other half: `res1` is read nowhere after pass 1, but it was
    // declared at function scope, so it stayed resident alongside the equally
    // large `res2` for the rest of the call. Releasing it here means the two
    // passes' predecessor trees are never both alive. The compiler enforces
    // the precondition -- a later read of `res1` would not build.
    drop(res1);

    // --- PASS 2: reuse cost -> fill minimum degree by tier ---
    let mut cost2 = civ_enhanced_travel_cost(
        &grid.dfld,
        rw,
        rh,
        sea,
        Some(&usage_count),
        gw,
        gh,
        Some(water_bodies),
        Some(flow),
        flow_thresh,
        Some(river_order),
        Some(biome),
        map_crossings,
        Some(field),
    );
    civ_apply_settlement_gravity(&mut cost2, rw, rh, sc, places, world);
    let rp2: Vec<usize> = places
        .iter()
        .map(|p| {
            let rx = ((p.x as f64 * sc).round() as usize).min(rw - 1);
            let ry = ((p.y as f64 * sc).round() as usize).min(rh - 1);
            civ_snap_finite(&cost2, rw, rh, rx, ry, 6)
        })
        .collect();
    // Same two changes as pass 1's `res1`, for the same two reasons.
    let res2: Vec<(Vec<f32>, Vec<i32>)> = rp2
        .par_iter()
        .map(|&ri| {
            let (dist, prev) = road_dijkstra(&cost2, rw, rh, ri % rw, ri / rw, world, None, true);
            (rp2.iter().map(|&t| dist[t]).collect(), prev)
        })
        .collect();

    let mut edge_set: std::collections::HashSet<usize> = all_edges
        .iter()
        .map(|e| e.a.min(e.b) * n + e.a.max(e.b))
        .collect();

    // Reference line 21532: `{metropolis:5,capital:5,city:4,town:3,
    // village:2,hamlet:1}` -- "v0.75: metropolis routes like a capital
    // (imperial seat is a top hub)", the reference's own comment.
    let min_deg = |k: SettlementKind| -> u32 {
        match k {
            SettlementKind::Metropolis | SettlementKind::Capital => 5,
            SettlementKind::City => 4,
            SettlementKind::Town => 3,
            SettlementKind::Village => 2,
            SettlementKind::Hamlet => 1,
        }
    };

    for ai in 0..n {
        let req = min_deg(places[ai].kind);
        if degree_of[ai] >= req {
            continue;
        }
        let mut by_dist: Vec<(usize, f64)> = Vec::new();
        #[allow(clippy::needless_range_loop)]
        // bi indexes both places and rp2 by settlement id, not a single array being iterated
        for bi in 0..n {
            if bi == ai {
                continue;
            }
            let d = res2[ai].0[bi] as f64;
            if d.is_finite() {
                by_dist.push((bi, d));
            }
        }
        by_dist.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
        for (bi, _) in by_dist {
            if degree_of[ai] >= req {
                break;
            }
            let key = ai.min(bi) * n + ai.max(bi);
            if edge_set.contains(&key) {
                continue;
            }
            edge_set.insert(key);
            let path = civ_trace_path(&res2[ai].1, rp2[ai], rp2[bi]);
            for &ci in &path {
                usage_count[ci] += 1;
            }
            all_edges.push(RoadEdge { a: ai, b: bi, path });
            degree_of[ai] += 1;
            degree_of[bi] += 1;
        }
    }

    // --- PASS 3: shortcut edges (detour relief) ---
    {
        let edge_cost = |a: usize, b: usize| -> f64 {
            let d = res2[a].0[b] as f64;
            if d.is_finite() { d } else { f64::INFINITY }
        };
        let mut edge_list: Vec<(usize, usize, f64)> = all_edges
            .iter()
            .map(|e| (e.a, e.b, edge_cost(e.a, e.b)))
            .collect();
        let mut sorted: Vec<f64> = edge_list
            .iter()
            .map(|e| e.2)
            .filter(|w| w.is_finite())
            .collect();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let med = if !sorted.is_empty() {
            sorted[sorted.len() / 2]
        } else {
            f64::INFINITY
        };
        let near = med * 2.5;
        /// Reference line 21641 (`DETOUR=1.7`): a direct road is added only when the
        /// existing network's route between the two settlements is more than 1.7 times
        /// the direct cost.
        const DETOUR: f64 = 1.7;
        let max_add = ((n as f64 / 6.0).round() as usize).max(2);

        // Floyd-Warshall over the (small, n settlements) graph -- every
        // index below addresses a 2D distance matrix by (row,col) pairs
        // that don't correspond to any single sequence being walked, the
        // textbook matrix-algorithm shape `needless_range_loop` doesn't fit.
        #[allow(clippy::needless_range_loop)]
        let net_dists = |edge_list: &[(usize, usize, f64)]| -> Vec<Vec<f64>> {
            let mut d = vec![vec![f64::INFINITY; n]; n];
            for i in 0..n {
                d[i][i] = 0.0;
            }
            for &(a, b, w) in edge_list {
                if w < d[a][b] {
                    d[a][b] = w;
                    d[b][a] = w;
                }
            }
            for k in 0..n {
                for i in 0..n {
                    let dik = d[i][k];
                    if !dik.is_finite() {
                        continue;
                    }
                    for j in 0..n {
                        let v = dik + d[k][j];
                        if v < d[i][j] {
                            d[i][j] = v;
                            d[j][i] = v;
                        }
                    }
                }
            }
            d
        };

        #[allow(clippy::needless_range_loop)]
        for _ in 0..max_add {
            let d = net_dists(&edge_list);
            let mut best: Option<(usize, usize, f64, f64)> = None;
            for a in 0..n {
                for b in (a + 1)..n {
                    if edge_set.contains(&(a * n + b)) {
                        continue;
                    }
                    let direct = edge_cost(a, b);
                    if !direct.is_finite() || direct <= 0.0 || direct > near {
                        continue;
                    }
                    let gain = d[a][b] / direct;
                    if gain > DETOUR && best.map(|b2| gain > b2.3).unwrap_or(true) {
                        best = Some((a, b, direct, gain));
                    }
                }
            }
            let Some((a, b, w, _)) = best else { break };
            edge_set.insert(a * n + b);
            let path = civ_trace_path(&res2[a].1, rp2[a], rp2[b]);
            for &ci in &path {
                usage_count[ci] += 1;
            }
            all_edges.push(RoadEdge { a, b, path });
            edge_list.push((a, b, w));
            degree_of[a] += 1;
            degree_of[b] += 1;
        }
    }

    HierarchicalNetworkResult {
        edges: all_edges,
        usage_count,
        degree_of,
    }
}

/// `_civIterativeAutoWorld`'s `passes`: `_civAutoWorld` (reference line
/// 22009, the Auto-populate button) calls it with the literal `3`, and no
/// other caller exists.
pub const CIV_AUTO_WORLD_PASSES: usize = 3;

/// The place-index pairs `_civNetworkMetrics` (reference line 22421) reads
/// out of `_civHierarchicalNetwork`'s consolidated `ways`, in the order it
/// reads them -- derived from the raw topology, without building the ways.
///
/// That is exact, not an approximation, because of how the consolidation
/// tail (reference 22169-22205, [`civ_consolidate_and_smooth_ways`] here)
/// emits: it walks the edges stably sorted by descending peak usage, and
/// every edge emits at least one way carrying `aIdx:e.a,bIdx:e.b` with two
/// or more points -- a smoothed run, or the hidden two-point link when every
/// run was already claimed. Hidden ways are not skipped by the metrics
/// (only `sea` and `pts.length<2` are), so the metrics see each edge's pair
/// once or more, in `eOrdered` order, and a repeat changes nothing because
/// the adjacency is a `Set`. Order matters only for float summation inside
/// Brandes, which is why it is kept at all.
pub fn civ_network_way_pairs(net: &HierarchicalNetworkResult) -> Vec<(usize, usize)> {
    let mut ordered: Vec<(usize, usize, u16)> = net
        .edges
        .iter()
        .map(|e| (e.a, e.b, e.path.iter().map(|&ci| net.usage_count[ci]).max().unwrap_or(0)))
        .collect();
    // Stable, like `Array.prototype.sort` and like the consolidation's own
    // `sort_by_key` -- ties keep insertion order in all three.
    ordered.sort_by_key(|e| std::cmp::Reverse(e.2));
    ordered.into_iter().map(|(a, b, _)| (a, b)).collect()
}

/// `_civNetworkMetrics`' betweenness (reference lines 22421-22486), over
/// `n` places joined by `pairs` (a place index pair per non-sea way):
/// Brandes over an adjacency of insertion-ordered sets, then divided by
/// `(n-1)(n-2)` when `n>2`. Returned normalised, as the reference returns
/// it -- the promote/demote rule divides by the maximum afterwards, and
/// `(b/k)/(m/k)` is not bit-identical to `b/m` in general.
///
/// Out-of-range and self pairs are skipped, as the reference's
/// `places[w.aIdx]&&places[w.bIdx]` and `ai===bi` guards skip them.
pub fn civ_network_betweenness(n: usize, pairs: &[(usize, usize)]) -> Vec<f64> {
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); n];
    for &(a, b) in pairs {
        if a >= n || b >= n || a == b {
            continue;
        }
        if !adj[a].contains(&b) {
            adj[a].push(b);
        }
        if !adj[b].contains(&a) {
            adj[b].push(a);
        }
    }
    // Same Brandes as `_civNetworkMetrics`: its `sigma[v]/sigma[w]` and the
    // timeline copy's `sigma[v]/max(1e-9,sigma[w])` agree, since every `w`
    // on the stack was reached and so has `sigma[w] >= 1`.
    let mut btw = timeline::civ_betweenness_from_adjacency(&adj);
    let norm = if n > 2 { ((n - 1) * (n - 2)) as f64 } else { 1.0 };
    for b in btw.iter_mut() {
        *b /= norm;
    }
    btw
}

/// One round of `_civIterativeAutoWorld`'s centrality -> tier feedback
/// (reference lines 26109-26121): a place whose betweenness is above 65% of
/// the network maximum moves up one tier, one below 8% moves down one.
/// Capital is the top of the ladder and hamlet the bottom; a metropolis is
/// not on it (`tierOrder.indexOf` is `-1`) and is left alone.
///
/// Only `kind` moves. The reference also adds or strips a `trade_hub` trait
/// here; this port has no per-settlement trait vector (the same boundary
/// `compute_civilisation`'s metropolis pass records), so there is nothing to
/// carry it on. `capital` is not touched: see [`civ_iterative_network`].
pub fn civ_centrality_tier_feedback(places: &mut [SettlementPlacement], betweenness: &[f64]) {
    use SettlementKind::*;
    const TIER_ORDER: [SettlementKind; 5] = [Capital, City, Town, Village, Hamlet];
    // `Math.max(...btw, 1e-9)`. Betweenness is never NaN, so `f64::max` and
    // JS `Math.max` agree here.
    let max_btw = betweenness.iter().copied().fold(1e-9, f64::max);
    for (p, &b) in places.iter_mut().zip(betweenness) {
        let Some(tier) = TIER_ORDER.iter().position(|&k| k == p.kind) else {
            continue;
        };
        let norm_b = b / max_btw;
        if norm_b > 0.65 && tier > 0 {
            p.kind = TIER_ORDER[tier - 1];
        } else if norm_b < 0.08 && tier < TIER_ORDER.len() - 1 {
            p.kind = TIER_ORDER[tier + 1];
        }
    }
}

/// `_civIterativeAutoWorld`'s network loop (reference lines 26099-26123):
/// build the network, and on every pass but the last, re-tier each place
/// from its betweenness in that network before building it again. The
/// network's minimum-degree pass reads `kind`, so each rebuild routes a
/// different graph. Returns the last pass's network; `places` comes back
/// carrying the tiers that network was built from.
///
/// `passes == 1` is exactly one [`civ_hierarchical_network_topology`] call
/// with no re-tiering -- what this port did before this loop existed, and
/// the reference's own `wantCounts` path (`if(wantCounts) break`).
/// `passes == 0` is clamped to 1: the reference's `passes||3` turns a `0`
/// into `3`, but that is a JS falsiness quirk behind a hardcoded caller,
/// not an input anyone passes, and a loop that builds no network would
/// leave this function nothing to return.
///
/// `capital` is left as placement set it -- the faction seat
/// `assign_territory` grows territory from -- even when `kind` is demoted
/// off `Capital` or promoted onto it. The reference has no such flag (only
/// `kind`), so there is no reference behaviour to follow; keeping the seat
/// is what stops a faction whose capital lost centrality from losing its
/// territory outright, which the reference cannot do (it has no automatic
/// territory at all).
#[allow(clippy::too_many_arguments)]
pub fn civ_iterative_network(
    places: &mut [SettlementPlacement],
    passes: usize,
    gw: usize,
    gh: usize,
    sea: f64,
    field: &[f32],
    flow: &[f32],
    river_order: &[i16],
    biome: &[u8],
    water_bodies: &[u8],
    world: bool,
    map_width_km: f64,
) -> HierarchicalNetworkResult {
    civ_iterative_network_with(places, passes, gw, gh, sea, field, flow, river_order, biome, water_bodies, world, map_width_km, false)
}

/// [`civ_iterative_network`] with Ruling FI item 2's crossing rule passed to
/// every build ([`civ_hierarchical_network_topology_with`]); `map_crossings`
/// false is the reference by control flow.
#[allow(clippy::too_many_arguments)]
pub fn civ_iterative_network_with(
    places: &mut [SettlementPlacement],
    passes: usize,
    gw: usize,
    gh: usize,
    sea: f64,
    field: &[f32],
    flow: &[f32],
    river_order: &[i16],
    biome: &[u8],
    water_bodies: &[u8],
    world: bool,
    map_width_km: f64,
    map_crossings: bool,
) -> HierarchicalNetworkResult {
    let passes = passes.max(1);
    let mut pass = 0;
    loop {
        let net = civ_hierarchical_network_topology_with(
            places, gw, gh, sea, field, flow, river_order, biome, water_bodies, world, map_width_km, map_crossings,
        );
        pass += 1;
        if pass == passes {
            return net;
        }
        let btw = civ_network_betweenness(places.len(), &civ_network_way_pairs(&net));
        civ_centrality_tier_feedback(places, &btw);
    }
}

// ===================== Milestone 10: territory assignment =====================
//
// `PHASE2_SCOPE.md` milestone 10 / `DECISIONS.md` §7b. The reference has NO
// algorithmic territory generation at all -- ownership is set only by
// hand-painting with a brush tool, or restored from a save file
// (`_civGenerateProvinces` partitions an ALREADY-painted raster; nothing
// computes one programmatically). This is genuinely new design, not a port,
// under §7a's "principled equivalence" latitude -- there is no JS behaviour
// to diff against, only academic grounding to build from and a visual-
// plausibility standard to verify against (§7b).
//
// Owner-decided algorithm (§7b): cost-distance Voronoi from capitals,
// weighted by capital population -- not straight-line Voronoi (ignores
// terrain, reads as artificial) and not simulated historical expansion
// (real complexity a v1 doesn't need, deferred not rejected). Grounded in
// multiplicatively-weighted Voronoi diagrams (size-weighted spatial
// competition, standard computational geometry) and Christaller's central
// place theory (1933, already cited in `PROVENANCE.md` for the
// civilisation layer -- "settlement hierarchy projects influence
// proportional to size," applied here to territory instead of trade
// catchment).

/// The population scale at which the weight function's `ln` term
/// contributes exactly `ln(2) ≈ 0.69` (i.e. `w(pop_ref) ≈ 1.69`) --
/// `civ_base_pop_for_kind(SettlementKind::Capital)`'s own value (15000),
/// not an arbitrary number. A capital's real population after suitability/
/// RNG variance (`name_and_populate_settlements`: `base*(0.7+suit*0.8)*
/// (0.8+rng*0.4)`) ranges roughly 8,400-27,000, so anchoring `pop_ref` at
/// the base value keeps the weight spread well-behaved across that real
/// range (`w` from ~1.41 at the low end to ~2.10 at the high end) rather
/// than saturating or barely moving.
const TERRITORY_POP_REF: f64 = 15000.0;

/// Weight function `w(pop) = 1 + ln(1 + pop/pop_ref)` (§7b's own suggested
/// form) -- monotonic, `w(0) = 1` (no advantage over an empty capital),
/// grows without bound but slowly (logarithmic), so no single very-large
/// capital can swallow the whole map's effective distance scale.
pub(crate) fn territory_weight(pop: u32) -> f64 {
    1.0 + js_log(1.0 + pop as f64 / TERRITORY_POP_REF)
}

/// Cost-distance Voronoi territory assignment (§7b). For every CAPITAL
/// among `settlements` (non-capital settlements don't project territory of
/// their own -- they belong to whichever capital's zone they fall inside),
/// runs `road_dijkstra` from that capital's cell over `cost` (the same
/// `build_travel_cost` field the road network itself uses -- one real
/// terrain-cost metric, not a second one invented for this). Each cell's
/// *effective* distance to a capital is its raw cost-distance divided by
/// that capital's `territory_weight` -- a more populous capital reaches
/// farther for the same terrain cost. Each land cell's owner is the
/// FACTION of whichever capital reaches it at the lowest effective
/// distance; a multi-capital faction's territory is therefore the union of
/// every one of its capitals' zones, since each capital competes
/// independently and the winning capital's faction id is what's recorded.
///
/// Cells `road_dijkstra` never reaches (`dist == INFINITY`) stay unowned
/// (faction `0`) -- this includes water (impassable in `build_travel_cost`)
/// and any landmass no capital's Dijkstra tree ever connects to, with no
/// separate sea-level check needed: unreachability under the real cost
/// field already IS the water-impassable convention, the same mechanism
/// `build_road_network` already relies on.
///
/// No JS reference to golden-verify against (§7b) -- verified by the tests
/// below (a capital's own cell is always self-owned; a higher-population
/// capital claims strictly more territory than an equidistant lower-
/// population rival; unowned cells are exactly the unreachable ones) and by
/// visual inspection on real generated worlds, per §7a/§7b's stated
/// standard.
pub fn assign_territory(
    settlements: &[NamedSettlement],
    cost: &[f32],
    gw: usize,
    gh: usize,
    world: bool,
) -> Vec<i32> {
    territory_sweep(settlements, cost, gw, gh, world, false).owner
}

/// [`assign_territory`] with a per-step cost (`road_dijkstra`'s `edge_cost`)
/// in place of the default `len * (cost_i + cost_j) / 2`: Ruling GO's river
/// term ([`border_terrain::Friction::edge`]), which a per-cell cost cannot
/// express because a river is cheap along and dear across. `cost` still
/// carries the per-cell field the closure reads through its own copy; it is
/// passed so the sweep's shape is unchanged. Same sweep, same merge order.
pub fn assign_territory_with_edges(
    settlements: &[NamedSettlement],
    cost: &[f32],
    gw: usize,
    gh: usize,
    world: bool,
    edge: &(dyn Fn(usize, usize, isize, isize) -> f64 + Sync),
) -> Vec<i32> {
    territory_sweep_batched(settlements, cost, gw, gh, world, false, territory_dijkstra_batch(gw * gh), Some(edge)).owner
}

/// [`territory_sweep`]'s raw per-cell output, before it is turned into the
/// public [`TerritoryInfluence`]. `rival_effective`/`rival` are empty
/// unless the sweep was asked for them.
struct TerritorySweep {
    owner: Vec<i32>,
    best_effective: Vec<f64>,
    rival_effective: Vec<f64>,
    rival: Vec<i32>,
}

/// Transient memory [`territory_sweep`] may spend on capitals' distance
/// grids at once (`f32`, `4 * gw * gh` bytes each). A labelled judgement,
/// not a measurement: 64 MiB lets six 2048 x 1311 grids (10.7 MB each, the
/// New World default) run side by side, while a 4096^2 grid (67 MB) or the
/// 8192^2 ceiling (268 MB) gets a batch of one -- exactly the memory the
/// one-capital-at-a-time loop used, so the large grids `MEMORY_OPTIMIZATION_SCOPE.md`
/// guards cost nothing extra. The batch size cannot move `owner`; see the
/// loop.
const TERRITORY_DIST_BUDGET_BYTES: usize = 64 << 20;

/// How many capitals' Dijkstras [`territory_sweep`] runs at once: the
/// [`TERRITORY_DIST_BUDGET_BYTES`] budget over one grid's bytes, at most the
/// rayon pool's thread count, never below one.
fn territory_dijkstra_batch(n_cells: usize) -> usize {
    (TERRITORY_DIST_BUDGET_BYTES / (4 * n_cells.max(1))).clamp(1, rayon::current_num_threads().max(1))
}

/// The one cost-distance Voronoi sweep both [`assign_territory`] and
/// [`territory_influence`] run — written once so the two cannot drift into
/// disagreeing about who owns a cell.
///
/// **`want_rival` is a memory switch, not a behaviour switch.** With it
/// `false` the loop body is character-for-character what `assign_territory`
/// ran before this function existed, and allocates exactly what it
/// allocated (`owner` + `best_effective`); the two extra grids the runner-up
/// needs are `Vec::new()`. That matters because this is the *generation*
/// path: at this port's 8192² ceiling an `f64` grid is 537 MB, so making
/// every `generate()` carry two of them to serve a debug layer nobody may
/// open would be exactly the uncosted retention `MEMORY_OPTIMIZATION_SCOPE.md`
/// exists to prevent.
///
/// **Why the running runner-up is exact, in one pass.** The invariant is
/// `rival_effective >= best_effective` at every cell after every capital:
/// `rival_effective` is only ever written either from the *outgoing*
/// `best_effective` at a change of owning faction (and the incoming
/// `best_effective` is strictly smaller, by the branch's own test) or from
/// an `effective` that already lost the `< *be` test. So when a capital of
/// a new faction takes a cell, the value dropped (the old runner-up) is
/// always `>=` the value kept (the old winner), and the old winner belongs
/// to a faction that is by construction not the new owner's. Every
/// already-seen non-owner candidate is therefore `>= ` the kept value, which
/// makes the kept value the true minimum over non-owner factions — no
/// second pass, and no per-cell list of every faction's distance.
fn territory_sweep(
    settlements: &[NamedSettlement],
    cost: &[f32],
    gw: usize,
    gh: usize,
    world: bool,
    want_rival: bool,
) -> TerritorySweep {
    territory_sweep_batched(settlements, cost, gw, gh, world, want_rival, territory_dijkstra_batch(gw * gh), None)
}

/// [`territory_sweep`] with the Dijkstra batch size as an argument, so
/// `territory_batch_size_moves_no_owner` can prove the batch moves nothing.
/// `batch` must be at least 1. `edge` is `road_dijkstra`'s optional per-step
/// cost; `None` (every caller but [`assign_territory_with_edges`]) is the
/// sweep as it always ran.
#[allow(clippy::too_many_arguments)]
fn territory_sweep_batched(
    settlements: &[NamedSettlement],
    cost: &[f32],
    gw: usize,
    gh: usize,
    world: bool,
    want_rival: bool,
    batch: usize,
    edge: Option<&(dyn Fn(usize, usize, isize, isize) -> f64 + Sync)>,
) -> TerritorySweep {
    let n = gw * gh;
    let mut owner = vec![0i32; n];
    let mut best_effective = vec![f64::INFINITY; n];
    let mut rival_effective = if want_rival { vec![f64::INFINITY; n] } else { Vec::new() };
    let mut rival = if want_rival { vec![0i32; n] } else { Vec::new() };
    // Each capital's Dijkstra depends only on `cost` and its own seat, so a
    // batch of them runs side by side (2026-11-15, `PERFORMANCE_BENCHMARKS.md`
    // §12.6); the merge below still takes them one at a time in settlement
    // order, which is the order the running per-cell min must compare them
    // in. Every traversal is the same sequential one, so `owner` is
    // bit-identical to the one-capital-at-a-time loop. The batch is bounded
    // by [`TERRITORY_DIST_BUDGET_BYTES`] so a large grid keeps today's
    // memory (one distance grid at a time at 8192^2).
    let capitals: Vec<&NamedSettlement> = settlements.iter().filter(|s| s.placement.capital).collect();
    for chunk in capitals.chunks(batch) {
        // R7: this sweep only ever read `dist`; `want_prev: false` stops the
        // `4 * gw * gh` predecessor grid being built and dropped per capital.
        let dists: Vec<Vec<f32>> = chunk
            .par_iter()
            .map(|s| road_dijkstra(cost, gw, gh, s.placement.x, s.placement.y, world, edge, false).0)
            .collect();
        for (s, dist) in chunk.iter().zip(dists) {
            let weight = territory_weight(s.pop);
            // One capital's Dijkstra pass at a time, same order as before
            // (needed: the running per-cell min IS meant to compare across
            // capitals in this order) -- but within one capital's own pass,
            // each cell's compare-and-maybe-update is independent of every
            // other cell, safe to parallelize.
            if want_rival {
                let fid = s.placement.faction;
                owner
                    .par_iter_mut()
                    .zip(best_effective.par_iter_mut())
                    .zip(rival_effective.par_iter_mut().zip(rival.par_iter_mut()))
                    .enumerate()
                    .for_each(|(i, ((o, be), (re, rf)))| {
                        if dist[i].is_infinite() {
                            return;
                        }
                        let effective = dist[i] as f64 / weight;
                        if effective < *be {
                            // The outgoing winner becomes the runner-up, but
                            // only when it was a *different* faction's and was
                            // real: `*be` is `INFINITY` and `*o` is `0`
                            // (Unclaimed) until some capital reaches this cell
                            // at all, and recording that as a claim would make
                            // every first-touched cell read as contested with
                            // nobody.
                            if fid != *o && be.is_finite() {
                                *re = *be;
                                *rf = *o;
                            }
                            *be = effective;
                            *o = fid;
                        } else if fid != *o && effective < *re {
                            *re = effective;
                            *rf = fid;
                        }
                    });
            } else {
                owner
                    .par_iter_mut()
                    .zip(best_effective.par_iter_mut())
                    .enumerate()
                    .for_each(|(i, (o, be))| {
                        if dist[i].is_infinite() {
                            return;
                        }
                        let effective = dist[i] as f64 / weight;
                        if effective < *be {
                            *be = effective;
                            *o = s.placement.faction;
                        }
                    });
            }
        }
    }
    TerritorySweep { owner, best_effective, rival_effective, rival }
}

/// Territory as three separate quantities rather than one owner id
/// (`GUI_GAP_REGISTER.md` **CV-23**: "borders, claims and influence as
/// separate quantities"). Every field is `gw * gh` long and indexed the
/// same way [`assign_territory`]'s output is.
///
/// **Not resident anywhere.** Sixteen bytes per cell just for these four
/// fields is 1.07 GB at this port's 8192² ceiling — and the sweep that
/// produces them peaks higher still (53 B/cell all told; the
/// `civ_territory_influence` `#[func]` in `cartalith-godot` itemises it).
/// So nothing holds one of these: it is built when a caller asks, read, and
/// dropped — the same on-demand shape `cartalith-godot`'s
/// `wildlife_regions` already uses, and the reason `CivData` keeps only
/// `assign_territory`'s `i32` owner grid.
#[derive(Debug, Clone)]
pub struct TerritoryInfluence {
    /// Exactly [`assign_territory`]'s output — the *border* quantity. `0`
    /// is unowned (water, or unreachable from any capital).
    pub owner: Vec<i32>,
    /// The *claim* quantity: which other faction comes closest to taking
    /// this cell, in effective cost-distance. `0` when no capital of any
    /// other faction reaches the cell at all (an isolated landmass, or a
    /// world with one faction), which is not the same as "contested with
    /// Unclaimed" — nothing is.
    pub rival: Vec<i32>,
    /// The *influence* quantity, and the one this port already computed and
    /// threw away: the winning capital's cost-distance to this cell divided
    /// by its own [`territory_weight`]. Low near a big capital, high at the
    /// far edge of its reach. `f32::INFINITY` where nothing reaches.
    pub influence: Vec<f32>,
    /// `influence / rival_influence`, in `0.0..=1.0`. `1.0` is a cell the
    /// winner and the runner-up reach at exactly the same effective cost —
    /// the frontier itself; `0.0` is an uncontested cell (a capital's own
    /// site, unowned water, or land no rival faction can reach).
    ///
    /// **The contested band is naturally wider far from either capital, and
    /// that is the model talking, not an artefact.** One step in from a
    /// border the winner's distance is `d` and the rival's is about
    /// `d + 2·step`, so the ratio is `d/(d+2·step)` — near `1` when `d` is
    /// large and well under `1` when the border runs close to a capital. A
    /// frontier between two distant centres genuinely is more evenly
    /// balanced than one drawn at a capital's gate.
    pub contested: Vec<f32>,
}

/// Builds [`TerritoryInfluence`] from the same inputs [`assign_territory`]
/// takes, running the same single sweep (one `road_dijkstra` per capital)
/// and keeping the runner-up it already had to compute past.
///
/// `owner` is guaranteed identical to `assign_territory`'s for the same
/// arguments — they are one function (`territory_sweep`), and
/// `influence_owner_matches_assign_territory` pins it.
///
/// No JS reference to golden-verify against: the reference has no
/// algorithmic territory generation at all (see [`assign_territory`]'s own
/// doc comment and `DECISIONS.md` §7b), so this is new design under §7a's
/// principled-equivalence latitude, verified by the tests below.
pub fn territory_influence(
    settlements: &[NamedSettlement],
    cost: &[f32],
    gw: usize,
    gh: usize,
    world: bool,
) -> TerritoryInfluence {
    let sweep = territory_sweep(settlements, cost, gw, gh, world, true);
    let TerritorySweep { owner, best_effective, rival_effective, rival } = sweep;
    let influence: Vec<f32> = best_effective.iter().map(|&d| d as f32).collect();
    // `be`/`re` are both non-negative and `re >= be` (see `territory_sweep`),
    // so the only shapes reaching here are a finite ratio in `0..=1`,
    // `INFINITY` in either slot, and the `0/0` two capitals of different
    // factions standing on one cell would produce. `be` infinite means
    // nothing reached the cell; `re` infinite means nobody contests it;
    // both are `0.0`. `0/0` is a perfect tie, so `1.0`. Written as explicit
    // tests rather than as a division that would hand `inf/inf` and `0/0`
    // straight to the raster as NaN -- a NaN here would clamp to whatever
    // the colour ramp's own comparison happened to do with it, which is the
    // one thing this project's NaN rule exists to stop.
    let contested: Vec<f32> = best_effective
        .iter()
        .zip(rival_effective.iter())
        .map(|(&be, &re)| {
            if !be.is_finite() || !re.is_finite() {
                0.0
            } else if re == 0.0 {
                1.0
            } else {
                (be / re) as f32
            }
        })
        .collect();
    TerritoryInfluence { owner, rival, influence, contested }
}

/// A province: an auto-subdivided sub-region of one faction's territory,
/// seeded from that faction's own city-tier-and-up settlements (reference
/// `_civGenerateProvinces`, line ~14945, v1.10: "auto-subdivide every
/// faction's territory into provinces, one per city-tier+ ... settlement
/// belonging to that faction"). `civ_generate_provinces`'s per-cell output
/// is `0` for "no province" (matches the reference's own `Uint16Array`
/// default) or this struct's own 1-indexed `id`.
#[derive(Debug, Clone)]
pub struct Province {
    pub id: i32,
    pub faction: i32,
    pub name: String,
    /// Stands in for the reference's `capitalTid` (`_civAssignTid`,
    /// reference line 20564) -- a lazy JS-object-identity counter used for
    /// cross-session save/undo tracking. This port does have its own
    /// persistent-identity equivalent (`NamedSettlement::tid`, assigned at
    /// the `cartalith-godot` boundary by `timeline::civ_assign_tid` and
    /// stable across timeline snapshots -- see that field's own doc
    /// comment), so "no persistent identity to track" is not the reason
    /// this field is an index rather than a `tid`. It is an index into the
    /// `settlements` slice passed to `civ_generate_provinces` because that
    /// slice, and its indices, are what every caller in this same pass
    /// already has in hand; a `tid` would still resolve to that same
    /// settlement.
    pub capital_settlement_index: usize,
}

/// Auto-subdivides every faction's territory into provinces, one per
/// city-tier-and-up settlement belonging to that faction (reference
/// `_civGenerateProvinces`, line 14945 -- see `Province`'s own doc comment
/// for the v1.10 changelog quote). A settlement-seeded Voronoi partition
/// restricted to cells the seed's OWN faction already owns (nearest
/// same-faction seed wins; never crosses a territory boundary, exactly the
/// reference's own `if(s.fid!==fid) continue`). A faction with no city+
/// settlement falls back to its single highest-population settlement, so
/// any faction that owns territory gets at least one named province. A
/// faction that owns territory but placed zero settlements at all (a real,
/// if rare, edge case) gets none -- those cells stay province `0`, exactly
/// matching the reference's own `civProvince[i]` default (it too only ever
/// writes cells reachable from a same-faction seed).
///
/// The reference's rank>=3 seed filter (`CIV_SETTLEMENT_CLASSES`: city=3,
/// capital=4, metropolis=5, university=3, industrial=3) reduces cleanly to
/// "Metropolis, Capital or City" under this port's own six-tier
/// `SettlementKind` (`Metropolis`=5, `Capital`=4, `City`=3, `Town`=2,
/// `Village`=1, `Hamlet`=0 -- the exact same numeric ranks the reference
/// assigns those six tiers). University/industrial were never ported into
/// `SettlementKind` (`PHASE2_SCOPE.md`), so there is nothing else rank>=3
/// could mean here -- not an approximation of the reference's filter, the
/// same filter with tiers this port never built removed from the input
/// domain entirely.
///
/// `territory` must be `assign_territory`'s own per-cell output (Phase 2
/// milestone 10, `DECISIONS.md` §7b). §7b's own 2026-08-19 correction notice
/// found that the reference is *not* algorithm-free here after all --
/// `_civAutoPolity` (reference line 20665) writes `civTerritory` with a
/// multi-source cost-distance flood fill from every settlement -- but the
/// owner's resolution the same day kept this port's capital-seeded,
/// population-weighted design as the only mode, un-reconciled against
/// `_civAutoPolity`. So `assign_territory`'s output is still the only input
/// this function is given, by decision rather than because no algorithmic
/// reference exists. The shapes match exactly: `Vec<i32>`/`Uint8Array`
/// per-cell faction id, `0` = unowned in both.
///
/// Faction iteration order (`BTreeMap`, ascending) is this port's own
/// choice, not a match to the reference's JS `Map` insertion order -- a
/// golden comparison would need to normalise that first. Province
/// *numbering* is not, itself, cosmetic: `Province::id` is the identity
/// `cartalith-vault` links entities by (`cartalith-vault/src/links.rs`,
/// `EntityKind::Province`), so which integer a province gets is real,
/// externally-referenced state, even though it is reassigned by every
/// `civ_recompute()` (that table says so directly) and carries no meaning
/// across factions. Within one faction, seed order follows settlement-list
/// encounter order, matching the reference's own `arr.push` order.
///
/// Unlike territory, the *province* step has a literal, deterministic JS
/// reference to golden-verify against -- `_civGenerateProvinces` itself
/// (reference line 14945, quoted at the top of `Province`'s own doc
/// comment) reads `civTerritory` and `state.places` with no RNG and no live
/// DOM state, so nothing here rules out a golden test; none has been
/// written yet. Verified instead, for now, by the tests below: every owned
/// cell's province
/// belongs to that cell's own faction; provinces partition their parent
/// territory with no gaps; multi-seed and single-fallback-seed cases are
/// both exercised; a faction with territory but no settlements stays
/// province-0.
pub fn civ_generate_provinces(
    settlements: &[NamedSettlement],
    territory: &[i32],
    gw: usize,
    gh: usize,
) -> (Vec<i32>, Vec<Province>) {
    /// A province seed: a cell, the province it starts and the faction it belongs
    /// to. Local to `civ_generate_provinces`.
    struct Seed {
        x: usize,
        y: usize,
        province: i32,
        faction: i32,
    }

    let mut by_faction: BTreeMap<i32, Vec<usize>> = BTreeMap::new();
    for (idx, s) in settlements.iter().enumerate() {
        if s.placement.faction == 0 {
            continue;
        }
        by_faction.entry(s.placement.faction).or_default().push(idx);
    }

    let mut provinces = Vec::new();
    let mut seeds = Vec::new();
    for (fid, indices) in &by_faction {
        let mut seed_indices: Vec<usize> = indices
            .iter()
            .copied()
            .filter(|&i| {
                matches!(
                    settlements[i].placement.kind,
                    SettlementKind::Metropolis | SettlementKind::Capital | SettlementKind::City
                )
            })
            .collect();
        if seed_indices.is_empty() {
            // Fallback: single highest-population settlement of this faction
            // (reference: `arr.reduce((a,b)=>(b.p.pop||0)>(a.p.pop||0)?b:a)`).
            // Tie-break differs on an exact population tie: the JS `reduce`
            // keeps the FIRST equally-highest element (its condition is
            // strictly `>`, so a tie leaves the accumulator `a` unchanged);
            // `Iterator::max_by_key` returns the LAST one. Untested and
            // unreconciled -- no golden fixture reaches this tie today.
            if let Some(&best) = indices.iter().max_by_key(|&&i| settlements[i].pop) {
                seed_indices.push(best);
            }
        }
        for idx in seed_indices {
            let province_id = provinces.len() as i32 + 1; // 1-indexed, 0 = "no province"
            let s = &settlements[idx];
            provinces.push(Province {
                id: province_id,
                faction: *fid,
                name: format!("{} Province", s.name),
                capital_settlement_index: idx,
            });
            seeds.push(Seed {
                x: s.placement.x,
                y: s.placement.y,
                province: province_id,
                faction: *fid,
            });
        }
    }

    let mut province = vec![0i32; gw * gh];
    if !seeds.is_empty() {
        // Per-cell independent nearest-same-faction-seed lookup -- identical
        // parallelization shape to `assign_territory`'s own per-cell compare
        // above (each cell reads only the shared, already-computed `territory`
        // and `seeds`, writes only its own output cell).
        province.par_iter_mut().enumerate().for_each(|(i, p)| {
            let fid = territory[i];
            if fid == 0 {
                return;
            }
            let x = (i % gw) as i64;
            let y = (i / gw) as i64;
            let mut best = 0i32;
            let mut best_dist = i64::MAX;
            for seed in &seeds {
                if seed.faction != fid {
                    continue;
                }
                let dx = seed.x as i64 - x;
                let dy = seed.y as i64 - y;
                let d = dx * dx + dy * dy;
                if d < best_dist {
                    best_dist = d;
                    best = seed.province;
                }
            }
            *p = best;
        });
    }

    (province, provinces)
}

// ===================== Phase 2 milestone 15: village seeding =====================
//
// `_civSeedVillages` (reference line ~25164): an additive, full-map-coverage pass that
// seeds hamlet-tier villages after routing is finished, gated by a SOFT accept probability
// (`_civVillageAcceptProb`) blending suitability with road proximity (`_civRoadProximityQuery`)
// rather than a hard cutoff. `PHASE2_SCOPE.md` milestone 15 -- confirmed reachable independent
// of milestones 13/14 (sea routes, corridor consolidation/smoothing): this needs road-proximity
// *distance* only, which milestone 12's raw, unsmoothed `civ_hierarchical_network_topology`
// edges already provide.

/// `VILLAGE_SPACING_KM` (reference line 6232) -- `MARKET_TOWN_SPACING_KM`
/// from the same line belongs to an unported pass, not needed here.
pub const VILLAGE_SPACING_KM: f64 = 10.0;

/// `VILLAGE_SUIT_THRESH` (reference line 25120): the relaxed floor village
/// seeding uses -- lower than `SETTLE_SEED_THRESH` (0.42), the strict
/// base-settlement threshold. A HARD floor: road proximity can raise a
/// candidate's acceptance odds but never lets it exist below this
/// suitability at all.
pub const VILLAGE_SUIT_THRESH: f64 = 0.32;

/// `_CIV_VILLAGE_CAP` (reference line 6445): upper bound on villages added
/// per auto-populate run.
pub const CIV_VILLAGE_CAP: usize = 200;

/// `suppressionRadiusCells` (reference line 6233): a spacing in km,
/// converted to grid cells via this world's own km-per-cell ratio, floored
/// at 4 cells so a tiny map width never collapses the spacing to nothing.
fn suppression_radius_cells(spacing_km: f64, gw: usize, map_width_km: f64) -> f64 {
    let cell_km = map_width_km / gw as f64;
    (spacing_km / cell_km).round().max(4.0)
}

/// `_civVillageAcceptProb` (reference line 25159): the soft accept-
/// probability formula, factored out for direct unit testing exactly as
/// the reference itself factors it out ("Pure: ... directly unit-testable
/// in isolation from a generated world"). `road_prob` decays smoothly from
/// 1 at the road; `suit_prob` ramps 0->1 between the floor and the strict
/// threshold; the two combine via `max` so either alone can qualify a
/// candidate -- road proximity can only ever RAISE a candidate's odds,
/// never lower it below what suitability alone earns.
pub fn civ_village_accept_prob(
    road_dist: f64,
    suit_score: f64,
    road_falloff: f64,
    suit_lo: f64,
    suit_hi: f64,
) -> f64 {
    let road_prob = js_exp(-road_dist / road_falloff);
    let suit_prob = ((suit_score - suit_lo) / (suit_hi - suit_lo)).clamp(0.0, 1.0);
    road_prob.max(suit_prob)
}

/// `_civRoadProximityQuery` (reference line 25127), adapted for milestone
/// 12's raw per-cell topology rather than the reference's own coarser,
/// already-full-grid polyline `ways` (`.pts`, sampled every ~2 cells along
/// straight segments). `HierarchicalNetworkResult.edges`' `path` indices
/// live in the DOWNSAMPLED routing grid (`routing_rw` wide, scaled by
/// `routing_sc`) `civ_hierarchical_network_topology` builds internally --
/// converted back to full-grid coordinates here via the same
/// `(cx+0.5)/sc` mapping `buildRoadsOp` itself uses to turn a routing-grid
/// path back into world coordinates. Deliberate simplification: milestone
/// 12's raw path is already one point per routing-grid cell traversed by
/// Dijkstra, denser than the reference's own 2-cell segment sampling needs
/// to be, so every path cell is inserted directly, no segment
/// interpolation required.
struct RoadProximityIndex {
    buckets: Vec<Vec<(f64, f64)>>,
    bw: usize,
    bh: usize,
    cell: f64,
    any: bool,
}

impl RoadProximityIndex {
    /// Buckets every cell of every road path into a `cell`-sized grid over the
    /// `gw` x `gh` map, converting each routing-grid cell back to full-resolution
    /// coordinates through `(c + 0.5) / routing_sc`. `any` records whether a single
    /// point was indexed, so `nearest_dist` can answer infinity for a map with no
    /// roads at all.
    fn build(
        edges: &[RoadEdge],
        routing_rw: usize,
        routing_sc: f64,
        gw: usize,
        gh: usize,
        cell: f64,
    ) -> Self {
        let bw = ((gw as f64 / cell).ceil() as usize).max(1);
        let bh = ((gh as f64 / cell).ceil() as usize).max(1);
        let mut buckets: Vec<Vec<(f64, f64)>> = vec![Vec::new(); bw * bh];
        let mut any = false;
        for e in edges {
            for &idx in &e.path {
                let cx = (idx % routing_rw) as f64;
                let cy = (idx / routing_rw) as f64;
                let fx = (cx + 0.5) / routing_sc;
                let fy = (cy + 0.5) / routing_sc;
                let bx = ((fx / cell) as isize).clamp(0, bw as isize - 1) as usize;
                let by = ((fy / cell) as isize).clamp(0, bh as isize - 1) as usize;
                buckets[by * bw + bx].push((fx, fy));
                any = true;
            }
        }
        Self {
            buckets,
            bw,
            bh,
            cell,
            any,
        }
    }

    /// `Infinity` when no road data exists at all (reference: `if(!any)
    /// return ()=>Infinity`), else the nearest indexed point within the
    /// query cell's 3x3 bucket neighbourhood, `Infinity` if that
    /// neighbourhood is empty too (reference's own coarse "soft bias"
    /// distance -- not an exact segment distance, not a full-grid
    /// fallback scan).
    fn nearest_dist(&self, x: f64, y: f64) -> f64 {
        if !self.any {
            return f64::INFINITY;
        }
        let bx = ((x / self.cell) as isize).clamp(0, self.bw as isize - 1);
        let by = ((y / self.cell) as isize).clamp(0, self.bh as isize - 1);
        let mut best = f64::INFINITY;
        for dy in -1isize..=1 {
            for dx in -1isize..=1 {
                let nx = bx + dx;
                let ny = by + dy;
                if nx < 0 || ny < 0 || nx as usize >= self.bw || ny as usize >= self.bh {
                    continue;
                }
                for &(qx, qy) in &self.buckets[ny as usize * self.bw + nx as usize] {
                    let d = js_hypot(qx - x, qy - y);
                    if d < best {
                        best = d;
                    }
                }
            }
        }
        best
    }
}

/// A hamlet-tier settlement added by `civ_seed_villages`, distinct from
/// `SettlementPlacement`/`NamedSettlement`: the reference's own added
/// object (`{x,y,name,kind:'hamlet',...,pop:0,traits:[],villageAddon:true}`)
/// carries no suitability score, no capital/coastal flags, and an
/// unconditional `pop:0` (never run through `name_and_populate_settlements`'s
/// suitability-scaled population formula) -- forcing it into
/// `SettlementPlacement`'s shape would invent fields the reference itself
/// never populates for a village.
#[derive(Debug, Clone, PartialEq)]
pub struct VillageSettlement {
    pub x: usize,
    pub y: usize,
    pub name: String,
    pub faction: i32,
}

/// `_civSeedVillages` (reference line 25164). `places` are the already
/// placed-and-named base settlements (milestone 8/9's real output);
/// `edges` is milestone 12's real raw road topology; `rng` MUST be the
/// same, continuing `Mulberry32` stream `name_and_populate_settlements_with_rng`
/// left off at -- passing a fresh `civ_name_rng()` here would desync every
/// village name and every soft-accept roll from the reference's real draw
/// order (reference: one `rng` closure threaded through the whole
/// `_civIterativeAutoWorld` flow, placement/naming then village seeding in
/// strict sequence). `suit` is the same settlement-suitability field
/// `find_settlement_seeds`/`place_settlements` already consumed.
/// `cultures` names each village in its faction's culture exactly as
/// [`name_and_populate_settlements_with_rng`] does (`&[]` = defaults).
#[allow(clippy::too_many_arguments)]
pub fn civ_seed_villages(
    places: &[NamedSettlement],
    edges: &[RoadEdge],
    routing_rw: usize,
    routing_sc: f64,
    rng: &mut cartalith_rng::Mulberry32,
    suit: &[f32],
    field: &[f32],
    water_bodies: &[u8],
    lake_fill: &[f32],
    gw: usize,
    gh: usize,
    sea: f64,
    map_width_km: f64,
    cultures: &[&str],
) -> Vec<VillageSettlement> {
    civ_seed_villages_on_rivers(
        places, edges, routing_rw, routing_sc, rng, suit, field, water_bodies, lake_fill, gw, gh, sea, map_width_km, cultures, None,
    )
}

/// [`civ_seed_villages`] with Ruling EX's river constraint (`civ.river_front`,
/// owner 2026-11-14). With `Some(r)` an accepted village with the map's river
/// within `r.reach` cells, but not on it, is moved onto the best-ranked cell on
/// it ([`civ_settle_on_river`]) that is dry and keeps the village spacing from
/// every settlement and village placed so far; the spacing bucket and the
/// nearest-faction choice then read the moved position.
///
/// The accept roll, the candidate order and the name draw all read the
/// candidate as found, so the `rng` stream is consumed exactly as without the
/// constraint. `None` is [`civ_seed_villages`] by control flow.
#[allow(clippy::too_many_arguments)]
pub fn civ_seed_villages_on_rivers(
    places: &[NamedSettlement],
    edges: &[RoadEdge],
    routing_rw: usize,
    routing_sc: f64,
    rng: &mut cartalith_rng::Mulberry32,
    suit: &[f32],
    field: &[f32],
    water_bodies: &[u8],
    lake_fill: &[f32],
    gw: usize,
    gh: usize,
    sea: f64,
    map_width_km: f64,
    cultures: &[&str],
    river: Option<RiverOn<'_>>,
) -> Vec<VillageSettlement> {
    let spacing = suppression_radius_cells(VILLAGE_SPACING_KM, gw, map_width_km);
    let spacing_sq = spacing * spacing;
    let cell = spacing.max(3.0);
    let bw = ((gw as f64 / cell).ceil() as usize).max(1);
    let bh = ((gh as f64 / cell).ceil() as usize).max(1);

    let bucket_of = |x: f64, y: f64| -> (usize, usize) {
        let bx = ((x / cell) as isize).clamp(0, bw as isize - 1) as usize;
        let by = ((y / cell) as isize).clamp(0, bh as isize - 1) as usize;
        (bx, by)
    };

    // Spacing-rejection bucket grid, seeded with every already-placed
    // settlement (reference: `for(const p of places) take(p.x,p.y)`).
    let mut reject_buckets: Vec<Vec<(f64, f64)>> = vec![Vec::new(); bw * bh];
    for p in places {
        let (bx, by) = bucket_of(p.placement.x as f64, p.placement.y as f64);
        reject_buckets[by * bw + bx].push((p.placement.x as f64, p.placement.y as f64));
    }
    let fits = |x: f64, y: f64, buckets: &[Vec<(f64, f64)>]| -> bool {
        let (bx, by) = bucket_of(x, y);
        for dy in -1isize..=1 {
            for dx in -1isize..=1 {
                let nx = bx as isize + dx;
                let ny = by as isize + dy;
                if nx < 0 || ny < 0 || nx as usize >= bw || ny as usize >= bh {
                    continue;
                }
                for &(qx, qy) in &buckets[ny as usize * bw + nx as usize] {
                    let ddx = qx - x;
                    let ddy = qy - y;
                    if ddx * ddx + ddy * ddy < spacing_sq {
                        return false;
                    }
                }
            }
        }
        true
    };

    // Same dry-land test `civ_snap_land`'s own `dry` closure uses --
    // belt-and-braces alongside `suit`'s own [field<sea]/[wb!=0] zeroing.
    let is_dry = |x: usize, y: usize| -> bool {
        let i = y * gw + x;
        (field[i] as f64) >= sea
            && water_bodies[i] == 0
            && !civ_lake_flooded(x, y, field, water_bodies, lake_fill, gw, gh)
    };

    let road_index = RoadProximityIndex::build(edges, routing_rw, routing_sc, gw, gh, cell);
    let road_falloff = spacing; // soft-decay scale reuses the spacing constant -- no new independent tunable
    let suit_lo = VILLAGE_SUIT_THRESH;
    let suit_hi = SETTLE_SEED_THRESH; // suitProb ramps 0->1 between the relaxed floor and the strict unconstrained threshold

    let cands = find_settlement_seeds(suit, gw, gh, VILLAGE_SUIT_THRESH, spacing); // dense mode's own full-map-coverage technique
    let mut added: Vec<VillageSettlement> = Vec::new();
    for c in cands {
        if added.len() >= CIV_VILLAGE_CAP {
            break;
        }
        let (cx, cy) = (c.x as f64, c.y as f64);
        if !fits(cx, cy, &reject_buckets) || !is_dry(c.x, c.y) {
            continue;
        }
        let accept_prob = civ_village_accept_prob(
            road_index.nearest_dist(cx, cy),
            c.score as f64,
            road_falloff,
            suit_lo,
            suit_hi,
        );
        if rng.next_f64() >= accept_prob {
            continue; // soft reject -- no hard road/no-road cutoff
        }
        // Ruling EX's river constraint: after the accept roll, so the stream is
        // the same; `None` keeps the candidate's own cell.
        let (vx, vy) = match river {
            Some(r) => civ_settle_on_river(c.x, c.y, r.on, suit, gw, gh, r.reach, |x, y| {
                is_dry(x, y) && fits(x as f64, y as f64, &reject_buckets)
            })
            .unwrap_or((c.x, c.y)),
            None => (c.x, c.y),
        };
        let (cx, cy) = (vx as f64, vy as f64);
        let mut faction = 1;
        let mut fd = f64::INFINITY;
        for p in places {
            let d =
                js_hypot(p.placement.x as f64 - cx, p.placement.y as f64 - cy);
            if d < fd {
                fd = d;
                faction = p.placement.faction;
            }
        }
        let name = name_style::settle_name_for_key(rng, cultures, faction);
        added.push(VillageSettlement {
            x: vx,
            y: vy,
            name,
            faction,
        });
        let (bx, by) = bucket_of(cx, cy);
        reject_buckets[by * bw + bx].push((cx, cy));
    }
    added
}

// ===================== Milestone 14: corridor consolidation + path smoothing =====================
//
// `PHASE2_SCOPE.md` milestone 14. Turns milestone 12's raw MST-family edges
// (`HierarchicalNetworkResult`) into the classified, named, Catmull-Rom-
// smoothed polylines that actually belong on a rendered map -- reference
// `_civHierarchicalNetwork`'s own consolidation tail (lines ~21670-21739),
// plus its helpers `rdpSimplify`/`catmullRomSample`/`_civSmoothPath`/
// `_civTerrainValidTest`/`_civNearestValidPt` (lines 8701/8790/21892/
// 21843/21872). NOT required for `civ_seed_villages` (milestone 15) --
// that only needs road-PROXIMITY distance, which raw unsmoothed edges
// already give via `RoadProximityIndex` -- required for anything that
// actually draws roads.
//
// `_civTerrainValidTest` is ported narrowed to exactly the one call shape
// this network ever uses: `_isValidLand=_civTerrainValidTest('land')`, no
// `opts` -- no sea-lane allowance (`laneCells` is always null on that
// path), so the general function collapses to "land iff not water"
// against the real water-body classification (milestone 2).

// `Math.round` (half toward +inf) and V8's compensated `Math.hypot`, both from
// `cartalith-jsmath`.
//
// The `js_hypot` note milestone D wrote is worth keeping, because it is the one
// place in the workspace where a fixture can tell V8's `Math.hypot` from
// Rust's: `_civSmoothPath` accumulates `km` in `f64` across dozens of segments
// with no rounding step anywhere, so a single ULP survives to the result. Case
// 1's unreachable land route comes out `610.6390435628962` with `f64::hypot`
// and `610.6390435628963` -- the reference's own value -- with this, and
// `tests/civ_it/golden_parity_civ_tools.rs::case1_land_and_water_negative_controls`
// enforces it.
//
// Applied to the path-smoothing chain (`civ_rdp_simplify`,
// `civ_catmull_rom_sample`, `civ_smooth_path`) and `civ_dijkstra_path`'s
// straight-line fallback -- every `Math.hypot` on the route-geometry path. The
// crate's other sites (slope gradients, wrap-aware leg lengths in the Journey
// Planner) followed on 2026-12-22, so that one seed gives one world on every
// device (Ruling LE); `cartalith-jsmath/tests/std_maths_ban.rs` keeps it so.
pub(crate) use cartalith_jsmath::{js_hypot, js_round};

/// `rdpSimplify` (reference line 8701): Ramer-Douglas-Peucker line
/// simplification, explicit-stack form matching the reference's own
/// (not recursion) -- though for this algorithm the final `keep` set is
/// independent of stack processing order, since each interval only ever
/// examines points strictly between its own fixed boundaries.
///
/// Public for the same reason [`civ_catmull_rom_sample`] is: `cartalith-godot`'s
/// `get_rivers()` runs a river's traced cells through this definition before
/// the spline, as `civ_smooth_path` does for a road.
pub fn civ_rdp_simplify(pts: &[(f64, f64)], eps: f64) -> Vec<(f64, f64)> {
    if pts.len() < 3 {
        return pts.to_vec();
    }
    let mut keep = vec![false; pts.len()];
    keep[0] = true;
    keep[pts.len() - 1] = true;
    let mut stack = vec![(0usize, pts.len() - 1)];
    while let Some((a, b)) = stack.pop() {
        if b - a < 2 {
            continue;
        }
        let (ax, ay) = pts[a];
        let (dx, dy) = (pts[b].0 - ax, pts[b].1 - ay);
        let l2 = dx * dx + dy * dy;
        let mut worst = usize::MAX;
        let mut wd = -1.0f64;
        for (i, &(px, py)) in pts.iter().enumerate().take(b).skip(a + 1) {
            let d = if l2 < 1e-12 {
                js_hypot(px - ax, py - ay)
            } else {
                (dx * (py - ay) - dy * (px - ax)).abs() / l2.sqrt()
            };
            if d > wd {
                wd = d;
                worst = i;
            }
        }
        if wd > eps {
            keep[worst] = true;
            stack.push((a, worst));
            stack.push((worst, b));
        }
    }
    pts.iter()
        .zip(keep.iter())
        .filter(|&(_, &k)| k)
        .map(|(&p, _)| p)
        .collect()
}

/// `catmullRomSample` (reference line 8790): chord-length-parameterized
/// Catmull-Rom evaluation via repeated linear interpolation (Barry &
/// Goldman), synthetic reflected phantom endpoints, sampled at
/// ~`step`-pixel intervals per segment.
///
/// Public because `cartalith-godot`'s `get_roads()`, `get_sea_routes()` and
/// `route_get()` re-sample the *same* curve through the *same* control
/// points at render density (see `get_roads()`' own doc comment, and
/// `WAY_RENDER_STEP_CELLS`). That is a refinement of this curve, not a
/// second smoothing algorithm, so it must be this definition and not a copy
/// of it.
///
/// # Repeated control points are collapsed first
///
/// The reference does not do this, and that is a latent NaN in the
/// reference: each segment is parameterised by `sqrt(chord)` and the Barry-
/// Goldman evaluation then *divides* by all three knot intervals, while
/// only the middle one (`t2 - t1`) is guarded. Two equal consecutive
/// control points make `t1 - t0` or `t3 - t2` exactly zero in a
/// neighbouring window, so `lerp` computes `0 * (x / 0)` and every point of
/// that segment comes out NaN.
///
/// It is unreachable from `civ_smooth_path`, the reference's only caller,
/// because that splines `civ_rdp_simplify`'s output and RDP always drops a
/// duplicate (its deviation from the chord is exactly zero). The port has
/// callers the reference does not: `get_roads()` and friends re-sample
/// `_civSmoothPath`'s *rounded* output, where two successive samples landing
/// in the same cell is routine — `golden_parity_sea_routes.rs` records two
/// case-1 routes carrying `km: 0` for precisely that reason. Measuring the
/// real sea lanes returned `chord mean -nan`, which is what found this.
///
/// Collapsing is parity-neutral rather than a deviation: for any input with
/// no repeated consecutive point `dedup` is the identity, and *every* input
/// that has one produces either NaN (runs of 3+) or an empty result (a
/// 2-point run, via the existing `t2 - t1` skip, which the `< 2` check below
/// reproduces exactly). No fixture can tell the two versions apart.
pub fn civ_catmull_rom_sample(pts: &[(f64, f64)], step: f64) -> Vec<(f64, f64)> {
    if pts.len() < 2 {
        return pts.to_vec();
    }
    let deduped: Vec<(f64, f64)>;
    let pts = if pts.windows(2).any(|w| w[0] == w[1]) {
        deduped = {
            let mut v = pts.to_vec();
            v.dedup();
            v
        };
        if deduped.len() < 2 {
            // Every control point identical: the reference skips all
            // `n - 1` segments on `t2 - t1 < 1e-6` and returns nothing.
            return Vec::new();
        }
        deduped.as_slice()
    } else {
        pts
    };
    let n = pts.len();
    let mut p: Vec<(f64, f64)> = Vec::with_capacity(n + 2);
    p.push((2.0 * pts[0].0 - pts[1].0, 2.0 * pts[0].1 - pts[1].1));
    p.extend_from_slice(pts);
    p.push((
        2.0 * pts[n - 1].0 - pts[n - 2].0,
        2.0 * pts[n - 1].1 - pts[n - 2].1,
    ));

    let dist = |a: (f64, f64), b: (f64, f64)| js_hypot(b.0 - a.0, b.1 - a.1);
    let mut out = Vec::new();
    for s in 0..(n - 1) {
        let (p0, p1, p2, p3) = (p[s], p[s + 1], p[s + 2], p[s + 3]);
        let t0 = 0.0f64;
        let t1 = t0 + dist(p0, p1).sqrt();
        let t2 = t1 + dist(p1, p2).sqrt();
        let t3 = t2 + dist(p2, p3).sqrt();
        if t2 - t1 < 1e-6 {
            continue;
        }
        let seg_len = dist(p1, p2);
        let n_steps = ((seg_len / step).ceil() as i64).max(2) as usize;
        let add_pt = if s < n - 2 { n_steps } else { n_steps + 1 };
        for i in 0..add_pt {
            let t = t1 + (t2 - t1) * (i as f64) / (n_steps as f64);
            let lerp = |a: (f64, f64), b: (f64, f64), t: f64, t_a: f64, t_b: f64| {
                (
                    a.0 + (b.0 - a.0) * (t - t_a) / (t_b - t_a),
                    a.1 + (b.1 - a.1) * (t - t_a) / (t_b - t_a),
                )
            };
            let a1 = lerp(p0, p1, t, t0, t1);
            let a2 = lerp(p1, p2, t, t1, t2);
            let a3 = lerp(p2, p3, t, t2, t3);
            let b1 = lerp(a1, a2, t, t0, t2);
            let b2 = lerp(a2, a3, t, t1, t3);
            out.push(lerp(b1, b2, t, t1, t2));
        }
    }
    out
}

/// `_civTerrainValidTest` (reference line 21843): the ONE definition of
/// "what is passable" per routing mode, reused for the smoothing repair
/// pass and matching the cost grid that produced the path.
///
/// All four of the reference's real shapes, because milestone D's
/// `civ_dijkstra_path` needs the two this crate previously did not:
/// - `Ocean` -- `'ocean'`, `wb == 1`. Navigable ocean only, excluding
///   lakes (`== 2`): `_civMstRoutes`'s own comment on why -- inland seas
///   are separate unconnected bodies with no path to ocean ports, and
///   letting a sea route snap into one produced zero connectable pairs.
/// - `Water` -- `'water'`, `wb != 0`. Ocean OR lake; manual sea-lane ways
///   deliberately treat a lake as just as sailable as the sea.
/// - `Land(None)` -- `'land'` with no ferry exception, `wb == 0`.
/// - `Land(Some(lane_cells))` -- `'land'` with `opts.allowSeaLanes`
///   (v1.99). `civ_dijkstra_path`'s own land-mode cost grid is the ONLY
///   cost-grid builder that turns an `Infinity` water cell finite (a cell
///   on an existing sea-lane way becomes a traversable ferry crossing), so
///   its own repair pass must honour that same exception or it would
///   "fix" a legitimate ferry leg back onto dry land. Passing it anywhere
///   else would silently legalise a corner-cut through open water.
/// - `Unchecked` -- the reference's `undefined`: `'mixed'` routing has no
///   forbidden terrain to repair against and always omits the test.
#[derive(Clone, Copy)]
pub(crate) enum TerrainValid<'a> {
    Unchecked,
    Ocean,
    Water,
    Land(Option<&'a HashSet<usize>>),
}

impl TerrainValid<'_> {
    /// The reference's returned closure. `Unchecked` never reaches here
    /// (callers skip the repair entirely), and answers `true` if it does,
    /// so no point is ever moved.
    fn check(&self, x: f64, y: f64, gw: usize, gh: usize, water_bodies: &[u8]) -> bool {
        let xi = if x < 0.0 {
            0
        } else if x >= gw as f64 {
            gw - 1
        } else {
            js_round(x) as usize
        };
        let yi = if y < 0.0 {
            0
        } else if y >= gh as f64 {
            gh - 1
        } else {
            js_round(y) as usize
        };
        let i = yi * gw + xi;
        let wb = water_bodies[i];
        match self {
            TerrainValid::Unchecked => true,
            TerrainValid::Ocean => wb == 1,
            TerrainValid::Water => wb != 0,
            TerrainValid::Land(lanes) => {
                if wb == 0 {
                    return true;
                }
                let Some(lanes) = lanes else { return false };
                // Small fixed radius: quantisation between the way's own
                // rounded points and this test's rounding, not a search.
                for dy in -2i64..=2 {
                    for dx in -2i64..=2 {
                        let (nx, ny) = (xi as i64 + dx, yi as i64 + dy);
                        if nx < 0 || ny < 0 || nx >= gw as i64 || ny >= gh as i64 {
                            continue;
                        }
                        if lanes.contains(&(ny as usize * gw + nx as usize)) {
                            return true;
                        }
                    }
                }
                false
            }
        }
    }
}

/// `_civNearestValidPt` (reference line 21872): bounded expanding-box
/// search, re-scanning the whole box from scratch at each radius
/// (matching the reference's own -- redundant but correctness-preserving
/// -- structure) so the first match in row-major (dy outer, dx inner)
/// order is returned, not necessarily the Euclidean-nearest one.
fn civ_nearest_valid_pt(
    x: i64,
    y: i64,
    gw: usize,
    gh: usize,
    water_bodies: &[u8],
    max_r: i64,
    valid: &TerrainValid,
) -> (i64, i64) {
    for r in 1..=max_r {
        for dy in -r..=r {
            for dx in -r..=r {
                let (nx, ny) = (x + dx, y + dy);
                if nx < 0 || ny < 0 || nx >= gw as i64 || ny >= gh as i64 {
                    continue;
                }
                if valid.check(nx as f64, ny as f64, gw, gh, water_bodies) {
                    return (nx, ny);
                }
            }
        }
    }
    (x, y)
}

/// The output of `civ_smooth_path`: the sampled points, for each run after the
/// first, the index in `pts` where it starts (a wrap-seam break), and its length
/// in km.
struct SmoothedPath {
    pts: Vec<(f64, f64)>,
    brks: Vec<usize>,
    km: f64,
}

/// `_civSmoothPath` (reference line 21892): splits `raw` into runs at any
/// `|dx| > gw/2` jump (world-wrap seam), RDP-simplifies then Catmull-Rom
/// samples each run independently, repairs any resulting point that lands
/// off-terrain back onto valid ground, then restores the run's own
/// supplied full-precision endpoints (never moved by the repair pass).
/// `valid` is the reference's own `isValid(x,y)` closure argument, here a
/// `TerrainValid` mode (see its doc): land routes (milestone 14) repair
/// onto dry land, sea routes (milestone 13) onto navigable ocean, and
/// milestone D's `civ_dijkstra_path` adds `Water`, the sea-lane ferry
/// exception, and `Unchecked` (the reference's `undefined`, which skips
/// the repair pass entirely for `'mixed'` routing).
///
/// **Port divergences (DECISIONS.md 7p; Ruling CF item 4, 2026-10-12).**
/// Every returned point, sampled or a run's restored endpoint, lies in the grid
/// box `[0, gw - 1] x [0, gh - 1]`, the box `TerrainValid::check` and
/// `JpWorld::clamp_cell` read a point through. The km is the length of exactly
/// those on-map samples, and a route split at the world-wrap seam counts the
/// short step across the seam between its runs (the reference counts nothing
/// there). The returned line is those samples with each run's ends replaced by
/// its restored endpoints, so `km` matches the drawn line to within each
/// endpoint's half-cell rounding (`tests/civ_it/route_km_on_map.rs` holds that
/// bound) and never includes an off-map excursion. It must never return a
/// point off the map, and never sum km over an unclamped sample.
fn civ_smooth_path(
    raw: &[(f64, f64)],
    gw: usize,
    gh: usize,
    water_bodies: &[u8],
    map_width_km: f64,
    valid: &TerrainValid,
) -> Option<SmoothedPath> {
    if raw.is_empty() {
        return None;
    }
    let mut runs: Vec<Vec<(f64, f64)>> = Vec::new();
    let mut run: Vec<(f64, f64)> = vec![raw[0]];
    for &p in &raw[1..] {
        if (p.0 - run.last().unwrap().0).abs() > gw as f64 / 2.0 {
            if run.len() > 1 {
                runs.push(run);
            }
            run = Vec::new();
        }
        run.push(p);
    }
    if run.len() > 1 {
        runs.push(run);
    }
    if runs.is_empty() {
        return None;
    }

    let mut pts: Vec<(f64, f64)> = Vec::new();
    let mut brks: Vec<usize> = Vec::new();
    let mut km = 0.0f64;
    // The last on-map sample of the previous emitted run, for the seam step.
    let mut prev_run_tail: Option<(f64, f64)> = None;

    for r in &runs {
        let simplified = civ_rdp_simplify(r, 1.5);
        let smooth = civ_catmull_rom_sample(&simplified, 3.0);
        if smooth.len() < 2 {
            continue;
        }
        if !pts.is_empty() {
            brks.push(pts.len());
        }
        let run_start = pts.len();
        let mut prev: Option<(f64, f64)> = None;
        for &s in &smooth {
            // Each sample is rounded and repaired exactly as the reference
            // does, then CLAMPED into the grid before the km sum reads it: a
            // deliberate divergence from `_civSmoothPath` (v2.11 line 22397
            // rounds and stops), DECISIONS.md 7p; the clamp itself was the
            // found-bug row of 2026-10-11, and Ruling CF item 4 (2026-10-12)
            // moved it ahead of the km sum. The centripetal Catmull-Rom curve
            // overshoots its control points where a path turns hard (measured
            // 2026-10-12, unclamped: y from -23 to 51 on a flat 2048 x 24 map),
            // and a sample at the last routing row's centre, `gh - 0.5`, rounds
            // up to `gh`. The clamp comes AFTER the repair so the repair's
            // search (`civ_nearest_valid_pt`, which starts from the rounded
            // point) stays the reference's; `TerrainValid::check` already reads
            // an off-map point through this same box. In world mode x is
            // clamped rather than wrapped: a run never crosses the seam (it is
            // split at any `|dx| > gw / 2` above), so its points belong on its
            // own side.
            let mut p = (js_round(s.0), js_round(s.1));
            if !matches!(valid, TerrainValid::Unchecked)
                && !valid.check(p.0, p.1, gw, gh, water_bodies)
            {
                let (nx, ny) =
                    civ_nearest_valid_pt(p.0 as i64, p.1 as i64, gw, gh, water_bodies, 16, valid);
                p = (nx as f64, ny as f64);
            }
            let p = (p.0.clamp(0.0, gw as f64 - 1.0), p.1.clamp(0.0, gh as f64 - 1.0));
            match prev {
                // Within a run: the reference's own step, now over on-map
                // points (Ruling CF item 4: an off-map excursion the returned
                // line does not draw is no longer counted).
                // `* map_width_km / gw` in the reference's order: a
                // precomputed `map_width_km / gw` moves km by one ULP
                // (measured 2026-10-12 on case 0's land route).
                Some(q) => km += js_hypot(p.0 - q.0, p.1 - q.1) * map_width_km / gw as f64,
                // A run's first sample after a seam break: the reference adds
                // nothing here (its `if(k > 0)`), because its raw step would be
                // the whole map width. The route does travel from the previous
                // run's last sample across the seam to this one, so the port
                // adds that step measured the short way round, `min(|dx|,
                // gw - |dx|)` -- the planner's own wrap-aware step
                // (`jp_derive_stages`). Ruling CF item 4, DECISIONS.md 7p.
                None => {
                    if let Some(q) = prev_run_tail {
                        let adx = (p.0 - q.0).abs();
                        km += js_hypot(adx.min(gw as f64 - adx), p.1 - q.1) * map_width_km / gw as f64;
                    }
                }
            }
            prev = Some(p);
            pts.push(p);
        }
        prev_run_tail = prev;
        // The run's own endpoints are restored at full precision as the
        // reference does (v0.92), but CLAMPED into the same box (Ruling CF item
        // 4, DECISIONS.md 7p). They are the caller's coordinate, or at a
        // world-wrap seam a raw router point `(c + 0.5) / sc`, which sits in the
        // last half cell (`gw - 0.5`, `gh - 0.5`; measured (0.5, 23.5) and
        // (1023.5, 0.5) on a 1024 x 24 world-mode map) and rounds off the map.
        // The km is not re-measured through them: it stays over the samples,
        // the reference's basis, so a route that never leaves the map keeps
        // its km to the bit.
        let clamp_pt = |q: (f64, f64)| (q.0.clamp(0.0, gw as f64 - 1.0), q.1.clamp(0.0, gh as f64 - 1.0));
        pts[run_start] = clamp_pt(r[0]);
        let last = pts.len() - 1;
        pts[last] = clamp_pt(r[r.len() - 1]);
    }

    if pts.len() >= 2 {
        Some(SmoothedPath { pts, brks, km })
    } else {
        None
    }
}

/// Road classification by peak corridor usage along the way's own path
/// (reference: `e.maxU>=8?'highway':e.maxU>=5?'regional':e.maxU>=3?'road':'track'`),
/// plus `Ancient`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WayType {
    Highway,
    Regional,
    Road,
    Track,
    /// `type:'ancient', villageAddon:true` -- the dirt track
    /// `_civConnectVillageAddons` ([`tools::civ_connect_village_addons`])
    /// draws to each addon village. Never produced by the usage
    /// classification above, and the connector is the only generator of a
    /// generated (`Way`, not `ManualWay`) `Ancient` -- so on a `Way`,
    /// `Ancient` **is** the reference's `villageAddon` flag, and it survives a
    /// save because the class key does (the reference's v1.72 BUG-A lost the
    /// flag on save and drew roads to hidden villages).
    Ancient,
}

/// Classifies a way by the busiest edge it carries: usage `>= 8` highway, `>= 5`
/// regional, `>= 3` road, otherwise track. The reference's own cutoffs (line
/// 21683, `e.maxU>=8?'highway':e.maxU>=5?'regional':e.maxU>=3?'road':'track'`).
/// Never returns `Ancient`; that class is set only by the village-addon
/// connector.
fn civ_classify_way(max_usage: u16) -> WayType {
    if max_usage >= 8 {
        WayType::Highway
    } else if max_usage >= 5 {
        WayType::Regional
    } else if max_usage >= 3 {
        WayType::Road
    } else {
        WayType::Track
    }
}

/// A consolidated, classified, named, smoothed road polyline ready to
/// draw -- reference `_civHierarchicalNetwork`'s own `ways` output shape.
#[derive(Debug, Clone, PartialEq)]
pub struct Way {
    /// Stable id -- see [`NamedSettlement::tid`]'s doc comment for the full
    /// design decision (same `0`-is-unassigned sentinel, same
    /// `timeline::civ_assign_tid` assignment point).
    pub tid: u64,
    pub pts: Vec<(f64, f64)>,
    pub brks: Vec<usize>,
    pub km: f64,
    pub name: String,
    pub way_type: WayType,
    pub a_idx: usize,
    pub b_idx: usize,
    pub hidden: bool,
}

/// `_civHierarchicalNetwork`'s consolidation/classify/smooth/name tail
/// (reference lines ~21670-21739), consuming `civ_hierarchical_network_
/// topology`'s raw edges (milestone 12). Recomputes the same routing grid
/// milestone 12 used (`civ_routing_grid` is a pure function of
/// `field`/`gw`/`gh` -- deterministic, safe to recompute rather than
/// threading `rw`/`sc` through `HierarchicalNetworkResult` for this alone).
pub fn civ_consolidate_and_smooth_ways(
    topology: &HierarchicalNetworkResult,
    places: &[NamedSettlement],
    field: &[f32],
    water_bodies: &[u8],
    gw: usize,
    gh: usize,
    map_width_km: f64,
) -> Vec<Way> {
    consolidate_ways(topology, places, field, water_bodies, gw, gh, map_width_km, true)
}

/// [`civ_consolidate_and_smooth_ways`] for a network whose routes share trunks
/// (owner Ruling EU item 1, `way_merge`): the same claim, cut, smoothing,
/// naming and endpoint snap, **without the extend-back pass**.
///
/// Why: extend-back splices an edge's own routed cells back to its settlement
/// when a busier edge already claimed them, and those cells are by construction
/// already drawn by the way that claimed them. On the reference's network that
/// is rare; once routes share the trunk out of a town it is the common case, and
/// it drew the shared trunk twice, one stroke on top of the other (measured on
/// the owner's world: eight overlap stretches of 30-140 px at the opening view,
/// each pair sharing 18-87 routing cells; `STATUS.md`, 2026-11-12). Here a run
/// cut short of its settlement stays a branch off the trunk that reaches it, and
/// `way_merge::civ_snap_junction_ends` joins its end onto that trunk's drawn line.
pub fn civ_consolidate_merged_ways(
    topology: &HierarchicalNetworkResult,
    places: &[NamedSettlement],
    field: &[f32],
    water_bodies: &[u8],
    gw: usize,
    gh: usize,
    map_width_km: f64,
) -> Vec<Way> {
    consolidate_ways(topology, places, field, water_bodies, gw, gh, map_width_km, false)
}

/// Where a merged-network run cut at `cut` (the centre of a routing cell a busier edge claimed) joins
/// that busier edge: the nearest point of its visible ways' polylines (`from`, the ways that edge
/// emitted), or `None` when it drew none. Why: the cut cell lies on the busier edge's routed path, but
/// that path is drawn simplified and smoothed (`civ_smooth_path`), which on 2026-11-29's fixture world
/// (256 x 192, seed 12345, Ruling II's terrain) put the trunk 3.51 cells from its cut, past
/// `way_merge::JUNCTION_SNAP_CELLS`, while a village track ran 2.04 cells away; the branch end was left
/// hanging (`civ_pipeline_tests::recovery_keeps_every_road_on_the_settlements_it_joined`). The trunk is
/// known here, so the end is joined onto it by identity, not by distance. Must never pick a way of
/// another edge, and never a hidden one.
fn join_cut_end(cut: (f64, f64), from: &[Way]) -> Option<(f64, f64)> {
    let mut best: Option<((f64, f64), f64)> = None;
    for w in from.iter().filter(|w| !w.hidden) {
        for seg in w.pts.windows(2) {
            let (p, q) = (seg[0], seg[1]);
            let (sx, sy) = (q.0 - p.0, q.1 - p.1);
            let l2 = sx * sx + sy * sy;
            let t = if l2 > 0.0 { (((cut.0 - p.0) * sx + (cut.1 - p.1) * sy) / l2).clamp(0.0, 1.0) } else { 0.0 };
            let r = (p.0 + sx * t, p.1 + sy * t);
            let d = js_hypot(cut.0 - r.0, cut.1 - r.1);
            if best.is_none_or(|(_, bd)| d < bd) {
                best = Some((r, d));
            }
        }
    }
    best.map(|(r, _)| r)
}

/// Tests of `join_cut_end`, on the geometry that found the bug it fixes. Test code only.
#[cfg(test)]
mod join_cut_end_tests {
    use super::*;

    /// Protects: the cut-end join on the geometry that found it (2026-11-29): a branch cut 3.51 cells from its
    /// trunk's drawn line, with a village track 2.04 cells away. The distance snap alone leaves the end hanging
    /// (premise: the trunk is past `JUNCTION_SNAP_CELLS` and roads never snap onto tracks); joined by identity it
    /// lands on the trunk, and the snap afterwards keeps it there. A hidden way of the edge is never the target.
    /// MUTATION: return `None`, or stop filtering hidden ways, and this goes red; dropping the call in
    /// `consolidate_ways` turns `civ_pipeline_tests::recovery_keeps_every_road_on_the_settlements_it_joined` red.
    #[test]
    fn a_cut_branch_joins_the_trunk_it_was_cut_from() {
        let way = |pts: Vec<(f64, f64)>, t: WayType, a: usize, b: usize, hidden: bool| Way {
            tid: 0, pts, brks: Vec::new(), km: 1.0, name: String::new(), way_type: t, a_idx: a, b_idx: b, hidden,
        };
        let place = |x, y| NamedSettlement {
            tid: 0,
            placement: SettlementPlacement { x, y, suit: 0.5, faction: 1, capital: false, kind: SettlementKind::Town, coastal: false },
            name: String::new(),
            pop: 0,
        };
        let places = vec![place(0, 10), place(40, 10), place(20, 40), place(0, 20), place(40, 20)];
        let trunk = way(vec![(0.0, 10.0), (20.0, 10.0), (40.0, 10.0)], WayType::Regional, 0, 1, false);
        let ghost = way(vec![(0.0, 13.0), (40.0, 13.0)], WayType::Regional, 0, 1, true);
        let track = way(vec![(0.0, 15.55), (40.0, 15.55)], WayType::Ancient, 3, 4, false);
        let cut = (20.0, 13.51);
        let branch = way(vec![cut, (20.0, 25.0), (20.0, 40.0)], WayType::Road, 1, 2, false);
        // Premise: by distance alone the end stays where it was cut.
        let mut alone = vec![trunk.clone(), track.clone(), branch.clone()];
        way_merge::civ_snap_junction_ends(&mut alone, &places, 64);
        assert_eq!(alone[2].pts[0], cut, "premise: the trunk is past the snap reach and the track is not a target");
        let q = join_cut_end(cut, &[trunk.clone(), ghost]).expect("the edge drew a way");
        assert!((q.0 - 20.0).abs() < 1e-9 && (q.1 - 10.0).abs() < 1e-9, "joined onto the trunk, not its hidden twin: {q:?}");
        let mut joined = vec![trunk, track, branch];
        joined[2].pts[0] = q;
        way_merge::civ_snap_junction_ends(&mut joined, &places, 64);
        assert_eq!(joined[2].pts[0], (20.0, 10.0), "the snap keeps the joined end on its trunk");
        assert!(join_cut_end(cut, &[]).is_none(), "no way drawn: nothing to join");
    }
}

/// Tests of `pin_node_onto_trunk`. Test code only.
#[cfg(test)]
mod pin_node_onto_trunk_tests {
    use super::*;

    /// Protects: a node its trunk's line misses is inserted into the nearest segment of that trunk (2.2 cells
    /// here, like the world that found it; 1.4 cells too, since the renderer's re-spline can bow a line
    /// within 1.5 cells out past it), and the way's km grows by exactly the detour; a node already on the line
    /// leaves the trunk as it was; a hidden way is never the target, and a segment across a wrap-seam break is
    /// never split (its later run start shifts).
    /// MUTATION: the `d <= 1e-9` guard to `d <= 1.5` (the first cut), or the insert dropped, and this goes red; dropping the call in
    /// `consolidate_ways` turns `civ_pipeline_tests::recovery_keeps_every_road_on_the_settlements_it_joined` red.
    #[test]
    fn a_node_the_trunk_misses_is_put_back_on_it() {
        let way = |pts: Vec<(f64, f64)>, brks: Vec<usize>, hidden: bool| Way {
            tid: 0, pts, brks, km: 4.0, name: String::new(), way_type: WayType::Regional, a_idx: 0, b_idx: 1, hidden,
        };
        let trunk = way(vec![(0.0, 10.0), (20.0, 10.0), (40.0, 10.0)], vec![], false);
        let ghost = way(vec![(0.0, 12.0), (40.0, 12.0)], vec![], true);

        let mut on = vec![trunk.clone()];
        pin_node_onto_trunk(&mut on, (25.0, 10.0), 2.0);
        assert_eq!(on[0], trunk, "a pin already on the line: untouched");
        let mut near = vec![trunk.clone()];
        pin_node_onto_trunk(&mut near, (25.0, 11.4), 2.0);
        assert_eq!(near[0].pts, vec![(0.0, 10.0), (20.0, 10.0), (25.0, 11.4), (40.0, 10.0)], "1.4 cells off: inserted");

        let mut far = vec![ghost.clone(), trunk.clone()];
        pin_node_onto_trunk(&mut far, (30.0, 12.2), 2.0);
        assert_eq!(far[0], ghost, "the hidden way is never the target");
        assert_eq!(far[1].pts, vec![(0.0, 10.0), (20.0, 10.0), (30.0, 12.2), (40.0, 10.0)]);
        let detour = 2.0 * (10.0f64.hypot(2.2) * 2.0 - 20.0);
        assert!((far[1].km - (4.0 + detour)).abs() < 1e-12, "km {} grows by the detour {detour}", far[1].km);

        // Two runs, (0,10)-(20,10) and (20,14)-(40,14): the pin at (20,12.1) is nearest the seam step
        // (20,10)-(20,14), which is not drawn, so it goes into a run's own segment and the break shifts.
        let mut seam = vec![way(vec![(0.0, 10.0), (20.0, 10.0), (20.0, 14.0), (40.0, 14.0)], vec![2], false)];
        pin_node_onto_trunk(&mut seam, (18.0, 12.1), 2.0);
        assert_eq!(seam[0].pts, vec![(0.0, 10.0), (18.0, 12.1), (20.0, 10.0), (20.0, 14.0), (40.0, 14.0)]);
        assert_eq!(seam[0].brks, vec![3], "the second run's start moved with the insert");
    }
}

/// The body of [`civ_consolidate_and_smooth_ways`] and
/// [`civ_consolidate_merged_ways`]; `extend_back` is the one difference.
#[allow(clippy::too_many_arguments)]
fn consolidate_ways(
    topology: &HierarchicalNetworkResult,
    places: &[NamedSettlement],
    field: &[f32],
    water_bodies: &[u8],
    gw: usize,
    gh: usize,
    map_width_km: f64,
    extend_back: bool,
) -> Vec<Way> {
    let grid = civ_routing_grid(field, gw, gh);
    let (rw, sc) = (grid.rw, grid.sc);
    let n = places.len();

    let mut e_ordered: Vec<(usize, usize, &[usize], u16)> = topology
        .edges
        .iter()
        .map(|e| {
            let max_u = e
                .path
                .iter()
                .map(|&ci| topology.usage_count[ci])
                .max()
                .unwrap_or(0);
            (e.a, e.b, e.path.as_slice(), max_u)
        })
        .collect();
    e_ordered.sort_by_key(|e| std::cmp::Reverse(e.3));

    let mut claimed: std::collections::HashSet<usize> = std::collections::HashSet::new();
    // Merged network only (`!extend_back`): which edge first claimed each routing cell, and the ways
    // each edge emitted (`ways[start..end]`), so a run cut at a claimed cell can be joined onto the
    // way that cell belongs to ([`join_cut_end`]).
    let mut claimer: std::collections::HashMap<usize, usize> = std::collections::HashMap::new();
    let mut edge_ways: Vec<std::ops::Range<usize>> = Vec::new();
    let mut ways: Vec<Way> = Vec::new();
    for (a, b, path, max_u) in e_ordered {
        if a >= n || b >= n {
            continue;
        }
        let pa = &places[a];
        let pb = &places[b];
        let way_type = civ_classify_way(max_u);
        let name = if !pa.name.is_empty() && !pb.name.is_empty() {
            format!("{} \u{2192} {}", pa.name, pb.name)
        } else if !pa.name.is_empty() {
            pa.name.clone()
        } else {
            pb.name.clone()
        };

        // Claim cells busiest-corridor-first: this edge only emits the
        // sub-runs of its path not yet claimed by a busier edge, plus one
        // already-claimed connector cell at each cut so strokes join at
        // junctions. The full path is marked claimed only AFTER building
        // runs against the pre-this-edge claimed state.
        //
        // Runs are stored as PATH INDICES (not cell ids) so the extend-back
        // pass below can slice `path` directly by position.
        let mut runs: Vec<Vec<usize>> = Vec::new();
        let mut run: Option<Vec<usize>> = None;
        for (k, &ci) in path.iter().enumerate() {
            if !claimed.contains(&ci) {
                if run.is_none() {
                    let mut new_run = Vec::new();
                    if k > 0 {
                        new_run.push(k - 1);
                    }
                    run = Some(new_run);
                }
                run.as_mut().unwrap().push(k);
            } else if let Some(mut r) = run.take() {
                r.push(k);
                runs.push(r);
            }
        }
        if let Some(r) = run {
            runs.push(r);
        }
        let edge_no = edge_ways.len();
        let first_way = ways.len();
        for &ci in path {
            if !extend_back {
                claimer.entry(ci).or_insert(edge_no);
            }
            claimed.insert(ci);
        }

        let last_pi = path.len() - 1;
        let a_pt = (pa.placement.x as f64, pa.placement.y as f64);
        let b_pt = (pb.placement.x as f64, pb.placement.y as f64);
        let cell_pt = |pi: usize| {
            let ci = path[pi];
            (((ci % rw) as f64 + 0.5) / sc, ((ci / rw) as f64 + 0.5) / sc)
        };
        let dist2 = |p: (f64, f64), q: (f64, f64)| (p.0 - q.0).powi(2) + (p.1 - q.1).powi(2);
        // Extend-back (owner ruling, 2026-09-28, follow-up to Ruling BT):
        // corridor consolidation's busiest-edge-first claim can leave a
        // run's near-settlement cells already claimed by a busier edge, so
        // the run alone stops short of its own A or B (the diagnosis behind
        // `63bedc8d`: 20/236 ways 59-585 cells short on the owner's world).
        // This is NOT downsampling-specific, despite how it was first
        // noticed: `golden_parity_road_consolidation.rs`'s case1 fixture
        // (16x12, `sc == 1.0` throughout) already had a way stopping 4.3
        // cells short of its own settlement before this pass existed --
        // the claim-order bug is inherent to corridor consolidation at any
        // world size, only visible in-game above the reference's own
        // 384-cell canvas. If a run's visible end is more than ~1.5 cells
        // (`EXTEND_T2`, squared) from its own settlement, splice in this
        // SAME edge's own routed `path` cells between the run and that
        // settlement -- the corridor this edge was routed along before a
        // busier edge claimed it -- so the drawn extension deliberately
        // overlaps that shared corridor rather than re-routing, reclaiming,
        // or moving anything. Never extends toward the OTHER settlement:
        // the prefix splice only ever reaches back toward `path[0]` (A) and
        // the suffix only ever reaches forward toward `path[last_pi]` (B).
        // Verified end to end on the owner's world via `_roadsettle_probe`:
        // 0/244 ways now have an endpoint >2 cells from its own settlement
        // (was 20/236 before `RW_CAP`, 15/244 with `RW_CAP` alone) -- see
        // `STATUS.md`'s entry for this row. (That per-way count was measured
        // while every run was extended, the defect described next; since the
        // fix, the probe checks each edge's group of runs instead.)
        //
        // Only the edge's FIRST drawable run may extend back toward A, and only
        // its LAST may extend forward toward B (fixed 2026-10-18,
        // `DUPLICATE_WAYS_FINDING_2026-10-18.md`). Applying both splices to every
        // run, as this pass first did, turned each run of an edge with two or
        // more runs into the edge's whole routed path: the first run's far end
        // sits at a mid-corridor cut, far from B, so it was extended to B, and
        // the second run's near end, far from A, was extended to A -- N
        // identical copies of one way (measured: 10 duplicate pairs, 3 858 km,
        // on the 256 / 12345 world; `iterative_network.rs`'s
        // `measure_duplicate_ways`). An interior end meets a busier corridor at
        // a junction, never a settlement, so it is left at its cut, as the
        // reference leaves every run.
        const EXTEND_T2: f64 = 1.5 * 1.5;
        let first_run = runs.iter().position(|r| r.len() >= 2);
        let last_run = runs.iter().rposition(|r| r.len() >= 2);
        let mut emitted = false;
        for (ri, r) in runs.iter().enumerate() {
            if r.len() < 2 {
                continue;
            }
            let mut idxs = r.clone();
            if extend_back && Some(ri) == first_run && idxs[0] != 0 && dist2(cell_pt(idxs[0]), a_pt) > EXTEND_T2 {
                idxs.splice(0..0, 0..idxs[0]);
            }
            let end = *idxs.last().unwrap();
            if extend_back && Some(ri) == last_run && end != last_pi && dist2(cell_pt(end), b_pt) > EXTEND_T2 {
                idxs.extend((end + 1)..=last_pi);
            }
            let mut raw: Vec<(f64, f64)> = idxs.iter().map(|&pi| cell_pt(pi)).collect();
            if idxs[0] == 0 {
                raw[0] = a_pt;
            }
            let last = raw.len() - 1;
            if *idxs.last().unwrap() == last_pi {
                raw[last] = b_pt;
            }
            let Some(sm) = civ_smooth_path(
                &raw,
                gw,
                gh,
                water_bodies,
                map_width_km,
                &TerrainValid::Land(None),
            ) else {
                continue;
            };
            if sm.pts.len() < 2 {
                continue;
            }
            let mut pts = sm.pts;
            // Merged network: a run that starts or ends at a cut (a cell a busier edge claimed) is
            // joined onto that busier edge's own way, not left for `way_merge::civ_snap_junction_ends`
            // to find by distance alone: smoothing can carry the trunk's line well over the snap reach
            // from the cell it was cut at (3.51 cells measured, 2026-11-29; see `join_cut_end`).
            if !extend_back {
                let last_i = pts.len() - 1;
                if idxs[0] != 0
                    && let Some(q) = claimer.get(&path[idxs[0]]).and_then(|&e| join_cut_end(cell_pt(idxs[0]), &ways[edge_ways[e].clone()]))
                {
                    pts[0] = q;
                }
                let end = *idxs.last().unwrap();
                if end != last_pi
                    && let Some(q) = claimer.get(&path[end]).and_then(|&e| join_cut_end(cell_pt(end), &ways[edge_ways[e].clone()]))
                {
                    pts[last_i] = q;
                }
            }
            ways.push(Way {
                tid: 0,
                pts,
                brks: sm.brks,
                km: sm.km,
                name: name.clone(),
                way_type,
                a_idx: a,
                b_idx: b,
                hidden: false,
            });
            emitted = true;
        }
        if !emitted {
            ways.push(Way {
                tid: 0,
                pts: vec![
                    (pa.placement.x as f64, pa.placement.y as f64),
                    (pb.placement.x as f64, pb.placement.y as f64),
                ],
                brks: Vec::new(),
                km: 0.0,
                name,
                way_type,
                a_idx: a,
                b_idx: b,
                hidden: true,
            });
        }
        edge_ways.push(first_way..ways.len());
    }

    // Endpoint snapping (reference v1.02): pull a way's own start/end
    // point onto its own edge's settlement (a_idx/b_idx) if within a
    // bounded, generous threshold -- corridor consolidation can leave a
    // visible run starting a routing-cell or two short of the pin.
    let snap_t2 = (6.0f64.max(4.0 / sc))
        .min((gw as f64 / 30.0) * 0.45)
        .powi(2);
    for w in &mut ways {
        if w.hidden || w.pts.len() < 2 {
            continue;
        }
        let last = w.pts.len() - 1;
        let target = |pt: (f64, f64)| -> Option<((f64, f64), f64)> {
            let mut best: Option<((f64, f64), f64)> = None;
            let mut bd = snap_t2;
            for pi in [w.a_idx, w.b_idx] {
                if pi >= n {
                    continue;
                }
                let p = &places[pi].placement;
                let dd = (pt.0 - p.x as f64).powi(2) + (pt.1 - p.y as f64).powi(2);
                if dd < bd {
                    bd = dd;
                    best = Some(((p.x as f64, p.y as f64), dd));
                }
            }
            best
        };
        let (t0, t1) = (target(w.pts[0]), target(w.pts[last]));
        // Merged network only (owner Ruling EU item 1; the reference's path,
        // `extend_back` on, snaps both ends as before): when both ends of a
        // run would be pulled onto the same pin, only the nearer one is. The
        // other is a cut where the run meets the trunk that carries the rest
        // of the edge, and `way_merge::civ_snap_junction_ends` joins it onto
        // that trunk; pulling it onto the pin too drew a there-and-back stub
        // that met nothing. Found 2026-11-13 by `civ_pipeline_tests::
        // recovery_keeps_every_road_on_the_settlements_it_joined`: once the
        // merged usage was floored at the reference's (`way_merge`), the
        // phase-1 rebuild left an edge one run, (160, 18) to a town at
        // (160, 19), which this snap turned into (160, 19) -> (160, 18) ->
        // (160, 19), 3.2 cells from the highway it rides.
        let same_pin = matches!((t0, t1), (Some((p, _)), Some((q, _))) if p == q);
        for (idx, t, other) in [(0usize, t0, t1), (last, t1, t0)] {
            let Some((b, dd)) = t else { continue };
            if !extend_back && same_pin && other.is_some_and(|(_, od)| od < dd || (od == dd && idx == last)) {
                continue;
            }
            w.pts[idx] = b;
        }
    }

    // Merged network only: a network node whose own edges are all drawn by a busier edge's trunk
    // through its cell is put back on that trunk ([`pin_node_onto_trunk`]).
    if !extend_back {
        for e in &topology.edges {
            for (i, ci) in [(e.a, e.path.first()), (e.b, e.path.last())] {
                let (Some(&ci), Some(pl)) = (ci, places.get(i)) else { continue };
                let Some(&owner) = claimer.get(&ci) else { continue };
                let pin = (pl.placement.x as f64, pl.placement.y as f64);
                pin_node_onto_trunk(&mut ways[edge_ways[owner].clone()], pin, map_width_km / gw as f64);
            }
        }
    }

    ways
}

/// Puts network node `pin` on the trunk that drew its cell: unless a visible way of `trunk` (the ways the
/// edge that first claimed the node's routing cell emitted) already has the pin on its line, the pin is inserted
/// as a vertex into the nearest segment of the nearest of them, and that way's km grows by the detour (`km_per_cell` = `map_width_km / gw`, `civ_smooth_path`'s own step factor). Merged network only
/// (owner Ruling EU item 1).
///
/// Why (found 2026-12-06 by Ruling IU item 4's cinder cull, `OUTSTANDING_WORK.md`): when every edge of a node
/// runs inside a busier edge's path, all of them are claimed and none emits a run, so the only road at the
/// node is that busier trunk, which passes through the node's cell. `civ_smooth_path` simplifies the trunk at
/// 1.5 cells (`civ_rdp_simplify`) knowing nothing of the node, and the pin sits up to half a cell diagonal
/// from its cell centre, so the drawn trunk can miss the place it serves: 1.58 cells (2.24 to its nearest
/// vertex) on 256 x 192 seed 2's hamlet Ushabedsar (phase II recovery), leaving it with road edges and no road
/// (`civ_pipeline_tests::recovery_keeps_every_road_on_the_settlements_it_joined`). No reach short of zero is
/// safe: a first cut that inserted only past 1.5 cells still left seed 6's Hurnvragkragcairn 1.53 cells from
/// the drawn road, because the renderer re-splines the line (`way_render_polyline`) and bows it off the
/// straight segments this measures; a vertex at the pin is on the drawn curve, which passes through its
/// control points.
///
/// Must never move a trunk that already passes through the pin, never touch a hidden way, and never insert
/// into a segment that spans a wrap-seam break (`brks`).
fn pin_node_onto_trunk(trunk: &mut [Way], pin: (f64, f64), km_per_cell: f64) {
    let mut best: Option<(usize, usize, f64)> = None; // (way, segment start, distance)
    for (wi, w) in trunk.iter().enumerate().filter(|(_, w)| !w.hidden) {
        for j in 0..w.pts.len().saturating_sub(1) {
            if w.brks.contains(&(j + 1)) {
                continue;
            }
            let (p, q) = (w.pts[j], w.pts[j + 1]);
            let (sx, sy) = (q.0 - p.0, q.1 - p.1);
            let l2 = sx * sx + sy * sy;
            let t = if l2 > 0.0 { (((pin.0 - p.0) * sx + (pin.1 - p.1) * sy) / l2).clamp(0.0, 1.0) } else { 0.0 };
            let d = js_hypot(pin.0 - (p.0 + sx * t), pin.1 - (p.1 + sy * t));
            if best.is_none_or(|(_, _, bd)| d < bd) {
                best = Some((wi, j, d));
            }
        }
    }
    let Some((wi, j, d)) = best else { return };
    if d <= 1e-9 {
        return;
    }
    let w = &mut trunk[wi];
    let (p, q) = (w.pts[j], w.pts[j + 1]);
    let dist = |a: (f64, f64), b: (f64, f64)| js_hypot(a.0 - b.0, a.1 - b.1);
    w.km += (dist(p, pin) + dist(pin, q) - dist(p, q)) * km_per_cell;
    w.pts.insert(j + 1, pin);
    for b in &mut w.brks {
        if *b > j + 1 {
            *b += 1;
        }
    }
}

/// A sea-lane route between two coastal settlements (ports) -- reference
/// `_civMstRoutes`'s own sea-route object shape (`{pts,km,brks,sea,name}`),
/// genuinely leaner than `Way` (no classification, no hidden-way flag, no
/// endpoint indices): sea routes are pushed directly onto `civWays`
/// without going through `_civHierarchicalNetwork`'s consolidation tail.
#[derive(Debug, Clone, PartialEq)]
pub struct SeaRoute {
    pub pts: Vec<(f64, f64)>,
    pub brks: Vec<usize>,
    pub km: f64,
    pub name: String,
}

/// `_CIV_LANE_REF_VESSEL` (reference line 21197): the hull
/// [`civ_sea_time_edge_cost`] rates every lane's sailing performance
/// against. The reference's own comment: the Cog is *"the historically
/// dominant bulk carrier and the more wind-constrained [square] rig, so
/// lanes chosen for it avoid persistently unsailable axes. A lane is
/// shared infrastructure, not one vessel's voyage, so a fixed reference is
/// the honest choice."*
const CIV_LANE_REF_VESSEL: &str = "Cog";
/// `_CIV_LANE_CURRENT_W` (reference line 21198): current's contribution to
/// [`civ_sea_time_edge_cost`]'s made-good speed, relative to nominal
/// sailing speed -- deliberately small next to the sail term.
const CIV_LANE_CURRENT_W: f64 = 0.15;
/// `_CIV_LANE_TACK_FLOOR` (reference line 21203): the minimum made-good
/// speed fraction a dead-upwind leg still gets. The reference's own
/// comment: *"A polar value of 0 means 'cannot sail this angle directly' --
/// not 'cannot get there'. A real square-rigger tacks: it still makes
/// ground to windward, just slowly... without it the edge time would be
/// Infinity and upwind water would read as impassable ocean, which is
/// wrong and would also break the MST."*
const CIV_LANE_TACK_FLOOR: f64 = 0.25;

/// `_civSeaTimeEdgeCost(RW,RH,sc)` (reference line 21204): a per-edge
/// current/wind-costed [`road_dijkstra`] step for [`civ_sea_routes`]' MST
/// build, replacing the uniform `0.5*(cost[i]+cost[j])` arithmetic step
/// with the round-trip sailing TIME a real hull would spend crossing that
/// edge -- so lane *geometry*, not just lane existence, follows the current
/// and the prevailing wind.
///
/// Both coarse fields are resampled onto the `rw`x`rh` **routing** grid
/// exactly **once** here (the reference's own "deliberately uncached
/// (v1.86)... must not happen per edge" comment), via [`jp_coarse_idx`] --
/// the same coarse-to-full-res inversion `_jpDeriveStages` uses, itself
/// only reachable at full-grid indices, hence the `x/sc`/`y/sc` step down
/// to a full-res `(gx,gy)` first, matching the reference's own two-stage
/// mapping.
///
/// Returns `None` when neither field is available, matching the
/// reference's own `if(!oceanF&&!windF) return null` -- the caller then
/// keeps [`road_dijkstra`]'s uniform arithmetic step exactly as before,
/// not a fabricated calm-sea answer.
///
/// **Does not itself gate land/sea passability.** The reference's own call
/// site wraps this in `(i,j,dx,dy)=>cost[j]===Infinity||cost[i]===Infinity
/// ?Infinity:seaEdge(i,j,dx,dy)` -- *"the `cost` grid still gates
/// PASSABILITY... the callback only prices navigable edges"* -- and
/// [`civ_sea_routes`] applies that same wrap around this function's result,
/// which is why this function alone must never be handed to
/// [`road_dijkstra`] as its `edge_cost`.
#[allow(clippy::too_many_arguments)]
fn civ_sea_time_edge_cost(
    rw: usize,
    rh: usize,
    sc: f64,
    gw: usize,
    gh: usize,
    ocean_f: Option<&JpCoarseField>,
    wind_f: Option<&JpCoarseField>,
) -> Option<impl Fn(usize, usize, isize, isize) -> f64> {
    if ocean_f.is_none() && wind_f.is_none() {
        return None;
    }
    let n = rw * rh;
    let (mut cu, mut cv, mut wu, mut wv) = (vec![0f32; n], vec![0f32; n], vec![0f32; n], vec![0f32; n]);
    let max_cur = ocean_f.map_or(1.0, |o| o.max_speed.max(1e-6));
    for y in 0..rh {
        for x in 0..rw {
            let i = y * rw + x;
            let gx = ((x as f64 / sc) as usize).min(gw - 1);
            let gy = ((y as f64 / sc) as usize).min(gh - 1);
            if let Some(o) = ocean_f
                && let Some(k) = jp_coarse_idx(gx as f64, gy as f64, o.ww, o.wh, gw, gh)
            {
                cu[i] = o.u[k];
                cv[i] = o.v[k];
            }
            if let Some(w) = wind_f
                && let Some(k) = jp_coarse_idx(gx as f64, gy as f64, w.ww, w.wh, gw, gh)
            {
                wu[i] = w.u[k];
                wv[i] = w.v[k];
            }
        }
    }
    /// Length of a diagonal step relative to an orthogonal one.
    const SQ2: f64 = std::f64::consts::SQRT_2;
    // Made-good speed (units of nominal hull speed) heading `(tx,ty)`
    // through current `(ccx,ccy)` and wind `(wwx,wwy)`, both already the
    // edge's own midpoint average -- `_civSeaTimeEdgeCost`'s own
    // `speedAlong`.
    let speed_along = move |tx: f64, ty: f64, ccx: f64, ccy: f64, wwx: f64, wwy: f64| -> f64 {
        let wl = js_hypot(wwx, wwy);
        let mut sail = 1.0;
        if wl > 1e-9 {
            let d = (-((wwx / wl) * tx + (wwy / wl) * ty)).clamp(-1.0, 1.0);
            sail = jp_sail_factor(CIV_LANE_REF_VESSEL, js_acos(d) * 180.0 / std::f64::consts::PI);
        }
        if sail < CIV_LANE_TACK_FLOOR {
            sail = CIV_LANE_TACK_FLOOR;
        }
        let cur = (ccx * tx + ccy * ty) / max_cur;
        (sail + CIV_LANE_CURRENT_W * cur).max(0.05)
    };
    Some(move |i: usize, j: usize, dx: isize, dy: isize| -> f64 {
        let len = if dx != 0 && dy != 0 { SQ2 } else { 1.0 };
        let l = js_hypot(dx as f64, dy as f64);
        let (tx, ty) = (dx as f64 / l, dy as f64 / l);
        let ccx = (cu[i] + cu[j]) as f64 * 0.5;
        let ccy = (cv[i] + cv[j]) as f64 * 0.5;
        let wwx = (wu[i] + wu[j]) as f64 * 0.5;
        let wwy = (wv[i] + wv[j]) as f64 * 0.5;
        // Round-trip time, not one-directional: the reference's own
        // comment (v1.98 U5) is explicit about why this is the correct
        // objective, not a fudge -- "a Dijkstra/Prim MST is UNDIRECTED --
        // you cannot build a spanning tree over an asymmetric cost without
        // inventing a tie-break... a permanent trade lane is sailed BOTH
        // ways, so what matters is the round trip", and it is not a no-op
        // that averages the current away because the polar is non-linear:
        // a lane along the wind axis is a fast reach one way and a beat
        // the other, so its round trip is genuinely worse than a
        // cross-wind lane that is a moderate reach both ways.
        let s_f = speed_along(tx, ty, ccx, ccy, wwx, wwy);
        let s_r = speed_along(-tx, -ty, ccx, ccy, wwx, wwy);
        0.5 * len * (1.0 / s_f + 1.0 / s_r)
    })
}

/// `_civMstRoutes(ports, true)` (reference line 21240, `isSea` branch
/// only -- the `isSea=false` land-route branch has no confirmed real
/// caller in production; `_civHierarchicalNetwork`/milestone 12 is what
/// the real auto-populate flow uses for land, the same "manual-tool-only"
/// shape milestone 11's own `buildRoadNetwork` finding already
/// established for a sibling function). Called from
/// `_civIterativeAutoWorld` (reference line ~25680) unconditionally on
/// every port-tagged settlement pair (`SettlementPlacement.coastal`,
/// same "port" trait milestone 8 already derives) whenever at least two
/// ports exist -- pushed directly onto `civWays`, NOT gated behind
/// `_civPreferSeaRoutes`'s land-vs-sea cost comparison, which belongs to
/// the separate `_civAutoRoutes` manual "Auto routes" tool (out of
/// scope, confirmed by reading `_civAutoRoutes` itself).
///
/// **Now implements `_civSeaTimeEdgeCost`** (current/wind-costed routing)
/// via [`civ_sea_time_edge_cost`], reached through `ocean_f`/`wind_f`.
///
/// **This doc comment used to say this was deliberately unimplemented**,
/// because this port's climate stage computed the coarse current/wind
/// fields and discarded them, keeping only the SST/rainfall corrections
/// derived from them. That was true when written and is corrected here
/// rather than left as a stale decline: `cartalith_climate::current_ocean_
/// field`/`current_wind_field` already exist and are already called fresh
/// (uncached, by design) by the Wind/Ocean-currents debug views
/// (`sample_bridge::flow_fx_raster`) -- the same "derive when needed, keep
/// nothing after" recipe this function's caller now uses to build
/// `ocean_f`/`wind_f`, no `WorldState` retention required. `None` for
/// either (or both) is still fully supported and reproduces the reference's
/// own graceful degradation (`if(!oceanF&&!windF) return null` -> the
/// caller's uniform arithmetic-cost path, `road_dijkstra`'s own default
/// `0.5*(cost[i]+cost[j])` step) -- this function does not require a
/// generated world's caller to have both fields, only offer them when it
/// does.
#[allow(clippy::too_many_arguments)]
pub fn civ_sea_routes(
    ports: &[NamedSettlement],
    field: &[f32],
    water_bodies: &[u8],
    gw: usize,
    gh: usize,
    world: bool,
    map_width_km: f64,
    ocean_f: Option<&JpCoarseField>,
    wind_f: Option<&JpCoarseField>,
) -> Vec<SeaRoute> {
    civ_sea_routes_lanes(ports, field, water_bodies, gw, gh, world, map_width_km, ocean_f, wind_f, false)
}

/// [`civ_sea_routes`] with `civ.sea_lanes` (owner findings F16 and F39,
/// 2026-11-21): `lanes` true splits a lane at the ports it sails past, keeps it
/// stops lanes running side by side and shares trunks between lanes (`sea_lanes`). `false` is
/// [`civ_sea_routes`] exactly, by control flow.
#[allow(clippy::too_many_arguments)]
pub fn civ_sea_routes_lanes(
    ports: &[NamedSettlement],
    field: &[f32],
    water_bodies: &[u8],
    gw: usize,
    gh: usize,
    world: bool,
    map_width_km: f64,
    ocean_f: Option<&JpCoarseField>,
    wind_f: Option<&JpCoarseField>,
    lanes: bool,
) -> Vec<SeaRoute> {
    let n = ports.len();
    if n < 2 {
        return Vec::new();
    }
    let grid = civ_routing_grid(field, gw, gh);
    let (rw, rh, sc) = (grid.rw, grid.rh, grid.sc);

    // Cost grid: navigable open ocean (water_bodies==1) = 1, everything
    // else (land, lakes/inland seas) = Infinity -- land must be genuinely
    // impassable, not merely expensive. Reference's own fix-history
    // comment: a finite land cost let Dijkstra cut across jagged
    // downsampled coastline pixels when it was cheaper than the long way
    // around, and Catmull-Rom smoothing then exaggerated those
    // land-cutting zigzags into visible nonsensical loops.
    let mut cost = vec![0f32; rw * rh];
    for y in 0..rh {
        for x in 0..rw {
            let fx = ((x as f64 / sc) as usize).min(gw - 1);
            let fy = ((y as f64 / sc) as usize).min(gh - 1);
            let fi = fy * gw + fx;
            cost[y * rw + x] = if water_bodies[fi] == 1 {
                1.0
            } else {
                f32::INFINITY
            };
        }
    }

    // Snap each port (always on land) to the nearest navigable-ocean
    // cell -- radius 10, matching the reference's own `snapToFinite`
    // exactly (milestone 12/14's own `civ_snap_finite` calls use radius
    // 6 for a different cost grid; the reference genuinely uses a wider
    // radius here, not a typo to "fix" into consistency).
    let rp: Vec<usize> = ports
        .iter()
        .map(|p| {
            let rx = ((p.placement.x as f64 * sc).round() as usize).min(rw - 1);
            let ry = ((p.placement.y as f64 * sc).round() as usize).min(rh - 1);
            civ_snap_finite(&cost, rw, rh, rx, ry, 10)
        })
        .collect();

    // v1.98 U5's current/wind-costed lane time (`civ_sea_time_edge_cost`),
    // wrapped exactly the way the reference's own call site wraps it: the
    // `cost` grid above still gates PASSABILITY (land/lake stays
    // `Infinity`), and the callback below only prices an already-navigable
    // edge -- so an edge with either endpoint impassable in `cost` never
    // reaches `civ_sea_time_edge_cost` at all, and can never be made
    // artificially cheap (or artificially finite) by a strong following
    // current.
    let sea_edge = civ_sea_time_edge_cost(rw, rh, sc, gw, gh, ocean_f, wind_f);
    let cost_ref: &[f32] = &cost;
    let edge_fn = sea_edge.map(|se| {
        move |i: usize, j: usize, dx: isize, dy: isize| -> f64 {
            if !cost_ref[i].is_finite() || !cost_ref[j].is_finite() {
                f64::INFINITY
            } else {
                se(i, j, dx, dy)
            }
        }
    });
    let edge_cost: Option<&(dyn Fn(usize, usize, isize, isize) -> f64 + Sync)> = edge_fn
        .as_ref()
        .map(|f| f as &(dyn Fn(usize, usize, isize, isize) -> f64 + Sync));

    // Same two changes as milestone 12's own two passes: independent sources
    // fan out (order preserved by `par_iter().collect()` over the indexed
    // `rp`, which the MST's tie-breaks depend on), and each source keeps only
    // the `n` port probes `results[u].0[rp[v]]` ever reads. `prev` stays
    // whole for `civ_trace_path`.
    let results: Vec<(Vec<f32>, Vec<i32>)> = rp
        .par_iter()
        .map(|&ri| {
            let (dist, prev) = road_dijkstra(&cost, rw, rh, ri % rw, ri / rw, world, edge_cost, true);
            (rp.iter().map(|&t| dist[t]).collect(), prev)
        })
        .collect();

    // Prim's MST using Dijkstra distances (same loop shape as milestone
    // 12's own two passes).
    let mut in_tree = vec![false; n];
    let mut best = vec![f64::INFINITY; n];
    let mut from = vec![-1i32; n];
    best[0] = 0.0;
    let mut edges: Vec<(usize, usize)> = Vec::new();
    let mut edge_key: std::collections::HashSet<usize> = std::collections::HashSet::new();
    let mut mst_max = 0.0f64;
    for _ in 0..n {
        let mut u: i32 = -1;
        let mut bd = f64::INFINITY;
        for i in 0..n {
            if !in_tree[i] && best[i] < bd {
                bd = best[i];
                u = i as i32;
            }
        }
        if u < 0 || !bd.is_finite() {
            break;
        }
        let u = u as usize;
        in_tree[u] = true;
        if from[u] >= 0 {
            let a = from[u] as usize;
            let k = a.min(u) * n + a.max(u);
            if edge_key.insert(k) {
                edges.push((a, u));
            }
            mst_max = mst_max.max(bd);
        }
        for v in 0..n {
            if in_tree[v] {
                continue;
            }
            // `.0` is the per-port probe row, indexed by port id (R8).
            let d = results[u].0[v] as f64;
            if d.is_finite() && d < best[v] {
                best[v] = d;
                from[v] = u as i32;
            }
        }
    }

    // v0.73 sea-lane augmentation: each port's single nearest
    // sea-reachable port becomes a direct lane too (capped at 1.15x the
    // MST's own longest hop), so two neighbouring coastal towns linked
    // only via a long detour through the tree's spine also get the
    // direct, economically-real short hop.
    if n > 2 {
        let cap = if mst_max > 0.0 {
            mst_max * 1.15
        } else {
            f64::INFINITY
        };
        for (u, res) in results.iter().enumerate() {
            let mut bv: i32 = -1;
            let mut bd = cap;
            for v in 0..n {
                if v == u {
                    continue;
                }
                let d = res.0[v] as f64;
                if d.is_finite() && d < bd {
                    bd = d;
                    bv = v as i32;
                }
            }
            if bv >= 0 {
                let bv = bv as usize;
                let k = u.min(bv) * n + u.max(bv);
                if edge_key.insert(k) {
                    edges.push((u, bv));
                }
            }
        }
    }

    // Reconstruct each edge's raw cell-path from the Dijkstra `prev`
    // tree, then smooth with Catmull-Rom (ocean validity mode).
    // `civ.sea_lanes`: the lanes' own cell paths (split at calls, on coasts,
    // sharing trunks), source..=target. Off: `None`, and the Dijkstra `prev`
    // walk below is the reference's, untouched.
    let lane_cells: Option<Vec<(usize, usize, Vec<usize>)>> = lanes.then(|| {
        let base = |i: usize, j: usize, dx: isize, dy: isize| -> f64 {
            match edge_cost {
                Some(f) => f(i, j, dx, dy),
                None if cost_ref[i].is_finite() && cost_ref[j].is_finite() => {
                    if dx != 0 && dy != 0 { std::f64::consts::SQRT_2 } else { 1.0 }
                }
                None => f64::INFINITY,
            }
        };
        let prevs: Vec<&[i32]> = results.iter().map(|r| r.1.as_slice()).collect();
        let weight: Vec<f64> = ports.iter().map(|p| p.pop as f64).collect();
        sea_lanes::lane_paths(
            &edges,
            &sea_lanes::LaneIn { cost: cost_ref, rw, rh, world, rp: &rp, prev: &prevs, weight: &weight, base: &base },
        )
    });
    let jobs: Vec<(usize, usize)> = match &lane_cells {
        Some(l) => l.iter().map(|(a, b, _)| (*a, *b)).collect(),
        None => edges,
    };
    let mut routes = Vec::new();
    for (job, (a, b)) in jobs.into_iter().enumerate() {
        let pa = &ports[a];
        let pb = &ports[b];
        let prev = &results[a].1;
        let si = rp[a] as i64;
        let mut raw: Vec<(f64, f64)> = Vec::new();
        if let Some(l) = &lane_cells {
            // Source cell is replaced by the port's own point, as below.
            raw.push((pa.placement.x as f64, pa.placement.y as f64));
            for &c in &l[job].2[1..] {
                raw.push((((c % rw) as f64 + 0.5) / sc, ((c / rw) as f64 + 0.5) / sc));
            }
        } else {
        let mut ci = rp[b] as i64;
        let mut guard = rw * rh;
        while ci != si && ci >= 0 && guard > 0 {
            guard -= 1;
            let rx = (ci as usize) % rw;
            let ry = (ci as usize) / rw;
            raw.push(((rx as f64 + 0.5) / sc, (ry as f64 + 0.5) / sc));
            let pv = prev[ci as usize];
            if pv < 0 || pv as i64 == ci {
                break;
            }
            ci = pv as i64;
        }
        raw.push((pa.placement.x as f64, pa.placement.y as f64));
        raw.reverse();
        }
        let pb_pt = (pb.placement.x as f64, pb.placement.y as f64);
        if raw.last() != Some(&pb_pt) {
            raw.push(pb_pt);
        }
        if raw.len() < 2 {
            continue;
        }
        let Some(sm) = civ_smooth_path(
            &raw,
            gw,
            gh,
            water_bodies,
            map_width_km,
            &TerrainValid::Ocean,
        ) else {
            continue;
        };
        if sm.pts.len() < 2 {
            continue;
        }
        let (name_a, name_b) = (pa.name.as_str(), pb.name.as_str());
        let name = if !name_a.is_empty() && !name_b.is_empty() {
            format!("{} \u{2192} {}", name_a, name_b)
        } else if !name_a.is_empty() {
            name_a.to_string()
        } else {
            name_b.to_string()
        };
        routes.push(SeaRoute {
            pts: sm.pts,
            brks: sm.brks,
            km: sm.km,
            name,
        });
    }
    // `civ.sea_lanes`: each lane was smoothed alone, so lanes that shared cells drift 1 to 2
    // cells apart; merge them onto one trunk (`sea_lanes::snap_parallel`). A lane with a seam
    // break is passed as an empty polyline, which the merge leaves alone.
    if lanes {
        let ocean = |x: f64, y: f64| {
            let (cx, cy) = ((x as usize).min(gw - 1), (y as usize).min(gh - 1));
            water_bodies[cy * gw + cx] == 1
        };
        let mut polys: Vec<Vec<(f64, f64)>> =
            routes.iter().map(|r| if r.brks.is_empty() { r.pts.clone() } else { Vec::new() }).collect();
        let (_, sc) = routing_grid_scale(gw);
        if sea_lanes::snap_parallel(&mut polys, sea_lanes::SNAP_CELLS / sc, &ocean) > 0 {
            let km_cell = map_width_km / gw as f64;
            for (r, p) in routes.iter_mut().zip(polys) {
                if !p.is_empty() && p != r.pts {
                    r.km = p.windows(2).map(|w| js_hypot(w[1].0 - w[0].0, w[1].1 - w[0].1)).sum::<f64>() * km_cell;
                    r.pts = p;
                }
            }
        }
    }
    routes
}

// ============================================================================
// Journey Planner (`jp*`/`_jp*`, reference lines ~17300-20400): ~70 functions,
// `ROADMAP.md`'s own "consider it a sub-phase" warning confirmed accurate by
// `ECONOMY_SCOPE.md`'s investigation -- comparable in size to this port's
// entire civ-layer effort to date. `JOURNEY_PLANNER_SCOPE.md` (repo root)
// has the full milestone breakdown for what remains; this first slice is the
// two fully self-contained categories that need no route/plan/vessel context
// object at all: the tiny physical-modeling primitives, and the seasonal/
// closure logic cluster (reference's own "v1.52: the four items v1.43/v1.49/
// v1.51 each deferred" block). Both are real, tested, pure functions with no
// caller yet -- same "ship the primitive ahead of the orchestration that
// calls it" precedent `civ_resource_trade_balance` and `civ_culture_terrain_
// fit` already set this session.
// ============================================================================

/// `jpFatigue` (reference line 17632): a travel day beyond 9 hours costs
/// speed, floored at 70%.
pub fn jp_fatigue(hours: f64) -> f64 {
    if hours <= 9.0 {
        1.0
    } else {
        (1.0 - (hours - 9.0) * 0.05).max(0.70)
    }
}

/// The result of `jp_load_penalty`: the speed multiplier for a load band and the
/// band's label. `load_mod` is a plain multiplier in `(0, 1]`; it never exceeds
/// 1.0, because carrying less than the rating is not a speed bonus.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LoadPenalty {
    pub load_mod: f64,
    pub label: &'static str,
}

/// `jpLoadPenalty` (reference line 17633): five graduated capacity-ratio
/// bands. `ratio` is cargo weight / rated carrying capacity.
pub fn jp_load_penalty(ratio: f64) -> LoadPenalty {
    if ratio <= 0.80 {
        LoadPenalty {
            load_mod: 1.00,
            label: "Well loaded",
        }
    } else if ratio <= 1.00 {
        LoadPenalty {
            load_mod: 0.93,
            label: "Near capacity",
        }
    } else if ratio <= 1.20 {
        LoadPenalty {
            load_mod: 0.80,
            label: "Overloaded",
        }
    } else if ratio <= 1.50 {
        LoadPenalty {
            load_mod: 0.65,
            label: "Heavily overloaded",
        }
    } else {
        LoadPenalty {
            load_mod: 0.45,
            label: "Near immobile",
        }
    }
}

/// `JP_LOAD_INVALID_RATIO` (reference line ~17646, v1.63): above this ratio
/// a stage is infeasible, not merely slow -- reuses the load-penalty curve's
/// own top boundary rather than inventing a new, unsourced number for "how
/// slow is 22x capacity."
pub const JP_LOAD_INVALID_RATIO: f64 = 1.50;

/// `JP_SURFACE_GAIN_ANIMAL` (reference line 17664).
const JP_SURFACE_GAIN_ANIMAL: f64 = 0.35;

/// `jpSurfaceGain` (reference line 17665): a surface better than plain dirt
/// speeds a walker a lot but barely helps an animal-paced mode (the gait,
/// not the surface, is the ceiling) -- terrain modifiers above 1.0 are
/// damped for animal-paced travel; modifiers below 1.0 are not.
pub fn jp_surface_gain(t_mod: f64, animal_paced: bool) -> f64 {
    if t_mod > 1.0 && animal_paced {
        1.0 + (t_mod - 1.0) * JP_SURFACE_GAIN_ANIMAL
    } else {
        t_mod
    }
}

/// `JP_WHEEL_BLOCKED` (reference line 17472): terrain a wheeled vehicle
/// cannot cross at all.
const JP_WHEEL_BLOCKED: [&str; 5] = [
    "Mountain Trails",
    "Swamp / Marsh",
    "Deep Sand",
    "Forest Path",
    "Ruins / Debris",
];

/// `jpCanUseWheels` (reference line 17750).
pub fn jp_can_use_wheels(terrain: &str) -> bool {
    !JP_WHEEL_BLOCKED.contains(&terrain)
}

/// `JP_SEASON_ORDER`/`JP_SEASON_DAYS` (reference lines 18823-18824).
pub const JP_SEASON_ORDER: [&str; 4] = ["Spring", "Summer", "Autumn", "Winter"];
/// Days per season in the reference's season clock (`JP_SEASON_DAYS`, line 18829).
/// Four seasons of 91 days make a 364-day year; the reference applies no
/// calendar correction, and neither does this port.
const JP_SEASON_DAYS: f64 = 91.0;

/// `jpSeasonAt` (reference line 18825, v1.52-b): which season a journey is
/// in `day_offset` days after starting in `start_season` -- the fix for a
/// long expedition being computed entirely in its departure season. Unknown
/// `start_season` passes through unchanged (reference's own `if(i0<0) return
/// startSeason`).
pub fn jp_season_at(start_season: &str, day_offset: f64) -> &str {
    let Some(i0) = JP_SEASON_ORDER.iter().position(|&s| s == start_season) else {
        return start_season;
    };
    let steps = (day_offset.max(0.0) / JP_SEASON_DAYS).floor() as usize;
    JP_SEASON_ORDER[(i0 + steps) % 4]
}

/// The result of `jp_rest_days`: how many rest days a journey gets (`rest_days`),
/// the travel-day cadence they fall on (`every`, 0 when none), and a one-line
/// explanation (`basis`) the UI shows verbatim.
#[derive(Debug, Clone, PartialEq)]
pub struct RestDays {
    pub rest_days: i64,
    pub every: i64,
    pub basis: String,
}

/// `JP_REST_MIN_TRIP_DAYS` (reference line 18804).
const JP_REST_MIN_TRIP_DAYS: f64 = 6.0;

/// `jpRestDays` (reference line 18805, v1.52-a): travel-day / calendar-day
/// split. `cadence_key` is `None`/`"auto"` for the automatic rule, or one of
/// `"None — press on"`/`"Light — 1 in 7"`/`"Standard — 1 in 5"`/
/// `"Heavy — 1 in 3"` for a fixed cadence (reference's own `JP_REST_CADENCES`
/// table, ported as a match rather than a second HashMap since it's a fixed,
/// small, closed set).
pub fn jp_rest_days(travel_days: f64, cadence_key: Option<&str>, animal_paced: bool) -> RestDays {
    // `!(travel_days > 0.0)`, not `travel_days <= 0.0` -- deliberately
    // mirrors the reference's `!(travelDays>0)` (line 18805), including its
    // NaN behaviour, same rationale as `civ_resource_trade_balance`'s own
    // `!(world > 0.002)`.
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    if !(travel_days > 0.0) {
        return RestDays {
            rest_days: 0,
            every: 0,
            basis: "no travel days".to_string(),
        };
    }
    if let Some(key) = cadence_key.filter(|&k| k != "auto") {
        let every = match key {
            "None — press on" => 0,
            "Light — 1 in 7" => 7,
            "Standard — 1 in 5" => 5,
            "Heavy — 1 in 3" => 3,
            _ => {
                return RestDays {
                    rest_days: 0,
                    every: 0,
                    basis: key.to_string(),
                };
            }
        };
        if every == 0 {
            return RestDays {
                rest_days: 0,
                every: 0,
                basis: key.to_string(),
            };
        }
        return RestDays {
            rest_days: (travel_days / every as f64).floor() as i64,
            every,
            basis: key.to_string(),
        };
    }
    if travel_days < JP_REST_MIN_TRIP_DAYS {
        return RestDays {
            rest_days: 0,
            every: 0,
            basis: format!(
                "under {} days — no rest day scheduled",
                JP_REST_MIN_TRIP_DAYS as i64
            ),
        };
    }
    let every = if animal_paced && travel_days > 20.0 {
        4
    } else {
        5
    };
    RestDays {
        rest_days: (travel_days / every as f64).floor() as i64,
        every,
        basis: format!("auto — 1 rest day per {every} travel days"),
    }
}

/// `JP_WINTER_CLOSED_TERRAIN`/`JP_WINTER_CLOSED_BIOMES` (reference lines
/// 18780-18781).
const JP_WINTER_CLOSED_TERRAIN: [&str; 2] = ["Mountain Pass", "Mountain Trails"];
const JP_WINTER_CLOSED_BIOMES: [&str; 3] = ["Mountain Highland", "Tundra / Polar", "Boreal Taiga"];

/// `jpSeasonalClosure` (reference line 18782, v1.51): mountain passes close
/// in Winter. `seasonal_closures_enabled` mirrors `plan.seasonalClosures`
/// (default-on; the reference's own `plan&&plan.seasonalClosures===false`
/// guard, i.e. only an explicit `false` disables it).
pub fn jp_seasonal_closure(
    terrain: &str,
    biome_key: &str,
    season: &str,
    seasonal_closures_enabled: bool,
) -> Option<String> {
    if !seasonal_closures_enabled || season != "Winter" {
        return None;
    }
    if !JP_WINTER_CLOSED_TERRAIN.contains(&terrain) || !JP_WINTER_CLOSED_BIOMES.contains(&biome_key)
    {
        return None;
    }
    Some(format!(
        "{terrain} in {biome_key} is closed by snow in Winter. Travel in another season, reroute below the pass, or turn off seasonal closures in the party form."
    ))
}

/// `JP_WINTER_CLOSED_WATER` (reference line 18841).
const JP_WINTER_CLOSED_WATER: [&str; 2] = ["Open Sea", "Rough Open Sea"];

/// `jpSeaClosure` (reference line 18842, v1.52-c): the *Mare Clausum*
/// analogue -- open-water shipping shuts for Winter, coastal cabotage does
/// not (gated on the water-type vocabulary already used everywhere else in
/// this system, not a Mediterranean-specific rule).
pub fn jp_sea_closure(
    terrain: &str,
    season: &str,
    seasonal_closures_enabled: bool,
) -> Option<String> {
    if !seasonal_closures_enabled || season != "Winter" {
        return None;
    }
    if !JP_WINTER_CLOSED_WATER.contains(&terrain) {
        return None;
    }
    Some(format!(
        "{terrain} is closed to shipping in Winter (the sailing season is shut). Sail in another season, hug the coast instead, or turn off seasonal closures in the party form."
    ))
}

// ----------------------------------------------------------------------------
// Journey Planner milestone 2 -- transport mode selection (JOURNEY_PLANNER_
// SCOPE.md). Real finding, not assumed: of the 10 functions that scope doc
// listed for this milestone, `jpAutoPickTransport`/`jpAutoPickVessel`/
// `_jpBestLandTransportForStage`/`_jpBestPackageForStage` all take a `plan`
// object built by `_jpEnsurePlan`/`_jpDeriveStages` (milestone 5, the largest
// remaining piece, not started) or call `jpCalcLand` (milestone 3, not
// started) -- reference lines 17814/18012/18053/18080 read directly, not
// assumed from the scope doc's own guess. Porting those four now would mean
// inventing the shape of data milestones 3/5 haven't built yet. The other six
// are genuinely self-contained given a caller-supplied stage list rather than
// the full JS `plan`/`jn` orchestration object, and are what this milestone
// ships: `jpBestAnimalForContext`, `jpPickSpeciesForRoute`, `jpResolveMount`,
// `jpVesselMatrix`, `_jpVesselFits`, `_jpAutoStageVessel` (plus their real
// data tables and the small pure helpers they call).
// ----------------------------------------------------------------------------

/// `JP_ANIMALS` (reference line 17386): pack/draft animal stats.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnimalStats {
    pub cap_kg: f64,
    pub food_kg_day: f64,
    pub water_l_day: f64,
    pub mounted_speed_kmh: f64,
    pub label: &'static str,
}

pub const JP_ANIMAL_KEYS: [&str; 4] = ["donkey", "mule", "camel", "horse"];

/// The reference's `JP_ANIMALS` row for one of `JP_ANIMAL_KEYS` (line 17386), or
/// `None` for any other key. The figures are the reference's own, taken as given;
/// this port has not re-derived them. Never fall back to a default animal here: a
/// caller that wants the user's custom animals goes through `resolve_animal_stats`.
pub fn jp_animal_stats(key: &str) -> Option<AnimalStats> {
    Some(match key {
        "donkey" => AnimalStats {
            cap_kg: 80.0,
            food_kg_day: 4.0,
            water_l_day: 15.0,
            mounted_speed_kmh: 4.0,
            label: "Donkey",
        },
        "mule" => AnimalStats {
            cap_kg: 110.0,
            food_kg_day: 5.0,
            water_l_day: 20.0,
            mounted_speed_kmh: 5.0,
            label: "Mule",
        },
        "camel" => AnimalStats {
            cap_kg: 300.0,
            food_kg_day: 6.0,
            water_l_day: 30.0,
            mounted_speed_kmh: 4.5,
            label: "Camel",
        },
        "horse" => AnimalStats {
            cap_kg: 120.0,
            food_kg_day: 7.0,
            water_l_day: 25.0,
            mounted_speed_kmh: 6.0,
            label: "Horse",
        },
        _ => return None,
    })
}

/// `JP_ANIMAL_TERRAIN_OVERRIDE` (reference line 17405): per-species terrain
/// affinity overrides -- replaces the default `JP_TERRAIN.land` value for
/// that animal on that terrain. `horse` has no overrides (empty in the
/// reference), matching `jpAnimalTerrainMod`'s own fallthrough.
fn jp_animal_terrain_override(animal_key: &str, terrain: &str) -> Option<f64> {
    match (animal_key, terrain) {
        ("camel", "Deep Sand") => Some(0.85),
        ("camel", "Desert Hardpack") => Some(0.95),
        ("camel", "Swamp / Marsh") => Some(0.20),
        ("camel", "Mountain Trails") => Some(0.30),
        ("camel", "Mountain Pass") => Some(0.50),
        ("camel", "Snow / Ice") => Some(0.30),
        ("mule", "Hills") => Some(0.85),
        ("mule", "Rocky Terrain") => Some(0.75),
        ("mule", "Mountain Pass") => Some(0.85),
        ("mule", "Mountain Trails") => Some(0.65),
        ("mule", "Deep Sand") => Some(0.45),
        ("donkey", "Hills") => Some(0.80),
        ("donkey", "Rocky Terrain") => Some(0.70),
        ("donkey", "Mountain Pass") => Some(0.75),
        ("donkey", "Mountain Trails") => Some(0.55),
        ("donkey", "Forest Path") => Some(0.85),
        _ => None,
    }
}

/// `JP_TERRAIN.land` (reference line 17446-17449): the ratio table against
/// "maintained dirt/trade road = 1.00".
pub fn jp_terrain_land_mod(terrain: &str) -> f64 {
    match terrain {
        "Paved Road" => 1.50,
        "Dirt Track" => 1.00,
        "Open Plains" => 0.95,
        "Forest Path" => 0.75,
        "Hills" => 0.70,
        "Rocky Terrain" => 0.50,
        "Mountain Pass" => 0.65,
        "Mountain Trails" => 0.45,
        "Swamp / Marsh" => 0.40,
        "Desert Hardpack" => 0.80,
        "Deep Sand" => 0.50,
        "Snow / Ice" => 0.55,
        "Ruins / Debris" => 0.50,
        _ => 1.0,
    }
}

/// `jpAnimalTerrainMod` (reference line 17709, v1.50): the one place an
/// animal's terrain speed modifier is resolved -- its species override if it
/// has one, else the generic land-terrain row.
pub fn jp_animal_terrain_mod(animal_key: &str, terrain: &str) -> f64 {
    jp_animal_terrain_override(animal_key, terrain).unwrap_or_else(|| jp_terrain_land_mod(terrain))
}

/// `JP_BIOMES[...].desertLike`/`.bestAnimals[0]` (reference line 17487) --
/// the two fields `jpBestAnimalForContext` reads, off the one biome record
/// `jp_biome` owns (milestone 4 added the remaining columns; there is no
/// second copy of this table to drift from).
fn jp_biome_desert_like_and_best(biome_key: &str) -> (bool, &'static str) {
    match jp_biome(biome_key) {
        Some(b) => (b.desert_like, b.best_animal),
        None => (false, "mule"),
    }
}

/// `jpLegacyBiomeOf`'s own climate-key fallback table (reference lines
/// 18313-18319, `bIdx===13` branch): the reference's real, already-designed
/// answer to "how does the world's climate-biome id map onto `JP_BIOMES`'
/// legacy V1.915 names" -- not invented here. `biome_id` is this port's own
/// `classify_biome` output (`BIOME_*` constants, `cartalith-civ`); the
/// reference's `classifyBiome(T,M)` keys (`ice`/`tundra`/`boreal`/`conifer`/
/// `tempForest`/`tempRain`/`grass`/`savanna`/`shrub`/`desert`/`tropDry`/
/// `tropWet`) are the exact same climate-biome scheme this port already
/// golden-verified `classify_biome` against -- confirmed by reading both
/// side by side, not assumed. `desert` splits on temperature exactly as the
/// reference does (`T<10?"Cold Desert / Badlands":"Hot Desert"`). Water
/// biomes (`BIOME_OCEAN`/`BIOME_LAKE`) have no JP land-biome meaning and fall
/// through to the reference's own default, `"Temperate Forest"`.
pub fn jp_biome_key(biome_id: u8, temp_c: f64) -> &'static str {
    match biome_id {
        BIOME_ICE | BIOME_TUNDRA => "Tundra / Polar",
        BIOME_BOREAL | BIOME_CONIFER => "Boreal Taiga",
        BIOME_TEMP_FOREST | BIOME_TEMP_RAIN => "Temperate Forest",
        BIOME_GRASS | BIOME_SAVANNA => "Steppe / Grassland",
        BIOME_SHRUB => "Mediterranean Scrub",
        BIOME_DESERT => {
            if temp_c < 10.0 {
                "Cold Desert / Badlands"
            } else {
                "Hot Desert"
            }
        }
        BIOME_TROP_DRY | BIOME_TROP_WET => "Tropical Jungle",
        _ => "Temperate Forest",
    }
}

/// A recommended animal and the one-line reason the planner shows for it.
#[derive(Debug, Clone, PartialEq)]
pub struct AnimalPick {
    pub key: &'static str,
    pub reason: String,
}

/// `jpBestAnimalForContext` (reference line 17713): terrain-specific rules
/// take priority over biome (v1.50 audit fix -- Mountain Pass/Hills used to
/// fall through to the biome branch and let a dry biome pick a camel on
/// terrain the table itself rates worst there), then biome aridity, then the
/// biome's own preferred-animals list, then a versatile default.
pub fn jp_best_animal_for_context(terrain: &str, biome_key: &str) -> AnimalPick {
    if terrain == "Deep Sand" || terrain == "Desert Hardpack" {
        return AnimalPick {
            key: "camel",
            reason: "camels dominate desert travel — water efficiency and load stability on sand."
                .to_string(),
        };
    }
    if terrain == "Mountain Trails"
        || terrain == "Rocky Terrain"
        || terrain == "Mountain Pass"
        || terrain == "Hills"
    {
        return AnimalPick { key: "mule", reason: "mules are sure-footed and rated for rough/upland terrain where horses and camels falter.".to_string() };
    }
    if terrain == "Swamp / Marsh" {
        return AnimalPick { key: "donkey", reason: "donkeys handle marginal footing with light loads — wagons and horses cannot operate here.".to_string() };
    }
    if terrain == "Open Plains" && biome_key == "Steppe / Grassland" {
        return AnimalPick { key: "horse", reason: "horses are the historical steppe transport — speed and grazing efficiency on open grass.".to_string() };
    }
    if terrain == "Snow / Ice" {
        return AnimalPick { key: "mule", reason: "mules tolerate cold and rough surfaces better than horses; donkeys struggle in deep snow.".to_string() };
    }
    if terrain == "Forest Path" {
        return AnimalPick {
            key: "mule",
            reason: "mules carry well through narrow forest tracks where wagons cannot enter."
                .to_string(),
        };
    }
    let (desert_like, best) = jp_biome_desert_like_and_best(biome_key);
    if desert_like {
        return AnimalPick {
            key: "camel",
            reason: "arid biome — camels minimise water consumption and tolerate heat.".to_string(),
        };
    }
    if !biome_key.is_empty() {
        let label = jp_animal_stats(best)
            .map(|a| a.label)
            .unwrap_or(best)
            .to_lowercase();
        return AnimalPick {
            key: best,
            reason: format!("{label}s are the typical workhorses for this biome."),
        };
    }
    AnimalPick {
        key: "mule",
        reason: "mules are the versatile default — workable across most temperate terrain."
            .to_string(),
    }
}

/// `jpPickSpeciesForRoute`'s land-stage input (reference's own per-stage
/// `{terrain, biome, km}` shape, milestone 5's `_jpDeriveStages` output --
/// taken here as a caller-supplied slice rather than requiring that
/// milestone to exist yet, same "ship the primitive ahead of the
/// orchestration" precedent as milestone 1).
#[derive(Debug, Clone, PartialEq)]
pub struct LandStage {
    pub terrain: String,
    pub biome_key: String,
    pub km: f64,
}

/// `JP_BOTTLENECK_PENALTY`/`JP_BOTTLENECK_MIN_SHARE` (reference line 17770).
const JP_BOTTLENECK_PENALTY: f64 = 0.20;
/// A stage is only a bottleneck candidate if it is at least this share (10%) of
/// the route's land kilometres (reference line 17770, where `jpPickSpeciesForRoute`
/// tests `km/totalKm < JP_BOTTLENECK_MIN_SHARE`). The value is the reference's own.
const JP_BOTTLENECK_MIN_SHARE: f64 = 0.10;

/// The animal `jp_pick_species_for_route` chose for a whole route, the reason, and
/// `switched` when a bottleneck stage overrode the plurality vote (else `None`).
#[derive(Debug, Clone, PartialEq)]
pub struct SpeciesPick {
    pub key: &'static str,
    pub reason: String,
    pub switched: Option<SpeciesSwitch>,
}

/// Record of a bottleneck override: the plurality animal `from`, the animal `to`
/// that replaced it, the terrain and kilometres of the worst stage, and `penalty`,
/// the fraction of the best animal's pace that `from` loses there (0.2 = 20%).
#[derive(Debug, Clone, PartialEq)]
pub struct SpeciesSwitch {
    pub from: &'static str,
    pub to: &'static str,
    pub terrain: String,
    pub km: f64,
    pub penalty: f64,
}

/// `jpPickSpeciesForRoute` (reference line 17771, v1.50 bottleneck veto): a
/// km-weighted plurality vote across every land stage, overridden only when
/// one stage is a genuine bottleneck for the elected animal (materially
/// worse than the best available AND a real share of the route) -- then the
/// whole route switches to whichever animal minimises total travel time.
pub fn jp_pick_species_for_route(land_stages: &[LandStage]) -> SpeciesPick {
    if land_stages.is_empty() {
        return SpeciesPick {
            key: "mule",
            reason: "no land stages on this route — mule is the versatile default.".to_string(),
            switched: None,
        };
    }
    let total_km: f64 = land_stages.iter().map(|s| s.km.max(0.01)).sum();

    let mut tally: std::collections::HashMap<&'static str, f64> = std::collections::HashMap::new();
    let mut reason_of: std::collections::HashMap<&'static str, String> =
        std::collections::HashMap::new();
    let mut reason_km: std::collections::HashMap<&'static str, f64> =
        std::collections::HashMap::new();
    for s in land_stages {
        let pick = jp_best_animal_for_context(&s.terrain, &s.biome_key);
        let km = s.km.max(0.01);
        *tally.entry(pick.key).or_insert(0.0) += km;
        if km > *reason_km.get(pick.key).unwrap_or(&0.0) {
            reason_km.insert(pick.key, km);
            reason_of.insert(pick.key, pick.reason.clone());
        }
    }
    let naive = *tally
        .iter()
        .max_by(|a, b| a.1.partial_cmp(b.1).unwrap())
        .map(|(k, _)| k)
        .unwrap();

    let time_for = |a: &str| -> f64 {
        land_stages
            .iter()
            .map(|s| s.km.max(0.01) / jp_animal_terrain_mod(a, &s.terrain).max(0.05))
            .sum()
    };

    let mut worst: Option<(String, f64, f64)> = None; // (terrain, km, penalty)
    for s in land_stages {
        let km = s.km.max(0.01);
        if km / total_km < JP_BOTTLENECK_MIN_SHARE {
            continue;
        }
        let mine = jp_animal_terrain_mod(naive, &s.terrain);
        let best = JP_ANIMAL_KEYS
            .iter()
            .map(|a| jp_animal_terrain_mod(a, &s.terrain))
            .fold(f64::MIN, f64::max);
        let penalty = if best > 0.0 {
            (best - mine) / best
        } else {
            0.0
        };
        if penalty >= JP_BOTTLENECK_PENALTY && worst.as_ref().is_none_or(|w| penalty > w.2) {
            worst = Some((s.terrain.clone(), km, penalty));
        }
    }
    let Some((worst_terrain, worst_km, worst_penalty)) = worst else {
        return SpeciesPick {
            key: naive,
            reason: reason_of.get(naive).cloned().unwrap_or_default(),
            switched: None,
        };
    };

    let winner = *JP_ANIMAL_KEYS
        .iter()
        .min_by(|a, b| time_for(a).partial_cmp(&time_for(b)).unwrap())
        .unwrap();
    if winner == naive {
        return SpeciesPick {
            key: naive,
            reason: reason_of.get(naive).cloned().unwrap_or_default(),
            switched: None,
        };
    }
    let winner_label = jp_animal_stats(winner)
        .map(|a| a.label)
        .unwrap_or(winner)
        .to_lowercase();
    let naive_label = jp_animal_stats(naive)
        .map(|a| a.label)
        .unwrap_or(naive)
        .to_lowercase();
    SpeciesPick {
        key: winner,
        reason: format!(
            "{winner_label}s are chosen for the whole route because of {} km of {worst_terrain} — a {naive_label} loses {}% of its pace there.",
            worst_km.round() as i64,
            (worst_penalty * 100.0).round() as i64
        ),
        switched: Some(SpeciesSwitch {
            from: naive,
            to: winner,
            terrain: worst_terrain,
            km: worst_km,
            penalty: worst_penalty,
        }),
    }
}

/// `jpResolveMount` (reference line 17687): the slowest animal in the train
/// sets the mounted pace (a column moves at its slowest member). Caller
/// supplies the plan's own animal counts and mount-animal override, rather
/// than the full JS `plan` object.
pub fn jp_resolve_mount(
    animal_counts: &std::collections::HashMap<&str, i32>,
    mount_animal_override: Option<&str>,
) -> &'static str {
    let present: Vec<&str> = JP_ANIMAL_KEYS
        .iter()
        .copied()
        .filter(|k| *animal_counts.get(k).unwrap_or(&0) > 0)
        .collect();
    if !present.is_empty() {
        return present
            .into_iter()
            .reduce(|s, k| {
                let s_speed = jp_animal_stats(s)
                    .map(|a| a.mounted_speed_kmh)
                    .unwrap_or(f64::MAX);
                let k_speed = jp_animal_stats(k)
                    .map(|a| a.mounted_speed_kmh)
                    .unwrap_or(f64::MAX);
                if k_speed < s_speed { k } else { s }
            })
            .unwrap();
    }
    match mount_animal_override {
        Some(k) if JP_ANIMAL_KEYS.contains(&k) => {
            JP_ANIMAL_KEYS.iter().find(|&&a| a == k).copied().unwrap()
        }
        _ => "horse",
    }
}

/// `JP_SHIPS` (reference line 17318): the vessel roster.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShipStats {
    pub speed_kmh: f64,
    pub cargo_kg: f64,
    pub crew: u32,
    pub river: bool,
    pub sea: bool,
    pub open_sea: bool,
    pub invalid_water: &'static [&'static str],
}

pub const JP_VESSEL_PREFERENCE: [&str; 11] = [
    "Fishing Vessel",
    "Keelboat",
    "River Barge",
    "Dhow",
    "Cog",
    "Caravel",
    "River Galley",
    "Longship",
    "Fluyt",
    "Carrack",
    "Galleon",
];

/// The reference's `JP_SHIPS` row for a vessel name (line 17318), or `None` for an
/// unknown name. The figures are the reference's own, taken as given. A caller that
/// wants the user's custom vessels goes through `resolve_ship_stats`.
pub fn jp_ship_stats(name: &str) -> Option<ShipStats> {
    Some(match name {
        "River Barge" => ShipStats {
            speed_kmh: 2.0,
            cargo_kg: 30000.0,
            crew: 12,
            river: true,
            sea: false,
            open_sea: false,
            invalid_water: &["River with Rapids"],
        },
        "Keelboat" => ShipStats {
            speed_kmh: 4.0,
            cargo_kg: 8000.0,
            crew: 8,
            river: true,
            sea: true,
            open_sea: false,
            invalid_water: &[],
        },
        "River Galley" => ShipStats {
            speed_kmh: 5.0,
            cargo_kg: 3000.0,
            crew: 30,
            river: true,
            sea: false,
            open_sea: false,
            invalid_water: &["River with Rapids"],
        },
        "Fishing Vessel" => ShipStats {
            speed_kmh: 8.0,
            cargo_kg: 1500.0,
            crew: 4,
            river: false,
            sea: true,
            open_sea: false,
            invalid_water: &["Open Sea", "Rough Open Sea"],
        },
        "Longship" => ShipStats {
            speed_kmh: 11.0,
            cargo_kg: 5000.0,
            crew: 40,
            river: true,
            sea: true,
            open_sea: true,
            invalid_water: &[],
        },
        "Cog" => ShipStats {
            speed_kmh: 10.0,
            cargo_kg: 80000.0,
            crew: 20,
            river: false,
            sea: true,
            open_sea: true,
            invalid_water: &[],
        },
        "Dhow" => ShipStats {
            speed_kmh: 12.0,
            cargo_kg: 20000.0,
            crew: 15,
            river: false,
            sea: true,
            open_sea: true,
            invalid_water: &[],
        },
        "Caravel" => ShipStats {
            speed_kmh: 13.0,
            cargo_kg: 30000.0,
            crew: 20,
            river: false,
            sea: true,
            open_sea: true,
            invalid_water: &[],
        },
        "Carrack" => ShipStats {
            speed_kmh: 11.0,
            cargo_kg: 200000.0,
            crew: 80,
            river: false,
            sea: true,
            open_sea: true,
            invalid_water: &[],
        },
        "Galleon" => ShipStats {
            speed_kmh: 13.0,
            cargo_kg: 300000.0,
            crew: 150,
            river: false,
            sea: true,
            open_sea: true,
            invalid_water: &[],
        },
        "Fluyt" => ShipStats {
            speed_kmh: 11.0,
            cargo_kg: 250000.0,
            crew: 50,
            river: false,
            sea: true,
            open_sea: true,
            invalid_water: &[],
        },
        _ => return None,
    })
}

/// Whether the hull can work this water category at all: `"river"` needs
/// `ship.river`, `"sea"` needs `ship.sea`, and any other category is refused. The
/// finer per-water test (rapids, open sea) is `jp_vessel_water_block`'s.
fn jp_ship_mode_ok(ship: &ShipStats, cat: &str) -> bool {
    match cat {
        "river" => ship.river,
        "sea" => ship.sea,
        _ => false,
    }
}

/// `JP_WATER_WINDOW` (reference line 17459): hours actually under way per
/// day, by water type.
pub fn jp_water_window(cat: &str, terrain: &str) -> f64 {
    let hit = match (cat, terrain) {
        ("sea", "Sheltered Bay") => Some(9.0),
        ("sea", "Coastal Waters") => Some(11.0),
        ("sea", "Open Sea") => Some(22.0),
        ("sea", "Rough Open Sea") => Some(22.0),
        ("river", "Calm River") => Some(12.0),
        ("river", "Moderate River") => Some(12.0),
        ("river", "River with Shallows") => Some(11.0),
        ("river", "River Delta") => Some(11.0),
        ("river", "River with Rapids") => Some(9.0),
        _ => None,
    };
    hit.unwrap_or(11.0)
}

/// `JP_TERRAIN.river`/`.sea` (reference lines 17450-17451): the structural
/// water-type speed modifier (wind/current is a separate axis, not double-
/// counted here).
fn jp_terrain_water_mod(cat: &str, terrain: &str) -> f64 {
    match (cat, terrain) {
        ("river", "Calm River") => 1.00,
        ("river", "Moderate River") => 0.90,
        ("river", "River with Shallows") => 0.75,
        ("river", "River Delta") => 0.65,
        ("river", "River with Rapids") => 0.50,
        ("sea", "Sheltered Bay") => 0.38,
        ("sea", "Coastal Waters") => 0.60,
        ("sea", "Open Sea") => 0.55,
        ("sea", "Rough Open Sea") => 0.20,
        _ => 1.0,
    }
}

/// `_jpVesselWaterBlock` (reference line 17956): why (if at all) a vessel
/// cannot enter this water -- the single source of truth both the auto-
/// picker and the manual-plan validator read from.
pub fn jp_vessel_water_block(
    ship: &ShipStats,
    cat: &str,
    terrain: &str,
    vessel_name: &str,
) -> Option<String> {
    if !jp_ship_mode_ok(ship, cat) {
        let water = if cat == "river" {
            "rivers/lakes"
        } else {
            "the open sea"
        };
        return Some(format!("{vessel_name} cannot operate on {water}."));
    }
    if cat == "sea" && !ship.open_sea && (terrain == "Open Sea" || terrain == "Rough Open Sea") {
        return Some(format!(
            "{vessel_name} is not rated for open-sea conditions on this leg."
        ));
    }
    if ship.invalid_water.contains(&terrain) {
        return Some(format!("{vessel_name} cannot navigate {terrain}."));
    }
    None
}

/// `jpVesselDayKm` (reference line 17975, v1.51): real per-day distance for
/// one vessel on one water type -- cruise × sailing window × terrain
/// fraction of cruise realised. `None` when the vessel cannot enter at all
/// (same verdict `jp_vessel_water_block` gives).
pub fn jp_vessel_day_km(ship_name: &str, cat: &str, terrain: &str) -> Option<f64> {
    let ship = jp_ship_stats(ship_name)?;
    if !jp_ship_mode_ok(&ship, cat) {
        return None;
    }
    if jp_vessel_water_block(&ship, cat, terrain, ship_name).is_some() {
        return None;
    }
    let win = jp_water_window(cat, terrain);
    let t_mod = jp_terrain_water_mod(cat, terrain);
    Some(ship.speed_kmh * win * t_mod)
}

/// One hull's row of the vessel matrix: its cruise speed (km/h), cargo (kg) and
/// crew, how many of the water types in `JP_WATER_TERRAINS` it can enter
/// (`waters_usable`), its best km per day and the water type that gives it, and a
/// short `range` string such as `"river+sea"` (with `" (open-sea rated)"` added for
/// an open-sea hull).
#[derive(Debug, Clone, PartialEq)]
pub struct VesselMatrixRow {
    pub name: &'static str,
    pub cruise_kmh: f64,
    pub cargo_kg: f64,
    pub crew: u32,
    pub waters_usable: usize,
    pub best_kmday: f64,
    pub best_water: Option<&'static str>,
    pub range: String,
}

/// The fastest hull on one water type: its name and km per day. Both are `None`
/// when no hull can enter that water.
#[derive(Debug, Clone, PartialEq)]
pub struct VesselMatrixBest {
    pub name: Option<&'static str>,
    pub kmday: Option<f64>,
}

/// Every `(cat, terrain)` water type [`jp_vessel_matrix`] rates a hull
/// against, **in the reference's own physical order** -- rivers calm to
/// rapids, seas sheltered to rough.
///
/// Public because that order is presentation-critical and cannot be recovered
/// from the data. These were two private `const`s inside `jp_vessel_matrix`
/// until 2026-08-26, so the first renderer to draw the matrix
/// (`journey_planner_view.gd`, `PARITY_AUDIT.md` §23 F13) had nothing to sort
/// its columns by except the key itself, and drew "Calm River, Moderate River,
/// River Delta, River with Rapids, River with Shallows" -- alphabetical, which
/// puts the rapids before the shallows and reads as noise. A caller that wants
/// the matrix almost always wants this too.
pub const JP_WATER_TERRAINS: [(&str, &str); 9] = [
    ("river", "Calm River"),
    ("river", "Moderate River"),
    ("river", "River with Shallows"),
    ("river", "River Delta"),
    ("river", "River with Rapids"),
    ("sea", "Sheltered Bay"),
    ("sea", "Coastal Waters"),
    ("sea", "Open Sea"),
    ("sea", "Rough Open Sea"),
];

/// **Ruling IP** (HT-3): the hulls the rebalanced table adds, offered on river
/// legs only for a journey with `JpPlan::hull_table_io` ([`jp_ship_stats_io`]).
/// Never in [`JP_VESSEL_PREFERENCE`], so the reference's roster, its vessel matrix
/// and every journey with the switch off never see them.
pub const JP_IO_NEW_HULLS: [&str; 3] = ["Flatboat", "Dugout", "Raft"];

/// **Ruling IP** (HQ2): a hull works a channel stage only where the stage's depth
/// is at least its draft times this: `1.5`. A labelled judgement
/// (`HULL_TABLE_SCOPE.md` §4): [`river_class::depth_m`] is a mean-flow depth, and
/// low water and the keel's clearance need more than the bare draft.
pub const DRAFT_MARGIN: f64 = 1.5;

/// **Ruling IP follow-up**: what one person aboard weighs against a hull's hold, kg, with
/// `JpPlan::hull_pax_io`: `70`, a labelled judgement (an adult's mass; the reference's own
/// 30 kg `JP_HUMAN_PORTER` is what a person *carries*, not what they weigh). Read only for
/// the passengers (`JpParty::group_size`): the hull's crew is inside its table hold. At 70 kg
/// the Dugout's 600 kg hold carries about 8 passengers, the Raft's and River Galley's 3 t
/// about 40, the Longship's 5 t about 65 and the Keelboat's 12 t about 150.
pub const JP_PERSON_KG: f64 = 70.0;

/// **Ruling JY item 5** (owner, 2026-12-12; range set by the owner's follow-up of 2026-12-13,
/// `LARGE_ITEM_RULINGS.md` Ruling JY item 5 follow-up, *"Wider, 6-40"*): the fewest people in a
/// party the Longship is offered to, `6`. The source of the number is the owner's decision, not a
/// measurement. Background it widens from (the first build, `8805654d`, had `12`): the smallest crew
/// a Viking-ship replica is on record as sailing was 12 men on the 1893 Gokstad copy *Viking*
/// [recalled, not opened]; the owner chose to admit smaller parties than that. The table's own 40
/// hands ([`jp_ship_stats`], crew 40) are paid for whatever the party, so this does not change the
/// Longship's speed or cost; it only decides which parties the planner offers it to. Never read by
/// the water calculation (a leg already saved with a Longship keeps sailing it).
pub const LONGSHIP_PARTY_MIN: i64 = 6;

/// **Ruling JY item 5** (owner follow-up, 2026-12-13, *"Wider, 6-40"*): the most people in a party
/// the Longship is offered to, `40`. The source of the number is the owner's decision. Background
/// it widens from (the first build had `30`): Skuldelev 2, the ocean longship, carried a crew of
/// 65-70 [cited: Viking Ship Museum Roskilde, and Wikipedia "Skuldelev ships", the same rows as
/// `HULL_TABLE_SCOPE.md` §3]; the table's own crew of 40 is already aboard, which left room for
/// about 25-30 passengers. The Gokstad ship (32 oars, about 35-70 aboard) and Roskilde 6 (about
/// 100 aboard) are the same order [recalled, not opened]. 40 is the table's crew figure, so it
/// reads as "a party up to the size of the crew it already pays for", above the historical
/// 25-30 room: the owner's call, taken knowing that. A hold-by-weight limit already stops the
/// Longship near 65 passengers ([`JP_PERSON_KG`]); this is the tighter limit.
pub const LONGSHIP_PARTY_MAX: i64 = 40;

/// **Ruling JY item 5**: whether the Longship suits a party of `people`: a party of
/// [`LONGSHIP_PARTY_MIN`] to [`LONGSHIP_PARTY_MAX`] inclusive. Read only where hulls are
/// offered and recommended (`river_stretch::jp_rank_river_vessels`), never by the water
/// calculation, so a journey that already sails a Longship still plans it unchanged. The
/// table's speed is not read here and does not change.
pub fn longship_suits_party(people: i64) -> bool {
    (LONGSHIP_PARTY_MIN..=LONGSHIP_PARTY_MAX).contains(&people)
}

/// **Ruling IP** (HQ4): the River Barge's ground speed upstream, km/h, towed from
/// the bank: `3.0`, the scope's horse-towing figure (§3, about 3-4 km/h and
/// 20-30 km a day; recalled, labelled). There is no towpath model, so the barge
/// is towed everywhere at this speed and the trace says so.
pub const TOW_KMH: f64 = 3.0;

/// **Ruling IP** (HT-3, bar H5): hours a day a downstream-only hull (Flatboat,
/// Raft) is under way: `16`. A labelled judgement from the cited flatboat day
/// (Encyclopedia.com "Flatboats and Keelboats": 40-52 miles, 64-84 km, a day at
/// 3-5 mph with the current, so 13-17 h afloat; the boats drifted by night where
/// the river allowed). At a 1 m/s current plus the Flatboat's 1 km/h of steering
/// that is 73.6 km a day.
pub const DRIFT_HOURS: f64 = 16.0;

/// **Ruling IP**: how a hull goes upstream on a river with the rebalanced table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JpUpstream {
    /// Under its own power (rowed, poled, paddled), tracked from the bank where
    /// the current beats it (Ruling IM).
    Own,
    /// Only by towing from the bank at [`TOW_KMH`] (the River Barge, HQ4).
    Towed,
    /// Never: downstream only (the Flatboat and the Raft, HQ3).
    Never,
}

/// **Ruling IP**: what the rebalanced table adds to a river hull's `ShipStats`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JpHullIo {
    /// The hull's speed through the water on a river stage, km/h, where it differs
    /// from its table speed (the Longship rowed, HQ1); `None` for a hull whose one
    /// speed is a river speed.
    pub river_kmh: Option<f64>,
    /// Draft, m, gated at [`DRAFT_MARGIN`] on the stage's depth (HQ2).
    pub draft_m: f64,
    pub upstream: JpUpstream,
}

/// **Ruling IP**: the draft, river speed and upstream rule of a river hull with the
/// rebalanced table, or `None` for a hull it does not model (a sea hull, which
/// never works a river; a Travel Library custom hull). Figures are
/// `HULL_TABLE_SCOPE.md` §4's, each with its source there: the Longship rowed at
/// about 3 kn (Viking Ship Museum Roskilde, Skuldelev 3 and 5) with a 0.8 m draft
/// between Skuldelev 5 (0.6) and 2 (1.0); the Keelboat's 0.9 m (Lewis and
/// Clark's keelboat, about 3 ft); the Flatboat's 0.7 m (2-3 ft, cited); the River
/// Galley's, Barge's, Raft's and Dugout's labelled or recalled.
pub fn jp_hull_io(name: &str) -> Option<JpHullIo> {
    let (river_kmh, draft_m, upstream) = match name {
        "Longship" => (Some(5.5), 0.8, JpUpstream::Own),
        "River Galley" => (None, 0.8, JpUpstream::Own),
        "Keelboat" => (None, 0.9, JpUpstream::Own),
        "River Barge" => (None, 1.2, JpUpstream::Towed),
        "Flatboat" => (None, 0.7, JpUpstream::Never),
        "Raft" => (None, 0.3, JpUpstream::Never),
        "Dugout" => (None, 0.3, JpUpstream::Own),
        _ => return None,
    };
    Some(JpHullIo { river_kmh, draft_m, upstream })
}

/// **Ruling IP**: the roster row of `name` with the rebalanced table
/// (`HULL_TABLE_SCOPE.md` §4): the Keelboat's hold 12 t (HQ6, the cited Lewis and
/// Clark boat), the River Barge at its towed 3 km/h with 6 crew, and the three new
/// hulls; every other row is [`jp_ship_stats`]'. The Flatboat's 40 t hold and 4
/// crew are cited (Encyclopedia.com, 30-50 t, 4-5 crew); its 1 km/h is steering
/// way, a labelled judgement. The Raft (0.5 km/h, 3 t, 3 crew) and the Dugout
/// (5 km/h paddled, 600 kg, 3 crew) are recalled, labelled. None of them goes to
/// sea. Must never be read for a journey with the switch off.
pub fn jp_ship_stats_io(name: &str) -> Option<ShipStats> {
    let river = |speed_kmh: f64, cargo_kg: f64, crew: u32, invalid_water: &'static [&'static str]| ShipStats {
        speed_kmh,
        cargo_kg,
        crew,
        river: true,
        sea: false,
        open_sea: false,
        invalid_water,
    };
    match name {
        "Keelboat" => jp_ship_stats(name).map(|s| ShipStats { cargo_kg: 12000.0, ..s }),
        "River Barge" => Some(river(3.0, 30000.0, 6, &["River with Rapids"])),
        "Flatboat" => Some(river(1.0, 40000.0, 4, &["River with Rapids"])),
        "Raft" => Some(river(0.5, 3000.0, 3, &["River with Rapids"])),
        "Dugout" => Some(river(5.0, 600.0, 3, &[])),
        _ => jp_ship_stats(name),
    }
}

/// `jpVesselMatrix` (reference line 17984): every vessel × every water type,
/// plus which vessel is fastest on each one -- "what is actually fast HERE",
/// not the same vessel everywhere.
///
/// Builds the vessel matrix: one `VesselMatrixRow` per hull in
/// `JP_VESSEL_PREFERENCE`, and, per water type, the fastest hull there. Ties go to
/// the earlier hull in `JP_VESSEL_PREFERENCE`, since the comparison is a strict
/// `>`. A hull that cannot enter a water type contributes nothing to it. Pure data;
/// it reads only the static tables.
pub fn jp_vessel_matrix() -> (
    Vec<VesselMatrixRow>,
    std::collections::HashMap<(&'static str, &'static str), VesselMatrixBest>,
) {
    let waters: Vec<(&str, &str)> = JP_WATER_TERRAINS.to_vec();

    let mut rows = Vec::with_capacity(JP_VESSEL_PREFERENCE.len());
    for &name in JP_VESSEL_PREFERENCE.iter() {
        let ship =
            jp_ship_stats(name).expect("JP_VESSEL_PREFERENCE names are all real JP_SHIPS keys");
        let cells: Vec<(&str, &str, Option<f64>)> = waters
            .iter()
            .map(|&(cat, terrain)| (cat, terrain, jp_vessel_day_km(name, cat, terrain)))
            .collect();
        let usable: Vec<&(&str, &str, Option<f64>)> =
            cells.iter().filter(|c| c.2.is_some()).collect();
        let best_kmday = usable.iter().filter_map(|c| c.2).fold(0.0_f64, f64::max);
        let best_water = usable
            .iter()
            .max_by(|a, b| a.2.unwrap().partial_cmp(&b.2.unwrap()).unwrap())
            .map(|c| c.1);
        let mut modes: Vec<&str> = Vec::new();
        if ship.river {
            modes.push("river");
        }
        if ship.sea {
            modes.push("sea");
        }
        modes.sort_unstable();
        let range = modes.join("+")
            + if ship.open_sea {
                " (open-sea rated)"
            } else {
                ""
            };
        rows.push(VesselMatrixRow {
            name,
            cruise_kmh: ship.speed_kmh,
            cargo_kg: ship.cargo_kg,
            crew: ship.crew,
            waters_usable: usable.len(),
            best_kmday,
            best_water,
            range,
        });
    }

    let mut best: std::collections::HashMap<(&str, &str), VesselMatrixBest> =
        std::collections::HashMap::new();
    for &(cat, terrain) in &waters {
        let mut bn: Option<&'static str> = None;
        let mut bv = -1.0_f64;
        for &name in JP_VESSEL_PREFERENCE.iter() {
            if let Some(km) = jp_vessel_day_km(name, cat, terrain)
                && km > bv
            {
                bv = km;
                bn = Some(name);
            }
        }
        best.insert(
            (cat, terrain),
            VesselMatrixBest {
                name: bn,
                kmday: if bv > 0.0 { Some(bv) } else { None },
            },
        );
    }
    (rows, best)
}

/// `_jpVesselFits`'s water-stage input (reference's per-stage `{cat,
/// terrain}` shape).
#[derive(Debug, Clone, PartialEq)]
pub struct WaterStage {
    pub cat: String,
    pub terrain: String,
}

/// `_jpVesselFits` (reference line 18005, v1.23): filters a candidate vessel
/// through the exact same rules the manual-plan validator enforces, so an
/// auto-selected vessel is provably never one the validator would flag.
pub fn jp_vessel_fits(name: &str, water_stages: &[WaterStage]) -> bool {
    let Some(ship) = jp_ship_stats(name) else {
        return false;
    };
    water_stages
        .iter()
        .all(|s| jp_vessel_water_block(&ship, &s.cat, &s.terrain, name).is_none())
}

/// `_jpAutoStageVessel` (reference line 18040): the first vessel (in
/// preference order) that fits one single stage.
pub fn jp_auto_stage_vessel(stage: &WaterStage) -> Option<&'static str> {
    JP_VESSEL_PREFERENCE
        .iter()
        .find(|&&name| jp_vessel_fits(name, std::slice::from_ref(stage)))
        .copied()
}

// ----------------------------------------------------------------------------
// Journey Planner milestone 3 -- physical travel cost (JOURNEY_PLANNER_SCOPE.md).
//
// Two of the eleven functions that scope doc listed for this milestone were
// already shipped by milestone 2, which needed them for its own work and said
// so: `jpWaterWindow` (`jp_water_window`, above) and `jpAnimalTerrainMod`
// (`jp_animal_terrain_mod`, above). Not re-ported.
//
// **Real finding, read out of the reference rather than assumed**: two more --
// `jpCalcLand` (line 18912) and `jpCalcWater` (line 19124) -- are blocked on
// milestone *4*, which this scope doc orders AFTER milestone 3. `jpCalcLand`
// calls `jpCapacity` (line 18177), `jpForaging` (line 18156), `jpAssessResupply`
// (line 18231) and `_jpDesertTierForGap` (line 18727); `jpCalcWater` calls
// `jpAssessResupply` and `jpHumanWaterRate` (line 17626). Every one of those is
// on milestone 4's own list ("Consumption/resupply"), and they are not thin
// shims: `jpCapacity` is the whole seasonal-physiology/draft-shortfall/mount-
// saddlebag mass model, and `jpForaging` reaches into the world's wildlife-
// richness field (`_jpWildlifeForageMod`, line 18134) -- real world context
// this port has not plumbed into the Journey Planner yet. So the dependency
// ordering in `JOURNEY_PLANNER_SCOPE.md` is wrong in one place and is corrected
// there: milestone 4 must land before milestone 3's two stage calculators can.
// Porting them now would mean stubbing out the mass model they are mostly made
// of -- exactly what milestone 2 refused to do for its own four deferrals.
//
// What ships here is the seven that are genuinely self-contained given a
// caller-supplied party/leg summary instead of the full JS `plan`/`jn`
// orchestration object: `jpTrainPace`, `jpSailFactor`, `jpWxWeighted`,
// `jpWeatherFactor`, `jpColumnLengthKm`, `jpColumnFactor` and `jpJourneyCost`
// -- plus the real data they read, including `JP_BIOMES[...].weather` (the
// table the scope doc flagged as "not yet identified as ported or not": it was
// NOT ported, milestone 2 deliberately narrowed `JP_BIOMES` to the two fields
// `jpBestAnimalForContext` reads, so the weather distributions are ported here
// alongside the two functions that consume them).
//
// `jpJourneyCost` (line 18873) turned out portable after reading its real
// signature: the reference's own comment calls it "pure over the plan object --
// no globals, no DOM", and the fields it actually touches are a small, stable
// per-leg summary (`cat`/`km`/`days`/`crew`/`blocked`), a per-stage claimed
// fraction, and the party composition. None of that needs milestone 5 to have
// run; the caller supplies it, the same way milestone 2's functions take a
// caller-supplied stage list.
//
// Golden-verified against the frozen reference: the reference's own source
// lines for all seven functions and their tables were sliced out of
// `reference/Cartalith Gen1 v2.10.html` and evaluated in a bare Node
// `vm.runInContext` (no DOM), and every expected value in the tests below is
// that run's output -- not hand arithmetic. All 48 `jpWxWeighted` cells (12
// biomes x 4 seasons) are checked against it.
// ----------------------------------------------------------------------------

/// The subset of the reference's `plan` object that milestone 3's functions
/// actually read: party composition and cargo. The JS side stores animal
/// counts in a `plan.animals` map and applies `|0` at every read; the counts
/// are a fixed four-species set (`JP_ANIMAL_KEYS`), so they are named fields
/// here rather than a map.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct JpParty {
    pub group_size: i64,
    pub cargo_kg: f64,
    pub donkey: i64,
    pub mule: i64,
    pub camel: i64,
    pub horse: i64,
    pub carts: i64,
    pub wagons: i64,
    pub sleds: i64,
    pub travois: i64,
}

impl JpParty {
    /// The reference's own `(a.donkey|0)+(a.mule|0)+(a.camel|0)+(a.horse|0)`.
    pub fn pack_animals(&self) -> i64 {
        self.donkey + self.mule + self.camel + self.horse
    }

    /// The reference's own `(p.carts|0)+(p.wagons|0)+(p.sleds|0)+(p.travois|0)`.
    pub fn vehicles(&self) -> i64 {
        self.carts + self.wagons + self.sleds + self.travois
    }
}

/// `JP_TRAIN_PACE` (reference line 17302, v1.43): baggage-train base pace
/// (km/h) by slowest carrier -- `travel-speeds.md` §8's travel-day column
/// divided by an 8 h day. Ordering is "what actually carries the load".
const JP_TRAIN_PACE_WAGON: f64 = 2.2;
/// Baggage-train pace (km/h) when a cart is the slowest carrier (reference line 17302, `JP_TRAIN_PACE.cart`). Sleds reuse this value.
const JP_TRAIN_PACE_CART: f64 = 3.6;
/// Baggage-train pace (km/h) when a travois is the slowest carrier (reference line 17302, `JP_TRAIN_PACE.travois`).
const JP_TRAIN_PACE_TRAVOIS: f64 = 3.4;
/// Baggage-train pace (km/h) of a pack-animal train (reference line 17302, `JP_TRAIN_PACE.pack`).
const JP_TRAIN_PACE_PACK: f64 = 4.8;
/// Baggage-train pace (km/h) of a porter-borne train (reference line 17302, `JP_TRAIN_PACE.porter`).
const JP_TRAIN_PACE_PORTER: f64 = 2.6;

/// A baggage train's base pace in km/h and the label naming what limits it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrainPace {
    pub kmh: f64,
    pub label: &'static str,
}

/// `jpTrainPace` (reference line 17303, v1.43): the report's own §5.1 rule --
/// "caravan speed is set by its slowest essential component" -- resolved from
/// what is actually carrying the load. Sleds share the cart pace (the
/// reference's own `JP_TRAIN_PACE.cart` on the sled branch), and porters only
/// set the pace when nothing else is carrying.
pub fn jp_train_pace(party: &JpParty) -> TrainPace {
    if party.wagons > 0 {
        TrainPace {
            kmh: JP_TRAIN_PACE_WAGON,
            label: "wagon-limited",
        }
    } else if party.carts > 0 {
        TrainPace {
            kmh: JP_TRAIN_PACE_CART,
            label: "cart-limited",
        }
    } else if party.sleds > 0 {
        TrainPace {
            kmh: JP_TRAIN_PACE_CART,
            label: "sled-limited",
        }
    } else if party.travois > 0 {
        TrainPace {
            kmh: JP_TRAIN_PACE_TRAVOIS,
            label: "travois-limited",
        }
    } else if party.pack_animals() > 0 {
        TrainPace {
            kmh: JP_TRAIN_PACE_PACK,
            label: "pack-animal",
        }
    } else {
        TrainPace {
            kmh: JP_TRAIN_PACE_PORTER,
            label: "porter-borne",
        }
    }
}

/// `JP_RIG` (reference line 17348, v1.97): sail polars as `[0°, 45°, 90°,
/// 135°, 180°]` speed multipliers, linearly interpolated between control
/// points. Rig class, not per-hull -- at this fidelity the meaningful split is
/// how well a rig works to windward, which is a property of the sail plan.
const JP_RIG_SQUARE: [f64; 5] = [0.00, 0.15, 0.85, 1.00, 0.80];
/// Sail polar for a fore-and-aft rig (reference line 17348): speed multipliers at 0, 45, 90, 135 and 180 degrees to the wind. Points well, so the 45-degree value is high.
const JP_RIG_FOREAFT: [f64; 5] = [0.00, 0.62, 1.00, 0.92, 0.68];
/// Polar for an oared hull: 1.0 at every angle, because wind does not drive it (reference line 17348).
const JP_RIG_OARED: [f64; 5] = [1.00, 1.00, 1.00, 1.00, 1.00];

/// `JP_SHIP_RIG` (reference line 17370), including `jpSailFactor`'s own
/// `||'oared'` fallback: an unknown vessel is wind-neutral rather than
/// penalised by a model that does not apply to it.
fn jp_ship_rig(vessel_name: &str) -> [f64; 5] {
    match vessel_name {
        "Longship" | "Cog" | "Carrack" | "Galleon" | "Fluyt" => JP_RIG_SQUARE,
        "Fishing Vessel" | "Dhow" | "Caravel" => JP_RIG_FOREAFT,
        // "River Barge" / "Keelboat" / "River Galley" are explicitly oared;
        // anything else falls through the reference's own `||'oared'`.
        _ => JP_RIG_OARED,
    }
}

/// `jpSailFactor` (reference line 17378, v1.97): speed multiplier for a vessel
/// at true wind angle `twa_deg` (0 = dead upwind, 180 = dead downwind). A
/// sailing hull is zero in the no-go zone, peaks on a beam-to-broad reach, and
/// falls off again dead downwind -- not a cosine of the wind angle.
///
/// The angle fold mirrors the reference's `Math.abs(((twa%360)+360)%360)`
/// exactly, including Rust's `%` being the same truncated remainder JS uses.
/// A non-finite `twa_deg` returns NaN, which is what the JS produces too
/// (`pts[NaN]` is `undefined`); no real caller feeds one -- both call sites
/// derive the angle from `acos`.
pub fn jp_sail_factor(vessel_name: &str, twa_deg: f64) -> f64 {
    if !twa_deg.is_finite() {
        return f64::NAN;
    }
    let pts = jp_ship_rig(vessel_name);
    let mut a = (((twa_deg % 360.0) + 360.0) % 360.0).abs();
    if a > 180.0 {
        a = 360.0 - a;
    }
    let seg = a / 45.0;
    let i = (seg.floor() as usize).min(3);
    let f = seg - i as f64;
    pts[i] + (pts[i + 1] - pts[i]) * f
}

/// `JP_WEATHER` (reference line 17535) -- and the iteration order
/// `jpWxWeighted`'s `for(const k in JP_WEATHER)` walks, which is load-bearing:
/// the weighted sum below accumulates in exactly this order so the float
/// result matches the reference term for term.
pub const JP_WEATHER_KEYS: [&str; 5] = ["Clear", "Rain", "Storm", "Snow", "Sandstorm"];
/// Speed multiplier for each condition in `JP_WEATHER_KEYS`, in the same order
/// (reference line 17535: Clear 1.00, Rain 0.90, Storm 0.65, Snow 0.50, Sandstorm
/// 0.40). The reference states no source on that line, so treat the values as its
/// judgement, source not recorded.
const JP_WEATHER_MODS: [f64; 5] = [1.00, 0.90, 0.65, 0.50, 0.40];

/// `JP_WEATHER[cond]`, `None` for an unrecognised condition (the reference's
/// `??` fallthrough depends on that distinction).
pub fn jp_weather_mod(condition: &str) -> Option<f64> {
    JP_WEATHER_KEYS
        .iter()
        .position(|&k| k == condition)
        .map(|i| JP_WEATHER_MODS[i])
}

/// `JP_ANIMAL_WEATHER_OVERRIDE` (reference line 17411): per-species weather
/// affinity. `horse` has an empty table in the reference, so it never yields a
/// value -- which is the same observable behaviour as an unknown species, and
/// both of the reference's branches on that distinction converge on the same
/// fallback, so one `Option` lookup is faithful to both.
fn jp_animal_weather_override(animal_key: &str, condition: &str) -> Option<f64> {
    match (animal_key, condition) {
        ("camel", "Sandstorm") => Some(0.70),
        ("camel", "Snow") => Some(0.30),
        ("mule", "Snow") => Some(0.55),
        ("donkey", "Snow") => Some(0.55),
        _ => None,
    }
}

/// `JP_BIOMES[...].weather` (reference line 17487): the per-season weather
/// distribution, as `[Clear, Rain, Storm, Snow, Sandstorm]` percentages
/// summing to 100. Milestone 2 deliberately narrowed its `JP_BIOMES` port to
/// the two fields `jpBestAnimalForContext` reads; this is the column
/// `jpWxWeighted` needs, ported alongside it. The remaining columns
/// (`water`/`forage`/`waterForage`/`grazing`) belong to milestone 4.
///
/// `None` for an unknown biome or season -- the reference's own `?.` chain,
/// which `jpWxWeighted` turns into a flat 1.0.
pub fn jp_biome_weather(biome_key: &str, season: &str) -> Option<[f64; 5]> {
    // Rows are [Spring, Summer, Autumn, Winter], matching `JP_SEASON_ORDER`.
    let by_season: [[f64; 5]; 4] = match biome_key {
        "Temperate Forest" => [
            [50.0, 40.0, 10.0, 0.0, 0.0],
            [70.0, 22.0, 8.0, 0.0, 0.0],
            [45.0, 40.0, 12.0, 3.0, 0.0],
            [30.0, 18.0, 7.0, 45.0, 0.0],
        ],
        "Tropical Jungle" => [
            [35.0, 50.0, 15.0, 0.0, 0.0],
            [55.0, 32.0, 13.0, 0.0, 0.0],
            [25.0, 55.0, 20.0, 0.0, 0.0],
            [60.0, 28.0, 12.0, 0.0, 0.0],
        ],
        "Boreal Taiga" => [
            [40.0, 30.0, 10.0, 20.0, 0.0],
            [65.0, 25.0, 10.0, 0.0, 0.0],
            [35.0, 30.0, 10.0, 25.0, 0.0],
            [20.0, 5.0, 5.0, 70.0, 0.0],
        ],
        "Tundra / Polar" => [
            [30.0, 15.0, 10.0, 45.0, 0.0],
            [50.0, 30.0, 15.0, 5.0, 0.0],
            [25.0, 15.0, 10.0, 50.0, 0.0],
            [10.0, 2.0, 3.0, 85.0, 0.0],
        ],
        "Steppe / Grassland" => [
            [55.0, 25.0, 15.0, 5.0, 0.0],
            [70.0, 15.0, 15.0, 0.0, 0.0],
            [60.0, 20.0, 15.0, 5.0, 0.0],
            [40.0, 5.0, 5.0, 50.0, 0.0],
        ],
        "Mediterranean Scrub" => [
            [65.0, 22.0, 10.0, 0.0, 3.0],
            [88.0, 3.0, 4.0, 0.0, 5.0],
            [60.0, 25.0, 10.0, 0.0, 5.0],
            [48.0, 35.0, 12.0, 0.0, 5.0],
        ],
        "Hot Desert" => [
            [72.0, 3.0, 5.0, 0.0, 20.0],
            [78.0, 0.0, 2.0, 0.0, 20.0],
            [75.0, 4.0, 4.0, 0.0, 17.0],
            [78.0, 6.0, 6.0, 0.0, 10.0],
        ],
        "Cold Desert / Badlands" => [
            [55.0, 10.0, 8.0, 8.0, 19.0],
            [70.0, 15.0, 10.0, 0.0, 5.0],
            [55.0, 15.0, 8.0, 5.0, 17.0],
            [38.0, 5.0, 5.0, 35.0, 17.0],
        ],
        "Mountain Highland" => [
            [35.0, 30.0, 18.0, 17.0, 0.0],
            [55.0, 28.0, 14.0, 3.0, 0.0],
            [35.0, 25.0, 15.0, 25.0, 0.0],
            [15.0, 5.0, 10.0, 70.0, 0.0],
        ],
        "Wetlands / Marshes" => [
            [30.0, 55.0, 13.0, 2.0, 0.0],
            [55.0, 33.0, 12.0, 0.0, 0.0],
            [30.0, 50.0, 15.0, 5.0, 0.0],
            [25.0, 35.0, 10.0, 30.0, 0.0],
        ],
        "Coastal Lowland" => [
            [50.0, 33.0, 15.0, 2.0, 0.0],
            [65.0, 23.0, 10.0, 0.0, 2.0],
            [45.0, 33.0, 20.0, 2.0, 0.0],
            [35.0, 27.0, 15.0, 23.0, 0.0],
        ],
        "Ruined Wastes" => [
            [48.0, 18.0, 14.0, 5.0, 15.0],
            [62.0, 12.0, 13.0, 0.0, 13.0],
            [48.0, 18.0, 14.0, 5.0, 15.0],
            [35.0, 10.0, 10.0, 30.0, 15.0],
        ],
        _ => return None,
    };
    let i = JP_SEASON_ORDER.iter().position(|&s| s == season)?;
    Some(by_season[i])
}

/// `jpWxWeighted` (reference line 17666): the season x biome probability-
/// weighted average weather speed modifier, blending in the pace animal's own
/// weather affinity where it has one. Unknown biome or season returns a flat
/// 1.0, exactly as the reference's `if(!dist) return 1.0` does.
pub fn jp_wx_weighted(biome_key: &str, season: &str, mount_key: Option<&str>) -> f64 {
    let Some(dist) = jp_biome_weather(biome_key, season) else {
        return 1.0;
    };
    let mut t = 0.0;
    for (i, &condition) in JP_WEATHER_KEYS.iter().enumerate() {
        let m = mount_key
            .and_then(|k| jp_animal_weather_override(k, condition))
            .unwrap_or(JP_WEATHER_MODS[i]);
        t += (dist[i] / 100.0) * m;
    }
    t
}

/// `jpWeatherFactor` (reference line 17680, v1.44): `weather_override` is the
/// plan's own control -- `None`/`"auto"`/`""` keeps `jp_wx_weighted`'s
/// probability-weighted average (so a journey that never touches the control
/// is unchanged), while a named `JP_WEATHER` condition forces that single
/// condition for the whole route. A forced condition still reads the pace
/// animal's affinity for it, so a camel train in a forced sandstorm gets
/// 0.70, not the generic 0.40. An unrecognised override falls back to the
/// weighted average (the reference's `??`).
pub fn jp_weather_factor(
    weather_override: Option<&str>,
    biome_key: &str,
    season: &str,
    mount_key: Option<&str>,
) -> f64 {
    let Some(ov) = weather_override.filter(|&o| !o.is_empty() && o != "auto") else {
        return jp_wx_weighted(biome_key, season, mount_key);
    };
    if let Some(m) = mount_key.and_then(|k| jp_animal_weather_override(k, ov)) {
        return m;
    }
    jp_weather_mod(ov).unwrap_or_else(|| jp_wx_weighted(biome_key, season, mount_key))
}

/// `JP_FILES_BY_TERRAIN` (reference line 18744, v1.51): how many people can
/// march abreast on this ground. Unknown terrain gets the reference's own
/// `||3` default.
fn jp_files_by_terrain(terrain: &str) -> f64 {
    match terrain {
        "Paved Road" => 6.0,
        "Dirt Track" => 4.0,
        "Open Plains" => 8.0,
        "Forest Path" => 2.0,
        "Hills" => 3.0,
        "Rocky Terrain" => 2.0,
        "Mountain Pass" => 2.0,
        "Mountain Trails" => 1.0,
        "Swamp / Marsh" => 1.0,
        "Desert Hardpack" => 6.0,
        "Deep Sand" => 4.0,
        "Snow / Ice" => 3.0,
        "Ruins / Debris" => 2.0,
        _ => 3.0,
    }
}

/// Reference lines 18749-18752 (v1.51).
const JP_RANK_SPACING_M: f64 = 1.6;
/// Road length one pack or draft animal occupies, in metres (reference line
/// 18750: "near single file"). The reference tags it `[D]`, a design abstraction,
/// not a measurement.
const JP_ANIMAL_ROAD_M: f64 = 3.0;
/// Road length one cart or wagon occupies, in metres, including its team and the
/// interval behind it (reference line 18751, tagged `[D]` as above).
const JP_VEHICLE_ROAD_M: f64 = 8.0;
/// A column never stops entirely -- it degrades to a crawl.
const JP_COLUMN_FLOOR: f64 = 0.35;

/// `jpColumnLengthKm` (reference line 18754, v1.51): road length the party
/// occupies, in km. People form ranks `files` abreast; animals and vehicles
/// are effectively single file on anything narrower than open ground, so they
/// are divided by at most two files, not the full count.
pub fn jp_column_length_km(party: &JpParty, terrain: &str) -> f64 {
    let files = jp_files_by_terrain(terrain).max(1.0);
    let people = party.group_size.max(1) as f64;
    let animals = party.pack_animals() as f64;
    let vehicles = party.vehicles() as f64;
    let v_files = files.clamp(1.0, 2.0);
    let m = (people / files) * JP_RANK_SPACING_M
        + (animals / v_files) * JP_ANIMAL_ROAD_M
        + (vehicles / v_files) * JP_VEHICLE_ROAD_M;
    m / 1000.0
}

/// `jpColumnFactor` (reference line 18768, v1.51): the fraction of the day's
/// distance that survives the column's own passage -- the tail cannot start
/// until the head has cleared. Deliberately a damping term on the finished
/// daily distance, never another speed multiplier. At caravan scale and below
/// this is ~1.0 (a 30-person caravan is 12 m long).
pub fn jp_column_factor(col_km: f64, raw_daily_km: f64) -> f64 {
    // `!(x > 0.0)`, not `x <= 0.0` -- mirrors the reference's own `!(colKm>0)`
    // including its NaN behaviour, same rationale as `jp_rest_days`.
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    if !(col_km > 0.0) || !(raw_daily_km > 0.0) {
        return 1.0;
    }
    (1.0 - col_km / raw_daily_km).max(JP_COLUMN_FLOOR)
}

/// `JP_COST_*` (reference lines 18864-18871, v1.52-d). Every figure is
/// denominated in DAY-WAGES (one day of unskilled labour), never a currency:
/// the absolute level is meaningless in an invented world, so the
/// historically-grounded part (the Diocletian Price Edict ratios, ~28:5.5:1
/// land:river:sea per tonne-km) stays separate from the part the tool cannot
/// know (a world's money).
const JP_COST_PER_TKM_LAND: f64 = 0.055;
/// River carriage, in day-wages per tonne-km (reference line 18864, from the Edict ratios the doc above names).
const JP_COST_PER_TKM_RIVER: f64 = 0.011;
/// Sea carriage, in day-wages per tonne-km (reference line 18864, from the Edict ratios the doc above names).
const JP_COST_PER_TKM_SEA: f64 = 0.002;
/// One traveller-day of unskilled labour: the unit itself, so exactly 1.0 (reference line 18865).
const JP_COST_WAGE_DAY: f64 = 1.0;
/// A sailor's day, in day-wages; skilled labour (reference line 18866, tagged a design abstraction there).
const JP_COST_CREW_DAY: f64 = 1.4;
/// Hire and upkeep of one pack animal per day, in day-wages (reference line 18867, tagged a design abstraction there).
const JP_COST_ANIMAL_DAY: f64 = 0.35;
/// A cart or wagon per day, in day-wages (reference line 18868, tagged a design abstraction there).
const JP_COST_VEHICLE_DAY: f64 = 0.8;
/// A levy at each political frontier the route crosses, in day-wages (reference line 18869, tagged a design abstraction there).
const JP_COST_TOLL_PER_BORDER: f64 = 6.0;
/// One land-to-water transfer, in day-wages, on top of the time cost the planner already charges (reference line 18870, tagged a design abstraction there).
const JP_COST_TRANSSHIP: f64 = 3.0;

/// One entry of the reference's `plan.results` array, narrowed to the five
/// fields `jpJourneyCost` actually reads (`r.blocked`, `r.cat`, `r.st.km`,
/// `r.crew`, `r.days`). Milestone 3's own `jpCalcLand`/`jpCalcWater` are what
/// will eventually produce these; until then a caller supplies them, the same
/// way milestone 2's functions take a caller-supplied stage list.
#[derive(Debug, Clone, PartialEq)]
pub struct JourneyLeg {
    pub blocked: bool,
    /// `"land"`, `"river"` or `"sea"`; anything else is priced at the land
    /// rate, per the reference's own `?? JP_COST_PER_TKM.land`.
    pub cat: String,
    pub km: f64,
    /// Mandatory crew, water legs only -- the reference only accrues crew days
    /// when `r.cat!=='land' && r.crew`.
    pub crew: u32,
    pub days: f64,
}

/// The cost breakdown `jp_journey_cost` returns, all in day-wages: the `total` and
/// its parts (carriage, wages, crew, upkeep, tolls, transshipment), the number of
/// frontier `borders` counted, the trip `days`, the cargo in tonnes, the
/// per-tonne-km figure (`None` without cargo or distance) and the per-tonne
/// break-even figure (`None` without cargo).
#[derive(Debug, Clone, PartialEq)]
pub struct JourneyCost {
    pub total: f64,
    pub carriage: f64,
    pub wages: f64,
    pub crew: f64,
    pub upkeep: f64,
    pub tolls: f64,
    pub transship: f64,
    pub borders: usize,
    pub days: f64,
    pub cargo_t: f64,
    pub per_tonne_km: Option<f64>,
    /// What the cargo must fetch, per tonne, purely to break even on the trip.
    pub break_even_per_tonne: Option<f64>,
}

/// `jpJourneyCost` (reference line 18873, v1.52-d): cost of a finished plan,
/// in day-wages. The reference's own comment calls it "pure over the plan
/// object -- no globals, no DOM", and that held up on reading: the only inputs
/// are the per-leg summary, the party, the trip totals, and one claimed
/// fraction per stage.
///
/// `claimed_frac` is `plan.stages[i].claimedFrac` -- the fraction of each
/// stage inside claimed territory. A change across the 0.5 line between
/// consecutive stages counts as one political frontier, and therefore one
/// toll. The reference labels that an approximation itself; it is derived from
/// real territory rather than invented, which is why it is kept.
///
/// Returns `None` when there is nothing to price. The reference also bails on
/// `plan.blocked`; that gate belongs to the caller here, since a blocked plan
/// has no legs worth passing in.
pub fn jp_journey_cost(
    party: &JpParty,
    legs: &[JourneyLeg],
    claimed_frac: &[f64],
    total_days: f64,
    total_km: f64,
    transshipments: i64,
) -> Option<JourneyCost> {
    if legs.is_empty() {
        return None;
    }
    let people = party.group_size.max(1) as f64;
    let cargo_t = party.cargo_kg.max(0.0) / 1000.0;

    // Carriage: cargo tonnage over each leg's own distance at that mode's rate.
    let mut carriage = 0.0;
    let mut crew_days = 0.0;
    for leg in legs {
        if leg.blocked {
            continue;
        }
        let rate = match leg.cat.as_str() {
            "river" => JP_COST_PER_TKM_RIVER,
            "sea" => JP_COST_PER_TKM_SEA,
            _ => JP_COST_PER_TKM_LAND,
        };
        carriage += cargo_t * leg.km * rate;
        if leg.cat != "land" && leg.crew > 0 {
            crew_days += leg.crew as f64 * leg.days;
        }
    }

    let wages = people * total_days * JP_COST_WAGE_DAY;
    let crew = crew_days * JP_COST_CREW_DAY;
    let upkeep = (party.pack_animals() as f64 * JP_COST_ANIMAL_DAY
        + party.vehicles() as f64 * JP_COST_VEHICLE_DAY)
        * total_days;

    let borders = claimed_frac
        .windows(2)
        .filter(|w| (w[0] > 0.5) != (w[1] > 0.5))
        .count();
    let tolls = borders as f64 * JP_COST_TOLL_PER_BORDER;
    let transship = transshipments.max(0) as f64 * JP_COST_TRANSSHIP;

    let total = carriage + wages + crew + upkeep + tolls + transship;
    let per_tonne_km = (cargo_t > 0.0 && total_km > 0.0).then(|| total / (cargo_t * total_km));
    let break_even_per_tonne = (cargo_t > 0.0).then(|| total / cargo_t);

    Some(JourneyCost {
        total,
        carriage,
        wages,
        crew,
        upkeep,
        tolls,
        transship,
        borders,
        days: total_days,
        cargo_t,
        per_tonne_km,
        break_even_per_tonne,
    })
}

/// `jpJourneyCost(plan)` at its real call site (reference line 19854): the
/// adaptor from a finished [`JpJourneyPlan`] to [`jp_journey_cost`]'s
/// caller-supplied inputs.
///
/// This is `GUI_GAP_REGISTER.md` **JP-04** — the cost model was ported and
/// golden-tested at milestone 3 and then never called by anything, because
/// [`jp_journey_cost`] takes the per-leg summary rather than the plan. Every
/// value it wants is already a field of the finished plan; this is the
/// three-line mapping that was missing, not new model code.
///
/// `None` on a blocked or empty plan, exactly the reference's own
/// `if(!plan||plan.blocked||!plan.results||!plan.results.length) return null`.
/// `days` is `totalDays ?? days` for the same reason the reference prefers
/// it: wages and upkeep are paid on calendar days, rest days included.
pub fn jp_plan_cost(journey: &JpJourneyPlan, plan: &JpPlan) -> Option<JourneyCost> {
    // `supply_block` (Ruling BS) is a block too: there is no trip to price.
    if journey.blocked_idx.is_some() || journey.supply_block.is_some() || journey.results.is_empty() {
        return None;
    }
    let legs: Vec<JourneyLeg> = journey
        .results
        .iter()
        .map(|r| JourneyLeg {
            blocked: r.calc.is_err(),
            cat: r.cat.clone(),
            km: r.km,
            crew: match &r.calc {
                Ok(JpLegCalc::Water(w)) => w.crew,
                _ => 0,
            },
            days: r.days(),
        })
        .collect();
    let claimed: Vec<f64> = journey.stages.iter().map(|s| s.claimed_frac).collect();
    jp_journey_cost(
        &plan.party,
        &legs,
        &claimed,
        journey.total_days.unwrap_or(journey.days),
        journey.km,
        journey.transshipments,
    )
}

// ----------------------------------------------------------------------------
// Journey Planner milestone 4 -- consumption/resupply (`JOURNEY_PLANNER_SCOPE.md`).
//
// Built here *before* milestone 3's own tail, on the build-order table at the
// head of that document's milestone breakdown: `jpCalcLand`/`jpCalcWater` call
// `jpCapacity`/`jpForaging`/`jpAssessResupply`/`_jpDesertTierForGap`, every one
// of which is milestone 4's. So this block ships milestone 4 *and* closes
// milestone 3 (`jp_calc_land`/`jp_calc_water`) and one of milestone 2's four
// deferrals (`_jp_best_land_transport_for_stage`, which needs nothing beyond
// `jpCalcLand` and a plan -- confirmed by reading reference line 18053, whose
// `eff` parameter is only ever a plan with per-stage overrides merged in).
// `jp_fmt_kg` is milestone 6's, carried here because both stage calculators
// format their blocked-message text with it; the rest of milestone 6 is
// untouched.
//
// **The wildlife-richness decision** (the one piece this scope doc flagged as
// "its own real decision, not a transcription"): `_jpWildlifeForageMod`
// (reference line 18134) samples `currentWildlife().regions[rid].richness` at a
// stage's midpoint cell and compares it with the *world's own* mean richness.
// Checked against this port rather than assumed: `richness` is not NPP and not
// carrying capacity -- `build_npp`/`build_carrying_capacity` (Phase 2
// milestones 4-5, in this same crate) are both real and both *inputs* to it,
// but the quantity itself is a per-ecoregion **species count**
// (`assignWildlife`, reference line 18177 of block 1: `present.length`, a
// biome species roster clipped by `regionRichness`'s species-area x energy x
// heterogeneity x latitude curve). At the time this was written the whole
// ecoregion-segmentation + species-roster subsystem was unported and on no
// Journey Planner milestone, which is why the input arrives from outside.
//
// **That is no longer true, and this comment said otherwise until
// 2026-08-31.** `buildEcoregions`/`regionRichness`/`assignWildlife`/
// `WILD_ROSTERS` are all ported, in this crate, golden-tested:
// `wildlife::build_ecoregions`, `wildlife::region_richness`,
// `wildlife::assign_wildlife`, `wildlife::wild_roster`, assembled by
// `wildlife::current_wildlife`. The caller-supplied shape below is kept
// anyway -- see the paragraph after next for the reason that survives.
//
// It is supplied by the caller, not reached for: `jp_wildlife_forage_mod`
// takes one region's richness and the world mean and returns exactly the
// reference's bounded ratio, `jp_world_mean_richness` computes that mean from a
// caller-supplied region list, and `JpStage::wildlife_forage_mod` carries the
// finished multiplier in place of the reference's `st.mx`/`st.my` grid
// coordinates. Same precedent as `civ_resource_trade_balance`'s caller-supplied
// means, and it preserves the reference's own calibration anchor exactly:
// **1.0 means "no wildlife data", and 1.0 is also what an exactly-average
// region produces**, so the flat `JP_BIOMES.forage` table stays the anchor and
// a caller with no ecoregion data to hand behaves identically to the reference
// running on a world whose wildlife layer was never built.
//
// The reason the closure stayed a closure after `wildlife` landed: this crate
// is stateless (`ARCHITECTURE.md`), and reading a region under a stage
// midpoint needs a segmentation the caller has to retain and invalidate.
// `cartalith-godot`'s `sample_bridge::WildlifeCache` is that retained state,
// and `lib.rs`'s `jp_compute` call site passes a live
// `|mx, my| wildlife.forage_mod(mx, my)` -- so `1.0` is now a genuine fallback
// (no civilisation layer, no region under the midpoint, world mean of zero)
// rather than the only answer this port can give.
//
// Golden-verified against the frozen reference: lines 17297-19206 were sliced
// out of `reference/Cartalith Gen1 v2.10.html` and evaluated in a bare Node
// `vm.runInContext` with no DOM (same harness technique milestone 3 used), and
// every expected value in the tests below -- including all eleven `jpCalcLand`
// cases and all seven `jpCalcWater` cases, verdict strings and all -- is that
// run's output rather than hand arithmetic.
//
// Not wired to any caller: no `#[func]`, no `compute_civilisation()`
// integration, per the scope doc's own "Out of scope for all milestones".
// ----------------------------------------------------------------------------

/// `jpFmtKg` (reference line 17605, milestone 6's, needed here): mass as a
/// human-readable string. `Math.round`/`toFixed` are JS's own
/// round-half-away-from-zero, not Rust's round-half-to-even -- see `js_fixed`.
pub fn jp_fmt_kg(kg: f64) -> String {
    if kg >= 1000.0 {
        format!("{} t", js_fixed(kg / 1000.0, 1))
    } else {
        format!("{} kg", (kg + 0.5).floor())
    }
}

// JS `Number.prototype.toFixed`, which rounds a decimal tie to the larger n
// (away from zero) where Rust's `{:.N}` rounds half to even. Used for
// verdict/blocked-message text, which the goldens below compare against the
// reference's own strings. `JS_SEMANTICS_AUDIT.md` §3.4: this was the correct
// one of the two independent `toFixed` ports, and it is the one that moved.
use cartalith_jsmath::js_fixed;

/// `JP_BIOMES` (reference line 17487), the four columns milestones 2 and 3
/// each deliberately left out (`water`/`forage`/`waterForage`/`grazing`) plus
/// the two they did port, so there is one biome record rather than three
/// partial ones. `weather` stays in `jp_biome_weather` (milestone 3's, keyed
/// by season) -- a 12x4x5 table has no business inside a scalar row struct.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JpBiome {
    /// `water[0]`/`water[1]`: the L/person/day range whose midpoint is
    /// `jp_human_water_rate`.
    pub water_lo: f64,
    pub water_hi: f64,
    pub forage: f64,
    /// v1.81: dew/succulents/damp ground a forager can exploit *beyond* the
    /// mapped water sources `_jp_stage_dry_km` already finds -- deliberately
    /// much smaller than `forage` and near zero in true desert.
    pub water_forage: f64,
    pub grazing: f64,
    pub desert_like: bool,
    /// `bestAnimals[0]`, the only element `jpBestAnimalForContext` reads.
    pub best_animal: &'static str,
}

/// `JP_BIOMES[key]`; `None` for an unrecognised key, which is the reference's
/// own `undefined` -- every caller here forks on exactly that.
pub fn jp_biome(biome_key: &str) -> Option<JpBiome> {
    let b = |water_lo, water_hi, forage, water_forage, grazing, desert_like, best_animal| {
        Some(JpBiome {
            water_lo,
            water_hi,
            forage,
            water_forage,
            grazing,
            desert_like,
            best_animal,
        })
    };
    match biome_key {
        "Temperate Forest" => b(2.0, 3.0, 0.55, 0.12, 0.60, false, "mule"),
        "Tropical Jungle" => b(3.0, 5.0, 0.65, 0.20, 0.45, false, "mule"),
        "Boreal Taiga" => b(2.0, 3.0, 0.30, 0.08, 0.35, false, "mule"),
        "Tundra / Polar" => b(2.0, 4.0, 0.10, 0.05, 0.10, false, "mule"),
        "Steppe / Grassland" => b(3.0, 5.0, 0.22, 0.06, 0.65, false, "horse"),
        "Mediterranean Scrub" => b(3.0, 5.0, 0.32, 0.05, 0.45, false, "mule"),
        "Hot Desert" => b(6.0, 10.0, 0.04, 0.01, 0.00, true, "camel"),
        "Cold Desert / Badlands" => b(4.0, 7.0, 0.07, 0.02, 0.05, true, "camel"),
        "Mountain Highland" => b(2.0, 4.0, 0.18, 0.07, 0.25, false, "mule"),
        "Wetlands / Marshes" => b(3.0, 4.0, 0.50, 0.22, 0.40, false, "donkey"),
        "Coastal Lowland" => b(2.0, 4.0, 0.40, 0.10, 0.50, false, "mule"),
        "Ruined Wastes" => b(3.0, 5.0, 0.15, 0.04, 0.18, false, "mule"),
        _ => None,
    }
}

/// `JP_SEASONS` (reference line 17530): seasonal forage/grazing multipliers.
/// `None` for an unrecognised season, matching the reference's own
/// `JP_SEASONS[season]?.forageMod ?? 1.0`.
fn jp_season_mods(season: &str) -> Option<(f64, f64)> {
    match season {
        "Spring" => Some((1.10, 1.10)),
        "Summer" => Some((1.25, 1.20)),
        "Autumn" => Some((1.00, 0.90)),
        "Winter" => Some((0.45, 0.35)),
        _ => None,
    }
}

/// `JP_DESERT_ANIMAL_MOD` (reference line 17392): desert food/water
/// multipliers per species -- a camel drinks a third of its temperate rate,
/// a horse over twice.
fn jp_desert_animal_mod(animal_key: &str) -> (f64, f64) {
    match animal_key {
        "donkey" => (1.2, 2.0),
        "mule" => (1.2, 2.0),
        "horse" => (1.3, 2.3),
        "camel" => (0.9, 0.35),
        _ => (1.0, 1.0),
    }
}

/// `JP_SEASONAL_ANIMAL` (reference line 17397): per-species seasonal
/// physiology as `(cap, food, water)`. `None` for an unrecognised season --
/// the reference's own `JP_SEASONAL_ANIMAL[season]||null`, which switches the
/// whole seasonal term off rather than defaulting per-field.
fn jp_seasonal_animal(season: &str, animal_key: &str) -> Option<(f64, f64, f64)> {
    let row = match (season, animal_key) {
        ("Winter", "donkey") => (1.00, 1.15, 0.90),
        ("Winter", "mule") => (1.05, 1.15, 0.90),
        ("Winter", "horse") => (1.05, 1.20, 0.90),
        ("Winter", "camel") => (1.50, 1.05, 0.70),
        ("Spring", "donkey") => (1.00, 1.00, 1.00),
        ("Spring", "mule") => (1.00, 1.00, 1.00),
        ("Spring", "horse") => (1.00, 1.00, 1.00),
        ("Spring", "camel") => (1.30, 1.00, 0.85),
        ("Summer", "donkey") => (0.95, 0.95, 1.10),
        ("Summer", "mule") => (0.95, 0.95, 1.15),
        ("Summer", "horse") => (0.90, 1.00, 1.20),
        ("Summer", "camel") => (1.00, 0.95, 1.00),
        ("Autumn", "donkey") => (1.00, 1.05, 0.95),
        ("Autumn", "mule") => (1.00, 1.05, 0.95),
        ("Autumn", "horse") => (1.00, 1.10, 0.95),
        ("Autumn", "camel") => (1.30, 1.00, 0.85),
        _ => return None,
    };
    Some(row)
}

/// `JP_SEASONAL_HUMAN` (reference line 17403) as `(food, water)`; an
/// unrecognised season gets the reference's own `{food:1,water:1}` fallback.
pub fn jp_seasonal_human(season: &str) -> (f64, f64) {
    match season {
        "Winter" => (1.30, 0.85),
        "Spring" => (1.00, 1.00),
        "Summer" => (0.95, 1.25),
        "Autumn" => (1.05, 0.95),
        _ => (1.0, 1.0),
    }
}

/// `JP_GRAZING` (reference line 17540) as `(speedMod, fodderFrac)`.
/// `speedMod` is the *cost* of grazing during travel hours (v1.63 confirmed
/// the scale is not inverted), so it falls as more grazing happens on the
/// move. Unknown key -> the reference's own `?? 1.0` on both reads.
fn jp_grazing(key: &str) -> (f64, f64) {
    match key {
        "None — carry all fodder" => (1.00, 1.00),
        "Partial — graze at camp" => (0.93, 0.50),
        "Full — graze on route" => (0.85, 0.00),
        _ => (1.00, 1.00),
    }
}

/// `JP_FORAGING` (reference line 17541) as `(speedMod, take)`.
fn jp_foraging_mode(mode: &str) -> (f64, f64) {
    match mode {
        "None" => (1.00, 0.00),
        "Opportunistic" => (0.97, 0.40),
        "Active" => (0.88, 1.00),
        _ => (1.00, 0.00),
    }
}

/// `JP_TERRAIN_CONSUMPTION` (reference line 17561): Pandolf et al. (1977)
/// metabolic terrain factors as `(food, water)` ration multipliers.
fn jp_terrain_consumption(terrain: &str) -> (f64, f64) {
    match terrain {
        "Paved Road" | "Dirt Track" | "Open Plains" => (1.00, 1.00),
        "Forest Path" => (1.05, 1.00),
        "Hills" => (1.10, 1.05),
        "Rocky Terrain" => (1.15, 1.05),
        "Mountain Pass" => (1.20, 1.15),
        "Mountain Trails" => (1.30, 1.20),
        "Swamp / Marsh" => (1.20, 1.10),
        "Desert Hardpack" => (1.00, 1.10),
        "Deep Sand" => (1.25, 1.30),
        "Snow / Ice" => (1.30, 0.95),
        "Ruins / Debris" => (1.10, 1.05),
        _ => (1.0, 1.0),
    }
}

/// `JP_FORAGE_TERRAIN` (reference line 17568): how much of a biome's forage
/// potential this ground actually yields. Unknown terrain -> `?? 0.5`.
fn jp_forage_terrain(terrain: &str) -> f64 {
    match terrain {
        "Paved Road" => 0.35,
        "Dirt Track" => 0.55,
        "Open Plains" => 0.70,
        "Forest Path" => 1.00,
        "Hills" => 0.65,
        "Rocky Terrain" => 0.40,
        "Mountain Pass" => 0.45,
        "Mountain Trails" => 0.45,
        "Swamp / Marsh" => 0.70,
        "Desert Hardpack" => 0.15,
        "Deep Sand" => 0.05,
        "Snow / Ice" => 0.30,
        "Ruins / Debris" => 0.25,
        _ => 0.5,
    }
}

/// `JP_PACE` (reference line 17533). Unknown key -> `?? 1.0`.
pub fn jp_pace_mod(pace: &str) -> f64 {
    match pace {
        "Haste" => 1.35,
        "Forced March" => 1.25,
        "Standard Pace" => 1.00,
        "Cautious / Scouting" => 0.75,
        "Stealth / Night Travel" => 0.60,
        _ => 1.0,
    }
}

/// `JP_INFRA` (reference line 17534). Unknown key -> `?? 1.0`.
pub fn jp_infra_mod(infra: &str) -> f64 {
    match infra {
        "Operational Waystations" => 1.15,
        "Stable Settlements" => 1.00,
        "Sparse Settlements" => 0.85,
        "Ruined Region" => 0.70,
        "Hostile / Dead Zone" => 0.50,
        _ => 1.0,
    }
}

/// `JP_ROUTE` (reference line 17464): route-condition speed modifiers per
/// travel category. Unknown key -> `?? 1.0`.
pub fn jp_route_mod(cat: &str, condition: &str) -> f64 {
    jp_route_lookup(cat, condition).unwrap_or(1.0)
}

/// The reference's own `JP_ROUTE[cat][cond]!=null` test, which
/// `_jpDeriveStages` uses to reject a manual route-condition override that
/// belongs to a different travel category (a "Maintained" road condition
/// cannot describe a sea leg).
pub fn jp_route_cond_valid(cat: &str, condition: &str) -> bool {
    jp_route_lookup(cat, condition).is_some()
}

/// The reference's `JP_ROUTE[cat][cond]` speed multiplier, or `None` when the
/// condition does not belong to that category. The `None` is how
/// `jp_route_cond_valid` rejects a cross-category override, so it must never be
/// replaced with a default of 1.0.
fn jp_route_lookup(cat: &str, condition: &str) -> Option<f64> {
    match cat {
        "land" => match condition {
            "Maintained" => Some(1.20),
            "Standard" => Some(1.00),
            "Deteriorated" => Some(0.75),
            "Broken" => Some(0.55),
            "None / Wild" => Some(0.85),
            _ => None,
        },
        "river" => match condition {
            "Strong Downstream" => Some(1.40),
            "Mild Downstream" => Some(1.30),
            "Neutral" => Some(1.00),
            "Mild Upstream" => Some(0.80),
            "Strong Upstream" => Some(0.55),
            _ => None,
        },
        "sea" => match condition {
            "Favorable Wind & Current" => Some(1.40),
            "Favorable Wind" => Some(1.20),
            "Neutral" => Some(1.00),
            "Headwind" => Some(0.75),
            "Strong Headwind" => Some(0.50),
            _ => None,
        },
        _ => None,
    }
}

/// `JP_GROUP_CLASSES` (reference line 17553, v1.43/v1.63): party-size bands
/// and their coordination modifier. Small Caravan carries `travel-speeds.md`
/// §5's own +15-25% unescorted-party advantage (1.20, mid-band).
pub fn jp_group_class(n: i64) -> (&'static str, f64) {
    match n {
        i64::MIN..=1 => ("Individual", 1.00),
        2..=10 => ("Small Caravan", 1.20),
        11..=30 => ("Caravan", 0.88),
        31..=100 => ("Large Caravan", 0.82),
        _ => ("Column / Large Force", 0.76),
    }
}

/// `JP_LAND_TRANSPORTS` (reference line 17297): the three land modes and
/// their base km/h. `None` is the reference's own `undefined`, which
/// `jpCalcLand` reads as "portage -- crew proceeds on foot".
pub const JP_LAND_TRANSPORT_KEYS: [&str; 3] = ["Walking", "Mounted Rider", "Baggage Train"];

/// Base km/h of a land transport mode (reference line 17297). `None` for any other
/// name, including a water mode, which the reference reads as a portage on foot.
pub fn jp_land_transport_kmh(transport: &str) -> Option<f64> {
    match transport {
        "Walking" => Some(4.0),
        "Mounted Rider" => Some(6.5),
        "Baggage Train" => Some(2.6),
        _ => None,
    }
}

/// `JP_MOUNT_BLOCKED` (reference line 17473).
fn jp_mount_blocked(terrain: &str) -> bool {
    terrain == "Swamp / Marsh"
}

/// `JP_DESERT_WATER` (reference line 17525) as `(gap_days, reserve, speed)`,
/// in the reference's own key order -- which `_jpDesertTierForGap` walks, so
/// it is load-bearing, not cosmetic.
pub const JP_DESERT_WATER_KEYS: [&str; 4] = [
    "Dense Oasis Route",
    "Established Caravan Route",
    "Sparse Wells",
    "Deep Desert Crossing",
];

/// The reference's `JP_DESERT_WATER` row for a tier key, as `(max gap in days, reserve
/// multiplier, speed multiplier)`, or `None` for an unknown key. Deep Desert
/// Crossing's 999 is the reference's open-ended upper bound, not a real day count.
fn jp_desert_water(key: &str) -> Option<(f64, f64, f64)> {
    match key {
        "Dense Oasis Route" => Some((1.0, 1.10, 1.25)),
        "Established Caravan Route" => Some((3.0, 1.45, 1.20)),
        "Sparse Wells" => Some((6.0, 1.90, 0.85)),
        "Deep Desert Crossing" => Some((999.0, 2.50, 0.70)),
        _ => None,
    }
}

/// `_jpDesertTierForGap` (reference line 18727, v1.51): map a *measured*
/// waterless gap in days onto the `JP_DESERT_WATER` tier that describes it,
/// so the dropdown's `reserve`/`speed` still apply on the auto path. First
/// tier whose own gap covers the measured one; the last tier otherwise.
pub fn jp_desert_tier_for_gap(gap_days: f64) -> &'static str {
    for k in JP_DESERT_WATER_KEYS {
        if jp_desert_water(k)
            .expect("JP_DESERT_WATER_KEYS are all real keys")
            .0
            >= gap_days
        {
            return k;
        }
    }
    JP_DESERT_WATER_KEYS[JP_DESERT_WATER_KEYS.len() - 1]
}

/// Vehicle/porter capacities and draft slots (reference lines 17574-17576),
/// and the daily ration constants beside them.
const JP_CART_CAP: f64 = 750.0;
/// Carrying capacity of a wagon in kg (reference line 17574).
const JP_WAGON_CAP: f64 = 1000.0;
/// Carrying capacity of a travois in kg (reference line 17574).
const JP_TRAVOIS_CAP: f64 = 100.0;
/// Carrying capacity of a sled in kg (reference line 17574).
const JP_SLED_CAP: f64 = 500.0;
/// Draft animals one cart needs (reference line 17575).
const JP_CART_DRAFT: i64 = 2;
/// Draft animals one wagon needs (reference line 17575).
const JP_WAGON_DRAFT: i64 = 3;
/// Draft animals one sled needs (reference line 17575).
const JP_SLED_DRAFT: i64 = 2;
/// Daily fodder for one draft animal, in kg (reference line 17576).
const JP_DRAFT_FOOD: f64 = 6.0;
/// Daily food per person, in kg (reference line 17576).
const JP_HUMAN_FOOD: f64 = 1.5;
/// What one person can carry on their back, in kg (reference line 17576).
const JP_HUMAN_PORTER: f64 = 30.0;
/// v1.83: fraction of a ridden mount's own pack capacity credited as
/// saddlebag cargo -- a reasoned estimate, disclosed as such by the reference.
const JP_MOUNT_SADDLEBAG_FRAC: f64 = 0.3;

/// `jpHumanWaterRate` (reference line 17626, v1.95): the one per-person daily
/// water rate (L/day) -- the biome's own midpoint, or a flat 2.5 with no
/// biome. The reference takes the resolved biome object; this takes the key
/// and resolves it, so an unrecognised key *is* the reference's `undefined`.
pub fn jp_human_water_rate(biome_key: &str) -> f64 {
    match jp_biome(biome_key) {
        Some(b) => (b.water_lo + b.water_hi) / 2.0,
        None => 2.5,
    }
}

/// `jpHumanWaterCarryDays` (reference line 17620, v1.84): humans carry a
/// water *reserve* only in arid biomes -- every other biome is assumed within
/// reach of a spring, stream or rainfall and carries zero water weight.
pub fn jp_human_water_carry_days(biome_key: &str, supply_days: i64) -> f64 {
    match jp_biome(biome_key) {
        Some(b) if b.desert_like => (supply_days as f64).min(4.0),
        _ => 0.0,
    }
}

/// `jpAnimalWaterCarryDays` (reference line 17631, v1.95): the same gate for
/// animals, which the reference already had right before v1.84 fixed humans.
pub fn jp_animal_water_carry_days(biome_key: &str, supply_days: i64) -> f64 {
    match jp_biome(biome_key) {
        Some(b) if b.desert_like => (supply_days as f64).min(4.0),
        _ => 0.0,
    }
}

/// The food and water multipliers `jp_consumption_factors` returns: the terrain
/// factor times the pace surcharge, applied to the party's daily need.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConsumptionFactors {
    pub food: f64,
    pub water: f64,
}

/// `jpConsumptionFactors` (reference line 18169): Pandolf terrain factor x a
/// velocity-squared surcharge, so a pace above 1.0 costs disproportionately.
pub fn jp_consumption_factors(terrain: &str, pace_key: &str) -> ConsumptionFactors {
    let (tf_food, tf_water) = jp_terrain_consumption(terrain);
    let pm = jp_pace_mod(pace_key);
    let vm = if pm > 1.0 {
        1.0 + (pm - 1.0).powi(2) * 2.0
    } else {
        1.0
    };
    ConsumptionFactors {
        food: tf_food * vm,
        water: tf_water * vm,
    }
}

/// `_jpWorldMeanRichness` (reference line 18128): the world's own mean
/// species richness over its wildlife regions. The reference memoizes this
/// per world object and reads it off `currentWildlife()`; here the caller
/// supplies the region richnesses (`None` for a region with no wildlife
/// record, the reference's own `r.richness!=null` skip), which is the same
/// caller-supplied-means shape `civ_resource_trade_balance` uses. Returns 0
/// when nothing is known, which `jp_wildlife_forage_mod` reads as "no data".
pub fn jp_world_mean_richness(region_richness: &[Option<f64>]) -> f64 {
    let mut sum = 0.0;
    let mut n = 0usize;
    for r in region_richness.iter().flatten() {
        sum += *r;
        n += 1;
    }
    if n > 0 { sum / n as f64 } else { 0.0 }
}

/// `_jpWildlifeForageMod` (reference line 18134, v1.81): how much better or
/// worse this region forages than the world's own average, bounded to
/// [0.5, 1.8] so one freak region cannot make foraging negligible or absurd.
///
/// **Exactly 1.0 whenever wildlife data is unavailable** -- the reference's
/// own calibration anchor, which is what keeps the flat `JP_BIOMES.forage`
/// table meaningful. The reference reads the region under a stage's midpoint
/// cell out of `currentWildlife()`; this port takes the sampled richness and
/// the world mean as arguments instead of a grid coordinate.
///
/// **That argument shape is a statelessness boundary, not a missing
/// subsystem** -- corrected 2026-09-01, having said "this port has no
/// ecoregion/species model" long after one landed. The model is
/// [`crate::wildlife`] (`build_ecoregions`, `region_richness`,
/// `assign_wildlife`, `wild_roster`, assembled by `current_wildlife`), and
/// the shipped caller is real: `cartalith-godot`'s
/// `sample_bridge::WildlifeCache::forage_mod` retains the segmentation and
/// calls straight back into this function. `1.0` is a genuine fallback (no
/// civilisation layer, no region under the midpoint, world mean of zero),
/// which is also what an exactly-average region gives. See the milestone
/// header above `jp_world_mean_richness` for the full reasoning.
pub fn jp_wildlife_forage_mod(region_richness: Option<f64>, world_mean_richness: f64) -> f64 {
    let Some(r) = region_richness else { return 1.0 };
    // `!(x > 0.0)`, not `x <= 0.0` -- the reference's own `!(mean>0)`,
    // including its NaN behaviour (same rationale as `jp_column_factor`).
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    if !(world_mean_richness > 0.0) {
        return 1.0;
    }
    (r / world_mean_richness).clamp(0.5, 1.8)
}

/// What `jp_foraging` returns: the speed multiplier foraging costs while travelling
/// (`move_mod`), and the fraction of the carried food need and water need it
/// offsets (`reduction`, `water_reduction`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Foraging {
    /// `move`: the speed cost of foraging while travelling.
    pub move_mod: f64,
    /// Fraction of the party's carried *food* need offset by foraging.
    pub reduction: f64,
    /// v1.81: the far smaller, steeply biome-dependent *water* offset.
    pub water_reduction: f64,
}

/// `jpForaging` (reference line 18156, v1.81): what a party can live off the
/// land for, given the mode, the biome, the ground, the season, the group
/// size and this world's own fauna.
///
/// `wildlife_mod` is `jp_wildlife_forage_mod`'s output -- pass `1.0` for "no
/// wildlife data", which reproduces the reference's own omitted-argument
/// fallback exactly. It deliberately does not touch `water_reduction`: fauna
/// density is a food proxy, and real water *sources* are the separate
/// `jp_stage_dry_km` hydrology measurement.
pub fn jp_foraging(
    mode: &str,
    biome_key: &str,
    terrain: &str,
    season: &str,
    people: i64,
    wildlife_mod: f64,
) -> Foraging {
    let none = Foraging {
        move_mod: 1.0,
        reduction: 0.0,
        water_reduction: 0.0,
    };
    if mode == "None" {
        return none;
    }
    let Some(biome) = jp_biome(biome_key) else {
        return none;
    };
    let season_mod = jp_season_mods(season).map(|(f, _)| f).unwrap_or(1.0);
    let terrain_forage = jp_forage_terrain(terrain);
    let gsf = if people <= 1 {
        1.00
    } else if people <= 4 {
        0.85
    } else if people <= 15 {
        0.70
    } else if people <= 50 {
        0.55
    } else {
        0.40
    };
    let (speed_mod, take_mod) = jp_foraging_mode(mode);
    let take = (biome.forage * wildlife_mod * terrain_forage * gsf * season_mod) * take_mod;
    let water_take = (biome.water_forage * terrain_forage * gsf * season_mod) * take_mod;
    Foraging {
        move_mod: speed_mod,
        reduction: take.min(0.95),
        water_reduction: water_take.min(0.50),
    }
}

/// The subset of the reference's `plan` object the consumption/resupply layer
/// and both stage calculators read. `_jpEnsurePlan` (reference line 18246) is
/// milestone 5's -- it also needs the journey's derived stages to correct its
/// vessel guess -- but its own default block is what `Default` reproduces
/// here, for the fields this milestone touches.
#[derive(Debug, Clone, PartialEq)]
pub struct JpPlan {
    pub party: JpParty,
    /// `"Walking"` / `"Mounted Rider"` / `"Baggage Train"` for land; anything
    /// else is the reference's own portage case. Water legs read `vessel`.
    pub transport: String,
    /// `plan.mountAnimal` -- only consulted when the party has no animals of
    /// its own (`jp_resolve_mount`).
    pub mount_animal: Option<String>,
    pub vessel: String,
    pub hours: f64,
    pub pace: String,
    pub season: String,
    pub supply_days: i64,
    pub carry_food: bool,
    pub grazing: String,
    pub foraging: String,
    /// `None` (or `"auto"`) is the reference's own auto path: the desert tier
    /// is derived from the stage's measured waterless run instead of chosen.
    pub desert_water: Option<String>,
    /// `None` (or `"auto"`) keeps `jp_wx_weighted`'s season x biome average.
    pub weather_override: Option<String>,
    pub seasonal_closures: bool,
    /// Milestone 5. `None`/`"auto"`: every stage derives its own route
    /// condition (`_jpDeriveStages`); anything else overrides it wherever that
    /// value is legal for the stage's own travel category.
    pub route_cond: Option<String>,
    /// Milestone 5. `None`/`"auto"`: every stage derives its own
    /// infrastructure tier (`jp_stage_infra`).
    pub infra: Option<String>,
    /// Milestone 5. `plan.stageOverrides` -- a sparse map from stage index to
    /// the fields that stage overrides ([`jp_effective_stage_plan`]).
    pub stage_overrides: std::collections::HashMap<usize, JpStageOverride>,
    /// v1.52. `false` computes a year-long journey entirely in its departure
    /// season, which is the wrong extreme this defaulted to before.
    pub season_drift: bool,
    /// v1.52 rest cadence; `None` is the reference's own `"auto"`.
    pub rest_cadence: Option<String>,
    /// Milestone 2. `plan.autoPromote` -- may [`jp_auto_pick_transport`] turn
    /// an overloaded Walking party into a Baggage Train, or must it report the
    /// overload and change nothing? Defaults to the reference's own `false`.
    pub auto_promote: bool,
    /// Ruling BS: the resupply stops the user accepted from
    /// [`jp_resupply_walk`]'s suggestions. Journey-wide, never per stage
    /// ([`jp_effective_stage_plan`] clones it through untouched), and empty
    /// by default -- an empty list plans exactly as before the ruling.
    pub accepted_resupply: Vec<JpAcceptedStop>,
    /// Ruling EU item 3: the river stretches the user accepted, each sailed as a
    /// river leg whatever the transport ([`river_stretch::jp_apply_river_legs`]).
    /// Journey-wide, never per stage, and empty by default: an empty list plans
    /// exactly as before the ruling.
    pub river_legs: Vec<river_stretch::JpRiverLeg>,
    /// **Ruling IM** (owner, 2026-11-29; built at `RIVER_LEG_CURRENT_SCOPE.md`'s
    /// defaults by Ruling IN item 2): this journey plans its river stages with the
    /// current as a speed from discharge and slope (`JpDerivedStage::current`,
    /// [`jp_calc_water_ex`]'s ground speed and tracking floor) and its river legs
    /// along the drawn river ([`river_stretch::jp_apply_river_legs_with`]).
    /// **Per journey, not per world**: a new journey takes the world's hidden
    /// `civ.jp_river_current_im` when it is created (the bridge's default plan),
    /// and a saved journey keeps the value it was saved with -- a save without
    /// the key plans with it off, so a journey made before the switch replays its
    /// figures bit for bit. `false` (the default, the reference's) is today's
    /// banded factor and grid legs, by control flow.
    pub river_current_im: bool,
    /// **Ruling IP** (owner, 2026-11-30; `HULL_TABLE_SCOPE.md` at its defaults plus
    /// the Raft): this journey's river stages use the rebalanced hull table
    /// ([`jp_ship_stats_io`], [`jp_hull_io`]): the Longship rowed on a river, a
    /// draft per hull gated on the stage's depth ([`DRAFT_MARGIN`]), the River
    /// Barge towed upstream, the downstream-only Flatboat and Raft and the paddled
    /// Dugout, and the party's own days priced into a hull's cost when a leg's hull
    /// is recommended. Per journey, exactly as [`Self::river_current_im`]: a new
    /// journey takes the world's hidden `civ.jp_hull_table_io`, a saved one keeps
    /// its own value, absent on load reads as off. The depth gate and the
    /// one-way rule read the stage's measured current and depth, which only a
    /// journey with `river_current_im` measures; without them neither gate fires
    /// (no depth is ever guessed). `false` is the reference's `JP_SHIPS`.
    pub hull_table_io: bool,
    /// **Ruling IP follow-up** (the hull census over party size and cargo, 2026-12-07;
    /// `OUTSTANDING_WORK.md`, "Ruling IO / IP"): on a river stage of a hull the rebalanced
    /// table models ([`jp_hull_io`]), the party's own people count against the hold, at
    /// [`JP_PERSON_KG`] each, so a hull is refused a party it cannot carry. Without it the
    /// hold gate is weight of cargo, food and water only, and a 3-crew, 600 kg Dugout was
    /// recommended for a 150-person party (the census's defect). Per journey, exactly as
    /// [`Self::hull_table_io`]: a new journey takes the world's hidden
    /// `civ.jp_hull_pax_io`, a saved one keeps its own, absent on load reads as off.
    /// Has no effect without `hull_table_io` (no hull is modelled then). `false` is Ruling
    /// IP as shipped. **Ruling JY item 5** rides the same switch (party against hull): with it on,
    /// a party outside [`LONGSHIP_PARTY_MIN`]..=[`LONGSHIP_PARTY_MAX`] is not offered the Longship
    /// ([`longship_suits_party`]); a Longship already chosen on a saved leg is kept.
    pub hull_pax_io: bool,
    /// **Ruling KI** (owner 2026-12-13, "Better reading, RR-7 after"): with
    /// [`Self::river_current_im`], a channel's slope is read round the carve-levelled bed on
    /// the valley beside it ([`JpWorld::channel_slope`]'s Ruling KI rung) instead of falling to
    /// the floor. Per journey, exactly as [`Self::hull_table_io`]: a new journey takes the
    /// world's hidden `civ.jp_river_reading_ki`, a saved one keeps its own, absent on load reads
    /// as off. Has no effect without `river_current_im`. `false` is Ruling IO's reading as shipped.
    pub river_reading_ki: bool,
}

/// One entry of `plan.stageOverrides` (reference: a sparse
/// `{[stageIndex]: {field: value, ...}}` map persisted with the project).
/// Every field left `None` cascades from the shared plan, travel mode
/// included -- the reference's `Object.assign({},plan,ov)`.
///
/// Animal counts merge per species rather than wholesale, matching the
/// reference's own `Object.assign({},plan.animals,ov.animals||{})`, so a stage
/// that overrides only the camel count keeps the plan's mules.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct JpStageOverride {
    pub transport: Option<String>,
    pub mount_animal: Option<String>,
    pub vessel: Option<String>,
    pub hours: Option<f64>,
    pub pace: Option<String>,
    pub season: Option<String>,
    pub supply_days: Option<i64>,
    pub carry_food: Option<bool>,
    pub grazing: Option<String>,
    pub foraging: Option<String>,
    pub desert_water: Option<String>,
    pub weather_override: Option<String>,
    pub seasonal_closures: Option<bool>,
    pub route_cond: Option<String>,
    pub infra: Option<String>,
    pub group_size: Option<i64>,
    pub cargo_kg: Option<f64>,
    pub donkey: Option<i64>,
    pub mule: Option<i64>,
    pub camel: Option<i64>,
    pub horse: Option<i64>,
    pub carts: Option<i64>,
    pub wagons: Option<i64>,
    pub sleds: Option<i64>,
    pub travois: Option<i64>,
}

impl Default for JpPlan {
    /// The reference's own default plan: a party of four walking, Summer, 8 hours a day,
    /// Standard Pace, seven days of supplies carried, season drift and seasonal
    /// closures on, no overrides and no accepted resupply stops.
    fn default() -> Self {
        JpPlan {
            party: JpParty {
                group_size: 4,
                ..JpParty::default()
            },
            transport: "Walking".to_string(),
            mount_animal: Some("horse".to_string()),
            vessel: "Keelboat".to_string(),
            hours: 8.0,
            pace: "Standard Pace".to_string(),
            season: "Summer".to_string(),
            supply_days: 7,
            carry_food: true,
            grazing: "Partial — graze at camp".to_string(),
            foraging: "None".to_string(),
            desert_water: None,
            weather_override: None,
            seasonal_closures: true,
            route_cond: None,
            infra: None,
            stage_overrides: std::collections::HashMap::new(),
            season_drift: true,
            rest_cadence: None,
            auto_promote: false,
            accepted_resupply: Vec::new(),
            river_legs: Vec::new(),
            river_current_im: false,
            hull_table_io: false,
            hull_pax_io: false,
            river_reading_ki: false,
        }
    }
}

impl JpPlan {
    /// `jpResolveMount(plan)` over this plan's own animal counts and
    /// mount-animal fallback.
    pub fn resolve_mount(&self) -> &'static str {
        let counts: std::collections::HashMap<&str, i32> = [
            ("donkey", self.party.donkey as i32),
            ("mule", self.party.mule as i32),
            ("camel", self.party.camel as i32),
            ("horse", self.party.horse as i32),
        ]
        .into_iter()
        .collect();
        jp_resolve_mount(&counts, self.mount_animal.as_deref())
    }

    /// The reference's `!plan.desertWater || plan.desertWater==='auto'`.
    fn desert_water_auto(&self) -> bool {
        matches!(self.desert_water.as_deref(), None | Some("auto") | Some(""))
    }
}

/// `jpCapacity`'s return (reference line 18177). The JS nests the five mass
/// terms under `breakdown`; they are flat here -- one struct, same names.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JpCapacity {
    pub total_mass: f64,
    pub capacity: f64,
    /// Strict-draft animals the party is short (travois is flexible draft and
    /// never counts). Zero when the party has no real animals at all, per the
    /// reference's own `realAnimals>0` gate.
    pub draft_shortfall: i64,
    pub cargo: f64,
    pub human_food: f64,
    pub human_water: f64,
    pub fodder: f64,
    pub animal_water: f64,
    pub animal_food_daily: f64,
    pub animal_water_daily: f64,
    pub draft_food_daily: f64,
    pub draft_water_daily: f64,
    pub human_water_rate: f64,
    pub mount_credit: f64,
}

/// A Travel Library's per-species overrides for the two built-in animal
/// tables [`jp_capacity`]/[`jp_calc_land`] otherwise resolve from
/// [`JP_ANIMAL_KEYS`]' fixed data ([`jp_animal_stats`]/
/// [`jp_animal_terrain_mod`]) -- `cartalith-godot`'s `travel_bridge` builds
/// one of these from a world's custom Travel Library entries.
///
/// Both closures return `None` for "no override, use the built-in table" --
/// every call that never receives a resolver ([`jp_capacity`],
/// [`jp_calc_land`], [`jp_plan`]) is therefore untouched, byte for byte, and
/// every override query still falls back to the built-in table centrally
/// ([`resolve_animal_stats`]/[`resolve_animal_terrain_mod`]) rather than
/// depending on the closure's own author remembering to.
pub struct JpAnimalResolver<'a> {
    pub stats: &'a dyn Fn(&str) -> Option<AnimalStats>,
    /// `Some(Some(mult))` overrides the multiplier; `Some(None)` means the
    /// terrain is impassable for this species (`TRAVEL_LIBRARY_SPEC.md`
    /// §3.1's `blocked`); `None` means "no override, use
    /// `jp_animal_terrain_mod`".
    pub terrain_mod: &'a dyn Fn(&str, &str) -> Option<Option<f64>>,
}

/// A Travel Library vessel definition standing in for one of the built-in
/// `JP_SHIPS` rows -- the exact sibling of [`JpAnimalResolver`], and
/// `GUI_GAP_REGISTER.md` IN-06's own stated remainder (*"a vessel/vehicle
/// resolver equivalent to the animal one"*).
///
/// One closure, not two: a vessel has no per-terrain affinity table to
/// override -- what water it may enter is `ShipStats`' own
/// `river`/`sea`/`open_sea`/`invalid_water`, which the closure already
/// returns. `None` means "no override, use [`jp_ship_stats`]", so every call
/// that never receives a resolver is untouched byte for byte.
pub struct JpVesselResolver<'a> {
    pub stats: &'a dyn Fn(&str) -> Option<ShipStats>,
}

/// The roster entry for a vessel: the caller's resolver first, the built-in
/// `jp_ship_stats` table when the resolver has no answer or none was given.
fn resolve_ship_stats(name: &str, vessels: Option<&JpVesselResolver>) -> Option<ShipStats> {
    vessels
        .and_then(|v| (v.stats)(name))
        .or_else(|| jp_ship_stats(name))
}

/// [`resolve_ship_stats`] with the journey's `JpPlan::hull_table_io`: the caller's
/// resolver first, then [`jp_ship_stats_io`] when `io`, else [`jp_ship_stats`].
fn resolve_ship_stats_for(name: &str, vessels: Option<&JpVesselResolver>, io: bool) -> Option<ShipStats> {
    if !io {
        return resolve_ship_stats(name, vessels);
    }
    vessels.and_then(|v| (v.stats)(name)).or_else(|| jp_ship_stats_io(name))
}

/// The roster entry for an animal: the caller's resolver first, the built-in
/// `jp_animal_stats` table when the resolver has no answer or none was given.
fn resolve_animal_stats(key: &str, animals: Option<&JpAnimalResolver>) -> Option<AnimalStats> {
    animals
        .and_then(|a| (a.stats)(key))
        .or_else(|| jp_animal_stats(key))
}

/// `Err(())` means the terrain is blocked outright for this species.
fn resolve_animal_terrain_mod(
    key: &str,
    terrain: &str,
    animals: Option<&JpAnimalResolver>,
) -> Result<f64, ()> {
    match animals.and_then(|a| (a.terrain_mod)(key, terrain)) {
        Some(Some(m)) => Ok(m),
        Some(None) => Err(()),
        None => Ok(jp_animal_terrain_mod(key, terrain)),
    }
}

/// `jpCapacity` (reference line 18177, a port of V1.915's `calcCapacity`):
/// the whole mass model -- seasonal physiology, desert food/water
/// multipliers, phantom-draft-animal shortfall, and v1.83's saddlebag credit
/// for a rider's own mount.
pub fn jp_capacity(plan: &JpPlan, biome_key: &str, season: &str) -> JpCapacity {
    jp_capacity_ex(plan, biome_key, season, None)
}

/// [`jp_capacity`] plus a Travel Library animal-stat override -- Travel
/// Library milestone 1's own wiring (`TRAVEL_LIBRARY_SPEC.md` §6). Identical
/// to [`jp_capacity`] when `animals` is `None`.
pub fn jp_capacity_ex(
    plan: &JpPlan,
    biome_key: &str,
    season: &str,
    animals: Option<&JpAnimalResolver>,
) -> JpCapacity {
    let people = plan.party.group_size.max(1) as f64;
    let cargo = plan.party.cargo_kg.max(0.0);
    let supply_days = plan.supply_days.max(1) as f64;
    let (_, fodder_frac) = jp_grazing(&plan.grazing);
    let biome = jp_biome(biome_key);
    let desert_like = biome.is_some_and(|b| b.desert_like);
    let (sh_food, sh_water) = jp_seasonal_human(season);

    let counts = |k: &str| -> f64 {
        match k {
            "donkey" => plan.party.donkey as f64,
            "mule" => plan.party.mule as f64,
            "camel" => plan.party.camel as f64,
            "horse" => plan.party.horse as f64,
            _ => 0.0,
        }
    };
    let carts = plan.party.carts;
    let wagons = plan.party.wagons;
    let travois = plan.party.travois;
    let sleds = plan.party.sleds;

    // `dm` is null outside a desert biome, `sa` null for an unknown season --
    // both switch the whole term off rather than defaulting per field.
    let af = |k: &str| -> f64 {
        let a = resolve_animal_stats(k, animals).expect("JP_ANIMAL_KEYS are all real keys");
        let dm = if desert_like {
            jp_desert_animal_mod(k).0
        } else {
            1.0
        };
        let sa = jp_seasonal_animal(season, k)
            .map(|(_, f, _)| f)
            .unwrap_or(1.0);
        a.food_kg_day * dm * sa
    };
    let aw = |k: &str| -> f64 {
        let a = resolve_animal_stats(k, animals).expect("JP_ANIMAL_KEYS are all real keys");
        let dm = if desert_like {
            jp_desert_animal_mod(k).1
        } else {
            1.0
        };
        let sa = jp_seasonal_animal(season, k)
            .map(|(_, _, w)| w)
            .unwrap_or(1.0);
        a.water_l_day * dm * sa
    };
    let ac = |k: &str| -> f64 {
        let a = resolve_animal_stats(k, animals).expect("JP_ANIMAL_KEYS are all real keys");
        let sa = jp_seasonal_animal(season, k)
            .map(|(c, _, _)| c)
            .unwrap_or(1.0);
        a.cap_kg * sa
    };

    // Summed in `JP_ANIMAL_KEYS` order -- the reference's own `counts` key
    // order, which fixes the float summation order.
    let mut animal_food_daily = 0.0;
    let mut animal_water_daily = 0.0;
    for k in JP_ANIMAL_KEYS {
        animal_food_daily += counts(k) * af(k);
        animal_water_daily += counts(k) * aw(k);
    }

    let real_animals = plan.party.pack_animals();
    let strict_draft_demand =
        carts * JP_CART_DRAFT + wagons * JP_WAGON_DRAFT + sleds * JP_SLED_DRAFT;
    let draft_animals = if real_animals == 0 {
        0
    } else {
        (strict_draft_demand - real_animals).max(0)
    };
    let draft_food_daily =
        draft_animals as f64 * JP_DRAFT_FOOD * if desert_like { 1.2 } else { 1.0 };
    let draft_water_daily = draft_animals as f64 * if desert_like { 35.0 } else { 25.0 };

    let human_water_rate = jp_human_water_rate(biome_key);
    let human_water_carry_days = jp_human_water_carry_days(biome_key, plan.supply_days.max(1));
    let animal_water_carry_days = jp_animal_water_carry_days(biome_key, plan.supply_days.max(1));

    let human_food_total = people * JP_HUMAN_FOOD * supply_days * sh_food;
    let human_water_total = people * human_water_rate * human_water_carry_days * sh_water;
    let fodder_total = (animal_food_daily + draft_food_daily) * supply_days * fodder_frac;
    let animal_water_total = (animal_water_daily + draft_water_daily) * animal_water_carry_days;
    let total_mass =
        cargo + human_food_total + human_water_total + fodder_total + animal_water_total;

    // v1.83: a rider's own mount carries saddlebag cargo -- but only when it
    // is not already declared as a full pack animal, or the same physical
    // animal would be counted twice ("Lone courier" gets zero credit).
    let mut mount_credit = 0.0;
    if plan.transport == "Mounted Rider" {
        let mk = plan.resolve_mount();
        let m_count = (people - counts(mk)).max(0.0);
        mount_credit = m_count
            * resolve_animal_stats(mk, animals)
                .expect("resolve_mount returns a real key")
                .cap_kg
            * JP_MOUNT_SADDLEBAG_FRAC;
    }
    let capacity = counts("donkey") * ac("donkey")
        + counts("mule") * ac("mule")
        + counts("camel") * ac("camel")
        + counts("horse") * ac("horse")
        + carts as f64 * JP_CART_CAP
        + wagons as f64 * JP_WAGON_CAP
        + travois as f64 * JP_TRAVOIS_CAP
        + sleds as f64 * JP_SLED_CAP
        + people * JP_HUMAN_PORTER
        + mount_credit;

    JpCapacity {
        total_mass,
        capacity,
        draft_shortfall: if real_animals > 0 {
            (strict_draft_demand - real_animals).max(0)
        } else {
            0
        },
        cargo,
        human_food: human_food_total,
        human_water: human_water_total,
        fodder: fodder_total,
        animal_water: animal_water_total,
        animal_food_daily,
        animal_water_daily,
        draft_food_daily,
        draft_water_daily,
        human_water_rate,
        mount_credit,
    }
}

/// `jpAssessResupply`'s return (reference line 18231).
#[derive(Debug, Clone, PartialEq)]
pub struct JpResupply {
    pub feasible: bool,
    /// `None` when infeasible -- the reference's own `stopsNeeded:null`.
    pub stops_needed: Option<i64>,
    /// `"water"` / `"capacity"` / `"food / settlement"` /
    /// `"water (no food carried)"`; `None` only on the sea path in
    /// `jp_calc_water`, which builds its own verdict.
    pub limited_by: Option<String>,
    /// v1.51: `"water"` or `"load"` -- *why* an infeasible stage is
    /// infeasible, which is what tells a reroute from a repack. `None` when
    /// feasible.
    pub cause: Option<&'static str>,
    pub binding_interval: Option<f64>,
    pub interval_km: Option<f64>,
    pub verdict: String,
}

/// `jpAssessResupply` (reference line 18231, v1.51): can this party carry
/// what the stage demands, and if so how often must it stop? The v1.51 fix is
/// the two named causes -- "over capacity" alone is the symptom of two very
/// different problems, and only one of them is fixed by rerouting.
// Eight parameters is the reference's own signature; grouping them into a
// struct here would only rename the same eight fields at every call site.
/// Arguments, in the reference's order: the total mass to carry and the party's
/// capacity (kg), the trip length in days, the stage's daily km, the longest
/// waterless run in days, the days between settlements, whether food is carried,
/// and the stage's longest waterless run in km. Returns a `JpResupply`; an
/// over-capacity party is infeasible, not a stage with many stops.
#[allow(clippy::too_many_arguments)]
pub fn jp_assess_resupply(
    total_mass: f64,
    capacity: f64,
    trip_days: f64,
    daily_km: f64,
    water_gap_days: f64,
    settlement_days: f64,
    carry_food: bool,
    dry_km: f64,
) -> JpResupply {
    if total_mass > capacity {
        let water_bound = dry_km > 0.0 && water_gap_days >= 3.0;
        let over = jp_fmt_kg(total_mass - capacity);
        return JpResupply {
            feasible: false,
            stops_needed: None,
            limited_by: Some(if water_bound { "water" } else { "capacity" }.to_string()),
            cause: Some(if water_bound { "water" } else { "load" }),
            binding_interval: None,
            interval_km: None,
            verdict: if water_bound {
                format!(
                    "No water for {} km (~{} d) — carrying that reserve is {over} over capacity. No party size fixes this: reroute past a river or lake, or cross in a wetter season.",
                    js_fixed(dry_km, 0),
                    js_fixed(water_gap_days, 1)
                )
            } else {
                format!("Cannot carry sufficient supplies — over capacity by {over}.")
            },
        };
    }
    let binding_interval = if carry_food {
        water_gap_days.min(settlement_days)
    } else {
        water_gap_days
    };
    let limited_by = if carry_food {
        if water_gap_days < settlement_days {
            "water"
        } else {
            "food / settlement"
        }
    } else {
        "water (no food carried)"
    };
    let interval_km = binding_interval * daily_km;
    let stops_needed = ((trip_days / binding_interval).ceil() as i64 - 1).max(0);
    let used_pct = js_round((total_mass / capacity) * 100.0);
    let verdict = if stops_needed == 0 {
        format!("No stops required — supplies cover the full stage ({used_pct}% capacity).")
    } else {
        format!(
            "{stops_needed} resupply stop{} — every ~{} km (~{} d). Binding: {limited_by}.",
            if stops_needed > 1 { "s" } else { "" },
            js_fixed(interval_km, 0),
            js_fixed(binding_interval, 1)
        )
    };
    JpResupply {
        feasible: true,
        stops_needed: Some(stops_needed),
        limited_by: Some(limited_by.to_string()),
        cause: None,
        binding_interval: Some(binding_interval),
        interval_km: Some(interval_km),
        verdict,
    }
}

/// One derived stage, as `jpCalcLand`/`jpCalcWater` read it (reference line
/// 18912: `{km, terrain, routeCond, infra, biome, cat, mx, my, dryKm,
/// claimedFrac}`). Milestone 5's `_jpDeriveStages` is what will produce these;
/// until then the caller supplies them, the same way milestone 2's and 3's
/// functions take caller-supplied stage lists.
///
/// The reference's `mx`/`my` grid coordinates are replaced by the finished
/// `wildlife_forage_mod` -- see the milestone header for why the lookup itself
/// stays outside this crate. `claimed_frac` is not here: it is
/// `jp_journey_cost`'s input, not either calculator's.
#[derive(Debug, Clone, PartialEq)]
pub struct JpStage {
    pub km: f64,
    /// `"land"`, `"river"` or `"sea"`.
    pub cat: String,
    pub terrain: String,
    pub route_cond: String,
    pub infra: String,
    pub biome: String,
    /// v1.51: this stage's own measured longest waterless run, in km
    /// (`jp_stage_dry_km`). 0 = freshwater in reach throughout.
    pub dry_km: f64,
    /// `jp_wildlife_forage_mod`'s output for this stage; 1.0 = no wildlife
    /// data, which is also what an exactly-average region gives.
    pub wildlife_forage_mod: f64,
    /// Ruling CD item 2: this land stage's measured slope ([`JpSlope`]), which
    /// [`jp_calc_land_ex`] turns into the `slope` speed term
    /// ([`jp_slope_mod`]). `None` means **no slope data** -- the world does not
    /// measure slope ([`JpWorld::measure_slope`] false), the stage is not land,
    /// or it has no measured length -- and
    /// the calculator then applies no slope term at all, exactly the
    /// reference's behaviour. It is never a stand-in for flat ground: flat
    /// ground is `Some` with a grade of `0.0`.
    pub slope: Option<JpSlope>,
    /// **Ruling IM**: this river stage's current along the direction of travel,
    /// km/h (`+` with the travel, `-` against it), from discharge and slope
    /// ([`JpDerivedStage::current`]). `Some` only on a channel stage of a journey
    /// planned with `JpPlan::river_current_im` whose condition was not set by
    /// hand; [`jp_calc_water_ex`] then adds it to the hull's speed through the
    /// water instead of applying the banded route factor. `None` is "no current
    /// measured", and the calculator keeps the reference's factor -- never a
    /// still river (a still river is `Some(0.0)`).
    pub current_kmh: Option<f64>,
    /// **Ruling IP** (HT-1): this river stage's channel depth in metres
    /// ([`JpCurrent::depth_m`]), read by the draft gate of a journey with
    /// `JpPlan::hull_table_io`. `None` is "no depth measured" (no current was
    /// measured, or no discharge): the gate then refuses nothing.
    pub depth_m: Option<f64>,
}

impl Default for JpStage {
    /// A zero-length stage with neutral settings: land, Dirt Track, Standard route condition,
    /// Stable Settlements, Temperate Forest, no waterless run, a wildlife modifier
    /// of 1.0 (no wildlife data), and no slope data.
    fn default() -> Self {
        JpStage {
            km: 0.0,
            cat: "land".to_string(),
            terrain: "Dirt Track".to_string(),
            route_cond: "Standard".to_string(),
            infra: "Stable Settlements".to_string(),
            biome: "Temperate Forest".to_string(),
            dry_km: 0.0,
            wildlife_forage_mod: 1.0,
            slope: None,
            current_kmh: None,
            depth_m: None,
        }
    }
}

/// Ruling CD item 2 (owner, 2026-10-11): the slope a land stage was measured
/// to climb, for the planner's `slope` speed term. A deliberate departure from
/// the reference (DECISIONS.md 7p), which never reads slope into planned time
/// (`PLANNER_AUDIT_2026-10-11.md` Q2 finding 3: a road over Mountain Trails
/// planned as a flat dirt road).
///
/// What the grade is. The **route's own along-track grade**: for every land
/// step, the height change between its two points (`JpWorld::height_m`, the
/// metres-above-sea scale gain and loss use) over the step's wrap-aware length,
/// `|dh| / (step_km x 1000)`, averaged per stage weighted by step length (see
/// [`jp_derive_stages`]). Over a stage that is `(land gain + land loss) / land
/// km`, kept as its two signed halves: [`Self::rise`] (`land gain / land km`)
/// and [`Self::fall`] (`land loss / land km`), so [`Self::grade`] is their sum.
///
/// **Signed since 2026-10-12 (Ruling CG item 4).** Until then the stage kept
/// only the unsigned sum and [`jp_slope_mod`] charged a descent as a climb of
/// the same steepness; the split is what lets the term be Tobler-asymmetric,
/// so A->B and B->A plan differently. A stage that only climbs has `fall ==
/// 0.0` and its `rise` is bit-for-bit the unsigned grade it carried before
/// (the same sum of the same positive `dh`).
///
/// **Changed 2026-10-12 from the router's gradient magnitude** (`OUTSTANDING_WORK.md`
/// "Slope in planned speed" row; DECISIONS.md 7p). Until then the grade was
/// `build_raw_slope_field` (the reference's `currentSlopeField`, the gradient
/// `build_travel_cost` prices) sampled at each step. A gradient magnitude is
/// the steepest slope at a cell, not the slope the route climbs: a route that
/// contours along a hillside was charged the full fall line (measured on the
/// planner audit's world: one stage read 0.0854 against 0.0043 along its own
/// gain and loss), and a coastal land cell differenced against the sea floor
/// beside it. The time a party loses is to the grade it walks, so the router
/// keeps its gradient for choosing a path and the planner measures the path.
///
/// **Ruling IM** (`RIVER_LEG_CURRENT_SCOPE.md` §3): a channel stage's measured
/// current. `kmh` is the step-weighted mean, over the stage's channel points, of
/// `v_c cos(travel, flow)` in km/h, where `v_c` is the point's channel current
/// ([`river_class::current_ms`] of its discharge in m3/s and its slope,
/// [`JpWorld::channel_slope`]): `+` with the travel, `-` against it. `floor_share`
/// is the share of those steps whose slope fell to [`river_class::SLOPE_MIN`] (a
/// level reach), so the planner can say the floor was used rather than present it
/// as a measured slope. Built only for a journey with `JpPlan::river_current_im`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JpCurrent {
    pub kmh: f64,
    pub floor_share: f64,
    /// **Ruling IP** (HT-1): the stage's channel depth in metres for the draft gate,
    /// [`river_class::depth_m`] of the largest discharge among the points that gave
    /// the current (why the largest: `JpWorld::channel_current`). `None` when no such
    /// point had a finite discharge -- never a guessed depth.
    pub depth_m: Option<f64>,
}

/// What it must never be: a placeholder. A stage with no slope data carries
/// `JpStage::slope == None`, not a `JpSlope` with a zero grade.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JpSlope {
    /// Climbing part of the grade: metres climbed on the stage's land steps
    /// over its land length (`land gain / (land km x 1000)`). Never negative.
    pub rise: f64,
    /// Descending part of the grade: metres descended over the same length
    /// (`land loss / (land km x 1000)`). Never negative; a descent is
    /// recorded here, not as a negative `rise`.
    pub fall: f64,
    /// `true` when the stage rides a credited way (its points read a
    /// [`jp_road_cells`] row), which softens the slope term
    /// ([`JP_WAY_SLOPE_SHARE`]).
    pub on_way: bool,
}

impl JpSlope {
    /// The stage's unsigned length-weighted mean grade, `rise + fall` (0.1 =
    /// 10 %): the figure the stage inspector and the trace quote. Equal to the
    /// single `grade` field this struct carried before Ruling CG item 4, up to
    /// the rounding of summing the two halves separately.
    pub fn grade(&self) -> f64 {
        self.rise + self.fall
    }
}

/// Tobler's hiking-function exponent: walking speed `W = 6 exp(-3.5 |S +
/// 0.05|)` km/h at grade `S` (Tobler, W. 1993, *Three presentations on
/// geographical analysis and modeling*, NCGIA Technical Report 93-1). Cited.
pub const JP_TOBLER_K: f64 = 3.5;

/// Tobler's offset: the hiking function peaks at grade `S = -0.05` (a 5 %
/// descent, about 2.86 degrees), where `W = 6` km/h against `6 exp(-0.175)` =
/// 5.04 km/h on the flat. Same citation as [`JP_TOBLER_K`]. Cited.
pub const JP_TOBLER_OFFSET: f64 = 0.05;

/// The share of the grade a way keeps: a graded, cleared way eases a slope but
/// cannot remove it, so a stage on a way is walked as if its grade were
/// `0.5 x` the measured one, in both directions (uphill that is `exp(-3.5 x
/// 0.5 x S)`, the factor this constant gave before Ruling CG; downhill it
/// halves the descent that Tobler's curve sees). A **labelled judgement**
/// (Ruling CD item 2 says a road reduces the slope penalty, not by how much;
/// applying it to the grade rather than the exponent is this port's rule so
/// the uphill factor stays what it was); the same for every way class.
pub const JP_WAY_SLOPE_SHARE: f64 = 0.5;

/// Tobler's hiking function normalised to flat ground, `W(S) / W(0)`, at a
/// **signed** grade `S` (positive uphill, negative downhill):
/// `exp(-3.5 (|S + 0.05| - 0.05))`.
///
/// Written per branch so the uphill side is the exact expression the planner
/// used before Ruling CG item 4: for `S >= -0.05`, `|S + 0.05| - 0.05 = S`, so
/// the factor is `exp(-3.5 S)` (flat is exactly `1.0`, 10 % up is
/// `exp(-0.35)` = 0.705); below `-0.05` it is `exp(3.5 (S + 0.1))`, which
/// rises to its peak `exp(0.175)` = 1.191 at `S = -0.05`, returns to `1.0` at
/// `S = -0.1` and falls below flat beyond (a steep descent is slow: -30 % is
/// `exp(-0.7)` = 0.497, against 10 % up's 0.705 and 30 % up's 0.350).
/// `js_exp` (FDLIBM, V8's own `Math.exp`) per CLAUDE.md's libm rule.
pub fn jp_tobler_rel(s: f64) -> f64 {
    if s >= -JP_TOBLER_OFFSET {
        cartalith_jsmath::js_exp(-JP_TOBLER_K * s)
    } else {
        cartalith_jsmath::js_exp(JP_TOBLER_K * (s + 2.0 * JP_TOBLER_OFFSET))
    }
}

/// Ruling CD item 2, made asymmetric by Ruling CG item 4 (owner, 2026-10-12):
/// the `slope` speed multiplier for a land stage.
///
/// **The model.** The stage's mean grade `G` = [`JpSlope::grade`] is the same
/// figure the planner has used since 2026-10-12's along-track fix. The rule
/// added here: the stage's land km splits into a climbing part and a
/// descending part **in proportion to `rise` and `fall`**, and both parts are
/// walked at the same steepness `G` (up at `+G`, down at `-G`). That is the
/// one split under which the climbing part climbs exactly the stage's gain and
/// the descending part descends exactly its loss at a common grade. Time is
/// additive, so the stage factor is the length-weighted **harmonic** mean of
/// the two parts' Tobler factors ([`jp_tobler_rel`]):
///
/// `factor = G / (rise / W(+G') + fall / W(-G'))`, where `G' = share x G`,
/// `share` = [`JP_WAY_SLOPE_SHARE`] on a way and 1 off one.
///
/// **What stays the same.** A stage that only climbs (`fall == 0`) returns
/// `W(+G') = exp(-3.5 x share x G)`, the exact pre-Ruling-CG expression, so
/// it moves no bit. A stage with no grade (`G == 0`) is exactly `1.0`.
/// **What moves.** A stage that descends now gains Tobler's descent speed
/// (gentle) or loses it (steep, beyond 10 % after the way's share), where the
/// old symmetric rule charged it as a climb; reversing a route swaps `rise`
/// and `fall`, so A->B and B->A differ by the designed ratio.
///
/// **A labelled simplification**: a stage's real profile mixes many grades;
/// one mean grade per direction keeps the per-cell height quantisation of the
/// route's points from inflating time (a per-step harmonic mean over
/// sub-cell steps would see a zero-grade step then a steep jump). Not
/// Tobler's own aggregation; Tobler gives the speed at one grade.
///
/// Applies on every land terrain row, `Hills` (0.70) and `Mountain Trails`
/// (0.45) included, on top of the row's own factor: the owner clarified on
/// 2026-10-12 (Ruling CG item 4 addendum) that the existing slope on those
/// rows stays and only the asymmetry is added.
pub fn jp_slope_mod(s: &JpSlope) -> f64 {
    let share = if s.on_way { JP_WAY_SLOPE_SHARE } else { 1.0 };
    let (rise, fall) = (s.rise.max(0.0), s.fall.max(0.0));
    let g = share * (rise + fall);
    if fall == 0.0 {
        // Pure climb (or flat): the pre-Ruling-CG expression, bit for bit
        // (`js_exp(-0.0)` is exactly 1.0, so flat stays exact).
        return jp_tobler_rel(g);
    }
    if rise == 0.0 {
        return jp_tobler_rel(-g);
    }
    (rise + fall) / (rise / jp_tobler_rel(g) + fall / jp_tobler_rel(-g))
}

/// A stage that cannot be travelled as configured. The reference returns
/// `{blocked:"...", seasonal:true?}` in place of a computed stage; here that
/// is the error half of a `Result`, so a blocked stage cannot be read as a
/// computed one by accident.
#[derive(Debug, Clone, PartialEq)]
pub struct JpBlocked {
    pub reason: String,
    /// v1.51/v1.52: this stage is shut by the *season* (a snowed-in pass, a
    /// closed sailing season), not by the party's own configuration.
    pub seasonal: bool,
}

/// One multiplicative term of a stage's speed chain, in the exact order the
/// calculator applies it. `GUI_GAP_REGISTER.md` §7.12's own proposal for the
/// calculation trace (JP-05), and deliberately **not** the reference's
/// `formula` string: prose is presentation and stays in Godot, but *which*
/// factors were applied, in what order, with what value, is engine fact and
/// cannot be re-derived across the boundary without duplicating the tables.
///
/// The invariant every trace holds, and both `*_trace_reproduces_daily_km`
/// tests assert: `terms.map(factor).product() == daily_km`.
#[derive(Debug, Clone, PartialEq)]
pub struct JpTerm {
    /// Stable machine key (`"base"`, `"terrain"`, `"load"`, ...) -- Godot
    /// owns the human label.
    pub key: &'static str,
    /// What the factor was read off: the terrain name, the pace, the load
    /// percentage. Empty when the key alone says everything.
    pub detail: String,
    pub factor: f64,
}

/// `jpCalcLand`'s return (reference line 18912), minus its `formula` trace:
/// that string is presentation (`ARCHITECTURE.md` -- Godot owns it) and every
/// value it prints is a field here.
#[derive(Debug, Clone, PartialEq)]
pub struct JpLandCalc {
    pub daily_km: f64,
    pub days: f64,
    pub load_ratio: f64,
    pub cap: JpCapacity,
    /// `None` only when the party has no carrying capacity at all.
    pub resupply: Option<JpResupply>,
    pub transport_label: String,
    pub mount_key: Option<&'static str>,
    pub is_desert: bool,
    pub col_km: f64,
    pub col_mod: f64,
    pub dry_km: f64,
    /// Invariant on every path: `water_gap_days == waterDaysAt(daily_km)`, so
    /// the reported gap always belongs to the reported speed.
    pub water_gap_days: f64,
    pub supply_days: i64,
    /// The reference's own `portage` flag: the plan named a transport mode
    /// that is not a land transport, so the crew proceeds on foot.
    pub portage: bool,
    /// The resolved desert-water tier, `Some((label, auto))` -- `auto` marks
    /// the v1.51 map-derived path rather than an explicit user choice.
    pub desert_tier: Option<(&'static str, bool)>,
    /// The speed chain, term by term ([`JpTerm`]).
    pub trace: Vec<JpTerm>,
    /// Ruling BS: days of provisions the party actually carries between
    /// restocks -- `supply_days`, unless the capacity cap shortened it
    /// (`carry_capped`). `None` where no
    /// provisions are carried at all: `carry_food` off, Haste (which skips
    /// the loop that computes it), or a party with no carrying capacity.
    pub carry_days: Option<f64>,
    /// `true` when `carry_days` was shortened because a full interval would
    /// not fit -- the stage then needs more stops than `supply_days` implies.
    pub carry_capped: bool,
}

/// `jpCalcWater`'s return (reference line 19124), same `formula` omission.
#[derive(Debug, Clone, PartialEq)]
pub struct JpWaterCalc {
    pub daily_km: f64,
    pub days: f64,
    pub load_ratio: f64,
    pub resupply: JpResupply,
    pub transport_label: String,
    pub crew: u32,
    pub hold_kg: f64,
    pub food_needed: f64,
    pub water_needed: f64,
    /// Hours under way per day for this water type (`jp_water_window`) --
    /// the *sailing window* `JOURNEY_PLANNER_SPEC.md` §8 asks for per water
    /// leg (JP-09). It is already a factor of `daily_km`; carried out
    /// explicitly because nothing else across the boundary can recover it.
    pub sailing_window_h: f64,
    /// The speed chain, term by term ([`JpTerm`]).
    pub trace: Vec<JpTerm>,
    /// **Ruling IM**: the hull was hauled from the bank ([`river_class::TRACKING_KMH`]
    /// on a [`river_class::TRACKING_HOURS`] day) because the current it sailed
    /// against beat its speed through the water. `false` on every stage planned
    /// without a measured current.
    pub tracking: bool,
}

/// `jpCalcLand` (reference line 18912, a port of V1.915's `calcLand`): one
/// land stage's real daily distance and duration, through the hard
/// feasibility blocks, the speed chain, and v1.51's supply/load/speed
/// convergence loop.
pub fn jp_calc_land(st: &JpStage, plan: &JpPlan) -> Result<JpLandCalc, JpBlocked> {
    jp_calc_land_ex(st, plan, None)
}

/// [`jp_calc_land`] plus a Travel Library animal-stat/terrain override --
/// see [`JpAnimalResolver`]. Identical to [`jp_calc_land`] when `animals` is
/// `None`.
pub fn jp_calc_land_ex(
    st: &JpStage,
    plan: &JpPlan,
    animals: Option<&JpAnimalResolver>,
) -> Result<JpLandCalc, JpBlocked> {
    let blocked = |reason: String| JpBlocked {
        reason,
        seasonal: false,
    };
    let distance = st.km;
    let terrain = st.terrain.as_str();
    let biome_key = st.biome.as_str();
    let season = plan.season.as_str();
    let group = plan.party.group_size.max(1);
    let hours_raw = if plan.hours.is_finite() && plan.hours != 0.0 {
        plan.hours
    } else {
        8.0
    };
    let hours = hours_raw.clamp(1.0, 16.0);
    let plan_kmh = jp_land_transport_kmh(&plan.transport);
    let portage = plan_kmh.is_none();
    let transport = if portage {
        "Walking"
    } else {
        plan.transport.as_str()
    };
    let (carts, wagons, travois, sleds) = (
        plan.party.carts,
        plan.party.wagons,
        plan.party.travois,
        plan.party.sleds,
    );
    let pack_animals = plan.party.pack_animals();

    // hard feasibility blocks
    if (wagons > 0 || carts > 0) && JP_WHEEL_BLOCKED.contains(&terrain) {
        return Err(blocked(format!(
            "Wheeled vehicles cannot traverse {terrain}. Remove carts/wagons or reroute."
        )));
    }
    if transport == "Baggage Train"
        && JP_WHEEL_BLOCKED.contains(&terrain)
        && !(travois > 0 || pack_animals > 0)
    {
        return Err(blocked(format!(
            "A baggage train cannot operate on {terrain}. Add travois or pack animals, or reroute."
        )));
    }
    if transport == "Mounted Rider" && jp_mount_blocked(terrain) {
        return Err(blocked(format!(
            "Mounted travel is not viable in {terrain}. Switch to Walking or reroute."
        )));
    }
    if let Some(closure) = jp_seasonal_closure(terrain, biome_key, season, plan.seasonal_closures) {
        return Err(JpBlocked {
            reason: closure,
            seasonal: true,
        });
    }

    let mount_key = if transport == "Mounted Rider" {
        Some(plan.resolve_mount())
    } else {
        None
    };
    let mount_anim = mount_key.and_then(|k| resolve_animal_stats(k, animals));
    // v1.43: the pace-setting animal is resolved whenever the party HAS
    // animals, not only for a Mounted Rider -- a ten-camel caravan gets the
    // camel's desert affinity (and its marsh penalty) just as a lone rider does.
    let pace_anim_key = mount_key.or(if pack_animals > 0 {
        Some(plan.resolve_mount())
    } else {
        None
    });
    let train_pace = if transport == "Baggage Train" {
        Some(jp_train_pace(&plan.party))
    } else {
        None
    };
    let animal_paced =
        mount_anim.is_some() || train_pace.is_some_and(|t| t.label != "porter-borne");

    let w_w = jp_weather_factor(
        plan.weather_override.as_deref(),
        biome_key,
        season,
        pace_anim_key,
    );
    let mut t_mod = match pace_anim_key {
        Some(k) => match resolve_animal_terrain_mod(k, terrain, animals) {
            Ok(m) => m,
            // TRAVEL_LIBRARY_SPEC.md §3.1's per-terrain `blocked` -- a real
            // hard block, the same shape as the wheeled-vehicle/mount checks
            // above, not merely a very small multiplier.
            Err(()) => {
                return Err(blocked(format!(
                    "{k} cannot cross {terrain} -- its Travel Library entry marks this terrain blocked. Choose a different animal, or reroute."
                )));
            }
        },
        None => jp_terrain_land_mod(terrain),
    };
    t_mod = jp_surface_gain(t_mod, animal_paced);
    let sled_on_snow = sleds > 0 && terrain == "Snow / Ice";
    if sled_on_snow {
        t_mod = 1.0; // runners glide where wheels lock
    }
    let r_mod = jp_route_mod("land", &st.route_cond);
    // Ruling CD item 2: the slope term. `None` (no slope data) applies no term
    // and no trace entry -- the reference's chain; `x * 1.0` is exact, so the
    // `1.0` below changes no bit of an unsloped stage, and flat ground's
    // `Some` term is exactly 1.0 too (`jp_slope_mod`). Applied on every land
    // row, `Hills` / `Mountain Trails` included (Ruling CG item 4 addendum).
    let s_mod = st.slope.as_ref().map(jp_slope_mod);
    let p_mod = jp_pace_mod(&plan.pace);
    let i_mod = jp_infra_mod(&st.infra);
    let is_haste = plan.pace == "Haste";
    let (cls_label, cls_coord) = jp_group_class(group);
    let c_mod = if is_haste { 1.0 } else { cls_coord };
    let f_mod = if is_haste { 1.0 } else { jp_fatigue(hours) };
    let g_mod = if is_haste {
        1.0
    } else {
        jp_grazing(&plan.grazing).0
    };
    let biome = jp_biome(biome_key);
    let is_desert = biome.is_some_and(|b| b.desert_like);

    // v1.51/v1.84: the desert tier is desert-only, and on 'auto' it is derived
    // from this stage's own measured waterless run once a speed is known.
    let dw_auto = plan.desert_water_auto();
    let mut desert_speed = 1.0;
    let mut desert_reserve = 1.1;
    let mut desert_tier: Option<(&'static str, bool)> = None;
    if is_desert && !dw_auto {
        let key = plan.desert_water.as_deref().unwrap_or("");
        let (label, dw) = match jp_desert_water(key) {
            Some(dw) => (
                JP_DESERT_WATER_KEYS
                    .iter()
                    .find(|&&k| k == key)
                    .copied()
                    .expect("matched key"),
                dw,
            ),
            None => (
                "Established Caravan Route",
                jp_desert_water("Established Caravan Route").expect("real key"),
            ),
        };
        desert_speed = dw.2;
        desert_reserve = dw.1;
        desert_tier = Some((label, false));
    }

    let forage = if is_haste {
        Foraging {
            move_mod: 1.0,
            reduction: 0.0,
            water_reduction: 0.0,
        }
    } else {
        jp_foraging(
            &plan.foraging,
            biome_key,
            terrain,
            season,
            group,
            st.wildlife_forage_mod,
        )
    };
    let base_speed = match (mount_anim, train_pace) {
        (Some(a), _) => a.mounted_speed_kmh,
        (None, Some(t)) => t.kmh,
        (None, None) => jp_land_transport_kmh(transport).unwrap_or(4.0),
    };
    let cap = jp_capacity_ex(plan, biome_key, season, animals);
    let ratio0 = if cap.capacity > 0.0 {
        cap.total_mass / cap.capacity
    } else {
        0.0
    };
    // v1.63: a stage this overloaded cannot depart at all. Checked on the
    // un-iterated ratio, whose driver (cargo) never shrinks.
    //
    // Ruling BS (2026-09-28, DECISIONS §7p): the reference tested the GROSS
    // mass here -- cargo plus a full `supply_days` of unforaged food and
    // fodder -- so a party the land would feed, or that could restock on the
    // way, was refused before foraging or resupply was ever considered. Off
    // Haste the test is now on the cargo alone, the one part of the load no
    // resupply stop lightens; the supplies are judged after foraging by the
    // convergence loop below and, route-wide, by `jp_resupply_walk`. Haste
    // keeps the gross test: a forced march forgoes foraging
    // (`forage` is the identity above) and does not stop to trade.
    let cargo_ratio = if cap.capacity > 0.0 {
        cap.cargo / cap.capacity
    } else {
        0.0
    };
    if cap.capacity > 0.0 && is_haste && ratio0 > JP_LOAD_INVALID_RATIO {
        return Err(blocked(format!(
            "Overloaded {}% of capacity ({} carried vs {} rated) — no party departs in this state. \
             Assign pack animals or a cart/wagon for this stage, reduce cargo, or split the load across a resupply stop.",
            js_fixed(ratio0 * 100.0, 0),
            jp_fmt_kg(cap.total_mass),
            jp_fmt_kg(cap.capacity)
        )));
    }
    if cap.capacity > 0.0 && !is_haste && cargo_ratio > JP_LOAD_INVALID_RATIO {
        return Err(blocked(format!(
            "The cargo alone is {}% of capacity ({} carried vs {} rated) — no party departs in this state, \
             and no resupply stop lightens cargo. Assign pack animals or a cart/wagon for this stage, or reduce cargo.",
            js_fixed(cargo_ratio * 100.0, 0),
            jp_fmt_kg(cap.cargo),
            jp_fmt_kg(cap.capacity)
        )));
    }
    let pen0 = jp_load_penalty(ratio0);
    let l_mod = if is_haste {
        1.0
    } else if cap.capacity > 0.0 {
        pen0.load_mod
    } else {
        1.0
    };
    let col_km = jp_column_length_km(&plan.party, terrain);
    let dry_km = st.dry_km.max(0.0);

    // Days between water sources, floored at half a day -- you cannot water
    // more often than you make camp. An explicit desert tier's own gap wins,
    // which is what makes the dropdown an override rather than a suggestion.
    let water_days_at = |spd: f64| -> f64 {
        if is_desert && !dw_auto {
            return plan
                .desert_water
                .as_deref()
                .and_then(jp_desert_water)
                .map(|dw| dw.0)
                .unwrap_or(3.0);
        }
        #[allow(clippy::neg_cmp_op_on_partial_ord)]
        if !(dry_km > 0.0) {
            return 0.5;
        }
        (dry_km / spd.max(0.01)).max(0.5)
    };

    // The auto tier's input (a gap in days) depends on speed and its output
    // changes speed, so the circle is broken with one pre-pass at the
    // un-modified speed -- enough, because the tier is a 4-step ladder.
    let raw_no_desert = base_speed
        * hours
        * t_mod
        * r_mod
        * s_mod.unwrap_or(1.0)
        * c_mod
        * p_mod
        * i_mod
        * w_w
        * f_mod
        * g_mod
        * forage.move_mod;
    if is_desert && dw_auto {
        let k = jp_desert_tier_for_gap(water_days_at(raw_no_desert.max(0.01)));
        let dw = jp_desert_water(k).expect("jp_desert_tier_for_gap returns a real key");
        desert_speed = dw.2;
        desert_reserve = dw.1;
        desert_tier = Some((k, true));
    }
    let raw_daily = raw_no_desert * desert_speed;
    let col_mod = jp_column_factor(col_km, raw_daily);
    let base_daily = raw_daily * l_mod * col_mod;
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    if !(base_daily > 0.0) {
        return Err(blocked("Effective speed is zero.".to_string()));
    }

    let mut daily_km = base_daily;
    let mut days = distance / daily_km;
    let mut resupply: Option<JpResupply> = None;
    let mut load_ratio = ratio0;
    // The load term the REPORTED speed was actually reached under. Plain
    // assignment inside the loop below, never a re-derivation: recomputing it
    // as `daily_km / (raw_daily * col_mod)` would introduce two float
    // operations into a value the parity tests read.
    let mut load_mod_final = l_mod;
    let carry_food = plan.carry_food;
    let grazing_mod = jp_season_mods(season).map(|(_, g)| g).unwrap_or(1.0);
    let settlement_days = plan.supply_days.max(1) as f64;
    let mut water_gap_days = water_days_at(base_daily);
    // Ruling BS: the provisions interval the party actually carries, as the
    // loop last computed it. `carry_days` stays `None` when no provisions are
    // carried at all (`carry_food` off, Haste, or no capacity) -- never a
    // plausible-looking day count.
    let mut carry_days: Option<f64> = None;
    let mut carry_capped = false;
    // The stage's OWN load was capped (its food for `eff_settlement` did not
    // fit) -- narrower than `carry_capped`, which also flags a full
    // `supply_days` pack that would not fit on a stage short enough not to
    // need one. Only this one may touch the stage's own numbers.
    let mut stage_capped = false;
    let mut capped_total_mass = cap.total_mass;

    if !is_haste && cap.capacity > 0.0 {
        // convergence loop: supplies for the ACTUAL trip length <-> load
        // penalty <-> speed. Both of its intervals are measurements, not
        // constants (v1.51): the water gap is this stage's own dry run at the
        // speed reached so far, the food interval the party's own supplyDays.
        for _ in 0..12 {
            water_gap_days = water_days_at(daily_km);
            let eff_water_gap = water_gap_days.min(days);
            let eff_settlement = settlement_days.min(days);
            let human_food_net = group as f64 * JP_HUMAN_FOOD * (1.0 - forage.reduction);
            let grazed_off = if is_desert {
                0.0
            } else {
                biome.map(|b| b.grazing).unwrap_or(0.0)
                    * grazing_mod
                    * (1.0 - jp_grazing(&plan.grazing).1)
            };
            let animal_food_net =
                (cap.animal_food_daily + cap.draft_food_daily) * (1.0 - grazed_off);
            // Ruling BS, "carry only the gap": both terms are already net of
            // what the land provides -- `forage.reduction` (biome x season x
            // wildlife x terrain) off the people's food, `grazed_off` (biome
            // grazing x season) off the animals' -- and this was already true
            // before the ruling. What the ruling changes is the next step.
            let food_day = human_food_net + animal_food_net;
            // v1.84: outside an arid biome water contributes zero mass -- it
            // is assumed abundant and collectable as the party goes.
            let water_needed = if is_desert {
                (group as f64 * cap.human_water_rate
                    + cap.animal_water_daily
                    + cap.draft_water_daily)
                    * eff_water_gap
                    * desert_reserve
                    * (1.0 - forage.water_reduction)
            } else {
                0.0
            };
            // Ruling BS, "retire the hard block": when a full provisions
            // interval would not fit, the party carries only what does and
            // restocks sooner -- the interval shrinks until the load is exactly
            // the rated capacity, and `jp_resupply_walk` places the extra stops
            // on the real route. Applied only while the cargo and this
            // stretch's water fit on their own: food is the one term a stop
            // shortens. When they do not, no stop inside the stretch helps
            // and the pre-ruling overload path below stands, unchanged.
            let fits = carry_food && food_day > 0.0 && cap.cargo + water_needed < cap.capacity;
            // Days of food the capacity left over after cargo and water holds.
            let fit_days = if fits {
                (cap.capacity - cap.cargo - water_needed) / food_day
            } else {
                f64::INFINITY
            };
            let mut carry = eff_settlement;
            let mut capped = false;
            if fits && cap.cargo + food_day * eff_settlement + water_needed > cap.capacity {
                carry = fit_days;
                capped = true;
            }
            let food_needed = if carry_food { food_day * carry } else { 0.0 };
            let total_mass = cap.cargo + food_needed + water_needed;
            if carry_food {
                // What leaves the last restock point: the full `supply_days`
                // unless that does not fit. Deliberately not `carry`, whose
                // `min(days)` (via `eff_settlement`) is this stage's own
                // accounting -- it only has to feed itself -- and would read
                // a short stage as a short range to the route walk.
                carry_days = Some(settlement_days.min(fit_days));
            }
            carry_capped = capped || fit_days < settlement_days;
            stage_capped = capped;
            capped_total_mass = total_mass;
            load_ratio = total_mass / cap.capacity;
            let pen = jp_load_penalty(load_ratio).load_mod;
            load_mod_final = pen;
            let next = raw_daily * col_mod * pen;
            let new_days = distance / next;
            if (new_days - days).abs() < 0.01 {
                daily_km = next;
                days = new_days;
                water_gap_days = water_days_at(daily_km);
                resupply = Some(jp_capped_resupply(
                    jp_assess_resupply(
                        total_mass,
                        cap.capacity,
                        days,
                        daily_km,
                        if is_desert {
                            water_gap_days
                        } else {
                            f64::INFINITY
                        },
                        if capped { carry } else { settlement_days },
                        carry_food,
                        if is_desert { dry_km } else { 0.0 },
                    ),
                    capped,
                ));
                break;
            }
            daily_km = next;
            days = new_days;
        }
        if resupply.is_none() {
            // Non-convergence fallback. Uncapped, this is the pre-ruling call
            // on the gross mass, byte for byte; capped, the gross mass is
            // exactly the full interval the party no longer carries, so the
            // loop's own last (capped) mass and interval are assessed instead.
            resupply = Some(jp_capped_resupply(
                jp_assess_resupply(
                    if stage_capped { capped_total_mass } else { cap.total_mass },
                    cap.capacity,
                    days,
                    daily_km,
                    if is_desert {
                        water_gap_days
                    } else {
                        f64::INFINITY
                    },
                    match (stage_capped, carry_days) {
                        (true, Some(c)) => c,
                        _ => settlement_days,
                    },
                    carry_food,
                    if is_desert { dry_km } else { 0.0 },
                ),
                stage_capped,
            ));
        }
    } else if cap.capacity > 0.0 {
        resupply = Some(jp_assess_resupply(
            cap.total_mass,
            cap.capacity,
            days,
            daily_km,
            if is_desert {
                water_gap_days
            } else {
                f64::INFINITY
            },
            settlement_days,
            carry_food,
            if is_desert { dry_km } else { 0.0 },
        ));
    }

    // v1.67: the same JP_LOAD_INVALID_RATIO cutoff, checked on the ratio the
    // water math actually converges to -- the loop's own feedback (slower ->
    // longer gap -> more water -> slower) can converge at a stable but
    // physically absurd load the ratio0 check never sees.
    //
    // Ruling BS: this is now reached only where the food cap above could not
    // apply -- the cargo and this stretch's own water already fill the
    // party -- so the message names that stretch, which is the ruling's one
    // remaining reason to block. The desert case is the waterless run
    // between two drinking-water points; the other is cargo that already
    // fills the party before any food is packed.
    if !is_haste && cap.capacity > 0.0 && load_ratio > JP_LOAD_INVALID_RATIO {
        let pct = js_fixed(load_ratio * 100.0, 0);
        let carried = jp_fmt_kg(load_ratio * cap.capacity);
        let rated = jp_fmt_kg(cap.capacity);
        return Err(blocked(if is_desert && dry_km > 0.0 {
            format!(
                "The {} km waterless stretch on this stage (~{} d between water sources) cannot be carried: its water, even after foraging, pushes the load to {pct}% of capacity ({carried} vs {rated} rated), and no resupply point lies inside it. \
                 Reduce cargo, add pack animals, reroute past water, or cross in a wetter season.",
                js_fixed(dry_km, 0),
                js_fixed(water_days_at(daily_km), 1)
            )
        } else if is_desert {
            format!(
                "Carrying enough water for this stretch pushes the load to {pct}% of capacity ({carried} vs {rated} rated) — no party departs in this state. \
                 Reduce cargo, add pack animals, reroute past water, or cross in a wetter season."
            )
        } else {
            format!(
                "The cargo already fills this party ({} vs {rated} rated), so even the shortest stretch of supplies pushes the load to {pct}% of capacity — no party departs in this state, and no resupply stop lightens cargo. \
                 Reduce cargo or add pack animals.",
                jp_fmt_kg(cap.cargo)
            )
        }));
    }
    // The REPORTED gap must belong to the REPORTED speed, on every path.
    water_gap_days = water_days_at(daily_km);

    let transport_label = match (mount_anim, train_pace) {
        (Some(a), _) => format!("{transport} — {}", a.label),
        (None, Some(t)) => format!("{transport} — {}", t.label),
        (None, None) => transport.to_string(),
    };
    // JP-05's calculation trace, in the calculator's own application order:
    // `raw_no_desert` above, then `desert_speed`, `col_mod`, and the load
    // term the loop converged on. Every factor is a variable already in
    // scope -- nothing here is recomputed, so nothing here can disagree with
    // the number above it.
    let term = |key: &'static str, detail: String, factor: f64| JpTerm { key, detail, factor };
    let mut trace = vec![
        term("base", transport_label.clone(), base_speed),
        term("hours", format!("{} h/day", js_fixed(hours, 1)), hours),
        term("terrain", terrain.to_string(), t_mod),
        term("route", st.route_cond.clone(), r_mod),
    ];
    // Ruling CD item 2: present exactly when the product above applied it.
    if let (Some(s), Some(f)) = (st.slope, s_mod) {
        let way = if s.on_way { " · on a way" } else { "" };
        // Ruling CG item 4: the detail names the split the factor reads, so
        // the same grade over a reversed route explains its different factor.
        trace.push(term(
            "slope",
            format!(
                "{} % grade · {} % up / {} % down{way}",
                js_fixed(s.grade() * 100.0, 1),
                js_fixed(s.rise * 100.0, 1),
                js_fixed(s.fall * 100.0, 1)
            ),
            f,
        ));
    }
    trace.extend([
        term("group", cls_label.to_string(), c_mod),
        term("pace", plan.pace.clone(), p_mod),
        term("infra", st.infra.clone(), i_mod),
        term(
            "weather",
            plan.weather_override.clone().unwrap_or_else(|| format!("auto · {season}")),
            w_w,
        ),
        term("fatigue", format!("{} h/day", js_fixed(hours, 1)), f_mod),
        term("grazing", plan.grazing.clone(), g_mod),
        term("foraging", plan.foraging.clone(), forage.move_mod),
        term(
            "desert water",
            desert_tier.map_or_else(String::new, |(l, _)| l.to_string()),
            desert_speed,
        ),
        term("column", format!("{} km of column", js_fixed(col_km, 1)), col_mod),
        term(
            "load",
            format!("{}% of capacity", js_fixed(load_ratio * 100.0, 0)),
            load_mod_final,
        ),
    ]);
    Ok(JpLandCalc {
        daily_km,
        days,
        load_ratio,
        cap,
        resupply,
        transport_label,
        mount_key,
        is_desert,
        col_km,
        col_mod,
        dry_km,
        water_gap_days,
        supply_days: plan.supply_days.max(1),
        portage,
        desert_tier,
        trace,
        carry_days,
        carry_capped,
    })
}

/// Ruling BS: re-labels a resupply assessment whose interval was shortened
/// by the capacity cap in [`jp_calc_land_ex`]. `jp_assess_resupply` names the
/// food interval `"food / settlement"` because in the reference that interval
/// is always the party's own `supplyDays`; once it is the capacity cap
/// instead, calling it a settlement interval would name a constraint it did
/// not measure (the v1.51 defect `JpResupply::cause` exists to prevent).
/// Identity when `capped` is false, so every uncapped stage is untouched.
fn jp_capped_resupply(mut r: JpResupply, capped: bool) -> JpResupply {
    if capped && r.limited_by.as_deref() == Some("food / settlement") {
        r.limited_by = Some("capacity".to_string());
        r.verdict = r.verdict.replace(
            "Binding: food / settlement.",
            "Binding: capacity — the party carries only what it can lift and restocks on the way.",
        );
    }
    r
}

/// `jpCalcWater` (reference line 19124, a port of V1.915's `calcWater`): one
/// river or sea stage. The plan's `hours` slider is a land concept and is
/// deliberately not read here -- how long a hull is under way is a property
/// of the water (`jp_water_window`, v1.43).
pub fn jp_calc_water(st: &JpStage, plan: &JpPlan) -> Result<JpWaterCalc, JpBlocked> {
    jp_calc_water_ex(st, plan, None)
}

/// [`jp_calc_water`] plus a Travel Library vessel override -- see
/// [`JpVesselResolver`]. Identical to [`jp_calc_water`] when `vessels` is
/// `None`.
pub fn jp_calc_water_ex(
    st: &JpStage,
    plan: &JpPlan,
    vessels: Option<&JpVesselResolver>,
) -> Result<JpWaterCalc, JpBlocked> {
    let blocked = |reason: String| JpBlocked {
        reason,
        seasonal: false,
    };
    let distance = st.km;
    let cat = st.cat.as_str();
    let terrain = st.terrain.as_str();
    let biome_key = st.biome.as_str();
    let season = plan.season.as_str();
    let passengers = plan.party.group_size.max(0) as f64;
    let cargo = plan.party.cargo_kg.max(0.0);
    let mut hours = jp_water_window(cat, terrain);
    let Some(ship) = resolve_ship_stats_for(&plan.vessel, vessels, plan.hull_table_io) else {
        return Err(blocked("No vessel selected for the water leg.".to_string()));
    };
    let is_haste = plan.pace == "Haste";
    if let Some(b) = jp_vessel_water_block(&ship, cat, terrain, &plan.vessel) {
        return Err(blocked(b));
    }
    // Ruling IP (`HULL_TABLE_SCOPE.md` §4): on a river stage of a journey with the
    // rebalanced table, the hull's river speed, its draft against the stage's
    // depth, and its upstream rule. `None` (switch off, a sea stage, a hull the
    // table does not model) is the reference's hull, untouched.
    let hull_io = (plan.hull_table_io && cat == "river").then(|| jp_hull_io(&plan.vessel)).flatten();
    let speed_kmh = hull_io.and_then(|h| h.river_kmh).unwrap_or(ship.speed_kmh);
    if let Some(h) = hull_io {
        if let Some(d) = st.depth_m
            && d < h.draft_m * DRAFT_MARGIN
        {
            return Err(blocked(format!(
                "Too shallow for the {}: about {} m deep here, and it draws {} m (it needs {} m).",
                plan.vessel,
                js_fixed(d, 1),
                js_fixed(h.draft_m, 1),
                js_fixed(h.draft_m * DRAFT_MARGIN, 2)
            )));
        }
        if h.upstream == JpUpstream::Never {
            match st.current_kmh {
                Some(vc) if vc > 0.0 => hours = DRIFT_HOURS,
                Some(vc) => {
                    return Err(blocked(format!(
                        "A {} only goes downstream, and this stage runs against the current ({} km/h).",
                        plan.vessel,
                        js_fixed(vc, 1)
                    )));
                }
                None => {
                    return Err(blocked(format!(
                        "A {} only goes downstream, and this stage has no measured current to say which way the river runs.",
                        plan.vessel
                    )));
                }
            }
        }
    }
    let towed = hull_io.is_some_and(|h| h.upstream == JpUpstream::Towed);
    // v1.52: the sailing season, checked AFTER the vessel rating so a hull
    // that could never be here at all still reports that first.
    if cat == "sea"
        && let Some(shut) = jp_sea_closure(terrain, season, plan.seasonal_closures)
    {
        return Err(JpBlocked {
            reason: shut,
            seasonal: true,
        });
    }
    let w_w = jp_weather_factor(plan.weather_override.as_deref(), biome_key, season, None);
    let t_mod = jp_terrain_water_mod(cat, terrain);
    let r_mod = jp_route_mod(cat, &st.route_cond);
    let p_mod = jp_pace_mod(&plan.pace);
    let i_mod = jp_infra_mod(&st.infra);
    let biome = jp_biome(biome_key);
    let total_aboard = ship.crew as f64 + passengers;
    // Ruling IP follow-up: the passengers' own mass, only on a river stage of a hull the
    // rebalanced table models and only with the journey's `hull_pax_io` (else 0, the
    // reference's hold: cargo, food and water).
    let pax_kg = if plan.hull_pax_io && hull_io.is_some() { passengers * JP_PERSON_KG } else { 0.0 };
    let human_water_rate = jp_human_water_rate(biome_key);
    let human_food_daily = total_aboard * JP_HUMAN_FOOD;
    let human_water_daily = total_aboard * human_water_rate;
    // Ruling IM (`RIVER_LEG_CURRENT_SCOPE.md` §3.2-3.3): on a channel stage with a
    // measured current the boat moves at its speed through the water plus the
    // current along its heading, `v_g = v_h + v_c cos θ`, so upstream on a flowing
    // river always costs and costs the slowest hull most; where that falls below
    // the tracking speed against the current, the crew hauls it from the bank.
    // `v_h` is the hull's speed with every other term applied (terrain, pace,
    // infrastructure, weather); the load penalty below then scales the ground
    // speed as it scales every water stage's (a labelled simplification). Without
    // a measured current this is the reference's product, untouched.
    let current = if cat == "river" { st.current_kmh } else { None };
    let mut tracking = false;
    let (base_daily0, route_term) = match current {
        None => (speed_kmh * hours * t_mod * r_mod * p_mod * i_mod * w_w, (st.route_cond.clone(), r_mod)),
        Some(vc) => {
            let v_w = speed_kmh * t_mod * p_mod * i_mod * w_w;
            let v_g = v_w + vc;
            // Tracking only where the hauled day is still shorter than the hull's
            // own day in still water: a hull slower than its haulers (a River
            // Barge's 2 km/h sailing window comes to about 14 km a day, under the
            // haulers' 18) would otherwise go faster upstream than on still water.
            // Such a hull, against a current it cannot stem, cannot make the stage.
            let daily = if !(v_w > 0.0) {
                0.0
            } else if towed && vc < 0.0 {
                // Ruling IP (HQ4): the barge goes upstream only on the tow line, at
                // the team's pace whatever the current, over the sailing window.
                tracking = true;
                TOW_KMH * hours
            } else if vc < 0.0
                && v_g < river_class::TRACKING_KMH
                && river_class::TRACKING_KMH * river_class::TRACKING_HOURS < v_w * hours
            {
                tracking = true;
                river_class::TRACKING_KMH * river_class::TRACKING_HOURS
            } else if v_g > 0.0 {
                v_g * hours
            } else {
                return Err(blocked(format!(
                    "The current here ({} km/h against the {}) is stronger than it can make headway against.",
                    js_fixed(-vc, 1),
                    plan.vessel
                )));
            };
            let detail = if tracking && towed {
                format!(
                    "{} · current {} km/h: towed from the bank at {} km/h (no towpath model: towing assumed everywhere)",
                    st.route_cond,
                    js_fixed(vc, 1),
                    js_fixed(TOW_KMH, 1)
                )
            } else if tracking {
                format!(
                    "{} · current {} km/h beats the hull: tracked from the bank at {} km/h, {} h a day",
                    st.route_cond,
                    js_fixed(vc, 1),
                    js_fixed(river_class::TRACKING_KMH, 1),
                    js_fixed(river_class::TRACKING_HOURS, 0)
                )
            } else {
                format!("{} · current {}{} km/h", st.route_cond, if vc >= 0.0 { "+" } else { "" }, js_fixed(vc, 1))
            };
            let factor = if v_w > 0.0 && hours > 0.0 { daily / (v_w * hours) } else { 0.0 };
            (daily, (detail, factor))
        }
    };
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    if !(base_daily0 > 0.0) {
        return Err(blocked("Effective speed is zero.".to_string()));
    }
    let mut daily_km = base_daily0;
    let mut trip_days = distance / daily_km;
    // See `jp_calc_land_ex`'s own `load_mod_final`: assigned, never
    // re-derived, so the trace cannot disagree with `daily_km`.
    let mut load_mod_final = 1.0;
    let river_settlement: f64 = 2.0;
    let carry_food = plan.carry_food;
    let (mut food_needed, mut water_needed) = (0.0, 0.0);
    for _ in 0..6 {
        food_needed = if carry_food {
            if cat == "sea" {
                human_food_daily * trip_days * 1.10
            } else {
                human_food_daily * river_settlement.min(trip_days)
            }
        } else {
            0.0
        };
        water_needed = if cat == "sea" {
            human_water_daily * trip_days * 1.10
        } else {
            human_water_daily
                * river_settlement.min(trip_days)
                * if biome.is_some_and(|b| b.desert_like) {
                    2.0
                } else {
                    1.10
                }
        };
        let total_load = cargo + pax_kg + food_needed + water_needed;
        if total_load > ship.cargo_kg {
            return Err(blocked(format!(
                "Hold overloaded: {} exceeds {}'s {} capacity{}.",
                jp_fmt_kg(total_load),
                plan.vessel,
                jp_fmt_kg(ship.cargo_kg),
                if pax_kg > 0.0 { format!(" (the load counts the {} aboard at {} each)", js_fixed(passengers, 0), jp_fmt_kg(JP_PERSON_KG)) } else { String::new() }
            )));
        }
        let pen = if is_haste {
            1.0
        } else {
            jp_load_penalty(total_load / ship.cargo_kg).load_mod
        };
        load_mod_final = pen;
        let next = base_daily0 * pen;
        let nd = distance / next;
        if (nd - trip_days).abs() < 0.01 {
            daily_km = next;
            trip_days = nd;
            break;
        }
        daily_km = next;
        trip_days = nd;
    }
    let total_load = cargo + pax_kg + food_needed + water_needed;
    let load_ratio = total_load / ship.cargo_kg;
    let resupply = if cat == "sea" {
        JpResupply {
            feasible: true,
            stops_needed: Some(0),
            limited_by: None,
            cause: None,
            binding_interval: None,
            interval_km: None,
            verdict: format!(
                "Loaded at port — no en-route resupply required ({}% hold).",
                js_fixed(load_ratio * 100.0, 0)
            ),
        }
    } else {
        jp_assess_resupply(
            total_load,
            ship.cargo_kg,
            trip_days,
            daily_km,
            river_settlement,
            river_settlement,
            carry_food,
            0.0,
        )
    };
    let term = |key: &'static str, detail: String, factor: f64| JpTerm { key, detail, factor };
    // Ruling IP: the base names a river speed that is not the table's (the
    // Longship rowed) and the sailing window names a drift day; neither changes
    // the chain's product.
    let base_detail = match hull_io {
        Some(h) if h.river_kmh.is_some() => {
            format!("{} · rowed on a river ({} km/h at sea)", plan.vessel, js_fixed(ship.speed_kmh, 1))
        }
        _ => plan.vessel.clone(),
    };
    let window_detail = if hull_io.is_some_and(|h| h.upstream == JpUpstream::Never) {
        format!("{terrain} · {} h/day drifting with the current", js_fixed(hours, 0))
    } else {
        format!("{terrain} · {} h/day", js_fixed(hours, 0))
    };
    let mut trace = vec![
        term("base", base_detail, speed_kmh),
        term("sailing window", window_detail, hours),
        term("terrain", terrain.to_string(), t_mod),
        term("route", route_term.0, route_term.1),
        term("pace", plan.pace.clone(), p_mod),
        term("infra", st.infra.clone(), i_mod),
        term(
            "weather",
            plan.weather_override.clone().unwrap_or_else(|| format!("auto · {season}")),
            w_w,
        ),
        term(
            "load",
            format!("{}% of hold", js_fixed(load_ratio * 100.0, 0)),
            load_mod_final,
        ),
    ];
    // Ruling IP (HT-4): the draft gate the stage passed, as a factor-1 row so the
    // trace names the depth and the draft without changing its product.
    if let (Some(h), Some(d)) = (hull_io, st.depth_m) {
        trace.push(term(
            "depth",
            format!("about {} m deep · draws {} m (needs {} m)", js_fixed(d, 1), js_fixed(h.draft_m, 1), js_fixed(h.draft_m * DRAFT_MARGIN, 2)),
            1.0,
        ));
    }
    Ok(JpWaterCalc {
        daily_km,
        days: trip_days,
        load_ratio,
        resupply,
        transport_label: format!(
            "{} — {}",
            if cat == "sea" {
                "Sea Faring"
            } else {
                "River Transport"
            },
            plan.vessel
        ),
        crew: ship.crew,
        hold_kg: ship.cargo_kg,
        food_needed,
        water_needed,
        sailing_window_h: hours,
        trace,
        tracking,
    })
}

/// `_jpBestLandTransportForStage` (reference line 18053, v1.53): which land
/// mode is fastest on *this* stage's own ground, same equipment. Milestone 2
/// deferred it because it calls `jpCalcLand`; re-checked against the reference
/// rather than assumed, its `eff` parameter is only ever a plan (milestone 5's
/// `_jpEffectiveStagePlan` merges per-stage overrides into one), so
/// `jp_calc_land` landing here is all it needed.
///
/// Measures, never applies -- the reference's own contract: nothing calls it
/// outside rendering, and it never changes what a plan computes on its own.
pub fn jp_best_land_transport_for_stage(
    st: &JpStage,
    plan: &JpPlan,
) -> Option<(&'static str, f64)> {
    if st.cat != "land" {
        return None;
    }
    let mut best: Option<(&'static str, f64)> = None;
    for m in JP_LAND_TRANSPORT_KEYS {
        let mut candidate = plan.clone();
        candidate.transport = m.to_string();
        let Ok(r) = jp_calc_land(st, &candidate) else {
            continue;
        };
        #[allow(clippy::neg_cmp_op_on_partial_ord)]
        if !(r.daily_km > 0.0) {
            continue;
        }
        if best.is_none_or(|(_, km)| r.daily_km > km) {
            best = Some((m, r.daily_km));
        }
    }
    best
}

/// `_jpWaterReachCells` (reference line 18655): the watering detour a party
/// will actually make, in grid cells. Floored at 1.5 cells because the raster
/// quantises to whole cells -- a threshold below one cell width is
/// unsatisfiable rather than strict.
pub fn jp_water_reach_cells(cell_km: f64) -> f64 {
    (6.0 / cell_km.max(0.001)).max(1.5)
}

/// v1.56: `flowThresh` is `buildRiverNetwork`'s own channel-initiation
/// cutoff, and a travelling party historically needed a spring or first-order
/// stream, not a mapped river. Horton's laws put a channel two Strahler
/// orders below it at roughly 9-36x less flow; 16 (Rb~4) sits in the middle of
/// both the theoretical and the measured range.
const JP_DRINKING_FLOW_DIVISOR: f64 = 16.0;
/// v1.101 Fix B: JP's own drinking-water coarse ease is uncapped where the
/// map's `riverCoarseEase` is capped at 16 for cartographic reasons that have
/// nothing to do with whether a thirsty party can find a spring. This ceiling
/// exists purely to keep an extreme misconfiguration finite.
const JP_DRINKING_COARSE_MAX: f64 = 64.0;

/// `_jpDrinkingCoarseEase` (reference line 18689, v1.101).
pub fn jp_drinking_coarse_ease(map_width_km: f64) -> f64 {
    let mwk = if map_width_km > 0.0 {
        map_width_km
    } else {
        800.0
    };
    (mwk / 800.0).clamp(1.0, JP_DRINKING_COARSE_MAX)
}

/// `_jpStageDryKm` (reference line 18697, v1.51): the longest waterless run
/// along a stage, in km -- the measurement that replaced a hardcoded 1.5-day
/// water gap and made hydrology the binding constraint on a column's range
/// that Engels' reconstruction says it is.
///
/// Freshwater = a river cell above the *drinking* threshold (deliberately
/// looser than the mapped-river cutoff) or a lake cell (`water_bodies` class
/// 2; class 1 is ocean, and the sea is not freshwater). Returns 0 when the
/// stage is never dry.
///
/// The reference reads `GW`/`GH`/`flowField`/`state.mapWidthKm` off globals;
/// they are parameters here, same as every other ported field consumer in
/// this crate. `river_coarse_ease` is `cartalith_terrain`'s, which is the same
/// function the map's own threshold was divided by.
#[allow(clippy::too_many_arguments)]
pub fn jp_stage_dry_km(
    pts: &[(f64, f64)],
    i0: usize,
    i1: usize,
    cell_km: f64,
    water_bodies: Option<&[u8]>,
    flow_field: Option<&[f32]>,
    gw: usize,
    gh: usize,
    flow_thresh: f64,
    map_width_km: f64,
) -> f64 {
    if pts.is_empty() || i0 > i1 || i1 >= pts.len() {
        return 0.0;
    }
    let r = jp_water_reach_cells(cell_km).ceil() as i64;
    let drink_thresh = flow_thresh
        * (cartalith_terrain::river_coarse_ease(map_width_km)
            / jp_drinking_coarse_ease(map_width_km))
        / JP_DRINKING_FLOW_DIVISOR;
    let fresh = |x: i64, y: i64| -> bool {
        for dy in -r..=r {
            for dx in -r..=r {
                let (nx, ny) = (x + dx, y + dy);
                if nx < 0 || nx >= gw as i64 || ny < 0 || ny >= gh as i64 {
                    continue;
                }
                if dx * dx + dy * dy > r * r {
                    continue;
                }
                let i = ny as usize * gw + nx as usize;
                if flow_field.is_some_and(|f| f[i] as f64 > drink_thresh) {
                    return true;
                }
                if water_bodies.is_some_and(|wb| wb[i] == 2) {
                    return true;
                }
            }
        }
        false
    };
    let (mut longest, mut run) = (0.0f64, 0.0f64);
    for k in i0..=i1 {
        let x = (pts[k].0.round() as i64).clamp(0, gw as i64 - 1);
        let y = (pts[k].1.round() as i64).clamp(0, gh as i64 - 1);
        let step_km = if k > i0 {
            let adx = (pts[k].0 - pts[k - 1].0).abs();
            let dy = pts[k].1 - pts[k - 1].1;
            js_hypot(adx.min(gw as f64 - adx), dy) * cell_km
        } else {
            0.0
        };
        if fresh(x, y) {
            run = 0.0;
        } else {
            run += step_km;
            if run > longest {
                longest = run;
            }
        }
    }
    longest
}

/// One finished stage as `_jpResupplyReach` reads it.
#[derive(Debug, Clone, PartialEq)]
pub struct ResupplyReachStage {
    pub blocked: bool,
    pub cat: String,
    pub daily_km: f64,
    pub supply_days: i64,
}

/// The verdict `jp_resupply_reach` returns: the food range the party needs
/// (`required_km`), the longest gap the route really offers (`max_gap_km`) and
/// where it starts (`gap_at_km`), the route length, how many resupply points were
/// counted (`stops`), whether the requirement is `unmet` (food is carried and the
/// longest gap exceeds the range by more than 0.01%), the `carry_food` flag it
/// was judged under, and the gap as a multiple of the range (`shortfall`, so
/// above 1.0 means the route outruns the party's provisions).
#[derive(Debug, Clone, PartialEq)]
pub struct ResupplyReach {
    /// The tightest food range any land stage imposes, in km.
    pub required_km: f64,
    /// The longest gap between resupply points the route actually offers.
    pub max_gap_km: f64,
    pub gap_at_km: f64,
    pub total_km: f64,
    pub stops: usize,
    /// The route cannot in fact meet the requirement the stage calculators state.
    pub unmet: bool,
    pub carry_food: bool,
    pub shortfall: f64,
}

/// `_jpResupplyReach` (reference line 19225, v1.51 -- "THE audit's headline
/// finding"): `jpAssessResupply` states a requirement ("N stops, every ~X km")
/// computed purely from what the party can carry, and nothing ever compared it
/// with the settlements the route actually passes. This does.
///
/// The route polyline, its cell size and the stops are milestone 5's to
/// derive; supplied by the caller here. The route's own endpoints count as
/// resupply points (a party leaves provisioned and arrives at its destination).
pub fn jp_resupply_reach(
    pts: &[(f64, f64)],
    cell_km: f64,
    gw: usize,
    stages: &[ResupplyReachStage],
    stops: &[(f64, f64)],
    carry_food: bool,
) -> Option<ResupplyReach> {
    if pts.len() < 2 {
        return None;
    }
    let mut cum = vec![0.0f64; pts.len()];
    for k in 1..pts.len() {
        let adx = (pts[k].0 - pts[k - 1].0).abs();
        let dy = pts[k].1 - pts[k - 1].1;
        cum[k] = cum[k - 1] + js_hypot(adx.min(gw as f64 - adx), dy) * cell_km;
    }
    let total_km = cum[pts.len() - 1];
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    if !(total_km > 0.0) {
        return None;
    }
    let mut required_km = f64::INFINITY;
    for r in stages {
        if r.blocked || r.cat != "land" || r.daily_km == 0.0 || r.supply_days == 0 {
            continue;
        }
        let range = r.supply_days as f64 * r.daily_km;
        if range < required_km {
            required_km = range;
        }
    }
    if !required_km.is_finite() || required_km <= 0.0 {
        return None;
    }
    let mut marks = vec![0.0f64];
    for s in stops {
        let mut bi = 0usize;
        let mut bd = f64::INFINITY;
        for (k, p) in pts.iter().enumerate() {
            let (dx, dy) = (p.0 - s.0, p.1 - s.1);
            let d = dx * dx + dy * dy;
            if d < bd {
                bd = d;
                bi = k;
            }
        }
        marks.push(cum[bi]);
    }
    marks.push(total_km);
    marks.sort_by(|a, b| a.partial_cmp(b).expect("route arc positions are finite"));
    let (mut max_gap_km, mut gap_at_km) = (0.0f64, 0.0f64);
    for i in 1..marks.len() {
        let g = marks[i] - marks[i - 1];
        if g > max_gap_km {
            max_gap_km = g;
            gap_at_km = marks[i - 1];
        }
    }
    Some(ResupplyReach {
        required_km,
        max_gap_km,
        gap_at_km,
        total_km,
        stops: stops.len(),
        unmet: carry_food && max_gap_km > required_km * 1.0001,
        carry_food,
        shortfall: if required_km > 0.0 {
            max_gap_km / required_km
        } else {
            1.0
        },
    })
}

// ----------------------------------------------------------------------------
// Ruling BS (owner, 2026-09-28): suggested resupply stops.
//
// No reference ancestor -- a divergence by addition that also retires the
// reference's all-or-nothing carry block (DECISIONS §7p). `jp_calc_land_ex`
// sizes each stage's carried provisions (net of foraging and grazing, capped
// at the party's capacity); this walks the real route with those ranges and
// says where the party must restock, which the reference never located.
//
// **What restocks here, and what does not need a stop.** The ruling names
// three kinds of stop. Only a settlement is ever *suggested*, because in this
// model the other two restock continuously and a halt adds nothing:
// * water is carried only across each stage's measured dry run
//   (`jp_stage_dry_km`) and refilled at every river, lake or oasis the route
//   passes -- the stage calculator already assumes it, and already blocks a
//   dry run that cannot be carried, naming that stretch;
// * fodder is already net of grazing (`grazed_off`, biome grazing x season x
//   the party's grazing mode), and fodder and food are sized to the same
//   interval, so refilling fodder alone never lengthens how far the
//   provisions last -- the food runs out at the same point regardless.
// A settlement restocks everything, trade included (the owner's "Trade is
// possible").
// ----------------------------------------------------------------------------

/// Calendar days an accepted settlement resupply stop adds: one market day to
/// buy, pack and load. A labelled judgement, not a measurement -- the same
/// order as the reference's own `JP_TRANSSHIP_DAYS` handling allowance.
pub const JP_RESUPPLY_STOP_DAYS: f64 = 1.0;

/// How far off the route a settlement may lie and still be suggested as a
/// resupply stop, as a multiple of [`jp_stop_radius_cells`] (the radius at
/// which a settlement already counts as *on* the route). Judgement: three
/// times the pass-through radius is a short detour, not a new route.
const JP_RESUPPLY_NEAR_MULT: f64 = 3.0;

/// One stop the user accepted (Ruling BS), as it is stored with a plan and
/// saved with a journey. `key` is the suggestion's own
/// [`JpResupplySuggestion::key`]; `x`/`y` are the grid coordinates of the
/// route point the stop is taken at, projected back onto the route's nearest
/// point when the plan is walked.
#[derive(Debug, Clone, PartialEq)]
pub struct JpAcceptedStop {
    pub key: String,
    /// `"settlement"` -- the one kind [`jp_resupply_walk`] suggests. Kept as
    /// a string, not an enum, so a saved journey written by a later build
    /// with more kinds still loads; an unknown kind restocks nothing.
    pub kind: String,
    /// The settlement's name as the suggestion carried it, for display.
    pub name: String,
    pub x: f64,
    pub y: f64,
}

/// A resupply stop [`jp_resupply_walk`] proposes: the last point before the
/// party's carried provisions run out at which it can restock.
#[derive(Debug, Clone, PartialEq)]
pub struct JpResupplySuggestion {
    /// Stable across replans of the same route and party: `"resupply:"` plus
    /// the settlement's [`jp_stop_key`].
    pub key: String,
    /// `"settlement"`.
    pub kind: &'static str,
    pub name: String,
    /// Grid position of the route point the stop is taken at (`pts[point]`);
    /// the settlement itself may lie just off the route, within
    /// `JP_RESUPPLY_NEAR_MULT` pass-through radii.
    pub x: f64,
    pub y: f64,
    /// That route point's index, and its distance along the route.
    pub point: usize,
    pub at_km: f64,
    /// What the stop restocks. A settlement restocks everything, by trade.
    pub restocks: &'static [&'static str],
    /// Calendar days the stop adds ([`JP_RESUPPLY_STOP_DAYS`]).
    pub days: f64,
    /// Day-wages the stop adds: its days at the same per-day rates
    /// `jp_journey_cost` charges (wages, animal and vehicle upkeep). The
    /// provisions bought are not priced -- the cost model has no food price.
    pub cost: f64,
    pub accepted: bool,
}

/// The one reason Ruling BS still blocks a journey: a stretch between two
/// possible resupply points that the party cannot carry, even after foraging.
#[derive(Debug, Clone, PartialEq)]
pub struct JpSupplyBlock {
    /// The stretch, as distances along the route: from the last restock (the
    /// start of the route, a settlement, or a stop) to where the carried
    /// provisions run out with no restock point reachable before it.
    pub from_km: f64,
    pub to_km: f64,
    /// How far the party's provisions last on the stage where they ran out.
    pub range_km: f64,
    pub reason: String,
}

/// [`jp_resupply_walk`]'s output.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct JpResupplyWalk {
    /// Every stop the route needs, accepted or not, in route order.
    pub suggestions: Vec<JpResupplySuggestion>,
    pub block: Option<JpSupplyBlock>,
}

const JP_RESTOCKS_ALL: &[&str] = &["food", "fodder", "water"];

/// Ruling BS: walks the route with each land stage's carried range
/// (`carry_days x daily_km`) and returns the resupply stops it needs.
///
/// Restock points are the route's start, every settlement the route threads
/// ([`civ_passed_settlements_at`]) and every accepted stop. Where the
/// provisions carried since the last restock would run out, the walk looks
/// back over that stretch for the **last** route point with a settlement
/// within `JP_RESUPPLY_NEAR_MULT x jp_stop_radius_cells` and suggests it --
/// then walks on as though it were taken, so every later suggestion is the
/// one the route needs *given* the earlier ones. If no such point exists the
/// stretch is uncarriable and the walk stops with a [`JpSupplyBlock`].
///
/// Only land stages computed with carried provisions consume the range; a
/// water leg is provisioned from its own hold (`jp_calc_water`), a party that
/// carries no food has nothing to run out of, and a journey with a blocked
/// stage is already blocked -- the walk returns empty for it rather than
/// guess past the block.
pub fn jp_resupply_walk(
    world: &JpWorld,
    pts: &[(f64, f64)],
    stages: &[JpDerivedStage],
    results: &[JpLegResult],
    party: &JpParty,
    accepted: &[JpAcceptedStop],
) -> JpResupplyWalk {
    let n = pts.len();
    let mut out = JpResupplyWalk::default();
    if n < 2 || results.iter().any(|r| r.calc.is_err()) {
        return out;
    }
    let gw = world.gw;
    let cell_km = world.cell_km();
    let wrap_dx = |dx: f64| -> f64 {
        let a = dx.abs();
        if world.world { a.min(gw as f64 - a) } else { a }
    };
    // Arc length along the route -- the same wrap-aware step
    // `jp_resupply_reach` measures with.
    let mut cum = vec![0.0f64; n];
    for k in 1..n {
        let adx = (pts[k].0 - pts[k - 1].0).abs();
        let dy = pts[k].1 - pts[k - 1].1;
        cum[k] = cum[k - 1] + js_hypot(adx.min(gw as f64 - adx), dy) * cell_km;
    }
    // Each point's carried range, km: the stage covering it (the later stage
    // wins at a shared boundary point, which is the one the step INTO that
    // point is travelled on).
    let mut range_at: Vec<Option<f64>> = vec![None; n];
    for (s, r) in stages.iter().zip(results) {
        let range = r.land().and_then(|l| {
            l.carry_days
                .filter(|&c| l.daily_km > 0.0 && c.is_finite())
                .map(|c| c * l.daily_km)
        });
        for slot in range_at.iter_mut().take(s.i1.min(n - 1) + 1).skip(s.i0) {
            *slot = range;
        }
    }
    let nearest_point = |x: f64, y: f64| -> usize {
        let mut bi = 0usize;
        let mut bd = f64::INFINITY;
        for (k, p) in pts.iter().enumerate() {
            let d = wrap_dx(p.0 - x).powi(2) + (p.1 - y).powi(2);
            if d < bd {
                bd = d;
                bi = k;
            }
        }
        bi
    };
    let mut restock = vec![false; n];
    restock[0] = true;
    for (_, pi) in civ_passed_settlements_at(pts, world.places, gw, world.world) {
        restock[pi.min(n - 1)] = true;
    }
    // An accepted stop is a restock point AND stays in the output, marked
    // accepted, so a UI can list it (and offer to decline it) after the walk
    // no longer needs to suggest it.
    let mut accepted_at: Vec<Option<&JpAcceptedStop>> = vec![None; n];
    for a in accepted {
        if a.kind == "settlement" {
            let pi = nearest_point(a.x, a.y);
            restock[pi] = true;
            accepted_at[pi] = Some(a);
        }
    }
    let near_r2 = (jp_stop_radius_cells(gw) * JP_RESUPPLY_NEAR_MULT).powi(2);
    let settlement_near = |k: usize| -> Option<&JpPlace> {
        let (px, py) = pts[k];
        let mut best: Option<&JpPlace> = None;
        let mut bd = near_r2;
        for p in world.places {
            let d = wrap_dx(p.x - px).powi(2) + (p.y - py).powi(2);
            if d <= bd {
                bd = d;
                best = Some(p);
            }
        }
        best
    };
    let per_day_cost = party.group_size.max(1) as f64 * JP_COST_WAGE_DAY
        + party.pack_animals() as f64 * JP_COST_ANIMAL_DAY
        + party.vehicles() as f64 * JP_COST_VEHICLE_DAY;
    // Position = the ROUTE point the stop is taken at, not the settlement's
    // own cell: an accepted stop is projected back by nearest route point,
    // and the settlement's nearest point can lie past where the provisions
    // run out, which would place the accepted stop too late to help.
    let stop = |key: String, name: String, point: usize, accepted: bool| JpResupplySuggestion {
        key,
        kind: "settlement",
        name,
        x: pts[point].0,
        y: pts[point].1,
        point,
        at_km: cum[point],
        restocks: JP_RESTOCKS_ALL,
        days: JP_RESUPPLY_STOP_DAYS,
        cost: JP_RESUPPLY_STOP_DAYS * per_day_cost,
        accepted,
    };

    // `used[k]`: the fraction of a full carried load eaten by point k since
    // the last restock. A restock point resets it to zero.
    let mut used = vec![0.0f64; n];
    let mut last = 0usize;
    let mut k = 1usize;
    while k < n {
        let du = match range_at[k] {
            Some(r) if r > 0.0 => (cum[k] - cum[k - 1]) / r,
            _ => 0.0,
        };
        let u = used[k - 1] + du;
        // 1e-9: a stretch that exactly exhausts the load at a restock point
        // is carriable, and float accumulation must not make it otherwise.
        if u > 1.0 + 1e-9 {
            let found = (last + 1..k).rev().find_map(|j| settlement_near(j).map(|p| (j, p)));
            match found {
                Some((j, p)) => {
                    let key = format!("resupply:{}", jp_stop_key(&p.name, &p.kind, p.x, p.y));
                    let name = if p.name.is_empty() { "settlement".to_string() } else { p.name.clone() };
                    // Always `false`: an accepted stop is a restock point,
                    // so the walk never runs out before it.
                    out.suggestions.push(stop(key, name, j, false));
                    // Walk on as though the stop is taken: every later
                    // suggestion is then the one the route needs given it.
                    used[j] = 0.0;
                    last = j;
                    k = j + 1;
                    continue;
                }
                None => {
                    let range = range_at[k].unwrap_or(0.0);
                    out.block = Some(JpSupplyBlock {
                        from_km: cum[last],
                        to_km: cum[k],
                        range_km: range,
                        reason: format!(
                            "Supplies run out between km {} and km {}: the party can carry only {} km of provisions after foraging, and no settlement lies on or near that stretch to restock at. \
                             Add pack animals, reduce cargo, forage harder, or reroute through a settlement.",
                            js_fixed(cum[last], 0),
                            js_fixed(cum[k], 0),
                            js_fixed(range, 0)
                        ),
                    });
                    break;
                }
            }
        }
        if restock[k] {
            if let Some(a) = accepted_at[k] {
                out.suggestions.push(stop(a.key.clone(), a.name.clone(), k, true));
            }
            used[k] = 0.0;
            last = k;
        } else {
            used[k] = u;
        }
        k += 1;
    }
    // A block stops the walk at `k`; accepted stops beyond it are still the
    // user's choices and are listed, so declining one stays possible.
    for (kk, a) in accepted_at.iter().enumerate().skip(k) {
        if let Some(a) = a {
            out.suggestions.push(stop(a.key.clone(), a.name.clone(), kk, true));
        }
    }
    out
}

// ----------------------------------------------------------------------------
// Journey Planner milestone 5 -- route/stage derivation
// (`JOURNEY_PLANNER_SCOPE.md`). The orchestration layer: the world sampling
// that turns a drawn route polyline into stages, and the journey orchestrator
// that runs milestones 3/4's stage calculators over them.
//
// Split into three sub-milestones on reading the real code (5a world sampling,
// 5b `_jpDeriveStages`, 5c `_jpPlan`) -- see the scope doc for why, and for the
// two dependencies this milestone found on *no* list: the Cartalith paint
// layers (`buildCartBiome`/`buildCartTerrain`, ported below, which
// `_jpDeriveStages` samples and which this port had never built) and
// `_civTransshipments`/`_civTransferOverhead`, which `jp_journey_cost` wants.
//
// Not wired to any caller: no `#[func]`, no `compute_civilisation()`
// integration, per the scope doc's own "Out of scope for all milestones".
// ----------------------------------------------------------------------------

// ---- 5a: the Cartalith paint layers `_jpDeriveStages` samples --------------

/// `CART_BIOMES` (reference line 6810): the downstream editor's 15-biome paint
/// palette, 1-based (0 = unpainted). Entries 1-12 are exactly `JP_BIOMES`' own
/// keys, which is why [`jp_legacy_biome_of`] can pass them straight through.
pub const CART_BIOMES: [&str; 15] = [
    "Coastal Lowland",
    "Temperate Forest",
    "Mediterranean Scrub",
    "Wetlands / Marshes",
    "Steppe / Grassland",
    "Tropical Jungle",
    "Boreal Taiga",
    "Mountain Highland",
    "Cold Desert / Badlands",
    "Hot Desert",
    "Tundra / Polar",
    "Ruined Wastes",
    "Hills",
    "Lake",
    "Ocean / Deep Water",
];

/// `CART_TERRAINS` (reference line 6856): the parallel "surface underfoot"
/// paint palette, 1-based (0 = ocean/unpainted). The four human-made surfaces
/// (`Paved Road`/`Dirt Track`/`Forest Path`/`Ruins / Debris`) never
/// auto-generate -- [`jp_road_cells`] is what puts a party on a road.
pub const CART_TERRAINS: [&str; 13] = [
    "Paved Road",
    "Dirt Track",
    "Desert Hardpack",
    "Open Plains",
    "Forest Path",
    "Hills",
    "Rocky Terrain",
    "Mountain Pass",
    "Mountain Trails",
    "Swamp / Marsh",
    "Deep Sand",
    "Snow / Ice",
    "Ruins / Debris",
];

/// `ELEV_TO_CART` (reference line 6816): this tool's 12 climate biomes, in
/// `BIOME_KEYS` order, to a 1-based `CART_BIOMES` index. Indexed by
/// `classify_biome`'s output minus one -- confirmed by reading both orders
/// side by side, not assumed: the reference's `BIOME_INDEX` order is
/// ice/tundra/boreal/conifer/tempForest/tempRain/grass/**shrub**/desert/
/// **savanna**/tropDry/tropWet, which is exactly this port's `BIOME_*`
/// numbering (the shrub-before-savanna ordering is the one that would silently
/// break if it were assumed).
const ELEV_TO_CART: [u8; 12] = [11, 11, 7, 7, 2, 2, 5, 3, 10, 5, 6, 6];

/// `buildCartBiome` (reference line 6817): auto-fill the Cartalith biome paint
/// grid from water bodies, climate and elevation. On **no milestone list** in
/// `JOURNEY_PLANNER_SCOPE.md` -- picked up here because `_jpDeriveStages` is
/// its only Journey-Planner consumer and this port had never built it (the
/// existing `build_biome_raster` is the *climate* raster, a different
/// vocabulary; `cartalith-assets` documents that distinction already).
///
/// `field[i]-geoAt(i)` becomes plain `field[i]`, the same geoid-off
/// substitution `build_wetland_mask` and `cartalith-climate` already document.
#[allow(clippy::too_many_arguments)]
pub fn build_cart_biome(
    field: &[f32],
    water_bodies: &[u8],
    temp: &[f32],
    rain: &[f32],
    gw: usize,
    gh: usize,
    world: bool,
    sea: f64,
) -> Vec<u8> {
    let n = gw * gh;
    let mut out = vec![0u8; n];
    let denom = (1.0 - sea).max(1e-6);
    for y in 0..gh {
        for x in 0..gw {
            let i = y * gw + x;
            match water_bodies[i] {
                1 => {
                    out[i] = 15; // Ocean / Deep Water
                    continue;
                }
                2 => {
                    out[i] = 14; // Lake
                    continue;
                }
                _ => {}
            }
            let r = (field[i] as f64 - sea) / denom;
            let sn = slope_at(field, gw, gh, world, x, y) * gw as f64;
            let (t, m) = (temp[i] as f64, rain[i] as f64);
            if r > 0.62 {
                out[i] = 8; // Mountain Highland (elevation override)
            } else if r > 0.40 {
                out[i] = 13; // Hills
            } else if m > 0.62 && r < 0.18 && sn < 1.0 {
                out[i] = 4; // Wetlands / Marshes
            } else if r < 0.05 {
                out[i] = 1; // Coastal Lowland
            } else {
                let key = classify_biome(t, m);
                out[i] = if key == BIOME_DESERT {
                    if t < 10.0 { 9 } else { 10 }
                } else {
                    ELEV_TO_CART[(key as usize).saturating_sub(1).min(11)]
                };
            }
        }
    }
    out
}

/// `buildCartTerrain` (reference line 6862): the terrain paint grid, from
/// slope + elevation + climate. Same "on no milestone list, needed by
/// `_jpDeriveStages`" note as [`build_cart_biome`]. Lakes *and* sea are
/// unpainted (0) here, which is why `_jpDeriveStages` never consults it for a
/// water stage.
#[allow(clippy::too_many_arguments)]
pub fn build_cart_terrain(
    field: &[f32],
    water_bodies: &[u8],
    temp: &[f32],
    rain: &[f32],
    gw: usize,
    gh: usize,
    world: bool,
    sea: f64,
) -> Vec<u8> {
    let n = gw * gh;
    let mut out = vec![0u8; n];
    let denom = (1.0 - sea).max(1e-6);
    for y in 0..gh {
        for x in 0..gw {
            let i = y * gw + x;
            if water_bodies[i] != 0 {
                continue; // 0 = unpainted, already the fill value
            }
            let r = (field[i] as f64 - sea) / denom;
            let sn = slope_at(field, gw, gh, world, x, y) * gw as f64;
            let (t, m) = (temp[i] as f64, rain[i] as f64);
            out[i] = if t < -2.0 {
                12 // Snow / Ice
            } else if r > 0.68 {
                if sn > 2.5 {
                    9 // Mountain Trails
                } else {
                    8 // Mountain Pass
                }
            } else if sn > 2.5 {
                7 // Rocky Terrain
            } else if r > 0.42 || sn > 1.0 {
                6 // Hills
            } else if m > 0.62 && r < 0.18 {
                10 // Swamp / Marsh
            } else if t > 20.0 && m < 0.18 {
                if m < 0.08 {
                    11 // Deep Sand
                } else {
                    3 // Desert Hardpack
                }
            } else if r < 0.04 && t > 8.0 && sn < 0.8 {
                11 // Deep Sand
            } else {
                4 // Open Plains
            };
        }
    }
    out
}

/// `jpLegacyBiomeOf` (reference line 18310): a `CART_BIOMES` index to a
/// `JP_BIOMES` key. Indices 1-12 match `JP_BIOMES` by name; `Hills` (13) has
/// no JP entry and is classified from the climate under the cell, which is
/// [`jp_biome_key`]'s job (ported with milestone 2). Everything else --
/// unpainted, `Lake`, `Ocean / Deep Water` -- falls through to the reference's
/// own `"Coastal Lowland"` default, though `_jpDeriveStages` handles the two
/// water indices before ever reaching here.
pub fn jp_legacy_biome_of(cart_biome_id: u8, temp_c: f64, moisture: f64) -> &'static str {
    match cart_biome_id {
        1..=12 => CART_BIOMES[cart_biome_id as usize - 1],
        13 => jp_biome_key(classify_biome(temp_c, moisture), temp_c),
        _ => "Coastal Lowland",
    }
}

// ---- 5a: road cells, settlements, territory, infrastructure ----------------

/// `_civWalkWayCells` (reference line 21766): every full-res cell along a
/// way's polyline, rasterising the segments *between* the smoothed sample
/// points. Seam breaks and X-seam jumps emit the endpoint alone rather than a
/// rasterised line across the map.
///
/// The callback receives the reference's own unrounded first/break points and
/// rounded interpolated points -- that difference is load-bearing for
/// [`jp_road_cells`], see its own note.
pub fn civ_walk_way_cells(
    pts: &[(f64, f64)],
    brks: &[usize],
    gw: usize,
    cb: &mut impl FnMut(f64, f64),
) {
    if pts.is_empty() {
        return;
    }
    cb(pts[0].0, pts[0].1);
    for k in 1..pts.len() {
        let (x0, y0) = pts[k - 1];
        let (x1, y1) = pts[k];
        if brks.contains(&k) || (x1 - x0).abs() > gw as f64 / 2.0 {
            cb(x1, y1);
            continue;
        }
        let n = (x1 - x0).abs().max((y1 - y0).abs()).ceil().max(1.0) as usize;
        for s in 1..=n {
            let f = s as f64 / n as f64;
            cb(js_round(x0 + (x1 - x0) * f), js_round(y0 + (y1 - y0) * f));
        }
    }
}

/// One road cell as [`jp_road_cells`] records it: the terrain and route
/// condition riding this road upgrades the sampled cell to, plus the priority
/// that lets a highway win over a track where the two overlap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JpRoadCell {
    pub terrain: &'static str,
    pub cond: &'static str,
    pub pri: u8,
}

/// `_jpRoadCells` (reference line 18325): road cells from the civ way network
/// plus the terrain reference roads, dilated by one cell. Riding an existing
/// road upgrades the sampled terrain and route condition.
///
/// **Now takes `manual_ways` too.** The reference keeps one flat `civWays`
/// array holding both the generated network and every hand-drawn way, and
/// `_jpRoadCells` walks it without caring which is which; this port splits
/// them into [`Way`] (generated) and `tools::ManualWay` (hand-drawn,
/// `journey_bridge.rs`'s own former module-doc gap), so this function now
/// walks both slices with each type's own way-type vocabulary. `ancient`
/// (`ManualWayType::Ancient`, no [`WayType`] equivalent -- a generated way
/// is never classified `ancient`) gets the reference's own
/// `'ancient' -> ["Dirt Track","Deteriorated"]` mapping; a manual `Road` or
/// `Track` reads the same row as a generated way of that type (a track's own
/// slower row since Ruling CD addendum item 5, see [`way_class::planner_row`]);
/// `SeaLane` is skipped, matching the reference's own `w.sea||w.type===
/// 'sea-lane'` guard -- real here, unlike the generated loop below, because
/// a hand-drawn way (unlike a generated one) really can be a sea lane.
///
/// One real difference from the reference remains, from what this port
/// actually produces rather than from a redesign: `w.condition` (a
/// user-edited override from the reference's way-properties editor) has no
/// equivalent in this port, which has no such editor on either way type;
/// the way-type default stands, exactly as it does for every unedited way
/// in the reference.
///
/// The reference keys its map with JS string concatenation (`x+','+y`), so a
/// way's *unrounded* first or seam-break point writes a key like `"12.5,3"`
/// that no integer lookup can ever hit. That is reproduced here by simply not
/// recording a non-integral emission -- same observable behaviour, without
/// carrying float keys around.
///
/// **Rows come from [`way_class::planner_row`]** (Ruling CD item 3), the one
/// table the Route tool's router also reads its per-type discount from; this
/// function no longer keeps its own `match` on way type. The values are the
/// reference's `_jpRoadCells` tuples, except Track's own `Dirt Track / None /
/// Wild` (Ruling CD addendum item 5, DECISIONS.md 7p).
///
/// **`road_edges` is filtered through [`tools::civ_credited_road_edges`]**
/// (Ruling CD item 4, `PLANNER_AUDIT_2026-10-11.md` Q1 finding 3): an edge
/// whose generated [`Way`] is hidden is no longer credited. Before, a hidden
/// way was skipped here but the raw edge it was built from was not, so the
/// planner kept crediting a road the user hid (the audit's
/// `hidden_generated_way_is_still_credited_through_its_edge`: 90 cells, now
/// 0). The router reads the same filtered edge set, so a journey follows the
/// network the planner credits. Each edge is credited as the plain-road row,
/// the reference's own `state.roads.edges` tuple (`["Dirt Track","Standard"]`,
/// pri 1).
///
/// An edge's `path` holds **routing-grid** cell indices
/// (`civ_hierarchical_network_topology`). They are converted to full-resolution
/// points by [`road_edge_map_path`] and walked with [`civ_walk_way_cells`], as a
/// way is, so a downsampled edge (a map wider than `RW_CAP` = 1024 cells) stays
/// continuous on the map. Until the found-bug sweep of 2026-10-11 (R2) this read
/// the index as `(i % gw, i / gw)`, correct only while the routing grid is 1:1;
/// for those maps the new reading emits exactly the same cells in the same order
/// (see `road_edge_map_path`'s identity note), so no golden moved. The router
/// reads the edges through the same conversion (`tools::civ_road_edge_polylines`).
pub fn jp_road_cells(
    ways: &[Way],
    manual_ways: &[tools::ManualWay],
    road_edges: &[RoadEdge],
    gw: usize,
) -> std::collections::HashMap<(i64, i64), JpRoadCell> {
    let mut map: std::collections::HashMap<(i64, i64), JpRoadCell> =
        std::collections::HashMap::new();
    let put = |map: &mut std::collections::HashMap<(i64, i64), JpRoadCell>,
               x: f64,
               y: f64,
               terrain: &'static str,
               cond: &'static str,
               pri: u8| {
        if x.fract() != 0.0 || y.fract() != 0.0 {
            return; // an unreachable JS string key -- see the doc comment
        }
        let (xi, yi) = (x as i64, y as i64);
        for dy in -1..=1 {
            for dx in -1..=1 {
                let k = (xi + dx, yi + dy);
                let beat = map.get(&k).is_none_or(|old| old.pri < pri);
                if beat {
                    map.insert(k, JpRoadCell { terrain, cond, pri });
                }
            }
        }
    };
    for w in ways {
        if w.hidden {
            continue;
        }
        // A generated way is never a sea lane, so every class here has a row.
        let Some(r) = way_class::planner_row(way_class::WayClass::from(w.way_type)) else { continue };
        let mut emit = |x: f64, y: f64| put(&mut map, x, y, r.terrain, r.cond, r.pri);
        civ_walk_way_cells(&w.pts, &w.brks, gw, &mut emit);
    }
    for w in manual_ways {
        // `w.sea` is tested as well as the class: the reference's own
        // `w.sea||w.type==='sea-lane'` guard reads both flags.
        if w.hidden || w.sea {
            continue;
        }
        // `None` is a sea lane: the planner credits no row for it.
        let Some(r) = way_class::planner_row(way_class::WayClass::from(w.way_type)) else { continue };
        let mut emit = |x: f64, y: f64| put(&mut map, x, y, r.terrain, r.cond, r.pri);
        civ_walk_way_cells(&w.pts, &w.brks, gw, &mut emit);
    }
    let edge_row = way_class::planner_row(way_class::WayClass::Road).expect("the plain road has a planner row");
    for e in tools::civ_credited_road_edges(ways, road_edges) {
        let (pts, brks) = road_edge_map_path(&e.path, gw);
        let mut emit = |x: f64, y: f64| put(&mut map, x, y, edge_row.terrain, edge_row.cond, edge_row.pri);
        civ_walk_way_cells(&pts, &brks, gw, &mut emit);
    }
    map
}


/// Which drawn source a road cell's planner row came from (Ruling EU item 2): a
/// generated [`Way`], a hand-drawn `tools::ManualWay`, or a credited raw edge,
/// each by its index in the slice [`jp_road_cells`] reads. An edge has no name
/// and no drawn line of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum JpWaySrc {
    Generated(usize),
    Manual(usize),
    Edge(usize),
}

/// One road cell's owner as [`jp_road_sources`] records it: the class of the way
/// whose planner row [`jp_road_cells`] credits there, and which way it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JpRoadSource {
    pub class: way_class::WayClass,
    pub src: JpWaySrc,
    pri: u8,
}

/// [`jp_road_cells`]' cell map with each cell's **source** instead of its row
/// (Ruling EU item 2, 2026-11-13): the same three loops in the same order, the
/// same 3x3 dilation, the same "a higher planner priority takes a cell, an equal
/// one keeps the first writer" rule and the same skip of non-integral emissions.
/// Kept beside it rather than widening [`JpRoadCell`] so the golden-tested row
/// map is untouched; `road_sources_cover_exactly_the_road_cells` checks that the
/// two name the same cells and that each source's class has the row the cell
/// carries. Must never credit a cell `jp_road_cells` does not.
pub fn jp_road_sources(
    ways: &[Way],
    manual_ways: &[tools::ManualWay],
    road_edges: &[RoadEdge],
    gw: usize,
) -> std::collections::HashMap<(i64, i64), JpRoadSource> {
    let mut map: std::collections::HashMap<(i64, i64), JpRoadSource> = std::collections::HashMap::new();
    let put = |map: &mut std::collections::HashMap<(i64, i64), JpRoadSource>, x: f64, y: f64, rs: JpRoadSource| {
        if x.fract() != 0.0 || y.fract() != 0.0 {
            return; // `jp_road_cells`' unreachable JS string key
        }
        let (xi, yi) = (x as i64, y as i64);
        for dy in -1..=1 {
            for dx in -1..=1 {
                let k = (xi + dx, yi + dy);
                if map.get(&k).is_none_or(|old| old.pri < rs.pri) {
                    map.insert(k, rs);
                }
            }
        }
    };
    for (i, w) in ways.iter().enumerate() {
        if w.hidden {
            continue;
        }
        let class = way_class::WayClass::from(w.way_type);
        let Some(r) = way_class::planner_row(class) else { continue };
        let rs = JpRoadSource { class, src: JpWaySrc::Generated(i), pri: r.pri };
        civ_walk_way_cells(&w.pts, &w.brks, gw, &mut |x, y| put(&mut map, x, y, rs));
    }
    for (i, w) in manual_ways.iter().enumerate() {
        if w.hidden || w.sea {
            continue;
        }
        let class = way_class::WayClass::from(w.way_type);
        let Some(r) = way_class::planner_row(class) else { continue };
        let rs = JpRoadSource { class, src: JpWaySrc::Manual(i), pri: r.pri };
        civ_walk_way_cells(&w.pts, &w.brks, gw, &mut |x, y| put(&mut map, x, y, rs));
    }
    let edge_pri = way_class::planner_row(way_class::WayClass::Road).expect("the plain road has a planner row").pri;
    let credited = tools::civ_credited_road_edges(ways, road_edges);
    for e in credited {
        // The edge's index in `road_edges`, not in the credited subset, so a
        // caller can find it again.
        let idx = road_edges.iter().position(|r| std::ptr::eq(r, e)).unwrap_or(0);
        let rs = JpRoadSource { class: way_class::WayClass::Road, src: JpWaySrc::Edge(idx), pri: edge_pri };
        let (pts, brks) = road_edge_map_path(&e.path, gw);
        civ_walk_way_cells(&pts, &brks, gw, &mut |x, y| put(&mut map, x, y, rs));
    }
    map
}

/// One stretch of a planned route on one way (Ruling EU item 2): route points
/// `i0..=i1` (indices into the on-map points the planner plans), its km measured
/// as [`jp_derive_stages`] measures stage km, and the way's class and source.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JpWaySpan {
    pub i0: usize,
    pub i1: usize,
    pub km: f64,
    pub class: way_class::WayClass,
    pub src: JpWaySrc,
}

/// The stretches of route `pts` that ride a way, by the planner's own credit:
/// each point reads its cell's source ([`jp_road_sources`]); consecutive points
/// on one source merge; one point off it (or on another way) between two points
/// of the same source is bridged, because the planner samples smoothed points
/// that sit up to a cell off the line they were smoothed from
/// (`PLANNER_AUDIT_2026-10-11.md` Q1: 7 of 55 points read off-road on a route
/// that followed the way); a stretch of one point (no length) is dropped.
///
/// A report only: it changes no stage, no chunk key and no planned time (on-way
/// points already read their road row through `jp_road_cells`), so stage indices
/// and the overrides keyed by them do not move. `afloat[k]` (when `afloat` is not
/// empty) marks a point sailed on an accepted river leg (Ruling EU item 3): it
/// rides no way, whatever road its cell carries.
pub fn jp_way_spans(
    world: &JpWorld,
    sources: &std::collections::HashMap<(i64, i64), JpRoadSource>,
    pts: &[(f64, f64)],
    afloat: &[bool],
) -> Vec<JpWaySpan> {
    let pts = world.on_map_points(pts);
    let n = pts.len();
    let src_at: Vec<Option<JpRoadSource>> = pts
        .iter()
        .enumerate()
        .map(|(k, &(x, y))| {
            if afloat.get(k).copied().unwrap_or(false) {
                return None;
            }
            let (xi, yi) = world.clamp_cell(x, y);
            sources.get(&(xi as i64, yi as i64)).copied()
        })
        .collect();
    let step_km = |k: usize| {
        let adx = (pts[k].0 - pts[k - 1].0).abs();
        js_hypot(adx.min(world.gw as f64 - adx), pts[k].1 - pts[k - 1].1) * world.cell_km()
    };
    let mut out = Vec::new();
    let mut k = 0usize;
    while k < n {
        let Some(s) = src_at[k] else {
            k += 1;
            continue;
        };
        let mut end = k;
        let mut j = k + 1;
        while j < n {
            if src_at[j].is_some_and(|t| t.src == s.src) {
                end = j;
                j += 1;
            } else if j + 1 < n && src_at[j + 1].is_some_and(|t| t.src == s.src) {
                end = j + 1;
                j += 2;
            } else {
                break;
            }
        }
        if end > k {
            let km = (k + 1..=end).map(step_km).sum();
            out.push(JpWaySpan { i0: k, i1: end, km, class: s.class, src: s.src });
        }
        k = end + 1;
    }
    out
}
/// A settlement as the Journey Planner's world sampling reads it: name, kind
/// and grid position.
///
/// `_jpSettlements` (reference line 18343) is `state.places.filter(p =>
/// CIV_SETTLE_KEYS.has(p.kind))` -- a *runtime* type test the reference needs
/// because `state.places` is one untyped array of everything on the map. This
/// port has no such array: settlements come out of `place_settlements` /
/// `name_and_populate_settlements` / `civ_seed_villages` already typed as
/// settlements, so the filter has no work left to do and is not ported as a
/// function. Building this list *is* the filter.
#[derive(Debug, Clone, PartialEq)]
pub struct JpPlace {
    pub name: String,
    pub kind: String,
    pub x: f64,
    pub y: f64,
}

/// `_jpInfraContext`'s return (reference line 18350).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JpInfraContext {
    /// Settlements per 100 km this *world* puts in a corridor of the given
    /// half-width, at its own areal land density.
    pub expected_per_100: f64,
    pub land_km2: f64,
    pub count: usize,
}

/// `_jpInfraContext` (reference line 18350, v1.43): the world's own mean route
/// settlement density, so `JP_INFRA_TIERS` can be multiples of it rather than
/// absolute counts the generator never reaches. Land area only -- a corridor
/// over open ocean contains no farmland to settle.
///
/// Note the reference's own `state.mapWidthKm||800` fallback here, against the
/// `||12000` [`jp_derive_stages`] uses two functions away. Both are reproduced
/// as written rather than unified: they are the reference's, and unifying them
/// would change a real (if odd) number on a world with no map width set.
pub fn jp_infra_context(
    settlement_count: usize,
    corridor_km: f64,
    field: &[f32],
    gw: usize,
    gh: usize,
    sea: f64,
    map_width_km: f64,
) -> JpInfraContext {
    let cell_km = (if map_width_km != 0.0 {
        map_width_km
    } else {
        800.0
    }) / gw as f64;
    let cell_km2 = cell_km * cell_km;
    let land_cells = field
        .iter()
        .take(gw * gh)
        .filter(|&&h| h as f64 >= sea)
        .count();
    let land_km2 = (land_cells as f64 * cell_km2).max(1.0);
    let expected = (settlement_count as f64 / land_km2) * 2.0 * corridor_km.max(1e-6) * 100.0;
    JpInfraContext {
        expected_per_100: expected,
        land_km2,
        count: settlement_count,
    }
}

/// `_jpClaimedAt` (reference line 18360): is this grid point inside some
/// faction's claimed territory? Claimed land carries the villages, fields and
/// local tracks the generator never places as settlements, so it is the one
/// real signal that a stage with no town near it is nonetheless inhabited.
///
/// `territory` is the live claim grid (`assign_territory`'s output, then
/// paint): a faction id per cell, **`0` = unclaimed** -- the reference's own
/// convention too (`civTerritory` is a `Uint8Array`, and `_civAutoPolity`
/// writes `terr[i]=fac[i]` only where a faction reaches). `None` is the reference's
/// "no territory solution yet" branch. A slice that is not a whole `gw x gh`
/// grid takes that branch too: a reopened project whose archive carried no
/// claim grid has an empty one, and indexing it panicked.
///
/// **`> 0`, not the reference's `>= 0`** (2026-09-26). The reference tests
/// `civTerritory[i]>=0` on a `Uint8Array`, which is true for every cell, so
/// its `claimedFrac` is `1` on every stage of every route once territory
/// exists -- including open sea -- and the two things built on it never
/// fire: the toll count (`_jpJourneyCost`, "one levy per political
/// frontier") is always 0 and the claimed-land infrastructure floor
/// (`_jpStageInfra` rule (a)) applies everywhere. Its own comment says what
/// it meant: "inside some faction's claimed territory". This port's
/// milestone-5 golden was captured with a fixture whose unclaimed cells were
/// `-1`, so the golden verified the discriminating behaviour while the live
/// grid (`0` = unclaimed) never exhibited it. `> 0` answers the golden's
/// question on the live convention; the golden's values do not move.
pub fn jp_claimed_at(territory: Option<&[i32]>, gw: usize, gh: usize, gx: f64, gy: f64) -> bool {
    let Some(t) = territory.filter(|t| t.len() == gw * gh) else { return false };
    let xi = (js_round(gx) as i64).clamp(0, gw as i64 - 1) as usize;
    let yi = (js_round(gy) as i64).clamp(0, gh as i64 - 1) as usize;
    t[yi * gw + xi] > 0
}

/// `JP_INFRA_TIERS` (reference line 17593): density ratio to infrastructure
/// tier, walked in order and taking the first `ratio >= t[0]`.
pub const JP_INFRA_TIERS: [(f64, &str); 5] = [
    (2.5, "Operational Waystations"),
    (1.2, "Stable Settlements"),
    (0.40, "Sparse Settlements"),
    (0.12, "Ruined Region"),
    (-1.0, "Hostile / Dead Zone"),
];

/// The denominator floor in `_jpStageInfra`: you cannot measure a rate finer
/// than the sample you have, so a short stage is scored on "one settlement per
/// 150 km" rather than letting one town beside a 40 km stage read as 2.5 per
/// 100 km and jump the whole route to the top tier.
pub const JP_INFRA_MIN_SAMPLE_KM: f64 = 150.0;

/// `_jpStageInfra` (reference line 18373): a derived stage to its
/// infrastructure tier, on the density ratio plus the reference's own three
/// corrections -- claimed territory floors the tier at Sparse Settlements,
/// "Hostile / Dead Zone" needs a real hostile signal, and open sea is not
/// tiered by *land* settlement density at all.
pub fn jp_stage_infra(st: &JpDerivedStage, ctx: &JpInfraContext) -> &'static str {
    if st.cat == "sea" && (st.terrain == "Open Sea" || st.terrain == "Rough Open Sea") {
        return "Stable Settlements";
    }
    let per100 = st.settlements as f64 / (st.km.max(JP_INFRA_MIN_SAMPLE_KM) / 100.0);
    let ratio = if ctx.expected_per_100 > 0.0 {
        per100 / ctx.expected_per_100
    } else if per100 > 0.0 {
        99.0
    } else {
        0.0
    };
    let mut tier = JP_INFRA_TIERS
        .iter()
        .find(|t| ratio >= t.0)
        .unwrap_or(&JP_INFRA_TIERS[JP_INFRA_TIERS.len() - 1])
        .1;
    let at = |n: &str| JP_INFRA_TIERS.iter().position(|t| t.1 == n).unwrap_or(0);
    if st.claimed_frac >= 0.5 && at(tier) > at("Sparse Settlements") {
        tier = "Sparse Settlements";
    }
    let truly_hostile = st.terrain == "Ruins / Debris" || st.biome == "Ruined Wastes";
    if tier == "Hostile / Dead Zone" && !truly_hostile {
        tier = "Ruined Region";
    }
    tier
}

// ---- 5a: route conditions derived from the real fields (v1.97 U1/U2) -------

/// m/km -- above this a river reach reads as a real, felt current.
pub const JP_RIVER_GRAD_MILD: f64 = 8.0;
/// m/km -- a genuinely fast reach.
pub const JP_RIVER_GRAD_STRONG: f64 = 35.0;

/// `_jpRiverCondition` (reference line 18421, v1.97 U1): river direction from
/// the stage's own signed elevation change, normalised to a gradient in m/km
/// so a short steep reach and a long gentle one are comparable. `gain`/`loss`
/// are the metres already accumulated by the chunker.
///
/// The thresholds are deliberately absolute rather than world-relative: the
/// question is "does this current help or hinder", a property of the reach,
/// and normalising per world would make the same river read differently
/// depending on its neighbours.
pub fn jp_river_condition(km: f64, gain: f64, loss: f64) -> &'static str {
    let grad = (loss - gain) / km.max(1e-6);
    if grad >= JP_RIVER_GRAD_STRONG {
        "Strong Downstream"
    } else if grad >= JP_RIVER_GRAD_MILD {
        "Mild Downstream"
    } else if grad <= -JP_RIVER_GRAD_STRONG {
        "Strong Upstream"
    } else if grad <= -JP_RIVER_GRAD_MILD {
        "Mild Upstream"
    } else {
        "Neutral"
    }
}

/// A coarse (`ww` x `wh`) vector field in the same grid frame as the route
/// polyline -- the reference's `currentOceanField()`/`currentWindField()`
/// return shape. Both emit *flow* vectors (the direction the water/air is
/// travelling), which is what makes [`jp_sea_condition`]'s dot products
/// frame-consistent without conversion.
#[derive(Debug, Clone, PartialEq)]
pub struct JpCoarseField {
    pub ww: usize,
    pub wh: usize,
    pub u: Vec<f32>,
    pub v: Vec<f32>,
    /// Only the ocean field's is read (currents are normalised by it).
    pub max_speed: f64,
}

/// `_jpCoarseIdx` (reference line 18484): full-grid `(px, py)` to a coarse
/// `ww` x `wh` index, inverting `fx = x/(WW-1)*(GW-1)`. `None` where the
/// reference returns `-1`.
pub fn jp_coarse_idx(
    px: f64,
    py: f64,
    ww: usize,
    wh: usize,
    gw: usize,
    gh: usize,
) -> Option<usize> {
    if ww <= 1 || wh <= 1 {
        return None;
    }
    let cx = js_round(px / (gw as f64 - 1.0).max(1.0) * (ww as f64 - 1.0));
    let cy = js_round(py / (gh as f64 - 1.0).max(1.0) * (wh as f64 - 1.0));
    if cx < 0.0 || cx >= ww as f64 || cy < 0.0 || cy >= wh as f64 {
        return None;
    }
    Some(cy as usize * ww + cx as usize)
}

/// Sea-condition band edges (reference line 18482), calibrated by measurement
/// over 4 seeds x ~400 sampled passages in both directions. The score
/// distribution is genuinely bimodal and that is physically correct: a
/// square-rigged hull either has the wind or it does not.
pub const JP_SEA_BAND_MILD: f64 = 0.25;
/// Upper band edge for a sea score: at or above 0.60 (with a real current) it is
/// "Favorable Wind & Current", below -0.60 it is "Strong Headwind" (reference line
/// 18481, `JP_SEA_BAND_STRONG`). Calibrated by measurement, per the doc above.
pub const JP_SEA_BAND_STRONG: f64 = 0.60;

/// The reference's rig key, needed separately from the polar because
/// `_jpSeaCondition` gates the whole wind term on `rig !== 'oared'`.
fn jp_ship_rig_key(vessel_name: &str) -> &'static str {
    match vessel_name {
        "Longship" | "Cog" | "Carrack" | "Galleon" | "Fluyt" => "square",
        "Fishing Vessel" | "Dhow" | "Caravel" => "foreaft",
        _ => "oared",
    }
}

/// `JP_RIG[k].neutral`/`.span` (reference line 17364, v1.97): each rig's own
/// angle-averaged performance and its headroom above it, *derived from the
/// polar* rather than written down so the two can never drift. `neutral` is
/// the mean of the four segment midpoints of the piecewise-linear curve;
/// `span` is the distance from that mean to the rig's best point.
///
/// Normalising per rig is not cosmetic: a first cut used one flat 0.80
/// neutral, which sits near a square rig's *best* value, and "Strong Headwind"
/// then came out at ~50% of all sampled passages.
fn jp_rig_neutral_span(pts: &[f64; 5]) -> (f64, f64) {
    let mut s = 0.0;
    for i in 0..4 {
        s += (pts[i] + pts[i + 1]) / 2.0;
    }
    let neutral = s / 4.0;
    let best = pts.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    (neutral, (best - neutral).max(1e-6))
}

/// `_jpSeaCondition` (reference line 18447, v1.97 U2): a sea stage's route
/// condition from the real current and wind vector fields, replacing the flat
/// `"Neutral"` every water stage used to get.
///
/// Wind is weighted above current (0.65/0.35) because for a sailing hull it
/// simply dominates -- a surface current runs well under a knot in this
/// model's own field while sailing speeds are several knots. An **oared** hull
/// scores 0 on wind: a river galley's crew does not care which way the wind
/// blows, and letting the flat oared polar read as "permanently favourable
/// wind" would be a fabricated bonus.
///
/// True wind angle is `acos(-(W_hat . t_hat))`, so wind blowing *with* the
/// heading gives 180 (dead downwind) -- what [`jp_sail_factor`]'s polar
/// expects.
#[allow(clippy::too_many_arguments)]
pub fn jp_sea_condition(
    pts: &[(f64, f64)],
    i0: usize,
    i1: usize,
    ocean_f: Option<&JpCoarseField>,
    wind_f: Option<&JpCoarseField>,
    vessel_name: &str,
    gw: usize,
    gh: usize,
    world: bool,
) -> &'static str {
    if ocean_f.is_none() && wind_f.is_none() {
        return "Neutral";
    }
    let rig = jp_ship_rig_key(vessel_name);
    let (mut cur_sum, mut sail_sum, mut n) = (0.0f64, 0.0f64, 0usize);
    for k in i0..i1.min(pts.len().saturating_sub(1)) {
        let mut dx = pts[k + 1].0 - pts[k].0;
        let dy = pts[k + 1].1 - pts[k].1;
        if world {
            if dx > gw as f64 / 2.0 {
                dx -= gw as f64;
            } else if dx < -(gw as f64) / 2.0 {
                dx += gw as f64;
            }
        }
        let l = js_hypot(dx, dy);
        if l < 1e-9 {
            continue;
        }
        let (tx, ty) = (dx / l, dy / l);
        if let Some(of) = ocean_f
            && let Some(i) = jp_coarse_idx(pts[k].0, pts[k].1, of.ww, of.wh, gw, gh)
        {
            cur_sum += (of.u[i] as f64 * tx + of.v[i] as f64 * ty) / of.max_speed.max(1e-6);
        }
        if let Some(wf) = wind_f
            && rig != "oared"
            && let Some(i) = jp_coarse_idx(pts[k].0, pts[k].1, wf.ww, wf.wh, gw, gh)
        {
            let (wx, wy) = (wf.u[i] as f64, wf.v[i] as f64);
            let wl = js_hypot(wx, wy);
            if wl > 1e-9 {
                let d = (-((wx / wl) * tx + (wy / wl) * ty)).clamp(-1.0, 1.0);
                sail_sum += jp_sail_factor(vessel_name, js_acos(d) * 180.0 / std::f64::consts::PI);
            }
        }
        n += 1;
    }
    if n == 0 {
        return "Neutral";
    }
    let (neutral, span) = jp_rig_neutral_span(&jp_ship_rig(vessel_name));
    let cur_score = (cur_sum / n as f64).clamp(-1.0, 1.0);
    let wind_score = if rig == "oared" || wind_f.is_none() {
        0.0
    } else {
        ((sail_sum / n as f64 - neutral) / span).clamp(-1.0, 1.0)
    };
    let score = 0.65 * wind_score + 0.35 * cur_score;
    if score >= JP_SEA_BAND_STRONG && cur_score > 0.05 {
        "Favorable Wind & Current"
    } else if score >= JP_SEA_BAND_MILD {
        "Favorable Wind"
    } else if score > -JP_SEA_BAND_MILD {
        "Neutral"
    } else if score > -JP_SEA_BAND_STRONG {
        "Headwind"
    } else {
        "Strong Headwind"
    }
}

// ---- 5a: stops, transshipments, route mode --------------------------------

/// `_jpStopKey` (reference line 18303): a stable key for a passed-settlement
/// stop. The stop objects are recomputed fresh every render and carry no id,
/// so identity must come from content; the rounded coordinates absorb the
/// sub-cell jitter a route redraw could introduce while still separating two
/// same-named settlements.
pub fn jp_stop_key(name: &str, kind: &str, x: f64, y: f64) -> String {
    format!("{name}|{kind}|{},{}", js_fixed(x, 1), js_fixed(y, 1))
}

/// `_jpLayovers` (reference line 18299) is a JS lazy-init idiom -- "give me
/// `jn.layovers`, creating the object if this journey predates the field". A
/// `HashMap<String, i64>` keyed by [`jp_stop_key`] needs no such function, so
/// it is not ported; this alias names the shape instead.
pub type JpLayovers = std::collections::HashMap<String, i64>;

/// `CIV_TRANSSHIP_COST` (reference line 19196): per-transshipment cost
/// fraction (Wiseman 2024) -- ~5% each, **compounding**, independent of
/// distance.
pub const CIV_TRANSSHIP_COST: f64 = 0.05;
/// `JP_TRANSSHIP_DAYS` (reference line 19197): loading/unloading handling time
/// per mode-change.
pub const JP_TRANSSHIP_DAYS: f64 = 0.5;

/// `_civTransshipments` (reference line 19198): land<->water mode-changes
/// along the ordered stages. On **no milestone list** in
/// `JOURNEY_PLANNER_SCOPE.md`, but the already-ported [`jp_journey_cost`]
/// takes its count as an argument, so it is picked up here.
pub fn civ_transshipments(stages: &[JpDerivedStage]) -> i64 {
    if stages.len() < 2 {
        return 0;
    }
    let mut n = 0i64;
    let mut prev_water: Option<bool> = None;
    for s in stages {
        let water = s.cat != "land";
        if prev_water.is_some_and(|p| p != water) {
            n += 1;
        }
        prev_water = Some(water);
    }
    n
}

/// `_civTransferOverhead` (reference line 19205): the compounding fractional
/// cost overhead `(1+per)^n - 1`. `per` defaults to [`CIV_TRANSSHIP_COST`].
pub fn civ_transfer_overhead(n_transshipments: i64, per: Option<f64>) -> f64 {
    (1.0 + per.unwrap_or(CIV_TRANSSHIP_COST))
        .powi(n_transshipments.max(0).min(i32::MAX as i64) as i32)
        - 1.0
}

/// `_jpModeForRoute` (reference line 20368, v1.47): the `_civDijkstraPath`
/// cost domain a transport mode should re-path in. `None` is the reference's
/// own `undefined` -- the land-only default branch.
///
/// `"mixed"` for River Transport is the reference's own disclosed scope cut:
/// there is no river-only domain, and the mixed grid discounts a genuinely
/// navigable river below plain land, so a Dijkstra path follows a river where
/// one is actually cheaper while still allowing the short land portages a
/// barge journey realistically needs. "Prefers rivers", not "requires them".
pub fn jp_mode_for_route(transport: &str) -> Option<&'static str> {
    match transport {
        "Sea Faring" => Some("water"),
        "River Transport" => Some("mixed"),
        _ => None,
    }
}

/// Which cost domain [`jp_reroute_for_mode`] will actually solve under, given
/// the journey's transport and an optional `force_mode` override -- exposed
/// separately because a caller has to *build* that domain's inputs (a `mixed`
/// grid needs the biome raster and river orders; the other two do not) before
/// it can hand over a [`tools::RouteContext`], and sizing them from the
/// route's own committed mode instead would silently drop the navigable-river
/// discount on any river re-route of a route that was not itself committed
/// mixed.
pub fn jp_reroute_mode(transport: &str, force_mode: Option<&str>) -> tools::RouteMode {
    let domain = match force_mode {
        Some("land") => None,
        Some(m) => Some(m),
        None => jp_mode_for_route(transport),
    };
    match domain {
        Some("water") => tools::RouteMode::Water,
        Some("mixed") => tools::RouteMode::Mixed,
        _ => tools::RouteMode::Land,
    }
}

/// `_jpRerouteForMode` (reference line 20391, v1.100): re-path a journey's
/// two endpoints under one travel domain, refusing an unreachable answer
/// rather than drawing the straight-line fallback.
///
/// `force_mode` is the reference's own optional third state: `None` derives
/// the domain from the journey's own transport ([`jp_mode_for_route`]),
/// `Some("land"|"water"|"mixed")` overrides it -- which is what a blocked
/// WATER stage's "re-route land-only" needs, since re-deriving from a
/// `Sea Faring` transport would re-path the same domain and reproduce the
/// identical unusable leg.
///
/// `Err` carries the reference's own two refusal strings verbatim. The
/// reference then assigns `jn.pts`/`jn.km`/`jn.brks`; here the caller owns
/// the journey record, so the new path is returned instead of written.
///
/// Re-paths a journey's two end points under the travel domain `jp_reroute_mode`
/// picks, and refuses an unreachable answer. `Err` carries a user-facing sentence,
/// never a straight-line fallback path: a route that could not be solved must not
/// be drawn as if it had been.
pub fn jp_reroute_for_mode(
    ctx: &tools::RouteContext,
    pts: &[(f64, f64)],
    transport: &str,
    force_mode: Option<&str>,
) -> Result<tools::DijkstraPath, String> {
    jp_reroute_for_mode_joined(ctx, pts, transport, force_mode, None).map(|(r, _)| r)
}

/// [`jp_reroute_for_mode`] with Ruling EU item 2's way join (`join` is `Some`):
/// the leg goes through [`way_join::civ_dijkstra_path_joined`] instead of
/// [`tools::civ_dijkstra_path`], and the leg's join report comes back beside the
/// path. `None` is `jp_reroute_for_mode` exactly, by control flow (the report is
/// then `None` too: not measured, never a plausible "not joined"). The refusals
/// are the same either way.
pub fn jp_reroute_for_mode_joined(
    ctx: &tools::RouteContext,
    pts: &[(f64, f64)],
    transport: &str,
    force_mode: Option<&str>,
    join: Option<&way_join::WayJoin>,
) -> Result<(tools::DijkstraPath, Option<way_join::LegJoin>), String> {
    if pts.len() < 2 {
        return Err("This route has no drawn path to re-route.".to_string());
    }
    let mode = jp_reroute_mode(transport, force_mode);
    let label = match mode {
        tools::RouteMode::Water => "sea",
        tools::RouteMode::Mixed => "river",
        tools::RouteMode::Land => "land",
    };
    let (s, e) = (pts[0], pts[pts.len() - 1]);
    let (r, rep) = match join {
        None => (tools::civ_dijkstra_path(ctx, s.0, s.1, e.0, e.1, mode), None),
        Some(j) => {
            let (r, rep, _) = way_join::civ_dijkstra_path_joined(ctx, s.0, s.1, e.0, e.1, mode, j);
            (r, Some(rep))
        }
    };
    if r.pts.len() < 2 || !r.reachable {
        return Err(format!(
            "No {label} route connects these two points — the endpoints aren't reachable this way."
        ));
    }
    Ok((r, rep))
}

/// `JOURNEY_PLANNER_SPEC.md` §3's *"⇧ drag trims"* (gap register JP-07):
/// the sub-range of a drawn route the planner should actually plan, as two
/// fractions of the polyline's own arc length.
///
/// No reference counterpart -- v2.10 has no spine to drag on, and the port
/// is not inventing a *model*: the trimmed polyline goes through exactly the
/// same [`jp_plan`] every untrimmed route does, so a trim can only ever
/// produce a journey the user could have drawn by hand.
///
/// Both endpoints are interpolated on the segment they fall in, so a trim is
/// continuous rather than snapped to a vertex, and the interior vertices in
/// between are kept. Returns the whole route unchanged for a full-range or
/// inverted request, and `None` when fewer than two points would survive.
pub fn jp_trim_points(pts: &[(f64, f64)], from: f64, to: f64) -> Option<Vec<(f64, f64)>> {
    if pts.len() < 2 {
        return None;
    }
    let (a, b) = (from.clamp(0.0, 1.0), to.clamp(0.0, 1.0));
    let (a, b) = (a.min(b), a.max(b));
    if a <= 0.0 && b >= 1.0 {
        return Some(pts.to_vec());
    }
    // Cumulative arc length in grid units. Not km: the two are proportional
    // along a polyline, and the spine's own axis is distance-along-route.
    let mut cum = Vec::with_capacity(pts.len());
    let mut total = 0.0;
    cum.push(0.0);
    for w in pts.windows(2) {
        total += js_hypot(w[1].0 - w[0].0, w[1].1 - w[0].1);
        cum.push(total);
    }
    if !(total > 0.0) {
        return None;
    }
    let at = |t: f64| -> (f64, f64) {
        let d = t * total;
        let i = match cum.binary_search_by(|c| c.partial_cmp(&d).unwrap_or(std::cmp::Ordering::Equal)) {
            Ok(i) => i.min(pts.len() - 1),
            Err(i) => i.saturating_sub(1).min(pts.len() - 2),
        };
        let i = i.min(pts.len() - 2);
        let seg = cum[i + 1] - cum[i];
        let f = if seg > 0.0 { ((d - cum[i]) / seg).clamp(0.0, 1.0) } else { 0.0 };
        (
            pts[i].0 + (pts[i + 1].0 - pts[i].0) * f,
            pts[i].1 + (pts[i + 1].1 - pts[i].1) * f,
        )
    };
    let mut out = vec![at(a)];
    let (da, db) = (a * total, b * total);
    for (i, &c) in cum.iter().enumerate() {
        if c > da && c < db {
            out.push(pts[i]);
        }
    }
    out.push(at(b));
    if out.len() < 2 {
        return None;
    }
    Some(out)
}

/// `_civPassedSettlements`' `R` (reference line 21154): how near a route
/// point a settlement must be to count as a stop on it, in cells. Named so
/// SP-2's regenerate re-snap (`journey_progress::bind_endpoint`) decides
/// "this endpoint is that settlement" by the same distance the planner uses.
pub fn jp_stop_radius_cells(gw: usize) -> f64 {
    (gw as f64 / 90.0).max(3.0)
}

/// `_civPassedSettlements` (reference line 21154, v0.73): the ordered list of
/// distinct settlements a route threads through (within `R` of some path
/// point) -- origin, intermediate stops, destination. Returns indices into
/// `places`. Wrap-aware on the X seam.
pub fn civ_passed_settlements(
    pts: &[(f64, f64)],
    places: &[JpPlace],
    gw: usize,
    world: bool,
) -> Vec<usize> {
    civ_passed_settlements_at(pts, places, gw, world).into_iter().map(|(s, _)| s).collect()
}

/// [`civ_passed_settlements`] with, beside each place, the index of the
/// route point at which it first became the nearest place in range -- the
/// same test, the same order, the same first-occurrence dedup. SP-3's
/// journey-pass mark reads the point index to date the pass
/// (`journey_progress::JourneyTimeline::elapsed_at_point`).
pub fn civ_passed_settlements_at(
    pts: &[(f64, f64)],
    places: &[JpPlace],
    gw: usize,
    world: bool,
) -> Vec<(usize, usize)> {
    if pts.len() < 2 || places.is_empty() {
        return Vec::new();
    }
    let r = jp_stop_radius_cells(gw);
    let r2 = r * r;
    let mut order: Vec<(usize, usize)> = Vec::new();
    let mut last: Option<usize> = None;
    for (pi, &(px, py)) in pts.iter().enumerate() {
        let mut bi: Option<usize> = None;
        let mut bd = r2;
        for (s, p) in places.iter().enumerate() {
            let mut dx = (p.x - px).abs();
            if world {
                dx = dx.min(gw as f64 - dx);
            }
            let dy = p.y - py;
            let d2 = dx * dx + dy * dy;
            if d2 < bd {
                bd = d2;
                bi = Some(s);
            }
        }
        if let Some(b) = bi
            && last != Some(b)
        {
            order.push((b, pi));
            last = Some(b);
        }
    }
    let mut seen = std::collections::HashSet::new();
    order.into_iter().filter(|(b, _)| seen.insert(*b)).collect()
}

/// `_civPathWaterFrac` (reference line 21142, v0.73): what fraction of a
/// committed route's own points stand on water. `_civCommitRoute` thresholds
/// this at `>= 0.5` to set the journey's `sea` flag, which is the ONLY input
/// [`jp_ensure_plan`]'s crude initial transport/vessel guess has -- a Route
/// the `mixed` cost grid took across open ocean because that was genuinely
/// cheaper must not then default to the land itinerary.
///
/// `water_bodies` when it exists (any non-zero class is water, ocean or lake
/// alike), else `field < sea`, exactly the reference's own `wb ? wb[fi] !== 0
/// : field[fi] < sea` fallback.
pub fn civ_path_water_frac(
    pts: &[(f64, f64)],
    field: &[f32],
    water_bodies: Option<&[u8]>,
    gw: usize,
    gh: usize,
    sea: f32,
) -> f64 {
    if pts.is_empty() || gw == 0 || gh == 0 {
        return 0.0;
    }
    let mut w = 0usize;
    for &(px, py) in pts {
        let x = (js_round(px) as i64).clamp(0, gw as i64 - 1) as usize;
        let y = (js_round(py) as i64).clamp(0, gh as i64 - 1) as usize;
        let fi = y * gw + x;
        let wet = match water_bodies {
            Some(wb) => wb.get(fi).is_some_and(|&c| c != 0),
            None => field.get(fi).is_some_and(|&h| h < sea),
        };
        if wet {
            w += 1;
        }
    }
    w as f64 / pts.len() as f64
}

// ---- 5b: `_jpDeriveStages` -------------------------------------------------

/// One stage as `_jpDeriveStages` (reference line 18491) produces it: a
/// contiguous run of route with the same category, biome, terrain and road
/// condition, measured against the world.
///
/// This carries the reference's own `mx`/`my` stage-midpoint grid coordinate,
/// which milestone 4's [`JpStage`] deliberately does *not*: `mx`/`my` are a
/// genuine map measurement made here, while what the stage *calculators*
/// consume is the finished `wildlife_forage_mod` produced from them by the
/// ecoregion/species-richness subsystem -- [`crate::wildlife`], which is
/// ported and golden-tested, reached through a caller-held segmentation
/// (`cartalith-godot`'s `sample_bridge::WildlifeCache`) because this crate is
/// stateless. Keeping both -- the measurement here, the multiplier there --
/// is what [`JpDerivedStage::to_stage`] bridges. (This comment said
/// "(unported)" until 2026-09-01; it was true when written and stopped being
/// true when `wildlife.rs` landed.)
#[derive(Debug, Clone, PartialEq)]
pub struct JpDerivedStage {
    /// `"land"`, `"river"` or `"sea"`. A `river` stage is a lake margin (the
    /// reference's own) or, under River Transport, a navigable traced channel
    /// (Ruling CD item 1, see [`jp_derive_stages`]).
    pub cat: String,
    pub biome: String,
    pub terrain: String,
    /// The resolved condition: a non-`auto` plan override where one is legal
    /// for this category, else `derived_cond` (water) or the road's own
    /// condition / `"None / Wild"` (land).
    pub route_cond: String,
    /// v1.97: the *auto* condition, kept alongside the resolved one so a UI
    /// can say why a stage reads favourable or adverse rather than presenting
    /// a bare multiplier. Water stages only.
    pub derived_cond: Option<String>,
    /// **Ruling IM**: the current this channel stage was measured with
    /// ([`JpCurrent`]), or `None` -- the switch is off for this journey, the
    /// stage is not a channel stage (a lake margin, land, sea), its condition was
    /// set by hand, or no channel point had a known flow direction. Never a
    /// stand-in zero.
    pub current: Option<JpCurrent>,
    pub infra: String,
    pub km: f64,
    /// First/last route-point index this stage covers. Merging can widen these
    /// beyond what `km` was accumulated over -- the reference's own behaviour,
    /// and only ever used to locate the stage on the polyline.
    pub i0: usize,
    pub i1: usize,
    /// River crossings on a land stage.
    pub rx: u32,
    /// Metres climbed / descended along the stage.
    pub gain: f64,
    pub loss: f64,
    /// Distinct settlements within the pick radius of the sampled points.
    pub settlements: usize,
    /// Fraction of sampled points inside claimed territory.
    pub claimed_frac: f64,
    /// v1.51: the longest waterless run on this stage, km ([`jp_stage_dry_km`]).
    pub dry_km: f64,
    /// v1.81: the stage midpoint, in grid coordinates.
    pub mx: f64,
    pub my: f64,
    /// Ruling CD item 2: the stage's measured slope, `Some` only on a land
    /// stage of a world with [`JpWorld::measure_slope`] set (see
    /// [`JpSlope`]); `None` is no slope data, never flat ground.
    pub slope: Option<JpSlope>,
    /// Ruling EU item 3: the accepted river leg this stage sails (an index into
    /// the plan's applied legs, `JpJourneyPlan::river_legs_applied`), or `None` for
    /// every stage not on a leg -- every stage of a plan with no legs.
    pub river_leg: Option<usize>,
    /// Ruling EU item 3 (verifier findings, 2026-11-13): the stage of the route
    /// **as walked** (the plan with no river legs) this stage is, or is a cut
    /// piece of -- the index `JpPlan::stage_overrides` is keyed by. `Some(i)` for
    /// stage `i` of every plan with no legs; `None` for a river leg's own stages,
    /// which take no per-stage override (their hull is the leg's). An accepted
    /// leg therefore never renumbers the stages an override was set on.
    pub base: Option<usize>,
}

impl JpDerivedStage {
    /// The [`JpStage`] milestone 3/4's calculators consume. `wildlife_forage_
    /// mod` is what the reference derives from `mx`/`my` via
    /// `_jpWildlifeForageMod`; `1.0` is its own correct answer when no
    /// wildlife layer exists, and also what an exactly-average region gives.
    pub fn to_stage(&self, wildlife_forage_mod: f64) -> JpStage {
        JpStage {
            km: self.km,
            cat: self.cat.clone(),
            terrain: self.terrain.clone(),
            route_cond: self.route_cond.clone(),
            infra: self.infra.clone(),
            biome: self.biome.clone(),
            dry_km: self.dry_km,
            wildlife_forage_mod,
            slope: self.slope,
            current_kmh: self.current.map(|c| c.kmh),
            depth_m: self.current.and_then(|c| c.depth_m),
        }
    }
}

/// Everything `_jpDeriveStages` and `_jpPlan` sample the world through. The
/// reference reaches for all of this on globals (`GW`/`GH`/`field`/`state`/
/// `civWays`/`civTerritory`/...); it is one borrowed struct here, the same
/// explicit-parameters discipline every other field consumer in this crate
/// uses.
pub struct JpWorld<'a> {
    pub gw: usize,
    pub gh: usize,
    /// `state.world` -- cylindrical X wrap.
    pub world: bool,
    pub map_width_km: f64,
    pub sea_level: f64,
    pub peak_m: f64,
    pub field: &'a [f32],
    /// [`build_cart_biome`]'s output.
    pub cart_biome: &'a [u8],
    /// [`build_cart_terrain`]'s output.
    pub cart_terrain: &'a [u8],
    /// Per-cell climate, for `Hills`' own biome classification.
    pub temp: &'a [f32],
    pub rain: &'a [f32],
    pub flow_field: Option<&'a [f32]>,
    /// `riverFlowThresh(GW,GH)` -- `cartalith_hydrology::river_flow_thresh`,
    /// supplied rather than recomputed so this crate keeps its dependency set.
    pub flow_thresh: f64,
    /// `currentWaterBodies()` -- class 2 is a lake, the only freshwater class
    /// `jp_stage_dry_km` accepts.
    pub water_bodies: Option<&'a [u8]>,
    /// `assign_territory`'s output; `-1` unclaimed.
    pub territory: Option<&'a [i32]>,
    pub places: &'a [JpPlace],
    /// [`jp_road_cells`]' output, built once per world by the caller.
    pub road_cells: &'a std::collections::HashMap<(i64, i64), JpRoadCell>,
    pub ocean_field: Option<&'a JpCoarseField>,
    pub wind_field: Option<&'a JpCoarseField>,
    /// Ruling CD item 1: the traced river network River Transport navigates
    /// ([`fresh_river_channels`]' order and receivers). `None` -- no network
    /// supplied -- means no route point is ever a channel river: the point
    /// classifies as land exactly as the reference does, never as a
    /// zero-flow river. Read only when the plan's transport is River
    /// Transport (see [`jp_derive_stages`]). A journey with Ruling IM's switch reads
    /// [`Self::drawn_net`] here instead when there is one (Ruling IO item 4,
    /// [`Self::for_journey`]).
    pub river_net: Option<JpRiverNet<'a>>,
    /// Ruling CD item 2: whether each land stage measures its along-track grade
    /// from `field` ([`JpSlope`]) for the planner's `slope` speed term. `false`
    /// means **no slope data**: every stage's `slope` is `None` and planned
    /// time is the reference's, never a flat-ground reading. Was
    /// `slope_field: Option<&[f32]>` (the router's gradient field) until
    /// 2026-10-12; the grade no longer reads that field (see [`JpSlope`]), so
    /// the planner no longer takes it (DECISIONS.md 7p: the superseded input
    /// is removed, not kept beside the new one).
    pub measure_slope: bool,
    /// F33 (owner finding 2026-11-21: the planner named a desert the route never crossed), `civ.planner_dominant_biome`.
    /// The reference merges a too-short stage into a neighbour and keeps **the neighbour's** biome name, so a
    /// merged stage can be named for a few kilometres of desert it absorbed while most of it is grassland. With
    /// this set a land stage takes the biome that covers most of its km (the first of equals); the km, terrain
    /// and everything else are the survivor's as before. `false`: the reference's label, bit for bit.
    pub dominant_stage_biome: bool,
    /// **Ruling IM (IM-4)**: the river the map draws, for legs measured along it
    /// ([`river_stretch::JpDrawnRivers`]). Read only for a journey with
    /// `JpPlan::river_current_im`; `None` (a loaded save, a test world) keeps every
    /// leg on its traced cells and says so.
    pub drawn_rivers: Option<&'a river_stretch::JpDrawnRivers>,
    /// **Ruling IM (IM-1)**: the generation carve's lock mask (`WorldState::
    /// river_mask`, nonzero where the carve or a sculpt lowered a cell), so the
    /// channel's slope can be read on the bank beside a carved bed the carve
    /// levelled ([`JpWorld::channel_slope`]). Read only with
    /// `JpPlan::river_current_im`; `None` (no carve, a test world) skips that rung.
    pub carve_mask: Option<&'a [u8]>,
    /// **Ruling IO item 4: one river network.** The network the map draws (and
    /// [`Self::drawn_rivers`] is traced from): `WorldState::stream_order` along
    /// `WorldState::channels`' receivers, the same pair `map_river_network` hands the
    /// civilisation pass. A journey planned with `JpPlan::river_current_im` reads it in
    /// place of [`Self::river_net`] ([`Self::for_journey`]), so its River Transport
    /// stages, the stretches it is offered, its legs and their current all ride the
    /// rivers the map shows. `None` (a loaded save, which keeps no traced network; a
    /// test world) keeps `river_net` for every journey. Never read with the switch off.
    pub drawn_net: Option<JpRiverNet<'a>>,
}

/// The river network [`jp_derive_stages`] reads for River Transport (Ruling CD
/// item 1): one channel pass's Strahler order and receiver tree, both
/// `gw * gh` long, from [`fresh_river_channels`]. Discharge is not here: it is
/// [`JpWorld::flow_field`], the same field the river threshold is measured on.
///
/// A network whose slices are not `gw * gh` long is treated as absent (no
/// channel river anywhere) rather than indexed, so a mis-sized table can never
/// read as a real river.
#[derive(Debug, Clone, Copy)]
pub struct JpRiverNet<'a> {
    /// Strahler order per cell; `0` (or anything below
    /// [`river_class::NAVIGABLE_ORDER`]) is not a navigable channel.
    pub order: &'a [i16],
    /// Downstream cell index per cell, `-1` where there is none.
    pub recv: &'a [i32],
}

impl<'a> JpWorld<'a> {
    /// **Ruling IO item 4**: the world a journey plans on. With `im` (the journey's own
    /// `JpPlan::river_current_im`) and a [`Self::drawn_net`] sized to the grid, a copy
    /// whose [`Self::river_net`] is that drawn network; otherwise an unchanged copy, so
    /// a journey with the switch off reads the rebuilt network bit for bit. Idempotent:
    /// every planner entry point that takes a plan calls it, and calling it twice is the
    /// same world. Must never mix the two networks inside one plan.
    pub fn for_journey(&self, im: bool) -> JpWorld<'a> {
        let n = self.gw * self.gh;
        match self.drawn_net {
            Some(d) if im && d.order.len() == n && d.recv.len() == n => JpWorld { river_net: Some(d), ..*self },
            _ => JpWorld { ..*self },
        }
    }

    /// `(state.mapWidthKm||12000)/GW` -- `_jpDeriveStages`' own fallback,
    /// which differs from `_jpInfraContext`'s `||800` (see there).
    fn cell_km(&self) -> f64 {
        (if self.map_width_km != 0.0 {
            self.map_width_km
        } else {
            12000.0
        }) / self.gw as f64
    }

    /// `pts` with every coordinate clamped into the grid box `[0, gw - 1] x
    /// [0, gh - 1]`, unrounded. Why: the planner measures km, gain/loss and
    /// resupply arc length straight off route points, and a route saved before
    /// Ruling CF item 4 (2026-10-12) can carry points off the map
    /// (`civ_smooth_path` returned them; measured y to -23 at 2048 x 24). The
    /// clamp is the same box [`Self::clamp_cell`] reads a point through, so no
    /// point changes the cell it classifies to; only the off-map excursion stops
    /// counting as travelled km. A port divergence (DECISIONS.md 7p): the
    /// reference measures raw points. An on-map route is returned unchanged,
    /// bit for bit. Must never round or wrap: rounding would move every
    /// in-map fractional point, and a wrapped world's seam step is already
    /// measured the short way by each consumer.
    pub fn on_map_points(&self, pts: &[(f64, f64)]) -> Vec<(f64, f64)> {
        let (mx, my) = (self.gw as f64 - 1.0, self.gh as f64 - 1.0);
        pts.iter().map(|&(x, y)| (x.clamp(0.0, mx), y.clamp(0.0, my))).collect()
    }

    /// The grid cell containing `(x, y)`: each coordinate rounded the way JavaScript
    /// rounds (`js_round`), then clamped to the grid, so a route point just off the
    /// edge reads the edge cell rather than indexing out of range.
    fn clamp_cell(&self, x: f64, y: f64) -> (usize, usize) {
        let xi = (js_round(x) as i64).clamp(0, self.gw as i64 - 1) as usize;
        let yi = (js_round(y) as i64).clamp(0, self.gh as i64 - 1) as usize;
        (xi, yi)
    }

    /// Metres above sea level at a route point (`hM` in the reference).
    fn height_m(&self, x: f64, y: f64) -> f64 {
        let (xi, yi) = self.clamp_cell(x, y);
        ((self.field[yi * self.gw + xi] as f64 - self.sea_level) / (1.0 - self.sea_level)).max(0.0)
            * self.peak_m
    }

    /// Rings 1..8 out from a cell to the nearest land (`CART_BIOMES` 1-13);
    /// `99` when there is none. Factored out by v1.102 so lake cells get the
    /// same open-water treatment as ocean once they are genuinely wide.
    fn nearest_land_dist(&self, x: usize, y: usize) -> i64 {
        for r in 1i64..=8 {
            for dy in -r..=r {
                for dx in -r..=r {
                    if dx.abs().max(dy.abs()) != r {
                        continue;
                    }
                    let (nx, ny) = (x as i64 + dx, y as i64 + dy);
                    if nx < 0 || nx >= self.gw as i64 || ny < 0 || ny >= self.gh as i64 {
                        continue;
                    }
                    let nb = self.cart_biome[ny as usize * self.gw + nx as usize];
                    if (1..=13).contains(&nb) {
                        return r;
                    }
                }
            }
        }
        99
    }

    /// Ruling CD item 2: whether land stages measure a grade. True only when
    /// [`Self::measure_slope`] is set **and** [`Self::height_m`]'s scale
    /// `peak_m / (1 - sea_level)` is a positive finite number (a sea level at
    /// or above 1 has no land range, so no height difference means anything):
    /// otherwise no slope data, never a zero grade.
    fn measures_slope(&self) -> bool {
        let scale = self.peak_m / (1.0 - self.sea_level);
        self.measure_slope && scale.is_finite() && scale > 0.0
    }

    /// The river network and discharge, when both are present and sized to
    /// this grid; `None` otherwise (Ruling CD item 1: no data is no river).
    fn river_inputs(&self) -> Option<(JpRiverNet<'_>, &[f32])> {
        let n = self.gw * self.gh;
        let net = self.river_net?;
        let flow = self.flow_field?;
        (net.order.len() == n && net.recv.len() == n && flow.len() == n).then_some((net, flow))
    }

    /// Ruling CD item 1: the navigable channel cell a route point at cell
    /// `(x, y)` travels on, or `None`.
    ///
    /// Searches the 3x3 neighbourhood, centre first, for a **land** cell
    /// (`cart_biome` 1-13: a channel inside a lake is the lake's, which keeps
    /// the reference's lake rule) whose Strahler order is at least
    /// [`river_class::NAVIGABLE_ORDER`], and takes the highest order, then the
    /// highest discharge; a full tie keeps the first found. The one-cell
    /// tolerance is a **judgement** mirroring `jp_road_cells`' 3x3 dilation:
    /// the planner reads the route's smoothed sample points, which sit up to a
    /// cell off the path they were smoothed from (`PLANNER_AUDIT_2026-10-11.md`
    /// Q1 finding 4). X wraps on a cylindrical world.
    fn channel_at(&self, x: usize, y: usize) -> Option<usize> {
        let (net, flow) = self.river_inputs()?;
        let mut best: Option<usize> = None;
        let offsets = [(0i64, 0i64), (-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)];
        for (dx, dy) in offsets {
            let ny = y as i64 + dy;
            let mut nx = x as i64 + dx;
            if self.world {
                nx = nx.rem_euclid(self.gw as i64);
            }
            if nx < 0 || nx >= self.gw as i64 || ny < 0 || ny >= self.gh as i64 {
                continue;
            }
            let j = ny as usize * self.gw + nx as usize;
            if net.order[j] < river_class::NAVIGABLE_ORDER || !(1..=13).contains(&self.cart_biome[j]) {
                continue;
            }
            let better = match best {
                None => true,
                Some(b) => net.order[j] > net.order[b] || (net.order[j] == net.order[b] && flow[j] > flow[b]),
            };
            if better {
                best = Some(j);
            }
        }
        best
    }

    /// The shortest signed x step on this grid: wrap-aware the way the
    /// chunker's km already is (`adx.min(gw - adx)`), so a segment across the
    /// seam points the short way.
    fn wrap_dx(&self, dx: f64) -> f64 {
        let w = self.gw as f64;
        if dx > w / 2.0 {
            dx - w
        } else if dx < -w / 2.0 {
            dx + w
        } else {
            dx
        }
    }

    /// Unit-free flow vector of channel cell `c` (towards its receiver), or
    /// `None` where the cell has no receiver (`-1`), an out-of-range one, or
    /// itself. A missing direction is never read as "no current".
    fn flow_vec(&self, net: &JpRiverNet, c: usize) -> Option<(f64, f64)> {
        let r = net.recv[c];
        // `r < 0` is the `-1` sentinel stated outright; the bounds test would
        // also reject it (`-1 as usize` is `usize::MAX`), so a mutation that
        // drops it survives as an equivalent mutant (batch 2 report).
        if r < 0 || r as usize >= self.gw * self.gh || r as usize == c {
            return None;
        }
        let r = r as usize;
        let dx = self.wrap_dx((r % self.gw) as f64 - (c % self.gw) as f64);
        let dy = (r / self.gw) as f64 - (c / self.gw) as f64;
        Some((dx, dy))
    }

    /// The `JP_TERRAIN.river` row of navigable channel cell `c`
    /// ([`river_class::channel_terrain`]): its order, the bed drop to its
    /// receiver in m/km (`None` without a receiver), and the delta test.
    fn channel_terrain(&self, net: &JpRiverNet, flow: &[f32], c: usize) -> &'static str {
        let cell = |i: usize| ((i % self.gw) as f64, (i / self.gw) as f64);
        let grad = self.flow_vec(net, c).map(|(dx, dy)| {
            let (cx, cy) = cell(c);
            let r = net.recv[c] as usize;
            let (rx, ry) = cell(r);
            (self.height_m(cx, cy) - self.height_m(rx, ry)) / (js_hypot(dx, dy) * self.cell_km())
        });
        let delta = (self.field[c] as f64) < self.sea_level + river_class::DELTA_LOWLAND_DH
            && (flow[c] as f64) > self.flow_thresh * river_class::DELTA_FLOW_MULT;
        river_class::channel_terrain(net.order[c], grad, delta)
    }

    /// Ruling CD item 1: the flow score of the channel points `i0..=i1`, for
    /// [`river_class::condition_from_score`]. Each channel point contributes
    /// `cos(travel, flow) x magnitude(discharge)`, weighted by its travel
    /// step's length; the travel step is the segment leaving the point (the
    /// one arriving, at the route's last point). `None` when no point in the
    /// range has a channel with a known direction and strength -- the caller
    /// then falls back to the reference's elevation condition rather than
    /// inventing `Neutral`.
    fn channel_score(&self, pts: &[(f64, f64)], info: &[JpPointInfo], i0: usize, i1: usize) -> Option<f64> {
        let (net, flow) = self.river_inputs()?;
        let n = pts.len();
        let (mut acc, mut wsum) = (0.0f64, 0.0f64);
        for k in i0..=i1.min(n - 1) {
            let Some(c) = info[k].chan else { continue };
            let Some((fx, fy)) = self.flow_vec(&net, c) else { continue };
            let (a, b) = if k + 1 < n {
                (k, k + 1)
            } else if k > 0 {
                (k - 1, k)
            } else {
                continue;
            };
            let tx = self.wrap_dx(pts[b].0 - pts[a].0);
            let ty = pts[b].1 - pts[a].1;
            let (tl, fl) = (js_hypot(tx, ty), js_hypot(fx, fy));
            if tl <= 0.0 || fl <= 0.0 {
                continue;
            }
            let Some(mag) = river_class::magnitude(flow[c] as f64, self.flow_thresh) else { continue };
            acc += (tx * fx + ty * fy) / (tl * fl) * mag * tl;
            wsum += tl;
        }
        (wsum > 0.0).then(|| acc / wsum)
    }

    /// **Ruling IM (IM-1, `RIVER_LEG_CURRENT_SCOPE.md` §3.4)**: the slope, m/m, the
    /// current of channel cell `c` is read on, and whether it is the floor. A
    /// ladder, each rung said in the stage's trace through [`JpCurrent::floor_share`]:
    ///
    /// 1. **The reach slope**: the drop, in the planner's metres
    ///    ([`Self::height_m`]), from `c` to the first cell [`river_class::REACH_KM`]
    ///    down its receiver chain (or the chain's end), over the km walked, where
    ///    that is at least the floor.
    /// 2. **The bank's reach slope**: the same drop read on the bank -- each end's
    ///    lowest uncarved land neighbour ([`Self::carve_mask`]; with `ki`, in the
    ///    nearest ring holding any, out to [`river_class::BANK_RING_KM`]) -- where
    ///    that is at least the floor.
    /// 3. **The slope to the mouth**: the drop from `c` to the end of its receiver
    ///    chain (the sea, a lake or a sink) over the whole chain's km, where that
    ///    is at least the floor: a river that reaches the sea drops over its course
    ///    even where its bed is level for tens of km.
    /// 4. **With `ki` only, the bank to the mouth**: the drop from `c`'s bank to the
    ///    chain's end over the whole chain's km, where that is at least the floor.
    /// 5. **The floor** [`river_class::SLOPE_MIN`], returned with `true`.
    ///
    /// Why the ladder (IM-1, owner question Q8, measured 2026-11-30 with
    /// `river_leg_current_census::measure_level_flats`): every exactly level step
    /// of the navigable network at 2048 x 1311 is a **carved** cell -- 39-44 % of
    /// navigable km sit at the carve's land floor (`sea +
    /// cartalith_hydrology::CARVE_LAND_MARGIN`, where `carve_channel_network`
    /// holds a lowland bed its per-point `drop` walked down), 2-19 % at another
    /// carved level, 0 % uncarved -- and Ruling IH's lowland remap (with II and IL)
    /// is what puts so much of the network there: with it off the same worlds
    /// read 25-28 % flat instead of 56-62 %. The bed slope is therefore a property
    /// of the carve, not of the valley; the bank and the mouth read round it.
    /// Fixing it at generation is the owner's call (Q8's default: read round it).
    ///
    /// **Ruling KI** (`ki`, the journey's `JpPlan::river_reading_ki`; owner 2026-12-13, "Better
    /// reading"): rung 2 reads the bank out to [`river_class::BANK_RING_KM`] instead of the 3 x 3
    /// neighbourhood, and a fourth rung reads the bank to the mouth before the floor. No generation
    /// changes: the carved bed stays as generated; only where the planner reads it moves. With `ki`
    /// false the ladder is Ruling IO's bit for bit.
    ///
    /// Must never return zero or a negative slope (a flowing river never reads
    /// still), and must never walk past `gw * gh` cells (a receiver cycle).
    fn channel_slope(&self, net: &JpRiverNet, c: usize, ki: bool) -> (f64, bool) {
        let n = self.gw * self.gh;
        let cell_km = self.cell_km();
        let xy = |i: usize| ((i % self.gw) as f64, (i / self.gw) as f64);
        let (mut cur, mut walked) = (c, 0.0f64);
        for _ in 0..n {
            let r = net.recv[cur];
            if r < 0 || r as usize >= n || r as usize == cur {
                break;
            }
            let (a, b) = (xy(cur), xy(r as usize));
            walked += js_hypot(self.wrap_dx(b.0 - a.0), b.1 - a.1) * cell_km;
            cur = r as usize;
            if walked >= river_class::REACH_KM {
                break;
            }
        }
        if walked > 0.0 {
            let h = |i: usize| self.height_m(xy(i).0, xy(i).1);
            let reach = (h(c) - h(cur)) / (walked * 1000.0);
            if reach >= river_class::SLOPE_MIN {
                return (reach, false);
            }
            // The bank: the lowest uncarved land in the nearest ring (Chebyshev) round a cell that
            // holds any, out to `rings`; the cell's own height where none does. Ruling IO read ring 1
            // only (the 3 x 3 neighbourhood; the same set, and a minimum does not depend on order, so
            // `ki` off is that reading bit for bit). Ruling KI reads out to
            // [`river_class::BANK_RING_KM`]: at 2048 x 1311 on 800 km the carve reaches 1-2 cells past
            // the channel (p50 2, p90 2; `measure_carved_reading_ki`), so ring 1 found only carved
            // cells on about half the network and the rung fell through.
            let rings = if ki { (river_class::BANK_RING_KM / cell_km).ceil().max(1.0) as i64 } else { 1 };
            let mask = self.carve_mask.filter(|m| m.len() == n);
            let bank = |i: usize| -> Option<f64> {
                let mask = mask?;
                let (x, y) = ((i % self.gw) as i64, (i / self.gw) as i64);
                for r in 1..=rings {
                    let mut best = f64::INFINITY;
                    for dy in -r..=r {
                        for dx in -r..=r {
                            if dx.abs().max(dy.abs()) != r {
                                continue;
                            }
                            let (mut xx, yy) = (x + dx, y + dy);
                            if self.world {
                                xx = xx.rem_euclid(self.gw as i64);
                            }
                            if xx < 0 || yy < 0 || xx >= self.gw as i64 || yy >= self.gh as i64 {
                                continue;
                            }
                            let j = yy as usize * self.gw + xx as usize;
                            if mask[j] == 0 && (1..=13).contains(&self.cart_biome[j]) {
                                best = best.min(h(j));
                            }
                        }
                    }
                    if best.is_finite() {
                        return Some(best);
                    }
                }
                Some(h(i))
            };
            if let (Some(b0), Some(b1)) = (bank(c), bank(cur)) {
                let s = (b0 - b1) / (walked * 1000.0);
                if s >= river_class::SLOPE_MIN {
                    return (s, false);
                }
            }
            // Rung 3: on to the chain's end.
            let mut end_walked = walked;
            for _ in 0..n {
                let r = net.recv[cur];
                if r < 0 || r as usize >= n || r as usize == cur {
                    break;
                }
                let (a, b) = (xy(cur), xy(r as usize));
                end_walked += js_hypot(self.wrap_dx(b.0 - a.0), b.1 - a.1) * cell_km;
                cur = r as usize;
            }
            let mouth = (h(c) - h(cur)) / (end_walked * 1000.0);
            if mouth >= river_class::SLOPE_MIN {
                return (mouth, false);
            }
            // Rung 4, Ruling KI only: the bank to the mouth. The valley beside a carve-levelled bed
            // still falls to the water the river ends in; on 2048 x 1311 worlds this rung took the
            // floor share from 6.5-8.1 % (rung 2 at the ring) to 0 % (`measure_carved_reading_ki`).
            if ki && let Some(b0) = bank(c) {
                let s = (b0 - h(cur)) / (end_walked * 1000.0);
                if s >= river_class::SLOPE_MIN {
                    return (s, false);
                }
            }
        }
        (river_class::SLOPE_MIN, true)
    }

    /// **Ruling IM**: the current of channel cell `c` in km/h, whatever the
    /// direction of travel, the slope it was read on (m/m), and whether that slope
    /// is the floor:
    /// [`river_class::current_ms`] (x 3.6) of its discharge in m3/s (`flow x cell
    /// km^2 x` [`river_class::RUNOFF_M3S_PER_KM2`]) on its [`Self::channel_slope`].
    /// `None` without a river network sized to the grid, for a cell out of range,
    /// or a non-finite discharge. `ki` is the journey's `JpPlan::river_reading_ki` (Ruling KI's
    /// reading round carved beds, [`Self::channel_slope`]). Public so the IM-6 harness
    /// (`river_leg_current_census`) measures the planner's own figure.
    pub fn cell_current(&self, c: usize, ki: bool) -> Option<(f64, f64, bool)> {
        let (net, flow) = self.river_inputs()?;
        if c >= flow.len() {
            return None;
        }
        let (slope, floor) = self.channel_slope(&net, c, ki);
        let q = flow[c] as f64 * self.cell_km() * self.cell_km() * river_class::RUNOFF_M3S_PER_KM2;
        river_class::current_ms(q, slope).map(|v| (v * 3.6, slope, floor))
    }

    /// **Ruling IM**: the current of the channel points `i0..=i1` along the travel
    /// ([`JpCurrent`]), weighted by each point's travel step as
    /// [`Self::channel_score`] weights it. Each channel point contributes `v_c
    /// cos(travel, flow)`, with `v_c` the point's [`Self::cell_current`]. `None`
    /// when no point has a channel with a known direction (the caller then keeps
    /// the reference's condition and factor) -- never a still river.
    fn channel_current(&self, pts: &[(f64, f64)], info: &[JpPointInfo], i0: usize, i1: usize, ki: bool) -> Option<JpCurrent> {
        let (net, flow) = self.river_inputs()?;
        let n = pts.len();
        let (mut acc, mut floored, mut wsum) = (0.0f64, 0.0f64, 0.0f64);
        // Ruling IP (HT-1): the largest discharge among the points that give the
        // current, m3/s, for the stage's depth. The largest, not the smallest: on
        // the map's network (Ruling IO item 4) a channel cell's own discharge is not
        // monotone along the river -- measured 2026-11-30 on seed 246371 at 384, the
        // offered stages' channel points read 0.03-253 m3/s, p10 0.04 and p50 4.5,
        // so a smallest-discharge gate refused every hull on every offer (0 of 0
        // offers, "about 0.1 m deep"). The stage's largest discharge is the river's
        // own size there, as `HULL_TABLE_SCOPE.md` §2 read each offer. A labelled
        // judgement; it gates less strictly than a true shallowest point would.
        let mut q_max = f64::NEG_INFINITY;
        for k in i0..=i1.min(n - 1) {
            let Some(c) = info[k].chan else { continue };
            let Some((fx, fy)) = self.flow_vec(&net, c) else { continue };
            let (a, b) = if k + 1 < n {
                (k, k + 1)
            } else if k > 0 {
                (k - 1, k)
            } else {
                continue;
            };
            let tx = self.wrap_dx(pts[b].0 - pts[a].0);
            let ty = pts[b].1 - pts[a].1;
            let (tl, fl) = (js_hypot(tx, ty), js_hypot(fx, fy));
            if tl <= 0.0 || fl <= 0.0 {
                continue;
            }
            let Some((v_kmh, _, floor)) = self.cell_current(c, ki) else { continue };
            acc += (tx * fx + ty * fy) / (tl * fl) * v_kmh * tl;
            if floor {
                floored += tl;
            }
            wsum += tl;
            q_max = q_max.max(flow[c] as f64 * self.cell_km() * self.cell_km() * river_class::RUNOFF_M3S_PER_KM2);
        }
        let depth_m = q_max.is_finite().then(|| river_class::depth_m(q_max));
        (wsum > 0.0).then(|| JpCurrent { kmh: acc / wsum, floor_share: floored / wsum, depth_m })
    }
}

/// The per-point classification `_jpDeriveStages` chunks over.
struct JpPointInfo {
    cat: &'static str,
    biome: String,
    terrain: String,
    cond: Option<&'static str>,
    riv: bool,
    /// Ruling CD item 1: the navigable channel cell a River Transport point
    /// travels on (`JpWorld::channel_at`); `None` for every other point,
    /// lake rivers included.
    chan: Option<usize>,
    /// Ruling EU item 3: the river leg this point was spliced in by, if any.
    leg: Option<usize>,
}

/// A chunk mid-accumulation, before the settlement/infra/condition pass.
struct JpChunk {
    key: String,
    cat: &'static str,
    biome: String,
    terrain: String,
    cond: Option<&'static str>,
    km: f64,
    i0: usize,
    i1: usize,
    rx: u32,
    gain: f64,
    loss: f64,
    in_riv: bool,
    /// Ruling CD item 2: the sum of `step km x grade` over this chunk's land
    /// steps, kept signed (Ruling CG item 4): `slope_rise` is the climb in km
    /// (`dh / 1000` per rising step), `slope_fall` the descent in km (`-dh /
    /// 1000` per falling step); and `slope_km` the km those steps cover (its
    /// own denominator: a water gap collapsed into a land chunk adds `km` but
    /// no measured slope).
    slope_rise: f64,
    slope_fall: f64,
    slope_km: f64,
    /// Ruling EU item 3: the river leg this chunk belongs to. A leg chunk never
    /// collapses into land, and merges only with chunks of its own leg.
    leg: Option<usize>,
    /// F33: km of this chunk's land steps by the biome of the point each step arrives at, in order of first
    /// appearance; merged along with the chunk (`jp_merge_chunk`). Read only under
    /// [`JpWorld::dominant_stage_biome`].
    biome_km: Vec<(String, f64)>,
}

/// F33: adds `km` to `biome`'s entry of a chunk's [`JpChunk::biome_km`] list.
fn jp_add_biome_km(list: &mut Vec<(String, f64)>, biome: &str, km: f64) {
    match list.iter_mut().find(|(b, _)| b == biome) {
        Some((_, k)) => *k += km,
        None => list.push((biome.to_string(), km)),
    }
}

/// `_jpDeriveStages` (reference line 18491): sample the drawn route against
/// the world and chunk it into stages.
///
/// The shape of the pass, in the reference's own order: classify every route
/// point (ocean by distance to land; lake as river-like near shore and
/// open-water once genuinely wide, v1.102; land by cart terrain, upgraded
/// where a road runs); chunk contiguous runs of identical
/// category/biome/terrain/condition, accumulating wrap-aware km and metres of
/// gain/loss; collapse narrow water gaps on an otherwise-land journey into
/// river crossings; absorb slivers; cap the count at 14 by repeatedly merging
/// the smallest; then measure each stage's settlements, claimed fraction,
/// waterless run and midpoint, and resolve its infrastructure tier and route
/// condition.
///
/// A plan override (`plan.infra`/`plan.route_cond` other than `None`) still
/// wins over the derived value, the reference's own auto-with-override
/// convention -- except that a water stage only honours a manual route
/// condition that is legal for its own category.
///
/// **One deliberate departure (Ruling CD item 1, DECISIONS.md 7p).** The
/// reference never navigates a real river: its only `river` points are lake
/// cells near shore, so River Transport down a traced channel was costed as a
/// walking portage (`PLANNER_AUDIT_2026-10-11.md` Q3). Here, when the plan's
/// transport is River Transport and the world carries a river network
/// ([`JpWorld::river_net`]), a land point within one cell of a navigable
/// channel ([`river_class::NAVIGABLE_ORDER`]) is a `river` point whose terrain
/// is the channel's `JP_TERRAIN.river` row ([`river_class::channel_terrain`])
/// and whose stage condition comes from the flow: travel direction against the
/// receiver tree, scaled by discharge ([`river_class::condition_from_score`]).
/// Lake margins keep the reference's `Calm River` and elevation condition;
/// every other transport, and a world without a network, derive exactly as
/// the reference does.
///
/// **A second departure (Ruling CD item 2, DECISIONS.md 7p): slope.** When the
/// world measures slope ([`JpWorld::measure_slope`]), every land stage records
/// its length-weighted mean along-track grade and whether it rides a way
/// ([`JpSlope`]), which [`jp_calc_land_ex`] turns into a speed term. A world
/// that does not derives every stage with `slope: None`, exactly as
/// the reference (which never reads slope into planned time). Chunking, km,
/// gain/loss and every other field are unchanged either way.
pub fn jp_derive_stages(world: &JpWorld, pts: &[(f64, f64)], plan: &JpPlan) -> Vec<JpDerivedStage> {
    jp_derive_stages_legs(world, pts, plan, None)
}

/// [`jp_derive_stages`] with river legs (Ruling EU item 3, a port-only addition):
/// `leg_of[k]` names the leg route point `k` was spliced in by
/// ([`river_stretch::jp_apply_river_legs`]). A leg point is a `river` point on its
/// own channel cell whatever the plan's transport, and its chunk key carries the
/// leg, so a leg is always stages of its own: it is never collapsed into land as a
/// narrow water gap, never absorbed into a neighbour that is not on the same leg,
/// and never merged by the 14-stage cap. With `leg_of == None` this is
/// `jp_derive_stages` exactly, by control flow.
///
/// [`jp_plan_full`] calls it with legs only on a leg's own channel points
/// ([`jp_derive_stages_spliced`]): the land around a leg is cut from the stages
/// of the route as walked instead, so a leg never re-partitions unrelated land.
/// Stages derived with `leg_of` carry `base: None`.
pub fn jp_derive_stages_legs(world: &JpWorld, pts: &[(f64, f64)], plan: &JpPlan, leg_of: Option<&[Option<usize>]>) -> Vec<JpDerivedStage> {
    jp_derive_stages_core(world, pts, plan, leg_of, None)
}

/// [`jp_derive_stages_legs`] with, for a leg measured along the drawn river (Ruling
/// IM, IM-4), the channel cell each leg point sails (`leg_chan[k]` for point `k`,
/// [`river_stretch::JpLegSplice::leg_chan`]): a drawn vertex can sit a cell beside
/// the traced cell it was mapped from, so its cell is handed in rather than found
/// again. `None` is [`jp_derive_stages_legs`] exactly, by control flow.
fn jp_derive_stages_core(
    world: &JpWorld,
    pts: &[(f64, f64)],
    plan: &JpPlan,
    leg_of: Option<&[Option<usize>]>,
    leg_chan: Option<&[usize]>,
) -> Vec<JpDerivedStage> {
    if pts.len() < 2 {
        return Vec::new();
    }
    // Ruling IO item 4: this journey's river network (the drawn one with its switch on).
    let world = &world.for_journey(plan.river_current_im);
    // Ruling CF item 4: stage km and gain/loss are measured over the on-map
    // points (see `JpWorld::on_map_points`); every point classifies to the same
    // cell either way.
    let pts_on_map = world.on_map_points(pts);
    let pts = &pts_on_map[..];
    let (gw, gh) = (world.gw, world.gh);
    let cell_km = world.cell_km();

    // -- per-point classification --
    let mut info: Vec<JpPointInfo> = Vec::with_capacity(pts.len());
    let mut last_land_biome = "Coastal Lowland".to_string();
    // Ruling CD item 1 (DECISIONS.md 7p, a deliberate departure from
    // `_jpDeriveStages`): under River Transport a land point on a navigable
    // traced channel is a river point. The shared plan's transport, not a
    // per-stage one: stage indices key `stage_overrides`, so classification
    // cannot depend on an override of a stage it has not cut yet. Every other
    // transport, and a world with no network, classifies exactly as the
    // reference does.
    let river_inputs = if plan.transport == "River Transport" { world.river_inputs() } else { None };
    // Ruling CD item 2: whether land steps measure their grade (false: no
    // slope data, every stage derives exactly as the reference does).
    let measure_slope = world.measures_slope();
    // Ruling EU item 3: the network for leg points, whatever the transport.
    let leg_inputs = if leg_of.is_some() { world.river_inputs() } else { None };
    for (pk, &(px, py)) in pts.iter().enumerate() {
        let (x, y) = world.clamp_cell(px, py);
        let i = y * gw + x;
        let b_idx = world.cart_biome[i];
        // Ruling EU item 3: a spliced leg point sails its own channel cell.
        // `jp_apply_river_legs` only applies a leg whose every cell is a
        // navigable land channel, so the cell is read directly; the 3x3 search
        // is kept as the fallback for a point that sits off its cell.
        if let Some(l) = leg_of.and_then(|m| m.get(pk).copied().flatten())
            && let Some((net, flow)) = leg_inputs
            && let Some(c) = (match leg_chan {
                Some(lc) => lc.get(pk).copied(),
                None if river_stretch::navigable(world, i) => Some(i),
                None => world.channel_at(x, y),
            })
        {
            let biome = jp_legacy_biome_of(world.cart_biome[c], world.temp[c] as f64, world.rain[c] as f64);
            last_land_biome = biome.to_string();
            info.push(JpPointInfo {
                cat: "river",
                biome: biome.to_string(),
                terrain: world.channel_terrain(&net, flow, c).to_string(),
                cond: None,
                riv: false,
                chan: Some(c),
                leg: Some(l),
            });
            continue;
        }
        if b_idx == 15 {
            let d = world.nearest_land_dist(x, y);
            let terrain = if d <= 2 {
                "Sheltered Bay"
            } else if d <= 8 {
                "Coastal Waters"
            } else {
                "Open Sea"
            };
            info.push(JpPointInfo {
                cat: "sea",
                biome: last_land_biome.clone(),
                terrain: terrain.to_string(),
                cond: None,
                riv: false,
                chan: None,
                leg: None,
            });
        } else if b_idx == 14 {
            let d = world.nearest_land_dist(x, y);
            if d <= 2 {
                info.push(JpPointInfo {
                    cat: "river",
                    biome: last_land_biome.clone(),
                    terrain: "Calm River".to_string(),
                    cond: None,
                    riv: false,
                    chan: None,
                    leg: None,
                });
            } else {
                let terrain = if d <= 8 { "Coastal Waters" } else { "Open Sea" };
                info.push(JpPointInfo {
                    cat: "sea",
                    biome: last_land_biome.clone(),
                    terrain: terrain.to_string(),
                    cond: None,
                    riv: false,
                    chan: None,
                    leg: None,
                });
            }
        } else {
            let biome = jp_legacy_biome_of(b_idx, world.temp[i] as f64, world.rain[i] as f64);
            last_land_biome = biome.to_string();
            // Ruling CD item 1: a navigable channel under River Transport.
            // The biome is the channel cell's own land biome (it is land),
            // the terrain its `JP_TERRAIN.river` row; the condition is
            // measured per stage below, from the flow.
            if let Some((net, flow)) = river_inputs
                && let Some(c) = world.channel_at(x, y)
            {
                info.push(JpPointInfo {
                    cat: "river",
                    biome: biome.to_string(),
                    terrain: world.channel_terrain(&net, flow, c).to_string(),
                    cond: None,
                    riv: false,
                    chan: Some(c),
                    leg: None,
                });
                continue;
            }
            let t_idx = world.cart_terrain[i];
            let mut terrain = if t_idx > 0 {
                CART_TERRAINS[t_idx as usize - 1]
            } else {
                "Open Plains"
            };
            let mut cond = None;
            if let Some(road) = world.road_cells.get(&(x as i64, y as i64)) {
                terrain = road.terrain;
                cond = Some(road.cond);
            }
            let riv = world
                .flow_field
                .is_some_and(|f| f[i] as f64 > world.flow_thresh);
            info.push(JpPointInfo {
                cat: "land",
                biome: biome.to_string(),
                terrain: terrain.to_string(),
                cond,
                riv,
                chan: None,
                leg: None,
            });
        }
    }

    // -- chunk contiguous runs of identical (cat|biome|terrain|cond) --
    let mut chunks: Vec<JpChunk> = Vec::new();
    for (k, f) in info.iter().enumerate() {
        // Ruling CD item 1: a channel point's key carries a `|ch` marker so a
        // channel reach never chunks together with a lake margin (whose
        // condition stays the reference's elevation one). Every other key is
        // the reference's own.
        let key = format!(
            "{}|{}|{}|{}{}{}",
            f.cat,
            f.biome,
            f.terrain,
            f.cond.unwrap_or(""),
            if f.chan.is_some() { "|ch" } else { "" },
            // Ruling EU item 3: a leg's points chunk apart from everything else.
            f.leg.map_or(String::new(), |l| format!("|leg{l}"))
        );
        if chunks.last().is_none_or(|c| c.key != key) {
            chunks.push(JpChunk {
                key,
                cat: f.cat,
                biome: f.biome.clone(),
                terrain: f.terrain.clone(),
                cond: f.cond,
                km: 0.0,
                i0: k,
                i1: k,
                rx: 0,
                gain: 0.0,
                loss: 0.0,
                in_riv: false,
                slope_rise: 0.0,
                slope_fall: 0.0,
                slope_km: 0.0,
                leg: f.leg,
                biome_km: Vec::new(),
            });
        }
        let cur = chunks.last_mut().expect("just pushed or matched");
        cur.i1 = k;
        if k > 0 {
            // `pts` is already on the map (`JpWorld::on_map_points` above).
            let adx = (pts[k].0 - pts[k - 1].0).abs();
            let dy = pts[k].1 - pts[k - 1].1;
            let step_km = js_hypot(adx.min(gw as f64 - adx), dy) * cell_km; // wrap-aware (cylinder)
            cur.km += step_km;
            if f.cat == "land" {
                jp_add_biome_km(&mut cur.biome_km, &f.biome, step_km);
            }
            let dh =
                world.height_m(pts[k].0, pts[k].1) - world.height_m(pts[k - 1].0, pts[k - 1].1);
            // Ruling CD item 2: a land step's grade is its own rise over run,
            // `|dh| / (step_km x 1000)`, on the step whose arriving point's
            // classification put its km in this chunk (see `JpSlope` for why
            // the along-track grade and not the router's gradient). Weighted
            // by `step_km`, the step adds `|dh| / 1000` and needs no division,
            // so a zero-length step adds nothing to either sum. Ruling CG item
            // 4: the sign decides which sum (`JpSlope::rise` / `fall`), so the
            // stage knows how much of its grade it climbs; `dh == 0` adds to
            // neither.
            if f.cat == "land" && measure_slope {
                if dh > 0.0 {
                    cur.slope_rise += dh / 1000.0;
                } else if dh < 0.0 {
                    cur.slope_fall += -dh / 1000.0;
                }
                cur.slope_km += step_km;
            }
            if dh > 0.0 {
                cur.gain += dh;
            } else {
                cur.loss -= dh;
            }
        }
        if f.cat == "land" {
            if f.riv && !cur.in_riv {
                cur.rx += 1;
                cur.in_riv = true;
            } else if !f.riv {
                cur.in_riv = false;
            }
        }
    }

    // -- narrow water gaps on an otherwise-land journey collapse into river crossings --
    let land_km: f64 = chunks
        .iter()
        .filter(|c| c.cat == "land")
        .map(|c| c.km)
        .sum();
    let total_km: f64 = chunks.iter().map(|c| c.km).sum();
    if land_km > total_km * 0.5 {
        for i in (0..chunks.len()).rev() {
            // Ruling EU item 3: an accepted river leg is never a "narrow gap".
            if chunks[i].cat == "land" || chunks[i].km > (cell_km * 2.0).max(3.0) || chunks[i].leg.is_some() {
                continue;
            }
            let nb = if i > 0 && chunks[i - 1].cat == "land" {
                Some(i - 1)
            } else if i + 1 < chunks.len() && chunks[i + 1].cat == "land" {
                Some(i + 1)
            } else {
                None
            };
            if let Some(nb) = nb {
                let km = chunks[i].km;
                chunks[nb].km += km;
                chunks[nb].rx += 1;
                chunks.remove(i);
            }
        }
    }

    // -- absorb slivers, then cap the stage count by merging the smallest run --
    let min_km = (total_km * 0.015).max(2.0);
    for i in (0..chunks.len()).rev() {
        if !(chunks[i].km < min_km && chunks.len() > 1) {
            continue;
        }
        let nb = if i > 0 && chunks[i - 1].cat == chunks[i].cat {
            i - 1
        } else if i + 1 < chunks.len() && chunks[i + 1].cat == chunks[i].cat {
            i + 1
        } else if i > 0 {
            i - 1
        } else {
            i + 1
        };
        // Ruling EU item 3: a leg's chunk merges only into a chunk of its own
        // leg; the other side is tried, and with neither it stays, so an
        // accepted leg is never absorbed. A sliver on no leg prefers a neighbour
        // on no leg and otherwise joins the leg beside it (a few km of link at a
        // leg's end, never a leg's water). With no legs every chunk's `leg` is
        // `None`, so `nb` is the reference's choice.
        let nb = if chunks[nb].leg == chunks[i].leg {
            Some(nb)
        } else {
            let other = if nb < i { i + 1 } else { i.wrapping_sub(1) };
            if other < chunks.len() && chunks[other].leg == chunks[i].leg {
                Some(other)
            } else {
                chunks[i].leg.is_none().then_some(nb)
            }
        };
        if let Some(nb) = nb {
            jp_merge_chunk(&mut chunks, i, nb);
        }
    }
    while chunks.len() > 14 {
        // Ruling EU item 3: the smallest chunk that has a neighbour of its own
        // leg; with no legs that is every chunk, so this is the reference's
        // smallest-first merge.
        let mergeable = |c: &Vec<JpChunk>, i: usize| {
            (i > 0 && c[i - 1].leg == c[i].leg) || (i + 1 < c.len() && c[i + 1].leg == c[i].leg)
        };
        let mut si: Option<usize> = None;
        for i in 0..chunks.len() {
            if mergeable(&chunks, i) && si.is_none_or(|s| chunks[i].km < chunks[s].km) {
                si = Some(i);
            }
        }
        let Some(si) = si else { break };
        let nb = if si > 0 && chunks[si - 1].leg == chunks[si].leg { si - 1 } else { si + 1 };
        jp_merge_chunk(&mut chunks, si, nb);
    }

    // -- measure each stage against the world --
    let pick_r = (gw as f64 / 50.0).max(6.0);
    let r2 = pick_r * pick_r;
    let infra_ctx = jp_infra_context(
        world.places.len(),
        pick_r * cell_km,
        world.field,
        gw,
        gh,
        world.sea_level,
        world.map_width_km,
    );
    // The shared vessel, as the reference scores every sea stage. A stage
    // sailed by a different vessel is re-scored by `jp_plan_full`, which is
    // the first place that knows the per-stage vessel (Ruling CD item 4).
    let vessel = plan.vessel.as_str();

    let mut out: Vec<JpDerivedStage> = Vec::with_capacity(chunks.len());
    for c in &chunks {
        let mut seen: std::collections::HashSet<usize> = std::collections::HashSet::new();
        let (mut claimed, mut sampled) = (0usize, 0usize);
        let mut k = c.i0;
        while k <= c.i1 && k < pts.len() {
            let (px, py) = pts[k];
            for (s, p) in world.places.iter().enumerate() {
                if seen.contains(&s) {
                    continue;
                }
                if (p.x - px) * (p.x - px) + (p.y - py) * (p.y - py) < r2 {
                    seen.insert(s);
                }
            }
            sampled += 1;
            if jp_claimed_at(world.territory, gw, gh, px, py) {
                claimed += 1;
            }
            k += 4;
        }
        let dry_km = if c.cat == "land" {
            jp_stage_dry_km(
                pts,
                c.i0,
                c.i1,
                cell_km,
                world.water_bodies,
                world.flow_field,
                gw,
                gh,
                world.flow_thresh,
                world.map_width_km,
            )
        } else {
            0.0
        };
        let mid_k = ((c.i0 + c.i1) >> 1).min(pts.len() - 1);
        let mut st = JpDerivedStage {
            cat: c.cat.to_string(),
            biome: if world.dominant_stage_biome && c.cat == "land" {
                // F33: the biome over most of the stage's km; the first of equals, and the survivor's own
                // label when no step was measured (a one-point chunk).
                c.biome_km
                    .iter()
                    .fold(None::<&(String, f64)>, |best, e| if best.is_none_or(|b| e.1 > b.1) { Some(e) } else { best })
                    .map_or_else(|| c.biome.clone(), |b| b.0.clone())
            } else {
                c.biome.clone()
            },
            terrain: c.terrain.clone(),
            route_cond: String::new(),
            derived_cond: None,
            current: None,
            infra: String::new(),
            km: c.km,
            i0: c.i0,
            i1: c.i1,
            rx: c.rx,
            gain: c.gain,
            loss: c.loss,
            settlements: seen.len(),
            claimed_frac: if sampled > 0 {
                claimed as f64 / sampled as f64
            } else {
                0.0
            },
            dry_km,
            mx: pts[mid_k].0,
            my: pts[mid_k].1,
            // Ruling CD item 2: the length-weighted mean grade of the stage's
            // land steps, split into its climbing and descending halves
            // (Ruling CG item 4; a labelled simplification: mean grades, not
            // the harmonic mean of per-step factors, see `jp_slope_mod`).
            // `on_way` is the chunk's own road condition, set only by a
            // `jp_road_cells` row. No slope measurement, a water stage, or no
            // measured land length gives `None` (no data), never a zero grade.
            slope: (c.cat == "land" && measure_slope && c.slope_km > 0.0).then(|| JpSlope {
                rise: c.slope_rise / c.slope_km,
                fall: c.slope_fall / c.slope_km,
                on_way: c.cond.is_some(),
            }),
            river_leg: c.leg,
            // With legs marked this function numbers no stage of the route as
            // walked (see `jp_derive_stages_spliced`); without, stage `i` is it.
            base: leg_of.is_none().then_some(out.len()),
        };
        st.infra = match plan.infra.as_deref() {
            Some(v) if !v.is_empty() && v != "auto" => v.to_string(),
            _ => jp_stage_infra(&st, &infra_ctx).to_string(),
        };
        let manual = match plan.route_cond.as_deref() {
            Some(v) if !v.is_empty() && v != "auto" => Some(v),
            _ => None,
        };
        if c.cat == "land" {
            st.route_cond = manual
                .map(str::to_string)
                .unwrap_or_else(|| c.cond.unwrap_or("None / Wild").to_string());
        } else {
            // Ruling IM: with the switch on for this journey and no hand-set
            // river condition, a channel stage measures its current as a speed
            // (`JpWorld::channel_current`); its label is that current over the
            // shared hull's speed through the water, banded as the score is
            // (scope Q6; `jp_plan_full` re-bands it for the hull that sails it).
            let current = (c.cat == "river"
                && plan.river_current_im
                && manual.is_none_or(|m| !jp_route_cond_valid("river", m)))
            .then(|| world.channel_current(pts, &info, c.i0, c.i1, plan.river_reading_ki))
            .flatten();
            st.current = current;
            let auto = if let Some(cur) = current
                && let Some(label) = jp_current_label(cur.kmh, &plan.vessel, None, plan.hull_table_io)
            {
                label.to_string()
            } else if c.cat == "river" {
                // Ruling CD item 1: a stage with channel points takes its
                // current from the flow (direction x discharge); a lake
                // margin, or a channel stage with no known flow direction,
                // keeps the reference's elevation condition.
                match world.channel_score(pts, &info, c.i0, c.i1) {
                    Some(score) => river_class::condition_from_score(score).to_string(),
                    None => jp_river_condition(c.km, c.gain, c.loss).to_string(),
                }
            } else {
                jp_sea_condition(
                    pts,
                    c.i0,
                    c.i1,
                    world.ocean_field,
                    world.wind_field,
                    vessel,
                    gw,
                    gh,
                    world.world,
                )
                .to_string()
            };
            st.route_cond = match manual {
                Some(m) if jp_route_cond_valid(c.cat, m) => m.to_string(),
                _ => auto.clone(),
            };
            st.derived_cond = Some(auto);
        }
        out.push(st);
    }
    out
}

/// Ruling IM (scope Q6): the five-step river label for a current of `kmh` (along
/// the travel) sailed by `vessel`: `kmh / speed_kmh` banded at the score's edges
/// ([`river_class::condition_from_score`]), so "Strong Upstream" means a current
/// at least 0.60 of that hull's speed through the water whichever hull it is.
/// A label only: the speed comes from the current itself. `None` when the hull
/// is unknown or has no positive speed (no ratio to band, never a guessed one).
/// With `io` (Ruling IP) the hull's river speed ([`jp_hull_io`]) is the one banded.
fn jp_current_label(kmh: f64, vessel: &str, vessels: Option<&JpVesselResolver>, io: bool) -> Option<&'static str> {
    let ship = resolve_ship_stats_for(vessel, vessels, io)?;
    let v = io.then(|| jp_hull_io(vessel).and_then(|h| h.river_kmh)).flatten().unwrap_or(ship.speed_kmh);
    (v > 0.0).then(|| river_class::condition_from_score(kmh / v))
}

/// `nb.km+=c.km; nb.rx+=c.rx; nb.gain+=c.gain; nb.loss+=c.loss;
/// nb.i0=min; nb.i1=max; chunks.splice(i,1)` -- the merge both the sliver
/// absorb and the 14-stage cap perform.
fn jp_merge_chunk(chunks: &mut Vec<JpChunk>, i: usize, nb: usize) {
    let (km, rx, gain, loss, i0, i1, slope_rise, slope_fall, slope_km) = {
        let c = &chunks[i];
        (c.km, c.rx, c.gain, c.loss, c.i0, c.i1, c.slope_rise, c.slope_fall, c.slope_km)
    };
    let absorbed = std::mem::take(&mut chunks[i].biome_km);
    let n = &mut chunks[nb];
    for (b, k) in &absorbed {
        jp_add_biome_km(&mut n.biome_km, b, *k);
    }
    n.km += km;
    n.rx += rx;
    n.gain += gain;
    n.loss += loss;
    // Ruling CD item 2: the absorbed chunk's measured land steps join the
    // survivor's slope mean (a water chunk carries none), climb and descent
    // each into its own sum (Ruling CG item 4).
    n.slope_rise += slope_rise;
    n.slope_fall += slope_fall;
    n.slope_km += slope_km;
    n.i0 = n.i0.min(i0);
    n.i1 = n.i1.max(i1);
    chunks.remove(i);
}

/// The stages of a route with accepted river legs (Ruling EU item 3, a port-only
/// addition): **the stages of the route as walked, with each leg cut in**, and
/// nothing else changed. Returns `(stages, the route-as-walked stages)`.
///
/// `pts` is the route **given** (on the map), `splice` its
/// [`river_stretch::jp_apply_river_legs`] result; the returned stages index
/// `splice.pts`. Two verifier findings of 2026-11-13 are behind the design:
///
/// 1. **A leg used to re-partition the whole route.** The spliced route was
///    chunked afresh, so a 20 km leg split, merged or re-absorbed unrelated land
///    stages (the sliver floor is 1.5 % of the route, the 14-stage cap merges the
///    smallest), changed their terrain row or pace, and was offered as saving
///    8.9 d when the land it replaced was 31 km. Here every stage no leg touches
///    is the walked stage itself (index-shifted), and a stage a leg cuts keeps
///    every intensive field it had (terrain, condition, infrastructure, slope,
///    claimed share, settlements, midpoint) and loses the km of the steps the
///    leg replaces, so an offer's saving is what the river buys.
/// 2. **The step onto the river was sailed.** The chunk loop credits a step to
///    the point it arrives at, so the overland hop from the route to the first
///    channel cell (up to a day's walk) was costed at hull speed while the hop
///    back was walked. Here both hops are walked: each is added to the land piece
///    beside it (that piece's terrain and pace), never to the leg.
///
/// The arithmetic. Every step `k` (point `k - 1` to `k`) belongs to the walked
/// stage that holds point `k`, the chunk loop's own rule (a point in no stage,
/// where a narrow water gap was collapsed into its neighbour, belongs to the
/// stage before it, or after it at the route's start). A leg spanning route
/// points `entry..exit` removes steps `entry + 1 ..= exit`. A cut stage's km,
/// gain, loss and river crossings are its walked figures times the share of its
/// own step km it keeps (crossings rounded: a labelled simplification, the
/// crossing points are not kept), plus the hop's km and climb; its waterless
/// run is capped at its new km. A stage left with no steps is dropped unless it
/// carries a hop. A hop joins the first kept piece after a leg and the last kept
/// piece before one; that piece's `i0` (or `i1`) then reaches the leg's last (or
/// first) channel point, so a party is drawn walking from the river and to it.
/// A leg's own stages are derived from its channel points alone
/// ([`jp_derive_stages_legs`]).
///
/// A cut can add one stage per leg beyond the walked count (the 14-stage cap is
/// the walked route's; a leg's stages never counted toward it).
/// **Must never** change a stage no leg touches, move a leg's km into land, or
/// move a hop's km onto the river.
pub fn jp_derive_stages_spliced(
    world: &JpWorld,
    pts: &[(f64, f64)],
    plan: &JpPlan,
    splice: &river_stretch::JpLegSplice,
) -> (Vec<JpDerivedStage>, Vec<JpDerivedStage>) {
    let pts_on_map = world.on_map_points(pts);
    let pts = &pts_on_map[..];
    let walked = jp_derive_stages(world, pts, plan);
    let n = pts.len();
    if splice.applied.is_empty()
        || walked.is_empty()
        || n < 2
        || splice.spans.len() != splice.applied.len()
        || splice.leg_pts.len() != splice.applied.len()
    {
        return (walked.clone(), walked);
    }
    let gw = world.gw;
    let cell_km = world.cell_km();
    // The chunk loop's own step rule (wrap-aware, cylinder).
    let step_km = |a: (f64, f64), b: (f64, f64)| {
        let adx = (b.0 - a.0).abs();
        js_hypot(adx.min(gw as f64 - adx), b.1 - a.1) * cell_km
    };
    let dh = |a: (f64, f64), b: (f64, f64)| world.height_m(b.0, b.1) - world.height_m(a.0, a.1);
    // The walked stage that owns each point (and so the step arriving at it).
    let mut owner = vec![usize::MAX; n];
    for (si, st) in walked.iter().enumerate() {
        for o in owner.iter_mut().take(st.i1.min(n - 1) + 1).skip(st.i0) {
            if *o == usize::MAX {
                *o = si;
            }
        }
    }
    let mut last = usize::MAX;
    for o in owner.iter_mut() {
        if *o == usize::MAX {
            *o = last;
        } else {
            last = *o;
        }
    }
    let mut next = usize::MAX;
    for o in owner.iter_mut().rev() {
        if *o == usize::MAX {
            *o = next;
        } else {
            next = *o;
        }
    }
    let sk: Vec<f64> = (0..n).map(|k| if k == 0 { 0.0 } else { step_km(pts[k - 1], pts[k]) }).collect();
    let mut own_km = vec![0.0f64; walked.len()];
    let mut own_steps = vec![0usize; walked.len()];
    for k in 1..n {
        own_km[owner[k]] += sk[k];
        own_steps[owner[k]] += 1;
    }
    let m = splice.applied.len();
    // The land segments of the given route `(lo, hi, where lo lands in
    // splice.pts)`, and where each leg's first cell lands.
    let mut segs: Vec<(usize, usize, usize)> = Vec::with_capacity(m + 1);
    let mut leg_at: Vec<usize> = Vec::with_capacity(m);
    let (mut lo, mut at) = (0usize, 0usize);
    for (l, &(a, b)) in splice.spans.iter().enumerate() {
        segs.push((lo, a, at));
        at += a - lo + 1;
        leg_at.push(at);
        at += splice.leg_pts[l].len();
        lo = b;
    }
    segs.push((lo, n - 1, at));
    let mut out: Vec<JpDerivedStage> = Vec::new();
    for (j, &(lo, hi, off)) in segs.iter().enumerate() {
        let to_spliced = |k: usize| off + (k - lo);
        // The hop from the previous leg's last cell onto this segment, and from
        // this segment onto the next leg's first cell: `(from, to, the cell's
        // index in splice.pts)`.
        // Ruling IM: a leg's points are `splice.leg_pts` (its cells' centres, or
        // the drawn line); with the switch off they are exactly `cell_pt` of its
        // cells, as before.
        let hop_from_leg = (j > 0).then(|| {
            let lp = &splice.leg_pts[j - 1];
            (*lp.last().expect("an applied leg has points"), pts[lo], leg_at[j - 1] + lp.len() - 1)
        });
        let hop_to_leg = (j < m).then(|| (pts[hi], splice.leg_pts[j][0], leg_at[j]));
        // The walked stages this segment meets, in order: (stage, kept km, kept
        // steps, first point, last point). Owners rise along the route.
        let mut pieces: Vec<(usize, f64, usize, usize, usize)> = Vec::new();
        for si in owner[lo]..=owner[hi] {
            let ks: Vec<usize> = (lo..=hi).filter(|&k| owner[k] == si).collect();
            let (Some(&first), Some(&lastk)) = (ks.first(), ks.last()) else { continue };
            let steps: Vec<usize> = ks.iter().copied().filter(|&k| k > lo).collect();
            pieces.push((si, steps.iter().map(|&k| sk[k]).sum(), steps.len(), first, lastk));
        }
        let from_to = pieces.iter().position(|p| p.2 > 0).unwrap_or(0);
        let to_to = pieces.iter().rposition(|p| p.2 > 0).unwrap_or(pieces.len().saturating_sub(1));
        for (pi, &(si, km, steps, first, lastk)) in pieces.iter().enumerate() {
            let w = &walked[si];
            let carries_from = hop_from_leg.is_some() && pi == from_to;
            let carries_to = hop_to_leg.is_some() && pi == to_to;
            if steps == own_steps[si] && !carries_from && !carries_to {
                // Untouched: the walked stage itself, index-shifted.
                let mut st = w.clone();
                st.i0 = to_spliced(w.i0.clamp(lo, hi));
                st.i1 = to_spliced(w.i1.clamp(lo, hi));
                out.push(st);
                continue;
            }
            if steps == 0 && !carries_from && !carries_to {
                continue;
            }
            let frac = if own_km[si] > 0.0 { km / own_km[si] } else { 0.0 };
            let mut st = w.clone();
            st.km = w.km * frac;
            st.gain = w.gain * frac;
            st.loss = w.loss * frac;
            st.rx = (w.rx as f64 * frac).round() as u32;
            st.i0 = to_spliced(first);
            st.i1 = to_spliced(lastk);
            for (hop, carries, from_side) in [(hop_from_leg, carries_from, true), (hop_to_leg, carries_to, false)] {
                let Some((a, b, idx)) = hop.filter(|_| carries) else { continue };
                st.km += step_km(a, b);
                let d = dh(a, b);
                if d > 0.0 {
                    st.gain += d;
                } else {
                    st.loss -= d;
                }
                if from_side {
                    st.i0 = idx;
                } else {
                    st.i1 = idx;
                }
            }
            st.dry_km = w.dry_km.min(st.km);
            out.push(st);
        }
        if j < m {
            // The leg's own stages, from its channel points alone.
            let cpts = &splice.leg_pts[j];
            let marks = vec![Some(j); cpts.len()];
            let chan = splice.on_drawn[j].then_some(&splice.leg_chan[j][..]);
            for mut st in jp_derive_stages_core(world, cpts, plan, Some(&marks), chan) {
                st.i0 += leg_at[j];
                st.i1 += leg_at[j];
                out.push(st);
            }
        }
    }
    (out, walked)
}

// ---- 5c: the journey orchestrator -----------------------------------------

/// `_jpEffectiveStagePlan` (reference line 18107): the shared plan with one
/// stage's overrides layered on top. A plain, predictable cascade -- travel
/// mode included, inherited like everything else. The vessel
/// auto-substitution-on-infeasibility fallback deliberately lives in
/// [`jp_plan`], not here.
pub fn jp_effective_stage_plan(plan: &JpPlan, ov: Option<&JpStageOverride>) -> JpPlan {
    let mut eff = plan.clone();
    let Some(ov) = ov else { return eff };
    macro_rules! set {
        ($($f:ident),* $(,)?) => { $( if let Some(v) = ov.$f.clone() { eff.$f = v; } )* };
    }
    macro_rules! set_opt {
        ($($f:ident),* $(,)?) => { $( if ov.$f.is_some() { eff.$f = ov.$f.clone(); } )* };
    }
    macro_rules! set_party {
        ($($f:ident),* $(,)?) => { $( if let Some(v) = ov.$f { eff.party.$f = v; } )* };
    }
    set!(
        transport,
        vessel,
        hours,
        pace,
        season,
        supply_days,
        carry_food,
        grazing,
        foraging,
        seasonal_closures
    );
    set_opt!(
        mount_animal,
        desert_water,
        weather_override,
        route_cond,
        infra
    );
    set_party!(
        group_size, cargo_kg, donkey, mule, camel, horse, carts, wagons, sleds, travois
    );
    eff
}

/// `jpAutoPickVessel` (reference line 18012, milestone 2's, needed here): the
/// cheapest roster vessel that can legally sail *every* water stage on the
/// route. `None` when the route has no water stages, or when nothing in the
/// roster can traverse every water condition on it.
///
/// This is what [`jp_ensure_plan`] owes a new plan: the reference's default
/// vessel guess only knows the crude "was this drawn as an all-water way"
/// flag, so a route that only turns out to cross open ocean *after*
/// pathfinding would otherwise inherit a Keelboat that `jp_calc_water` then
/// rejects outright.
pub fn jp_auto_pick_vessel(stages: &[JpDerivedStage]) -> Option<&'static str> {
    let water: Vec<WaterStage> = stages
        .iter()
        .filter(|s| s.cat == "river" || s.cat == "sea")
        .map(|s| WaterStage {
            cat: s.cat.clone(),
            terrain: s.terrain.clone(),
        })
        .collect();
    if water.is_empty() {
        return None;
    }
    JP_VESSEL_PREFERENCE
        .into_iter()
        .find(|&name| jp_vessel_fits(name, &water))
}

/// `_jpEnsurePlan` (reference line 18256): the plan defaults a journey carries,
/// plus the one correction the reference applies once, when a plan is first
/// created.
///
/// The default block itself is [`JpPlan::default`] (milestone 4 reproduced it
/// for the fields it read); `sea_journey` is the reference's `jn.sea` flag,
/// which only picks the crude initial transport/vessel guess. What milestone 5
/// owes it is the second half: derive the route's real stages and let
/// [`jp_auto_pick_vessel`] correct that guess, so the default is a vessel that
/// can actually make every water leg.
///
/// The reference mutates `jn.plan` in place and returns it; a plan is a value
/// here, so this *builds* one. Loading a saved plan is the caller's job -- the
/// reference's `for(const k in D) if(p[k]===undefined) p[k]=D[k]` key-by-key
/// backfill is JS's answer to schema migration, which a typed struct with a
/// `Default` impl does not need.
pub fn jp_ensure_plan(world: &JpWorld, pts: &[(f64, f64)], sea_journey: bool) -> JpPlan {
    let mut plan = JpPlan {
        transport: if sea_journey {
            "Sea Faring".to_string()
        } else {
            "Walking".to_string()
        },
        vessel: if sea_journey {
            "Cog".to_string()
        } else {
            "Keelboat".to_string()
        },
        ..JpPlan::default()
    };
    let stages = jp_derive_stages(world, pts, &plan);
    if let Some(v) = jp_auto_pick_vessel(&stages) {
        plan.vessel = v.to_string();
    }
    plan
}

/// One stage's computed cost -- land or water, or blocked.
#[derive(Debug, Clone, PartialEq)]
pub enum JpLegCalc {
    Land(Box<JpLandCalc>),
    Water(JpWaterCalc),
}

/// One entry of the reference's `plan.results`: the stage's own calculation
/// plus the effective plan it was computed under (which season drift and the
/// per-stage vessel fallback can both have altered).
#[derive(Debug, Clone, PartialEq)]
pub struct JpLegResult {
    pub cat: String,
    pub km: f64,
    pub calc: Result<JpLegCalc, JpBlocked>,
    pub eff: JpPlan,
}

impl JpLegResult {
    /// The stage's `JpBlocked` when it could not be travelled, else `None`.
    pub fn blocked(&self) -> Option<&JpBlocked> {
        self.calc.as_ref().err()
    }

    /// The stage's travel days, or 0.0 for a blocked stage (it contributes no time).
    pub fn days(&self) -> f64 {
        match &self.calc {
            Ok(JpLegCalc::Land(l)) => l.days,
            Ok(JpLegCalc::Water(w)) => w.days,
            Err(_) => 0.0,
        }
    }

    /// The stage's daily distance in km, or 0.0 for a blocked stage.
    pub fn daily_km(&self) -> f64 {
        match &self.calc {
            Ok(JpLegCalc::Land(l)) => l.daily_km,
            Ok(JpLegCalc::Water(w)) => w.daily_km,
            Err(_) => 0.0,
        }
    }

    /// The land calculation, when this stage is a land stage that computed, else `None`.
    pub fn land(&self) -> Option<&JpLandCalc> {
        match &self.calc {
            Ok(JpLegCalc::Land(l)) => Some(l),
            _ => None,
        }
    }
}

/// One day boundary on the journey timeline, with the settlement the party
/// camps at or beside if there is one in reach.
#[derive(Debug, Clone, PartialEq)]
pub struct JpTimelineDay {
    pub day: i64,
    pub km: f64,
    pub terrain: String,
    pub biome: String,
    pub camp: Option<String>,
}

/// A settlement the route threads through, with its planned layover.
#[derive(Debug, Clone, PartialEq)]
pub struct JpStop {
    pub key: String,
    pub name: String,
    pub kind: String,
    pub x: f64,
    pub y: f64,
    /// v1.44: a planned rest/resupply stay, layered *on top* of travel time
    /// rather than folded into the load/resupply convergence loop -- that loop
    /// already answers "how much can we carry between stops", and a planned
    /// stop is where the party resupplies, not a leg it must carry across.
    pub layover_days: i64,
}

/// `_jpPlan`'s return (reference line 19255), minus the reference's own
/// `blockedMsg` duplication (read `results[blocked_idx]`) and its
/// presentation-only strings.
#[derive(Debug, Clone, PartialEq)]
pub struct JpJourneyPlan {
    pub stages: Vec<JpDerivedStage>,
    pub results: Vec<JpLegResult>,
    pub km: f64,
    /// **Travel** days only -- rest days and layovers are calendar time laid
    /// on top (v1.52). Keeping them separate is the whole point: the
    /// historical sources quote both, and mixing them is what made v1.43's
    /// calibration hard to check.
    pub days: f64,
    pub avg_km_day: f64,
    pub blocked_idx: Option<usize>,
    pub food_kg: f64,
    pub water_l: f64,
    pub fodder_kg: f64,
    /// River crossings over the whole route.
    pub riv_x: u32,
    pub pass_km: f64,
    pub desert_km: f64,
    /// Share of the route's length expected to be storm/snow/sandstorm.
    pub bad_wx_pct: f64,
    /// Normalised height (0-1 of the sea-to-peak range) at every route point.
    pub profile: Vec<f64>,
    pub day_fracs: Vec<f64>,
    pub timeline: Vec<JpTimelineDay>,
    pub ascent: f64,
    pub descent: f64,
    pub hi_m: f64,
    pub lo_m: f64,
    /// Index into `results` of the land stage carrying the worst load ratio.
    pub worst_land: Option<usize>,
    pub transshipments: i64,
    pub transfer_overhead: f64,
    pub handling_days: f64,
    pub stops: Vec<JpStop>,
    pub layover_days: i64,
    pub travel_days: f64,
    pub rest_days: i64,
    pub rest: RestDays,
    /// `None` when the journey is blocked -- there is no honest total.
    pub total_days: Option<f64>,
    pub seasons_crossed: Vec<String>,
    pub season_drift: bool,
    pub resupply_reach: Option<ResupplyReach>,
    pub has_desert: bool,
    pub has_water: bool,
    pub has_land: bool,
    /// Ruling BS ([`jp_resupply_walk`]): every resupply stop the route needs,
    /// accepted or pending, in route order. Empty when the carried
    /// provisions reach every restock point on their own.
    pub resupply_suggestions: Vec<JpResupplySuggestion>,
    /// Ruling BS: the uncarriable stretch, when there is one. A journey with
    /// one is blocked -- `total_days` is `None` -- even with no stage
    /// blocked, since no honest total exists past it.
    pub supply_block: Option<JpSupplyBlock>,
    /// Calendar days the accepted stops add (`0.0` when none are accepted);
    /// already inside `total_days`.
    pub resupply_stop_days: f64,
    /// Ruling EU item 3: the route the planner planned when accepted river legs
    /// were spliced in -- every stage's `i0`/`i1` indexes this, not the route
    /// given. `None` when no leg was applied (the stages index the given route).
    pub route_pts: Option<Vec<(f64, f64)>>,
    /// Ruling EU item 3: the legs applied, in route order (`JpDerivedStage::
    /// river_leg` indexes this), and the legs dropped, each with its reason.
    pub river_legs_applied: Vec<river_stretch::JpRiverLeg>,
    pub river_legs_dropped: Vec<river_stretch::JpLegDrop>,
    /// Ruling IM: per applied leg, whether it was measured along the drawn river
    /// ([`river_stretch::JpLegSplice::on_drawn`]); all `false` for a journey planned
    /// with the switch off.
    pub river_legs_on_drawn: Vec<bool>,
    /// Ruling EU item 3 (verifier findings, 2026-11-13): when a leg was applied,
    /// the stages of the route **as walked** -- the stages `stage_overrides` and
    /// their saved leg fingerprints (Ruling EA item 10) are keyed by
    /// (`JpDerivedStage::base` indexes this). `None` when no leg was applied:
    /// `stages` are then those stages.
    pub walked_stages: Option<Vec<JpDerivedStage>>,
}

impl JpJourneyPlan {
    /// The stages an override index names: [`JpJourneyPlan::walked_stages`] when
    /// a leg was applied, else [`JpJourneyPlan::stages`].
    pub fn override_stages(&self) -> &[JpDerivedStage] {
        self.walked_stages.as_deref().unwrap_or(&self.stages)
    }
}

/// One leg's share of [`JpJourneyPlan`]'s supply forecast (`food_kg`,
/// `water_l`, `fodder_kg`). `water_l`/`fodder_kg` are `None` where that leg
/// consumes none by construction (a non-desert land leg carries no water; a
/// water leg feeds no animals), not `Some(0.0)`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JpLegSupply {
    pub food_kg: f64,
    pub water_l: Option<f64>,
    pub fodder_kg: Option<f64>,
}

/// The per-leg term of `_jpPlan`'s supply forecast -- daily rates x the
/// leg's days x Pandolf terrain/pace factors, under the leg's OWN effective
/// plan. Lifted verbatim out of [`jp_plan_full`]'s roll-up so SP-2
/// (`journey_progress`) can spread each leg's consumption over its own days
/// rather than re-deriving the rates; the roll-up sums exactly these terms in
/// the same order, which is why its goldens did not move. `None` for a
/// blocked or zero-day leg, which the roll-up skips.
pub fn jp_leg_supply(stage_terrain: &str, r: &JpLegResult) -> Option<JpLegSupply> {
    if r.calc.is_err() || r.days() == 0.0 {
        return None;
    }
    let ep = &r.eff;
    let (sh_food, sh_water) = jp_seasonal_human(&ep.season);
    match &r.calc {
        Ok(JpLegCalc::Land(l)) => {
            let cf = jp_consumption_factors(stage_terrain, &ep.pace);
            Some(JpLegSupply {
                food_kg: ep.party.group_size.max(1) as f64 * JP_HUMAN_FOOD * sh_food * cf.food * l.days,
                fodder_kg: Some((l.cap.animal_food_daily + l.cap.draft_food_daily) * cf.food * l.days),
                // v1.84: `is_desert` is checked here too -- otherwise the route
                // summary would keep reporting a non-zero water figure for a
                // non-desert stage even though nothing carries that water.
                water_l: l.is_desert.then(|| {
                    (ep.party.group_size.max(1) as f64 * l.cap.human_water_rate * sh_water
                        + l.cap.animal_water_daily
                        + l.cap.draft_water_daily)
                        * cf.water
                        * l.days
                }),
            })
        }
        Ok(JpLegCalc::Water(w)) => Some(JpLegSupply {
            food_kg: (w.crew as f64 + ep.party.group_size.max(1) as f64) * JP_HUMAN_FOOD * w.days,
            water_l: Some((w.crew as f64 + ep.party.group_size.max(1) as f64) * 2.5 * w.days),
            fodder_kg: None,
        }),
        Err(_) => None,
    }
}

/// A journey too long to walk a day at a time -- the reference's own
/// `days<1500` timeline gate and its `dayNo>400` bail-out.
const JP_TIMELINE_MAX_DAYS: f64 = 1500.0;
/// The timeline stops once its day number passes this (reference lines 19378 and
/// 19381, `dayNo>400`). The reference gives no reason for the number, so treat it
/// as judgement, source not recorded; it bounds the size of the timeline built.
const JP_TIMELINE_MAX_ENTRIES: i64 = 400;

/// `_jpPlan` (reference line 19255): the journey orchestrator -- stages, the
/// per-stage calculation, and the roll-up plus timeline.
///
/// `wildlife_forage_mod` is the reference's `_jpWildlifeForageMod(mx,my)`,
/// supplied by the caller because reading a region under a stage midpoint
/// needs a segmentation somebody has to retain and invalidate, and this crate
/// is stateless (`ARCHITECTURE.md`). The subsystem behind it is **ported** --
/// [`crate::wildlife`] -- and the shipped call site passes a live closure over
/// `cartalith-godot`'s `sample_bridge::WildlifeCache`, so `|_, _| 1.0` is a
/// fallback for callers with no civilisation layer rather than the only
/// available answer. It is the reference's own answer on a world whose
/// wildlife layer was never built, and also what an exactly-average region
/// gives. (Corrected 2026-09-01: this said "unported and on no milestone".)
///
/// Returns `None` on a route with no drawn path or no derivable stages, both
/// of the reference's own `return null` cases.
pub fn jp_plan(
    world: &JpWorld,
    pts: &[(f64, f64)],
    plan: &JpPlan,
    layovers: &JpLayovers,
    wildlife_forage_mod: &dyn Fn(f64, f64) -> f64,
) -> Option<JpJourneyPlan> {
    jp_plan_ex(world, pts, plan, layovers, wildlife_forage_mod, None)
}

/// Whether a route has no length at all: every point is the first point (an
/// empty route counts too). Found-bug row of 2026-10-11: a route whose two
/// clicked stops coincide commits as two identical points
/// (`civ_dijkstra_path`'s fallback), and [`jp_plan_full`] plans it as one
/// 0 km stage of 0 days -- a plausible-looking total that is no answer.
///
/// Exact equality, no threshold: two distinct grid points are always at least
/// a fraction of a cell apart and plan a real, if short, journey (a one-cell
/// hop is a real trip), so any tolerance here would be an unsourced judgement.
/// Equivalent to "the planner's total km is 0" for points inside the grid,
/// since stage km is a sum of point-to-point distances.
///
/// The interactive planner (`cartalith-godot`'s `jp_compute`) refuses such a
/// route with this as its reason. [`jp_plan_full`] itself still plans it,
/// deliberately: the saved-journey timeline (`JourneyTimeline::from_plan`)
/// already reports it honestly as `NoTimeline::NoTravel`, and a `None` here
/// would turn that into the wrong reason ("no derivable stages").
pub fn jp_route_is_zero_length(pts: &[(f64, f64)]) -> bool {
    pts.iter().all(|p| *p == pts[0])
}

/// [`jp_plan_full`] with no vessel resolver -- the signature every caller
/// before IN-06's vessel half already used.
pub fn jp_plan_ex(
    world: &JpWorld,
    pts: &[(f64, f64)],
    plan: &JpPlan,
    layovers: &JpLayovers,
    wildlife_forage_mod: &dyn Fn(f64, f64) -> f64,
    animals: Option<&JpAnimalResolver>,
) -> Option<JpJourneyPlan> {
    jp_plan_full(world, pts, plan, layovers, wildlife_forage_mod, animals, None)
}

/// [`jp_plan`] plus Travel Library overrides applied to every stage: an
/// animal-stat/terrain resolver for [`jp_calc_land`] ([`JpAnimalResolver`])
/// and a vessel resolver for [`jp_calc_water`] ([`JpVesselResolver`]).
/// Identical to [`jp_plan`] when both are `None`.
///
/// One deliberate departure from `_jpPlan` (Ruling CD item 4, DECISIONS.md
/// 7p): a sea stage sailed by a vessel other than `plan.vessel` (a per-stage
/// override, or the auto-substituted hull) has its auto condition re-scored
/// for that vessel's rig, and the returned stage reports that condition. See
/// the `sea_auto` comment in the body.
#[allow(clippy::too_many_arguments)]
pub fn jp_plan_full(
    world: &JpWorld,
    pts: &[(f64, f64)],
    plan: &JpPlan,
    layovers: &JpLayovers,
    wildlife_forage_mod: &dyn Fn(f64, f64) -> f64,
    animals: Option<&JpAnimalResolver>,
    vessels: Option<&JpVesselResolver>,
) -> Option<JpJourneyPlan> {
    if pts.len() < 2 {
        return None;
    }
    // Ruling IO item 4: one river network. A journey with Ruling IM's switch plans,
    // splices its legs and measures its current on the drawn network.
    let world = &world.for_journey(plan.river_current_im);
    // Ruling CF item 4: every measurement below (stages, the resupply walk and
    // reach) reads the on-map points, so km agrees across them.
    let pts_on_map = world.on_map_points(pts);
    // Ruling EU item 3: accepted river legs are spliced into the route the
    // planner plans (`river_stretch::jp_apply_river_legs`); every measurement
    // below then reads the spliced route. No legs: the route as given, and
    // `jp_derive_stages` exactly (by control flow).
    // Ruling IM: a journey with the switch on measures its legs along the drawn river.
    let splice = (!plan.river_legs.is_empty())
        .then(|| river_stretch::jp_apply_river_legs_with(world, &pts_on_map, &plan.river_legs, plan.river_current_im));
    let legs_applied = splice.as_ref().is_some_and(|s| !s.applied.is_empty());
    let pts: &[(f64, f64)] = match &splice {
        Some(s) if legs_applied => &s.pts,
        _ => &pts_on_map,
    };
    // Ruling EU item 3 (verifier findings, 2026-11-13): with legs, the walked
    // route's stages with each leg cut in (`jp_derive_stages_spliced`), never a
    // fresh partition of the spliced route.
    let (mut stages, walked_stages) = match &splice {
        Some(s) if legs_applied => {
            let (st, walked) = jp_derive_stages_spliced(world, &pts_on_map, plan, s);
            (st, Some(walked))
        }
        _ => (jp_derive_stages(world, pts, plan), None),
    };
    if stages.is_empty() {
        return None;
    }
    // Ruling EU item 3: `stage_overrides` is keyed by the stage of the route as
    // walked (`JpDerivedStage::base`), so an accepted leg, which cuts stages and
    // inserts its own, never moves an override onto another stage. A leg's own
    // stages take none. With no legs `base` is `Some(i)` for stage `i`, so every
    // lookup below is the plain `stage_overrides.get(&i)` it always was.
    let ov_keys: Vec<Option<usize>> = stages.iter().map(|s| s.base).collect();
    let ov_at = |i: usize| ov_keys[i].and_then(|b| plan.stage_overrides.get(&b));
    // Per-stage routeCond/infra overrides apply directly to the derived stage
    // (they are already stage-local fields); every other override flows
    // through the effective per-stage plan below.
    for (i, s) in stages.iter_mut().enumerate() {
        let Some(ov) = ov_at(i) else {
            continue;
        };
        if let Some(rc) = &ov.route_cond {
            s.route_cond = rc.clone();
            // Ruling IM: a condition set by hand is costed as the hand set it
            // (the banded factor), never second-guessed by a measured current.
            s.current = None;
        }
        if let Some(inf) = &ov.infra {
            s.infra = inf.clone();
        }
    }

    // Ruling CD item 4 (`PLANNER_AUDIT_2026-10-11.md` Q4 finding 1): a sea
    // stage's condition is scored for the vessel that stage actually sails,
    // not the plan's shared vessel. `jp_derive_stages` (the reference's
    // `_jpDeriveStages(jn, plan)`) scores every sea stage with `plan.vessel`,
    // so a Keelboat plan whose Open Sea stage is sailed by a per-stage
    // override or by the auto-substituted Dhow below was scored as an oared
    // hull and ignored the wind. A deliberate departure from the reference
    // (DECISIONS.md 7p). Only an AUTO condition is re-derived: a plan-wide or
    // per-stage manual condition the user chose is never second-guessed.
    // `sea_auto[i]` is that test, mirroring `jp_derive_stages`' own choice
    // (manual wins only where `jp_route_cond_valid` accepts it) plus the
    // per-stage `route_cond` override applied just above.
    let plan_manual_cond = plan.route_cond.as_deref().filter(|v| !v.is_empty() && *v != "auto");
    let sea_auto: Vec<bool> = stages
        .iter()
        .enumerate()
        .map(|(i, s)| {
            s.cat == "sea"
                && plan_manual_cond.is_none_or(|m| !jp_route_cond_valid("sea", m))
                && ov_at(i).is_none_or(|o| o.route_cond.is_none())
        })
        .collect();
    let sea_cond_for = |s: &JpDerivedStage, vessel: &str| -> String {
        jp_sea_condition(pts, s.i0, s.i1, world.ocean_field, world.wind_field, vessel, world.gw, world.gh, world.world)
            .to_string()
    };
    // A per-stage vessel override is known before any calculation, so it is
    // applied here, where the season-drift pre-pass below sees it too.
    for (i, s) in stages.iter_mut().enumerate() {
        if !sea_auto[i] {
            continue;
        }
        let v = jp_effective_stage_plan(plan, ov_at(i)).vessel;
        if v != plan.vessel {
            let c = sea_cond_for(s, &v);
            s.route_cond = c.clone();
            s.derived_cond = Some(c);
        }
    }
    let jp_stages: Vec<JpStage> = stages
        .iter()
        .map(|s| s.to_stage(wildlife_forage_mod(s.mx, s.my)))
        .collect();
    // Ruling EU item 3: the hull each leg stage sails -- the leg's own, or, for a
    // leg with none, the recommended one over the built-in roster
    // (`river_stretch::jp_recommend`) on that leg's own stages. A leg stage's
    // vessel comes from its leg, never from an index-keyed stage override.
    let leg_vessel: Vec<Option<String>> = {
        let applied: &[river_stretch::JpRiverLeg] = splice.as_ref().map_or(&[], |s| &s.applied);
        let picked: Vec<Option<String>> = applied
            .iter()
            .enumerate()
            .map(|(l, leg)| {
                leg.vessel.clone().or_else(|| {
                    let legs: Vec<(JpStage, JpPlan)> = stages
                        .iter()
                        .enumerate()
                        .filter(|(_, s)| s.river_leg == Some(l))
                        .map(|(i, _)| (jp_stages[i].clone(), jp_effective_stage_plan(plan, ov_at(i))))
                        .collect();
                    let ranks = river_stretch::jp_rank_river_vessels(&legs, &river_stretch::jp_hulls_for(plan.hull_table_io), vessels);
                    river_stretch::jp_recommend(&ranks, plan.hull_table_io).map(|r| r.name.clone())
                })
            })
            .collect();
        stages.iter().map(|s| s.river_leg.and_then(|l| picked.get(l).cloned().flatten())).collect()
    };

    let calc = |st: &JpStage, cat: &str, eff: &JpPlan| -> Result<JpLegCalc, JpBlocked> {
        if cat == "land" {
            jp_calc_land_ex(st, eff, animals).map(|l| JpLegCalc::Land(Box::new(l)))
        } else {
            jp_calc_water_ex(st, eff, vessels).map(JpLegCalc::Water)
        }
    };

    // v1.52 season drift: a journey longer than a season does not stay in its
    // departure season. One pre-pass at the uniform-season durations gives
    // each stage the elapsed days at which its MIDPOINT falls -- the midpoint,
    // not the start, because a stage is one indivisible unit here and must be
    // assigned the season it spends most of its time in. Splitting long stages
    // at the boundary would be more exact, but stage indices are the key
    // `stage_overrides` is stored under, so re-segmenting would silently
    // reassign every per-stage override the user has set.
    let mut stage_mid_day: Option<Vec<f64>> = None;
    if plan.season_drift {
        let mut acc = 0.0;
        let mut mids = Vec::with_capacity(stages.len());
        for (i, st) in jp_stages.iter().enumerate() {
            let mut eff = jp_effective_stage_plan(plan, ov_at(i));
            if let Some(v) = &leg_vessel[i] {
                eff.vessel = v.clone();
            }
            let d = match calc(st, &stages[i].cat, &eff) {
                Ok(JpLegCalc::Land(l)) if l.days.is_finite() => l.days,
                Ok(JpLegCalc::Water(w)) if w.days.is_finite() => w.days,
                _ => 0.0,
            };
            mids.push(acc + d / 2.0);
            acc += d;
        }
        if acc > JP_SEASON_DAYS {
            stage_mid_day = Some(mids); // only worth doing if the trip crosses a season
        }
    }

    let mut results: Vec<JpLegResult> = Vec::with_capacity(stages.len());
    for (i, st) in jp_stages.iter().enumerate() {
        let ov = ov_at(i);
        let mut eff = jp_effective_stage_plan(plan, ov);
        // Ruling EU item 3: a leg stage sails its leg's hull.
        if let Some(v) = &leg_vessel[i] {
            eff.vessel = v.clone();
        }
        // An explicit per-stage season override always wins over the drift.
        if let Some(mids) = &stage_mid_day
            && ov.is_none_or(|o| o.season.is_none())
        {
            let drifted = jp_season_at(&plan.season, mids[i]);
            if drifted != eff.season {
                eff.season = drifted.to_string();
            }
        }
        let cat = stages[i].cat.clone();
        // Ruling IM (scope Q6): a measured current's label is re-banded for the
        // hull this stage is actually sailed by (a leg's own, a per-stage
        // override); the speed itself never depends on the label.
        let relabelled;
        let st = match stages[i].current.and_then(|c| jp_current_label(c.kmh, &eff.vessel, vessels, eff.hull_table_io)) {
            Some(l) if l != stages[i].route_cond => {
                stages[i].route_cond = l.to_string();
                stages[i].derived_cond = Some(l.to_string());
                relabelled = JpStage { route_cond: l.to_string(), ..st.clone() };
                &relabelled
            }
            _ => st,
        };
        let mut r = calc(st, &cat, &eff);
        // Graceful per-stage vessel fallback: if the INHERITED shared vessel
        // cannot make this one water stage and the user has not explicitly
        // chosen one for it, auto-substitute a terrain-appropriate ship for
        // just this stage instead of failing the whole journey. An explicit
        // per-stage override is never second-guessed. Land stages are
        // deliberately left alone -- their hard-block contract is a
        // well-understood "reroute or change transport" signal, and
        // auto-substituting it produced a larger party appearing to travel
        // FASTER once one stage silently swapped Baggage Train for Walking.
        // Ruling EU item 3: a leg's own hull is the user's choice, never swapped.
        let has_override = cat != "land"
            && (ov.is_some_and(|o| o.vessel.as_deref().is_some_and(|v| !v.is_empty()))
                || stages[i].river_leg.is_some_and(|l| {
                    splice.as_ref().and_then(|s| s.applied.get(l)).is_some_and(|leg| leg.vessel.is_some())
                }));
        if cat != "land" && r.is_err() && !has_override {
            let ws = WaterStage {
                cat: cat.clone(),
                terrain: st.terrain.clone(),
            };
            if let Some(sub) = jp_auto_stage_vessel(&ws) {
                let eff2 = JpPlan {
                    vessel: sub.to_string(),
                    ..eff.clone()
                };
                // Ruling CD item 4: the substitute is scored for its own rig
                // (see `sea_auto` above). Feasibility does not read the
                // condition, so the substitute chosen is the same as before;
                // only its speed band changes.
                let cond2 = (sea_auto[i] && sub != eff.vessel).then(|| sea_cond_for(&stages[i], sub));
                let st2 = match &cond2 {
                    Some(c) => JpStage { route_cond: c.clone(), ..st.clone() },
                    None => st.clone(),
                };
                if let Ok(w) = jp_calc_water_ex(&st2, &eff2, vessels) {
                    r = Ok(JpLegCalc::Water(w));
                    eff = eff2;
                    // The reported stage carries the condition it was costed on.
                    if let Some(c) = cond2 {
                        stages[i].route_cond = c.clone();
                        stages[i].derived_cond = Some(c);
                    }
                }
            }
        }
        results.push(JpLegResult {
            cat,
            km: st.km,
            calc: r,
            eff,
        });
    }

    let blocked_idx = results.iter().position(|r| r.calc.is_err());
    let km: f64 = stages.iter().map(|s| s.km).sum();
    let (mut days, mut ok_km) = (0.0f64, 0.0f64);
    for r in &results {
        if r.calc.is_ok() {
            days += r.days();
            ok_km += r.km;
        }
    }
    let avg_km_day = if days > 0.0 { ok_km / days } else { 0.0 };

    // Supply forecast: daily rates x per-stage days x Pandolf terrain/pace
    // factors, each stage under its OWN effective plan.
    let (mut food_kg, mut water_l, mut fodder_kg) = (0.0f64, 0.0f64, 0.0f64);
    for (i, r) in results.iter().enumerate() {
        if let Some(s) = jp_leg_supply(&stages[i].terrain, r) {
            food_kg += s.food_kg;
            // Added only where the leg consumes water at all, exactly as the
            // inline loop this was lifted out of did (`+= 0.0` would be
            // byte-identical anyway on a sum that starts at `+0.0`).
            if let Some(w) = s.water_l {
                water_l += w;
            }
            if let Some(f) = s.fodder_kg {
                fodder_kg += f;
            }
        }
    }

    // Hazards.
    let riv_x: u32 = stages.iter().map(|s| s.rx).sum();
    let pass_km: f64 = stages
        .iter()
        .filter(|s| s.terrain == "Mountain Pass" || s.terrain == "Mountain Trails")
        .map(|s| s.km)
        .sum();
    let desert_km: f64 = stages
        .iter()
        .filter(|s| s.cat == "land" && jp_biome(&s.biome).is_some_and(|b| b.desert_like))
        .map(|s| s.km)
        .sum();
    let mut bad_wx = 0.0;
    for s in &stages {
        if let Some(d) = jp_biome_weather(&s.biome, &plan.season) {
            bad_wx += s.km * ((d[2] + d[3] + d[4]) / 100.0); // Storm + Snow + Sandstorm
        }
    }
    let bad_wx_pct = if km > 0.0 { bad_wx / km * 100.0 } else { 0.0 };

    // Elevation profile + ascent/descent.
    let profile: Vec<f64> = pts
        .iter()
        .map(|&(x, y)| {
            let (xi, yi) = world.clamp_cell(x, y);
            ((world.field[yi * world.gw + xi] as f64 - world.sea_level) / (1.0 - world.sea_level))
                .max(0.0)
        })
        .collect();
    let ascent: f64 = stages.iter().map(|s| s.gain).sum();
    let descent: f64 = stages.iter().map(|s| s.loss).sum();
    let (mut hi_m, mut lo_m) = (0.0f64, f64::INFINITY);
    for h in &profile {
        let m = h * world.peak_m;
        if m > hi_m {
            hi_m = m;
        }
        if m < lo_m {
            lo_m = m;
        }
    }

    // Daily timeline: walk the stages, place camps at each day boundary.
    let camp_r2 = (world.gw as f64 / 60.0).max(5.0).powi(2);
    let mut timeline: Vec<JpTimelineDay> = Vec::new();
    let mut day_fracs: Vec<f64> = Vec::new();
    if blocked_idx.is_none() && days > 0.0 && days < JP_TIMELINE_MAX_DAYS {
        // `frac_used` tracks the fraction of the travel day consumed, so a
        // mid-day stage transition correctly re-scales the remaining hours by
        // the new stage's speed.
        let (mut day_no, mut frac_used, mut km_total) = (1i64, 0.0f64, 0.0f64);
        'outer: for (i, r) in results.iter().enumerate() {
            let st = &stages[i];
            let stage_daily = r.daily_km().max(1e-6);
            let mut remaining = st.km;
            while remaining > 1e-9 {
                let step = remaining.min(stage_daily * (1.0 - frac_used));
                remaining -= step;
                km_total += step;
                frac_used += step / stage_daily;
                if frac_used >= 1.0 - 1e-9 {
                    let stage_frac = 1.0 - remaining / st.km.max(1e-9);
                    let pi = (js_round(st.i0 as f64 + (st.i1 as f64 - st.i0 as f64) * stage_frac)
                        as i64)
                        .clamp(0, pts.len() as i64 - 1) as usize;
                    let (px, py) = pts[pi];
                    let mut camp: Option<&JpPlace> = None;
                    let mut cd = camp_r2;
                    for p in world.places {
                        let d = (p.x - px) * (p.x - px) + (p.y - py) * (p.y - py);
                        if d < cd {
                            cd = d;
                            camp = Some(p);
                        }
                    }
                    timeline.push(JpTimelineDay {
                        day: day_no,
                        km: km_total,
                        terrain: st.terrain.clone(),
                        biome: st.biome.clone(),
                        camp: camp.map(|p| {
                            if p.name.is_empty() {
                                "settlement".to_string()
                            } else {
                                p.name.clone()
                            }
                        }),
                    });
                    day_fracs.push(km_total / km);
                    day_no += 1;
                    frac_used = 0.0;
                    if day_no > JP_TIMELINE_MAX_ENTRIES {
                        break 'outer;
                    }
                }
            }
        }
    }

    let worst_land = results
        .iter()
        .enumerate()
        .filter(|(_, r)| r.cat == "land" && r.land().is_some_and(|l| l.cap.capacity > 0.0))
        .max_by(|a, b| {
            let (la, lb) = (
                a.1.land().expect("filtered").load_ratio,
                b.1.land().expect("filtered").load_ratio,
            );
            la.partial_cmp(&lb).unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|(i, _)| i);

    // v0.78 transport transfer/handling overhead -- additive; travel `days` is
    // unchanged by it.
    let transshipments = civ_transshipments(&stages);
    let transfer_overhead = civ_transfer_overhead(transshipments, None);
    let handling_days = transshipments as f64 * JP_TRANSSHIP_DAYS;

    // v1.44: the settlements this route threads through, computed ONCE here so
    // every reader sees the identical list.
    let stops: Vec<JpStop> = civ_passed_settlements(pts, world.places, world.gw, world.world)
        .into_iter()
        .map(|i| {
            let p = &world.places[i];
            let key = jp_stop_key(&p.name, &p.kind, p.x, p.y);
            let layover_days = layovers.get(&key).copied().unwrap_or(0).max(0);
            JpStop {
                key,
                name: p.name.clone(),
                kind: p.kind.clone(),
                x: p.x,
                y: p.y,
                layover_days,
            }
        })
        .collect();
    let layover_days: i64 = stops.iter().map(|s| s.layover_days).sum();

    let animal_paced = results.iter().any(|r| {
        r.land()
            .is_some_and(|l| l.cap.animal_food_daily > 0.0 || l.cap.draft_food_daily > 0.0)
    });
    let rest = jp_rest_days(days, plan.rest_cadence.as_deref(), animal_paced);
    let rest_days = if blocked_idx.is_some() {
        0
    } else {
        rest.rest_days
    };
    // Ruling BS: where the route needs the party to restock, and whether any
    // stretch is uncarriable. Accepted stops add their own calendar days, as
    // layovers do; a plan with none accepted adds nothing, so its total is
    // the pre-ruling sum exactly (the `+` is skipped, not `+ 0.0`).
    let resupply =
        jp_resupply_walk(world, pts, &stages, &results, &plan.party, &plan.accepted_resupply);
    // A fold from `+0.0`, not `.sum()`: an empty float `sum()` is `-0.0`,
    // which a UI prints as "-0".
    let resupply_stop_days: f64 = resupply
        .suggestions
        .iter()
        .filter(|s| s.accepted)
        .fold(0.0, |acc, s| acc + s.days);
    let total_days = if blocked_idx.is_some() || resupply.block.is_some() {
        None
    } else {
        let t = days + layover_days as f64 + rest_days as f64;
        Some(if resupply_stop_days > 0.0 { t + resupply_stop_days } else { t })
    };

    let resupply_stages: Vec<ResupplyReachStage> = results
        .iter()
        .map(|r| ResupplyReachStage {
            blocked: r.calc.is_err(),
            cat: r.cat.clone(),
            daily_km: r.daily_km(),
            supply_days: r.land().map_or(0, |l| l.supply_days),
        })
        .collect();
    let stop_pts: Vec<(f64, f64)> = stops.iter().map(|s| (s.x, s.y)).collect();
    let resupply_reach = jp_resupply_reach(
        pts,
        world.cell_km(),
        world.gw,
        &resupply_stages,
        &stop_pts,
        plan.carry_food,
    );

    let seasons_crossed: Vec<String> = if stage_mid_day.is_some() && days > 0.0 {
        let mut seen = std::collections::HashSet::new();
        results
            .iter()
            .map(|r| r.eff.season.clone())
            .filter(|s| seen.insert(s.clone()))
            .collect()
    } else {
        vec![plan.season.clone()]
    };

    let (route_pts, river_legs_applied, river_legs_dropped, river_legs_on_drawn) = match splice {
        Some(s) => (legs_applied.then(|| s.pts.clone()), s.applied, s.dropped, s.on_drawn),
        None => (None, Vec::new(), Vec::new(), Vec::new()),
    };
    Some(JpJourneyPlan {
        route_pts,
        river_legs_applied,
        river_legs_dropped,
        river_legs_on_drawn,
        walked_stages,
        has_desert: stages
            .iter()
            .any(|s| s.cat == "land" && jp_biome(&s.biome).is_some_and(|b| b.desert_like)),
        has_water: stages.iter().any(|s| s.cat != "land"),
        has_land: stages.iter().any(|s| s.cat == "land"),
        stages,
        results,
        km,
        days,
        avg_km_day,
        blocked_idx,
        food_kg,
        water_l,
        fodder_kg,
        riv_x,
        pass_km,
        desert_km,
        bad_wx_pct,
        profile,
        day_fracs,
        timeline,
        ascent,
        descent,
        hi_m,
        lo_m,
        worst_land,
        transshipments,
        transfer_overhead,
        handling_days,
        stops,
        layover_days,
        travel_days: days,
        rest_days,
        rest,
        total_days,
        seasons_crossed,
        season_drift: stage_mid_day.is_some(),
        resupply_reach,
        resupply_suggestions: resupply.suggestions,
        supply_block: resupply.block,
        resupply_stop_days,
    })
}

// ----------------------------------------------------------------------------
// Journey Planner milestone 6 -- verdict / reporting (v1.49's interpretive
// layer), plus the campaign-duration advisory milestone 5 deliberately left
// here because it is a verdict string rather than part of the roll-up.
//
// The reference's own framing (line 19420): the planner computes an
// extensively-calibrated physical model and then presents it as bare numbers.
// These are *pure readers* over the finished plan -- they add no modelling and
// no state, they only say out loud what the existing numbers already imply.
//
// `jp_fmt_kg` shipped with milestone 4 (both stage calculators format their
// overload/hold text with it) and is not re-ported here; `js_fixed`, which it
// carries, is what every string below rounds through.
// ----------------------------------------------------------------------------

/// `_jpVerdict`'s return (reference line 19433).
#[derive(Debug, Clone, PartialEq)]
pub struct JpVerdict {
    /// `"blocked"` / `"severe"` / `"strained"` / `"moderate"` / `"favourable"`.
    pub level: &'static str,
    pub label: &'static str,
    pub text: String,
    /// Every contributing signal, by name. A verdict that cannot say *why* it
    /// said that is worse than no verdict -- the user cannot otherwise tell a
    /// real problem from a threshold quirk.
    pub reasons: Vec<String>,
}

/// `_jpVerdict` (reference line 19433, v1.49): the overall read of a finished
/// plan. Every level is driven by a signal the plan already carries.
///
/// The reference's `!plan` guard has no Rust equivalent -- a `&JpJourneyPlan`
/// is always a plan -- and its `blockedMsg` is read back off the blocking
/// stage's own [`JpBlocked`] rather than duplicated onto the roll-up.
pub fn jp_verdict(plan: &JpJourneyPlan) -> JpVerdict {
    if let Some(bi) = plan.blocked_idx {
        let text = plan.results[bi]
            .blocked()
            .map(|b| b.reason.clone())
            .unwrap_or_else(|| {
                "A stage on this route cannot be travelled as configured.".to_string()
            });
        return JpVerdict {
            level: "blocked",
            label: "Impassable",
            text,
            reasons: Vec::new(),
        };
    }
    // Ruling BS: the one supply condition that still blocks -- a stretch
    // between two possible resupply points the party cannot carry.
    if let Some(b) = &plan.supply_block {
        return JpVerdict {
            level: "blocked",
            label: "Impassable",
            text: b.reason.clone(),
            reasons: Vec::new(),
        };
    }

    // `sev`: severity votes, 0 = fine, 3 = severe.
    let mut sev: Vec<u8> = Vec::new();
    let mut reasons: Vec<String> = Vec::new();
    let mut push = |w: u8, txt: String| {
        sev.push(w);
        reasons.push(txt);
    };

    // Load: the v1.48 solver's own capacity verdict for the worst land stage.
    if let Some(l) = plan.worst_land.and_then(|i| plan.results[i].land()) {
        let r = l.load_ratio;
        if r > 1.0 {
            push(
                3,
                format!(
                    "overloaded — the worst land stage carries {}% of capacity",
                    js_fixed(r * 100.0, 0)
                ),
            );
        } else if r > 0.85 {
            push(
                2,
                format!(
                    "heavily loaded ({}% of capacity on the worst stage)",
                    js_fixed(r * 100.0, 0)
                ),
            );
        }
        if l.cap.draft_shortfall > 0 {
            push(
                3,
                format!(
                    "{} draft animal(s) short for the vehicles taken",
                    l.cap.draft_shortfall
                ),
            );
        }
    }

    // Carrying feasibility (v1.31's per-stage assessment). v1.51: this used to
    // read "cannot be resupplied from settlements in reach" while `feasible` is
    // set solely by totalMass > capacity -- it named a constraint it did not
    // measure. It now says what it tests, and `cause` separates an overloaded
    // pack from a genuinely waterless stretch.
    let over_cap: Vec<&JpResupply> = plan
        .results
        .iter()
        .filter(|r| r.blocked().is_none())
        .filter_map(|r| match &r.calc {
            Ok(JpLegCalc::Land(l)) => l.resupply.as_ref(),
            Ok(JpLegCalc::Water(w)) => Some(&w.resupply),
            Err(_) => None,
        })
        .filter(|rs| !rs.feasible)
        .collect();
    let water_bound = over_cap
        .iter()
        .filter(|rs| rs.cause == Some("water"))
        .count();
    let load_bound = over_cap.len() - water_bound;
    if water_bound > 0 {
        push(
            3,
            format!(
                "{water_bound} stage(s) cross more waterless ground than any party could carry water for"
            ),
        );
    }
    if load_bound > 0 {
        push(
            3,
            format!("{load_bound} stage(s) need more supplies than the party can physically carry"),
        );
    }

    // Ruling BS: the stops the route needs and the user has not accepted.
    // This replaces v1.51's "the longest stretch with no settlement is N km
    // but the party can only carry M km" -- that compared the gap with a
    // requirement; `jp_resupply_walk` goes on to say where to restock, and a
    // gap nothing can bridge is a `supply_block` (handled above), not a vote.
    let pending: Vec<&JpResupplySuggestion> =
        plan.resupply_suggestions.iter().filter(|s| !s.accepted).collect();
    if let Some(first) = pending.first() {
        push(
            3,
            format!(
                "the carried supplies run out before the next settlement — {} suggested resupply stop(s) not yet accepted, the first at {} (km {})",
                pending.len(),
                first.name,
                js_fixed(first.at_km, 0)
            ),
        );
    }
    // v1.51: the requirement measured against the map ([`jp_resupply_reach`]) --
    // the real "settlements in reach" test, which until then did not exist.
    if let Some(rr) = &plan.resupply_reach {
        if rr.unmet {
            // Superseded by the walk above (Ruling BS): an unmet reach is
            // now either a pending suggestion or a supply block.
        } else if rr.carry_food && rr.shortfall > 0.75 {
            push(
                1,
                format!(
                    "supplies just reach between settlements ({} km gap vs {} km carried)",
                    js_fixed(rr.max_gap_km, 0),
                    js_fixed(rr.required_km, 0)
                ),
            );
        }
    }

    // A column long enough to lose real distance to its own passage.
    let worst_col = plan
        .results
        .iter()
        .filter(|r| r.cat == "land")
        .filter_map(|r| r.land())
        .min_by(|a, b| a.col_mod.total_cmp(&b.col_mod));
    if let Some(c) = worst_col
        && c.col_mod < 0.75
    {
        push(
            2,
            format!(
                "the column is {} km long — it loses {}% of each day to its own passage",
                js_fixed(c.col_km, 1),
                js_fixed((1.0 - c.col_mod) * 100.0, 0)
            ),
        );
    }

    // Environment: only counted when it is a real share of the route, not a
    // token kilometre.
    let km = plan.km.max(1.0);
    if plan.desert_km / km > 0.30 {
        push(
            2,
            format!(
                "{}% of the route crosses desert",
                js_fixed(plan.desert_km / km * 100.0, 0)
            ),
        );
    }
    if plan.pass_km / km > 0.30 {
        push(
            2,
            format!(
                "{}% of the route is mountain",
                js_fixed(plan.pass_km / km * 100.0, 0)
            ),
        );
    }
    if plan.bad_wx_pct >= 40.0 {
        push(
            2,
            format!(
                "{}% storm/snow odds for the season chosen",
                js_fixed(plan.bad_wx_pct, 0)
            ),
        );
    } else if plan.bad_wx_pct >= 22.0 {
        push(
            1,
            format!("{}% storm/snow odds", js_fixed(plan.bad_wx_pct, 0)),
        );
    }
    if plan.riv_x >= 6 {
        push(1, format!("{} river crossings", plan.riv_x));
    }
    // Duration is a risk multiplier in its own right (see [`jp_confidence`]).
    if plan.days > 60.0 {
        push(
            2,
            "a season-scale duration, where attrition dominates".to_string(),
        );
    } else if plan.days > 21.0 {
        push(
            1,
            "a multi-week duration, where small failures compound".to_string(),
        );
    }

    let worst = sev.iter().copied().max().unwrap_or(0);
    let load = sev.iter().filter(|&&v| v >= 2).count();
    let (level, label, text) = if worst >= 3 {
        (
            "severe",
            "Severe",
            "This journey is not viable as configured — at least one hard constraint is unmet. Fix the items below before trusting any figure above.",
        )
    } else if worst >= 2 && load >= 2 {
        (
            "strained",
            "Strained",
            "Workable but with little margin: several stressors stack on this route. Expect the optimistic end of the estimate to slip.",
        )
    } else if worst >= 2 {
        (
            "strained",
            "Strained",
            "Workable, but one factor is pressing hard enough to shape the trip. Plan around it.",
        )
    } else if worst >= 1 {
        (
            "moderate",
            "Moderate",
            "An ordinary journey of its kind — nothing here is unusual for the route and season.",
        )
    } else {
        (
            "favourable",
            "Favourable",
            "Well within the party’s means: light load, forgiving ground, and a season that co-operates.",
        )
    };
    JpVerdict {
        level,
        label,
        text: text.to_string(),
        reasons,
    }
}

/// `_jpConfidence`'s return (reference line 19498).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JpConfidence {
    pub lo_days: f64,
    pub hi_days: f64,
    pub lo: f64,
    pub hi: f64,
    pub note: &'static str,
}

/// `_jpConfidence` (reference line 19498): an honesty band on the day count,
/// and it says so -- deliberately *not* a simulated distribution.
///
/// The per-stage model is a best case (every day a travel day at the stage's
/// own pace, no sick animal, no washed-out ford, no waiting on weather), and
/// the historical logistics literature is consistent that this optimism *grows*
/// with duration (ACOUP's logistics series; the "tyranny of the wagon
/// equation"). So the band is asymmetric and widens with days: the downside is
/// always larger than the upside.
///
/// `None` on a blocked or non-finite journey -- there is nothing to band.
pub fn jp_confidence(plan: &JpJourneyPlan) -> Option<JpConfidence> {
    if plan.blocked_idx.is_some() || plan.supply_block.is_some() || !plan.days.is_finite() {
        return None;
    }
    let d = plan.days;
    let (lo, hi, note) = if d < 7.0 {
        (
            0.97,
            1.10,
            "Short trip — the per-stage figures should hold closely.",
        )
    } else if d < 14.0 {
        (
            0.95,
            1.18,
            "Over a week — minor attrition and rest days start to tell.",
        )
    } else if d < 21.0 {
        (
            0.93,
            1.28,
            "Multi-week — maintenance debt and organisational drag accumulate.",
        )
    } else if d < 60.0 {
        (
            0.90,
            1.42,
            "Campaign scale — small failures cascade; treat the low end as unlikely.",
        )
    } else {
        (
            0.85,
            1.60,
            "Season scale — historically these run well over plan; the figure above is the optimistic bound, not the expected outcome.",
        )
    };
    let base = plan.total_days.unwrap_or(d);
    Some(JpConfidence {
        lo_days: base * lo,
        hi_days: base * hi,
        lo,
        hi,
        note,
    })
}

/// `_jpPackRange`'s return (reference line 19518).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JpPackRange {
    pub key: &'static str,
    pub label: &'static str,
    /// Grazing covers all fodder, so no ceiling exists: `max_days` is infinite
    /// and `ratio` is therefore 0. The reference omits `supplyDays`/`ratio`
    /// entirely on this branch; computing them uniformly gives the same
    /// answers rather than a second shape to destructure.
    pub unlimited: bool,
    pub max_days: f64,
    pub fodder_frac: f64,
    pub supply_days: i64,
    pub ratio: f64,
}

/// `_jpPackRange` (reference line 19518): the wagon-equation ceiling, stated
/// *before* the user configures their way past it (v1.48 only caught it after
/// the fact). A pack animal carries its own fodder, so with no grazing there is
/// a hard duration past which its whole capacity is its own food and it can
/// carry nothing else.
///
/// Mirrors exactly the inputs [`jp_auto_pick_transport`]'s `fodder_infeasible`
/// guard tests, so the number shown here *is* the threshold that guard fires at
/// -- one source of truth, not a second estimate of the same thing.
///
/// The reference reads `plan.plan` and `plan.hasDesert` off the finished
/// journey; [`JpJourneyPlan`] deliberately does not carry the party plan back
/// out (the caller already owns it), so both are parameters here. `None` when
/// no pack animal is in use.
pub fn jp_pack_range(plan: &JpPlan, has_desert: bool) -> Option<JpPackRange> {
    // The reference's own `['donkey','mule','camel','horse'].find(...)`: first
    // species present in key order, not the largest contingent.
    let key = [
        ("donkey", plan.party.donkey),
        ("mule", plan.party.mule),
        ("camel", plan.party.camel),
        ("horse", plan.party.horse),
    ]
    .into_iter()
    .find(|(_, c)| *c > 0)
    .map(|(k, _)| k)?;
    let a = jp_animal_stats(key)?;
    let (_, fodder_frac) = jp_grazing(&plan.grazing);
    let supply_days = plan.supply_days.max(1);
    if fodder_frac <= 0.0 {
        return Some(JpPackRange {
            key,
            label: a.label,
            unlimited: true,
            max_days: f64::INFINITY,
            fodder_frac,
            supply_days,
            ratio: 0.0,
        });
    }
    let dm_food = if has_desert {
        jp_desert_animal_mod(key).0
    } else {
        1.0
    };
    let per_day = a.food_kg_day * dm_food * fodder_frac;
    if per_day <= 0.0 {
        return None;
    }
    let max_days = a.cap_kg / per_day;
    Some(JpPackRange {
        key,
        label: a.label,
        unlimited: false,
        max_days,
        fodder_frac,
        supply_days,
        ratio: supply_days as f64 / max_days,
    })
}

/// `jpFmtDays` (reference line 17606): a duration as a human-readable string.
/// `null` in the reference and any non-finite value here both give `"—"`.
/// Rounds through [`js_fixed`], not Rust's `{:.N}` -- JS `toFixed` breaks a tie
/// away from zero where Rust breaks it to even.
pub fn jp_fmt_days(d: f64) -> String {
    if !d.is_finite() {
        return "—".to_string();
    }
    if d < 1.0 {
        return format!("{} h", ((d * 24.0 + 0.5).floor()).max(1.0));
    }
    if d < 60.0 {
        return format!("{} days", js_fixed(d, 1));
    }
    format!("{} months", js_fixed(d / 30.0, 1))
}

/// The campaign-duration advisory on `_jpPlan`'s return (reference line 19385,
/// a port of V1.915's `assessCampaignRisk` tiers). It is a *verdict string*, so
/// it belongs to this milestone rather than to the roll-up milestone 5 built --
/// [`JpJourneyPlan`] carries the day count, not the caption.
pub fn jp_risk(days: f64) -> Option<&'static str> {
    if days <= 10.0 {
        None
    } else if days <= 30.0 {
        Some("Long journey — schedule rest days; minor attrition expected.")
    } else if days <= 90.0 {
        Some("Extended campaign — significant fatigue/attrition risk; plan resupply depots.")
    } else {
        Some(
            "Season-scale expedition — attrition, weather windows and supply lines dominate planning.",
        )
    }
}

// ----------------------------------------------------------------------------
// Journey Planner milestone 2 (remainder) -- the two functions milestone 5's
// plan/stage derivation unblocked.
//
// `jp_auto_pick_vessel` shipped with milestone 5 (`_jpEnsurePlan` calls it on
// first plan creation) and `_jp_best_land_transport_for_stage` with milestone 4;
// these are the last two.
//
// Both reference functions build HTML hint strings. Those are presentation and
// belong to Godot (`ARCHITECTURE.md`); what ports is the structured decision,
// and every value the hints print is a field on the returns below.
// ----------------------------------------------------------------------------

/// `jpAutoPickTransport`'s decision (reference line 17814). The reference
/// returns `{ok, hint, warn, promoted}` for the UI; this is the same decision
/// without the HTML.
#[derive(Debug, Clone, PartialEq)]
pub enum JpAutoTransport {
    /// `{ok:false}` -- the route has no land stages, so there is nothing to
    /// auto-pick.
    NoLandStages,
    /// `{ok:false}` -- auto-pick applies to Walking / Mounted Rider / Baggage
    /// Train; a water leg picks its vessel through [`jp_auto_pick_vessel`].
    NotALandMode,
    /// Walking, and the load fits within porter capacity: every animal and
    /// vehicle is cleared.
    Walking { total_need: f64, porter_cap: f64 },
    /// Walking, over porter capacity, with auto-promote off (the reference's
    /// `warn:true`). Animals and vehicles are still cleared -- the party
    /// genuinely cannot carry this, and pretending otherwise by inventing a
    /// pack train the user did not ask for is what `auto_promote` is for.
    WalkingOverloaded { total_need: f64, porter_cap: f64 },
    /// Mounted Rider: only the mount species is chosen.
    Mount { pick: SpeciesPick },
    /// Baggage Train, directly or auto-promoted from an overloaded Walking.
    BaggageTrain {
        pick: SpeciesPick,
        count: i64,
        carts: i64,
        wagons: i64,
        promoted: bool,
        /// v1.48 (owner report: "250 kg of cargo now necessitates roughly 213
        /// mules"). `count` feeds back into its *own* fodder cost -- a
        /// fixed-point iteration with **no solution** once one animal's
        /// capacity can no longer cover its own fodder for the whole trip
        /// (`animal_food × supply_days × fodder_frac >= cap`: a 110 kg mule
        /// eating 5 kg/day breaks even at 22 days with zero grazing). Past that
        /// point every animal *added* makes the shortfall worse, so the
        /// divergence is detected analytically up front rather than by watching
        /// the loop fail, and `count` is then an honest floor (cargo +
        /// supplies alone), not an answer.
        fodder_infeasible: bool,
    },
}

/// `jpAutoPickTransport` (reference line 17814): pick the transport / animal /
/// vehicle mix for the whole plan against the derived route, mutating `plan`
/// exactly as the reference mutates `jn.plan`.
///
/// The reference opens with `_jpEnsurePlan(jn)`; here the caller already holds
/// a [`JpPlan`], which is what that call returns for any journey that has one.
pub fn jp_auto_pick_transport(
    world: &JpWorld,
    pts: &[(f64, f64)],
    plan: &mut JpPlan,
) -> JpAutoTransport {
    let stages = jp_derive_stages(world, pts, plan);
    let land: Vec<&JpDerivedStage> = stages.iter().filter(|s| s.cat == "land").collect();
    if land.is_empty() {
        return JpAutoTransport::NoLandStages;
    }
    if plan.transport != "Walking"
        && plan.transport != "Mounted Rider"
        && plan.transport != "Baggage Train"
    {
        return JpAutoTransport::NotALandMode;
    }

    let people = plan.party.group_size.max(1) as f64;
    let cargo = plan.party.cargo_kg.max(0.0);
    let supply_days = plan.supply_days.max(1);
    let (_, fodder_frac) = jp_grazing(&plan.grazing);
    // The longest land stretch stands in for "the route" wherever a single
    // biome/terrain is needed (V1.915's one-stage-one-terrain model).
    let dominant = land
        .iter()
        .skip(1)
        .fold(land[0], |a, b| if b.km > a.km { b } else { a });
    let biome_key = dominant.biome.clone();
    let desert_like = jp_biome(&biome_key).is_some_and(|b| b.desert_like);

    let clear = |p: &mut JpPlan| {
        p.party.donkey = 0;
        p.party.mule = 0;
        p.party.camel = 0;
        p.party.horse = 0;
        p.party.carts = 0;
        p.party.wagons = 0;
        p.party.travois = 0;
        p.party.sleds = 0;
    };

    let mut promoted = false;
    if plan.transport == "Walking" {
        let carry_days = jp_human_water_carry_days(&biome_key, supply_days);
        let rate = jp_human_water_rate(&biome_key);
        let supply_mass = people * JP_HUMAN_FOOD * supply_days as f64 + people * rate * carry_days;
        let total_need = cargo + supply_mass;
        let porter_cap = people * JP_HUMAN_PORTER;
        if total_need <= porter_cap {
            clear(plan);
            return JpAutoTransport::Walking {
                total_need,
                porter_cap,
            };
        }
        if !plan.auto_promote {
            clear(plan);
            return JpAutoTransport::WalkingOverloaded {
                total_need,
                porter_cap,
            };
        }
        // Auto-promote: fall through to the Baggage Train picker below.
        plan.transport = "Baggage Train".to_string();
        promoted = true;
    }

    let land_stages: Vec<LandStage> = land
        .iter()
        .map(|s| LandStage {
            terrain: s.terrain.clone(),
            biome_key: s.biome.clone(),
            km: s.km,
        })
        .collect();
    let pick = jp_pick_species_for_route(&land_stages);

    if plan.transport == "Mounted Rider" {
        plan.mount_animal = Some(pick.key.to_string());
        return JpAutoTransport::Mount { pick };
    }

    // Baggage Train (direct, or promoted from an overloaded Walking).
    let a = jp_animal_stats(pick.key).expect("JP_ANIMAL_KEYS are all real keys");
    let human_water_carry_days = jp_human_water_carry_days(&biome_key, supply_days);
    let animal_water_carry_days = jp_animal_water_carry_days(&biome_key, supply_days);
    let human_water_rate = jp_human_water_rate(&biome_key);
    let human_food = people * JP_HUMAN_FOOD * supply_days as f64;
    let human_water = people * human_water_rate * human_water_carry_days;
    let (dm_food, dm_water) = if desert_like {
        jp_desert_animal_mod(pick.key)
    } else {
        (1.0, 1.0)
    };
    let animal_food = a.food_kg_day * dm_food;
    let animal_water = a.water_l_day * dm_water;
    let human_carry = people * JP_HUMAN_PORTER;

    let per_animal_fodder = animal_food * supply_days as f64 * fodder_frac;
    let fodder_infeasible = fodder_frac > 0.0 && per_animal_fodder >= a.cap_kg;

    let mut count =
        (((cargo + human_food + human_water - human_carry) / (a.cap_kg * 0.7).max(50.0)).ceil()
            as i64)
            .max(1);
    if !fodder_infeasible {
        for _ in 0..6 {
            let fodder = count as f64 * animal_food * supply_days as f64 * fodder_frac;
            let animal_water_t = count as f64 * animal_water * animal_water_carry_days;
            let total_need = cargo + human_food + human_water + fodder + animal_water_t;
            let needed = (total_need - human_carry).max(0.0);
            let next = ((needed / a.cap_kg).ceil() as i64).max(1);
            if next == count {
                break;
            }
            count = next;
        }
    }

    // Carts/wagons only if EVERY land stage still allows wheels -- a single
    // wheel-blocked stretch (a forest path, a ford) would strand a wagon
    // mid-journey.
    let wheels_ok = land.iter().all(|s| jp_can_use_wheels(&s.terrain));
    let (mut wagons, mut carts) = (0i64, 0i64);
    if wheels_ok {
        if cargo >= 1200.0 && plan.party.group_size >= 8 {
            wagons = ((cargo / 2000.0).ceil() as i64).max(1);
        } else if cargo >= 400.0 && plan.party.group_size >= 4 {
            carts = ((cargo / 1500.0).ceil() as i64).max(1);
        }
        let draft_need = wagons * JP_WAGON_DRAFT + carts * JP_CART_DRAFT;
        if draft_need > 0 {
            let cargo_leftover =
                (cargo - (wagons as f64 * JP_WAGON_CAP + carts as f64 * JP_CART_CAP)).max(0.0);
            let total_need2 = cargo_leftover + human_food + human_water;
            let mut c2 =
                ((((total_need2 - human_carry) / (a.cap_kg * 0.7).max(50.0)).ceil()) as i64).max(1);
            if !fodder_infeasible {
                for _ in 0..4 {
                    let fodder =
                        (c2 + draft_need) as f64 * animal_food * supply_days as f64 * fodder_frac;
                    let water = (c2 + draft_need) as f64 * animal_water * animal_water_carry_days;
                    let need = (cargo_leftover + human_food + human_water + fodder + water
                        - human_carry)
                        .max(0.0);
                    let next = ((need / a.cap_kg).ceil() as i64).max(1);
                    if next == c2 {
                        break;
                    }
                    c2 = next;
                }
            }
            count = c2;
        }
    }

    plan.party.donkey = if pick.key == "donkey" { count } else { 0 };
    plan.party.mule = if pick.key == "mule" { count } else { 0 };
    plan.party.camel = if pick.key == "camel" { count } else { 0 };
    plan.party.horse = if pick.key == "horse" { count } else { 0 };
    plan.party.carts = carts;
    plan.party.wagons = wagons;
    plan.party.travois = 0;
    plan.party.sleds = 0;
    JpAutoTransport::BaggageTrain {
        pick,
        count,
        carts,
        wagons,
        promoted,
        fodder_infeasible,
    }
}

/// `_jpBestPackageForStage`'s return (reference line 18080).
#[derive(Debug, Clone, PartialEq)]
pub struct JpPackageFix {
    /// The species this stage's own terrain/biome rewards, when it differs from
    /// the one the party is carrying.
    pub species_fix: Option<&'static str>,
    /// `"travois"` or `"carts"` -- deliberately narrow (see
    /// [`jp_best_package_for_stage`]).
    pub vehicle_fix: Option<&'static str>,
    pub best_species: AnimalPick,
    pub cur_species: Option<&'static str>,
    /// `"wagons"` / `"carts"` / `"travois"` / `"sleds"`, in the reference's own
    /// precedence order.
    pub cur_vehicle: Option<&'static str>,
    /// The plan the suggestion would produce, ready to be applied into the same
    /// `stage_overrides` map the manual per-stage picker writes.
    pub candidate: JpPlan,
}

/// `_jpBestPackageForStage` (reference line 18080, v1.66): the species+vehicle
/// twin of [`jp_best_land_transport_for_stage`] -- same "measure, never
/// silently apply" contract, testing which *species* and *vehicle* this one
/// stage's terrain/biome rewards.
///
/// Species comes from [`jp_best_animal_for_context`], the same primitive
/// [`jp_pick_species_for_route`] uses per stage internally, so a verdict here
/// can never disagree with the route-wide auto-picker's own scoring. The
/// vehicle recommendation is deliberately narrow: travois only when the current
/// wheeled vehicle cannot legally cross this terrain, cart only when the party
/// is on travois and wheels are viable again. It never decides whether a
/// vehicle should exist at all or sizes one from cargo -- that stays
/// [`jp_auto_pick_transport`]'s job for the whole route.
///
/// `None` when there is nothing to suggest, which includes every non-land stage
/// and every party that is not a Baggage Train with pack animals.
pub fn jp_best_package_for_stage(st: &JpStage, eff: &JpPlan) -> Option<JpPackageFix> {
    if st.cat != "land" || eff.transport != "Baggage Train" {
        return None;
    }
    let counts = [
        ("donkey", eff.party.donkey),
        ("mule", eff.party.mule),
        ("camel", eff.party.camel),
        ("horse", eff.party.horse),
    ];
    let pack_animals: i64 = counts.iter().map(|(_, c)| *c).sum();
    if pack_animals <= 0 {
        return None;
    }
    let cur_species = counts.iter().find(|(_, c)| *c > 0).map(|(k, _)| *k);
    let best = jp_best_animal_for_context(&st.terrain, &st.biome);
    let wheels_ok = jp_can_use_wheels(&st.terrain);
    let cur_vehicle = if eff.party.wagons > 0 {
        Some("wagons")
    } else if eff.party.carts > 0 {
        Some("carts")
    } else if eff.party.travois > 0 {
        Some("travois")
    } else if eff.party.sleds > 0 {
        Some("sleds")
    } else {
        None
    };
    let wheeled = matches!(cur_vehicle, Some("carts") | Some("wagons"));
    let vehicle_fix = if !wheels_ok && wheeled {
        Some("travois")
    } else if wheels_ok && cur_vehicle == Some("travois") && st.terrain != "Snow / Ice" {
        Some("carts")
    } else {
        None
    };
    let species_fix = (Some(best.key) != cur_species).then_some(best.key);
    if species_fix.is_none() && vehicle_fix.is_none() {
        return None;
    }
    let mut candidate = eff.clone();
    if let Some(k) = species_fix {
        candidate.party.donkey = if k == "donkey" { pack_animals } else { 0 };
        candidate.party.mule = if k == "mule" { pack_animals } else { 0 };
        candidate.party.camel = if k == "camel" { pack_animals } else { 0 };
        candidate.party.horse = if k == "horse" { pack_animals } else { 0 };
    }
    if let Some(v) = vehicle_fix {
        let v_total = eff.party.vehicles().max(1);
        candidate.party.carts = 0;
        candidate.party.wagons = 0;
        candidate.party.travois = 0;
        candidate.party.sleds = 0;
        match v {
            "travois" => candidate.party.travois = v_total,
            _ => candidate.party.carts = v_total,
        }
    }
    Some(JpPackageFix {
        species_fix,
        vehicle_fix,
        best_species: best,
        cur_species,
        cur_vehicle,
        candidate,
    })
}

/// The margin a per-stage swap has to beat before it is worth making:
/// **+10%** daily km, the reference's own advisory gate (line 20040,
/// `(bestT.dailyKm/r.dailyKm-1)>0.10`), *"so a 1% numerical wobble never nags
/// the user"*. Kept identical when the swap is applied rather than merely
/// shown -- the reason for the gate is the same either way, and a party that
/// re-tacks its whole train for a 2% gain is not modelling anything real.
pub const JP_STAGE_PICK_MARGIN: f64 = 0.10;

/// Whether `plan`'s party could actually *travel* one stage as `mode`, with
/// the animals it already owns.
///
/// **This port's own rule, and it has to exist.** `jp_calc_land` deliberately
/// does not ask: `jp_capacity_ex`'s v1.83 branch conjures `group_size - declared`
/// mounts for a Mounted Rider party, because in the reference a human typed
/// "Mounted Rider" into the form and that *is* the declaration. An auto-picker
/// has no such declaration behind it, so without this gate
/// [`jp_auto_stage_picks`] would "discover" that a twelve-person, 900 kg
/// merchant caravan travels 39% faster as riders -- by silently issuing it ten
/// horses it does not have and leaving the cargo on the road. That was the
/// first thing this function's own test caught.
///
/// * `Walking` -- only with **no** animals and **no** vehicles. Walking is
///   `jp_auto_pick_transport`'s own name for "the party carries its own load",
///   and that picker zeroes every animal and vehicle when it chooses it. It is
///   4.0 km/h against a Baggage Train's 2.6, so without this half of the gate
///   the picker finds a free 42% on every road stage by declaring a
///   twelve-person train with eight mules and two carts to be "walking" --
///   measured on a real route before this line existed. A cart does not go on
///   anybody's back.
/// * `Mounted Rider` -- only with at least one declared mount per traveller,
///   of the species [`JpPlan::resolve_mount`] would use.
/// * `Baggage Train` -- only with at least one declared pack animal.
pub fn jp_stage_mode_available(mode: &str, plan: &JpPlan) -> bool {
    match mode {
        "Walking" => {
            plan.party.donkey + plan.party.mule + plan.party.camel + plan.party.horse == 0
                && plan.party.vehicles() == 0
        }
        "Mounted Rider" => {
            let mk = plan.resolve_mount();
            let owned = match mk {
                "donkey" => plan.party.donkey,
                "mule" => plan.party.mule,
                "camel" => plan.party.camel,
                _ => plan.party.horse,
            };
            owned >= plan.party.group_size.max(1)
        }
        "Baggage Train" => {
            plan.party.donkey + plan.party.mule + plan.party.camel + plan.party.horse > 0
        }
        // Not a land mode at all -- `jp_best_land_transport_for_stage` only
        // ever offers the three above, so this is unreachable in practice and
        // refusing is the safe answer if that ever changes.
        _ => false,
    }
}

/// One stage's auto-pick, as [`jp_auto_stage_picks`] produces it.
#[derive(Debug, Clone, PartialEq)]
pub struct JpStagePick {
    /// Index into the journey's own `stages`/`results`.
    pub stage: usize,
    pub terrain: String,
    pub biome: String,
    pub daily_km_before: f64,
    pub daily_km_after: f64,
    /// Fractional improvement, e.g. `0.23` for +23%. Always above
    /// [`JP_STAGE_PICK_MARGIN`], or the pick would not have been emitted --
    /// **unless `unblocks`**, where there is no baseline to take a percentage
    /// of and this is `0.0`.
    pub gain: f64,
    /// This stage was **blocked** before the pick and is passable after it.
    /// The margin does not apply to such a pick: going from "cannot cross" to
    /// "can cross" is not a percentage.
    pub unblocks: bool,
    /// The land mode to switch this stage to, when that is part of the pick.
    pub transport: Option<&'static str>,
    /// The pack species to switch to, when that is part of the pick.
    pub species: Option<&'static str>,
    /// `"travois"` or `"carts"`, when a vehicle swap is part of the pick.
    pub vehicle: Option<&'static str>,
    /// Why, in the vocabulary the party form uses -- `jp_best_animal_for_
    /// context`'s own reason for a species swap, else the terrain that forced
    /// a vehicle or mode change.
    pub reason: String,
}

impl JpStagePick {
    /// The pick as the per-stage override map's own value, ready to merge into
    /// [`JpPlan::stage_overrides`].
    pub fn to_override(&self, eff: &JpPlan) -> JpStageOverride {
        let mut ov = JpStageOverride { transport: self.transport.map(str::to_string), ..Default::default() };
        if let Some(sp) = self.species {
            let pack = eff.party.donkey + eff.party.mule + eff.party.camel + eff.party.horse;
            ov.donkey = Some(if sp == "donkey" { pack } else { 0 });
            ov.mule = Some(if sp == "mule" { pack } else { 0 });
            ov.camel = Some(if sp == "camel" { pack } else { 0 });
            ov.horse = Some(if sp == "horse" { pack } else { 0 });
        }
        if let Some(v) = self.vehicle {
            let total = eff.party.vehicles().max(1);
            ov.carts = Some(if v == "carts" { total } else { 0 });
            ov.wagons = Some(0);
            ov.travois = Some(if v == "travois" { total } else { 0 });
            ov.sleds = Some(0);
        }
        ov
    }
}

/// Per-stage auto-pick: for every land stage of an already-planned journey,
/// the best *available* combination of pack species, vehicle and land mode for
/// **that stage's own ground**, measured rather than assumed.
///
/// **A deliberate divergence from `Cartalith Gen1 v2.10.html`,
/// owner-requested 2026-08-26** ("per stage should auto pick either according
/// to terrain or animals/carriage... it should always pick from technically
/// best and available per stage, and scale to group and cargo size"), recorded
/// in `DECISIONS.md` §7j. The reference computes exactly these two
/// suggestions in `_jpRenderResults` (lines 20039/20044) and its contract is
/// *"measure, never silently apply"* -- it renders "⚡ faster mode available"
/// and leaves the swap to the user. This applies them, behind an explicit
/// opt-in the caller has to ask for, and keeps the reference's own +10%
/// margin so the result is a decision a traveller would actually make.
///
/// **Scaling to group and cargo is inherited, not re-implemented.** Every
/// candidate is measured through `jp_calc_land` against the stage's own
/// *effective* plan, which already carries `group_size`, `cargo_kg`,
/// `supply_days` and the party's animal counts -- so a twelve-person caravan
/// and a lone courier get different answers from the same terrain without this
/// function knowing anything about either. Animal *counts* are preserved, not
/// resized: sizing a train from cargo is `jp_auto_pick_transport`'s job for the
/// whole route, and the reference is explicit that the per-stage picker
/// "never decides whether a vehicle should exist at all or sizes one from
/// cargo".
///
/// Order within a stage is package first, then mode measured *against the
/// re-packed party* -- the two axes interact (a camel that unlocks a terrain
/// can change which mode is fastest on it), so measuring them independently
/// and adding the gains would overcount.
///
/// Water stages are skipped: `jp_plan_full` already auto-substitutes a vessel
/// on an infeasible water leg (`jp_auto_stage_vessel`), and a speed-only nudge
/// on top of that would double up with a mechanism that already exists -- the
/// reference's own reason for gating its advisories to land.
///
/// Blocked stages are skipped too. A blocked stage has no `daily_km` to
/// improve on, and its own quick-fixes (`jp_verdict`'s `fix`) are a different,
/// user-facing mechanism.
pub fn jp_auto_stage_picks(
    journey: &JpJourneyPlan,
    wildlife_forage_mod: &dyn Fn(f64, f64) -> f64,
) -> Vec<JpStagePick> {
    let mut picks = Vec::new();
    for (i, r) in journey.results.iter().enumerate() {
        if r.cat != "land" {
            continue;
        }
        // A land stage the party cannot cross at all is not skipped -- it is
        // the single most valuable place to act. `_jpBestPackageForStage`
        // exists precisely to propose travois where wheels are illegal, which
        // is the owner's own v1.66 scenario, and that stage reports *blocked*,
        // not slow. There is simply no baseline to take a percentage of, so
        // the margin does not apply and `unblocks` says why.
        let (before, blocked) = match &r.calc {
            Ok(JpLegCalc::Land(cur)) if cur.daily_km > 0.0 => (cur.daily_km, false),
            Ok(_) => continue,
            Err(_) => (0.0, true),
        };
        let Some(ds) = journey.stages.get(i) else { continue };
        // Per stage, at that stage's own midpoint -- the same shape
        // `jp_plan_full` takes. It was a single `f64` for the whole journey
        // until 2026-08-26, which meant every candidate was ranked against a
        // forage figure that belonged to no stage in particular; `JpDerivedStage`
        // has carried `mx`/`my` since milestone 5, so there was never a reason
        // for the scalar beyond the wildlife layer having no caller yet.
        let st = ds.to_stage(wildlife_forage_mod(ds.mx, ds.my));

        // 1. Species / vehicle, on this stage's own terrain and biome.
        let mut cand = r.eff.clone();
        let (mut species, mut vehicle, mut reason) = (None, None, String::new());
        if let Some(fix) = jp_best_package_for_stage(&st, &r.eff)
            && let Ok(pr) = jp_calc_land(&st, &fix.candidate)
            && pr.daily_km > before
        {
            cand = fix.candidate.clone();
            species = fix.species_fix;
            vehicle = fix.vehicle_fix;
            reason = fix.best_species.reason.clone();
        }

        // 2. Land mode, measured against the party as step 1 left it.
        //
        // `jp_best_land_transport_for_stage` is the reference's own function
        // and stays exactly as ported -- it measures all three modes. The
        // availability gate is applied HERE, on its answer, because the
        // reference only ever displayed that answer.
        let mut transport = None;
        let cur_km = jp_calc_land(&st, &cand).map(|c| c.daily_km).unwrap_or(0.0);
        if let Some((mode, km)) = jp_best_land_transport_for_stage(&st, &cand)
            && mode != cand.transport
            && km > cur_km
            && jp_stage_mode_available(mode, &cand)
        {
            transport = Some(mode);
            cand.transport = mode.to_string();
        }

        if transport.is_none() && species.is_none() && vehicle.is_none() {
            continue;
        }
        let Ok(after) = jp_calc_land(&st, &cand) else { continue };
        #[allow(clippy::neg_cmp_op_on_partial_ord)]
        if !(after.daily_km > 0.0) {
            continue;
        }
        let gain = if blocked { 0.0 } else { after.daily_km / before - 1.0 };
        if !blocked && gain <= JP_STAGE_PICK_MARGIN {
            continue;
        }
        if reason.is_empty() {
            reason = if vehicle.is_some() {
                format!("{} does not take wheels", st.terrain)
            } else {
                format!("faster over {}", st.terrain)
            };
        }
        picks.push(JpStagePick {
            stage: i,
            terrain: ds.terrain.clone(),
            biome: ds.biome.clone(),
            daily_km_before: before,
            daily_km_after: after.daily_km,
            gain,
            transport,
            species,
            vehicle,
            unblocks: blocked,
            reason,
        });
    }
    picks
}

/// Unit tests for the whole crate root: the economy and culture helpers, the water
/// and biome rasters, continents, roads, territory, the journey planner (`jp_*`)
/// and the suitability model. Each test states what it protects in its first
/// line; a fixture that is not a `#[test]` says what it builds.
#[cfg(test)]
mod tests;

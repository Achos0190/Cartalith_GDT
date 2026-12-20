//! Milestone 1 of `TIMELINE_SCOPE.md` -- the shared prerequisites the
//! collapse/recovery stepper (milestones 2-5) and the v0.82 static
//! `_civApplyRecovery` pass both need before either can be built: the
//! `_civSettlementPopulation` dependency chain (reference lines
//! ~23320-23512), the shared tier tables (reference lines 24614-24618), and
//! a stable per-object id playing `tid`'s role (reference lines 20564-20574,
//! `_civAssignTid`/`_civResyncNextTid`).
//!
//! ## Decisions recorded here (also in `cartalith-native/docs/CHANGELOG.md`,
//! per this repo's working discipline -- a design choice logged once, not
//! scattered)
//!
//! - **Metropolis tier** (**cap lifted 2026-08-20**): milestone 1 originally
//!   capped the ported `_CIV_TIER_ORDER`/`_CIV_TIER_FLOOR` table at
//!   [`SettlementKind::Capital`], on the explicit condition that it would be
//!   revisited once `_civSelectMetropolises` -- the promotion pass that
//!   produces the tier -- was itself ported. That condition has now fired
//!   (owner decision, 2026-08-20): `SettlementKind::Metropolis` exists,
//!   [`civ_select_metropolises`](crate::civ_select_metropolises) produces
//!   it, and both tables carry the reference's own six entries
//!   (`metropolis` floor 150000, highest in `CIV_TIER_ORDER`). A population
//!   >= 150000 that read "capital" here before now reads "metropolis",
//!   matching the reference exactly; every golden expectation that changed
//!   as a result was re-extracted from the reference, not hand-edited.
//! - **`_civApplyRecovery`** (**ported 2026-08-20**): milestone 1 deferred
//!   it and shipped only its shared [`RecoveryPhase`]
//!   (`_CIV_RECOVERY_FRAC`/`_CIV_RECOVERY_NAME`) tables. The function itself
//!   now lives in this module as [`civ_apply_recovery`], with the same
//!   owner decision behind it.
//! - **Stable id (`tid`)**: the reference's `_civAssignTid` is lazy -- an
//!   object's `tid` is only ever assigned the first time something touches
//!   it (empirically, `civSnapshotSave`, milestone 4's territory). This
//!   port assigns eagerly instead, right at settlement-placement/road-
//!   generation time (`compute_civilisation`, `cartalith-godot/src/lib.rs`)
//!   and at every later manual-insertion point
//!   (`civ_tools_bridge::drop_settlement`) -- new design, not a reference
//!   algorithm to golden-match (`DECISIONS.md` §7a "principled
//!   equivalence"). Nothing reads `tid` before milestone 4 exists to
//!   consume it, so the two assignment schedules are behaviorally identical
//!   from any caller's point of view; eager assignment was chosen because
//!   `cartalith-civ` is a stateless crate (`ARCHITECTURE.md`) and the
//!   reference's own lazy trigger (first snapshot write) has no clean
//!   pure-function home here, while "assign it when the object is created"
//!   does. [`civ_assign_tid`] stays idempotent (a `tid != 0` is never
//!   reassigned), so calling it again later -- e.g. if milestone 4 wants its
//!   own touch-point -- is safe. `0` is the "unassigned" sentinel, matching
//!   JS's `tid==null`; real ids start at `1`. The counter itself
//!   (`next_tid`) lives on `CivData` (`cartalith-godot/src/lib.rs`) -- the
//!   one place this port's civ state is actually mutable (`cartalith-civ`
//!   itself owns no state, `TIMELINE_SCOPE.md` §3) -- with
//!   [`civ_resync_next_tid`] as the pure scan `CivData` calls to reseed that
//!   counter after anything reloads or rebuilds the settlement/way lists out
//!   from under it.
//!
//! ## `civ_resync_next_tid`'s milestone-1 scope, and what milestone 4 did
//!
//! The reference's own `_civResyncNextTid` (lines 20565-20574) also scans
//! every `civTimeline` snapshot's own `places`/`ways`. That type did not
//! exist in this port at milestone 1, so [`civ_resync_next_tid`] scans only
//! the live `settlements`/`ways` slices.
//!
//! **Milestone 4 landed and took the sibling-overload option**, which this
//! note asked for and then went on describing as future work until
//! 2026-09-01. [`civ_resync_next_tid_with_timeline`] is that sibling, and it
//! is the production path: `cartalith-godot`'s `lib.rs` and
//! `project_bridge.rs` both call it and neither calls the milestone-1 twin.
//! The twin is kept, and `UNWIRED_FUNCTIONS.md` registers it under
//! "Superseded twins" -- it is the honest answer for a caller that genuinely
//! holds no timeline, and the unit tests below plus one contrast assertion in
//! `project_bridge.rs`'s own tests keep it exercised. Nothing further is
//! outstanding here.

use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};

use cartalith_jsmath::{js_hypot, js_max, js_min, js_num_or_zero, js_round, js_truthy_num};

use super::{
    BIOME_DESERT, BIOME_ICE, BIOME_OCEAN, BIOME_TUNDRA, NamedSettlement, SettlementKind, Way,
};

// ===================== `_civSettlementPopulation`'s dependency chain =====================

/// `AGRARIAN_MAX_KM2` (reference line 23326): agrarian carrying capacity at
/// `K=1`, persons/km² -- doc §2.2's fertile river-valley ceiling. The basis
/// [`civ_current_agrarian_density`] normalises its land-integrated total
/// onto.
pub const AGRARIAN_MAX_KM2: f64 = 200.0;

/// `SUBSISTENCE_MODES`' `[lo,hi]` bands (reference lines 23349-23354),
/// indexed by [`civ_subsistence_mode_at`]'s return value: 0 gathering/forest
/// fallow, 1 bush fallow, 2 short fallow, 3 annual cultivation.
const SUBSISTENCE_MODE_BANDS: [(f64, f64); 4] =
    [(0.0, 4.0), (4.0, 64.0), (14.0, 64.0), (64.0, 256.0)];

/// `_SUBSIST_NORM` (reference line 23364): `1` in the reference too --
/// `currentAgrarianDensity`'s own per-world normalisation is what actually
/// holds the land-integrated total to the pre-v1.31 basis, not this
/// constant (see that function's own reference comment).
const SUBSIST_NORM: f64 = 1.0;

/// `subsistenceModeAt` (reference lines 23369-23377): which land-use mode a
/// cell supports, most-intensive first. `biome` uses this crate's own
/// `BIOME_*` numbering, which is the reference's `buildBiomeRaster` output
/// verbatim (`BIOME_OCEAN=0`/`BIOME_ICE=1`/`BIOME_TUNDRA=2`/`BIOME_DESERT=9`
/// -- checked against `BIOME_KEYS` at reference line 6796 before reusing
/// the raw numbers as a magic-number match).
pub fn civ_subsistence_mode_at(k: f64, water: f64, biome: u8, rain: f64) -> u8 {
    if biome == BIOME_OCEAN || biome == BIOME_ICE || biome == BIOME_TUNDRA || biome == BIOME_DESERT
    {
        return 0;
    }
    if k >= 0.45 && water >= 0.35 && rain >= 0.25 {
        return 3;
    }
    if k >= 0.28 && water >= 0.20 {
        return 2;
    }
    if k >= 0.10 {
        return 1;
    }
    0
}

/// `agrarianDensityKm2` (reference lines 23381-23385): supportable people
/// per km² for one cell, from its subsistence mode's band midpoint scaled
/// by carrying capacity.
pub fn civ_agrarian_density_km2(k: f64, water: f64, biome: u8, rain: f64) -> f64 {
    let mode = civ_subsistence_mode_at(k, water, biome, rain) as usize;
    let (lo, hi) = SUBSISTENCE_MODE_BANDS[mode];
    let mid = (lo + hi) / 2.0;
    let k_clamped = js_max(0.0, js_min(1.0, js_num_or_zero(k)));
    js_max(0.0, mid * SUBSIST_NORM * k_clamped)
}

/// `currentAgrarianDensity` (reference lines 23441-23460): the per-cell
/// agrarian density field, normalised so its land-integrated total matches
/// the pre-v1.31 `Σ K×AGRARIAN_MAX_KM2` basis exactly -- this IS the
/// reference's own formula, not a rewrite of it.
///
/// The reference caches this per-world (`_agrDensPrev`); this port doesn't
/// -- `cartalith-civ` is a stateless crate (`ARCHITECTURE.md`), and every
/// other per-cell field builder in this crate (`build_carrying_capacity`,
/// `build_npp`, ...) is likewise left to the caller to cache or not.
///
/// `biome` mirrors the reference's own `bio?bio[i]:5` fallback (biome
/// defaults to index 5 -- boreal -- when no raster is supplied); `None`
/// here plays that role.
pub fn civ_current_agrarian_density(
    k: &[f32],
    water: &[f32],
    biome: Option<&[u8]>,
    rain: &[f32],
    field: &[f32],
    sea: f64,
) -> Vec<f32> {
    let n = field.len();
    let mut out = vec![0f32; n];
    let mut raw_sum = 0.0f64;
    let mut ref_sum = 0.0f64;
    for i in 0..n {
        if (field[i] as f64) < sea {
            continue;
        }
        let b = biome.map(|b| b[i]).unwrap_or(5);
        let d = civ_agrarian_density_km2(k[i] as f64, water[i] as f64, b, rain[i] as f64);
        out[i] = d as f32;
        raw_sum += d;
        ref_sum += k[i] as f64 * AGRARIAN_MAX_KM2;
    }
    let norm = if raw_sum > 0.0 {
        ref_sum / raw_sum
    } else {
        1.0
    };
    for o in out.iter_mut() {
        *o = (*o as f64 * norm) as f32;
    }
    out
}

/// [`civ_agrarian_regional_total`]'s return: the reference's own
/// `{total, landKm2}` object (line 23527), both already `Math.round`ed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AgrarianRegionalTotal {
    /// People the whole land area sustains -- the "Land sustains ≈ N"
    /// readout's number (`civPopEstimateOut`).
    pub total: f64,
    /// Land area in km², the same rounding.
    pub land_km2: f64,
}

/// `_civAgrarianRegionalTotal` (reference lines 23516-23528, v0.81): the
/// agrarian regional ceiling -- Σ density × cellKm² over land -- and the
/// land area it was summed over. `PARITY_AUDIT.md` §5 item 7: this is the
/// only world-level population sanity figure the reference shows, and it
/// had no port at all.
///
/// The reference's `dens ? dens[i] : K[i]*AGRARIAN_MAX_KM2` fallback is
/// dropped for exactly the reason [`civ_catchment_pop`]'s own `K`
/// parameter is: `typeof currentAgrarianDensity === 'function'` is always
/// true (a hoisted top-level function declaration), so the `K` branch is
/// unreachable in the reference as it actually runs. `dens` here is
/// [`civ_current_agrarian_density`]'s normalised output -- and the
/// reference's own comment insists on the *normalised* field, because the
/// normalisation is what holds the world total at the pre-v1.31 basis the
/// settlement nuclei are themselves sized against.
///
/// `cell_km` is `(state.mapWidthKm || 800) / GW`; the caller owns that
/// division because this crate has no `state`.
pub fn civ_agrarian_regional_total(
    dens: &[f32],
    field: &[f32],
    sea: f64,
    cell_km: f64,
) -> AgrarianRegionalTotal {
    let cell_km2 = cell_km * cell_km;
    let mut total = 0.0f64;
    let mut land = 0.0f64;
    for i in 0..field.len() {
        if (field[i] as f64) < sea {
            continue;
        }
        land += 1.0;
        total += dens[i] as f64 * cell_km2;
    }
    AgrarianRegionalTotal {
        total: js_round(total),
        land_km2: js_round(land * cell_km2),
    }
}

/// `_civCatchmentDensityMean` (reference lines 23461-23469): mean value of
/// `dens` over land cells within `rad_cells` of `(x, y)`, world-wrap aware.
/// `x`/`y` skip the reference's own `Math.round(cx)`/`Math.round(cy)` --
/// this port's `SettlementPlacement::x`/`::y` are already grid-index
/// integers (`usize`), never fractional, so the round is a no-op here.
#[allow(clippy::too_many_arguments)]
pub fn civ_catchment_density_mean(
    x: usize,
    y: usize,
    rad_cells: usize,
    dens: &[f32],
    field: &[f32],
    gw: usize,
    gh: usize,
    sea: f64,
    world_wrap: bool,
) -> f64 {
    let r = rad_cells.max(1) as i64;
    let r2 = r * r;
    let (x0, y0) = (x as i64, y as i64);
    let mut sum = 0.0f64;
    let mut n = 0u32;
    for dy in -r..=r {
        let yy = y0 + dy;
        if yy < 0 || yy >= gh as i64 {
            continue;
        }
        for dx in -r..=r {
            if dx * dx + dy * dy > r2 {
                continue;
            }
            let mut xx = x0 + dx;
            if world_wrap {
                xx = ((xx % gw as i64) + gw as i64) % gw as i64;
            } else if xx < 0 || xx >= gw as i64 {
                continue;
            }
            let i = yy as usize * gw + xx as usize;
            if (field[i] as f64) < sea {
                continue;
            }
            sum += dens[i] as f64;
            n += 1;
        }
    }
    if n > 0 { sum / f64::from(n) } else { 0.0 }
}

/// `_civCatchmentPop` (reference lines 23484-23500): people the land within
/// a settlement's own catchment sustains, before any trade-concentration
/// multiplier.
///
/// The reference's own `K` parameter is dropped here. It is only ever read
/// on `_civCatchmentPop`'s dead branch -- `typeof currentAgrarianDensity===
/// 'function'` is always true (a hoisted top-level function declaration),
/// so the reference's own `K`-based fallback
/// (`_civCatchmentDensityMean(x,y,radCells,K,sea)*AGRARIAN_MAX_KM2`) never
/// executes in practice. `K` still shapes the answer -- it's the input
/// [`civ_current_agrarian_density`] builds `dens` from -- just never read a
/// second time here. Dropping an unreachable parameter is the "internal
/// restructuring that preserves output" the porting discipline allows
/// without flagging as a behavior change, since the branch it removes could
/// never run.
#[allow(clippy::too_many_arguments)]
pub fn civ_catchment_pop(
    x: usize,
    y: usize,
    kind: SettlementKind,
    dens: &[f32],
    field: &[f32],
    gw: usize,
    gh: usize,
    sea: f64,
    world_wrap: bool,
    map_width_km: f64,
) -> f64 {
    let cat_km2 = super::civ_catchment_km2(kind);
    let rad_cells = super::civ_catchment_radius_cells(cat_km2, map_width_km, gw);
    let mean_d = civ_catchment_density_mean(x, y, rad_cells, dens, field, gw, gh, sea, world_wrap);
    mean_d * cat_km2
}

/// `_CIV_SURPLUS_FRACTION` (reference line 23411): fraction of the
/// catchment's supportable population concentrated in the nucleus. All six
/// reference entries.
pub fn civ_surplus_fraction(kind: SettlementKind) -> f64 {
    match kind {
        SettlementKind::Hamlet => 0.65,
        SettlementKind::Village => 0.55,
        SettlementKind::Town => 0.16,
        SettlementKind::City => 0.12,
        SettlementKind::Capital => 0.11,
        SettlementKind::Metropolis => 0.10,
    }
}

/// `_CIV_TRADE_K` (reference line 23414): trade-concentration weight -- how
/// strongly network centrality lifts the nucleus above its purely local
/// catchment.
pub fn civ_trade_k(kind: SettlementKind) -> f64 {
    match kind {
        SettlementKind::Hamlet => 0.25,
        SettlementKind::Village => 0.5,
        SettlementKind::Town => 1.1,
        SettlementKind::City => 1.7,
        SettlementKind::Capital => 1.9,
        SettlementKind::Metropolis => 2.1,
    }
}

/// `_civSettlementPopulation` (reference lines 23506-23511): capacity-
/// grounded nucleus population -- mean catchment density × catchment area
/// × surplus-capture fraction × trade concentration. `norm_b` is
/// `opts.normB`; the reference's `opts.normB||0` default is the caller's
/// job here (pass `0.0`).
#[allow(clippy::too_many_arguments)]
pub fn civ_settlement_population(
    kind: SettlementKind,
    x: usize,
    y: usize,
    dens: &[f32],
    field: &[f32],
    gw: usize,
    gh: usize,
    sea: f64,
    world_wrap: bool,
    map_width_km: f64,
    norm_b: f64,
) -> f64 {
    let surplus = civ_surplus_fraction(kind);
    let trade_k = civ_trade_k(kind);
    let catchment_pop = civ_catchment_pop(
        x,
        y,
        kind,
        dens,
        field,
        gw,
        gh,
        sea,
        world_wrap,
        map_width_km,
    );
    js_max(
        0.0,
        catchment_pop * surplus * (1.0 + js_num_or_zero(norm_b) * trade_k),
    )
}

// ===================== The food-surplus cluster =====================
//
// `ECONOMY_SCOPE.md`'s milestone 2. [`civ_catchment_pop`] and
// [`civ_settlement_population`] above were its first half and shipped with
// milestone 1; what follows is the half that turns "people the land
// sustains" into "people the land will feed SOMEONE ELSE", which is the
// reference's v1.34 structural fix and the only route by which agricultural
// technology reaches the economy at all.
//
// `_civPlaceCatchmentCeiling` (reference line 23765) is deliberately **not**
// a function here. It is `_civCatchmentPop(p.x, p.y, p.kind||'village', K)`
// and nothing else; this port's `kind` is a non-null [`SettlementKind`], so
// the `||'village'` default has no case to cover and the wrapper would be a
// pure rename of [`civ_catchment_pop`]. Callers wanting "the Inspector's
// ceiling" call [`civ_catchment_pop`] directly, which is what the
// reference's own v1.95 note wanted in the first place -- it records that
// the ceiling used to be an independent copy of that formula, and that the
// copy was the bug.

/// `FARMERS_PER_URBANITE` (reference line 23907) -- *"the attested medieval
/// ratio; 1/9 ~ 11% urbanisation"*. Also the value [`food_surplus_ratio`]
/// tests `fpu` against to decide whether a world is on the pre-v1.54
/// shipped path.
pub const FARMERS_PER_URBANITE: f64 = 9.0;

/// `FOOD_BASE_SURPLUS_RATIO` (reference line 23908), written as the
/// reference writes it (`1/FARMERS_PER_URBANITE`) rather than as a decimal,
/// so the bits are the division's and not a transcription's.
pub const FOOD_BASE_SURPLUS_RATIO: f64 = 1.0 / FARMERS_PER_URBANITE;

/// `GRAIN_YIELD_MAX_KG_HA` (reference line 23913) -- the top of the England
/// 1250-1450 observed range. `GRAIN_YIELD_MIN_KG_HA` (470) is **not**
/// ported: the reference's own comment (line 23934) explains that it
/// deliberately does not floor the yield curve and marks only where
/// cultivation becomes viable (soil = 0.47), so nothing computes with it.
pub const GRAIN_YIELD_MAX_KG_HA: f64 = 1000.0;

/// `FOOD_SURPLUS_RATIO_MAX` (reference line 23914) -- *"even Flanders/the
/// Nile/the Yangtze delta topped out near this"*. A **pre-industrial**
/// ceiling, applied only on the pre-v1.54 default path; see
/// [`FOOD_RICH_SOIL_MULT`].
pub const FOOD_SURPLUS_RATIO_MAX: f64 = 0.35;

/// `FOOD_RICH_SOIL_MULT` (reference line 23927), `= 0.35 / (1/9)`, about
/// 3.15. Derived here exactly as the reference derives it rather than
/// written out, because the point of the constant is the *relationship*
/// (best soil against median soil) that v1.54 reapplies to whatever base
/// ratio a tech level actually has.
pub const FOOD_RICH_SOIL_MULT: f64 = FOOD_SURPLUS_RATIO_MAX / FOOD_BASE_SURPLUS_RATIO;

/// `FOOD_SURPLUS_RATIO_ABS_MAX` (reference line 23928) -- *"a farm household
/// always keeps something back, however advanced"*.
pub const FOOD_SURPLUS_RATIO_ABS_MAX: f64 = 0.95;

/// `grainYieldKgHa` (reference lines 23932-23940): yield on a cell from soil
/// fertility alone, scaling from zero rather than from
/// `GRAIN_YIELD_MIN_KG_HA`.
///
/// The reference's `soil||0` is [`js_num_or_zero`], not a clamp: `NaN` is
/// falsy in JS and becomes `0`, where `Math.min(1, NaN)` would stay `NaN`.
/// Order matters, so the coercion happens first here too.
pub fn grain_yield_kg_ha(soil: f64) -> f64 {
    let f = js_max(0.0, js_min(1.0, js_num_or_zero(soil)));
    f * GRAIN_YIELD_MAX_KG_HA
}

/// `currentSoilReference` (reference lines 23979-23990): the world's
/// **median** soil fertility over land -- the reference
/// [`food_surplus_ratio`] calibrates against, so that median land in *this*
/// world yields exactly the baseline whatever the absolute soil scale
/// happens to be.
///
/// Median, not mean, for the reference's own stated reason: *"soil
/// distributions are skewed and a mean would drag the reference toward
/// whichever tail is longer."* The reference's `vals[vals.length>>1]` is the
/// upper median on an even count, which `len / 2` reproduces.
///
/// The reference memoises this per field generation. `cartalith-civ` holds
/// no state (`ARCHITECTURE.md`), so **the caller caches it** -- and should,
/// because it sorts every land cell while [`food_surplus_ratio`] wants it
/// once per cell.
///
/// Returns the reference's `0.5` fallback when no cell is above `sea`.
pub fn civ_soil_reference(soil: &[f32], field: &[f32], sea: f64) -> f64 {
    let n = field.len().min(soil.len());
    let mut vals: Vec<f32> = Vec::new();
    for i in 0..n {
        if (field[i] as f64) >= sea {
            vals.push(soil[i]);
        }
    }
    if vals.is_empty() {
        return 0.5;
    }
    // `(a,b)=>a-b` over a `Float32Array`'s values. `total_cmp` orders every
    // finite `f32` exactly the way subtraction does, and
    // `build_soil_fertility` clamps its output to `[0,1]`, so no NaN
    // reaches this sort to expose the difference.
    vals.sort_by(|a, b| a.total_cmp(b));
    f64::from(vals[vals.len() / 2])
}

/// `foodSurplusRatio` (reference lines 23954-23967, v1.54): the fraction of
/// a cell's farm output that can leave the cell -- zero on land that barely
/// feeds its own farmers, capped so no soil produces an implausible surplus.
///
/// **This is [`crate::roster::AG_TECH_LEVELS`]' economic consumer.**
/// `farmers_per_urbanite` is the faction's own row
/// ([`crate::roster::civ_ag_tech_by_key`]), and it moves both the base ratio
/// (`1/(R+1)`, not `1/R` -- R farmers plus one urbanite is R+1 mouths) and
/// the cap.
///
/// Two of the reference's nullable arguments are the caller's job here, the
/// same convention [`civ_settlement_population`]'s `norm_b` already uses:
/// `refSoil==null -> 0.5` means **pass `0.5`** when there is no soil field,
/// and `farmersPerUrbanite==null -> FARMERS_PER_URBANITE` means **pass
/// [`FARMERS_PER_URBANITE`]**. Both collapse onto exactly the arithmetic the
/// reference's own defaults produce, so nothing is lost by dropping the
/// `Option`.
///
/// The `is_default` test is deliberately an exact float equality against
/// [`FARMERS_PER_URBANITE`], reproducing the reference's `fpu===9`: v1.54
/// pins Traditional Agrarian to the *shipped* `0.35` cap rather than
/// re-deriving it, precisely so existing worlds' numbers do not move. It is
/// exact-comparison-on-purpose, not a missing epsilon.
pub fn food_surplus_ratio(soil: f64, ref_soil: f64, farmers_per_urbanite: f64) -> f64 {
    let fpu = js_max(0.0, farmers_per_urbanite);
    #[allow(clippy::float_cmp)]
    let is_default = fpu == FARMERS_PER_URBANITE;
    let base_ratio = if is_default { FOOD_BASE_SURPLUS_RATIO } else { 1.0 / (fpu + 1.0) };
    let cap = if is_default {
        FOOD_SURPLUS_RATIO_MAX
    } else {
        js_min(FOOD_SURPLUS_RATIO_ABS_MAX, base_ratio * FOOD_RICH_SOIL_MULT)
    };
    let y = grain_yield_kg_ha(soil);
    let y_med = grain_yield_kg_ha(ref_soil);
    let y_sub = y_med * (1.0 - base_ratio);
    // Kept in the reference's negated form: `!(y>ySub)` is `true` for NaN in
    // both languages, where `y <= y_sub` would be `false` in Rust
    // (`cartalith-rust-conventions`). And `GRAIN_YIELD_MAX_KG_HA` is *not*
    // cancelled out of `(y - y_sub) / y` even though it algebraically could
    // be -- that would reorder the arithmetic and move the bits.
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    if !(y > y_sub) {
        return 0.0; // feeds its own farmers and no one else
    }
    js_min(cap, (y - y_sub) / y)
}

/// [`civ_place_food_surplus`]'s return -- the reference's own object
/// (line 23778), with its `Math.round`s already applied.
///
/// Not to be confused with `FactionAggregate::food_surplus` in this crate's
/// `lib.rs`, which is the *faction*-level `capacity - pop` and reads neither
/// soil nor ag-tech.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FoodSurplus {
    /// People the catchment feeds at the full agrarian ceiling, farmers
    /// included.
    pub ceiling: f64,
    /// The nucleus' share of that ceiling: `ceiling` x
    /// [`civ_surplus_fraction`].
    pub sustainable: f64,
    /// The settlement's actual population, neither rounded nor clamped.
    pub actual: f64,
    /// `sustainable - actual`, rounded.
    pub net: f64,
    /// `sustainable >= actual`, tested on the **unrounded** values, as the
    /// reference tests it.
    pub surplus: bool,
}

/// `_civPlaceFoodSurplus` (reference lines 23774-23779): the population the
/// catchment alone -- **no** trade concentration -- would sustain, against
/// the settlement's actual population.
///
/// A trade-boosted settlement above its catchment ceiling reads as running a
/// deficit made up by trade. That is by construction and consistent with
/// [`civ_settlement_population`]'s own model, which multiplies the same
/// ceiling by the same [`civ_surplus_fraction`] and *then* applies the
/// trade-concentration term this one does not.
///
/// The reference's `_CIV_SURPLUS_FRACTION[p.kind]!=null?...:0.15` fallback is
/// dropped: [`civ_surplus_fraction`] is total over a six-variant enum, so the
/// `0.15` branch has no input that reaches it.
#[allow(clippy::too_many_arguments)]
pub fn civ_place_food_surplus(
    kind: SettlementKind,
    x: usize,
    y: usize,
    pop: f64,
    dens: &[f32],
    field: &[f32],
    gw: usize,
    gh: usize,
    sea: f64,
    world_wrap: bool,
    map_width_km: f64,
) -> FoodSurplus {
    let ceiling = civ_catchment_pop(x, y, kind, dens, field, gw, gh, sea, world_wrap, map_width_km);
    let sustainable = ceiling * civ_surplus_fraction(kind);
    FoodSurplus {
        ceiling: js_round(ceiling),
        sustainable: js_round(sustainable),
        actual: pop,
        net: js_round(sustainable - pop),
        surplus: sustainable >= pop,
    }
}
// ===================== Shared tier tables =====================

/// `_CIV_TIER_FLOOR` (reference line 24617) -- the full six-entry table.
/// The `Capital` cap that used to sit here was lifted when
/// [`civ_select_metropolises`](crate::civ_select_metropolises) was ported;
/// see this module's own metropolis-tier note at the top of the file.
pub fn civ_tier_floor(kind: SettlementKind) -> f64 {
    match kind {
        SettlementKind::Metropolis => 150_000.0,
        SettlementKind::Capital => 30000.0,
        SettlementKind::City => 5000.0,
        SettlementKind::Town => 800.0,
        SettlementKind::Village => 150.0,
        SettlementKind::Hamlet => 0.0,
    }
}

/// `_CIV_TIER_ORDER` (reference line 24616), high to low -- all six
/// entries, `metropolis` first, exactly as the reference writes it.
pub const CIV_TIER_ORDER: [SettlementKind; 6] = [
    SettlementKind::Metropolis,
    SettlementKind::Capital,
    SettlementKind::City,
    SettlementKind::Town,
    SettlementKind::Village,
    SettlementKind::Hamlet,
];

/// `_civTierForPopulation` (reference line 24618): the highest tier whose
/// floor `pop` clears, walking `CIV_TIER_ORDER` high to low. Always returns
/// a tier -- `Hamlet`'s floor is `0`.
pub fn civ_tier_for_population(pop: f64) -> SettlementKind {
    for &k in CIV_TIER_ORDER.iter() {
        if pop >= civ_tier_floor(k) {
            return k;
        }
    }
    SettlementKind::Hamlet
}

/// `_CIV_RECOVERY_FRAC`/`_CIV_RECOVERY_NAME` (reference lines 24614-24615):
/// the v0.82 static-recovery phase table. Its consumer,
/// [`civ_apply_recovery`], now lives in this module too (it was deferred at
/// milestone 1 and ported 2026-08-20 -- see this module's own decision
/// list).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecoveryPhase {
    Stable,
    Survival,
    Subsistence,
    Regional,
    Mature,
}

impl RecoveryPhase {
    /// `_CIV_RECOVERY_FRAC[phase]` -- `None` for `Stable` (the reference's
    /// own `null` entry, "no-op").
    ///
    /// The `(lo, hi)` fraction of its current population each settlement keeps under
    /// [`civ_apply_recovery`]; the values are the reference's.
    /// Why `None` and not `(1.0, 1.0)`: a no-op must also skip the random draw, which a `1.0` band
    /// would not. It must never be given a made-up band for `Stable`.
    pub fn frac_band(self) -> Option<(f64, f64)> {
        match self {
            RecoveryPhase::Stable => None,
            RecoveryPhase::Survival => Some((0.04, 0.10)),
            RecoveryPhase::Subsistence => Some((0.10, 0.30)),
            RecoveryPhase::Regional => Some((0.30, 0.70)),
            RecoveryPhase::Mature => Some((0.70, 1.00)),
        }
    }

    /// `_CIV_RECOVERY_NAME[phase]`: the label the reference shows for the phase, kept byte for byte
    /// (the `·` separators included) so any text built from it matches the reference's. Display only:
    /// nothing may branch on this string, use the variant.
    pub fn name(self) -> &'static str {
        match self {
            RecoveryPhase::Stable => "Stable",
            RecoveryPhase::Survival => "I · Survival",
            RecoveryPhase::Subsistence => "II · Subsistence",
            RecoveryPhase::Regional => "III · Regional",
            RecoveryPhase::Mature => "IV · Mature",
        }
    }

    /// The reference's own numeric `phase`, i.e. this variant's index into
    /// `_CIV_RECOVERY_FRAC`/`_CIV_RECOVERY_NAME`. Load-bearing:
    /// [`civ_apply_recovery`]'s abandonment prune is gated on `phase<=2`
    /// (reference line 24621), a comparison on the *number*, not the name.
    pub fn index(self) -> u8 {
        match self {
            RecoveryPhase::Stable => 0,
            RecoveryPhase::Survival => 1,
            RecoveryPhase::Subsistence => 2,
            RecoveryPhase::Regional => 3,
            RecoveryPhase::Mature => 4,
        }
    }

    /// The inverse of [`RecoveryPhase::index`] -- the parse the Godot
    /// boundary needs for the shell's dropdown, where the reference's own
    /// `Math.max(0,Math.min(4,rp.value|0))` clamp (line 26643) lives.
    /// Out-of-range input clamps to the nearest end, matching that clamp.
    pub fn from_index_clamped(i: i64) -> Self {
        match i.clamp(0, 4) {
            0 => RecoveryPhase::Stable,
            1 => RecoveryPhase::Survival,
            2 => RecoveryPhase::Subsistence,
            3 => RecoveryPhase::Regional,
            _ => RecoveryPhase::Mature,
        }
    }
}

// ===================== Stable id (`tid`) =====================

/// `_civAssignTid` (reference line 20564): idempotent -- a nonzero
/// `current` (already assigned) is returned unchanged; `0` (this port's
/// "unassigned" sentinel, matching JS's `tid==null`) draws the next id from
/// `next_tid` and advances the counter.
pub fn civ_assign_tid(current: u64, next_tid: &mut u64) -> u64 {
    if current != 0 {
        return current;
    }
    let t = *next_tid;
    *next_tid += 1;
    t
}

/// `_civResyncNextTid` (reference lines 20565-20574): the highest tid
/// already assigned across every live settlement/way, plus one -- so a
/// freshly reseeded counter never collides with historical ids. Milestone-1
/// scope only; see this module's own doc comment on why it doesn't yet scan
/// timeline snapshot history.
pub fn civ_resync_next_tid(settlements: &[NamedSettlement], ways: &[Way]) -> u64 {
    let mut mx = 0u64;
    for s in settlements {
        mx = mx.max(s.tid);
    }
    for w in ways {
        mx = mx.max(w.tid);
    }
    mx + 1
}

/// A generated way's identity across a rebuild of the route network: the tids
/// of the two settlements it joins (smaller first, so the direction the
/// consolidation pass happened to walk the edge does not matter), and its
/// ordinal among the ways joining that same pair, in store order.
///
/// The ordinal exists because one network edge can emit several ways --
/// `civ_consolidate_and_smooth_ways` emits one per sub-run of the edge's path
/// that a busier edge has not already claimed -- and those runs come out in
/// path order, so "the second run between A and B" names the same run on
/// both sides of a rebuild that did not change the network.
///
/// Deliberately **not** part of the key: the way's type (`WayType`), name,
/// geometry and length. A recompute over edited terrain can reclassify a
/// track as a road or reroute it around a new hill; that is the same way
/// between the same two places, and the timeline's *Highlight new* and
/// *Ghost removed* are about ways that appeared or disappeared, not ones that
/// changed shape. A labelled judgement (2026-09-28), not a reference rule:
/// the reference has no identity across a rebuild at all (see
/// [`civ_inherit_way_tids`]).
pub type WayIdentity = (u64, u64, usize);

/// The [`WayIdentity`] of every way in `ways`, in order, resolved against the
/// `settlements` list the ways' `a_idx`/`b_idx` index into.
///
/// `None` for a way whose endpoint index is past the list or whose endpoint
/// settlement carries no tid (`0`, the unassigned sentinel): an identity built
/// from a missing endpoint would be a plausible-looking key standing for "no
/// value" (`MISTAKES.md`), and could match an unrelated way. Such a way still
/// takes up no ordinal, so it cannot shift its pair-mates' ordinals.
pub fn civ_way_identities(ways: &[Way], settlements: &[NamedSettlement]) -> Vec<Option<WayIdentity>> {
    let mut seen: HashMap<(u64, u64), usize> = HashMap::new();
    ways.iter()
        .map(|w| {
            let a = settlements.get(w.a_idx).map(|s| s.tid).filter(|&t| t != 0)?;
            let b = settlements.get(w.b_idx).map(|s| s.tid).filter(|&t| t != 0)?;
            let pair = (a.min(b), a.max(b));
            let n = seen.entry(pair).or_insert(0);
            let id = (pair.0, pair.1, *n);
            *n += 1;
            Some(id)
        })
        .collect()
}

/// The previous network's tids, keyed by [`WayIdentity`] -- what
/// [`civ_inherit_way_tids`] matches a rebuilt network against. Built from the
/// live `ways`/`settlements` *before* a rebuild replaces them.
///
/// A way with no identity, or with tid `0`, contributes nothing: there is no
/// tid to hand on. Should two ways ever share an identity (they cannot, since
/// the ordinal separates pair-mates), the first wins.
pub fn civ_way_tid_index(ways: &[Way], settlements: &[NamedSettlement]) -> HashMap<WayIdentity, u64> {
    let mut out = HashMap::new();
    for (w, id) in ways.iter().zip(civ_way_identities(ways, settlements)) {
        if let Some(id) = id
            && w.tid != 0
        {
            out.entry(id).or_insert(w.tid);
        }
    }
    out
}

/// Gives each way of a rebuilt network the tid the same way carried before
/// the rebuild, so the timeline diff (`civ_year_diff`, keyed by tid) does not
/// read an unchanged way as removed-and-re-added. `OUTSTANDING_WORK.md` §2.3's
/// row, found 2026-09-28 by the TL-6 way-marks lane: `recompute_civilisation`
/// (SG-02) and Generate roads rebuild every way with tid `0`, and
/// `civ_assign_tid` then issued each a fresh id, so every way ghosted and
/// haloed at once after a recompute between two recorded years.
///
/// **The reference churns the same way**, which is why this is an improvement
/// on it rather than a port of it (`DECISIONS.md` §7p). `_civAutoRoutes`
/// (v2.11 line 21857) rebuilds `civWays` as fresh objects with no `tid`, and
/// `_civAssignTid` (21054) stamps the next counter value on each at the next
/// `civSnapshotSave` (21086). Settlements escape that only because the
/// reference never rebuilds `state.places` there; this gives ways the same
/// continuity settlements already have.
///
/// Only ways whose tid is still `0` are touched, and an inherited tid is
/// never handed out twice, nor to a way when another way already carries it:
/// uniqueness of tids is what the diff rests on, so a clash leaves the way at
/// `0` for `civ_assign_tid` to give a fresh id. A way that matches nothing in
/// `prev` -- a genuinely new connection, or one whose endpoint lost its tid --
/// also stays `0` and so reads as added. A previous way nothing matches is
/// simply absent from the rebuilt network, and reads as removed.
///
/// **Known limit, stated rather than discovered:** the ordinal is positional
/// within a pair. If a pair's network edge emitted two runs, and the rebuild
/// emits a different number, the surviving runs keep tids by position, not
/// by geometry. The diff still counts the right number of added/removed ways
/// for that pair; which run carries which id may differ.
pub fn civ_inherit_way_tids(
    ways: &mut [Way],
    settlements: &[NamedSettlement],
    prev: &HashMap<WayIdentity, u64>,
) {
    let mut taken: BTreeSet<u64> = ways.iter().map(|w| w.tid).filter(|&t| t != 0).collect();
    let ids = civ_way_identities(ways, settlements);
    for (w, id) in ways.iter_mut().zip(ids) {
        if w.tid != 0 {
            continue;
        }
        let Some(&t) = id.as_ref().and_then(|id| prev.get(id)) else { continue };
        if taken.insert(t) {
            w.tid = t;
        }
    }
}

// ===================== Milestone 2: proximity graph + betweenness centrality =====================
//
// `TIMELINE_SCOPE.md` §5 milestone 2 -- `_civProximityAdjacency` (reference
// lines 24672-24683) and `_civBetweennessFromAdjacency` (24687-24709), the
// v0.85 collapse stepper's own network representation. Fully self-contained
// per the scope doc: a places array (here, bare positions -- see
// [`civ_proximity_adjacency`]'s own doc comment) + `cellKm` in, adjacency/
// betweenness out. No dependency on milestone 1's population-ceiling chain
// or stable-id work above, despite sharing this file.
//
// Both reference functions are "deterministic and side-effect-free... read
// [only] the module globals GW/state.world... for scale [and] wrap" (the
// reference's own v0.85 block comment, line 24646-24648) -- no RNG, so
// there is no seed-alignment risk in golden-testing either.
//
// `_civBetweennessFromAdjacency` is textbook Brandes (2001) unweighted
// betweenness centrality over a prebuilt adjacency list -- the reference's
// own comment calls it "the same algorithm `_civNetworkMetrics` uses", not
// a simplified/approximate variant, confirmed by reading the ported lines
// directly rather than assumed from the doc's summary. It returns raw
// (un-normalised) betweenness, summed over every ordered source (both
// directions of each pair, never divided by 2 for the graph being
// undirected) -- ported as-is, not "corrected" to the more common
// divide-by-2 convention (`cartalith-rust-conventions`: match the
// reference, do not improve on it).

/// `_civProximityAdjacency` (reference lines 24672-24683): a symmetric
/// k-nearest-neighbour graph among settlement positions, computed in real
/// km via `cell_km`, world-wrap aware on the X seam.
///
/// The reference takes a `places` array and reads only `.x`/`.y` off each
/// entry (`distKm` above). This port takes bare `(x, y)` pairs instead of a
/// `NamedSettlement`/domain struct -- decoupling the graph algorithm from
/// any particular place representation, which is what the scope doc's own
/// framing ("places array + cellKm in, adjacency/betweenness out") already
/// implies at the type level, and matches this crate's existing "just
/// positions" idiom (`civ_passed_settlements`'s `pts: &[(f64, f64)]`,
/// `jp_resupply_reach`'s `pts`, both in `lib.rs`). `world_wrap` mirrors the
/// reference's own `!!state.world` and `gw` its module-global `GW` (grid
/// width in cells) -- both caller-supplied here, matching
/// [`civ_catchment_density_mean`]'s and `civ_passed_settlements`'s own
/// `world_wrap`/`world` parameters rather than reading a global.
///
/// Distance uses [`js_hypot`] (V8's `Math.hypot`, not `f64::hypot` --
/// `cartalith-rust-conventions`'s own standing warning, `js_hypot`'s own
/// doc comment) and [`js_min`] for the wrap-distance choice, matching the
/// reference's `Math.hypot`/`Math.min` call-for-call since this is new
/// code with no existing golden coverage to weigh against changing it
/// (unlike the crate's other `.hypot()` sites, `lib.rs` lines ~5094-5098).
///
/// Returns one neighbour list per position, sorted ascending and
/// deduplicated. The reference stores each node's list as a `Set` --
/// symmetric completion naturally revisits an edge from both endpoints'
/// own passes (`i`'s pass adds `j`, and `j`'s own later pass may attempt to
/// add `i` again), and a `Set.add` on an existing member is a no-op. A
/// sorted `Vec` here plays the same role; the sort itself doesn't change
/// [`civ_betweenness_from_adjacency`]'s answer, since Brandes' shortest-path
/// counts and dependency accumulation are sums over the edge set, not
/// order-sensitive on how each node's own edge list is arranged.
pub fn civ_proximity_adjacency(
    positions: &[(f64, f64)],
    k: usize,
    max_km: f64,
    cell_km: f64,
    gw: f64,
    world_wrap: bool,
) -> Vec<Vec<usize>> {
    let n = positions.len();
    let mut adj: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); n];
    for i in 0..n {
        let (xi, yi) = positions[i];
        let mut ds: Vec<(usize, f64)> = Vec::new();
        for (j, &(xj, yj)) in positions.iter().enumerate() {
            if j == i {
                continue;
            }
            let mut dx = (xi - xj).abs();
            if world_wrap {
                dx = js_min(dx, gw - dx);
            }
            let dy = yi - yj;
            let d = js_hypot(dx, dy) * cell_km;
            if d <= max_km {
                ds.push((j, d));
            }
        }
        // Stable sort by distance -- ties keep ascending-`j` order, matching
        // V8's own stable `Array.prototype.sort` (ES2019+) over the same
        // ascending-`j` insertion order `ds` was built in.
        ds.sort_by(|a, b| a.1.total_cmp(&b.1));
        for &(j, _) in ds.iter().take(k) {
            adj[i].insert(j);
            adj[j].insert(i);
        }
    }
    adj.into_iter().map(|s| s.into_iter().collect()).collect()
}

/// `_civBetweennessFromAdjacency` (reference lines 24687-24709): Brandes
/// (2001) betweenness centrality over a prebuilt adjacency list -- one BFS
/// (unweighted shortest paths) plus one reverse-order dependency-
/// accumulation pass per source node, `O(n*(n+e))`. Pure; returns raw,
/// un-normalised betweenness per node (see this section's own top-of-block
/// note on the missing divide-by-2).
///
/// The reference's own signature is `(n, adj)`; `n` is always
/// `adj.length` at both real call sites (`_civCollapseStep` builds `adj`
/// from `settlements` and passes `settlements.length` as `n` in the same
/// breath) -- a redundant parameter, dropped here in favour of `adj.len()`,
/// the same "internal restructuring that preserves output" milestone 1
/// already applied to `_civCatchmentPop`'s dead `K` fallback parameter.
pub fn civ_betweenness_from_adjacency(adj: &[Vec<usize>]) -> Vec<f64> {
    let n = adj.len();
    let mut btw = vec![0.0f64; n];
    for s in 0..n {
        let mut stack: Vec<usize> = Vec::new();
        let mut pred: Vec<Vec<usize>> = vec![Vec::new(); n];
        let mut sigma = vec![0.0f64; n];
        sigma[s] = 1.0;
        let mut dist: Vec<i64> = vec![-1; n];
        dist[s] = 0;
        let mut queue: VecDeque<usize> = VecDeque::new();
        queue.push_back(s);
        while let Some(v) = queue.pop_front() {
            stack.push(v);
            for &w in &adj[v] {
                if dist[w] < 0 {
                    dist[w] = dist[v] + 1;
                    queue.push_back(w);
                }
                if dist[w] == dist[v] + 1 {
                    sigma[w] += sigma[v];
                    pred[w].push(v);
                }
            }
        }
        let mut delta = vec![0.0f64; n];
        while let Some(w) = stack.pop() {
            for &v in &pred[w] {
                delta[v] += (sigma[v] / js_max(1e-9, sigma[w])) * (1.0 + delta[w]);
            }
            if w != s {
                btw[w] += delta[w];
            }
        }
    }
    btw
}

// ===================== Milestone 3: collapse and recovery step functions =====================
//
// `TIMELINE_SCOPE.md` §5 milestone 3 -- `_civSettlementStress` (reference
// lines 24713-24723), `_civMortalityMigrationRates` (24726-24731),
// `_civGravityMigrate` (24738-24778), `_civCollapseStep` (24785-24848) and
// `_civRecoveryGrowthStep` (24852-24870). The mechanistic core of the v0.85
// stepper: fully deterministic, no RNG anywhere in this block (the
// reference's own comment on `_civSimulateTimeline`, confirmed by reading
// every one of these five functions directly -- none reads `Math.random`,
// an RNG closure, or any other non-deterministic source).
//
// ## `CollapsePlace`: a new type, not `NamedSettlement`
//
// The reference's `places` array holds loosely-typed objects the whole civ
// system shares (settlements AND non-settlement POIs, filtered by
// `p.category==='settlement'` at the top of `_civCollapseStep`). This port's
// `NamedSettlement` (`lib.rs`) has no `traits`/`ruins` fields -- those are
// new surface the stepper itself needs (a settlement demoted from an
// exchange tier gains a persistent 'fortified' trait and a `ruins` flag
// no other milestone produces; since SP-3 (2026-09-23) the run's result is
// kept per year in `TimelineSnapshot::collapse_flags`, see `CollapseFlags`) -- and `CivData` (`cartalith-godot`) holds no mixed "places"
// collection at all, only `settlements: Vec<NamedSettlement>`. Rather than
// bolt stepper-only fields onto `NamedSettlement` (which every OTHER
// subsystem in this crate also constructs and would have to carry two dead
// fields), this milestone defines its own `CollapsePlace`, matching
// milestone 2's own precedent of decoupling the graph algorithm's input
// from any particular domain struct (`civ_proximity_adjacency`'s bare
// `(f64, f64)` positions, this module's own doc comment on that function).
// `CollapsePlace` uses `x`/`y: usize` (not `f64`, unlike milestone 2's
// bare positions) because [`civ_settlement_population`] -- which this
// section's step functions call for the migration-headroom/regrowth
// ceiling -- takes grid-index `usize` coordinates, matching
// `SettlementPlacement::x`/`::y`'s own representation.
//
// Because this port's place type is settlements-only (no POI passthrough
// entries to preserve), `civ_collapse_step`/`civ_recovery_growth_step` skip
// the reference's `p.category==='settlement'` filter-and-reassemble dance
// entirely -- every input entry is a settlement, and the output preserves
// input order with failed/abandoned entries dropped, which is exactly what
// the reference's own reassembly produces for the settlement subset of a
// mixed array. This is a structural simplification enabled by this port's
// own type boundary, not a behavior change -- disclosed here per the
// porting-discipline skill rather than silently folded in.
//
// ## The dropped `_K` fallback branch
//
// Both `_civCollapseStep` (line 24802-24803) and `_civRecoveryGrowthStep`
// (line 24854) guard `currentCarryingCapacity` with
// `typeof currentCarryingCapacity==='function'`, matching milestone 1's own
// already-documented precedent (`civ_catchment_pop`'s dropped dead `K`
// fallback, this module's top-of-file doc comment): `currentCarryingCapacity`
// is a hoisted top-level function declaration, always defined, so the
// `_K?...:...` ternary's false branch (`(p.pop||0)*1.05` /
// `(q.pop||1)*2`) never executes in the real reference app. This port's
// step functions always compute the capacity-grounded ceiling via
// [`civ_settlement_population`] -- the caller (a golden test today,
// milestone 5's Godot boundary later) is responsible for supplying real
// `dens`/`field` arrays, the same responsibility milestone 1's own
// `civ_settlement_population` already places on its callers.

/// A settlement as the v0.85 collapse/recovery stepper sees it. See this
/// section's own top-of-block doc comment for why this is a new type
/// rather than [`NamedSettlement`].
///
/// `fortified` mirrors the reference's own persistent `'fortified'` trait
/// (reference: `p.traits.includes('fortified')`) -- distinct from
/// "currently an exchange tier," which [`civ_settlement_stress`]/
/// [`civ_gravity_migrate`] both also treat as fortified
/// (`exchangeTier||fortified` in the reference) without it being recorded
/// on the place itself. Once set (on demotion from an exchange tier,
/// [`civ_collapse_step`]), `fortified` is never cleared -- matching the
/// reference, which never removes a trait once added; only `ruins` clears,
/// on promotion back into an exchange tier ([`civ_recovery_growth_step`]).
///
/// `port` mirrors the reference's `p.traits.includes('port')`, read only by
/// [`civ_apply_recovery`] ("survivors cluster on water", reference line
/// 24631). At this port's own Godot boundary it is
/// `SettlementPlacement::coastal`, which *is* the ocean-port flag the
/// placement pass sets.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CollapsePlace {
    /// `0` is the "unassigned" sentinel, matching every other `tid` field
    /// in this crate ([`civ_assign_tid`]'s own doc comment).
    pub tid: u64,
    pub x: usize,
    pub y: usize,
    pub kind: SettlementKind,
    /// The reference's `p.pop` is a loosely-typed JS number; between steps
    /// it always holds a `Math.round`-ed value (every step function ends by
    /// rounding it), but intermediate per-step math (survivors, migrant
    /// pools) is fractional, so this is `f64` throughout rather than
    /// rounded to an integer type at the struct boundary.
    pub pop: f64,
    pub fortified: bool,
    pub ruins: bool,
    /// `p.traits.includes('port')` -- see this struct's own doc comment.
    pub port: bool,
}

/// `_CIV_COLLAPSE_CHAR_WEIGHTS` keys (reference line 24653-24658) as a
/// closed Rust enum instead of a string lookup with a `mixed` fallback for
/// an unrecognised key -- the fallback is unreachable once the type system
/// only admits the four real values, matching this crate's general
/// preference for parsed types over re-validated strings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CollapseCharacter {
    Trade,
    Disease,
    Conflict,
    Mixed,
}

/// `_CIV_COLLAPSE_CHAR_WEIGHTS`'s per-character weight triple (`wL` trade-
/// dependency-loss, `wD` density/connectivity exposure, `wV` undefended-
/// violence exposure) -- each row sums to 1 (reference comment, line 24651).
#[derive(Debug, Clone, Copy)]
pub struct CollapseCharWeights {
    pub w_l: f64,
    pub w_d: f64,
    pub w_v: f64,
}

impl CollapseCharacter {
    /// `_CIV_COLLAPSE_CHAR_WEIGHTS[character]` (reference lines 24653-24658).
    ///
    /// Which of three stresses a collapse of this character weighs most: trade loss for `Trade`,
    /// density for `Disease`, undefended violence for `Conflict`, a blend for `Mixed`. The values
    /// are the reference's own (each row sums to 1); this port records no measurement behind them
    /// (source not recorded beyond the reference).
    pub fn weights(self) -> CollapseCharWeights {
        match self {
            CollapseCharacter::Trade => CollapseCharWeights {
                w_l: 0.70,
                w_d: 0.05,
                w_v: 0.25,
            },
            CollapseCharacter::Disease => CollapseCharWeights {
                w_l: 0.05,
                w_d: 0.70,
                w_v: 0.25,
            },
            CollapseCharacter::Conflict => CollapseCharWeights {
                w_l: 0.15,
                w_d: 0.05,
                w_v: 0.80,
            },
            CollapseCharacter::Mixed => CollapseCharWeights {
                w_l: 0.35,
                w_d: 0.25,
                w_v: 0.40,
            },
        }
    }

    /// `_CIV_COLLAPSE_MIGRATION_BIAS[character]` (reference line 24663).
    ///
    /// A multiplier on how many people leave rather than die: disease keeps people home (`0.6`),
    /// conflict drives them out (`1.4`), the others are neutral. It scales only the migration rate
    /// ([`civ_mortality_migration_rates`]), never mortality. Values are the reference's; no source
    /// beyond the reference is recorded.
    pub fn migration_bias(self) -> f64 {
        match self {
            CollapseCharacter::Trade => 1.0,
            CollapseCharacter::Disease => 0.6,
            CollapseCharacter::Conflict => 1.4,
            CollapseCharacter::Mixed => 1.0,
        }
    }
}

/// `_CIV_COLLAPSE_MAX_MORTALITY` (reference line 24662): the share of a settlement that dies in one
/// collapse step at full severity and full stress (`severity * stress` both `1`). Used only by
/// [`civ_mortality_migration_rates`]. Value is the reference's; no measurement behind it is recorded.
pub const CIV_COLLAPSE_MAX_MORTALITY: f64 = 0.15;
/// `_CIV_COLLAPSE_MAX_MIGRATION` (reference line 24662): the matching ceiling for the share that
/// leaves, before [`CollapseCharacter::migration_bias`] scales it. Value is the reference's; no
/// measurement behind it is recorded.
pub const CIV_COLLAPSE_MAX_MIGRATION: f64 = 0.25;
/// `_CIV_MIGRATE_BETA` (reference line 24664): gravity-model distance-decay
/// exponent (Zipf 1946 / Ravenstein 1885, literature-typical 1-2).
pub const CIV_MIGRATE_BETA: f64 = 1.5;
/// `_CIV_ABANDON_FLOOR` (reference line 24665): a settlement left under 20 people after a collapse
/// step is dropped as abandoned, counted in `failed`, rather than kept as a tiny place. It is a
/// population, not a share; value is the reference's, with no source recorded for the 20.
pub const CIV_ABANDON_FLOOR: f64 = 20.0;
/// `_CIV_FORTIFIED_BONUS` (reference line 24666): migration destination
/// attractiveness bonus for fortified/exchange-tier centres.
pub const CIV_FORTIFIED_BONUS: f64 = 0.5;

/// A settlement counts as an "exchange tier" nucleus (reference:
/// `kind==='city'||kind==='capital'||kind==='metropolis'`) for both the
/// stress model's fortification default and the gravity model's
/// attractiveness bonus. All three tiers, since `Metropolis` now exists.
fn civ_is_exchange_tier(kind: SettlementKind) -> bool {
    matches!(
        kind,
        SettlementKind::City | SettlementKind::Capital | SettlementKind::Metropolis
    )
}

/// `_CIV_TIER_ORDER.indexOf(kind)` -- every `SettlementKind` variant is
/// listed in [`CIV_TIER_ORDER`], so this never actually falls through to
/// the `expect`.
fn civ_tier_rank(kind: SettlementKind) -> usize {
    CIV_TIER_ORDER
        .iter()
        .position(|&k| k == kind)
        .expect("SettlementKind is exhaustively listed in CIV_TIER_ORDER")
}

// ===================== v0.82: static post-collapse recovery =====================
//
// `_civApplyRecovery` (reference lines 24619-24640), the instant one-shot
// re-weighting behind auto-populate's "Recovery phase" dropdown -- as
// distinct from the v0.85 year-stepped simulator in the rest of this
// module. `TIMELINE_SCOPE.md` §3 point 5 already recorded that the two share
// the tier tables above; this is the only thing the static pass needs that
// the stepper had not already built.
//
// Same structural simplification the stepper's own top-of-block comment
// discloses: this port's place type is settlements-only, so the reference's
// `p.category!=='settlement'` passthrough branch (which pushes POIs through
// untouched) has no input that can reach it and is not reproduced. The
// reference draws from `rng` only *inside* the settlement branch, so a
// settlements-only input consumes exactly one draw per entry either way --
// the RNG stream is unaffected by dropping the branch.

/// [`civ_apply_recovery`]'s `opts`. The reference's only real knob is
/// `opts.dropThresh` (default 18); it is `opts`-overridable there
/// "for testing", and is exposed here for the same reason.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RecoveryOpts {
    /// `opts.dropThresh` (reference line 24621). Only consulted in phases
    /// I/II (`phase<=2`); phases III/IV set the threshold to `0`, which
    /// disables the prune entirely.
    pub drop_thresh: f64,
}

impl Default for RecoveryOpts {
    /// The reference's own default, `opts.dropThresh` = 18 (the value `_civApplyRecovery`
    /// uses when the caller passes no override). Only phases I/II consult it.
    fn default() -> Self {
        Self { drop_thresh: 18.0 }
    }
}

/// `_civApplyRecovery` (reference lines 24619-24640): the v0.82 static
/// post-collapse re-weighting. Every settlement's population is scaled by
/// an independently-drawn fraction inside the phase's band
/// ([`RecoveryPhase::frac_band`]); a nucleus scaled below the labour its
/// tier needs **demotes** to whatever tier its new population actually
/// supports ([`civ_tier_for_population`]), and a former urban nucleus that
/// demotes is marked `ruins` + `fortified` ("its people clustered in the
/// defensible ruins", the reference's own framing). In phases I and II
/// only, a settlement scaled below `opts.drop_thresh` that is neither
/// formerly-urban nor a port is **abandoned** -- dropped from the output.
///
/// Pure and total: phase [`RecoveryPhase::Stable`] is the reference's own
/// `band==null` no-op and returns the input unchanged **without drawing
/// from `rng`**, which is what makes phase 0 byte-identical to not running
/// the pass at all.
///
/// Three details that are load-bearing and easy to get wrong:
///
/// - **`was_urban` includes `Town`.** It is `town|city|capital|metropolis`
///   (reference line 24627), a *wider* set than
///   [`civ_is_exchange_tier`]'s `city|capital|metropolis`. The two are
///   deliberately different predicates in the reference and stay different
///   here.
/// - **The draw happens before the drop test**, so an abandoned settlement
///   still consumes exactly one value from `rng`. Skipping the draw for
///   dropped entries would desynchronise every later consumer of the same
///   stream.
/// - **The `max(8, pop)` floor is applied after the tier decision**, not
///   before: `new_kind`, `demoted` and the drop test all read the *unfloored*
///   rounded population.
pub fn civ_apply_recovery(
    places: &[CollapsePlace],
    phase: RecoveryPhase,
    rng: &mut cartalith_rng::Mulberry32,
    opts: RecoveryOpts,
) -> Vec<CollapsePlace> {
    let Some((lo, hi)) = phase.frac_band() else {
        return places.to_vec();
    };
    if places.is_empty() {
        return Vec::new();
    }
    // Reference line 24621: `(phase<=2) ? (opts.dropThresh ?? 18) : 0`.
    let drop_thresh = if phase.index() <= 2 {
        opts.drop_thresh
    } else {
        0.0
    };

    let mut out: Vec<CollapsePlace> = Vec::with_capacity(places.len());
    for p in places {
        let mut p = *p;
        let frac = lo + (hi - lo) * rng.next_f64();
        let was_urban = matches!(
            p.kind,
            SettlementKind::Town
                | SettlementKind::City
                | SettlementKind::Capital
                | SettlementKind::Metropolis
        );
        let pop = js_round(js_num_or_zero(p.pop) * frac);
        let new_kind = civ_tier_for_population(pop);
        let demoted = civ_tier_rank(new_kind) > civ_tier_rank(p.kind);
        let anchored = was_urban || p.port;
        if drop_thresh > 0.0 && pop < drop_thresh && !anchored {
            continue;
        }
        p.pop = js_max(8.0, pop);
        if demoted {
            p.kind = new_kind;
            if was_urban {
                p.ruins = true;
                p.fortified = true;
            }
        }
        out.push(p);
    }
    out
}

/// `_civSettlementStress` (reference lines 24713-24723): per-settlement
/// stress in `[0,1]`, blending three exposure terms by the active
/// character's weight triple.
///
/// - `L` (trade-dependency loss): how much of the settlement's ORIGINAL
///   (`baseline_norm_b`) betweenness centrality it has lost by this step.
///   `None`/absent (no baseline captured yet -- always true at a
///   simulation's very first step) or a near-zero baseline both give `L=0`
///   ("no loss to measure yet", reference comment line 24711) rather than a
///   division blow-up.
/// - `D` (density/connectivity exposure): half current normalised
///   betweenness, half population rank (`pop / max_pop_now`, capped at 1).
/// - `V` (undefended-violence exposure): `0.3` if fortified (explicit
///   `fortified` trait OR currently an exchange tier), else `1.0`.
///
/// `baseline_norm_b` is a plain caller-supplied `tid -> normB` map --
/// milestone 4's orchestrator is what threads a REAL prior step's own
/// [`CollapseStepResult::norm_b_by_tid`] through as this parameter across a
/// multi-step run (reference: `_civSimulateTimeline`'s own
/// `Object.assign({},opts,{baselineNormB})`, out of this milestone's
/// scope); this function itself is agnostic to where the map came from.
pub fn civ_settlement_stress(
    place: &CollapsePlace,
    norm_b_now: f64,
    baseline_norm_b: Option<&HashMap<u64, f64>>,
    max_pop_now: f64,
    character: CollapseCharacter,
) -> f64 {
    let w = character.weights();
    let b0 = if place.tid != 0 {
        baseline_norm_b.and_then(|m| m.get(&place.tid).copied())
    } else {
        None
    };
    let l = match b0 {
        Some(b) if b > 1e-9 => js_max(0.0, js_min(1.0, 1.0 - (norm_b_now / b))),
        _ => 0.0,
    };
    let pop = js_num_or_zero(place.pop);
    let pop_rank = if max_pop_now > 0.0 {
        js_min(1.0, pop / max_pop_now)
    } else {
        0.0
    };
    let d = js_max(0.0, js_min(1.0, 0.5 * norm_b_now + 0.5 * pop_rank));
    let fortified = place.fortified || civ_is_exchange_tier(place.kind);
    let v = if fortified { 0.3 } else { 1.0 };
    js_max(0.0, js_min(1.0, w.w_l * l + w.w_d * d + w.w_v * v))
}

/// `_civMortalityMigrationRates` (reference lines 24726-24731): stress ×
/// severity × character -> this step's ANNUAL excess-mortality fraction
/// (`m`, of current population) and out-migration fraction (`g`, of
/// SURVIVORS, applied after mortality -- [`civ_collapse_step`] compounds
/// both over `stepYears`, since the calibration in doc §4 is per-year).
///
/// Return type of [`civ_mortality_migration_rates`]; the block above describes
/// that function, not this struct. `m` and `g` are each already clamped to
/// [0, 0.95], so a caller never has to guard a fraction above 95 percent.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MortalityMigrationRates {
    pub m: f64,
    pub g: f64,
}

/// Excess-mortality and out-migration fractions for one step (see the
/// [`MortalityMigrationRates`] block above for the reference function). `m` is
/// `CIV_COLLAPSE_MAX_MORTALITY * severity * stress`; `g` is
/// `CIV_COLLAPSE_MAX_MIGRATION * severity * stress * bias`, `bias` being the
/// character's [`CollapseCharacter::migration_bias`]. Both are clamped to
/// [0, 0.95] through `js_min`/`js_max`, so a NaN input propagates as in JS rather
/// than being absorbed. Never applies the rates itself; [`civ_collapse_step`] does.
pub fn civ_mortality_migration_rates(
    stress: f64,
    severity: f64,
    character: CollapseCharacter,
) -> MortalityMigrationRates {
    let bias = character.migration_bias();
    let m = js_max(
        0.0,
        js_min(0.95, CIV_COLLAPSE_MAX_MORTALITY * severity * stress),
    );
    let g = js_max(
        0.0,
        js_min(0.95, CIV_COLLAPSE_MAX_MIGRATION * severity * stress * bias),
    );
    MortalityMigrationRates { m, g }
}

/// `_civGravityMigrate`'s return shape (reference: `{received, unplaced}`).
///
/// `received[j]` is the migrants place `j` took in (same index as the `places` slice passed in);
/// `unplaced` is what no destination had room for, reported so people are not silently created
/// or lost. The two together must account for every migrant offered.
#[derive(Debug, Clone)]
pub struct GravityMigrateResult {
    pub received: Vec<f64>,
    pub unplaced: f64,
}

/// `_civGravityMigrate` (reference lines 24738-24778): Zipf/Ravenstein
/// gravity-model migration redistribution. Each origin's migrant pool
/// (`migrants_of(i)`) is split across every OTHER place proportional to
/// `headroom(j) * fortifiedBonus(j) / distance(i,j)^β`, up to 4 saturation-
/// aware passes (a destination that saturates mid-split has its capped
/// remainder re-offered to the still-open destinations on the next pass);
/// whatever a step's total remaining headroom can't absorb becomes
/// system-wide unplaced transit/diaspora loss.
///
/// `cap_field` (per-settlement headroom ceiling, persons) and `places` MUST
/// be the same length -- this mirrors the reference's own implicit
/// same-array-position contract (`capField[j]` indexed by the same `j` as
/// `places[j]`), not re-validated here (an index-position mismatch is a
/// caller bug, not a runtime-recoverable condition).
#[allow(clippy::too_many_arguments)]
pub fn civ_gravity_migrate(
    places: &[CollapsePlace],
    migrants_of: impl Fn(usize) -> f64,
    cap_field: &[f64],
    cell_km: f64,
    gw: f64,
    world_wrap: bool,
) -> GravityMigrateResult {
    let n = places.len();
    let mut headroom: Vec<f64> = (0..n)
        .map(|j| {
            js_max(
                0.0,
                js_num_or_zero(cap_field[j]) - js_num_or_zero(places[j].pop),
            )
        })
        .collect();
    let bonus_factor: Vec<f64> = places
        .iter()
        .map(|p| {
            let fortified = p.fortified || civ_is_exchange_tier(p.kind);
            1.0 + if fortified { CIV_FORTIFIED_BONUS } else { 0.0 }
        })
        .collect();

    let mut received = vec![0.0f64; n];
    let mut total_unplaced = 0.0f64;
    for i in 0..n {
        let mut remaining = migrants_of(i);
        // `!(remaining > 0.0)`, not `remaining <= 0.0` -- deliberately also
        // catches NaN (JS `!(remaining>0)` is true for NaN too, matching
        // `remaining>0` false ⇒ skip this origin), where `<= 0.0` would be
        // false for NaN and let a NaN migrant pool fall through instead.
        #[allow(clippy::neg_cmp_op_on_partial_ord)]
        if !(remaining > 0.0) {
            continue;
        }
        // 1/d^β, fixed per origin -- only attractiveness (via `headroom`,
        // which depletes across passes) changes between passes.
        let mut dist_w = vec![0.0f64; n];
        for j in 0..n {
            if j == i {
                continue;
            }
            let mut dx = (places[i].x as f64 - places[j].x as f64).abs();
            if world_wrap {
                dx = js_min(dx, gw - dx);
            }
            let dy = places[i].y as f64 - places[j].y as f64;
            let d_km = js_max(1e-6, js_hypot(dx, dy) * cell_km);
            dist_w[j] = 1.0 / d_km.powf(CIV_MIGRATE_BETA);
        }
        for _pass in 0..4 {
            // Same NaN-inclusive reasoning as the guard above.
            #[allow(clippy::neg_cmp_op_on_partial_ord)]
            if !(remaining > 1e-9) {
                break;
            }
            let mut wsum = 0.0f64;
            let mut weights = vec![0.0f64; n];
            for j in 0..n {
                if j == i {
                    continue;
                }
                let a = headroom[j] * bonus_factor[j];
                if a <= 0.0 {
                    continue;
                }
                let w = a * dist_w[j];
                weights[j] = w;
                wsum += w;
            }
            if wsum <= 0.0 {
                break;
            }
            let mut placed = 0.0f64;
            for j in 0..n {
                if weights[j] <= 0.0 {
                    continue;
                }
                let want = remaining * (weights[j] / wsum);
                let take = js_min(want, headroom[j]);
                received[j] += take;
                headroom[j] -= take;
                placed += take;
            }
            remaining -= placed;
            if placed <= 1e-12 {
                break;
            }
        }
        total_unplaced += js_max(0.0, remaining);
    }
    GravityMigrateResult {
        received,
        unplaced: total_unplaced,
    }
}

/// `_civCollapseStep`'s stats shape (reference:
/// `{died, migrated, unplaced, failed}`, each already `Math.round`-ed
/// except `failed`, which is a plain integer counter).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CollapseStepStats {
    pub died: i64,
    pub migrated: i64,
    pub unplaced: i64,
    pub failed: u32,
}

/// `_civCollapseStep`'s return shape (reference:
/// `{places, stats, normBByTid}`).
///
/// `places` are the survivors after the step (abandoned ones are gone), `stats` the counts for the
/// status line, and `norm_b_by_tid` the centrality baseline the caller must thread into the next
/// step. It never holds a place that was dropped as abandoned.
#[derive(Debug, Clone)]
pub struct CollapseStepResult {
    pub places: Vec<CollapsePlace>,
    pub stats: CollapseStepStats,
    /// Every INPUT settlement's normalised betweenness this step (failed
    /// ones included -- reference comment line 24783: "so the t=0 caller
    /// can seed the baseline for doc §3's 'loss relative to ORIGINAL
    /// centrality'"). Thread unchanged into every subsequent step's
    /// `baseline_norm_b` (milestone 4's job).
    pub norm_b_by_tid: HashMap<u64, f64>,
}

/// `_civCollapseStep` (reference lines 24785-24848): one `step_years`-long
/// collapse step. Rebuilds the proximity graph + betweenness ([`civ_proximity_adjacency`]/
/// [`civ_betweenness_from_adjacency`], milestone 2) from `places`' OWN
/// positions this step (deliberately decoupled from any stale `ways`
/// index, reference comment lines 24668-24670) -- NOT threaded from a
/// previous step's graph. Computes stress/mortality/migration per
/// settlement, redistributes migrants via [`civ_gravity_migrate`],
/// re-derives tiers (demoting -- never promoting -- and marking `ruins`
/// where a former exchange-tier nucleus falls below its floor, milestone
/// 1's [`civ_tier_for_population`]/[`CIV_TIER_ORDER`]), and drops anything
/// under `CIV_ABANDON_FLOOR`.
///
/// `character`/`severity` are required, plain (not `Option`) parameters --
/// matching milestone 1's own established precedent
/// (`civ_settlement_population`'s `norm_b`): the reference's own
/// `opts.character||'mixed'`/`opts.severity!=null?opts.severity:0.5`
/// defaulting is the CALLER's job here, not this function's.
///
/// `k_nearest`/`max_link_km` DO reproduce the reference's own internal
/// defaulting (`opts.kNearest||4`/`opts.maxLinkKm||(cellKm*GW*0.5)`,
/// literally part of `_civCollapseStep`'s own body, not the outer wiring)
/// -- pass `0`/a non-finite-or-non-positive value respectively to get the
/// reference's own default, matching its `||` falsy-fallback exactly
/// (including the reference's own quirk that an explicit `0` also falls
/// back to the default, not a "real" `kNearest=0`).
///
/// `dens`/`field`/`gw`/`gh`/`sea`/`world_wrap`/`map_width_km` feed
/// [`civ_settlement_population`] for the per-settlement migration-headroom
/// ceiling (`capField`, reference lines 24799-24803) -- see this section's
/// own top-of-block doc comment on why the reference's `_K`-null fallback
/// branch is dropped rather than ported.
#[allow(clippy::too_many_arguments)]
pub fn civ_collapse_step(
    places: &[CollapsePlace],
    character: CollapseCharacter,
    severity: f64,
    step_years: u32,
    k_nearest: usize,
    max_link_km: f64,
    baseline_norm_b: Option<&HashMap<u64, f64>>,
    dens: &[f32],
    field: &[f32],
    gw: usize,
    gh: usize,
    sea: f64,
    world_wrap: bool,
    map_width_km: f64,
) -> CollapseStepResult {
    let step_years = step_years.max(1);
    let n = places.len();
    if n == 0 {
        return CollapseStepResult {
            places: Vec::new(),
            stats: CollapseStepStats::default(),
            norm_b_by_tid: HashMap::new(),
        };
    }
    let cell_km = map_width_km / gw as f64;
    let k_nearest = if k_nearest == 0 { 4 } else { k_nearest };
    let max_link_km = if js_truthy_num(max_link_km) {
        max_link_km
    } else {
        cell_km * gw as f64 * 0.5
    };

    let positions: Vec<(f64, f64)> = places.iter().map(|p| (p.x as f64, p.y as f64)).collect();
    let adj = civ_proximity_adjacency(
        &positions,
        k_nearest,
        max_link_km,
        cell_km,
        gw as f64,
        world_wrap,
    );
    let btw_raw = civ_betweenness_from_adjacency(&adj);
    let max_btw = btw_raw.iter().copied().fold(1e-9f64, js_max);
    let norm_b: Vec<f64> = btw_raw.iter().map(|b| b / max_btw).collect();
    let max_pop_now = places
        .iter()
        .map(|p| js_num_or_zero(p.pop))
        .fold(1.0f64, js_max);

    // Headroom ceiling deliberately excludes the trade-derived urban-pool
    // boost (normB:0) -- during collapse, a destination's ability to feed
    // refugees is about local food production, not a network-health
    // figure that's circular in a collapse scenario (reference comment
    // lines 24799-24801).
    let cap_field: Vec<f64> = places
        .iter()
        .map(|p| {
            civ_settlement_population(
                p.kind,
                p.x,
                p.y,
                dens,
                field,
                gw,
                gh,
                sea,
                world_wrap,
                map_width_km,
                0.0,
            )
        })
        .collect();

    let mut died = 0.0f64;
    let mut stayers = vec![0.0f64; n];
    let mut migrant_pool = vec![0.0f64; n];
    for i in 0..n {
        let stress = civ_settlement_stress(
            &places[i],
            norm_b[i],
            baseline_norm_b,
            max_pop_now,
            character,
        );
        let rates = civ_mortality_migration_rates(stress, severity, character);
        let surv_frac = (1.0 - rates.m).powf(f64::from(step_years));
        let mig_frac = 1.0 - (1.0 - rates.g).powf(f64::from(step_years));
        let pop0 = js_num_or_zero(places[i].pop);
        let survivors = pop0 * surv_frac;
        died += pop0 - survivors;
        stayers[i] = survivors * (1.0 - mig_frac);
        migrant_pool[i] = survivors * mig_frac;
    }

    let gm = civ_gravity_migrate(
        places,
        |i| migrant_pool[i],
        &cap_field,
        cell_km,
        gw as f64,
        world_wrap,
    );

    let mut migrated = 0.0f64;
    let mut failed = 0u32;
    let mut out_places: Vec<CollapsePlace> = Vec::with_capacity(n);
    for i in 0..n {
        let mut p = places[i];
        let new_pop = js_round(stayers[i] + gm.received[i]);
        // Counted whether or not the destination survives this step --
        // the migrants genuinely moved, even if their new home also fails
        // this same step (reference: `migrated+=received[i]` happens
        // BEFORE the abandonment check, line 24822-24823).
        migrated += gm.received[i];
        if new_pop < CIV_ABANDON_FLOOR {
            failed += 1;
            continue;
        }
        let new_kind = civ_tier_for_population(new_pop);
        let was_exchange = civ_is_exchange_tier(p.kind);
        // Collapse only ever DEMOTES within a step, never promotes, even if
        // a settlement's new population would nominally clear a higher
        // tier's floor (reference: `demoted` is the only branch that
        // updates `p.kind`; ported exactly, not "corrected" to also allow
        // promotion here).
        let demoted = civ_tier_rank(new_kind) > civ_tier_rank(p.kind);
        p.pop = new_pop;
        if demoted {
            p.kind = new_kind;
            if was_exchange {
                p.ruins = true;
                p.fortified = true;
            }
        }
        out_places.push(p);
    }

    let mut norm_b_by_tid = HashMap::with_capacity(n);
    for i in 0..n {
        if places[i].tid != 0 {
            norm_b_by_tid.insert(places[i].tid, norm_b[i]);
        }
    }

    CollapseStepResult {
        places: out_places,
        stats: CollapseStepStats {
            died: js_round(died) as i64,
            migrated: js_round(migrated) as i64,
            unplaced: js_round(gm.unplaced) as i64,
            failed,
        },
        norm_b_by_tid,
    }
}

/// `_civRecoveryGrowthStep`'s stats shape (reference: `{grew}`): the number of settlements the step
/// processed (the length of the output list; every input is kept, whether or not its population
/// actually rose), for the status line. It reports the step; it does not drive it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RecoveryStepStats {
    pub grew: u32,
}

/// `_civRecoveryGrowthStep`'s return shape (reference: `{places, stats}`): the grown settlements
/// (none are added or dropped, unlike a collapse step) and the [`RecoveryStepStats`] for the step.
#[derive(Debug, Clone)]
pub struct RecoveryStepResult {
    pub places: Vec<CollapsePlace>,
    pub stats: RecoveryStepStats,
}

/// `_civRecoveryGrowthStep` (reference lines 24852-24870): one
/// `step_years`-long logistic (Verhulst 1838) regrowth step toward each
/// settlement's own catchment ceiling ([`civ_settlement_population`], with
/// its CURRENT `kind` -- not any target/promoted kind, so a settlement's
/// growth this step is bounded by what its PRESENT tier's catchment
/// formula supports, matching the reference exactly). Compounds `rate`
/// internally `step_years` times (logistic growth isn't linear in time,
/// reference comment line 24850). Re-derives tiers UPWARD only (never
/// demotes -- the mirror-image restriction to [`civ_collapse_step`]'s
/// demote-only rule), clearing `ruins` on promotion back into an exchange
/// tier. `fortified` is never cleared, even on promotion -- the reference
/// never removes a trait once added; only `ruins` clears (matching real-
/// world "the old fortifications are still there").
///
/// `rate` is a required plain parameter -- the reference's own
/// `opts.rate!=null?opts.rate:0.01` default is the caller's job, matching
/// [`civ_collapse_step`]'s `severity`/`character`.
#[allow(clippy::too_many_arguments)]
pub fn civ_recovery_growth_step(
    places: &[CollapsePlace],
    rate: f64,
    step_years: u32,
    dens: &[f32],
    field: &[f32],
    gw: usize,
    gh: usize,
    sea: f64,
    world_wrap: bool,
    map_width_km: f64,
) -> RecoveryStepResult {
    let step_years = step_years.max(1);
    let mut out = Vec::with_capacity(places.len());
    for &p0 in places {
        let mut q = p0;
        // `q.pop||1` -- read once, reused for both the ceiling floor and
        // the growth loop's starting value (reference: both sites read the
        // same `q.pop||1` expression, before `pop` is ever mutated).
        let pop_or_1 = if js_truthy_num(q.pop) { q.pop } else { 1.0 };
        let ceiling_pop = civ_settlement_population(
            q.kind,
            q.x,
            q.y,
            dens,
            field,
            gw,
            gh,
            sea,
            world_wrap,
            map_width_km,
            0.0,
        );
        let ceiling = js_max(pop_or_1, ceiling_pop);
        let mut pop = pop_or_1;
        for _ in 0..step_years {
            pop += rate * pop * (1.0 - pop / js_max(1.0, ceiling));
        }
        q.pop = js_round(js_max(1.0, pop));
        let new_kind = civ_tier_for_population(q.pop);
        let promoted = civ_tier_rank(new_kind) < civ_tier_rank(q.kind);
        if promoted {
            q.kind = new_kind;
            if civ_is_exchange_tier(new_kind) {
                q.ruins = false;
            }
        }
        out.push(q);
    }
    let grew = out.len() as u32;
    RecoveryStepResult {
        places: out,
        stats: RecoveryStepStats { grew },
    }
}

// ===================== Milestone 4: snapshot data model + orchestrator =====================
//
// `TIMELINE_SCOPE.md` §5 milestone 4 -- the pure orchestrator `_civSimulateTimeline` (reference
// lines 24875-24892) plus the snapshot/diff logic behind `civTimeline`/`civYear`/
// `civSnapshotSave`/`civSnapshotLoad`/`civGotoYear`/`civAddYear`/`civRemoveYear`/`_civYearDiff`
// (reference lines 20563-20662, "Cluster A" in the scope doc). `_civAssignTid`/
// `_civResyncNextTid` are milestone 1's own [`civ_assign_tid`]/[`civ_resync_next_tid`] above, not
// duplicated here -- see [`civ_resync_next_tid_with_timeline`]'s own doc comment for the one
// extension this milestone makes to that pair (folding in snapshot history, which didn't exist to
// scan when milestone 1 was built).
//
// `CivData` itself (the actual mutable `Vec<TimelineSnapshot>` + `year` cursor) lives in
// `cartalith-godot/src/lib.rs` -- `cartalith-civ` stays stateless (`ARCHITECTURE.md`). Every
// function below takes/returns explicit values (a `&mut Vec<TimelineSnapshot>`, a places/ways
// slice, a year) rather than owning any of it, matching the rest of this crate's shape and
// `journey_bridge.rs`'s own precedent of the Godot-side crate owning the actual mutable state
// while the engine crate stays a set of pure functions over it.

/// One recorded timeline year -- reference `civTimeline[i]`, minus the fields its own
/// `civSnapshotSave` never captured (`provinces`/`trade_balances`/`explanations` -- confirmed at
/// reference lines 20596-20604: only `territory`/`places`/`ways` are ever read into a snapshot,
/// `TIMELINE_SCOPE.md` milestone 4's own framing of this).
///
/// `territory` used to be a dense per-cell `Vec<i32>` clone of `CivData::territory` -- one whole
/// raster per recorded year, whatever the year before it held. **Owner ruling 27 (2026-09-06)
/// ended that**: it is now a [`TerritoryFrame`], which records the cells whose owner *changed*
/// and inherits the rest. The reference's own `civSnapshotSave` (line 20598) also stores a sparse
/// `[i, factionId, ...]` pair list, but for a different reason and against a different baseline --
/// it is sparse against *unowned*, once, to shrink its `.zip`; this is sparse against the
/// *previous recorded year*, which is the redundancy the ruling names ("if a position doesn't
/// change for 50 years that's 50 datapoints we do not need").
///
/// Measured before the change, on this machine, 2 048 x 1 311 (the shipped default world),
/// host-polled resident memory: **10.32 MiB per recorded year**, of which the raster is
/// 10.24 MiB and `settlements`+`ways` together are ~84 KB. One default collapse run records 11
/// years and cost **113 MiB**. See this module's [`civ_territory_at`] for the reconstruction, and
/// [`TERRITORY_KEYFRAME_INTERVAL`] for what bounds a scrub.
///
/// [`civ_snapshot_load`] still reproduces the reference's own "fill with 0, then paint what the
/// snapshot recorded" restore semantics regardless of storage shape -- that is the contract, and
/// it did not move.
#[derive(Debug, Clone, PartialEq)]
pub struct TimelineSnapshot {
    pub year: i64,
    pub territory: TerritoryFrame,
    pub settlements: Vec<NamedSettlement>,
    pub ways: Vec<Way>,
    /// [`CollapsePlace::fortified`]/[`CollapsePlace::ruins`] for the settlements in THIS
    /// entry's `settlements`, keyed by `tid` -- written only by the collapse/recovery run
    /// (`cartalith-godot`'s `timeline_bridge::run_collapse_simulation`), one entry per
    /// settlement that step left standing. See [`CollapseFlags`] for why this is a side
    /// table here rather than two fields on [`NamedSettlement`].
    ///
    /// **A missing `tid` means "not recorded", never "not fortified, not ruined".** A year
    /// written from live state (`civ_add_year`, the run's own anchor years, a project load)
    /// holds an empty map: live settlements carry no such status, so there is nothing true
    /// to write. [`civ_snapshot_save`] empties it on every overwrite, because the flags
    /// describe the `settlements` list stored beside them and an overwrite replaces that
    /// list.
    ///
    /// **Saved since 2026-11-12** as `TimelineYearDto::collapse_flags` (`SAVEFILE_COMPAT.md` §10.1):
    /// a year with no entry is written without the member, and a reload gives back exactly the
    /// entries that were there, so a missing `tid` is still "not recorded", never a false `false`.
    /// Landmark generation (Ruin, Destroyed fortress) reads it, which is why it is persisted.
    pub collapse_flags: BTreeMap<u64, CollapseFlags>,
    /// The roster institutions and place-editor overrides in force when THIS year was recorded
    /// from live state (`MILITARY_MANPOWER_SCOPE.md` §5.7's last gap; see [`YearRecord`]).
    ///
    /// **Each member is `None` until a recorder writes it, and `None` means "not recorded --
    /// read today's", never "no institutions" or "no overrides".** A year written by the
    /// collapse/recovery run, by a project saved before this field existed, or by anything
    /// that is not [`civ_snapshot_set_record`] holds the default. [`civ_snapshot_save`] resets
    /// it on every overwrite, because the record describes the `settlements` list stored
    /// beside it and an overwrite replaces that list.
    pub record: YearRecord,
}

/// One faction's two institution keys as they stood when a year was recorded -- exactly the
/// two roster fields the military reading consumes (`civ_military_bridge`'s manpower model:
/// `ag_tech` through `civ_ag_tech_by_key`, `government` straight into the fiscal term).
///
/// The strings are the roster's own keys, stored verbatim and **not validated here**: an unknown
/// key is read exactly as the live roster reads one (`civ_ag_tech_by_key` falls back to its
/// documented default), so a recorded year can never be stricter than today's. Must never hold
/// a display label.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct YearFactionInstitutions {
    /// `FactionEntry::ag_tech`.
    pub ag_tech: String,
    /// `FactionEntry::government`.
    pub government: String,
}

/// One settlement's place-editor overrides as they stood when a year was recorded -- the four
/// `PlaceExtras` fields the military reading consumes (`civ_military_bridge::defences_of`:
/// `walls`, `age`, the `"fortified"` trait, `specialisation`). The editor's other fields
/// (history, culture, rules preset, variant) feed the drawn town, not the military reading, and
/// are deliberately not recorded here.
///
/// `walls`/`age` keep the editor's own tri-state: `None` is "auto", which is a real answer that
/// differs from `Some(false)` / any age.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct YearPlaceOverride {
    /// `PlaceExtras::walls` (`None` = auto).
    pub walls: Option<bool>,
    /// `PlaceExtras::age` (`None` = auto-inferred from population).
    pub age: Option<u32>,
    /// `PlaceExtras::traits`, in the editor's own insertion order.
    pub traits: Vec<String>,
    /// `PlaceExtras::specialisation`; empty is the reference's `"none"`.
    pub specialisation: String,
}

/// What a recorded year remembers about the world's institutions -- the two inputs MM-8's
/// military reading used to take from today (`MILITARY_MANPOWER_SCOPE.md` §5.7), now optional
/// per year. Owner-visible effect: a government changed *after* a year was recorded no longer
/// moves that year's reading.
///
/// **Two members, two independent `Option`s, because a record can honestly hold one without the
/// other** (a hand-edited or second-implementation project file may carry either key). `None`
/// is "not recorded: read today's" and must never be written as an empty list / empty map,
/// which would mean "recorded: no factions / no overrides" -- the `MISTAKES.md` rule against
/// encoding no value as a plausible one.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct YearRecord {
    /// Per faction, indexed by faction id (index 0 is the reference's "Unclaimed" row, kept so
    /// the index IS the id). A faction id at or past the end was added after the record and
    /// reads today's.
    pub institutions: Option<Vec<YearFactionInstitutions>>,
    /// Per settlement `tid`. **Only settlements that carried a non-default override appear**;
    /// within a `Some` map an absent `tid` is a recorded "no override" (not "unknown").
    pub place_overrides: Option<BTreeMap<u64, YearPlaceOverride>>,
}

/// Writes `record` onto the recorded year `year` (the live-state recorder's second step, after
/// [`civ_snapshot_save`], which resets it). Returns `false` and changes nothing when `year` is
/// not recorded. Must never be called for a year whose `settlements` were not just taken from
/// the live state `record` was read beside, or the record describes a different list.
pub fn civ_snapshot_set_record(
    timeline: &mut [TimelineSnapshot],
    year: i64,
    record: YearRecord,
) -> bool {
    match timeline.iter_mut().find(|s| s.year == year) {
        Some(s) => {
            s.record = record;
            true
        }
        None => false,
    }
}

/// One settlement's collapse/recovery status in one recorded year -- the two
/// [`CollapsePlace`] fields `NamedSettlement` has no room for.
///
/// **Why a per-`(year, tid)` side table on [`TimelineSnapshot`], not new fields on
/// [`NamedSettlement`]** (SP-3's builder call, 2026-09-23; `OUTSTANDING_WORK.md` §2.3 names
/// both options and leaves it to the builder). Measured, not guessed:
/// `git grep -n "NamedSettlement {" -- crates` gave **59** hits across **22** files (the
/// placement pipeline, roads, labels, landmarks, trade, urban, five golden-parity test files,
/// seven `cartalith-godot` bridges); `git grep -n "TimelineSnapshot {" -- crates` gave **15**
/// across **3** files (`timeline.rs`, `project_bridge.rs`, `timeline_bridge.rs`). Widening
/// `NamedSettlement` would put two fields on every one of those 59 whose only honest value is
/// "unknown" -- the placement pass, the Settlement tool and the golden fixtures never run a
/// collapse; one of the 59 (`named_settlement_from_collapse_place`) is the only site that
/// would know a real value -- so the rest would either write a plausible-looking `false` (the `MISTAKES.md`
/// "never encode no value as a plausible value" row) or carry an `Option` nobody but this
/// feature reads. Only one writer knows the status (the collapse/recovery run), so the status
/// lives beside the one list that writer produces, and absence stays absence.
///
/// Consequence stated rather than hidden: a second collapse run still seeds every settlement
/// `fortified: false, ruins: false` (`timeline_bridge::collapse_place_from_named_settlement`),
/// exactly as before this table existed -- it reads live `NamedSettlement`s, which still carry
/// neither. Seeding a run from the recorded flags would change the stepper's stress/migration
/// output (`fortified` lowers `V` and raises the migration pull) and was not in scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CollapseFlags {
    pub fortified: bool,
    pub ruins: bool,
}

/// How many consecutive [`TerritoryFrame::Delta`] entries may follow one
/// [`TerritoryFrame::Key`] before [`civ_snapshot_save`] is forced to record a whole raster again.
///
/// **This is a scrub-cost bound, not a compression choice.** Reconstructing year *N*
/// ([`civ_territory_at`]) clones the nearest earlier keyframe and replays every delta between it
/// and *N*, so with no keyframes at all a late year would replay from the beginning of the
/// timeline -- which is exactly what makes a dragged year cursor unusable. The interval caps that
/// replay at this many deltas.
///
/// **64, measured.** At the shipped default world the raster clone alone is 10.24 MiB, and a full
/// 64-delta chain where *every* delta is the largest one this encoder will store (just under half
/// the cells, the point past which it writes a keyframe instead) reconstructs in the low
/// milliseconds -- see this module's `keyframe_interval_bounds_the_scrub` test, which measures the
/// worst chain this constant admits rather than a typical one. Against memory, the interval is
/// what bounds the pathological case: a timeline written in year order at this port's own
/// 2 000-entry cap holds at most `2000 / 64` = 31 keyframes.
///
/// **It bounds the run at write time, and an insert can lengthen an existing one.** Recording a
/// year *between* two entries that already form a delta chain adds one link to that chain without
/// re-encoding everything after it. Each such insert costs one extra replay step; reaching a
/// chain materially longer than the interval takes as many mid-chain inserts. Stated rather than
/// claimed away: the guarantee is on what this encoder writes, not on what a later insert leaves.
pub const TERRITORY_KEYFRAME_INTERVAL: usize = 64;

/// One recorded year's territory raster: either the whole thing, or the cells that differ from
/// another recorded year's.
///
/// **The base year is explicit, not positional.** A `Delta` names the year it is a difference
/// against, so a frame means the same thing wherever it sits in the timeline -- cloning one from
/// year A into year B reproduces A's raster at B, which is what a caller carrying territory
/// forward unchanged actually wants. A positional "difference against whatever precedes me"
/// encoding would silently change meaning on every insert, and `civ_snapshot_save` inserts.
///
/// **What still has to be repaired on a write:** overwriting or removing year *Y* invalidates the
/// frame of the entry *immediately after* it, because that entry's base is `Y` and `Y`'s raster
/// just moved. [`civ_snapshot_save`] and [`civ_timeline_remove`] both materialise that successor
/// before touching `Y` and re-encode it afterwards, so its reconstructed raster is preserved
/// byte-for-byte -- and because it is preserved, every entry further along the chain stays valid
/// without being touched. Nothing else in the timeline can name `Y` as a base.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TerritoryFrame {
    /// The whole raster, one `i32` per cell, row-major -- what every entry used to hold.
    Key(Vec<i32>),
    /// `(cell index, new owner)` for every cell whose owner differs from `base_year`'s
    /// reconstructed raster, ascending by index. An **empty** `cells` is the common case and the
    /// point of the ruling: it means this year's territory is identical to `base_year`'s.
    Delta { base_year: i64, cells: Vec<(u32, i32)> },
}

impl TerritoryFrame {
    /// The frame a year with no territory at all carries -- a zero-length raster, which is what
    /// `TimelineDoc`'s own "a year recorded no territory" case (`SAVEFILE_COMPAT.md` §10.2)
    /// deserialises to and what [`civ_snapshot_load`] reads as "paint nothing".
    ///
    /// A `Key` of length zero rather than an empty `Delta`: "there is no raster here" is a
    /// statement about this year, not a claim that it matches some other year.
    pub fn empty() -> Self {
        TerritoryFrame::Key(Vec::new())
    }

    /// Whether this frame stands on its own (`Key`) rather than depending on another year.
    ///
    /// The test that decides what a write may leave in place: a `Delta` must have its `base_year`
    /// present and reconstructable, a `Key` needs nothing else. It never reads the raster, so it is
    /// `true` for an empty `Key` too ([`TerritoryFrame::empty`]).
    pub fn is_key(&self) -> bool {
        matches!(self, TerritoryFrame::Key(_))
    }

    /// The bytes this frame's own heap allocation holds -- what the ruling's memory claim is
    /// actually about. Excludes the enum's inline size, which is per-entry and constant.
    pub fn heap_bytes(&self) -> usize {
        match self {
            TerritoryFrame::Key(k) => k.len() * std::mem::size_of::<i32>(),
            TerritoryFrame::Delta { cells, .. } => cells.len() * std::mem::size_of::<(u32, i32)>(),
        }
    }
}

/// `_civYearDiff`'s return shape (reference lines 20580-20595), minus `curEntry`/`prevEntry` --
/// the reference keeps those around for its own UI convenience (rendering an overlay straight off
/// them); this port's callers already hold the timeline vec [`civ_year_diff`] was given, so they
/// index into it themselves rather than this pure function cloning two whole snapshots into its
/// answer.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct YearDiff {
    pub present: BTreeSet<u64>,
    pub removed: BTreeSet<u64>,
    pub added: BTreeSet<u64>,
}

/// Collects a snapshot's place+way tids into one set (reference `tidsOf`, lines 20585-20588).
/// `0` (the unassigned sentinel) is never inserted -- matching the reference's own `p.tid!=null`
/// guard (an object nothing ever stamped a real tid onto contributes nothing to the diff, though
/// in practice every entry reaching a snapshot already carries one -- this port assigns eagerly,
/// see this module's own top-of-file doc comment).
fn civ_snapshot_tids(snap: &TimelineSnapshot) -> BTreeSet<u64> {
    let mut s = BTreeSet::new();
    for p in &snap.settlements {
        if p.tid != 0 {
            s.insert(p.tid);
        }
    }
    for w in &snap.ways {
        if w.tid != 0 {
            s.insert(w.tid);
        }
    }
    s
}

/// `_civYearDiff` (reference lines 20580-20595): diffs `year`'s snapshot against the
/// chronologically-previous recorded year (by `.year`, not by array position -- `timeline` need
/// not already be sorted; this function sorts its own working copy of references, matching the
/// reference's own `[...civTimeline].sort(...)` before searching). No entry for `year` gives an
/// empty `present` (an absent `cur`, reference `idx<0?...:null` -> `tidsOf(null)` -> empty set);
/// no chronologically-earlier entry gives an empty `prev` the same way -- both are legitimate
/// outcomes (the very first recorded year has no predecessor), not errors.
///
/// This port has no memoization cache (reference `_civYearDiffCacheYear`/`_civYearDiffCache`) --
/// diffing two small `BTreeSet`s is cheap enough that inventing a cache the caller didn't ask for
/// would just be a second source of staleness bugs (the reference's own cache needs an explicit
/// `_civYearDiffInvalidate()` call at every one of five call sites to stay correct). A caller that
/// wants memoization can add it at the `CivData` boundary, keyed the same way the reference's own
/// invalidation trigger already implies: "call this again after `civ_snapshot_save`/
/// `civ_add_year`/`civ_remove_year` changes the timeline."
pub fn civ_year_diff(timeline: &[TimelineSnapshot], year: i64) -> YearDiff {
    let mut sorted: Vec<&TimelineSnapshot> = timeline.iter().collect();
    sorted.sort_by_key(|s| s.year);
    let idx = sorted.iter().position(|s| s.year == year);
    let cur = idx.map(|i| sorted[i]);
    let prev = idx.filter(|&i| i > 0).map(|i| sorted[i - 1]);
    let present = cur.map(civ_snapshot_tids).unwrap_or_default();
    let prev_tids = prev.map(civ_snapshot_tids).unwrap_or_default();
    let removed: BTreeSet<u64> = prev_tids.difference(&present).copied().collect();
    let added: BTreeSet<u64> = present.difference(&prev_tids).copied().collect();
    YearDiff {
        present,
        removed,
        added,
    }
}

/// One contiguous stretch of years during which a settlement (identified by
/// its stable `tid`, [`civ_assign_tid`]'s own key) was recorded as belonging
/// to one faction.
///
/// New surface, not a port -- the legacy HTML has no per-settlement
/// ownership-history readout to cite a reference line for
/// (`DECISIONS.md` §7d, "genuinely new capability"; `cartalith-porting-
/// discipline`'s own carve-out for exactly this case).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OwnershipSpan {
    pub start_year: i64,
    /// `None` means "still current" -- the settlement was present, under
    /// `faction_id`, in the timeline's own most-recently-recorded year.
    /// Never a magic year value standing in for "no end" (`MISTAKES.md`'s
    /// "omit the key, don't marshal a plausible-looking value" rule, applied
    /// here as `Option` rather than a sentinel `i64`).
    pub end_year: Option<i64>,
    pub faction_id: i32,
}

/// Derives contiguous ownership spans for one settlement (`tid`) from every
/// recorded [`TimelineSnapshot`], in year order (`TIMELINE_SCOPE.md`/the
/// Settlement Editor's own "Political history" tab, `lazy-riding-piglet.md`
/// Batch C).
///
/// Purely additive: reads `timeline` and `tid`, writes nothing, holds no
/// state anywhere -- structurally incapable of moving a golden, since no
/// golden-parity test exercises a UI-derived readout function that mutates
/// nothing it is handed.
///
/// **Cost, checked rather than assumed** (`lazy-riding-piglet.md`'s own
/// instruction not to default to `TradeStore`'s whole-network-then-filter
/// shape without checking): this walks every recorded year once
/// (`O(years)`) and, per year, scans that year's own `settlements` once
/// (`O(settlements)`) -- a linear search for one `tid`, not a reconstruction
/// of anything. `TimelineDoc`'s own recorded-year cap is 2 000
/// (`SAVEFILE_COMPAT.md` §10.2) and a settlement roster runs to a few
/// hundred at most, so the worst case here is on the order of `2000 * a few
/// hundred` simple field comparisons -- nowhere near the cost that made
/// `TradeStore` batch its whole network up front. This is genuinely
/// per-settlement, the way [`civ_food_shed`](crate::trade::civ_food_shed)
/// is genuinely per-settlement: run fresh on every call, never cached.
///
/// **Reads `NamedSettlement::placement::faction`, not the `territory`
/// raster.** The two are kept in sync at every write site that can move one
/// without the other (`civ_roster_bridge::FactionRoster::remove_last` clears
/// a removed faction from both a settlement's own `faction` field and every
/// `territory` cell in the same pass) -- so the settlement's own recorded
/// faction is the direct, already-correct answer to "who owned this
/// settlement," and reading it avoids reconstructing a
/// [`TerritoryFrame`] delta chain ([`civ_territory_at`]) and then indexing
/// into it by cell, for no different an answer.
///
/// A year in which `tid` is absent from that year's `settlements` (not yet
/// founded, destroyed, or simply a year nobody recorded) is a gap: it neither
/// extends nor is covered by any span. Two consecutive appearances under the
/// same faction are one span; the moment the recorded faction differs, the
/// old span closes (`end_year` = the last year still under the old faction)
/// and a new one opens. `tid == 0` (the unassigned sentinel, matching JS's
/// `tid==null`) names no real settlement and returns empty, matching every
/// other `tid`-keyed lookup in this module (e.g. [`civ_snapshot_tids`]'s own
/// `p.tid != 0` guard).
pub fn civ_settlement_ownership_periods(
    timeline: &[TimelineSnapshot],
    tid: u64,
) -> Vec<OwnershipSpan> {
    if tid == 0 || timeline.is_empty() {
        return Vec::new();
    }
    let mut sorted: Vec<&TimelineSnapshot> = timeline.iter().collect();
    sorted.sort_by_key(|s| s.year);
    let last_recorded_year = sorted
        .last()
        .expect("checked non-empty above")
        .year;

    // `open` is the span currently being extended, if any: `(start_year,
    // faction_id)`. `open_last_year` is the most recent year that span was
    // actually observed at -- distinct from "the year just visited", which
    // is exactly what lets a gap (an absent year) be told apart from a
    // same-faction re-appearance: walking EVERY sorted snapshot (not just
    // the years `tid` appears in) is what makes an absence visible at all.
    let mut spans: Vec<OwnershipSpan> = Vec::new();
    let mut open: Option<(i64, i32)> = None;
    let mut open_last_year: i64 = 0;
    for snap in &sorted {
        let faction = snap
            .settlements
            .iter()
            .find(|s| s.tid == tid)
            .map(|s| s.placement.faction);
        match (faction, open) {
            (Some(f), None) => {
                open = Some((snap.year, f));
                open_last_year = snap.year;
            }
            (Some(f), Some((_, cur_f))) if cur_f == f => {
                open_last_year = snap.year;
            }
            (Some(f), Some((start, cur_f))) => {
                spans.push(OwnershipSpan {
                    start_year: start,
                    end_year: Some(open_last_year),
                    faction_id: cur_f,
                });
                open = Some((snap.year, f));
                open_last_year = snap.year;
            }
            (None, Some((start, cur_f))) => {
                spans.push(OwnershipSpan {
                    start_year: start,
                    end_year: Some(open_last_year),
                    faction_id: cur_f,
                });
                open = None;
            }
            (None, None) => {}
        }
    }
    if let Some((start, faction_id)) = open {
        let end_year = if open_last_year == last_recorded_year {
            None
        } else {
            Some(open_last_year)
        };
        spans.push(OwnershipSpan {
            start_year: start,
            end_year,
            faction_id,
        });
    }
    spans
}

/// One recorded year's population and tier for one settlement (`tid`) --
/// [`civ_settlement_population_trajectory`]'s own element type.
///
/// New surface, not a port -- same carve-out as [`OwnershipSpan`]
/// (`DECISIONS.md` §7d, "genuinely new capability").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PopulationPoint {
    pub year: i64,
    pub pop: u32,
    pub kind: SettlementKind,
    /// That year's [`TimelineSnapshot::collapse_flags`] entry for this `tid` -- `None` when the
    /// year was not written by a collapse/recovery run (the map's own absence rule), never a
    /// defaulted `false`/`false`.
    pub flags: Option<CollapseFlags>,
}

/// Derives a settlement's (`tid`) population/tier trajectory from every
/// recorded [`TimelineSnapshot`], in year order -- the population/tier
/// sibling of [`civ_settlement_ownership_periods`] (same file, same
/// "derived on demand, holds no new state" shape `civ_food_shed`
/// establishes for this crate's timeline-derived accessors).
///
/// **Flat per-year, not collapsed into spans -- the opposite shape from
/// ownership, and deliberately so.** Ownership is categorical and a reader
/// only cares about *when it changed*, so collapsing consecutive
/// same-faction years into one span loses nothing anyone wants to see.
/// Population is continuous and moves almost every recorded year --
/// generation draws it with per-settlement variance
/// (`name_and_populate_settlements_with_rng`'s own `0.8 + rng()*0.4` term),
/// and every later step (growth, famine, war attrition,
/// [`civ_apply_recovery`]) can move it again -- so a chart of *this*
/// trajectory is drawn from the numbers themselves, not from when a
/// threshold was crossed. Collapsing to tier-change spans (as ownership
/// does for faction) would keep the tier but throw away the population
/// value entirely, which is the one thing a line/step chart needs every
/// point for. A caller that wants tier-change spans can still derive them
/// from this flat list (group consecutive equal `kind`s) with no
/// information lost; the reverse -- recovering the population curve from
/// spans -- would not be possible, so the flat list is the strictly more
/// useful shape to return.
///
/// Same absence rule as [`civ_settlement_ownership_periods`]: a year in
/// which `tid` is absent from that year's `settlements` (not yet founded,
/// destroyed, or simply an unrecorded year) contributes no point -- never
/// carried forward, never a synthesized zero. A UI drawing this as a
/// line/step chart should break the line across such a gap, not connect
/// through one, the same way the Political History tab already breaks an
/// ownership span there. `tid == 0` (the unassigned sentinel) returns
/// empty, matching every other `tid`-keyed lookup in this module.
///
/// **Cost**: the same shape as `civ_settlement_ownership_periods` -- an
/// `O(years)` outer walk, and per year an `O(settlements)` linear scan for
/// one `tid`. See that function's own doc comment for the bound
/// (`TimelineDoc`'s 2 000-year cap, `SAVEFILE_COMPAT.md` §10.2) this relies
/// on to stay cheap enough to run fresh on every call, uncached.
pub fn civ_settlement_population_trajectory(
    timeline: &[TimelineSnapshot],
    tid: u64,
) -> Vec<PopulationPoint> {
    if tid == 0 || timeline.is_empty() {
        return Vec::new();
    }
    let mut sorted: Vec<&TimelineSnapshot> = timeline.iter().collect();
    sorted.sort_by_key(|s| s.year);
    sorted
        .iter()
        .filter_map(|snap| {
            snap.settlements
                .iter()
                .find(|s| s.tid == tid)
                .map(|s| PopulationPoint {
                    year: snap.year,
                    pop: s.pop,
                    kind: s.placement.kind,
                    flags: snap.collapse_flags.get(&tid).copied(),
                })
        })
        .collect()
}

/// `civSnapshotSave` (reference lines 20596-20606): captures `territory`/`settlements`/`ways` --
/// the live, always-current civ state -- into (or over) `timeline`'s entry for `year`, then
/// re-sorts by year (reference: `civTimeline.sort((a,b)=>a.year-b.year)`).
///
/// `tid` assignment is the CALLER's job here, not this function's -- the reference's own
/// `civSnapshotSave` calls `_civAssignTid` on every place/way as it copies them (lines
/// 20599-20600), lazily stamping anything untouched so far; this port assigns eagerly instead, at
/// placement/road-generation time (`compute_civilisation`) and at every manual-insertion point
/// (`civ_tools_bridge::drop_settlement`) -- see this module's own top-of-file doc comment for the
/// full decision. By the time anything reaches this function, every settlement/way it's handed
/// already carries a real `tid`.
///
/// **It still takes a whole raster and it still stores the whole truth** -- owner ruling 27
/// changed only how that truth is *held*. The `Vec<i32>` handed in is encoded to a
/// [`TerritoryFrame`] against the chronologically-previous recorded year; `civ_territory_at(…,
/// year)` returns exactly the vec that was passed, for every year, always.
///
/// **This is meant to be the only encoder** -- the keyframe run-length and the successor repair
/// below are correct only if one function owns them, so a raster must not be turned into a frame
/// anywhere else. Checked on 2026-09-06 with
/// `git grep -n -E "\.territory = |territory: (cartalith_civ::timeline::)?TerritoryFrame"
/// -- 'crates/*'`: every hit outside this function's own three assignments is either a
/// `#[cfg(test)]` literal building a fixture by hand, or `CivData::territory` (the live grid,
/// a different field with the same name). That is what was searched and what it found -- not a
/// guarantee that a future caller cannot add one.
pub fn civ_snapshot_save(
    timeline: &mut Vec<TimelineSnapshot>,
    year: i64,
    territory: Vec<i32>,
    settlements: Vec<NamedSettlement>,
    ways: Vec<Way>,
) {
    // Sorted FIRST, not last: everything below reasons about "the entry before this year" and
    // "the entry after it", and both are position queries. The reference sorts after its own
    // write (line 20605); sorting first and inserting in place is the same postcondition.
    timeline.sort_by_key(|s| s.year);

    // The successor's frame is a difference against THIS year's raster, which is about to move.
    // Materialise what it currently reconstructs to, before anything is written.
    let succ = timeline
        .iter()
        .position(|s| s.year > year)
        .filter(|&i| !timeline[i].territory.is_key());
    let succ_raster = succ.and_then(|i| civ_territory_at(timeline, timeline[i].year));

    let frame = encode_territory_frame(timeline, year, territory);
    match timeline.iter_mut().find(|s| s.year == year) {
        Some(existing) => {
            existing.territory = frame;
            existing.settlements = settlements;
            existing.ways = ways;
            // The flags described the list just replaced; see `TimelineSnapshot::collapse_flags`.
            existing.collapse_flags.clear();
            // Likewise the institutions record: it described the replaced list. The caller
            // that recorded from live state re-attaches one via `civ_snapshot_set_record`.
            existing.record = YearRecord::default();
        }
        None => timeline.push(TimelineSnapshot {
            year,
            territory: frame,
            settlements,
            ways,
            collapse_flags: BTreeMap::new(),
            record: Default::default(),
        }),
    }
    timeline.sort_by_key(|s| s.year);

    if let (Some(_), Some(raster)) = (succ, succ_raster) {
        // Re-found by year, not reused by index: the insert above may have shifted it.
        if let Some(i) = timeline.iter().position(|s| s.year > year) {
            let y = timeline[i].year;
            let frame = encode_territory_frame(timeline, y, raster);
            timeline[i].territory = frame;
        }
    }
}

/// Picks a [`TerritoryFrame`] for `raster` at `year`, against whatever `timeline` already holds
/// at the chronologically-previous recorded year. `timeline` must already be sorted; `year` may
/// or may not already have an entry (this is called for both an overwrite and an insert, and the
/// entry at `year` itself is never consulted -- only the one before it).
///
/// Five conditions force a [`TerritoryFrame::Key`], and each is a case where a delta would be
/// wrong or would not pay:
///
/// 1. **No earlier recorded year.** There is nothing to be a difference against.
/// 2. **The earlier year's raster does not reconstruct** (a chain this function's own invariants
///    say cannot happen -- but reading it back as "no change" would be the plausible-looking
///    noise `SAVEFILE_COMPAT.md` §18.4 is written against, so it stores the truth instead).
/// 3. **A different cell count.** A grid resize makes "cell 12 changed" meaningless.
/// 4. **More than `u32::MAX` cells** -- past what a delta's index can address. Unreachable at the
///    8 192 resolution preset (67 M cells), guarded rather than assumed.
/// 5. **The delta is not smaller.** `(u32, i32)` is 8 bytes against 4 for a cell, so a delta pays
///    only below half the cells; past that a keyframe is both smaller and cheaper to read.
///
/// And one more that is about time rather than size: a run of [`TERRITORY_KEYFRAME_INTERVAL`]
/// deltas since the last keyframe forces the next one, which is what bounds a scrub.
fn encode_territory_frame(
    timeline: &[TimelineSnapshot],
    year: i64,
    raster: Vec<i32>,
) -> TerritoryFrame {
    let Some(prev) = timeline.iter().rev().find(|s| s.year < year) else {
        return TerritoryFrame::Key(raster);
    };
    if raster.len() > u32::MAX as usize {
        return TerritoryFrame::Key(raster);
    }
    // Deltas since the last keyframe, counted backwards from `prev` inclusive. `>=` and not `>`:
    // `prev` itself being the interval-th delta means this write is the one that must break the
    // run.
    let run = timeline
        .iter()
        .rev()
        .skip_while(|s| s.year > prev.year)
        .take_while(|s| !s.territory.is_key())
        .count();
    if run >= TERRITORY_KEYFRAME_INTERVAL {
        return TerritoryFrame::Key(raster);
    }
    let Some(base) = civ_territory_at(timeline, prev.year) else {
        return TerritoryFrame::Key(raster);
    };
    if base.len() != raster.len() {
        return TerritoryFrame::Key(raster);
    }
    let mut cells: Vec<(u32, i32)> = Vec::new();
    for (i, (&b, &v)) in base.iter().zip(raster.iter()).enumerate() {
        if b != v {
            cells.push((i as u32, v));
        }
    }
    // 8 bytes a cell against 4: a delta touching half the raster is already the same size, and
    // one touching more is bigger. `* 2` rather than a byte comparison so the two `size_of`s
    // cannot drift apart from the constant.
    if cells.len() * std::mem::size_of::<(u32, i32)>()
        >= raster.len() * std::mem::size_of::<i32>()
    {
        return TerritoryFrame::Key(raster);
    }
    cells.shrink_to_fit();
    TerritoryFrame::Delta { base_year: prev.year, cells }
}

/// `year`'s entry, by binary search where the timeline is sorted (which every write path in this
/// module keeps it) and by a linear scan otherwise.
///
/// **This exists because the linear scan was the whole cost.** [`civ_territory_at`] walks up to
/// [`TERRITORY_KEYFRAME_INTERVAL`] links, and a `find` per link made a reconstruction
/// O(interval x entries) -- measured on a 2 048 x 1 311 world with a real painted change per
/// year, a year-cursor drag went from a **1.64 ms** median at 200 recorded years to **3.30 ms**
/// at 400, with a 23.6 ms worst sample. Linear in the chain, quadratic in the timeline. The
/// `Err` arm keeps the function honest for a caller holding an unsorted slice: it costs an
/// O(entries) scan only when the binary search misses, which on a sorted timeline means the year
/// is genuinely absent.
fn civ_timeline_find(timeline: &[TimelineSnapshot], year: i64) -> Option<&TimelineSnapshot> {
    match timeline.binary_search_by_key(&year, |s| s.year) {
        Ok(i) => Some(&timeline[i]),
        Err(_) => timeline.iter().find(|s| s.year == year),
    }
}

/// The whole territory raster `year` recorded, rebuilt from its [`TerritoryFrame`] chain -- the
/// exact `Vec<i32>` that was handed to [`civ_snapshot_save`] for that year, which is the property
/// owner ruling 27 makes the test.
///
/// `None` for a year with no entry -- and also, deliberately, for a chain that cannot be walked
/// (a base year that is not recorded, or a cycle). Those are corruption, not "no territory": a
/// reader that got an empty raster back would paint an unowned world over a world with owners and
/// nothing would fail. [`civ_snapshot_load`]'s own contract already distinguishes the two.
///
/// Cost is one raster clone plus at most [`TERRITORY_KEYFRAME_INTERVAL`] delta replays.
pub fn civ_territory_at(timeline: &[TimelineSnapshot], year: i64) -> Option<Vec<i32>> {
    // Walk back to a keyframe, collecting the deltas to replay. Bounded by the timeline's own
    // length: a chain longer than that has a cycle in it, whatever produced it.
    let mut chain: Vec<&TimelineSnapshot> = Vec::new();
    let mut want = year;
    loop {
        let snap = civ_timeline_find(timeline, want)?;
        chain.push(snap);
        match &snap.territory {
            TerritoryFrame::Key(_) => break,
            TerritoryFrame::Delta { base_year, .. } => {
                // A valid chain cannot be longer than the timeline, so anything past that is a
                // cycle. **Only the tight side of this bound is tested**: `a_cycle_terminates_
                // instead_of_hanging` proves a cycle answers `None`, and the long-chain tests
                // prove a valid chain of the full length survives (a mutant tightening this to
                // `len()/2` is killed by three of them). A mutant *loosening* it to `len()*4`
                // survives -- it still terminates and still answers `None`, it just walks four
                // times as far over input that is already corrupt. Said rather than implied.
                if chain.len() > timeline.len() {
                    return None;
                }
                want = *base_year;
            }
        }
    }
    let TerritoryFrame::Key(key) = &chain.last()?.territory else {
        return None;
    };
    let mut out = key.clone();
    for snap in chain.iter().rev().skip(1) {
        let TerritoryFrame::Delta { cells, .. } = &snap.territory else {
            return None;
        };
        for &(i, v) in cells {
            // An out-of-range index is the same class of corruption as a broken chain, and the
            // same answer: refuse, rather than reconstruct a raster that is almost right.
            *out.get_mut(i as usize)? = v;
        }
    }
    Some(out)
}

/// Removes `year`'s entry, keeping every remaining year's reconstructed raster byte-identical.
///
/// The plain `Vec::remove` this replaces was correct while every entry carried its own whole
/// raster. It is not any more: the entry after `year` may be a difference *against* `year`, and
/// dropping `year` would leave it naming a base that no longer exists -- [`civ_territory_at`]
/// would answer `None` for it and every year after it in the same chain. So the successor is
/// materialised first and re-encoded against its new predecessor afterwards.
///
/// `false` when `year` was never recorded, matching the reference's own no-op
/// (`civRemoveYear`, lines 20635-20641). Restoring the cursor is the caller's job, as before.
pub fn civ_timeline_remove(timeline: &mut Vec<TimelineSnapshot>, year: i64) -> bool {
    let Some(idx) = timeline.iter().position(|s| s.year == year) else {
        return false;
    };
    let succ = timeline
        .get(idx + 1)
        .filter(|s| !s.territory.is_key())
        .map(|s| s.year);
    let succ_raster = succ.and_then(|y| civ_territory_at(timeline, y));
    timeline.remove(idx);
    if let (Some(y), Some(raster)) = (succ, succ_raster) {
        if let Some(i) = timeline.iter().position(|s| s.year == y) {
            let frame = encode_territory_frame(timeline, y, raster);
            timeline[i].territory = frame;
        }
    }
    true
}

/// `civSnapshotLoad`'s territory-restore half (reference lines 20607-20614): fills `territory`
/// (the live grid) with `0`, then paints in whatever `year`'s snapshot recorded. Never touches
/// `settlements`/`ways` -- those stay the single always-current, always-editable arrays (reference
/// comment lines 20559-20561), matching `TIMELINE_SCOPE.md`'s own emphasis (success criterion 2).
///
/// **Since owner ruling 27 this IS a decode loop** -- [`civ_territory_at`] walks the year's
/// [`TerritoryFrame`] chain back to a keyframe and replays it. The paragraph here used to say the
/// opposite ("a direct copy, not a decode loop"), which was true of the whole-raster-per-year
/// shape it described. What did not change: a snapshot recorded against a different-sized grid
/// than the live `territory` (never reachable via this port's own callers, since a fresh
/// `generate()` always clears the timeline -- `TIMELINE_SCOPE.md` §1 Cluster D -- but not
/// re-validated here) copies only the overlapping prefix rather than panicking; an index-length
/// mismatch is a caller bug, matching this crate's general preference (e.g. [`civ_gravity_migrate`]'s
/// own doc comment) for not runtime-guarding a contract only the caller can violate.
///
/// A year with no entry leaves `territory` zeroed, as before. So does a year whose chain is
/// broken -- and that is the one case where zeroing hides something, which is why
/// [`civ_territory_at`] exists as the answer a caller can actually test against `None`.
///
/// **No production caller since Ruling AT (2026-09-24).** The app's Go to year
/// (`cartalith-godot`'s `CivData::civ_goto_year`) now reads [`civ_territory_at`] itself and, on
/// `None`, leaves the live grid untouched rather than zeroing it -- a deliberate departure from
/// the reference so that scrubbing past an unrecorded year cannot erase unsaved territory. This
/// function stays as the port of the reference's restore, and its tests pin that behaviour.
pub fn civ_snapshot_load(timeline: &[TimelineSnapshot], year: i64, territory: &mut [i32]) {
    territory.fill(0);
    if let Some(snap) = civ_territory_at(timeline, year) {
        let n = territory.len().min(snap.len());
        territory[..n].copy_from_slice(&snap[..n]);
    }
}

/// Milestone 4's own extension of [`civ_resync_next_tid`]: also folds in every recorded
/// [`TimelineSnapshot`]'s own `settlements`/`ways`, matching the reference's real
/// `_civResyncNextTid` (lines 20565-20574), which scans `civTimeline` entries too -- milestone 1's
/// version here couldn't, since `TimelineSnapshot` didn't exist yet (see that function's own doc
/// comment, and this file's top-of-file "milestone-1 scope" note pointing at this exact gap). A
/// A sibling function rather than widening [`civ_resync_next_tid`]'s own signature, because that
/// one has tests and a legitimate no-timeline case (a caller that genuinely holds no recorded
/// history).
///
/// **This is the production path, and the twin has no production caller** -- corrected 2026-09-01,
/// where this said the twin "already has real callers". `cartalith-godot`'s `lib.rs` (the
/// `compute_civilisation` carry-across and the `#[func]` of the same name) and
/// `project_bridge.rs`'s `civ_from_project` all call *this* function; the only remaining reference
/// to the twin outside this file is one contrast assertion in `project_bridge.rs`'s tests, proving
/// a fixture the live-only scan cannot cover.
pub fn civ_resync_next_tid_with_timeline(
    settlements: &[NamedSettlement],
    ways: &[Way],
    timeline: &[TimelineSnapshot],
) -> u64 {
    let mut mx = 0u64;
    for s in settlements {
        mx = mx.max(s.tid);
    }
    for w in ways {
        mx = mx.max(w.tid);
    }
    for snap in timeline {
        for p in &snap.settlements {
            mx = mx.max(p.tid);
        }
        for w in &snap.ways {
            mx = mx.max(w.tid);
        }
    }
    mx + 1
}

/// `_civSimulateTimeline`'s `opts.mode` (reference: `opts.mode||'collapse'`). A closed enum
/// instead of a string with a fallback -- once the type only admits these two values, the
/// reference's own "anything that isn't exactly `'recovery'` behaves as collapse" fallback is
/// unreachable, matching this crate's general preference for parsed types over re-validated
/// strings (this module's own [`CollapseCharacter`] doc comment makes the same call).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimulateMode {
    Collapse,
    Recovery,
}

/// The "world" inputs both [`civ_collapse_step`] and [`civ_recovery_growth_step`] need on every
/// step call ([`civ_settlement_population`]'s own `dens`/`field`/`gw`/`gh`/`sea`/`world_wrap`/
/// `map_width_km` parameters) -- stable for a whole simulation run (the reference re-reads its own
/// module globals `currentCarryingCapacity()`/`state.mapWidthKm`/`GW` fresh on every step call,
/// but none of them change mid-run: nothing in the collapse/recovery model edits terrain), so this
/// orchestrator takes them once rather than re-threading seven parameters through every iteration
/// of the loop below.
#[derive(Debug, Clone, Copy)]
pub struct SimulateWorldParams<'a> {
    pub dens: &'a [f32],
    pub field: &'a [f32],
    pub gw: usize,
    pub gh: usize,
    pub sea: f64,
    pub world_wrap: bool,
    pub map_width_km: f64,
}

/// `_civSimulateTimeline`'s `opts` (reference lines 24875-24892), plus the world-sampling
/// parameters above bundled in rather than threaded as seven more function arguments.
///
/// Every field is read unconditionally by the orchestrator, whichever `mode` runs -- matching
/// [`civ_collapse_step`]/[`civ_recovery_growth_step`]'s own already-established "defaulting is the
/// caller's job" precedent (both functions' own doc comments), not the reference's single shared
/// `opts` bag whose collapse-only/recovery-only fields are simply ignored by whichever step
/// function doesn't read them.
pub struct SimulateTimelineOpts<'a> {
    pub mode: SimulateMode,
    /// Reference: `Math.max(1,opts.steps||1)` -- the clamp is reproduced by
    /// [`civ_simulate_timeline`] itself, not required of the caller (it's part of the
    /// orchestrator's own body, not the outer wiring's defaulting).
    pub steps: u32,
    pub step_years: u32,
    /// Collapse-mode only; ignored in `Recovery` mode (matching the reference, which never reads
    /// `opts.character` inside `_civRecoveryGrowthStep`).
    pub character: CollapseCharacter,
    /// Collapse-mode only.
    pub severity: f64,
    /// Collapse-mode only.
    pub k_nearest: usize,
    /// Collapse-mode only.
    pub max_link_km: f64,
    /// Recovery-mode only; ignored in `Collapse` mode.
    pub rate: f64,
    pub world: SimulateWorldParams<'a>,
}

/// One step's snapshot (reference `{places,stats}`). `stats` is mode-tagged rather than the
/// reference's own untyped object -- [`CollapseStepStats`] and [`RecoveryStepStats`] are different
/// shapes, and a caller always knows which one to expect from the `mode` it chose once for the
/// whole run ([`SimulateTimelineOpts::mode`] never varies step-to-step, matching the reference,
/// where `opts.mode` is read once outside the loop).
#[derive(Debug, Clone)]
pub struct TimelineStepSnapshot {
    pub places: Vec<CollapsePlace>,
    pub stats: TimelineStepStats,
}

/// The per-step statistics of one run: `Collapse` or `Recovery`, never mixed
/// within a run because the mode is chosen once for the whole simulation. A caller
/// must match on the variant it asked for; there is no common accessor.
#[derive(Debug, Clone, Copy)]
pub enum TimelineStepStats {
    Collapse(CollapseStepStats),
    Recovery(RecoveryStepStats),
}

/// `_civSimulateTimeline` (reference lines 24875-24892): the pure orchestrator. Runs
/// `opts.steps` collapse-or-recovery steps starting from `start_places`, returning one snapshot
/// per step. Never mutates `start_places` (each step operates on the PREVIOUS step's own output,
/// starting from a copy of the input -- reference: `cur=startPlaces.map(p=>({...p}))`) and never
/// touches any timeline/live state itself -- the caller (`_civRunCollapseSimulation`'s Rust
/// equivalent, milestone 5, not built in this pass) is what writes results into `CivData`'s own
/// timeline.
///
/// `baseline_norm_b` is captured ONLY at step `t==0` and reused UNCHANGED for every later step
/// (reference: `if(t===0) baselineNormB=r.normBByTid...`, conditioned on `t` inside the loop, not
/// reassigned every iteration) -- ported exactly, including recovery mode never touching
/// `baseline_norm_b` at all (the logistic regrowth model has no stress/centrality-loss term to
/// baseline against).
pub fn civ_simulate_timeline(
    start_places: &[CollapsePlace],
    opts: &SimulateTimelineOpts,
) -> Vec<TimelineStepSnapshot> {
    let steps = opts.steps.max(1);
    let mut cur: Vec<CollapsePlace> = start_places.to_vec();
    let mut snapshots = Vec::with_capacity(steps as usize);
    let mut baseline_norm_b: Option<HashMap<u64, f64>> = None;
    let w = &opts.world;
    for t in 0..steps {
        match opts.mode {
            SimulateMode::Recovery => {
                let r = civ_recovery_growth_step(
                    &cur,
                    opts.rate,
                    opts.step_years,
                    w.dens,
                    w.field,
                    w.gw,
                    w.gh,
                    w.sea,
                    w.world_wrap,
                    w.map_width_km,
                );
                cur = r.places.clone();
                snapshots.push(TimelineStepSnapshot {
                    places: r.places,
                    stats: TimelineStepStats::Recovery(r.stats),
                });
            }
            SimulateMode::Collapse => {
                let r = civ_collapse_step(
                    &cur,
                    opts.character,
                    opts.severity,
                    opts.step_years,
                    opts.k_nearest,
                    opts.max_link_km,
                    baseline_norm_b.as_ref(),
                    w.dens,
                    w.field,
                    w.gw,
                    w.gh,
                    w.sea,
                    w.world_wrap,
                    w.map_width_km,
                );
                if t == 0 {
                    baseline_norm_b = Some(r.norm_b_by_tid.clone());
                }
                cur = r.places.clone();
                snapshots.push(TimelineStepSnapshot {
                    places: r.places,
                    stats: TimelineStepStats::Collapse(r.stats),
                });
            }
        }
    }
    snapshots
}

/// Unit tests for the timeline: subsistence and population formulas, the
/// food-surplus cluster, tier tables, stable ids and way-identity inheritance,
/// proximity graph, collapse/recovery steps, the snapshot and delta-frame model
/// (owner ruling 27), and the ownership/population history views. Reference-exact
/// numbers live in `tests/golden_parity_timeline_*.rs`; these are structural checks.
#[cfg(test)]
mod tests {
    use super::*;

    // ---------- subsistence mode / agrarian density ----------

    /// Protects: ocean, ice, tundra and desert cells are mode 0 (gathering) even with
    /// maximal k, water and rain.
    #[test]
    fn subsistence_mode_at_ocean_ice_tundra_desert_is_always_gathering() {
        assert_eq!(civ_subsistence_mode_at(0.9, 0.9, BIOME_OCEAN, 0.9), 0);
        assert_eq!(civ_subsistence_mode_at(0.9, 0.9, BIOME_ICE, 0.9), 0);
        assert_eq!(civ_subsistence_mode_at(0.9, 0.9, BIOME_TUNDRA, 0.9), 0);
        assert_eq!(civ_subsistence_mode_at(0.9, 0.9, BIOME_DESERT, 0.9), 0);
    }

    /// Protects: the subsistence thresholds (annual k>=0.45/water>=0.35/rain>=0.25, short
    /// fallow k>=0.28/water>=0.20, bush fallow k>=0.10) are inclusive, and a value just
    /// under each falls to the next mode down.
    #[test]
    fn subsistence_mode_at_thresholds_are_inclusive_boundaries() {
        // Annual cultivation: k>=0.45 && water>=0.35 && rain>=0.25.
        assert_eq!(
            civ_subsistence_mode_at(0.45, 0.35, super::super::BIOME_GRASS, 0.25),
            3
        );
        // Just under the rain threshold falls to short fallow (k>=0.28 && water>=0.20).
        assert_eq!(
            civ_subsistence_mode_at(0.45, 0.35, super::super::BIOME_GRASS, 0.249999),
            2
        );
        // Just under the short-fallow water threshold falls to bush fallow (k>=0.10).
        assert_eq!(
            civ_subsistence_mode_at(0.28, 0.199999, super::super::BIOME_GRASS, 0.0),
            1
        );
        // Just under bush fallow's k floor falls to gathering.
        assert_eq!(
            civ_subsistence_mode_at(0.099999, 0.0, super::super::BIOME_GRASS, 0.0),
            0
        );
    }

    /// Protects: density is the band midpoint scaled by k clamped to [0, 1], and a NaN k
    /// reads as 0 rather than propagating.
    #[test]
    fn agrarian_density_km2_scales_band_midpoint_by_clamped_k() {
        // Annual cultivation band [64,256], midpoint 160; k=0.5 -> 80.
        let d = civ_agrarian_density_km2(0.5, 0.9, super::super::BIOME_GRASS, 0.9);
        assert!((d - 80.0).abs() < 1e-9, "got {d}");
        // k>1 clamps to 1 (band midpoint in full).
        let d2 = civ_agrarian_density_km2(5.0, 0.9, super::super::BIOME_GRASS, 0.9);
        assert!((d2 - 160.0).abs() < 1e-9, "got {d2}");
        // NaN k is treated as 0 (js_num_or_zero), giving 0 density.
        let d3 = civ_agrarian_density_km2(f64::NAN, 0.9, super::super::BIOME_GRASS, 0.9);
        assert_eq!(d3, 0.0);
    }

    /// Protects: the density raster is normalised so its land sum equals the pre-v1.31
    /// reference sum, and sea cells stay exactly 0.
    #[test]
    fn current_agrarian_density_normalises_to_the_pre_v131_basis() {
        // Two land cells, one sea cell (filtered by `sea`). K values chosen so
        // both cells land in different subsistence bands -- exercises the
        // per-cell branch AND the normalisation pass in one fixture.
        let k = [0.9f32, 0.2f32, 0.9f32];
        let water = [0.9f32, 0.9f32, 0.9f32];
        let rain = [0.9f32, 0.9f32, 0.9f32];
        let field = [0.6f32, 0.6f32, 0.3f32]; // cell 2 below sea level
        let biome = [
            super::super::BIOME_GRASS,
            super::super::BIOME_GRASS,
            super::super::BIOME_GRASS,
        ];
        let sea = 0.42;
        let out = civ_current_agrarian_density(&k, &water, Some(&biome), &rain, &field, sea);
        assert_eq!(out.len(), 3);
        assert_eq!(out[2], 0.0, "sea cell must stay zero");
        // ref_sum = (0.9*200 + 0.2*200), raw_sum = agrarianDensityKm2 unnormalised sum.
        let raw0 = civ_agrarian_density_km2(0.9, 0.9, super::super::BIOME_GRASS, 0.9);
        let raw1 = civ_agrarian_density_km2(0.2, 0.9, super::super::BIOME_GRASS, 0.9);
        let ref_sum = 0.9 * AGRARIAN_MAX_KM2 + 0.2 * AGRARIAN_MAX_KM2;
        let norm = ref_sum / (raw0 + raw1);
        assert!(
            (out[0] as f64 - raw0 * norm).abs() < 1e-4,
            "cell0: got {} want {}",
            out[0],
            raw0 * norm
        );
        assert!(
            (out[1] as f64 - raw1 * norm).abs() < 1e-4,
            "cell1: got {} want {}",
            out[1],
            raw1 * norm
        );
    }

    /// Protects: with no land density the normaliser falls back to 1 (the reference's
    /// `rawSum>0?refSum/rawSum:1`) instead of dividing by zero.
    #[test]
    fn current_agrarian_density_defaults_norm_to_one_when_no_land_has_density() {
        // All cells below sea level -> rawSum stays 0 -> norm falls back to 1
        // (the reference's own `rawSum>0?refSum/rawSum:1`), not a divide-by-zero.
        let k = [0.9f32];
        let water = [0.9f32];
        let rain = [0.9f32];
        let field = [0.1f32];
        let out = civ_current_agrarian_density(&k, &water, None, &rain, &field, 0.42);
        assert_eq!(out, vec![0.0]);
    }

    // ---------- catchment density mean / catchment pop ----------

    /// Protects: the catchment mean covers only cells inside the disc and skips sea cells.
    #[test]
    fn catchment_density_mean_averages_only_land_cells_in_radius() {
        // 5x5 grid, land everywhere except one sea cell right at the centre's
        // neighbour -- exercises both the disc-radius cutoff and the sea skip.
        let gw = 5usize;
        let gh = 5usize;
        let mut field = vec![0.6f32; gw * gh];
        field[2 * gw + 3] = 0.1; // sea cell just east of centre (2,2)
        let mut dens = vec![0f32; gw * gh];
        for (i, d) in dens.iter_mut().enumerate() {
            *d = i as f32;
        }
        let mean = civ_catchment_density_mean(2, 2, 1, &dens, &field, gw, gh, 0.42, false);
        // Radius 1 disc around (2,2): (2,1),(1,2),(2,2),(3,2)-sea-skipped,(2,3).
        let expect = (dens[1 * gw + 2] as f64
            + dens[2 * gw + 1] as f64
            + dens[2 * gw + 2] as f64
            + dens[3 * gw + 2] as f64)
            / 4.0;
        assert!((mean - expect).abs() < 1e-9, "got {mean} want {expect}");
    }

    /// Protects: with world wrap on, a catchment at the west edge reads cells from the east
    /// edge; with it off it does not.
    #[test]
    fn catchment_density_mean_wraps_the_x_axis_when_world_wrap_is_set() {
        let gw = 4usize;
        let gh = 3usize;
        let field = vec![0.6f32; gw * gh];
        let mut dens = vec![0f32; gw * gh];
        for (i, d) in dens.iter_mut().enumerate() {
            *d = i as f32;
        }
        // x=0, radius 1: without wrap, x=-1 is skipped; with wrap it reads x=3.
        let no_wrap = civ_catchment_density_mean(0, 1, 1, &dens, &field, gw, gh, 0.42, false);
        let wrap = civ_catchment_density_mean(0, 1, 1, &dens, &field, gw, gh, 0.42, true);
        assert!(
            wrap > no_wrap,
            "wrap {wrap} should include more cells than no_wrap {no_wrap}"
        );
    }

    /// Protects: catchment population is the density mean times the kind's catchment km2.
    #[test]
    fn catchment_pop_scales_density_mean_by_catchment_area() {
        let gw = 10usize;
        let gh = 10usize;
        let field = vec![0.6f32; gw * gh];
        let dens = vec![10.0f32; gw * gh]; // uniform, so the mean is exactly 10
        let map_width_km = 800.0;
        let pop = civ_catchment_pop(
            5,
            5,
            SettlementKind::Village,
            &dens,
            &field,
            gw,
            gh,
            0.42,
            false,
            map_width_km,
        );
        let cat_km2 = super::super::civ_catchment_km2(SettlementKind::Village);
        assert!(
            (pop - 10.0 * cat_km2).abs() < 1e-6,
            "got {pop} want {}",
            10.0 * cat_km2
        );
    }

    // ---------- settlement population ----------

    /// Protects: settlement population is catchment population times the kind's surplus
    /// fraction, multiplied by 1 + the kind's trade k at normalised trade 1, and
    /// unchanged at 0.
    #[test]
    fn settlement_population_applies_surplus_and_trade_concentration() {
        let gw = 10usize;
        let gh = 10usize;
        let field = vec![0.6f32; gw * gh];
        let dens = vec![10.0f32; gw * gh];
        let map_width_km = 800.0;
        let kind = SettlementKind::Town;
        let cat_km2 = super::super::civ_catchment_km2(kind);
        let base = 10.0 * cat_km2 * civ_surplus_fraction(kind);
        let pop0 = civ_settlement_population(
            kind,
            5,
            5,
            &dens,
            &field,
            gw,
            gh,
            0.42,
            false,
            map_width_km,
            0.0,
        );
        assert!(
            (pop0 - base).abs() < 1e-6,
            "normB=0: got {pop0} want {base}"
        );
        let pop_boosted = civ_settlement_population(
            kind,
            5,
            5,
            &dens,
            &field,
            gw,
            gh,
            0.42,
            false,
            map_width_km,
            1.0,
        );
        assert!((pop_boosted - base * (1.0 + civ_trade_k(kind))).abs() < 1e-6);
        assert!(pop_boosted > pop0, "positive normB must raise population");
    }

    // ---------- food-surplus cluster: soil ref / yield / ratio / place surplus ----------
    //
    // `ECONOMY_SCOPE.md` milestone 2. These four functions had zero tests and
    // zero callers before this pass (`OUTSTANDING_WORK.md` §1 found the
    // module-level gap; `cargo test -p cartalith-civ --lib` before this
    // change runs none of them). No golden fixture, for the same reason
    // `civ_resource_trade_balance`'s own tests give: pure, branch-complete,
    // no RNG/iteration order, every branch traceable to the reference
    // literal by literal.

    /// Protects: grain yield is linear in soil over [0, 1], clamped outside it, and a NaN
    /// soil reads as 0 yield (JS `soil||0`).
    #[test]
    fn grain_yield_kg_ha_scales_linearly_and_clamps_soil_to_zero_one() {
        assert_eq!(grain_yield_kg_ha(0.5), 500.0);
        assert_eq!(grain_yield_kg_ha(0.0), 0.0);
        assert_eq!(grain_yield_kg_ha(1.0), GRAIN_YIELD_MAX_KG_HA);
        // Clamped, not saturated-to-NaN or negative.
        assert_eq!(grain_yield_kg_ha(-1.0), 0.0);
        assert_eq!(grain_yield_kg_ha(2.0), GRAIN_YIELD_MAX_KG_HA);
        // `soil||0` -- NaN is falsy in JS, so it is absorbed to zero yield,
        // not propagated.
        assert_eq!(grain_yield_kg_ha(f64::NAN), 0.0);
    }

    /// Protects: with no land cell the soil reference is 0.5, not 0 or NaN.
    #[test]
    fn soil_reference_falls_back_to_one_half_with_no_land() {
        assert_eq!(civ_soil_reference(&[], &[], 0.42), 0.5);
        let field = vec![0.1f32; 4]; // all sea
        let soil = vec![0.9f32; 4];
        assert_eq!(civ_soil_reference(&soil, &field, 0.42), 0.5);
    }

    /// Protects: the soil reference is the upper median (index len/2) of land cells only,
    /// matching `vals[vals.length>>1]`, and sea cells are excluded.
    #[test]
    fn soil_reference_is_the_upper_median_of_land_cells_only() {
        // Four exact-in-f32-and-f64 values so the comparison needs no
        // epsilon; sea cell 0.05 must be excluded from the ranking.
        let field = vec![0.1f32, 0.6, 0.6, 0.6, 0.6];
        let soil = vec![0.9f32, 0.125, 0.75, 0.25, 0.5];
        // Land values sorted: 0.125, 0.25, 0.5, 0.75 -- even count, upper
        // median (index len/2 = 2) is 0.5, matching `vals[vals.length>>1]`.
        assert_eq!(civ_soil_reference(&soil, &field, 0.42), 0.5);

        // Odd count: 0.25, 0.5, 0.75 -- true median either way, index 1.
        let field3 = vec![0.6f32; 3];
        let soil3 = vec![0.75f32, 0.25, 0.5];
        assert_eq!(civ_soil_reference(&soil3, &field3, 0.42), 0.5);
    }

    /// Protects: land at the reference soil reads exactly `FOOD_BASE_SURPLUS_RATIO` (1/9),
    /// not the general formula's 1/10: the default-fpu branch is pinned, the reference's
    /// v1.54 rule not to move old-save numbers.
    #[test]
    fn food_surplus_ratio_at_reference_soil_is_exactly_the_base_ratio() {
        // The whole point of calibrating against the median: land AT the
        // reference always reads the base ratio, whatever the absolute
        // soil scale is. `1/9`, not `1/10` -- the `is_default` branch pins
        // `FOOD_BASE_SURPLUS_RATIO` rather than re-deriving `1/(fpu+1)`,
        // which is the reference's own v1.54 "don't move old-save numbers"
        // rule.
        for soil in [0.1, 0.4, 0.5, 0.9] {
            let got = food_surplus_ratio(soil, soil, FARMERS_PER_URBANITE);
            assert!(
                (got - FOOD_BASE_SURPLUS_RATIO).abs() < 1e-9,
                "soil={soil}: got {got} want {FOOD_BASE_SURPLUS_RATIO}"
            );
        }
        // The general formula at fpu=9 would give 1/10, not 1/9 -- the
        // `is_default` branch is what keeps these apart, and this is the
        // test a mutant deleting that branch would fail.
        let general_formula = 1.0 / (FARMERS_PER_URBANITE + 1.0);
        assert!((FOOD_BASE_SURPLUS_RATIO - general_formula).abs() > 1e-3);
    }

    /// Protects: land whose yield cannot feed its own farmers, boundary included, has
    /// surplus ratio exactly 0.
    #[test]
    fn food_surplus_ratio_is_zero_on_land_too_marginal_to_feed_its_own_farmers() {
        // Soil far below the reference: y <= ySub, the "feeds its own
        // farmers and no one else" branch.
        assert_eq!(food_surplus_ratio(0.02, 0.5, FARMERS_PER_URBANITE), 0.0);
        // The boundary itself: y == ySub exactly must also read zero (the
        // guard is `!(y>ySub)`, inclusive of equality).
        let ratio = food_surplus_ratio(0.5 * (1.0 - FOOD_BASE_SURPLUS_RATIO), 0.5, FARMERS_PER_URBANITE);
        assert_eq!(ratio, 0.0);
    }

    /// Protects: at the default farmers-per-urbanite the ratio is capped at
    /// `FOOD_SURPLUS_RATIO_MAX`.
    #[test]
    fn food_surplus_ratio_caps_rich_soil_at_the_default_ceiling() {
        // Best possible soil against a poor world median: the raw ratio
        // would be far above 0.35, so the default-path cap must bind.
        let got = food_surplus_ratio(1.0, 0.05, FARMERS_PER_URBANITE);
        assert_eq!(got, FOOD_SURPLUS_RATIO_MAX);
    }

    /// Protects: a non-default fpu uses the general 1/(fpu+1) formula with its own cap,
    /// so advanced agriculture can exceed the traditional-level ceiling.
    #[test]
    fn food_surplus_ratio_off_the_default_fpu_uses_the_general_formula_and_its_own_cap() {
        // fpu=1.0 ("mastered the plow"), soil==refSoil: base_ratio =
        // 1/(1+1) = 0.5 exactly (both operands exact in f64), cap =
        // min(0.95, 0.5*3.15=1.575) = 0.95, and the ratio itself is exactly
        // 0.5 (uncapped) -- far above the default level's 1/9.
        let got = food_surplus_ratio(0.5, 0.5, 1.0);
        assert_eq!(got, 0.5);
        assert!(got > FOOD_SURPLUS_RATIO_MAX, "advanced ag-tech clears the traditional-level cap entirely");
    }

    /// Protects: a negative fpu is clamped to 0 (same answer as fpu 0), and a NaN fpu gives
    /// 0.0 through the negated `!(y>ySub)` form rather than a NaN ratio.
    #[test]
    fn food_surplus_ratio_clamps_negative_fpu_and_absorbs_nan_fpu_to_zero() {
        // js_max(0, negative) == 0 -- same answer as fpu=0 outright.
        let neg = food_surplus_ratio(0.5, 0.5, -5.0);
        let zero = food_surplus_ratio(0.5, 0.5, 0.0);
        assert_eq!(neg, zero);

        // A NaN fpu is a defensive case (no real roster value), not a real
        // soil input, so `grain_yield_kg_ha`'s own `js_num_or_zero` cannot
        // absorb it -- it reaches `base_ratio`/`ySub` as NaN instead. The
        // reference's negated `!(y>ySub)` form is what still collapses this
        // to a clean `0.0` rather than propagating NaN as a "surplus
        // ratio" (`cartalith-rust-conventions`: NaN compares differently in
        // Rust than JS, and `y<=ySub` would NOT catch this, since
        // `500.0<=NaN` is also `false` in Rust).
        let ratio = food_surplus_ratio(0.5, 0.5, f64::NAN);
        assert_eq!(ratio, 0.0);
    }

    /// Protects: the place food-surplus record matches the closed form (ceiling 250,
    /// sustainable 137.5 rounded half-up to 138) and negative nets round toward +infinity
    /// like `Math.round` (-62.5 -> -62).
    #[test]
    fn place_food_surplus_matches_catchment_pop_and_surplus_fraction_in_closed_form() {
        // Same fixture as `catchment_pop_scales_density_mean_by_catchment_area`:
        // uniform density 10.0 -> catchment mean is exactly 10.0, so
        // `ceiling = 10.0 * catchmentKm2(Village) = 250.0` and
        // `sustainable = 250.0 * 0.55 = 137.5`.
        let gw = 10usize;
        let gh = 10usize;
        let field = vec![0.6f32; gw * gh];
        let dens = vec![10.0f32; gw * gh];
        let map_width_km = 800.0;
        let kind = SettlementKind::Village;

        let surplus = civ_place_food_surplus(
            kind, 5, 5, 100.0, &dens, &field, gw, gh, 0.42, false, map_width_km,
        );
        assert_eq!(surplus.ceiling, 250.0);
        assert_eq!(surplus.sustainable, 138.0, "js_round(137.5) rounds UP (half-up), matching Math.round");
        assert_eq!(surplus.actual, 100.0);
        assert_eq!(surplus.net, 38.0, "round(137.5-100)");
        assert!(surplus.surplus);

        // Same catchment, a population above what it sustains: `net` must
        // go negative and round the reference's way -- toward +infinity,
        // not away from zero. This is the discriminating case
        // `f64::round`/`(x+0.5).floor()` both get wrong (`-62` vs `-63`),
        // the same class of bug `_civFactionAggregates`' own `foodSurplus`
        // mutation-testing already found once for the faction-level sibling
        // of this exact field.
        let deficit = civ_place_food_surplus(
            kind, 5, 5, 200.0, &dens, &field, gw, gh, 0.42, false, map_width_km,
        );
        assert_eq!(deficit.net, -62.0, "round(137.5-200) = round(-62.5), half-up toward +inf");
        assert!(!deficit.surplus);
    }

    // ---------- tier tables ----------

    /// Protects: the tier floors 150 / 800 / 5 000 / 30 000 are inclusive lower bounds,
    /// with hamlet as the floor below 150.
    #[test]
    fn tier_for_population_walks_high_to_low_and_floors_at_hamlet() {
        assert_eq!(civ_tier_for_population(0.0), SettlementKind::Hamlet);
        assert_eq!(civ_tier_for_population(149.999), SettlementKind::Hamlet);
        assert_eq!(civ_tier_for_population(150.0), SettlementKind::Village);
        assert_eq!(civ_tier_for_population(799.999), SettlementKind::Village);
        assert_eq!(civ_tier_for_population(800.0), SettlementKind::Town);
        assert_eq!(civ_tier_for_population(4999.999), SettlementKind::Town);
        assert_eq!(civ_tier_for_population(5000.0), SettlementKind::City);
        assert_eq!(civ_tier_for_population(29999.999), SettlementKind::City);
        assert_eq!(civ_tier_for_population(30000.0), SettlementKind::Capital);
    }

    /// Protects: was `tier_for_population_caps_at_capital_where_the_reference_would_say_
    /// metropolis`, and asserted `Capital` on both rows. Those two numbers
    /// were never reference-derived -- they pinned this port's *own*
    /// documented divergence (the `TIMELINE_SCOPE.md` §9 cap), on the
    /// explicit condition that they would be revisited once
    /// `_civSelectMetropolises` was ported. It now is, so both rows read the
    /// reference's real answer instead. Extracted, not hand-edited:
    /// `tests/civ_it/golden_parity_metropolis_recovery.rs`'s own
    /// `tier_for_population_matches_the_full_six_tier_reference_table` covers
    /// all thirteen boundary samples straight out of the harness.
    #[test]
    fn tier_for_population_reaches_metropolis_above_its_own_floor() {
        // Protects: the metropolis tier starts at 150 000 (inclusive) and just below it is
        // capital, now that `_civSelectMetropolises` is ported.
        assert_eq!(
            civ_tier_for_population(149_999.999),
            SettlementKind::Capital
        );
        assert_eq!(
            civ_tier_for_population(150_000.0),
            SettlementKind::Metropolis
        );
        assert_eq!(
            civ_tier_for_population(5_000_000.0),
            SettlementKind::Metropolis
        );
    }

    /// Protects: `Stable` has no fraction band and the named phases carry their reference
    /// bands and display names.
    #[test]
    fn recovery_phase_stable_has_no_frac_band() {
        assert_eq!(RecoveryPhase::Stable.frac_band(), None);
        assert_eq!(RecoveryPhase::Stable.name(), "Stable");
        assert_eq!(RecoveryPhase::Survival.frac_band(), Some((0.04, 0.10)));
        assert_eq!(RecoveryPhase::Mature.frac_band(), Some((0.70, 1.00)));
        assert_eq!(RecoveryPhase::Mature.name(), "IV · Mature");
    }

    // ---------- stable id ----------

    /// Protects: `civ_assign_tid` hands out the counter and advances it only for an
    /// unassigned (0) tid, and returns an existing tid unchanged.
    #[test]
    fn assign_tid_is_idempotent_and_advances_the_counter() {
        let mut next = 1u64;
        let a = civ_assign_tid(0, &mut next);
        assert_eq!(a, 1);
        assert_eq!(next, 2);
        let b = civ_assign_tid(0, &mut next);
        assert_eq!(b, 2);
        assert_eq!(next, 3);
        // Already-assigned (nonzero) tid is returned unchanged and the
        // counter does not advance.
        let c = civ_assign_tid(a, &mut next);
        assert_eq!(c, a);
        assert_eq!(next, 3);
    }

    /// Test fixture: an otherwise-blank hamlet at (0,0) carrying `tid`. Only the id
    /// matters to the tests that use it; not a model of generated output.
    fn settlement_with_tid(tid: u64) -> NamedSettlement {
        NamedSettlement {
            tid,
            placement: super::super::SettlementPlacement {
                x: 0,
                y: 0,
                suit: 0.0,
                faction: 0,
                capital: false,
                kind: SettlementKind::Hamlet,
                coastal: false,
            },
            name: String::new(),
            pop: 0,
        }
    }

    /// Test fixture: an empty track way (no points, 0 km, endpoints 0 and 0)
    /// carrying `tid`. Only the id matters to the tests that use it.
    fn way_with_tid(tid: u64) -> Way {
        Way {
            tid,
            pts: Vec::new(),
            brks: Vec::new(),
            km: 0.0,
            name: String::new(),
            way_type: super::super::WayType::Track,
            a_idx: 0,
            b_idx: 0,
            hidden: false,
        }
    }

    /// Protects: the resynced counter is one past the largest tid across both settlements
    /// and ways (1 when empty).
    #[test]
    fn resync_next_tid_finds_the_max_across_settlements_and_ways() {
        assert_eq!(
            civ_resync_next_tid(&[], &[]),
            1,
            "empty state resyncs to 1, matching a fresh _civNextTid"
        );
        let settlements = vec![settlement_with_tid(3), settlement_with_tid(7)];
        let ways = vec![way_with_tid(2), way_with_tid(5)];
        assert_eq!(civ_resync_next_tid(&settlements, &ways), 8);
        // The max can live on either side.
        let ways2 = vec![way_with_tid(100)];
        assert_eq!(civ_resync_next_tid(&settlements, &ways2), 101);
    }

    // ---------- way identity across a rebuild ----------

    /// A way joining settlement indices `a` and `b`, carrying `tid`.
    fn way_between(a: usize, b: usize, tid: u64) -> Way {
        Way { a_idx: a, b_idx: b, ..way_with_tid(tid) }
    }

    /// Settlements at indices 0..4 carrying tids 101..104.
    fn four_places() -> Vec<NamedSettlement> {
        (101..=104).map(settlement_with_tid).collect()
    }

    /// Records `ways` as `year` over `places` and returns the timeline.
    fn record(timeline: &mut Vec<TimelineSnapshot>, year: i64, places: &[NamedSettlement], ways: &[Way]) {
        civ_snapshot_save(timeline, year, Vec::new(), places.to_vec(), ways.to_vec());
    }

    /// Stamps every still-unassigned way the way `compute_civilisation` does.
    fn assign_rest(ways: &mut [Way], next: &mut u64) {
        for w in ways {
            w.tid = civ_assign_tid(w.tid, next);
        }
    }

    /// Protects: the fix for `OUTSTANDING_WORK.md` §2.3's way-tid row: a
    /// rebuild that produces the same network gives every way its old tid
    /// back, so the diff between the years either side of it is empty. The
    /// rebuilt ways arrive reordered and with one edge walked the other way
    /// round, as a rebuild is free to emit them, and the pair 0-1 carries two
    /// runs, so the ordinal is exercised. Without the inheritance every way
    /// would be both removed and added.
    #[test]
    fn an_unchanged_rebuild_keeps_every_way_tid_and_diffs_empty() {
        // Protects: a rebuild producing the same network gives each way its old tid, so the
        // year diff shows nothing added or removed (OUTSTANDING_WORK.md way-tid row).
        let places = four_places();
        let before = vec![way_between(0, 1, 10), way_between(0, 1, 11), way_between(1, 2, 12)];
        let prev = civ_way_tid_index(&before, &places);
        let mut after = vec![way_between(2, 1, 0), way_between(0, 1, 0), way_between(1, 0, 0)];
        civ_inherit_way_tids(&mut after, &places, &prev);
        let mut next = 13;
        assign_rest(&mut after, &mut next);
        assert_eq!(after.iter().map(|w| w.tid).collect::<Vec<_>>(), vec![12, 10, 11]);
        assert_eq!(next, 13, "no fresh tid was drawn");

        let mut tl = Vec::new();
        record(&mut tl, 0, &places, &before);
        record(&mut tl, 10, &places, &after);
        let d = civ_year_diff(&tl, 10);
        assert!(d.added.is_empty() && d.removed.is_empty(), "{d:?}");
        assert_eq!(d.present.len(), 4 + 3, "the diff saw every place and way");
    }

    /// Protects: the other half: a rebuild that genuinely drops one connection
    /// (1-2) and adds another (2-3) still reads as exactly that -- the dropped
    /// way's tid removed, the new way a fresh tid and added, the unchanged
    /// way untouched. Also a third run on pair 0-1, which the old network did
    /// not have, reads as added.
    #[test]
    fn a_real_addition_and_removal_still_diff() {
        // Protects: a real dropped and added connection still diffs as removed and added
        // after tid inheritance.
        let places = four_places();
        let before = vec![way_between(0, 1, 10), way_between(1, 2, 12)];
        let prev = civ_way_tid_index(&before, &places);
        let mut after = vec![way_between(0, 1, 0), way_between(2, 3, 0), way_between(0, 1, 0)];
        civ_inherit_way_tids(&mut after, &places, &prev);
        let mut next = 13;
        assign_rest(&mut after, &mut next);
        assert_eq!(after.iter().map(|w| w.tid).collect::<Vec<_>>(), vec![10, 13, 14]);

        let mut tl = Vec::new();
        record(&mut tl, 0, &places, &before);
        record(&mut tl, 10, &places, &after);
        let d = civ_year_diff(&tl, 10);
        assert_eq!(d.removed.iter().copied().collect::<Vec<_>>(), vec![12]);
        assert_eq!(d.added.iter().copied().collect::<Vec<_>>(), vec![13, 14]);
    }

    /// Protects: the "no value is not a key" rule: an endpoint that is past
    /// the list or has no tid gives the way no identity (and no ordinal), so
    /// it inherits nothing; and an inherited tid is never handed to a second
    /// way, nor to one when another way already carries it.
    #[test]
    fn a_way_without_a_real_identity_or_a_clashing_tid_inherits_nothing() {
        // Protects: a way with an out-of-range or tid-0 endpoint has no identity, an
        // inherited tid is never given to a second way, and a way that already has a
        // tid keeps it.
        let mut places = four_places();
        places[3].tid = 0;
        let ids = civ_way_identities(
            &[
                way_between(0, 9, 0),
                way_between(0, 3, 0),
                way_between(3, 0, 0),
                way_between(1, 0, 0),
                way_between(0, 1, 0),
            ],
            &places,
        );
        assert_eq!(ids, vec![None, None, None, Some((101, 102, 0)), Some((101, 102, 1))]);

        let prev = civ_way_tid_index(&[way_between(0, 1, 10), way_between(1, 2, 12)], &places);
        // Index 0 already carries 12 (say, a way kept verbatim); the rebuilt
        // 1-2 way must not take 12 a second time.
        let mut after = vec![way_between(3, 0, 12), way_between(0, 1, 0), way_between(1, 2, 0)];
        civ_inherit_way_tids(&mut after, &places, &prev);
        assert_eq!(after.iter().map(|w| w.tid).collect::<Vec<_>>(), vec![12, 10, 0]);
        // A way that already carries a tid keeps it, even when its identity
        // matches a previous way carrying another.
        let mut kept = vec![way_between(0, 1, 50)];
        civ_inherit_way_tids(&mut kept, &places, &prev);
        assert_eq!(kept[0].tid, 50);
        // A previous way with tid 0 hands nothing on.
        assert!(civ_way_tid_index(&[way_between(0, 1, 0)], &places).is_empty());
    }

    // ---------- milestone 2: proximity adjacency / betweenness ----------
    // Golden-parity numbers against the real reference live in
    // `tests/civ_it/golden_parity_timeline_graph.rs`; these are structural/self-
    // consistency checks that don't need the reference to state.

    /// Protects: the proximity graph is symmetric: if j is in i's list, i is in j's.
    #[test]
    fn proximity_adjacency_is_always_symmetric() {
        // Any k/maxKm/wrap combination: if j is in i's list, i must be in
        // j's -- the reference's own symmetric-completion invariant.
        let positions = [
            (0.0, 0.0),
            (5.0, 1.0),
            (9.0, -3.0),
            (2.0, 8.0),
            (20.0, 20.0),
        ];
        let adj = civ_proximity_adjacency(&positions, 2, 1_000.0, 1.0, 100.0, false);
        for (i, neighbours) in adj.iter().enumerate() {
            for &j in neighbours {
                assert!(
                    adj[j].contains(&i),
                    "edge {i}->{j} not symmetric: adj[{j}]={:?}",
                    adj[j]
                );
            }
        }
    }

    /// Protects: places farther apart than the km cap are not linked, and zero or one
    /// place gives empty adjacency.
    #[test]
    fn proximity_adjacency_respects_max_km_and_is_empty_for_one_place() {
        let positions = [(0.0, 0.0), (1_000.0, 0.0)];
        let adj = civ_proximity_adjacency(&positions, 5, 10.0, 1.0, 2_000.0, false);
        assert_eq!(adj, vec![Vec::<usize>::new(), Vec::<usize>::new()]);

        let single = [(0.0, 0.0)];
        let adj_single = civ_proximity_adjacency(&single, 5, 10.0, 1.0, 100.0, false);
        assert_eq!(adj_single, vec![Vec::<usize>::new()]);

        let empty: [(f64, f64); 0] = [];
        assert_eq!(
            civ_proximity_adjacency(&empty, 5, 10.0, 1.0, 100.0, false),
            Vec::<Vec<usize>>::new()
        );
    }

    /// Protects: betweenness of an empty or edgeless graph is all zeros (no panic).
    #[test]
    fn betweenness_is_zero_on_an_empty_or_edgeless_graph() {
        assert_eq!(civ_betweenness_from_adjacency(&[]), Vec::<f64>::new());
        let adj = vec![Vec::new(), Vec::new(), Vec::new()];
        assert_eq!(civ_betweenness_from_adjacency(&adj), vec![0.0, 0.0, 0.0]);
    }

    /// Protects: a 3-node path gives raw (un-halved) betweenness [0, 2, 0].
    #[test]
    fn betweenness_on_a_3_node_path_matches_hand_derivation() {
        // 0-1-2: every shortest path between the two endpoints (both
        // directions) passes through node 1, and only node 1 -- raw
        // (un-halved) betweenness is 2, matching this module's own hand
        // derivation (also cross-checked against the reference directly in
        // `tests/civ_it/golden_parity_timeline_graph.rs::path_graph_3_matches_the_
        // reference_and_a_hand_derivation`).
        let adj = vec![vec![1], vec![0, 2], vec![1]];
        assert_eq!(civ_betweenness_from_adjacency(&adj), vec![0.0, 2.0, 0.0]);
    }

    /// Protects: betweenness never counts a path across disconnected components.
    #[test]
    fn betweenness_on_disconnected_components_never_crosses_them() {
        // {0,1} and {2,3} are two disjoint edges -- no path between the
        // components exists, so nothing is ever an intermediate node.
        let adj = vec![vec![1], vec![0], vec![3], vec![2]];
        assert_eq!(
            civ_betweenness_from_adjacency(&adj),
            vec![0.0, 0.0, 0.0, 0.0]
        );
    }

    // ---------- milestone 3: collapse/recovery step functions ----------
    // Reference-exact numbers live in `tests/civ_it/golden_parity_timeline_collapse.rs`;
    // these are structural/self-consistency checks that don't need the
    // reference to state.

    /// Test fixture: a [`CollapsePlace`] at (0,0), not ruined and not a port, with
    /// the given id, kind, population and fortified flag.
    fn cp(tid: u64, kind: SettlementKind, pop: f64, fortified: bool) -> CollapsePlace {
        CollapsePlace {
            tid,
            x: 0,
            y: 0,
            kind,
            pop,
            fortified,
            ruins: false,
            port: false,
        }
    }

    /// Protects: each collapse character's three stress weights sum to 1.
    #[test]
    fn collapse_character_weights_each_sum_to_one() {
        for character in [
            CollapseCharacter::Trade,
            CollapseCharacter::Disease,
            CollapseCharacter::Conflict,
            CollapseCharacter::Mixed,
        ] {
            let w = character.weights();
            let sum = w.w_l + w.w_d + w.w_v;
            assert!(
                (sum - 1.0).abs() < 1e-9,
                "{character:?} weights sum to {sum}, want 1.0"
            );
        }
    }

    /// Protects: with no baseline map the L term is 0 (no panic), and stress equals the
    /// hand-computed weighted sum.
    #[test]
    fn settlement_stress_is_zero_baseline_when_no_map_is_supplied() {
        // No baselineNormB at all (a simulation's very first step, per the
        // reference's own `_civSimulateTimeline`) must give L=0, not panic
        // on a missing map.
        let p = cp(1, SettlementKind::Hamlet, 100.0, false);
        let stress = civ_settlement_stress(&p, 0.5, None, 1000.0, CollapseCharacter::Trade);
        // wL*0 + wD*(0.5*0.5+0.5*0.1) + wV*1.0 = 0.05*0.3 + 0.25*1.0
        let expect = 0.70 * 0.0 + 0.05 * (0.5 * 0.5 + 0.5 * (100.0 / 1000.0)) + 0.25 * 1.0;
        assert!((stress - expect).abs() < 1e-9, "got {stress} want {expect}");
    }

    /// Protects: a tid-0 place never looks itself up in the baseline map, mirroring the
    /// reference's `place.tid!=null` guard.
    #[test]
    fn settlement_stress_ignores_an_unassigned_tid_baseline_lookup() {
        // tid=0 is the "unassigned" sentinel -- even with a baseline map
        // present, an unassigned place must never look itself up in it
        // (mirrors the reference's own `place.tid!=null` guard).
        let mut baseline = HashMap::new();
        baseline.insert(0u64, 1.0);
        let p = cp(0, SettlementKind::Hamlet, 0.0, false);
        let stress = civ_settlement_stress(&p, 0.0, Some(&baseline), 1.0, CollapseCharacter::Trade);
        // L must be 0 (no baseline lookup happened) -- with pop=0 and
        // normBNow=0, D=0 too, so only wV*V=0.25*1.0 remains.
        assert!((stress - 0.25).abs() < 1e-9, "got {stress}");
    }

    /// Protects: with no migrants nothing is received and nothing is unplaced.
    #[test]
    fn gravity_migrate_is_a_no_op_when_nobody_migrates() {
        let places = [
            cp(1, SettlementKind::Town, 0.0, false),
            cp(2, SettlementKind::Town, 0.0, false),
        ];
        let cap_field = [0.0, 500.0];
        let r = civ_gravity_migrate(&places, |_| 0.0, &cap_field, 10.0, 100.0, false);
        assert_eq!(r.received, vec![0.0, 0.0]);
        assert_eq!(r.unplaced, 0.0);
    }

    /// Protects: a collapse step over no places returns no places, default stats and an
    /// empty normalised-trade map.
    #[test]
    fn collapse_step_on_an_empty_places_array_is_a_no_op() {
        let dens = vec![10.0f32; 100];
        let field = vec![0.6f32; 100];
        let r = civ_collapse_step(
            &[],
            CollapseCharacter::Mixed,
            0.5,
            1,
            0,
            0.0,
            None,
            &dens,
            &field,
            10,
            10,
            0.42,
            false,
            800.0,
        );
        assert!(r.places.is_empty());
        assert_eq!(r.stats, CollapseStepStats::default());
        assert!(r.norm_b_by_tid.is_empty());
    }

    /// Protects: collapse never re-tiers upward: at zero severity a village holding a
    /// city-scale population stays a village at the same population.
    #[test]
    fn collapse_step_never_promotes_even_if_population_would_clear_a_higher_floor() {
        // Zero severity -> zero mortality/migration -> the settlement's
        // population is untouched this step. Start it well above its own
        // kind's floor already (as if it had been mis-tagged Village at a
        // City-scale population) -- collapse must never re-tier UPWARD, so
        // it stays Village even though `civ_tier_for_population` would call
        // this population City.
        let dens = vec![10.0f32; 100];
        let field = vec![0.6f32; 100];
        let places = [CollapsePlace {
            tid: 1,
            x: 5,
            y: 5,
            kind: SettlementKind::Village,
            pop: 50_000.0,
            fortified: false,
            ruins: false,
            port: false,
        }];
        let r = civ_collapse_step(
            &places,
            CollapseCharacter::Mixed,
            0.0,
            1,
            0,
            0.0,
            None,
            &dens,
            &field,
            10,
            10,
            0.42,
            false,
            800.0,
        );
        assert_eq!(r.places[0].kind, SettlementKind::Village);
        assert_eq!(r.places[0].pop, 50_000.0);
    }

    /// Protects: recovery never re-tiers downward: a city with a hamlet-scale population
    /// and zero growth keeps its kind.
    #[test]
    fn recovery_growth_step_never_demotes_even_if_population_would_clear_a_lower_floor() {
        let dens = vec![0.0f32; 100]; // zero density -> zero ceiling -> zero growth
        let field = vec![0.6f32; 100];
        let places = [CollapsePlace {
            tid: 1,
            x: 5,
            y: 5,
            kind: SettlementKind::City,
            pop: 1.0, // far below City's own floor
            fortified: false,
            ruins: false,
            port: false,
        }];
        let r =
            civ_recovery_growth_step(&places, 0.0, 1, &dens, &field, 10, 10, 0.42, false, 800.0);
        // Recovery never demotes -- kind stays City even though
        // `civ_tier_for_population(1)` would say Hamlet.
        assert_eq!(r.places[0].kind, SettlementKind::City);
    }

    // ---------- milestone 4: snapshot data model ----------
    // Reference-exact orchestrator numbers live in
    // `tests/civ_it/golden_parity_timeline_orchestrator.rs`; these are the
    // snapshot/diff/resync plumbing's own structural tests -- `civSnapshotSave`/
    // `civSnapshotLoad`/`_civYearDiff`'s semantics don't need the reference to
    // state (they're pure bookkeeping over whatever this port hands them), but
    // `TIMELINE_SCOPE.md` §7 success criterion 3 specifically calls for a
    // tid-based (not name-based) diff fixture, which is what
    // `year_diff_uses_tid_not_name_to_disambiguate_a_replaced_settlement` below
    // is for.

    use super::super::SettlementPlacement;

    /// Test fixture: a village at (x, y), faction 1, suitability 0.5, not coastal,
    /// with the given id, name and population.
    fn mk_settlement(tid: u64, x: usize, y: usize, name: &str, pop: u32) -> NamedSettlement {
        NamedSettlement {
            tid,
            placement: SettlementPlacement {
                x,
                y,
                suit: 0.5,
                faction: 1,
                capital: false,
                kind: SettlementKind::Village,
                coastal: false,
            },
            name: name.to_string(),
            pop,
        }
    }

    /// Protects: saving keeps the timeline sorted by year, and re-saving a year
    /// overwrites it in place rather than duplicating it.
    #[test]
    fn snapshot_save_pushes_new_years_and_updates_existing_ones_sorted_by_year() {
        let mut timeline: Vec<TimelineSnapshot> = Vec::new();
        civ_snapshot_save(
            &mut timeline,
            100,
            vec![1, 0, 2],
            vec![mk_settlement(1, 5, 5, "Alpha", 10)],
            vec![],
        );
        civ_snapshot_save(
            &mut timeline,
            0,
            vec![],
            vec![mk_settlement(2, 1, 1, "Origin", 5)],
            vec![],
        );
        // Inserted out of order -- civ_snapshot_save must keep the vec sorted by year
        // (reference: `civTimeline.sort((a,b)=>a.year-b.year)` runs every call).
        assert_eq!(
            timeline.iter().map(|s| s.year).collect::<Vec<_>>(),
            vec![0, 100]
        );

        // Re-saving an existing year overwrites in place rather than duplicating
        // (reference: `civTimeline.find(...)` -> mutate in place if found).
        civ_snapshot_save(
            &mut timeline,
            100,
            vec![9, 9, 9],
            vec![mk_settlement(1, 5, 5, "Alpha Renamed", 20)],
            vec![],
        );
        assert_eq!(timeline.len(), 2);
        let y100 = timeline.iter().find(|s| s.year == 100).unwrap();
        // Through the reconstruction, not off the field: since owner ruling 27 the field holds a
        // `TerritoryFrame`, and what the caller handed in is what `civ_territory_at` returns.
        assert_eq!(civ_territory_at(&timeline, 100).unwrap(), vec![9, 9, 9]);
        assert_eq!(y100.settlements[0].name, "Alpha Renamed");
    }

    /// Protects: loading a year restores territory only, and an unrecorded year zeroes
    /// the live territory rather than leaving the old one.
    #[test]
    fn snapshot_load_restores_territory_only_never_settlements_or_ways() {
        let mut timeline: Vec<TimelineSnapshot> = Vec::new();
        civ_snapshot_save(
            &mut timeline,
            50,
            vec![7, 8, 9],
            vec![mk_settlement(1, 5, 5, "Alpha", 10)],
            vec![],
        );
        let mut live_territory = vec![0, 0, 0];
        civ_snapshot_load(&timeline, 50, &mut live_territory);
        assert_eq!(live_territory, vec![7, 8, 9]);

        // A year with no recorded snapshot fills territory with 0 (reference:
        // `terr.fill(0)` runs unconditionally before the conditional paint) --
        // not left as whatever the caller's live grid already held.
        live_territory = vec![1, 2, 3];
        civ_snapshot_load(&timeline, 999, &mut live_territory);
        assert_eq!(live_territory, vec![0, 0, 0]);
    }

    /// Protects: the year diff is keyed by tid, not name or position: a replacement that
    /// shares the old one's name and cell reads as removed plus added (TIMELINE_SCOPE.md
    /// §7 criterion 3).
    #[test]
    fn year_diff_uses_tid_not_name_to_disambiguate_a_replaced_settlement() {
        let mut timeline: Vec<TimelineSnapshot> = Vec::new();
        civ_snapshot_save(
            &mut timeline,
            0,
            vec![],
            vec![
                mk_settlement(1, 5, 5, "Riverside", 10),
                mk_settlement(2, 8, 8, "Hillcrest", 8),
            ],
            vec![],
        );
        civ_snapshot_save(
            &mut timeline,
            100,
            vec![],
            // B (tid=2, "Hillcrest") disappeared; a DIFFERENT settlement (tid=3) that
            // happens to share B's exact name/position takes its place -- a naive
            // name/position diff would read this as "Hillcrest persisted"; tid must
            // show it as removed+added instead (TIMELINE_SCOPE.md §7 success
            // criterion 3, verbatim).
            vec![
                mk_settlement(1, 5, 5, "Riverside", 12),
                mk_settlement(3, 8, 8, "Hillcrest", 3),
            ],
            vec![],
        );
        let diff = civ_year_diff(&timeline, 100);
        assert_eq!(diff.present, BTreeSet::from([1, 3]));
        assert_eq!(diff.removed, BTreeSet::from([2]));
        assert_eq!(diff.added, BTreeSet::from([3]));
    }

    /// Protects: the earliest recorded year has no previous year, so every settlement in it
    /// reads as added and none as removed (the reference's own behaviour).
    #[test]
    fn year_diff_against_the_earliest_year_has_no_previous_and_no_removed_or_added() {
        let mut timeline: Vec<TimelineSnapshot> = Vec::new();
        civ_snapshot_save(
            &mut timeline,
            -1200,
            vec![],
            vec![mk_settlement(1, 1, 1, "First", 1)],
            vec![],
        );
        let diff = civ_year_diff(&timeline, -1200);
        assert_eq!(diff.present, BTreeSet::from([1]));
        assert!(diff.removed.is_empty());
        // No prior year exists to diff against (reference: `prevEntry=null` ->
        // `tidsOf(null)` -> empty set), so EVERY present tid reads as "added" --
        // the earliest recorded year showing its own settlements as newly
        // appearing is the reference's own real behavior, not a bug this port
        // should paper over.
        assert_eq!(diff.added, BTreeSet::from([1]));
    }

    /// Protects: the diff of a year that was never recorded is entirely empty.
    #[test]
    fn year_diff_for_an_unrecorded_year_is_empty() {
        let mut timeline: Vec<TimelineSnapshot> = Vec::new();
        civ_snapshot_save(
            &mut timeline,
            0,
            vec![],
            vec![mk_settlement(1, 1, 1, "A", 1)],
            vec![],
        );
        let diff = civ_year_diff(&timeline, 42);
        assert!(diff.present.is_empty());
        assert!(diff.removed.is_empty());
        assert!(diff.added.is_empty());
    }

    // ---------- Settlement Editor "Political history" tab: civ_settlement_ownership_periods ----------

    /// Test fixture: [`mk_settlement`] with its faction set to `faction`.
    fn mk_settlement_faction(
        tid: u64,
        x: usize,
        y: usize,
        name: &str,
        pop: u32,
        faction: i32,
    ) -> NamedSettlement {
        let mut s = mk_settlement(tid, x, y, name, pop);
        s.placement.faction = faction;
        s
    }

    /// Protects: an empty timeline, or the tid-0 unassigned sentinel, has no ownership
    /// periods.
    #[test]
    fn ownership_periods_is_empty_for_an_empty_timeline_or_the_unassigned_sentinel() {
        assert_eq!(civ_settlement_ownership_periods(&[], 1), Vec::new());
        let mut timeline: Vec<TimelineSnapshot> = Vec::new();
        civ_snapshot_save(
            &mut timeline,
            0,
            vec![],
            vec![mk_settlement_faction(1, 5, 5, "Riverside", 10, 1)],
            vec![],
        );
        // tid==0 is the unassigned sentinel and names no real settlement,
        // even if (as here) nothing in the fixture actually carries it.
        assert_eq!(civ_settlement_ownership_periods(&timeline, 0), Vec::new());
    }

    /// Protects: one faction throughout is a single span with no end year.
    #[test]
    fn ownership_periods_one_faction_throughout_is_one_open_span() {
        let mut timeline: Vec<TimelineSnapshot> = Vec::new();
        for year in [0, 50, 100] {
            civ_snapshot_save(
                &mut timeline,
                year,
                vec![],
                vec![mk_settlement_faction(1, 5, 5, "Riverside", 10, 2)],
                vec![],
            );
        }
        let spans = civ_settlement_ownership_periods(&timeline, 1);
        assert_eq!(
            spans,
            vec![OwnershipSpan {
                start_year: 0,
                end_year: None,
                faction_id: 2,
            }]
        );
    }

    /// Protects: a faction change closes the earlier span and opens a new one, and the
    /// final span stays open.
    #[test]
    fn ownership_periods_splits_on_a_faction_change_and_the_final_span_stays_open() {
        // tid=1: faction 1 at years 0 and 50, conquered by faction 3 at year
        // 100, held by faction 3 through the timeline's own last recorded
        // year (150) -- two spans, the second still "current".
        let mut timeline: Vec<TimelineSnapshot> = Vec::new();
        civ_snapshot_save(
            &mut timeline,
            0,
            vec![],
            vec![mk_settlement_faction(1, 5, 5, "Riverside", 10, 1)],
            vec![],
        );
        civ_snapshot_save(
            &mut timeline,
            50,
            vec![],
            vec![mk_settlement_faction(1, 5, 5, "Riverside", 11, 1)],
            vec![],
        );
        civ_snapshot_save(
            &mut timeline,
            100,
            vec![],
            vec![mk_settlement_faction(1, 5, 5, "Riverside", 9, 3)],
            vec![],
        );
        civ_snapshot_save(
            &mut timeline,
            150,
            vec![],
            vec![mk_settlement_faction(1, 5, 5, "Riverside", 12, 3)],
            vec![],
        );
        let spans = civ_settlement_ownership_periods(&timeline, 1);
        assert_eq!(
            spans,
            vec![
                OwnershipSpan {
                    start_year: 0,
                    end_year: Some(50),
                    faction_id: 1,
                },
                OwnershipSpan {
                    start_year: 100,
                    end_year: None,
                    faction_id: 3,
                },
            ]
        );
    }

    /// Protects: a year in which the settlement is absent breaks the span in two, even if
    /// the faction is the same on both sides.
    #[test]
    fn ownership_periods_treats_an_absence_as_a_gap_not_an_extension() {
        // tid=1 present under faction 1 at years 0 and 50, then absent at
        // year 100 (destroyed, or simply a year the settlement did not
        // exist), then present again at year 150 under faction 1 again --
        // this must NOT read as one continuous span across the gap; the
        // settlement's actual absence at year 100 breaks it into two closed
        // spans, even though the faction on both sides is the same.
        let mut timeline: Vec<TimelineSnapshot> = Vec::new();
        civ_snapshot_save(
            &mut timeline,
            0,
            vec![],
            vec![mk_settlement_faction(1, 5, 5, "Riverside", 10, 1)],
            vec![],
        );
        civ_snapshot_save(
            &mut timeline,
            50,
            vec![],
            vec![mk_settlement_faction(1, 5, 5, "Riverside", 11, 1)],
            vec![],
        );
        civ_snapshot_save(
            &mut timeline,
            100,
            vec![],
            // tid=1 absent this year -- a different settlement (tid=2)
            // stands in, matching this file's own established
            // tid-not-name-or-position disambiguation fixture shape.
            vec![mk_settlement_faction(2, 5, 5, "Riverside", 3, 9)],
            vec![],
        );
        civ_snapshot_save(
            &mut timeline,
            150,
            vec![],
            vec![mk_settlement_faction(1, 5, 5, "Riverside", 4, 1)],
            vec![],
        );
        let spans = civ_settlement_ownership_periods(&timeline, 1);
        assert_eq!(
            spans,
            vec![
                OwnershipSpan {
                    start_year: 0,
                    end_year: Some(50),
                    faction_id: 1,
                },
                OwnershipSpan {
                    start_year: 150,
                    end_year: None,
                    faction_id: 1,
                },
            ]
        );
    }

    // ---------- Settlement Editor "Political history" tab: civ_settlement_population_trajectory ----------

    /// Test fixture: [`mk_settlement`] with its kind set to `kind`.
    fn mk_settlement_kind(
        tid: u64,
        x: usize,
        y: usize,
        name: &str,
        pop: u32,
        kind: SettlementKind,
    ) -> NamedSettlement {
        let mut s = mk_settlement(tid, x, y, name, pop);
        s.placement.kind = kind;
        s
    }

    /// Protects: an empty timeline, or the tid-0 sentinel, has no population points.
    #[test]
    fn population_trajectory_is_empty_for_an_empty_timeline_or_the_unassigned_sentinel() {
        assert_eq!(civ_settlement_population_trajectory(&[], 1), Vec::new());
        let mut timeline: Vec<TimelineSnapshot> = Vec::new();
        civ_snapshot_save(
            &mut timeline,
            0,
            vec![],
            vec![mk_settlement(1, 5, 5, "Riverside", 10)],
            vec![],
        );
        // tid==0 is the unassigned sentinel and names no real settlement,
        // even if (as here) nothing in the fixture actually carries it.
        assert_eq!(
            civ_settlement_population_trajectory(&timeline, 0),
            Vec::new()
        );
    }

    /// Protects: the trajectory keeps one point per recorded year even when the tier does
    /// not change, never collapsing years into spans.
    #[test]
    fn population_trajectory_returns_every_recorded_year_flat_not_collapsed_into_spans() {
        // tid=1: population changes every year AND crosses a tier boundary
        // (village -> town) at year 100, while staying "town" at year 150 --
        // proving both that every point is retained (population keeps
        // moving after the tier settles) and that a tier change is visible
        // in the flat list without any span-collapsing.
        let mut timeline: Vec<TimelineSnapshot> = Vec::new();
        civ_snapshot_save(
            &mut timeline,
            0,
            vec![],
            vec![mk_settlement_kind(
                1,
                5,
                5,
                "Riverside",
                800,
                SettlementKind::Village,
            )],
            vec![],
        );
        civ_snapshot_save(
            &mut timeline,
            50,
            vec![],
            vec![mk_settlement_kind(
                1,
                5,
                5,
                "Riverside",
                1400,
                SettlementKind::Village,
            )],
            vec![],
        );
        civ_snapshot_save(
            &mut timeline,
            100,
            vec![],
            vec![mk_settlement_kind(
                1,
                5,
                5,
                "Riverside",
                2600,
                SettlementKind::Town,
            )],
            vec![],
        );
        civ_snapshot_save(
            &mut timeline,
            150,
            vec![],
            vec![mk_settlement_kind(
                1,
                5,
                5,
                "Riverside",
                3100,
                SettlementKind::Town,
            )],
            vec![],
        );
        let points = civ_settlement_population_trajectory(&timeline, 1);
        assert_eq!(
            points,
            vec![
                PopulationPoint {
                    year: 0,
                    pop: 800,
                    kind: SettlementKind::Village,
                    flags: None,
                },
                PopulationPoint {
                    year: 50,
                    pop: 1400,
                    kind: SettlementKind::Village,
                    flags: None,
                },
                PopulationPoint {
                    year: 100,
                    pop: 2600,
                    kind: SettlementKind::Town,
                    flags: None,
                },
                PopulationPoint {
                    year: 150,
                    pop: 3100,
                    kind: SettlementKind::Town,
                    flags: None,
                },
            ]
        );
    }

    /// Protects: a year the settlement is absent from contributes no point (no carried-forward
    /// value, no synthesised zero).
    #[test]
    fn population_trajectory_skips_a_year_the_settlement_is_absent_from_rather_than_carrying_forward()
     {
        // tid=1 present at years 0 and 50, absent at year 100 (a different
        // settlement, tid=2, stands in that year -- same disambiguation
        // fixture shape as the ownership-periods gap test above), present
        // again at year 150. The gap year must contribute NO point -- not a
        // repeated/carried-forward value, not a synthesized zero.
        let mut timeline: Vec<TimelineSnapshot> = Vec::new();
        civ_snapshot_save(
            &mut timeline,
            0,
            vec![],
            vec![mk_settlement_kind(
                1,
                5,
                5,
                "Riverside",
                500,
                SettlementKind::Hamlet,
            )],
            vec![],
        );
        civ_snapshot_save(
            &mut timeline,
            50,
            vec![],
            vec![mk_settlement_kind(
                1,
                5,
                5,
                "Riverside",
                600,
                SettlementKind::Hamlet,
            )],
            vec![],
        );
        civ_snapshot_save(
            &mut timeline,
            100,
            vec![],
            vec![mk_settlement_kind(
                2,
                5,
                5,
                "Riverside",
                50,
                SettlementKind::Hamlet,
            )],
            vec![],
        );
        civ_snapshot_save(
            &mut timeline,
            150,
            vec![],
            vec![mk_settlement_kind(
                1,
                5,
                5,
                "Riverside",
                900,
                SettlementKind::Village,
            )],
            vec![],
        );
        let points = civ_settlement_population_trajectory(&timeline, 1);
        assert_eq!(
            points,
            vec![
                PopulationPoint {
                    year: 0,
                    pop: 500,
                    kind: SettlementKind::Hamlet,
                    flags: None,
                },
                PopulationPoint {
                    year: 50,
                    pop: 600,
                    kind: SettlementKind::Hamlet,
                    flags: None,
                },
                PopulationPoint {
                    year: 150,
                    pop: 900,
                    kind: SettlementKind::Village,
                    flags: None,
                },
            ]
        );
    }

    /// Protects: each point carries that year's collapse flags, and `None` (not false/false)
    /// where the year recorded none for this tid.
    #[test]
    fn population_trajectory_carries_each_years_collapse_flags_and_none_where_unrecorded() {
        // Year 0: written from "live" state -- no flags recorded. Years 10/20: a run's
        // steps -- tid 1 goes from standing to ruined-and-fortified. Year 30: recorded,
        // but its map holds only tid 2, so tid 1's point there is `None`, not false/false.
        let mut timeline: Vec<TimelineSnapshot> = Vec::new();
        for (y, kind) in [
            (0, SettlementKind::City),
            (10, SettlementKind::City),
            (20, SettlementKind::Town),
            (30, SettlementKind::Town),
        ] {
            civ_snapshot_save(
                &mut timeline,
                y,
                vec![],
                vec![mk_settlement_kind(1, 5, 5, "Riverside", 900, kind)],
                vec![],
            );
        }
        let set = |t: &mut Vec<TimelineSnapshot>, y: i64, tid: u64, fortified: bool, ruins: bool| {
            t.iter_mut()
                .find(|s| s.year == y)
                .unwrap()
                .collapse_flags
                .insert(tid, CollapseFlags { fortified, ruins });
        };
        set(&mut timeline, 10, 1, false, false);
        set(&mut timeline, 20, 1, true, true);
        set(&mut timeline, 30, 2, true, false);

        let flags: Vec<(i64, Option<CollapseFlags>)> = civ_settlement_population_trajectory(&timeline, 1)
            .iter()
            .map(|p| (p.year, p.flags))
            .collect();
        assert_eq!(
            flags,
            vec![
                (0, None),
                (10, Some(CollapseFlags { fortified: false, ruins: false })),
                (20, Some(CollapseFlags { fortified: true, ruins: true })),
                (30, None),
            ]
        );
    }

    /// Protects: overwriting a year replaces its settlement list and so drops that year's
    /// collapse flags, while saving another year leaves them alone.
    #[test]
    fn snapshot_save_overwrite_drops_the_collapse_flags_of_the_list_it_replaces() {
        let mut timeline: Vec<TimelineSnapshot> = Vec::new();
        civ_snapshot_save(&mut timeline, 10, vec![], vec![mk_settlement(1, 5, 5, "Riverside", 900)], vec![]);
        timeline[0].collapse_flags.insert(1, CollapseFlags { fortified: true, ruins: true });
        // A second, unrelated year must not disturb year 10's flags.
        civ_snapshot_save(&mut timeline, 20, vec![], vec![mk_settlement(1, 5, 5, "Riverside", 900)], vec![]);
        assert_eq!(timeline[0].collapse_flags.get(&1), Some(&CollapseFlags { fortified: true, ruins: true }));
        // Overwriting year 10 replaces its settlement list, so its flags no longer describe it.
        civ_snapshot_save(&mut timeline, 10, vec![], vec![mk_settlement(1, 5, 5, "Riverside", 400)], vec![]);
        assert!(timeline[0].collapse_flags.is_empty());
        assert_eq!(civ_settlement_population_trajectory(&timeline, 1)[0].flags, None);
    }

    /// Protects: a fresh year holds no record (None = "read today's", not an empty list);
    /// `civ_snapshot_set_record` writes only the named year and reports a missing one;
    /// overwriting a year drops its record along with the settlement list it described.
    #[test]
    fn year_record_is_set_per_year_and_reset_when_the_year_is_overwritten() {
        let mut timeline: Vec<TimelineSnapshot> = Vec::new();
        civ_snapshot_save(&mut timeline, 10, vec![], vec![mk_settlement(1, 5, 5, "Riverside", 900)], vec![]);
        civ_snapshot_save(&mut timeline, 20, vec![], vec![mk_settlement(1, 5, 5, "Riverside", 900)], vec![]);
        assert_eq!(timeline[0].record, YearRecord::default());
        assert!(timeline[0].record.institutions.is_none() && timeline[0].record.place_overrides.is_none());

        let rec = YearRecord {
            institutions: Some(vec![
                YearFactionInstitutions { ag_tech: String::new(), government: String::new() },
                YearFactionInstitutions { ag_tech: "iron_plough".into(), government: "monarchy".into() },
            ]),
            place_overrides: Some(BTreeMap::from([(
                1,
                YearPlaceOverride { walls: Some(true), ..Default::default() },
            )])),
        };
        assert!(civ_snapshot_set_record(&mut timeline, 10, rec.clone()));
        assert_eq!(timeline[0].record, rec);
        assert_eq!(timeline[1].record, YearRecord::default(), "another year is untouched");
        assert!(!civ_snapshot_set_record(&mut timeline, 15, rec.clone()), "an unrecorded year");

        // A second, unrelated save leaves year 10's record alone; overwriting year 10 drops it.
        civ_snapshot_save(&mut timeline, 30, vec![], vec![mk_settlement(1, 5, 5, "Riverside", 900)], vec![]);
        assert_eq!(timeline[0].record, rec);
        civ_snapshot_save(&mut timeline, 10, vec![], vec![mk_settlement(1, 5, 5, "Riverside", 400)], vec![]);
        assert_eq!(timeline[0].record, YearRecord::default());
    }

    /// Protects: the timeline-aware resync also counts tids that exist only in recorded
    /// snapshots, which the live-only `civ_resync_next_tid` cannot see.
    #[test]
    fn resync_next_tid_with_timeline_folds_in_snapshot_history_the_milestone_1_version_cannot_see()
    {
        let live_settlements = [mk_settlement(5, 0, 0, "Live", 1)];
        let live_ways: [Way; 0] = [];
        // The live state's own highest tid is 5, but an OLDER recorded year carries a
        // higher tid (12) that has since been overwritten/removed from the live
        // arrays -- milestone 1's `civ_resync_next_tid` can't see it (it only scans
        // live settlements/ways); this extension must.
        let mut timeline: Vec<TimelineSnapshot> = Vec::new();
        civ_snapshot_save(
            &mut timeline,
            50,
            vec![],
            vec![mk_settlement(12, 1, 1, "Ghost", 1)],
            vec![],
        );
        assert_eq!(
            civ_resync_next_tid(&live_settlements, &live_ways),
            6,
            "milestone 1's own scan is blind to snapshot history"
        );
        assert_eq!(
            civ_resync_next_tid_with_timeline(&live_settlements, &live_ways, &timeline),
            13
        );
    }

    // ---------- owner ruling 27: the timeline stores mutations, not snapshots ----------
    //
    // Every test below grades ONE property: replay to year N and get back, byte for byte, the
    // raster that was saved for year N. The ruling states it as the thing to test ("a delta
    // chain that drifts is worse than the redundancy it replaces"), and it is what makes the
    // encoding an implementation detail rather than a behaviour change.

    // Raster geometry shared by the delta-frame tests: 40 x 30 = 1 200 cells.
    // Judgement, source not recorded; the size-condition test below reasons in
    // these 1 200 cells and 4 800 bytes, so changing either breaks its literals.
    const RW: usize = 40;
    // Raster height; width is `RW` above, judgement, source not recorded.
    const RH: usize = 30;
    const RN: usize = RW * RH;

    /// A raster that differs from `base` at `changes` cells, deterministically -- the "mutation"
    /// the ruling's unit is. Spread by a stride rather than laid down as a prefix, so a delta's
    /// indices are not all in one run: a run is what a spatial encoding would flatter, and this
    /// is a temporal one.
    fn mutate(base: &[i32], changes: usize, tag: i32) -> Vec<i32> {
        let mut out = base.to_vec();
        for k in 0..changes {
            let i = (k * 7 + 3) % RN;
            out[i] = tag + k as i32;
        }
        out
    }

    /// The old shape, kept alongside as the oracle: what a full snapshot per year would have
    /// held. Every reconstruction test below compares against this, not against itself.
    fn save_and_remember(
        timeline: &mut Vec<TimelineSnapshot>,
        oracle: &mut Vec<(i64, Vec<i32>)>,
        year: i64,
        raster: Vec<i32>,
    ) {
        match oracle.iter_mut().find(|(y, _)| *y == year) {
            Some(slot) => slot.1 = raster.clone(),
            None => oracle.push((year, raster.clone())),
        }
        oracle.sort_by_key(|(y, _)| *y);
        civ_snapshot_save(timeline, year, raster, Vec::new(), Vec::new());
    }

    /// Asserts the timeline records exactly the oracle's years and that
    /// [`civ_territory_at`] returns each year's saved raster byte for byte. A year
    /// that does not reconstruct at all is a panic, never a pass.
    fn assert_exact(timeline: &[TimelineSnapshot], oracle: &[(i64, Vec<i32>)]) {
        assert_eq!(
            timeline.iter().map(|s| s.year).collect::<Vec<_>>(),
            oracle.iter().map(|(y, _)| *y).collect::<Vec<_>>(),
            "the recorded years themselves must match the oracle"
        );
        for (year, want) in oracle {
            let got = civ_territory_at(timeline, *year)
                .unwrap_or_else(|| panic!("year {year} did not reconstruct at all"));
            assert_eq!(&got, want, "year {year} reconstructed a different raster");
        }
    }

    /// Reconstruction by an independent route -- walks from the first keyframe FORWARD applying
    /// every delta in year order, rather than from the nearest one backwards the way
    /// [`civ_territory_at`] does. A test that reconstructs the same way the code does can only
    /// ever agree with it.
    fn timeline_oracle_at(timeline: &[TimelineSnapshot], year: i64) -> Vec<i32> {
        let mut out: Vec<i32> = Vec::new();
        for s in timeline.iter().filter(|s| s.year <= year) {
            match &s.territory {
                TerritoryFrame::Key(k) => out = k.clone(),
                TerritoryFrame::Delta { cells, .. } => {
                    for &(i, v) in cells {
                        out[i as usize] = v;
                    }
                }
            }
        }
        out
    }

    /// Protects: owner ruling 27: every recorded year replays to exactly the raster saved
    /// for it, across unchanged years, small edits and a large repaint, and unchanged years
    /// store empty deltas.
    #[test]
    fn every_recorded_year_replays_to_exactly_the_raster_that_was_saved() {
        let mut timeline: Vec<TimelineSnapshot> = Vec::new();
        let mut oracle: Vec<(i64, Vec<i32>)> = Vec::new();
        let mut cur = vec![0i32; RN];
        for t in 0..40i64 {
            // A mix the ruling's own framing calls for: years that change nothing at all (the
            // "50 years we do not need"), years that change a handful of cells, and one that
            // repaints most of the map.
            cur = match t % 5 {
                0 => cur.clone(),
                4 => mutate(&cur, RN * 3 / 4, 900 + t as i32),
                _ => mutate(&cur, 6, t as i32 * 10),
            };
            save_and_remember(&mut timeline, &mut oracle, t * 10, cur.clone());
        }
        assert_exact(&timeline, &oracle);

        // And the encoding actually did something: the years that changed nothing store no cells
        // at all, which is the ruling in one assertion.
        let empty = timeline
            .iter()
            .filter(|s| {
                matches!(&s.territory, TerritoryFrame::Delta { cells, .. } if cells.is_empty())
            })
            .count();
        assert!(
            empty >= 7,
            "expected the unchanged years to store empty deltas, got {empty}"
        );
    }

    /// Protects: the encoder's size condition in `encode_territory_frame`: a delta is kept
    /// only while strictly smaller than a keyframe, and a tie goes to the keyframe; both
    /// branches still reconstruct.
    #[test]
    fn a_repaint_bigger_than_half_the_raster_is_stored_whole_instead() {
        // The size condition in `encode_territory_frame`, pinned from both sides with literals
        // rather than against the `size_of`s it is written from. 8 bytes a delta cell against 4
        // a raster cell, so half the cells is the crossing point.
        // Two timelines, not two years of one: the encoder compares against the PREVIOUS
        // recorded year, so a second case appended to the first would be diffed against the
        // first case's raster and measure nothing.
        let base = vec![0i32; RN];
        let mut under: Vec<TimelineSnapshot> = Vec::new();
        civ_snapshot_save(&mut under, 0, base.clone(), Vec::new(), Vec::new());
        civ_snapshot_save(
            &mut under,
            10,
            mutate(&base, RN / 2 - 1, 5),
            Vec::new(),
            Vec::new(),
        );
        assert!(
            !under.iter().find(|s| s.year == 10).unwrap().territory.is_key(),
            "599 of 1 200 cells: 4 792 delta bytes against a 4 800-byte raster, so it pays"
        );

        let mut over: Vec<TimelineSnapshot> = Vec::new();
        civ_snapshot_save(&mut over, 0, base.clone(), Vec::new(), Vec::new());
        civ_snapshot_save(
            &mut over,
            10,
            mutate(&base, RN / 2 + 1, 5),
            Vec::new(),
            Vec::new(),
        );
        assert!(
            over.iter().find(|s| s.year == 10).unwrap().territory.is_key(),
            "601 of 1 200 cells: 4 808 delta bytes against 4 800, so it does not"
        );
        // And the tie: 600 of 1 200 cells is 4 800 delta bytes against a 4 800-byte raster,
        // exactly equal. It goes to the keyframe -- the same size, and cheaper to read back.
        let mut tie: Vec<TimelineSnapshot> = Vec::new();
        civ_snapshot_save(&mut tie, 0, base.clone(), Vec::new(), Vec::new());
        civ_snapshot_save(&mut tie, 10, mutate(&base, RN / 2, 5), Vec::new(), Vec::new());
        assert!(
            tie.iter().find(|s| s.year == 10).unwrap().territory.is_key(),
            "600 of 1 200 cells: 4 800 delta bytes against 4 800, a tie, and a tie is stored whole"
        );

        // Both still reconstruct, whichever branch was taken.
        assert_eq!(
            civ_territory_at(&under, 10).unwrap(),
            mutate(&base, RN / 2 - 1, 5)
        );
        assert_eq!(
            civ_territory_at(&over, 10).unwrap(),
            mutate(&base, RN / 2 + 1, 5)
        );
    }

    /// Protects: `TERRITORY_KEYFRAME_INTERVAL` as a two-sided literal count (64 deltas fit
    /// under one keyframe, the 65th forces another), and that a scrub to the deepest year
    /// stays exact and replays at most one interval of deltas.
    #[test]
    fn keyframe_interval_bounds_the_scrub() {
        // Two-sided literal pin on TERRITORY_KEYFRAME_INTERVAL. Asserting against the constant
        // would hold for every value of it (`MISTAKES.md`), so these are counts: 64 changing
        // saves after the first keyframe fill exactly one interval, and the 65th must break it.
        let mut timeline: Vec<TimelineSnapshot> = Vec::new();
        let mut cur = vec![0i32; RN];
        civ_snapshot_save(&mut timeline, 0, cur.clone(), Vec::new(), Vec::new());
        for t in 1..=64i64 {
            cur = mutate(&cur, 6, t as i32 * 10);
            civ_snapshot_save(&mut timeline, t, cur.clone(), Vec::new(), Vec::new());
        }
        assert_eq!(
            timeline.iter().filter(|s| s.territory.is_key()).count(),
            1,
            "64 deltas fit under one keyframe"
        );
        cur = mutate(&cur, 6, 650);
        civ_snapshot_save(&mut timeline, 65, cur.clone(), Vec::new(), Vec::new());
        assert_eq!(
            timeline.iter().filter(|s| s.territory.is_key()).count(),
            2,
            "the 65th must force a second keyframe"
        );
        assert!(
            timeline
                .iter()
                .find(|s| s.year == 65)
                .unwrap()
                .territory
                .is_key()
        );

        // The scrub itself, graded on work rather than on wall time: a threshold in
        // milliseconds on a shared machine is the single-sample shape `MISTAKES.md` names, and
        // the work is what the interval actually bounds.
        let worst = civ_territory_at(&timeline, 64).expect("the deepest year must reconstruct");
        assert_eq!(
            worst,
            timeline_oracle_at(&timeline, 64),
            "the deepest year must still be exact"
        );
        let replayed: usize = (1..=64)
            .map(
                |y| match &timeline.iter().find(|s| s.year == y).unwrap().territory {
                    TerritoryFrame::Delta { cells, .. } => cells.len(),
                    TerritoryFrame::Key(_) => 0,
                },
            )
            .sum();
        assert!(
            replayed <= 64 * 6,
            "a scrub to the deepest year replays at most one interval of deltas, got {replayed}"
        );
    }

    /// Protects: re-saving a middle year does not corrupt the later years whose deltas
    /// were based on it.
    #[test]
    fn overwriting_a_year_keeps_every_other_year_exact() {
        let mut timeline: Vec<TimelineSnapshot> = Vec::new();
        let mut oracle: Vec<(i64, Vec<i32>)> = Vec::new();
        let mut cur = vec![0i32; RN];
        for t in 0..6i64 {
            cur = mutate(&cur, 5, t as i32 * 100);
            save_and_remember(&mut timeline, &mut oracle, t * 10, cur.clone());
        }
        // Re-save the middle year with something else entirely. Year 30's frame is a delta
        // against year 20, so year 20 moving under it is the invalidation this must survive.
        let replacement = mutate(&vec![0i32; RN], RN / 3, 7777);
        save_and_remember(&mut timeline, &mut oracle, 20, replacement);
        assert_exact(&timeline, &oracle);
    }

    /// Protects: inserting a year between two recorded ones, and one before the first,
    /// keeps every year exact.
    #[test]
    fn inserting_a_year_between_two_recorded_ones_keeps_every_year_exact() {
        let mut timeline: Vec<TimelineSnapshot> = Vec::new();
        let mut oracle: Vec<(i64, Vec<i32>)> = Vec::new();
        let mut cur = vec![0i32; RN];
        for t in 0..6i64 {
            cur = mutate(&cur, 5, t as i32 * 100);
            save_and_remember(&mut timeline, &mut oracle, t * 100, cur.clone());
        }
        save_and_remember(&mut timeline, &mut oracle, 250, mutate(&cur, 9, 4242));
        save_and_remember(&mut timeline, &mut oracle, 50, mutate(&cur, 40, 313));
        assert_exact(&timeline, &oracle);
    }

    /// Protects: removing a year, keyframe included, re-bases the later deltas so every
    /// remaining year stays exact; an unrecorded year is a no-op returning false.
    #[test]
    fn removing_a_year_keeps_every_remaining_year_exact() {
        let mut timeline: Vec<TimelineSnapshot> = Vec::new();
        let mut oracle: Vec<(i64, Vec<i32>)> = Vec::new();
        let mut cur = vec![0i32; RN];
        for t in 0..8i64 {
            cur = mutate(&cur, 5, t as i32 * 100);
            save_and_remember(&mut timeline, &mut oracle, t * 10, cur.clone());
        }
        // The keyframe itself, and then a link in the middle of what is left. Removing the
        // keyframe is the case a plain `Vec::remove` would break outright: every year after it
        // is a delta whose base has just vanished.
        assert!(timeline[0].territory.is_key());
        assert!(civ_timeline_remove(&mut timeline, 0));
        oracle.retain(|(y, _)| *y != 0);
        assert_exact(&timeline, &oracle);

        assert!(civ_timeline_remove(&mut timeline, 40));
        oracle.retain(|(y, _)| *y != 40);
        assert_exact(&timeline, &oracle);

        assert!(
            !civ_timeline_remove(&mut timeline, 9999),
            "an unrecorded year is a no-op"
        );
    }

    /// Protects: a raster of a different size is stored whole, never as a delta against
    /// the previous size.
    #[test]
    fn a_grid_resize_is_stored_whole_rather_than_as_a_meaningless_delta() {
        // "cell 12 changed" says nothing across a resize, so the encoder must refuse to delta.
        let mut timeline: Vec<TimelineSnapshot> = Vec::new();
        civ_snapshot_save(&mut timeline, 0, vec![1i32; RN], Vec::new(), Vec::new());
        civ_snapshot_save(&mut timeline, 10, vec![2i32; RN * 2], Vec::new(), Vec::new());
        assert!(
            timeline
                .iter()
                .find(|s| s.year == 10)
                .unwrap()
                .territory
                .is_key()
        );
        assert_eq!(civ_territory_at(&timeline, 0).unwrap(), vec![1i32; RN]);
        assert_eq!(civ_territory_at(&timeline, 10).unwrap(), vec![2i32; RN * 2]);
    }

    /// Protects: a missing base year, a missing year, or an out-of-range cell index
    /// answers `None` (SAVEFILE_COMPAT.md §18.4), and `civ_snapshot_load` zeroes the live
    /// grid instead of half-painting it.
    #[test]
    fn a_broken_chain_answers_none_rather_than_a_plausible_raster() {
        // `SAVEFILE_COMPAT.md` §18.4's rule, applied to the in-memory shape: the failure this
        // design must not have is a reader that gets back something that looks fine. Built by
        // hand, because nothing this crate exposes can produce it.
        let timeline = vec![TimelineSnapshot {
            year: 10,
            territory: TerritoryFrame::Delta {
                base_year: 0,
                cells: vec![(1, 5)],
            },
            settlements: Vec::new(),
            ways: Vec::new(),
            collapse_flags: BTreeMap::new(),
            record: Default::default(),
        }];
        assert_eq!(
            civ_territory_at(&timeline, 10),
            None,
            "a missing base is not an empty raster"
        );
        assert_eq!(
            civ_territory_at(&timeline, 999),
            None,
            "and neither is a missing year"
        );

        // An index past the end of the keyframe is the same class of corruption.
        let ragged = vec![
            TimelineSnapshot {
                year: 0,
                territory: TerritoryFrame::Key(vec![0i32; 4]),
                settlements: Vec::new(),
                ways: Vec::new(),
                collapse_flags: BTreeMap::new(),
                record: Default::default(),
            },
            TimelineSnapshot {
                year: 10,
                territory: TerritoryFrame::Delta {
                    base_year: 0,
                    cells: vec![(99, 5)],
                },
                settlements: Vec::new(),
                ways: Vec::new(),
                collapse_flags: BTreeMap::new(),
                record: Default::default(),
            },
        ];
        assert_eq!(civ_territory_at(&ragged, 10), None);
        // And `civ_snapshot_load` leaves the live grid zeroed rather than half-painted.
        let mut live = vec![9i32; 4];
        civ_snapshot_load(&ragged, 10, &mut live);
        assert_eq!(live, vec![0i32; 4]);
    }

    /// Protects: a corrupt delta cycle (0 based on 10, 10 based on 0) returns `None`
    /// instead of looping forever.
    #[test]
    fn a_cycle_terminates_instead_of_hanging() {
        let timeline = vec![
            TimelineSnapshot {
                year: 0,
                territory: TerritoryFrame::Delta {
                    base_year: 10,
                    cells: Vec::new(),
                },
                settlements: Vec::new(),
                ways: Vec::new(),
                collapse_flags: BTreeMap::new(),
                record: Default::default(),
            },
            TimelineSnapshot {
                year: 10,
                territory: TerritoryFrame::Delta {
                    base_year: 0,
                    cells: Vec::new(),
                },
                settlements: Vec::new(),
                ways: Vec::new(),
                collapse_flags: BTreeMap::new(),
                record: Default::default(),
            },
        ];
        assert_eq!(civ_territory_at(&timeline, 10), None);
    }

    /// Protects: 50 identical years cost one keyframe plus empty deltas (a fiftieth of the
    /// old full-snapshot size) and still reconstruct exactly.
    #[test]
    fn a_timeline_of_unchanged_years_costs_one_raster_and_not_fifty() {
        // The ruling's own sentence, as a number: "if a position doesn't change for 50 years
        // that's 50 datapoints we do not need."
        let mut timeline: Vec<TimelineSnapshot> = Vec::new();
        let raster = mutate(&vec![0i32; RN], RN / 4, 11);
        for t in 0..50i64 {
            civ_snapshot_save(&mut timeline, t, raster.clone(), Vec::new(), Vec::new());
        }
        let held: usize = timeline.iter().map(|s| s.territory.heap_bytes()).sum();
        let old_shape = 50 * RN * std::mem::size_of::<i32>();
        assert_eq!(
            held,
            RN * std::mem::size_of::<i32>(),
            "one keyframe and 49 empty deltas"
        );
        assert_eq!(held * 50, old_shape);
        for t in 0..50i64 {
            assert_eq!(civ_territory_at(&timeline, t).unwrap(), raster);
        }
    }
}

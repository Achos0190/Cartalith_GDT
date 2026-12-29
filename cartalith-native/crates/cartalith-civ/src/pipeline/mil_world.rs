//! **The military reading of one civilisation layer**: the walls and strength of every settlement, each faction's manpower and
//! each settlement's garrison, from borrowed data, so that the app, the knowledge base and the harnesses share one body.
//!
//! [`MilWorld`] is the world, [`CivView`] which year of it is read: today's places, or one recorded year's. What the shell
//! makes of the answers (dictionaries, the relations between factions, the year controls) is `cartalith-godot`'s
//! `civ_military_bridge.rs`.
//!
//! **Must never** change the layer it reads, or hold an answer for a later call: every reading is made afresh.

use super::CivData;
use crate::garrison::{Garrison, GarrisonInput, GarrisonPlace, civ_garrisons, loose_garrison};
use crate::manpower::{ManpowerInput, civ_military_manpower_world_with, world_land_reference};
use crate::military::{WallPlace, civ_place_defensibility, civ_relative_elevation, um_infer_walls, um_wall_spec};
use crate::roster::civ_ag_tech_by_key;
use crate::timeline::{YearFactionInstitutions, YearPlaceOverride, YearRecord};
use crate::trade::{NavKind, RoadComponents, place_navigability};
use crate::urban_adapter::UrbanWorld;
use crate::way_class::WayClass;
use crate::{FactionAggregates, FactionAggregatesInput, FactionPlace, NamedSettlement, Way};

/// How much of a way's own kilometres count toward
/// [`cartalith_civ::manpower::ManpowerInput::road_density`], by
/// [`WayClass`]. A track carries a messenger; a highway carries a baggage
/// train, which is the thing an army actually needs.
///
/// The tiers are the reference's own classification
/// (`civ_consolidate_and_smooth_ways`' `maxU` thresholds), not a second
/// vocabulary invented here. The weights themselves are this port's
/// judgement (`MILITARY_MANPOWER_SCOPE.md`, no reference model), calibrated
/// together with [`ROAD_DENSITY_REF_KM_PER_1000_KM2`].
///
/// **Not the planner/router table, on purpose** (found-bug sweep 2026-10-11,
/// R4). `way_class::planner_speed`/`router_discount` answer "how fast is a party
/// on this way"; this answers "how much of this way's length is army-grade
/// road". They are different quantities (a track is 0.85x the road's speed to
/// the planner but 0.30/0.55 of its logistics weight here), so this is not
/// derived from them; it shares the class set instead: an exhaustive `match`
/// over [`WayClass`], so a new class is a compile error here, and a test walks
/// `WayClass::ALL`. `None` for a sea lane: lanes are counted separately,
/// through `sea_share`, because a lane is not a road and its length says
/// nothing about how much of the interior it reaches -- never a zero weight
/// standing in for "not a road".
fn way_logistics_weight(c: WayClass) -> Option<f64> {
    match c {
        WayClass::Highway => Some(1.00),
        WayClass::Regional => Some(0.80),
        WayClass::Road => Some(0.55),
        // A village's connector (`_civConnectVillageAddons`) is a dirt track
        // too, and weighs as one.
        WayClass::Track | WayClass::Ancient => Some(0.30),
        WayClass::SeaLane => None,
    }
}

/// The weighted way length per 1 000 km² of territory at which
/// `road_density` reads `1.0`.
///
/// **Measured, not guessed, and the first value was wrong.** Anchoring on
/// the Roman empire's ~80 000 km of built road over ~5 000 000 km²
/// (~16 km/1 000 km²) suggested `40`. On real generated worlds that made
/// roads a dead term: a 33-settlement world's six factions came out at
/// 1.1-9.1 weighted km/1 000 km², so `road_density` read 0.03-0.23 and
/// contributed at most 0.10 of a logistics capacity that ranged 0.37-0.53.
/// The mistake is a category one — this port's way network is *inter-
/// settlement trunk roads only*, with no local lanes, farm tracks or streets
/// in it, so it is not comparable to a real road inventory.
///
/// `10` is calibrated against what the way network actually produces, and it
/// makes roads carry real weight: the same six factions spread 0.11-0.91.
const ROAD_DENSITY_REF_KM_PER_1000_KM2: f64 = 10.0;

/// One settlement's fortification row, built once and reused by both
/// entry points.
pub struct Defence {
    pub tid: u64,
    pub name: String,
    pub faction: i32,
    pub kind: &'static str,
    pub spec: &'static str,
    pub walled: bool,
    pub defensibility: f64,
    pub pop: u32,
}

/// What the military chain (defences -> aggregates -> manpower rows) reads
/// from a [`WorldGen`], borrowed, so the same code runs without a live
/// `WorldGen` (a `GodotClass`, not constructible in a unit test).
///
/// Introduced 2026-10-25 for G1-0 (`GOVERNMENTS_SCOPE.md` §8), whose harness
/// (`g1_baseline.rs`) must measure **the app's** manpower figures on generated
/// worlds rather than a copy of this file's input assembly. The `WorldGen`
/// methods `defences_of`, `aggregates_of` and `manpower_rows_of` build one
/// of these and delegate, so the app and the harness share one body. A pure
/// move: no arithmetic, order or input changed. Must never grow a field the
/// `WorldGen` path does not fill from the same source.
pub struct MilWorld<'a> {
    pub civ: &'a CivData,
    pub ws: &'a cartalith_engine::WorldState,
    pub gw: usize,
    pub gh: usize,
    pub world: bool, // `WorldGen::world`: the map wraps
    /// `WorldGen::sea_level`, the effective sea level (kept equal to
    /// `ws.sea_level` by that field's own invariant).
    pub sea: f64,
    pub map_width_km: f64,
    /// `WorldParams::peak_m`, read only by [`CivData::lithology`].
    pub peak_m: f64,
    /// `WorldGen::seed`, read only as `UrbanWorld::world_seed`.
    pub seed: i32,
    /// `WorldParams::urban_river_kind_map`, read only as
    /// `UrbanWorld::river_kind_from_map` (the water-access row's river test).
    pub river_kind_map: bool,
    /// `WorldParams::improved_agrarian_levy` (Ruling IN item 3), read only as the flag of
    /// `civ_military_manpower_world_with`, so the knowledge base and CIVIL ▸ Military read the same bracket-3 levy.
    pub improved_agrarian_levy: bool,
}

/// The military chain's bodies, moved here from `impl WorldGen` (see
/// [`MilWorld`]).
impl MilWorld<'_> {
    /// Per-faction aggregates (land, population, places, fortification and, when `with_resources`, the resource stock) for the
    /// live or recorded year in `view`, using `defences` for which places are walled. With `with_resources` it rebuilds the
    /// biome, lithology and resource potentials from the world, which is the expensive part; without it the resource column is
    /// left out. Must never report a faction's figures from a different year than `view`.
    pub fn aggregates_of(
        &self,
        view: &CivView,
        defences: &[Defence],
        with_resources: bool,
    ) -> FactionAggregates {
        let (civ, ws, gw, gh, sea) = (self.civ, self.ws, self.gw, self.gh, self.sea);
        if !with_resources {
            return self.aggregate_call(view, defences, None);
        }
        let biome = crate::build_biome_raster(
            &civ.water_bodies,
            &ws.temperature,
            &ws.rainfall,
        );
        let lithology = civ.lithology(ws, sea, self.peak_m);
        // `scarcity=true, scarcity_legacy=false` — the production defaults
        // `currentResourcePotentials()` runs with, not a choice made here.
        let resources = crate::build_resource_potentials(
            &lithology,
            Some(&ws.boundary_type),
            Some(&ws.shear_field),
            Some(&ws.flow_discharge),
            Some(&biome),
            &ws.field,
            &ws.rainfall,
            &ws.age_field,
            gw,
            gh,
            sea,
            Some(&ws.volcanic_field),
            true, false, self.world,
        );
        self.aggregate_call(view, defences, Some(&resources))
    }

    /// One [`Defence`] per settlement in `settlements`: its wall specification, whether it is walled, and its defensibility,
    /// from its tier, population, relative elevation and any wall, age or specialisation override in force for the year
    /// (`overrides`). The order matches `settlements`, which [`Self::aggregate_call`] relies on when it zips the two.
    pub fn defences_of(
        &self,
        settlements: &[NamedSettlement],
        overrides: Option<&std::collections::BTreeMap<u64, YearPlaceOverride>>,
    ) -> Vec<Defence> {
        let (civ, ws) = (self.civ, self.ws);
        let (gw, gh, sea) = (self.gw, self.gh, self.sea);
        settlements
            .iter()
            .map(|s| {
                let e = civ.place_extras.resolve_for_reading(overrides, s.tid);
                let r = civ_relative_elevation(
                    &ws.field,
                    gw,
                    gh,
                    sea,
                    s.placement.x as f64,
                    s.placement.y as f64,
                );
                let p = WallPlace {
                    walls_override: e.walls,
                    kind: s.placement.kind,
                    pop: s.pop as f64,
                    fortified_trait: e.traits.iter().any(|t| t == "fortified"),
                    age_override: e.age.map(f64::from),
                    specialisation: if e.specialisation.is_empty() {
                        None
                    } else {
                        Some(e.specialisation.as_str())
                    },
                    relative_elevation: r,
                };
                let spec = um_wall_spec(&p);
                let walled = um_infer_walls(&p);
                Defence {
                    tid: s.tid,
                    name: s.name.clone(),
                    faction: s.placement.faction,
                    kind: kind_key(s.placement.kind),
                    spec,
                    walled,
                    defensibility: civ_place_defensibility(r, walled),
                    pop: s.pop,
                }
            })
            .collect()
    }

    /// Runs `faction_aggregates` over `view` (live or a recorded year) for this world, with
    /// optional `resources`. The "no world" case is the caller's: [`WorldGen::mil_world`]
    /// returns `None` there, which callers report as unavailable rather than as zero armies.
    pub(crate) fn aggregate_call(
        &self,
        view: &CivView,
        defences: &[Defence],
        resources: Option<&crate::ResourcePotentials>,
    ) -> FactionAggregates {
        let (civ, ws, gw, gh, sea) = (self.civ, self.ws, self.gw, self.gh, self.sea);
        let has_religion = civ.faction_roster.has_religion_flags(&civ.religions);
        let input = FactionAggregatesInput {
            faction_count: civ.faction_roster.0.len(),
            gw,
            gh,
            sea,
            map_width_km: self.map_width_km,
            field: &ws.field,
            territory: Some(view.territory),
            density: None,
            resources,
            // The terrain-mix half of the aggregate; neither readout here
            // reads `terrain_mix`, and `civ_faction_terrain_fits` is the
            // call that pays for those two extra passes.
            biome: None,
            flow: None,
            flow_thresh: f64::INFINITY,
            ocean_dist: None,
            faction_has_religion: Some(&has_religion),
        };
        let places: Vec<FactionPlace> = view
            .settlements
            .iter()
            .zip(defences)
            .map(|(s, d)| FactionPlace { fortified: d.walled, ..FactionPlace::from_settlement(s) })
            .collect();
        crate::civ_faction_aggregates(&input, &places)
    }

    /// The military manpower rows, one per faction from 1, for `view` and its already-computed aggregates `agg`: the people the
    /// faction's land sustains, its settlements' water access, its road kilometres (a way between two factions counts for
    /// neither) and its road components, as the inputs of the manpower model. Reads only; a faction with no territory yields
    /// a row of zero capacity, which is a real zero, not a missing one.
    pub fn manpower_rows_of(&self, view: &CivView, agg: &FactionAggregates) -> Vec<ManpowerRow> {
        let (civ, ws) = (self.civ, self.ws);
        let n_f = civ.faction_roster.0.len();
        let (gw, gh) = (self.gw, self.gh);
        let cell_km = self.map_width_km / (gw.max(1) as f64);
        let cell_km2 = cell_km * cell_km;

        // People each faction's own land sustains -- the same integral
        // `civ_agrarian_regional_total` takes over the whole map.
        let mut land_capacity = vec![0.0f64; n_f];
        if civ.dens.len() == gw * gh && view.territory.len() == gw * gh {
            for (i, &f) in view.territory.iter().enumerate() {
                if f > 0 && (f as usize) < n_f {
                    land_capacity[f as usize] += f64::from(civ.dens[i]) * cell_km2;
                }
            }
        }

        // Water access, per settlement. The same `UrbanWorld` shape
        // `civ_trade_bridge.rs` builds, with the same deliberately-empty
        // `river_polys`: `um_site_kind_from_terrain` reads `field` and either
        // `flow`/`flow_thresh` (the reference) or `order` (the map's river,
        // `river_kind_from_map`), and never consults the traced polylines, so
        // the expensive trace is not paid for a share.
        let polys: Vec<Vec<(f64, f64)>> = Vec::new();
        let world = UrbanWorld {
            field: &ws.field,
            flow: &ws.flow_discharge,
            water_bodies: &civ.water_bodies,
            order: ws.stream_order.as_deref(),
            river_polys: &polys,
            gw,
            gh,
            sea_level: self.sea,
            map_width_km: self.map_width_km,
            flow_thresh: cartalith_hydrology::river_flow_thresh(gw, gh, gw, self.map_width_km),
            world_seed: self.seed,
            river_kind_from_map: self.river_kind_map,
            map_water: None,
        };
        let nav: Vec<NavKind> =
            view.settlements.iter().map(|s| place_navigability(&world, s).kind).collect();

        // Way length per faction, weighted by tier. A way whose two ends sit
        // in different factions counts for neither: it is a road *between*
        // polities, and crediting both with it would let a shared frontier
        // road make two states look better supplied than either is.
        let mut road_km = vec![0.0f64; n_f];
        for w in view.ways {
            let (Some(a), Some(b)) = (view.settlements.get(w.a_idx), view.settlements.get(w.b_idx))
            else {
                continue;
            };
            let f = a.placement.faction;
            // A generated way is never a sea lane, so `None` cannot occur
            // here; if it ever did, the way would simply not count as road.
            if f > 0 && (f as usize) < n_f && f == b.placement.faction
                && let Some(weight) = way_logistics_weight(WayClass::from(w.way_type))
            {
                road_km[f as usize] += w.km * weight;
            }
        }

        let mut rc = RoadComponents::build(view.settlements.len(), view.ways);

        let inputs: Vec<ManpowerInput> = (1..n_f)
            .map(|f| {
                let entry = &civ.faction_roster.0[f];
                let mine: Vec<usize> = view
                    .settlements
                    .iter()
                    .enumerate()
                    .filter(|(_, s)| s.placement.faction == f as i32)
                    .map(|(i, _)| i)
                    .collect();
                let count = mine.len() as f64;

                // A faction with no capital reaches nothing by definition:
                // there is no seat for a road to run back to.
                let capital = agg.by_faction.get(f).and_then(|a| a.capital);
                let capital_road_reach = match (capital, count > 0.0) {
                    (Some(c), true) => {
                        mine.iter().filter(|&&i| rc.connected(i, c)).count() as f64 / count
                    }
                    _ => 0.0,
                };
                let share = |pred: fn(NavKind) -> bool| {
                    if count > 0.0 {
                        mine.iter().filter(|&&i| nav.get(i).copied().is_some_and(pred)).count()
                            as f64
                            / count
                    } else {
                        0.0
                    }
                };

                let territory_km2 =
                    agg.by_faction.get(f).map_or(0.0, |a| a.territory_km2).max(0.0);
                let road_density = if territory_km2 > 0.0 {
                    (road_km[f] / (territory_km2 / 1000.0)) / ROAD_DENSITY_REF_KM_PER_1000_KM2
                } else {
                    0.0
                };

                let (ag_tech, government) = resolve_institutions(
                    (&entry.ag_tech, &entry.government),
                    view.institutions(),
                    f,
                );
                ManpowerInput {
                    nucleated_pop: agg.by_faction.get(f).map_or(0.0, |a| a.pop),
                    farmers_per_urbanite: civ_ag_tech_by_key(ag_tech).farmers_per_urbanite,
                    land_capacity: land_capacity[f],
                    government,
                    capital_road_reach,
                    road_density,
                    navigable_share: share(NavKind::navigable),
                    sea_share: share(|k| k == NavKind::Sea),
                }
            })
            .collect();
        // One world, one land reference: `land_capacity` above integrates
        // physical km² while the settlement populations it is divided by do
        // not, so the raw ratio is map scale. `civ_military_manpower_world`
        // divides it out (owner ruling AI, option (b)).
        // Ruling IN item 3: the bracket-3 levy bonus follows the world's switch, read fresh here.
        let rows = civ_military_manpower_world_with(&inputs, self.improved_agrarian_levy);
        let reference = world_land_reference(&inputs);
        inputs
            .iter()
            .zip(rows)
            .map(|(i, m)| ManpowerRow { manpower: m, land_capacity: i.land_capacity, land_reference: reference })
            .collect()
    }
}

/// Which settlements, roads and claims a reading is taken from -- the live
/// world, or one recorded year's snapshot (MM-8, `MILITARY_MANPOWER_SCOPE.md`
/// §5.7). A snapshot's `ways` index into its own `settlements`, so the two
/// always travel together.
pub struct CivView<'a> {
    pub settlements: &'a [NamedSettlement],
    pub ways: &'a [Way],
    pub territory: &'a [i32],
    /// The year's recorded institutions/overrides. `None` for the live world, and a
    /// recorded year then reads today's (see [`YearRecord`]); its members are
    /// individually optional.
    pub record: Option<&'a YearRecord>,
}

impl<'a> CivView<'a> {
    /// The year's recorded place-editor overrides, or `None` when the view is the live
    /// world or the year recorded none (both read today's table).
    pub fn overrides(&self) -> Option<&'a std::collections::BTreeMap<u64, YearPlaceOverride>> {
        self.record.and_then(|r| r.place_overrides.as_ref())
    }

    /// The year's recorded faction institutions, or `None` (read today's roster).
    pub fn institutions(&self) -> Option<&'a [YearFactionInstitutions]> {
        self.record.and_then(|r| r.institutions.as_deref())
    }

    /// The live view: today's settlements, ways and territory, with no recorded year, so every `overrides`/`institutions` lookup falls back to today's tables.
    pub fn live(civ: &'a CivData) -> Self {
        CivView { settlements: &civ.settlements, ways: &civ.ways, territory: &civ.territory, record: None }
    }
}

/// One faction's `(ag_tech, government)` keys for a military reading: the year's recorded pair
/// when `recorded` holds a **non-empty** key for faction `f`, else `live`'s (today's).
///
/// Resolved **per key**, so a hand-edited record with a blank `government` falls back to
/// today's for that one key rather than reading a blank as a government. A faction id at or
/// past the end of `recorded` was added after the year and reads today's. Must never be
/// called with a live entry for a different faction than `f`.
pub fn resolve_institutions<'a>(
    live: (&'a str, &'a str),
    recorded: Option<&'a [YearFactionInstitutions]>,
    f: usize,
) -> (&'a str, &'a str) {
    let Some(r) = recorded.and_then(|v| v.get(f)) else { return live };
    let pick = |rec: &'a str, today: &'a str| if rec.is_empty() { today } else { rec };
    (pick(&r.ag_tech, live.0), pick(&r.government, live.1))
}

/// [`WorldGen::garrisons_of`]'s body: every settlement's garrison in `view`.
/// `grid` is `(gw, gh, wrap_x)`; `params` supplies the exposure scale and the
/// two loose-settlement inputs below.
///
/// With factions, each faction's parts sum to its rounded standing army from
/// `rows` (the rows CIVIL > Military prints), so the two never disagree
/// (`civ_garrisons`, unchanged).
///
/// A **loose** settlement (faction `0`) keeps its own defence force,
/// [`cartalith_civ::garrison::loose_garrison`]:
///
/// - always in a world with no faction at all (Ruling GI, owner 2026-11-21):
///   there is no faction army to split;
/// - in a world with factions only when `params.loose_garrisons` is on (Ruling
///   GK, owner 2026-11-22; a `DECISIONS.md` §7p switch, off at the parity
///   boundary and in old saves, where an unclaimed place keeps MM-6's `None`).
///
/// Either way it is read with the world's base agricultural technology
/// (`params.base_ag_tech`, Ruling GK item 2), never a faction's row. The
/// zero-faction branch is taken on the roster's count, never on an empty `rows`.
pub fn garrisons_for(
    civ: &CivData,
    view: &CivView,
    defences: &[Defence],
    rows: &[ManpowerRow],
    grid: (usize, usize, bool),
    params: &cartalith_engine::CivParams,
) -> Vec<Option<Garrison>> {
    if defences.len() != view.settlements.len() {
        return vec![None; view.settlements.len()];
    }
    let places: Vec<GarrisonPlace> = view
        .settlements
        .iter()
        .zip(defences)
        .map(|(s, d)| GarrisonPlace {
            faction: s.placement.faction,
            pop: f64::from(s.pop),
            walled: d.walled,
            is_capital: garrison_is_capital(s.placement.faction, s.placement.capital),
            kind: s.placement.kind,
            x: s.placement.x as f64,
            y: s.placement.y as f64,
        })
        .collect();
    // `seeded_with_tech`'s own reading of the index: out of range is the reference default.
    let base = usize::try_from(params.base_ag_tech)
        .ok()
        .and_then(|i| crate::roster::AG_TECH_LEVELS.get(i))
        .map_or("traditionalAgrarian", |l| l.key);
    let f = civ_ag_tech_by_key(base).farmers_per_urbanite;
    if civ.faction_roster.count() == 0 {
        return places.iter().map(|p| loose_garrison(p, f)).collect();
    }
    let n_f = civ.faction_roster.0.len();
    let standing: Vec<Option<f64>> = (0..n_f)
        .map(|f| if f == 0 { None } else { rows.get(f - 1).map(|r| r.manpower.standing_army) })
        .collect();
    let mut out = civ_garrisons(&GarrisonInput {
        places: &places,
        territory: view.territory,
        gw: grid.0,
        gh: grid.1,
        wrap_x: grid.2,
        standing: &standing,
        exposure_scale: params.garrison_exposure_scale,
    });
    if params.loose_garrisons {
        for (g, p) in out.iter_mut().zip(&places) {
            if p.faction <= 0 {
                *g = loose_garrison(p, f);
            }
        }
    }
    out
}

/// Ruling AZ (2026-09-28, `LARGE_ITEM_RULINGS.md`): the garrison rule's own
/// `is_capital` predicate -- true only for a settlement actually flagged as
/// its faction's seat, never a fallback pick. A free function (not a
/// `WorldGen` method) so it is unit-testable without a live gdext runtime
/// (`cargo test` cannot construct a `Base<RefCounted>`, `MISTAKES.md`).
///
/// `FactionAggregates::capital` -- the pick this no longer reads -- falls
/// back to the highest-population settlement of any kind when a faction has
/// no `Capital`/`Metropolis` place, which is right for its own callers (the
/// aggregate's own capital-tier military score, `capital_road_reach` in the
/// manpower model, and the faction summary's display name) but wrong here: a
/// garrison rule that gave the capital weight to a "best guess" would carry
/// it on a settlement the dock itself marks `Capital: no`.
fn garrison_is_capital(faction: i32, seat: bool) -> bool {
    faction > 0 && seat
}

/// One faction's [`cartalith_civ::manpower::Manpower`], plus the two land
/// figures its `ecological_factor` was read from, so the shell can show the
/// working behind the normalisation rather than only its result.
pub struct ManpowerRow {
    pub manpower: crate::manpower::Manpower,
    /// Σ `dens × cellKm²` over the faction's territory, before normalisation.
    pub land_capacity: f64,
    /// [`world_land_reference`]; `None` when the world has no land figures or
    /// no population, and then the dictionary omits the key.
    pub land_reference: Option<f64>,
}

/// The tier key the shell labels with — the reference's own
/// `CIV_SETTLEMENT_CLASSES` keys, not a second vocabulary.
fn kind_key(k: crate::SettlementKind) -> &'static str {
    use crate::SettlementKind::*;
    match k {
        Metropolis => "metropolis",
        Capital => "capital",
        City => "city",
        Town => "town",
        Village => "village",
        Hamlet => "hamlet",
    }
}

/// [`WorldGen::set_garrison_exposure_scale`]'s range. `0` turns the border
/// term off entirely. The upper end is this port's own judgement, not a
/// reference figure (the reference has no such control at all,
/// `MILITARY_MANPOWER_SCOPE.md` §5.6's own "the owner may want to rule on
/// it"): beyond `5`, the border term alone would already outweigh the whole
/// walls+capital multiplier (`1 .. 1/POP_WEIGHT`, at most `≈2.22`), at which
/// point the dial is no longer adding emphasis to a border place so much as
/// deciding the split by itself -- a wide enough range to explore that
/// without a slider whose far end is meaningless.
///
/// `pub(crate)`, not private: `project_bridge.rs`'s
/// `resolve_garrison_exposure_scale` clamps a legacy `factions.json` value
/// read from a project saved between 382945a and the `CivParams` fold-in to
/// this same range, so a hand-edited or otherwise out-of-range old value
/// cannot reach `self.params` unclamped through that path either. Duplicated
/// as a literal pair in the engine's `params.rs`'s `civ.garrison_exposure_scale`
/// `ParamSpec` row rather than imported -- see that row's own comment for why
/// (that table is the engine's, which cannot see this crate).
pub const GARRISON_EXPOSURE_SCALE_MIN: f64 = 0.0;

// Upper bound is this port's own judgement, not a reference figure; see the doc above (`MILITARY_MANPOWER_SCOPE.md` §5.6).
pub const GARRISON_EXPOSURE_SCALE_MAX: f64 = 5.0;

/// Tests for the logistics weight table (found-bug sweep R4).
#[cfg(test)]
mod way_logistics_weight_tests {
    use super::way_logistics_weight;
    use crate::way_class::{planner_row, WayClass};
    use crate::WayType;

    /// Protects: R4's one-class-set rule. Walking `WayClass::ALL`, every land class
    /// (one with a planner row) has a logistics weight and the sea lane, which has
    /// none, has no weight rather than a stand-in zero; every generated `WayType`
    /// therefore gets a weight. And the values themselves, as literals (the
    /// `MILITARY_MANPOWER_SCOPE.md` calibration this table was shipped with), so a
    /// re-keying cannot move military output.
    #[test]
    fn every_land_class_has_a_weight_and_the_sea_lane_has_none() {
        for c in WayClass::ALL {
            assert_eq!(way_logistics_weight(c).is_some(), planner_row(c).is_some(), "{c:?}");
        }
        let w = |t: WayType| way_logistics_weight(WayClass::from(t));
        assert_eq!(
            [w(WayType::Highway), w(WayType::Regional), w(WayType::Road), w(WayType::Track), w(WayType::Ancient)],
            [Some(1.00), Some(0.80), Some(0.55), Some(0.30), Some(0.30)]
        );
        assert_eq!(way_logistics_weight(WayClass::SeaLane), None);
    }
}

/// Tests for the Ruling AZ garrison capital predicate, plain Rust because the `#[func]` wrappers need a live gdext runtime.
#[cfg(test)]
mod garrison_is_capital_tests {
    use super::garrison_is_capital;

    /// Protects: Ruling AZ's garrison `is_capital` is true only for a claimed place (faction above 0) that is flagged as its faction's seat, never for an unmarked place, an unclaimed one or an invalid faction id.
    #[test]
    fn true_only_for_a_real_seat_of_a_claimed_place() {
        assert!(garrison_is_capital(1, true));
        assert!(!garrison_is_capital(1, false), "not marked -- no fallback pick");
        assert!(!garrison_is_capital(0, true), "unclaimed carries no faction's seat");
        assert!(!garrison_is_capital(-1, true), "an invalid faction id is not claimed either");
    }
}

/// Tests for the year-record helpers that resolve a recorded year's institutions against today's roster.
#[cfg(test)]
mod year_record_tests {
    use super::{resolve_institutions, YearFactionInstitutions};
    use crate::manpower::{civ_military_manpower_world, ManpowerInput};
    use crate::roster::civ_ag_tech_by_key;

    /// Fixture: one faction's recorded `ag_tech` and `government` keys; an empty string stands for a blank recorded key.
    fn inst(ag: &str, gov: &str) -> YearFactionInstitutions {
        YearFactionInstitutions { ag_tech: ag.to_string(), government: gov.to_string() }
    }

    /// Protects: not recorded (`None`) reads today's whole; a recorded faction wins over
    /// today's; a blank recorded key falls back for that key only; a faction added after
    /// the record (id past its end) reads today's.
    #[test]
    fn resolve_institutions_prefers_the_record_per_key_and_falls_back_to_today() {
        let live = ("farm_a", "gov_a");
        assert_eq!(resolve_institutions(live, None, 1), live);
        let rec = [inst("", ""), inst("farm_r", "gov_r"), inst("", "gov_only")];
        assert_eq!(resolve_institutions(live, Some(&rec), 1), ("farm_r", "gov_r"));
        assert_eq!(resolve_institutions(live, Some(&rec), 2), ("farm_a", "gov_only"));
        assert_eq!(resolve_institutions(live, Some(&rec), 3), live, "added after the record");
    }

    /// Protects: the owner-visible point of the row. The same world is read twice after
    /// today's government changes from "monarchy" to "empire": a year that recorded
    /// "monarchy" keeps its original standing army, a year that recorded nothing follows
    /// today's "empire" -- and the two differ, so the test cannot pass by both paths
    /// reading the same value.
    #[test]
    fn a_changed_government_moves_a_past_years_reading_only_when_that_year_did_not_record_it() {
        let today = ("hunter_gatherer", "empire");
        let recorded = [inst("", ""), inst("hunter_gatherer", "monarchy")];
        let standing = |gov: &str| {
            let input = ManpowerInput {
                nucleated_pop: 450_000.0,
                farmers_per_urbanite: civ_ag_tech_by_key(today.0).farmers_per_urbanite,
                land_capacity: 1_050_000.0,
                government: gov,
                capital_road_reach: 0.9,
                road_density: 0.7,
                navigable_share: 0.6,
                sea_share: 0.5,
            };
            civ_military_manpower_world(&[input])[0].standing_army
        };
        let (_, gov_recorded) = resolve_institutions(today, Some(&recorded), 1);
        let (_, gov_unrecorded) = resolve_institutions(today, None, 1);
        assert_eq!(gov_recorded, "monarchy");
        assert_eq!(gov_unrecorded, "empire");
        assert_ne!(standing(gov_recorded), standing(gov_unrecorded), "government must matter");
        assert_eq!(standing(gov_unrecorded), standing("empire"));
        assert_eq!(standing(gov_recorded), standing("monarchy"));
    }
}

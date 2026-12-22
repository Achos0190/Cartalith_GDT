//! CIVIL ▸ Military and CIVIL ▸ Relationships — `GUI_GAP_REGISTER.md`
//! **CV-25** and **CV-26**.
//!
//! Its own file with a `#[godot_api(secondary)]` block, following
//! `geojson_bridge.rs` and `export_raster.rs`, because both readouts are
//! self-contained modal-open queries with no state of their own.
//!
//! ## What each one is, in one line
//!
//! - [`WorldGen::civ_military_summary`] — three things under one call,
//!   because all three come off the same aggregate and paying for it once
//!   is the point:
//!   - `_civFactionAggregates`' `power.military` per faction, and the
//!     reference's own fortification ladder (`cartalith_civ::military`) per
//!     settlement. **Both ports.**
//!   - `cartalith_civ::manpower`'s four headcounts per faction, nested
//!     under each faction row's `manpower` key.
//!     **New — `MILITARY_MANPOWER_SCOPE.md`, no reference at any line.**
//! - [`WorldGen::civ_faction_relations`] — the derived, recomputed
//!   faction-to-faction edge (`cartalith_civ::relations`). **New, and
//!   deliberately small**; see that module's doc for the four terms.
//!
//! ## `power.military` is kept as it is, and the reason is worth stating
//!
//! `MILITARY_MANPOWER_SCOPE.md` raises whether the 0-100 axis should become
//! a presentation of the manpower model. It is deliberately **not**: it is a
//! golden-verified port of the reference's own formula
//! (`0.45·normPop + 0.35·fortifiedFraction + 0.20·capitalTierNorm`), and
//! rewriting it to derive from a model the reference does not have would
//! break that parity to gain nothing the headcounts do not already say
//! better. The two answer different questions — one is *this faction against
//! the others on this map*, the other is *how many people, in absolute
//! terms* — so they are reported side by side and the shell says which is
//! which. Recorded here rather than only in the scope document, because this
//! file is where somebody would go to change it.
//!
//! ## The one behaviour change worth stating
//!
//! `FactionPlace::from_settlement` hard-wires `fortified: false`, because
//! `cartalith-civ` is stateless and the `umWalls` override lives here in
//! `place_extras`. So every existing caller of `civ_faction_aggregates` in
//! this crate has been feeding the military axis a constant zero for its
//! `0.35*fortifiedFraction` term.
//!
//! This module composes the place rows itself — `um_infer_walls` per
//! settlement, then `FactionPlace { fortified, ..from_settlement(s) }` —
//! which is what the reference's own aggregate pass does
//! (`if(_umInferWalls(p)) b.fortifiedCount++`). That makes this file's
//! numbers *closer* to the reference than [`WorldGen::civ_faction_terrain_fits`]'s,
//! which does not need `fortified` and is left alone rather than perturbed:
//! its golden output is the terrain mix, and nothing in it reads `power`.

use godot::prelude::*;

use cartalith_civ::military::{
    WallPlace, civ_place_defensibility, civ_relative_elevation, um_infer_walls, um_wall_spec,
};
use cartalith_civ::manpower::{ManpowerInput, civ_military_manpower_world_with, world_land_reference};
use cartalith_civ::relations::{FactionRelationsInput, civ_faction_relations};
use cartalith_civ::roster::civ_ag_tech_by_key;
use cartalith_civ::trade::{NavKind, RoadComponents, place_navigability};
use cartalith_civ::urban_adapter::UrbanWorld;
use cartalith_civ::campaign::year_in_force;
use cartalith_civ::garrison::{Garrison, GarrisonInput, GarrisonPlace, civ_garrisons, loose_garrison};
use cartalith_civ::timeline::{
    YearFactionInstitutions, YearPlaceOverride, YearRecord, civ_territory_at,
};
use cartalith_civ::way_class::WayClass;
use cartalith_civ::{
    FactionAggregates, FactionAggregatesInput, FactionPlace, NamedSettlement, Way,
};

use crate::{CivData, WorldGen, WorldSource};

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
pub(crate) struct Defence {
    tid: u64,
    name: String,
    faction: i32,
    kind: &'static str,
    spec: &'static str,
    walled: bool,
    defensibility: f64,
    pop: u32,
}

impl WorldGen {
    /// Every settlement's wall spec and defensive strength, in
    /// `civ.settlements` order.
    ///
    /// Reads the place editor's own `umWalls`/`umAge`/`traits`/
    /// `specialisation` overrides out of `place_extras`, so an edit made in
    /// ED-03 is visible here. **No longer the only such consumer**, which
    /// this comment claimed until 2026-09-03:
    /// [`crate::urban_bridge`]'s `urban_layouts` now hands the same four to
    /// `settlement_layout_with` as a `PlaceOverrides`, so an override
    /// changes the drawn town as well as this card's wall rung.
    fn defences(&self) -> Vec<Defence> {
        match self.civ.as_ref() {
            Some(civ) => self.defences_of(&civ.settlements, None),
            None => Vec::new(),
        }
    }

    /// [`Self::defences`] over any settlement list -- the live one, or a
    /// recorded year's (MM-8). The place editor's overrides are read by `tid`
    /// through [`PlaceExtrasTable::resolve_for_reading`]: from the live table when
    /// `overrides` is `None` (the live world, and any year recorded before
    /// overrides were kept -- `MILITARY_MANPOWER_SCOPE.md` §5.7), from the year's
    /// own record when it has one. Must never mix the two for one year: a `tid`
    /// the record omits is a recorded "no override", not a licence to read today's.
    fn defences_of(
        &self,
        settlements: &[NamedSettlement],
        overrides: Option<&std::collections::BTreeMap<u64, YearPlaceOverride>>,
    ) -> Vec<Defence> {
        match self.mil_world() {
            Some(m) => m.defences_of(settlements, overrides),
            None => Vec::new(),
        }
    }

    /// `civ_faction_aggregates` with the fortification term actually fed —
    /// see this module's header. Returns `None` before any world exists.
    ///
    /// ## What is and is not supplied to it
    ///
    /// **`resources` is rebuilt on demand**, because CV-26's trade term
    /// reads the aggregate's `imports`/`exports` and those come from
    /// `resourceMean` against the world mean. `compute_civilisation` frees
    /// the resource rasters, so this rebuilds the three passes they need
    /// (biome, lithology, potentials) — the same on-demand-rebuild shape
    /// [`WorldGen::civ_faction_terrain_fits`] already uses for the biome and
    /// ocean-distance fields, and the reason both are modal-open calls
    /// rather than per-frame ones.
    ///
    /// **`density` is deliberately absent.** The reference passes
    /// `currentPopulationDensity()`; the only per-cell density this port
    /// retains is `CivData::dens`, which is `civ_current_agrarian_density`
    /// — a *different field*, and substituting it would silently change
    /// `foodProductionCapacity` away from the reference's number. So the
    /// food half of the trade balance is absent, which puts `food` in every
    /// faction's imports and nobody's exports. That costs nothing:
    /// `civ_faction_relations` discounts any good no faction supplies, for
    /// exactly this reason (see its `trade_complement`).
    fn aggregates_with_walls(&self, defences: &[Defence]) -> Option<FactionAggregates> {
        let civ = self.civ.as_ref()?;
        self.aggregates_of(&CivView::live(civ), defences, true)
    }

    /// [`Self::aggregates_with_walls`] over any [`CivView`].
    ///
    /// `with_resources = false` skips the three resource passes. That changes
    /// only the trade half (`imports`/`exports`); `pop`, `capital` and
    /// `territory_km2` -- everything [`Self::manpower_rows_of`] and the
    /// garrisons read -- are computed before and apart from `resources` in
    /// `civ_faction_aggregates`, so a garrison-only read (the right dock, the
    /// place editor) gets the same headcounts without paying for them.
    fn aggregates_of(
        &self,
        view: &CivView,
        defences: &[Defence],
        with_resources: bool,
    ) -> Option<FactionAggregates> {
        self.mil_world().map(|m| m.aggregates_of(view, defences, with_resources))
    }

    /// One [`cartalith_civ::manpower::Manpower`] per real faction, indexed
    /// `1..faction_count`, in that order.
    ///
    /// ## Where each of the five variables is actually read from
    ///
    /// Nothing here is a new pass over the grid except the one sweep over
    /// `civ.territory`, which is `O(cells)` and shares its loop with the
    /// land-capacity sum. Everything else is per-settlement or per-way.
    ///
    /// - **Agricultural labour ratio** — the roster's own `ag_tech` key
    ///   through [`civ_ag_tech_by_key`]. This is
    ///   [`cartalith_civ::roster::AG_TECH_LEVELS`]' first consumer anywhere
    ///   in this port; its module doc says outright that it had none.
    /// - **Food surplus** — `CivData::dens`
    ///   ([`cartalith_civ::timeline::civ_current_agrarian_density`]) summed
    ///   over the faction's own territory cells, which is exactly what
    ///   `civ_agrarian_regional_total`'s *"Land sustains ≈ N"* readout does
    ///   for the whole map, restricted to one owner.
    /// - **Fiscal extraction** — the roster's `government` key (likewise its
    ///   first consumer) and the share of the faction's settlements that
    ///   share a [`RoadComponents`] component with its capital.
    /// - **Logistics** — the way network's four tiers by length per unit
    ///   territory, plus [`place_navigability`]'s river/sea verdict per
    ///   settlement.
    /// - **Professionalization** — derived inside the model from the two
    ///   above; nothing is read for it here.
    fn manpower_rows(&self, agg: &FactionAggregates) -> Vec<ManpowerRow> {
        match self.civ.as_ref() {
            Some(civ) => self.manpower_rows_of(&CivView::live(civ), agg),
            None => Vec::new(),
        }
    }

    /// [`Self::manpower_rows`] over any [`CivView`] -- MM-8 reads a recorded
    /// year through this. Settlements, ways and territory come from the view;
    /// `dens` and the water/terrain fields are live, since no year changes
    /// them; ag-tech and government come from the view's [`YearRecord`] when
    /// the year has one and from the live roster otherwise
    /// (`MILITARY_MANPOWER_SCOPE.md` §5.7, [`resolve_institutions`]).
    fn manpower_rows_of(&self, view: &CivView, agg: &FactionAggregates) -> Vec<ManpowerRow> {
        match self.mil_world() {
            Some(m) => m.manpower_rows_of(view, agg),
            None => Vec::new(),
        }
    }

    /// The borrowed world the military chain reads ([`MilWorld`]), or `None`
    /// before a generated world with a civ layer exists (a loaded save has no
    /// `WorldState`; every caller already reports that case as "no reading",
    /// never as zero armies).
    fn mil_world(&self) -> Option<MilWorld<'_>> {
        let (Some(civ), Some(WorldSource::Generated(ws))) = (self.civ.as_ref(), self.source.as_ref())
        else {
            return None;
        };
        Some(MilWorld {
            civ,
            ws,
            gw: self.gw.max(0) as usize,
            gh: self.gh.max(0) as usize, world: self.world,
            sea: self.sea_level,
            map_width_km: self.map_width_km,
            seed: self.seed,
            river_kind_map: self.params.urban_river_kind_map,
            improved_agrarian_levy: self.params.improved_agrarian_levy,
        })
    }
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
pub(crate) struct MilWorld<'a> {
    pub(crate) civ: &'a CivData,
    pub(crate) ws: &'a cartalith_engine::WorldState,
    pub(crate) gw: usize,
    pub(crate) gh: usize,
    pub(crate) world: bool, // `WorldGen::world`: the map wraps
    /// `WorldGen::sea_level`, the effective sea level (kept equal to
    /// `ws.sea_level` by that field's own invariant).
    pub(crate) sea: f64,
    pub(crate) map_width_km: f64,
    /// `WorldGen::seed`, read only as `UrbanWorld::world_seed`.
    pub(crate) seed: i32,
    /// `WorldParams::urban_river_kind_map`, read only as
    /// `UrbanWorld::river_kind_from_map` (the water-access row's river test).
    pub(crate) river_kind_map: bool,
    /// `WorldParams::improved_agrarian_levy` (Ruling IN item 3), read only as the flag of
    /// `civ_military_manpower_world_with`, so the knowledge base and CIVIL ▸ Military read the same bracket-3 levy.
    pub(crate) improved_agrarian_levy: bool,
}

/// The military chain's bodies, moved here from `impl WorldGen` (see
/// [`MilWorld`]).
impl MilWorld<'_> {
    /// Per-faction aggregates (land, population, places, fortification and, when `with_resources`, the resource stock) for the
    /// live or recorded year in `view`, using `defences` for which places are walled. With `with_resources` it rebuilds the
    /// biome, lithology and resource potentials from the world, which is the expensive part; without it the resource column is
    /// left out. Must never report a faction's figures from a different year than `view`.
    pub(crate) fn aggregates_of(
        &self,
        view: &CivView,
        defences: &[Defence],
        with_resources: bool,
    ) -> FactionAggregates {
        let (civ, ws, gw, gh, sea) = (self.civ, self.ws, self.gw, self.gh, self.sea);
        if !with_resources {
            return self.aggregate_call(view, defences, None);
        }
        let biome = cartalith_civ::build_biome_raster(
            &civ.water_bodies,
            &ws.temperature,
            &ws.rainfall,
        );
        let lithology = cartalith_civ::build_lithology(
            &ws.field,
            &ws.age_field,
            &ws.volcanic_field,
            &ws.crust_field,
            &ws.resistance_field,
            &ws.rainfall,
            sea,
        );
        // `scarcity=true, scarcity_legacy=false` — the production defaults
        // `currentResourcePotentials()` runs with, not a choice made here.
        let resources = cartalith_civ::build_resource_potentials(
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
    pub(crate) fn defences_of(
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
        resources: Option<&cartalith_civ::ResourcePotentials>,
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
        cartalith_civ::civ_faction_aggregates(&input, &places)
    }

    /// The military manpower rows, one per faction from 1, for `view` and its already-computed aggregates `agg`: the people the
    /// faction's land sustains, its settlements' water access, its road kilometres (a way between two factions counts for
    /// neither) and its road components, as the inputs of the manpower model. Reads only; a faction with no territory yields
    /// a row of zero capacity, which is a real zero, not a missing one.
    pub(crate) fn manpower_rows_of(&self, view: &CivView, agg: &FactionAggregates) -> Vec<ManpowerRow> {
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

impl WorldGen {
    /// [`Self::manpower_rows`]' models alone, indexed `faction - 1` -- the
    /// exact figures CIVIL ▸ Military shows, for a reader outside this file
    /// (`conflict_bridge.rs`, SP-4). Empty with no civ layer.
    pub(crate) fn manpower_by_faction(&self) -> Vec<cartalith_civ::manpower::Manpower> {
        // No live claim grid, no model: see `military_summary_of`.
        let known = self.civ.as_ref().is_some_and(|c| {
            crate::claim_grid_known(&c.territory, self.gw.max(0) as usize, self.gh.max(0) as usize)
        });
        if !known {
            return Vec::new();
        }
        let defences = self.defences();
        self.aggregates_with_walls(&defences)
            .map(|agg| self.manpower_rows(&agg).into_iter().map(|r| r.manpower).collect())
            .unwrap_or_default()
    }
}

/// Which settlements, roads and claims a reading is taken from -- the live
/// world, or one recorded year's snapshot (MM-8, `MILITARY_MANPOWER_SCOPE.md`
/// §5.7). A snapshot's `ways` index into its own `settlements`, so the two
/// always travel together.
pub(crate) struct CivView<'a> {
    settlements: &'a [NamedSettlement],
    ways: &'a [Way],
    territory: &'a [i32],
    /// The year's recorded institutions/overrides. `None` for the live world, and a
    /// recorded year then reads today's (see [`YearRecord`]); its members are
    /// individually optional.
    record: Option<&'a YearRecord>,
}

impl<'a> CivView<'a> {
    /// The year's recorded place-editor overrides, or `None` when the view is the live
    /// world or the year recorded none (both read today's table).
    fn overrides(&self) -> Option<&'a std::collections::BTreeMap<u64, YearPlaceOverride>> {
        self.record.and_then(|r| r.place_overrides.as_ref())
    }

    /// The year's recorded faction institutions, or `None` (read today's roster).
    fn institutions(&self) -> Option<&'a [YearFactionInstitutions]> {
        self.record.and_then(|r| r.institutions.as_deref())
    }

    /// The live view: today's settlements, ways and territory, with no recorded year, so every `overrides`/`institutions` lookup falls back to today's tables.
    pub(crate) fn live(civ: &'a CivData) -> Self {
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
pub(crate) fn resolve_institutions<'a>(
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
pub(crate) fn garrisons_for(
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
        .and_then(|i| cartalith_civ::roster::AG_TECH_LEVELS.get(i))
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

/// What a year-cursor reading is taken from (§5.7, Ruling AT's model).
#[derive(Debug, Clone, Copy, PartialEq)]
enum Reading {
    /// Nothing is recorded at all: the world as it stands. Most worlds never
    /// record a year, and "nothing recorded" is not "no army".
    Live,
    /// The latest recorded year at or before the cursor.
    Recorded(i64),
    /// The timeline has records, all of them after the cursor. No reading;
    /// the payload is the earliest recorded year, for the label.
    NoneInForce(i64),
    /// The year in force has a claim raster that cannot be walked or is not
    /// this grid's size (`civ_territory_at`'s corruption case).
    Unreadable(i64),
}

impl Reading {
    /// The stable string key for this reading kind, sent to GDScript as `reading`; the shell matches on these strings, so they must not be renamed.
    fn key(self) -> &'static str {
        match self {
            Reading::Live => "live",
            Reading::Recorded(_) => "recorded",
            Reading::NoneInForce(_) => "none_in_force",
            Reading::Unreadable(_) => "unreadable",
        }
    }

    /// The keys every year-aware answer carries: `reading`, and
    /// `year_in_force` / `earliest_year` only when there is one.
    fn stamp(self, out: &mut VarDictionary) {
        out.set("reading", self.key());
        match self {
            Reading::Recorded(y) | Reading::Unreadable(y) => out.set("year_in_force", y),
            Reading::NoneInForce(e) => out.set("earliest_year", e),
            Reading::Live => {}
        }
    }
}

/// A recorded year's snapshot index and its rebuilt claim raster.
type Recorded = Option<(usize, Vec<i32>)>;

/// One settlement's `(tid, faction, garrison)` in a reading.
type GarrisonRow = (u64, i32, Option<Garrison>);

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

/// Tests for the logistics weight table (found-bug sweep R4).
#[cfg(test)]
mod way_logistics_weight_tests {
    use super::way_logistics_weight;
    use cartalith_civ::way_class::{planner_row, WayClass};
    use cartalith_civ::WayType;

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
    use cartalith_civ::manpower::{civ_military_manpower_world, ManpowerInput};
    use cartalith_civ::roster::civ_ag_tech_by_key;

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

impl WorldGen {
    /// Which reading `year` gets, plus the recorded year's claims when it is
    /// one. `None` without a civilisation layer.
    fn reading_at(&self, year: i64) -> Option<(Reading, Recorded)> {
        let civ = self.civ.as_ref()?;
        if civ.timeline.is_empty() {
            return Some((Reading::Live, None));
        }
        let Some(y) = year_in_force(&civ.timeline, year) else {
            let earliest = civ.timeline.iter().map(|s| s.year).min().unwrap_or(year);
            return Some((Reading::NoneInForce(earliest), None));
        };
        let n = (self.gw.max(0) as usize) * (self.gh.max(0) as usize);
        match (civ.timeline.iter().position(|s| s.year == y), civ_territory_at(&civ.timeline, y)) {
            (Some(i), Some(t)) if t.len() == n => Some((Reading::Recorded(y), Some((i, t)))),
            _ => Some((Reading::Unreadable(y), None)),
        }
    }

    /// `f` over the view `reading` names: the live world, or the recorded
    /// snapshot. `None` when there is nothing to read (no civ layer, no year
    /// in force, an unreadable record).
    fn with_view<R>(
        &self,
        reading: Reading,
        recorded: &Recorded,
        f: impl FnOnce(&CivView) -> R,
    ) -> Option<R> {
        let civ = self.civ.as_ref()?;
        match (reading, recorded) {
            (Reading::Live, _) => Some(f(&CivView::live(civ))),
            (Reading::Recorded(_), Some((i, t))) => {
                let snap = civ.timeline.get(*i)?;
                Some(f(&CivView {
                    settlements: &snap.settlements,
                    ways: &snap.ways,
                    territory: t,
                    record: Some(&snap.record),
                }))
            }
            _ => None,
        }
    }

    /// MM-6: every settlement's garrison in `view`, in its settlement order
    /// (`MILITARY_MANPOWER_SCOPE.md` §5.6). The body is [`garrisons_for`], so a
    /// unit test reads the app's own answer.
    fn garrisons_of(
        &self,
        view: &CivView,
        defences: &[Defence],
        rows: &[ManpowerRow],
    ) -> Vec<Option<Garrison>> {
        let Some(civ) = self.civ.as_ref() else { return Vec::new() };
        garrisons_for(
            civ,
            view,
            defences,
            rows,
            (self.gw.max(0) as usize, self.gh.max(0) as usize, self.world),
            &self.params.civ,
        )
    }

    /// Every settlement's garrison in the reading `year` gets, by `tid`, plus
    /// that reading. The resource passes are skipped (see
    /// [`Self::aggregates_of`]): the headcounts do not read them.
    fn garrisons_at(&self, year: i64) -> Option<(Reading, Vec<GarrisonRow>)> {
        let (reading, recorded) = self.reading_at(year)?;
        let rows = self
            .with_view(reading, &recorded, |view| {
                let defences = self.defences_of(view.settlements, view.overrides());
                let Some(agg) = self.aggregates_of(view, &defences, false) else {
                    return Vec::new();
                };
                let manpower = self.manpower_rows_of(view, &agg);
                let g = self.garrisons_of(view, &defences, &manpower);
                view.settlements
                    .iter()
                    .zip(g)
                    .map(|(s, g)| (s.tid, s.placement.faction, g))
                    .collect()
            })
            .unwrap_or_default();
        Some((reading, rows))
    }

    /// Every garrisoned settlement's headcount in `year`'s reading, by `tid`
    /// -- the siege row's `garrison` (`campaign_bridge.rs`,
    /// `MILITARY_MANPOWER_SCOPE.md` §5.1). A settlement with no garrison is
    /// not in the map.
    pub(crate) fn garrisons_by_tid_at(&self, year: i64) -> std::collections::HashMap<u64, u64> {
        self.garrisons_at(year)
            .map(|(_, rows)| {
                rows.into_iter().filter_map(|(t, _, g)| g.map(|g| (t, g.garrison))).collect()
            })
            .unwrap_or_default()
    }

    /// The whole of `civ_military_summary`'s answer over one view. Each
    /// settlement row's `index` is into the LIVE list, which is what every
    /// shell pin reads; a recorded settlement that no longer exists live gets
    /// no `index`.
    fn military_summary_of(
        &self,
        view: &CivView,
    ) -> Option<(Array<VarDictionary>, Array<VarDictionary>)> {
        let civ = self.civ.as_ref()?;
        let defences = self.defences_of(view.settlements, view.overrides());
        let agg = self.aggregates_of(view, &defences, true)?;
        // No claim grid (a reopened archive that did not carry one): the
        // manpower model's land capacity and road density, and `overall`'s
        // political axis, are integrals over claimed cells that cannot be
        // taken. Omitted, with `absent` saying why -- never the answer an
        // empty sum gives. `military` reads population, walls and the capital
        // only, so it stands.
        let claims_known =
            crate::claim_grid_known(view.territory, self.gw.max(0) as usize, self.gh.max(0) as usize);
        let manpower = if claims_known { self.manpower_rows_of(view, &agg) } else { Vec::new() };
        let garrisons = self.garrisons_of(view, &defences, &manpower);

        let factions: Array<VarDictionary> = (1..civ.faction_roster.0.len())
            .filter_map(|f| {
                let a = agg.by_faction.get(f)?;
                let count = |spec: &str| {
                    defences.iter().filter(|d| d.faction == f as i32 && d.spec == spec).count()
                        as i64
                };
                let fortified_count =
                    defences.iter().filter(|d| d.faction == f as i32 && d.walled).count() as i64;
                let capital = a
                    .capital
                    .and_then(|i| defences.get(i))
                    .map_or_else(String::new, |d| d.name.clone());
                let entry = &civ.faction_roster.0[f];
                let (ag_tech, government) = resolve_institutions(
                    (&entry.ag_tech, &entry.government),
                    view.institutions(),
                    f,
                );
                let mut row = vdict! {
                    "faction" => f as i64,
                    "name" => entry.name.as_str(),
                    "military" => a.power.military,
                    "pop" => a.pop,
                    "settlement_count" => a.settlement_count as i64,
                    "fortified_count" => fortified_count,
                    "fortified_fraction" => a.fortified_fraction,
                    "walled_stone" => count("stone"),
                    "walled_palisade" => count("palisade"),
                    "walled_ditch" => count("ditch"),
                    "capital" => capital.as_str(),
                    // Nested rather than flattened, so the two models stay
                    // visibly separate: `military`/`overall` above are the
                    // reference's own relative 0-100 heuristic, and this is
                    // an absolute headcount model with no reference at all.
                    // Reading one where the other was meant is the mistake
                    // this nesting exists to make hard.
                    "manpower" => &manpower_dict(
                        manpower.get(f - 1),
                        ag_tech,
                        government,
                    ),
                };
                if claims_known {
                    row.set("overall", a.power.overall);
                } else {
                    row.set("absent", "no_claim_grid");
                }
                // MM-6: this faction's garrisons, summed -- present only when
                // its standing army was split (§5.6's absences).
                let mine: Vec<u64> = view
                    .settlements
                    .iter()
                    .zip(&garrisons)
                    .filter(|(s, _)| s.placement.faction == f as i32)
                    .filter_map(|(_, g)| g.map(|g| g.garrison))
                    .collect();
                if !mine.is_empty() {
                    row.set("garrison_total", mine.iter().sum::<u64>() as i64);
                    row.set("garrisoned_count", mine.len() as i64);
                }
                Some(row)
            })
            .collect();

        let settlements: Array<VarDictionary> = defences
            .iter()
            .zip(&garrisons)
            .map(|(d, g)| {
                let mut row = vdict! {
                    "tid" => d.tid as i64,
                    "name" => d.name.as_str(),
                    "faction" => d.faction as i64,
                    "kind" => d.kind,
                    "pop" => d.pop as i64,
                    "wall_spec" => d.spec,
                    "walled" => d.walled,
                    "defensibility" => d.defensibility,
                };
                if let Some(i) = civ.settlements.iter().position(|s| s.tid == d.tid) {
                    row.set("index", i as i64);
                }
                if let Some(g) = g {
                    garrison_keys(&mut row, g);
                }
                row
            })
            .collect();
        Some((factions, settlements))
    }
}

/// The MM-6 keys a settlement row carries when it has a garrison:
/// `garrison` (headcount), `garrison_share` (0-1 of its faction's),
/// `border_exposure` (0-1) and `garrison_multiplier` (the walls/capital term).
fn garrison_keys(row: &mut VarDictionary, g: &Garrison) {
    row.set("garrison", g.garrison as i64);
    row.set("garrison_share", g.share);
    row.set("border_exposure", g.exposure);
    row.set("garrison_multiplier", g.standing_multiplier);
}

/// One faction's [`cartalith_civ::manpower::Manpower`], plus the two land
/// figures its `ecological_factor` was read from, so the shell can show the
/// working behind the normalisation rather than only its result.
pub(crate) struct ManpowerRow {
    pub(crate) manpower: cartalith_civ::manpower::Manpower,
    /// Σ `dens × cellKm²` over the faction's territory, before normalisation.
    land_capacity: f64,
    /// [`world_land_reference`]; `None` when the world has no land figures or
    /// no population, and then the dictionary omits the key.
    land_reference: Option<f64>,
}

/// One faction's manpower row as the shell reads it, or an empty dictionary
/// when there is no row (a faction index the aggregate never produced).
///
/// Every driver is carried beside every output, deliberately: the model has
/// no reference to check against, so the only defensible presentation is one
/// that shows its working. A reader who disagrees with a number can see
/// which of the five variables produced it.
fn manpower_dict(row: Option<&ManpowerRow>, ag_tech: &str, government: &str) -> VarDictionary {
    let Some(row) = row else {
        return VarDictionary::new();
    };
    let m = &row.manpower;
    let d = &m.drivers;
    let ladder: Array<VarDictionary> = m
        .force_ladder
        .iter()
        .map(|r| {
            vdict! {
                "days" => r.days,
                "force" => r.force,
                "share" => r.share,
                "capped_by_pool" => r.capped_by_pool,
            }
        })
        .collect();
    let mut out = vdict! {
        // -- the four outputs
        "standing_army" => m.standing_army,
        "professional_core" => m.professional_core,
        "field_army" => m.field_army,
        "emergency_mobilization" => m.emergency_mobilization,
        "field_duration_days" => m.field_duration_days,
        "emergency_duration_days" => m.emergency_duration_days,
        "force_ladder" => &ladder,
        // -- the populations behind them
        "total_population" => m.total_population,
        "farming_population" => m.farming_population,
        "mobilization_pool" => m.mobilization_pool,
        "standing_share" => m.standing_share,
        "emergency_share" => m.emergency_share,
        // -- the era band's denominator (owner ruling, 2026-08-25). The
        //    bands are shares of the citizen/free body, not of the total, so
        //    that body is surfaced beside the verdict rather than being an
        //    invisible divisor: a reader must be able to see what the
        //    percentage is a percentage OF.
        "citizen_population" => m.citizen_population,
        "citizen_fraction" => d.citizen_fraction,
        "standing_citizen_share" => m.standing_citizen_share,
        "emergency_citizen_share" => m.emergency_citizen_share,
        "concentration_ratio" => m.concentration_ratio,
        // -- the five variables, plus the two they are built from
        "food_surplus_per_farmer" => d.food_surplus_per_farmer,
        "agricultural_labour_ratio" => d.agricultural_labour_ratio,
        "fiscal_extraction_efficiency" => d.fiscal_extraction_efficiency,
        "professionalization" => d.professionalization,
        "logistics_capacity" => d.logistics_capacity,
        "road_density" => d.road_density,
        "navigable_share" => d.navigable_share,
        "sea_share" => d.sea_share,
        "state_capacity" => d.state_capacity,
        "ecological_factor" => d.ecological_factor,
        "soldier_upkeep" => d.soldier_upkeep,
        // The raw land figure the factor was normalised from (owner ruling
        // AI, option (b)); `land_reference` is added below only when the
        // world has one -- omitted, never a stand-in value.
        "land_capacity" => row.land_capacity,
        // -- the era, derived, with its band reported and never enforced
        "era" => m.era_band.name,
        "era_constraint" => m.era_band.constraint,
        "era_standing_lo" => m.era_band.standing.0,
        "era_standing_hi" => m.era_band.standing.1,
        "era_mobilization_lo" => m.era_band.mobilization.0,
        "era_mobilization_hi" => m.era_band.mobilization.1,
        "era_standing_verdict" => m.era_standing_verdict,
        "era_mobilization_verdict" => m.era_mobilization_verdict,
        // -- the two roster fields this is the first consumer of
        "ag_tech" => ag_tech,
        "government" => government,
    };
    if let Some(r) = row.land_reference {
        out.set("land_reference", r);
    }
    out
}

/// The tier key the shell labels with — the reference's own
/// `CIV_SETTLEMENT_CLASSES` keys, not a second vocabulary.
fn kind_key(k: cartalith_civ::SettlementKind) -> &'static str {
    use cartalith_civ::SettlementKind::*;
    match k {
        Metropolis => "metropolis",
        Capital => "capital",
        City => "city",
        Town => "town",
        Village => "village",
        Hamlet => "hamlet",
    }
}

#[godot_api(secondary)]
impl WorldGen {
    /// CIVIL ▸ Military (`GUI_GAP_REGISTER.md` **CV-25**).
    ///
    /// Two arrays under one call, because both come off the same
    /// fortification pass and the category shows them together:
    ///
    /// - `"factions"` — one row per real faction (index 0, Unclaimed, is
    ///   omitted): `faction`, `name`, `military` and `overall` (0-100,
    ///   `_civFactionAggregates`' own labelled heuristic), `pop`,
    ///   `settlement_count`, `fortified_count`, `fortified_fraction`,
    ///   `walled_stone`/`walled_palisade`/`walled_ditch` counts,
    ///   `capital` (name, or `""` when the faction seats nobody),
    ///   `manpower` — the whole of [`cartalith_civ::manpower`]'s answer for
    ///   this faction, nested (see [`manpower_dict`] for the keys and for
    ///   why it is nested rather than flattened alongside `military`) — and,
    ///   when its standing army was split (MM-6), `garrison_total` (= the
    ///   rounded standing army, exactly) and `garrisoned_count`. With no claim
    ///   grid (a reopened archive that did not carry
    ///   `rasters/territory.i32`), `overall` is omitted, `manpower` is `{}`
    ///   and `absent` = `"no_claim_grid"`: both are built on claimed-cell
    ///   integrals.
    /// - `"settlements"` — one row per settlement: `index` (into the live
    ///   `get_settlements()`), `tid`, `name`, `faction`, `kind`, `pop`,
    ///   `wall_spec` (one of `cartalith_civ::military::WALL_SPECS`),
    ///   `walled`, `defensibility` (0-1), and the MM-6 keys
    ///   ([`garrison_keys`]) when the settlement has a garrison — absent, not
    ///   `0`, when it has none (`MILITARY_MANPOWER_SCOPE.md` §5.6).
    /// - `"reading"` — always `"live"` here; see
    ///   [`Self::civ_military_summary_at`] for the year-cursor reading.
    ///
    /// Empty arrays before the first generate, on a world with no civilisation
    /// layer, or on a world opened without its substrate
    /// (a legacy `.zip`, or a project saved before 2026-09-24 -- `SAVEFILE_COMPAT.md` §8.3) -- never an error: each is a real state,
    /// not a fault. A reopened project that carries its substrate answers
    /// exactly as the world it was saved from.
    ///
    /// **What this deliberately does not report:** campaigns, or anything
    /// that moves. Garrisons are where the standing army is quartered, not a
    /// deployment (§5.6); campaigns are CARTO ▸ Conflict's (§5).
    #[func]
    fn civ_military_summary(&self) -> VarDictionary {
        let mut out = VarDictionary::new();
        // Both `None` arms are real states (no civilisation layer, or no
        // substrate behind it), and neither is an error. No `unwrap`/`expect`
        // anywhere in this file: a panic here unwinds through a GDExtension
        // callback.
        let built = self
            .civ
            .as_ref()
            .and_then(|civ| self.military_summary_of(&CivView::live(civ)));
        let (factions, settlements) = built.unwrap_or_default();
        out.set("factions", &factions);
        out.set("settlements", &settlements);
        Reading::Live.stamp(&mut out);
        out
    }

    /// MM-8 (`MILITARY_MANPOWER_SCOPE.md` §5.7): [`Self::civ_military_summary`]
    /// read at the Timeline cursor's `year`, recomputed from the recorded
    /// snapshot in force (the latest recorded year at or before it, Ruling
    /// AT's model). Same keys, plus:
    ///
    /// - `reading` -- `"live"` (nothing recorded: the world as it stands),
    ///   `"recorded"`, `"none_in_force"` (every record is later than `year`;
    ///   `factions`/`settlements` empty) or `"unreadable"` (the year in force
    ///   has a claim raster that cannot be rebuilt at this grid's size;
    ///   empty);
    /// - `year_in_force` -- present for `recorded`/`unreadable`;
    /// - `earliest_year` -- present for `none_in_force`.
    ///
    /// Settlements, roads and claims are the record's. Ag-tech, government and the place
    /// editor's overrides are the year's own **when the year recorded them**
    /// (`institutions_recorded` / `overrides_recorded`, both bool, always present on a
    /// `recorded` reading, `SAVEFILE_COMPAT.md` §10.1) and today's otherwise -- the shell
    /// says "today's" only for a member whose flag is false.
    #[func]
    fn civ_military_summary_at(&self, year: i64) -> VarDictionary {
        let mut out = VarDictionary::new();
        // (factions, settlements, reading, institutions_recorded, overrides_recorded)
        let (factions, settlements, reading, inst, ovr) = match self.reading_at(year) {
            Some((reading, recorded)) => {
                // One view pass: the summary and the two "is this the year's own" flags
                // must describe the same view, and a recorded year's claim raster is
                // not cheap to rebuild twice.
                let built = self
                    .with_view(reading, &recorded, |v| {
                        (self.military_summary_of(v), v.institutions().is_some(), v.overrides().is_some())
                    })
                    .unwrap_or_default();
                let (summary, inst, ovr) = built;
                let (f, s) = summary.unwrap_or_default();
                (f, s, Some(reading), inst, ovr)
            }
            None => Default::default(),
        };
        out.set("factions", &factions);
        out.set("settlements", &settlements);
        if let Some(r) = reading {
            r.stamp(&mut out);
            out.set("institutions_recorded", inst);
            out.set("overrides_recorded", ovr);
        }
        out
    }

    /// The recorded year a reading at `year` would use, as `{"year": int}`;
    /// `{}` when there is none (nothing recorded, or every record is later).
    /// Cheap: the shell calls it on every cursor step to decide whether
    /// CIVIL ▸ Military needs refilling at all.
    #[func]
    fn civ_year_in_force(&self, year: i64) -> VarDictionary {
        match self.civ.as_ref().and_then(|c| year_in_force(&c.timeline, year)) {
            Some(y) => vdict! { "year" => y },
            None => VarDictionary::new(),
        }
    }

    /// MM-6 for one settlement, by `tid`, read at `year` the way
    /// [`Self::civ_military_summary_at`] reads it -- the right dock's and the
    /// place editor's Garrison row. Always carries `reading` (and
    /// `year_in_force`/`earliest_year` as there); then either
    ///
    /// - `garrison`, `garrison_share`, `border_exposure`,
    ///   `garrison_multiplier`, `faction`, `faction_garrison` (the faction's
    ///   whole split, = its rounded standing army) -- or
    /// - for a loose (unclaimed) settlement that has its own garrison (Ruling
    ///   GI: a world with no faction; Ruling GK: any world, with
    ///   `civ.loose_garrisons` on), the same four garrison keys, `faction` `0`
    ///   and `loose: true` ([`garrisons_for`]), with no `faction_garrison` -- or
    /// - `absent` -- why there is no figure: `"no_reading"` (nothing to read
    ///   at this year), `"not_recorded"` (this settlement is not in the
    ///   recorded year), `"unclaimed"`, `"no_claim_grid"` (a live reading of a
    ///   reopened project whose archive carried no claim grid), or
    ///   `"no_standing"` (its faction's standing army could not be split,
    ///   `MILITARY_MANPOWER_SCOPE.md` §5.6).
    ///
    /// `{}` before any world.
    #[func]
    fn civ_settlement_garrison(&self, tid: i64, year: i64) -> VarDictionary {
        let Some((reading, rows)) = self.garrisons_at(year) else {
            return VarDictionary::new();
        };
        let mut out = VarDictionary::new();
        reading.stamp(&mut out);
        if !matches!(reading, Reading::Live | Reading::Recorded(_)) {
            out.set("absent", "no_reading");
            return out;
        }
        let Some((_, faction, g)) = rows.iter().find(|(t, _, _)| *t as i64 == tid) else {
            out.set("absent", "not_recorded");
            return out;
        };
        // A live reading with no claim grid (a reopened archive that did not
        // carry one) splits no army -- border exposure and the standing army
        // both need the claims -- and that is not `no_standing`.
        let live_unknown = matches!(reading, Reading::Live)
            && self.civ.as_ref().is_some_and(|c| {
                !crate::claim_grid_known(&c.territory, self.gw.max(0) as usize, self.gh.max(0) as usize)
            });
        out.set("faction", *faction as i64);
        match g {
            // Rulings GI and GK: a loose settlement holds its own garrison
            // (`garrisons_for`); there is no faction total.
            Some(g) if *faction <= 0 => {
                garrison_keys(&mut out, g);
                out.set("loose", true);
            }
            _ if *faction <= 0 => out.set("absent", "unclaimed"),
            None if live_unknown => out.set("absent", "no_claim_grid"),
            None => out.set("absent", "no_standing"),
            Some(g) => {
                garrison_keys(&mut out, g);
                let whole: u64 = rows
                    .iter()
                    .filter(|(_, f, _)| f == faction)
                    .filter_map(|(_, _, g)| g.map(|g| g.garrison))
                    .sum();
                out.set("faction_garrison", whole as i64);
            }
        }
        out
    }

    /// CIVIL ▸ Relationships (`GUI_GAP_REGISTER.md` **CV-26**).
    ///
    /// One row per unordered pair of real factions, ascending by
    /// `(a, b)`: `a`, `b`, `a_name`, `b_name`, `value` (-1..1), `stance`
    /// (one of `cartalith_civ::relations::RELATION_STANCES`),
    /// `border_cells`, `border_fraction`, and the four terms
    /// `culture_term`, `religion_term`, `trade_term`, `rivalry_term` so the
    /// shell can show its working rather than assert a number. With no claim
    /// grid (a reopened archive that did not carry one) a pair carries only
    /// `a`, `b`, the names, `culture_term`, `religion_term` and `absent` =
    /// `"no_claim_grid"`: the border, trade and rivalry terms, and the value
    /// and stance built from them, are unknown rather than zero.
    ///
    /// **Derived and recomputed, never stored.** There is no relation on
    /// `CivData`, nothing to save, and no `#[func]` that writes one — the
    /// same shape as `civ_faction_terrain_fits` above and
    /// `wildlife_regions`. Diplomacy actions, treaties and change over time
    /// are out of scope by design, not by omission.
    #[func]
    fn civ_faction_relations(&self) -> Array<VarDictionary> {
        let defences = self.defences();
        let (Some(civ), Some(agg)) = (self.civ.as_ref(), self.aggregates_with_walls(&defences))
        else {
            return Array::new();
        };
        let n = civ.faction_roster.0.len();
        let cultures: Vec<&str> =
            civ.faction_roster.0.iter().map(|e| e.culture.as_str()).collect();
        // R1: the faith term compares engine keys -- a custom religion is its
        // base, so two factions holding variants of one base share a faith.
        let religions: Vec<&str> = civ.faction_roster.engine_religions(&civ.religions);
        let (gw, gh) = (self.gw.max(0) as usize, self.gh.max(0) as usize);
        // No claim grid (a reopened archive that did not carry one): the
        // border, the trade complement (exports/imports are claimed-cell
        // means) and the rivalry (`overall`'s political axis) are unknown, and
        // so is the value built from them. A pair then carries only its names,
        // the culture and religion terms, and `absent`.
        let claims_known = crate::claim_grid_known(&civ.territory, gw, gh);
        let input = FactionRelationsInput {
            faction_count: n,
            gw,
            gh,
            territory: Some(&civ.territory),
            cultures: &cultures,
            religions: &religions,
            wrap_x: self.world,
        };
        civ_faction_relations(&input, &agg)
            .pairs
            .iter()
            .map(|r| {
                if !claims_known {
                    return vdict! {
                        "a" => r.a as i64,
                        "b" => r.b as i64,
                        "a_name" => civ.faction_roster.0[r.a].name.as_str(),
                        "b_name" => civ.faction_roster.0[r.b].name.as_str(),
                        "culture_term" => r.culture_term,
                        "religion_term" => r.religion_term,
                        "absent" => "no_claim_grid",
                    };
                }
                vdict! {
                    "a" => r.a as i64,
                    "b" => r.b as i64,
                    "a_name" => civ.faction_roster.0[r.a].name.as_str(),
                    "b_name" => civ.faction_roster.0[r.b].name.as_str(),
                    "value" => r.value,
                    "stance" => r.stance,
                    "border_cells" => r.border_cells as i64,
                    "border_fraction" => r.border_fraction,
                    "culture_term" => r.culture_term,
                    "religion_term" => r.religion_term,
                    "trade_term" => r.trade_term,
                    "rivalry_term" => r.rivalry_term,
                }
            })
            .collect()
    }

    /// Ruling AZ (2026-09-28, `LARGE_ITEM_RULINGS.md`): the garrison rule's
    /// border-exposure scale (`MILITARY_MANPOWER_SCOPE.md` §5.6), the CIVIL ▸
    /// Military ▸ Garrisons slider drives. Not clamped to a lower bound of
    /// `0` alone: a negative scale would make an exposed place garrison
    /// *less* than an interior one of equal weight, which is a real,
    /// legible (if contrarian) setting, not nonsense to refuse -- so the
    /// clamp only keeps the dial finite and inside the range the slider
    /// itself offers. `NaN`/`inf` from a GDScript `SpinBox` mid-edit are
    /// caught the same way `set_sea_level` catches its own.
    ///
    /// **Lives on `self.params.civ.garrison_exposure_scale`** (a
    /// `cartalith_engine::CivParams` field, folded in from a standalone
    /// `WorldGen` field once the lock on `cartalith-engine/src/lib.rs` that
    /// kept it off `WorldParams` at 382945a lifted) rather than being stored
    /// here directly, so it round-trips through `params::save_state`/
    /// `apply_saved_state` like every other `civ.*` dial -- see
    /// `project_bridge.rs`'s `resolve_garrison_exposure_scale` for how a
    /// project saved in between (382945a's own `factions.json` member) still
    /// opens with its value.
    ///
    /// Takes effect on the *next* read: a garrison is `civ_military_bridge.rs`'s
    /// own derived readout, recomputed from `self.civ`'s live settlements and
    /// the standing army every time one is asked for, never cached -- so
    /// nothing here regenerates the world, and nothing needs invalidating
    /// (`params::invalidates` special-cases this key to `None` for exactly
    /// that reason).
    #[func]
    fn set_garrison_exposure_scale(&mut self, scale: f64) {
        self.params.civ.garrison_exposure_scale = if scale.is_finite() {
            scale.clamp(GARRISON_EXPOSURE_SCALE_MIN, GARRISON_EXPOSURE_SCALE_MAX)
        } else {
            cartalith_civ::garrison::EXPOSURE_SCALE
        };
    }

    /// Reads back the garrison border-exposure scale from `self.params.civ`; always within the range [`set_garrison_exposure_scale`](Self::set_garrison_exposure_scale) enforces unless a loaded project supplied an out-of-range value that its own resolver already clamped.
    #[func]
    fn get_garrison_exposure_scale(&self) -> f64 {
        self.params.civ.garrison_exposure_scale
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
/// as a literal pair in `params.rs`'s `civ.garrison_exposure_scale`
/// `ParamSpec` row rather than imported -- see that row's own comment for why
/// (`params.rs` is deliberately `godot`-free).
pub(crate) const GARRISON_EXPOSURE_SCALE_MIN: f64 = 0.0;
// Upper bound is this port's own judgement, not a reference figure; see the doc above (`MILITARY_MANPOWER_SCOPE.md` §5.6).
pub(crate) const GARRISON_EXPOSURE_SCALE_MAX: f64 = 5.0;

/// Ruling GI's end-to-end tests: a world with every faction deleted.
#[cfg(test)]
#[path = "zero_factions_tests.rs"]
mod zero_factions_tests;

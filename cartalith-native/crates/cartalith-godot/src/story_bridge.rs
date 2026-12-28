//! `STORY_PLANNING_SCOPE.md` SP-2 -- journey progression over the year
//! cursor, and the regenerate re-snap (Ruling AO, `LARGE_ITEM_RULINGS.md`).
//!
//! The maths is `cartalith_civ::journey_progress`'s; this file owns the three
//! things it cannot:
//!
//! - **The cursor's day.** `CivData::year` is a year; Ruling AO made the
//!   grain a real date in `cartalith_vault::chronos`'s calendar, so the
//!   cursor gains a day-of-year ([`WorldGen::civ_day`]) beside the year it
//!   already had. `civ_goto_year` still moves only the year.
//! - **Planning a saved journey with the Journey Planner's own world.** Each
//!   journey is planned through `jp_plan_full` with its party preset applied
//!   and the same Travel Library resolvers and wildlife forage closure
//!   `jp_compute` uses -- built by the one shared [`WorldGen::jp_world_parts`]
//!   so the two cannot drift apart and give the party two speeds.
//! - **Carrying journeys across a generate**, which drops every other piece of
//!   tool state (`release_world`/`absorb`).
//!
//! **A departure is `Journey::start_year` plus, when one was set,
//! `Journey::start_day`** (a day of the 365-day calendar, the cursor's own
//! unit). A journey with **no day set** departs 1 January, as every journey did
//! before the field, and says so: the dictionaries below carry a `start_day` key
//! only when one was chosen.
//!
//! **A saved journey's timeline is cached** ([`JourneyPlanCache`]), because
//! re-planning it through `JourneyWorld::build` + `jp_plan_full` on every
//! `journey_positions()` call was felt on a slider drag. See the cache's own
//! doc for its key.

use crate::{infra_tools_bridge, journey_bridge, sample_bridge, CivData, WorldGen, WorldSource};
use cartalith_civ::journey_progress::{JourneyTimeline, NoTimeline, ResnapOutcome};
use cartalith_civ::tools::{RouteContext, RouteMode, WayRef};
use cartalith_vault::chronos::{self, MonthDay};
use godot::prelude::*;
use std::collections::{BTreeMap, HashMap};
use std::hash::{DefaultHasher, Hasher};

/// A saved journey's planned timeline as [`JourneyPlanCache`] stores it:
/// `None` when the journey has no plannable route at all, otherwise the
/// planner's answer -- a [`JourneyTimeline`] or the [`NoTimeline`] reason it
/// could not be built (kept, so a refusal is cached and shown too).
type Planned = Option<Result<JourneyTimeline, NoTimeline>>;

/// Per saved journey (by id): the key it was planned under and the result.
///
/// ## The key, and why it is content, not an epoch
///
/// The key is a hash of **every input `plan_saved_journeys` hands
/// `jp_plan_full`**, walked from the code (`jp_world_parts`, `jp_world`, the
/// forage closure, the resolvers), not from a list of the edits that might
/// change them -- the reason `sample_bridge::wildlife_inputs_fingerprint`
/// gives for itself applies unchanged: an epoch needs every writer to
/// remember to bump it, and a missed bump shows a plausible stale journey.
///
/// - `field`/`temperature`/`rainfall`/`flow_discharge`/`water_bodies`, and
///   `gw`/`gh`/`world`/`sea_level`/`map_width_km`: the wildlife fingerprint
///   `refresh_wildlife_cache` already computes on this path, reused, so the
///   grids are hashed once per call, as before. It is also the forage
///   closure's whole input.
/// - `territory` (`JpWorld::territory`, read by `jp_claimed_at`): its own
///   hash. **The year cursor can write it** -- `civ_goto_year`'s own doc:
///   "only `territory`" -- so a year move re-plans exactly when the live
///   territory bytes differ afterwards, and not otherwise. The *day* cursor
///   is not an input at all: it only reaches `JourneyTimeline::at` as
///   elapsed days.
/// - `places`: each settlement's `name`, kind, `x`, `y` -- the four fields
///   `JourneyWorld::build` maps.
/// - `road_cells`: `jp_road_cells`' three inputs, field by field as it reads
///   them -- generated ways and hand-drawn ways (`hidden`, `sea`, type,
///   `pts`, `brks`) and `road_edges`' `path`.
/// - `self.params` whole (its `Debug`): `peak_m` and the nine climate/planet
///   scalars `coarse_ocean_wind_fields` reads. Whole rather than those ten,
///   so a new reader cannot be missed; a param only changes with a
///   regenerate, which moves the fingerprint anyway.
/// - The river network (Ruling CD item 1, `JpWorldParts::river_order`/
///   `river_recv`): built from `field`, `flow_discharge`, the world's sea
///   level, `world` and `map_width_km` (all in the fingerprint), the live
///   `river_density` (in `self.params`) and `WorldState::integrated_drainage`
///   (fixed by the generation that made the field, so it moves with the
///   fingerprint). No new key term is needed.
/// - The Travel Library: the animal overrides and vessel overrides exactly
///   as passed to the resolvers (sorted, since they are `HashMap`s), and per
///   journey the resolved `PartyPreset` (`None` for a missing one).
/// - Per journey: `route.points`, and (Ruling BS) its accepted
///   `resupply_stops`, which add calendar days. `start_year` is not an
///   input -- the timeline is in days from departure.
/// - Per journey, **Ruling AR**: the saved plan whole (plan fields, per-stage
///   overrides sorted by index, layovers, animal entries, trim, the two auto
///   flags) and the animal overrides its own `animal_entries` select. With a
///   plan the party preset is not an input; without one it is, as before.
///
/// **Retains only the timelines** (a few legs each), never `JpWorldParts`,
/// so the resident cost is negligible. `hits`/`misses` are instrumentation
/// for `_sp2cache_probe.gd`, via `journey_timeline_cache_stats`.
#[derive(Default)]
pub(crate) struct JourneyPlanCache {
    entries: HashMap<u64, (u64, Planned)>,
    hits: u64,
    misses: u64,
}

/// Feeds `Debug` output straight into a hasher -- a content hash for the
/// small structs in the key without allocating their text.
struct HashWriter<'a>(&'a mut DefaultHasher);
impl std::fmt::Write for HashWriter<'_> {
    /// Feeds `s`'s bytes to the hasher; never fails. This is what lets
    /// [`hash_debug`] hash a `Debug` value's text without building the `String`.
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        self.0.write(s.as_bytes());
        Ok(())
    }
}
/// Mixes `v`'s `Debug` text (plus a `|` separator, so adjacent values cannot
/// run together) into `h`. The key is therefore only as exact as the `Debug`
/// output: any field a `Debug` impl omits is invisible to the cache, and a
/// `HashMap` must be sorted by the caller first (see [`hash_saved_plan`]).
fn hash_debug(h: &mut DefaultHasher, v: &dyn std::fmt::Debug) {
    use std::fmt::Write;
    let _ = write!(HashWriter(h), "{v:?}|");
}
/// Mixes a route's points into `h` by the exact bit patterns of their
/// coordinates (so `-0.0` and `0.0`, or two NaNs, are distinguished rather
/// than compared by value), length first so two routes cannot concatenate alike.
fn hash_pts(h: &mut DefaultHasher, pts: &[(f64, f64)]) {
    h.write_usize(pts.len());
    for &(x, y) in pts {
        h.write_u64(x.to_bits());
        h.write_u64(y.to_bits());
    }
}
/// Mixes a slice of indices into `h`, length first. Same framing rule as
/// [`hash_pts`].
fn hash_usizes(h: &mut DefaultHasher, v: &[usize]) {
    h.write_usize(v.len());
    for &x in v {
        h.write_usize(x);
    }
}

/// The saved plan's contribution to a journey's key (Ruling AR): every field
/// the replay reads. `JpPlan::stage_overrides` is a `HashMap`, whose `Debug`
/// order is per instance, so it is hashed sorted by stage index -- otherwise
/// equal plans would miss the cache on every call. The plan's own
/// `accepted_resupply` is always empty on a saved plan (the journey's
/// `resupply_stops` is the single copy and is hashed separately).
fn hash_saved_plan(h: &mut DefaultHasher, saved: &cartalith_civ::travel_library::JourneyPlan) {
    let mut plan = saved.plan.clone();
    let overrides: BTreeMap<usize, cartalith_civ::JpStageOverride> =
        std::mem::take(&mut plan.stage_overrides).into_iter().collect();
    hash_debug(h, &plan);
    hash_debug(h, &overrides);
    hash_debug(h, &saved.layovers);
    hash_debug(h, &saved.animal_entries);
    hash_debug(h, &(saved.trim.0.to_bits(), saved.trim.1.to_bits()));
    hash_debug(h, &(saved.auto_carriage, saved.auto_stage));
    // Ruling EA item 10: the drop decision reads the saved fingerprints, so a
    // changed set can change the plan and must change the key.
    hash_debug(h, &saved.override_legs);
}

/// The per-journey half of the key, over the world half.
///
/// `saved` is the journey's stored plan (Ruling AR) and `entry_ov` the animal
/// overrides **its own** `animal_entries` select (empty without a plan): both
/// are inputs `plan_saved_journeys` hands `jp_plan_full`, so both are hashed.
/// `preset` is hashed only when there is no saved plan -- with one, the preset
/// is not read at all, and a preset edit must not re-plan the journey.
fn journey_key(
    world_key: u64,
    preset: Option<&cartalith_civ::travel_library::PartyPreset>,
    pts: &[(f64, f64)],
    stops: &[cartalith_civ::JpAcceptedStop],
    saved: Option<&cartalith_civ::travel_library::JourneyPlan>,
    entry_ov: &HashMap<String, cartalith_civ::travel_library::AnimalDef>,
) -> u64 {
    let mut h = DefaultHasher::new();
    h.write_u64(world_key);
    match saved {
        None => hash_debug(&mut h, &preset),
        Some(p) => {
            hash_debug(&mut h, &"saved plan");
            hash_saved_plan(&mut h, p);
            hash_debug(&mut h, &entry_ov.iter().collect::<BTreeMap<_, _>>());
        }
    }
    hash_pts(&mut h, pts);
    hash_debug(&mut h, &stops);
    h.finish()
}

/// See [`WorldGen::journey_carry`].
pub(crate) struct JourneyCarry {
    /// The outgoing world's journeys, as saved.
    pub(crate) journeys: Vec<cartalith_civ::travel_library::Journey>,
    /// The id the next journey gets.
    pub(crate) next_id: u64,
    /// The outgoing world's settlements: which town each end was.
    pub(crate) old_places: Vec<cartalith_civ::NamedSettlement>,
    /// Its grid.
    pub(crate) old_dims: (usize, usize),
}

/// The owned half of a `JpWorld`: what `JourneyWorld::build` derives plus the
/// coarse current/wind fields. `JpWorld` itself borrows these and the
/// `WorldState`, so it is assembled per call by [`WorldGen::jp_world`].
pub(crate) struct JpWorldParts {
    jw: journey_bridge::JourneyWorld,
    ocean: cartalith_civ::JpCoarseField,
    wind: cartalith_civ::JpCoarseField,
    /// Ruling CD item 1: the river network River Transport navigates
    /// (`cartalith_civ::fresh_river_channels`' order and receivers), built
    /// with the arguments `RouteInputs::build` gives `fresh_river_order` so
    /// the planner's navigable cells are the Route tool's.
    river_order: Vec<i16>,
    river_recv: Vec<i32>,
    /// Ruling IM (IM-4): the drawn river (`WorldGen::river_geometry`'s pieces, in
    /// the planner's coordinates) for legs measured along it; `None` when the world
    /// has no drawn network (a loaded save never reaches here).
    drawn: Option<cartalith_civ::river_stretch::JpDrawnRivers>,
    // No slope field: since 2026-10-12 the planner measures each land stage's
    // along-track grade from the height field itself (`JpWorld::measure_slope`,
    // `cartalith_civ::JpSlope`), so the router's gradient field it used to
    // build here per call is gone (DECISIONS.md 7p).
}

/// F6: the planner's river channels, kept between `jp_compute` calls under a hash of
/// every input of `fresh_river_channels_with` (see `jp_world_parts`). Rebuilt on any
/// mismatch; `release_world` need not clear it for correctness.
pub(crate) struct JpRiverCache {
    key: u64,
    order: Vec<i16>,
    recv: Vec<i32>,
}

/// An `f32` slice as its raw bytes, for an in-process cache key only (never persisted).
pub(crate) fn f32_bytes(v: &[f32]) -> &[u8] {
    // SAFETY: `f32` has no padding and no invalid bit patterns.
    unsafe { std::slice::from_raw_parts(v.as_ptr().cast::<u8>(), std::mem::size_of_val(v)) }
}

/// The [`JpRiverCache`] key: a hash of both rasters and the nine scalars `fresh_river_channels_with` reads
/// (grid size, wrap, sea level, river density, map width, the two routing flags, the roughness seed). Any
/// input that moves must move the key; `river_cache_key_moves_with_every_input` pins that.
fn river_cache_key(field: &[f32], flow: &[f32], scalars: [u64; 9]) -> u64 {
    let mut key = crate::sample_bridge::hash_bytes(0x6a70_7276, f32_bytes(field));
    key = crate::sample_bridge::hash_bytes(key, f32_bytes(flow));
    let scalar_bytes: Vec<u8> = scalars.iter().flat_map(|v| v.to_le_bytes()).collect();
    crate::sample_bridge::hash_bytes(key, &scalar_bytes)
}

/// Tests of `river_cache_key`, the planner's river-channel cache key. Test code only.
#[cfg(test)]
mod river_cache_tests {
    use super::river_cache_key;

    /// Protects: F6's cache: the planner reuses the river channels only while EVERY input is unchanged. Each
    /// of the nine scalars and a one-cell change in each raster must give a different key, and the same inputs
    /// the same key. MUTATION: drop any scalar or a raster from `river_cache_key` and its row goes red.
    #[test]
    fn river_cache_key_moves_with_every_input() {
        let (field, flow) = (vec![0.5f32; 64], vec![1.0f32; 64]);
        let base = [64u64, 32, 0, 0.42f64.to_bits(), 1.0f64.to_bits(), 800.0f64.to_bits(), 1, 7, 0];
        let k0 = river_cache_key(&field, &flow, base);
        assert_eq!(k0, river_cache_key(&field.clone(), &flow.clone(), base), "same inputs, same key");
        for i in 0..base.len() {
            let mut s = base;
            s[i] ^= 1;
            assert_ne!(k0, river_cache_key(&field, &flow, s), "scalar {i} is not in the key");
        }
        let mut f2 = field.clone();
        f2[63] = 0.5000001;
        assert_ne!(k0, river_cache_key(&f2, &flow, base), "a field cell is not in the key");
        let mut w2 = flow.clone();
        w2[0] = 2.0;
        assert_ne!(k0, river_cache_key(&field, &w2, base), "a flow cell is not in the key");
    }
}

/// Rust-internal, so outside the `#[godot_api]` block.
impl WorldGen {
    /// Every table `jp_compute`'s `JpWorld` needs that no pipeline stage
    /// keeps. Moved here verbatim from `jp_compute` (SP-2) so the saved
    /// journeys and the Journey Planner plan over the same world.
    pub(crate) fn jp_world_parts(&self, ws: &cartalith_engine::WorldState, civ: &CivData) -> JpWorldParts {
        let (gw, gh) = (self.gw.max(0) as usize, self.gh.max(0) as usize);
        // Every raster below already exists on this `WorldGen`; `JourneyWorld`
        // derives only the three tables no pipeline stage produces, and
        // `journey_bridge`'s module doc lists the whole mapping.
        let mut jw = journey_bridge::JourneyWorld::build(
            &ws.field,
            &civ.water_bodies,
            &ws.temperature,
            &ws.rainfall,
            gw,
            gh,
            self.world,
            self.sea_level,
            &civ.ways,
            &civ.settlements,
        );
        // The planner's second and third road sources -- `CivData::road_edges`
        // (the auto-populate topology) and every hand-drawn way.
        // `JourneyWorld::build` passes `&[]` for both; re-deriving the one
        // table that reads them is the whole of the difference.
        let manual_ways: &[cartalith_civ::tools::ManualWay] = self.infra.as_ref().map_or(&[], |t| &t.ways);
        jw.road_cells = cartalith_civ::jp_road_cells(&civ.ways, manual_ways, &civ.road_edges, gw);
        // The Journey Planner's real current/wind fields, computed fresh
        // exactly as the Wind/Ocean-currents debug views compute theirs.
        let (ocean, wind) = crate::coarse_ocean_wind_fields(&ws.field, gw, gh, self.world, self.sea_level, ws.sea_floor_settled, &self.params);
        // Ruling CD item 1. The same call shape as `RouteInputs::build`'s
        // `fresh_river_order` (world sea level, live `river_density`, the
        // world's own `integrated_drainage`), so a cell the router's mixed
        // domain discounts as navigable is a cell the planner costs as river.
        // Built for every plan, though only River Transport reads it: the
        // world tables are built before the plan's transport is final (auto
        // carriage can still change it). Its cost is not measured.
        // Ruling ER: rebuilt along the tree the world was routed with.
        // F6 (owner finding 2026-11-21): this call is ~220-280 ms of a ~400 ms
        // planner compute at 2048 x 1311 (measured with `_feng1_probe.gd`), and a
        // pure function of the inputs hashed below, so it is cached between calls.
        // The key reads EVERY argument of `fresh_river_channels_with` (the two
        // rasters and each scalar, `routing_roughness`' own seed and the basin
        // flag), so no commit path has to know the cache exists.
        let key = river_cache_key(
            &ws.field,
            &ws.flow_discharge,
            [
                gw as u64,
                gh as u64,
                u64::from(self.world),
                ws.sea_level.to_bits(),
                self.params.river_density.to_bits(),
                self.map_width_km.to_bits(),
                u64::from(ws.integrated_drainage),
                ws.routing_roughness.map_or(u64::MAX, |r| r as u64),
                u64::from(ws.basin_routing),
            ],
        );
        let hit = self
            .jp_river_cache
            .lock()
            .ok()
            .and_then(|c| c.as_ref().filter(|c| c.key == key).map(|c| (c.order.clone(), c.recv.clone())));
        let (river_order, river_recv) = hit.unwrap_or_else(|| {
            let built = cartalith_civ::fresh_river_channels_with(
                &ws.field,
                &ws.flow_discharge,
                gw,
                gh,
                ws.sea_level,
                self.world,
                self.params.river_density,
                self.map_width_km,
                ws.integrated_drainage,
                cartalith_engine::routing_roughness_of(ws.routing_roughness, gw, gh, self.world).as_ref(),
                cartalith_engine::fill_tilt_of(ws.basin_routing),
            );
            if let Ok(mut c) = self.jp_river_cache.lock() {
                *c = Some(JpRiverCache { key, order: built.0.clone(), recv: built.1.clone() });
            }
            built
        });
        // Ruling IM (IM-4): the drawn river, each drawn piece one line, moved from the
        // renderer's cell-corner space (a centre at `x + 0.5`) to the planner's (a
        // centre at the integer). Built per compute from the cached geometry.
        let drawn = self.river_geometry().map(|g| {
            let lines = g
                .runs
                .iter()
                .flat_map(|r| r.pieces.iter().map(move |&(a, b)| r.pts[a..b.min(r.pts.len())].iter().map(|&(x, y)| (x as f64 - 0.5, y as f64 - 0.5)).collect::<Vec<_>>()))
                .filter(|l| l.len() >= 2)
                .collect();
            cartalith_civ::river_stretch::JpDrawnRivers::new(lines, gw, gh)
        });
        JpWorldParts { jw, ocean, wind, river_order, river_recv, drawn }
    }

    /// Assembles the borrowed `JpWorld` the planner reads from the world's own
    /// rasters and the owned [`JpWorldParts`]. Pure assembly: no table is computed
    /// here (that is [`WorldGen::jp_world_parts`]'s job), and nothing is cloned.
    /// `flow_thresh` is the same `river_flow_thresh` the river drawing uses, so a
    /// "river" means one thing to the planner and to the map.
    pub(crate) fn jp_world<'a>(
        &self,
        ws: &'a cartalith_engine::WorldState,
        civ: &'a CivData,
        parts: &'a JpWorldParts,
    ) -> cartalith_civ::JpWorld<'a> {
        let (gw, gh) = (self.gw.max(0) as usize, self.gh.max(0) as usize);
        cartalith_civ::JpWorld {
            gw,
            gh,
            world: self.world,
            map_width_km: self.map_width_km,
            sea_level: self.sea_level,
            peak_m: self.params.peak_m,
            field: &ws.field,
            cart_biome: &parts.jw.cart_biome,
            cart_terrain: &parts.jw.cart_terrain,
            temp: &ws.temperature,
            rain: &ws.rainfall,
            flow_field: Some(&ws.flow_discharge),
            flow_thresh: cartalith_hydrology::river_flow_thresh(gw, gh, gw, self.map_width_km),
            water_bodies: Some(&civ.water_bodies),
            territory: Some(&civ.territory),
            places: &parts.jw.places,
            road_cells: &parts.jw.road_cells,
            ocean_field: Some(&parts.ocean),
            wind_field: Some(&parts.wind),
            river_net: Some(cartalith_civ::JpRiverNet { order: &parts.river_order, recv: &parts.river_recv }),
            // Ruling CD item 2: land stages measure their along-track grade
            // from `field` (`cartalith_civ::JpSlope`).
            measure_slope: true,
            dominant_stage_biome: self.params.civ.planner_dominant_biome,
            // Ruling IM: read only by journeys planned with the switch on.
            drawn_rivers: parts.drawn.as_ref(),
            carve_mask: ws.river_mask.as_deref(),
            // Ruling IO item 4: read only by journeys planned with Ruling IM's switch.
            drawn_net: crate::map_river_net(ws),
        }
    }

    /// The world half of [`JourneyPlanCache`]'s key -- see its doc for the
    /// derivation. `fp` is `refresh_wildlife_cache`'s fingerprint.
    fn journey_world_key(
        &self,
        fp: u64,
        civ: &CivData,
        animal_ov: &HashMap<String, cartalith_civ::travel_library::AnimalDef>,
        vessel_ov: &HashMap<String, cartalith_civ::travel_library::VesselDef>,
    ) -> u64 {
        // SAFETY: `i32` has no padding and no invalid bit patterns -- the
        // same reinterpret `wildlife_inputs_fingerprint` makes for `f32`.
        let terr = unsafe {
            std::slice::from_raw_parts(civ.territory.as_ptr().cast::<u8>(), std::mem::size_of_val(civ.territory.as_slice()))
        };
        let mut h = DefaultHasher::new();
        h.write_u64(fp);
        h.write_u64(sample_bridge::hash_bytes(0, terr));
        h.write_usize(civ.settlements.len());
        for s in &civ.settlements {
            hash_debug(&mut h, &(&s.name, s.placement.kind, s.placement.x, s.placement.y));
        }
        h.write_usize(civ.ways.len());
        for w in &civ.ways {
            hash_debug(&mut h, &(w.hidden, &w.way_type));
            hash_pts(&mut h, &w.pts);
            hash_usizes(&mut h, &w.brks);
        }
        let manual: &[cartalith_civ::tools::ManualWay] = self.infra.as_ref().map_or(&[], |t| &t.ways);
        h.write_usize(manual.len());
        for w in manual {
            hash_debug(&mut h, &(w.hidden, w.sea, &w.way_type));
            hash_pts(&mut h, &w.pts);
            hash_usizes(&mut h, &w.brks);
        }
        h.write_usize(civ.road_edges.len());
        for e in &civ.road_edges {
            hash_usizes(&mut h, &e.path);
        }
        hash_debug(&mut h, &self.params);
        hash_debug(&mut h, &animal_ov.iter().collect::<BTreeMap<_, _>>());
        hash_debug(&mut h, &vessel_ov.iter().collect::<BTreeMap<_, _>>());
        h.finish()
    }

    /// Plans every saved journey whose index `want` accepts, through
    /// `jp_plan_full` with its party preset and the planner's own world and
    /// resolvers -- the one planning path `journey_positions` and
    /// `civ_settlement_journey_passes` share, so the two cannot date the same
    /// journey differently. `(journey index, preset_missing, timeline)`;
    /// `None` for the timeline when the route yields no derivable stages.
    /// Empty without a generated world or journeys.
    ///
    /// A journey whose [`JourneyPlanCache`] key is unchanged is served from
    /// the cache; the rest are planned, and the world tables are built only
    /// when at least one is.
    pub(crate) fn plan_saved_journeys(&mut self, want: &dyn Fn(usize) -> bool) -> Vec<(usize, bool, Planned)> {
        if self.infra.as_ref().is_none_or(|i| !(0..i.journeys.len()).any(want)) {
            return Vec::new();
        }
        let Some(fp) = self.refresh_wildlife_cache() else { return Vec::new() };
        let (Some(WorldSource::Generated(ws)), Some(civ), Some(infra)) =
            (self.source.as_ref(), self.civ.as_ref(), self.infra.as_ref())
        else {
            return Vec::new();
        };
        // `jp_compute`'s resolvers with no `animal_entries` request key --
        // `animal_overrides()`'s own implicit pick, the planner's default,
        // which is what a journey saved before Ruling AR (no plan) plans
        // with. A journey with a saved plan selects its own, below.
        let (overrides, _) = self.travel_library.animal_overrides_selected(&HashMap::new());
        let vessel_overrides = self.travel_library.vessel_overrides();
        let world_key = self.journey_world_key(fp, civ, &overrides, &vessel_overrides);

        // The animal overrides a journey's own saved `animal_entries` select
        // (Ruling AR); empty without a plan, where `overrides` above governs.
        let entry_overrides = |j: &cartalith_civ::travel_library::Journey| {
            j.plan.as_ref().map_or_else(HashMap::new, |p| {
                let entries: HashMap<String, String> = p.animal_entries.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
                self.travel_library.animal_overrides_selected(&entries).0
            })
        };

        // (journey index, id, preset, key, cached result)
        let mut jobs: Vec<(usize, u64, Option<&cartalith_civ::travel_library::PartyPreset>, u64, Option<Planned>)> = infra
            .journeys
            .iter()
            .enumerate()
            .filter(|&(ji, _)| want(ji))
            .map(|(ji, j)| {
                let preset = self.travel_library.presets.get(&j.party_preset);
                let key = journey_key(world_key, preset, &j.route.points, &j.resupply_stops, j.plan.as_ref(), &entry_overrides(j));
                let hit = self.journey_plans.entries.get(&j.id).filter(|(k, _)| *k == key).map(|(_, t)| t.clone());
                (ji, j.id, preset, key, hit)
            })
            .collect();

        if jobs.iter().any(|j| j.4.is_none()) {
            let parts = self.jp_world_parts(ws, civ);
            let world = self.jp_world(ws, civ, &parts);
            let forage = |mx: f64, my: f64| self.wildlife.as_ref().map_or(1.0, |w| w.forage_mod(mx, my));
            let (stats_fn, terrain_fn) = cartalith_civ::travel_library::animal_resolver_fns(&overrides);
            let resolver = cartalith_civ::JpAnimalResolver { stats: &*stats_fn, terrain_mod: &*terrain_fn };
            let vessel_fn = cartalith_civ::travel_library::vessel_resolver_fn(&vessel_overrides);
            let vessel_resolver = cartalith_civ::JpVesselResolver { stats: &*vessel_fn };
            for (ji, _, preset, _, slot) in jobs.iter_mut().filter(|j| j.4.is_none()) {
                let journey = &infra.journeys[*ji];
                let planned = if let Some(saved) = &journey.plan {
                    // Ruling AR: the journey's whole saved plan, replayed
                    // through the same `jp_plan_with_autos` the planner's
                    // `jp_compute` runs -- so the dates here are the dates
                    // the planner showed when it was saved. The preset is not
                    // read: the plan already carries every field the preset
                    // would have written. Ruling EA item 10: an override whose
                    // leg has changed is dropped inside
                    // [`plan_saved_journey_checked`], so nothing here is
                    // applied to a leg it was not set on.
                    let own_overrides = entry_overrides(journey);
                    let (stats_fn, terrain_fn) = cartalith_civ::travel_library::animal_resolver_fns(&own_overrides);
                    let own = cartalith_civ::JpAnimalResolver { stats: &*stats_fn, terrain_mod: &*terrain_fn };
                    plan_saved_journey_checked(&world, &forage, &own, &vessel_resolver, journey, saved).0
                } else {
                    let base = cartalith_civ::JpPlan::default();
                    let mut plan = preset.map_or_else(|| base.clone(), |p| p.apply_to(&base));
                    // Ruling BS: the stops accepted when the journey was saved,
                    // so its party pauses and arrives exactly as planned (they
                    // are in `journey_key`, so a changed set re-plans).
                    plan.accepted_resupply = journey.resupply_stops.clone();
                    cartalith_civ::jp_plan_full(
                        &world,
                        &journey.route.points,
                        &plan,
                        &cartalith_civ::JpLayovers::new(),
                        &forage,
                        Some(&resolver),
                        Some(&vessel_resolver),
                    )
                };
                *slot = Some(planned.as_ref().map(JourneyTimeline::from_plan));
            }
        }
        // `jobs` borrows `self.travel_library`; finish with it before the
        // cache (a disjoint field) is written.
        let live: std::collections::HashSet<u64> = infra.journeys.iter().map(|j| j.id).collect();
        let mut out = Vec::with_capacity(jobs.len());
        let cache = &mut self.journey_plans;
        for (ji, id, preset, key, result) in jobs {
            let t = result.expect("every miss planned above");
            match cache.entries.get(&id) {
                Some((k, _)) if *k == key => cache.hits += 1,
                _ => {
                    cache.misses += 1;
                    cache.entries.insert(id, (key, t.clone()));
                }
            }
            // With a saved plan the preset is irrelevant, so a preset that
            // resolves to nothing is not a reason to flag the journey.
            out.push((ji, preset.is_none() && infra.journeys[ji].plan.is_none(), t));
        }
        cache.entries.retain(|id, _| live.contains(id));
        out
    }

    /// Takes the outgoing world's journeys (and what re-snapping them needs)
    /// before a generate drops them. Idempotent: `release_world` and `absorb`
    /// both call it, and the second call finds nothing left to take.
    pub(crate) fn stash_journeys_for_resnap(&mut self) {
        if self.journey_carry.is_some() {
            return;
        }
        let Some(infra) = self.infra.as_mut() else { return };
        if infra.journeys.is_empty() {
            return;
        }
        self.journey_carry = Some(JourneyCarry {
            journeys: std::mem::take(&mut infra.journeys),
            next_id: infra.next_journey_id(),
            old_places: self.civ.as_ref().map(|c| c.settlements.clone()).unwrap_or_default(),
            old_dims: (self.gw.max(0) as usize, self.gh.max(0) as usize),
        });
    }

    /// Re-snaps the stashed journeys onto the world `absorb` just built
    /// (Ruling AO). A journey whose stop is gone is dropped and reported; one
    /// whose new route has an unreachable leg is kept and flagged -- see
    /// `ResnapOutcome` for why each. Without a generated world (an import
    /// with no civ layer) nothing can be routed, so the journeys are dropped
    /// with a log line rather than kept pointing at nothing.
    pub(crate) fn resnap_carried_journeys(&mut self) {
        let Some(carry) = self.journey_carry.take() else { return };
        let (Some(WorldSource::Generated(ws)), Some(civ)) = (self.source.as_ref(), self.civ.as_ref()) else {
            godot_print!("cartalith-godot: {} saved journey(s) dropped -- no generated world to re-snap them onto", carry.journeys.len());
            return;
        };
        let (gw, gh) = (self.gw.max(0) as usize, self.gh.max(0) as usize);
        let (world, map_width_km, sea, river_density) = (self.world, self.map_width_km, self.sea_level, self.params.river_density);
        // The same network `route_commit`/`jp_reroute` route over (Ruling CD
        // item 4): generated ways, the hand-drawn ones (none on a fresh
        // generate; a same-seed regenerate has put them back by now) and the
        // credited raw edges.
        let manual_ways = self.infra.as_ref().map(|i| i.ways.clone()).unwrap_or_default();
        let credited = cartalith_civ::tools::civ_credited_road_edges(&civ.ways, &civ.road_edges);
        let edge_polys = cartalith_civ::tools::civ_road_edge_polylines(&credited, gw);
        let way_refs: Vec<WayRef> = cartalith_civ::tools::civ_network_way_refs(&civ.ways, &manual_ways, &edge_polys);
        let flow_thresh = cartalith_hydrology::river_flow_thresh(gw, gh, gw, map_width_km);
        // The same context `route_commit`/`jp_reroute` build, over the new world.
        let ctx_for = |mode: RouteMode, f: &mut dyn FnMut(&RouteContext)| {
            let inputs =
                infra_tools_bridge::RouteInputs::build(ws, gw, gh, world, map_width_km, river_density, mode, self.forced_lakes.as_deref(), self.params.lake_balance, self.params.lake_inflow_fill, self.params.civ.jp_river_current_im);
            f(&RouteContext {
                field: &ws.field,
                water_bodies: &inputs.water_bodies,
                biome: inputs.biome.as_deref(),
                river_order: inputs.river_order.as_deref(),
                places: &civ.settlements,
                ways: &way_refs,
                gw,
                gh,
                sea,
                world, wrap_slope: world,
                map_width_km,
                corridors: inputs.corridors.as_deref(),
                flow: Some(&ws.flow_discharge),
                flow_thresh,
            });
        };
        let mut fresh = infra_tools_bridge::InfraTools::new();
        // Ruling EU item 2: a re-snap joins ways like a fresh commit (owner
        // question Q5's default), riding the generated and then the hand-drawn ways.
        let join = self.route_join_ways.then(|| cartalith_civ::way_join::WayJoin::new(civ.ways.len() + manual_ways.len()));
        fresh.adopt_resnapped(&carry.journeys, carry.next_id, &carry.old_places, carry.old_dims, &ctx_for, join.as_ref());
        for (_, name, outcome) in &fresh.resnap_report {
            match outcome {
                ResnapOutcome::MissingStop { name: stop } => {
                    godot_print!("cartalith-godot: journey \"{name}\" could not follow the regenerate -- its stop \"{stop}\" no longer exists")
                }
                ResnapOutcome::Resnapped { unreachable_legs } if *unreachable_legs > 0 => godot_print!(
                    "cartalith-godot: journey \"{name}\" re-snapped with {unreachable_legs} unreachable leg(s) -- straight-line fallback kept"
                ),
                ResnapOutcome::Resnapped { .. } => {}
            }
        }
        if let Some(infra) = self.infra.as_mut() {
            infra.set_next_journey_id(fresh.next_journey_id());
            infra.journeys = fresh.journeys;
            infra.resnap_report = fresh.resnap_report;
        }
    }
}

/// The wire form of a re-snap outcome: `{outcome}` is `resnapped`,
/// `unroutable` (with `unreachable_legs`) or `missing_stop` (with `stop`, the
/// name that no longer exists). Any reachable leg count of zero is the clean
/// `resnapped`; an outcome is never reported as a bare empty value.
fn outcome_dict(o: &ResnapOutcome) -> VarDictionary {
    match o {
        ResnapOutcome::Resnapped { unreachable_legs: 0 } => vdict! { "outcome" => "resnapped" },
        ResnapOutcome::Resnapped { unreachable_legs } => {
            vdict! { "outcome" => "unroutable", "unreachable_legs" => *unreachable_legs as i64 }
        }
        ResnapOutcome::MissingStop { name } => vdict! { "outcome" => "missing_stop", "stop" => name.as_str() },
    }
}
/// A chronos day number as display text (`chronos::format_date` of the
/// calendar date it names), for the `departure`/`arrival` readouts.

fn date_text(day_number: i64) -> String {
    let (y, md) = chronos::date_of_day_number(day_number);
    chronos::format_date(y, Some(md))
}

/// The chronos day number a journey sets out on: its `start_year` and, when one
/// was set, its `start_day` (`Journey::start_day`); **1 January when no day was
/// set**, which is how every journey was planned before the field existed. The
/// fallback is for arithmetic only -- whether a day was chosen is
/// `start_day.is_some()`, which the dictionaries report as the presence of a
/// `start_day` key.
pub(crate) fn departure_day_number(j: &cartalith_civ::travel_library::Journey) -> i64 {
    chronos::day_number(j.start_year, j.start_day.and_then(|d| MonthDay::from_day_of_year(i64::from(d))))
}

/// The departure as `YYYY-MM-DD` text (see [`departure_day_number`]).
pub(crate) fn departure_text(start_year: i64, start_day: Option<u16>) -> String {
    date_text(chronos::day_number(start_year, start_day.and_then(|d| MonthDay::from_day_of_year(i64::from(d)))))
}

/// Plans one saved journey from its stored plan exactly as `jp_compute` would
/// (Ruling AR), **dropping every manual override whose leg has changed**
/// (Ruling EA item 10) before the result is used.
///
/// Returns the planned journey (`None` is "no derivable stages", or a trim that
/// leaves no route -- the same answer `jp_compute` gives) and the
/// [`cartalith_civ::travel_library::OverrideLegCheck`] of the saved overrides
/// against the stages the plan was cut into. The trim cuts the route first (as
/// `jp_compute` does), so every stage index belongs to the trimmed route.
///
/// **Two passes only when something is dropped.** The stages do not depend on
/// the overrides (`jp_derive_stages` never reads them), so the first run, with
/// every override, already shows which legs the indices now name; if any
/// override fails its check it is removed and the plan run again. The check
/// looks only at the user's saved overrides, before `auto_stage` merges its own
/// picks in `jp_plan_with_autos`: those are chosen against the current stages
/// and cannot be stale. Never writes the journey: the store keeps what the
/// author saved, so a world edited back to match re-applies the override and a
/// re-save is what makes a drop permanent.
fn plan_saved_journey_checked(
    world: &cartalith_civ::JpWorld<'_>,
    forage: &dyn Fn(f64, f64) -> f64,
    own: &cartalith_civ::JpAnimalResolver<'_>,
    vessels: &cartalith_civ::JpVesselResolver<'_>,
    journey: &cartalith_civ::travel_library::Journey,
    saved: &cartalith_civ::travel_library::JourneyPlan,
) -> (Option<cartalith_civ::JpJourneyPlan>, cartalith_civ::travel_library::OverrideLegCheck) {
    let mut plan = saved.plan.clone();
    // Ruling BS: the journey's own accepted stops are the single copy (the
    // saved plan's is empty by construction).
    plan.accepted_resupply = journey.resupply_stops.clone();
    let Some(pts) = cartalith_civ::jp_trim_points(&journey.route.points, saved.trim.0, saved.trim.1).filter(|p| p.len() >= 2)
    else {
        return (None, cartalith_civ::travel_library::OverrideLegCheck::default());
    };
    let layovers: cartalith_civ::JpLayovers = saved.layovers.iter().map(|(k, v)| (k.clone(), *v)).collect();
    let run = |p: cartalith_civ::JpPlan| {
        crate::jp_plan_with_autos(world, &pts, p, &layovers, forage, Some(own), Some(vessels), saved.auto_carriage, saved.auto_stage)
            .journey
    };
    let mut planned = run(plan.clone());
    let mut check = cartalith_civ::travel_library::OverrideLegCheck::default();
    if let Some(jp) = &planned {
        check = cartalith_civ::travel_library::check_override_legs(&plan.stage_overrides, &saved.override_legs, jp.override_stages());
        if !check.dropped.is_empty() {
            for d in &check.dropped {
                plan.stage_overrides.remove(&d.stage);
            }
            planned = run(plan);
        }
    }
    (planned, check)
}

#[godot_api(secondary)]
impl WorldGen {
    /// The year cursor's day, 0-based (`0` = 1 January) in
    /// `cartalith_vault::chronos::MONTH_DAYS`' 365-day calendar. `0` before
    /// any `generate()`, where there is no cursor.
    #[func]
    fn get_civ_day_of_year(&self) -> i64 {
        if self.civ.is_some() { self.civ_day } else { 0 }
    }

    /// Moves the cursor's day, clamped to `0..=364`. A no-op before any
    /// `generate()` -- the same rule `civ_goto_year` follows. Returns the day
    /// actually set.
    #[func]
    fn civ_set_day_of_year(&mut self, day_of_year: i64) -> i64 {
        if self.civ.is_none() {
            return 0;
        }
        self.civ_day = day_of_year.clamp(0, chronos::DAYS_PER_YEAR - 1);
        self.civ_day
    }

    /// The cursor as a date: `{year, month, day, day_of_year, text}`, `text`
    /// in Chronos form (`YYYY-MM-DD`).
    #[func]
    fn get_civ_date(&self) -> VarDictionary {
        let year = self.civ.as_ref().map_or(0, |c| c.year);
        let doy = self.get_civ_day_of_year();
        // FX-06, cannot fire: `civ_day` is written only as 0 and by `civ_set_day_of_year`, which clamps to `0..DAYS_PER_YEAR`,
        // the whole range `from_day_of_year` accepts.
        let md = MonthDay::from_day_of_year(doy).expect("clamped on write");
        vdict! {
            "year" => year,
            "month" => md.month as i64,
            "day" => md.day.unwrap_or(1) as i64,
            "day_of_year" => doy,
            "text" => chronos::format_date(year, Some(md)).as_str(),
        }
    }

    /// Ruling EA item 10: does journey `id`'s saved manual overrides still sit
    /// on the legs they were set on? Plans the journey from its stored plan
    /// (the same replay `journey_positions` runs, uncached -- it is called when
    /// a person opens one journey, not per frame) and returns:
    ///
    /// - `ok`, `error` (`ok: false` for an unknown id, no stored plan, no
    ///   world, or a journey that plans to nothing -- the check cannot run);
    /// - `verified`, `unverified`: stage numbers (`Array<int>`). *Unverified*
    ///   overrides have no saved fingerprint (the journey predates the field):
    ///   they apply as before and are **not** counted as checked;
    /// - `dropped`: one `{stage, was, now}` per override that no longer sits
    ///   on its leg -- `was` and `now` the leg's category (`land`/`river`/
    ///   `sea`); `now` is **absent** when the route now has no such stage.
    ///   These are not applied by the engine's own replans either.
    ///
    /// Reads only; the stored plan keeps the dropped overrides (a world edited
    /// back re-matches them, and a re-save is what drops them for good).
    #[func]
    fn journey_override_report(&mut self, id: i64) -> VarDictionary {
        let fail = |msg: &str| vdict! { "ok" => false, "error" => msg };
        let Ok(id) = u64::try_from(id) else { return fail("no such journey") };
        // Builds the wildlife cache `forage` reads (its fingerprint is not needed here).
        if self.refresh_wildlife_cache().is_none() {
            return fail("no world to plan against");
        }
        let (Some(WorldSource::Generated(ws)), Some(civ), Some(infra)) =
            (self.source.as_ref(), self.civ.as_ref(), self.infra.as_ref())
        else {
            return fail("no world to plan against");
        };
        let Some(journey) = infra.journeys.iter().find(|j| j.id == id) else { return fail("no such journey") };
        let Some(saved) = &journey.plan else { return fail("this journey has no stored plan") };
        let vessel_overrides = self.travel_library.vessel_overrides();
        let entries: HashMap<String, String> = saved.animal_entries.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
        let own_overrides = self.travel_library.animal_overrides_selected(&entries).0;
        let parts = self.jp_world_parts(ws, civ);
        let world = self.jp_world(ws, civ, &parts);
        let forage = |mx: f64, my: f64| self.wildlife.as_ref().map_or(1.0, |w| w.forage_mod(mx, my));
        let (stats_fn, terrain_fn) = cartalith_civ::travel_library::animal_resolver_fns(&own_overrides);
        let own = cartalith_civ::JpAnimalResolver { stats: &*stats_fn, terrain_mod: &*terrain_fn };
        let vessel_fn = cartalith_civ::travel_library::vessel_resolver_fn(&vessel_overrides);
        let vessel_resolver = cartalith_civ::JpVesselResolver { stats: &*vessel_fn };
        let (planned, check) = plan_saved_journey_checked(&world, &forage, &own, &vessel_resolver, journey, saved);
        if planned.is_none() {
            return fail("this journey's route plans to nothing, so its overrides cannot be checked");
        }
        let ints = |v: &[usize]| -> Array<i64> { v.iter().map(|&i| i as i64).collect() };
        let mut dropped: Array<VarDictionary> = Array::new();
        for d in &check.dropped {
            let mut row = vdict! {
                "stage" => d.stage as i64,
                "was" => cartalith_civ::travel_library::leg_key_category(&d.was),
            };
            if let Some(now) = &d.now {
                row.set("now", cartalith_civ::travel_library::leg_key_category(now));
            }
            dropped.push(&row);
        }
        vdict! {
            "ok" => true,
            "error" => "",
            "verified" => &ints(&check.verified),
            "unverified" => &ints(&check.unverified),
            "dropped" => &dropped,
        }
    }

    /// SP-2: every saved journey at the cursor date. One Dictionary per
    /// journey, `journey_list()`'s `id`/`name`/`party_preset`/`start_year`
    /// plus:
    ///
    /// - `departure` (`YYYY-MM-DD`: `start_year` and `start_day`, 1 January
    ///   when no day was set -- `start_day` is present only when one was),
    ///   `elapsed_days` (cursor minus departure; negative before it).
    /// - When the plan has a timeline: `phase` (`not_departed`/`en_route`/
    ///   `arrived`), `x`/`y` (grid coordinates on the route), `km_done`,
    ///   `km`, `travel_days`, `total_days`, `arrival` (`YYYY-MM-DD`, derived:
    ///   departure + `ceil(total_days)`), and each supply's `*_used` and total
    ///   (`food_kg`, `water_l`, `fodder_kg`) -- the plan's own forecast, spread
    ///   over each leg's days.
    /// - When it has none: `error`, plus `blocked_stage` for a blocked plan.
    ///   **No position keys at all** -- a blocked journey has no honest place
    ///   to draw a party.
    /// - `preset_missing: true` when the journey's preset id resolves to
    ///   nothing (`SAVEFILE_COMPAT.md` §9.6: show it, don't drop it); it is
    ///   then planned with the planner's default party.
    /// - `resnap`: the last regenerate's outcome for it (`resnapped` /
    ///   `unroutable` + `unreachable_legs`), absent if it was not carried.
    ///
    /// Empty before any `generate()`, and on a world opened without its substrate
    /// (a legacy `.zip`, or a project saved before 2026-09-24 -- `SAVEFILE_COMPAT.md` §8.3).
    #[func]
    fn journey_positions(&mut self) -> Array<VarDictionary> {
        let planned = self.plan_saved_journeys(&|_| true);
        let (Some(civ), Some(infra)) = (self.civ.as_ref(), self.infra.as_ref()) else {
            return Array::new();
        };
        let cursor = chronos::day_number(civ.year, MonthDay::from_day_of_year(self.civ_day));
        let mut out = Array::new();
        for (ji, preset_missing, timeline) in planned {
            let j = &infra.journeys[ji];
            let departure = departure_day_number(j);
            let elapsed = cursor - departure;
            let mut d = vdict! {
                "id" => j.id as i64,
                "name" => j.name.as_str(),
                "party_preset" => j.party_preset.as_str(),
                "start_year" => j.start_year,
                "departure" => date_text(departure).as_str(),
                "elapsed_days" => elapsed,
            };
            if let Some(day) = j.start_day {
                d.set("start_day", day as i64);
            }
            if let Some((_, _, o)) = infra.resnap_report.iter().find(|(id, _, _)| *id == j.id) {
                d.set("resnap", &outcome_dict(o));
            }
            if preset_missing {
                d.set("preset_missing", true);
            }
            // Ruling EU item 3: a plan with accepted river legs indexes the
            // route with those legs spliced in, so the party is moved along
            // that route, never along the committed one (`JourneyTimeline::points`).
            let committed = &j.route.points;
            match timeline {
                None => d.set("error", "no derivable stages for this journey's route"),
                Some(Err(NoTimeline::Blocked { stage })) => {
                    d.set("blocked_stage", stage as i64);
                    d.set("error", format!("blocked at stage {} -- the Journey Planner has no honest arrival", stage + 1).as_str());
                }
                Some(Err(NoTimeline::NoTravel)) => d.set("error", "the plan has no travel time"),
                Some(Ok(t)) => {
                    let p = t.at(t.points(committed), elapsed as f64);
                    d.set("phase", p.phase.as_str());
                    d.set("x", p.point.0);
                    d.set("y", p.point.1);
                    d.set("km_done", p.km_done);
                    d.set("km", t.legs.iter().map(|l| l.km).sum::<f64>());
                    d.set("travel_days", t.travel_days);
                    d.set("total_days", t.calendar_days);
                    d.set("arrival", date_text(departure + t.arrival_offset_days()).as_str());
                    d.set("food_kg_used", p.food_kg_used);
                    d.set("food_kg", t.food_kg());
                    d.set("water_l_used", p.water_l_used);
                    d.set("water_l", t.water_l());
                    d.set("fodder_kg_used", p.fodder_kg_used);
                    d.set("fodder_kg", t.fodder_kg());
                }
            }
            out.push(&d);
        }
        out
    }

    /// SP-3's third mark: every saved journey whose route passes the
    /// settlement `tid`, and when. "Passes" is the Journey Planner's own stop
    /// test -- `civ_passed_settlements` (a route point within
    /// `jp_stop_radius_cells` of the settlement, nearest wins), so a journey
    /// passes exactly the settlements its plan lists as stops, origin and
    /// destination included. One row per journey (the first pass, the
    /// planner's own dedup), in route-date order where dated:
    ///
    /// - `id`, `name`, `party_preset`, `start_year`, `departure`
    ///   (`YYYY-MM-DD`, as `journey_positions` reads it).
    /// - When the plan has a timeline: `day_offset` (whole calendar days from
    ///   departure, floored), `date` (`YYYY-MM-DD`) and `year` of the pass.
    ///   Read off the same `jp_plan_full` plan `journey_positions` moves the
    ///   marker along, so the party's marker is at this settlement on this
    ///   date.
    /// - When it has none: `error` (and `blocked_stage` for a blocked plan),
    ///   and **no date keys** -- the journey still passes, it just has no
    ///   honest date.
    ///
    /// The pass test runs fresh on every call; the timelines come through
    /// `plan_saved_journeys`, so from [`JourneyPlanCache`] when their inputs
    /// are unchanged. Only journeys that pass are planned.
    /// Empty before any `generate()`, for `tid <= 0`, and for a `tid` no
    /// live settlement carries.
    #[func]
    fn civ_settlement_journey_passes(&mut self, tid: i64) -> Array<VarDictionary> {
        let (Some(civ), Some(infra)) = (self.civ.as_ref(), self.infra.as_ref()) else {
            return Array::new();
        };
        if tid <= 0 {
            return Array::new();
        }
        let Some(target) = civ.settlements.iter().position(|s| s.tid == tid as u64) else {
            return Array::new();
        };
        // Only x/y reach the stop test; `JourneyWorld::build`'s own mapping.
        let places: Vec<cartalith_civ::JpPlace> = civ
            .settlements
            .iter()
            .map(|s| cartalith_civ::JpPlace {
                name: s.name.clone(),
                kind: crate::journey_bridge::settlement_kind_key(s.placement.kind).to_string(),
                x: s.placement.x as f64,
                y: s.placement.y as f64,
            })
            .collect();
        let gw = self.gw.max(0) as usize;
        // journey index -> the route point index of the pass
        let passes: std::collections::HashMap<usize, usize> = infra
            .journeys
            .iter()
            .enumerate()
            .filter_map(|(ji, j)| {
                let at = cartalith_civ::civ_passed_settlements_at(&j.route.points, &places, gw, self.world);
                at.iter().find(|&&(s, _)| s == target).map(|&(_, pi)| (ji, pi))
            })
            .collect();
        let planned = self.plan_saved_journeys(&|ji| passes.contains_key(&ji));
        let Some(infra) = self.infra.as_ref() else { return Array::new() };
        let mut rows: Vec<(i64, VarDictionary)> = planned
            .into_iter()
            .filter_map(|(ji, _, timeline)| {
                let j = &infra.journeys[ji];
                // Ruling EU item 3: a plan with accepted river legs is dated on
                // the route it indexes (`JourneyTimeline::points`), so the pass
                // is found again on that route; a journey whose spliced route
                // no longer passes the settlement (it sails past out of reach)
                // has no pass to list.
                let pi = match &timeline {
                    Some(Ok(t)) if t.route.is_some() => {
                        let at = cartalith_civ::civ_passed_settlements_at(t.points(&j.route.points), &places, gw, self.world);
                        at.iter().find(|&&(s, _)| s == target).map(|&(_, pi)| pi)?
                    }
                    _ => passes[&ji],
                };
                let departure = departure_day_number(j);
                let mut d = vdict! {
                    "id" => j.id as i64,
                    "name" => j.name.as_str(),
                    "party_preset" => j.party_preset.as_str(),
                    "start_year" => j.start_year,
                    "departure" => date_text(departure).as_str(),
                };
                if let Some(day) = j.start_day {
                    d.set("start_day", day as i64);
                }
                // Undated rows sort after every dated one.
                let mut key = i64::MAX;
                match timeline {
                    Some(Ok(t)) => {
                        let off = t.elapsed_at_point(pi).floor() as i64;
                        let (year, md) = chronos::date_of_day_number(departure + off);
                        d.set("day_offset", off);
                        d.set("date", chronos::format_date(year, Some(md)).as_str());
                        d.set("year", year);
                        key = departure + off;
                    }
                    Some(Err(NoTimeline::Blocked { stage })) => {
                        d.set("blocked_stage", stage as i64);
                        d.set("error", format!("blocked at stage {} -- no honest date", stage + 1).as_str());
                    }
                    Some(Err(NoTimeline::NoTravel)) => d.set("error", "the plan has no travel time"),
                    None => d.set("error", "no derivable stages for this journey's route"),
                }
                Some((key, d))
            })
            .collect();
        rows.sort_by_key(|(k, _)| *k);
        rows.into_iter().map(|(_, d)| d).collect()
    }

    /// [`JourneyPlanCache`]'s counters: `{hits, misses, entries}`. `hits` and
    /// `misses` count journeys served, cumulative since construction or the
    /// last [`Self::journey_timeline_cache_clear`].
    #[func]
    fn journey_timeline_cache_stats(&self) -> VarDictionary {
        let c = &self.journey_plans;
        vdict! { "hits" => c.hits as i64, "misses" => c.misses as i64, "entries" => c.entries.len() as i64 }
    }

    /// Empties [`JourneyPlanCache`] and zeroes its counters, so the next
    /// read plans every journey fresh -- what `_sp2cache_probe.gd` compares
    /// the cached answer against.
    #[func]
    fn journey_timeline_cache_clear(&mut self) {
        self.journey_plans = JourneyPlanCache::default();
    }

    /// The last regenerate's re-snap report: one row per journey the
    /// previous world held, `{id, name, outcome, ...}` with `outcome_dict`'s
    /// keys -- **including journeys that were dropped** (`missing_stop`,
    /// with the `stop` that vanished), which `journey_list()` no longer has.
    #[func]
    fn journey_resnap_report(&self) -> Array<VarDictionary> {
        let Some(infra) = self.infra.as_ref() else { return Array::new() };
        infra
            .resnap_report
            .iter()
            .map(|(id, name, o)| {
                let mut d = outcome_dict(o);
                d.set("id", *id as i64);
                d.set("name", name.as_str());
                d
            })
            .collect()
    }
}

/// Unit tests for the plan-cache key: it must react to every input
/// `plan_saved_journeys` hands the planner and to nothing else.
#[cfg(test)]
mod tests {

    /// Protects: (SP-2 residual) a departure is the year plus the set day, in
    /// the 365-day calendar as literals -- day 0 is 1 January, day 59 is
    /// 1 March (31 + 28 days before it), day 73 is 15 March, day 364 is
    /// 31 December; and **no day set departs on 1 January** (the pre-field
    /// behaviour), the same date text as day 0, which is why the readers also
    /// report `start_day` as present or absent.
    #[test]
    fn a_departure_is_the_year_plus_the_set_day_and_an_unset_day_is_1_january() {
        assert_eq!(departure_text(412, Some(0)), "412-01-01");
        assert_eq!(departure_text(412, Some(59)), "412-03-01");
        assert_eq!(departure_text(412, Some(73)), "412-03-15");
        assert_eq!(departure_text(412, Some(364)), "412-12-31");
        assert_eq!(departure_text(412, None), "412-01-01");
        assert_eq!(departure_text(-3, Some(73)), "-3-03-15", "a year before zero keeps its day");
        // The arithmetic the marker uses: a set day is that many days later.
        let mut j = cartalith_civ::travel_library::Journey {
            id: 1,
            name: "n".into(),
            party_preset: "p".into(),
            route: cartalith_civ::travel_library::JourneyRoute { points: vec![], breaks: vec![], length_km: 0.0, mode: RouteMode::Land },
            start_year: 412,
            start_day: None,
            resupply_stops: vec![],
            plan: None,
        };
        let jan = departure_day_number(&j);
        j.start_day = Some(73);
        assert_eq!(departure_day_number(&j) - jan, 73);
    }
    use super::*;
    use cartalith_civ::travel_library::PartyPreset;
/// `Debug`-hashes `v` exactly as the key does, for the map-ordering test.

    fn debug_key(v: &dyn std::fmt::Debug) -> u64 {
        let mut h = DefaultHasher::new();
        hash_debug(&mut h, v);
        h.finish()
    }

    /// Each of `journey_key`'s four inputs moves it, and equal inputs give
    /// an equal key (the cache's hit condition).
    /// Protects: (Ruling BS) accepting or declining a saved journey's
    /// resupply stop re-plans it rather than serving the stale timeline.
    #[test]
    fn journey_key_reacts_to_every_input() {
        let p = PartyPreset::blank("p1", "Party");
        let mut p2 = p.clone();
        p2.name = "Other".into();
        let pts = [(1.0, 2.0), (3.0, 4.0)];
        let stop = cartalith_civ::JpAcceptedStop {
            key: "resupply:a".into(),
            kind: "settlement".into(),
            name: "A".into(),
            x: 1.0,
            y: 2.0,
        };
        let none = HashMap::new();
        let k = journey_key(7, Some(&p), &pts, &[], None, &none);
        assert_eq!(k, journey_key(7, Some(&p.clone()), &pts.clone(), &[], None, &none));
        assert_ne!(k, journey_key(8, Some(&p), &pts, &[], None, &none), "world half");
        assert_ne!(k, journey_key(7, Some(&p2), &pts, &[], None, &none), "preset content");
        assert_ne!(k, journey_key(7, None, &pts, &[], None, &none), "missing preset");
        assert_ne!(k, journey_key(7, Some(&p), &[(1.0, 2.0), (3.0, 4.5)], &[], None, &none), "route point");
        assert_ne!(k, journey_key(7, Some(&p), &pts[..1], &[], None, &none), "route length");
        assert_ne!(k, journey_key(7, Some(&p), &pts, std::slice::from_ref(&stop), None, &none), "accepted stop");
    }

    /// A non-default saved plan: two stage overrides, a layover, a cadence.
    fn saved_plan() -> cartalith_civ::travel_library::JourneyPlan {
        let mut plan = cartalith_civ::JpPlan { rest_cadence: Some("Heavy \u{2014} 1 in 3".into()), ..Default::default() };
        plan.stage_overrides.insert(2, cartalith_civ::JpStageOverride { hours: Some(6.0), ..Default::default() });
        plan.stage_overrides.insert(0, cartalith_civ::JpStageOverride { hours: Some(9.0), ..Default::default() });
        cartalith_civ::travel_library::JourneyPlan {
            plan,
            layovers: BTreeMap::from([("resupply:a".to_string(), 2)]),
            animal_entries: BTreeMap::new(),
            trim: (0.0, 1.0),
            auto_carriage: false,
            auto_stage: false,
            override_legs: BTreeMap::new(),
        }
    }

    /// Protects: (Ruling AR) a saved journey's plan is part of its cache key,
    /// field by field, so editing any of it re-plans instead of serving the
    /// stale timeline; the stage-override `HashMap`'s per-instance iteration
    /// order never leaks into the key; and with a plan the preset is not an
    /// input (a preset edit must not re-plan a journey that never reads it).
    #[test]
    fn journey_key_reacts_to_every_saved_plan_field() {
        let p = PartyPreset::blank("p1", "Party");
        let mut p2 = p.clone();
        p2.name = "Other".into();
        let pts = [(1.0, 2.0), (3.0, 4.0)];
        let none = HashMap::new();
        let base = saved_plan();
        let key = |pl: &cartalith_civ::travel_library::JourneyPlan| journey_key(7, Some(&p), &pts, &[], Some(pl), &none);
        let k = key(&base);
        assert_eq!(k, key(&base.clone()), "equal plans are a cache hit");
        assert_ne!(k, journey_key(7, Some(&p), &pts, &[], None, &none), "a plan versus none");
        assert_eq!(k, journey_key(7, Some(&p2), &pts, &[], Some(&base), &none), "preset is not an input once a plan exists");
        let mut m = base.clone();
        m.plan.rest_cadence = Some("Light \u{2014} 1 in 7".into());
        assert_ne!(k, key(&m), "plan field");
        let mut m = base.clone();
        m.plan.stage_overrides.insert(2, cartalith_civ::JpStageOverride { hours: Some(7.0), ..Default::default() });
        assert_ne!(k, key(&m), "stage override value");
        let mut m = base.clone();
        m.plan.stage_overrides.remove(&0);
        assert_ne!(k, key(&m), "stage override presence");
        let mut m = base.clone();
        m.layovers.insert("resupply:a".into(), 3);
        assert_ne!(k, key(&m), "layover");
        let mut m = base.clone();
        m.animal_entries.insert("horse".into(), "e1".into());
        assert_ne!(k, key(&m), "animal entry");
        let mut m = base.clone();
        m.trim = (0.0, 0.5);
        assert_ne!(k, key(&m), "trim");
        let mut m = base.clone();
        m.auto_carriage = true;
        assert_ne!(k, key(&m), "auto carriage");
        let mut m = base.clone();
        m.auto_stage = true;
        assert_ne!(k, key(&m), "auto stage");
        // Ruling EA item 10: the drop decision reads the saved fingerprints.
        let mut m = base.clone();
        m.override_legs.insert(0, "land:0-3@2,1".into());
        assert_ne!(k, key(&m), "a saved leg fingerprint");
        let mut m2 = m.clone();
        m2.override_legs.insert(0, "river:0-3@2,1".into());
        assert_ne!(key(&m), key(&m2), "a changed leg fingerprint");
        let ov: HashMap<String, cartalith_civ::travel_library::AnimalDef> =
            HashMap::from([("horse".to_string(), cartalith_civ::travel_library::AnimalDef::blank("e1", "Horse"))]);
        assert_ne!(k, journey_key(7, Some(&p), &pts, &[], Some(&base), &ov), "the animal overrides its entries select");
        // Sixty-four overrides inserted in two orders hash alike.
        let many = |rev: bool| {
            let mut m = base.clone();
            let idx: Vec<usize> = if rev { (0..64).rev().collect() } else { (0..64).collect() };
            for i in idx {
                m.plan.stage_overrides.insert(i, cartalith_civ::JpStageOverride { hours: Some(i as f64), ..Default::default() });
            }
            key(&m)
        };
        assert_eq!(many(false), many(true), "override order must not leak into the key");
    }

    /// The overrides are `HashMap`s, whose iteration order is per instance;
    /// sorted through a `BTreeMap` first, equal content must hash equal, or
    /// the cache would miss on every call.
    ///
    /// Protects: that the sort-through-`BTreeMap` step makes the key independent
    /// of `HashMap` insertion order, and that a changed value still moves it.
    #[test]
    fn override_maps_hash_by_content_not_order() {
        let a: HashMap<String, u32> = (0..64).map(|i| (format!("k{i}"), i)).collect();
        let b: HashMap<String, u32> = (0..64).rev().map(|i| (format!("k{i}"), i)).collect();
        let sorted = |m: &HashMap<String, u32>| debug_key(&m.iter().collect::<BTreeMap<_, _>>());
        assert_eq!(sorted(&a), sorted(&b));
        let mut c = a.clone();
        c.insert("k0".into(), 99);
        assert_ne!(sorted(&a), sorted(&c));
    }
}

//! FH-R2 milestone R2-0's **M0 baseline** and R2-1's **M1 "zero bytes moved"**
//! check (`FH_R2_PLAN.md` §6), as one ignored test over the real pipeline.
//!
//! What it is for. R2-1 appends seven religions to
//! `cartalith_civ::roster::CIV_RELIGIONS` under Ruling CG item 3, which approved
//! the plan's Q2 default: the new archetypes stay out of
//! `civ_default_religion`'s pick, so the append must move **no generated
//! output**. This harness fingerprints the outputs that could move if that
//! exclusion were missing or leaky, on real worlds, and compares each one with
//! a literal recorded from the tree **before** R2-1's code change (commit
//! `8e5be475`, recorded 2026-10-12). A mismatch is a failure, not a re-baseline
//! (`FH_R2_PLAN.md` §6, M1: "Any move is a failure").
//!
//! What is fingerprinted, per world (each one a 64-bit FNV-1a over a
//! `Debug`/`to_bits` rendering, so a one-ulp float change moves it):
//!
//! - **roster** -- every faction's name, culture, religion and government, as
//!   `compute_civilisation` seeds them (`FactionRoster::seeded` ->
//!   `FactionEntry::default_for` -> `civ_default_religion` /
//!   `civ_default_government`). The GeoJSON export's `religion` property is
//!   this column read through `engine_key` (`geojson_bridge.rs`), so the GeoJSON
//!   bytes are covered through their only religion input; the full GeoJSON
//!   document is **not** hashed here (it needs a live `WorldGen`).
//! - **relations** -- `civ_faction_relations` over the world's territory, the
//!   roster's cultures and engine religions, with an **empty**
//!   `FactionAggregates` (the app's aggregates need `WorldGen`'s resource
//!   passes). So the border, culture and religion terms and the stance they
//!   drive are covered; the trade and rivalry terms are not the app's values.
//! - **belief** -- a 100-year `CivData::civ_belief_run` (seed plus 100 steps),
//!   every settlement's share vector over the **first eight slots** (the
//!   reference's eight religions) by `f64::to_bits`. Slots past eight exist only
//!   after R2-1; the harness asserts every one of them is exactly `0.0` rather
//!   than hashing them, so the fingerprint is the same function before and
//!   after the vocabulary grows. **Since FH-R2 R2-2 (2026-10-18, Ruling CJ)**
//!   the run is fed the world's trade flows (`harness_flows`, the app's
//!   `trade_network` match) and its hashes are pinned by `M2_BELIEF`, a
//!   deliberate re-baseline; the other three columns still compare to M0.
//!   The same file holds R2-2's M2 bars (`fh_r2_m2_coexistence_bars`) and its
//!   cost measurement (`fh_r2_m2_belief_cost`).
//! - **urban** -- `run_layout` for the three most populous settlements (ties
//!   by index), every `Building` by `Debug` (kind, district, polygon, ridge,
//!   age). This is where a faith site's rite shows: since 2026-10-25 (Ruling
//!   CY item 1) the layout takes the app's faith (`CivData::town_faith`), as
//!   `urban_layouts` does, so the rite's cleared houses move this column
//!   where a top-three town's faction has a rite other than the default.
//!   **Not with the wall hug** (Ruling EW item 1, 2026-11-14): this column
//!   pins the layout with `PlaceOverrides::wall_hug` at its `false` default,
//!   the reference's growth-reserve circuit, so it did not move when the app
//!   switched the hug on (`params::defaults().urban_wall_hug`). The hug's own
//!   before/after is measured by `wall_gap_census.rs` and gated in
//!   `cartalith-urban`'s `wallhug` tests, not hashed here.
//!   **Nor with the map's river-town test** (Ruling EX follow-up (c),
//!   2026-11-15): every `UrbanWorld` here sets `river_kind_from_map: false`,
//!   the reference's flow-cell test, for the same reason, so neither this
//!   column nor the trade columns moved when the app switched
//!   `params::defaults().urban_river_kind_map` on. Its before/after is
//!   `town_river_census.rs::town_placement_audit`.
//!
//! Worlds: five seeds x {800 km plain, 40 075 km wrapped} x {6 factions (the
//! app default, `cartalith_engine::WorldParams::defaults()`'s `civ.factions`),
//! 24 factions (the parameter's maximum, `params.rs`'s `civ.factions` row)}.
//! The 24-faction worlds are the ones that matter: only a faction index >= 7
//! of an unthemed culture could land on an appended religion if the exclusion
//! were missing (`FH_R2_PLAN.md` §4.1). Grid 384 wide, height by
//! `reference_grid_h`: a labelled judgement. 192 wide (`bugsweep_seed707`'s
//! width) placed only 8 settlements per world, too few to exercise the belief
//! run; 384 places 28 (800 km) and 22 (40 075 km), and the 20 worlds run in
//! about 17 s (one run, 2026-10-12, not a benchmark).
//!
//! What it must never do: re-record its own literals in passing. The table
//! below is the M0 baseline; changing it is a re-baseline and needs an owner
//! ruling (`MISTAKES.md`, "Change generated output").
//!
//! Run (alone, one cargo at a time):
//! `cargo test -p cartalith-godot --lib fh_r2_baseline -j 2 -- --ignored --nocapture`

use cartalith_civ::relations::{civ_faction_relations, FactionRelationsInput};
use cartalith_civ::trade::{trade_flows, TradeFlow, TradeInput};
use cartalith_civ::urban_adapter::{run_layout, um_place_context, UrbanWorld, Vec2};

/// The world's trade flows, built exactly as `WorldGen::trade_network` builds
/// them for the `civ_belief_run` `#[func]` (same `TradeInput` members, the
/// roster's tariff rows), so the belief run here is the app's. The traced
/// `river_polys` in `uw` are not consulted by `trade_flows` (its own caller's
/// comment in `civ_trade_bridge.rs`), so passing them changes nothing.
fn harness_flows(civ: &crate::CivData, uw: &UrbanWorld) -> Vec<TradeFlow> {
    let tariffs = civ.faction_roster.tariff_rows();
    let input = TradeInput {
        settlements: &civ.settlements,
        balances: &civ.trade_balances,
        ways: &civ.ways,
        map_width_km: uw.map_width_km,
        gw: uw.gw,
        tariffs: &tariffs,
    };
    trade_flows(&input, uw).flows
}

/// Grid width for every harness world (see the module doc).
pub(super) const GW: usize = 384;

/// The five seeds: four already used by this repository's harnesses and
/// probes (`12345`/`314159` by GF-13's bars, `404`/`707` by the Ruling CD
/// probe and `bugsweep_seed707`), plus `24601` from the river comb captures.
/// A labelled choice, not a sample design.
pub(super) const SEEDS: [i32; 5] = [12345, 314159, 404, 707, 24601];

/// One recorded world: `(seed, width_km, factions, roster, relations, belief,
/// urban)`. The four hashes were recorded at commit `8e5be475` on 2026-10-12,
/// before any R2-1 code change, by running this test with an empty table.
pub(super) type Row = (i32, u32, i32, u64, u64, u64, u64);

/// The M0 baseline. See the module doc: never edit a value in passing.
/// Kept as the historical record and read by no test since 2026-10-24 (see
/// `AT_CURRENT`), hence the `allow`.
#[allow(dead_code)]
const M0: [Row; 20] = [
    (12345, 800, 6, 0x12ad5407c90b2d2f, 0xab1f17fb0d785229, 0xd019daca6ee60c84, 0x8178f309faf8f7cd), // 28 settlements
    (12345, 800, 24, 0x83fc2cde5ba874d6, 0x03a079dd4e952fa8, 0xc6b267da00dd815a, 0xeedc4dfd08ed6b39), // 28 settlements
    (12345, 40075, 6, 0x12ad5407c90b2d2f, 0xe6a27c902142fd6d, 0xb840116a07e00732, 0xa0a94dfc0d6141d8), // 22 settlements
    (12345, 40075, 24, 0x83fc2cde5ba874d6, 0x8c411caacf6adbe0, 0xc57f15bef9f2112b, 0xbbbca4ed2411c7a4), // 22 settlements
    (314159, 800, 6, 0x12ad5407c90b2d2f, 0xfe09868af3a03810, 0xe6f99b77944d6f4a, 0xe1fc839176491f3d), // 28 settlements
    (314159, 800, 24, 0x83fc2cde5ba874d6, 0xdb8258de1905bcc8, 0x091233403d7f5883, 0xec6362dd4cf3e60f), // 28 settlements
    (314159, 40075, 6, 0x12ad5407c90b2d2f, 0xfbb32547284c426f, 0x2fdf851701a0ba74, 0x09f120130daf1645), // 22 settlements
    (314159, 40075, 24, 0x83fc2cde5ba874d6, 0x6f9ee5d930551d02, 0x49881b58cd8d4f16, 0x0655b38cb85ad0f5), // 22 settlements
    (404, 800, 6, 0x12ad5407c90b2d2f, 0x90d8436e3df4f695, 0x3d004e55ae482930, 0x35327a9b8ab7c017), // 28 settlements
    (404, 800, 24, 0x83fc2cde5ba874d6, 0x0b5f850938724c15, 0xd0d808a29f65e726, 0x017eb0ca7c7b1781), // 28 settlements
    (404, 40075, 6, 0x12ad5407c90b2d2f, 0x92685f1dd76a2e87, 0x61699fa797a43be0, 0x56cc6d5a8683ba8c), // 22 settlements
    (404, 40075, 24, 0x83fc2cde5ba874d6, 0xe16312e12dc2baa1, 0xf0c094c4637f8535, 0x9b8f65e2d737be2d), // 22 settlements
    (707, 800, 6, 0x12ad5407c90b2d2f, 0x02d35a629c08de38, 0x07c1a044c129cb85, 0xc577368bf4274eff), // 28 settlements
    (707, 800, 24, 0x83fc2cde5ba874d6, 0xe3d2d364306c6668, 0xea17b82042d1490b, 0x619401557b5f5810), // 28 settlements
    (707, 40075, 6, 0x12ad5407c90b2d2f, 0xd45702da336f998e, 0xb7180f53ce9df9c7, 0x0d9c2544948e6ec0), // 22 settlements
    (707, 40075, 24, 0x83fc2cde5ba874d6, 0x6adbba17e77282d2, 0x28c543fa25fc8d13, 0xbc1de39c1750f081), // 22 settlements
    (24601, 800, 6, 0x12ad5407c90b2d2f, 0xcfab231de5e42de1, 0x4b564592bd5bdfcc, 0x361d625320f62e47), // 28 settlements
    (24601, 800, 24, 0x83fc2cde5ba874d6, 0x7d50d270de4d9614, 0x67664ae2df2f9e93, 0x2125f79a12163cd8), // 28 settlements
    (24601, 40075, 6, 0x12ad5407c90b2d2f, 0x56b2cbe09310bcf1, 0xea826840a949e010, 0x2e4de7ca282a081e), // 22 settlements
    (24601, 40075, 24, 0x83fc2cde5ba874d6, 0xf0de3bb7c3378c4d, 0x87a829e2db67aa25, 0xdcff73937261b189), // 22 settlements
];

/// 64-bit FNV-1a, the hash `Fnv` uses elsewhere in Rust tooling; chosen
/// because it is a dozen lines with no dependency and is stable across
/// platforms and Rust versions (unlike `DefaultHasher`, whose algorithm the
/// standard library does not promise).
#[derive(Clone, Copy)]
pub(super) struct Fnv(pub(super) u64);

impl Fnv {
    /// The FNV-1a 64-bit offset basis (Fowler-Noll-Vo, published constant).
    pub(super) fn new() -> Self {
        Fnv(0xcbf2_9ce4_8422_2325)
    }
    /// Folds `bytes` in, using the FNV-1a 64-bit prime (published constant).
    pub(super) fn eat(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 ^= u64::from(b);
            self.0 = self.0.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    /// Folds a string in followed by a separator byte, so `["ab","c"]` and
    /// `["a","bc"]` hash differently.
    pub(super) fn eat_str(&mut self, s: &str) {
        self.eat(s.as_bytes());
        self.eat(&[0x1f]);
    }
}

/// The four fingerprints of one world, plus counts that prove the fixture
/// reached the code under test (a world with no settlements or no relations
/// would hash "nothing" identically before and after and prove nothing).
struct Print {
    roster: u64,
    relations: u64,
    belief: u64,
    urban: u64,
    factions: usize,
    pairs: usize,
    settlements: usize,
    towns: usize,
    buildings: usize,
}

/// Generates one world through the app's parameters (`params::defaults()`,
/// CPU path), `gw` cells wide: the terrain, its civilisation layer, the grid
/// height and the parameters used.
pub(super) fn generate_world(
    seed: i32,
    width_km: f64,
    factions: i32,
    gw: usize,
) -> (cartalith_engine::WorldState, crate::CivData, usize, cartalith_engine::WorldParams) {
    generate_world_with(seed, width_km, factions, gw, None)
}

/// [`generate_world`] with owner finding F27's `civ.junction_settlements` chosen (`None` keeps the app's): the M2 coexistence bar
/// holds it off, because the bar is about the belief model's isolated *villages* and F27 adds roadside
/// hamlets that are, by the bar's own definition (at most one neighbour, no trade flow), "isolated" yet
/// sit on trunk roads beside multi-faith hubs. Measured 2026-11-22: 100.0 % (6 of 6) with it off, 88.4 %
/// with it on; the bar is not loosened, its population is kept to what it was written for.
pub(super) fn generate_world_with(
    seed: i32,
    width_km: f64,
    factions: i32,
    gw: usize,
    junction_settlements: Option<bool>,
) -> (cartalith_engine::WorldState, crate::CivData, usize, cartalith_engine::WorldParams) {
    generate_world_full(seed, width_km, factions, gw, junction_settlements, None, None, None, None, None)
}

/// [`generate_world`] with Ruling IE's `peak_earth` forced (`peak_refit_harness`'s before/after arms).
pub(super) fn generate_world_earth(
    seed: i32,
    width_km: f64,
    factions: i32,
    gw: usize,
    peak_earth: bool,
) -> (cartalith_engine::WorldState, crate::CivData, usize, cartalith_engine::WorldParams) {
    generate_world_full(seed, width_km, factions, gw, None, Some(peak_earth), None, None, None, None)
}

/// [`generate_world`] with Ruling IH's `hypsometry_earth` forced (`peak_refit_harness`'s height-distribution arms).
pub(super) fn generate_world_hyps(
    seed: i32,
    width_km: f64,
    factions: i32,
    gw: usize,
    hypsometry_earth: bool,
) -> (cartalith_engine::WorldState, crate::CivData, usize, cartalith_engine::WorldParams) {
    generate_world_full(seed, width_km, factions, gw, None, None, Some(hypsometry_earth), None, None, None)
}

/// [`generate_world_hyps`] with Ruling II's `hypsometry_ii` forced too (`peak_refit_harness::measure_lowland_lakes`'
/// three arms: the remap off, Ruling IH's remap, and Ruling II's).
pub(super) fn generate_world_hyps_ii(
    seed: i32,
    width_km: f64,
    factions: i32,
    gw: usize,
    hypsometry_earth: bool,
    hypsometry_ii: bool,
) -> (cartalith_engine::WorldState, crate::CivData, usize, cartalith_engine::WorldParams) {
    generate_world_full(seed, width_km, factions, gw, None, None, Some(hypsometry_earth), Some(hypsometry_ii), None, Some(false))
}

/// [`generate_world_hyps_ii`] with Ruling IJ's `hypsometry_climate` forced too
/// (`peak_refit_harness::measure_lowland_climate`'s three arms). Ruling IL's `hypsometry_il` is forced off, so the
/// arms stay the worlds that ruling measured.
pub(super) fn generate_world_ij(
    seed: i32,
    width_km: f64,
    factions: i32,
    gw: usize,
    hypsometry_earth: bool,
    hypsometry_climate: bool,
) -> (cartalith_engine::WorldState, crate::CivData, usize, cartalith_engine::WorldParams) {
    generate_world_full(seed, width_km, factions, gw, None, None, Some(hypsometry_earth), None, Some(hypsometry_climate), Some(false))
}

/// Ruling IL's arms (`peak_refit_harness::measure_lowland_remap_il`): [`generate_world_ij`] with `hypsometry_il` forced
/// too, so the remap off, Ruling II's world, Ruling IJ's and Ruling IL's come from one call.
pub(super) fn generate_world_il(
    seed: i32,
    width_km: f64,
    factions: i32,
    gw: usize,
    hypsometry_earth: bool,
    hypsometry_climate: bool,
    hypsometry_il: bool,
) -> (cartalith_engine::WorldState, crate::CivData, usize, cartalith_engine::WorldParams) {
    generate_world_full(seed, width_km, factions, gw, None, None, Some(hypsometry_earth), None, Some(hypsometry_climate), Some(hypsometry_il))
}

/// The one body behind [`generate_world_with`] and [`generate_world_earth`]. Since 2026-11-28 (Ruling IC
/// item 8) it resolves the peak as `WorldGen::generate_sized` does (`cartalith_engine::resolve_peak`), so
/// with `peak_auto` on (the app's default since Ruling GL / F29) these worlds stand at the derived peak the
/// app gives them, not at `peak_m`'s 4 000 m; before then the harness skipped that call and every F29/GQ
/// claim that "no baseline moves" was true of the harness only.
fn generate_world_full(
    seed: i32,
    width_km: f64,
    factions: i32,
    gw: usize,
    junction_settlements: Option<bool>,
    peak_earth: Option<bool>,
    hypsometry_earth: Option<bool>,
    hypsometry_ii: Option<bool>,
    hypsometry_climate: Option<bool>,
    hypsometry_il: Option<bool>,
) -> (cartalith_engine::WorldState, crate::CivData, usize, cartalith_engine::WorldParams) {
    let world = width_km >= 40_075.0;
    let gh = crate::reference_grid_h(gw, world);
    let mut p = crate::with_call_args(crate::params::defaults(), seed, width_km, gw, gh);
    p.world = world;
    p.civ.factions = factions;
    if let Some(j) = junction_settlements {
        p.civ.junction_settlements = j;
    }
    p.use_gpu = false;
    if let Some(e) = peak_earth {
        p.peak_earth = e;
    }
    if let Some(h) = hypsometry_earth {
        p.hypsometry_earth = h;
    }
    if let Some(h) = hypsometry_ii {
        p.hypsometry_ii = h;
    }
    if let Some(h) = hypsometry_climate {
        p.hypsometry_climate = h;
    }
    if let Some(h) = hypsometry_il {
        p.hypsometry_il = h;
    }
    finish_world(p)
}

/// [`generate_world`] with any parameter changed by `tune` before the peak is resolved (Ruling KI's arms,
/// `peak_refit_harness::measure_frozen_ki`, which names each arm's switches itself).
pub(super) fn generate_world_tuned(
    seed: i32,
    width_km: f64,
    factions: i32,
    gw: usize,
    tune: &dyn Fn(&mut cartalith_engine::WorldParams),
) -> (cartalith_engine::WorldState, crate::CivData, usize, cartalith_engine::WorldParams) {
    let world = width_km >= 40_075.0;
    let gh = crate::reference_grid_h(gw, world);
    let mut p = crate::with_call_args(crate::params::defaults(), seed, width_km, gw, gh);
    p.world = world;
    p.civ.factions = factions;
    p.use_gpu = false;
    tune(&mut p);
    finish_world(p)
}

/// The shared tail of [`generate_world_full`] and [`generate_world_tuned`]: resolves the peak as
/// `WorldGen::generate_sized` does, then generates the terrain (CPU) and its civilisation layer.
fn finish_world(mut p: cartalith_engine::WorldParams) -> (cartalith_engine::WorldState, crate::CivData, usize, cartalith_engine::WorldParams) {
    let (gw, gh) = (p.gw, p.gh);
    cartalith_engine::resolve_peak(&mut p);
    let ws = cartalith_engine::generate_terrain(&p);
    let (o, w) = crate::coarse_ocean_wind_fields(&ws.field, gw, gh, p.world, ws.sea_level, ws.sea_floor_settled, &p);
    let civ = crate::compute_civilisation(
        &ws, gw, gh, p.world, p.map_width_km, p.peak_m, p.river_density, &p.civ, &[], None, (&o, &w), None, p.lake_balance, p.lake_inflow_fill,
    );
    (ws, civ, gh, p)
}

/// Generates one world through the app's parameters and fingerprints it.
fn fingerprint(seed: i32, width_km: f64, factions: i32) -> Print {
    let (ws, mut civ, gh, p) = generate_world(seed, width_km, factions, GW);

    // roster
    let mut h = Fnv::new();
    for e in civ.faction_roster.0.iter() {
        h.eat_str(&e.name);
        h.eat_str(&e.culture);
        h.eat_str(&e.religion);
        h.eat_str(&e.government);
    }
    let roster = h.0;

    // relations
    let cultures: Vec<&str> = civ.faction_roster.0.iter().map(|e| e.culture.as_str()).collect();
    let religions: Vec<&str> = civ.faction_roster.engine_religions(&civ.religions);
    let input = FactionRelationsInput {
        faction_count: civ.faction_roster.0.len(),
        gw: GW,
        gh,
        territory: Some(&civ.territory),
        cultures: &cultures,
        religions: &religions,
        wrap_x: p.world,
    };
    let empty = cartalith_civ::FactionAggregates {
        by_faction: Vec::new(),
        max_pop: 0.0,
        max_trade_volume: 0.0,
        max_territory_km2: 0.0,
        max_settlement_count: 0,
        world_mean_resource: Default::default(),
        world_mean_terrain: Default::default(),
    };
    let rel = civ_faction_relations(&input, &empty);
    let mut h = Fnv::new();
    for r in rel.pairs.iter() {
        h.eat_str(&format!("{r:?}"));
    }
    let relations = h.0;
    let pairs = rel.pairs.len();

    // urban (before the belief run, which does not touch settlements anyway)
    let river_polys = match (ws.stream_order.as_ref(), ws.channels.as_ref()) {
        (Some(order), Some(ch)) => cartalith_hydrology::trace_river_polylines(order, &ch.recv, GW, gh, 1),
        _ => Vec::new(),
    };
    let uw = UrbanWorld {
        field: &ws.field,
        flow: &ws.flow_discharge,
        water_bodies: &civ.water_bodies,
        order: ws.stream_order.as_deref(),
        river_polys: &river_polys,
        gw: GW,
        gh,
        sea_level: ws.sea_level,
        map_width_km: p.map_width_km,
        flow_thresh: cartalith_hydrology::river_flow_thresh(GW, gh, GW, p.map_width_km),
        world_seed: seed,
        river_kind_from_map: false, // FH-R2 pins the reference river-town test (module doc)
        map_water: None,
    };
    let mut order: Vec<usize> = (0..civ.settlements.len()).collect();
    order.sort_by(|&a, &b| civ.settlements[b].pop.cmp(&civ.settlements[a].pop).then(a.cmp(&b)));
    let mut h = Fnv::new();
    let (mut towns, mut buildings) = (0usize, 0usize);
    for &i in order.iter().take(3) {
        // Since 2026-10-25 (Ruling CY item 1) with the app's faith, so this
        // column measures what `urban_layouts` lays out -- except the wall hug,
        // left at `PlaceOverrides`' off default on purpose (see the module doc).
        let s = &civ.settlements[i];
        let o = cartalith_civ::urban_adapter::PlaceOverrides { faith: civ.town_faith(s), ..Default::default() };
        let ctx = cartalith_civ::urban_adapter::um_place_context_with(&uw, s, &civ.ways, &o);
        match run_layout(&ctx, None) {
            Some(layout) => {
                towns += 1;
                buildings += layout.buildings.len();
                for b in layout.buildings.iter() {
                    h.eat_str(&format!("{b:?}"));
                }
            }
            None => h.eat_str("no layout"),
        }
    }
    let urban = h.0;

    // belief -- since FH-R2 R2-2 a run reads the world's trade flows (the
    // influx term), computed the way `WorldGen::trade_network` does, so the
    // harness measures what the app runs.
    let flows = harness_flows(&civ, &uw);
    civ.civ_belief_run(100, &flows);
    let mut h = Fnv::new();
    for s in civ.belief.iter() {
        for (r, v) in s.share.iter().enumerate() {
            if r < 8 {
                h.eat(&v.to_bits().to_le_bytes());
            } else {
                assert_eq!(*v, 0.0, "seed {seed}: an appended religion slot {r} holds a share");
            }
        }
    }
    let belief = h.0;

    Print {
        roster,
        relations,
        belief,
        urban,
        factions: civ.faction_roster.count(),
        pairs,
        settlements: civ.settlements.len(),
        towns,
        buildings,
    }
}

/// The belief column after FH-R2 R2-2, one per [`M0`] row in the same order.
///
/// RE-BASELINED 2026-10-18 under Ruling CJ (which approved `FH_R2_PLAN.md` Q4,
/// S2's coexistence terms, and M2's bars): R2-2 changes what every belief run
/// produces by design, so all 20 belief hashes moved, M0 -> this table, while
/// the roster, relations and urban columns stay on [`M0`] byte for byte. The
/// M0 belief literals are kept in [`M0`] as the pre-R2-2 record. Recorded by
/// this test's own printout on the R2-2 tree (every weight at its committed
/// value, trade flows from [`harness_flows`]). Before recording, every R2-2
/// weight was set to `0.0` and all 20 belief hashes reproduced [`M0`]
/// (STATUS.md's R2-2 entry): the terms vanish by arithmetic at weight zero, so
/// this move is the terms' and nothing else's.
#[allow(dead_code)] // historical since 2026-10-24, see `AT_CURRENT`
const M2_BELIEF: [u64; 20] = [
    0x97467380a4a39565, // 12345 800 6     (M0 0xd019daca6ee60c84)
    0xe5363e50d332b709, // 12345 800 24    (M0 0xc6b267da00dd815a)
    0xbf122e5cc156bb2a, // 12345 40075 6   (M0 0xb840116a07e00732)
    0xa77dc6df2bb72045, // 12345 40075 24  (M0 0xc57f15bef9f2112b)
    0x50ee36e2ed6a55b4, // 314159 800 6    (M0 0xe6f99b77944d6f4a)
    0x97dece3e0f56467e, // 314159 800 24   (M0 0x091233403d7f5883)
    0xd5354a151d119921, // 314159 40075 6  (M0 0x2fdf851701a0ba74)
    0xb668cae81cdddf5e, // 314159 40075 24 (M0 0x49881b58cd8d4f16)
    0x0aad938cf041c1b3, // 404 800 6       (M0 0x3d004e55ae482930)
    0x48dd5f0e9b822783, // 404 800 24      (M0 0xd0d808a29f65e726)
    0xe550ba63c7f10ed6, // 404 40075 6     (M0 0x61699fa797a43be0)
    0xa098d8b994dd413b, // 404 40075 24    (M0 0xf0c094c4637f8535)
    0x1e3de270b41aa491, // 707 800 6       (M0 0x07c1a044c129cb85)
    0xea076a454f1ef412, // 707 800 24      (M0 0xea17b82042d1490b)
    0x96c3916cdae4b33c, // 707 40075 6     (M0 0xb7180f53ce9df9c7)
    0x450a6f629450882f, // 707 40075 24    (M0 0x28c543fa25fc8d13)
    0x019604d20d730ba5, // 24601 800 6     (M0 0x4b564592bd5bdfcc)
    0xab5d184ee2a15f01, // 24601 800 24    (M0 0x67664ae2df2f9e93)
    0x651045b294da1d9f, // 24601 40075 6   (M0 0xea826840a949e010)
    0xb7e5e03852df7746, // 24601 40075 24  (M0 0x87a829e2db67aa25)
];

/// The whole harness re-recorded at `0801fbce` (2026-10-24), the tree FH-R2
/// R2-3 started from, one row per [`M0`] row in the same order.
///
/// RE-BASELINED 2026-10-24, and disclosed rather than ruled: **the harness was
/// already red at `0801fbce`, before any R2-3 change.** Run there, 20 of 20
/// worlds differ from [`M0`]/[`M2_BELIEF`] in the relations, belief and urban
/// columns (the roster column is unchanged: same religion and government
/// picks). Every one of those columns reads the generated world itself
/// (territory, settlements, town sites), and between R2-2 (`820e0acd`) and
/// `0801fbce` several ruled app-side terrain changes landed in
/// `params::defaults()` -- Ruling CM's B-spline rain up-sample (`26ac5156`),
/// Ruling CO's volcano pit fill (`21874074`, `2cfce96c`), Ruling CU's orogen
/// ranges (`782ec8c7`) -- each of which moves app worlds by its own ruling.
/// Which of them moved these worlds was **not bisected**; it is a candidate
/// list, not a finding. The rows were first printed by this test on a clean
/// `0801fbce` worktree; [`M0`] and [`M2_BELIEF`] stay as the historical
/// record.
///
/// RE-BASELINED AGAIN 2026-10-25, after Ruling CX item 1 (`45ce3d29`, VA-5
/// volcano morphometry ON in the app's `params::defaults()`) moved app
/// worlds: 12 of 20 rows moved (relations 9, belief 12, urban 4, roster 0),
/// each moved row carrying its `0801fbce` value in its comment. Re-printed on
/// a clean `ea75a87e` worktree and identical on the tree with FH-R2 R2-3, R2-6
/// and R2-4 applied, so none of the move is FH-R2's. From R2-3 on, a stage's "0 bytes moved" bar is measured against this
/// table, and a stage that changes a column re-baselines it here with the old
/// value beside the new.
///
/// RE-BASELINED 2026-10-25 under Ruling CY item 1 (FH-R2 S3a switched on): the
/// urban column now lays towns out with the app's faith (`CivData::town_faith`,
/// as `urban_layouts` does), and all 20 rows' urban hashes moved; each carries
/// its pre-switch value in its comment, and the building counts are the new
/// ones. Roster, relations and belief are byte-identical. Re-printed on the
/// tree rebased onto `884e7d27` (Ruling CX items 2-3) and identical to the run
/// before that rebase, so none of the move is the volcano work's.
///
/// RE-BASELINED AGAIN 2026-10-25, after rebasing onto `dbdb9b37` (Ruling CX
/// item 4, the grid-aware scoria-cone law ON in the app), which moved app
/// worlds: measured with this harness's urban column forced back to no
/// faith, CX item 4 alone moved relations on 13 rows, belief on 20 and urban
/// on 10 (roster 0); the S3 switch then moves urban on 20 of 20. Rows whose
/// relations or belief moved carry their previous values in the comment.
///
/// RE-BASELINED AGAIN 2026-10-25, after rebasing onto `c52cc71a` (Ruling CX
/// item 6, dry active craters ON): 2 rows moved (314159 x 800 km, 6 and 24
/// factions: relations, belief and urban), and the same columns of the same
/// rows move with the urban column forced to no faith, so the move is CX item
/// 6's, not S3's. Their prior values are in their comments. Which of a
/// row's three towns moved was not broken down; `fh_r2_m3_rite_only` shows
/// that every house a rite moves sits under the new building.
/// RE-BASELINED AGAIN 2026-10-25, after Ruling DB item 3 (`9b0bec28`, the higher world
/// ceiling ON in the app), rebased onto `50a6fc6d` (Ruling DE's EA-1 and EA-2).
/// Measured by this harness: on `eeaa2d93` with the ceiling forced off the table held
/// 20 of 20 (so Ruling DB item 1 moved nothing); on `50a6fc6d` plus Ruling DB item 2
/// with the ceiling forced off, roster 11, relations 19, belief 19, urban 19 rows
/// differ from the previous table (Ruling DE's share: EA-0/EA-1/EA-2 are the only
/// code commits between `eeaa2d93` and `50a6fc6d`; not this work's); turning the
/// ceiling back on then moves relations on 17, belief on 20, urban on 14, roster 0.
/// Ruling DB item 2 (lava benches) moves nothing at this 384-cell grid (its cells
/// are larger than the bench cap). Each moved row carries its previous values.
///
/// RE-BASELINED 2026-11-12 after Ruling EU item 1 (`8f1740ef`, generated roads
/// share trunks: `civ.merge_ways` on in the app's `params::defaults()`, off in
/// `WorldParams::defaults`), and disclosed for an earlier move found on the way.
/// Measured on `8f1740ef` plus the track join: **with `civ.merge_ways` forced
/// off the table was already red on 20 of 20 rows** (relations, belief and
/// urban; roster 0), so some ruled terrain change after the last re-baseline
/// moved these worlds without re-recording this table. Turning the merge on
/// then moved belief on 20 rows and urban on 19 (relations 0, roster 0: the
/// relation terms read no way; trade flows and town gates do). Each row carries
/// its merge-off value, then the previous table's.
///
/// **That earlier move, attributed (2026-11-13, by switches rather than a
/// bisect).** On `da0dbbbf` with `civ.merge_ways` forced off in
/// [`generate_world`]: also forcing `lake_balance` off (Ruling ET,
/// `a193b421`, which made this harness pass the switch to
/// `compute_civilisation` and did not re-record the table) still left 20 of 20
/// rows differing from the previous table; also forcing `rough_routing` off
/// (Ruling ER, `77270a55`) left 9 differing; also forcing the five VA-6 volcano
/// kinds off (`volc.kind_dome`, Ruling DG via `5cfa2997`; `kind_caldera`,
/// `kind_maar`, `kind_supervolcano`, `kind_flood_basalt`, Ruling DJ via
/// `1153bbee`, all three commits after the last re-record, `7877dfa8`) gave the
/// previous table on **20 of 20**. So the move is those three ruled app-default
/// switches, each an owner ruling under `DECISIONS.md` section 7p, which
/// should have re-recorded this table when they landed; nothing unexplained
/// remains. The switches were restored (they lived in a separate worktree).
///
/// RE-RECORDED 2026-11-13 after the follow-up to Ruling EU item 1 that ends a
/// village track only where a connected line carries it to its destination and
/// floors the merged network's usage at the reference's
/// (`cartalith_civ::way_merge`): belief moved on 12 rows and urban on 4
/// (relations 0, roster 0); each moved row says what it was first.
/// RE-RECORDED 2026-11-13 after owner Ruling EV (basin routing on in the app's `params::defaults()`: filled
/// depressions route floor-first, so the harness worlds' rivers and ways moved): relations moved on 20 rows,
/// belief on 20 and urban on 20 (roster 0). With `basin_routing` forced off every row held. Each
/// moved row says what it was first.
/// RE-RECORDED 2026-11-15 after two deliberate generation changes (Ruling BK: why, not just what). `git bisect` over
/// `fcda4d3d..f91f42bd` (release, `--ignored`): the first red commit is `3ae0e658` (the owner's lake runoff share: it
/// moved relations and belief on 2 of 20 rows, 314159/800/6 and /24, and the urban column on those two), and `40747897`
/// (Ruling EX) moved the rest: with `civ.river_front` forced off in `params::defaults()` the relations and belief columns
/// read exactly what they read on `3ae0e658` on 20 of 20 rows, and with it on they moved on 20 of 20; the urban column
/// moved on 20 of 20 either way (EX's switchless changes: `urban_adapter::traced_to_cell`'s half-cell fix and
/// `dry_box_kind`, which change which water the three largest towns' layouts see). Roster 0 of 20 throughout; settlement,
/// pair and town counts unchanged on all 20 rows. **The three towns' building counts fall** (sum over the 20 rows
/// 236 747 on `3ae0e658`, 205 261 with `river_front` off, 173 439 at `f91f42bd`; minimum row 5 812, none zero): the
/// magnitude is not broken down per cause here, it is reported. `0c03534e` (the commit before EX) still reads the
/// `3ae0e658` values. Each moved row says what it was first.
/// RE-RECORDED 2026-11-16 after owner Ruling FF items 5 and 6 (`civ.map_rivers` and `civ.harbour_box`, both on in the
/// app's `params::defaults()`, section 7p). Attributed by forcing each switch off in `params::defaults()` on the build
/// tree (restored): both off, all 20 rows held; `civ.map_rivers` alone (towns sited and roads priced on the map's river
/// network) gave the final relations and urban columns on 20 of 20 and the final belief on 14 of 20; `civ.harbour_box`
/// alone (fewer ports and sea lanes) moved belief only, on 4 rows (404 and 707 at 800 km, 6 and 24 factions). Roster 0
/// of 20. Each moved row says what it was first.
/// RE-RECORDED 2026-11-16 after owner Ruling FI (`civ.port_shore` and `civ.map_crossings`, both on in the app's
/// `params::defaults()`, section 7p). Attributed by forcing each switch in `params::defaults()` on the build tree
/// (restored): both off, all 20 rows held; `civ.port_shore` alone (port towns nudged to the shore) moved 10 rows
/// (relations 8, belief 10, urban 1); `civ.map_crossings` alone (roads priced across every drawn river) moved 20
/// (relations 11, belief 20, urban 19); both: relations 15, belief 20, urban 19. Roster 0 of 20. Each moved row says
/// what it was first.
/// RE-RECORDED 2026-11-16 after owner Ruling FK (`urban_harbour_front` and `civ.port_reach`, both on in the app's
/// `params::defaults()`, section 7p). Attributed by forcing `civ.port_reach` off in `params::defaults()` on the build
/// tree (restored): every pin here and in `g1_baseline` held (11 of 11 ignored tests), so `urban_harbour_front` moves
/// none of them; `civ.port_reach` (port candidates only within about 4 km of the ocean) moved 2 rows, both seed 707 at
/// 800 km (6 factions: belief; 24: relations, belief, urban). Roster 0 of 20. Each moved row says what it was first.
/// RE-RECORDED 2026-11-22 after owner finding F36 (`civ.site_map_terms`, on in the app's `params::defaults()`, section
/// 7p). Attributed by forcing each of this session's two switches off in `params::defaults()` on the build tree
/// (restored): both off, every pin here and in `g1_baseline` held (3 of 3 re-run ignored tests); `civ.sea_lanes` alone
/// (lanes that call at ports and share trunks) moved none; `civ.site_map_terms` alone (confluence and coast terms in
/// the siting ranking) moved 20 of 20 worlds' relations, belief and urban columns. Roster 0 of 20. Each moved row says
/// what it was first.
/// RE-RECORDED 2026-11-22 after owner Ruling GO (`civ.border_friction`, 0.6 in the app's `params::defaults()`, 0 in
/// `WorldParams::defaults`, section 7p; accepted by the owner with the ruling): territory is swept over a terrain friction
/// and its seams snapped to ridges, canyons and rivers, so the relation terms that read the claim grid moved. Attributed
/// by forcing `civ.border_friction` to 0 in `params::defaults()` on the build tree (restored): every pin here and in
/// `g1_baseline` held (12 of 12 ignored tests). With it at 0.6: relations moved on 20 of 20 rows; roster, belief and
/// urban 0 of 20 (no belief or town input here reads the claim grid). Each moved row says what it was first.
/// RE-RECORDED 2026-11-22 (finding F27, `civ.junction_settlements`, on in the app's `params::defaults()`, section 7p).
/// Attributed by forcing it off on the build tree (restored): every pin here held, so F27 alone moved the belief
/// column (the third hash) on 20 of 20 worlds, relations on 3 of 20, and roster and urban on none. Each moved row says
/// what it was.
/// RE-RECORDED 2026-11-23, late: `600a7b65` (2026-11-22, "ice-area streaks") added `cartalith_terrain::orogen::
/// MIN_LATTICE_CELLS` (6 cells), capping the orogen gully lattice, and its commit said "a no-op wherever the grid already
/// resolves the wavelength" but never ran these pins. It is a no-op on the 800 km rows (the 10 stayed green) and not on
/// the 40 075 km rows (104 km cells, a 20 km wavelength: capped). Found by `git bisect` (782d31e8 green, c284465e red).
/// Attributed by setting the constant to 0.0001 on the build tree (restored): all three of this file's and
/// `g1_baseline`'s red tests (`fh_r2_m1_moves_zero_bytes_against_m0`, `g1_0_baseline_columns`,
/// `ea0_ecological_ordering_diagnostic`) held on the old pins. With it at 6: relations, belief and urban moved on 10
/// of 20 rows (every 40 075 km row), the roster on none. Each moved row says what it was.
/// RE-RECORDED 2026-11-28 for owner Ruling IC item 8 (the peak law re-fit for taller default mountains, `peak_auto`, on
/// in the app's `params::defaults()`, section 7p). `generate_world_full` now calls `cartalith_engine::resolve_peak` as
/// `WorldGen::generate_sized` does; before, these worlds stood at `peak_m`'s 4 000 m instead of the derived peak the app
/// gives them, so the pins carried neither F29 / Ruling GQ nor this re-fit. Attributed by forcing `peak_auto` off in
/// `params::defaults()` on the build tree (restored): all 12 ignored tests of this file and `g1_baseline` held on the
/// old pins. With it on: relations, belief and urban moved on 20 of 20 rows, the roster on none; the M2, M3, M5 and M6
/// bars still pass. Each moved row says what it was.
/// RE-RECORDED 2026-11-29 for owner Ruling IE (`peak_earth`: the Earth-summit peak law and the cone cap, on in the
/// app's `params::defaults()`, section 7p). Attributed by forcing `peak_earth` off in `params::defaults()` on the build
/// tree (restored): all 12 ignored tests of this file and `g1_baseline` held on the old pins. With it on: relations
/// moved on 20 of 20 rows, belief on 20, urban on 20, the roster on 0; the M2, M3, M5 and M6 bars still
/// pass. Each moved row says what it was.
/// RE-RECORDED 2026-11-29 for owner Ruling IH (`hypsometry_earth`: land heights toward Earth's hypsometric curve, on in
/// the app's `params::defaults()`, section 7p). Attributed by forcing `hypsometry_earth` off in `params::defaults()` on
/// the build tree (restored): all 12 ignored tests of this file and `g1_baseline` held on the old pins. With it on:
/// relations moved on 20 of 20 rows, belief on 20, urban on 20, the roster on 0; the M2, M3, M5 and M6 bars still pass.
/// Each moved row says what it was.
/// RE-RECORDED 2026-11-29 for owner Ruling II (`hypsometry_ii`: the remap keeps closed basins' depth and softens the belt
/// skirt, on in the app's `params::defaults()`, section 7p) and the cut-end road join (`consolidate_ways`'
/// `join_cut_end`, a merged-road fix with no switch). Attributed on the build tree (restored): with `hypsometry_ii`
/// forced off and the join disabled, all 12 ignored tests of this file and `g1_baseline` held on the old pins; with
/// the join alone, 19 of 20 rows moved here and 18 of 20 in `G1_0`; with both, every row moved from the old pins (the
/// roster on none) and the M2, M3, M5 and M6 bars still pass. Each moved row names its value before Ruling II and,
/// where the join moved it, before the join.
/// RE-RECORDED 2026-11-29 for owner Ruling IJ (`hypsometry_climate`: the climate's sea-level base re-anchored to the
/// remapped land, on in the app's `params::defaults()`, section 7p). Attributed by forcing `hypsometry_climate` off in
/// `params::defaults()` on the build tree (restored): all 12 ignored tests of this file and `g1_baseline` held on the old
/// pins. With it on: relations, belief and urban moved on 20 of 20 rows, the roster on none; the M2, M3, M5 and M6 bars
/// still pass. Each moved row says what it was.
/// RE-RECORDED 2026-11-29 for owner Ruling IL (`hypsometry_il`: the gentler lowland remap, on in the app's
/// `params::defaults()`, which turns Ruling IJ's `hypsometry_climate` off; section 7p). Attributed with `hypsometry_il`
/// forced off and `hypsometry_climate` forced on in `params::defaults()` on the build tree (restored): all 12 ignored
/// tests of this file and `g1_baseline` held on the old pins. With both as shipped: relations, belief and urban moved on
/// 20 of 20 rows, the roster on none; the M2, M3, M5 and M6 bars still pass. Each moved row says what it was.
/// RE-RECORDED 2026-12-01 for owner Ruling IQ (`passes.glacial_ela`: the glacial snowline in metres by latitude;
/// `tect.orogen_gully_irregular`: irregular gullies where the lattice clamp binds; both on in the app's
/// `params::defaults()`, section 7p). Attributed by forcing both off in `params::defaults()` on the build tree
/// (restored): all 12 ignored tests of this file and `g1_baseline` held on the old pins. With both on: 17 of 20 rows
/// moved, the roster on none; the M2, M3, M5 and M6 bars still pass. Each moved row says what it was.
/// RE-RECORDED 2026-12-05 for owner Ruling IU item 1 (`geology_karst`: karst dissolution and permeable runoff;
/// `geology_carve`: rock-dependent valley width; both on in the app's `params::defaults()` with the processes off,
/// section 7p). Attributed on `565b83b4` with both off in `params::defaults()` (the tree before the switch): all 12
/// ignored tests of this file and `g1_baseline` held on the old pins. With both on: relations, belief and urban moved
/// on 20 of 20 rows, the roster on none; the M2, M3, M5 and M6 bars still pass. Each moved row says what it was.
/// RE-RECORDED 2026-12-05 for owner Ruling IU item 4 (`volc.cinder_floor_cull`: a scoria cone whose 2.5-cell floor is
/// over 5 km on the ground is not stamped, on in the app's `params::defaults()`, section 7p; these worlds' grids are
/// coarse enough to bind it at every width). Attributed on the tree after Ruling IU item 1 (`7b091d22`) by forcing it
/// off in `params::defaults()` (restored): all 12 ignored tests of this file and `g1_baseline` held on the old pins.
/// With it on: relations, belief and urban moved on 20 of 20 rows, the roster on none; the M2, M3, M5 and M6 bars still
/// pass. Each moved row says what each moved column was.
/// RE-RECORDED 2026-12-07 for owner Ruling JN (`lake_inflow_fill`: a lake-balance pool that does not spill holds every
/// cell its inflow pays for, at `RUNOFF_SHARE_FILL`; on in the app's `params::defaults()`, section 7p). Attributed on the
/// tree rebased onto `cff5c36e` by forcing it off in `params::defaults()` (restored, hash checked): 11 of the 12 ignored
/// tests of this file and `g1_baseline` held on the old pins; the twelfth, this table's, failed on one row only, 12345 /
/// 800 / 24's belief column, which reads the same value with the switch on and off and on `cff5c36e` without this change
/// (red on main before it; bisected 2026-12-08 to `49b7e025`, see the row's comment). With the switch on:
/// relations moved on 7 of 20 rows, the roster, belief and urban on none (beside that one belief row); the M2, M3, M5 and
/// M6 bars still pass. Each moved row says what it was.
/// RE-RECORDED 2026-12-14 for owner Ruling KI (`hypsometry_ki`: Ruling IL's kept share of each unprotected cell's
/// height lifts it at most about `KI_LIFT_CAP_M` (575 m) above the remap, so the uplands no longer climb into the
/// frost line; on in the app's `params::defaults()`, section 7p). Attributed on the tree rebased onto `b1d3a714` by
/// forcing it off in `params::defaults()` (restored): all 7 ignored tests of this file held on the old pins, and
/// `g1_baseline`'s two reds there are the Volcano leftovers' (`757efd92`; see `G1_0`). With it on: relations,
/// belief and urban moved on 20, 20 and 20 of 20 rows, the roster on none; the M2, M3, M5 and M6 bars
/// still pass. Each moved row says what it was.
/// RE-RECORDED 2026-12-22 for owner Ruling LC item 35 (lava domes at most 300 m high, `volcano_kinds::DOME_H_M`, a fix with no
/// switch). Attributed by taking the cap out on the build tree (restored): all 12 ignored tests of this file and
/// `g1_baseline` held on the old pins. With it: 11 of 20 rows moved, the roster on none; the M2, M3, M5 and M6 bars still
/// pass. Each moved row says what it was.
/// RE-RECORDED 2026-12-22 for the seam fixes (RX-07 and RX-08, Ruling LC item 32) and the maths calls (FX-10b/c, item 37), no
/// switch. Attributed on trees with neither, with the seam fixes alone and with both. Neither: every pin here held. The seam fixes alone
/// move relations on 3 and belief on 2 planet rows (a few border cells, one town's people); the maths moves belief on 13 more, by at
/// most 4e-16 of a share (`trade::deliverable`'s `js_pow`). Roster and urban on none; the M2, M3, M5 and M6 bars still pass.
/// RE-RECORDED 2026-12-23 for R1.5 SW-1: the causal order with the river depth of LC-31 (`gen.causal_tail`), crater ages (`crater.own_age`)
/// and volcano ageing (`volc.age_weathering`) on in the app (Ruling LC items 31, 34, 35, 38 and 41). With all three forced off in
/// `params::defaults()` every pin here held. On: relations, belief and urban moved on 20 of 20 rows, the roster on none. Alone, the causal
/// order moves 20, 20 and 20, crater ages 13, 10 and 6, volcano ages 16, 18 and 13. The M2, M3, M5 and M6 bars still pass. Each moved row
/// says what it was.
/// RE-RECORDED 2026-12-23 for R1.5 LC-32 and OG-11: a planet's land fits at the date line (`gen.seam_fit`) and a region's largest sea is open
/// (`gen.largest_sea_open`), both on in the app (Ruling LC items 32, 43 and 44). With both forced off in `params::defaults()`, or `gen.seam_fit`
/// alone, every pin here held. On: relations, belief and urban moved on the 10 planet rows; no 800 km row moved. The bars still pass.
/// RE-RECORDED 2026-12-23 for R1.5 SW-2: the continents' sediments (`gen.geology_cover`), the beds a rebound lifts (`gen.rebound_lifts_beds`), calderas below
/// the sea (`gen.collapse_below_sea`) and towns on the world's own rock (`civ.rock_column`), on in the app (Ruling LC items 51, 53 and 54). With all four forced
/// off in `params::defaults()` every pin here held. On: relations, belief and urban moved on 20 of 20 rows, the roster on none. The bars still pass.
/// RE-RECORDED 2026-12-27 for R1.5 C-7: the volcanoes under 10 000 years stand on what the ice left (`volc.young_after_ice`), on in the app (Ruling LC
/// item 60). On the same tree with it off every pin here held. On: relations moved on 12 of 20 rows, belief on 14, urban on 8, the roster on none. The six rows
/// that stand still are the three worlds with no such volcano (`refactor-r1.5-c7-on-2026-12-27/census.txt`). The bars still pass.
/// RE-RECORDED 2026-12-27 for the volcano and sea switch-on of R1.5 (C-11, C-12, C-13 and the lava's course: `volc.height_limit`, `volc.lava_course`, `civ.crater_keep_out`, `gen.sea_floor_earth`;
/// owner Ruling LC items 67 to 71). On the same tree with all four off every pin here held. On: relations moved on 9 of 20 rows, belief on 10, urban on 5, the
/// roster on none. The bars still pass.
/// RE-RECORDED 2026-12-28 for the mend of the living craters (`cartalith_terrain::volcano_piles`, *Craters*, and the drying step), which only acts with `volc.height_limit`: relations
/// moved on 2 of 20 rows, belief on 3, urban on 0, the roster on none. The bars still pass.
pub(super) const AT_CURRENT: [Row; 20] = [
    (12345, 800, 6, 0x12ad5407c90b2d2f, 0x65ff21bdcf05da31, 0xe499a54084ab1a36, 0x677e23a1447dc49d), // relations was 0xc33cd533e3136a09, belief was 0x4bb104576d90ed18, urban was 0xd24428d4c8d86d34 before the volcano and sea switch-on (2026-12-27); relations was 0xd105b3d7cf3467d3, belief was 0x58f38fb1e924d03b, urban was 0x669ebbdded57d0a2 before R1.5 SW-2 (2026-12-23); relations was 0xed98328dda0800d5, belief was 0x54a4379f122ee67f, urban was 0xc12737b35509ae32 before R1.5 SW-1 (2026-12-23); belief was 0xdb9c8928c653916a before the maths calls (FX-10b/c, Ruling LC item 37, 2026-12-22); relations was 0xa4dcb7a50c61ec87 before the dome cap (Ruling LC item 35, 2026-12-22); relations was 0xdc4922a012deb534, belief was 0x9f7ba6913d45236b, urban was 0x4325c141f8d779ea before Ruling KI (`hypsometry_ki`, 2026-12-14); relations was 0xcd94e4fec63b55c5, belief was 0x7952c0cd706b0fb3, urban was 0xc235d2f8ce715930 before Ruling IU item 4 (`volc.cinder_floor_cull`, 2026-12-05); relations/belief/urban were 0x1d4fdafca24b4cbd/0x6d3774ede4f8eb95/0xcbbb02d5074c4fbf before Ruling IU item 1 (`geology_karst`, `geology_carve`, 2026-12-05); relations/belief/urban were 0xfb1b2196ffe83b26/0xab55adc310fc53fb/0xb231fad39020793f before Ruling IQ (`passes.glacial_ela`, `tect.orogen_gully_irregular`, 2026-12-01); relations/belief/urban were 0x64ca1f96ea2bc647/0x45b96bc2162bda58/0x3a4ec481399b451f before Ruling IL (`hypsometry_il`, 2026-11-29); relations/belief/urban were 0xa5098930e13fe055/0x2a6280bb2b6a9d82/0xdbfa478b7f313744 before Ruling IJ (`hypsometry_climate`, 2026-11-29); relations/belief/urban were 0x8dfde5ce6058d81f/0xdb893ee9ec67cb69/0xdcb59a8961a7bfda before Ruling II (`hypsometry_ii`, 2026-11-29); relations/belief/urban were 0xd83e2de13910b131/0x7450022733c81f3b/0x58cd5d601ee6af53 before Ruling IH (`hypsometry_earth`, 2026-11-29); relations/belief/urban were 0x571191b5e2580f28/0x6abb437662eb8957/0x65b2eaeabed6efcb before Ruling IE (`peak_earth`, 2026-11-29); relations/belief/urban were 0x4fc6d5bc07f61d01/0x1316e563b05ad9fb/0xb30afb4c1451f070 before Ruling IC item 8 (the harness resolving the peak, `peak_auto`, 2026-11-28); belief was 0xa57ca338b6eea551 before finding F27's `civ.junction_settlements` (2026-11-22); relations was 0x0ca80beb6c81dba0 before Ruling GO's `civ.border_friction` (2026-11-22); relations was 0x91f8fd1c2eaa7425 belief was 0x58ee29ddecd3da90 urban was 0x7135396fcc06b4fc before finding F36's `civ.site_map_terms` (2026-11-22); relations/belief/urban were 0x036b54f5e78de2b1/0xc7eff9aacda4ceb3/0xe4700f0ff57aa987 (before Ruling FI, 2026-11-16); relations/belief/urban were 0xfde7966bf9d07b6b/0xf386c9ec6f83feee/0xa596401656a72a64 (before Ruling FF items 5 and 6, 2026-11-16); relations/belief/urban were 0xe72372d92cb096fd/0xe3baa93e4e2379ad/0xa88cdfb7dad99d17 (before Ruling EX, 2026-11-15); then 0x41fe6c0bfbdd7971/0xe9288bd9cf0f0127/0xd93987934ac6abcf (before Ruling EV's basin routing); 28 settlements, 15 pairs, 3 towns, 6012 buildings (were 28, 15, 3, 12231); relations/belief/urban were 0x41fe6c0bfbdd7971/0x35f5f48c46e3e318/0x64e985d28ab9ad76 with `civ.merge_ways` off on 8f1740ef (before Ruling EU item 1), and 0x0556450638388112/0x46ed5b83c264c3b7/0x128b9c87b665e0a4 (28 settlements, 15 pairs, 3 towns, 13142 buildings) in the table before that, moved by an earlier ruling (not bisected); was (12345, 800, 6, 0x12ad5407c90b2d2f, 0x5c2004de10c6265f, 0x6ef29e9bcdae1ca9, 0xbcb3da126476c843) at 0801fbce; urban was 0xbcb3da126476c843 before Ruling CY's rite switch-on; relations/belief were 0x0d1a231ae44944af/0xc2bf20dd2d1c1a07 before Ruling CX item 4; relations/belief/urban were 0x0d1a231ae44944af/0xebec72f720a760e8/0xfd7bfb7ce66a5c4b before Ruling DB item 3 and Ruling DE
    (12345, 800, 24, 0x83fc2cde5ba874d6, 0x3f03d12feac52095, 0x416ab51e4f938823, 0x21d7a91569b49e83), // relations was 0x8287a893beb88e4a, belief was 0x081120e02f91fcc5, urban was 0xbc61607a3822197f before the volcano and sea switch-on (2026-12-27); relations was 0x1ff5a73de003a481, belief was 0x4dc6e52c704fb00d, urban was 0x7980210a47d3be93 before R1.5 SW-2 (2026-12-23); relations was 0x3def669feb05fa45, belief was 0xa96b0b3940f30217, urban was 0x3b88c350567e4c2c before R1.5 SW-1 (2026-12-23); belief was 0x699d0dfdbb9edec9 before the maths calls (FX-10b/c, Ruling LC item 37, 2026-12-22); relations was 0xa740099976316ce9, belief was 0x9e8f426c72fc43b9, urban was 0xac04f38d56b1adc8 before Ruling KI (`hypsometry_ki`, 2026-12-14); belief was 0x51c29ec2b1bb600f before `49b7e025` (2026-12-06, found by `git bisect` 2026-12-08 over `f501566b..cff5c36e`: the parent `5b7ef523` reproduces it, `49b7e025` moves it; `consolidate_ways` now puts a network node on the busier trunk that drew its cell, `pin_node_onto_trunk`, which inserts the pin as a vertex and grows that way's km by the detour; the belief run reads the world's trade flows over the road network, and this world has such a node (the path from the longer way to the changed flows was not traced further; the bisect is the evidence); merged-road pipeline, no section 7p switch, owner Ruling EU item 1; an intended road fix whose commit did not re-record this pin; the other 19 rows are unmoved by it); relations was 0x0d5e17e0f642fd18, belief was 0xa2f1c3639f24bf16 before Ruling IU item 4 (`volc.cinder_floor_cull`, 2026-12-05); relations/belief/urban were 0x3990e49a01c36fb4/0x8a4dae9683e2e81a/0x2df28cbee8f0c98b before Ruling IU item 1 (`geology_karst`, `geology_carve`, 2026-12-05); relations/belief/urban were 0x21c4a62f9eee704a/0xfd7bb24c960f3fe2/0xc7d30818066ed863 before Ruling IQ (`passes.glacial_ela`, `tect.orogen_gully_irregular`, 2026-12-01); relations/belief/urban were 0x027e9073ebefc997/0xe23c2412e50c334c/0x58de2da66e9efe89 before Ruling IL (`hypsometry_il`, 2026-11-29); relations/belief/urban were 0x8e848e9c5e42fb97/0x423877767bcabc45/0x11e3f83f4f86e45d before Ruling IJ (`hypsometry_climate`, 2026-11-29); relations/belief/urban were 0xfb6093e597740597/0x963373a34e6d45c5/0xc095f750655ce6e7 before Ruling II (`hypsometry_ii`, 2026-11-29); belief was 0x4f6d4ae8e418b99b before the cut-end road join (`join_cut_end`, 2026-11-29); relations/belief/urban were 0x396397690de87abc/0x1ff9bb5fa1764bbc/0x86ba5a483509ebab before Ruling IH (`hypsometry_earth`, 2026-11-29); relations/belief/urban were 0xe18b8fec84ae45af/0xd5dcc8c75c084fb4/0x425599f1d16c7fe4 before Ruling IE (`peak_earth`, 2026-11-29); relations/belief/urban were 0x65f451f4b612bee7/0xe7c27791f1882239/0x8168dcf72dbbd5be before Ruling IC item 8 (the harness resolving the peak, `peak_auto`, 2026-11-28); belief was 0xbaf71c0d7cc10e15 before finding F27's `civ.junction_settlements` (2026-11-22); relations was 0x95508ef693a9d7e7 before Ruling GO's `civ.border_friction` (2026-11-22); relations was 0x9e0dd1c04ab2ed4a belief was 0x1daa31fd59b6e0c4 urban was 0x0e36c2cf36124d15 before finding F36's `civ.site_map_terms` (2026-11-22); relations/belief/urban were 0x771419b8346639d2/0x18da5bdd2634669f/0xedf3e2b669e13401 (before Ruling FI, 2026-11-16); relations/belief/urban were 0x91a5794e54a9f8d6/0xc49d785a1c5249dc/0xfd259f813836169d (before Ruling FF items 5 and 6, 2026-11-16); relations/belief/urban were 0x3786c3ff582119df/0x3853498f40dc0c03/0xc2f45bf50413dee1 (before Ruling EX, 2026-11-15); then 0x78d22ffd7d22c28d/0xc2f5d4ec639b9211/0x3aef5ba1cf8a6a4d (before Ruling EV's basin routing); 28 settlements, 276 pairs, 3 towns, 9371 buildings (were 28, 276, 3, 14734); relations/belief/urban were 0x78d22ffd7d22c28d/0xfb128ed8b04145ac/0x32940ea8782c97da with `civ.merge_ways` off on 8f1740ef (before Ruling EU item 1), and 0xe7be8e7ab0ea9a4a/0x4a9ac3531a2b1e71/0x06a9e2e3eec7eae2 (28 settlements, 276 pairs, 3 towns, 14234 buildings) in the table before that, moved by an earlier ruling (not bisected); was (12345, 800, 24, 0x83fc2cde5ba874d6, 0x60b724792206c53b, 0xda772cea5a60f87b, 0xbbe3a8e71eb7a26c) at 0801fbce; urban was 0xbbe3a8e71eb7a26c before Ruling CY's rite switch-on; relations/belief were 0x3b274aea47b357fc/0x4273ed93cbb870b9 before Ruling CX item 4; relations/belief/urban were 0x4e02807c519c4bb9/0xd30c1bb2d9e9b400/0xc1976b0e8f11e87d before Ruling DB item 3 and Ruling DE
    (12345, 40075, 6, 0x12ad5407c90b2d2f, 0xf31d9fd1bee18450, 0x71fa0e129be76064, 0xeded201ed5780fba), // belief was 0x35076198b666d5f1 before the volcano and sea switch-on (2026-12-27); belief was 0x01667a1f7416be32 before R1.5 C-7 (2026-12-27); relations was 0x6c633915d48992e7, belief was 0xfb786187d70c2fd5, urban was 0x0f17e3d2acfed747 before R1.5 SW-2 (2026-12-23); relations was 0x2032d4854424e35b, belief was 0xef336e959af32150, urban was 0x37a7222deb00de7e before R1.5 LC-32 and OG-11 (2026-12-23); relations was 0x4a82be598f685445, belief was 0xb14895df1916d3c0, urban was 0xc63a6ccb775be1f3 before R1.5 SW-1 (2026-12-23); relations was 0x2504fd5e5c087f1e before the seam fix (RX-07 and RX-08, Ruling LC item 32, 2026-12-22); belief was 0xdaacf43f6dfba335 before the maths calls (FX-10b/c, Ruling LC item 37, 2026-12-22); relations was 0xb2a28cbb34b7044d, belief was 0xb34c23c0b8ee70ef, urban was 0xeb792588c3f9bd6c before Ruling KI (`hypsometry_ki`, 2026-12-14); relations was 0x73be16308e7607a4, belief was 0x64f2605f6a182416 before Ruling IU item 4 (`volc.cinder_floor_cull`, 2026-12-05); relations/belief/urban were 0xcaaf042291b34202/0x50e3de66b8c0d3ac/0xbf649ed705e00cd9 before Ruling IU item 1 (`geology_karst`, `geology_carve`, 2026-12-05); relations/belief/urban were 0x9180b8bc20f51fad/0x68f84a1c70a080a8/0xd1e5a9a235df4bfd before Ruling IQ (`passes.glacial_ela`, `tect.orogen_gully_irregular`, 2026-12-01); relations/belief/urban were 0x0f8291d3d76ed449/0x6890978ade914739/0xaa81daf570825ed8 before Ruling IL (`hypsometry_il`, 2026-11-29); relations/belief/urban were 0xc7b08ff3d9b25687/0xe633bfdadd05f6ce/0x50233071d0101fda before Ruling IJ (`hypsometry_climate`, 2026-11-29); relations/belief/urban were 0xd0b8bc0203010b28/0xff415b07136d3d7c/0xb4a5bee4597cedfa before Ruling II (`hypsometry_ii`, 2026-11-29); belief was 0x233a7877a47dd11e before the cut-end road join (`join_cut_end`, 2026-11-29); relations/belief/urban were 0xe17f9a45ec4b4a70/0xd2252944cdc16212/0x8ec156ead50dd66e before Ruling IH (`hypsometry_earth`, 2026-11-29); relations/belief/urban were 0x3acba5ced2da1dbc/0xd6c4abd62173cb7d/0x4af013a39e4a5dc9 before Ruling IE (`peak_earth`, 2026-11-29); relations/belief/urban were 0xafc37bb98cc4bef6/0x15c35cba2f00e235/0x0de46dbbed9892e7 before Ruling IC item 8 (the harness resolving the peak, `peak_auto`, 2026-11-28); relations was 0x308d3c70d9014b23 belief was 0x8fa2feee17ddbd94 before finding F27's `civ.junction_settlements` (2026-11-22); relations was 0x265850bfde4abf94 before Ruling GO's `civ.border_friction` (2026-11-22); relations was 0x8c981b76689c11e4 belief was 0x56d7250206b54501 urban was 0xf8726cc57cb321ea before finding F36's `civ.site_map_terms` (2026-11-22); belief was 0x393fe4e1075fea9f (before Ruling FI, 2026-11-16); relations/belief/urban were 0xdb17e1fff290842f/0x32a9acdec72bca86/0xb7f01633266f87cd (before Ruling FF items 5 and 6, 2026-11-16); relations/belief/urban were 0x53b6536120b7ca14/0xc10423af39f6fe3a/0x052f7b353f184c53 (before Ruling EX, 2026-11-15); then 0x4a2b96ac53467067/0xbec710cd64d59c9c/0x3ab22ee2817d1b43 (before Ruling EV's basin routing); 22 settlements, 15 pairs, 3 towns, 8470 buildings (were 22, 15, 3, 11535); belief was 0x914db5aa0e28c235, urban was 0x4e2c2c7f9ecaf4bb before the 2026-11-13 follow-up (track join to the same destination, usage floor); relations/belief/urban were 0x4a2b96ac53467067/0x37e2e71594c8b1a7/0xa4b6a1cfb3b04d69 with `civ.merge_ways` off on 8f1740ef (before Ruling EU item 1), and 0x09d16d83d091e074/0xf8a7ee285e12f28f/0x6a59828329c7e61d (22 settlements, 15 pairs, 3 towns, 12319 buildings) in the table before that, moved by an earlier ruling (not bisected); urban was 0xc472ed74011cea76 before Ruling CY's rite switch-on; relations/belief were 0x95c289cde0c804f7/0x4e5ec3cf050eed16 before Ruling CX item 4; relations/belief/urban were 0x95c289cde0c804f7/0x718ec2e4009a0414/0xd68ac4500da544cc before Ruling DB item 3 and Ruling DE; relations was 0x18c6a66f1096bb6b before Small rows 600a7b65's orogen `MIN_LATTICE_CELLS` cap (2026-11-22); belief was 0x7ea1ff060ee49763 before Small rows 600a7b65's orogen `MIN_LATTICE_CELLS` cap (2026-11-22); urban was 0x370931b36806679f before Small rows 600a7b65's orogen `MIN_LATTICE_CELLS` cap (2026-11-22)
    (12345, 40075, 24, 0x83fc2cde5ba874d6, 0x0730414b16dbd075, 0x3aeb7d003cdcfc5e, 0x8e44bb0314616b5a), // relations was 0xf8f6bc264d46086c, belief was 0x383b84bb4eeea3cf, urban was 0xd8e4aad79f08c84c before the volcano and sea switch-on (2026-12-27); relations was 0x3d88868c5106c94f, belief was 0x32d2d9e89c5a28ca before R1.5 C-7 (2026-12-27); relations was 0xbdab5798c42ee146, belief was 0x9ea761a6d77d8051, urban was 0x87c220a46175d13d before R1.5 SW-2 (2026-12-23); relations was 0x6c7e51f1e551c734, belief was 0xa25c46a8c92806a5, urban was 0x7183d7d84a99e7b1 before R1.5 LC-32 and OG-11 (2026-12-23); relations was 0x0caa44d3cfded048, belief was 0x112376064642efe9, urban was 0x57854ae52f02a7ef before R1.5 SW-1 (2026-12-23); belief was 0x4518f1be2f2354c4 before the maths calls (FX-10b/c, Ruling LC item 37, 2026-12-22); relations was 0xa65f74015314d29c before the dome cap (Ruling LC item 35, 2026-12-22); relations was 0x6ec0ec3ba22bab2f, belief was 0x354d73c49e9e83f9, urban was 0x38d4f683a52b8b79 before Ruling KI (`hypsometry_ki`, 2026-12-14); relations was 0xd7777e2d12d385ab before Ruling IU item 4 (`volc.cinder_floor_cull`, 2026-12-05); relations/belief/urban were 0xdbc66a832d536caa/0xa55a9e4e4e171954/0x3c18cf5c150f51ff before Ruling IU item 1 (`geology_karst`, `geology_carve`, 2026-12-05); relations/belief/urban were 0x4bdda2e74a665167/0xb4e3b271fb59dbca/0x7e0fea10c9ccda39 before Ruling IQ (`passes.glacial_ela`, `tect.orogen_gully_irregular`, 2026-12-01); relations/belief/urban were 0xc576a72928d58a4b/0x99726b65f1d17dc0/0x3cff86b5ed04dee5 before Ruling IL (`hypsometry_il`, 2026-11-29); relations/belief/urban were 0xadd057759818665e/0x2c7b2651bfc7056e/0x40cbfc25744c0324 before Ruling IJ (`hypsometry_climate`, 2026-11-29); relations/belief/urban were 0xfd20102b7e306d39/0x544817c19d3edf0e/0x257a6c48849ff8ad before Ruling II (`hypsometry_ii`, 2026-11-29); belief was 0xa71e4a92bd860cfe before the cut-end road join (`join_cut_end`, 2026-11-29); relations/belief/urban were 0x37e9b6230934ee58/0xef6024fb20e65121/0x82152ba5554033b7 before Ruling IH (`hypsometry_earth`, 2026-11-29); relations/belief/urban were 0x00bb9ad9fec76032/0xcb6e6ac38f34f79b/0x69ea9b83c765a3af before Ruling IE (`peak_earth`, 2026-11-29); relations/belief/urban were 0x2f65f6b729205002/0xa29c8bf06b260861/0xf39b06dc873e40ee before Ruling IC item 8 (the harness resolving the peak, `peak_auto`, 2026-11-28); relations was 0x970bef3962d67cea belief was 0xee67e30dc45509a1 before finding F27's `civ.junction_settlements` (2026-11-22); relations was 0x98945a565afbb206 before Ruling GO's `civ.border_friction` (2026-11-22); relations was 0xc98284d5ef691eeb belief was 0x3d42396444ce245a urban was 0x006f5e9c5f5882ef before finding F36's `civ.site_map_terms` (2026-11-22); relations/belief/urban were 0x33fe641eb4c1b7e2/0x4c2e98337ced49c6/0xd48ce851fd2eb21c (before Ruling FI, 2026-11-16); relations/belief/urban were 0x99efc3b91c9875a8/0x906bbe54bdb18370/0xcfeb443db5508676 (before Ruling FF items 5 and 6, 2026-11-16); relations/belief/urban were 0xcce3c8be255beaf7/0xba4a942af37d88c3/0x48ada3d1f1f326f7 (before Ruling EX, 2026-11-15); then 0xd3e38bedcfc4a7bd/0x617822dbc9ce0a0f/0xf7810297ce779042 (before Ruling EV's basin routing); 22 settlements, 276 pairs, 3 towns, 9121 buildings (were 22, 276, 3, 11453); relations/belief/urban were 0xd3e38bedcfc4a7bd/0x3dd7bd3f4cd891bc/0x9f84cae438b35d02 with `civ.merge_ways` off on 8f1740ef (before Ruling EU item 1), and 0x9908f9a617dfcc99/0xbe2c7efce168d8a4/0x566ef3fdedee73ab (22 settlements, 276 pairs, 3 towns, 12290 buildings) in the table before that, moved by an earlier ruling (not bisected); was (12345, 40075, 24, 0x83fc2cde5ba874d6, 0x7d6ea6524e9aa563, 0xf6f43dba29d80ac0, 0xc224165ac8ab2daa) at 0801fbce; urban was 0xc224165ac8ab2daa before Ruling CY's rite switch-on; relations/belief were 0x7d6ea6524e9aa563/0xb95e53a1e3bf5400 before Ruling CX item 4; relations/belief/urban were 0xf2b266e1a38b4043/0x0dc971fc84218e6c/0xde9ae7219cc3f6b6 before Ruling DB item 3 and Ruling DE; relations was 0x7675307c01fc1be7 before Small rows 600a7b65's orogen `MIN_LATTICE_CELLS` cap (2026-11-22); belief was 0x14a5a1be07f0c917 before Small rows 600a7b65's orogen `MIN_LATTICE_CELLS` cap (2026-11-22); urban was 0x72aa5517137921b4 before Small rows 600a7b65's orogen `MIN_LATTICE_CELLS` cap (2026-11-22)
    (314159, 800, 6, 0x12ad5407c90b2d2f, 0xb04076cbec787a8b, 0x96b137a96efbf93e, 0xb48904ddb42f0f08), // relations was 0x4fc86c0fab98a688, belief was 0xbacdb279e15f6676 before the volcano and sea switch-on (2026-12-27); relations was 0x837fb4300948aaf6, belief was 0xb24eb09b473b7b67, urban was 0xe60eb8d784580bed before R1.5 C-7 (2026-12-27); relations was 0x363628c178682d49, belief was 0x5610dde418f7c351, urban was 0x1535f22c1f4e6213 before R1.5 SW-2 (2026-12-23); relations was 0x370f7d92f4395d68, belief was 0x645eaa093c820599, urban was 0x9db442163432ce03 before R1.5 SW-1 (2026-12-23); belief was 0x199c9ae1b8b0d0b3 before the maths calls (FX-10b/c, Ruling LC item 37, 2026-12-22); relations was 0xcb018f31d0b5b698 before the dome cap (Ruling LC item 35, 2026-12-22); relations was 0xba82db7cf7ffe10e, belief was 0x6e63fd1806b0e1f7, urban was 0x10411aec6f10e764 before Ruling KI (`hypsometry_ki`, 2026-12-14); relations was 0x55a8c956eaf6404f before Ruling JN (`lake_inflow_fill`, 2026-12-07); relations was 0xf5fbfb172a8e4cce, belief was 0x298bff7c89a145b5, urban was 0x7ddcf19384e2aab7 before Ruling IU item 4 (`volc.cinder_floor_cull`, 2026-12-05); relations/belief/urban were 0x36c7cca0576e2d14/0xbf836e61623d633d/0xd83a5f382a1b5011 before Ruling IU item 1 (`geology_karst`, `geology_carve`, 2026-12-05); relations/belief/urban were 0xd8fe59534b624ed1/0x702ed46cf5a5bc4e/0x6c669d165406fa57 before Ruling IL (`hypsometry_il`, 2026-11-29); relations/belief/urban were 0xb73899886e82f8a6/0xebf77663d6908fd1/0x9c3f0c870db21f5c before Ruling IJ (`hypsometry_climate`, 2026-11-29); relations/belief/urban were 0xe12deeb7ab07b22a/0x4b3c3128ba1e00be/0x7f64df65c448c84f before Ruling II (`hypsometry_ii`, 2026-11-29); belief was 0x8c8356fbf5536fb9 before the cut-end road join (`join_cut_end`, 2026-11-29); relations/belief/urban were 0x96e896650ff99910/0x4b0249ae0bf3392c/0xcaf24cad2a451b3a before Ruling IH (`hypsometry_earth`, 2026-11-29); relations/belief/urban were 0x5d63568d7779b411/0xf6492f41eae8d275/0x05c149267ed34920 before Ruling IE (`peak_earth`, 2026-11-29); relations/belief/urban were 0x98b2e85cdc9374e8/0xce56d516110e8b4b/0x7dee7c7d4a8fa168 before Ruling IC item 8 (the harness resolving the peak, `peak_auto`, 2026-11-28); belief was 0x185b3e73f61d8df5 before finding F27's `civ.junction_settlements` (2026-11-22); relations was 0x94ab3d2c4c488c34 before Ruling GO's `civ.border_friction` (2026-11-22); relations was 0x1031273e4154d24e belief was 0x1fd0a3edda4e26ef urban was 0x32a64692948c177f before finding F36's `civ.site_map_terms` (2026-11-22); relations/belief/urban were 0x91f75e3d47e27077/0x2ae9c4bf2a3ced4f/0x4c585c9e7bbc2c17 (before Ruling FI, 2026-11-16); relations/belief/urban were 0x9fc79a24ce6417d7/0x00b1e4509c0537dc/0x8d15dd5b8496e8d4 (before Ruling FF items 5 and 6, 2026-11-16); relations/belief/urban were 0x505383d0d089d2bf/0xc9ec286a70af83a5/0x3eb2efe252d50738 (before Ruling EX, 2026-11-15); then 0x5a4327a13dd58797/0x5722da9dbce4e1d2/0xa5df6984a4a64224 (before Ruling EV's basin routing); 28 settlements, 15 pairs, 3 towns, 10173 buildings (were 28, 15, 3, 11954); belief was 0x2b2d008877314c7b before the 2026-11-13 follow-up (track join to the same destination, usage floor); relations/belief/urban were 0x5a4327a13dd58797/0xc4f4f4f31ca3475b/0xa5df6984a4a64224 with `civ.merge_ways` off on 8f1740ef (before Ruling EU item 1), and 0xa11c157db88d360f/0x27607142cf9d72b3/0xc155af172ef7e109 (28 settlements, 15 pairs, 3 towns, 13509 buildings) in the table before that, moved by an earlier ruling (not bisected); was (314159, 800, 6, 0x12ad5407c90b2d2f, 0xf0e680f532a2af86, 0xc8665b1a229e8bf0, 0xd7cadf5474989e2d) at 0801fbce; urban was 0x53aa8c9f1be57867 before Ruling CY's rite switch-on; relations/belief were 0x2a1a393c17267114/0x60694227da60a6e4 before Ruling CX item 4; relations/belief/urban were 0x2a1a393c17267114/0x6245c5984dc80257/0x081a049d34370c5f before Ruling CX item 6; relations/belief/urban were 0x5fd57fba2fc798b6/0x87d409acab2f4c1c/0x058a165d1e746dc7 before Ruling DB item 3 and Ruling DE
    (314159, 800, 24, 0x83fc2cde5ba874d6, 0xd242b3339a9ca928, 0x93e652082ad42af7, 0x55cef145a73b057e), // relations was 0xf52e83d1b4847dfa, belief was 0xc8d4e77a75eb86e7 before the volcano and sea switch-on (2026-12-27); relations was 0x082c8218bd20956a, belief was 0xb55132f684651311, urban was 0xee907d0f6ecdb91e before R1.5 C-7 (2026-12-27); relations was 0x54311990d5e6fabe, belief was 0x55941d5406dd835a, urban was 0x2a1b72ebde3d1165 before R1.5 SW-2 (2026-12-23); relations was 0x75abe12ded0105b5, belief was 0xa0350859b2aaebe5, urban was 0x38ae975bae58b207 before R1.5 SW-1 (2026-12-23); belief was 0x53d286243130f0d3 before the maths calls (FX-10b/c, Ruling LC item 37, 2026-12-22); relations was 0xde2854bc7dec4da1 before the dome cap (Ruling LC item 35, 2026-12-22); relations was 0xd0fce95ae4c16cf2, belief was 0xa8bf951e0e5cbd47, urban was 0x811c3dfe7b3c57f5 before Ruling KI (`hypsometry_ki`, 2026-12-14); relations was 0x112c211b70b52ff1 before Ruling JN (`lake_inflow_fill`, 2026-12-07); relations was 0xa25b05d3a7ade9d1, belief was 0x940b7c5ef06bc0b6, urban was 0x8865764e64c08a05 before Ruling IU item 4 (`volc.cinder_floor_cull`, 2026-12-05); relations/belief/urban were 0x9016cdb5dc7f7bc9/0x21edd0f120b3b0c3/0x0fdbb53729054e7a before Ruling IU item 1 (`geology_karst`, `geology_carve`, 2026-12-05); belief was 0x1dc026eeb244876c before Ruling IQ (`passes.glacial_ela`, `tect.orogen_gully_irregular`, 2026-12-01); relations/belief/urban were 0x5677185cf2936421/0xd35ba75cde2861dd/0x9c44d30e3c0ccaf2 before Ruling IL (`hypsometry_il`, 2026-11-29); relations/belief/urban were 0xdfdf857b05e7740d/0x1e8d7ee8ec0f61e0/0x0d65acdd997b8a89 before Ruling IJ (`hypsometry_climate`, 2026-11-29); relations/belief/urban were 0xcd9a068b311b5a73/0x9acbd9d7882d3e6c/0xea6b74c049d5cfe2 before Ruling II (`hypsometry_ii`, 2026-11-29); belief was 0x2778737050ea33ee before the cut-end road join (`join_cut_end`, 2026-11-29); relations/belief/urban were 0x451a4f99057762d6/0x01e82823844a5a29/0x42848fe2c5d37679 before Ruling IH (`hypsometry_earth`, 2026-11-29); relations/belief/urban were 0xffd56d0f64a7720a/0x83293515cbc3d962/0x61f6b28e388f58ec before Ruling IE (`peak_earth`, 2026-11-29); relations/belief/urban were 0xb36c05efe4ab64e8/0xbe943ae1c99e804e/0xa9852c4d50c5f60d before Ruling IC item 8 (the harness resolving the peak, `peak_auto`, 2026-11-28); belief was 0xa26291a4e7d1235f before finding F27's `civ.junction_settlements` (2026-11-22); relations was 0x86502fd1d49a1df9 before Ruling GO's `civ.border_friction` (2026-11-22); relations was 0x39e8a097c771b33d belief was 0x931dc7f1da9d6a48 urban was 0x0fc5726010631cae before finding F36's `civ.site_map_terms` (2026-11-22); relations/belief/urban were 0xbc9afb84a4b6ce2b/0xa624433482f34207/0xf12d5906ee68fb4e (before Ruling FI, 2026-11-16); relations/belief/urban were 0xddc4f1a769f153aa/0x6093ba4c3b523998/0xd182e06f25616b90 (before Ruling FF items 5 and 6, 2026-11-16); relations/belief/urban were 0x922a490c1d6c1e99/0x6eb71bc80020f475/0x11fcdf5bf016892c (before Ruling EX, 2026-11-15); then 0x191aaacc3a97e55d/0x5a01bc6f8f737751/0x06fa565de14dccb8 (before Ruling EV's basin routing); 28 settlements, 276 pairs, 3 towns, 9774 buildings (were 28, 276, 3, 12278); relations/belief/urban were 0x191aaacc3a97e55d/0x7423f2285b1d570f/0x6daafc9e77670ef2 with `civ.merge_ways` off on 8f1740ef (before Ruling EU item 1), and 0x14c6e9e3f63768ff/0x3dbad61003d14737/0xb863a06ef655899b (28 settlements, 276 pairs, 3 towns, 11696 buildings) in the table before that, moved by an earlier ruling (not bisected); was (314159, 800, 24, 0x83fc2cde5ba874d6, 0xab8459c721f3aa24, 0x5ff9ad8480196a8b, 0x2dbc7beffcd5c5b2) at 0801fbce; urban was 0xd7e1e98e14b60bc4 before Ruling CY's rite switch-on; relations/belief were 0xab8459c721f3aa24/0x0eabaeb491f1e8cf before Ruling CX item 4; relations/belief/urban were 0x77a862c948cfc4b1/0x3e206b6b41070523/0xe8dd36aa36a8e532 before Ruling CX item 6; relations/belief/urban were 0x56a46f1dc061b336/0xecfa4444ac076c5d/0xa9848d16134cfc27 before Ruling DB item 3 and Ruling DE
    (314159, 40075, 6, 0x12ad5407c90b2d2f, 0xd38527df6a557367, 0xa368372dc5288597, 0x9e74d84f242132ef), // relations was 0x22cfd0a312861a1c, belief was 0x88077e90d47aaca1 before R1.5 C-7 (2026-12-27); relations was 0x2594d0e8e6844db7, belief was 0xe5e7af41b64a5f68, urban was 0xb0f1f700236a5945 before R1.5 SW-2 (2026-12-23); relations was 0x9940a79a8aa7b312, belief was 0x29cf6af347adf2c7, urban was 0xbbec5eff5a7c1b13 before R1.5 LC-32 and OG-11 (2026-12-23); relations was 0x9f6fc09bd00755ee, belief was 0x36b3e9a49aecd081, urban was 0x128fd874d0f4422f before R1.5 SW-1 (2026-12-23); relations was 0x0ae5f15716ab8c57, belief was 0xf14e643f4aed30ef, urban was 0x88a2360642e53987 before Ruling KI (`hypsometry_ki`, 2026-12-14); relations was 0x48e0b6781b4e5f5d, belief was 0x8ed1364ffd8beef1, urban was 0xd0bbdcc28bf760ad before Ruling IU item 4 (`volc.cinder_floor_cull`, 2026-12-05); relations/belief/urban were 0x035c69692b4ab4ae/0x61f4f8e1db5e919f/0x88a2360642e53987 before Ruling IU item 1 (`geology_karst`, `geology_carve`, 2026-12-05); relations/belief/urban were 0xf700dbaf7a151b2e/0x40b281c9b358a4e5/0xbede2c035d3af093 before Ruling IQ (`passes.glacial_ela`, `tect.orogen_gully_irregular`, 2026-12-01); relations/belief/urban were 0xc3c579dd2710166f/0x623ecbbabe610809/0x18d47c53403674e1 before Ruling IL (`hypsometry_il`, 2026-11-29); relations/belief/urban were 0x160deb7175c2c269/0x7913f0f1f6422e9c/0xd1bc205cbe1ad334 before Ruling IJ (`hypsometry_climate`, 2026-11-29); relations/belief/urban were 0xf122dde062ac0c23/0x1d4d43c3fb6def84/0x2f9fd6f896eba199 before Ruling II (`hypsometry_ii`, 2026-11-29); belief was 0xc31198b5d1b2f4bd before the cut-end road join (`join_cut_end`, 2026-11-29); relations/belief/urban were 0x7d0bf9fdda3b8efa/0xb85b916149983853/0xdb623885aa2b6cb4 before Ruling IH (`hypsometry_earth`, 2026-11-29); relations/belief/urban were 0x3428cf52eff83d57/0x5638bb55f635db6a/0x89fa0eed01dd4bfa before Ruling IE (`peak_earth`, 2026-11-29); relations/belief/urban were 0x310a989592c59c67/0x4425231fc4a63871/0xbca5ef373e2f9889 before Ruling IC item 8 (the harness resolving the peak, `peak_auto`, 2026-11-28); belief was 0xf3a57c04ed27f569 before finding F27's `civ.junction_settlements` (2026-11-22); relations was 0x78dfb78bbc4418bd before Ruling GO's `civ.border_friction` (2026-11-22); relations was 0xf39f0727c096394c belief was 0x52cb6c815ad2ab8e urban was 0xb0833670e30b3015 before finding F36's `civ.site_map_terms` (2026-11-22); relations/belief/urban were 0x2975a91b1ce689f7/0x81bdaf9a7bfe00cd/0xea05637e5c758d63 (before Ruling FI, 2026-11-16); relations/belief/urban were 0x662bc295ab23654d/0xb9a6a7ede916a438/0x96e51fe0fad07b30 (before Ruling FF items 5 and 6, 2026-11-16); relations/belief/urban were 0xd1a43631d6182613/0x3727163f9a152bba/0x4cc4a853f4371116 (before Ruling EX, 2026-11-15); then 0x8823d384086696a7/0xa40f1e2d0344a060/0x1d9c4dbc565ed72a (before Ruling EV's basin routing); 22 settlements, 15 pairs, 3 towns, 6942 buildings (were 22, 15, 3, 10545); belief was 0x80a719120c198a1d before the 2026-11-13 follow-up (track join to the same destination, usage floor); relations/belief/urban were 0x8823d384086696a7/0x9baa79e1745cc91a/0x5c4a1b31717820cc with `civ.merge_ways` off on 8f1740ef (before Ruling EU item 1), and 0xe9f3da5f39e5d7bb/0x36e317b28af3d127/0xddbbafd1477f7c9e (22 settlements, 15 pairs, 3 towns, 11323 buildings) in the table before that, moved by an earlier ruling (not bisected); urban was 0x1a21bca108e23078 before Ruling CY's rite switch-on; relations/belief were 0x75596bb70531fc30/0xaa708efde9b802f3 before Ruling CX item 4; relations/belief/urban were 0x275abc9ea5deb8a1/0x4a9b4555bd2f1462/0xddb6edc862de69ad before Ruling DB item 3 and Ruling DE; relations was 0x07165a4c4ba25319 before Small rows 600a7b65's orogen `MIN_LATTICE_CELLS` cap (2026-11-22); belief was 0xa01c1bd03e2bb7a1 before Small rows 600a7b65's orogen `MIN_LATTICE_CELLS` cap (2026-11-22); urban was 0x5859f8459702f2c8 before Small rows 600a7b65's orogen `MIN_LATTICE_CELLS` cap (2026-11-22)
    (314159, 40075, 24, 0x83fc2cde5ba874d6, 0x9d307829aba0432c, 0x8bc1849af43d6add, 0xd006c04097ec0e12), // relations was 0x03da2b61788d453a, belief was 0x3fd70593e739e6e4, urban was 0x618b81b019dca4db before R1.5 C-7 (2026-12-27); relations was 0x525d7eb26aa5f9d8, belief was 0xc3c7819538766069, urban was 0x42fde715e95dd15b before R1.5 SW-2 (2026-12-23); relations was 0xb42097e323530b8d, belief was 0x87c82237df777444, urban was 0x9561a23760a8a265 before R1.5 LC-32 and OG-11 (2026-12-23); relations was 0x8bfb59e6d8337f4f, belief was 0x21a2d1684d4a4ac9, urban was 0xda13b40d7ca11392 before R1.5 SW-1 (2026-12-23); belief was 0x6af135d5bb2bb129 before the maths calls (FX-10b/c, Ruling LC item 37, 2026-12-22); relations was 0x58a178290ff519c3, belief was 0x4ab4ac2869c3916e, urban was 0x2e16a435237b7aeb before Ruling KI (`hypsometry_ki`, 2026-12-14); relations was 0x48b6bc3ef0ffa37a, belief was 0x8e837557e41e14b4, urban was 0x49be4ae262cf2c7f before Ruling IU item 4 (`volc.cinder_floor_cull`, 2026-12-05); relations/belief/urban were 0x12eb41871569ca30/0x34e24ec00a6f4e28/0x1bc4b5755dc0ef88 before Ruling IU item 1 (`geology_karst`, `geology_carve`, 2026-12-05); relations/belief/urban were 0x9fd7d5086fed6ac7/0x85a639a9b3103d59/0x308a4817e1905717 before Ruling IQ (`passes.glacial_ela`, `tect.orogen_gully_irregular`, 2026-12-01); relations/belief/urban were 0x7bfb6f02605006e0/0x73c020353ee7591f/0x932ee9aa25c9b76d before Ruling IL (`hypsometry_il`, 2026-11-29); relations/belief/urban were 0x856a6bf0e4241b1b/0x803fcf879ae60430/0x62ec28e350af36b9 before Ruling IJ (`hypsometry_climate`, 2026-11-29); relations/belief/urban were 0x71cd6b02ba9ef0ec/0xc7a08245668c0d77/0x7e57673926074d7d before Ruling II (`hypsometry_ii`, 2026-11-29); belief was 0x7bdd798a39876069 before the cut-end road join (`join_cut_end`, 2026-11-29); relations/belief/urban were 0xd160e5d42ecb302b/0x702a02b2b7041001/0x8c5abe40e99fe93f before Ruling IH (`hypsometry_earth`, 2026-11-29); relations/belief/urban were 0x077dc1164f33101b/0xe92193b19eb38d12/0xf6d415a0a1fd4d87 before Ruling IE (`peak_earth`, 2026-11-29); relations/belief/urban were 0x2695f3fdcfa249aa/0xb9c42875edcd8e99/0xb505dcebb83d81b5 before Ruling IC item 8 (the harness resolving the peak, `peak_auto`, 2026-11-28); belief was 0x47310df48fca4adf before finding F27's `civ.junction_settlements` (2026-11-22); relations was 0x478fe65237649456 before Ruling GO's `civ.border_friction` (2026-11-22); relations was 0x6379ea0709bde377 belief was 0x1bf0e98179fa70a1 urban was 0xcccbeaa0c8253126 before finding F36's `civ.site_map_terms` (2026-11-22); relations/belief/urban were 0x499be53765e93f91/0x62c2519e976aa2eb/0x84d4bbc599b3bcca (before Ruling FI, 2026-11-16); relations/belief/urban were 0xaca29e37c4a4e40c/0x5768f80205b9751c/0x0cd9b3301bae9c13 (before Ruling FF items 5 and 6, 2026-11-16); relations/belief/urban were 0x9b6f903a96e6d7e8/0x94b86f8d00f29be9/0xcbb124549add6031 (before Ruling EX, 2026-11-15); then 0xc23f173cd2c500f8/0xf4e5603ed5e3de3b/0x9e62747ff4ff64c7 (before Ruling EV's basin routing); 22 settlements, 276 pairs, 3 towns, 6358 buildings (were 22, 276, 3, 10356); belief was 0xe1b4aad7ce13fafd, urban was 0x5158d7d24020ddc4 before the 2026-11-13 follow-up (track join to the same destination, usage floor); relations/belief/urban were 0xc23f173cd2c500f8/0xce735c7dc533dff8/0xf0552dbd8cc10cb1 with `civ.merge_ways` off on 8f1740ef (before Ruling EU item 1), and 0x8200d3deb42760b8/0x2fd9155d68889421/0x4c4b9052fb22c842 (22 settlements, 276 pairs, 3 towns, 11045 buildings) in the table before that, moved by an earlier ruling (not bisected); urban was 0xb8cff3caea5af249 before Ruling CY's rite switch-on; relations/belief were 0xa6c3dfc12981ca11/0xbd742606c68ee9b8 before Ruling CX item 4; relations/belief/urban were 0x28e9de78c8ff5474/0x93c117b628b76927/0xe4723c5aec1cd8b8 before Ruling DB item 3 and Ruling DE; relations was 0x6c50fef3b8b05ad3 before Small rows 600a7b65's orogen `MIN_LATTICE_CELLS` cap (2026-11-22); belief was 0x278428b5a54509a6 before Small rows 600a7b65's orogen `MIN_LATTICE_CELLS` cap (2026-11-22); urban was 0x2caba812f115912b before Small rows 600a7b65's orogen `MIN_LATTICE_CELLS` cap (2026-11-22)
    (404, 800, 6, 0x12ad5407c90b2d2f, 0xd9a50429a82eaafe, 0x713ecafaa5cbff7e, 0x3dba942791af05dd), // belief was 0x56e1f1740cb17f75 before the crater mend (2026-12-28); belief was 0x98c5f6ae446228bb, urban was 0x8e06b6fb0d2468a2 before the volcano and sea switch-on (2026-12-27); relations was 0xda7900014a02ff4e, belief was 0xc7b397a3b0262f0a, urban was 0x8849b1e167b19527 before R1.5 C-7 (2026-12-27); relations was 0xe205f76fa09c1495, belief was 0x57096121b4acff2d, urban was 0x00cf6098a46d2572 before R1.5 SW-2 (2026-12-23); relations was 0x0bb19bb87b7bd7e6, belief was 0x220fd739d5f23fa3, urban was 0x9b7e70d093fefb47 before R1.5 SW-1 (2026-12-23); belief was 0x9c2552551cc423df before the maths calls (FX-10b/c, Ruling LC item 37, 2026-12-22); relations was 0x4469fcdc23faf605 before the dome cap (Ruling LC item 35, 2026-12-22); relations was 0xaeb02e9d28f97115, belief was 0x151baf67f74f31fb, urban was 0x5d0722ae631b3d08 before Ruling KI (`hypsometry_ki`, 2026-12-14); relations was 0x0a24fe3db8558806 before Ruling JN (`lake_inflow_fill`, 2026-12-07); relations was 0x900eb85ab3f35ea5, belief was 0x684fc04a920cf1cf before Ruling IU item 4 (`volc.cinder_floor_cull`, 2026-12-05); relations/belief/urban were 0xb5f6dd74a178b2b4/0xc21bb44ef0c95cf7/0x26aa35685712a550 before Ruling IU item 1 (`geology_karst`, `geology_carve`, 2026-12-05); relations/belief were 0xc7282487f7386b49/0x73f8371dc198ff79 before Ruling IQ (`passes.glacial_ela`, `tect.orogen_gully_irregular`, 2026-12-01); relations/belief/urban were 0x884b968d7a488210/0xffd45fa4f9129eed/0x963f1a1804f946b9 before Ruling IL (`hypsometry_il`, 2026-11-29); relations/belief/urban were 0xc39b4fff3b21b514/0x9ed3632225e58fa8/0x5ecb6e5bd1fe8958 before Ruling IJ (`hypsometry_climate`, 2026-11-29); relations/belief/urban were 0xac5b14304c988dc9/0x9e482b18dd0f607b/0x549e67688ac2a2d6 before Ruling II (`hypsometry_ii`, 2026-11-29); belief was 0x61bffb0d5b0db6cc before the cut-end road join (`join_cut_end`, 2026-11-29); relations/belief/urban were 0x523be8fd7b997f73/0xcb39bac381f3229e/0x9564e367af9cf00d before Ruling IH (`hypsometry_earth`, 2026-11-29); relations/belief/urban were 0x5d8dd1c511cc9641/0xae467fe44488156a/0xfdd7b756e0d2ff5c before Ruling IE (`peak_earth`, 2026-11-29); relations/belief/urban were 0x8729b8e447ec76f7/0x662fd7fd649c2740/0x393a86baf0b58575 before Ruling IC item 8 (the harness resolving the peak, `peak_auto`, 2026-11-28); belief was 0xeaf92c7042003a37 before finding F27's `civ.junction_settlements` (2026-11-22); relations was 0xfdc9f5608791a08c before Ruling GO's `civ.border_friction` (2026-11-22); relations was 0xc7ff08aad6832fb6 belief was 0x4a7823f6c6902727 urban was 0xdef3f3c239171bf2 before finding F36's `civ.site_map_terms` (2026-11-22); relations/belief/urban were 0x6ecf4939823d8109/0x915485e07f29d263/0xe73161693d30e5c1 (before Ruling FI, 2026-11-16); relations/belief/urban were 0x6492d47e27f898c7/0x17eaf08104357df8/0xe33c6543275e04e3 (before Ruling FF items 5 and 6, 2026-11-16); relations/belief/urban were 0x07d6d5c8c1c04ee2/0x9232aa339dd9e9b2/0x43acb91a36e92b98 (before Ruling EX, 2026-11-15); then 0x4b21cef4a556c3f0/0x7ecfb01e8d4f633e/0xd54a91b541e3efd7 (before Ruling EV's basin routing); 28 settlements, 15 pairs, 3 towns, 9743 buildings (were 28, 15, 3, 11411); belief was 0x87a33a0531bcde39 before the 2026-11-13 follow-up (track join to the same destination, usage floor); relations/belief/urban were 0x4b21cef4a556c3f0/0x5a776f2f2e98dd95/0x9b392ba8978a6f2a with `civ.merge_ways` off on 8f1740ef (before Ruling EU item 1), and 0x237bf31f2b722825/0x009a61c27ce00ee9/0xc34592b6b9727229 (28 settlements, 15 pairs, 3 towns, 12103 buildings) in the table before that, moved by an earlier ruling (not bisected); was (404, 800, 6, 0x12ad5407c90b2d2f, 0x6d489371e183bfe5, 0x08aa0d83b485a732, 0xe9eeb4ee8cd67eae) at 0801fbce; urban was 0xe9eeb4ee8cd67eae before Ruling CY's rite switch-on; relations/belief were 0xe72a483510747a94/0x21f13aaf362114ea before Ruling CX item 4; relations/belief/urban were 0xe72a483510747a94/0x5f1159474ea63b17/0x076bad9e9a3789b0 before Ruling DB item 3 and Ruling DE
    (404, 800, 24, 0x83fc2cde5ba874d6, 0x8e8c7dcca5cf98d0, 0x473cc9be882632e2, 0xe2145cf8a92cf986), // relations was 0x3507c484e807b74a, belief was 0xb03cab7ded75ce74 before the crater mend (2026-12-28); relations was 0xbfdd618df4947ad5, belief was 0x3db77d14dac1044c, urban was 0x67f34d2909a11fe1 before the volcano and sea switch-on (2026-12-27); relations was 0x91245493029227a5, belief was 0xa8f3d90a5366c65a, urban was 0x4afbe214273e99dc before R1.5 C-7 (2026-12-27); relations was 0xd4284b94e635fe91, belief was 0x5d9fe60c9cdfc642, urban was 0x2f390cf14382763a before R1.5 SW-2 (2026-12-23); relations was 0x2bec2797ca4015c3, belief was 0xfd9a9dc09a6c110b, urban was 0xb3bdccecef789855 before R1.5 SW-1 (2026-12-23); belief was 0xa08f002e552c8af0 before the maths calls (FX-10b/c, Ruling LC item 37, 2026-12-22); relations was 0x1d4201a76a920c66 before the dome cap (Ruling LC item 35, 2026-12-22); relations was 0x828d4e756d5bb587, belief was 0x30aff5e9753a47e2, urban was 0x1f7f874da545bdde before Ruling KI (`hypsometry_ki`, 2026-12-14); relations was 0x1b25c7de05ec3700 before Ruling JN (`lake_inflow_fill`, 2026-12-07); relations was 0xccf9d59aecc9cf95, belief was 0xfa130ff918106256, urban was 0x413acd438a02cfbc before Ruling IU item 4 (`volc.cinder_floor_cull`, 2026-12-05); relations/belief/urban were 0xb2513e7c6768b427/0x5f163cd194096a7b/0xff6aa68c85d4fa07 before Ruling IU item 1 (`geology_karst`, `geology_carve`, 2026-12-05); relations/belief/urban were 0x1a7b1c91eefd2f36/0x491ca045f07e6f47/0x9aed2e93cf9ffa09 before Ruling IQ (`passes.glacial_ela`, `tect.orogen_gully_irregular`, 2026-12-01); relations/belief/urban were 0x585d06e1ddca56ce/0x959a004901229292/0x1171a71aa139719f before Ruling IL (`hypsometry_il`, 2026-11-29); relations/belief/urban were 0x91a3001ea5df0bff/0x628f5c1973ab8161/0xa4c4c30160f86a2e before Ruling IJ (`hypsometry_climate`, 2026-11-29); relations/belief/urban were 0xf3d6b8c2e8f6552f/0xd006406b606e7c2f/0xb28735f0a0eceda4 before Ruling II (`hypsometry_ii`, 2026-11-29); belief was 0x6054e68d4488038d before the cut-end road join (`join_cut_end`, 2026-11-29); relations/belief/urban were 0x87b1300bd351ec72/0x9e956f90bfd01e59/0x59cdead2e3bc889f before Ruling IH (`hypsometry_earth`, 2026-11-29); relations/belief/urban were 0x73c351d1867b5977/0x59a00bce0e1da039/0x94f207694a87fb4f before Ruling IE (`peak_earth`, 2026-11-29); relations/belief/urban were 0xe35f47ebd0d59412/0x828dea38887a08e8/0xc7e0b4984be2e8c4 before Ruling IC item 8 (the harness resolving the peak, `peak_auto`, 2026-11-28); belief was 0xc0690a97e5ab61fe before finding F27's `civ.junction_settlements` (2026-11-22); relations was 0xc29562340c0ea4df before Ruling GO's `civ.border_friction` (2026-11-22); relations was 0xc894843877f246f5 belief was 0xe1e102a61b29706c urban was 0xd36360a2f2ecf5f5 before finding F36's `civ.site_map_terms` (2026-11-22); relations/belief/urban were 0xa30b88af5bc8f150/0x800f41a4963cbcae/0x8feefcccfec1c05b (before Ruling FI, 2026-11-16); relations/belief/urban were 0x5b941180144c6319/0x5c2ca2000b2ecec9/0xd4a11354117076ec (before Ruling FF items 5 and 6, 2026-11-16); relations/belief/urban were 0xd87b34107022fdf4/0xd9909e9a87bc056c/0x8bde8811866490f9 (before Ruling EX, 2026-11-15); then 0x3aa388eeef309cd3/0x9922010d4afa7a7f/0x6076ef72e5e04b38 (before Ruling EV's basin routing); 28 settlements, 276 pairs, 3 towns, 5904 buildings (were 28, 276, 3, 14596); relations/belief/urban were 0x3aa388eeef309cd3/0x35455104d2307644/0xfd5fc193b3dc848f with `civ.merge_ways` off on 8f1740ef (before Ruling EU item 1), and 0xb0bae3a9a0fbf7ca/0x5ab45f825588a98e/0x9945ef55f58e245c (28 settlements, 276 pairs, 3 towns, 13171 buildings) in the table before that, moved by an earlier ruling (not bisected); was (404, 800, 24, 0x83fc2cde5ba874d6, 0xd6cc372330159c4e, 0x55b6fc8b0c4f4641, 0x4a8d9f8fa5757d3a) at 0801fbce; urban was 0x4a8d9f8fa5757d3a before Ruling CY's rite switch-on; relations/belief were 0xfe1bfbeab5210a87/0x64a03eba1b0d7a80 before Ruling CX item 4; relations/belief/urban were 0xfe1bfbeab5210a87/0x7caff4f91a38da6f/0xb17ebea2c1b9fea9 before Ruling DB item 3 and Ruling DE
    (404, 40075, 6, 0x12ad5407c90b2d2f, 0x2569f4793c92ea9b, 0x7553302beadb7a71, 0xc92c8b301ada0b86), // relations was 0xac8ec7ec3691779a, belief was 0xa0a56c415c9df62c before the volcano and sea switch-on (2026-12-27); relations was 0xec4b7eb1b219983a, belief was 0xdce3fa3e5882671b, urban was 0xf8c0d53f47f02314 before R1.5 SW-2 (2026-12-23); relations was 0x42c2ee91c4b41b99, belief was 0x4dae352e1450034b, urban was 0x1bef0de825504d7f before R1.5 LC-32 and OG-11 (2026-12-23); relations was 0x1a1ecf7a73fff81a, belief was 0xa45b7d856035f145, urban was 0x143110ffa321cd06 before R1.5 SW-1 (2026-12-23); relations was 0xeeff13a014d457fe, belief was 0x9dd3dac7d8cd5c1c, urban was 0x06d3f9d2391f44d9 before Ruling KI (`hypsometry_ki`, 2026-12-14); relations was 0xd8353987f1dd8256, belief was 0x5c1bed4800b735d7 before Ruling IU item 4 (`volc.cinder_floor_cull`, 2026-12-05); relations/belief/urban were 0x9bb024269f369fb3/0x9632ff17840c2a5d/0xf9184655a4077ce4 before Ruling IU item 1 (`geology_karst`, `geology_carve`, 2026-12-05); relations/belief/urban were 0x21f292305f51e3e4/0x1e0c832f7b49b318/0xf36429eedc9a2b19 before Ruling IQ (`passes.glacial_ela`, `tect.orogen_gully_irregular`, 2026-12-01); relations/belief/urban were 0x94c484164908315c/0x360d58f0d1230316/0xfbe4658ddcff5cca before Ruling IL (`hypsometry_il`, 2026-11-29); relations/belief/urban were 0x382b9fd1ea644c1e/0x85fc036fead0e220/0xeaffe744e791a61e before Ruling IJ (`hypsometry_climate`, 2026-11-29); relations/belief/urban were 0x8b768fd2b5d27830/0x0fde1825f1d8f64e/0xb4676905af987a90 before Ruling II (`hypsometry_ii`, 2026-11-29); belief was 0x6e0dce38b0bf23a2 before the cut-end road join (`join_cut_end`, 2026-11-29); relations/belief/urban were 0xca0d2ef4d7c184ac/0xaa1504f9e2844733/0x13beeeca415e69fb before Ruling IH (`hypsometry_earth`, 2026-11-29); relations/belief/urban were 0xfc55a52a8c0d6b5f/0xca290056e114468f/0x2f5b0c753618338c before Ruling IE (`peak_earth`, 2026-11-29); relations/belief/urban were 0xf3e8e72c7eb1b2b0/0x429ae5f83e8fbe31/0x524266939b11fcb0 before Ruling IC item 8 (the harness resolving the peak, `peak_auto`, 2026-11-28); belief was 0x99f150a3b6f4455c before finding F27's `civ.junction_settlements` (2026-11-22); relations was 0xb1e80165bf674b15 before Ruling GO's `civ.border_friction` (2026-11-22); relations was 0x104a4a2f76ee2b41 belief was 0x70bcf31dab53f7e2 urban was 0xb8f83c012162e091 before finding F36's `civ.site_map_terms` (2026-11-22); belief/urban were 0x5ed6dfb520fec738/0xfbd16d8e038090b9 (before Ruling FI, 2026-11-16); relations/belief/urban were 0x303c7bd43248ab0c/0x765a55677bc7a1bb/0xc74c6112d004944a (before Ruling FF items 5 and 6, 2026-11-16); relations/belief/urban were 0x34db333eba8339ad/0x1a12820ea796a90f/0xcf8266a6b02d06e7 (before Ruling EX, 2026-11-15); then 0xa3a8545540a0a839/0xc37f7502cf75bd38/0x126d85deded93432 (before Ruling EV's basin routing); 22 settlements, 15 pairs, 3 towns, 5880 buildings (were 22, 15, 3, 10795); belief was 0xda5717985d2be06c before the 2026-11-13 follow-up (track join to the same destination, usage floor); relations/belief/urban were 0xa3a8545540a0a839/0x4af18c1a40a5ea8a/0xb9d364ee138ed207 with `civ.merge_ways` off on 8f1740ef (before Ruling EU item 1), and 0x4a0254ee296843b7/0xb033b732b310b2a2/0x5eef6cc888ee49ff (22 settlements, 15 pairs, 3 towns, 9979 buildings) in the table before that, moved by an earlier ruling (not bisected); urban was 0xc1fb1a8707c483e2 before Ruling CY's rite switch-on; relations/belief were 0x02594796df689f67/0xff7ffc1933569655 before Ruling CX item 4; belief were 0xb36bd3a43a922f94 before Ruling DB item 3 and Ruling DE; relations was 0xed413b8b485cdb2c before Small rows 600a7b65's orogen `MIN_LATTICE_CELLS` cap (2026-11-22); belief was 0x64dceb4801eb1f67 before Small rows 600a7b65's orogen `MIN_LATTICE_CELLS` cap (2026-11-22); urban was 0xaddf10c2b0bb5a58 before Small rows 600a7b65's orogen `MIN_LATTICE_CELLS` cap (2026-11-22)
    (404, 40075, 24, 0x83fc2cde5ba874d6, 0x089f34d9b1e4cdba, 0xb769a441cac5ec8e, 0xe29e683228e80190), // relations was 0x083c6a90fd770ef8, belief was 0x7e0b0b876fec0fbf before the volcano and sea switch-on (2026-12-27); relations was 0x6bea4297bcc597a8, belief was 0x0b2b5fed2986812e, urban was 0x200c890222823e02 before R1.5 SW-2 (2026-12-23); relations was 0xceb6e6476a324788, belief was 0x56b2ace8b4dab7eb, urban was 0x481c5c028ac197ac before R1.5 LC-32 and OG-11 (2026-12-23); relations was 0x60b3aef1760e8e61, belief was 0xf08d9040ea87801e, urban was 0xefb59998c92903b3 before R1.5 SW-1 (2026-12-23); relations was 0x8edadcd210b1a8e5, belief was 0x731773cafe6df0bd, urban was 0x1845186a9ba6f4c2 before Ruling KI (`hypsometry_ki`, 2026-12-14); relations was 0xa0a3d00435444022, belief was 0xdc5492872a246522, urban was 0x6852268bccbb12d1 before Ruling IU item 4 (`volc.cinder_floor_cull`, 2026-12-05); relations/belief/urban were 0x7704f229031a61e6/0x415cd8ce71331755/0xd23cc5f918225f8a before Ruling IU item 1 (`geology_karst`, `geology_carve`, 2026-12-05); relations/belief/urban were 0x27ddd014a81cc2c8/0xf58f269bb94d0c5d/0x8c27a5095880cc2b before Ruling IQ (`passes.glacial_ela`, `tect.orogen_gully_irregular`, 2026-12-01); relations/belief/urban were 0x0b964b76d53ff313/0x50376a52f8f4058e/0x5f413809ac4bc893 before Ruling IL (`hypsometry_il`, 2026-11-29); relations/belief/urban were 0xdd0b536c0cc52edd/0x55fbaa913f5cfa7c/0x38dbedfab93576e3 before Ruling IJ (`hypsometry_climate`, 2026-11-29); relations/belief/urban were 0x9542776d79c7b553/0xb0be3fe34b7c74b8/0x7def2d04769b851d before Ruling II (`hypsometry_ii`, 2026-11-29); belief was 0x63bc751ce6ba3227 before the cut-end road join (`join_cut_end`, 2026-11-29); relations/belief/urban were 0x12a2f2730f519e5c/0x8fad63c14ccf06cc/0x4cb23cde21941995 before Ruling IH (`hypsometry_earth`, 2026-11-29); relations/belief/urban were 0xa36126f17c6e90c5/0x6c3b24fa0e5660f5/0xc969ea11c97ce743 before Ruling IE (`peak_earth`, 2026-11-29); relations/belief/urban were 0xc68cf7ac15d446fa/0xeac7079ea94d6bf5/0xc79e9d8c2ae54db3 before Ruling IC item 8 (the harness resolving the peak, `peak_auto`, 2026-11-28); belief was 0x58196a03d157bc9a before finding F27's `civ.junction_settlements` (2026-11-22); relations was 0x4b12bd92e7101c32 before Ruling GO's `civ.border_friction` (2026-11-22); relations was 0x7b36ffa6191e95b4 belief was 0xba3d9932b2b39dc0 urban was 0x54512ed6ba117fa1 before finding F36's `civ.site_map_terms` (2026-11-22); relations/belief/urban were 0xd74f989b9ad163f0/0xdb4ed273215c56d1/0x2be5a88b72f19025 (before Ruling FI, 2026-11-16); relations/belief/urban were 0x0f40928f301064ec/0xb9b9d7c076864a8b/0x7c1f54b57a2510d3 (before Ruling FF items 5 and 6, 2026-11-16); relations/belief/urban were 0xf0b84ad614beb884/0xb4bb838090202555/0x3b0ac96a4cdfafbd (before Ruling EX, 2026-11-15); then 0xf1b2c5a8b1664fda/0xc55ccd8bfbc4dba2/0x3a9b40557a85d3d2 (before Ruling EV's basin routing); 22 settlements, 276 pairs, 3 towns, 5812 buildings (were 22, 276, 3, 11462); relations/belief/urban were 0xf1b2c5a8b1664fda/0xecec953c723e2dde/0x44904c07077c6deb with `civ.merge_ways` off on 8f1740ef (before Ruling EU item 1), and 0xb11ff0d124a62a0c/0xcfe7cc3a4cf2b46d/0xc94b487f7a9c25da (22 settlements, 276 pairs, 3 towns, 11247 buildings) in the table before that, moved by an earlier ruling (not bisected); was (404, 40075, 24, 0x83fc2cde5ba874d6, 0xe4d590af380630db, 0x72e75e14a35ef867, 0x4c458d53a4752bed) at 0801fbce; urban was 0x4c458d53a4752bed before Ruling CY's rite switch-on; relations/belief were 0x4afb198c85fe8b2f/0xc24cf86a34076751 before Ruling CX item 4; relations/belief were 0xb338b6f48a89b478/0x4396f2c78c54cc99 before Ruling DB item 3 and Ruling DE; relations was 0x1a954e5d2b73ceda before Small rows 600a7b65's orogen `MIN_LATTICE_CELLS` cap (2026-11-22); belief was 0xd1666c78b632ea47 before Small rows 600a7b65's orogen `MIN_LATTICE_CELLS` cap (2026-11-22); urban was 0x7221e1059b2c724a before Small rows 600a7b65's orogen `MIN_LATTICE_CELLS` cap (2026-11-22)
    (707, 800, 6, 0x12ad5407c90b2d2f, 0xf86a1df796896290, 0x72882e1b1cccc362, 0x291b511551b8f55d), // belief was 0x3c2f4a3b8be1c114 before R1.5 C-7 (2026-12-27); relations was 0x47389856c5bf47f3, belief was 0x274193dbe46c6ffd, urban was 0x832ba0992a93e722 before R1.5 SW-2 (2026-12-23); relations was 0xdc6e2719c5a1e04b, belief was 0xdec618bcb8566eb1, urban was 0x02d73777a22df0a8 before R1.5 SW-1 (2026-12-23); belief was 0xb360ba3408082f12 before the maths calls (FX-10b/c, Ruling LC item 37, 2026-12-22); relations was 0xbd38d0a7e89e6e5e before the dome cap (Ruling LC item 35, 2026-12-22); relations was 0xfc36370fbbb66151, belief was 0x382de810a5775eff, urban was 0x76a6f3ae9da49e8d before Ruling KI (`hypsometry_ki`, 2026-12-14); relations was 0xd3dc3d7bcef30d72, belief was 0x64941072cff4a01d before Ruling IU item 4 (`volc.cinder_floor_cull`, 2026-12-05); relations/belief/urban were 0x69582032c35ce2d6/0xe5b9e0ef26d87e54/0x0a12a06bc09d97aa before Ruling IU item 1 (`geology_karst`, `geology_carve`, 2026-12-05); belief was 0xd29e138b6cedc1cd before Ruling IQ (`passes.glacial_ela`, `tect.orogen_gully_irregular`, 2026-12-01); relations/belief/urban were 0xb930a7cf7ae521a9/0x8e02c6dfdb7d1b78/0xcb9590bfd4c623ec before Ruling IL (`hypsometry_il`, 2026-11-29); relations/belief/urban were 0xcc45d0d4d97ef15c/0x0ad507986ee1db92/0xb69aedbf010e1c74 before Ruling IJ (`hypsometry_climate`, 2026-11-29); relations/belief/urban were 0x0b00ac111884da65/0x7d8145eab1986208/0x890cb931f1cf3d67 before Ruling II (`hypsometry_ii`, 2026-11-29); belief was 0xc49135b77b3d9583 before the cut-end road join (`join_cut_end`, 2026-11-29); relations/belief/urban were 0x22e159946f54738a/0xb28eec3910d0ec57/0xc6ff0bfd73592da9 before Ruling IH (`hypsometry_earth`, 2026-11-29); relations/belief/urban were 0x8c772428f29c5387/0x7477678a15cd8e10/0x311d6283e2e8a131 before Ruling IE (`peak_earth`, 2026-11-29); relations/belief/urban were 0x3406312740325b17/0x32ecc441e0527e82/0xa0c46d249a3fa3fd before Ruling IC item 8 (the harness resolving the peak, `peak_auto`, 2026-11-28); belief was 0xd6ae76f3160fb1fc before finding F27's `civ.junction_settlements` (2026-11-22); relations was 0xda91062393e98b81 before Ruling GO's `civ.border_friction` (2026-11-22); relations was 0x76aac72de562f183 belief was 0x0a788cef1efcf188 urban was 0x7a89e954852fd69d before finding F36's `civ.site_map_terms` (2026-11-22); belief was 0x033c871aa7e45c5a (before Ruling FK, 2026-11-16); belief/urban were 0x10c5825ee825e8b8/0x71cd036f5985ee39 (before Ruling FI, 2026-11-16); relations/belief/urban were 0xb03b7e31a354c525/0x24b10eaeb01b1493/0xd0fc3a4c0c8c64b5 (before Ruling FF items 5 and 6, 2026-11-16); relations/belief/urban were 0x53315b6aff02185c/0xfd20e35aebbff1b0/0xc87d2dc907991473 (before Ruling EX, 2026-11-15); then 0xcc3e3cb869df8b1e/0x077cc138ce6829bc/0xb6ca2a4e94c0da19 (before Ruling EV's basin routing); 28 settlements, 15 pairs, 3 towns, 10637 buildings (were 28, 15, 3, 11640); belief was 0xbc0f07d63336b0ee before the 2026-11-13 follow-up (track join to the same destination, usage floor); relations/belief/urban were 0xcc3e3cb869df8b1e/0xc26c5bbd1aeb2117/0xbc2f79f7ba4b8b6e with `civ.merge_ways` off on 8f1740ef (before Ruling EU item 1), and 0x645fd8c818683126/0xe450b3287ec543de/0x65c95cb220485e42 (28 settlements, 15 pairs, 3 towns, 11711 buildings) in the table before that, moved by an earlier ruling (not bisected); was (707, 800, 6, 0x12ad5407c90b2d2f, 0x8b390478b554281e, 0x8e310cdb39d8269f, 0x6f78d2d6bac38e4b) at 0801fbce; urban was 0x6f78d2d6bac38e4b before Ruling CY's rite switch-on; relations/belief were 0xa9667ca05bb9740f/0xb5700fa6df9af237 before Ruling CX item 4; belief were 0x7d27f7924c6752ad before Ruling DB item 3 and Ruling DE
    (707, 800, 24, 0x83fc2cde5ba874d6, 0x9dacad85e3ac0b49, 0x86236c71cd761d89, 0x51c4fd1b9ace42f0), // relations was 0x5c4ae97a442236c1, belief was 0xed1ae49414f61c0f before the crater mend (2026-12-28); relations was 0x647cdd3ffc88d89d, belief was 0x93c2957a7df84a64, urban was 0x06f025b6120acb7b before R1.5 C-7 (2026-12-27); relations was 0x7637a3a2fadaa329, belief was 0x7e8165bdc771ef14, urban was 0x68c01b417617b509 before R1.5 SW-2 (2026-12-23); relations was 0x1de2b528dc346ac6, belief was 0xfe2f443041314c18, urban was 0x6970cc9f98cde6cf before R1.5 SW-1 (2026-12-23); belief was 0x9c5a4e2e08d8fe05 before the maths calls (FX-10b/c, Ruling LC item 37, 2026-12-22); relations was 0xeb4d0dd57239887d before the dome cap (Ruling LC item 35, 2026-12-22); relations was 0xfb6943554f203d45, belief was 0x16253c696caeae83, urban was 0x9d6aefa5b077aa42 before Ruling KI (`hypsometry_ki`, 2026-12-14); relations was 0x954971f44d0c546b, belief was 0x776a9b1009c7b2fd, urban was 0x6a25aaed91ad4171 before Ruling IU item 4 (`volc.cinder_floor_cull`, 2026-12-05); relations/belief/urban were 0x68a4b0662ffb00c3/0x57577dff3532c95c/0x20cc0e8b788c192b before Ruling IU item 1 (`geology_karst`, `geology_carve`, 2026-12-05); relations/belief were 0xf9831a49dc4ffc2b/0x8136e2679e4bfc53 before Ruling IQ (`passes.glacial_ela`, `tect.orogen_gully_irregular`, 2026-12-01); relations/belief/urban were 0x8239e20457b1ebf4/0x2a77d77eda380c40/0x11108408063cdbc0 before Ruling IL (`hypsometry_il`, 2026-11-29); relations/belief/urban were 0x460d784994a0a868/0xa1a15bf6ebd9f526/0xb834ef31d550fa79 before Ruling IJ (`hypsometry_climate`, 2026-11-29); relations/belief/urban were 0x093e194fa8a44beb/0x7d6986fc970cd12a/0x80fe1d376c19e904 before Ruling II (`hypsometry_ii`, 2026-11-29); belief was 0xcee73e89bc6a8acc before the cut-end road join (`join_cut_end`, 2026-11-29); relations/belief/urban were 0x5839774e56d96a3a/0xeab39fbdecbcf4a7/0xd569d8997c69cab4 before Ruling IH (`hypsometry_earth`, 2026-11-29); relations/belief/urban were 0x918d2c45ee5def4f/0xf0ad64a8ce914fe1/0xdc3ec63e0a816806 before Ruling IE (`peak_earth`, 2026-11-29); relations/belief/urban were 0x80751b2a0805858f/0x7d3d4e045dd387a9/0xc8c5fe500587a015 before Ruling IC item 8 (the harness resolving the peak, `peak_auto`, 2026-11-28); belief was 0x5abc0c7d838a915c before finding F27's `civ.junction_settlements` (2026-11-22); relations was 0x104ab42f47c87f2c before Ruling GO's `civ.border_friction` (2026-11-22); relations was 0x86a35934737f9884 belief was 0xc24fd37c5247d633 urban was 0x0ed9417f53399032 before finding F36's `civ.site_map_terms` (2026-11-22); relations/belief/urban were 0x7b7c16e62512f4c1/0xab2ca8b48dde9d01/0x81a7e326553ca2f9 (before Ruling FK, 2026-11-16); relations/belief/urban were 0x1dacc23cb20221ca/0xb0e226e01c4004e1/0xcb5de94eec93db2d (before Ruling FI, 2026-11-16); relations/belief/urban were 0x462b0a8be21a483a/0x30ff59baf7f042cf/0x9d1cd7177dc733c7 (before Ruling FF items 5 and 6, 2026-11-16); relations/belief/urban were 0x348c7e5683a99d8f/0x5d3b94a45a955553/0xce017adec2fc1c49 (before Ruling EX, 2026-11-15); then 0x1a67418146445e2c/0xd3c8290a41a41f62/0x091865218d781113 (before Ruling EV's basin routing); 28 settlements, 276 pairs, 3 towns, 9399 buildings (were 28, 276, 3, 10488); belief was 0x1ff97ad89ceaaf72, urban was 0x9c4ee3f930e82bd7 before the 2026-11-13 follow-up (track join to the same destination, usage floor); relations/belief/urban were 0x1a67418146445e2c/0x9b929305d2bfd107/0x9291be3d3178606f with `civ.merge_ways` off on 8f1740ef (before Ruling EU item 1), and 0x7b76153546a4b6ef/0x15b4b28dcac0366d/0x4a5741ec00a1d5d8 (28 settlements, 276 pairs, 3 towns, 13349 buildings) in the table before that, moved by an earlier ruling (not bisected); was (707, 800, 24, 0x83fc2cde5ba874d6, 0xcedf35dd0eb2a5ae, 0xe518464aa3c95cd2, 0xdad31b17be184141) at 0801fbce; urban was 0xdad31b17be184141 before Ruling CY's rite switch-on; relations/belief were 0xcedf35dd0eb2a5ae/0xe88ef1ddfd8fb89e before Ruling CX item 4; relations/belief were 0xb9b0611bb23e2e5a/0xfc538ebd7a37e6aa before Ruling DB item 3 and Ruling DE
    (707, 40075, 6, 0x12ad5407c90b2d2f, 0x3c4e6bbec0ad958d, 0x251e3bcb573ae74f, 0xffd7dfbbec968d53), // relations was 0x87c2d9ecf2275fb4, belief was 0x09fb7c1cd871b2ab before R1.5 C-7 (2026-12-27); relations was 0x9353a9d8fc263d3e, belief was 0x19d6ebebbc72246a, urban was 0x0c77b5439213b7c1 before R1.5 SW-2 (2026-12-23); relations was 0xa1b98228459364c6, belief was 0x66a670348498cb5b, urban was 0xbc3d17ec45277e10 before R1.5 LC-32 and OG-11 (2026-12-23); relations was 0xe78ba6f27cbc7371, belief was 0x86714b59b7973e6a, urban was 0x5e9bcd8a48f8b027 before R1.5 SW-1 (2026-12-23); belief was 0xf282981471a73b61 before the seam fix (RX-07 and RX-08, Ruling LC item 32, 2026-12-22) and the maths calls (FX-10b/c, Ruling LC item 37, 2026-12-22); relations was 0x2806b05901ca627b before the dome cap (Ruling LC item 35, 2026-12-22); relations was 0x817a9f2ba9d04d06, belief was 0x8b7965b37782f558, urban was 0xae38b764eaebde4a before Ruling KI (`hypsometry_ki`, 2026-12-14); relations was 0x2d044a5653379b22 before Ruling JN (`lake_inflow_fill`, 2026-12-07); relations was 0x817a9f2ba9d04d06, belief was 0xcdc3d53af3edf90c before Ruling IU item 4 (`volc.cinder_floor_cull`, 2026-12-05); relations/belief/urban were 0x7f6b4249d89dc76e/0xd034ff1891762c82/0x997592b15a165b93 before Ruling IU item 1 (`geology_karst`, `geology_carve`, 2026-12-05); relations/belief/urban were 0x7e5980ee247c3f6c/0x7cefe15bb3737913/0x8c8dd7f794b93cfb before Ruling IQ (`passes.glacial_ela`, `tect.orogen_gully_irregular`, 2026-12-01); relations/belief/urban were 0x910d3ef7c3a4b9b4/0x33938a01ccfdb653/0x66005958b27d242d before Ruling IL (`hypsometry_il`, 2026-11-29); relations/belief/urban were 0x3ac15c5cd79fc9ea/0x3aacc7914c94a3a9/0x211698b3913b3736 before Ruling IJ (`hypsometry_climate`, 2026-11-29); relations/belief/urban were 0x28442e35b1f5b3e4/0x27d454633c74c338/0x5bda04668d7e457f before Ruling II (`hypsometry_ii`, 2026-11-29); belief was 0xca54ce531b72e6be before the cut-end road join (`join_cut_end`, 2026-11-29); relations/belief/urban were 0x84908c2e4341b045/0xe6a9c895f9b30bfb/0xb44a83863c246f57 before Ruling IH (`hypsometry_earth`, 2026-11-29); relations/belief/urban were 0xdb6ce5cccbbc7ed5/0x0a6c8afc3eb94948/0xdca8fb6659875046 before Ruling IE (`peak_earth`, 2026-11-29); relations/belief/urban were 0xdd7d14c4ee1574e2/0xc2bab8e3aa39382a/0x9bf166025805c3e6 before Ruling IC item 8 (the harness resolving the peak, `peak_auto`, 2026-11-28); belief was 0xe545a6c0eb51c586 before finding F27's `civ.junction_settlements` (2026-11-22); relations was 0xc032ba3377baa820 before Ruling GO's `civ.border_friction` (2026-11-22); relations was 0x6b771821a86a245e belief was 0xbc43116c68ac64ea urban was 0x91431e5dd71f3c6a before finding F36's `civ.site_map_terms` (2026-11-22); relations/belief/urban were 0x55db3ca0231c44e2/0x6f79ab7f640e6f95/0xcd45a008cc910e2c (before Ruling FI, 2026-11-16); relations/belief/urban were 0x2a994baba485c16c/0x8a772a3a55321df4/0xe53bc064b3b5f482 (before Ruling FF items 5 and 6, 2026-11-16); relations/belief/urban were 0xd0cd14acead8da53/0xe60cd6c454ec55c7/0xa428d6a618da14f4 (before Ruling EX, 2026-11-15); then 0x43b6f41bea22716a/0x4598a36380b3cc31/0xa577d9a65aed71d9 (before Ruling EV's basin routing); 22 settlements, 15 pairs, 3 towns, 10294 buildings (were 22, 15, 3, 11704); belief was 0xa5e8c055ab619277 before the 2026-11-13 follow-up (track join to the same destination, usage floor); relations/belief/urban were 0x43b6f41bea22716a/0xc9cfdca4bd960371/0x4cc890a40db80c52 with `civ.merge_ways` off on 8f1740ef (before Ruling EU item 1), and 0x9d12a1bae5f5f7f1/0xb39ae1280ae08580/0xfd771fc7cf33d0d8 (22 settlements, 15 pairs, 3 towns, 13768 buildings) in the table before that, moved by an earlier ruling (not bisected); urban was 0x20c886252478cac2 before Ruling CY's rite switch-on; relations/belief were 0x423e55d58efe8710/0x9f49f53f1b3df459 before Ruling CX item 4; relations/belief/urban were 0x423e55d58efe8710/0xba99d6473a7da81d/0xa4b581be2526466e before Ruling DB item 3 and Ruling DE; relations was 0xeccfdaedd51c9196 before Small rows 600a7b65's orogen `MIN_LATTICE_CELLS` cap (2026-11-22); belief was 0x416813a58fe875b2 before Small rows 600a7b65's orogen `MIN_LATTICE_CELLS` cap (2026-11-22); urban was 0x76055422d64b4199 before Small rows 600a7b65's orogen `MIN_LATTICE_CELLS` cap (2026-11-22)
    (707, 40075, 24, 0x83fc2cde5ba874d6, 0x4a65de4268997b28, 0xd2c956c033fe0e06, 0x9a52cb8f9f3048c1), // relations was 0x549c9b8c9182b6db before the volcano and sea switch-on (2026-12-27); relations was 0x7faf474e7afcf8dd, belief was 0xf49e8ac95c59046b before R1.5 C-7 (2026-12-27); relations was 0x5ae6f480d72db065, belief was 0x989d00c78d7717d4, urban was 0xf240692676ac18b4 before R1.5 SW-2 (2026-12-23); relations was 0xafe64ade021e8baa, belief was 0xf5141e330bf0196d, urban was 0x13fed88da86a5b86 before R1.5 LC-32 and OG-11 (2026-12-23); relations was 0x5bc7a7b09e2a2dd2, belief was 0xbb56f94d09de10e9, urban was 0xb5dc3e390c4e38f0 before R1.5 SW-1 (2026-12-23); belief was 0xcbeadabed953b107 before the seam fix (RX-07 and RX-08, Ruling LC item 32, 2026-12-22); relations was 0x18d2492de68c3e9b, belief was 0xe44d6d7b23a64f93, urban was 0x2a739684a303c08d before Ruling KI (`hypsometry_ki`, 2026-12-14); relations was 0x8a0ec4edfe56e93c, belief was 0x8bca37f4723626f0, urban was 0x20a3ae988a0c445a before Ruling IU item 4 (`volc.cinder_floor_cull`, 2026-12-05); relations/belief/urban were 0x88597bbf58e46cf2/0x4de9f058c4fd14ab/0xafba790358758092 before Ruling IU item 1 (`geology_karst`, `geology_carve`, 2026-12-05); relations/belief/urban were 0x82eab896e2043be0/0xf54536eb9ceea190/0x01e49644e70c5491 before Ruling IQ (`passes.glacial_ela`, `tect.orogen_gully_irregular`, 2026-12-01); relations/belief/urban were 0x9415fdbbcd56a73e/0x314b7a8732173991/0x4474fd49abbb039b before Ruling IL (`hypsometry_il`, 2026-11-29); relations/belief/urban were 0xa563c3341b9371d2/0xdaf086afceb5a071/0xde0738d254360ce6 before Ruling IJ (`hypsometry_climate`, 2026-11-29); relations/belief/urban were 0xbc8510e7e646add3/0x9ad7802b21243471/0x8dc82de5b4da9bd6 before Ruling II (`hypsometry_ii`, 2026-11-29); belief was 0x5b8a2ba5b24dd3bd before the cut-end road join (`join_cut_end`, 2026-11-29); relations/belief/urban were 0x7aac7685755492a6/0x577b8236bbfc51e9/0xa370cae4b1221e76 before Ruling IH (`hypsometry_earth`, 2026-11-29); relations/belief/urban were 0x4ec032a0d8935d42/0x913939cdbbf77ae3/0x0e7b052e793556c5 before Ruling IE (`peak_earth`, 2026-11-29); relations/belief/urban were 0x69fa674ca400b84c/0xaf0150cba267a08c/0x1397fd078c5bfd4f before Ruling IC item 8 (the harness resolving the peak, `peak_auto`, 2026-11-28); relations was 0x0d3124ae1a8e7ec0 belief was 0xe1ef92d27f7b232f before finding F27's `civ.junction_settlements` (2026-11-22); relations was 0x33b0aef9bd56c8c4 before Ruling GO's `civ.border_friction` (2026-11-22); relations was 0xc90f5db23cc04fa1 belief was 0xe39b79c81610841b urban was 0xfb08d837400b9a38 before finding F36's `civ.site_map_terms` (2026-11-22); relations/belief/urban were 0xfdc388b430ca49ac/0xf0080db1571c0cb8/0x56cd9140339f77d7 (before Ruling FI, 2026-11-16); relations/belief/urban were 0x72bdb5bfca9f1706/0xd3911bd73dfae8f3/0xa38a0bbdf33d894a (before Ruling FF items 5 and 6, 2026-11-16); relations/belief/urban were 0x9944a09fb9fc7168/0x4c5973016f2781eb/0x6bfc4b914576ed2d (before Ruling EX, 2026-11-15); then 0xf155e6dd4d749e4d/0x4fa779a652e7f54d/0xd2cfbb3193cf1eef (before Ruling EV's basin routing); 22 settlements, 276 pairs, 3 towns, 9611 buildings (were 22, 276, 3, 11818); belief was 0x57b4f5b8412346ed before the 2026-11-13 follow-up (track join to the same destination, usage floor); relations/belief/urban were 0xf155e6dd4d749e4d/0x738e7032f116ad22/0xa103676947cdceb7 with `civ.merge_ways` off on 8f1740ef (before Ruling EU item 1), and 0x29046a3e34121ef0/0x118ab41efa3bb7c6/0xa06aaa6f12832853 (22 settlements, 276 pairs, 3 towns, 13159 buildings) in the table before that, moved by an earlier ruling (not bisected); urban was 0xcef0e234416caaa9 before Ruling CY's rite switch-on; relations/belief were 0xad2e2e0b81d07e01/0x4654513f79d40be8 before Ruling CX item 4; relations/belief/urban were 0xad2e2e0b81d07e01/0xecdab5f5a35d34e2/0xd6f2d571cefe4841 before Ruling DB item 3 and Ruling DE; relations was 0x7738e540c6420457 before Small rows 600a7b65's orogen `MIN_LATTICE_CELLS` cap (2026-11-22); belief was 0xbce21b8475e3f8db before Small rows 600a7b65's orogen `MIN_LATTICE_CELLS` cap (2026-11-22); urban was 0xb8b1cf518bff3188 before Small rows 600a7b65's orogen `MIN_LATTICE_CELLS` cap (2026-11-22)
    (24601, 800, 6, 0x12ad5407c90b2d2f, 0x76becc8e299416eb, 0xaa531fb545005903, 0xf752f3762c41a068), // relations was 0xaf042485b3f6a60e, belief was 0x0f1f0bd571e0e332, urban was 0x5e23ab3eb5761276 before R1.5 C-7 (2026-12-27); relations was 0x85571d83ba646fe3, belief was 0xf68a62313816935e, urban was 0xd54ff284d9181450 before R1.5 SW-2 (2026-12-23); relations was 0x3262bb05ca7eeb8f, belief was 0x160cd7515bee73ea, urban was 0x9541e860e11f5f1c before R1.5 SW-1 (2026-12-23); belief was 0x22f18cefe97771d2 before the maths calls (FX-10b/c, Ruling LC item 37, 2026-12-22); relations was 0x46d609e97abf2a82 before the dome cap (Ruling LC item 35, 2026-12-22); relations was 0x953e20e48d31af03, belief was 0x3c23b866bc1940ea, urban was 0x2e48688277d7d77f before Ruling KI (`hypsometry_ki`, 2026-12-14); relations was 0x828111fba043d72a, belief was 0x086f77f60f355e62, urban was 0xab6727f270e79fb8 before Ruling IU item 4 (`volc.cinder_floor_cull`, 2026-12-05); relations/belief/urban were 0xdb54e3318832d633/0xfde6481b57791389/0xa371dc694d9735e4 before Ruling IU item 1 (`geology_karst`, `geology_carve`, 2026-12-05); relations/belief/urban were 0x368c0304e202493c/0xd2fe861eeeafe954/0x1aa0e249111c9e8d before Ruling IL (`hypsometry_il`, 2026-11-29); relations/belief/urban were 0x96df85c963f4af67/0xeca702d0f6dd3679/0xe79c5eeb9bdba314 before Ruling IJ (`hypsometry_climate`, 2026-11-29); relations/belief/urban were 0xff9485ca8f7c2a19/0x39e69472966b1810/0x88a95502404da67d before Ruling II (`hypsometry_ii`, 2026-11-29); belief was 0x8a1f8f59de53c05f before the cut-end road join (`join_cut_end`, 2026-11-29); relations/belief/urban were 0x22b690b9228f2a63/0x7a2a8820c83ef807/0xedcf40bde7bd7fb1 before Ruling IH (`hypsometry_earth`, 2026-11-29); relations/belief/urban were 0x3130ca87a2824b46/0x3c59882a0b0d627c/0xf96e6f4ce6d6a735 before Ruling IE (`peak_earth`, 2026-11-29); relations/belief/urban were 0x22f80b8a3c8846a8/0x20ad10fd2ddb270b/0x26a56a8abb416504 before Ruling IC item 8 (the harness resolving the peak, `peak_auto`, 2026-11-28); belief was 0x358707aaed9c55a8 before finding F27's `civ.junction_settlements` (2026-11-22); relations was 0xddf6ea77bbe76033 before Ruling GO's `civ.border_friction` (2026-11-22); relations was 0x7d9c3c0d81617e41 belief was 0x004b9f6ae49667ed urban was 0x43cdd02a79dbfc78 before finding F36's `civ.site_map_terms` (2026-11-22); belief/urban were 0x84a7007238b8ec6e/0xe774f74f0860ec64 (before Ruling FI, 2026-11-16); relations/belief/urban were 0xc58e9b45179f9572/0x13a46a2e2172d916/0xe6bdf48e2f22b789 (before Ruling FF items 5 and 6, 2026-11-16); relations/belief/urban were 0x3a2d5d25360f6534/0x633d2d6f61a0a71f/0xa842dbcb30835917 (before Ruling EX, 2026-11-15); then 0xb8287f951c8e6323/0x64b7412c15d0c060/0x5f105f67878a28d9 (before Ruling EV's basin routing); 28 settlements, 15 pairs, 3 towns, 11163 buildings (were 28, 15, 3, 13307); belief was 0x3f5daed3d275f9f3, urban was 0x287056b6d1ddff25 before the 2026-11-13 follow-up (track join to the same destination, usage floor); relations/belief/urban were 0xb8287f951c8e6323/0x1265805bfd3488ba/0x3e42112576c0f2a1 with `civ.merge_ways` off on 8f1740ef (before Ruling EU item 1), and 0x8d371cd21f96d1d0/0x90924a2f9b1beba6/0x3a7e32981925c6a8 (28 settlements, 15 pairs, 3 towns, 11825 buildings) in the table before that, moved by an earlier ruling (not bisected); was (24601, 800, 6, 0x12ad5407c90b2d2f, 0xbefe95773005588d, 0x72b0cabcba4b567f, 0x22a8f50c77d0cf82) at 0801fbce; urban was 0x9cd714fae1664329 before Ruling CY's rite switch-on; relations/belief were 0x13d97ff356d62bab/0x07c3d0d1dbe0bd48 before Ruling CX item 4; belief were 0xd788b7866dd5661c before Ruling DB item 3 and Ruling DE
    (24601, 800, 24, 0x83fc2cde5ba874d6, 0x33e5197b6c404ab7, 0x31dedf97244e5944, 0x9b935019531414c6), // relations was 0x3a20cde4df16e9d9, belief was 0xb6e39d5ca634ddbc, urban was 0xc8acd3d9078bba7b before R1.5 C-7 (2026-12-27); relations was 0x15a172094036dec2, belief was 0xfe03f92ee3915a58, urban was 0x6a50baa9f59bde08 before R1.5 SW-2 (2026-12-23); relations was 0xcb9488ed91f686fb, belief was 0xf20551cfc6fb75d3, urban was 0x63928c396723278d before R1.5 SW-1 (2026-12-23); belief was 0xaec7d1cdacf17897 before the maths calls (FX-10b/c, Ruling LC item 37, 2026-12-22); relations was 0x9118322336a620b4 before the dome cap (Ruling LC item 35, 2026-12-22); relations was 0x9ffb9b893ab0d2b4, belief was 0xdf0c408e930b9de3, urban was 0x6738648f558abd55 before Ruling KI (`hypsometry_ki`, 2026-12-14); relations was 0xd13d66cbd76a9ef4, belief was 0xdaff9655fca47508, urban was 0xb123a98df4977899 before Ruling IU item 4 (`volc.cinder_floor_cull`, 2026-12-05); relations/belief/urban were 0xa61f7743775e51ce/0x919c42c8a2064282/0x2b11071ef0cc9d45 before Ruling IU item 1 (`geology_karst`, `geology_carve`, 2026-12-05); relations/belief/urban were 0xe721e59611398ecf/0xfa0b4ef2b9e8709e/0xa62e4253da4dd6b5 before Ruling IL (`hypsometry_il`, 2026-11-29); relations/belief/urban were 0x3e018f573e4aa302/0xfc84c4e6d92300e9/0x70b7611ce82dc359 before Ruling IJ (`hypsometry_climate`, 2026-11-29); relations/belief/urban were 0xa15025cb0fe3ab65/0x283467566db3ad17/0x184bc483a9b1f6b5 before Ruling II (`hypsometry_ii`, 2026-11-29); belief was 0x7f27630b09d5e3c8 before the cut-end road join (`join_cut_end`, 2026-11-29); relations/belief/urban were 0x21fa699738538417/0xc3eaca707ef7adc1/0x26fd569724477b2b before Ruling IH (`hypsometry_earth`, 2026-11-29); relations/belief/urban were 0x1ebea9583459bdab/0xe0caa8d6c67f17ab/0x7ec86084fd5cec78 before Ruling IE (`peak_earth`, 2026-11-29); relations/belief/urban were 0x70834e961d2faaab/0xa999abb3c3b350f3/0x53503f5d48fe57d4 before Ruling IC item 8 (the harness resolving the peak, `peak_auto`, 2026-11-28); belief was 0x31ddd87493dcc818 before finding F27's `civ.junction_settlements` (2026-11-22); relations was 0x0f1798bcd7b20c2c before Ruling GO's `civ.border_friction` (2026-11-22); relations was 0x4af9c43989e67eed belief was 0xc51167ac33132105 urban was 0xd92f9b4df19dd5bd before finding F36's `civ.site_map_terms` (2026-11-22); relations/belief/urban were 0x513f845554cef410/0x7498dd898bbeb437/0x9b49a0a21f416a17 (before Ruling FI, 2026-11-16); relations/belief/urban were 0x261da3bdc0843f59/0x85093bc00a3f14b4/0x62feb3f6a92dd361 (before Ruling FF items 5 and 6, 2026-11-16); relations/belief/urban were 0x4167918ac1875d8b/0xa5506a43819ef994/0x5f682e4c13ca10f9 (before Ruling EX, 2026-11-15); then 0x4cdc4375e60f2a5f/0x00cd85280dc5f901/0x36af719124f71b63 (before Ruling EV's basin routing); 28 settlements, 276 pairs, 3 towns, 9944 buildings (were 28, 276, 3, 13986); belief was 0xf3fbb6dcf17309c3 before the 2026-11-13 follow-up (track join to the same destination, usage floor); relations/belief/urban were 0x4cdc4375e60f2a5f/0xcc8766477447170c/0x7f17ac230eb8b4e0 with `civ.merge_ways` off on 8f1740ef (before Ruling EU item 1), and 0x078073a8b3397ea1/0x3c850f7d11797d3d/0x4c24a92a623b85cb (28 settlements, 276 pairs, 3 towns, 12159 buildings) in the table before that, moved by an earlier ruling (not bisected); was (24601, 800, 24, 0x83fc2cde5ba874d6, 0x06380ec2d44607f8, 0x1118b2972ae33d37, 0x0a0accc42b23eb4e) at 0801fbce; urban was 0xa0d2e78175d2deea before Ruling CY's rite switch-on; relations/belief were 0x42c1cb98b9eed7a2/0x817ef18fec84b2ba before Ruling CX item 4; relations/belief were 0xf3ff9e3c33a6830e/0x96e8d875d499e50e before Ruling DB item 3 and Ruling DE
    (24601, 40075, 6, 0x12ad5407c90b2d2f, 0xc455e70168936c77, 0xb7f49218e8a809de, 0xfdd13cf57204d6e0), // relations was 0x84681a4e6f2c7a4b, belief was 0xfac97188a1b56898, urban was 0x2ac0839c11f09ef2 before R1.5 SW-2 (2026-12-23); relations was 0x216f8c356e52b585, belief was 0x1454f3e0041089f8, urban was 0x615de52694a8a6f0 before R1.5 LC-32 and OG-11 (2026-12-23); relations was 0xf8806fc8166a30ad, belief was 0xa148f2580efc7d7f, urban was 0xe4b70a4a528a8b4b before R1.5 SW-1 (2026-12-23); relations was 0x28ffcd02988f20a1 before the seam fix (RX-07 and RX-08, Ruling LC item 32, 2026-12-22); relations was 0x2d44d190c84f41b0, belief was 0xe4271e98a3dfe56c, urban was 0xb9c612921c5d6b6d before Ruling KI (`hypsometry_ki`, 2026-12-14); relations was 0xf6cf1a9d5e375b91 before Ruling JN (`lake_inflow_fill`, 2026-12-07); relations was 0x93df9f97e28e7d6e, belief was 0x90d6b87b7aa581ec, urban was 0xa6617ac4a345d86a before Ruling IU item 4 (`volc.cinder_floor_cull`, 2026-12-05); relations/belief/urban were 0x1b1046fa044be738/0x42cc8fa7d7e438e5/0x8ffa52dcca24005c before Ruling IU item 1 (`geology_karst`, `geology_carve`, 2026-12-05); relations/belief/urban were 0x26ea24351c994253/0xcd3a052528d17e82/0x0682571cadd3d667 before Ruling IQ (`passes.glacial_ela`, `tect.orogen_gully_irregular`, 2026-12-01); relations/belief/urban were 0xf8fa5273d44e2985/0x8fb36b91782914ec/0x81d78203c01b0534 before Ruling IL (`hypsometry_il`, 2026-11-29); relations/belief/urban were 0x5ac0a3955e8c39d3/0x1db324758fcddd6f/0x28b562882cc021e8 before Ruling IJ (`hypsometry_climate`, 2026-11-29); relations/belief/urban were 0xece1d8c7b7a53378/0x5f35e4db7a7cc464/0x08854d4bbf3f918d before Ruling II (`hypsometry_ii`, 2026-11-29); belief was 0x12487fa4b3faa759 before the cut-end road join (`join_cut_end`, 2026-11-29); relations/belief/urban were 0x54206dcba54826ac/0x8bb0fba2afe39835/0xa30a82fdd11d64a3 before Ruling IH (`hypsometry_earth`, 2026-11-29); relations/belief/urban were 0xff9b4ca98d330428/0x4ae3528d599dccef/0x868c7dd5c3a0db2b before Ruling IE (`peak_earth`, 2026-11-29); relations/belief/urban were 0x966362d37c084314/0xd5d76e1f7502fdd1/0x5b0bd8bc13b54735 before Ruling IC item 8 (the harness resolving the peak, `peak_auto`, 2026-11-28); belief was 0x11fe4799ab6b86b3 before finding F27's `civ.junction_settlements` (2026-11-22); relations was 0x010e4cc60fdfd629 before Ruling GO's `civ.border_friction` (2026-11-22); relations was 0x207300d6ef517dff belief was 0x042cbd184c1a843d urban was 0x168830b7c9df0477 before finding F36's `civ.site_map_terms` (2026-11-22); belief/urban were 0x9ea62903bd576a34/0x29841c7d79ac3072 (before Ruling FI, 2026-11-16); relations/belief/urban were 0xdefa73af0a254f79/0xdd95ee169885e361/0x7e8927cd2cc4acb3 (before Ruling FF items 5 and 6, 2026-11-16); relations/belief/urban were 0xc887bd81a195054e/0x5b702b6e12e7e06a/0x2d093d3e12f73067 (before Ruling EX, 2026-11-15); then 0xf810f731d0252247/0x14336b4eae5c5944/0x11345b89c4bd2426 (before Ruling EV's basin routing); 22 settlements, 15 pairs, 3 towns, 9371 buildings (were 22, 15, 3, 9702); relations/belief/urban were 0xf810f731d0252247/0x45dce48a7432ac45/0x1eabba687aca6421 with `civ.merge_ways` off on 8f1740ef (before Ruling EU item 1), and 0x2d629c49fae2daff/0x715dc4f3f78d8fe1/0x0da5a8230ee8d5dd (22 settlements, 15 pairs, 3 towns, 12817 buildings) in the table before that, moved by an earlier ruling (not bisected); urban was 0x528600d735c84d91 before Ruling CY's rite switch-on; relations/belief were 0xce0f10490895e492/0x1a72a4dd95c5a5e6 before Ruling CX item 4; relations/belief/urban were 0xeb486706c835f8a9/0xd022c33f9e00d80d/0x223c45302667d212 before Ruling DB item 3 and Ruling DE; relations was 0xcb0c3585b9988b72 before Small rows 600a7b65's orogen `MIN_LATTICE_CELLS` cap (2026-11-22); belief was 0xd66998774ad1c8eb before Small rows 600a7b65's orogen `MIN_LATTICE_CELLS` cap (2026-11-22); urban was 0x2c9dc9f064233d41 before Small rows 600a7b65's orogen `MIN_LATTICE_CELLS` cap (2026-11-22)
    (24601, 40075, 24, 0x83fc2cde5ba874d6, 0xdfcccc4cfbc66ad7, 0xdeb1407fb456f569, 0xec859deacf8bd74a), // relations was 0xab9d13b0942f81bb, belief was 0x50ebfb6b2310b0b7, urban was 0x6a6584dff8ffb3b6 before R1.5 SW-2 (2026-12-23); relations was 0x915ff441951e0773, belief was 0xe972b476bcacb899, urban was 0x27f754d854a69327 before R1.5 LC-32 and OG-11 (2026-12-23); relations was 0x066f227fd5290592, belief was 0x614c8b04ed12e0f3, urban was 0xc9e0a72930903a95 before R1.5 SW-1 (2026-12-23); relations was 0x4f60ad6e81079659 before the seam fix (RX-07 and RX-08, Ruling LC item 32, 2026-12-22); relations was 0x5089896054c6cc77, belief was 0x7564ab472d74b62f, urban was 0xa54905d53e829775 before Ruling KI (`hypsometry_ki`, 2026-12-14); relations was 0x31d236f1e460840a before Ruling JN (`lake_inflow_fill`, 2026-12-07); relations was 0x67c4365512536200, belief was 0xef9cc64196d5a71b, urban was 0xb1280da1b8183c4e before Ruling IU item 4 (`volc.cinder_floor_cull`, 2026-12-05); relations/belief/urban were 0x763693b836c7ed77/0x9fb88c72ff6102cd/0xd3d9ec8c8a936ce2 before Ruling IU item 1 (`geology_karst`, `geology_carve`, 2026-12-05); relations/belief/urban were 0x1db9e3b98445e49d/0xc870d8b0f48d4eeb/0xba8802260eb4b1f0 before Ruling IQ (`passes.glacial_ela`, `tect.orogen_gully_irregular`, 2026-12-01); relations/belief/urban were 0xb03e16a76a557d04/0x2fa3e83b0bf39a5d/0x315489acec1e0422 before Ruling IL (`hypsometry_il`, 2026-11-29); relations/belief/urban were 0xba12240129866b67/0x9c390f442ecad5b7/0x35e8d75058b77f6b before Ruling IJ (`hypsometry_climate`, 2026-11-29); relations/belief/urban were 0xb886fd5f34fc5284/0x881e5cc24f8ffee2/0x15407dbb65af30d6 before Ruling II (`hypsometry_ii`, 2026-11-29); relations/belief/urban were 0x5ad251a115f8415e/0xb02b7c1be8d0c0bf/0xf8682c00f1bb04c1 before Ruling IH (`hypsometry_earth`, 2026-11-29); relations/belief/urban were 0x49937f32bc7ae32d/0xcbc724520f326518/0x87ab7ee89283ae66 before Ruling IE (`peak_earth`, 2026-11-29); relations/belief/urban were 0x55268c2bb5aae34d/0x4dd71022bdecfd8b/0x2807988cd4523964 before Ruling IC item 8 (the harness resolving the peak, `peak_auto`, 2026-11-28); belief was 0x8f16ab750a290e25 before finding F27's `civ.junction_settlements` (2026-11-22); relations was 0x50a58443bb4f5fea before Ruling GO's `civ.border_friction` (2026-11-22); relations was 0x48bacd1100ce58fd belief was 0xc5b20dd5073321ff urban was 0xf56978793855cc15 before finding F36's `civ.site_map_terms` (2026-11-22); relations/belief/urban were 0x305e811c3bbffa3a/0xfe28e9fc930840d5/0xbc10f4d7c0594106 (before Ruling FI, 2026-11-16); relations/belief/urban were 0xb65c36c084def858/0x81856892a7b354cc/0x1f705234edbc9ec3 (before Ruling FF items 5 and 6, 2026-11-16); relations/belief/urban were 0x1a296cbed9e44c45/0x6bbf85471ce1a7a2/0x52064758fda81084 (before Ruling EX, 2026-11-15); then 0x6044ee9840ef34b7/0x805b2da9e5486f2f/0xca02146933ddc10d (before Ruling EV's basin routing); 22 settlements, 276 pairs, 3 towns, 9460 buildings (were 22, 276, 3, 11785); relations/belief/urban were 0x6044ee9840ef34b7/0x64847be64d52d791/0x2f44ab046704f4fe with `civ.merge_ways` off on 8f1740ef (before Ruling EU item 1), and 0x7b22917fecafbb8f/0x6134dd54aba62fa2/0x04d431a1ff72f901 (22 settlements, 276 pairs, 3 towns, 12821 buildings) in the table before that, moved by an earlier ruling (not bisected); urban was 0x962e576450dcf773 before Ruling CY's rite switch-on; relations/belief were 0xc42b13d64411c63f/0x0ff4132f780ff84a before Ruling CX item 4; relations/belief/urban were 0x64e07d5a5f22394d/0x33cd92fa46de2f7b/0x76edbdb5a9e6180d before Ruling DB item 3 and Ruling DE; relations was 0x6e4c06d697ca776e before Small rows 600a7b65's orogen `MIN_LATTICE_CELLS` cap (2026-11-22); belief was 0x3a7ae691fee6b4e1 before Small rows 600a7b65's orogen `MIN_LATTICE_CELLS` cap (2026-11-22); urban was 0xc2d27d8dd5e8fef0 before Small rows 600a7b65's orogen `MIN_LATTICE_CELLS` cap (2026-11-22)
];

/// Protects: R2-1 (`FH_R2_PLAN.md` M1) moves zero bytes of the roster's
/// religion/government picks, the relations they feed and the three largest
/// towns' buildings on 20 real worlds against the M0 literals recorded before
/// the change, and (since R2-2) that a 100-year belief run equals the
/// re-baselined [`M2_BELIEF`] column. The name is kept because STATUS.md
/// cites it; its belief half is now an M2 pin. Ignored: it generates 20 worlds.
#[test]
#[ignore = "M0/M1 measurement over 20 generated worlds; run alone with --ignored"]
fn fh_r2_m1_moves_zero_bytes_against_m0() {
    let mut rows: Vec<Row> = Vec::new();
    for &seed in SEEDS.iter() {
        for &width in [800u32, 40_075].iter() {
            for &factions in [6i32, 24].iter() {
                let f = fingerprint(seed, f64::from(width), factions);
                // The fixture must reach the code under test.
                assert!(f.settlements > 0, "seed {seed} {width} km: no settlements");
                assert!(f.pairs > 0, "seed {seed} {width} km: no relation pairs");
                assert!(f.towns > 0 && f.buildings > 0, "seed {seed} {width} km: no town layout");
                assert_eq!(f.factions, factions as usize);
                println!(
                    "FHR2 ({seed}, {width}, {factions}, 0x{:016x}, 0x{:016x}, 0x{:016x}, 0x{:016x}), \
                     // {} settlements, {} pairs, {} towns, {} buildings",
                    f.roster, f.relations, f.belief, f.urban, f.settlements, f.pairs, f.towns, f.buildings
                );
                rows.push((seed, width, factions, f.roster, f.relations, f.belief, f.urban));
            }
        }
    }
    let mut moved = Vec::new();
    // Compared with `AT_CURRENT` since R2-3 (2026-10-24): see that table's
    // doc for why `M0`/`M2_BELIEF` no longer describe the app's worlds.
    for (got, want) in rows.iter().zip(AT_CURRENT.iter()) {
        if got != want {
            moved.push(format!("got {got:?} want {want:?}"));
        }
    }
    assert!(moved.is_empty(), "M1/M2: {} of 20 worlds moved:\n{}", moved.len(), moved.join("\n"));
}

/// One world's `UrbanWorld` for `trade_flows`, with no traced river polylines
/// (`trade_flows` does not consult them; `WorldGen::trade_network` passes none
/// either).
fn trade_world<'a>(
    ws: &'a cartalith_engine::WorldState,
    civ: &'a crate::CivData,
    gw: usize,
    gh: usize,
    p: &cartalith_engine::WorldParams,
    seed: i32,
    no_polys: &'a [Vec<(f64, f64)>],
) -> UrbanWorld<'a> {
    UrbanWorld {
        field: &ws.field,
        flow: &ws.flow_discharge,
        water_bodies: &civ.water_bodies,
        order: ws.stream_order.as_deref(),
        river_polys: no_polys,
        gw,
        gh,
        sea_level: ws.sea_level,
        map_width_km: p.map_width_km,
        flow_thresh: cartalith_hydrology::river_flow_thresh(gw, gh, gw, p.map_width_km),
        world_seed: seed,
        river_kind_from_map: false, // FH-R2 pins the reference river-town test (module doc)
        map_water: None,
    }
}

/// FH-R2 R2-2's **M2 coexistence bars** (`FH_R2_PLAN.md` §6, approved by
/// Ruling CJ), measured on the twenty M0 worlds after a 200-year
/// `civ_belief_run` fed by each world's own trade flows:
///
/// - *Hubs hold minorities*: of the settlements in each world's top decile of
///   trade volume (`ceil(n / 10)` by volume, both flow ends counted, ties by
///   index, zero-volume settlements never hubs), **at least 50 %** hold two
///   or more faiths (the unaffiliated slot excluded) each at >= 5 %.
/// - *Isolated villages still converge*: of the settlements with at most one
///   distinct road neighbour and no trade flow, **at least 90 %** hold one
///   affiliation (the unaffiliated slot counted, since an isolated Unclaimed
///   village is wholly unaffiliated) at >= 95 %.
///
/// Both thresholds are the plan's labelled judgements. The populations are
/// printed and asserted non-empty, so a vacuous pass is a failure.
///
/// Protects: that the calibrated R2-2 weights meet the approved bars on real
/// worlds, not only on fixtures.
#[test]
#[ignore = "M2 measurement over 20 generated worlds; run alone with --ignored"]
fn fh_r2_m2_coexistence_bars() {
    use cartalith_civ::belief::RELIGION_NONE;
    let (mut hubs, mut hubs_plural, mut hubs_plural_with_none) = (0usize, 0usize, 0usize);
    let (mut iso, mut iso_fixed) = (0usize, 0usize);
    let (mut all, mut all_plural) = (0usize, 0usize);
    for &seed in SEEDS.iter() {
        for &width in [800u32, 40_075].iter() {
            for &factions in [6i32, 24].iter() {
                let (ws, mut civ, gh, p) = generate_world_with(seed, f64::from(width), factions, GW, Some(false));
                let no_polys: Vec<Vec<(f64, f64)>> = Vec::new();
                let flows = {
                    let uw = trade_world(&ws, &civ, GW, gh, &p, seed, &no_polys);
                    harness_flows(&civ, &uw)
                };
                civ.civ_belief_run(200, &flows);
                let n = civ.settlements.len();
                assert_eq!(civ.belief.len(), n, "the run covers every settlement");
                let mut vol = vec![0.0f64; n];
                for f in flows.iter() {
                    if f.from < n && f.to < n && f.from != f.to && f.volume > 0.0 {
                        vol[f.from] += f.volume;
                        vol[f.to] += f.volume;
                    }
                }
                let mut nb: Vec<std::collections::BTreeSet<usize>> = vec![Default::default(); n];
                for w in civ.ways.iter() {
                    if w.a_idx != w.b_idx && w.a_idx < n && w.b_idx < n {
                        nb[w.a_idx].insert(w.b_idx);
                        nb[w.b_idx].insert(w.a_idx);
                    }
                }
                let faiths = |i: usize, with_none: bool| -> usize {
                    civ.belief[i]
                        .share
                        .iter()
                        .enumerate()
                        .filter(|&(r, &v)| (with_none || r != RELIGION_NONE) && v >= 0.05)
                        .count()
                };
                let mut order: Vec<usize> = (0..n).filter(|&i| vol[i] > 0.0).collect();
                order.sort_by(|&a, &b| vol[b].partial_cmp(&vol[a]).unwrap().then(a.cmp(&b)));
                let k = n.div_ceil(10).min(order.len());
                let (mut wh, mut whp) = (0usize, 0usize);
                for &i in order.iter().take(k) {
                    wh += 1;
                    if faiths(i, false) >= 2 {
                        whp += 1;
                    }
                    if faiths(i, true) >= 2 {
                        hubs_plural_with_none += 1;
                    }
                }
                let (mut wi, mut wif) = (0usize, 0usize);
                for i in 0..n {
                    if faiths(i, false) >= 2 {
                        all_plural += 1;
                    }
                    if nb[i].len() <= 1 && vol[i] == 0.0 {
                        wi += 1;
                        let top = civ.belief[i].share.iter().copied().fold(0.0f64, f64::max);
                        if top >= 0.95 {
                            wif += 1;
                        }
                    }
                }
                all += n;
                println!(
                    "M2 seed {seed} {width} km {factions} f: {n} settlements, {} flows; hubs {whp}/{wh} \
                     plural; isolated {wif}/{wi} converged",
                    flows.len()
                );
                hubs += wh;
                hubs_plural += whp;
                iso += wi;
                iso_fixed += wif;
            }
        }
    }
    let hub_pct = 100.0 * hubs_plural as f64 / hubs.max(1) as f64;
    let iso_pct = 100.0 * iso_fixed as f64 / iso.max(1) as f64;
    println!(
        "M2 TOTAL: hubs {hubs_plural}/{hubs} = {hub_pct:.1} % plural (>= 2 faiths at >= 5 %; \
         {hubs_plural_with_none}/{hubs} counting the unaffiliated slot); isolated {iso_fixed}/{iso} = \
         {iso_pct:.1} % converged (>= 95 %); all settlements plural {all_plural}/{all}"
    );
    assert!(hubs > 0 && iso > 0, "both populations must be non-empty: hubs {hubs}, isolated {iso}");
    assert!(hub_pct >= 50.0, "hub bar: {hub_pct:.1} % < 50 %");
    assert!(iso_pct >= 90.0, "isolated-village bar: {iso_pct:.1} % < 90 %");
}

/// Protects: FH-R2 R2-2's **M2 cost bar** (`FH_R2_PLAN.md` §6): a 100-year
/// `civ_belief_run` (seed plus 100 steps, re-seeded each run by clearing the
/// layer), median with min..max over five runs, run alone, against the
/// pre-R2-2 median measured on the same worlds at `b769ad0f` (STATUS.md's R2-2
/// entry). Prints the trade-flow match's own cost separately, because the
/// `#[func]` now computes it once per run. No assertion: a timing is a
/// measurement to read, not a pin (`MISTAKES.md`, "Quote a timing").
#[test]
#[ignore = "M2 timing; run alone with --ignored --release"]
fn fh_r2_m2_belief_cost() {
    for &gw in [GW, 1024].iter() {
        let (ws, mut civ, gh, p) = generate_world(12345, 800.0, 24, gw);
        let no_polys: Vec<Vec<(f64, f64)>> = Vec::new();
        let mut tf = Vec::new();
        let mut flows = Vec::new();
        {
            let uw = trade_world(&ws, &civ, gw, gh, &p, 12345, &no_polys);
            for _ in 0..5 {
                let t0 = std::time::Instant::now();
                flows = harness_flows(&civ, &uw);
                tf.push(t0.elapsed().as_secs_f64() * 1e3);
            }
        }
        let mut tb = Vec::new();
        for _ in 0..5 {
            civ.belief.clear();
            let t0 = std::time::Instant::now();
            civ.civ_belief_run(100, &flows);
            tb.push(t0.elapsed().as_secs_f64() * 1e3);
        }
        tf.sort_by(|a, b| a.partial_cmp(b).unwrap());
        tb.sort_by(|a, b| a.partial_cmp(b).unwrap());
        println!(
            "COST gw {gw}: {} settlements, {} flows; belief run median {:.3} ms ({:.3}..{:.3}); \
             trade_flows median {:.3} ms ({:.3}..{:.3})",
            civ.settlements.len(),
            flows.len(),
            tb[2],
            tb[0],
            tb[4],
            tf[2],
            tf[0],
            tf[4]
        );
    }
}

/// The relations and belief fingerprints of one civ as it stands (roster,
/// custom religions and all): what FH-R2 R2-3's M5 bar compares.
fn relations_and_belief(civ: &mut crate::CivData, gh: usize, wrap: bool, flows: &[TradeFlow]) -> (u64, u64) {
    let cultures: Vec<&str> = civ.faction_roster.0.iter().map(|e| e.culture.as_str()).collect();
    let religions: Vec<&str> = civ.faction_roster.engine_religions(&civ.religions);
    let input = FactionRelationsInput {
        faction_count: civ.faction_roster.0.len(),
        gw: GW,
        gh,
        territory: Some(&civ.territory),
        cultures: &cultures,
        religions: &religions,
        wrap_x: wrap,
    };
    let empty = cartalith_civ::FactionAggregates {
        by_faction: Vec::new(),
        max_pop: 0.0,
        max_trade_volume: 0.0,
        max_territory_km2: 0.0,
        max_settlement_count: 0,
        world_mean_resource: Default::default(),
        world_mean_terrain: Default::default(),
    };
    let mut h = Fnv::new();
    for r in civ_faction_relations(&input, &empty).pairs.iter() {
        h.eat_str(&format!("{r:?}"));
    }
    let rel = h.0;
    civ.belief.clear();
    civ.civ_belief_run(100, flows);
    let mut h = Fnv::new();
    for s in civ.belief.iter() {
        for v in s.share.iter() {
            h.eat(&v.to_bits().to_le_bytes());
        }
    }
    (rel, h.0)
}

/// FH-R2 R2-3's **M5 bar** (`FH_R2_PLAN.md` §6): a custom religion whose
/// axis values equal its base's profile is byte-identical to its base in the
/// belief and relations fingerprints, and changing one belief-read axis moves
/// the belief run (and nothing the axes do not feed: relations). Over the
/// five seeds at 800 km with 24 factions, faction 1 is re-pointed at a custom
/// religion based on its own default religion, three ways: unedited; with
/// exclusivity explicitly set to the base's own value (a table is built and
/// must still equal the base bit for bit); with membership set to `birth`.
/// The recorded-only axes (object, locus, institution) are set on the third
/// variant's twin to show they move nothing. Ignored: it generates 5 worlds.
///
/// Protects: Q6's "base plus overrides" default is identity for an unedited
/// or base-equal custom religion, and the override actually reaches the run.
#[test]
#[ignore = "M5 measurement over 5 generated worlds; run alone with --ignored"]
fn fh_r2_m5_custom_axes() {
    use cartalith_civ::religion_library::custom_religion_key;
    use cartalith_civ::religion_profile::{
        religion_profile, AxisOverrides, Institution, Locus, Membership, WorshipObject,
    };
    let (mut moved, mut worlds) = (0usize, 0usize);
    for &seed in SEEDS.iter() {
        let (ws, mut civ, gh, p) = generate_world(seed, 800.0, 24, GW);
        let no_polys: Vec<Vec<(f64, f64)>> = Vec::new();
        let flows = {
            let uw = trade_world(&ws, &civ, GW, gh, &p, seed, &no_polys);
            harness_flows(&civ, &uw)
        };
        let base_key = civ.faction_roster.0[1].religion.clone();
        let base = religion_profile(&base_key).expect("faction 1 holds a faith with a profile");
        let held = civ.settlements.iter().filter(|s| s.placement.faction == 1).count();
        assert!(held > 0, "seed {seed}: faction 1 holds no settlement, the fixture proves nothing");
        let plain = relations_and_belief(&mut civ, gh, p.world, &flows);
        let id = civ.religions.create("Harness Variant", &base_key, (1, 2, 3), "").unwrap();
        let key = custom_religion_key(id);
        {
            let crate::CivData { faction_roster, religions, .. } = &mut civ;
            assert!(faction_roster.set_religion(1, &key, religions));
        }
        let unedited = relations_and_belief(&mut civ, gh, p.world, &flows);
        civ.religions
            .set_axes(id, AxisOverrides { exclusivity: Some(base.exclusivity), ..Default::default() })
            .unwrap();
        let same_value = relations_and_belief(&mut civ, gh, p.world, &flows);
        let recorded_only = AxisOverrides {
            object: Some(WorshipObject::Animism),
            locus: Some(Locus::Portable),
            institution: Some(Institution::Specialist),
            ..Default::default()
        };
        civ.religions.set_axes(id, recorded_only).unwrap();
        let recorded = relations_and_belief(&mut civ, gh, p.world, &flows);
        // A membership the base does not already have.
        let m = if base.membership == Some(Membership::Birth) { Membership::Universal } else { Membership::Birth };
        civ.religions.set_axes(id, AxisOverrides { membership: Some(m), ..Default::default() }).unwrap();
        let changed = relations_and_belief(&mut civ, gh, p.world, &flows);
        println!(
            "M5 seed {seed} base {base_key} ({held} settlements): plain {:016x}/{:016x} unedited {:016x} \
             same-value {:016x} recorded-only {:016x} membership={m:?} {:016x}",
            plain.0, plain.1, unedited.1, same_value.1, recorded.1, changed.1
        );
        assert_eq!(unedited, plain, "seed {seed}: an unedited custom religion moved");
        assert_eq!(same_value, plain, "seed {seed}: an override equal to the base moved");
        assert_eq!(recorded, plain, "seed {seed}: a recorded-only axis moved");
        assert_eq!(changed.0, plain.0, "seed {seed}: relations read no axis");
        worlds += 1;
        if changed.1 != plain.1 {
            moved += 1;
        }
    }
    println!("M5 TOTAL: membership override moved the belief run on {moved} of {worlds} worlds");
    assert_eq!(moved, worlds, "the override must reach every world's run");
}

/// FH-R2 R2-6's measurement (`FH_R2_PLAN.md` R2-6: "belief runs only"). The
/// plan names no numeric bar for S6; the bars below are **labelled
/// judgements** on the research document's direction ("persecution raises
/// minority out-flow, tolerant regimes lower it"): with every faction given
/// the same policy, the mean minority share after 200 years -- per settlement,
/// the share held by faiths other than its ruler's state religion and the
/// unaffiliated, over settlements whose ruler has a state religion -- must
/// order persecuting < exclusive establishment < plural. Tolerant
/// establishment is printed, not ordered (its two halves push opposite ways).
/// The all-plural case is the M1 harness's belief column (0 bytes moved, by
/// control flow: no table is built). Five seeds, 800 km, 24 factions.
///
/// Protects: the policy reaches real worlds' runs, in the stated direction.
#[test]
#[ignore = "R2-6 measurement over 5 generated worlds; run alone with --ignored"]
fn fh_r2_m6_policy_bars() {
    use cartalith_civ::belief::{religion_index, RELIGION_NONE};
    use cartalith_civ::religious_policy::CIV_RELIGIOUS_POLICIES;
    let mut means = Vec::new();
    for (key, _) in CIV_RELIGIOUS_POLICIES {
        let (mut sum, mut n) = (0.0f64, 0usize);
        for &seed in SEEDS.iter() {
            let (ws, mut civ, gh, p) = generate_world(seed, 800.0, 24, GW);
            let no_polys: Vec<Vec<(f64, f64)>> = Vec::new();
            let flows = {
                let uw = trade_world(&ws, &civ, GW, gh, &p, seed, &no_polys);
                harness_flows(&civ, &uw)
            };
            for f in 1..civ.faction_roster.0.len() {
                assert!(civ.faction_roster.set_field(f, "religious_policy", key));
            }
            civ.civ_belief_run(200, &flows);
            let states: Vec<Option<usize>> = civ
                .settlements
                .iter()
                .map(|s| {
                    let e = civ.faction_roster.0.get(s.placement.faction.max(0) as usize)?;
                    religion_index(civ.religions.engine_key(&e.religion)).filter(|&r| r != RELIGION_NONE)
                })
                .collect();
            for (i, st) in states.iter().enumerate() {
                let Some(state) = *st else { continue };
                let share = &civ.belief[i].share;
                let minority: f64 =
                    share.iter().enumerate().filter(|&(r, _)| r != state && r != RELIGION_NONE).map(|(_, v)| v).sum();
                sum += minority;
                n += 1;
            }
        }
        assert!(n > 0, "no settlement with a state religion");
        let mean = sum / n as f64;
        println!("M6 policy {key}: mean minority share {mean:.5} over {n} settlements (5 seeds)");
        means.push(mean);
    }
    let (plural, _tolerant, exclusive, persecuting) = (means[0], means[1], means[2], means[3]);
    assert!(persecuting < exclusive && exclusive < plural, "{means:?}");
}

/// FH-R2 S3a's **M3 bars** (`FH_R2_PLAN.md` §6), first measured for R2-4
/// with the rite built but not switched on, and re-run on 2026-10-25 for the
/// switch itself (Ruling CY item 1: `urban_layouts` now passes
/// `CivData::town_faith`). Over **every** settlement of five seeds x
/// {800 km, 40 075 km} x 24 factions, each town is laid out twice, with no
/// faith (the pre-switch call) and with the app's faith, and compared.
///
/// The no-rite and the four-rite populations are built here, since fresh
/// rosters only reach the temple and shrine religions: faction 1 is set to no
/// religion, 2 to `flame_creed` (a religion whose form is S4's), 3 to
/// `revealed_law` (mosque) and 4 to `one_god` (church, the medieval default).
///
/// - A town whose faction religion maps to no rite of its own (unaffiliated,
///   Unclaimed, or a religion without a building form yet) must be
///   **byte-identical** in buildings and faith sites -- it takes the same
///   call by control flow.
/// - Every other town's faith sites may differ **only in rite and its
///   consequences** (name, built form): the same count (still
///   `clamp(round(households/500), 1, 4)`), the same centres, ids and
///   churchyard parcels, and **byte-identical parcels**. Its buildings may
///   move, and every building that appears or vanishes must have its centroid
///   inside a site's building or open precinct polygon, before or after: the
///   only place `build_faith_sites` clears a house besides the (unchanged)
///   churchyard parcels. The count of moved houses not so explained is
///   asserted zero, and the count of moved houses non-zero (or the check
///   would measure nothing).
///
/// The JS-captured urban goldens are the third M3 bar and live in
/// `cartalith-urban` / `golden_parity_urban_adapter.rs`, which never set a
/// faith; the workspace suite running them unchanged is that bar.
///
/// Protects: S3a changes the rite and nothing else about a town.
#[test]
#[ignore = "M3 measurement over 10 generated worlds; run alone with --ignored"]
fn fh_r2_m3_rite_only() {
    use cartalith_civ::urban_adapter::{um_place_context_with, Building, PlaceOverrides, UrbanLayout, Vec2};
    // Area centroid and even-odd point-in-polygon: the two tests
    // `build_faith_sites` clears houses by (`poly_centroid`, `point_in_poly`
    // in `cartalith-urban`'s `geom`, which this crate does not depend on).
    /// The area centroid of polygon `p` (shoelace form); a polygon of near-zero area has no centroid of its own, see the fallback below.
    fn centroid(p: &[Vec2]) -> Vec2 {
        let (mut a, mut cx, mut cy) = (0.0f64, 0.0f64, 0.0f64);
        for i in 0..p.len() {
            let (u, v) = (p[i], p[(i + 1) % p.len()]);
            let k = u.x * v.y - v.x * u.y;
            a += k;
            cx += (u.x + v.x) * k;
            cy += (u.y + v.y) * k;
        }
        if a.abs() < 1e-12 {
            let n = p.len().max(1) as f64;
            return Vec2::new(p.iter().map(|q| q.x).sum::<f64>() / n, p.iter().map(|q| q.y).sum::<f64>() / n);
        }
        Vec2::new(cx / (3.0 * a), cy / (3.0 * a))
    }
    /// Whether point `c` is inside polygon `p`, by the even-odd (crossing-number) rule.
    fn inside(c: Vec2, p: &[Vec2]) -> bool {
        let mut hit = false;
        let mut j = p.len().wrapping_sub(1);
        for i in 0..p.len() {
            let (a, b) = (p[i], p[j]);
            if (a.y > c.y) != (b.y > c.y) && c.x < (b.x - a.x) * (c.y - a.y) / (b.y - a.y) + a.x {
                hit = !hit;
            }
            j = i;
        }
        hit
    }
    let under_a_site = |c: Vec2, l: &UrbanLayout| {
        l.faith_sites.iter().any(|s| s.polys.iter().chain(s.open.iter()).any(|p| inside(c, p)))
    };
    let (mut same, mut changed, mut sites_changed, mut builds_moved) = (0usize, 0usize, 0usize, 0usize);
    let (mut houses_moved, mut unexplained) = (0usize, 0usize);
    let mut rites: std::collections::BTreeMap<String, usize> = Default::default();
    let mut moved_by_rite: std::collections::BTreeMap<String, usize> = Default::default();
    for &seed in SEEDS.iter() {
        for &width in [800u32, 40_075].iter() {
            let (ws, mut civ, gh, p) = generate_world(seed, f64::from(width), 24, GW);
            assert!(civ.faction_roster.set_field(1, "religion", "none"));
            assert!(civ.faction_roster.set_field(2, "religion", "flame_creed"));
            assert!(civ.faction_roster.set_field(3, "religion", "revealed_law"));
            assert!(civ.faction_roster.set_field(4, "religion", "one_god"));
            let river_polys = match (ws.stream_order.as_ref(), ws.channels.as_ref()) {
                (Some(order), Some(ch)) => cartalith_hydrology::trace_river_polylines(order, &ch.recv, GW, gh, 1),
                _ => Vec::new(),
            };
            let uw = UrbanWorld {
                field: &ws.field,
                flow: &ws.flow_discharge,
                water_bodies: &civ.water_bodies,
                order: ws.stream_order.as_deref(),
                river_polys: &river_polys,
                gw: GW,
                gh,
                sea_level: ws.sea_level,
                map_width_km: p.map_width_km,
                flow_thresh: cartalith_hydrology::river_flow_thresh(GW, gh, GW, p.map_width_km),
                world_seed: seed,
                river_kind_from_map: false, // FH-R2 pins the reference river-town test (module doc)
        map_water: None,
            };
            for s in civ.settlements.iter() {
                let faith = civ.town_faith(s);
                let plain = run_layout(&um_place_context(&uw, s, &civ.ways), None);
                let app = run_layout(&um_place_context_with(&uw, s, &civ.ways, &PlaceOverrides { faith, ..Default::default() }), None);
                let (Some(a), Some(b)) = (plain, app) else { continue };
                let bld = |l: &UrbanLayout| format!("{:?}", l.buildings);
                match faith {
                    None => {
                        assert_eq!(bld(&a), bld(&b), "seed {seed} {width}: an unaffiliated town moved");
                        assert_eq!(format!("{:?}", a.faith_sites), format!("{:?}", b.faith_sites));
                        same += 1;
                    }
                    Some(r) => {
                        changed += 1;
                        *rites.entry(r.to_string()).or_default() += 1;
                        assert_eq!(a.faith_sites.len(), b.faith_sites.len(), "seed {seed}: site count moved");
                        // `LayoutParcel` has no `Debug`; every field it carries is compared.
                        let par = |l: &UrbanLayout| {
                            l.parcels.iter().map(|q| format!("{:?} {} {} {} {}", q.poly, q.area.to_bits(), q.edge_cls, q.tone.to_bits(), q.district)).collect::<Vec<_>>()
                        };
                        assert_eq!(par(&a), par(&b), "seed {seed}: parcels moved");
                        for (x, y) in a.faith_sites.iter().zip(b.faith_sites.iter()) {
                            assert_eq!((x.center, &x.yard, &x.id), (y.center, &y.yard, &y.id), "seed {seed}: a site moved");
                            assert_eq!(y.faith, r);
                            if x.faith != y.faith {
                                sites_changed += 1;
                            }
                        }
                        if bld(&a) != bld(&b) {
                            builds_moved += 1;
                            *moved_by_rite.entry(r.to_string()).or_default() += 1;
                            let key = |x: &Building| format!("{:?}", x.poly);
                            let ka: std::collections::HashSet<String> = a.buildings.iter().map(key).collect();
                            let kb: std::collections::HashSet<String> = b.buildings.iter().map(key).collect();
                            let only = a
                                .buildings
                                .iter()
                                .filter(|x| !kb.contains(&key(x)))
                                .chain(b.buildings.iter().filter(|x| !ka.contains(&key(x))));
                            for h in only {
                                houses_moved += 1;
                                let c = centroid(&h.poly);
                                if !under_a_site(c, &a) && !under_a_site(c, &b) {
                                    unexplained += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    println!(
        "M3: {same} towns with no rite of their own identical; {changed} towns given a rite {rites:?}; \
         {sites_changed} faith sites changed rite; {builds_moved} of those towns' building lists moved \
         {moved_by_rite:?}; {houses_moved} houses appeared or vanished, {unexplained} not under a site"
    );
    assert!(same > 0 && changed > 0, "both populations must be non-empty");
    assert!(houses_moved > 0, "the fixture must move a house, or the explained-by check measures nothing");
    assert_eq!(unexplained, 0, "every moved house must sit under a place of worship");
}

/// Protects: **The urban column's breakdown** (2026-11-15, the FH-R2 building-count
/// drop: the three largest towns' buildings fell 27 % across the lake runoff
/// share and Ruling EX, `OUTSTANDING_WORK.md`'s "Town placement" row). For
/// each of the 20 harness worlds and each of the three towns
/// [`fingerprint`]'s urban column lays out, it prints one `BLD` line: the
/// placement, the siting proxy's kind and the layout's, whether the layout
/// uses real water, the real river path's point count, the share of the town
/// box's 22 m water mask that is wet, the box's sea share, `pop_target`,
/// housed population (`UrbanLayout::pop`) and its share of the target, the
/// buildings, parcels and street length; then a `BLDROW` per world and a
/// `BLDTOTAL`. Its `BLDTOTAL` buildings equal the sum of the `AT_CURRENT`
/// comments' building counts, the column it explains.
///
/// Environment: `FH_R2_URBAN_FRONT=0` generates with `civ.river_front` off
/// (Ruling EX's placement term and river constraint; the rest of
/// `params::defaults` unchanged); `FH_R2_URBAN_BANK=1` lays the towns out with
/// `urban_riverbank` on, as the app does (the harness passes it off);
/// `FH_R2_URBAN_ONLY=seed/width/factions` runs one world;
/// `FH_R2_URBAN_DEBUG=1` adds a `DBG` line per town: the market, the bridge
/// point, the recorded crossings, the river's first vertices, the street
/// classes and the buildings on each side of the river centreline.
///
/// A measurement, not a gate: it asserts nothing. Run alone in release:
/// `cargo test --release -p cartalith-godot --lib fh_r2_urban_breakdown -- --ignored --nocapture --test-threads 1`.
/// The numbers quoted in `STATUS.md` are in
/// `docs/evidence/town-housing-2026-11-15/fh_r2_breakdown.txt`.
#[test]
#[ignore = "measurement over 20 generated worlds; see the doc comment"]
fn fh_r2_urban_breakdown() {
    let front = std::env::var("FH_R2_URBAN_FRONT").map_or(true, |v| v != "0");
    let bank = std::env::var("FH_R2_URBAN_BANK").is_ok_and(|v| v == "1");
    let debug = std::env::var("FH_R2_URBAN_DEBUG").is_ok_and(|v| v == "1");
    let only = std::env::var("FH_R2_URBAN_ONLY").ok();
    let (mut tot_b, mut tot_pop, mut tot_tgt) = (0usize, 0.0f64, 0.0f64);
    for &seed in SEEDS.iter() {
        for &width in [800u32, 40_075].iter() {
            for &factions in [6i32, 24].iter() {
                if only.as_ref().is_some_and(|o| *o != format!("{seed}/{width}/{factions}")) {
                    continue;
                }
                // `generate_world`'s body with the frontage switch exposed.
                let world = width >= 40_075;
                let gh = crate::reference_grid_h(GW, world);
                let mut p = crate::with_call_args(crate::params::defaults(), seed, f64::from(width), GW, gh);
                p.world = world;
                p.civ.factions = factions;
                p.use_gpu = false;
                p.civ.river_front = front;
                cartalith_engine::resolve_peak(&mut p); // as `generate_world_full` (Ruling IC item 8)
                let ws = cartalith_engine::generate_terrain(&p);
                let (o, w) = crate::coarse_ocean_wind_fields(&ws.field, GW, gh, p.world, ws.sea_level, ws.sea_floor_settled, &p);
                let civ = crate::compute_civilisation(
                    &ws, GW, gh, p.world, p.map_width_km, p.peak_m, p.river_density, &p.civ, &[], None, (&o, &w), None, p.lake_balance, p.lake_inflow_fill,
                );
                let river_polys = match (ws.stream_order.as_ref(), ws.channels.as_ref()) {
                    (Some(order), Some(ch)) => cartalith_hydrology::trace_river_polylines(order, &ch.recv, GW, gh, 1),
                    _ => Vec::new(),
                };
                // The same `UrbanWorld` as `fingerprint`'s.
                let uw = UrbanWorld {
                    field: &ws.field,
                    flow: &ws.flow_discharge,
                    water_bodies: &civ.water_bodies,
                    order: ws.stream_order.as_deref(),
                    river_polys: &river_polys,
                    gw: GW,
                    gh,
                    sea_level: ws.sea_level,
                    map_width_km: p.map_width_km,
                    flow_thresh: cartalith_hydrology::river_flow_thresh(GW, gh, GW, p.map_width_km),
                    world_seed: seed,
                    river_kind_from_map: false,
                    map_water: None,
                };
                let mut order: Vec<usize> = (0..civ.settlements.len()).collect();
                order.sort_by(|&a, &b| civ.settlements[b].pop.cmp(&civ.settlements[a].pop).then(a.cmp(&b)));
                let mut row_b = 0usize;
                for &i in order.iter().take(3) {
                    let s = &civ.settlements[i];
                    let o = cartalith_civ::urban_adapter::PlaceOverrides { faith: civ.town_faith(s), riverbank: bank, ..Default::default() };
                    let ctx = cartalith_civ::urban_adapter::um_place_context_with(&uw, s, &civ.ways, &o);
                    let proxy = cartalith_civ::urban_adapter::um_site_kind_from_terrain(&uw, s.placement.x as f64, s.placement.y as f64);
                    let (wet, sea, rp) = ctx.water.as_ref().map_or((0.0, 0.0, 0), |u| {
                        let n = u.ctx.mask.len() as f64;
                        (u.ctx.mask.iter().filter(|&&m| m != 0).count() as f64 / n, u.sea_frac, u.ctx.river_path.as_ref().map_or(0, |r| r.len()))
                    });
                    let Some(l) = run_layout(&ctx, None) else {
                        println!("BLD {seed}/{width}/{factions} #{i} no layout");
                        continue;
                    };
                    row_b += l.buildings.len();
                    tot_pop += l.pop;
                    tot_tgt += l.pop_target;
                    if debug {
                        debug_line(&l);
                    }
                    println!(
                        "BLD {seed}/{width}/{factions} #{i} at ({},{}) pop {} proxy {proxy} kind {} real {} rpath {rp} rw {:.0} wet {wet:.3} sea {sea:.3} tgt {:.0} housed {:.0} ({:.0}%) bld {} parcels {} street {:.0}",
                        s.placement.x, s.placement.y, s.pop, l.site_kind, l.uses_real_water, l.river_w, l.pop_target, l.pop,
                        100.0 * l.pop / l.pop_target, l.buildings.len(), l.parcels.len(), l.street_len
                    );
                }
                tot_b += row_b;
                // On its own line: the harness's "has been running" notice
                // otherwise lands at the start of the next one.
                println!("\nBLDROW {seed}/{width}/{factions} {row_b}");
            }
        }
    }
    println!("BLDTOTAL {tot_b} housed {tot_pop:.0} target {tot_tgt:.0}");
}

/// [`fh_r2_urban_breakdown`]'s `DBG` line for one layout: which side of the
/// river centreline each building's centroid stands on (by the sign of the
/// cross product with the nearest centreline segment; `L`/`R` are the two
/// sides, not compass directions), the market and its side, the bridge point,
/// the crossings `detect_river_crossings` recorded, the first six river
/// vertices, and each street class's edge count and length.
fn debug_line(l: &cartalith_civ::urban_adapter::UrbanLayout) {
    let mut cls: std::collections::BTreeMap<&str, (usize, f64)> = Default::default();
    for e in &l.edges {
        let c = cls.entry(e.cls).or_default();
        c.0 += 1;
        c.1 += e.a.dist(e.b);
    }
    let side = |q: Vec2| -> i32 {
        let mut best = (f64::INFINITY, 0i32);
        for w in l.river.windows(2) {
            let (a, b) = (w[0], w[1]);
            let ab = b - a;
            let t = (((q - a).x * ab.x + (q - a).y * ab.y) / (ab.x * ab.x + ab.y * ab.y)).clamp(0.0, 1.0);
            let d = q.dist(a + ab * t);
            if d < best.0 {
                best = (d, if ab.x * (q - a).y - ab.y * (q - a).x > 0.0 { 1 } else { -1 });
            }
        }
        best.1
    };
    let (mut left, mut right) = (0, 0);
    for b in &l.buildings {
        let c = b.poly.iter().fold(Vec2::new(0.0, 0.0), |s, v| s + *v) * (1.0 / b.poly.len() as f64);
        if side(c) > 0 {
            left += 1;
        } else {
            right += 1;
        }
    }
    println!(
        "  DBG market ({:.0},{:.0}) side {} bridge_pt {:?} bridges {} ford {} river {:?} edges {:?} blocks {} sides L{left}/R{right}",
        l.market.x,
        l.market.y,
        side(l.market),
        l.bridge_pt.map(|b| (b.x.round(), b.y.round())),
        l.bridges.as_ref().map_or(0, |b| b.len()),
        l.ford.is_some(),
        l.river.iter().map(|v| (v.x.round() as i64, v.y.round() as i64)).take(6).collect::<Vec<_>>(),
        cls.iter().map(|(k, v)| format!("{k}:{}/{:.0}", v.0, v.1)).collect::<Vec<_>>(),
        l.blocks.len(),
    );
}

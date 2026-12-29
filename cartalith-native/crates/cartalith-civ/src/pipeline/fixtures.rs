//! See [`super`]'s line on this module.

use super::{CIV_FACTION_COUNT, CivData, SettlementExplanation, coarse_ocean_wind_fields, compute_civilisation_with};
use crate::{Continent, NamedSettlement, Province, RoadEdge, SeaRoute, SettlementKind, SettlementPlacement, SuitExplanation, TradeBalance, Way, WayType, faction_roster};
use cartalith_engine::params::{self, reference_grid_h, with_call_args};

/// A village `NamedSettlement` of faction 1 at `(x, 0)` with the given `tid` and name and a
/// population of 100; fixture only.
pub fn mk_settlement(tid: u64, x: usize, name: &str) -> NamedSettlement {
    NamedSettlement {
        tid,
        placement: SettlementPlacement {
            x,
            y: 0,
            suit: 0.5,
            faction: 1,
            capital: false,
            kind: SettlementKind::Village,
            coastal: false,
        },
        name: name.to_string(),
        pop: 100,
    }
}

/// A `CivData` holding only the given settlements and claim grid, with every other layer empty
/// and a default-seeded roster, so a timeline test sees nothing it did not put there.
pub fn empty_civ(settlements: Vec<NamedSettlement>, territory: Vec<i32>) -> CivData {
    CivData {
        rock_column: false,
        provinces_follow_terrain: false,
        settlements,
        ways: Vec::new(),
        sea_routes: Vec::new(),
        road_edges: Vec::new(),
        territory,
        provinces: Vec::new(),
        province_list: Vec::new(),
        continents: Vec::new(),
        trade_balances: Vec::new(),
        explanations: Vec::new(),
        water_bodies: Vec::new(),
        next_tid: 1,
        timeline: Vec::new(),
        year: 0,
        dens: Vec::new(),
        faction_roster: faction_roster::FactionRoster::seeded(CIV_FACTION_COUNT as usize),
        religions: Default::default(),
        place_extras: faction_roster::PlaceExtrasTable::default(),
        village_tids: Default::default(),
        belief: Vec::new(),
        belief_seed_key: Vec::new(),
        territory_year: None,
        names_tracked: false,
        places: Default::default(),
    }
}

/// A bare road `Way` between settlement indices `a` and `b` of length `km`, with no geometry:
/// the belief model reads only endpoints and length.
fn way(a: usize, b: usize, km: f64) -> crate::Way {
    crate::Way {
        tid: 0,
        pts: Vec::new(),
        brks: Vec::new(),
        km,
        name: String::new(),
        way_type: crate::WayType::Road,
        a_idx: a,
        b_idx: b,
        hidden: false,
    }
}

/// A two-settlement world, both in faction 1, joined by one 30 km road.
pub fn linked_pair() -> CivData {
    let mut civ = empty_civ(
        vec![mk_settlement(1, 0, "Alpha"), mk_settlement(2, 9, "Beta")],
        vec![0; 4],
    );
    civ.ways = vec![way(0, 1, 30.0)];
    civ
}

/// A `CivData` whose every derived field holds exactly `n` entries, so a
/// merged result says field by field which side it came from. Contents
/// are irrelevant and deliberately uniform — only the count is read.
pub fn tagged(n: usize) -> CivData {
    CivData {
        rock_column: false,
        provinces_follow_terrain: false,
        settlements: (0..n)
            .map(|i| NamedSettlement {
                tid: i as u64 + 1,
                placement: SettlementPlacement {
                    x: i,
                    y: 0,
                    suit: 0.5,
                    faction: 1,
                    capital: false,
                    kind: SettlementKind::Village,
                    coastal: false,
                },
                name: format!("P{i}"),
                pop: 100,
            })
            .collect(),
        ways: (0..n)
            .map(|i| Way {
                tid: i as u64 + 1,
                pts: Vec::new(),
                brks: Vec::new(),
                km: 0.0,
                name: String::new(),
                way_type: WayType::Road,
                a_idx: 0,
                b_idx: 0,
                hidden: false,
            })
            .collect(),
        sea_routes: (0..n)
            .map(|_| SeaRoute { pts: Vec::new(), brks: Vec::new(), km: 0.0, name: String::new() })
            .collect(),
        road_edges: (0..n).map(|_| RoadEdge { a: 0, b: 0, path: Vec::new() }).collect(),
        territory: vec![0; n],
        provinces: vec![0; n],
        province_list: (0..n)
            .map(|i| Province {
                id: i as i32 + 1,
                faction: 1,
                name: String::new(),
                capital_settlement_index: 0,
            })
            .collect(),
        continents: (0..n)
            .map(|i| Continent {
                id: i as i32 + 1,
                name: String::new(),
                cells: 1,
                min_x: 0,
                min_y: 0,
                max_x: 0,
                max_y: 0,
                cx: 0.0,
                cy: 0.0,
                faction: 0,
            })
            .collect(),
        trade_balances: (0..n).map(|_| TradeBalance::default()).collect(),
        explanations: (0..n)
            .map(|_| SettlementExplanation {
                suit: SuitExplanation {
                    x: 0,
                    y: 0,
                    score: 0.0,
                    z: 0.0,
                    terms: Vec::new(),
                    excluded: None,
                },
                elevation: 0.0,
                coast_dist_cells: 0.0,
                coast_reach: 0.0,
                river_order: 0,
                river_reach: 0.0,
                flow: 0.0,
                travel_cost: 0.0,
                biome: 0,
            })
            .collect(),
        water_bodies: vec![0; n],
        next_tid: n as u64 + 1,
        timeline: Vec::new(),
        year: 0,
        dens: vec![0.0; n],
        faction_roster: faction_roster::FactionRoster::seeded(CIV_FACTION_COUNT as usize),
        religions: Default::default(),
        place_extras: faction_roster::PlaceExtrasTable::default(),
        village_tids: Default::default(),
        belief: Vec::new(),
        belief_seed_key: Vec::new(),
        territory_year: None,
        names_tracked: false,
        places: Default::default(),
    }
}

// Fixture tag: every derived field of the "fresh" (just recomputed) `CivData` is built with
// this many entries (see `tagged`), so a field's length says which pass produced it. A
// labelled fixture choice, not an engine value; being different from `OLD` is what makes a
// mixed-up merge visible.
pub const FRESH: usize = 2;

// Fixture tag: the "pre-run" `CivData`'s derived fields hold this many entries. Distinct from
// `FRESH` by construction, so a field's length identifies whose data survived `civ_merge`.
pub const OLD: usize = 1;

/// One 256x192 world, the shipped app's parameters, CPU only.
pub fn world() -> &'static (cartalith_engine::WorldState, cartalith_engine::WorldParams) {
    static W: std::sync::OnceLock<(cartalith_engine::WorldState, cartalith_engine::WorldParams)> =
        std::sync::OnceLock::new();
    W.get_or_init(|| world_of(12345))
}

/// The 256x192 world of `seed`, the shipped app's parameters, CPU only.
pub fn world_of(seed: i32) -> (cartalith_engine::WorldState, cartalith_engine::WorldParams) {
    let mut p = cartalith_engine::params::defaults();
    p.gw = 256;
    p.gh = 192;
    p.tect.seed = seed;
    p.use_gpu = false;
    (cartalith_engine::generate_terrain(&p), p)
}

/// Runs the real `compute_civilisation` over the shared 256x192 fixture world with the given
/// faction cultures (`&[]` = default cultures) and no kept layer. Stays CPU-only because
/// `world()` sets `use_gpu = false`.
pub fn civ(p: &cartalith_engine::WorldParams, cultures: &[&str]) -> CivData {
    civ_on(&world().0, p, cultures)
}

/// [`civ`] over a world of the test's own.
pub(crate) fn civ_on(ws: &cartalith_engine::WorldState, p: &cartalith_engine::WorldParams, cultures: &[&str]) -> CivData {
    let (o, w) = coarse_ocean_wind_fields(&ws.field, p.gw, p.gh, p.world, ws.sea_level, ws.sea_floor_settled, p);
    compute_civilisation_with(
        &|_| {}, ws, p.gw, p.gh, p.world, p.map_width_km, p.peak_m, p.river_density, &p.civ, cultures, None, (&o, &w),
        None, p.lake_balance, p.lake_inflow_fill,
    )
}

/// A settlement's identity across two runs of the pipeline. `tid`s are
/// issued after the recovery pass, per run, so they cannot be compared
/// between a Stable and a recovered run; recovery moves no settlement and
/// renames none, so cell plus name is the same identity `tid` stands for.
pub type Key = (usize, usize, String);

/// Reduces a settlement to `(x, y, name)`, the identity that is comparable across pipeline runs
/// (see `Key`).
pub fn key(s: &NamedSettlement) -> Key {
    (s.placement.x, s.placement.y, s.name.clone())
}

/// Grid width of the drawn planets; a labelled choice, small enough for a debug build.
pub const GW: usize = 64;

/// A generated planet 320 km round with its ground replaced by `ground(x, y)` in height units, its rivers and flow
/// dropped, so that nothing left over from the generation decides a route or a mask. The sea level is the app's.
pub fn drawn_planet(ground: impl Fn(usize, usize) -> f32) -> (cartalith_engine::WorldState, cartalith_engine::WorldParams) {
    let gh = reference_grid_h(GW, true);
    let mut p = with_call_args(params::defaults(), 7, 320.0, GW, gh);
    (p.world, p.use_gpu) = (true, false);
    cartalith_engine::resolve_peak(&mut p);
    let mut ws = cartalith_engine::generate_terrain(&p);
    (ws.channels, ws.stream_order, ws.river_mask, ws.river_floor) = (None, None, None, None);
    ws.field = std::sync::Arc::new((0..GW * gh).map(|i| ground(i % GW, i / GW)).collect());
    ws.flow_discharge = std::sync::Arc::new(vec![0.0; GW * gh]);
    (ws, p)
}

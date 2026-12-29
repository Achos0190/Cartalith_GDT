//! **Generation puts no settlement down beside a living crater** (R1.5 C-12, owner Ruling LC item 62): that every pass of `compute_civilisation`
//! that founds one asks `cartalith_civ::crater_zone`, and that a settlement that stands is left alone. The rule itself is tested where it lives.
//!
//! Not covered here: the timeline's recovery hamlets (`civ_run_collapse_simulation`), which build the same mask with the same [`barred_sites`].

use super::*;
use cartalith_engine::params::{self, reference_grid_h, with_call_args};

/// Grid width of the test world: about a second to generate in a debug build. A labelled choice, as `rock_column_tests`.
const GW: usize = 192;

/// The app's own parameters for a small world `km` wide, with C-12's switch as `on`.
fn params(km: f64, on: bool) -> cartalith_engine::WorldParams {
    let mut p = with_call_args(params::defaults(), 12345, km, GW, reference_grid_h(GW, false));
    p.use_gpu = false;
    p.civ.crater_keep_out = on;
    p
}

fn civ(ws: &cartalith_engine::WorldState, p: &cartalith_engine::WorldParams, keep: Option<KeptCiv>) -> CivData {
    let (o, w) = coarse_ocean_wind_fields(&ws.field, p.gw, p.gh, p.world, ws.sea_level, ws.sea_floor_settled, p);
    compute_civilisation_with(&|_| {}, ws, p.gw, p.gh, p.world, p.map_width_km, p.peak_m, p.river_density, &p.civ, &[], keep, (&o, &w), None, p.lake_balance, p.lake_inflow_fill)
}

/// A stratocone that last erupted in living memory, 24 cells across with its crater's rim 3 cells from the vent, so that the zone is some cells wide.
fn living(at: (usize, usize)) -> cartalith_terrain::PlacedEdifice {
    cartalith_terrain::PlacedEdifice {
        setting: cartalith_terrain::VolcanicSetting::Arc,
        cx: at.0 as f64,
        cy: at.1 as f64,
        r: 12.0,
        h: 0.1,
        kind: Some(cartalith_terrain::EdificeKind::Strato),
        age: 0.0,
        years: Some(20.0),
        crater: Some((0.1, 0.25)),
        rift_bearing: None,
    }
}

/// How many of `c`'s settlements stand within a crater of `table` or 4 km round it (literals: [`living`]'s rim at 3 cells, and 4 km).
fn beside(c: &CivData, table: &[cartalith_terrain::PlacedEdifice], cell_km: f64) -> usize {
    c.settlements.iter().filter(|s| table.iter().any(|v| (v.cx - s.placement.x as f64).hypot(v.cy - s.placement.y as f64) * cell_km <= 3.0 * cell_km + 4.0)).count()
}

/// Protects: each pass that founds a settlement asks the rule **by itself**: the first placement alone, with the junction hamlets, with the villages.
/// Volcanoes stand under what the pass founds, then three cells to each side of it: there the place a town would first take lies outside the zone and the
/// river or shore it is drawn to inside, which a lower suitability alone does not stop (`civ_settle_on_river`, `civ_settle_on_shore`). Without the
/// switch some of each pass stand beside a crater (the premise); with it none does, and there are still places on the map.
/// MUTATIONS: `site_class` back to `&wb.classification` at the first placement, at the junctions and at the villages, one by one;
/// `opts.crater_keep_out` as `false`.
#[test]
fn no_pass_founds_a_settlement_beside_a_living_crater() {
    for (pass, junctions, villages, km) in [("the first placement", false, false, 250.0), ("the junctions", true, false, 800.0), ("the villages", false, true, 800.0)] {
        let mut off = params(km, false);
        let mut ws = cartalith_engine::generate_terrain(&off);
        let cell_km = km / GW as f64;
        (off.civ.junction_settlements, off.civ.villages) = (junctions, villages);
        let mut on = off.clone();
        on.civ.crater_keep_out = true;
        ws.volcanoes = Some(std::sync::Arc::new(Vec::new()));
        let bare = civ(&ws, &off, None);
        let its: Vec<_> = bare.settlements.iter().filter(|s| (junctions || villages) == bare.village_tids.contains(&s.tid)).collect();
        let mut without = 0;
        let d = (3.0 + 4.0 / cell_km).floor() as i64; // the last whole cell inside the zone
        for (dx, dy) in [(0, 0), (d, 0), (-d, 0), (0, d), (0, -d)] {
            // Every third place a time, so that the zones leave room for the rest.
            for third in 0..its.len().min(3) {
                let at = |v: usize, d: i64, n: usize| (v as i64 + d).clamp(0, n as i64 - 1) as usize;
                let table: Vec<_> = its.iter().skip(third).step_by(3).map(|s| living((at(s.placement.x, dx, off.gw), at(s.placement.y, dy, off.gh)))).collect();
                ws.volcanoes = Some(std::sync::Arc::new(table.clone()));
                without += beside(&civ(&ws, &off, None), &table, cell_km);
                let b = civ(&ws, &on, None);
                assert_eq!(beside(&b, &table, cell_km), 0, "{pass}, volcanoes {dx},{dy} from its places ({third}): founded beside a living crater");
                assert!(b.settlements.len() > 5, "{pass}: {} places left", b.settlements.len());
            }
        }
        assert!(without > 0, "premise: {pass} founds nothing by a crater without the rule either");
    }
}

/// Protects: a wide zone moves towns and costs the world none. The class alone drops a town whose best place lies deep inside a zone (`civ_snap_land` looks
/// six cells round); with no suitability there the search takes the next best place on the map instead. A volcano 120 cells across, its
/// crater's rim 15 cells from the vent, stands under the largest town. MUTATION: the suitability of the barred cells left as it was.
#[test]
fn a_wide_zone_costs_the_world_no_town() {
    let mut off = params(250.0, false);
    (off.civ.junction_settlements, off.civ.villages) = (false, false);
    let mut on = off.clone();
    on.civ.crater_keep_out = true;
    let mut ws = cartalith_engine::generate_terrain(&off);
    ws.volcanoes = Some(std::sync::Arc::new(Vec::new()));
    let bare = civ(&ws, &off, None);
    let v = cartalith_terrain::PlacedEdifice { r: 60.0, ..living((bare.settlements[0].placement.x, bare.settlements[0].placement.y)) };
    ws.volcanoes = Some(std::sync::Arc::new(vec![v]));
    assert_eq!(civ(&ws, &on, None).settlements.len(), bare.settlements.len());
}

/// Protects: a civilisation that is kept keeps every place, volcano or not. MUTATION: none of its own; it reads the switch on, with volcanoes under its towns.
#[test]
fn a_settlement_that_stands_is_not_moved_for_a_crater() {
    let mut ws = cartalith_engine::generate_terrain(&params(800.0, false));
    let a = civ(&ws, &params(800.0, false), None);
    ws.volcanoes = Some(std::sync::Arc::new(a.settlements.iter().map(|s| living((s.placement.x, s.placement.y))).collect()));
    let at = |c: &CivData| c.settlements.iter().map(|s| (s.tid, s.placement.x, s.placement.y)).collect::<Vec<_>>();
    let keep = KeptCiv {
        rock_column: a.rock_column,
        seed_villages: false,
        settlements: a.settlements.clone(),
        next_tid: a.next_tid,
        village_tids: a.village_tids.clone(),
        way_tids: crate::timeline::civ_way_tid_index(&a.ways, &a.settlements),
    };
    assert_eq!(at(&civ(&ws, &params(800.0, true), Some(keep))), at(&a), "a settlement that stands was moved or removed");
}

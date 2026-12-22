//! Independent check of C-5 and C-6b, part three (temporary module of the crate's own tests): the towns through the app's own civilisation chain
//! (`compute_civilisation`: its drawn water with the lake floor, the balance and the maar rule, roads, junction hamlets, villages), not the bars' harness.
use crate::fh_r2_baseline::generate_world_tuned;
use cartalith_engine::{WorldParams, WorldState};

fn civ(ws: &WorldState, p: &WorldParams) -> crate::CivData {
    let (o, w) = crate::coarse_ocean_wind_fields(&ws.field, p.gw, p.gh, p.world, ws.sea_level, p);
    crate::compute_civilisation(ws, p.gw, p.gh, p.world, p.map_width_km, p.river_density, &p.civ, &[], None, (&o, &w), None, p.lake_balance, p.lake_inflow_fill)
}
fn tune(p: &mut WorldParams, arche: Option<[f64; 5]>, c5: bool, c6: bool) {
    if let Some(k) = arche {
        p.world_structure = cartalith_engine::WorldStructureParams { enabled: true, continentality: k[0], fragmentation: k[1], tectonic_energy: k[2], ocean_depth: k[3], hotspot_density: k[4] };
        cartalith_engine::apply_world_structure_derivation(p);
    }
    (p.volc.age_weathering, p.crater.own_age) = (c5, c6);
}
fn copy(ws: &WorldState, p: &WorldParams) -> WorldState {
    // `WorldState` is not `Clone`; the generator is deterministic (asserted by the caller).
    let _ = ws;
    cartalith_engine::generate_terrain(p)
}

#[test]
#[ignore = "a measurement"]
fn v_app_towns() {
    let hawaii = Some([0.05, 0.85, 0.25, 0.85, 1.0]);
    let arch = Some([0.15, 0.90, 0.80, 0.30, 0.50]);
    let pick = std::env::var("V_TOWNS").unwrap_or("8,246371".into());
    for (seed, a) in [(8, hawaii), (246371, None), (24601, arch), (4242, None)].into_iter().filter(|w| pick.split(',').any(|s| s == w.0.to_string())) {
        for (what, c5, c6) in [("c5", true, false), ("both", true, true)] {
            let (off, civ_off, _, p) = generate_world_tuned(seed, 800.0, 6, 2048, &|p| tune(p, a, false, false));
            let (on, civ_on, _, _) = generate_world_tuned(seed, 800.0, 6, 2048, &|p| tune(p, a, c5, c6));
            let pos = |c: &crate::CivData| c.settlements.iter().map(|s| (s.placement.x, s.placement.y)).collect::<Vec<_>>();
            let all = |c: &crate::CivData| format!("{:?}|{:?}|{:?}", c.settlements, c.ways, c.sea_routes);
            let near = |v: &[(usize, usize)], q: (usize, usize)| v.iter().any(|&t| (t.0 as f64 - q.0 as f64).hypot(t.1 as f64 - q.1 as f64) <= 3.0);
            let (a0, b0) = (pos(&civ_off), pos(&civ_on));
            println!("AT|{seed}|{what}|{} settlements off, {} on, {} of the on ones within 3 cells of an off one", a0.len(), b0.len(), b0.iter().filter(|&&q| near(&a0, q)).count());
            let diff = [
                ("field", off.field != on.field), ("plate_id", off.plate_id != on.plate_id), ("boundary_mask", off.boundary_mask != on.boundary_mask), ("stress", off.stress_field != on.stress_field),
                ("age", off.age_field != on.age_field), ("resistance", off.resistance_field != on.resistance_field), ("crust", off.crust_field != on.crust_field), ("boundary_type", off.boundary_type != on.boundary_type),
                ("shear", off.shear_field != on.shear_field), ("volcanic", off.volcanic_field != on.volcanic_field), ("impact", off.impact_field != on.impact_field), ("temperature", off.temperature != on.temperature),
                ("rainfall", off.rainfall != on.rainfall), ("flow", off.flow_discharge != on.flow_discharge), ("river_mask", off.river_mask != on.river_mask), ("sea", off.sea_level != on.sea_level),
                ("volcanoes", format!("{:?}", off.volcanoes) != format!("{:?}", on.volcanoes)),
            ];
            println!("AT|{seed}|{what}|differ: {}", diff.iter().filter(|d| d.1).map(|d| d.0).collect::<Vec<_>>().join(" "));
            let mut m = copy(&off, &p);
            assert_eq!(all(&civ(&m, &p)), all(&civ_off), "the off world made twice gives other towns");
            // `on` is made again so its traced rivers can be moved out of it.
            let mut again = Some(copy(&on, &{ let mut q = p.clone(); (q.volc.age_weathering, q.crater.own_age) = (c5, c6); q }));
            for step in ["height and sea level", "+ rock", "+ discharge", "+ climate", "+ volcano table", "+ the traced river lines"] {
                match step {
                    "height and sea level" => (m.field, m.sea_level) = (on.field.clone(), on.sea_level),
                    "+ rock" => (m.volcanic_field, m.resistance_field) = (on.volcanic_field.clone(), on.resistance_field.clone()),
                    "+ discharge" => m.flow_discharge = on.flow_discharge.clone(),
                    "+ climate" => (m.rainfall, m.temperature) = (on.rainfall.clone(), on.temperature.clone()),
                    "+ volcano table" => m.volcanoes = on.volcanoes.clone(),
                    _ => {
                        let o = again.take().unwrap();
                        assert!(o.field == on.field && o.stream_order == on.stream_order);
                        (m.channels, m.stream_order, m.river_mask, m.river_floor) = (o.channels, o.stream_order, o.river_mask, o.river_floor);
                    }
                }
                let c = civ(&m, &p);
                let q = pos(&c);
                println!("AT|{seed}|{what}|{step}: {} settlements, {} of {} on ones within 3 cells, positions equal {}, everything (names, ranks, roads, lanes) equal {}", q.len(), b0.iter().filter(|&&t| near(&q, t)).count(), b0.len(), q == b0, all(&c) == all(&civ_on));
            }
        }
    }
}

//! C-8 check, point 4: the remembered rock through every way a civilisation is made again, saved and opened. Each check prints a verdict and
//! does not stop the rest. Goes into the library's tests by `lib_tests.py`.
use super::*;
const GW: usize = 256;
fn params(on: bool, km: f64, seed: i32) -> cartalith_engine::WorldParams {
    let mut p = with_call_args(params::defaults(), seed, km, GW, reference_grid_h(GW, false));
    p.use_gpu = false;
    p.civ.rock_column = on;
    p
}
fn civ(ws: &cartalith_engine::WorldState, p: &cartalith_engine::WorldParams, keep: Option<KeptCiv>) -> CivData {
    let (o, w) = coarse_ocean_wind_fields(&ws.field, p.gw, p.gh, p.world, ws.sea_level, p);
    compute_civilisation(ws, p.gw, p.gh, p.world, p.map_width_km, p.peak_m, p.river_density, &p.civ, &[], keep, (&o, &w), None, p.lake_balance, p.lake_inflow_fill)
}
/// As `civ_rebuild_core` builds it: the layer's own rock.
fn kept(c: &CivData, villages: bool) -> KeptCiv {
    KeptCiv { rock_column: c.rock_column, seed_villages: villages, settlements: c.settlements.clone(), next_tid: c.next_tid, village_tids: c.village_tids.clone(), way_tids: regen_keep::road_ids(c) }
}
/// The figures the app works out again from the rock after opening: the trade as stored, and every faction's food, ore and land.
fn say(c: &CivData, ws: &cartalith_engine::WorldState, p: &cartalith_engine::WorldParams) -> String {
    let e = faction_economy(ws, c, p.gw, p.gh, ws.sea_level, (p.map_width_km, p.peak_m), p.world);
    // Hash maps print in any order: sort the pieces.
    let mut v: Vec<String> = format!("{e:?}").split([',', '{', '}', '[', ']', '(', ')']).map(|s| s.trim().to_string()).collect();
    v.sort();
    format!("{:?} {}", c.trade_balances, v.join(" "))
}
#[test]
#[ignore]
fn v_switch() {
    for (km, seed) in [(800.0, 777), (400.0, 31), (1600.0, 4040)] {
        let (off, on) = (params(false, km, seed), params(true, km, seed));
        let ws = cartalith_engine::generate_terrain(&off);
        let (label, column) = (civ(&ws, &off, None), civ(&ws, &on, None));
        let trade = |c: &CivData| format!("{:?}", c.trade_balances);
        for villages in [false, true] {
            for (name, layer) in [("label", &label), ("column", &column)] {
                let (a, b) = (civ(&ws, &off, Some(kept(layer, villages))), civ(&ws, &on, Some(kept(layer, villages))));
                println!("VSW {km} km, a civilisation on the {name}, {}: switch off -> column={}, switch on -> column={}; trade the same under both: {}",
                    if villages { "Seed villages" } else { "Recompute" }, a.rock_column, b.rock_column, trade(&a) == trade(&b));
            }
        }
        // Generate roads: the old layer is kept, only its ways change.
        for (name, layer) in [("label", civ(&ws, &off, None)), ("column", civ(&ws, &on, None))] {
            for p in [&off, &on] {
                let (m, _) = civ_merge(CivRebuild::Routes, civ(&ws, p, Some(kept(&layer, false))), project_bridge::round_trip_for_tests(&layer, p.gw, p.gh));
                println!("VSW {km} km, Generate roads on the {name}, switch {}: column={}, trade kept {}", p.civ.rock_column, m.rock_column, trade(&m) == trade(&layer));
            }
        }
        // Save with one setting; the reopened layer reads its own rock and its figures, whatever the switch of the program that opens it.
        for (name, layer, p) in [("label", &label, &off), ("column", &column, &on)] {
            let mut o = project_bridge::save_and_reopen_for_tests(p, &ws, Some(layer));
            (o.params.gw, o.params.gh, o.params.world, o.params.map_width_km, o.params.tect.seed) = (p.gw, p.gh, p.world, p.map_width_km, p.tect.seed);
            let (w2, c2) = (o.ws.unwrap(), o.civ.unwrap());
            println!("VSW {km} km, saved on the {name}, opened (switch now {}): column={}, geology {}, rock the same {}, figures the same {}", o.params.civ.rock_column, c2.rock_column, o.geology,
                c2.lithology(&w2, w2.sea_level, o.params.peak_m) == layer.lithology(&ws, ws.sea_level, p.peak_m), say(&c2, &w2, &o.params) == say(layer, &ws, p));
            let again = civ(&w2, &o.params, Some(kept(&c2, false)));
            println!("VSW {km} km, saved on the {name}, opened, Recompute: column={}, trade the same {}", again.rock_column, trade(&again) == trade(&civ(&ws, p, Some(kept(layer, false)))));
        }
        // One place, one rock: the class the towns read against the rock the panel names, over every cell.
        let col = ws.geology.column().unwrap();
        let r = cartalith_terrain::geology::m_to_norm(cartalith_terrain::geology::R_EXPOSE_M, ws.sea_level, on.peak_m) as f32;
        let bad = |c: &CivData| c.lithology(&ws, ws.sea_level, on.peak_m).iter().enumerate().filter(|&(i, &l)| ws.field[i] as f64 >= ws.sea_level && col.exposed(i, ws.field[i], r).unwrap().props().legacy_class != l).count();
        println!("VSW {km} km, land cells where the towns' class is not the class of the panel's rock: label {}, column {}", bad(&label), bad(&column));
    }
}

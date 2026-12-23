//! SW-1's look into the planner's discharge along rivers (a throw-away test module, wired in by `wire_dq.py`; asserts nothing).
//! For every channel cell with at least 20 cells of trace discharge: the stored discharge over the trace's, at the cell and as the most
//! within the carved valley; then the same routing done again with one thing changed at a time, to say which thing does it.
use cartalith_engine::{WorldParams, WorldStructureParams};
fn q(v: &mut [f64], p: f64) -> f64 { v.sort_by(f64::total_cmp); v[((v.len() - 1) as f64 * p) as usize] }
#[test]
#[ignore]
fn dq() {
    let only = std::env::var("V_WORLDS").ok();
    for (tag, seed, km, belt) in [("z60", 161_803, 60.0, false), ("near150_4242", 4242, 150.0, false), ("z150", 8_675_309, 150.0, false), ("z250", 24601, 250.0, false), ("z400", 271_828, 400.0, false), ("z800", 600_613, 800.0, true), ("z3200", 90210, 3200.0, true)] {
        if only.as_ref().is_some_and(|o| !o.split(',').any(|t| t == tag)) { continue; }
        for causal in [false, true] {
            let gw = 2048usize;
            let mut p: WorldParams = crate::with_call_args(crate::params::defaults(), seed, km, gw, crate::reference_grid_h(gw, false));
            p.use_gpu = false;
            if belt {
                p.world_structure = WorldStructureParams { enabled: true, continentality: 0.30, fragmentation: 0.50, tectonic_energy: 0.60, ocean_depth: 0.60, hotspot_density: 0.20 };
                cartalith_engine::apply_world_structure_derivation(&mut p);
            }
            (p.causal_tail, p.crater.own_age, p.volc.age_weathering) = (causal, false, false);
            cartalith_engine::resolve_peak(&mut p);
            cartalith_engine::LV_SNAP.lock().unwrap().clear();
            let ws = cartalith_engine::generate_terrain(&p);
            let snaps = std::mem::take(&mut *cartalith_engine::LV_SNAP.lock().unwrap());
            let get = |n: &str| &snaps.iter().find(|s| s.0 == n).unwrap().1;
            let (w, h, sea) = (p.gw, p.gh, ws.sea_level);
            let (tf, pre, post) = (get("trace_flow"), get("pre_carve"), get("post_carve"));
            let ch = ws.channels.as_ref().unwrap();
            let order = ws.stream_order.as_ref().unwrap();
            let k = cartalith_hydrology::river_width_scale_k(km);
            let rivers: Vec<usize> = (0..w * h).filter(|&i| ch.chan[i] != 0 && tf[i] >= 20.0).collect();
            let rough = cartalith_engine::routing_roughness_of(ws.routing_roughness, w, h, p.world);
            let tilt = cartalith_engine::fill_tilt_of(ws.basin_routing);
            let route = |f: &[f32], r: bool| cartalith_hydrology::compute_flow_routed_with(w, h, f, Some(&ws.rainfall), true, p.world, sea, ws.integrated_drainage, if r { rough.as_ref() } else { None }, tilt);
            // The land with only the river's own cells at their carved height, the valley beside them as it was.
            let bed_only: Vec<f32> = (0..w * h).map(|i| if ch.chan[i] != 0 { post[i] } else { pre[i] }).collect();
            let arms: Vec<(&str, Vec<f32>)> = vec![("stored", ws.flow_discharge.to_vec()), ("again, same land", route(&ws.field, true)), ("land before the carve", route(pre, true)),
                ("carved, no roughness", route(&ws.field, false)), ("only the bed cut", route(&bed_only, true))];
            for (name, f) in &arms {
                let mut at: Vec<f64> = rivers.iter().map(|&i| f64::from(f[i]) / f64::from(tf[i])).collect();
                let mut near: Vec<f64> = rivers.iter().map(|&i| {
                    let r = (cartalith_hydrology::valley_half_width(order[i]) * k).ceil() as i64;
                    let (x, y) = ((i % w) as i64, (i / w) as i64);
                    let mut m = 0f32;
                    for dy in -r..=r { for dx in -r..=r { let (a, b) = (x + dx, y + dy); if a >= 0 && b >= 0 && a < w as i64 && b < h as i64 { m = m.max(f[b as usize * w + a as usize]); } } }
                    f64::from(m) / f64::from(tf[i])
                }).collect();
                println!("DQ|{tag}|{}|{name}|at the cell p10/50/90={:.3}/{:.3}/{:.3}|most within the valley={:.3}/{:.3}/{:.3}", if causal { "new" } else { "today" }, q(&mut at, 0.1), q(&mut at, 0.5), q(&mut at, 0.9), q(&mut near, 0.1), q(&mut near, 0.5), q(&mut near, 0.9));
            }
            // River cells that have a lower neighbour than the next cell of their own river, and by how much of the run's own fall.
            let lower = rivers.iter().filter(|&&i| ch.recv[i] >= 0 && { let r = ch.recv[i] as usize; let (x, y) = ((i % w) as i64, (i / w) as i64);
                (-1..=1i64).flat_map(|b| (-1..=1i64).map(move |a| (x + a, y + b))).any(|(a, b)| a >= 0 && b >= 0 && a < w as i64 && b < h as i64 && { let j = b as usize * w + a as usize; ch.chan[j] == 0 && ws.field[j] < ws.field[r] }) }).count();
            let half: Vec<f64> = rivers.iter().map(|&i| cartalith_hydrology::valley_half_width(order[i]) * k).collect();
            println!("DQ|{tag}|{}|river cells={}|valley half-width p50={:.1} cells|a cell beside the river lies lower than its next river cell: {:.1} %", if causal { "new" } else { "today" }, rivers.len(), q(&mut half.clone(), 0.5), 100.0 * lower as f64 / rivers.len() as f64);
        }
    }
}

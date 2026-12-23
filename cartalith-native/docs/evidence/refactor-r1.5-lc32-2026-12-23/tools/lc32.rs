//! LC-32's measuring module, wired into `cartalith-godot` by `wire.py`; not part of the crate. Env: `LC_WORLDS`, a `;` list of
//! `tag:seed:width in cells:plates:archetype or classic[:switch,switch]`, with `causal` for the causal order and `craters` for many craters.
#![allow(dead_code)]

/// The parameters of one listed world: a whole planet as the app makes it (`params::defaults`), on the CPU.
pub fn world(spec: &str) -> (String, cartalith_engine::WorldParams) {
    let f: Vec<&str> = spec.split(':').collect();
    let gw: usize = f[2].parse().unwrap();
    let mut p = crate::with_call_args(crate::params::defaults(), f[1].parse().unwrap(), 40_075.0, gw, gw / 2);
    (p.world, p.use_gpu, p.tect.plates) = (true, false, f[3].parse().unwrap());
    if f[4] != "classic" {
        p.world_structure = crate::archetype_knobs_str(f[4]).expect("archetype");
        cartalith_engine::apply_world_structure_derivation(&mut p);
    }
    for s in f.get(5).unwrap_or(&"").split(',').filter(|s| !s.is_empty()) {
        match s {
            "causal" => p.causal_tail = true,
            "craters" => p.crater.count = 100,
            "fit" => p.seam_fit = true,
            _ => panic!("{s}"),
        }
    }
    cartalith_engine::resolve_peak(&mut p);
    (f[0].to_string(), p)
}
/// The listed worlds.
pub fn worlds() -> Vec<(String, cartalith_engine::WorldParams)> {
    std::env::var("LC_WORLDS").expect("LC_WORLDS").split(';').map(world).collect()
}

/// The mean absolute step and the land-against-sea rows of every neighbouring column pair; the last entry is the date line.
fn steps(v: &[f32], gw: usize, sea: f64) -> Vec<(f64, usize, f64)> {
    let gh = v.len() / gw;
    (0..gw).map(|x| {
        let (mut sum, mut coast, mut most) = (0.0, 0, 0f64);
        for y in 0..gh {
            let (a, b) = (f64::from(v[y * gw + x]), f64::from(v[y * gw + (x + 1) % gw]));
            sum += (a - b).abs();
            most = most.max((a - b).abs());
            coast += usize::from((a >= sea) != (b >= sea));
        }
        (sum / gh as f64, coast, most)
    }).collect()
}

/// Prints the date line against the other columns: `LC|tag|...`. Needs `LC_WORLDS`.
#[test]
#[ignore = "LC-32's ruler"]
fn seam() {
    for (tag, p) in worlds() {
        let ws = cartalith_engine::generate_terrain(&p);
        let s = steps(&ws.field, p.gw, ws.sea_level);
        let (line, rest) = s.split_last().unwrap();
        let mut c: Vec<usize> = rest.iter().map(|q| q.1).collect();
        let mut h: Vec<f64> = rest.iter().map(|q| q.0).collect();
        c.sort_unstable();
        h.sort_by(f64::total_cmp);
        let m = p.peak_m / (1.0 - ws.sea_level);
        let at = |q: f64| (q * (rest.len() - 1) as f64) as usize;
        // The fade's columns against the rest of the way round.
        let mean = |r: std::ops::Range<usize>| rest[r.clone()].iter().map(|q| q.0).sum::<f64>() / r.len() as f64;
        println!("LCF|{tag}|mean step in the last eighth {:.1} m, in the eighth before it {:.1} m, in the first eighth {:.1} m, all others {:.1} m", mean(p.gw * 7 / 8..p.gw - 1) * m, mean(p.gw * 6 / 8..p.gw * 7 / 8) * m, mean(0..p.gw / 8) * m, mean(p.gw / 8..p.gw * 6 / 8) * m);
        println!("LC|{tag}|coast rows at the line {}|others median {} p99 {} most {}|mean step {:.1} m|others median {:.1} p99 {:.1} most {:.1}|largest step {:.0} m", line.1, c[at(0.5)], c[at(0.99)], c[at(1.0)], line.0 * m, h[at(0.5)] * m, h[at(0.99)] * m, h[at(1.0)] * m, line.2 * m);
    }
}

/// `v` of a map `gw` wide, cut at column `k`.
fn cut<T: Copy>(v: &[T], gw: usize, k: usize) -> Vec<T> {
    (0..v.len()).map(|i| v[i / gw * gw + (i % gw + k) % gw]).collect()
}

/// **Does a pass's answer depend on where the planet is cut?** Runs each pass on a planet's own fields and on the same fields cut half way round.
/// Prints how many cells differ by more than a thousandth of the answer's range, how many of those lie within a sixteenth of the way round from
/// either cut, and the largest difference as a share of the range. Passes that read noise by the column cannot be asked this way: `seam`'s trace shows theirs.
#[test]
#[ignore = "LC-32's list of passes"]
fn cuts() {
    use cartalith_terrain as t;
    for (tag, p) in worlds() {
        let ws = cartalith_engine::generate_terrain(&p);
        let (gw, gh, k, sea) = (p.gw, p.gh, p.gw / 2, ws.sea_level);
        let show = |name: &str, a: Vec<f32>, b: Vec<f32>| {
            let a = cut(&a, gw, k);
            let (lo, hi) = a.iter().filter(|v| v.is_finite()).fold((f32::MAX, f32::MIN), |(l, h), &v| (l.min(v), h.max(v)));
            let r = (hi - lo).max(1e-12);
            let (mut n, mut near, mut most) = (0, 0, 0f32);
            for i in 0..a.len() {
                let d = (a[i] - b[i]).abs() / r;
                most = most.max(d);
                if d > 1e-3 {
                    n += 1;
                    let x = i % gw % k;
                    near += usize::from(x.min(k - x) <= gw / 16);
                }
            }
            println!("CUT|{tag}|{name}|{n}|{near}|{most:.4}");
        };
        let c = |v: &[f32]| cut(v, gw, k);
        let mut moved = t::build_plates(gw, gh, p.tect.seed as u32, p.tect.plates, p.tect.lloyd, true, None);
        let id = t::assign_plates(gw, gh, true, &moved, None, None);
        let plates = moved.clone();
        for q in &mut moved { q.x = (q.x - k as f64).rem_euclid(gw as f64); }
        let f32s = |v: &[u16]| v.iter().map(|&q| f32::from(q)).collect::<Vec<_>>();
        show("plate assignment", f32s(&id), f32s(&t::assign_plates(gw, gh, true, &moved, None, None)));
        let id2 = cut(&id, gw, k);
        let (s, s2) = (t::compute_stress(gw, gh, true, &id, &plates, p.tect.vel, p.tect.blur_r), t::compute_stress(gw, gh, true, &id2, &plates, p.tect.vel, p.tect.blur_r));
        show("stress", s.stress_field.clone(), s2.stress_field.clone());
        let flex = |m: &[u8], f: &[f32]| t::compute_flexure(gw, gh, m, f, p.tect.blur_r, true);
        show("flexure", flex(&s.boundary_mask, &s.stress_field), flex(&s2.boundary_mask, &s2.stress_field));
        for w in [false, true] {
            show(&format!("age, seam_fit {w}"), t::build_age_field(gw, gh, &s.boundary_mask, w), t::build_age_field(gw, gh, &s2.boundary_mask, w));
        }
        let oro = |s: &t::StressResult, crust: &[f32]| {
            let mut g = t::trace_boundaries(&s.boundary_mask, gw, gh, true);
            t::tag_boundary_types(&mut g, &s.boundary_type, gw);
            let q = t::OrogenyParams { blur_r: p.tect.blur_r, seed: 0, shear: Some(&s.shear_field), fold_k: 0.3, trench_k: 1.0, fault_block_k: 0.0 };
            t::smooth_orogeny(&t::build_orogeny_field(&g.polylines, &s.stress_field, crust, gw, gh, &q), gw, gh, p.tect.blur_r, true)
        };
        let crust: Vec<f32> = id.iter().map(|&i| plates[i as usize].base as f32).collect();
        show("old mountain stamps (their own noise included)", oro(&s, &crust), oro(&s2, &c(&crust)));
        let on = |name: &str, f: &dyn Fn(&mut Vec<f32>, &dyn Fn(&[f32]) -> Vec<f32>)| {
            let mut a = ws.field.to_vec();
            f(&mut a, &|v| v.to_vec());
            let mut b = c(&ws.field);
            f(&mut b, &|v| c(v));
            // The change the pass made, not the land it was given.
            let a = a.iter().zip(ws.field.iter()).map(|(x, y)| x - y).collect();
            let b = b.iter().zip(c(&ws.field)).map(|(x, y)| x - y).collect();
            show(name, a, b);
        };
        on("volcano flank pit fill", &|f, g| { t::edifice_pits::fill_edifice_pits(gw, gh, f, &g(&ws.volcanic_field)); });
        on("belt breach (land over 1 000 m as the belt)", &|f, _| {
            let lim = (sea + 1000.0 * (1.0 - sea) / p.peak_m) as f32;
            let m: Vec<u8> = f.iter().map(|&v| u8::from(v > lim)).collect();
            t::orogen::breach_belt_pits(gw, gh, f, &m, sea, 0.05);
        });
        let sp = cartalith_erosion::StreamPowerParams { k: p.stream.k, uplift: p.stream.uplift, deposit: p.stream.deposit, climate_k: p.stream.climate_k, iters: 6, resist: p.tect.resist, g: 1.0, world: true, sea };
        on("stream power", &|f, g| { let _ = cartalith_erosion::stream_power_kernel(f, &g(&ws.stress_field), &g(&ws.resistance_field), &g(&ws.rainfall), gw, gh, &sp); });
        on("isostatic rebound", &|f, _| {
            let pre: Vec<f32> = f.iter().map(|v| v + 0.01).collect();
            cartalith_erosion::isostatic_rebound(f, &pre, gw, gh, p.tect.blur_r, true);
        });
        on("ice", &|f, g| cartalith_erosion::glacial_kernel(f, &g(&ws.temperature), gw, gh, &cartalith_erosion::GlacialParams { kg: p.passes.glacial_kg, mg: p.passes.glacial_mg, snowline: 0.5, u_factor: p.passes.glacial_u_factor, passes: 2, g: 1.0, sea, world: true }));
        on("coastal pass", &|f, g| { let _ = cartalith_erosion::coastal_process(f, &g(&ws.flow_discharge), gw, gh, sea, true, 1.0, &cartalith_erosion::CoastalParams { wave_str: 0.5, estuary_depth: 0.03, marsh_band: 0.02, passes: 2 }); });
        on("hillslope", &|f, _| { cartalith_erosion::hillslope_diffuse_to(f, gw, gh, 2, 0.1, 1.0, true, 2.0); });
        on("velocity erosion", &|f, g| {
            let vp = cartalith_erosion::VelocityParams { iters: 20, dt: 0.02, gravity: 9.8, rain_rate: 0.012, evap: 0.05, capacity: 1.0, erode_k: 0.2, deposit_k: 0.25, min_slope: 0.001, centrifugal_k: 0.5, sea };
            let _ = cartalith_erosion::velocity_erode_kernel(f, Some(&g(&ws.rainfall)), gw, gh, &vp);
        });
        let flow = |f: &[f32], r: &[f32]| cartalith_hydrology::compute_flow_with(gw, gh, &cartalith_hydrology::routing_view_with(f, gw, gh, sea, true, true, cartalith_hydrology::FillTilt::Floor), Some(r), true, true, None);
        show("filling and routing", flow(&ws.field, &ws.rainfall), flow(&c(&ws.field), &c(&ws.rainfall)));
        let temp = |f: &[f32]| cartalith_climate::compute_temperature(gw, gh, f, None, &cartalith_engine::climate_params_for(&p, sea));
        show("temperature", temp(&ws.field), temp(&c(&ws.field)));
        let rain = |f: &[f32]| cartalith_climate::simulate_weather_with(gw, gh, f, p.climate.w_iters, 0.0, &cartalith_engine::weather_params_for(&p, sea), p.climate.rain_upsample());
        show("rain", rain(&ws.field), rain(&c(&ws.field)));
    }
}

/// **One world without and with `seam_fit`**: the seam, and how far from it anything changes. `CMP|tag|...` lines.
#[test]
#[ignore = "LC-32's before and after"]
fn compare() {
    for (tag, p) in worlds() {
        let arm = |on: bool| {
            let mut p = p.clone();
            p.seam_fit = on;
            let ws = cartalith_engine::generate_terrain(&p);
            let (o, w) = crate::coarse_ocean_wind_fields(&ws.field, p.gw, p.gh, true, ws.sea_level, &p);
            let civ = crate::compute_civilisation(&ws, p.gw, p.gh, true, p.map_width_km, p.river_density, &p.civ, &[], None, (&o, &w), None, p.lake_balance, p.lake_inflow_fill);
            (ws, civ)
        };
        let (gw, gh) = (p.gw, p.gh);
        let ((a, ca), (b, cb)) = (arm(false), arm(true));
        let m = p.peak_m / (1.0 - a.sea_level);
        // Bands by the way round from the date line, as shares of the whole way round.
        let far = |x: usize| x.min(gw - 1 - x) as f64 / gw as f64;
        let bands = [0.0, 0.05, 0.125, 0.25, 0.51];
        println!("CMP|{tag}|sea level {:.5} > {:.5}", a.sea_level, b.sea_level);
        for q in bands.windows(2) {
            let (mut n, mut flip, mut big, mut sum) = (0usize, 0usize, 0usize, 0f64);
            for i in (0..gw * gh).filter(|i| (q[0]..q[1]).contains(&far(i % gw))) {
                let (u, v) = (f64::from(a.field[i]), f64::from(b.field[i]));
                n += 1;
                flip += usize::from((u >= a.sea_level) != (v >= b.sea_level));
                let d = ((u - a.sea_level) - (v - b.sea_level)).abs() * m;
                sum += d;
                big += usize::from(d > 100.0);
            }
            let pc = |k: usize| 100.0 * k as f64 / n as f64;
            println!("CMP|{tag}|band {:.0} to {:.0} % of the way round|land against sea {:.2} %|over 100 m {:.2} %|mean {:.1} m", q[0] * 100.0, q[1].min(0.5) * 100.0, pc(flip), pc(big), sum / n as f64);
        }
        for (name, ws, civ) in [("before", &a, &ca), ("after", &b, &cb)] {
            let s = steps(&ws.field, gw, ws.sea_level);
            let (l, rest) = s.split_last().unwrap();
            let q = |k: fn(&(f64, usize, f64)) -> f64, at: f64| { let mut v: Vec<f64> = rest.iter().map(k).collect(); v.sort_by(f64::total_cmp); v[(at * (v.len() - 1) as f64) as usize] };
            println!("CMP|{tag}|{name}|coast rows {} (others median {} p95 {} most {})|mean step {:.0} m ({:.0}, {:.0}, {:.0})|largest step {:.0} m ({:.0}, {:.0}, {:.0})", l.1, q(|v| v.1 as f64, 0.5), q(|v| v.1 as f64, 0.95), q(|v| v.1 as f64, 1.0),
                l.0 * m, q(|v| v.0, 0.5) * m, q(|v| v.0, 0.95) * m, q(|v| v.0, 1.0) * m, l.2 * m, q(|v| v.2, 0.5) * m, q(|v| v.2, 0.95) * m, q(|v| v.2, 1.0) * m);
            let ch = ws.channels.as_ref().unwrap();
            let (mut over, mut edge) = (0, 0);
            for i in (0..gw * gh).filter(|&i| ch.chan[i] != 0 && [0, gw - 1].contains(&(i % gw))) {
                edge += 1;
                over += usize::from(ch.recv[i] >= 0 && (ch.recv[i] as usize % gw).abs_diff(i % gw) == gw - 1);
            }
            let wet = |x: usize| (0..gh).filter(|&y| { let (u, v) = (civ.water_bodies[y * gw + x], civ.water_bodies[y * gw + (x + 1) % gw]); (u != 0) != (v != 0) }).count();
            let round = |pts: &[(f64, f64)]| pts.windows(2).any(|w| (w[0].0 - w[1].0).abs() > gw as f64 / 2.0);
            let place = |s: &cartalith_civ::NamedSettlement| far(s.placement.x) < 0.05;
            println!("CMP|{tag}|{name}|river cells in the two edge columns {edge}, stepping over the line {over}|water against land at the line {} rows (next column {})|places {}, within 5 % of the line {}|roads {}, over the line {}|sea lanes {}, over it {}",
                wet(gw - 1), wet(gw / 2), civ.settlements.len(), civ.settlements.iter().filter(|s| place(s)).count(), civ.ways.len(), civ.ways.iter().filter(|w| round(&w.pts)).count(), civ.sea_routes.len(), civ.sea_routes.iter().filter(|w| round(&w.pts)).count());
            let lava = ws.volcanoes.as_ref().map_or(0, |v| v.iter().filter(|e| e.r > 2.5 && (e.cx < e.r || e.cx + e.r > gw as f64 - 1.0)).count());
            println!("CMP|{tag}|{name}|volcanoes whose disc crosses the line {lava}|cells marked by craters in the first and the last column {} {}", (0..gh).filter(|y| ws.impact_field[y * gw] > 0.0).count(), (0..gh).filter(|y| ws.impact_field[y * gw + gw - 1] > 0.0).count());
        }
        let key = |s: &cartalith_civ::NamedSettlement| (s.placement.x, s.placement.y);
        let kept = ca.settlements.iter().filter(|s| cb.settlements.iter().any(|q| key(q) == key(s))).count();
        let near = ca.settlements.iter().filter(|s| cb.settlements.iter().any(|q| s.placement.x.abs_diff(q.placement.x).max(s.placement.y.abs_diff(q.placement.y)) <= 5)).count();
        println!("CMP|{tag}|of {} places {kept} stand on the same cell, {near} within 5 cells", ca.settlements.len());
    }
}

/// For `app_tiles.gd` (the library build only): the row round which the land steps most from the map's last to its first column, over `rows` rows, on
/// the world before the turn. Both arms are drawn at the row the old land gives.
#[cfg(not(test))]
mod for_the_pictures {
    use crate::{WorldGen, WorldSource};
    use godot::prelude::*;
    #[godot_api(secondary)]
    impl WorldGen {
        #[func]
        fn v_worst_row(&self, rows: i32) -> i32 {
            let Some(WorldSource::Generated(ws)) = self.source.as_ref() else { panic!("no world") };
            let gw = self.gw as usize;
            let (gh, h) = (ws.field.len() / gw, rows as usize / 2);
            let sea = ws.sea_level as f32;
            // Only what stands above the sea is counted: the step the eye sees.
            let step: Vec<f32> = (0..gh).map(|y| (ws.field[y * gw].max(sea) - ws.field[y * gw + gw - 1].max(sea)).abs()).collect();
            (h..gh - h).max_by(|a, b| step[a - h..a + h].iter().sum::<f32>().total_cmp(&step[b - h..b + h].iter().sum::<f32>())).unwrap() as i32
        }
    }
}

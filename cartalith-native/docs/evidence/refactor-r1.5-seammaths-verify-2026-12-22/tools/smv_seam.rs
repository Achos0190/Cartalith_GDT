//! Independent seam check (merged tree only): each changed field straight from its function, wrap off and on, on the checker's planets:
//! the step across the date line against ordinary neighbouring columns, how far the change reaches, and a shift test (cut the planet at another column).
use super::*;
use super::smv::{wanted, worlds};

fn roll<T: Copy>(v: &[T], gw: usize, k: usize) -> Vec<T> {
    (0..v.len()).map(|i| v[i / gw * gw + (i % gw + k) % gw]).collect()
}

#[test]
#[ignore = "a measurement"]
fn smv_seam() {
    for (name, seed, km, factions, gw, tune) in worlds() {
        if !wanted(name) || km < 40_075.0 { continue }
        let (ws, civ, gh, p) = crate::fh_r2_baseline::generate_world_tuned(seed, km, factions, gw, tune);
        let sea = ws.sea_level;
        let thresh = cartalith_hydrology::river_flow_thresh(gw, gh, gw, km);
        type F<'a> = Box<dyn Fn(usize, bool) -> Vec<f32> + 'a>; // (cut at column k, wrap)
        let (f, w): (&Vec<f32>, _) = (&ws.field, &civ.water_bodies);
        let fields: Vec<(&str, F)> = vec![
            ("tides", Box::new(|k, wrap| cartalith_climate::tides::compute_tide_field(gw, gh, &roll(f, gw, k), None, sea, &cartalith_climate::tides::TideParams { g: p.planet.g, wrap, ..Default::default() }))),
            ("water access", Box::new(|k, wrap| cartalith_civ::build_water_access(&roll(&ws.flow_discharge, gw, k), &roll(f, gw, k), gw, gh, sea, thresh, wrap))),
            ("copper distance", Box::new(|k, wrap| cartalith_civ::resource_copper_dist(Some(&roll(&ws.boundary_type, gw, k)), gw, gh, wrap))),
            ("ocean distance", Box::new(|k, wrap| cartalith_civ::civ_ocean_dist_field(Some(&roll(w, gw, k)), &roll(f, gw, k), gw, gh, sea, wrap))),
            ("travel cost", Box::new(|k, wrap| cartalith_civ::build_travel_cost(&roll(f, gw, k), gw, gh, sea, wrap).into_iter().map(|v| if v.is_finite() { v } else { 0.0 }).collect())),
            ("town coast distance", Box::new(|k, wrap| cartalith_civ::urban_adapter::civ_coast_dist_field(&roll(f, gw, k), gw, gh, sea, wrap))),
            ("fjord coast distance", Box::new(|k, wrap| {
                let mask: Vec<u8> = roll(f, gw, k).iter().map(|&v| u8::from(f64::from(v) < sea)).collect();
                cartalith_terrain::infer::chamfer_dist(&mask, gw, gh, wrap)
            })),
        ];
        let step = |v: &[f32], a: usize, b: usize| (0..gh).map(|y| f64::from((v[y * gw + a] - v[y * gw + b]).abs())).sum::<f64>() / gh as f64;
        for (what, g) in &fields {
            let (off, on) = (g(0, false), g(0, true));
            let mut o: Vec<f64> = (0..gw - 1).map(|x| step(&on, x, x + 1)).collect();
            let s = step(&on, gw - 1, 0);
            o.sort_by(f64::total_cmp);
            let rank = o.partition_point(|&x| x < s) as f64 / o.len() as f64;
            let moved: Vec<usize> = (0..gw * gh).filter(|&i| off[i].to_bits() != on[i].to_bits()).map(|i| (i % gw).min(gw - 1 - i % gw)).collect();
            // The shift test at 6 cuts, one of them a single column.
            let cuts = [1, gw / 7, gw / 3, gw / 2, gw * 4 / 5, gw - 1];
            let bad = |wrap: bool, base: &[f32]| cuts.iter().map(|&k| g(k, wrap).iter().zip(roll(base, gw, k)).filter(|(a, b)| a.to_bits() != b.to_bits()).count()).collect::<Vec<_>>();
            println!(
                "SEAM|{name}|{what}|step {:.4} -> {s:.4}|ordinary median {:.4} p99 {:.4} max {:.4}|rank {rank:.3}|moved {} farthest {}|shift on {:?}|shift off {:?}",
                step(&off, gw - 1, 0), o[o.len() / 2], o[o.len() * 99 / 100], o[o.len() - 1], moved.len(), moved.iter().max().unwrap_or(&0), bad(true, &on), bad(false, &off)
            );
            if *what == "tides" {
                // What `stages/passes.rs::tidal_flats` would change with `wrap: p.world`, on the finished land.
                let flats = |t: &[f32]| { let mut h: Vec<f32> = f.clone(); cartalith_erosion::apply_tidal_sedimentation(&mut h, t, sea, gw, gh, p.passes.tidal_k); h };
                let (a, b) = (flats(&off), flats(&on));
                println!("SEAM|{name}|mudflats|cells raised: {} without wrap, {} with; differ {}, by at most {:.6} of the height range", a.iter().zip(f).filter(|(x, y)| x != y).count(),
                    b.iter().zip(f).filter(|(x, y)| x != y).count(), a.iter().zip(&b).filter(|(x, y)| x != y).count(), a.iter().zip(&b).map(|(x, y)| (x - y).abs()).fold(0f32, f32::max));
            }
        }
        // FU-01: the map sampler against the terrain sampler over a whole coarse row, and at the seam's own danger points.
        let c: Vec<f32> = (0..240 * 120).map(|i| f[i / 240 * gh / 120 * gw + i % 240 * gw / 240]).collect();
        let mut worst = 0.0f64;
        for n in 0..50 {
            let fy = f64::from(n) * 2.4;
            for fx in [-1e-20, -1e-17, 239.999_999_999_999_97, 240.0, -0.25, 479.5, -240.0, f64::from(n) * 7.31 - 180.0] {
                let v = crate::sample_bridge::bil_c(&c, fx, fy, 240, 120, true);
                let t = crate::sample_bridge::bil_c(&c, fx + 240.0, fy, 240, 120, true);
                worst = worst.max((v - t).abs());
            }
        }
        println!("SEAM|{name}|bil_c|a turn round the planet moves a sample by at most {worst:e}");
    }
}

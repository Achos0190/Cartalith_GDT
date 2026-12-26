//! C-4 switched on, CPU beside GPU (`relief_reads_rock`): four worlds that draw belts, each made with the graphics card and without, the switch off and on.
//! Says whether the wear behaves the same on ground the card made. `gpu_pair.py` puts it into cartalith-godot's `tests/` and takes it out again; never part of the build.
#[path = "../src/params.rs"]
#[allow(dead_code)]
mod params;
use cartalith_engine::{generate_terrain, WorldParams, WorldStructureParams};

/// The value at share `p` of a sorted copy.
fn q(v: &[f64], p: f64) -> f64 { let mut v = v.to_vec(); v.sort_by(f64::total_cmp); v[((v.len() - 1) as f64 * p).round() as usize] }

#[test]
#[ignore]
fn gpu_pair() {
    // Seed, km, planet, the archetype's five numbers (`ARCHETYPES`): the second check's worst steps, its largest rise on a region and on a planet, and an Earth.
    let (earth, volcanic) = ([0.30, 0.50, 0.60, 0.60, 0.20], [0.05, 1.00, 0.90, 0.80, 1.00]);
    for (seed, km, planet, k) in [(2104, 800.0, false, earth), (2113, 3200.0, false, volcanic), (2116, 40_075.0, true, earth), (2122, 40_075.0, true, volcanic)] {
        // `bare`: no volcano and no crater, which come after the wear and may stand elsewhere on other ground.
        for (gpu, bare) in [(false, false), (true, false), (false, true), (true, true)] {
            let made = |on: bool| {
                let mut p: WorldParams = params::defaults();
                (p.gw, p.gh, p.tect.seed, p.map_width_km, p.world, p.use_gpu) = (1024, if planet { 512 } else { 655 }, seed, km, planet, gpu);
                p.world_structure = WorldStructureParams { enabled: true, continentality: k[0], fragmentation: k[1], tectonic_energy: k[2], ocean_depth: k[3], hotspot_density: k[4] };
                cartalith_engine::apply_world_structure_derivation(&mut p);
                cartalith_engine::resolve_peak(&mut p);
                p.relief_reads_rock = on;
                if bare { (p.volc.count, p.crater.count) = (0, 0); }
                let w = generate_terrain(&p);
                let h: Vec<f64> = w.field.iter().map(|&v| (f64::from(v) - w.sea_level) * p.peak_m / (1.0 - w.sea_level)).collect();
                (w, h)
            };
            let ((a, ha), (b, hb)) = (made(false), made(true));
            assert!(b.field.iter().all(|v| v.is_finite()));
            let land = |h: &[f64]| h.iter().copied().filter(|&v| v >= 0.0).collect::<Vec<_>>();
            let (la, lb) = (land(&ha), land(&hb));
            let d: Vec<f64> = (0..ha.len()).filter(|&i| ha[i] >= 0.0 && hb[i] >= 0.0).map(|i| hb[i] - ha[i]).collect();
            println!("P|{seed}|{km}|{}{}|land {:.4} > {:.4}; middle height {:.1} > {:.1}; change p1 {:.0} p50 {:.2} p99 {:.1} max {:.0}, cells over 400 m {}; moved over 1 m {:.3} of land; on the card {:?}", if gpu { "GPU" } else { "CPU" }, if bare { " bare" } else { "" }, la.len() as f64 / ha.len() as f64, lb.len() as f64 / hb.len() as f64, q(&la, 0.5), q(&lb, 0.5), q(&d, 0.01), q(&d, 0.5), q(&d, 0.99), q(&d, 1.0), d.iter().filter(|v| **v > 400.0).count(), d.iter().filter(|v| v.abs() > 1.0).count() as f64 / d.len() as f64, a.gpu_stages_used);
            assert_eq!(a.gpu_stages_used, b.gpu_stages_used);
        }
    }
}

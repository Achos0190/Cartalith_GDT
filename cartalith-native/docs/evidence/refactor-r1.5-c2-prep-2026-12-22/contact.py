"""Throw-away measurement of FR-1's fault 5b (restored in `finally`, nothing committed but this script and its output): with
`geology_processes` off, `RockContext::rebound` lifts the land and not the bed boundary. A patched engine adds up, per cell, what
each rebound added to the height while the column stayed. On the finished world, `exposed` is then asked twice: with the boundary
as stored, and lifted by that sum. A second run lifts the boundary as it goes (`lift_column`), to see what the land makes of it.
  contact.py <workspace dir>"""
import os, subprocess, sys
W = sys.argv[1] + '/'; L = 'crates/cartalith-engine/src/lib.rs'; T = 'crates/cartalith-godot/tests/tmp_contact.rs'
orig = open(W + L, 'rb').read(); t = orig.decode().replace('\r\n', '\n')
a = '            None => isostatic_rebound(field, pre, gw, gh, blur_r, world),\n'
b = '''            None => {
                let before = field.to_vec();
                isostatic_rebound(field, pre, gw, gh, blur_r, world);
                let mut acc = TMP_LIFT.lock().unwrap();
                acc.0.resize(field.len(), 0.0);
                for (s, (x, y)) in acc.0.iter_mut().zip(field.iter().zip(&before)) { *s += *x as f64 - *y as f64; }
                if acc.1 && let Some(c) = geology.column_mut() { cartalith_erosion::lift_column(c, &before, field); }
            }
'''
m = '\nmod stages;\nmod tails;\n'
assert t.count(a) == 1 and t.count(m) == 1
t = t.replace(a, b).replace(m, m + '/// TEMP\npub static TMP_LIFT: std::sync::Mutex<(Vec<f64>, bool)> = std::sync::Mutex::new((Vec::new(), false));\n')
test = r'''//! TEMP
#[path = "../src/params.rs"]
#[allow(dead_code)]
mod params;
use cartalith_engine::{generate_terrain, WorldParams, WorldStructureParams, TMP_LIFT};
fn app(seed: i32, km: f64) -> WorldParams {
    let mut p = params::defaults();
    (p.gw, p.gh, p.tect.seed, p.map_width_km, p.use_gpu) = (2048, 1311, seed, km, false);
    p
}
fn ws(mut p: WorldParams) -> WorldParams {
    p.world_structure = WorldStructureParams { enabled: true, continentality: 0.30, fragmentation: 0.50, tectonic_energy: 0.60, ocean_depth: 0.60, hotspot_density: 0.20 };
    cartalith_engine::apply_world_structure_derivation(&mut p);
    cartalith_engine::resolve_peak(&mut p);
    p
}
#[test]
#[ignore]
fn contact() {
    let mut ice = ws(app(810_621, 800.0));
    (ice.climate.lat_n, ice.climate.lat_s) = (85.0, 65.0);
    for (name, p) in [("bench", app(12345, 800.0)), ("belt_3200", ws(app(12345, 3200.0))), ("ice_800", ice)] {
        *TMP_LIFT.lock().unwrap() = (Vec::new(), false);
        let w = generate_terrain(&p);
        let lift = TMP_LIFT.lock().unwrap().0.clone();
        let c = w.geology.column().expect("a column");
        let mut d = c.clone();
        for (x, s) in d.contact.iter_mut().zip(&lift) { *x = (*x as f64 + s) as f32; }
        let r = cartalith_terrain::geology::m_to_norm(cartalith_terrain::geology::R_EXPOSE_M, w.sea_level, p.peak_m) as f32;
        let mpu = p.peak_m / (1.0 - w.sea_level);
        let land: Vec<usize> = (0..w.field.len()).filter(|&i| w.field[i] as f64 > w.sea_level).collect();
        let two: Vec<usize> = land.iter().copied().filter(|&i| !c.contact[i].is_nan()).collect();
        let flip: Vec<usize> = two.iter().copied().filter(|&i| c.exposed(i, w.field[i], r) != d.exposed(i, w.field[i], r)).collect();
        let mut kinds = std::collections::BTreeMap::new();
        for &i in &flip { *kinds.entry(format!("{:?} -> {:?}", c.exposed(i, w.field[i], r).unwrap(), d.exposed(i, w.field[i], r).unwrap())).or_insert(0usize) += 1; }
        let q = |v: &[usize]| { let mut m: Vec<f64> = v.iter().map(|&i| lift[i] * mpu).collect(); m.sort_by(f64::total_cmp); if m.is_empty() { return "none".to_string(); } let g = |f: f64| m[((m.len() - 1) as f64 * f) as usize]; format!("median {:.2} p95 {:.2} p99 {:.2} max {:.2} min {:.3}", g(0.5), g(0.95), g(0.99), m[m.len() - 1], m[0]) };
        println!("CONTACT {name}: land {} two-layer {} other rock {} ({:.3} % of land) | off by, m: all two-layer land {} | where it flips {}", land.len(), two.len(), flip.len(), 100.0 * flip.len() as f64 / land.len() as f64, q(&two), q(&flip));
        println!("CONTACT {name}: {kinds:?}");
        *TMP_LIFT.lock().unwrap() = (Vec::new(), true);
        let v = generate_terrain(&p);
        let mut dm: Vec<f64> = w.field.iter().zip(v.field.iter()).map(|(a, b)| (*a as f64 - *b as f64).abs() * mpu).filter(|x| *x > 0.0).collect();
        dm.sort_by(f64::total_cmp);
        println!("CONTACT {name}: lifted as it goes: {} cells of the land move, median {:.3} m, max {:.2} m", dm.len(), dm.get(dm.len() / 2).copied().unwrap_or(0.0), dm.last().copied().unwrap_or(0.0));
    }
}
'''
try:
    open(W + L, 'wb').write(t.replace('\n', '\r\n').encode()); open(W + T, 'w', encoding='utf-8').write(test)
    r = subprocess.run(['cargo', 'test', '-q', '-j', '4', '-p', 'cartalith-godot', '--test', 'tmp_contact', '--', '--ignored', '--nocapture'], cwd=W, capture_output=True, text=True, encoding='utf-8', errors='replace')
    print('\n'.join(l for l in r.stdout.splitlines() if 'CONTACT' in l) or r.stderr[-3000:])
finally:
    open(W + L, 'wb').write(orig); os.path.exists(W + T) and os.remove(W + T)

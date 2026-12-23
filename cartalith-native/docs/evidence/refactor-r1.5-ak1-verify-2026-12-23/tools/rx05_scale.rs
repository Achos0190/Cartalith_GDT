//! RX-05's scale (the verifier's check of 2026-12-23): the kernel (`cartalith_erosion::stream_power`) takes the positive part of the source,
//! divides by its own maximum and multiplies by `stream.uplift`. So a strength is "the uplift rate at the source's own peak" with either
//! source; what differs is how much of the map the peak's rate reaches. This prints, for the two sources on the same belt windows, the
//! share of cells above 1 %, 10 % and 50 % of the peak and the mean of the normalised pattern (the total uplift for a given strength),
//! and the share of the envelope's belt cells that the stress pattern reaches above 10 %. Measure only; copy to `cartalith-engine/tests/`.
use cartalith_engine::{apply_world_structure_derivation, belt_envelope, generate_terrain, WorldParams};

fn window(seed: i32, km: f64, gw: usize, gh: usize) -> WorldParams {
    let mut p = WorldParams::defaults(gw, gh, seed);
    p.map_width_km = km;
    p.world_structure.enabled = true;
    apply_world_structure_derivation(&mut p);
    (p.tect.planet_window, p.tect.belt_zones, p.tect.belt_causal, p.tect.orogen_relief) = (true, true, true, true);
    p
}

fn shape(v: &[f32]) -> (f64, f64, f64, f64, f64) {
    let pos: Vec<f64> = v.iter().map(|&x| f64::from(x).max(0.0)).collect();
    let mx = pos.iter().cloned().fold(1e-6, f64::max);
    let n = pos.len() as f64;
    let share = |t: f64| pos.iter().filter(|&&x| x / mx > t).count() as f64 / n;
    (share(0.01), share(0.10), share(0.50), pos.iter().map(|x| x / mx).sum::<f64>() / n, mx)
}

#[test]
#[ignore]
fn rx05_scale() {
    for (km, gw, gh) in [(800.0, 160, 102), (3200.0, 320, 205)] {
        for seed in [4242, 1, 2, 123456] {
            let p = window(seed, km, gw, gh);
            let Some(b) = belt_envelope(&p) else { println!("RX05S|km={km}|seed={seed}|no belt"); continue };
            let ws = generate_terrain(&p);
            let (e, s) = (shape(&b.env_m), shape(&ws.stress_field));
            let emx = e.4;
            let belt: Vec<usize> = (0..b.env_m.len()).filter(|&i| f64::from(b.env_m[i]) / emx > 0.10).collect();
            let smx = s.4;
            let reached = belt.iter().filter(|&&i| f64::from(ws.stress_field[i]).max(0.0) / smx > 0.10).count() as f64 / belt.len().max(1) as f64;
            println!("RX05S|km={km}|seed={seed}|front={}|env: >1%={:.3} >10%={:.3} >50%={:.3} mean={:.4}|stress: >1%={:.3} >10%={:.3} >50%={:.3} mean={:.4}|envelope cells>10% {} of which stress>10%: {:.3}", b.front, e.0, e.1, e.2, e.3, s.0, s.1, s.2, s.3, belt.len(), reached);
        }
    }
}

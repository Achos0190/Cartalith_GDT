//! C-9 (`WorldParams::collapse_below_sea`) through whole worlds: a caldera that fell below the sea stays there, and nothing else is let
//! go. The two functions it is made of are tested where they live, `cartalith_terrain::volcano_kinds`.

use cartalith_engine::{generate_terrain, WorldParams, WorldState};

/// Islands (half the range of heights under the sea) with the app's volcano rules, the coast hold, erosion, ice and rivers; `causal` picks the order of the surface processes.
fn params(seed: i32, causal: bool) -> WorldParams {
    let mut p = WorldParams::defaults(256, 164, seed);
    (p.map_width_km, p.sea_level, p.peak_m, p.carve_rivers, p.geology_model, p.hypsometry_earth) = (400.0, 0.5, 6000.0, true, true, true);
    (p.causal_tail, p.passes.glacial, p.crater.physical_model, p.crater.count) = (causal, true, true, 0);
    let v = &mut p.volc;
    (v.exclude_transform, v.edifice_model, v.morphometry, v.cinder_grid_law, v.kind_caldera, v.age_weathering) = (true, true, true, true, true, true);
    v.count = 120;
    p
}

/// Metres above the sea of every cell.
fn metres(p: &WorldParams, w: &WorldState) -> Vec<f64> {
    w.field.iter().map(|&h| (f64::from(h) - w.sea_level) * p.peak_m / (1.0 - w.sea_level)).collect()
}

/// Protects: the whole chain S13 to S24, in both orders, on a region and on a planet whose calderas may lie over the date line. Where the hold used to lift
/// a caldera floor to one metre, the floor is now under the sea, at no more than 300 m; no cell but such a floor sank below the sea and none rose out of it;
/// the sea level, the volcanoes and the rivers' rule (no channel's bed under the sea on land) hold; without calderas the switch does nothing.
/// MUTATIONS: the floors not taken out of `held` in `old_volcano_kinds` (they come back at 1 m); `settle_calderas` left out of `coast_hold` (kilometres deep);
/// an empty list handed to one tail; `p.collapse_below_sea` read as `true`; red.
#[test]
fn a_caldera_that_fell_below_the_sea_stays_there() {
    let mut worlds = 0;
    for (seed, planet, causal) in [314159, 8].into_iter().flat_map(|s| [(s, false, true), (s, false, false), (s, true, true)]) {
        let mut p = params(seed, causal);
        (p.world, p.seam_fit) = (planet, planet);
        let off = generate_terrain(&p);
        p.collapse_below_sea = true;
        let on = generate_terrain(&p);
        assert_eq!((off.sea_level, &off.volcanoes), (on.sea_level, &on.volcanoes));
        let (a, b) = (metres(&p, &off), metres(&p, &on));
        let sank: Vec<usize> = (0..a.len()).filter(|&i| a[i] > 0.0 && b[i] <= 0.0).collect();
        // Sideways round a planet, as the caldera lies.
        let in_a_rim = |i: usize| on.volcanoes.as_ref().expect("a table").iter().any(|e| {
            let dx = ((i % p.gw) as f64 - e.cx).abs();
            (if planet { dx.min(p.gw as f64 - dx) } else { dx }).hypot((i / p.gw) as f64 - e.cy) < 0.24 * e.r
        });
        assert!(sank.iter().all(|&i| in_a_rim(i) && b[i] > -300.1), "seed {seed}: a cell outside a caldera sank, or one lies too deep");
        assert!((0..a.len()).all(|i| a[i] > 0.0 || b[i] <= 0.0), "seed {seed}: sea became land");
        // The floors the hold had set at one metre: in the causal order the river carve follows it and may cut one a little.
        assert!(sank.iter().filter(|&&i| a[i] < 1.01).count() * 10 >= sank.len() * 9, "seed {seed}: more than the hold's own cells sank");
        let chan = &on.channels.as_ref().expect("rivers").chan;
        assert!(sank.iter().all(|&i| chan[i] == 0), "seed {seed}: a river in the sunk floor");
        worlds += usize::from(sank.len() >= 5);
        p.volc.kind_caldera = false;
        let mut q = p.clone();
        q.collapse_below_sea = false;
        assert!(generate_terrain(&p).field == generate_terrain(&q).field, "seed {seed}: without calderas");
    }
    assert!(worlds >= 5, "only {worlds} worlds have a caldera below the sea");
}

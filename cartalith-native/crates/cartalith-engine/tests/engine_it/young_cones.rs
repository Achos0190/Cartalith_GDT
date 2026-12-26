//! C-7 (`volc.young_after_ice`) through whole worlds: that the volcanoes younger than the ice, and only they, come after it, and that the world
//! round them keeps its sea level, table and rock. The lifting and laying are tested where they live, `cartalith_terrain::young_cones`, the
//! rock column in `stages::late`, and the order itself in `tests/stage_graph.rs`.

use cartalith_engine::{generate_terrain, WorldParams, WorldState};
use cartalith_terrain::{EdificeKind, PlacedEdifice};

/// A cold Classic world with the app's volcano rules and nothing that moves land but what a test turns on; 1.56 km a cell.
fn params(seed: i32) -> WorldParams {
    let mut p = WorldParams::defaults(256, 164, seed);
    (p.map_width_km, p.sea_level, p.peak_m, p.carve_rivers, p.geology_model, p.causal_tail) = (400.0, 0.42, 6000.0, false, true, true);
    (p.climate.lat_n, p.climate.lat_s, p.crater.physical_model, p.crater.count) = (75.0, 68.0, true, 0);
    let v = &mut p.volc;
    (v.exclude_transform, v.edifice_model, v.morphometry, v.cinder_grid_law, v.age_weathering, v.young_after_ice) = (true, true, true, true, true, true);
    v.count = 60;
    p
}

/// The world `p` makes under the strongest ice the sliders allow, or under none.
fn made(p: &WorldParams, ice: bool) -> WorldState {
    let mut p = p.clone();
    (p.passes.glacial, p.passes.glacial_ela, p.passes.glacial_kg, p.passes.glacial_passes) = (ice, true, 1.0, 30);
    generate_terrain(&p)
}

/// Metres in a unit of height.
fn unit_m(p: &WorldParams, w: &WorldState) -> f64 {
    p.peak_m / (1.0 - w.sea_level)
}

fn young(e: &PlacedEdifice) -> bool {
    e.years.expect("years") < 10_000.0
}

/// How far cell `i` lies from the centre of `e`, in its radii.
fn out(p: &WorldParams, e: &PlacedEdifice, i: usize) -> f64 {
    ((i % p.gw) as f64 - e.cx).hypot((i / p.gw) as f64 - e.cy) / e.r
}

/// The volcano whose lava is the top rock at `i`: the one that marked the cell, where the rock column has a contact under it.
fn lava_of(p: &WorldParams, w: &WorldState, i: usize) -> Option<PlacedEdifice> {
    let col = w.geology.column().expect("a rock column");
    let rows = w.volcanoes.as_ref().expect("a table");
    (w.volcanic_field[i] > 0.2 && !col.contact[i].is_nan()).then(|| *rows.iter().find(|e| ((1.0 - out(p, e, i)) * (1.0 - e.age)) as f32 == w.volcanic_field[i]).expect("a mark is some volcano's"))
}

/// Protects I-6, on the rock: ice that cut the ground takes nothing off the lava of a volcano younger than 10 000 years, which came after it, and does take it off an older one's;
/// without the switch it takes it off both. And I-7 and I-8: the volcanoes, their marks and the sea level are those of the world without the switch.
/// MUTATIONS: `young_cones_on` ahead of the ice in `tail_causal`; `young_after_ice` read as `true` in `young_cones_off`; `FRESH_YEARS` a hundred times as long; red.
#[test]
fn ice_cuts_the_old_volcanoes_and_not_the_young() {
    // By switch and by age (old, young): how much lava the ice left less than there would be without it, m, and over how many cells it cut the ground.
    let mut lost = [[(0f64, 0usize); 2]; 2];
    for seed in [24601, 314159, 71077345, 6] {
        let mut tables = Vec::new();
        for (n, on) in [false, true].into_iter().enumerate() {
            let mut p = params(seed);
            p.volc.young_after_ice = on;
            let (bare, iced) = (made(&p, false), made(&p, true));
            let m = unit_m(&p, &iced);
            let (c0, c1) = (bare.geology.column().expect("rock"), iced.geology.column().expect("rock"));
            for i in 0..p.gw * p.gh {
                let Some(e) = lava_of(&p, &iced, i) else { continue };
                if c0.contact[i].is_nan() { continue; }
                // What the ice met: the ground under a cone laid after it, the lava itself under any other.
                let late = on && young(&e);
                let cut = if late { c0.contact[i] - c1.contact[i] } else { bare.field[i] - iced.field[i] };
                if f64::from(cut) * m > 10.0 {
                    let thinner = (bare.field[i] - c0.contact[i]) - (iced.field[i] - c1.contact[i]);
                    let l = &mut lost[n][usize::from(young(&e))];
                    *l = (l.0 + f64::from(thinner) * m, l.1 + 1);
                }
            }
            tables.push((iced.sea_level.to_bits(), iced.volcanoes, iced.volcanic_field));
        }
        assert!(tables[0] == tables[1], "seed {seed}: the sea level, a volcano or a mark moved");
    }
    let mean = |(sum, n): (f64, usize)| sum / n as f64;
    assert!(lost.iter().flatten().all(|l| l.1 >= 20), "too little ice to say anything: {lost:?}");
    let [[old_off, young_off], [old_on, young_on]] = lost.map(|r| r.map(mean));
    assert!(old_off > 10.0 && young_off > 10.0 && old_on > 10.0, "the control: {lost:?}");
    assert!(young_on <= 0.0, "the ice took {young_on} m off cones that came after it");
}

/// Protects: no young cone is lost, doubled or left with a moat on a world that rivers, slopes and ice have worn: each stands over the land round it between
/// two thirds and one and a half times as high as it was planned. MUTATIONS: either of the two calls in `tail_causal` left out; red.
#[test]
fn every_young_volcano_stands_once() {
    let mut n = 0;
    for seed in 0..12 {
        let mut p = params(seed);
        // Few, so that some stand alone.
        p.volc.count = 12;
        let planned = { let mut q = p.clone(); q.volc.young_after_ice = false; made(&q, false) };
        p.carve_rivers = true;
        let w = made(&p, true);
        let rows = w.volcanoes.as_ref().expect("a table");
        // Of a cone with nobody else's ground in its ring: its upper half's mean height over the ring's.
        let stands = |f: &[f32], e: &PlacedEdifice| {
            let mean = |lo: f64, hi: f64| { let v: Vec<f64> = (0..f.len()).filter(|&i| (lo..=hi).contains(&out(&p, e, i))).map(|i| f64::from(f[i])).collect(); v.iter().sum::<f64>() / v.len() as f64 };
            mean(0.0, 0.5) - mean(1.0, 1.4)
        };
        for e in rows.iter().filter(|e| young(e) && e.r > 3.0) {
            let alone = rows.iter().all(|o| o == e || (o.cx - e.cx).hypot(o.cy - e.cy) > 1.4 * e.r + o.r);
            let inside = e.cx > 1.4 * e.r && e.cx < p.gw as f64 - 1.4 * e.r && e.cy > 1.4 * e.r && e.cy < p.gh as f64 - 1.4 * e.r;
            let was = stands(&planned.field, e);
            if alone && inside && was > 0.3 * e.h {
                let share = stands(&w.field, e) / was;
                assert!((0.67..1.5).contains(&share), "seed {seed}: {:?} at ({:.0},{:.0}) stands at {share} of its planned height", e.kind, e.cx, e.cy);
                n += 1;
            }
        }
    }
    assert!(n >= 5, "only {n} cones stand alone");
}

/// Protects: where there is no young cone to lay, the switch does nothing at all: in the reference's order, without a volcano table, on the reference's cones, which have no kind, and with no volcano.
/// MUTATIONS: `young_cones_off` called in `tail_reference` too; red. (The other three are held by control flow: no table, no kind, no row.)
#[test]
fn elsewhere_the_switch_does_nothing() {
    let worlds: [fn(&mut WorldParams); 4] = [|p| p.causal_tail = false, |p| p.geology_model = false, |p| p.volc.edifice_model = false, |p| p.volc.count = 0];
    for (k, change) in worlds.into_iter().enumerate() {
        let run = |on: bool| {
            let mut p = params(24601);
            change(&mut p);
            (p.carve_rivers, p.volc.young_after_ice) = (true, on);
            made(&p, true)
        };
        let (a, b) = (run(false), run(true));
        assert!(a.field == b.field && a.volcanoes == b.volcanoes, "world {k}");
    }
}

/// Protects duty five (Ruling DJ item 3): a supervolcano whose own volcano is young keeps its caldera as it fell, with no fresh cone in it, and the young cones beside it still come late.
/// MUTATION: `None` for the site in `tail_causal`'s call; red.
#[test]
fn no_young_cone_stands_in_the_supervolcanos_caldera() {
    let mut seen = 0;
    for seed in 0..12 {
        let mut p = params(seed);
        // Many, and all of them young: on some worlds one stood where the caldera fell.
        (p.volc.count, p.volc.age, p.volc.kind_supervolcano, p.volc.kinds_force_rare) = (120, 0.1, true, true);
        let on = made(&p, false);
        p.volc.young_after_ice = false;
        let off = made(&p, false);
        let rows = on.volcanoes.as_ref().expect("a table");
        let Some(s) = rows.iter().find(|e| e.kind == Some(EdificeKind::Supervolcano)) else { continue };
        assert_eq!(on.volcanoes, off.volcanoes);
        // The heart of the caldera, whichever way it lies.
        let heart: Vec<usize> = (0..p.gw * p.gh).filter(|&i| out(&p, s, i) < 0.15).collect();
        let under = rows.iter().any(|e| young(e) && heart.iter().any(|&i| out(&p, e, i) < 0.8));
        assert!(heart.iter().all(|&i| on.field[i] == off.field[i]), "seed {seed}: the caldera moved");
        assert!(on.field != off.field, "seed {seed}: no cone came late");
        seen += usize::from(under && heart.len() > 5);
    }
    assert!(seen >= 3, "only {seen} calderas on a young volcano");
}

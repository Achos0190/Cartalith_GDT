//! C-7 through whole worlds: that the volcanoes younger than the ice, and only they, come after it, and that the world
//! round them keeps its sea level, table and rock. The lifting and laying are tested where they live, `cartalith_terrain::young_cones`, the
//! rock column in `stages::late`, and the order itself in `tests/stage_graph.rs`. Inside the crate because they compare with the planned land
//! ([`planned`]), which no caller outside it can ask for.

use crate::{generate_terrain, WorldParams, WorldState};
use cartalith_terrain::{EdificeKind, PlacedEdifice};

/// A cold Classic world with the app's volcano rules and nothing that moves land but what a test turns on; 1.56 km a cell.
fn params(seed: i32) -> WorldParams {
    let mut p = WorldParams::defaults(256, 164, seed);
    (p.map_width_km, p.sea_level, p.peak_m, p.carve_rivers, p.geology_model) = (400.0, 0.42, 6000.0, false, true);
    (p.climate.lat_n, p.climate.lat_s, p.crater.physical_model, p.crater.count) = (75.0, 68.0, true, 0);
    // The stamps' soft top, without which no volcano waits: a hard one cuts summits off for good.
    p.tect.orogen_relief = true;
    let v = &mut p.volc;
    (v.exclude_transform, v.edifice_model, v.morphometry, v.cinder_grid_law) = (true, true, true, true);
    v.count = 60;
    p
}

/// The world `p` makes under the strongest ice the sliders allow, or under none.
fn made(p: &WorldParams, ice: bool) -> WorldState {
    let mut p = p.clone();
    (p.passes.glacial, p.passes.glacial_ela, p.passes.glacial_kg, p.passes.glacial_passes) = (ice, true, 1.0, 30);
    generate_terrain(&p)
}

/// The world `p` before its tail: every volcano on the land as it was planned, and nothing after it.
fn planned(p: &WorldParams) -> WorldState {
    crate::generate_terrain_inner(p, false, false, |_, _, _, _, _| ()).0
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

/// Protects I-6, on the rock: ice that cut the ground takes nothing off the lava of a volcano younger than 10 000 years, which came after it, and does take it off an older one's.
/// And I-7 and I-8: the volcanoes, their marks and the sea level are those of the planned land.
/// MUTATIONS: `young_cones_on` ahead of the ice in `tails::tail`; `FRESH_YEARS` a hundred times as long; red.
#[test]
fn ice_cuts_the_old_volcanoes_and_not_the_young() {
    // By age (old, young): how much lava the ice left less than there would be without it, m, and over how many cells it cut the ground.
    let mut lost = [(0f64, 0usize); 2];
    for seed in [24601, 314159, 71077345, 6] {
        let p = params(seed);
        let (bare, iced) = (made(&p, false), made(&p, true));
        let m = unit_m(&p, &iced);
        let (c0, c1) = (bare.geology.column().expect("rock"), iced.geology.column().expect("rock"));
        for i in 0..p.gw * p.gh {
            let Some(e) = lava_of(&p, &iced, i) else { continue };
            if c0.contact[i].is_nan() { continue; }
            // What the ice met: the ground under a cone laid after it, the lava itself under any other.
            let cut = if young(&e) { c0.contact[i] - c1.contact[i] } else { bare.field[i] - iced.field[i] };
            if f64::from(cut) * m > 10.0 {
                let thinner = (bare.field[i] - c0.contact[i]) - (iced.field[i] - c1.contact[i]);
                let l = &mut lost[usize::from(young(&e))];
                *l = (l.0 + f64::from(thinner) * m, l.1 + 1);
            }
        }
        let plan = planned(&p);
        assert!(plan.sea_level.to_bits() == iced.sea_level.to_bits() && plan.volcanoes == iced.volcanoes && plan.volcanic_field == iced.volcanic_field, "seed {seed}: the sea level, a volcano or a mark moved");
    }
    assert!(lost.iter().all(|l| l.1 >= 20), "too little ice to say anything: {lost:?}");
    let [old, late] = lost.map(|(sum, n)| sum / n as f64);
    assert!(old > 10.0, "the control: {lost:?}");
    assert!(late <= 0.0, "the ice took {late} m off cones that came after it");
}

/// `p` with volcanoes all younger than the ice and nothing at all that wears the land: plates that
/// stand still raise no mountain belt, whose valleys the late breach would open.
fn unworn(p: &WorldParams) -> WorldParams {
    let mut p = p.clone();
    (p.volc.age, p.tect.high_ceiling, p.peak_earth) = (0.12, true, true);
    (p.volc.provinces, p.tect.vel) = (false, 0.0);
    p
}

/// Protects the first fault the check of 2026-12-27 found, and what the second one did: where nothing has worn the ground, a volcano laid down late stands at every cell as high as it was planned, whether
/// an older peak, an island, a gorge or another volcano lies under it. Only where the roughness of its foot dips under nothing, up to 28 m on these worlds, is the ground kept: K8 lowers no cell. The first build left summits kilometres short here, and islands at the coast hold's one metre; the second raised valleys and sea floor by up to 12 km.
/// MUTATIONS: the first build itself, which laid a cone on a mean of the ground; the second, which filled valleys; red.
#[test]
fn a_young_volcano_ends_as_high_as_it_was_planned() {
    for seed in [24601, 6, 9109] {
        let p = unworn(&params(seed));
        let (planned, late) = (planned(&p), made(&p, false));
        let m = unit_m(&p, &late);
        let higher = |i: usize| f64::from(late.field[i] - planned.field[i]) * m;
        let wrong = (0..p.gw * p.gh).find(|&i| !(-1.0..50.0).contains(&higher(i)));
        assert!(wrong.is_none(), "seed {seed}: {:?} m higher than planned at cell {wrong:?}", wrong.map(higher));
        assert!(late.volcanoes.as_ref().expect("a table").iter().filter(|e| young(e)).count() > 20, "premise: young volcanoes");
    }
}

/// Protects the second: the ground a young volcano's lava lies on, which the rock column records, is the ground of the same world without a volcano, under the highest summits too, where the
/// world's top squeezes all heights to one. The first build had it up to 16 km too high and 3 km too low. MUTATIONS: the cones taken off after the ceiling in `ground_under_young`; red. And the first build itself.
#[test]
fn the_lava_lies_on_the_ground_that_was_there() {
    let mut high = 0;
    for seed in [24601, 6, 9109] {
        let mut p = params(seed);
        // A high sea leaves little room up to the world's top, which stays where the reference has it, and many volcanoes stand on one another.
        (p.sea_level, p.volc.count) = (0.8, 120);
        let low = |p: &WorldParams| {
            let mut p = unworn(p);
            p.tect.high_ceiling = false;
            made(&p, false)
        };
        let late = low(&p);
        p.volc.count = 0;
        let bare = low(&p);
        assert_eq!(late.sea_level, bare.sea_level);
        let (m, col) = (unit_m(&p, &late), late.geology.column().expect("a rock column"));
        let lava: Vec<usize> = (0..p.gw * p.gh).filter(|&i| late.volcanic_field[i] > 0.2 && !col.contact[i].is_nan()).collect();
        let worst = lava.iter().map(|&i| f64::from(col.contact[i] - bare.field[i]) * m).fold(0.0, |w: f64, off| if off.abs() > w.abs() { off } else { w });
        assert!(worst.abs() < 1.0, "seed {seed}: the ground is off by {worst} m");
        // Under the soft top, which presses what stood over 1.05 into its last hundredth.
        high += lava.iter().filter(|&&i| late.field[i] > 0.99).count();
    }
    assert!(high > 500, "premise: {high} cells squeezed under the world's top");
}

/// Protects: no young cone is lost, doubled or left with a moat on a world that rivers, slopes and ice have worn: each stands over the land round it between
/// two thirds and one and a half times as high as it was planned. MUTATIONS: either of the two calls in `tails::tail` left out; red.
#[test]
fn every_young_volcano_stands_once() {
    let mut n = 0;
    for seed in 0..12 {
        let mut p = params(seed);
        // Few, so that some stand alone.
        p.volc.count = 12;
        let planned = planned(&p);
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

/// Protects duty five (Ruling DJ item 3): a supervolcano whose own volcano is young keeps its caldera as it fell, with no fresh cone in it, and the young cones beside it still come late.
/// MUTATION: `None` for the site in `ground_under_young`'s `held_back`; red.
#[test]
fn no_young_cone_stands_in_the_supervolcanos_caldera() {
    let mut seen = 0;
    for seed in 0..12 {
        let mut p = params(seed);
        // Many, and all of them young: on some worlds one stood where the caldera fell.
        (p.volc.count, p.volc.age, p.volc.kind_supervolcano, p.volc.kinds_force_rare) = (120, 0.1, true, true);
        let on = made(&p, false);
        let off = planned(&p);
        let rows = on.volcanoes.as_ref().expect("a table");
        let Some(s) = rows.iter().find(|e| e.kind == Some(EdificeKind::Supervolcano)) else { continue };
        // The heart of the caldera, whichever way it lies.
        let heart: Vec<usize> = (0..p.gw * p.gh).filter(|&i| out(&p, s, i) < 0.15).collect();
        let under = rows.iter().any(|e| young(e) && heart.iter().any(|&i| out(&p, e, i) < 0.8));
        assert!(heart.iter().all(|&i| on.field[i] == off.field[i]), "seed {seed}: the caldera moved");
        assert!(on.field != off.field, "seed {seed}: no cone came late");
        seen += usize::from(under && heart.len() > 5);
    }
    assert!(seen >= 3, "only {seen} calderas on a young volcano");
}

/// Protects the two halves of C-7 on a pile: with no river, slope or ice between them, taking the young cones off (K7) and laying them down (K8) leaves the land as S8 to S13 made it, to 30 m, where the sea level is
/// solved for the world's land and the metres of the limit hang on it. MUTATION: K7 taking them off one by one; red.
#[test]
fn the_young_come_off_a_pile_and_go_on_again() {
    for seed in 1..=4 {
        let mut p = params(seed);
        (p.climate, p.tect.high_ceiling) = (WorldParams::defaults(8, 8, 1).climate, true);
        p.world_structure = crate::WorldStructureParams { enabled: true, continentality: 0.05, fragmentation: 1.0, tectonic_energy: 0.9, ocean_depth: 0.8, hotspot_density: 1.0 };
        let with = generate_terrain(&p);
        // The same world whose tail is told of no ground under the young, so that they stay as they were planned.
        let without = crate::generate_terrain_inner(&p, false, false, |p, s, belt, land, st| {
            crate::tails::tail(p, &crate::stages::Settled { young_ground: None, ..*s }, belt, land, st);
        }).0;
        assert!(with.sea_level > 0.6, "premise: a level far from the configured 0.42");
        let m = p.peak_m / (1.0 - with.sea_level);
        let off = with.field.iter().zip(without.field.iter()).map(|(a, b)| f64::from((a - b).abs()) * m).fold(0.0, f64::max);
        assert!(off < 30.0, "seed {seed}: off by {off} m");
    }
}

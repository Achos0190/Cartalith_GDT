//! **The land fits at the date line** (`WorldParams::seam_fit`, LC-32; owner Ruling LC item 32) through whole worlds: that the engine asks
//! every pass that used to stop at the map's edge to see across it on a planet, and never on a regional map. The rules are tested where they
//! live, `cartalith_terrain::seam_tests`. The worlds are the reference's (`WorldParams::defaults`) with the port's stages the switch reaches
//! switched on, small enough for a debug build.

use cartalith_engine::{generate_terrain, WorldParams};

const GW: usize = 256;
const GH: usize = 128;

/// A world `km` round (or wide) with nothing after the stamps that moves land: no rivers, no ice.
fn world(seed: i32, km: f64, planet: bool, fit: bool) -> WorldParams {
    let mut p = WorldParams::defaults(GW, GH, seed);
    (p.map_width_km, p.world, p.seam_fit, p.carve_rivers) = (km, planet, fit, false);
    (p.volc.count, p.crater.count) = (0, 0);
    p
}

/// Column `x` against the next one round the planet, for every column: the mean step of `f`. The last is the date line.
fn steps(f: &[f32]) -> Vec<f64> {
    (0..GW).map(|x| (0..GH).map(|y| f64::from((f[y * GW + x] - f[y * GW + (x + 1) % GW]).abs())).sum::<f64>() / GH as f64).collect()
}

/// How many columns step more than the date line does.
fn steeper(f: &[f32]) -> usize {
    let s = steps(f);
    s[..GW - 1].iter().filter(|&&q| q > s[GW - 1]).count()
}

/// Protects: a regional map never reaches round itself. Every cell that a crater, a volcano or a caldera changed on a region lies in
/// the disc of one of them, measured without going round, and a supervolcano, one to a map, never stands at both the west and the east
/// edge. The control: on planets with the same seeds all four do go round. It needs no switch, and so outlives RR-5; until RR-4 the test compared a region with
/// `seam_fit` on and off. A region's crust age, volcanoes and river valleys are held by `stage_reference_app.txt` too.
/// MUTATIONS: `world && p.seam_fit` as `p.seam_fit` in `volcanism`, `craters`, `cut_calderas` or `collapse` (`stages/relief.rs`).
#[test]
fn nothing_on_a_region_reaches_round_it() {
    // Over the seeds, the cells of craters, volcanoes and calderas that no disc `(cx, cy, r)` holds, and the supervolcanoes at both edges.
    let gone_round = |planet: bool| {
        let mut n = [0; 4];
        for seed in 0..12 {
            let base = world(seed, 300.0, planet, true);
            let made = |caldera: bool, rare: bool| {
                let mut p = base.clone();
                (p.crater.count, p.volc.count, p.geology_model) = (200, 40, true);
                (p.volc.edifice_model, p.volc.morphometry, p.volc.kind_caldera) = (true, true, caldera);
                (p.volc.kind_supervolcano, p.volc.kinds_force_rare) = (rare, rare);
                generate_terrain(&p)
            };
            let (plain, cut, rare) = (made(false, false), made(true, false), made(false, true));
            // A crater's marks end at 1.25 of its radius, which is at least 1.5 cells (`stamp_one_crater`).
            let craters: Vec<_> = cartalith_terrain::place_craters(GW, GH, seed as u32, base.map_width_km, base.planet.g, 200, false, 0.0)
                .iter()
                .map(|c| (c.cx, c.cy, 1.25 * c.rad_cells.max(1.5)))
                .collect();
            let volcanoes: Vec<_> = plain.volcanoes.as_ref().expect("forty volcanoes").iter().map(|v| (v.cx, v.cy, v.r)).collect();
            let hits: [(&dyn Fn(usize) -> bool, &[(f64, f64, f64)]); 3] = [
                (&|i| plain.impact_field[i] > 0.0, &craters),
                (&|i| plain.volcanic_field[i] > 0.0, &volcanoes),
                (&|i| cut.field[i] != plain.field[i], &volcanoes),
            ];
            for (n, (hit, discs)) in n.iter_mut().zip(hits) {
                let inside = |i: usize| discs.iter().any(|&(cx, cy, r)| ((i % GW) as f64 - cx).hypot((i / GW) as f64 - cy) <= r);
                *n += (0..GW * GH).filter(|&i| hit(i) && !inside(i)).count();
            }
            let at = |x: usize| (0..GH).map(|y| y * GW + x).any(|i| rare.volcanic_field[i] > plain.volcanic_field[i]);
            n[3] += usize::from(at(0) && at(GW - 1));
        }
        n
    };
    let (region, planet) = (gone_round(false), gone_round(true));
    assert_eq!(region, [0; 4], "a region: crater, volcano and caldera cells outside every disc, supervolcanoes at both edges");
    assert!(planet.iter().all(|&n| n > 0), "the control, a planet: {planet:?}");
}

/// Protects: on six planets the land and the crust's age step no more at the date line than elsewhere: at least 30 of the 255 other
/// columns step more (34 to 246 did when this was written). Without the switch no other column of the age does, and at most 19 of the
/// land (the control): the misfit the owner saw.
/// MUTATIONS: the fade as steep as a cliff (`if t <= 0.0` as `if t < 0.9` in `on_the_circle`); `false` for the switch in `substrate::age` or `substrate::heterogeneity`.
#[test]
fn the_land_fits_at_the_date_line() {
    for seed in [12345, 810_621, 2718, 60606, 5150, 777] {
        let made = |fit| {
            let w = generate_terrain(&world(seed, 40_075.0, true, fit));
            let s = steps(&w.field);
            let most = |r: std::ops::Range<usize>| s[r].iter().copied().fold(0.0, f64::max);
            // The last eighth is where the noise fades into itself: no column there may be the steepest of the planet.
            assert!(!fit || most(224..GW - 1) <= most(0..224), "seed {seed}: a cliff inside the fade, {} against {}", most(224..GW - 1), most(0..224));
            (steeper(&w.field), steeper(&w.age_field))
        };
        let (old, new) = (made(false), made(true));
        assert!(new.0 >= 30 && new.1 >= 30, "seed {seed}: {new:?} columns step more");
        assert!(old.0 < 20 && old.1 == 0, "seed {seed}: the control, {old:?}");
    }
}

/// Protects: the roughness of the land on a map marked as a whole world but only 60 km round, where its noise makes 8.3 turns of a
/// five-turn pattern. The crust's own noise is off, so nothing else can show. MUTATION: `seam: false` in `substrate::height_params`.
#[test]
fn a_tiny_planet_fits_too() {
    let made = |fit| {
        let mut p = world(4242, 60.0, true, fit);
        p.tect.hetero = 0.0;
        steeper(&generate_terrain(&p).field)
    };
    let (old, new) = (made(false), made(true));
    assert!(new >= 30 && old < 20, "{old} and {new} columns step more");
}

/// Protects: a volcano, a crater and a supervolcano at the date line of a real world are stamped on both sides. Over 20 small
/// planets the switch adds marked cells beside the line and takes none away; the supervolcano's own marks are those a world with
/// it has and the same world without it has not. MUTATIONS: `false` for the wrap in `volcanism`, `craters` or `old_volcano_kinds`.
#[test]
fn volcanoes_and_craters_at_the_date_line_are_whole() {
    let mut added = [0usize; 2];
    let mut both_sides = 0;
    for seed in 0..20 {
        let made = |fit: bool, rare: bool| {
            let mut p = world(seed, 800.0, true, fit);
            // Both ways of placing volcanoes: in provinces, the default, and without.
            p.volc.provinces = seed % 2 == 0;
            (p.volc.count, p.crater.count, p.geology_model) = (20, 60, true);
            (p.volc.edifice_model, p.volc.morphometry, p.volc.kind_supervolcano, p.volc.kinds_force_rare) = (true, true, rare, rare);
            generate_terrain(&p)
        };
        let (off, on, rare) = (made(false, false), made(true, false), made(true, true));
        for (n, (a, b)) in added.iter_mut().zip([(off.volcanic_field.as_slice(), on.volcanic_field.as_slice()), (off.impact_field.as_slice(), on.impact_field.as_slice())]) {
            assert!(a.iter().zip(b).all(|(a, b)| b >= a), "seed {seed}: a mark was lost");
            *n += a.iter().zip(b).filter(|(a, b)| **a == 0.0 && **b > 0.0).count();
        }
        let more = |x: std::ops::Range<usize>| (0..GW * GH).any(|i| x.contains(&(i % GW)) && rare.volcanic_field[i] > on.volcanic_field[i]);
        both_sides += usize::from(more(0..4) && more(GW - 4..GW));
    }
    assert!(added.iter().all(|&n| n > 0), "volcano and crater cells across the line: {added:?}");
    assert!(both_sides > 0, "no supervolcano crossed the line: the fixture proves nothing");
}

/// Protects: volcanoes placed without provinces go over the line too, and a caldera re-cut there is re-cut on both sides: some row
/// changes in the first and in the last column. MUTATIONS: `false` for the wrap in the second call of `volcanism`; in `reprofile_calderas`' call.
#[test]
fn every_way_of_making_a_volcano_reaches_over_the_line() {
    let (mut simple, mut recut) = (0, 0);
    for seed in 0..20 {
        let made = |fit: bool, caldera: bool| {
            let mut p = world(seed, 800.0, true, fit);
            (p.volc.count, p.geology_model, p.volc.provinces) = (40, true, caldera);
            (p.volc.edifice_model, p.volc.morphometry) = (true, true);
            p.volc.kind_caldera = caldera;
            generate_terrain(&p)
        };
        let (off, on) = (made(false, false), made(true, false));
        simple += (0..GW * GH).filter(|&i| on.volcanic_field[i] > off.volcanic_field[i]).count();
        let caldera = made(true, true);
        let plain = {
            let mut p = world(seed, 800.0, true, true);
            (p.volc.count, p.geology_model, p.volc.edifice_model, p.volc.morphometry) = (40, true, true, true);
            generate_terrain(&p)
        };
        let differ = |i: usize| caldera.field[i] != plain.field[i];
        recut += (0..GH).filter(|y| differ(y * GW) && differ(y * GW + GW - 1)).count();
    }
    assert!(simple > 0 && recut > 0, "{simple} cells marked, {recut} rows re-cut on both sides");
}

/// Protects: the rock of an arc volcano over the line: its core is andesite on the far side as on the near one. MUTATION: `inp.world` as
/// `false` in the core's distance in `build_geology`.
#[test]
fn an_arc_volcanos_core_is_one_rock_over_the_line() {
    use cartalith_terrain::geology::Rock;
    use cartalith_terrain::{volcano_attr::owner_of, VolcanicSetting};
    let mut core = [[0usize; 2]; 2];
    for seed in 0..48 {
        let mut p = world(seed, 800.0, true, true);
        (p.volc.count, p.geology_model, p.volc.edifice_model, p.volc.morphometry) = (40, true, true, true);
        let w = generate_terrain(&p);
        let (Some(v), Some(col)) = (w.volcanoes.as_ref(), w.geology.column()) else { continue };
        for i in 0..GW * GH {
            let x = (i % GW) as f64;
            let Some(h) = owner_of(v, x, (i / GW) as f64, Some((&w.volcanic_field, GW))) else { continue };
            if h.edifice.setting == VolcanicSetting::Arc && h.t < 0.3 && h.edifice.age < 0.3 {
                let far = &mut core[usize::from(h.x != x)];
                (far[0], far[1]) = (far[0] + 1, far[1] + usize::from(col.rock_top[i] == Rock::Andesite as u8));
            }
        }
    }
    let [near, far] = core;
    assert!(far[0] > 0 && near[1] * 10 > near[0] * 9 && far[1] * 10 > far[0] * 9, "andesite in the core: near {near:?}, far {far:?}");
}

/// Protects: an imported whole planet's crust age and volcanic arcs cross the line, and an imported region never reads the switch.
/// MUTATIONS: `world && p.seam_fit` in `infer_tectonics` as `false` or as `p.seam_fit`, for the age or for the arcs.
#[test]
fn an_imported_planet_fits_and_a_region_does_not_change() {
    for seed in [12345, 2718, 60606, 5150] {
        let made = |planet: bool, fit: bool| {
            let p = world(seed, 40_075.0, planet, true);
            let heights = generate_terrain(&p).field.to_vec();
            cartalith_engine::import::infer_tectonics(heights, &WorldParams { seam_fit: fit, ..p })
        };
        let (old, new) = (made(true, false), made(true, true));
        assert!(steeper(&new.age_field) >= 15 && steeper(&old.age_field) == 0, "seed {seed}: age");
        // An arc stands beside the line on two of the four.
        if [2718, 60606].contains(&seed) {
            assert!(steeper(&new.volcanic_field) >= 30 && steeper(&old.volcanic_field) < 5, "seed {seed}: arcs");
        }
        let (a, b) = (made(false, false), made(false, true));
        assert!(a.age_field == b.age_field && a.volcanic_field == b.volcanic_field && a.resistance_field == b.resistance_field, "seed {seed}: a region");
    }
}

/// Protects: a river valley at the date line has both its sides on planets of fine cells (0.4 km), in both orders of the
/// surface processes. MUTATION: `let wraps = world && p.seam_fit` as `false` in `river_carve`.
#[test]
fn a_valley_leaves_no_cliff_at_the_line() {
    for causal in [false, true] {
        for seed in 0..12 {
            let mut p = world(seed, 100.0, true, true);
            (p.carve_rivers, p.causal_tail) = (true, causal);
            // 17 to 240 columns step more. With the valley cut off at the edge none does on seven to eight of the twelve.
            let n = steeper(&generate_terrain(&p).field);
            assert!(n >= 10, "causal {causal}, seed {seed}: {n} columns step more than the line");
        }
    }
}

/// Protects: a planet turned after it was made keeps the volcanoes that stand over its old date line, and each still owns all its marked
/// ground, now in the middle of the map. The control: without the switch the old edge cut them off, none stands over it by its marks, and
/// the table drops them, as it always did. MUTATION: `stands_over_the_line` left out of `turn_world`'s `whole`.
#[test]
fn a_turned_planet_keeps_its_volcanoes_whole() {
    use cartalith_terrain::volcano_attr::stands_over_the_line;
    let mut kept = 0;
    for seed in 0..16 {
        for fit in [false, true] {
            let mut p = world(seed, 800.0, true, fit);
            (p.volc.count, p.geology_model, p.volc.edifice_model, p.volc.morphometry) = (40, true, true, true);
            let mut w = generate_terrain(&p);
            let table = w.volcanoes.clone().expect("forty volcanoes");
            let over: Vec<_> = table.iter().filter(|e| stands_over_the_line(e, &w.volcanic_field, GW)).collect();
            assert!(fit || over.is_empty(), "seed {seed}: cut off, yet over the line");
            cartalith_engine::center::turn_world(&mut w, GW, GH, 128);
            let turned = w.volcanoes.clone().expect("most volcanoes stand clear of the line");
            assert!(over.iter().all(|e| turned.iter().any(|q| (q.cx, q.cy, q.r) == ((e.cx - 128.0).rem_euclid(GW as f64), e.cy, e.r))), "seed {seed}: a volcano was lost");
            // The table after the turn holds nothing the old edge cut through but those: without the switch, nothing at all.
            let clear = |e: &&cartalith_terrain::PlacedEdifice| e.cx - e.r >= 0.0 && e.cx + e.r <= GW as f64 - 1.0;
            assert_eq!(turned.len(), table.iter().filter(clear).count() + over.len(), "seed {seed}, switch {fit}");
            kept += over.len();
        }
    }
    assert!(kept > 0, "no volcano stands over the line: the fixture proves nothing");
}

/// Protects: the engine dries the craters of active volcanoes on the far side of the line too. MUTATION: `false` for the wrap in
/// `late::dry_active_craters`.
#[test]
fn a_crater_over_the_line_is_dried_by_the_engine() {
    use cartalith_terrain::volcano_attr::owner_of;
    let mut far = 0;
    for seed in 0..48 {
        let made = |dry: bool| {
            let mut p = world(seed, 400.0, true, true);
            (p.volc.count, p.geology_model, p.volc.edifice_model, p.volc.morphometry) = (60, true, true, true);
            // The youngest volcanoes there are: all active.
            (p.volc.age, p.volc.dry_active_craters) = (0.0, dry);
            generate_terrain(&p)
        };
        let (wet, dry) = (made(false), made(true));
        let Some(table) = dry.volcanoes.as_ref() else { continue };
        far += (0..GW * GH)
            .filter(|&i| wet.field[i] != dry.field[i])
            .filter(|&i| owner_of(table, (i % GW) as f64, (i / GW) as f64, Some((&dry.volcanic_field, GW))).is_some_and(|h| h.x != (i % GW) as f64))
            .count();
    }
    assert!(far > 0, "no crater cell on the far side was dried");
}

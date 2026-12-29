//! **The land fits at the date line** (LC-32; owner Ruling LC item 32) through whole worlds: that the engine asks
//! every pass that used to stop at the map's edge to see across it on a planet, and never on a regional map. The rules are tested where they
//! live, `cartalith_terrain::seam_tests`. The worlds are the reference's (`WorldParams::defaults`) with the port's stages that see across the line
//! switched on, small enough for a debug build.

use cartalith_engine::{generate_terrain, WorldParams};

const GW: usize = 256;
const GH: usize = 128;

/// A world `km` round (or wide) with nothing after the stamps that moves land: no rivers, no ice.
fn world(seed: i32, km: f64, planet: bool) -> WorldParams {
    let mut p = WorldParams::defaults(GW, GH, seed);
    (p.map_width_km, p.world, p.carve_rivers) = (km, planet, false);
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
/// edge. The control: on planets with the same seeds all four do go round. Half the seeds place their volcanoes in provinces, the
/// default, half without. A region's crust age, volcanoes and river valleys are held by `stage_reference_app.txt` too.
/// MUTATIONS: `p.world` as `true` or `false` in `volcanism`, `craters`, `cut_calderas` or `collapse` (`stages/relief.rs`).
#[test]
fn nothing_on_a_region_reaches_round_it() {
    // Over the seeds, the cells of craters, volcanoes and calderas that no disc `(cx, cy, r)` holds, and the supervolcanoes at both edges.
    let gone_round = |planet: bool| {
        let mut n = [0; 4];
        for seed in 0..12 {
            let base = world(seed, 300.0, planet);
            let made = |caldera: bool, rare: bool| {
                let mut p = base.clone();
                (p.crater.count, p.volc.count, p.geology_model, p.volc.provinces) = (200, 40, true, seed % 2 == 0);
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
            let hits: [&dyn Fn(usize) -> bool; 3] = [&|i| plain.impact_field[i] > 0.0, &|i| plain.volcanic_field[i] > 0.0, &|i| cut.field[i] != plain.field[i]];
            for ((n, hit), discs) in n.iter_mut().zip(hits).zip([&craters, &volcanoes, &volcanoes]) {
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
/// columns step more (34 to 246 did when this was written; before LC-32 none of the age did and at most 19 of the land: the misfit the owner saw).
/// MUTATIONS: the fade as steep as a cliff (`if t <= 0.0` as `if t < 0.9` in `on_the_circle`); `false` for the wrap in `substrate::age`, or for the seam in `substrate::heterogeneity`.
#[test]
fn the_land_fits_at_the_date_line() {
    for seed in [12345, 810_621, 2718, 60606, 5150, 777] {
        let w = generate_terrain(&world(seed, 40_075.0, true));
        let s = steps(&w.field);
        let most = |r: std::ops::Range<usize>| s[r].iter().copied().fold(0.0, f64::max);
        // The last eighth is where the noise fades into itself: no column there may be the steepest of the planet.
        assert!(most(224..GW - 1) <= most(0..224), "seed {seed}: a cliff inside the fade, {} against {}", most(224..GW - 1), most(0..224));
        let n = (steeper(&w.field), steeper(&w.age_field));
        assert!(n.0 >= 30 && n.1 >= 30, "seed {seed}: {n:?} columns step more");
    }
}

/// Protects: the roughness of the land on a map marked as a whole world but only 60 km round, where its noise makes 8.3 turns of a
/// five-turn pattern. The crust's own noise is off, so nothing else can show. MUTATION: `seam: false` in `substrate::height_params`.
#[test]
fn a_tiny_planet_fits_too() {
    let mut p = world(4242, 60.0, true);
    p.tect.hetero = 0.0;
    // Under 20 with the noise cut at the line.
    let n = steeper(&generate_terrain(&p).field);
    assert!(n >= 30, "{n} columns step more");
}

/// Protects: a caldera re-cut at the date line is re-cut on both sides: some row changes in the first and in the last column.
/// MUTATION: `false` for the wrap in `reprofile_calderas`' call.
#[test]
fn a_caldera_over_the_line_is_cut_on_both_sides() {
    let mut recut = 0;
    for seed in 0..20 {
        let made = |caldera: bool| {
            let mut p = world(seed, 800.0, true);
            (p.volc.count, p.geology_model, p.volc.edifice_model, p.volc.morphometry, p.volc.kind_caldera) = (40, true, true, true, caldera);
            generate_terrain(&p)
        };
        let (cut, plain) = (made(true), made(false));
        let differ = |i: usize| cut.field[i] != plain.field[i];
        recut += (0..GH).filter(|y| differ(y * GW) && differ(y * GW + GW - 1)).count();
    }
    assert!(recut > 0, "no row was re-cut on both sides");
}

/// Protects: the rock of an arc volcano over the line: its core is andesite on the far side as on the near one. MUTATION: `inp.world` as
/// `false` in the core's distance in `build_geology`.
#[test]
fn an_arc_volcanos_core_is_one_rock_over_the_line() {
    use cartalith_terrain::geology::Rock;
    use cartalith_terrain::{volcano_attr::owner_of, VolcanicSetting};
    let mut core = [[0usize; 2]; 2];
    for seed in 0..48 {
        let mut p = world(seed, 800.0, true);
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

/// Protects: an imported whole planet's crust age and volcanic arcs cross the line, and an imported region's do not.
/// MUTATIONS: `world` in `infer_tectonics` as `false` or as `true`, for the age or for the arcs.
#[test]
fn an_imported_planet_fits_and_a_region_does_not() {
    let mut told = (false, false);
    for seed in [12345, 2718, 60606, 5150] {
        let made = |planet: bool| {
            let p = world(seed, 40_075.0, planet);
            cartalith_engine::import::infer_tectonics(generate_terrain(&p).field.to_vec(), &p)
        };
        let (planet, region) = (made(true), made(false));
        assert!(steeper(&planet.age_field) >= 15, "seed {seed}: age");
        // An arc stands beside the line on two of the four.
        if [2718, 60606].contains(&seed) {
            assert!(steeper(&planet.volcanic_field) >= 30, "seed {seed}: arcs");
        }
        // A region's two edges are not neighbours: both are the passes' own answers with the edge closed, and not those with it open.
        let age = |wrap| cartalith_terrain::build_age_field(GW, GH, &region.boundary_mask, wrap);
        let arcs = |wrap| cartalith_terrain::infer::stamp_volcanic_arcs(&region.boundary_type, GW, GH, None, wrap);
        assert!(region.age_field[..] == age(false)[..] && region.volcanic_field[..] == arcs(false)[..], "seed {seed}: a region goes round");
        told = (told.0 | (age(true) != age(false)), told.1 | (arcs(true) != arcs(false)));
    }
    assert_eq!(told, (true, true), "going round changes no region here: the fixture proves nothing");
}

/// Protects: a river valley at the date line has both its sides on planets of fine cells (0.4 km). MUTATION: the second `world` as `false` in `river_carve`.
#[test]
fn a_valley_leaves_no_cliff_at_the_line() {
    for seed in 0..12 {
        let mut p = world(seed, 100.0, true);
        p.carve_rivers = true;
        // 17 to 240 columns step more. With the valley cut off at the edge none does on seven to eight of the twelve.
        let n = steeper(&generate_terrain(&p).field);
        assert!(n >= 10, "seed {seed}: {n} columns step more than the line");
    }
}

/// Protects: a planet turned after it was made keeps the volcanoes that stand over its old date line, and each still owns all its marked
/// ground, now in the middle of the map. (A world made before LC-32, whose edge cut them off:
/// `seam_tests`.) MUTATION: `stands_over_the_line` left out of `turn_world`'s `whole`.
#[test]
fn a_turned_planet_keeps_its_volcanoes_whole() {
    use cartalith_terrain::volcano_attr::stands_over_the_line;
    let mut kept = 0;
    for seed in 0..16 {
        let mut p = world(seed, 800.0, true);
        (p.volc.count, p.geology_model, p.volc.edifice_model, p.volc.morphometry) = (40, true, true, true);
        let mut w = generate_terrain(&p);
        let table = w.volcanoes.clone().expect("forty volcanoes");
        let over: Vec<_> = table.iter().filter(|e| stands_over_the_line(e, &w.volcanic_field, GW)).collect();
        cartalith_engine::center::turn_world(&mut w, GW, GH, 128);
        let turned = w.volcanoes.clone().expect("most volcanoes stand clear of the line");
        assert!(over.iter().all(|e| turned.iter().any(|q| (q.cx, q.cy, q.r) == ((e.cx - 128.0).rem_euclid(GW as f64), e.cy, e.r))), "seed {seed}: a volcano was lost");
        // The table after the turn holds nothing the old edge cut through but those.
        let clear = |e: &&cartalith_terrain::PlacedEdifice| e.cx - e.r >= 0.0 && e.cx + e.r <= GW as f64 - 1.0;
        assert_eq!(turned.len(), table.iter().filter(clear).count() + over.len(), "seed {seed}");
        kept += over.len();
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
            let mut p = world(seed, 100.0, true);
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
    println!("{far} crater cells dried on the far side");
    assert!(far > 0, "no crater cell on the far side was dried");
}

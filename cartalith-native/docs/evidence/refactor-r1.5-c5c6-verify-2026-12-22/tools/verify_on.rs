//! Independent check of C-5 and C-6b, part two: the rules' values for `rules.py`, where an old supervolcano loses its lake, and ten worlds with the
//! switches off, one on, the other on, both on.
#[path = "../../cartalith-godot/src/params.rs"]
#[allow(dead_code)]
mod params;
use cartalith_engine::{generate_terrain, WorldParams, WorldState};
use cartalith_terrain::crater_age::{fresh_depth_m, kept};
use cartalith_terrain::volcano_age::{weathering, weathering_of};
use cartalith_terrain::{EdificeKind as K, PlacedEdifice};

type W = (&'static str, i32, Option<[f64; 5]>, f64, bool);
const EARTH: Option<[f64; 5]> = Some([0.30, 0.50, 0.60, 0.60, 0.20]);
const ARCH: Option<[f64; 5]> = Some([0.15, 0.90, 0.80, 0.30, 0.50]);
const HAWAII: Option<[f64; 5]> = Some([0.05, 0.85, 0.25, 0.85, 1.0]);
const WORLDS: [W; 10] = [
    ("4242c800", 4242, None, 800.0, false), ("4242e800", 4242, EARTH, 800.0, false), ("90210c800", 90210, None, 800.0, false),
    ("5a800", 5, ARCH, 800.0, false), ("8h800", 8, HAWAII, 800.0, false), ("606e1600", 606, EARTH, 1600.0, false), ("1777c3200", 1777, None, 3200.0, false),
    ("4242eP", 4242, EARTH, 40075.0, true), ("9001cP", 9001, None, 40075.0, true), ("77hP", 77, HAWAII, 40075.0, true),
];

fn world(w: &W, c5: bool, c6: bool) -> WorldParams {
    let mut p = params::defaults();
    (p.gw, p.gh, p.world, p.map_width_km, p.sea_level, p.use_gpu, p.tect.seed) = (2048, if w.4 { 1024 } else { 1311 }, w.4, w.3, 0.42, false, w.1);
    if let Some(k) = w.2 {
        p.world_structure = cartalith_engine::WorldStructureParams { enabled: true, continentality: k[0], fragmentation: k[1], tectonic_energy: k[2], ocean_depth: k[3], hotspot_density: k[4] };
        cartalith_engine::apply_world_structure_derivation(&mut p);
    }
    (p.volc.age_weathering, p.crater.own_age) = (c5, c6);
    cartalith_engine::resolve_peak(&mut p);
    p
}

#[test]
#[ignore = "a measurement"]
fn v_rules() {
    for d in [1.0, 1.3, 1.9, 2.0, 2.3, 2.83, 3.2, 3.7, 4.0, 10.0, 60.0, 300.0] {
        println!("H|{d}|{}", fresh_depth_m(d));
        for t in [0.0, 0.005, 0.01, 0.1, 0.5, 3.0, 30.0, 100.0] {
            for b in [0.0, 0.1, 0.3, 0.5, 0.9, 1.0] {
                for s in [0.0, 0.25, 0.5, 1.0] {
                    let k = kept(d, t, b, s, 0.15);
                    println!("C|{d}|{t}|{b}|{s}|{}|{}|{}", k.bowl, k.rim, k.shock);
                }
            }
        }
    }
    for (n, k, c) in [("cinder", K::Cinder, true), ("strato", K::Strato, false), ("caldera", K::Strato, true), ("shield", K::Shield, true), ("dome", K::Dome, false), ("maar", K::Maar, false), ("super", K::Supervolcano, true)] {
        for y in [10.0, 5.0e3, 9999.0, 1.0e4, 5.5e4, 1.0e5, 5.0e5, 6.31e5, 1.2e6, 3.0e6] {
            let w = weathering(k, c, y);
            println!("V|{n}|{y}|{}|{}|{}", w.height, w.crater, w.gully);
        }
    }
    let e = PlacedEdifice { setting: cartalith_terrain::VolcanicSetting::Arc, cx: 0.0, cy: 0.0, r: 9.0, h: 0.3, kind: Some(K::Shield), age: 0.99, years: None, crater: None, rift_bearing: None };
    println!("UNKNOWN|{:?}", weathering_of(&e));
}

/// Where a supervolcano's lake goes, by age and by the ground's own fall across the map.
#[test]
#[ignore = "a measurement"]
fn v_lake() {
    use cartalith_terrain::volcano_kinds::{stamp_supervolcano, SuperSite};
    const N: usize = 200;
    const MPU: f64 = 4000.0 / 0.58;
    for tilt in [0.25, 0.75, 1.5, 3.0, 6.0] {
        let lake = |years: Option<f64>| {
            let s = SuperSite { cx: 100.0, cy: 100.0, a: 40.0, b: 21.2, angle: 0.0, by_rule: true, parent: None };
            let ground: Vec<f32> = (0..N * N).map(|i| (0.6 + tilt * (i % N) as f64 / MPU) as f32).collect();
            let mut f = ground.clone();
            let mut v = vec![0f32; N * N];
            stamp_supervolcano(&mut f, &mut v, N, N, &s, MPU, 2.0, false, years);
            let deep = (0..N * N).map(|i| (ground[i] as f64 - f[i] as f64) * MPU).fold(0.0, f64::max);
            let n = cartalith_civ::build_water_bodies(&f, N, N, 0.42, false, None).classification.iter().filter(|&&c| c == 2).count();
            (n, deep)
        };
        let (b, bd) = lake(None);
        print!("LAKE|tilt {tilt} m a cell|age-blind {b} ({bd:.0} m)");
        for k in 0..=27 {
            let y = 6.31e5 + k as f64 * 1.0e5;
            let (n, d) = lake(Some(y));
            print!("|{:.2}:{n}({d:.0})", y / 1e6);
        }
        println!();
    }
}

include!("C:/cw/c5c6v/b8.rs");

struct M { nan: usize, land: f64, ocean_path: usize, path: usize, small: usize, lakes: usize, lake_cells: usize, no_basin: usize, top: f64, low: f64 }

fn measure(ws: &WorldState, p: &WorldParams) -> M {
    let n = p.gw * p.gh;
    let nan = [&ws.field[..], &ws.volcanic_field, &ws.impact_field, &ws.temperature, &ws.rainfall, &ws.flow_discharge, &ws.resistance_field, &ws.age_field, &ws.stress_field]
        .iter().map(|v| v.iter().filter(|x| !x.is_finite()).count()).sum::<usize>()
        + ws.river_floor.iter().flatten().filter(|x| x.is_nan()).count() + usize::from(!ws.sea_level.is_finite());
    let wb = cartalith_civ::build_water_bodies(&ws.field, p.gw, p.gh, ws.sea_level, p.world, Some(&ws.rainfall));
    let (ocean_path, _, small, path, lakes) = b8(ws, &wb.classification, p.gw, p.gh, p.map_width_km);
    let lake_cells = wb.classification.iter().filter(|&&c| c == 2).count();
    let no_basin = (0..n).filter(|&i| wb.classification[i] == 2 && wb.fill_level[i] <= ws.field[i]).count();
    let land = ws.field.iter().filter(|&&h| h as f64 >= ws.sea_level).count() as f64 / n as f64;
    let m = p.peak_m / (1.0 - ws.sea_level);
    let (lo, hi) = ws.field.iter().fold((f32::MAX, f32::MIN), |a, &h| (a.0.min(h), a.1.max(h)));
    M { nan, land, ocean_path, path, small, lakes, lake_cells, no_basin, top: (hi as f64 - ws.sea_level) * m, low: (lo as f64 - ws.sea_level) * m }
}

fn craters(p: &WorldParams) -> Vec<cartalith_terrain::PlacedCrater> {
    let (seed, d_min) = (p.tect.seed as u32, cartalith_terrain::crater_min_diameter_km(p.map_width_km, p.gw));
    let area = p.map_width_km * p.map_width_km * p.gh as f64 / p.gw as f64;
    let n = cartalith_terrain::auto_crater_count(seed, p.crater.count, area, d_min, p.crater.surface_age_myr);
    cartalith_terrain::place_craters(p.gw, p.gh, seed, p.map_width_km, p.planet.g, n, true, d_min)
}

#[test]
#[ignore = "a measurement"]
fn v_both() {
    let only = std::env::var("V_WORLDS").ok();
    for w in WORLDS.iter().filter(|w| only.as_ref().is_none_or(|o| o.split(',').any(|t| w.0 == t))) {
        let p = world(w, true, true);
        let (gw, km) = (p.gw, p.map_width_km / p.gw as f64);
        let arms = [("off", false, false), ("c5", true, false), ("c6", false, true), ("both", true, true)];
        let ws: Vec<WorldState> = arms.iter().map(|a| generate_terrain(&world(w, a.1, a.2))).collect();
        for (a, s) in arms.iter().zip(&ws) {
            let m = measure(s, &p);
            println!("ARM|{}|{}|nan {}|land {:.4}|sea {:.6}|ocean on river {} of {}|small lakes {}|lakes {}|lake cells {}|no basin {}|top {:.0}|low {:.0}", w.0, a.0, m.nan, m.land, s.sea_level, m.ocean_path, m.path, m.small, m.lakes, m.lake_cells, m.no_basin, m.top, m.low);
        }
        println!("SAME|{}|volcanic {}|impact place {}", w.0, ws.iter().all(|s| s.volcanic_field == ws[0].volcanic_field), {
            let m = |s: &WorldState| s.impact_field.iter().map(|&v| v > 0.0).collect::<Vec<_>>();
            ws.iter().all(|s| m(s) == m(&ws[0]))
        });
        // The volcano rule through the engine: the row's height over the switch-off one, for the kinds stamped at S8.
        let t: Vec<&Vec<PlacedEdifice>> = ws.iter().map(|s| &**s.volcanoes.as_ref().expect("table")).collect();
        let prim = |v: &[PlacedEdifice]| v.iter().filter(|e| matches!(e.kind, Some(K::Cinder | K::Strato | K::Shield))).copied().collect::<Vec<_>>();
        let (r0, r5, r6, rb) = (prim(t[0]), prim(t[1]), prim(t[2]), prim(t[3]));
        println!("ROWS|{}|{} {} {} {}|c5 equals both {}|off equals c6 {}|late kinds off {} c5 {} c6 {} both {}", w.0, r0.len(), r5.len(), r6.len(), rb.len(), r5 == rb, r0 == r6,
            t[0].len() - r0.len(), t[1].len() - r5.len(), t[2].len() - r6.len(), t[3].len() - rb.len());
        if r0.len() == r5.len() {
            for (a, b) in r0.iter().zip(&r5) {
                println!("ROW|{}|{:?}|{}|{}|{}|{}|{}", w.0, b.kind.unwrap(), b.crater.is_some(), b.years.unwrap(), a.age, a.h, b.h);
            }
        }
        // Craters on volcanoes in the finished both-on world, against the same world without a crater.
        let mut q = p.clone();
        q.crater.count = 0;
        let bare = generate_terrain(&q);
        assert!(bare.impact_field.iter().all(|&v| v == 0.0));
        let m = p.peak_m / (1.0 - ws[3].sea_level);
        let belt = cartalith_engine::orogen_belt_weight(&p);
        let all = craters(&p);
        let dist = |ax: f64, ay: f64, bx: f64, by: f64| (ax - bx).hypot(ay - by);
        for c in &all {
            let i = c.cy as usize * gw + c.cx as usize;
            let d = 2.0 * c.rad_cells * km;
            let k = kept(d, c.age_draw * p.crater.surface_age_myr, belt[i] as f64, p.crater.age, p.passes.diffuse_d);
            let alone = all.iter().filter(|o| dist(o.cx, o.cy, c.cx, c.cy) < 1.3 * o.rad_cells.max(1.5) + 1.0).count() == 1;
            let v = rb.iter().map(|e| (dist(e.cx, e.cy, c.cx, c.cy) / e.r, e)).filter(|v| v.0 < 1.0).min_by(|a, b| a.0.total_cmp(&b.0));
            let ground = (bare.field[i] as f64 - bare.sea_level) * m;
            println!("CR|{}|{:.2}|{:.3}|{:.3}|{}|{:.0}|{:.1}|{:.1}|{:.1}|{}|{:.4}", w.0, d, c.age_draw * p.crater.surface_age_myr, belt[i], alone, ground, (bare.field[i] as f64 - ws[3].field[i] as f64) * m,
                fresh_depth_m(d) * (k.bowl - 0.2 * k.rim), fresh_depth_m(d), v.map_or("-".into(), |(t, e)| format!("{:?} at {t:.2}, {:.0} y", e.kind.unwrap(), e.years.unwrap())), k.bowl);
        }
        // The ground of each volcano struck by a crater, outside the craters, in metres against the world without them.
        for e in rb.iter().filter(|e| all.iter().any(|c| dist(e.cx, e.cy, c.cx, c.cy) < e.r)) {
            let mut v = Vec::new();
            for y in (e.cy - e.r).max(0.0) as usize..=((e.cy + e.r) as usize).min(p.gh - 1) {
                for x in (e.cx - e.r).max(0.0) as usize..=((e.cx + e.r) as usize).min(gw - 1) {
                    if dist(e.cx, e.cy, x as f64, y as f64) <= e.r && all.iter().all(|c| dist(c.cx, c.cy, x as f64, y as f64) > 1.3 * c.rad_cells.max(1.5) + 1.0) {
                        v.push(((ws[3].field[y * gw + x] - bare.field[y * gw + x]) as f64 * m).abs());
                    }
                }
            }
            v.sort_by(f64::total_cmp);
            let q = |f: f64| v.get(((v.len().max(1) - 1) as f64 * f) as usize).copied().unwrap_or(0.0);
            println!("VC|{}|{:?}|{:.0} y|{} cells|median {:.2} m|95% {:.1}|most {:.0}", w.0, e.kind.unwrap(), e.years.unwrap(), v.len(), q(0.5), q(0.95), q(1.0));
        }
    }
}

/// Lakes that one world has and another has not: where, how large, under which volcano; and the two craters deeper than new.
#[test]
#[ignore = "a measurement"]
fn v_follow() {
    let bodies = |c: &[u8], gw: usize| {
        let mut seen = vec![false; c.len()];
        let mut out: Vec<Vec<usize>> = Vec::new();
        for s in 0..c.len() {
            if c[s] != 2 || seen[s] { continue }
            seen[s] = true;
            let mut v = vec![s];
            let mut k = 0;
            while k < v.len() {
                let i = v[k]; k += 1;
                for j in [(i % gw > 0).then(|| i - 1), (i % gw + 1 < gw).then(|| i + 1), i.checked_sub(gw), (i + gw < c.len()).then_some(i + gw)].into_iter().flatten() {
                    if c[j] == 2 && !seen[j] { seen[j] = true; v.push(j); }
                }
            }
            out.push(v);
        }
        out
    };
    for (tag, a, b) in [("8h800", (false, false), (true, false)), ("4242e800", (false, false), (false, true)), ("1777c3200", (false, false), (false, true))] {
        let w = WORLDS.iter().find(|w| w.0 == tag).unwrap();
        let p = world(w, b.0, b.1);
        let (x, y) = (generate_terrain(&world(w, a.0, a.1)), generate_terrain(&p));
        let wb = |s: &WorldState| cartalith_civ::build_water_bodies(&s.field, p.gw, p.gh, s.sea_level, p.world, Some(&s.rainfall));
        let (wx, wy) = (wb(&x), wb(&y));
        let m = p.peak_m / (1.0 - y.sea_level);
        for (dir, here, other, st) in [("GAINED", &wy, &wx, &y), ("LOST", &wx, &wy, &x)] {
            for v in bodies(&here.classification, p.gw) {
                let fresh = v.iter().filter(|&&i| other.classification[i] != 2).count();
                if v.len() < 100 || fresh * 2 < v.len() { continue }
                let (cx, cy) = (v.iter().map(|i| i % p.gw).sum::<usize>() as f64 / v.len() as f64, v.iter().map(|i| i / p.gw).sum::<usize>() as f64 / v.len() as f64);
                let deep = v.iter().map(|&i| (here.fill_level[i] - st.field[i]) as f64 * m).fold(0.0, f64::max);
                let level = (here.fill_level[v[0]] as f64 - st.sea_level) * m;
                let e = st.volcanoes.as_ref().unwrap().iter().map(|e| ((e.cx - cx).hypot(e.cy - cy) / e.r, e)).min_by(|p, q| p.0.total_cmp(&q.0)).unwrap();
                let was: std::collections::BTreeMap<u8, usize> = v.iter().fold(Default::default(), |mut a, &i| { *a.entry(other.classification[i]).or_default() += 1; a });
                println!("BODY|{tag}|{dir}|{} cells at {cx:.0},{cy:.0}|level {level:.0} m, {deep:.0} m deep|other world there {was:?} (0 land, 1 sea, 2 lake)|{:.2} of the radius of a {:?} {:.0} y, crater {:?}, impact {:.2}", v.len(), e.0, e.1.kind.unwrap(), e.1.years.unwrap_or(-1.0), e.1.crater, v.iter().map(|&i| st.impact_field[i]).fold(0.0, f32::max));
            }
        }
    }
    for tag in ["1777c3200", "9001cP"] {
        let w = WORLDS.iter().find(|w| w.0 == tag).unwrap();
        for (what, carve, c6) in [("on", true, true), ("on, no river carve", false, true), ("off", true, false)] {
            let mut p = world(w, c6, c6);
            p.carve_rivers = carve;
            let mut q = p.clone();
            q.crater.count = 0;
            let (s, bare) = (generate_terrain(&p), generate_terrain(&q));
            let belt = cartalith_engine::orogen_belt_weight(&p);
            let m = p.peak_m / (1.0 - s.sea_level);
            let mut n = [0usize; 2];
            for c in craters(&p) {
                let i = c.cy as usize * p.gw + c.cx as usize;
                let d = 2.0 * c.rad_cells * p.map_width_km / p.gw as f64;
                let deep = (bare.field[i] - s.field[i]) as f64 * m;
                if (bare.field[i] as f64) <= bare.sea_level { continue }
                n[0] += 1;
                if deep > fresh_depth_m(d) + 1.0 {
                    n[1] += 1;
                    let river = (-1..=1i64).flat_map(|y| (-1..=1i64).map(move |x| (x, y))).any(|(x, y)| s.river_mask.as_ref().is_some_and(|r| r[(i as i64 + y * p.gw as i64 + x) as usize] != 0));
                    if c6 { println!("DEEP|{tag}|{what}|{d:.2} km, belt {:.2}: {deep:.0} m, new {:.0}; river within a cell {river}", belt[i], fresh_depth_m(d)); }
                }
            }
            println!("DEEP|{tag}|{what}|{} of {} land craters deeper than new", n[1], n[0]);
        }
    }
}

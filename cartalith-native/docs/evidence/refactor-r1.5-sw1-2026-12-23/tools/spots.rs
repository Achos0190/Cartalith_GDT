//! SW-1's picture places (a throw-away test module, wired in with `dq.rs`): for each picture world, today and with the three switches on, the
//! place where a volcano, craters and rivers stand together and the switch-on changed most, and the same for a crater. Prints `SPOT|` lines for
//! `app_tiles.gd` and what the two worlds hold.
use cartalith_engine::{WorldParams, WorldStructureParams};
/// Tag, seed, km, World Structure knobs (`ARCHETYPES`: earth, archipelago; `HAWAII_LIKE` for seed 8).
type W = (&'static str, i32, f64, Option<[f64; 5]>);
const EARTH: [f64; 5] = [0.30, 0.50, 0.60, 0.60, 0.20];
const WORLDS: &[W] = &[
    ("m150", 4242, 150.0, None), ("m400", 1999, 400.0, None), ("m800", 246_371, 800.0, None), ("w3200", 555, 3200.0, Some(EARTH)),
    ("isl8", 8, 800.0, Some([0.05, 0.85, 0.25, 0.85, 1.0])), ("arch24601", 24601, 800.0, Some([0.15, 0.90, 0.80, 0.30, 0.50])), ("planet", 9001, 40_075.0, Some(EARTH)),
];
#[test]
#[ignore]
fn spots() {
    for &(tag, seed, km, arche) in WORLDS {
        let (gw, wrap) = (2048usize, km >= 40_075.0);
        let make = |on: bool| {
            let mut p: WorldParams = crate::with_call_args(crate::params::defaults(), seed, km, gw, crate::reference_grid_h(gw, wrap));
            (p.world, p.use_gpu) = (wrap, false);
            if let Some([a, b, c, d, e]) = arche {
                p.world_structure = WorldStructureParams { enabled: true, continentality: a, fragmentation: b, tectonic_energy: c, ocean_depth: d, hotspot_density: e };
                cartalith_engine::apply_world_structure_derivation(&mut p);
            }
            (p.causal_tail, p.crater.own_age, p.volc.age_weathering) = (on, on, on);
            cartalith_engine::resolve_peak(&mut p);
            (cartalith_engine::generate_terrain(&p), p)
        };
        let ((a, _), (b, p)) = (make(false), make(true));
        let (w, h, u) = (p.gw, p.gh, p.peak_m / (1.0 - b.sea_level));
        let vs = b.volcanoes.as_ref().map_or(vec![], |v| v.to_vec());
        let d_min = cartalith_terrain::crater_min_diameter_km(km, w);
        let n = cartalith_terrain::auto_crater_count(p.tect.seed as u32, p.crater.count, km * km * h as f64 / w as f64, d_min, p.crater.surface_age_myr);
        let cs = cartalith_terrain::place_craters(w, h, p.tect.seed as u32, km, p.planet.g, n, true, d_min);
        let chan = &b.channels.as_ref().unwrap().chan;
        let land = |x: f64, y: f64| x >= 0.0 && y >= 0.0 && (x as usize) < w && (y as usize) < h && f64::from(b.field[y as usize * w + x as usize]) > b.sea_level;
        // In the 16-times frame (128 x 98 cells): volcanoes and craters big enough to see, river cells, metres moved.
        let score = |cx: f64, cy: f64| {
            let near = |x: f64, y: f64| (x - cx).abs() < 58.0 && (y - cy).abs() < 44.0 && land(x, y);
            let v = vs.iter().filter(|e| e.r >= 3.0 && e.years.is_some_and(|y| y > 1.0e4) && near(e.cx, e.cy)).count();
            let c = cs.iter().filter(|c| c.rad_cells >= 3.0 && near(c.cx, c.cy)).count();
            let (mut r, mut dh, mut m) = (0usize, 0f64, 0usize);
            for y in (cy as i64 - 48).max(0)..(cy as i64 + 48).min(h as i64) { for x in (cx as i64 - 63).max(0)..(cx as i64 + 63).min(w as i64) {
                let i = y as usize * w + x as usize;
                r += usize::from(chan[i] != 0);
                if f64::from(b.field[i]) > b.sea_level { m += 1; dh += (f64::from(a.field[i]) - f64::from(b.field[i])).abs() * u; }
            } }
            (v.min(3) as f64 * 3.0 + c.min(3) as f64 * 3.0 + (r as f64 / 100.0).min(4.0) + (dh / m.max(1) as f64 / 25.0).min(4.0) + m as f64 / 4000.0, v, c, r, dh / m.max(1) as f64)
        };
        let best = |pts: Vec<(f64, f64)>, not: Option<(f64, f64)>| pts.into_iter().filter(|&(x, y)| land(x, y) && not.is_none_or(|n| (n.0 - x).abs() > 128.0 || (n.1 - y).abs() > 98.0))
            .map(|(x, y)| (score(x, y), x, y)).max_by(|a, b| a.0 .0.total_cmp(&b.0 .0));
        let one = best(vs.iter().filter(|e| e.r >= 3.0).map(|e| (e.cx, e.cy)).collect(), None);
        let two = best(cs.iter().filter(|c| c.rad_cells >= 3.0).map(|c| (c.cx, c.cy)).collect(), one.as_ref().map(|o| (o.1, o.2)));
        for (what, s) in [("volcano", &one), ("crater", &two)] {
            if let Some((s, x, y)) = s { println!("SPOT|{tag}|{what}|{},{}|volcanoes {} craters {} river cells {} land moved {:.0} m on average", *x as i64, *y as i64, s.1, s.2, s.3, s.4); }
        }
        let landcells = |ws: &cartalith_engine::WorldState| ws.field.iter().filter(|&&v| f64::from(v) > ws.sea_level).count();
        println!("SPOT|{tag}|world|land cells {} to {}|volcanoes {} (of 10 000 years and more {})|craters {} (on land {})", landcells(&a), landcells(&b), vs.len(), vs.iter().filter(|e| e.years.is_some_and(|y| y >= 1.0e4)).count(), cs.len(), cs.iter().filter(|c| land(c.cx, c.cy)).count());
    }
}

/// Seeds for `port_candidates_move_onto_the_shore`: placed towns the shore nudge moves, and harbours with and without it, today and switched on.
#[test]
#[ignore]
fn port_seeds() {
    for seed in [12345, 314159, 1, 5, 9, 31337, 2, 3, 6, 7, 11, 404, 707, 24601, 4242] {
        for on in [true, false] {
            let mut p = crate::params::defaults();
            (p.gw, p.gh, p.tect.seed, p.use_gpu) = (256, 192, seed, false);
            (p.causal_tail, p.crater.own_age, p.volc.age_weathering) = (on, on, on);
            let ws = cartalith_engine::generate_terrain(&p);
            let (o, w) = crate::coarse_ocean_wind_fields(&ws.field, p.gw, p.gh, p.world, ws.sea_level, &p);
            let civ = |shore: bool| {
                let mut q = p.clone();
                q.civ.port_shore = shore;
                crate::compute_civilisation(&ws, q.gw, q.gh, q.world, q.map_width_km, q.river_density, &q.civ, &[], None, (&o, &w), None, q.lake_balance, q.lake_inflow_fill)
            };
            let (a, b) = (civ(true), civ(false));
            let placed = |c: &crate::CivData| c.settlements.iter().filter(|s| !c.village_tids.contains(&s.tid)).map(|s| (s.placement.x, s.placement.y)).collect::<Vec<_>>();
            let ports = |c: &crate::CivData| c.settlements.iter().filter(|s| s.placement.coastal).count();
            let (pa, pb) = (placed(&a), placed(&b));
            println!("PORT|{seed}|{}|placed {} / {}|moved {}|harbours {} with the nudge, {} without", if on { "on" } else { "today" }, pa.len(), pb.len(), pa.iter().zip(&pb).filter(|(x, y)| x != y).count(), ports(&a), ports(&b));
        }
    }
}

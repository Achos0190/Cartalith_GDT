//! C-8 check, point 5: why is the open rock mostly granite? For every land cell that shows granite, which rule of `build_geology` left it
//! bare; how thick the beds are where there are any; how deep the land was cut; by setting. Needs `probe.py` (the land the column was made from).
//! The distances and the blur are worked out again here from the public functions, and the reconstruction is checked against the column.
#[path = "../src/params.rs"]
#[allow(dead_code)]
mod params;
use cartalith_engine::{c8v, generate_terrain, WorldParams, WorldStructureParams};
use cartalith_terrain::{btype, geology::*};
fn app(w: usize, seed: i32, km: f64, belts: bool, planet: bool) -> WorldParams {
    let mut p = params::defaults();
    let gh = (w as f64 * if planet { 0.5 } else { 0.64 }).round() as usize;
    (p.gw, p.gh, p.tect.seed, p.map_width_km, p.use_gpu, p.world) = (w, gh, seed, km, false, planet);
    if belts {
        p.world_structure = WorldStructureParams { enabled: true, continentality: 0.30, fragmentation: 0.50, tectonic_energy: 0.60, ocean_depth: 0.60, hotspot_density: 0.20 };
        cartalith_engine::apply_world_structure_derivation(&mut p);
    }
    cartalith_engine::resolve_peak(&mut p);
    p
}
fn pct(v: &mut [f64], q: f64) -> f64 {
    if v.is_empty() { return f64::NAN; }
    v.sort_by(f64::total_cmp);
    v[((v.len() - 1) as f64 * q) as usize]
}
const WHY: [&str; 6] = ["too near a plate margin", "above the wide average", "0 to 30 m below it", "over 30 m below, cover thinner than 20 m", "other", "under a volcanic cap"];
#[test]
#[ignore]
fn rock() {
    let planets = [777, 24601, 5150, 8086];
    let mut worlds: Vec<(String, WorldParams)> = planets.iter().map(|&s| (format!("planet {s}, 2048"), app(2048, s, 40_075.0, true, true))).collect();
    worlds.push(("planet 777, 1024".into(), app(1024, 777, 40_075.0, true, true)));
    worlds.push(("planet 5150, 1024".into(), app(1024, 5150, 40_075.0, true, true)));
    worlds.push(("planet 777, plain settings".into(), app(2048, 777, 40_075.0, false, true)));
    for (s, km, b) in [(555, 3200.0, true), (606, 1600.0, false), (12345, 800.0, false), (7001, 800.0, true), (4242, 150.0, false)] {
        worlds.push((format!("{km} km{} {s}", if b { " belts" } else { "" }), app(2048, s, km, b, false)));
    }
    let short = std::env::var("V8_VARIANTS").is_ok();
    for (name, p) in worlds {
        if short && ["planet 24601, 2048", "planet 8086, 2048", "planet 777, plain settings"].contains(&name.as_str()) { continue; }
        let ws = generate_terrain(&p);
        let pre = c8v::PRE.lock().unwrap().clone();
        let (gw, gh, sea) = (p.gw, p.gh, ws.sea_level);
        let mpu = p.peak_m / (1.0 - sea);
        let km = p.map_width_km / gw as f64;
        let col = ws.geology.column().unwrap();
        let r_exp = m_to_norm(R_EXPOSE_M, sea, p.peak_m) as f32;
        let (dist, near) = labelled_boundary_distance(gw, gh, p.world, &ws.boundary_mask);
        let smooth = cartalith_terrain::gauss_blur(&pre, W_LOW_BLUR * p.tect.blur_r, gw, gh, p.world);
        // On a planet a cell of a high row is a small piece of the sphere: weight by its true area.
        let area = |i: usize| if p.world { (((i / gw) as f64 + 0.5) / gh as f64 * std::f64::consts::PI).sin() } else { 1.0 };
        let land: Vec<usize> = (0..gw * gh).filter(|&i| ws.field[i] as f64 >= sea).collect();
        let total: f64 = land.iter().map(|&i| area(i)).sum();
        let share = |f: &dyn Fn(usize) -> bool| 100.0 * land.iter().filter(|&&i| f(i)).map(|&i| area(i)).sum::<f64>() / total;
        let open: Vec<Rock> = (0..gw * gh).map(|i| col.exposed(i, ws.field[i], r_exp).unwrap()).collect();
        let first: Vec<Rock> = (0..gw * gh).map(|i| col.exposed(i, pre[i], r_exp).unwrap()).collect();
        println!("V8R == {name}: blur_r {:.0} cells of {km:.1} km; no cover within {:.0} km of a margin; the wide average is taken over about {:.0} km; land {} cells", p.tect.blur_r, W_OROGEN * p.tect.blur_r * km, W_LOW_BLUR * p.tect.blur_r * km, land.len());
        if short {
            // What the low rule would cover with the sea counted at sea level in the wide average, and with widths in km instead of cells.
            let kind = |i: usize| if near[i] == u32::MAX { btype::NONE } else { ws.boundary_type[near[i] as usize] };
            let flat: Vec<f32> = pre.iter().map(|&z| z.max(sea as f32)).collect();
            let bare = |smooth: &[f32], clear_cells: f64| {
                share(&|i| open[i] == Rock::Granite && !((kind(i) == btype::COLLISION || dist[i] as f64 > clear_cells) && (smooth[i] as f64 - pre[i] as f64) * mpu > LOW_DEPTH_M))
            };
            let blur = |f: &[f32], cells: f64| cartalith_terrain::gauss_blur(f, cells, gw, gh, p.world);
            let (wide, off) = (W_LOW_BLUR * p.tect.blur_r, W_OROGEN * p.tect.blur_r);
            let flat_wide = blur(&flat, wide);
            println!("V8V == {name}: granite today {:.1} %; the sea counted at sea level in the average {:.1}; and no cover only within 100 km of a margin {:.1}; and the average over 300 km {:.1}; granite within 100 / 300 km of a margin {:.1} / {:.1} (what stays if every interior is covered)",
                share(&|i| open[i] == Rock::Granite), bare(&flat_wide, off), bare(&flat_wide, (100.0 / km).min(off)), bare(&blur(&flat, (300.0 / km).min(wide)), (100.0 / km).min(off)),
                share(&|i| open[i] == Rock::Granite && (dist[i] as f64) * km < 100.0), share(&|i| open[i] == Rock::Granite && (dist[i] as f64) * km < 300.0));
            // Granite on low land close to the sea: how far the sea floor pulls the average down there.
            let coast: Vec<usize> = land.iter().copied().filter(|&i| open[i] == Rock::Granite && (ws.field[i] as f64 - sea) * mpu < 200.0).collect();
            let (mut now, mut then): (Vec<f64>, Vec<f64>) = coast.iter().map(|&i| ((smooth[i] as f64 - sea) * mpu, (flat_wide[i] as f64 - sea) * mpu)).unzip();
            println!("V8V   granite under 200 m high: {:.1} % of the land; the wide average there stands at {:.0} m over the sea (median), with the sea at sea level {:.0} m", share(&|i| open[i] == Rock::Granite && (ws.field[i] as f64 - sea) * mpu < 200.0), pct(&mut now, 0.5), pct(&mut then, 0.5));
            continue;
        }
        println!("V8R   open rock, % of the area: {}", Rock::ALL.iter().map(|&r| format!("{} {:.1}", r.props().name, share(&|i| open[i] == r))).collect::<Vec<_>>().join(", "));
        println!("V8R   granite: {:.1} by area, {:.1} by cells; before any erosion {:.1}", share(&|i| open[i] == Rock::Granite), 100.0 * land.iter().filter(|&&i| open[i] == Rock::Granite).count() as f64 / land.len() as f64, share(&|i| first[i] == Rock::Granite));
        let bare_by_cut = share(&|i| open[i] == Rock::Granite && first[i] != Rock::Granite);
        println!("V8R   granite laid bare by erosion {bare_by_cut:.2}; shale laid bare through its cap {:.1}", share(&|i| open[i] == Rock::Shale && first[i] != Rock::Shale));
        // Which rule left it bare.
        let low = |i: usize| (smooth[i] as f64 - pre[i] as f64) * mpu;
        let kind = |i: usize| if near[i] == u32::MAX { btype::NONE } else { ws.boundary_type[near[i] as usize] };
        let why = |i: usize| -> usize {
            let clear = kind(i) == btype::COLLISION || dist[i] as f64 > W_OROGEN * p.tect.blur_r;
            if col.rock_sub[i] == Rock::Granite as u8 { 5 } else if !clear { 0 } else if low(i) <= 0.0 { 1 } else if low(i) <= LOW_DEPTH_M { 2 } else if col.rock_sub[i] == NO_LAYER { 3 } else { 4 }
        };
        let gran: Vec<usize> = land.iter().copied().filter(|&i| open[i] == Rock::Granite).collect();
        for (k, w) in WHY.iter().enumerate() {
            let here: Vec<usize> = gran.iter().copied().filter(|&i| why(i) == k).collect();
            if here.is_empty() { continue; }
            let mut cut: Vec<f64> = here.iter().map(|&i| (pre[i] as f64 - ws.field[i] as f64) * mpu).collect();
            let mut z: Vec<f64> = here.iter().map(|&i| (ws.field[i] as f64 - sea) * mpu).collect();
            println!("V8R   granite because {w}: {:.1} % of the land; cut since the column was made p10/50/90 {:.0}/{:.0}/{:.0} m; height p50 {:.0} m", 100.0 * here.iter().map(|&i| area(i)).sum::<f64>() / total, pct(&mut cut, 0.1), pct(&mut cut, 0.5), pct(&mut cut, 0.9), pct(&mut z, 0.5));
        }
        // By distance from the nearest margin, in km, and by height: what share of that land is granite.
        let table = |label: &str, val: &dyn Fn(usize) -> f64, cuts: &[f64]| {
            let mut s = Vec::new();
            for w in cuts.windows(2) {
                let all: f64 = land.iter().filter(|&&i| val(i) >= w[0] && val(i) < w[1]).map(|&i| area(i)).sum();
                let g: f64 = gran.iter().filter(|&&i| val(i) >= w[0] && val(i) < w[1]).map(|&i| area(i)).sum();
                if all > 0.0 { s.push(format!("{}-{}: {:.0} % granite of {:.0} % of the land", w[0], w[1], 100.0 * g / all, 100.0 * all / total)); }
            }
            println!("V8R   by {label}: {}", s.join("; "));
        };
        table("km from a margin", &|i| dist[i] as f64 * km, &[0.0, 25.0, 100.0, 300.0, 1000.0, 2000.0, 1e9]);
        table("height, m", &|i| (ws.field[i] as f64 - sea) * mpu, &[0.0, 200.0, 500.0, 1000.0, 2000.0, 1e9]);
        // The cover where the low rule laid it (no belt, no volcano, no rift is told apart by the rule itself).
        let cover: Vec<usize> = land.iter().copied().filter(|&i| col.rock_sub[i] == Rock::Shale as u8 && dist[i] as f64 > W_OROGEN * p.tect.blur_r && low(i) > LOW_DEPTH_M).collect();
        let mut cap: Vec<f64> = cover.iter().map(|&i| (pre[i] as f64 - col.contact[i] as f64) * mpu).collect();
        let mut cut: Vec<f64> = cover.iter().map(|&i| (pre[i] as f64 - ws.field[i] as f64) * mpu).collect();
        println!("V8R   cover in the lows: {:.1} % of the land; cap thickness p10/50/90 {:.0}/{:.0}/{:.0} m; cut {:.0}/{:.0}/{:.0} m", 100.0 * cover.iter().map(|&i| area(i)).sum::<f64>() / total, pct(&mut cap, 0.1), pct(&mut cap, 0.5), pct(&mut cap, 0.9), pct(&mut cut, 0.1), pct(&mut cut, 0.5), pct(&mut cut, 0.9));
        let mut d: Vec<f64> = land.iter().map(|&i| low(i)).collect();
        let mut all: Vec<f64> = land.iter().map(|&i| (pre[i] as f64 - ws.field[i] as f64) * mpu).collect();
        println!("V8R   depth below the wide average, all land, p10/25/50/75/90: {}; cut, all land, p10/50/90/99: {}", [0.1, 0.25, 0.5, 0.75, 0.9].map(|q| format!("{:.0}", pct(&mut d, q))).join("/"), [0.1, 0.5, 0.9, 0.99].map(|q| format!("{:.0}", pct(&mut all, q))).join("/"));
    }
}

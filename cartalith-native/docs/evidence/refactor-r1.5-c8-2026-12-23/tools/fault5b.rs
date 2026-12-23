//! C-8, part 1: why lifting the bed boundary with the rebound (`rebound_lifts_beds`, FR-1's fault 5b) moves single cells by
//! hundreds of metres. Needs the throw-away instrument `fault5b_probe.py` puts into the engine; not part of the build.
#[path = "../src/params.rs"]
#[allow(dead_code)]
mod params;
use cartalith_engine::{c8, generate_terrain, WorldParams, WorldState, WorldStructureParams};
const W: usize = 2048;
fn app(seed: i32, km: f64) -> WorldParams {
    let mut p = params::defaults();
    (p.gw, p.gh, p.tect.seed, p.map_width_km, p.use_gpu) = (W, 1311, seed, km, false);
    p
}
fn ws(mut p: WorldParams) -> WorldParams {
    p.world_structure = WorldStructureParams { enabled: true, continentality: 0.30, fragmentation: 0.50, tectonic_energy: 0.60, ocean_depth: 0.60, hotspot_density: 0.20 };
    cartalith_engine::apply_world_structure_derivation(&mut p);
    cartalith_engine::resolve_peak(&mut p);
    p
}
type Snaps = Vec<(String, Vec<f32>)>;
fn run(p: &WorldParams, nudge: Vec<(usize, f32)>) -> (WorldState, Snaps) {
    *c8::NUDGE.lock().unwrap() = nudge;
    *c8::SNAPS.lock().unwrap() = Some(Vec::new());
    let w = generate_terrain(p);
    (w, c8::SNAPS.lock().unwrap().take().unwrap())
}
struct Diff { moved: usize, over10: usize, over50: usize, median: f64, max: f64, chan: usize, kinds: usize, top: Vec<usize> }
fn diff(a: &WorldState, b: &WorldState, mpu: f64) -> Diff {
    let mut d: Vec<(f64, usize)> = a.field.iter().zip(b.field.iter()).enumerate().map(|(i, (x, y))| ((*x as f64 - *y as f64).abs() * mpu, i)).filter(|x| x.0 > 0.0).collect();
    d.sort_by(|x, y| y.0.total_cmp(&x.0));
    let chan = |w: &WorldState| w.channels.as_ref().unwrap().chan.clone();
    let (ca, cb) = (chan(a), chan(b));
    let v = |w: &WorldState| w.volcanoes.as_deref().map(|v| v.iter().map(|r| format!("{r:?}")).collect::<Vec<_>>()).unwrap_or_default();
    let (va, vb) = (v(a), v(b));
    // The five largest, no two within 8 cells of each other, so that five places are followed, not one.
    let mut top: Vec<usize> = Vec::new();
    for &(_, i) in &d {
        if top.iter().all(|&j| (i % W).abs_diff(j % W).max((i / W).abs_diff(j / W)) > 8) { top.push(i); }
        if top.len() == 5 { break; }
    }
    Diff { moved: d.len(), over10: d.iter().filter(|x| x.0 > 10.0).count(), over50: d.iter().filter(|x| x.0 > 50.0).count(), median: d.get(d.len() / 2).map_or(0.0, |x| x.0), max: d.first().map_or(0.0, |x| x.0), chan: ca.iter().zip(&cb).filter(|(x, y)| x != y).count(),
        kinds: va.iter().filter(|x| !vb.contains(x)).count() + vb.iter().filter(|x| !va.contains(x)).count(), top }
}
fn line(d: &Diff) -> String {
    format!("{} land heights move (median {:.3} m, max {:.1} m; {} by over 10 m, {} by over 50 m), river cells that differ {}, volcano rows that differ {}", d.moved, d.median, d.max, d.over10, d.over50, d.chan, d.kinds)
}
#[test]
#[ignore]
fn fault5b() {
    let mut ice = ws(app(810_621, 800.0));
    (ice.climate.lat_n, ice.climate.lat_s) = (85.0, 65.0);
    for causal in [false, true] {
        for (name, p) in [("bench 800 km", app(12345, 800.0)), ("belts 3200 km", ws(app(12345, 3200.0))), ("ice 800 km", ice.clone())] {
            let p = WorldParams { causal_tail: causal, ..p };
            let name = format!("{name}, {}", if causal { "causal order" } else { "today's order" });
            let (a, sa) = run(&p, vec![]);
            let (b, sb) = run(&WorldParams { rebound_lifts_beds: true, ..p.clone() }, vec![]);
            let mpu = p.peak_m / (1.0 - a.sea_level);
            assert_eq!(sa.len(), sb.len());
            let d = diff(&a, &b, mpu);
            println!("C8 == {name}: lifting the beds: {}", line(&d));
            for ((n, x), (_, y)) in sa.iter().zip(&sb) {
                let m = x.iter().zip(y).filter(|(x, y)| x != y).count();
                let mx = x.iter().zip(y).map(|(x, y)| (*x as f64 - *y as f64).abs() * mpu).fold(0.0, f64::max);
                if m > 0 { println!("C8    after {n}: {m} cells differ, at most {mx:.1} m"); }
            }
            let (cha, chb) = (&a.channels.as_ref().unwrap().chan, &b.channels.as_ref().unwrap().chan);
            for &i in &d.top {
                let (x, y) = (i % W, i / W);
                let mut path = String::new();
                let (mut pa, mut pb) = (f64::NAN, f64::NAN);
                for ((n, sx), (_, sy)) in sa.iter().zip(&sb) {
                    let (ha, hb) = ((sx[i] as f64 - a.sea_level) * mpu, (sy[i] as f64 - a.sea_level) * mpu);
                    if ha != pa || hb != pb { path += &format!(" {n} {ha:.1}/{hb:.1}"); }
                    (pa, pb) = (ha, hb);
                }
                // River cells within 3 cells that only one arm has.
                let (mut only_a, mut only_b, mut both) = (0, 0, 0);
                for yy in y.saturating_sub(3)..(y + 4).min(1311) { for xx in x.saturating_sub(3)..(x + 4).min(W) {
                    match (cha[yy * W + xx] != 0, chb[yy * W + xx] != 0) { (true, true) => both += 1, (true, false) => only_a += 1, (false, true) => only_b += 1, _ => {} }
                } }
                println!("C8    cell {x},{y}: height over the sea, m, today/lifted:{path} | river cells within 3: both {both}, today only {only_a}, lifted only {only_b}");
            }
            // The control: one cell of dry land 1 mm higher after the light erosion, six cells one after the other, spread over the land.
            let land: Vec<usize> = (0..a.field.len()).filter(|&i| a.field[i] as f64 > a.sea_level + 50.0 / mpu).collect();
            let mm = (0.001 / mpu) as f32;
            let mut maxes = Vec::new();
            for k in 0..6 {
                let i = land[land.len() * (2 * k + 1) / 12];
                let (c, _) = run(&p, vec![(i, mm)]);
                let e = diff(&a, &c, mpu);
                maxes.push(e.max);
                println!("C8    control: cell {},{} raised by {:.2} mm: {}", i % W, i / W, ((sa[0].1[i] + mm) as f64 - sa[0].1[i] as f64) * mpu * 1000.0, line(&e));
            }
            // And every 1000th land cell at once, the reach of the lifted beds without their rock.
            let (c, _) = run(&p, land.iter().step_by(1000).map(|&i| (i, mm)).collect());
            println!("C8    control: {} cells raised by 1 mm: {}", land.len().div_ceil(1000), line(&diff(&a, &c, mpu)));
        }
    }
}

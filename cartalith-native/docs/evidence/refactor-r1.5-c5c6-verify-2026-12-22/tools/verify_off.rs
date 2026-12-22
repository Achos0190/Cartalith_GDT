//! Independent check of C-5 and C-6b: digests of finished worlds with the app's own defaults, and every dome's height, so that trees can be compared.
//! Put it in `cartalith-civ/tests/`, build it on each tree, compare the `OFF|` lines.
#[path = "../../cartalith-godot/src/params.rs"]
#[allow(dead_code)]
mod params;
use cartalith_engine::{generate_terrain, WorldParams, WorldState};

/// tag, seed, World Structure sliders, width km, planet, grid width, app defaults (false: the parity defaults).
type W = (&'static str, i32, Option<[f64; 5]>, f64, bool, usize, bool);
const EARTH: Option<[f64; 5]> = Some([0.30, 0.50, 0.60, 0.60, 0.20]);
const ARCH: Option<[f64; 5]> = Some([0.15, 0.90, 0.80, 0.30, 0.50]);
const HAWAII: Option<[f64; 5]> = Some([0.05, 0.85, 0.25, 0.85, 1.0]);
const WORLDS: [W; 20] = [
    ("4242c800", 4242, None, 800.0, false, 1024, true),
    ("246371c800", 246371, None, 800.0, false, 2048, true),
    ("71077345c800", 71077345, None, 800.0, false, 2048, true),
    ("990017e800", 990017, EARTH, 800.0, false, 1024, true),
    ("7e800", 7, EARTH, 800.0, false, 1024, true),
    ("24601a800", 24601, ARCH, 800.0, false, 1024, true),
    ("8h800", 8, HAWAII, 800.0, false, 1024, true),
    ("5150c300", 5150, None, 300.0, false, 1024, true),
    ("606e1600", 606, EARTH, 1600.0, false, 1024, true),
    ("246371c3200", 246371, None, 3200.0, false, 1024, true),
    ("8812a3200", 8812, ARCH, 3200.0, false, 1024, true),
    ("4242eP", 4242, EARTH, 40075.0, true, 1024, true),
    ("810621eP", 810621, EARTH, 40075.0, true, 2048, true),
    ("133cP", 133, None, 40075.0, true, 1024, true),
    ("3003cP", 3003, None, 40075.0, true, 1024, true),
    ("77hP", 77, HAWAII, 40075.0, true, 1024, true),
    ("4242par", 4242, None, 800.0, false, 512, false),
    ("99par", 99, None, 3200.0, false, 512, false),
    ("12345parP", 12345, None, 40075.0, true, 512, false),
    ("1parE", 1, EARTH, 800.0, false, 512, false),
];

fn world(w: &W) -> WorldParams {
    let gh = if w.4 { w.5 / 2 } else { w.5 * 1311 / 2048 };
    let mut p = if w.6 { params::defaults() } else { WorldParams::defaults(w.5, gh, w.1) };
    (p.gw, p.gh, p.world, p.map_width_km, p.sea_level, p.use_gpu, p.tect.seed) = (w.5, gh, w.4, w.3, 0.42, false, w.1);
    if let Some(k) = w.2 {
        p.world_structure = cartalith_engine::WorldStructureParams { enabled: true, continentality: k[0], fragmentation: k[1], tectonic_energy: k[2], ocean_depth: k[3], hotspot_density: k[4] };
        cartalith_engine::apply_world_structure_derivation(&mut p);
    }
    cartalith_engine::resolve_peak(&mut p);
    p
}

fn h(b: impl Iterator<Item = u64>) -> u64 {
    b.fold(0xcbf29ce484222325, |a, v| (a ^ v).wrapping_mul(0x100000001b3))
}
fn hf(v: &[f32]) -> u64 { h(v.iter().map(|x| x.to_bits() as u64)) }
fn hs(s: &str) -> u64 { h(s.bytes().map(u64::from)) }

fn print(tag: &str, ws: &WorldState) {
    let rows = [
        ("sea", ws.sea_level.to_bits()), ("field", hf(&ws.field)), ("age", hf(&ws.age_field)), ("resist", hf(&ws.resistance_field)), ("crust", hf(&ws.crust_field)),
        ("volcanic", hf(&ws.volcanic_field)), ("impact", hf(&ws.impact_field)), ("temp", hf(&ws.temperature)), ("rain", hf(&ws.rainfall)), ("flow", hf(&ws.flow_discharge)),
        ("shear", hf(&ws.shear_field)), ("stress", hf(&ws.stress_field)), ("btype", h(ws.boundary_type.iter().map(|&v| v as u64))),
        ("order", h(ws.stream_order.iter().flatten().map(|&v| v as u64))), ("mask", h(ws.river_mask.iter().flatten().map(|&v| v as u64))),
        ("floor", h(ws.river_floor.iter().flatten().map(|v| v.to_bits() as u64))), ("recv", h(ws.channels.iter().flat_map(|c| c.recv.iter().map(|&v| v as u64)))),
        ("volcanoes", hs(&format!("{:?}", ws.volcanoes))), ("geology", hs(&format!("{:?}", ws.geology))),
    ];
    for (k, v) in rows {
        println!("OFF|{tag}|{k}|{v:016x}");
    }
}

#[test]
#[ignore = "a measurement"]
fn verify_off() {
    for w in WORLDS.iter() {
        let p = world(w);
        let ws = generate_terrain(&p);
        print(w.0, &ws);
        let mpu = p.peak_m / (1.0 - ws.sea_level);
        let domes: Vec<_> = ws.volcanoes.iter().flat_map(|v| v.iter().filter(|e| e.kind == Some(cartalith_terrain::EdificeKind::Dome)).copied()).collect();
        println!("DOMES|{}|{}", w.0, domes.len());
        if domes.is_empty() {
            continue;
        }
        // The dome's height on the ground: against the same world made without domes.
        let mut q = p.clone();
        q.volc.kind_dome = false;
        let bare = generate_terrain(&q);
        for d in &domes {
            let (mut top, mut n) = (0.0f64, 0);
            let (r, gw, gh) = (d.r.ceil() as i64 + 1, p.gw as i64, p.gh as i64);
            for y in (d.cy as i64 - r).max(0)..=(d.cy as i64 + r).min(gh - 1) {
                for x in d.cx as i64 - r..=d.cx as i64 + r {
                    if !p.world && (x < 0 || x >= gw) { continue }
                    let i = (y * gw + x.rem_euclid(gw)) as usize;
                    top = top.max((ws.field[i] as f64 - bare.field[i] as f64) * mpu);
                    n += usize::from(ws.field[i] != bare.field[i]);
                }
            }
            println!("DOME|{}|{:.1},{:.1}|r {:.2} cells|row {:.1} m|ground {:.1} m|{n} cells|{:?} years", w.0, d.cx, d.cy, d.r, d.h * mpu, top, d.years);
        }
    }
}

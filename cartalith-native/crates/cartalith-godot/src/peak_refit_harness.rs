//! Ruling IC item 8 (owner, 2026-11-28): the measurement behind the peak law's re-fit for taller default
//! mountains (`cartalith_engine::derived_peak_m`). An ignored harness that pins nothing.
//!
//! Since Ruling IE (owner, 2026-11-29) it measures that ruling: for each of the FH-R2 seeds plus Ruling GQ's three,
//! at 800, 1 200, 2 400 and 40 075 km (the planet), it generates the app's world (`params::defaults()`, CPU path,
//! 384 cells wide) twice, with `peak_earth` off ("before": Ruling IC item 8's law, cones up to twice the peak) and
//! on ("after": the Earth-summit law, the cone cap and the re-based climate). It prints what a peak moves downstream:
//! the land below 0 C (the snow proxy), the glacier potential the renderer draws (`render::build_glacier_potential`
//! over 0.5), the highest point, its ratio to `peak_m` and the mean and median land elevation in metres, river
//! polylines and cells, lake cells and lakes, settlements, the land's mean temperature and rain; the climate bars'
//! bands (mean temperature of land below 500 m and 1 000 m, frozen share below 1 000 m and above 3 000 m, and the
//! same cells' temperature as the before arm's below-500 / below-1000 m land); and the hypsometry (land share per
//! 1 km band) for `HEIGHT_DISTRIBUTION_SCOPE.md`. Run: `cargo test --release -p cartalith-godot --lib -- --ignored
//! peak_refit_harness --nocapture --test-threads=1` (`PEAK_FRAMES=<dir>` writes the frames).
//! It must never assert a number: it is the reports' input, `docs/evidence/peak-refit-2026-11-28/` (Ruling IC
//! item 8, the GQ-versus-IC arms, since replaced) and `docs/evidence/peak-climate-ie-2026-11-29/`.

use super::fh_r2_baseline::{generate_world_earth, GW, SEEDS};

/// Lakes as 4-connected components of `water_bodies == 2` (wrapping in x on a planet).
fn lake_components(wb: &[u8], gw: usize, gh: usize, world: bool) -> usize {
    let mut seen = vec![false; wb.len()];
    let mut n = 0;
    for s in 0..wb.len() {
        if wb[s] != 2 || seen[s] {
            continue;
        }
        n += 1;
        let mut stack = vec![s];
        seen[s] = true;
        while let Some(i) = stack.pop() {
            let (x, y) = (i % gw, i / gw);
            let mut nb = Vec::with_capacity(4);
            if x > 0 { nb.push(i - 1) } else if world { nb.push(i + gw - 1) }
            if x + 1 < gw { nb.push(i + 1) } else if world { nb.push(i + 1 - gw) }
            if y > 0 { nb.push(i - gw) }
            if y + 1 < gh { nb.push(i + gw) }
            for j in nb {
                if wb[j] == 2 && !seen[j] {
                    seen[j] = true;
                    stack.push(j);
                }
            }
        }
    }
    n
}

#[test]
#[ignore]
fn measure_peak_refit() {
    let seeds: Vec<i32> = SEEDS.iter().copied().chain([483920, 912345, 246371]).collect();
    for &seed in &seeds {
        for width in [800.0, 1200.0, 2400.0, 40075.0] {
            // Ruling IE: "before" is today's app (Ruling IC item 8's law, cones to twice the peak), "after" the
            // Earth-summit law with the cone cap (`peak_earth`). The before arm's per-cell heights are kept so the
            // after arm can also report the SAME cells' temperature (land that was below 500 m / 1 000 m before).
            let mut before_m: Vec<f64> = Vec::new();
            for (arm, earth) in [("before", false), ("after", true)] {
                let (ws, civ, gh, p) = generate_world_earth(seed, width, 6, GW, earth);
                let n = GW * gh;
                let glacier = crate::render::build_glacier_potential(&ws.field, &ws.temperature, Some(&ws.flow_discharge), GW, gh, ws.sea_level, p.passes.glacial_snowline, p.map_width_km / GW as f64, p.world);
                let (mut land, mut cold, mut glac, mut t_sum, mut r_sum, mut top, mut e_sum) = (0usize, 0usize, 0usize, 0f64, 0f64, 0f64, 0f64);
                // [below 500 m, below 1 000 m, above 3 000 m]: (cells, frozen, temperature sum), absolute bands.
                let mut band = [(0usize, 0usize, 0f64); 3];
                // The same cells as the before arm's below-500 / below-1000 m land: (cells, temperature sum).
                let mut same = [(0usize, 0f64); 2];
                let mut metres = vec![f64::NAN; n];
                for i in 0..n {
                    let h = ws.field[i] as f64;
                    if h <= ws.sea_level {
                        continue;
                    }
                    land += 1;
                    let t = ws.temperature[i] as f64;
                    if t < 0.0 { cold += 1 }
                    if glacier.get(i).is_some_and(|&g| g > 0.5) { glac += 1 }
                    t_sum += t;
                    r_sum += ws.rainfall[i] as f64;
                    let m = (h - ws.sea_level) / (1.0 - ws.sea_level) * p.peak_m;
                    metres[i] = m;
                    top = top.max(m);
                    e_sum += m;
                    for (k, inside) in [m < 500.0, m < 1000.0, m > 3000.0].into_iter().enumerate() {
                        if inside {
                            band[k].0 += 1;
                            band[k].1 += (t < 0.0) as usize;
                            band[k].2 += t;
                        }
                    }
                    if let Some(&mb) = before_m.get(i) {
                        for (k, lim) in [500.0, 1000.0].into_iter().enumerate() {
                            if mb < lim {
                                same[k].0 += 1;
                                same[k].1 += t;
                            }
                        }
                    }
                }
                if arm == "before" {
                    for (k, lim) in [500.0, 1000.0].into_iter().enumerate() {
                        same[k] = metres.iter().zip(ws.temperature.iter()).filter(|(m, _)| **m < lim).fold((0, 0.0), |a, (_, &t)| (a.0 + 1, a.1 + t as f64));
                    }
                    before_m = metres.clone();
                }
                let rivers = match (ws.stream_order.as_ref(), ws.channels.as_ref()) {
                    (Some(o), Some(ch)) => cartalith_hydrology::trace_river_polylines(o, &ch.recv, GW, gh, 1).len(),
                    _ => 0,
                };
                let river_cells = ws.river_mask.as_ref().map_or(0, |m| m.iter().filter(|&&v| v != 0).count());
                let lake_cells = civ.water_bodies.iter().filter(|&&v| v == 2).count();
                let lakes = lake_components(&civ.water_bodies, GW, gh, p.world);
                if let Ok(dir) = std::env::var("PEAK_FRAMES") {
                    write_frame(&dir, &format!("{seed}_{width}_{arm}"), &ws, &civ, gh, &p, &glacier);
                }
                let pct = |c: usize| 100.0 * c as f64 / land.max(1) as f64;
                // Hypsometry for `HEIGHT_DISTRIBUTION_SCOPE.md`: land share per 1 km band (the last is 5 km and over)
                // and the median land height.
                let mut land_m: Vec<f64> = metres.iter().copied().filter(|m| !m.is_nan()).collect();
                land_m.sort_by(|a, b| a.total_cmp(b));
                let median = land_m.get(land_m.len() / 2).copied().unwrap_or(0.0);
                let mut hyps = [0usize; 6];
                for &m in &land_m {
                    hyps[((m / 1000.0) as usize).min(5)] += 1;
                }
                let hyps: Vec<String> = hyps.iter().map(|&c| format!("{:.1}", pct(c))).collect();
                let bt = |k: usize| band[k].2 / band[k].0.max(1) as f64;
                let bf = |k: usize| 100.0 * band[k].1 as f64 / band[k].0.max(1) as f64;
                let st = |k: usize| same[k].1 / same[k].0.max(1) as f64;
                println!(
                    "ROW seed {seed} km {width} {arm}: peak {:.0} top {top:.0} ratio {:.3} mean_elev {:.0} | land {:.2}% | T<0 {:.2}% | glacier {:.2}% ({glac} cells) | rivers {rivers} river_cells {river_cells} | lake_cells {lake_cells} lakes {lakes} | settlements {} | T_mean {:.2} C rain_mean {:.4} | T500 {:.2} T1000 {:.2} same500 {:.2} same1000 {:.2} | F1000 {:.2}% F3000 {:.2}% (n500 {} n1000 {} n3000 {}) | median {median:.0} hyps {}",
                    p.peak_m,
                    top / p.peak_m,
                    e_sum / land.max(1) as f64,
                    100.0 * land as f64 / n as f64,
                    pct(cold),
                    pct(glac),
                    civ.settlements.len(),
                    t_sum / land.max(1) as f64,
                    r_sum / land.max(1) as f64,
                    bt(0),
                    bt(1),
                    st(0),
                    st(1),
                    bf(1),
                    bf(2),
                    band[0].0,
                    band[1].0,
                    band[2].0,
                    hyps.join("/"),
                );
            }
        }
    }
}

/// One map frame, 2x: land coloured by height in metres on one fixed ramp (so the same world at a taller peak
/// reads browner and whiter), land below 0 C white, glacier potential over 0.5 pale blue, order-3+ rivers blue,
/// settlements red; a left-to-right hillshade from the normalised field. A look, not a render of the app.
fn write_frame(dir: &str, name: &str, ws: &cartalith_engine::WorldState, civ: &crate::CivData, gh: usize, p: &cartalith_engine::WorldParams, glacier: &[f32]) {
    let gw = GW;
    let m_per_unit = p.peak_m / (1.0 - ws.sea_level).max(1e-6);
    // (metres, rgb) stops: lowland green to upland brown to grey rock at 6 km and over.
    const RAMP: [(f64, [f64; 3]); 5] = [(0.0, [96.0, 150.0, 80.0]), (1000.0, [170.0, 180.0, 100.0]), (2500.0, [160.0, 120.0, 70.0]), (4500.0, [120.0, 95.0, 80.0]), (6500.0, [150.0, 150.0, 150.0])];
    let mut px = vec![0u8; gw * gh * 3];
    let order = ws.stream_order.as_deref();
    for i in 0..gw * gh {
        let (x, y) = (i % gw, i / gw);
        let h = ws.field[i] as f64;
        let c: [f64; 3] = if h <= ws.sea_level {
            [40.0, 60.0, 110.0]
        } else if order.is_some_and(|o| o[i] >= 3) {
            [30.0, 90.0, 230.0]
        } else {
            let m = (h - ws.sea_level) * m_per_unit;
            let mut c = RAMP[RAMP.len() - 1].1;
            for k in 0..RAMP.len() - 1 {
                let ((m0, c0), (m1, c1)) = (RAMP[k], RAMP[k + 1]);
                if m < m1 {
                    let t = ((m - m0) / (m1 - m0)).clamp(0.0, 1.0);
                    c = [c0[0] + (c1[0] - c0[0]) * t, c0[1] + (c1[1] - c0[1]) * t, c0[2] + (c1[2] - c0[2]) * t];
                    break;
                }
            }
            if glacier.get(i).is_some_and(|&g| g > 0.5) {
                c = [170.0, 215.0, 240.0];
            } else if (ws.temperature[i] as f64) < 0.0 {
                c = [245.0, 245.0, 245.0];
            }
            let hl = ws.field[y.saturating_sub(1) * gw + x.saturating_sub(1)] as f64;
            let shade = (0.85 + (h - hl) * 30.0).clamp(0.45, 1.15);
            c.map(|v| v * shade)
        };
        for k in 0..3 {
            px[i * 3 + k] = c[k].clamp(0.0, 255.0) as u8;
        }
    }
    for s in &civ.settlements {
        let (sx, sy) = (s.placement.x, s.placement.y);
        if sx < gw && sy < gh {
            px[(sy * gw + sx) * 3..(sy * gw + sx) * 3 + 3].copy_from_slice(&[220, 30, 30]);
        }
    }
    let (w2, h2) = (gw * 2, gh * 2);
    let mut up = vec![0u8; w2 * h2 * 3];
    for y in 0..h2 {
        for x in 0..w2 {
            let s = ((y / 2) * gw + x / 2) * 3;
            up[(y * w2 + x) * 3..(y * w2 + x) * 3 + 3].copy_from_slice(&px[s..s + 3]);
        }
    }
    std::fs::create_dir_all(dir).expect("frame dir");
    let f = std::fs::File::create(format!("{dir}/{name}.png")).expect("create png");
    let mut enc = png::Encoder::new(std::io::BufWriter::new(f), w2 as u32, h2 as u32);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().unwrap().write_image_data(&up).unwrap();
}

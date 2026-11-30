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

/// Protects: nothing. An `#[ignore]`d measurement with no assertion: for each seed and width it generates the world with
/// the peak law before and after Ruling IE and prints what the peak moves downstream (the module doc lists the columns).
/// A regression shows only as a changed table.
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

/// Protects: ruling IH (owner, 2026-11-29; `HEIGHT_DISTRIBUTION_SCOPE.md` HD-1): the height-distribution arms. The same eight
/// seeds and four extents, the app's world with `hypsometry_earth` off ("before") and on ("after"), everything else
/// the app's (`peak_earth` on). Per world it prints the bars' inputs: median and mean land metres and the land share
/// below 1 km against Earth's (median 420.5 m, `cartalith_terrain::hypsometry::EARTH_MEDIAN_LAND_M`); the cells whose
/// land/sea verdict differs from the before arm; the highest point and the 99.5th percentile; the planet's frozen
/// share; rivers, lakes and settlements; lowland temperatures (absolute bands and the before arm's same cells); and the
/// plateau measure. A plateau cell is before-arm land at or above 3 000 m whose eight neighbours are too (broad high
/// ground), split by the orogen belt weight (`cartalith_engine::orogen_belt_weight`, the weight the remap protects):
/// inside (`w >= 0.5`) and outside (`w < 0.1`). For both, the same cells' mean height before and after, the share still
/// at or above 3 000 m, and (owner, Ruling IH: *"The plateaus should follow the climate simulation"*) their mean
/// temperature, frozen and glacier shares and two commonest biomes before and after. Run: `cargo test --release
/// -p cartalith-godot --lib -- --ignored measure_height_distribution --nocapture --test-threads=1`
/// (`PEAK_FRAMES=<dir>` writes frames). Asserts nothing: the input of
/// `docs/evidence/height-distribution-ih-2026-11-29/`.
#[test]
#[ignore]
fn measure_height_distribution() {
    use super::fh_r2_baseline::generate_world_hyps;
    let seeds: Vec<i32> = SEEDS.iter().copied().chain([483920, 912345, 246371]).collect();
    for &seed in &seeds {
        for width in [800.0, 1200.0, 2400.0, 40075.0] {
            let mut before: Option<(Vec<f64>, Vec<bool>)> = None;
            let mut belt: Vec<f32> = Vec::new();
            for (arm, on) in [("before", false), ("after", true)] {
                let (ws, civ, gh, p) = generate_world_hyps(seed, width, 6, GW, on);
                let n = GW * gh;
                if belt.is_empty() {
                    belt = cartalith_engine::orogen_belt_weight(&p);
                }
                let glacier = crate::render::build_glacier_potential(&ws.field, &ws.temperature, Some(&ws.flow_discharge), GW, gh, ws.sea_level, p.passes.glacial_snowline, p.map_width_km / GW as f64, p.world);
                let is_land: Vec<bool> = (0..n).map(|i| ws.field[i] as f64 > ws.sea_level).collect();
                let metres: Vec<f64> = (0..n).map(|i| if is_land[i] { (ws.field[i] as f64 - ws.sea_level) / (1.0 - ws.sea_level) * p.peak_m } else { f64::NAN }).collect();
                let mut land_m: Vec<f64> = metres.iter().copied().filter(|m| !m.is_nan()).collect();
                land_m.sort_by(|a, b| a.total_cmp(b));
                let nl = land_m.len().max(1) as f64;
                let median = land_m.get(land_m.len() / 2).copied().unwrap_or(0.0);
                let mean = land_m.iter().sum::<f64>() / nl;
                let below1k = 100.0 * land_m.iter().filter(|&&m| m < 1000.0).count() as f64 / nl;
                let top = land_m.last().copied().unwrap_or(0.0);
                // Where the highest point stands: its belt weight and its volcanic weight (an edifice's own).
                let top_i = (0..n).filter(|&i| is_land[i]).max_by(|&a, &b| metres[a].total_cmp(&metres[b])).unwrap_or(0);
                let p995 = land_m.get(((land_m.len() as f64 * 0.995) as usize).min(land_m.len().saturating_sub(1))).copied().unwrap_or(0.0);
                let frozen = 100.0 * (0..n).filter(|&i| is_land[i] && ws.temperature[i] < 0.0).count() as f64 / nl;
                let tmean = |f: &dyn Fn(usize) -> bool| {
                    let c: Vec<f64> = (0..n).filter(|&i| is_land[i] && f(i)).map(|i| ws.temperature[i] as f64).collect();
                    (c.iter().sum::<f64>() / c.len().max(1) as f64, c.len())
                };
                let (t500, n500) = tmean(&|i| metres[i] < 500.0);
                let (t1000, n1000) = tmean(&|i| metres[i] < 1000.0);
                let (bm, bl) = before.clone().unwrap_or_else(|| (metres.clone(), is_land.clone()));
                let (s500, _) = tmean(&|i| bm[i] < 500.0);
                let (s1000, _) = tmean(&|i| bm[i] < 1000.0);
                let mask_diff = (0..n).filter(|&i| bl[i] != is_land[i]).count();
                let mask_lost = (0..n).filter(|&i| bl[i] && !is_land[i]).count();
                // Of those, the ones with no before-arm sea within two cells (inland, not the coast's own fringe).
                let mask_inland = (0..n)
                    .filter(|&i| bl[i] && !is_land[i])
                    .filter(|&i| {
                        let (x, y) = ((i % GW) as i64, (i / GW) as i64);
                        (-2..=2).all(|dy| (-2..=2).all(|dx| {
                            let (xx, yy) = ((x + dx).rem_euclid(GW as i64), (y + dy).clamp(0, gh as i64 - 1));
                            bl[yy as usize * GW + xx as usize]
                        }))
                    })
                    .count();
                let rivers = match (ws.stream_order.as_ref(), ws.channels.as_ref()) {
                    (Some(o), Some(ch)) => cartalith_hydrology::trace_river_polylines(o, &ch.recv, GW, gh, 1).len(),
                    _ => 0,
                };
                let lake_cells = civ.water_bodies.iter().filter(|&&v| v == 2).count();
                let lakes = lake_components(&civ.water_bodies, GW, gh, p.world);
                // Lake cells on ground the before arm had at 1 000 m and over (where the lakes the remap loses stood).
                let lake_hi = (0..n).filter(|&i| civ.water_bodies[i] == 2 && bm[i] >= 1000.0).count();
                // Plateau cells, chosen on the before arm's heights (never by the value under test).
                let broad = |i: usize| {
                    let (x, y) = ((i % GW) as i64, (i / GW) as i64);
                    bm[i] >= 3000.0
                        && (-1..=1).all(|dy| (-1..=1).all(|dx| {
                            let (xx, yy) = (if p.world { (x + dx).rem_euclid(GW as i64) } else { x + dx }, y + dy);
                            xx >= 0 && yy >= 0 && (xx as usize) < GW && (yy as usize) < gh && bm[yy as usize * GW + xx as usize] >= 3000.0
                        }))
                };
                let wb = |i: usize| belt.get(i).copied().unwrap_or(0.0);
                for (tag, inside) in [("in_belt", true), ("off_belt", false)] {
                    let cells: Vec<usize> = (0..n).filter(|&i| broad(i) && if inside { wb(i) >= 0.5 } else { wb(i) < 0.1 }).collect();
                    let c = cells.len().max(1) as f64;
                    let mb = cells.iter().map(|&i| bm[i]).sum::<f64>() / c;
                    let ma = cells.iter().map(|&i| if metres[i].is_nan() { 0.0 } else { metres[i] }).sum::<f64>() / c;
                    let keep = 100.0 * cells.iter().filter(|&&i| metres[i] >= 3000.0).count() as f64 / c;
                    let t = cells.iter().map(|&i| ws.temperature[i] as f64).sum::<f64>() / c;
                    let fr = 100.0 * cells.iter().filter(|&&i| ws.temperature[i] < 0.0).count() as f64 / c;
                    let gl = 100.0 * cells.iter().filter(|&&i| glacier.get(i).is_some_and(|&g| g > 0.5)).count() as f64 / c;
                    // 14 slots: `classify_biome` answers 1..=12 (`BIOME_KEYS[k - 1]`; 0 is the sea), so every
                    // label read one off before 2026-11-29 (tropical rainforest printed as "lake").
                    let mut hist = [0usize; 14];
                    for &i in &cells {
                        hist[cartalith_civ::classify_biome(ws.temperature[i] as f64, ws.rainfall[i] as f64) as usize] += 1;
                    }
                    let mut order: Vec<usize> = (1..13).collect();
                    order.sort_by(|a, b| hist[*b].cmp(&hist[*a]));
                    let biomes: Vec<String> = order.iter().take(2).filter(|&&k| hist[k] > 0).map(|&k| format!("{} {:.0}%", cartalith_civ::BIOME_KEYS[k.saturating_sub(1)], 100.0 * hist[k] as f64 / c)).collect();
                    println!(
                        "PLAT seed {seed} km {width} {arm} {tag}: cells {} mean_before {mb:.0} mean_now {ma:.0} ratio {:.3} still_3km {keep:.1}% | T {t:.2} C frozen {fr:.1}% glacier {gl:.1}% | biome {}",
                        cells.len(),
                        ma / mb.max(1.0),
                        biomes.join(", "),
                    );
                }
                if let Ok(dir) = std::env::var("PEAK_FRAMES") {
                    write_frame(&dir, &format!("hd_{seed}_{width}_{arm}"), &ws, &civ, gh, &p, &glacier);
                }
                println!(
                    "HD seed {seed} km {width} {arm}: peak {:.0} top {top:.0} top_belt {:.2} top_volc {:.2} p995 {p995:.0} | median {median:.0} mean {mean:.0} below1k {below1k:.1}% | mask_diff {mask_diff} lost {mask_lost} inland {mask_inland} land {:.2}% | frozen {frozen:.2}% | rivers {rivers} lake_cells {lake_cells} lake_hi {lake_hi} lakes {lakes} settlements {} | T500 {t500:.2} T1000 {t1000:.2} same500 {s500:.2} same1000 {s1000:.2} (n500 {n500} n1000 {n1000})",
                    p.peak_m,
                    belt.get(top_i).copied().unwrap_or(0.0),
                    ws.volcanic_field[top_i],
                    100.0 * land_m.len() as f64 / n as f64,
                    civ.settlements.len(),
                );
                if before.is_none() {
                    before = Some((metres, is_land));
                }
            }
        }
    }
}

/// Protects: ruling II (owner, 2026-11-29): why lake area about halves at 800-2 400 km with `hypsometry_earth` on. For the
/// five usual seeds (483920, 912345, 246371, 83744, 51203) at 800, 1 200 and 2 400 km, the app's world with the switch
/// off and on. Per world it prints the shipped lakes (`CivData::water_bodies`, cells and 4-connected lakes), the same
/// flood without the water balance (`render::water_bodies_floored_balanced` with no balance), and the above-sea
/// pooled cells of the flood (`fill_level - field`) deeper than 1, 1/2, 1/4 and 1/8 of `cartalith_civ::LAKE_DEPTH`
/// (rain gate ignored), which separates "the depressions are gone" from "they are there but shallower than the
/// fixed normalised depth". `lowered` counts lake cells on land the on arm has below 1 000 m and the off arm at
/// 1 000 m or over (the land the remap lowered), in both arms. Run: `cargo test --release -p cartalith-godot --lib
/// -- --ignored measure_lowland_lakes --nocapture --test-threads=1`. Asserts nothing: the input of
/// `docs/evidence/lowland-lakes-ii-2026-11-29/`.
#[test]
#[ignore]
fn measure_lowland_lakes() {
    use super::fh_r2_baseline::generate_world_hyps_ii;
    for seed in [483920, 912345, 246371, 83744, 51203] {
        for width in [800.0, 1200.0, 2400.0] {
            let arms: Vec<_> = [(false, false), (true, false), (true, true)].iter().map(|&(on, ii)| generate_world_hyps_ii(seed, width, 6, GW, on, ii)).collect();
            let gh = arms[0].2;
            let n = GW * gh;
            let metres = |a: usize| -> Vec<f64> {
                let (ws, _, _, p) = &arms[a];
                (0..n).map(|i| (ws.field[i] as f64 - ws.sea_level) / (1.0 - ws.sea_level) * p.peak_m).collect()
            };
            let (m_off, m_on, m_ii) = (metres(0), metres(1), metres(2));
            let lowered: Vec<bool> = (0..n).map(|i| m_off[i] >= 1000.0 && m_on[i] > 0.0 && m_on[i] < 1000.0).collect();
            // The belt skirt (Ruling II item 2): land cells the remap protects in part (belt weight 0.02-0.5,
            // `hypsometry::PROTECT_FULL_AT`), their steepest drop to a 4-neighbour in m/km, median and 95th
            // percentile, per arm on the same cells. And the plateau bar (Ruling IH): off-arm land at or above
            // 3 000 m whose eight neighbours are too, inside the belt (weight >= 0.5): its mean height on/off and
            // the share still at or above 3 000 m on the on arm.
            let belt = cartalith_engine::orogen_belt_weight(&arms[0].3);
            let wbelt = |i: usize| belt.get(i).copied().unwrap_or(0.0);
            let cell_km = arms[0].3.map_width_km / GW as f64;
            let world = arms[0].3.world;
            let nb = |i: usize| -> Vec<usize> {
                let (x, y) = ((i % GW) as i64, (i / GW) as i64);
                [(-1i64, 0i64), (1, 0), (0, -1), (0, 1)]
                    .iter()
                    .filter_map(|&(dx, dy)| {
                        let xx = if world { (x + dx).rem_euclid(GW as i64) } else { x + dx };
                        let yy = y + dy;
                        (xx >= 0 && yy >= 0 && (xx as usize) < GW && (yy as usize) < gh).then(|| yy as usize * GW + xx as usize)
                    })
                    .collect()
            };
            let skirt: Vec<usize> = (0..n).filter(|&i| m_off[i] > 0.0 && wbelt(i) > 0.02 && wbelt(i) < 0.5).collect();
            let slope = |m: &[f64]| -> (f64, f64) {
                let mut v: Vec<f64> = skirt.iter().map(|&i| nb(i).iter().map(|&j| (m[j].max(0.0) - m[i].max(0.0)).abs()).fold(0.0, f64::max) / cell_km).collect();
                v.sort_by(f64::total_cmp);
                let q = |f: f64| v.get(((v.len() as f64 - 1.0) * f).round() as usize).copied().unwrap_or(f64::NAN);
                (q(0.5), q(0.95))
            };
            let (s50_off, s95_off) = slope(&m_off);
            let (s50_on, s95_on) = slope(&m_on);
            let (s50_ii, s95_ii) = slope(&m_ii);
            let plat: Vec<usize> = (0..n)
                .filter(|&i| wbelt(i) >= 0.5 && m_off[i] >= 3000.0)
                .filter(|&i| {
                    let (x, y) = ((i % GW) as i64, (i / GW) as i64);
                    (-1..=1).all(|dy| (-1..=1).all(|dx| {
                        let (xx, yy) = (if world { (x + dx).rem_euclid(GW as i64) } else { x + dx }, y + dy);
                        xx >= 0 && yy >= 0 && (xx as usize) < GW && (yy as usize) < gh && m_off[yy as usize * GW + xx as usize] >= 3000.0
                    }))
                })
                .collect();
            let pc = plat.len().max(1) as f64;
            let ratio = |m: &[f64]| plat.iter().map(|&i| m[i]).sum::<f64>() / plat.iter().map(|&i| m_off[i]).sum::<f64>().max(1.0);
            let still = |m: &[f64]| 100.0 * plat.iter().filter(|&&i| m[i] >= 3000.0).count() as f64 / pc;
            let mask_diff = |m: &[f64]| (0..n).filter(|&i| (m[i] > 0.0) != (m_off[i] > 0.0)).count();
            let median = |m: &[f64]| {
                let mut v: Vec<f64> = m.iter().copied().filter(|&x| x > 0.0).collect();
                v.sort_by(f64::total_cmp);
                v.get(v.len() / 2).copied().unwrap_or(f64::NAN)
            };
            println!(
                "SK seed {seed} km {width}: skirt_cells {} slope_m_per_km off p50 {s50_off:.0} p95 {s95_off:.0} ih p50 {s50_on:.0} p95 {s95_on:.0} ii p50 {s50_ii:.0} p95 {s95_ii:.0} | plateau cells {} ratio ih {:.3} ii {:.3} still_3km ih {:.1}% ii {:.1}% | median off {:.0} ih {:.0} ii {:.0} | mask_diff ih {} ii {}",
                skirt.len(),
                plat.len(),
                ratio(&m_on),
                ratio(&m_ii),
                still(&m_on),
                still(&m_ii),
                median(&m_off),
                median(&m_on),
                median(&m_ii),
                mask_diff(&m_on),
                mask_diff(&m_ii),
            );
            for (a, arm) in ["off", "ih", "ii"].iter().enumerate() {
                let (ws, civ, _, p) = &arms[a];
                let sea = ws.sea_level;
                let lake_cells = civ.water_bodies.iter().filter(|&&v| v == 2).count();
                let lakes = lake_components(&civ.water_bodies, GW, gh, p.world);
                let nobal = crate::render::water_bodies_floored_balanced(&ws.field, &ws.rainfall, GW, gh, sea, p.world, None, ws.volcanoes.as_deref().map(|v| v.as_slice()), None);
                let nobal_cells = nobal.classification.iter().filter(|&&v| v == 2).count();
                let fill = &nobal.fill_level;
                let pooled = |d: f64| (0..n).filter(|&i| ws.field[i] as f64 > sea && (fill[i] - ws.field[i]) as f64 > d).count();
                let ld = cartalith_civ::LAKE_DEPTH;
                let low_lake = (0..n).filter(|&i| civ.water_bodies[i] == 2 && lowered[i]).count();
                let low_pool = (0..n).filter(|&i| lowered[i] && (fill[i] - ws.field[i]) as f64 > ld).count();
                let lake_t: Vec<f64> = (0..n).filter(|&i| civ.water_bodies[i] == 2).map(|i| ws.temperature[i] as f64).collect();
                println!(
                    "LL seed {seed} km {width} {arm}: lake_cells {lake_cells} lakes {lakes} | nobal_cells {nobal_cells} | pooled d1 {} d2 {} d4 {} d8 {} (LAKE_DEPTH {:.0} m) | lowered: cells {} pool {low_pool} lake {low_lake} | T_lake {:.2}",
                    pooled(ld),
                    pooled(ld / 2.0),
                    pooled(ld / 4.0),
                    pooled(ld / 8.0),
                    ld * p.peak_m / (1.0 - sea),
                    lowered.iter().filter(|&&b| b).count(),
                    lake_t.iter().sum::<f64>() / lake_t.len().max(1) as f64,
                );
            }
        }
    }
}

/// Protects: ruling IJ (owner, 2026-11-29): the lowland climate under Earth hypsometry, three arms per world -- `off` (no
/// remap, the world the climate base was tuned on), `ii` (Ruling IH's remap with Ruling II's follow-ups, the app before
/// this ruling) and `ij` (the same remap with `hypsometry_climate`, the re-anchored sea-level base). The five usual
/// seeds at 800, 1 200 and 2 400 km and, for disclosure, the planet. The lowland `L` is chosen on an INPUT, never on
/// the value under test: land in both the `off` and `ii` arms that the `ii` arm puts below 1 000 m (the land Earth's
/// curve calls lowland). Per arm, over `L`: mean temperature, its 10th/50th/90th percentile, the frozen share (below
/// 0 C) and mean rain; over all land: the frozen share at and above 2 000 m and 3 000 m (absolute bands, per arm), the
/// same cells' frozen share as the `off` arm's land at and above 3 000 m, and the biome shares
/// (`cartalith_civ::classify_biome`). `FIT` rows print the two measured inputs of
/// `cartalith_engine::climate_base_shift_c`: the `off` arm's mean normalised height over `L` (a share of `peak_m`)
/// and the `ii` arm's mean metres over `L`, with the shift the build applied. Run: `cargo test --release -p
/// cartalith-godot --lib -- --ignored measure_lowland_climate --nocapture --test-threads=1` (`PEAK_FRAMES=<dir>`
/// writes frames). Asserts nothing: the input of `docs/evidence/lowland-climate-ij-2026-11-29/`.
#[test]
#[ignore]
fn measure_lowland_climate() {
    use super::fh_r2_baseline::generate_world_ij;
    let widths: Vec<f64> = std::env::var("IJ_WIDTHS").ok().map_or(vec![800.0, 1200.0, 2400.0, 40075.0], |v| v.split(',').filter_map(|s| s.parse().ok()).collect());
    for seed in [483920, 912345, 246371, 83744, 51203] {
        for &width in &widths {
            let arms: Vec<_> = [(false, false), (true, false), (true, true)].iter().map(|&(h, c)| generate_world_ij(seed, width, 6, GW, h, c)).collect();
            let gh = arms[0].2;
            let n = GW * gh;
            let metres = |a: usize| -> Vec<f64> {
                let (ws, _, _, p) = &arms[a];
                (0..n).map(|i| (ws.field[i] as f64 - ws.sea_level) / (1.0 - ws.sea_level) * p.peak_m).collect()
            };
            let m: Vec<Vec<f64>> = (0..3).map(metres).collect();
            let low: Vec<usize> = (0..n).filter(|&i| m[0][i] > 0.0 && m[1][i] > 0.0 && m[1][i] < 1000.0).collect();
            let hi_off: Vec<usize> = (0..n).filter(|&i| m[0][i] >= 3000.0).collect();
            let lc = low.len().max(1) as f64;
            let p0 = &arms[0].3;
            let share = low.iter().map(|&i| m[0][i] / p0.peak_m).sum::<f64>() / lc;
            let e_low = low.iter().map(|&i| m[1][i]).sum::<f64>() / lc;
            println!(
                "FIT seed {seed} km {width}: peak {:.0} lowland_cells {} share_off {share:.4} mean_m_off {:.0} mean_m_ii {e_low:.0} shift_applied {:.2} C",
                p0.peak_m,
                low.len(),
                share * p0.peak_m,
                cartalith_engine::climate_base_shift_c(&arms[2].3),
            );
            for (a, arm) in ["off", "ii", "ij"].iter().enumerate() {
                let (ws, civ, _, p) = &arms[a];
                let mut t: Vec<f64> = low.iter().map(|&i| ws.temperature[i] as f64).collect();
                let tm = t.iter().sum::<f64>() / lc;
                let fr = 100.0 * t.iter().filter(|&&v| v < 0.0).count() as f64 / lc;
                t.sort_by(f64::total_cmp);
                let q = |f: f64| t.get(((t.len() as f64 - 1.0) * f).round() as usize).copied().unwrap_or(f64::NAN);
                let rain = low.iter().map(|&i| ws.rainfall[i] as f64).sum::<f64>() / lc;
                let band = |lim: f64| {
                    let c: Vec<usize> = (0..n).filter(|&i| m[a][i] >= lim).collect();
                    (100.0 * c.iter().filter(|&&i| ws.temperature[i] < 0.0).count() as f64 / c.len().max(1) as f64, c.len())
                };
                let (f2, n2) = band(2000.0);
                let (f3, n3) = band(3000.0);
                let fh = 100.0 * hi_off.iter().filter(|&&i| ws.temperature[i] < 0.0).count() as f64 / hi_off.len().max(1) as f64;
                let land: Vec<usize> = (0..n).filter(|&i| civ.water_bodies[i] == 0 && m[a][i] > 0.0).collect();
                let mut hist = [0usize; 14];
                for &i in &land {
                    hist[cartalith_civ::classify_biome(ws.temperature[i] as f64, ws.rainfall[i] as f64) as usize] += 1;
                }
                let nl = land.len().max(1) as f64;
                let biomes: Vec<String> = (1..13).map(|k| format!("{} {:.1}", cartalith_civ::BIOME_KEYS[k - 1], 100.0 * hist[k] as f64 / nl)).collect();
                let sea: Vec<f64> = (0..n).filter(|&i| m[a][i] <= 0.0).map(|i| ws.temperature[i] as f64).collect();
                let sea_t = sea.iter().sum::<f64>() / sea.len().max(1) as f64;
                let land_rain = land.iter().map(|&i| ws.rainfall[i] as f64).sum::<f64>() / nl;
                println!(
                    "IJ seed {seed} km {width} {arm}: L T {tm:.2} p10 {:.2} p50 {:.2} p90 {:.2} frozen {fr:.2}% rain {rain:.4} | F2000 {f2:.1}% (n {n2}) F3000 {f3:.1}% (n {n3}) Fsame3000 {fh:.1}% (n {}) | sea_T {sea_t:.2} land_rain {land_rain:.4} | {}",
                    q(0.1),
                    q(0.5),
                    q(0.9),
                    hi_off.len(),
                    biomes.join(", "),
                );
                if let Ok(dir) = std::env::var("PEAK_FRAMES") {
                    let glacier = crate::render::build_glacier_potential(&ws.field, &ws.temperature, Some(&ws.flow_discharge), GW, gh, ws.sea_level, p.passes.glacial_snowline, p.map_width_km / GW as f64, p.world);
                    write_frame(&dir, &format!("ij_{seed}_{width}_{arm}"), ws, civ, gh, p, &glacier);
                }
            }
        }
    }
}

/// Ruling IL (owner, 2026-11-29): the gentler lowland remap against the worlds it sits between. Arms (`IL_ARMS`,
/// `;`-separated, default all four): `off` (no remap), `ii` (Ruling IH + II, the climate base unshifted), `ij` (the same
/// with Ruling IJ's base shift) and `il` (Ruling IL's remap, `hypsometry_il`, base unshifted: the app since this ruling).
/// Five seeds (`IL_SEEDS`) at 800, 1 200, 2 400 km and the planet (`IJ_WIDTHS`), `IL_GW` cells wide (default 384).
/// Per arm (`IL` rows): over the lowland `L` (land the `ii` arm puts below 1 000 m, chosen on an input, as in
/// `measure_lowland_climate`) its mean metres, mean temperature and frozen share; the frozen share at and above
/// 3 000 m and over all land; the sea's mean temperature; the median land height; the plateau bar (`measure_lowland_lakes`'
/// cells); lake cells; and every biome's share of land (`classify_biome` is 1-based: `BIOME_KEYS[k - 1]`). On the planet
/// (`BAND` rows) land below 500 m in the arm's own heights, mean annual temperature per 10-degree band and hemisphere,
/// and the cos-latitude-weighted means of all cells, land and sea, for the Earth comparison. Run: `cargo test --release
/// -p cartalith-godot --lib -- --ignored measure_lowland_remap_il --nocapture --test-threads=1`. Asserts nothing: the
/// input of `docs/evidence/lowland-remap-il-2026-11-29/` (whose candidate sweep ran on a temporary hook, `sweep_hook.txt`).
///
/// Protects: nothing: an `#[ignore]`d measurement that asserts nothing, as the paragraph above says. A regression shows
/// only as a changed table.
#[test]
#[ignore]
fn measure_lowland_remap_il() {
    use super::fh_r2_baseline::generate_world_il;
    let gw: usize = std::env::var("IL_GW").ok().and_then(|v| v.parse().ok()).unwrap_or(GW);
    let widths: Vec<f64> = std::env::var("IJ_WIDTHS").ok().map_or(vec![800.0, 1200.0, 2400.0, 40075.0], |v| v.split(',').filter_map(|s| s.parse().ok()).collect());
    let arms_spec: Vec<String> = std::env::var("IL_ARMS").unwrap_or_else(|_| "off;ii;ij;il".into()).split(';').map(str::to_string).collect();
    let seeds: Vec<i32> = std::env::var("IL_SEEDS").ok().map_or(vec![483920, 912345, 246371, 83744, 51203], |v| v.split(',').filter_map(|s| s.parse().ok()).collect());
    for &seed in &seeds {
        for &width in &widths {
            let mut arms = Vec::new();
            for spec in &arms_spec {
                let (h, c, l) = match spec.as_str() {
                    "off" => (false, false, false),
                    "ii" => (true, false, false),
                    "ij" => (true, true, false),
                    "il" => (true, false, true),
                    other => panic!("unknown arm {other}"),
                };
                let a = generate_world_il(seed, width, 6, gw, h, c, l);
                let sh = cartalith_engine::climate_base_shift_c(&a.3);
                arms.push((spec.clone(), a, sh));
            }
            let gh = arms[0].1.2;
            let n = gw * gh;
            let metres = |a: &(cartalith_engine::WorldState, crate::CivData, usize, cartalith_engine::WorldParams)| -> Vec<f64> {
                (0..n).map(|i| (a.0.field[i] as f64 - a.0.sea_level) / (1.0 - a.0.sea_level) * a.3.peak_m).collect()
            };
            let off_i = arms.iter().position(|a| a.0 == "off").expect("the off arm");
            let ii_i = arms.iter().position(|a| a.0 == "ii").expect("the ii arm");
            let m_off = metres(&arms[off_i].1);
            let m_ii = metres(&arms[ii_i].1);
            let low: Vec<usize> = (0..n).filter(|&i| m_off[i] > 0.0 && m_ii[i] > 0.0 && m_ii[i] < 1000.0).collect();
            let lc = low.len().max(1) as f64;
            let p0 = &arms[off_i].1.3;
            let belt = cartalith_engine::orogen_belt_weight(p0);
            let world = p0.world;
            let plat: Vec<usize> = (0..n)
                .filter(|&i| belt.get(i).copied().unwrap_or(0.0) >= 0.5 && m_off[i] >= 3000.0)
                .filter(|&i| {
                    let (x, y) = ((i % gw) as i64, (i / gw) as i64);
                    (-1..=1).all(|dy| (-1..=1).all(|dx| {
                        let (xx, yy) = (if world { (x + dx).rem_euclid(gw as i64) } else { x + dx }, y + dy);
                        xx >= 0 && yy >= 0 && (xx as usize) < gw && (yy as usize) < gh && m_off[yy as usize * gw + xx as usize] >= 3000.0
                    }))
                })
                .collect();
            let share = low.iter().map(|&i| m_off[i] / p0.peak_m).sum::<f64>() / lc;
            for (spec, a, shift) in &arms {
                let (ws, civ, _, p) = a;
                let m = metres(a);
                let tm = low.iter().map(|&i| ws.temperature[i] as f64).sum::<f64>() / lc;
                let fr = 100.0 * low.iter().filter(|&&i| ws.temperature[i] < 0.0).count() as f64 / lc;
                let mean_m = low.iter().map(|&i| m[i]).sum::<f64>() / lc;
                let c3: Vec<usize> = (0..n).filter(|&i| m[i] >= 3000.0).collect();
                let f3 = 100.0 * c3.iter().filter(|&&i| ws.temperature[i] < 0.0).count() as f64 / c3.len().max(1) as f64;
                let land: Vec<usize> = (0..n).filter(|&i| civ.water_bodies[i] == 0 && m[i] > 0.0).collect();
                let mut hist = [0usize; 14];
                for &i in &land {
                    hist[cartalith_civ::classify_biome(ws.temperature[i] as f64, ws.rainfall[i] as f64) as usize] += 1;
                }
                let nl = land.len().max(1) as f64;
                let frz_land = 100.0 * land.iter().filter(|&&i| ws.temperature[i] < 0.0).count() as f64 / nl;
                let biomes: Vec<String> = (1..13).map(|k| format!("{} {:.2}", cartalith_civ::BIOME_KEYS[k - 1], 100.0 * hist[k] as f64 / nl)).collect();
                let sea: Vec<f64> = (0..n).filter(|&i| m[i] <= 0.0).map(|i| ws.temperature[i] as f64).collect();
                let sea_t = sea.iter().sum::<f64>() / sea.len().max(1) as f64;
                let mut lm: Vec<f64> = m.iter().copied().filter(|&x| x > 0.0).collect();
                lm.sort_by(f64::total_cmp);
                let med = lm.get(lm.len() / 2).copied().unwrap_or(f64::NAN);
                let pr = plat.iter().map(|&i| m[i]).sum::<f64>() / plat.iter().map(|&i| m_off[i]).sum::<f64>().max(1.0);
                let still = 100.0 * plat.iter().filter(|&&i| m[i] >= 3000.0).count() as f64 / plat.len().max(1) as f64;
                let lakes = civ.water_bodies.iter().filter(|&&v| v == 2).count();
                println!(
                    "IL seed {seed} km {width} arm {spec}: peak {:.0} share_off {share:.4} Lmean_m {mean_m:.0} shift {shift:.2} | L_T {tm:.2} L_frozen {fr:.2} | F3000 {f3:.1} (n {}) frozen_land {frz_land:.2} | sea_T {sea_t:.2} | median_m {med:.0} | plat {pr:.3} still {still:.1} (n {}) | lake_cells {lakes} | {}",
                    p.peak_m,
                    c3.len(),
                    plat.len(),
                    biomes.join(", "),
                );
                // The Earth-calibration bands (owner, 2026-11-29: "you don't see the Netherlands sitting year round at
                // 1 degree c"): on the planet, land below 500 m in this arm's own heights, mean annual temperature per
                // 10-degree latitude band and hemisphere (the climate model's own latitude, `lat_at`); and the
                // area-weighted (cos latitude) means of all cells, land and sea.
                if p.world {
                    let lat = |y: usize| cartalith_climate::lat_at(y, gh, true, 90.0, -90.0);
                    let mut bands = Vec::new();
                    for b in 0..9 {
                        for (hemi, sign) in [("N", 1.0), ("S", -1.0)] {
                            let (lo, hi) = (b as f64 * 10.0, b as f64 * 10.0 + 10.0);
                            let c: Vec<usize> = (0..n)
                                .filter(|&i| {
                                    let l = sign * lat(i / gw);
                                    l >= lo && l < hi && m[i] > 0.0 && m[i] < 500.0 && civ.water_bodies[i] == 0
                                })
                                .collect();
                            let t = c.iter().map(|&i| ws.temperature[i] as f64).sum::<f64>() / c.len().max(1) as f64;
                            // A band with no such land prints a dash, never a 0.
                            bands.push(if c.is_empty() { format!("{hemi}{lo:.0} -") } else { format!("{hemi}{lo:.0} {t:.1} ({})", c.len()) });
                        }
                    }
                    let wmean = |f: &dyn Fn(usize) -> bool| {
                        let (mut a, mut w) = (0.0, 0.0);
                        for i in (0..n).filter(|&i| f(i)) {
                            let c = lat(i / gw).to_radians().cos();
                            a += c * ws.temperature[i] as f64;
                            w += c;
                        }
                        a / w.max(1e-9)
                    };
                    println!(
                        "BAND seed {seed} arm {spec}: global {:.2} land {:.2} sea {:.2} | {}",
                        wmean(&|_| true),
                        wmean(&|i| m[i] > 0.0),
                        wmean(&|i| m[i] <= 0.0),
                        bands.join(", "),
                    );
                }
            }
        }
    }
}

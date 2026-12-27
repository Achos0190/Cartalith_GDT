//! IM-0 (owner Ruling IM, 2026-11-29): the measurement behind
//! `RIVER_LEG_CURRENT_SCOPE.md`. **An ignored harness that pins nothing.**
//!
//! What it is for. Ruling IM asks for the river leg's current to come from
//! discharge and slope together, for upstream on a flowing river always to cost
//! something, and for a stretch's distance to be measured along the drawn river.
//! Before any of that is built the scope needs today's numbers, on today's
//! default worlds (`params::defaults()`, Ruling IL's lowland remap on, through
//! [`super::fh_r2_baseline::generate_world`], which resolves the peak as the app
//! does):
//!
//! 1. **The network.** Every navigable channel cell the planner can travel
//!    (`JpWorld::channel_at`'s rule: Strahler order at least
//!    `river_class::NAVIGABLE_ORDER`, land `cart_biome` 1-13, a receiver), each
//!    weighted by its step km to its receiver, binned by order and by discharge
//!    over the river threshold. For each cell it records the condition the
//!    planner gives a party travelling straight down and straight up it today
//!    (`river_class::condition_from_score` of `+-magnitude`, the path
//!    `jp_derive_stages_legs` takes for a channel stage with a known flow
//!    direction), the slope-only condition (`jp_river_condition`, which a
//!    channel stage reads only when it has no flow direction), the bed gradient,
//!    and the current a Manning / hydraulic-geometry model would give
//!    ([`manning_current_ms`], the scope's §3 candidate, every coefficient a
//!    labelled judgement).
//! 2. **The drawn line.** Every traced run's grid length (the sum of its cell
//!    steps, the measure the planner's `channel_km` uses) against the drawn curve
//!    the map draws it with (`river_render_polyline`, then
//!    `river_meander::display_meander` with no widths), and how many of the
//!    planner's navigable cells lie on a drawn run's cell, and within one cell of
//!    one (the planner reads `fresh_river_channels_with`, the map
//!    `ws.stream_order`/`ws.channels`). Section 1 also reads the bed slope over a
//!    reach ([`REACH_KM`]) and says why a step reads level (sea-level clamp,
//!    exactly equal field values, or a rising step).
//! 3. **The offered stretches.** On town-to-town walking routes (the pairs of the
//!    most populous places, as `way_join_census` picks them), the stretches
//!    `river_stretch::jp_river_offers` offers today, with their direction, the
//!    stage conditions it reports, the channel km, and the drawn-line km of the
//!    same span.
//!
//! What it must never do: pin a value, gate a build, or change any product path.
//! Its assertions only guard that the fixture reached the code (a network, a
//! drawn run, a route). Approximations, said where they are made: the drawn ends
//! pinned are each run's last traced cell (the app also pins bridge targets and
//! downhill extensions), and the meander runs with no widths (the app passes the
//! drawn width profile, which only lengthens the wavelength).
//!
//! Run alone, release:
//! `cargo test --release -p cartalith-godot --lib river_leg_current_census -- --ignored --nocapture --test-threads 1`.
//! Env: `IM_SEEDS` (comma list, default the five IL seeds), `IM_GW` (default 384),
//! `IM_KM` (default 800), `IM_ROUTES` (default 10), `IM_REACH_KM` (default [`REACH_KM`]).
//! `measure_current_model_im6` also reads `HT_HULLS=1` (Ruling IP's table), `HT_GRID=1` with `HT_GROUPS` / `HT_CARGOS` (the hull census over
//! party size and cargo, the Ruling IP follow-up), `HT_GRID_V=1` (every offer's ranks), `HT_PAX=0` (plan without `JpPlan::hull_pax_io`)
//! and `KI_READING=1` (Ruling KI's slope reading round carved beds, `JpPlan::river_reading_ki`).

use std::collections::{HashMap, HashSet};

use crate::{infra_tools_bridge, journey_bridge, river_meander, river_render_polyline};
use cartalith_civ::tools::{self, RouteContext, RouteMode};
use cartalith_civ::{JpPlan, JpRiverNet, JpWorld, river_class, river_stretch};

/// The five seeds Ruling IL was measured on (`peak_refit_harness::measure_lowland_remap_il`).
const SEEDS: [i32; 5] = [483920, 912345, 246371, 83744, 51203];

/// Discharge over the river threshold, bin upper edges. `147` is where
/// `river_class::magnitude` saturates (`e^5 - 1`); 2 and 5 sit either side of
/// the 0.25 band edge (`ln(Q/T + 1) / 5 = 0.25` at `Q/T = 2.49`), 20 near 0.60's
/// (`Q/T = 19.1`). Measurement bins, a labelled choice.
const QT_EDGES: [f64; 5] = [2.49, 5.0, 19.1, 147.0, f64::INFINITY];
/// Bed gradient bin upper edges, m/km (8 and 35 are `JP_RIVER_GRAD_MILD` /
/// `_STRONG`; 0 catches the filled flats). Measurement bins.
const GRAD_EDGES: [f64; 7] = [0.0, 0.1, 0.5, 2.0, 8.0, 35.0, f64::INFINITY];

/// The candidate current model of the scope's §3, in m/s: Manning's
/// `v = d^(2/3) S^(1/2) / n` with the depth from downstream hydraulic geometry
/// `d = c Q^f`. Every number is the scope's labelled judgement, here only to
/// show the spread a real model would give on these worlds:
/// `Q` in m3/s = effective catchment (discharge x cell km^2, `get_rivers`'
/// `catchment_km2`) x `Q_PER_KM2`; `c = 0.27`, `f = 0.4` (Leopold and Maddock
/// 1953's `f` ~ 0.4, coefficient chosen so a Rhine-sized 2 200 m3/s gives ~6 m);
/// `n = 0.035` (Chow 1959, natural main channels); `S` the bed gradient floored
/// at `S_MIN` (filled flats read 0, which no flowing river has).
fn manning_current_ms(q_m3s: f64, s: f64) -> f64 {
    /// The depth coefficient: a labelled judgement, chosen so a Rhine-sized 2 200 m3/s gives about 6 m (see the function's doc).
    const C: f64 = 0.27;
    /// The depth exponent: Leopold and Maddock (1953)'s `f`, about 0.4 (see the function's doc).
    const F: f64 = 0.4;
    /// Manning's roughness for a natural main channel: Chow (1959), as the function's doc cites.
    const N: f64 = 0.035;
    let d = C * q_m3s.max(0.0).powf(F);
    d.powf(2.0 / 3.0) * s.max(S_MIN).sqrt() / N
}
/// Runoff per km^2 of effective catchment, m3/s (0.01 = 10 L/s/km^2, about 315
/// mm a year). A labelled judgement for the measurement only.
const Q_PER_KM2: f64 = 0.01;
/// The slope floor, m/m (1e-5 = 0.01 m/km, about the lower Amazon's). A
/// labelled judgement for the measurement only.
const S_MIN: f64 = 1e-5;
/// The reach the scope's slope is read over, km: the bed drop from a cell to
/// the first cell at least this far down its receiver chain (or the chain's
/// end), over the distance walked. A labelled judgement: long enough to span
/// the filled flats a single step reads as 0 (measured here), short enough to
/// stay inside one river's character. `IM_REACH_KM` overrides it (the scope's
/// §2.1 reads 20, 50 and 100 km).
const REACH_KM: f64 = 20.0;

/// km-weighted median and 10th/90th percentiles of `(value, km)` pairs.
fn pct(v: &mut [(f64, f64)]) -> String {
    if v.is_empty() {
        return "-".into();
    }
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    let tot: f64 = v.iter().map(|x| x.1).sum();
    let at = |q: f64| {
        let mut acc = 0.0;
        for x in v.iter() {
            acc += x.1;
            if acc >= q * tot {
                return x.0;
            }
        }
        v[v.len() - 1].0
    };
    format!("p10 {:.2} p50 {:.2} p90 {:.2}", at(0.1), at(0.5), at(0.9))
}

/// Polyline length in cells, x-seam jumps (more than half the width) skipped.
fn poly_len(p: &[(f64, f64)], gw: usize) -> f64 {
    p.windows(2).filter(|w| (w[1].0 - w[0].0).abs() <= gw as f64 / 2.0).map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1)).sum()
}

/// Measurement (Ruling IM, IM-0). Protects: nothing by value; it asserts only
/// that each world has a navigable network, drawn runs and at least one route,
/// so a fixture that measures nothing fails instead of printing zeros.
#[test]
#[ignore = "measurement for RIVER_LEG_CURRENT_SCOPE.md; run alone in release"]
fn measure_river_leg_current() {
    let seeds: Vec<i32> = std::env::var("IM_SEEDS").ok().map_or(SEEDS.to_vec(), |v| v.split(',').filter_map(|s| s.parse().ok()).collect());
    let gw: usize = std::env::var("IM_GW").ok().and_then(|v| v.parse().ok()).unwrap_or(384);
    let km: f64 = std::env::var("IM_KM").ok().and_then(|v| v.parse().ok()).unwrap_or(800.0);
    let n_routes: usize = std::env::var("IM_ROUTES").ok().and_then(|v| v.parse().ok()).unwrap_or(10);
    let reach_km: f64 = std::env::var("IM_REACH_KM").ok().and_then(|v| v.parse().ok()).unwrap_or(REACH_KM);
    for seed in seeds {
        let (ws, civ, gh, p) = super::fh_r2_baseline::generate_world(seed, km, 6, gw);
        let n = gw * gh;
        let cell_km = p.map_width_km / gw as f64;
        let thresh = cartalith_hydrology::river_flow_thresh(gw, gh, gw, p.map_width_km);
        let jw0 = journey_bridge::JourneyWorld::build(
            &ws.field, &civ.water_bodies, &ws.temperature, &ws.rainfall, gw, gh, p.world, ws.sea_level, &civ.ways, &civ.settlements,
        );
        let mut jw = jw0;
        jw.road_cells = cartalith_civ::jp_road_cells(&civ.ways, &[], &civ.road_edges, gw);
        let (ocean, wind) = crate::coarse_ocean_wind_fields(&ws.field, gw, gh, p.world, ws.sea_level, ws.sea_floor_settled, &p);
        let (order, recv) = cartalith_civ::fresh_river_channels_with(
            &ws.field,
            &ws.flow_discharge,
            gw,
            gh,
            ws.sea_level,
            p.world,
            p.river_density,
            p.map_width_km,
            ws.integrated_drainage,
            cartalith_engine::routing_roughness_of(ws.routing_roughness, gw, gh, p.world).as_ref(),
            cartalith_engine::fill_tilt_of(ws.basin_routing),
        );
        let hm = |i: usize| ((ws.field[i] as f64 - ws.sea_level) / (1.0 - ws.sea_level)).max(0.0) * p.peak_m;
        let wrap_dx = |dx: f64| if p.world { let w = gw as f64; let m = dx.rem_euclid(w); if m > w / 2.0 { m - w } else { m } } else { dx };
        let step_km = |a: usize, b: usize| wrap_dx((b % gw) as f64 - (a % gw) as f64).hypot((b / gw) as f64 - (a / gw) as f64) * cell_km;
        let nav = |c: usize| {
            order[c] >= river_class::NAVIGABLE_ORDER && (1..=13).contains(&jw.cart_biome[c]) && recv[c] >= 0 && recv[c] as usize != c
        };

        // ---- 1. the network ------------------------------------------------
        // Per order bin (3, 4, 5, 6+) and per Q/T bin: km by today's downstream
        // condition (the upstream one mirrors it: condition_from_score is
        // symmetric), km by slope-only condition, km by gradient bin.
        let conds = ["Strong Downstream", "Mild Downstream", "Neutral"];
        let slope_conds = ["Strong Downstream", "Mild Downstream", "Neutral", "Mild Upstream", "Strong Upstream"];
        let mut by_order: Vec<[f64; 3]> = vec![[0.0; 3]; 4];
        let mut by_qt: Vec<[f64; 3]> = vec![[0.0; 3]; QT_EDGES.len()];
        let mut slope_km = [0.0f64; 5];
        let mut grad_km = vec![0.0f64; GRAD_EDGES.len()];
        let mut vc_order: Vec<Vec<(f64, f64)>> = vec![Vec::new(); 4];
        let mut grad_order: Vec<Vec<(f64, f64)>> = vec![Vec::new(); 4];
        let mut qt_order: Vec<Vec<(f64, f64)>> = vec![Vec::new(); 4];
        let mut vr_order: Vec<Vec<(f64, f64)>> = vec![Vec::new(); 4];
        let mut rg_order: Vec<Vec<(f64, f64)>> = vec![Vec::new(); 4];
        let mut tot_km = 0.0;
        let mut flat_km = 0.0;
        let mut reach_flat_km = 0.0;
        // Why a step reads flat: both ends at or below the sea level (the
        // planner's metres clamp there, `JpWorld::height_m`), or an exactly
        // equal field value (a filled flat).
        let (mut below_sea_km, mut equal_field_km) = (0.0f64, 0.0f64);
        for c in 0..n {
            if !nav(c) {
                continue;
            }
            let r = recv[c] as usize;
            let k = step_km(c, r);
            if k <= 0.0 {
                continue;
            }
            let drop_m = hm(c) - hm(r);
            let grad = drop_m / k;
            let qt = ws.flow_discharge[c] as f64 / thresh;
            let Some(mag) = river_class::magnitude(ws.flow_discharge[c] as f64, thresh) else { continue };
            let cond = river_class::condition_from_score(mag);
            let ci = conds.iter().position(|&x| x == cond).expect("a downstream score bands to a downstream or neutral condition");
            let oi = ((order[c] - river_class::NAVIGABLE_ORDER) as usize).min(3);
            by_order[oi][ci] += k;
            let qi = QT_EDGES.iter().position(|&e| qt < e).unwrap_or(QT_EDGES.len() - 1);
            by_qt[qi][ci] += k;
            let sc = cartalith_civ::jp_river_condition(k, drop_m.min(0.0).abs(), drop_m.max(0.0));
            slope_km[slope_conds.iter().position(|&x| x == sc).expect("a slope condition")] += k;
            let gi = GRAD_EDGES.iter().position(|&e| grad <= e).unwrap_or(GRAD_EDGES.len() - 1);
            grad_km[gi] += k;
            if grad <= 0.0 {
                flat_km += k;
                if (ws.field[c] as f64) <= ws.sea_level && (ws.field[r] as f64) <= ws.sea_level {
                    below_sea_km += k;
                } else if ws.field[c] == ws.field[r] {
                    equal_field_km += k;
                }
            }
            let q_m3s = ws.flow_discharge[c] as f64 * cell_km * cell_km * Q_PER_KM2;
            vc_order[oi].push((manning_current_ms(q_m3s, grad / 1000.0), k));
            // The reach slope ([`REACH_KM`]) along the receiver chain.
            let (mut cur, mut walked) = (c, 0.0f64);
            while walked < reach_km {
                let nx = recv[cur];
                if nx < 0 || nx as usize == cur {
                    break;
                }
                walked += step_km(cur, nx as usize);
                cur = nx as usize;
            }
            let rgrad = if walked > 0.0 { (hm(c) - hm(cur)) / walked } else { 0.0 };
            if rgrad <= 0.0 {
                reach_flat_km += k;
            }
            vr_order[oi].push((manning_current_ms(q_m3s, rgrad / 1000.0), k));
            rg_order[oi].push((rgrad, k));
            grad_order[oi].push((grad, k));
            qt_order[oi].push((qt, k));
            tot_km += k;
        }
        assert!(tot_km > 0.0, "seed {seed}: no navigable channel");
        println!("\n=== seed {seed} {gw}x{gh} {:.0} km (cell {:.2} km), peak {:.0} m, river threshold {:.2}", p.map_width_km, cell_km, p.peak_m, thresh);
        println!(
            "navigable channel km {:.0}; bed gradient <= 0 (flat) on {:.0} km ({:.1} %); over a {reach_km} km reach <= 0 on {:.0} km ({:.1} %)",
            tot_km,
            flat_km,
            100.0 * flat_km / tot_km,
            reach_flat_km,
            100.0 * reach_flat_km / tot_km
        );
        println!(
            "  of the flat steps: both ends at or below sea level {:.0} km, equal field value {:.0} km, other (rising) {:.0} km",
            below_sea_km,
            equal_field_km,
            flat_km - below_sea_km - equal_field_km
        );
        println!("today, straight downstream (upstream mirrors it), km [Strong | Mild | Neutral] by order:");
        for (oi, row) in by_order.iter().enumerate() {
            let s: f64 = row.iter().sum();
            println!(
                "  order {}{}: {:.0} km  [{:.0} | {:.0} | {:.0}]  neutral {:.1} %  Q/T {}  grad m/km {}  Manning v m/s {}",
                oi as i16 + river_class::NAVIGABLE_ORDER,
                if oi == 3 { "+" } else { "" },
                s,
                row[0],
                row[1],
                row[2],
                if s > 0.0 { 100.0 * row[2] / s } else { 0.0 },
                pct(&mut qt_order[oi]),
                pct(&mut grad_order[oi]),
                pct(&mut vc_order[oi])
            );
        }
        for oi in 0..4 {
            println!(
                "  order {}{} over a {reach_km} km reach: grad m/km {}  Manning v m/s {}",
                oi as i16 + river_class::NAVIGABLE_ORDER,
                if oi == 3 { "+" } else { "" },
                pct(&mut rg_order[oi]),
                pct(&mut vr_order[oi])
            );
        }
        println!("by Q/T bin (upper edges {QT_EDGES:?}), km [Strong | Mild | Neutral]:");
        for (qi, row) in by_qt.iter().enumerate() {
            println!("  Q/T < {:>6}: [{:.0} | {:.0} | {:.0}]", QT_EDGES[qi], row[0], row[1], row[2]);
        }
        println!(
            "slope-only condition (jp_river_condition, the fallback), downstream km: {:?}",
            slope_conds.iter().zip(slope_km.iter()).map(|(c, k)| format!("{c} {k:.0}")).collect::<Vec<_>>()
        );
        println!(
            "bed gradient km by bin (upper edges m/km {:?}): {:?}",
            GRAD_EDGES,
            grad_km.iter().map(|k| format!("{k:.0}")).collect::<Vec<_>>()
        );

        // ---- 2. the drawn line -----------------------------------------------
        let (Some(so), Some(ch)) = (ws.stream_order.as_ref(), ws.channels.as_ref()) else { panic!("seed {seed}: no drawn network") };
        let rivers = cartalith_hydrology::river_entities(
            so,
            &ch.recv,
            &ws.flow_discharge,
            &ws.field,
            gw,
            gh,
            1,
            thresh,
            cartalith_hydrology::river_width_scale_k(p.map_width_km),
            p.world,
        );
        assert!(!rivers.is_empty(), "seed {seed}: no drawn run");
        let cell_of = |q: (f64, f64)| -> usize { (q.1 as usize).min(gh - 1) * gw + (q.0 as usize).min(gw - 1) };
        let ends: HashSet<(i64, i64)> = rivers.iter().filter_map(|r| r.pts.last()).map(|q| (q.0.floor() as i64, q.1.floor() as i64)).collect();
        // Per run: traced points, drawn smooth curve, drawn meandered curve.
        let mut drawn: Vec<(Vec<(f64, f64)>, Vec<(f64, f64)>)> = Vec::new();
        let mut at: HashMap<usize, (usize, usize)> = HashMap::new();
        let mut ratio_order: Vec<[f64; 3]> = vec![[0.0; 3]; 4];
        for (ri, r) in rivers.iter().enumerate() {
            for (k, &q) in r.pts.iter().enumerate() {
                at.entry(cell_of(q)).or_insert((ri, k));
            }
            let pin = |q: (f64, f64)| ends.contains(&(q.0.floor() as i64, q.1.floor() as i64));
            let rp = river_render_polyline(&r.pts, pin);
            let mut rm = rp.clone();
            river_meander::display_meander(&mut rm, &r.pts, &[], pin);
            let oi = ((r.order - river_class::NAVIGABLE_ORDER).max(-1) + 1).min(3) as usize;
            ratio_order[oi][0] += poly_len(&r.pts, gw);
            ratio_order[oi][1] += poly_len(&rp, gw);
            ratio_order[oi][2] += poly_len(&rm, gw);
            drawn.push((rp, rm));
        }
        println!("drawn runs {}: drawn length / grid length by run order [<3 | 3 | 4 | 5+] (smooth, meandered):", rivers.len());
        for (oi, row) in ratio_order.iter().enumerate() {
            if row[0] > 0.0 {
                println!("  bin {oi}: grid {:.0} km  smooth {:.3}  meander {:.3}", row[0] * cell_km, row[1] / row[0], row[2] / row[0]);
            }
        }
        let nav_cells: Vec<usize> = (0..n).filter(|&c| nav(c)).collect();
        let on_drawn = nav_cells.iter().filter(|c| at.contains_key(c)).count();
        // Within one cell (3x3, the tolerance `JpWorld::channel_at` reads route points with).
        let near_drawn = nav_cells
            .iter()
            .filter(|&&c| {
                let (x, y) = ((c % gw) as i64, (c / gw) as i64);
                (-1..=1i64).any(|dy| {
                    (-1..=1i64).any(|dx| {
                        let (xx, yy) = (if p.world { (x + dx).rem_euclid(gw as i64) } else { x + dx }, y + dy);
                        xx >= 0 && yy >= 0 && xx < gw as i64 && yy < gh as i64 && at.contains_key(&(yy as usize * gw + xx as usize))
                    })
                })
            })
            .count();
        println!(
            "planner navigable cells {}: on a drawn run's traced cell {} ({:.1} %), within one cell of one {} ({:.1} %)",
            nav_cells.len(),
            on_drawn,
            100.0 * on_drawn as f64 / nav_cells.len().max(1) as f64,
            near_drawn,
            100.0 * near_drawn as f64 / nav_cells.len().max(1) as f64
        );

        // ---- 3. the offered stretches ----------------------------------------
        let inputs = infra_tools_bridge::RouteInputs::build(&ws, gw, gh, p.world, p.map_width_km, p.river_density, RouteMode::Land, None, p.lake_balance, p.lake_inflow_fill, false);
        let credited = tools::civ_credited_road_edges(&civ.ways, &civ.road_edges);
        let edge_polys = tools::civ_road_edge_polylines(&credited, gw);
        let way_refs = tools::civ_network_way_refs(&civ.ways, &[], &edge_polys);
        let ctx = RouteContext {
            field: &ws.field,
            water_bodies: &inputs.water_bodies,
            biome: inputs.biome.as_deref(),
            river_order: inputs.river_order.as_deref(),
            places: &civ.settlements,
            ways: &way_refs,
            gw,
            gh,
            sea: ws.sea_level,
            world: p.world, wrap_slope: p.world,
            map_width_km: p.map_width_km,
            corridors: inputs.corridors.as_deref(),
            flow: Some(&ws.flow_discharge),
            flow_thresh: thresh,
        };
        let world = JpWorld {
            gw,
            gh,
            world: p.world,
            map_width_km: p.map_width_km,
            sea_level: ws.sea_level,
            peak_m: p.peak_m,
            field: &ws.field,
            cart_biome: &jw.cart_biome,
            cart_terrain: &jw.cart_terrain,
            temp: &ws.temperature,
            rain: &ws.rainfall,
            flow_field: Some(&ws.flow_discharge),
            flow_thresh: thresh,
            water_bodies: Some(&civ.water_bodies),
            territory: Some(&civ.territory),
            places: &jw.places,
            road_cells: &jw.road_cells,
            ocean_field: Some(&ocean),
            wind_field: Some(&wind),
            river_net: Some(JpRiverNet { order: &order, recv: &recv }),
            measure_slope: true,
            dominant_stage_biome: false,
            drawn_rivers: None,
            carve_mask: None,
            drawn_net: None,
        };
        let places: Vec<(f64, f64)> = civ.settlements.iter().map(|t| (t.placement.x as f64, t.placement.y as f64)).collect();
        let mut big: Vec<usize> = (0..civ.settlements.len()).collect();
        big.sort_by(|&a, &b| civ.settlements[b].pop.cmp(&civ.settlements[a].pop).then(a.cmp(&b)));
        big.truncate(16);
        let mut pairs: Vec<(f64, usize, usize)> = Vec::new();
        for (k, &a) in big.iter().enumerate() {
            for &b in &big[k + 1..] {
                let d = wrap_dx(places[a].0 - places[b].0).hypot(places[a].1 - places[b].1);
                if d >= 0.03 * gw as f64 && d <= 0.25 * gw as f64 {
                    pairs.push((d, a, b));
                }
            }
        }
        pairs.sort_by(|x, y| x.0.total_cmp(&y.0));
        pairs.truncate(n_routes);
        assert!(!pairs.is_empty(), "seed {seed}: no town pair in range");
        let walk = JpPlan { transport: "Walking".into(), ..JpPlan::default() };
        let hulls = river_stretch::jp_builtin_hulls();
        // The drawn run holding most of a stretch's cells, and the arc between
        // the first and last of them on it: (drawn smooth km, drawn meander km,
        // grid km of the same span, cells on that run). `None`: no cell of the
        // stretch is a drawn run's traced cell.
        let span = |cells: &[usize]| -> Option<(f64, f64, f64, usize)> {
            let mut votes: HashMap<usize, usize> = HashMap::new();
            for c in cells {
                if let Some(&(r, _)) = at.get(c) {
                    *votes.entry(r).or_default() += 1;
                }
            }
            let (r, v) = votes.iter().max_by_key(|e| (*e.1, std::cmp::Reverse(*e.0))).map(|(&r, &v)| (r, v))?;
            let idx: Vec<usize> = cells.iter().filter_map(|c| at.get(c).filter(|e| e.0 == r).map(|e| e.1)).collect();
            let (i0, i1) = (*idx.iter().min()?, *idx.iter().max()?);
            let tr = &rivers[r].pts;
            let near = |curve: &[(f64, f64)], q: (f64, f64)| {
                (0..curve.len())
                    .min_by(|&u, &w| (curve[u].0 - q.0).hypot(curve[u].1 - q.1).total_cmp(&(curve[w].0 - q.0).hypot(curve[w].1 - q.1)))
                    .unwrap_or(0)
            };
            let arc = |curve: &[(f64, f64)]| {
                let (u, w) = (near(curve, tr[i0]), near(curve, tr[i1]));
                poly_len(&curve[u.min(w)..=u.max(w)], gw) * cell_km
            };
            Some((arc(&drawn[r].0), arc(&drawn[r].1), poly_len(&tr[i0..=i1], gw) * cell_km, v))
        };
        // Totals over every candidate: [channel km, matched grid km, drawn
        // smooth km, drawn meander km, cells, cells on the matched run].
        let mut cand_tot = [0.0f64; 6];
        let mut cand_dir: HashMap<String, (usize, f64)> = HashMap::new();
        let mut cand_cond: HashMap<String, f64> = HashMap::new();
        let mut cand_ratio: Vec<(f64, f64)> = Vec::new();
        let (mut n_offers, mut offer_dir): (usize, HashMap<String, usize>) = (0, HashMap::new());
        println!("routes {}: per route, candidates (dir, channel km, today's condition, drawn km) then offers", pairs.len());
        for (ri, &(_, a, b)) in pairs.iter().enumerate() {
            let route = tools::civ_join_dijkstra_segs(&ctx, &[places[a], places[b]], RouteMode::Land);
            if route.pts.len() < 2 {
                println!("  #{ri}: no route");
                continue;
            }
            let on_map = world.on_map_points(&route.pts);
            let Some(base) = cartalith_civ::jp_plan(&world, &on_map, &walk, &HashMap::new(), &|_, _| 1.0) else {
                println!("  #{ri}: no plan");
                continue;
            };
            let name = format!("{}->{}", civ.settlements[a].name, civ.settlements[b].name);
            // The candidates, with the corridor and floor `jp_river_offers_bounded` uses.
            let (land_km, land_days) =
                base.results.iter().filter_map(|r| r.land().map(|l| (r.km, l.days))).fold((0.0, 0.0), |s, (k, d)| (s.0 + k, s.1 + d));
            if land_days > 0.0 && land_km > 0.0 {
                let radius = (land_km / land_days / cell_km).max(1.0);
                let min_km = (cell_km * 2.0).max(3.0);
                for c in river_stretch::jp_river_candidates(&world, &on_map, radius, min_km) {
                    let down = matches!(c.dir, river_stretch::JpRiverDir::Downstream);
                    // Today's score on a stretch walked along its receivers: +-
                    // the step-weighted mean magnitude (cos = +-1 on every step).
                    let (mut acc, mut ws_km) = (0.0, 0.0);
                    for w in c.cells.windows(2) {
                        let k = step_km(w[0], w[1]);
                        if let Some(m) = river_class::magnitude(ws.flow_discharge[w[0]] as f64, thresh) {
                            acc += m * k;
                            ws_km += k;
                        }
                    }
                    let score = if ws_km > 0.0 { acc / ws_km } else { 0.0 } * if down { 1.0 } else { -1.0 };
                    let cond = river_class::condition_from_score(score);
                    let e = cand_dir.entry(format!("{:?}", c.dir)).or_default();
                    e.0 += 1;
                    e.1 += c.channel_km;
                    *cand_cond.entry(format!("{:?} {cond}", c.dir)).or_default() += c.channel_km;
                    cand_tot[0] += c.channel_km;
                    cand_tot[4] += c.cells.len() as f64;
                    let sp = span(&c.cells);
                    if let Some((sm, me, gk, v)) = sp {
                        cand_tot[1] += gk;
                        cand_tot[2] += sm;
                        cand_tot[3] += me;
                        cand_tot[5] += v as f64;
                        if gk > 0.0 {
                            cand_ratio.push((me / gk, gk));
                        }
                    }
                    println!(
                        "  #{ri} {name} cand {:?} {:.1} km (route {:.1}, eta {:.2}) today {cond} (score {score:.2}) | drawn {}",
                        c.dir,
                        c.channel_km,
                        c.route_km,
                        c.eta,
                        sp.map_or("no drawn run".to_string(), |(sm, me, gk, v)| format!(
                            "smooth {sm:.1} meander {me:.1} over grid {gk:.1} ({v}/{} cells on one run)",
                            c.cells.len()
                        ))
                    );
                }
            }
            match river_stretch::jp_river_offers(&world, &on_map, &walk, &HashMap::new(), &|_, _| 1.0, None, None, &base, &hulls, &[]) {
                Err(note) => println!("  #{ri} {name}: no offer ({note})"),
                Ok(o) => {
                    for x in &o.offers {
                        n_offers += 1;
                        *offer_dir.entry(format!("{:?}", x.cand.dir)).or_default() += 1;
                        println!(
                            "  #{ri} {name} OFFER {:?} {:?} {:?} | {:.1} km | {} by {}, saves {:.2} d",
                            x.cand.dir, x.terrains, x.conditions, x.cand.channel_km, x.basis, x.recommended, x.saving_days
                        );
                    }
                    if o.unmeasured > 0 {
                        println!("  #{ri} {name}: +{} unmeasured", o.unmeasured);
                    }
                }
            }
        }
        println!(
            "candidates by dir (n, channel km): {:?}\ncandidate km by dir and today's condition: {:?}",
            { let mut v: Vec<_> = cand_dir.iter().map(|(k, x)| format!("{k} {} {:.0}", x.0, x.1)).collect(); v.sort(); v },
            { let mut v: Vec<_> = cand_cond.iter().map(|(k, x)| format!("{k} {x:.0}")).collect(); v.sort(); v }
        );
        println!(
            "candidates: channel km {:.0}; on a drawn run {:.0}/{:.0} cells ({:.1} %); matched span grid {:.0} km, drawn smooth {:.0} km ({:.3}), meander {:.0} km ({:.3}); per-stretch meander/grid {}",
            cand_tot[0],
            cand_tot[5],
            cand_tot[4],
            100.0 * cand_tot[5] / cand_tot[4].max(1.0),
            cand_tot[1],
            cand_tot[2],
            cand_tot[2] / cand_tot[1].max(1e-9),
            cand_tot[3],
            cand_tot[3] / cand_tot[1].max(1e-9),
            pct(&mut cand_ratio)
        );
        println!("offers {n_offers} by dir {:?}", { let mut v: Vec<_> = offer_dir.iter().collect(); v.sort(); v });
    }
}

/// IM-1, owner question Q8 (Ruling IN item 2): **why the navigable channels read exactly level**
/// at the app's resolution, and which slope the current model can read instead. A measurement that
/// pins nothing. For each world (the app's, and the same seed with Ruling IH's remap off, which
/// also turns off II and IL's land remap) every flat step of the planner's navigable network
/// (`fresh_river_channels_with`'s tree, step drop `<= 0`) is put in one class:
/// both ends exactly at the carve's land floor (`f32(sea + CARVE_LAND_MARGIN)`), both ends carved
/// (`ws.river_mask != 0`) at another equal level, equal and not carved, or rising. Then the share
/// of navigable km whose slope is still `<= 0` under three readings: the 20 km reach, the slope to
/// the end of the receiver chain (the river's mouth at the sea or a lake), and the 20 km reach
/// read on the bank (the lowest uncarved land neighbour of each end; the terrain the carve did not
/// flatten). Run alone, release:
/// `cargo test --release -p cartalith-godot --lib river_leg_current_census::measure_level_flats -- --ignored --nocapture`.
/// Env `IM_SEEDS`, `IM_GW` (default 2048), `IM_KM` (800).
/// Protects: nothing, by design: an ignored measurement (IM-1, Q8) that prints the share of navigable km whose slope is still zero or less under three readings; it asserts only its premise (some navigable channel exists), no bar.
#[test]
#[ignore = "measurement for RIVER_LEG_CURRENT_SCOPE.md IM-1 (Q8); run alone in release"]
fn measure_level_flats() {
    let seeds: Vec<i32> = std::env::var("IM_SEEDS").ok().map_or(vec![483920, 912345], |v| v.split(',').filter_map(|s| s.parse().ok()).collect());
    let gw: usize = std::env::var("IM_GW").ok().and_then(|v| v.parse().ok()).unwrap_or(2048);
    let km: f64 = std::env::var("IM_KM").ok().and_then(|v| v.parse().ok()).unwrap_or(800.0);
    for seed in seeds {
        for remap in [true, false] {
            let (ws, civ, gh, p) = super::fh_r2_baseline::generate_world_hyps(seed, km, 6, gw, remap);
            let n = gw * gh;
            let cell_km = p.map_width_km / gw as f64;
            let jw = journey_bridge::JourneyWorld::build(
                &ws.field, &civ.water_bodies, &ws.temperature, &ws.rainfall, gw, gh, p.world, ws.sea_level, &civ.ways, &civ.settlements,
            );
            let (order, recv) = cartalith_civ::fresh_river_channels_with(
                &ws.field, &ws.flow_discharge, gw, gh, ws.sea_level, p.world, p.river_density, p.map_width_km, ws.integrated_drainage,
                cartalith_engine::routing_roughness_of(ws.routing_roughness, gw, gh, p.world).as_ref(),
                cartalith_engine::fill_tilt_of(ws.basin_routing),
            );
            let mask = ws.river_mask.as_ref().expect("the app carves rivers");
            let land_floor = (ws.sea_level + cartalith_hydrology::CARVE_LAND_MARGIN) as f32;
            let hm = |v: f64| ((v - ws.sea_level) / (1.0 - ws.sea_level)).max(0.0) * p.peak_m;
            let wrap_dx = |dx: f64| if p.world { let w = gw as f64; let m = dx.rem_euclid(w); if m > w / 2.0 { m - w } else { m } } else { dx };
            let step_km = |a: usize, b: usize| wrap_dx((b % gw) as f64 - (a % gw) as f64).hypot((b / gw) as f64 - (a / gw) as f64) * cell_km;
            let land = |c: usize| (1..=13).contains(&jw.cart_biome[c]);
            let nav = |c: usize| order[c] >= river_class::NAVIGABLE_ORDER && land(c) && recv[c] >= 0 && recv[c] as usize != c;
            // The bank: the lowest uncarved land 8-neighbour (the cell's own field when it has none).
            let bank = |c: usize| -> f64 {
                let (x, y) = ((c % gw) as i64, (c / gw) as i64);
                let mut best = f64::INFINITY;
                for dy in -1..=1i64 {
                    for dx in -1..=1i64 {
                        let (xx, yy) = (if p.world { (x + dx).rem_euclid(gw as i64) } else { x + dx }, y + dy);
                        if (dx, dy) == (0, 0) || xx < 0 || yy < 0 || xx >= gw as i64 || yy >= gh as i64 {
                            continue;
                        }
                        let j = yy as usize * gw + xx as usize;
                        if mask[j] == 0 && land(j) {
                            best = best.min(ws.field[j] as f64);
                        }
                    }
                }
                if best.is_finite() { best } else { ws.field[c] as f64 }
            };
            let (mut tot, mut flat, mut lf, mut carved_eq, mut plain_eq, mut rising) = (0.0f64, 0.0, 0.0, 0.0, 0.0, 0.0);
            let (mut r_reach, mut r_mouth, mut r_bank, mut r_ladder) = (0.0f64, 0.0, 0.0, 0.0);
            let mut at_floor_cells = 0usize;
            for c in 0..n {
                if !nav(c) {
                    continue;
                }
                if ws.field[c] == land_floor {
                    at_floor_cells += 1;
                }
                let r = recv[c] as usize;
                let k = step_km(c, r);
                if k <= 0.0 {
                    continue;
                }
                tot += k;
                let (fc, fr) = (ws.field[c], ws.field[r]);
                if hm(fc as f64) - hm(fr as f64) <= 0.0 {
                    flat += k;
                    if fc == fr && fc == land_floor {
                        lf += k;
                    } else if fc == fr && mask[c] != 0 && mask[r] != 0 {
                        carved_eq += k;
                    } else if fc == fr {
                        plain_eq += k;
                    } else {
                        rising += k;
                    }
                }
                // Walk the chain: the cell 20 km down, and its end.
                let (mut cur, mut walked, mut at20, mut w20) = (c, 0.0f64, None, 0.0);
                for _ in 0..n {
                    let nx = recv[cur];
                    if nx < 0 || nx as usize == cur {
                        break;
                    }
                    walked += step_km(cur, nx as usize);
                    cur = nx as usize;
                    if at20.is_none() && walked >= REACH_KM {
                        at20 = Some(cur);
                        w20 = walked;
                    }
                }
                let (e20, l20) = at20.map_or((cur, walked), |e| (e, w20));
                let reach = hm(fc as f64) - hm(ws.field[e20] as f64);
                let mouth = hm(fc as f64) - hm(ws.field[cur] as f64);
                let bank_reach = hm(bank(c)) - hm(bank(e20));
                if reach <= 0.0 {
                    r_reach += k;
                }
                if walked <= 0.0 || mouth / walked / 1000.0 < S_MIN {
                    r_mouth += k;
                }
                if bank_reach <= 0.0 {
                    r_bank += k;
                }
                // The ladder IM-1 picks: reach, else bank reach, else floor.
                if reach <= 0.0 && bank_reach <= 0.0 {
                    r_ladder += k;
                }
                let _ = l20;
            }
            assert!(tot > 0.0, "seed {seed}: no navigable channel");
            let pc = |v: f64| 100.0 * v / tot;
            println!(
                "seed {seed} {gw}x{gh} remap {remap}: navigable {tot:.0} km, {at_floor_cells} cells at the land floor; flat steps {flat:.0} km ({:.1} %): at the land floor {lf:.0} ({:.1} %), carved equal {carved_eq:.0} ({:.1} %), uncarved equal {plain_eq:.0} ({:.1} %), rising {rising:.0} ({:.1} %)",
                pc(flat), pc(lf), pc(carved_eq), pc(plain_eq), pc(rising)
            );
            println!(
                "  slope <= 0 by reading: 20 km reach {:.1} %, to the chain's mouth (< S_MIN) {:.1} %, 20 km reach on the bank {:.1} %, reach then bank {:.1} %",
                pc(r_reach), pc(r_mouth), pc(r_bank), pc(r_ladder)
            );
        }
    }
}

/// Km-weighted Spearman correlation of `(x, y, w)` triples: each variable is ranked
/// by its weighted mid-rank (the cumulative weight before it plus half its own,
/// ties sharing one rank), then the weighted Pearson correlation of the ranks.
/// `None` with under two points or no spread.
fn wspearman(v: &[(f64, f64, f64)]) -> Option<f64> {
    if v.len() < 2 {
        return None;
    }
    let rank = |key: &dyn Fn(&(f64, f64, f64)) -> f64| -> Vec<f64> {
        let mut idx: Vec<usize> = (0..v.len()).collect();
        idx.sort_by(|&a, &b| key(&v[a]).total_cmp(&key(&v[b])));
        let mut r = vec![0.0; v.len()];
        let (mut acc, mut i) = (0.0, 0);
        while i < idx.len() {
            let mut j = i;
            let mut w = 0.0;
            while j < idx.len() && key(&v[idx[j]]) == key(&v[idx[i]]) {
                w += v[idx[j]].2;
                j += 1;
            }
            for &k in &idx[i..j] {
                r[k] = acc + w / 2.0;
            }
            acc += w;
            i = j;
        }
        r
    };
    let (rx, ry) = (rank(&|t| t.0), rank(&|t| t.1));
    let tw: f64 = v.iter().map(|t| t.2).sum();
    let mx = v.iter().zip(&rx).map(|(t, r)| t.2 * r).sum::<f64>() / tw;
    let my = v.iter().zip(&ry).map(|(t, r)| t.2 * r).sum::<f64>() / tw;
    let (mut sxy, mut sxx, mut syy) = (0.0, 0.0, 0.0);
    for (k, t) in v.iter().enumerate() {
        let (a, b) = (rx[k] - mx, ry[k] - my);
        sxy += t.2 * a * b;
        sxx += t.2 * a * a;
        syy += t.2 * b * b;
    }
    (sxx > 0.0 && syy > 0.0).then(|| sxy / (sxx * syy).sqrt())
}

/// IM-6 (Ruling IM, Ruling IN item 2): **the bars of `RIVER_LEG_CURRENT_SCOPE.md` §6
/// re-measured with the switch on**, on the same worlds as IM-0, through the
/// planner's own code: `JpWorld::cell_current` for every navigable cell (B1-B4),
/// `river_stretch::jp_river_offers` with `JpPlan::river_current_im` for the offers
/// (B5) and their exact plans for the legs on the drawn line (B6, B7). Pins nothing;
/// asserts only that the fixture reached the code. Ruling IO (2026-11-30): the current is capped
/// (`river_class::CURRENT_CAP_MS`), the journeys plan on the map's network (`JpWorld::drawn_net`;
/// `IO_REBUILT_NET=1` measures the rebuilt one), B1-B4 walk that same network, and each offer's
/// hull choice is printed (`HULL` lines) for `HULL_TABLE_SCOPE.md`. Approximation, said: the drawn
/// line is this harness's (`river_render_polyline` then `display_meander` with no
/// widths, as IM-0 drew it), not `WorldGen::river_geometry`, which a lib test
/// cannot build. Run alone, release:
/// `cargo test --release -p cartalith-godot --lib river_leg_current_census::measure_current_model_im6 -- --ignored --nocapture --exact`.
/// Env as [`measure_river_leg_current`].
/// Protects: nothing, by design: an ignored measurement (IM-6) of the current model on the census worlds; it prints figures for the scope and asserts only its premises (a channel and a town pair in range), no bar.
#[test]
#[ignore = "measurement for RIVER_LEG_CURRENT_SCOPE.md IM-6; run alone in release"]
fn measure_current_model_im6() {
    let seeds: Vec<i32> = std::env::var("IM_SEEDS").ok().map_or(SEEDS.to_vec(), |v| v.split(',').filter_map(|s| s.parse().ok()).collect());
    let gw: usize = std::env::var("IM_GW").ok().and_then(|v| v.parse().ok()).unwrap_or(384);
    let km: f64 = std::env::var("IM_KM").ok().and_then(|v| v.parse().ok()).unwrap_or(800.0);
    let n_routes: usize = std::env::var("IM_ROUTES").ok().and_then(|v| v.parse().ok()).unwrap_or(10);
    let (mut all_offers, mut all_long, mut slow_up_tracked) = (0usize, 0usize, 0usize);
    let rebuilt_net = std::env::var("IO_REBUILT_NET").is_ok_and(|v| v == "1");
    // Ruling KI: `KI_READING=1` reads a carved bed's slope on the valley beside it (`JpPlan::river_reading_ki`)
    // for B1-B4 and every plan; without it, Ruling IO's reading.
    let ki = std::env::var("KI_READING").is_ok_and(|v| v == "1");
    println!("KI slope reading: {}", if ki { "Ruling KI's (river_reading_ki on)" } else { "Ruling IO's" });
    // Ruling IP (HT-5): `HT_HULLS=1` plans with the rebalanced hull table (`JpPlan::hull_table_io`) and
    // ranks the new hulls too; bars H1-H4 are printed (`HT` lines). Without it, the IO run as before.
    let ht = std::env::var("HT_HULLS").is_ok_and(|v| v == "1");
    // `HT_PAX=0` plans without the passengers' mass in the hold (`JpPlan::hull_pax_io`, the census follow-up), the before of its fix.
    let pax = std::env::var("HT_PAX").is_ok_and(|v| v != "0") || std::env::var("HT_PAX").is_err();
    println!("HT hull table: {}", if ht { "Ruling IP's (hull_table_io on)" } else { "the reference's JP_SHIPS" });
    // H3: recommended-hull leg stages shallower than draft x DRAFT_MARGIN (must be 0), and leg stages
    // with a depth read; H4: Flatboat or Raft recommended on an upstream offer (must be 0).
    let (mut h3_shallow, mut h3_read, mut h4_up) = (0usize, 0usize, 0usize);
    let mut depth_refusal: Option<String> = None;
    println!("IO network: {}", if rebuilt_net { "rebuilt (fresh_river_channels_with)" } else { "the map's (stream_order along channels)" });
    // Ruling IO item 3 (HULL_TABLE_SCOPE.md): (direction, discharge bin) -> recommended hull -> offers, and
    // per river hull its leg days over the Longship's on the same offer.
    let mut hull_by_bin: std::collections::BTreeMap<(String, &str), std::collections::BTreeMap<String, usize>> = Default::default();
    let mut hull_ratio: std::collections::BTreeMap<String, Vec<(f64, f64)>> = Default::default();
    let mut hull_fail: std::collections::BTreeMap<String, usize> = Default::default();
    // HT_GRID: (grid width, party size, cargo kg) -> (recommended hull -> offers, routes whose on-foot plan failed).
    let mut grid: std::collections::BTreeMap<(usize, i64, i64), (std::collections::BTreeMap<String, usize>, usize)> = Default::default();
    for seed in seeds {
        let (ws, civ, gh, p) = super::fh_r2_baseline::generate_world(seed, km, 6, gw);
        let n = gw * gh;
        let cell_km = p.map_width_km / gw as f64;
        let thresh = cartalith_hydrology::river_flow_thresh(gw, gh, gw, p.map_width_km);
        let mut jw = journey_bridge::JourneyWorld::build(
            &ws.field, &civ.water_bodies, &ws.temperature, &ws.rainfall, gw, gh, p.world, ws.sea_level, &civ.ways, &civ.settlements,
        );
        jw.road_cells = cartalith_civ::jp_road_cells(&civ.ways, &[], &civ.road_edges, gw);
        let (ocean, wind) = crate::coarse_ocean_wind_fields(&ws.field, gw, gh, p.world, ws.sea_level, ws.sea_floor_settled, &p);
        let (order, recv) = cartalith_civ::fresh_river_channels_with(
            &ws.field, &ws.flow_discharge, gw, gh, ws.sea_level, p.world, p.river_density, p.map_width_km, ws.integrated_drainage,
            cartalith_engine::routing_roughness_of(ws.routing_roughness, gw, gh, p.world).as_ref(),
            cartalith_engine::fill_tilt_of(ws.basin_routing),
        );
        // The drawn line, as IM-0 drew it, in the planner's coordinates.
        let (Some(so), Some(ch)) = (ws.stream_order.as_ref(), ws.channels.as_ref()) else { panic!("seed {seed}: no drawn network") };
        let rivers = cartalith_hydrology::river_entities(
            so, &ch.recv, &ws.flow_discharge, &ws.field, gw, gh, 1, thresh, cartalith_hydrology::river_width_scale_k(p.map_width_km), p.world,
        );
        let ends: HashSet<(i64, i64)> = rivers.iter().filter_map(|r| r.pts.last()).map(|q| (q.0.floor() as i64, q.1.floor() as i64)).collect();
        let lines: Vec<Vec<(f64, f64)>> = rivers
            .iter()
            .map(|r| {
                let pin = |q: (f64, f64)| ends.contains(&(q.0.floor() as i64, q.1.floor() as i64));
                let mut rm = river_render_polyline(&r.pts, pin);
                river_meander::display_meander(&mut rm, &r.pts, &[], pin);
                rm.iter().map(|&(x, y)| (x - 0.5, y - 0.5)).collect()
            })
            .collect();
        let drawn = river_stretch::JpDrawnRivers::new(lines, gw, gh);
        let world = JpWorld {
            gw, gh, world: p.world, map_width_km: p.map_width_km, sea_level: ws.sea_level, peak_m: p.peak_m, field: &ws.field,
            cart_biome: &jw.cart_biome, cart_terrain: &jw.cart_terrain, temp: &ws.temperature, rain: &ws.rainfall,
            flow_field: Some(&ws.flow_discharge), flow_thresh: thresh, water_bodies: Some(&civ.water_bodies), territory: Some(&civ.territory),
            places: &jw.places, road_cells: &jw.road_cells, ocean_field: Some(&ocean), wind_field: Some(&wind),
            river_net: Some(JpRiverNet { order: &order, recv: &recv }), measure_slope: true, dominant_stage_biome: false,
            drawn_rivers: Some(&drawn), carve_mask: ws.river_mask.as_deref(),
            // Ruling IO item 4: the map's network; `IO_REBUILT_NET=1` measures the rebuilt one instead.
            drawn_net: if rebuilt_net { None } else { crate::map_river_net(&ws) },
        };
        // The world the switch-on journeys plan on, and the network B1-B4 walk: the same one.
        let world = world.for_journey(true);
        let net = world.river_net.expect("a river network");
        let (order, recv) = (net.order, net.recv);
        let wrap_dx = |dx: f64| if p.world { let w = gw as f64; let m = dx.rem_euclid(w); if m > w / 2.0 { m - w } else { m } } else { dx };
        let step_km = |a: usize, b: usize| wrap_dx((b % gw) as f64 - (a % gw) as f64).hypot((b / gw) as f64 - (a / gw) as f64) * cell_km;
        let nav = |c: usize| order[c] >= river_class::NAVIGABLE_ORDER && (1..=13).contains(&jw.cart_biome[c]) && recv[c] >= 0 && recv[c] as usize != c;

        // ---- B1-B4: every navigable cell ----
        let (mut tot, mut still_km, mut floor_km) = (0.0f64, 0.0f64, 0.0f64);
        let mut v_all: Vec<(f64, f64)> = Vec::new();
        // (order bin, Q/T bin) -> (v, model slope, km) and (v, reach slope, km); slope decade -> (v, Q, km).
        let mut by_oq: HashMap<(usize, usize), Vec<(f64, f64, f64)>> = HashMap::new();
        let mut by_oq_reach: HashMap<(usize, usize), Vec<(f64, f64, f64)>> = HashMap::new();
        let mut by_s: HashMap<i32, Vec<(f64, f64, f64)>> = HashMap::new();
        let hm = |i: usize| ((ws.field[i] as f64 - ws.sea_level) / (1.0 - ws.sea_level)).max(0.0) * p.peak_m;
        for c in 0..n {
            if !nav(c) {
                continue;
            }
            let k = step_km(c, recv[c] as usize);
            if k <= 0.0 {
                continue;
            }
            let Some((kmh, slope, floored)) = world.cell_current(c, ki) else { continue };
            tot += k;
            if kmh <= 0.0 {
                still_km += k;
            }
            if floored {
                floor_km += k;
            }
            let v = kmh / 3.6;
            v_all.push((v, k));
            let oi = ((order[c] - river_class::NAVIGABLE_ORDER) as usize).min(3);
            let qt = ws.flow_discharge[c] as f64 / thresh;
            let qi = QT_EDGES.iter().position(|&e| qt < e).unwrap_or(QT_EDGES.len() - 1);
            by_oq.entry((oi, qi)).or_default().push((v, slope, k));
            let (mut cur, mut walked) = (c, 0.0f64);
            while walked < river_class::REACH_KM {
                let nx = recv[cur];
                if nx < 0 || nx as usize == cur {
                    break;
                }
                walked += step_km(cur, nx as usize);
                cur = nx as usize;
            }
            let rs = if walked > 0.0 { (hm(c) - hm(cur)) / walked / 1000.0 } else { 0.0 };
            by_oq_reach.entry((oi, qi)).or_default().push((v, rs, k));
            by_s.entry(slope.log10().floor() as i32).or_default().push((v, ws.flow_discharge[c] as f64, k));
        }
        assert!(tot > 0.0, "seed {seed}: no navigable channel");
        println!("\n=== IM-6 seed {seed} {gw}x{gh} {:.0} km (cell {:.2} km)", p.map_width_km, cell_km);
        println!("B1 navigable km {tot:.0}: km whose current is <= 0 (upstream would cost nothing) {still_km:.0}");
        println!("B4 current m/s over navigable km: {}; slope at the floor on {floor_km:.0} km ({:.1} %)", pct(&mut v_all), 100.0 * floor_km / tot);
        let corr = |m: &HashMap<(usize, usize), Vec<(f64, f64, f64)>>| {
            let mut keys: Vec<_> = m.keys().copied().collect();
            keys.sort();
            keys.iter()
                .filter_map(|key| {
                    let v = &m[key];
                    let km: f64 = v.iter().map(|t| t.2).sum();
                    (km >= 50.0).then(|| format!("o{}q{} {:.0} km {}", key.0 as i16 + river_class::NAVIGABLE_ORDER, key.1, km, wspearman(v).map_or("-".into(), |r| format!("{r:.2}"))))
                })
                .collect::<Vec<_>>()
        };
        println!("B2 Spearman(v, slope the model read) by (order, Q/T bin) >= 50 km: {:?}", corr(&by_oq));
        println!("B2 Spearman(v, 20 km reach slope) by (order, Q/T bin) >= 50 km: {:?}", corr(&by_oq_reach));
        let mut sk: Vec<_> = by_s.keys().copied().collect();
        sk.sort();
        println!(
            "B3 Spearman(v, Q) by slope decade >= 50 km: {:?}",
            sk.iter()
                .filter_map(|d| {
                    let v = &by_s[d];
                    let km: f64 = v.iter().map(|t| t.2).sum();
                    (km >= 50.0).then(|| format!("1e{d} {:.0} km {}", km, wspearman(v).map_or("-".into(), |r| format!("{r:.2}"))))
                })
                .collect::<Vec<_>>()
        );

        // ---- B5-B7: the offers, switch on ----
        let inputs = infra_tools_bridge::RouteInputs::build(&ws, gw, gh, p.world, p.map_width_km, p.river_density, RouteMode::Land, None, p.lake_balance, p.lake_inflow_fill, false);
        let credited = tools::civ_credited_road_edges(&civ.ways, &civ.road_edges);
        let edge_polys = tools::civ_road_edge_polylines(&credited, gw);
        let way_refs = tools::civ_network_way_refs(&civ.ways, &[], &edge_polys);
        let ctx = RouteContext {
            field: &ws.field, water_bodies: &inputs.water_bodies, biome: inputs.biome.as_deref(), river_order: inputs.river_order.as_deref(),
            places: &civ.settlements, ways: &way_refs, gw, gh, sea: ws.sea_level, world: p.world, wrap_slope: p.world, map_width_km: p.map_width_km,
            corridors: inputs.corridors.as_deref(), flow: Some(&ws.flow_discharge), flow_thresh: thresh,
        };
        let places: Vec<(f64, f64)> = civ.settlements.iter().map(|t| (t.placement.x as f64, t.placement.y as f64)).collect();
        let mut big: Vec<usize> = (0..civ.settlements.len()).collect();
        big.sort_by(|&a, &b| civ.settlements[b].pop.cmp(&civ.settlements[a].pop).then(a.cmp(&b)));
        big.truncate(16);
        let mut pairs: Vec<(f64, usize, usize)> = Vec::new();
        for (k, &a) in big.iter().enumerate() {
            for &b in &big[k + 1..] {
                let d = wrap_dx(places[a].0 - places[b].0).hypot(places[a].1 - places[b].1);
                if d >= 0.03 * gw as f64 && d <= 0.25 * gw as f64 {
                    pairs.push((d, a, b));
                }
            }
        }
        pairs.sort_by(|x, y| x.0.total_cmp(&y.0));
        pairs.truncate(n_routes);
        assert!(!pairs.is_empty(), "seed {seed}: no town pair in range");
        let walk = JpPlan { transport: "Walking".into(), river_current_im: true, hull_table_io: ht, hull_pax_io: ht && pax, river_reading_ki: ki, ..JpPlan::default() };
        let hulls = river_stretch::jp_hulls_for(ht);
        // Ruling IP leftover (OUTSTANDING_WORK "Ruling IO / IP"): `HT_GRID=1` re-asks bars H1/H2 over a grid of
        // party sizes (`HT_GROUPS`, default 4,12,40,150) and cargo in kg (`HT_CARGOS`, default 0,100,1000), the
        // alternative to the owner's view of the 4-person no-cargo party; it tallies the recommended hull per
        // (grid width, party, cargo) and skips the rest of the seed (B1-B7 are the default run's).
        if std::env::var("HT_GRID").is_ok_and(|v| v == "1") {
            let list = |k: &str, d: &[i64]| -> Vec<i64> {
                std::env::var(k).ok().map_or(d.to_vec(), |v| v.split(',').filter_map(|s| s.parse().ok()).collect())
            };
            let verbose = std::env::var("HT_GRID_V").is_ok_and(|v| v == "1");
            for g in list("HT_GROUPS", &[4, 12, 40, 150]) {
                for c in list("HT_CARGOS", &[0, 100, 1000]) {
                    let party = cartalith_civ::JpParty { group_size: g, cargo_kg: c as f64, ..Default::default() };
                    let gp = JpPlan { party, ..walk.clone() };
                    let slot = grid.entry((gw, g, c)).or_default();
                    for &(_, a, b) in &pairs {
                        let route = tools::civ_join_dijkstra_segs(&ctx, &[places[a], places[b]], RouteMode::Land);
                        if route.pts.len() < 2 {
                            continue;
                        }
                        let on_map = world.on_map_points(&route.pts);
                        let Some(base) = cartalith_civ::jp_plan(&world, &on_map, &gp, &HashMap::new(), &|_, _| 1.0) else {
                            slot.1 += 1; // the party on foot has no plan: no offer can be made
                            continue;
                        };
                        let Ok(o) = river_stretch::jp_river_offers(&world, &on_map, &gp, &HashMap::new(), &|_, _| 1.0, None, None, &base, &hulls, &[]) else {
                            continue;
                        };
                        for x in &o.offers {
                            *slot.0.entry(x.recommended.clone()).or_default() += 1;
                            if verbose {
                                let r: Vec<String> = x
                                    .ranks
                                    .iter()
                                    .map(|r| match &r.fit {
                                        Ok((d, c)) => format!("{} {d:.2}d {c:.1}", r.name),
                                        Err(e) => format!("{} -- {}", r.name, e.chars().take(24).collect::<String>()),
                                    })
                                    .collect();
                                println!("GRIDV {gw} g{g} c{c} {:?} {:.0} km rec {} | {}", x.cand.dir, x.cand.channel_km, x.recommended, r.join(" | "));
                            }
                        }
                    }
                }
            }
            continue;
        }
        let on_line: HashSet<(u64, u64)> = drawn.lines.iter().flatten().map(|q| (q.0.to_bits(), q.1.to_bits())).collect();
        let (mut legs_pts, mut legs_on, mut ratio): (usize, usize, Vec<(f64, f64)>) = (0, 0, Vec::new());
        let mut arc_err = 0.0f64;
        let mut by_hull: HashMap<String, usize> = HashMap::new();
        let mut conds: HashMap<String, usize> = HashMap::new();
        for &(_, a, b) in &pairs {
            let route = tools::civ_join_dijkstra_segs(&ctx, &[places[a], places[b]], RouteMode::Land);
            if route.pts.len() < 2 {
                continue;
            }
            let on_map = world.on_map_points(&route.pts);
            let Some(base) = cartalith_civ::jp_plan(&world, &on_map, &walk, &HashMap::new(), &|_, _| 1.0) else { continue };
            let Ok(o) = river_stretch::jp_river_offers(&world, &on_map, &walk, &HashMap::new(), &|_, _| 1.0, None, None, &base, &hulls, &[]) else {
                continue;
            };
            for x in &o.offers {
                all_offers += 1;
                // Ruling IO item 3: the river this offer sails, by the largest order and discharge on it.
                let o_max = x.cand.cells.iter().map(|&c| order[c]).max().unwrap_or(0);
                let q_max = x.cand.cells.iter().map(|&c| ws.flow_discharge[c] as f64).fold(0.0, f64::max) * cell_km * cell_km * river_class::RUNOFF_M3S_PER_KM2;
                let qbin = if q_max < 100.0 { "Q<100" } else if q_max < 1000.0 { "Q100-1000" } else { "Q>=1000" };
                *hull_by_bin.entry((format!("{:?}", x.cand.dir), qbin)).or_default().entry(x.recommended.clone()).or_default() += 1;
                let long = x.ranks.iter().find(|r| r.name == "Longship").and_then(|r| r.fit.as_ref().ok().copied());
                let fits: Vec<String> = x
                    .ranks
                    .iter()
                    .filter(|r| matches!(r.name.as_str(), "Keelboat" | "River Barge" | "River Galley" | "Longship" | "Flatboat" | "Dugout" | "Raft"))
                    .map(|r| match &r.fit {
                        Ok((d, c)) => {
                            if let Some((ld, _)) = long {
                                hull_ratio.entry(r.name.clone()).or_default().push((d / ld, 1.0));
                            }
                            format!("{} {d:.2} d {c:.1} dw", r.name)
                        }
                        Err(e) => {
                            *hull_fail.entry(r.name.clone()).or_default() += 1;
                            if e.starts_with("Too shallow") && depth_refusal.is_none() {
                                depth_refusal = Some(e.clone());
                            }
                            format!("{} -- {e}", r.name)
                        }
                    })
                    .collect();
                println!(
                    "HULL {:?} order {o_max} Q {q_max:.0} m3/s {:.0} km currents {:?} rec {} | {}",
                    x.cand.dir,
                    x.cand.channel_km,
                    x.currents.iter().map(|c| c.map(|v| (v * 10.0).round() / 10.0)).collect::<Vec<_>>(),
                    x.recommended,
                    fits.join(" | ")
                );
                *by_hull.entry(x.recommended.clone()).or_default() += 1;
                for c in &x.conditions {
                    *conds.entry(format!("{:?} {c}", x.cand.dir)).or_default() += 1;
                }
                if x.recommended == "Longship" {
                    all_long += 1;
                }
                if matches!(x.cand.dir, river_stretch::JpRiverDir::Upstream) && matches!(x.recommended.as_str(), "Flatboat" | "Raft") {
                    h4_up += 1;
                }
                // The exact plan with the leg, its leg points and km.
                let with = JpPlan { river_legs: vec![x.leg.clone()], ..walk.clone() };
                let Some(j) = cartalith_civ::jp_plan(&world, &on_map, &with, &HashMap::new(), &|_, _| 1.0) else { continue };
                let rp = j.route_pts.clone().unwrap_or_default();
                let (mut lo, mut hi) = (usize::MAX, 0usize);
                let mut leg_km = 0.0;
                for (si, s) in j.stages.iter().enumerate().filter(|(_, s)| s.river_leg == Some(0)) {
                    // H3: the stage's depth against the hull that sails it (sailed = planned, not blocked).
                    if let (Some(h), Some(d)) = (cartalith_civ::jp_hull_io(&x.recommended), s.current.and_then(|c| c.depth_m))
                        && ht
                        && j.results[si].calc.is_ok()
                    {
                        h3_read += 1;
                        if d < h.draft_m * cartalith_civ::DRAFT_MARGIN {
                            h3_shallow += 1;
                        }
                    }
                    lo = lo.min(s.i0);
                    hi = hi.max(s.i1);
                    leg_km += s.km;
                }
                if lo <= hi && hi < rp.len() {
                    let lp = &rp[lo..=hi];
                    legs_pts += lp.len();
                    legs_on += lp.iter().filter(|q| on_line.contains(&(q.0.to_bits(), q.1.to_bits()))).count();
                    let arc: f64 = lp.windows(2).map(|w| wrap_dx(w[1].0 - w[0].0).hypot(w[1].1 - w[0].1) * cell_km).sum();
                    arc_err = arc_err.max((arc - leg_km).abs());
                    if x.cand.channel_km > 0.0 {
                        ratio.push((leg_km / x.cand.channel_km, x.cand.channel_km));
                    }
                }
                // B5: a slow hull on an upstream offer.
                if matches!(x.cand.dir, river_stretch::JpRiverDir::Upstream) {
                    let mut slow = x.leg.clone();
                    slow.vessel = Some("Keelboat".into());
                    let sw = JpPlan { river_legs: vec![slow], ..walk.clone() };
                    if let Some(js) = cartalith_civ::jp_plan(&world, &on_map, &sw, &HashMap::new(), &|_, _| 1.0)
                        && js.results.iter().any(|r| matches!(&r.calc, Ok(cartalith_civ::JpLegCalc::Water(w)) if w.tracking))
                    {
                        slow_up_tracked += 1;
                    }
                }
            }
        }
        let mut bh: Vec<_> = by_hull.iter().collect();
        bh.sort();
        let mut cs: Vec<_> = conds.iter().collect();
        cs.sort();
        println!("B5 offers by recommended hull {bh:?}; offer stage labels {cs:?}");
        println!(
            "B6 leg points on the drawn line {legs_on} of {legs_pts} ({:.1} %); max |leg km - its drawn arc| {arc_err:.2e} km",
            100.0 * legs_on as f64 / legs_pts.max(1) as f64
        );
        println!("B7 leg km / today's channel km: {}", pct(&mut ratio));
    }
    for ((w, g, c), (m, noplan)) in &grid {
        let n: usize = m.values().sum();
        let sh: Vec<String> = m.iter().map(|(h, k)| format!("{h} {k} ({:.0} %)", 100.0 * *k as f64 / n.max(1) as f64)).collect();
        println!("GRID {w} party {g} cargo {c} kg: offers {n}, routes with no on-foot plan {noplan}: {}", sh.join(", "));
    }
    for w in grid.keys().map(|k| k.0).collect::<std::collections::BTreeSet<_>>() {
        let mut pool: std::collections::BTreeMap<String, usize> = Default::default();
        for (m, _) in grid.iter().filter(|(k, _)| k.0 == w).map(|(_, v)| v) {
            for (h, k) in m {
                *pool.entry(h.clone()).or_default() += k;
            }
        }
        let n: usize = pool.values().sum();
        println!("GRID {w} pooled over every cell: offers {n}: {:?}", pool.iter().map(|(h, k)| format!("{h} {:.1} %", 100.0 * *k as f64 / n.max(1) as f64)).collect::<Vec<_>>());
    }
    println!("\nHULL recommended by (direction, discharge): {hull_by_bin:?}");
    for (h, v) in hull_ratio.iter_mut() {
        println!("HULL {h} leg days / Longship's: {}", pct(v));
    }
    println!("HULL does not fit (offers): {hull_fail:?}");
    if ht {
        println!("HT H3 recommended-hull leg stages with a depth {h3_read}, shallower than draft x {} {h3_shallow}; a depth refusal: {depth_refusal:?}", cartalith_civ::DRAFT_MARGIN);
        println!("HT H4 Flatboat or Raft recommended upstream: {h4_up}");
    }
    println!(
        "\nB5 total: offers {all_offers}, Longship {all_long} ({:.1} %); upstream offers where a Keelboat is tracked {slow_up_tracked}",
        100.0 * all_long as f64 / all_offers.max(1) as f64
    );
}

/// Ruling KI (2026-12-13, "Better reading"): **candidate readings of the channel slope round the carved beds**, on the
/// map's network (`map_river_net`), before one is built into `JpWorld::channel_slope`. An ignored measurement that pins
/// nothing. For every navigable cell it prints how far the carve reaches beside the channel (the ring, in cells and km,
/// of the nearest uncarved land) and, per candidate, the share of km on the floor slope and the km-weighted p10/p50/p90
/// current: `bed` the shipped ladder (`JpWorld::cell_current`); `ringR` the ladder with the bank read as the lowest
/// uncarved land within the nearest ring that has one, up to `R` km; `ringR+bm` that plus a bank-to-bank mouth rung.
/// Env as [`measure_current_model_im6`] (`IM_SEEDS`, `IM_GW`, `IM_KM`).
/// Protects: nothing, by design; asserts only that a navigable channel exists.
#[test]
#[ignore = "measurement for Ruling KI's river reading; run alone in release"]
fn measure_carved_reading_ki() {
    let seeds: Vec<i32> = std::env::var("IM_SEEDS").ok().map_or(vec![483920, 912345], |v| v.split(',').filter_map(|s| s.parse().ok()).collect());
    let gw: usize = std::env::var("IM_GW").ok().and_then(|v| v.parse().ok()).unwrap_or(2048);
    let km: f64 = std::env::var("IM_KM").ok().and_then(|v| v.parse().ok()).unwrap_or(800.0);
    for seed in seeds {
        let (ws, civ, gh, p) = super::fh_r2_baseline::generate_world(seed, km, 6, gw);
        let n = gw * gh;
        let cell_km = p.map_width_km / gw as f64;
        let thresh = cartalith_hydrology::river_flow_thresh(gw, gh, gw, p.map_width_km);
        let jw = journey_bridge::JourneyWorld::build(
            &ws.field, &civ.water_bodies, &ws.temperature, &ws.rainfall, gw, gh, p.world, ws.sea_level, &civ.ways, &civ.settlements,
        );
        let net = crate::map_river_net(&ws).expect("a traced network");
        let world = JpWorld {
            gw, gh, world: p.world, map_width_km: p.map_width_km, sea_level: ws.sea_level, peak_m: p.peak_m, field: &ws.field,
            cart_biome: &jw.cart_biome, cart_terrain: &jw.cart_terrain, temp: &ws.temperature, rain: &ws.rainfall,
            flow_field: Some(&ws.flow_discharge), flow_thresh: thresh, water_bodies: Some(&civ.water_bodies), territory: Some(&civ.territory),
            places: &jw.places, road_cells: &jw.road_cells, ocean_field: None, wind_field: None,
            river_net: Some(net), measure_slope: true, dominant_stage_biome: false, drawn_rivers: None, carve_mask: ws.river_mask.as_deref(),
            drawn_net: None,
        };
        let mask = ws.river_mask.as_ref().expect("the app carves rivers");
        let (order, recv) = (net.order, net.recv);
        let hm = |i: usize| ((ws.field[i] as f64 - ws.sea_level) / (1.0 - ws.sea_level)).max(0.0) * p.peak_m;
        let land = |c: usize| (1..=13).contains(&jw.cart_biome[c]);
        let wrap_dx = |dx: f64| if p.world { let w = gw as f64; let m = dx.rem_euclid(w); if m > w / 2.0 { m - w } else { m } } else { dx };
        let step_km = |a: usize, b: usize| wrap_dx((b % gw) as f64 - (a % gw) as f64).hypot((b / gw) as f64 - (a / gw) as f64) * cell_km;
        let nav = |c: usize| order[c] >= river_class::NAVIGABLE_ORDER && land(c) && recv[c] >= 0 && recv[c] as usize != c && (recv[c] as usize) < n;
        // The nearest ring (Chebyshev) holding uncarved land, and the lowest such land in it; `None` past `rmax` cells.
        let ring_bank = |c: usize, rmax: i64| -> Option<(i64, f64)> {
            let (x, y) = ((c % gw) as i64, (c / gw) as i64);
            for r in 1..=rmax {
                let mut best = f64::INFINITY;
                for dy in -r..=r {
                    for dx in -r..=r {
                        if dx.abs().max(dy.abs()) != r {
                            continue;
                        }
                        let (xx, yy) = (if p.world { (x + dx).rem_euclid(gw as i64) } else { x + dx }, y + dy);
                        if xx < 0 || yy < 0 || xx >= gw as i64 || yy >= gh as i64 {
                            continue;
                        }
                        let j = yy as usize * gw + xx as usize;
                        if mask[j] == 0 && land(j) {
                            best = best.min(hm(j));
                        }
                    }
                }
                if best.is_finite() {
                    return Some((r, best));
                }
            }
            None
        };
        let walk = |c: usize, lim: f64| -> (usize, f64) {
            let (mut cur, mut w) = (c, 0.0);
            for _ in 0..n {
                let r = recv[cur];
                if r < 0 || r as usize >= n || r as usize == cur {
                    break;
                }
                w += step_km(cur, r as usize);
                cur = r as usize;
                if w >= lim {
                    break;
                }
            }
            (cur, w)
        };
        let mut rings: Vec<(f64, f64)> = Vec::new();
        let mut cands: Vec<(String, Vec<(f64, f64)>, f64)> = Vec::new();
        let mut tot = 0.0;
        let radii = [2.0f64, 5.0, 10.0];
        let mut res: Vec<(Vec<(f64, f64)>, f64)> = vec![(Vec::new(), 0.0); 1 + 2 * radii.len()];
        for c in 0..n {
            if !nav(c) {
                continue;
            }
            let k = step_km(c, recv[c] as usize);
            let Some((kmh, _, fl)) = world.cell_current(c, false) else { continue };
            tot += k;
            res[0].0.push((kmh / 3.6, k));
            if fl {
                res[0].1 += k;
            }
            let q = ws.flow_discharge[c] as f64 * cell_km * cell_km * river_class::RUNOFF_M3S_PER_KM2;
            if let Some((r, _)) = ring_bank(c, (20.0 / cell_km).ceil() as i64) {
                rings.push((r as f64, k));
            }
            let (end, walked) = walk(c, river_class::REACH_KM);
            let (mouth, mw) = walk(c, f64::INFINITY);
            for (ri, &rk) in radii.iter().enumerate() {
                let rmax = (rk / cell_km).ceil().max(1.0) as i64;
                let bank = |i: usize| ring_bank(i, rmax).map_or(hm(i), |b| b.1);
                let ladder = |with_bank_mouth: bool| -> Option<f64> {
                    if walked <= 0.0 {
                        return None;
                    }
                    let s1 = (hm(c) - hm(end)) / (walked * 1000.0);
                    if s1 >= river_class::SLOPE_MIN {
                        return Some(s1);
                    }
                    let s2 = (bank(c) - bank(end)) / (walked * 1000.0);
                    if s2 >= river_class::SLOPE_MIN {
                        return Some(s2);
                    }
                    let s3 = (hm(c) - hm(mouth)) / (mw * 1000.0);
                    if s3 >= river_class::SLOPE_MIN {
                        return Some(s3);
                    }
                    if with_bank_mouth {
                        let s4 = (bank(c) - hm(mouth)) / (mw * 1000.0);
                        if s4 >= river_class::SLOPE_MIN {
                            return Some(s4);
                        }
                    }
                    None
                };
                for (j, bm) in [(1 + 2 * ri, false), (2 + 2 * ri, true)] {
                    let s = ladder(bm);
                    let v = river_class::current_ms(q, s.unwrap_or(river_class::SLOPE_MIN)).unwrap_or(f64::NAN);
                    res[j].0.push((v, k));
                    if s.is_none() {
                        res[j].1 += k;
                    }
                }
            }
        }
        assert!(tot > 0.0, "seed {seed}: no navigable channel");
        cands.push(("bed (shipped)".into(), std::mem::take(&mut res[0].0), res[0].1));
        for (ri, rk) in radii.iter().enumerate() {
            cands.push((format!("ring{rk}km"), std::mem::take(&mut res[1 + 2 * ri].0), res[1 + 2 * ri].1));
            cands.push((format!("ring{rk}km+bankmouth"), std::mem::take(&mut res[2 + 2 * ri].0), res[2 + 2 * ri].1));
        }
        println!("\n=== KI seed {seed} {gw}x{gh} (cell {cell_km:.2} km) navigable {tot:.0} km");
        println!("ring of the nearest uncarved land, cells: {}", pct(&mut rings));
        for (name, mut v, fl) in cands {
            println!("{name:24} floor {:5.1} %  v {}", 100.0 * fl / tot, pct(&mut v));
        }
    }
}

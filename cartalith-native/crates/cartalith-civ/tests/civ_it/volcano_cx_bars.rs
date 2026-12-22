//! **Ruling CX's regression bars** (owner, 2026-10-24): every Ruling CX item
//! that moves the height field (item 1, `volc.morphometry` on in the app;
//! item 4, a grid-aware cinder law; item 6, dry active craters) is measured
//! here on the five VA-0 census worlds, each arm against the first one named.
//!
//! Per world and arm it prints one `CX` line:
//! - **generation** -- seconds for `generate_terrain` (release; run alone);
//!   the field's FNV digest;
//! - **rivers** -- RV-1's three B8 guards (`mountain_relief_civ.rs`' walk,
//!   copied): ocean cells on river paths (bar: 0), lake share of path cells,
//!   1-3-cell lakes (bar: within 1.25x of the first arm), and the lake count;
//! - **watersheds** -- outlet agreement with the first arm on land
//!   (`terrain_streak_spike.rs`' measure, copied): exact outlet cell, and the
//!   outlet within 5 cells (a mouth moving one cell along a coast changes the
//!   exact outlet of its whole basin without moving the basin);
//! - **settlements** -- the app's default auto-populate chain: how many, and
//!   (against the first arm) the share within 3 cells of one of its
//!   settlements;
//! - **landmarks** -- the full default pass, total placed and the kinds whose
//!   count changed;
//! - **craters** -- per activity state, the lake cells inside the summit zone
//!   of the edifices in that state (`crater_zone_t`), so item 6's bar ("an
//!   active crater holds no water cell") is read here, and the volcano
//!   table's activity counts.
//!
//! The water classification is `build_water_bodies` as the earlier bars
//! (`mountain_relief_civ.rs`, Ruling CO's census) read it, without the
//! app's Ruling CC area floor, so the numbers compare with those.
//!
//! `CX_ARMS=app,no_morph cargo test --release -j 2 -p cartalith-civ --test
//! volcano_cx_bars -- --ignored --nocapture` (`CX_WORLDS` filters by tag
//! prefix). Arm names are [`arm`]'s match arms; an unknown name panics.
//!
//! Protects: nothing by itself (a measurement, `#[ignore]`d); it asserts only
//! that each world has river cells to walk, settlements and a volcano table.
#![allow(dead_code)]

// Ruling KH (test trim): `params` is compiled once, in this binary's main.rs, from `params.rs`.
use crate::params;

use cartalith_civ::landmark::{self, LandmarkInputs, LandmarkSettings};
use cartalith_engine::{generate_terrain, WorldParams, WorldState};
use cartalith_terrain::volcano_attr;

// The Archipelago archetype's five sliders `[continentality, fragmentation, tectonic energy, ocean depth, hotspot density]`, the same values as `mountain_relief_civ.rs`.
const ARCHIPELAGO: [f64; 5] = [0.15, 0.90, 0.80, 0.30, 0.50];

/// The VA-0 census worlds (`cartalith-godot/tests/volcano_appearance.rs`'
/// `WORLDS`): (tag, seed, archetype).
const WORLDS: [(&str, i32, Option<[f64; 5]>); 6] = [
    ("s71077345_classic", 71077345, None),
    ("s24601_archipelago", 24601, Some(ARCHIPELAGO)),
    ("s314159_classic", 314159, None),
    ("s483920_classic", 483920, None),
    ("s246371_classic", 246371, None),
    // VA-6's fifth world (the brief's): `lava_flows.rs`' Hawaii-like seed 8.
    ("s8_hawaii", 8, Some(HAWAII_LIKE)),
];

/// `cartalith-godot/tests/render_it/lava_flows.rs`' `HAWAII_LIKE`, quoted: the World
/// Structure model with little continent, much fragmentation, low tectonic
/// energy, a deep ocean and the hotspot density at its top.
const HAWAII_LIKE: [f64; 5] = [0.05, 0.85, 0.25, 0.85, 1.0];

/// The app's parameters for one census world (2048 x 1311, 800 km, sea 0.42,
/// as `volcano_appearance.rs` generates them), then the arm's change.
fn world_params(seed: i32, arche: Option<[f64; 5]>, arm_name: &str) -> WorldParams {
    let mut p = params::defaults();
    p.gw = 2048;
    p.gh = 1311;
    p.tect.seed = seed;
    p.map_width_km = 800.0;
    p.sea_level = 0.42;
    if let Some(k) = arche {
        p.world_structure = cartalith_engine::WorldStructureParams {
            enabled: true,
            continentality: k[0],
            fragmentation: k[1],
            tectonic_energy: k[2],
            ocean_depth: k[3],
            hotspot_density: k[4],
        };
    }
    arm(&mut p, arm_name);
    p
}

/// One arm: the app's defaults (`app`) or the app with one Ruling CX switch
/// turned back. Panics on a name it does not know, so a typo cannot measure
/// the app twice under two names.
fn arm(p: &mut WorldParams, name: &str) {
    match name {
        "app" => {}
        // The app before Ruling CX item 1.
        "no_morph" => p.volc.morphometry = false,
        // The app before Ruling CX item 4 (the grid-aware cinder law). The
        // trial's two floors (2.5 and 2.0 cells) are recorded in `STATUS.md`.
        "no_cinder_law" => p.volc.cinder_grid_law = false,
        // The app before Ruling CX item 6 (active craters may pool).
        "wet_active" => p.volc.dry_active_craters = false,
        // The app before Ruling DB item 3 (the top back at 1).
        "old_ceiling" => p.tect.high_ceiling = false,
        // The app before Ruling DB item 2 (no lava benches).
        "no_bench" => p.volc.lava_bench = false,
        // VA-6: the app before its two built kinds, or without one of them.
        "no_kinds" => {
            p.volc.kind_dome = false;
            p.volc.kind_maar = false;
        }
        "no_dome" => p.volc.kind_dome = false,
        "no_maar" => p.volc.kind_maar = false,
        // Owner Ruling DJ (2026-10-25): the app before it (its four kinds
        // off: the caldera age rule, the maar, the supervolcano, the flood
        // basalt), and that world with exactly one of them back on.
        "pre_dj" => pre_dj(p),
        "dj_caldera" => {
            pre_dj(p);
            p.volc.kind_caldera = true;
        }
        "dj_maar" => {
            pre_dj(p);
            p.volc.kind_maar = true;
        }
        "dj_super" => {
            pre_dj(p);
            p.volc.kind_supervolcano = true;
        }
        "dj_flood" => {
            pre_dj(p);
            p.volc.kind_flood_basalt = true;
        }
        // Measurement only: the supervolcano placed at the most interior
        // continental ground when no hotspot rule admits one.
        "super_forced" => {
            p.volc.kind_supervolcano = true;
            p.volc.kinds_force_rare = true;
        }
        // The "Volcano leftovers" row (2026-12-13): the app with both of
        // its switches off (the elliptical caldera, the eight-bearing maar
        // sites -- the app before the row), or with one of them off.
        "pre_left" => {
            p.volc.super_scalloped_rim = false;
            p.volc.maar_water_sites = false;
        }
        "no_rim" => p.volc.super_scalloped_rim = false,
        "no_maar_water" => p.volc.maar_water_sites = false,
        // R1.5 C-2: the app with the causal tail (rivers last, ice on its own climate).
        "causal_tail" => p.causal_tail = true,
        // R1.5 step C-5: the app with its volcanoes weathered by their own years (off in the app until OG-2).
        "aged" => p.volc.age_weathering = true,
        other => panic!("unknown arm {other:?}"),
    }
}

/// The app before owner Ruling DJ: its four kinds off.
fn pre_dj(p: &mut WorldParams) {
    p.volc.kind_caldera = false;
    p.volc.kind_maar = false;
    p.volc.kind_supervolcano = false;
    p.volc.kind_flood_basalt = false;
}

/// RV-1's three B8 guards (`mountain_relief_civ.rs`' `b8`, copied):
/// `(ocean cells on river paths, % of path cells that are lake, 1-3-cell lakes, path cells, lakes)`.
fn b8(ws: &WorldState, class: &[u8], gw: usize, gh: usize, km: f64) -> (usize, f64, usize, usize, usize) {
    let (Some(order), Some(ch)) = (ws.stream_order.as_ref(), ws.channels.as_ref()) else {
        return (0, f64::NAN, 0, 0, 0);
    };
    let rivers = cartalith_hydrology::river_entities(
        order,
        &ch.recv,
        &ws.flow_discharge,
        &ws.field,
        gw,
        gh,
        1,
        cartalith_hydrology::river_flow_thresh(gw, gh, gw, km),
        cartalith_hydrology::river_width_scale_k(km),
        false,
    );
    let (mut cells, mut ocean, mut lake) = (0usize, 0usize, 0usize);
    for r in &rivers {
        for &(x, y) in r.pts.iter().take(r.pts.len().saturating_sub(1)) {
            let i = y as usize * gw + x as usize;
            cells += 1;
            match class[i] {
                1 => ocean += 1,
                2 => lake += 1,
                _ => {}
            }
        }
    }
    let mut seen = vec![false; gw * gh];
    let (mut small, mut lakes, mut stack) = (0usize, 0usize, Vec::new());
    for s0 in 0..gw * gh {
        if class[s0] != 2 || seen[s0] {
            continue;
        }
        seen[s0] = true;
        stack.push(s0);
        let mut k = 0usize;
        while let Some(i) = stack.pop() {
            k += 1;
            let (x, y) = (i % gw, i / gw);
            for j in [(x > 0).then(|| i - 1), (x + 1 < gw).then(|| i + 1), (y > 0).then(|| i - gw), (y + 1 < gh).then(|| i + gw)]
                .into_iter()
                .flatten()
            {
                if class[j] == 2 && !seen[j] {
                    seen[j] = true;
                    stack.push(j);
                }
            }
        }
        lakes += 1;
        if k <= 3 {
            small += 1;
        }
    }
    (ocean, 100.0 * lake as f64 / cells.max(1) as f64, small, cells, lakes)
}

/// Every land cell's drainage outlet on the routing surface the app routes
/// over (`terrain_streak_spike.rs`' `outlets`, copied): follow the D8
/// receivers until a cell with none or a sea cell. `usize::MAX` for a sea
/// cell itself.
fn outlets(ws: &WorldState, gw: usize, gh: usize, world: bool) -> Vec<usize> {
    let sea = ws.sea_level;
    let route = cartalith_hydrology::build_routing_surface(&ws.field, gw, gh, sea, world);
    let recv = cartalith_hydrology::flow_receivers(&route, gw, gh, world);
    let n = gw * gh;
    let mut out = vec![usize::MAX - 1; n];
    let mut path = Vec::new();
    for s in 0..n {
        if (ws.field[s] as f64) < sea {
            out[s] = usize::MAX;
            continue;
        }
        if out[s] != usize::MAX - 1 {
            continue;
        }
        path.clear();
        let mut c = s;
        let end = loop {
            if out[c] != usize::MAX - 1 {
                break if out[c] == usize::MAX { c } else { out[c] };
            }
            path.push(c);
            let r = recv[c];
            if r < 0 {
                break c;
            }
            let r = r as usize;
            if (ws.field[r] as f64) < sea {
                break r;
            }
            c = r;
        };
        for &q in &path {
            out[q] = end;
        }
    }
    out
}

/// The app's default auto-populate chain to placed settlements
/// (`mountain_relief_civ.rs`' `settlements`, copied).
fn settlements(ws: &WorldState, p: &WorldParams, wb: &cartalith_civ::WaterBodies) -> Vec<(usize, usize)> {
    towns(ws, p, wb, &[]).placed
}

/// What the placement chain read and made, for [`town_trace`].
struct Towns {
    /// The settlements, in rank order.
    placed: Vec<(usize, usize)>,
    /// The seeds the placement took, best first, and the score of the first it left out (`None` when it took them all).
    seeds: Vec<cartalith_civ::SettlementSeed>,
    cut: Option<f32>,
    /// The suppression radius between seeds, cells.
    supp_r: f64,
    /// Every raster the suitability reads, by name in the order they are made, and the suitability last.
    rasters: Vec<(&'static str, Vec<f32>)>,
    /// The suitability's own terms at each cell asked for.
    terms: Vec<cartalith_civ::SuitExplanation>,
}

/// The chain itself. `explain`: cells whose suitability is taken apart ([`cartalith_civ::explain_settlement_suitability`]).
fn towns(ws: &WorldState, p: &WorldParams, wb: &cartalith_civ::WaterBodies, explain: &[(usize, usize)]) -> Towns {
    let (gw, gh, world, sea, km) = (p.gw, p.gh, p.world, ws.sea_level, p.map_width_km);
    let opts = &p.civ;
    let want = opts.want_counts();
    let biome = cartalith_civ::build_biome_raster(&wb.classification, &ws.temperature, &ws.rainfall);
    let soil_slope = cartalith_civ::build_slope_field(&ws.field, gw, gh, world);
    let lith = cartalith_civ::build_lithology(&ws.field, &ws.age_field, &ws.volcanic_field, &ws.crust_field, &ws.resistance_field, &ws.rainfall, sea);
    let soil = cartalith_civ::build_soil_fertility(&lith, &ws.temperature, &ws.rainfall, &soil_slope, &ws.age_field);
    let thresh_flow = cartalith_hydrology::river_flow_thresh(gw, gh, gw, km);
    let water = cartalith_civ::build_water_access(&ws.flow_discharge, &ws.field, gw, gh, sea, thresh_flow, false);
    let cap = cartalith_civ::build_carrying_capacity(&soil, &water, Some(&biome), &ws.temperature, &ws.field, sea, 0.0, None);
    let resources = cartalith_civ::build_resource_potentials(
        &lith, Some(&ws.boundary_type), Some(&ws.shear_field), Some(&ws.flow_discharge), Some(&biome), &ws.field, &ws.rainfall, &ws.age_field, gw, gh, sea,
        Some(&ws.volcanic_field), true, false, false,
    );
    let raw_slope = cartalith_civ::build_raw_slope_field(&ws.field, gw, gh, world);
    let corridors = cartalith_civ::build_route_corridors(&ws.field, &raw_slope, Some(&ws.flow_discharge), gw, gh, sea, world, thresh_flow);
    let landmass = cartalith_civ::build_landmass_quality(&ws.field, Some(&cap), gw, gh, sea, world);
    let coast_reach = cartalith_civ::build_coast_reach(&cartalith_terrain::vector::trace_coastline(&ws.field, gw, gh, sea), &wb.classification, gw, gh);
    let flood = cartalith_civ::build_flood_field(&ws.field, &ws.flow_discharge, &raw_slope, gw, gh, sea);
    let (river_order, river_polys) =
        cartalith_civ::fresh_river_network(&ws.field, &ws.flow_discharge, gw, gh, sea, world, p.river_density, km, ws.integrated_drainage);
    let river_reach = cartalith_civ::build_river_reach(&river_polys, &river_order, gw, gh);
    let ctx = cartalith_civ::SuitabilityCtx {
        water_bodies: Some(&wb.classification),
        corridor: Some(&corridors),
        landmass: Some(&landmass.quality),
        flow: Some(&ws.flow_discharge),
        river_reach: Some(&river_reach),
        coast_reach: Some(&coast_reach),
        river_front: None,
        confluence: None,
        resources: Some(&resources),
        rain: Some(&ws.rainfall),
        flood: Some(&flood),
        slope_raw: Some(&raw_slope),
        flow_thresh: thresh_flow,
    };
    let suit = cartalith_civ::build_settlement_suitability(&soil, &water, &cap, &ws.field, &soil_slope, gw, gh, sea, Some(&ctx));
    let (thresh, supp_r) = match want {
        Some(w) => cartalith_civ::civ_want_counts_seed_params(gw, w.iter().sum()),
        None => (opts.seed_thresh, (gw as f64 / opts.seed_suppress_div.max(1.0)).floor().max(6.0)),
    };
    let seeds = cartalith_civ::find_settlement_seeds(&suit, gw, gh, thresh, supp_r);
    let placements = cartalith_civ::place_settlements_with_counts(
        &seeds, &suit, &ws.field, &wb.classification, &wb.fill_level, gw, gh, sea, world, opts.factions.max(1), &flood, &ws.flow_discharge, thresh_flow, km, want,
    );
    // The placement's own cap (`place_settlements_on_rivers`).
    let most = want.map_or((((gw * gh) as f64 / 65536.0 * 20.0) as i64).clamp(8, 40) as usize, |w| w.iter().sum());
    let terms = explain.iter().map(|&(x, y)| cartalith_civ::explain_settlement_suitability(&soil, &water, &cap, &ws.field, &soil_slope, gw, gh, sea, Some(&ctx), x, y)).collect();
    let class = wb.classification.iter().map(|&c| c as f32).collect();
    let mines = (0..gw * gh)
        .map(|i| [&resources.copper, &resources.tin, &resources.iron, &resources.gold, &resources.salt, &resources.timber, &resources.lead, &resources.silver, &resources.gems].iter().map(|r| r[i]).sum())
        .collect();
    Towns {
        placed: placements.iter().map(|s| (s.x, s.y)).collect(),
        cut: seeds.get(most).map(|s| s.score),
        seeds: seeds.into_iter().take(most).collect(),
        supp_r,
        terms,
        rasters: vec![
            ("height", ws.field.to_vec()), ("rain", ws.rainfall.to_vec()), ("temperature", ws.temperature.to_vec()), ("flow", ws.flow_discharge.to_vec()),
            ("lakes", class), ("soil", soil), ("water access", water), ("carrying capacity", cap), ("ores and timber", mines), ("corridors", corridors),
            ("landmass", landmass.quality), ("coast reach", coast_reach), ("flood", flood), ("river reach", river_reach), ("suitability", suit),
        ],
    }
}

/// Placed landmark count per kind, the full default pass
/// (`mountain_relief_civ.rs`' `landmarks`, with the volcano table attached
/// as the shell attaches it).
fn landmarks(ws: &WorldState, p: &WorldParams, wb: &cartalith_civ::WaterBodies) -> std::collections::BTreeMap<String, usize> {
    let mut inp = LandmarkInputs::new(&ws.field, p.gw, p.gh, ws.sea_level, p.world, p.map_width_km);
    inp.peak_m = p.peak_m;
    inp.flow = Some(&ws.flow_discharge);
    inp.channel = ws.channels.as_ref().map(|c| c.chan.as_slice());
    inp.recv = ws.channels.as_ref().map(|c| c.recv.as_slice());
    inp.order = ws.stream_order.as_deref();
    inp.water = Some(&wb.classification);
    inp.volcanism = Some(&ws.volcanic_field);
    inp.volcanoes = ws.volcanoes.as_deref().map(|v| v.as_slice());
    let rock = landmark::RockView::for_world(ws, p).ok();
    inp.rock = rock.as_ref();
    let r = landmark::generate(&inp, &LandmarkSettings::default(), p.tect.seed as u64);
    r.funnels.iter().filter(|f| f.placed > 0).map(|f| (f.kind.to_string(), f.placed)).collect()
}

/// The summit zone of an edifice as a fraction of its radius: the region the
/// Ruling CO pit fill leaves alone (`edifice_pits::SUMMIT_T`) or the crater
/// rim with a quarter's margin, whichever is wider. A measurement region, the
/// same one item 6's dry-crater step and item 5's crater-lake colour use.
fn crater_zone_t(e: &cartalith_terrain::PlacedEdifice) -> f64 {
    // A flood basalt has no crater (`volcano_attr::summit_zone_t`).
    if e.kind == Some(cartalith_terrain::EdificeKind::FloodBasalt) {
        return 0.0;
    }
    let rim = volcano_attr::zones(e).map_or(0.0, |z| z.1);
    (rim * 1.25).max(cartalith_terrain::edifice_pits::SUMMIT_T)
}

/// Lake cells (`class == 2`) inside the summit zone of the edifices in each
/// activity state (active, dormant, extinct), each cell counted for the
/// edifice owning it by the stamp's rule (`volcano_attr::owner_of`); and the
/// count of edifices per state.
fn crater_lakes(vt: &[cartalith_terrain::PlacedEdifice], class: &[u8], gw: usize, gh: usize) -> ([usize; 3], [usize; 3]) {
    let (mut cells, mut count) = ([0usize; 3], [0usize; 3]);
    for e in vt {
        count[volcano_attr::activity(e) as usize] += 1;
    }
    let idx = volcano_attr::VolcanoIndex::new(vt, gw, gh);
    for i in 0..gw * gh {
        if class[i] != 2 {
            continue;
        }
        let Some(h) = idx.winner_at((i % gw) as f64, (i / gw) as f64) else { continue };
        if h.t < crater_zone_t(h.edifice) {
            cells[volcano_attr::activity(h.edifice) as usize] += 1;
        }
    }
    (cells, count)
}

/// The 1-3-cell lakes (4-connected, as [`b8`] counts them) by where their
/// first cell lies: `(in an edifice's summit zone, elsewhere on an edifice
/// disc, off every edifice)` -- so a change in the small-lake count can be
/// attributed to craters, flanks or the rest of the world.
fn small_lakes_by_place(vt: &[cartalith_terrain::PlacedEdifice], class: &[u8], gw: usize, gh: usize) -> (usize, usize, usize) {
    let idx = volcano_attr::VolcanoIndex::new(vt, gw, gh);
    let mut seen = vec![false; gw * gh];
    let (mut summit, mut flank, mut off, mut stack) = (0usize, 0usize, 0usize, Vec::new());
    for s0 in 0..gw * gh {
        if class[s0] != 2 || seen[s0] {
            continue;
        }
        seen[s0] = true;
        stack.push(s0);
        let mut k = 0usize;
        while let Some(i) = stack.pop() {
            k += 1;
            let (x, y) = (i % gw, i / gw);
            for j in [(x > 0).then(|| i - 1), (x + 1 < gw).then(|| i + 1), (y > 0).then(|| i - gw), (y + 1 < gh).then(|| i + gw)]
                .into_iter()
                .flatten()
            {
                if class[j] == 2 && !seen[j] {
                    seen[j] = true;
                    stack.push(j);
                }
            }
        }
        if k > 3 {
            continue;
        }
        match idx.winner_at((s0 % gw) as f64, (s0 / gw) as f64) {
            Some(h) if h.t < crater_zone_t(h.edifice) => summit += 1,
            // A flood basalt is a background province, not an edifice's
            // flank (Ruling DJ item 4): its ground counts as off.
            Some(h) if h.edifice.kind == Some(cartalith_terrain::EdificeKind::FloodBasalt) => off += 1,
            Some(_) => flank += 1,
            None => off += 1,
        }
    }
    (summit, flank, off)
}

/// VA-6's per-kind census from the FINAL field and the volcano table: per
/// dome its height over the ground around it (`H`, the disc maximum minus
/// the median of the ring 1.0-1.6 radii out) over its width; per maar the
/// crater's diameter, its floor's depth below that ring, and the lake cells
/// inside the crater (`class == 2`); per caldera (an arc stratocone without
/// a recorded crater) its diameter and lake cells. Printed as `VA6` lines.
fn va6_census(tag: &str, arm: &str, ws: &WorldState, base: Option<&WorldState>, class: &[u8], gw: usize, gh: usize, km: f64, peak_m: f64) {
    use cartalith_terrain::{volcano_attr as va, EdificeKind, PlacedEdifice};
    let Some(vt) = ws.volcanoes.as_deref() else { return };
    let kpc = km / gw as f64;
    let m_per_unit = peak_m / (1.0 - ws.sea_level).max(1e-6);
    let cells_in = |e: &PlacedEdifice, t0: f64, t1: f64| {
        let rr = e.r * t1;
        let mut cells = Vec::new();
        for y in ((e.cy - rr).floor().max(0.0) as usize)..=((e.cy + rr).ceil() as usize).min(gh - 1) {
            for x in ((e.cx - rr).floor().max(0.0) as usize)..=((e.cx + rr).ceil() as usize).min(gw - 1) {
                let t = (x as f64 - e.cx).hypot(y as f64 - e.cy) / e.r;
                if t >= t0 && t <= t1 {
                    cells.push(y * gw + x);
                }
            }
        }
        cells
    };
    let ring_med = |e: &PlacedEdifice, t0: f64, t1: f64| {
        let mut v: Vec<f32> = cells_in(e, t0, t1).iter().map(|&i| ws.field[i]).collect();
        v.sort_by(|a, b| a.total_cmp(b));
        v.get(v.len() / 2).map(|&x| x as f64)
    };
    let (mut nd, mut nm, mut nc) = (0, 0, 0);
    for (k, e) in vt.iter().enumerate() {
        match e.kind {
            Some(EdificeKind::Dome) => {
                nd += 1;
                // The dome's own relief: the largest rise over the first
                // arm's field inside its disc (a ring median on a flank
                // reads the slope, not the dome).
                let h_m = match base {
                    Some(b) => cells_in(e, 0.0, 1.0).iter().map(|&i| (ws.field[i] - b.field[i]) as f64).fold(f64::MIN, f64::max) * m_per_unit,
                    None => f64::NAN,
                };
                let w_km = 2.0 * e.r * kpc;
                println!("VA6 {tag} {arm} dome #{k} at ({:.0},{:.0}) W {:.2} km H {:.0} m H/W {:.3} {} {:.0} yr", e.cx, e.cy, w_km, h_m, h_m / (w_km * 1000.0), va::activity(e).key(), va::years(e));
            }
            Some(EdificeKind::Maar) => {
                nm += 1;
                let crater_t = 1.0 / cartalith_terrain::volcano_kinds::MAAR_OUTER;
                let inner = cells_in(e, 0.0, crater_t);
                // Depth below grade: the deepest cut under the first arm's
                // field inside the crater; the ring's relief over the first
                // arm's ground; the ground's own fall across the crater.
                let (depth, fall) = match base {
                    Some(b) => {
                        let d = inner.iter().map(|&i| (b.field[i] - ws.field[i]) as f64).fold(f64::MIN, f64::max) * m_per_unit;
                        let hi = inner.iter().map(|&i| b.field[i] as f64).fold(f64::MIN, f64::max);
                        let lo = inner.iter().map(|&i| b.field[i] as f64).fold(f64::MAX, f64::min);
                        (d, (hi - lo) * m_per_unit)
                    }
                    None => (f64::NAN, f64::NAN),
                };
                let _ = ring_med;
                let lake = inner.iter().filter(|&&i| class[i] == 2).count();
                println!("VA6 {tag} {arm} maar #{k} at ({:.0},{:.0}) D {:.2} km depth {depth:.0} m below grade (ground falls {fall:.0} m across it), lake cells {lake} of {} {:?} {}", e.cx, e.cy, 2.0 * e.r * crater_t * kpc, inner.len(), e.setting, va::activity(e).key());
            }
            Some(EdificeKind::Strato) if e.crater.is_none() => {
                nc += 1;
                let rim = va::zones(e).map_or(0.0, |z| z.1);
                let inner = cells_in(e, 0.0, rim);
                let lake = inner.iter().filter(|&&i| class[i] == 2).count();
                // Ruling DJ item 1: the diameter against the cited 1.6-24 km
                // ("1 to 15 miles", USGS, research §2.2), flagged above it.
                let d_km = 2.0 * e.r * rim * kpc;
                let flag = if d_km > 24.0 { " ABOVE-CITED-24km" } else { "" };
                println!("VA6 {tag} {arm} caldera #{k} {:?} D {d_km:.1} km{flag} (edifice R {:.1} km), lake cells {lake} of {}, {} {:.0} yr", e.setting, e.r * kpc, inner.len(), va::activity(e).key(), va::years(e));
            }
            Some(EdificeKind::Supervolcano) => {
                // Ruling DJ item 3: the caldera (rim) and the apron (the row's
                // radius), the lake cells in each, and the height moved under
                // it against the first arm.
                let rim = va::zones(e).map_or(0.0, |z| z.1);
                let cal = cells_in(e, 0.0, rim);
                let apron = cells_in(e, rim, 1.0);
                let lake_c = cal.iter().filter(|&&i| class[i] == 2).count();
                let lake_a = apron.iter().filter(|&&i| class[i] == 2).count();
                let (lo, hi) = match base {
                    Some(b) => cells_in(e, 0.0, 1.0).iter().map(|&i| (ws.field[i] - b.field[i]) as f64 * m_per_unit).fold((f64::MAX, f64::MIN), |(l, h), d| (l.min(d), h.max(d))),
                    None => (f64::NAN, f64::NAN),
                };
                println!("VA6 {tag} {arm} supervolcano #{k} at ({:.0},{:.0}) caldera semi-major {:.1} km, apron reach {:.1} km, lake cells caldera {lake_c} of {} apron {lake_a} of {}, height moved {lo:.0}..{hi:.0} m, {} {:.0} yr", e.cx, e.cy, e.r * rim * kpc, e.r * kpc, cal.len(), apron.len(), va::activity(e).key(), va::years(e));
            }
            Some(EdificeKind::FloodBasalt) => {
                let land = cells_in(e, 0.0, 1.0).iter().filter(|&&i| ws.field[i] as f64 >= ws.sea_level).count();
                println!("VA6 {tag} {arm} flood_basalt #{k} at ({:.0},{:.0}) R {:.0} km, land cells {land} ({:.0} km^2), {} {:.0} yr", e.cx, e.cy, e.r * kpc, land as f64 * kpc * kpc, va::activity(e).key(), va::years(e));
            }
            _ => {}
        }
    }
    println!("VA6 {tag} {arm} rows {} domes {nd} maars {nm} calderas {nc}", vt.len());
}

/// The table's co-occurrence, per world: edifices by setting/kind/activity;
/// arc stratocones the caldera age rule admits; rift scoria cones within 30
/// km of a rift shield's flank; hotspot edifices on continental crust (the
/// supervolcano rule's candidates). A measurement of the table, so the
/// placement rules can be checked against the owner's notes.
fn cooccurrence(tag: &str, ws: &WorldState, gw: usize, km: f64) {
    use cartalith_terrain::{volcano_attr as va, EdificeKind, VolcanicSetting};
    let Some(vt) = ws.volcanoes.as_deref() else { return };
    let kpc = km / gw as f64;
    let mut by = std::collections::BTreeMap::new();
    for e in vt {
        *by.entry(format!("{}/{}/{}", va::setting_key(e.setting), e.kind.map_or("-", |k| k.key()), va::activity(e).key())).or_insert(0usize) += 1;
    }
    let old_arc = vt.iter().filter(|e| cartalith_terrain::volcano_kinds::is_caldera_cone(e)).count();
    let rift_cinder: Vec<_> = vt.iter().filter(|e| e.setting == VolcanicSetting::Rift && e.kind == Some(EdificeKind::Cinder)).collect();
    let near_shield = rift_cinder
        .iter()
        .filter(|c| vt.iter().any(|s| s.setting == VolcanicSetting::Rift && s.kind == Some(EdificeKind::Shield) && (s.cx - c.cx).hypot(s.cy - c.cy) * kpc <= 30.0 + s.r * kpc))
        .count();
    let hot_cont = vt
        .iter()
        .filter(|e| {
            let i = (e.cy as usize) * gw + e.cx as usize;
            e.setting == VolcanicSetting::Hotspot && i < ws.crust_field.len() && ws.crust_field[i] > 0.0
        })
        .count();
    println!("COOC {tag} {by:?} | old arc strato (caldera rule) {old_arc} | rift cinder {} of which within 30 km of a rift shield's flank {near_shield} | hotspot edifices on continental crust {hot_cont}", rift_cinder.len());
}

/// Cells whose height moved by more than 1 m against the first arm, the
/// land cells that became sea or sea that became land, and the lake cells
/// gained and lost: what an arm changed, wherever it was.
fn moved(ws0: &WorldState, ws: &WorldState, class0: &[u8], class: &[u8], peak_m: f64) -> String {
    let mpu = peak_m / (1.0 - ws.sea_level).max(1e-6);
    let n = ws.field.len();
    let mut mv = 0usize;
    let (mut l2s, mut s2l, mut lk_gain, mut lk_loss) = (0usize, 0usize, 0usize, 0usize);
    for i in 0..n {
        if ((ws.field[i] - ws0.field[i]) as f64).abs() * mpu > 1.0 {
            mv += 1;
        }
        let (a, b) = (ws0.field[i] as f64 >= ws0.sea_level, ws.field[i] as f64 >= ws.sea_level);
        l2s += usize::from(a && !b);
        s2l += usize::from(!a && b);
        lk_gain += usize::from(class0[i] != 2 && class[i] == 2);
        lk_loss += usize::from(class0[i] == 2 && class[i] != 2);
    }
    format!("moved>1m {mv} cells, land->sea {l2s} sea->land {s2l}, lake cells +{lk_gain} -{lk_loss}, sea {:.5} vs {:.5}", ws.sea_level, ws0.sea_level)
}

/// The 64-bit FNV-1a digest of the little-endian bytes of `v`'s floats (offset basis 0xcbf29ce484222325, prime 0x100000001b3), the field fingerprint the `CX` line prints [recalled].
fn fnv(v: &[f32]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for x in v {
        for b in x.to_bits().to_le_bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(0x100_0000_01b3);
        }
    }
    h
}

/// Protects: nothing. An `#[ignore]`d measurement with no assertion: for the VA-0 census worlds and each arm named by `CX_ARMS`
/// (default `no_morph,app`) it prints the `CX` lines of the module doc, to be read against the bars there.
#[test]
#[ignore = "generates ten 2048x1311 worlds and runs the civ chain; run explicitly with --release"]
fn volcano_cx_bars() {
    let arms_s = std::env::var("CX_ARMS").unwrap_or_else(|_| "no_morph,app".to_string());
    let arms: Vec<&str> = arms_s.split(',').collect();
    let only = std::env::var("CX_WORLDS").ok();
    for &(tag, seed, arche) in &WORLDS {
        if let Some(o) = &only
            && !o.split(',').any(|t| tag.starts_with(t))
        {
            continue;
        }
        let mut first: Option<(Vec<(usize, usize)>, std::collections::BTreeMap<String, usize>, Vec<usize>, usize)> = None;
        // The first arm's world and water classes, for `moved`.
        let mut base: Option<(WorldState, Vec<u8>)> = None;
        for &a in &arms {
            let p = world_params(seed, arche, a);
            let t0 = std::time::Instant::now();
            let ws = generate_terrain(&p);
            let gen_s = t0.elapsed().as_secs_f64();
            let (gw, gh) = (p.gw, p.gh);
            let wb = cartalith_civ::build_water_bodies(&ws.field, gw, gh, ws.sea_level, p.world, Some(&ws.rainfall));
            let (ocean, lake_pct, small, cells, lakes) = b8(&ws, &wb.classification, gw, gh, p.map_width_km);
            assert!(cells > 0, "{tag} {a}: B8 walked no river cells");
            let st = settlements(&ws, &p, &wb);
            assert!(!st.is_empty(), "{tag} {a}: no settlements");
            let lm = landmarks(&ws, &p, &wb);
            let oc = outlets(&ws, gw, gh, p.world);
            let vt = ws.volcanoes.as_deref().expect("the app records a volcano table");
            let (cl, cnt) = crater_lakes(vt, &wb.classification, gw, gh);
            let (ss, sf, so) = small_lakes_by_place(vt, &wb.classification, gw, gh);
            va6_census(tag, a, &ws, base.as_ref().map(|b| &b.0), &wb.classification, gw, gh, p.map_width_km, p.peak_m);
            let mv = match &base {
                None => {
                    cooccurrence(tag, &ws, gw, p.map_width_km);
                    String::new()
                }
                Some((ws0, c0)) => format!(" | {}", moved(ws0, &ws, c0, &wb.classification, p.peak_m)),
            };
            let cmp = match &first {
                None => String::new(),
                Some((st0, lm0, oc0, small0)) => {
                    let near = st.iter().filter(|&&(x, y)| st0.iter().any(|&(a, b)| (x as f64 - a as f64).hypot(y as f64 - b as f64) <= 3.0)).count() as f64 / st.len() as f64;
                    let (mut same, mut nr, mut tot) = (0usize, 0usize, 0usize);
                    for i in 0..gw * gh {
                        if oc0[i] != usize::MAX && oc[i] != usize::MAX {
                            tot += 1;
                            same += usize::from(oc0[i] == oc[i]);
                            let (ax, ay, bx, by) = ((oc0[i] % gw) as i64, (oc0[i] / gw) as i64, (oc[i] % gw) as i64, (oc[i] / gw) as i64);
                            nr += usize::from((ax - bx).abs() <= 5 && (ay - by).abs() <= 5);
                        }
                    }
                    let keys: std::collections::BTreeSet<&String> = lm0.keys().chain(lm.keys()).collect();
                    let lmd = keys
                        .iter()
                        .filter(|k| lm0.get(**k) != lm.get(**k))
                        .map(|k| format!("{}:{}->{}", k, lm0.get(*k).copied().unwrap_or(0), lm.get(*k).copied().unwrap_or(0)))
                        .collect::<Vec<_>>()
                        .join(" ");
                    format!(
                        " | vs first: small x{:.2} outlets exact {:.2}% within5 {:.2}% settlements within3 {:.3} landmarks [{}]",
                        small as f64 / (*small0).max(1) as f64,
                        100.0 * same as f64 / tot.max(1) as f64,
                        100.0 * nr as f64 / tot.max(1) as f64,
                        near,
                        lmd
                    ) + &mv
                }
            };
            println!(
                "CX {tag} {a:<10} gen {gen_s:.2}s fnv {:016x} | B8 ocean {ocean} lake% {lake_pct:.3} small {small} (path {cells}) lakes {lakes} (small summit/flank/off {ss}/{sf}/{so}) | settlements {} | landmarks {} | volcanoes act/dorm/ext {}/{}/{} crater-lake cells {}/{}/{}{cmp}",
                fnv(&ws.field),
                st.len(),
                lm.values().sum::<usize>(),
                cnt[0],
                cnt[1],
                cnt[2],
                cl[0],
                cl[1],
                cl[2]
            );
            if first.is_none() {
                first = Some((st, lm, oc, small));
                base = Some((ws, wb.classification));
            }
        }
    }
}

/// **Why the towns move when volcanoes age** (owner Ruling LC item 30: they may follow changed ground, once that is traced).
/// For each `CX_WORLDS` world, the app with the ageing off and on:
/// - `TT stage`: every raster the placement reads, in the order they are made: the land cells that differ and by how much
///   (heights in metres), so the first that changes is seen;
/// - `TT mix`: the switch-off world given the switch-on world's height, then its rivers' discharge too, then its climate too:
///   how many of the switch-on world's towns each makes, within 3 cells. A cause outside the three would leave the last short;
/// - `TT cascade`: the sites that are not one (within 3 cells) in the other world, joined where one stands within the
///   placement's suppression radius of another. The placement takes sites best first and each one shuts out its neighbours,
///   so in such a group only the best changed site needs a cause of its own; the rest follow from it. That site is printed
///   with its two scores, the term that moved most, and what changed within 3 cells: height over 1 m, shore or lake, river
///   cells. `RANK`: that site has the same score in both worlds and the other world's last place went to one as good or better;
///   `NONE`: the same score and no such reason, which would be a fault;
/// - `TT site`: every site of the group;
/// - `TT town`: towns whose site stayed and which stand elsewhere, with what changed inside the reach the town is snapped in.
/// - `TT ground`: how much of the land that moved over 1 m lies on a volcano, and where the most moved;
/// - `TT refill`: caldera floors the coast hold lifted back over the sea, in each world.
///
/// Protects: nothing by itself (a measurement); it asserts that the full mix gives the switch-on world's towns exactly, or the trace
/// would be missing an input. `CX_RESOLVED=1`: with the app's own peak and archetype tectonics. Run: `CX_WORLDS=s8_hawaii,s246371 cargo test --release -p cartalith-civ --test civ_it town_trace -- --ignored --nocapture`.
#[test]
#[ignore = "generates four worlds a tag and runs the civ chain; run explicitly with --release"]
fn town_trace() {
    let only = std::env::var("CX_WORLDS").ok();
    for &(tag, seed, arche) in WORLDS.iter().filter(|w| only.as_ref().is_none_or(|o| o.split(',').any(|t| w.0.starts_with(t)))) {
        // `CX_RESOLVED`: the world the app makes, its archetype's tectonics and its peak resolved, which `volcano_cx_bars` leaves
        // out (so an archipelago's towns there are of a world no user gets).
        let params = |arm: &str| {
            let mut p = world_params(seed, arche, arm);
            if std::env::var("CX_RESOLVED").is_ok() {
                if arche.is_some() {
                    cartalith_engine::apply_world_structure_derivation(&mut p);
                }
                cartalith_engine::resolve_peak(&mut p);
            }
            p
        };
        let p = params("app");
        let (gw, gh, world) = (p.gw, p.gh, p.world);
        let water = |ws: &WorldState| cartalith_civ::build_water_bodies(&ws.field, gw, gh, ws.sea_level, world, Some(&ws.rainfall));
        let (a, b) = (generate_terrain(&p), generate_terrain(&params("aged")));
        let (wa, wb) = (water(&a), water(&b));
        let (ta, tb) = (towns(&a, &p, &wa, &[]), towns(&b, &p, &wb, &[]));
        let near = |v: &[(usize, usize)], x: usize, y: usize| v.iter().any(|&(q, r)| (q as f64 - x as f64).hypot(r as f64 - y as f64) <= 3.0);
        let mpu = p.peak_m / (1.0 - a.sea_level);
        println!("TT {tag}: {} towns off, {} on, {} of these within 3 cells of one off; sea {:.6} and {:.6}", ta.placed.len(), tb.placed.len(), tb.placed.iter().filter(|&&(x, y)| near(&ta.placed, x, y)).count(), a.sea_level, b.sea_level);
        let land: Vec<usize> = (0..gw * gh).filter(|&i| a.field[i] as f64 >= a.sea_level || b.field[i] as f64 >= b.sea_level).collect();
        for ((name, ra), (_, rb)) in ta.rasters.iter().zip(&tb.rasters) {
            let k = if *name == "height" { mpu } else { 1.0 };
            let mut d: Vec<f64> = land.iter().map(|&i| (ra[i] as f64 - rb[i] as f64).abs() * k).filter(|&d| d > 0.0).collect();
            d.sort_by(|x, y| x.total_cmp(y));
            let q = |f: f64| d.get(((d.len().max(1) - 1) as f64 * f) as usize).copied().unwrap_or(0.0);
            println!("TT stage {tag} {name:<18} {:>8} of {} land cells differ ({:.1} %); where they do, median {:.5}, 95 % {:.5}, most {:.4}", d.len(), land.len(), 100.0 * d.len() as f64 / land.len() as f64, q(0.5), q(0.95), q(1.0));
        }
        // The switch-off world, one input at a time turned into the switch-on world's.
        let mut m = generate_terrain(&p);
        for step in ["its height and rock", "and its rivers", "and its climate"] {
            match step {
                "its height and rock" => {
                    (m.field, m.volcanic_field, m.resistance_field, m.sea_level) = (b.field.clone(), b.volcanic_field.clone(), b.resistance_field.clone(), b.sea_level);
                }
                "and its rivers" => m.flow_discharge = b.flow_discharge.clone(),
                _ => (m.rainfall, m.temperature) = (b.rainfall.clone(), b.temperature.clone()),
            }
            let t = towns(&m, &p, &water(&m), &[]);
            println!("TT mix {tag} {step:<20}: {} towns, {} of the {} switch-on towns within 3 cells", t.placed.len(), tb.placed.iter().filter(|&&(x, y)| near(&t.placed, x, y)).count(), tb.placed.len());
            if step == "and its climate" {
                assert_eq!(t.placed, tb.placed, "{tag}: something else than height, rock, rivers and climate moves the towns");
            }
        }
        // Each lost and each new site, in the groups the suppression radius makes of them.
        let thresh = cartalith_hydrology::river_flow_thresh(gw, gh, gw, p.map_width_km);
        let (sa, sb): (Vec<_>, Vec<_>) = (ta.seeds.iter().map(|s| (s.x, s.y)).collect(), tb.seeds.iter().map(|s| (s.x, s.y)).collect());
        let lost: Vec<(usize, usize)> = sa.iter().copied().filter(|&(x, y)| !near(&sb, x, y)).collect();
        let new: Vec<(usize, usize)> = sb.iter().copied().filter(|&(x, y)| !near(&sa, x, y)).collect();
        let cells: Vec<(usize, usize)> = lost.iter().chain(&new).copied().collect();
        let (ea, eb) = (towns(&a, &p, &wa, &cells).terms, towns(&b, &p, &wb, &cells).terms);
        let volcanoes = b.volcanoes.as_deref().expect("a volcano table");
        // What changed within `r` cells of a place: the most the height moved, a shore or lake, a river cell.
        let changed = |x: usize, y: usize, r: i64| {
            let (mut dh, mut shore, mut river) = (0.0f64, false, false);
            for (q, r) in (-r..=r).flat_map(|v| (-r..=r).map(move |u| (x as i64 + u, y as i64 + v))) {
                if q < 0 || r < 0 || q >= gw as i64 || r >= gh as i64 {
                    continue;
                }
                let i = r as usize * gw + q as usize;
                dh = dh.max((a.field[i] as f64 - b.field[i] as f64).abs() * mpu);
                shore |= wa.classification[i] != wb.classification[i] || (a.field[i] as f64 >= a.sea_level) != (b.field[i] as f64 >= b.sea_level);
                river |= (a.flow_discharge[i] as f64 > thresh) != (b.flow_discharge[i] as f64 > thresh);
            }
            format!("height up to {dh:.1} m{}{}", if shore { ", shore or lake" } else { "" }, if river { ", river" } else { "" })
        };
        // The term that moved a site's score most: by how much, and its name.
        let moved_most = |n: usize| {
            let part = |k: &str, e: &cartalith_civ::SuitExplanation| e.terms.iter().filter(|t| t.key == k).map(|t| t.contribution).sum::<f64>();
            let keys: std::collections::BTreeSet<&str> = ea[n].terms.iter().chain(&eb[n].terms).map(|t| t.key).collect();
            keys.iter().map(|k| (part(k, &eb[n]) - part(k, &ea[n]), *k)).max_by(|p, q| p.0.abs().total_cmp(&q.0.abs())).map_or("-".into(), |t| format!("{} {:+.4}", t.1, t.0))
        };
        let best = |n: usize| ea[n].score.max(eb[n].score);
        let mut group: Vec<usize> = (0..cells.len()).collect();
        for n in 0..cells.len() {
            for m in 0..n {
                if (cells[n].0 as f64 - cells[m].0 as f64).hypot(cells[n].1 as f64 - cells[m].1 as f64) < ta.supp_r && group[n] != group[m] {
                    let (from, to) = (group[n], group[m]);
                    group.iter_mut().filter(|g| **g == from).for_each(|g| *g = to);
                }
            }
        }
        println!("TT total {tag}: {} sites kept, {} lost, {} new; suppression radius {:.0} cells", sa.len() - lost.len(), lost.len(), new.len(), ta.supp_r);
        for g in group.iter().copied().collect::<std::collections::BTreeSet<_>>() {
            let mut all: Vec<usize> = (0..cells.len()).filter(|&n| group[n] == g).collect();
            all.sort_by(|&n, &m| best(m).total_cmp(&best(n)));
            let line = |n: usize| {
                let (x, y) = cells[n];
                let vent = volcanoes.iter().map(|e| (e.cx - x as f64).hypot(e.cy - y as f64) / e.r).fold(f64::MAX, f64::min);
                format!("{} ({x}, {y}) score {:.4} to {:.4}, most by {}; {}; nearest volcano at {vent:.1} of its radius", if n < lost.len() { "lost" } else { "new" }, ea[n].score, eb[n].score, moved_most(n), changed(x, y, 3))
            };
            // The same score in both worlds: then the other world's last place went to a site scored as high (its `cut`, the first site
            // left out, or its last one taken), or nothing here explains it.
            let n = all[0];
            let other = if n < lost.len() { &tb } else { &ta };
            let last = other.cut.unwrap_or(0.0).max(other.seeds.last().map_or(0.0, |s| s.score));
            let mark = if (ea[n].score - eb[n].score).abs() > 1e-3 {
                String::new()
            } else if last >= best(n) - 2e-3 {
                format!("RANK (the other world's last place went at {last:.4}) ")
            } else {
                "NONE ".into()
            };
            println!("TT cascade {tag}: {} sites, set off by {mark}{}", all.len(), line(all[0]));
            all[1..].iter().for_each(|&n| println!("TT site {tag}:   {}", line(n)));
        }
        // A town whose site stayed and which was put elsewhere: `civ_snap_coast`'s reach is a 160th of the map's width.
        for &(x, y) in ta.placed.iter().filter(|t| !near(&tb.placed, t.0, t.1)) {
            let from = ta.seeds.iter().map(|s| ((s.x as f64 - x as f64).hypot(s.y as f64 - y as f64), (s.x, s.y))).min_by(|p, q| p.0.total_cmp(&q.0)).expect("a seed").1;
            if near(&sb, from.0, from.1) {
                println!("TT town {tag}: ({x}, {y}) from the kept site {from:?}, snapped elsewhere; within {} cells of the site: {}", gw / 160, changed(from.0, from.1, (gw / 160) as i64));
            }
        }
        // Where the height moved most, and how much of all that moved lies on a volcano.
        let on_volcano = |i: usize| volcanoes.iter().any(|e| ((i % gw) as f64 - e.cx).hypot((i / gw) as f64 - e.cy) <= e.r);
        let dh = |i: usize| (a.field[i] as f64 - b.field[i] as f64).abs() * mpu;
        let far: Vec<usize> = land.iter().copied().filter(|&i| dh(i) > 1.0).collect();
        let most = land.iter().copied().max_by(|&i, &j| dh(i).total_cmp(&dh(j))).expect("land");
        println!("TT ground {tag}: {} land cells moved over 1 m, {} of them on a volcano; metres a unit {mpu:.0}, the sea level's own move {:.2} m", far.len(), far.iter().filter(|&&i| on_volcano(i)).count(), (a.sea_level - b.sea_level).abs() * mpu);
        // Caldera floors standing exactly where the coast hold (S24) puts sunken land, one metre over the sea: the collapse (S13) comes
        // after the land was marked (S12), so a floor that fell under the sea is lifted back, flat.
        let refilled = |ws: &WorldState| {
            let lift = (ws.sea_level + cartalith_terrain::geology::m_to_norm(1.0, ws.sea_level, p.peak_m)) as f32;
            let of = |e: &&cartalith_terrain::PlacedEdifice| {
                (0..gw * gh).filter(|&i| ws.field[i] == lift && ((i % gw) as f64 - e.cx).hypot((i / gw) as f64 - e.cy) <= 0.24 * e.r).count()
            };
            let v: Vec<usize> = ws.volcanoes.as_deref().expect("a table").iter().filter(|e| e.kind == Some(cartalith_terrain::EdificeKind::Strato) && e.crater.is_none()).map(|e| of(&e)).filter(|&n| n > 0).collect();
            (v.len(), v.iter().sum::<usize>())
        };
        println!("TT refill {tag}: calderas with floor lifted back to one metre over the sea (calderas, cells): off {:?}, on {:?}", refilled(&a), refilled(&b));
        let under = volcanoes.iter().map(|e| (((most % gw) as f64 - e.cx).hypot((most / gw) as f64 - e.cy) / e.r, e)).filter(|v| v.0 <= 1.0).min_by(|p, q| p.0.total_cmp(&q.0));
        println!(
            "TT ground {tag}: the most, {:.0} m, at ({}, {}): {:.4} to {:.4}; {} cells moved over half as much; {}",
            dh(most), most % gw, most / gw, a.field[most], b.field[most], land.iter().filter(|&&i| dh(i) > 0.5 * dh(most)).count(),
            under.map_or("on no volcano".into(), |(t, e)| format!("at {t:.2} of the radius ({:.1} cells) of a {} of {:.0} years, height {:.4}", e.r, e.kind.map_or("-", |k| k.key()), volcano_attr::years(e), e.h))
        );
    }
}

/// Protects: VA-6's rarity census for the two rare kinds: over seeds `1..=N` (`VA6_N`,
/// default 40) at 1024 x 656 over 800 km, the classic world and the
/// archipelago, how many worlds hold a supervolcano row and a flood-basalt
/// row in the app's table (owner Ruling DJ: both on in the app; the
/// supervolcano "very rare: zero or one per world, usually none"), and that
/// the flood basalt moved no cell (its world equals the same world with it
/// off, field and water alike -- render-only, Ruling DJ item 4).
#[test]
#[ignore = "generates up to 160 1024x656 worlds; run explicitly with --release"]
fn va6_rare_kind_census() {
    use cartalith_terrain::EdificeKind;
    let n: i32 = std::env::var("VA6_N").ok().and_then(|v| v.parse().ok()).unwrap_or(40);
    for (label, arche) in [("classic", None), ("archipelago", Some(ARCHIPELAGO))] {
        let (mut sup, mut flood, mut worlds) = (0, 0, 0);
        let mut hits = Vec::new();
        for seed in 1..=n {
            let mut p = world_params(seed, arche, "app");
            p.gw = 1024;
            p.gh = 656;
            let on = generate_terrain(&p);
            let rows = on.volcanoes.as_deref().map(|v| v.as_slice()).unwrap_or(&[]);
            let ns = rows.iter().filter(|e| e.kind == Some(EdificeKind::Supervolcano)).count();
            let nf = rows.iter().filter(|e| e.kind == Some(EdificeKind::FloodBasalt)).count();
            assert!(ns <= 1 && nf <= 1, "seed {seed}: {ns} supervolcanoes, {nf} flood basalts");
            if nf == 1 {
                let mut pf = p.clone();
                pf.volc.kind_flood_basalt = false;
                let off = generate_terrain(&pf);
                assert!(off.field == on.field, "seed {seed}: the flood basalt moved the height field");
            }
            worlds += 1;
            sup += ns;
            flood += nf;
            if ns + nf > 0 {
                hits.push(format!("{seed}{}{}", if ns > 0 { "S" } else { "" }, if nf > 0 { "F" } else { "" }));
            }
        }
        println!("RARE {label}: {worlds} worlds, supervolcano on {sup}, flood basalt on {flood}; seeds {}", hits.join(" "));
    }
}

/// Protects: why VA-6's late kinds refuse the cones they refuse: per world, the app's
/// finished field and table run through `late_kinds` once more (domes and
/// maars together) and the report printed. A diagnostic of the placement
/// rules (`LATE` lines), not a bar; the field it reads already carries the
/// app's dry craters and benches, which touch no candidate site.
#[test]
#[ignore = "generates six 2048x1311 worlds; run explicitly with --release"]
fn va6_late_kind_refusals() {
    for &(tag, seed, arche) in &WORLDS {
        let mut p = world_params(seed, arche, "app");
        p.volc.kind_dome = false;
        p.volc.kind_maar = false;
        let ws = generate_terrain(&p);
        let mut rows = ws.volcanoes.as_deref().cloned().unwrap_or_default();
        let mut f = ws.field.as_ref().clone();
        let chan = ws.channels.as_ref().map(|c| c.chan.as_slice());
        let rep = cartalith_terrain::volcano_kinds::late_kinds(
            cartalith_terrain::volcano_kinds::LateKinds { dome: true, maar: true, maar_water: p.volc.maar_water_sites, aged: false, wrap: false },
            &mut rows,
            &mut f,
            p.gw,
            p.gh,
            ws.sea_level,
            &ws.rainfall,
            chan,
            p.map_width_km / p.gw as f64,
            p.peak_m / (1.0 - ws.sea_level),
            f32::MAX,
        );
        let cinders = ws.volcanoes.as_deref().map_or(0, |v| v.iter().filter(|e| e.kind == Some(cartalith_terrain::EdificeKind::Cinder)).count());
        println!("LATE {tag}: cinder cones {cinders}; {rep:?}");
    }
}

/// The caldera lake's departure from an ellipse (the "Volcano leftovers"
/// row, 2026-12-13): the lake cells (`class == 2`) within 1.1 caldera radii
/// of the supervolcano row's centre, the ellipse with the same area, centroid
/// and second moments fitted to them (independent of the stamp's own axes),
/// and three numbers: the symmetric difference between the lake and that
/// ellipse over the lake's area (0 for an exact ellipse; a cell-quantised
/// ellipse reads a few per cent), the RMS of the boundary cells' radial
/// residual `|q - 1|` in the fitted ellipse's normalised radius, and the
/// lake boundary's length over the fitted ellipse's perimeter (Ramanujan).
/// Returns `None` when the caldera holds no lake.
fn caldera_lake_outline(e: &cartalith_terrain::PlacedEdifice, class: &[u8], gw: usize, gh: usize) -> Option<(usize, f64, f64, f64)> {
    let rim = cartalith_terrain::volcano_attr::zones(e).map_or(0.0, |z| z.1);
    let rr = e.r * rim * 1.1;
    let mut cells = Vec::new();
    for y in ((e.cy - rr).floor().max(0.0) as usize)..=((e.cy + rr).ceil() as usize).min(gh - 1) {
        for x in ((e.cx - rr).floor().max(0.0) as usize)..=((e.cx + rr).ceil() as usize).min(gw - 1) {
            if (x as f64 - e.cx).hypot(y as f64 - e.cy) <= rr && class[y * gw + x] == 2 {
                cells.push((x as f64, y as f64));
            }
        }
    }
    if cells.len() < 20 {
        return None;
    }
    let n = cells.len() as f64;
    let (mx, my) = (cells.iter().map(|c| c.0).sum::<f64>() / n, cells.iter().map(|c| c.1).sum::<f64>() / n);
    let (mut sxx, mut syy, mut sxy) = (0.0, 0.0, 0.0);
    for &(x, y) in &cells {
        sxx += (x - mx).powi(2);
        syy += (y - my).powi(2);
        sxy += (x - mx) * (y - my);
    }
    let (sxx, syy, sxy) = (sxx / n, syy / n, sxy / n);
    // A solid ellipse's covariance has eigenvalues a^2/4 and b^2/4.
    let tr = sxx + syy;
    let det = sxx * syy - sxy * sxy;
    let disc = (tr * tr / 4.0 - det).max(0.0).sqrt();
    let (l1, l2) = (tr / 2.0 + disc, tr / 2.0 - disc);
    let (a, b) = (2.0 * l1.sqrt(), 2.0 * l2.max(1e-9).sqrt());
    let ang = 0.5 * (2.0 * sxy).atan2(sxx - syy);
    let q = |x: f64, y: f64| {
        let (dx, dy) = (x - mx, y - my);
        let (u, v) = (dx * ang.cos() + dy * ang.sin(), -dx * ang.sin() + dy * ang.cos());
        ((u / a).powi(2) + (v / b).powi(2)).sqrt()
    };
    let set: std::collections::HashSet<(i64, i64)> = cells.iter().map(|&(x, y)| (x as i64, y as i64)).collect();
    let in_lake_not_ell = cells.iter().filter(|&&(x, y)| q(x, y) > 1.0).count();
    let rb = a.ceil() as i64 + 2;
    let mut in_ell_not_lake = 0;
    for y in (my as i64 - rb)..=(my as i64 + rb) {
        for x in (mx as i64 - rb)..=(mx as i64 + rb) {
            if q(x as f64, y as f64) <= 1.0 && !set.contains(&(x, y)) {
                in_ell_not_lake += 1;
            }
        }
    }
    let sym = (in_lake_not_ell + in_ell_not_lake) as f64 / n;
    // Boundary: lake cells with a 4-neighbour outside the lake; edge length
    // counts the exposed cell sides.
    let (mut res2, mut nb, mut edges) = (0.0, 0usize, 0usize);
    for &(x, y) in &cells {
        let k = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().filter(|(dx, dy)| !set.contains(&(x as i64 + dx, y as i64 + dy))).count();
        if k > 0 {
            res2 += (q(x, y) - 1.0).powi(2);
            nb += 1;
            edges += k;
        }
    }
    let h = ((a - b) / (a + b)).powi(2);
    let perim = std::f64::consts::PI * (a + b) * (1.0 + 3.0 * h / (10.0 + (4.0 - 3.0 * h).sqrt()));
    // A 4-connected staircase overstates a smooth curve's length by about
    // 4/pi on average; the ratio is reported against that.
    let rough = edges as f64 / (perim * 4.0 / std::f64::consts::PI);
    Some((cells.len(), sym, (res2 / nb.max(1) as f64).sqrt(), rough))
}

/// Protects: nothing by itself (a measurement): the "Volcano leftovers" row's two
/// numbers on the six census worlds, per arm (`LEFT_ARMS`, default `app`).
/// `MAAR` lines: scoria cones, maars placed, cones refused (by the last
/// bearing's reason) and every refused site by [`MaarRefusal`] reason, from
/// `late_kinds` run maar-only on the arm's field with its maars off (domes
/// on, as the app). `CALDERA` lines: the supervolcano caldera lake's outline
/// measures ([`caldera_lake_outline`]); on a world whose rule admits no
/// supervolcano the arm is re-run with `kinds_force_rare` so every world
/// yields a caldera (forced sites are measurement-only).
#[test]
#[ignore = "generates up to eighteen 2048x1311 worlds; run explicitly with --release"]
fn volcano_leftovers_census() {
    use cartalith_terrain::volcano_kinds::{late_kinds, LateKinds, MaarRefusal};
    use cartalith_terrain::EdificeKind;
    let arms = std::env::var("LEFT_ARMS").unwrap_or_else(|_| "app".into());
    let only = std::env::var("CX_WORLDS").ok();
    for &(tag, seed, arche) in &WORLDS {
        if only.as_ref().is_some_and(|o| !tag.starts_with(o.as_str())) {
            continue;
        }
        for arm_name in arms.split(',') {
            // Maars: the arm's world with maars off, then maars alone.
            let mut p = world_params(seed, arche, arm_name);
            p.volc.kind_maar = false;
            let ws = generate_terrain(&p);
            let mut rows = ws.volcanoes.as_deref().cloned().unwrap_or_default();
            let cinders = rows.iter().filter(|e| e.kind == Some(EdificeKind::Cinder)).count();
            let mut f = ws.field.as_ref().clone();
            let rep = late_kinds(
                LateKinds { dome: false, maar: true, maar_water: p.volc.maar_water_sites, aged: false, wrap: false },
                &mut rows,
                &mut f,
                p.gw,
                p.gh,
                ws.sea_level,
                &ws.rainfall,
                ws.channels.as_ref().map(|c| c.chan.as_slice()),
                p.map_width_km / p.gw as f64,
                p.peak_m / (1.0 - ws.sea_level),
                f32::MAX,
            );
            let hist: Vec<String> = (0..MaarRefusal::COUNT).map(|i| format!("{} {}", MaarRefusal::KEYS[i], rep.maar_site_refusals[i])).collect();
            println!("MAAR {tag} {arm_name}: cinder cones {cinders}, maars {}, cones refused site {} dry {} steep {}; sites refused: {}", rep.maars, rep.refused_site, rep.refused_dry, rep.refused_steep, hist.join(", "));
            // The caldera lake.
            let mut forced = false;
            let mut ws = generate_terrain(&world_params(seed, arche, arm_name));
            if !ws.volcanoes.as_deref().is_some_and(|v| v.iter().any(|e| e.kind == Some(EdificeKind::Supervolcano))) {
                let mut pf = world_params(seed, arche, arm_name);
                pf.volc.kind_supervolcano = true;
                pf.volc.kinds_force_rare = true;
                ws = generate_terrain(&pf);
                forced = true;
            }
            let wb = cartalith_civ::build_water_bodies(&ws.field, p.gw, p.gh, ws.sea_level, p.world, Some(&ws.rainfall));
            for e in ws.volcanoes.as_deref().map_or(&[][..], |v| v.as_slice()).iter().filter(|e| e.kind == Some(EdificeKind::Supervolcano)) {
                match caldera_lake_outline(e, &wb.classification, p.gw, p.gh) {
                    Some((n, sym, rms, rough)) => println!("CALDERA {tag} {arm_name}{}: lake cells {n}, sym diff / area {sym:.3}, boundary RMS |q-1| {rms:.3}, boundary length / ellipse perimeter {rough:.3}", if forced { " (forced)" } else { "" }),
                    None => println!("CALDERA {tag} {arm_name}{}: no caldera lake", if forced { " (forced)" } else { "" }),
                }
            }
        }
    }
}

//! **Terrain-following lava flows** (owner Ruling DA step 1, 2026-10-25;
//! `cartalith_terrain::lava_flows`, `volcano_look::flow_ground`).
//!
//! Two halves:
//!
//! * **Unit tests** on a synthetic world -- a basalt shield on a plain that
//!   falls east to the sea, with a valley south of the cone -- that protect
//!   what the ruling requires: every look but Satellite relief is
//!   byte-identical with the flows traced (identity by control flow), and so
//!   is Satellite relief with `lava_flows` 0; flows reach ground off the
//!   edifice and only ground downhill of their vents; a young flow is dark,
//!   neutral rock (not water-blue); an old flow in a humid climate fades into
//!   the surrounding ground; an active flow glows under the daytime cap; the
//!   flow's area keeps its size across a 100x zoom while its margin gains
//!   structure (the zoom law); and the screen, the export and a tile agree.
//! * **The census harness** (`#[ignore]`d; run explicitly): real app worlds,
//!   the per-world flow statistics (count, lengths, how many reach the sea,
//!   how many are active) and before/after frames at x1/x4/x16/x64 centred
//!   on the longest flow, a flow that reached the sea and an active flow.
//!
//! ```text
//! LV_OUT=<dir> [LV_ONLY=<tag part>] [LV_FRAMES=0] cargo test --release -p cartalith-godot --test render_it lava_flows:: -- --ignored --nocapture --test-threads 1
//! ```
//!
//! "Before" is the same world under Satellite relief with `lava_flows` 0
//! (the look before Ruling DA); "after" is the shipped look.

// Ruling KH (test trim): `render` is compiled once, in this binary's main.rs, from `render.rs`.
use crate::render;
/// The product's parameter table, included by path so the harness generates the app's own default worlds without a crate dependency.
// Ruling KH (test trim): `params` is compiled once, in this binary's main.rs, from `params.rs`.
use crate::params;

use std::collections::HashMap;

use cartalith_engine::bake::pyramid_tile_padded;
use cartalith_spatial::pyramid::{pyramid_dims, pyramid_level_for_zoom, pyramid_tile_bounds, ChunkId};
use cartalith_spatial::{tile_dims, Region};
use cartalith_terrain::lava_flows::{FlowEnd, TraceInput};
use cartalith_terrain::volcano_attr::{self, VolcanoIndex};
use cartalith_terrain::{EdificeKind, PlacedEdifice, VolcanicSetting};
use render::volcano_look;
use render::{BakeFields, GridPrecompute, QualityTier, RenderCtx, TerrainAppearance, TileBounds, TileFields, LOOK_SATELLITE};

// ===========================================================================
// The synthetic world
// ===========================================================================

const GW: usize = 160;
// Grid height of the synthetic world: 96 cells (width `GW` is 160).
const GH: usize = 96;
// Sea level 0.42, the value the app's own default worlds use.
const SEA: f64 = 0.42;
/// Half a km per cell (a judgement for the fixture: an 80 km map, so a
/// shield's 8-50 km flows can run to the sea inside it).
const MAP_KM: f64 = 80.0;
// The fixture's peak height, metres: a round figure for a synthetic world; judgement, source not recorded.
const PEAK_M: f64 = 4000.0;

/// A basalt shield at (75, 40), radius 14 cells (7 km), of `years`: 35 km
/// from the sea, inside a shield flow's 8-50 km band.
fn shield(years: f64) -> PlacedEdifice {
    PlacedEdifice { rift_bearing: None, setting: VolcanicSetting::Hotspot, cx: 75.0, cy: 40.0, r: 14.0, h: 0.12, kind: Some(EdificeKind::Shield), age: 0.0, years: Some(years), crater: None }
}

/// The synthetic world's three rasters: heights, temperature and rainfall.
struct World {
    field: Vec<f32>,
    temp: Vec<f32>,
    rain: Vec<f32>,
}

/// A plain falling east from 0.62 to below the sea (0.40 at x = GW), a
/// valley along y = 64, and the shield's cone on top. Warm (20 C); rain
/// `rain` everywhere.
fn world(rain: f32) -> World {
    let n = GW * GH;
    let mut field = vec![0.0f32; n];
    let e = shield(10.0);
    for y in 0..GH {
        for x in 0..GW {
            let base = 0.62 - 0.22 * x as f64 / GW as f64;
            let valley = (-((y as f64 - 64.0) / 5.0).powi(2)).exp() * 0.03;
            let t = (x as f64 - e.cx).hypot(y as f64 - e.cy) / e.r;
            let cone = if t < 1.0 { 0.12 * (1.0 - t * t) } else { 0.0 };
            field[y * GW + x] = (base - valley + cone) as f32;
        }
    }
    World { field, temp: vec![20.0; n], rain: vec![rain; n] }
}

/// The Satellite-relief look with the ramp off and the fixture's peak height, the look these tests render.
fn sat() -> TerrainAppearance {
    let mut a = TerrainAppearance::ramp_off().with_look(LOOK_SATELLITE);
    a.npr.peak_m = PEAK_M;
    a
}

/// The index as every app consumer builds it (`render::volcano_index_for`).
fn index_for(w: &World, years: f64, a: &TerrainAppearance) -> VolcanoIndex {
    render::volcano_index_for(&[shield(years)], &w.field, GW, GH, SEA, Some(MAP_KM), a, None)
}

/// The render context over the synthetic world with look `a` and the fixture's map scale, and the volcano index attached when one is given.
fn ctx<'a>(w: &'a World, a: TerrainAppearance, index: Option<&'a VolcanoIndex>) -> RenderCtx<'a> {
    let c = RenderCtx::with_appearance(&w.field, &w.temp, &w.rain, None, GW, GH, SEA, false, 55.0, 5.0, a).with_map_scale(MAP_KM);
    match index {
        Some(i) => c.with_volcanoes(i),
        None => c,
    }
}

/// `cell_color` over the grid, quantized as `build_color_texture` does.
fn screen(c: &RenderCtx) -> Vec<u8> {
    let mut out = vec![0u8; GW * GH * 3];
    for y in 0..GH {
        for x in 0..GW {
            let (r, g, b) = render::cell_color(c, x, y);
            let o = (y * GW + x) * 3;
            out[o] = (r.clamp(0.0, 1.0) * 255.0) as u8;
            out[o + 1] = (g.clamp(0.0, 1.0) * 255.0) as u8;
            out[o + 2] = (b.clamp(0.0, 1.0) * 255.0) as u8;
        }
    }
    assert!(out.iter().any(|&v| v != 0), "an all-black render proves nothing");
    out
}

/// Cells off the edifice whose top flow covers at least `min_cov` (by the
/// renderer's own coverage at one pixel per cell) and is younger than
/// `10^max_lg` years, with their coverage. Selected by the INPUT (the
/// flow's coverage and age), never by colour.
fn flow_cells(idx: &VolcanoIndex, min_cov: f64, max_lg: f64) -> Vec<(usize, usize, f64)> {
    let fl = idx.lava_flows().expect("premise: the index carries flows");
    let kpc = MAP_KM / GW as f64;
    let mut out = Vec::new();
    for y in 0..GH {
        for x in 0..GW {
            if idx.winner_at(x as f64, y as f64).is_some() {
                continue;
            }
            if let Some(f) = volcano_look::flow_px(fl, x as f64, y as f64, kpc, kpc).layers[0]
                && f.cov >= min_cov
                && f.log_years < max_lg
            {
                out.push((x, y, f.cov));
            }
        }
    }
    out
}

/// Protects: `lava_flows`, the lava of Satellite relief, is on there only, and every other
/// look -- and Satellite relief with the term at 0 -- builds no flows for it and
/// draws byte-identically to the look before (identity by control flow).
/// Positive control: Satellite relief with the flows moves bytes.
///
/// Every look of the app but the reference's draws lava in its own colours since 2026-12-27 (`lava_style`, owner Ruling LC item 70). That is another
/// term with tests of its own below; it is pinned here and then taken off, so that what is left is this one's.
#[test]
fn lava_flows_are_satellite_relief_only() {
    let w = world(0.6);
    let looks = [
        ("default", TerrainAppearance::ramp_off()),
        ("js_reference", TerrainAppearance::js_reference()),
        ("Natural Vibrant", TerrainAppearance::ramp_off().with_look(render::LOOK_VIBRANT)),
        ("Antique Parchment", TerrainAppearance::ramp_off().with_look(render::LOOK_ANTIQUE)),
        ("Quality tier", TerrainAppearance::ramp_off().with_look(render::LOOK_TIER)),
    ];
    for (name, a) in &looks {
        assert_eq!(a.lava_flows, 0.0, "{name}: lava_flows must be 0.0");
        assert_eq!(a.lava_style, if *name == "js_reference" { 0.0 } else { 1.0 }, "{name}: the lava of its own style");
        // With the peak altitude known, so only the look's term can be what
        // keeps the flows out.
        let mut a = a.clone();
        (a.npr.peak_m, a.lava_style) = (PEAK_M, 0.0);
        assert!(index_for(&w, 20.0, &a).lava_flows().is_none(), "{name}: traced flows");
    }
    assert_eq!(sat().lava_flows, 1.0);
    let idx_on = index_for(&w, 20.0, &sat());
    assert!(idx_on.lava_flows().is_some_and(|f| !f.is_empty()), "premise: the fixture traces flows");
    let plain = VolcanoIndex::new(&[shield(20.0)], GW, GH);
    let mut off = sat();
    off.lava_flows = 0.0;
    assert!(screen(&ctx(&w, off.clone(), Some(&idx_on))) == screen(&ctx(&w, off, Some(&plain))), "lava_flows 0 with flows traced moved bytes");
    for (name, a) in &looks {
        let mut a = a.clone();
        (a.npr.peak_m, a.lava_style) = (PEAK_M, 0.0);
        let traced = VolcanoIndex::new(&[shield(20.0)], GW, GH).with_lava_flows(TraceInput { field: &w.field, gw: GW, gh: GH, sea_level: SEA, km_per_cell: MAP_KM / GW as f64, m_per_unit: PEAK_M / (1.0 - SEA), course: false });
        assert!(screen(&ctx(&w, a.clone(), Some(&traced))) == screen(&ctx(&w, a, Some(&plain))), "{name}: flows moved bytes");
    }
    assert!(screen(&ctx(&w, sat(), Some(&idx_on))) != screen(&ctx(&w, sat(), Some(&plain))), "positive control: the flows must reach Satellite relief");
}

/// Protects: the look hands on the world's `volc.lava_course` (`Npr::lava_course`): the flows drawn are the ones that keep to the ground exactly when the
/// world says so, as the benches are. MUTATION: `course: appearance.npr.lava_course` in `volcano_index_for` as `false`.
#[test]
fn the_flows_drawn_take_the_course_the_world_says() {
    // A slope of 0.6 a map and a ridge across it: both courses run, and part at the ridge.
    let mut w = world(0.6);
    for (i, h) in w.field.iter_mut().enumerate() {
        *h += 0.03 * (-((i % GW) as f32 - GW as f32 * 0.5).powi(2) / 40.0).exp();
    }
    let traced = |course: bool| {
        cartalith_terrain::lava_flows::LavaFlows::trace(&[shield(20.0)], TraceInput { field: &w.field, gw: GW, gh: GH, sea_level: SEA, km_per_cell: MAP_KM / GW as f64, m_per_unit: PEAK_M / (1.0 - SEA), course })
    };
    assert!(traced(false).flows() != traced(true).flows(), "premise: the two courses differ here");
    for course in [false, true] {
        let mut a = sat();
        a.npr.lava_course = course;
        assert!(index_for(&w, 20.0, &a).lava_flows().expect("flows").flows() == traced(course).flows(), "course {course}: another flow is drawn");
        // The text of a look is the key of the tile cache: on must be in it, off must leave every old text as it was.
        assert_eq!(serde_json::to_string(&a).expect("a look serializes").contains("lava_course"), course, "course {course}: the tiles would not know");
    }
}

/// Protects: "terrain-following": flows reach well beyond the edifice (at
/// least 40 cells off it), every cell a flow covers off the edifice is lower
/// than the vent it came from, and on this plain some flow reaches the sea.
#[test]
fn flows_leave_the_edifice_and_run_downhill() {
    let w = world(0.6);
    let idx = index_for(&w, 20.0, &sat());
    let cells = flow_cells(&idx, 0.5, 9.0);
    assert!(cells.len() >= 40, "only {} cells off the edifice are lava", cells.len());
    let fl = idx.lava_flows().unwrap();
    let h = |x: f64, y: f64| w.field[(y.round() as usize).min(GH - 1) * GW + (x.round() as usize).min(GW - 1)];
    for l in fl.flows() {
        let v = l.pts[0];
        let hv = h(v.x as f64, v.y as f64);
        for p in &l.pts[l.pts.len() / 4..] {
            assert!(h(p.x as f64, p.y as f64) < hv, "a flow climbed above its vent");
        }
    }
    assert!(fl.flows().iter().any(|l| l.reached_sea), "no flow reached the sea on a plain falling into it");
}

/// Protects: "distinct from rivers": a young flow off the edifice is dark
/// (Rec.709 luma under 90) and neutral to warm -- blue never more than 6
/// levels above red -- where the fixture's sea is blue well above red.
#[test]
fn a_young_flow_is_dark_rock_not_water() {
    let w = world(0.6);
    let idx = index_for(&w, 20.0, &sat());
    let s = screen(&ctx(&w, sat(), Some(&idx)));
    let cells = flow_cells(&idx, 0.95, 2.0);
    assert!(cells.len() >= 20, "premise: {} fully covered flow cells", cells.len());
    let (mut bluest, mut lmax) = (i32::MIN, 0.0f64);
    for (x, y, _) in &cells {
        let o = (y * GW + x) * 3;
        let (r, g, b) = (s[o] as i32, s[o + 1] as i32, s[o + 2] as i32);
        bluest = bluest.max(b - r);
        lmax = lmax.max(0.2126 * r as f64 + 0.7152 * g as f64 + 0.0722 * b as f64);
    }
    assert!(bluest <= 6, "a flow cell reads blue: b - r = {bluest}");
    assert!(lmax < 90.0, "a young flow cell is light: luma {lmax:.1}");
    let o = (40 * GW + GW - 2) * 3;
    assert!(s[o + 2] as i32 > s[o] as i32 + 30, "control: the fixture's sea is blue");
}

/// Protects: "weathering by eruption age": in 1 800 mm of rain a 400 kyr
/// (dormant, the last age that still traces flows) shield's flows off the
/// edifice lie within 6 RGB levels (Euclidean, on average) of the flow-less
/// render -- faded into the ground -- where the same world's flows at 20
/// years lie more than 40 away.
#[test]
fn old_flows_fade_into_the_surrounding_ground() {
    let w = world(0.6);
    let plain = VolcanoIndex::new(&[shield(400_000.0)], GW, GH);
    let base = screen(&ctx(&w, sat(), Some(&plain)));
    let young = index_for(&w, 20.0, &sat());
    let old = index_for(&w, 400_000.0, &sat());
    // Mean RGB distance to the flow-less render over the cells.
    let diff = |idx: &VolcanoIndex, cells: &[(usize, usize, f64)]| {
        let s = screen(&ctx(&w, sat(), Some(idx)));
        let mut d = 0.0;
        for (x, y, _) in cells {
            let o = (y * GW + x) * 3;
            d += (0..3).map(|c| (s[o + c] as f64 - base[o + c] as f64).powi(2)).sum::<f64>().sqrt();
        }
        d / cells.len().max(1) as f64
    };
    let (cy, co) = (flow_cells(&young, 0.9, 2.0), flow_cells(&old, 0.9, 9.0));
    assert!(cy.len() >= 20 && co.len() >= 20, "premise: {} / {} flow cells", cy.len(), co.len());
    let (dy, dold) = (diff(&young, &cy), diff(&old, &co));
    assert!(dy > 40.0, "a young flow barely shows: {dy:.1}");
    assert!(dold < 6.0, "an old flow in a wet climate still shows: {dold:.1}");
}

/// Protects: `PxGround::over_snow`: under snow (the fixture at -10 C), a
/// 20-year flow off the edifice still shows -- more than 40 RGB levels from
/// the flow-less render -- while a 1 000-year flow is snowed over (under 6).
#[test]
fn a_fresh_flow_shows_through_snow() {
    let mut w = world(0.6);
    w.temp = vec![-10.0; GW * GH];
    let plain = VolcanoIndex::new(&[shield(20.0)], GW, GH);
    let base = screen(&ctx(&w, sat(), Some(&plain)));
    let dist = |idx: &VolcanoIndex| {
        let cells = flow_cells(idx, 0.9, 9.0);
        assert!(cells.len() >= 20, "premise: {} flow cells", cells.len());
        let s = screen(&ctx(&w, sat(), Some(idx)));
        cells.iter().map(|(x, y, _)| (0..3).map(|c| (s[(y * GW + x) * 3 + c] as f64 - base[(y * GW + x) * 3 + c] as f64).powi(2)).sum::<f64>().sqrt()).sum::<f64>() / cells.len() as f64
    };
    let (young, old) = (dist(&index_for(&w, 20.0, &sat())), dist(&index_for(&w, 1000.0, &sat())));
    assert!(young > 40.0, "a fresh flow is hidden by snow: {young:.1}");
    assert!(old < 6.0, "a 1 000-year flow shows through snow: {old:.1}");
}

/// Protects: the daytime glow on an active flow: some flow cell off the
/// edifice glows (orange: red over blue), and no glow passes the luminance
/// cap; a dormant (500-year) shield's flows do not glow.
#[test]
fn an_active_flow_glows_under_the_cap() {
    let w = world(0.6);
    let a = sat();
    let kpc = MAP_KM / GW as f64;
    for (years, want) in [(20.0, true), (500.0, false)] {
        let idx = index_for(&w, years, &a);
        let mut glowing = 0;
        let mut max_l: f64 = 0.0;
        for y in 0..GH {
            for x in 0..GW {
                if idx.winner_at(x as f64, y as f64).is_some() {
                    continue;
                }
                let Some(v) = volcano_look::sample_px(&idx, x as f64, y as f64, kpc, kpc * 0.1, true) else { continue };
                if let Some(g) = volcano_look::ground_px(&a, &v, 0.6, 0.5, 1.0).glow {
                    glowing += 1;
                    assert!(g.0 > g.2, "the glow is not fire-coloured: {g:?}");
                    max_l = max_l.max(0.2126 * g.0 + 0.7152 * g.1 + 0.0722 * g.2);
                }
            }
        }
        assert_eq!(glowing > 0, want, "{years} yr: {glowing} glowing cells");
        assert!(max_l <= volcano_look::GLOW_LUMA_CAP + 1e-9, "glow {max_l} over the cap");
    }
}

/// Protects: the zoom law on the flows: over the same patch of a flow's
/// margin, the covered share stays within 3 points from a 0.5 km pixel to a
/// 5 m pixel (the flow's area does not move with zoom) while its margin
/// grows longer -- more crossings of half coverage between neighbouring
/// samples -- as finer lobes arrive (the margin gains detail), but by less
/// than three times (a margin with a scrambled noise phase grows hairs).
#[test]
fn the_flow_margin_gains_detail_without_moving() {
    let w = world(0.6);
    let idx = index_for(&w, 20.0, &sat());
    let fl = idx.lava_flows().unwrap();
    let kpc = MAP_KM / GW as f64;
    let l = fl.flows().iter().max_by(|a, b| a.len_km.total_cmp(&b.len_km)).unwrap();
    let p = l.pts[l.pts.len() / 2];
    // A 6 x 6 cell patch centred on the flow's middle, sampled 300 x 300.
    let measure = |px_km: f64| {
        let n = 300;
        let cov: Vec<f64> = (0..n * n)
            .map(|k| {
                let (x, y) = (p.x as f64 - 3.0 + 6.0 * (k % n) as f64 / n as f64, p.y as f64 - 3.0 + 6.0 * (k / n) as f64 / n as f64);
                volcano_look::flow_px(fl, x, y, kpc, px_km).layers.iter().flatten().map(|f| f.cov).fold(0.0, f64::max)
            })
            .collect();
        let mut cross = 0;
        for y in 0..n - 1 {
            for x in 0..n - 1 {
                let c = cov[y * n + x] >= 0.5;
                cross += usize::from(c != (cov[y * n + x + 1] >= 0.5)) + usize::from(c != (cov[(y + 1) * n + x] >= 0.5));
            }
        }
        (cov.iter().sum::<f64>() / (n * n) as f64, cross)
    };
    let (c_far, x_far) = measure(0.5);
    let (c_near, x_near) = measure(0.005);
    assert!(c_far > 0.05, "premise: the patch is on the flow ({c_far})");
    assert!((c_far - c_near).abs() < 0.03, "the flow's area moved with zoom: {c_far:.3} -> {c_near:.3}");
    // Measured 324 -> 399 (2026-10-25, the lava material's fractal edge).
    // The upper bound is the hair test: a margin whose noise phase is
    // scrambled from pixel to pixel crosses half coverage at almost every
    // sample at the fine scale.
    assert!(x_near as f64 > 1.1 * x_far as f64, "the margin gained no detail: {x_far} -> {x_near} crossings");
    assert!((x_near as f64) < 3.0 * x_far as f64, "the margin is hairy: {x_far} -> {x_near} crossings");
}

/// Protects: "consistent in screen, tiles and export": with the flows on,
/// the export's pixel at integer cells equals the screen within one level,
/// and a one-pixel-per-cell tile equals the finished screen within one
/// level.
#[test]
fn screen_export_and_tile_agree_on_the_flows() {
    let w = world(0.6);
    // Satellite relief, and the style's own lava (owner, 2026-12-27) in a look with a palette and in one under a ramp.
    let own = styles().into_iter().filter(|s| ["Natural Vibrant", "Blueprint"].contains(&s.0)).map(|s| s.1);
    for a in own.chain([sat()]) {
        // No sheet and no pale coast edge: the screen draws its frame round the whole map, and that edge as wide as the whole map's picture needs.
        the_three_agree(&w, TerrainAppearance { exag: 0.0, paper_strength: 0.0, border_width_frac: 0.0, coast_edge: 0.0, ..a });
    }
}

/// [`screen_export_and_tile_agree_on_the_flows`] for the look `a`.
fn the_three_agree(w: &World, a: TerrainAppearance) {
    let idx = index_for(w, 20.0, &a);
    let c = ctx(w, a.clone(), Some(&idx));
    let bf = BakeFields::new(&c);
    let mut worst: f64 = 0.0;
    for y in 0..GH {
        for x in 0..GW {
            let s = render::cell_color(&c, x, y);
            let e = bf.pixel(&c, x as f64, y as f64);
            worst = worst.max((s.0 - e.0).abs()).max((s.1 - e.1).abs()).max((s.2 - e.2).abs());
        }
    }
    assert!(worst < 1.0 / 255.0, "export vs screen worst {worst}");
    let mut finished = screen(&c);
    let infl = render::build_grade_influence(&c, GW, GH);
    render::finish_raster(&a, &mut finished, GW, GH, false, &infl, render::ColorSpace::Srgb);
    let tf = TileFields::new(&c, Some(&screen(&c))).without_lakes();
    let tile = render::render_biome_tile_rgba(&c, &w.field, GW, GH, TileBounds { x: 0.0, y: 0.0, w: (GW - 1) as f64, h: (GH - 1) as f64 }, &tf);
    let mut worst_t = 0u8;
    for (k, px) in tile.chunks(4).enumerate() {
        for ch in 0..3 {
            worst_t = worst_t.max(px[ch].abs_diff(finished[k * 3 + ch]));
        }
    }
    assert!(worst_t <= 1, "tile vs screen worst {worst_t} levels");
}

/// Protects: the save of appearance documents: `lava_flows` serialises only
/// when set, so every existing look's document (and the tile-cache
/// fingerprint built from it) keeps its bytes, and a Satellite relief
/// document saved before the term (no key) reloads with the flows off --
/// as it was saved. The style's own lava (`lava_style`) is the other way round
/// since it is on in every look (owner Ruling LC item 70, 2026-12-27): it is written
/// when on, and a document without the key, any saved before that day, draws it.
#[test]
fn lava_flows_serialises_only_when_set() {
    for (a, style) in [(TerrainAppearance::ramp_off(), 1.0), (TerrainAppearance::js_reference(), 0.0), (TerrainAppearance::ramp_off().with_look(render::LOOK_VIBRANT), 1.0)] {
        assert!(!serde_json::to_string(&a).unwrap().contains("lava_flows"));
        // The style's own lava: on in every look but the reference's, and written only when on.
        assert_eq!(a.lava_style, style);
        assert_eq!(serde_json::to_string(&a).unwrap().contains("\"lava_style\":1.0"), style == 1.0);
        assert!(!serde_json::to_string(&TerrainAppearance { lava_style: 0.0, ..a }).unwrap().contains("lava_style"));
    }
    assert_eq!(serde_json::from_str::<TerrainAppearance>("{}").unwrap().lava_style, 1.0, "a look saved before the lava of the styles draws it");
    let j = serde_json::to_string(&sat()).unwrap();
    assert!(j.contains("\"lava_flows\":1.0"), "{j}");
    let old = j.replace(",\"lava_flows\":1.0", "").replace("\"lava_flows\":1.0,", "");
    assert!(!old.contains("lava_flows"));
    let back: TerrainAppearance = serde_json::from_str(&old).unwrap();
    assert_eq!(back.lava_flows, 0.0, "an old document must reload without flows");
}

// ===========================================================================
// The lava of the other styles (owner, 2026-12-27: "The lava colouring should go with the style")
// ===========================================================================

/// The app's styles (`STYLE_PRESETS` in `render_workspace.gd`) by what reaches the lava: the look, the ramp and its strength, the pen, the flat fills.
/// Their paper, grade and Painter filters come later in the drawing and treat lava like the rest.
fn styles() -> Vec<(&'static str, TerrainAppearance)> {
    let look = |name: &str| {
        let mut a = TerrainAppearance { lava_style: 1.0, ..TerrainAppearance::ramp_off().with_look(name) };
        a.npr.peak_m = PEAK_M;
        a
    };
    let ramped = |name: &str, ramp: &str, k: f64| TerrainAppearance { ramp: render::ElevationRamp::preset(ramp).expect("a shipped ramp"), ramp_strength: k, ..look(name) };
    let mut ink = look(render::LOOK_VIBRANT);
    ink.npr.ink = 0.6;
    vec![
        ("Natural Vibrant", look(render::LOOK_VIBRANT)),
        ("Default", look(render::LOOK_TIER)),
        ("Antique", look(render::LOOK_ANTIQUE)),
        ("Ink", ink),
        ("Cel / Toon", TerrainAppearance { toon_strength: 1.0, toon_outline: 0.9, ..look(render::LOOK_VIBRANT) }),
        ("Atlas", ramped(render::LOOK_VIBRANT, "Atlas", 0.35)),
        ("Blueprint", ramped(render::LOOK_TIER, "Blueprint", 1.0)),
        ("Ink wash", ramped(render::LOOK_TIER, "Ink wash", 0.9)),
        ("Night", TerrainAppearance { grade_exposure: -0.35, grade_gamma: -0.2, ..ramped(render::LOOK_TIER, "Night", 0.8) }),
        ("Tanaka relief", TerrainAppearance { grade_saturation: -0.4, grade_temperature: 0.15, ..ramped(render::LOOK_TIER, "Atlas", 1.0) }),
    ]
}

/// What [`volcano_look::style_lava`] lays over `ground` at pixel `k` (of 400, 10 m each) of a basalt flow 900 m wide and `years` old, `inside_km` from its edge.
fn at(a: &TerrainAppearance, ground: (f64, f64, f64), years: f64, active: bool, snow: f64, inside_km: f64, k: usize) -> [f64; 3] {
    // No rain: nothing has overgrown the flow, so the colour is the lava's alone.
    at_place(a, 0.4, 0.0, ground, years, active, snow, inside_km, k)
}

/// [`at`] on ground `h` of the way up the style's colour ramp, under rain `rain` of the wettest.
#[allow(clippy::too_many_arguments)] // one flow's nine facts; `at` names seven for every other caller
fn at_place(a: &TerrainAppearance, h: f64, rain: f64, ground: (f64, f64, f64), years: f64, active: bool, snow: f64, inside_km: f64, k: usize) -> [f64; 3] {
    let p_km = [12.0 + 0.01 * (k % 20) as f64, 5.0 + 0.01 * (k / 20) as f64];
    let f = volcano_look::FlowSample { flow: 3, log_years: f64::log10(years), active, basaltic: true, cov: 1.0, inside_km, d_km: 0.05, hw_km: 0.45, u: 0.2, p_km, px_km: 0.01, fissure: false };
    let v = volcano_look::VolcanoPx { edifice: None, flows: volcano_look::FlowPx { layers: [Some(f), None] }, h_m: f64::NAN };
    let ramp = (a.ramp_strength > 0.0).then(|| a.ramp.sample(h)).flatten();
    let (c, _) = volcano_look::style_lava(a, &v, ground, ramp, snow, rain, 0.5);
    [c.0, c.1, c.2]
}

/// The mean of [`at`] over its 400 pixels, so a molten flow is measured with its cracks and its crust.
fn laid(a: &TerrainAppearance, ground: (f64, f64, f64), years: f64, active: bool, snow: f64, inside_km: f64) -> [f64; 3] {
    let mut sum = [0.0; 3];
    for k in 0..400 {
        for (s, x) in sum.iter_mut().zip(at(a, ground, years, active, snow, inside_km, k)) {
            *s += x / 400.0;
        }
    }
    sum
}

/// How far two colours of 0 to 255 stand apart, in OKLab times 100: 2 is about the least an eye sees side by side.
fn apart(x: [f64; 3], y: [f64; 3]) -> f64 {
    let lab = |c: [f64; 3]| {
        let l = c.map(|v| { let v = v / 255.0; if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } });
        let m = [0.412_221_470_8 * l[0] + 0.536_332_536_3 * l[1] + 0.051_445_994_9 * l[2], 0.211_903_498_2 * l[0] + 0.680_699_545_1 * l[1] + 0.107_396_956_6 * l[2], 0.088_302_461_9 * l[0] + 0.281_718_837_6 * l[1] + 0.629_978_700_5 * l[2]].map(f64::cbrt);
        [0.210_454_255_3 * m[0] + 0.793_617_785 * m[1] - 0.004_072_046_8 * m[2], 1.977_998_495_1 * m[0] - 2.428_592_205 * m[1] + 0.450_593_709_9 * m[2], 0.025_904_037_1 * m[0] + 0.782_771_766_2 * m[1] - 0.808_675_766 * m[2]]
    };
    let (p, q) = (lab(x), lab(y));
    100.0 * p.iter().zip(q).map(|(a, b)| (a - b).powi(2)).sum::<f64>().sqrt()
}

/// Protects: the owner's request of 2026-12-27, "The lava colouring should go with the style". In every style fresh, old and molten lava can be told apart, and
/// each from the style's own forest, rock, grass, red desert and snow. The colours are the style's: its ink moves the fresh lava alone, its basalt the old,
/// its red the molten; where a colour ramp takes the ground over, the ramp moves all three, and a blueprint's lava is blue.
/// MUTATIONS, in `volcano_look::style_lava` and `molten`: `a.border_ink` as a fixed colour; `a.sand_red[2]` as one; `FRESH_DEPTH` as 1.0; `MOLTEN_GLOW` as
/// `GLOW_LUMA_CAP`; `if let Some(rc) = ramp` never taken; the ramp's lightest stop left out of `molten`; `ONE_INK` as 0.0, and as 255.0.
#[test]
fn every_style_has_lava_of_its_own() {
    let g = (100.0, 120.0, 60.0);
    for (name, a) in styles() {
        // Molten lava is the brightest pixel of a moving flow: a crack in its crust.
        let crack = |a: &TerrainAppearance| (0..400).map(|k| at(a, g, 5.0, true, 0.0, 0.4, k)).max_by(|x, y| (x[0] + x[1] + x[2]).total_cmp(&(y[0] + y[1] + y[2]))).unwrap();
        let three = |a: &TerrainAppearance| [laid(a, g, 60.0, false, 0.0, 0.4), laid(a, g, 3000.0, false, 0.0, 0.4), crack(a)];
        let lava = three(&a);
        let ramp = |c: (f64, f64, f64)| match (a.ramp_strength > 0.0).then(|| a.ramp.sample(0.4)).flatten() {
            Some(r) => [c.0 + (r.0 - c.0) * a.ramp_strength, c.1 + (r.1 - c.1) * a.ramp_strength, c.2 + (r.2 - c.2) * a.ramp_strength],
            None => [c.0, c.1, c.2],
        };
        for (x, y, what) in [(0, 1, "fresh and old"), (0, 2, "fresh and molten"), (1, 2, "old and molten")] {
            assert!(apart(lava[x], lava[y]) >= 6.0, "{name}: {what} lava stand {:.1} apart", apart(lava[x], lava[y]));
        }
        for (what, c) in [("forest", a.wood_dense[1]), ("rock", a.rock_scree[1]), ("grass", a.grass_temp[1]), ("red desert", a.sand_red[1]), ("snow", a.snow_perm[1])] {
            for (k, l) in lava.iter().enumerate() {
                assert!(apart(ramp(c), *l) >= 6.0, "{name}: lava {k} stands {:.1} from its {what}", apart(ramp(c), *l));
            }
        }
        let moved = |b: TerrainAppearance| { let m = three(&b); [0, 1, 2].map(|k| apart(lava[k], m[k]) > 0.5) };
        let grey = (90.0, 90.0, 90.0);
        if a.ramp_strength < 0.9 {
            assert!(moved(TerrainAppearance { border_ink: (30.0, 60.0, 120.0), ..a.clone() })[0], "{name}: its ink must colour fresh lava");
            // Night is a dark sheet: all its lava is light, in its red and not its basalt ([`night_shows_its_lava`]).
            let night = name == "Night";
            assert_eq!(moved(TerrainAppearance { rock_basalt: [grey; 3], ..a.clone() }), [false, !night, false], "{name}: its basalt must colour old lava alone");
            assert_eq!(moved(TerrainAppearance { sand_red: [grey; 3], ..a.clone() }), [night, night, true], "{name}: its red must colour molten lava alone");
        }
        if a.ramp_strength > 0.0 {
            let desert = render::ElevationRamp::preset("Desert").expect("a shipped ramp");
            assert_eq!(moved(TerrainAppearance { ramp: desert, ..a.clone() })[..2], [true, true], "{name}: its ramp must colour lava");
        }
        if name == "Blueprint" {
            assert!(lava.iter().all(|c| c[2] > c[0] + 10.0), "a blueprint's lava must be blue: {lava:.0?}");
        }
        if name == "Tanaka relief" {
            assert!(lava[2][0] > lava[2][2] + 100.0, "under a coloured ramp molten lava stays red: {:.0?}", lava[2]);
        }
    }
}

/// Protects: Night's lava (the owner was told on 2026-12-27 that it is faint there and will be made clear). After the style's own grade, which takes two thirds of the
/// light, fresh, old and molten lava stand 6 or more from each other and from every ground of the style, from the lowest land to the peaks, and they are its red: warmer
/// than any ground there.
/// MUTATIONS, in `volcano_look`: `luma(top) > luma(c)` in `molten` as `true`; `EMBER` as 0.2; `rc.0 + rust.0` as `rc.0`; `if dark_sheet` as `if false`.
#[test]
fn night_shows_its_lava() {
    let a = styles().into_iter().find(|s| s.0 == "Night").expect("a style").1;
    let graded = |c: [f64; 3]| {
        let mut px = c.map(|v| v.round().clamp(0.0, 255.0) as u8);
        render::apply_color_grade(&a, &mut px, &[]);
        px.map(f64::from)
    };
    let g = (100.0, 120.0, 60.0);
    for h in [0.0, 0.2, 0.4, 0.6, 0.8, 1.0] {
        let laid = |years| {
            let px: Vec<[f64; 3]> = (0..400).map(|k| at_place(&a, h, 0.0, g, years, false, 0.0, 0.4, k)).collect();
            graded([0, 1, 2].map(|c| px.iter().map(|p| p[c]).sum::<f64>() / 400.0))
        };
        let crack = (0..400).map(|k| at_place(&a, h, 0.0, g, 5.0, true, 0.0, 0.4, k)).max_by(|x, y| x[0].total_cmp(&y[0])).unwrap();
        let lava = [("fresh", laid(60.0)), ("old", laid(3000.0)), ("molten", graded(crack))];
        for (i, (n, l)) in lava.iter().enumerate() {
            for (m, k) in &lava[..i] {
                assert!(apart(*l, *k) >= 6.0, "at {h}: {n} and {m} lava stand {:.1} apart", apart(*l, *k));
            }
            let r = a.ramp.sample(h).expect("a colour ramp");
            for (what, c) in [("forest", a.wood_dense[1]), ("rock", a.rock_scree[1]), ("grass", a.grass_temp[1]), ("red desert", a.sand_red[1]), ("snow", a.snow_perm[1])] {
                let ground = graded([c.0 + (r.0 - c.0) * 0.8, c.1 + (r.1 - c.1) * 0.8, c.2 + (r.2 - c.2) * 0.8]);
                assert!(apart(ground, *l) >= 6.0, "at {h}: {n} lava stands {:.1} from the {what}", apart(ground, *l));
                assert!(l[0] - l[2] > ground[0] - ground[2] + 10.0, "at {h}: {n} lava {l:?} is no warmer than the {what} {ground:?}");
            }
        }
    }
}

/// Protects: old lava in a style whose colour ramp takes the ground over (Tanaka relief, Night, Blueprint, Ink wash). Such a map draws no plants, so a flow half
/// overgrown by them must still be told from the ground, after the style's own grade: it stands about half as far from it as a bare one (0.46 to 0.53), without the
/// rule about a quarter (0.27); a flow grown over whole is gone there too. And bare lava of 60 000 years, which has the tone of plain rock, stands 6 or more from it.
/// MUTATIONS, in `volcano_look`: `RAMP_BARE` as 0.0; `RAMP_LIGHTEST` as 1.0.
#[test]
fn a_ramped_style_keeps_its_old_lava() {
    for (name, a) in styles().into_iter().filter(|s| s.1.ramp_strength >= 0.8) {
        let graded = |c: [f64; 3]| {
            let mut px = c.map(|v| v.round().clamp(0.0, 255.0) as u8);
            render::apply_color_grade(&a, &mut px, &[]);
            px.map(f64::from)
        };
        for h in [0.2, 0.4, 0.6] {
            let r = a.ramp.sample(h).expect("a colour ramp");
            let ground = (r.0, r.1, r.2);
            let stands = |years: f64, rain: f64| {
                let px: Vec<[f64; 3]> = (0..400).map(|k| at_place(&a, h, rain, ground, years, false, 0.0, 0.4, k)).collect();
                apart(graded([0, 1, 2].map(|c| px.iter().map(|p| p[c]).sum::<f64>() / 400.0)), graded([r.0, r.1, r.2]))
            };
            // 5 000 years under 500 mm of rain, a sixth of the wettest: the plants cover half of it (`volcano_look::cover`, the research's own point).
            let (bare, half, gone) = (stands(5000.0, 0.0), stands(5000.0, 1.0 / 6.0), stands(5000.0, 0.7));
            assert!(half >= 0.4 * bare && half < 0.7 * bare, "{name} at {h}: half overgrown {half:.1}, bare {bare:.1}");
            assert!(gone < 0.5, "{name} at {h}: grown over whole {gone:.1}");
            assert!(stands(60_000.0, 0.0) >= 6.0, "{name} at {h}: bare and old {:.1}", stands(60_000.0, 0.0));
        }
    }
}

/// Protects: what a style does in its own way. Toon fills a flow with flat colours: whatever its rubble, its cracks and its years, a flow is one of three. A pen
/// style draws the outline of a flow, a style without a pen does not. Snow hides an old flow and not a fresh one.
/// MUTATIONS, in `volcano_look::style_lava`: `flat` as 0.0; `FLAT_LOG_YEARS` as 5.0; `pen` as 0.0; `a.toon_outline` left out of it; `shows` as 1.0; the
/// last `mix` as `c`.
#[test]
fn a_style_treats_lava_in_its_own_way() {
    let g = (100.0, 120.0, 60.0);
    let of = |name: &str| styles().into_iter().find(|s| s.0 == name).expect("a style").1;
    let mut seen = std::collections::BTreeSet::new();
    for (years, active) in [(5.0, true), (60.0, false), (400.0, false), (2000.0, false), (9000.0, false)] {
        for k in 0..400 {
            seen.insert(at(&of("Cel / Toon"), g, years, active, 0.0, 0.4, k).map(|v| v.round() as i32));
        }
    }
    assert_eq!(seen.len(), 3, "{seen:?}");
    let dimmed = |name: &str| laid(&of(name), g, 60.0, false, 0.0, 0.0)[1] / laid(&of(name), g, 60.0, false, 0.0, 0.4)[1];
    // 1 less the pen's 0.8 of the style's 0.6, and of toon's keyline of 0.9.
    for (name, left) in [("Ink", 0.52), ("Cel / Toon", 0.28), ("Natural Vibrant", 1.0)] {
        assert!((dimmed(name) - left).abs() < 0.01, "{name}: the line is {:.2} of the flow", dimmed(name));
    }
    // Half the strength is half the lava.
    let half = laid(&TerrainAppearance { lava_style: 0.5, ..of("Natural Vibrant") }, g, 60.0, false, 0.0, 0.4)[0];
    assert!((half - (g.0 + laid(&of("Natural Vibrant"), g, 60.0, false, 0.0, 0.4)[0]) / 2.0).abs() < 0.01, "{half:.2}");
    let snow = (240.0, 240.0, 240.0);
    let on_snow = |years| apart(laid(&of("Natural Vibrant"), snow, years, false, 1.0, 0.4), [240.0; 3]);
    assert!(on_snow(20.0) > 40.0 && on_snow(3000.0) < 0.5, "{:.1} {:.1}", on_snow(20.0), on_snow(3000.0));
}

/// Protects: `lava_style` on the drawn map. It changes ground under lava and nothing else, and does nothing to Satellite relief, which keeps its own. An
/// active crater shows molten lava too, not only a flow. The shipped colour ramp sets the ground's brightness and does not colour lava.
/// MUTATIONS: `lava_in_style` without `self.volcano_look <= 0.0`; `volc.filter(|_| appearance.volcano_look > 0.0)` in `land_color` as `volc`; the crater's
/// `heat(ground_pair(..))` as 0.0; the ramp's `.filter(..)` in `land_color` left out; `|| self.appearance.lava_in_style()` in `volcano_at` left out;
/// `&& !appearance.lava_in_style()` in `volcano_index_for` left out; `&& lava > 0.25` in `land_color` as `&& false`.
#[test]
fn a_styles_lava_lies_where_the_lava_is() {
    let w = world(0.1);
    let on = |a: &TerrainAppearance| TerrainAppearance { lava_style: 1.0, ..a.clone() };
    let idx = index_for(&w, 20.0, &sat());
    assert!(screen(&ctx(&w, on(&sat()), Some(&idx))) == screen(&ctx(&w, sat(), Some(&idx))), "Satellite relief must keep its own lava");
    for (name, a) in styles() {
        let idx = index_for(&w, 20.0, &a);
        let c = ctx(&w, a.clone(), Some(&idx));
        let (with, without) = (screen(&c), screen(&ctx(&w, TerrainAppearance { lava_style: 0.0, ..a.clone() }, Some(&idx))));
        let (mut flows, mut crater) = (0, 0);
        for i in 0..GW * GH {
            let v = c.volcano_at((i % GW) as f64, (i / GW) as f64, 1.0);
            let flow = v.is_some_and(|v| v.flows.layers[0].is_some());
            // The shield's crater: half a km round its middle, more than the vent's own width.
            let near = v.and_then(|v| v.edifice).is_some_and(|p| p.a.d_km < 1.5);
            if with[i * 3..i * 3 + 3] != without[i * 3..i * 3 + 3] {
                assert!(flow || near, "{name}: cell {}, {} changed with no lava on it", i % GW, i / GW);
                flows += usize::from(flow);
                crater += usize::from(near && !flow);
            }
        }
        assert!(flows > 50 && crater > 0, "{name}: {flows} cells of flow and {crater} of crater changed");
    }
    // The shipped ramp, on and off, over cells that lava covers whole: the ground's brightness moves, the lava stays.
    let mut a = on(&TerrainAppearance::default().with_look(render::LOOK_VIBRANT));
    a.npr.peak_m = PEAK_M;
    assert!(a.ramp_strength > 0.0 && a.ramp_relief_only > 0.0, "premise: the app's own ramp");
    let idx = index_for(&w, 20.0, &a);
    let (ramp, plain) = (screen(&ctx(&w, a.clone(), Some(&idx))), screen(&ctx(&w, TerrainAppearance { ramp_strength: 0.0, ..a.clone() }, Some(&idx))));
    let moved = |x: usize, y: usize| (0..3).map(|k| ramp[(y * GW + x) * 3 + k].abs_diff(plain[(y * GW + x) * 3 + k])).max().unwrap();
    let covered = flow_cells(&idx, 0.999, 1.5);
    assert!(covered.len() > 5 && covered.iter().all(|&(x, y, _)| moved(x, y) <= 1), "{} cells; the ramp coloured lava", covered.len());
    assert!((0..GH).any(|y| moved(5, y) > 3), "premise: the ramp moves the ground");
    // Tanaka's white and black lines, on and off, over the same cells: on lava the line is the plain contour, beside it Tanaka's own.
    (a.npr.contours, a.npr.contour_m, a.npr.tanaka) = (0.8, 50.0, 0.9);
    let (two, plain) = (screen(&ctx(&w, a.clone(), Some(&idx))), screen(&ctx(&w, TerrainAppearance { npr: render::Npr { tanaka: 0.0, ..a.npr.clone() }, ..a.clone() }, Some(&idx))));
    let same = |x: usize, y: usize| two[(y * GW + x) * 3..][..3] == plain[(y * GW + x) * 3..][..3];
    assert!(covered.iter().all(|&(x, y, _)| same(x, y)), "Tanaka's lines hide lava");
    assert!((0..GW * GH).any(|i| !same(i % GW, i / GW)), "premise: Tanaka's lines are drawn");
}

/// Protects: reproducibility through the app's constructor: the same world
/// gives the same flows, and a table that differs only in one edifice's
/// recorded position gives different ones (the salt reads the position).
#[test]
fn flows_are_reproducible_from_the_table_and_the_field() {
    let w = world(0.6);
    let (a, b) = (index_for(&w, 20.0, &sat()), index_for(&w, 20.0, &sat()));
    assert_eq!(a.lava_flows().unwrap().flows(), b.lava_flows().unwrap().flows());
    let mut e = shield(20.0);
    e.cx += 1.0;
    let moved = render::volcano_index_for(&[e], &w.field, GW, GH, SEA, Some(MAP_KM), &sat(), None);
    assert_ne!(a.lava_flows().unwrap().flows(), moved.lava_flows().unwrap().flows());
    // And no scale, no flows: an unknown peak altitude traces nothing.
    let mut nopeak = sat();
    nopeak.npr.peak_m = 0.0;
    assert!(index_for(&w, 20.0, &nopeak).lava_flows().is_none());
}

// ===========================================================================
// The census harness on real worlds
// ===========================================================================


/// `lod_bridge::TILE_PX`, restated (as `zoom_detail_ladder.rs` does).
const TILE_PX: usize = 256;
/// `lod_bridge::MAX_LEVEL`, restated.
const MAX_LEVEL: i32 = 10;
/// The assessment's capture size (`RENDER_TARGET_GAP_ASSESSMENT_2026-10-17.md` §1).
const SCREEN_W: usize = 950;
// The capture height, 858 px: the second half of the assessment's 950 x 858 capture size (`SCREEN_W` is its width).
const SCREEN_H: usize = 858;
/// Screen pixels per coarse cell at each rung (the assessment's).
const RUNGS: [(&str, f64); 3] = [("x4", 1.86), ("x16", 7.42), ("x64", 29.7)];

/// One census world: a tag for file names, the seed and an optional world-structure archetype (`None` is the Classic world).
struct WorldSpec {
    tag: &'static str,
    seed: i32,
    archetype: Option<[f64; 5]>,
}

/// `lib.rs`'s `ARCHETYPES` Archipelago row, quoted (private to the cdylib).
const ARCHIPELAGO: [f64; 5] = [0.15, 0.90, 0.80, 0.30, 0.50];
/// A Hawaii-like world: the World Structure model with little continent,
/// much fragmentation, low tectonic energy, a deep ocean and the hotspot
/// density at its top, so the land is mostly hotspot shields in open ocean.
/// A judgement of the five knobs, not an archetype the app lists.
const HAWAII_LIKE: [f64; 5] = [0.05, 0.85, 0.25, 0.85, 1.0];

/// The brief's worlds (71077345, 24601's archipelago, 314159) and the
/// Hawaii-like one.
const WORLDS: [WorldSpec; 4] = [
    WorldSpec { tag: "s71077345_classic", seed: 71077345, archetype: None },
    WorldSpec { tag: "s24601_archipelago", seed: 24601, archetype: Some(ARCHIPELAGO) },
    WorldSpec { tag: "s314159_classic", seed: 314159, archetype: None },
    // Seed 8: the first seed of `find_young_shield_worlds`' 1..30 scan whose
    // youngest land shield is active (24 years, 35 km radius).
    WorldSpec { tag: "s8_hawaii", seed: 8, archetype: Some(HAWAII_LIKE) },
];

/// The app's default parameters at the given grid for a census world: its seed, 800 km, sea level 0.42 and its archetype's five sliders when it has one.
fn world_params(w: &WorldSpec, gw: usize, gh: usize) -> cartalith_engine::WorldParams {
    let mut p = params::defaults();
    p.gw = gw;
    p.gh = gh;
    p.tect.seed = w.seed;
    p.map_width_km = 800.0;
    p.sea_level = 0.42;
    if let Some(k) = w.archetype {
        p.world_structure = cartalith_engine::WorldStructureParams { enabled: true, continentality: k[0], fragmentation: k[1], tectonic_energy: k[2], ocean_depth: k[3], hotspot_density: k[4] };
        cartalith_engine::apply_world_structure_derivation(&mut p); // F28: the archetype's tectonics, as before the switch
    }
    p
}

/// One deep-zoom tile through the shipped path (`pyramid_tile_padded` then the water-aware colouriser), returned with its pixel size and bounds; fails if the colouriser returns the wrong length.
fn tile(ctx: &RenderCtx, tf: &TileFields, z: i32, col: u32, row: u32, seed: i32) -> (Vec<u8>, usize, usize, TileBounds) {
    let (gw, gh) = (ctx.gw, ctx.gh);
    let b = pyramid_tile_bounds(gw, gh, z, col, row);
    let n = pyramid_dims(z).cols as usize;
    let d = tile_dims(&Region { x: 0, y: 0, w: gw - 1, h: gh - 1 }, n, n, TILE_PX);
    let tb = TileBounds { x: b.x, y: b.y, w: b.w, h: b.h };
    let pad = render::tile_halo_px(ctx, d.w, d.h, tb);
    let opts = render::tile_amplify_opts(ctx, seed, cartalith_terrain::amplify::z_base_for_tile_size(TILE_PX));
    let (w, h, data) = pyramid_tile_padded(ctx.field, gw, gh, ChunkId::new(z as u32, col, row), TILE_PX, pad, &opts);
    let rgba = render::render_biome_tile_rgba_water(ctx, &data, None, w, h, pad, tb, tf, None);
    assert_eq!(rgba.len(), w * h * 4, "the colouriser refused the tile");
    (rgba, w, h, tb)
}

/// The deep-zoom view at `ppc` screen pixels per cell around `(gx, gy)`, as
/// the shell composites it (child level morphed over its parent).
fn frame(ctx: &RenderCtx, tf: &TileFields, gx: f64, gy: f64, ppc: f64, seed: i32) -> Vec<u8> {
    let z = pyramid_level_for_zoom(ppc, ctx.gw as f64, TILE_PX as f64, Some(MAX_LEVEL));
    let want = f64::max(1.0, ctx.gw as f64 * ppc / TILE_PX as f64);
    let t = (want.log2() - z as f64 + 0.5).clamp(0.0, 1.0);
    let morph = t * t * (3.0 - 2.0 * t);
    let child = level_frame(ctx, tf, gx, gy, ppc, seed, z);
    if z == 0 || morph >= 1.0 {
        return child;
    }
    let parent = level_frame(ctx, tf, gx, gy, ppc, seed, z - 1);
    child.iter().zip(&parent).map(|(&c, &p)| (p as f64 + (c as f64 - p as f64) * morph).round() as u8).collect()
}

/// A 950 x 858 RGB frame at pyramid level `z`, centred on `(gx, gy)` at `ppc` screen pixels per base cell, composed from the level's tiles (cached per frame).
fn level_frame(ctx: &RenderCtx, tf: &TileFields, gx: f64, gy: f64, ppc: f64, seed: i32, z: i32) -> Vec<u8> {
    let (gw, gh) = (ctx.gw, ctx.gh);
    let n = pyramid_dims(z).cols;
    let step_x = (gw - 1) as f64 / n as f64;
    let step_y = (gh - 1) as f64 / n as f64;
    let mut cache: HashMap<(u32, u32), (Vec<u8>, usize, usize, TileBounds)> = HashMap::new();
    let mut out = vec![0u8; SCREEN_W * SCREEN_H * 3];
    for sy in 0..SCREEN_H {
        let cy = (gy + (sy as f64 + 0.5 - SCREEN_H as f64 / 2.0) / ppc).clamp(0.0, (gh - 1) as f64);
        let row = ((cy / step_y) as u32).min(n - 1);
        for sx in 0..SCREEN_W {
            let cx = (gx + (sx as f64 + 0.5 - SCREEN_W as f64 / 2.0) / ppc).clamp(0.0, (gw - 1) as f64);
            let col = ((cx / step_x) as u32).min(n - 1);
            let t = cache.entry((col, row)).or_insert_with(|| tile(ctx, tf, z, col, row, seed));
            let (rgba, w, h, tb) = (&t.0, t.1, t.2, t.3);
            let fx = ((cx - tb.x) / tb.w * (w - 1) as f64).clamp(0.0, (w - 1) as f64);
            let fy = ((cy - tb.y) / tb.h * (h - 1) as f64).clamp(0.0, (h - 1) as f64);
            let (x0, y0) = (fx as usize, fy as usize);
            let (x1, y1) = ((x0 + 1).min(w - 1), (y0 + 1).min(h - 1));
            let (tx, ty) = (fx - x0 as f64, fy - y0 as f64);
            for c in 0..3 {
                let p = |x: usize, y: usize| rgba[(y * w + x) * 4 + c] as f64;
                let v = (p(x0, y0) * (1.0 - tx) + p(x1, y0) * tx) * (1.0 - ty) + (p(x0, y1) * (1.0 - tx) + p(x1, y1) * tx) * ty;
                out[(sy * SCREEN_W + sx) * 3 + c] = v.round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    out
}

/// The base map at fit (x1): one pixel per cell (`cell_color` + the finish),
/// shown at `ppc` screen pixels per cell around `(gx, gy)`, nearest.
fn base_frame(ctx: &RenderCtx, gx: f64, gy: f64, ppc: f64) -> Vec<u8> {
    let (gw, gh) = (ctx.gw, ctx.gh);
    let mut rgb = vec![0u8; gw * gh * 3];
    for y in 0..gh {
        for x in 0..gw {
            let (r, g, b) = render::cell_color(ctx, x, y);
            let o = (y * gw + x) * 3;
            rgb[o] = (r * 255.0) as u8;
            rgb[o + 1] = (g * 255.0) as u8;
            rgb[o + 2] = (b * 255.0) as u8;
        }
    }
    let inf = render::build_grade_influence(ctx, gw, gh);
    render::finish_raster(ctx.appearance(), &mut rgb, gw, gh, ctx.world, &inf, render::ColorSpace::Srgb);
    let mut out = vec![0u8; SCREEN_W * SCREEN_H * 3];
    for sy in 0..SCREEN_H {
        let cy = gy + (sy as f64 + 0.5 - SCREEN_H as f64 / 2.0) / ppc;
        for sx in 0..SCREEN_W {
            let cx = gx + (sx as f64 + 0.5 - SCREEN_W as f64 / 2.0) / ppc;
            if cx < 0.0 || cy < 0.0 || cx >= gw as f64 || cy >= gh as f64 {
                continue;
            }
            let o = ((cy as usize) * gw + cx as usize) * 3;
            out[(sy * SCREEN_W + sx) * 3..(sy * SCREEN_W + sx) * 3 + 3].copy_from_slice(&rgb[o..o + 3]);
        }
    }
    out
}

/// Writes an RGB frame as a lossless PNG; refuses a single-colour frame, so a vacuously empty render fails instead of being saved.
fn write_png(path: &str, w: usize, h: usize, rgb: Vec<u8>) {
    assert!(rgb.iter().any(|&v| v != rgb[0]), "an empty frame: {path}");
    let png = cartalith_assets::raster::encode_png_rgb8(w as u32, h as u32, rgb, cartalith_assets::raster::PngColour::Data).unwrap();
    std::fs::write(path, png).unwrap();
}

/// Before and after side by side with a 6 px white gutter.
fn side_by_side(a: &[u8], b: &[u8]) -> (usize, Vec<u8>) {
    let w = SCREEN_W * 2 + 6;
    let mut out = vec![255u8; w * SCREEN_H * 3];
    for y in 0..SCREEN_H {
        out[y * w * 3..y * w * 3 + SCREEN_W * 3].copy_from_slice(&a[y * SCREEN_W * 3..(y + 1) * SCREEN_W * 3]);
        let o = y * w * 3 + (SCREEN_W + 6) * 3;
        out[o..o + SCREEN_W * 3].copy_from_slice(&b[y * SCREEN_W * 3..(y + 1) * SCREEN_W * 3]);
    }
    (w, out)
}

/// Median of a list (empty: NaN).
fn median(mut v: Vec<f64>) -> f64 {
    if v.is_empty() {
        return f64::NAN;
    }
    v.sort_by(|a, b| a.total_cmp(b));
    v[v.len() / 2]
}

/// Per frame, over the screen pixels a flow covers by at least half (the
/// renderer's own coverage at each pixel's grid position -- selected by the
/// INPUT, never by colour): pixel count, mean luma, the largest `b - r`
/// (blueness; water reads well above 20), distinct colours and the mean
/// absolute luma gradient to the right/down neighbour (detail).
fn flow_measures(buf: &[u8], fl: &cartalith_terrain::lava_flows::LavaFlows, kpc: f64, gx: f64, gy: f64, ppc: f64) -> (usize, f64, i32, usize, f64) {
    let luma = |o: usize| 0.2126 * buf[o] as f64 + 0.7152 * buf[o + 1] as f64 + 0.0722 * buf[o + 2] as f64;
    let (mut n, mut lsum, mut blue, mut grad, mut gn) = (0usize, 0.0, i32::MIN, 0.0, 0usize);
    let mut colours = std::collections::HashSet::new();
    let px_km = kpc / ppc;
    for sy in (0..SCREEN_H - 1).step_by(2) {
        let cy = gy + (sy as f64 + 0.5 - SCREEN_H as f64 / 2.0) / ppc;
        for sx in (0..SCREEN_W - 1).step_by(2) {
            let cx = gx + (sx as f64 + 0.5 - SCREEN_W as f64 / 2.0) / ppc;
            let Some(f) = volcano_look::flow_px(fl, cx, cy, kpc, px_km).layers[0] else { continue };
            if f.cov < 0.5 {
                continue;
            }
            let o = (sy * SCREEN_W + sx) * 3;
            let (r, g, b) = (buf[o] as i32, buf[o + 1] as i32, buf[o + 2] as i32);
            n += 1;
            let l = luma(o);
            lsum += l;
            blue = blue.max(b - r);
            colours.insert((r, g, b));
            grad += (luma(o + 3) - l).abs() + (luma(o + SCREEN_W * 3) - l).abs();
            gn += 2;
        }
    }
    (n, lsum / n.max(1) as f64, blue, colours.len(), grad / gn.max(1) as f64)
}

/// Protects: ruling DA step 1's census: per world, the traced flows' statistics and,
/// for the longest flow, a flow that reached the sea and an active flow,
/// before/after frames at x1/x4/x16/x64 with the flow measures. Satellite
/// relief at the Quality tier, as the app draws it.
#[test]
#[ignore = "generates 2048x1311 worlds and renders zoom frames; run explicitly with --release"]
fn lava_census() {
    let out = std::env::var("LV_OUT").ok();
    if let Some(o) = out.as_ref() {
        std::fs::create_dir_all(o).unwrap();
    }
    let only: Option<String> = std::env::var("LV_ONLY").ok();
    let frames = std::env::var("LV_FRAMES").map(|v| v != "0").unwrap_or(true);
    let (gw, gh) = (2048usize, 1311usize);
    for w in &WORLDS {
        if only.as_ref().is_some_and(|o| !w.tag.contains(o.as_str())) {
            continue;
        }
        let p = world_params(w, gw, gh);
        let ws = cartalith_engine::generate_terrain(&p);
        let kpc = p.map_width_km / gw as f64;
        let Some(vt) = ws.volcanoes.as_ref() else {
            println!("== {}: no volcano table", w.tag);
            continue;
        };
        let land = ws.field.iter().filter(|&&h| h as f64 > ws.sea_level).count() as f64 / ws.field.len() as f64;
        let mut a_on = TerrainAppearance::for_tier(QualityTier::Quality).with_look(LOOK_SATELLITE);
        a_on.npr.peak_m = p.peak_m;
        let mut a_off = a_on.clone();
        a_off.lava_flows = 0.0;
        let t0 = std::time::Instant::now();
        let idx = render::volcano_index_for(vt, &ws.field, gw, gh, ws.sea_level, Some(p.map_width_km), &a_on, None);
        let trace_ms = t0.elapsed().as_secs_f64() * 1e3;
        let fl = idx.lava_flows().expect("the app look traces flows");
        let kinds = |k: EdificeKind| vt.iter().filter(|e| e.kind == Some(k)).count();
        let acts = |a: volcano_attr::Activity| vt.iter().filter(|e| e.kind.is_some() && volcano_attr::activity(e) == a).count();
        println!(
            "== {}: land {:.2}; {} edifices (cinder {}, strato {}, shield {}; active {}, dormant {}, extinct {}); {} flows traced in {:.1} ms",
            w.tag,
            land,
            vt.len(),
            kinds(EdificeKind::Cinder),
            kinds(EdificeKind::Strato),
            kinds(EdificeKind::Shield),
            acts(volcano_attr::Activity::Active),
            acts(volcano_attr::Activity::Dormant),
            acts(volcano_attr::Activity::Extinct),
            fl.flows().len(),
            trace_ms
        );
        let lens: Vec<f64> = fl.flows().iter().map(|l| l.len_km).collect();
        let sea = fl.flows().iter().filter(|l| l.reached_sea).count();
        let active = fl.flows().iter().filter(|l| l.active).count();
        let branches = fl.flows().iter().filter(|l| l.pts[0].s_km > 0.0).count();
        let maxlen = lens.iter().copied().fold(0.0, f64::max);
        println!("   lengths km: median {:.1}, max {:.1}; reached the sea {sea}; active {active}; branches {branches}", median(lens.clone()), maxlen);
        // Ruling DB item 1: the rift edifices, the trend each recorded, and
        // the fissure field drawn from it.
        {
            use cartalith_terrain::lava_flows::FlowSource;
            let rifts: Vec<_> = vt.iter().filter(|e| e.setting == VolcanicSetting::Rift).collect();
            let with_b = rifts.iter().filter(|e| e.rift_bearing.is_some()).count();
            let young = rifts.iter().filter(|e| e.rift_bearing.is_some() && e.kind.is_some() && volcano_attr::activity(e) != volcano_attr::Activity::Extinct).count();
            let segs: Vec<f64> = fl.flows().iter().filter(|l| l.source == FlowSource::Fissure).map(|l| l.len_km).collect();
            let fed: Vec<f64> = fl.flows().iter().filter(|l| l.source == FlowSource::FissureFed).map(|l| l.len_km).collect();
            let bearings: Vec<String> = rifts.iter().filter_map(|e| e.rift_bearing).map(|b| format!("{:.0}", b.to_degrees())).collect();
            println!(
                "   rift edifices {} (trend recorded {with_b}, active or dormant {young}; trends deg [{}]); fissure segments {} (total {:.1} km), fed flows {} (median {:.1} km, to the sea {})",
                rifts.len(),
                bearings.join(" "),
                segs.len(),
                segs.iter().sum::<f64>(),
                fed.len(),
                median(fed.clone()),
                fl.flows().iter().filter(|l| l.source == FlowSource::FissureFed && l.reached_sea).count()
            );
        }
        for kind in [EdificeKind::Shield, EdificeKind::Strato, EdificeKind::Cinder] {
            let ends: Vec<String> = [FlowEnd::Budget, FlowEnd::Sea, FlowEnd::Ponded, FlowEnd::Stalled, FlowEnd::Edge]
                .iter()
                .map(|&e| format!("{e:?} {}", fl.flows().iter().filter(|l| l.end == e && vt[l.edifice as usize].kind == Some(kind)).count()))
                .collect();
            println!("   {:<7} ends: {}", kind.key(), ends.join(", "));
        }
        for kind in [EdificeKind::Shield, EdificeKind::Strato, EdificeKind::Cinder] {
            let l: Vec<f64> = fl.flows().iter().filter(|l| vt[l.edifice as usize].kind == Some(kind)).map(|l| l.len_km).collect();
            let w_km: Vec<f64> = fl.flows().iter().filter(|l| vt[l.edifice as usize].kind == Some(kind)).flat_map(|l| l.pts.iter().map(|p| 2.0 * p.hw_km as f64)).collect();
            if !l.is_empty() {
                println!("   {:<7} {} flows, length median {:.1} km (max {:.1}), width median {:.2} km (max {:.2})", kind.key(), l.len(), median(l.clone()), l.iter().copied().fold(0.0, f64::max), median(w_km.clone()), w_km.iter().copied().fold(0.0, f64::max));
            }
        }
        // What each pick's flow is, and what the look decides at its pick
        // point (the flow's own age, width and bare share in this rain).
        let describe = |what: &str, l: &cartalith_terrain::lava_flows::LavaFlow, u: f64| {
            let pt = l.pts[((l.pts.len() - 1) as f64 * u) as usize];
            let (x, y) = (pt.x as f64, pt.y as f64);
            let i = (y as usize).min(gh - 1) * gw + (x as usize).min(gw - 1);
            let v = volcano_look::sample_px(&idx, x, y, kpc, kpc / 7.42, true);
            let g = v.map(|v| volcano_look::ground_px(&a_on, &v, ws.rainfall[i] as f64, 0.5, 1.0));
            println!(
                "   {what}: edifice #{} {} {}, {:.0} yr, {:.1} km, sea {}, hw at pick {:.2} km, rain {:.2}, bare {:.2}, rock {:?}",
                l.edifice,
                vt[l.edifice as usize].kind.map_or("-", |k| k.key()),
                volcano_attr::activity(&vt[l.edifice as usize]).key(),
                l.years,
                l.len_km,
                l.reached_sea,
                l.pts[((l.pts.len() - 1) as f64 * u) as usize].hw_km,
                ws.rainfall[i],
                g.map_or(-1.0, |g| g.bare),
                g.map(|g| (g.rock.0 as i32, g.rock.1 as i32, g.rock.2 as i32))
            );
        };
        for (k, e) in vt.iter().enumerate().filter(|(_, e)| e.kind.is_some() && volcano_attr::years(e) < 1000.0) {
            // Per flow: its length, why it ended, and the straight-line
            // distance from its first point to its last (km) -- a walk that
            // circles shows a distance far under its length.
            let mine: Vec<String> = fl
                .flows()
                .iter()
                .filter(|l| l.edifice as usize == k)
                .map(|l| {
                    let (a, b) = (l.pts[0], *l.pts.last().unwrap());
                    format!("{:.1}km/{:?}/net {:.1}", l.len_km - a.s_km as f64, l.end, (a.x - b.x).hypot(a.y - b.y) as f64 * kpc)
                })
                .collect();
            println!("   young #{k} {} {:.0} yr r {:.1} km at ({:.0},{:.0}): {}", e.kind.unwrap().key(), volcano_attr::years(e), e.r * kpc, e.cx, e.cy, mine.join(" "));
        }
        for l in fl.flows().iter().filter(|l| l.len_km > 8.0) {
            describe("long flow", l, 0.5);
        }
        // A diagnostic plan (`LV_PLAN=1`): around the edifice of the longest
        // flow, the height field in grey (sea blue) at 3 px a cell with every
        // flow's centre line drawn over it (red young to yellow old), so the
        // walk itself can be judged apart from the look.
        if let (Some(o), true) = (out.as_ref(), std::env::var("LV_PLAN").is_ok_and(|v| v == "1"))
            && let Some(lmax) = fl.flows().iter().max_by(|a, b| a.len_km.total_cmp(&b.len_km))
        {
            let ek = lmax.edifice;
            let pts: Vec<_> = fl.flows().iter().filter(|l| l.edifice == ek).flat_map(|l| l.pts.iter()).collect();
            let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
            for q in &pts {
                x0 = x0.min(q.x);
                y0 = y0.min(q.y);
                x1 = x1.max(q.x);
                y1 = y1.max(q.y);
            }
            let (x0, y0) = ((x0 as i64 - 20).max(0) as usize, (y0 as i64 - 20).max(0) as usize);
            let (x1, y1) = (((x1 as usize) + 20).min(gw - 1), ((y1 as usize) + 20).min(gh - 1));
            let sc = 3usize;
            let (pw, ph) = ((x1 - x0 + 1) * sc, (y1 - y0 + 1) * sc);
            let mut img = vec![0u8; pw * ph * 3];
            for py in 0..ph {
                for px in 0..pw {
                    let (gx, gy) = (x0 + px / sc, y0 + py / sc);
                    let h = ws.field[gy * gw + gx] as f64;
                    let o3 = (py * pw + px) * 3;
                    if h < ws.sea_level {
                        img[o3..o3 + 3].copy_from_slice(&[30, 60, 120]);
                    } else {
                        let v = (40.0 + 215.0 * ((h - ws.sea_level) / (1.0 - ws.sea_level)).sqrt()) as u8;
                        img[o3..o3 + 3].copy_from_slice(&[v, v, v]);
                    }
                }
            }
            for l in fl.flows().iter().filter(|l| l.edifice == ek) {
                let t = ((l.years.log10() - 1.0) / 4.5).clamp(0.0, 1.0);
                let col = [255u8, (255.0 * t) as u8, 0];
                for w2 in l.pts.windows(2) {
                    for k in 0..12 {
                        let f = k as f32 / 12.0;
                        let (gx, gy) = (w2[0].x + (w2[1].x - w2[0].x) * f, w2[0].y + (w2[1].y - w2[0].y) * f);
                        let (px, py) = (((gx - x0 as f32) * sc as f32) as usize, ((gy - y0 as f32) * sc as f32) as usize);
                        if px < pw && py < ph {
                            img[(py * pw + px) * 3..(py * pw + px) * 3 + 3].copy_from_slice(&col);
                        }
                    }
                }
            }
            write_png(&format!("{o}/{}_plan.png", w.tag), pw, ph, img);
        }
        if !frames {
            continue;
        }
        let Some(o) = out.as_ref() else { continue };
        let lith = cartalith_civ::build_lithology(&ws.field, &ws.age_field, &ws.volcanic_field, &ws.crust_field, &ws.resistance_field, &ws.rainfall, ws.sea_level);
        let lakes = render::water_bodies_floored(&ws.field, &ws.rainfall, gw, gh, ws.sea_level, p.world, None).classification;
        let pre_on = GridPrecompute::build(&ws.field, &ws.temperature, &ws.rainfall, Some(&ws.flow_discharge), gw, gh, ws.sea_level, p.world, &a_on, Some(p.map_width_km));
        let pre_off = GridPrecompute::build(&ws.field, &ws.temperature, &ws.rainfall, Some(&ws.flow_discharge), gw, gh, ws.sea_level, p.world, &a_off, Some(p.map_width_km));
        let idx_off = render::volcano_index_for(vt, &ws.field, gw, gh, ws.sea_level, Some(p.map_width_km), &a_off, None);
        let c_on = RenderCtx::from_precomputed(&ws.field, &ws.temperature, &ws.rainfall, Some(&ws.flow_discharge), gw, gh, ws.sea_level, p.world, 55.0, 5.0, a_on.clone(), &pre_on)
            .expect("context")
            .with_lithology(&lith)
            .with_lakes(&lakes)
            .with_volcanoes(&idx);
        let c_off = RenderCtx::from_precomputed(&ws.field, &ws.temperature, &ws.rainfall, Some(&ws.flow_discharge), gw, gh, ws.sea_level, p.world, 55.0, 5.0, a_off.clone(), &pre_off)
            .expect("context")
            .with_lithology(&lith)
            .with_lakes(&lakes)
            .with_volcanoes(&idx_off);
        let (tf_on, tf_off) = (TileFields::new(&c_on, None), TileFields::new(&c_off, None));
        let fit = SCREEN_W as f64 / gw as f64;
        let (b1_off, b1_on) = (base_frame(&c_off, gw as f64 / 2.0, gh as f64 / 2.0, fit), base_frame(&c_on, gw as f64 / 2.0, gh as f64 / 2.0, fit));
        let (sw, sbs) = side_by_side(&b1_off, &b1_on);
        write_png(&format!("{o}/{}_x1_before_after.png", w.tag), sw, SCREEN_H, sbs);
        // The picks: the longest flow (its middle), a flow that reached the
        // sea (its end), an active flow (a third of the way down).
        let mut picks: Vec<(&str, f64, f64)> = Vec::new();
        let at = |l: &cartalith_terrain::lava_flows::LavaFlow, u: f64| {
            let p = l.pts[((l.pts.len() - 1) as f64 * u) as usize];
            (p.x as f64, p.y as f64)
        };
        if let Some(l) = fl.flows().iter().max_by(|a, b| a.len_km.total_cmp(&b.len_km)) {
            let (x, y) = at(l, 0.5);
            picks.push(("longest", x, y));
        }

        if let Some(l) = fl.flows().iter().filter(|l| l.reached_sea).max_by(|a, b| a.len_km.total_cmp(&b.len_km)) {
            let (x, y) = at(l, 0.95);
            picks.push(("sea", x, y));
        }
        if let Some(l) = fl.flows().iter().filter(|l| l.active).max_by(|a, b| a.len_km.total_cmp(&b.len_km)) {
            let (x, y) = at(l, 0.33);
            picks.push(("active", x, y));
        }
        // Ruling DB item 1: the longest fissure segment of the youngest
        // fissured edifice away from the map edges (its middle).
        if let Some(l) = fl
            .flows()
            .iter()
            .filter(|l| l.source == cartalith_terrain::lava_flows::FlowSource::Fissure)
            // At least 120 cells from every map edge, so the x4 frame does
            // not run off the grid.
            .filter(|l| {
                let m = l.pts[l.pts.len() / 2];
                (120.0..(gw - 120) as f32).contains(&m.x) && (120.0..(gh - 120) as f32).contains(&m.y)
            })
            .min_by(|a, b| a.years.total_cmp(&b.years).then(b.len_km.total_cmp(&a.len_km)))
        {
            let (x, y) = at(l, 0.5);
            let fp = volcano_look::flow_px(fl, x, y, kpc, kpc / 7.42);
            println!("   fissure pick: {} pts, hw {:.3} km, {:.0} yr, active {}; at its middle {:?}", l.pts.len(), l.pts[0].hw_km, l.years, l.active, fp.layers.iter().flatten().map(|f| (f.flow, f.fissure, (f.cov * 100.0).round())).collect::<Vec<_>>());
            picks.push(("fissure", x, y));
        }
        // Owner check (the brief): 71077345's largest edifice at x4, for
        // the caldera-lake straight edge an earlier agent noticed.
        if w.seed == 71077345
            && let Some(e) = vt.iter().filter(|e| e.kind.is_some()).max_by(|a, b| a.r.total_cmp(&b.r))
        {
            picks.push(("largest_edifice", e.cx, e.cy));
        }
        for (what, gx, gy) in picks {
            println!("   frames: {what} at ({gx:.0}, {gy:.0})");
            for &(rung, ppc) in &RUNGS {
                let f_off = frame(&c_off, &tf_off, gx, gy, ppc, w.seed);
                let f_on = frame(&c_on, &tf_on, gx, gy, ppc, w.seed);
                let (mo, mn) = (flow_measures(&f_off, fl, kpc, gx, gy, ppc), flow_measures(&f_on, fl, kpc, gx, gy, ppc));
                println!(
                    "     {rung:<3} on flows: before n {} L {:.1} b-r max {} colours {} grad {:.2} | after n {} L {:.1} b-r max {} colours {} grad {:.2}",
                    mo.0, mo.1, mo.2, mo.3, mo.4, mn.0, mn.1, mn.2, mn.3, mn.4
                );
                let (sw, sbs) = side_by_side(&f_off, &f_on);
                write_png(&format!("{o}/{}_{what}_{rung}_before_after.png", w.tag), sw, SCREEN_H, sbs);
                // `LV_PLAN=1`: the same "after" frame with every flow's
                // centre line drawn over it in red (young) to yellow (old),
                // so the walk and the look can be read against each other.
                if std::env::var("LV_PLAN").is_ok_and(|v| v == "1") {
                    let mut ov = f_on.clone();
                    for l in fl.flows() {
                        let t = ((l.years.log10() - 1.0) / 4.5).clamp(0.0, 1.0);
                        for w2 in l.pts.windows(2) {
                            for k in 0..8 {
                                let f = k as f64 / 8.0;
                                let (cx, cy) = (w2[0].x as f64 + (w2[1].x - w2[0].x) as f64 * f, w2[0].y as f64 + (w2[1].y - w2[0].y) as f64 * f);
                                let sx = ((cx - gx) * ppc + SCREEN_W as f64 / 2.0) as i64;
                                let sy = ((cy - gy) * ppc + SCREEN_H as f64 / 2.0) as i64;
                                if sx >= 0 && sy >= 0 && (sx as usize) < SCREEN_W && (sy as usize) < SCREEN_H {
                                    let o3 = (sy as usize * SCREEN_W + sx as usize) * 3;
                                    ov[o3..o3 + 3].copy_from_slice(&[255, (255.0 * t) as u8, 0]);
                                }
                            }
                        }
                    }
                    write_png(&format!("{o}/{}_{what}_{rung}_plan.png", w.tag), SCREEN_W, SCREEN_H, ov);
                }
            }
        }
    }
}


/// Protects: finds Hawaii-like worlds (`HAWAII_LIKE`) whose youngest shield is young:
/// a seed search for the census, printing each seed's youngest shield's age.
/// `LV_SEEDS=<from>..<to>`.
#[test]
#[ignore = "generates many worlds; run explicitly with --release"]
fn find_young_shield_worlds() {
    let r = std::env::var("LV_SEEDS").unwrap_or_else(|_| "1..20".into());
    let (a, b) = r.split_once("..").map(|(a, b)| (a.parse::<i32>().unwrap(), b.parse::<i32>().unwrap())).unwrap();
    for seed in a..b {
        let w = WorldSpec { tag: "scan", seed, archetype: Some(HAWAII_LIKE) };
        let p = world_params(&w, 2048, 1311);
        let ws = cartalith_engine::generate_terrain(&p);
        let Some(vt) = ws.volcanoes.as_ref() else { continue };
        let young = vt.iter().filter(|e| e.kind == Some(EdificeKind::Shield) && ws.field[(e.cy as usize).min(1310) * 2048 + (e.cx as usize).min(2047)] as f64 > ws.sea_level).map(|e| (volcano_attr::years(e), e.r * 800.0 / 2048.0)).min_by(|x, y| x.0.total_cmp(&y.0));
        println!("seed {seed}: youngest shield on land {young:?}");
    }
}

/// Protects: the brief's "caldera lake cut by a straight edge" on 71077345, re-opened
/// (2026-10-25): the edge is the contour where H2's soft ceiling
/// (`orogen::soft_ceiling`, knee 0.9) saturates. A tall cone stamped on
/// ground already near the top leaves a stamped height far above 1, which
/// the tanh squeezes into the last few thousandths, so the part of the cone
/// on the high side is flat at the ceiling and its edge follows a contour of
/// the ground beneath, not the cone. This census counts, per world, the
/// land cells at the ceiling (final height at least 0.999) and how many of
/// them lie on an edifice's disc, and lists the edifices with any.
///
/// Measured 2026-10-25 (app defaults before Ruling DB; `CEIL_ARM=old` now): 849, 328, 2 114 and 33 625 ceiling
/// cells on 71077345, 24601's archipelago, 314159 and the Hawaii-like seed 8
/// (0.05, 0.08, 0.11 and 25.04 % of the land), every one on an edifice. A
/// trial that scaled each cone to keep its summit under the ceiling cut them
/// to 493 / 4 / 57 / 12 759 but left 71077345's edge visible (its largest
/// stratocone's disc covers a plateau already at the ceiling) and failed
/// the settlement bar on the archipelago (0.265 within 3 cells: World
/// Structure re-anchors the sea level on the height histogram), so it was
/// not kept (`STATUS.md`, Ruling DA).
///
/// Ruling DB item 3 (owner, 2026-10-25) chose the higher world ceiling
/// (`TectonicParams::high_ceiling`, top `orogen::high_ceiling_top`). `CEIL_ARM`
/// picks the arm: `app` (default, the ceiling on) or `old` (off, the top at
/// 1). Each world's line adds the arm's top, the cells within 0.001 of it
/// (a flat cap at the top), the field's maximum in metres, the sea level and
/// an FNV digest of the land mask, so two arms' coasts compare by digest.
/// Measured 2026-10-25 with `app`: maxima 1.2795 / 1.2077 / 1.2444 / 1.1420
/// and 0 / 0 / 0 / 2 592 cells within 0.001 of the top (`STATUS.md`, Ruling DB
/// item 3). The per-edifice lines below keep the 0.999 count of the old arm,
/// which under `app` counts high ground, not a cap.
#[test]
#[ignore = "measurement; run explicitly with --release"]
fn summit_ceiling_census() {
    let arm = std::env::var("CEIL_ARM").unwrap_or_else(|_| "app".into());
    for w in &WORLDS {
        let mut p = world_params(w, 2048, 1311);
        match arm.as_str() {
            "app" => {}
            "old" => p.tect.high_ceiling = false,
            other => panic!("unknown CEIL_ARM {other:?}"),
        }
        let (gw, gh) = (2048usize, 1311usize);
        let ws = cartalith_engine::generate_terrain(&p);
        let top = if p.tect.orogen_relief && p.tect.high_ceiling { cartalith_terrain::orogen::high_ceiling_top(ws.sea_level) } else { 1.0 };
        let (mut at_top, mut hmax, mut digest) = (0usize, 0.0f64, 0xcbf2_9ce4_8422_2325u64);
        for &v in ws.field.iter() {
            let h = v as f64;
            hmax = hmax.max(h);
            if h > ws.sea_level && h >= top - 0.001 {
                at_top += 1;
            }
            digest = (digest ^ u64::from(h > ws.sea_level)).wrapping_mul(0x100_0000_01b3);
        }
        let metres = (hmax - ws.sea_level) / (1.0 - ws.sea_level) * p.peak_m;
        println!("== {} [{arm}, top {top}]: sea {:.6}, max {hmax:.4} ({metres:.0} m), within 0.001 of the top {at_top}, land-mask digest {digest:016x}", w.tag, ws.sea_level);
        let Some(vt) = ws.volcanoes.as_ref() else { continue };
        let idx = VolcanoIndex::new(vt, gw, gh);
        let (mut sat_all, mut sat_volc, mut land) = (0usize, 0usize, 0usize);
        let mut per: std::collections::BTreeMap<usize, (usize, usize)> = Default::default();
        for y in 0..gh {
            for x in 0..gw {
                let h = ws.field[y * gw + x] as f64;
                if h <= ws.sea_level {
                    continue;
                }
                land += 1;
                let owner = idx.winner_at(x as f64, y as f64);
                if let Some(o) = owner {
                    per.entry(o.index).or_default().1 += 1;
                }
                if h >= 0.999 {
                    sat_all += 1;
                    if let Some(o) = owner {
                        sat_volc += 1;
                        per.entry(o.index).or_default().0 += 1;
                    }
                }
            }
        }
        println!("== {}: land {land}, at the ceiling {sat_all} ({:.2} %), of them on an edifice {sat_volc}", w.tag, 100.0 * sat_all as f64 / land.max(1) as f64);
        for (k, (s, n)) in per.iter().filter(|(_, (s, _))| *s > 0) {
            let e = &vt[*k];
            println!("   #{k} {} r {:.1} km h {:.2}: {s} of {n} disc cells at the ceiling ({:.0} %)", e.kind.map_or("-", |k| k.key()), e.r * 800.0 / 2048.0, e.h, 100.0 * *s as f64 / *n as f64);
        }
    }
}

/// Ruling DB item 3's frames: the same world generated with the old top
/// (`tect.high_ceiling` off) and the higher ceiling (the app), rendered in
/// Satellite relief at the Quality tier at x1, x4, x16 and x64, side by side
/// (old left, new right), around each world's largest edifice with ground at
/// the old ceiling. `LV_OUT=<dir>` (required), `LV_ONLY=<tag part>`.
///
/// Protects: nothing by itself (a measurement, `#[ignore]`d); it asserts
/// only that each frame is not empty (`write_png`).
#[test]
#[ignore = "generates 2048x1311 worlds twice and renders zoom frames; run explicitly with --release"]
fn summit_ceiling_frames() {
    let o = std::env::var("LV_OUT").expect("LV_OUT=<dir>");
    std::fs::create_dir_all(&o).unwrap();
    let only: Option<String> = std::env::var("LV_ONLY").ok();
    let (gw, gh) = (2048usize, 1311usize);
    // One arm's frames at (gx, gy), or the pick when `at` is None: the
    // largest edifice with at least one disc cell at or above 0.999 in the
    // old arm (the flat-capped one).
    let render_arm = |w: &WorldSpec, high: bool, at: Option<(f64, f64)>| -> ((f64, f64), Vec<Vec<u8>>) {
        let mut p = world_params(w, gw, gh);
        p.tect.high_ceiling = high;
        let ws = cartalith_engine::generate_terrain(&p);
        let vt = ws.volcanoes.as_ref().expect("a volcano table");
        let mut a = TerrainAppearance::for_tier(QualityTier::Quality).with_look(LOOK_SATELLITE);
        a.npr.peak_m = p.peak_m;
        let idx = render::volcano_index_for(vt, &ws.field, gw, gh, ws.sea_level, Some(p.map_width_km), &a, None);
        let at = at.unwrap_or_else(|| {
            let capped = |e: &PlacedEdifice| {
                let (cx, cy, r) = (e.cx as i64, e.cy as i64, e.r.max(1.0) as i64);
                (-r..=r).any(|dy| (-r..=r).any(|dx| {
                    let (x, y) = (cx + dx, cy + dy);
                    x >= 0 && y >= 0 && (x as usize) < gw && (y as usize) < gh && ws.field[y as usize * gw + x as usize] >= 0.999
                }))
            };
            let e = vt.iter().filter(|e| e.kind.is_some() && capped(e)).max_by(|a, b| a.r.total_cmp(&b.r)).expect("a capped edifice");
            (e.cx, e.cy)
        });
        let ci = at.1 as usize * gw + at.0 as usize;
        println!("   [{}] at the pick: height {:.4}, temperature {:.2}, rain {:.3}, sea {:.4}", if high { "new" } else { "old" }, ws.field[ci], ws.temperature[ci], ws.rainfall[ci], ws.sea_level);
        let lith = cartalith_civ::build_lithology(&ws.field, &ws.age_field, &ws.volcanic_field, &ws.crust_field, &ws.resistance_field, &ws.rainfall, ws.sea_level);
        let lakes = render::water_bodies_floored(&ws.field, &ws.rainfall, gw, gh, ws.sea_level, p.world, None).classification;
        let pre = GridPrecompute::build(&ws.field, &ws.temperature, &ws.rainfall, Some(&ws.flow_discharge), gw, gh, ws.sea_level, p.world, &a, Some(p.map_width_km));
        let c = RenderCtx::from_precomputed(&ws.field, &ws.temperature, &ws.rainfall, Some(&ws.flow_discharge), gw, gh, ws.sea_level, p.world, 55.0, 5.0, a.clone(), &pre)
            .expect("context")
            .with_lithology(&lith)
            .with_lakes(&lakes)
            .with_volcanoes(&idx);
        let tf = TileFields::new(&c, None);
        let mut frames = vec![base_frame(&c, gw as f64 / 2.0, gh as f64 / 2.0, SCREEN_W as f64 / gw as f64)];
        for &(_, ppc) in &RUNGS {
            frames.push(frame(&c, &tf, at.0, at.1, ppc, w.seed));
        }
        (at, frames)
    };
    for w in &WORLDS {
        if only.as_ref().is_some_and(|t| !w.tag.contains(t.as_str())) {
            continue;
        }
        let (at, old) = render_arm(w, false, None);
        let (_, new) = render_arm(w, true, Some(at));
        println!("== {}: frames at ({:.0}, {:.0})", w.tag, at.0, at.1);
        for (k, rung) in ["x1", "x4", "x16", "x64"].iter().enumerate() {
            let moved = old[k].chunks(3).zip(new[k].chunks(3)).filter(|(a, b)| a != b).count();
            println!("   {rung}: {moved} of {} pixels differ", SCREEN_W * SCREEN_H);
            let (sw, sbs) = side_by_side(&old[k], &new[k]);
            write_png(&format!("{o}/{}_ceiling_{rung}_old_new.png", w.tag), sw, SCREEN_H, sbs);
        }
    }
}

/// Ruling DB item 2's coast metrics: per world (the four lava worlds and
/// the other two CX census worlds), the app with `volc.lava_bench` off and
/// on: the cells that changed (sea to land, sea made shallower by a bench's
/// apron, or other), the benches and their area, the coastline (land cells
/// beside sea, 4-connected) and the lake count of the shell's water
/// classification, off -> on.
///
/// Protects: `lava_benches` on real worlds. Run on each world's bench-less
/// field, it only raises sea cells and keeps each bench under its cap; and at
/// least one world builds a bench, so the check is not empty. It never
/// compares heights of the two finished worlds as a pass or fail, because
/// later stages of the pipeline make them differ on their own (printed as
/// "other"):
/// * the coast hold S24 (Ruling IH, e9c8ff20a) lifts sunken coast to one
///   metre in the bench-less world, where a bench had already filled it to
///   another height;
/// * the causal order carves rivers after the benches (SW-1, 805a023f6),
///   which moved river cells by up to 0.41 mm (measured 2026-12-26).
#[test]
#[ignore = "generates 2048x1311 worlds twice; run explicitly with --release"]
fn bench_census() {
    let extra = [WorldSpec { tag: "s483920_classic", seed: 483920, archetype: None }, WorldSpec { tag: "s246371_classic", seed: 246371, archetype: None }];
    let (gw, gh) = (2048usize, 1311usize);
    let mut built = 0usize;
    for w in WORLDS.iter().chain(extra.iter()) {
        let mut p = world_params(w, gw, gh);
        p.volc.lava_bench = false;
        let off = cartalith_engine::generate_terrain(&p);
        p.volc.lava_bench = true;
        let on = cartalith_engine::generate_terrain(&p);
        let sea = on.sea_level;
        assert_eq!(off.sea_level, sea);
        // The height the coast hold S24 gives sunken coast, and metres per field unit.
        let held_at = (sea + cartalith_terrain::geology::m_to_norm(1.0, sea, p.peak_m)) as f32;
        let m_per_unit = p.peak_m / (1.0 - sea);
        let (mut to_land, mut apron, mut other, mut held, mut rest_m) = (0usize, 0usize, 0usize, 0usize, 0.0f64);
        for (a, b) in off.field.iter().zip(on.field.iter()) {
            if a.to_bits() != b.to_bits() {
                if (*a as f64) < sea && (*b as f64) > sea {
                    to_land += 1;
                } else if (*a as f64) < sea && b > a {
                    apron += 1;
                } else {
                    other += 1;
                    if *a == held_at {
                        held += 1;
                    } else {
                        rest_m = rest_m.max((*b - *a).abs() as f64 * m_per_unit);
                    }
                }
            }
        }
        println!("   other cells {other}: at the coast hold's 1 m without the bench {held}, the rest differ by at most {rest_m:.5} m");
        let coast = |f: &[f32]| {
            (0..gw * gh)
                .filter(|&i| {
                    let (x, y) = (i % gw, i / gw);
                    f[i] as f64 > sea && [(x > 0).then(|| i - 1), (x + 1 < gw).then(|| i + 1), (y > 0).then(|| i - gw), (y + 1 < gh).then(|| i + gw)].into_iter().flatten().any(|j| (f[j] as f64) <= sea)
                })
                .count()
        };
        let lakes = |ws: &cartalith_engine::WorldState| {
            let c = render::water_bodies_floored(&ws.field, &ws.rainfall, gw, gh, sea, p.world, None).classification;
            let mut seen = vec![false; gw * gh];
            let mut n = 0usize;
            for s0 in 0..gw * gh {
                if c[s0] != 2 || seen[s0] {
                    continue;
                }
                n += 1;
                let mut st = vec![s0];
                seen[s0] = true;
                while let Some(i) = st.pop() {
                    let (x, y) = (i % gw, i / gw);
                    for j in [(x > 0).then(|| i - 1), (x + 1 < gw).then(|| i + 1), (y > 0).then(|| i - gw), (y + 1 < gh).then(|| i + gw)].into_iter().flatten() {
                        if c[j] == 2 && !seen[j] {
                            seen[j] = true;
                            st.push(j);
                        }
                    }
                }
            }
            n
        };
        let kpc = p.map_width_km / gw as f64;
        // The candidates: flows on the bench-less field that reach the sea, and those young enough.
        let fl0 = cartalith_terrain::lava_flows::LavaFlows::trace(off.volcanoes.as_deref().map_or(&[][..], |v| v.as_slice()), TraceInput { field: &off.field, gw, gh, sea_level: sea, km_per_cell: kpc, m_per_unit: p.peak_m / (1.0 - sea), course: false });
        let to_sea = fl0.flows().iter().filter(|l| l.reached_sea).count();
        let young = fl0.flows().iter().filter(|l| l.reached_sea && l.years < cartalith_terrain::lava_flows::BENCH_MAX_YEARS).count();
        println!("   flows to the sea {to_sea}, of them under {} years {young}", cartalith_terrain::lava_flows::BENCH_MAX_YEARS);
        let mut f2 = off.field.as_ref().clone();
        let rep = cartalith_terrain::lava_flows::lava_benches(off.volcanoes.as_deref().map_or(&[][..], |v| v.as_slice()), &mut f2, gw, gh, sea, kpc, m_per_unit, false);
        let bad = off.field.iter().zip(f2.iter()).filter(|(a, b)| a.to_bits() != b.to_bits() && !((**a as f64) < sea && b > a)).count();
        assert_eq!(bad, 0, "{}: a bench lowered a cell or moved land", w.tag);
        built += rep.benches;
        assert!(rep.cells as f64 * kpc * kpc <= rep.benches as f64 * cartalith_terrain::lava_flows::BENCH_MAX_KM2 + 1e-9);
        println!(
            "== {}: benches {} ({} cells, {:.2} km2; cap {:.2} km2 = {} cells); sea -> land {to_land}, sea made shallower {apron}; coast cells {} -> {}; lakes {} -> {}",
            w.tag,
            rep.benches,
            rep.cells,
            rep.km2,
            cartalith_terrain::lava_flows::BENCH_MAX_KM2,
            (cartalith_terrain::lava_flows::BENCH_MAX_KM2 / (kpc * kpc)).floor(),
            coast(&off.field),
            coast(&on.field),
            lakes(&off),
            lakes(&on)
        );
    }
    assert!(built > 0, "no world built a bench, so nothing above was checked");
}

/// Ruling DB item 2's frames: the same world with `volc.lava_bench` off
/// (left) and on (right), Satellite relief at the Quality tier, at x4, x16
/// and x64 around the first bench cell (in row order). `LV_OUT=<dir>`
/// (required), `LV_ONLY=<tag part>` (default `s483920`).
///
/// Protects: nothing by itself (a measurement, `#[ignore]`d); it asserts
/// only that the world has a bench and that each frame is not empty.
#[test]
#[ignore = "generates a 2048x1311 world twice and renders zoom frames; run explicitly with --release"]
fn bench_frames() {
    let o = std::env::var("LV_OUT").expect("LV_OUT=<dir>");
    std::fs::create_dir_all(&o).unwrap();
    let only = std::env::var("LV_ONLY").unwrap_or_else(|_| "s483920".into());
    let w = WorldSpec { tag: "s483920_classic", seed: 483920, archetype: None };
    let w = WORLDS.iter().find(|x| x.tag.contains(only.as_str())).unwrap_or(&w);
    let (gw, gh) = (2048usize, 1311usize);
    let make = |on: bool| {
        let mut p = world_params(w, gw, gh);
        p.volc.lava_bench = on;
        (cartalith_engine::generate_terrain(&p), p)
    };
    let ((off, p), (on, _)) = (make(false), make(true));
    let first = (0..gw * gh).find(|&i| off.field[i].to_bits() != on.field[i].to_bits()).expect("premise: a bench on this world");
    let (gx, gy) = ((first % gw) as f64 + 0.5, (first / gw) as f64 + 0.5);
    println!("== {}: first bench cell ({gx:.1}, {gy:.1})", w.tag);
    let frames = |ws: &cartalith_engine::WorldState| -> Vec<Vec<u8>> {
        let vt = ws.volcanoes.as_ref().expect("a volcano table");
        let mut a = TerrainAppearance::for_tier(QualityTier::Quality).with_look(LOOK_SATELLITE);
        a.npr.peak_m = p.peak_m;
        let idx = render::volcano_index_for(vt, &ws.field, gw, gh, ws.sea_level, Some(p.map_width_km), &a, None);
        let lith = cartalith_civ::build_lithology(&ws.field, &ws.age_field, &ws.volcanic_field, &ws.crust_field, &ws.resistance_field, &ws.rainfall, ws.sea_level);
        let lakes = render::water_bodies_floored(&ws.field, &ws.rainfall, gw, gh, ws.sea_level, p.world, None).classification;
        let pre = GridPrecompute::build(&ws.field, &ws.temperature, &ws.rainfall, Some(&ws.flow_discharge), gw, gh, ws.sea_level, p.world, &a, Some(p.map_width_km));
        let c = RenderCtx::from_precomputed(&ws.field, &ws.temperature, &ws.rainfall, Some(&ws.flow_discharge), gw, gh, ws.sea_level, p.world, 55.0, 5.0, a.clone(), &pre)
            .expect("context")
            .with_lithology(&lith)
            .with_lakes(&lakes)
            .with_volcanoes(&idx);
        let tf = TileFields::new(&c, None);
        RUNGS.iter().map(|&(_, ppc)| frame(&c, &tf, gx, gy, ppc, w.seed)).collect()
    };
    let (a, b) = (frames(&off), frames(&on));
    for (k, (rung, _)) in RUNGS.iter().enumerate() {
        let (sw, sbs) = side_by_side(&a[k], &b[k]);
        write_png(&format!("{o}/{}_bench_{rung}_off_on.png", w.tag), sw, SCREEN_H, sbs);
    }
}

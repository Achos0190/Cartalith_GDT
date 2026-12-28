//! **Volcano appearance** (`VOLCANO_APPEARANCE_RESEARCH.md` §7, VA-0 to VA-4;
//! owner Ruling CW, 2026-10-24: all nine research questions at their
//! defaults).
//!
//! Two halves:
//!
//! * **Unit tests** on a synthetic two-volcano world -- a young active basalt
//!   shield and an old extinct andesitic stratocone in a humid climate -- that
//!   protect what the ruling requires: every look but Satellite relief is
//!   byte-identical with the volcano table attached (identity by control
//!   flow), non-volcanic ground under Satellite relief is byte-identical too,
//!   the screen, the export and a deep-zoom tile agree, the young cone stays
//!   bare dark rock while the old one keeps the climate's green (volcano age
//!   overriding the slope-rock warmth rule, question 6), the rock follows the
//!   edifice (basalt / andesite / tephra, question 9), and the daytime glow is
//!   on active craters only and under its luminance cap (question 5).
//! * **The VA-0 census harness** (`#[ignore]`d; run explicitly): real app
//!   worlds generated with the app's defaults, a per-edifice table measured
//!   from the FINAL height field (research G12: the stamp's `0.9 / (1 - sea)`
//!   factor was unverified end to end), and before/after zoom frames at
//!   x1/x4/x16/x64 with per-frame measures inside the edifice disc.
//!
//! ```text
//! VA_OUT=<dir> [VA_MORPH=0] [VA_BEFORE=<arm>] [VA_ONLY=<tag part>] [VA_FRAMES=0] cargo test --release -p cartalith-godot --test volcano_appearance -- --ignored --nocapture --test-threads 1
//! ```
//!
//! Without `VA_BEFORE`, "before" is the same world with the volcano colours
//! off (VA-2..VA-4's own comparison). With `VA_BEFORE=<arm>` ([`before_arm`]),
//! "before" is the world generated with that Ruling CX switch turned back and
//! drawn with the colours on, so a generation-side change (item 1's
//! morphometry) is compared world against world. Both sides draw the app's
//! lakes (`water_bodies_floored`), so crater lakes show.

#[path = "../src/render.rs"]
#[allow(dead_code)]
mod render;
/// The product's parameter table, included by path so the harness generates the app's own default worlds without a crate dependency.
#[path = "../src/params.rs"]
#[allow(dead_code)]
mod params;
/// C-6b's crater measurements and frames: a child, so it draws through this file's own frame compositor.
#[path = "support/crater_age_frames.rs"]
mod crater_age_frames;

use std::collections::HashMap;

use cartalith_engine::bake::pyramid_tile_padded;
use cartalith_spatial::pyramid::{pyramid_dims, pyramid_level_for_zoom, pyramid_tile_bounds, ChunkId};
use cartalith_spatial::{tile_dims, Region};
use cartalith_terrain::volcano_attr::{self, Activity, VolcanoIndex};
use cartalith_terrain::{EdificeKind, PlacedEdifice, VolcanicSetting};
use render::volcano_look;
use render::{BakeFields, GridPrecompute, LithoSample, QualityTier, RenderCtx, TerrainAppearance, TileBounds, TileFields, LOOK_SATELLITE};

// ===========================================================================
// The synthetic world
// ===========================================================================

const GW: usize = 96;
// Grid height of the synthetic world: 64 cells (width `GW` is 96).
const GH: usize = 64;
// Sea level 0.42, the value the app's own default worlds use.
const SEA: f64 = 0.42;
/// One km per cell: a judgement for the fixture, so a 16-cell radius is a
/// 16 km cone and every kilometre pattern resolves at one pixel per cell.
const MAP_KM: f64 = 96.0;
// The fixture's peak height, metres: a round figure for a synthetic world; judgement, source not recorded.
const PEAK_M: f64 = 4000.0;

/// The two edifices: a young active basalt shield (draw 0.02: about 13
/// years) in the west, an old extinct arc stratocone (draw 0.9: about 1.3
/// Myr) in the east.
fn edifices() -> Vec<PlacedEdifice> {
    vec![
        PlacedEdifice { rift_bearing: None, setting: VolcanicSetting::Hotspot, cx: 24.0, cy: 32.0, r: 16.0, h: 0.25, kind: Some(EdificeKind::Shield), age: 0.02, years: None, crater: None },
        PlacedEdifice { rift_bearing: None, setting: VolcanicSetting::Arc, cx: 72.0, cy: 32.0, r: 16.0, h: 0.25, kind: Some(EdificeKind::Strato), age: 0.9, years: None, crater: None },
    ]
}

/// The synthetic world's three rasters: heights, temperature and rainfall.
struct World {
    field: Vec<f32>,
    temp: Vec<f32>,
    rain: Vec<f32>,
}

/// Land at 0.55 everywhere but a sea strip in the north (y < 6), the two
/// cones added as a straight-sided profile reaching 0.25 above it (steep
/// enough to be well past the 6-degree cold knee and inside the 40-degree
/// warm one on the flanks). Warm (18 C) and humid (rain 0.6, 1 800 mm): a
/// climate that greens an old cone and in which the warmth rule alone would
/// have held a young one green too.
fn world() -> World {
    let n = GW * GH;
    let mut field = vec![0.55f32; n];
    for y in 0..GH {
        for x in 0..GW {
            let i = y * GW + x;
            if y < 6 {
                field[i] = (SEA - 0.05) as f32;
                continue;
            }
            for e in edifices() {
                let t = (x as f64 - e.cx).hypot(y as f64 - e.cy) / e.r;
                if t < 1.0 {
                    field[i] += (0.25 * (1.0 - t)) as f32;
                }
            }
        }
    }
    World { field, temp: vec![18.0; n], rain: vec![0.6; n] }
}

/// The Satellite-relief look with the ramp off and the fixture's peak height, the look these tests render.
fn sat() -> TerrainAppearance {
    let mut a = TerrainAppearance::ramp_off().with_look(LOOK_SATELLITE);
    a.npr.peak_m = PEAK_M;
    a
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

/// Mean RGB of the screen over the cells of edifice `k` with `t` in
/// `t0..t1`.
fn mean_on(buf: &[u8], idx: &VolcanoIndex, k: usize, t0: f64, t1: f64) -> (f64, f64, f64) {
    let (mut s, mut n) = ((0.0, 0.0, 0.0), 0.0);
    for y in 0..GH {
        for x in 0..GW {
            if let Some(h) = idx.winner_at(x as f64, y as f64) {
                if h.index == k && h.t >= t0 && h.t < t1 {
                    let o = (y * GW + x) * 3;
                    s.0 += buf[o] as f64;
                    s.1 += buf[o + 1] as f64;
                    s.2 += buf[o + 2] as f64;
                    n += 1.0;
                }
            }
        }
    }
    assert!(n >= 20.0, "edifice {k} band {t0}..{t1} reached only {n} cells");
    (s.0 / n, s.1 / n, s.2 / n)
}

/// Protects: the two new appearance fields are off in every look but
/// Satellite relief, and the look turns the stage on at full strength.
#[test]
fn the_volcano_stage_is_satellite_relief_only() {
    let looks = [
        ("default", TerrainAppearance::ramp_off()),
        ("js_reference", TerrainAppearance::js_reference()),
        ("Natural Vibrant", TerrainAppearance::ramp_off().with_look(render::LOOK_VIBRANT)),
        ("Antique Parchment", TerrainAppearance::ramp_off().with_look(render::LOOK_ANTIQUE)),
        ("Quality tier", TerrainAppearance::ramp_off().with_look(render::LOOK_TIER)),
    ];
    for (name, a) in &looks {
        assert_eq!(a.volcano_look, 0.0, "{name}: volcano_look must be 0.0");
    }
    assert_eq!(sat().volcano_look, 1.0);
}

/// Protects: the ruling's "every other look byte-identical": attaching the
/// volcano table under every other look moves no byte, nor under Satellite
/// relief with the stage set to 0.0 -- identity by control flow. Positive
/// control: under Satellite relief it does move bytes. The one thing the table
/// gives every other look since 2026-12-27, the lava in its own colours
/// (`lava_style`, owner Ruling LC item 70, tested in `render_it/lava_flows.rs`), is taken
/// off here: nothing else of the volcanoes may reach them.
#[test]
fn every_other_look_is_byte_identical_with_the_table_attached() {
    let w = world();
    let idx = VolcanoIndex::new(&edifices(), GW, GH);
    let mut off_sat = sat();
    off_sat.volcano_look = 0.0;
    for (name, a) in [
        ("default", TerrainAppearance::ramp_off()),
        ("js_reference", TerrainAppearance::js_reference()),
        ("Natural Vibrant", TerrainAppearance::ramp_off().with_look(render::LOOK_VIBRANT)),
        ("Antique Parchment", TerrainAppearance::ramp_off().with_look(render::LOOK_ANTIQUE)),
        ("Satellite, stage off", off_sat),
    ] {
        let a = TerrainAppearance { lava_style: 0.0, ..a };
        assert!(screen(&ctx(&w, a.clone(), Some(&idx))) == screen(&ctx(&w, a, None)), "{name}: the table moved bytes");
    }
    assert!(screen(&ctx(&w, sat(), Some(&idx))) != screen(&ctx(&w, sat(), None)), "positive control: the stage must reach Satellite relief");
}

/// Protects: owner Ruling CX item 5 through `cell_color` (the screen's own
/// lake branch): with a lake drawn in both craters, Satellite relief turns
/// the ACTIVE shield's crater lake turquoise-to-emerald (green above red by
/// 40 levels, a literal) while the EXTINCT stratocone's crater lake keeps the
/// lake palette byte for byte; every other look draws both lakes identically
/// with or without the table (identity by control flow).
#[test]
fn an_active_crater_lake_is_acid_and_only_in_satellite_relief() {
    let w = world();
    let idx = VolcanoIndex::new(&edifices(), GW, GH);
    let mut lakes = vec![0u8; GW * GH];
    for (cx, cy) in [(24usize, 32usize), (72, 32)] {
        for dy in 0..2 {
            for dx in 0..2 {
                lakes[(cy + dy) * GW + cx + dx] = 2;
            }
        }
    }
    let px = |c: &RenderCtx, x: usize, y: usize| {
        let (r, g, b) = render::cell_color(c, x, y);
        ((r * 255.0) as i32, (g * 255.0) as i32, (b * 255.0) as i32)
    };
    let with = ctx(&w, sat(), Some(&idx)).with_lakes(&lakes);
    let without = ctx(&w, sat(), None).with_lakes(&lakes);
    let (a, b) = (px(&with, 24, 32), px(&without, 24, 32));
    assert!(a.1 > a.0 + 40 && a != b, "the active crater lake is not acid: {a:?} (lake palette {b:?})");
    assert_eq!(px(&with, 72, 32), px(&without, 72, 32), "the extinct crater lake changed");
    for a in [TerrainAppearance::ramp_off().with_look(render::LOOK_VIBRANT), TerrainAppearance::js_reference()] {
        let (x, y) = (ctx(&w, a.clone(), Some(&idx)).with_lakes(&lakes), ctx(&w, a, None).with_lakes(&lakes));
        assert_eq!(px(&x, 24, 32), px(&y, 24, 32), "another look tinted the crater lake");
    }
}

/// Protects: under Satellite relief only the edifices' own cells move;
/// every cell off them (no owner) is byte-identical with and without the
/// table, so the stage cannot leak onto the surrounding ground.
#[test]
fn ground_off_the_edifices_is_byte_identical() {
    let w = world();
    let idx = VolcanoIndex::new(&edifices(), GW, GH);
    let (on, off) = (screen(&ctx(&w, sat(), Some(&idx))), screen(&ctx(&w, sat(), None)));
    let (mut moved_on, mut moved_off) = (0, 0);
    for y in 0..GH {
        for x in 0..GW {
            let o = (y * GW + x) * 3;
            let moved = on[o..o + 3] != off[o..o + 3];
            if idx.winner_at(x as f64, y as f64).is_some() {
                moved_on += usize::from(moved);
            } else {
                moved_off += usize::from(moved);
            }
        }
    }
    assert_eq!(moved_off, 0, "{moved_off} cells off every edifice moved");
    assert!(moved_on > 300, "only {moved_on} edifice cells moved");
}

/// Protects: question 6 (volcano age overrides the slope-rock warmth rule):
/// in the same warm, humid climate and on the same slope, the young cone's
/// upper flank (t 0.12..0.3: the summit the last eruption resurfaced, so the
/// surface age is the edifice's own) is dark bare rock (low luminance, not
/// green) and the old cone's keeps a green cast. Before the stage, both read alike (control).
#[test]
fn a_young_cone_is_bare_and_an_old_one_green_on_the_same_slope() {
    let w = world();
    let idx = VolcanoIndex::new(&edifices(), GW, GH);
    let on = screen(&ctx(&w, sat(), Some(&idx)));
    let off = screen(&ctx(&w, sat(), None));
    let luma = |c: (f64, f64, f64)| 0.2126 * c.0 + 0.7152 * c.1 + 0.0722 * c.2;
    let young = mean_on(&on, &idx, 0, 0.12, 0.3);
    let old = mean_on(&on, &idx, 1, 0.12, 0.3);
    assert!(young.1 <= young.0 + 6.0, "the young flank must not read green: {young:?}");
    assert!(old.1 > old.0 + 10.0 && old.1 > old.2 + 10.0, "the old flank must keep its green: {old:?}");
    // The control: without the stage both flanks read green and the young
    // one is no darker than the old (it is lighter: the fixture's sun); the
    // stage must open a gap of at least 25 levels the other way.
    let (y0, o0) = (mean_on(&off, &idx, 0, 0.12, 0.3), mean_on(&off, &idx, 1, 0.12, 0.3));
    assert!(y0.1 > y0.0 + 10.0, "control: without the stage the young flank is green too ({y0:?})");
    let (gap_on, gap_off) = (luma(old) - luma(young), luma(o0) - luma(y0));
    assert!(gap_on > gap_off + 25.0, "young {young:?} must be much darker than old {old:?} (gap {gap_on:.1} vs {gap_off:.1} without the stage)");
}

/// Protects: question 9 and VA-2: the rock follows the edifice -- basalt on
/// the shield, andesite on the stratocone's core, the tephra slot on its
/// outer flank, a blend between -- and the tephra index reads its own
/// palette slot.
#[test]
fn the_rock_follows_the_edifice() {
    let idx = VolcanoIndex::new(&edifices(), GW, GH);
    let a = sat();
    let at = |x: f64, y: f64| {
        let v = volcano_look::sample(&idx, x, y, 1.0, 1.0).expect("on an edifice");
        volcano_look::ground(&a, &v, 0.6, 0.5)
    };
    assert_eq!(at(28.0, 32.0).lith, LithoSample::One(1), "the shield is basalt");
    assert_eq!(at(74.0, 32.0).lith, LithoSample::One(2), "the stratocone's core is andesite");
    assert_eq!(at(84.0, 32.0).lith, LithoSample::One(volcano_look::LITH_TEPHRA), "the stratocone's flank is tephra");
    // Just outside the blend (t 0.65 > 0.62): tephra already.
    assert_eq!(at(82.4, 32.0).lith, LithoSample::One(volcano_look::LITH_TEPHRA), "t 0.65 is past the blend");
    assert!(matches!(at(80.0, 32.0).lith, LithoSample::Blend(_)), "between the two, a blend");
    assert_eq!(LithoSample::One(volcano_look::LITH_TEPHRA).ramp(&a, 0.5), volcano_look::TEPHRA_DEFAULT[1]);
}

/// Protects: VA-6's two kinds in the look: a dormant lava dome is pale dacite
/// (mean luma well above the dormant stratocone's andesite core beside it,
/// literal margin), has no crater staining or sulphur, and gains obsidian
/// banding as the view zooms in (more distinct rock colours over the dome at
/// 4 m than at 400 m a pixel); an active dome glows under the daytime cap and
/// an active maar never does; a maar's ring reads the tephra slot; a lake
/// inside a maar keeps the lake palette even when the maar is active (its
/// water is groundwater, not an acid vent lake).
#[test]
fn a_dome_is_pale_dacite_and_a_maar_holds_a_plain_lake() {
    let a = sat();
    let row = |kind: EdificeKind, years: f64, crater: Option<(f64, f64)>, r: f64| PlacedEdifice {
        setting: VolcanicSetting::Arc,
        cx: 30.0,
        cy: 30.0,
        r,
        h: 0.03,
        kind: Some(kind),
        age: 0.1,
        years: Some(years),
        crater,
        rift_bearing: None,
    };
    let strato = PlacedEdifice { r: 20.0, h: 0.3, crater: Some((0.02, 0.05)), ..row(EdificeKind::Strato, 5_000.0, None, 20.0) };
    let dome = PlacedEdifice { cx: 40.0, ..row(EdificeKind::Dome, 5_000.0, None, 2.0) };
    let idx = VolcanoIndex::new(&[strato, dome], 96, 64);
    let luma = |c: (f64, f64, f64)| 0.2126 * c.0 + 0.7152 * c.1 + 0.0722 * c.2;
    let mean_rock = |x0: f64, px: f64| {
        let (mut n, mut l, mut cols) = (0.0, 0.0, std::collections::HashSet::new());
        for k in 0..400 {
            let (x, y) = (x0 + ((k % 20) as f64 / 20.0 - 0.5) * 1.6, 30.0 + ((k / 20) as f64 / 20.0 - 0.5) * 1.6);
            let v = volcano_look::sample(&idx, x, y, 0.4, px).expect("on an edifice");
            let g = volcano_look::ground(&a, &v, 0.2, 0.5);
            n += 1.0;
            l += luma(g.rock);
            cols.insert((g.rock.0 as i32, g.rock.1 as i32, g.rock.2 as i32));
        }
        (l / n, cols.len())
    };
    let (dome_l, dome_cols_far) = mean_rock(40.0, 0.4);
    let (_, dome_cols_near) = mean_rock(40.0, 0.004);
    let (core_l, _) = mean_rock(26.0, 0.4);
    assert!(dome_l > core_l + 30.0, "the dome is pale dacite: luma {dome_l:.1} against the cone's core {core_l:.1}");
    assert!(dome_cols_near > dome_cols_far, "obsidian bands and blocks resolve with zoom: {dome_cols_far} -> {dome_cols_near} colours");
    let at = |x: f64, idx: &VolcanoIndex| volcano_look::sample(idx, x, 30.0, 0.4, 0.01).expect("on an edifice");
    assert_eq!(volcano_look::ground(&a, &at(40.0, &idx), 0.2, 0.5).lith, LithoSample::One(2), "a dome reads the andesite slot (dacite)");
    // Active: a dome glows (capped), a maar does not.
    let hot_dome = PlacedEdifice { cx: 40.0, ..row(EdificeKind::Dome, 20.0, None, 2.0) };
    let hi = VolcanoIndex::new(&[hot_dome], 96, 64);
    // A cooling dome glows in its cracks, which need not cross the centre:
    // its top (a third of the radius) is searched.
    let glows: Vec<(f64, f64, f64)> = (0..81)
        .filter_map(|k| {
            let (x, y) = (40.0 + ((k % 9) as f64 / 8.0 - 0.5) * 1.3, 30.0 + ((k / 9) as f64 / 8.0 - 0.5) * 1.3);
            volcano_look::sample(&hi, x, y, 0.4, 0.002).and_then(|v| volcano_look::ground(&a, &v, 0.2, 0.5).glow)
        })
        .collect();
    assert!(!glows.is_empty(), "an active dome glows somewhere on its top");
    assert!(glows.iter().all(|&g| luma(g) <= 110.0 + 1e-9), "under the daytime cap (110, literal)");
    let cold = PlacedEdifice { cx: 40.0, ..row(EdificeKind::Dome, 5_000.0, None, 2.0) };
    let ci0 = VolcanoIndex::new(&[cold], 96, 64);
    assert!((0..81).all(|k| {
        let (x, y) = (40.0 + ((k % 9) as f64 / 8.0 - 0.5) * 1.3, 30.0 + ((k / 9) as f64 / 8.0 - 0.5) * 1.3);
        volcano_look::sample(&ci0, x, y, 0.4, 0.002).is_none_or(|v| volcano_look::ground(&a, &v, 0.2, 0.5).glow.is_none())
    }), "control: a dormant dome does not glow");
    let maar = row(EdificeKind::Maar, 20.0, Some((0.1875, 0.625)), 4.0);
    let mi = VolcanoIndex::new(&[maar], 96, 64);
    // Over the whole crater and ring, centre included: no glow.
    assert!((0..81).all(|k| {
        let (x, y) = (30.0 + ((k % 9) as f64 / 8.0 - 0.5) * 6.0, 30.0 + ((k / 9) as f64 / 8.0 - 0.5) * 6.0);
        volcano_look::sample(&mi, x, y, 0.4, 0.002).is_none_or(|v| volcano_look::ground(&a, &v, 0.2, 0.5).glow.is_none())
    }), "a maar has no vent to glow");
    let gm = volcano_look::ground(&a, &at(30.0 + 3.0, &mi), 0.2, 0.5);
    assert_eq!(gm.lith, LithoSample::One(volcano_look::LITH_TEPHRA), "a maar's ring is tuff");
    let base = (40.0, 70.0, 110.0);
    assert_eq!(volcano_look::crater_lake(&mi, 30.3, 30.2, 0.4, 0.01, base, 1.0), base, "a maar lake keeps the lake palette, even when the maar is active");
    // The control: an active cinder cone of the same size tints its lake.
    let cone = row(EdificeKind::Cinder, 20.0, None, 4.0);
    let ci = VolcanoIndex::new(&[cone], 96, 64);
    assert_ne!(volcano_look::crater_lake(&ci, 30.3, 30.2, 0.4, 0.01, base, 1.0), base, "control: an active cone's crater lake is acid");
}

/// Protects: owner Ruling DJ's two looks. A **supervolcano** reads the tephra
/// slot (ignimbrite) and never glows or tints its caldera lake acid -- even
/// a row whose years say active (the kind itself is quiet, "not an active
/// vent") -- while an active stratocone at the same place does (control). A
/// **flood basalt** reads the basalt slot, and its trap riser
/// (`volcano_look::trap_riser`) is, against literals: 0 on flat ground (0.2
/// degrees), the
/// full 0.55 inside a step's top quarter (55 m of a 60 m step) on a 20-degree
/// slope at 1 m a pixel, 0 on the tread (30 m), the mean 0.25 x 0.55 at
/// both heights once the band is under the zoom law's Nyquist width (1 km a
/// pixel), and 0 for an unknown height.
#[test]
fn a_supervolcano_is_quiet_ignimbrite_and_a_flood_basalt_has_trap_steps() {
    let a = sat();
    let row = |kind: EdificeKind, years: f64, crater: Option<(f64, f64)>| PlacedEdifice {
        setting: VolcanicSetting::Hotspot,
        cx: 40.0,
        cy: 30.0,
        r: 22.0,
        h: 0.03,
        kind: Some(kind),
        age: 0.1,
        years: Some(years),
        crater,
        rift_bearing: None,
    };
    let grid = |idx: &VolcanoIndex, rr: f64| -> Vec<volcano_look::VolcanoGround> {
        (0..121)
            .filter_map(|k| {
                let (x, y) = (40.0 + ((k % 11) as f64 / 10.0 - 0.5) * rr, 30.0 + ((k / 11) as f64 / 10.0 - 0.5) * rr);
                volcano_look::sample(idx, x, y, 1.0, 0.002).map(|v| volcano_look::ground(&a, &v, 0.2, 0.5))
            })
            .collect()
    };
    let caldera = Some((0.85 / 2.2, 1.0 / 2.2));
    let sv = VolcanoIndex::new(&[row(EdificeKind::Supervolcano, 20.0, caldera)], 96, 64);
    let g = grid(&sv, 20.0);
    assert!(g.len() > 100 && g.iter().all(|g| g.glow.is_none()), "a supervolcano never glows, whatever its years");
    assert!(g.iter().all(|g| g.lith == LithoSample::One(volcano_look::LITH_TEPHRA)), "its caldera and apron are ignimbrite");
    let base = (40.0, 70.0, 110.0);
    let quiet = VolcanoIndex::new(&[row(EdificeKind::Supervolcano, 631_000.0, caldera)], 96, 64);
    assert_eq!(volcano_look::crater_lake(&quiet, 40.5, 30.2, 1.0, 0.01, base, 1.0), base, "its caldera lake keeps the lake palette");
    let hot = VolcanoIndex::new(&[PlacedEdifice { setting: VolcanicSetting::Arc, ..row(EdificeKind::Strato, 20.0, Some((0.05, 0.12))) }], 96, 64);
    assert!(grid(&hot, 4.0).iter().any(|g| g.glow.is_some()), "control: an active stratocone there glows");
    let fb = VolcanoIndex::new(&[PlacedEdifice { h: 0.0, ..row(EdificeKind::FloodBasalt, 3.2e6, None) }], 96, 64);
    assert!(grid(&fb, 20.0).iter().all(|g| g.lith == LithoSample::One(1) && g.glow.is_none()), "a flood basalt is basalt and quiet");
    let r = volcano_look::trap_riser;
    assert_eq!(r(55.0, 0.2, 0.001), 0.0, "flat ground (0.2 degrees) shows no riser");
    assert!((r(55.0, 20.0, 0.001) - 0.55).abs() < 1e-9, "inside a step's top quarter: {}", r(55.0, 20.0, 0.001));
    assert_eq!(r(30.0, 20.0, 0.001), 0.0, "on the tread");
    assert!((r(55.0, 20.0, 1.0) - 0.25 * 0.55).abs() < 1e-9 && (r(30.0, 20.0, 1.0) - 0.25 * 0.55).abs() < 1e-9, "under Nyquist the band's mean");
    assert_eq!(r(f64::NAN, 20.0, 0.001), 0.0);
}

/// Protects: owner Ruling DJ item 2's maar exemption: on the census grid
/// (2048 x 1311, where Ruling CC's floor is 4 cells) two identical 3-cell
/// pits both fall under the floor, but with the volcano table one inside a
/// maar's crater stands (`water_bodies_floored_keep`), the other does not;
/// without a table, or with a table holding no maar, the result is the
/// floor's exactly; `keep_maar_lakes` restores 3 cells, none outside.
#[test]
fn a_maar_lake_stands_under_the_lake_area_floor() {
    let (gw, gh) = (2048usize, 1311usize);
    assert_eq!(cartalith_civ::lake_area_floor_cells(gw, gh), 4, "the census grid's floor (literal)");
    // A gentle tilt down to the west edge, so the plain drains and each pit
    // is its own depression (on a dead-flat plain the classifier's fill
    // joins both pits into one depression of 6 lake cells, above the floor).
    let mut field: Vec<f32> = (0..gw * gh).map(|i| 0.45 + 0.00002 * (i % gw) as f32).collect();
    let rain = vec![0.4f32; gw * gh];
    let pit = |f: &mut [f32], x: usize, y: usize| {
        for dx in 0..3 {
            f[y * gw + x + dx] -= 0.01;
        }
    };
    pit(&mut field, 400, 400);
    pit(&mut field, 1200, 800);
    let maar = PlacedEdifice { setting: VolcanicSetting::Rift, cx: 401.0, cy: 400.0, r: 4.8, h: 0.002, kind: Some(EdificeKind::Maar), age: 0.1, years: Some(3_000.0), crater: Some((0.3 / 1.6, 1.0 / 1.6)), rift_bearing: None };
    let lake = |c: &[u8], x: usize, y: usize| c[y * gw + x] == 2;
    let raw = cartalith_civ::build_water_bodies(&field, gw, gh, 0.42, false, Some(&rain)).classification;
    assert!(lake(&raw, 401, 400) && lake(&raw, 1201, 800), "both pits pool before the floor");
    let floored = render::water_bodies_floored(&field, &rain, gw, gh, 0.42, false, None).classification;
    assert!(!lake(&floored, 401, 400) && !lake(&floored, 1201, 800), "the floor removes both");
    let kept = render::water_bodies_floored_keep(&field, &rain, gw, gh, 0.42, false, None, Some(&[maar])).classification;
    assert!((400..403).all(|x| lake(&kept, x, 400)), "the maar's lake stands");
    assert!(!lake(&kept, 1201, 800), "the other small lake is still floored");
    let cone = PlacedEdifice { kind: Some(EdificeKind::Cinder), crater: None, ..maar };
    assert_eq!(render::water_bodies_floored_keep(&field, &rain, gw, gh, 0.42, false, None, Some(&[cone])).classification, floored, "no maar, no exemption");
    let mut c = floored.clone();
    assert_eq!(render::keep_maar_lakes(&mut c, &raw, &[maar], gw, gh), 3);
    assert_eq!(c, kept);
}

/// Protects: §6.3's cover reaching the pixel through `ground`: a
/// 1 000-year-old cinder cone's flank (one age: monogenetic) is covered in
/// 1 800 mm of rain and about half bare in 900 mm (the curve's literal
/// points: half cover at about 1 230 years at 900 mm).
#[test]
fn the_cover_follows_rainfall_on_the_flank() {
    let a = sat();
    // log10(1000) = 3 = 1 + 5.5 * age  ->  age = 2 / 5.5.
    let idx = VolcanoIndex::new(&[PlacedEdifice { rift_bearing: None, setting: VolcanicSetting::Arc, cx: 20.0, cy: 20.0, r: 16.0, h: 0.25, kind: Some(EdificeKind::Cinder), age: 2.0 / 5.5, years: None, crater: None }], 64, 48);
    let v = volcano_look::sample(&idx, 29.6, 20.0, 1.0, 1.0).unwrap(); // t = 0.6
    assert!((v.log_years - 3.0).abs() < 1e-9);
    let wet = volcano_look::ground(&a, &v, 0.6, 0.5).bare;
    let mid = volcano_look::ground(&a, &v, 0.3, 0.5).bare;
    assert!(wet < 0.05, "1 800 mm: bare {wet}");
    assert!((0.3..0.7).contains(&mid), "900 mm: bare {mid}");
}

/// Protects: question 5: only an active edifice glows; its glow is under the
/// luminance cap; a dormant one stains but does not glow.
#[test]
fn only_active_craters_glow_and_under_the_cap() {
    let a = sat();
    let mk = |age: f64| VolcanoIndex::new(&[PlacedEdifice { rift_bearing: None, setting: VolcanicSetting::Hotspot, cx: 20.0, cy: 20.0, r: 16.0, h: 0.25, kind: Some(EdificeKind::Shield), age, years: None, crater: None }], 64, 48);
    for (age, want) in [(0.01, Activity::Active), (0.2, Activity::Dormant), (0.7, Activity::Extinct)] {
        let idx = mk(age);
        let mut any_glow = false;
        let mut max_l: f64 = 0.0;
        for k in 0..400 {
            let (x, y) = (20.0 + (k % 20) as f64 * 0.05 - 0.5, 20.0 + (k / 20) as f64 * 0.05 - 0.5);
            let v = volcano_look::sample(&idx, x, y, 1.0, 0.01).unwrap();
            assert_eq!(v.activity, want);
            if let Some(g) = volcano_look::ground(&a, &v, 0.6, 0.5).glow {
                any_glow = true;
                max_l = max_l.max(0.2126 * g.0 + 0.7152 * g.1 + 0.0722 * g.2);
            }
        }
        assert_eq!(any_glow, want == Activity::Active, "age {age}: glow {any_glow}");
        assert!(max_l <= volcano_look::GLOW_LUMA_CAP + 1e-9, "glow luminance {max_l} over the cap");
    }
}

/// Protects: owner Ruling CX item 6 on real app worlds: **no lake in a living crater.** No cell of an ACTIVE
/// volcano's crater (`volcano_attr::crater_t`) is a lake in the classification the map draws (`render::water_bodies_floored`, the one every map
/// path and the civ layer read); dormant and extinct craters may hold one. Its vent carries the daytime glow in Satellite relief.
///
/// Two worlds, both archipelagos. **Seed 5505** (1024 cells, 600 km): without the step a living crater holds a lake, so the bar is the step's work.
/// **Seed 24601** (2048 x 1311, 800 km): with the height limit (`volc.height_limit`) a lake laps on the foot of a living volcano. That is no lake in
/// its crater, and the bar here is the crater. That the step leaves such a foot alone is held by `late::tests::the_height_limit_keeps_the_dry_step_to_the_crater`
/// and by `cartalith-civ`'s `a_lake_at_the_foot_of_a_living_volcano_is_left_alone`; a finished map cannot show it, as rivers run after the step.
/// MUTATION: in `late::dry_active_craters`, `if p.volc.dry_active_craters` as `if false` (the lake of 5505).
#[test]
fn an_active_crater_holds_no_lake_and_glows_on_an_app_world() {
    let w = &WORLDS[1];
    assert_eq!(w.seed, 24601);
    let mut p = world_params(w, 2048, 1311);
    // On its own plates, as it was measured: BR-1 (`tect.planet_window`, owner Ruling KC D1, 2026-12-13) makes this World Structure region
    // a window onto a planet's plates, with another set of volcanoes.
    p.tect.planet_window = false;
    let mut pools = params::defaults();
    (pools.gw, pools.gh, pools.tect.seed, pools.map_width_km, pools.world_structure) = (1024, 655, 5505, 600.0, p.world_structure.clone());
    cartalith_engine::apply_world_structure_derivation(&mut pools);
    cartalith_engine::resolve_peak(&mut pools);
    // A world, and its lake cells in active, dormant and extinct craters.
    let made = |p: &cartalith_engine::WorldParams| {
        let ws = cartalith_engine::generate_terrain(p);
        let class = render::water_bodies_floored(&ws.field, &ws.rainfall, p.gw, p.gh, ws.sea_level, p.world, None).classification;
        let idx = VolcanoIndex::new(ws.volcanoes.as_deref().expect("the app records a volcano table"), p.gw, p.gh);
        let mut wet = [0usize; 3];
        for i in (0..class.len()).filter(|&i| class[i] == 2) {
            if let Some(h) = idx.winner_at((i % p.gw) as f64, (i / p.gw) as f64)
                && volcano_attr::crater_t(h.edifice).is_some_and(|z| h.t < z)
            {
                wet[volcano_attr::activity(h.edifice) as usize] += 1;
            }
        }
        (wet, ws)
    };
    assert_eq!(made(&pools).0[0], 0, "seed 5505: lake cells inside active craters");
    pools.volc.dry_active_craters = false;
    assert!(made(&pools).0[0] > 0, "premise: without the step an active crater of 5505 holds a lake");
    let (wet, ws) = made(&p);
    assert_eq!(wet[0], 0, "seed 24601: lake cells inside active craters (active/dormant/extinct: {wet:?})");
    assert!(wet[1] + wet[2] > 0, "premise: dormant or extinct craters still hold water ({wet:?})");
    let (gw, gh) = (p.gw, p.gh);
    let vt = ws.volcanoes.as_deref().expect("a table");
    let idx = VolcanoIndex::new(vt, gw, gh);
    let active: Vec<&PlacedEdifice> = vt.iter().filter(|e| e.kind.is_some() && volcano_attr::activity(e) == Activity::Active).collect();
    assert!(!active.is_empty(), "premise: the world has an active edifice");
    // The glow, at each active vent, under the app's look.
    let mut a = TerrainAppearance::for_tier(QualityTier::Quality).with_look(LOOK_SATELLITE);
    a.npr.peak_m = p.peak_m;
    let kpc = p.map_width_km / gw as f64;
    for e in &active {
        // VA-6: a maar has no vent, so it never glows; a cooling dome glows
        // in its cracks (research §6.2's heat 0.35), which need not cross its
        // centre, so its top is searched (a 9 x 9 lattice over a third of its
        // radius) for a glowing pixel.
        match e.kind {
            Some(EdificeKind::Maar) => continue,
            Some(EdificeKind::Dome) => {
                let lit = (0..81).any(|k| {
                    let (x, y) = (e.cx + ((k % 9) as f64 / 8.0 - 0.5) * 0.66 * e.r, e.cy + ((k / 9) as f64 / 8.0 - 0.5) * 0.66 * e.r);
                    volcano_look::sample(&idx, x, y, kpc, 0.005).is_some_and(|v| volcano_look::ground(&a, &v, 0.6, 0.5).glow.is_some())
                });
                assert!(lit, "an active dome at ({}, {}) carries no glow on its top", e.cx, e.cy);
            }
            _ => {
                let v = volcano_look::sample(&idx, e.cx, e.cy, kpc, 0.005).expect("a sample at the vent");
                assert!(volcano_look::ground(&a, &v, 0.6, 0.5).glow.is_some(), "an active vent at ({}, {}) carries no glow", e.cx, e.cy);
            }
        }
    }
}

/// Protects: "tiles, screen and export must agree" under the stage: the
/// export's pixel at integer cells equals the screen within one level, and
/// a one-pixel-per-cell tile equals the finished screen within one level.
#[test]
fn screen_export_and_tile_agree_on_the_volcanoes() {
    let w = world();
    let idx = VolcanoIndex::new(&edifices(), GW, GH);
    let a = TerrainAppearance { exag: 0.0, ..sat() };
    let c = ctx(&w, a.clone(), Some(&idx));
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

/// Protects: the save of appearance documents: the two new fields serialise
/// only when changed from their defaults, so every existing look's document
/// (and the tile-cache fingerprint built from it) keeps its bytes; the
/// Satellite look's round-trips with the stage on.
#[test]
fn the_new_fields_serialise_only_when_set() {
    for a in [TerrainAppearance::ramp_off(), TerrainAppearance::js_reference(), TerrainAppearance::ramp_off().with_look(render::LOOK_VIBRANT)] {
        let j = serde_json::to_string(&a).unwrap();
        assert!(!j.contains("volcano_look") && !j.contains("rock_tephra"), "{j}");
    }
    let j = serde_json::to_string(&sat()).unwrap();
    assert!(j.contains("\"volcano_look\":1.0") && !j.contains("rock_tephra"));
    let back: TerrainAppearance = serde_json::from_str(&j).unwrap();
    assert_eq!(back.volcano_look, 1.0);
    assert_eq!(back.rock_tephra, volcano_look::TEPHRA_DEFAULT);
}

// ===========================================================================
// VA-0: the census harness on real worlds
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

/// The census worlds: the brief's three (71077345 dome and cone, 24601
/// archipelago, 314159) and two more seeds for the "at least five" bar.
const WORLDS: [WorldSpec; 6] = [
    WorldSpec { tag: "s71077345_classic", seed: 71077345, archetype: None },
    WorldSpec { tag: "s24601_archipelago", seed: 24601, archetype: Some(ARCHIPELAGO) },
    WorldSpec { tag: "s314159_classic", seed: 314159, archetype: None },
    WorldSpec { tag: "s483920_classic", seed: 483920, archetype: None },
    WorldSpec { tag: "s246371_classic", seed: 246371, archetype: None },
    // VA-6's brief added the Hawaii-like seed 8 (`lava_flows.rs`' world).
    WorldSpec { tag: "s8_hawaii", seed: 8, archetype: Some([0.05, 0.85, 0.25, 0.85, 1.0]) },
];

/// The app's default parameters at the given grid for a census world: its seed, 800 km, sea level 0.42 and its archetype's five sliders when it has one.
fn world_params(w: &WorldSpec, gw: usize, gh: usize) -> cartalith_engine::WorldParams {
    let mut p = params::defaults();
    p.gw = gw;
    p.gh = gh;
    p.tect.seed = w.seed;
    p.map_width_km = 800.0;
    p.sea_level = 0.42;
    // `VA_MORPH=0`: VA-5's morphometry switch off, the app before Ruling CX
    // item 1 turned it on (`params::defaults()`); unset, the app's default.
    if std::env::var("VA_MORPH").is_ok_and(|v| v == "0") {
        p.volc.morphometry = false;
    }
    // `VA_CINDER=0`: Ruling CX item 4's grid-aware cinder law off (the app
    // before it); unset, the app's default.
    if std::env::var("VA_CINDER").is_ok_and(|v| v == "0") {
        p.volc.cinder_grid_law = false;
    }
    if let Some(k) = w.archetype {
        p.world_structure = cartalith_engine::WorldStructureParams { enabled: true, continentality: k[0], fragmentation: k[1], tectonic_energy: k[2], ocean_depth: k[3], hotspot_density: k[4] };
        cartalith_engine::apply_world_structure_derivation(&mut p); // F28: the archetype's tectonics, as before the switch
    }
    p
}

/// `VA_BEFORE`'s arms: the app with one Ruling CX switch turned back. Panics
/// on a name it does not know, so a typo cannot compare the app with itself.
fn before_arm(p: &mut cartalith_engine::WorldParams, name: &str) {
    match name {
        // The app before Ruling CX item 1.
        "no_morph" => p.volc.morphometry = false,
        // Ruling CX item 4's trial: the world without the cinder law.
        "no_cinder_law" => p.volc.cinder_grid_law = false,
        // Ruling CX item 6: the world without the dry active craters.
        "wet_active" => p.volc.dry_active_craters = false,
        // Ruling CX item 2's before is not a generation switch: the same
        // world, its table read under Ruling CW's age map (`years` dropped),
        // handled in `volcano_census` itself.
        "legacy_ages" => {}
        // VA-6: the world without one of its kinds, or without all three.
        "no_caldera" => p.volc.kind_caldera = false,
        "no_dome" => p.volc.kind_dome = false,
        "no_maar" => p.volc.kind_maar = false,
        "no_kinds" => {
            p.volc.kind_caldera = false;
            p.volc.kind_dome = false;
            p.volc.kind_maar = false;
        }
        // Owner Ruling DJ: the app before it (its four kinds off), or without
        // one of the two rare kinds.
        "pre_dj" => {
            p.volc.kind_caldera = false;
            p.volc.kind_maar = false;
            p.volc.kind_supervolcano = false;
            p.volc.kind_flood_basalt = false;
        }
        "no_super" => p.volc.kind_supervolcano = false,
        "no_flood" => p.volc.kind_flood_basalt = false,
        // The "Volcano leftovers" row (2026-12-13): the app before it (the
        // elliptical caldera, the eight-bearing maar sites).
        "pre_left" => {
            p.volc.super_scalloped_rim = false;
            p.volc.maar_water_sites = false;
        }
        other => panic!("unknown VA_BEFORE arm {other:?}"),
    }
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
    let (w, h, mut data) = pyramid_tile_padded(ctx.field, gw, gh, ChunkId::new(z as u32, col, row), TILE_PX, pad, &opts);
    // The volcano furrows, as `lod_bridge::tile_heights` adds them; nothing without an edifice frame on the context.
    render::add_tile_furrows(ctx, &mut data, w, h, pad, tb);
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
            let cx = gx + (sx as f64 + 0.5 - SCREEN_W as f64 / 2.0) / ppc;
            let cx = if ctx.world { cx.rem_euclid((gw - 1) as f64) } else { cx.clamp(0.0, (gw - 1) as f64) };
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
            let cx = if ctx.world { cx.rem_euclid(gw as f64) } else { cx };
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

/// Per-frame measures inside edifice `k`'s disc (`t < 0.9`, by the index's
/// own owner rule at each screen pixel's grid position -- selected by the
/// INPUT, never by colour): pixel count, green share (`G > R + 4` and
/// `G > B + 4`), dark share (Rec.709 luma below 70), mean luma, distinct
/// colours, mean absolute luma gradient to the right/down neighbour.
fn disc_measures(buf: &[u8], idx: &VolcanoIndex, k: usize, gx: f64, gy: f64, ppc: f64) -> (usize, f64, f64, f64, usize, f64) {
    let luma = |o: usize| 0.2126 * buf[o] as f64 + 0.7152 * buf[o + 1] as f64 + 0.0722 * buf[o + 2] as f64;
    let (mut n, mut green, mut dark, mut lsum, mut grad, mut gn) = (0usize, 0usize, 0usize, 0.0, 0.0, 0usize);
    let mut colours = std::collections::HashSet::new();
    for sy in 0..SCREEN_H - 1 {
        let cy = gy + (sy as f64 + 0.5 - SCREEN_H as f64 / 2.0) / ppc;
        for sx in 0..SCREEN_W - 1 {
            let cx = gx + (sx as f64 + 0.5 - SCREEN_W as f64 / 2.0) / ppc;
            let Some(h) = idx.winner_at(cx, cy) else { continue };
            if h.index != k || h.t >= 0.9 {
                continue;
            }
            let o = (sy * SCREEN_W + sx) * 3;
            let (r, g, b) = (buf[o] as i32, buf[o + 1] as i32, buf[o + 2] as i32);
            n += 1;
            green += usize::from(g > r + 4 && g > b + 4);
            let l = luma(o);
            dark += usize::from(l < 70.0);
            lsum += l;
            colours.insert((r, g, b));
            grad += (luma(o + 3) - l).abs() + (luma(o + SCREEN_W * 3) - l).abs();
            gn += 2;
        }
    }
    let nf = n.max(1) as f64;
    (n, green as f64 / nf, dark as f64 / nf, lsum / nf, colours.len(), grad / gn.max(1) as f64)
}

/// FNV-1a 64 over `f32` bits: the field digest the VA-1 bar compares.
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

/// One edifice's morphometry from the FINAL field: a 48-bin radial median
/// profile from the centre to the toe; the rim at the profile's maximum; the
/// height above the base ring (`t` 0.95..1); mean flank slope rim to toe;
/// max flank slope between bins; crater/base as the rim's fraction (the
/// crater's diameter over the base's).
fn morphometry(field: &[f32], gw: usize, gh: usize, e: &PlacedEdifice, m_per_unit: f64, km_per_cell: f64) -> Option<(f64, f64, f64, f64, f64)> {
    // At most 48 bins, and never finer than one cell of radius each: a
    // sub-cell bin re-samples the same cells and turns a one-cell step into
    // a near-vertical "slope" (the first census run read 87 degrees).
    let bins_n = (e.r.floor() as usize).clamp(6, 48);
    #[allow(non_snake_case)]
    let BINS = bins_n;
    let mut bins: Vec<Vec<f32>> = vec![Vec::new(); BINS];
    let r = e.r;
    let (x0, x1) = ((e.cx - r).floor().max(0.0) as usize, ((e.cx + r).ceil() as usize).min(gw - 1));
    let (y0, y1) = ((e.cy - r).floor().max(0.0) as usize, ((e.cy + r).ceil() as usize).min(gh - 1));
    for y in y0..=y1 {
        for x in x0..=x1 {
            let t = (x as f64 - e.cx).hypot(y as f64 - e.cy) / r;
            if t < 1.0 {
                bins[((t * BINS as f64) as usize).min(BINS - 1)].push(field[y * gw + x]);
            }
        }
    }
    let prof: Vec<Option<f64>> = bins
        .iter_mut()
        .map(|b| {
            if b.is_empty() {
                return None;
            }
            b.sort_by(|p, q| p.total_cmp(q));
            Some(b[b.len() / 2] as f64)
        })
        .collect();
    // The base: the median of the outer ring's (t 0.9..1) bin medians -- a
    // cone on sloping ground has a base that is not one height; the median
    // is the middle of it.
    let mut ring: Vec<f64> = prof[(BINS * 9) / 10..].iter().flatten().copied().collect();
    ring.sort_by(|a, b| a.total_cmp(b));
    let base = ring.get(ring.len() / 2).copied().unwrap_or(f64::NAN);
    let (rim_k, rim_h) = prof.iter().enumerate().filter_map(|(k, v)| v.map(|v| (k, v))).max_by(|a, b| a.1.total_cmp(&b.1))?;
    if !base.is_finite() {
        return None;
    }
    let h_m = (rim_h - base) * m_per_unit;
    let w_km = 2.0 * r * km_per_cell;
    let bin_km = r * km_per_cell / BINS as f64;
    let t_rim = (rim_k as f64 + 0.5) / BINS as f64;
    let run_km = (1.0 - t_rim) * r * km_per_cell;
    let mean_deg = if run_km > 0.0 { ((rim_h - base) * m_per_unit / (run_km * 1000.0)).atan().to_degrees() } else { f64::NAN };
    let mut max_deg: f64 = 0.0;
    for k in rim_k..BINS - 1 {
        if let (Some(a), Some(b)) = (prof[k], prof[k + 1]) {
            max_deg = max_deg.max(((a - b) * m_per_unit / (bin_km * 1000.0)).atan().to_degrees());
        }
    }
    Some((h_m, w_km, mean_deg, max_deg, t_rim))
}

/// Protects: VA-0: per world, the per-edifice census from the final field; the field
/// and `volcanic_field` digests (VA-1's "field identical" bar is checked by
/// comparing these against a run of the same command at the base commit);
/// and, for up to three edifices per world (the largest, the youngest and the
/// oldest of at least 4 km radius), before/after frames at x1/x4/x16/x64
/// with the disc measures. Satellite relief at the Quality tier, as the app.
#[test]
#[ignore = "generates five 2048x1311 worlds and renders zoom frames; run explicitly with --release"]
fn volcano_census() {
    let out = std::env::var("VA_OUT").ok();
    if let Some(o) = out.as_ref() {
        std::fs::create_dir_all(o).unwrap();
    }
    let only: Option<String> = std::env::var("VA_ONLY").ok();
    let frames = std::env::var("VA_FRAMES").map(|v| v != "0").unwrap_or(true);
    let (gw, gh) = (2048usize, 1311usize);
    for w in &WORLDS {
        if only.as_ref().is_some_and(|o| !w.tag.contains(o.as_str())) {
            continue;
        }
        let p = world_params(w, gw, gh);
        let t0 = std::time::Instant::now();
        let ws = cartalith_engine::generate_terrain(&p);
        let kpc = p.map_width_km / gw as f64;
        let m_per_unit = p.peak_m / (1.0 - ws.sea_level);
        println!("== {}: generated in {:.1}s; field fnv {:016x}, volcanic_field fnv {:016x}", w.tag, t0.elapsed().as_secs_f64(), fnv(&ws.field), fnv(&ws.volcanic_field));
        let Some(vt) = ws.volcanoes.as_ref() else {
            println!("   no volcano table");
            continue;
        };
        println!("   {} edifices; m per unit {:.0}; km per cell {:.3}", vt.len(), m_per_unit, kpc);
        println!("   idx setting      kind    age01  years       activity  R_km   stampH_m finalH_m  H/W    mean_deg max_deg  crater/base");
        let mut by_kind: HashMap<&str, Vec<(f64, f64, f64)>> = HashMap::new();
        let mut act = [0usize; 3];
        for (k, e) in vt.iter().enumerate() {
            let kind = e.kind.map_or("-", |k| k.key());
            let a = volcano_attr::activity(e);
            act[a as usize] += 1;
            let stamp_h_m = e.h * m_per_unit;
            match morphometry(&ws.field, gw, gh, e, m_per_unit, kpc) {
                Some((h_m, w_km, mean_deg, max_deg, cb)) => {
                    println!(
                        "   {k:>3} {:<12} {kind:<7} {:.3}  {:>10.0}  {:<8}  {:>5.1}  {:>7.0}  {:>7.0}  {:.3}  {:>6.1}  {:>6.1}   {:.3}",
                        volcano_attr::setting_key(e.setting),
                        e.age,
                        volcano_attr::years(e),
                        a.key(),
                        e.r * kpc,
                        stamp_h_m,
                        h_m,
                        h_m / (w_km * 1000.0),
                        mean_deg,
                        max_deg,
                        cb
                    );
                    by_kind.entry(kind).or_default().push((h_m / (w_km * 1000.0), mean_deg, cb));
                }
                None => println!("   {k:>3} {:<12} {kind:<7} {:.3}  (no profile)", volcano_attr::setting_key(e.setting), e.age),
            }
        }
        println!("   activity: {} active, {} dormant, {} extinct", act[0], act[1], act[2]);
        for (kind, v) in &by_kind {
            let med = |f: &dyn Fn(&(f64, f64, f64)) -> f64| {
                let mut x: Vec<f64> = v.iter().map(f).collect();
                x.sort_by(|a, b| a.total_cmp(b));
                x[x.len() / 2]
            };
            println!("   median {kind}: H/W {:.3}, mean slope {:.1} deg, crater/base {:.3} (n {})", med(&|t| t.0), med(&|t| t.1), med(&|t| t.2), v.len());
        }
        if !frames {
            continue;
        }
        let Some(o) = out.as_ref() else { continue };
        // The look the app draws: the Quality tier under Satellite relief,
        // the world's peak altitude handed in as `appearance_rebased` does.
        let mut a_on = TerrainAppearance::for_tier(QualityTier::Quality).with_look(LOOK_SATELLITE);
        a_on.npr.peak_m = p.peak_m;
        let before = std::env::var("VA_BEFORE").ok();
        let mut a_off = a_on.clone();
        // The "before" world: the same world with the colours off, or (with
        // `VA_BEFORE`) the world generated with one switch turned back.
        let ws_b_owned = match before.as_deref() {
            Some("legacy_ages") => {
                println!("   before: legacy_ages (the same world, its table without years)");
                None
            }
            Some(arm) => {
                let mut pb = p.clone();
                before_arm(&mut pb, arm);
                println!("   before: {arm}");
                Some(cartalith_engine::generate_terrain(&pb))
            }
            None => {
                a_off.volcano_look = 0.0;
                None
            }
        };
        let ws_b = ws_b_owned.as_ref().unwrap_or(&ws);
        let lith = cartalith_civ::build_lithology(&ws.field, &ws.age_field, &ws.volcanic_field, &ws.crust_field, &ws.resistance_field, &ws.rainfall, ws.sea_level);
        let lith_b = cartalith_civ::build_lithology(&ws_b.field, &ws_b.age_field, &ws_b.volcanic_field, &ws_b.crust_field, &ws_b.resistance_field, &ws_b.rainfall, ws_b.sea_level);
        let idx = VolcanoIndex::new(vt, gw, gh);
        let mut vt_b: Vec<PlacedEdifice> = ws_b.volcanoes.as_deref().expect("the before world records a table").to_vec();
        if before.as_deref() == Some("legacy_ages") {
            for e in vt_b.iter_mut() {
                e.years = None;
            }
        }
        let idx_b = VolcanoIndex::new(&vt_b, gw, gh);
        // The app's drawn lakes: Ruling CC's floor with Ruling DJ's maar
        // exemption, as `WorldGen::drawn_water_bodies` builds them.
        let lakes = render::water_bodies_floored_keep(&ws.field, &ws.rainfall, gw, gh, ws.sea_level, p.world, None, Some(vt.as_slice())).classification;
        let lakes_b = render::water_bodies_floored_keep(&ws_b.field, &ws_b.rainfall, gw, gh, ws_b.sea_level, p.world, None, ws_b.volcanoes.as_deref().map(|v| v.as_slice())).classification;
        let pre_on = GridPrecompute::build(&ws.field, &ws.temperature, &ws.rainfall, Some(&ws.flow_discharge), gw, gh, ws.sea_level, p.world, &a_on, Some(p.map_width_km));
        let pre_off = GridPrecompute::build(&ws_b.field, &ws_b.temperature, &ws_b.rainfall, Some(&ws_b.flow_discharge), gw, gh, ws_b.sea_level, p.world, &a_off, Some(p.map_width_km));
        let c_on = RenderCtx::from_precomputed(&ws.field, &ws.temperature, &ws.rainfall, Some(&ws.flow_discharge), gw, gh, ws.sea_level, p.world, 55.0, 5.0, a_on.clone(), &pre_on)
            .expect("context")
            .with_lithology(&lith)
            .with_lakes(&lakes)
            .with_volcanoes(&idx);
        let c_off = RenderCtx::from_precomputed(&ws_b.field, &ws_b.temperature, &ws_b.rainfall, Some(&ws_b.flow_discharge), gw, gh, ws_b.sea_level, p.world, 55.0, 5.0, a_off.clone(), &pre_off)
            .expect("context")
            .with_lithology(&lith_b)
            .with_lakes(&lakes_b)
            .with_volcanoes(&idx_b);
        // The tiles keep the maar lakes too, as `lod_worker` builds them.
        let (tf_on, tf_off) = (
            TileFields::new(&c_on, None).with_maar_lakes(&c_on, Some(vt.as_slice())),
            TileFields::new(&c_off, None).with_maar_lakes(&c_off, ws_b.volcanoes.as_deref().map(|v| v.as_slice())),
        );
        // The picks: largest, youngest, oldest (radius >= 4 km), on land.
        let land = |e: &PlacedEdifice| {
            let (x, y) = (e.cx as usize, e.cy as usize);
            x < gw && y < gh && ws.field[y * gw + x] as f64 > ws.sea_level
        };
        // ... and owning its own centre (an edifice buried under a younger
        // neighbour's disc has nothing of its own to show).
        let owns_centre = |k: usize| idx.winner_at(vt[k].cx, vt[k].cy).is_some_and(|h| h.index == k);
        let cand: Vec<usize> = (0..vt.len()).filter(|&k| vt[k].r * kpc >= 4.0 && land(&vt[k]) && vt[k].kind.is_some() && owns_centre(k)).collect();
        let mut picks: Vec<(&str, usize)> = Vec::new();
        if let Some(&k) = cand.iter().max_by(|&&a, &&b| vt[a].r.total_cmp(&vt[b].r)) {
            picks.push(("largest", k));
        }
        if let Some(&k) = cand.iter().min_by(|&&a, &&b| vt[a].age.total_cmp(&vt[b].age)) {
            picks.push(("youngest", k));
        }
        if let Some(&k) = cand.iter().max_by(|&&a, &&b| vt[a].age.total_cmp(&vt[b].age)) {
            picks.push(("oldest", k));
        }
        // Ruling CX item 4: the tallest scoria cone on land that owns its
        // centre, whatever its radius (the picks above need 4 km, which no
        // scoria cone reaches once it is sized to the cited H/W).
        if let Some(&k) = (0..vt.len())
            .filter(|&k| vt[k].kind == Some(EdificeKind::Cinder) && land(&vt[k]) && owns_centre(k))
            .collect::<Vec<_>>()
            .iter()
            .max_by(|&&a, &&b| vt[a].h.total_cmp(&vt[b].h))
        {
            picks.push(("cinder", k));
        }
        // VA-6: the tallest dome and the widest maar on land that own their
        // centre, and the widest arc caldera (an arc stratocone without a
        // recorded crater).
        for (what, kind) in [("dome", EdificeKind::Dome), ("maar", EdificeKind::Maar)] {
            if let Some(&k) = (0..vt.len())
                .filter(|&k| vt[k].kind == Some(kind) && land(&vt[k]) && owns_centre(k))
                .collect::<Vec<_>>()
                .iter()
                .max_by(|&&a, &&b| (vt[a].h * vt[a].r).total_cmp(&(vt[b].h * vt[b].r)))
            {
                picks.push((what, k));
            }
        }
        if let Some(&k) = (0..vt.len())
            .filter(|&k| vt[k].kind == Some(EdificeKind::Strato) && vt[k].crater.is_none() && vt[k].setting == cartalith_terrain::VolcanicSetting::Arc && land(&vt[k]))
            .collect::<Vec<_>>()
            .iter()
            .max_by(|&&a, &&b| vt[a].r.total_cmp(&vt[b].r))
        {
            picks.push(("caldera", k));
        }
        // Ruling DJ: the supervolcano and the flood basalt, where the world
        // has one (their own rows' centres).
        for (what, kind) in [("supervolcano", EdificeKind::Supervolcano), ("flood_basalt", EdificeKind::FloodBasalt)] {
            if let Some(k) = (0..vt.len()).find(|&k| vt[k].kind == Some(kind)) {
                picks.push((what, k));
            }
        }
        picks.dedup_by_key(|p| p.1);
        // x1: the whole map, once per state.
        let fit = SCREEN_W as f64 / gw as f64;
        let (b1_off, b1_on) = (base_frame(&c_off, gw as f64 / 2.0, gh as f64 / 2.0, fit), base_frame(&c_on, gw as f64 / 2.0, gh as f64 / 2.0, fit));
        let (sw, sbs) = side_by_side(&b1_off, &b1_on);
        write_png(&format!("{o}/{}_x1_before_after.png", w.tag), sw, SCREEN_H, sbs);
        for (what, k) in picks {
            let e = &vt[k];
            println!(
                "   frames: {what} = #{k} {} {} age {:.3} ({:.0} yr, {}) R {:.1} km at ({:.0}, {:.0})",
                volcano_attr::setting_key(e.setting),
                e.kind.map_or("-", |k| k.key()),
                e.age,
                volcano_attr::years(e),
                volcano_attr::activity(e).key(),
                e.r * kpc,
                e.cx,
                e.cy
            );
            let m1 = |b: &[u8]| disc_measures(b, &idx, k, gw as f64 / 2.0, gh as f64 / 2.0, fit);
            let (mo, mn) = (m1(&b1_off), m1(&b1_on));
            println!("     x1  before: n {} green {:.2} dark {:.2} L {:.1} colours {} grad {:.2} | after: n {} green {:.2} dark {:.2} L {:.1} colours {} grad {:.2}", mo.0, mo.1, mo.2, mo.3, mo.4, mo.5, mn.0, mn.1, mn.2, mn.3, mn.4, mn.5);
            // Ruling DJ item 4: a flood basalt's trap steps show on moderate
            // slopes and bare rock, so its zoom frames centre on the dry land
            // cell in the inner half of the province whose grid slope is
            // nearest 2 degrees (a coarse 4-cell scan), not on its flat centre.
            let (fx, fy) = if e.kind == Some(EdificeKind::FloodBasalt) {
                let k_deg = m_per_unit / (kpc * 1000.0);
                let mut best = (e.cx, e.cy, f64::MAX);
                for y in (2..gh - 2).step_by(4) {
                    for x in (2..gw - 2).step_by(4) {
                        let i = y * gw + x;
                        // Inside the inner half of the province, where its
                        // lobate margin has not faded it.
                        if (ws.field[i] as f64) < ws.sea_level || idx.winner_at(x as f64, y as f64).is_none_or(|h| h.index != k || h.t > 0.5) {
                            continue;
                        }
                        let sl = 0.5 * ((ws.field[i + 1] - ws.field[i - 1]) as f64).hypot((ws.field[i + gw] - ws.field[i - gw]) as f64);
                        // Dry ground first (rain under 0.3 of the 3 000 mm
                        // scale), where the plateau's rock is bare.
                        let off = ((sl * k_deg).atan().to_degrees() - 2.0).abs() + if ws.rainfall[i] < 0.3 { 0.0 } else { 100.0 };
                        if off < best.2 {
                            best = (x as f64, y as f64, off);
                        }
                    }
                }
                println!("     frames centred on the province's owned dry cell nearest a 2-degree slope ({:.0}, {:.0})", best.0, best.1);
                (best.0, best.1)
            } else {
                (e.cx, e.cy)
            };
            for &(rung, ppc) in &RUNGS {
                let f_off = frame(&c_off, &tf_off, fx, fy, ppc, w.seed);
                let f_on = frame(&c_on, &tf_on, fx, fy, ppc, w.seed);
                let mm = |b: &[u8]| disc_measures(b, &idx, k, fx, fy, ppc);
                let (mo, mn) = (mm(&f_off), mm(&f_on));
                println!("     {rung:<3} before: n {} green {:.2} dark {:.2} L {:.1} colours {} grad {:.2} | after: n {} green {:.2} dark {:.2} L {:.1} colours {} grad {:.2}", mo.0, mo.1, mo.2, mo.3, mo.4, mo.5, mn.0, mn.1, mn.2, mn.3, mn.4, mn.5);
                let (sw, sbs) = side_by_side(&f_off, &f_on);
                write_png(&format!("{o}/{}_{what}_{rung}_before_after.png", w.tag), sw, SCREEN_H, sbs);
            }
        }
    }
}

// ===========================================================================
// C-5: volcanoes weathered by their own age (`REFACTOR_PLAN.md`), measured and drawn
// ===========================================================================

/// A C-5 world: tag, seed, archetype, map width in km, and whether it is a planet (2048 x 1024) or a region (2048 x 1311).
type C5World = (String, i32, Option<[f64; 5]>, f64, bool);

/// The 20 worlds C-5's lake counts and terrain figures are read on (`REFACTOR_PLAN.md` section 5 item 4 asks for 20): the
/// six volcano census worlds at 800 km, the same seeds and four more at 1 600 and 3 200 km, and four planets.
fn c5_worlds() -> Vec<C5World> {
    let mut v: Vec<C5World> = WORLDS.iter().map(|w| (w.tag.to_string(), w.seed, w.archetype, 800.0, false)).collect();
    for (seed, km) in [(12345, 800.0), (31337, 800.0), (4242, 1600.0), (71077345, 1600.0), (314159, 1600.0), (12345, 3200.0), (71077345, 3200.0), (246371, 3200.0), (483920, 3200.0), (31337, 3200.0)] {
        v.push((format!("s{seed}_{km}"), seed, None, km, false));
    }
    for seed in [810621, 71077345, 4242, 314159] {
        v.push((format!("s{seed}_planet"), seed, None, 40_075.0, true));
    }
    v
}

/// The app's parameters for a C-5 world, its peak resolved, with the ageing switch `on` or off.
fn c5_params(w: &C5World, on: bool) -> cartalith_engine::WorldParams {
    let mut p = params::defaults();
    (p.gw, p.gh, p.world, p.map_width_km, p.sea_level, p.use_gpu) = (2048, if w.4 { 1024 } else { 1311 }, w.4, w.3, 0.42, false);
    p.tect.seed = w.1;
    if let Some(k) = w.2 {
        p.world_structure = cartalith_engine::WorldStructureParams { enabled: true, continentality: k[0], fragmentation: k[1], tectonic_energy: k[2], ocean_depth: k[3], hotspot_density: k[4] };
        cartalith_engine::apply_world_structure_derivation(&mut p);
    }
    p.volc.age_weathering = on;
    // `C5_VOLC`: more volcanoes than the app's default (the slider's own range), to find cones beside a planet's seam.
    if let Ok(n) = std::env::var("C5_VOLC") {
        p.volc.count = n.parse().expect("C5_VOLC: a count");
    }
    cartalith_engine::resolve_peak(&mut p);
    p
}

/// The worlds named by `C5_WORLDS` (comma-separated tag prefixes, or `planet:<seed>` for any planet), or all of
/// [`c5_worlds`].
fn c5_picked() -> Vec<C5World> {
    if let Some(seed) = std::env::var("C5_WORLDS").ok().and_then(|w| w.strip_prefix("planet:")?.parse().ok()) {
        return vec![(format!("s{seed}_planet"), seed, None, 40_075.0, true)];
    }
    let only = std::env::var("C5_WORLDS").ok();
    c5_worlds().into_iter().filter(|w| only.as_ref().is_none_or(|o| o.split(',').any(|x| w.0.starts_with(x)))).collect()
}

/// Lake cells and lakes (4-connected, round a planet) of a water classification.
fn c5_lakes(class: &[u8], gw: usize, gh: usize, world: bool) -> (usize, usize, usize) {
    let (mut seen, mut lakes, mut small) = (vec![false; class.len()], 0, 0);
    for s in 0..class.len() {
        if class[s] != 2 || seen[s] {
            continue;
        }
        let (mut stack, mut n) = (vec![s], 0);
        seen[s] = true;
        while let Some(i) = stack.pop() {
            n += 1;
            let (x, y) = (i % gw, i / gw);
            let left = if x > 0 { Some(i - 1) } else { world.then(|| i + gw - 1) };
            let right = if x + 1 < gw { Some(i + 1) } else { world.then(|| i + 1 - gw) };
            for j in [left, right, (y > 0).then(|| i - gw), (y + 1 < gh).then(|| i + gw)].into_iter().flatten() {
                if class[j] == 2 && !seen[j] {
                    seen[j] = true;
                    stack.push(j);
                }
            }
        }
        lakes += 1;
        small += usize::from(n <= 3);
    }
    (class.iter().filter(|&&c| c == 2).count(), lakes, small)
}

/// The mid-flank relief of an edifice in the final field, metres: the ring at 0.6 of its radius, sampled four times a cell,
/// less its own running mean over 12 cells (so a regional slope does not count), as a root mean square. `None` under 8 cells
/// of radius or off the grid.
fn c5_ring(field: &[f32], gw: usize, gh: usize, e: &PlacedEdifice, mpu: f64) -> Option<f64> {
    let rho = 0.6 * e.r;
    if e.r < 8.0 || e.cx - rho < 1.0 || e.cy - rho < 1.0 || e.cx + rho > gw as f64 - 2.0 || e.cy + rho > gh as f64 - 2.0 {
        return None;
    }
    let m = (std::f64::consts::TAU * rho * 4.0).ceil() as usize;
    let at = |x: f64, y: f64| {
        let (x0, y0) = (x as usize, y as usize);
        let (tx, ty) = (x - x0 as f64, y - y0 as f64);
        let v = |x: usize, y: usize| field[y * gw + x] as f64;
        (v(x0, y0) * (1.0 - tx) + v(x0 + 1, y0) * tx) * (1.0 - ty) + (v(x0, y0 + 1) * (1.0 - tx) + v(x0 + 1, y0 + 1) * tx) * ty
    };
    let ring: Vec<f64> = (0..m).map(|k| (k as f64 / m as f64 * std::f64::consts::TAU).sin_cos()).map(|(s, c)| at(e.cx + rho * c, e.cy + rho * s) * mpu).collect();
    let half = 24usize.min(m / 4);
    let res = |k: usize| ring[k] - (0..=2 * half).map(|d| ring[(k + m + d - half) % m]).sum::<f64>() / (2 * half + 1) as f64;
    Some(((0..m).map(|k| res(k).powi(2)).sum::<f64>() / m as f64).sqrt())
}

/// C-5's measurement: per world of [`c5_worlds`], with the ageing off and on, one `C5W` line (generation time, peak, sea
/// level, land share, coast cells that changed side, land-height quantiles, lakes, domes and maars and how many stand
/// within a radius of the seam), and one `C5E` line per volcano on land: world, arm, row, kind, crater or wide (the kind's own
/// depression), years, radius in cells, stamped height in metres, and from the finished field the height, height over width,
/// open depression and mid-flank relief in metres (a dash where the grid cannot say). `tools/pool.py` pools them.
///
/// Protects: nothing by itself (a measurement); it asserts only that every world has a volcano table. The input of
/// `docs/evidence/refactor-r1.5-c5-2026-12-22/`. Run: `cargo test --release -p cartalith-godot --test volcano_appearance
/// c5_age_census -- --ignored --nocapture` (`C5_WORLDS`: tag prefixes).
#[test]
#[ignore = "generates 40 worlds; run explicitly with --release"]
fn c5_age_census() {
    for w in c5_picked() {
        let mut base: Option<(Vec<f32>, f64)> = None;
        for on in [false, true] {
            let p = c5_params(&w, on);
            let (gw, gh, kpc) = (p.gw, p.gh, p.map_width_km / p.gw as f64);
            let t0 = std::time::Instant::now();
            let ws = cartalith_engine::generate_terrain(&p);
            let secs = t0.elapsed().as_secs_f64();
            let (sea, mpu) = (ws.sea_level, p.peak_m / (1.0 - ws.sea_level));
            let vt = ws.volcanoes.as_deref().expect("a volcano table");
            let mut land: Vec<f32> = ws.field.iter().copied().filter(|&v| v as f64 > sea).collect();
            land.sort_by(|a, b| a.total_cmp(b));
            let q = |f: f64| (land[((land.len() - 1) as f64 * f) as usize] as f64 - sea) * mpu;
            let class = render::water_bodies_floored_keep(&ws.field, &ws.rainfall, gw, gh, sea, p.world, None, Some(vt)).classification;
            let lakes = c5_lakes(&class, gw, gh, p.world);
            let flipped = base.as_ref().map_or("-".into(), |(f, s)| ws.field.iter().zip(f).filter(|(a, b)| (**a as f64 > sea) != (**b as f64 > *s)).count().to_string());
            let late = |k: EdificeKind| vt.iter().filter(|e| e.kind == Some(k)).count();
            let seam = |k: EdificeKind| vt.iter().filter(|e| e.kind == Some(k) && (e.cx < e.r + 1.0 || e.cx > gw as f64 - 2.0 - e.r)).count();
            println!(
                "C5W {} {}: {secs:.2} s | peak {:.0} m, sea {sea:.6}, land {:.4}, coast cells flipped {flipped} | land m p10 {:.0} p50 {:.0} p90 {:.0} p99 {:.0} | lake cells {} lakes {} of 1-3 cells {} | domes {} ({} at the seam) maars {} ({} at the seam) | fnv {:016x}",
                w.0, if on { "on " } else { "off" }, q(1.0), land.len() as f64 / ws.field.len() as f64, q(0.1), q(0.5), q(0.9), q(0.99),
                lakes.0, lakes.1, lakes.2, late(EdificeKind::Dome), seam(EdificeKind::Dome), late(EdificeKind::Maar), seam(EdificeKind::Maar), fnv(&ws.field)
            );
            for (k, e) in vt.iter().enumerate() {
                let Some(kind) = e.kind else { continue };
                if (e.cx as usize) >= gw || (e.cy as usize) >= gh || ws.field[e.cy as usize * gw + e.cx as usize] as f64 <= sea {
                    continue;
                }
                let m = if e.r >= 2.5 { morphometry(&ws.field, gw, gh, e, mpu, kpc) } else { None };
                // The open depression: the median height at the crater rim over the median inside 0.6 of it (not over the
                // lowest cell, which is a river's bed where one has cut the rim).
                let open = volcano_attr::zones(e).and_then(|(_, rim)| {
                    let rr = (rim * e.r).max(1.0);
                    let (mut floor, mut ring, n) = (Vec::new(), Vec::new(), rr.ceil() as i64 + 1);
                    for (dx, dy) in (-n..=n).flat_map(|dy| (-n..=n).map(move |dx| (dx, dy))) {
                        let (x, y) = (e.cx as i64 + dx, e.cy as i64 + dy);
                        if x < 0 || y < 0 || x >= gw as i64 || y >= gh as i64 {
                            continue;
                        }
                        let (d, v) = ((x as f64 - e.cx).hypot(y as f64 - e.cy), ws.field[y as usize * gw + x as usize] as f64 * mpu);
                        if d < 0.6 * rr { floor.push(v) } else if (rr - 0.8..rr + 0.8).contains(&d) { ring.push(v) }
                    }
                    let middle = |v: &mut Vec<f64>| {
                        v.sort_by(|a, b| a.total_cmp(b));
                        v.get(v.len() / 2).copied()
                    };
                    Some(middle(&mut ring)? - middle(&mut floor)?)
                });
                let f = |v: Option<f64>, d: usize| v.map_or("-".into(), |v| format!("{v:.d$}"));
                println!(
                    "C5E {} {} {k} {} {} {:.0} {:.1} {:.0} {} {} {} {}",
                    w.0, if on { "on" } else { "off" }, kind.key(), if e.crater.is_none() { "wide" } else { "crater" }, volcano_attr::years(e), e.r, e.h * mpu,
                    f(m.map(|m| m.0), 0), f(m.map(|m| m.0 / (m.1 * 1000.0)), 4), f(open, 0), f(c5_ring(&ws.field, gw, gh, e, mpu), 1)
                );
            }
            if !on {
                base = Some((ws.field.to_vec(), sea));
            }
        }
    }
}

/// The arms `C5_ARM` names (`on` or `off`), or both.
fn c5_arms() -> &'static [bool] {
    match std::env::var("C5_ARM").as_deref() {
        Ok("on") => &[true],
        Ok("off") => &[false],
        _ => &[false, true],
    }
}

/// C-5's time: generation of each picked world with the ageing off and on in turn, `C5_REPS` times (5 unless set), one `C5T`
/// line per world and arm with the median and the range in seconds. `C5_ARM=on` or `off` runs one arm only, for a peak-memory
/// reading of the process (`tools/peak.py`).
///
/// Protects: nothing by itself (a measurement). Run: `C5_WORLDS=<tags> cargo test --release -p cartalith-godot --test
/// volcano_appearance c5_time -- --ignored --nocapture`.
#[test]
#[ignore = "generates ten worlds a tag; run explicitly with --release, alone on the machine"]
fn c5_time() {
    let reps = std::env::var("C5_REPS").ok().map_or(5, |n| n.parse().expect("C5_REPS"));
    let arms = c5_arms();
    for w in c5_picked() {
        let mut t = [Vec::new(), Vec::new()];
        for _ in 0..reps {
            for &on in arms {
                let p = c5_params(&w, on);
                let t0 = std::time::Instant::now();
                std::hint::black_box(cartalith_engine::generate_terrain(&p));
                t[usize::from(on)].push(t0.elapsed().as_secs_f64());
            }
        }
        for &on in arms {
            let v = &mut t[usize::from(on)];
            v.sort_by(|a, b| a.total_cmp(b));
            println!("C5T {} {}: {:.2} s [{:.2}..{:.2}] over {}", w.0, if on { "on " } else { "off" }, v[v.len() / 2], v[0], v[v.len() - 1], v.len());
        }
    }
}

/// NQ-6's count: planets (seeds `C5_FROM` to `C5_SEEDS`, 1 to 60 unless set), the ageing off and on, the domes and maars whose disc comes
/// within a cell of the seam or crosses it, and the volcanoes that could carry one there. One `C5S` line per world with
/// such a volcano, and a total.
///
/// Protects: nothing by itself (a measurement). Run: `cargo test --release -p cartalith-godot --test volcano_appearance
/// c5_seam_scan -- --ignored --nocapture`.
#[test]
#[ignore = "generates 120 worlds; run explicitly with --release"]
fn c5_seam_scan() {
    let mut total = [[0usize; 3]; 2];
    let seeds = std::env::var("C5_SEEDS").ok().map_or(60, |n| n.parse().expect("C5_SEEDS"));
    let from = std::env::var("C5_FROM").ok().map_or(1, |n| n.parse().expect("C5_FROM"));
    for seed in from..=seeds {
        let w: C5World = (format!("s{seed}_planet"), seed, None, 40_075.0, true);
        for &on in c5_arms() {
            let p = c5_params(&w, on);
            let ws = cartalith_engine::generate_terrain(&p);
            let vt = ws.volcanoes.as_deref().expect("a volcano table");
            let edge = |e: &PlacedEdifice| e.cx.min(p.gw as f64 - e.cx);
            // A parent whose late kind's ring of sites reaches the seam: a stratocone's upper flank, a scoria cone's plain.
            let parents = vt.iter().filter(|e| matches!(e.kind, Some(EdificeKind::Strato | EdificeKind::Cinder)) && edge(e) < 2.6 * e.r + 2.0).count();
            let late: Vec<&PlacedEdifice> = vt.iter().filter(|e| matches!(e.kind, Some(EdificeKind::Dome | EdificeKind::Maar))).collect();
            let at = late.iter().filter(|e| edge(e) < e.r + 1.0).count();
            let t = &mut total[usize::from(on)];
            (t[0], t[1], t[2]) = (t[0] + parents, t[1] + at, t[2] + late.len());
            if parents > 0 {
                println!("C5S {} {}: {parents} volcanoes by the seam, {at} of {} domes and maars at it", w.0, if on { "on " } else { "off" }, late.len());
            }
        }
    }
    println!("C5S total (volcanoes by the seam, domes and maars at it, all domes and maars): off {:?}, on {:?}", total[0], total[1]);
}

/// C-5's frames for the owner (OG-2): per world, for each kind that has both, the widest volcano under 10 000 years and the
/// widest over 100 000 (else over 10 000), and the supervolcano, and with `C5_SEAM` the late kinds nearest a planet's seam, each with the ageing off and on at x1, x4, x16
/// and x64 as the app draws them (Satellite relief, Quality, the tiles' furrows included). Writes 480 x 432 crops and a
/// `frames.tsv` naming each; `docs/evidence/refactor-r1.5-c5-2026-12-22/tools/sheets.py` lays them out.
///
/// Protects: nothing by itself; `write_png` refuses an empty frame. Run: `C5_OUT=<dir> C5_WORLDS=<tags> cargo test
/// --release -p cartalith-godot --test volcano_appearance c5_age_frames -- --ignored --nocapture`.
#[test]
#[ignore = "generates worlds and renders frames; run explicitly with --release"]
fn c5_age_frames() {
    use std::io::Write;
    const CROP: (usize, usize) = (480, 432);
    let out = std::env::var("C5_OUT").expect("C5_OUT: where the frames go");
    std::fs::create_dir_all(&out).unwrap();
    let mut tsv = std::fs::OpenOptions::new().create(true).append(true).open(format!("{out}/frames.tsv")).unwrap();
    let seam = std::env::var("C5_SEAM").is_ok();
    for w in c5_picked() {
        // The pick is made on the switch-on world, so a dome or maar that only it has is found.
        let mut picks: Vec<(String, PlacedEdifice)> = Vec::new();
        let mut looks: Vec<(f64, f64)> = Vec::new();
        for on in [true, false] {
            let p = c5_params(&w, on);
            let (gw, gh, kpc) = (p.gw, p.gh, p.map_width_km / p.gw as f64);
            let ws = cartalith_engine::generate_terrain(&p);
            let sea = ws.sea_level;
            let vt = ws.volcanoes.as_deref().expect("a volcano table");
            let mut a = TerrainAppearance::for_tier(QualityTier::Quality).with_look(LOOK_SATELLITE);
            a.npr.peak_m = p.peak_m;
            let idx = render::volcano_index_for(vt, &ws.field, gw, gh, sea, Some(p.map_width_km), &a, None);
            if on {
                let on_land = |e: &PlacedEdifice| (e.cx as usize) < gw && (e.cy as usize) < gh && ws.field[e.cy as usize * gw + e.cx as usize] as f64 > sea;
                let owns = |k: usize| idx.winner_at(vt[k].cx, vt[k].cy).is_some_and(|h| h.index == k);
                let cand: Vec<&PlacedEdifice> = (0..vt.len()).filter(|&k| on_land(&vt[k]) && owns(k)).map(|k| &vt[k]).collect();
                if seam {
                    for kind in [EdificeKind::Dome, EdificeKind::Maar] {
                        let edge = |e: &PlacedEdifice| e.cx.min(gw as f64 - e.cx);
                        if let Some(e) = cand.iter().filter(|e| e.kind == Some(kind)).min_by(|a, b| edge(a).total_cmp(&edge(b))) {
                            picks.push((format!("seam_{}", kind.key()), **e));
                        }
                    }
                } else {
                    use EdificeKind::{Cinder, Dome, Maar, Shield, Strato, Supervolcano};
                    for kind in [Cinder, Strato, Shield, Dome, Maar] {
                        // The widest of an age band, so the shape has cells to show.
                        let widest = |lo: f64, hi: f64| {
                            cand.iter().filter(|e| e.kind == Some(kind) && (lo..hi).contains(&volcano_attr::years(e))).max_by(|a, b| a.r.total_cmp(&b.r)).copied()
                        };
                        // A pair or nothing: the sheet is a comparison.
                        if let (Some(y), Some(o)) = (widest(0.0, 1.0e4), widest(1.0e5, 1.0e9).or_else(|| widest(1.0e4, 1.0e5))) {
                            picks.push((format!("{}_young", kind.key()), *y));
                            picks.push((format!("{}_old", kind.key()), *o));
                        }
                    }
                    if let Some(e) = cand.iter().find(|e| e.kind == Some(Supervolcano)) {
                        picks.push(("supervolcano_old".into(), **e));
                    }
                }
            }
            if on {
                let high = |x: f64, y: f64| {
                    x >= 0.0 && y >= 0.0 && (x as usize) < gw && (y as usize) < gh && ws.field[y as usize * gw + x as usize] as f64 > sea + 0.03
                };
                looks = picks
                    .iter()
                    .map(|(_, e)| {
                        (0..8)
                            .map(|k| (k as f64 * std::f64::consts::FRAC_PI_4).sin_cos())
                            .map(|(s, c)| (e.cx + 0.55 * e.r * c, e.cy + 0.55 * e.r * s))
                            .find(|&(x, y)| high(x, y))
                            .unwrap_or((e.cx, e.cy))
                    })
                    .collect();
            }
            let lith = cartalith_civ::build_lithology(&ws.field, &ws.age_field, &ws.volcanic_field, &ws.crust_field, &ws.resistance_field, &ws.rainfall, sea);
            let lakes = render::water_bodies_floored_keep(&ws.field, &ws.rainfall, gw, gh, sea, p.world, None, Some(vt)).classification;
            let pre = GridPrecompute::build(&ws.field, &ws.temperature, &ws.rainfall, Some(&ws.flow_discharge), gw, gh, sea, p.world, &a, Some(p.map_width_km));
            let fr = cartalith_terrain::edifice_pits::EdificeFrame::from_volcanic_field(&ws.volcanic_field, gw, gh, false);
            let fr = if on { fr.with_ages(vt) } else { fr };
            let c = RenderCtx::from_precomputed(&ws.field, &ws.temperature, &ws.rainfall, Some(&ws.flow_discharge), gw, gh, sea, p.world, p.climate.lat_n, p.climate.lat_s, a.clone(), &pre)
                .expect("context")
                .with_lithology(&lith)
                .with_lakes(&lakes)
                .with_volcanoes(&idx)
                .with_edifice_frame(&fr, p.peak_m);
            let tf = TileFields::new(&c, None).with_maar_lakes(&c, Some(vt));
            let fit = SCREEN_W as f64 / gw as f64;
            for ((name, e), (lx, ly)) in picks.iter().zip(&looks) {
                for (rung, ppc) in [("x1", fit), ("x4", 4.0 * fit), ("x16", 16.0 * fit), ("x64", 64.0 * fit)] {
                    // x64 looks at the flank where a volcano is wider than the frame: at the first bearing of eight whose
                    // mid-flank is well above the sea in the switch-on world (kept for the other arm).
                    let (gx, gy) = if rung == "x64" && e.r * ppc > CROP.0 as f64 * 0.5 { (*lx, *ly) } else { (e.cx, e.cy) };
                    let f = if rung == "x1" { base_frame(&c, gx, gy, ppc) } else { frame(&c, &tf, gx, gy, ppc, w.1) };
                    let (x0, y0) = ((SCREEN_W - CROP.0) / 2, (SCREEN_H - CROP.1) / 2);
                    let crop: Vec<u8> = (y0..y0 + CROP.1).flat_map(|y| f[(y * SCREEN_W + x0) * 3..(y * SCREEN_W + x0 + CROP.0) * 3].to_vec()).collect();
                    let file = format!("{}_{name}_{rung}_{}.png", w.0, if on { "after" } else { "before" });
                    // Mean luma step to the right neighbour inside the crop: the detail a zoom shows.
                    let l = |i: usize| 0.2126 * crop[i] as f64 + 0.7152 * crop[i + 1] as f64 + 0.0722 * crop[i + 2] as f64;
                    let g = (0..CROP.0 * CROP.1 - 1).map(|k| (l(3 * k + 3) - l(3 * k)).abs()).sum::<f64>() / (CROP.0 * CROP.1) as f64;
                    write_png(&format!("{out}/{file}"), CROP.0, CROP.1, crop);
                    writeln!(tsv, "{file}\t{}\t{name}\t{rung}\t{on}\t{:.0}\t{:.2}\t{:.1}\t{g:.3}", w.0, volcano_attr::years(e), e.r * kpc, e.r * ppc).unwrap();
                }
            }
            println!("C5F {} {}: {} picks", w.0, if on { "on" } else { "off" }, picks.len());
        }
    }
}

/// Protects (LC-32): the colour of a volcano over a planet's date line. Its far half, stamped on the other side of the map, is on the volcano for the one
/// index every drawing uses, and its rock's pattern runs on through the line: the ground half a cell either side of it has one colour. A
/// world whose cone was cut off at the edge, and a regional map, draw nothing there. MUTATIONS: `planet` read as `None` in
/// `render::volcano_index_for`; `hit.x` as the pixel's own `x` in `from_hit`.
#[test]
fn a_volcano_over_the_date_line_is_coloured_whole() {
    let e = PlacedEdifice { rift_bearing: None, setting: VolcanicSetting::Arc, cx: 2.0, cy: 30.0, r: 20.0, h: 0.3, kind: Some(EdificeKind::Strato), age: 0.0, years: Some(5_000.0), crater: Some((0.02, 0.05)) };
    // The stamp's own mark, on both sides of the line or on the near one alone.
    let marks = |both: bool| -> Vec<f32> {
        (0..96 * 64).map(|i| {
            let (x, y) = ((i % 96) as f64, (i / 96) as f64);
            let x = if both && x > 48.0 { x - 96.0 } else { x };
            (1.0 - (x - e.cx).hypot(y - e.cy) / e.r).max(0.0) as f32
        }).collect()
    };
    let a = TerrainAppearance { lava_flows: 0.0, ..sat() };
    let index = |planet: Option<&[f32]>| render::volcano_index_for(&[e], &vec![0.5; 96 * 64], 96, 64, 0.42, Some(38.4), &a, planet);
    let (whole, cut) = (marks(true), marks(false));
    let (idx, old, region) = (index(Some(&whole)), index(Some(&cut)), index(None));
    let at = |i: &VolcanoIndex, x: f64| volcano_look::sample(i, x, 30.0, 0.4, 0.004);
    assert!(at(&idx, 90.0).is_some() && at(&old, 90.0).is_none() && at(&region, 90.0).is_none());
    // One hair either side of the line: the same place on the volcano.
    let (east, west) = (at(&idx, 96.0 - 1e-6).unwrap(), at(&idx, 0.0).unwrap());
    let rock = |v| volcano_look::ground(&a, v, 0.2, 0.5).rock;
    let (p, q) = (rock(&east), rock(&west));
    assert!((east.p_km[0] - west.p_km[0]).abs() < 1e-5 && (p.0 - q.0).abs() + (p.1 - q.1).abs() + (p.2 - q.2).abs() < 0.1, "{p:?} against {q:?}");
}

/// Protects (LC-32): the acid lake in a crater over the date line has one pattern: half a hair either side of the line one colour, and the far side
/// is tinted at all. MUTATION: `h.x` as the pixel's own `x` in `volcano_look::crater_lake`.
#[test]
fn a_crater_lake_over_the_date_line_has_one_pattern() {
    let e = PlacedEdifice { rift_bearing: None, setting: VolcanicSetting::Arc, cx: 1.0, cy: 30.0, r: 20.0, h: 0.3, kind: Some(EdificeKind::Strato), age: 0.0, years: Some(20.0), crater: None };
    let idx = VolcanoIndex::round(&[e], 96, 64, |_| true);
    let base = (40.0, 70.0, 120.0);
    let at = |x: f64, y: f64| volcano_look::crater_lake(&idx, x, y, 0.4, 0.002, base, 1.0);
    for y in [27.0, 29.5, 31.25, 33.0] {
        let (p, q) = (at(96.0 - 1e-7, y), at(0.0, y));
        assert!(p != base && (p.0 - q.0).abs() + (p.1 - q.1).abs() + (p.2 - q.2).abs() < 0.05, "row {y}: {p:?} against {q:?}");
    }
}

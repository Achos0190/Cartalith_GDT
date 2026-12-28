//! **The sea of Natural Vibrant** (owner, 2026-12-23, Ruling LC item 47; `docs/evidence/world-look-study-2026-12-23/README.md`
//! 2.5): coloured by its depth in metres, the same water in the same colour on every map, with no pale bands by latitude over
//! the deep sea, lakes that keep their own rule, and the pale edge in the water along the coast. The numbers are the ruling's, written out, not the code's constants.

use crate::render;
use render::{BakeFields, RenderCtx, TerrainAppearance, TileBounds, TileFields};

/// Fixture grid, in cells: wide enough for a shore, a shelf and open sea.
const GW: usize = 64;
/// Fixture grid height, in cells.
const GH: usize = 48;

/// One world of the fixture: its height, temperature and rain fields, its sea level, peak altitude and map width.
struct World {
    field: Vec<f32>,
    temp: Vec<f32>,
    rain: Vec<f32>,
    sea: f64,
    peak: f64,
    km: f64,
}

/// Land in the ten western columns 500 m up, then sea whose floor is `depth_m(x)` metres down, at `t` degrees everywhere.
fn world(sea: f64, peak: f64, km: f64, t: f32, depth_m: impl Fn(usize) -> f64) -> World {
    let unit = (1.0 - sea) / peak;
    let field = (0..GW * GH).map(|i| { let x = i % GW; (sea + if x < 10 { 500.0 } else { -depth_m(x) } * unit) as f32 }).collect();
    World { field, temp: vec![t; GW * GH], rain: vec![0.4; GW * GH], sea, peak, km }
}

/// Natural Vibrant as the app hands it over for `w`: the world's peak altitude filled in.
fn look(w: &World) -> TerrainAppearance {
    let mut a = TerrainAppearance::default().with_look(render::LOOK_VIBRANT);
    a.npr.peak_m = w.peak;
    a
}

/// A drawing context for `w` under `a`, with the map's width.
fn ctx<'a>(w: &'a World, a: TerrainAppearance) -> RenderCtx<'a> {
    RenderCtx::with_appearance(&w.field, &w.temp, &w.rain, None, GW, GH, w.sea, false, 55.0, 5.0, a).with_map_scale(w.km)
}

/// CIELAB lightness (D65, 0..100) of an sRGB colour in 0..255.
fn lightness(c: (f64, f64, f64)) -> f64 {
    let lin = |v: f64| { let v = (v / 255.0).clamp(0.0, 1.0); if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } };
    let y = 0.2126 * lin(c.0) + 0.7152 * lin(c.1) + 0.0722 * lin(c.2);
    if y > 0.008856 { 116.0 * y.cbrt() - 16.0 } else { 903.3 * y }
}

/// Protects: the ruling's depths as literals -- shelf colours to 200 m, the slope to 3 000 m, darkest from 6 000 m and beyond.
#[test]
fn the_ramp_reads_real_metres() {
    use render::sea_ramp_by_metres as f;
    let near = |a: f64, b: f64| assert!((a - b).abs() < 1e-12, "{a} against {b}");
    near(f(-50.0), 0.0);
    near(f(0.0), 0.0);
    near(f(100.0), 0.1);
    near(f(200.0), 0.2);
    near(f(1600.0), 0.375);
    near(f(3000.0), 0.55);
    near(f(3500.0), 0.625);
    near(f(4500.0), 0.775);
    near(f(6000.0), 1.0);
    near(f(57_000.0), 1.0);
}

/// Protects: the same water has the same colour on a planet and on a region cut from it. Two worlds with sea levels 0.42 and
/// 0.89 and peaks of 4 000 and 7 576 m hold the same floor in metres; every sea pixel agrees. The control is the share rule,
/// under which they do not. MUTATION: `(self.sea_level - hs) * k)` -> `* 9000.0)` in `RenderCtx::sea_depth` (one metre a unit for
/// every world) turns it red.
#[test]
fn the_same_depth_has_the_same_colour_on_two_worlds() {
    let floor = |x: usize| 40.0 * (x - 9) as f64;
    let (a, b) = (world(0.42, 4000.0, 800.0, 12.0, floor), world(0.89, 7576.0, 40_075.0, 12.0, floor));
    let worst = |on: bool| {
        let c = |w: &World| { let mut l = look(w); l.sea_by_metres = on; l.coast_edge = 0.0; l };
        let (ca, cb) = (ctx(&a, c(&a)), ctx(&b, c(&b)));
        let mut worst = 0f64;
        // Away from the shore, where the sea floor is smoothed with the land beside it.
        for x in 20..GW {
            let (p, q) = (render::cell_color(&ca, x, 20), render::cell_color(&cb, x, 20));
            worst = worst.max((p.0 - q.0).abs()).max((p.1 - q.1).abs()).max((p.2 - q.2).abs());
        }
        worst * 255.0
    };
    assert!(worst(true) < 1.0, "the same depth differs by {} levels", worst(true));
    assert!(worst(false) > 5.0, "the control: the share rule gives two colours, {}", worst(false));
}

/// Protects: a look that colours the sea by a share of its height, not by metres, over a settled floor (C-13, `WorldState::sea_floor_settled`). Settled, a deep sea fills
/// little of that height, and the whole of it would be drawn as shallows; so the share is an ordinary map's, and the same water has the same colour at sea level 0.42 and
/// 0.84. The control is the unsettled floor's rule, under which the high sea stays pale. MUTATIONS: `darkest_depth` in `RenderCtx::sea_depth` as `self.sea_level`; `settled` left out of `darkest_depth`.
#[test]
fn a_settled_floor_keeps_the_share_rules_colours() {
    let floor = |x: usize| 80.0 * (x - 9) as f64; // to 4 300 m, the ordinary map's 6 445 m of height under the sea
    let (a, b) = (world(0.42, 8900.0, 800.0, 12.0, floor), world(0.84, 8900.0, 800.0, 12.0, floor));
    let look = |w: &World, settled| { let mut l = TerrainAppearance::default(); (l.npr.peak_m, l.npr.sea_floor) = (w.peak, settled); l };
    let ordinary = ctx(&a, look(&a, true));
    for (settled, same) in [(true, true), (false, false)] {
        let high = ctx(&b, look(&b, settled));
        let worst = (20..GW).map(|x| { let (p, q) = (render::cell_color(&ordinary, x, 20), render::cell_color(&high, x, 20)); (p.0 - q.0).abs().max((p.1 - q.1).abs()).max((p.2 - q.2).abs()) * 255.0 }).fold(0.0, f64::max);
        assert_eq!(worst < 1.0, same, "settled {settled}: {worst} levels apart");
        assert!(same || worst > 15.0, "the control: {worst}");
        // The look says so in the tile cache's key when it is on, and an old project saved again gains no key when it is not.
        assert_eq!(serde_json::to_string(&look(&b, settled)).expect("a look is plain data").contains("sea_floor"), settled);
    }
}

/// Protects: no pale band by latitude over the deep sea -- warm (27 C) and cold (0 C) water 3 000 m deep and more has the
/// colour of mild water -- while the shelf keeps its tints. MUTATION: `(k, k)` -> `(k, 1.0)` turns the cold row red.
#[test]
fn warm_and_cold_water_tint_the_shelf_and_not_the_deep_sea() {
    let a = TerrainAppearance::default().with_look(render::LOOK_VIBRANT);
    let at = |m: f64, t: f64| render::sea_color_core(&a, render::sea_ramp_by_metres(m), t, 0.5, 1.0, 1.0, None, 0.0);
    for t in [27.0, 0.0] {
        for m in [3000.0, 5000.0, 20_000.0] {
            assert_eq!(at(m, t), at(m, 12.0), "{m} m at {t} C");
        }
        assert!(lightness(at(100.0, t)) > lightness(at(100.0, 12.0)) + 2.0, "the shelf at {t} C keeps its tint");
    }
    // And the deep sea is the darkest thing on the map (the study's bar: under 22).
    assert!(lightness(at(6000.0, 12.0)) < 22.0);
}

/// Protects: metres are never guessed -- without a peak altitude the sea is the share rule, byte for byte.
#[test]
fn without_a_peak_altitude_the_share_rule_stays() {
    let w = world(0.42, 4000.0, 800.0, 12.0, |x| 40.0 * (x - 9) as f64);
    let mut on = look(&w);
    on.npr.peak_m = 0.0;
    let off = TerrainAppearance { sea_by_metres: false, ..on.clone() };
    let (a, b) = (ctx(&w, on), ctx(&w, off));
    for x in 10..GW {
        assert_eq!(render::cell_color(&a, x, 20), render::cell_color(&b, x, 20), "x {x}");
    }
}

/// Protects: a lake is coloured by its own water depth ([`render::lake_depth_axis`], 0.30 to 0.62 of the ramp) and is never
/// black, warm, mild or cold. 25 is a labelled judgement: well above the deep sea's 15.
#[test]
fn no_lake_is_black() {
    let a = TerrainAppearance::default().with_look(render::LOOK_VIBRANT);
    for (depth, t) in [(0.30, 12.0), (0.62, 12.0), (0.62, 27.0), (0.62, 0.0)] {
        let l = lightness(render::lake_color_depth(&a, depth, t, 0.5, 1.0));
        assert!(l > 25.0, "a lake at {depth} and {t} C has lightness {l}");
    }
}

/// Protects: the width of the pale coast edge, as hand-worked literals. On an 800 km map (0.390625 km a cell) at one pixel a
/// cell the edge is 36 pixels wide over a shelf and 8 over deep water, and half faded half way; on a planet (19.57 km a cell) a
/// real shelf's 80 km is 4 cells, so the least width, 8 pixels, holds; at 32 pixels a cell it is 1.5 and 3 cells. MUTATION:
/// `smoothstep(50.0, 200.0` -> `smoothstep(5000.0, 6000.0` (wide everywhere) turns the deep row red.
#[test]
fn the_coast_edge_is_wide_over_a_shelf_and_narrow_where_it_falls_off() {
    use render::coast_edge_fall as f;
    let near = |a: f64, b: f64| assert!((a - b).abs() < 1e-9, "{a} against {b}");
    let k = 0.390625;
    near(f(0.0, 30.0, k, 1.0), 1.0);
    near(f(18.0, 30.0, k, 1.0), 0.5);
    near(f(36.0, 30.0, k, 1.0), 0.0);
    near(f(4.0, 2000.0, k, 1.0), 0.5);
    near(f(8.0, 2000.0, k, 1.0), 0.0);
    near(f(4.0, 30.0, 19.57, 1.0), 0.5);
    near(f(1.5, 30.0, k, 1.0 / 32.0), 0.5);
    near(f(0.75, 2000.0, k, 1.0 / 32.0), 0.5);
}

/// Protects: the edge is drawn in the water and nowhere else. On a shelf coast the water at the shore takes it, at least 10 L
/// lighter than the shelf (the owner's maps: 13 to 19), the far sea and every land pixel are the same float, and with
/// no peak altitude the edge is off (never guessed). MUTATION: `coast_edge: 0.85` -> `0.0` turns the first check red.
#[test]
fn the_coast_edge_lightens_the_shore_water_and_nothing_else() {
    let w = world(0.42, 4000.0, 800.0, 12.0, |x| if x < 40 { 60.0 } else { 3000.0 });
    let off = TerrainAppearance { coast_edge: 0.0, ..look(&w) };
    let (a, b) = (ctx(&w, look(&w)), ctx(&w, off.clone()));
    assert_ne!(render::cell_color(&a, 11, 20), render::cell_color(&b, 11, 20), "the shore water takes the edge");
    let shelf = |edge: f64| lightness(render::sea_color_core(&off, render::sea_ramp_by_metres(100.0), 12.0, 0.5, 1.0, 1.0, None, edge));
    assert!(shelf(0.85) > shelf(0.0) + 10.0, "the edge at the shore {} against the shelf {}", shelf(0.85), shelf(0.0));
    for x in (0..10).chain(50..GW) {
        assert_eq!(render::cell_color(&a, x, 20), render::cell_color(&b, x, 20), "x {x}");
    }
    let blind = |edge: f64| { let mut q = TerrainAppearance { coast_edge: edge, ..off.clone() }; q.npr.peak_m = 0.0; q };
    assert_eq!(render::cell_color(&ctx(&w, blind(0.85)), 10, 20), render::cell_color(&ctx(&w, blind(0.0)), 10, 20));
}

/// Protects: the screen and the export draw the same coast edge at any grid size (both show the whole map), and a tile draws
/// it too, narrower on the ground the deeper the zoom.
#[test]
fn the_coast_edge_reaches_the_export_and_the_tiles() {
    // 25 km over 64 cells: 0.390625 km a cell, the default map's.
    let w = world(0.42, 4000.0, 25.0, 12.0, |_| 60.0);
    let c = ctx(&w, look(&w));
    let bake = BakeFields::new(&c);
    for x in 10..20 {
        let (s, e) = (render::cell_color(&c, x, 20), bake.pixel(&c, x as f64, 20.0));
        assert!((s.0 - e.0).abs().max((s.1 - e.1).abs()).max((s.2 - e.2).abs()) < 1.0 / 255.0, "x {x}");
    }
    // How many cells of water the edge moves, on a tile of the whole fixture at one pixel a cell and on one at four.
    let reach = |k: usize| {
        let (tw, th) = ((GW - 1) / k + 1, (GH - 1) / k + 1);
        let b = TileBounds { x: 8.0, y: 8.0, w: (tw - 1) as f64, h: (th - 1) as f64 };
        let (pw, ph) = ((tw - 1) * k + 1, (th - 1) * k + 1);
        let z: Vec<f32> = (0..pw * ph).map(|i| w.field[8 * GW + (8 + (i % pw) / k).min(GW - 1)]).collect();
        let draw = |a: &TerrainAppearance| { let c = ctx(&w, a.clone()); let tf = TileFields::new(&c, None).without_lakes(); render::render_biome_tile_rgba(&c, &z, pw, ph, b, &tf) };
        let (p, q) = (draw(&look(&w)), draw(&TerrainAppearance { coast_edge: 0.0, ..look(&w) }));
        (0..pw).filter(|&x| p[(ph / 2 * pw + x) * 4] != q[(ph / 2 * pw + x) * 4]).count() as f64 / k as f64
    };
    assert!(reach(1) > 20.0, "a 36 pixel edge at one pixel a cell reaches {} cells", reach(1));
    assert!(reach(4) > 5.0 && reach(4) < 10.0, "at four pixels a cell it reaches {} cells", reach(4));
}

/// Protects: where the shore is, and that the edge replaces the surf. The first sea cell's centre lies half a cell from the
/// drawn shore: with a width of 3 cells over 30 m of water the edge there is `0.85 * (1 - smoothstep(1/6))` = 0.7870, one cell
/// further out 0.425. And water at the shore under a whole edge is the edge's own colour, not the reference's surf over it.
/// MUTATION: `- 0.5).max(0.0)` -> `- 1.0).max(0.0)` turns the first part red, `surf * 0.5 * (1.0 - edge)` -> `surf * 0.5` the last.
#[test]
fn the_edge_starts_at_the_shore_and_covers_the_surf() {
    let w = world(0.42, 4000.0, 25.0, 12.0, |_| 30.0);
    let c = ctx(&w, look(&w));
    let floor = 0.42 - 30.0 * 0.58 / 4000.0;
    assert!((c.coast_edge_at(10.0, 20.0, floor, 1.0 / 32.0) - 0.7870).abs() < 1e-3);
    assert!((c.coast_edge_at(11.0, 20.0, floor, 1.0 / 32.0) - 0.425).abs() < 1e-3);
    let at_shore = render::sea_color_core(&look(&w), 0.0, 12.0, 0.5, 1.0, 1.0, None, 1.0);
    assert!((at_shore.0 - 134.0).abs().max((at_shore.1 - 180.0).abs()).max((at_shore.2 - 178.0).abs()) < 1e-9, "{at_shore:?}");
}

/// Protects: on a whole planet the passes look across the date line, and nowhere else. The oracle is the same field laid three
/// times side by side as a region: its middle copy knows both sides. The planet equals it -- the coast distance to a rounding,
/// the sky view and shadow with their scale kept -- and a region (`wrap` off) equals the planet away from the line only.
/// MUTATION: `if wrap { 2 }` -> `{ 1 }`, or `rem_euclid(w)` -> `clamp(0, w - 1)`, turns it red.
#[test]
fn a_planet_looks_across_the_date_line() {
    let (w, h) = (96usize, 40usize);
    // Land against the right border, whose coast is also the left border's; an island; and land five columns in from the left
    // border, which the right border reaches only in the second round of sweeps.
    let one: Vec<f32> = (0..w * h).map(|i| { let (x, y) = (i % w, i / w); if x > 92 && (8..30).contains(&y) || x == 40 && y == 5 || x == 5 && y > 34 { 0.8 } else { 0.2 } }).collect();
    let three: Vec<f32> = (0..3 * w * h).map(|i| one[i / (3 * w) * w + i % w]).collect();
    let (planet, region, tiled) = (render::coast_distance(&one, w, h, 0.5, true), render::coast_distance(&one, w, h, 0.5, false), render::coast_distance(&three, 3 * w, h, 0.5, false));
    for i in 0..w * h {
        assert!((planet[i] - tiled[i / w * 3 * w + w + i % w]).abs() < 1e-3, "cell {i}: {} against {}", planet[i], tiled[i / w * 3 * w + w + i % w]);
    }
    assert_eq!(planet[20 * w], 1.0, "the sea at the left border touches the land across the line");
    assert!(region[20 * w] > 10.0, "a region has no line");
    assert_eq!(planet[38 * w + w - 1], 6.0, "the right border reaches the land five columns in on the other side");
    // The horizon passes: the border cell stands beside a wall across the line, the middle of the map does not see it.
    for (p, r) in [(render::build_svf(&one, w, h, 1.0, true), render::build_svf(&one, w, h, 1.0, false)), (render::build_sun_shadow(&one, w, h, 270.0, 20.0, 1.0, true), render::build_sun_shadow(&one, w, h, 270.0, 20.0, 1.0, false))] {
        assert!(p[20 * w] < r[20 * w], "the border cell sees the wall across the line");
    }
}

/// Protects: a whole planet's picture near the date line, and nothing else: turning `across_date_line` off moves the outer
/// columns and not the middle; a region draws the same bytes either way; the reference has it off.
#[test]
fn the_line_moves_a_planets_border_and_no_region() {
    let mut w = world(0.42, 4000.0, 40_075.0, 12.0, |x| if x > 55 { 40.0 } else { 3000.0 });
    for (i, h) in w.field.iter_mut().enumerate() { if i % GW > 60 { *h = 0.6 } else if i % GW < 10 { *h = 0.41 } }
    let draw_with = |edge: f64, world: bool, line: bool| {
        let c = RenderCtx::with_appearance(&w.field, &w.temp, &w.rain, None, GW, GH, w.sea, world, 55.0, 5.0, TerrainAppearance { across_date_line: line, coast_edge: edge, ..look(&w) }).with_map_scale(w.km);
        (0..GW).map(|x| render::cell_color(&c, x, 20)).collect::<Vec<_>>()
    };
    let draw = |world: bool, line: bool| draw_with(0.85, world, line);
    let (on, off) = (draw(true, true), draw(true, false));
    assert_ne!(draw_with(0.0, true, true)[0], draw_with(0.0, true, false)[0], "the sea's own shade looks across too");
    assert_ne!(on[0], off[0]);
    assert_eq!(on[20..50], off[20..50]);
    assert_eq!(draw(false, true), draw(false, false));
    assert!(!TerrainAppearance::js_reference().across_date_line && TerrainAppearance::default().across_date_line);
}

/// Protects: the screen, the export and a deep-zoom tile draw the same sea under the look (`BakeFields::pixel` and
/// `render_biome_tile_rgba` against `cell_color`), so none of the three keeps the share rule. Without the coast edge, whose
/// width is in the picture's own pixels and so differs between a tile and a whole map.
#[test]
fn screen_export_and_tile_draw_the_same_sea() {
    let w = world(0.42, 4000.0, 800.0, 12.0, |x| 60.0 * (x - 9) as f64);
    let a = TerrainAppearance { exag: 0.0, coast_edge: 0.0, ..look(&w) };
    let c = ctx(&w, a.clone());
    let bake = BakeFields::new(&c);
    let mut raw = vec![0u8; GW * GH * 3];
    for (i, px) in raw.chunks_mut(3).enumerate() {
        let (r, g, b) = render::cell_color(&c, i % GW, i / GW);
        px.copy_from_slice(&[r, g, b].map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8));
    }
    let tf = TileFields::new(&c, Some(&raw)).without_lakes();
    let tile = render::render_biome_tile_rgba(&c, &w.field, GW, GH, TileBounds { x: 0.0, y: 0.0, w: (GW - 1) as f64, h: (GH - 1) as f64 }, &tf);
    let mut finished = raw.clone();
    render::finish_raster(&a, &mut finished, GW, GH, false, &render::build_grade_influence(&c, GW, GH), render::ColorSpace::Srgb);
    for y in 0..GH {
        for x in 10..GW {
            let (s, e) = (render::cell_color(&c, x, y), bake.pixel(&c, x as f64, y as f64));
            assert!((s.0 - e.0).abs().max((s.1 - e.1).abs()).max((s.2 - e.2).abs()) < 1.0 / 255.0, "export at {x}, {y}");
            let i = y * GW + x;
            for ch in 0..3 {
                assert!(tile[i * 4 + ch].abs_diff(finished[i * 3 + ch]) <= 1, "tile at {x}, {y}");
            }
        }
    }
}

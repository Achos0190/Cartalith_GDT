//! **The generated worlds the gates read** (`REFACTOR_PLAN.md` §3.1 G0-g and G0-h, 2026-12-21).
//!
//! [`gate_world`] has no young volcano, so those two gates saw nothing of the young cones, their lava or a lake in a
//! young crater; [`volcano_world`] (added at P-2) has all three. Each gate records both, one digest-of-digests a world,
//! and GT-export a third, [`planet_world`], for the wrap. The set-up functions below them are shared with GT-lod.
//!
//! What it is: `generate_terrain` over `params::defaults()` (every ruled divergence on, CPU path, as the app
//! generates), at a fixed seed and a fixed small grid, so a digest taken of it is a digest of the world's pixels
//! and of nothing else. [`gate_world`] is built per test (a few hundred milliseconds in release) and never cached
//! across tests, so a mutant that edits one field cell in a test cannot leak into another test.
//!
//! Why it is not the plan's "G0-d world": G0-d (the populated project fixture) lands in another lane and holds
//! no generated terrain this size. A generated world is the brief's choice, and what the export and the info
//! tiles read is the terrain's own fields, which this has in full (height, temperature, rainfall, flow, the four
//! substrate grids and the river flag).
//!
//! **Must never:** read the clock, the environment or the machine (a digest over it would then differ between
//! runs), turn the GPU path on (its terrain digest is this PC's only, `REFACTOR_PLAN.md` GT-bench), or be used by
//! a test that asserts a pixel value (it gates *equality with the record*, not a look).
//!
//! Only built under `cfg(test)` (`lib.rs` declares it so), and by the unit tests of two crates: this one's, and until T3-d
//! `cartalith-godot`'s, whose `export_digest.rs` reads it: every `crate::` path here must hold in both.

use cartalith_engine::WorldState;

use crate::render::{self, QualityTier, TerrainAppearance};
use crate::river_field::PaintSource;
use crate::river_stroke_core::{DrawnRun, RiverGeometry, ShoreReach};
use std::sync::Arc;

/// Grid width of the gate world. **Labelled judgement:** the smallest grid on which every one of the eight
/// info views and the three deep-zoom levels the gate samples (x1, x4, x16) exist and carry land, coast and
/// relief; generation at this size takes well under a second in release. Checked by the info digest's own
/// non-emptiness assertions, not by this constant.
pub(crate) const GATE_GW: usize = 384;

/// Grid height: the reference frame's `0.64` aspect (`reference_grid_h(GATE_GW, false)`), written as a literal so
/// a change to that helper cannot silently re-shape the gate world.
pub(crate) const GATE_GH: usize = 246;

/// The world's seed: the `jq_glacier_frames` / `lod_tile_bench` world seed (`tect.seed = 810621`), a world known
/// to carry both ranges and coasts. Any fixed value would do; reusing it keeps one seed's story across harnesses.
pub(crate) const GATE_SEED: u32 = 810_621;

/// The second world's seed: **the young-volcano world**, the same grid and width as the gate world. Chosen by a census
/// of candidate seeds (2026-12-28, `cartalith-native/docs/evidence/refactor-p2-p3-2026-12-28/`, the section on the
/// independent check): 3 young stratovolcanoes and shields, 106 lake cells that take the acid crater tint under the
/// satellite look, and 793 cells whose water class differs between the live export's lake rule and the bare flood.
/// The seed before it (71077345) had only maar lakes, which take no tint. The premises it must keep are asserted by
/// `export_digest`.
pub(crate) const GATE_VOLCANO_SEED: u32 = 1;

/// Map width in km: the New World dialog's default region (800 km), so the km-keyed laws (river width, map
/// scale, zoom detail) run at the width the app's default world uses.
pub(crate) const GATE_KM: f64 = 800.0;

/// The generated world and the parameters it came from.
pub(crate) struct GateWorld {
    /// The parameters, after `resolve_peak` (the plate-derived peak the app's generate applies).
    pub p: cartalith_engine::WorldParams,
    /// The generated terrain state.
    pub ws: WorldState,
}

/// Generates the gate world: deterministic in the build (no clock, no thread count dependence: the generation
/// digests `REFACTOR_PLAN.md` GT-bench pins hold across thread counts).
pub(crate) fn gate_world() -> GateWorld {
    world_of(GATE_SEED)
}

/// The young-volcano world ([`GATE_VOLCANO_SEED`]), built as [`gate_world`] is in everything but the seed.
pub(crate) fn volcano_world() -> GateWorld {
    world_of(GATE_VOLCANO_SEED)
}

/// The first stratovolcano or shield of `w`'s volcano table under `FRESH_YEARS` old, the edifices C-7 lays down after
/// the ice. A cinder cone is left out: at this cell size it is recorded and not stamped (Ruling IU item 4).
pub(crate) fn young_cone(w: &GateWorld) -> Option<&cartalith_terrain::PlacedEdifice> {
    use cartalith_terrain::{EdificeKind, volcano_age::FRESH_YEARS, volcano_attr::years};
    w.ws.volcanoes.as_deref()?.iter().find(|e| matches!(e.kind, Some(EdificeKind::Strato | EdificeKind::Shield)) && years(e) < FRESH_YEARS)
}

/// The third world, GT-export's **wrapped** case: the gate seed as a whole planet (Earth's circumference, the grid at
/// the app's planet aspect of 2:1), so that the export's wrap and its latitude-from-row code are read.
pub(crate) fn planet_world() -> GateWorld {
    world_with(GATE_SEED, GATE_GW / 2, 40_075.0, true)
}

/// The recipe of the two regional gate worlds, at `seed`.
fn world_of(seed: u32) -> GateWorld {
    world_with(seed, GATE_GH, GATE_KM, false)
}

/// The one recipe every gate world is made by.
fn world_with(seed: u32, gh: usize, km: f64, planet: bool) -> GateWorld {
    let mut p = cartalith_engine::params::defaults();
    p.gw = GATE_GW;
    p.gh = gh;
    p.tect.seed = seed as _;
    p.tect.plates = 14;
    p.map_width_km = km;
    p.world = planet;
    p.use_gpu = false;
    cartalith_engine::resolve_peak(&mut p);
    let ws = cartalith_engine::generate_terrain(&p);
    GateWorld { p, ws }
}

/// FNV-1a 64 (the published offset basis and prime) over raw bytes. Digests here are for **equality between a
/// run and a record**, not security; 64 bits is ample for the few hundred artifacts one gate compares.
pub(crate) fn fnv(b: &[u8]) -> u64 {
    b.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, &x| (h ^ x as u64).wrapping_mul(0x0000_0100_0000_01b3))
}

/// Whether `b` has at least two distinct byte values: the cheapest check that a digested artifact is a picture
/// and not a blank (`MISTAKES.md`: an empty or uniform fixture proves nothing).
pub(crate) fn non_uniform(b: &[u8]) -> bool {
    b.first().is_some_and(|&f| b.iter().any(|&x| x != f))
}

// ---------------------------------------------------------------------------
// The live export's and tiles' set-up, for the gates that draw pictures (GT-export, GT-lod).
//
// Where the live code has a free function, it is called: `render::session_npr`, `cartalith_civ::water::water_bodies_at`,
// `valley_shade::valley_shade_field`, `river_field::PaintSource`, `render::volcano_index_for`, the shore field. Where
// it is a method of `WorldGen` (`appearance_rebased`, `export_render_with`'s composition), a `cargo test` cannot call
// it and the lines are copied here; a change to those methods is not seen by a gate until this copy follows. Taking
// the composition out into a shared free function is a product change; R2 T3-0 moved bodies as they stood and left it.
// ---------------------------------------------------------------------------

/// The appearance a fresh session draws `look` with: `WorldGen::appearance_rebased` with no preset, ramp, layer stack
/// or override. That is the tier's look with the SESSION's NPR block (`session_npr`, multi-sun on) **in place of** the
/// look's own, the world's summit scale and settled sea floor, with the flows that keep to the ground, and its two lake switches.
pub(crate) fn session_look(p: &cartalith_engine::WorldParams, ws: &cartalith_engine::WorldState, look: &str) -> TerrainAppearance {
    let mut npr = render::session_npr();
    npr.peak_m = p.peak_m;
    npr.lava_course = true;
    npr.sea_floor = ws.sea_floor_settled;
    TerrainAppearance { npr, lake_balance: p.lake_balance, lake_inflow_fill: p.lake_inflow_fill, ..TerrainAppearance::for_tier(QualityTier::Quality).with_look(look) }
}

/// The lake switches as the live export reads them (`WorldGen::drawn_water_bodies`): the world's own.
pub(crate) fn lake_balance<'a>(p: &cartalith_engine::WorldParams, ws: &'a cartalith_engine::WorldState) -> Option<render::LakeBalanceInputs<'a>> {
    render::LakeBalanceInputs::when(p.lake_balance, p.lake_inflow_fill, Some(&ws.flow_discharge), &ws.temperature)
}

/// The world's water as the live export draws it, by the same function (`water_bodies_at`), with no forced lake: flood,
/// floor, the maar lakes of the volcano table kept, and the water balance.
pub(crate) fn drawn_water(p: &cartalith_engine::WorldParams, ws: &cartalith_engine::WorldState) -> cartalith_civ::WaterBodies {
    let volcanoes = ws.volcanoes.as_deref().map(|v| v.as_slice());
    cartalith_civ::water::water_bodies_at(&ws.field, &ws.rainfall, p.gw, p.gh, ws.sea_level, p.world, None, volcanoes, lake_balance(p, ws))
}

/// RV-3's shaded height under look `a`, as `WorldGen::valley_shade_field` builds it over the drawn network `geom`.
/// `None` for a look that shades the carve and for a world without one, as there.
pub(crate) fn valley_shade(p: &cartalith_engine::WorldParams, ws: &cartalith_engine::WorldState, water: &[u8], geom: &RiverGeometry, a: &TerrainAppearance) -> Option<Vec<f32>> {
    if !a.smooth_valleys {
        return None;
    }
    let carved = ws.river_mask.as_deref()?;
    crate::valley_shade::valley_shade_field(&ws.field, water, carved, ws.river_floor.as_deref(), &geom.runs, p.gw, p.gh, ws.sea_level, p.world, !a.rivers_as_water)
}

/// RIM-7's painted-river source for look `a`, as `WorldGen::river_paint_source` builds it over `geom` and the delta
/// `fans`. `None` for a look that strokes and for a grid past the colour field's budget. The live call rasterizes the
/// detail field under the session's look; a hand-built run carries no detail, so which look is passed changes nothing.
pub(crate) fn paint_source(geom: &RiverGeometry, fans: Option<&RiverGeometry>, a: &TerrainAppearance, gw: usize, gh: usize) -> Option<Arc<PaintSource>> {
    if !crate::river_field::painted(a, gw, gh) {
        return None;
    }
    let colour = Arc::new(crate::river_stroke_core::rasterize_colour_field_with(geom, fans, a, gw, gh));
    let detail = crate::river_stroke_core::rasterize_detail_field(geom, fans, a, gw, gh).map(Arc::new);
    Some(Arc::new(PaintSource::new(geom, fans, gw, gh, a, colour)?.with_detail(detail)))
}

/// RIM-4's delta fans for look `a`, as `WorldGen::delta_fans_for` builds them: the same gate
/// (`river_delta::fans_drawn`), width factor, start share and drawn water. `None` for a look or grid that draws none,
/// and for a network none of whose mouths grows a fan.
pub(crate) fn delta_fans_of(geom: &RiverGeometry, water: &[u8], p: &cartalith_engine::WorldParams, a: &TerrainAppearance) -> Option<Arc<RiverGeometry>> {
    let (gw, gh) = (p.gw, p.gh);
    if !crate::river_delta::fans_drawn(a, false, gw, gh) {
        return None;
    }
    let wet = |x: i64, y: i64| x >= 0 && y >= 0 && (x as usize) < gw && (y as usize) < gh && water[y as usize * gw + x as usize] != 0;
    let start = crate::river_stroke_core::start_share(p.map_width_km as f32);
    let (fans, _) = crate::river_delta::delta_fans(geom, gw, gh, crate::river_stroke_core::river_width_factor(a), start, &wet);
    Some(Arc::new(fans)).filter(|f| !f.runs.is_empty())
}

/// A hand-built run that ends in the sea and grows a delta fan: straight, 40 cells of dry land and 6 of water in one of
/// the four grid directions, the water going on for 16 cells past the shore, all of it 20 cells clear of the map's
/// edge. The first such line in row order for which [`crate::river_delta::delta_fans`] draws a fan. Its point 40 is the
/// mouth. Stream order 4 puts the fan's apex 24 cells above the shore; the discharge is ten times the least a fan
/// needs. The lengths are fixture shape, a labelled judgement.
pub(crate) fn delta_run(water: &[u8], p: &cartalith_engine::WorldParams) -> DrawnRun {
    const DRY: i64 = 40;
    const WET_END: i64 = 56;
    const PTS: usize = 46;
    const EDGE: i64 = 20;
    let (gw, gh) = (p.gw, p.gh);
    let inside = |x: i64, y: i64| x >= EDGE && y >= EDGE && x < gw as i64 - EDGE && y < gh as i64 - EDGE;
    let wet = |x: i64, y: i64| x >= 0 && y >= 0 && (x as usize) < gw && (y as usize) < gh && water[y as usize * gw + x as usize] != 0;
    let start = crate::river_stroke_core::start_share(p.map_width_km as f32);
    let q = 10.0 * crate::river_delta::MIN_DISCHARGE_FRAC * (gw * gh) as f32;
    let run = |x: i64, y: i64, dx: i64, dy: i64| DrawnRun {
        pts: (0..PTS as i64).map(|k| ((x + dx * k) as f32, (y + dy * k) as f32)).collect(),
        widths: vec![2.5; PTS],
        colors: vec![[0.2, 0.4, 0.9, 1.0]; PTS],
        orders: vec![4; PTS],
        discharge: vec![q; PTS],
        pieces: vec![(0, PTS)],
        reach: vec![(None, Some(ShoreReach::default()))],
        ranks: Vec::new(),
        own_order: 4,
        turbidity: Vec::new(),
        detail: Vec::new(),
    };
    (EDGE..gh as i64 - EDGE)
        .flat_map(|y| (EDGE..gw as i64 - EDGE).map(move |x| (x, y)))
        .flat_map(|(x, y)| [(1i64, 0i64), (-1, 0), (0, 1), (0, -1)].into_iter().map(move |d| (x, y, d)))
        .filter(|&(x, y, (dx, dy))| (0..=WET_END).all(|k| inside(x + dx * k, y + dy * k) && wet(x + dx * k, y + dy * k) == (k >= DRY)))
        .find(|&(x, y, (dx, dy))| !crate::river_delta::delta_fans(&RiverGeometry { runs: vec![run(x, y, dx, dy)] }, gw, gh, 1.0, start, &wet).0.runs.is_empty())
        .map(|(x, y, (dx, dy))| run(x, y, dx, dy))
        .expect("no straight run of land into open sea grows a delta on this world")
}

/// The finished grid raster as the screen composes it (`WorldGen::build_color_texture`'s `bytes`, before local
/// contrast): what the deep-zoom tiles measure their local-contrast band from (`SnapshotInputs::grid_rgb`). A copy of
/// that method's context and loop, for a generated world with no pack, paint or save flag.
pub(crate) fn screen_grid(w: &GateWorld, a: &TerrainAppearance, shade: Option<&[f32]>) -> Vec<u8> {
    let (p, ws) = (&w.p, &w.ws);
    let (gw, gh, sea) = (p.gw, p.gh, ws.sea_level);
    let wb = drawn_water(p, ws);
    let render_field: &[f32] = shade.unwrap_or(&ws.field);
    let lith = cartalith_civ::build_lithology(render_field, &ws.age_field, &ws.volcanic_field, &ws.crust_field, &ws.resistance_field, &ws.rainfall, sea);
    let volcanoes = ws.volcanoes.as_deref().map(|v| v.as_slice());
    let index = volcanoes.filter(|_| a.reads_volcanoes()).map(|v| render::volcano_index_for(v, &ws.field, gw, gh, sea, Some(p.map_width_km), a, p.world.then_some(ws.volcanic_field.as_slice())));
    let mut ctx = render::RenderCtx::with_appearance_split(render_field, &ws.field, &ws.temperature, &ws.rainfall, Some(&ws.flow_discharge), gw, gh, sea, p.world, p.climate.lat_n, p.climate.lat_s, a.clone())
        .with_lakes(&wb.classification)
        .with_water_detail(&wb.fill_level, &wb.playa)
        .with_lithology(&lith);
    if let Some(vi) = index.as_ref() {
        ctx = ctx.with_volcanoes(vi);
    }
    ctx = ctx.with_map_scale_forced(p.map_width_km, None, volcanoes);
    let mut bytes = vec![0u8; gw * gh * 3];
    for (i, px) in bytes.chunks_mut(3).enumerate() {
        let (r, g, b) = render::cell_color(&ctx, i % gw, i / gw);
        px.copy_from_slice(&[(r.clamp(0.0, 1.0) * 255.0) as u8, (g.clamp(0.0, 1.0) * 255.0) as u8, (b.clamp(0.0, 1.0) * 255.0) as u8]);
    }
    bytes
}

/// The first lake cell that takes the acid crater tint under look `a`, in row order: where GT-lod looks to read it.
pub(crate) fn tinted_lake_cell(w: &GateWorld, a: &TerrainAppearance) -> Option<(usize, usize)> {
    let (p, ws) = (&w.p, &w.ws);
    let index = render::volcano_index_for(ws.volcanoes.as_deref()?, &ws.field, p.gw, p.gh, ws.sea_level, Some(p.map_width_km), a, None);
    let lakes = drawn_water(p, ws).classification;
    let km = p.map_width_km / p.gw as f64;
    let base = (100.0, 130.0, 160.0);
    (0..p.gw * p.gh)
        .find(|&i| lakes[i] == 2 && render::volcano_look::crater_lake(&index, (i % p.gw) as f64, (i / p.gw) as f64, km, km / 3.0, base, 1.0) != base)
        .map(|i| (i % p.gw, i / p.gw))
}

/// A hand-built drawn river of 61 points along `at` (the fraction of the run, `0..=1`, to grid coordinates), 2.5 cells
/// wide, one blue, ranked as the third order. **Not a traced network**: `river_draws` is a method of `WorldGen`. The
/// width, order and discharge are fixture shape, a labelled judgement.
pub(crate) fn hand_river(at: impl Fn(f32) -> (f32, f32)) -> RiverGeometry {
    let n = 61;
    let pts: Vec<(f32, f32)> = (0..n).map(|k| at(k as f32 / (n - 1) as f32)).collect();
    RiverGeometry {
        runs: vec![DrawnRun {
            pts,
            widths: vec![2.5; n],
            colors: vec![[0.2, 0.4, 0.9, 1.0]; n],
            orders: vec![3; n],
            discharge: vec![10.0; n],
            pieces: vec![(0, n)],
            reach: Vec::new(),
            ranks: Vec::new(),
            own_order: 3,
            turbidity: Vec::new(),
            detail: Vec::new(),
        }],
    }
}

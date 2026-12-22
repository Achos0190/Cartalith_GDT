"""T8-a splitter: cuts `generate_terrain_inner`'s stage bodies out of the base `lib.rs` (4ef9b46b) by line range and writes
the stage modules and the driver as they stand after commit step N (argv[1], 1..8). Bodies are never retyped: the only
edits are the literal substitutions listed at each cut, each asserted to occur exactly as often as stated."""
import os
import re
import sys

STEP = int(sys.argv[1])
ROOT = os.environ.get('SPLIT_ROOT', 'C:/cw/t8/cartalith-native/crates/cartalith-engine/src/')
BASE = open('C:/cw/t8_base_lib.rs', encoding='utf-8', newline='').read().split('\n')


def cut(a, b, dedent=0, subs=(), drop=()):
    """Base lines a..b (1-based, inclusive) less `drop`, dedented, with `subs` = (old, new, count) applied."""
    out = []
    for n in range(a, b + 1):
        if n in drop:
            continue
        l = BASE[n - 1]
        if l.strip():
            assert l.startswith(' ' * dedent), (n, l)
            l = l[dedent:]
        out.append(l)
    t = '\n'.join(out).strip('\n')
    for old, new, c in subs:
        assert t.count(old) == c, (a, b, old, t.count(old), c)
        t = t.replace(old, new)
    return t


GRID = '    let (gw, gh, world) = (p.gw, p.gh, p.world);\n'
GRID2 = '    let (gw, gh) = (p.gw, p.gh);\n'
FN = {}  # module -> list of (step, text)


def fn(module, step, *parts):
    FN.setdefault(module, []).append((step, ''.join(parts)))


# ------------------------------------------------------------------ relief.rs
fn('relief', 1, '''/// **S2, continentality** (`generateContinentalityField`): where the continents lie, `None` on a classic world. ADDS: a
/// root input, positional noise from the seed.
///
/// Reads `world_structure` and the seed; writes the returned field, which only the substrate (S4) reads. Before the
/// substrate because the plates take their crust from it.
pub(crate) fn continentality(p: &WorldParams) -> Option<Vec<f32>> {
''', GRID, cut(4688, 4701), '\n', cut(4706, 4706), '''
    continental_field
}''')

fn('relief', 1, '''/// **S3, the device set and the routing switches**: the GPU devices this generation may use, and [`Routing`], built once
/// so every flow routing below (S16, S18, S19f, S19g, S19h, S20) and the stored world route one tree.
///
/// Reads `use_gpu`, `integrate_drainage`, `rough_routing`, `basin_routing`, the seed and the grid. Writes the returned
/// pair, and records the opened backend for the diagnostics report. Must run before the substrate, the only stage that
/// dispatches to a device.
pub(crate) fn devices_and_routing(p: &WorldParams) -> (Option<cartalith_gpu::GpuDeviceSet>, Routing) {
''', cut(4716, 4783), '''
    (gpu_set, Routing { integrate: p.integrate_drainage, rough, rough_seed, tilt })
}''')

fn('relief', 1, '''/// **S5, the island arcs and the choice of sea solver** (CB-4, CB-4b; owner Ruling KR).
///
/// Reads the causal belt's record (`None` where none was drawn) and the substrate's `field`. Writes nothing but the
/// returned [`SeaSolver`], which S10 and S11 solve with. Before the relief stage, which moves the field the arcs are
/// judged on and drops the record.
pub(crate) fn arc_islands_sea(p: &WorldParams, belt_env: Option<&BeltEnvelope>, field: &[f32]) -> SeaSolver {
''', cut(4799, 4813, subs=[
    ('belt_env\n        .as_ref()\n', 'belt_env\n', 1),
    ('&field, &b.arc', 'field, &b.arc', 1),
    ('belt_env.as_ref().map', 'belt_env.map', 1),
    ('(`solve_sea` below)', '([`SeaSolver::solve`])', 1),
]), '''
    SeaSolver { arc_islands, causal_sea }
}''')

fn('relief', 1, '''/// **S6, orogen relief** (Ruling CU item 1; [`orogen_relief_stage`] does the work): lift, gullies and dissection on the
/// orogen belt, and CB-8's erosion on a causal one. ADDS the relief term; the dissection DERIVES from the surface.
///
/// - Reads: `oro` and `stress` (`compute_height`'s uplift term), `belt_rock`'s zones, `belt_env` (CB-8's envelope, rise
///   and beds), and `sea0`, an estimate of the level S11 settles (`CAUSAL_ORDER_DESIGN.md` §4.5 keeps it, named).
/// - Writes: `field`, and [`OrogenRelief`]. Nothing with `tect.orogen_relief` off (the parity path).
///
/// After the substrate and before volcanism, so the cones stand on the ridged belt. Takes `oro` and `belt_env` by value
/// because it is their last reader and must free both before the volcano fields are allocated. It dissects rock-blind
/// because the resistance field (S7) comes after it; R1.5's C-1 moves S7 up and C-4 lets it read rock.
pub(crate) fn orogen_relief(
    p: &WorldParams,
    oro: Option<Vec<f32>>,
    stress: &StressResult,
    belt_rock: Option<&BeltRockRecord>,
    mut belt_env: Option<BeltEnvelope>,
    field: &mut [f32],
) -> OrogenRelief {
''', GRID, cut(4822, 4884, subs=[
    ('apply_world_structure_sea_level(&field,', 'apply_world_structure_sea_level(field,', 1),
    ('belt_rock.as_ref().filter', 'belt_rock.filter', 1),
    ('.zip(belt_rock.as_ref())', '.zip(belt_rock)', 1),
    ('            &mut field,\n', '            field,\n', 1),
]), '''
    OrogenRelief { orogen_belt, belt_weight, cb7_rock }
}''')

fn('relief', 1, '''/// **S7, the rock-resistance field** (`computeResistance`): how hard each cell is to cut. DERIVES from the crust and its
/// age.
///
/// Reads `base_raw` and `age_field` in a planet window, else `plate_id`, `plates` and `age_field`. Writes the returned
/// field, which S19a, S19d, S19e and S20 read. Its place after the relief stage is an accident of the substrate's
/// extraction: rock comes before relief, and R1.5's C-1 moves it ahead of S6 (an identity today, nothing between reads it).
pub(crate) fn resistance(
    p: &WorldParams,
    window: bool,
    base_raw: &[f32],
    age_field: &[f32],
    plate_id: &[u16],
    plates: &[Plate],
) -> Vec<f32> {
''', GRID2, cut(4885, 4896, subs=[
    ('let mut resistance_field', 'let resistance_field', 1),
    ('(&base_raw, &age_field)', '(base_raw, age_field)', 1),
    ('&plate_id, &plates, &age_field', 'plate_id, plates, age_field', 1),
]), '''
    resistance_field
}''')

fn('relief', 2, '''/// **S8, volcanism** (`stampVolcanoes`, reference HTML lines 3474-3478): places the edifices and stamps them. ADDS.
///
/// - Reads: `stress` (the boundary mask, field and types choose the sites), `plate_id`, `plates`, `volc_count` (S1's), and
///   for the cinder law an estimate of the sea level S11 settles. Draws the volcano stream (`seed ^ 0x5bf03635`), which no
///   other stage may draw.
/// - Writes: `field`, `volcanic_field`, and the returned edifice table with each rift edifice's trend (`None` with the
///   geology model off or no volcano).
///
/// After the relief stage, so the cones stand on the ridged belt; before the craters, the reference's order. Every
/// edifice is stamped here, the young ones too, so the carve and the ice cut cones younger than they are: R1.5's C-5
/// ages the stamps and C-7 lays the young ones down after the ice.
pub(crate) fn volcanism(
    p: &WorldParams,
    volc_count: i32,
    stress: &StressResult,
    plate_id: &[u16],
    plates: &[Plate],
    field: &mut [f32],
    volcanic_field: &mut [f32],
) -> Option<cartalith_terrain::VolcanoTrace> {
''', GRID, cut(4902, 4988, subs=[
    ('apply_world_structure_sea_level(&field,', 'apply_world_structure_sea_level(field,', 1),
    ('                &mut field,\n                &mut volcanic_field,\n', '                field,\n                volcanic_field,\n', 2),
    ('                &plate_id,\n                &plates,\n', '                plate_id,\n                plates,\n', 1),
    ('rift_trend(&plate_id, &plates,', 'rift_trend(plate_id, plates,', 1),
]), '''
    volcano_trace
}''')

fn('relief', 2, '''/// **S9, craters** (`stampCraters`; `DECISIONS.md` §7l for the physical count). ADDS.
///
/// Reads the crater parameters, `planet.g` and `passes.diffuse_d`; draws the two crater streams (`seed ^ 0x9E37_79B1`,
/// `seed ^ 0x27d4eb2f`). Writes `field` and `impact_field`. After the volcanoes, the reference's order (HTML lines
/// 3365-3369). One exposure age serves every crater whatever ground it struck; R1.5's C-6 gives each its own.
pub(crate) fn craters(p: &WorldParams, field: &mut [f32], impact_field: &mut [f32]) {
''', GRID2, cut(4989, 5043, subs=[
    ('        &mut field,\n        &mut impact_field,\n', '        field,\n        impact_field,\n', 1),
]), '''
}''')

fn('relief', 3, '''/// **S10, the ceiling** (H2 of Ruling CU item 1; Ruling DB item 3): saturates the summits smoothly toward the world's top
/// and clamps the field to `[0, top]`. Returns the world's top (exactly 1.0, the reference's clip, without the higher
/// ceiling) and the sea level the higher ceiling has to settle first.
///
/// Reads and writes `field`; reads `sea` to solve that early level on the field as the old top would have left it. After
/// every stamp that can lift ground past the top, and before S11 so the solve reads a bounded field.
pub(crate) fn ceiling(p: &WorldParams, sea: &SeaSolver, field: &mut [f32]) -> (f32, Option<f64>) {
''', cut(5044, 5092, subs=[
    ('solve_sea(&old_top)', 'sea.solve(p, &old_top)', 1),
    ('for v in &mut field {', 'for v in field.iter_mut() {', 2),
]), '''
    (world_top, early_sea)
}''')

fn('relief', 3, '''/// **S11, the sea level** (`applyWorldStructureSeaLevel`): the level every later stage splits land from sea at. Solved here
/// once; nothing may write it again.
///
/// Reads `early_sea` (S10's, under the higher ceiling), else `field` through `sea`, else `sea_level` as configured.
/// Writes nothing but its result. After the ceiling because the solve bins the field's own range.
pub(crate) fn settle_sea_level(p: &WorldParams, sea: &SeaSolver, early_sea: Option<f64>, field: &[f32]) -> f64 {
''', cut(5094, 5110, subs=[('solve_sea(&field)', 'sea.solve(p, field)', 1)]), '''
    sea_level
}''')

fn('relief', 3, '''/// **S12, the land-height remap** (owner Ruling IH; [`level_land`]): moves the land's heights onto Earth's curve. REPLACES
/// the land heights, belts and volcanoes protected. Returns the land it kept, for S24's coast hold.
///
/// - Reads: `sea_level`, `belt_weight` (S6's, by value: this is its last reader), `volcanic_field`, whether a belt was
///   drawn in km, and `causal_sea`: where a causal belt was drawn the substrate levelled the ground already, and this
///   must not level it again.
/// - Writes: `field`. With `hypsometry_earth` off, nothing, and `None`.
///
/// After the sea level, the split it must keep, and before every stage that reads relief. Craters are not protected;
/// R1.5's C-6 adds `impact_field` to the weight.
pub(crate) fn remap_land(
    p: &WorldParams,
    sea_level: f64,
    causal_sea: Option<f64>,
    belt_weight: Option<Vec<f32>>,
    belt_drawn: bool,
    volcanic_field: &[f32],
    field: &mut [f32],
) -> Option<Vec<bool>> {
''', GRID, cut(5112, 5150, subs=[
    ('.zip(&volcanic_field)', '.zip(volcanic_field)', 1),
    ('volcanic_field.clone()', 'volcanic_field.to_vec()', 1),
    ('level_land(p, &mut field,', 'level_land(p, field,', 1),
    ('belt_rock.is_some()', 'belt_drawn', 1),
]), '''
    land_at_remap
}''')

fn('relief', 3, '''/// **S13, the old volcano kinds** (VA-6, Ruling DJ): calderas cut into their cones, and the supervolcano. ADDS.
///
/// - Reads: `sea_level`, `world_top`, `plate_id` and `plates` (the hotspot drift), `base_raw`, the edifice table.
/// - Writes: `field`, `volcanic_field`, the table's caldera rows, and the returned supervolcano site, whose own row S23
///   writes.
///
/// After the sea level and the remap, so no coast moves through the solve; before the geology column and erosion, which
/// act on them as on every edifice. R1.5's C-5 ages both.
#[allow(clippy::too_many_arguments)] // one parameter per field read or written: the stage's declared data flow
pub(crate) fn old_volcano_kinds(
    p: &WorldParams,
    sea_level: f64,
    world_top: f32,
    plate_id: &[u16],
    plates: &[Plate],
    base_raw: &[f32],
    mut volcano_trace: Option<&mut cartalith_terrain::VolcanoTrace>,
    field: &mut [f32],
    volcanic_field: &mut [f32],
) -> Option<cartalith_terrain::volcano_kinds::SuperSite> {
''', GRID2, cut(5152, 5180, subs=[
    ('reprofile_calderas(gw, gh, &mut field,', 'reprofile_calderas(gw, gh, field,', 1),
    ('&field, &base_raw, gw', 'field, base_raw, gw', 1),
    ('stamp_supervolcano(&mut field, &mut volcanic_field,', 'stamp_supervolcano(field, volcanic_field,', 1),
]), '''
    super_site
}''')

# ------------------------------------------------------------------ surface.rs
fn('surface', 4, '''/// **S14, the geology column** (GF-1, `GEOLOGY_FIRST_SCOPE.md` §2.4, §3.1): the rock under every cell, and the volcano
/// table the world keeps (`None` when empty). DERIVES from the relief and the tectonics.
///
/// - Reads: `field`, `sea_level`, `base_raw`, `stress`'s boundaries, `volcanic_field`, `volcano_trace` (by value: this is
///   its last reader), `belt_rock` and `cb7_rock` (the belt's stage 6 and CB-8's cut).
/// - Writes: nothing but its result.
///
/// Here because every input is final and none is a product of erosion or climate. With `geology_processes` off (the app)
/// no later stage updates the column, a stale edge `CAUSAL_ORDER_DESIGN.md` §4.5 keeps.
#[allow(clippy::too_many_arguments)] // one parameter per field read or written: the stage's declared data flow
pub(crate) fn geology_column(
    p: &WorldParams,
    sea_level: f64,
    base_raw: &[f32],
    stress: &StressResult,
    volcanic_field: &[f32],
    mut volcano_trace: Option<cartalith_terrain::VolcanoTrace>,
    belt_rock: Option<&BeltRockRecord>,
    cb7_rock: Option<&Cb7Record>,
    field: &[f32],
) -> (Geology, Option<Arc<Vec<cartalith_terrain::PlacedEdifice>>>) {
''', GRID, cut(5182, 5224, subs=[
    ('let mut geology', 'let geology', 1),
    ('let mut volcanoes', 'let volcanoes', 1),
    ('            field: &field,\n', '            field,\n', 1),
    ('            crust: &base_raw,\n', '            crust: base_raw,\n', 1),
    ('            volcanic_field: &volcanic_field,\n', '            volcanic_field,\n', 1),
    ('belt_rock.as_ref().map', 'belt_rock.map', 1),
    ('cb7_rock.as_ref().map', 'cb7_rock.map', 1),
]), '''
    (geology, volcanoes)
}

/// The gate every rock-reading process after S14 goes through ([`RockContext`]), from the column S14 made. Pure; must
/// never be `on` without a column.
pub(crate) fn rock_context(p: &WorldParams, sea_level: f64, world_top: f32, geology: &Geology) -> RockContext {
''', cut(5225, 5239, subs=[('let rock = RockContext {', 'RockContext {', 1), ('\n    };', '\n    }', 1)]), '''
}''')

fn('surface', 4, '''/// **S15, construction** (GF-11, `GEOLOGY_FIRST_SCOPE.md` §4.14, §4.16): lowers the structural surface through the column.
/// Returns whether it lowered this world, in which case S19a does not run.
///
/// Reads `rock`'s gate and clock, `stress`, `base_raw` and `sea_level`. Writes `field` and the column's `construction`
/// record. Off in the app (`relief_model`, `geology_processes`), and skipped with its reason recorded under World
/// Structure. Before the priming drainage, so the first flow and climate read the constructed surface (§4.16's order).
pub(crate) fn construction(
    p: &WorldParams,
    sea_level: f64,
    rock: &RockContext,
    base_raw: &[f32],
    stress: &StressResult,
    geology: &mut Geology,
    field: &mut [f32],
) -> bool {
''', GRID, cut(5241, 5288, subs=[
    ('if rock_on && p.relief_model', 'if rock.on && p.relief_model', 1),
    ('"ran" => rock_on &&', '"ran" => rock.on &&', 1),
    ('                    &mut field,\n', '                    field,\n', 1),
    ('crust: &base_raw,', 'crust: base_raw,', 1),
]), '''
    constructed
}''')

RV = ('routing_view_with(&field, gw, gh, sea_level, world, integrate, tilt)',
      'routing_view_with(field, gw, gh, sea_level, world, routing.integrate, routing.tilt)', 1)
RAIN = ('Some(&rainfall), true, world, rough.as_ref()', 'Some(rainfall), true, world, routing.rough.as_ref()', 1)
CLIM = [
    ('compute_temperature(gw, gh, &field, None, &climate_params)', 'compute_temperature(gw, gh, field, None, climate_params)', 1),
    ('simulate_weather_with(gw, gh, &field, p.climate.w_iters, 0.0, &weather_params,', 'simulate_weather_with(gw, gh, field, p.climate.w_iters, 0.0, weather_params,', 1),
]
fn('surface', 5, '''/// **S16, the priming drainage**: how much land drains through each cell of the uncarved surface, without rain. DERIVES.
///
/// Reads `field`, `sea_level` and `routing`; writes the returned flow, which only S17's moisture correctors read. Before
/// the first climate because that climate needs a drainage and no rain exists yet.
pub(crate) fn priming_drainage(p: &WorldParams, sea_level: f64, routing: &Routing, field: &[f32]) -> Vec<f32> {
''', GRID, cut(5290, 5308, drop=(5303,), subs=[RV, ('rough.as_ref()', 'routing.rough.as_ref()', 1)]), '''
    flow_area
}''')

fn('surface', 5, '''/// **S17, the priming climate**: `(temperature, rainfall)` on the uncarved surface. DERIVES.
///
/// Reads `field`, `sea_level`, `flow_area` (S16's) and the climate parameters. Writes nothing but its result, which S18
/// to S19g read and S19h replaces. Before the erosion it drives, by design: it stands in for the past climate that cut
/// the valleys (`CAUSAL_ORDER_DESIGN.md` §2.1, §4.5).
pub(crate) fn priming_climate(
    p: &WorldParams,
    sea_level: f64,
    climate_params: &ClimateParams,
    weather_params: &WeatherParams,
    flow_area: &[f32],
    field: &[f32],
) -> (Vec<f32>, Vec<f32>) {
''', GRID, cut(5311, 5363, drop=(5312, 5313), subs=CLIM + [
    ('        &field,\n        &flow_area,\n', '        field,\n        flow_area,\n', 1),
    ('            &field,\n', '            field,\n', 1),
]), '''
    (temperature, rainfall)
}''')

fn('surface', 5, '''/// **S18, the pre-carve discharge** (`computeFlow(true)` before `carveRiverValleys()`): rain-weighted flow on the uncarved
/// surface. With `carve_rivers` on nothing reads it, so it is skipped and returned empty until S19h fills it
/// (`DECISIONS.md` §7f); with it off this is the discharge the world keeps, unless S20 refreshes it.
///
/// Reads `field`, `rainfall`, `sea_level` and `routing`; `force_precarve_flow` is the test hatch
/// `generate_terrain_inner` documents. The carve block must never read its result.
pub(crate) fn precarve_discharge(
    p: &WorldParams,
    force_precarve_flow: bool,
    sea_level: f64,
    routing: &Routing,
    rainfall: &[f32],
    field: &[f32],
) -> Vec<f32> {
''', GRID, cut(5365, 5391, subs=[('let mut flow_discharge', 'let flow_discharge', 1), RV, RAIN]), '''
    flow_discharge
}''')

# ------------------------------------------------------------------ carve.rs
fn('carve', 6, '''/// **S19, the carve block** (`carveRiverValleys`, reference HTML lines 8761-8789): light erosion on the first rain, the
/// river network traced and carved, then the climate again on the carved land. Called only with `carve_rivers` (on at both
/// boundaries).
///
/// Reads `s`; rewrites `st` through the stages it calls, whose signatures say which fields. Their order is
/// `GEOLOGY_FIRST_SCOPE.md` §3.1's. The app's ice (S20), the drainage repairs (S21, S22), the late volcano kinds (S23)
/// and the coast hold (S24) all move the field after this block has carved its rivers and recorded `river_floor`; R1.5's
/// C-2 puts the trace and the carve behind them.
pub(crate) fn carve_block(p: &WorldParams, s: &Settled<'_>, st: &mut GenState) {
''', cut(5415, 5419, 4), '''
    // The surface before the block: the rebound's reference (S19a) and what S19d measures the cut from.
    let pre = st.field.clone();
    light_erosion(p, s.sea_level, &s.rock, s.constructed, s.stress_field, &st.resistance_field, &st.rainfall, &pre, &mut st.geology, &mut st.field);
    threshold_hillslope(p, s.sea_level, &s.rock, &mut st.geology, &mut st.field);
    karst(p, s.sea_level, &s.rock, &st.rainfall, &mut st.geology, &mut st.field);
    dynamic_lithology(p, &pre, &st.field, &mut st.resistance_field);
    rock_glacial(p, s.sea_level, &s.rock, &st.temperature, &mut st.geology, &mut st.resistance_field, &mut st.field);
    coastal(p, s.sea_level, s.routing, &s.rock, &st.rainfall, &mut st.geology, &mut st.field);
''', cut(5523, 5530, 4), '''
    let traced = river_trace(p, s.sea_level, s.routing, &s.rock, &st.rainfall, &st.geology, &st.field);
    let river = river_carve(p, s.sea_level, &s.rock, traced, &mut st.geology, &mut st.field);
''', cut(5665, 5673, 4), '''
    postcarve_refresh(
        p,
        s.sea_level,
        s.routing,
        s.climate_params,
        s.weather_params,
        &st.field,
        &mut st.temperature,
        &mut st.rainfall,
        &mut st.flow_discharge,
    );
    st.river = Some(river);
}''')

fn('carve', 6, '''/// **S19a, the light erosion** (stream power, then isostatic rebound): natural valley networks. DERIVES.
///
/// - Reads: `rainfall` (S17's), `resistance_field` (S7's), `stress_field` (the uplift source), `pre` (the rebound's
///   reference), `rock`.
/// - Writes: `field`, and the column when the rock processes are on.
///
/// Skipped where S15 `constructed` the surface (Ruling BY).
#[allow(clippy::too_many_arguments)] // one parameter per field read or written: the stage's declared data flow
fn light_erosion(
    p: &WorldParams,
    sea_level: f64,
    rock: &RockContext,
    constructed: bool,
    stress_field: &[f32],
    resistance_field: &[f32],
    rainfall: &[f32],
    pre: &[f32],
    geology: &mut Geology,
    field: &mut [f32],
) {
''', GRID, cut(5420, 5450, 4, drop=(5424,), subs=[
    ('rock.stream_power(&mut geology, &mut field, &stress.stress_field, &resistance_field, &rainfall,',
     'rock.stream_power(geology, field, stress_field, resistance_field, rainfall,', 1),
    ('rock.rebound(&mut geology, &mut field, &pre,', 'rock.rebound(geology, field, pre,', 1),
]), '''
}''')
fn('carve', 6, '''/// **S19b, the threshold hillslope** (GF-3, `GEOLOGY_FIRST_SCOPE.md` §4.3): slopes over their rock's angle shed talus.
/// Reads the column; writes `field` and the column. Nothing with the rock processes off (the app).
fn threshold_hillslope(p: &WorldParams, sea_level: f64, rock: &RockContext, geology: &mut Geology, field: &mut [f32]) {
''', GRID, cut(5451, 5457, 4, subs=[('&mut geology, &mut field,', 'geology, field,', 1)]), '''
}''')
fn('carve', 6, '''/// **S19c, karst** (GF-5, `GEOLOGY_FIRST_SCOPE.md` §4.6): dissolution on exposed soluble rock. Reads `rainfall` (S17's) and
/// the column; writes `field` and the column. Nothing with `geology_karst` off.
fn karst(p: &WorldParams, sea_level: f64, rock: &RockContext, rainfall: &[f32], geology: &mut Geology, field: &mut [f32]) {
''', cut(5458, 5463, 4, subs=[('&mut geology, &mut field, &rainfall,', 'geology, field, rainfall,', 1)]), '''
}''')
fn('carve', 6, '''/// **S19d, dynamic lithology** (`recomputeResistanceAfterErosion`): the cut since `pre` exposes other rock. Reads `pre` and
/// `field`; writes `resistance_field`. Nothing with `tect.dynamic_lithology` off (both boundaries).
fn dynamic_lithology(p: &WorldParams, pre: &[f32], field: &[f32], resistance_field: &mut [f32]) {
''', cut(5464, 5470, 4, subs=[('(&mut resistance_field, &pre, &field, 6.0)', '(resistance_field, pre, field, 6.0)', 1)]), '''
}''')
fn('carve', 6, '''/// **S19e, ice ahead of the trace** (GF-4, Ruling CH), only with the rock processes on; every other world's ice is S20's.
/// Reads `temperature` (S17's, the only one yet); writes `field`, `resistance_field` and the column.
fn rock_glacial(
    p: &WorldParams,
    sea_level: f64,
    rock: &RockContext,
    temperature: &[f32],
    geology: &mut Geology,
    resistance_field: &mut [f32],
    field: &mut Vec<f32>,
) {
''', GRID, cut(5471, 5483, 4, subs=[
    ('rock.glacial(&mut geology, &mut resistance_field, &mut field, &temperature,', 'rock.glacial(geology, resistance_field, field, temperature,', 1),
]), '''
}''')
fn('carve', 6, '''/// **S19f, the coastal pass ahead of the trace** (GF-4, `GEOLOGY_FIRST_SCOPE.md` §4.5), with `passes.coastal`; a world
/// without a carve runs it in S20. Reads `rainfall` through its own flow over `routing`; writes `field` and the column.
fn coastal(
    p: &WorldParams,
    sea_level: f64,
    routing: &Routing,
    rock: &RockContext,
    rainfall: &[f32],
    geology: &mut Geology,
    field: &mut [f32],
) {
''', GRID, cut(5484, 5522, 4, subs=[
    RV, RAIN,
    ('            &mut geology,\n            &mut field,\n', '            geology,\n            field,\n', 1),
]), '''
}''')
fn('carve', 6, '''/// What [`river_trace`] hands [`river_carve`]: the network on the uncarved surface, and what the carve cuts it with.
struct TracedRivers {
    /// The channel network, its `slope` released and its drawn `intensity` stamped.
    ch: ChannelResult,
    /// Strahler order per cell.
    order: Vec<i16>,
    /// Each run as a polyline, in cells.
    polys: Vec<Vec<(f64, f64)>>,
    /// Each run's carve half-width, in cells.
    half_ws: Vec<f64>,
    /// The depression-filled routing surface, whose filled hollows the carve leaves standing as lakes; `None` without
    /// integrated drainage, where nothing is filled.
    lake_surface: Option<Vec<f32>>,
}

/// **S19g, first half: the river trace**: flow, the channel network, orders, polylines and widths. DERIVES.
///
/// Reads `field`, `rainfall` (S17's), the column (karst runoff, carve widths) and `routing`. Writes nothing but its
/// result. After every erosion of the block, so the network describes the surface it is cut into. The field writers after
/// the block leave the channels and orders stale, which R1.5's C-2 ends. [`river_carve`] prints S19g's trace line.
fn river_trace(
    p: &WorldParams,
    sea_level: f64,
    routing: &Routing,
    rock: &RockContext,
    rainfall: &[f32],
    geology: &Geology,
    field: &[f32],
) -> TracedRivers {
''', GRID, cut(5531, 5641, 4, drop=(5621, 5622), subs=[
    RV,
    ('&geology, &field, &rainfall, sea_level', 'geology, field, rainfall, sea_level', 1),
    ('Some(&runoff), true, world, rough.as_ref()', 'Some(&runoff), true, world, routing.rough.as_ref()', 1),
    ('        &field,\n        &route,', '        field,\n        &route,', 1),
    ('        integrate,\n', '        routing.integrate,\n', 1),
    ('        rough.as_ref(),\n    );', '        routing.rough.as_ref(),\n    );', 1),
    ('        &field,\n        &flow_for_network,\n        &ch.chan', '        field,\n        &flow_for_network,\n        &ch.chan', 1),
    ('p.geology_carve, &geology, &field,', 'p.geology_carve, geology, field,', 1),
]), '''
    TracedRivers { ch, order, polys, half_ws, lake_surface }
}''')
fn('carve', 6, '''/// **S19g, second half: the river carve** (Ruling BD, RV-1; `carve_channel_network`): cuts the traced network into the
/// surface. DERIVES.
///
/// Consumes the trace. Writes `field`, the column's regolith when the rock processes are on, and the returned
/// [`RiverNetwork`]. Its `river_floor` is the carved height **here**; S20 to S24 can move those cells after it (R1.5's
/// C-2 and invariant I-2 of `CAUSAL_ORDER_DESIGN.md` §4.4).
fn river_carve(
    p: &WorldParams,
    sea_level: f64,
    rock: &RockContext,
    traced: TracedRivers,
    geology: &mut Geology,
    field: &mut [f32],
) -> RiverNetwork {
''', GRID, '''    let TracedRivers { ch, order, polys, half_ws, lake_surface } = traced;
''', cut(5621, 5622, 4), '\n', cut(5642, 5663, 4, subs=[
    ('rock.on.then(|| field.clone())', 'rock.on.then(|| field.to_vec())', 1),
    ('carve_channel_network(&mut field,', 'carve_channel_network(field,', 1),
    ('rock.strip(&mut geology, pre_carve.as_deref(), &field)', 'rock.strip(geology, pre_carve.as_deref(), field)', 1),
]), '''
    RiverNetwork { channels: ch, stream_order: order, river_mask: rmask, river_floor: rfloor }
}''')
fn('carve', 6, '''/// **S19h, the refresh after the carve** (`computeFlow(true); refreshClimate();`): discharge, temperature and rain on the
/// carved land. REPLACES all three.
///
/// Reads the carved `field` and the **priming** `rainfall`, which weights the discharge before the new rain is simulated:
/// the reference's order, and the opposite of [`crate::refresh_climate`]'s, which simulates first. The two are not duplicates and
/// must never be merged. R1.5's C-2 moves this ahead of the ice and adds a closing refresh after the last field writer.
#[allow(clippy::too_many_arguments)] // one parameter per field read or written: the stage's declared data flow
fn postcarve_refresh(
    p: &WorldParams,
    sea_level: f64,
    routing: &Routing,
    climate_params: &ClimateParams,
    weather_params: &WeatherParams,
    field: &[f32],
    temperature: &mut Vec<f32>,
    rainfall: &mut Vec<f32>,
    flow_discharge: &mut Vec<f32>,
) {
''', GRID, cut(5674, 5718, 4, drop=(5717,), subs=[
    RV, RAIN,
    ('    flow_discharge = {', '    *flow_discharge = {', 1),
    ('    temperature = compute', '    *temperature = compute', 1),
    ('    rainfall = simulate', '    *rainfall = simulate', 1),
] + CLIM + [
    ('        &field,\n        &flow_discharge,\n        &mut rainfall,\n', '        field,\n        flow_discharge,\n        rainfall,\n', 1),
    ('            &field,\n            &mut temperature,\n            &mut rainfall,\n', '            field,\n            temperature,\n            rainfall,\n', 1),
]), '''
}''')

# ------------------------------------------------------------------ passes.rs
STATE = [('=> field,', '=> st.field,', 1), ('=> geology.column()', '=> st.geology.column()', 5), ('", geology.column()', '", st.geology.column()', 1)]
fn('passes', 7, '''/// **S20, the generation-time erosion passes** (`ErosionPassParams`), in their fixed order: velocity, glacial, coastal,
/// hillslope, evolve cycles, sediment fill, tidal flats, `erodeFinish`'s clamp, a climate refresh. The app runs the ice
/// only; with every toggle off (the parity default) nothing here runs.
///
/// Reads `s`; rewrites `st` through the passes it calls. The ice reads S19h's `temperature`. The rivers are not traced
/// again after it, so `st.river` goes stale here; R1.5's C-2 runs the passes before the trace.
pub(crate) fn erosion_passes(p: &WorldParams, s: &Settled<'_>, st: &mut GenState) {
''', GRID, cut(5735, 5736), '''
        if q.velocity {
            velocity_pass(p, s.sea_level, &st.rainfall, &mut st.field);
        }
''', cut(5760, 5796, subs=[
    ('rock.on && p.carve', 's.rock.on && p.carve', 1),
    ('rock.glacial(&mut geology, &mut resistance_field, &mut field, &temperature, gw, gh, sea_level,',
     's.rock.glacial(&mut st.geology, &mut st.resistance_field, &mut st.field, &st.temperature, gw, gh, s.sea_level,', 1),
    ('            rock.coastal(\n                &mut geology,\n                &mut field,\n                &flow_discharge,\n                gw,\n                gh,\n                sea_level,',
     '            s.rock.coastal(\n                &mut st.geology,\n                &mut st.field,\n                &st.flow_discharge,\n                gw,\n                gh,\n                s.sea_level,', 1),
    ('passes: rock.clock', 'passes: s.rock.clock', 1),
    ('hillslope_diffuse_to(&mut field,', 'hillslope_diffuse_to(&mut st.field,', 1),
    ('world, world_top);', 'world, s.world_top);', 1),
]), '''
        evolve_cycles(
            p,
            s.sea_level,
            &s.rock,
            s.climate_params,
            s.weather_params,
            s.stress_field,
            &mut st.geology,
            &mut st.field,
            &mut st.resistance_field,
            &mut st.temperature,
            &mut st.rainfall,
            &mut st.flow_discharge,
        );
        if q.sediment_fill {
            sediment_fill(
                p,
                s.sea_level,
                s.routing,
                &s.rock,
                s.stress_field,
                &st.resistance_field,
                &st.rainfall,
                &mut st.geology,
                &mut st.field,
                &mut st.flow_discharge,
            );
        }
        if q.tidal_flats {
            tidal_flats(p, s.sea_level, &mut st.field);
        }
        erode_finish_clamp(s.world_top, &mut st.field);

''', cut(5915, 5930, subs=[(
    '            sea_level,\n            &field,\n            &climate_params,\n            &weather_params,\n            &mut temperature,\n            &mut rainfall,\n            &mut flow_discharge,\n',
    '            s.sea_level,\n            &st.field,\n            s.climate_params,\n            s.weather_params,\n            &mut st.temperature,\n            &mut st.rainfall,\n            &mut st.flow_discharge,\n', 1)]),
   '\n', cut(5931, 5931, subs=STATE + [
       ('=> resistance_field,', '=> st.resistance_field,', 1), ('=> temperature,', '=> st.temperature,', 1),
       ('=> rainfall,', '=> st.rainfall,', 1), ('=> flow_discharge,', '=> st.flow_discharge,', 1)]), '''
}''')
fn('passes', 7, '''/// The velocity-erosion pass (`passes.velocity`; reference HTML line 3995): a shallow-water simulation. Reads `rainfall`;
/// writes `field`.
fn velocity_pass(p: &WorldParams, sea_level: f64, rainfall: &[f32], field: &mut [f32]) {
''', GRID2, '''    let q = &p.passes;
''', cut(5738, 5758, 8, subs=[('velocity_erode_kernel(&mut field, Some(&rainfall),', 'velocity_erode_kernel(field, Some(rainfall),', 1)]), '''
}''')
fn('passes', 7, '''/// `evolveCoupled(cycles)` (`passes.evolve_cycles`; reference HTML lines 4270-4279): stream power, rebound, the resistance
/// update and a climate refresh per cycle, so each cycle's rain follows the last one's relief. Writes everything it takes
/// by `&mut`. Nothing at 0 cycles (both boundaries).
#[allow(clippy::too_many_arguments)] // one parameter per field read or written: the stage's declared data flow
fn evolve_cycles(
    p: &WorldParams,
    sea_level: f64,
    rock: &RockContext,
    climate_params: &ClimateParams,
    weather_params: &WeatherParams,
    stress_field: &[f32],
    geology: &mut Geology,
    field: &mut [f32],
    resistance_field: &mut [f32],
    temperature: &mut Vec<f32>,
    rainfall: &mut Vec<f32>,
    flow_discharge: &mut Vec<f32>,
) {
''', GRID, '''    let q = &p.passes;
''', cut(5797, 5831, 4, subs=[
    ('let pre = field.clone();', 'let pre = field.to_vec();', 1),
    ('rock.stream_power(&mut geology, &mut field, &stress.stress_field, &resistance_field, &rainfall,',
     'rock.stream_power(geology, field, stress_field, resistance_field, rainfall,', 1),
    ('rock.rebound(&mut geology, &mut field,', 'rock.rebound(geology, field,', 1),
    ('(&mut resistance_field, &pre, &field, 6.0)', '(resistance_field, &pre, field, 6.0)', 1),
    ('            &field,\n            &climate_params,\n            &weather_params,\n            &mut temperature,\n            &mut rainfall,\n            &mut flow_discharge,\n',
     '            field,\n            climate_params,\n            weather_params,\n            temperature,\n            rainfall,\n            flow_discharge,\n', 1),
]), '''
}''')
fn('passes', 7, '''/// `depositSediment()` (`passes.sediment_fill`; reference HTML lines 4310-4320): erodes, then routes what was cut to where
/// the flow drops it. Reads `rainfall`, `resistance_field`, `stress_field`; writes `field`, the column and
/// `flow_discharge` (the carved surface's, which [`erosion_passes`]' closing refresh replaces).
#[allow(clippy::too_many_arguments)] // one parameter per field read or written: the stage's declared data flow
fn sediment_fill(
    p: &WorldParams,
    sea_level: f64,
    routing: &Routing,
    rock: &RockContext,
    stress_field: &[f32],
    resistance_field: &[f32],
    rainfall: &[f32],
    geology: &mut Geology,
    field: &mut [f32],
    flow_discharge: &mut Vec<f32>,
) {
''', GRID, '''    let q = &p.passes;
''', cut(5834, 5862, 8, subs=[
    ('let pre = field.clone();', 'let pre = field.to_vec();', 1),
    ('rock.stream_power(&mut geology, &mut field, &stress.stress_field, &resistance_field, &rainfall,',
     'rock.stream_power(geology, field, stress_field, resistance_field, rainfall,', 1),
    ('    flow_discharge = compute_flow_routed_with(gw, gh, &field, Some(&rainfall), true, world, sea_level, integrate, rough.as_ref(), tilt);',
     '    *flow_discharge =\n        compute_flow_routed_with(gw, gh, field, Some(rainfall), true, world, sea_level, routing.integrate, routing.rough.as_ref(), routing.tilt);', 1),
    ('rock.on.then(|| field.clone())', 'rock.on.then(|| field.to_vec())', 1),
    ('route_sediment(&mut field, &flow_discharge,', 'route_sediment(field, flow_discharge,', 1),
    ('rock.deposit(&mut geology, pre_route.as_deref(), &field)', 'rock.deposit(geology, pre_route.as_deref(), field)', 1),
]), '''
}''')
fn('passes', 7, '''/// `applyTidalSedimentation()` (`passes.tidal_flats`; reference HTML lines 4324-4334): mudflats. Reads and writes `field`.
///
''', re.sub(r'(?m)^//', '///', cut(5865, 5874, 8)), '''
fn tidal_flats(p: &WorldParams, sea_level: f64, field: &mut [f32]) {
''', GRID2, '''    let q = &p.passes;
''', cut(5876, 5884, 8, subs=[
    ('        &field,\n', '        field,\n', 1),
    ('apply_tidal_sedimentation(&mut field,', 'apply_tidal_sedimentation(field,', 1),
]), '''
}''')
fn('passes', 7, re.sub(r'(?m)^//', '///', cut(5886, 5905, 8)), '''
#[allow(clippy::manual_clamp)]
fn erode_finish_clamp(world_top: f32, field: &mut [f32]) {
''', cut(5907, 5913, 4), '''
}''')

# ------------------------------------------------------------------ late.rs
fn('late', 8, '''/// **S21, the edifice pit fill** (owner Ruling CO): fills the closed hollows on volcano flanks. DERIVES.
///
/// Reads `volcanic_field`; writes `field`. After every stage that can cut them again, which is why it is this late; flow,
/// rivers and climate are not recomputed after it. R1.5's C-2 moves it before the trace.
pub(crate) fn edifice_pit_fill(p: &WorldParams, volcanic_field: &[f32], field: &mut [f32]) {
''', GRID2, cut(5933, 5944, subs=[('(gw, gh, &mut field, &volcanic_field)', '(gw, gh, field, volcanic_field)', 1)]), '''
}''')
fn('late', 8, '''/// **S22, the late breach of the orogen belt** (Ruling CU item 1; CB-0, CB-4): drains the closed hollows the relief and the
/// stages after it left there. DERIVES.
///
/// - Reads: `orogen_belt` (S6's cells, by value: this is their last reader; `None` without the relief stage, and nothing
///   runs), `volcanic_field`, `sea_level`, and `causal_sea` for whether a causal belt was drawn.
/// - Writes: `field` (notched sills, filled hollows below the sea). Must never touch the open sea.
///
/// After the carve, so it can move a river cell; R1.5's C-2 moves it before the trace. Its flood reads the world seam as a
/// map edge (F-05, Ruling LC item 18: fixed after C-2).
pub(crate) fn late_belt_breach(
    p: &WorldParams,
    sea_level: f64,
    causal_sea: Option<f64>,
    orogen_belt: Option<Vec<u8>>,
    volcanic_field: &[f32],
    field: &mut [f32],
) {
''', GRID2, cut(5945, 6019, subs=[
    ('flank_mask_from_volcanic_field(&volcanic_field,', 'flank_mask_from_volcanic_field(volcanic_field,', 1),
    ('breach_belt_pits(gw, gh, &mut field,', 'breach_belt_pits(gw, gh, field,', 1),
]), '''
}''')
fn('late', 8, '''/// **S23, the late volcano rows and field steps**, in their order: the supervolcano's row (Ruling DJ item 3), domes and maars
/// (VA-6), the flood basalt's row (Ruling DJ item 4), dry active craters (Ruling CX item 6), lava benches (Ruling DB
/// item 2). ADDS.
///
/// - Reads: `super_site` (S13's), `base_raw`, `rainfall`, `chan` (the river cells, `None` without a carve), `sea_level`,
///   `world_top`.
/// - Writes: `volcanoes` (rows) and `field` (domes, maars, craters, benches).
///
/// Late so the young forms stand uncut and off the rivers; the climate and the discharge do not see them. R1.5's C-2 moves
/// all but the flood basalt's row before the trace.
#[allow(clippy::too_many_arguments)] // one parameter per field read or written: the stage's declared data flow
pub(crate) fn late_volcano_rows(
    p: &WorldParams,
    sea_level: f64,
    world_top: f32,
    super_site: Option<&cartalith_terrain::volcano_kinds::SuperSite>,
    base_raw: &[f32],
    rainfall: &[f32],
    chan: Option<&[u8]>,
    volcanoes: &mut Option<Arc<Vec<cartalith_terrain::PlacedEdifice>>>,
    field: &mut [f32],
) {
''', GRID, cut(6020, 6070, drop=(6037,), subs=[
    ('(super_site.as_ref(), volcanoes', '(super_site, volcanoes', 1),
    ('Arc::make_mut(v), &mut field, gw, gh, sea_level, &rainfall, chan', 'Arc::make_mut(v), field, gw, gh, sea_level, rainfall, chan', 1),
    ('flood_basalt_row(v, &field, &base_raw,', 'flood_basalt_row(v, field, base_raw,', 1),
    ('dry_active_craters(gw, gh, world, &mut field,', 'dry_active_craters(gw, gh, world, field,', 1),
    ('lava_benches(v, &mut field,', 'lava_benches(v, field,', 1),
]), '''
}''')
fn('late', 8, '''/// **S24, the coast hold** (Ruling IH): land the remap kept that has since sunk to the sea is set one metre above it. ADDS.
///
/// Reads `sea_level` and `land_at_remap` (S12's, by value: this is its last reader; `None` without the remap, and nothing
/// runs). Writes `field`. The last field writer, so it holds the coast against every stage above; it can lift a carved
/// river cell, which R1.5's C-2 ends by carving last (C-3 counts them).
pub(crate) fn coast_hold(p: &WorldParams, sea_level: f64, land_at_remap: Option<Vec<bool>>, field: &mut [f32]) {
''', cut(6086, 6097), '''
}''')

# ------------------------------------------------------------------ the driver
# (first line, last line, step, text): from `step` on, `text` replaces the base lines.
P = [
    (4688, 4701, 1, '    let continental_field = relief::continentality(p);'),
    (4706, 4706, 1, ''),
    (4715, 4783, 1, '\n    let (gpu_set, routing) = relief::devices_and_routing(p);'),
    (4799, 4821, 1, '    let sea = relief::arc_islands_sea(p, belt_env.as_ref(), &field);'),
    (4822, 4884, 1, '    let OrogenRelief { orogen_belt, belt_weight, cb7_rock } = relief::orogen_relief(p, oro, &stress, belt_rock.as_ref(), belt_env, &mut field);'),
    (4885, 4896, 1, '    let mut resistance_field = relief::resistance(p, window, &base_raw, &age_field, &plate_id, &plates);'),
    (4902, 4988, 2, '    let mut volcano_trace = relief::volcanism(p, volc_count, &stress, &plate_id, &plates, &mut field, &mut volcanic_field);'),
    (4989, 5043, 2, '    relief::craters(p, &mut field, &mut impact_field);'),
    (5044, 5092, 3, '    let (world_top, early_sea) = relief::ceiling(p, &sea, &mut field);'),
    (5093, 5110, 3, '    let sea_level = relief::settle_sea_level(p, &sea, early_sea, &field);'),
    (5111, 5150, 3, '    let land_at_remap = relief::remap_land(p, sea_level, sea.causal_sea, belt_weight, belt_rock.is_some(), &volcanic_field, &mut field);'),
    (5151, 5180, 3, '''    let super_site =
        relief::old_volcano_kinds(p, sea_level, world_top, &plate_id, &plates, &base_raw, volcano_trace.as_mut(), &mut field, &mut volcanic_field);'''),
    (5181, 5224, 4, '''    let (mut geology, mut volcanoes) =
        surface::geology_column(p, sea_level, &base_raw, &stress, &volcanic_field, volcano_trace, belt_rock.as_ref(), cb7_rock.as_ref(), &field);'''),
    (5225, 5239, 4, '    let rock = surface::rock_context(p, sea_level, world_top, &geology);'),
    (5240, 5288, 4, '    let constructed = surface::construction(p, sea_level, &rock, &base_raw, &stress, &mut geology, &mut field);'),
    (5289, 5308, 5, '\n    let flow_area = surface::priming_drainage(p, sea_level, &routing, &field);'),
    (5309, 5363, 5, '''    let climate_params = climate_params_for(p, sea_level);
    let weather_params = weather_params_for(p, sea_level);
    let (mut temperature, mut rainfall) = surface::priming_climate(p, sea_level, &climate_params, &weather_params, &flow_area, &field);'''),
    (5364, 5391, 5, '    let mut flow_discharge = surface::precarve_discharge(p, force_precarve_flow, sea_level, &routing, &rainfall, &field);'),
    (5408, 5723, 6, '''    let mut st = GenState { field, resistance_field, geology, temperature, rainfall, flow_discharge, river: None };
    let settled = Settled {
        sea_level,
        world_top,
        rock,
        constructed,
        routing: &routing,
        climate_params: &climate_params,
        weather_params: &weather_params,
        stress_field: &stress.stress_field,
    };
    if p.carve_rivers {
        carve::carve_block(p, &settled, &mut st);
    }'''),
    (5725, 5725, 7, cut(5725, 5725, subs=STATE)),
    (5727, 5931, 7, '    passes::erosion_passes(p, &settled, &mut st);'),
]
UNPACK = '''    let GenState { %sfield, %sresistance_field, %sgeology, %stemperature, %srainfall, %sflow_discharge, river } = st;
    let (channels, stream_order, river_mask, river_floor) = match river {
        Some(r) => (Some(r.channels), Some(r.stream_order), Some(r.river_mask), Some(r.river_floor)),
        None => (None, None, None, None),
    };'''
GLUE = [  # (after base line, text, first step, last step): lines only an intermediate commit needs
    (4783, '    let Routing { integrate, rough, rough_seed, tilt } = routing;', 1, 4),
    (4821, '    let causal_sea = sea.causal_sea;', 1, 7),
    (4821, '    let solve_sea = |f: &[f32]| sea.solve(p, f);', 1, 2),
    (5391, '    let Routing { integrate, rough, rough_seed, tilt } = &routing;\n    let (integrate, rough_seed, tilt) = (*integrate, *rough_seed, *tilt);', 5, 6),
    (5723, UNPACK % (('mut ',) * 6) + '\n    let rock = settled.rock;', 6, 6),
    (5931, UNPACK % (('mut ',) + ('',) * 5) + '\n    let Routing { integrate, rough_seed, tilt, .. } = routing;', 7, 7),
]


def driver():
    a = b = 4654
    while BASE[b - 1] != '}':
        b += 1
    active = {x[0]: x for x in P if x[2] <= STEP}
    glue = {}
    for after, text, lo, hi in GLUE:
        if lo <= STEP <= hi:
            glue.setdefault(after, []).extend(text.split('\n'))
    out, n = [], a
    while n <= b:
        lo, hi, text = n, n, BASE[n - 1]
        if n in active:
            lo, hi, _, text = active[n]
        if not (n in active and not text):
            out += text.split('\n')
        for g in range(lo, hi + 1):
            out += glue.get(g, [])
        n = hi + 1
    return '\n'.join(out), a, b


text, a, b = driver()
if STEP == 8:
    text = open('C:/cw/t8s/driver_final.rs', encoding='utf-8').read().rstrip('\n')


def put(path, t):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    open(path, 'w', encoding='utf-8', newline='').write(t.replace('\n', '\r\n'))


def staged(t):
    """Keeps a line ending in ` //@N` (marker removed) from step N on, and ` //@A-B` only in steps A to B."""
    keep = []
    for l in t.split('\n'):
        m = re.match(r'(.*?) ?//@(\d)(?:-(\d))?$', l)
        if not m:
            keep.append(l)
        elif int(m.group(2)) <= STEP <= int(m.group(3) or 8):
            keep.append(m.group(1))
    return '\n'.join(keep)


HEAD = {k: staged(open(f'C:/cw/t8s/head_{k}.rs', encoding='utf-8').read()) for k in ['mod', 'relief', 'surface', 'carve', 'passes', 'late']}
lib = '\n'.join(BASE[:a - 1]) + '\n' + text + '\n' + '\n'.join(BASE[b:])
for old, new, count, first in eval(open('C:/cw/t8s/lib_edits.py', encoding='utf-8').read()):
    if STEP >= first:
        assert lib.count(old) == count, (old, lib.count(old))
        lib = lib.replace(old, new)
put(ROOT + 'lib.rs', lib)
for m, first in {'relief': 1, 'surface': 4, 'carve': 6, 'passes': 7, 'late': 8}.items():
    if STEP >= first:
        put(ROOT + f'stages/{m}.rs', HEAD[m].rstrip('\n') + '\n\n' + '\n\n'.join(t for s, t in FN[m] if s <= STEP) + '\n')
put(ROOT + 'stages/mod.rs', HEAD['mod'])

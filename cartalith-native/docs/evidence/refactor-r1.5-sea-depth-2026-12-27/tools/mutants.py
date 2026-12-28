"""This lane's mutants, one per rule, constant and wire. Each is an exact replacement that must be found once; the test named beside it must go red (a build error does not count);
the files are put back in `finally` and compared. Mutants with the same batch number are built together, never two in one batch that the same test guards: a build of the shell takes minutes.
The mutants of the height limit, the crater rule and the other styles stand in the volcano lane's list (`refactor-r1.5-c11-2026-12-27/tools/mutants.py`); the lava ones are here again, as that code changed.
Usage: python -I mutants.py <workspace> <log> [batch ...]   (CARGO_TARGET_DIR set; no other cargo run on this tree)"""
import subprocess, sys
root, log, only = sys.argv[1], sys.argv[2], sys.argv[3:]
T, E, G = 'crates/cartalith-terrain/', 'crates/cartalith-engine/', 'crates/cartalith-godot/'
SF, LA, RL, GO, RE, SB, VL, XR = T + 'src/sea_floor.rs', T + 'src/lava_flows.rs', E + 'src/stages/relief.rs', G + 'src/lib.rs', G + 'src/render.rs', G + 'src/sample_bridge.rs', G + 'src/volcano_look.rs', G + 'src/export_raster.rs'
TER, ENG, APP, REN = ('cartalith-terrain', '--lib'), ('cartalith-engine', '--test', 'engine_it'), ('cartalith-godot', '--lib'), ('cartalith-godot', '--test', 'render_it')
FIT, COAST, KEEP, UNITS = 'a_floor_too_deep_comes_to_earths_mean_and_deepest', 'the_coast_the_land_and_the_order_stand', 'a_floor_inside_earths_keeps_every_bit', 'a_depth_in_units_keeps_its_metres'
RIDGE, GROUND, UPHILL = 'a_flow_sees_a_ridge_on_its_way', 'a_flow_keeps_to_the_ground_and_to_its_length', 'a_flow_that_sets_out_uphill_turns_back'
DEEP, RISE, OWN = 'a_worlds_sea_is_as_deep_as_earths_and_its_coast_stands', 'volcanoes_rise_from_the_settled_floor', 'a_lower_volcano_moves_its_own_ground_only'
HYP, HAM, TAB, SRC = 'ported_palettes_match_the_reference', 'a_recovery_run_founds_no_hamlet_beside_a_living_crater', 'a_look_with_lava_gets_the_worlds_own_volcanoes', 'the_screen_and_the_direct_export_attach_it'
OWNC = 'every_style_has_lava_of_its_own'
LIES = 'a_styles_lava_lies_where_the_lava_is'
SEA, NIG, RAMP = 'a_settled_floor_keeps_the_share_rules_colours', 'night_shows_its_lava', 'a_ramped_style_keeps_its_old_lava'
M = [
 (1, 'floor: another mean', SF, 'MEAN_DEPTH_M: f64 = 3682.0', 'MEAN_DEPTH_M: f64 = 3700.0', TER, FIT),
 (1, 'floor: the land too', SF, '.filter(|h| f64::from(**h) < sea) {', '{', TER, COAST),
 (1, 'floor: a floor may be deepened', SF, '(EARTH_MEAN_DEPTH_M / mean_m).min(1.0)', '(EARTH_MEAN_DEPTH_M / mean_m)', TER, KEEP),
 (1, 'floor: the readers of an ordinary map move', SF, ' * ((1.0 - sea) / (1.0 - ORDINARY_SEA)).min(1.0)', ' * ((1.0 - sea) / (1.0 - ORDINARY_SEA))', TER, UNITS),
 (1, 'lava: sees the end of a step only', LA, 'LOOK_ALONG: usize = 4', 'LOOK_ALONG: usize = 1', TER, RIDGE),
 (1, 'lava: whole steps only', LA, 'STEP_CELLS.min((w.budget_km - s) / kpc)', 'STEP_CELLS', TER, GROUND),
 (2, 'floor: the bend begins deeper', SF, 'TRENCH_M: f64 = 6000.0', 'TRENCH_M: f64 = 6500.0', TER, FIT),
 (2, 'floor: the shore may rise onto the land', SF, ' as f32).min(shore);', ' as f32).min(shore.max(2.0));', TER, COAST),
 (2, 'floor: the darkest depth goes under the field', SF, 'ordinary_depth(ORDINARY_SEA, sea).min(sea)', 'ordinary_depth(ORDINARY_SEA, sea)', TER, UNITS),
 (2, 'lava: looks along with the switch off', LA, 'if inp.course { LOOK_ALONG } else { 1 }', 'LOOK_ALONG', TER, RIDGE),
 (2, 'lava: looks ahead only', LA, 'if inp.course { LOOK.len() } else { 6 }', '6', TER, UPHILL),
 (3, 'floor: another deepest place', SF, 'EARTH_DEEPEST_M: f64 = 10_935.0', 'EARTH_DEEPEST_M: f64 = 11_500.0', TER, FIT),
 (3, 'floor: unsettled floors are read as settled', SF, 'if settled { ordinary', 'if settled || true { ordinary', TER, UNITS),
 (3, 'lava: a flow of one step is lost', LA, '(inp.course && i + 1 == max_steps)', '(false && i + 1 == max_steps)', TER, GROUND),
 (4, 'floor: no factor', SF, '(EARTH_MEAN_DEPTH_M / mean_m).min(1.0)', '(EARTH_MEAN_DEPTH_M / mean_m).max(1.0)', TER, FIT),
 (4, 'lava: carried uphill', LA, 'overtop { best.0 } else { turned }', 'overtop { turned } else { turned }', TER, GROUND),
 (5, 'floor: no bend', SF, '{ 1.0 / room - 1.0 / past } else', '{ 0.0 } else', TER, FIT),
 (6, 'floor: heights under 0 count as deeper', SF, 'f64::from(h.max(0.0))', 'f64::from(h)', TER, FIT),
 (7, 'frame: settled on the lower volcanoes', RL, '    q.volc.height_limit = false;\n', '', ENG, OWN),
 (7, 'frame: the floor stays', RL, '    if p.sea_floor_earth {\n', '    if false {\n', ENG, DEEP),
 (8, 'frame: the land curve is fitted anew', RL, '    Some(LandFit::As(curve))\n', '    let _ = curve;\n    None\n', ENG, OWN),
 (8, 'frame: the floor in units of the land', RL, 'field, level, p.peak_m / (1.0 - level).max(1e-6));', 'field, level, p.peak_m);', ENG, DEEP),
 (9, 'frame: the level is solved anew', RL, '    sea.settled = Some(level);\n', '', ENG, OWN),
 (10, 'frame: the floor waits for the height limit', RL, 'if !(p.volc.height_limit || p.sea_floor_earth)', 'if !p.volc.height_limit', ENG, DEEP),
 (11, 'readers: the height view reads the old depth', SB, 'cartalith_terrain::sea_floor::darkest_depth(sea, sea_floor)', 'sea', APP, HYP),
 (11, 'wires: a recovery run asks no crater', GO, 'let barred = opts.crater_keep_out.then(|| {\n        let slope', 'let barred = false.then(|| {\n        let slope', APP, HAM),
 (11, 'wires: any look gets the volcanoes', GO, 'WorldSource::Generated(ws) if appearance.reads_volcanoes() =>', 'WorldSource::Generated(ws) =>', APP, TAB),
 (11, 'wires: the screen without its volcanoes', GO, '            ctx = ctx.with_volcanoes(vi);\n', '            let _ = vi;\n', APP, SRC),
 (12, 'readers: past the darkest colour', SB, 'if sea_floor { d.min(1.0) } else { d }', 'd', APP, HYP),
 (12, 'wires: a recovery run ignores what is barred', GO, 'is_none_or(|b| b[i] != ', 'is_none_or(|b| true || b[i] != ', APP, HAM),
 (12, 'wires: the volcanoes without the map\'s width', GO, 'gw, gh, sea_level, Some(map_width_km), appearance, world.then_some', 'gw, gh, sea_level, { let _ = map_width_km; None }, appearance, world.then_some', APP, TAB),
 (12, 'wires: the direct export without them', XR, '            ctx = ctx.with_volcanoes(vi);\n', '            let _ = vi;\n', APP, SRC),
 (13, 'readers: the map\'s colours read the old depth', RE, 'cartalith_terrain::sea_floor::darkest_depth(self.sea_level, self.appearance.npr.sea_floor)', 'self.sea_level', REN, SEA),
 (13, 'Night: a fainter ember', VL, 'EMBER: f64 = 0.8', 'EMBER: f64 = 0.2', REN, NIG),
 (13, 'ramps: old lava fades as under plants', VL, 'RAMP_BARE: f64 = 0.5', 'RAMP_BARE: f64 = 0.0', REN, RAMP),
 (14, 'readers: every old look is written anew', RE, '#[serde(skip_serializing_if = "std::ops::Not::not")]\n    pub sea_floor', 'pub sea_floor', REN, SEA),
 (13, 'ramps: molten white on every ramp', VL, 'ONE_INK: f64 = 25.0', 'ONE_INK: f64 = 255.0', REN, OWNC),
 (13, 'Tanaka: its lines over lava', RE, 'tanaka > 0.0 && lava > 0.25 {', 'tanaka > 0.0 && lava > 5.0 {', REN, LIES),
 (14, 'ramps: molten red on a blueprint', VL, 'ONE_INK: f64 = 25.0', 'ONE_INK: f64 = 0.0', REN, OWNC),
 (14, 'Night: no rust', VL, '(rc.0 + rust.0, rc.1 + rust.1, rc.2 + rust.2)', '{ let _ = rust; (rc.0, rc.1, rc.2) }', REN, NIG),
 (14, 'ramps: old lava never goes', VL, 'RAMP_BARE: f64 = 0.5', 'RAMP_BARE: f64 = 1.0', REN, RAMP),
 (15, 'ramps: old lava as light as rock', VL, 'RAMP_LIGHTEST: f64 = 0.7', 'RAMP_LIGHTEST: f64 = 1.0', REN, RAMP),
 (15, 'Night: molten toward a top that is darker', VL, 'if ramp && luma(top) > luma(c) =>', 'if ramp && (luma(top) > luma(c) || true) =>', REN, NIG),
 (16, 'Night: lava as on a light sheet', VL, 'let on_ramp = if dark_sheet {', 'let on_ramp = if dark_sheet && false {', REN, NIG),
]
Q = [x for k in ('inherits="release"', 'lto=false', 'codegen-units=16') for x in ('--config', 'profile.quick.' + k)] + ['--profile', 'quick']
def say(t): print(t, flush=True); open(log, 'a', encoding='utf-8').write(t + '\n')
for n in sorted({m[0] for m in M}):
    if only and str(n) not in only: continue
    ms = [m for m in M if m[0] == n]; pkg = ms[0][5]; tests = sorted({m[6] for m in ms}); was = {}
    assert len(tests) == len(ms) and all(m[5] == pkg for m in ms), n
    try:
        for _, name, f, a, b, *_ in ms:
            p = root + '/' + f; raw = open(p, 'rb').read(); was.setdefault(p, raw); A, B = (x.replace('\n', '\r\n').encode() for x in (a, b))
            assert raw.count(A) == 1, (raw.count(A), name)
            open(p, 'wb').write(raw.replace(A, B))
        r = subprocess.run(['cargo', 'test', '-j', '2', *Q, '-p', *pkg, '--', *tests], cwd=root, capture_output=True, text=True, encoding='utf-8', errors='replace')
        ran = {l.split()[1].split('::')[-1]: l.split()[-1] for l in r.stdout.splitlines() if l.startswith('test ') and ' ... ' in l}
        for m in ms: say(f"{m[1]}: {'BUILD ERROR' if not ran else {'FAILED': 'red', 'ok': 'GREEN'}.get(ran.get(m[6]), 'NOT RUN')} ({m[6]})")
        if not ran: say(r.stderr[-1500:])
    finally:
        for p, raw in was.items():
            open(p, 'wb').write(raw); assert open(p, 'rb').read() == raw

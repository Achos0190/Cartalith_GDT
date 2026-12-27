"""This lane's mutants, one per rule, constant and wire. Each is an exact replacement that must be found once; the tests that guard it must go red (a build error does not count);
the file is put back in `finally` and compared.
Usage: python -I mutants.py <workspace> <log> [name part ...]   (CARGO_TARGET_DIR set; no other cargo run on this tree)"""
import subprocess, sys
root, log, only = sys.argv[1], sys.argv[2], sys.argv[3:]
C = 'crates/'
TE, LA, CZ, GO, RE, RL, LT = C + 'cartalith-terrain/src/lib.rs', C + 'cartalith-terrain/src/lava_flows.rs', C + 'cartalith-civ/src/crater_zone.rs', C + 'cartalith-godot/src/lib.rs', C + 'cartalith-godot/src/render.rs', C + 'cartalith-engine/src/stages/relief.rs', C + 'cartalith-engine/src/stages/late.rs'
EDI = [['-p', 'cartalith-terrain', '--test', 'terrain_it', 'volcano_edifice']]
FLO = [['-p', 'cartalith-terrain', '--lib', 'lava_flows']]
ENG = [['-p', 'cartalith-engine', '--test', 'engine_it', 'volcano_limits']]
CRA = [['-p', 'cartalith-civ', '--lib', 'crater_zone']]
APP = [['-p', 'cartalith-godot', '--lib', 'crater_keep_out']]
REN = [['-p', 'cartalith-godot', '--test', 'render_it', 'the_flows_drawn_take_the_course']]
VL, LO, EX = C + 'cartalith-godot/src/volcano_look.rs', C + 'cartalith-godot/src/lod_worker.rs', C + 'cartalith-godot/src/export_session.rs'
STY = [['-p', 'cartalith-godot', '--test', 'render_it', 'lava_flows::']]
TIL = [['-p', 'cartalith-godot', '--lib', 'lod_worker::']]
SNA = [['-p', 'cartalith-godot', '--lib', 'export_session::']]
M = [
 ('height: not lowered', TE, 'h_m *= limit_m / stand_m;', '', EDI),
 ('height: the width forgets', TE, '            stand_m = limit_m;\n', '', EDI),
 ('height: no highest of its kind', TE, '(drawn_m * DRAWN_METRE_STANDS).min(highest)', '{ let _ = highest; drawn_m * DRAWN_METRE_STANDS }', EDI),
 ('height: no conversion', TE, '(drawn_m * DRAWN_METRE_STANDS).min(highest)', '{ let _ = drawn_m; highest }', EDI),
 ('height: another sea level', TE, 'DRAWN_METRE_STANDS: f64 = 0.9 / (1.0 - 0.42)', 'DRAWN_METRE_STANDS: f64 = 0.9 / (1.0 - 0.5)', EDI),
 ('height: Paricutin twice', TE, 'HIGHEST_CINDER_M: f64 = 424.0', 'HIGHEST_CINDER_M: f64 = 848.0', EDI),
 ('height: a higher stratocone', TE, 'HIGHEST_STRATO_M: f64 = 4900.0', 'HIGHEST_STRATO_M: f64 = 5400.0', EDI),
 ('height: a lower shield', TE, 'HIGHEST_SHIELD_M: f64 = 10_200.0', 'HIGHEST_SHIELD_M: f64 = 9_200.0', EDI),
 ('height: no hair for rounding', TE, 'limit_m * (1.0 + 1e-9)', 'limit_m', EDI),
 ('height: the switch does not arrive', RL, 'height_limit: v.height_limit', 'height_limit: false', ENG),
 ('lava: carried uphill', LA, 'overtop { best.0 } else { turned }', 'overtop { turned } else { turned }', FLO),
 ('lava: whole steps only', LA, 'STEP_CELLS.min((w.budget_km - s) / kpc)', 'STEP_CELLS', FLO),
 ('lava: a flow of one step is lost', LA, '(inp.course && i + 1 == max_steps)', '(false && i + 1 == max_steps)', FLO),
 ('lava: looks ahead only', LA, 'if inp.course { LOOK.len() } else { 6 }', '6', FLO),
 ('lava: the benches keep the old course', LT, 'p.volc.lava_course', 'false', ENG),
 ('lava: the look keeps the old course', RE, 'course: appearance.npr.lava_course', 'course: false', REN),
 ('lava: every old look is written anew', RE, '#[serde(skip_serializing_if = "std::ops::Not::not")]\n    pub lava_course', 'pub lava_course', REN),
 ('lava: the tiles do not know', RE, '#[serde(skip_serializing_if = "std::ops::Not::not")]\n    pub lava_course', '#[serde(skip)]\n    pub lava_course', REN),
 ('crater: half the zone', CZ, 'CRATER_KEEP_OUT_KM: f64 = 4.0', 'CRATER_KEEP_OUT_KM: f64 = 2.0', CRA),
 ('crater: the lower slopes too', CZ, '.min((e.r - rim) * KEEP_OUT_FLANK_SHARE)', '', CRA),
 ('crater: active ones alone', CZ, 'activity(e) != Activity::Extinct', 'activity(e) == Activity::Active', CRA),
 ('crater: a dead one bars all', CZ, '(living || poor())', '(living || poor() || true)', CRA),
 ('crater: a dead one bars nothing', CZ, '(living || poor())', '(living || (false && poor()))', CRA),
 ('crater: a zone round the dead', CZ, '} else { rim };', '} else { rim + CRATER_KEEP_OUT_KM / cell_km };', CRA),
 ('crater: cut at the date line', CZ, 'if wrap { at.rem_euclid(gw as i64) } else { at }', 'at', CRA),
 ('crater: the lake loses its class', CZ, 'class[i] == 0 && ', '', CRA),
 ('crater: a flood basalt has one', CZ, 'e.kind == Some(EdificeKind::FloodBasalt) || ', '', CRA),
 ('crater: a cone that stands nowhere has one', CZ, '(e.kind == Some(EdificeKind::Cinder) && cinder_floor_culled(cell_km))', 'false', CRA),
 ('crater: the switch does not arrive', GO, 'opts.crater_keep_out.then(', 'false.then(', APP),
 ('crater: the first placement does not ask', GO, '&seeds, &suit, &ws.field, site_class,', '&seeds, &suit, &ws.field, &wb.classification,', APP),
 ('crater: the junctions do not ask', GO, '(&ws.field, site_class, &ws.flow_discharge)', '(&ws.field, &wb.classification, &ws.flow_discharge)', APP),
 ('crater: the villages do not ask', GO, '            site_class,\n            &wb.fill_level,', '            &wb.classification,\n            &wb.fill_level,', APP),
 ('crater: the seeds do not ask', GO, '            *s = 0.0;\n        }\n    }\n    let site_class', '            let _ = s;\n        }\n    }\n    let site_class', APP),
 ('style: fresh lava of one colour', VL, 'mix(a.border_ink, weathered, old)', 'mix(FRESH_AA, weathered, old)', STY),
 ('style: old lava of one colour', VL, '.ramp(a, tt);\n        let flat_old', '.ramp(a, tt); let weathered = (105.0, 90.0, 80.0 + 0.0 * luma(weathered));\n        let flat_old', STY),
 ('style: molten lava of one colour', VL, 'let c = saturate(a.sand_red[2], MOLTEN_CHROMA);', 'let c = saturate((214.0, 141.0, 86.0), MOLTEN_CHROMA);', STY),
 ('style: molten lava is red sand', VL, 'MOLTEN_CHROMA: f64 = 2.0', 'MOLTEN_CHROMA: f64 = 1.0', STY),
 ('style: molten lava too weak', VL, 'MOLTEN_GLOW: f64 = 40.0', 'MOLTEN_GLOW: f64 = 110.0', STY),
 ('style: fresh lava too light', VL, 'FRESH_DEPTH: f64 = 0.75', 'FRESH_DEPTH: f64 = 1.0', STY),
 ('style: the ramp does not colour it', VL, 'if let Some(rc) = ramp {', 'if let Some(rc) = ramp.filter(|_| false) {', STY),
 ('style: the ramp does not colour the molten', VL, 'Some(top) if ramp =>', 'Some(top) if false && ramp =>', STY),
 ('style: toon fills are shaded', VL, 'let flat = a.toon_strength.clamp(0.0, 1.0);', 'let flat = 0.0;', STY),
 ('style: toon turns old too late', VL, 'FLAT_LOG_YEARS: f64 = 3.0', 'FLAT_LOG_YEARS: f64 = 5.0', STY),
 ('style: no pen', VL, 'let pen = PEN * a', 'let pen = 0.0 * PEN * a', STY),
 ('style: toon\'s keyline is no pen', VL, 'a.npr.ink.max(a.toon_outline)', 'a.npr.ink', STY),
 ('style: old lava lies on snow', VL, '1.0 - smoothstep(0.0, 0.5, snow) * (1.0 - f.over_snow())', '1.0 + 0.0 * snow', STY),
 ('style: no lava in the crater', VL, 'heat(ground_pair(a, &p, rain01, tt).glow)', '0.0 * heat(ground_pair(a, &p, rain01, tt).glow)', STY),
 ('style: no strength', VL, 'mix(ground, c, a.lava_style.min(1.0))', 'c', STY),
 ('style: Satellite relief gets it too', RE, 'self.lava_style > 0.0 && self.volcano_look <= 0.0', 'self.lava_style > 0.0', STY),
 ('style: nobody reads the volcanoes', RE, 'self.volcano_look > 0.0 || self.lava_style > 0.0', 'self.volcano_look > 0.0', STY),
 ('style: Satellite\'s own colours on every style', RE, 'volc.filter(|_| appearance.volcano_look > 0.0).map(', 'volc.map(', STY),
 ('style: the pixel has no flows', RE, 'self.appearance.lava_flows > 0.0 || self.appearance.lava_in_style()', 'self.appearance.lava_flows > 0.0', STY),
 ('style: the table has no flows', RE, 'appearance.lava_flows <= 0.0 && !appearance.lava_in_style()', 'appearance.lava_flows <= 0.0', STY),
 ('style: the shipped ramp colours it', RE, 'relief.filter(|_| appearance.ramp_relief_only <= 0.0 || !ramp_is_shipped_default(&appearance.ramp))', 'relief', STY),
 ('style: every old look is written anew', RE, '#[serde(skip_serializing_if = "is_zero_f64")]\n    pub lava_style', 'pub lava_style', STY),
 ('style: the tiles\' digest does not know', LO, 'if appearance.reads_volcanoes()', 'if appearance.volcano_look > 0.0', TIL),
 ('style: the tiles have no table', LO, '.filter(|_| appearance.reads_volcanoes())', '.filter(|_| appearance.volcano_look > 0.0)', TIL),
 ('style: the export has no table', EX, '.filter(|_| i.appearance.reads_volcanoes())', '.filter(|_| i.appearance.volcano_look > 0.0)', SNA),
]
Q = [x for k in ('inherits="release"', 'lto=false', 'codegen-units=16') for x in ('--config', 'profile.quick.' + k)] + ['--profile', 'quick']
def say(t): print(t, flush=True); open(log, 'a', encoding='utf-8').write(t + '\n')
for name, f, a, b, tests in M:
    if only and not any(o in name for o in only): continue
    p = root + '/' + f; raw = open(p, 'rb').read(); A, B = (x.replace('\n', '\r\n').encode() for x in (a, b))
    if raw.count(A) != 1: say(f'NOT FOUND ONCE ({raw.count(A)}): {name}'); continue
    try:
        open(p, 'wb').write(raw.replace(A, B)); out = []
        for t in tests:
            r = subprocess.run(['cargo', 'test', '-j', '3', *Q, *t], cwd=root, capture_output=True, text=True, encoding='utf-8', errors='replace')
            ran = [l for l in r.stdout.splitlines() if l.startswith('test ')]
            out.append('BUILD ERROR' if not ran else 'red ' + ', '.join(l.split()[1].split('::')[-1] for l in ran if l.endswith('FAILED')) if r.returncode else f'GREEN ({len(ran) - 1} tests)')
        say(f"{name}: {' | '.join(out)}")
    finally:
        open(p, 'wb').write(raw); assert open(p, 'rb').read() == raw

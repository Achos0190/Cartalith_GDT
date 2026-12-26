"""C-7's mutants: one per new constant and branch. Each is an exact replacement that must be found once; the tests that guard it must go red; the file is put back in `finally` and compared.
Usage: python -I mutants.py <workspace> <log> [name ...]   (CARGO_TARGET_DIR set; no other cargo run on this tree)"""
import subprocess, sys
root, log, only = sys.argv[1], sys.argv[2], sys.argv[3:]
if only[:1] == ['from']: first, only = only[1], []
else: first = None
Y, L, T = 'crates/cartalith-terrain/src/young_cones.rs', 'crates/cartalith-engine/src/stages/late.rs', 'crates/cartalith-engine/src/tails.rs'
O, V, A = 'crates/cartalith-terrain/src/orogen.rs', 'crates/cartalith-terrain/src/volcano_kinds.rs', 'crates/cartalith-terrain/src/volcano_age.rs'
UNIT = [['-p', 'cartalith-terrain', '--lib', 'young_cones']]
LATE = [['-p', 'cartalith-engine', '--lib', 'young_cone']]
WORLD = [['-p', 'cartalith-engine', '--test', 'engine_it', 'young_cones']]
GRAPH = [['-p', 'cartalith-engine', '--test', 'stage_graph']]
OFF = '''    let young = late::young_cones_off(p, s.world_top, s.super_site, s.volcanic_field, st.volcanoes.as_ref(), &mut st.geology, &mut st.field);
'''
ON = '''    late::young_cones_on(p, s.world_top, young, st.volcanoes.as_ref(), &mut st.geology, &mut st.field);
'''
CLIMATE = '''    // The ice age: the climate of the eroded land, and at once the ice it allows (I-4; Ruling LC item 22: on every world).
'''
LONG = '''    // The long past: rivers and slopes wear the land under the first climate.
    if p.carve_rivers {
        carve::light_block(p, s, st);
    }
'''
PITS = '''    late::edifice_pit_fill(p, s.volcanic_field, &mut st.field);
    let open_sea = late::open_sea(p, s.sea_level, &st.field);
    late::late_belt_breach(p, s.sea_level, s.causal_sea, orogen_belt, s.volcanic_field, open_sea.as_deref(), Causal(true), &mut st.field);
'''
REF_TOP = '''    // Erosion (stage 5): the light block is this stage's real'''
M = [
 # name, file, old, new, tests; `old` may be a list of (old, new) pairs instead
 ('drape: a tenth of the radius', Y, 'DRAPE_OF_RADIUS: f64 = 1.0 / 3.0;', 'DRAPE_OF_RADIUS: f64 = 0.1;', UNIT),
 ('drape: three radii', Y, 'DRAPE_OF_RADIUS: f64 = 1.0 / 3.0;', 'DRAPE_OF_RADIUS: f64 = 3.0;', UNIT),
 ('fill: one thickness', Y, 'FILL_AT_MOST: f64 = 2.0;', 'FILL_AT_MOST: f64 = 1.0;', UNIT),
 ('fill: four thicknesses', Y, 'FILL_AT_MOST: f64 = 2.0;', 'FILL_AT_MOST: f64 = 4.0;', UNIT),
 ('lift: age-blind', Y, 'aged.then_some(Weathering::FRESH)', '(!aged).then_some(Weathering::FRESH)', UNIT),
 ('lift: gullies by kind forgotten', Y, 'by_kind.then_some(self.cell_km)', '(!by_kind).then_some(self.cell_km)', UNIT),
 ('lift: cut off at the date line', Y, 'column(at, self.gw, self.wrap)', 'column(at, self.gw, false)', UNIT),
 ('waits: 10 000 years itself', Y, 'y < FRESH_YEARS)', 'y <= FRESH_YEARS)', UNIT),
 ('waits: youngest first', Y, 'years(b).total_cmp(&years(a))', 'years(a).total_cmp(&years(b))', UNIT),
 ('waits: a scoria cone the grid lost', Y, 'k != EdificeKind::Cinder || !culled', 'k != EdificeKind::Cinder || culled || !culled', UNIT),
 ('waits: every scoria cone lost', Y, 'k != EdificeKind::Cinder || !culled', 'k != EdificeKind::Cinder', UNIT),
 ('waits: the collapse ignored', Y, ' && !collapsed(e)', ' && (collapsed(e) || !collapsed(e))', UNIT),
 ('waits: the collapse cut at the date line', Y, 's.wrap.then_some(s.gw)', 'None', UNIT),
 ('lift: from the squeezed summit', Y, 'soft_ceiling_undone(f64::from(field[i]), s.top) - add', 'f64::from(field[i]) - add', UNIT),
 ('lift: not squeezed again', Y, '(soft_ceiling_to(soft_ceiling_undone(f64::from(field[i]), s.top) - add, s.top) as f32)', '((soft_ceiling_undone(f64::from(field[i]), s.top) - add) as f32)', UNIT),
 ('lift: under nothing', Y, ' as f32).max(0.0);', ' as f32);', UNIT),
 ('lay: on the squeezed ground', Y, 'soft_ceiling_undone(g, s.top) + thick', 'g + thick', UNIT),
 ('lay: over the top', Y, 'soft_ceiling_to(soft_ceiling_undone(g, s.top) + thick, s.top)', '(soft_ceiling_undone(g, s.top) + thick)', UNIT),
 ('lay: on the bare ground, not the smoothed', Y, '(level + add - g).min(', 'add.min(', UNIT),
 ('lay: may lower the ground', Y, 'field[i] = field[i].max(', 'field[i] = f32::MIN.max(', UNIT),
 ('caps: any lower claim', Y, 'claim == marks[i]', 'claim <= marks[i]', UNIT),
 ('caps: under the threshold', Y, 'f64::from(claim) > V_TH', 'f64::from(claim) > 0.0', UNIT),
 ('caps: any rock', Y, ' && volcanic && ', ' && (volcanic || !volcanic) && ', UNIT),
 ('caps: with nothing under it', Y, ' && sub[i] != NO_LAYER', '', UNIT),
 ('caps: twice', Y, '    v.dedup();\n', '', UNIT),
 ('smooth: the window cut at the date line', Y, 'if s.wrap { x.rem_euclid(gw) }', 'if s.wrap && false { x.rem_euclid(gw) }', UNIT),
 ('smooth: read cut at the date line', Y, 'let x = if self.wrap {', 'let x = if self.wrap && false {', UNIT),
 ('smooth: half the margin', Y, '2.0 * radius).ceil()', '1.0 * radius).ceil()', UNIT),
 ('smooth: no margin for small ones', Y, 'as i64 + 4;', 'as i64;', UNIT),
 ('collapse: the ring without its bites', V, '<= 1.0 + SCALLOP_DEPTH.1 + RIM_ROUGH', '<= 1.0', UNIT),
 ('collapse: turned the wrong way', V, 'js_hypot((dx * ca + dy * sa) / self.a, (-dx * sa + dy * ca) / self.b) <=', 'js_hypot((dx * ca - dy * sa) / self.a, (dx * sa + dy * ca) / self.b) <=', UNIT),
 ('collapse: the far side of the planet', V, 'let x = planet.map_or(x, |gw| crate::volcano_attr::beside(x, self.cx, gw));', 'let _ = planet;', UNIT),
 ('ceiling undone: an infinity at the top', O, '.min(1.0 - f64::from(f32::EPSILON));', '.min(1.0);', UNIT),
 ('ceiling undone: twice as high', O, '(top - k) * 0.5 * js_log(', '(top - k) * js_log(', UNIT),
 ('ceiling undone: under the knee', O, '    if v <= k {\n        return v;\n    }\n    let squeezed', '    if v <= 0.0 {\n        return v;\n    }\n    let squeezed', UNIT),
 ('fresh: a tenth as long', A, 'FRESH_YEARS: f64 = 10_000.0;', 'FRESH_YEARS: f64 = 1_000.0;', UNIT),
 ('stages: the date line forgotten', L, 'wrap: p.world && p.seam_fit,\n        cell_km', 'wrap: false,\n        cell_km', LATE),
 ('stages: a region goes round too', L, 'wrap: p.world && p.seam_fit,\n        cell_km', 'wrap: true,\n        cell_km', LATE),
 ('stages: another top', L, 'top: f64::from(world_top),', 'top: 1.0,', LATE),
 ('stages: the switch ignored', L, 'volcanoes.filter(|_| p.volc.young_after_ice)?', 'volcanoes.filter(|_| p.volc.young_after_ice || !p.volc.young_after_ice)?', LATE),
 ('K7: the lava left on the land', L, '(col.rock_sub[i], NO_LAYER, f32::NAN);', '(col.rock_top[i], col.rock_sub[i], col.contact[i]);', LATE),
 ('K7: the contact left', L, '(col.rock_sub[i], NO_LAYER, f32::NAN);', '(col.rock_sub[i], NO_LAYER, col.contact[i]);', LATE),
 ('K7: the layer under it left', L, '(col.rock_sub[i], NO_LAYER, f32::NAN);', '(col.rock_sub[i], col.rock_sub[i], f32::NAN);', LATE),
 ('K8: lava on a ridge', L, '.filter(|(c, g)| field[c.0] > **g)', '.filter(|(c, g)| field[c.0] >= **g)', LATE),
 ('K8: soil on fresh lava', L, '(col.rock_top[i], lava, g, 0.0);', '(col.rock_top[i], lava, g, col.regolith[i]);', LATE),
 ('K8: the contact at the surface', L, '(col.rock_top[i], lava, g, 0.0);', '(col.rock_top[i], lava, field[i].max(g), 0.0);', LATE),
 ('tail: no site handed over', T, 'late::young_cones_off(p, s.world_top, s.super_site,', 'late::young_cones_off(p, s.world_top, None,', WORLD),
 ('tail: never lifted', T, OFF, '    let young: Option<super::stages::YoungCones> = None;\n', WORLD),
 ('tail: never laid', T, ON, '    let _ = young;\n', WORLD),
 ('order: lifted after the long past', T, OFF + LONG, LONG + OFF, GRAPH),
 ('order: lifted after the climate of the ice', T, [(OFF, ''), ('''    passes::glacial_pass(
        p,
        Here(true),''', OFF + '''    passes::glacial_pass(
        p,
        Here(true),''')], None, GRAPH),
 ('order: laid before the ice', T, [(ON, ''), (CLIMATE, ON + CLIMATE)], None, GRAPH + WORLD),
 ('order: laid after the repairs', T, ON + PITS, PITS + ON, GRAPH),
 ('order: laid before the clamp', T, '    passes::erode_finish_clamp(p, s.world_top, &mut st.field);\n    // The young volcanoes and their forms, and the repairs, on ground no erosion will touch again but the rivers.\n' + ON, ON + '    passes::erode_finish_clamp(p, s.world_top, &mut st.field);\n', GRAPH),
 ('order: in the reference tail too', T, 'REFERENCE', None, WORLD),
]
def run(tests):
    for t in tests:
        r = subprocess.run(['cargo', 'test', '-q', '-j', '3'] + t, cwd=root, capture_output=True, text=True, encoding='utf-8', errors='replace')
        o = r.stdout + r.stderr
        if 'could not compile' in o: return 'BUILD_ERROR', [l for l in o.splitlines() if l.startswith('error')][:3]
        if r.returncode: return 'killed', [l.split(' ')[1].strip("'") for l in o.splitlines() if l.startswith("thread '") and 'panicked' in l]
        if 'test result: ok. 0 passed' in o and o.count('test result') == 1: return 'NO_TESTS', []
    return 'SURVIVED', []
out = open(log, 'a', encoding='utf-8')
def say(s): print(s, flush=True); out.write(s + '\n'); out.flush()
if not only and not first:
    c = run(UNIT + LATE + WORLD + GRAPH); say(f'control: {"green" if c[0] == "SURVIVED" else c}')
    assert c[0] == 'SURVIVED'
for name, file, old, new, tests in M:
    if first and name != first: continue
    first = None
    if only and name not in only: continue
    path = f'{root}/{file}'
    raw = open(path, 'rb').read()
    t = raw.decode('utf-8'); crlf = '\r\n' in t; t = t.replace('\r\n', '\n')
    k = t.rfind('\n#[cfg(test)]\n'); t, tail = (t[:k], t[k:]) if k > 0 else (t, '')  # the code, not its tests
    pairs = old if isinstance(old, list) else [(old, new)]
    if old == 'REFERENCE':
        a = t.index('pub(crate) fn tail_reference('); b = t.index('pub(crate) fn tail_causal(')
        head = t[a:b]
        k = head.index(') {\n') + 4
        pit = '    late::edifice_pit_fill(p, s.volcanic_field, &mut st.field);\n'
        assert head.count(pit) == 1
        head2 = head[:k] + OFF + head[k:].replace(pit, ON + pit)
        t2 = t[:a] + head2 + t[b:]
    else:
        t2 = t
        for o, n in pairs:
            assert t2.count(o) == 1, f'{name}: found {t2.count(o)} times'
            t2 = t2.replace(o, n)
    t2 += tail
    try:
        open(path, 'wb').write((t2.replace('\n', '\r\n') if crlf else t2).encode('utf-8'))
        r = run(tests or UNIT + WORLD)
    finally:
        open(path, 'wb').write(raw)
        assert open(path, 'rb').read() == raw
    say(f'{r[0]:<11} {name} [{file.split("/")[-1]}] by {", ".join(dict.fromkeys(r[1]))}')

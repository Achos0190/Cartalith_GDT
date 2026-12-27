"""The mutants of C-7 with the bare thickness: round one's table without the closing, the rule's own rows, and the second check's twelve that still name code (`check 2:`). One per constant and branch. Each is an exact replacement that must be found once; the tests that guard it must go red; the file is put back in `finally` and compared.
Usage: python -I mutants.py <workspace> <log> [name ...]   (CARGO_TARGET_DIR set; no other cargo run on this tree)"""
import subprocess, sys
root, log, only = sys.argv[1], sys.argv[2], sys.argv[3:]
if only[:1] == ['from']: first, only = only[1], []
else: first = None
Y, L, T = 'crates/cartalith-terrain/src/young_cones.rs', 'crates/cartalith-engine/src/stages/late.rs', 'crates/cartalith-engine/src/tails.rs'
RL, MO, EN, H = 'crates/cartalith-engine/src/stages/relief.rs', 'crates/cartalith-engine/src/stages/mod.rs', 'crates/cartalith-engine/src/lib.rs', 'crates/cartalith-terrain/src/hypsometry.rs'
O, V, A = 'crates/cartalith-terrain/src/orogen.rs', 'crates/cartalith-terrain/src/volcano_kinds.rs', 'crates/cartalith-terrain/src/volcano_age.rs'
UNIT = [['-p', 'cartalith-terrain', '--lib', 'young_cones']]
LATE = [['-p', 'cartalith-engine', '--lib', 'young']]
HYPS = [['-p', 'cartalith-terrain', '--lib', 'hypsometry']]
WORLD = [['-p', 'cartalith-engine', '--test', 'engine_it', 'young_cones']]
GRAPH = [['-p', 'cartalith-engine', '--test', 'stage_graph']]
ALL = UNIT + HYPS + LATE + WORLD + GRAPH
HEAD = '    for &k in which {\n        // Where the foot'
# A closing along the rows alone, as far as a third of the radius: enough to end in a wall where a valley opens.
FILL = '    for &k in which {\n        let (n, from, gw) = ((rows[k].r / 3.0).round() as i64, field.to_vec(), s.gw as i64);\n        let shoulder = |i: usize| { let (x, y) = (i as i64 % gw, i as i64 / gw); (-n..=n).map(|a| (-n..=n).map(|b| from[(y * gw + (x + a + b).clamp(0, gw - 1)) as usize]).fold(f32::MIN, f32::max)).fold(f32::MAX, f32::min) as f64 };\n        // Where the foot'
OFF = '''    let young = late::young_cones_off(p, s.world_top, s.young_ground, s.volcanic_field, st.volcanoes.as_ref(), &mut st.geology, &mut st.field);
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
 ('lift: age-blind', Y, 'aged.then_some(Weathering::FRESH)', '(!aged).then_some(Weathering::FRESH)', UNIT),
 ('lift: gullies by kind forgotten', Y, 'by_kind.then_some(self.cell_km)', '(!by_kind).then_some(self.cell_km)', UNIT),
 ('lift: cut off at the date line', Y, 'column(at, self.gw, self.wrap)', 'column(at, self.gw, false)', UNIT),
 ('waits: 10 000 years itself', Y, 'y < FRESH_YEARS)', 'y <= FRESH_YEARS)', UNIT),
 ('waits: youngest first', Y, 'years(b).total_cmp(&years(a))', 'years(a).total_cmp(&years(b))', UNIT),
 ('waits: the collapse ignored', Y, ' && !collapsed(e)', ' && (collapsed(e) || !collapsed(e))', UNIT),
 ('waits: the collapse cut at the date line', Y, 's.wrap.then_some(s.gw)', 'None', UNIT),
 ('caps: any lower claim', Y, 'claim == marks[i]', 'claim <= marks[i]', UNIT),
 ('caps: under the threshold', Y, 'f64::from(claim) > V_TH', 'f64::from(claim) > 0.0', UNIT),
 ('caps: any rock', Y, ' && volcanic && ', ' && (volcanic || !volcanic) && ', UNIT),
 ('caps: with nothing under it', Y, ' && sub[i] != NO_LAYER', '', UNIT),
 ('caps: twice', Y, '    v.dedup();\n', '', UNIT),

 # the laying rule (fault 1)
 # the laying rule: the bare thickness
 ('lay: a tenth thicker', Y, 's.top) + add, s.top)', 's.top) + 1.1 * add, s.top)', UNIT),
 ('lay: twice', Y, 's.top) + add, s.top)', 's.top) + 2.0 * add, s.top)', UNIT),
 ('lay: nothing', Y, 's.top) + add, s.top)', 's.top) + 0.0 * add, s.top)', UNIT),
 ('lay: on the squeezed ground', Y, 'soft_ceiling_undone(f64::from(field[i]), s.top) + add', 'f64::from(field[i]) + add', UNIT),
 ('lay: over the top', Y, 'soft_ceiling_to(soft_ceiling_undone(f64::from(field[i]), s.top) + add, s.top)', '(soft_ceiling_undone(f64::from(field[i]), s.top) + add)', UNIT),
 ('lay: may lower the ground', Y, 'field[i] = field[i].max(', 'field[i] = f32::MIN.max(', UNIT),
 ('lay: on a mean of the ground (the build the first check refused)', Y, [(HEAD, '    for &k in which {\n        let from = crate::gauss_blur(field, rows[k].r / 3.0, s.gw, s.gh, s.wrap);\n        // Where the foot'), ('soft_ceiling_undone(f64::from(field[i]), s.top)', 'soft_ceiling_undone(f64::from(from[i]), s.top)')], None, UNIT),
 ('lay: valleys filled to their shoulders (the build the second check refused; along the rows alone)', Y, [(HEAD, FILL), ('s.top) + add, s.top)', 's.top) + add + (shoulder(i) - f64::from(field[i])).clamp(0.0, add.max(0.0)), s.top)')], None, UNIT),
 ('the same, by the whole worlds', Y, [(HEAD, FILL), ('s.top) + add, s.top)', 's.top) + add + (shoulder(i) - f64::from(field[i])).clamp(0.0, add.max(0.0)), s.top)')], None, WORLD),
 ('lay: every cone on the ground before the first', Y, [(HEAD, '    let first = field.to_vec();\n' + HEAD), ('soft_ceiling_undone(f64::from(field[i]), s.top)', 'soft_ceiling_undone(f64::from(first[i]), s.top)')], None, UNIT),
 ('lay: youngest first', Y, HEAD, HEAD.replace('in which {', 'in which.iter().rev() {'), UNIT),
 ('check 2: the disc told the column, not its place past the date line', Y, 'f(y as usize * self.gw + x, d / e.r, (at as f64, y as f64));', 'f(y as usize * self.gw + x, d / e.r, (x as f64, y as f64));', UNIT),
 ('check 2: the last claim, not the largest (its survivor)', Y, 'marks[i] = marks[i].max(claim(e, t))', 'marks[i] = claim(e, t)', UNIT),
 ('check 2: a cone of 1 000 years is the youngest that waits', Y, 'e.years.is_some_and(|y| y < FRESH_YEARS)', 'e.years.is_some_and(|y| (1000.0..FRESH_YEARS).contains(&y))', UNIT),
 ('check 2: K10 without the early sea level', RL, 'under_top(p, early_sea, &mut ground);', '{ let _ = early_sea; under_top(p, None, &mut ground); }', ALL),
 ('check 2: the ground only where it lies lower', RL, '.filter(|(_, (f, g))| f != g)', '.filter(|(_, (f, g))| f > g)', ALL),
 ('check 2: the collapse by a table without the young ones', RL, 'collapse(p, sea_level, world_top, table, site, &mut ground,', 'let _ = table; collapse(p, sea_level, world_top, &others, site, &mut ground,', ALL),
 ('check 2: the ground not levelled', RL, 'LandFit::As(land_curve), &mut ground)', '{ let _ = land_curve; LandFit::As(None) }, &mut ground)', ALL),
 ('check 2: K8 forgets the rock under the lava', L, '= (col.rock_top[i], lava, g, 0.0);', '= (NO_LAYER, lava, g, 0.0);', LATE),
 ('check 2: K7 takes off only what is laid higher (its survivor)', L, '(f64::from(field[i]) - lift)', '(f64::from(field[i]) - lift.max(0.0))', LATE),
 # the disc, and lifting off (fault 2)
 ('disc: a row short in the south (the check\'s survivor b)', Y, '.min(self.gh as i64 - 1) {', '.min(self.gh as i64 - 2) {', UNIT),
 ('disc: a row short in the north', Y, '((e.cy - e.r) as i64).max(0)', '((e.cy - e.r) as i64).max(1)', UNIT),
 ('disc: the summit crater forgotten', Y, '(stamped_shape(e), e.kind)', '(e.kind.map(crate::edifice_shape), e.kind)', UNIT),
 ('lift: a dip left', Y, '(f64::from(raw[i]) - add) as f32', '(f64::from(raw[i]) - add.max(0.0)) as f32', UNIT),
 ('stamps: a cone the grid lost', Y, 'e.kind != Some(EdificeKind::Cinder) || !(law', 'e.kind.is_some() || !(law', UNIT),
 ('stamps: no scoria cone', Y, "e.kind != Some(EdificeKind::Cinder) || !(law && cull && cinder_floor_culled(self.cell_km))", 'e.kind != Some(EdificeKind::Cinder)', UNIT),
 ('marks: age-blind', Y, '((1.0 - t) * (1.0 - e.age)) as f32', '(1.0 - t) as f32', UNIT),
 ('marks: the young ones left in', Y, '!which.contains(k) && s.stamps(e)', 's.stamps(e)', UNIT),
 ('marks: a cone the grid lost', Y, '!which.contains(k) && s.stamps(e)', '!which.contains(k)', UNIT),
 # the curve of another field
 ('curve: As(None) fits its own', H, ' || matches!(fit, LandFit::As(None))', '', HYPS + LATE),
 ('curve: its own top', H, 'LandFit::As(Some(given)) => given.top,', 'LandFit::As(Some(_)) => land.iter().map(|&i| u(i)).fold(0.0, f64::max),', HYPS + LATE),
 ('curve: its own exponent', H, 'if let LandFit::As(Some(given)) = fit {', 'if let (LandFit::As(Some(given)), true) = (fit, false) {', HYPS + LATE),
 # how the stamps are told (K7, K8, K10)
 ('stamped: the date line forgotten', RL, 'wrap: p.world && p.seam_fit,\n        cell_km', 'wrap: false,\n        cell_km', LATE),
 ('stamped: a region goes round too', RL, 'wrap: p.world && p.seam_fit,\n        cell_km', 'wrap: true,\n        cell_km', LATE),
 ('stamped: another top', RL, 'top: f64::from(world_top),', 'top: 1.0,', LATE),
 ('stamped: the cell from the map\'s height (the check\'s survivor c)', RL, 'cell_km: p.map_width_km / p.gw as f64,\n        top', 'cell_km: p.map_width_km / p.gh as f64,\n        top', LATE),
 ('stamped: the age law turned round (the check\'s survivor d)', RL, 'model: edifice_model(p, || p.sea_level),', 'model: { let mut q = p.clone(); q.volc.age_weathering = !q.volc.age_weathering; edifice_model(&q, || p.sea_level) },', LATE),
 # K9
 ('K9: the switch ignored', RL, 'p.volc.young_after_ice && p.tect.orogen_relief)?', 'p.tect.orogen_relief)?', LATE),
 ('K9: the hard top too', RL, 'p.volc.young_after_ice && p.tect.orogen_relief)?', 'p.volc.young_after_ice)?', LATE),
 ('K9: for old volcanoes too', RL, 'if young_cones::held_back(rows, None, &stamped(p, 1.0)).is_empty() {', 'if rows.is_empty() {', LATE),
 ('K9: never levelled', RL, 'levelled: levels_land(p, sea.causal_sea).then(', 'levelled: false.then(', LATE),
 ('S12: levelled under a causal belt too', RL, '    p.hypsometry_earth && causal_sea.is_none()\n', '    p.hypsometry_earth && (causal_sea.is_none() || causal_sea.is_some())\n', [['-p', 'cartalith-engine', '--lib', 'belt_causal']]),
 ('S12: levelled with its switch off', RL, '    p.hypsometry_earth && causal_sea.is_none()\n', '    causal_sea.is_none()\n', [['-p', 'cartalith-engine', '--features', 'stage-trace', '--test', 'stage_reference', '--', '--ignored']]),
 ('K9: after the ceiling', EN, [('    let raw_land = relief::land_before_ceiling(p, &sea, volcano_trace.as_ref(), belt_weight.as_deref(), crater_relief.as_deref(), &field);\n', ''), ('    let (world_top, early_sea) = relief::ceiling(p, &sea, &mut field);\n', '    let (world_top, early_sea) = relief::ceiling(p, &sea, &mut field);\n    let raw_land = relief::land_before_ceiling(p, &sea, volcano_trace.as_ref(), belt_weight.as_deref(), crater_relief.as_deref(), &field);\n')], None, WORLD + GRAPH),
 # K10
 ('K10: what the collapse reached waits too', RL, 'young_cones::held_back(table, super_site, &s)', 'young_cones::held_back(table, None, &s)', LATE + WORLD),
 ('K10: by the table with S13\'s craters', RL, 'young_cones::take_off(&mut ground, &stood, &rows, &s);', 'young_cones::take_off(&mut ground, table, &rows, &s);', LATE),
 ('K10: taken off after the ceiling', RL, '    young_cones::take_off(&mut ground, &stood, &rows, &s);\n    under_top(p, early_sea, &mut ground);\n', '    under_top(p, early_sea, &mut ground);\n    young_cones::take_off(&mut ground, &stood, &rows, &s);\n', LATE),
 ('K10: no ceiling', RL, '    under_top(p, early_sea, &mut ground);\n    if', '    if', LATE),
 ('K10: spared where a young one stood', RL, 'young_cones::marks_without(&stood, &rows, &s)', 'young_cones::marks_without(&stood, &[], &s)', LATE),
 ('K10: the old ones not spared', RL, 'young_cones::marks_without(&stood, &rows, &s)', 'vec![0f32; p.gw * p.gh]', LATE),
 ('K10: the belts not spared', RL, 'level_with_belts(p, sea_level, belt_weight.as_deref(), &marks, crater_relief.as_deref(), LandFit::As(land_curve), &mut ground);', 'level_with_belts(p, sea_level, None, &marks, crater_relief.as_deref(), LandFit::As(land_curve), &mut ground);', LATE),
 ('K10: the craters levelled too', RL, 'level_with_belts(p, sea_level, belt_weight.as_deref(), &marks, crater_relief.as_deref(), LandFit::As(land_curve), &mut ground);', 'level_with_belts(p, sea_level, belt_weight.as_deref(), &marks, None, LandFit::As(land_curve), &mut ground);', LATE),
 ('K10: a curve of its own', RL, 'LandFit::As(land_curve), &mut ground', 'LandFit::Own { refit_free: false }, &mut ground', LATE),
 ('K10: no calderas', RL, '    cut_calderas(p, world_top, &mut others, &mut ground);\n', '    let _ = &mut others;\n', LATE),
 ('K10: the young ones\' craters too', RL, 'filter(|(k, _)| !rows.contains(k)).map(|(_, e)| *e).collect();\n    cut_calderas', 'map(|(_, e)| *e).collect();\n    cut_calderas', LATE),
 ('K10: no collapse', RL, '    if let Some(site) = super_site {\n        // The marks are S13', '    if let (Some(site), true) = (super_site, false) {\n        // The marks are S13', LATE + WORLD),
 ('K10: not handed on', EN, '        young_ground: young_ground.as_ref(),\n', '        young_ground: None,\n', WORLD),
 ('K7: the lift left on', L, '((f64::from(field[i]) - lift) as f32).max(0.0)', '(f64::from(field[i]) as f32 - 0.0 * lift as f32).max(0.0)', LATE),
 ('K7: under nothing', L, '((f64::from(field[i]) - lift) as f32).max(0.0)', '(f64::from(field[i]) - lift) as f32', LATE),
 ('collapse: the ring without its bites', V, '<= 1.0 + SCALLOP_DEPTH.1 + RIM_ROUGH', '<= 1.0', UNIT),
 ('collapse: turned the wrong way', V, 'js_hypot((dx * ca + dy * sa) / self.a, (-dx * sa + dy * ca) / self.b) <=', 'js_hypot((dx * ca - dy * sa) / self.a, (dx * sa + dy * ca) / self.b) <=', UNIT),
 ('collapse: the far side of the planet', V, 'let x = planet.map_or(x, |gw| crate::volcano_attr::beside(x, self.cx, gw));', 'let _ = planet;', UNIT),
 ('ceiling undone: an infinity at the top', O, '.min(1.0 - f64::from(f32::EPSILON));', '.min(1.0);', UNIT),
 ('ceiling undone: twice as high', O, '(top - k) * 0.5 * js_log(', '(top - k) * js_log(', UNIT),
 ('ceiling undone: under the knee', O, '    if v <= k {\n        return v;\n    }\n    let squeezed', '    if v <= 0.0 {\n        return v;\n    }\n    let squeezed', UNIT),
 ('fresh: a tenth as long', A, 'FRESH_YEARS: f64 = 10_000.0;', 'FRESH_YEARS: f64 = 1_000.0;', UNIT),
 ('K7: the lava left on the land', L, '(col.rock_sub[i], NO_LAYER, f32::NAN);', '(col.rock_top[i], col.rock_sub[i], col.contact[i]);', LATE),
 ('K7: the contact left', L, '(col.rock_sub[i], NO_LAYER, f32::NAN);', '(col.rock_sub[i], NO_LAYER, col.contact[i]);', LATE),
 ('K7: the layer under it left', L, '(col.rock_sub[i], NO_LAYER, f32::NAN);', '(col.rock_sub[i], col.rock_sub[i], f32::NAN);', LATE),
 ('K8: soil on fresh lava', L, '(col.rock_top[i], lava, g, 0.0);', '(col.rock_top[i], lava, g, col.regolith[i]);', LATE),
 ('K8: the contact at the surface', L, '(col.rock_top[i], lava, g, 0.0);', '(col.rock_top[i], lava, field[i].max(g), 0.0);', LATE),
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
    c = run(UNIT + HYPS + LATE + WORLD + GRAPH); say(f'control: {"green" if c[0] == "SURVIVED" else c}')
    assert c[0] == 'SURVIVED'
for name, file, old, new, tests in M:
    if first and name != first: continue
    first = None
    if only and name not in only: continue
    path = f'{root}/{file}'
    raw = open(path, 'rb').read()
    t = raw.decode('utf-8'); crlf = '\r\n' in t; t = t.replace('\r\n', '\n')
    k = t.rfind('\n#[cfg(test)]\n') if file != EN else 0; t, tail = (t[:k], t[k:]) if k > 0 else (t, '')  # the code, not its tests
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

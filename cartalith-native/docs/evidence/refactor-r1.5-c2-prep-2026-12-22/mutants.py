"""The C-2 preparation's mutants, at least one per numbered item, and the four of the T8 verification that survived there. Each edits sources (exact literal, one occurrence, bytes, restored in
`finally`, hash checked), runs what should catch it, and must turn it red against a control that is green.
  mutants.py <crate dir> <stage_graph test exe> graph|build [name part]
`graph`: the graph test reads the sources and the text file when it runs, so nothing is built; `regen` first rewrites the graph
file, as someone would who regenerates it unread. `build`: rebuilds the engine (debug) and runs the named tests."""
import hashlib, os, re, subprocess, sys
R, EXE, KIND = sys.argv[1] + '/', sys.argv[2], sys.argv[3]
ONLY = sys.argv[4] if len(sys.argv) > 4 else ''
LIB, TAILS, GRAPH, CARVE, PASSES, LATE, SUBS = 'src/lib.rs', 'src/tails.rs', 'tests/stage_graph.txt', 'src/stages/carve.rs', 'src/stages/passes.rs', 'src/stages/late.rs', 'src/stages/substrate.rs'
C = 'pub(crate) fn tail_causal('  # edits of TAILS marked `causal` act on the text from here on, the others on the text before it
RES = '    let resistance_field = relief::resistance(p, window, &base_raw, &age_field, &plate_id, &plates);\n'
REL = '    let OrogenRelief { orogen_belt, belt_weight, cb7_rock } =\n        relief::orogen_relief(p, oro, &stress, belt_rock.as_ref(), belt_env, &mut field);\n'
KINDS = '    late::late_kinds(p, s.sea_level, s.world_top, &st.rainfall, chan, &mut st.volcanoes, &mut st.field);\n'
BASALT = '    late::flood_basalt_row(p, s.sea_level, s.base_raw, &st.field, &mut st.volcanoes);\n'
TIDAL = '    passes::tidal_flats(p, s.sea_level, &mut st.field);\n'
HILL = '    passes::hillslope_pass(p, s.world_top, &mut st.field);\n'
DRY = '    late::dry_active_craters(p, s.sea_level, st.volcanoes.as_ref(), &mut st.field);\n'
BENCH = '    late::lava_benches(p, s.sea_level, st.volcanoes.as_ref(), &mut st.field);\n'
G, B = 'graph', 'build'
WORLDS = ['--test', 'stage_reference', '--', '--ignored', 'stage_reference_worlds']
INV = ['--test', 'stage_reference', '--', 'invariants']
# (name, kind, regenerate the graph file, [(file, 'reference' | 'causal' | '', old, new)], tests to build and run)
M = [
 ('1 a broken order rule: resistance put back behind the relief, graph file regenerated', G, 1, [(LIB, '', RES + REL, REL + RES)], None),
 ('1 a rule turned round in the text', G, 0, [(GRAPH, '', 'S7 resistance < S6 orogen relief', 'S6 orogen relief < S7 resistance')], None),
 ('2 the flood basalt row ahead of the late kinds, graph file regenerated', G, 1, [(TAILS, 'reference', KINDS + BASALT, BASALT + KINDS)], None),
 ('2 the same, on a run world', B, 0, [(TAILS, 'reference', KINDS + BASALT, BASALT + KINDS)], INV),
 ('3 the ice given both of its places', G, 0, [(TAILS, 'reference', 'Here(s.rock.on)', 'Here(true)')], None),
 ('3 the same, on the reference worlds', B, 0, [(TAILS, 'reference', 'Here(s.rock.on)', 'Here(true)')], WORLDS),
 ('3 S18 never computed', B, 0, [(LIB, '', 'Here(!p.carve_rivers || force_precarve_flow)', 'Here(false)')], INV),
 ('3 the clamp loses its toggle to a driver condition', G, 1, [(TAILS, 'reference', '    passes::erode_finish_clamp(p, s.world_top, &mut st.field);\n', '    if p.passes.any() {\n        passes::erode_finish_clamp(p, s.world_top, &mut st.field);\n    }\n')], None),
 ('4 the refresh after the passes given another tilt', B, 0, [(TAILS, 'reference', '    passes::passes_refresh(\n        p,\n        s.sea_level,\n        s.routing,\n', '    let other = crate::stages::Routing { tilt: cartalith_hydrology::FillTilt::Breadth, ..crate::stages::Routing::of(p) };\n    passes::passes_refresh(\n        p,\n        s.sea_level,\n        &other,\n')], WORLDS),
 ('4 the refresh made conditional on something else', G, 0, [(PASSES, '', '    if p.passes.any() {\n        refresh_climate_routed(', '    if p.passes.glacial {\n        refresh_climate_routed(')], None),
 ('5 an allowance that names C-1, which has landed', G, 0, [(GRAPH, '', 'river <- field | causal | C-2 |', 'river <- field | causal | C-1 |')], None),
 ('5 an allowance that names C-9, which does not exist', G, 0, [(GRAPH, '', 'river <- field | causal | C-2 |', 'river <- field | causal | C-9 |')], None),
 ('5 an allowance of the reference order that names a step', G, 0, [(GRAPH, '', 'river <- field | reference | stays |', 'river <- field | reference | C-2 |')], None),
 ('5 a stage call under a condition that is no named gate, graph file regenerated', G, 1, [(TAILS, 'causal', TIDAL, '    if p.passes.tidal_flats {\n    ' + TIDAL + '    }\n')], None),
 ('5 a stage call in a loop, graph file regenerated', G, 1, [(TAILS, 'causal', HILL, '    for _ in 0..2 {\n    ' + HILL + '    }\n')], None),
 ('6 a pass dropped from the second driver, graph file regenerated', G, 1, [(TAILS, 'causal', TIDAL, '')], None),
 ('6 the same, on the reference worlds', B, 0, [(TAILS, 'causal', TIDAL, '')], WORLDS),
 ('6 a stage reads the switch', G, 0, [(PASSES, '', '    if q.tidal_flats {', '    if q.tidal_flats && !p.causal_tail {')], None),
 ('V1 S19h runs the ocean currents when they are switched off (survived the T8 verification)', B, 0, [(CARVE, '', '    if p.climate.currents {', '    if p.climate.currents || p.carve_rivers {')], WORLDS),
 ('V2 on the GPU, S4c is handed the warp exchanged (survived then)', B, 0, [(SUBS, '', '&plate_x, &plate_y, warp_x, warp_y, world)', '&plate_x, &plate_y, warp_y, warp_x, world)')], WORLDS),
 ('V3 on the GPU, S4g does not record that its blur ran (survived then)', B, 0, [(SUBS, '', '                gpu_stages_used.push("base_field_blur".to_string());\n', '')], WORLDS),
 ('V7 the lava benches ahead of the dry craters, graph file regenerated (survived then)', G, 1, [(TAILS, 'reference', DRY + BENCH, BENCH + DRY)], None),
 ('7 the coast hold lifts nothing', B, 0, [(LATE, '', '            *h = lift;\n', '            let _ = (h, lift);\n')], INV),
]
def src(t): return t.replace('\r\n', '\n')
env = {**os.environ, 'CARGO_MANIFEST_DIR': R}
def graph(**e):
    r = subprocess.run([EXE], cwd=R, env={**env, **e}, capture_output=True, text=True, encoding='utf-8', errors='replace')
    assert 'test result' in r.stdout, r.stderr[-500:]
    return re.findall(r'(?m)^test (\S+)(?: - should panic)? \.\.\. FAILED', r.stdout)
def build(args):
    r = subprocess.run(['cargo', 'test', '-j', '4', '-p', 'cartalith-engine', *args], cwd=R, capture_output=True, text=True, encoding='utf-8', errors='replace')
    if 'test result' not in r.stdout: return ['BUILD ERROR ' + re.search(r'(?m)^error.*', r.stderr)[0]]
    return re.findall(r'(?m)^test (\S+)(?: - should panic)? \.\.\. FAILED', r.stdout)
RUN = [m for m in M if m[1] == KIND and ONLY in m[0]]
def control(when):
    c = graph() if KIND == G else sum((build(a) for a in (WORLDS, INV) if any(m[4] == a for m in RUN)), [])
    print(f'control {when}: red = {c}', flush=True); assert not c
control('before'); left = 0
for name, kind, regen, edits, args in RUN:
    files = {f for f, *_ in edits} | {GRAPH}
    orig = {f: open(R + f, 'rb').read() for f in files}
    try:
        for f, where, old, new in edits:
            b = open(R + f, 'rb').read(); t = src(b.decode()); at = t.find(C) if f == TAILS else 0
            assert at >= 0
            a, z = (t[:at], t[at:]) if where == 'causal' else ('', t) if f != TAILS else (t[at:], t[:at])
            assert z.count(old) == 1, (name, z.count(old))
            z = z.replace(old, new); t = z + a if where == 'reference' else a + z
            open(R + f, 'wb').write((t.replace('\n', '\r\n') if b'\r\n' in b else t).encode())
        if regen: graph(STAGE_GRAPH_WRITE='1')
        red = graph() if kind == G else build(args)
    finally:
        for f, b in orig.items(): open(R + f, 'wb').write(b)
    assert all(hashlib.sha256(open(R + f, 'rb').read()).digest() == hashlib.sha256(b).digest() for f, b in orig.items())
    dead = red and not red[0].startswith('BUILD'); left += not dead
    print('KILLED  ' if dead else 'SURVIVED', name, '--', ', '.join(red), flush=True)
control('after'); print(f'{len(RUN)} {KIND} mutants, {left} not killed')

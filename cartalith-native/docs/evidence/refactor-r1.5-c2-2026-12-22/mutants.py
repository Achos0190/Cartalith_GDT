"""C-2's mutants: one at least for each invariant (I-1 to I-4, I-8 to I-10), and for the maars, fault 10, the switch and the
recompute. The frame is `refactor-r1.5-c2-prep-2026-12-22/mutants.py`'s: each edits sources (exact literal, one occurrence, bytes, restored in
`finally`, hash checked), runs what should catch it, and must turn it red against a control that is green.
  mutants.py <crate dir> <stage_graph test exe> graph|build [name part]
`graph`: the graph test reads the sources and the text file when it runs, so nothing is built; `regen` first rewrites the graph
file, as someone would who regenerates it unread. `build`: rebuilds the engine (debug) and runs the named tests."""
import hashlib, os, re, subprocess, sys
R, EXE, KIND = sys.argv[1] + '/', sys.argv[2], sys.argv[3]
ONLY = sys.argv[4] if len(sys.argv) > 4 else ''
LIB, TAILS, GRAPH, CARVE, PASSES, LATE, SUBS = 'src/lib.rs', 'src/tails.rs', 'tests/stage_graph.txt', 'src/stages/carve.rs', 'src/stages/passes.rs', 'src/stages/late.rs', 'src/stages/substrate.rs'
C = 'pub(crate) fn tail_causal('  # edits of TAILS marked `causal` act on the text from here on, the others on the text before it
HOLD = '    late::coast_hold(p, s.sea_level, land_at_remap, &mut st.field);\n'
GATE = '    crate::progress::advance(crate::progress::HYDROLOGY);\n    if p.carve_rivers {\n'
LAST = '    // Today\'s climate, on the land as it is returned, on every world (I-3).\n'
VELO = '    passes::velocity_pass(p, s.sea_level, &st.rainfall, &mut st.field);\n'
ICE = '    passes::glacial_pass(\n        p,\n        Here(true),\n'
K1 = '    passes::climate_on_eroded(\n        p,\n        s.sea_level,\n        s.routing,\n        s.climate_params,\n        s.weather_params,\n        &st.field,\n        &mut st.temperature,\n        &mut st.rainfall,\n        &mut st.flow_discharge,\n    );\n'
K6 = K1.replace('climate_on_eroded', 'closing_refresh')
BASALT = '    late::flood_basalt_row(p, s.sea_level, s.base_raw, &st.field, &mut st.volcanoes);\n'
KINDS = '    late::late_kinds(p, s.sea_level, s.world_top, &st.rainfall, water.as_deref(), &mut st.volcanoes, &mut st.field);\n'
FILL = '    late::edifice_pit_fill(p, s.volcanic_field, &mut st.field);\n'
BREACH = '    late::late_belt_breach(p, s.sea_level, s.causal_sea, orogen_belt, s.volcanic_field, &mut st.field);\n'
CARVE = '        let river = carve::river_carve(p, s.sea_level, &s.rock, traced, &mut st.geology, &mut st.field);\n'
LITH = '        carve::carve_lithology(uncut, &st.field, &mut st.resistance_field);\n'
HILL = '    passes::hillslope_pass(p, s.world_top, &mut st.field);\n'
SUPER = 'late::supervolcano_row(p, s.sea_level, s.super_site, &mut st.volcanoes);\n'
DISP = 'let tail = if p.causal_tail { tails::tail_causal } else { tails::tail_reference };'
G, B = 'graph', 'build'
WORLDS = ['--test', 'stage_reference', '--', '--ignored', 'stage_reference_worlds']
INV = ['--test', 'stage_reference', '--', 'invariants']
C_ = 'causal'
# (name, kind, regenerate the graph file, [(file, 'reference' | 'causal' | '', old, new)], tests to build and run)
M = [
 ('I-1 and I-10 the coast hold behind the carve, regenerated', G, 1, [(TAILS, C_, HOLD, ''), (TAILS, C_, LAST, HOLD + LAST)], None),
 ('I-2 the belt breach behind the carve, on a run world', B, 0, [(TAILS, C_, BREACH, ''), (TAILS, C_, LAST, BREACH + LAST)], INV),
 ('I-3 the closing refresh inside the carve gate, regenerated', G, 1, [(TAILS, C_, K6, ''), (TAILS, C_, LITH, LITH + K6)], None),
 ('I-3 the closing refresh under a toggle in its body', G, 0, [(PASSES, '', '    refresh_climate_routed(p, sea_level, routing, field, climate_params, weather_params, temperature, rainfall, flow_discharge);\n    cartalith_terrain::stage_trace!("generate_terrain_inner", "K6', '    if p.passes.any() {\n        refresh_climate_routed(p, sea_level, routing, field, climate_params, weather_params, temperature, rainfall, flow_discharge);\n    }\n    cartalith_terrain::stage_trace!("generate_terrain_inner", "K6')], None),
 ('I-3 the same, on a run world with no pass on', B, 0, [(PASSES, '', '    refresh_climate_routed(p, sea_level, routing, field, climate_params, weather_params, temperature, rainfall, flow_discharge);\n    cartalith_terrain::stage_trace!("generate_terrain_inner", "K6', '    if p.passes.any() {\n        refresh_climate_routed(p, sea_level, routing, field, climate_params, weather_params, temperature, rainfall, flow_discharge);\n    }\n    cartalith_terrain::stage_trace!("generate_terrain_inner", "K6')], INV),
 ('I-4 the velocity pass between the climate and the ice, regenerated', G, 1, [(TAILS, C_, VELO, ''), (TAILS, C_, ICE, VELO + ICE)], None),
 ('I-4 no climate before the ice, regenerated', G, 1, [(TAILS, C_, K1, '')], None),
 ('I-8 the basalt row ahead of the late kinds, regenerated', G, 1, [(TAILS, C_, BASALT, ''), (TAILS, C_, KINDS, BASALT + KINDS)], None),
 ('I-8 the same, on a run world', B, 0, [(TAILS, C_, BASALT, ''), (TAILS, C_, KINDS, BASALT + KINDS)], INV),
 ('I-9 the pit fill moved in the reference order, regenerated', G, 1, [(TAILS, 'reference', FILL, ''), (TAILS, 'reference', '    ' + SUPER, '    ' + SUPER + FILL)], None),
 ('I-10 the coast hold lifts nothing', B, 0, [(LATE, '', '            *h = lift;\n', '            let _ = (h, lift);\n')], INV),
 ('the hillslope pass behind the carve, regenerated', G, 1, [(TAILS, C_, HILL, ''), (TAILS, C_, LAST, HILL + LAST)], None),
 ('the ice lost from the causal order, regenerated', G, 1, [(TAILS, C_, 'Here(true)', 'Here(false)')], None),
 ('maars: the rivers traced over them', B, 0, [(TAILS, C_, '&st.rainfall, &st.geology, &land);\n        drop(land);', '&st.rainfall, &st.geology, &st.field);\n        drop(land);')], INV),
 ('maars: sited with no water known', B, 0, [(TAILS, C_, 'water.as_deref(), &mut st.volcanoes', 'None, &mut st.volcanoes')], INV),
 ('fault 10: the resistance left as it was before the carve', B, 0, [(TAILS, C_, LITH, '        let _ = &uncut;\n')], WORLDS),
 ('fault 10: the update ahead of the carve, regenerated', G, 1, [(TAILS, C_, CARVE + LITH, LITH + CARVE)], None),
 ('the two orders exchanged at the switch', B, 0, [(LIB, '', DISP, DISP.replace('p.causal_tail', '!p.causal_tail'))], WORLDS),
 ('a recompute that differs from the closing refresh: K6 is S19h', B, 0, [(TAILS, C_, 'passes::closing_refresh(', 'carve::postcarve_refresh(')], INV),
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

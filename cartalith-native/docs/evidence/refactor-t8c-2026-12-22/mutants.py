"""T8-c's mutants of the stage graph. `stage_graph` reads the sources and the text files when it runs, so each mutant edits one
literal (exactly one occurrence, bytes, restored in `finally`, hash checked) and runs the built test binary again: no build. (`a_live_world_follows_the_graph` runs the code as built, so it goes red
when the mutated text no longer describes that.)
Usage: mutants.py <crate dir> <stage_graph test exe>. Prints which tests went red."""
import hashlib, os, re, subprocess, sys
R, EXE = sys.argv[1] + '/', sys.argv[2]
LIB, CARVE, PASSES, GRAPH, REC = 'src/lib.rs', 'src/stages/carve.rs', 'src/stages/passes.rs', 'tests/stage_graph.txt', 'tests/fixtures/stage_reference.txt'
PIT = '    late::edifice_pit_fill(p, &volcanic_field, &mut st.field);\n'
BREACH = '    late::late_belt_breach(p, sea_level, sea.causal_sea, orogen_belt, &volcanic_field, &mut st.field);\n'
HILL = '    threshold_hillslope(p, s.sea_level, &s.rock, &mut st.geology, &mut st.field);\n'
KARST = '    karst(p, s.sea_level, &s.rock, &st.rainfall, &mut st.geology, &mut st.field);\n'
TRACE = 'let traced = river_trace(p, s.sea_level, s.routing, &s.rock, &st.rainfall, &st.geology, &st.field);'
SEA = '    let sea_level = relief::settle_sea_level(p, &sea, early_sea, &field);\n'
REFRESH = '    refresh_climate(p, sea_level, field, climate_params, weather_params, temperature, rainfall, flow_discharge);\n'
ALLOW = '    impact_field <- field | stays |'
M = [  # (name, regenerate the graph file first, [(file, old, new)])
 ('swap S21 and S22', 0, [(LIB, PIT + BREACH, BREACH + PIT)]),
 ('swap S21 and S22 and regenerate the graph file unread', 1, [(LIB, PIT + BREACH, BREACH + PIT)]),
 ('swap S19b and S19c', 0, [(CARVE, HILL + KARST, KARST + HILL)]),
 ('the river trace also reads the stale discharge', 0, [(CARVE, TRACE, TRACE.replace('&st.rainfall,', '&st.rainfall, &st.flow_discharge,')),
   (CARVE, 'fn river_trace(\n    p: &WorldParams,\n    sea_level: f64,\n    routing: &Routing,\n    rock: &RockContext,\n    rainfall: &[f32],\n', 'fn river_trace(\n    p: &WorldParams,\n    sea_level: f64,\n    routing: &Routing,\n    rock: &RockContext,\n    rainfall: &[f32],\n    _d: &[f32],\n')]),
 ('drop a write: the tidal flats write into a copy', 0, [(PASSES, 'tidal_flats(p, s.sea_level, &mut st.field);', 'tidal_flats(p, s.sea_level, &mut st.field.clone());')]),
 ('drop a write: S20b no longer rewrites the resistance', 0, [(PASSES, '&st.temperature, &mut st.geology, &mut st.resistance_field, &mut st.field);', '&st.temperature, &mut st.geology, &st.resistance_field, &mut st.field);'),
   (PASSES, '    geology: &mut Geology,\n    resistance_field: &mut [f32],\n    field: &mut Vec<f32>,\n', '    geology: &mut Geology,\n    resistance_field: &[f32],\n    field: &mut Vec<f32>,\n')]),
 ('drop a stage: no edifice pit fill', 0, [(LIB, PIT, '')]),
 ('a dead allowance', 0, [(GRAPH, ALLOW, '    base_raw <- field | C-2 | nothing needs this line at all\n' + ALLOW)]),
 ('an allowance removed', 0, [(GRAPH, '    river <- field | C-2 |', '    # river <- field | C-2 |'.replace('    #', '#'))]),
 ('an allowance that names no step', 0, [(GRAPH, ALLOW, ALLOW.replace('stays', 'later'))]),
 ('S20i refreshes only sometimes', 0, [(PASSES, REFRESH, '    if p.passes.glacial {\n    ' + REFRESH + '    }\n')]),
 ('the sea level is solved twice (I-5)', 0, [(LIB, SEA, SEA + SEA)]),
 ('a recorded world printed two rows the other way round', 0, 'swap-record'),
]
env = {**os.environ, 'CARGO_MANIFEST_DIR': R}
def tests(**e):
    r = subprocess.run([EXE], cwd=R, env={**env, **e}, capture_output=True, text=True, encoding='utf-8', errors='replace')
    return re.findall(r'(?m)^test (\S+) \.\.\. FAILED', r.stdout)
c = tests(); print('control: red =', c, flush=True); assert not c, 'the control must be green'
for name, regen, edits in M:
    if edits == 'swap-record':
        L = open(R + REC, encoding='utf-8', newline='').read().split('\n'); i = next(k for k, l in enumerate(L) if '|S21 ' in l)
        nl = '\n'; edits = [(REC, None, nl.join(L[:i] + [L[i + 1], L[i]] + L[i + 2:]))]
    files = {f for f, *_ in edits} | ({GRAPH} if regen else set())
    orig = {f: open(R + f, 'rb').read() for f in files}
    try:
        for f, old, new in edits:
            b = open(R + f, 'rb').read(); crlf = b'\r\n' in b; t = b.decode().replace('\r\n', '\n')
            if old is None: t = new.replace('\r\n', '\n')
            else:
                assert t.count(old) == 1, (name, f, t.count(old)); t = t.replace(old, new)
            open(R + f, 'wb').write((t.replace('\n', '\r\n') if crlf else t).encode())
        if regen: tests(STAGE_GRAPH_WRITE='1')
        red = tests()
    finally:
        for f, b in orig.items(): open(R + f, 'wb').write(b)
    assert all(hashlib.sha256(open(R + f, 'rb').read()).digest() == hashlib.sha256(b).digest() for f, b in orig.items())
    print(('KILLED  ' if red else 'SURVIVED'), name, '--', ', '.join(red), flush=True)
c = tests(); print('control after: red =', c); assert not c

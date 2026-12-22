"""Mutants of the scan as the review of the preparation asked for it. The frame is `refactor-r1.5-c2-prep-2026-12-22/mutants.py`'s: each edits sources (exact literal, one occurrence, bytes, restored in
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
CO = '        carve::coastal(p, s.sea_level, s.routing, &s.rock, &st.rainfall, &mut st.geology, &mut st.field);\n'
MK = '        crate::progress::advance(crate::progress::EROSION);\n'
M = [
 ('an else-if after the gate, with a kernel in it, regenerated', G, 1, [(TAILS, 'reference', '    } else {\n        // No carve pass', '    } else if p.world { cartalith_erosion::anything(&mut st.field); } else {\n        // No carve pass')], None),
 ('work inside an argument, regenerated', G, 1, [(TAILS, 'reference', CO, CO.replace('s.sea_level', 's.sea_level + f64::from(st.rainfall[0])'))], None),
 ('a changed copy of an input, regenerated', G, 1, [(TAILS, 'reference', CO, CO.replace('&st.rainfall', '&st.rainfall.iter().zip(&st.temperature).map(|(a, b)| a * b).collect::<Vec<_>>()'))], None),
 ('the Erosion mark moved behind the light block', G, 0, [(TAILS, 'reference', MK + '        carve::light_block(p, s, st);\n', '        carve::light_block(p, s, st);\n' + MK)], None),
 ('the tail handed no belt, regenerated', G, 1, [(LIB, '', 'tail(p, &settled, orogen_belt, land_at_remap, &mut st);', 'tail(p, &settled, None, land_at_remap, &mut st);')], None),
 ('S13 behind the first drainage in the rules', G, 0, [(GRAPH, '', 'S13 old volcano kinds < S16 priming drainage', 'S16 priming drainage < S13 old volcano kinds')], None),
 ('a rule lost', G, 0, [(GRAPH, '', '    S15 construction < S19a light stream power | both | the relief the rocks build stands before rivers wear it (GF-11)\n', '')], None),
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

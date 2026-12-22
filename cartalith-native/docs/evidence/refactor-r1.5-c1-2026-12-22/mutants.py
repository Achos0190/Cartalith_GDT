"""C-1's mutants. `stage_graph` reads the source and the text files when it runs, so no build is needed: each edits the source
(exact literal, one occurrence, bytes, restored in `finally`, hash checked) and runs the built test again.
  mutants.py <crate dir> <stage_graph test exe, feature off>"""
import hashlib, os, re, subprocess, sys
R, EXE = sys.argv[1] + '/', sys.argv[2]
LIB, GRAPH = 'src/lib.rs', 'tests/stage_graph.txt'
RES = '    let resistance_field = relief::resistance(p, window, &base_raw, &age_field, &plate_id, &plates);\n'
REL = '    let OrogenRelief { orogen_belt, belt_weight, cb7_rock } =\n        relief::orogen_relief(p, oro, &stress, belt_rock.as_ref(), belt_env, &mut field);\n'
M = [('the call put back behind S6, graph file unchanged', 0, RES + REL, REL + RES),
     ('the call put back and the graph file regenerated unread (the recorded worlds must catch it)', 1, RES + REL, REL + RES)]
env = {**os.environ, 'CARGO_MANIFEST_DIR': R}
def tests(**e):
    r = subprocess.run([EXE], cwd=R, env={**env, **e}, capture_output=True, text=True, encoding='utf-8', errors='replace')
    assert 'test result' in r.stdout, r.stderr[-500:]
    return re.findall(r'(?m)^test (\S+) \.\.\. FAILED', r.stdout)
c = tests(); print('control: red =', c, flush=True); assert not c
for name, regen, old, new in M:
    orig = {f: open(R + f, 'rb').read() for f in (LIB, GRAPH)}
    try:
        b = orig[LIB]; t = b.decode().replace('\r\n', '\n'); assert t.count(old) == 1, name
        t = t.replace(old, new); open(R + LIB, 'wb').write((t.replace('\n', '\r\n') if b'\r\n' in b else t).encode())
        if regen: tests(STAGE_GRAPH_WRITE='1')
        red = tests()
    finally:
        for f, b in orig.items(): open(R + f, 'wb').write(b)
    assert all(hashlib.sha256(open(R + f, 'rb').read()).digest() == hashlib.sha256(b).digest() for f, b in orig.items())
    print('KILLED  ' if red else 'SURVIVED', name, '--', ', '.join(red), flush=True)
c = tests(); print('control after: red =', c); assert not c

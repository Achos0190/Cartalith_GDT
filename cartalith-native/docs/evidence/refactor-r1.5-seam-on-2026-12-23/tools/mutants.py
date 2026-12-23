"""The switch-on's mutants: each put in once, its test must turn red, the source is restored in `finally`.  mutants.py <workspace> [number of one]"""
import subprocess, sys
W = sys.argv[1] + '/crates/cartalith-godot/src/'; P = 'params.rs'
M = [(P, '    p.seam_fit = true;\n', ''), (P, '    p.largest_sea_open = true;\n', ''),
 (P, '"volc.age_weathering", "gen.seam_fit", "gen.largest_sea_open"];\n\n/// Puts', '"volc.age_weathering", "gen.largest_sea_open"];\n\n/// Puts'),
 (P, '"volc.age_weathering", "gen.seam_fit", "gen.largest_sea_open"];\n\n/// Puts', '"volc.age_weathering", "gen.seam_fit"];\n\n/// Puts'),
 (P, 'set_fn: |p, v| p.largest_sea_open = v != 0.0 }', 'set_fn: |p, v| p.seam_fit = v != 0.0 }'),
 (P, 'get_fn: |p| Value::Bool(p.seam_fit)', 'get_fn: |p| Value::Bool(p.largest_sea_open)'),
 (P, 'pub const LOADS_WHEN_ABSENT: &[(&str, Value)] = &[\n', 'pub const LOADS_WHEN_ABSENT: &[(&str, Value)] = &[\n    ("gen.seam_fit", Value::Bool(false)),\n'),
 ('param_catalogue.rs', '    "gen.seam_fit",\n', '')]
def run():
    r = subprocess.run(['cargo', 'test', '-j', '3', '--no-fail-fast', '-p', 'cartalith-godot', '--test', 'params_mapping', '--test', 'params_it', '--', '--test-threads', '3'], cwd=sys.argv[1], capture_output=True, text=True, encoding='utf-8', errors='replace')
    if 'test result:' not in r.stdout: return 'DOES NOT BUILD ' + r.stderr[-600:]
    return 'green' if r.returncode == 0 else 'red: ' + ', '.join(sorted({l.split(' ')[1].split('::')[-1] for l in r.stdout.split('\n') if l.startswith('---- ')}))
print('control', run(), flush=True)
for f, a, b in M if len(sys.argv) < 3 else [M[int(sys.argv[2])]]:
    o = open(W + f, 'rb').read(); s = o.decode().replace('\r\n', '\n'); assert s.count(a) == 1, (f, s.count(a), a)
    try: open(W + f, 'wb').write(s.replace(a, b).encode()); r = run()
    finally: open(W + f, 'wb').write(o)
    print('KILLED  ' if r.startswith('red') else 'SURVIVED', f, '|', ' '.join(a.split())[-70:], '>', ' '.join(b.split())[-70:], '|', r, flush=True)

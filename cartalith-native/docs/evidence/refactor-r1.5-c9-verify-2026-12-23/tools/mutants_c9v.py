"""C-9 verifier's four mutants, none of the builder's sixteen: each put in once, the lane's tests (terrain `caldera`, engine `caldera_sea`, `stages::relief`) must turn red,
the source restored byte for byte in `finally`.   mutants_c9v.py <workspace>   (CARGO_TARGET_DIR and RAYON_NUM_THREADS from the environment)"""
import subprocess, sys
W = sys.argv[1] + '/crates/'; K, S = 'cartalith-terrain/src/volcano_kinds.rs', 'cartalith-engine/src/'
TT, ET, RT = ['-p', 'cartalith-terrain', '--lib', 'caldera'], ['-p', 'cartalith-engine', '--test', 'engine_it', 'caldera_sea'], ['-p', 'cartalith-engine', '--lib', 'stages::relief']
M = [
 # 1 the supervolcano's own floor is never looked for (a cone's still is)
 (S + 'stages/relief.rs', 'calderas_below_the_sea(gw, gh, field, &before, &t.edifices, super_site.as_ref(), sea_level, wrap)', 'calderas_below_the_sea(gw, gh, field, &before, &t.edifices, None, sea_level, wrap)', [ET, RT]),
 # 2 the deepest floor of the world is read from the ground before the collapse, not the ground after it
 (K, 'floors.iter().map(|f| depth(field[f.0])).fold(0.0, f64::max)', 'floors.iter().map(|f| depth(f.1)).fold(0.0, f64::max)', [TT, ET]),
 # 3 the depth law runs in the wrong unit: metres per height unit without the share of the range above the sea
 (S + 'stages/late.rs', 'settle_calderas(field, caldera_floors, sea_level, p.peak_m / (1.0 - sea_level).max(1e-6))', 'settle_calderas(field, caldera_floors, sea_level, p.peak_m)', [ET, RT]),
 # 4 a turned supervolcano ellipse is searched only as far south as its short half-axis
 (K, '(cy + a).floor().clamp(0.0, gh as f64 - 1.0) as usize', '(cy + b).floor().clamp(0.0, gh as f64 - 1.0) as usize', [TT, ET]),
]
def run(t):
    r = subprocess.run(['cargo', 'test', '-j', '3', '-q', *t, '--', '--test-threads', '3'], cwd=sys.argv[1], capture_output=True, text=True, encoding='utf-8', errors='replace')
    if 'test result:' not in r.stdout: return 'DOES NOT BUILD ' + r.stderr[-400:]
    return 'green' if r.returncode == 0 else 'red: ' + ', '.join(sorted({l.split(' ')[1].split('::')[-1] for l in r.stdout.split('\n') if l.startswith('---- ')}))
for t in (TT, ET, RT): print('control', t[1:], run(t), flush=True)
for f, a, b, ts in M:
    o = open(W + f, 'rb').read(); s = o.decode(); nl = '\r\n' if '\r\n' in s else '\n'
    assert s.count(a) == 1, (f, s.count(a), a)
    try:
        open(W + f, 'wb').write(s.replace(a, b).encode())
        res = [run(t) for t in ts]
    finally: open(W + f, 'wb').write(o)
    red = [r for r in res if r.startswith('red')]
    print('KILLED  ' if red else 'SURVIVED', f, '|', a[:70], '>', b[:70], '|', ' / '.join(res), flush=True)

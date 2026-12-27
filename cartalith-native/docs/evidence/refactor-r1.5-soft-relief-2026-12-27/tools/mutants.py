"""The softer relief's mutants: each an exact text found once; its tests must go red; the file is put back in `finally` and compared. mutants.py <workspace>   [first mutant, from 0]   (CARGO_TARGET_DIR set)"""
import subprocess, sys
root = sys.argv[1]; R, A = 'crates/cartalith-godot/src/render.rs', 'crates/cartalith-terrain/src/amplify.rs'
TILE = ['-p', 'cartalith-godot', '--test', 'render_it', 'tile_shade_exag']; LAW = ['-p', 'cartalith-terrain', '--lib', 'amplify']
Q = [x for k in ('inherits="release"', 'lto=false', 'codegen-units=16') for x in ('--config', 'profile.quick.' + k)] + ['--profile', 'quick', '-j', '3', '-q']
M = [('middle band not divided', R, 'ex / cartalith_jsmath::js_pow(ms as f64, k)', 'ex', TILE), ('the hold not handed on', R, 'ask_caps: hold,', 'ask_caps: 0.0,', TILE),
     ('on as shipped: light', R, 'tile_meso_match: 0.0,\n            // RV-4: the smooth', 'tile_meso_match: 1.0,\n            // RV-4: the smooth', TILE),
     ('on as shipped: hold', R, 'zoom_detail_km: 2.0,\n            zoom_detail_hold: 0.0', 'zoom_detail_km: 2.0,\n            zoom_detail_hold: 2.0', TILE),
     ('steep ground not held', A, 'amp = soft_cap(amp, km.ask_caps * km.cap);', 'amp *= 1.0;', LAW), ('the lattice along the grid', A, '{ j as f64 + 1.5 }', '{ j as f64 + 1.0 }', LAW),
     ('the lattice turned for everyone', A, 'if km.ask_caps > 0.0 { j as', 'if km.ask_caps >= 0.0 { j as', LAW)]
def run(t):
    p = subprocess.run(['cargo', 'test', *Q, *t[:-1], '--', t[-1]], cwd=root, capture_output=True, text=True, encoding='utf-8', errors='replace'); o = p.stdout + p.stderr
    return 'BUILD_ERROR' if 'could not compile' in o else 'green' if p.returncode == 0 and ' passed' in o else 'red'
for t in (TILE, LAW): print('control', t[1], run(t), flush=True)
for name, f, a, b, t in M[int((sys.argv + [0])[2]):]:
    raw = open(root + '/' + f, 'rb').read(); a, b = (x.replace('\n', '\r\n').encode() if b'\r\n' in raw else x.encode() for x in (a, b)); assert raw.count(a) == 1, (name, raw.count(a))
    try: open(root + '/' + f, 'wb').write(raw.replace(a, b)); r = run(t)
    finally: open(root + '/' + f, 'wb').write(raw)
    assert open(root + '/' + f, 'rb').read() == raw; print('KILLED  ' if r == 'red' else r.upper() if r != 'green' else 'SURVIVED', name, flush=True)

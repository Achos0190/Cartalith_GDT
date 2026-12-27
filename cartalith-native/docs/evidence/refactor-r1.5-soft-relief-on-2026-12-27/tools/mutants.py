"""Mutants of the switch-on (Ruling LC item 65): each an exact text found once; its test must go red; the file is put back in `finally` and compared. mut2.py <workspace>   (CARGO_TARGET_DIR set)"""
import subprocess, sys
root = sys.argv[1]; R = 'crates/cartalith-godot/src/render.rs'; P = 'crates/cartalith-godot/src/project_bridge.rs'
LOOK = ['-p', 'cartalith-godot', '--test', 'render_it', 'the_softer_relief_is_in_the_two_looks']; PROJ = ['-p', 'cartalith-godot', '--lib', 'a_project_from_before_the_softer_relief']
Q = [x for k in ('inherits="release"', 'lto=false', 'codegen-units=16') for x in ('--config', 'profile.quick.' + k)] + ['--profile', 'quick', '-j', '3', '-q']
ON = 'tile_meso_match: 1.0,\n            zoom_detail_hold: 2.0,\n            exag: 2.4,\n'
M = [('middle band off in the looks', R, ON, ON.replace('match: 1.0', 'match: 0.0'), LOOK), ('hold off in the looks', R, ON, ON.replace('hold: 2.0', 'hold: 0.0'), LOOK),
     ('the old exaggeration in the looks', R, ON, ON.replace('2.4', '3.4'), LOOK), ('the old tone contrast in Satellite', R, 'land_tone_contrast: 0.25,', 'land_tone_contrast: 0.5,', LOOK),
     ('the softer relief in every look', R, 'zoom_detail_km: 2.0,\n            zoom_detail_hold: 0.0', 'zoom_detail_km: 2.0,\n            zoom_detail_hold: 2.0', LOOK),
     ('an opened project keeps the old exaggeration', R, ON, ON.replace('2.4', '3.4'), PROJ)]
def run(t):
    p = subprocess.run(['cargo', 'test', *Q, *t[:-1], '--', t[-1]], cwd=root, capture_output=True, text=True, encoding='utf-8', errors='replace'); o = p.stdout + p.stderr
    return 'BUILD_ERROR' if 'could not compile' in o else 'green' if p.returncode == 0 and '1 passed' in o else 'red'
for t in (LOOK, PROJ): print('control', t[-1], run(t), flush=True)
for name, f, a, b, t in M:
    raw = open(root + '/' + f, 'rb').read(); a, b = (x.replace('\n', '\r\n').encode() if b'\r\n' in raw else x.encode() for x in (a, b)); assert raw.count(a) == 1, (name, raw.count(a))
    try: open(root + '/' + f, 'wb').write(raw.replace(a, b)); r = run(t)
    finally: open(root + '/' + f, 'wb').write(raw)
    assert open(root + '/' + f, 'rb').read() == raw; print('KILLED  ' if r == 'red' else r.upper() if r != 'green' else 'SURVIVED', name, flush=True)

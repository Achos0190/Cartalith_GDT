import subprocess, os
p = 'crates/cartalith-godot/src/lod_bridge.rs'
old = 'Some(s) => (0..t.h).flat_map(|y| (0..t.w).map(move |x| (y, x))).map(|(y, x)| s[(y + t.pad) * pw + x + t.pad]).collect(),'
new = 'Some(_s) => (0..t.h).flat_map(|y| (0..t.w).map(move |x| (y, x))).map(|(y, x)| t.tile[(y + t.pad) * pw + x + t.pad]).collect(),'
raw = open(p, 'rb').read(); s = raw.decode('utf-8')
assert s.count(old) == 1
try:
    open(p, 'wb').write(s.replace(old, new).encode('utf-8'))
    env = dict(os.environ, CARGO_TARGET_DIR='C:/cw/t3d4')
    r = subprocess.run(['cargo', 'test', '-p', 'cartalith-godot', '--lib', 'styled_relief'], capture_output=True, text=True, env=env)
    out = r.stdout + r.stderr
    if 'error[' in out: print('BUILD_ERROR')
    elif 'test result: ok' in out and 'FAILED' not in out: print('SURVIVED')
    else: print('KILLED', [l for l in out.splitlines() if 'panicked' in l or 'rock styling' in l][:2])
finally:
    open(p, 'wb').write(raw)
assert open(p, 'rb').read() == raw
print('restored')

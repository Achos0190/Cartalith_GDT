import subprocess, sys, os
p = 'crates/cartalith-godot/src/lod_bridge.rs'
old = 'height, water: mask })'
new = 'height, water: vec![0u8; t.w * t.h] })'
raw = open(p, 'rb').read()
s = raw.decode('utf-8')
assert s.count(old) == 1
try:
    open(p, 'wb').write(s.replace(old, new).encode('utf-8'))
    env = dict(os.environ, CARGO_TARGET_DIR='C:/cw/t3d4')
    r = subprocess.run(['cargo', 'test', '-p', 'cartalith-godot', '--lib', 'relief_tile_colour'], capture_output=True, text=True, env=env)
    out = r.stdout + r.stderr
    if 'error[' in out: print('BUILD_ERROR')
    elif 'test result: ok' in out and ' 0 failed' in out and 'FAILED' not in out: print('SURVIVED')
    else: print('KILLED'); print([l for l in out.splitlines() if 'panicked' in l or 'sea and land' in l][:3])
finally:
    open(p, 'wb').write(raw)
assert open(p, 'rb').read() == raw
print('restored')

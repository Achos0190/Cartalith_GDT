"""C-7's picture library: the app's own library with `volc.young_after_ice` read from the environment variable C7_ON, because a switch that is off has no row in the table of settings (D-2). Built, copied, and the source written back in `finally`.
pic_build.py <workspace> <dll out>   CARGO_TARGET_DIR must be set."""
import os, shutil, subprocess, sys
R, out = sys.argv[1], sys.argv[2]
F = R + '/crates/cartalith-godot/src/params.rs'
raw = open(F, 'rb').read()
a = b'    let mut p = WorldParams::defaults(0, 0, 0);'
assert raw.count(a) == 1
Q = [x for k in ('inherits="release"', 'lto=false', 'codegen-units=16') for x in ('--config', 'profile.quick.' + k)] + ['--profile', 'quick']
try:
    open(F, 'wb').write(raw.replace(a, a + b'\r\n    p.volc.young_after_ice = std::env::var("C7_ON").is_ok_and(|v| v == "1");'))
    r = subprocess.run(['cargo', 'build', '--lib', '-j', '3', *Q, '-p', 'cartalith-godot'], cwd=R, capture_output=True, text=True, encoding='utf-8', errors='replace')
    if r.returncode: print(r.stderr[-4000:]); sys.exit(1)
    shutil.copy2(os.environ['CARGO_TARGET_DIR'] + '/quick/cartalith_godot.dll', out); print('built', out)
finally:
    open(F, 'wb').write(raw)

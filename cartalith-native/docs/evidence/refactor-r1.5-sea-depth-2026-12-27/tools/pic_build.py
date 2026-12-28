"""This lane's picture library: the app's own library with its switches read from the environment variable C11_ON (h: height limit, c: craters, l: lava course, f: the sea floor, s: lava in the style's colours), because a switch that is off has no row in the table of settings (D-2). After C-7's. Built, copied, and the source written back in `finally`.
pic_build.py <workspace> <dll out>   CARGO_TARGET_DIR must be set."""
import os, shutil, subprocess, sys
R, out = sys.argv[1], sys.argv[2]
F = R + '/crates/cartalith-godot/src/params.rs'
raw = open(F, 'rb').read()
a = b'    let mut p = WorldParams::defaults(0, 0, 0);'
assert raw.count(a) == 1
G = R + '/crates/cartalith-godot/src/lib.rs'
look = open(G, 'rb').read()
b = b'lake_inflow_fill: self.params.lake_inflow_fill, ..base };'
assert look.count(b) == 1
Q = [x for k in ('inherits="release"', 'lto=false', 'codegen-units=16') for x in ('--config', 'profile.quick.' + k)] + ['--profile', 'quick']
try:
    open(F, 'wb').write(raw.replace(a, a + b'\r\n    let on = |k: char| std::env::var("C11_ON").is_ok_and(|v| v.contains(k));\r\n    (p.volc.height_limit, p.civ.crater_keep_out, p.volc.lava_course, p.sea_floor_earth) = (on(\'h\'), on(\'c\'), on(\'l\'), on(\'f\'));'))
    open(G, 'wb').write(look.replace(b, b + b'\r\n        a.lava_style = f64::from(u8::from(std::env::var("C11_ON").is_ok_and(|v| v.contains(\'s\'))));'))
    r = subprocess.run(['cargo', 'build', '--lib', '-j', '2', *Q, '-p', 'cartalith-godot'], cwd=R, capture_output=True, text=True, encoding='utf-8', errors='replace')
    if r.returncode: print(r.stderr[-4000:]); sys.exit(1)
    shutil.copy2(os.environ['CARGO_TARGET_DIR'] + '/quick/cartalith_godot.dll', out); print('built', out)
finally:
    open(F, 'wb').write(raw)
    open(G, 'wb').write(look)

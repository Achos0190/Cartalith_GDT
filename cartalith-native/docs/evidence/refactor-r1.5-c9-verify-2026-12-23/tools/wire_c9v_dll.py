"""C-9 verifier, item 4: builds the quick-profile library of cartalith-godot with `collapse_below_sea` following the environment variable C9V_ON (a one-line patch of the
defaults in `params.rs`, restored in `finally`), copies it to <out dll>.   wire_c9v_dll.py <workspace> <out dll>"""
import os, shutil, subprocess, sys
W, OUT = sys.argv[1] + '/', sys.argv[2]
P = W + 'crates/cartalith-godot/src/params.rs'
o = open(P, 'rb').read(); s = o.decode(); nl = '\r\n' if '\r\n' in s else '\n'
a = '    p.largest_sea_open = true;'
assert s.count(a) == 1, s.count(a)
Q = [x for k in ('inherits="release"', 'lto=false', 'codegen-units=16') for x in ('--config', 'profile.quick.' + k)] + ['--profile', 'quick']
try:
    open(P, 'wb').write(s.replace(a, a + nl + '    p.collapse_below_sea = std::env::var("C9V_ON").is_ok();').encode())
    r = subprocess.run(['cargo', 'build', '-j', '3', *Q, '-p', 'cartalith-godot'], cwd=W, capture_output=True, text=True, encoding='utf-8', errors='replace')
    if r.returncode: print(r.stderr[-3000:]); sys.exit(1)
    shutil.copy2(os.environ['CARGO_TARGET_DIR'] + '/quick/cartalith_godot.dll', OUT); print('built', OUT)
finally:
    open(P, 'wb').write(o)

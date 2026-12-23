"""Builds C-8's two measuring binaries and puts the sources back byte for byte (`finally`).
  wire.py test <exe out>   the library's tests with `compare.rs` in them
  wire.py dll <dll out>    the library for `app_tiles.gd`: V_ROCK=1 places civilisations on the rock column and lifts the beds
Env CARGO_TARGET_DIR as for any build; its own profile, the release one without the whole-program pass."""
import os, re, shutil, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__)).replace('\\', '/'); W = os.path.abspath(HERE + '/../../../..').replace('\\', '/') + '/'
what, out = sys.argv[1:3]
f, a, b = {
    'test': ('src/lib.rs', '#[cfg(test)]\nmod rock_column_tests;\n', f'#[cfg(test)]\nmod rock_column_tests;\n#[cfg(test)]\n#[path = "{HERE}/compare.rs"]\nmod c8_compare;\n'),
    'dll': ('src/params.rs', '    p.passes.glacial_ela = true;\n', '    p.passes.glacial_ela = true;\n    p.civ.rock_column = std::env::var("V_ROCK").is_ok();\n    p.rebound_lifts_beds = p.civ.rock_column;\n'),
}[what]
f = W + 'crates/cartalith-godot/' + f; orig = open(f, 'rb').read()
QUICK = [x for k in ('inherits="release"', 'lto=false', 'codegen-units=16') for x in ('--config', 'profile.quick.' + k)] + ['--profile', 'quick']
try:
    t = orig.decode().replace('\r\n', '\n'); assert t.count(a) == 1
    open(f, 'wb').write(t.replace(a, b).replace('\n', '\r\n').encode())
    cmd = ['test', '--lib', '--no-run'] if what == 'test' else ['build']
    r = subprocess.run(['cargo', cmd[0], '-j', '3', *QUICK, '-p', 'cartalith-godot', *cmd[1:]], cwd=W, capture_output=True, text=True, encoding='utf-8', errors='replace')
    if r.returncode: print('\n'.join(re.findall(r'(?ms)^error.*?(?=\n\n)', r.stderr))[:7000]); sys.exit(1)
    exe = re.search(r'Executable.*\((.*?\.exe)\)', r.stderr)[1] if what == 'test' else os.environ['CARGO_TARGET_DIR'] + '/quick/cartalith_godot.dll'
    shutil.copy2(exe, out); print('built', out)
finally:
    open(f, 'wb').write(orig)

"""The measuring binary of the switch-on: the tree as it is, and at the end of `params::defaults` an environment hook: SW2_OFF holds the letters of the switches to turn
off (g geology_cover, b rebound_lifts_beds, r civ.rock_column, c collapse_below_sea). Quick profile (release without the whole-program pass; the digests do not depend on it). Restores the source in
`finally`.  wire.py <workspace> <out dir>"""
import os, re, shutil, subprocess, sys
W, OUT = sys.argv[1] + '/', sys.argv[2] + '/'; P = W + 'crates/cartalith-godot/src/params.rs'; o = open(P, 'rb').read()
G = W + 'crates/cartalith-godot/src/lib.rs'; g = open(G, 'rb').read(); H = os.path.dirname(os.path.abspath(__file__)).replace('\\', '/')
Q = [x for k in ('inherits="release"', 'lto=false', 'codegen-units=16') for x in ('--config', 'profile.quick.' + k)] + ['--profile', 'quick']
try:
    t = o.decode().replace('\r\n', '\n'); j = t.index('\n    p\n}\n', t.index('pub fn defaults() -> WorldParams {'))
    hook = '\n    let off = std::env::var("SW2_OFF").unwrap_or_default();' + ''.join(f"\n    p.{f} &= !off.contains('{c}');" for c, f in (('g', 'geology_cover'), ('b', 'rebound_lifts_beds'), ('r', 'civ.rock_column'), ('c', 'collapse_below_sea')))
    t = t[:j] + hook + t[j:]
    open(P, 'wb').write(t.replace('\n', '\r\n' if b'\r\n' in o else '\n').encode())
    open(G, 'ab').write(f'\n#[cfg(test)]\n#[path = "{H}/sw2.rs"]\nmod sw2;\n'.encode())
    r = subprocess.run(['cargo', 'test', '-j', '3', '-p', 'cartalith-godot', '--lib', '--test', 'coast_detail', '--test', 'resave_gate', '--no-run', *Q], cwd=W, capture_output=True, text=True, encoding='utf-8', errors='replace')
    if r.returncode: print('\n'.join(re.findall(r'(?ms)^error.*?(?=\n\n)', r.stderr))[:6000]); sys.exit(1)
    for m in re.findall(r'Executable.*\((.*?\.exe)\)', r.stderr):
        n = re.sub(r'-[0-9a-f]+\.exe$', '', os.path.basename(m)); m = m if os.path.isabs(m) else W + m; shutil.copy2(m, OUT + n + '.exe'); print('built', n, flush=True)
finally: open(P, 'wb').write(o); open(G, 'wb').write(g)

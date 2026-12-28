"""A dry run of the switch-on, on a throwaway patch: the five switches on in the app (`params::defaults`, `TerrainAppearance::default`), rows in PARAMS, NOT_OFFERED and R15_FIXES as every R1.5 fix has them.
dryrun.py <folder for the test programs>   builds every test program of cartalith-godot, copies them, writes the sources back. CARGO_TARGET_DIR must be set."""
import os, re, shutil, subprocess, sys
R = 'C:/cw/pile/cartalith-native'; G = R + '/crates/cartalith-godot/src/'; P, C, A = G + 'params.rs', G + 'param_catalogue.rs', G + 'render.rs'
raw = {f: open(f, 'rb').read() for f in (P, C, A)}; cur = {f: b.decode().replace('\r\n', '\n') for f, b in raw.items()}
def sub(f, a, b, n=1): assert cur[f].count(a) == n, (f, cur[f].count(a), a); cur[f] = cur[f].replace(a, b)
K = [('volc.height_limit', 'volcanism', 'p.volc.height_limit'), ('gen.sea_floor_earth', 'world', 'p.sea_floor_earth'), ('civ.crater_keep_out', 'civ', 'p.civ.crater_keep_out'), ('volc.lava_course', 'volcanism', 'p.volc.lava_course')]
sub(P, '    p.volc.young_after_ice = true;\n', '    p.volc.young_after_ice = true;\n' + ''.join(f'    {f} = true;\n' for _, _, f in K))
ROW = '        get_fn: |p| Value::Bool(p.volc.young_after_ice), set_fn: |p, v| p.volc.young_after_ice = v != 0.0 },\n'
sub(P, ROW, ROW + ''.join(f'    ParamSpec {{ key: "{k}", group: "{g}", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,\n        label: "Dry run {k}", unit: "", reference_control: "",\n        get_fn: |p| Value::Bool({f}), set_fn: |p, v| {f} = v != 0.0 }},\n' for k, g, f in K))
sub(P, '    ("volc.young_after_ice", ""),\n', '    ("volc.young_after_ice", ""),\n' + ''.join(f'    ("{k}", ""),\n' for k, _, _ in K))
LIST = ''.join(f', "{k}"' for k, _, _ in K)
for name in ('NOT_OFFERED', 'R15_FIXES'):
    m = re.search(r'pub const ' + name + r': &\[&str\] = &\[(.*?)\];', cur[P], re.S); assert m and '"volc.young_after_ice"' in m[1], name
    cur[P] = cur[P][:m.end(1)] + LIST + cur[P][m.end(1):]
sub(C, '    "volc.young_after_ice",\n', '    "volc.young_after_ice",\n' + ''.join(f'    "{k}",\n' for k, _, _ in K))
i = cur[A].index('            lava_style: 0.0,\n'); cur[A] = cur[A][:i] + '            lava_style: 1.0,\n' + cur[A][i + len('            lava_style: 0.0,\n'):]
Q = [x for k in ('inherits="release"', 'lto=false', 'codegen-units=16') for x in ('--config', 'profile.quick.' + k)] + ['--profile', 'quick']
try:
    for f, s in cur.items(): open(f, 'wb').write(s.encode())
    os.makedirs(sys.argv[1], exist_ok=True)
    r = subprocess.run(['cargo', 'test', '--no-run', '-j', '3', *Q, '-p', 'cartalith-godot'], cwd=R, capture_output=True, text=True, encoding='utf-8', errors='replace')
    if r.returncode: print('\n'.join(re.findall(r'(?ms)^error.*?(?=\n\n)', r.stderr))[:7000]); sys.exit(1)
    for e in re.findall(r'Executable.*\((.*?\.exe)\)', r.stderr):
        e = e if ':' in e else R + '/' + e; n = re.sub(r'-[0-9a-f]+\.exe$', '.exe', e.replace('\\', '/').split('/')[-1]); shutil.copy2(e, sys.argv[1] + '/' + n); print('built', n)
finally:
    for f, b in raw.items(): open(f, 'wb').write(b); assert open(f, 'rb').read() == b

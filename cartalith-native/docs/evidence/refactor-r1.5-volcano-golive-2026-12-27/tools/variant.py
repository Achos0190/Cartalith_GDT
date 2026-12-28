"""Builds of the switched-on tree, one variant at a time; the sources are written back.  variant.py on | nolava | nomend | off | offgates
on: the app's library as it is (C:/cw/golive_run/on.dll). nolava: the two that are drawn, the lava's course and the lava of the styles, off (nolava.dll). off: all five off in the app, and the four keys out of `R15_FIXES` (off.dll).
nomend: the drying step as it was before the mend, with the limit too (the gates' program, bin_nomend/), to say which gate values the mend moved.
offgates: `off` as the gates' program (bin_offgates/)."""
import re, shutil, subprocess, sys
N = 'C:/cw/pile/cartalith-native'; C = N + '/crates/'; W = 'C:/cw/golive_run/'; V = sys.argv[1]
DEF = [(C + 'cartalith-godot/src/params.rs', f'    p.{k} = true;\n', '') for k in ('volc.height_limit', 'volc.lava_course', 'sea_floor_earth', 'civ.crater_keep_out')]
E = {'on': [], 'nolava': [(C + 'cartalith-godot/src/params.rs', '    p.volc.lava_course = true;\n', ''), (C + 'cartalith-godot/src/render.rs', "in the style's colours.\n            lava_style: 1.0,", "in the style's colours.\n            lava_style: 0.0,")],
     'off': DEF + [(C + 'cartalith-godot/src/params.rs', re.compile(r'(pub const R15_FIXES[^;]*?), "volc.height_limit",[^;]*;'), r'\1];'), (C + 'cartalith-godot/src/render.rs', "in the style's colours.\n            lava_style: 1.0,", "in the style's colours.\n            lava_style: 0.0,")],
     'nomend': [(C + 'cartalith-engine/src/stages/late.rs', 'largest_is_open(p)), p.volc.height_limit, v);', 'largest_is_open(p)), false, v);')]}
E['offgates'] = E['off']; E = E[V]; GATES = V in ('nomend', 'offgates')
raw = {f: open(f, 'rb').read() for f, _, _ in E}
Q = [x for k in ('inherits="release"', 'lto=false', 'codegen-units=16') for x in ('--config', 'profile.quick.' + k)] + ['--profile', 'quick']
try:
    for f, a, b in E:
        t = open(f, 'rb').read().decode().replace('\r\n', '\n'); rx = isinstance(a, re.Pattern); n = len(a.findall(t)) if rx else t.count(a); assert n == 1, (f, n, a); open(f, 'wb').write((a.sub(b, t) if rx else t.replace(a, b)).encode())
    r = subprocess.run(['cargo', *(['test', '--lib', '--no-run'] if GATES else ['build']), '-j', '3', *Q, '-p', 'cartalith-godot'], cwd=N, capture_output=True, text=True, encoding='utf-8', errors='replace')
    assert r.returncode == 0, r.stderr[-3000:]
    if GATES:
        import os; os.makedirs(W + 'bin_' + V, exist_ok=True); shutil.copy2(re.search(r'Executable.*\((.*?\.exe)\)', r.stderr)[1], W + 'bin_' + V + '/cartalith_godot.exe')
    else: shutil.copy2('C:/cw/pile-target/quick/cartalith_godot.dll', W + V + '.dll')
    print('built', V)
finally:
    for f, b in raw.items(): open(f, 'wb').write(b); assert open(f, 'rb').read() == b

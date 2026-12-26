"""Throwaway trial of section 10's switch-on list; sources written back in `finally`.  switchon.py <cmd...> run while the switch is on. V_LIST=0: only params::defaults flipped."""
import os, re, subprocess, sys
R = 'C:/cw/c5/cartalith-native/crates/'
G = R + 'cartalith-godot/'
P, PC, TC, TM, RG, GF, LA, SG, MB = G+'src/params.rs', G+'src/param_catalogue.rs', G+'tests/params_it/param_catalogue.rs', G+'tests/params_mapping.rs', G+'tests/resave_gate.rs', G+'tests/params_it/gf0_geology_harness.rs', R+'cartalith-engine/tests/layering.rs', R+'cartalith-engine/tests/stage_graph.rs', G+'tests/mrb_belts.rs'
orig = {f: open(f, 'rb').read() for f in (P, PC, TC, TM, RG, GF, LA, SG, MB)}; cur = {f: b.decode().replace('\r\n', '\n') for f, b in orig.items()}
def sub(f, a, b, n=1): assert cur[f].count(a) == n, (f, cur[f].count(a), a); cur[f] = cur[f].replace(a, b)
K = '"gen.relief_reads_rock"'
sub(P, '    p.collapse_below_sea = true;\n', '    p.collapse_below_sea = true;\n    p.relief_reads_rock = true;\n')
if os.environ.get('V_LIST') != '0':
    sub(P, '    ParamSpec { key: "gen.rebound_lifts_beds"', '    ParamSpec { key: "gen.relief_reads_rock", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,\n        label: "The hills follow the rock", unit: "", reference_control: "",\n        get_fn: |p| Value::Bool(p.relief_reads_rock), set_fn: |p, v| p.relief_reads_rock = v != 0.0 },\n    ParamSpec { key: "gen.rebound_lifts_beds"')
    sub(P, '    ("gen.collapse_below_sea", ""),\n', '    ("gen.collapse_below_sea", ""),\n    ("gen.relief_reads_rock", ""),\n')
    for f in (P, TC, RG): sub(f, '"civ.rock_column"];', '"civ.rock_column", ' + K + '];', {P: 2, TC: cur[TC].count('"civ.rock_column"];'), RG: 1}[f])
    sub(TC, '"civ.rock_column"]);', '"civ.rock_column", ' + K + ']);', cur[TC].count('"civ.rock_column"]);'))
    sub(PC, '    "civ.rock_column",\n];', '    "civ.rock_column",\n    ' + K + ',\n];')
    sub(TC, 'params::PARAMS.len(), 209,', 'params::PARAMS.len(), 210,')
    sub(TM, '    neutral.collapse_below_sea = false;', '    neutral.relief_reads_rock = false;\n    neutral.collapse_below_sea = false;')
    sub(TM, 'const FIXES: [&str; 9]', 'const FIXES: [&str; 10]'); sub(TM, '"gen.collapse_below_sea", "civ.rock_column"];', '"gen.collapse_below_sea", "civ.rock_column", ' + K + '];')
    sub(TM, '(q.geology_cover, q.rebound_lifts_beds, q.collapse_below_sea) = (false, false, false);', '(q.geology_cover, q.rebound_lifts_beds, q.collapse_below_sea) = (false, false, false); q.relief_reads_rock = false;')
    sub(RG, '[&str; 9]', '[&str; 10]')
    sub(GF, '(p.geology_cover, p.rebound_lifts_beds, p.collapse_below_sea) = (false, false, false);', '(p.geology_cover, p.rebound_lifts_beds, p.collapse_below_sea) = (false, false, false); p.relief_reads_rock = false;')
    sub(SG, '[&str; 3] = ["C-4", "C-7", "C-8"]', '[&str; 2] = ["C-7", "C-8"]')
    sub(LA, '("param_catalogue.rs", 442)', '("param_catalogue.rs", 443)'); sub(LA, '("params.rs", 2971)', '("params.rs", %d)' % (2971 + cur[P].count('\n') - orig[P].decode().count('\n')))
try:
    for f, s in cur.items():
        if s.encode() != orig[f].replace(b'\r\n', b'\n'): open(f, 'wb').write(s.encode())
    for c in sys.argv[1:]: subprocess.run([r'C:/Program Files/Git/usr/bin/bash.exe', '-c', c], cwd='C:/cw/c5/cartalith-native')
finally:
    for f, b in orig.items(): open(f, 'wb').write(b)

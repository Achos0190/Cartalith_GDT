"""Each named literal changed once, its test run, the source written back: every line must read RED but the first.
mutants.py <set>   sets: mend, on. CARGO_TARGET_DIR must be set; no other cargo run on this tree."""
import re, subprocess, sys
N = 'C:/cw/pile/cartalith-native'; C = N + '/crates/'
Q = [x for k in ('inherits="release"', 'lto=false', 'codegen-units=16') for x in ('--config', 'profile.quick.' + k)] + ['--profile', 'quick']
PIT, ATTR, LATE = (C + f for f in ('cartalith-terrain/src/edifice_pits.rs', 'cartalith-terrain/src/volcano_attr.rs', 'cartalith-engine/src/stages/late.rs'))
PAR, CAT, REN = (C + 'cartalith-godot/src/' + f for f in ('params.rs', 'param_catalogue.rs', 'render.rs'))
APP = ['-p', 'cartalith-godot', '--test', 'volcano_appearance', 'an_active_crater_holds']
FOOT = ['-p', 'cartalith-civ', '--test', 'civ_it', 'a_lake_at_the_foot']
WIRE = ['-p', 'cartalith-engine', '--lib', 'the_height_limit_keeps']
MAP = ['-p', 'cartalith-godot', '--test', 'params_mapping']
LIST = ['-p', 'cartalith-godot', '--no-fail-fast', '--test', 'params_mapping', '--test', 'params_it', '--', 'every_fix', 'an_old_save_regenerates', 'every_offered_key', 'internal_switches', 'the_civ_group', 'authorised']
LOOK = ['-p', 'cartalith-godot', '--test', 'render_it', 'lava_flows']
SETS = {
    'mend': [
        ('as it is', None, '', '', APP), ('as it is', None, '', '', FOOT),
        ('the step does nothing', LATE, 'if p.volc.dry_active_craters\n', 'if false && p.volc.dry_active_craters\n', APP),
        ('as it is', None, '', '', WIRE),
        ('the wide zone with the limit too', LATE, 'largest_is_open(p)), p.volc.height_limit, v);', 'largest_is_open(p)), false, v);', WIRE),
        ('the crater alone without the limit too', LATE, 'largest_is_open(p)), p.volc.height_limit, v);', 'largest_is_open(p)), true, v);', WIRE),
        ('the wide zone in the step', PIT, 'if crater_only { crater_t(e)', 'if crater_only { summit_zone_t(e)', FOOT),
        ('a crater under a cell is none', ATTR, '(rim * 1.25).max(std::f64::consts::FRAC_1_SQRT_2 / e.r)', '(rim * 1.25)', FOOT),
    ],
    # The switch-on: each of the five off again, then one key taken out of each list a fix stands in, and a setter that writes nothing.
    'on': [('as it is', None, '', '', LIST)] + [(f'{k} off in the app', PAR, f'    p.{k} = true;\n', '', LIST) for k in ('volc.height_limit', 'volc.lava_course', 'sea_floor_earth', 'civ.crater_keep_out')] + [
        ('the crater rule not in R15_FIXES', PAR, re.compile(r'(pub const R15_FIXES[^\n]*), "civ.crater_keep_out"'), r'\1', LIST),
        ('the height limit offered', PAR, re.compile(r'(pub const NOT_OFFERED[^\n]*), "volc.height_limit"'), r'\1', LIST),
        ('the lava course not in EXCLUDED', CAT, '    "volc.lava_course",\n', '', LIST),
        ('the sea floor has a setter that writes nothing', PAR, 'p.sea_floor_earth = v != 0.0', '{ let _ = (p, v); }', LIST),
        ('as it is', None, '', '', LOOK),
        ('no lava in the styles', REN, "in the style's colours.\n            lava_style: 1.0,", "in the style's colours.\n            lava_style: 0.0,", LOOK),
    ],
}
for name, f, a, b, args in SETS[sys.argv[1]]:
    raw = open(f, 'rb').read() if f else b''
    try:
        if f:
            t = raw.decode().replace('\r\n', '\n'); a = a if isinstance(a, re.Pattern) else re.compile(re.escape(a)); assert len(a.findall(t)) == 1, (name, len(a.findall(t)))
            open(f, 'wb').write(a.sub(b if '\\1' in b else lambda _: b, t).encode())
        r = subprocess.run(['cargo', 'test', '-j', '3', *Q, *args], cwd=N, capture_output=True, text=True, encoding='utf-8', errors='replace'); o = r.stdout + r.stderr
        n = sum(int(x) for x in re.findall(r'test result: \w+\. (\d+) passed', o)) + sum(int(x) for x in re.findall(r'(\d+) failed;', o))
        print('GREEN' if r.returncode == 0 else 'RED  ' if n else 'NOT BUILT', name, '|', args[-1], '|', '; '.join(re.findall(r'panicked at .*?:\n(.*)', o))[:230], flush=True)
    finally:
        if f: open(f, 'wb').write(raw); assert open(f, 'rb').read() == raw

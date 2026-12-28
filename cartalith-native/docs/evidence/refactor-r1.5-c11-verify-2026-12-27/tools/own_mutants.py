"""The checker's own reverts of two rules, each beside a green control; every source is written back to the byte.  CARGO_TARGET_DIR must be set."""
import hashlib, os, re, subprocess, sys
R = 'C:/cw/c5/cartalith-native'; T, Z = R + '/crates/cartalith-terrain/src/lib.rs', R + '/crates/cartalith-civ/src/crater_zone.rs'
Q = [x for k in ('inherits="release"', 'lto=false', 'codegen-units=16') for x in ('--config', 'profile.quick.' + k)] + ['--profile', 'quick']
def test(crate, name):
    r = subprocess.run(['cargo', 'test', *(['--test', 'terrain_it'] if crate == 'cartalith-terrain' else ['--lib']), '-j', '3', *Q, '-p', crate, name], cwd=R, capture_output=True, text=True, encoding='utf-8', errors='replace'); o = r.stdout + r.stderr
    m = re.search(r'test result: \w+\. (\d+) passed; (\d+) failed', o); return f'{m[1]} passed, {m[2]} failed {re.findall(r"test (\S+) \.\.\. FAILED", o)}' if m else 'BUILD ERROR ' + o[-600:]
for f, a, b, crate, name, what in (
    (T, b'        EdificeKind::Shield => HIGHEST_SHIELD_M,', b'        EdificeKind::Shield => f64::INFINITY,', 'cartalith-terrain', 'a_volcano_stands_no_higher', 'a shield has no highest'),
    (Z, b'let reach = if living { rim + (CRATER_KEEP_OUT_KM / cell_km).min((e.r - rim) * KEEP_OUT_FLANK_SHARE) } else { rim };', b'let reach = rim;', 'cartalith-civ', 'crater_zone', 'no zone round a living crater')):
    if len(sys.argv) > 1 and crate != sys.argv[1]: continue
    raw = open(f, 'rb').read(); assert raw.count(a) == 1, what
    print(what, '| control:', test(crate, name))
    try:
        open(f, 'wb').write(raw.replace(a, b)); print(what, '| reverted:', test(crate, name))
    finally:
        open(f, 'wb').write(raw); assert hashlib.sha256(open(f, 'rb').read()).digest() == hashlib.sha256(raw).digest()

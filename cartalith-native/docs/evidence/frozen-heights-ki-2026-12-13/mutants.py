"""Ruling KI: one named literal mutant per check. Each mutant replaces one exact literal that occurs once, runs the
named test(s) in the dev profile (own target dir), records red/green and restores the file in `finally` (hash checked).
Run alone, after the measurements; nothing else builds from this tree while it runs."""
import hashlib, os, subprocess, sys
R = 'C:/cw/wt_ki/cartalith-native/'
T = R + 'crates/cartalith-terrain/src/hypsometry.rs'
E = R + 'crates/cartalith-engine/src/lib.rs'
P = R + 'crates/cartalith-godot/src/params.rs'
C = R + 'crates/cartalith-godot/src/param_catalogue.rs'
B = R + 'crates/cartalith-godot/src/project_bridge.rs'
TERR = ['-p', 'cartalith-terrain', '--lib', '--', 'hypsometry::']
ENG = ['-p', 'cartalith-engine', '--test', 'hypsometry_ki']
CAT = ['-p', 'cartalith-godot', '--test', 'params_it', '--', 'param_catalogue_tests::']
MAP = ['-p', 'cartalith-godot', '--test', 'params_mapping']
BRI = ['-p', 'cartalith-godot', '--lib', '--', 'project_bridge::']
M = [
    ('knee_q2_not_squared', T, 'l / (1.0 + q2 * q2).sqrt().sqrt()', 'l / (1.0 + q2).sqrt().sqrt()', TERR),
    ('knee_one_sqrt', T, 'l / (1.0 + q2 * q2).sqrt().sqrt()', 'l / (1.0 + q2 * q2).sqrt()', TERR),
    ('knee_no_l_guard', T, '    if l <= 0.0 || c <= 0.0 {', '    if c <= 0.0 {', TERR),
    ('knee_no_c_guard', T, '    if l <= 0.0 || c <= 0.0 {', '    if l <= 0.0 {', TERR),
    ('cap_550', T, 'pub const KI_LIFT_CAP_M: f64 = 575.0;', 'pub const KI_LIFT_CAP_M: f64 = 550.0;', TERR),
    ('cap_600', T, 'pub const KI_LIFT_CAP_M: f64 = 575.0;', 'pub const KI_LIFT_CAP_M: f64 = 600.0;', TERR),
    ('cap_over_span', T, '    let cap = lift_cap_m.map(|m| m / peak_m);', '    let cap = lift_cap_m.map(|m| m / span);', TERR),
    ('lift_from_u_not_r', T, 'Some(c) => r + ki_lift_knee(keep * (ui - r), c),', 'Some(c) => ui + ki_lift_knee(keep * (ui - r), c),', TERR),
    ('engine_default_on', E, '            hypsometry_ki: false,', '            hypsometry_ki: true,', ENG),
    ('call_site_without_il', E, '(p.hypsometry_il && p.hypsometry_ki).then_some(', '(p.hypsometry_ki).then_some(', ENG),
    ('call_site_never_caps', E, '(p.hypsometry_il && p.hypsometry_ki).then_some(cartalith_terrain::hypsometry::KI_LIFT_CAP_M)', 'None', ENG),
    ('app_default_off', P, '    p.hypsometry_ki = true;\r\n', '    p.hypsometry_ki = false;\r\n', CAT),
    ('not_offered_dropped', P, '"hypsometry_il", "hypsometry_ki", "urban_snap_inputs', '"hypsometry_il", "urban_snap_inputs', CAT),
    ('excluded_dropped', C, '    "hypsometry_ki",\r\n', '', CAT),
    ('js_path_dropped', P, '    ("hypsometry_ki", ""),\r\n', '', MAP),
    ('absent_row_dropped', P, '    ("hypsometry_ki", Value::Bool(false)),\r\n', '', MAP),
    ('bridge_restore_dropped', B, '"hypsometry_il", "hypsometry_ki", "civ.border_fricti', '"hypsometry_il", "civ.border_fricti', BRI),
]
only = sys.argv[1:]
env = dict(os.environ, CARGO_TARGET_DIR='C:/cw/tgt_ki')
out = open('C:/cw/ki_scratch/runs/mutants.log', 'a', encoding='utf-8')
for name, path, old, new, args in M:
    if only and name not in only:
        continue
    src = open(path, encoding='utf-8', newline='').read()
    h = hashlib.sha256(src.encode()).hexdigest()
    assert src.count(old) == 1, (name, src.count(old))
    try:
        open(path, 'w', encoding='utf-8', newline='').write(src.replace(old, new))
        r = subprocess.run(['cargo', 'test', '-q'] + args, cwd=R, env=env, capture_output=True, text=True, encoding='utf-8', errors='replace')
        txt = r.stdout + r.stderr
        fails = [l for l in txt.splitlines() if l.startswith('test ') and l.endswith('FAILED')] + \
                [l.strip() for l in txt.splitlines() if l.startswith('    ') and '::' in l and not l.strip().startswith('-->')][:6]
        res = [l for l in txt.splitlines() if 'test result' in l]
        verdict = 'RED' if r.returncode != 0 else 'SURVIVED'
        if 'error[E' in txt or 'error: could not compile' in txt:
            verdict = 'COMPILE-ERROR'
        line = f'{name}: {verdict} | {"; ".join(res)[:300]} | failing: {", ".join(sorted(set(fails)))[:400]}'
        print(line, flush=True)
        out.write(line + '\n'); out.flush()
    finally:
        open(path, 'w', encoding='utf-8', newline='').write(src)
        assert hashlib.sha256(open(path, encoding='utf-8', newline='').read().encode()).hexdigest() == h, name
out.close()
print('all restored')

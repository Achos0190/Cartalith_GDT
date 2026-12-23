"""LC-32's mutants: each literal is put in once, its test must turn red, the source is restored in `finally`.  mutants.py <workspace>"""
import subprocess, sys
W = sys.argv[1] + '/crates/'; T, E = 'cartalith-terrain/src/', 'cartalith-engine/src/stages/'
TT, ET = ['-p', 'cartalith-terrain', '--lib', 'seam_tests'], ['-p', 'cartalith-engine', '--test', 'engine_it', 'seam_fit']
M = [
 (T + 'lib.rs', 'infer::chamfer(boundary_mask, gw, gh, wrap, 1.4142)', 'infer::chamfer(boundary_mask, gw, gh, false, 1.4142)', TT),
 (T + 'lib.rs', 'n * (1.0 - t) + noise(x - gw) * t', 'n * (1.0 - t) + noise(x) * t', TT),
 (T + 'lib.rs', 'let x = x.rem_euclid(gw);', 'let x = x.clamp(0.0, gw);', TT),
 (T + 'lib.rs', 'const SEAM_BAND: f64 = 0.125;', 'const SEAM_BAND: f64 = 0.25;', TT),
 (T + 'lib.rs', 'let joins = world && seam && hf % f64::from(oct) != 0.0;', 'let joins = false;', TT),
 (T + 'lib.rs', 'let joins = p.world && p.seam && p.nf % 5.0 != 0.0;', 'let joins = false;', TT),
 (T + 'lib.rs', 'let joins = p.world && p.seam && p.nf % 5.0 != 0.0;', 'let joins = p.world && p.seam;', TT),
 (T + 'lib.rs', 'for at in (cx - r) as i64..=(cx + r) as i64 {\n            let Some(x) = volcano_kinds::column(at, gw, wrap)', 'for at in (cx - r) as i64..=(cx + r) as i64 {\n            let Some(x) = volcano_kinds::column(at, gw, false)', TT),
 (T + 'lib.rs', 'for at in (cx - r * 1.3) as i64..=(cx + r * 1.3) as i64 {\n            let Some(x) = volcano_kinds::column(at, gw, wrap)', 'for at in (cx - r * 1.3) as i64..=(cx + r * 1.3) as i64 {\n            let Some(x) = volcano_kinds::column(at, gw, false)', TT),
 (T + 'lib.rs', 'let Some(x) = volcano_kinds::column(at, gw, wrap) else { continue };\n            let dx = at as f64 - cx;\n            let dy = y as f64 - cy;\n            let d = dx.hypot(dy);\n            if d > r {', 'let Some(x) = volcano_kinds::column(at, gw, wrap) else { continue };\n            let dx = x as f64 - cx;\n            let dy = y as f64 - cy;\n            let d = dx.hypot(dy);\n            if d > r {', TT),
 (T + 'volcano_kinds.rs', 'for at in (e.cx - r) as i64..=(e.cx + r) as i64 {\n                let Some(x) = column(at, gw, wrap)', 'for at in (e.cx - r) as i64..=(e.cx + r) as i64 {\n                let Some(x) = column(at, gw, false)', TT),
 (T + 'volcano_kinds.rs', 'for at in columns.clone() {\n            let Some(x) = column(at, gw, wrap)', 'for at in columns.clone() {\n            let Some(x) = column(at, gw, false)', TT),
 (T + 'volcano_kinds.rs', 'field[y * gw + column(at, gw, wrap)?]', 'field[y * gw + column(at, gw, false)?]', TT),
 (E + 'substrate.rs', '&stress.boundary_mask, p.world && p.seam_fit)', '&stress.boundary_mask, false)', ET),
 (E + 'substrate.rs', '&stress.boundary_mask, p.world && p.seam_fit)', '&stress.boundary_mask, p.seam_fit)', ET),
 (E + 'substrate.rs', 'world, p.seam_fit, age_field', 'world, false, age_field', ET),
 (E + 'substrate.rs', 'seam: p.seam_fit,', 'seam: false,', ET),
 (E + 'relief.rs', 'volcano_trace.as_mut(),\n                p.tect.orogen_relief,\n                world && p.seam_fit,\n            );\n        } else', 'volcano_trace.as_mut(),\n                p.tect.orogen_relief,\n                false,\n            );\n        } else', ET),
 (E + 'relief.rs', 'volcano_trace.as_mut(),\n                p.tect.orogen_relief,\n                world && p.seam_fit,\n            );\n        } else', 'volcano_trace.as_mut(),\n                p.tect.orogen_relief,\n                p.seam_fit,\n            );\n        } else', ET),
 (E + 'relief.rs', '        impact_field,\n        p.world && p.seam_fit,', '        impact_field,\n        false,', ET),
 (E + 'relief.rs', '        impact_field,\n        p.world && p.seam_fit,', '        impact_field,\n        p.seam_fit,', ET),
 (E + 'relief.rs', 'let wrap = p.world && p.seam_fit;', 'let wrap = false;', ET),
 (E + 'relief.rs', 'let wrap = p.world && p.seam_fit;', 'let wrap = p.seam_fit;', ET),
]
def run(t):
    r = subprocess.run(['cargo', 'test', '-j', '3', '-q', *t, '--', '--test-threads', '3'], cwd=sys.argv[1], capture_output=True, text=True, encoding='utf-8', errors='replace')
    if 'test result:' not in r.stdout: return 'DOES NOT BUILD ' + r.stderr[-400:]
    return 'green' if r.returncode == 0 else 'red: ' + ', '.join(sorted({l.split('stdout')[0].strip('- ').split('::')[-1] for l in r.stdout.split('\n') if l.startswith('---- ')}))
for t in (TT, ET): print('control', t[1], run(t), flush=True)
for f, a, b, t in M:
    o = open(W + f, 'rb').read(); s = o.decode().replace('\r\n', '\n')
    assert s.count(a) == 1, (f, s.count(a), a)
    try:
        open(W + f, 'wb').write(s.replace(a, b).encode())
        r = run(t)
    finally: open(W + f, 'wb').write(o)
    print('KILLED  ' if r.startswith('red') else 'SURVIVED', f, '|', ' '.join(b.split())[:110], '|', r, flush=True)
for t in (TT, ET): print('control', t[1], run(t), flush=True)

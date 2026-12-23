"""LC-32's mutants: each literal is put in once, its test must turn red, the source is restored in `finally`.  mutants.py <workspace>"""
import subprocess, sys
W = sys.argv[1] + '/crates/'; T, E = 'cartalith-terrain/src/', 'cartalith-engine/src/stages/'
H, HT = 'cartalith-hydrology/src/lib.rs', ['-p', 'cartalith-hydrology', '--lib', 'date_line']
TT, ET = ['-p', 'cartalith-terrain', '--lib', 'seam_tests'], ['-p', 'cartalith-engine', '--test', 'engine_it', 'seam_fit']
M = [
 (T + 'lib.rs', 'if t <= 0.0 { n } else {', 'if t <= 0.0 { n } else if t < 0.9 { n } else {', TT),
 (T + 'lib.rs', 'Some(e) => e.add_at(t, js_atan2(dy, dx), at as f64, y as f64),', 'Some(e) => e.add_at(t, js_atan2(dy, dx), x as f64, y as f64),', TT),
 (T + 'volcano_kinds.rs', 'new.add_at(t, th, at as f64, y as f64) - old', 'new.add_at(t, th, x as f64, y as f64) - old', TT),
 (T + 'volcano_kinds.rs', 'rim_push(s, u, v, at as f64, y as f64)', 'rim_push(s, u, v, x as f64, y as f64)', TT),
 (T + 'infer.rs', 'let d = chamfer_dist(&src, w, h, wrap);\n    let decay', 'let d = chamfer_dist(&src, w, h, false);\n    let decay', TT),
 (T + 'volcano_attr.rs', 'let east = if e.cx - e.r < 0.0 {', 'let east = if false {', TT),
 (T + 'volcano_attr.rs', 'let west = if e.cx + e.r >= w - 1.0 {', 'let west = if false {', TT),
 (T + 'volcano_attr.rs', '                        return false;\n', '                        continue;\n', TT),
 (T + 'volcano_attr.rs', '(near != x && !planet.is_some_and(|(v, gw)| stands_over_the_line(e, v, gw)))', 'false', TT),
 (T + 'edifice_pits.rs', 'VolcanoIndex::round(edifices, gw, gh, |_| wrap)', 'VolcanoIndex::round(edifices, gw, gh, |_| false)', TT),
 (T + 'edifice_pits.rs', 'crate::volcano_kinds::column(at, gw, wrap)', 'crate::volcano_kinds::column(at, gw, false)', TT),
 (H, '                    if !disc_wraps && !(0..w as i64).contains(&at) {', '                    if !(0..w as i64).contains(&at) {', HT),
 (H, 'let d = js_hypot(at as f64 - px as f64', 'let d = js_hypot(x as f64 - px as f64', HT),
 (E + 'carve.rs', 'let wraps = world && p.seam_fit;', 'let wraps = false;', ET),
 (E + '../import.rs', '&stress.boundary_mask, world && p.seam_fit)', '&stress.boundary_mask, false)', ET),
 (E + '../import.rs', '&stress.boundary_mask, world && p.seam_fit)', '&stress.boundary_mask, p.seam_fit)', ET),
 (E + '../import.rs', 'gw, gh, None, world && p.seam_fit)', 'gw, gh, None, false)', ET),
 (E + '../import.rs', 'gw, gh, None, world && p.seam_fit)', 'gw, gh, None, p.seam_fit)', ET),
 (E + 'relief.rs', '                p.tect.orogen_relief,\n                world && p.seam_fit,\n            );\n        }\n    }', '                p.tect.orogen_relief,\n                false,\n            );\n        }\n    }', ET),
 (E + 'relief.rs', 'world_top, p.volc.age_weathering, wrap);', 'world_top, p.volc.age_weathering, false);', ET),
 (T + 'geology.rs', 'let at = if inp.world { crate', 'let at = if false { crate', ET),
 (E + 'late.rs', 'dry_active_craters(gw, gh, world, world && p.seam_fit,', 'dry_active_craters(gw, gh, world, false,', ET),
 (E + '../center.rs', '|| cartalith_terrain::volcano_attr::stands_over_the_line(e, marks, gw)', '|| false', ET),
]
def run(t):
    r = subprocess.run(['cargo', 'test', '-j', '3', '-q', *t, '--', '--test-threads', '3'], cwd=sys.argv[1], capture_output=True, text=True, encoding='utf-8', errors='replace')
    if 'test result:' not in r.stdout: return 'DOES NOT BUILD ' + r.stderr[-400:]
    return 'green' if r.returncode == 0 else 'red: ' + ', '.join(sorted({l.split('stdout')[0].strip('- ').split('::')[-1] for l in r.stdout.split('\n') if l.startswith('---- ')}))
for t in (TT, HT, ET): print('control', t[1], run(t), flush=True)
for f, a, b, t in M:
    o = open(W + f, 'rb').read(); s = o.decode().replace('\r\n', '\n')
    assert s.count(a) == 1, (f, s.count(a), a)
    try:
        open(W + f, 'wb').write(s.replace(a, b).encode())
        r = run(t)
    finally: open(W + f, 'wb').write(o)
    print('KILLED  ' if r.startswith('red') else 'SURVIVED', f, '|', ' '.join(b.split())[:110], '|', r, flush=True)
for t in (TT, HT, ET): print('control', t[1], run(t), flush=True)

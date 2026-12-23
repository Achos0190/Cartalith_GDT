"""C-9's mutants: each put in once, its test must turn red, the source is restored in `finally`.  mutants.py <workspace>"""
import subprocess, sys
W = sys.argv[1] + '/crates/'; K, S = 'cartalith-terrain/src/volcano_kinds.rs', 'cartalith-engine/src/'
TT, ET, GT = ['-p', 'cartalith-terrain', '--lib', 'caldera'], ['-p', 'cartalith-engine', '--test', 'engine_it', 'caldera_sea'], ['-p', 'cartalith-engine', '--test', 'stage_graph']
M = [(K, '/ b).powi(2) < 1.0\n', '/ b).powi(2) < 2.0\n', TT), (K, '.filter(|e| is_caldera_cone(e)).map(|e| (e.cx, e.cy, e.r * rim', '.filter(|_| true).map(|e| (e.cx, e.cy, e.r * rim', TT),
 (K, ' && field[i] < before[i]).map', ').map', TT), (K, 'let Some(x) = column(at, gw, wrap)\n                {\n                    inside', 'let Some(x) = column(at, gw, false)\n                {\n                    inside', TT),
 (K, 'let (ca, sa) = (js_cos(angle), js_sin(angle));', 'let (ca, sa) = (js_cos(angle), -js_sin(angle));', TT), (K, 'f64::from(field[i]) <= sea && field[i] < before[i]', 'field[i] < before[i]', TT),
 (K, 'd * CALDERA_SEA_DEPTH_M / (d', 'd / (d', TT), (K, '/ m_per_unit).min(f64::from(before)) as f32', '/ m_per_unit) as f32', TT), (K, 'if d > 0.0 && f64::from(v) <= sea {', 'if f64::from(v) <= sea {', TT), (K, 'CALDERA_SEA_DEPTH_M: f64 = 600.0', 'CALDERA_SEA_DEPTH_M: f64 = 700.0', TT),
 (S + 'stages/relief.rs', 'held[f.0] = false', 'held[f.0] = true', ET), (S + 'stages/relief.rs', '(p.collapse_below_sea && volcano_trace.is_some())', '(volcano_trace.is_some())', ET),
 (S + 'stages/late.rs', '    cartalith_terrain::volcano_kinds::settle_calderas(field,', '    if false { cartalith_terrain::volcano_kinds::settle_calderas(field,', ET),
 (S + 'stages/relief.rs', 'super_site.as_ref(), sea_level, wrap);', 'super_site.as_ref(), sea_level, false);', ET),
 (S + 'lib.rs', 'caldera_floors: &caldera_floors,', 'caldera_floors: &[],', ET)]
def run(t):
    r = subprocess.run(['cargo', 'test', '-j', '3', '-q', *t, '--', '--test-threads', '3'], cwd=sys.argv[1], capture_output=True, text=True, encoding='utf-8', errors='replace')
    if 'test result:' not in r.stdout: return 'DOES NOT BUILD ' + r.stderr[-400:]
    return 'green' if r.returncode == 0 else 'red: ' + ', '.join(sorted({l.split(' ')[1].split('::')[-1] for l in r.stdout.split('\n') if l.startswith('---- ')}))
for t in (TT, ET, GT): print('control', t[1:], run(t), flush=True)
for f, a, b, t in M:
    o = open(W + f, 'rb').read(); s = o.decode().replace('\r\n', '\n'); assert s.count(a) == 1, (f, s.count(a), a); s = s.replace(a, b)
    if 'if false {' in b: s = s.replace('p.peak_m / (1.0 - sea_level).max(1e-6));\n    cartalith_terrain::stage_trace!("generate_terrain_inner", "S24', 'p.peak_m / (1.0 - sea_level).max(1e-6)); }\n    cartalith_terrain::stage_trace!("generate_terrain_inner", "S24')
    try: open(W + f, 'wb').write(s.encode()); r = run(t)
    finally: open(W + f, 'wb').write(o)
    print('KILLED  ' if r.startswith('red') else 'SURVIVED', f, '|', ' '.join(a.split())[:80], '>', ' '.join(b.split())[:80], '|', r, flush=True)

"""The mutants of OG-11b and OG-11c, and of what the LC-32 recheck found unheld: each literal is put in once, its test must turn red, the source is restored in `finally`.  mutants.py <workspace>"""
import subprocess, sys
W = sys.argv[1] + '/crates/'; T, E = 'cartalith-terrain/src/', 'cartalith-engine/src/stages/'
H, HT = 'cartalith-hydrology/src/lib.rs', ['-p', 'cartalith-hydrology', '--lib', 'date_line']
OT = ['-p', 'cartalith-terrain', '--lib', '--', 'open_sea', 'seam_tests']
TT, ET = ['-p', 'cartalith-terrain', '--lib', 'seam_tests'], ['-p', 'cartalith-engine', '--test', 'engine_it', 'seam_fit']
A, LT, VT, XT, WT = 'cartalith-godot/src/', ['-p', 'cartalith-engine', '--lib', 'stages::'], ['-p', 'cartalith-civ', '--lib', 'far_half'], ['-p', 'cartalith-godot', '--test', 'volcano_appearance', 'date_line'], ['-p', 'cartalith-godot', '--lib', '--', 'over_the_date_line', 'the_line']
M = [
 # OG-11c
 (T + 'open_sea.rs', 'if largest && !most.2 {', 'if largest && false {', OT),
 (T + 'open_sea.rs', 'None => edge = true,', 'None => {}', OT),
 (T + 'open_sea.rs', 'if cells.len() > most.0 {', 'if cells.len() >= most.0 || most.0 == 0 {', OT),
 (T + 'orogen.rs', 'if x > 0 { Some(i - 1) } else { wrap.then(|| i + gw - 1) }', 'if x > 0 { Some(i - 1) } else { None }', OT),
 (T + 'orogen.rs', 'let (west, east) = if wrap {', 'let (west, east) = if false {', TT),
 (T + 'edifice_pits.rs', 'open_sea.is_some_and(|o| o[i]) && f64::from(field[i]) < sea_level', 'false && open_sea.is_some_and(|o| o[i])', TT),
 (E + 'late.rs', 'if p.world { p.seam_fit } else { p.largest_sea_open }', 'if p.world { p.seam_fit } else { p.seam_fit }', LT),
 (E + 'late.rs', 'if p.world { p.seam_fit } else { p.largest_sea_open }', 'if p.world { p.largest_sea_open } else { p.largest_sea_open }', LT),
 (E + 'late.rs', 'p.gh, p.world && p.seam_fit, largest_is_open(p)', 'p.gh, p.world, largest_is_open(p)', LT),
 (E + 'late.rs', 'let wrap = p.world && p.seam_fit;', 'let wrap = p.world;', LT),
 (E + 'late.rs', 'let wrap = p.world && p.seam_fit;', 'let wrap = p.seam_fit;', LT),
 (E + 'late.rs', 'open_sea.filter(|_| largest_is_open(p))', 'open_sea', LT),
 # OG-11b
 (T + 'edifice_pits.rs', 'column(x + dx, gw, wrap)', 'column(x + dx, gw, false)', TT),
 (T + 'edifice_pits.rs', 'let d = (seen_from(px, (i % gw) as f64, gw, wrap) - px)', 'let d = ((i % gw) as f64 - px)', TT),
 (T + 'edifice_pits.rs', 'let nb = |i: usize| crate::orogen::beside4(i, gw, gh, wrap);', 'let nb = |i: usize| crate::orogen::beside4(i, gw, gh, false);', TT),
 (T + 'edifice_pits.rs', 'if (f.seen_from(e, (i % gw) as f64) - e.cx)', 'if ((i % gw) as f64 - e.cx)', TT),
 (T + 'edifice_furrows.rs', '(frame.seen_from(e, cx) - e.cx, cy - e.cy)', '(cx - e.cx, cy - e.cy)', TT),
 (E + 'late.rs', 'fill_edifice_pits(gw, gh, p.world && p.seam_fit,', 'fill_edifice_pits(gw, gh, p.world,', LT),
 # what the recheck found unheld
 (E + 'late.rs', 'dry_active_craters(gw, gh, world, world && p.seam_fit,', 'dry_active_craters(gw, gh, world, world,', LT),
 (E + 'carve.rs', 'let wraps = world && p.seam_fit;', 'let wraps = world;', LT),
 (E + 'carve.rs', 'let wraps = world && p.seam_fit;', 'let wraps = p.seam_fit;', LT),
 (T + 'volcano_attr.rs', '< claim - 1e-6 {', '< claim * 0.5 {', TT),
 (T + 'volcano_attr.rs', 'Some(EdificeKind::Dome | EdificeKind::Maar) => true,', 'Some(EdificeKind::Dome | EdificeKind::Maar) => false,', TT),
 (T + 'volcano_attr.rs', 'Some(EdificeKind::FloodBasalt | EdificeKind::Supervolcano) => false,', 'Some(EdificeKind::FloodBasalt | EdificeKind::Supervolcano) => true,', TT),
 (E + '../center.rs', '(e.cx - e.r >= 0.0 && e.cx + e.r <= gw as f64 - 1.0) ||', 'true ||', ET),
 ('cartalith-civ/src/landmark.rs', 'filter(|v| c.inp.world && v.len()', 'filter(|v| c.inp.world && v.is_empty() && v.len()', VT),
 ('cartalith-civ/src/landmark.rs', 'let over = planet.is_some_and(', 'let over = false && planet.is_some_and(', VT),
 (A + 'volcano_look.rs', 'let p_km = [h.x * km_per_cell', 'let p_km = [x * km_per_cell', XT),
 (A + 'lod_worker.rs', '&appearance, world.then_some(marks.as_slice())', '&appearance, None', WT),
 (A + 'lod_worker.rs', 'gw, gh, world && l.volcanoes.iter()', 'gw, gh, false && l.volcanoes.iter()', WT),
 (A + 'export_session.rs', 'i.world.then_some(marks.as_slice())', 'None', WT),
 (A + 'lib.rs', 'owner_of(table, x, y, world.then_some((marks, gw)))', 'owner_of(table, x, y, world.then_some((marks, gw)).filter(|_| false))', WT),
]
def run(t):
    r = subprocess.run(['cargo', 'test', '-j', '3', '-q', *t, *([] if '--' in t else ['--']), '--test-threads', '3'], cwd=sys.argv[1], capture_output=True, text=True, encoding='utf-8', errors='replace')
    if 'test result:' not in r.stdout: return 'DOES NOT BUILD ' + r.stderr[-400:]
    return 'green' if r.returncode == 0 else 'red: ' + ', '.join(sorted({l.split('stdout')[0].strip('- ').split('::')[-1] for l in r.stdout.split('\n') if l.startswith('---- ')}))
for t in (TT, OT, LT, ET, VT, XT, WT): print('control', t[1], run(t), flush=True)
for f, a, b, t in M:
    o = open(W + f, 'rb').read(); s = o.decode().replace('\r\n', '\n')
    assert s.count(a) == 1, (f, s.count(a), a)
    try:
        open(W + f, 'wb').write(s.replace(a, b).encode())
        r = run(t)
    finally: open(W + f, 'wb').write(o)
    print('KILLED  ' if r.startswith('red') else 'SURVIVED', f, '|', ' '.join(b.split())[:110], '|', r, flush=True)
for t in (TT, OT, LT, ET, VT, XT, WT): print('control', t[1], run(t), flush=True)

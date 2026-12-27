"""The harness binary: puts c7y.rs and its looks into the stages in, builds, and writes every source back in `finally`.
wire.py <exe out> [--refused]   CARGO_TARGET_DIR must be set; no other cargo run on this tree."""
import os, re, shutil, subprocess, sys
assert os.environ.get('CARGO_TARGET_DIR')
H = os.path.dirname(os.path.abspath(__file__)).replace('\\', '/'); R = os.path.abspath(H + '/../../../..').replace('\\', '/'); C = R + '/crates/'
GOD, ENG, RELIEF, TAIL, TER, YOUNG = C + 'cartalith-godot/src/lib.rs', C + 'cartalith-engine/src/lib.rs', C + 'cartalith-engine/src/stages/relief.rs', C + 'cartalith-engine/src/tails.rs', C + 'cartalith-terrain/src/lib.rs', C + 'cartalith-terrain/src/young_cones.rs'
orig = {f: open(f, 'rb').read() for f in (GOD, ENG, RELIEF, TAIL, TER, YOUNG)}; cur = {f: b.decode().replace('\r\n', '\n') for f, b in orig.items()}
# --refused: the laying rule of 5c1075b03, whose valley fill the second check refused; nothing else of C-7's working code differs between the two.
if '--refused' in sys.argv: cur[YOUNG] = subprocess.run(['git', 'show', '5c1075b03:' + YOUNG[YOUNG.index('cartalith-native/'):]], cwd=R, capture_output=True, check=True).stdout.decode().replace('\r\n', '\n')
def sub(f, a, b, n=1): assert cur[f].count(a) == n, (f, cur[f].count(a), a); cur[f] = cur[f].replace(a, b)
# The looks, and the variant: bit 0 `never` (the edifices of W_SKIP are recorded and not stamped; every scalar is the last `on` world's).
sub(TER, 'pub mod young_cones;\n', '''pub mod young_cones;
pub static W_SEEN: std::sync::Mutex<Vec<(&str, Vec<f32>)>> = std::sync::Mutex::new(Vec::new());
pub static W_VAR: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
pub static W_SKIP: std::sync::Mutex<Vec<(u64, u64)>> = std::sync::Mutex::new(Vec::new());
pub fn w_var(b: u32) -> bool { W_VAR.load(std::sync::atomic::Ordering::Relaxed) & b != 0 }
pub fn w_see(k: &'static str, v: &[f32]) { W_SEEN.lock().unwrap().push((k, v.to_vec())); }
pub fn w_skipped(cx: f64, cy: f64) -> bool { W_SKIP.lock().unwrap().contains(&(cx.to_bits(), cy.to_bits())) }
''')
sub(TER, '    if bare {\n        return;\n    }\n', '    if bare || w_skipped(cx, cy) {\n        return;\n    }\n')
# Bit 2: the thickness K8 is about to lay, by the stamp's own profile; never in a timed run.
LAY = 'pub fn lay_down(field: &mut [f32], rows: &[PlacedEdifice], which: &[usize], s: &Stamped) {\n'
sub(YOUNG, LAY, LAY + '    if crate::w_var(4) { let mut thick = vec![0f32; field.len()]; for &k in which { s.disc(&rows[k], |i, _, add| thick[i] += add.max(0.0) as f32); } crate::w_see("thick", &thick); }\n')
sub(ENG, 'pub mod staleness;\n', '''pub mod staleness;
/// The `on` world's scalars, for `never`: sea level, top, early sea, the levelling's curve, the craters' sea.
pub(crate) type WForce = (f64, f32, Option<f64>, Option<LandCurve>, f64);
pub(crate) static W_FORCE: std::sync::Mutex<WForce> = std::sync::Mutex::new((0.0, 0.0, None, None, 0.0));
pub(crate) fn never() -> bool { cartalith_terrain::w_var(1) }
''')
see = lambda k: f'    cartalith_terrain::w_see("{k}", &field);\n'
S8 = '    let mut volcano_trace = relief::volcanism(p, volc_count, &stress, &plate_id, &plates, &mut field, &mut volcanic_field);\n'
sub(ENG, S8, see('s8 in') + S8 + see('s8 out'))
sub(ENG, '    let raw_land = relief::land_before_ceiling(', '    let clock = std::time::Instant::now();\n    let raw_land = relief::land_before_ceiling(')
sub(ENG, '    let (world_top, early_sea) = relief::ceiling(p, &sea, &mut field);\n', '    cartalith_terrain::w_see("k9 ms", &[clock.elapsed().as_secs_f32() * 1e3]);\n    let (world_top, early_sea) = relief::ceiling(p, &sea, &mut field);\n')
SEA = '    let sea_level = relief::settle_sea_level(p, &sea, early_sea, &field);\n'
sub(ENG, SEA, SEA + '''    let (sea_level, world_top) = { let mut f = W_FORCE.lock().unwrap(); if never() { (f.0, f.1) } else { (f.0, f.1) = (sea_level, world_top); (sea_level, world_top) } };
    cartalith_terrain::w_see("world top", &[world_top]);
''' + see('remap in'))
SITE = '    let (super_site, caldera_floors) = relief::old_volcano_kinds(\n'
sub(ENG, SITE, see('remap out') + SITE)
sub(ENG, '    let young_ground =\n', '    let clock = std::time::Instant::now();\n    let young_ground =\n')
K10 = '        relief::ground_under_young(p, sea_level, early_sea, world_top, raw_land, land_curve, volcano_trace.as_ref(), super_site.as_ref(), &field);\n'
sub(ENG, K10, K10 + '    cartalith_terrain::w_see("k10 ms", &[clock.elapsed().as_secs_f32() * 1e3]);\n')
sub(RELIEF, '    let world_top = under_top(p, early_sea, field);\n', '    let early_sea = { let mut f = crate::W_FORCE.lock().unwrap(); if crate::never() { f.2 } else { f.2 = early_sea; early_sea } };\n    let world_top = under_top(p, early_sea, field);\n')
FIT = '        let fit = LandFit::Own { refit_free: p.hypsometry_kq && belt_drawn };\n'
sub(RELIEF, FIT, FIT + '        let fit = if crate::never() { LandFit::As(crate::W_FORCE.lock().unwrap().3) } else { fit };\n')
sub(RELIEF, '    drop(belt_weight);\n', '    if !crate::never() { crate::W_FORCE.lock().unwrap().3 = land_curve; }\n    drop(belt_weight);\n')
G = 'let sea_for_scale = if p.world_structure.enabled { sea.solve(p, &under_old_top(field)) } else { p.sea_level };\n'
sub(RELIEF, G, G + '        let sea_for_scale = { let mut f = crate::W_FORCE.lock().unwrap(); if crate::never() { f.4 } else { f.4 = sea_for_scale; sea_for_scale } };\n')
# A cone that is not there gets no caldera and no summit crater of S13's.
CUT = 'cartalith_terrain::volcano_kinds::reprofile_calderas(p.gw, p.gh, field, edifices, p.map_width_km / p.gw as f64, world_top, p.volc.age_weathering, p.world && p.seam_fit);\n'
sub(RELIEF, '        ' + CUT, '        for e in edifices.iter_mut().filter(|e| !cartalith_terrain::w_skipped(e.cx, e.cy)) { ' + CUT.replace(', edifices,', ', std::slice::from_mut(e),').strip() + ' }\n')
# K10's parts, timed one by one.
tick = lambda k: f'    cartalith_terrain::w_see("{k} ms", &[clock.elapsed().as_secs_f32() * 1e3]);\n    let clock = std::time::Instant::now();\n'
i = cur[RELIEF].index('pub(crate) fn ground_under_young('); j = cur[RELIEF].index('\n}\n', i); k10 = cur[RELIEF][i:j]
def part(x, y):
    global k10
    assert k10.count(x) == 1, x; k10 = k10.replace(x, y)
part('    let (RawLand {', '    let clock = std::time::Instant::now();\n    let (RawLand {')
part('    young_cones::take_off(', tick('a copy') + '    young_cones::take_off(')
part('    under_top(p, early_sea, &mut ground);\n', tick('b take off') + '    under_top(p, early_sea, &mut ground);\n' + tick('c top') + '    let mut marks_s = 0f32;\n')
part('        level_with_belts(', '        marks_s = clock.elapsed().as_secs_f32() * 1e3;\n        level_with_belts(')
part('    let mut others:', '    cartalith_terrain::w_see("d marks ms", &[marks_s]);\n    cartalith_terrain::w_see("e level ms", &[clock.elapsed().as_secs_f32() * 1e3 - marks_s]);\n    let clock = std::time::Instant::now();\n    let mut others:')
part('    if let Some(site)', tick('f calderas') + '    if let Some(site)')
part('    let lift =', tick('g collapse') + '    let lift =')
part('    Some(YoungGround', tick('h lift') + '    let _ = clock;\n    Some(YoungGround')
cur[RELIEF] = cur[RELIEF][:i] + k10 + cur[RELIEF][j:]
a = cur[TAIL].index('pub(crate) fn tail_causal('); head, body = cur[TAIL][:a], cur[TAIL][a:]
def tail(x, y):
    global body
    assert body.count(x) == 1, (body.count(x), x); body = body.replace(x, y)
st = lambda k: f'    cartalith_terrain::w_see("{k}", &st.field);\n'
clock, ms = '    let clock = std::time::Instant::now();\n', lambda k: f'    cartalith_terrain::w_see("{k} ms", &[clock.elapsed().as_secs_f32() * 1e3]);\n'
K7 = '    let young = late::young_cones_off(p, s.world_top, s.young_ground, s.volcanic_field, st.volcanoes.as_ref(), &mut st.geology, &mut st.field);\n'
tail(K7, st('k7 in') + clock + K7 + ms('k7') + st('k7 out') + '    cartalith_terrain::w_see("rows", &young.as_ref().map_or(vec![], |y| y.rows.iter().map(|&k| k as f32).collect::<Vec<_>>()));\n')
tail('    passes::glacial_pass(\n', st('ice in') + '    passes::glacial_pass(\n')
tail('    // Its own flow, over the surface it is about to cut', st('ice out') + '    // Its own flow, over the surface it is about to cut')
K8 = '    late::young_cones_on(p, s.world_top, young, st.volcanoes.as_ref(), &mut st.geology, &mut st.field);\n'
tail(K8, st('k8 in') + clock + K8 + ms('k8') + st('k8 out'))
tail('    late::coast_hold(', st('hold in') + '    late::coast_hold(')
tail("    // Today's rivers, on the finished land", st('hold out') + "    // Today's rivers, on the finished land")
cur[TAIL] = head + body
sub(GOD, '#[cfg(test)]\nmod rock_column_tests;\n', f'#[cfg(test)]\nmod rock_column_tests;\n#[cfg(test)]\n#[allow(warnings)]\n#[path = "{H}/c7y.rs"]\nmod c7y;\n')
Q = [x for k in ('inherits="release"', 'lto=false', 'codegen-units=16') for x in ('--config', 'profile.quick.' + k)] + ['--profile', 'quick']
try:
    for f, s in cur.items(): open(f, 'wb').write(s.encode())
    r = subprocess.run(['cargo', 'test', '--no-run', '--lib', '-j', '3', *Q, '-p', 'cartalith-godot'], cwd=R, capture_output=True, text=True, encoding='utf-8', errors='replace')
    if r.returncode: print('\n'.join(re.findall(r'(?ms)^error.*?(?=\n\n)', r.stderr))[:7000]); sys.exit(1)
    e = re.search(r'Executable.*\((.*?\.exe)\)', r.stderr)[1]; shutil.copy2(e if ':' in e else R + '/' + e, sys.argv[1]); print('built', sys.argv[1])
finally:
    for f, b in orig.items():
        open(f, 'wb').write(b); assert open(f, 'rb').read() == b

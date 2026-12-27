"""The checker's harness binary: puts v11.rs and three looks into the stages in, builds, writes every source back in `finally`.
wire.py <exe out>   CARGO_TARGET_DIR must be set; no other cargo run on this tree."""
import os, re, shutil, subprocess, sys
assert os.environ.get('CARGO_TARGET_DIR')
H = os.path.dirname(os.path.abspath(__file__)).replace('\\', '/'); R = os.environ.get('V_ROOT', 'C:/cw/c5/cartalith-native'); C = R + '/crates/'
GOD, ENG, REL, TER = C + 'cartalith-godot/src/lib.rs', C + 'cartalith-engine/src/lib.rs', C + 'cartalith-engine/src/stages/relief.rs', C + 'cartalith-terrain/src/lib.rs'
orig = {f: open(f, 'rb').read() for f in (GOD, ENG, REL, TER)}; cur = {f: b.decode().replace('\r\n', '\n') for f, b in orig.items()}
def sub(f, a, b): assert cur[f].count(a) == 1, (f, cur[f].count(a), a); cur[f] = cur[f].replace(a, b)
sub(TER, 'pub mod young_cones;\n', '''pub mod young_cones;
pub static V_SEEN: std::sync::Mutex<Vec<(&str, Vec<f32>)>> = std::sync::Mutex::new(Vec::new());
pub fn v_see(k: &'static str, v: &[f32]) { V_SEEN.lock().unwrap().push((k, v.to_vec())); }
/// 0: the world's own curve (kept in V_CURVE); 1: V_CURVE is used in its place.
pub static V_GIVEN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub static V_CURVE: std::sync::Mutex<Option<hypsometry::LandCurve>> = std::sync::Mutex::new(None);
''')
FIT = '        let fit = LandFit::Own { refit_free: p.hypsometry_kq && belt_drawn };\n'
sub(REL, FIT, FIT + '        let fit = if cartalith_terrain::V_GIVEN.load(std::sync::atomic::Ordering::SeqCst) { LandFit::As(*cartalith_terrain::V_CURVE.lock().unwrap()) } else { fit };\n')
sub(REL, '    drop(belt_weight);\n    cartalith_terrain::stage_trace!("generate_terrain_inner", "S12 land remap"', '    if !cartalith_terrain::V_GIVEN.load(std::sync::atomic::Ordering::SeqCst) { *cartalith_terrain::V_CURVE.lock().unwrap() = land_curve; }\n    drop(belt_weight);\n    cartalith_terrain::stage_trace!("generate_terrain_inner", "S12 land remap"')
SITE = '    let (super_site, caldera_floors) = relief::old_volcano_kinds(\n'
sub(ENG, SITE, '    cartalith_terrain::v_see("s12", &field);\n' + SITE)
SEA = '    let (mut land_at_remap, land_curve) =\n'
sub(ENG, SEA, '    cartalith_terrain::v_see("s11", &field);\n' + SEA)
sub(GOD, '#[cfg(test)]\nmod rock_column_tests;\n', f'#[cfg(test)]\nmod rock_column_tests;\n#[cfg(test)]\n#[allow(warnings)]\n#[path = "{H}/v11.rs"]\nmod v11;\n')
Q = [x for k in ('inherits="release"', 'lto=false', 'codegen-units=16') for x in ('--config', 'profile.quick.' + k)] + ['--profile', 'quick']
try:
    for f, s in cur.items(): open(f, 'wb').write(s.encode())
    r = subprocess.run(['cargo', 'test', '--no-run', '--lib', '-j', '3', *Q, '-p', 'cartalith-godot'], cwd=R, capture_output=True, text=True, encoding='utf-8', errors='replace')
    if r.returncode: print('\n'.join(re.findall(r'(?ms)^error.*?(?=\n\n)', r.stderr))[:7000]); sys.exit(1)
    e = re.search(r'Executable.*\((.*?\.exe)\)', r.stderr)[1]; shutil.copy2(e if ':' in e else R + '/' + e, sys.argv[1]); print('built', sys.argv[1])
finally:
    for f, b in orig.items():
        open(f, 'wb').write(b); assert open(f, 'rb').read() == b

"""The checker's harness binary: puts v11.rs and three looks into the stages in, builds, writes every source back in `finally`.
wire.py <exe out>   CARGO_TARGET_DIR must be set; no other cargo run on this tree."""
import os, re, shutil, subprocess, sys
assert os.environ.get('CARGO_TARGET_DIR')
H = os.path.dirname(os.path.abspath(__file__)).replace('\\', '/'); R = os.environ.get('V_ROOT', 'C:/cw/pile/cartalith-native'); C = R + '/crates/'
GOD, ENG, REL, TER = C + 'cartalith-godot/src/lib.rs', C + 'cartalith-engine/src/lib.rs', C + 'cartalith-engine/src/stages/relief.rs', C + 'cartalith-terrain/src/lib.rs'; CIV = C + 'cartalith-civ/src/lib.rs'; PIL, CARV, TAIL = C + 'cartalith-terrain/src/volcano_piles.rs', C + 'cartalith-engine/src/stages/carve.rs', C + 'cartalith-engine/src/tails.rs'
orig = {f: open(f, 'rb').read() for f in (GOD, ENG, REL, TER, CIV, PIL, CARV, TAIL)}; cur = {f: b.decode().replace('\r\n', '\n') for f, b in orig.items()}
def sub(f, a, b): assert cur[f].count(a) == 1, (f, cur[f].count(a), a); cur[f] = cur[f].replace(a, b)
sub(TER, 'pub mod young_cones;\n', '''pub mod young_cones;
pub static V_SEEN: std::sync::Mutex<Vec<(&str, Vec<f32>)>> = std::sync::Mutex::new(Vec::new());
pub fn v_see(k: &'static str, v: &[f32]) { V_SEEN.lock().unwrap().push((k, v.to_vec())); }
''')
V = '    let mut volcano_trace = relief::volcanism(p, &sea, volc_count, &stress, &plate_id, &plates, &mut field, &mut volcanic_field);\n'
sub(ENG, V, '    cartalith_terrain::v_see("s8 in", &field);\n' + V + '    cartalith_terrain::v_see("s8 out", &field);\n')
SITE = '    let (super_site, caldera_floors) = relief::old_volcano_kinds(\n'
sub(ENG, SITE, '    cartalith_terrain::v_see("s12", &field);\n' + SITE)
SEA = '    let (mut land_at_remap, land_curve) =\n'
sub(ENG, SEA, '    cartalith_terrain::v_see("s11", &field);\n' + SEA)
sub(GOD, '#[cfg(test)]\nmod rock_column_tests;\n', f'#[cfg(test)]\nmod rock_column_tests;\n#[cfg(test)]\n#[allow(warnings)]\n#[path = "{H}/v14.rs"]\nmod v14;\n#[cfg(test)]\n#[allow(warnings)]\n#[path = "{H}/v15.rs"]\nmod v15;\n')
sub(CIV, 'pub fn build_landmass_quality(\n', 'pub static V_HOLD: std::sync::Mutex<Option<(f64, f64)>> = std::sync::Mutex::new(None);\npub static V_LAST: std::sync::Mutex<Option<(f64, f64)>> = std::sync::Mutex::new(None);\npub fn build_landmass_quality(\n')
sub(CIV, '    let max_size = *sizes.iter().max().unwrap() as f64;\n', '    let max_size = V_HOLD.lock().unwrap().map_or(*sizes.iter().max().unwrap() as f64, |v| v.0);\n')
sub(CIV, '    let best_cap = cap_mean.iter().cloned().fold(1e-6, f64::max);\n', '    let best_cap = V_HOLD.lock().unwrap().map_or(cap_mean.iter().cloned().fold(1e-6, f64::max), |v| v.1); *V_LAST.lock().unwrap() = Some((max_size, best_cap));\n')
sub(TER, "pub fn v_see(k:", '''pub static V_SUM: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// 0: as built. 1: the rivers of the long past see the sea floor settled to Earth's depth and nothing else does. 2: they see no sea bed under the sea level at all.
pub static V_BED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
pub fn v_see(k:''')
sub(PIL, "        let EdificeModel::Morphometric { m_per_unit, height_limit: true, .. } = model else { return None };\n", "        let EdificeModel::Morphometric { m_per_unit, height_limit: true, .. } = model else { return None };\n        if crate::V_SUM.load(std::sync::atomic::Ordering::SeqCst) { return None; }\n")
sub(PIL, "/// How high the volcanoes of each kind may stand", '''/// The checker's: the rise by the rule, and by cell the cones on it, the sum of what each adds alone, the most one adds alone, the hollows' sum.
pub fn v_pile(gw: usize, gh: usize, wrap: bool, room: Room, rows: &[PlacedEdifice]) -> (Vec<f64>, Vec<[f64; 4]>) {
    let cones: Vec<Cone> = rows.iter().filter_map(|e| Cone::of(e, true, None)).collect();
    let mut v = vec![0.0; gw * gh]; change(gw, gh, wrap, room, &[], &[], &cones, |i, rise, _| v[i] += rise);
    let mut w = vec![[0.0; 4]; gw * gh];
    for y in 0..gh { for c in &cones { for (x, at, t) in c.row(y, gw, wrap) { let (a, h) = c.at(at, y, t); let k = &mut w[y * gw + x]; k[0] += 1.0; k[1] += a; k[2] = k[2].max(a); k[3] += h; } } }
    (v, w)
}
/// How high the volcanoes of each kind may stand''')
SP = '        rock.stream_power(geology, field, uplift_field, resistance_field, rainfall, gw, gh, &stream_params);\n'
sub(CARV, SP, '''        cartalith_terrain::v_see("sp in", field);
        let v_bed = cartalith_terrain::V_BED.load(std::sync::atomic::Ordering::SeqCst); let v_old = field.to_vec();
        if v_bed == 1 { cartalith_terrain::sea_floor::settle_sea_floor(field, sea_level, p.peak_m / (1.0 - sea_level), 1.0); }
        if v_bed == 2 { for v in field.iter_mut() { if f64::from(*v) < sea_level { *v = (sea_level - 1e-4) as f32; } } }
''' + SP + '''        if v_bed > 0 { for (v, o) in field.iter_mut().zip(&v_old) { if f64::from(*o) < sea_level { *v = *o; } } }
        cartalith_terrain::v_see("sp out", field);
''')
REB = '        rock.rebound(geology, field, pre, gw, gh, p.tect.blur_r, world);\n'
sub(CARV, REB, REB + '        cartalith_terrain::v_see("rebound out", field);\n')
CH = '    late::coast_hold(p, s.sea_level, land_at_remap, s.caldera_floors, &mut st.field);\n'
A = cur[TAIL].index('pub(crate) fn tail_causal('); HEAD, cur[TAIL] = cur[TAIL][:A], cur[TAIL][A:]
sub(TAIL, CH, '    if let Some(l) = &land_at_remap { cartalith_terrain::v_see("land at remap", &l.iter().map(|b| f32::from(u8::from(*b))).collect::<Vec<_>>()); }\n    cartalith_terrain::v_see("hold in", &st.field);\n' + CH + '    cartalith_terrain::v_see("hold out", &st.field);\n'); cur[TAIL] = HEAD + cur[TAIL]
Q = [x for k in ('inherits="release"', 'lto=false', 'codegen-units=16') for x in ('--config', 'profile.quick.' + k)] + ['--profile', 'quick']
try:
    for f, s in cur.items(): open(f, 'wb').write(s.encode())
    r = subprocess.run(['cargo', 'test', '--no-run', '--lib', '-j', '3', *Q, '-p', 'cartalith-godot'], cwd=R, capture_output=True, text=True, encoding='utf-8', errors='replace')
    if r.returncode: print('\n'.join(re.findall(r'(?ms)^error.*?(?=\n\n)', r.stderr))[:7000]); sys.exit(1)
    e = re.search(r'Executable.*\((.*?\.exe)\)', r.stderr)[1]; shutil.copy2(e if ':' in e else R + '/' + e, sys.argv[1]); print('built', sys.argv[1])
finally:
    for f, b in orig.items():
        open(f, 'wb').write(b); assert open(f, 'rb').read() == b

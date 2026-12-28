"""The harness binary: puts pile.rs and its looks into the stages in, builds, and writes every source back in `finally`.
wire.py <exe out>   CARGO_TARGET_DIR must be set; no other cargo run on this tree."""
import os, re, shutil, subprocess, sys
assert os.environ.get('CARGO_TARGET_DIR')
H = os.path.dirname(os.path.abspath(__file__)).replace('\\', '/'); R = os.path.abspath(H + '/../../../..').replace('\\', '/'); C = R + '/crates/'
CIVC = C + 'cartalith-civ/src/lib.rs'; GOD, TAIL, TER, LAV, ENG, PIL, CARV = C + 'cartalith-godot/src/lib.rs', C + 'cartalith-engine/src/tails.rs', C + 'cartalith-terrain/src/lib.rs', C + 'cartalith-terrain/src/lava_flows.rs', C + 'cartalith-engine/src/lib.rs', C + 'cartalith-terrain/src/volcano_piles.rs', C + 'cartalith-engine/src/stages/carve.rs'
orig = {f: open(f, 'rb').read() for f in (GOD, TAIL, TER, LAV, ENG, PIL, CARV, CIVC)}; cur = {f: b.decode().replace('\r\n', '\n') for f, b in orig.items()}
def sub(f, a, b): assert cur[f].count(a) == 1, (f, cur[f].count(a), a); cur[f] = cur[f].replace(a, b)
sub(TER, 'pub mod young_cones;\n', '''pub mod young_cones;
pub static V_SEEN: std::sync::Mutex<Vec<(&str, Vec<f32>)>> = std::sync::Mutex::new(Vec::new());
pub fn v_see(k: &'static str, v: &[f32]) { V_SEEN.lock().unwrap().push((k, v.to_vec())); }
pub static V_TUNE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
pub static V_SUM: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub static T_ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub static T_SEEN: std::sync::Mutex<Vec<(&str, Vec<f32>, Vec<f32>)>> = std::sync::Mutex::new(Vec::new());
pub fn t_see(k: &'static str, v: &[f32], r: &[f32]) { if T_ON.load(std::sync::atomic::Ordering::SeqCst) { T_SEEN.lock().unwrap().push((k, v.to_vec(), r.to_vec())); } }
pub static C_SEEN: std::sync::Mutex<Vec<(&str, Vec<f32>)>> = std::sync::Mutex::new(Vec::new());
pub fn c_see(k: &'static str, v: &[f32]) { C_SEEN.lock().unwrap().push((k, v.to_vec())); }
''')
V = '    let mut volcano_trace = relief::volcanism(p, &sea, volc_count, &stress, &plate_id, &plates, &mut field, &mut volcanic_field);\n'
sub(ENG, V, '    cartalith_terrain::c_see("s8 in", &field); cartalith_terrain::v_see("s8 in", &field);\n' + V + '    cartalith_terrain::c_see("s8 out", &field); cartalith_terrain::v_see("s8 out", &field);\n')
SITE = '    let (super_site, caldera_floors) = relief::old_volcano_kinds(\n'
sub(ENG, SITE, '    cartalith_terrain::c_see("s12 out", &field); cartalith_terrain::v_see("s12", &field);\n' + SITE)
SEAL = '    let (mut land_at_remap, land_curve) =\n'
sub(ENG, SEAL, '    cartalith_terrain::v_see("s11", &field);\n' + SEAL)
# the independent check's own two looks (its `wire.py`)
sub(CIVC, 'pub fn build_landmass_quality(\n', 'pub static V_HOLD: std::sync::Mutex<Option<(f64, f64)>> = std::sync::Mutex::new(None);\npub static V_LAST: std::sync::Mutex<Option<(f64, f64)>> = std::sync::Mutex::new(None);\npub fn build_landmass_quality(\n')
sub(CIVC, '    let max_size = *sizes.iter().max().unwrap() as f64;\n', '    let max_size = V_HOLD.lock().unwrap().map_or(*sizes.iter().max().unwrap() as f64, |v| v.0);\n')
sub(CIVC, '    let best_cap = cap_mean.iter().cloned().fold(1e-6, f64::max);\n', '    let best_cap = V_HOLD.lock().unwrap().map_or(cap_mean.iter().cloned().fold(1e-6, f64::max), |v| v.1); *V_LAST.lock().unwrap() = Some((max_size, best_cap));\n')
# the light block's two halves: what the rivers lay down, and what rises as the land is lightened
REB = '        rock.rebound(geology, field, pre, gw, gh, p.tect.blur_r, world);\n'
sub(CARV, REB, '        cartalith_terrain::t_see("rebound", field, &[]);\n' + REB + '        cartalith_terrain::t_see("after the rebound", field, &[]);\n')
LIM = "        let EdificeModel::Morphometric { m_per_unit, height_limit: true, .. } = model else { return None };\n"
sub(PIL, LIM, LIM + '        if crate::V_SUM.load(std::sync::atomic::Ordering::SeqCst) { return None; }\n')
a = cur[TAIL].index('pub(crate) fn tail_causal('); head, body = cur[TAIL][:a], cur[TAIL][a:]
st = lambda k: f'    cartalith_terrain::c_see("{k}", &st.field);\n'
# the ground before each stage of the tail, and at its end (v11s.rs `trace`)
body = re.sub(r'(?m)^( {4,8})((?:passes|carve|late)::(\w+)\()', lambda m: f'{m[1]}cartalith_terrain::t_see("{m[3]}", &st.field, &st.rainfall);\n{m[0]}', body)
END = '    late::flood_basalt_row(p,'; assert body.count(END) == 1; body = body.replace(END, '    cartalith_terrain::t_see("end", &st.field, &st.rainfall);\n' + END)
for line, ins, out in (('    late::young_cones_on(p,', 'k8 in', 'k8 out'), ('    late::lava_benches(p,', 'bench in', 'bench out')):
    m = re.findall(r'(?m)^' + re.escape(line) + r'.*\n', body); assert len(m) == 1, (line, len(m))
    body = body.replace(m[0], st(ins) + m[0] + st(out))
cur[TAIL] = head + body
sub(GOD, '#[cfg(test)]\nmod rock_column_tests;\n', f'#[cfg(test)]\nmod rock_column_tests;\n#[cfg(test)]\n#[allow(warnings)]\n#[path = "{H}/pile.rs"]\nmod pile;\n#[cfg(test)]\n#[allow(warnings)]\n#[path = "{H}/v14.rs"]\nmod v14;\n#[cfg(test)]\n#[allow(warnings)]\n#[path = "{H}/v11s.rs"]\nmod v11s;\n')
CIV = "    // C-12 (`civ.crater_keep_out`): the water classes as the passes that place a settlement read them"
see = ''.join(f'    cartalith_terrain::t_see("{k}", {v}, &[]);\n' for k, v in (('soil', '&soil'), ('water access', '&water_access'), ('capacity', '&carrying_cap'), ('corridors', '&corridors'), ('landmass', '&landmass.quality'),
    ('coast reach', '&coast_reach'), ('river reach', '&river_reach'), ('river front', 'river_front.as_deref().unwrap_or(&[])'), ('flood', '&flood'), ('suitability', '&suit')))
sub(GOD, CIV, see + CIV)
if len(sys.argv) > 2: exec(open(sys.argv[2], encoding='utf-8').read())   # trial rules for the lava walk
Q = [x for k in ('inherits="release"', 'lto=false', 'codegen-units=16') for x in ('--config', 'profile.quick.' + k)] + ['--profile', 'quick']
try:
    for f, s in cur.items(): open(f, 'wb').write(s.encode())
    r = subprocess.run(['cargo', 'test', '--no-run', '--lib', '-j', '3', *Q, '-p', 'cartalith-godot'], cwd=R, capture_output=True, text=True, encoding='utf-8', errors='replace')
    if r.returncode: print('\n'.join(re.findall(r'(?ms)^error.*?(?=\n\n)', r.stderr))[:7000]); sys.exit(1)
    e = re.search(r'Executable.*\((.*?\.exe)\)', r.stderr)[1]; shutil.copy2(e if ':' in e else R + '/' + e, sys.argv[1]); print('built', sys.argv[1])
finally:
    for f, b in orig.items():
        open(f, 'wb').write(b); assert open(f, 'rb').read() == b

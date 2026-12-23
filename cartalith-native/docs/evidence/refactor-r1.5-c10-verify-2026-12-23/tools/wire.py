"""The C-10 check's measuring binary: the library's tests with `v_c10.rs` in them and what S4k and S14 saw kept aside. Sources go back byte for byte.
wire.py <workspace> <exe out>; CARGO_TARGET_DIR and RUSTC_WORKSPACE_WRAPPER as for any build."""
import os, re, shutil, subprocess, sys
H = os.path.dirname(os.path.abspath(__file__)).replace('\\', '/'); W = sys.argv[1] + '/crates/'
LIB, SUB, SUR, COV, GEO = (W + x for x in ('cartalith-godot/src/lib.rs', 'cartalith-engine/src/stages/substrate.rs', 'cartalith-engine/src/stages/surface.rs', 'cartalith-terrain/src/geology/cover.rs', 'cartalith-terrain/src/geology.rs'))
orig = {f: open(f, 'rb').read() for f in (LIB, SUB, SUR, COV, GEO)}; cur = {f: b.decode().replace('\r\n', '\n') for f, b in orig.items()}
def sub(f, a, b): assert cur[f].count(a) == 1, (f, cur[f].count(a), a); cur[f] = cur[f].replace(a, b)
sub(LIB, '#[cfg(test)]\nmod rock_column_tests;\n', f'#[cfg(test)]\nmod rock_column_tests;\n#[cfg(test)]\n#[path = "{H}/v_c10.rs"]\nmod v_c10;\n')
sub(COV, '/// What [`lay`] reads.\n', '''/// Check only: what S14 saw.
#[derive(Default)]
pub struct Seen { pub cover: Option<Cover>, pub ground: Vec<f32>, pub cut: Vec<f32>, pub zone: Option<Vec<u8>>, pub folded: Vec<bool>, pub met: Option<Vec<u8>>, pub first: Vec<f32>, pub first_mpu: f64, pub first_sea: f64, pub frame: Option<PlanetFrame>, pub mpu: f64 }
/// Check only.
pub static FIX: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
/// Check only: the ground at S14, with the cover or without.
pub static GROUND: std::sync::Mutex<Vec<f32>> = std::sync::Mutex::new(Vec::new());
/// Check only.
pub static SEEN: std::sync::Mutex<Option<Seen>> = std::sync::Mutex::new(None);
/// What [`lay`] reads.
''')
sub(SUB, '        cartalith_terrain::geology::cover::lay(&cartalith_terrain::geology::cover::CoverInputs {', '        *cartalith_terrain::geology::cover::SEEN.lock().unwrap() = Some(cartalith_terrain::geology::cover::Seen { frame: Some(frame), ..Default::default() });\n        cartalith_terrain::geology::cover::lay(&cartalith_terrain::geology::cover::CoverInputs {')
sub(SUB, 'frame.cell_km, (gw, gh, world), Some(zone));\n', 'frame.cell_km, (gw, gh, world), Some(zone));\n            if let Some(s) = cartalith_terrain::geology::cover::SEEN.lock().unwrap().as_mut() { (s.first, s.first_mpu, s.first_sea) = (field.clone(), p.peak_m / (1.0 - sea).max(1e-6), sea); }\n')
# V_FIX=1: the repair of fault 1: a cut starts at the ground, also where the ground stands over the cover's top.
sub(GEO, 'let deep = f64::from(c.cover.depth_m[i]) + c.cut_m', 'let deep = (if *cover::FIX.get_or_init(|| std::env::var("V_FIX").is_ok()) { f64::from(c.cover.depth_m[i]).max(0.0) } else { f64::from(c.cover.depth_m[i]) }) + c.cut_m')
sub(SUR, '    // VA-1: keep the edifice table (small', '''    *cartalith_terrain::geology::cover::GROUND.lock().unwrap() = field.to_vec();
    if let (Some(c), Some(s)) = (cover.as_ref(), cartalith_terrain::geology::cover::SEEN.lock().unwrap().as_mut()) {
        s.cover = Some(c.clone()); s.ground = field.to_vec(); s.mpu = p.peak_m / (1.0 - sea_level).max(1e-6);
        s.zone = belt_rock.map(|b| b.0.clone());
        if let Some((b, cut)) = cb7_rock {
            s.cut = cut.clone(); s.folded = (0..field.len()).map(|i| b.on(i)).collect();
            let m: Vec<f64> = if cut.is_empty() { vec![0.0; field.len()] } else { cut.iter().map(|&v| f64::from(v)).collect() };
            s.met = belt_rock.and_then(|z| b.erosion(&z.0, 1.0)).map(|e| e.rock(&m, &[]));
        }
    }
    // VA-1: keep the edifice table (small''')
Q = [x for k in ('inherits="release"', 'lto=false', 'codegen-units=16') for x in ('--config', 'profile.quick.' + k)] + ['--profile', 'quick']
try:
    for f, t in cur.items(): open(f, 'wb').write(t.replace('\n', '\r\n').encode() if b'\r\n' in orig[f] else t.encode())
    r = subprocess.run(['cargo', 'test', '-j', '3', *Q, '-p', 'cartalith-godot', '--lib', '--no-run'], cwd=sys.argv[1], capture_output=True, text=True, encoding='utf-8', errors='replace')
    if r.returncode: print('\n'.join(re.findall(r'(?ms)^error.*?(?=\n\n)', r.stderr))[:6000]); sys.exit(1)
    shutil.copy2(re.search(r'Executable.*\((.*?\.exe)\)', r.stderr)[1], sys.argv[2]); print('built', sys.argv[2])
finally:
    for f, b in orig.items(): open(f, 'wb').write(b)

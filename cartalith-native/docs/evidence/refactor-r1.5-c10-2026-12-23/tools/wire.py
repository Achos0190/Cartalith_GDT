"""Builds C-10's measuring binaries and puts the sources back byte for byte (`finally`).
  wire.py test <exe out>   the library's tests with `c10.rs` in them, `cover::KEPT` (what S14 saw) and the fitted constants by env (`K_<NAME>`)
  wire.py dll <dll out>    the library for `app_tiles.gd`: V_COVER=1 lays the cover, lifts the beds and places civilisations on the rock;
                           V_COLUMN=1 only the last, so that the Lithology layer shows the rock the world has today"""
import os, re, shutil, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__)).replace('\\', '/'); W = os.path.abspath(HERE + '/../../../..').replace('\\', '/') + '/crates/'
what, out = sys.argv[1:3]
GOD, SUB, SUR, COV, PAR = W + 'cartalith-godot/src/lib.rs', W + 'cartalith-engine/src/stages/substrate.rs', W + 'cartalith-engine/src/stages/surface.rs', W + 'cartalith-terrain/src/geology/cover.rs', W + 'cartalith-godot/src/params.rs'
files = [GOD, SUB, SUR, COV] if what == 'test' else [PAR]
orig = {f: open(f, 'rb').read() for f in files}; cur = {f: b.decode().replace('\r\n', '\n') for f, b in orig.items()}
def sub(f, a, b): assert cur[f].count(a) == 1, (f, cur[f].count(a), a); cur[f] = cur[f].replace(a, b)
QUICK = [x for k in ('inherits="release"', 'lto=false', 'codegen-units=16') for x in ('--config', 'profile.quick.' + k)] + ['--profile', 'quick']
try:
    if what == 'test':
        sub(GOD, '#[cfg(test)]\nmod rock_column_tests;\n', f'#[cfg(test)]\nmod rock_column_tests;\n#[cfg(test)]\n#[path = "{HERE}/c10.rs"]\nmod c10;\n#[cfg(test)]\n#[path = "{HERE}/../../refactor-r1.5-c8-2026-12-23/tools/compare.rs"]\nmod c8_compare;\n')
        names = [n for n in ('SHIELD_AT', 'SAND_AT', 'SAND_PULL', 'WORN_PER_M', 'WORN_YOUNG', 'ARCH_M', 'SHIELD_LATTICE_KM', 'SHIELD_OLD_PULL')]
        head, body = cur[COV].split('/// What [`lay`] reads.\n', 1)
        for n in names: body = re.sub(r'(?<![\w\[`])' + n + r'(?![\w`])', f'knob("{n}", {n})', body)
        for k in ('0', '1'):
            for n in ('LIME_AT', 'BASEMENT_AT', 'COVER_KM', 'OLD_KM', 'ARCH_NOISE'): body = body.replace(f'{n}.{k}', f'knob("{n}{k}", {n}.{k})')
        cur[COV] = head + '/// What [`lay`] reads.\n' + body + '''
/// Measuring only: a constant, or `K_<name>`.
fn knob(name: &str, v: f64) -> f64 {
    static M: std::sync::OnceLock<std::collections::HashMap<String, f64>> = std::sync::OnceLock::new();
    *M.get_or_init(|| std::env::vars().filter_map(|(k, v)| Some((k.strip_prefix("K_")?.to_string(), v.parse().ok()?))).collect()).get(name).unwrap_or(&v)
}
/// Measuring only: what S14 saw.
pub struct Kept { pub cover: Cover, pub field: Vec<f32>, pub ground: Vec<f32>, pub depth: Vec<f32>, pub zone: Option<Vec<u8>>, pub covers: Vec<bool>, pub frame: PlanetFrame, pub plates: Vec<Plate>, pub mpu: f64 }
/// Measuring only.
pub static KEPT: std::sync::Mutex<Option<Kept>> = std::sync::Mutex::new(None);
/// Measuring only.
pub static LAID: std::sync::Mutex<Option<(PlanetFrame, Vec<Plate>)>> = std::sync::Mutex::new(None);
'''
        sub(SUB, '        cartalith_terrain::geology::cover::lay(&cartalith_terrain::geology::cover::CoverInputs {', '        *cartalith_terrain::geology::cover::LAID.lock().unwrap() = Some((frame, plates.to_vec()));\n        cartalith_terrain::geology::cover::lay(&cartalith_terrain::geology::cover::CoverInputs {')
        # K_BLIND=1: the belt's own erosion goes on reading today's rock (the arm that says what reading the cover does to the belts).
        sub(SUB, '            cover: cover.as_ref().map(|cover| cartalith_terrain', '            cover: cover.as_ref().filter(|_| std::env::var("K_BLIND").is_err()).map(|cover| cartalith_terrain')
        sub(SUR, '    // VA-1: keep the edifice table (small', '''    if let (Some(c), Some(col)) = (cover.as_ref(), geology.column()) {
        let (frame, plates) = cartalith_terrain::geology::cover::LAID.lock().unwrap().take().unwrap();
        let cut = |i: usize| cb7_rock.and_then(|(_, c)| c.get(i).copied()).unwrap_or(0.0);
        let depth: Vec<f32> = (0..field.len()).map(|i| c.depth_m[i] + cut(i)).collect();
        // Where the cover made the column: its rock is the cover's at that depth, and no volcano lies on it.
        let covers = (0..field.len()).map(|i| base_raw[i] >= 0.0 && col.volcanic_setting[i] == 0 && col.rock_top[i] == c.rock_at(i, f64::from(depth[i])).0 as u8 && cb7_rock.is_none_or(|(b, _)| !b.on(i))).collect();
        *cartalith_terrain::geology::cover::KEPT.lock().unwrap() = Some(cartalith_terrain::geology::cover::Kept { cover: c.clone(), field: field.to_vec(), ground: field.to_vec(), depth, zone: belt_rock.map(|b| b.0.clone()), covers, frame, plates, mpu: p.peak_m / (1.0 - sea_level).max(1e-6) });
    }
    // VA-1: keep the edifice table (small''')
    else:
        sub(PAR, '    p.passes.glacial_ela = true;\n', '    p.passes.glacial_ela = true;\n    p.geology_cover = std::env::var("V_COVER").is_ok();\n    p.civ.rock_column = p.geology_cover || std::env::var("V_COLUMN").is_ok();\n    p.rebound_lifts_beds = p.geology_cover;\n')
    for f, t in cur.items(): open(f, 'wb').write(t.replace('\n', '\r\n').encode())
    cmd = ['test', '--lib', '--no-run'] if what == 'test' else ['build']
    r = subprocess.run(['cargo', cmd[0], '-j', '3', *QUICK, '-p', 'cartalith-godot', *cmd[1:]], cwd=W + '..', capture_output=True, text=True, encoding='utf-8', errors='replace')
    if r.returncode: print('\n'.join(re.findall(r'(?ms)^error.*?(?=\n\n)', r.stderr))[:7000]); sys.exit(1)
    exe = re.search(r'Executable.*\((.*?\.exe)\)', r.stderr)[1] if what == 'test' else os.environ['CARGO_TARGET_DIR'] + '/quick/cartalith_godot.dll'
    shutil.copy2(exe, out); print('built', out)
finally:
    for f, b in orig.items(): open(f, 'wb').write(b)

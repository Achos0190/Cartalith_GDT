"""The second check's binary: c4w.rs and a look into `country::wear` put in, built, and every source written back in `finally`.   wire.py <exe out>   CARGO_TARGET_DIR must be set."""
import os, re, shutil, subprocess, sys
assert os.environ.get('CARGO_TARGET_DIR')
H = os.path.dirname(os.path.abspath(__file__)).replace('\\', '/'); R = os.path.abspath(H + '/../../../..').replace('\\', '/'); C = R + '/crates/'
GOD, CO = C + 'cartalith-godot/src/lib.rs', C + 'cartalith-terrain/src/country.rs'
orig = {f: open(f, 'rb').read() for f in (GOD, CO)}; cur = {f: b.decode().replace('\r\n', '\n') for f, b in orig.items()}
def sub(f, a, b): assert cur[f].count(a) == 1, (f, cur[f].count(a), a); cur[f] = cur[f].replace(a, b)
sub(CO, '    let low = low_ground(field, c);\n    let floor', '    let before = field.to_vec();\n    let low = low_ground(field, c);\n    let floor')
sub(CO, '    cut.iter_mut().zip(&lost).for_each(|(c, &l)| *c += l);\n', '    cut.iter_mut().zip(&lost).for_each(|(c, &l)| *c += l);\n    *SEEN.lock().unwrap() = Some(Seen { before, after: field.to_vec(), zone: c.zone.to_vec(), rock: rock.rock(&gone, &open), sea: c.sea, mpu: c.peak_m / (1.0 - c.sea), factor: REBOUND * worn / risen });\n')
# My own survivors, by environment too.
sub(CO, 'FADE_KM.max(FADE_CELLS * c.cell_km)', 'FADE_KM.max(if m("M_FADE") { 0.0 } else { FADE_CELLS } * c.cell_km)')
sub(CO, '(NEAR_KM / c.cell_km).max(NEAR_CELLS)', '(NEAR_KM / c.cell_km).max(if m("M_NEAR") { 3.0 } else { NEAR_CELLS })')
sub(CO, 'crate::gauss_blur(v, REBOUND_KM / c.cell_km', 'crate::gauss_blur(v, if m("M_100") { 100.0 } else { REBOUND_KM } / c.cell_km')
sub(CO, 'cut.iter().map(|&v| f64::from(v)).collect();', 'cut.iter().map(|&v| if m("M_CUT") { 0.0 } else { f64::from(v) }).collect();')
# The three mutants the builder explained, and the first check's fault as it was, by environment (M_), to see what each does to a whole world.
sub(CO, '&& c.zone[i] == crate::belt::zone::NONE).map', '&& (m("M_BELT") || c.zone[i] == crate::belt::zone::NONE)).map')
sub(CO, 'f64::from(field[i]) >= c.sea && ', '(m("M_SEA") || f64::from(field[i]) >= c.sea) && ')
sub(CO, '.filter(|&i| !rim(i))', '.filter(|&i| m2 || !rim(i))')
sub(CO, '    if open.is_empty() {\n', '    let m2 = m("M_RIM");\n    if open.is_empty() {\n')
sub(CO, '-WEAR * (1.0 - edge[i]) * f[i]', '-WEAR * (1.0 - if m3 { 0.0 } else { edge[i] }) * f[i]')
sub(CO, '    let low = low_ground(field, c);\n    let floor', '    let m3 = m("M_WALL");\n    let low = low_ground(field, c);\n    let floor')
sub(CO, '\n#[cfg(test)]\nmod tests {', '\npub struct Seen { pub before: Vec<f32>, pub after: Vec<f32>, pub zone: Vec<u8>, pub rock: Vec<u8>, pub sea: f64, pub mpu: f64, pub factor: f64 }\nfn m(k: &str) -> bool { std::env::var(k).is_ok() }\npub static SEEN: std::sync::Mutex<Option<Seen>> = std::sync::Mutex::new(None);\n\n#[cfg(test)]\nmod tests {')
sub(GOD, '#[cfg(test)]\nmod rock_column_tests;\n', f'#[cfg(test)]\nmod rock_column_tests;\n#[cfg(test)]\n#[allow(warnings)]\n#[path = "{H}/c4w.rs"]\nmod c4w;\n')
Q = [x for k in ('inherits="release"', 'lto=false', 'codegen-units=16') for x in ('--config', 'profile.quick.' + k)] + ['--profile', 'quick']
try:
    for f, s in cur.items(): open(f, 'wb').write(s.encode())
    r = subprocess.run(['cargo', 'test', '--no-run', '--lib', '-j', '3', *Q, '-p', 'cartalith-godot'], cwd=R, capture_output=True, text=True, encoding='utf-8', errors='replace')
    if r.returncode: print('\n'.join(re.findall(r'(?ms)^error.*?(?=\n\n)', r.stderr))[:6000]); sys.exit(1)
    e = re.search(r'Executable.*\((.*?\.exe)\)', r.stderr)[1]; shutil.copy2(e if ':' in e else R + '/' + e, sys.argv[1]); print('built', sys.argv[1])
finally:
    for f, b in orig.items(): open(f, 'wb').write(b)

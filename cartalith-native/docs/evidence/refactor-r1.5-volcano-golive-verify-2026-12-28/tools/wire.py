"""Builds g.rs into cartalith-godot's library tests, in the checker's own tree C:/cw/glv; every source is written back. wire.py <exe out>"""
import os, re, shutil, subprocess, sys
assert os.environ.get('CARGO_TARGET_DIR')
H = os.path.dirname(os.path.abspath(__file__)).replace('\\', '/'); R = 'C:/cw/glv/cartalith-native'; C = R + '/crates/'
GOD, PIT = C + 'cartalith-godot/src/lib.rs', C + 'cartalith-terrain/src/edifice_pits.rs'
orig = {f: open(f, 'rb').read() for f in (GOD, PIT)}; cur = {f: b.decode().replace('\r\n', '\n') for f, b in orig.items()}
def sub(f, a, b): assert cur[f].count(a) == 1, (f, cur[f].count(a), a); cur[f] = cur[f].replace(a, b)
sub(GOD, '#[cfg(test)]\nmod rock_column_tests;\n', f'#[cfg(test)]\nmod rock_column_tests;\n#[cfg(test)]\n#[allow(warnings)]\n#[path = "{H}/g.rs"]\nmod g;\n')
sub(PIT, 'pub const DRY_FLOOR_SHARE: f64 = 0.5;\n', 'pub const DRY_FLOOR_SHARE: f64 = 0.5;\n#[allow(warnings)]\npub static G_SEEN: std::sync::Mutex<Option<(Vec<f32>, Vec<f32>)>> = std::sync::Mutex::new(None);\n#[allow(warnings)]\npub static G_WIDE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);\n#[allow(warnings)]\npub static G_SUB: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);\n')
sub(PIT, '    let index = VolcanoIndex::round(edifices, gw, gh, |_| wrap);\n    let margin', '    let g_before = field[..n].to_vec(); let crater_only = crater_only && !G_WIDE.load(std::sync::atomic::Ordering::SeqCst);\n    let index = VolcanoIndex::round(edifices, gw, gh, |_| wrap);\n    let margin')
sub(PIT, '    out.craters = dried.iter().filter(|&&d| d).count();\n    out\n', '    out.craters = dried.iter().filter(|&&d| d).count();\n    *G_SEEN.lock().unwrap() = Some((g_before, field[..n].to_vec()));\n    out\n')
sub(PIT, '                if field[i] < floor && (field[i] as f64) >= sea_level {', '                if field[i] < floor && ((field[i] as f64) >= sea_level || G_SUB.load(std::sync::atomic::Ordering::SeqCst)) {')
Q = [x for k in ('inherits="release"', 'lto=false', 'codegen-units=16') for x in ('--config', 'profile.quick.' + k)] + ['--profile', 'quick']
try:
    for f, s in cur.items(): open(f, 'wb').write(s.encode())
    r = subprocess.run(['cargo', 'test', '--no-run', '--lib', '-j', '3', *Q, '-p', 'cartalith-godot'], cwd=R, capture_output=True, text=True, encoding='utf-8', errors='replace')
    if r.returncode: print('\n'.join(re.findall(r'(?ms)^error.*?(?=\n\n)', r.stderr))[:7000]); sys.exit(1)
    e = re.search(r'Executable.*\((.*?\.exe)\)', r.stderr)[1]; shutil.copy2(e if ':' in e else R + '/' + e, sys.argv[1]); print('built', sys.argv[1])
finally:
    for f, b in orig.items():
        open(f, 'wb').write(b); assert open(f, 'rb').read() == b

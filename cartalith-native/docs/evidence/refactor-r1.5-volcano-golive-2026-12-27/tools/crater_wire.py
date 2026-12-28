"""Builds crater.rs into cartalith-godot's library tests, with a look at the drying step; every source is written back. crater_wire.py <exe out> [before|nofill|joined]"""
import os, re, shutil, subprocess, sys
assert os.environ.get('CARGO_TARGET_DIR')
H = os.path.dirname(os.path.abspath(__file__)).replace('\\', '/'); R = 'C:/cw/pile/cartalith-native'; C = R + '/crates/'
GOD, PIT, PILE, TLIB = C + 'cartalith-godot/src/lib.rs', C + 'cartalith-terrain/src/edifice_pits.rs', C + 'cartalith-terrain/src/volcano_piles.rs', C + 'cartalith-terrain/src/lib.rs'
FS = (GOD, PIT, PILE, TLIB, C + 'cartalith-terrain/src/volcano_kinds.rs')
orig = {f: open(f, 'rb').read() for f in FS}; cur = {f: b.decode().replace('\r\n', '\n') for f, b in orig.items()}
if sys.argv[2:] == ['before']:  # the terrain crate as it was at eb061e8c1
    for f in FS[1:]: cur[f] = subprocess.run(['git', 'show', 'eb061e8c1:' + f.replace('C:/cw/pile/', '')], cwd='C:/cw/pile', capture_output=True, check=True).stdout.decode().replace('\r\n', '\n')
if sys.argv[2:] == ['nofill']:  # an old caldera cuts young cones too, as in the first form of the mend
    cur[PILE] = cur[PILE].replace('old: self.old * (1.0 - over.built / room)', 'old: self.old')
if sys.argv[2:] == ['joined']:  # old hollows joined
    cur[PILE] = cur[PILE].replace('old: self.old.max(o.old)', 'old: join(self.old, o.old, room)')
def sub(f, a, b, n=1): assert cur[f].count(a) == n, (f, cur[f].count(a), a); cur[f] = cur[f].replace(a, b)
sub(GOD, '#[cfg(test)]\nmod rock_column_tests;\n', f'#[cfg(test)]\nmod rock_column_tests;\n#[cfg(test)]\n#[allow(warnings)]\n#[path = "{H}/crater.rs"]\nmod crater;\n')
sub(PIT, 'pub const DRY_FLOOR_SHARE: f64 = 0.5;\n', 'pub const DRY_FLOOR_SHARE: f64 = 0.5;\n#[allow(warnings)]\npub static G_SEEN: std::sync::Mutex<Option<(Vec<f32>, Vec<f32>)>> = std::sync::Mutex::new(None);\n')
sub(PIT, '    let index = VolcanoIndex::round(edifices, gw, gh, |_| wrap);\n    let margin', '    let g_before = field[..n].to_vec();\n    let index = VolcanoIndex::round(edifices, gw, gh, |_| wrap);\n    let margin')
sub(PIT, '    out.craters = dried.iter().filter(|&&d| d).count();\n    out\n', '    out.craters = dried.iter().filter(|&&d| d).count();\n    *G_SEEN.lock().unwrap() = Some((g_before, field[..n].to_vec()));\n    out\n')
Q = [x for k in ('inherits="release"', 'lto=false', 'codegen-units=16') for x in ('--config', 'profile.quick.' + k)] + ['--profile', 'quick']
try:
    for f, s in cur.items(): open(f, 'wb').write(s.encode())
    r = subprocess.run(['cargo', 'test', '--no-run', '--lib', '-j', '3', *Q, '-p', 'cartalith-godot'], cwd=R, capture_output=True, text=True, encoding='utf-8', errors='replace')
    if r.returncode: print('\n'.join(re.findall(r'(?ms)^error.*?(?=\n\n)', r.stderr))[:7000]); sys.exit(1)
    e = re.search(r'Executable.*\((.*?\.exe)\)', r.stderr)[1]; shutil.copy2(e if ':' in e else R + '/' + e, sys.argv[1]); print('built', sys.argv[1])
finally:
    for f, b in orig.items():
        open(f, 'wb').write(b); assert open(f, 'rb').read() == b

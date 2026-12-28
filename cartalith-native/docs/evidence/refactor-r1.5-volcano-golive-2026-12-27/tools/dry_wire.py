"""Builds the harness `dry.rs` into cartalith-godot's library tests, with one look into `dry_active_craters`; every source is written back.
dry_wire.py <exe out> [before]   CARGO_TARGET_DIR must be set; no other cargo run on this tree. `before`: the step as it was at 8c5e0a2d7 (run it with V_BEFORE=1)."""
import os, re, shutil, subprocess, sys
assert os.environ.get('CARGO_TARGET_DIR')
H = os.path.dirname(os.path.abspath(__file__)).replace('\\', '/'); R = 'C:/cw/pile/cartalith-native'; C = R + '/crates/'
GOD, PIT = C + 'cartalith-godot/src/lib.rs', C + 'cartalith-terrain/src/edifice_pits.rs'
ATTR, LATE = C + 'cartalith-terrain/src/volcano_attr.rs', C + 'cartalith-engine/src/stages/late.rs'
orig = {f: open(f, 'rb').read() for f in (GOD, PIT, ATTR, LATE)}; cur = {f: b.decode().replace('\r\n', '\n') for f, b in orig.items()}
if sys.argv[2:] == ['before']:
    for f in (PIT, ATTR, LATE): cur[f] = subprocess.run(['git', 'show', '8c5e0a2d7:' + f.replace('C:/cw/pile/', '')], cwd='C:/cw/pile', capture_output=True, check=True).stdout.decode()
def sub(f, a, b): assert cur[f].count(a) == 1, (f, cur[f].count(a), a); cur[f] = cur[f].replace(a, b)
sub(GOD, '#[cfg(test)]\nmod rock_column_tests;\n', f'#[cfg(test)]\nmod rock_column_tests;\n#[cfg(test)]\n#[allow(warnings)]\n#[path = "{H}/dry.rs"]\nmod dry;\n')
sub(PIT, 'pub const DRY_FLOOR_SHARE: f64 = 0.5;\n', 'pub const DRY_FLOOR_SHARE: f64 = 0.5;\n#[allow(warnings)]\npub static V_POOL: std::sync::Mutex<Option<(Vec<f32>, Vec<f32>, Vec<bool>, bool, Vec<crate::PlacedEdifice>, Vec<f32>)>> = std::sync::Mutex::new(None);\n')
sub(PIT, "    // Raise each active summit zone's pooled cells to the dry floor.\n", "    let v_before = field[..n].to_vec();\n    // Raise each active summit zone's pooled cells to the dry floor.\n") if "    // Raise each active summit zone's pooled cells to the dry floor.\n" in cur[PIT] else sub(PIT, "    let index = VolcanoIndex::round(edifices, gw, gh, |_| wrap);\n", "    let v_before = field[..n].to_vec();\n    let index = VolcanoIndex::round(edifices, gw, gh, |_| wrap);\n")
sub(PIT, '    out.craters = dried.iter().filter(|&&d| d).count();\n    out\n', '    out.craters = dried.iter().filter(|&&d| d).count();\n    let v_sea = v_sea; *V_POOL.lock().unwrap() = Some((v_before, filled, v_sea, wrap, edifices.to_vec(), field[..n].to_vec()));\n    out\n')
sub(PIT, '    while let Some(Reverse((hb, c))) = heap.pop() {\n        let hc = f32::from_bits(hb);\n        for j in nb(c).into_iter().flatten() {\n            if closed[j] {\n                continue;\n            }\n            closed[j] = true;\n            if filled[j] < hc {', '    let v_sea: Vec<bool> = (0..n).map(|i| closed[i] && f64::from(field[i]) < sea_level).collect();\n    while let Some(Reverse((hb, c))) = heap.pop() {\n        let hc = f32::from_bits(hb);\n        for j in nb(c).into_iter().flatten() {\n            if closed[j] {\n                continue;\n            }\n            closed[j] = true;\n            if filled[j] < hc {')
Q = [x for k in ('inherits="release"', 'lto=false', 'codegen-units=16') for x in ('--config', 'profile.quick.' + k)] + ['--profile', 'quick']
try:
    for f, s in cur.items(): open(f, 'wb').write(s.encode())
    r = subprocess.run(['cargo', 'test', '--no-run', '--lib', '-j', '3', *Q, '-p', 'cartalith-godot'], cwd=R, capture_output=True, text=True, encoding='utf-8', errors='replace')
    if r.returncode: print('\n'.join(re.findall(r'(?ms)^error.*?(?=\n\n)', r.stderr))[:7000]); sys.exit(1)
    e = re.search(r'Executable.*\((.*?\.exe)\)', r.stderr)[1]; shutil.copy2(e if ':' in e else R + '/' + e, sys.argv[1]); print('built', sys.argv[1])
finally:
    for f, b in orig.items():
        open(f, 'wb').write(b); assert open(f, 'rb').read() == b

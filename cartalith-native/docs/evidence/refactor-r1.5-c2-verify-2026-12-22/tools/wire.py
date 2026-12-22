"""Wires c2v.rs into cartalith-godot and a copy of the land (and temperature) after every stage into the engine's tails, builds the lib test,
copies the exe out, restores the sources in `finally` and checks them byte for byte.
  wire.py <workspace> <exe out> [cargo args, e.g. --release] [<file under the workspace>@@<old>@@<new> ...]   (the last form: a change to measure)"""
import os, re, shutil, subprocess, sys
W, OUT = sys.argv[1] + '/', sys.argv[2]; HERE = os.path.dirname(os.path.abspath(__file__)).replace('\\', '/')
E = W + 'crates/cartalith-engine/src/'; TAILS, LIB, GOD = E + 'tails.rs', E + 'lib.rs', W + 'crates/cartalith-godot/src/lib.rs'
MUT = [m.split('@@') for m in sys.argv[3:] if '@@' in m]
files = {TAILS, LIB, GOD, E + 'stages/late.rs'} | {W + m[0] for m in MUT}
orig = {f: open(f, 'rb').read() for f in files}
def write(f, t): open(f, 'wb').write((t.replace('\n', '\r\n') if b'\r\n' in orig[f] else t).encode())
SKIP = ('land_to_trace', 'river_trace', 'water_sites', 'vent_ground', 'carve_lithology')
try:
    cur = {f: orig[f].decode().replace('\r\n', '\n') for f in files}
    for f, a, b in MUT:
        assert cur[W + f].count(a) == 1, (f, cur[W + f].count(a)); cur[W + f] = cur[W + f].replace(a, b)
    LATE = E + 'stages/late.rs'; b = '    if let Some(belt) = orogen_belt {\n'; assert cur[LATE].count(b) == 1  # V_NOBREACH=1 leaves S22 out
    cur[LATE] = cur[LATE].replace(b, '    if let Some(belt) = orogen_belt.filter(|_| std::env::var("V_NOBREACH").is_err()) {\n')
    out, name = [], None
    for l in cur[TAILS].split('\n'):
        out.append(l)
        m = re.match(r'\s+(?:let \w+ = )?(?:carve|passes|late)::(\w+)\(', l)
        if m: name = m[1]
        if name and l.rstrip().endswith(');'):
            if name not in SKIP: out.append(f'    crate::snap("{name}", st);')
            name = None
    cur[TAILS] = '\n'.join(out); n = cur[TAILS].count('crate::snap(')
    cur[LIB] += '''
/// Measuring only: the land and the temperature after every stage of the tail.
pub static SNAP: std::sync::Mutex<Vec<(&'static str, Vec<f32>, Vec<f32>)>> = std::sync::Mutex::new(Vec::new());
fn snap(name: &'static str, st: &stages::GenState) { if std::env::var("V_SNAP").is_ok() { SNAP.lock().unwrap().push((name, st.field.clone(), st.temperature.clone())); } }
/// Measuring only.
pub fn snap_ela(lat: f64) -> f64 { cartalith_erosion::ela_m_at_latitude(lat) }
'''
    assert cur[GOD].count('mod peak_refit_harness;\n') == 1
    cur[GOD] = cur[GOD].replace('mod peak_refit_harness;\n', f'mod peak_refit_harness;\n#[cfg(test)]\n#[path = "{HERE}/c2v.rs"]\nmod c2v;\n')
    for f, t in cur.items(): write(f, t)
    r = subprocess.run(['cargo', 'test', '-j', '4', '-p', 'cartalith-godot', '--lib', '--no-run', *[x for x in sys.argv[3:] if '@@' not in x]], cwd=W, capture_output=True, text=True, encoding='utf-8', errors='replace')
    m = re.search(r'Executable.*\((.*?\.exe)\)', r.stderr)
    if r.returncode or not m: print('\n'.join(re.findall(r'(?ms)^error.*?(?=\n\n)', r.stderr))[:7000]); sys.exit(1)
    shutil.copy2(m[1], OUT); print('built', OUT, 'snaps', n)
finally:
    for f, b in orig.items(): open(f, 'wb').write(b)
assert all(open(f, 'rb').read() == b for f, b in orig.items())

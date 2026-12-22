"""LC-31's measuring binary: the C-2 verifier's counters (`c2v.rs`, unchanged) with `lc31.rs` as a child module that may read their private parts,
the land after every stage of the tail (`cartalith_engine::SNAP`), and what the river carve was handed (`CARVE_IN`). Env in the binary:
V_RULE=c2 carves by C-2's fixed drop; V_NOBREACH=1 leaves S22 out; V_CAP=2 doubles the depth of its notch. Builds the lib test, copies the exe out, restores the sources in `finally`.
  wire.py <workspace> <exe or dll out> [cargo args] [<file under the workspace>@@<old>@@<new> ...]"""
import os, re, shutil, subprocess, sys
W, OUT = sys.argv[1] + '/', sys.argv[2]; HERE = os.path.dirname(os.path.abspath(__file__)).replace('\\', '/')
V = os.path.abspath(HERE + '/../../refactor-r1.5-c2-verify-2026-12-22/tools').replace('\\', '/')
E = W + 'crates/cartalith-engine/src/'; TAILS, LIB, GOD, LATE, CARVE = E + 'tails.rs', E + 'lib.rs', W + 'crates/cartalith-godot/src/lib.rs', E + 'stages/late.rs', E + 'stages/carve.rs'
MUT = [m.split('@@') for m in sys.argv[3:] if '@@' in m]
files = {TAILS, LIB, GOD, LATE, CARVE, W + 'crates/cartalith-godot/src/params.rs'} | {W + m[0] for m in MUT}
orig = {f: open(f, 'rb').read() for f in files}
def write(f, t): open(f, 'wb').write((t.replace('\n', '\r\n') if b'\r\n' in orig[f] else t).encode())
SKIP = ('land_to_trace', 'river_trace', 'water_sites', 'vent_ground', 'carve_lithology')
# Its own profile, to build in minutes: the release one without the whole-program pass. Rust's floats do not depend on it.
QUICK = [x for k in ('inherits="release"', 'lto=false', 'codegen-units=16') for x in ('--config', 'profile.lc31.' + k)] + ['--profile', 'lc31']
try:
    cur = {f: orig[f].decode().replace('\r\n', '\n') for f in files}
    def sub(f, a, b): assert cur[f].count(a) == 1, (f, cur[f].count(a), a); cur[f] = cur[f].replace(a, b)
    for f, a, b in MUT: sub(W + f, a, b)
    sub(LATE, '    if let Some(belt) = orogen_belt {\n', '    if let Some(belt) = orogen_belt.filter(|_| std::env::var("V_NOBREACH").is_err()) {\n')
    a = '        if causal.0 {\n            cartalith_terrain::orogen::breach_belt_valleys'
    sub(LATE, a, '''        let env = |k: &str| std::env::var(k).ok();
        let causal = Causal(causal.0 && env("V_RULE").is_none_or(|v| v != "c2"));
        let max_depth = max_depth * env("V_CAP").map_or(1.0, |v| v.parse().unwrap());
''' + a)
    a = '    let mut rmask = vec![0u8; gw * gh];\n'
    sub(CARVE, a, '''    let causal = Causal(causal.0 && !std::env::var("V_RULE").is_ok_and(|v| v == "c2"));
    if std::env::var("V_SNAP").is_ok() {
        *crate::CARVE_IN.lock().unwrap() = Some(crate::CarveIn { field: field.to_vec(), polys: polys.clone(), half_ws: half_ws.clone(), recv: ch.recv.clone(), lake_surface: lake_surface.clone(), flow: flow.clone() });
    }
''' + a)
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
/// Measuring only: what the river carve was handed.
pub struct CarveIn { pub field: Vec<f32>, pub polys: Vec<Vec<(f64, f64)>>, pub half_ws: Vec<f64>, pub recv: Vec<i32>, pub lake_surface: Option<Vec<f32>>, pub flow: Vec<f32> }
/// Measuring only.
pub static CARVE_IN: std::sync::Mutex<Option<CarveIn>> = std::sync::Mutex::new(None);
'''
    if OUT.endswith('.dll'):
        # The library for `app_tiles.gd`: the arm by V_RULE (today, c2, new), and `fit.rs`.
        P = W + 'crates/cartalith-godot/src/params.rs'; a = '    p.passes.glacial_ela = true;\n'
        sub(P, a, a + '    p.causal_tail = std::env::var("V_RULE").is_ok_and(|v| v != "today");\n')
        cur[GOD] += f'\n#[path = "{HERE}/fit.rs"]\nmod v_fit;\n'
        for f, t in cur.items(): write(f, t)
        r = subprocess.run(['cargo', 'build', '-j', '3', *QUICK, '-p', 'cartalith-godot'], cwd=W, capture_output=True, text=True, encoding='utf-8', errors='replace')
        if r.returncode: print('\n'.join(re.findall(r'(?ms)^error.*?(?=\n\n)', r.stderr))[:7000]); sys.exit(1)
        shutil.copy2(os.environ['CARGO_TARGET_DIR'] + '/lc31/cartalith_godot.dll', OUT); print('built', OUT); sys.exit(0)
    c2v = open(V + '/c2v.rs', encoding='utf-8').read().replace('#[path = "edits.rs"]', f'#[path = "{V}/edits.rs"]').replace('#[path = "load.rs"]', f'#[path = "{V}/load.rs"]')
    c2v += f'\n#[path = "{HERE}/lc31.rs"]\nmod lc31;\n'
    tmp = os.path.abspath(OUT).replace('\\', '/') + '.c2v.rs'; open(tmp, 'w', encoding='utf-8', newline='\n').write(c2v)
    sub(GOD, 'mod peak_refit_harness;\n', f'mod peak_refit_harness;\n#[cfg(test)]\n#[path = "{tmp}"]\nmod c2v;\n')
    for f, t in cur.items(): write(f, t)
    r = subprocess.run(['cargo', 'test', '-j', '3', *QUICK, '-p', 'cartalith-godot', '--lib', '--no-run', *[x for x in sys.argv[3:] if '@@' not in x]], cwd=W, capture_output=True, text=True, encoding='utf-8', errors='replace')
    m = re.search(r'Executable.*\((.*?\.exe)\)', r.stderr)
    if r.returncode or not m: print('\n'.join(re.findall(r'(?ms)^error.*?(?=\n\n)', r.stderr))[:7000]); sys.exit(1)
    exe = m[1] if os.path.isabs(m[1]) else W + m[1]
    shutil.copy2(exe, OUT); print('built', OUT, 'snaps', n)
finally:
    for f, b in orig.items(): open(f, 'wb').write(b)
assert all(open(f, 'rb').read() == b for f, b in orig.items())

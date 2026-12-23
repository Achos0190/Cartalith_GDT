"""LC-32's measuring programs: builds the `cartalith-godot` lib test (or the library for `app_tiles.gd`) with `lc32.rs` wired in, copies it out and restores
the sources in `finally`. The quick profile is the release one without the whole-program pass; Rust's floats do not depend on it.
  wire.py <workspace> <out .exe or .dll> [trace] [mod=<file to wire in place of lc32.rs>] [<file under the workspace>@@<old>@@<new> ...]
`trace` turns the `stage-trace` feature on and lets every traced grid print its step at the date line instead of its digest (LC_GW: the grid's width)."""
import os, re, shutil, subprocess, sys
W, OUT = sys.argv[1] + '/', sys.argv[2]; HERE = os.path.dirname(os.path.abspath(__file__)).replace('\\', '/')
TR, GOD = W + 'crates/cartalith-terrain/src/stage_trace.rs', W + 'crates/cartalith-godot/src/lib.rs'
MUT = [m.split('@@') for m in sys.argv[3:] if '@@' in m]; TRACE = 'trace' in sys.argv[3:]
orig = {f: open(f, 'rb').read() for f in {TR, GOD} | {W + m[0] for m in MUT}}
cur = {f: b.decode().replace('\r\n', '\n') for f, b in orig.items()}
def sub(f, a, b): assert cur[f].count(a) == 1, (f, cur[f].count(a), a); cur[f] = cur[f].replace(a, b)
def write(f, t): open(f, 'wb').write((t.replace('\n', '\r\n') if b'\r\n' in orig[f] else t).encode())
QUICK = [x for k in ('inherits="release"', 'lto=false', 'codegen-units=16') for x in ('--config', 'profile.lc32.' + k)] + ['--profile', 'lc32']
if TRACE:
    for t, back in (('f32', 'f64::from(*x)'), ('u16', '*x'), ('u8', '*x')):
        if t == 'f32':
            sub(TR, 'impl TraceValue for [f32] {\n    fn trace_value(&self) -> String {\n', 'impl TraceValue for [f32] {\n    fn trace_value(&self) -> String {\n        if let Some(s) = seam_step(self) { return s; }\n')
    cur[TR] += '''
/// Measuring only: the mean step between the last and the first column over the median of all other neighbouring columns, and how many of those step more.
fn seam_step(v: &[f32]) -> Option<String> {
    let gw: usize = std::env::var("LC_GW").ok()?.parse().ok()?;
    let gh = v.len() / gw;
    if gh * gw != v.len() || gh < gw / 4 { return None; }
    let mut d: Vec<f64> = (0..gw).map(|x| (0..gh).map(|y| (f64::from(v[y * gw + x]) - f64::from(v[y * gw + (x + 1) % gw])).abs()).sum::<f64>() / gh as f64).collect();
    let seam = d.pop().unwrap();
    let more = d.iter().filter(|&&q| q >= seam).count();
    d.sort_by(f64::total_cmp);
    Some(format!("[{:.2} x median, {more} columns step more, {seam:.2e}]", seam / d[gw / 2].max(1e-30)))
}
'''
SRC = next((m[4:] for m in sys.argv[3:] if m.startswith('mod=')), HERE + '/lc32.rs')
mod = f'\n#[path = "{SRC}"]\nmod lc32;\n'
cur[GOD] += mod if OUT.endswith('.dll') else mod.replace('#[path', '#[cfg(test)]\n#[path')
for f, a, b in MUT: sub(W + f, a, b)
if OUT.endswith('.dll'):
    # The library for `app_tiles.gd`: the arm by V_FIT (OG-11c on a region: V_OPEN), and the app's own turn made half way round, without its smoothing of the old edge.
    P, C = W + 'crates/cartalith-godot/src/params.rs', W + 'crates/cartalith-engine/src/center.rs'
    for f in (P, C): orig[f] = open(f, 'rb').read(); cur[f] = orig[f].decode().replace('\r\n', '\n')
    a = '    p.passes.glacial_ela = true;\n'; sub(P, a, a + '    p.seam_fit = std::env::var("V_FIT").is_ok();\n    p.largest_sea_open = std::env::var("V_OPEN").is_ok();\n')
    sub(C, 'let off = best_empty_column(&ws.field, None, gw, gh, ws.sea_level);', 'let off = gw / 2;')
    sub(C, 'feather_seam_x(a, gw, gh, sc, 2);', 'let _ = a;')
try:
    for f, t in cur.items(): write(f, t)
    if OUT.endswith('.dll'): cmd = ['cargo', 'build', '-j', '3', *QUICK, '-p', 'cartalith-godot']
    else: cmd = ['cargo', 'test', '-j', '3', *QUICK, '-p', 'cartalith-godot', '--lib', '--no-run'] + (['--features', 'cartalith-engine/stage-trace'] if TRACE else [])
    r = subprocess.run(cmd, cwd=W, capture_output=True, text=True, encoding='utf-8', errors='replace')
    if r.returncode: print('\n'.join(re.findall(r'(?ms)^error.*?(?=\n\n)', r.stderr))[:7000] or r.stderr[-2000:]); sys.exit(1)
    if OUT.endswith('.dll'): exe = os.environ['CARGO_TARGET_DIR'] + '/lc32/cartalith_godot.dll'
    else: exe = re.search(r'Executable.*\((.*?\.exe)\)', r.stderr)[1]; exe = exe if os.path.isabs(exe) else W + exe
    shutil.copy2(exe, OUT); print('built', OUT)
finally:
    for f, b in orig.items(): open(f, 'wb').write(b)

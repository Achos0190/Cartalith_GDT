"""SW-1's measuring binary: the probes of `wire_v.py` (the land and the discharge round the carve), `dq.rs`, `spots.rs`, and an environment hook at
the end of `params::defaults`: SW1_OFF holds the letters of the switches to turn off (c causal order, k crater ages, v volcano ages). Quick profile
(release without the whole-program pass; the digests do not depend on it). Restores every source in `finally`.  wire_all.py <workspace> <exe out> <coast exe out>"""
import hashlib, os, re, shutil, subprocess, sys
W, OUT, COAST = sys.argv[1] + '/', sys.argv[2], sys.argv[3]; HERE = os.path.dirname(os.path.abspath(__file__)).replace('\\', '/')
E = W + 'crates/cartalith-engine/src/'; LIB, CARVE, GOD, PAR = E + 'lib.rs', E + 'stages/carve.rs', W + 'crates/cartalith-godot/src/lib.rs', W + 'crates/cartalith-godot/src/params.rs'
orig = {f: open(f, 'rb').read() for f in (LIB, CARVE, GOD, PAR)}
def put(f, pairs):
    b = orig[f].decode(); nl = '\r\n' if '\r\n' in b else '\n'; t = b.replace('\r\n', '\n')
    for a, c in pairs:
        assert t.count(a) == 1, (f, t.count(a), a); t = t.replace(a, c)
    open(f, 'wb').write(t.replace('\n', nl).encode())
QUICK = [x for k in ('inherits="release"', 'lto=false', 'codegen-units=16') for x in ('--config', 'profile.lc31v.' + k)] + ['--profile', 'lc31v']
try:
    put(CARVE, [
        ('    let mut rmask = vec![0u8; gw * gh];\n', '    crate::LV_SNAP.lock().unwrap().push(("pre_carve", field.to_vec()));\n    let mut rmask = vec![0u8; gw * gh];\n'),
        ('    drop((lake_surface, flow));\n', '    crate::LV_SNAP.lock().unwrap().push(("post_carve", field.to_vec()));\n    crate::LV_SNAP.lock().unwrap().push(("trace_flow", flow.clone()));\n    drop((lake_surface, flow));\n')])
    open(LIB, 'ab').write(b'/// Measuring only.\npub static LV_SNAP: std::sync::Mutex<Vec<(&\'static str, Vec<f32>)>> = std::sync::Mutex::new(Vec::new());\n')
    put(GOD, [('mod peak_refit_harness;\n', f'mod peak_refit_harness;\n#[cfg(test)]\n#[path = "{HERE}/dq.rs"]\nmod dq;\n#[cfg(test)]\n#[path = "{HERE}/spots.rs"]\nmod spots;\n')])
    t = orig[PAR].decode().replace('\r\n', '\n'); i = t.index('pub fn defaults() -> WorldParams {'); j = t.index('\n    p\n}\n', i)
    t = t[:j] + '\n    let off = std::env::var("SW1_OFF").unwrap_or_default();\n    if off.contains(\'c\') { p.causal_tail = false; }\n    if off.contains(\'k\') { p.crater.own_age = false; }\n    if off.contains(\'v\') { p.volc.age_weathering = false; }' + t[j:]
    open(PAR, 'wb').write(t.replace('\n', '\r\n' if b'\r\n' in orig[PAR] else '\n').encode())
    r = subprocess.run(['cargo', 'test', '-j', '3', '-p', 'cartalith-godot', '--lib', '--test', 'coast_detail', '--no-run', *QUICK], cwd=W, capture_output=True, text=True, encoding='utf-8', errors='replace')
    m = re.search(r'Executable.*\((.*?cartalith_godot-.*?\.exe)\)', r.stderr); c = re.search(r'Executable.*\((.*?coast_detail-.*?\.exe)\)', r.stderr)
    if r.returncode or not m or not c: print('\n'.join(re.findall(r'(?ms)^error.*?(?=\n\n)', r.stderr))[:6000]); sys.exit(1)
    shutil.copy2(m[1], OUT); shutil.copy2(c[1], COAST); print('built', m[1], c[1])
finally:
    for f, b in orig.items(): open(f, 'wb').write(b)
assert all(open(f, 'rb').read() == b for f, b in orig.items())

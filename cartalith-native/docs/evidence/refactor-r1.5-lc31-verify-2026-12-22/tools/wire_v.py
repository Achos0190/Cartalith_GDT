"""The LC-31 verifier's measuring binary: wires `lv.rs` into `cartalith-godot`'s tests, with three probes in the engine (the land before and
after the belt breach and before and after the river carve; `LV_SNAP`) and an env switch `V_RULE=c2` that makes the causal order use the
reference's breach and fixed-fall carve (C-2 as verified). Builds the lib test with the quick profile, copies the exe, restores the
sources in `finally` (bytes checked).   wire_v.py <workspace> <exe out>"""
import hashlib, os, re, shutil, subprocess, sys
W, OUT = sys.argv[1] + '/', sys.argv[2]; HERE = os.path.dirname(os.path.abspath(__file__)).replace('\\', '/')
E = W + 'crates/cartalith-engine/src/'; LIB, LATE, CARVE, GOD = E + 'lib.rs', E + 'stages/late.rs', E + 'stages/carve.rs', W + 'crates/cartalith-godot/src/lib.rs'
orig = {f: open(f, 'rb').read() for f in (LIB, LATE, CARVE, GOD)}
def put(f, pairs):
    b = orig[f].decode(); nl = '\r\n' if '\r\n' in b else '\n'; t = b.replace('\r\n', '\n')
    for a, c in pairs:
        assert t.count(a) == 1, (f, t.count(a), a); t = t.replace(a, c)
    open(f, 'wb').write(t.replace('\n', nl).encode())
PROBE = '''/// Measuring only: the land at named points of the tail.
pub static LV_SNAP: std::sync::Mutex<Vec<(&'static str, Vec<f32>)>> = std::sync::Mutex::new(Vec::new());
'''
QUICK = [x for k in ('inherits="release"', 'lto=false', 'codegen-units=16') for x in ('--config', 'profile.lc31v.' + k)] + ['--profile', 'lc31v']
try:
    put(LATE, [
        ('    let (gw, gh) = (p.gw, p.gh);\n    // Ruling CU item 1, the late drain', '    let (gw, gh) = (p.gw, p.gh);\n    crate::LV_SNAP.lock().unwrap().push(("pre_breach", field.to_vec()));\n    // Ruling CU item 1, the late drain'),
        ('        if causal.0 {\n            cartalith_terrain::orogen::breach_belt_valleys', '        if causal.0 && std::env::var("V_RULE").map_or(true, |v| v != "c2") {\n            cartalith_terrain::orogen::breach_belt_valleys'),
        ('    cartalith_terrain::stage_trace!("generate_terrain_inner", "S22 late belt breach", "field" => field);', '    crate::LV_SNAP.lock().unwrap().push(("post_breach", field.to_vec()));\n    cartalith_terrain::stage_trace!("generate_terrain_inner", "S22 late belt breach", "field" => field);')])
    put(CARVE, [
        ('    let mut rmask = vec![0u8; gw * gh];\n', '    crate::LV_SNAP.lock().unwrap().push(("pre_carve", field.to_vec()));\n    let mut rmask = vec![0u8; gw * gh];\n'),
        ('        if causal.0 {\n            let grade', '        if causal.0 && std::env::var("V_RULE").map_or(true, |v| v != "c2") {\n            let grade'),
        ('    drop((lake_surface, flow));\n', '    crate::LV_SNAP.lock().unwrap().push(("post_carve", field.to_vec()));\n    crate::LV_SNAP.lock().unwrap().push(("trace_flow", flow.clone()));\n    drop((lake_surface, flow));\n')])
    open(LIB, 'ab').write(PROBE.encode())
    put(GOD, [('mod peak_refit_harness;\n', f'mod peak_refit_harness;\n#[cfg(test)]\n#[path = "{HERE}/lv.rs"]\nmod lv;\n')])
    r = subprocess.run(['cargo', 'test', '-j', '3', '-p', 'cartalith-godot', '--lib', '--no-run', *QUICK], cwd=W, capture_output=True, text=True, encoding='utf-8', errors='replace')
    m = re.search(r'Executable.*\((.*?\.exe)\)', r.stderr)
    if r.returncode or not m: print('\n'.join(re.findall(r'(?ms)^error.*?(?=\n\n)', r.stderr))[:6000]); sys.exit(1)
    shutil.copy2(m[1], OUT); print('built', m[1])
finally:
    for f, b in orig.items(): open(f, 'wb').write(b)
assert all(hashlib.sha256(open(f, 'rb').read()).digest() == hashlib.sha256(b).digest() for f, b in orig.items())

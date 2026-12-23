"""The SW-1 verifier's measuring binary (from the LC-31 verifier's `wire_v.py`): wires `sv.rs` into `cartalith-godot`'s tests, with three probes in the engine (the land before and
after the belt breach and before and after the river carve; `LV_SNAP`) and an env switch `V_RULE=c2` that makes the causal order use the
reference's breach and fixed-fall carve (C-2 as verified). Builds the lib test with the quick profile, copies the exe, restores the
sources in `finally` (bytes checked).   wire_v.py <workspace> <exe out>"""
import hashlib, os, re, shutil, subprocess, sys
W, OUT, COAST = sys.argv[1] + '/', sys.argv[2], sys.argv[3]; HERE = os.path.dirname(os.path.abspath(__file__)).replace('\\', '/')
E = W + 'crates/cartalith-engine/src/'; LIB, LATE, CARVE, GOD = E + 'lib.rs', E + 'stages/late.rs', E + 'stages/carve.rs', W + 'crates/cartalith-godot/src/lib.rs'
PAR = W + 'crates/cartalith-godot/src/params.rs'
BH = W + 'crates/cartalith-godot/src/border_harness.rs'
FH, G1 = W + 'crates/cartalith-godot/src/fh_r2_baseline.rs', W + 'crates/cartalith-godot/src/g1_baseline.rs'
orig = {f: open(f, 'rb').read() for f in (LIB, LATE, CARVE, GOD, PAR, BH, FH, G1)}
def put(f, pairs):
    b = orig[f].decode(); nl = '\r\n' if '\r\n' in b else '\n'; t = b.replace('\r\n', '\n')
    for a, c in pairs:
        assert t.count(a) == 1, (f, t.count(a), a); t = t.replace(a, c)
    open(f, 'wb').write(t.replace('\n', nl).encode())
PROBE = '''/// Measuring only: the land at named points of the tail.
pub static LV_SNAP: std::sync::Mutex<Vec<(&'static str, Vec<f32>)>> = std::sync::Mutex::new(Vec::new());
'''
QUICK = [x for k in ('inherits="release"', 'lto=false', 'codegen-units=16') for x in ('--config', 'profile.sw1v.' + k)] + ['--profile', 'sw1v']
try:
    put(LATE, [
        ('    let (gw, gh) = (p.gw, p.gh);\n    // Ruling CU item 1, the late drain', '    let (gw, gh) = (p.gw, p.gh);\n    crate::LV_SNAP.lock().unwrap().push(("pre_breach", field.to_vec()));\n    // Ruling CU item 1, the late drain'),
        ('        if causal.0 {\n            cartalith_terrain::orogen::breach_belt_valleys', '        if causal.0 && std::env::var("V_RULE").map_or(true, |v| v != "c2") {\n            cartalith_terrain::orogen::breach_belt_valleys'),
        ('    cartalith_terrain::stage_trace!("generate_terrain_inner", "S22 late belt breach", "field" => field);', '    crate::LV_SNAP.lock().unwrap().push(("post_breach", field.to_vec()));\n    cartalith_terrain::stage_trace!("generate_terrain_inner", "S22 late belt breach", "field" => field);')])
    put(CARVE, [
        ('    let mut rmask = vec![0u8; gw * gh];\n', '    crate::LV_SNAP.lock().unwrap().push(("pre_carve", field.to_vec()));\n    if let Ok(v) = std::env::var("V_DBG") { let (cx, cy): (i64, i64) = { let mut it = v.split(\',\').map(|x| x.parse::<i64>().unwrap()); (it.next().unwrap(), it.next().unwrap()) }; for (k, pts) in polys.iter().enumerate() { if pts.iter().any(|q| (q.0 as i64 - cx).abs() <= 1 && (q.1 as i64 - cy).abs() <= 1) { let tail: Vec<String> = pts.iter().rev().take(5).map(|q| format!("({},{})", q.0 as i64, q.1 as i64)).collect(); let (lx, ly) = pts.last().map_or((0, 0), |q| (q.0 as usize, q.1 as usize)); println!("DBG poly {k} len {} half_w {:.2} last5(rev) {} recv_of_last {} lake_end {}", pts.len(), half_ws[k], tail.join(" "), ch.recv[ly * gw + lx], lake_surface.as_deref().map_or(0.0, |l| l[ly * gw + lx] - field[ly * gw + lx])); } } }\n    let mut rmask = vec![0u8; gw * gh];\n'),
        ('        if causal.0 {\n            let grade', '        if causal.0 && std::env::var("V_RULE").map_or(true, |v| v != "c2") {\n            let grade'),
        ('    drop((lake_surface, flow));\n', '    crate::LV_SNAP.lock().unwrap().push(("post_carve", field.to_vec()));\n    crate::LV_SNAP.lock().unwrap().push(("trace_flow", flow.clone()));\n    drop((lake_surface, flow));\n')])
    open(LIB, 'ab').write(PROBE.encode())
    # The two tests that took another seed read it from the environment here (BH_SEED, PORT_SEED), so the old seed can be run against both arms.
    put(BH, [('generate(912345, 384, 0.0)', 'generate(std::env::var("BH_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(912345), 384, 0.0)'), ('generate(912345, 384, 0.6)', 'generate(std::env::var("BH_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(912345), 384, 0.6)')])
    put(GOD, [('let own = world_of(1);', 'let own = world_of(std::env::var("PORT_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(1));'), ('mod peak_refit_harness;\n', f'mod peak_refit_harness;\n#[cfg(test)]\n#[path = "{HERE}/sv.rs"]\nmod sv;\n')])
    # SVV_OFF holds the letters of the switches to force off at the end of `params::defaults` (c causal order, k crater ages, v volcano ages): the
    # same binary then makes today's worlds. Measuring only; the gates of the verifier read it.
    t = orig[PAR].decode().replace('\r\n', '\n'); i = t.index('pub fn defaults() -> WorldParams {'); j = t.index('\n    p\n}\n', i)
    t = t[:j] + '\n    let off = std::env::var("SVV_OFF").unwrap_or_default();\n    if off.contains(\'c\') { p.causal_tail = false; }\n    if off.contains(\'k\') { p.crater.own_age = false; }\n    if off.contains(\'v\') { p.volc.age_weathering = false; }' + t[j:]
    open(PAR, 'wb').write(t.replace('\n', '\r\n' if b'\r\n' in orig[PAR] else '\n').encode())
    if os.environ.get('SVV_OLD'):
        # The two ignored baselines as they stood before SW-1 (cdfd4f7ad): with the three switches forced off every pin in them must hold.
        for f in (FH, G1):
            open(f, 'wb').write(subprocess.run(['git', 'show', 'cdfd4f7ad:cartalith-native/crates/cartalith-godot/src/' + os.path.basename(f)], cwd=W, capture_output=True, check=True).stdout)
    r = subprocess.run(['cargo', 'test', '-j', '3', '-p', 'cartalith-godot', '--lib', '--test', 'coast_detail', '--no-run', *QUICK], cwd=W, capture_output=True, text=True, encoding='utf-8', errors='replace')
    m = re.search(r'Executable.*\((.*?cartalith_godot-.*?\.exe)\)', r.stderr); c = re.search(r'Executable.*\((.*?coast_detail-.*?\.exe)\)', r.stderr)
    if r.returncode or not m or not c: print('\n'.join(re.findall(r'(?ms)^error.*?(?=\n\n)', r.stderr))[:6000]); sys.exit(1)
    shutil.copy2(m[1], OUT); shutil.copy2(c[1], COAST); print('built', m[1], c[1])
finally:
    for f, b in orig.items(): open(f, 'wb').write(b)
assert all(hashlib.sha256(open(f, 'rb').read()).digest() == hashlib.sha256(b).digest() for f, b in orig.items())

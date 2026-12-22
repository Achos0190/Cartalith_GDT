"""Builds C-2's measuring binary: wires `causal_measure.rs` and `causal_frames.rs` into `cartalith-godot`'s tests and a probe of the ice
into the engine (what `RockContext::glacial` was handed, and what the kernel left, before the strip and the rebound; and the land the
river carve found), builds the
lib test, copies the exe away and restores the sources in `finally` (hash checked). The probe copies and changes nothing.
  measure.py <workspace dir> <exe out> [--release]
Then: CM_WORLDS=... CM_DUMP=... CM_FRAMES=... <exe> causal_measure --ignored --nocapture --test-threads 1"""
import hashlib, os, re, shutil, subprocess, sys
W, OUT = sys.argv[1] + '/', sys.argv[2]; HERE = os.path.dirname(os.path.abspath(__file__)).replace('\\', '/')
ENG, GOD = W + 'crates/cartalith-engine/src/lib.rs', W + 'crates/cartalith-godot/src/lib.rs'
CARVE = W + 'crates/cartalith-engine/src/stages/carve.rs'
orig = {f: open(f, 'rb').read() for f in (ENG, GOD, CARVE)}
def put(f, pairs):
    b = orig[f].decode(); nl = '\r\n' if '\r\n' in b else '\n'; t = b.replace('\r\n', '\n')
    for a, c in pairs:
        assert t.count(a) == 1, (f, t.count(a), a); t = t.replace(a, c)
    open(f, 'wb').write(t.replace('\n', nl).encode())
PROBE = '''/// Measuring only.
pub struct IceProbe { pub before: Vec<f32>, pub temperature: Vec<f32>, pub after: Vec<f32> }
/// Measuring only.
pub static ICE_PROBE: std::sync::Mutex<Vec<IceProbe>> = std::sync::Mutex::new(Vec::new());
/// Measuring only: the land the river carve found.
pub static CARVE_PROBE: std::sync::Mutex<Vec<f32>> = std::sync::Mutex::new(Vec::new());
'''
try:
    put(CARVE, [('    let mut rmask = vec![0u8; gw * gh];\n', '    *crate::CARVE_PROBE.lock().unwrap() = field.to_vec();\n    let mut rmask = vec![0u8; gw * gh];\n')])
    put(ENG, [('        // GF-2 (§4.9): glacial lowering strips regolith first.\n', '        ICE_PROBE.lock().unwrap().push(IceProbe { before: pre.clone(), temperature: temperature.to_vec(), after: field.clone() });\n        // GF-2 (§4.9): glacial lowering strips regolith first.\n')])
    open(ENG, 'ab').write(PROBE.encode())
    put(GOD, [('mod peak_refit_harness;\n', f'mod peak_refit_harness;\n#[cfg(test)]\n#[path = "{HERE}/causal_measure.rs"]\nmod causal_measure;\n#[cfg(test)]\n#[path = "{HERE}/causal_frames.rs"]\nmod causal_frames;\n')])
    r = subprocess.run(['cargo', 'test', '-j', '4', '-p', 'cartalith-godot', '--lib', '--no-run', *sys.argv[3:]], cwd=W, capture_output=True, text=True, encoding='utf-8', errors='replace')
    m = re.search(r'Executable.*\((.*?\.exe)\)', r.stderr)
    if r.returncode or not m: print('\n'.join(re.findall(r'(?ms)^error.*?(?=\n\n)', r.stderr))[:6000]); sys.exit(1)
    shutil.copy2(m[1], OUT); print('built', m[1])
finally:
    for f, b in orig.items(): open(f, 'wb').write(b)
assert all(hashlib.sha256(open(f, 'rb').read()).digest() == hashlib.sha256(b).digest() for f, b in orig.items())

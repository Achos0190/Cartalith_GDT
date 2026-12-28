"""The harness binary: puts c11.rs and its looks into the stages in, builds, and writes every source back in `finally`.
wire.py <exe out>   CARGO_TARGET_DIR must be set; no other cargo run on this tree."""
import os, re, shutil, subprocess, sys
assert os.environ.get('CARGO_TARGET_DIR')
H = os.path.dirname(os.path.abspath(__file__)).replace('\\', '/'); R = os.path.abspath(H + '/../../../..').replace('\\', '/'); C = R + '/crates/'
GOD, TAIL, TER = C + 'cartalith-godot/src/lib.rs', C + 'cartalith-engine/src/tails.rs', C + 'cartalith-terrain/src/lib.rs'
orig = {f: open(f, 'rb').read() for f in (GOD, TAIL, TER)}; cur = {f: b.decode().replace('\r\n', '\n') for f, b in orig.items()}
def sub(f, a, b): assert cur[f].count(a) == 1, (f, cur[f].count(a), a); cur[f] = cur[f].replace(a, b)
sub(TER, 'pub mod young_cones;\n', '''pub mod young_cones;
pub static C_SEEN: std::sync::Mutex<Vec<(&str, Vec<f32>)>> = std::sync::Mutex::new(Vec::new());
pub fn c_see(k: &'static str, v: &[f32]) { C_SEEN.lock().unwrap().push((k, v.to_vec())); }
''')
a = cur[TAIL].index('pub(crate) fn tail_causal('); head, body = cur[TAIL][:a], cur[TAIL][a:]
st = lambda k: f'    cartalith_terrain::c_see("{k}", &st.field);\n'
for line, ins, out in (('    late::young_cones_on(p,', 'k8 in', 'k8 out'), ('    late::lava_benches(p,', 'bench in', 'bench out')):
    m = re.findall(r'(?m)^' + re.escape(line) + r'.*\n', body); assert len(m) == 1, (line, len(m))
    body = body.replace(m[0], st(ins) + m[0] + st(out))
cur[TAIL] = head + body
sub(GOD, '#[cfg(test)]\nmod rock_column_tests;\n', f'#[cfg(test)]\nmod rock_column_tests;\n#[cfg(test)]\n#[allow(warnings)]\n#[path = "{H}/c11.rs"]\nmod c11;\n')
Q = [x for k in ('inherits="release"', 'lto=false', 'codegen-units=16') for x in ('--config', 'profile.quick.' + k)] + ['--profile', 'quick']
try:
    for f, s in cur.items(): open(f, 'wb').write(s.encode())
    r = subprocess.run(['cargo', 'test', '--no-run', '--lib', '-j', '3', *Q, '-p', 'cartalith-godot'], cwd=R, capture_output=True, text=True, encoding='utf-8', errors='replace')
    if r.returncode: print('\n'.join(re.findall(r'(?ms)^error.*?(?=\n\n)', r.stderr))[:7000]); sys.exit(1)
    e = re.search(r'Executable.*\((.*?\.exe)\)', r.stderr)[1]; shutil.copy2(e if ':' in e else R + '/' + e, sys.argv[1]); print('built', sys.argv[1])
finally:
    for f, b in orig.items():
        open(f, 'wb').write(b); assert open(f, 'rb').read() == b

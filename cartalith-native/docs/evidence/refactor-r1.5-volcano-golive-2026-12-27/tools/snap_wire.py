"""Builds snap.rs into cartalith-godot's library tests with a look at the field after each stage; every source is written back. snap_wire.py <exe out>"""
import os, re, shutil, subprocess, sys
assert os.environ.get('CARGO_TARGET_DIR')
H = os.path.dirname(os.path.abspath(__file__)).replace('\\', '/'); R = 'C:/cw/pile/cartalith-native'; C = R + '/crates/'
GOD, PIT, TAIL, ENG = C + 'cartalith-godot/src/lib.rs', C + 'cartalith-terrain/src/edifice_pits.rs', C + 'cartalith-engine/src/tails.rs', C + 'cartalith-engine/src/lib.rs'
orig = {f: open(f, 'rb').read() for f in (GOD, PIT, TAIL, ENG)}; cur = {f: b.decode().replace('\r\n', '\n') for f, b in orig.items()}
def sub(f, a, b): assert cur[f].count(a) == 1, (f, cur[f].count(a), a); cur[f] = cur[f].replace(a, b)
sub(GOD, '#[cfg(test)]\nmod rock_column_tests;\n', f'#[cfg(test)]\nmod rock_column_tests;\n#[cfg(test)]\n#[allow(warnings)]\n#[path = "{H}/snap.rs"]\nmod snap;\n')
sub(PIT, 'pub const DRY_FLOOR_SHARE: f64 = 0.5;\n', 'pub const DRY_FLOOR_SHARE: f64 = 0.5;\n#[allow(warnings)]\npub static V_SNAP: std::sync::Mutex<Option<Vec<(&\'static str, Vec<f32>)>>> = std::sync::Mutex::new(None);\n#[allow(warnings)]\npub fn v_snap(n: &\'static str, f: &[f32]) { if let Some(v) = V_SNAP.lock().unwrap().as_mut() { v.push((n, f.to_vec())); } }\n')
S = 'cartalith_terrain::edifice_pits::v_snap'
# The causal tail only: every stage call that ends in the field.
head, tail = cur[TAIL].split('pub(crate) fn tail_causal(')
def after(name, call):
    global tail
    i = tail.index(call); j = tail.index(';\n', i) + 2; 
    tail = tail[:j] + f'    {S}("{name}", &st.field);\n' + tail[j:]
def before(name, call):
    global tail
    i = tail.index(call); tail = tail[:i] + f'{S}("{name}", &st.field);\n    ' + tail[i:]
before('tail in', 'let young = late::young_cones_off(')
for n, c in (('young off', 'let young = late::young_cones_off('), ('velocity', 'passes::velocity_pass('), ('ice', 'passes::glacial_pass('), ('coastal', 'carve::coastal('), ('hillslope', 'passes::hillslope_pass('), ('cycles', 'passes::evolve_cycles('), ('sediment', 'passes::sediment_fill('), ('clamp', 'passes::erode_finish_clamp('), ('young on', 'late::young_cones_on('), ('pit fill', 'late::edifice_pit_fill('), ('breach', 'late::late_belt_breach('), ('late kinds', 'late::late_kinds('), ('dried', 'late::dry_active_craters('), ('benches', 'late::lava_benches('), ('coast hold', 'late::coast_hold(')): after(n, c)
before('finished', '// Today\'s climate, on the land as it is returned')
cur[TAIL] = head + 'pub(crate) fn tail_causal(' + tail
sub(ENG, '    let mut volcanic_field = vec![0f32; p.gw * p.gh];\n', f'    {S}("plates", &field);\n    let mut volcanic_field = vec![0f32; p.gw * p.gh];\n')
sub(ENG, '    let crater_relief = relief::craters(', f'    {S}("S8 stamped", &field);\n    let crater_relief = relief::craters(')
sub(ENG, '    let sea_level = relief::settle_sea_level(', f'    {S}("ceiling", &field);\n    let sea_level = relief::settle_sea_level(')
sub(ENG, '    let (super_site, caldera_floors) = relief::old_volcano_kinds(', f'    {S}("levelled", &field);\n    let (super_site, caldera_floors) = relief::old_volcano_kinds(')
sub(ENG, '    // S14 and S15: the rock under the settled relief.\n', f'    {S}("old kinds", &field);\n    // S14 and S15: the rock under the settled relief.\n')
Q = [x for k in ('inherits="release"', 'lto=false', 'codegen-units=16') for x in ('--config', 'profile.quick.' + k)] + ['--profile', 'quick']
try:
    for f, s in cur.items(): open(f, 'wb').write(s.encode())
    r = subprocess.run(['cargo', 'test', '--no-run', '--lib', '-j', '3', *Q, '-p', 'cartalith-godot'], cwd=R, capture_output=True, text=True, encoding='utf-8', errors='replace')
    if r.returncode: print('\n'.join(re.findall(r'(?ms)^error.*?(?=\n\n)', r.stderr))[:7000]); sys.exit(1)
    e = re.search(r'Executable.*\((.*?\.exe)\)', r.stderr)[1]; shutil.copy2(e if ':' in e else R + '/' + e, sys.argv[1]); print('built', sys.argv[1])
finally:
    for f, b in orig.items():
        open(f, 'wb').write(b); assert open(f, 'rb').read() == b

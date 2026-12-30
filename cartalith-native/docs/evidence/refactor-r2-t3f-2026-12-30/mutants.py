# Five mutants on tests that lost their second home at T3 (they stood in cartalith-godot's lib and in render_it/params_it).
# Each: one literal edit of the product code, the one remaining copy run, the file put back byte for byte.
import subprocess, os, pathlib, sys
W = pathlib.Path(__file__).resolve().parents[3]  # cartalith-native/
S = W/'crates/cartalith-render/src'
env = dict(os.environ, CARGO_BUILD_JOBS='2')  # CARGO_TARGET_DIR is the caller's
M = [
 ('river_realism.rs', 'pub const W_MAX_CELLS: f64 = 1.0;', 'pub const W_MAX_CELLS: f64 = 1.5;', 'river_realism::tests::the_width_constants_are_pinned_by_literals'),
 ('river_straight.rs', 'lj as usize != li && (tj.0', 'true && (tj.0', 'river_straight::tests::combs_are_found_and_ordinary_networks_are_not'),
 ('render.rs', 'return sign | (r.max(1) as u16);', 'return sign | (r as u16);', 'render::shore_tests::half_floats_are_exact_and_never_lose_a_sign'),
 ('volcano_look.rs', 'let k = if y > GLOW_LUMA_CAP { GLOW_LUMA_CAP / y } else { 1.0 };', 'let k = 1.0;', 'render::volcano_look::tests::the_glow_is_capped_in_daylight'),
 ('render.rs', 'if water.len() != self.gw * self.gh || std::ptr::eq(water, self.field) {', 'if std::ptr::eq(water, self.field) {', 'render::valley_split_tests::a_short_water_height_is_refused'),
]
def run(name):
    p = subprocess.run(['cargo','test','-p','cartalith-render','--lib','-q','--',name,'--exact'], cwd=W, env=env, capture_output=True, text=True, encoding='utf8', errors='replace')
    res = [l for l in (p.stdout+p.stderr).splitlines() if l.startswith('test result') or 'panicked' in l or l.startswith('error')]
    return p.returncode, res
def one(f, old, new, test):
    path = S/f
    src = path.read_bytes()
    assert src.count(old.encode()) == 1, (f, old, src.count(old.encode()))
    try:
        path.write_bytes(src.replace(old.encode(), new.encode()))
        return run(test)
    finally:
        path.write_bytes(src)
        assert path.read_bytes() == src
for f, old, new, test in M:
    rc0, r0 = run(test)
    rc, r = one(f, old, new, test)
    ok = rc0 == 0 and any(' 1 passed' in l for l in r0) and rc != 0 and any('0 passed; 1 failed' in l for l in r)
    print(f'{"RED" if ok else "NOT PROVEN"}\t{test}\t{f}: `{old}` -> `{new}`')
    print('   unmutated:', r0[-1:] , '\n   mutated:', r[:2], flush=True)

"""Named literal mutants for the multi-ridge belt port (MISTAKES.md: Python only, exact literal, occurs-once
assert, restore in `finally`, graded against a green control).

Usage, from anywhere: `python mrb_mutants.py b1` (set CARGO_TARGET_DIR to keep the build out of the tree).
Each mutant must turn its test command red; the output of each batch is `mrb<N>_mutants.txt` beside this file."""
import subprocess, sys, os
ROOT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', '..'))
ENV = dict(os.environ)
TERRAIN = 'crates/cartalith-terrain/src/lib.rs'
GOLD = [['cargo', 'test', '-p', 'cartalith-terrain', '--test', 'golden_parity_orogeny_v236'], ['cargo', 'test', '-p', 'cartalith-terrain', '--lib', 'branch_count']]
B1 = [
    ('M1 branch count ignores the switch', TERRAIN, '    if !crossing {\n        return nbrs(a, w, h, x, y).len() as u8;', '    if true {\n        return nbrs(a, w, h, x, y).len() as u8;', GOLD),
    ('M2 an all-set ring is a node', TERRAIN, '    } else if cross == 0 {\n        2\n', '    } else if cross == 0 {\n        0\n', GOLD),
    ('M3 no forward preference', TERRAIN, '            if !fwd.is_empty() {\n                ns = fwd;', '            if false {\n                ns = fwd;', GOLD),
    ('M4 no orthogonal-first sort', TERRAIN, '            ns.sort_by_key(|&q| q.0.abs_diff(cx) + q.1.abs_diff(cy));', '            ns.sort_by_key(|&q| std::cmp::Reverse(q.0.abs_diff(cx) + q.1.abs_diff(cy)));', GOLD),
    ('M5 no claim of the stepped-past cell', TERRAIN, '                    visited[ns[q].1 * w + ns[q].0] = 1;', '                    let _ = q;', GOLD),
    ('M6 cap far too small', TERRAIN, '    let cap = 2 * (w + h);', '    let cap = (w + h) / 8;', GOLD),
    ('M7 no loop-pass back walk', TERRAIN, '            if crossing_number && pts.last().is_some_and(', '            if false && pts.last().is_some_and(', GOLD),
    ('M8 back walk may start beside the first step', TERRAIN, 'visited[q.1 * w + q.0] == 0 && chebyshev(q, first) > 1);', 'visited[q.1 * w + q.0] == 0 && chebyshev(q, first) >= 1);', GOLD),
    ('M9 std atan2 in _polyMeta', TERRAIN, '        let a1 = js_atan2(pts[i].1 as f64', '        let a1 = f64::atan2(pts[i].1 as f64', GOLD),
    ('M10 the back walk is not reversed', TERRAIN, '                    joined.reverse();\n', '', GOLD),
]
BELT = [['cargo', 'test', '-p', 'cartalith-terrain', '--test', 'golden_parity_orogeny_v236'], ['cargo', 'test', '-p', 'cartalith-terrain', '--test', 'golden_parity_orogeny']]
B2 = [(name, TERRAIN, old, new, BELT) for name, old, new in [
    ('M1 three sheets', 'const BELT_SHEETS: usize = 4;', 'const BELT_SHEETS: usize = 3;'),
    ('M2 sheet width 0.36 of the spacing', 'const BELT_SIG_K: f64 = 0.34;', 'const BELT_SIG_K: f64 = 0.36;'),
    ('M3 shared bend 0.40', 'const BELT_BEND_K: f64 = 0.45;', 'const BELT_BEND_K: f64 = 0.40;'),
    ('M4 sheet deviation 0.30', 'const BELT_DEV_K: f64 = 0.38;', 'const BELT_DEV_K: f64 = 0.30;'),
    ('M5 half-belt 2.0 blurR', 'cap.min(OROGEN_BELT_MIN_CELLS.min(cap).max(blur_r * 1.9 * wk))', 'cap.min(OROGEN_BELT_MIN_CELLS.min(cap).max(blur_r * 2.0 * wk))'),
    ('M6 cap 0.31', 'pub const OROGEN_BELT_MAX_FRAC: f64 = 0.30;', 'pub const OROGEN_BELT_MAX_FRAC: f64 = 0.31;'),
    ('M7 floor 7 cells', 'pub const OROGEN_BELT_MIN_CELLS: f64 = 8.0;', 'pub const OROGEN_BELT_MIN_CELLS: f64 = 7.0;'),
    ('M8 width clamp 15', '    const MAX_K: f64 = 16.0;', '    const MAX_K: f64 = 15.0;'),
    ('M9 a missing width reads 400 km', 'const MAX_K: f64 = 16.0;\n    let mwk = if map_width_km > 0.0 { map_width_km } else { 800.0 };', 'const MAX_K: f64 = 16.0;\n    let mwk = if map_width_km > 0.0 { map_width_km } else { 400.0 };'),
    ('M10 collision radius 2.0 half-belts', 'half_belt * 2.2 } else { rad };', 'half_belt * 2.0 } else { rad };'),
    ('M11 aj applied to the stack', 'let v = if sheets && pl.kind == btype::COLLISION { amp_here * prof }', 'let v = if sheets && pl.kind == btype::COLLISION { amp_here * aj * prof }'),
    ('M12 bend seed', 'seed ^ 0xbe11) - 0.5) * BELT_BEND_K', 'seed ^ 0xbe12) - 0.5) * BELT_BEND_K'),
    ('M13 deviation seed', 'seed ^ (0x9e37 * ks)', 'seed ^ (0x9e38 * ks)'),
    ('M14 vigor seed', 'seed ^ (0x51ed * ks)', 'seed ^ (0x51ee * ks)'),
    ('M15 vigor floor 0.50', 'let vig = 0.55 + 0.9 * fbm(', 'let vig = 0.50 + 0.9 * fbm('),
    ('M16 taper 0.40', 'prof += (1.0 - 0.42 * f) * vig', 'prof += (1.0 - 0.40 * f) * vig'),
    ('M17 stack offset 0.50', '(f * 1.55 - 0.55) * half_belt', '(f * 1.55 - 0.50) * half_belt'),
    ('M18 fold ripple 0.85 of the spacing', 'belt_spacing * 0.80)))', 'belt_spacing * 0.85)))'),
    ('M19 plateau at 0.80 half-belts', '0.30 * g(de, -half_belt * 0.85, half_belt * 0.60)', '0.30 * g(de, -half_belt * 0.80, half_belt * 0.60)'),
    ('M20 foreland basin at 1.30 half-belts', '0.40 * g(de, half_belt * 1.35, half_belt * 0.42)', '0.40 * g(de, half_belt * 1.30, half_belt * 0.42)'),
    ('M21 std exp under the switch', 'let exp = |a: f64| if sheets { js_exp(a) } else { a.exp() };', 'let exp = |a: f64| if sheets { a.exp() } else { a.exp() };'),
    ('M22 std hypot under the switch', 'let hyp = |a: f64, b: f64| if sheets { js_hypot(a, b) } else { a.hypot(b) };', 'let hyp = |a: f64, b: f64| if sheets { a.hypot(b) } else { a.hypot(b) };'),
    ('M23 std cos for the ripple', 'prof * (1.0 + p.fold_k * js_cos(', 'prof * (1.0 + p.fold_k * f64::cos('),
    ('M24 spacing over four', 'let belt_spacing = 1.55 * half_belt / (BELT_SHEETS - 1) as f64;', 'let belt_spacing = 1.55 * half_belt / BELT_SHEETS as f64;'),
    ('M25 a zero width reads 2', 'let width_k = if p.width_k > 0.0 { p.width_k } else { 1.0 };', 'let width_k = if p.width_k > 0.0 { p.width_k } else { 2.0 };'),
    ('M26 the stack ignores the switch', 'let prof = if pl.kind == btype::COLLISION && sheets {', 'let prof = if pl.kind == btype::COLLISION {'),
    ('M27 the radius ignores the switch', 'let rad = if sheets && pl.kind == btype::COLLISION { half_belt', 'let rad = if pl.kind == btype::COLLISION { half_belt'),
]]
BATCHES = {'b1': B1, 'b2': B2}

def run(cmds):
    for cmd in cmds:
        r = subprocess.run(cmd, cwd=ROOT, env=ENV, capture_output=True, text=True)
        tail = [l for l in (r.stdout + r.stderr).splitlines() if l.startswith('test result') or 'panicked' in l or l.startswith('error')]
        if r.returncode != 0:
            return r.returncode, tail[:3]
    return 0, tail[:3]

def main():
    muts = BATCHES[sys.argv[1]]
    rc, tail = run(muts[0][4])
    print('baseline', 'GREEN' if rc == 0 else 'RED', tail)
    if rc != 0:
        sys.exit('baseline not green')
    for name, path, old, new, cmd in muts:
        p = os.path.join(ROOT, path)
        orig = open(p, encoding='utf-8', newline='').read()
        s = orig.replace('\r\n', '\n')
        assert s.count(old) == 1, f'{name}: {s.count(old)} matches'
        mutated = s.replace(old, new)
        if '\r\n' in orig:
            mutated = mutated.replace('\n', '\r\n')
        try:
            open(p, 'w', encoding='utf-8', newline='').write(mutated)
            rc, tail = run(cmd)
        finally:
            open(p, 'w', encoding='utf-8', newline='').write(orig)
        print(f'{name}: {"RED (killed)" if rc != 0 else "GREEN (SURVIVED)"}', tail[:2])
    rc, _ = run(muts[0][4])
    print('restored', 'GREEN' if rc == 0 else 'RED')

main()

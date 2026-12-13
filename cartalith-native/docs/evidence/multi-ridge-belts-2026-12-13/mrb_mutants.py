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
BATCHES = {'b1': B1}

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

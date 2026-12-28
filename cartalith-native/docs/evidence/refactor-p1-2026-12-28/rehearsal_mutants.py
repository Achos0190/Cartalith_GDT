"""Mutants hidden in the rehearsed moves (T7-a and T1 in a scratch clone). Each must turn `move_check commits` red.

Usage: python -I rehearsal_mutants.py <scratch worktree> <move_check.exe> <this folder> [cases.tsv output]
Tags in the scratch worktree: p1-t7a (T7-a commit 2; its parent is commit 1), p1-t1. Commits are made with a private index;
no file of the worktree is touched. A mutant that changes nothing, or whose text is not found once, stops the run.
"""
import os, subprocess, sys
W, EXE, HERE = (os.path.abspath(p) for p in sys.argv[1:4])
CIV = 'cartalith-native/crates/cartalith-civ/'
J, T, L = CIV + 'src/journey.rs', CIV + 'src/tests.rs', CIV + 'src/lib.rs'
P = 'cartalith-native/crates/cartalith-engine/src/params.rs'
def git(*a, inp=None, env=None):
    r = subprocess.run(['git', '-C', W, *a], input=inp, capture_output=True, env=dict(os.environ, **(env or {})))
    assert r.returncode == 0, (a, r.stderr)
    return r.stdout
def mutant(base, edits):
    ix = {'GIT_INDEX_FILE': os.path.join(W, '..', 'p1_mutant.index')}
    git('read-tree', base, env=ix)
    for path, old, new in edits:
        s = git('show', f'{base}:{path}').decode('utf-8')
        assert s.count(old) == 1 and old != new, (path, old, s.count(old))
        h = git('hash-object', '-w', '--stdin', inp=s.replace(old, new).encode('utf-8')).decode().strip()
        git('update-index', '--cacheinfo', f'100644,{h},{path}', env=ix)
    t = git('write-tree', env=ix).decode().strip()
    return git('commit-tree', t, '-m', 'mutant', '-p', base).decode().strip()
A, B, C = ('p1-t7a~2', 'p1-t7a~1', 't7a-1'), ('p1-t7a~1', 'p1-t7a', 't7a-2'), ('p1-t1~1', 'p1-t1', 't1')
CLIM = 'cartalith-native/crates/cartalith-climate/src/windthrow.rs'
CASES = [
    # the five of the brief
    ('a changed constant', B, [(J, '(1.0 - (hours - 9.0) * 0.05).max(0.70)', '(1.0 - (hours - 9.0) * 0.05).max(0.75)')], 'NOT LISTED  edited cartalith-civ/src/journey.rs::jp_fatigue'),
    ('a swapped operator', B, [(J, '(1.0 - (hours - 9.0) * 0.05).max(0.70)', '(1.0 - (hours + 9.0) * 0.05).max(0.70)')], 'NOT LISTED  edited cartalith-civ/src/journey.rs::jp_fatigue'),
    ('a dropped #[cfg]', A, [(L, '#[cfg(test)]\nmod tests;', 'mod tests;')], 'NOT LISTED  cfg cfg(test) => -'),
    ('a name that means another item (climate\'s slope_at, same signature)', B, [(J, 'use super::*;', 'use super::*;\nuse cartalith_climate::windthrow::slope_at;'), (CLIM, '\nfn slope_at(', '\npub fn slope_at(')], 'NOT LISTED  meaning slope_at() cartalith-civ/src/lib.rs::slope_at => cartalith-climate/src/windthrow.rs::slope_at'),
    ('a lost #[ignore]', B, [IGNORED := None], 'NOT LISTED  edited'),
    # more, each a way a move goes wrong
    ('variants in another order', B, [(J, '    /// Never: downstream only (the Flatboat and the Raft, HQ3).\n    Never,\n}', '}'), ], 'NOT LISTED  edited cartalith-civ/src/journey.rs::JpUpstream'),
    ('a dropped #[derive] entry', B, [(J, '#[derive(Debug, Clone, Copy, PartialEq, Eq)]\npub enum JpUpstream', '#[derive(Debug, Clone, Copy, PartialEq)]\npub enum JpUpstream')], 'NOT LISTED  edited cartalith-civ/src/journey.rs::JpUpstream'),
    ('the import above an unmoved item', B, [(L, 'use cartalith_jsmath::{js_acos, js_exp, js_log, js_log10, js_pow, smoothstep};', 'use cartalith_jsmath::{js_acos, js_exp, js_log10 as js_log, js_log10, js_pow, smoothstep};')], 'NOT LISTED  meaning js_log()'),
    ('one digit in a file the move does not touch', B, [(CIV + 'src/river_class.rs', 'pub const REACH_KM: f64 = 20.0;', 'pub const REACH_KM: f64 = 20.5;')], 'NOT LISTED  edited cartalith-civ/src/river_class.rs::REACH_KM'),
    ('a module that is no longer compiled', B, [(L, 'pub mod river_port;', '')], 'RED  no longer compiled by any program: cartalith-civ/src/river_port.rs'),
    ('the build profile', B, [('cartalith-native/Cargo.toml', 'lto = "fat"', 'lto = "thin"')], 'NOT LISTED  file cartalith-native/Cargo.toml'),
    ('params.rs: a default', C, [(P, 'p.streak = crate::StreakSpikeParams::default();', 'p.streak = crate::StreakSpikeParams::default(); p.streak = p.streak.clone();')], 'NOT LISTED  edited cartalith-engine/src/params.rs::defaults'),
    ('params.rs compiled twice into one test program', C, [('cartalith-native/crates/cartalith-godot/tests/coast_detail.rs', 'use cartalith_engine::params;', '#[path = "../../cartalith-engine/src/params.rs"]\nmod params;')], 'STALE LIST ENTRY  home cartalith-native/crates/cartalith-engine/src/params.rs - cartalith-native/crates/cartalith-godot/tests/coast_detail.rs'),
]
def main():
    import re
    # The lost #[ignore]: the first ignored test of the crate's sources, wherever it is.
    for f in git('ls-tree', '-r', '--name-only', 'p1-t7a', CIV + 'src/').decode().split():
        s = git('show', f'p1-t7a:{f}').decode('utf-8')
        m = re.search(r'    #\[ignore[^\n]*\]\n    fn \w+', s) or re.search(r'#\[ignore[^\n]*\]\nfn \w+', s)
        if m and s.count(m[0]) == 1:
            ign = (f, m[0], m[0].split(']\n', 1)[1]); break
    out, bad = ['mutant\tresult\tfirst reason'], 0
    for name, (a, b, lst), edits, why in CASES:
        c = mutant(b, [e or ign for e in edits])
        r = subprocess.run([EXE, 'commits', a, c, '--list', f'{HERE}/{lst}.list'], cwd=W, capture_output=True, text=True, encoding='utf-8')
        lines = [l for l in r.stdout.splitlines() if l.startswith(('RED', 'NOT LISTED', 'STALE'))]
        ok = r.returncode == 1 and any(why in l for l in r.stdout.splitlines())
        bad += not ok
        out.append(f'{name}\t{"red, right reason" if ok else "WRONG exit %d" % r.returncode}\t{next((l for l in lines if why in l), (lines or ["-"])[0])[:220]}')
        print(out[-1], flush=True)
    if len(sys.argv) > 4:
        open(sys.argv[4], 'w', encoding='utf-8', newline='\n').write('\n'.join(out) + '\n')
    return bad
sys.exit(main())

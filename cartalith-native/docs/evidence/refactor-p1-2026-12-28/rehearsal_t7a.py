"""Rehearsal of T7-a in a scratch worktree: python -I rehearsal_t7a.py <worktree> 1|2. Commit after each; tag the second `p1-t7a`.
1: `mod tests` of cartalith-civ/src/lib.rs to src/tests.rs. 2: the journey planner to src/journey.rs behind `use super::*`."""
import pathlib, re, sys
S = pathlib.Path(sys.argv[1]) / 'cartalith-native/crates/cartalith-civ/src'
rd = lambda f: (S / f).read_bytes().decode('utf-8').replace('\r\n', '\n').split('\n')
def wr(f, lines): (S / f).write_text('\n'.join(lines), newline='\n', encoding='utf-8')
t = rd('lib.rs')
def one(p):
    k = [i for i, l in enumerate(t) if l.startswith(p)]
    assert len(k) == 1, (p, k)
    return k[0]
if sys.argv[2] == '1':
    a = one('mod tests {')
    b = next(i for i in range(a, len(t)) if t[i] == '}')
    wr('tests.rs', [l[4:] if l.startswith('    ') else l for l in t[a + 1:b]] + [''])
    wr('lib.rs', t[:a] + ['mod tests;'] + t[b + 1:])
else:
    a = one('pub fn jp_fatigue(')
    while t[a - 1].startswith(('///', '#[')): a -= 1
    b = one('pub fn jp_auto_stage_picks(')
    b = next(i for i in range(b, len(t)) if t[i] == '}') + 1
    blk = '\n'.join(t[a:b])
    u = 'use cartalith_jsmath::js_fixed;\n'
    assert blk.count(u) == 1
    blk = blk.replace(u, 'pub(crate) ' + u)
    blk = re.sub(r'(?m)^(fn|const|struct|enum|type|static) ', r'pub(crate) \1 ', blk)
    for m in ('river_inputs', 'cell_km', 'wrap_dx'):
        blk = blk.replace(f'\n    fn {m}(', f'\n    pub(crate) fn {m}(')
    wr('journey.rs', ['//! The journey planner.', '', 'use super::*;', '', blk, ''])
    wr('lib.rs', t[:a] + ['pub mod journey;', 'pub use journey::*;'] + t[b:])

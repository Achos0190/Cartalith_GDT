"""The crater mend of 2026-12-28: writes the new values of fh_r2_baseline and g1_baseline over the old ones, each with what it was (`repin.py`'s way). repin_mend.py <folder with fh.txt and g1.txt>"""
import re, sys; sys.path.insert(0, 'C:/cw/golive_run')
from ed import File
S = 'C:/cw/pile/cartalith-native/crates/cartalith-godot/src/'; G = sys.argv[1] + '/'
fh, g1 = (open(G + n + '.txt', encoding='utf-8', errors='replace').read() for n in ('fh', 'g1'))
row = lambda s: [int(x) for x in s.split(', ')]
B = ' before the crater mend (2026-12-28); '
def repin(f, log, names):
    c = dict.fromkeys(names, 0); ps = [(row(a), row(b)) for a, b in re.findall(r'^got \(([\d, ]+)\) want \(([\d, ]+)\)', log, re.M)]
    for got, want in ps:
        assert got[:3] == want[:3]; t = lambda r: '(' + ', '.join([str(x) for x in r[:3]] + ['0x%016x' % x for x in r[3:]]) + '), // '
        moved = [(n, w) for n, g, w in zip(names, got[3:], want[3:]) if g != w]
        for n, _ in moved: c[n] += 1
        f.sub('    ' + t(want), '    ' + t(got) + ', '.join(f'{n} was 0x{w:016x}' for n, w in moved) + B)
    print(len(ps), 'rows', c, [r[0][:3] for r in ps]); return len(ps), c
with File(S + 'fh_r2_baseline.rs') as f:
    n, c = repin(f, fh, ['roster', 'relations', 'belief', 'urban']); assert c['roster'] == 0
    f.sub('pub(super) const AT_CURRENT: [Row; 20] = [', f'''/// RE-RECORDED 2026-12-28 for the mend of the living craters (`cartalith_terrain::volcano_piles`, *Craters*, and the drying step), which only acts with `volc.height_limit`: relations
/// moved on {c['relations']} of 20 rows, belief on {c['belief']}, urban on {c['urban']}, the roster on none. The bars still pass.
pub(super) const AT_CURRENT: [Row; 20] = [''')
with File(S + 'g1_baseline.rs') as f:
    n, c = repin(f, g1, ['governments', 'manpower']); assert c['governments'] == 0
    f.sub('const G1_0: [G1Row; 20] = [', f'''/// RE-RECORDED 2026-12-28 for the mend of the living craters (attribution in `fh_r2_baseline::AT_CURRENT`'s last note): manpower moved on {c['manpower']} of 20 rows, governments
/// on none. No manpower formula moved. Each moved row says what it was.
const G1_0: [G1Row; 20] = [''')
    i = f.t.index('    let hashes: Vec<u64> = sweep_hash'); old = re.findall(r'^            (0x[0-9a-f]{16}),', f.t[i:], re.M)[:6]; new = re.findall(r'^EA sweep .*hash (0x[0-9a-f]{16})', g1, re.M); assert len(new) == 6
    for x, y in zip(old, new): f.sub(f'            {x},', f'            {y},')
    f.sub('    let hashes: Vec<u64> = sweep_hash', '''    // RE-RECORDED 2026-12-28 for the mend of the living craters: the worlds, not the model; every count here held. The six before, in order:
    // %s.
    let hashes: Vec<u64> = sweep_hash''' % ', '.join(old))

"""The switch-on of 2026-12-27: writes the new values of fh_r2_baseline and g1_baseline over the old ones, each with what it was (after refactor-r1.5-c7-on-2026-12-27/tools/repin.py).
repin.py <folder with fh.txt and g1.txt>   the two logs of gates.sh; every old value must stand in the source once."""
import re, sys; sys.path.insert(0, 'C:/cw/golive_run')
from ed import File
S = 'C:/cw/pile/cartalith-native/crates/cartalith-godot/src/'; G = sys.argv[1] + '/'
fh, g1 = (open(G + n + '.txt', encoding='utf-8', errors='replace').read() for n in ('fh', 'g1'))
row = lambda s: [int(x) for x in s.split(', ')]
pairs = lambda t: [(row(a), row(b)) for a, b in re.findall(r'^got \(([\d, ]+)\) want \(([\d, ]+)\)', t, re.M)]
B = ' before the volcano and sea switch-on (2026-12-27); '; SW = '`volc.height_limit`, `volc.lava_course`, `civ.crater_keep_out`, `gen.sea_floor_earth`'
def repin(f, ps, names):
    c = dict.fromkeys(names, 0)
    for got, want in ps:
        assert got[:3] == want[:3]; t = lambda r: '(' + ', '.join([str(x) for x in r[:3]] + ['0x%016x' % x for x in r[3:]]) + '), // '
        moved = [(n, w) for n, g, w in zip(names, got[3:], want[3:]) if g != w]
        for n, _ in moved: c[n] += 1
        f.sub('    ' + t(want), '    ' + t(got) + ', '.join(f'{n} was 0x{w:016x}' for n, w in moved) + B)
    return c
with File(S + 'fh_r2_baseline.rs') as f:
    p = pairs(fh); c = repin(f, p, ['roster', 'relations', 'belief', 'urban']); print('fh', len(p), 'rows', c); assert c['roster'] == 0
    f.sub('pub(super) const AT_CURRENT: [Row; 20] = [', f'''/// RE-RECORDED 2026-12-27 for the volcano and sea switch-on of R1.5 (C-11, C-12, C-13 and the lava's course: {SW};
/// owner Ruling LC items 70 to 74). On the same tree with all four off every pin here held. On: relations moved on {c['relations']} of 20 rows, belief on {c['belief']}, urban on {c['urban']}, the
/// roster on none. The bars still pass.
pub(super) const AT_CURRENT: [Row; 20] = [''')
with File(S + 'g1_baseline.rs') as f:
    p = pairs(g1); c = repin(f, p, ['governments', 'manpower']); print('g1', len(p), 'rows', c); assert c['governments'] == 0
    f.sub('const G1_0: [G1Row; 20] = [', f'''/// RE-RECORDED 2026-12-27 for the volcano and sea switch-on of R1.5 (four switches; attribution in `fh_r2_baseline::AT_CURRENT`'s last note): manpower moved on
/// {c['manpower']} of 20 rows, governments on none. No manpower formula moved. Each moved row says what it was.
const G1_0: [G1Row; 20] = [''')
    d = re.search(r'^EA default governments: ordered 290 unordered 0 empty 10 .*standing verdicts within (\d+) above (\d+) below (\d+); E > 1 on (\d+); field capped (\d+);', g1, re.M); w, a, b, e, k = map(int, d.groups()); print(d[0][:230])
    NOTE = 'the volcano and sea switch-on (2026-12-27; its four switches: with all off the line above holds)'
    f.sub('    assert_eq!((default.within, default.above, default.below), (146, 9, 135), "standing verdicts");', f'    // (146, 9, 135) before {NOTE}\n    assert_eq!((default.within, default.above, default.below), ({w}, {a}, {b}), "standing verdicts");')
    f.sub('    assert_eq!(default.eco_above_one, 115,', f'    // {e} after the volcano and sea switch-on (2026-12-27; 115 with its four switches off)\n    assert_eq!(default.eco_above_one, {e},')
    f.sub('    assert_eq!(default.capped, 11,', f'    // {k} after the volcano and sea switch-on (2026-12-27; 11 with its four switches off)\n    assert_eq!(default.capped, {k},')
    new = re.findall(r'^EA sweep .*hash (0x[0-9a-f]{16})', g1, re.M); assert len(new) == 6
    old = '0xaafb1afc268485b3 0xb23ff16cbcbba305 0xb5ae56a0f7750862 0x574a7dbe26513050 0x4c4c36e22dbd8f7d 0x0efdaea6ca0c2942'.split()
    for x, y in zip(old, new): f.sub(f'            {x},', f'            {y},')
    f.sub('    let hashes: Vec<u64> = sweep_hash', '''    // RE-RECORDED 2026-12-27 for the volcano and sea switch-on (its four switches): the worlds, not the model; with all off every count and hash here held. Every
    // ordered count still reads 290. The six before, in order: %s.
    let hashes: Vec<u64> = sweep_hash''' % ', '.join(old))
    s = {m[1]: list(map(int, m.groups()[1:])) for m in re.finditer(r'^EA sweep (\w+): .*standing within (\d+) above (\d+) below (\d+), mobilization within (\d+) above (\d+) below (\d+)', g1, re.M)}; print({k: s[k] for k in ('improvedAgrarian', 'earlyIndustrial', 'industrial')})
    for was, now, a in (((252, 1, 37), s["industrial"][:3], "        ({}), // "), ((26, 0, 264), s["earlyIndustrial"][3:], "mob(&sweep[4]), ({}), // "), ((289, 1, 0), s["industrial"][3:], "mob(&sweep[5]), ({}), // ")):
        t = lambda r: ', '.join(map(str, r))
        if list(was) != list(now): f.sub(a.format(t(was)), a.format(t(now)) + f'({t(was)})' + B)

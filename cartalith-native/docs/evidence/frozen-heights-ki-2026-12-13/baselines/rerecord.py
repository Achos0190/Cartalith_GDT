"""Ruling KI: re-record the FH-R2 and G1 pins from the switch-on baseline log (runs/baselines_on.txt). Each moved
row keeps its history and gains "X was Y before Ruling KI"; the two G1 rows and EA-0's six sweep hashes that
757efd92 (Volcano leftovers) had already moved without re-recording name that too (bisected 2026-12-14)."""
import re
LOG = open('C:/cw/ki_scratch/runs/baselines_on.txt', encoding='utf-8').read()
FH = 'C:/cw/wt_ki/cartalith-native/crates/cartalith-godot/src/fh_r2_baseline.rs'
G1 = 'C:/cw/wt_ki/cartalith-native/crates/cartalith-godot/src/g1_baseline.rs'
KI = 'Ruling KI (`hypsometry_ki`, 2026-12-14)'

def sub1(s, old, new):
    assert s.count(old) == 1, (s.count(old), old[:120])
    return s.replace(old, new)

# ---- FH-R2 AT_CURRENT ----
new_fh = {tuple(map(int, m[:3])): m[3:] for m in re.findall(
    r'^FHR2 \((\d+), (\d+), (\d+), (0x[0-9a-f]{16}), (0x[0-9a-f]{16}), (0x[0-9a-f]{16}), (0x[0-9a-f]{16})\)', LOG, re.M)}
assert len(new_fh) == 20, len(new_fh)
s = open(FH, encoding='utf-8', newline='').read()
start = s.index('pub(super) const AT_CURRENT: [Row; 20] = [')
end = s.index('];', start)
body = s[start:end]
moved = {'relations': 0, 'belief': 0, 'urban': 0, 'roster': 0}
def fh_row(m):
    key = (int(m.group(1)), int(m.group(2)), int(m.group(3)))
    old = [m.group(i) for i in (4, 5, 6, 7)]
    new = list(new_fh[key])
    names = ['roster', 'relations', 'belief', 'urban']
    was = [f'{n} was {o}' for n, o, nw in zip(names, old, new) if o != nw]
    for n, o, nw in zip(names, old, new):
        if o != nw: moved[n] += 1
    note = (', '.join(was) + f' before {KI}; ') if was else ''
    return f'    ({key[0]}, {key[1]}, {key[2]}, {new[0]}, {new[1]}, {new[2]}, {new[3]}), // {note}'
body2 = re.sub(r'^    \((\d+), (\d+), (\d+), (0x[0-9a-f]{16}), (0x[0-9a-f]{16}), (0x[0-9a-f]{16}), (0x[0-9a-f]{16})\), // ',
               fh_row, body, flags=re.M)
assert body2.count(f'before {KI}') == 20, body2.count(f'before {KI}')
s = s[:start] + body2 + s[end:]
print('FH-R2 moved columns', moved)
assert moved['roster'] == 0
doc = ('/// RE-RECORDED 2026-12-14 for owner Ruling KI (`hypsometry_ki`: Ruling IL\'s kept share of each unprotected cell\'s\r\n'
       '/// height lifts it at most about `KI_LIFT_CAP_M` (575 m) above the remap, so the uplands no longer climb into the\r\n'
       '/// frost line; on in the app\'s `params::defaults()`, section 7p). Attributed on the tree rebased onto `b1d3a714` by\r\n'
       '/// forcing it off in `params::defaults()` (restored): all 7 ignored tests of this file held on the old pins, and\r\n'
       '/// `g1_baseline`\'s two reds there are the Volcano leftovers\' (`757efd92`; see `G1_0`). With it on: relations,\r\n'
       f'/// belief and urban moved on {moved["relations"]}, {moved["belief"]} and {moved["urban"]} of 20 rows, the roster on none; the M2, M3, M5 and M6 bars\r\n'
       '/// still pass. Each moved row says what it was.\r\n')
s = sub1(s, 'pub(super) const AT_CURRENT: [Row; 20] = [', doc + 'pub(super) const AT_CURRENT: [Row; 20] = [')
open(FH, 'w', encoding='utf-8', newline='').write(s)

# ---- G1_0 ----
new_g1 = {tuple(map(int, m[:3])): m[3:] for m in re.findall(
    r'^G1 \((\d+), (\d+), (\d+), (0x[0-9a-f]{16}), (0x[0-9a-f]{16})\)', LOG, re.M)}
assert len(new_g1) == 20, len(new_g1)
MAIN = {(707, 800, 6): 10491059538834726647, (707, 800, 24): 1866354391162802703}
VL = ('the Volcano leftovers (`volc.super_scalloped_rim`, `volc.maar_water_sites`, `757efd92`, 2026-12-13, which did not '
      're-record it; with both forced off on `b1d3a714` this row held, 2026-12-14)')
g = open(G1, encoding='utf-8', newline='').read()
start = g.index('const G1_0: [G1Row; 20] = [')
end = g.index('];', start)
body = g[start:end]
gm = {'gov': 0, 'man': 0}
def g1_row(m):
    key = (int(m.group(1)), int(m.group(2)), int(m.group(3)))
    og, om = m.group(4), m.group(5)
    ng, nm = new_g1[key]
    assert og == ng, key
    if om == nm:
        return m.group(0)
    gm['man'] += 1
    if key in MAIN:
        mid = f'0x{MAIN[key]:016x}'
        note = f'manpower was {mid} before {KI}; manpower was {om} before {VL}; '
    else:
        note = f'manpower was {om} before {KI}; '
    return f'    ({key[0]}, {key[1]}, {key[2]}, {ng}, {nm}), // {note}'
body2 = re.sub(r'^    \((\d+), (\d+), (\d+), (0x[0-9a-f]{16}), (0x[0-9a-f]{16})\), // ', g1_row, body, flags=re.M)
g = g[:start] + body2 + g[end:]
print('G1 manpower moved', gm)
doc = ('/// RE-RECORDED 2026-12-14 for owner Ruling KI (`hypsometry_ki`; attribution in `fh_r2_baseline::AT_CURRENT`\'s last\r\n'
       '/// note). With it forced off, governments held on 20 of 20 and manpower on 18 of 20: the two 707 / 800 km rows read\r\n'
       '/// what `b1d3a714` (main, without this change) reads, moved by the Volcano leftovers (`757efd92`, 2026-12-13), which\r\n'
       '/// did not re-record them; with `volc.super_scalloped_rim` and `volc.maar_water_sites` forced off on `b1d3a714` this\r\n'
       f'/// table and `ea0_ecological_ordering_diagnostic` held (bisected 2026-12-14). With Ruling KI on: manpower moved on {gm["man"]}\r\n'
       '/// of 20 rows, governments on none. No manpower formula moved. Each moved row says what it was.\r\n')
g = sub1(g, 'const G1_0: [G1Row; 20] = [', doc + 'const G1_0: [G1Row; 20] = [')

# ---- EA-0 ----
def ea(name):
    m = re.search(rf'^EA sweep {name}: .* standing within (\d+) above (\d+) below (\d+), mobilization within (\d+) above (\d+) below (\d+), field capped (\d+), hash (0x[0-9a-f]+)', LOG, re.M)
    return m.groups()
sweep = [ea(n) for n in ['subsistence', 'traditionalAgrarian', 'advancedAgrarian', 'improvedAgrarian', 'earlyIndustrial', 'industrial']]
d = re.search(r'^EA default governments: .*standing verdicts within (\d+) above (\d+) below (\d+); E > 1 on (\d+); field capped (\d+);', LOG, re.M).groups()
print('default', d, 'industrial', sweep[5][:3], 'mob4', sweep[4][3:6], 'mob5', sweep[5][3:6])
assert d[:3] == ('137', '8', '145')
g = sub1(g, '    assert_eq!((default.within, default.above, default.below), (133, 14, 143), "standing verdicts");',
         '    // (133, 14, 143) before Ruling KI (2026-12-14; `hypsometry_ki`: with it forced off the line above holds)\r\n'
         f'    assert_eq!((default.within, default.above, default.below), ({d[0]}, {d[1]}, {d[2]}), "standing verdicts");')
g = sub1(g, '    assert_eq!(default.eco_above_one, 113, "non-empty factions with E > 1");',
         f'    // {d[3]} after Ruling KI (2026-12-14; 113 with `hypsometry_ki` forced off)\r\n'
         f'    assert_eq!(default.eco_above_one, {d[3]}, "non-empty factions with E > 1");')
g = sub1(g, '    assert_eq!(default.capped, 12, "field armies at FIELD_CAP of the levy");',
         f'    // {d[4]} after Ruling KI (2026-12-14; 12 with `hypsometry_ki` forced off)\r\n'
         f'    assert_eq!(default.capped, {d[4]}, "field armies at FIELD_CAP of the levy");')
# sweep hashes
hs = g.index('    let hashes: Vec<u64> = sweep_hash.iter().map(|h| h.0).collect();')
he = g.index('"ag-tech sweep manpower hashes"', hs)
blk = g[hs:he]
olds = re.findall(r'^            (0x[0-9a-f]{16}),', blk, re.M)
assert len(olds) == 6, olds
for o, sw in zip(olds, sweep):
    blk = blk.replace(f'            {o},', f'            0x{int(sw[7], 16):016x},', 1)
MAINH = [1096315131785865631, 13877696735038716789, 15167610327448401126, 4933125811905391617, 4293153095430652862, 979383461395775299]
note = ('    // RE-RECORDED 2026-12-14 for Ruling KI (`hypsometry_ki`: the worlds, not the model; with it forced off every count\r\n'
        '    // here held and the six hashes read `b1d3a714`\'s). The six before, in order: ' + ', '.join(f'0x{h:016x}' for h in MAINH) + '.\r\n'
        '    // Those were moved by the Volcano leftovers (`757efd92`, 2026-12-13; with `volc.super_scalloped_rim` and\r\n'
        '    // `volc.maar_water_sites` forced off on `b1d3a714` the pins held), which did not re-record them; the six before\r\n'
        '    // that, in order: ' + ', '.join(olds) + '. Every ordered count still reads 290.\r\n')
blk = note + blk
g = g[:hs] + blk + g[he:]
ind = sweep[5][:3]
g = sub1(g, '        (249, 0, 41), // ', f'        ({ind[0]}, {ind[1]}, {ind[2]}), // (249, 0, 41) before Ruling KI (2026-12-14; `hypsometry_ki`: with it forced off the line holds); ')
g = sub1(g, 'not an ordering failure; since Ruling IU item 1 there is none.',
         'not an ordering failure; since Ruling IU item 1 there was none, and Ruling KI\r\n'
         '    // (2026-12-14) brings one back (ordered still 290 of 290; which world reads it is not attributed here).')
m4, m5 = sweep[4][3:6], sweep[5][3:6]
g = sub1(g, '    assert_eq!(mob(&sweep[4]), (26, 0, 264), // ',
         f'    assert_eq!(mob(&sweep[4]), ({m4[0]}, {m4[1]}, {m4[2]}), // (26, 0, 264) before Ruling KI (2026-12-14, `hypsometry_ki`); ')
g = sub1(g, '    assert_eq!(mob(&sweep[5]), (290, 0, 0), // ',
         f'    assert_eq!(mob(&sweep[5]), ({m5[0]}, {m5[1]}, {m5[2]}), // (290, 0, 0) before Ruling KI (2026-12-14, `hypsometry_ki`); ')
assert sweep[3][3:6] == ('290', '0', '0')
open(G1, 'w', encoding='utf-8', newline='').write(g)
print('written')

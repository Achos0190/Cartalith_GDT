"""m3_table.py OFF_DUMP ON_DUMP: CS-3 (urban_landing) from two cs0_probe dumps of one world: the landings and hards
with the switch on, their length and walk, the sheds, and proof that the switch moves no market, house or street
(it asserts it). Prints the hard towns' indices for the frames."""
import json, sys, math, statistics
def load(p):
    out = {}
    f = open(p, encoding='utf-8'); next(f)
    for line in f:
        r = json.loads(line); d = r.get('d')
        if d is not None:
            out[r['i']] = (r, d)
    return out
a, b = load(sys.argv[1]), load(sys.argv[2])
assert set(a) == set(b)
moved = [i for i in a if (a[i][1]['market'], a[i][1]['buildings'], a[i][1]['edges']) != (b[i][1]['market'], b[i][1]['buildings'], b[i][1]['edges'])]
print('towns laid', len(a), '| market, houses or streets differ with the switch on:', len(moved), moved[:10])
assert not moved
off_l = [i for i in a if a[i][1].get('landing')]
on_l = [i for i in b if b[i][1].get('landing')]
hards = [i for i in on_l if b[i][1]['landing']['hard']]
print('landings: off', len(off_l), 'on', len(on_l), '| hards', len(hards), '| at a quay or waterfront street', len(on_l) - len(hards))
def seglen(pts): return math.dist(pts[0], pts[1])
hl = []; sheds = []
for i in hards:
    det = b[i][1].get('details', [])
    seg = [x for x in det if x['kind'] == 'landing']; sh = [x for x in det if x['kind'] == 'boathouse']
    assert len(seg) == 1, (i, len(seg))
    hl.append(seglen(seg[0]['pts'])); sheds.append(len(sh))
walk = sorted(b[i][1]['landing']['walk_min'] for i in on_l); wm = sorted(b[i][1]['landing']['walk_m'] for i in on_l)
if hards:
    print('hard length m: min %.1f median %.1f max %.1f | sheds per hard: %s' % (min(hl), statistics.median(hl), max(hl), {k: sheds.count(k) for k in sorted(set(sheds))}))
if on_l:
    print('walk market to landing: m min %.0f median %.0f max %.0f | minutes min %.1f median %.1f max %.1f' % (wm[0], statistics.median(wm), wm[-1], walk[0], statistics.median(walk), walk[-1]))
print('hard towns:', [(i, b[i][0]['kind'], b[i][0]['pop'], round(hl[k], 1), sheds[k]) for k, i in enumerate(hards)])
setb = [i for i in on_l if (b[i][1].get('setback') or {}).get('to_m') is not None]
print('landings of set-back towns:', [(i, b[i][1]['setback']['text'], round(b[i][1]['landing']['walk_m']), round(b[i][1]['landing']['walk_min'], 1), b[i][1]['landing']['hard']) for i in setb][:40])

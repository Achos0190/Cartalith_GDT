"""C-7's fix, measured: the README's tables from c7f.rs's lines.   pool.py <dir of one file a world> [seeds of the date line's planets left out of the sums]"""
import glob, os, re, sys
from collections import defaultdict
W = {}
for f in sorted(glob.glob(sys.argv[1] + '/*.txt')):
    d = defaultdict(list)
    for l in open(f, encoding='utf-8', errors='replace'):
        c = l.rstrip('\n').split('|')
        if len(c) > 4 and c[0] == 'V': d[c[3]].append('|'.join(c[4:])); d['name'] = c[2]
    t = open(f, encoding='utf-8', errors='replace').read()
    assert 'test result: ok' in t, f
    W[os.path.basename(f)[:-4]] = d
n = lambda s: [float(x) for x in re.findall(r'-?\d+\.?\d*', s)]
print('world | late cones | cells at 1 m off > on (largest plate km2) | summits planned over 100 m: finished/planned least..most, flat | K7 off its ground by at most, all map (m) | on cones up / down | elsewhere up / down | climbing > 50 m | lakes | towns on cones | domes, maars')
S = defaultdict(float); worst = []
for s, d in W.items():
    if 'same field' in d or 'none' in d: print(s, d['name'], 'no young cone: field equal', d['same field']); continue
    c = d['count'][0]; m = re.search(r'stamped (\d+), young (\d+), held back (\d+) \(same set and order (\w+)\).*domes (\d+) > (\d+), maars (\d+) > (\d+)', c); assert m[4] == 'true', s
    p = [re.search(r'at 1 m (\d+) \(.*off (\d+)\), largest (\d+) cells = (\S+) km2', x) for x in d['plate']]
    z = re.search(r'over 100 m: (\d+); at or under 1 m now (\d+); finished over planned: least (\S+) .*most (\S+); under 0.5: (\d+)', d['summits'][0])
    k7 = max([abs(n(re.search(r'most ([+-]\S+) m', x)[1])[0]) for x in d['copy'] if x.startswith('k7 out against never')] or [float('nan')])
    big = {k: [n(x.split(': ')[1])[0] for x in d['largest'] if x.startswith('finished, ' + k)] for k in ('on cones', 'elsewhere', 'beside')}
    hi = lambda k: f'{max([v for v in big[k] if v > 0] or [0]):+.0f} / {min([v for v in big[k] if v < 0] or [0]):+.0f}'
    w = [re.search(r'river cells (\d+) \(on cones (\d+)\), dry (\d+), climbing over 1 m (\d+) \(over 50 m (\d+), most (\d+)\); lake cells (\d+)', x) for x in d['water']]
    t = [re.search(r': (\d+), in water (\d+), people (\d+)', x) for x in d['towns']]; cone = [len([x for x in d['conetown'] if x.startswith(a + ':')]) for a in ('off', 'on')]
    print(f"{s} {d['name']} | {m[3]} | {p[0][1]} > {p[1][1]} ({p[0][4]} > {p[1][4]}) | {z[1]}: {z[3]}..{z[4]}, {z[2]} | {k7:.1f} | {hi('on cones')} | {hi('elsewhere')} | {w[0][5]} > {w[1][5]} | {w[0][7]} > {w[1][7]} | {cone[0]} > {cone[1]} | {m[5]} > {m[6]}, {m[7]} > {m[8]}")
    if s.startswith('94'): continue
    for k, v in dict(worlds=1, stamped=m[1], late=m[3], plate_off=p[0][1], plate_on=p[1][1], summits=z[1], flat=z[2], under_half=z[5], rivers_off=w[0][1], rivers_on=w[1][1], dry_off=w[0][3], dry_on=w[1][3], climb_off=w[0][5], climb_on=w[1][5], lakes_off=w[0][7], lakes_on=w[1][7],
        towns_off=t[0][1], towns_on=t[1][1], wet_off=t[0][2], wet_on=t[1][2], people_off=t[0][3], people_on=t[1][3], cone_off=cone[0], cone_on=cone[1], domes_off=m[5], domes_on=m[6], maars_off=m[7], maars_on=m[8]).items(): S[k] += float(v)
print({k: int(v) for k, v in S.items()})
for k in ('same', 'line', 'rock', 'ms'): print(k); [print('  ', s, x) for s, d in W.items() for x in d[k]]
print('sea level, marks and impacts equal everywhere:', all('false' not in x for d in W.values() for x in d['same']))
print('cells lowered by K8:', sum(int(re.search(r'lowered cells (\d+)', x)[1]) for d in W.values() for x in d['cone']))
f = [(float(re.search(r'foot step grew at most (-?\d+)', x)[1]), s, x[:90]) for s, d in W.items() for x in d['cone']]; print('the foot steps that grew most:', *sorted(f, reverse=True)[:5], sep='\n   ')
print('single', *[f'   {s} {x}' for s, d in W.items() for x in d['single'] if x.startswith('on cones')], sep='\n')
print('climb', *[f'   {s} {x}' for s, d in W.items() for x in d['climb'] if not x.endswith(' 0') or ': over 50 m 0' not in x], sep='\n')
print('towns on young cones', *[f'   {s} {x}' for s, d in W.items() for x in d['conetown']], sep='\n')
print('lakes', *[f'   {s} {x}' for s, d in W.items() for x in d['lake']], sep='\n')
print('valley', *[f'   {s} {x}' for s, d in W.items() for x in d['valley']], sep='\n')
print('summits far from plan', *[f'   {s} {x}' for s, d in W.items() for x in d['summit'] if (lambda v: v[0] > 100 and not 0.9 < v[4] / v[0] < 1.1)(n(x.split('planned ')[1]))], sep='\n')

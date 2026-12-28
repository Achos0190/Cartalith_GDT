"""Groups of volcanoes, from pile.rs' P lines, one folder of 47 worlds an arm.   piles.py [-l] <dir> [<dir> ...]     -l: also every volcano that stands over its bar in the last arm
pile: what the volcanoes add at the summit in the finished land, the summit less the ground S8 found there (S8's own sum would miss S13, which opens the old calderas and closes the young ones).
Bars, metres over the ring round the foot: scoria cone 735 (the tip its limit is told in; 424 for its rim), stratocone 4 900, shield 10 200; half a per cent for rounding, as the independent check read them."""
import glob, os, re, sys
L = {'Cinder': 735, 'Strato': 4900, 'Shield': 10200}; TOL = 1.005
num = lambda s: float(re.search(r'-?[\d.]+|NaN', s)[0])
def rd(d):
    R = []
    for f in sorted(glob.glob(d + '/*.txt'), key=lambda f: int(re.sub(r'\D', '', os.path.basename(f)) or 0)):
        for l in open(f, encoding='utf-8', errors='replace'):
            if not l.startswith('P|'): continue
            p = l.rstrip('\n').split('|'); g = dict(zip(('own', 'years', 'top', 'at', 'ring', 'pile', 'ground', 'ring_g'), p[4:12]))
            r = {k: num(v) for k, v in g.items() if k != 'at'}; r.update(w=int(p[1]), i=int(p[2]), k=p[3], at=p[7][3:], n=int(num(p[12])), sh=int(num(p[12].split('shields')[1])), gring=num(p[13].split('ring')[1]), gn=int(num(p[13].split(' n ')[1])), gring_g=num(p[14]), h=p[15][8:])
            # the group's own bar: a shield in it makes it a shield group; a scoria cone on nothing is its own
            r['pile'] = r['top'] - r['ground']; r['bar'] = L['Shield'] if r['sh'] else L['Strato'] if r['n'] else L['Cinder']; R.append(r)
    return R
args = [a for a in sys.argv[1:] if a != '-l']; A = [rd(d) for d in args]
print('arms:', ' > '.join(args)); print('worlds', len({r['w'] for r in A[-1]}), 'volcanoes', [len(a) for a in A])
row = lambda what, f: print(f'  {what:75}', ' > '.join(str(f(a)) for a in A))
for k in L:
    print(k, 'of', ' > '.join(str(sum(r['k'] == k for r in a)) for a in A)); bar = L[k] * TOL; of = lambda a: [r for r in a if r['k'] == k]
    row('summit over the bar above the ring round its own foot (the check\'s measure)', lambda a: sum(r['top'] - r['ring'] > bar for r in of(a)))
    row('   the most, m', lambda a: round(max(r['top'] - r['ring'] for r in of(a))))
    if k != 'Cinder':
        row('   of these, less than the bar without the old ground\'s own step', lambda a: sum(r['top'] - r['ring'] > bar and r['pile'] <= bar for r in of(a)))
        row('all the volcanoes on the summit add more than the bar', lambda a: sum(r['pile'] > (L['Strato'] if not r['sh'] else L['Shield']) * TOL + (424 if r['n'] else 0) for r in of(a)))
        row('   the most they add, m', lambda a: round(max(r['pile'] for r in of(a))))
print('Groups (summits of stratocones and shields, a summit once): over the bar of the group, above the ring round the group\'s foot')
def groups(a):
    G = {}
    for r in a:
        if r['k'] != 'Cinder' and r['n'] and r['gn'] > 20: G[r['w'], r['at']] = r
    return list(G.values())
for name, f in (('stratocone groups', lambda r: r['sh'] == 0), ('groups with a shield', lambda r: r['sh'] > 0), ('two and more on one summit', lambda r: r['n'] > 1)):
    row(name, lambda a: sum(map(f, groups(a))))
    row('   stand over the bar', lambda a: sum(f(r) and r['top'] - r['gring'] > r['bar'] * TOL for r in groups(a)))
    row('   the most, m', lambda a: round(max(r['top'] - r['gring'] for r in groups(a) if f(r))))
    row('   of these the pile itself is over the bar', lambda a: sum(f(r) and r['top'] - r['gring'] > r['bar'] * TOL and r['pile'] > r['bar'] * TOL for r in groups(a)))
    row('   of these the ground under the summit was the rest above the ring already', lambda a: sum(f(r) and r['top'] - r['gring'] > r['bar'] * TOL and r['pile'] <= r['bar'] * TOL and r['ground'] - r['gring_g'] > 0 for r in groups(a)))
print('Scoria cones over the bar above their ring: on a stratocone or shield, on open ground')
row('', lambda a: '%d + %d' % tuple(sum(r['k'] == 'Cinder' and r['top'] - r['ring'] > L['Cinder'] * TOL and (r['n'] > 0) == b for r in a) for b in (True, False)))
print('Pairs of the arms: how much lower the highest summits became, m, median of the groups of two and more:', end=' ')
last = {(r['w'], r['i']): r for r in A[-1]}
for a in A[:-1]:
    d = sorted(r['top'] - last[r['w'], r['i']]['top'] for r in a if r['n'] > 1 and (r['w'], r['i']) in last); print(round(d[len(d) // 2]), 'p90', round(d[int(len(d) * .9)]), 'n', len(d), end='; ')
print()
if '-l' in sys.argv:
    print('Exceptions in the last arm, by world: volcano, summit over the group\'s ring = pile + old ground over that ring\'s old ground ; heights of the group')
    for r in sorted(groups(A[-1]), key=lambda r: (r['w'], -r['top'])):
        if r['top'] - r['gring'] > r['bar'] * TOL: print(f"  {r['w']} {r['at']} {'shield group' if r['sh'] else 'stratocones'} {r['top'] - r['gring']:.0f} = {r['pile']:.0f} + {r['ground'] - r['gring_g']:.0f} (the ring since: {r['gring_g'] - r['gring']:+.0f}); {r['h']}")

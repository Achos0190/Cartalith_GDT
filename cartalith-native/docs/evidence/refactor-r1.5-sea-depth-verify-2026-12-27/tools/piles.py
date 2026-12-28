"""How high volcanoes stand as mountains, not each by itself: from the G rows of v14.rs `worlds`.  piles.py <worlds.txt> [arm, hf]
own: the cone's own height as stamped. stands: its highest finished cell less the middle of the ring at 1 to 1.3 radii. clean: the same over the ring's cells that lie under no other cone (needs more than 5).
pile: what all cones together put on the ground at its summit (S8 out less S8 in). over: how many cones cover that summit cell. A limit is passed at 0.5 % over it."""
import re, sys
from collections import defaultdict
K = {'Cinder': 735, 'Strato': 4900, 'Shield': 10200}; arm = sys.argv[2] if len(sys.argv) > 2 else 'hf'; num = lambda s: float(re.search(r'-?[\d.]+|NaN', s)[0]); G, W = defaultdict(list), defaultdict(list)
for l in open(sys.argv[1], encoding='utf-8', errors='replace'):
    r = l.rstrip('\n').split('|')
    if r[0] == 'G' and r[1] == arm: g = dict(s=r[2], k=r[5], own=num(r[6]), top=num(r[7]), pile=max(num(r[10]), num(r[11])), over=int(num(r[12])), ring=num(r[13]), clean=float(r[14].split()[-1]), n=int(r[14].split()[3])); G[g['k']].append(g); W[g['s']].append(g)
bad = {'own': lambda g, L: g['own'] > L, 'stands': lambda g, L: g['top'] - g['ring'] > L, 'clean': lambda g, L: g['n'] > 5 and g['top'] - g['clean'] > L, 'pile': lambda g, L: g['pile'] > L}
print('arm', arm)
for k, v in G.items():
    L = K[k] * 1.005; print(f'{k:7} {len(v)} cones; over {K[k]} m:', ', '.join(f'{n} {sum(f(g, L) for g in v)}' for n, f in bad.items()), f"; stands over it and no other cone on its summit {sum(bad['stands'](g, L) and g['over'] <= 1 for g in v)}; highest stands {max(g['top'] - g['ring'] for g in v):.0f}, pile {max(g['pile'] for g in v):.0f}, own {max(g['own'] for g in v):.0f}")
print('per world, stratocones and shields that stand over their limit / of; highest pile')
for s, v in W.items():
    b = [g for g in v if g['k'] != 'Cinder']; n = sum(bad['stands'](g, K[g['k']] * 1.005) for g in b)
    if n: print(s, n, '/', len(b), f"{max(g['pile'] for g in b):.0f} m")

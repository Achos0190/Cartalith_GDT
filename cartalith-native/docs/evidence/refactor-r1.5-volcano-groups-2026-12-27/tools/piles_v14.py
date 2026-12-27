"""The checker's own bar (`tools/piles.py` of refactor-r1.5-sea-depth-verify-2026-12-27) on its 42 worlds, before and after this round, and what is left over it: the volcanoes, or ground that was high before them.
piles_v14.py <worlds.txt> <arm before> <arm after>   the G rows of v14.rs. added: the finished summit less the ground S8 found under it."""
import re, sys
from collections import defaultdict
K = {'Cinder': 735, 'Strato': 4900, 'Shield': 10200}; num = lambda s: float(re.search(r'-?[\d.]+|NaN', s)[0]); G = defaultdict(list)
for l in open(sys.argv[1], encoding='utf-8', errors='replace'):
    r = l.rstrip('\n').split('|')
    if r[0] == 'G' and r[1] in sys.argv[2:4]: G[r[1], r[5]].append(dict(w=r[2], i=r[4], top=num(r[7]), at=r[7].split('at ')[1], under=num(r[9]), ring=num(r[13]), n=int(num(r[12]))))
for k in ('Strato', 'Shield', 'Cinder'):
    for arm in sys.argv[2:4]:
        v = G[arm, k]; L = K[k] * 1.005; o = [g for g in v if g['top'] - g['ring'] > L]
        print(f"{arm:4} {k:6} {len(v)}: stand over {K[k]} m above the ring {len(o)}, highest {max(g['top'] - g['ring'] for g in v):.0f} m; the volcanoes themselves add more than that {sum(g['top'] - g['under'] > L for g in v)}, most {max(g['top'] - g['under'] for g in v):.0f} m")
print('\nstratocones still over the bar: summit above the ring = what the volcanoes added + how high the old ground stood above the ring (one line a summit)')
seen = {}
for g in G[sys.argv[3], 'Strato']:
    if g['top'] - g['ring'] > 4924.5: seen.setdefault((g['w'], g['at']), []).append(g)
for (w, at), v in seen.items():
    g = max(v, key=lambda g: g['top'] - g['ring']); print(f"{w} ({at}) {len(v)} cone(s): {g['top'] - g['ring']:.0f} = {g['top'] - g['under']:.0f} + {g['under'] - g['ring']:.0f}")

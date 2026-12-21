from common import *
import collections
fs=[p for p in files() if p.endswith('.gd')]
agg=collections.defaultdict(lambda:[0,0,0])
rows=[]
for p in fs:
    s=read(p); n,c=loc(s); k=cls(p)
    agg[k][0]+=1; agg[k][1]+=n; agg[k][2]+=c
    rows.append((n,c,p,k))
for k,v in agg.items(): print(k,v)
print('TOTAL',len(fs),sum(v[1] for v in agg.values()),sum(v[2] for v in agg.values()))
rows.sort(reverse=True)
print('--- top 40')
for r in rows[:40]: print(r)
print('--- >2000')
for r in rows:
    if r[0]>2000: print(r)
print('--- >1000 count', sum(1 for r in rows if r[0]>1000))
print('--- product by dir')
d=collections.defaultdict(lambda:[0,0])
for n,c,p,k in rows:
    if k=='product':
        key='/'.join(p.split('/')[:-1]) or '.'
        d[key][0]+=1; d[key][1]+=n
print(dict(d))
print('--- other', [r for r in rows if r[3] in ('other','stray')])

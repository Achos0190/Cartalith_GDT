import sys,statistics as st
rows=[]
for l in open(sys.argv[1],encoding='utf-8',errors='replace'):
    if l.startswith('TR f='):
        d=dict(kv.split('=') for kv in l.split()[1:]); rows.append({k:float(v) for k,v in d.items()})
L=6
for i,r in enumerate(rows):
    r['rc']=rows[i+L]['rcpu'] if i+L<len(rows) else float('nan'); r['rest']=r['ms']-r['rc']-r['lyd']
def summ(tag,rs):
    if not rs: print(tag,'none'); return
    print('%-14s n=%3d '%(tag,len(rs))+' '.join('%s %.1f'%(k,st.median(r[k] for r in rs)) for k in ['ms','rc','lyd','rest','calls','lodpend']))
summ('idle',[r for r in rows if r['notch']==0][-60:])
for lo,hi in ((1,3),(4,11),(12,24)):
    rs=[r for r in rows if lo<=r['notch']<=hi]
    summ('n%d-%d over'%(lo,hi),[r for r in rs if r['ms']>16.7]); summ('n%d-%d under'%(lo,hi),[r for r in rs if r['ms']<=16.7])
ov=[r for r in rows if 1<=r['notch']<=24 and r['ms']>16.7]
print('over frames by dominant term: render>=50%%: %d, layer draw>=50%%: %d, neither: %d'%(sum(r['rc']>=r['ms']/2 for r in ov),sum(r['lyd']>=r['ms']/2 for r in ov),sum(r['rc']<r['ms']/2 and r['lyd']<r['ms']/2 for r in ov)))
print('over with render>16.7 alone: %d; with lyd>8: %d'%(sum(r['rc']>16.7 for r in ov),sum(r['lyd']>8 for r in ov)))

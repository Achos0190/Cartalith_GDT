"""cmp.py before after: compares two smv_worlds records by name; every difference with its place and size."""
import sys,collections
sys.stdout.reconfigure(encoding='utf8')
def rd(p):
    d=collections.OrderedDict()
    for l in open(p,encoding='utf8'):
        _,w,t,*r=l.rstrip('\n').split('|'); d.setdefault(w,collections.defaultdict(list))[t].append(r)
    return d
a,b=rd(sys.argv[1]),rd(sys.argv[2]); assert list(a)==list(b),(list(a),list(b))
GW={'r800':2048,'r1600':1536,'r3200':2048,'planet-a':2048,'planet-b':1536}
P=lambda s:[tuple(map(float,q.split(','))) for q in s.split()]
def dev(p,q):
    """largest distance in cells from a point of p to the nearest point of q (dense lines)"""
    return max(min((x-u)**2+(y-v)**2 for u,v in q)**.5 for x,y in p) if p and q else -1
for w in a:
    A,B=a[w],b[w]; gw=GW.get(w,1024); km={'r':0}.get('x',0)
    da,db={r[0]:r[1] for r in A['D']},{r[0]:r[1] for r in B['D']}
    print(f'{w}: {len(da)} fields; moved:',', '.join(k for k in da if da[k]!=db.get(k)) or 'none','' if da.keys()==db.keys() else 'FIELD SET DIFFERS')
    print('   ',' ; '.join(f'{x[0]} {x[1]}'+('' if x==y else f' -> {y[1]}') for x,y in zip(A['N'],B['N'])),f'; settlements {len(A["S"])}, roads {len(A["W"])}, lanes {len(A["L"])}')
    la,lb={r[0]:r[1:] for r in A['R']},{r[0]:r[1:] for r in B['R']}
    for k in la:
        if la[k]!=lb[k]: print(f'    layer {k}: {la[k][1]} -> {lb[k][1]} (ordinary: {lb[k][2]}, {lb[k][3]}, {lb[k][4]})')
    sa,sb={r[1]:r for r in A['S']},{r[1]:r for r in B['S']}
    for k in sa.keys()|sb.keys():
        if sa.get(k)!=sb.get(k): x=int(k.split(',')[0]); print(f'    settlement at {k} (seam {min(x,gw-1-x)}):',sa.get(k),'->',sb.get(k))
    for t,n in (('W','road'),('L','lane')):
        if len(A[t])!=len(B[t]): print(f'    {n}s {len(A[t])} -> {len(B[t])}')
        for x,y in zip(A[t],B[t]):
            if x!=y: p,q=P(x[-1]),P(y[-1]); print(f'    {n} {x[0]} {x[1]} {x[2]}: km {x[-2]} -> {y[-2]}, points {len(p)} -> {len(q)}, farthest aside {dev(p,q):.2f}/{dev(q,p):.2f} cells')

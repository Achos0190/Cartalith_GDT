"""Compares two fx10bc_worlds records. usage: worldcmp.py before.txt after.txt"""
import sys,collections,struct
def rd(p):
    d=collections.defaultdict(dict)
    for l in open(p,encoding='utf8'):
        t,w,k,*r=l.strip().split('|'); d[(t,w)][k]=r
    return d
f=lambda h:struct.unpack('>d',bytes.fromhex(h))[0]
a,b=rd(sys.argv[1]),rd(sys.argv[2])
for w in dict.fromkeys(k[1] for k in a):
    A,B=a[('TUNE',w)],b[('TUNE',w)]; print(f'{w}: {len(A)} fields, moved:',', '.join(k for k in A if A[k]!=B.get(k)) or 'none', '' if A.keys()==B.keys() else 'FIELD SET DIFFERS')
    for t,n in (('SEA','sea lanes'),('WAY','roads')):
        A,B=a[(t,w)],b[(t,w)]; K=[k for k in A if k in B]
        km=[abs(f(A[k][0])-f(B[k][0])) for k in K]
        print(f'   {n}: {len(A)} -> {len(B)}; course changed {sum(A[k][1]!=B[k][1] for k in K)}; length bits changed {sum(x>0 for x in km)}, by at most {max(km,default=0):.2e} km')
        for k in K:
            if A[k][1]!=B[k][1]: print(f'      {k}: {f(A[k][0]):.6f} -> {f(B[k][0]):.6f} km, points {A[k][2]} -> {B[k][2]}')
    A,B=a[('TOWN',w)],b[('TOWN',w)]; print(f'   towns: {len(A)} -> {len(B)}; changed (place, people, kind, faction): {sum(A.get(k)!=B.get(k) for k in A)}')

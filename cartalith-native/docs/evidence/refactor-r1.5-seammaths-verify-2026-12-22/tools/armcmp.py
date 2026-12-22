import sys,os
def rd(p):
    d={}
    for l in open(p,encoding='utf8'):
        _,w,t,*r=l.rstrip('\n').split('|'); d.setdefault(w,{}).setdefault(t,[]).append(r)
    return d
def cmp(A,B):
    a={r[1]:r for r in A['S']}; b={r[1]:r for r in B['S']}; k=a.keys()&b.keys()
    dr=lambda d:{r[-1] for r in d.get('W',[]) if float(r[-2])>0}; ln=lambda d:{r[-1] for r in d.get('L',[])}
    D=lambda d:{r[0]:r[1] for r in d['D']}
    terr=D(A)['civ.territory']!=D(B)['civ.territory']; prov=D(A)['civ.provinces']!=D(B)['civ.provinces']
    return f"places {len(a)} -> {len(b)}, kept {len(k)}; kind changed {sum(a[x][3]!=b[x][3] for x in k)}, people changed {sum(a[x][2]!=b[x][2] for x in k)}, renamed {sum(a[x][-1]!=b[x][-1] for x in k)}; drawn roads {len(dr(A))} -> {len(dr(B))}, same course {len(dr(A)&dr(B))}; lanes {len(ln(A))} -> {len(ln(B))}, same {len(ln(A)&ln(B))}; territory {'MOVED' if terr else 'same'}, provinces {'MOVED' if prov else 'same'}"
if len(sys.argv)==3:
    a,b=rd(sys.argv[1]),rd(sys.argv[2])
    for w in a: print(w,'|',cmp(a[w],b[w]))
else:
    off=rd('arms/water,copper,ocean,cost,village.txt')
    for f in ['none','water','copper','ocean','cost','village','copper,ocean,cost,village','water,ocean,cost,village','water,copper,cost,village']:
        if not os.path.exists(f'arms/{f}.txt'): continue
        d=rd(f'arms/{f}.txt')
        for w in d: print(f'off: {f:28}',w,'| against all off:',cmp(off[w],d[w]))

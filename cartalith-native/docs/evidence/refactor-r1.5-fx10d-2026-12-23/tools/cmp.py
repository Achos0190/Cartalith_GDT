"""cmp.py before after [-v]: two fx_worlds records and their raw heights, world by world. Prints a table line a world, and every place, road, lane and town plan that differs with its size."""
import sys,collections,array,os,re
sys.stdout.reconfigure(encoding='utf8'); v='-v' in sys.argv
D='C:/cw/t8-target/fx10d/'
def rd(l):
    d=collections.OrderedDict()
    for x in open(D+l+'/worlds.txt',encoding='utf8'):
        _,w,t,*r=x.rstrip('\n').split('|'); d.setdefault(w,collections.defaultdict(list))[t].append(r)
    return d
A,B=sys.argv[1:3]; a,b=rd(A),rd(B)
def f32(l,w): z=array.array('f'); z.frombytes(open(f'{D}{l}/dump/{w}.f32','rb').read()); return z
P=lambda s:[tuple(map(float,q.split(','))) for q in s.split()]
def dev(p,q): return max(min((x-u)**2+(y-v)**2 for u,v in q)**.5 for x,y in p) if p and q else -1
print('world | heights that differ, % | largest, m | over 1 m, cells | sea level | land, lake, river cells | river cells swapped | places n/moved | pop or name only | roads n/moved | lanes n/moved | town plans n/moved | fields moved')
for w in a:
    if w not in b: continue
    x,y=a[w],b[w]; n=lambda z:{r[0]:r[1] for r in z['N']}; nx,ny=n(x),n(y); sea=float(nx['sea level']); pk=float(nx['peak m'])
    p,q=f32(A,w),f32(B,w); df=[abs(i-j) for i,j in zip(p,q) if i!=j]; k=pk/(1-sea)
    ra,rb=[open(f'{D}{l}/dump/{w}.riv','rb').read() if os.path.exists(f'{D}{l}/dump/{w}.riv') else b'' for l in(A,B)]
    sw=sum(i!=j for i,j in zip(ra,rb)) if ra!=rb else 0
    sa,sb={r[1]:r for r in x['S']},{r[1]:r for r in y['S']}; mv=len(sa.keys()^sb.keys()); oth=[k2 for k2 in sa.keys()&sb.keys() if sa[k2][2:]!=sb[k2][2:]]
    def lines(t): 
        A_,B_=x[t],y[t]; m=[(i,j) for i,j in zip(A_,B_) if i[-1]!=j[-1]]; return len(A_),len(B_),m
    W,L=lines('W'),lines('L'); ta,tb={r[1]:r for r in x['T']},{r[1]:r for r in y['T']}; tm=[k2 for k2 in ta.keys()&tb.keys() if ta[k2][3]!=tb[k2][3]]; site=sum(ta[k2][4]!=tb[k2][4] for k2 in ta.keys()&tb.keys())
    da,db={r[0]:r[1] for r in x['D']},{r[0]:r[1] for r in y['D']}; fm=[k2 for k2 in da if da[k2]!=db.get(k2)]
    c=lambda t:nx[t]+('' if nx[t]==ny[t] else '>'+ny[t])
    print(f"{w} | {100*len(df)/len(p):.3f} | {max(df,default=0)*k:.4g} | {sum(d*k>1 for d in df)} | {'same' if nx['sea level']==ny['sea level'] else nx['sea level']+'>'+ny['sea level']}{'' if nx['peak m']==ny['peak m'] else ' peak '+nx['peak m']+'>'+ny['peak m']} | {c('land')}, {c('lake cells')}, {c('river cells')} | {sw} | {len(sa)}/{mv} | {len(oth)} | {W[0]}{'' if W[0]==W[1] else '>'+str(W[1])}/{len(W[2])} | {L[0]}{'' if L[0]==L[1] else '>'+str(L[1])}/{len(L[2])} | {len(ta)}/{len(tm)} (sites {site}) | {len(fm)}")
    if v:
        if fm: print('    fields:',' '.join(fm))
        for k2 in sorted(sa.keys()^sb.keys()): print('    place',k2,sa.get(k2),'->',sb.get(k2))
        for k2 in oth: print('    place',k2,sa[k2][2:],'->',sb[k2][2:])
        for nme,(_,_,m) in(('road',W),('lane',L)):
            for i,j in m: print(f'    {nme} {i[:3]} km {i[-2]} -> {j[-2]} aside {dev(P(i[-1]),P(j[-1])):.2f}/{dev(P(j[-1]),P(i[-1])):.2f} cells')
        for k2 in tm: print('    plan',ta[k2][:4],'->',tb[k2][3])

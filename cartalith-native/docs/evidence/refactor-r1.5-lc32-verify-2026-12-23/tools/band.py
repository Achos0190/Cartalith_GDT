import collections,math,statistics as st
A=collections.defaultdict(lambda:[[0.0,0] for _ in range(8)]); H=collections.defaultdict(lambda:[0.0]*4); P=collections.defaultdict(dict)
for l in open('C:/cw/lcv/band.log',encoding='utf8',errors='replace'):
    if 'BAND|' not in l: continue
    _,n,a,s,q,land,al,hs,hq,hx=l.strip().split('BAND|')[1].join(['x|','']).split('|'); n,s=int(n),int(s)
    for k,z in enumerate(q.split(',')):
        x,c=z.split('/'); A[(a,s)][k][0]+=float(x); A[(a,s)][k][1]+=int(c)
        P[(a,n,s)][k]=(float(x),int(c))
    h=H[(a,s)]; h[0]+=float(hs); h[1]+=float(hq); h[2]+=float(hx); h[3]+=int(land)/int(al)
N=len({k[1] for k in P}); print('planets',N)
names=['steep E-W','steep N-S','lag 2 E-W','lag 2 N-S','lag 8 E-W','lag 8 N-S','lag 32 E-W','lag 32 N-S']
def val(a,s,k): x,c=A[(a,s)][k]; return x/c
G={'first eighth':range(0,4),'middle (4 to 28)':range(4,28),'the fade, 28':[28],'29':[29],'30':[30],'31':[31]}
for a in ('off','on'):
    print('switch',a)
    for g,r in G.items():
        w=[]
        for k in range(8):
            x=sum(A[(a,s)][k][0] for s in r); c=sum(A[(a,s)][k][1] for s in r); w.append(x/c if k<2 else math.sqrt(x/c))
        hv=[H[(a,s)] for s in r]
        # the noise: its spread within a strip over all planets, and its step from column to column
        sd=math.sqrt(sum(h[1] for h in hv)/len(hv)/N); hx=sum(h[2] for h in hv)/len(hv)/N
        print(f'  {g:18}',' '.join(f'{x:8.1f}' for x in w),f'| E-W over N-S {w[0]/w[1]:.3f} {w[2]/w[3]:.3f} {w[4]/w[5]:.3f} {w[6]/w[7]:.3f} | noise rms {sd:.3f} step {hx:.5f} | land {sum(h[3] for h in hv)/len(hv)/N:.3f}')
print('columns:',names)
# per planet: the fade against the rest, on over off (each strip against itself)
for k in range(8):
    r=[]
    for n in {q[1] for q in P}:
        t=lambda a:(sum(P[(a,n,s)][k][0] for s in range(28,32)),sum(P[(a,n,s)][k][1] for s in range(28,32)))
        (x,c),(y,d)=t('on'),t('off')
        if c>2000 and d>2000: r.append(math.log((x/c)/(y/d)))
    m=st.mean(r); se=st.stdev(r)/math.sqrt(len(r)); print(f'{names[k]:12} fade, on over off: x{math.exp(m):.3f} ({math.exp(m-2*se):.3f} to {math.exp(m+2*se):.3f}), {len(r)} planets')
# is any strip odd? each strip's steepness against the spread of the 28 others
for k in (0,1,2,4,6):
    v=[val('on',s,k) for s in range(32)]; m,sd=st.mean(v[:28]),st.stdev(v[:28]); print(f'{names[k]:12} strips 28 to 31, in spreads of the other 28:',' '.join(f'{(x-m)/sd:+.1f}' for x in v[28:]))
r=[val('on',s,0)/val('on',s,1) for s in range(32)]; m,sd=st.mean(r[:28]),st.stdev(r[:28]); print('E-W over N-S:',f'{m:.3f} +- {sd:.3f}; strips 28 to 31',' '.join(f'{x:.3f} ({(x-m)/sd:+.1f})' for x in r[28:]))

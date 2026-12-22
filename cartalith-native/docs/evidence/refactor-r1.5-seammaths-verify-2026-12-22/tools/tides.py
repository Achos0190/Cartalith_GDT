import array
V='C:/cw/c6b_smv/fin/'
def rd(p):
    d={}
    for l in open(p,encoding='utf8'):
        _,w,t,*r=l.rstrip('\n').split('|'); d.setdefault(w,{}).setdefault(t,[]).append(r)
    return d
a,b=rd(V+'off.txt'),rd(V+'on.txt'); GW={'r800':2048,'r1600':1536,'r3200':2048,'planet-a':2048,'planet-b':1536}
for w in a:
    D=lambda d:{r[0]:r[1] for r in d[w]['D']}; mv=[k for k in D(a) if D(a)[k]!=D(b)[k]]; ly=[x[0] for x,y in zip(a[w]['R'],b[w]['R']) if x!=y]
    same=all(a[w].get(t)==b[w].get(t) for t in 'SWLRN')
    if not mv and same: print(w,'identical: 60 fields, places, roads, lanes, layers'); continue
    x,y=(array.array('f',open(f'{V}{d}/{w}.f32','rb').read()) for d in ('off','on')); gw=GW.get(w,1024); sea=float(next(r[1] for r in a[w]['N'] if r[0]=='sea'))
    m=[i for i in range(len(x)) if x[i]!=y[i]]; S=lambda d:{r[1]:tuple(r[2:]) for r in d[w]['S']}; A,B=S(a),S(b); K=A.keys()&B.keys()
    print(w,'moved:',', '.join(mv)); print('   height cells',len(m),f'({100*len(m)/len(x):.2f} %), raised',sum(y[i]>x[i] for i in m),', on land',sum(x[i]>=sea for i in m),', now land that was sea',sum(x[i]<sea<=y[i] for i in m),', largest',max(abs(y[i]-x[i]) for i in m),'of the height range; farthest from the line',max(min(i%gw,gw-1-i%gw) for i in m),'cells')
    dr=lambda d:{r[-1] for r in d[w]['W'] if float(r[-2])>0}; ln=lambda d:{r[-1] for r in d[w].get('L',[])}
    print('   places',len(A),'->',len(B),'kept',len(K),'people or name changed',sum(A[k]!=B[k] for k in K),'; drawn roads',len(dr(a)),len(dr(b)),'same course',len(dr(a)&dr(b)),'; lanes same',len(ln(a)&ln(b)),'of',len(ln(a)),'; layers',ly)
    for n in ('land','lake cells','river cells'): print('   ',n,[r[1] for d in (a,b) for r in d[w]['N'] if r[0]==n])

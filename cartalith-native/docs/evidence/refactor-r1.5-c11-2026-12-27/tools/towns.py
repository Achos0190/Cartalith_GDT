# towns beside craters, off against on. python towns.py <off dir> <on dir>
import sys,glob,re,os
def rd(d):
    R={}
    for f in glob.glob(d+'/*.txt'):
        s=os.path.basename(f)[:-4]; T=[];C=None;v=n=p=None
        for l in open(f,encoding='utf-8',errors='replace'):
            i=l.find('T|'); 
            if l.startswith('T|'):
                q=l.strip().split('|'); g=lambda x:float(re.search(r'-?[\d.]+',x).group())
                T.append(dict(at=q[2],k=q[3],kind=q[4],yr=g(q[5]),act=q[6],vent=g(q[7]),rim=g(q[8]),over=g(q[9]),r=g(q[10]),h=g(q[11]),soil=g(q[12]),vil='village true' in l,line=l.strip()))
            j=l.find('C|')
            if j==0: q=l.strip().split('|'); C=(int(q[2].split()[1]),int(q[3].split()[1]),int(q[4].split()[1]),q[6])
        R[s]=(T,C)
    return R
A,B=rd(sys.argv[1]),rd(sys.argv[2])
inz=lambda t:t['act']!='Extinct' and t['over']<=min(4,(t['r']-t['rim'])*.5)
dead=lambda t:t['act']=='Extinct' and t['over']<=0
tot=[0]*8
for s in sorted(B,key=int):
    a,b=A.get(s),B[s]
    if not a or not a[1] or not b[1]: print(s,'missing'); continue
    za,zb=[t for t in a[0] if inz(t)],[t for t in b[0] if inz(t)]; da,db=[t for t in a[0] if dead(t)],[t for t in b[0] if dead(t)]
    for i,v in enumerate((len(za),len(zb),len(da),len(db),a[1][0],b[1][0],a[1][2],b[1][2])): tot[i]+=v
    if za or zb or da or db or a[1]!=b[1]:
        print(f"{s}: living zone {len(za)}>{len(zb)} | in a dead crater {len(da)}>{len(db)} | settlements {a[1][0]}>{b[1][0]} villages {a[1][1]}>{b[1][1]} people {a[1][2]}>{b[1][2]}")
        for t in za+da: print('   off',t['line'][:230])
        for t in zb+db: print('   on ',t['line'][:230])
print('totals: living zone, dead crater, settlements, people (off, on)',tot)
print('worlds whose places are unchanged',sum(A[s][1]==B[s][1] for s in B if s in A and A[s][1]))

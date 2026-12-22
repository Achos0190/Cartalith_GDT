"""Reads the throwaway generation run (worlds.log and w/*.f32): what today's rule and the proposal do to the craters the app really draws."""
import math,array,re,sys
F,Q,B=0.52,4.0,367.0   # settling share, quiet and belt rates m/Myr (sheet section 4)
def H(D): return 0.14*D**1.02*1000 if D<=3.2 else 0.149*D**0.40*1000
def rate(b): return Q**(1-b)*B**b
rd=lambda f:(lambda a:(a.frombytes(open(f,'rb').read()),a)[1])(array.array('f'))
W=[];cur=None
for l in open('worlds.log',encoding='utf8',errors='replace'):
    if l.startswith('WORLD') or ' WORLD ' in l: _,s,e,w=l[l.index('WORLD'):].split(); cur=dict(seed=s,earth=e,w=float(w),ws=w,cr=[]); W.append(cur)
    elif l.startswith('CR '): cur['cr'].append(tuple(map(float,l.split()[1:])))
    elif l.startswith('META'): cur['meta']=tuple(map(float,l.split()[1:]))
med=lambda v:sorted(v)[len(v)//2] if v else float('nan')
print("world|peak m|m per unit|craters|at sea|land|land in belt (w>=0.5)|D median km|D max|today bowl kept med|today >0.5|proposal kept med|proposal >0.25|proposal land >20 m left today/prop|fresh drawn/real depth median ratio|10 km relief at quiet land craters med|imprint/drawn med")
TOT=[]
for c in W:
    if 'meta' not in c: continue
    sea,seab,peak,mpu,ca=c['meta']; gw=2048; cell=c['w']/gw
    a,b,bw=(rd(f"w/{c['seed']}_{c['ws']}_{n}.f32") for n in ('a','b','belt')); gh=len(a)//gw
    R=[]
    for cx,cy,r,u,tau in c['cr']:
        i=int(cy)*gw+int(cx); D=2*r*cell; land=b[i]>=seab; w=bw[i] if len(bw) else 0.0; t=u*100
        wear=1-ca*0.8*u; drawn=min(.02+.004*r,.4)*mpu; real=H(D)
        today=math.exp(-tau)*wear; prop=F*math.exp(-rate(w)*t/real)
        k=max(1,int(5/cell)); x0,x1,y0,y1=max(0,int(cx)-k),min(gw-1,int(cx)+k),max(0,int(cy)-k),min(gh-1,int(cy)+k)
        v=[b[y*gw+x] for y in range(y0,y1+1) for x in range(x0,x1+1)]; rel=(max(v)-min(v))*mpu
        imp=(b[i]-a[i])*mpu
        R.append(dict(D=D,t=t,land=land,w=w,today=today,prop=prop,drawn=drawn,real=real,rel=rel,imp=imp,seed=c['seed'],W=c['w']))
    L=[r for r in R if r['land']]; BL=[r for r in L if r['w']>=.5]; QL=[r for r in L if r['w']<.1]
    print(f"{c['seed']} {c['w']:.0f} km|{peak:.0f}|{mpu:.0f}|{len(R)}|{len(R)-len(L)}|{len(L)}|{len(BL)}|{med([r['D'] for r in R]):.2f}|{max(r['D'] for r in R):.1f}|{med([r['today'] for r in L]):.2f}|{sum(r['today']>.5 for r in L)}|{med([r['prop'] for r in L]):.2f}|{sum(r['prop']>.25 for r in L)}|{sum(r['today']*r['drawn']>20 for r in L)}/{sum(r['prop']*r['real']>20 for r in L)}|{med([r['drawn']/r['real'] for r in R]):.2f}|{med([r['rel'] for r in QL]):.0f}|{med([r['imp']/(r['today']*r['drawn']) for r in L]):.2f}")
    TOT+=[dict(r,g=c['w']) for r in L]
def summ(n,S):
    if not S: print(n,'none'); return
    print(f"{n}: n={len(S)} kept today med {med([r['today'] for r in S]):.2f} share>0.5 {sum(r['today']>.5 for r in S)/len(S):.2f} | proposal med {med([r['prop'] for r in S]):.2f} share>0.25 {sum(r['prop']>.25 for r in S)/len(S):.2f} share<0.05 {sum(r['prop']<.05 for r in S)/len(S):.2f} | left m today {med([r['today']*r['drawn'] for r in S]):.0f} proposal, engine depth {med([r['prop']*r['drawn'] for r in S]):.0f}, cited depth {med([r['prop']*r['real'] for r in S]):.0f}")
print(); S8=[r for r in TOT if r['g']==800]
for n,S in (("800 km worlds",S8),("wide worlds",[r for r in TOT if r['g']>800])):
    summ(n+" belt>=0.5",[r for r in S if r['w']>=.5]); summ(n+" quiet<0.1",[r for r in S if r['w']<.1])
    for lo,hi in ((0,2),(2,5),(5,20),(20,60),(60,1e9)): summ(f"  {n} quiet D {lo}-{hi}",[r for r in S if r['w']<.1 and lo<=r['D']<hi])

print("\nquiet-ground rate sensitivity, land craters with belt weight < 0.1, all worlds")
S=[r for r in TOT if r['w']<.1]
for q in (1,2,4,8,20): 
    k=[F*math.exp(-q*r['t']/r['real']) for r in S]; print(q,"m/Myr: median kept",round(med(k),2),"share >0.25",round(sum(x>.25 for x in k)/len(k),2),"share <0.05",round(sum(x<.05 for x in k)/len(k),2))
    
print("land craters",len(TOT),"belt>=.5",sum(r['w']>=.5 for r in TOT),"between",sum(.1<=r['w']<.5 for r in TOT),"quiet",len(S),"| younger than 1 Myr",sum(r['t']<1 for r in TOT),"younger than 5",sum(r['t']<5 for r in TOT))
print("\nmeasured in the finished map (field without craters minus field with, at the crater's centre), metres; land craters")
for n,Z in (("800 km quiet",[r for r in TOT if r['g']==800 and r['w']<.1]),("800 km belt",[r for r in TOT if r['g']==800 and r['w']>=.5]),("3200 km quiet",[r for r in TOT if r['g']==3200 and r['w']<.1]),("40075 km quiet",[r for r in TOT if r['g']>40000 and r['w']<.1])):
    print(n,"n",len(Z),"today's imprint median",round(med([r['imp'] for r in Z])),"| cited fresh depth median",round(med([r['real'] for r in Z])),"| proposal at cited depth median",round(med([r['prop']*r['real'] for r in Z])),"| imprint deeper than a FRESH real crater:",sum(r['imp']>r['real'] for r in Z))

"""Plain arithmetic for the C-6a crater calibration sheet. No engine code is re-implemented except the closed form
tau = ln2 (T/100)(1/D)^2, which is checked against the real `crater_degradation_tau` output (engine_rows.csv in this folder).
Every observation is sourced in CRATER_CALIBRATION_SHEET.md section 2."""
import math
# name, D km, age Myr, depth now m (rim to visible floor, lake water counts as open bowl), original depth m, basis of original
C=[("Yilan",1.85,.0493,150,260,"now+fill"),("Meteor Crater",1.2,.0611,180,210,"published"),("Wolfe Creek",.892,.120,50,178,"published"),
("Tswaing",1.13,.220,119,209,"now+fill"),("Lonar",1.88,.570,150,237.5,"published"),("Zhamanshin",14.4,.87,182,348,"now+fill"),
("Bosumtwi",10.5,1.07,358,598,"now+fill"),("Pingualuit",3.44,1.4,409,457,"published"),("Tenoumer",1.9,1.57,110,360,"now+fill"),
("El'gygytgyn",18,3.58,350,665,"now+fill"),("Roter Kamm",2.5,4.5,130,470,"now+fill"),("Ries",24,14.8,150,480,"now+fill"),
("Popigai",100,35.7,334,740,"published"),("Goat Paddock",5,50,125,325,"now+fill"),("Deep Bay",13,99,320,610,"published"),
("Brent",3.8,396,60,700,"published")]
HOLD={C[i][0] for i in (1,5,9,13)}  # every fourth in age order, starting at the second
def H(D): return 0.14*D**1.02*1000 if D<=3.2 else 0.149*D**0.40*1000   # m; simple: Pike 1980 via Grieve 1987; complex: through Garvin & Schnetzler 1992's two model depths
def today(D,T): return math.exp(-math.log(2)*(T/100)/D**2)
ln2=math.log(2)
M={
 "today, world age 100 Myr": lambda D,t,p: today(D,100),
 "today's rate, own age":    lambda D,t,p: today(D,t),
 "constant":                 lambda D,t,p: p[0],
 "diffusion D^2, rate refit":lambda D,t,p: math.exp(-p[0]*t/D**2),
 "settling only":            lambda D,t,p: p[0]+(1-p[0])*math.exp(-t/p[1]),
 "settling x erosion 4 m/Myr":lambda D,t,p: (p[0]+(1-p[0])*math.exp(-t/p[1]))*math.exp(-4*t/H(D)),
 "settling x erosion, rate refit":lambda D,t,p: (p[0]+(1-p[0])*math.exp(-t/p[1]))*math.exp(-p[2]*t/H(D)),
}
lin=lambda a,b,n:[a+(b-a)*i/(n-1) for i in range(n)]
lg=lambda a,b,n:[a*(b/a)**(i/(n-1)) for i in range(n)]
G={"constant":[(x,) for x in lin(.05,1,96)],"diffusion D^2, rate refit":[(x,) for x in lg(1e-5,1e2,400)],
 "settling only":[(a,b) for a in lin(.05,1,96) for b in lg(.005,5,61)],
 "settling x erosion 4 m/Myr":[(a,b) for a in lin(.05,1,96) for b in lg(.005,5,61)],
 "settling x erosion, rate refit":[(a,b,c) for a in lin(.2,1,81) for b in lg(.005,5,31) for c in [0]+lg(.05,50,61)]}
kept=lambda c:c[3]/c[4]
def sse(f,p,S): return sum((f(c[1],c[2],p)-kept(c))**2 for c in S)
def best(n,S): return min(G.get(n,[()]),key=lambda p:sse(M[n],p,S))
fitS=[c for c in C if c[0] not in HOLD]; holdS=[c for c in C if c[0] in HOLD]
rms=lambda f,p,S: math.sqrt(sse(f,p,S)/len(S))
print("model | params | RMS fit(12) | RMS held-out(4) | RMS leave-one-out(16)")
for n,f in M.items():
    p=best(n,fitS)
    loo=math.sqrt(sum((f(c[1],c[2],best(n,[x for x in C if x is not c]))-kept(c))**2 for c in C)/len(C)) if n!="settling x erosion, rate refit" else float('nan')
    print(f"{n} | {tuple(round(x,4) for x in p)} | {rms(f,p,fitS):.3f} | {rms(f,p,holdS):.3f} | {loo:.3f}")
n="settling x erosion 4 m/Myr"; f=M[n]
# range allowed: parameter box where SSE < min*(1+1/(N-2)) (about one sigma)
p=best(n,fitS); s0=sse(f,p,fitS); ok=[q for q in G[n] if sse(f,q,fitS)<=s0*(1+1/(len(fitS)-2))]
print("1-sigma ranges f",min(q[0] for q in ok),max(q[0] for q in ok),"tau",min(q[1] for q in ok),max(q[1] for q in ok))
for r in (1,2,4,8,20,78):
    g=lambda D,t,p,r=r:(p[0]+(1-p[0])*math.exp(-t/p[1]))*math.exp(-r*t/H(D))
    q=min(G[n],key=lambda p:sse(g,p,fitS)); print("rate",r,"best",tuple(round(x,3) for x in q),"fit",round(rms(g,q,fitS),3),"held",round(rms(g,q,holdS),3))
P=(0.52,0.02)  # the fit's own best values, chosen on the 12 fit craters only
print("chosen",P,"fit",round(rms(f,P,fitS),3),"held",round(rms(f,P,holdS),3))
print("name|D|t|H law|orig|now|kept obs|today world|today own|proposal|resid prop|set")
for c in C:
    k=kept(c); a=today(c[1],100); b=today(c[1],c[2]); q=f(c[1],c[2],P)
    print(f"{c[0]}|{c[1]}|{c[2]}|{H(c[1]):.0f}|{c[4]}|{c[3]}|{k:.2f}|{a:.2f}|{b:.3f}|{q:.2f}|{q-k:+.2f}|{'HELD' if c[0] in HOLD else 'fit'}")

print("\n# sensitivity: every original depth from the cited size law instead (published/fill evidence ignored)")
for sc in (1.0,1.25):
    alt=[(c[0],c[1],c[2],min(c[3],H(c[1])*sc),H(c[1])*sc,"law") for c in C]
    A=[c for c in alt if c[0] not in HOLD]; B=[c for c in alt if c[0] in HOLD]
    p=min(G[n],key=lambda p:sse(f,p,A)); print("law x",sc,"best",tuple(round(x,3) for x in p),"fit",round(rms(f,p,A),3),"held",round(rms(f,p,B),3),"today",round(rms(M["today, world age 100 Myr"],(),alt),3),"capped at 1:",[c[0] for c in alt if c[3]==c[4]])
print("\n# contested ages: Lonar 0.0375 Myr, Tenoumer 0.021 Myr, Meteor 0.0497 Myr, Roter Kamm 3.7 Myr, Brent 453 Myr")
sw={"Lonar":.0375,"Tenoumer":.021,"Meteor Crater":.0497,"Roter Kamm":3.7,"Brent":453}
alt=[(c[0],c[1],sw.get(c[0],c[2]),*c[3:]) for c in C]; A=[c for c in alt if c[0] not in HOLD]; B=[c for c in alt if c[0] in HOLD]
p=min(G[n],key=lambda p:sse(f,p,A)); print("best",tuple(round(x,3) for x in p),"fit",round(rms(f,p,A),3),"held",round(rms(f,p,B),3))
print("\n# old craters never used in the fit: eroded depth measured (Degeai and Peulvast 2006), predicted share kept")
for nm,D,t,E,sd in (("Clearwater East",16,287,240,240),("Rochechouart",20,206.9,710,380),("Manicouagan",90,214,1710,600),("Charlevoix",56,357,1300,490)):
    print(nm,"H",round(H(D)),"measured rate",round(E/t,1),"m/Myr | rule at 4 m/Myr removes",round(4*t),"m, kept",round(f(D,t,P),2),"| with its own measured erosion kept",round(P[0]*math.exp(-E/H(D)),2),"| today",round(today(D,100),4))
print("\n# rims: exp(-0.30 t) times exp(-4 t/H); observed = rim now over original rim")
for nm,D,t,now,orig in (("Meteor Crater",1.2,.0611,45,48),("Tswaing",1.13,.22,60,45.2),("Lonar",1.88,.57,20,40),("Zhamanshin",14.4,.87,30.3,360),("Bosumtwi",10.5,1.07,190,263),("Pingualuit",3.44,1.4,120,137.6)):
    r=math.exp(-.3*t)*math.exp(-4*t/H(D)); e=math.exp(-math.log(2)/D**2/.04); print(f"{nm}|{D}|{t}|{now}|{orig}|obs {min(9,now/orig):.2f}|today {e:.2g}|rule {r:.2f}")
print("\n# the rule by size, age, setting: share of bowl kept (rim kept)")
for r in (4,38,367):
    for D in (1.2,5,20,60): print(r,"m/Myr",D,"km",[f"{(P[0]+(1-P[0])*math.exp(-t/P[1]))*math.exp(-r*t/H(D)):.2f}({math.exp(-.3*t-r*t/H(D)):.2f})" for t in (.01,.1,1,10,50,100)])

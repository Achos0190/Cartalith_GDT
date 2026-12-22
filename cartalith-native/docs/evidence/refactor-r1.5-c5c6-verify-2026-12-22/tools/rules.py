"""Recomputes the two rules from the READMEs' tables and the sheets (own code, no engine line read) and compares with v_rules' output."""
import math,sys
L=[l.strip().split('|') for l in open(sys.argv[1],encoding='utf-8')]
ln=math.log
def H(d):
    # Pike 1980 in Grieve 1987: 0.14 D^1.02 km; Garvin & Schnetzler line 0.149 D^0.40 km from 4 km; straight on log axes between
    if d<=2: return 140*d**1.02
    if d>=4: return 149*d**.4
    y0,y1=ln(140*2**1.02),ln(149*4**.4); return math.exp(y0+(y1-y0)*(ln(d)-ln(2))/(ln(4)-ln(2)))
def crater(d,t,b,s):
    f=4**(2*s-1); worn=180**(b*b)*f*t/H(d)
    return (.59+.41*math.exp(-t/.02))*math.exp(-worn), math.exp(-.13*f*t)*math.exp(-worn), math.exp(-worn/4)
TAU={'cinder':(1.35e6,2e5,2e5),'strato':(8e6,6e4,5e4),'caldera':(8e6,1.1e6,5e4),'shield':(8e6,1.1e6,3e5),'dome':(3e6,2e5,None),'maar':(4e4,4e4,None),'super':(8e6,1.1e6,5e4)}
def volc(k,y):
    o=max(0,y-1e4); h,c,g=TAU[k]
    return math.exp(-o/h),math.exp(-o/c),0 if g is None else 1.64*(1-math.exp(-o/g))
n=0;worst=0
for r in L:
    r=[x for x in r]
    if r[0].endswith('H') and len(r)==3: got=[float(r[2])]; want=[H(float(r[1]))]
    elif r[0]=='C': got=list(map(float,r[5:8])); want=crater(*map(float,r[1:5]))
    elif r[0]=='V': got=list(map(float,r[3:6])); want=volc(r[1],float(r[2]))
    else: continue
    for a,b in zip(got,want):
        n+=1; e=abs(a-b)/max(1e-12,abs(b),1e-6); worst=max(worst,e)
        if e>1e-9: print('DIFF',r,want)
print(n,'values, worst relative difference',worst)
for l in L:
    if l[0]=='UNKNOWN': print(l)
print('volcano values at 0.1/0.5/3 Myr:')
for k in TAU: print(k,[tuple(round(v,2) for v in volc(k,y)) for y in (1e5,5e5,3e6)])
print('under 10 000 y:',{k:volc(k,9999) for k in TAU})
print('bar 2 (b), share of quiet craters over a half, own integration, by map width:')
import random
random.seed(1)
for w in (800,1600,3200,40075):
    lo=max(1,2*w/2048); N=200000; c=0
    for _ in range(N):
        u=random.random(); d=(lo**-2-u*(lo**-2-400**-2))**-.5; t=100*random.random()
        c+=crater(d,t,0,.5)[0]>.5
    print(w,round(c/N,3))
for w in (800,3200):
    lo=max(1,2*w/2048); N=200000;c=0
    for _ in range(N):
        u=random.random(); d=(lo**-2-u*(lo**-2-400**-2))**-.5; c+=crater(d,100*random.random(),.9,.5)[0]>.25
    print('belt .9',w,round(c/N,3))
print('least at 1 km, weight 0.1, 100 Myr',crater(1,100,.1,.5)[0])

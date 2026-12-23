import struct
from decimal import Decimal as D,getcontext
getcontext().prec=60
f=lambda h:struct.unpack('>d',bytes.fromhex(h))[0]; import math
w={'t':0,'p':0}; k={'t':0,'p':0}
for l in open('C:/cw/fxv/some.txt'):
    a,x,g=l.split(); x,g=f(x),f(g)
    if x==0 or g==0 or abs(g)<2.3e-308: continue
    if a=='t':
        if abs(x)<1e-12: continue
        e=(D(2)*D(x)).exp(); t=(e-1)/(e+1)
    else: t=D(2)**D(x)
    u=abs((D(g)-t)/D(math.ulp(g))); w[a]=max(w[a],u); k[a]+=1
print({a:(k[a],float(w[a])) for a in w},'(checked against 60 digits; the largest error in units of the last place)')

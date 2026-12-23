"""Raster (what the app draws at first) against level 3 and 4 tiles of the whole map: colour by class, the coast edge by distance, the grain."""
import numpy as np, sys
from PIL import Image
from scipy import ndimage as nd
def lab(p):
    a=np.asarray(p.convert("RGB")).astype(float)/255; a=np.where(a<=.04045,a/12.92,((a+.055)/1.055)**2.4)
    M=np.array([[.4124,.3576,.1805],[.2126,.7152,.0722],[.0193,.1192,.9505]]); x=a@M.T/np.array([.9505,1,1.089]); f=np.where(x>.008856,np.cbrt(x),7.787*x+16/116)
    return np.stack([116*f[...,1]-16,500*(f[...,0]-f[...,1]),200*(f[...,1]-f[...,2])],-1)
D="C:/cw/lkv/rt/"
for t in ("P","R32","R8","R15"):
    r=Image.open(D+t+"_NaturalVibrant_raster.png"); w3=Image.open(D+t+"_NaturalVibrant_whole3.png"); w4=Image.open(D+t+"_NaturalVibrant_whole4.png"); e=Image.open(D+t+"_NaturalVibrant_export.png")
    W,H=r.size; R=lab(r); m=(e.size[0]-W)//2
    pic={"tiles x3":w3.resize((W,H),Image.BOX) if w3.size!=(W,H) else w3,"tiles x4":w4.resize((W,H),Image.BOX),"export":e.crop((m,(e.size[1]-H)//2,m+W,(e.size[1]-H)//2+H))}
    c=np.fromfile(f"C:/cw/lkv/rt/{t}_h.f32",np.float32).reshape(H,W) if 0 else None
    # sea mask from the raster's own blue: use the heights dumped at every cell
    h=np.load(f"{D}{t}_h.npy"); sea=h<0; ds=nd.distance_transform_edt(sea); dl=nd.distance_transform_edt(~sea)
    print("=====",t,r.size,w3.size,w4.size,e.size)
    for n,p in pic.items():
        T=lab(p); d=T-R; g=lambda q: (q[...,0]-nd.gaussian_filter(q[...,0],2))
        row=[]
        for nm,k in (("land",dl>6),("shelf 0-200 m",(ds>40)&(h>-200)),("slope",(ds>12)&(h<-200)&(h>-3000)),("deep",(ds>12)&(h<-3000)),("coast 1-3",(ds>0)&(ds<=3)),("coast 4-8",(ds>3)&(ds<=8)),("coast 9-18",(ds>8)&(ds<=18)),("coast 19-36",(ds>18)&(ds<=36))):
            if k.sum()<200: continue
            row.append(f"{nm}: dL {d[...,0][k].mean():+.1f} dab {np.hypot(d[...,1][k].mean(),d[...,2][k].mean()):.1f} grain {g(R)[k].std():.2f}>{g(T)[k].std():.2f}")
        print(n,"|"," | ".join(row))

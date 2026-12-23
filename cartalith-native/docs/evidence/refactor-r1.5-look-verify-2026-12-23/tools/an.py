import numpy as np, glob, re, sys, os
from PIL import Image
from scipy import ndimage as nd
sys.path.insert(0,"C:/cw/lkv")
def lab(p):
    a=np.asarray(p.convert("RGB")).astype(float)/255; a=np.where(a<=.04045,a/12.92,((a+.055)/1.055)**2.4)
    M=np.array([[.4124,.3576,.1805],[.2126,.7152,.0722],[.0193,.1192,.9505]]); x=a@M.T/np.array([.9505,1,1.089]); f=np.where(x>.008856,np.cbrt(x),7.787*x+16/116)
    return np.stack([116*f[...,1]-16,500*(f[...,0]-f[...,1]),200*(f[...,1]-f[...,2])],-1)
fine=lambda L:float(np.sqrt(((L-nd.gaussian_filter(L,3))**2).mean()))
def calm():
    for gw in (512,1024,2048,4096):
        for v in ("plain","relief"):
            r=[]
            for s in (2,4,8,16,32,64):
                a=[lab(Image.open(f"C:/cw/lkv/calm{n}/g{gw}_NaturalVibrant_{v}_x{s}.0.png"))[...,0] for n in (0,4)]
                r.append(f"x{s} {fine(a[0]):.1f}>{fine(a[1]):.1f}")
            print(gw,v," | ".join(r))
if __name__=="__main__": globals()[sys.argv[1]]()

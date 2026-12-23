import numpy as np, re
from PIL import Image
import an
from scipy import ndimage as nd
for t in ("base","sea30","sea55","peak3000","peak12000","impwide","impshelf","planet","basin","small"):
    c=np.fromfile(f"C:/cw/lkv/sea/{t}_cells.f32",np.float32).reshape(-1,2); im=Image.open(f"C:/cw/lkv/sea/{t}_NaturalVibrant_raster.png"); W,H=im.size; L=an.lab(im); e=c[:,0].reshape(-1,W//4); T=c[:,1].reshape(e.shape)
    l=L[::4,::4][:e.shape[0],:e.shape[1]]; sea=e<0; ds=nd.distance_transform_edt(np.pad(sea,1,constant_values=True))[1:-1,1:-1]*4
    r=[]
    for a,b in ((0,50),(50,200),(200,1000),(1000,3000),(3000,6000),(6000,99999)):
        k=(e<-a)&(e>=-b)&(ds>40 if b>200 else ds>44)&(T>0)&(T<22)
        w=(e<-a)&(e>=-b)&(ds>40)&(T>=26); f=(e<-a)&(e>=-b)&(ds>40)&(T<0)
        r.append(f"{a}-{b if b<9e4 else ''}m L {l[...,0][k].mean():.0f} ({k.sum()}) warm {l[...,0][w].mean() if w.sum()>20 else float('nan'):.0f}" if k.sum()>20 else f"{a}-{b if b<9e4 else ''} -")
    print(t,"sea",round(sea.mean(),2),"deepest",round(float(e.min())),"|"," | ".join(r))

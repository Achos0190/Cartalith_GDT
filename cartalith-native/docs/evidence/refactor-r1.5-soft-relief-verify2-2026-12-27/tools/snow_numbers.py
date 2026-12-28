import sys, re, glob
import numpy as np
from PIL import Image
F='C:/cw/e2v/fr'
def load(p): return np.asarray(Image.open(p).convert('RGB')).astype(int)
def L(a):
    v=a/255; v=np.where(v<=.04045,v/12.92,((v+.055)/1.055)**2.4); Y=v@[.2126,.7152,.0722]
    return np.where(Y>.008856,116*np.cbrt(np.maximum(Y,0))-16,903.3*Y)
def det(q,n=8):
    H,W=q.shape; b=q[:H//n*n,:W//n*n].reshape(H//n,n,W//n,n).std((1,3)); return float(np.median(b))
meta={}
for l in open('C:/cw/e2v/m1.log'):
    m=re.match(r'P\|(.+?)\.png\|level (\d+)\|ppc ([\d.]+)\|mid ([\d.]+) ([\d.]+)\|xs \[(.*?)\]\|ys \[(.*?)\]',l.strip())
    if m: meta[m[1]]=(int(m[2]),float(m[3]),[int(x) for x in m[6].split(',')],[int(x) for x in m[7].split(',')])
for w in ('w1','w2','s17'):
    for s in ('nat','sat'):
        for z in (1,4,16,64):
            A={a:load(f'{F}/{w}_{s}_{a}_z{z}.png') for a in ('before','D','mend')}
            nw=[100*float((A[a].min(2)>=250).mean()) for a in A]
            dt=[det(L(A[a])) for a in A]
            d=np.abs(A['mend']-A['D']).max(2); ch=d>0
            brighter=int(((A['mend']-A['D']).max(2)>0).sum())
            Ld=L(A['D']); C=A['D'].max(2)-A['D'].min(2)
            notsnow=ch&~((Ld>68)&(C<50))
            # step across the edge of the changed region (the gate edge): max delta on changed pixels that touch an unchanged one
            u=~ch; near=np.zeros_like(ch); near[1:]|=u[:-1]; near[:-1]|=u[1:]; near[:,1:]|=u[:,:-1]; near[:,:-1]|=u[:,1:]
            e=d[ch&near]
            # tile borders: |step| of the difference field across a border column/row against all columns/rows
            f=(A['D']-A['mend']).mean(2); meta_=meta.get(f'{w}_{s}_mend_z{z}')
            _,ppc,xs,ys=meta_
            gx=np.abs(np.diff(f,axis=1)).mean(0); gy=np.abs(np.diff(f,axis=0)).mean(1)
            bx=[x-1 for x in xs if 0<x<f.shape[1]]; by=[y-1 for y in ys if 0<y<f.shape[0]]
            def rat(g,b):
                if not b: return (np.nan,np.nan)
                r=[g[i]/max(np.median(g[max(i-8,0):i+9]),1e-3) for i in b if g[max(i-8,0):i+9].mean()>0.05]
                return (float(np.median(r)),float(max(r))) if r else (np.nan,np.nan)
            print(f'{w} {s} z{z:2d} lvl{meta_[0]} nearwhite% {nw[0]:5.1f} {nw[1]:5.1f} {nw[2]:5.1f} | detail {dt[0]:5.2f} {dt[1]:5.2f} {dt[2]:5.2f} | moved {100*ch.mean():5.1f}% max {int(d.max()):2d} brighter {brighter} nonsnow {int(notsnow.sum())} max {int(d[notsnow].max()) if notsnow.any() else 0} | rim delta p50 {np.median(e) if e.size else 0:.0f} p99 {np.percentile(e,99) if e.size else 0:.0f} max {e.max() if e.size else 0} | border step ratio x {rat(gx,bx)[0]:.2f}/{rat(gx,bx)[1]:.2f} y {rat(gy,by)[0]:.2f}/{rat(gy,by)[1]:.2f}')
        for a in ('raster','export'):
            D=load(f'{F}/{w}_{s}_D_{a}.png'); M=load(f'{F}/{w}_{s}_mend_{a}.png')
            d=np.abs(M-D).max(2); ch=d>0; Ld=L(D); C=D.max(2)-D.min(2); ns=ch&~((Ld>68)&(C<50))
            u=~ch; near=np.zeros_like(ch); near[1:]|=u[:-1]; near[:-1]|=u[1:]; near[:,1:]|=u[:,:-1]; near[:,:-1]|=u[:,1:]; e=d[ch&near]
            print(f'{w} {s} {a:6} {D.shape[1]}x{D.shape[0]} moved {int(ch.sum())} px ({100*ch.mean():.2f}%) max {int(d.max())} brighter {int(((M-D).max(2)>0).sum())} nonsnow {int(ns.sum())} max {int(d[ns].max()) if ns.any() else 0} rim p99 {np.percentile(e,99) if e.size else 0:.0f}')

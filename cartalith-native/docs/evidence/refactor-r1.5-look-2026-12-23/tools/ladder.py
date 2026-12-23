"""ladder.py <dir> <arm> <tags> : per world, plain (p) and relief (r) and zoom step: fine = RMS of L* minus its 3 px mean over land; mid = RMS of
the 3..12 px band; even = 10th percentile over median of the 32 px blocks' fine contrast; bind = its correlation with the grid's own relief."""
import sys,json,os,numpy as np
from scipy import ndimage as ndi
sys.path.insert(0,'C:/cw/exitc/cartalith-native/docs/evidence/world-look-study-2026-12-23/tools'); import wl_lib as W
V=json.load(open('C:/cw/look_run/views.json')); G='C:/cw/look_run/grids/'
D,arm,tags=sys.argv[1:4]; V2=json.load(open('C:/cw/look_run/views2.json')); KS=sys.argv[4] if len(sys.argv)>4 else 'pr'
for t in tags.split(','):
    z=W.grid(G+t+'_height.f32'); wat=W.grid(G+t+'_water.f32'); gh=V[t]['gh']
    for k in KS:
        P=V[t].get(k) or V2.get(t,{}).get(k)
        if not P: continue
        row=[]
        for s in (1,2,4,8,16,32,64):
            f=f'{D}/{t}_{"x1" if s==1 else k+str(s)}_{arm}.png'
            if not os.path.exists(f): continue
            L=W.lab(W.load(f))[...,0]; h,w=L.shape; ppc=s*.375; half=np.array([w,h])/ppc/2; mid=np.clip((1024,gh/2) if s==1 else P,half,np.maximum(np.array([2048,gh])-half,half))
            land=ndi.binary_erosion(W.window(wat,mid,ppc,(w,h),order=0)==0,iterations=3)
            if land.mean()<.1: continue
            d=L-W.smooth(L,land,3.0); m=W.smooth(L,land,3.0)-W.smooth(L,land,12.0); zz=W.window(z,mid,ppc,(w,h))
            bf=W.blocks(d,32,land,lambda a:np.sqrt(np.mean(a**2))); br=W.blocks(zz,32,land,np.std); q=bf[np.isfinite(bf)]
            row.append(f'x{s}: glass {100*(q<0.5).mean():.0f}% {np.sqrt((d[land]**2).mean()):5.2f}/{np.sqrt((m[land]**2).mean()):4.2f} e{np.percentile(q,10)/np.median(q):.2f} b{W.corr(bf,br):5.2f}')
        print(t,{'p':'plain ','r':'relief','d':'desert','g':'grass ','f':'forest','t':'tundra'}[k],' | '.join(row))

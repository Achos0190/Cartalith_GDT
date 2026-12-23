"""edge.py <dir> <tags>: the pale edge with and without, per view: lightness of the water by distance from land in picture pixels, and the land's change."""
import sys,json,os,numpy as np
sys.path.insert(0,'C:/cw/exitc/cartalith-native/docs/evidence/world-look-study-2026-12-23/tools'); import wl_lib as W
from scipy import ndimage as ndi
V=json.load(open('C:/cw/look_run/views.json')); D=sys.argv[1]
for t in sys.argv[2].split(','):
    v=V[t]; wat=W.grid(f'C:/cw/look_run/grids/{t}_water.f32')
    for n in ['x1']+[f'{k}{z}' for z in (2,4,8,16,64) for k in ('cs','ct')]:
        P=[f'{D}/{t}_{n}_{a}.png' for a in ('nv','noedge')]
        if not all(map(os.path.exists,P)): continue
        a,b=[W.lab(W.load(p))[...,0] for p in P]; h,w=a.shape; z=int(n.lstrip('xcst')); ppc=z*.375; half=np.array([w,h])/ppc/2; mid=np.clip((1024,v['gh']/2) if n=='x1' else v[n[:2]],half,np.maximum(np.array([2048,v['gh']])-half,half))
        g=W.window(wat,mid,ppc,(w,h),0); d=ndi.distance_transform_edt(g!=0); sea=(g==1)
        if n=='x1': d=np.where(sea,d,0)
        r=[(0,2),(2,5),(5,10),(10,18),(18,30),(30,60)]; row=[]
        for lo,hi in r:
            m=sea&(d>lo)&(d<=hi); row.append(f'{np.median(b[m]):4.0f}>{np.median(a[m]):3.0f}' if m.sum()>50 else '   -   ')
        land=ndi.binary_erosion(g==0,iterations=max(4,int(2*ppc))); lake=ndi.binary_erosion(g==2,iterations=max(2,int(ppc)))
        print(f'{t} {n:5s}',' '.join(f'{x[0]}-{x[1]}px {y}' for x,y in zip(r,row)),'| land moved',round(float(abs(a-b)[land].max()),1) if land.any() else '-','lake',round(float(abs(a-b)[lake].max()),1) if lake.any() else '-')

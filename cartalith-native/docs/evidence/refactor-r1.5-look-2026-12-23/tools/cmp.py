"""cmp.py <dirA> <dirB> [arm...]: per picture the share of pixels that differ and the largest step; land and sea apart (world's own water grid)."""
import sys,os,json,numpy as np
from PIL import Image
sys.path.insert(0,'C:/cw/exitc/cartalith-native/docs/evidence/world-look-study-2026-12-23/tools'); import wl_lib as W
V=json.load(open('C:/cw/look_run/views.json')); A,B=sys.argv[1:3]; G='C:/cw/look_run/grids/'; c={}
for f in sorted(os.listdir(A)):
    if not f.endswith('.png') or not os.path.exists(B+'/'+f): continue
    t,v,arm=f[:-4].split('_')
    if sys.argv[3:] and arm not in sys.argv[3:]: continue
    a,b=[np.asarray(Image.open(d+'/'+f).convert('RGB')).astype(int) for d in (A,B)]; h,w=a.shape[:2]; d=abs(a-b).max(-1)
    z=int(v.lstrip('xprcstdgf')); mid=(1024,V[t]['gh']/2) if v=='x1' else V[t][v.rstrip('0123456789')]; ppc=z*768/2048
    half=np.array([w,h])/ppc/2; mid=np.clip(mid,half,np.maximum(np.array([2048,V[t]['gh']])-half,half))
    if t not in c: c[t]=W.grid(G+t+'_water.f32')
    wat=W.window(c[t],mid,ppc,(w,h),order=0)
    from scipy import ndimage as ndi
    land=ndi.binary_erosion(wat==0,iterations=max(4,int(2*ppc))); sea=wat==1
    s=lambda m:f'{100*(d[m]>0).mean():6.2f}% max {d[m].max():3d}' if m.any() else '      -      '
    print(f'{t} {v:5s} {arm:6s} all {s(d>=0)} | land {s(land)} | sea {s(sea)}')

"""sea.py <dir> <arm> <tags>: deep sea (over 3 000 m) lightness by latitude band (10 % to 90 % of the 16 row bands' medians) and lakes' lightness."""
import sys,json,numpy as np
sys.path.insert(0,'C:/cw/exitc/cartalith-native/docs/evidence/world-look-study-2026-12-23/tools'); import wl_lib as W
from scipy import ndimage as ndi
V=json.load(open('views.json')); D,arm,tags=sys.argv[1:4]
for t in tags.split(','):
    v=V[t]; L=W.lab(W.load(f'{D}/{t}_x1_{arm}.png'))[...,0]; h,w=L.shape; mid=(1024,v['gh']/2); z=W.window(W.grid(f'grids/{t}_height.f32'),mid,.375,(w,h)); wat=W.window(W.grid(f'grids/{t}_water.f32'),mid,.375,(w,h),0); T=W.window(W.grid(f'grids/{t}_temp.f32'),mid,.375,(w,h))
    d=(v['sl']-z)*v['k']; deep=(wat==1)&(d>3000)&(T>-1); m=[np.median(L[a:a+h//16][deep[a:a+h//16]]) for a in range(0,h-h//16+1,h//16) if deep[a:a+h//16].sum()>150]
    lk=ndi.binary_erosion(wat==2,iterations=1)&(T>-1)
    print(t,'deep sea by latitude: min..max of the bands',(round(float(min(m)),1),round(float(max(m)),1)) if m else '-','| lakes L p1/50',np.percentile(L[lk],[1,50]).round(1) if lk.sum()>30 else '-', int(lk.sum()))

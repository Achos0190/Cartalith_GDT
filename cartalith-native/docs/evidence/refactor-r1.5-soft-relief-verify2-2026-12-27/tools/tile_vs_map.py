import re
import numpy as np
from PIL import Image
def load(p): return Image.open(p).convert('RGB')
meta={}
for l in open('C:/cw/e2v/m1.log'):
    m=re.match(r'P\|(.+?)\.png\|level (\d+)\|ppc ([\d.]+)\|mid ([\d.]+) ([\d.]+)\|',l.strip())
    if m: meta[m[1]]=(float(m[3]),float(m[4]),float(m[5]))
for w in ('w1','w2','s17'):
    for z in (1,4,16):
        r={}
        for a in ('D','mend'):
            t=np.asarray(load(f'fr/{w}_nat_{a}_z{z}.png')).astype(float)
            ppc,mx,my=meta[f'{w}_nat_{a}_z{z}']; R=load(f'fr/{w}_nat_{a}_raster.png'); W,H=t.shape[1],t.shape[0]
            k=R.width/1024.0
            box=((mx-W/ppc/2)*k,(my-H/ppc/2)*k,(mx+W/ppc/2)*k,(my+H/ppc/2)*k)
            m=np.asarray(R.resize((W,H),Image.BILINEAR,box=box)).astype(float)
            r[a]=(t,m)
        mask=(np.abs(r['D'][0]-r['mend'][0]).max(2)>6)
        if mask.sum()<200: print(w,z,'too few snow px'); continue
        for a in ('D','mend'):
            t,m=r[a]
            print(f'{w} z{z:2d} {a:4}: snow px the mend moves by >6: {int(mask.sum()):6d} | tile mean {t[mask].mean():6.1f} map mean {m[mask].mean():6.1f} tile-map {(t-m)[mask].mean():+5.1f} |tile-map| {np.abs(t-m)[mask].mean():5.1f}; other px |tile-map| {np.abs(t-m)[~mask].mean():5.1f}')

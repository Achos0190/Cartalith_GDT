import numpy as np
from PIL import Image
def load(p): return np.asarray(Image.open(p).convert('RGB')).astype(int)
def dil(m,r):
    o=m.copy()
    for _ in range(r):
        n=o.copy(); n[1:]|=o[:-1]; n[:-1]|=o[1:]; n[:,1:]|=o[:,:-1]; n[:,:-1]|=o[:,1:]; o=n
    return o
for w in ('w1','w2','s17'):
    for v in ('z4','z16','z64','raster','export'):
        D=load(f'fr/{w}_nat_D_{v}.png'); M=load(f'fr/{w}_nat_mend_{v}.png')
        D0=load(f'fr0/{w}_nat_D_{v}.png'); M0=load(f'fr0/{w}_nat_mend_{v}.png')
        snow=(np.abs(M0-D0).max(2)>0)          # pixels the curve itself moves (local contrast off)
        d=M-D; a=np.abs(d).max(2); spill=(a>0)&~snow
        far=spill&~dil(snow,2)
        br=d.max(2)
        print(f'{w} {v:6} curve moves {int(snow.sum()):7d}px | other pixels moved {int(spill.sum()):7d} ({100*spill.mean():.2f}%), >3 levels {int((spill&(a>3)).sum()):6d}, >8 {int((spill&(a>8)).sum()):5d}, max {int(a[spill].max()) if spill.any() else 0}; brightest gain +{int(br[spill].max()) if spill.any() else 0}; more than 2px from a curve pixel {int(far.sum())} max {int(a[far].max()) if far.any() else 0}')

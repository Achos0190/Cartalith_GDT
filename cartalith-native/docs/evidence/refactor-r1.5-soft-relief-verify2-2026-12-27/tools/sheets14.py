import numpy as np, glob, os
from PIL import Image
def load(p): return np.asarray(Image.open(p).convert('RGB')).astype(int)
for p in sorted(glob.glob('C:/cw/e2v/fn/*_D0.png')):
    n=os.path.basename(p)[:-7]; q=lambda a: load(f'C:/cw/e2v/fn/{n}_{a}.png')
    d=np.abs(q('D')-q('D0')).max(2); d0=np.abs(q('Dlc')-q('D0lc')).max(2); curve=d0>0; other=(d>0)&~curve
    print(f'{n:22} D vs D0: {100*(d>0).mean():6.2f}% (>3 {100*(d>3).mean():5.2f}%) max {int(d.max()):2d} | curve itself {100*curve.mean():6.2f}% | pixels outside it that move {100*other.mean():5.2f}% (>3 {int((other&(d>3)).sum())}) max {int(d[other].max()) if other.any() else 0}')

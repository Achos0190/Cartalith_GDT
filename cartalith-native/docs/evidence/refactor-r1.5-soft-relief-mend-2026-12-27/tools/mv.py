"""mv.py <dir> <a> <b>: for each frame pair: share moved, mean and max move over the moved, near white, 8 px spread, p95 step."""
import sys,glob,os,numpy as np
from PIL import Image
def L(a):
    v=a/255; v=np.where(v<=.04045,v/12.92,((v+.055)/1.055)**2.4); Y=v@[.2126,.7152,.0722]; return np.where(Y>.008856,116*np.cbrt(Y)-16,903.3*Y)
def st(a):
    q=L(a); H,W=q.shape; b=q[:H//8*8,:W//8*8].reshape(H//8,8,W//8,8).std((1,3)); return float(np.median(b)),100*float((a.min(2)>=250).mean()),100*float((a.reshape(-1,3).min(1)>=250).reshape(H,W)[:H//8*8,:W//8*8].reshape(H//8,8,W//8,8).all((1,3)).mean())
D,A,B=sys.argv[1:4]
for p in sorted(glob.glob(f'{D}/*_{A}.png')):
    a=np.asarray(Image.open(p).convert('RGB')).astype(float); b=np.asarray(Image.open(p[:-len(A)-4]+B+'.png').convert('RGB')).astype(float)
    d=np.abs(a-b).max(2); m=d>0; s,t=st(a),st(b)
    print(f"{os.path.basename(p)[:-len(A)-5]:22} moved {100*m.mean():6.2f}% (>3: {100*(d>3).mean():5.2f}%) mean {d[m].mean() if m.any() else 0:5.1f} max {d.max():4.0f} | white {s[1]:5.1f}->{t[1]:5.1f} blocks {s[2]:5.1f}->{t[2]:5.1f} | spread {s[0]:5.2f}->{t[0]:5.2f}")

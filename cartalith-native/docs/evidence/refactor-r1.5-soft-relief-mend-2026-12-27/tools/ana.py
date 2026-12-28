"""What a viewer sees at 4, 16 and 64 times: per frame, land only (heights above the sea).
lc8 = median spread of L* in 8 px blocks (the check's measure); csf = rms contrast of L* after the eye's own band pass (Mannos and Sakrison 1974, 40 px per degree: a 96 dpi screen at 60 cm);
b16,b32,b64 = median spread in bigger blocks; blank = share of 8 px blocks with a spread under 1 L*; white = share near white (all channels >= 250)."""
import sys,re,json,numpy as np
from PIL import Image
D=sys.argv[1]; logs=sys.argv[2]
cfg=json.load(open(sys.argv[3])); 
def L(p):
    a=np.asarray(Image.open(p).convert('RGB')).astype(float); v=a/255; v=np.where(v<=.04045,v/12.92,((v+.055)/1.055)**2.4); Y=v@[.2126,.7152,.0722]
    return np.where(Y>.008856,116*np.cbrt(Y)-16,903.3*Y),a.min(2)
f=None
def csf(q,m):
    global f
    H,W=q.shape; q=np.where(m,q,q[m].mean())
    if f is None or f.shape!=(H,W//2+1):
        fy=np.fft.fftfreq(H)[:,None]*40; fx=np.fft.rfftfreq(W)[None]*40; r=np.hypot(fy,fx); f=2.6*(.0192+.114*r)*np.exp(-(.114*r)**1.1); f[0,0]=0
    z=np.fft.irfft2(np.fft.rfft2(q)*f,s=(H,W)); return float(z[m].std())
def blk(q,m,n):
    H,W=q.shape; b=q[:H//n*n,:W//n*n].reshape(H//n,n,W//n,n).std((1,3)); k=m[:H//n*n,:W//n*n].reshape(H//n,n,W//n,n).mean((1,3))>.98
    return b[k] if k.sum()>8 else np.array([np.nan])
R={}; hg={}; gw={}
for l in open(logs,encoding='utf-8',errors='replace'):
    if l.startswith('W|'):
        p=l.split('|'); w,h=map(int,p[3].strip().split('x')); gw[p[1]]=w; hg[p[1]]=np.fromfile(f'{D}/{p[1]}_h4.f32','f4').reshape(h//4,w//4) 
    m=re.match(r'P\|(.+?)\.png\|level (\d+)\|mid ([\d.]+)\|([\d.]+)\|ppc ([\d.]+)',l)
    if not m: continue
    n=m.group(1); t,look,pl,z,arm=n.rsplit('_',4); mx,my,pc=map(float,m.group(3,4,5)); q,mn=L(f'{D}/{n}.png'); H,W=q.shape; h=hg[t]
    X=np.clip(((mx-W/pc/2)+(np.arange(W)+.5)/pc)/4,0,h.shape[1]-1); Y=np.clip(((my-H/pc/2)+(np.arange(H)+.5)/pc)/4,0,h.shape[0]-1)
    x0=X.astype(int); y0=Y.astype(int); x1=np.minimum(x0+1,h.shape[1]-1); y1=np.minimum(y0+1,h.shape[0]-1); fx=X-x0; fy=(Y-y0)[:,None]
    g=(h[y0][:,x0]*(1-fx)+h[y0][:,x1]*fx)*(1-fy)+(h[y1][:,x0]*(1-fx)+h[y1][:,x1]*fx)*fy; k=g>0
    if k.mean()<.2: continue
    b=blk(q,k,8); R[t,look,pl,int(z),arm]=dict(lc8=float(np.median(b)),csf=csf(q,k),b16=float(np.median(blk(q,k,16))),b32=float(np.median(blk(q,k,32))),b64=float(np.median(blk(q,k,64))),blank=float(100*(b<1).mean()),white=float(100*(mn[k]>=250).mean()),land=float(k.mean()))
json.dump([[*k,v] for k,v in R.items()],open(sys.argv[4],'w'))
arms=[a['name'] for a in cfg['arms']]; pls=sorted({k[2] for k in R})
for look in sorted({k[1] for k in R}):
    for pl in pls:
        for M in ('lc8','csf','b16','b32','b64','blank','white'):
            s=[]
            for arm in arms:
                ks=[k for k in {(a,b,c) for a,b,c,_,_ in R} if k[1]==look and k[2]==pl and all((*k,z,arm) in R for z in cfg['zooms'])]
                v=np.array([[R[(*k,z,arm)][M] for z in cfg['zooms']] for k in ks]); 
                if len(v)==0: continue
                s.append(f"{arm:>5} n{len(ks):2d} "+' '.join(f'{x:6.2f}' for x in np.nanmedian(v,0))+f"  16<4 {int((v[:,1]<v[:,0]).sum()):2d} ratio {np.nanmedian(v[:,1]/np.maximum(v[:,0],1e-9)):.2f}")
            print(f'{look} {pl} {M:5} | '+' | '.join(s))

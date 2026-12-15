"""For every 1-px-wide magenta line in a mode-6 frame (rows and columns), the mean |step| of the mode-5 factor across
the line (pixel before -> line pixel) against the mean |step| over the 6 neighbouring row/column pairs, over land."""
import sys
from PIL import Image
import numpy as np
f=np.asarray(Image.open(sys.argv[1]).convert('RGB')).astype(int); m=np.asarray(Image.open(sys.argv[2]).convert('RGB')).astype(int)
g=f[:,:,0]; land=~((f[:,:,2]>240)&(f[:,:,0]<20)); mag=(m[:,:,0]>240)&(m[:,:,1]<20)&(m[:,:,2]>240)
h,w=g.shape
def step_rows(y):  # |g[y+1]-g[y]| over columns where both rows land and neither is magenta-free issue
    ok=land[y]&land[y+1]; return np.abs(g[y+1]-g[y])[ok], ok.sum()
for axis,name in ((0,'row'),(1,'col')):
    G=g if axis==0 else g.T; L=land if axis==0 else land.T; M=mag if axis==0 else mag.T
    n=G.shape[0]
    for i in range(3,n-4):
        frac=M[i].mean()
        if frac<0.5 or M[i-1].mean()>0.5 or M[i+1].mean()>0.5: continue
        def st(a):
            ok=L[a]&L[a+1]; return np.abs(G[a+1]-G[a])[ok]
        across=np.concatenate([st(i-1),st(i)]) if 0 else st(i-1)
        after=st(i)
        ref=np.concatenate([st(a) for a in (i-4,i-3,i-2,i+1,i+2,i+3)])
        if len(across)<20: continue
        print(name,i,'n',len(across),'before->line %.2f'%across.mean(),'line->after %.2f'%after.mean(),'nearby %.2f'%ref.mean())

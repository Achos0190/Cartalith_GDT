"""Step across row 304->305 and col 28->29 (the tablet's seam borders) against neighbouring pairs, for each given frame."""
import sys
from PIL import Image
import numpy as np
base=np.asarray(Image.open(sys.argv[1]).convert('RGB')).astype(int)
land=~((base[:,:,2]>240)&(base[:,:,0]<20))
rows=[int(a) for a in sys.argv[2].split(',')]; cols=[int(a) for a in sys.argv[3].split(',')]
for f in sys.argv[4:]:
    g=np.asarray(Image.open(f).convert('RGB')).astype(float)[:,:,0]
    out=[]
    for y in rows:
        def st(a): ok=land[a]&land[a+1]; return np.abs(g[a+1]-g[a])[ok].mean()
        out.append('row %d: %.2f vs %.2f'%(y, st(y-1), np.mean([st(a) for a in (y-4,y-3,y+1,y+2)])))
    for x in cols:
        def sc(a): ok=land[:,a]&land[:,a+1]; return np.abs(g[:,a+1]-g[:,a])[ok].mean()
        out.append('col %d: %.2f vs %.2f'%(x, sc(x-1), np.mean([sc(a) for a in (x-4,x-3,x+1,x+2)])))
    print(f.split('/')[-1], ' | '.join(out))

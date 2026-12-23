"""Window frames at zoom steps of 1.19: each against the one before, enlarged to its scale, in L; and the sea's own colour and the fine contrast of the land."""
import glob,re,numpy as np,sys; sys.path.insert(0,"C:/cw/lkv"); import an
from PIL import Image
from scipy import ndimage as nd
for w in ("P","R"):
    for d in ("win0","win4"):
        F=sorted(glob.glob(f"C:/cw/lkv/{d}/{w}_z*.png")); Z=[float(re.search(r"z([\d.]+)\.png",f)[1]) for f in F]; r=[]
        for i in range(1,len(F)):
            a,b=Image.open(F[i-1]).convert("RGB"),Image.open(F[i]).convert("RGB"); W,H=b.size; k=Z[i]/Z[i-1]
            if i==1: r.append("start"); continue
            c=a.crop((W/2-W/2/k,H/2-H/2/k,W/2+W/2/k,H/2+H/2/k)).resize((W,H),Image.BICUBIC)
            box=(W//5,H//5,W*4//5,H*4//5); A=an.lab(c.crop(box)); B=an.lab(b.crop(box)); g=lambda x:nd.gaussian_filter(x,(4,4,0))
            e=g(A)-g(B); r.append(f"x{Z[i]:.1f}: {np.sqrt((e**2).sum(-1).mean()):.1f} fine {an.fine(B[...,0]):.1f}")
        print(w,d," | ".join(r))

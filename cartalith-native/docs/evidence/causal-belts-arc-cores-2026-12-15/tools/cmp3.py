import sys; sys.path.insert(0,'.')
import rend
from PIL import Image
seed=int(sys.argv[1]); new=sys.argv[2]; out=sys.argv[3]
box=tuple(int(v) for v in sys.argv[4].split(",")) if len(sys.argv)>4 else None
sc=float(sys.argv[5]) if len(sys.argv)>5 else 0.5
ims=[]
for d,a in (("base_f","f1"),("base_f","c0"),(new,"c0")):
    hm,m=rend.load(d,seed,a); ims.append(rend.render(hm,box,sc))
W=ims[0].width
o=Image.new("RGB",(W*3+12,ims[0].height),(255,255,255))
for k,i in enumerate(ims): o.paste(i,(k*(W+6),0))
o.save(out,quality=88); print(o.size)

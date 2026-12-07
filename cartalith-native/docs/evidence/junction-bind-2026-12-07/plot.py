import json,sys
from PIL import Image, ImageDraw
# plot.py JSONL I OUTPNG
L=[json.loads(l) for l in open(sys.argv[1])]
r=[x for x in L[1:] if x["i"]==int(sys.argv[2])][0]
d=r["d"]
gw,gh,s=int(d["gw"]),int(d["gh"]),d["step"]
col={'0':(235,225,200),'1':(60,90,160),'2':(90,140,200),'3':(120,170,230),'4':(200,200,255)}
im=Image.new("RGB",(gw,gh)); px=im.load(); g=d["grid"]
for j in range(gh):
    for i in range(gw): px[i,j]=col[g[j*gw+i]]
dr=ImageDraw.Draw(im); f=lambda p:(p[0]/s,p[1]/s)
if len(d["river"])>1: dr.line([f(p) for p in d["river"]],fill=(0,0,200),width=2)
for e in d["edges"]: dr.line([(e[0]/s,e[1]/s),(e[2]/s,e[3]/s)],fill=(60,60,60),width=1)
for b in d["buildings"]: dr.polygon([f(p) for p in b],fill=(150,30,30))
m=f(d["market"]); dr.ellipse([m[0]-4,m[1]-4,m[0]+4,m[1]+4],fill=(255,0,0))
im.save(sys.argv[3]); print(sys.argv[3], "river_w", d["river_w"], "nb", len(d["buildings"]), "edges", len(d["edges"]))

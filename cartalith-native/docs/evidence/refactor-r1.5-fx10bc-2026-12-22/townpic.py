"""Before/after picture of one stored town (LAY_DUMP). usage: townpic.py before.json after.json out.png"""
import json,sys
from PIL import Image,ImageDraw,ImageFont
def polys(o):
    d=o['d'];i=0;last=(0,0);out=[]
    for n in o['n']:
        p=[]
        for k in range(n):
            pr=(p[k-1][0]+p[k-3][0]-p[k-2][0],p[k-1][1]+p[k-3][1]-p[k-2][1]) if k>=3 else last
            last=(pr[0]+d[i],pr[1]+d[i+1]);i+=2;p.append(last)
        out.append(p)
    return out
def pts(v):
    x=y=0;o=[]
    for i in range(0,len(v),2): x+=v[i];y+=v[i+1];o.append((x,y))
    return o
T=[json.load(open(p,encoding='utf8')) for p in sys.argv[1:3]]
B=[polys(t['buildings']['poly']) for t in T]; P=[polys(t['parcels']['poly']) for t in T]
mb=[[i for i,(u,v) in enumerate(zip(*B)) if u!=v],[i for i,(u,v) in enumerate(zip(*P)) if u!=v]]
print('buildings that differ',mb[0],'plots that differ',mb[1])
for i in mb[1]: print('plot',i,'before m',[(x/10,y/10) for x,y in P[0][i]],'after m',[(x/10,y/10) for x,y in P[1][i]])
c=[q for s in (0,1) for i in mb[1] for q in P[s][i]]
al=[q for s in (0,1) for p in P[s]+B[s] for q in p]
def view(img,box,title,x0,y0,w):
    s=w/max(box[2]-box[0],box[3]-box[1]); D=ImageDraw.Draw(img)
    for k in (0,1):
        X=x0+k*(w+20); g=lambda q:(X+(q[0]-box[0])*s,y0+(q[1]-box[1])*s); sub=Image.new('RGB',(w,w),(238,232,215)); S=ImageDraw.Draw(sub); h=lambda q:((q[0]-box[0])*s,(q[1]-box[1])*s)
        for i,p in enumerate(P[k]): S.polygon([h(q) for q in p],fill=(222,226,196),outline=(170,170,140))
        n=pts(T[k]['nodes']); e=T[k]['edges']
        for j in range(0,len(e),4): S.line([h(n[e[j]]),h(n[e[j+1]])],fill=(150,120,85),width=max(2,int(e[j+3]*s)))
        for i,p in enumerate(B[k]): S.polygon([h(q) for q in p],fill=(200,40,30) if i in mb[0] else (120,95,80),outline=(60,45,40))
        img.paste(sub,(X,y0)); D.text((X,y0-26),title+(' - before' if k==0 else ' - after'),fill=(0,0,0),font=F)
F=ImageFont.truetype('arial.ttf',18); W=560
img=Image.new('RGB',(2*W+60,2*W+110),(255,255,255))
f=lambda q,m:(min(a for a,_ in q)-m,min(b for _,b in q)-m,max(a for a,_ in q)+m,max(b for _,b in q)+m)
view(img,f(al,100),'Whole hamlet',20,36,W); view(img,f(c,250),'Close-up, changed houses red',20,W+90,W)
img.save(sys.argv[3])

"""Before/after picture of the sea lane that moved. usage: lanepic.py before.txt after.txt out.png"""
import sys,math
from PIL import Image,ImageDraw,ImageFont
def rd(p):
    L=open(p,encoding='utf8').read().split('\n'); _,w,h=L[0].split(); w,h=int(w),int(h)
    return w,h,L[1:1+h],[(l[5:].split('|')[0],[tuple(map(float,q.split())) for q in l.split('|')[1].split(',')]) for l in L[1+h:] if l.startswith('LANE')]
A,B=rd(sys.argv[1]),rd(sys.argv[2]); w,h,M,_=A; assert M==B[2],'the sea itself moved'
def seg(p,a,b):
    dx,dy=b[0]-a[0],b[1]-a[1]; l=dx*dx+dy*dy; t=max(0,min(1,((p[0]-a[0])*dx+(p[1]-a[1])*dy)/l)) if l else 0
    return math.hypot(p[0]-a[0]-t*dx,p[1]-a[1]-t*dy)
far=lambda P,Q:[min(seg(p,Q[i],Q[i+1]) for i in range(len(Q)-1)) for p in P]
km=800/(w*4); box=None
for k,((n,P),(_,Q)) in enumerate(zip(A[3],B[3])):
    if P==Q: continue
    d=far(P,Q); e=far(Q,P); m=[p for p,x in list(zip(P,d))+list(zip(Q,e)) if x>0.01]
    print(f'lane {k} {n}: furthest apart {max(d+e)*km:.3f} km ({max(d+e):.2f} cells of {km:.3f} km); points off the other course {len(m)}; between {min(x for x,_ in m):.0f},{min(y for _,y in m):.0f} and {max(x for x,_ in m):.0f},{max(y for _,y in m):.0f}')
    box=(min(x for x,_ in m)-25,min(y for _,y in m)-25,max(x for x,_ in m)+25,max(y for _,y in m)+25)
F=ImageFont.truetype('arial.ttf',18); W=620; H=int(W*h/w); img=Image.new('RGB',(2*W+60,H+W+110),(255,255,255)); D=ImageDraw.Draw(img)
def draw(x0,y0,ww,hh,b,s,title):
    for k,X in enumerate((A,B)):
        sub=Image.new('RGB',(ww,hh)); px=sub.load()
        for j in range(hh):
            for i in range(ww):
                u,v=int((b[0]+i/s)/4),int((b[1]+j/s)/4); px[i,j]=(178,205,222) if 0<=u<w and 0<=v<h and M[v][u]=='1' else (225,216,190)
        S=ImageDraw.Draw(sub)
        for i,(n,P) in enumerate(X[3]): S.line([((x-b[0])*s,(y-b[1])*s) for x,y in P],fill=(200,40,30) if P!=A[3][i][1] or P!=B[3][i][1] else (60,80,120),width=3)
        xx=x0+k*(ww+20); img.paste(sub,(xx,y0)); D.text((xx,y0-26),title+(' - before' if k==0 else ' - after'),fill=(0,0,0),font=F)
draw(20,36,W,H,(0,0),W/(w*4),'Whole map, moved lane red'); s=W/max(box[2]-box[0],box[3]-box[1]); draw(20,H+90,W,W,box,s,'Close-up where the courses part')
img.save(sys.argv[3])

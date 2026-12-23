"""sheets.py <out dir> <before dir> <after dir>: the owner's sheets, small and labelled, from the pictures of lk.gd."""
import sys
from PIL import Image, ImageDraw, ImageFont
O,B,A=sys.argv[1:4]; F=ImageFont.truetype('C:/Windows/Fonts/segoeui.ttf',15)
def sheet(name,cols,tw,items,crop=None):
    ims=[]
    for l,p in items:
        im=Image.open(p).convert('RGB'); ims.append((l,im.resize((tw,round(im.size[1]*tw/im.size[0])),Image.LANCZOS)))
    th=[max(i.size[1] for _,i in ims[r:r+cols])+24 for r in range(0,len(ims),cols)]
    s=Image.new('RGB',(cols*(tw+6)-6,sum(th)),(24,24,24)); d=ImageDraw.Draw(s); y=0
    for r,h in enumerate(th):
        for c,(l,im) in enumerate(ims[r*cols:(r+1)*cols]): s.paste(im,(c*(tw+6),y+22)); d.text((c*(tw+6)+4,y+1),l,fill=(238,238,238),font=F)
        y+=h
    s.save(f'{O}/{name}.jpg',quality=86); print(name,s.size)
W=[('pA','Planet, 40,075 km'),('rA','3,200 km'),('sA','800 km'),('tA','150 km')]
if 'b' in sys.argv[4]:
    sheet('1_before_after_whole',2,560,[x for t,n in W for x in ((n+': before',f'{B}/{t}_x1_nv.png'),(n+': after',f'{A}/{t}_x1_nv.png'))])
    sheet('2_before_after_x4',2,560,[x for t,n in W for x in ((n+', 4 times: before',f'{B}/{t}_cs4_nv.png'),(n+', 4 times: after',f'{A}/{t}_cs4_nv.png'))])
if 'z' in sys.argv[4]:
    Z=(2,4,8,16,32,64)
    for k,t,n in (('p','pA','3_zoom_planet_plain'),('r','pA','4_zoom_planet_mountain'),('r','rA','5_zoom_3200km_mountain'),('p','rA','6_zoom_3200km_plain')):
        sheet(n,6,300,[(f'{z} times: before',f'{B}/{t}_{k}{z}_nv.png') for z in Z]+[(f'{z} times: after',f'{A}/{t}_{k}{z}_nv.png') for z in Z])

if 'e' in sys.argv[4]:
    C=sys.argv[5]; it=[]
    for t,k,z,n in (('tA','cs',2,'150 km, shelf coast'),('sB','cs',2,'800 km, shelf coast'),('sA','ct',4,'800 km, steep coast'),('rA','ct',4,'3,200 km, steep coast'),('pA','ct',4,'Planet, steep coast')):
        it+=[(f'{n}, {z} times: without',f'{C}/{t}_{k}{z}_noedge.png'),(f'{n}, {z} times: with the edge',f'{C}/{t}_{k}{z}_nv.png')]
    sheet('7_coast_edge_without_with',2,560,it)
    sheet('8_coast_edge_whole_maps',2,560,[x for t,n in W for x in ((n+': without',f'{C}/{t}_x1_noedge.png'),(n+': with the edge',f'{C}/{t}_x1_nv.png'))])
if 'f' in sys.argv[4]:
    C=sys.argv[5]
    sheet('9_forest_3L_darker',2,560,[x for v,n in (('x1','Planet'),('f16','Planet forest, 16 times')) for x in ((n+': rich as built',f'{C}/pA_{v}_nv.png'),(n+': woods 3 L darker',f'{C}/pA_{v}_w3.png'))])

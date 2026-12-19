import sys,json,numpy as np
from PIL import Image
sys.path.insert(0,'.')
import rend
out='C:/cw/arc/cartalith-native/docs/evidence/causal-belts-arc-cores-2026-12-15/sheets/'
def panel(w,s,box,sc):
    ims=[]
    for d,a in (('bs_f','f1'),('bs_f','c0'),('fin_f','c0')):
        hm,m=rend.load(d,s,a,w); ims.append(rend.render(hm,box,sc))
    W=ims[0].width; o=Image.new('RGB',(3*W+12,ims[0].height),(255,255,255))
    for k,i in enumerate(ims): o.paste(i,(k*(W+6),0))
    return o
for w,s in (('region800',1),('region800',2),('region800',3),('region800',4),('region1600',71077345)):
    st=f'fin_f/{w}_s{s}_c0'; m=json.load(open(st+'.json')); gw,gh=m['gw'],m['gh']
    rd=lambda x,t='<f4':np.fromfile(f'{st}.{x}',t).reshape(gh,gw)
    raw0=rd('raw0.f32'); z=rd('zone.u8','u1'); coast=np.sort(raw0.ravel())[int(.7*raw0.size)]
    h=(rd('height.f32').astype(float)-m['sea'])*m['mpu']
    panel(w,s,None,0.42).save(out+f'np_{w}_s{s}_full.jpg',quality=85)
    em=(h>0)&(raw0<coast)&(z==4)
    sh=((raw0<coast)&(z==4))
    ys,xs=np.nonzero(sh if sh.sum() else em)
    if len(xs)==0: continue
    x0,x1=max(int(np.percentile(xs,1))-120,0),min(int(np.percentile(xs,99))+120,gw); y0,y1=max(int(np.percentile(ys,1))-120,0),min(int(np.percentile(ys,99))+120,gh)
    panel(w,s,(x0,y0,x1,y1),min(0.9,900/max(x1-x0,1))).save(out+f'np_{w}_s{s}_arc_crop.jpg',quality=88)
    print(w,s,(x0,y0,x1,y1))

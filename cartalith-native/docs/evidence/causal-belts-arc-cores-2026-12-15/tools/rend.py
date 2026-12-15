import json,sys,numpy as np
from PIL import Image
def load(d,seed,arm,world="region800"):
    stem=f"{d}/{world}_s{seed}_{arm}"
    m=json.load(open(stem+".json")); gw,gh=m["gw"],m["gh"]
    h=np.fromfile(stem+".height.f32","<f4").astype(np.float64).reshape(gh,gw)
    return (h-m["sea"])*m["mpu"], m
def render(hm, box=None, scale=1, sea_clip=-3000):
    if box: x0,y0,x1,y1=box; hm=hm[y0:y1,x0:x1]
    gy,gx=np.gradient(hm)
    sh=np.clip(0.5+ (gx*-1+gy*-1)/ (60.0) ,0.25,1.3)  # light from NW; hm in m, per cell .39km
    img=np.zeros(hm.shape+(3,))
    land=hm>0
    t=np.clip(hm/3000,0,1)[...,None]
    lo=np.array([60,130,60]); mid=np.array([170,150,90]); hi=np.array([245,245,245])
    col=np.where(t<0.5, lo+(mid-lo)*(t/0.5), mid+(hi-mid)*((t-0.5)/0.5))
    d=np.clip(-hm/sea_clip*-1,0,1)[...,None]  # depth share
    deep=np.array([8,40,90]); shal=np.array([90,170,200])
    sea=shal+(deep-shal)*np.clip(-hm/1500,0,1)[...,None]
    img=np.where(land[...,None],col*sh[...,None],sea)
    im=Image.fromarray(np.clip(img,0,255).astype("u1"))
    if scale!=1: im=im.resize((int(im.width*scale),int(im.height*scale)),Image.BILINEAR)
    return im
if __name__=="__main__":
    d,seed,arm,out=sys.argv[1:5]
    box=tuple(int(v) for v in sys.argv[5].split(",")) if len(sys.argv)>5 else None
    hm,m=load(d,seed,arm); render(hm,box).save(out)

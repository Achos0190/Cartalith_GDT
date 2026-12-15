import json,sys,numpy as np
from scipy import ndimage as ndi
d,seed=sys.argv[1],sys.argv[2]
arm=sys.argv[3] if len(sys.argv)>3 else "c0"
stem=f"{d}/region800_s{seed}_{arm}"
m=json.load(open(stem+".json")); gw,gh=m["gw"],m["gh"]; ck=m["km"]/gw
h=np.fromfile(stem+".height.f32","<f4").astype(np.float64).reshape(gh,gw)
hm=(h-m["sea"])*m["mpu"]
land=hm>0
lab,n=ndi.label(land)
sizes=ndi.sum(land,lab,range(1,n+1))*ck*ck
print("seed",seed,arm,"land share",land.mean().round(4),"components",n,"areas km2 top8",np.sort(sizes)[::-1][:8].round(0),"small(<100km2)",(sizes<100).sum(),"<2000",(sizes<2000).sum())
zp=stem+".zone.u8"
import os
if os.path.exists(zp):
    z=np.fromfile(zp,"u1").reshape(gh,gw)
    # components that lie >=80% in zones core/forearc etc (island candidates) 
    core=ndi.binary_dilation(z==4,iterations=int(30/ck))
    cnt=0; a=[]
    for k in range(1,n+1):
        mk=lab==k
        if sizes[k-1]<20000 and (mk&core).sum()>0.5*mk.sum(): cnt+=1; a.append(sizes[k-1])
    print("islands (<20000 km2, mostly near core):",cnt,"areas",np.sort(a).round(0))

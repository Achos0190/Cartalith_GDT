"""CB-4b follow-up (Ruling KR (c)): per world B13a (land share of the c0 arm less the f1 arm's), the cells that stand over the sea
and were under S0's coast (`emerged`), the islands among them (8-neighbour components of 8 km^2 or more: count, largest, median),
the arc's length and the emerged area per km of it. Arc length = area of the S0-sea crest mask (zone 4 under S0's coast) over four
times the mean distance of its cells to its edge (a strip of width W has a mean distance of W/4, so area / W is its length): no
skeleton, so no scikit-image. The Aleutians read about 10 km^2 per km (17 700 km^2 over some 1 800 km, README section 5).
Usage: python -I arc_score.py <c0 fields dir> <f1 fields dir (CB-4's bs_f)>"""
import json,sys,numpy as np
from scipy import ndimage as ndi
d,F1=sys.argv[1:3]
W=[("region800",s) for s in (1,2,3,4)]+[("region1600",s) for s in (31337,4242,71077345)]
def ld(dd,w,s,arm):
    st=f"{dd}/{w}_s{s}_{arm}"; m=json.load(open(st+".json")); gw,gh=m["gw"],m["gh"]
    return st,m,gw,gh
for w,s in W:
    try:
        st,m,gw,gh=ld(d,w,s,"c0")
    except Exception: continue
    ck=m["km"]/gw
    rd=lambda x,t="<f4":np.fromfile(f"{st}.{x}",t).reshape(gh,gw)
    h=(rd("height.f32").astype(float)-m["sea"])*m["mpu"]; raw0=rd("raw0.f32"); z=rd("zone.u8","u1")
    stf,mf,_,_=ld(F1,w,s,"f1")
    hf=(np.fromfile(stf+".height.f32","<f4").astype(float)-mf["sea"])*mf["mpu"]
    b13a=(h>0).mean()-(hf>0).mean()
    coast=np.sort(raw0.ravel())[int(.7*raw0.size)]
    em=(h>0)&(raw0<coast); core=(z==4)&(raw0<coast)
    edt=ndi.distance_transform_edt(core)*ck; A=core.sum()*ck*ck; Wd=4*edt[core].mean(); L=A/Wd
    lab,n=ndi.label(em,structure=np.ones((3,3)))
    ar=ndi.sum(em,lab,range(1,n+1))*ck*ck if n else np.zeros(0); big=ar[ar>=8]
    print(f"{w[6:]:>5} s{s:<9} b13a {b13a:+.4f} emerged {em.sum()*ck*ck:6.0f} km2 isl {len(big):2d} max {big.max() if len(big) else 0:5.0f} med {np.median(big) if len(big) else 0:4.0f} L {L:4.0f} km  {em.sum()*ck*ck/L:5.1f} km2/km")

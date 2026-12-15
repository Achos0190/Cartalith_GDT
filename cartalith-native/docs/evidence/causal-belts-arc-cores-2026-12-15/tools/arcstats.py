import json,sys,numpy as np
from scipy import ndimage as ndi
def stats(d,world,seed,arm="c0",minkm2=8.0):
    stem=f"{d}/{world}_s{seed}_{arm}"
    m=json.load(open(stem+".json")); gw,gh=m["gw"],m["gh"]; ck=m["km"]/gw
    rd=lambda s,t="<f4":np.fromfile(f"{stem}.{s}",t).reshape(gh,gw)
    h=(rd("height.f32").astype(float)-m["sea"])*m["mpu"]; raw0=rd("raw0.f32"); zone=rd("zone.u8","u1")
    coast=np.sort(raw0.ravel())[int(.7*raw0.size)]
    core=(zone==4)&(raw0<coast)
    land=h>0
    lab,n=ndi.label(land)
    # islands: components touching the S0-sea core band and not touching S0-land core... approximate: area<20000 km2
    ids=np.unique(lab[core&land]); ids=ids[ids>0]
    rows=[]
    for k in ids:
        mk=lab==k; a=mk.sum()*ck*ck
        if a>30000 or a<minkm2: continue
        ys,xs=np.nonzero(mk); c=np.cov(np.vstack([xs,ys]))*ck*ck if a>1 else np.zeros((2,2))
        ev=np.sort(np.linalg.eigvalsh(c))[::-1]; L=4*np.sqrt(max(ev[0],0)); 
        rows.append((xs.mean()*ck,ys.mean()*ck,a,L,h[mk].max()))
    return rows,core.sum()*ck*ck,ck
if __name__=="__main__":
    d,world,seed=sys.argv[1:4]
    rows,corearea,ck=stats(d,world,seed)
    r=np.array(rows) if rows else np.zeros((0,5))
    print(f"{d} s{seed}: S0-sea core area {corearea:.0f} km2; islands>=8km2: {len(r)}")
    if len(r):
        print("  area km2 p10/50/90",np.percentile(r[:,2],[10,50,90]).round(0),"length km",np.percentile(r[:,3],[10,50,90]).round(0),"peak m",np.percentile(r[:,4],[10,50,90]).round(0))
        if len(r)>1:
            D=np.hypot(r[:,0][:,None]-r[:,0][None],r[:,1][:,None]-r[:,1][None]); np.fill_diagonal(D,1e9)
            print("  nearest-neighbour centroid spacing km p10/50/90",np.percentile(D.min(1),[10,50,90]).round(0))

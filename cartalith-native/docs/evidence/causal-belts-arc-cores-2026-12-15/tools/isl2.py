"""Island census of the cells that rose out of S0's sea (CB-4b; Ruling KR): connected components (8-neighbour) of
cells that are land in the finished world and under the coast in S0, area >= 8 km^2. Per component: area, length
(4 sigma of its principal axis), peak above the sea; spacing = nearest-neighbour centroid distance.
Usage: python -I isl2.py <fields dir> <world> <seed>"""
import json,sys,numpy as np
from scipy import ndimage as ndi
d,w,s=sys.argv[1:4]
st=f"{d}/{w}_s{s}_c0"; m=json.load(open(st+".json")); gw,gh=m["gw"],m["gh"]; ck=m["km"]/gw
rd=lambda x,t="<f4":np.fromfile(f"{st}.{x}",t).reshape(gh,gw)
h=(rd("height.f32").astype(float)-m["sea"])*m["mpu"]; raw0=rd("raw0.f32")
coast=np.sort(raw0.ravel())[int(.7*raw0.size)]
em=(h>0)&(raw0<coast)
lab,n=ndi.label(em,structure=np.ones((3,3)))
rows=[]
for k in range(1,n+1):
    mk=lab==k; a=mk.sum()*ck*ck
    if a<8: continue
    ys,xs=np.nonzero(mk); c=np.cov(np.vstack([xs,ys]))*ck*ck
    L=4*np.sqrt(max(np.linalg.eigvalsh(c)[-1],0)); rows.append((xs.mean()*ck,ys.mean()*ck,a,L,h[mk].max()))
r=np.array(rows) if rows else np.zeros((0,5))
print(f"{w} s{s}: cell {ck:.3f} km; emerged cells {em.sum()} ({em.sum()*ck*ck:.0f} km2); components >=8 km2: {len(r)}")
if len(r):
    q=lambda v:np.percentile(v,[10,50,90]).round(0).tolist()
    print("  area km2 p10/50/90",q(r[:,2]),"max",round(r[:,2].max()),"| length km",q(r[:,3]),"max",round(r[:,3].max()),"| peak m",q(r[:,4]),"max",round(r[:,4].max()),"| total area",round(r[:,2].sum()))
    if len(r)>1:
        D=np.hypot(r[:,0][:,None]-r[:,0][None],r[:,1][:,None]-r[:,1][None]); np.fill_diagonal(D,1e9)
        print("  nearest-neighbour spacing km p10/50/90",q(D.min(1)))

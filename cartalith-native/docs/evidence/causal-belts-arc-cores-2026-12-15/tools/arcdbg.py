import json,sys,numpy as np
d,seed=sys.argv[1],sys.argv[2]
stem=f"{d}/region800_s{seed}_c0"
m=json.load(open(stem+".json")); gw,gh=m["gw"],m["gh"]
rd=lambda s,t="<f4":np.fromfile(f"{stem}.{s}",t).reshape(gh,gw)
raw0=rd("raw0.f32").astype(np.float64); under=rd("under.f32").astype(np.float64); env=rd("env.f32").astype(np.float64); zone=rd("zone.u8","u1"); bt=rd("btype.u8","u1")
n=raw0.size; coast=np.sort(raw0.ravel())[int(0.7*n)]; mn,mx=raw0.min(),raw0.max(); rng=mx-mn; c0=(coast-mn)/rng
peak=m["mpu"]*(1-m["sea"]); per_m=(1-c0)/peak
depth=(c0-(under-mn)/rng)/per_m
sea0=raw0<coast
box=tuple(int(v) for v in sys.argv[3].split(","))
x0,y0,x1,y1=box
sl=(slice(y0,y1),slice(x0,x1))
print("zone counts in box",{z:int(((zone[sl]==z)).sum()) for z in range(10) if (zone[sl]==z).sum()})
for z in (4,7,8):
    mk=(zone==z)&sea0; mk2=np.zeros_like(mk); mk2[sl]=mk[sl]
    if mk2.sum(): print("zone",z,"n",mk2.sum(),"E p10/50/90/max",np.percentile(env[mk2],[10,50,90,100]).round(0),"depth p10/50/90",np.percentile(depth[mk2],[10,50,90]).round(0))

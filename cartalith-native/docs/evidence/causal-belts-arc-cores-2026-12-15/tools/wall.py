import json,sys,numpy as np
d,world,seed,arm=sys.argv[1:5]
stem=f"{d}/{world}_s{seed}_{arm}"
m=json.load(open(stem+".json")); gw,gh=m["gw"],m["gh"]
rd=lambda s,t="<f4":np.fromfile(f"{stem}.{s}",t).reshape(gh,gw)
raw0=rd("raw0.f32").astype(np.float64); under=rd("under.f32").astype(np.float64); env=rd("env.f32").astype(np.float64)
zone=rd("zone.u8","u1"); s3=rd("s3.f32").astype(np.float64); ground=rd("ground.f32").astype(np.float64)
n=raw0.size; coast=np.sort(raw0.ravel())[int(0.7*n)]
land0=raw0>=coast
core=zone==4
lifted=core&~land0&(s3>0); land=core&land0
step=[]
for axis in (0,1):
    for a,b,sg in ((lifted,land,1),(land,lifted,-1)):
        mk=a&np.roll(b,-1,axis)
        step+=list(sg*(s3-np.roll(s3,-1,axis))[mk])
step=np.array(step)
print(stem,"lifted",lifted.sum(),"edges",len(step),"step p10/50/90",np.percentile(step,[10,50,90]).round() if len(step) else None)
# decomposition at edges: lifted cell s3 = u+e ; neighbour land cell s3 = g+e
mn,mx=raw0.min(),raw0.max(); rng=mx-mn; c0=(coast-mn)/rng
peak=m["mpu"]*(1-m["sea"]); per_m=(1-c0)/peak
u_m=((under-mn)/rng-c0)/per_m   # metres above S0 coast
g_m=ground  # ground in metres above final sea
print("lifted: under above S0 coast (m) p10/50/90",np.percentile(u_m[lifted],[10,50,90]).round(),"  E",np.percentile(env[lifted],[10,50,90]).round())
print("land core: ground m",np.percentile(g_m[land],[10,50,90]).round(),"  E",np.percentile(env[land],[10,50,90]).round(), " raw0 above coast m", np.percentile((((raw0-mn)/rng-c0)/per_m)[land],[10,50,90]).round())
# decomposition at the shared edges
mn,mx=raw0.min(),raw0.max(); rng=mx-mn; c0=(coast-mn)/rng
peak=m["mpu"]*(1-m["sea"]); per_m=(1-c0)/peak
U=((under-mn)/rng-c0)/per_m  # above S0 coast, metres
rows=[]
for axis in (0,1):
    for a,b in ((lifted,land),):
        mk=a&np.roll(b,-1,axis)
        ys,xs=np.nonzero(mk)
        yn,xn=(ys+1,xs) if axis==0 else (ys,xs+1)
        yn=yn%gh; xn=xn%gw
        rows.append(np.stack([U[ys,xs],env[ys,xs],s3[ys,xs],ground[yn,xn],env[yn,xn],s3[yn,xn],raw0[yn,xn]*0+((((raw0[yn,xn]-mn)/rng)-c0)/per_m)],1))
R=np.vstack(rows)
names=["lifted.under_m","lifted.E","lifted.S3","land.ground_m","land.E","land.S3","land.raw0_m"]
for k,nm in enumerate(names): print(f"{nm:16s} p10/50/90",np.percentile(R[:,k],[10,50,90]).round().tolist())
print("S3 step lifted-land",np.percentile(R[:,2]-R[:,5],[10,50,90]).round().tolist())

import numpy as np,json,sys
def load(d,w,s,arm='c0'):
    st=f"{d}/{w}_s{s}_{arm}"; m=json.load(open(st+".json")); gw,gh=m["gw"],m["gh"]
    rd=lambda x,t="<f4":np.fromfile(f"{st}.{x}",t).reshape(gh,gw)
    return m,rd
for w,seeds in (('region800',(1,2,3,4)),('region1600',(71077345,4242))):
  for s in seeds:
    out=[]
    for d in sys.argv[1:]:
        try: m,rd=load(d,w,s)
        except Exception as e: continue
        h=(rd("height.f32").astype(float)-m["sea"])*m["mpu"]; raw0=rd("raw0.f32"); z=rd("zone.u8","u1")
        coast=np.sort(raw0.ravel())[int(.7*raw0.size)]; s0sea=raw0<coast
        em=(h>0)&s0sea
        out.append(f"{d}: sea {m['sea']:.4f} emerged {em.sum()} (core {(em&(z==4)).sum()}, forearc {(em&(z==7)).sum()}, other {(em&(z!=4)&(z!=7)).sum()})")
    print(w,s,' | '.join(out))

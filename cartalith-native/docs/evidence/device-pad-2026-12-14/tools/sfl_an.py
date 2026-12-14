import sys
ts=set()
for l in open(sys.argv[1]):
    x=l.split()
    if len(x)==3 and x[1].isdigit() and 0<int(x[1])<9e18: ts.add(int(x[1]))
p=sorted(ts)
if not p: print("no frames"); sys.exit()
d=[(b-a)/1e6 for a,b in zip(p,p[1:])]
# settle = last frame before a gap > 1 s
last=p[0]; n=1
for a,b in zip(p,p[1:]):
    if (b-a)/1e6>1000: break
    last=b; n+=1
s=sorted(d) if d else [0]
print("%d frames total; settled after %d frames over %.2f s; median interval %.1f ms, max %.1f"%(len(p),n,(last-p[0])/1e9,s[len(s)//2],s[-1]))

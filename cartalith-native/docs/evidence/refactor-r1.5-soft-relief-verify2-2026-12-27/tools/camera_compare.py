import re,sys
def load(p):
    R={}
    for l in open(p,encoding='utf-8',errors='replace'):
        m=re.match(r'DOLLY (\S+) pitch (\d+) yaw (\d+) \| end pitch ([\d.]+) dist (\d+) .*?refused (\d+) \| below ground (\d+), lowest (\S+) m \| aim hidden (\d+), end seen (\S+) \| max aim step (\d+) m .*?drawn (\S+) m',l)
        if m: R[m.group(1,2,3)]=dict(pitch=float(m[4]),dist=int(m[5]),refused=int(m[6]),below=int(m[7]),low=m[8],hidden=int(m[9]),seen=m[10],step=int(m[11]),off=m[12])
    return R
a=load(sys.argv[1]); b=load(sys.argv[2])
spots=[]
for k in a:
    if k[0] not in spots: spots.append(k[0])
print('dollies %d/%d; spot: max aim step m new|old, below-ground frames, aim-hidden frames (sum), end pitch raised more by new/old (runs)'%(len(a),len(b)))
for s in spots:
    ks=[k for k in a if k[0]==s and k in b]
    print(f'{s:9} step {max(a[k]["step"] for k in ks):5d}|{max(b[k]["step"] for k in ks):5d}  below {sum(a[k]["below"] for k in ks)}|{sum(b[k]["below"] for k in ks)}  hidden {sum(a[k]["hidden"] for k in ks):4d}|{sum(b[k]["hidden"] for k in ks):4d}  refused {sum(a[k]["refused"] for k in ks)}|{sum(b[k]["refused"] for k in ks)}  end-pitch new>old+1: {sum(a[k]["pitch"]>b[k]["pitch"]+1 for k in ks)} old>new+1: {sum(b[k]["pitch"]>a[k]["pitch"]+1 for k in ks)}; max raise new {max(a[k]["pitch"]-float(k[1]) for k in ks):.1f} old {max(b[k]["pitch"]-float(k[1]) for k in ks):.1f}')
for k in a:
    if k in b and abs(a[k]['pitch']-b[k]['pitch'])>1: print('  pitch',k,'new',a[k]['pitch'],'old',b[k]['pitch'])

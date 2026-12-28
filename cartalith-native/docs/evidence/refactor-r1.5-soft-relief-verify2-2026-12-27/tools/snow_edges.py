import re
import numpy as np
from PIL import Image
def load(p): return np.asarray(Image.open(p).convert('RGB')).astype(float)
meta={}
for l in open('C:/cw/e2v/m1.log'):
    m=re.match(r'P\|(.+?)\.png\|level (\d+)\|ppc ([\d.]+)\|mid ([\d.]+) ([\d.]+)\|xs \[(.*?)\]\|ys \[(.*?)\]',l.strip())
    if m: meta[m[1]]=([int(x) for x in m[6].split(',')],[int(x) for x in m[7].split(',')])
def steps(f,span=4):
    # mean |f[x+span]-f[x]| per start column x, rows with anything there
    return np.abs(f[:,span:]-f[:,:-span]).mean(0)
for w in ('w1','w2','s17'):
    for z in (4,16,64):
        D=load(f'fr/{w}_nat_D_z{z}.png'); M=load(f'fr/{w}_nat_mend_z{z}.png'); xs,ys=meta[f'{w}_nat_mend_z{z}']
        out=[]
        for name,f in (('diff',(D-M).mean(2)),('D',D.mean(2)),('mend',M.mean(2))):
            r=[]
            for g,b in ((steps(f),xs),(steps(f.T),ys)):
                for x in b:
                    i=x-2
                    if 8<=i<len(g)-8:
                        ref=np.median(g[i-8:i+9])
                        if ref>0.05: r.append(g[i]/ref)
            out.append(f'{name} n{len(r)} med {np.median(r):.2f} max {max(r):.2f}' if r else f'{name} -')
        gd=lambda f: np.hypot(*np.gradient(f))
        d=(D-M).mean(2)
        print(f'{w} z{z:2d} 4px step across a tile border / beside it: '+' | '.join(out)+f' || steepest ramp of the change p99.9 {np.percentile(gd(d),99.9):.1f} max {gd(d).max():.1f}; picture D own p99.9 {np.percentile(gd(D.mean(2)),99.9):.1f} mend {np.percentile(gd(M.mean(2)),99.9):.1f}; px where mend step > D step by >6: {int((gd(M.mean(2))-gd(D.mean(2))>6).sum())}')

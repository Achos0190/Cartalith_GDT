import sys,re,glob,statistics
# usage: ratio.py prefix base_tag other_tag...   files: {prefix}{tag}_r{n}.txt
pre,base,others=sys.argv[1],sys.argv[2],sys.argv[3:]
def load(f):
    d={}
    for l in open(f):
        m=re.search(r'BENCH (\S+ x\S+ z\d+ conform\w+): per-tile median ([\d.]+) ms',l)
        if m: d[m.group(1)]=float(m.group(2))
    return d
rounds=sorted({re.search(r'_r(\d+)\.txt',f).group(1) for f in glob.glob(pre+base+'_r*.txt')})
for o in others:
    rs=[];per={}
    for r in rounds:
        b=load(f'{pre}{base}_r{r}.txt'); x=load(f'{pre}{o}_r{r}.txt')
        for k in b:
            if k in x: rs.append(x[k]/b[k]); per.setdefault(k,[]).append(x[k]/b[k])
    if not rs: continue
    print(f'{o}/{base}: n={len(rs)} median {statistics.median(rs):.3f} (min {min(rs):.3f}, max {max(rs):.3f})')
    for k,v in per.items(): print(f'   {k}: median {statistics.median(v):.3f}')

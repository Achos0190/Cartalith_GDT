import re,sys
# one column per world: seam step / median for every traced grid
W=[];cur={};order=[]
for l in open(sys.argv[1],encoding='utf-8',errors='replace'):
    if 'STAGE_TRACE' in l:
        p=l.strip().split('|');st=p[2]
        if st.startswith('S1 init'): pass
        for q in p[3:]:
            m=re.match(r'(\w+)=\[([\d.a-zNI]+) x median, (\d+)',q)
            if m:
                k=st+' '+m[1]; cur[k]=m[2]+'/'+m[3]
                if k not in order: order.append(k)
    if l.startswith('LC|') : W.append((l.split('|')[1],cur));cur={}
print(' '*44,*[f'{w[0]:>13}' for w in W])
last=None
for k in order:
    v=[w[1].get(k,'-') for w in W]
    if v==last and 'field' in k: continue
    last=v; print(f'{k:44}',*[f'{q:>13}' for q in v])

import re,collections,math,statistics as st
# blocks: every COMBO line ends one generation, off then on in turn
D=collections.OrderedDict(); cur=[]; gen=0
for l in open('C:/cw/lcv/trace.txt',encoding='utf8',errors='replace'):
    if 'COMBO|' in l:
        m=re.search(r'COMBO\|\w+\|(\d+)\|(\w+)\|',l); n,arm=int(m[1]),m[2]
        for k,v in cur: D.setdefault(k,{}).setdefault(arm,[]).append((n,v))
        cur=[]; gen+=1; continue
    p=l.strip().split('STAGE_TRACE|')[-1].split('|')
    for q in p[2:]:
        m=re.match(r'(\w+)=\[(.*)\]',q)
        if m: cur.append((p[1][:34]+' '+m[1],[float(x) for x in m[2].split()]))
print('generations',gen)
print(f"{'':52}{'off: ratio, share':>20}{'on: ratio, share, n':>28}{'high ground only: line, others, ratio, pairs at the line':>62}")
for k,v in D.items():
    def s(a):
        r=[x for _,x in v.get(a,[]) if x[1]>0]
        return (sum(x[0]/x[1] for x in r)/len(r),st.mean(x[2] for x in r),len(r)) if r else (float('nan'),)*2+(0,)
    r=[x for _,x in v.get('on',[]) if x[1]>0]
    hl,hn=sum(x[3] for x in r),sum(x[4] for x in r); ho,hm=sum(x[5]/max(x[6],1)*x[4] for x in r),hn
    a,b=s('off'),s('on')
    print(f'{k:52}{a[0]:10.2f} {a[1]:7.3f}{b[0]:14.2f} {b[1]:7.3f} {b[2]:4}', f'{hl/hn:20.4g} {ho/hn:10.4g} {hl/ho if ho else float("nan"):8.2f} {hn:8.0f}' if hn else '')

import re,sys
from collections import defaultdict
T=defaultdict(lambda: defaultdict(float)); W=defaultdict(set)
for l in open('C:/cw/glv_run/re/craters.txt',encoding='utf-8',errors='replace'):
    l=l.strip()
    if l.startswith('V|'):
        p=l.split('|'); a=p[5]; k=(p[1],a); t=T[k]; t['worlds']+=1
        g=lambda r: re.search(r,l)
        t['living']+=int(g(r'living (\d+)')[1]); t['line']+=int(g(r'date line (\d+)')[1]); t['inold']+=int(g(r'caldera (\d+)')[1])
        w=g(r'wet table (\d+) ground (\d+) vent (\d+) \(vent under the sea (\d+)\)'); 
        for n,i in zip(('table','ground','vent','sea'),range(1,5)): t[n]+=int(w[i])
        if int(w[1])+int(w[2])+int(w[3]): W[k].add(p[2]+':'+w[1]+'/'+w[2]+'/'+w[3])
        s=g(r'steps (\d+) needles (\d+) pits (\d+) steepest (\d+)')
        for n,i in zip(('steps','needles','pits'),range(1,4)): t[n]+=int(s[i])
        t['steepest']=max(t['steepest'],int(s[4])); r=g(r'raised (\d+) over100 (\d+) most (-?\d+) walls (\d+)')
        t['raised']+=int(r[1]); t['over100']+=int(r[2]); t['lift']=max(t['lift'],int(r[3])); t['walls']+=int(r[4])
        o=float(g(r'over the limit (-?[\d.]+)')[1]) if g(r'over the limit (-?[\d.]+)') else -9; t['overlimit']=max(t.get('overlimit',-1e9),o) if 'overlimit' in t else o
        t['land']+=int(g(r'land (\d+)')[1])
for k,t in sorted(T.items()): print(k,{a:(round(b,1)) for a,b in t.items()}); print('   wet:',sorted(W[k]))

from common import *
import collections, json
allgd=[p for p in files() if p.endswith('.gd')]
def strip(s): return '\n'.join(l for l in s.split('\n') if not l.lstrip().startswith('#'))
txt={p:strip(read(p)) for p in allgd}
tscn_txt=''.join(read(p) for p in files() if p.endswith('.tscn'))
prod=collections.Counter(); other=collections.Counter()
for p,t in txt.items():
    (prod if cls(p)=='product' else other).update(re.findall(r'\b\w+\b',t))
tt=collections.Counter(re.findall(r'\b\w+\b',tscn_txt))
sig=[]
for p in allgd:
    if cls(p)!='product': continue
    for m in re.finditer(r'^signal\s+(\w+)',txt[p],re.M):
        n=m.group(1)
        if prod[n]<=1: sig.append((p,n,'nowhere' if other[n]==0 and tt[n]==0 else 'tests_only'))
print('signals declared never referenced elsewhere in product:',len(sig))
for s in sig: print(s)
# signals never emitted in product (emit absent) though referenced by connect
sig2=[]
for p in allgd:
    if cls(p)!='product': continue
    for m in re.finditer(r'^signal\s+(\w+)',txt[p],re.M):
        n=m.group(1)
        allp='\n'.join(t for q,t in txt.items() if cls(q)=='product')
        if not re.search(r'\b'+n+r'\.emit\(|emit_signal\(\s*"'+n+'"|\b'+n+r'\.emit\b',allp): sig2.append((p,n))
print('signals with no .emit in product code:',len(sig2))
for s in sig2[:40]: print(s)

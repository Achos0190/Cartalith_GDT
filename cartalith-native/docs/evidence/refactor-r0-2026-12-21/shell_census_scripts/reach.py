from common import *
import collections
fs=[p for p in files() if p.endswith('.gd')]
src={p:read(p) for p in fs}
cn={}
for p,s in src.items():
    for m in re.finditer(r'^class_name\s+(\w+)',s,re.M): cn[m.group(1)]=p
print('class_names',len(cn), 'in product', sum(1 for v in cn.values() if cls(v)=='product'))
def strip(s):
    # remove comment lines and string-in-comment tails crudely
    return '\n'.join(l for l in s.split('\n') if not l.lstrip().startswith('#'))
edges=collections.defaultdict(set)
for p,s in src.items():
    t=strip(s)
    for m in re.finditer(r'(?:preload|load)\(\s*"res://([^"]+)"',t):
        q=m.group(1)
        if q in src: edges[p].add(q)
    for name,q in cn.items():
        if q!=p and re.search(r'\b'+name+r'\b',t): edges[p].add(q)
# also .tscn script refs
tscn={}
for p in files():
    if p.endswith('.tscn'):
        s=read(p)
        tscn[p]=[m.group(1) for m in re.finditer(r'path="res://([^"]+\.gd)"',s)]
# const X = preload handled; also strings "res://shell/..." in dynamic loads
for p,s in src.items():
    for m in re.finditer(r'"res://([^"]+\.gd)"',strip(s)):
        if m.group(1) in src: edges[p].add(m.group(1))
seen={'shell/app.gd'}; st=['shell/app.gd']
while st:
    x=st.pop()
    for y in edges[x]:
        if y not in seen: seen.add(y); st.append(y)
print('reachable from app.gd',len(seen))
prod=[p for p in fs if cls(p)=='product']
print('product not reachable:',[p for p in prod if p not in seen])
print('reachable non-product:',[p for p in seen if cls(p)!='product'])
# tscn referencing product scripts
import json
json.dump({'edges':{k:sorted(v) for k,v in edges.items()},'cn':cn,'tscn':tscn},open('graph.json','w'))
# tscn with scripts count by dir
c=collections.Counter()
for t,l in tscn.items():
    c['shell' if t.startswith('shell') else ('tools' if t.startswith('tools') else ('rootprobe' if re.match(r'_.*',t) else 'other'))]+=1
print(c)
print([t for t in tscn if t.startswith('shell') or '/' not in t and not t.startswith('_')])

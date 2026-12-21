from common import *
from funcs import split_funcs
import collections, hashlib, json
def norm(b):
    ls=[]
    for l in b.split('\n'):
        s=l.strip()
        if not s or s.startswith('#'): continue
        s=re.sub(r'\s+#.*$','',s) if '"' not in s else s
        ls.append(s)
    return ls
bodies=collections.defaultdict(list)
byname=collections.defaultdict(list)
for p in files():
    if not p.endswith('.gd') or cls(p)!='product': continue
    for f in split_funcs(read(p)):
        ls=norm(f['body'])
        if len(ls)<5: continue
        body='\n'.join(ls[1:])  # drop signature line
        h=hashlib.md5(body.encode()).hexdigest()
        bodies[h].append((p,f['name'],f['start'],len(ls)))
        byname[f['name']].append((p,f['start'],len(ls)))
groups=[g for g in bodies.values() if len(g)>1]
print('exact-duplicate function groups (>=5 code lines, body identical ignoring signature+comments):',len(groups),' funcs involved',sum(len(g) for g in groups),' redundant LOC',sum((len(g)-1)*g[0][3] for g in groups))
for g in sorted(groups,key=lambda g:-(len(g)-1)*g[0][3])[:40]:
    print(g[0][3],'lines x',len(g),[ (a.split('/')[-1],b,c) for a,b,c,d in g])
json.dump(groups,open('dupgroups.json','w'))

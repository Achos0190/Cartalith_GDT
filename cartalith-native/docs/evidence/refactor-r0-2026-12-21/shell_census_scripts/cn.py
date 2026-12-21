from common import *
import json,collections
g=json.load(open('graph.json'))
cn=g['cn']
fs=[p for p in files() if p.endswith('.gd')]
src={p:read(p) for p in fs}
def strip(s): return '\n'.join(l for l in s.split('\n') if not l.lstrip().startswith('#'))
st={p:strip(s) for p,s in src.items()}
rows=[]
for name,p in sorted(cn.items()):
    users=[q for q in fs if q!=p and re.search(r'\b'+name+r'\b',st[q])]
    pu=[q for q in users if cls(q)=='product']
    n=src[p].count('\n')
    rows.append((name,p,n,len(pu),len(users)))
print('| class_name | file | LOC | product users | all users (incl probes/tools) |')
for r in rows: print('| `%s` | `%s` | %d | %d | %d |'%r)

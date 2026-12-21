from common import *
import collections, json
allgd=[p for p in files() if p.endswith('.gd')]
def strip(s): return '\n'.join(l for l in s.split('\n') if not l.lstrip().startswith('#'))
eb=read('shell/engine_bridge.gd'); ebs=strip(eb)
funcs=re.findall(r'^(?:static\s+)?func\s+(\w+)',ebs,re.M)
print('EngineBridge funcs defined',len(funcs),'public(no underscore)',sum(1 for f in funcs if not f.startswith('_')))
fset=set(funcs)
# variants
print('call("..") in bridge', len(re.findall(r'world_gen\.call\(',ebs)),'callv', len(re.findall(r'world_gen\.callv\(',ebs)), 'call_deferred',len(re.findall(r'world_gen\.call_deferred\(',ebs)))
print('_has( count',len(re.findall(r'\b_has\(',ebs)), 'has_method(', len(re.findall(r'\.has_method\(',ebs)))
print('.call( variable name:', re.findall(r'world_gen\.call\(\s*[a-z_]\w*\b',ebs)[:10])
# who calls bridge.<func>
per=collections.defaultdict(collections.Counter)
tot=collections.Counter()
pat=re.compile(r'\b(?:_?bridge|b|_b|bg|eb)\.(\w+)\s*\(')
for p in allgd:
    if cls(p)!='product' or p=='shell/engine_bridge.gd': continue
    t=strip(read(p))
    for m in pat.finditer(t):
        n=m.group(1)
        if n in fset: per[p][n]+=1; tot[n]+=1
print('wrapper call sites from product files:',sum(tot.values()),'distinct wrappers used',len(tot),'of',len(fset))
rows=sorted(((sum(c.values()),p,len(c)) for p,c in per.items()),reverse=True)
print('files calling wrappers',len(rows))
for r in rows[:15]: print(r)
unused=[f for f in funcs if f not in tot and not f.startswith('_')]
print('public wrappers with no product caller (by that pattern):',len(unused))
json.dump({'per':{p:dict(c) for p,c in per.items()},'funcs':funcs},open('wrap_calls.json','w'))

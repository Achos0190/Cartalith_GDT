from common import *
import collections, json
allgd=[p for p in files() if p.endswith('.gd')]
def strip(s): return '\n'.join(l for l in s.split('\n') if not l.lstrip().startswith('#'))
d=json.load(open('wrap_calls.json')); fset=set(d['funcs'])
recv=collections.Counter()
pat=re.compile(r'(\b\w+(?:\.\w+)*)\.(\w+)\s*\(')
for p in allgd:
    if cls(p)!='product' or p=='shell/engine_bridge.gd': continue
    t=strip(read(p))
    for m in pat.finditer(t):
        if m.group(2) in fset and len(m.group(2))>10: recv[m.group(1)]+=1
print(recv.most_common(40))

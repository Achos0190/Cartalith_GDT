from common import *
import collections
fs=[p for p in files() if p.endswith('.gd') and cls(p)=='product' and p!='shell/engine_bridge.gd']
def strip(s): return '\n'.join(l for l in s.split('\n') if not l.lstrip().startswith('#'))
for p in fs:
    t=strip(read(p))
    if not re.search(r'world_gen|\bwg\b',t): continue
    meths=collections.Counter(re.findall(r'world_gen\.(\w+)',t))
    # aliases
    al=set(re.findall(r'(?:var|const)\s+(\w+)\s*(?::\s*\w+)?\s*(?::=|=)\s*[^\n]*world_gen',t))
    am=collections.Counter()
    for a in al:
        for m in re.findall(r'\b'+a+r'\.(\w+)',t): am[m]+=1
    print(p,dict(meths),'ALIAS',al,dict(am))

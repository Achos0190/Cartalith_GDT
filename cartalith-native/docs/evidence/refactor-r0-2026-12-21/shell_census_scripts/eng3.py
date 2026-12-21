from common import *
import collections, json
allgd=[p for p in files() if p.endswith('.gd')]
def strip(s): return '\n'.join(l for l in s.split('\n') if not l.lstrip().startswith('#'))
def engine_calls(p, t):
    """returns Counter of method names called on the engine object in file text t"""
    aliases={'world_gen'}
    for m in re.finditer(r'^\s*(?:var|const)?\s*(\w+)\s*(?::\s*[\w\.]+)?\s*(?::=|=)\s*(.*)$',t,re.M):
        rhs=m.group(2)
        if re.search(r'(?:\bworld_gen\b|get\("world_gen"\))\s*(?:if\b.*)?$',rhs.strip()) and not re.search(r'world_gen\.\w+\(',rhs):
            aliases.add(m.group(1))
    if re.search(r'\bbind\(\s*wg\b',t) or re.search(r'func bind\(wg',t): aliases.add('_wg'); aliases.add('wg')
    c=collections.Counter()
    for a in aliases:
        for m in re.finditer(r'(?<![\w])'+a+r'\.(\w+)\s*\(',t):
            n=m.group(1)
            if n in ('call','callv','call_deferred','has_method','is_valid') : continue
            c[n]+=1
        for m in re.finditer(r'(?<![\w])'+a+r'\.(?:call|callv|call_deferred)\(\s*"(\w+)"',t): c[m.group(1)]+=1
        for m in re.finditer(r'(?<![\w])'+a+r'\.has_method\(\s*"(\w+)"',t): c['?has:'+m.group(1)]+=1
    if p=='shell/engine_bridge.gd':
        for m in re.finditer(r'\b_has\(\s*"(\w+)"',t): c['?has:'+m.group(1)]+=1
    return c,aliases
if __name__=='__main__':
    tot=collections.Counter(); perfile={}
    for p in allgd:
        if cls(p)!='product': continue
        t=strip(read(p))
        c,al=engine_calls(p,t)
        perfile[p]=c
        for k,v in c.items(): tot[k]+=v
    called={k for k in tot if not k.startswith('?has:')}
    has={k[5:] for k in tot if k.startswith('?has:')}
    print('distinct engine methods called (calls or call("name")):',len(called))
    print('distinct has_method/_has guarded names:',len(has),' of which never called:',len(has-called))
    bridge_c=perfile['shell/engine_bridge.gd']
    nb=sum(v for k,v in bridge_c.items() if not k.startswith('?has:'))
    print('engine_bridge call sites',nb,'distinct',len({k for k in bridge_c if not k.startswith('?has:')}))
    others=collections.Counter()
    for p,c in perfile.items():
        if p=='shell/engine_bridge.gd': continue
        n=sum(v for k,v in c.items() if not k.startswith('?has:'))
        h=sum(v for k,v in c.items() if k.startswith('?has:'))
        if n or h: others[p]=(n,h)
    for p,(n,h) in sorted(others.items(), key=lambda x:-x[1][0]): print(p,n,h,sorted(k for k in perfile[p] if not k.startswith('?has:')))
    json.dump({'perfile':{p:dict(c) for p,c in perfile.items() if c}}, open('eng_calls.json','w'))

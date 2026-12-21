from common import *
import json,collections
g=json.load(open('graph.json')); cn=g['cn']
fs=[p for p in files() if p.endswith('.gd') and cls(p)=='product']
src={p:read(p) for p in fs}
def strip(s): return '\n'.join(l for l in s.split('\n') if not l.lstrip().startswith('#'))
build=collections.defaultdict(set)
for p,s in src.items():
    t=strip(s)
    alias={}
    for m in re.finditer(r'^(?:const|var)\s+(\w+)\s*(?::=|=|:\s*\w+\s*=)\s*preload\("res://([^"]+)"\)',t,re.M): alias[m.group(1)]=m.group(2)
    for m in re.finditer(r'\b(\w+)\.new\(',t):
        n=m.group(1)
        q=cn.get(n) or alias.get(n)
        if q and q!=p and q in src: build[p].add(q)
    for m in re.finditer(r'preload\("res://([^"]+\.gd)"\)\.new\(',t):
        if m.group(1) in src and m.group(1)!=p: build[p].add(m.group(1))
for p in sorted(build, key=lambda x:-len(build[x]))[:25]:
    print(p,len(build[p]),sorted(b.split('/')[-1] for b in build[p]))

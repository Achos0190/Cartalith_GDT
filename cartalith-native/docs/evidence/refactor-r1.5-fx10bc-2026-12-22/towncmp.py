"""Names every value that differs between two stored towns (LAY_DUMP). usage: towncmp.py before.json after.json"""
import json,sys,struct
a,b=(json.load(open(p,encoding='utf8')) for p in sys.argv[1:3]); n=0
f=lambda s: struct.unpack('>d',bytes.fromhex(s))[0] if isinstance(s,str) and len(s)==16 else s
def walk(p,x,y):
    global n
    if isinstance(x,dict) and isinstance(y,dict):
        for k in sorted(set(x)|set(y)): walk(p+'/'+k,x.get(k),y.get(k))
    elif isinstance(x,list) and isinstance(y,list) and len(x)==len(y):
        for i,(u,v) in enumerate(zip(x,y)): walk(f'{p}[{i}]',u,v)
    elif x!=y:
        n+=1
        if n<=40: print(p, len(x) if isinstance(x,list) else f(x),'->',len(y) if isinstance(y,list) else f(y))
walk('',a,b); print(n,'values differ; buildings',len(a['buildings']['kind']),len(b['buildings']['kind']),'street edges',len(a['edges']),len(b['edges']))

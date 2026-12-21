from common import *
import collections, json, subprocess
base='C:/cw/r0/cartalith-native/crates/cartalith-godot/src'
names=collections.OrderedDict()
cls_of={}
for d,ds,fs in os.walk(base):
    for f in fs:
        if not f.endswith('.rs'): continue
        p=os.path.join(d,f)
        L=open(p,encoding='utf-8',errors='replace').read().split('\n')
        i=0
        cur=None
        for i,l in enumerate(L):
            if l.strip().startswith('//'): continue
            m=re.match(r'\s*impl\s+(?:I\w+\s+for\s+)?(\w+)',l)
            if m: cur=m.group(1)
            if re.match(r'\s*#\[func',l):
                for j in range(i+1,min(i+8,len(L))):
                    m=re.match(r'\s*(?:pub\s+)?fn\s+(\w+)',L[j])
                    if m:
                        names.setdefault(m.group(1),[]).append((os.path.relpath(p,base).replace(os.sep,'/'),cur)); break
print('#[func] fns',sum(len(v) for v in names.values()),'distinct names',len(names))
def strip(s): return '\n'.join(l for l in s.split('\n') if not l.lstrip().startswith('#'))
allgd=[p for p in files() if p.endswith('.gd')]
txt={p:strip(read(p)) for p in allgd}
prod='\n'.join(t for p,t in txt.items() if cls(p)=='product')
rest='\n'.join(t for p,t in txt.items() if cls(p)!='product')
prodtok=set(re.findall(r'\w+',prod)); resttok=set(re.findall(r'\w+',rest))
notprod=[n for n in names if n not in prodtok]
notany=[n for n in notprod if n not in resttok]
print('names never appearing as a token in product .gd:',len(notprod))
print('...and not in probes/tools/other .gd either:',len(notany))
by=collections.Counter()
for n in notany:
    for f,c in names[n]: by[c]+=1
print(by)
json.dump({'notprod':notprod,'notany':notany,'names':{k:v for k,v in names.items()}},open('rust_funcs.json','w'))
print(notany[:80])

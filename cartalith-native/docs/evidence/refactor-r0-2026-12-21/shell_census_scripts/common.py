import os, re, sys, json
ROOT = "C:/cw/r0/cartalith-native/godot-project"
def files():
    out=[]
    for d,ds,fs in os.walk(ROOT):
        if 'addons' in os.path.relpath(d,ROOT).split(os.sep)[:1]: continue
        if '.godot' in d: continue
        for f in fs:
            p=os.path.relpath(os.path.join(d,f),ROOT).replace(os.sep,'/')
            out.append(p)
    return sorted(out)
def read(p):
    return open(os.path.join(ROOT,p),encoding='utf-8',errors='replace').read()
def cls(p):
    if not p.endswith('.gd'): return None
    parts=p.split('/')
    if parts[0]=='shell': return 'product'
    if p in ('map_overlay.gd','credits.gd'): return 'product'
    if parts[0]=='tools': return 'tools'
    if len(parts)==1:
        b=parts[0]
        if re.match(r'_.*_probe\.gd$',b): return 'probe'
        if b.startswith('_'): return 'rootscratch'
        return 'stray'
    return 'other'
def loc(src):
    lines=src.split('\n')
    n=src.count('\n')
    code=sum(1 for l in lines if l.strip() and not l.strip().startswith('#'))
    return n,code

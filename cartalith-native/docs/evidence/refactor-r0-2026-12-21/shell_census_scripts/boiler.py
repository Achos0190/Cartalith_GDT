from common import *
from funcs import split_funcs
import collections
probes=[p for p in files() if p.endswith('.gd') and cls(p) in ('probe','rootscratch')]
tools=[p for p in files() if p.endswith('.gd') and cls(p)=='tools']
def norm(b):
    lines=[l.strip() for l in b.split('\n') if l.strip() and not l.strip().startswith('#')]
    return '\n'.join(lines)
for name in ['_frames','_ok','_shot','_check','_snap','_fail','_ck','_wait','_pump','_settle','_finish','_done','_boot','_ready','_lock','_press','_click','_key','_motion','_tap']:
    c=collections.Counter(); ex={}
    for p in probes+tools:
        for f in split_funcs(read(p)):
            if f['name']==name:
                n=norm(f['body']); c[n]+=1; ex.setdefault(n,p)
    if c:
        print('==',name,'defs',sum(c.values()),'distinct bodies',len(c),'top counts',[v for v in sorted(c.values(),reverse=True)[:6]])
        top=c.most_common(1)[0]
        if name in ('_frames','_ok','_shot'): print(top[0][:500]); print('  e.g.',ex[top[0]])

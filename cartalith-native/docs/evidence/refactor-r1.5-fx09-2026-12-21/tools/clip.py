"""Compares two `cargo clippy --message-format=json` runs. Unique by (lint,file,line,col,message) as R0 did; then diffed as a multiset of (lint,file,message), so moved lines do not count."""
import json,sys,collections
def load(p):
    s=set()
    for l in open(p,encoding='utf-8',errors='replace'):
        if not l.startswith('{'): continue
        d=json.loads(l)
        if d.get('reason')!='compiler-message': continue
        m=d['message']; c=(m.get('code') or {}).get('code'); sp=[x for x in m['spans'] if x['is_primary']]
        if not sp or c is None: continue
        s.add((c,sp[0]['file_name'].replace('\\','/'),sp[0]['line_start'],sp[0]['column_start'],m['message']))
    return s
a,b=load(sys.argv[1]),load(sys.argv[2]); ca,cb=(collections.Counter((x[0],x[1],x[4]) for x in s) for s in (a,b))
print('unique',len(a),'->',len(b)); print('NEW',*(cb-ca).items(),sep='\n  '); print('GONE',*(ca-cb).items(),sep='\n  ')
